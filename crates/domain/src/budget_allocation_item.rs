use serde::{Deserialize, Serialize};

use crate::{Budget, BudgetType};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BudgetAllocationItem {
    pub id: String,
    pub name: String,
    pub r#type: BudgetType,
    pub value: f64,
    pub category: String,
    pub amount: f64,
}

impl BudgetAllocationItem {
    pub(crate) fn new(budget: &Budget, amount: f64) -> Self {
        Self {
            id: budget.id.clone(),
            name: budget.name.clone(),
            r#type: budget.r#type,
            value: budget.value,
            category: budget.category.clone(),
            amount,
        }
    }
}
