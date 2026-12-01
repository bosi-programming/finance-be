use std::collections::HashSet;

use domain::AppState;

use crate::AppStateError;

pub(crate) fn validate_app_state(state: &AppState) -> Result<(), AppStateError> {
    let invalid = |message: &str| Err(AppStateError::Invalid(message.to_owned()));
    if !state.salary.is_finite() || state.salary < 0.0 {
        return invalid("salary must be a number of 0 or more");
    }
    let mut ids = HashSet::new();
    for budget in &state.budgets {
        if !budget.value.is_finite() || budget.value < 0.0 {
            return invalid("budget values must be numbers of 0 or more");
        }
        if budget.id.is_empty() || budget.name.is_empty() || budget.category.is_empty() {
            return invalid("budget id, name and category must not be empty");
        }
        if !ids.insert(budget.id.as_str()) {
            return invalid("budget ids must be unique");
        }
    }
    Ok(())
}
