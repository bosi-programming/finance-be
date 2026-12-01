use std::fmt::Write;

use infra::{SmtpConfig, SmtpSecurity};
use reqwest::{Client, StatusCode};
use serde_json::{Value, json};
use server::{Config, build_app};
use sha2::{Digest, Sha256};
use testcontainers_modules::postgres::Postgres;
use testcontainers_modules::testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers_modules::testcontainers::runners::AsyncRunner;
use testcontainers_modules::testcontainers::{ContainerAsync, GenericImage, ImageExt};

pub(crate) struct Stack {
    _postgres: ContainerAsync<Postgres>,
    _mailpit: ContainerAsync<GenericImage>,
    pub(crate) base: String,
    pub(crate) mail_api: String,
    pub(crate) database_url: String,
}

pub(crate) async fn stack() -> Stack {
    let postgres = Postgres::default().start().await.expect("postgres");
    let pg_port = postgres.get_host_port_ipv4(5432).await.expect("pg port");
    let mailpit = GenericImage::new("axllent/mailpit", "v1.27")
        .with_exposed_port(1025.tcp())
        .with_exposed_port(8025.tcp())
        .with_wait_for(WaitFor::message_on_stdout("accessible via"))
        .with_env_var("MP_SMTP_AUTH_ACCEPT_ANY", "1")
        .with_env_var("MP_SMTP_AUTH_ALLOW_INSECURE", "1")
        .start()
        .await
        .expect("mailpit");
    let smtp_port = mailpit.get_host_port_ipv4(1025).await.expect("smtp port");
    let api_port = mailpit.get_host_port_ipv4(8025).await.expect("api port");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let database_url = format!("postgres://postgres:postgres@127.0.0.1:{pg_port}/postgres");
    let config = Config {
        database_url: database_url.clone(),
        bind_addr: String::new(),
        smtp: SmtpConfig {
            host: "127.0.0.1".to_owned(),
            port: smtp_port,
            security: SmtpSecurity::None,
            username: "contato@felipebosi.com".to_owned(),
            password: "secret".to_owned(),
            from: "Finance <contato@felipebosi.com>".to_owned(),
            confirm_url: format!("{base}/accounts/confirm"),
        },
        cors_origins: vec!["https://finance.felipebosi.com".to_owned()],
        public_url: base.clone(),
    };
    let app = build_app(&config).await.expect("app");
    tokio::spawn(async move { axum::serve(listener, app).await });

    Stack {
        _postgres: postgres,
        _mailpit: mailpit,
        base,
        mail_api: format!("http://127.0.0.1:{api_port}/api/v1"),
        database_url,
    }
}

pub(crate) async fn confirm_link(stack: &Stack) -> String {
    confirm_link_at(stack, 0).await
}

pub(crate) async fn confirm_link_at(stack: &Stack, index: usize) -> String {
    let list: Value = reqwest::get(format!("{}/messages", stack.mail_api))
        .await
        .expect("list")
        .json()
        .await
        .expect("json");
    let id = list["messages"][index]["ID"]
        .as_str()
        .expect("id")
        .to_owned();
    let message: Value = reqwest::get(format!("{}/message/{id}", stack.mail_api))
        .await
        .expect("message")
        .json()
        .await
        .expect("json");
    let text = message["Text"].as_str().expect("text");
    let start = text.find(&stack.base).expect("link in email");
    text[start..]
        .split_whitespace()
        .next()
        .expect("link")
        .to_owned()
}

pub(crate) fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

pub(crate) async fn logged_in(stack: &Stack, index: usize, email: &str) -> String {
    let client = Client::new();
    let credentials = json!({ "email": email, "password": "correct horse" });
    let created = client
        .post(format!("{}/accounts", stack.base))
        .json(&credentials)
        .send()
        .await
        .expect("sign up");
    assert_eq!(created.status(), StatusCode::CREATED);
    let confirmed = client
        .get(confirm_link_at(stack, index).await)
        .send()
        .await
        .expect("confirm");
    assert_eq!(confirmed.status(), StatusCode::OK);
    let session: Value = client
        .post(format!("{}/sessions", stack.base))
        .json(&credentials)
        .send()
        .await
        .expect("log in")
        .json()
        .await
        .expect("token");
    session["token"].as_str().expect("token").to_owned()
}
