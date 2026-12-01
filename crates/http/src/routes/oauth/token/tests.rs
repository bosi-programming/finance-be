use axum::body::Body;
use axum::http::{Request, StatusCode, header};

use crate::fakes::send;

fn token(code: &str) -> Request<Body> {
    Request::post("/oauth/token")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(format!(
            "grant_type=authorization_code&code={code}&client_id=client-1&redirect_uri=http%3A%2F%2F127.0.0.1%3A3333%2Fcb&code_verifier=v"
        )))
        .expect("request")
}

#[tokio::test]
async fn a_good_code_gets_a_bearer_token() {
    let (status, body) = send(token("code-1")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains(r#""access_token":"access""#), "{body}");
    assert!(body.contains(r#""token_type":"Bearer""#), "{body}");
}

#[tokio::test]
async fn a_bad_code_gets_invalid_grant() {
    let (status, body) = send(token("nope")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains(r#""error":"invalid_grant""#), "{body}");
}
