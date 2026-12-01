use application::StoredAppState;
use axum::Json;
use serde_json::{Value, json};

pub(crate) fn stored_body(stored: StoredAppState) -> Json<Value> {
    Json(json!({ "state": stored.state, "updatedAt": stored.updated_at }))
}
