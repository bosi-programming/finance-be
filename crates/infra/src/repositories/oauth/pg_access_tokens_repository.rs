use std::time::Duration;

use application::{AccessTokensRepository, RepositoryError};
use async_trait::async_trait;
use domain::UserId;
use sqlx::PgPool;

use crate::repositories::storage_error;

#[derive(Clone)]
pub struct PgAccessTokensRepository {
    pool: PgPool,
}

impl PgAccessTokensRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AccessTokensRepository for PgAccessTokensRepository {
    async fn create(
        &self,
        token_hash: &str,
        client_id: &str,
        user_id: UserId,
        ttl: Duration,
    ) -> Result<(), RepositoryError> {
        sqlx::query(
            "insert into access_tokens (token_hash, client_id, user_id, expires_at) \
             values ($1, $2, $3, clock_timestamp() + make_interval(secs => $4))",
        )
        .bind(token_hash)
        .bind(client_id)
        .bind(user_id.0)
        .bind(ttl.as_secs_f64())
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(())
    }

    async fn find_user(&self, token_hash: &str) -> Result<Option<UserId>, RepositoryError> {
        let id: Option<i64> = sqlx::query_scalar(
            "select user_id from access_tokens where token_hash = $1 and expires_at > clock_timestamp()",
        )
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(id.map(UserId))
    }
}
