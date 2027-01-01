use std::sync::OnceLock;
use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use reqwest::RequestBuilder;
use serde_json::Value;
use tokio::sync::RwLock;

const DEFAULT_RAG_URL: &str = "http://localhost:8080";
const METADATA_TOKEN_URL: &str =
    "http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/identity";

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

struct CachedToken {
    token: String,
    refresh_after: Instant,
}

fn token_cache() -> &'static RwLock<Option<CachedToken>> {
    static CACHE: OnceLock<RwLock<Option<CachedToken>>> = OnceLock::new();
    CACHE.get_or_init(|| RwLock::new(None))
}

async fn identity_token(audience: &str) -> Result<Option<String>, String> {
    if !audience.starts_with("https://") {
        return Ok(None);
    }
    {
        let cache = token_cache().read().await;
        if let Some(c) = cache.as_ref()
            && Instant::now() < c.refresh_after
        {
            return Ok(Some(c.token.clone()));
        }
    }
    let url = format!("{METADATA_TOKEN_URL}?audience={audience}");
    let resp = client()
        .get(&url)
        .header("Metadata-Flavor", "Google")
        .send()
        .await
        .map_err(|e| format!("metadata server unreachable: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("metadata server returned {}", resp.status()));
    }
    let token = resp
        .text()
        .await
        .map_err(|e| format!("metadata token decode failed: {e}"))?;
    let mut cache = token_cache().write().await;
    *cache = Some(CachedToken {
        token: token.clone(),
        refresh_after: Instant::now() + Duration::from_secs(45 * 60),
    });
    Ok(Some(token))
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

async fn authed_request(
    method: reqwest::Method,
    url: &str,
    session_id: &str,
) -> Result<RequestBuilder, Response> {
    let base = rag_base_url();
    let mut req = client()
        .request(method, url)
        .header("X-Session-Id", session_id);
    match identity_token(&base).await {
        Ok(Some(t)) => req = req.bearer_auth(t),
        Ok(None) => {}
        Err(e) => return Err(upstream_error(&format!("auth token fetch failed: {e}"))),
    }
    Ok(req)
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

pub async fn handle_prompt(Json(mut body): Json<Value>) -> Response {
    // Indexing a non-object Value by key panics, so reject it up front.
    if !body.is_object() {
        return bad_request("Request body must be a JSON object.");
    }
    let session_id = body
        .get("session_id")
        .and_then(|v| v.as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    body["session_id"] = Value::String(session_id.clone());

    let url = format!("{}/v1/prompt", rag_base_url());
    match authed_request(reqwest::Method::POST, &url, &session_id).await {
        Ok(req) => forward(req.json(&body)).await,
        Err(e) => e,
    }
}

/// Session ids are spliced into an authenticated upstream URL, so only accept
/// characters that cannot change its path or query (no `/`, `.`, `?`, `#`, `%`).
fn is_valid_session_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn bad_request(detail: &str) -> Response {
    let body = serde_json::json!({
        "type": "bad_request",
        "status": 400,
        "title": "Bad request",
        "detail": detail,
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

pub async fn handle_session_get(Path(id): Path<String>) -> Response {
    if !is_valid_session_id(&id) {
        return bad_request("Invalid session id.");
    }
    let url = format!("{}/v1/sessions/{}", rag_base_url(), id);
    match authed_request(reqwest::Method::GET, &url, &id).await {
        Ok(req) => forward(req).await,
        Err(e) => e,
    }
}

pub async fn handle_session_delete(Path(id): Path<String>) -> Response {
    if !is_valid_session_id(&id) {
        return bad_request("Invalid session id.");
    }
    let url = format!("{}/v1/sessions/{}", rag_base_url(), id);
    match authed_request(reqwest::Method::DELETE, &url, &id).await {
        Ok(req) => forward(req).await,
        Err(e) => e,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_uuid_session_ids() {
        assert!(is_valid_session_id(&uuid::Uuid::new_v4().to_string()));
    }

    #[test]
    fn rejects_session_ids_that_could_alter_the_upstream_url() {
        for id in [
            "",
            "../../admin",
            "..",
            "a/b",
            "a?all=true",
            "a#b",
            "%2e%2e",
        ] {
            assert!(!is_valid_session_id(id), "should reject {id:?}");
        }
    }

    #[tokio::test]
    async fn prompt_rejects_non_object_bodies() {
        for body in [serde_json::json!([]), serde_json::json!("hi")] {
            let resp = handle_prompt(Json(body)).await;
            assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        }
    }

    #[tokio::test]
    async fn session_handlers_reject_traversal() {
        let get = handle_session_get(Path("../../admin".to_string())).await;
        assert_eq!(get.status(), StatusCode::BAD_REQUEST);
        let delete = handle_session_delete(Path("../../admin".to_string())).await;
        assert_eq!(delete.status(), StatusCode::BAD_REQUEST);
    }
}
