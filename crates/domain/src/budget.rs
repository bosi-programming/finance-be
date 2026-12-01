use serde::{Deserialize, Serialize};

use crate::BudgetType;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    pub id: String,
    pub name: String,
    pub r#type: BudgetType,
    pub value: f64,
    pub category: String,
}
