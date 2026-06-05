# Task Manager Demo Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Embed the authenticated Spring Boot `ai-task-manager` Cloud Run app as a live, full-viewport iframe demo on its portfolio project page, with the project's article flowing below the fold.

**Architecture:** The Rust portfolio registers a new `task-manager` demo (implementing the existing `Demo` trait). Its `render()` returns a static iframe shell whose `src` points at a same-origin **catch-all proxy route** on the portfolio (`/demos/task-manager/{*rest}`). The proxy mints a GCP identity token (reusing the proven `rag_chat` auth pattern) and forwards every request — page, assets, API — to the authenticated Cloud Run service. The Spring app is configured with `server.servlet.context-path=/demos/task-manager` so its absolute asset/link URLs already match the proxy prefix, requiring zero HTML rewriting. A new `Demo::layout()` trait method signals full-viewport vs. inline so the template can break the iframe out of the 920px column.

**Tech Stack:** Rust, Axum 0.8, reqwest 0.12, Askama templates, Alpine.js; upstream is Spring Boot on Cloud Run (authenticated). Rust edition 2024.

---

## File Structure

**Create:**
- `src/demos/task_manager/mod.rs` — `TaskManager` struct implementing `Demo` (slug, render, maintenance, layout, routes)
- `src/demos/task_manager/handler.rs` — authenticated HTML/asset proxy (mirrors `rag_chat/handler.rs` auth; passes bodies through instead of parsing JSON)
- `src/demos/task_manager/component.html` — static iframe shell + loader/error states + scoped CSS
- `src/demos/task_manager/maintenance.html` — down state
- `content/projects/0003_ai-task-manager.md` — project content with `demo: task-manager`

**Modify:**
- `src/demos/mod.rs` — add `pub mod task_manager;`; register `TaskManager` in `DemoRegistry::new()`; add `layout()` to the `Demo` trait with a default of `DemoLayout::Inline`; add the `DemoLayout` enum
- `src/handler.rs:188,206-222` — thread `demo_layout` into `ProjectTemplate` so the template can branch
- `templates/project.html` / `templates/detail.html` — support a full-viewport demo zone (full-bleed, fold-height) above the editorial column
- `CHANGELOG.md` — record the change (per project convention)

**Upstream (Java repo, separate — documented here, applied by maintainer):**
- `ai-task-manager` `application.properties` — add `server.servlet.context-path=/demos/task-manager`
- Cloud Run env / portfolio env — set `TASK_MANAGER_API_URL` to the Cloud Run base URL

---

## Pre-Implementation: Upstream configuration (manual, do first)

These are not Rust tasks but block end-to-end verification. Record them, then proceed with the Rust work (which is independently testable against a local stub).

- [ ] **Set the Spring context path.** In `ai-task-manager`'s `src/main/resources/application.properties`, add:
  ```properties
  server.servlet.context-path=/demos/task-manager
  ```
  This makes the app serve its UI at `/demos/task-manager/ui` and emit assets as `/demos/task-manager/assets/...`, so the portfolio proxy prefix matches the app's own absolute URLs with no rewriting. Redeploy to Cloud Run.

- [ ] **Confirm framing is acceptable.** The portfolio proxy strips `X-Frame-Options`/`frame-ancestors` from proxied responses (Task 3), so no Java change is needed for framing. Verify the app sets no other anti-embedding measures.

- [ ] **Record the Cloud Run base URL** for `TASK_MANAGER_API_URL` (e.g. `https://task-manager-xxxxx-uc.a.run.app`). The portfolio service account must have `roles/run.invoker` on the task-manager service.

---

## Task 1: Add `DemoLayout` and `Demo::layout()` trait method

Adds the typed signal distinguishing full-viewport demos from inline ones. Default keeps `rag_chat` unchanged.

**Files:**
- Modify: `src/demos/mod.rs`

- [ ] **Step 1: Write the failing test**

