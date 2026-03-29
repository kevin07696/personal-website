use std::sync::Arc;

use axum::Router;
use axum::routing::get;
use tower_http::services::ServeDir;

use crate::handler::{
    AppState, handle_blogpost, handle_list_posts, handle_list_projects, handle_profile,
    handle_project, handle_resume,
};

pub fn create_app(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(handle_profile))
        .route("/blog/{slug}", get(handle_blogpost))
        .route("/blog/list", get(handle_list_posts))
        .route("/projects/{slug}", get(handle_project))
        .route("/projects/list", get(handle_list_projects))
        .route("/resume", get(handle_resume))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state)
}
