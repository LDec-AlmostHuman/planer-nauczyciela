use super::*;
use crate::studio::validate_material;

#[test]
fn test_lists_come_from_the_registry() {
    assert_eq!(ALL_KINDS.len(), KINDS.len());
    assert_eq!(
        MATERIAL_KINDS,
        [
            "scenario",
            "presentation",
            "worksheet",
            "answer_key",
            "note",
            "examples",
            "exit_ticket",
            "adapted"
        ]
    );
    assert_eq!(OPTIONAL_KINDS, ["animation"]);
    // Tasks and questions first, the scenario last; the answer key is never generated.
    assert_eq!(GENERATION_ORDER[0], "worksheet");
    assert_eq!(GENERATION_ORDER.last(), Some(&"scenario"));
    assert!(!GENERATION_ORDER.contains(&"answer_key"));
    assert_eq!(GENERATION_ORDER.len(), KINDS.len() - 1);
    assert!(allowed("vademecum", false) && !allowed("animation", false));
    assert!(allowed("animation", true) && !allowed("film", true));
    // The adapted version simplifies the note and the worksheet, so it comes after them.
    let at = |k: &str| GENERATION_ORDER.iter().position(|x| *x == k).unwrap();
    assert!(at("adapted") > at("note") && at("adapted") > at("worksheet"));
}

#[test]
fn test_pupils_get_their_materials_only() {
    for k in [
        "note",
        "examples",
        "worksheet",
        "presentation",
        "exit_ticket",
        "adapted",
    ] {
        assert!(for_pupils(k), "{k}");
    }
    for k in ["scenario", "answer_key", "quiz", "test", "film"] {
        assert!(!for_pupils(k), "{k}");
    }
}

#[test]
fn test_every_generated_kind_has_a_shape() {
    // An empty object is never valid - the point is that no kind reports "unknown".
    for k in GENERATION_ORDER {
        let err = validate_material(k, &serde_json::json!({})).unwrap_err();
        assert!(!err.contains("unknown material kind"), "{k}: {err}");
    }
}
