//! Polish typography for Word documents (2026-11-04, Phase 14). Every DOCX passes through
//! `docx_util::pack`, so the no-break rules (`domain::typography`) are applied once, to the text
//! runs (`<w:t>`) of the built document and footers - no call site can forget them, and future
//! documents get them for free. Markup, attributes and tags other than `<w:t>` are untouched.

use domain::typography::polish;

/// Apply the no-break rules to every `<w:t>` text run of a WordprocessingML part.
pub fn polish_part(xml: &[u8]) -> Vec<u8> {
    let Ok(s) = std::str::from_utf8(xml) else {
        return xml.to_vec();
    };
    let mut out = String::with_capacity(s.len() + 64);
    let mut rest = s;
    while let Some(open) = find_run(rest) {
        let Some(gt) = rest[open..].find('>') else {
            break;
        };
        let body_start = open + gt + 1;
        if rest[..body_start].ends_with("/>") {
            out.push_str(&rest[..body_start]);
            rest = &rest[body_start..];
            continue;
        }
        let Some(close) = rest[body_start..].find("</w:t>") else {
            break;
        };
        out.push_str(&rest[..body_start]);
        out.push_str(&escape(&polish(&unescape(
            &rest[body_start..body_start + close],
        ))));
        rest = &rest[body_start + close..];
    }
    out.push_str(rest);
    out.into_bytes()
}

/// Position of the next `<w:t>` or `<w:t ...>` start tag (not `<w:tbl>`, `<w:tc>`, `<w:tab/>`).
fn find_run(s: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(i) = s[from..].find("<w:t") {
        let at = from + i;
        match s.as_bytes().get(at + 4) {
            Some(b'>') | Some(b' ') => return Some(at),
            _ => from = at + 4,
        }
    }
    None
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::polish_part;

    fn run(xml: &str) -> String {
        String::from_utf8(polish_part(xml.as_bytes())).unwrap()
    }

    #[test]
    fn test_text_runs_get_no_break_spaces() {
        let xml = r#"<w:p><w:r><w:t xml:space="preserve">Praca w grupach</w:t></w:r><w:r><w:t>i z tekstem</w:t></w:r></w:p>"#;
        let want = "<w:p><w:r><w:t xml:space=\"preserve\">Praca w\u{a0}grupach</w:t></w:r><w:r><w:t>i\u{a0}z\u{a0}tekstem</w:t></w:r></w:p>";
        assert_eq!(run(xml), want);
    }

    #[test]
    fn test_markup_and_other_tags_are_untouched() {
        let xml = r#"<w:tbl><w:tc><w:tab/><w:t/><w:tblPr w:val="a b"/><w:t>&quot;a b&quot; &amp; c</w:t></w:tc></w:tbl>"#;
        let want = "<w:tbl><w:tc><w:tab/><w:t/><w:tblPr w:val=\"a b\"/><w:t>&quot;a\u{a0}b&quot; &amp; c</w:t></w:tc></w:tbl>";
        assert_eq!(run(xml), want);
    }

    #[test]
    fn test_invalid_utf8_is_returned_unchanged() {
        assert_eq!(polish_part(&[0xff, 0xfe]), vec![0xff, 0xfe]);
    }
}
