//! Teacher endpoints of a student round (Phase 11, COMPLIANCE-REVIEW: CR-04): edit before the
//! first answer, close, hide/show an answer, QR code of the link, and the proposal from answers.

use super::access::{DesignView, load, view};
use super::rounds::{RoundReq, build, student_input};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use db::studio::rounds::Round;
use qrcode::QrCode;
use qrcode::render::svg;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

/// The design's round while it is collecting.
async fn round_of(state: &AppState, cu: &CurrentUser, id: Uuid) -> ApiResult<(Uuid, Round)> {
    let (school_id, design) = load(state, cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let round = db::studio::rounds::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    if design.status != "collecting" {
        return Err(ApiError::bad("round_closed"));
    }
    Ok((school_id, round))
}

/// Change the round before anybody answered.
pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<RoundReq>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, round) = round_of(&state, &cu, id).await?;
    let (_, design) = load(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if db::studio::rounds::count(&mut tx, id).await? > 0 {
        return Err(ApiError::bad("round_has_answers"));
    }
    let new = build(id, &design.input.topic, Some(&req), round.token)?;
    db::studio::rounds::update(&mut tx, &new).await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}

/// Stop taking answers.
pub async fn close(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, _) = round_of(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::rounds::close(&mut tx, id).await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "student_round_closed",
        json!({ "design_id": id }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}

/// Hide request.
#[derive(Deserialize)]
pub struct HideReq {
    hidden: bool,
}

/// Hide or show one answer (hidden answers never reach the AI).
pub async fn hide(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, rid)): Path<(Uuid, Uuid)>,
    Json(req): Json<HideReq>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, _) = load(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if !db::studio::rounds::set_hidden(&mut tx, id, rid, req.hidden).await? {
        return Err(ApiError::NOT_FOUND);
    }
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}

/// QR request: the full link as the browser sees it (origin + base path + `/u/{token}`).
#[derive(Deserialize)]
pub struct QrReq {
    link: String,
}

/// QR code (SVG) of the round link.
pub async fn qr(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<QrReq>,
) -> ApiResult<Response> {
    let (_, round) = round_of(&state, &cu, id).await?;
    let ok = (q.link.starts_with("https://") || q.link.starts_with("http://"))
        && q.link.len() <= 300
        && q.link.ends_with(&format!("/u/{}", round.token));
    if !ok {
        return Err(ApiError::bad("invalid_round"));
    }
    let code = QrCode::new(q.link.as_bytes()).map_err(|_| ApiError::INTERNAL)?;
    let svg = code
        .render::<svg::Color>()
        .min_dimensions(240, 240)
        .quiet_zone(true)
        .build();
    Ok(([(CONTENT_TYPE, "image/svg+xml")], svg).into_response())
}

/// Variants request.
#[derive(Deserialize)]
pub struct ProposeReq {
    #[serde(default = "one")]
    variants: u8,
}

fn one() -> u8 {
    1
}

/// Close the round, keep the anonymous summary in the design and queue the proposal.
pub async fn propose(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ProposeReq>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, round) = round_of(&state, &cu, id).await?;
    let (_, design) = load(&state, &cu, id).await?;
    let variants = if req.variants >= 3 { 3 } else { 1 };
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let answers = db::studio::rounds::responses(&mut tx, id).await?;
    let mut input = design.input.clone();
    input.student_input = Some(student_input(&round, &answers));
    db::studio::designs::set_input(&mut tx, id, &input).await?;
    db::studio::rounds::close(&mut tx, id).await?;
    db::studio::designs::set_status(&mut tx, id, "draft").await?;
    db::studio::jobs::enqueue(
        &mut tx,
        school_id,
        id,
        "proposal",
        None,
        Some(&json!({ "variants": variants })),
    )
    .await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "student_round_proposal",
        json!({ "design_id": id, "answers": answers.len() }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}
