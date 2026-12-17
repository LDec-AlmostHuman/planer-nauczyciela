//! HTTP client for the LLM gateway.

use crate::ai::AiRoute;
use crate::state::AppState;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::time::Duration;

/// Gateway call failure, mapped to job error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayError {
    /// Network error or 5xx - worth retrying.
    Unavailable,
    /// Licence missing/expired/forged.
    LicenceRejected,
    /// The gateway could not produce usable output.
    Failed,
    /// Daily AI budget of the licence used up.
    BudgetExceeded,
    /// Phase 20: a quick change of a studio proposal came back unchanged (gateway 409).
    Unchanged,
    /// Phase 21: the provider's rate limit (own key) - wait this many seconds.
    RateLimited(u64),
    /// Phase 21: no credit on the own key's account (`spend_limit`: the monthly cap set in the
    /// provider's console instead).
    Quota {
        /// The cap set in the console, not an empty balance.
        spend_limit: bool,
    },
    /// Phase 21: the provider rejected the stored key, or the setting is not usable.
    KeyRejected,
    /// Phase 21: a cloud assistant is chosen but no key is stored (or it cannot be decrypted).
    KeyMissing,
    /// Phase 21: this gateway runs only its own model.
    OwnKeysDisabled,
}

/// How long a job waits when the account has no credit or hit its cap - the teacher may top up
/// at any time ("Odśwież" tries at once).
pub const QUOTA_WAIT: Duration = Duration::from_secs(15 * 60);

impl GatewayError {
    /// Stable error code stored on the job.
    pub fn code(self) -> &'static str {
        match self {
            GatewayError::Unavailable => "gateway_unavailable",
            GatewayError::LicenceRejected => "gateway_licence_rejected",
            GatewayError::Failed => "generation_failed",
            GatewayError::BudgetExceeded => "gateway_budget_exceeded",
            GatewayError::Unchanged => "proposal_unchanged",
            GatewayError::RateLimited(_) => "provider_rate_limited",
            GatewayError::Quota { spend_limit: false } => "provider_quota",
            GatewayError::Quota { spend_limit: true } => "provider_spend_limit",
            GatewayError::KeyRejected => "provider_key_rejected",
            GatewayError::KeyMissing => "ai_key_missing",
            GatewayError::OwnKeysDisabled => "own_keys_disabled",
        }
    }

    /// Phase 21: a limit or empty credit is waited out, not failed - how long, and the reason
    /// shown to the teacher (`rate_limit` | `quota` | `spend_limit`).
    pub fn pause(self) -> Option<(Duration, &'static str)> {
        match self {
            GatewayError::RateLimited(s) => Some((Duration::from_secs(s.max(5)), "rate_limit")),
            GatewayError::Quota { spend_limit: false } => Some((QUOTA_WAIT, "quota")),
            GatewayError::Quota { spend_limit: true } => Some((QUOTA_WAIT, "spend_limit")),
            _ => None,
        }
    }
}

/// Who asks the gateway: the school's licence and (Phase 21) the teacher's or school's own AI
/// assistant - `None` runs the gateway's own model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    /// The school's licence code.
    pub code: String,
    /// Own provider, model and key.
    pub ai: Option<AiRoute>,
}

impl Caller {
    /// The licence only (the gateway's own model).
    pub fn licence(code: impl Into<String>) -> Self {
        Caller {
            code: code.into(),
            ai: None,
        }
    }

    /// Phase 22: the teacher's assistant is their own ChatGPT or Claude chat.
    pub fn chat(&self) -> bool {
        self.ai.as_ref().is_some_and(AiRoute::is_chat)
    }
}

/// POST a task to the gateway.
pub async fn call<T: Serialize, R: DeserializeOwned>(
    state: &AppState,
    path: &str,
    caller: &Caller,
    task: &T,
) -> Result<R, GatewayError> {
    call_job(state, path, caller, None, task).await
}

/// POST a task with the id its live progress is asked for under (2026-11-10, `/api/progress`).
pub async fn call_job<T: Serialize, R: DeserializeOwned>(
    state: &AppState,
    path: &str,
    caller: &Caller,
    job_id: Option<&str>,
    task: &T,
) -> Result<R, GatewayError> {
    send(state, path, caller, job_id, task)
        .await
        .map_err(Refusal::error)
}

