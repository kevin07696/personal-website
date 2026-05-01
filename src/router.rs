use std::sync::Arc;

use axum::Router;
use axum::routing::{delete, get, post};
use tower_http::services::ServeDir;

use crate::chat::{handle_prompt, handle_session_delete, handle_session_get};
use crate::handler::{
    AppState, handle_blogpost, handle_list_posts, handle_list_projects, handle_profile,
    handle_project,
};

pub fn create_app(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(handle_profile))
        .route("/blog/list", get(handle_list_posts))
        .route("/blog/{slug}", get(handle_blogpost))
        .route("/projects/list", get(handle_list_projects))
        .route("/projects/{slug}", get(handle_project))
        .route("/api/chat", post(handle_prompt))
        .route("/api/chat/sessions/{id}", get(handle_session_get))
        .route("/api/chat/sessions/{id}", delete(handle_session_delete))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state)
}
