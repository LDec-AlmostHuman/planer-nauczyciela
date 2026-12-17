//! Phase 23 Stage 1 (the pilot teacher's prototype: "Udostępnij uczniom", status "Udostępniona"): a final
//! lesson pack shared with its class. Pupils see what was shared - the pack's pupils' materials
//! without the teacher's fields (`domain::studio::pupil`) - until the teacher updates
//! ("Zaktualizuj") or withdraws it ("Cofnij udostępnienie"). Behind `FEATURE_PUPIL_MODULE`.

use super::access::load;
use super::drafts::approved_pack;
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::adapt::versions::{VersionCounts, counts_of, queue_for};
use crate::routes::class_access::load_owned;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::studio::designs::Design;
use db::studio::materials::Material;
use domain::studio::pupil::{display_code, shared_kind, view};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

/// The module is switched on (else every route of it is "not found").
pub(crate) fn enabled(state: &AppState) -> ApiResult<()> {
    if state.config.pupil_module {
        Ok(())
    } else {
        Err(ApiError::NOT_FOUND)
    }
}

/// What the pupils would get from the design now: its pupils' materials as `[{kind, content}]`
/// - `None` until the pack is final (final documents built, every material still approved, no
///   file with an error - "Gotowa" on the class page) or when it has nothing for pupils.
pub(crate) async fn pupil_pack(
    state: &AppState,
    school_id: Uuid,
    design: &Design,
) -> ApiResult<Option<Value>> {
    if design.final_at.is_none() {
        return Ok(None);
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let materials = db::studio::materials::list(&mut tx, design.id).await?;
    tx.commit().await?;
    Ok(pupil_view(design, materials))
}

/// `pupil_pack` with the same materials as the teacher has them (`(kind, content)`) - the answers
/// make the key of the pupils' versions (Phase 23 Stage 3).
pub(crate) async fn pack_now(
    state: &AppState,
    school_id: Uuid,
    design: &Design,
) -> ApiResult<Option<(Value, Vec<(String, Value)>)>> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let materials = db::studio::materials::list(&mut tx, design.id).await?;
    tx.commit().await?;
    let full = materials
        .iter()
        .map(|m| (m.kind.clone(), m.content.clone()))
        .collect();
    Ok(pupil_view(design, materials).map(|view| (view, full)))
}

/// `pupil_pack` from the design and its materials as loaded - also the demo seed's (`portalctl`
/// shares the demo lesson with exactly what "Udostępnij uczniom" would share, so the teacher
/// does not see "Zaktualizuj" on a fresh demo).
pub fn pupil_view(design: &Design, materials: Vec<Material>) -> Option<Value> {
    design.final_at?;
    let pack = approved_pack(design, materials).ok()?;
    if pack.iter().any(|m| m.doc_error.is_some()) {
        return None;
    }
    let items: Vec<Value> = pack
        .iter()
        .filter(|m| shared_kind(&m.kind))
        .map(|m| json!({ "kind": m.kind, "content": view(&m.kind, &m.content) }))
        .collect();
    (!items.is_empty()).then_some(Value::Array(items))
}

/// A design's sharing as the teacher sees it.
#[derive(Serialize)]
pub struct ShareView {
    /// Shared (or last updated) at; `None` - not shared.
    pub shared_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Times pupils opened it.
    pub opens: i32,
    /// The pack changed since it was shared ("Zaktualizuj").
    pub changed: bool,
    /// It can be shared now (a final pack of a class).
    pub ready: bool,
    /// The class's code ("ABCD-EFGH") while it lets pupils in - for "Zobacz u ucznia"; `None`
    /// sends the teacher to the class's card to make or switch on the code.
    pub code: Option<String>,
    /// Phase 23 Stage 3: the pupils' own versions - before sharing, how many will be made;
    /// `None` while adapting is off or the lesson has no class.
    pub versions: Option<VersionCounts>,
}

async fn share_view(state: &AppState, school_id: Uuid, design: &Design) -> ApiResult<ShareView> {
    let now = pupil_pack(state, school_id, design).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let shared = db::pupils::shared(&mut tx, design.id).await?;
    let (code, versions) = match design.input.class_id {
        Some(class_id) => (
            db::pupils::code_of(&mut tx, class_id).await?,
            counts_of(state, &mut tx, class_id, design.id).await?,
        ),
        None => (None, None),
    };
    tx.commit().await?;
    let code = code
        .filter(|c| c.open(chrono::Utc::now()))
        .map(|c| display_code(&c.code));
    let ready = now.is_some() && design.input.class_id.is_some();
    Ok(match shared {
        Some(s) => ShareView {
            shared_at: Some(s.shared_at),
            opens: s.opens,
            changed: now.as_ref() != Some(&s.materials),
            ready,
            code,
            versions,
        },
        None => ShareView {
            shared_at: None,
            opens: 0,
            changed: false,
            ready,
            code,
            versions,
        },
    })
}

/// `GET /api/studio/designs/{id}/share`.
pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ShareView>> {
    enabled(&state)?;
    let (school_id, design) = load(&state, &cu, id).await?;
    Ok(Json(share_view(&state, school_id, &design).await?))
}

/// Phase 23 Stage 3: whether sharing also queues the pupils' versions - with a paid key the page
/// asks for the cost's tick first, and without it shares the lesson alone.
#[derive(Deserialize)]
pub struct ShareReq {
    /// Make them (as when nothing is sent).
    pub versions: bool,
}

/// `POST /api/studio/designs/{id}/share`: "Udostępnij uczniom", or "Zaktualizuj" what pupils
/// see. Only a final pack of the teacher's own class.
pub async fn share(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    body: Option<Json<ShareReq>>,
) -> ApiResult<Json<ShareView>> {
    enabled(&state)?;
    let (school_id, design) = load(&state, &cu, id).await?;
    let class_id = design
        .input
        .class_id
        .ok_or(ApiError::bad("share_no_class"))?;
    load_owned(&state, &cu, class_id).await?;
    let (pack, full) = pack_now(&state, school_id, &design)
        .await?
        .ok_or(ApiError::bad("share_not_ready"))?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let again = db::pupils::shared(&mut tx, id).await?.is_some();
    db::pupils::share(&mut tx, school_id, class_id, id, &design.input.topic, &pack).await?;
    if state.config.adaptation {
        let make = body.is_none_or(|b| b.versions);
        queue_for(&mut tx, school_id, class_id, id, &full, make).await?;
    }
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        if again {
            "lesson_share_updated"
        } else {
            "lesson_shared"
        },
        json!({ "design_id": id, "class_id": class_id }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(share_view(&state, school_id, &design).await?))
}

/// `DELETE /api/studio/designs/{id}/share`: "Cofnij udostępnienie" - pupils no longer see it.
pub async fn unshare(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ShareView>> {
    enabled(&state)?;
    let (school_id, design) = load(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if db::pupils::unshare(&mut tx, id).await? {
        db::audit::record(
            &mut tx,
            Some(school_id),
            Some(cu.user.id),
            "lesson_unshared",
            json!({ "design_id": id }),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(Json(share_view(&state, school_id, &design).await?))
}
