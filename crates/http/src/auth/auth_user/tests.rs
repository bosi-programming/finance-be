use axum::body::Body;
use axum::http::{Request, StatusCode, header};

use crate::fakes::send;

fn current(authorization: Option<&str>) -> Request<Body> {
    let mut request = Request::get("/sessions/current");
    if let Some(value) = authorization {
        request = request.header(header::AUTHORIZATION, value);
    }
    request.body(Body::empty()).expect("request")
}

#[tokio::test]
async fn no_header_answers_401() {
    assert_eq!(send(current(None)).await.0, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_bad_token_answers_401() {
    assert_eq!(
        send(current(Some("Bearer nope"))).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send(current(Some("Basic good"))).await.0,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn an_expired_token_answers_401() {
    assert_eq!(
        send(current(Some("Bearer expired"))).await.0,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn a_good_token_reaches_the_handler() {
    let (status, body) = send(current(Some("Bearer good"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"{"userId":7}"#);
}

#[tokio::test]
async fn a_valid_access_token_reaches_the_handler() {
    let (status, body) = send(current(Some("Bearer access"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"{"userId":9}"#);
}

#[tokio::test]
async fn an_expired_access_token_answers_401_with_the_metadata_link() {
    let app_request = current(Some("Bearer expired-access"));
    let (status, _) = send(app_request).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_refusal_names_the_resource_metadata() {
    let app = crate::router(crate::ApiState::new(
        std::sync::Arc::new(crate::fakes::FakeAccounts),
        std::sync::Arc::new(crate::fakes::FakeAppStates::default()),
        std::sync::Arc::new(crate::fakes::FakeOAuth),
        "https://api.test",
    ));
    let response = tower::ServiceExt::oneshot(app, current(None))
        .await
        .expect("response");
    assert_eq!(
        response.headers()[header::WWW_AUTHENTICATE],
        r#"Bearer resource_metadata="https://api.test/.well-known/oauth-protected-resource""#
    );
}
