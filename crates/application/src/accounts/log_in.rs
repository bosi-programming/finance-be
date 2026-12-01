#[cfg(test)]
mod tests;

use std::time::Duration;

use crate::accounts::{hash_token, new_token, normalize_email, verify_password};
use crate::{Accounts, AccountsError};

const SESSION_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60);

pub(crate) async fn log_in(
    accounts: &Accounts,
    email: &str,
    password: &str,
) -> Result<String, AccountsError> {
    let user = accounts
        .users
        .find_by_email(&normalize_email(email))
        .await?
        .filter(|user| verify_password(password, &user.password_hash))
        .ok_or(AccountsError::InvalidCredentials)?;
    if !user.confirmed {
        return Err(AccountsError::NotConfirmed);
    }
    let token = new_token();
    accounts
        .sessions
        .create(&hash_token(&token), user.id, SESSION_TTL)
        .await?;
    Ok(token)
}
