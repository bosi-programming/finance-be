use std::fmt::Write;

use finance_http::{OPEN_ROUTES, mounted_routes};
use infra::{SmtpConfig, SmtpSecurity};
use reqwest::{Client, StatusCode};
use serde_json::{Value, json};
use server::{Config, build_app};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use testcontainers_modules::postgres::Postgres;
use testcontainers_modules::testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers_modules::testcontainers::runners::AsyncRunner;
use testcontainers_modules::testcontainers::{ContainerAsync, GenericImage, ImageExt};

struct Stack {
    _postgres: ContainerAsync<Postgres>,
    _mailpit: ContainerAsync<GenericImage>,
    base: String,
    mail_api: String,
    database_url: String,
}

async fn stack() -> Stack {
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

async fn confirm_link(stack: &Stack) -> String {
    let list: Value = reqwest::get(format!("{}/messages", stack.mail_api))
        .await
        .expect("list")
        .json()
        .await
        .expect("json");
    let id = list["messages"][0]["ID"].as_str().expect("id").to_owned();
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

fn credentials() -> Value {
    json!({ "email": "ana@example.com", "password": "correct horse" })
}

#[tokio::test]
async fn sign_up_confirm_log_in_and_log_out() {
    let stack = stack().await;
    let client = Client::new();

    let created = client
        .post(format!("{}/accounts", stack.base))
        .json(&credentials())
        .send()
        .await
        .expect("sign up");
    assert_eq!(created.status(), StatusCode::CREATED);

    let early = client
        .post(format!("{}/sessions", stack.base))
        .json(&credentials())
        .send()
        .await
        .expect("early log in");
    assert_eq!(early.status(), StatusCode::FORBIDDEN);

    let confirmed = client
        .get(confirm_link(&stack).await)
        .send()
        .await
        .expect("confirm");
    assert_eq!(confirmed.status(), StatusCode::OK);

    let session: Value = client
        .post(format!("{}/sessions", stack.base))
        .json(&credentials())
        .send()
        .await
        .expect("log in")
        .json()
        .await
        .expect("token json");
    let token = session["token"].as_str().expect("token").to_owned();

    let current = client
        .get(format!("{}/sessions/current", stack.base))
        .bearer_auth(&token)
        .send()
        .await
        .expect("current");
    assert_eq!(current.status(), StatusCode::OK);

    let logged_out = client
        .delete(format!("{}/sessions", stack.base))
        .bearer_auth(&token)
        .send()
        .await
        .expect("log out");
    assert_eq!(logged_out.status(), StatusCode::NO_CONTENT);

    let after = client
        .get(format!("{}/sessions/current", stack.base))
        .bearer_auth(&token)
        .send()
        .await
        .expect("current after log out");
    assert_eq!(after.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn every_closed_route_refuses_no_token_and_an_expired_token() {
    let stack = stack().await;
    let pool = PgPool::connect(&stack.database_url).await.expect("pool");
    let user_id: i64 = sqlx::query_scalar(
        "insert into users (email, password_hash, confirmed_at) values ('old@example.com', 'x', now()) returning id",
    )
    .fetch_one(&pool)
    .await
    .expect("user");
    let expired = "expired-token";
    let hash = Sha256::digest(expired.as_bytes())
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        });
    sqlx::query(
        "insert into sessions (token_hash, user_id, expires_at) values ($1, $2, now() - interval '1 minute')",
    )
    .bind(&hash)
    .bind(user_id)
    .execute(&pool)
    .await
    .expect("expired session");

    let client = Client::new();
    let closed: Vec<_> = mounted_routes()
        .into_iter()
        .filter(|route| !OPEN_ROUTES.contains(route))
        .collect();
    assert!(!closed.is_empty());
    for (method, path) in closed {
        let url = format!("{}{path}", stack.base);
        let method = reqwest::Method::from_bytes(method.as_bytes()).expect("method");
        let bare = client
            .request(method.clone(), &url)
            .send()
            .await
            .expect("no token");
        assert_eq!(bare.status(), StatusCode::UNAUTHORIZED, "{method} {path}");
        let old = client
            .request(method.clone(), &url)
            .bearer_auth(expired)
            .send()
            .await
            .expect("expired token");
        assert_eq!(old.status(), StatusCode::UNAUTHORIZED, "{method} {path}");
    }
}
