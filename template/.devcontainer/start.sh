#!/usr/bin/env bash
# Runs on every start of the dev container, then runs the given command (default: a shell).
set -euo pipefail
cd /workspace

# Named volumes are created root-owned.
sudo chown "$(id -u):$(id -g)" ~/build frontend/node_modules e2e/node_modules ~/.claude \
  "$CARGO_HOME/registry"
mkdir -p "$CARGO_TARGET_DIR"

sudo bash .devcontainer/init-firewall.sh

# Dependencies: install only when the lockfile changed since the last install.
for dir in frontend e2e; do
  hash=$(sha256sum "$dir/package-lock.json" | cut -d' ' -f1)
  if [ "$(cat "$dir/node_modules/.lock-hash" 2>/dev/null)" != "$hash" ]; then
    echo "installing $dir dependencies..."
    (cd "$dir" && npm ci --no-audit --no-fund --loglevel=error)
    echo "$hash" >"$dir/node_modules/.lock-hash"
  fi
done

just migrate >/dev/null

if [ "${1:-}" = bash ] && [ -t 0 ]; then
  cat <<'EOF'

Ready. Start Claude Code with `claude` and describe the feature you want.
Commands: `just` lists them (`just verify` runs every check).

EOF
fi
exec "$@"
