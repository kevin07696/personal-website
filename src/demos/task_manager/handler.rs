use std::sync::OnceLock;
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::Path;
use axum::http::{HeaderMap, Method, StatusCode};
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
    // Log the detail server-side. NEVER echo it into the browser response:
    // upstream/library error text is attacker-influenceable and would be an
    // XSS sink if interpolated into HTML.
    eprintln!("[task-manager proxy] {detail}");
    (
        StatusCode::BAD_GATEWAY,
        [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
        "<!DOCTYPE html><html><body><h1>Backend unavailable</h1><p>The demo backend is temporarily unavailable. Please try again.</p></body></html>",
    )
        .into_response()
}

fn bad_request() -> Response {
    (
        StatusCode::BAD_REQUEST,
        [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
        "<!DOCTYPE html><html><body><h1>Bad request</h1><p>The requested path is not allowed.</p></body></html>",
    )
        .into_response()
}

/// Validates the untrusted wildcard URL segment before it is spliced into the
/// upstream target URL. Rejects anything that could escape `CONTEXT_PATH` and
/// reach other authenticated endpoints (SSRF / path traversal). The empty
/// string (the context-path root) is allowed.
fn is_safe_rest(rest: &str) -> bool {
    if rest.starts_with('/')
        || rest.contains("..")
        || rest.contains('\\')
        || rest.contains('?')
        || rest.contains('#')
        || rest.contains('\0')
        || rest.contains("//")
    {
        return false;
    }
    // Reject any control characters (bytes below 0x20).
    !rest.bytes().any(|b| b < 0x20)
}

/// Layer-2 (defense in depth) validation of the fully constructed upstream URL.
/// Confirms the target stays under `CONTEXT_PATH` AND shares the configured
/// base's origin (scheme + host + port). The origin check ensures that even if
/// `is_safe_rest` ever regresses, a crafted segment cannot swap the host and
/// turn the proxy into an SSRF vector. Returns `false` if either URL fails to
/// parse so the caller rejects the request.
fn target_is_valid(base: &str, target: &str) -> bool {
    let (Ok(base_url), Ok(target_url)) = (reqwest::Url::parse(base), reqwest::Url::parse(target))
    else {
        return false;
    };
    let path_ok = target_url.path() == CONTEXT_PATH
        || target_url.path().starts_with(&format!("{CONTEXT_PATH}/"));
    let host_ok = target_url.host_str() == base_url.host_str()
        && target_url.scheme() == base_url.scheme()
        && target_url.port_or_known_default() == base_url.port_or_known_default();
    path_ok && host_ok
}

async fn proxy(method: Method, rest: &str, body: Body, req_headers: &HeaderMap) -> Response {
    // Layer 1: reject dangerous input before building any URL or calling upstream.
    if !is_safe_rest(rest) {
        return bad_request();
    }

    let base = base_url();
    let target = format!("{base}{CONTEXT_PATH}/{rest}");

    // Layer 2 (defense in depth): a misconfigured base is an operator error,
    // not attacker input, so surface it as a logged 502 before validating.
    if reqwest::Url::parse(&base).is_err() {
        return upstream_error("invalid base url configured");
    }
    // Confirm the constructed target stays under CONTEXT_PATH AND shares the
    // base's origin (scheme + host + port). The origin check turns a path-prefix
    // regression into a non-event: a crafted segment still cannot redirect the
    // proxy to a different host (SSRF) or port.
    if !target_is_valid(&base, &target) {
        return bad_request();
    }

    let body_bytes = match axum::body::to_bytes(body, 10 * 1024 * 1024).await {
        Ok(b) => b,
        Err(err) => return upstream_error(&format!("failed to read request body: {err}")),
    };

    let reqwest_method = reqwest::Method::from_bytes(method.as_str().as_bytes())
        .unwrap_or(reqwest::Method::GET);
    let mut req = client().request(reqwest_method, &target).body(body_bytes);

    // Forward Content-Type from the browser so upstream receives the right
    // MIME type for POST/PUT/PATCH bodies (e.g. application/x-www-form-urlencoded).
    if let Some(ct) = req_headers.get(axum::http::header::CONTENT_TYPE)
        && let Ok(value) = reqwest::header::HeaderValue::from_bytes(ct.as_bytes())
    {
        req = req.header(reqwest::header::CONTENT_TYPE, value);
    }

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
    // Forward ONLY Content-Type and Location. Location lets the browser follow
    // upstream 3xx redirects (we use redirect::Policy::none, so redirects arrive
    // here intact). We DELIBERATELY DO NOT forward X-Frame-Options or
    // Content-Security-Policy: those framing headers would block the iframe
    // embed of the task-manager demo.
    if let Some(ct) = headers.get(reqwest::header::CONTENT_TYPE)
        && let Ok(value) = axum::http::HeaderValue::from_bytes(ct.as_bytes())
    {
        builder = builder.header(axum::http::header::CONTENT_TYPE, value);
    }
    if let Some(location) = headers.get(reqwest::header::LOCATION)
        && let Ok(value) = axum::http::HeaderValue::from_bytes(location.as_bytes())
    {
        builder = builder.header(axum::http::header::LOCATION, value);
    }

    match builder.body(Body::from(bytes)) {
        Ok(resp) => resp,
        Err(err) => upstream_error(&format!("failed to build response: {err}")),
    }
}

pub async fn handle_view(
    method: Method,
    headers: HeaderMap,
    body: Body,
) -> Response {
    proxy(method, "ui", body, &headers).await
}

pub async fn handle_rest(
    method: Method,
    headers: HeaderMap,
    Path(rest): Path<String>,
    body: Body,
) -> Response {
    proxy(method, &rest, body, &headers).await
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

    #[test]
    fn rejects_path_traversal() {
        assert!(!is_safe_rest("../secrets"));
        assert!(!is_safe_rest("ui/../../admin"));
        assert!(!is_safe_rest("/etc/passwd"));
        assert!(!is_safe_rest("a//b"));
        assert!(!is_safe_rest("a?x=1"));
        assert!(!is_safe_rest("a#frag"));
        assert!(!is_safe_rest("a\\b"));
    }

    #[test]
    fn allows_normal_paths() {
        assert!(is_safe_rest("ui"));
        assert!(is_safe_rest("assets/app.css"));
        assert!(is_safe_rest("tasks/123"));
        assert!(is_safe_rest(""));
    }

    #[test]
    fn target_is_valid_accepts_same_origin_paths_under_context() {
        let base = "http://localhost:8081";
        // Happy paths used by handle_view / handle_rest.
        assert!(target_is_valid(
            base,
            "http://localhost:8081/demos/task-manager/ui"
        ));
        assert!(target_is_valid(
            base,
            "http://localhost:8081/demos/task-manager/assets/app.css"
        ));
        // Context-path root (empty rest) is allowed.
        assert!(target_is_valid(
            base,
            "http://localhost:8081/demos/task-manager"
        ));
    }

    #[test]
    fn target_is_valid_rejects_host_swap() {
        let base = "http://localhost:8081";
        // Same path prefix but a different host must be rejected (SSRF guard).
        assert!(!target_is_valid(
            base,
            "http://evil.example.com/demos/task-manager/ui"
        ));
    }

    #[test]
    fn target_is_valid_rejects_scheme_or_port_swap() {
        let base = "http://localhost:8081";
        // Different scheme.
        assert!(!target_is_valid(
            base,
            "https://localhost:8081/demos/task-manager/ui"
        ));
        // Different port.
        assert!(!target_is_valid(
            base,
            "http://localhost:9000/demos/task-manager/ui"
        ));
    }

    #[test]
    fn target_is_valid_rejects_path_outside_context() {
        let base = "http://localhost:8081";
        assert!(!target_is_valid(base, "http://localhost:8081/admin"));
        // A sibling path that merely shares a prefix string but is not a child.
        assert!(!target_is_valid(
            base,
            "http://localhost:8081/demos/task-manager-secret"
        ));
    }

    #[tokio::test]
    async fn proxy_rejects_traversal_without_network_call() {
        // is_safe_rest is the first thing proxy() does, so a "../" segment is
        // rejected with 400 before any token fetch or upstream send.
        let resp = proxy(Method::GET, "../admin", Body::empty(), &HeaderMap::new()).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn encoded_traversal_is_rejected_end_to_end() {
        use axum::Router;
        use axum::body::Body;
        use axum::http::Request;
        use axum::routing::any;
        use http_body_util::BodyExt;
        use tower::ServiceExt;

        // Mount the real handler the way mod.rs wires it. The handlers take no
        // AppState, so a stateless router exercises the full axum request path,
        // including axum-0.8 percent-decoding of Path<String>.
        let app: Router = Router::new()
            .route("/demos/task-manager/view", any(handle_view))
            .route("/demos/task-manager/{*rest}", any(handle_rest));

        // %2e%2e%2f decodes to "../" before the handler sees it. The decoded
        // rest contains "..", so is_safe_rest rejects it with 400 and no
        // upstream network call is made.
        let req = Request::builder()
            .uri("/demos/task-manager/%2e%2e%2fadmin")
            .body(Body::empty())
            .unwrap();

        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

        let body = resp.into_body().collect().await.unwrap().to_bytes();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("Bad request"));
    }
}
