use std::sync::Arc;

use axum::Router;
use axum::routing::get;
use tower_http::services::ServeDir;

use crate::demos::DemoRegistry;
use crate::handler::{
    AppState, handle_blogpost, handle_list_posts, handle_list_projects, handle_profile,
    handle_project,
};

pub fn create_app(state: Arc<AppState>, registry: &DemoRegistry) -> Router {
    let app = Router::new()
        .route("/", get(handle_profile))
        .route("/blog/list", get(handle_list_posts))
        .route("/blog/{slug}", get(handle_blogpost))
        .route("/projects/list", get(handle_list_projects))
        .route("/projects/{slug}", get(handle_project));

    registry
        .merge_routes(app)
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state)
}
