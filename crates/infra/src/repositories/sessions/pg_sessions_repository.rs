use std::time::Duration;

use application::{RepositoryError, SessionsRepository};
use async_trait::async_trait;
use domain::UserId;
use sqlx::PgPool;

use crate::repositories::storage_error;

#[derive(Clone)]
pub struct PgSessionsRepository {
    pool: PgPool,
}

impl PgSessionsRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SessionsRepository for PgSessionsRepository {
    async fn create(
        &self,
        token_hash: &str,
        user_id: UserId,
        ttl: Duration,
    ) -> Result<(), RepositoryError> {
        sqlx::query(
            "insert into sessions (token_hash, user_id, expires_at) \
             values ($1, $2, clock_timestamp() + make_interval(secs => $3))",
        )
        .bind(token_hash)
        .bind(user_id.0)
        .bind(ttl.as_secs_f64())
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(())
    }

    async fn find_user(&self, token_hash: &str) -> Result<Option<UserId>, RepositoryError> {
        let id: Option<i64> = sqlx::query_scalar(
            "select user_id from sessions where token_hash = $1 and expires_at > clock_timestamp()",
        )
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(id.map(UserId))
    }

    async fn delete(&self, token_hash: &str) -> Result<(), RepositoryError> {
        sqlx::query("delete from sessions where token_hash = $1")
            .bind(token_hash)
            .execute(&self.pool)
            .await
            .map_err(storage_error)?;
        Ok(())
    }
}
