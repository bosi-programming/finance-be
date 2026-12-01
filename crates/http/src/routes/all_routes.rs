use crate::routes::{Route, accounts, health, sessions};

pub(crate) fn all_routes() -> Vec<Route> {
    [health::routes(), accounts::routes(), sessions::routes()]
        .into_iter()
        .flatten()
        .collect()
}
