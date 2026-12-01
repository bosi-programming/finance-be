#[cfg(test)]
mod tests;

use domain::UserId;

use crate::{AppStateError, AppStates, StoredAppState};

pub(crate) async fn get_app_state(
    app_states: &AppStates,
    user_id: UserId,
) -> Result<StoredAppState, AppStateError> {
    app_states
        .repository
        .get(user_id)
        .await?
        .ok_or(AppStateError::NotFound)
}
