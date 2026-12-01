use crate::{AuthorizeRequest, OAuth, OAuthError};

const S256: &str = "S256";

pub(crate) async fn check_authorize(
    oauth: &OAuth,
    request: &AuthorizeRequest,
) -> Result<(), OAuthError> {
    let client = oauth
        .clients
        .find(&request.client_id)
        .await?
        .ok_or(OAuthError::InvalidClient)?;
    if !client.redirect_uris.contains(&request.redirect_uri) {
        return Err(OAuthError::InvalidRedirectUri);
    }
    if request.code_challenge_method != S256 || request.code_challenge.is_empty() {
        return Err(OAuthError::UnsupportedChallengeMethod);
    }
    Ok(())
}
