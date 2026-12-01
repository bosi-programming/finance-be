use axum::Json;
use axum::extract::State;
use serde_json::Value;

use crate::routes::app_state::stored_body;
use crate::{ApiError, ApiState, AuthUser};

pub(crate) async fn get(
    user: AuthUser,
    State(state): State<ApiState>,
) -> Result<Json<Value>, ApiError> {
    Ok(stored_body(state.app_states.get(user.user_id).await?))
}
