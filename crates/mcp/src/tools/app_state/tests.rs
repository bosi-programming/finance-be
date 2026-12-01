use std::sync::Arc;

use domain::{AppState, Budget, BudgetType, SchemaVersion, UserId};
use rmcp::handler::server::wrapper::Parameters;

use crate::FinanceMcp;
use crate::fakes::{FakeAppStates, parts_for, text_of};
use crate::tools::app_state::SetSalaryInput;

fn state() -> AppState {
    AppState {
        version: SchemaVersion::V0,
        salary: 5000.0,
        budgets: vec![Budget {
            id: "rent".to_owned(),
            name: "Rent".to_owned(),
            r#type: BudgetType::Fixed,
            value: 2000.0,
            category: "Housing".to_owned(),
        }],
    }
}

#[tokio::test]
async fn get_app_state_returns_the_callers_state() {
    let mcp = FinanceMcp::new(Arc::new(FakeAppStates::with(UserId(1), state())));
    let result = mcp
        .get_app_state(parts_for(UserId(1)))
        .await
        .expect("result");
    assert_ne!(result.is_error, Some(true));
    assert!(text_of(&result).contains("Rent"), "{}", text_of(&result));
}

#[tokio::test]
async fn get_app_state_without_a_saved_state_is_a_tool_error() {
    let mcp = FinanceMcp::new(Arc::new(FakeAppStates::with(UserId(1), state())));
    let result = mcp
        .get_app_state(parts_for(UserId(2)))
        .await
        .expect("result");
    assert_eq!(result.is_error, Some(true));
    assert!(
        text_of(&result).contains("no saved state"),
        "{}",
        text_of(&result)
    );
}

#[tokio::test]
async fn set_salary_creates_or_updates_the_state() {
    let fake = Arc::new(FakeAppStates::default());
    let mcp = FinanceMcp::new(fake.clone());
    let result = mcp
        .set_salary(
            parts_for(UserId(1)),
            Parameters(SetSalaryInput { salary: 4200.5 }),
        )
        .await
        .expect("result");
    assert_ne!(result.is_error, Some(true));
    assert_eq!(fake.rows.lock().expect("lock")[&UserId(1)].salary, 4200.5);
}

#[tokio::test]
async fn set_salary_maps_an_invalid_state_to_a_tool_error() {
    let mcp = FinanceMcp::new(Arc::new(FakeAppStates::default()));
    let result = mcp
        .set_salary(
            parts_for(UserId(1)),
            Parameters(SetSalaryInput { salary: -1.0 }),
        )
        .await
        .expect("result");
    assert_eq!(result.is_error, Some(true));
}
