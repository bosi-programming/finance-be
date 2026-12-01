#[cfg(test)]
mod tests;
mod utils;

use application::calculate_allocation;
use axum::Json;
use domain::AllocationResult;

use crate::{ApiError, AuthUser};

use utils::Plan;

pub(crate) async fn calculate(
    _user: AuthUser,
    Json(plan): Json<Plan>,
) -> Result<Json<AllocationResult>, ApiError> {
    Ok(Json(calculate_allocation(plan.salary, plan.budgets)?))
}
