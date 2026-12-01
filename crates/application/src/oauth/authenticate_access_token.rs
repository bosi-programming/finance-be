#[cfg(test)]
mod tests;

use domain::UserId;

use crate::accounts::hash_token;
use crate::{OAuth, OAuthError};

pub(crate) async fn authenticate_access_token(
    oauth: &OAuth,
    token: &str,
) -> Result<UserId, OAuthError> {
    oauth
        .tokens
        .find_user(&hash_token(token))
        .await?
        .ok_or(OAuthError::Unauthorized)
}
