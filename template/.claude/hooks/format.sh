#!/usr/bin/env bash
# PostToolUse: format the file Claude just edited. Never blocks (verify checks formatting too).
f=$(jq -r '.tool_input.file_path // empty' 2>/dev/null)
case "$f" in
  */frontend/src/app/api/*) ;; # generated
  *.rs) (cd "$CLAUDE_PROJECT_DIR/backend" && rustfmt --edition 2024 "$f" >/dev/null 2>&1) ;;
  */frontend/*.ts|*/frontend/*.html|*/frontend/*.css|*/frontend/*.json|*/e2e/*.ts)
    "$CLAUDE_PROJECT_DIR/frontend/node_modules/.bin/prettier" --write "$f" >/dev/null 2>&1 ;;
esac
exit 0
