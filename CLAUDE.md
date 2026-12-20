# Blueprint rules

This repo makes projects: `new.sh` / `new.ps1` copy template/ into a new folder.
template/CLAUDE.md guides work inside a project; this file guides work on the blueprint.

- Lean: the smallest idiomatic change, with the standard tool for the job. Before adding an
  argument, check the tool's default and leave out what restates it. Remove before you add (see
  template/CLAUDE.md, Lean). Comments: one line of *why*.
- Code in template/ is what the AI copies: KISS, but secure, performant and idiomatic for the
  version in use (check the official docs for the current recommended API). Write it as a
  project contributor would: follow template/CLAUDE.md and its backend/frontend guides
  (tests with every change, `just verify` green, small commits).
- template/ must work as created: the `template` workflow proves it (all checks, Docker stack,
  Playwright, `just remove-example`). Keep BLUEPRINT.md and the template README in step.
- Out of scope: production (deploy, backups, monitoring), sign-in, sandboxing the AI.
