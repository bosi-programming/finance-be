use application::EmailError;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, Tokio1Executor};

use crate::{SmtpConfig, SmtpSecurity};

pub(crate) const SUBJECT: &str = "Confirm your Finance account";

pub(crate) fn body(confirm_url: &str, token: &str) -> String {
    format!(
        "Open this link to confirm your Finance account:\n\n{confirm_url}?token={token}\n\nThe link works for 24 hours. If you did not sign up, ignore this email.\n"
    )
}

pub(crate) fn transport(
    config: &SmtpConfig,
) -> Result<AsyncSmtpTransport<Tokio1Executor>, EmailError> {
    let builder = match config.security {
        SmtpSecurity::Tls => AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host),
        SmtpSecurity::StartTls => {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host)
        }
        SmtpSecurity::None => Ok(AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(
            &config.host,
        )),
    }
    .map_err(|error| EmailError(error.to_string()))?;
    Ok(builder
        .port(config.port)
        .credentials(Credentials::new(
            config.username.clone(),
            config.password.clone(),
        ))
        .build())
}
