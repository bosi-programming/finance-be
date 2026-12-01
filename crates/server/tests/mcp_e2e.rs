#[allow(dead_code)]
mod support;

use reqwest::{Client, StatusCode, header};
use serde_json::{Value, json};
use support::{logged_in, stack};

struct McpSession {
    url: String,
    token: String,
    session: Option<String>,
    next_id: u64,
}

impl McpSession {
    async fn open(base: &str, token: &str) -> Self {
        let mut session = Self {
            url: format!("{base}/mcp"),
            token: token.to_owned(),
            session: None,
            next_id: 1,
        };
        let response = session
            .post(json!({
                "jsonrpc": "2.0",
                "id": 0,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-06-18",
                    "capabilities": {},
                    "clientInfo": { "name": "e2e", "version": "1" }
                }
            }))
            .await;
        assert_eq!(response.status(), StatusCode::OK);
        session.session = response
            .headers()
            .get("mcp-session-id")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let _ = session
            .post(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
            .await;
        session
    }

    async fn post(&self, body: Value) -> reqwest::Response {
        let mut request = Client::new()
            .post(&self.url)
            .header(header::ACCEPT, "application/json, text/event-stream")
            .bearer_auth(&self.token)
            .json(&body);
        if let Some(session) = &self.session {
            request = request.header("mcp-session-id", session);
        }
        request.send().await.expect("mcp post")
    }

    async fn call(&mut self, name: &str, arguments: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let response = self
            .post(json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": "tools/call",
                "params": { "name": name, "arguments": arguments }
            }))
            .await;
        assert_eq!(response.status(), StatusCode::OK);
        let text = response.text().await.expect("text");
        let json_text = text
            .lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .map(str::trim)
            .find(|data| !data.is_empty())
            .unwrap_or(text.as_str())
            .to_owned();
        let message: Value = serde_json::from_str(&json_text).expect("json-rpc");
        message["result"].clone()
    }
}

fn content_text(result: &Value) -> String {
    result["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

#[tokio::test]
async fn a_budget_created_with_a_token_shows_only_to_its_owner() {
    let stack = stack().await;
    let ana = logged_in(&stack, 0, "ana@example.com").await;
    let bob = logged_in(&stack, 0, "bob@example.com").await;

    let mut ana_mcp = McpSession::open(&stack.base, &ana).await;
    let salary = ana_mcp.call("set_salary", json!({ "salary": 5000 })).await;
    assert_ne!(salary["isError"], json!(true), "{salary}");
    let created = ana_mcp
        .call(
            "create_budget",
            json!({ "name": "Travel", "type": "percentage", "value": 60, "category": "Hobbies" }),
        )
        .await;
    assert_ne!(created["isError"], json!(true), "{created}");
    let ana_state = ana_mcp.call("get_app_state", json!({})).await;
    assert!(content_text(&ana_state).contains("Travel"), "{ana_state}");

    let mut bob_mcp = McpSession::open(&stack.base, &bob).await;
    let bob_state = bob_mcp.call("get_app_state", json!({})).await;
    assert_eq!(bob_state["isError"], json!(true), "{bob_state}");
    assert!(!content_text(&bob_state).contains("Travel"));

    let front = Client::new()
        .get(format!("{}/app-state", stack.base))
        .bearer_auth(&ana)
        .send()
        .await
        .expect("front read")
        .text()
        .await
        .expect("text");
    assert!(front.contains("Travel"), "{front}");
}

#[tokio::test]
async fn tools_call_with_no_token_answers_401() {
    let stack = stack().await;
    let response = Client::new()
        .post(format!("{}/mcp", stack.base))
        .header(header::ACCEPT, "application/json, text/event-stream")
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": "get_app_state", "arguments": {} }
        }))
        .send()
        .await
        .expect("post");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert!(
        response.headers()[header::WWW_AUTHENTICATE]
            .to_str()
            .expect("header")
            .contains("/.well-known/oauth-protected-resource/mcp")
    );
}