Add to the `tests` module in `src/demos/mod.rs` (the `ToggleDemo` fixture there already implements `Demo`; the default method means existing impls compile unchanged):

```rust
#[test]
fn demo_layout_defaults_to_inline() {
    struct Plain;
    impl Demo for Plain {
        fn slug(&self) -> &'static str { "plain" }
        fn render(&self) -> &'static str { "" }
        fn maintenance_html(&self) -> &'static str { "" }
        fn is_in_maintenance(&self) -> bool { false }
        fn routes(&self) -> Router<Arc<AppState>> { Router::new() }
    }
    assert_eq!(Plain.layout(), DemoLayout::Inline);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --lib demos::tests::demo_layout_defaults_to_inline`
Expected: FAIL — `DemoLayout` not found / no method `layout`.

- [ ] **Step 3: Add the enum and default trait method**

In `src/demos/mod.rs`, add above the `Demo` trait:

```rust
/// How a demo occupies its project page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoLayout {
    /// Renders inline inside the 920px reading column (e.g. rag-chat).
    Inline,
    /// Breaks out full-bleed and fills the fold; article flows below.
    FullViewport,
}
```

Add this method to the `Demo` trait (with a default so existing impls need no change):

```rust
    /// How this demo lays out on its project page. Defaults to inline.
    fn layout(&self) -> DemoLayout {
        DemoLayout::Inline
    }
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --lib demos::tests::demo_layout_defaults_to_inline`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/demos/mod.rs
git commit -m "Add DemoLayout signal to Demo trait"
```

---

## Task 2: Scaffold the `task_manager` demo module (mod.rs + maintenance)

Creates the demo type with slug, maintenance behavior, and `FullViewport` layout. The proxy handler and component come in later tasks; this task wires the module so it compiles and registers.

**Files:**
- Create: `src/demos/task_manager/mod.rs`
- Create: `src/demos/task_manager/maintenance.html`
- Create: `src/demos/task_manager/component.html` (minimal placeholder this task; full shell in Task 4)
- Create: `src/demos/task_manager/handler.rs` (empty stub this task; real proxy in Task 3)
- Modify: `src/demos/mod.rs`

- [ ] **Step 1: Create the maintenance partial**

`src/demos/task_manager/maintenance.html`:

```html
<div class="tm-demo tm-demo--maintenance">
    <p>The Task Manager demo is temporarily down for maintenance. Please check back soon.</p>
</div>
```

- [ ] **Step 2: Create a minimal component placeholder**

`src/demos/task_manager/component.html` (replaced in Task 4 — minimal so `include_str!` resolves):

```html
<div class="tm-demo"><!-- iframe shell added in Task 4 --></div>
```

- [ ] **Step 3: Create an empty handler stub**

`src/demos/task_manager/handler.rs`:

```rust
// Authenticated proxy to the Task Manager Cloud Run app. Implemented in Task 3.
```

- [ ] **Step 4: Write the failing test (mod.rs with maintenance tests)**

Create `src/demos/task_manager/mod.rs`:

```rust
use std::sync::Arc;

use axum::Router;

use super::{Demo, DemoLayout};
use crate::handler::AppState;

mod handler;

pub struct TaskManager;

