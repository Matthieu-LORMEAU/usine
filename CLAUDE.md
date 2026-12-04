# Blueprint rules

This repo makes projects: `new.sh` / `new.ps1` copy template/ into a new folder.
template/CLAUDE.md guides work inside a project; this file guides work on the blueprint.

- Lean: the smallest idiomatic change, with the standard tool for the job. Before adding an
  argument, check the tool's default and leave out what restates it. Comments: one line of *why*.
- template/ must work as created: the `template` workflow proves it (all checks, Docker stack,
  Playwright, `just remove-example`). Keep BLUEPRINT.md and the template README in step.
- Out of scope: production (deploy, backups, monitoring), sign-in, sandboxing the AI.
