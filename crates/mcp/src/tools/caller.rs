use axum::http::request::Parts;
use domain::UserId;
use rmcp::ErrorData;

use crate::McpUser;

pub(crate) fn caller(parts: &Parts) -> Result<UserId, ErrorData> {
    parts
        .extensions
        .get::<McpUser>()
        .map(|user| user.0)
        .ok_or_else(|| ErrorData::invalid_request("login required", None))
}
