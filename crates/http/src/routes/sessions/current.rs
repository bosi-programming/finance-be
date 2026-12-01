use axum::Json;
use serde_json::{Value, json};

use crate::AuthUser;

pub(crate) async fn current(user: AuthUser) -> Json<Value> {
    Json(json!({ "userId": user.user_id }))
}
