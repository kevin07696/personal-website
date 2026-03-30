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

Local build and deploy to Cloud Run via Woodpecker:

```bash
woodpecker-cli exec .woodpecker.yml
```

Or manually:

```bash
docker build -t us-east1-docker.pkg.dev/portfolio-page-491701/cloud-run-source-deploy/portfolio:latest .
docker push us-east1-docker.pkg.dev/portfolio-page-491701/cloud-run-source-deploy/portfolio:latest
gcloud run deploy portfolio --image us-east1-docker.pkg.dev/portfolio-page-491701/cloud-run-source-deploy/portfolio:latest --region us-east1 --allow-unauthenticated
```
