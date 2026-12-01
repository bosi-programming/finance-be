use std::sync::Arc;

use application::AccountsService;

#[derive(Clone)]
pub struct ApiState {
    pub(crate) accounts: Arc<dyn AccountsService>,
}

impl ApiState {
    pub fn new(accounts: Arc<dyn AccountsService>) -> Self {
        Self { accounts }
    }
}
