use std::sync::Arc;

use application::{
    AccessToken, AccountsError, AccountsService, AppStateError, AppStatesService, AuthorizeRequest,
    OAuthClient, OAuthError, OAuthService, StoredAppState,
};
use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use domain::{AppState, UserId};
use finance_http::{ApiState, OPEN_ROUTES, mounted_routes, router};
use tower::ServiceExt;

struct RefuseEveryToken;

#[async_trait]
impl AccountsService for RefuseEveryToken {
    async fn sign_up(&self, _: &str, _: &str) -> Result<(), AccountsError> {
        Ok(())
    }
    async fn confirm(&self, _: &str) -> Result<(), AccountsError> {
        Ok(())
    }
    async fn log_in(&self, _: &str, _: &str) -> Result<String, AccountsError> {
        Ok("token".to_owned())
    }
    async fn log_out(&self, _: &str) -> Result<(), AccountsError> {
        Ok(())
    }
    async fn authenticate(&self, _: &str) -> Result<UserId, AccountsError> {
        Err(AccountsError::Unauthorized)
    }
    async fn verify_credentials(&self, _: &str, _: &str) -> Result<UserId, AccountsError> {
        Err(AccountsError::InvalidCredentials)
    }
}

struct NoOAuth;

#[async_trait]
impl OAuthService for NoOAuth {
    async fn register_client(&self, _: Vec<String>) -> Result<OAuthClient, OAuthError> {
        Err(OAuthError::InvalidRedirectUri)
    }
    async fn check_authorize(&self, _: &AuthorizeRequest) -> Result<(), OAuthError> {
        Err(OAuthError::InvalidClient)
    }
    async fn authorize(&self, _: &AuthorizeRequest, _: UserId) -> Result<String, OAuthError> {
        Err(OAuthError::InvalidClient)
    }
    async fn exchange_code(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<AccessToken, OAuthError> {
        Err(OAuthError::InvalidGrant)
    }
    async fn authenticate_access_token(&self, _: &str) -> Result<UserId, OAuthError> {
        Err(OAuthError::Unauthorized)
    }
}

struct NoAppStates;

#[async_trait]
impl AppStatesService for NoAppStates {
    async fn get(&self, _: UserId) -> Result<StoredAppState, AppStateError> {
        Err(AppStateError::NotFound)
    }
    async fn save(&self, _: UserId, _: AppState) -> Result<StoredAppState, AppStateError> {
        Err(AppStateError::NotFound)
    }
}

#[tokio::test]
async fn every_route_outside_the_allowlist_requires_login() {
    let routes = mounted_routes();
    assert!(!routes.is_empty());
    for open in OPEN_ROUTES {
        assert!(
            routes.contains(open),
            "allowlisted route {} {} is not mounted",
            open.0,
            open.1
        );
    }

    for (method, path) in routes {
        if OPEN_ROUTES.contains(&(method, path)) {
            continue;
        }
        for authorization in [None, Some("Bearer expired")] {
            let app = router(ApiState::new(
                Arc::new(RefuseEveryToken),
                Arc::new(NoAppStates),
                Arc::new(NoOAuth),
                "https://api.test",
            ));
            let mut request = Request::builder().method(method).uri(path);
            if let Some(value) = authorization {
                request = request.header("authorization", value);
            }
            let response = app
                .oneshot(request.body(Body::empty()).expect("request"))
                .await
                .expect("response");
            assert_eq!(
                response.status(),
                StatusCode::UNAUTHORIZED,
                "{method} {path} with {authorization:?} does not require AuthUser"
            );
        }
    }
}
