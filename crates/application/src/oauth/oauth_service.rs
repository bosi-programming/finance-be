use async_trait::async_trait;
use domain::UserId;

use crate::{AccessToken, AuthorizeRequest, OAuthClient, OAuthError};

#[async_trait]
pub trait OAuthService: Send + Sync {
    async fn register_client(&self, redirect_uris: Vec<String>) -> Result<OAuthClient, OAuthError>;
    async fn check_authorize(&self, request: &AuthorizeRequest) -> Result<(), OAuthError>;
    async fn authorize(
        &self,
        request: &AuthorizeRequest,
        user_id: UserId,
    ) -> Result<String, OAuthError>;
    async fn exchange_code(
        &self,
        client_id: &str,
        code: &str,
        code_verifier: &str,
        redirect_uri: &str,
    ) -> Result<AccessToken, OAuthError>;
    async fn authenticate_access_token(&self, token: &str) -> Result<UserId, OAuthError>;
}
