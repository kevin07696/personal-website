use std::fs;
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
use crate::side::{Child, Section, SideList};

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
struct NotFoundTemplate {
    side: SideList,
}

pub async fn handle_not_found() -> Response {
    let page = NotFoundTemplate {
        side: SideList::home(),
    };
    (StatusCode::NOT_FOUND, render(&page)).into_response()
}

/// The side list for a page in Blog. `current` is the address of the open post.
fn blog_side(state: &AppState, current: Option<&str>) -> SideList {
    let posts = state
        .blog_repo
        .list_published(1, u16::MAX, None)
        .unwrap_or_default();
    let children = posts
        .into_iter()
        .map(|post| Child {
            href: format!("/blog/{}", post.slug),
            title: post.title,
            short_title: post.short_title,
        })
        .collect();
    SideList::section(Section::Blog, children, current)
}

/// The side list for a page in Projects. `current` is the address of the open project.
fn projects_side(state: &AppState, current: Option<&str>) -> SideList {
    let projects = state
        .project_repo
        .list_published(1, u16::MAX, None)
        .unwrap_or_default();
    let children = projects
        .into_iter()
        .map(|project| Child {
            href: format!("/projects/{}", project.slug),
            title: project.title,
            short_title: project.short_title,
        })
        .collect();
    SideList::section(Section::Projects, children, current)
}

// ── Blog list ──────────────────────────────────────

#[derive(Template)]
#[template(path = "templates/blog_list.html")]
struct ListPostTemplate {
    side: SideList,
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
    render(&ListPostTemplate {
        side: blog_side(&state, None),
        posts,
        tags,
    })
}

// ── Blog detail ────────────────────────────────────

#[derive(Template)]
#[template(path = "templates/blog_post.html")]
struct BlogPostTemplate {
    side: SideList,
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
        side: blog_side(&state, Some(&format!("/blog/{slug}"))),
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
    side: SideList,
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
    render(&ListProjectTemplate {
        side: projects_side(&state, None),
        projects,
        tags,
    })
}

// ── Project detail ─────────────────────────────────

#[derive(Template)]
#[template(path = "templates/project.html")]
struct ProjectTemplate {
    side: SideList,
    back_url: String,
    back_label: String,
    title: String,
    image_url: Option<String>,
    description: String,
    content: String,
    link: String,
    tags: Vec<String>,
    demo_html: Option<&'static str>,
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

    render(&ProjectTemplate {
        side: projects_side(&state, Some(&format!("/projects/{slug}"))),
        back_url: "/projects/list".to_string(),
        back_label: "projects".to_string(),
        title: project.title,
        image_url: project.image_url,
        description: project.description,
        content: markdown_to_html(&project.content),
        link: project.link,
        tags: project.tags,
        demo_html,
        video: project.video,
        related_posts,
    })
    .into_response()
}

// ── Profile ────────────────────────────────────────

/// A project as it appears in a row of sketches.
pub struct ProjectCard {
    pub slug: String,
    pub title: String,
    pub summary: String,
    /// The flat drawing shown before anyone points at it, as SVG.
    pub sketch: Option<String>,
}

impl From<Project> for ProjectCard {
    fn from(project: Project) -> Self {
        let sketch = fs::read_to_string(format!("content/sketches/{}.svg", project.slug)).ok();
        Self {
            sketch,
            summary: project.summary.unwrap_or(project.description),
            title: project.title,
            slug: project.slug,
        }
    }
}

#[derive(Template)]
#[template(path = "templates/home.html")]
struct HomeTemplate {
    side: SideList,
    headline: String,
    projects: Vec<ProjectCard>,
    posts: Vec<PostSummary>,
}

/// How many projects and posts the homepage shows before "View all".
const FRONT_PAGE_ITEMS: u16 = 3;

pub async fn handle_home(State(state): State<Arc<AppState>>) -> Html<String> {
    let projects = state
        .project_repo
        .list_published(1, FRONT_PAGE_ITEMS, None)
        .unwrap_or_default();
    let posts = state
        .blog_repo
        .list_published(1, FRONT_PAGE_ITEMS, None)
        .unwrap_or_default();

    render(&HomeTemplate {
        side: SideList::home(),
        headline: fs::read_to_string("content/headline.txt").unwrap_or_default(),
        projects: projects.into_iter().map(ProjectCard::from).collect(),
        posts,
    })
}
