use crate::{Budget, BudgetType, allocate_budgets};

fn budget(id: &str, kind: BudgetType, value: f64) -> Budget {
    Budget {
        id: id.to_owned(),
        name: id.to_owned(),
        r#type: kind,
        value,
        category: id.to_owned(),
    }
}

#[test]
fn float_noise_at_one_hundred_percent_is_not_an_error() {
    let budgets = [
        budget("a", BudgetType::Percentage, 0.01),
        budget("b", BudgetType::Percentage, 70.68),
        budget("c", BudgetType::Percentage, 29.31),
    ];
    let result = allocate_budgets(1000.0, &budgets);
    assert_eq!(result.error, None);
    assert_eq!(result.remaining, 0.0);
}

#[test]
fn a_sum_of_100_004_percent_is_an_error() {
    let budgets = [
        budget("a", BudgetType::Percentage, 50.0),
        budget("b", BudgetType::Percentage, 50.004),
    ];
    let result = allocate_budgets(1000.0, &budgets);
    assert_eq!(
        result.error.as_deref(),
        Some("Percentage budgets cannot exceed 100%")
    );
}

#[test]
fn fixed_budgets_equal_to_the_salary_give_no_warning() {
    let budgets = [
        budget("rent", BudgetType::Fixed, 4999.99),
        budget("net", BudgetType::Fixed, 0.01),
    ];
    let result = allocate_budgets(5000.0, &budgets);
    assert_eq!(result.warning, None);
}

#[test]
fn fixed_budgets_over_the_salary_give_a_warning() {
    let budgets = [budget("rent", BudgetType::Fixed, 5000.01)];
    let result = allocate_budgets(5000.0, &budgets);
    assert_eq!(
        result.warning.as_deref(),
        Some("Fixed budgets exceed the salary")
    );
}

#[test]
fn a_negative_allocation_rounds_like_a_positive_one() {
    let budgets = [
        budget("rent", BudgetType::Fixed, 11.15),
        budget("travel", BudgetType::Percentage, 10.0),
    ];
    let result = allocate_budgets(0.0, &budgets);
    assert_eq!(result.allocations[1].amount, -1.12);
}
