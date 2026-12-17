//! LLM providers behind one enum: `mock` (deterministic, for dev/tests/demo), `anthropic`
//! (Messages API) and `openai` (OpenAI-compatible: Ollama, vLLM, Mistral, Bielik/PLLuM servers).
//! Prompts are not built here - see the `pipeline` crate.

mod anthropic;
pub mod chat;
pub mod cloud;
mod json_text;
mod llamacpp;
mod mock;
mod mock_homework;
mod mock_report;
mod mock_studio;
mod mock_studio_more;
mod mock_version;
mod openai;
pub mod progress;
pub mod schema_gbnf;
pub mod status;
mod stream;
pub mod types;

pub use json_text::{JsonMode, cloud_schema};
pub use status::ModelState;
pub use types::{Completion, Hint, LlmError, Request, Tier};

/// Provider configuration (from the gateway environment).
#[derive(Debug, Clone)]
pub struct ProviderConfig {
    /// `mock` | `anthropic` | `openai`.
    pub kind: String,
    /// Base URL (e.g. `https://api.anthropic.com`, `http://ollama:11434`).
    pub base_url: String,
    /// API key (empty for local servers).
    pub api_key: String,
    /// Model per tier: outline, lessons, bulk.
    pub models: [String; 3],
    /// Request timeout in seconds (600 for cloud models; a local model on a laptop CPU needs more).
    pub timeout_secs: u64,
    /// How an OpenAI-compatible server is made to answer with JSON (Phase 15: `Grammar` for
    /// llama.cpp with Bielik v3).
    pub json_mode: JsonMode,
}

/// A configured provider.
#[derive(Debug, Clone)]
pub enum Provider {
    /// Deterministic placeholder content.
    Mock,
    /// Anthropic Messages API.
    Anthropic(anthropic::Client),
    /// OpenAI-compatible chat completions.
    OpenAi(openai::Client),
    /// Phase 22: records the request for the teacher's own chat and stops (`chat::Capture`).
    Capture(chat::Capture),
    /// Phase 22: the answer the teacher pasted back from their chat.
    Pasted(String),
}

/// Times a request that never reached the server is sent again.
const SEND_RETRIES: u32 = 3;

impl Provider {
    /// Phase 25 B5 (2026-12-12): a local model - an OpenAI-compatible server without an API key
    /// (`ProviderConfig::api_key`: "empty for local servers"): Bielik in llama.cpp in the laptop
    /// kit, Docker Model Runner on a Mac, a school's own server. The cloud providers, the
    /// teacher's own key and the teacher's own chat are not.
    pub fn is_local(&self) -> bool {
        matches!(self, Provider::OpenAi(c) if c.keyless())
    }

    /// Build a provider from configuration.
    pub fn from_config(c: &ProviderConfig) -> Result<Provider, LlmError> {
        let mut b =
            reqwest::Client::builder().timeout(std::time::Duration::from_secs(c.timeout_secs));
        // 2026-11-10 kit rehearsal: the requirements map sends about 60 short requests per unit, and
        // reusing a kept-alive connection the local llama.cpp server had just closed failed one
        // ("error sending request") - the job went back to the queue and the unit started over. A
        // local server (plain http) gets a fresh connection per request; `complete` also retries.
        if c.base_url.starts_with("http://") {
            b = b.pool_max_idle_per_host(0);
        }
        let http = b.build().map_err(|e| LlmError::Config(e.to_string()))?;
        match c.kind.as_str() {
            "mock" => Ok(Provider::Mock),
            "anthropic" => Ok(Provider::Anthropic(anthropic::Client::new(http, c))),
            "openai" => Ok(Provider::OpenAi(openai::Client::new(http, c))),
            other => Err(LlmError::Config(format!("unknown provider {other}"))),
        }
    }

    /// Run one completion; a request that never reached the server is sent again (up to
    /// `SEND_RETRIES` times, 2 s apart) - only then the model counts as unavailable.
    pub async fn complete(&self, req: &Request) -> Result<Completion, LlmError> {
        let mut tries = 0;
        loop {
            match self.complete_once(req).await {
                Err(LlmError::Send(e)) if tries < SEND_RETRIES => {
                    tries += 1;
                    tracing::warn!(tries, error = %e, "request not sent, sending again");
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                }
                other => return other,
            }
        }
    }

    async fn complete_once(&self, req: &Request) -> Result<Completion, LlmError> {
        match self {
            Provider::Mock => {
                let _guard = stream::RequestGuard::start();
                let c = mock::complete(req);
                progress::on_text(&c.text, 1);
                Ok(c)
            }
            Provider::Anthropic(c) => c.complete(req).await,
            Provider::OpenAi(c) => c.complete(req).await,
            Provider::Capture(c) => c.complete(req),
            Provider::Pasted(text) => Ok(chat::pasted(text)),
        }
    }

    /// Provider name for logs.
    pub fn name(&self) -> &'static str {
        match self {
            Provider::Mock => "mock",
            Provider::Anthropic(_) => "anthropic",
            Provider::OpenAi(_) => "openai",
            Provider::Capture(_) | Provider::Pasted(_) => "chat",
        }
    }

    /// Readiness of the model behind the provider (status lights of the laptop kit).
    pub async fn state(&self) -> ModelState {
        match self {
            Provider::Mock | Provider::Capture(_) | Provider::Pasted(_) => ModelState::Ready,
            Provider::Anthropic(_) => ModelState::Remote,
            Provider::OpenAi(c) => c.health().await,
        }
    }

    /// Model used for lesson content (shown next to the status light), if configured.
    pub fn model_label(&self) -> Option<String> {
        match self {
            Provider::OpenAi(c) => Some(c.model(1).to_string()),
            _ => None,
        }
    }
}
