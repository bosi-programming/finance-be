---
type: architecture-rules
target: .
parent: none
last-reviewed: 2026-12-01
---

# Architecture rules — finance-be

Rust back-end for the finance front-end at `../finance`. It serves a REST API and an MCP server. The front works without it; the back-end adds saving data and running the calculation for clients that can reach it.

## Map

One Cargo workspace, one crate per layer.

| Unit | Owns | May depend on |
|---|---|---|
| `crates/domain/` | Entities and pure rules, such as the budget allocation | std, `serde` |
| `crates/application/` | Use cases and the repository traits they need | `domain` |
| `crates/infra/` | Postgres access through `sqlx`; implements the repository traits | `application`, `domain` |
| `crates/http/` (package `finance-http`, so it does not clash with the `http` crate) | REST routes, request parsing, login extractor, error to status code | `application`, `domain` |
| `crates/mcp/` | MCP tools over streamable HTTP, error to tool error; its own login middleware on `axum` | `application`, `domain` |
| `crates/server/` | The binary: wires `infra` into `application`, mounts `http` and `mcp`. Its `lib.rs` exposes `build_app` and `Config` so e2e tests start the real app | all crates |

Libraries: `axum`, `tokio`, `sqlx`, `rmcp`, `serde`, `thiserror`, `async-trait`, `argon2`, `tracing`, `utoipa`, `garde` or `validator`, `testcontainers`, and `anyhow` in `server` only.

```mermaid
graph LR
  server --> http
  server --> mcp
  server --> infra
  http --> application
  mcp --> application
  infra --> application
  application --> domain
  http --> domain
  mcp --> domain
  infra --> domain
```

## Rules

| ID | Rule | Enforced by | Status |
|---|---|---|---|
| AR-BND-01 | Code must live in the workspace crate of its layer | `Cargo.toml` `[workspace]`, review | Active |
| AR-BND-02 | No back-end feature may become a step the front needs to work | review | Active |
| AR-DEP-01 | `domain` must depend only on std and `serde` | `crates/domain/Cargo.toml`, `deny.toml` | Active |
| AR-DEP-02 | `application` must not depend on `infra`, `http`, `mcp`, `sqlx`, `axum` or `rmcp` | `crates/application/Cargo.toml`, `deny.toml` | Active |
| AR-DEP-03 | Only `server` may depend on `infra` | `deny.toml` | Active |
| AR-DEP-04 | Only `server` may depend on `anyhow` | `deny.toml` | Active |
| AR-API-01 | Each crate must expose items only through `pub use` in `lib.rs` | `unreachable_pub` in `Cargo.toml` | Active |
| AR-DAT-01 | Only `infra` may talk to Postgres | AR-DEP-01..03 | Active |
| AR-DAT-02 | Every repository method must take a `UserId` and filter by it | review, integration test | Active |
| AR-DAT-03 | Sync must move the whole `AppState`; the last write wins | review | Active |
| AR-ERR-01 | `domain` and `application` must return `Result` with their own `thiserror` enum | review | Active |
| AR-ERR-02 | Only `http`, `mcp` and `server` may log | `deny.toml` | Active |
| AR-PAT-01 | Repository traits must live in `application`, injected as `Arc<dyn Trait>` | review | Active |
| AR-PAT-02 | Every handler and tool must require login, except an allowlist in one module | review, integration test | Active |
| AR-PAT-03 | Passwords must be stored only as `argon2` hashes; sessions as tokens in Postgres | review | Active |
| AR-PAT-04 | The MCP server must run over streamable HTTP inside `server` | review | Active |
| AR-PAT-05 | The back-end must act as the OAuth 2.1 server for MCP clients | review, integration test | Active |
| AR-NAM-01 | Each use case must live in its own file, `<entity>/<verb>.rs` | review | Active |
| AR-NAM-02 | Each file must hold one public item | `scripts/one-item-per-file`, review | Active |
| AR-TST-01 | Each layer must test itself with the fakes listed for it | review | Active |
| AR-TST-02 | The Rust and TypeScript calculations must pass the same JSON cases | `scripts/compare-fixtures`, `crates/domain/tests/fixtures.rs` | Active |
| AR-TST-03 | Unit tests must live in `<name>/tests.rs`, not inline | `scripts/one-item-per-file`, review | Active |

