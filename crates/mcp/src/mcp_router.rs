use std::sync::Arc;

use axum::Router;
use axum::middleware::from_fn_with_state;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};

use crate::mcp_auth::mcp_auth;
use crate::{FinanceMcp, McpState};

const LOOPBACK_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "::1"];

pub fn mcp_router(state: McpState) -> Router {
    let host = state
        .public_url
        .split("://")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .unwrap_or_default()
        .to_owned();
    let mut allowed_hosts: Vec<String> = LOOPBACK_HOSTS.iter().map(|&h| h.to_owned()).collect();
    if !host.is_empty() {
        allowed_hosts.push(host);
    }
    let app_states = state.app_states.clone();
    let service = StreamableHttpService::new(
        move || Ok(FinanceMcp::new(app_states.clone())),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default()
            .with_allowed_hosts(allowed_hosts)
            .with_json_response(true),
    );
    Router::new()
        .nest_service("/mcp", service)
        .layer(from_fn_with_state(state, mcp_auth))
}
