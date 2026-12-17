//! Phase 23 Stage 2, step H3: the class's homework on the teacher's side - the list with how far
//! the pupils are, a homework with its tasks and key, the teacher's changes (tasks and key only
//! until a pupil starts), "Zadaj" with its window, taking back one nobody started, deleting.
//! New homework comes from `teacher_new.rs`. The class's own teacher only; behind `homework`.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, school_of};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use chrono::{DateTime, Utc};
use db::homework::assignments::{Changes, Counts, Homework};
use domain::homework::task::{Built, Content, KeyVariant, Variant, validate};
use domain::homework::window;
use domain::studio::GradeStep;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

/// Flag on and the class is the user's own; the school.
pub(crate) async fn guard(state: &AppState, cu: &CurrentUser, class_id: Uuid) -> ApiResult<Uuid> {
    if !state.config.homework {
        return Err(ApiError::NOT_FOUND);
    }
    load_owned(state, cu, class_id).await?;
    school_of(cu)
}

/// A homework in the class's list.
#[derive(Serialize)]
pub struct Item {
    /// Id.
    pub id: Uuid,
    /// Title.
    pub title: String,
    /// worksheet | quiz | test | exam.
    pub source: String,
    /// The pack it came from.
    pub design_id: Option<Uuid>,
    /// From.
    pub opens_at: Option<DateTime<Utc>>,
    /// Until.
    pub closes_at: Option<DateTime<Utc>>,
    /// Time limit.
    pub minutes: Option<i16>,
    /// Copy and paste blocked.
    pub block_paste: bool,
    /// Step A5: "dostosuj do uczniów".
    pub adapt: bool,
    /// Minutes added for pupils with "więcej czasu".
    pub extra_minutes: Option<i16>,
    /// Given to the class.
    pub given_at: Option<DateTime<Utc>>,
    /// Pupils who started.
    pub started: i64,
    /// Handed in.
    pub submitted: i64,
    /// Returned with a grade.
    pub returned: i64,
}

fn item(h: &Homework, c: Counts) -> Item {
    Item {
        id: h.id,
        title: h.title.clone(),
        source: h.source.clone(),
        design_id: h.design_id,
        opens_at: h.opens_at,
        closes_at: h.closes_at,
        minutes: h.minutes,
        block_paste: h.block_paste,
        adapt: h.adapt,
        extra_minutes: h.extra_minutes,
        given_at: h.given_at,
        started: c.started,
        submitted: c.submitted,
        returned: c.returned,
    }
}

/// One homework with its tasks and key.
#[derive(Serialize)]
pub struct View {
    /// The list's fields.
    #[serde(flatten)]
    pub item: Item,
    /// Instructions.
    pub intro: String,
    /// Groups of tasks.
    pub variants: Vec<Variant>,
    /// The key.
    pub key: Vec<KeyVariant>,
    /// A sprawdzian's scale.
    pub scale: Vec<GradeStep>,
    /// A pupil has started: the tasks and the key stay as they are.
    pub locked: bool,
}

/// The stored homework as a `Built` (title, content, key, time limit).
pub(crate) fn built(h: &Homework) -> ApiResult<Built> {
    let content: Content =
        serde_json::from_value(h.content.clone()).map_err(|_| ApiError::INTERNAL)?;
    let key: Vec<KeyVariant> =
        serde_json::from_value(h.answer_key.clone()).map_err(|_| ApiError::INTERNAL)?;
    Ok(Built {
        title: h.title.clone(),
        intro: content.intro,
        variants: content.variants,
        key,
        scale: content.scale,
        minutes: h.minutes.and_then(|m| u16::try_from(m).ok()),
    })
}

async fn counts_of(state: &AppState, school_id: Uuid, h: &Homework) -> ApiResult<Counts> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let all = db::homework::assignments::counts(&mut tx, h.class_id).await?;
    tx.commit().await?;
    Ok(all
        .into_iter()
        .find(|(id, _)| *id == h.id)
        .map(|(_, c)| c)
        .unwrap_or_default())
}

/// The view of a stored homework.
pub(super) async fn view_of(state: &AppState, school_id: Uuid, h: &Homework) -> ApiResult<View> {
    let c = counts_of(state, school_id, h).await?;
    let b = built(h)?;
    Ok(View {
        item: item(h, c),
        intro: b.intro,
        variants: b.variants,
        key: b.key,
        scale: b.scale,
        locked: c.started > 0,
    })
}

pub(crate) async fn load(
    state: &AppState,
    school_id: Uuid,
    class_id: Uuid,
    id: Uuid,
) -> ApiResult<Homework> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let h = db::homework::assignments::get(&mut tx, class_id, id).await?;
    tx.commit().await?;
    h.ok_or(ApiError::NOT_FOUND)
}

/// The class's homework and how many pupils have numbers.
#[derive(Serialize)]
pub struct ListResp {
    /// Newest first.
    pub items: Vec<Item>,
    /// Register numbers of the class.
    pub seats: usize,
}

/// `GET /api/classes/{id}/homework`.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
) -> ApiResult<Json<ListResp>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let all = db::homework::assignments::of_class(&mut tx, class_id).await?;
    let counts = db::homework::assignments::counts(&mut tx, class_id).await?;
    let seats = db::homework::seats::list(&mut tx, class_id).await?.len();
    tx.commit().await?;
    let items = all
        .iter()
        .map(|h| {
            let c = counts.iter().find(|(id, _)| *id == h.id).map(|(_, c)| *c);
            item(h, c.unwrap_or_default())
        })
        .collect();
    Ok(Json(ListResp { items, seats }))
}

