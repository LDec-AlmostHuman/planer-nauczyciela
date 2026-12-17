//! Step A5 (the user, 2026-12-12: in "Nowa praca" a switch "dostosuj do uczniów"; "the teacher checks
//! each version before publishing"): the pupils' versions of a homework - the same list, queue and
//! approval as a lesson's (`versions.rs`), one task text per class task, and a correction by hand.
//! The pupil gets an approved version at "Rozpocznij" (`approved`); until then, the class's tasks.

use super::versions::{ApproveReq, PrepareReq, PupilVersion, VersionsView, wants};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::generation::version::is_test;
use crate::routes::homework::teacher::{built, guard, load};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::PgConnection;
use db::adapt::profiles::{self, Profile};
use db::adapt::versions::{self, Of};
use db::homework::assignments::Homework;
use domain::adapt::task_version::{
    KIND, OwnTask, apply, check_task, materials, merge, own_tasks, source, still_valid, tidy,
};
use domain::homework::task::{Built, KeyItem, Task, variant_for};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use uuid::Uuid;

/// The homework, its content and the school, when adapting is on and the class is the user's.
pub(super) async fn own(
    state: &AppState,
    cu: &CurrentUser,
    class_id: Uuid,
    id: Uuid,
) -> ApiResult<(Uuid, Homework, Built)> {
    if !state.config.adaptation {
        return Err(ApiError::NOT_FOUND);
    }
    let school_id = guard(state, cu, class_id).await?;
    let h = load(state, school_id, class_id, id).await?;
    let b = built(&h)?;
    Ok((school_id, h, b))
}

/// The tasks and the key of a register number's group.
pub(super) fn group(b: &Built, number: i16) -> (&str, &[Task], &[KeyItem]) {
    let g = variant_for(number, b.variants.len());
    (
        &b.variants[g].name,
        &b.variants[g].tasks,
        b.key.get(g).map_or(&[][..], |k| k.items.as_slice()),
    )
}

/// The list, and who gets more time.
#[derive(Serialize)]
pub struct HomeworkVersions {
    /// As a lesson's.
    #[serde(flatten)]
    pub list: VersionsView,
    /// Numbers with "więcej czasu": the added minutes are theirs, with or without a version.
    pub more_time: Vec<i16>,
}

async fn started(conn: &mut PgConnection, id: Uuid) -> Result<BTreeSet<i16>, db::DbError> {
    let works = db::homework::submissions::of_homework(conn, id).await?;
    Ok(works.into_iter().map(|(n, _)| n).collect())
}

pub(super) async fn view(
    state: &AppState,
    cu: &CurrentUser,
    school_id: Uuid,
    h: &Homework,
) -> ApiResult<HomeworkVersions> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let all = profiles::of_class(&mut tx, h.class_id).await?;
    let mut made = versions::all(&mut tx, Of::Homework(h.id)).await?;
    let begun = started(&mut tx, h.id).await?;
    let chat = crate::ai::is_chat(&mut tx, &state.config.kit_ai, school_id, cu.user.id).await?;
    tx.commit().await?;
    let more_time = all
        .iter()
        .filter(|p| p.needs.iter().any(|n| n == "more_time"))
        .map(|p| p.number)
        .collect();
    let mut pupils = Vec::new();
    for p in all {
        let at = made.iter().position(|v| v.seat_id == p.seat_id);
        let v = at.map(|i| made.swap_remove(i));
        if v.is_some() || wants(&p) {
            let s = begun.contains(&p.number);
            pupils.push(PupilVersion::new(p, v, s));
        }
    }
    Ok(HomeworkVersions {
        list: VersionsView {
            topic: h.title.clone(),
            class_id: h.class_id,
            shared: true,
            kinds: vec![KIND.into()],
            chat,
            pupils,
        },
        more_time,
    })
}

/// `GET /api/classes/{id}/homework/{hid}/versions`.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<HomeworkVersions>> {
    let (school_id, h, _) = own(&state, &cu, class_id, id).await?;
    Ok(Json(view(&state, &cu, school_id, &h).await?))
}

