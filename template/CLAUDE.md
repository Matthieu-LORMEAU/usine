# Project rules

Rust (Axum, SQLx) backend + Angular frontend. See backend/CLAUDE.md and frontend/CLAUDE.md.
Settled decisions are in docs/decisions.md: don't re-debate them, propose an update instead.

## Workflow
- New behavior = `/tdd` skill: acceptance criteria → open product questions (if any) → tests → implement.
- While iterating: `just quick` and tests of the crate/feature you touch.
- When you stop to wait for the user (a question), start the message with
  `QUESTION:`. Any other stop runs the Stop hook: tests + checks of what you changed and the
  Playwright main flows must pass. Asked to skip tests, say so before writing code (the hook
  will block) and offer the smallest set that covers the change.
- Outside the dev container (no `just` in your shell), run tools in it:
  `docker compose run --rm -T dev just quick`. The hooks always run there.
- The shell starts at the project root and a `cd` carries over to later commands: run git and
  file reads from the root with paths (`cat backend/Cargo.toml`), and `cd` only with the tool
  that needs its folder (`cd frontend && npx ng generate component <name>`).
- A new top-level folder of code (a worker, another language) is a component: before its
  feature code, add a `verify-<folder>` recipe (lint + tests) and its Dependabot entry, and pin
  its dependencies in a lockfile (`just verify-components` checks the first two).
- Work on a branch (`git switch -c <name>`), never on main. Commit after each green step, small
  commits. Never push.

## Lean
- Smallest idiomatic change that solves the task, with the standard tool for the job.
  No unrequested features, options or abstractions.
- Remove before you add. Before adding code, a rule, a setting or a special case, check whether
  something already there is wrong, redundant or no longer needed, and fix, replace or delete it
  instead. A patch on top of a patch is a smell. Refactoring is part of every task, not a cleanup
  for later (boy scout rule): leave the code the task touches cleaner than you found it. Report
  lines added and removed.
- Idiomatic means the current recommended way for the version in use (Rust 2024, Angular 22:
  signals, signal forms): check the official docs, don't write from older habits.
- Never hand-roll what a library built for the task already solves (autocomplete, maps,
  carousels, rich text, charts, dates, solvers, ML models...): use the recognized, widely used,
  maintained one (typically 10k+ GitHub stars). Judge by what you'd otherwise write: more than
  a few dozen lines, or code hard to read and maintain, means use the library; a few clear
  lines mean it's overkill. Ask before adding a dependency (CI blocks it unapproved).
- No comments that restate code. Comment only a non-obvious *why*.
- No checks the types already guarantee. Delete dead code, don't comment it out.
- Replies: what changed + check status. No essays.

## Settings and constants
No value with a meaning hardcoded where it's used (a URL, a limit, a delay, a schedule, a time
zone, a model): name it once, at the level that owns it.
- Changes per deployment (URLs, keys, schedules, time zone): an env var, read and validated once
  at startup in the entry point (backend: `api/src/main.rs`; a component: its main), its default
  a `const` there and only there. compose.yaml passes it as `${NAME:-}` (empty means unset), no
  second default; the README lists it. Only variables compose alone uses (the dev database
  password) keep their default in compose.
- A rule of the code (caps, batch sizes, retries, timeouts, poll intervals): a named `const` at
  the top of the module that owns it, with its why. Needed in two places: one source, or a
  comment linking the copies.
- Time: instants are UTC everywhere (`timestamptz`, RFC 3339 in the API). Convert to local only
  at the edge that needs it: the frontend shows instants in the device's time zone and locale;
  the backend converts with a configured zone (an env var, passed as a query parameter:
  `AT TIME ZONE $n`) only for a business rule on local days or hours, or text an LLM reads.
  No zone or locale hardcoded in a query or a component.

## Safety
- Never log or return secrets, passwords, tokens, cookies or personal data (emails, names):
  log ids. Error details shown to users must not leak internals.
- Migrations add before they remove: new columns nullable or with a default; rename or drop
  only once no code uses the old one. Running code then keeps working on the new schema.
- Lists are paginated (`domain::page::Limit`, ≤ 100). Every query filtering a big table has an index.

## Example <!-- example: notes -->
- `notes` is a small example feature through every layer and its tests: copy its patterns. <!-- example: notes -->
- `just remove-example` deletes it when the project no longer needs it. <!-- example: notes -->

## Never
- Edit generated code: frontend/src/app/api/, backend/.sqlx/ (regenerate instead).
- Read or edit .env.
- Work around a lint: if one is truly wrong, use `#[expect(lint, reason = "...")]` (Rust) and
  say so in your reply.
