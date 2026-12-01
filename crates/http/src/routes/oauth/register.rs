#[cfg(test)]
mod tests;
mod utils;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::{ApiError, ApiState};

use utils::RegisterRequest;

pub(crate) async fn register(
    State(state): State<ApiState>,
    Json(body): Json<RegisterRequest>,
) -> Result<Response, ApiError> {
    let client = state.oauth.register_client(body.redirect_uris).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "client_id": client.client_id,
            "redirect_uris": client.redirect_uris,
            "client_name": body.client_name,
            "token_endpoint_auth_method": "none",
            "grant_types": ["authorization_code"],
            "response_types": ["code"],
        })),
    )
        .into_response())
}
