use axum::http::request::Parts;
use domain::allocate_budgets;
use rmcp::handler::server::tool::Extension;
use rmcp::model::CallToolResult;
use rmcp::{ErrorData, tool, tool_router};

use crate::FinanceMcp;
use crate::tools::{caller, json_result, load_state, tool_failure};

#[tool_router(router = calculate_allocation_router, vis = "pub(crate)")]
impl FinanceMcp {
    #[tool(
        description = "Calculate how the saved plan splits the salary: each budget's amount, totals per category, what remains, and any error or warning.",
        annotations(read_only_hint = true)
    )]
    pub(crate) async fn calculate_allocation(
        &self,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, ErrorData> {
        let user_id = caller(&parts)?;
        match load_state(self.app_states.as_ref(), user_id).await {
            Ok(state) => json_result(allocate_budgets(state.salary, &state.budgets)),
            Err(error) => tool_failure(error),
        }
    }
}
