//! JSON Schema -> GBNF grammar for llama.cpp's `grammar` field (Phase 16, 2026-11-09).
//! Docker Model Runner (Bielik on a Mac's GPU) offers only the chat endpoint, where llama.cpp's
//! own JSON modes fail for Bielik v3; a raw grammar works there. Converting our schema (rather
//! than sending a generic JSON grammar) makes every required field and enum value mandatory, so
//! the pipeline's validation passes on the first attempt. Supports the subset our schemas use:
//! object (properties, required), array (items, minItems, maxItems), string, integer, number,
//! boolean, null, type lists, string enums and anyOf. Anything else -> None (the generic JSON
//! grammar is used). 2026-11-10: array lengths - a part of N lessons must hold exactly N (Bielik
//! sometimes closed the list after the first lesson). Later the same day: string maxLength.
//! 2026-12-10: string minLength (the study note's sections).

use serde_json::Value;

const BASE: &str = r#"space ::= | " " | "\n"{1,2} [ \t]{0,20}
string ::= "\"" char* "\""
char ::= [^"\\\x7F\x00-\x1F] | [\\] (["\\/bfnrt] | "u" [0-9a-fA-F]{4})
integer ::= "-"? ("0" | [1-9] [0-9]{0,15})
number ::= integer ("." [0-9]{1,16})? ([eE] [-+]? [0-9]{1,16})?
boolean ::= "true" | "false"
null ::= "null"
"#;

/// Grammar for `schema`, or None when it uses something this converter does not know.
pub fn grammar(schema: &Value) -> Option<String> {
    let mut rules = Vec::new();
    let root = rule(schema, &mut rules)?;
    let mut out = format!("root ::= space {root} space\n");
    for (i, body) in rules.iter().enumerate() {
        out.push_str(&format!("r{i} ::= {body}\n"));
    }
    out.push_str(BASE);
    Some(out)
}

/// The rule name (or inline expression) for one schema node; new rules are appended.
fn rule(s: &Value, rules: &mut Vec<String>) -> Option<String> {
    if let Some(alts) = s.get("anyOf").and_then(Value::as_array) {
        let parts: Option<Vec<String>> = alts.iter().map(|a| rule(a, rules)).collect();
        return Some(push(rules, parts?.join(" | ")));
    }
    if let Some(values) = s.get("enum").and_then(Value::as_array) {
        let parts: Option<Vec<String>> = values.iter().map(|v| v.as_str().map(literal)).collect();
        return Some(push(rules, parts?.join(" | ")));
    }
    match s.get("type")? {
        Value::Array(types) => {
            let parts: Option<Vec<String>> = types
                .iter()
                .map(|t| t.as_str().and_then(|t| typed(t, s, rules)))
                .collect();
            Some(push(rules, parts?.join(" | ")))
        }
        Value::String(t) => typed(t, s, rules),
        _ => None,
    }
}

fn typed(t: &str, s: &Value, rules: &mut Vec<String>) -> Option<String> {
    Some(match t {
        // 2026-11-10: a string's maxLength, so a short answer (a reason) cannot run on.
        // 2026-12-10 (Phase 22 E3): and minLength, so a section of the study note is not two
        // sentences (Bielik on a Mac's GPU takes this grammar).
        "string"
            if s.get("maxLength").and_then(Value::as_u64).is_some()
                || s.get("minLength").and_then(Value::as_u64).is_some() =>
        {
            let min = s.get("minLength").and_then(Value::as_u64).unwrap_or(0);
            let chars = match s.get("maxLength").and_then(Value::as_u64) {
                Some(max) if max < min => return None,
                Some(max) => format!("char{{{min},{max}}}"),
                None => format!("char{{{min},}}"),
            };
            push(rules, format!("\"\\\"\" {chars} \"\\\"\""))
        }
        "string" | "integer" | "number" | "boolean" | "null" => t.to_string(),
        "array" => {
            let item = rule(s.get("items")?, rules)?;
            let min = s.get("minItems").and_then(Value::as_u64).unwrap_or(0);
            let max = s.get("maxItems").and_then(Value::as_u64);
            if max.is_some_and(|m| m < min.max(1)) {
                return None;
            }
            let more = format!("( space \",\" space {item} )");
            let body = match (min, max) {
                (0, None) => format!("( {item} {more}* )?"),
                (0, Some(m)) => format!("( {item} {more}{{0,{}}} )?", m - 1),
                (n, None) => format!("{item} {more}{{{},}}", n - 1),
                (n, Some(m)) => format!("{item} {more}{{{},{}}}", n - 1, m - 1),
            };
            push(rules, format!("\"[\" space {body} space \"]\""))
        }
        "object" => object(s, rules)?,
        _ => return None,
    })
}

/// Properties in schema order: required ones always, optional ones each optional after them.
fn object(s: &Value, rules: &mut Vec<String>) -> Option<String> {
    let props = s.get("properties").and_then(Value::as_object)?;
    let required: Vec<&str> = s
        .get("required")
        .and_then(Value::as_array)
        .map(|r| r.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if required.is_empty() {
        return None;
    }
    let mut must = Vec::new();
    let mut may = Vec::new();
    for (name, sub) in props {
        let kv = format!("{} space \":\" space {}", literal(name), rule(sub, rules)?);
        if required.contains(&name.as_str()) {
            must.push(kv);
        } else {
            may.push(format!("( space \",\" space {kv} )?"));
        }
    }
    if must.len() != required.len() {
        return None;
    }
    let body = must.join(" space \",\" space ");
    Some(push(
        rules,
        format!("\"{{\" space {body} {} space \"}}\"", may.join(" ")),
    ))
}

/// 2026-12-14: an equal rule is written once. The study note's six equal sections made the grammar
/// more than twice as long, and a server refuses a grammar that grows too large.
fn push(rules: &mut Vec<String>, body: String) -> String {
    if let Some(i) = rules.iter().position(|r| *r == body) {
        return format!("r{i}");
    }
    rules.push(body);
    format!("r{}", rules.len() - 1)
}

/// A JSON string literal as a GBNF terminal: `"title"` -> `"\"title\""`.
fn literal(text: &str) -> String {
    let json = serde_json::to_string(text).unwrap_or_default();
    format!("\"{}\"", json.replace('\\', "\\\\").replace('"', "\\\""))
}

#[cfg(test)]
mod tests;
