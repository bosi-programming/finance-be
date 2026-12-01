use std::time::Duration;

use async_trait::async_trait;
use domain::UserId;

use crate::RepositoryError;

#[async_trait]
pub trait EmailTokensRepository: Send + Sync {
    async fn create(
        &self,
        token_hash: &str,
        user_id: UserId,
        ttl: Duration,
    ) -> Result<(), RepositoryError>;
    async fn take(&self, token_hash: &str) -> Result<Option<UserId>, RepositoryError>;
}
