use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use domain::{AppState, UserId};

use crate::{AppStateRepository, RepositoryError, StoredAppState};

#[derive(Default)]
pub(crate) struct FakeAppStateRepository {
    pub(crate) rows: Mutex<HashMap<UserId, AppState>>,
}

#[async_trait]
impl AppStateRepository for FakeAppStateRepository {
    async fn get(&self, user_id: UserId) -> Result<Option<StoredAppState>, RepositoryError> {
        Ok(self
            .rows
            .lock()
            .expect("lock")
            .get(&user_id)
            .map(|state| StoredAppState {
                state: state.clone(),
                updated_at: "2026-12-01T00:00:00.000000Z".to_owned(),
            }))
    }

    async fn save(
        &self,
        user_id: UserId,
        state: &AppState,
    ) -> Result<StoredAppState, RepositoryError> {
        self.rows
            .lock()
            .expect("lock")
            .insert(user_id, state.clone());
        Ok(StoredAppState {
            state: state.clone(),
            updated_at: "2026-12-01T00:00:00.000000Z".to_owned(),
        })
    }
}
