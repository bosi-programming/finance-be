use axum::Router;

use crate::ApiState;
use crate::routes::all_routes;

pub fn router(state: ApiState) -> Router {
    all_routes()
        .into_iter()
        .fold(Router::new(), |router, route| {
            router.route(route.path, route.handler)
        })
        .with_state(state)
}
