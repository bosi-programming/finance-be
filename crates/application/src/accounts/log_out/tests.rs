use crate::fakes::TestAccounts;
use crate::{AccountsError, AccountsService};

#[tokio::test]
async fn log_out_removes_the_session() {
    let test = TestAccounts::confirmed("ana@example.com", "correct horse").await;
    let token = test
        .accounts
        .log_in("ana@example.com", "correct horse")
        .await
        .expect("log in");

    test.accounts.log_out(&token).await.expect("log out");
    assert!(test.sessions.rows.lock().expect("lock").is_empty());
    assert_eq!(
        test.accounts.authenticate(&token).await,
        Err(AccountsError::Unauthorized)
    );
}
