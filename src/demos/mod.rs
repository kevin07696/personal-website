use std::collections::HashMap;
use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::http::StatusCode;
use axum::middleware;
use axum::response::{IntoResponse, Response};

use crate::handler::AppState;

pub mod rag_chat;
pub mod task_manager;

/// How a demo occupies its project page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoLayout {
    /// Renders inline inside the 920px reading column (e.g. rag-chat).
    Inline,
    /// Breaks out full-bleed and fills the fold; article flows below.
    FullViewport,
}

/// A demo component that renders inside the project page and registers
/// its own API routes.
///
/// Maintenance convention: `is_in_maintenance` reads `DEMO_{SLUG}_MAINTENANCE`
/// where SLUG is the demo's slug upper-snake-cased (e.g. "rag-chat" -> "RAG_CHAT").
/// Set the env var to "1" to flip the demo into maintenance mode. Any other
/// value (or unset) leaves it live.
pub trait Demo: Send + Sync {
    fn slug(&self) -> &'static str;
    fn render(&self) -> &'static str;
    fn routes(&self) -> Router<Arc<AppState>>;

    /// Returns true when this demo should be hidden behind a maintenance
    /// message and its API routes should 503.
    fn is_in_maintenance(&self) -> bool;

    /// HTML fragment shown in place of `render()` while in maintenance.
    fn maintenance_html(&self) -> &'static str;

    /// How this demo lays out on its project page. Defaults to inline.
    fn layout(&self) -> DemoLayout {
        DemoLayout::Inline
    }
}

pub struct DemoRegistry {
    // `pub(crate)` so unit tests in this crate can construct a registry
    // directly with a fixture demo. External callers still go through `new()`.
    pub(crate) demos: HashMap<&'static str, Arc<dyn Demo>>,
}

impl DemoRegistry {
    pub fn new() -> Self {
        let mut demos: HashMap<&'static str, Arc<dyn Demo>> = HashMap::new();
        let rag = Arc::new(rag_chat::RagChat);
        demos.insert(rag.slug(), rag);
        let task_manager = Arc::new(task_manager::TaskManager);
        demos.insert(task_manager.slug(), task_manager);
        Self { demos }
    }

    pub fn render(&self, slug: &str) -> Option<&'static str> {
        self.demos.get(slug).map(|d| {
            if d.is_in_maintenance() {
                d.maintenance_html()
            } else {
                d.render()
            }
        })
    }

    /// Layout for a demo by slug, if registered.
    pub fn layout_of(&self, slug: &str) -> Option<DemoLayout> {
        self.demos.get(slug).map(|d| d.layout())
    }

    pub fn merge_routes(&self, mut router: Router<Arc<AppState>>) -> Router<Arc<AppState>> {
        for demo in self.demos.values() {
            let d = demo.clone();
            let demo_routes = demo.routes().layer(middleware::from_fn(
                move |req: axum::extract::Request, next: middleware::Next| {
                    let d = d.clone();
                    async move {
                        if d.is_in_maintenance() {
                            return maintenance_response().into_response();
                        }
                        next.run(req).await
                    }
                },
            ));
            router = router.merge(demo_routes);
        }
        router
    }
}

/// Standard 503 response used when a demo is in maintenance mode.
/// Body shape matches `upstream_error` in `rag_chat/handler.rs` so the
/// existing demo frontends already render the `detail` field correctly.
fn maintenance_response() -> Response {
    let body = serde_json::json!({
        "type": "maintenance",
        "status": 503,
        "title": "Demo unavailable",
        "detail": "This demo is temporarily down for maintenance. Please try again later.",
    });
    (StatusCode::SERVICE_UNAVAILABLE, Json(body)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;

    #[tokio::test]
    async fn maintenance_response_returns_503_with_json_body() {
        let resp = maintenance_response().into_response();
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);

        let body_bytes = to_bytes(resp.into_body(), 1024).await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

        assert_eq!(body["type"], "maintenance");
        assert_eq!(body["status"], 503);
        assert_eq!(body["title"], "Demo unavailable");
        assert!(body["detail"].as_str().unwrap().contains("maintenance"));
    }

    #[test]
    fn demo_layout_defaults_to_inline() {
        struct Plain;
        impl Demo for Plain {
            fn slug(&self) -> &'static str {
                "plain"
            }
            fn render(&self) -> &'static str {
                ""
            }
            fn maintenance_html(&self) -> &'static str {
                ""
            }
            fn is_in_maintenance(&self) -> bool {
                false
            }
            fn routes(&self) -> Router<Arc<AppState>> {
                Router::new()
            }
        }
        assert_eq!(Plain.layout(), DemoLayout::Inline);
    }

    #[test]
    fn registry_render_swaps_to_maintenance_when_demo_is_in_maintenance() {
        use std::sync::atomic::{AtomicBool, Ordering};

        struct ToggleDemo {
            flag: AtomicBool,
        }

        impl Demo for ToggleDemo {
            fn slug(&self) -> &'static str {
                "toggle"
            }
            fn render(&self) -> &'static str {
                "<p>live</p>"
            }
            fn maintenance_html(&self) -> &'static str {
                "<p>down</p>"
            }
            fn is_in_maintenance(&self) -> bool {
                self.flag.load(Ordering::SeqCst)
            }
            fn routes(&self) -> Router<Arc<AppState>> {
                Router::new()
            }
        }

        let demo = Arc::new(ToggleDemo {
            flag: AtomicBool::new(false),
        });
        let mut demos: std::collections::HashMap<&'static str, Arc<dyn Demo>> =
            std::collections::HashMap::new();
        demos.insert("toggle", demo.clone());
        let registry = DemoRegistry { demos };

        assert_eq!(registry.render("toggle"), Some("<p>live</p>"));
        demo.flag.store(true, Ordering::SeqCst);
        assert_eq!(registry.render("toggle"), Some("<p>down</p>"));
    }
}
