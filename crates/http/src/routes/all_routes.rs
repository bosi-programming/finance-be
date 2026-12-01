use crate::routes::{Route, accounts, allocations, app_state, health, oauth, sessions};

pub(crate) fn all_routes() -> Vec<Route> {
    [
        health::routes(),
        accounts::routes(),
        sessions::routes(),
        app_state::routes(),
        allocations::routes(),
        oauth::routes(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
