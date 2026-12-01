#[cfg(test)]
mod tests;

use domain::UserId;

use crate::accounts::{normalize_email, verify_password};
use crate::{Accounts, AccountsError};

pub(crate) async fn verify_credentials(
    accounts: &Accounts,
    email: &str,
    password: &str,
) -> Result<UserId, AccountsError> {
    let user = accounts
        .users
        .find_by_email(&normalize_email(email))
        .await?
        .filter(|user| verify_password(password, &user.password_hash))
        .ok_or(AccountsError::InvalidCredentials)?;
    if !user.confirmed {
        return Err(AccountsError::NotConfirmed);
    }
    Ok(user.id)
}
