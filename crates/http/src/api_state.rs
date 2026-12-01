use std::sync::Arc;

use application::{AccountsService, AppStatesService, OAuthService};

#[derive(Clone)]
pub struct ApiState {
    pub(crate) accounts: Arc<dyn AccountsService>,
    pub(crate) app_states: Arc<dyn AppStatesService>,
    pub(crate) oauth: Arc<dyn OAuthService>,
    pub(crate) public_url: Arc<str>,
}

impl ApiState {
    pub fn new(
        accounts: Arc<dyn AccountsService>,
        app_states: Arc<dyn AppStatesService>,
        oauth: Arc<dyn OAuthService>,
        public_url: &str,
    ) -> Self {
        Self {
            accounts,
            app_states,
            oauth,
            public_url: Arc::from(public_url.trim_end_matches('/')),
        }
    }

    pub(crate) fn url(&self, path: &str) -> String {
        format!("{}{path}", self.public_url)
    }
}
