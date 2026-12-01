use crate::fakes::TestAccounts;
use crate::{AccountsError, AccountsService};

#[tokio::test]
async fn confirm_marks_the_user_and_the_token_works_once() {
    let test = TestAccounts::new();
    test.accounts
        .sign_up("ana@example.com", "correct horse")
        .await
        .expect("sign up");
    let token = test.email.sent.lock().expect("lock")[0].1.clone();

    test.accounts.confirm(&token).await.expect("confirm");
    assert!(test.users.rows.lock().expect("lock")[0].confirmed);
    assert_eq!(
        test.accounts.confirm(&token).await,
        Err(AccountsError::InvalidToken)
    );
}
