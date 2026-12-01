use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use crate::fakes::{FakeAccounts, FakeAppStates, FakeOAuth};
use crate::{ApiState, router};

pub(crate) async fn send(request: Request<Body>) -> (StatusCode, String) {
    let app = router(ApiState::new(
        Arc::new(FakeAccounts),
        Arc::new(FakeAppStates::default()),
        Arc::new(FakeOAuth),
        "https://api.test",
    ));
    let response = app.oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}
