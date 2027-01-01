# Changelog

All notable changes to this project are documented in this file.

## Unreleased

### Added
- Site colors that follow the seasons, with a light and a dark version of each. The server
  works out the season from the real equinoxes and solstices (`src/season.rs`).
- AI Task Manager project page with a live, full-viewport embedded demo. The Spring Boot
  app is proxied server-side from its authenticated Cloud Run deployment via a catch-all
  route (`/demos/task-manager/*`) using the GCP metadata identity-token pattern. A new
  `Demo::layout()` signal renders the iframe full-bleed above the project title and meta.
- Content-parse regression test that loads the real `content/projects` directory, guarding
  against malformed frontmatter (e.g. an unquoted YAML scalar containing a colon).

### Changed
- Styles moved from the page template to `static/site.css`. Its address carries a version, so
  a deploy never shows new pages with old styles.
- The site font, Hanken Grotesk, is served from the site instead of Google Fonts.
- Deploys now run from GitHub Actions (`.github/workflows/deploy.yml`) after the tests pass, using
  keyless Google sign-in. This replaces the Woodpecker pipeline.
- Replaced the manual `deploy.sh` with the Woodpecker pipeline (`.woodpecker.yml`) as the
  deploy path. The deploy step now sets `TASK_MANAGER_API_URL` alongside `RAG_API_URL` in a
  single `--set-env-vars` flag (Cloud Run replaces the full env set per deploy).

### Fixed
- Projects list rendered empty because `0003_ai-task-manager.md` had an unquoted YAML
  `description` split across two lines, which the parser read as a keyless second key. Since
  `list_published` fails the whole call when any single file fails to deserialize, one bad
  file hid every project. Quoted the description into a single scalar.

### Security
- Hardened the task-manager proxy against authenticated SSRF / path traversal: the
  untrusted catch-all segment is validated (rejecting `..`, leading/`//` slashes, `?`, `#`,
  backslashes, NUL, and control bytes) and the constructed upstream URL is re-checked to
  confirm it stays under the demo's context path with an unchanged host, scheme, and port.
  Proxy error responses no longer echo upstream error text to the browser (logged
  server-side instead).
