# L'Usine

**A starting point for building web apps with an AI, where the tools catch its mistakes so you
don't have to read every line.**

You describe what you want, the AI ([Claude Code](https://claude.com/claude-code)) writes the
code, and a production line of compiler, lints, tests and CI checks it before anything is
done. You stay on the product: what it should do, and whether it does it.

One command creates a full-stack project: a Rust backend (Axum, Postgres), an Angular
frontend, CI, and a production-like stack that runs on your computer, with a small example
feature going through every layer.

**Built with it:** [learn-sudoku.org](https://learn-sudoku.org)
([code](https://github.com/Matthieu-LORMEAU/learn-sudoku)): play sudoku and learn the
solving techniques, step by step.

## Why it works

- **Rules are enforced, not just written.** A rule the AI can only read gets broken, so each
  one is a compiler error, a lint, a test or a hook: no `unwrap` or `any`, SQL checked against
  the real schema, every error in one format, accessibility checked, and so on.
- **Every mistake becomes a short error message** the AI can fix on its own.
- **The AI can't say "done" until it's verified.** It must add tests with its changes, and
  the tests and checks of what it touched must pass, end-to-end flows included.
- **Lean code.** Tools flag what's unused; the AI is told to make the smallest change that
  works and to ask before adding a dependency.
- **You own the *what*.** You give a few acceptance criteria ("a user can..."); the AI asks
  only the product questions it can't settle, writes the tests first, then the code, and ends
  with a short table of criteria and tests for you to check.

The reasoning, the full list of guardrails and what has been validated are in
[BLUEPRINT.md](BLUEPRINT.md).

## Create a project

You need git, and [Docker](https://docs.docker.com/get-docker/) to work on the project. Any
editor works. Replace `my-app` with your project's name (lowercase letters, digits, dashes).

**In a bash terminal** (macOS, Linux, WSL, Git Bash)
```bash
curl -fsSL https://raw.githubusercontent.com/Matthieu-LORMEAU/usine/main/new.sh | bash -s my-app
```

**In PowerShell** (Windows; don't use the bash line there: `bash` in PowerShell starts WSL)
```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/Matthieu-LORMEAU/usine/main/new.ps1))) my-app
```

You get a folder `my-app/` with its own git history and only the project's files. Then:

```bash
cd my-app
docker compose run --rm dev   # a shell with every tool and a database (first time ~10 min)
claude                        # inside it: describe the feature you want
```

`claude` also works outside the container, on your computer: its checks still run in the
container.

`docker compose up --build` runs the app itself on http://localhost:8080. The project's own
README lists its commands.

## This repository

| Path | What |
|---|---|
| `template/` | the project, copied as is; `__PROJECT_NAME__` is replaced by the name |
| `new.sh`, `new.ps1` | the creation scripts |
| `BLUEPRINT.md` | why the project is built this way, and what is validated |
| `.github/workflows/template.yml` | creates a project on every OS and runs all its checks, weekly too |

## Contributing

Ideas, issues and pull requests are welcome. Change the template like a normal project: edit
`template/` and open a pull request; the `template` workflow proves new projects still work.
To try a change locally: `BLUEPRINT_DIR=$PWD bash new.sh demo-app /tmp`.
