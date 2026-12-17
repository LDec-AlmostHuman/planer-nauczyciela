//! Anonymous class profile for the studio (no student names - CR-01).

use super::validate;
use crate::auth::CurrentUser;
use crate::error::ApiResult;
use crate::routes::class_access::{load_owned, school_of};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::studio::ClassProfile;
use uuid::Uuid;

/// Save the anonymous studio profile of an own class (no student names - CR-01).
pub async fn set_profile(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
    Json(p): Json<ClassProfile>,
) -> ApiResult<Json<ClassProfile>> {
    validate::profile(&p)?;
    load_owned(&state, &cu, class_id).await?;
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::profile::set(&mut tx, class_id, &p).await?;
    tx.commit().await?;
    Ok(Json(p))
}