/// `GET /api/classes/{id}/homework/{hid}`.
pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<View>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let h = load(&state, school_id, class_id, id).await?;
    Ok(Json(view_of(&state, school_id, &h).await?))
}

/// The teacher's changes.
#[derive(Deserialize)]
pub struct UpdateReq {
    /// Title.
    pub title: String,
    /// Instructions.
    #[serde(default)]
    pub intro: String,
    /// Groups of tasks.
    pub variants: Vec<Variant>,
    /// The key.
    pub key: Vec<KeyVariant>,
    /// A sprawdzian's scale.
    #[serde(default)]
    pub scale: Vec<GradeStep>,
    /// From.
    pub opens_at: Option<DateTime<Utc>>,
    /// Until.
    pub closes_at: Option<DateTime<Utc>>,
    /// Time limit.
    pub minutes: Option<i16>,
    /// Copy and paste blocked.
    pub block_paste: bool,
    /// Step A5: "dostosuj do uczniów".
    #[serde(default)]
    pub adapt: bool,
    /// Minutes added for pupils with "więcej czasu".
    #[serde(default)]
    pub extra_minutes: Option<i16>,
}

/// `PUT /api/classes/{id}/homework/{hid}` - the tasks and the key only until a pupil starts; the
/// window of a given homework stays valid (it can be extended, not broken).
pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateReq>,
) -> ApiResult<Json<View>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let h = load(&state, school_id, class_id, id).await?;
    let old = built(&h)?;
    let b = Built {
        title: req.title.trim().to_string(),
        intro: req.intro.trim().to_string(),
        variants: req.variants,
        key: req.key,
        scale: req.scale,
        minutes: old.minutes,
    };
    validate(&b).map_err(ApiError::bad)?;
    if !window::valid_minutes(req.minutes) {
        return Err(ApiError::bad("invalid_minutes"));
    }
    if req.extra_minutes.is_some_and(|m| !(0..=300).contains(&m)) {
        return Err(ApiError::bad("invalid_minutes"));
    }
    if h.given_at.is_some() {
        window::check(req.opens_at, req.closes_at, req.minutes, Utc::now())
            .map_err(ApiError::bad)?;
    }
    let started = counts_of(&state, school_id, &h).await?.started > 0;
    if started && (b.variants != old.variants || b.key != old.key || b.intro != old.intro) {
        return Err(ApiError::bad("homework_started"));
    }
    let content = serde_json::to_value(b.content()).map_err(|_| ApiError::INTERNAL)?;
    let key = serde_json::to_value(&b.key).map_err(|_| ApiError::INTERNAL)?;
    let changes = Changes {
        title: &b.title,
        content: &content,
        answer_key: &key,
        opens_at: req.opens_at,
        closes_at: req.closes_at,
        minutes: req.minutes,
        block_paste: req.block_paste,
        adapt: req.adapt && state.config.adaptation,
        extra_minutes: req.extra_minutes,
    };
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::homework::assignments::update(&mut tx, h.id, &changes).await?;
    crate::routes::adapt::homework_versions::tasks_changed(&mut tx, h.id, &old, &b).await?;
    let h = db::homework::assignments::get(&mut tx, class_id, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok(Json(view_of(&state, school_id, &h).await?))
}

/// `POST /api/classes/{id}/homework/{hid}/give` - "Zadaj": pupils see it in its window.
pub async fn give(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<View>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let h = load(&state, school_id, class_id, id).await?;
    validate(&built(&h)?).map_err(ApiError::bad)?;
    window::check(h.opens_at, h.closes_at, h.minutes, Utc::now()).map_err(ApiError::bad)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if h.given_at.is_none() {
        db::homework::assignments::set_given(&mut tx, h.id, Some(Utc::now())).await?;
        let detail = json!({ "class_id": class_id, "homework_id": h.id, "source": h.source });
        db::audit::record(
            &mut tx,
            Some(school_id),
            Some(cu.user.id),
            "homework_given",
            detail,
        )
        .await?;
    }
    let h = db::homework::assignments::get(&mut tx, class_id, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok(Json(view_of(&state, school_id, &h).await?))
}

/// `DELETE /api/classes/{id}/homework/{hid}/give` - take back a homework nobody started.
pub async fn take_back(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<View>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let h = load(&state, school_id, class_id, id).await?;
    if counts_of(&state, school_id, &h).await?.started > 0 {
        return Err(ApiError::bad("homework_started"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::homework::assignments::set_given(&mut tx, h.id, None).await?;
    let h = db::homework::assignments::get(&mut tx, class_id, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok(Json(view_of(&state, school_id, &h).await?))
}

/// `DELETE /api/classes/{id}/homework/{hid}` - the homework and every pupil's work on it.
pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<serde_json::Value>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let h = load(&state, school_id, class_id, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::homework::assignments::delete(&mut tx, h.id).await?;
    let detail = json!({ "class_id": class_id, "homework_id": h.id });
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "homework_deleted",
        detail,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "deleted": true })))
}
