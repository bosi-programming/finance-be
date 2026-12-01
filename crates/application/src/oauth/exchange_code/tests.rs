use domain::UserId;

use crate::fakes::{REDIRECT, TestOAuth, VERIFIER};
use crate::{OAuthError, OAuthService};

async fn issued_code(test: &TestOAuth) -> (String, String) {
    let client_id = test.client_id().await;
    let code = test
        .oauth
        .authorize(&TestOAuth::request(&client_id), UserId(7))
        .await
        .expect("code");
    (client_id, code)
}

#[tokio::test]
async fn the_right_verifier_gets_a_token_for_the_codes_user() {
    let test = TestOAuth::new();
    let (client_id, code) = issued_code(&test).await;
    let token = test
        .oauth
        .exchange_code(&client_id, &code, VERIFIER, REDIRECT)
        .await
        .expect("token");
    assert!(token.expires_in > 0);
    assert_eq!(
        test.oauth
            .authenticate_access_token(&token.access_token)
            .await,
        Ok(UserId(7))
    );
}

#[tokio::test]
async fn a_second_exchange_of_the_same_code_fails() {
    let test = TestOAuth::new();
    let (client_id, code) = issued_code(&test).await;
    test.oauth
        .exchange_code(&client_id, &code, VERIFIER, REDIRECT)
        .await
        .expect("first");
    assert_eq!(
        test.oauth
            .exchange_code(&client_id, &code, VERIFIER, REDIRECT)
            .await,
        Err(OAuthError::InvalidGrant)
    );
}

#[tokio::test]
async fn a_wrong_verifier_gets_no_token() {
    let test = TestOAuth::new();
    let (client_id, code) = issued_code(&test).await;
    assert_eq!(
        test.oauth
            .exchange_code(
                &client_id,
                &code,
                "wrong-verifier-wrong-verifier-wrong-verifier",
                REDIRECT
            )
            .await,
        Err(OAuthError::InvalidGrant)
    );
    assert!(test.repositories.tokens.lock().expect("lock").is_empty());
}

#[tokio::test]
async fn another_client_or_redirect_gets_no_token() {
    let test = TestOAuth::new();
    let (_client_id, code) = issued_code(&test).await;
    assert_eq!(
        test.oauth
            .exchange_code("someone-else", &code, VERIFIER, REDIRECT)
            .await,
        Err(OAuthError::InvalidGrant)
    );
    let (client_id, code) = issued_code(&test).await;
    assert_eq!(
        test.oauth
            .exchange_code(&client_id, &code, VERIFIER, "http://127.0.0.1:3333/x")
            .await,
        Err(OAuthError::InvalidGrant)
    );
}
