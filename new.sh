#!/usr/bin/env bash
# Creates a new project from this blueprint. Needs only git.
# macOS, Linux, WSL, Git Bash. Usage: new.sh <project-name> [parent-folder]
# Everything is inside main(), so a partly downloaded `curl | bash` runs nothing.
set -euo pipefail

main() {
  local repo=${BLUEPRINT_REPO:-https://github.com/Matthieu-LORMEAU/usine.git}
  local ref=${BLUEPRINT_REF:-main}
  local name=${1:-} parent=${2:-.} src dest file content committed

  if [ -z "$name" ] && [ -r /dev/tty ]; then
    read -rp "Project name: " name </dev/tty
  fi
  if ! [[ $name =~ ^[a-z][a-z0-9-]{0,38}[a-z0-9]$ ]]; then
    echo "Project name: 2-40 characters, lowercase letters, digits and dashes, starting with a letter." >&2
    exit 1
  fi
  dest="$parent/$name"
  if [ -e "$dest" ]; then
    echo "$dest already exists." >&2
    exit 1
  fi

  if [ -n "${BLUEPRINT_DIR:-}" ]; then # a local copy of the blueprint (its own CI uses this)
    src="$BLUEPRINT_DIR/template"
  else
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    git -c core.autocrlf=false clone --quiet --depth 1 --branch "$ref" "$repo" "$tmp/blueprint" </dev/null
    src="$tmp/blueprint/template"
  fi
  cp -R "$src" "$dest"
  cd "$dest"

  grep -rl __PROJECT_NAME__ . | while IFS= read -r file; do
    content=$(<"$file")
    printf '%s\n' "${content//__PROJECT_NAME__/$name}" >"$file"
  done

  git init --quiet
  git symbolic-ref HEAD refs/heads/main
  git add -A
  git ls-files -z '*.sh' | xargs -0 git update-index --chmod=+x
  if git commit --quiet -m "Initial commit" </dev/null 2>/dev/null; then
    committed="Created and committed"
  else
    committed="Created (not committed: set git user.name and user.email, then commit)"
  fi

  cat <<EOF

$committed: $(pwd)

Next:
  cd $name
  docker compose run --rm dev     # shell with every tool (first time ~10 min, then seconds)
  claude                          # inside it (or on your computer): describe the feature you want
Edit the files with any editor. The README lists the commands.
EOF
  # Every tool (Rust, Node, Postgres, browsers) lives in the dev container: Docker is all the computer needs.
  command -v docker >/dev/null || echo "Docker is missing: install it first, https://docs.docker.com/get-docker/" >&2
}

main "$@"
