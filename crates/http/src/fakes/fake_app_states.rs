use std::collections::HashMap;
use std::sync::Mutex;

use application::{AppStateError, AppStatesService, StoredAppState};
use async_trait::async_trait;
use domain::{AppState, UserId};

#[derive(Default)]
pub(crate) struct FakeAppStates {
    rows: Mutex<HashMap<UserId, AppState>>,
}

#[async_trait]
impl AppStatesService for FakeAppStates {
    async fn get(&self, user_id: UserId) -> Result<StoredAppState, AppStateError> {
        self.rows
            .lock()
            .expect("lock")
            .get(&user_id)
            .map(|state| StoredAppState {
                state: state.clone(),
                updated_at: "2026-12-01T10:00:00.000000Z".to_owned(),
            })
            .ok_or(AppStateError::NotFound)
    }

    async fn save(
        &self,
        user_id: UserId,
        state: AppState,
    ) -> Result<StoredAppState, AppStateError> {
        if state.budgets.iter().any(|budget| budget.id.is_empty()) {
            return Err(AppStateError::Invalid("empty id".to_owned()));
        }
        self.rows
            .lock()
            .expect("lock")
            .insert(user_id, state.clone());
        Ok(StoredAppState {
            state,
            updated_at: "2026-12-01T10:00:00.000000Z".to_owned(),
        })
    }
}
