//! Phase 23 Stage 1 (the pilot teacher's prototype, the pupils' side): the class's card "Uczniowie" - the
//! class code pupils type or scan (made, renewed, switched off, with an optional expiry), the
//! "Sala lekcyjna" link and the lessons shared with the class, with how many times they were
//! opened. Pupils have no accounts; nothing here is about a pupil. Behind `FEATURE_PUPIL_MODULE`.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::adapt::versions::{VersionCounts, counts_of};
use crate::routes::class_access::{load_owned, load_readable, school_of};
use crate::routes::studio::share::{enabled, pupil_pack};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use domain::studio::pupil::{CODE_ALPHABET, CODE_LEN, display_code, meeting_url};
use qrcode::QrCode;
use qrcode::render::svg;
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

/// The class's code as the teacher sees it.
#[derive(Serialize)]
pub struct CodeView {
    /// "ABCD-EFGH".
    pub code: String,
    /// Switched on.
    pub active: bool,
    /// Lets pupils in now (on and not expired).
    pub open: bool,
    /// Optional end of validity.
    pub expires_at: Option<DateTime<Utc>>,
    /// "Sala lekcyjna".
    pub meeting_url: Option<String>,
    /// Made or last renewed.
    pub renewed_at: DateTime<Utc>,
}

/// A shared lesson as the teacher sees it.
#[derive(Serialize)]
pub struct SharedView {
    /// Design ("Pakiet lekcji").
    pub design_id: Uuid,
    /// Topic.
    pub topic: String,
    /// Shared or last updated.
    pub shared_at: DateTime<Utc>,
    /// Times pupils opened it (a count only).
    pub opens: i32,
    /// The plan lesson's number and date, if it is in the plan.
    pub seq: Option<i32>,
    /// Date of that lesson.
    pub date: Option<NaiveDate>,
    /// The pack changed since (or is no longer final): "Zaktualizuj".
    pub changed: bool,
    /// Phase 23 Stage 3: how the pupils' own versions stand (`None`: adapting is off).
    pub versions: Option<VersionCounts>,
}

/// The card.
#[derive(Serialize)]
pub struct PupilsView {
    /// The code, once made.
    pub code: Option<CodeView>,
    /// Lessons shared with the class, in the plan's order.
    pub lessons: Vec<SharedView>,
}

async fn pupils_view(state: &AppState, cu: &CurrentUser, class_id: Uuid) -> ApiResult<PupilsView> {
    let school_id = school_of(cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let code = db::pupils::code_of(&mut tx, class_id).await?;
    let shared = db::pupils::of_class(&mut tx, class_id).await?;
    let mut designs = Vec::new();
    for s in &shared {
        designs.push((
            db::studio::designs::get(&mut tx, s.design_id).await?,
            counts_of(state, &mut tx, class_id, s.design_id).await?,
        ));
    }
    tx.commit().await?;
    let mut lessons = Vec::new();
    for (s, (d, versions)) in shared.into_iter().zip(designs) {
        let now = match &d {
            Some(d) => pupil_pack(state, school_id, d).await?,
            None => None,
        };
        lessons.push(SharedView {
            changed: now.as_ref() != Some(&s.materials),
            design_id: s.design_id,
            topic: s.topic,
            shared_at: s.shared_at,
            opens: s.opens,
            seq: s.seq,
            date: s.date,
            versions,
        });
    }
    let now = Utc::now();
    Ok(PupilsView {
        code: code.map(|c| CodeView {
            code: display_code(&c.code),
            active: c.active,
            open: c.open(now),
            expires_at: c.expires_at,
            meeting_url: c.meeting_url,
            renewed_at: c.updated_at,
        }),
        lessons,
    })
}

/// `GET /api/classes/{id}/pupils`.
pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
) -> ApiResult<Json<PupilsView>> {
    enabled(&state)?;
    load_readable(&state, &cu, class_id).await?;
    Ok(Json(pupils_view(&state, &cu, class_id).await?))
}

