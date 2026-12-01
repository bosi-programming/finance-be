#[cfg(test)]
mod tests;

use application::{AccountsError, OAuthError};
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use domain::UserId;

use crate::auth::bearer_token;
use crate::{ApiError, ApiState};

const RESOURCE_METADATA: &str = "/.well-known/oauth-protected-resource";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthUser {
    pub user_id: UserId,
}

impl FromRequestParts<ApiState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &ApiState) -> Result<Self, ApiError> {
        let refused = || ApiError::login_required(&state.url(RESOURCE_METADATA));
        let token = bearer_token(&parts.headers).ok_or_else(refused)?;
        let user_id = match state.accounts.authenticate(token).await {
            Ok(user_id) => user_id,
            Err(AccountsError::Unauthorized) => {
                match state.oauth.authenticate_access_token(token).await {
                    Ok(user_id) => user_id,
                    Err(OAuthError::Unauthorized) => return Err(refused()),
                    Err(error) => return Err(error.into()),
                }
            }
            Err(error) => return Err(error.into()),
        };
        Ok(Self { user_id })
    }
}
