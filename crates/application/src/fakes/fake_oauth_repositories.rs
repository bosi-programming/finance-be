use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use domain::UserId;

use crate::{
    AccessTokensRepository, AuthCodeRecord, AuthCodesRepository, OAuthClient,
    OAuthClientsRepository, RepositoryError,
};

#[derive(Default)]
pub(crate) struct FakeOAuthRepositories {
    pub(crate) clients: Mutex<HashMap<String, OAuthClient>>,
    pub(crate) codes: Mutex<HashMap<String, AuthCodeRecord>>,
    pub(crate) tokens: Mutex<HashMap<String, UserId>>,
}

#[async_trait]
impl OAuthClientsRepository for FakeOAuthRepositories {
    async fn create(&self, client: &OAuthClient) -> Result<(), RepositoryError> {
        self.clients
            .lock()
            .expect("lock")
            .insert(client.client_id.clone(), client.clone());
        Ok(())
    }

    async fn find(&self, client_id: &str) -> Result<Option<OAuthClient>, RepositoryError> {
        Ok(self.clients.lock().expect("lock").get(client_id).cloned())
    }
}

#[async_trait]
impl AuthCodesRepository for FakeOAuthRepositories {
    async fn create(
        &self,
        code_hash: &str,
        record: &AuthCodeRecord,
        _ttl: Duration,
    ) -> Result<(), RepositoryError> {
        self.codes
            .lock()
            .expect("lock")
            .insert(code_hash.to_owned(), record.clone());
        Ok(())
    }

    async fn take(&self, code_hash: &str) -> Result<Option<AuthCodeRecord>, RepositoryError> {
        Ok(self.codes.lock().expect("lock").remove(code_hash))
    }
}

#[async_trait]
impl AccessTokensRepository for FakeOAuthRepositories {
    async fn create(
        &self,
        token_hash: &str,
        _client_id: &str,
        user_id: UserId,
        ttl: Duration,
    ) -> Result<(), RepositoryError> {
        if !ttl.is_zero() {
            self.tokens
                .lock()
                .expect("lock")
                .insert(token_hash.to_owned(), user_id);
        }
        Ok(())
    }

    async fn find_user(&self, token_hash: &str) -> Result<Option<UserId>, RepositoryError> {
        Ok(self.tokens.lock().expect("lock").get(token_hash).copied())
    }
}
