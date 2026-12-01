use application::AuthorizeRequest;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use serde::Deserialize;

#[derive(Deserialize, Default)]
pub(crate) struct AuthorizeParams {
    #[serde(default)]
    pub(crate) response_type: String,
    #[serde(default)]
    pub(crate) client_id: String,
    #[serde(default)]
    pub(crate) redirect_uri: String,
    #[serde(default)]
    pub(crate) code_challenge: String,
    #[serde(default)]
    pub(crate) code_challenge_method: String,
    #[serde(default)]
    pub(crate) state: Option<String>,
    #[serde(default)]
    pub(crate) email: String,
    #[serde(default)]
    pub(crate) password: String,
}

impl AuthorizeParams {
    pub(crate) fn request(&self) -> AuthorizeRequest {
        AuthorizeRequest {
            client_id: self.client_id.clone(),
            redirect_uri: self.redirect_uri.clone(),
            code_challenge: self.code_challenge.clone(),
            code_challenge_method: self.code_challenge_method.clone(),
        }
    }
}

pub(crate) fn escape(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '&' => "&amp;".to_owned(),
            '<' => "&lt;".to_owned(),
            '>' => "&gt;".to_owned(),
            '"' => "&quot;".to_owned(),
            '\'' => "&#39;".to_owned(),
            other => other.to_string(),
        })
        .collect()
}

fn page(body: &str) -> String {
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Finance login</title><style>body{{font-family:system-ui,sans-serif;background:#fdf5e5;color:#2f3032;display:flex;justify-content:center;padding:2rem}}main{{max-width:360px;width:100%}}h1{{color:#246347}}label{{display:block;margin-top:1rem}}input{{width:100%;padding:.6rem;margin-top:.3rem;box-sizing:border-box;border:1px solid #aeaeae;border-radius:8px}}button{{margin-top:1.5rem;width:100%;padding:.7rem;border:0;border-radius:10px;background:#246347;color:#fff;font-size:1rem}}.error{{color:#741427}}</style></head><body><main>{body}</main></body></html>"#
    )
}

pub(crate) fn error_page(status: StatusCode, message: &str) -> Response {
    (
        status,
        Html(page(&format!(
            r#"<h1>Finance</h1><p class="error">{}</p>"#,
            escape(message)
        ))),
    )
        .into_response()
}

pub(crate) fn form_page(
    status: StatusCode,
    params: &AuthorizeParams,
    error: Option<&str>,
) -> Response {
    let hidden = [
        ("response_type", params.response_type.as_str()),
        ("client_id", params.client_id.as_str()),
        ("redirect_uri", params.redirect_uri.as_str()),
        ("code_challenge", params.code_challenge.as_str()),
        (
            "code_challenge_method",
            params.code_challenge_method.as_str(),
        ),
        ("state", params.state.as_deref().unwrap_or_default()),
    ]
    .iter()
    .map(|(name, value)| {
        format!(
            r#"<input type="hidden" name="{name}" value="{}">"#,
            escape(value)
        )
    })
    .collect::<String>();
    let error = error
        .map(|message| format!(r#"<p class="error">{}</p>"#, escape(message)))
        .unwrap_or_default();
    (
        status,
        Html(page(&format!(
            r#"<h1>Finance</h1><p>An app asks to read and change your budgets. Log in to allow it.</p>{error}<form method="post" action="/oauth/authorize">{hidden}<label>Email<input type="email" name="email" value="{}" autocomplete="email" required></label><label>Password<input type="password" name="password" autocomplete="current-password" required></label><button type="submit">Log in and allow</button></form>"#,
            escape(&params.email)
        ))),
    )
        .into_response()
}