impl Demo for TaskManager {
    fn slug(&self) -> &'static str {
        "task-manager"
    }

    fn render(&self) -> &'static str {
        include_str!("component.html")
    }

    fn maintenance_html(&self) -> &'static str {
        include_str!("maintenance.html")
    }

    fn is_in_maintenance(&self) -> bool {
        std::env::var("DEMO_TASK_MANAGER_MAINTENANCE")
            .map(|v| v == "1")
            .unwrap_or(false)
    }

    fn layout(&self) -> DemoLayout {
        DemoLayout::FullViewport
    }

    fn routes(&self) -> Router<Arc<AppState>> {
        Router::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    // Serializes env-var-mutating tests; set_var/remove_var are unsafe in
    // Rust 2024 because concurrent reads from other threads are UB.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn slug_is_task_manager() {
        assert_eq!(TaskManager.slug(), "task-manager");
    }

    #[test]
    fn layout_is_full_viewport() {
        assert_eq!(TaskManager.layout(), DemoLayout::FullViewport);
    }

    #[test]
    fn maintenance_off_by_default() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::remove_var("DEMO_TASK_MANAGER_MAINTENANCE");
        }
        assert!(!TaskManager.is_in_maintenance());
    }

    #[test]
    fn maintenance_on_when_env_var_is_one() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("DEMO_TASK_MANAGER_MAINTENANCE", "1");
        }
        let result = TaskManager.is_in_maintenance();
        unsafe {
            std::env::remove_var("DEMO_TASK_MANAGER_MAINTENANCE");
        }
        assert!(result);
    }

    #[test]
    fn maintenance_off_when_env_var_is_anything_else() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("DEMO_TASK_MANAGER_MAINTENANCE", "true");
        }
        let result = TaskManager.is_in_maintenance();
        unsafe {
            std::env::remove_var("DEMO_TASK_MANAGER_MAINTENANCE");
        }
        assert!(!result);
    }

    #[test]
    fn maintenance_html_is_loaded() {
        let html = TaskManager.maintenance_html();
        assert!(html.contains("tm-demo--maintenance"));
        assert!(html.contains("maintenance"));
    }
}
```

- [ ] **Step 5: Register the module**

In `src/demos/mod.rs`, add alongside `pub mod rag_chat;`:

```rust
pub mod task_manager;
```

And in `DemoRegistry::new()`, after the rag insert:

```rust
        let task_manager = Arc::new(task_manager::TaskManager);
        demos.insert(task_manager.slug(), task_manager);
```

- [ ] **Step 6: Run tests to verify they pass**

Run: `cargo test --lib demos::task_manager`
Expected: PASS (5 tests).

- [ ] **Step 7: Commit**

```bash
git add src/demos/task_manager/ src/demos/mod.rs
git commit -m "Scaffold task-manager demo module"
```

---

## Task 3: Authenticated catch-all proxy handler

Forwards every request under `/demos/task-manager/{*rest}` to Cloud Run with a bearer identity token, passing the response body through unchanged (HTML, CSS, JS, JSON, images). Strips framing-blocking headers. Mirrors the `rag_chat` auth/token-cache pattern.

**Files:**
- Modify: `src/demos/task_manager/handler.rs`
- Modify: `src/demos/task_manager/mod.rs` (register the route)

- [ ] **Step 1: Write the failing test**

Replace `src/demos/task_manager/handler.rs` contents with the test first (implementation follows in Step 3). This test asserts the local-dev branch: a non-`https` base URL means no identity token is fetched (so local runs work without GCP metadata).

```rust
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
        // With no env var set, the proxy targets the local dev port.
        // (Run serially-safe: only reads, never mutates env in parallel here.)
        let url = task_manager_base_url_or("http://localhost:8081");
        assert!(url.starts_with("http://localhost"));
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --lib demos::task_manager::handler`
Expected: FAIL — `identity_token` / `task_manager_base_url_or` not defined.

- [ ] **Step 3: Implement the proxy handler**

Full contents of `src/demos/task_manager/handler.rs` (prepend above the `#[cfg(test)]` block from Step 1):

