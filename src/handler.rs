use std::path::PathBuf;
use std::sync::Arc;

use askama::Template;
use axum::extract::{Path, Query, State};
use axum::response::Html;
use serde::Deserialize;

use crate::adapter::{MarkdownBlogPostRepository, MarkdownProjectRepository};
use crate::domain::{BlogPost, PostSummary, Project};
use crate::port::PubishedRepository;
use crate::service::markdown_to_html;

//todo: error handling

// Template struct — askama compiles this at build time
#[derive(Template)]
#[template(path = "blog_post.html")]
struct BlogPostTemplate {
    title: String,
    content: String, // already HTML
    image_url: Option<String>,
    tags: Vec<String>,
}

pub async fn handle_blogpost(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> Html<String> {
    let post = match state.blog_repo.get_published(&slug) {
        Ok(post) => post,
        Err(_) => return Html("<h1>404 - Not Found</h1>".to_string()),
    };

    render(&BlogPostTemplate {
        title: post.title,
        content: markdown_to_html(&post.content),
        image_url: post.image_url,
        tags: post.tags,
    })
}

#[derive(Template)]
#[template(path = "blog_list.html")]
pub struct ListPostTemplate {
    posts: Vec<PostSummary>,
    pagination: Pagination,
}

// Query params for pagination
#[derive(Deserialize)]
pub struct Pagination {
    page: u16,
    size: u16,
}

pub async fn handle_list_posts(
    State(state): State<Arc<AppState>>,
    Query(params): Query<Pagination>,
) -> Html<String> {
    let posts = match state.blog_repo.list_published(params.page, params.size) {
        Ok(posts) => posts,
        Err(e) => return Html(format!("<h1>500 - Error loading posts</h1><p>{e:?}</p>")),
    };

    render(&ListPostTemplate {
        posts: posts,
        pagination: params,
    })
}

// Shared app state — holds your repos
pub struct AppState {
    pub blog_repo: Box<dyn PubishedRepository<BlogPost, PostSummary>>,
    pub project_repo: Box<dyn PubishedRepository<Project, Project>>,
}

fn render<T: Template>(template: &T) -> Html<String> {
    Html(
        template
            .render()
            .unwrap_or_else(|err| format!("<h1>500 - Template Error</h1><p>{err}</p>")),
    )
}

#[derive(Template)]
#[template(path = "project.html")]
struct ProjectTemplate {
    title: String,
    description: String,
    link: String,
    image_url: Option<String>,
}

pub async fn handle_project(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> Html<String> {
    let project = match state.project_repo.get_published(&slug) {
        Ok(project) => project,
        Err(_) => return Html("<h1>404 - Not Found</h1>".to_string()),
    };

    render(&ProjectTemplate {
        title: project.title,
        description: project.description,
        link: project.link,
        image_url: project.image_url,
    })
}

#[derive(Template)]
#[template(path = "project_list.html")]
pub struct ListProjectTemplate {
    projects: Vec<Project>,
    pagination: Pagination,
}

pub async fn handle_list_projects(
    State(state): State<Arc<AppState>>,
    Query(params): Query<Pagination>,
) -> Html<String> {
    let projects = match state.project_repo.list_published(params.page, params.size) {
        Ok(projects) => projects,
        Err(e) => return Html(format!("<h1>500 - Error loading projects</h1><p>{e:?}</p>")),
    };

    render(&ListProjectTemplate {
        projects,
        pagination: params,
    })
}

#[derive(Template)]
#[template(path = "profile.html")]
struct ProfileTemplate;

pub async fn handle_profile() -> Html<String> {
    render(&ProfileTemplate)
}

#[derive(Template)]
#[template(path = "resume.html")]
struct ResumeTemplate;

pub async fn handle_resume() -> Html<String> {
    render(&ResumeTemplate)
}

pub fn handle_create_blogpost(slug: &str) {
    let repo = MarkdownBlogPostRepository::new(PathBuf::from("content/blog"));
    match repo.create(slug) {
        Ok(()) => println!("Created blog post: content/blog/*_{slug}.md"),
        Err(e) => eprintln!("Error: {e}"),
    }
}

pub fn handle_create_project(slug: &str) {
    let repo = MarkdownProjectRepository::new(PathBuf::from("content/projects"));
    match repo.create(slug) {
        Ok(()) => println!("Created project: content/projects/*_{slug}.md"),
        Err(e) => eprintln!("Error: {e}"),
    }
}

pub fn handle_update_blogpost_status(slug: &str) {
    let repo = MarkdownBlogPostRepository::new(PathBuf::from("content/blog"));
    match repo.update_status(slug) {
        Ok(()) => println!("Updated blogpost status: content/blog/*_{slug}.md"),
        Err(e) => eprintln!("Error: {e}"),
    }
}

pub fn handle_update_project_status(slug: &str) {
    let repo = MarkdownProjectRepository::new(PathBuf::from("content/projects"));
    match repo.update_status(slug) {
        Ok(()) => println!("Update project status: content/projects/*_{slug}.md"),
        Err(e) => eprintln!("Error: {e}"),
    }
}
