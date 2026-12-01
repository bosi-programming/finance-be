#[cfg(test)]
mod tests;

use domain::{AppState, UserId};

use crate::app_state::validate_app_state;
use crate::{AppStateError, AppStates, StoredAppState};

pub(crate) async fn save_app_state(
    app_states: &AppStates,
    user_id: UserId,
    state: AppState,
) -> Result<StoredAppState, AppStateError> {
    validate_app_state(&state).map_err(AppStateError::Invalid)?;
    Ok(app_states.repository.save(user_id, &state).await?)
}
