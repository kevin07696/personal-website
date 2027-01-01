use std::sync::Arc;

use axum::Router;
use axum::http::{HeaderValue, header};
use axum::routing::get;
use tower_http::compression::CompressionLayer;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeader;

use crate::handler::{
    AppState, handle_blogpost, handle_list_posts, handle_list_projects, handle_not_found,
    handle_profile, handle_project,
};

/// Static files keep the same URL when they change, so cache for a day
/// rather than indefinitely.
const STATIC_CACHE: HeaderValue = HeaderValue::from_static("public, max-age=86400");

pub fn create_app(state: Arc<AppState>) -> Router {
    let app = Router::new()
        .route("/", get(handle_profile))
        .route("/blog/list", get(handle_list_posts))
        .route("/blog/{slug}", get(handle_blogpost))
        .route("/projects/list", get(handle_list_projects))
        .route("/projects/{slug}", get(handle_project));

    let static_files =
        SetResponseHeader::if_not_present(ServeDir::new("static"), header::CACHE_CONTROL, STATIC_CACHE);

    state
        .demos
        .clone()
        .merge_routes(app)
        .nest_service("/static", static_files)
        .fallback(handle_not_found)
        .layer(CompressionLayer::new())
        .with_state(state)
}
