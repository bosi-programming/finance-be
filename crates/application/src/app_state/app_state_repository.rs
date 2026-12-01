use async_trait::async_trait;
use domain::{AppState, UserId};

use crate::{RepositoryError, StoredAppState};

#[async_trait]
pub trait AppStateRepository: Send + Sync {
    async fn get(&self, user_id: UserId) -> Result<Option<StoredAppState>, RepositoryError>;
    async fn save(
        &self,
        user_id: UserId,
        state: &AppState,
    ) -> Result<StoredAppState, RepositoryError>;
}
