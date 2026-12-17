//! Phase 16 (the pilot teacher): the teacher's own "rozkład materiału" kept with the class as a file - a
//! scan, a photo or a document ("nauczyciel musi sam wprowadzić lub dołączyć np. skan/zdjęcie").
//! Only the class's teacher uploads and deletes; whoever may read the class may download.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, load_readable, school_of};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Multipart, Path, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use db::class_files::{ClassFile, NewFile};
use serde_json::{Value, json};
use uuid::Uuid;

/// Largest file (a phone photo or a scanned PDF).
pub const FILE_LIMIT: usize = 10 * 1024 * 1024;
/// Files per class.
const MAX_FILES: usize = 10;

/// MIME type for an allowed extension (documents, spreadsheets, PDF, images); None = refused.
pub fn content_type(file_name: &str) -> Option<&'static str> {
    let ext = file_name.rsplit_once('.')?.1.to_ascii_lowercase();
    Some(match ext.as_str() {
        "pdf" => "application/pdf",
        // Phase 17: text formats read best (user 2026-11-10).
        "txt" => "text/plain; charset=utf-8",
        "md" => "text/markdown; charset=utf-8",
        "csv" => "text/csv; charset=utf-8",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "doc" => "application/msword",
        "odt" => "application/vnd.oasis.opendocument.text",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "xls" => "application/vnd.ms-excel",
        "ods" => "application/vnd.oasis.opendocument.spreadsheet",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "heic" => "image/heic",
        "webp" => "image/webp",
        _ => return None,
    })
}

/// `Content-Disposition` with an ASCII fallback and the UTF-8 name (Polish letters).
pub fn disposition(name: &str) -> String {
    let ascii: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || ".-_ ".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let encoded: String = name
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b".-_".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect();
    format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{encoded}")
}

/// Files of a class the user can read.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
) -> ApiResult<Json<Vec<ClassFile>>> {
    load_readable(&state, &cu, class_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_of(&cu)?).await?;
    let files = db::class_files::list(&mut tx, class_id).await?;
    tx.commit().await?;
    Ok(Json(files))
}

/// Upload one file (multipart field `file`) to an own class.
pub async fn upload(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
    mut m: Multipart,
) -> ApiResult<Json<Vec<ClassFile>>> {
    load_owned(&state, &cu, class_id).await?;
    let mut file = None;
    while let Some(field) = m
        .next_field()
        .await
        .map_err(|_| ApiError::bad("file_too_large"))?
    {
        if field.name() == Some("file") {
            let name: String = field
                .file_name()
                .unwrap_or("plik")
                .chars()
                .take(200)
                .collect();
            let bytes = field
                .bytes()
                .await
                .map_err(|_| ApiError::bad("file_too_large"))?;
            file = Some((name, bytes));
        }
    }
    let (name, bytes) = file.ok_or(ApiError::bad("invalid_file"))?;
    let kind = content_type(&name).ok_or(ApiError::bad("file_type"))?;
    if bytes.is_empty() || bytes.len() > FILE_LIMIT {
        return Err(ApiError::bad("file_too_large"));
    }
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if db::class_files::list(&mut tx, class_id).await?.len() >= MAX_FILES {
        return Err(ApiError::bad("too_many_files"));
    }
    let new = NewFile {
        file_name: &name,
        content_type: kind,
        data: &bytes,
    };
    db::class_files::insert(&mut tx, school_id, class_id, &new).await?;
    let files = db::class_files::list(&mut tx, class_id).await?;
    tx.commit().await?;
    Ok(Json(files))
}

/// Download one file.
pub async fn download(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Response> {
    load_readable(&state, &cu, class_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_of(&cu)?).await?;
    let (name, kind, data) = db::class_files::get(&mut tx, class_id, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok((
        [
            (CONTENT_TYPE, kind),
            (CONTENT_DISPOSITION, disposition(&name)),
        ],
        data,
    )
        .into_response())
}

/// Delete one file of an own class.
pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Value>> {
    load_owned(&state, &cu, class_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_of(&cu)?).await?;
    let gone = db::class_files::delete(&mut tx, class_id, id).await?;
    tx.commit().await?;
    if !gone {
        return Err(ApiError::NOT_FOUND);
    }
    Ok(Json(json!({ "ok": true })))
}

#[cfg(test)]
mod tests {
    use super::{content_type, disposition};

    #[test]
    fn test_allowed_types_by_extension() {
        assert_eq!(content_type("Rozkład 4A.PDF"), Some("application/pdf"));
        assert_eq!(content_type("zdjecie.jpeg"), Some("image/jpeg"));
        assert_eq!(content_type("plan.exe"), None);
        assert_eq!(content_type("bez_rozszerzenia"), None);
    }

    #[test]
    fn test_disposition_keeps_polish_name() {
        let d = disposition("Rozkład 4A.pdf");
        assert!(d.starts_with("attachment; filename=\"Rozk_ad 4A.pdf\""));
        assert!(d.ends_with("filename*=UTF-8''Rozk%C5%82ad%204A.pdf"));
    }
}
