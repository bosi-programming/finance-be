use application::{AppStateRepository, RepositoryError, StoredAppState};
use async_trait::async_trait;
use domain::{AppState, UserId};
use sqlx::PgPool;
use sqlx::types::Json;

use crate::repositories::storage_error;

const UPDATED_AT: &str =
    r#"to_char(updated_at at time zone 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')"#;

#[derive(Clone)]
pub struct PgAppStateRepository {
    pool: PgPool,
}

impl PgAppStateRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AppStateRepository for PgAppStateRepository {
    async fn get(&self, user_id: UserId) -> Result<Option<StoredAppState>, RepositoryError> {
        let row: Option<(Json<AppState>, String)> = sqlx::query_as(&format!(
            "select state, {UPDATED_AT} from app_states where user_id = $1"
        ))
        .bind(user_id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(row.map(|(Json(state), updated_at)| StoredAppState { state, updated_at }))
    }

    async fn save(
        &self,
        user_id: UserId,
        state: &AppState,
    ) -> Result<StoredAppState, RepositoryError> {
        let updated_at: String = sqlx::query_scalar(&format!(
            "insert into app_states (user_id, state, updated_at) values ($1, $2, clock_timestamp()) \
             on conflict (user_id) do update set state = excluded.state, updated_at = excluded.updated_at \
             returning {UPDATED_AT}"
        ))
        .bind(user_id.0)
        .bind(Json(state))
        .fetch_one(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(StoredAppState {
            state: state.clone(),
            updated_at,
        })
    }
}