```rust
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

/// Fetches a GCP identity token for `audience`. Returns Ok(None) for non-https
/// bases (local dev), so the proxy works without the metadata server locally.
/// Mirrors `rag_chat::handler::identity_token`.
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
    (
        StatusCode::BAD_GATEWAY,
        [("content-type", "text/html; charset=utf-8")],
        format!("<p>Task Manager demo unavailable: {detail}</p>"),
    )
        .into_response()
}

/// Proxies any request under the context path to Cloud Run with auth.
/// `rest` is the captured tail (e.g. "ui", "assets/app.css"). The Spring app's
/// context-path means its own absolute URLs already include `/demos/task-manager`,
/// so we forward to `<base>/demos/task-manager/<rest>`.
async fn proxy(rest: &str) -> Response {
    let base = base_url();
    let target = format!("{base}{CONTEXT_PATH}/{rest}");

    let token = match identity_token(&base).await {
        Ok(t) => t,
        Err(e) => return upstream_error(&format!("auth token fetch failed: {e}")),
    };

    let mut req = client().get(&target);
    if let Some(t) = token {
        req = req.bearer_auth(t);
    }

    let resp = match req.send().await {
        Ok(r) => r,
        Err(e) => return upstream_error(&format!("request failed: {e}")),
    };

    let status = resp.status();
    let upstream_headers = resp.headers().clone();
    let bytes = match resp.bytes().await {
        Ok(b) => b,
        Err(e) => return upstream_error(&format!("body read failed: {e}")),
    };

    let mut out = HeaderMap::new();
    // Pass through content-type so CSS/JS/images render correctly.
    if let Some(ct) = upstream_headers.get(reqwest::header::CONTENT_TYPE) {
        if let Ok(v) = axum::http::HeaderValue::from_bytes(ct.as_bytes()) {
            out.insert(axum::http::header::CONTENT_TYPE, v);
        }
    }
    // Deliberately DO NOT forward X-Frame-Options / Content-Security-Policy:
    // the browser sees this as a same-origin portfolio response, and these
    // headers would block the iframe embed.

    (
        StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::BAD_GATEWAY),
        out,
        Body::from(bytes),
    )
        .into_response()
}

/// Handler for the iframe root: `/demos/task-manager/view` redirects intent to
/// the app's UI entry. We proxy the Spring UI route directly.
pub async fn handle_view() -> Response {
    proxy("ui").await
}

/// Catch-all: proxies every sub-path (assets, in-app navigation, API).
pub async fn handle_rest(Path(rest): Path<String>) -> Response {
    proxy(&rest).await
}
```

- [ ] **Step 4: Register the routes**

In `src/demos/task_manager/mod.rs`, replace the empty `routes()` body:

```rust
    fn routes(&self) -> Router<Arc<AppState>> {
        Router::new()
            .route("/demos/task-manager/view", get(handler::handle_view))
            .route("/demos/task-manager/{*rest}", get(handler::handle_rest))
    }
```

Add the import at the top of `mod.rs`:

```rust
use axum::routing::get;
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test --lib demos::task_manager`
Expected: PASS (all module + handler tests).

- [ ] **Step 6: Commit**

```bash
git add src/demos/task_manager/handler.rs src/demos/task_manager/mod.rs
git commit -m "Add authenticated catch-all proxy for task-manager demo"
```

---

## Task 4: Iframe shell component (`component.html`)

Replaces the placeholder with the real full-bleed iframe, parent-side loader, error state, and scoped CSS. Reuses the `✢` loader vocabulary from `rag_chat`.

**Files:**
- Modify: `src/demos/task_manager/component.html`

- [ ] **Step 1: Write the component**

Full contents of `src/demos/task_manager/component.html`:

