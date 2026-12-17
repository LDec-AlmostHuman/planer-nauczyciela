//! Year-plan test helpers: a ready programme (outline approved, lessons generated) with a reserve.

use super::Env;
use serde_json::{Value, json};

impl Env {
    /// Programme of `class_id` generated with the mock, reserve `reserve`; returns its id.
    pub async fn ready_programme(&self, teacher: &str, class_id: &str, reserve: u32) -> String {
        let url = format!("/api/classes/{class_id}/programme");
        let p = self
            .post_json(
                teacher,
                &url,
                Some(json!({ "prompt": "Plan roku", "reserve": reserve })),
            )
            .await;
        let id = p["id"]
            .as_str()
            .unwrap_or_else(|| panic!("{p}"))
            .to_string();
        self.drain().await;
        self.post_json(teacher, &format!("/api/programmes/{id}/approve"), None)
            .await;
        self.drain().await;
        id
    }

    /// Plan state `{plan, lessons}`.
    pub async fn plan(&self, teacher: &str, id: &str) -> Value {
        self.get_json(teacher, &format!("/api/programmes/{id}/plan"))
            .await
    }
}

/// Lessons of a plan state.
pub fn lessons(s: &Value) -> Vec<Value> {
    s["lessons"].as_array().unwrap().clone()
}

/// Id of a lesson.
pub fn id(l: &Value) -> String {
    l["id"].as_str().unwrap().to_string()
}
