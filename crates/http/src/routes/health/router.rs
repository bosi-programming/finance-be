use axum::routing::get;

use crate::routes::Route;
use crate::routes::health::check::check;

pub(crate) fn routes() -> Vec<Route> {
    vec![Route::new("GET", "/health", get(check))]
}
