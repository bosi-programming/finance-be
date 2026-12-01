use application::{AppStateError, AppStatesService};
use domain::{AppState, UserId};

pub(crate) async fn load_state(
    app_states: &dyn AppStatesService,
    user_id: UserId,
) -> Result<AppState, AppStateError> {
    app_states.get(user_id).await.map(|stored| stored.state)
}
