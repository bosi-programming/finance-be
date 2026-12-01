use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::BudgetAllocationItem;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AllocationResult {
    pub salary: f64,
    pub fixed_total: f64,
    pub percentage_total: f64,
    pub remainder: f64,
    pub remaining: f64,
    pub allocations: Vec<BudgetAllocationItem>,
    pub category_totals: BTreeMap<String, f64>,
    pub error: Option<String>,
    pub warning: Option<String>,
}
