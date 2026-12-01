#[cfg(test)]
mod tests;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use crate::routes::Credentials;
use crate::{ApiError, ApiState};

pub(crate) async fn sign_up(
    State(state): State<ApiState>,
    Json(body): Json<Credentials>,
) -> Result<StatusCode, ApiError> {
    state.accounts.sign_up(&body.email, &body.password).await?;
    Ok(StatusCode::CREATED)
}
