use std::sync::Arc;

use async_trait::async_trait;
use domain::{AppState, UserId};

use crate::app_state::{get_app_state, save_app_state};
use crate::{AppStateError, AppStateRepository, AppStatesService, StoredAppState};

pub struct AppStates {
    pub(crate) repository: Arc<dyn AppStateRepository>,
}

impl AppStates {
    pub fn new(repository: Arc<dyn AppStateRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl AppStatesService for AppStates {
    async fn get(&self, user_id: UserId) -> Result<StoredAppState, AppStateError> {
        get_app_state(self, user_id).await
    }

    async fn save(
        &self,
        user_id: UserId,
        state: AppState,
    ) -> Result<StoredAppState, AppStateError> {
        save_app_state(self, user_id, state).await
    }
}
