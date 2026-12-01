use std::time::Duration;

use async_trait::async_trait;
use domain::UserId;

use crate::RepositoryError;

#[async_trait]
pub trait SessionsRepository: Send + Sync {
    async fn create(
        &self,
        token_hash: &str,
        user_id: UserId,
        ttl: Duration,
    ) -> Result<(), RepositoryError>;
    async fn find_user(&self, token_hash: &str) -> Result<Option<UserId>, RepositoryError>;
    async fn delete(&self, token_hash: &str) -> Result<(), RepositoryError>;
}
