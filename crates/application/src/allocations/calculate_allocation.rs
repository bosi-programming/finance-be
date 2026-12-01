#[cfg(test)]
mod tests;

use domain::{AllocationResult, AppState, Budget, SchemaVersion, allocate_budgets};

use crate::AllocationError;
use crate::app_state::validate_app_state;

pub fn calculate_allocation(
    salary: f64,
    budgets: Vec<Budget>,
) -> Result<AllocationResult, AllocationError> {
    let plan = AppState {
        version: SchemaVersion::V0,
        salary,
        budgets,
    };
    validate_app_state(&plan).map_err(AllocationError::Invalid)?;
    Ok(allocate_budgets(plan.salary, &plan.budgets))
}
