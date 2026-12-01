use domain::Budget;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::tools::budgets::BudgetKind;

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub(crate) struct BudgetInput {
    #[schemars(description = "Name shown in the plan")]
    pub(crate) name: String,
    #[serde(rename = "type")]
    #[schemars(
        rename = "type",
        description = "fixed: an amount taken from the salary first; percentage: a share of what is left after fixed budgets"
    )]
    pub(crate) r#type: BudgetKind,
    #[schemars(description = "Amount for fixed, percent (0 to 100) for percentage")]
    pub(crate) value: f64,
    #[schemars(description = "Label that groups budgets")]
    pub(crate) category: String,
}

impl BudgetInput {
    pub(crate) fn into_budget(self, id: String) -> Budget {
        Budget {
            id,
            name: self.name,
            r#type: self.r#type.into(),
            value: self.value,
            category: self.category,
        }
    }
}
