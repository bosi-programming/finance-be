use axum::routing::{get, post};

use crate::routes::Route;
use crate::routes::oauth::authorize::{authorize_form, authorize_submit};
use crate::routes::oauth::metadata::{authorization_server, protected_resource};
use crate::routes::oauth::register::register;
use crate::routes::oauth::token::token;

pub(crate) fn routes() -> Vec<Route> {
    vec![
        Route::new(
            "GET",
            "/.well-known/oauth-authorization-server",
            get(authorization_server),
        ),
        Route::new(
            "GET",
            "/.well-known/oauth-protected-resource",
            get(protected_resource),
        ),
        Route::new(
            "GET",
            "/.well-known/oauth-protected-resource/mcp",
            get(protected_resource),
        ),
        Route::new("POST", "/oauth/register", post(register)),
        Route::new("GET", "/oauth/authorize", get(authorize_form)),
        Route::new("POST", "/oauth/authorize", post(authorize_submit)),
        Route::new("POST", "/oauth/token", post(token)),
    ]
}
