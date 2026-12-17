//! Consequences of an edit (Phase 09): preview before saving, dismiss a place ("this is fine"),
//! or let AI fix the target item with the change as instruction.

use super::access::{DesignView, load, view};
use super::materials::{MaterialReq, checked, known};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::studio::Impact;
use domain::studio::impact::detect;
use domain::studio::items::{items, text};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

/// Items of `kind` whose content differs between `old` and `new`.
pub fn changed_paths(kind: &str, old: &Value, new: &Value) -> Vec<String> {
    let after = items(kind, new);
    items(kind, old)
        .into_iter()
        .filter(|(p, v)| {
            after
                .iter()
                .find(|(q, _)| q == p)
                .is_none_or(|(_, w)| w != v)
        })
        .map(|(p, _)| p)
        .collect()
}

/// Stored impacts after an edit: places the teacher just edited count as checked, new impacts
/// are added (no duplicates).
pub fn merge(
    mut stored: Vec<Impact>,
    kind: &str,
    changed: &[String],
    new: &[Impact],
) -> Vec<Impact> {
    stored.retain(|i| !(i.target.kind == kind && changed.contains(&i.target.path)));
    for i in new {
        if !stored.iter().any(|s| s.id == i.id) {
            stored.push(i.clone());
        }
    }
    stored
}

/// Preview of an edit's impacts (nothing is saved).
#[derive(Deserialize)]
pub struct PreviewReq {
    kind: String,
    #[serde(flatten)]
    body: MaterialReq,
}

/// Impacts of a not yet saved edit.
pub async fn preview(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<PreviewReq>,
) -> ApiResult<Json<Vec<Impact>>> {
    known(&req.kind)?;
    checked(&req.kind, &req.body.content)?;
    let (school_id, _) = load(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let all = db::studio::materials::list(&mut tx, id).await?;
    tx.commit().await?;
    let old = all
        .iter()
        .find(|m| m.kind == req.kind)
        .ok_or(ApiError::NOT_FOUND)?;
    let pairs: Vec<(String, Value)> = all
        .iter()
        .map(|m| (m.kind.clone(), m.content.clone()))
        .collect();
    Ok(Json(detect(
        &req.kind,
        &old.content,
        &req.body.content,
        &pairs,
    )))
}

async fn take(
    state: &AppState,
    cu: &CurrentUser,
    id: Uuid,
    impact_id: &str,
) -> ApiResult<(Uuid, Impact, Vec<Impact>)> {
    let (school_id, design) = load(state, cu, id).await?;
    let mut rest = design.impacts;
    let pos = rest
        .iter()
        .position(|i| i.id == impact_id)
        .ok_or(ApiError::bad("impact_missing"))?;
    let impact = rest.remove(pos);
    Ok((school_id, impact, rest))
}

/// The teacher checked the place - nothing to change.
pub async fn dismiss(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, impact_id)): Path<(Uuid, String)>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, _, rest) = take(&state, &cu, id, &impact_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::designs::set_impacts(&mut tx, id, &rest).await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}

/// Let AI update the target item so it matches the edit.
pub async fn fix(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, impact_id)): Path<(Uuid, String)>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, impact, rest) = take(&state, &cu, id, &impact_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let target = db::studio::materials::get(&mut tx, id, &impact.target.kind)
        .await?
        .ok_or(ApiError::bad("impact_missing"))?;
    if target.locked || target.locked_items.contains(&impact.target.path) {
        return Err(ApiError::bad("item_locked"));
    }
    if target.content.pointer(&impact.target.path).is_none() {
        return Err(ApiError::bad("impact_missing"));
    }
    let source = db::studio::materials::get(&mut tx, id, &impact.source.kind).await?;
    let source_text = source
        .as_ref()
        .and_then(|m| m.content.pointer(&impact.source.path))
        .map(text)
        .unwrap_or_default();
    let change = match (&impact.token, &impact.replacement) {
        (Some(t), Some(r)) => format!("Nauczyciel zmienił „{t}” na „{r}”. "),
        (Some(t), None) => format!("Nauczyciel zmienił element, w którym było „{t}”. "),
        _ => String::new(),
    };
    let note = format!(
        "{change}Dostosuj ten element do zmienionego elementu ({}{}):\n{source_text}",
        impact.source.kind, impact.source.path
    );
    let instruction =
        json!({ "path": impact.target.path, "note": note.chars().take(3000).collect::<String>() });
    db::studio::jobs::enqueue(
        &mut tx,
        school_id,
        id,
        "item",
        Some(&impact.target.kind),
        Some(&instruction),
    )
    .await?;
    db::studio::designs::set_impacts(&mut tx, id, &rest).await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}
