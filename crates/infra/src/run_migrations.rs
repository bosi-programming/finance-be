use application::RepositoryError;
use sqlx::PgPool;

pub async fn run_migrations(pool: &PgPool) -> Result<(), RepositoryError> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .map_err(|error| RepositoryError::Storage(error.to_string()))
}
