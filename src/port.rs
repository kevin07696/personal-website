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

pub trait PubishedRepository<S, L>: Send + Sync {
    fn list_published(&self, page: u16, size: u16) -> Result<Vec<L>, RepositoryError>;
    fn get_published(&self, slug: &str) -> Result<S, RepositoryError>;
    fn update_status(&self, slug: &str) -> Result<(), RepositoryError>;
    fn create(&self, slug: &str) -> Result<(), RepositoryError>;
}
