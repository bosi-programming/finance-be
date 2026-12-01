use axum::Json;
use axum::extract::State;
use serde_json::{Value, json};

use crate::ApiState;

pub(crate) async fn protected_resource(State(state): State<ApiState>) -> Json<Value> {
    Json(json!({
        "resource": state.url("/mcp"),
        "authorization_servers": [state.url("")],
        "bearer_methods_supported": ["header"],
    }))
}
