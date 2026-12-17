//! Phase 22 (the pilot teacher's prototype: "Kopiuj polecenie → Otwórz ChatGPT → Wklej wynik"): the
//! teacher's own ChatGPT or Claude chat in place of a model. `/v1/prompts/{task}` runs the task's
//! pipeline with `Provider::Capture` and answers with the prompt a model would get (system text,
//! user text, JSON schema); `/v1/paste/{task}` runs it with the teacher's pasted answer as the
//! model's (`Provider::Pasted`) and answers with the same result a model's answer gives. The
//! pipelines are not touched, so the two cannot drift apart. `/v1/prompts/studio-pack` puts every
//! waiting material of a lesson in one prompt (`pipeline::studio::pack_request`).
//!
//! Phase 22 (B5): the year plan too - the outline through its own pipeline, the lessons of a dział
//! through `pipeline::run_lessons_chat` (one request for the whole dział, the requirements inline,
//! where the model pipeline makes several), and `/v1/prompts/lessons-pack` puts every waiting dział
//! in one prompt. 2026-12-11: the unit materials of the działy too (`/v1/prompts/materials-pack`).

use crate::tasks::pipeline_err;
use crate::{Gateway, err, verify_licence};
use axum::Json;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use domain::adapt::report::ReportTask;
use domain::adapt::task_version::TasksPack;
use domain::adapt::version::{VersionPack, VersionTask};
use domain::generation::{LessonsTask, OutlineTask, RequirementsTask};
use domain::homework::grading::GradeTask;
use domain::materials::MaterialsTask;
use domain::studio::{DesignTask, ItemTask, MaterialTask, QuestionsTask, ReviewTask};
use llm::chat::Capture;
use llm::{Provider, Request};
use serde::{Deserialize, Serialize};
use serde_json::json;

/// A task with the teacher's pasted answer.
#[derive(Deserialize)]
pub(crate) struct Pasted<T> {
    task: T,
    answer: String,
}

/// The waiting materials of one lesson.
#[derive(Deserialize)]
pub(crate) struct Pack {
    tasks: Vec<MaterialTask>,
}

/// How the prompt is asked for: `questions` - the chat first asks the teacher (in chat mode, the
/// questions round "Asystent zada najpierw pytania").
#[derive(Deserialize, Default)]
pub(crate) struct Opts {
    #[serde(default)]
    questions: bool,
}

/// What the teacher copies (`text`), and its parts: the model's system text, user text and JSON
/// schema.
fn prompt(req: Request, pack: bool, questions: bool) -> Response {
    let text = pipeline::studio::chat_text(&req, pack, questions);
    Json(json!({ "system": req.system, "user": req.user, "schema": req.schema, "text": text }))
        .into_response()
}

fn licensed(g: &Gateway, headers: &HeaderMap) -> Result<(), Box<Response>> {
    verify_licence(g, headers)
        .map(|_| ())
        .map_err(|(st, code)| Box::new(err(st, code)))
}

/// A pasted answer that does not pass the task's checks: the reason goes back to the teacher.
fn answer<R: Serialize>(r: Result<R, pipeline::PipelineError>) -> Response {
    match r {
        Ok(r) => Json(r).into_response(),
        Err(pipeline::PipelineError::Invalid(detail)) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "paste_invalid", "detail": detail })),
        )
            .into_response(),
        // Phase 27: the same version pasted back - the teacher is told, as with a failed check.
        Err(pipeline::PipelineError::Unchanged) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "paste_invalid",
                "detail": "odpowiedź jest taka sama jak obecna wersja - poproś czat o zmianę" })),
        )
            .into_response(),
        Err(e) => pipeline_err(e),
    }
}

macro_rules! chat_task {
    ($prompt:ident, $paste:ident, $task:ty, $run:path) => {
        pub(crate) async fn $prompt(
            State(g): State<Gateway>,
            headers: HeaderMap,
            Query(o): Query<Opts>,
            Json(task): Json<$task>,
        ) -> Response {
            if let Err(r) = licensed(&g, &headers) {
                return *r;
            }
            let c = Capture::default();
            let _ = $run(&Provider::Capture(c.clone()), &task).await;
            match c.take() {
                Some(req) => prompt(req, false, o.questions),
                None => err(StatusCode::INTERNAL_SERVER_ERROR, "no_prompt"),
            }
        }

        pub(crate) async fn $paste(
            State(g): State<Gateway>,
            headers: HeaderMap,
            Json(p): Json<Pasted<$task>>,
        ) -> Response {
            if let Err(r) = licensed(&g, &headers) {
                return *r;
            }
            answer($run(&Provider::Pasted(p.answer), &p.task).await)
        }
    };
}

chat_task!(
    design_prompt,
    design_paste,
    DesignTask,
    pipeline::studio::run_design
);
chat_task!(
    material_prompt,
    material_paste,
    MaterialTask,
    pipeline::studio::run_material
);
chat_task!(
    item_prompt,
    item_paste,
    ItemTask,
    pipeline::studio::run_item
);
chat_task!(
    review_prompt,
    review_paste,
    ReviewTask,
    pipeline::studio::run_review
);
chat_task!(
    questions_prompt,
    questions_paste,
    QuestionsTask,
    pipeline::studio::run_questions
);
// Phase 23 Stage 2 (H5): a handed-in work's grade in the teacher's own chat.
chat_task!(
    grade_prompt,
    grade_paste,
    GradeTask,
    pipeline::homework::run_grade
);
// Phase 23 Stage 3 (A4): how one pupil learns, in the teacher's own chat.
chat_task!(
    report_prompt,
    report_paste,
    ReportTask,
    pipeline::pupil_report::run_report
);

