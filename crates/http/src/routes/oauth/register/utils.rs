use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct RegisterRequest {
    pub(crate) redirect_uris: Vec<String>,
    #[serde(default)]
    pub(crate) client_name: Option<String>,
}
