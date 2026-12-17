//! Requirement map of a programme (Phase 10): which lessons introduce, practise and check each
//! requirement, done marks and gaps; official texts from the podstawa the class follows.

use crate::auth::CurrentUser;
use crate::error::ApiResult;
use crate::routes::programme_access::readable;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::plan::map::{MapLesson, RequirementMap, build};
use uuid::Uuid;

/// The map.
pub async fn map(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<RequirementMap>> {
    let (p, class) = readable(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    let lessons = db::lessons::list(&mut tx, id).await?;
    let doc = crate::podstawa::document_for(&mut tx, &(&class).into()).await?;
    let official = match &doc {
        Some(d) => db::curriculum::requirements(&mut tx, d.id).await?,
        None => vec![],
    };
    tx.commit().await?;
    let rows: Vec<MapLesson> = lessons
        .iter()
        .map(|l| MapLesson {
            seq: l.seq,
            done: l.status == "done",
            requirements: &l.requirements,
        })
        .collect();
    Ok(Json(build(&rows, &|code| {
        official
            .iter()
            .find(|o| o.code == code)
            .map(|o| o.text.clone())
    })))
}
