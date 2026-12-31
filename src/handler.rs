use std::sync::Arc;

use askama::Template;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use serde::Deserialize;

use crate::demos::DemoRegistry;
use crate::domain::{BlogPost, PostSummary, Project, Video};
use crate::port::PublishedReader;
use crate::service::markdown_to_html;

/// True when the request is an in-page `fetch()` (tag filter or infinite
/// scroll) that wants only the list-item fragment, signalled by the
/// `X-Requested-With: fetch` header the client sets. A direct browser
/// navigation lacks the header and so receives the full styled page,
/// even when it carries a `?tag=` or `?page=` query.
fn is_fragment_request(headers: &HeaderMap) -> bool {
    headers
        .get("x-requested-with")
        .is_some_and(|v| v == "fetch")
}

// ── Shared ─────────────────────────────────────────

pub struct AppState {
    pub blog_repo: Box<dyn PublishedReader<BlogPost, PostSummary>>,
    pub project_repo: Box<dyn PublishedReader<Project, Project>>,
    pub demos: Arc<DemoRegistry>,
}

#[derive(Deserialize)]
pub struct Pagination {
    #[serde(default = "default_page")]
    page: u16,
    #[serde(default = "default_size")]
    size: u16,
    tag: Option<String>,
}

fn default_page() -> u16 {
    1
}
fn default_size() -> u16 {
    10
}

fn render<T: Template>(template: &T) -> Html<String> {
    Html(
        template
            .render()
            .unwrap_or_else(|err| format!("<h1>500 - Template Error</h1><p>{err}</p>")),
    )
}

#[derive(Template)]
#[template(path = "templates/not_found.html")]
struct NotFoundTemplate;

pub async fn handle_not_found() -> Response {
    (StatusCode::NOT_FOUND, render(&NotFoundTemplate)).into_response()
}

// ── Blog list ──────────────────────────────────────

#[derive(Template)]
#[template(path = "templates/blog_list.html")]
struct ListPostTemplate {
    posts: Vec<PostSummary>,
    tags: Arc<Vec<String>>,
}

#[derive(Template)]
#[template(path = "templates/_blog_items.html")]
struct BlogItemsFragment {
    posts: Vec<PostSummary>,
}

pub async fn handle_list_posts(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(params): Query<Pagination>,
) -> Html<String> {
    // AJAX requests get the requested page as a fragment. A full-page
    // request always renders page 1 so the server-rendered content matches
    // where the client's infinite scroll begins, regardless of any ?page=
    // in a directly-navigated URL.
    if is_fragment_request(&headers) {
        let posts = state
            .blog_repo
            .list_published(params.page, params.size, params.tag.as_deref())
            .unwrap_or_default();
        return render(&BlogItemsFragment { posts });
    }

    let posts = state
        .blog_repo
        .list_published(1, params.size, params.tag.as_deref())
        .unwrap_or_default();
    let tags = state.blog_repo.tags();
    render(&ListPostTemplate { posts, tags })
}

// ── Blog detail ────────────────────────────────────

#[derive(Template)]
#[template(path = "templates/blog_post.html")]
struct BlogPostTemplate {
    back_url: String,
    back_label: String,
    title: String,
    image_url: Option<String>,
    content: String,
    tags: Vec<String>,
    published: String,
    updated: Option<String>,
}

pub async fn handle_blogpost(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> Response {
    let post = match state.blog_repo.get_published(&slug) {
        Ok(post) => post,
        Err(_) => return handle_not_found().await,
    };

    let (published, updated) = post.status.display_dates();

    render(&BlogPostTemplate {
        back_url: "/blog/list".to_string(),
        back_label: "posts".to_string(),
        title: post.title,
        image_url: post.image_url,
        content: markdown_to_html(&post.content),
        tags: post.tags,
        published,
        updated,
    })
    .into_response()
}

// ── Project list ───────────────────────────────────

#[derive(Template)]
#[template(path = "templates/project_list.html")]
struct ListProjectTemplate {
    projects: Vec<Project>,
    tags: Arc<Vec<String>>,
}

#[derive(Template)]
#[template(path = "templates/_project_items.html")]
struct ProjectItemsFragment {
    projects: Vec<Project>,
}

pub async fn handle_list_projects(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(params): Query<Pagination>,
) -> Html<String> {
    // AJAX requests get the requested page as a fragment. A full-page
    // request always renders page 1 so the server-rendered content matches
    // where the client's infinite scroll begins, regardless of any ?page=
    // in a directly-navigated URL.
    if is_fragment_request(&headers) {
        let projects = state
            .project_repo
            .list_published(params.page, params.size, params.tag.as_deref())
            .unwrap_or_default();
        return render(&ProjectItemsFragment { projects });
    }

    let projects = state
        .project_repo
        .list_published(1, params.size, params.tag.as_deref())
        .unwrap_or_default();
    let tags = state.project_repo.tags();
    render(&ListProjectTemplate { projects, tags })
}

// ── Project detail ─────────────────────────────────

#[derive(Template)]
#[template(path = "templates/project.html")]
struct ProjectTemplate {
    back_url: String,
    back_label: String,
    title: String,
    image_url: Option<String>,
    description: String,
    content: String,
    link: String,
    tags: Vec<String>,
    demo_html: Option<&'static str>,
    demo_full_viewport: bool,
    video: Option<Video>,
    related_posts: Vec<PostSummary>,
}

pub async fn handle_project(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> Response {
    let project = match state.project_repo.get_published(&slug) {
        Ok(project) => project,
        Err(_) => return handle_not_found().await,
    };

    let related_posts = state
        .blog_repo
        .list_published(1, 100, Some(&slug))
        .unwrap_or_default();

    let demo_html = project
        .demo
        .as_deref()
        .and_then(|slug| state.demos.render(slug));

    let demo_full_viewport = project
        .demo
        .as_deref()
        .and_then(|slug| state.demos.layout_of(slug))
        .map(|l| l == crate::demos::DemoLayout::FullViewport)
        .unwrap_or(false);

    render(&ProjectTemplate {
        back_url: "/projects/list".to_string(),
        back_label: "projects".to_string(),
        title: project.title,
        image_url: project.image_url,
        description: project.description,
        content: markdown_to_html(&project.content),
        link: project.link,
        tags: project.tags,
        demo_html,
        demo_full_viewport,
        video: project.video,
        related_posts,
    })
    .into_response()
}

// ── Profile ────────────────────────────────────────

#[derive(Template)]
#[template(path = "templates/profile.html")]
struct ProfileTemplate {
    recent_posts: Vec<PostSummary>,
    recent_projects: Vec<Project>,
}

/// How many recent posts and projects the front page teases before the
/// reader follows "View all" to the full list.
const FRONT_PAGE_ITEMS: u16 = 3;

pub async fn handle_profile(State(state): State<Arc<AppState>>) -> Html<String> {
    let recent_posts = state
        .blog_repo
        .list_published(1, FRONT_PAGE_ITEMS, None)
        .unwrap_or_default();
    let recent_projects = state
        .project_repo
        .list_published(1, FRONT_PAGE_ITEMS, None)
        .unwrap_or_default();

    render(&ProfileTemplate {
        recent_posts,
        recent_projects,
    })
}
