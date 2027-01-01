use std::fs;
use std::sync::Arc;

use askama::Template;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};

use crate::demos::DemoRegistry;
use crate::domain::{BlogPost, PostSummary, Project};
use crate::library::{self, About, Month, Paper, Reading, Update};
use crate::page::{self, Page, SITE};
use crate::port::PublishedReader;
use crate::service::{markdown_inline, markdown_to_html, split_intro, summary};
use crate::side::{Child, Section, SideList};

pub struct AppState {
    pub blog_repo: Box<dyn PublishedReader<BlogPost, PostSummary>>,
    pub project_repo: Box<dyn PublishedReader<Project, Project>>,
    pub demos: Arc<DemoRegistry>,
}

fn render<T: Template>(template: &T) -> Html<String> {
    Html(
        template
            .render()
            .unwrap_or_else(|err| format!("<h1>500 - Template Error</h1><p>{err}</p>")),
    )
}

// ── Not found ──────────────────────────────────────

#[derive(Template)]
#[template(path = "not_found.html")]
struct NotFoundTemplate {
    page: Page,
    side: SideList,
}

pub async fn handle_not_found() -> Response {
    let page = NotFoundTemplate {
        page: Page::new("Page not found", "This page doesn’t exist.", "/"),
        side: SideList::lost(),
    };
    (StatusCode::NOT_FOUND, render(&page)).into_response()
}

// ── Home ───────────────────────────────────────────

/// A project as it appears beside its sketch.
pub struct ProjectCard {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub tags: String,
    /// The flat drawing shown before anyone points at it, as SVG.
    pub sketch: Option<String>,
}

impl From<&Project> for ProjectCard {
    fn from(project: &Project) -> Self {
        Self {
            slug: project.slug.clone(),
            title: project.title.clone(),
            description: project.description.clone(),
            tags: project.tags.join(", "),
            sketch: fs::read_to_string(format!("content/sketches/{}.svg", project.slug)).ok(),
        }
    }
}

#[derive(Template)]
#[template(path = "home.html")]
struct HomeTemplate {
    page: Page,
    side: SideList,
    headline: String,
    projects: Vec<ProjectCard>,
    papers: Vec<Paper>,
    events: Vec<Month>,
    /// The newest event and its month, for the bottom bar on smaller screens.
    latest: Option<String>,
}

/// How many projects and papers the homepage shows before "View all".
const FRONT_PAGE_ITEMS: usize = 3;

pub async fn handle_home(State(state): State<Arc<AppState>>) -> Html<String> {
    let mut projects = state.project_repo.list_published().unwrap_or_default();
    projects.truncate(FRONT_PAGE_ITEMS);
    let mut papers = library::papers().unwrap_or_default();
    papers.truncate(FRONT_PAGE_ITEMS);

    let mut events = library::events().unwrap_or_default();
    let latest = events.first().and_then(|month| {
        let event = summary(month.events.first()?);
        Some(format!("{}  {event}", month.month))
    });
    for event in events.iter_mut().flat_map(|month| &mut month.events) {
        *event = markdown_inline(event);
    }

    let headline = headline();
    render(&HomeTemplate {
        page: Page::new("Kevin Lam", &headline, "/"),
        side: SideList::home(project_links(&projects), paper_links(&papers)),
        headline,
        projects: projects.iter().map(ProjectCard::from).collect(),
        papers,
        events,
        latest,
    })
}

/// The line under my name, on the homepage and the About page.
fn headline() -> String {
    let line = fs::read_to_string("content/headline.txt").unwrap_or_default();
    line.trim().to_string()
}

// ── About ──────────────────────────────────────────

#[derive(Template)]
#[template(path = "about.html")]
struct AboutTemplate {
    page: Page,
    side: SideList,
    headline: String,
    about: About,
    body: String,
}

pub async fn handle_about() -> Html<String> {
    let mut about = library::about().unwrap_or_default();
    for job in &mut about.background {
        job.place = markdown_inline(&job.place);
    }
    let headline = headline();
    render(&AboutTemplate {
        page: Page::new("About", &headline, "/about"),
        side: SideList::section(Section::About, Vec::new(), None),
        body: markdown_to_html(&about.body),
        headline,
        about,
    })
}