/// A gateway answer other than a usable 200 (Phase 22: the teacher's pasted answer is refused
/// with its reason, `chat.rs`).
#[derive(Debug)]
pub enum Refusal {
    /// Not reached, or a 200 that could not be read.
    Failed(GatewayError),
    /// Status and body.
    Answer(u16, serde_json::Value),
}

impl Refusal {
    /// As a job error.
    pub fn error(self) -> GatewayError {
        match self {
            Refusal::Failed(g) => g,
            Refusal::Answer(status, body) => classify(status, &body),
        }
    }
}

/// POST to the gateway with the licence, the job id and (when chosen) the own AI assistant.
pub async fn send<T: Serialize, R: DeserializeOwned>(
    state: &AppState,
    path: &str,
    caller: &Caller,
    job_id: Option<&str>,
    task: &T,
) -> Result<R, Refusal> {
    let url = format!("{}{path}", state.config.gateway_url.trim_end_matches('/'));
    let mut rb = state.http.post(url).header("x-licence-code", &caller.code);
    if let Some(id) = job_id {
        rb = rb.header("x-job-id", id);
    }
    // Phase 22: the teacher's own chat is not a gateway provider - a task it cannot take yet
    // (the rozkład, Module B5) runs on the gateway's own model.
    if let Some(ai) = caller.ai.as_ref().filter(|a| !a.is_chat()) {
        rb = rb
            .header("x-ai-provider", &ai.provider)
            .header("x-ai-model", &ai.model)
            .header("x-ai-key", &ai.key);
    }
    let res = rb.json(task).send().await.map_err(|e| {
        tracing::warn!(error = %e, "gateway unreachable");
        Refusal::Failed(GatewayError::Unavailable)
    })?;
    let status = res.status().as_u16();
    if status == 200 {
        return res
            .json::<R>()
            .await
            .map_err(|_| Refusal::Failed(GatewayError::Failed));
    }
    let body: serde_json::Value = res.json().await.unwrap_or_default();
    Err(Refusal::Answer(status, body))
}

/// A gateway answer other than 200 as an error (status and the body's `error` code).
pub fn classify(status: u16, body: &serde_json::Value) -> GatewayError {
    let code = body["error"].as_str().unwrap_or_default();
    match (status, code) {
        (_, "provider_key_rejected" | "own_key_invalid") => GatewayError::KeyRejected,
        (_, "own_keys_disabled") => GatewayError::OwnKeysDisabled,
        (_, "provider_rate_limited") => {
            GatewayError::RateLimited(body["retry_after"].as_u64().unwrap_or(30))
        }
        (_, "provider_quota") => GatewayError::Quota {
            spend_limit: body["kind"].as_str() == Some("spend_limit"),
        },
        (401 | 403, _) => GatewayError::LicenceRejected,
        (409, _) => GatewayError::Unchanged,
        (429, _) => GatewayError::BudgetExceeded,
        (502, _) => GatewayError::Failed,
        _ => GatewayError::Unavailable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_provider_answers_become_their_own_errors() {
        let rl = json!({ "error": "provider_rate_limited", "retry_after": 42 });
        assert_eq!(classify(429, &rl), GatewayError::RateLimited(42));
        assert_eq!(
            classify(429, &json!({ "error": "budget_exceeded" })),
            GatewayError::BudgetExceeded
        );
        let q = json!({ "error": "provider_quota", "kind": "spend_limit" });
        assert_eq!(classify(402, &q), GatewayError::Quota { spend_limit: true });
        assert_eq!(
            classify(401, &json!({ "error": "provider_key_rejected" })),
            GatewayError::KeyRejected
        );
        assert_eq!(
            classify(403, &json!({ "error": "licence_invalid" })),
            GatewayError::LicenceRejected
        );
    }

    #[test]
    fn test_limits_pause_and_other_errors_do_not() {
        assert_eq!(
            GatewayError::RateLimited(42).pause(),
            Some((Duration::from_secs(42), "rate_limit"))
        );
        assert_eq!(
            GatewayError::Quota { spend_limit: false }.pause(),
            Some((QUOTA_WAIT, "quota"))
        );
        assert_eq!(GatewayError::KeyRejected.pause(), None);
        assert_eq!(GatewayError::Failed.pause(), None);
    }
}
