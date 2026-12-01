use std::sync::Arc;

use application::{AccountsService, AppStatesService, OAuthService};

#[derive(Clone)]
pub struct McpState {
    pub accounts: Arc<dyn AccountsService>,
    pub oauth: Arc<dyn OAuthService>,
    pub app_states: Arc<dyn AppStatesService>,
    pub public_url: String,
}
