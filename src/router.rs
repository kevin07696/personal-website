use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderValue, header};
use axum::middleware::{self, Next};
use axum::response::{Redirect, Response};
use axum::routing::get;
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{DefaultPredicate, NotForContentType, Predicate};
use tower_http::services::ServeDir;

use crate::assets;
use crate::handler::{
    AppState, handle_about, handle_blogpost, handle_home, handle_list_papers, handle_list_posts,
    handle_list_projects, handle_not_found, handle_paper, handle_project, handle_reading,
    handle_robots, handle_sitemap,
};

/// Say how long browsers may keep a response. Pages are checked every time, so
/// nobody gets last season's colors.
async fn set_cache(request: Request, next: Next) -> Response {
    let uri = request.uri();
    let is_file = uri.path().starts_with("/static/");
    let file_cache = assets::cache_control(uri.path(), uri.query());
    let mut response = next.run(request).await;
    let found = !response.status().is_client_error();
    let cache = if is_file && found {
        file_cache
    } else {
        "no-cache"
    };
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    response
}

/// Addresses people type or still have from before, and where they lead.
const SHORTCUTS: [(&str, &str); 9] = [
    ("/projects", "/projects/list"),
    ("/projects/", "/projects/list"),
    ("/blog", "/blog/list"),
    ("/blog/", "/blog/list"),
    ("/papers/", "/papers"),
    ("/about/", "/about"),
    ("/reading/", "/reading"),
    ("/resume", "/static/resume.pdf"),
    // Retired.
    ("/projects/ai-task-manager", "/projects/list"),
];

pub fn create_app(state: Arc<AppState>) -> Router {
    let mut app = Router::new()
        .route("/", get(handle_home))
        .route("/about", get(handle_about))
        .route("/papers", get(handle_list_papers))
        .route("/papers/{slug}", get(handle_paper))
        .route("/reading", get(handle_reading))
        .route("/sitemap.xml", get(handle_sitemap))
        .route("/robots.txt", get(handle_robots))
        .route("/blog/list", get(handle_list_posts))
        .route("/blog/{slug}", get(handle_blogpost))
        .route("/projects/list", get(handle_list_projects))
        .route("/projects/{slug}", get(handle_project));
    for (from, to) in SHORTCUTS {
        app = app.route(from, get(move || async move { Redirect::permanent(to) }));
    }

    // Video and PDF files are already compressed. Compressing them again wastes
    // CPU and drops the Accept-Ranges header that players need for seeking.
    let compression = CompressionLayer::new().compress_when(
        DefaultPredicate::new()
            .and(NotForContentType::const_new("video/"))
            .and(NotForContentType::const_new("application/pdf")),
    );

    state
        .demos
        .clone()
        .merge_routes(app)
        .nest_service("/static", ServeDir::new("static"))
        .fallback(handle_not_found)
        .layer(compression)
        .layer(middleware::from_fn(set_cache))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use super::*;
    use crate::adapter::{MarkdownBlogPostRepository, MarkdownProjectRepository};
    use crate::demos::DemoRegistry;
    use crate::page;

    /// The real site, with its real content.
    fn site() -> Arc<AppState> {
        Arc::new(AppState {
            blog_repo: Box::new(MarkdownBlogPostRepository::new("content/blog".into())),
            project_repo: Box::new(MarkdownProjectRepository::new("content/projects".into())),
            demos: Arc::new(DemoRegistry::new()),
        })
    }

    async fn get_page(app: &Router, path: &str) -> (StatusCode, String) {
        let request = Request::get(path).body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    /// Every address on this site that a page links to or loads.
    fn addresses(html: &str) -> impl Iterator<Item = &str> {
        [
            "href=\"/",
            "src=\"/",
            "data-full=\"/",
            "data-sketch=\"/",
            "data-zones=\"/",
        ]
        .into_iter()
        .flat_map(move |start| html.split(start).skip(1))
        .map(|rest| rest.split(['"', '#', '?']).next().unwrap())
        // Videos aren't in the repo. scripts/videos.sh checks those.
        .filter(|path| !path.starts_with("static/videos/"))
    }

    #[tokio::test]
    async fn every_page_works_and_links_only_to_things_that_exist() {
        let state = site();
        let app = create_app(state.clone());
        let mut found = BTreeSet::new();

        for (path, _) in page::all(&state) {
            let (status, html) = get_page(&app, &path).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            assert!(!html.contains("Template Error"), "{path}");
            assert!(html.contains("</html>"), "{path} is cut short");
            for tag in ["<title>", "name=\"description\"", "og:image\""] {
                assert_eq!(html.matches(tag).count(), 1, "{tag} in {path}");
            }
            assert!(
                !html.contains("name=\"description\" content=\"\""),
                "{path}"
            );
            found.extend(addresses(&html).map(|link| format!("/{link}")));
            let preview = html.split("og:image\" content=\"").nth(1).unwrap();
            let preview = preview.split('"').next().unwrap();
            found.insert(preview.strip_prefix(page::SITE).unwrap().to_string());
        }

        assert!(found.len() > 50, "only {} links found", found.len());
        for link in found {
            let (status, _) = get_page(&app, &link).await;
            assert_eq!(status, StatusCode::OK, "{link}");
        }
    }

    #[tokio::test]
    async fn browsers_keep_static_files_but_check_pages_again() {
        let app = create_app(site());
        let (day, year) = (
            "public, max-age=86400",
            "public, max-age=31536000, immutable",
        );
        let current = assets::url("site.css");
        for (path, cache) in [
            ("/", "no-cache"),
            ("/static/nope.css", "no-cache"),
            ("/static/site.css", day),
            ("/static/site.css?v=00000000", day),
            (current.as_str(), year),
            ("/static/fonts/hanken-grotesk.woff2", year),
        ] {
            let request = Request::get(path).body(Body::empty()).unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.headers()[header::CACHE_CONTROL], cache, "{path}");
        }
    }

    #[tokio::test]
    async fn unknown_pages_say_so() {
        let app = create_app(site());
        for path in ["/nope", "/blog/nope", "/projects/nope", "/papers/nope"] {
            let (status, html) = get_page(&app, path).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
            assert!(html.contains("Page not found"), "{path}");
        }
    }

    #[tokio::test]
    async fn shortcuts_lead_to_pages_that_exist() {
        let app = create_app(site());
        for (from, to) in SHORTCUTS {
            let request = Request::get(from).body(Body::empty()).unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT, "{from}");
            assert_eq!(response.headers()[header::LOCATION], to);
            assert_eq!(get_page(&app, to).await.0, StatusCode::OK, "{to}");
        }
    }

    #[tokio::test]
    async fn the_sitemap_lists_every_page() {
        let state = site();
        let (status, xml) = get_page(&create_app(state.clone()), "/sitemap.xml").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(xml.matches("<loc>").count(), page::all(&state).len());
        assert!(xml.contains("<loc>https://kevinlam.info/papers/soft-gripper</loc>"));
    }
}
