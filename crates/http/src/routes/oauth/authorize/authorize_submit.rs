use application::AccountsError;
use axum::Form;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::ApiState;
use crate::routes::oauth::authorize::utils::{AuthorizeParams, error_page, form_page};

pub(crate) async fn authorize_submit(
    State(state): State<ApiState>,
    Form(params): Form<AuthorizeParams>,
) -> Response {
    let request = params.request();
    if let Err(error) = state.oauth.check_authorize(&request).await {
        return error_page(StatusCode::BAD_REQUEST, &error.to_string());
    }
    let user_id = match state
        .accounts
        .verify_credentials(&params.email, &params.password)
        .await
    {
        Ok(user_id) => user_id,
        Err(AccountsError::NotConfirmed) => {
            return form_page(
                StatusCode::FORBIDDEN,
                &params,
                Some("Confirm your email first, then log in."),
            );
        }
        Err(AccountsError::InvalidCredentials) => {
            return form_page(
                StatusCode::UNAUTHORIZED,
                &params,
                Some("Wrong email or password."),
            );
        }
        Err(error) => {
            tracing::error!(%error, "oauth login failed");
            return error_page(StatusCode::INTERNAL_SERVER_ERROR, "internal error");
        }
    };
    let code = match state.oauth.authorize(&request, user_id).await {
        Ok(code) => code,
        Err(error) => return error_page(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let mut query = vec![("code", code.as_str())];
    if let Some(value) = params.state.as_deref() {
        query.push(("state", value));
    }
    let separator = if params.redirect_uri.contains('?') {
        '&'
    } else {
        '?'
    };
    let location = format!(
        "{}{separator}{}",
        params.redirect_uri,
        serde_urlencoded::to_string(query).unwrap_or_default()
    );
    (StatusCode::SEE_OTHER, [(header::LOCATION, location)]).into_response()
}
