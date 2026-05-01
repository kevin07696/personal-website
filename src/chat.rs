use std::sync::OnceLock;
use std::time::Duration;

use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use reqwest::RequestBuilder;
use serde_json::Value;

const DEFAULT_RAG_URL: &str = "http://localhost:8080";

fn rag_base_url() -> String {
    std::env::var("RAG_API_URL").unwrap_or_else(|_| DEFAULT_RAG_URL.to_string())
}

fn client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(60))
            .connect_timeout(Duration::from_secs(5))
            .build()
            .expect("failed to build reqwest client")
    })
}

fn upstream_error(detail: &str) -> Response {
    let body = serde_json::json!({
        "type": "upstream_unavailable",
        "status": 502,
        "title": "Backend unavailable",
        "detail": detail,
    });
    (StatusCode::BAD_GATEWAY, Json(body)).into_response()
}

async fn forward(req: RequestBuilder) -> Response {
    let resp = match req.send().await {
        Ok(r) => r,
        Err(err) => return upstream_error(&format!("request to RAG service failed: {err}")),
    };
    let status = resp.status();
    if status == StatusCode::NO_CONTENT {
        return status.into_response();
    }
    match resp.json::<Value>().await {
        Ok(body) => (status, Json(body)).into_response(),
        Err(err) => upstream_error(&format!("invalid response body: {err}")),
    }
}

pub async fn handle_prompt(Json(body): Json<Value>) -> Response {
    let url = format!("{}/v1/prompt", rag_base_url());
    forward(client().post(&url).json(&body)).await
}

pub async fn handle_session_get(Path(id): Path<String>) -> Response {
    let url = format!("{}/v1/sessions/{}", rag_base_url(), id);
    forward(client().get(&url)).await
}

pub async fn handle_session_delete(Path(id): Path<String>) -> Response {
    let url = format!("{}/v1/sessions/{}", rag_base_url(), id);
    forward(client().delete(&url)).await
}
