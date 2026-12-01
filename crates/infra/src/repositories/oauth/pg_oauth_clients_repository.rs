use application::{OAuthClient, OAuthClientsRepository, RepositoryError};
use async_trait::async_trait;
use sqlx::PgPool;

use crate::repositories::storage_error;

#[derive(Clone)]
pub struct PgOAuthClientsRepository {
    pool: PgPool,
}

impl PgOAuthClientsRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl OAuthClientsRepository for PgOAuthClientsRepository {
    async fn create(&self, client: &OAuthClient) -> Result<(), RepositoryError> {
        sqlx::query("insert into oauth_clients (client_id, redirect_uris) values ($1, $2)")
            .bind(&client.client_id)
            .bind(&client.redirect_uris)
            .execute(&self.pool)
            .await
            .map_err(storage_error)?;
        Ok(())
    }

    async fn find(&self, client_id: &str) -> Result<Option<OAuthClient>, RepositoryError> {
        let row: Option<(String, Vec<String>)> = sqlx::query_as(
            "select client_id, redirect_uris from oauth_clients where client_id = $1",
        )
        .bind(client_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(row.map(|(client_id, redirect_uris)| OAuthClient {
            client_id,
            redirect_uris,
        }))
    }
}
