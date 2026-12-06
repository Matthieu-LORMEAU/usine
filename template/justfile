# Run `just` to list recipes. Runs inside the dev container: `docker compose run --rm dev`.

default:
    @just --list

# Apply new migrations to the dev database (SQLx checks queries against it while compiling).
# squawk first: an applied migration must not be edited, so it is checked before it is applied.
migrate:
    find backend/migrations -name '*.sql' -exec squawk {} +
    cd backend && sqlx database create && sqlx migrate run

# Recreate the dev database from the migrations: after editing one not yet pushed
reset-db:
    cd backend && sqlx database reset -y -f

# SQL on the dev database, e.g. just sql "EXPLAIN ANALYZE SELECT ..."
[positional-arguments]
sql query:
    psql "$DATABASE_URL" -c "$1"

# Inner loop: type-check both sides (seconds)
quick:
    cd backend && cargo check --workspace --all-targets
    cd frontend && npx tsc --noEmit -p tsconfig.app.json

# Before finishing: the Stop hook runs the parts you touched (verify-backend, gen-api, verify-frontend)
verify: verify-backend gen-api verify-frontend

lint-backend: migrate
    cd backend && cargo fmt --check
    # Any warning fails, cargo's own too
    cd backend && CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --locked
    # Keeps backend/.sqlx in step with the queries (the Docker build compiles without a database);
    # commit it with the change. CI fails if the committed cache is stale.
    cd backend && cargo sqlx prepare --workspace -- --all-targets

verify-backend: lint-backend
    cd backend && cargo nextest run --workspace --locked

lint-frontend:
    cd frontend && npx prettier --check .
    cd frontend && npx ng lint
    cd frontend && npx knip
    cd frontend && npx ng build

verify-frontend: lint-frontend
    cd frontend && npx ng test --watch=false

# Regenerate backend/.sqlx after changing a query or the schema (verify does it too)
prepare:
    cd backend && cargo sqlx prepare --workspace -- --all-targets

# Regenerate the typed Angular client from the backend OpenAPI spec
gen-api:
    cd backend && cargo run --quiet --locked -p api --bin openapi > ../openapi.json
    cd frontend && npx ng-openapi-gen --input ../openapi.json --output src/app/api

# CI: like verify, plus coverage, supply chain, and tests run once (coverage runs them)
ci-backend: lint-backend && audit-backend
    cd backend && cargo llvm-cov nextest --workspace --locked --ignore-filename-regex '(main\.rs|/bin/)' --fail-under-lines 80

ci-frontend: lint-frontend && audit-frontend
    cd frontend && npx ng test --watch=false --coverage

# Supply chain: advisories (unmaintained too), licenses, sources. The Stop hook runs it when
# the lockfile changed, so a dependency CI would refuse is caught before finishing.
audit-backend:
    cd backend && cargo deny check

audit-frontend:
    cd frontend && npm audit --audit-level=high

# Playwright main flows; starts the backend and `ng serve` itself (works in the dev container)
e2e:
    cd e2e && npx playwright test

# Playwright (in the dev container) against the production-like stack: nginx, CSP, migrations,
# healthchecks. Runs on your machine (needs only Docker and just) and in CI.
e2e-stack:
    docker compose up -d --build --wait
    docker compose run --rm dev bash -c 'cd e2e && BASE_URL=http://frontend:8080 npx playwright test' \
      || (docker compose logs --tail 50 && exit 1)

# Production-like stack on http://localhost:8080
up:
    docker compose up --build

down:
    docker compose down

# Delete the notes example (backend, frontend, e2e, its doc lines), reset the dev database, regenerate
remove-example:
    #!/usr/bin/env bash
    set -euo pipefail
    rm -rf backend/crates/*/src/notes.rs backend/crates/api/tests/notes.rs \
      backend/migrations/*_notes.sql frontend/src/app/notes e2e/tests/notes.spec.ts
    touch backend/migrations/.gitkeep
    { git grep -l 'example: notes' -- ':!justfile' || true; } | xargs -r sed -i '/example: notes/d'
    # Crate dependencies only the example used. The workspace keeps them: the next feature needs
    # them back without a new approval.
    (cd backend && workspace=$(cat Cargo.toml) \
      && cargo remove -q -p domain thiserror uuid && cargo remove -q -p db domain \
      && cargo remove -q -p app domain && cargo remove -q -p app --dev sqlx \
      && cargo remove -q -p api domain uuid && cargo remove -q -p api --dev serde_json \
      && printf '%s\n' "$workspace" > Cargo.toml && cargo fmt)
    (cd frontend && npx prettier --log-level warn --write src/app/app.routes.ts)
    just reset-db >/dev/null
    just prepare gen-api
    sed -i '/^# Delete the notes example/,$d' justfile
    sed -i '${/^$/d}' justfile
    echo "Example removed. Check everything with: just verify"
