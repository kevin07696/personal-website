use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;

use crate::handler::AppState;

pub mod rag_chat;

pub trait Demo: Send + Sync {
    fn slug(&self) -> &'static str;
    fn render(&self) -> &'static str;
    fn routes(&self) -> Router<Arc<AppState>>;
}

pub struct DemoRegistry {
    demos: HashMap<&'static str, Arc<dyn Demo>>,
}

impl DemoRegistry {
    pub fn new() -> Self {
        let mut demos: HashMap<&'static str, Arc<dyn Demo>> = HashMap::new();
        let rag = Arc::new(rag_chat::RagChat);
        demos.insert(rag.slug(), rag);
        Self { demos }
    }

    pub fn render(&self, slug: &str) -> Option<&'static str> {
        self.demos.get(slug).map(|d| d.render())
    }

    pub fn merge_routes(&self, mut router: Router<Arc<AppState>>) -> Router<Arc<AppState>> {
        for demo in self.demos.values() {
            router = router.merge(demo.routes());
        }
        router
    }
}