### AR-BND-01 — One crate per layer

- **Rule:** Code must live in the workspace crate of its layer: `crates/domain`, `crates/application`, `crates/infra`, `crates/http`, `crates/mcp` or `crates/server`.
- **Why:** Clean architecture, so REST and MCP call the same use cases. Crates let the compiler block a wrong dependency.
- **Applies to:** `crates/**`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** `[workspace] members = ["crates/*"]` in `Cargo.toml`; review for code placed in the wrong crate.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-BND-02 — The front works without the back-end

- **Rule:** No back-end endpoint or tool may become the only way to do something the front at `../finance` needs; the back-end only adds saving and calculation.
- **Why:** The front must work alone. The back-end is an extra for people who can reach it.
- **Applies to:** `crates/http/**`, `crates/mcp/**`, and front code that calls them.
- **Evidence:** no code yet. The front keeps its own calculation in `../finance/src/domain/budgets/allocateBudgets.ts` and stores data in IndexedDB (`../finance/AGENTS.md`).
- **Exceptions:** None.
- **Enforced by:** review. No tool can tell which flows the front needs.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-DEP-01 — `domain` stays pure

- **Rule:** `crates/domain` must depend only on std and `serde`; it must not use `sqlx`, `axum`, `rmcp`, `tokio` or any other crate of this workspace.
- **Why:** The calculation is sync and has no I/O. `sqlx` would tie entities to tables, `axum` would put HTTP status in the domain, `tokio` would spread `async` and close the door on WASM.
- **Applies to:** `crates/domain/Cargo.toml`, `crates/domain/**`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** `crates/domain/Cargo.toml` (a crate not listed cannot be used); cargo-deny `bans` with `wrappers`, in `deny.toml`.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-DEP-02 — `application` knows no edge

- **Rule:** `crates/application` must not depend on `infra`, `http`, `mcp`, `server`, `sqlx`, `axum` or `rmcp`.
- **Why:** Use cases reach the database only through traits, so REST and MCP share them and tests run with fakes.
- **Applies to:** `crates/application/Cargo.toml`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** `crates/application/Cargo.toml`; cargo-deny `bans` with `wrappers`, in `deny.toml`.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-DEP-03 — Only `server` knows `infra`

- **Rule:** Only `crates/server` may depend on `crates/infra`; `http` and `mcp` must depend only on `application` and `domain`.
- **Why:** REST and MCP must not talk to the database without going through a use case.
- **Applies to:** `crates/*/Cargo.toml`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** cargo-deny `bans` with `wrappers`, in `deny.toml`.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-DEP-04 — `anyhow` only in `server`

- **Rule:** Only `crates/server` may depend on `anyhow`; every other crate must use its own `thiserror` enum.
- **Why:** Errors keep their type until the binary, so `http` and `mcp` can map them (AR-ERR-01).
- **Applies to:** `crates/*/Cargo.toml`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** cargo-deny `bans` with `wrappers` on `anyhow`, in `deny.toml`.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-API-01 — Public surface through `lib.rs`

- **Rule:** Each crate must expose items only through `pub use` in its `lib.rs`; inner modules must be `pub(crate)`, and no crate may import an inner path of another.
- **Why:** Moving a file inside a crate must not break other crates, and the public surface sits in one list.
- **Applies to:** `crates/*/src/**`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** rustc lint `unreachable_pub` set to `deny` in `[workspace.lints.rust]` of `Cargo.toml`; each crate opts in with `[lints] workspace = true`.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-DAT-01 — Postgres only in `infra`

