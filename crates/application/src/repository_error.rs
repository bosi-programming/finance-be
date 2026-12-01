use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RepositoryError {
    #[error("the row already exists")]
    Conflict,
    #[error("storage failed: {0}")]
    Storage(String),
}
