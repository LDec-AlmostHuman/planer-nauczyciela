//! Phase 16: every structured-output schema converts to a llama.cpp grammar (the chat route of
//! Docker Model Runner on a Mac enforces the schema through it). `DUMP_GBNF=dir` writes the
//! grammars out for a check against a real llama.cpp server.

use llm::schema_gbnf::grammar;
use serde_json::Value;

fn schemas() -> Vec<(String, Value)> {
    let mut all = vec![
        ("outline".to_string(), pipeline::schemas::outline()),
        ("lessons".to_string(), pipeline::schemas::lessons()),
        (
            "lessons-part-5".to_string(),
            pipeline::schemas::lessons_part(5, false),
        ),
        ("lesson".to_string(), pipeline::schemas::lesson()),
        ("materials".to_string(), pipeline::schemas::materials()),
        (
            "proposals".to_string(),
            pipeline::studio::schemas::proposals(3),
        ),
        ("review".to_string(), pipeline::studio::schemas::review()),
    ];
    for preset in ["standard", "page", "glossary", "notebook"] {
        all.push((
            format!("note-{preset}"),
            pipeline::studio::schemas::material_counted("note", preset),
        ));
    }
    // Phase 21: every kind the assistant makes, from the registry.
    for kind in domain::studio::items::GENERATION_ORDER {
        all.push((
            format!("material-{kind}"),
            pipeline::studio::schemas::material(kind),
        ));
        // A kind without items of its own (the spreadsheet) has no item schema.
        if domain::studio::kind_of(kind).is_some_and(|k| !k.items.0.is_empty()) {
            all.push((
                format!("item-{kind}"),
                pipeline::studio::schemas::item(kind),
            ));
        }
    }
    all
}

#[test]
fn test_every_schema_converts_to_a_grammar() {
    let dump = std::env::var("DUMP_GBNF").ok();
    for (name, schema) in schemas() {
        let g = grammar(&schema).unwrap_or_else(|| panic!("{name} does not convert"));
        assert!(g.starts_with("root ::= "), "{name}");
        if let Some(dir) = &dump {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(format!("{dir}/{name}.gbnf"), g).unwrap();
        }
    }
}
