# Portfolio

Personal portfolio site built with Rust, Axum, and Askama. Content is stored as markdown files with YAML frontmatter — no database required.

## Getting started

```bash
# Run locally
cargo run

# Runs on http://localhost:3000 by default
# Change port with -p flag
cargo run -- -p 8080
```

## Adding content

Content lives in the `content/` directory as markdown files. Each file has YAML frontmatter for metadata and a markdown body for content.

### Blog posts

Create a new blog post:

```bash
cargo run -- create blogpost my-post-slug
```

This creates `content/blog/NNNN_my-post-slug.md`. Edit the frontmatter and write your content below the `---`:

```yaml
---
slug: my-post-slug
title: "My Post Title"
tags: [rust, web]            # a project's slug here links the post to it
short_title: My Post         # optional, for the side list
is_published: false
created_at: 2026-03-30T00:00:00Z
---

Your markdown content here.
```

### Projects

Create a new project:

```bash
cargo run -- create project my-project-slug
```

This creates `content/projects/NNNN_my-project-slug.md`:

```yaml
---
slug: my-project-slug
title: "My Project"
description: "Short description shown in lists"
link: https://codeberg.org/you/repo
tags: [rust, microservice]
paper: my-paper-slug         # optional, links to the paper
is_published: false
created_at: 2026-03-30T00:00:00Z
---

Detailed writeup in markdown below the frontmatter.
```

### Project logs

A project can have a log of dated updates. Add numbered files to `content/updates/<project-slug>/`, and the newest shows first. The first paragraph sits beside the sketch, and an optional `gallery` shows photos or videos in a row. Copy an existing file to start.

An update can also open a model to take apart. Put its parts list in `content/models/<name>.yaml`, its pictures and part outlines in `static/models/<name>/`, and add `model: <name>` to the update.

### Papers, reading and About

- `content/papers/NNNN_<slug>.html`: a paper as HTML, with its PDF in `static/papers/`
- `content/reading.yaml`: the reading list
- `content/events.yaml`: Current events on the homepage, newest first. It shows as many as fit
- `content/about.md`: the About text, photos and background table
- `content/headline.txt`: the line under the name on the homepage and About

### Link previews

The picture people see when someone shares a page is its sketch, `content/sketches/<slug>.svg`, in the season's colors. Pages without a sketch use my portrait. After adding or changing a sketch, draw the pictures again:

```bash
(cd tests/browser && npm ci)    # once
node scripts/previews.mjs
```

### Videos

Videos are too big for Git. Locally they go in `static/videos/`, which Git ignores. On the live site they come from a storage bucket, whose address is `MEDIA_URL` in the deploy workflow.

```bash
scripts/videos.sh add ~/Movies/duck.mov duck-walking   # shrink one for the site
scripts/videos.sh upload                               # send them all to the bucket
scripts/videos.sh check                                # is every video the site uses there?
```

The first upload also makes the bucket. Pull requests run the check, so the site never goes live with a video missing.

### Publishing

Toggle publish status and update timestamps (`published_at`, `updated_at`):

```bash
cargo run -- update blogpost my-post-slug
cargo run -- update project my-project-slug
```

This flips `is_published`, sets `updated_at` to now, and sets `published_at` on first publish. Use this instead of editing the frontmatter directly so timestamps stay accurate.

## Why markdown instead of a database

- Content is version controlled alongside the code
- No database setup, migrations, or connection strings
- Edit posts in any text editor
- Deploy anywhere that runs a binary — no database dependency
- Backup is just a git push

## Project structure

```
content/        # Everything you read on the site (see above)
src/
  adapter.rs    # Markdown file reading/writing
  assets.rs     # Addresses of static files and videos
  domain.rs     # BlogPost, Project, PostSummary types
  handler.rs    # HTTP handlers and template structs
  library.rs    # Papers, reading, About and project logs
  main.rs       # CLI and server entrypoint
  page.rs       # Titles, link previews and the sitemap
  port.rs       # PublishedReader, ContentWriter traits
  router.rs     # Axum routes
  season.rs     # Which season it is, for the colors
  service.rs    # Markdown to HTML
  side.rs       # The side list
  demos/        # Live demos on project pages
static/         # Styles, scripts, fonts, images, served at /static/
tests/browser/  # Browser tests: windows, menus, accessibility
templates/      # Askama pages. base.html is the frame around all of them
```

## Tests

```bash
cargo test                                   # every page loads, and every link on it works
cd tests/browser && npm ci && npm test       # clicks through the site in a real browser
```

The first time, run `npx playwright install chromium` in `tests/browser` too. Both run on every pull request.

## Deploy

GitHub Actions (`.github/workflows/deploy.yml`) runs the tests on every pull request. A push to `main` runs the tests, then deploys to Cloud Run. You can also start a deploy from the Actions tab.

### One-time setup

The workflow signs in to Google Cloud with Workload Identity Federation, so no key is stored in GitHub. Run this once, using the service account that already has permission to deploy:

```bash
PROJECT=portfolio-page-491701
REPO=kevin07696/personal-website
gcloud iam service-accounts list --project "$PROJECT"   # find the deployer
SA=<deployer>@$PROJECT.iam.gserviceaccount.com

gcloud services enable iamcredentials.googleapis.com sts.googleapis.com --project "$PROJECT"

gcloud iam workload-identity-pools create github \
  --project "$PROJECT" --location global --display-name "GitHub Actions"

# Only the main branch of this repo can sign in
gcloud iam workload-identity-pools providers create-oidc personal-website \
  --project "$PROJECT" --location global --workload-identity-pool github \
  --issuer-uri "https://token.actions.githubusercontent.com" \
  --attribute-mapping "google.subject=assertion.sub,attribute.repository=assertion.repository,attribute.ref=assertion.ref" \
  --attribute-condition "assertion.repository == '$REPO' && assertion.ref == 'refs/heads/main'"

POOL=$(gcloud iam workload-identity-pools describe github \
  --project "$PROJECT" --location global --format "value(name)")

gcloud iam service-accounts add-iam-policy-binding "$SA" \
  --project "$PROJECT" --role roles/iam.workloadIdentityUser \
  --member "principalSet://iam.googleapis.com/$POOL/attribute.repository/$REPO"

echo "GCP_SERVICE_ACCOUNT=$SA"
echo "GCP_WORKLOAD_IDENTITY_PROVIDER=$POOL/providers/personal-website"
```

Save the two printed values in GitHub under **Settings > Secrets and variables > Actions > Variables**.

### Manual deploy

```bash
IMAGE=<region>-docker.pkg.dev/<project-id>/<repo>/portfolio:latest

docker build -t $IMAGE .
docker push $IMAGE
gcloud run deploy portfolio --image $IMAGE --region <region> --allow-unauthenticated
```
