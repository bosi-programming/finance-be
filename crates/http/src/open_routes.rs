pub const OPEN_ROUTES: &[(&str, &str)] = &[
    ("GET", "/health"),
    ("POST", "/accounts"),
    ("GET", "/accounts/confirm"),
    ("POST", "/sessions"),
    ("DELETE", "/sessions"),
    ("GET", "/.well-known/oauth-authorization-server"),
    ("GET", "/.well-known/oauth-protected-resource"),
    ("GET", "/.well-known/oauth-protected-resource/mcp"),
    ("POST", "/oauth/register"),
    ("GET", "/oauth/authorize"),
    ("POST", "/oauth/authorize"),
    ("POST", "/oauth/token"),
];
