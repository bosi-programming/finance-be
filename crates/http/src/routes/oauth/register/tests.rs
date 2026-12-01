use axum::body::Body;
use axum::http::{Request, StatusCode, header};

use crate::fakes::send;

#[tokio::test]
async fn register_answers_201_with_a_public_client() {
    let (status, body) = send(
        Request::post("/oauth/register")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                r#"{"redirect_uris":["http://127.0.0.1:3333/cb"],"client_name":"Test"}"#,
            ))
            .expect("request"),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(body.contains(r#""client_id":"client-1""#), "{body}");
    assert!(
        body.contains(r#""token_endpoint_auth_method":"none""#),
        "{body}"
    );
}
