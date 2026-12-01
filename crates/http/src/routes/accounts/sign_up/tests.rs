use axum::body::Body;
use axum::http::{Request, StatusCode, header};

use crate::fakes::send;

fn sign_up(email: &str) -> Request<Body> {
    Request::post("/accounts")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","password":"correct horse"}}"#
        )))
        .expect("request")
}

#[tokio::test]
async fn sign_up_answers_201() {
    let (status, _) = send(sign_up("ana@example.com")).await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn sign_up_with_a_taken_email_answers_409() {
    let (status, body) = send(sign_up("taken@example.com")).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(body.contains("already taken"), "{body}");
}
