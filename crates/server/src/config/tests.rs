use std::collections::HashMap;

use infra::SmtpSecurity;

use crate::Config;

fn vars(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn defaults_fill_everything_but_the_secrets() {
    let env = vars(&[
        ("DATABASE_URL", "postgres://db"),
        ("SMTP_HOST", "smtp.hostinger.com"),
        ("SMTP_PASSWORD", "secret"),
    ]);
    let config = Config::from_vars(|key| env.get(key).cloned()).expect("config");
    assert_eq!(config.database_url, "postgres://db");
    assert_eq!(config.bind_addr, "0.0.0.0:8080");
    assert_eq!(config.smtp.port, 465);
    assert_eq!(config.smtp.security, SmtpSecurity::Tls);
    assert_eq!(config.smtp.username, "contato@felipebosi.com");
    assert_eq!(config.smtp.from, "Finance <contato@felipebosi.com>");
    assert_eq!(
        config.smtp.confirm_url,
        "https://finance-api.felipebosi.com/accounts/confirm"
    );
}

#[test]
fn a_missing_secret_is_an_error() {
    let env = vars(&[("DATABASE_URL", "postgres://db")]);
    let error = Config::from_vars(|key| env.get(key).cloned()).expect_err("error");
    assert!(error.to_string().contains("SMTP_HOST"), "{error}");
}

#[test]
fn smtp_security_and_port_can_change() {
    let env = vars(&[
        ("DATABASE_URL", "postgres://db"),
        ("SMTP_HOST", "localhost"),
        ("SMTP_PASSWORD", "x"),
        ("SMTP_PORT", "1025"),
        ("SMTP_SECURITY", "none"),
    ]);
    let config = Config::from_vars(|key| env.get(key).cloned()).expect("config");
    assert_eq!(config.smtp.port, 1025);
    assert_eq!(config.smtp.security, SmtpSecurity::None);
}
