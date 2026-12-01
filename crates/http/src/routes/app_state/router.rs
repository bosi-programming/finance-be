use axum::routing::{get, put};

use crate::routes::Route;
use crate::routes::app_state::get::get as get_app_state;
use crate::routes::app_state::put::put as put_app_state;

pub(crate) fn routes() -> Vec<Route> {
    vec![
        Route::new("GET", "/app-state", get(get_app_state)),
        Route::new("PUT", "/app-state", put(put_app_state)),
    ]
}
