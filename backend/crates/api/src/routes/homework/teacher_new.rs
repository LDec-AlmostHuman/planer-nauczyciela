//! Phase 23 Stage 2, step H3 (the user, 2026-12-11: "From pack + Wczytaj egzamin"): a new
//! homework of the class - from a ready pack's karta pracy (all or part C), kartkówka or
//! sprawdzian, or from an exam's text (pasted, or read from a .docx / .pdf / .txt the teacher
//! uploads - only the text is kept, as in the studio). It starts as a draft the teacher checks.

use super::teacher::{View, guard, view_of};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::studio::{approved_pack, extract};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Multipart, Path, State};
use db::homework::assignments::NewHomework;
use domain::adapt::task_version::suggested_extra;
use domain::homework::exam;
use domain::homework::task::{Built, from_quiz, from_test, from_worksheet, validate};
use domain::studio::{Quiz, Test, Worksheet};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

/// Kinds of material a homework can come from.
const PACK_KINDS: [&str; 3] = ["worksheet", "quiz", "test"];

/// Longest exam text.
const EXAM_CHARS: usize = 100_000;

/// A ready pack of the class with what can be given from it.
#[derive(Serialize)]
pub struct PackItem {
    /// Design ("Pakiet lekcji").
    pub design_id: Uuid,
    /// Topic.
    pub topic: String,
    /// Of `PACK_KINDS`, in that order.
    pub kinds: Vec<String>,
    /// Its karta pracy has part C ("rozszerzenie lub praca domowa").
    pub part_c: bool,
}

/// The teacher's ready (final, approved) packs of a class, by design.
async fn ready_packs(
    state: &AppState,
    school_id: Uuid,
    teacher_id: Uuid,
    class_id: Uuid,
) -> ApiResult<
    Vec<(
        db::studio::designs::Design,
        Vec<db::studio::materials::Material>,
    )>,
> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let designs = db::studio::designs::list(&mut tx, teacher_id).await?;
    let mut out = Vec::new();
    for d in designs {
        if d.input.class_id != Some(class_id) || d.final_at.is_none() {
            continue;
        }
        let materials = db::studio::materials::list(&mut tx, d.id).await?;
        if let Ok(pack) = approved_pack(&d, materials) {
            out.push((d, pack));
        }
    }
    tx.commit().await?;
    Ok(out)
}

/// `GET /api/classes/{id}/homework/packs`.
pub async fn packs(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
) -> ApiResult<Json<Vec<PackItem>>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let items = ready_packs(&state, school_id, cu.user.id, class_id)
        .await?
        .into_iter()
        .filter_map(|(d, pack)| {
            let kinds: Vec<String> = PACK_KINDS
                .iter()
                .filter(|k| pack.iter().any(|m| m.kind == **k))
                .map(|k| k.to_string())
                .collect();
            let part_c = pack
                .iter()
                .find(|m| m.kind == "worksheet")
                .and_then(|m| serde_json::from_value::<Worksheet>(m.content.clone()).ok())
                .is_some_and(|w| {
                    w.tasks
                        .iter()
                        .any(|t| t.part.trim().eq_ignore_ascii_case("c"))
                });
            (!kinds.is_empty()).then_some(PackItem {
                design_id: d.id,
                topic: d.input.topic,
                kinds,
                part_c,
            })
        })
        .collect();
    Ok(Json(items))
}

/// Where a new homework comes from.
#[derive(Deserialize)]
#[serde(tag = "from", rename_all = "snake_case")]
pub enum NewReq {
    /// A ready pack's material.
    Pack {
        /// Design.
        design_id: Uuid,
        /// worksheet | quiz | test.
        kind: String,
        /// Only the karta pracy's part C.
        #[serde(default)]
        part_c_only: bool,
    },
    /// An exam's text.
    Exam {
        /// The text.
        text: String,
        /// The teacher's title (else the text's first line).
        #[serde(default)]
        title: String,
    },
}

/// A new homework.
#[derive(Deserialize)]
pub struct CreateReq {
    /// Step A5: "dostosuj do uczniów".
    #[serde(default)]
    pub adapt: bool,
    /// Where it comes from.
    #[serde(flatten)]
    pub from: NewReq,
}

