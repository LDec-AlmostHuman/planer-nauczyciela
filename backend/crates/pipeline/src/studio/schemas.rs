//! JSON schemas for structured output (strict: required + additionalProperties false).

use serde_json::{Value, json};

fn obj(props: Value, required: &[&str]) -> Value {
    json!({ "type": "object", "additionalProperties": false, "required": required, "properties": props })
}
fn arr(items: Value) -> Value {
    json!({ "type": "array", "items": items })
}
/// Array with a fixed range of items - local grammars enforce it (Phase 20: animation scenes).
fn arr_n(items: Value, min: u32, max: u32) -> Value {
    json!({ "type": "array", "items": items, "minItems": min, "maxItems": max })
}
fn s() -> Value {
    json!({ "type": "string" })
}
fn ns() -> Value {
    json!({ "type": ["string", "null"] })
}
fn int() -> Value {
    json!({ "type": "integer" })
}

pub fn proposal() -> Value {
    obj(
        json!({
            "title": s(), "goal": s(), "success_criteria": arr(s()),
            "requirements": arr(obj(json!({ "code": ns(), "text": s() }), &["code", "text"])),
            "form": s(), "form_reason": s(),
            "phases": arr(obj(json!({ "name": s(), "minutes": int(), "teacher": s(), "students": s(), "materials": arr(s()) }), &["name", "minutes", "teacher", "students", "materials"])),
            "adaptations": arr(obj(json!({ "need": s(), "reaction": s() }), &["need", "reaction"])),
            "exercises": arr(obj(json!({ "kind": s(), "title": s(), "description": s() }), &["kind", "title", "description"])),
            "culture_refs": arr(s()), "readings": arr(s()),
            "animation_script": ns(), "pack_scope": arr(s()),
            "provenance": arr(obj(json!({ "item": s(), "source": s() }), &["item", "source"])),
            "warnings": arr(s())
        }),
        &[
            "title",
            "goal",
            "success_criteria",
            "requirements",
            "form",
            "form_reason",
            "phases",
            "adaptations",
            "exercises",
            "culture_refs",
            "readings",
            "animation_script",
            "pack_scope",
            "provenance",
            "warnings",
        ],
    )
}

/// Phase 27 (the real-model run of the pilot teacher's test 4, 2026-12-14): `n` proposals - asked for three
/// ("Pokaż różne możliwości") in words only, Bielik closed the list after the first one. Two are
/// enough for a choice, as the wizard says ("2-3 różne lekcje").
pub fn proposals(n: u32) -> Value {
    let n = n.max(1);
    obj(
        json!({ "proposals": arr_n(proposal(), n.min(2), n) }),
        &["proposals"],
    )
}

fn step() -> Value {
    obj(
        json!({ "phase": { "type": "string", "enum": ["intro", "main", "summary"] }, "minutes": int(), "title": s(), "teacher": s(), "explanation": s(), "expected_answers": arr(s()),
            "typical_mistakes": arr(s()), "help": arr(s()), "refs": arr(s()) }),
        &[
            "phase",
            "minutes",
            "title",
            "teacher",
            "explanation",
            "expected_answers",
            "typical_mistakes",
            "help",
            "refs",
        ],
    )
}

/// 2026-12-14: at most six points (the prompt asks for five). Without an end to the list Bielik went
/// on with the next fields as points: "Notes for teacher: ...", "refs".
fn slide() -> Value {
    obj(
        json!({ "title": s(), "bullets": arr_n(s(), 0, 6), "example": ns(), "notes": ns(), "refs": arr(s()) }),
        &["title", "bullets", "example", "notes", "refs"],
    )
}

/// A worksheet task; Phase 22: with the pilot teacher's part (A/B/C), minutes and points.
fn task() -> Value {
    obj(
        json!({ "kind": { "type": "string", "enum": ["worked", "guided", "independent"] }, "instruction": s(),
            "steps": arr(s()), "hints": arr(s()), "answer": s(), "lines": int(),
            "part": { "type": "string", "enum": ["A", "B", "C"] }, "minutes": int(), "points": int() }),
        &[
            "kind",
            "instruction",
            "steps",
            "hints",
            "answer",
            "lines",
            "part",
            "minutes",
            "points",
        ],
    )
}

fn scene() -> Value {
    obj(
        json!({ "seconds": int(), "narration": s(), "visual": s(), "on_screen_text": s() }),
        &["seconds", "narration", "visual", "on_screen_text"],
    )
}

fn entry() -> Value {
    obj(
        json!({ "term": s(), "explanation": s(), "example": ns() }),
        &["term", "explanation", "example"],
    )
}

/// Phase 21: a section of the pupils' note; Phase 22: with the explanation in full sentences.
fn note_section() -> Value {
    obj(
        json!({ "title": s(), "text": s(), "points": arr(s()) }),
        &["title", "text", "points"],
    )
}

/// Phase 22: one worked example.
fn example() -> Value {
    obj(
        json!({ "title": s(), "situation": s(), "analysis": s(), "shows": s() }),
        &["title", "situation", "analysis", "shows"],
    )
}

