#[cfg(test)]
mod tests;

use std::time::Duration;

use domain::UserId;

use crate::accounts::{hash_token, new_token};
use crate::oauth::check_authorize;
use crate::{AuthCodeRecord, AuthorizeRequest, OAuth, OAuthError};

const CODE_TTL: Duration = Duration::from_secs(10 * 60);

pub(crate) async fn authorize(
    oauth: &OAuth,
    request: &AuthorizeRequest,
    user_id: UserId,
) -> Result<String, OAuthError> {
    check_authorize(oauth, request).await?;
    let code = new_token();
    let record = AuthCodeRecord {
        client_id: request.client_id.clone(),
        user_id,
        code_challenge: request.code_challenge.clone(),
        redirect_uri: request.redirect_uri.clone(),
    };
    oauth
        .codes
        .create(&hash_token(&code), &record, CODE_TTL)
        .await?;
    Ok(code)
}