```html
<div class="tm-demo" x-data="{ state: 'loading' }" x-cloak>
    <div class="tm-demo__frame-wrap">
        <div class="tm-demo__loader" x-show="state === 'loading'" aria-live="polite">
            <span class="tm-demo__loader-glyph" aria-hidden="true">✢</span>
            <span>Loading the live app…</span>
        </div>
        <div class="tm-demo__down" x-show="state === 'error'">
            <p>The live demo could not load. It may be waking up — try refreshing.</p>
        </div>
        <iframe
            class="tm-demo__frame"
            src="/demos/task-manager/view"
            title="AI Task Manager — live demo"
            x-show="state !== 'error'"
            @load="state = 'live'"
            x-init="setTimeout(() => { if (state === 'loading') state = 'error' }, 20000)"></iframe>
    </div>
    <p class="tm-demo__scroll-cue" aria-hidden="true">⌄ scroll for details</p>
</div>

<style>
    .tm-demo {
        position: relative;
    }
    .tm-demo__frame-wrap {
        position: relative;
        width: 100%;
        height: calc(100vh - 5rem); /* approx nav height; see Task 5 note */
        background: var(--bg-hover);
    }
    .tm-demo__frame {
        width: 100%;
        height: 100%;
        border: none;
        display: block;
    }
    .tm-demo__loader,
    .tm-demo__down {
        position: absolute;
        inset: 0;
        display: flex;
        align-items: center;
        justify-content: center;
        gap: 0.5rem;
        color: var(--text-mid);
        font-family: var(--sans);
        font-size: 0.95rem;
        text-align: center;
        padding: 1rem;
    }
    .tm-demo__loader-glyph {
        display: inline-block;
        animation: tmDemoSpin 1.6s linear infinite;
    }
    @keyframes tmDemoSpin {
        from { transform: rotate(0deg); }
        to   { transform: rotate(360deg); }
    }
    @media (prefers-reduced-motion: reduce) {
        .tm-demo__loader-glyph { animation: none; }
    }
    .tm-demo__scroll-cue {
        text-align: center;
        padding: 0.75rem 0;
        color: var(--text-light);
        font-size: 0.85rem;
        font-family: var(--sans);
    }
    .tm-demo--maintenance {
        padding: 3rem 1rem;
        text-align: center;
        color: var(--text-light);
        font-family: var(--sans);
    }
    @media (max-width: 600px) {
        .tm-demo__frame-wrap {
            height: 75vh;
        }
    }
</style>
```

- [ ] **Step 2: Verify it compiles (include_str! still resolves)**

Run: `cargo build`
Expected: compiles successfully.

- [ ] **Step 3: Commit**

```bash
git add src/demos/task_manager/component.html
git commit -m "Add task-manager iframe shell with loader and error states"
```

---

## Task 5: Full-viewport template layout

Threads the demo layout into the template and renders the full-viewport demo zone full-bleed above the editorial column, while leaving inline demos (rag-chat) unchanged.

**Files:**
- Modify: `src/handler.rs` (struct field + render call)
- Modify: `templates/project.html`
- Modify: `templates/base.html` (full-bleed escape hatch, if needed)

- [ ] **Step 1: Thread layout into the template struct**

In `src/handler.rs`, add a field to `ProjectTemplate` (near line 188):

```rust
    demo_full_viewport: bool,
```

In `handle_project` (near line 206), compute it alongside `demo_html`:

```rust
    let demo_full_viewport = project
        .demo
        .as_deref()
        .and_then(|slug| state.demos.demos.get(slug))
        .map(|d| d.layout() == crate::demos::DemoLayout::FullViewport)
        .unwrap_or(false);
```

Add `demo_full_viewport,` to the `ProjectTemplate { … }` construction.

> Note: `DemoRegistry.demos` is already `pub(crate)`, so `state.demos.demos.get(slug)` is accessible from `handler.rs`. If a cleaner accessor is preferred, add `pub fn layout_of(&self, slug: &str) -> Option<DemoLayout>` to `DemoRegistry` and call that instead — either is acceptable; the accessor is tidier.

- [ ] **Step 2: Add a registry accessor (tidier than reaching into the field)**

In `src/demos/mod.rs`, add to `impl DemoRegistry`:

```rust
    /// Layout for a demo by slug, if registered.
    pub fn layout_of(&self, slug: &str) -> Option<DemoLayout> {
        self.demos.get(slug).map(|d| d.layout())
    }
```

Then simplify Step 1's computation to:

```rust
    let demo_full_viewport = project
        .demo
        .as_deref()
        .and_then(|slug| state.demos.layout_of(slug))
        .map(|l| l == crate::demos::DemoLayout::FullViewport)
        .unwrap_or(false);
```

