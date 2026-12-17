//! Lesson-studio test helpers: a teacher with a Polish class and raw (multipart) requests.

use super::Env;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use domain::Role;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

impl Env {
    /// Run the worker until both queues are empty.
    pub async fn drain(&self) {
        while api::generation::worker::process_one(&self.state)
            .await
            .unwrap()
        {}
    }

    /// Licensed school with a teacher and a 4th-grade Polish class; returns (cookie, class id).
    pub async fn polish_class(&self, prefix: &str) -> (String, String) {
        let (school, pw) = self
            .school(&format!("Liceum {prefix}"), &format!("admin@{prefix}.pl"))
            .await;
        let admin = self.login(&format!("admin@{prefix}.pl"), &pw).await;
        self.licence(school, &admin).await;
        let email = format!("ewa@{prefix}.pl");
        let teacher = self
            .login(&email, &self.user(school, &email, Role::Teacher).await)
            .await;
        let req = json!({ "school_year": "2026/2027", "voivodeship": "mazowieckie", "cohort": "sep", "graduating": true });
        let (_, def, _) = self
            .call("POST", "/api/calendar/defaults", Some(&teacher), Some(req))
            .await;
        let body = json!({
            "name": "4A", "subject": "polski", "school_type": "lo", "study_form": "dzienna",
            "grade": 4, "voivodeship": "mazowieckie", "school_year": "2026/2027",
            "cohort": "sep", "graduating": true,
            "calendar": { "start": def["start"], "end": def["end"], "breaks": def["breaks"],
                          "pattern": { "type": "weekly", "per_weekday": [1, 1, 0, 1, 1, 0, 0] } }
        });
        let (st, class, _) = self
            .call("POST", "/api/classes", Some(&teacher), Some(body))
            .await;
        assert_eq!(st, StatusCode::OK, "{class}");
        (teacher, class["id"].as_str().unwrap().to_string())
    }

    /// Upload one file as a studio source (`file` field plus optional `title`).
    pub async fn upload(
        &self,
        cookie: &str,
        name: &str,
        bytes: &[u8],
        title: Option<&str>,
    ) -> (StatusCode, Value) {
        self.upload_to(cookie, "/api/studio/sources", name, bytes, title)
            .await
    }

    /// Upload one file as multipart to `uri` (Phase 16: also the class files).
    pub async fn upload_to(
        &self,
        cookie: &str,
        uri: &str,
        name: &str,
        bytes: &[u8],
        title: Option<&str>,
    ) -> (StatusCode, Value) {
        let boundary = "XbOuNdArYx";
        let mut body = Vec::new();
        if let Some(t) = title {
            body.extend_from_slice(
                format!(
                    "--{boundary}\r\nContent-Disposition: form-data; name=\"title\"\r\n\r\n{t}\r\n"
                )
                .as_bytes(),
            );
        }
        body.extend_from_slice(
            format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes(),
        );
        body.extend_from_slice(bytes);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header(header::COOKIE, cookie)
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))
            .unwrap();
        let res = self.router.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    /// GET raw bytes; returns status, content type and body.
    pub async fn bytes(&self, cookie: &str, uri: &str) -> (StatusCode, String, Vec<u8>) {
        let req = Request::builder()
            .uri(uri)
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap();
        let res = self.router.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let ct = res
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        (
            status,
            ct,
            res.into_body().collect().await.unwrap().to_bytes().to_vec(),
        )
    }

    /// Design with an approved proposal and all materials generated; returns its URL.
    pub async fn ready_design(&self, teacher: &str, class_id: &str) -> String {
        // Phase 22: the default pack no longer has the quiz (the pilot teacher's "Pakiet lekcji"); the
        // tests of the quiz's key, documents and assessments add it to the default pack.
        let mut scope: Vec<&str> = domain::studio::MATERIAL_KINDS.to_vec();
        scope.push("quiz");
        let body = json!({ "class_id": class_id, "topic": "Inwokacja „Pana Tadeusza”", "duration": 45, "start_mode": "own_idea",
            "knowledge_level": "new", "sources_mode": "suggest", "settings": { "pack_scope": scope } });
        let (_, v, _) = self
            .call("POST", "/api/studio/designs", Some(teacher), Some(body))
            .await;
        let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
        self.drain().await;
        self.call("POST", &format!("{url}/approve"), Some(teacher), None)
            .await;
        self.drain().await;
        url
    }

    /// Phase 23: a design with every material approved and the final documents built (status
    /// "Gotowa"); returns its URL.
    pub async fn final_design(&self, teacher: &str, class_id: &str) -> String {
        let url = self.ready_design(teacher, class_id).await;
        let v = self.get_json(teacher, &url).await;
        for k in v["proposal"]["pack_scope"].as_array().unwrap() {
            let k = k.as_str().unwrap();
            if k != "answer_key" {
                let body = json!({ "approved": true });
                self.put_json(teacher, &format!("{url}/materials/{k}/approved"), body)
                    .await;
            }
        }
        let (st, v, _) = self
            .call("POST", &format!("{url}/final"), Some(teacher), None)
            .await;
        assert_eq!(st, StatusCode::OK, "{v}");
        url
    }

    /// GET returning only the JSON body.
    pub async fn get_json(&self, cookie: &str, url: &str) -> Value {
        self.call("GET", url, Some(cookie), None).await.1
    }

    /// POST returning only the JSON body.
    pub async fn post_json(&self, cookie: &str, url: &str, body: Option<Value>) -> Value {
        self.call("POST", url, Some(cookie), body).await.1
    }

    /// PUT returning only the JSON body.
    pub async fn put_json(&self, cookie: &str, url: &str, body: Value) -> Value {
        self.call("PUT", url, Some(cookie), Some(body)).await.1
    }

    /// Content of one material of a design.
    pub async fn material(&self, cookie: &str, url: &str, kind: &str) -> Value {
        let v = self.get_json(cookie, url).await;
        v["materials"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["kind"] == kind)
            .cloned()
            .unwrap()
    }
}
