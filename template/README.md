# __PROJECT_NAME__

Rust (Axum, SQLx, Postgres) backend and Angular frontend, set up so an AI can write most of the
code while tools, tests and CI catch its mistakes.

## Start

You need [Docker](https://docs.docker.com/get-docker/). Edit files with any editor.

```
docker compose run --rm dev   # a shell with every tool and a database (first time ~10 min)
claude                        # inside it: describe the feature you want
```

- `claude` also works on your computer, outside the container: the checks it must pass still
  run in the container. Inside, Claude has every tool at hand, so prefer it.
- The first start asks for your name and email for git commits (kept in this project).
- Claude Code starts in auto mode: routine commands run without asking; adding a dependency,
  editing the checks, `git push` and commands that discard work still ask (`/config` to change).
- `docker compose up --build` (on your machine) runs the production-like app on
  http://localhost:8080: nginx, the backend and Postgres, as Docker images.

## Settings

Optional, in a `.env` file next to `compose.yaml` (never committed):

| Variable | Default | What |
|---|---|---|
| `APP_PORT` | `8080` | port of the production-like app, reachable from this computer only |
| `POSTGRES_PASSWORD` | `dev` | database password |

## Working with the AI

- Describe what you want as a few acceptance criteria ("a user can …"). The AI uses the `/tdd`
  skill: it asks only the product questions it can't settle with a usual default, writes the
  tests first, and ends with a table of criteria and test names (say "show me the tests first"
  to review them before it implements).
- It works on a branch and can't finish until the tests and checks for what it changed pass.
- You review the pull request's checks and behavior; CI is the gate to `main` (make the `check`
  job required in the repository's branch protection: GitHub offers it on public repositories,
  or private ones with a paid plan. Without it, CI still runs and reports, but doesn't block).
- Rules for the AI: `CLAUDE.md`, `backend/CLAUDE.md`, `frontend/CLAUDE.md`.
  Settled decisions: `docs/decisions.md`.

## Commands

| Command | What |
|---|---|
| `just quick` | type-check backend and frontend (seconds) |
| `just verify` | everything the AI must pass before finishing |
| `just migrate` | check (squawk) and apply new database migrations |
| `just reset-db` | recreate the dev database from the migrations |
| `just sql "<query>"` | run SQL on the dev database (`EXPLAIN ANALYZE ...` for a slow query) |
| `just gen-api` | regenerate the typed Angular client from the backend's OpenAPI |
| `just e2e` | Playwright main flows (inside the container) |
| `just up` / `just down` | production-like stack (on your computer) |
| `just remove-example` | delete the notes example <!-- example: notes --> |

## What's included

- A layered Rust workspace (domain, db, app, api) where the compiler enforces the layers, SQL
  checked against the real schema at compile time, and an OpenAPI spec the Angular client is
  generated from.
- One error format (Problem Details) from the backend to the screen, logs with request ids,
  security headers, accessibility checks.
- CI: lints, tests, coverage, dependency and migration checks, end-to-end tests.
- A small notes feature through every layer, with its tests, for the AI to copy. <!-- example: notes -->
