use domain::BudgetType;
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum BudgetKind {
    Fixed,
    Percentage,
}

impl From<BudgetKind> for BudgetType {
    fn from(kind: BudgetKind) -> Self {
        match kind {
            BudgetKind::Fixed => Self::Fixed,
            BudgetKind::Percentage => Self::Percentage,
        }
    }
}
