#[cfg(test)]
mod tests;
mod utils;

use crate::accounts::{hash_password, hash_token, new_token, normalize_email};
use crate::{Accounts, AccountsError, RepositoryError};

use utils::{EMAIL_TOKEN_TTL, is_valid_email, is_valid_password};

pub(crate) async fn sign_up(
    accounts: &Accounts,
    email: &str,
    password: &str,
) -> Result<(), AccountsError> {
    let email = normalize_email(email);
    if !is_valid_email(&email) {
        return Err(AccountsError::InvalidEmail);
    }
    if !is_valid_password(password) {
        return Err(AccountsError::WeakPassword);
    }
    let password_hash = hash_password(password)?;
    let user_id = accounts
        .users
        .create(&email, &password_hash)
        .await
        .map_err(|error| match error {
            RepositoryError::Conflict => AccountsError::EmailTaken,
            other => AccountsError::Repository(other),
        })?;
    let token = new_token();
    accounts
        .email_tokens
        .create(&hash_token(&token), user_id, EMAIL_TOKEN_TTL)
        .await?;
    accounts
        .email_sender
        .send_confirmation(&email, &token)
        .await?;
    Ok(())
}
