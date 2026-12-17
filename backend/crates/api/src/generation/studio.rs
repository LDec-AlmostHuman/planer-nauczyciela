//! Execution of one studio job: a proposal round (first design, alternatives or a tweak), one
//! material of the approved proposal, one item (Phase 09), the pack review (Phase 09) or the
//! questions before the first proposal (Phase 21).

use super::chat::{ChatMode, ask};
use super::client::{Caller, GatewayError};
use super::pii::scrub;
use super::stages::Failure;
use super::studio_context::{scrubbed_input, source_texts, studio_context};
use crate::state::AppState;
use chrono::Datelike;
use db::studio::designs::Design;
use db::studio::jobs::StudioJob;
use domain::generation::Usage;
use domain::studio::items::{merge_locked, prune_refs, split_ref};
use domain::studio::{
    DesignInput, DesignResult, DesignTask, MaterialResult, MaterialTask, RelatedMaterial, Revision,
    SourceText, StudioContext, Tweak, validate_material,
};
use serde_json::Value;

/// Everything a studio job needs, loaded once.
pub struct JobCtx {
    /// Design.
    pub design: Design,
    /// Class context.
    pub context: StudioContext,
    /// Scrubbed request.
    pub input: DesignInput,
    /// Scrubbed, size-limited sources.
    pub sources: Vec<SourceText>,
    /// Licence code for the gateway.
    pub code: Caller,
    /// Job instruction.
    pub instruction: Value,
    /// Job id for the live progress (`x-job-id`).
    pub job_id: String,
    /// Phase 22: the model, or the teacher's own chat (`chat.rs`).
    pub chat: ChatMode,
}

/// Run one studio job and return its token usage.
pub async fn execute(state: &AppState, job: &StudioJob) -> Result<Usage, Failure> {
    let mut tx = db::system_tx(&state.db).await?;
    let design = db::studio::designs::get(&mut tx, job.design_id)
        .await?
        .ok_or(Failure::Missing)?;
    let class = match design.input.class_id {
        Some(id) => db::classes::get(&mut tx, id).await?,
        None => None,
    };
    let sources =
        db::studio::sources::by_ids(&mut tx, design.teacher_id, &design.input.source_ids).await?;
    let code = db::licences::covering_code(&mut tx, job.school_id, &state.keys, (state.today)())
        .await?
        .ok_or(Failure::Gateway(GatewayError::LicenceRejected))?;
    let code =
        super::stages::caller(state, &mut tx, job.school_id, design.teacher_id, code).await?;
    let mut context = studio_context(&design, class.as_ref()).ok_or(Failure::Missing)?;
    // Phase 25 stage 4a: a quick lesson has no class - the school year of today, the coming one
    // from August, when lessons for September are prepared.
    let school_year = match class.as_ref() {
        Some(c) => c.input.school_year.clone(),
        None => {
            let today = (state.today)();
            let y = if today.month() >= 8 {
                today.year()
            } else {
                today.year() - 1
            };
            format!("{y}/{}", y + 1)
        }
    };
    // 2026-11-10: the podstawa the class follows (a quick lesson: the newest one of its subject).
    let target = crate::podstawa::Target {
        subject: &context.subject,
        school_type: &context.school_type,
        version: class
            .as_ref()
            .and_then(|c| c.input.curriculum_version.as_deref()),
        qualification: context.qualification.as_deref(),
        // Phase 25: the lesson's own profile, else the class's (see `studio_context`).
        extended: context.profile.extended,
        // Stage 3b: the class's podstawa variant (a quick lesson: the subject's first).
        variant: class.as_ref().and_then(|c| c.input.variant.as_deref()),
        // Stage 4a: in szkoła podstawowa its grade and year decide the text and class band.
        grade: context.grade,
        school_year: &school_year,
        // Phase 25 B4: the class's działy this year (a quick lesson: every dział).
        dzialy: &[],
    };
    let target = match class.as_ref() {
        Some(c) => crate::podstawa::Target {
            dzialy: crate::podstawa::Target::from(c).dzialy,
            ..target
        },
        None => target,
    };
    // Phase 25: a long list is narrowed in the prompt to its headings and the requirements
    // nearest the lesson - first those of its dział in the plan.
    (context.podstawa, context.podstawa_sections) =
        crate::podstawa::class_podstawa(&mut tx, &target).await?;
    // Phase 25 B3: the reading lists, and the reading the plan gives the lesson.
    context.podstawa_readings = crate::podstawa::class_readings(&mut tx, &target).await?;
    if let Some(lesson_id) = design.input.lesson_id {
        let (own, dzial) = crate::podstawa::lesson_codes(&mut tx, lesson_id).await?;
        context.podstawa_lesson = own;
        context.podstawa_focus = dzial;
        context.lesson_reading = db::lessons::get(&mut tx, lesson_id)
            .await?
            .and_then(|l| l.reading);
    }
    tx.commit().await?;
    let chat = ChatMode::of(job, &design, &code);
    let c = JobCtx {
        chat,
        context,
        input: scrubbed_input(&design.input),
        sources: source_texts(&sources),
        code,
        instruction: job.instruction.clone().unwrap_or_default(),
        job_id: job.id.to_string(),
        design,
    };
    match job.stage.as_str() {
        "proposal" => proposal(state, c).await,
        "item" => super::studio_item::item(state, job, c).await,
        "review" => super::studio_item::review(state, c).await,
        "questions" => super::studio_questions::questions(state, c).await,
        _ => material(state, job, c).await,
    }
}

