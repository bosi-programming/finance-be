use crate::fakes::TestAccounts;
use crate::{AccountsError, AccountsService};

#[tokio::test]
async fn log_in_gives_a_session_token_that_authenticates() {
    let test = TestAccounts::confirmed("ana@example.com", "correct horse").await;
    let token = test
        .accounts
        .log_in("Ana@example.com", "correct horse")
        .await
        .expect("log in");
    let user = test.accounts.authenticate(&token).await.expect("auth");
    assert_eq!(user, test.users.rows.lock().expect("lock")[0].id);
    assert!(
        !test
            .sessions
            .rows
            .lock()
            .expect("lock")
            .contains_key(&token)
    );
}

#[tokio::test]
async fn log_in_with_a_wrong_password_is_refused() {
    let test = TestAccounts::confirmed("ana@example.com", "correct horse").await;
    let result = test.accounts.log_in("ana@example.com", "wrong horse").await;
    assert_eq!(result, Err(AccountsError::InvalidCredentials));
    let unknown = test
        .accounts
        .log_in("bob@example.com", "correct horse")
        .await;
    assert_eq!(unknown, Err(AccountsError::InvalidCredentials));
}

#[tokio::test]
async fn log_in_before_confirming_is_refused() {
    let test = TestAccounts::new();
    test.accounts
        .sign_up("ana@example.com", "correct horse")
        .await
        .expect("sign up");
    let result = test
        .accounts
        .log_in("ana@example.com", "correct horse")
        .await;
    assert_eq!(result, Err(AccountsError::NotConfirmed));
}