/// One version to look at, beside the class's tasks.
#[derive(Serialize)]
pub struct TasksPage {
    /// Register number.
    pub number: i16,
    /// The pupil's group.
    pub group: String,
    /// The tasks as the pupil gets them.
    pub tasks: Vec<Task>,
    /// The class's.
    pub class: Vec<Task>,
    /// The key of both.
    pub key: Vec<KeyItem>,
}

async fn page(
    state: &AppState,
    school_id: Uuid,
    h: &Homework,
    b: &Built,
    number: i16,
) -> ApiResult<(versions::Version, TasksPage)> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let seat = db::homework::seats::by_number(&mut tx, h.class_id, number)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let v = versions::of_seat(&mut tx, Of::Homework(h.id), seat.id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    let (name, tasks, key) = group(b, number);
    let page = TasksPage {
        number,
        group: name.to_string(),
        tasks: apply(tasks, &own_tasks(&v.materials)),
        class: tasks.to_vec(),
        key: key.to_vec(),
    };
    Ok((v, page))
}

/// `GET /api/classes/{id}/homework/{hid}/versions/{number}`.
pub async fn one(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id, number)): Path<(Uuid, Uuid, i16)>,
) -> ApiResult<Json<TasksPage>> {
    let (school_id, h, b) = own(&state, &cu, class_id, id).await?;
    Ok(Json(page(&state, school_id, &h, &b, number).await?.1))
}

/// The teacher's words for one task of a version.
#[derive(Deserialize)]
pub struct CorrectReq {
    /// The task.
    pub task: OwnTask,
}

/// `PUT /api/classes/{id}/homework/{hid}/versions/{number}`: one task corrected by hand. A finished
/// version keeps its approval - the teacher has just read it.
pub async fn correct(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id, number)): Path<(Uuid, Uuid, i16)>,
    Json(req): Json<CorrectReq>,
) -> ApiResult<Json<TasksPage>> {
    let (school_id, h, b) = own(&state, &cu, class_id, id).await?;
    let (v, _) = page(&state, school_id, &h, &b, number).await?;
    if v.status != "done" {
        return Err(ApiError::bad("version_not_ready"));
    }
    let (_, tasks, _) = group(&b, number);
    let clean = |l: Vec<String>| -> Vec<String> {
        l.iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    };
    let t = OwnTask {
        n: req.task.n,
        instruction: req.task.instruction.trim().to_string(),
        steps: clean(req.task.steps),
        hints: clean(req.task.hints),
    };
    // The length only: what the tasks must keep is the teacher's own judgement here.
    let fits = !t.instruction.is_empty()
        && t.instruction.chars().count() <= 4_000
        && t.steps.len() + t.hints.len() <= 20
        && t.steps
            .iter()
            .chain(&t.hints)
            .all(|s| s.chars().count() <= 500);
    if !fits || !tasks.iter().any(|c| c.n == t.n) {
        return Err(ApiError::bad("invalid_homework"));
    }
    let all = merge(&own_tasks(&v.materials), vec![t]);
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    versions::set_materials(&mut tx, v.id, &materials(&all), None).await?;
    tx.commit().await?;
    Ok(Json(page(&state, school_id, &h, &b, number).await?.1))
}

/// `POST /api/classes/{id}/homework/{hid}/versions`: "Przygotuj" and "Przygotuj ponownie"; pupils
/// who have begun keep the tasks they got.
pub async fn prepare(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
    Json(req): Json<PrepareReq>,
) -> ApiResult<Json<HomeworkVersions>> {
    let (school_id, h, _) = own(&state, &cu, class_id, id).await?;
    if !h.adapt {
        return Err(ApiError::bad("homework_not_adapted"));
    }
    let of = Of::Homework(h.id);
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let made = versions::all(&mut tx, of).await?;
    let begun = started(&mut tx, h.id).await?;
    let asked = |p: &Profile| req.numbers.as_ref().is_none_or(|l| l.contains(&p.number));
    for p in profiles::of_class(&mut tx, class_id).await? {
        if !wants(&p) || begun.contains(&p.number) || !asked(&p) {
            continue;
        }
        match made.iter().find(|v| v.seat_id == p.seat_id) {
            // Goes on from the tasks it has, unless the profile changed.
            Some(v) if v.status == "failed" && v.needs == p.needs && v.note == p.note => {
                versions::retry(&mut tx, v.id).await?;
            }
            Some(v) if req.numbers.is_none() && v.status != "failed" => {}
            _ => versions::enqueue(&mut tx, school_id, of, &p).await?,
        }
    }
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "pupil_versions_queued",
        json!({ "homework_id": id, "numbers": req.numbers }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(&state, &cu, school_id, &h).await?))
}