async fn proposal(state: &AppState, c: JobCtx) -> Result<Usage, Failure> {
    let tweak = match c.instruction.get("tweak") {
        Some(t) => Some(Tweak {
            kind: t
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("custom")
                .to_string(),
            note: scrub(t.get("note").and_then(Value::as_str).unwrap_or_default()),
            proposal: c.design.proposal.clone().ok_or(Failure::Missing)?,
        }),
        None => None,
    };
    let variants = c
        .instruction
        .get("variants")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .clamp(1, 3) as u8;
    let task = DesignTask {
        context: c.context,
        input: c.input,
        sources: c.sources,
        variants,
        tweak,
    };
    let official = task.context.podstawa.clone();
    let mut r: DesignResult = ask(
        state,
        &c.code,
        &c.chat,
        &c.job_id,
        "/v1/tasks/studio-design",
        &task,
    )
    .await?;
    for p in &mut r.proposals {
        for q in &mut p.requirements {
            domain::plan::official::align(&mut q.code, &mut q.text, &official);
        }
    }
    if r.proposals.is_empty() {
        return Err(Failure::Gateway(GatewayError::Failed));
    }
    let mut tx = db::system_tx(&state.db).await?;
    db::studio::designs::set_proposals(&mut tx, c.design.id, &r.proposals).await?;
    tx.commit().await?;
    Ok(r.usage)
}

/// True when a ref points at an existing item of `materials`.
pub fn resolves(materials: &[(String, Value)], r: &str) -> bool {
    split_ref(r).is_some_and(|(k, p)| {
        materials
            .iter()
            .any(|(kind, c)| kind == k && c.pointer(&p).is_some())
    })
}

async fn material(state: &AppState, job: &StudioJob, c: JobCtx) -> Result<Usage, Failure> {
    let kind = job.kind.clone().ok_or(Failure::Missing)?;
    let proposal = c.design.proposal.clone().ok_or(Failure::Missing)?;
    let mut tx = db::system_tx(&state.db).await?;
    let existing = db::studio::materials::list(&mut tx, c.design.id).await?;
    tx.commit().await?;
    let current = existing.iter().find(|m| m.kind == kind);
    if current.is_some_and(|m| m.locked) {
        return Ok(Usage::default());
    }
    let related: Vec<RelatedMaterial> = existing
        .iter()
        .filter(|m| m.kind != kind)
        .map(|m| RelatedMaterial {
            kind: m.kind.clone(),
            content: m.content.clone(),
        })
        .collect();
    // Phase 21: "Popraw" - the next version from the current one and the teacher's note.
    let note = c
        .instruction
        .get("note")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default();
    let revision = match current {
        Some(m) if !note.is_empty() => Some(Revision {
            note: scrub(note),
            previous: m.content.clone(),
        }),
        _ => None,
    };
    let task = MaterialTask {
        context: c.context,
        input: c.input,
        proposal,
        sources: c.sources,
        kind: kind.clone(),
        related,
        revision,
    };
    let r: MaterialResult = ask(
        state,
        &c.code,
        &c.chat,
        &c.job_id,
        "/v1/tasks/studio-material",
        &task,
    )
    .await?;
    validate_material(&kind, &r.content).map_err(|_| Failure::Gateway(GatewayError::Failed))?;
    let mut content = match current {
        Some(m) if !m.locked_items.is_empty() => {
            merge_locked(&m.content, &r.content, &m.locked_items)
        }
        _ => r.content,
    };
    let mut all: Vec<(String, Value)> = task
        .related
        .into_iter()
        .map(|m| (m.kind, m.content))
        .collect();
    all.push((kind.clone(), content.clone()));
    prune_refs(&mut content, &|x| resolves(&all, x));
    let force = c
        .instruction
        .get("force")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut tx = db::system_tx(&state.db).await?;
    db::studio::materials::put_generated(
        &mut tx,
        job.school_id,
        c.design.id,
        &kind,
        &content,
        force,
    )
    .await?;
    tx.commit().await?;
    Ok(r.usage)
}
