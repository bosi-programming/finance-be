use application::{AccountsError, AllocationError, AppStateError};
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    pub fn unauthorized() -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "login required")
    }

    fn internal(error: &dyn std::error::Error) -> Self {
        tracing::error!(%error, "request failed");
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
    }
}

impl From<AccountsError> for ApiError {
    fn from(error: AccountsError) -> Self {
        let status = match error {
            AccountsError::InvalidEmail | AccountsError::WeakPassword => {
                StatusCode::UNPROCESSABLE_ENTITY
            }
            AccountsError::EmailTaken => StatusCode::CONFLICT,
            AccountsError::InvalidCredentials | AccountsError::Unauthorized => {
                StatusCode::UNAUTHORIZED
            }
            AccountsError::NotConfirmed => StatusCode::FORBIDDEN,
            AccountsError::InvalidToken => StatusCode::BAD_REQUEST,
            AccountsError::Hashing | AccountsError::Repository(_) | AccountsError::Email(_) => {
                return Self::internal(&error);
            }
        };
        Self::new(status, error.to_string())
    }
}

impl From<AllocationError> for ApiError {
    fn from(error: AllocationError) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, error.to_string())
    }
}

impl From<AppStateError> for ApiError {
    fn from(error: AppStateError) -> Self {
        match error {
            AppStateError::NotFound => Self::new(StatusCode::NOT_FOUND, error.to_string()),
            AppStateError::Invalid(_) => {
                Self::new(StatusCode::UNPROCESSABLE_ENTITY, error.to_string())
            }
            AppStateError::Repository(_) => Self::internal(&error),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}
