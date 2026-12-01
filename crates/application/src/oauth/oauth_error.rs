use thiserror::Error;

use crate::RepositoryError;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum OAuthError {
    #[error("unknown client")]
    InvalidClient,
    #[error("the redirect_uri is not allowed")]
    InvalidRedirectUri,
    #[error("only the S256 code_challenge_method is supported")]
    UnsupportedChallengeMethod,
    #[error("the code is invalid, expired or already used")]
    InvalidGrant,
    #[error("login required")]
    Unauthorized,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
