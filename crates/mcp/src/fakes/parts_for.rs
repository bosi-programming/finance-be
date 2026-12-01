use axum::http::Request;
use axum::http::request::Parts;
use domain::UserId;
use rmcp::handler::server::tool::Extension;

use crate::McpUser;

pub(crate) fn parts_for(user_id: UserId) -> Extension<Parts> {
    let (mut parts, ()) = Request::new(()).into_parts();
    parts.extensions.insert(McpUser(user_id));
    Extension(parts)
}
