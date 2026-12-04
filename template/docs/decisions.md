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
- API errors use RFC 9457 Problem Details: one typed error shape for the frontend.

## Security
- Sign-in: Google (OpenID Connect, code flow + PKCE, handled by the backend) and email/password
  (argon2id). Server-side sessions in Postgres, HttpOnly Secure SameSite=Lax cookie, 30 days.
- Tokens never reach the browser and only hashes of session tokens are stored.
- A Google sign-in with a verified email takes over an unverified password account with the same
  email (removes its password and sessions): prevents account pre-hijacking.
- Email verification and password reset: next feature, needs a mail service (trait in app).
- Deny by default: every route needs `AuthUser` unless declared public; a test checks all routes.
- CSRF: double-submit cookie (Angular HttpClient's built-in XSRF support) + SameSite cookies.
- Content-Security-Policy with `script-src 'self'`; inlined critical CSS is off for it.
- Rate limits in nginx: 20 req/s per IP on the API, 10/min on login and register.
- Database roles: migrations as app_owner, the API as app_rw (no DDL).
- Dependencies: the AI asks; CI blocks lockfile changes without the `deps-approved` label;
  Dependabot updates wait 7 days after release.
- The dev container has no Docker socket and an outbound allowlist (safe autonomous runs).

## Operations
- Production: one VPS, Docker Compose, Caddy for HTTPS. Images tagged by git SHA on GHCR.
- Deploy on merge to main; automatic return to the previous version if healthchecks fail;
  manual rollback by redeploying an earlier SHA.
- Migrations run as a separate one-shot step before the new backend starts; they must stay
  compatible with the previous release (expand, then contract in a later release).
- Backups: encrypted pg_dump every 6 h to off-site S3 storage (max 6 h of data loss), 30 days
  kept, heartbeat alert; restored automatically every week to prove they work.
  Point-in-time recovery (WAL archiving) when the data becomes too valuable for 6 h.
- Observability: JSON logs with request ids (never query strings or personal data), /api/health
  for uptime checks. Error tracking (e.g. Sentry): to add before real users.

## Workflow
- TDD via /tdd skill with a human checkpoint on test names; Stop hook requires tests + green checks.
- Lean over complete: no speculative abstractions; /simplify for changes over ~100 lines.
- Development happens in a dev container (`docker compose run --rm dev`): same toolchain
  everywhere, any editor, safe AI autonomy. Tools are baked into its image: starts in seconds.
