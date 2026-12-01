use axum::body::Body;
use axum::http::{Request, StatusCode, header};

use crate::fakes::send;

const QUERY: &str = "response_type=code&client_id=client-1&redirect_uri=http%3A%2F%2F127.0.0.1%3A3333%2Fcb&code_challenge=abc&code_challenge_method=S256&state=xyz";

#[tokio::test]
async fn the_form_keeps_the_request_in_hidden_fields() {
    let (status, body) = send(
        Request::get(format!("/oauth/authorize?{QUERY}"))
            .body(Body::empty())
            .expect("request"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains(r#"name="client_id" value="client-1""#),
        "{body}"
    );
    assert!(body.contains(r#"name="state" value="xyz""#), "{body}");
    assert!(body.contains(r#"type="password""#), "{body}");
}

#[tokio::test]
async fn an_unknown_client_gets_an_error_page_and_no_redirect() {
    let (status, body) = send(
        Request::get(format!(
            "/oauth/authorize?{}",
            QUERY.replace("client-1", "nope")
        ))
        .body(Body::empty())
        .expect("request"),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("unknown client"), "{body}");
}

#[tokio::test]
async fn right_credentials_redirect_with_the_code_and_state() {
    let app = crate::router(crate::ApiState::new(
        std::sync::Arc::new(crate::fakes::FakeAccounts),
        std::sync::Arc::new(crate::fakes::FakeAppStates::default()),
        std::sync::Arc::new(crate::fakes::FakeOAuth),
        "https://api.test",
    ));
    let response = tower::ServiceExt::oneshot(
        app,
        Request::post("/oauth/authorize")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(format!(
                "{QUERY}&email=ana%40example.com&password=correct+horse"
            )))
            .expect("request"),
    )
    .await
    .expect("response");
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        response.headers()[header::LOCATION],
        "http://127.0.0.1:3333/cb?code=code-1&state=xyz"
    );
}

#[tokio::test]
async fn wrong_credentials_show_the_form_again() {
    let (status, body) = send(
        Request::post("/oauth/authorize")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(format!(
                "{QUERY}&email=ana%40example.com&password=wrong"
            )))
            .expect("request"),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.contains("Wrong email or password"), "{body}");
    assert!(body.contains(r#"name="state" value="xyz""#), "{body}");
}
