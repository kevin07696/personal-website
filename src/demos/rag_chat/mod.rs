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

    fn maintenance_html(&self) -> &'static str {
        include_str!("maintenance.html")
    }

    fn is_in_maintenance(&self) -> bool {
        std::env::var("DEMO_RAG_CHAT_MAINTENANCE")
            .map(|v| v == "1")
            .unwrap_or(false)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demos::Demo;
    use std::sync::Mutex;

    // Serializes env-var-mutating tests in this module so they don't race.
    // `cargo test` runs tests in parallel within a single process, and
    // `set_var`/`remove_var` are `unsafe` in Rust 2024 because concurrent
    // reads from other threads are UB. Holding this lock across the env
    // mutation and the subsequent read keeps these tests sound.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn maintenance_off_by_default() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::remove_var("DEMO_RAG_CHAT_MAINTENANCE");
        }
        let chat = RagChat;
        assert!(!chat.is_in_maintenance());
    }

    #[test]
    fn maintenance_on_when_env_var_is_one() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("DEMO_RAG_CHAT_MAINTENANCE", "1");
        }
        let chat = RagChat;
        let result = chat.is_in_maintenance();
        unsafe {
            std::env::remove_var("DEMO_RAG_CHAT_MAINTENANCE");
        }
        assert!(result);
    }

    #[test]
    fn maintenance_off_when_env_var_is_anything_else() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("DEMO_RAG_CHAT_MAINTENANCE", "0");
        }
        let chat = RagChat;
        let result_zero = chat.is_in_maintenance();
        unsafe {
            std::env::set_var("DEMO_RAG_CHAT_MAINTENANCE", "true");
        }
        let result_true = chat.is_in_maintenance();
        unsafe {
            std::env::remove_var("DEMO_RAG_CHAT_MAINTENANCE");
        }
        assert!(!result_zero);
        assert!(!result_true);
    }

    #[test]
    fn maintenance_html_is_loaded() {
        let chat = RagChat;
        let html = chat.maintenance_html();
        assert!(html.contains("rag-chat--maintenance"));
        assert!(html.contains("maintenance"));
    }
}