// ── Blog ───────────────────────────────────────────

/// The side list for a page in Blog. `current` is the address of the open post.
fn blog_side(posts: &[PostSummary], current: Option<&str>) -> SideList {
    let children = posts.iter().map(|post| Child {
        href: format!("/blog/{}", post.slug),
        title: post.title.clone(),
        short_title: post.short_title.clone(),
    });
    SideList::section(Section::Blog, children.collect(), current)
}

/// A post as it appears in a list.
pub struct PostRow {
    pub href: String,
    pub title: String,
    pub month: String,
    pub tags: String,
}

/// Rows for the given posts. A tag that names a project links the post to it,
/// so it isn't a topic and stays out of the list.
fn post_rows(posts: &[PostSummary], projects: &[Project]) -> Vec<PostRow> {
    posts
        .iter()
        .map(|post| PostRow {
            href: format!("/blog/{}", post.slug),
            title: post.title.clone(),
            month: post.status.month(),
            tags: post
                .tags
                .iter()
                .filter(|tag| projects.iter().all(|project| project.slug != **tag))
                .cloned()
                .collect::<Vec<_>>()
                .join(", "),
        })
        .collect()
}

#[derive(Template)]
#[template(path = "blog.html")]
struct BlogTemplate {
    page: Page,
    side: SideList,
    posts: Vec<PostRow>,
}

pub async fn handle_list_posts(State(state): State<Arc<AppState>>) -> Html<String> {
    let posts = state.blog_repo.list_published().unwrap_or_default();
    let projects = state.project_repo.list_published().unwrap_or_default();
    render(&BlogTemplate {
        page: Page::new(
            "Blog",
            "Notes on what I build and what I learn.",
            "/blog/list",
        ),
        side: blog_side(&posts, None),
        posts: post_rows(&posts, &projects),
    })
}

#[derive(Template)]
#[template(path = "post.html")]
struct PostTemplate {
    page: Page,
    side: SideList,
    post: BlogPost,
    published: String,
    updated: Option<String>,
    /// The projects this post is about.
    projects: Vec<Project>,
    body: String,
}

