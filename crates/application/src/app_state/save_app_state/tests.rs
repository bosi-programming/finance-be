use domain::{AppState, Budget, BudgetType, SchemaVersion, UserId};

use crate::fakes::TestAppStates;
use crate::{AppStateError, AppStatesService};

fn budget(id: &str, value: f64) -> Budget {
    Budget {
        id: id.to_owned(),
        name: "Rent".to_owned(),
        r#type: BudgetType::Fixed,
        value,
        category: "Housing".to_owned(),
    }
}

fn state(budgets: Vec<Budget>) -> AppState {
    AppState {
        version: SchemaVersion::V0,
        salary: 5000.0,
        budgets,
    }
}

#[tokio::test]
async fn save_refuses_two_budgets_sharing_an_id() {
    let test = TestAppStates::new();
    let result = test
        .app_states
        .save(UserId(1), state(vec![budget("1", 10.0), budget("1", 20.0)]))
        .await;
    assert_eq!(
        result,
        Err(AppStateError::Invalid(
            "budget ids must be unique".to_owned()
        ))
    );
    assert!(test.repository.rows.lock().expect("lock").is_empty());
}

#[tokio::test]
async fn save_refuses_negative_numbers_and_empty_text() {
    let test = TestAppStates::new();
    let negative = test
        .app_states
        .save(UserId(1), state(vec![budget("1", -1.0)]))
        .await;
    assert!(matches!(negative, Err(AppStateError::Invalid(_))));

    let mut empty = budget("1", 1.0);
    empty.category = String::new();
    let blank = test.app_states.save(UserId(1), state(vec![empty])).await;
    assert!(matches!(blank, Err(AppStateError::Invalid(_))));

    let mut poor = state(vec![]);
    poor.salary = -5.0;
    let salary = test.app_states.save(UserId(1), poor).await;
    assert!(matches!(salary, Err(AppStateError::Invalid(_))));
}

#[tokio::test]
async fn the_last_save_wins() {
    let test = TestAppStates::new();
    test.app_states
        .save(UserId(1), state(vec![budget("1", 10.0)]))
        .await
        .expect("first");
    test.app_states
        .save(UserId(1), state(vec![budget("2", 20.0)]))
        .await
        .expect("second");
    let stored = test.app_states.get(UserId(1)).await.expect("get");
    assert_eq!(stored.state.budgets, vec![budget("2", 20.0)]);
}
