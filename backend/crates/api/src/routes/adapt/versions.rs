//! Step A3: "Wersje dla uczniów" of a shared lesson - the list by register number, one version to
//! look at, "Przygotuj" (the missing ones, or these again), approve and take the approval back.
//! The lesson's own teacher only. What sharing a lesson queues is in `queue_for`.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::studio::access::load;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use chrono::{DateTime, Utc};
use db::PgConnection;
use db::adapt::profiles::{self, Profile};
use db::adapt::versions::{self, Of, Version};
use db::studio::designs::Design;
use domain::adapt::profile::Choices;
use domain::adapt::version::{kinds, study_set, wants_version};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

/// How the pupils' versions of a lesson stand - for the lesson's card and the class's list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct VersionCounts {
    /// Pupils whose profile asks for a version.
    pub pupils: usize,
    /// Being made (queued, running or waiting for the provider).
    pub working: usize,
    /// Waiting for the teacher's own chat.
    pub chat: usize,
    /// Made, to be approved.
    pub ready: usize,
    /// Approved - the pupils see them.
    pub approved: usize,
    /// Failed, or never made (a profile added after sharing).
    pub todo: usize,
}

pub(super) fn wants(p: &Profile) -> bool {
    wants_version(&p.needs, &p.note)
}

/// The counts of one lesson from its class's profiles.
pub fn counts(profiles: &[Profile], made: &[Version]) -> VersionCounts {
    let mut c = VersionCounts::default();
    for p in profiles {
        let v = made.iter().find(|v| v.seat_id == p.seat_id);
        if v.is_none() && !wants(p) {
            continue;
        }
        c.pupils += 1;
        match v.map(|v| (v.status.as_str(), v.approved_at.is_some())) {
            Some(("queued" | "running", _)) => c.working += 1,
            Some(("paste", _)) => c.chat += 1,
            Some(("done", false)) => c.ready += 1,
            Some(("done", true)) => c.approved += 1,
            _ => c.todo += 1,
        }
    }
    c
}

/// The counts of a lesson of a class; `None` while adapting is switched off.
pub async fn counts_of(
    state: &AppState,
    conn: &mut PgConnection,
    class_id: Uuid,
    design_id: Uuid,
) -> Result<Option<VersionCounts>, db::DbError> {
    if !state.config.adaptation {
        return Ok(None);
    }
    let all = profiles::of_class(conn, class_id).await?;
    let made = versions::all(conn, Of::Lesson(design_id)).await?;
    Ok(Some(counts(&all, &made)))
}

/// The lesson is shared (again) with these materials: the study set is kept for the versions, and
/// with `make` one version is queued per pupil whose profile asks for it. Versions made from the
/// same study set stay as they are, approved ones too; a changed one ends them all - until the
/// new ones are approved, the pupils see the class's version.
pub async fn queue_for(
    conn: &mut PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    design_id: Uuid,
    materials: &[(String, Value)],
    make: bool,
) -> Result<(), db::DbError> {
    let set = study_set(materials.iter().map(|(k, c)| (k.as_str(), c)));
    let changed =
        versions::save_study(conn, school_id, design_id, &set.unwrap_or(json!([]))).await?;
    if changed {
        versions::clear(conn, design_id).await?;
    }
    if make {
        queue_missing(conn, school_id, class_id, design_id).await?;
    }
    Ok(())
}

/// Queue a version for every pupil whose profile asks for one and who has none; failed ones are
/// tried again.
async fn queue_missing(
    conn: &mut PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    design_id: Uuid,
) -> Result<(), db::DbError> {
    let empty = versions::study(conn, design_id)
        .await?
        .is_none_or(|s| kinds(&s).is_empty());
    if empty {
        return Ok(());
    }
    let made = versions::all(conn, Of::Lesson(design_id)).await?;
    for p in profiles::of_class(conn, class_id).await? {
        match made.iter().find(|v| v.seat_id == p.seat_id) {
            Some(v) if v.status == "failed" => {
                versions::retry(conn, v.id).await?;
            }
            Some(_) => {}
            None if wants(&p) => {
                versions::enqueue(conn, school_id, Of::Lesson(design_id), &p).await?
            }
            None => {}
        }
    }
    Ok(())
}

