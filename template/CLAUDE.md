# Project rules

Rust (Axum, SQLx) backend + Angular frontend. See backend/CLAUDE.md and frontend/CLAUDE.md.
Settled decisions are in docs/decisions.md: don't re-debate them, propose an update instead.

## Workflow
- New behavior = `/tdd` skill: acceptance criteria → tests → user approves test names → implement.
- While iterating: `just quick` and tests of the crate/feature you touch.
- When you stop to wait for the user (a question, the TDD checkpoint), start the message with
  `QUESTION:`. Any other stop runs the Stop hook: tests + checks of what you changed must pass.
- Work on a branch, never on main. Commit after each green step, small commits. Never push.

## Lean
- Smallest change that solves the task. No unrequested features, options, abstractions or refactors.
- Prefer std / framework built-ins. Never add a dependency without asking (CI blocks it unapproved).
- No comments that restate code. Comment only a non-obvious *why*.
- No checks the types already guarantee. Delete dead code, don't comment it out.
- Replies: what changed + check status. No essays.

## Safety (production rules)
- Every API route requires a signed-in user (`AuthUser`) unless the task says it's public;
  public routes declare `security(())`. A test fails for any route that doesn't follow this.
- Never log or return secrets, passwords, tokens, cookies or personal data (emails, names):
  log ids. Error details shown to users must not leak internals.
- Migrations must work with the previous release's code (deploys and rollbacks run old code on
  the new schema): add columns nullable or with a default; rename/drop only in a later release.
- Lists are paginated (`limit` ≤ 100). Every query filtering a big table has an index.

## Never
- Edit generated code: frontend/src/app/api/, backend/.sqlx/ (regenerate instead).
- Read or edit .env.
- Silence checks: `unwrap()`, `unsafe`, `#[allow]`, `any`, `as` casts, `!`, `@ts-ignore` and
  `eslint-disable` are blocked by lints; if a lint is truly wrong, use
  `#[expect(lint, reason = "...")]` (Rust) and say so in your reply.
