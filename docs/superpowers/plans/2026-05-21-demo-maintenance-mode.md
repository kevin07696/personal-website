# Demo Maintenance Mode Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a generic, env-var-driven maintenance mode to the `Demo` trait so any demo can be toggled into a "temporarily unavailable" state without redeploying code, with both a visual swap on the project page and a 503 response on the demo's API routes.

**Architecture:** Two new required methods on the `Demo` trait (`is_in_maintenance` and `maintenance_html`). `DemoRegistry::render` returns the maintenance HTML when active. `DemoRegistry::merge_routes` wraps each demo's router in Axum middleware that 503s every request while the demo is in maintenance. The RAG chat demo implements these by reading `DEMO_RAG_CHAT_MAINTENANCE` and including a new `maintenance.html` fragment.

**Tech Stack:** Rust 2024, Axum 0.8.8, `axum::middleware::from_fn`, `serde_json` for the error body, inline `#[cfg(test)] mod tests` for tests (matching the codebase's existing pattern — no separate `tests/` directory).

**Spec:** `docs/superpowers/specs/2026-05-21-demo-maintenance-mode-design.md`

---

## File Structure

| File | Action | Responsibility |
|------|--------|----------------|
| `src/demos/mod.rs` | Modify | Add two trait methods, change `render` and `merge_routes`, add `maintenance_response` helper, add tests |
| `src/demos/rag_chat/mod.rs` | Modify | Implement `is_in_maintenance` (env var) and `maintenance_html` (include_str!) on `RagChat` |
| `src/demos/rag_chat/maintenance.html` | Create | Scaffolded HTML fragment with TODO marker for the message body |

No changes to `src/handler.rs`, `src/router.rs`, `templates/project.html`, or `src/demos/rag_chat/component.html` — the existing project-page rendering and chat JS already handle both the swap output and the 503 error shape.

---

## Task 1: Add trait methods and maintenance response helper (failing test first)

**Files:**
- Modify: `src/demos/mod.rs`
- Test: `src/demos/mod.rs` (inline `#[cfg(test)] mod tests`)

This task adds the two new trait methods to `Demo` and the shared `maintenance_response` helper, but does NOT yet update `RagChat` to implement them. The codebase will fail to compile after this step — that is the "failing test." We fix it in Task 2.

- [ ] **Step 1: Write the failing test inside `src/demos/mod.rs`**

Append at the bottom of the file:

```rust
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
}
```

- [ ] **Step 2: Run the test, confirm it fails to compile**

Run: `cargo test --lib demos::tests 2>&1 | head -30`
Expected: compilation error — `maintenance_response` not found.

- [ ] **Step 3: Replace the whole `src/demos/mod.rs` file with the new version**

Replace the entire current contents with:

```rust
use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::handler::AppState;

pub mod rag_chat;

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
}

pub struct DemoRegistry {
    demos: HashMap<&'static str, Arc<dyn Demo>>,
}

impl DemoRegistry {
    pub fn new() -> Self {
        let mut demos: HashMap<&'static str, Arc<dyn Demo>> = HashMap::new();
        let rag = Arc::new(rag_chat::RagChat);
        demos.insert(rag.slug(), rag);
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
}
```

- [ ] **Step 4: Confirm build still fails because `RagChat` doesn't implement the new trait methods yet**

Run: `cargo build 2>&1 | head -20`
Expected: error — `RagChat` is missing implementations of `is_in_maintenance` and `maintenance_html`.

This is the bridge to Task 2 — do NOT try to fix the build here. Move on.

- [ ] **Step 5: Do NOT commit yet — build is broken**

The trait change and `RagChat` update belong in one commit (otherwise the intermediate commit doesn't build, which violates the user's "always develop with leaving a clean code base in mind" rule). Commit happens at the end of Task 2.

---

## Task 2: Implement maintenance on RagChat + create maintenance.html

**Files:**
- Modify: `src/demos/rag_chat/mod.rs`
- Create: `src/demos/rag_chat/maintenance.html`
- Test: `src/demos/rag_chat/mod.rs` (inline `#[cfg(test)] mod tests`)

- [ ] **Step 1: Create `src/demos/rag_chat/maintenance.html`**

Write this exact content:

```html
<div class="rag-chat rag-chat--maintenance">
    <div class="rag-chat__maintenance">
        <!-- TODO: write the visitor-facing maintenance message here.
             Keep voice/tone consistent with the rest of the portfolio.
             A line or two is plenty; this is a fallback, not a feature. -->
        <p>This demo is temporarily down for maintenance. Check back soon.</p>
    </div>
</div>

<style>
    .rag-chat__maintenance {
        padding: 2rem 1.5rem;
        text-align: center;
        color: var(--text-light);
        font-size: 0.95rem;
        line-height: 1.6;
    }
    .rag-chat__maintenance p {
        margin: 0;
    }
</style>
```

The `<p>` line is a usable default so the build is functional immediately. The HTML comment marks where the human author edits the message later.

- [ ] **Step 2: Write the failing test inside `src/demos/rag_chat/mod.rs`**

Append at the bottom of the file (the current file ends at the close of `impl Demo for RagChat`):

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::demos::Demo;

    #[test]
    fn maintenance_off_by_default() {
        // Make sure env var is unset for this test
        // SAFETY: we are intentionally mutating process env in a test;
        // tests in this module that touch env must not run in parallel
        // with each other (cargo test runs tests in parallel within a
        // process by default; the same env key isolates them).
        unsafe { std::env::remove_var("DEMO_RAG_CHAT_MAINTENANCE"); }
        let chat = RagChat;
        assert!(!chat.is_in_maintenance());
    }

    #[test]
    fn maintenance_on_when_env_var_is_one() {
        unsafe { std::env::set_var("DEMO_RAG_CHAT_MAINTENANCE", "1"); }
        let chat = RagChat;
        let result = chat.is_in_maintenance();
        unsafe { std::env::remove_var("DEMO_RAG_CHAT_MAINTENANCE"); }
        assert!(result);
    }

    #[test]
    fn maintenance_off_when_env_var_is_anything_else() {
        unsafe { std::env::set_var("DEMO_RAG_CHAT_MAINTENANCE", "0"); }
        let chat = RagChat;
        let result_zero = chat.is_in_maintenance();
        unsafe { std::env::set_var("DEMO_RAG_CHAT_MAINTENANCE", "true"); }
        let result_true = chat.is_in_maintenance();
        unsafe { std::env::remove_var("DEMO_RAG_CHAT_MAINTENANCE"); }
        assert!(!result_zero);
        assert!(!result_true);
    }

    #[test]
    fn maintenance_html_is_loaded() {
        let chat = RagChat;
        let html = chat.maintenance_html();
        assert!(html.contains("rag-chat--maintenance"));
        assert!(html.contains("maintenance"));
    }
}
```

Note on `unsafe`: Rust 2024 marked `std::env::set_var` and `remove_var` as `unsafe` because they are not thread-safe. Since `cargo test` runs tests within a single binary in parallel by default, and these tests mutate the same env key, there is a race risk. Each test sets and removes its own key, accepting a small risk; the alternative is `serial_test` crate which is not currently a dependency. Acceptable for three tests touching a single key in a small project.

- [ ] **Step 3: Run the tests, confirm they fail to compile**

Run: `cargo test --lib demos::rag_chat 2>&1 | head -20`
Expected: compilation error — `is_in_maintenance` and `maintenance_html` are not implemented on `RagChat`.

- [ ] **Step 4: Update `src/demos/rag_chat/mod.rs` to implement the new methods**

Replace the entire file contents with:

```rust
use std::sync::Arc;

