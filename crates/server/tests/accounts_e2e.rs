#[allow(dead_code)]
mod support;

use finance_http::{OPEN_ROUTES, mounted_routes};
use reqwest::{Client, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::{confirm_link, sha256_hex, stack};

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
    let hash = sha256_hex(expired);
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

#[tokio::test]
async fn the_front_origin_passes_the_cors_preflight() {
    let stack = stack().await;
    let response = Client::new()
        .request(
            reqwest::Method::OPTIONS,
            format!("{}/app-state", stack.base),
        )
        .header("origin", "https://finance.felipebosi.com")
        .header("access-control-request-method", "PUT")
        .header(
            "access-control-request-headers",
            "authorization,content-type",
        )
        .send()
        .await
        .expect("preflight");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()["access-control-allow-origin"],
        "https://finance.felipebosi.com"
    );

    let other = Client::new()
        .request(
            reqwest::Method::OPTIONS,
            format!("{}/app-state", stack.base),
        )
        .header("origin", "https://evil.example.com")
        .header("access-control-request-method", "PUT")
        .send()
        .await
        .expect("preflight");
    assert!(other.headers().get("access-control-allow-origin").is_none());
}