/// Phase 22: the case study with its data and questions.
fn case_study() -> Value {
    let q = obj(json!({ "text": s(), "answer": s() }), &["text", "answer"]);
    obj(
        json!({ "title": s(), "description": s(), "table": arr(arr(s())), "questions": arr_n(q, 1, 6) }),
        &["title", "description", "table", "questions"],
    )
}

/// Phase 22: the review's check question. Phase 22 E3 (the real-model check of 2026-12-10): the
/// model writes the correct answer and the wrong ones apart, and `fit` makes the options - asked
/// for `options` and an `answer` copied from them, Bielik gave all four options as the answer
/// three times running, with the reason in the prompt; this way one answer is the only shape.
fn check_question() -> Value {
    obj(
        json!({ "text": s(), "correct": s(), "wrong": arr_n(s(), 2, 3), "hint": s(), "feedback": s() }),
        &["text", "correct", "wrong", "hint", "feedback"],
    )
}

/// Phase 21: a prompt of the exit ticket.
fn prompt() -> Value {
    obj(
        json!({ "text": s(), "kind": { "type": "string", "enum": ["open", "scale", "choice"] }, "options": arr(s()) }),
        &["text", "kind", "options"],
    )
}

fn groups() -> Value {
    arr(obj(
        json!({ "name": s(), "questions": arr(question()) }),
        &["name", "questions"],
    ))
}

fn question() -> Value {
    obj(
        json!({ "text": s(), "kind": { "type": "string", "enum": ["open", "choice", "calc"] }, "options": arr(s()),
            "points": int(), "answer": s() }),
        &["text", "kind", "options", "points", "answer"],
    )
}

/// Schema of a whole material.
pub fn material(kind: &str) -> Value {
    let mut v = material_shape(kind);
    // 2026-12-14: also where the counts are left out (a "Popraw" note): no text may run on.
    if kind == "note" {
        bound_note(&mut v);
    }
    v
}

fn material_shape(kind: &str) -> Value {
    match kind {
        "scenario" => obj(
            json!({ "objectives": arr(s()), "student_goals": arr(s()), "methods": arr(s()), "forms": arr(s()),
                "aids": arr(s()), "prior_knowledge": s(), "closure": s(), "steps": arr_n(step(), 3, 12) }),
            &[
                "objectives",
                "student_goals",
                "methods",
                "forms",
                "aids",
                "prior_knowledge",
                "steps",
                "closure",
            ],
        ),
        "presentation" => obj(json!({ "slides": arr_n(slide(), 1, 30) }), &["slides"]),
        "animation" => obj(
            json!({ "title": s(), "scenes": arr_n(scene(), 6, 12) }),
            &["title", "scenes"],
        ),
        "worksheet" => obj(
            json!({ "title": s(), "tasks": arr_n(task(), 1, 30) }),
            &["title", "tasks"],
        ),
        "vademecum" => obj(
            json!({ "title": s(), "sections": arr(obj(json!({ "title": s(), "items": arr_n(entry(), 1, 20) }), &["title", "items"])) }),
            &["title", "sections"],
        ),
        "quiz" => obj(
            json!({ "title": s(), "minutes": int(), "grading": s(), "variants": groups() }),
            &["title", "minutes", "variants", "grading"],
        ),
        // Phase 21: the pupils' note, the test, the exit ticket and the spreadsheet.
        "note" => obj(
            json!({ "title": s(), "sections": arr(note_section()), "terms": arr(entry()), "remember": arr(s()) }),
            &["title", "sections", "terms", "remember"],
        ),
        "test" => obj(
            json!({ "title": s(), "minutes": int(), "variants": groups(),
                "scale": arr(obj(json!({ "grade": s(), "from_percent": int() }), &["grade", "from_percent"])) }),
            &["title", "minutes", "variants", "scale"],
        ),
        "exit_ticket" => obj(
            json!({ "title": s(), "prompts": arr_n(prompt(), 2, 4), "checklist": arr(s()), "check": check_question() }),
            &["title", "prompts", "checklist", "check"],
        ),
        // Phase 22: the examples with a case study and the adapted version.
        "examples" => obj(
            json!({ "title": s(), "examples": arr_n(example(), 4, 6), "case_study": case_study() }),
            &["title", "examples", "case_study"],
        ),
        "adapted" => obj(
            json!({ "title": s(), "sections": arr(note_section()), "steps": arr(s()), "tasks": arr(task()) }),
            &["title", "sections", "steps", "tasks"],
        ),
        "spreadsheet" => obj(
            json!({ "title": s(), "tasks": arr(s()),
                "sheets": arr_n(obj(json!({ "name": s(), "rows": arr(arr(s())) }), &["name", "rows"]), 1, 5) }),
            &["title", "tasks", "sheets"],
        ),
        // No kind falls back to another one's shape any more (Phase 21): an unknown kind gets
        // an empty object, which no material validates against.
        _ => obj(json!({}), &[]),
    }
}

/// Longest explanation (`text`) of a section, in characters (about 350 words): held past its natural end, Bielik once ran a section on until
/// the token limit cut the answer off (27 000 characters, a rejected attempt).
pub const NOTE_SECTION_MAX_CHARS: u64 = 2_400;

