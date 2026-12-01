# finance-be

Rust back-end for the Finance front-end (`../Finance`). It keeps each person's budget plan, runs the allocation calculation, and serves the plan to MCP clients. The front works without it.

Rules for the code live in `ARCHITECTURE.md`.

## Routes

| Route | Login | What it does |
|---|---|---|
| `GET /health` | no | Answers `ok` |
| `POST /accounts` | no | Sign up with `{ email, password }`; sends a confirm link |
| `GET /accounts/confirm?token=` | no | Confirms the email |
| `POST /sessions` | no | Log in; answers `{ token }` |
| `DELETE /sessions` | token | Log out |
| `GET /sessions/current` | yes | Answers `{ userId }` |
| `GET /app-state`, `PUT /app-state` | yes | Read or replace the whole plan; last write wins |
| `POST /allocations` | yes | Calculate `{ salary, budgets }` |
| `/.well-known/oauth-*`, `/oauth/*` | no | OAuth 2.1 for MCP clients |
| `POST /mcp` | yes | MCP over streamable HTTP |

Send the token as `Authorization: Bearer <token>`. A session token from `/sessions` and an OAuth access token both work.

## Environment

| Variable | Default | Use |
|---|---|---|
| `DATABASE_URL` | required | Postgres URL |
| `SMTP_HOST` | required | SMTP server for confirm emails |
| `SMTP_PASSWORD` | required | SMTP password |
| `SMTP_PORT` | `465` | SMTP port |
| `SMTP_SECURITY` | `tls` | `tls`, `starttls` or `none` |
| `SMTP_USERNAME` | `contato@felipebosi.com` | SMTP login |
| `SMTP_FROM` | `Finance <contato@felipebosi.com>` | Sender |
| `PUBLIC_URL` | `https://finance-api.felipebosi.com` | Base of confirm links, OAuth metadata and the MCP host check |
| `CORS_ORIGIN` | `https://finance.felipebosi.com` | Comma-separated origins allowed to call the API |
| `BIND_ADDR` | `0.0.0.0:8080` | Listen address |
| `RUST_LOG` | `info` | Log filter |

The server runs its migrations on start.

## Run locally

Needs Rust stable and Podman (or Docker).

```sh
podman run -d --name finance-pg -p 5432:5432 \
  -e POSTGRES_PASSWORD=postgres docker.io/library/postgres:17
podman run -d --name finance-mail -p 1025:1025 -p 8025:8025 \
  -e MP_SMTP_AUTH_ACCEPT_ANY=1 -e MP_SMTP_AUTH_ALLOW_INSECURE=1 docker.io/axllent/mailpit

DATABASE_URL=postgres://postgres:postgres@localhost:5432/postgres \
SMTP_HOST=localhost SMTP_PORT=1025 SMTP_SECURITY=none SMTP_PASSWORD=x \
PUBLIC_URL=http://localhost:8080 CORS_ORIGIN=http://localhost:5173 \
cargo run -p server
```

Confirm emails show at http://localhost:8025. To point the front at it, build the front with `VITE_API_URL=http://localhost:8080`.

## Checks

```sh
git config core.hooksPath .githooks
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo deny check
scripts/one-item-per-file crates
cargo test --workspace
```

Integration and e2e tests start Postgres and Mailpit with testcontainers, so Podman or Docker must run.

## Connect an MCP client

The MCP server lives at `<PUBLIC_URL>/mcp`. Clients that follow the MCP auth spec find the OAuth server on their own:

1. Add a remote MCP server with the URL `https://finance-api.felipebosi.com/mcp`. In Claude Code: `claude mcp add --transport http finance https://finance-api.felipebosi.com/mcp`.
2. The client registers itself, then opens the login page in the browser.
3. Log in with a confirmed account. The client gets a token that only reaches that account's plan.

Tools: `get_app_state`, `set_salary`, `create_budget`, `update_budget`, `delete_budget`, `calculate_allocation`. Changes made through MCP reach the front on its next sync.

## Image

CI publishes `ghcr.io/bosi-programming/finance-be:latest` for `amd64` and `arm64` from `Containerfile` after the checks pass on `main`.
