use std::sync::Arc;

use domain::{AppState, SchemaVersion, UserId};
use rmcp::handler::server::wrapper::Parameters;

use crate::FinanceMcp;
use crate::fakes::{FakeAppStates, parts_for, text_of};
use crate::tools::budgets::{BudgetInput, BudgetKind, DeleteBudgetInput, UpdateBudgetInput};

fn empty() -> AppState {
    AppState {
        version: SchemaVersion::V0,
        salary: 5000.0,
        budgets: vec![],
    }
}

fn travel() -> BudgetInput {
    BudgetInput {
        name: "Travel".to_owned(),
        r#type: BudgetKind::Percentage,
        value: 60.0,
        category: "Hobbies".to_owned(),
    }
}

#[tokio::test]
async fn create_budget_appends_it_with_a_new_id() {
    let fake = Arc::new(FakeAppStates::with(UserId(1), empty()));
    let mcp = FinanceMcp::new(fake.clone());
    let result = mcp
        .create_budget(parts_for(UserId(1)), Parameters(travel()))
        .await
        .expect("result");
    assert_ne!(result.is_error, Some(true), "{}", text_of(&result));
    let rows = fake.rows.lock().expect("lock");
    let budgets = &rows[&UserId(1)].budgets;
    assert_eq!(budgets.len(), 1);
    assert_eq!(budgets[0].name, "Travel");
    assert!(!budgets[0].id.is_empty());
}

#[tokio::test]
async fn create_budget_without_a_salary_is_a_tool_error() {
    let mcp = FinanceMcp::new(Arc::new(FakeAppStates::default()));
    let result = mcp
        .create_budget(parts_for(UserId(1)), Parameters(travel()))
        .await
        .expect("result");
    assert_eq!(result.is_error, Some(true));
    assert!(
        text_of(&result).contains("set_salary"),
        "{}",
        text_of(&result)
    );
}

#[tokio::test]
async fn create_budget_maps_an_invalid_value_to_a_tool_error() {
    let mcp = FinanceMcp::new(Arc::new(FakeAppStates::with(UserId(1), empty())));
    let mut input = travel();
    input.value = -5.0;
    let result = mcp
        .create_budget(parts_for(UserId(1)), Parameters(input))
        .await
        .expect("result");
    assert_eq!(result.is_error, Some(true));
}

#[tokio::test]
async fn update_and_delete_budget_change_only_that_budget() {
    let fake = Arc::new(FakeAppStates::with(UserId(1), empty()));
    let mcp = FinanceMcp::new(fake.clone());
    mcp.create_budget(parts_for(UserId(1)), Parameters(travel()))
        .await
        .expect("create");
    let id = fake.rows.lock().expect("lock")[&UserId(1)].budgets[0]
        .id
        .clone();

    let mut changed = travel();
    changed.value = 40.0;
    let updated = mcp
        .update_budget(
            parts_for(UserId(1)),
            Parameters(UpdateBudgetInput {
                id: id.clone(),
                budget: changed,
            }),
        )
        .await
        .expect("update");
    assert_ne!(updated.is_error, Some(true));
    assert_eq!(
        fake.rows.lock().expect("lock")[&UserId(1)].budgets[0].value,
        40.0
    );

    let missing = mcp
        .delete_budget(
            parts_for(UserId(1)),
            Parameters(DeleteBudgetInput {
                id: "nope".to_owned(),
            }),
        )
        .await
        .expect("delete");
    assert_eq!(missing.is_error, Some(true));

    let deleted = mcp
        .delete_budget(parts_for(UserId(1)), Parameters(DeleteBudgetInput { id }))
        .await
        .expect("delete");
    assert_ne!(deleted.is_error, Some(true));
    assert!(
        fake.rows.lock().expect("lock")[&UserId(1)]
            .budgets
            .is_empty()
    );
}
