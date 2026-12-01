#[allow(dead_code)]
mod support;

use reqwest::redirect::Policy;
use reqwest::{Client, StatusCode, header};
use serde_json::{Value, json};
use support::{logged_in, stack};

const VERIFIER: &str = "dBjftJeZ4CVP-mJ92K27uhbUJU1p1r_wW1gFWFOEjXk";
const CHALLENGE: &str = "ngF5GsXcbwljx6u133FFr3Xht9xooA_DuaX_3QwODtc";
const REDIRECT: &str = "http://127.0.0.1:3333/callback";

fn no_redirects() -> Client {
    Client::builder()
        .redirect(Policy::none())
        .build()
        .expect("client")
}

async fn register(base: &str) -> String {
    let response = Client::new()
        .post(format!("{base}/oauth/register"))
        .json(&json!({ "redirect_uris": [REDIRECT], "client_name": "e2e" }))
        .send()
        .await
        .expect("register");
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = response.json().await.expect("json");
    body["client_id"].as_str().expect("client_id").to_owned()
}

async fn code_for(base: &str, client_id: &str, email: &str) -> String {
    let client = no_redirects();
    let form = client
        .get(format!("{base}/oauth/authorize"))
        .query(&[
            ("response_type", "code"),
            ("client_id", client_id),
            ("redirect_uri", REDIRECT),
            ("code_challenge", CHALLENGE),
            ("code_challenge_method", "S256"),
            ("state", "s1"),
        ])
        .send()
        .await
        .expect("form");
    assert_eq!(form.status(), StatusCode::OK);
    let submitted = client
        .post(format!("{base}/oauth/authorize"))
        .form(&[
            ("response_type", "code"),
            ("client_id", client_id),
            ("redirect_uri", REDIRECT),
            ("code_challenge", CHALLENGE),
            ("code_challenge_method", "S256"),
            ("state", "s1"),
            ("email", email),
            ("password", "correct horse"),
        ])
        .send()
        .await
        .expect("submit");
    assert_eq!(submitted.status(), StatusCode::SEE_OTHER);
    let location = submitted.headers()[header::LOCATION]
        .to_str()
        .expect("location")
        .to_owned();
    assert!(location.starts_with(REDIRECT), "{location}");
    assert!(location.contains("state=s1"), "{location}");
    let code = location
        .split(['?', '&'])
        .find_map(|part| part.strip_prefix("code="))
        .expect("code");
    code.to_owned()
}

async fn exchange(base: &str, client_id: &str, code: &str, verifier: &str) -> reqwest::Response {
    Client::new()
        .post(format!("{base}/oauth/token"))
        .form(&[
            ("grant_type", "authorization_code"),
            ("client_id", client_id),
            ("code", code),
            ("redirect_uri", REDIRECT),
            ("code_verifier", verifier),
        ])
        .send()
        .await
        .expect("token")
}

#[tokio::test]
async fn register_authorize_exchange_and_call_a_protected_route() {
    let stack = stack().await;
    logged_in(&stack, 0, "ana@example.com").await;
    let metadata: Value = reqwest::get(format!(
        "{}/.well-known/oauth-authorization-server",
        stack.base
    ))
    .await
    .expect("metadata")
    .json()
    .await
    .expect("json");
    assert_eq!(metadata["code_challenge_methods_supported"][0], "S256");

    let client_id = register(&stack.base).await;
    let code = code_for(&stack.base, &client_id, "ana@example.com").await;
    let response = exchange(&stack.base, &client_id, &code, VERIFIER).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response.json().await.expect("json");
    let token = body["access_token"].as_str().expect("token");

    let current = Client::new()
        .get(format!("{}/sessions/current", stack.base))
        .bearer_auth(token)
        .send()
        .await
        .expect("current");
    assert_eq!(current.status(), StatusCode::OK);

    let again = exchange(&stack.base, &client_id, &code, VERIFIER).await;
    assert_eq!(again.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_wrong_code_verifier_gets_no_token() {
    let stack = stack().await;
    logged_in(&stack, 0, "ana@example.com").await;
    let client_id = register(&stack.base).await;
    let code = code_for(&stack.base, &client_id, "ana@example.com").await;
    let response = exchange(
        &stack.base,
        &client_id,
        &code,
        "wrong-verifier-wrong-verifier-wrong-verifier",
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["error"], "invalid_grant");
    assert!(body.get("access_token").is_none());
}

#[tokio::test]
async fn a_call_with_no_token_names_the_resource_metadata() {
    let stack = stack().await;
    let response = Client::new()
        .get(format!("{}/app-state", stack.base))
        .send()
        .await
        .expect("get");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response.headers()[header::WWW_AUTHENTICATE],
        format!(
            r#"Bearer resource_metadata="{}/.well-known/oauth-protected-resource""#,
            stack.base
        )
    );
}
