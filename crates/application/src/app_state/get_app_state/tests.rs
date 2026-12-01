use domain::{AppState, SchemaVersion, UserId};

use crate::fakes::TestAppStates;
use crate::{AppStateError, AppStatesService};

#[tokio::test]
async fn get_without_a_saved_state_is_not_found() {
    let test = TestAppStates::new();
    assert_eq!(
        test.app_states.get(UserId(1)).await,
        Err(AppStateError::NotFound)
    );
}

#[tokio::test]
async fn get_reads_only_the_callers_state() {
    let test = TestAppStates::new();
    let state = AppState {
        version: SchemaVersion::V0,
        salary: 10.0,
        budgets: vec![],
    };
    test.app_states
        .save(UserId(1), state.clone())
        .await
        .expect("save");
    assert_eq!(
        test.app_states.get(UserId(1)).await.expect("get").state,
        state
    );
    assert_eq!(
        test.app_states.get(UserId(2)).await,
        Err(AppStateError::NotFound)
    );
}
