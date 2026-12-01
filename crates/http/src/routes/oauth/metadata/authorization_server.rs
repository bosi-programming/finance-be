use axum::Json;
use axum::extract::State;
use serde_json::{Value, json};

use crate::ApiState;

pub(crate) async fn authorization_server(State(state): State<ApiState>) -> Json<Value> {
    Json(json!({
        "issuer": state.url(""),
        "authorization_endpoint": state.url("/oauth/authorize"),
        "token_endpoint": state.url("/oauth/token"),
        "registration_endpoint": state.url("/oauth/register"),
        "response_types_supported": ["code"],
        "grant_types_supported": ["authorization_code"],
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none"],
    }))
}
