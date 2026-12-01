use thiserror::Error;

use crate::{EmailError, RepositoryError};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AccountsError {
    #[error("the email is not valid")]
    InvalidEmail,
    #[error("the password must have at least 8 characters")]
    WeakPassword,
    #[error("the email is already taken")]
    EmailTaken,
    #[error("wrong email or password")]
    InvalidCredentials,
    #[error("the email is not confirmed")]
    NotConfirmed,
    #[error("the token is not valid")]
    InvalidToken,
    #[error("login required")]
    Unauthorized,
    #[error("password hashing failed")]
    Hashing,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error(transparent)]
    Email(#[from] EmailError),
}
