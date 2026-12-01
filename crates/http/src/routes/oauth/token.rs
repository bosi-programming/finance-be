#[cfg(test)]
mod tests;
mod utils;

use application::OAuthError;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::{Form, Json};
use serde_json::json;

use crate::{ApiError, ApiState};

use utils::{TokenRequest, oauth_error};

pub(crate) async fn token(
    State(state): State<ApiState>,
    Form(body): Form<TokenRequest>,
) -> Result<Response, ApiError> {
    if body.grant_type != "authorization_code" {
        return Ok(oauth_error("unsupported_grant_type"));
    }
    match state
        .oauth
        .exchange_code(
            &body.client_id,
            &body.code,
            &body.code_verifier,
            &body.redirect_uri,
        )
        .await
    {
        Ok(token) => Ok((
            StatusCode::OK,
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({
                "access_token": token.access_token,
                "token_type": "Bearer",
                "expires_in": token.expires_in,
            })),
        )
            .into_response()),
        Err(OAuthError::Repository(error)) => Err(OAuthError::Repository(error).into()),
        Err(_) => Ok(oauth_error("invalid_grant")),
    }
}
