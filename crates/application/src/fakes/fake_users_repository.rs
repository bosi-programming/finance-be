use std::sync::Mutex;

use async_trait::async_trait;
use domain::UserId;

use crate::{RepositoryError, UserRecord, UsersRepository};

#[derive(Default)]
pub(crate) struct FakeUsersRepository {
    pub(crate) rows: Mutex<Vec<UserRecord>>,
}

#[async_trait]
impl UsersRepository for FakeUsersRepository {
    async fn create(&self, email: &str, password_hash: &str) -> Result<UserId, RepositoryError> {
        let mut rows = self.rows.lock().expect("lock");
        if rows.iter().any(|row| row.email == email) {
            return Err(RepositoryError::Conflict);
        }
        let id = UserId(i64::try_from(rows.len()).expect("small") + 1);
        rows.push(UserRecord {
            id,
            email: email.to_owned(),
            password_hash: password_hash.to_owned(),
            confirmed: false,
        });
        Ok(id)
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<UserRecord>, RepositoryError> {
        let rows = self.rows.lock().expect("lock");
        Ok(rows.iter().find(|row| row.email == email).cloned())
    }

    async fn confirm(&self, id: UserId) -> Result<(), RepositoryError> {
        let mut rows = self.rows.lock().expect("lock");
        if let Some(row) = rows.iter_mut().find(|row| row.id == id) {
            row.confirmed = true;
        }
        Ok(())
    }
}
