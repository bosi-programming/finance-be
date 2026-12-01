use crate::{Budget, BudgetAllocationItem, BudgetType};

pub(crate) const ERROR_MESSAGE: &str = "Percentage budgets cannot exceed 100%";
pub(crate) const WARNING_MESSAGE: &str = "Fixed budgets exceed the salary";

const MAX_PERCENTAGE: f64 = 100.0;
const CENTS_PER_UNIT: f64 = 100.0;
const PERCENT_NOISE_DIGITS: usize = 8;

pub(crate) fn round_to_cents(value: f64) -> f64 {
    let rounded = (value.abs() * CENTS_PER_UNIT).round() / CENTS_PER_UNIT;
    if value < 0.0 && rounded > 0.0 {
        -rounded
    } else {
        rounded
    }
}

pub(crate) fn fixed_total(budgets: &[Budget]) -> f64 {
    budgets
        .iter()
        .filter(|budget| budget.r#type == BudgetType::Fixed)
        .fold(0.0, |sum, budget| sum + budget.value)
}

fn percentage_sum(budgets: &[Budget]) -> f64 {
    let total = budgets
        .iter()
        .filter(|budget| budget.r#type == BudgetType::Percentage)
        .fold(0.0, |sum, budget| sum + budget.value);
    format!("{total:.PERCENT_NOISE_DIGITS$}")
        .parse()
        .unwrap_or(total)
}

pub(crate) fn is_percentage_full(budgets: &[Budget]) -> bool {
    percentage_sum(budgets) == MAX_PERCENTAGE
}

pub(crate) fn is_percentage_over(budgets: &[Budget]) -> bool {
    percentage_sum(budgets) > MAX_PERCENTAGE
}

pub(crate) fn is_fixed_over_salary(fixed_total: f64, salary: f64) -> bool {
    round_to_cents(fixed_total) > round_to_cents(salary)
}

pub(crate) fn give_residual_to_largest(allocations: &mut [BudgetAllocationItem], remainder: f64) {
    let mut largest: Option<usize> = None;
    let mut allocated = 0.0;
    for (index, allocation) in allocations.iter().enumerate() {
        if allocation.r#type != BudgetType::Percentage {
            continue;
        }
        allocated += allocation.amount;
        if largest.is_none_or(|top| allocation.value > allocations[top].value) {
            largest = Some(index);
        }
    }
    if let Some(index) = largest {
        let residual = remainder - allocated;
        allocations[index].amount = round_to_cents(allocations[index].amount + residual);
    }
}
