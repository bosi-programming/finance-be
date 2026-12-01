use application::AppStateError;
use axum::http::request::Parts;
use domain::{AppState, SchemaVersion};
use rmcp::handler::server::tool::Extension;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{ErrorData, tool, tool_router};

use crate::FinanceMcp;
use crate::tools::app_state::SetSalaryInput;
use crate::tools::{caller, json_result, load_state, tool_failure};

#[tool_router(router = set_salary_router, vis = "pub(crate)")]
impl FinanceMcp {
    #[tool(description = "Set the monthly gross salary. Creates the plan if there is none.")]
    pub(crate) async fn set_salary(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<SetSalaryInput>,
    ) -> Result<CallToolResult, ErrorData> {
        let user_id = caller(&parts)?;
        let state = match load_state(self.app_states.as_ref(), user_id).await {
            Ok(state) => AppState {
                salary: input.salary,
                ..state
            },
            Err(AppStateError::NotFound) => AppState {
                version: SchemaVersion::V0,
                salary: input.salary,
                budgets: Vec::new(),
            },
            Err(error) => return tool_failure(error),
        };
        match self.app_states.save(user_id, state).await {
            Ok(stored) => json_result(stored.state),
            Err(error) => tool_failure(error),
        }
    }
}
