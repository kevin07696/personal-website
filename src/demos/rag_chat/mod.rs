use std::sync::Arc;

use axum::Router;
use axum::routing::{delete, get, post};

use super::Demo;
use crate::handler::AppState;

mod handler;

pub struct RagChat;

impl Demo for RagChat {
    fn slug(&self) -> &'static str {
        "rag-chat"
    }

    fn render(&self) -> &'static str {
        include_str!("component.html")
    }

    fn routes(&self) -> Router<Arc<AppState>> {
        Router::new()
            .route("/api/chat", post(handler::handle_prompt))
            .route("/api/chat/sessions/{id}", get(handler::handle_session_get))
            .route(
                "/api/chat/sessions/{id}",
                delete(handler::handle_session_delete),
            )
    }
}
