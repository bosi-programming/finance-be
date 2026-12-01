#[cfg(test)]
mod tests;

use crate::accounts::hash_token;
use crate::{Accounts, AccountsError};

pub(crate) async fn log_out(accounts: &Accounts, token: &str) -> Result<(), AccountsError> {
    accounts.sessions.delete(&hash_token(token)).await?;
    Ok(())
}
