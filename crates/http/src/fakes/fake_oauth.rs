use application::{AccessToken, AuthorizeRequest, OAuthClient, OAuthError, OAuthService};
use async_trait::async_trait;
use domain::UserId;

pub(crate) struct FakeOAuth;

#[async_trait]
impl OAuthService for FakeOAuth {
    async fn register_client(&self, redirect_uris: Vec<String>) -> Result<OAuthClient, OAuthError> {
        Ok(OAuthClient {
            client_id: "client-1".to_owned(),
            redirect_uris,
        })
    }

    async fn check_authorize(&self, request: &AuthorizeRequest) -> Result<(), OAuthError> {
        if request.client_id == "client-1" {
            Ok(())
        } else {
            Err(OAuthError::InvalidClient)
        }
    }

    async fn authorize(
        &self,
        request: &AuthorizeRequest,
        _user_id: UserId,
    ) -> Result<String, OAuthError> {
        self.check_authorize(request).await?;
        Ok("code-1".to_owned())
    }

    async fn exchange_code(
        &self,
        _client_id: &str,
        code: &str,
        _code_verifier: &str,
        _redirect_uri: &str,
    ) -> Result<AccessToken, OAuthError> {
        if code == "code-1" {
            Ok(AccessToken {
                access_token: "access".to_owned(),
                expires_in: 60,
            })
        } else {
            Err(OAuthError::InvalidGrant)
        }
    }

    async fn authenticate_access_token(&self, token: &str) -> Result<UserId, OAuthError> {
        if token == "access" {
            Ok(UserId(9))
        } else {
            Err(OAuthError::Unauthorized)
        }
    }
}
