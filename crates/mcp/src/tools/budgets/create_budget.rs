use application::AppStateError;
use axum::http::request::Parts;
use rmcp::handler::server::tool::Extension;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::{ErrorData, tool, tool_router};

use crate::FinanceMcp;
use crate::tools::budgets::BudgetInput;
use crate::tools::{caller, json_result, load_state, tool_failure};

#[tool_router(router = create_budget_router, vis = "pub(crate)")]
impl FinanceMcp {
    #[tool(description = "Add a budget to the plan. Needs a salary first.")]
    pub(crate) async fn create_budget(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<BudgetInput>,
    ) -> Result<CallToolResult, ErrorData> {
        let user_id = caller(&parts)?;
        let mut state = match load_state(self.app_states.as_ref(), user_id).await {
            Ok(state) => state,
            Err(AppStateError::NotFound) => {
                return Ok(CallToolResult::error(vec![ContentBlock::text(
                    "No plan yet: call set_salary first.",
                )]));
            }
            Err(error) => return tool_failure(error),
        };
        let budget = input.into_budget(uuid::Uuid::new_v4().to_string());
        state.budgets.push(budget.clone());
        match self.app_states.save(user_id, state).await {
            Ok(_) => json_result(budget),
            Err(error) => tool_failure(error),
        }
    }
}
