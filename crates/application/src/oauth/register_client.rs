#[cfg(test)]
mod tests;

use crate::accounts::new_token;
use crate::oauth::is_allowed_redirect_uri;
use crate::{OAuth, OAuthClient, OAuthError};

const MAX_REDIRECT_URIS: usize = 10;

pub(crate) async fn register_client(
    oauth: &OAuth,
    redirect_uris: Vec<String>,
) -> Result<OAuthClient, OAuthError> {
    if redirect_uris.is_empty()
        || redirect_uris.len() > MAX_REDIRECT_URIS
        || !redirect_uris.iter().all(|uri| is_allowed_redirect_uri(uri))
    {
        return Err(OAuthError::InvalidRedirectUri);
    }
    let client = OAuthClient {
        client_id: new_token(),
        redirect_uris,
    };
    oauth.clients.create(&client).await?;
    Ok(client)
}
