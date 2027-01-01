use std::sync::Arc;

use axum::Router;
use axum::http::{HeaderValue, header};
use axum::response::Redirect;
use axum::routing::get;
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{DefaultPredicate, NotForContentType, Predicate};
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeader;

use crate::handler::{
    AppState, handle_about, handle_blogpost, handle_home, handle_list_papers, handle_list_posts,
    handle_list_projects, handle_not_found, handle_paper, handle_project, handle_reading,
};

/// Static files keep the same URL when they change, so cache for a day
/// rather than indefinitely.
const STATIC_CACHE: HeaderValue = HeaderValue::from_static("public, max-age=86400");

pub fn create_app(state: Arc<AppState>) -> Router {
    let app = Router::new()
        .route("/", get(handle_home))
        .route("/about", get(handle_about))
        .route("/papers", get(handle_list_papers))
        .route("/papers/{slug}", get(handle_paper))
        .route("/reading", get(handle_reading))
        .route("/blog/list", get(handle_list_posts))
        .route("/blog/{slug}", get(handle_blogpost))
        .route("/projects/list", get(handle_list_projects))
        // Retired. People may still have the old link.
        .route(
            "/projects/ai-task-manager",
            get(|| async { Redirect::permanent("/projects/list") }),
        )
        .route("/projects/{slug}", get(handle_project));

    let static_files = SetResponseHeader::if_not_present(
        ServeDir::new("static"),
        header::CACHE_CONTROL,
        STATIC_CACHE,
    );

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
        .nest_service("/static", static_files)
        .fallback(handle_not_found)
        .layer(compression)
        .with_state(state)
}
