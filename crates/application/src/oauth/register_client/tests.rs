use crate::fakes::{REDIRECT, TestOAuth};
use crate::{OAuthError, OAuthService};

#[tokio::test]
async fn register_stores_the_client_with_its_redirect_uris() {
    let test = TestOAuth::new();
    let client = test
        .oauth
        .register_client(vec![REDIRECT.to_owned()])
        .await
        .expect("register");
    assert!(client.client_id.len() >= 32);
    assert_eq!(client.redirect_uris, vec![REDIRECT.to_owned()]);
    assert!(
        test.repositories
            .clients
            .lock()
            .expect("lock")
            .contains_key(&client.client_id)
    );
}

#[tokio::test]
async fn register_refuses_no_uri_and_a_plain_http_host() {
    let test = TestOAuth::new();
    assert!(matches!(
        test.oauth.register_client(vec![]).await,
        Err(OAuthError::InvalidRedirectUri)
    ));
    assert!(matches!(
        test.oauth
            .register_client(vec!["http://evil.example.com/cb".to_owned()])
            .await,
        Err(OAuthError::InvalidRedirectUri)
    ));
    assert!(
        test.oauth
            .register_client(vec!["https://claude.ai/api/mcp/auth_callback".to_owned()])
            .await
            .is_ok()
    );
    assert!(
        test.oauth
            .register_client(vec!["http://localhost:6274/oauth/callback".to_owned()])
            .await
            .is_ok()
    );
}
