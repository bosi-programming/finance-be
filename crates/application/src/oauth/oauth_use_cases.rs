use std::sync::Arc;

use async_trait::async_trait;
use domain::UserId;

use crate::oauth::{
    authenticate_access_token, authorize, check_authorize, exchange_code, register_client,
};
use crate::{
    AccessToken, AccessTokensRepository, AuthCodesRepository, AuthorizeRequest, OAuthClient,
    OAuthClientsRepository, OAuthError, OAuthService,
};

pub struct OAuth {
    pub(crate) clients: Arc<dyn OAuthClientsRepository>,
    pub(crate) codes: Arc<dyn AuthCodesRepository>,
    pub(crate) tokens: Arc<dyn AccessTokensRepository>,
}

impl OAuth {
    pub fn new(
        clients: Arc<dyn OAuthClientsRepository>,
        codes: Arc<dyn AuthCodesRepository>,
        tokens: Arc<dyn AccessTokensRepository>,
    ) -> Self {
        Self {
            clients,
            codes,
            tokens,
        }
    }
}

#[async_trait]
impl OAuthService for OAuth {
    async fn register_client(&self, redirect_uris: Vec<String>) -> Result<OAuthClient, OAuthError> {
        register_client(self, redirect_uris).await
    }

    async fn check_authorize(&self, request: &AuthorizeRequest) -> Result<(), OAuthError> {
        check_authorize(self, request).await
    }

    async fn authorize(
        &self,
        request: &AuthorizeRequest,
        user_id: UserId,
    ) -> Result<String, OAuthError> {
        authorize(self, request, user_id).await
    }

    async fn exchange_code(
        &self,
        client_id: &str,
        code: &str,
        code_verifier: &str,
        redirect_uri: &str,
    ) -> Result<AccessToken, OAuthError> {
        exchange_code(self, client_id, code, code_verifier, redirect_uri).await
    }

    async fn authenticate_access_token(&self, token: &str) -> Result<UserId, OAuthError> {
        authenticate_access_token(self, token).await
    }
}
