#[allow(dead_code)]
mod support;

use domain::AppState;
use reqwest::{Client, StatusCode};
use serde_json::{Value, json};
use support::{logged_in, stack};

fn state(version: &str) -> Value {
    json!({
        "version": version,
        "salary": 5000.05,
        "budgets": [
            { "id": "1", "name": "Rent", "type": "fixed", "value": 2000, "category": "Housing" },
            { "id": "2", "name": "Travel", "type": "percentage", "value": 33.33, "category": "Hobbies" }
        ]
    })
}

#[tokio::test]
async fn put_then_get_returns_the_same_state() {
    let stack = stack().await;
    let token = logged_in(&stack, 0, "ana@example.com").await;
    let client = Client::new();
    let url = format!("{}/app-state", stack.base);

    let before = client
        .get(&url)
        .bearer_auth(&token)
        .send()
        .await
        .expect("get");
    assert_eq!(before.status(), StatusCode::NOT_FOUND);

    let saved = client
        .put(&url)
        .bearer_auth(&token)
        .json(&state("v0"))
        .send()
        .await
        .expect("put");
    assert_eq!(saved.status(), StatusCode::OK);

    let loaded: Value = client
        .get(&url)
        .bearer_auth(&token)
        .send()
        .await
        .expect("get")
        .json()
        .await
        .expect("json");
    let loaded_state: AppState =
        serde_json::from_value(loaded["state"].clone()).expect("loaded state");
    let sent_state: AppState = serde_json::from_value(state("v0")).expect("sent state");
    assert_eq!(loaded_state, sent_state);
    assert!(
        loaded["updatedAt"]
            .as_str()
            .is_some_and(|at| at.ends_with('Z'))
    );

    let bob = logged_in(&stack, 0, "bob@example.com").await;
    let other = client
        .get(&url)
        .bearer_auth(&bob)
        .send()
        .await
        .expect("bob get");
    assert_eq!(other.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn put_without_a_token_answers_401() {
    let stack = stack().await;
    let response = Client::new()
        .put(format!("{}/app-state", stack.base))
        .json(&state("v0"))
        .send()
        .await
        .expect("put");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn put_with_version_v1_answers_422() {
    let stack = stack().await;
    let token = logged_in(&stack, 0, "ana@example.com").await;
    let response = Client::new()
        .put(format!("{}/app-state", stack.base))
        .bearer_auth(&token)
        .json(&state("v1"))
        .send()
        .await
        .expect("put");
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
