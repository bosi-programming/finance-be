use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::Value;

use crate::fakes::send;

async fn get_json(path: &str) -> Value {
    let (status, body) = send(Request::get(path).body(Body::empty()).expect("request")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    serde_json::from_str(&body).expect("json")
}

#[tokio::test]
async fn the_authorization_server_metadata_lists_the_endpoints_and_s256() {
    let metadata = get_json("/.well-known/oauth-authorization-server").await;
    assert_eq!(metadata["issuer"], "https://api.test");
    assert_eq!(
        metadata["authorization_endpoint"],
        "https://api.test/oauth/authorize"
    );
    assert_eq!(metadata["token_endpoint"], "https://api.test/oauth/token");
    assert_eq!(
        metadata["registration_endpoint"],
        "https://api.test/oauth/register"
    );
    assert_eq!(metadata["code_challenge_methods_supported"][0], "S256");
    assert_eq!(metadata["response_types_supported"][0], "code");
}

#[tokio::test]
async fn the_protected_resource_metadata_names_the_server() {
    for path in [
        "/.well-known/oauth-protected-resource",
        "/.well-known/oauth-protected-resource/mcp",
    ] {
        let metadata = get_json(path).await;
        assert_eq!(metadata["resource"], "https://api.test/mcp");
        assert_eq!(metadata["authorization_servers"][0], "https://api.test");
    }
}
