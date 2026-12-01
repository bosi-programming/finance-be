use application::{RepositoryError, UserRecord, UsersRepository};
use async_trait::async_trait;
use domain::UserId;
use sqlx::PgPool;

use crate::repositories::storage_error;

#[derive(Clone)]
pub struct PgUsersRepository {
    pool: PgPool,
}

impl PgUsersRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UsersRepository for PgUsersRepository {
    async fn create(&self, email: &str, password_hash: &str) -> Result<UserId, RepositoryError> {
        let id: i64 = sqlx::query_scalar(
            "insert into users (email, password_hash) values ($1, $2) returning id",
        )
        .bind(email)
        .bind(password_hash)
        .fetch_one(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(UserId(id))
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<UserRecord>, RepositoryError> {
        let row: Option<(i64, String, String, bool)> = sqlx::query_as(
            "select id, email, password_hash, confirmed_at is not null from users where email = $1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(row.map(|(id, email, password_hash, confirmed)| UserRecord {
            id: UserId(id),
            email,
            password_hash,
            confirmed,
        }))
    }

    async fn confirm(&self, id: UserId) -> Result<(), RepositoryError> {
        sqlx::query("update users set confirmed_at = coalesce(confirmed_at, now()) where id = $1")
            .bind(id.0)
            .execute(&self.pool)
            .await
            .map_err(storage_error)?;
        Ok(())
    }
}
