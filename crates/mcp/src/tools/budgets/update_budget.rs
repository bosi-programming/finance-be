use axum::http::request::Parts;
use rmcp::handler::server::tool::Extension;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::{ErrorData, tool, tool_router};

use crate::FinanceMcp;
use crate::tools::budgets::UpdateBudgetInput;
use crate::tools::{caller, json_result, load_state, tool_failure};

#[tool_router(router = update_budget_router, vis = "pub(crate)")]
impl FinanceMcp {
    #[tool(description = "Replace the name, type, value and category of one budget, found by id.")]
    pub(crate) async fn update_budget(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<UpdateBudgetInput>,
    ) -> Result<CallToolResult, ErrorData> {
        let user_id = caller(&parts)?;
        let mut state = match load_state(self.app_states.as_ref(), user_id).await {
            Ok(state) => state,
            Err(error) => return tool_failure(error),
        };
        let Some(slot) = state
            .budgets
            .iter_mut()
            .find(|budget| budget.id == input.id)
        else {
            return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                "No budget with id {}.",
                input.id
            ))]));
        };
        let budget = input.budget.into_budget(input.id);
        *slot = budget.clone();
        match self.app_states.save(user_id, state).await {
            Ok(_) => json_result(budget),
            Err(error) => tool_failure(error),
        }
    }
}
