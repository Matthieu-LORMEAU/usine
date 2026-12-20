#!/usr/bin/env bash
# Runs on every start of the dev container, then runs the given command (default: a shell).
set -euo pipefail
cd /workspace

# Root part: runs first, then the script restarts itself as the vscode user.
if [ "$(id -u)" = 0 ]; then
  # On Linux hosts the project folder keeps your user id: vscode takes it, so both can write.
  # (Docker Desktop on Windows/macOS maps ownership itself: the folder shows as root.)
  uid=$(stat -c %u /workspace) gid=$(stat -c %g /workspace)
  caps=()
  if [ "$uid" = 0 ]; then
    # Only a file's owner (or FOWNER) may set its times, which `cargo sqlx prepare` does;
    # without it, prepare deletes the whole build instead.
    caps=(--inh-caps=+fowner --ambient-caps=+fowner)
  elif [ "$uid" != "$(id -u vscode)" ]; then
    groupmod -o -g "$gid" vscode
    usermod -o -u "$uid" vscode
  fi
  # Named volumes are created root-owned.
  volumes=(/home/vscode/build frontend/node_modules e2e/node_modules /home/vscode/.claude
    "$CARGO_HOME/registry")
  chown vscode:vscode "${volumes[@]}"
  # Files a root process left (`docker compose exec` runs as root) make npm ci and ng build fail
  # with EACCES: give them back (under a second, -xdev keeps each search on its own mount).
  [ "$uid" = 0 ] || find "${volumes[@]}" /workspace -xdev ! -user vscode \
    -exec chown -h vscode:vscode {} +
  exec setpriv --reuid=vscode --regid=vscode --init-groups "${caps[@]}" \
    env HOME=/home/vscode USER=vscode bash "$0" "$@"
fi

mkdir -p "$CARGO_TARGET_DIR"

# Dependencies: install only when the lockfile changed since the last install.
for dir in frontend e2e; do
  hash=$(sha256sum "$dir/package-lock.json" | cut -d' ' -f1)
  if [ "$(cat "$dir/node_modules/.lock-hash" 2>/dev/null)" != "$hash" ]; then
    echo "installing $dir dependencies..."
    (cd "$dir" && npm ci --no-audit --no-fund --loglevel=error)
    echo "$hash" >"$dir/node_modules/.lock-hash"
  fi
done >&2 # stdout may be the Stop hook's JSON

# A failing migration must not lock you out of the container that fixes it.
just migrate >/dev/null || echo "Migrations failed (see above): fix the migration, then 'just migrate' (or 'just reset-db')." >&2

# Commits need an identity, and this container doesn't see the one on your computer.
# Asked once, kept in the project's .git/config.
if [ -t 0 ] && ! git config user.email >/dev/null; then
  echo "Git needs your name and email for commits (saved in this project only)."
  read -rp "Name: " git_name && git config user.name "$git_name"
  read -rp "Email: " git_email && git config user.email "$git_email"
fi

# Auto mode: routine commands run unasked, the ask and deny rules in .claude/settings.json still
# stop. Set once in this project's Claude settings (a project file can't); /config changes it.
settings=/home/vscode/.claude/settings.json
if ! jq -e .permissions.defaultMode "$settings" >/dev/null 2>&1; then
  { cat "$settings" 2>/dev/null || echo '{}'; } | jq '.permissions.defaultMode = "auto"' >"$settings.new"
  mv "$settings.new" "$settings"
fi

if [ "${1:-}" = bash ] && [ -t 0 ]; then
  cat <<'EOF'

Ready. Start Claude Code with `claude` and describe the feature you want.
Commands: `just` lists them (`just verify` runs every check).

EOF
fi
exec "$@"
