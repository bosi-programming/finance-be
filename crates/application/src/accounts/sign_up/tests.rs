use crate::fakes::TestAccounts;
use crate::{AccountsError, AccountsService};

#[tokio::test]
async fn sign_up_stores_an_argon2_hash_and_never_the_password() {
    let test = TestAccounts::new();
    test.accounts
        .sign_up("Ana@Example.com ", "correct horse")
        .await
        .expect("sign up");

    let rows = test.users.rows.lock().expect("lock");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].email, "ana@example.com");
    assert!(rows[0].password_hash.starts_with("$argon2id$"));
    assert!(!rows[0].password_hash.contains("correct horse"));
    assert!(!rows[0].confirmed);
}

#[tokio::test]
async fn sign_up_sends_one_email_with_a_confirm_token() {
    let test = TestAccounts::new();
    test.accounts
        .sign_up("ana@example.com", "correct horse")
        .await
        .expect("sign up");

    let sent = test.email.sent.lock().expect("lock");
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "ana@example.com");
    assert!(sent[0].1.len() >= 32);
}

#[tokio::test]
async fn sign_up_with_a_taken_email_is_refused() {
    let test = TestAccounts::new();
    test.accounts
        .sign_up("ana@example.com", "correct horse")
        .await
        .expect("sign up");
    let again = test.accounts.sign_up("ANA@example.com", "other pass").await;
    assert_eq!(again, Err(AccountsError::EmailTaken));
}

#[tokio::test]
async fn sign_up_refuses_a_bad_email_or_a_short_password() {
    let test = TestAccounts::new();
    let bad_email = test.accounts.sign_up("not-an-email", "correct horse").await;
    assert_eq!(bad_email, Err(AccountsError::InvalidEmail));
    let short = test.accounts.sign_up("ana@example.com", "short").await;
    assert_eq!(short, Err(AccountsError::WeakPassword));
}
