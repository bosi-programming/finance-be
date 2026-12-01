use axum::http::request::Parts;
use rmcp::handler::server::tool::Extension;
use rmcp::model::CallToolResult;
use rmcp::{ErrorData, tool, tool_router};

use crate::FinanceMcp;
use crate::tools::{caller, json_result, tool_failure};

#[tool_router(router = get_app_state_router, vis = "pub(crate)")]
impl FinanceMcp {
    #[tool(
        description = "Read the caller's whole budget plan: salary and budgets.",
        annotations(read_only_hint = true)
    )]
    pub(crate) async fn get_app_state(
        &self,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, ErrorData> {
        let user_id = caller(&parts)?;
        match self.app_states.get(user_id).await {
            Ok(stored) => json_result(serde_json::json!({
                "state": stored.state,
                "updatedAt": stored.updated_at,
            })),
            Err(error) => tool_failure(error),
        }
    }
}
