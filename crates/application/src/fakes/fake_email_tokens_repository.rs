use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use domain::UserId;

use crate::{EmailTokensRepository, RepositoryError};

#[derive(Default)]
pub(crate) struct FakeEmailTokensRepository {
    pub(crate) rows: Mutex<HashMap<String, UserId>>,
}

#[async_trait]
impl EmailTokensRepository for FakeEmailTokensRepository {
    async fn create(
        &self,
        token_hash: &str,
        user_id: UserId,
        _ttl: Duration,
    ) -> Result<(), RepositoryError> {
        self.rows
            .lock()
            .expect("lock")
            .insert(token_hash.to_owned(), user_id);
        Ok(())
    }

    async fn take(&self, token_hash: &str) -> Result<Option<UserId>, RepositoryError> {
        Ok(self.rows.lock().expect("lock").remove(token_hash))
    }
}