- [ ] **Step 3: Render the full-viewport zone in the template**

In `templates/project.html`, wrap the demo so a full-viewport demo renders full-bleed *before* the article. Replace the `detail_body` block's demo section. Because `detail.html` renders everything inside `main` (max-width 920px), the full-bleed zone uses a CSS escape:

Add to `project.html`'s `detail_head` `<style>`:

```css
    .demo-fullbleed {
        position: relative;
        left: 50%;
        right: 50%;
        margin-left: -50vw;
        margin-right: -50vw;
        width: 100vw;
        margin-bottom: 2rem;
    }
```

In `project.html`, override the layout. Replace the current `detail_body` demo handling:

```html
{% block detail_body %}
{% match demo_html %}
    {% when Some with (html) %}
        {% if demo_full_viewport %}
            <div class="demo-fullbleed">{{ html|safe }}</div>
        {% else %}
            {{ html|safe }}
        {% endif %}
    {% when None %}
{% endmatch %}

{% if !content.is_empty() %}
    <div class="post-content">
        {{ content|safe }}
    </div>
{% endif %}

{% if !related_posts.is_empty() %}
<section class="related-posts">
    <h2>Related posts</h2>
    <ul class="home-list">
        {% let posts = related_posts %}
        {% include "templates/_blog_items.html" %}
    </ul>
</section>
{% endif %}
{% endblock %}
```

> The `100vw` full-bleed trick can introduce a horizontal scrollbar from the vertical scrollbar's width. If that appears, add `html, body { overflow-x: hidden; }` to `base.html` — verify visually in Step 5 before adding.

- [ ] **Step 4: Build and run unit tests**

Run: `cargo build && cargo test --lib`
Expected: compiles; all tests pass.

- [ ] **Step 5: Manual visual check**

Run the portfolio locally (`cargo run`) with `TASK_MANAGER_API_URL` pointing at a locally-running task-manager (or unset for the default `http://localhost:8081`). Visit `/projects/ai-task-manager`.
Expected: the iframe fills the fold full-bleed; scrolling reveals the title/description/article/related-posts in the 920px column; no horizontal scrollbar. If the app isn't running locally, the loader shows then flips to the error state after 20s — that is correct behavior.

- [ ] **Step 6: Commit**

```bash
git add src/handler.rs src/demos/mod.rs templates/project.html templates/base.html
git commit -m "Render full-viewport demos full-bleed above the article"
```

---

## Task 6: Project content

Adds the project markdown that wires the page to the demo via the existing `demo:` frontmatter lookup.

**Files:**
- Create: `content/projects/0003_ai-task-manager.md`

- [ ] **Step 1: Create the project file**

`content/projects/0003_ai-task-manager.md` (match the frontmatter shape of `content/projects/0002_car-dealership-rag.md`; set timestamps to a fixed value, not "now"):

```markdown
---
slug: ai-task-manager
title: AI Task Manager
description: A Spring Boot task manager with a task tree, a dependency graph, and two AI features — automatic breakdown of a task into subtasks and a step-by-step guide — behind a swappable LLM port. Two front doors share one core: a server-rendered web UI and a JSON API. The live demo below is the real app, embedded directly from its authenticated Cloud Run deployment.
link: https://codeberg.org/kevin07696/ai-task-manager
image_url: null
tags:
- java
- spring-boot
- ssr
- alpinejs
- ai
- llm
demo: task-manager
is_published: true
published_at: 2026-06-05T00:00:00Z
updated_at: 2026-06-05T00:00:00Z
created_at: 2026-06-05T00:00:00Z
---

## What it is

A task manager built as a Spring Boot server-rendered app. Tasks form a tree with a
dependency graph: a task can block or be blocked by others. Two AI features sit behind a
swappable LLM port — breakdown turns a coarse task into subtasks, and guide produces a
step-by-step plan for a single task.

## Architecture

The app exposes the same core through two front doors: a server-rendered web UI and a
JSON API. The LLM integration is a port, so the model provider swaps without touching
the task logic.

## The demo

The demo above is the live application, not a recording. The portfolio proxies it
server-side from its authenticated Cloud Run deployment, attaching a Google identity
token so the app stays private while remaining viewable here.
```