/// The state of one version.
#[derive(Serialize)]
pub struct VersionView {
    /// Also the id of its live progress (`/api/progress/{id}`) while it runs.
    pub id: Uuid,
    /// queued | running | paste | done | failed
    pub status: String,
    /// Kinds of materials made so far.
    pub kinds: Vec<String>,
    /// The pupil sees it since.
    pub approved_at: Option<DateTime<Utc>>,
    /// The zalecenia or the note changed since it was made.
    pub outdated: bool,
    /// Error code when failed.
    pub error: Option<String>,
    /// Why the chat's answer was not taken.
    pub chat_error: Option<String>,
    /// Waits for the AI provider.
    pub paused: Option<String>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// A pupil of the list.
#[derive(Serialize)]
pub struct PupilVersion {
    /// Register number.
    pub number: i16,
    /// The zalecenia now.
    pub needs: Vec<String>,
    /// The note now.
    pub note: String,
    /// The pupil's own choices.
    pub choices: Option<Choices>,
    /// Their version; `None` - not made.
    pub version: Option<VersionView>,
    /// Step A5: has begun the homework - with the tasks they got then (a lesson: never).
    pub started: bool,
}

impl PupilVersion {
    /// A pupil of the list with their version, if any.
    pub fn new(p: Profile, v: Option<Version>, started: bool) -> Self {
        PupilVersion {
            number: p.number,
            version: v.map(|v| VersionView {
                id: v.id,
                kinds: kinds(&v.materials),
                approved_at: v.approved_at,
                outdated: v.needs != p.needs || v.note != p.note,
                status: v.status,
                error: v.error,
                chat_error: v.chat_error,
                paused: v.paused,
                updated_at: v.updated_at,
            }),
            needs: p.needs,
            note: p.note,
            choices: p.choices,
            started,
        }
    }
}

/// The list.
#[derive(Serialize)]
pub struct VersionsView {
    /// Topic.
    pub topic: String,
    /// Class.
    pub class_id: Uuid,
    /// The lesson is shared now.
    pub shared: bool,
    /// The study set's kinds (empty: the lesson has none of them).
    pub kinds: Vec<String>,
    /// The versions are made in the teacher's own chat.
    pub chat: bool,
    /// Pupils whose profile asks for a version, or who have one, by number.
    pub pupils: Vec<PupilVersion>,
}

/// The design, its school and its class, when adapting is on and the lesson is the user's.
pub(super) async fn own(
    state: &AppState,
    cu: &CurrentUser,
    id: Uuid,
) -> ApiResult<(Uuid, Design, Uuid)> {
    if !state.config.adaptation {
        return Err(ApiError::NOT_FOUND);
    }
    let (school_id, design) = load(state, cu, id).await?;
    let class_id = design
        .input
        .class_id
        .ok_or(ApiError::bad("share_no_class"))?;
    Ok((school_id, design, class_id))
}

pub(super) async fn view(
    state: &AppState,
    cu: &CurrentUser,
    school_id: Uuid,
    design: &Design,
    class_id: Uuid,
) -> ApiResult<VersionsView> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let shared = db::pupils::shared(&mut tx, design.id).await?.is_some();
    let study = versions::study(&mut tx, design.id).await?;
    let all = profiles::of_class(&mut tx, class_id).await?;
    let mut made = versions::all(&mut tx, Of::Lesson(design.id)).await?;
    let chat = design.via_chat
        || crate::ai::is_chat(&mut tx, &state.config.kit_ai, school_id, cu.user.id).await?;
    tx.commit().await?;
    let mut pupils = Vec::new();
    for p in all {
        let at = made.iter().position(|v| v.seat_id == p.seat_id);
        let v = at.map(|i| made.swap_remove(i));
        if v.is_none() && !wants(&p) {
            continue;
        }
        pupils.push(PupilVersion::new(p, v, false));
    }
    Ok(VersionsView {
        topic: design.input.topic.clone(),
        class_id,
        shared,
        kinds: study.as_ref().map(kinds).unwrap_or_default(),
        chat,
        pupils,
    })
}

/// `GET /api/studio/designs/{id}/versions`.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<VersionsView>> {
    let (school_id, design, class_id) = own(&state, &cu, id).await?;
    Ok(Json(view(&state, &cu, school_id, &design, class_id).await?))
}

