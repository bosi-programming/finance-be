use axum::body::Body;
use axum::http::{Request, StatusCode, header};

use crate::fakes::send;

fn post(body: &str) -> Request<Body> {
    Request::post("/allocations")
        .header(header::AUTHORIZATION, "Bearer good")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))
        .expect("request")
}

#[tokio::test]
async fn a_plan_over_100_percent_answers_200_with_the_error() {
    let (status, body) = send(post(
        r#"{"salary":100,"budgets":[{"id":"a","name":"A","type":"percentage","value":101,"category":"A"}]}"#,
    ))
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("Percentage budgets cannot exceed 100%"),
        "{body}"
    );
}

#[tokio::test]
async fn a_negative_salary_answers_422() {
    let (status, _) = send(post(r#"{"salary":-1,"budgets":[]}"#)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}
