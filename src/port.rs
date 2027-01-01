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
    /// Every published entry, newest first.
    fn list_published(&self) -> Result<Vec<L>, RepositoryError>;
    fn get_published(&self, slug: &str) -> Result<S, RepositoryError>;
}

pub trait ContentWriter: Send + Sync {
    fn create(&self, slug: &str) -> Result<(), RepositoryError>;
    fn update_status(&self, slug: &str) -> Result<(), RepositoryError>;
}
