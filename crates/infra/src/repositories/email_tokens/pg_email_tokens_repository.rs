use std::time::Duration;

use application::{EmailTokensRepository, RepositoryError};
use async_trait::async_trait;
use domain::UserId;
use sqlx::PgPool;

use crate::repositories::storage_error;

#[derive(Clone)]
pub struct PgEmailTokensRepository {
    pool: PgPool,
}

impl PgEmailTokensRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl EmailTokensRepository for PgEmailTokensRepository {
    async fn create(
        &self,
        token_hash: &str,
        user_id: UserId,
        ttl: Duration,
    ) -> Result<(), RepositoryError> {
        sqlx::query(
            "insert into email_tokens (token_hash, user_id, expires_at) \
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

    async fn take(&self, token_hash: &str) -> Result<Option<UserId>, RepositoryError> {
        let row: Option<(i64, bool)> = sqlx::query_as(
            "delete from email_tokens where token_hash = $1 \
             returning user_id, expires_at > clock_timestamp()",
        )
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(row.and_then(|(id, live)| live.then_some(UserId(id))))
    }
}