/// `POST /api/classes/{id}/homework/{hid}/versions/approve`.
pub async fn approve(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
    Json(req): Json<ApproveReq>,
) -> ApiResult<Json<HomeworkVersions>> {
    let (school_id, h, _) = own(&state, &cu, class_id, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let of = Of::Homework(h.id);
    let n = versions::approve(&mut tx, of, req.numbers.as_deref(), req.approved).await?;
    if n > 0 {
        let event = if req.approved {
            "pupil_versions_approved"
        } else {
            "pupil_versions_withdrawn"
        };
        let detail = json!({ "homework_id": id, "numbers": req.numbers, "changed": n });
        db::audit::record(&mut tx, Some(school_id), Some(cu.user.id), event, detail).await?;
    }
    tx.commit().await?;
    Ok(Json(view(&state, &cu, school_id, &h).await?))
}

/// The tasks a pupil starts with: their approved version, whole; `None` - the class's.
pub async fn approved(
    conn: &mut PgConnection,
    homework_id: Uuid,
    seat_id: Uuid,
    tasks: &[Task],
) -> Result<Option<Value>, db::DbError> {
    let v = versions::of_seat(conn, Of::Homework(homework_id), seat_id).await?;
    Ok(v.filter(|v| v.status == "done" && v.approved_at.is_some())
        .map(|v| json!(apply(tasks, &own_tasks(&v.materials)))))
}

/// The teacher saved other tasks or another key: each version keeps the tasks that are still the
/// same, and the rest must be made again before it can be approved.
pub async fn tasks_changed(
    conn: &mut PgConnection,
    homework_id: Uuid,
    old: &Built,
    new: &Built,
) -> Result<(), db::DbError> {
    if old.variants == new.variants && old.key == new.key {
        return Ok(());
    }
    for v in versions::all(conn, Of::Homework(homework_id)).await? {
        let Some(p) = profiles::of_seat(conn, v.seat_id).await? else {
            continue;
        };
        let (_, was, was_key) = group(old, p.number);
        let (_, now, now_key) = group(new, p.number);
        if was == now && was_key == now_key {
            continue;
        }
        let left = still_valid((was, was_key), (now, now_key), &own_tasks(&v.materials));
        // A waiting version is made from the new tasks anyway; one being made right now is not.
        let waits = v.status == "queued" || v.status == "paste";
        let whole = left.len() == now.len() && v.status == "done";
        let why = (!whole && !waits).then_some("tasks_changed");
        versions::set_materials(conn, v.id, &materials(&left), why).await?;
    }
    Ok(())
}

/// One pasted task list against the class's tasks: which are good, and the first reason for the rest.
pub(super) fn good_tasks(
    h: &Homework,
    b: &Built,
    number: i16,
    own: Vec<OwnTask>,
) -> (Vec<OwnTask>, Option<String>) {
    let (_, tasks, key) = group(b, number);
    let all: Vec<u16> = tasks.iter().map(|t| t.n).collect();
    let test = is_test(&h.source);
    let class = source(tasks, key, test, &all);
    let mut reason = None;
    let good = own
        .into_iter()
        .filter_map(|o| {
            let t = class["tasks"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|t| t["n"] == o.n)?;
            let o = tidy(t, test, o);
            match check_task(t, &o) {
                Ok(()) => Some(o),
                Err(e) => {
                    reason.get_or_insert(format!("zadanie {}: {e}", o.n));
                    None
                }
            }
        })
        .collect();
    (good, reason)
}
