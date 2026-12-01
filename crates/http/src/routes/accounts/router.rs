use axum::routing::{get, post};

use crate::routes::Route;
use crate::routes::accounts::confirm::confirm;
use crate::routes::accounts::sign_up::sign_up;

pub(crate) fn routes() -> Vec<Route> {
    vec![
        Route::new("POST", "/accounts", post(sign_up)),
        Route::new("GET", "/accounts/confirm", get(confirm)),
    ]
}
