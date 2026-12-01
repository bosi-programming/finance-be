use async_trait::async_trait;

use crate::{OAuthClient, RepositoryError};

#[async_trait]
pub trait OAuthClientsRepository: Send + Sync {
    async fn create(&self, client: &OAuthClient) -> Result<(), RepositoryError>;
    async fn find(&self, client_id: &str) -> Result<Option<OAuthClient>, RepositoryError>;
}
