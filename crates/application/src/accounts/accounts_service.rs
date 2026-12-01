use async_trait::async_trait;
use domain::UserId;

use crate::AccountsError;

#[async_trait]
pub trait AccountsService: Send + Sync {
    async fn sign_up(&self, email: &str, password: &str) -> Result<(), AccountsError>;
    async fn confirm(&self, token: &str) -> Result<(), AccountsError>;
    async fn log_in(&self, email: &str, password: &str) -> Result<String, AccountsError>;
    async fn log_out(&self, token: &str) -> Result<(), AccountsError>;
    async fn authenticate(&self, token: &str) -> Result<UserId, AccountsError>;
    async fn verify_credentials(
        &self,
        email: &str,
        password: &str,
    ) -> Result<UserId, AccountsError>;
}
