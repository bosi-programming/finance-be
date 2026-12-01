use domain::{Budget, BudgetType};

use crate::{AllocationError, calculate_allocation};

fn rent(value: f64) -> Budget {
    Budget {
        id: "rent".to_owned(),
        name: "Rent".to_owned(),
        r#type: BudgetType::Fixed,
        value,
        category: "Housing".to_owned(),
    }
}

#[test]
fn a_valid_plan_gives_the_domain_result() {
    let result = calculate_allocation(5000.0, vec![rent(2000.0)]).expect("result");
    assert_eq!(result.remainder, 3000.0);
}

#[test]
fn a_negative_salary_is_invalid() {
    assert!(matches!(
        calculate_allocation(-1.0, vec![rent(2000.0)]),
        Err(AllocationError::Invalid(_))
    ));
}

#[test]
fn a_negative_budget_is_invalid() {
    assert!(matches!(
        calculate_allocation(5000.0, vec![rent(-1.0)]),
        Err(AllocationError::Invalid(_))
    ));
}
