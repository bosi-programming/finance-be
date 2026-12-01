use std::sync::Mutex;

use async_trait::async_trait;

use crate::{EmailError, EmailSender};

#[derive(Default)]
pub(crate) struct FakeEmailSender {
    pub(crate) sent: Mutex<Vec<(String, String)>>,
}

#[async_trait]
impl EmailSender for FakeEmailSender {
    async fn send_confirmation(&self, to: &str, token: &str) -> Result<(), EmailError> {
        self.sent
            .lock()
            .expect("lock")
            .push((to.to_owned(), token.to_owned()));
        Ok(())
    }
}
