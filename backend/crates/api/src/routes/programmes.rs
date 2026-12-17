//! Programme API: prompt -> outline -> teacher edit/approve -> lessons (gated).

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, load_readable};
use crate::routes::programme_access::{ProgrammeView, owned, view};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::generation::{Unit, assign_ranges};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

/// Programme of a class (`null` when none yet).
pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
) -> ApiResult<Json<Option<ProgrammeView>>> {
    let class = load_readable(&state, &cu, class_id).await?;
    let mut tx = db::tenant_tx(&state.db, cu.school_id().ok_or(ApiError::FORBIDDEN)?).await?;
    let p = db::programmes::by_class(&mut tx, class_id).await?;
    tx.commit().await?;
    match p {
        Some(p) => Ok(Json(Some(view(&state, p, &class).await?))),
        None => Ok(Json(None)),
    }
}

/// Prompt request. Phase 21: "Utwórz nowy rozkład" sends the semester, the total hours, the
/// scope and the assumptions instead of a prompt (`programme_scope`).
#[derive(Deserialize)]
pub struct PromptReq {
    #[serde(default)]
    prompt: String,
    /// Lessons kept free as a time reserve (Phase 10).
    #[serde(default)]
    reserve: u32,
    #[serde(flatten)]
    scope: crate::routes::programme_scope::ScopeReq,
    /// Phase 22 (B5): the plan in the teacher's own ChatGPT or Claude chat (`None`: as it was).
    #[serde(default)]
    via_chat: Option<bool>,
}

async fn start(
    state: &AppState,
    cu: &CurrentUser,
    class_id: Uuid,
    req: &PromptReq,
) -> ApiResult<Json<Option<ProgrammeView>>> {
    let class = load_owned(state, cu, class_id).await?;
    let school_id = cu.school_id().ok_or(ApiError::FORBIDDEN)?;
    let start = crate::routes::programme_scope::resolve(
        &class,
        req.prompt.trim(),
        req.reserve,
        &req.scope,
    )?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if let Some(p) = db::programmes::by_class(&mut tx, class_id).await?
        && db::jobs::busy(&mut tx, p.id).await?
    {
        return Err(ApiError::bad("programme_busy"));
    }
    let id = db::programmes::reset(&mut tx, school_id, class_id, &start.as_db()).await?;
    if let Some(on) = req.via_chat {
        db::plan_chat::set_mode(&mut tx, id, on).await?;
    }
    db::jobs::enqueue(&mut tx, school_id, id, "outline", None).await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "outline_requested",
        json!({ "programme_id": id }),
    )
    .await?;
    let p = db::programmes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(Some(view(state, p, &class).await?)))
}

/// Create or replace the programme and queue the outline.
pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
    Json(req): Json<PromptReq>,
) -> ApiResult<Json<Option<ProgrammeView>>> {
    start(&state, &cu, class_id, &req).await
}

/// Regenerate the outline with the same prompt (Phase 21: the same semester and brief).
pub async fn regenerate(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Option<ProgrammeView>>> {
    let (p, _) = owned(&state, &cu, id).await?;
    let req = PromptReq {
        prompt: p.prompt.clone(),
        reserve: u32::try_from(p.reserve).unwrap_or(0),
        scope: crate::routes::programme_scope::ScopeReq::again(&p),
        via_chat: None,
    };
    start(&state, &cu, p.class_id, &req).await
}

/// Outline edit request.
#[derive(Deserialize)]
pub struct OutlineReq {
    units: Vec<Unit>,
}

/// Teacher edits the outline (sum must equal the lessons of the plan: slots minus reserve).
pub async fn update_outline(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<OutlineReq>,
) -> ApiResult<Json<ProgrammeView>> {
    let (p, class) = owned(&state, &cu, id).await?;
    let mut outline = p.outline.clone().ok_or(ApiError::bad("outline_missing"))?;
    if p.status != "outline_ready" {
        return Err(ApiError::bad("programme_busy"));
    }
    let schedule = calendar::compute(&class.input.calendar)?;
    // Phase 10: the outline fills the slots the plan uses (available minus the reserve).
    let (ctx, _) = crate::generation::context::plan_context(&class, &schedule, &p);
    let mut units = req.units;
    if units.is_empty()
        || units
            .iter()
            .any(|u| u.lessons == 0 || u.title.trim().is_empty())
    {
        return Err(ApiError::bad("invalid_outline"));
    }
    if units.iter().map(|u| u.lessons).sum::<u32>() != ctx.total() {
        return Err(ApiError::bad("outline_sum_mismatch"));
    }
    assign_ranges(&mut units, &ctx);
    outline.units = units;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    db::programmes::set_outline(&mut tx, id, &outline, "outline_ready").await?;
    let p = db::programmes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(view(&state, p, &class).await?))
}

/// Approve the outline and queue one lessons job per unit.
pub async fn approve(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ProgrammeView>> {
    let (p, class) = owned(&state, &cu, id).await?;
    let outline = p.outline.clone().ok_or(ApiError::bad("outline_missing"))?;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    if p.status != "outline_ready" || db::jobs::busy(&mut tx, id).await? {
        return Err(ApiError::bad("programme_busy"));
    }
    db::lessons::clear(&mut tx, id).await?;
    db::materials::clear(&mut tx, id).await?;
    db::jobs::clear(&mut tx, id).await?;
    for u in &outline.units {
        db::jobs::enqueue(&mut tx, p.school_id, id, "lessons", Some(u.index as i32)).await?;
    }
    db::programmes::set_status(&mut tx, id, "approved").await?;
    db::audit::record(
        &mut tx,
        Some(p.school_id),
        Some(cu.user.id),
        "outline_approved",
        json!({ "programme_id": id }),
    )
    .await?;
    let p = db::programmes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(view(&state, p, &class).await?))
}
