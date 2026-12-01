use crate::routes::all_routes;

pub fn mounted_routes() -> Vec<(&'static str, &'static str)> {
    all_routes()
        .into_iter()
        .map(|route| (route.method, route.path))
        .collect()
}
