#!/bin/sh
# Loop: dump the database, encrypt it for BACKUP_AGE_RECIPIENT (the private key is NOT on this
# server), upload it to BACKUP_TARGET, delete dumps older than 30 days, ping the heartbeat URL.
# If the pings stop, the heartbeat service alerts you.
set -eu -o pipefail
ping() { [ -z "${BACKUP_HEARTBEAT_URL:-}" ] || wget -q -T 10 -O /dev/null "$BACKUP_HEARTBEAT_URL$1" || true; }
while true; do
  name="app-$(date -u +%Y%m%dT%H%M%SZ).dump.age"
  if pg_dump --format=custom | age -r "$BACKUP_AGE_RECIPIENT" | rclone rcat "$BACKUP_TARGET/$name" \
    && rclone delete --min-age 30d "$BACKUP_TARGET"; then
    echo "backup ok: $name"
    ping ""
  else
    echo "backup FAILED" >&2
    ping "/fail"
  fi
  sleep "${BACKUP_INTERVAL:-21600}"
done
