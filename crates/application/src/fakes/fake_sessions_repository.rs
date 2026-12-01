use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use domain::UserId;

use crate::{RepositoryError, SessionsRepository};

#[derive(Default)]
pub(crate) struct FakeSessionsRepository {
    pub(crate) rows: Mutex<HashMap<String, UserId>>,
}

#[async_trait]
impl SessionsRepository for FakeSessionsRepository {
    async fn create(
        &self,
        token_hash: &str,
        user_id: UserId,
        ttl: Duration,
    ) -> Result<(), RepositoryError> {
        if !ttl.is_zero() {
            self.rows
                .lock()
                .expect("lock")
                .insert(token_hash.to_owned(), user_id);
        }
        Ok(())
    }

    async fn find_user(&self, token_hash: &str) -> Result<Option<UserId>, RepositoryError> {
        Ok(self.rows.lock().expect("lock").get(token_hash).copied())
    }

    async fn delete(&self, token_hash: &str) -> Result<(), RepositoryError> {
        self.rows.lock().expect("lock").remove(token_hash);
        Ok(())
    }
}