- [ ] **Step 2: Verify the project loads**

Run: `cargo run`, visit `/projects/list`.
Expected: "AI Task Manager" appears; clicking it loads the demo page.

- [ ] **Step 3: Commit**

```bash
git add content/projects/0003_ai-task-manager.md
git commit -m "Add AI Task Manager project with embedded demo"
```

---

## Task 7: Changelog and QA

**Files:**
- Modify: `CHANGELOG.md`

- [ ] **Step 1: Record the change**

Add an entry to `CHANGELOG.md` (create the file with a standard header if it does not exist):

```markdown
## Unreleased

### Added
- AI Task Manager project page with a live, full-viewport embedded demo. The Spring Boot
  app is proxied server-side from its authenticated Cloud Run deployment via a catch-all
  route (`/demos/task-manager/*`) using the GCP metadata identity-token pattern. New
  `Demo::layout()` signal renders the iframe full-bleed above the article.
```

- [ ] **Step 2: Full QA sweep**

Run each and confirm clean:

```bash
cargo fmt --check
cargo build
cargo clippy -- -D warnings
cargo test
```

Expected: formatted, compiles, no clippy warnings, all tests pass.

- [ ] **Step 3: Commit**

```bash
git add CHANGELOG.md
git commit -m "Record task-manager demo in changelog"
```

---

## Task 8: End-to-end verification (requires upstream config from Pre-Implementation)

- [ ] **Step 1: Deploy/point at the real Cloud Run service**

Set `TASK_MANAGER_API_URL=https://<task-manager-cloud-run-url>` in the portfolio's
environment. Ensure the portfolio's service account has `roles/run.invoker` on the
task-manager service, and the Spring app has `server.servlet.context-path=/demos/task-manager`.

- [ ] **Step 2: Verify the live embed**

Visit the deployed `/projects/ai-task-manager`.
Expected: the live Task Manager UI loads inside the fold iframe; its CSS/JS/assets load
(confirming the context-path + catch-all proxy resolves absolute asset URLs); in-app
navigation stays within the iframe; scrolling shows the article below.

- [ ] **Step 3: Verify the maintenance path**

Set `DEMO_TASK_MANAGER_MAINTENANCE=1`, reload.
Expected: the maintenance partial renders; `/demos/task-manager/*` routes return 503.

- [ ] **Step 4: Clean up the spec and plan docs**

Per the user's standing preference, once this work is implemented and merged, delete the
design and plan docs (`docs/superpowers/specs/2026-06-05-task-manager-demo-design.md` and
`docs/superpowers/plans/2026-06-05-task-manager-demo.md`). Anything durable is already
captured in `CHANGELOG.md`.

---

## Self-Review notes

- **Spec coverage:** iframe embed (T2/T4), authenticated server-side proxy (T3), reused `rag_chat` auth pattern (T3), full-viewport-with-article-below layout (T5), standalone theme (no sync — nothing to do, satisfied by the sealed iframe), maintenance fallback (T2, T8), `demo:` frontmatter wiring (T6), `Demo` layout signal (T1). Asset-resolution open question is **resolved** via the Spring context-path decision (Pre-Implementation + T3).
- **Type consistency:** `DemoLayout` (T1) used in `layout()` (T1/T2), `layout_of()` (T5), and `demo_full_viewport` (T5). `proxy()`/`handle_view()`/`handle_rest()` defined in T3 and referenced in `routes()` (T3). `task_manager_base_url_or` defined and tested in T3.
- **Placeholder scan:** nav-height `5rem` in T4 is an explicit approximation with a verification step (T5 Step 5); the 20s timeout is a stated, tunable value. No TBD/TODO content steps.
```
