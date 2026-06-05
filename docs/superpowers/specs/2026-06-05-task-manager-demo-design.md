# Task Manager Demo — Full-Viewport Embedded SSR App

**Date:** 2026-06-05
**Status:** Design approved, ready for implementation plan
**Project:** Embed the `ai-task-manager` Java SSR app as a live, full-viewport demo on its portfolio project page, with the project's editorial article flowing below the fold.

---

## Summary

A new portfolio project — the **AI Task Manager** ([codeberg.org/kevin07696/ai-task-manager](https://codeberg.org/kevin07696/ai-task-manager)) — is a Java server-side-rendered web app deployed on Cloud Run. Unlike the existing `rag-chat` demo (an inline HTML/Alpine component sharing the portfolio's DOM and CSS), this app renders **full HTML documents** and is **authenticated** (not publicly reachable; today accessed via `gcloud run services proxy`).

The demo page presents the live app in a **fold-height iframe** at the top of the project detail page, with the project's description, article, and related posts flowing below the fold. The iframe loads its content through an **authenticated server-side proxy route** on the Rust portfolio, so the browser never needs Google credentials and the `*.run.app` URL is never exposed.

This reuses the existing `Demo` trait, the `demo:` frontmatter wiring, and — critically — the **exact authenticated Cloud Run access pattern already proven in `rag_chat/handler.rs`** (GCP metadata identity token + bearer auth + token caching).

---

## Goals

- Show the live Task Manager app embedded in its portfolio project page, full-viewport.
- Keep the editorial case-study content (description, article, related posts) below the fold.
- Reach the authenticated Cloud Run service without exposing it or its credentials to the browser.
- Reuse existing seams: the `Demo` trait, `demo:` frontmatter, the `detail.html` layout, the maintenance fallback, and the `rag_chat` auth pattern.
- Leave the demo's own theme/look standalone inside the iframe (no theme sync).

## Non-Goals

- No theme synchronization between the portfolio and the Java app. The iframe is a sealed, standalone surface; the fold is an honest seam between "Kevin's site" and "the live app."
- No re-implementation of the Java app's UI in Askama/Alpine. The Java app keeps owning its own rendering.
- No client-side direct access to Cloud Run. All upstream traffic is server-side proxied.
- No changes to the Java app required for the happy path (it already serves full HTML pages and allows authenticated access). Allowing framing from the portfolio domain is the one upstream header change needed (see Open Questions).

---

## Architecture

### Component overview

```
Browser                  Rust portfolio (Askama SSR + proxy)        Java app (Cloud Run, authed)
   │                                │                                        │
   │ GET /projects/ai-task-manager  │                                        │
   │ ──────────────────────────────▶│ render detail page with static         │
   │                                │ iframe pointing at OWN proxy route      │
   │ ◀──── full page (nav + iframe + article) ──                             │
   │                                │                                        │
   │ iframe loads:                  │                                        │
   │ GET /demos/task-manager/view ─▶│ mint identity token (metadata server)  │
   │                                │ GET task-manager /  (bearer auth) ─────▶│ renders
   │                                │ ◀──────────── full HTML document ───────│ full page
   │ ◀──── full HTML doc (proxied) ─│                                        │
```

### Why an iframe (not fragment composition)

The Java app returns **full HTML documents** (`<!DOCTYPE html><html><head>…`). Splicing a full document into the Askama page would collide two `<head>`s and two `<body>` style scopes. The iframe is the correct container for "another full document inside this one." This was confirmed against the actual app output during brainstorming.

### Why server-side proxy (not direct iframe `src`)

The Cloud Run service is **authenticated** — `gcloud run services proxy task-manager --region us-central1 --project ai-task-manager-498508`. A browser iframe pointing directly at the `*.run.app` URL would receive **403**, because the browser holds no Google identity. The Rust portfolio must be the authenticated caller: it mints a Google-signed identity token (audience = the Cloud Run URL) and attaches it as a bearer token, exactly as `rag_chat` already does for its JSON upstream.

The iframe therefore points at a **same-origin path on the portfolio** (`/demos/task-manager/view`), which proxies to Cloud Run server-side. Benefits: no credentials in the browser, the `*.run.app` URL stays out of the HTML, hosting can change without touching templates, and there is one place to centralize timeout → maintenance fallback.

### Reused auth pattern (from `rag_chat/handler.rs`)

The new proxy handler mirrors the existing, proven code:

- `identity_token(audience)` — fetches an OIDC identity token from
  `http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/identity?audience=<cloud-run-url>`
  with header `Metadata-Flavor: Google`. Returns `Ok(None)` when the base URL is not `https://` (local dev), so local runs skip auth.
- Token caching via `OnceLock<RwLock<Option<CachedToken>>>` with a 45-minute refresh window.
- A shared `reqwest::Client` with connect/read timeouts.
- `upstream_error(detail)` shape for failures.

The **difference** from `rag_chat`: the upstream returns an **HTML document**, not JSON. So the new `forward` equivalent passes the body through as `text/html` with the upstream status, rather than parsing JSON. It must also forward/strip the right headers (see Proxy behavior).

---

## Components

### 1. New demo module: `src/demos/task_manager/`

Mirrors `src/demos/rag_chat/` structure:

- **`mod.rs`** — `pub struct TaskManager;` implementing `Demo`:
  - `slug()` → `"task-manager"`
  - `render()` → `include_str!("component.html")` (the **static iframe shell** — see below)
  - `maintenance_html()` → `include_str!("maintenance.html")`
  - `is_in_maintenance()` → reads `DEMO_TASK_MANAGER_MAINTENANCE == "1"` (per the trait's documented convention: slug `task-manager` → `TASK_MANAGER`)
  - `routes()` → registers `GET /demos/task-manager/view` (and a catch-all for sub-paths — see Open Questions on in-app navigation)
- **`handler.rs`** — the authenticated HTML proxy. Reuses the `rag_chat` auth/token/cache pattern; returns `text/html` instead of JSON.
- **`component.html`** — the iframe shell: full-bleed wrapper, the `<iframe>`, the parent-side loader and the JS that hides it on iframe `load` / shows the failure state on timeout.
- **`maintenance.html`** — the down state, consistent with `rag_chat/maintenance.html`.

### 2. Registry registration: `src/demos/mod.rs`

Add to `DemoRegistry::new()`:

```rust
let task_manager = Arc::new(task_manager::TaskManager);
demos.insert(task_manager.slug(), task_manager);
```

And `pub mod task_manager;` alongside `pub mod rag_chat;`. No other registry change — `merge_routes` already layers the maintenance middleware over every demo's routes, and `render()` already swaps to `maintenance_html()` when the demo is in maintenance.

### 3. Project content: `content/projects/NNNN_ai-task-manager.md`

New project markdown with frontmatter, including:

```yaml
slug: ai-task-manager
title: AI Task Manager
description: <case-study description>
link: https://codeberg.org/kevin07696/ai-task-manager
demo: task-manager
tags: [java, ...]
is_published: true
```

The `demo: task-manager` field is what wires the page to the demo via the existing `handler.rs:206-209` lookup. **No handler or template change is needed to attach the demo** — that path already exists.

### 4. Template: full-viewport layout

This is the one place the existing layout is insufficient. Today `detail.html` renders the demo *inside* the 920px column, after the hero image, via the `detail_body` block. The Task Manager demo needs the iframe to be **full-bleed and fold-height, above the editorial content**.

Approach (to be finalized in the plan): `project.html` (or a dedicated `project_demo.html` variant selected when a full-viewport demo is present) overrides the layout so that:

- The demo zone renders **full-bleed** (breaking out of `main`'s 920px max-width), at `height: calc(100vh - <nav-height>)`.
- The title/description/tags/article/related-posts render **below** the fold, back inside the 920px column.
- A scroll cue (`⌄ scroll for details`) sits at the bottom of the fold.

The distinction between "inline demo" (rag-chat) and "full-viewport demo" (task-manager) needs a signal. Options weighed in the plan: a per-demo flag on the `Demo` trait (e.g. `fn layout() -> DemoLayout { Inline | FullViewport }`), or a frontmatter field. **Recommended: a `Demo` trait method**, because the layout is a property of the demo, not the content, and it keeps the decision in one typed place. Default returns `Inline` so `rag_chat` is unchanged.

---

## The iframe shell (`component.html`)

Static HTML returned by `render()`. Because the iframe `src` is a same-origin proxy path and auth happens server-side at load time, this shell can remain a compile-time static string — no change to the `render() -> &'static str` seam.

```html
<div class="tm-demo" x-data="{ state: 'loading' }">
  <div class="tm-demo__frame-wrap">
    <!-- Loading overlay: reuses the rag_chat ✢ loader vocabulary -->
    <div class="tm-demo__loader" x-show="state === 'loading'" aria-live="polite">
      <span class="tm-demo__loader-glyph" aria-hidden="true">✢</span>
      <span>Loading the live app…</span>
    </div>
    <!-- Failure state: cold-start timeout or framing refused -->
    <div class="tm-demo__down" x-show="state === 'error'">
      <p>The live demo could not load. It may be waking up — try refreshing.</p>
    </div>
    <iframe
      class="tm-demo__frame"
      src="/demos/task-manager/view"
      title="AI Task Manager — live demo"
      loading="lazy"
      x-show="state !== 'error'"
      @load="state = 'live'"
      x-init="setTimeout(() => { if (state === 'loading') state = 'error' }, 20000)"
    ></iframe>
  </div>
  <p class="tm-demo__scroll-cue">⌄ scroll for details</p>
</div>
```

**States** (mutually exclusive, parent-side):

| State    | Trigger                              | UI                                            |
|----------|--------------------------------------|-----------------------------------------------|
| loading  | initial                              | `✢` loader overlay over the frame area        |
| live     | iframe fires `load`                  | loader hidden, app interactive                |
| error    | load timeout (~20s) or framing block | failure message with refresh hint             |

The timeout guards against Cloud Run **cold starts** (which can take seconds) silently hanging. Twenty seconds is a placeholder; tune in the plan against the app's real cold-start numbers.

---

## Proxy behavior (`handler.rs`)

`GET /demos/task-manager/view` (and sub-paths):

1. Resolve base URL from `TASK_MANAGER_API_URL` (default a local URL for dev, e.g. `http://localhost:8081`).
2. Mint/reuse identity token via the metadata server (audience = base URL). Skip when base is non-`https`.
3. `GET <base><path>` with `Authorization: Bearer <token>`.
4. On success: return the body as `text/html` with the upstream status. Pass through `Content-Type`; **strip** upstream `X-Frame-Options` / `Content-Security-Policy: frame-ancestors` headers that would otherwise block the portfolio from framing the proxied response (since the browser now sees the response as same-origin from the portfolio, this is the clean way to permit the embed without modifying the Java app).
5. On failure (metadata unreachable, token fetch failed, upstream error/timeout): return a 502/503 the iframe shell's timeout/error path can surface.

**Asset and link handling** — the chief proxy risk: a full HTML document references CSS/JS/images and internal links with absolute paths (`/styles.css`, `/tasks/123`). Under the proxy those resolve against the portfolio origin, not Cloud Run, and 404. Resolution strategy (decided in the plan):

- **Preferred:** the Java app emits relative asset paths or honors a base path / `<base href>`, so everything resolves under `/demos/task-manager/`. Requires the app to be base-path aware.
- **Fallback:** a catch-all proxy route `/demos/task-manager/{*rest}` forwards *all* sub-requests (assets, navigations) to Cloud Run with auth, so the whole app works under the proxied path.

This is the single largest implementation unknown and the plan must resolve it against the actual app's asset/link conventions.

---

## Error handling

- **Demo down (planned):** set `DEMO_TASK_MANAGER_MAINTENANCE=1`. The registry swaps `render()` to `maintenance_html()` and `merge_routes` makes the proxy routes 503 — both already wired by the trait. No new code.
- **Cloud Run cold start / slow:** iframe loads through the proxy; the shell's loader covers the wait; the ~20s timeout flips to the error state if it never loads.
- **Auth failure / metadata unreachable:** proxy returns 502; iframe load fails or returns an error page; shell shows the error state.
- **Framing blocked:** mitigated by stripping framing headers in the proxy (step 4). Belt-and-suspenders: the error state still catches anything that slips through.

---

## Testing

Mirror `rag_chat`'s existing unit tests:

- `maintenance_off_by_default`, `maintenance_on_when_env_var_is_one`, `maintenance_off_when_env_var_is_anything_else` for `DEMO_TASK_MANAGER_MAINTENANCE` (with the same `ENV_LOCK` serialization pattern for env-mutating tests).
- `maintenance_html_is_loaded` asserts the maintenance partial loads and contains expected markers.
- Registry test: `task-manager` slug resolves and swaps to maintenance when flagged (covered by the existing generic registry test pattern).
- Proxy handler: a test that token minting is skipped for non-`https` base URLs (local dev path), matching `rag_chat`'s `identity_token` early-return.

Manual verification before merge (per the `verify` workflow): load the project page, confirm the iframe fills the fold, the app is interactive, scrolling reveals the article, and the maintenance flag produces the down state.

---

## Quality assurance (per global instructions)

Before completion: `go vet` is N/A (Rust project). Run instead:

- `cargo build` — compiles
- `cargo clippy` — no warnings
- `cargo test` — all pass
- `cargo fmt --check` — formatted

---

## Open Questions (resolve during planning)

1. **Asset/link resolution** — does the Java app emit relative paths / honor a base path, or do we need the catch-all `/demos/task-manager/{*rest}` proxy? (Largest unknown; see Proxy behavior.)
2. **In-app navigation** — should clicking inside the demo navigate within the iframe (staying on the portfolio page) only, or are there flows that should break out? Affects whether the catch-all proxy is needed and whether `target`/sandbox attributes are set on the iframe.
3. **Framing headers** — confirm the Java app's / Cloud Run's current `X-Frame-Options` / CSP, and confirm stripping them in the proxy is sufficient (it should be, since the browser sees a same-origin response).
4. **Layout signal** — `Demo` trait method (`layout()`) vs. frontmatter field for inline-vs-full-viewport. Recommended: trait method, default `Inline`.
5. **Cold-start timeout value** — measure the app's real cold start to set the iframe timeout (placeholder 20s) and decide whether to add a Cloud Run min-instance to avoid cold starts entirely.
6. **Nav height constant** — the fold height is `calc(100vh - <nav-height>)`; pin the exact nav height (the nav uses `1.25rem` padding + ~`1.75rem` logo) or measure it via JS for robustness.
7. **Mobile fold height** — desktop fills the fold; mobile should drop to ~70–80vh (a fold-tall iframe on a phone is awkward). Confirm the breakpoint (existing `@media (max-width: 600px)`).
```
