//! Phase 23 Stage 2, step H2: the pupil's session cookie - separate from the teacher's
//! (`session::COOKIE`), limited to the pupils' API and to the same site, so the two never mix
//! on a shared computer and a pupil's cookie never reaches the teacher's pages.

/// Cookie name.
pub const COOKIE: &str = "js_pupil";

/// How long a pupil stays signed in (a school day).
pub const HOURS: i64 = 12;

/// `Set-Cookie` value for a pupil's session.
pub fn set_cookie(token: &str, secure: bool) -> String {
    let secure = if secure { "; Secure" } else { "" };
    let age = HOURS * 3600;
    format!("{COOKIE}={token}; HttpOnly; SameSite=Strict; Path=/api/public/; Max-Age={age}{secure}")
}

/// `Set-Cookie` value that ends it.
pub fn clear_cookie() -> String {
    format!("{COOKIE}=; HttpOnly; SameSite=Strict; Path=/api/public/; Max-Age=0")
}

/// The pupil's token in a `Cookie` header value.
pub fn token_from_header(header: &str) -> Option<&str> {
    header
        .split(';')
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, _)| *k == COOKIE)
        .map(|(_, v)| v)
        .filter(|v| !v.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_the_pupil_cookie_is_its_own() {
        assert_eq!(token_from_header("js_session=t; js_pupil=p"), Some("p"));
        assert_eq!(token_from_header("js_session=t"), None);
        let c = set_cookie("p", true);
        assert!(
            c.contains("Path=/api/public/")
                && c.contains("SameSite=Strict")
                && c.ends_with("; Secure")
        );
    }
}