- **Rule:** Only `crates/infra` may open connections to or query Postgres.
- **Why:** Database is PostgreSQL; keeping it in one crate lets the other layers test without it.
- **Applies to:** `crates/**`
- **Evidence:** no code yet.
- **Exceptions:** `crates/server` builds the Postgres pool and hands it to `infra`.
- **Enforced by:** AR-DEP-01, AR-DEP-02 and AR-DEP-03 (`sqlx` allowed only in `infra` and `server`).
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-DAT-02 — Every query is scoped to its user

- **Rule:** Every table with user data must have a `user_id` column, and every repository method must take a `UserId` and filter by it.
- **Why:** A logged-in user must never read or write another user's data.
- **Applies to:** `crates/application/src/**` (traits), `crates/infra/src/repositories/**`, migrations.
- **Evidence:** no code yet.
- **Exceptions:** The users, sessions and OAuth repositories, which look up by email or token during login, before a user exists.
- **Enforced by:** review; an integration test in `infra` where user B cannot read user A's rows.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-DAT-03 — Whole `AppState`, last write wins

- **Rule:** Sync between front and back-end must send the whole `AppState` (`../finance/docs/data-schema.md`), and the last write must win.
- **Why:** It is the contract the front already uses between tabs, and it needs no field-level merge.
- **Applies to:** `crates/http/src/routes/**`, `crates/application/src/**`
- **Evidence:** no code yet. The front writes the whole row on each action (`../finance/docs/data-schema.md`, section IndexedDB).
- **Exceptions:** None.
- **Enforced by:** review.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-ERR-01 — Errors as values with a crate enum

- **Rule:** `domain` and `application` must return `Result` with their own `thiserror` enum; `http` must map it to a status code and `mcp` to a tool error.
- **Why:** Each entry point translates errors its own way, and the core stays free of transport details.
- **Applies to:** `crates/domain/**`, `crates/application/**`, `crates/http/**`, `crates/mcp/**`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** review.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-ERR-02 — Only entry points log

- **Rule:** Only `http`, `mcp` and `server` may log; `domain`, `application` and `infra` must not depend on `tracing`.
- **Why:** The core stays free of side effects; the entry point that receives the error logs it once.
- **Applies to:** `crates/*/Cargo.toml`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** cargo-deny `bans` with `wrappers` on `tracing`, in `deny.toml`. A third-party crate that uses `tracing`, such as `sqlx-core`, must join the wrappers list when it enters the graph.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-PAT-01 — Repository traits in `application`

- **Rule:** Repository traits must live in `crates/application`, be implemented in `crates/infra`, and be injected as `Arc<dyn Trait>` with `async-trait`.
- **Why:** On stable Rust, `async fn` in a trait does not work with `dyn`; generics would spread through the axum `State`.
- **Applies to:** `crates/application/src/**`, `crates/infra/src/repositories/**`, `crates/server/src/**`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** review.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-PAT-02 — Login required by default

- **Rule:** Every `http` handler must take the `AuthUser` extractor, and every `mcp` tool must read `McpUser`, which the `/mcp` login middleware sets; routes without login must be listed in one allowlist module (`crates/http/src/open_routes.rs`).
- **Why:** The API and the MCP must run only for a logged-in user, so nobody reads another person's private data.
- **Applies to:** `crates/http/src/routes/**`, `crates/mcp/src/tools/**`
- **Evidence:** no code yet.
- **Exceptions:** The routes in the allowlist module, such as `/health` and login.
- **Enforced by:** review; an integration test that calls every route and tool with no token and expects a refusal, except the allowlist.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-PAT-03 — Own login with `argon2`

- **Rule:** The back-end must store passwords only as `argon2` hashes and keep sessions as tokens in Postgres.
- **Why:** The back-end confirms identity itself, with email and password.
- **Applies to:** `crates/application/src/**`, `crates/infra/src/**`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** review.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-PAT-04 — MCP over streamable HTTP

- **Rule:** The MCP server must run over streamable HTTP, mounted in the same `server` binary as the REST API.
- **Why:** One process, one login, and the MCP works from outside the owner's machine.
- **Applies to:** `crates/mcp/**`, `crates/server/**`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** review.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-PAT-05 — OAuth 2.1 server for MCP

