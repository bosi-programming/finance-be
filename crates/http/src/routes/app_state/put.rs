#[cfg(test)]
mod tests;

use axum::Json;
use axum::extract::State;
use domain::AppState;
use serde_json::Value;

use crate::routes::app_state::stored_body;
use crate::{ApiError, ApiState, AuthUser};

pub(crate) async fn put(
    user: AuthUser,
    State(state): State<ApiState>,
    Json(body): Json<AppState>,
) -> Result<Json<Value>, ApiError> {
    Ok(stored_body(
        state.app_states.save(user.user_id, body).await?,
    ))
}
