use crate::fakes::TestOAuth;
use crate::{OAuthError, OAuthService};

#[tokio::test]
async fn an_unknown_token_is_unauthorized() {
    let test = TestOAuth::new();
    assert_eq!(
        test.oauth.authenticate_access_token("nope").await,
        Err(OAuthError::Unauthorized)
    );
}
