//! Execution of one generation job per stage: outline, lessons (one unit), materials (one unit).

use super::chat::{ChatMode, ask};
use super::client::{Caller, GatewayError};
use super::context::plan_context;
use super::pii::scrub;
use crate::state::AppState;
use db::jobs::Job;
use db::programmes::Programme;
use domain::generation::{
    ClassContext, LessonsResult, LessonsTask, OutlineResult, OutlineTask, Usage,
};
use domain::materials::{MaterialsResult, MaterialsTask};
use domain::plan::PlanSlot;
use domain::plan::official::align_tags;

pub use super::failure::Failure;

// Phase 25 B6: the requirements of a plan moved onto the new podstawa.
#[path = "stages_requirements.rs"]
mod requirements;

struct Ctx {
    programme: Programme,
    slots: Vec<PlanSlot>,
    context: ClassContext,
    prompt: String,
    /// Licence and (Phase 21) the teacher's own AI assistant.
    code: Caller,
    /// Job id for the live progress (`x-job-id`).
    job_id: String,
    /// Phase 22 (B5): the model, or the teacher's own chat (`chat.rs`).
    chat: ChatMode,
}

/// Run one job and return its token usage.
pub async fn execute(state: &AppState, job: &Job) -> Result<Usage, Failure> {
    let mut tx = db::system_tx(&state.db).await?;
    let programme = db::programmes::get(&mut tx, job.programme_id)
        .await?
        .ok_or(Failure::Missing)?;
    let class = db::classes::get(&mut tx, programme.class_id)
        .await?
        .ok_or(Failure::Missing)?;
    let code = db::licences::covering_code(&mut tx, job.school_id, &state.keys, (state.today)())
        .await?
        .ok_or(Failure::Gateway(GatewayError::LicenceRejected))?;
    let code = caller(state, &mut tx, job.school_id, class.teacher_id, code).await?;
    // 2026-11-10: the class's part of the podstawa it follows goes into every prompt.
    // Phase 25: and its headings - a long list is narrowed in the prompts (`prompts_podstawa`).
    let (podstawa, sections) = crate::podstawa::class_podstawa(&mut tx, &(&class).into()).await?;
    // Phase 25 B4: narrowed to the działy chosen for this year, when the teacher chose them.
    let this_year = !crate::podstawa::Target::from(&class).dzialy.is_empty();
    // Phase 25 B3: and its reading lists - the lessons step suggests texts from them.
    let readings = crate::podstawa::class_readings(&mut tx, &(&class).into()).await?;
    tx.commit().await?;
    let schedule = calendar::compute(&class.input.calendar).map_err(|_| Failure::Missing)?;
    let (mut context, slots) = plan_context(&class, &schedule, &programme);
    context.podstawa = podstawa;
    context.podstawa_sections = sections;
    context.podstawa_readings = readings;
    context.podstawa_this_year = this_year;
    let prompt = scrub(&programme.prompt);
    let chat = ChatMode::from(job.pasted.as_deref(), programme.via_chat, &code);
    let ctx = Ctx {
        programme,
        slots,
        context,
        prompt,
        code,
        job_id: job.id.to_string(),
        chat,
    };
    match job.stage.as_str() {
        "outline" => outline(state, ctx).await,
        // Phase 17: `fill` = lessons of an imported rozkład, topics kept.
        "lessons" | "fill" => lessons(state, job, ctx).await,
        "requirements" => requirements::requirements(state, job, ctx).await,
        _ => materials(state, job, ctx).await,
    }
}

/// Phase 21: the licence with the AI assistant of the teacher whose job it is (their own
/// setting, else the school's; none = the gateway's own model).
pub(super) async fn caller(
    state: &AppState,
    conn: &mut db::PgConnection,
    school_id: uuid::Uuid,
    teacher_id: uuid::Uuid,
    code: String,
) -> Result<Caller, Failure> {
    let ai = crate::ai::route_for(
        conn,
        &state.config.ai_key_secret,
        &state.config.kit_ai,
        school_id,
        Some(teacher_id),
    )
    .await
    .map_err(|e| match e {
        crate::ai::RouteError::KeyMissing => Failure::Gateway(GatewayError::KeyMissing),
        crate::ai::RouteError::Db => Failure::Db,
    })?;
    Ok(Caller { code, ai })
}

async fn outline(state: &AppState, c: Ctx) -> Result<Usage, Failure> {
    let task = OutlineTask {
        context: c.context,
        prompt: c.prompt,
    };
    let r: OutlineResult = ask(
        state,
        &c.code,
        &c.chat,
        &c.job_id,
        "/v1/tasks/outline",
        &task,
    )
    .await?;
    let mut tx = db::system_tx(&state.db).await?;
    db::programmes::set_outline(&mut tx, c.programme.id, &r.outline, "outline_ready").await?;
    tx.commit().await?;
    Ok(r.usage)
}

