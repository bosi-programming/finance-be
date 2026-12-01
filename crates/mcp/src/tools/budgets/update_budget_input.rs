use schemars::JsonSchema;
use serde::Deserialize;

use crate::tools::budgets::BudgetInput;

#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct UpdateBudgetInput {
    #[schemars(description = "Id of the budget to change, from get_app_state")]
    pub(crate) id: String,
    #[serde(flatten)]
    pub(crate) budget: BudgetInput,
}
