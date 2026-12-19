#!/usr/bin/env bash
# Stop hook: Claude can't finish while changed code lacks tests or the checks for the parts it
# touched fail.
#   exit 2 + stderr        → Claude must keep working (the message tells it what's wrong)
#   exit 0 + systemMessage → Claude may stop, and the human sees why the work is NOT verified
set -uo pipefail
input=$(cat)
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
# Claude on the host: the checks need the dev container's tools, so the gate runs in there.
if ! command -v just >/dev/null && command -v docker >/dev/null; then
  exec docker compose --progress quiet run --rm -T dev bash .claude/hooks/stop-gate.sh <<<"$input"
fi

tell_human() {
  printf '{"systemMessage": %s}\n' "$(printf 'Stop gate: %s' "$1" | jq -Rs .)"
  exit 0
}
command -v jq >/dev/null || { echo '{"systemMessage":"Stop gate: jq is missing, checks were NOT run."}'; exit 0; }
git rev-parse --git-dir >/dev/null 2>&1 || exit 0

# Waiting for the human (a question, the TDD checkpoint): nothing to verify yet. Only a message
# that starts with QUESTION: counts, so the word elsewhere in a reply doesn't skip the checks.
first_line=$(jq -r '.last_assistant_message // ""' <<<"$input" | grep -v '^[[:space:]]*$' | head -n 1 || true)
grep -qE '^[[:space:]*#>]*QUESTION:' <<<"$first_line" && exit 0

state=.claude/.state
mkdir -p "$state"

block() { # $2: attempts before Claude may stop anyway
  local max=${2:-5} n=$(( $(cat "$state/blocks" 2>/dev/null || echo 0) + 1 ))
  if [ "$n" -gt "$max" ]; then
    rm -f "$state/blocks"
    tell_human "still blocked after $max attempt(s), so Claude stopped. The work is NOT verified: $(head -n 1 <<<"$1")"
  fi
  echo "$n" > "$state/blocks"
  echo "$1" >&2
  exit 2
}

untracked() { git ls-files --others --exclude-standard -z -- "$@"; }
fingerprint() { { git rev-parse HEAD 2>/dev/null; git diff HEAD 2>/dev/null; untracked | xargs -0 -r cat; } | sha256sum | cut -d' ' -f1; }

default=$(git symbolic-ref --quiet --short refs/remotes/origin/HEAD 2>/dev/null | sed 's|^origin/||')
[ -n "$default" ] || default=$(git rev-parse --verify --quiet main >/dev/null && echo main || echo master)

# Compare with the last state that passed, so committing doesn't hide unchecked work.
green_commit=$(cat "$state/green-commit" 2>/dev/null || true)
if [ -n "$green_commit" ] && git merge-base --is-ancestor "$green_commit" HEAD 2>/dev/null; then
  base=$green_commit
else
  base=$(git merge-base HEAD "$default" 2>/dev/null || git rev-parse --verify --quiet HEAD || git hash-object -t tree /dev/null)
fi
files=$( { git diff --name-only "$base"; untracked | tr '\0' '\n'; } | sort -u)

# Only code needs checks: files in top-level folders (docs/ and dot folders aside) and the justfile.
code=$(grep -vE '^(docs|\.[^/]*)/' <<<"$files" | grep -E '/|^justfile$')
[ -n "$code" ] || exit 0
[ "$(cat "$state/green" 2>/dev/null)" = "$(fingerprint)" ] && exit 0   # unchanged since green

[ "$(git branch --show-current)" = "$default" ] \
  && block "You're on $default. Move the work to a branch first (git switch -c <short-name>), then finish."

# Changed source needs a test: a changed test file, or a Rust test in the diff.
src=$(grep -E '^backend/crates/[^/]+/src/.*\.rs$|^frontend/src/app/.*\.ts$' <<<"$files" \
  | grep -vE '\.spec\.ts$|^frontend/src/app/api/|/src/main\.rs$|/src/bin/' || true)
if [ -n "$src" ]; then
  test_files=$(grep -E '\.spec\.ts$|^e2e/.*\.ts$|^backend/crates/[^/]+/tests/' <<<"$files" || true)
  rust_tests=$( { git diff "$base" -- backend | grep '^+'; untracked backend | xargs -0 -r cat; } \
    | grep -cE '#\[(tokio::|sqlx::)?test|proptest!' || true)
  [ -n "$test_files" ] || [ "${rust_tests:-0}" -gt 0 ] \
    || block "Source changed but no test was added or changed ($(tr '\n' ' ' <<<"$src" | cut -c1-200)). Use the tdd skill: tests for the new behavior first."
fi

command -v just >/dev/null || block "Neither just nor docker found: the checks can't run. Install Docker, or run Claude inside the dev container (docker compose run --rm dev)." 1

# Run only the checks for what changed, within a time budget (the hook timeout is 30 min).
deadline=$(( $(date +%s) + ${STOP_GATE_BUDGET:-1500} ))
run() {
  local left=$(( deadline - $(date +%s) )) out code
  [ "$left" -gt 0 ] || tell_human "checks ran out of time; the work is NOT verified. Make the tests faster or split the task."
  out=$(timeout "$left" just "$1" 2>&1)
  code=$?
  [ "$code" -eq 124 ] && tell_human "'just $1' timed out; the work is NOT verified. Make the tests faster or split the task."
  [ "$code" -eq 0 ] || block "'just $1' failed. Fix it before finishing:
$(tail -n 80 <<<"$out")"
}
if grep -q '^justfile$' <<<"$files"; then
  run verify
else
  if grep -q '^backend/' <<<"$files"; then run verify-backend; run gen-api; fi
  if grep -q '^frontend/' <<<"$files" || [ -n "$(git status --porcelain -- frontend/src/app/api)" ]; then
    run verify-frontend
  fi
  grep -qvE '^(backend|frontend|e2e)/' <<<"$code" && run verify-components
fi
grep -q '^backend/Cargo.lock$' <<<"$files" && run audit-backend
grep -q '^frontend/package-lock.json$' <<<"$files" && run audit-frontend
# Any code change can break a main flow the unit tests don't see (a new label, a moved route).
run e2e

fingerprint > "$state/green"
git rev-parse --verify --quiet HEAD > "$state/green-commit" || true
rm -f "$state/blocks"
exit 0
