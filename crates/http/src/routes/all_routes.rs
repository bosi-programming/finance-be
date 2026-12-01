use crate::routes::{Route, accounts, app_state, health, sessions};

pub(crate) fn all_routes() -> Vec<Route> {
    [
        health::routes(),
        accounts::routes(),
        sessions::routes(),
        app_state::routes(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