/// One version to look at, beside the class's.
#[derive(Serialize)]
pub struct VersionPage {
    /// Register number.
    pub number: i16,
    /// The version's materials with their answers.
    pub materials: Value,
    /// The class's, with theirs.
    pub class: Value,
}

/// `GET /api/studio/designs/{id}/versions/{number}`.
pub async fn one(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, number)): Path<(Uuid, i16)>,
) -> ApiResult<Json<VersionPage>> {
    let (school_id, _, class_id) = own(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let seat = db::homework::seats::by_number(&mut tx, class_id, number)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let v = versions::of_seat(&mut tx, Of::Lesson(id), seat.id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let study = versions::study(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Json(VersionPage {
        number,
        materials: v.materials,
        class: study.unwrap_or(json!([])),
    }))
}

/// Which pupils.
#[derive(Deserialize)]
pub struct PrepareReq {
    /// These again, from their profile as it is now; none - everyone without a version.
    #[serde(default)]
    pub numbers: Option<Vec<i16>>,
}

/// `POST /api/studio/designs/{id}/versions`: "Przygotuj" and "Przygotuj ponownie".
pub async fn prepare(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<PrepareReq>,
) -> ApiResult<Json<VersionsView>> {
    let (school_id, design, class_id) = own(&state, &cu, id).await?;
    // A lesson shared before versions existed has no study set yet: it is the pack as shared,
    // unless the pack changed since ("Zaktualizuj" then shares it again, with the versions).
    let now = crate::routes::studio::share::pack_now(&state, school_id, &design).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let shared = db::pupils::shared(&mut tx, id)
        .await?
        .ok_or(ApiError::bad("versions_not_shared"))?;
    if versions::study(&mut tx, id).await?.is_none() {
        let (view, full) = now.ok_or(ApiError::bad("versions_lesson_changed"))?;
        if view != shared.materials {
            return Err(ApiError::bad("versions_lesson_changed"));
        }
        queue_for(&mut tx, school_id, class_id, id, &full, false).await?;
    }
    let study = versions::study(&mut tx, id).await?.unwrap_or(json!([]));
    if kinds(&study).is_empty() {
        return Err(ApiError::bad("versions_no_study"));
    }
    match &req.numbers {
        None => queue_missing(&mut tx, school_id, class_id, id).await?,
        Some(numbers) => {
            let made = versions::all(&mut tx, Of::Lesson(id)).await?;
            for p in profiles::of_class(&mut tx, class_id)
                .await?
                .iter()
                .filter(|p| numbers.contains(&p.number) && wants(p))
            {
                // A failed one goes on from the materials it has, unless the profile changed.
                let failed = made.iter().find(|v| {
                    v.seat_id == p.seat_id
                        && v.status == "failed"
                        && v.needs == p.needs
                        && v.note == p.note
                });
                match failed {
                    Some(v) => {
                        versions::retry(&mut tx, v.id).await?;
                    }
                    None => versions::enqueue(&mut tx, school_id, Of::Lesson(id), p).await?,
                }
            }
        }
    }
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "pupil_versions_queued",
        json!({ "design_id": id, "numbers": req.numbers }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(&state, &cu, school_id, &design, class_id).await?))
}

/// The teacher's decision.
#[derive(Deserialize)]
pub struct ApproveReq {
    /// These numbers; none - every finished version ("Zatwierdź wszystkie").
    #[serde(default)]
    pub numbers: Option<Vec<i16>>,
    /// `false` takes the approval back: the pupil sees the class's version again.
    pub approved: bool,
}

/// `POST /api/studio/designs/{id}/versions/approve`.
pub async fn approve(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ApproveReq>,
) -> ApiResult<Json<VersionsView>> {
    let (school_id, design, class_id) = own(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let n = versions::approve(
        &mut tx,
        Of::Lesson(id),
        req.numbers.as_deref(),
        req.approved,
    )
    .await?;
    if n > 0 {
        db::audit::record(
            &mut tx,
            Some(school_id),
            Some(cu.user.id),
            if req.approved {
                "pupil_versions_approved"
            } else {
                "pupil_versions_withdrawn"
            },
            json!({ "design_id": id, "numbers": req.numbers, "changed": n }),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(Json(view(&state, &cu, school_id, &design, class_id).await?))
}
