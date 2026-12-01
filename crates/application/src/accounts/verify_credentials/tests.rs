use crate::fakes::TestAccounts;
use crate::{AccountsError, AccountsService};

#[tokio::test]
async fn verify_credentials_returns_the_user_without_a_session() {
    let test = TestAccounts::confirmed("ana@example.com", "correct horse").await;
    let user = test
        .accounts
        .verify_credentials("ana@example.com", "correct horse")
        .await
        .expect("user");
    assert_eq!(user, test.users.rows.lock().expect("lock")[0].id);
    assert!(test.sessions.rows.lock().expect("lock").is_empty());
}

#[tokio::test]
async fn verify_credentials_refuses_a_wrong_password_and_an_unconfirmed_account() {
    let test = TestAccounts::confirmed("ana@example.com", "correct horse").await;
    assert_eq!(
        test.accounts
            .verify_credentials("ana@example.com", "wrong horse")
            .await,
        Err(AccountsError::InvalidCredentials)
    );
    let fresh = TestAccounts::new();
    fresh
        .accounts
        .sign_up("bob@example.com", "correct horse")
        .await
        .expect("sign up");
    assert_eq!(
        fresh
            .accounts
            .verify_credentials("bob@example.com", "correct horse")
            .await,
        Err(AccountsError::NotConfirmed)
    );
}
