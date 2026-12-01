#[cfg(test)]
mod tests;

use std::time::Duration;

use crate::accounts::{hash_token, new_token, verify_credentials};
use crate::{Accounts, AccountsError};

const SESSION_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60);

pub(crate) async fn log_in(
    accounts: &Accounts,
    email: &str,
    password: &str,
) -> Result<String, AccountsError> {
    let user_id = verify_credentials(accounts, email, password).await?;
    let token = new_token();
    accounts
        .sessions
        .create(&hash_token(&token), user_id, SESSION_TTL)
        .await?;
    Ok(token)
}
