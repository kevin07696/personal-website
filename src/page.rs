//! What a page tells search engines and link previews, and the sitemap.

use std::path::Path;

use crate::domain::HasPublishStatus;
use crate::handler::AppState;
use crate::library;

pub const SITE: &str = "https://kevinlam.info";
const NAME: &str = "Kevin Lam";

/// The title, description and picture shown when someone shares the page.
pub struct Page {
    pub title: String,
    pub description: String,
    /// Where the page lives, e.g. `/papers`.
    pub path: String,
    /// A picture in `static/images/previews/`, 1200 by 630.
    pub preview: String,
}

impl Page {
    pub fn new(title: &str, description: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            title: if title == NAME {
                title.to_string()
            } else {
                format!("{title} | {NAME}")
            },
            description: description.into(),
            path: path.into(),
            preview: "home".to_string(),
        }
    }

    /// Use the picture for a project or paper, if it has one of its own.
    pub fn with_preview(mut self, slug: &str) -> Self {
        if Path::new(&format!("static/images/previews/{slug}.png")).is_file() {
            self.preview = slug.to_string();
        }
        self
    }

    pub fn url(&self) -> String {
        format!("{SITE}{}", self.path)
    }

    pub fn preview_url(&self) -> String {
        format!("{SITE}/static/images/previews/{}.png", self.preview)
    }
}

/// Every page on the site, with the day it last changed when that's known.
pub fn all(state: &AppState) -> Vec<(String, Option<String>)> {
    let mut pages: Vec<_> = [
        "/",
        "/about",
        "/projects/list",
        "/blog/list",
        "/papers",
        "/reading",
    ]
    .map(|path| (path.to_string(), None))
    .into();

    for project in state.project_repo.list_published().unwrap_or_default() {
        pages.push((format!("/projects/{}", project.slug), changed(&project)));
    }
    for post in state.blog_repo.list_published().unwrap_or_default() {
        pages.push((format!("/blog/{}", post.slug), changed(&post)));
    }
    for paper in library::papers().unwrap_or_default() {
        pages.push((format!("/papers/{}", paper.slug), None));
    }
    pages
}

fn changed(entry: &impl HasPublishStatus) -> Option<String> {
    let status = entry.status();
    let day = status.updated_at.unwrap_or_else(|| status.effective_date());
    Some(day.strftime("%Y-%m-%d").to_string())
}

/// The sitemap, which tells search engines what pages there are.
pub fn sitemap(state: &AppState) -> String {
    let urls: String = all(state)
        .into_iter()
        .map(|(path, changed)| {
            let changed = changed.map_or(String::new(), |day| format!("<lastmod>{day}</lastmod>"));
            format!("  <url><loc>{SITE}{path}</loc>{changed}</url>\n")
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{urls}</urlset>\n"
    )
}
