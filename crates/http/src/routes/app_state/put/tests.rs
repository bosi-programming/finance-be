use axum::body::Body;
use axum::http::{Request, StatusCode, header};

use crate::fakes::send;

const STATE: &str = r#"{"version":"v0","salary":5000,"budgets":[{"id":"1","name":"Rent","type":"fixed","value":2000,"category":"Housing"}]}"#;

fn put(body: &str) -> Request<Body> {
    Request::put("/app-state")
        .header(header::AUTHORIZATION, "Bearer good")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))
        .expect("request")
}

#[tokio::test]
async fn put_answers_the_state_and_updated_at() {
    let (status, body) = send(put(STATE)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains(r#""updatedAt":"2026-12-01T10:00:00.000000Z""#),
        "{body}"
    );
    assert!(body.contains(r#""salary":5000.0"#), "{body}");
}

#[tokio::test]
async fn put_with_another_version_answers_422() {
    let (status, _) = send(put(&STATE.replace("v0", "v1"))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn put_with_an_extra_key_answers_422() {
    let (status, _) = send(put(&STATE.replace(r#""salary""#, r#""extra":1,"salary""#))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn put_refused_by_the_use_case_answers_422() {
    let (status, body) = send(put(&STATE.replace(r#""id":"1""#, r#""id":"""#))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.contains("not valid"), "{body}");
}

#[tokio::test]
async fn get_before_any_put_answers_404() {
    let request = Request::get("/app-state")
        .header(header::AUTHORIZATION, "Bearer good")
        .body(Body::empty())
        .expect("request");
    assert_eq!(send(request).await.0, StatusCode::NOT_FOUND);
}