fn from_pack(material: &Value, kind: &str, part_c_only: bool) -> ApiResult<Built> {
    let bad = |_| ApiError::bad("invalid_homework");
    Ok(match kind {
        "worksheet" => from_worksheet(
            &serde_json::from_value::<Worksheet>(material.clone()).map_err(bad)?,
            part_c_only,
        ),
        "quiz" => from_quiz(&serde_json::from_value::<Quiz>(material.clone()).map_err(bad)?),
        "test" => from_test(&serde_json::from_value::<Test>(material.clone()).map_err(bad)?),
        _ => return Err(ApiError::bad("invalid_homework")),
    })
}

/// `POST /api/classes/{id}/homework` - a new draft.
pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
    Json(req): Json<CreateReq>,
) -> ApiResult<Json<View>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let (built, design_id, source) = match req.from {
        NewReq::Pack {
            design_id,
            kind,
            part_c_only,
        } => {
            let packs = ready_packs(&state, school_id, cu.user.id, class_id).await?;
            let (_, pack) = packs
                .iter()
                .find(|(d, _)| d.id == design_id)
                .ok_or(ApiError::bad("homework_pack_not_ready"))?;
            let m = pack
                .iter()
                .find(|m| m.kind == kind && PACK_KINDS.contains(&m.kind.as_str()))
                .ok_or(ApiError::bad("invalid_homework"))?;
            (
                from_pack(&m.content, &kind, part_c_only)?,
                Some(design_id),
                kind,
            )
        }
        NewReq::Exam { text, title } => {
            if text.chars().count() > EXAM_CHARS {
                return Err(ApiError::bad("exam_too_long"));
            }
            let mut b = exam::parse(&text);
            if !title.trim().is_empty() {
                b.title = title.trim().chars().take(200).collect();
            } else if b.title.is_empty() {
                b.title = "Egzamin".into();
            }
            b.title = b.title.chars().take(200).collect();
            (b, None, "exam".to_string())
        }
    };
    validate(&built).map_err(ApiError::bad)?;
    let content = serde_json::to_value(built.content()).map_err(|_| ApiError::INTERNAL)?;
    let key = serde_json::to_value(&built.key).map_err(|_| ApiError::INTERNAL)?;
    let minutes = built
        .minutes
        .and_then(|m| i16::try_from(m).ok())
        .filter(|m| (1..=300).contains(m));
    let adapt = req.adapt && state.config.adaptation;
    let new = NewHomework {
        school_id,
        class_id,
        design_id,
        source: &source,
        title: &built.title,
        content: &content,
        answer_key: &key,
        minutes,
        adapt,
        extra_minutes: minutes.filter(|_| adapt).map(suggested_extra),
        created_by: cu.user.id,
    };
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let h = db::homework::assignments::create(&mut tx, &new).await?;
    let detail = json!({ "class_id": class_id, "homework_id": h.id, "source": source });
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "homework_created",
        detail,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view_of(&state, school_id, &h).await?))
}

/// `POST /api/classes/{id}/homework/exam-text` (multipart `file`) - the text of an exam file, for
/// the teacher to check before it is split into tasks. The file is not kept.
pub async fn exam_text(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
    mut m: Multipart,
) -> ApiResult<Json<Value>> {
    guard(&state, &cu, class_id).await?;
    while let Some(field) = m
        .next_field()
        .await
        .map_err(|_| ApiError::bad("source_too_large"))?
    {
        if field.name() != Some("file") {
            continue;
        }
        let name: String = field
            .file_name()
            .unwrap_or("plik")
            .chars()
            .take(200)
            .collect();
        let bytes = field
            .bytes()
            .await
            .map_err(|_| ApiError::bad("source_too_large"))?;
        let text = tokio::task::spawn_blocking(move || extract::text(&name, &bytes))
            .await
            .map_err(|_| ApiError::bad("source_extract_failed"))??;
        return Ok(Json(json!({ "text": text })));
    }
    Err(ApiError::bad("invalid_source"))
}
