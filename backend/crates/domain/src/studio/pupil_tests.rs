use super::*;
use serde_json::json;

#[test]
fn test_a_code_is_typed_in_any_case_with_or_without_the_dash() {
    assert_eq!(normalize_code("abcd-efgh").as_deref(), Some("ABCDEFGH"));
    assert_eq!(normalize_code(" AB CD EF GH ").as_deref(), Some("ABCDEFGH"));
    assert_eq!(normalize_code("ABCD-EFG"), None, "too short");
    assert_eq!(normalize_code("ABCD-EFG0"), None, "no zero");
    assert_eq!(normalize_code("ABCDEFGHJ"), None, "too long");
    assert_eq!(normalize_code("ABCDĘFGH"), None);
    assert_eq!(display_code("ABCDEFGH"), "ABCD-EFGH");
    assert!(!CODE_ALPHABET.iter().any(|c| b"01OI".contains(c)));
}

#[test]
fn test_the_meeting_link_is_an_https_link() {
    assert_eq!(meeting_url("  "), Ok(None));
    let meet = "https://meet.google.com/abc-defg-hij";
    assert_eq!(meeting_url(meet), Ok(Some(meet.to_string())));
    assert!(
        meeting_url("http://meet.google.com/x").is_err(),
        "https only"
    );
    assert!(meeting_url("javascript:alert(1)").is_err());
    assert!(
        meeting_url("https://localhost/x").is_err(),
        "a host with a domain"
    );
    assert!(meeting_url("https://teams.microsoft.com/a b").is_err());
    assert!(meeting_url(&format!("https://x.pl/{}", "a".repeat(500))).is_err());
}

#[test]
fn test_pupils_never_get_the_teachers_fields() {
    let sheet = json!({ "title": "Karta", "tasks": [
        { "kind": "worked", "instruction": "Policz", "steps": ["1"], "answer": "42" },
        { "kind": "independent", "instruction": "Oceń", "answer": "tak" } ] });
    let v = view("worksheet", &sheet);
    assert!(
        v["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t.get("answer").is_none())
    );
    assert_eq!(v["tasks"][0]["steps"], json!(["1"]));

    let adapted = json!({ "title": "P", "sections": [], "steps": ["a"],
        "tasks": [{ "kind": "guided", "instruction": "I", "answer": "A" }] });
    assert!(
        view("adapted", &adapted)["tasks"][0]
            .get("answer")
            .is_none()
    );

    let examples = json!({ "title": "E", "examples": [], "case_study": { "title": "C",
        "description": "D", "questions": [{ "text": "Q", "answer": "A" }] } });
    let v = view("examples", &examples);
    assert_eq!(v["case_study"]["questions"][0], json!({ "text": "Q" }));

    let slides =
        json!({ "slides": [{ "title": "S", "bullets": ["b"], "notes": "dla nauczyciela" }] });
    assert_eq!(
        view("presentation", &slides)["slides"][0],
        json!({ "title": "S", "bullets": ["b"] })
    );

    let sheet = json!({ "title": "A", "tasks": ["t"], "sheets": [{ "name": "Dane",
        "rows": [["Cena", "Suma"], ["10", " =SUM(A2:A3)"]] }] });
    assert_eq!(
        view("spreadsheet", &sheet)["sheets"][0]["rows"][1],
        json!(["10", ""])
    );

    // The check question stays whole: the pupils check themselves in the browser.
    let ticket = json!({ "title": "P", "prompts": [], "check": { "text": "Q", "options": ["a", "b"],
        "answer": "b", "hint": "h", "feedback": "f" } });
    assert_eq!(view("exit_ticket", &ticket), ticket);
    // A shape the rules do not know is left as it is.
    assert_eq!(view("worksheet", &json!("x")), json!("x"));
}

#[test]
fn test_only_the_pupils_kinds_are_shared() {
    for k in [
        "note",
        "examples",
        "worksheet",
        "presentation",
        "exit_ticket",
        "adapted",
    ] {
        assert!(shared_kind(k), "{k}");
    }
    for k in ["scenario", "answer_key", "quiz", "test"] {
        assert!(!shared_kind(k), "{k}");
    }
}
