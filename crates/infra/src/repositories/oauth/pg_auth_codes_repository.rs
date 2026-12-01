use std::time::Duration;

use application::{AuthCodeRecord, AuthCodesRepository, RepositoryError};
use async_trait::async_trait;
use domain::UserId;
use sqlx::PgPool;

use crate::repositories::storage_error;

#[derive(Clone)]
pub struct PgAuthCodesRepository {
    pool: PgPool,
}

impl PgAuthCodesRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AuthCodesRepository for PgAuthCodesRepository {
    async fn create(
        &self,
        code_hash: &str,
        record: &AuthCodeRecord,
        ttl: Duration,
    ) -> Result<(), RepositoryError> {
        sqlx::query(
            "insert into auth_codes (code_hash, client_id, user_id, code_challenge, redirect_uri, expires_at) \
             values ($1, $2, $3, $4, $5, clock_timestamp() + make_interval(secs => $6))",
        )
        .bind(code_hash)
        .bind(&record.client_id)
        .bind(record.user_id.0)
        .bind(&record.code_challenge)
        .bind(&record.redirect_uri)
        .bind(ttl.as_secs_f64())
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(())
    }

    async fn take(&self, code_hash: &str) -> Result<Option<AuthCodeRecord>, RepositoryError> {
        let row: Option<(String, i64, String, String, bool)> = sqlx::query_as(
            "delete from auth_codes where code_hash = $1 \
             returning client_id, user_id, code_challenge, redirect_uri, expires_at > clock_timestamp()",
        )
        .bind(code_hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(
            row.and_then(|(client_id, user_id, code_challenge, redirect_uri, live)| {
                live.then_some(AuthCodeRecord {
                    client_id,
                    user_id: UserId(user_id),
                    code_challenge,
                    redirect_uri,
                })
            }),
        )
    }
}
