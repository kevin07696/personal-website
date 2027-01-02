# Changelog

All notable changes to this project are documented in this file.

## Unreleased

### Added
- About, Papers and Reading pages. Papers are full web pages with a PDF to download.
- Project logs: dated updates with moving sketches, photos and videos that open in a big view.
- A window that takes a model apart: solid, cut open, apart and wired, with a parts list, and
  parts that name themselves when you point at them. Click a part to zoom in on it and find it
  in the list, which scrolls on its own so the picture stays in view. Models are in `content/models/` and
  `static/models/`. Turn a model with the arrow keys or a swipe, and pinch or scroll to zoom in.
  The cut always opens the side facing you. Only what is in use gets downloaded, and zooming in
  gets a sharper picture.
- Print files under the next duck: every printed part as 3MF files, one at a time or all in a zip,
  with the credit and license of the original.
- New look on every page: a CAD-style toolbar, a drawing grid, a side list that shows where you
  are, and a bottom bar with hints and the pointer position.
- New homepage. Project sketches build into 3D parts when you point at them, and the photo turns
  into a drawing. On a computer it all fits in one window. A project gets a sketch from `content/sketches/<slug>.svg` and
  `static/sketches/<slug>.json`. The line under the name is in `content/headline.txt`.
- Current events on the homepage: a dated log that shows as many events as fit. On smaller screens
  it slides up from the bottom bar. The events are in `content/events.yaml`.
- Descriptions for every page, a sitemap and `robots.txt`.
- Link previews: each page's sketch, or my portrait, in the season's colors. `scripts/previews.mjs`
  draws them.
- Page tests: every page loads, and every link and file on it exists.
- Browser tests (`tests/browser`): the windows, menus and hover effects, and accessibility on every
  page in every season.
- Short addresses such as `/projects` and `/blog` lead to the right page.
- `scripts/videos.sh` shrinks videos, uploads them to the bucket and checks none are missing.
- Optional `short_title` in frontmatter, for the side list.
- Site colors that follow the seasons, with a light and a dark version of each. The server
  works out the season from the real equinoxes and solstices (`src/season.rs`), and the site
  never mentions it.
- Content-parse regression test that loads the real `content/projects` directory, guarding
  against malformed frontmatter (e.g. an unquoted YAML scalar containing a colon).

### Changed
- Browsers keep styles, scripts and fonts for a year, and still get new ones right after a deploy. The
  profile photo is a quarter of its old size.
- About opens with the same header as the homepage: photo, name, one line and links.
- New logo: my initials as a robot arm on a desk. The K lies on its side as the desk, and the L stands
  on it upside down as the arm, in the season's toolbar color.
- Dates use jiff instead of chrono, which is no longer maintained.
- Blog and project lists show everything on one page, so the tag filter and endless scroll are gone.
- Alpine.js is served from the site and only loads on pages with a demo.
- Videos come from `MEDIA_URL`, a storage bucket, instead of the repo.
- Styles moved from the page template to `static/site.css`. Its address carries a version, so
  a deploy never shows new pages with old styles.
- The site font, Hanken Grotesk, is served from the site instead of Google Fonts.
- Deploys now run from GitHub Actions (`.github/workflows/deploy.yml`) after the tests pass, using
  keyless Google sign-in. This replaces the Woodpecker pipeline.
- Replaced the manual `deploy.sh` with the Woodpecker pipeline (`.woodpecker.yml`) as the
  deploy path. The deploy step now sets `TASK_MANAGER_API_URL` alongside `RAG_API_URL` in a
  single `--set-env-vars` flag (Cloud Run replaces the full env set per deploy).

### Removed
- AI Task Manager: its project page, demo and proxy. Its old address now goes to the project list.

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
