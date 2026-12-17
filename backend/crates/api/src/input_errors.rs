//! Unreadable request bodies in our error shape (Phase 20, 2026-11-18). the pilot teacher's "Zapisz klasę"
//! ended in "Coś poszło nie tak. Spróbuj ponownie za chwilę.": an emptied field in the class form
//! (a lesson count, a date, the year of study) sends `null` or `""` where a number or a date is
//! expected. axum's `Json` extractor then answers 422 in plain text before any handler runs, and
//! the page, which reads `{"error": code}`, could only show its generic message. This layer turns
//! those plain-text rejections into `{"error": "invalid_input", "field": "calendar.start"}`, so
//! the page can name the field. Other responses pass through unchanged.

use axum::Json;
use axum::body::{Body, to_bytes};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::json;

/// Largest plain-text rejection read (axum's messages are one line).
const MAX_TEXT: usize = 4096;

/// Response layer (`axum::middleware::map_response`): plain-text 400/415/422 -> `invalid_input`.
pub async fn json_rejections(res: Response) -> Response {
    let status = res.status();
    let rejection = matches!(
        status,
        StatusCode::BAD_REQUEST
            | StatusCode::UNSUPPORTED_MEDIA_TYPE
            | StatusCode::UNPROCESSABLE_ENTITY
    );
    let plain = res
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("text/plain"));
    if !rejection || !plain {
        return res;
    }
    let (parts, body) = res.into_parts();
    let Ok(bytes) = to_bytes(body, MAX_TEXT).await else {
        return Response::from_parts(parts, Body::empty());
    };
    let field = field_of(&String::from_utf8_lossy(&bytes));
    (
        status,
        Json(json!({ "error": "invalid_input", "field": field })),
    )
        .into_response()
}

/// The field path in axum's message, e.g. "Failed to deserialize the JSON body into the target
/// type: calendar.breaks[0].to: premature end of input at line 1 column 390" ->
/// "calendar.breaks[0].to". `None` when the message names no field (e.g. a missing field).
pub fn field_of(text: &str) -> Option<String> {
    let rest = text.split_once("target type: ")?.1;
    let (path, _) = rest.split_once(": ")?;
    let path = path.trim();
    (!path.is_empty() && !path.contains(char::is_whitespace)).then(|| path.to_string())
}

#[cfg(test)]
mod tests {
    use super::field_of;

    #[test]
    fn test_the_field_path_is_read_from_axums_message() {
        let m = |s: &str| format!("Failed to deserialize the JSON body into the target type: {s}");
        assert_eq!(
            field_of(&m(
                "calendar.start: premature end of input at line 1 column 390"
            ))
            .as_deref(),
            Some("calendar.start")
        );
        assert_eq!(
            field_of(&m(
                "calendar.breaks[0].to: premature end of input at line 1"
            ))
            .as_deref(),
            Some("calendar.breaks[0].to")
        );
        assert_eq!(
            field_of(&m(
                "grade: invalid type: null, expected u8 at line 1 column 114"
            ))
            .as_deref(),
            Some("grade")
        );
        assert_eq!(
            field_of(&m("missing field `name` at line 1 column 5")),
            None
        );
        assert_eq!(
            field_of("Failed to parse the request body as JSON: EOF while parsing"),
            None
        );
    }
}