- **Rule:** The back-end must act as the OAuth 2.1 authorization server for MCP clients, as the MCP spec sets for HTTP transports, on top of the login from AR-PAT-03.
- **Why:** More users are planned, and their MCP clients must log in through the standard flow.
- **Applies to:** `crates/http/**`, `crates/mcp/**`, `crates/application/**`, `crates/infra/**`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** review; an integration test that calls an MCP tool with no token, an expired token and another user's token, and expects a refusal each time.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-NAM-01 — One use case per file

- **Rule:** Each use case must live in `crates/application/src/<entity>/<verb>.rs`, such as `budgets/create.rs`; REST handlers go in `crates/http/src/routes/<entity>/<verb>.rs` with the entity's router in `routes/<entity>/router.rs`, MCP tools in `crates/mcp/src/tools/<entity>`, repositories in `crates/infra/src/repositories/<entity>`.
- **Why:** Small use cases that test alone, and `http` and `mcp` point at the same file.
- **Applies to:** `crates/application/src/**`, `crates/http/src/routes/**`, `crates/mcp/src/tools/**`, `crates/infra/src/repositories/**`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** review.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-NAM-02 — One public item per file

- **Rule:** Each file must hold one public item: one `fn`, or one `struct`, `enum` or `trait` with its `impl` blocks; private helpers go in `<name>/utils.rs`, which may hold many.
- **Why:** Each file reads as one idea; helpers stay next to the verb they serve.
- **Applies to:** `crates/*/src/**/*.rs`
- **Evidence:** no code yet.
- **Exceptions:** `lib.rs`, `mod.rs` and `main.rs` holding only `mod`, `pub use` and the wiring in `server`; `<name>/utils.rs`; `<name>/tests.rs`.
- **Enforced by:** `scripts/one-item-per-file`, which counts public top-level items per file, run by `.githooks/pre-commit` and `.github/workflows/ci.yml`; review.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-TST-01 — Each layer tests itself

- **Rule:** `domain` tests must be pure; `application` tests must use in-memory fake repositories; `infra` tests must use a real Postgres through `testcontainers`; `http` and `mcp` tests must call the route or tool with fake use cases.
- **Why:** Each layer tests itself, and only `infra` pays for starting a database.
- **Applies to:** `crates/**/tests.rs`, `crates/*/tests/**`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** review.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-TST-02 — Same cases for both calculations

- **Rule:** The Rust calculation in `crates/domain` and the TypeScript one in `../finance/src/domain/budgets/` must pass the same JSON cases, kept in `crates/domain/tests/fixtures/` and compared with `../finance/samples/` by a script that fails when they differ.
- **Why:** The front must calculate without the back-end, so the rule exists twice; shared cases show when the two drift.
- **Applies to:** `crates/domain/tests/fixtures/**`, `../finance/samples/**`
- **Evidence:** no code yet. The front has 4 sample files in `../finance/samples/` and examples in `../finance/docs/budget-domain-model.md`.
- **Exceptions:** None.
- **Enforced by:** `scripts/compare-fixtures` in `.githooks/pre-commit`, where both repos sit side by side; `crates/domain/tests/fixtures.rs`, which runs every fixture. The expected results come from running the TypeScript `allocateBudgets` on each case.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.

### AR-TST-03 — Unit tests beside the file

- **Rule:** Unit tests of `<name>.rs` must live in `<name>/tests.rs`, declared as `#[cfg(test)] mod tests;`, never inline in `<name>.rs`.
- **Why:** The code file keeps one item; the test file may hold as many test functions as it needs.
- **Applies to:** `crates/*/src/**`
- **Evidence:** no code yet.
- **Exceptions:** None.
- **Enforced by:** review; `scripts/one-item-per-file` also flags an inline `mod tests {`.
- **Status:** Active
- **Decided:** 2026-12-01, by the owner.
