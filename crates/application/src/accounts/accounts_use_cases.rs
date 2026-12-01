use std::sync::Arc;

use async_trait::async_trait;
use domain::UserId;

use crate::accounts::{authenticate, confirm, log_in, log_out, sign_up, verify_credentials};
use crate::{
    AccountsError, AccountsService, EmailSender, EmailTokensRepository, SessionsRepository,
    UsersRepository,
};

pub struct Accounts {
    pub(crate) users: Arc<dyn UsersRepository>,
    pub(crate) sessions: Arc<dyn SessionsRepository>,
    pub(crate) email_tokens: Arc<dyn EmailTokensRepository>,
    pub(crate) email_sender: Arc<dyn EmailSender>,
}

impl Accounts {
    pub fn new(
        users: Arc<dyn UsersRepository>,
        sessions: Arc<dyn SessionsRepository>,
        email_tokens: Arc<dyn EmailTokensRepository>,
        email_sender: Arc<dyn EmailSender>,
    ) -> Self {
        Self {
            users,
            sessions,
            email_tokens,
            email_sender,
        }
    }
}

#[async_trait]
impl AccountsService for Accounts {
    async fn sign_up(&self, email: &str, password: &str) -> Result<(), AccountsError> {
        sign_up(self, email, password).await
    }

    async fn confirm(&self, token: &str) -> Result<(), AccountsError> {
        confirm(self, token).await
    }

    async fn log_in(&self, email: &str, password: &str) -> Result<String, AccountsError> {
        log_in(self, email, password).await
    }

    async fn log_out(&self, token: &str) -> Result<(), AccountsError> {
        log_out(self, token).await
    }

    async fn authenticate(&self, token: &str) -> Result<UserId, AccountsError> {
        authenticate(self, token).await
    }

    async fn verify_credentials(
        &self,
        email: &str,
        password: &str,
    ) -> Result<UserId, AccountsError> {
        verify_credentials(self, email, password).await
    }
}