pub async fn handle_blogpost(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> Response {
    let Ok(post) = state.blog_repo.get_published(&slug) else {
        return handle_not_found().await;
    };
    let posts = state.blog_repo.list_published().unwrap_or_default();
    let mut projects = state.project_repo.list_published().unwrap_or_default();
    projects.retain(|project| post.tags.contains(&project.slug));
    let (published, updated) = post.status.display_dates();

    render(&PostTemplate {
        page: Page::new(&post.title, summary(&post.content), format!("/blog/{slug}")),
        side: blog_side(&posts, Some(&format!("/blog/{slug}"))),
        body: markdown_to_html(&post.content),
        published,
        updated,
        projects,
        post,
    })
    .into_response()
}

// ── Projects ───────────────────────────────────────

/// The projects as side list rows.
fn project_links(projects: &[Project]) -> Vec<Child> {
    let link = |project: &Project| Child {
        href: format!("/projects/{}", project.slug),
        title: project.title.clone(),
        short_title: project.short_title.clone(),
    };
    projects.iter().map(link).collect()
}

/// The side list for a page in Projects. `current` is the address of the open project.
fn projects_side(projects: &[Project], current: Option<&str>) -> SideList {
    SideList::section(Section::Projects, project_links(projects), current)
}

#[derive(Template)]
#[template(path = "projects.html")]
struct ProjectsTemplate {
    page: Page,
    side: SideList,
    projects: Vec<ProjectCard>,
}

pub async fn handle_list_projects(State(state): State<Arc<AppState>>) -> Html<String> {
    let projects = state.project_repo.list_published().unwrap_or_default();
    render(&ProjectsTemplate {
        page: Page::new(
            "Projects",
            "Robots and software I have built.",
            "/projects/list",
        ),
        side: projects_side(&projects, None),
        projects: projects.iter().map(ProjectCard::from).collect(),
    })
}

/// An update, with its text split so the first paragraph sits beside the sketch.
struct LogEntry {
    update: Update,
    /// A still drawing, for sketches that don't move.
    still: Option<String>,
    intro: String,
    rest: String,
}

#[derive(Template)]
#[template(path = "project.html")]
struct ProjectTemplate {
    page: Page,
    side: SideList,
    card: ProjectCard,
    link: String,
    paper: Option<String>,
    demo: Option<&'static str>,
    body: String,
    log: Vec<LogEntry>,
    /// Whether the log has a model to take apart, which needs its own script.
    has_model: bool,
    posts: Vec<PostRow>,
}

pub async fn handle_project(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> Response {
    let Ok(project) = state.project_repo.get_published(&slug) else {
        return handle_not_found().await;
    };
    let projects = state.project_repo.list_published().unwrap_or_default();
    let mut posts = state.blog_repo.list_published().unwrap_or_default();
    posts.retain(|post| post.tags.contains(&slug));

    let log: Vec<LogEntry> = library::updates(&slug)
        .unwrap_or_default()
        .into_iter()
        .map(|update| {
            let (intro, rest) = split_intro(&update.body);
            LogEntry {
                still: fs::read_to_string(format!("content/sketches/{}.svg", update.sketch)).ok(),
                intro: markdown_to_html(intro),
                rest: markdown_to_html(rest),
                update,
            }
        })
        .collect();

    render(&ProjectTemplate {
        page: Page::new(
            &project.title,
            &project.description,
            format!("/projects/{slug}"),
        )
        .with_preview(&slug),
        side: projects_side(&projects, Some(&format!("/projects/{slug}"))),
        card: ProjectCard::from(&project),
        link: project.link,
        paper: project.paper,
        demo: project.demo.and_then(|demo| state.demos.render(&demo)),
        body: markdown_to_html(&project.content),
        has_model: log.iter().any(|entry| entry.update.model.is_some()),
        log,
        posts: post_rows(&posts, &projects),
    })
    .into_response()
}

// ── Papers and reading ─────────────────────────────

/// The papers as side list rows.
fn paper_links(papers: &[Paper]) -> Vec<Child> {
    let link = |paper: &Paper| Child {
        href: format!("/papers/{}", paper.slug),
        title: paper.short_title.clone(),
        short_title: None,
    };
    papers.iter().map(link).collect()
}

fn papers_side(papers: &[Paper], current: Option<&str>) -> SideList {
    SideList::section(Section::Papers, paper_links(papers), current)
}

#[derive(Template)]
#[template(path = "papers.html")]
struct PapersTemplate {
    page: Page,
    side: SideList,
    papers: Vec<Paper>,
}

pub async fn handle_list_papers() -> Html<String> {
    let papers = library::papers().unwrap_or_default();
    render(&PapersTemplate {
        page: Page::new("Papers", "Research I have written.", "/papers"),
        side: papers_side(&papers, None),
        papers,
    })
}

#[derive(Template)]
#[template(path = "paper.html")]
struct PaperTemplate {
    page: Page,
    side: SideList,
    paper: Paper,
}

pub async fn handle_paper(Path(slug): Path<String>) -> Response {
    let mut papers = library::papers().unwrap_or_default();
    let side = papers_side(&papers, Some(&format!("/papers/{slug}")));
    let Some(at) = papers.iter().position(|paper| paper.slug == slug) else {
        return handle_not_found().await;
    };
    let paper = papers.swap_remove(at);
    render(&PaperTemplate {
        page: Page::new(&paper.title, &paper.summary, format!("/papers/{slug}"))
            .with_preview(&slug),
        side,
        paper,
    })
    .into_response()
}

#[derive(Template)]
#[template(path = "reading.html")]
struct ReadingTemplate {
    page: Page,
    side: SideList,
    papers: Vec<Reading>,
}

pub async fn handle_reading() -> Html<String> {
    render(&ReadingTemplate {
        page: Page::new("Reading", "Papers I have been reading.", "/reading"),
        side: SideList::section(Section::Reading, Vec::new(), None),
        papers: library::reading().unwrap_or_default(),
    })
}

// ── For search engines ─────────────────────────────

pub async fn handle_sitemap(State(state): State<Arc<AppState>>) -> Response {
    let xml = [(header::CONTENT_TYPE, "application/xml")];
    (xml, page::sitemap(&state)).into_response()
}

pub async fn handle_robots() -> String {
    format!("User-agent: *\nAllow: /\n\nSitemap: {SITE}/sitemap.xml\n")
}
