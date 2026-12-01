use async_trait::async_trait;
use domain::UserId;

use crate::{RepositoryError, UserRecord};

#[async_trait]
pub trait UsersRepository: Send + Sync {
    async fn create(&self, email: &str, password_hash: &str) -> Result<UserId, RepositoryError>;
    async fn find_by_email(&self, email: &str) -> Result<Option<UserRecord>, RepositoryError>;
    async fn confirm(&self, id: UserId) -> Result<(), RepositoryError>;
}
