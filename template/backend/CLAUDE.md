# Backend rules (Rust workspace)

## Crates (dependency direction is enforced by Cargo.toml)
api → app → domain,  app → db → domain
- domain: pure types + business rules. No IO, no async, no sqlx/axum/tokio/serde/utoipa: only
  the stable crates in the justfile's `domain_crates` (checked by `just verify-backend`).
  Entities and validated newtypes (`Order`, `Email`, `OrderId`), enums for states. Parse, don't
  validate: db maps rows into these types.
- db: SQLx queries only, `sqlx::query!`/`query_as!`/`query_scalar!` (compile-time checked).
  Functions take `db: impl PgExecutor<'_>` so they work on the pool and inside transactions.
  With a join, a CTE or an expression, state each output column's nullability in the query
  (`c.id AS "id!"`, `co.name AS "company_name?"`): SQLx otherwise guesses it from the query
  plan, which changes with the data, and code that compiled stops compiling.
- app: use cases (`place_order`, `checkout`). Coordinates domains and db calls. A use case that
  writes more than once opens a transaction: `let mut tx = pool.begin().await?;` → pass
  `&mut *tx` to db functions → `tx.commit().await?`. Traits only for external services (mail, payment).
- api: Axum routes, OpenAPI (utoipa). Handlers are thin: parse → app → respond.

## Conventions
- Same file name per domain in every crate: users.rs, orders.rs.
- See notes.rs in each crate (and api/tests/notes.rs) as the example. <!-- example: notes -->
- All routes under `/api`, registered in api/src/lib.rs `routes()`. Every route and DTO is
  annotated for utoipa.
- Extractors: `ApiJson<T>`, `ApiQuery<T>`, `ApiPath<T>` (their errors become Problem Details too).
  Errors: `ApiError`, rendered as RFC 9457 Problem Details (`application/problem+json`); map a
  use case's error enum to it with `impl From<…> for ApiError`. Unexpected errors:
  `ApiError::internal` (logged, generic message to the user).
- Lists take a `domain::page::Limit` and page by "older than the last id" (ids are UUIDv7), not OFFSET.
- No query inside a loop: load related rows for a whole list in one query (`WHERE id = ANY($1)`).
- A query to check or speed up: `just sql "EXPLAIN ANALYZE ..."` on the dev database (yours to fill
  with test rows; `just reset-db` empties it).
- Every foreign key gets an index (a db test checks it; list a deliberate exception in
  `FOREIGN_KEYS_WITHOUT_INDEX`).
- New migration: `sqlx migrate add <name>`, then `just migrate` (squawk checks it first).
  Never edit a pushed one; one not yet pushed: edit it, then `just reset-db`.
  Start it with `SET LOCAL lock_timeout = '1s'; SET LOCAL statement_timeout = '5s';` (squawk checks).
- Index on an existing table: its own migration, outside a transaction, built without locking:
  ```sql
  -- no-transaction
  -- squawk-ignore-file require-timeout-settings
  CREATE INDEX CONCURRENTLY IF NOT EXISTS orders_user_id_idx ON orders (user_id);
  ```
  (`-- no-transaction` must be the first line. One statement only: Postgres runs a file of several
  in one transaction, which CONCURRENTLY refuses; it doesn't block writes, so no timeouts.) Filling a new column on a big table: in batches
  from app code, not in a migration (the 5 s timeout would stop it).
- After changing SQL or the schema: `just prepare` (verify does it too), commit .sqlx/ with the change.
- After changing routes/DTOs: `just gen-api`.
- External service (an LLM, mail, payment): a trait in app, its HTTP client behind it with the
  timeout as a named `const`, and a fake that main.rs picks only when an env flag is set (e2e
  sets it, never compose.yaml), so tests never call the real service. The same flag switches
  scheduled jobs off, so they don't race the tests.
- clippy's `as_conversions` fires on a SQLx type override (`col AS "col: _"`): silence it on
  that function with `#[expect(clippy::as_conversions, reason = "sqlx type override")]`.

## Tests
- domain: plain `#[test]` + proptest for validated types. No DB.
- app: `#[sqlx::test(migrator = "db::MIGRATOR")]` (fresh DB per test, real Postgres). No DB mocks.
- api: tests/*.rs with `#[sqlx::test(migrator = "app::MIGRATOR")]`, requests via `oneshot`
  (see tests/http.rs).
- One test per behavior, named as the behavior: `taken_title_is_rejected`.
- Run only what you touch while iterating: `cargo nextest run -p <crate>`.