/// Item counts of each wzór, from its own words (the kind's prompt for `standard`, `PRESETS`
/// otherwise): (kind, preset, list, min, max).
pub(super) const COUNTS: [(&str, &str, &str, u32, u32); 11] = [
    ("presentation", "standard", "slides", 8, 14),
    ("presentation", "short", "slides", 5, 7),
    ("worksheet", "standard", "tasks", 10, 12),
    ("worksheet", "practice", "tasks", 8, 12),
    ("worksheet", "levels", "tasks", 6, 9),
    ("note", "standard", "terms", 5, 10),
    ("note", "standard", "remember", 3, 5),
    ("note", "page", "sections", 2, 5),
    ("note", "page", "terms", 3, 6),
    ("note", "glossary", "terms", 8, 15),
    ("note", "notebook", "terms", 0, 3),
];

/// Phase 22 E3 (real-model check, 2026-12-10): Bielik 11B wrote 5 slides, 3 worksheet tasks and
/// a 312-word study note where the prompt asks for 8-14, 10-12 and 1000-1400 words. The material
/// schema with the counts of the chosen wzór (`preset`, `standard` for the usual one): local
/// grammars enforce them, cloud providers get them stripped (`llm::json_text::cloud_schema`) and
/// follow the prompt. The caller keeps `material` when a note of the teacher's may ask otherwise.
pub fn material_counted(kind: &str, preset: &str) -> Value {
    let mut v = material(kind);
    for (_, _, list, min, max) in COUNTS
        .iter()
        .filter(|(k, p, ..)| *k == kind && *p == preset)
    {
        let a = &mut v["properties"][*list];
        a["minItems"] = json!(min);
        a["maxItems"] = json!(max);
    }
    // 2026-12-14: the full note is asked for in named fields (`note.rs`), not as a list.
    if kind == "note" && preset == "standard" {
        super::note::fields(&mut v);
    }
    // 2026-12-15: the usual worksheet in a list per part (`worksheet.rs`).
    if kind == "worksheet" && preset == "standard" {
        super::worksheet::fields(&mut v);
    }
    v
}

/// Phase 27 (the real-model run, 2026-12-14): no text of the note can run on. Only a section's
/// explanation had a longest length, and Bielik ran another text on to 30 000 characters, cut off
/// by the token limit - a rejected attempt of six minutes. The limits are far above a good answer.
fn bound_note(v: &mut Value) {
    let text = |max: u32| json!({ "type": "string", "maxLength": max });
    let p = &mut v["properties"];
    p["title"] = text(200);
    p["remember"]["items"] = text(400);
    let section = &mut p["sections"]["items"]["properties"];
    section["title"] = text(200);
    section["text"]["maxLength"] = json!(NOTE_SECTION_MAX_CHARS);
    section["points"] = arr_n(text(300), 0, 8);
    let term = &mut p["terms"]["items"]["properties"];
    term["term"] = text(120);
    term["explanation"] = text(600);
    term["example"]["maxLength"] = json!(400);
}

/// Schema of one item of a material, wrapped as `{ "item": ... }`.
pub fn item(kind: &str) -> Value {
    let inner = match kind {
        "scenario" => step(),
        "presentation" => slide(),
        "animation" => scene(),
        "worksheet" | "adapted" => task(),
        "examples" => example(),
        "vademecum" => entry(),
        "quiz" | "test" => question(),
        "note" => note_section(),
        "exit_ticket" => prompt(),
        _ => obj(json!({}), &[]),
    };
    obj(json!({ "item": inner }), &["item"])
}

/// Phase 27: a choice question written again (`repair`) - the correct answer apart from the wrong.
pub fn choice() -> Value {
    obj(
        json!({ "text": s(), "correct": s(), "wrong": arr_n(s(), 2, 3) }),
        &["text", "correct", "wrong"],
    )
}

/// 2026-12-15: an open or calculated question for the other group (`twins`).
pub fn twin() -> Value {
    obj(json!({ "text": s(), "answer": s() }), &["text", "answer"])
}

/// Phase 27: one item made into two (a slide split by the teacher's wish).
pub fn item_split(kind: &str) -> Value {
    let mut one = item(kind)["properties"]["item"].clone();
    if kind == "presentation" {
        one["properties"]["bullets"]["maxItems"] = json!(4); // as the prompt says
    }
    obj(json!({ "item": one, "second": one }), &["item", "second"])
}

/// Phase 21: up to three short questions (local grammars enforce the count and the length).
pub fn questions() -> Value {
    let q = json!({ "type": "string", "maxLength": 200 });
    obj(json!({ "questions": arr_n(q, 0, 3) }), &["questions"])
}

/// Schema of a pack review.
pub fn review() -> Value {
    let issue = obj(
        json!({ "kind": ns(), "path": ns(), "severity": { "type": "string", "enum": ["error", "warning", "suggestion"] }, "message": s() }),
        &["kind", "path", "severity", "message"],
    );
    obj(json!({ "issues": arr(issue) }), &["issues"])
}
