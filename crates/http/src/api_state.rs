use std::sync::Arc;

use application::{AccountsService, AppStatesService};

#[derive(Clone)]
pub struct ApiState {
    pub(crate) accounts: Arc<dyn AccountsService>,
    pub(crate) app_states: Arc<dyn AppStatesService>,
}

impl ApiState {
    pub fn new(accounts: Arc<dyn AccountsService>, app_states: Arc<dyn AppStatesService>) -> Self {
        Self {
            accounts,
            app_states,
        }
    }
}
