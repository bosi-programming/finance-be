mod utils;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use crate::{AllocationResult, Budget, BudgetAllocationItem, BudgetType};

use utils::{
    ERROR_MESSAGE, WARNING_MESSAGE, fixed_total, give_residual_to_largest, is_fixed_over_salary,
    is_percentage_full, is_percentage_over, round_to_cents,
};

pub fn allocate_budgets(salary: f64, budgets: &[Budget]) -> AllocationResult {
    let fixed_total = fixed_total(budgets);
    let remainder = salary - fixed_total;
    let is_full = is_percentage_full(budgets);

    let mut allocations: Vec<BudgetAllocationItem> = budgets
        .iter()
        .map(|budget| {
            let amount = match budget.r#type {
                BudgetType::Fixed => budget.value,
                BudgetType::Percentage => round_to_cents(remainder * budget.value / 100.0),
            };
            BudgetAllocationItem::new(budget, amount)
        })
        .collect();
    if is_full {
        give_residual_to_largest(&mut allocations, remainder);
    }

    let mut category_totals = BTreeMap::new();
    let mut percentage_total = 0.0;
    for allocation in &allocations {
        if allocation.r#type == BudgetType::Percentage {
            percentage_total += allocation.amount;
        }
        *category_totals
            .entry(allocation.category.clone())
            .or_insert(0.0) += allocation.amount;
    }

    AllocationResult {
        salary,
        fixed_total,
        percentage_total,
        remainder,
        remaining: if is_full {
            0.0
        } else {
            remainder - percentage_total
        },
        allocations,
        category_totals,
        error: is_percentage_over(budgets).then(|| ERROR_MESSAGE.to_owned()),
        warning: is_fixed_over_salary(fixed_total, salary).then(|| WARNING_MESSAGE.to_owned()),
    }
}
