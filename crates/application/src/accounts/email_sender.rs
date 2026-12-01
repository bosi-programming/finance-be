use async_trait::async_trait;

use crate::EmailError;

#[async_trait]
pub trait EmailSender: Send + Sync {
    async fn send_confirmation(&self, to: &str, token: &str) -> Result<(), EmailError>;
}
