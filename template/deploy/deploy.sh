#!/usr/bin/env bash
# On the server: deploy.sh <tag>. Starts the images built for git commit <tag>; if they don't
# become healthy, starts the previous tag again. Migrations are NOT rolled back, which is why
# every migration must work with the previous release's code (see CLAUDE.md, "Safety").
set -euo pipefail
cd "$(dirname "$0")"
new=${1:?usage: deploy.sh <tag>}
prev=$(cat .deployed-tag 2>/dev/null || true)
compose() { TAG=$1 docker compose -f compose.prod.yaml "${@:2}"; }

compose "$new" pull --quiet
if compose "$new" up -d --wait --wait-timeout 180 --remove-orphans; then
  echo "$new" > .deployed-tag
  docker image prune -f >/dev/null
  echo "deployed $new"
else
  echo "deploy of $new failed; logs:" >&2
  compose "$new" logs --tail 50 >&2 || true
  if [ -n "$prev" ]; then
    compose "$prev" up -d --wait --wait-timeout 180 && echo "rolled back to $prev" >&2
  fi
  exit 1
fi