chat_task!(
    outline_prompt,
    outline_paste,
    OutlineTask,
    pipeline::run_outline
);
chat_task!(
    lessons_prompt,
    lessons_paste,
    LessonsTask,
    pipeline::run_lessons_chat
);
// 2026-12-11: the unit materials of a plan prepared in the chat (they always went to a model).
chat_task!(
    materials_prompt,
    materials_paste,
    MaterialsTask,
    pipeline::run_materials
);

// Phase 25 B6: the requirements of a plan moved onto the new podstawa, in the chat.
chat_task!(
    requirements_prompt,
    requirements_paste,
    RequirementsTask,
    pipeline::run_requirements_chat
);

/// The waiting działy of a plan.
#[derive(Deserialize)]
pub(crate) struct LessonsPack {
    tasks: Vec<LessonsTask>,
}

/// Every waiting dział of a plan in one prompt (Phase 22, B5).
pub(crate) async fn lessons_pack_prompt(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(p): Json<LessonsPack>,
) -> Response {
    if let Err(r) = licensed(&g, &headers) {
        return *r;
    }
    let Some(req) = pipeline::lessons_chat::pack_request(&p.tasks) else {
        return err(StatusCode::BAD_REQUEST, "no_tasks");
    };
    let mut text = pipeline::studio::chat_text(&req, false, false);
    text.push_str(
        "\nJeśli wszystkie działy nie zmieszczą się w jednej odpowiedzi, podaj w obiekcie tylko te, \
które zmieścisz w całości - o pozostałe poproszę w następnej wiadomości.",
    );
    Json(json!({ "system": req.system, "user": req.user, "schema": req.schema, "text": text }))
        .into_response()
}

/// The waiting działy's unit materials of a plan.
#[derive(Deserialize)]
pub(crate) struct MaterialsPack {
    tasks: Vec<MaterialsTask>,
}

/// 2026-12-11: every waiting dział's unit materials in one prompt (`materialy_N` fields).
pub(crate) async fn materials_pack_prompt(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(p): Json<MaterialsPack>,
) -> Response {
    if let Err(r) = licensed(&g, &headers) {
        return *r;
    }
    match pipeline::materials::pack_request(&p.tasks) {
        Some(req) => prompt(req, true, false),
        None => err(StatusCode::BAD_REQUEST, "no_tasks"),
    }
}

/// Every waiting material of a lesson in one prompt.
pub(crate) async fn pack_prompt(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(p): Json<Pack>,
) -> Response {
    if let Err(r) = licensed(&g, &headers) {
        return *r;
    }
    match pipeline::studio::pack_request(&p.tasks) {
        Some(req) => prompt(req, true, false),
        None => err(StatusCode::BAD_REQUEST, "no_tasks"),
    }
}

/// The waiting działy's requirements of a plan.
#[derive(Deserialize)]
pub(crate) struct RequirementsPack {
    tasks: Vec<RequirementsTask>,
}

/// Phase 25 B6: every waiting dział's requirements in one prompt (`wymagania_N` fields).
pub(crate) async fn requirements_pack_prompt(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(p): Json<RequirementsPack>,
) -> Response {
    if let Err(r) = licensed(&g, &headers) {
        return *r;
    }
    match pipeline::requirements_run::pack_request(&p.tasks) {
        Some(req) => prompt(req, true, false),
        None => err(StatusCode::BAD_REQUEST, "no_tasks"),
    }
}

/// Phase 23 Stage 3 (A3): one material of a pupil's version from the chat's answer, checked like a
/// model's. The prompt is always the pack's, also for one pupil.
pub(crate) async fn version_paste(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(p): Json<Pasted<VersionTask>>,
) -> Response {
    if let Err(r) = licensed(&g, &headers) {
        return *r;
    }
    answer(pipeline::studio::run_version(&Provider::Pasted(p.answer), &p.task).await)
}

/// Several pupils' versions of a lesson in one prompt (a `wersja_...` field per pupil).
pub(crate) async fn versions_pack_prompt(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(p): Json<VersionPack>,
) -> Response {
    if let Err(r) = licensed(&g, &headers) {
        return *r;
    }
    let Some(req) = pipeline::studio::version_pack(&p) else {
        return err(StatusCode::BAD_REQUEST, "no_tasks");
    };
    versions_text(&req, p.pupils.len() > 1)
}

/// Step A5: several pupils' versions of a homework in one prompt.
pub(crate) async fn homework_versions_prompt(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(p): Json<TasksPack>,
) -> Response {
    if let Err(r) = licensed(&g, &headers) {
        return *r;
    }
    match pipeline::studio::tasks_pack(&p) {
        Some(req) => versions_text(&req, p.pupils.len() > 1),
        None => err(StatusCode::BAD_REQUEST, "no_tasks"),
    }
}

/// The prompt of one or `many` versions as the teacher copies it.
fn versions_text(req: &Request, many: bool) -> Response {
    let mut text = pipeline::studio::chat_text(req, false, false);
    if many {
        text.push_str(
            "\nJeśli wszystkie wersje nie zmieszczą się w jednej odpowiedzi, podaj w obiekcie tylko te, \
które zmieścisz w całości - o pozostałe poproszę w następnej wiadomości.",
        );
    }
    Json(json!({ "system": req.system, "user": req.user, "schema": req.schema, "text": text }))
        .into_response()
}
