//! Phase 22 (the pilot teacher's prototype: "Kopiuj polecenie → Otwórz ChatGPT → Wklej wynik"): the two
//! "providers" behind the teacher's own ChatGPT or Claude chat. `Capture` records the request a
//! pipeline would send and stops, so the prompt the teacher copies is exactly the model's;
//! `Pasted` answers with the text the teacher pasted back, so it goes through exactly the
//! parsing, normalising and checks a model's answer goes through. The pipelines do not change.

use crate::types::{Completion, LlmError, Request};
use std::sync::{Arc, Mutex};

/// Where `Provider::Capture` puts the request it was given.
#[derive(Debug, Clone, Default)]
pub struct Capture(Arc<Mutex<Option<Request>>>);

impl Capture {
    /// The first request recorded, if any.
    pub fn take(&self) -> Option<Request> {
        self.0.lock().ok().and_then(|mut s| s.take())
    }

    /// Record the request (the first one only - a pipeline stops at the error) and stop.
    pub(crate) fn complete(&self, req: &Request) -> Result<Completion, LlmError> {
        if let Ok(mut s) = self.0.lock()
            && s.is_none()
        {
            *s = Some(req.clone());
        }
        Err(LlmError::Captured)
    }
}

/// The teacher's pasted answer as the completion: the JSON object out of the chat's code fence
/// or sentences around it (as from a model, `json_text::extract`); no tokens billed here.
pub(crate) fn pasted(text: &str) -> Completion {
    Completion {
        text: crate::json_text::extract(text.trim()).to_string(),
        input_tokens: 0,
        output_tokens: 0,
        model: "chat".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Hint, Tier};

    #[test]
    fn test_the_json_is_taken_out_of_the_chat_answer() {
        let a = "Oto pakiet:\n```json\n{\"a\": {\"b\": 1}}\n```\nPowodzenia!";
        assert_eq!(pasted(a).text, "{\"a\": {\"b\": 1}}");
        assert_eq!(pasted("  brak  ").text, "brak");
        assert_eq!(pasted(a).output_tokens, 0);
    }

    #[test]
    fn test_capture_keeps_the_first_request_and_stops() {
        let c = Capture::default();
        let req = |u: &str| Request {
            tier: Tier::Lessons,
            system: "S".into(),
            user: u.into(),
            schema: serde_json::json!({}),
            max_tokens: 10,
            hint: Hint::StudioReview,
        };
        assert!(matches!(c.complete(&req("one")), Err(LlmError::Captured)));
        let _ = c.complete(&req("two"));
        assert_eq!(c.take().map(|r| r.user), Some("one".to_string()));
        assert!(c.take().is_none());
    }
}
