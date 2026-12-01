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
