use application::RepositoryError;

pub(crate) fn storage_error(error: sqlx::Error) -> RepositoryError {
    match error {
        sqlx::Error::Database(database) if database.is_unique_violation() => {
            RepositoryError::Conflict
        }
        other => RepositoryError::Storage(other.to_string()),
    }
}
