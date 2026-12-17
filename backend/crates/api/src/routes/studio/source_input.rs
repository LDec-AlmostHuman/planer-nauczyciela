//! Parsing of a new library source: JSON (pasted text, link, optional film metadata) or a
//! multipart upload (text extracted from txt/md/docx/pdf; the file itself is not kept).

use super::extract::{self, TEXT_CHARS};
use crate::error::{ApiError, ApiResult};
use axum::extract::Multipart;
use domain::studio::video::Video;
use serde::Deserialize;

/// Text or link source.
#[derive(Deserialize)]
pub struct SourceReq {
    pub kind: String,
    title: String,
    #[serde(default)]
    content: String,
    #[serde(default)]
    url: Option<String>,
    /// Film metadata for a link (Phase 12, CR-03; multimedia flag).
    #[serde(default)]
    pub video: Option<Video>,
}

pub struct Parsed {
    pub kind: &'static str,
    pub title: String,
    pub url: Option<String>,
    pub file_name: Option<String>,
    pub content: String,
}

fn title_ok(t: &str) -> bool {
    !t.trim().is_empty() && t.chars().count() <= 200
}

pub fn from_json(r: SourceReq) -> ApiResult<Parsed> {
    let title = r.title.trim().to_string();
    match r.kind.as_str() {
        "text" if title_ok(&title) && !r.content.trim().is_empty() => {
            if r.content.chars().count() > TEXT_CHARS {
                return Err(ApiError::bad("source_too_large"));
            }
            Ok(Parsed {
                kind: "text",
                title,
                url: None,
                file_name: None,
                content: r.content.trim().to_string(),
            })
        }
        "link" if title_ok(&title) => {
            let url = r.url.unwrap_or_default().trim().to_string();
            let ok = (url.starts_with("https://") || url.starts_with("http://"))
                && url.len() <= 2000
                && !url.contains(char::is_whitespace);
            if !ok {
                return Err(ApiError::bad("invalid_source"));
            }
            Ok(Parsed {
                kind: "link",
                title,
                url: Some(url),
                file_name: None,
                content: String::new(),
            })
        }
        _ => Err(ApiError::bad("invalid_source")),
    }
}

pub async fn from_multipart(mut m: Multipart) -> ApiResult<Parsed> {
    let (mut title, mut file) = (None, None);
    while let Some(field) = m
        .next_field()
        .await
        .map_err(|_| ApiError::bad("source_too_large"))?
    {
        match field.name() {
            Some("title") => {
                title = Some(
                    field
                        .text()
                        .await
                        .map_err(|_| ApiError::bad("invalid_source"))?,
                )
            }
            Some("file") => {
                let name = field
                    .file_name()
                    .unwrap_or("plik")
                    .chars()
                    .take(200)
                    .collect::<String>();
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|_| ApiError::bad("source_too_large"))?;
                file = Some((name, bytes));
            }
            _ => {}
        }
    }
    let (name, bytes) = file.ok_or(ApiError::bad("invalid_source"))?;
    let content = tokio::task::spawn_blocking({
        let name = name.clone();
        move || extract::text(&name, &bytes)
    })
    .await
    .map_err(|_| ApiError::bad("source_extract_failed"))??;
    let title = title
        .map(|t| t.trim().to_string())
        .filter(|t| title_ok(t))
        .unwrap_or_else(|| name.clone());
    Ok(Parsed {
        kind: "file",
        title,
        url: None,
        file_name: Some(name),
        content,
    })
}
