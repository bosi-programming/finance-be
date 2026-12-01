use application::AppStateError;
use rmcp::ErrorData;
use rmcp::model::{CallToolResult, ContentBlock};

pub(crate) fn tool_failure(error: AppStateError) -> Result<CallToolResult, ErrorData> {
    match error {
        AppStateError::Repository(error) => {
            tracing::error!(%error, "mcp tool failed");
            Err(ErrorData::internal_error("internal error", None))
        }
        other => Ok(CallToolResult::error(vec![ContentBlock::text(
            other.to_string(),
        )])),
    }
}
