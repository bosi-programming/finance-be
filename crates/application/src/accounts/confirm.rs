#[cfg(test)]
mod tests;

use crate::accounts::hash_token;
use crate::{Accounts, AccountsError};

pub(crate) async fn confirm(accounts: &Accounts, token: &str) -> Result<(), AccountsError> {
    let user_id = accounts
        .email_tokens
        .take(&hash_token(token))
        .await?
        .ok_or(AccountsError::InvalidToken)?;
    accounts.users.confirm(user_id).await?;
    Ok(())
}