/// A new random code.
fn new_code() -> String {
    let mut rng = rand::thread_rng();
    (0..CODE_LEN)
        .map(|_| char::from(CODE_ALPHABET[rng.gen_range(0..CODE_ALPHABET.len())]))
        .collect()
}

/// `POST /api/classes/{id}/pupils/code`: make the class's code, or renew it - the old code stops
/// working at once (a code that got out of the class).
pub async fn renew(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
) -> ApiResult<Json<PupilsView>> {
    enabled(&state)?;
    load_owned(&state, &cu, class_id).await?;
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let renewed = db::pupils::code_of(&mut tx, class_id).await?.is_some();
    let mut made = false;
    for _ in 0..5 {
        if db::pupils::put_code(&mut tx, school_id, class_id, &new_code()).await? {
            made = true;
            break;
        }
    }
    if !made {
        return Err(ApiError::INTERNAL);
    }
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        if renewed {
            "class_code_renewed"
        } else {
            "class_code_made"
        },
        json!({ "class_id": class_id }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(pupils_view(&state, &cu, class_id).await?))
}

/// The code's settings.
#[derive(Deserialize)]
pub struct CodeReq {
    active: bool,
    /// End of validity (the browser sends the end of the chosen day in the teacher's time).
    #[serde(default)]
    expires_at: Option<DateTime<Utc>>,
    #[serde(default)]
    meeting_url: String,
}

/// `PUT /api/classes/{id}/pupils/code`: switch the code on or off, its expiry, "Sala lekcyjna".
pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
    Json(req): Json<CodeReq>,
) -> ApiResult<Json<PupilsView>> {
    enabled(&state)?;
    load_owned(&state, &cu, class_id).await?;
    let meeting =
        meeting_url(&req.meeting_url).map_err(|_| ApiError::bad("invalid_meeting_url"))?;
    let now = Utc::now();
    if req
        .expires_at
        .is_some_and(|e| e <= now || e > now + Duration::days(400))
    {
        return Err(ApiError::bad("invalid_expiry"));
    }
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if db::pupils::code_of(&mut tx, class_id).await?.is_none() {
        return Err(ApiError::bad("class_code_missing"));
    }
    db::pupils::set_code(
        &mut tx,
        class_id,
        req.active,
        req.expires_at,
        meeting.as_deref(),
    )
    .await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "class_code_updated",
        json!({ "class_id": class_id, "active": req.active, "expires": req.expires_at.is_some(),
            "meeting": meeting.is_some() }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(pupils_view(&state, &cu, class_id).await?))
}

/// The link the QR code holds.
#[derive(Deserialize)]
pub struct QrReq {
    link: String,
}

/// `GET /api/classes/{id}/pupils/qr.svg?link=...`: the QR code of the pupils' link - the page
/// sends the link with its own address (or, on the kit, the laptop's address in the class's
/// network), and only a link to this class's code is drawn.
pub async fn qr(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
    Query(q): Query<QrReq>,
) -> ApiResult<Response> {
    enabled(&state)?;
    load_readable(&state, &cu, class_id).await?;
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let code = db::pupils::code_of(&mut tx, class_id)
        .await?
        .ok_or(ApiError::bad("class_code_missing"))?;
    tx.commit().await?;
    let ok = (q.link.starts_with("https://") || q.link.starts_with("http://"))
        && q.link.len() <= 300
        && q.link
            .ends_with(&format!("/klasa/{}", display_code(&code.code)));
    if !ok {
        return Err(ApiError::bad("invalid_link"));
    }
    let qr = QrCode::new(q.link.as_bytes()).map_err(|_| ApiError::INTERNAL)?;
    let svg = qr
        .render::<svg::Color>()
        .min_dimensions(240, 240)
        .quiet_zone(true)
        .build();
    Ok(([(CONTENT_TYPE, "image/svg+xml")], svg).into_response())
}
