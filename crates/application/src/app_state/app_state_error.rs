use thiserror::Error;

use crate::RepositoryError;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AppStateError {
    #[error("no saved state yet")]
    NotFound,
    #[error("the state is not valid: {0}")]
    Invalid(String),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
