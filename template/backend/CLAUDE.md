# Backend rules (Rust workspace)

## Crates (dependency direction is enforced by Cargo.toml)
api → app → domain,  app → db → domain
- domain: pure types + business rules. No IO, no async, no sqlx/axum/tokio.
  Validated newtypes (`Email`, `UserId`), enums for states. Parse, don't validate.
- db: SQLx queries only, `sqlx::query!`/`query_as!`/`query_scalar!` (compile-time checked).
  Functions take `db: impl PgExecutor<'_>` so they work on the pool and inside transactions.
- app: use cases (`register`, `checkout`). Coordinates domains and db calls. A use case that
  writes more than once opens a transaction: `let mut tx = pool.begin().await?;` → pass
  `&mut *tx` to db functions → `tx.commit().await?`. Traits only for external services (mail, payment).
- api: Axum routes, OpenAPI (utoipa), cookies. Handlers are thin: parse → app → respond.

## Conventions
- Same file name per domain in every crate: users.rs, orders.rs. See auth.rs as the example.
- All routes under `/api`, registered in api/src/lib.rs `routes()`. Every route and DTO is
  annotated for utoipa. Protected handlers take `AuthUser` as their first argument.
- Request bodies: `ApiJson<T>` (errors become Problem Details). Errors: `ApiError`, rendered as
  RFC 9457 Problem Details (`application/problem+json`). Unexpected errors: `ApiError::internal`
  (logged, generic message to the user).
- New migration: `sqlx migrate add <name>`, then `just migrate`. Never edit an applied one.
  Start it with `SET LOCAL lock_timeout = '1s'; SET LOCAL statement_timeout = '5s';` (squawk checks).
- After changing SQL or the schema: `just prepare`, commit .sqlx/ (verify fails on a missing entry).
- After changing routes/DTOs: `just gen-api`.

## Tests
- domain: plain `#[test]` + proptest for validated types. No DB.
- app: `#[sqlx::test(migrator = "db::MIGRATOR")]` (fresh DB per test, real Postgres). No DB mocks.
- api: tests/*.rs with `#[sqlx::test(migrator = "app::MIGRATOR")]`, requests via `oneshot`
  (see tests/http.rs for helpers incl. the CSRF header).
- One test per behavior, named as the behavior: `taken_email_is_rejected`.
- Run only what you touch while iterating: `cargo nextest run -p <crate>`.
