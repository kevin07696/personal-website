use std::sync::Arc;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("already exists: {0}")]
    AlreadyExists(String),
    #[error("IO error: {0}")]
    InOut(#[from] std::io::Error),
}

pub trait PublishedReader<S, L>: Send + Sync {
    fn list_published(
        &self,
        page: u16,
        size: u16,
        tag: Option<&str>,
    ) -> Result<Vec<L>, RepositoryError>;
    fn get_published(&self, slug: &str) -> Result<S, RepositoryError>;

    /// The sorted, deduplicated set of tags across all published entries,
    /// for the list-view filter bar. Cached after first computation since
    /// content is immutable for the life of the process.
    fn tags(&self) -> Arc<Vec<String>>;
}

pub trait ContentWriter: Send + Sync {
    fn create(&self, slug: &str) -> Result<(), RepositoryError>;
    fn update_status(&self, slug: &str) -> Result<(), RepositoryError>;
}
