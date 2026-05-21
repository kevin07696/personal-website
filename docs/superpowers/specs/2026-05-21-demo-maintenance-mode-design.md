# Demo Maintenance Mode

## Problem

The RAG chat demo can become non-functional when its upstream LLM service is down, quota is exhausted, or the worker JS hits an error. Today there is no graceful way to communicate "this demo is temporarily down" to visitors. The page either tries to chat and fails confusingly, or hits backend errors in a tight loop.

We need a runtime toggle that disables a specific demo without removing the project page or redeploying code. The mechanism should generalize to future demos, since any demo with external dependencies has the same failure mode.

## Goals

- Flip a demo into "maintenance mode" via an env var, without changing application code.
- Project page still loads and shows project description; the demo area shows a maintenance message instead of the interactive UI.
- Direct API hits to the demo's endpoints return 503 with a structured error body, protecting upstream dependencies from continued traffic.
- Mechanism is generic across all demos via the existing `Demo` trait, not bolted onto one demo.
- Each demo authors its own maintenance message HTML, so visual style and voice stay consistent with the demo itself.

## Non-goals

- No persistent state (no DB flag, no admin endpoint, no auth flow).
- No auto-detection of upstream failures. Manual toggle only.
- No per-endpoint granularity. When a demo is in maintenance, ALL its routes return 503.
- No JS changes to the demo's component. The existing chat UI's error path already renders structured error responses correctly.

## Design

### Trait changes

`src/demos/mod.rs` — the `Demo` trait grows two required methods:

```rust
pub trait Demo: Send + Sync {
    fn slug(&self) -> &'static str;
    fn render(&self) -> &'static str;
    fn routes(&self) -> Router<Arc<AppState>>;

    /// Returns true when this demo should be hidden behind a maintenance message.
    /// Convention: read DEMO_{SLUG}_MAINTENANCE env var (slug upper-snake-case).
    fn is_in_maintenance(&self) -> bool;

    /// HTML fragment shown in place of `render()` while in maintenance.
    fn maintenance_html(&self) -> &'static str;
}
```

Both methods are required (no default impl) so adding a new demo forces a deliberate choice about its maintenance behavior. The convention for env var naming is documented in a comment above the trait; it is convention, not enforcement.

### Registry: visual swap

`DemoRegistry::render` chooses which fragment to return:

```rust
pub fn render(&self, slug: &str) -> Option<&'static str> {
    self.demos.get(slug).map(|d| {
        if d.is_in_maintenance() { d.maintenance_html() } else { d.render() }
    })
}
```

The project page handler in `src/handler.rs` is unchanged — it already calls `state.demos.render(slug)` and embeds whatever HTML comes back. The project description, image, tags, and related posts all still render normally; only the demo's interactive area shows the maintenance message.

### Registry: API 503 middleware

`DemoRegistry::merge_routes` wraps each demo's `Router` in an Axum middleware layer that checks `is_in_maintenance()` per request:

```rust
pub fn merge_routes(&self, mut router: Router<Arc<AppState>>) -> Router<Arc<AppState>> {
    for demo in self.demos.values() {
        let d = demo.clone();
        let demo_routes = demo.routes().layer(middleware::from_fn(move |req, next| {
            let d = d.clone();
            async move {
                if d.is_in_maintenance() {
                    return maintenance_response().into_response();
                }
                next.run(req).await
            }
        }));
        router = router.merge(demo_routes);
    }
    router
}
```

`maintenance_response` returns a 503 with a JSON body matching the shape the demos' frontends already understand:

```json
{
  "type": "maintenance",
  "status": 503,
  "title": "Demo unavailable",
  "detail": "This demo is temporarily down for maintenance."
}
```

This shape matches `upstream_error` in `src/demos/rag_chat/handler.rs` (fields `type`, `status`, `title`, `detail`). The existing RAG chat JS at `component.html` reads the `detail` field on non-OK responses and surfaces it as a refusal message, so no frontend change is needed.

The middleware applies to ALL routes the demo registers — GET, POST, DELETE. A visitor with a stale page open who tries to load their session or send a message will get a consistent error, not a half-working UI.

### RAG chat implementation

`src/demos/rag_chat/mod.rs`:

