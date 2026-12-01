use crate::routes::{Route, accounts, allocations, app_state, health, sessions};

pub(crate) fn all_routes() -> Vec<Route> {
    [
        health::routes(),
        accounts::routes(),
        sessions::routes(),
        app_state::routes(),
        allocations::routes(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