async fn lessons(state: &AppState, job: &Job, c: Ctx) -> Result<Usage, Failure> {
    let outline = c.programme.outline.clone().ok_or(Failure::Missing)?;
    let unit_index = job.unit_index.ok_or(Failure::Missing)? as u32;
    let unit = outline
        .units
        .iter()
        .find(|u| u.index == unit_index)
        .cloned()
        .ok_or(Failure::Missing)?;
    // Phase 22 (C3): an imported rozkład fixes the hours of each topic too.
    let (topics, conts) = if job.stage == "fill" {
        let mut tx = db::system_tx(&state.db).await?;
        let all = db::lessons::list(&mut tx, c.programme.id).await?;
        tx.commit().await?;
        all.into_iter()
            .filter(|l| l.unit_index == unit_index as i32)
            .map(|l| (l.topic, l.cont))
            .unzip()
    } else {
        (Vec::new(), Vec::new())
    };
    let official = c.context.podstawa.clone();
    let task = LessonsTask {
        context: c.context,
        prompt: c.prompt,
        outline,
        unit_index,
        topics,
        conts,
    };
    let mut r: LessonsResult = ask(
        state,
        &c.code,
        &c.chat,
        &c.job_id,
        "/v1/tasks/lessons",
        &task,
    )
    .await?;
    // Codes must be the podstawa's own: official text for known codes, unknown ones dropped.
    for l in &mut r.lessons {
        align_tags(&mut l.requirements, &official);
    }
    let mut tx = db::system_tx(&state.db).await?;
    for (offset, draft) in r.lessons.iter().enumerate() {
        let seq = unit.from_seq as usize + offset;
        // 2026-12-11: a lesson the calendar has no room for (it was shortened after the plan was
        // made) is written without a date, as `slots::lay` places it - it was skipped before, so
        // the AI fill of an imported rozkład left those lessons with their topic only.
        let slot = c.slots.get(seq - 1).copied().unwrap_or(PlanSlot::UNDATED);
        let data = db::lessons::LessonData {
            topic: &draft.topic,
            objectives: &draft.objectives,
            activities: &draft.activities,
            homework: draft.homework.as_deref(),
            reading: draft.reading.as_deref(),
            requirements: &draft.requirements,
            culture_refs: &draft.culture_refs,
        };
        let (s, p, u) = (seq as i32, slot.period as i32, unit_index as i32);
        db::lessons::put_generated(
            &mut tx,
            job.school_id,
            c.programme.id,
            s,
            p,
            slot.date,
            u,
            draft.continues,
            &data,
        )
        .await?;
    }
    // Phase 22 (C3): hours the teacher joined and kept must still match the topic before them.
    let all = db::lessons::list(&mut tx, c.programme.id).await?;
    let mut cont: Vec<bool> = all.iter().map(|l| l.cont).collect();
    let units: Vec<i32> = all.iter().map(|l| l.unit_index).collect();
    let topics: Vec<&str> = all.iter().map(|l| l.topic.as_str()).collect();
    domain::plan::blocks::consistent(&mut cont, &units, &topics);
    let changes: Vec<(uuid::Uuid, bool)> = all
        .iter()
        .zip(&cont)
        .filter(|(l, c)| l.cont != **c)
        .map(|(l, c)| (l.id, *c))
        .collect();
    db::lessons::set_conts(&mut tx, &changes).await?;
    tx.commit().await?;
    Ok(r.usage)
}

async fn materials(state: &AppState, job: &Job, c: Ctx) -> Result<Usage, Failure> {
    let outline = c.programme.outline.clone().ok_or(Failure::Missing)?;
    let unit_index = job.unit_index.ok_or(Failure::Missing)?;
    let mut tx = db::system_tx(&state.db).await?;
    let topics: Vec<String> = db::lessons::list(&mut tx, c.programme.id)
        .await?
        .into_iter()
        .filter(|l| l.unit_index == unit_index)
        .map(|l| l.topic)
        .collect();
    tx.commit().await?;
    let task = MaterialsTask {
        context: c.context,
        prompt: c.prompt,
        outline,
        unit_index: unit_index as u32,
        topics,
    };
    // 2026-12-11: a plan prepared in the teacher's own chat gets its unit materials there too
    // (they always went to a model - on a kit set up for the chat, to none).
    let r: MaterialsResult = ask(
        state,
        &c.code,
        &c.chat,
        &c.job_id,
        "/v1/tasks/materials",
        &task,
    )
    .await?;
    let mut tx = db::system_tx(&state.db).await?;
    db::materials::put_generated(
        &mut tx,
        job.school_id,
        c.programme.id,
        unit_index,
        &r.materials,
    )
    .await?;
    tx.commit().await?;
    Ok(r.usage)
}
