use axum::routing::{delete, get, post};

use crate::routes::Route;
use crate::routes::sessions::current::current;
use crate::routes::sessions::log_in::log_in;
use crate::routes::sessions::log_out::log_out;

pub(crate) fn routes() -> Vec<Route> {
    vec![
        Route::new("POST", "/sessions", post(log_in)),
        Route::new("DELETE", "/sessions", delete(log_out)),
        Route::new("GET", "/sessions/current", get(current)),
    ]
}
