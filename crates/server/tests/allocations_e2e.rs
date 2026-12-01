#[allow(dead_code)]
mod support;

use std::fs;
use std::path::Path;

use domain::{AllocationResult, AppState};
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use serde_json::json;
use support::{logged_in, stack};

#[derive(Deserialize)]
struct Fixture {
    state: AppState,
    expected: AllocationResult,
}

#[tokio::test]
async fn every_fixture_returns_its_expected_result() {
    let stack = stack().await;
    let token = logged_in(&stack, 0, "ana@example.com").await;
    let client = Client::new();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../domain/tests/fixtures");
    let mut checked = 0;
    for entry in fs::read_dir(&dir).expect("fixtures") {
        let path = entry.expect("entry").path();
        let fixture: Fixture =
            serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("fixture");
        let response = client
            .post(format!("{}/allocations", stack.base))
            .bearer_auth(&token)
            .json(&json!({ "salary": fixture.state.salary, "budgets": fixture.state.budgets }))
            .send()
            .await
            .expect("post");
        assert_eq!(response.status(), StatusCode::OK, "{}", path.display());
        let text = response.text().await.expect("text");
        let result: AllocationResult = serde_json::from_str(&text).expect("result");
        assert_eq!(result, fixture.expected, "{}", path.display());
        checked += 1;
    }
    assert!(checked >= 3);
}

#[tokio::test]
async fn a_call_without_a_token_answers_401() {
    let stack = stack().await;
    let response = Client::new()
        .post(format!("{}/allocations", stack.base))
        .json(&json!({ "salary": 1, "budgets": [] }))
        .send()
        .await
        .expect("post");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_negative_salary_answers_422() {
    let stack = stack().await;
    let token = logged_in(&stack, 0, "ana@example.com").await;
    let response = Client::new()
        .post(format!("{}/allocations", stack.base))
        .bearer_auth(&token)
        .json(&json!({ "salary": -1, "budgets": [] }))
        .send()
        .await
        .expect("post");
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
