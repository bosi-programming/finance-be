use rmcp::model::CallToolResult;

pub(crate) fn text_of(result: &CallToolResult) -> String {
    serde_json::to_value(&result.content)
        .expect("content json")
        .to_string()
}
