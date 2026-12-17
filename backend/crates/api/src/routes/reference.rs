//! Reference codes and school years (labels are translated in the frontend).

use crate::error::ApiResult;
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Codes for selects plus the embedded school years.
pub async fn reference(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let c = catalog::catalog();
    // Phase 25 stage 3d (2026-12-11): the class subjects with a podstawa loaded, per school type
    // (a variant's key counts for its subjects: `jezyk_obcy.bs11` for every language in bs1).
    // The documents are shared by every school, so no tenant is needed to read them.
    let mut conn = state.db.acquire().await.map_err(db::DbError::from)?;
    let mut podstawa: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    // Stage 4a: a document of a primary text counts for both primary class school types.
    for (key, text) in db::curriculum::loaded(&mut conn).await? {
        for school_type in catalog::primary::class_school_types(&text) {
            let list = podstawa.entry(school_type.to_string()).or_default();
            for s in catalog::variants::class_subjects(&key) {
                if !list.contains(&s) {
                    list.push(s);
                }
            }
        }
    }
    for list in podstawa.values_mut() {
        list.sort_by_key(|s| c.subjects.iter().position(|x| x == s));
    }
    Ok(Json(json!({
        "school_types": c.school_types,
        "study_forms": c.study_forms,
        "voivodeships": c.voivodeships,
        "subjects": c.subjects,
        "qualifications": c.qualifications,
        "readings": c.readings,
        "variants": c.variants,
        "new_text_from": c.new_text_from,
        "early_grades": c.early_grades,
        // Phase 25 stage 4d: the move dialog's level for an old variant.
        "new_text_levels": c.new_text_levels,
        "podstawa_subjects": podstawa,
        "school_years": calendar::years::infos(),
    })))
}
