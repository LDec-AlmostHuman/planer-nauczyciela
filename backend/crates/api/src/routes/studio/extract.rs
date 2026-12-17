//! Text extraction from uploaded sources (txt, md, docx, pdf). Only the text is kept - the file
//! itself is not stored.

use crate::error::{ApiError, ApiResult};
use regex::Regex;
use std::io::Read;
use std::sync::OnceLock;

/// Maximum uploaded file size.
pub const FILE_BYTES: usize = 5 * 1024 * 1024;
/// Maximum stored text of one source.
pub const TEXT_CHARS: usize = 100_000;

/// Extract text by file extension.
pub fn text(file_name: &str, bytes: &[u8]) -> ApiResult<String> {
    if bytes.len() > FILE_BYTES {
        return Err(ApiError::bad("source_too_large"));
    }
    let ext = file_name
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_lowercase();
    let raw = match ext.as_str() {
        "txt" | "md" => {
            String::from_utf8(bytes.to_vec()).map_err(|_| ApiError::bad("source_extract_failed"))?
        }
        "docx" => docx(bytes).ok_or(ApiError::bad("source_extract_failed"))?,
        "pdf" => pdf(bytes).ok_or(ApiError::bad("source_extract_failed"))?,
        _ => return Err(ApiError::bad("source_unsupported")),
    };
    let cleaned = tidy(&raw);
    if cleaned.trim().is_empty() {
        return Err(ApiError::bad("source_extract_failed"));
    }
    if cleaned.chars().count() > TEXT_CHARS {
        return Err(ApiError::bad("source_too_large"));
    }
    Ok(cleaned)
}

/// Collapse runs of blank lines and trailing spaces.
fn tidy(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut blank = 0;
    for line in s.lines().map(str::trim_end) {
        if line.trim().is_empty() {
            blank += 1;
            if blank > 1 {
                continue;
            }
        } else {
            blank = 0;
        }
        out.push_str(line);
        out.push('\n');
    }
    out.trim().to_string()
}

fn docx_tokens() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"<w:t(?:\s[^>]*)?>([^<]*)</w:t>|</w:p>|<w:tab/>|<w:br/>").expect("valid regex")
    })
}

fn numeric_entity() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"&#(x[0-9A-Fa-f]+|[0-9]+);").expect("valid regex"))
}

fn unescape(s: &str) -> String {
    let s = numeric_entity().replace_all(s, |c: &regex::Captures| {
        let v = &c[1];
        let n = v
            .strip_prefix('x')
            .map_or_else(|| v.parse().ok(), |h| u32::from_str_radix(h, 16).ok());
        n.and_then(char::from_u32)
            .map(String::from)
            .unwrap_or_default()
    });
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Paragraph text of `word/document.xml` (zip size-capped against zip bombs).
pub(crate) fn docx(bytes: &[u8]) -> Option<String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    let entry = zip.by_name("word/document.xml").ok()?;
    let mut xml = String::new();
    entry.take(20 * 1024 * 1024).read_to_string(&mut xml).ok()?;
    let mut out = String::new();
    for cap in docx_tokens().captures_iter(&xml) {
        match (cap.get(1), cap.get(0).map(|m| m.as_str())) {
            (Some(t), _) => out.push_str(&unescape(t.as_str())),
            (None, Some("<w:tab/>")) => out.push('\t'),
            _ => out.push('\n'),
        }
    }
    Some(out)
}

/// PDF text layer (scanned PDFs without text fail). The parser may panic on broken files.
fn pdf(bytes: &[u8]) -> Option<String> {
    let owned = bytes.to_vec();
    std::panic::catch_unwind(move || pdf_extract::extract_text_from_mem(&owned).ok())
        .ok()
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_rejects_unknown_extension_and_reads_txt() {
        assert_eq!(text("a.exe", b"x").unwrap_err().code, "source_unsupported");
        assert_eq!(
            text("notatki.txt", "Ballada\n\n\n\nRomantyzm  ".as_bytes()).unwrap(),
            "Ballada\n\nRomantyzm"
        );
    }

    #[test]
    fn test_docx_paragraphs_become_lines() {
        let mut buf = std::io::Cursor::new(Vec::new());
        let mut w = zip::ZipWriter::new(&mut buf);
        w.start_file(
            "word/document.xml",
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        std::io::Write::write_all(&mut w, br#"<w:p><w:r><w:t>Pan</w:t></w:r><w:r><w:t xml:space="preserve"> Tadeusz &amp; Zosia</w:t></w:r></w:p><w:p><w:r><w:t>Ksi&#281;ga I</w:t></w:r></w:p>"#).unwrap();
        w.finish().unwrap();
        let out = text("lektura.docx", buf.get_ref()).unwrap();
        assert_eq!(out, "Pan Tadeusz & Zosia\nKsięga I");
    }
}
