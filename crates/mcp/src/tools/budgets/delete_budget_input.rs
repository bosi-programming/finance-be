use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct DeleteBudgetInput {
    #[schemars(description = "Id of the budget to delete, from get_app_state")]
    pub(crate) id: String,
}
