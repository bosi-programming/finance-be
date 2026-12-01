use std::time::Duration;

use async_trait::async_trait;

use crate::{AuthCodeRecord, RepositoryError};

#[async_trait]
pub trait AuthCodesRepository: Send + Sync {
    async fn create(
        &self,
        code_hash: &str,
        record: &AuthCodeRecord,
        ttl: Duration,
    ) -> Result<(), RepositoryError>;
    async fn take(&self, code_hash: &str) -> Result<Option<AuthCodeRecord>, RepositoryError>;
}
