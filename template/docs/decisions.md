# Decisions

One line each: decision, then why. Change by discussion, then update here.

## Stack and structure
- Rust + Axum + SQLx backend: type safety, compile-checked SQL, good compiler errors.
- Angular frontend: most opinionated framework, templates type-checked (strictTemplates).
- Frontend API types are generated from the backend OpenAPI spec: types can't drift.
- Layered workspace crates (domain/db/app/api): compiler enforces dependency direction.
- app calls db directly, no repository traits: less code; tests use real Postgres via #[sqlx::test].
- db functions take any executor; app opens transactions for multi-write use cases.
- Traits only for external services (mail, payment): the only things we fake in tests.
- Cross-domain processes live in app as use cases, no merged "XY" domains.
- Angular follows the Angular way, it doesn't mirror backend crates.
- API errors use RFC 9457 Problem Details: one typed error shape for the frontend; one Angular
  interceptor shows them.
- Lists page by "older than the last id" (UUIDv7 primary keys), at most 100 items: no OFFSET.
- Dates and times: the `time` crate (in the workspace, with sqlx and utoipa support on), `timestamptz` columns, UTC in
  the API; chrono is unmaintained (RUSTSEC-2026-0543), so cargo-deny refuses it.
- A small example feature (notes) shows every layer; `just remove-example` deletes it. <!-- example: notes -->

## Security
- Content-Security-Policy with `script-src 'self'` in the local nginx; inlined critical CSS is off for it.
- Dependencies: the AI asks; CI blocks lockfile changes without the `deps-approved` label;
  Dependabot updates wait 7 days after release.
- Migrations: squawk blocks locking operations; they add before they remove.

## Running it
- Locally, Docker Compose runs the same images as a server would (nginx + backend + Postgres);
  Playwright tests run against it in CI.
- JSON logs with request ids (never query strings or personal data), /api/health for checks.

## Workflow
- TDD via /tdd skill, stopping only for open product questions; Stop hook requires tests + green checks.
- Lean over complete: no speculative abstractions; /simplify for changes over ~100 lines.
- Development happens in a dev container (`docker compose run --rm dev`): same toolchain
  everywhere, any editor. Tools are baked into its image (versions in .devcontainer/tool-versions,
  shared with CI): starts in seconds. It is not a security boundary.
