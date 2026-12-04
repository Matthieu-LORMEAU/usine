# __PROJECT_NAME__

Rust (Axum, SQLx, Postgres) backend and Angular frontend, set up so an AI can write most of the
code while tools, tests and CI catch its mistakes.

## Start

You need [Docker](https://docs.docker.com/get-docker/). Edit files with any editor.

```
docker compose run --rm dev   # a shell with every tool and a database (first time ~10 min)
claude                        # inside it: describe the feature you want
```

- The AI works inside this container: it can't touch the rest of your machine, and it can only
  reach an allowlist of sites (package registries, GitHub, Anthropic, docs).
- `docker compose up --build` (on your machine) runs the production-like app on
  http://localhost:8080.
- Editors that support dev containers (VS Code, JetBrains, ...) can open the same container
  ("Reopen in Container").

## Working with the AI

- Describe what you want as a few acceptance criteria ("a signed-in user can …"). The AI uses
  the `/tdd` skill: it writes the tests first and shows you a table of test names to approve.
- It works on a branch and can't finish until the tests and checks for what it changed pass.
- You review the pull request's checks and behavior; CI is the gate to `main`.
- Rules for the AI: `CLAUDE.md`, `backend/CLAUDE.md`, `frontend/CLAUDE.md`.
  Settled decisions: `docs/decisions.md`.

## Commands

| Command | What |
|---|---|
| `just quick` | type-check backend and frontend (seconds) |
| `just verify` | everything the AI must pass before finishing |
| `just migrate` | apply new database migrations |
| `just gen-api` | regenerate the typed Angular client from the backend's OpenAPI |
| `just e2e` | Playwright main flows (inside the container) |
| `just up` / `just down` | production-like stack (on your computer) |

## What's included

- Sign-in with Google and with email/password, sessions, CSRF protection, rate limits.
- Health check, logs with request ids, security headers, accessibility checks.
- CI: lints, tests, coverage, dependency and migration checks, end-to-end tests.
- Production on one server with HTTPS, automatic deploy and rollback, encrypted off-site
  backups tested weekly: see [deploy/RUNBOOK.md](deploy/RUNBOOK.md).

## Sign in with Google (optional)

Create an OAuth client (type "Web") in the Google Cloud console with the redirect URI
`https://<your-domain>/api/auth/google/callback`, then set `GOOGLE_CLIENT_ID` and
`GOOGLE_CLIENT_SECRET` in the server's `.env`. Without them, the Google button's endpoint
answers 404 and email/password still works.
