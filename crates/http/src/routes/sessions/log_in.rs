use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::routes::Credentials;
use crate::{ApiError, ApiState};

pub(crate) async fn log_in(
    State(state): State<ApiState>,
    Json(body): Json<Credentials>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let token = state.accounts.log_in(&body.email, &body.password).await?;
    Ok((StatusCode::CREATED, Json(json!({ "token": token }))))
}
