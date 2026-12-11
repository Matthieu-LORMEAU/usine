---
name: tdd
description: Build a new behavior test-first from plain-language acceptance criteria. Use when the user gives acceptance criteria or asks for a new feature or behavior change.
---

# Test-driven development

1. **Criteria.** Restate the user's acceptance criteria as a numbered list. Don't invent behavior.
   If a product choice is open and a wrong guess means rework (what a field means, who sees
   what, what happens to existing data), STOP: ask all such questions in one message starting
   `QUESTION:`, each with the default you'd pick. Do the same for choices costly to undo: on a new
   project's first feature, who it's for and what the first version includes; a third-party
   service; personal data kept. Otherwise take the usual default and go on.
2. **Tests.** One test per criterion. Test behavior, not functions. Pick the lowest layer that proves it:
   - business rule → `#[test]` in crates/domain (proptest for validated types)
   - use case / persistence → `#[sqlx::test(migrator = "db::MIGRATOR")]` in crates/app
   - HTTP contract (status, Problem Details) → `#[sqlx::test(migrator = "app::MIGRATOR")]`
     in crates/api/tests/
   - main user flow only → Playwright in /e2e
   - UI behavior → `*.spec.ts`
   Name tests as the behavior: `taken_email_is_rejected`.
   Edge cases that criteria rarely state, worth a test when they apply: two requests at once
   (a limit or a last item: run them concurrently with `tokio::join!`), a time rule that must
   still hold at every later action (not only on create), repeated actions (twice the same).
   Stub missing signatures with `todo!()` so tests compile (clippy forbids it, so none survive).
3. **Red.** Run them, Playwright too (`just e2e` starts the backend and frontend itself). Each must
   fail because the behavior is missing, not for another reason.
4. **Plan.** Don't wait for approval: the table criterion → test name → layer, and the defaults
   you took, go in your final reply. Stop at red with the table only if the user asked to see
   the tests first.
5. **Green.** Write the minimum code to pass. Run only the touched crate/spec while iterating.
6. **Finish.** For a change over ~100 lines, invoke the `simplify` skill. Then `just verify` and
   `just e2e` (it runs here, starting what it needs; the Stop hook runs both). For a UI change,
   read its screenshots (frontend/CLAUDE.md). Commit.

Don't add tests beyond the criteria except for an edge case you found; then say which and why.
