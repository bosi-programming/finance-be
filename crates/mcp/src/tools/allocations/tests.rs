use std::sync::Arc;

use domain::{AppState, Budget, BudgetType, SchemaVersion, UserId};

use crate::FinanceMcp;
use crate::fakes::{FakeAppStates, parts_for, text_of};

#[tokio::test]
async fn calculate_allocation_uses_the_saved_state() {
    let state = AppState {
        version: SchemaVersion::V0,
        salary: 5000.0,
        budgets: vec![Budget {
            id: "travel".to_owned(),
            name: "Travel".to_owned(),
            r#type: BudgetType::Percentage,
            value: 60.0,
            category: "Hobbies".to_owned(),
        }],
    };
    let mcp = FinanceMcp::new(Arc::new(FakeAppStates::with(UserId(1), state)));
    let result = mcp
        .calculate_allocation(parts_for(UserId(1)))
        .await
        .expect("result");
    assert_ne!(result.is_error, Some(true));
    assert!(text_of(&result).contains("3000"), "{}", text_of(&result));
}

#[tokio::test]
async fn calculate_allocation_without_a_state_is_a_tool_error() {
    let mcp = FinanceMcp::new(Arc::new(FakeAppStates::default()));
    let result = mcp
        .calculate_allocation(parts_for(UserId(1)))
        .await
        .expect("result");
    assert_eq!(result.is_error, Some(true));
}
