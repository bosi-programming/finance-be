use async_trait::async_trait;
use domain::{AppState, UserId};

use crate::{AppStateError, StoredAppState};

#[async_trait]
pub trait AppStatesService: Send + Sync {
    async fn get(&self, user_id: UserId) -> Result<StoredAppState, AppStateError>;
    async fn save(&self, user_id: UserId, state: AppState)
    -> Result<StoredAppState, AppStateError>;
}
