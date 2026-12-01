use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};

use crate::auth::bearer_token;
use crate::{ApiError, ApiState};

pub(crate) async fn log_out(
    State(state): State<ApiState>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    let token = bearer_token(&headers).ok_or_else(ApiError::unauthorized)?;
    state.accounts.log_out(token).await?;
    Ok(StatusCode::NO_CONTENT)
}