```rust
impl Demo for RagChat {
    fn slug(&self) -> &'static str { "rag-chat" }
    fn render(&self) -> &'static str { include_str!("component.html") }
    fn maintenance_html(&self) -> &'static str { include_str!("maintenance.html") }
    fn is_in_maintenance(&self) -> bool {
        std::env::var("DEMO_RAG_CHAT_MAINTENANCE")
            .map(|v| v == "1")
            .unwrap_or(false)
    }
    fn routes(&self) -> Router<Arc<AppState>> { /* unchanged */ }
}
```

### New file: maintenance.html

`src/demos/rag_chat/maintenance.html` is a small HTML fragment. The file is scaffolded with the wrapping `<div class="rag-chat">` and inline `<style>` block to match the existing chat visual frame, but the message body itself is left for the human author to fill in (their voice, their portfolio). The scaffolded structure:

```html
<div class="rag-chat rag-chat--maintenance">
    <div class="rag-chat__maintenance">
        <!-- TODO: write the visitor-facing maintenance message here -->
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
</style>
```

## Flow

### Toggling on

1. Operator sets `DEMO_RAG_CHAT_MAINTENANCE=1` on the Cloud Run service.
2. Cloud Run creates a new revision (config-only, no image rebuild). New revision is serving within ~30 seconds.
3. New requests to `/projects/rag-chat` show the maintenance message in the demo slot.
4. New requests to `/api/chat`, `/api/chat/sessions/{id}` GET, and `/api/chat/sessions/{id}` DELETE return 503 with the maintenance JSON body.
5. The existing chat JS surfaces the `detail` field as a refusal message in any open browser sessions that send a request.

### Toggling off

1. Operator unsets the env var (or sets to anything other than `"1"`).
2. New revision rolls out, demo returns to normal behavior.

## Architecture decisions

**Why a trait method instead of a registry-level config?**
The `Demo` trait already exists to make demos pluggable with their own routing and templates. Maintenance state belongs alongside `render()` and `routes()` — it is a concern intrinsic to "what this demo is doing right now." A registry-level config map would split this knowledge across two locations.

**Why no default impl?**
With one default impl, all demos would silently inherit maintenance behavior via a default env var convention. That is convenient but obscures the contract: future demo authors need to make a deliberate choice about whether their demo should be guardable. Forcing two trait methods at implementation time keeps that choice visible. The cost is ~6 lines per demo, which is negligible compared to the rest of demo wiring.

**Why env var, not file-on-disk?**
Operator confirmed Cloud Run config-revision turnaround (~30s) is acceptable. Env var keeps state with the rest of the service's configuration. File-on-disk would require shell access to the running container, which Cloud Run does not offer cleanly.

**Why all endpoints, not just mutating ones?**
A partially-working demo (session reads work, sends fail) is more confusing than a clearly-broken one. The maintenance message in the project page is the canonical source of truth for "this is down"; API endpoints are not user-facing surface area worth preserving during an outage.

**Why a middleware wrapper instead of per-handler guards?**
Per-handler guards drift. A new demo author can forget to add the guard to a new endpoint, and the maintenance toggle silently fails on that route. The middleware lives in the registry, so it cannot be bypassed by demo code, and it automatically covers any future routes a demo adds.

## Testing strategy

- Unit test on `DemoRegistry::render`: given a demo with `is_in_maintenance() == true`, it returns the maintenance HTML; with `false`, it returns the component HTML.
- Integration test on the wrapped router: spin up an Axum test server with a mock `Demo` whose `is_in_maintenance()` is toggled via an `AtomicBool`. Hit one of the demo's routes both ways and assert 503 + JSON body shape when on, 200 (or whatever the underlying handler returns) when off.
- Manual smoke test: set `DEMO_RAG_CHAT_MAINTENANCE=1` locally, hit `/projects/rag-chat` and confirm the maintenance fragment renders. POST to `/api/chat` and confirm 503 + JSON body. Unset, confirm normal behavior returns.

## File-level change summary

| File | Change |
|------|--------|
| `src/demos/mod.rs` | Add two trait methods, modify `render`, modify `merge_routes` to wrap each demo's router in middleware, add `maintenance_response` helper |
| `src/demos/rag_chat/mod.rs` | Implement `is_in_maintenance` and `maintenance_html` on `RagChat` |
| `src/demos/rag_chat/maintenance.html` | New file — scaffolded structure with TODO for message body |
| `src/handler.rs` | Unchanged |
| `templates/project.html` | Unchanged |
| `src/demos/rag_chat/component.html` | Unchanged |
| `src/demos/rag_chat/handler.rs` | Unchanged |
