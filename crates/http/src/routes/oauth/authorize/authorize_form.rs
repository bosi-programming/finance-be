use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Response;

use crate::ApiState;
use crate::routes::oauth::authorize::utils::{AuthorizeParams, error_page, form_page};

pub(crate) async fn authorize_form(
    State(state): State<ApiState>,
    Query(params): Query<AuthorizeParams>,
) -> Response {
    if params.response_type != "code" {
        return error_page(StatusCode::BAD_REQUEST, "response_type must be code");
    }
    match state.oauth.check_authorize(&params.request()).await {
        Ok(()) => form_page(StatusCode::OK, &params, None),
        Err(error) => error_page(StatusCode::BAD_REQUEST, &error.to_string()),
    }
}
