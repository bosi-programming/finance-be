#[cfg(test)]
mod tests;

use domain::UserId;

use crate::accounts::hash_token;
use crate::{Accounts, AccountsError};

pub(crate) async fn authenticate(
    accounts: &Accounts,
    token: &str,
) -> Result<UserId, AccountsError> {
    accounts
        .sessions
        .find_user(&hash_token(token))
        .await?
        .ok_or(AccountsError::Unauthorized)
}
