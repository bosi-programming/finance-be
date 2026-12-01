#[cfg(test)]
mod tests;

use std::time::Duration;

use crate::accounts::{hash_token, new_token};
use crate::oauth::pkce_challenge;
use crate::{AccessToken, OAuth, OAuthError};

const TOKEN_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60);

pub(crate) async fn exchange_code(
    oauth: &OAuth,
    client_id: &str,
    code: &str,
    code_verifier: &str,
    redirect_uri: &str,
) -> Result<AccessToken, OAuthError> {
    let record = oauth
        .codes
        .take(&hash_token(code))
        .await?
        .ok_or(OAuthError::InvalidGrant)?;
    if record.client_id != client_id
        || record.redirect_uri != redirect_uri
        || pkce_challenge(code_verifier) != record.code_challenge
    {
        return Err(OAuthError::InvalidGrant);
    }
    let access_token = new_token();
    oauth
        .tokens
        .create(
            &hash_token(&access_token),
            client_id,
            record.user_id,
            TOKEN_TTL,
        )
        .await?;
    Ok(AccessToken {
        access_token,
        expires_in: TOKEN_TTL.as_secs(),
    })
}
