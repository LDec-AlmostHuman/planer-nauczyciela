//! Model readiness for the laptop kit's status lights (Phase 15, 2026-11-05). A local model
//! server (llama.cpp) answers `GET /health` with 200 once the model is loaded and 503 while it is
//! still loading; cloud providers are not probed (no tokens spent, no network needed to render).

use serde::Serialize;

/// What the status lights show for the AI model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelState {
    /// Loaded and answering.
    Ready,
    /// Server up, model still loading into memory.
    Loading,
    /// Server not reachable.
    Down,
    /// Cloud provider - not probed.
    Remote,
}

/// Map a local model server's `/health` answer to a state.
pub fn from_health(status: Option<u16>) -> ModelState {
    match status {
        Some(200) => ModelState::Ready,
        Some(503) => ModelState::Loading,
        _ => ModelState::Down,
    }
}

#[cfg(test)]
mod tests {
    use super::{ModelState, from_health};

    #[test]
    fn test_health_codes_map_to_states() {
        assert_eq!(from_health(Some(200)), ModelState::Ready);
        assert_eq!(from_health(Some(503)), ModelState::Loading);
        assert_eq!(from_health(Some(404)), ModelState::Down);
        assert_eq!(from_health(None), ModelState::Down);
    }

    #[test]
    fn test_state_serializes_snake_case() {
        assert_eq!(
            serde_json::to_string(&ModelState::Loading).unwrap(),
            "\"loading\""
        );
    }
}
