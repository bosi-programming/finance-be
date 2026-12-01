#[cfg(test)]
mod tests;

use anyhow::{Context, Result};
use infra::{SmtpConfig, SmtpSecurity};

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
    pub smtp: SmtpConfig,
    pub cors_origins: Vec<String>,
    pub public_url: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Self::from_vars(|key| std::env::var(key).ok())
    }

    pub fn from_vars(var: impl Fn(&str) -> Option<String>) -> Result<Self> {
        let required = |key: &str| var(key).with_context(|| format!("{key} is not set"));
        let or = |key: &str, default: &str| var(key).unwrap_or_else(|| default.to_owned());
        let security = match or("SMTP_SECURITY", "tls").as_str() {
            "tls" => SmtpSecurity::Tls,
            "starttls" => SmtpSecurity::StartTls,
            "none" => SmtpSecurity::None,
            other => anyhow::bail!("SMTP_SECURITY must be tls, starttls or none, not {other}"),
        };
        let public_url = or("PUBLIC_URL", "https://finance-api.felipebosi.com")
            .trim_end_matches('/')
            .to_owned();
        let cors_origins = or("CORS_ORIGIN", "https://finance.felipebosi.com")
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
            .map(str::to_owned)
            .collect();
        Ok(Self {
            database_url: required("DATABASE_URL")?,
            bind_addr: or("BIND_ADDR", "0.0.0.0:8080"),
            smtp: SmtpConfig {
                host: required("SMTP_HOST")?,
                port: or("SMTP_PORT", "465")
                    .parse()
                    .context("SMTP_PORT must be a port number")?,
                security,
                username: or("SMTP_USERNAME", "contato@felipebosi.com"),
                password: required("SMTP_PASSWORD")?,
                from: or("SMTP_FROM", "Finance <contato@felipebosi.com>"),
                confirm_url: format!("{public_url}/accounts/confirm"),
            },
            cors_origins,
            public_url,
        })
    }
}
