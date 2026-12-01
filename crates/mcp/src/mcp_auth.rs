use application::{AccountsError, OAuthError};
use axum::extract::{Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use domain::UserId;

use crate::{McpState, McpUser};

pub(crate) async fn mcp_auth(
    State(state): State<McpState>,
    mut request: Request,
    next: Next,
) -> Response {
    let token = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(str::to_owned);
    match resolve(&state, token.as_deref()).await {
        Ok(Some(user_id)) => {
            request.extensions_mut().insert(McpUser(user_id));
            next.run(request).await
        }
        Ok(None) => refuse(&state),
        Err(error) => {
            tracing::error!(%error, "mcp login check failed");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

async fn resolve(state: &McpState, token: Option<&str>) -> Result<Option<UserId>, String> {
    let Some(token) = token else {
        return Ok(None);
    };
    match state.oauth.authenticate_access_token(token).await {
        Ok(user_id) => return Ok(Some(user_id)),
        Err(OAuthError::Unauthorized) => {}
        Err(error) => return Err(error.to_string()),
    }
    match state.accounts.authenticate(token).await {
        Ok(user_id) => Ok(Some(user_id)),
        Err(AccountsError::Unauthorized) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

fn refuse(state: &McpState) -> Response {
    let challenge = format!(
        r#"Bearer resource_metadata="{}/.well-known/oauth-protected-resource/mcp""#,
        state.public_url.trim_end_matches('/')
    );
    let mut response = (StatusCode::UNAUTHORIZED, "login required").into_response();
    if let Ok(value) = HeaderValue::from_str(&challenge) {
        response
            .headers_mut()
            .insert(header::WWW_AUTHENTICATE, value);
    }
    response
}