use axum::Router;
use axum::routing::{delete, get, post};

use super::Demo;
use crate::handler::AppState;

mod handler;

pub struct RagChat;

impl Demo for RagChat {
    fn slug(&self) -> &'static str {
        "rag-chat"
    }

    fn render(&self) -> &'static str {
        include_str!("component.html")
    }

    fn maintenance_html(&self) -> &'static str {
        include_str!("maintenance.html")
    }

    fn is_in_maintenance(&self) -> bool {
        std::env::var("DEMO_RAG_CHAT_MAINTENANCE")
            .map(|v| v == "1")
            .unwrap_or(false)
    }

    fn routes(&self) -> Router<Arc<AppState>> {
        Router::new()
            .route("/api/chat", post(handler::handle_prompt))
            .route("/api/chat/sessions/{id}", get(handler::handle_session_get))
            .route(
                "/api/chat/sessions/{id}",
                delete(handler::handle_session_delete),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demos::Demo;

    #[test]
    fn maintenance_off_by_default() {
        unsafe { std::env::remove_var("DEMO_RAG_CHAT_MAINTENANCE"); }
        let chat = RagChat;
        assert!(!chat.is_in_maintenance());
    }

    #[test]
    fn maintenance_on_when_env_var_is_one() {
        unsafe { std::env::set_var("DEMO_RAG_CHAT_MAINTENANCE", "1"); }
        let chat = RagChat;
        let result = chat.is_in_maintenance();
        unsafe { std::env::remove_var("DEMO_RAG_CHAT_MAINTENANCE"); }
        assert!(result);
    }

    #[test]
    fn maintenance_off_when_env_var_is_anything_else() {
        unsafe { std::env::set_var("DEMO_RAG_CHAT_MAINTENANCE", "0"); }
        let chat = RagChat;
        let result_zero = chat.is_in_maintenance();
        unsafe { std::env::set_var("DEMO_RAG_CHAT_MAINTENANCE", "true"); }
        let result_true = chat.is_in_maintenance();
        unsafe { std::env::remove_var("DEMO_RAG_CHAT_MAINTENANCE"); }
        assert!(!result_zero);
        assert!(!result_true);
    }

    #[test]
    fn maintenance_html_is_loaded() {
        let chat = RagChat;
        let html = chat.maintenance_html();
        assert!(html.contains("rag-chat--maintenance"));
        assert!(html.contains("maintenance"));
    }
}
```

- [ ] **Step 5: Build the whole project**

Run: `cargo build 2>&1 | tail -10`
Expected: clean build, no errors.

- [ ] **Step 6: Run all tests**

Run: `cargo test --lib 2>&1 | tail -20`
Expected: all tests pass, including the four new RAG chat tests and the one in `demos::tests`.

- [ ] **Step 7: Run the quality gates from the user's global instructions**

Run all four:

```bash
cargo vet 2>&1 | tail -5 || true   # vet may not be installed; ignore if missing
go vet ./...                                # SKIP — this is a Rust project
```

Actually the user's QA list (`go vet`, `golangci-lint`, `staticcheck`, `go build`) is Go-specific and does not apply here. The Rust equivalent gates are:

```bash
cargo build 2>&1 | tail -5
cargo test --lib 2>&1 | tail -5
cargo clippy --all-targets -- -D warnings 2>&1 | tail -20
cargo fmt --check 2>&1 | tail -5
```

Run each. Expected: all clean. If `cargo fmt --check` reports diffs, run `cargo fmt` and re-check.

- [ ] **Step 8: Commit**

```bash
git add src/demos/mod.rs src/demos/rag_chat/mod.rs src/demos/rag_chat/maintenance.html
git commit -m "Add generic demo maintenance mode via Demo trait"
```

The commit bundles the trait change and the RagChat impl because the intermediate state in Task 1 doesn't compile. This honors the user's "always develop with leaving a clean code base in mind" rule and is the smallest atomic unit that ships working code.

---

## Task 3: Manual smoke test

**Files:** None modified. This task is verification, not code.

- [ ] **Step 1: Start the server with maintenance OFF**

Run: `cargo run 2>&1 &` (or however the project is normally started — check `deploy.sh` or README if unclear; the binary built by `cargo build` is `target/debug/portfolio`)

Confirm `/projects/rag-chat` renders the chat UI normally. Confirm `POST /api/chat` returns 200 (or the upstream's actual response).

- [ ] **Step 2: Restart with `DEMO_RAG_CHAT_MAINTENANCE=1`**

```bash
DEMO_RAG_CHAT_MAINTENANCE=1 cargo run 2>&1 &
```

Hit `/projects/rag-chat` in a browser. Confirm:
- Project page header, description, image, tags, related posts all render.
- The demo slot shows "This demo is temporarily down for maintenance. Check back soon." styled within the chat frame.
- The chat input form is GONE (not just disabled).

- [ ] **Step 3: Hit the API directly**

```bash
curl -s -o /dev/stdout -w "\nstatus: %{http_code}\n" \
  -X POST http://localhost:8080/api/chat \
  -H "Content-Type: application/json" \
  -d '{"query":"hi"}'
```

Expected output:
```
{"type":"maintenance","status":503,"title":"Demo unavailable","detail":"This demo is temporarily down for maintenance. Please try again later."}
status: 503
```

(Adjust port to match your local config.)

- [ ] **Step 4: Hit the session GET and DELETE routes**

```bash
curl -s -o /dev/stdout -w "\nstatus: %{http_code}\n" \
  http://localhost:8080/api/chat/sessions/test-id
curl -s -o /dev/stdout -w "\nstatus: %{http_code}\n" \
  -X DELETE http://localhost:8080/api/chat/sessions/test-id
```

Both expected: 503 with the maintenance JSON body. This confirms the middleware covers ALL routes, not just `/api/chat`.

- [ ] **Step 5: Verify the JS error handling renders the message**

Open the project page in a browser with `DEMO_RAG_CHAT_MAINTENANCE=1` still set. Even though the chat UI is gone, simulate a stale-page interaction by opening the browser console and running:

```js
fetch('/api/chat', { method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({query: 'hi'}) }).then(r => r.json()).then(console.log)
```

Expected console output: the JSON body with `detail: "This demo is temporarily down for maintenance..."`. This confirms a user with a stale page open gets a sensible error, not a crash.

- [ ] **Step 6: Stop the server, restart without the env var, confirm normal behavior returns**

```bash
# kill the cargo run process
unset DEMO_RAG_CHAT_MAINTENANCE
cargo run 2>&1 &
```

Hit `/projects/rag-chat`. Chat UI is back. `POST /api/chat` returns normally.

- [ ] **Step 7: No commit — this task is verification only**

If anything in the smoke test fails, file a follow-up task and STOP. Do not declare the feature complete.

---

## Task 4: Edit the visitor-facing maintenance message

**Files:**
- Modify: `src/demos/rag_chat/maintenance.html`

This task is for the human author (Kevin), not the implementing engineer. Mark complete only after the message text reflects the portfolio's voice.

- [ ] **Step 1: Open `src/demos/rag_chat/maintenance.html` and replace the `<p>` line and TODO comment with the final message**

Per the user's prose-style memory: strong active sentences, no em dash crutch, use commas/periods/subordination. Two example shapes:

> "The RAG chat is offline while I sort out the backend. Drop me a line if you'd like a live walkthrough."

> "Demo's down for maintenance. Should be back within the day. Read the project notes below for the architecture in the meantime."

The author picks one or writes their own.

- [ ] **Step 2: Build and smoke-test the new message**

Run: `DEMO_RAG_CHAT_MAINTENANCE=1 cargo run 2>&1 &`
Open `/projects/rag-chat`, confirm the new message renders correctly inside the chat frame.

- [ ] **Step 3: Commit**

```bash
git add src/demos/rag_chat/maintenance.html
git commit -m "Write visitor-facing maintenance message for RAG chat demo"
```

---

## Done. Final verification

After Task 4 (or Task 3 if Task 4 is deferred):

```bash
cargo build 2>&1 | tail -3
cargo test --lib 2>&1 | tail -5
cargo clippy --all-targets -- -D warnings 2>&1 | tail -10
cargo fmt --check 2>&1 | tail -3
git log --oneline -5
```

Expected: clean builds, green tests, no clippy warnings, formatted, two or three new commits on `main`.

The toggle now works end-to-end. Operator flips `DEMO_RAG_CHAT_MAINTENANCE=1` on Cloud Run via a config-only revision and the demo goes into maintenance mode within ~30 seconds. Unset to restore.
