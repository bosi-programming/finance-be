mod utils;

use axum::extract::{Query, State};

use crate::{ApiError, ApiState};

use utils::{CONFIRMED, ConfirmQuery};

pub(crate) async fn confirm(
    State(state): State<ApiState>,
    Query(query): Query<ConfirmQuery>,
) -> Result<&'static str, ApiError> {
    state.accounts.confirm(&query.token).await?;
    Ok(CONFIRMED)
}
