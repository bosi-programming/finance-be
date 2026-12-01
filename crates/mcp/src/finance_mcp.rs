use std::sync::Arc;

use application::AppStatesService;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, tool_handler};

const INSTRUCTIONS: &str = "Finance keeps one budget plan per person: a salary, fixed budgets taken from the salary first, and percentage budgets that split what is left. Read the plan with get_app_state, change it with set_salary and the budget tools, and get the numbers with calculate_allocation.";

#[derive(Clone)]
pub struct FinanceMcp {
    pub(crate) app_states: Arc<dyn AppStatesService>,
    tool_router: ToolRouter<Self>,
}

impl FinanceMcp {
    pub fn new(app_states: Arc<dyn AppStatesService>) -> Self {
        Self {
            app_states,
            tool_router: Self::get_app_state_router()
                + Self::set_salary_router()
                + Self::create_budget_router()
                + Self::update_budget_router()
                + Self::delete_budget_router()
                + Self::calculate_allocation_router(),
        }
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for FinanceMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("finance", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}
