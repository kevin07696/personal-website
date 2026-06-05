use std::sync::OnceLock;
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::Path;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use tokio::sync::RwLock;

const DEFAULT_BASE_URL: &str = "http://localhost:8081";
const CONTEXT_PATH: &str = "/demos/task-manager";
const METADATA_TOKEN_URL: &str =
    "http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/identity";

fn task_manager_base_url_or(default: &str) -> String {
    std::env::var("TASK_MANAGER_API_URL").unwrap_or_else(|_| default.to_string())
}

fn base_url() -> String {
    task_manager_base_url_or(DEFAULT_BASE_URL)
}

fn client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(5))
            // We forward redirects to the browser rather than following them
            // server-side, so the browser resolves relative redirect targets.
            .redirect(reqwest::redirect::Policy::none())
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
    let body = format!(
        "<!DOCTYPE html><html><body><h1>Backend unavailable</h1><p>{detail}</p></body></html>"
    );
    (
        StatusCode::BAD_GATEWAY,
        [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
        body,
    )
        .into_response()
}

async fn proxy(rest: &str) -> Response {
    let base = base_url();
    let target = format!("{base}{CONTEXT_PATH}/{rest}");

    let mut req = client().get(&target);
    match identity_token(&base).await {
        Ok(Some(t)) => req = req.bearer_auth(t),
        Ok(None) => {}
        Err(e) => return upstream_error(&format!("auth token fetch failed: {e}")),
    }

    let resp = match req.send().await {
        Ok(r) => r,
        Err(err) => {
            return upstream_error(&format!("request to task-manager service failed: {err}"));
        }
    };

    let status = resp.status();
    let headers: HeaderMap = resp.headers().clone();

    let bytes = match resp.bytes().await {
        Ok(b) => b,
        Err(err) => return upstream_error(&format!("invalid response body: {err}")),
    };

    let mut builder = Response::builder().status(status);
    // Forward ONLY Content-Type. We DELIBERATELY DO NOT forward
    // X-Frame-Options or Content-Security-Policy: those framing headers would
    // block the iframe embed of the task-manager demo.
    if let Some(ct) = headers.get(reqwest::header::CONTENT_TYPE)
        && let Ok(value) = axum::http::HeaderValue::from_bytes(ct.as_bytes())
    {
        builder = builder.header(axum::http::header::CONTENT_TYPE, value);
    }

    match builder.body(Body::from(bytes)) {
        Ok(resp) => resp,
        Err(err) => upstream_error(&format!("failed to build response: {err}")),
    }
}

pub async fn handle_view() -> Response {
    proxy("ui").await
}

pub async fn handle_rest(Path(rest): Path<String>) -> Response {
    proxy(&rest).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn identity_token_skipped_for_non_https_base() {
        // Local dev base (http) must not attempt a metadata-server fetch.
        let result = identity_token("http://localhost:8081").await;
        assert!(matches!(result, Ok(None)));
    }

    #[test]
    fn base_url_defaults_to_local() {
        let url = task_manager_base_url_or("http://localhost:8081");
        assert!(url.starts_with("http://localhost"));
    }
}
