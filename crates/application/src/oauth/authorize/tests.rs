use domain::UserId;

use crate::fakes::TestOAuth;
use crate::{OAuthError, OAuthService};

#[tokio::test]
async fn a_redirect_uri_not_registered_is_refused() {
    let test = TestOAuth::new();
    let client_id = test.client_id().await;
    let mut request = TestOAuth::request(&client_id);
    request.redirect_uri = "http://127.0.0.1:3333/other".to_owned();
    assert_eq!(
        test.oauth.check_authorize(&request).await,
        Err(OAuthError::InvalidRedirectUri)
    );
    assert_eq!(
        test.oauth.authorize(&request, UserId(1)).await,
        Err(OAuthError::InvalidRedirectUri)
    );
}

#[tokio::test]
async fn an_unknown_client_is_refused() {
    let test = TestOAuth::new();
    assert_eq!(
        test.oauth
            .check_authorize(&TestOAuth::request("nope"))
            .await,
        Err(OAuthError::InvalidClient)
    );
}

#[tokio::test]
async fn only_s256_is_accepted() {
    let test = TestOAuth::new();
    let client_id = test.client_id().await;
    let mut request = TestOAuth::request(&client_id);
    request.code_challenge_method = "plain".to_owned();
    assert_eq!(
        test.oauth.check_authorize(&request).await,
        Err(OAuthError::UnsupportedChallengeMethod)
    );
}
