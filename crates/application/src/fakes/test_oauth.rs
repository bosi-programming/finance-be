use std::sync::Arc;

use crate::fakes::FakeOAuthRepositories;
use crate::{AuthorizeRequest, OAuth, OAuthService};

pub(crate) mod utils;

use utils::{CHALLENGE, REDIRECT};

pub(crate) struct TestOAuth {
    pub(crate) oauth: OAuth,
    pub(crate) repositories: Arc<FakeOAuthRepositories>,
}

impl TestOAuth {
    pub(crate) fn new() -> Self {
        let repositories = Arc::new(FakeOAuthRepositories::default());
        Self {
            oauth: OAuth::new(
                repositories.clone(),
                repositories.clone(),
                repositories.clone(),
            ),
            repositories,
        }
    }

    pub(crate) async fn client_id(&self) -> String {
        self.oauth
            .register_client(vec![REDIRECT.to_owned()])
            .await
            .expect("register")
            .client_id
    }

    pub(crate) fn request(client_id: &str) -> AuthorizeRequest {
        AuthorizeRequest {
            client_id: client_id.to_owned(),
            redirect_uri: REDIRECT.to_owned(),
            code_challenge: CHALLENGE.to_owned(),
            code_challenge_method: "S256".to_owned(),
        }
    }
}
