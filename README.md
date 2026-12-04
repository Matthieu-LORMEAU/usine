# L'Usine

A software factory: the AI builds, the production line makes the code trustworthy, you focus
on the product. One command creates a full-stack project (Rust/Axum/Postgres backend, Angular
frontend) where tools, tests and CI catch the AI's mistakes. A new project starts with a small
example feature through every layer, CI, and a production-like stack that runs on your computer.

## Create a project

You need git, and Docker to work on the project. Any editor works.
Replace `my-app` with your project's name (lowercase letters, digits, dashes).

**In a bash terminal** (macOS, Linux, WSL, Git Bash)
```bash
curl -fsSL https://raw.githubusercontent.com/Matthieu-LORMEAU/usine/main/new.sh | bash -s my-app
```

**In PowerShell** (Windows; don't use the bash line there: `bash` in PowerShell starts WSL)
```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/Matthieu-LORMEAU/usine/main/new.ps1))) my-app
```

While this repository is private, the commands above can't download the script. With the
[GitHub CLI](https://cli.github.com/) signed in (`gh auth login`), use instead (bash, then PowerShell):

```bash
gh api repos/Matthieu-LORMEAU/usine/contents/new.sh -H "Accept: application/vnd.github.raw" | bash -s my-app
```
```powershell
& ([scriptblock]::Create((gh api repos/Matthieu-LORMEAU/usine/contents/new.ps1 -H "Accept: application/vnd.github.raw" | Out-String))) my-app
```

You get a folder `my-app/` with its own git history (one commit) and only the project's files.
Then `cd my-app`, `docker compose run --rm dev` (a shell with every tool and a database), and
`claude` inside it to start asking for features.

## This repository

| Path | What |
|---|---|
| `template/` | the project, copied as is; `__PROJECT_NAME__` is replaced by the name |
| `new.sh`, `new.ps1` | the creation scripts |
| `BLUEPRINT.md` | why the project is built this way, and what is validated |
| `REVIEW-PROMPT.md` | prompt for an independent review of the blueprint |
| `.github/workflows/template.yml` | creates a project on every OS and runs all its checks, weekly too |

Change the template like a normal project: edit `template/`, open a pull request, and the
`template` workflow proves that new projects still work. To try changes locally:
`BLUEPRINT_DIR=$PWD bash new.sh demo-app /tmp`.
