//! Podstawa programowa (Phase 10): the current document for a subject and school type, and the
//! update notifications after a new version was imported (review, approve, dismiss).

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::school_of;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, Query, State};
use db::curriculum::Document;
use db::curriculum_updates::Update;
use domain::plan::curriculum::{Diff, OfficialRequirement};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

/// Document with its requirements.
#[derive(Serialize)]
pub struct Current {
    #[serde(flatten)]
    document: Document,
    requirements: Vec<OfficialRequirement>,
}

/// `?version=` - the version a class follows (Phase 25); `&variant=` - the official variant of
/// its podstawa (stage 3b); `&grade=&school_year=` - in szkoła podstawowa its text and class
/// band (stage 4a).
#[derive(Deserialize)]
pub struct VersionQuery {
    version: Option<String>,
    variant: Option<String>,
    grade: Option<u8>,
    school_year: Option<String>,
}

/// The document a class follows: its approved `version` when given and loaded, else the newest
/// one for the subject and school type (`null` when none is loaded). Phase 25: the class page
/// asked for the newest one only, so a class on an older approved version tagged lessons with
/// codes its generation did not use (`api::podstawa::document_for`).
pub async fn current(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((subject, school_type)): Path<(String, String)>,
    Query(q): Query<VersionQuery>,
) -> ApiResult<Json<Option<Current>>> {
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let (school_type, subject) = catalog::primary::document(
        &subject,
        &school_type,
        q.grade.unwrap_or(0),
        q.school_year.as_deref().unwrap_or(""),
        q.variant.as_deref(),
    );
    let approved = match q.version.as_deref().filter(|v| !v.is_empty()) {
        Some(v) => db::curriculum::by_version(&mut tx, &subject, &school_type, v).await?,
        None => None,
    };
    let document = match approved {
        Some(d) => Some(d),
        None => db::curriculum::latest(&mut tx, &subject, &school_type, None).await?,
    };
    let Some(document) = document else {
        return Ok(Json(None));
    };
    let requirements = db::curriculum::requirements(&mut tx, document.id).await?;
    tx.commit().await?;
    Ok(Json(Some(Current {
        document,
        requirements,
    })))
}

/// Pending updates the user may decide: their own classes, a school admin all (`sees_school`).
async fn visible(state: &AppState, cu: &CurrentUser) -> ApiResult<(Uuid, Vec<Update>)> {
    let school_id = school_of(cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let all = db::curriculum_updates::pending(&mut tx).await?;
    tx.commit().await?;
    let admin = crate::routes::class_access::sees_school(state, cu).await?;
    Ok((
        school_id,
        all.into_iter()
            .filter(|u| admin || u.teacher_id == cu.user.id)
            .collect(),
    ))
}

/// Pending updates.
pub async fn updates(
    State(state): State<AppState>,
    cu: CurrentUser,
) -> ApiResult<Json<Vec<Update>>> {
    Ok(Json(visible(&state, &cu).await?.1))
}

async fn one(state: &AppState, cu: &CurrentUser, id: Uuid) -> ApiResult<(Uuid, Update)> {
    let (school_id, list) = visible(state, cu).await?;
    let u = list
        .into_iter()
        .find(|u| u.id == id)
        .ok_or(ApiError::NOT_FOUND)?;
    Ok((school_id, u))
}

/// Approve: the class follows the new version; changed texts are updated in lesson tags.
pub async fn approve(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let (school_id, u) = one(&state, &cu, id).await?;
    let diff: Diff = serde_json::from_value(u.diff.clone()).unwrap_or_default();
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    for mut l in db::lessons::list(&mut tx, u.programme_id).await? {
        let mut changed = false;
        for r in &mut l.requirements {
            if let Some(c) = diff
                .changed
                .iter()
                .find(|c| Some(&c.code) == r.code.as_ref())
            {
                r.text.clone_from(&c.new);
                changed = true;
            }
        }
        if changed {
            db::lesson_plan::set_requirements(&mut tx, l.id, &l.requirements).await?;
        }
    }
    db::curriculum::set_class_version(&mut tx, u.class_id, &u.document.version).await?;
    db::curriculum_updates::decide(&mut tx, id, "approved").await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "curriculum_update_approved",
        json!({ "update_id": id }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

/// Dismiss: the plan keeps the version it follows.
pub async fn dismiss(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let (school_id, _) = one(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::curriculum_updates::decide(&mut tx, id, "dismissed").await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}
