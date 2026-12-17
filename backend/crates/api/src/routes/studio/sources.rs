//! Teacher's source library: pasted text, uploaded files (text extracted, file not kept), links
//! (stored as references, never fetched by the portal). Request parsing is in `source_input`.

use super::source_input::{SourceReq, from_json, from_multipart};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::school_of;
use crate::state::AppState;
use axum::Json;
use axum::extract::{FromRequest, Multipart, Path, Request, State};
use axum::http::header::CONTENT_TYPE;
use db::studio::sources::{NewSource, Source};
use domain::studio::video::Video;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

/// A source with the subjects of the lessons it was used in (Phase 27).
#[derive(Serialize)]
pub struct Listed {
    #[serde(flatten)]
    source: Source,
    subjects: Vec<String>,
}

/// The user's library (without the texts).
pub async fn list(State(state): State<AppState>, cu: CurrentUser) -> ApiResult<Json<Vec<Listed>>> {
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let all = db::studio::sources::list(&mut tx, cu.user.id).await?;
    let used = db::studio::sources::subjects(&mut tx, cu.user.id).await?;
    tx.commit().await?;
    let out = all
        .into_iter()
        .map(|source| Listed {
            subjects: used
                .iter()
                .filter(|(id, _)| *id == source.id)
                .map(|(_, s)| s.clone())
                .collect(),
            source,
        })
        .collect();
    Ok(Json(out))
}

/// Add a source: JSON (`text` / `link`) or multipart (`file`, optional `title`).
pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    req: Request,
) -> ApiResult<Json<Source>> {
    let school_id = school_of(&cu)?;
    let mut video: Option<Video> = None;
    let multipart = req
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("multipart/form-data"));
    let parsed = if multipart {
        let m = Multipart::from_request(req, &state)
            .await
            .map_err(|_| ApiError::bad("invalid_source"))?;
        from_multipart(m).await?
    } else {
        let Json(r) = Json::<SourceReq>::from_request(req, &state)
            .await
            .map_err(|_| ApiError::bad("invalid_source"))?;
        video = r.video.clone();
        if video.is_some()
            && (!state.config.multimedia
                || r.kind != "link"
                || !video.as_ref().is_some_and(Video::valid))
        {
            return Err(ApiError::bad("invalid_source"));
        }
        from_json(r)?
    };
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let new = NewSource {
        kind: parsed.kind,
        title: &parsed.title,
        url: parsed.url.as_deref(),
        file_name: parsed.file_name.as_deref(),
        content: &parsed.content,
    };
    let mut source = db::studio::sources::create(&mut tx, school_id, cu.user.id, &new).await?;
    if let Some(v) = &video {
        db::studio::sources::set_video(&mut tx, cu.user.id, source.id, Some(v)).await?;
        source.video = video.clone();
    }
    tx.commit().await?;
    Ok(Json(source))
}

/// Remove a source from the library (designs keep working without it).
pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<serde_json::Value>> {
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if !db::studio::sources::delete(&mut tx, cu.user.id, id).await? {
        return Err(ApiError::NOT_FOUND);
    }
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

/// Film metadata request (`null` clears it).
#[derive(Deserialize)]
pub struct VideoReq {
    video: Option<Video>,
}

/// Record or clear what the teacher checked about a film (Phase 12, COMPLIANCE-REVIEW: CR-03).
pub async fn set_video(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<VideoReq>,
) -> ApiResult<Json<serde_json::Value>> {
    if !state.config.multimedia {
        return Err(ApiError::bad("feature_disabled"));
    }
    if req.video.as_ref().is_some_and(|v| !v.valid()) {
        return Err(ApiError::bad("invalid_source"));
    }
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if !db::studio::sources::set_video(&mut tx, cu.user.id, id, req.video.as_ref()).await? {
        return Err(ApiError::NOT_FOUND);
    }
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}
