use application::{AccountsError, AccountsService};
use async_trait::async_trait;
use domain::UserId;

pub(crate) struct FakeAccounts;

#[async_trait]
impl AccountsService for FakeAccounts {
    async fn sign_up(&self, email: &str, _password: &str) -> Result<(), AccountsError> {
        if email == "taken@example.com" {
            Err(AccountsError::EmailTaken)
        } else {
            Ok(())
        }
    }

    async fn confirm(&self, token: &str) -> Result<(), AccountsError> {
        if token == "mail" {
            Ok(())
        } else {
            Err(AccountsError::InvalidToken)
        }
    }

    async fn log_in(&self, _email: &str, password: &str) -> Result<String, AccountsError> {
        if password == "correct horse" {
            Ok("good".to_owned())
        } else {
            Err(AccountsError::InvalidCredentials)
        }
    }

    async fn log_out(&self, _token: &str) -> Result<(), AccountsError> {
        Ok(())
    }

    async fn authenticate(&self, token: &str) -> Result<UserId, AccountsError> {
        if token == "good" {
            Ok(UserId(7))
        } else {
            Err(AccountsError::Unauthorized)
        }
    }

    async fn verify_credentials(
        &self,
        _email: &str,
        password: &str,
    ) -> Result<UserId, AccountsError> {
        if password == "correct horse" {
            Ok(UserId(7))
        } else {
            Err(AccountsError::InvalidCredentials)
        }
    }
}
