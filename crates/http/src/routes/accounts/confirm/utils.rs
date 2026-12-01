use serde::Deserialize;

pub(crate) const CONFIRMED: &str = "Email confirmed. You can log in now.";

#[derive(Deserialize)]
pub(crate) struct ConfirmQuery {
    pub(crate) token: String,
}
