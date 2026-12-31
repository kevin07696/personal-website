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
tags: [rust, web]
image_url: /static/images/blog/my-post-slug/hero.jpg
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
image_url: null
is_published: false
created_at: 2026-03-30T00:00:00Z
---

Detailed writeup in markdown below the frontmatter.
```

### Demo videos

Encode a short clip (needs ffmpeg), then paste the printed `video:` block into the project's front matter:

```bash
scripts/encode-video.sh ~/Movies/duck.mov microduck-walk
```

This makes a small AV1 file, an H.264 fallback and a still image in `static/videos/`. Audio is removed. The project page shows the still first and only downloads the video when it scrolls into view. Keep clips short, because the files live in the repo.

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
content/
  blog/         # Blog post markdown files
  projects/     # Project markdown files
src/
  adapter.rs    # Markdown file reading/writing
  domain.rs     # BlogPost, Project, PostSummary types
  handler.rs    # HTTP handlers and template structs
  main.rs       # CLI and server entrypoint
  port.rs       # PublishedReader, ContentWriter traits
  router.rs     # Axum routes
  service.rs    # Markdown to HTML/preview conversion
static/
  images/       # Static assets served at /static/
  resume.pdf
templates/
  base.html           # Global shell (nav, fonts, dark/light mode)
  list.html           # Shared list layout (extends base)
  detail.html         # Shared article layout (extends base)
  profile.html        # Home page with hero + recent content
  blog_list.html      # Blog listing with tag filter (extends list)
  blog_post.html      # Blog detail with tags (extends detail)
  project_list.html   # Project listing with tag filter (extends list)
  project.html        # Project detail (extends detail)
  _blog_items.html    # Blog list item fragment (included/streamed)
  _project_items.html # Project list item fragment (included/streamed)
```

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
