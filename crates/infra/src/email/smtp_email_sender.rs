mod utils;

use application::{EmailError, EmailSender};
use async_trait::async_trait;
use lettre::message::Mailbox;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::SmtpConfig;

use utils::{SUBJECT, body, transport};

pub struct SmtpEmailSender {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
    confirm_url: String,
}

impl SmtpEmailSender {
    pub fn new(config: SmtpConfig) -> Result<Self, EmailError> {
        let from = config
            .from
            .parse()
            .map_err(|error| EmailError(format!("bad sender: {error}")))?;
        Ok(Self {
            transport: transport(&config)?,
            from,
            confirm_url: config.confirm_url,
        })
    }
}

#[async_trait]
impl EmailSender for SmtpEmailSender {
    async fn send_confirmation(&self, to: &str, token: &str) -> Result<(), EmailError> {
        let to: Mailbox = to
            .parse()
            .map_err(|error| EmailError(format!("bad recipient: {error}")))?;
        let message = Message::builder()
            .from(self.from.clone())
            .to(to)
            .subject(SUBJECT)
            .body(body(&self.confirm_url, token))
            .map_err(|error| EmailError(error.to_string()))?;
        self.transport
            .send(message)
            .await
            .map_err(|error| EmailError(error.to_string()))?;
        Ok(())
    }
}
