use axum::http::request::Parts;
use rmcp::handler::server::tool::Extension;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::{ErrorData, tool, tool_router};

use crate::FinanceMcp;
use crate::tools::budgets::DeleteBudgetInput;
use crate::tools::{caller, json_result, load_state, tool_failure};

#[tool_router(router = delete_budget_router, vis = "pub(crate)")]
impl FinanceMcp {
    #[tool(
        description = "Delete one budget, found by id.",
        annotations(destructive_hint = true)
    )]
    pub(crate) async fn delete_budget(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<DeleteBudgetInput>,
    ) -> Result<CallToolResult, ErrorData> {
        let user_id = caller(&parts)?;
        let mut state = match load_state(self.app_states.as_ref(), user_id).await {
            Ok(state) => state,
            Err(error) => return tool_failure(error),
        };
        let before = state.budgets.len();
        state.budgets.retain(|budget| budget.id != input.id);
        if state.budgets.len() == before {
            return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                "No budget with id {}.",
                input.id
            ))]));
        }
        match self.app_states.save(user_id, state).await {
            Ok(_) => json_result(serde_json::json!({ "deleted": input.id })),
            Err(error) => tool_failure(error),
        }
    }
}
