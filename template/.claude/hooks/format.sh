#!/usr/bin/env bash
# PostToolUse: format the file Claude just edited. Never blocks (verify checks formatting too).
input=$(cat)
# Runs in the dev container like the Stop hook: on the host, node_modules is an empty mount point.
if [ ! -f /.dockerenv ]; then
  grep -qE '"file_path": *"[^"]*\.(rs|ts|html|css|json)"' <<<"$input" || exit 0 # nothing to format
  command -v docker >/dev/null && cd "$CLAUDE_PROJECT_DIR" || exit 0
  exec docker compose --progress quiet run --rm -T -e CLAUDE_PROJECT_DIR dev \
    bash .claude/hooks/format.sh <<<"$input" >/dev/null 2>&1
fi
f=$(jq -r '.tool_input.file_path // empty' <<<"$input" 2>/dev/null) dir=$CLAUDE_PROJECT_DIR
f=${f//\\//} dir=${dir//\\//} # Windows host paths
f=/workspace/${f#"$dir"/} # the project is /workspace in the container
case "$f" in
  */frontend/src/app/api/*) ;; # generated
  *.rs) (cd /workspace/backend && rustfmt --edition 2024 "$f" >/dev/null 2>&1) ;;
  */frontend/*.ts|*/frontend/*.html|*/frontend/*.css|*/frontend/*.json|*/e2e/*.ts)
    /workspace/frontend/node_modules/.bin/prettier --write "$f" >/dev/null 2>&1 ;;
esac
exit 0
