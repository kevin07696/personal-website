use std::sync::Arc;

use axum::Router;
use axum::routing::get;

use super::{Demo, DemoLayout};
use crate::handler::AppState;

mod handler;

pub struct TaskManager;

impl Demo for TaskManager {
    fn slug(&self) -> &'static str {
        "task-manager"
    }

    fn render(&self) -> &'static str {
        include_str!("component.html")
    }

    fn maintenance_html(&self) -> &'static str {
        include_str!("maintenance.html")
    }

    fn is_in_maintenance(&self) -> bool {
        std::env::var("DEMO_TASK_MANAGER_MAINTENANCE")
            .map(|v| v == "1")
            .unwrap_or(false)
    }

    fn layout(&self) -> DemoLayout {
        DemoLayout::FullViewport
    }

    fn routes(&self) -> Router<Arc<AppState>> {
        Router::new()
            .route("/demos/task-manager/view", get(handler::handle_view))
            .route("/demos/task-manager/{*rest}", get(handler::handle_rest))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    // Serializes env-var-mutating tests; set_var/remove_var are unsafe in
    // Rust 2024 because concurrent reads from other threads are UB.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn slug_is_task_manager() {
        assert_eq!(TaskManager.slug(), "task-manager");
    }

    #[test]
    fn layout_is_full_viewport() {
        assert_eq!(TaskManager.layout(), DemoLayout::FullViewport);
    }

    #[test]
    fn maintenance_off_by_default() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::remove_var("DEMO_TASK_MANAGER_MAINTENANCE");
        }
        assert!(!TaskManager.is_in_maintenance());
    }

    #[test]
    fn maintenance_on_when_env_var_is_one() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("DEMO_TASK_MANAGER_MAINTENANCE", "1");
        }
        let result = TaskManager.is_in_maintenance();
        unsafe {
            std::env::remove_var("DEMO_TASK_MANAGER_MAINTENANCE");
        }
        assert!(result);
    }

    #[test]
    fn maintenance_off_when_env_var_is_anything_else() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("DEMO_TASK_MANAGER_MAINTENANCE", "true");
        }
        let result = TaskManager.is_in_maintenance();
        unsafe {
            std::env::remove_var("DEMO_TASK_MANAGER_MAINTENANCE");
        }
        assert!(!result);
    }

    #[test]
    fn maintenance_html_is_loaded() {
        let html = TaskManager.maintenance_html();
        assert!(html.contains("tm-demo--maintenance"));
        assert!(html.contains("maintenance"));
    }
}
