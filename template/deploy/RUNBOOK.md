# Runbook: production on one server

Written for the owner. Each section is a checklist; the AI can walk you through any step.

## First setup (once, ~1 hour)

1. **Server**: any VPS with Debian/Ubuntu, 2 GB RAM or more. Install Docker
   (docs.docker.com/engine/install). Create a user `deploy` in the `docker` group and
   `/opt/app` owned by it. Firewall: allow only ports 22, 80, 443.
2. **DNS**: an A record for your domain pointing at the server.
3. **Secrets**: copy `.env.example` to `/opt/app/.env`, fill it in, `chmod 600 /opt/app/.env`.
4. **Backup key** (on your own computer, not the server): `age-keygen -o backup-key.txt`.
   Put the public key (`age1...`) in `.env` as `BACKUP_AGE_RECIPIENT`. Keep `backup-key.txt`
   in your password manager: without it, backups can't be read.
5. **Registry access** (on the server): `docker login ghcr.io` with a GitHub token that has
   only `read:packages`.
6. **GitHub settings** of the repository:
   - Branch protection on `main`: require a pull request and the `check` and `dependencies`
     checks. This is what stops broken or unreviewed code from reaching production.
   - Environment `production`: secrets `DEPLOY_SSH_KEY` (a key that can log in as `deploy`),
     `DEPLOY_KNOWN_HOSTS` (output of `ssh-keyscan <server>`), variable `DEPLOY_TARGET`
     (`deploy@<server>`). Optional: required reviewers, to approve each deploy.
   - Environment `backups`: secret `BACKUP_AGE_KEY` (contents of `backup-key.txt`),
     `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY` (read-only key is enough), variables
     `BACKUP_TARGET`, `S3_ENDPOINT`, `S3_PROVIDER`.
   - Label `deps-approved` (used to approve new dependencies).
7. **Monitoring**: add an uptime check (e.g. UptimeRobot, Better Stack) on
   `https://<domain>/api/health` (healthy = 204), and the backup heartbeat URL.
8. Merge to `main`: the deploy workflow builds and starts everything.

## Deploy
Merge a pull request into `main`. Watch Actions → deploy. If the new version doesn't become
healthy, `deploy.sh` restarts the previous one automatically and the workflow fails.

## Roll back
Actions → deploy → Run workflow → enter the commit SHA of a good earlier version.
Rolling back code never rolls back the database: that's why migrations must stay compatible
with the previous release (add first, remove in a later release).

## Restore from backup (data loss, broken server)
1. New server: follow "First setup" steps 1–5, then stop before deploying.
2. `docker compose -f compose.prod.yaml up -d db` (creates the roles), then restore the latest
   dump as the schema owner:
   `rclone cat <target>/<file> | age -d -i backup-key.txt | docker compose -f compose.prod.yaml exec -T db pg_restore --no-owner --role=app_owner -U postgres -d app`
3. Deploy (Actions → deploy → Run workflow with the current SHA).

The weekly restore-drill workflow proves this works; if it fails, fix it before anything else.

## Postgres major upgrade (e.g. 19 → 20)
Not automatic. Take a backup, then restore it into a new volume running the new version
(steps above), check, switch. Plan it; don't let Dependabot merge a major Postgres bump.
