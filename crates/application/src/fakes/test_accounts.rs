use std::sync::Arc;

use crate::fakes::fake_email_tokens_repository::FakeEmailTokensRepository;
use crate::fakes::{FakeEmailSender, FakeSessionsRepository, FakeUsersRepository};
use crate::{Accounts, AccountsService};

pub(crate) struct TestAccounts {
    pub(crate) accounts: Accounts,
    pub(crate) users: Arc<FakeUsersRepository>,
    pub(crate) sessions: Arc<FakeSessionsRepository>,
    pub(crate) email: Arc<FakeEmailSender>,
}

impl TestAccounts {
    pub(crate) fn new() -> Self {
        let users = Arc::new(FakeUsersRepository::default());
        let sessions = Arc::new(FakeSessionsRepository::default());
        let email = Arc::new(FakeEmailSender::default());
        let accounts = Accounts::new(
            users.clone(),
            sessions.clone(),
            Arc::new(FakeEmailTokensRepository::default()),
            email.clone(),
        );
        Self {
            accounts,
            users,
            sessions,
            email,
        }
    }

    pub(crate) async fn confirmed(email: &str, password: &str) -> Self {
        let test = Self::new();
        test.accounts
            .sign_up(email, password)
            .await
            .expect("sign up");
        let token = test.email.sent.lock().expect("lock")[0].1.clone();
        test.accounts.confirm(&token).await.expect("confirm");
        test
    }
}
