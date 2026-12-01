use axum::routing::post;

use crate::routes::Route;
use crate::routes::allocations::calculate::calculate;

pub(crate) fn routes() -> Vec<Route> {
    vec![Route::new("POST", "/allocations", post(calculate))]
}
