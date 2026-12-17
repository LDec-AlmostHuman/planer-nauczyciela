//! Phase 22 (the pilot teacher's prototype: "Wklej pełny pakiet JSON → Wczytaj pakiet - wypełni wszystkie pola
//! naraz"): every waiting material of a lesson in one prompt for the teacher's own ChatGPT or
//! Claude chat. The brief and the approved proposal are said once, then each material's own
//! instructions (`material::part`, the same text a model gets for it alone); the answer is one
//! JSON object with a field per material, which the portal splits and checks material by
//! material exactly like a model's answers.

use super::{material, prompts, schemas};
use domain::studio::{MaterialTask, kind_of};
use llm::{Hint, Request, Tier};
use serde_json::{Map, Value, json};

/// What the teacher copies into their chat (B2): the model's instructions and task, then how to
/// answer - one JSON object of the schema, nothing around it, no pupils' personal data. A pack may
/// come in parts: the chat gives the materials that fit whole, the next prompt asks for the rest.
/// With `questions` ("Asystent zada najpierw pytania"), the chat may first ask the teacher up to
/// three questions in the conversation - the chat's way of the questions round.
pub fn chat_text(req: &Request, pack: bool, questions: bool) -> String {
    let ask = if questions {
        "\n\nZanim odpowiesz, zadaj mi najpierw do trzech krótkich pytań o to, czego brakuje w opisie \
lekcji i co najbardziej zmieni propozycję. Gdy odpowiem, podaj odpowiedź według zasad poniżej."
    } else {
        ""
    };
    let mut s = format!(
        "{}\n\n{}{ask}\n\n## Odpowiedź\nOdpowiedz wyłącznie jednym obiektem JSON, bez tekstu przed nim i po nim \
(może być w bloku ```json). Obiekt ma dokładnie pola, typy i liczby elementów z tego schematu JSON:\n{}\n\
Pisz po polsku. Nie dopisuj danych osobowych uczniów.",
        req.system.trim(),
        req.user.trim(),
        serde_json::to_string(&req.schema).unwrap_or_default()
    );
    if pack {
        s.push_str(
            "\nJeśli wszystkie materiały nie zmieszczą się w jednej odpowiedzi, podaj w obiekcie tylko te, \
które zmieścisz w całości - o pozostałe poproszę w następnej wiadomości.",
        );
    }
    s
}

/// The pack prompt, or `None` without tasks.
pub fn pack_request(tasks: &[MaterialTask]) -> Option<Request> {
    let first = tasks.first()?;
    let codes: Vec<&str> = tasks.iter().map(|t| t.kind.as_str()).collect();
    let mut user = material::head(first);
    user.push_str(&format!(
        "Przygotuj w jednej odpowiedzi wszystkie materiały wymienione niżej ({}). Odpowiedz jednym \
obiektem JSON, w którym każdy materiał jest polem nazwanym jego kodem. Materiały mają być spójne ze sobą: te \
same dane, liczby, nazwy i przykłady. W polach refs scenariusza i slajdów podaj elementy innych materiałów z tej \
odpowiedzi w postaci kod/lista/numer, licząc od 0 (np. worksheet/tasks/0, examples/examples/1, \
quiz/variants/0/questions/2).\n",
        codes.join(", ")
    ));
    for t in tasks {
        let name = kind_of(&t.kind).map_or(t.kind.as_str(), |k| k.name);
        user.push_str(&format!(
            "\n### {} ({name})\n{}\n",
            t.kind,
            material::part(t)
        ));
    }
    let mut props = Map::new();
    for c in &codes {
        props.insert((*c).to_string(), schemas::material(c));
    }
    Some(Request {
        tier: Tier::Outline,
        system: prompts::SYSTEM.into(),
        user,
        schema: json!({ "type": "object", "additionalProperties": false,
            "required": codes, "properties": Value::Object(props) }),
        max_tokens: 32_000,
        hint: Hint::StudioMaterial {
            topic: first.input.topic.clone(),
            kind: "pack".into(),
        },
    })
}
