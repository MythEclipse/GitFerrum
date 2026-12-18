#!/usr/bin/env bash
# ─── GitFerrum host-side deploy ──────────────────────────────────────────────
#
# Runs ON the deployment host, as root, from the SSH forced command
# `/usr/local/bin/gh-actions-gitferrum` as `deploy <run-id> <sha>`.
#
# The CI workflow never pushes a payload. It only asks for this script to run,
# and the host pulls the release artifact of that run from the GitHub API with
# its own `gh` login, verifies the digest, installs the release, runs
# migrations, flips the `current` symlink, restarts the units and proves /up
# answers 200.
#
# Host-specific settings live in $GITFERRUM_DEPLOY_ENV (default
# /etc/gitferrum/deploy.env), not in this file:
#
#   DEPLOY_REPO=owner/GitFerrum        GitHub repository (required)
#   DEPLOY_APP_ROOT=/opt/gitferrum     releases/<sha>/, current symlink
#   DEPLOY_APP_USER=gitferrum          service user that runs migrations
#   DEPLOY_SERVICE=gitferrum.service   web service unit
#   DEPLOY_SSH_SERVICE=                optional SSH transport unit
#   DEPLOY_HEALTH_URL=http://127.0.0.1:8000/up
#   DEPLOY_SECRET_WRAPPER=             optional prefix that supplies the app's
#                                      environment (e.g. a secret-manager wrapper)
#   DEPLOY_KEEP_RELEASES=5
#
# Usage: deploy.sh <run-id> <sha>
set -Eeuo pipefail

log() { echo "[deploy $(date -u +%H:%M:%S)] $*"; }
die() { echo "[deploy $(date -u +%H:%M:%S)] ERROR: $*" >&2; exit 1; }

DEPLOY_ENV="${GITFERRUM_DEPLOY_ENV:-/etc/gitferrum/deploy.env}"
if [[ -r "$DEPLOY_ENV" ]]; then
  set -a
  # shellcheck disable=SC1090
  . "$DEPLOY_ENV"
  set +a
fi

REPO="${DEPLOY_REPO:-}"
APP_ROOT="${DEPLOY_APP_ROOT:-/opt/gitferrum}"
RELEASES="$APP_ROOT/releases"
CURRENT="$APP_ROOT/current"
SERVICE="${DEPLOY_SERVICE:-gitferrum.service}"
SSH_SERVICE="${DEPLOY_SSH_SERVICE:-}"
APP_USER="${DEPLOY_APP_USER:-gitferrum}"
HEALTH_URL="${DEPLOY_HEALTH_URL:-http://127.0.0.1:8000/up}"
SECRET_WRAPPER="${DEPLOY_SECRET_WRAPPER:-}"
KEEP_RELEASES="${DEPLOY_KEEP_RELEASES:-5}"

[[ -n "$REPO" ]] || die "DEPLOY_REPO is not set (configure $DEPLOY_ENV)"

RUN_ID="${1:-}"
SHA="${2:-}"
[[ "$RUN_ID" =~ ^[0-9]+$ ]] || { echo "usage: deploy.sh <run-id> <sha>" >&2; exit 2; }
[[ "$SHA" =~ ^[0-9a-f]{40}$ ]] || { echo "usage: deploy.sh <run-id> <sha>" >&2; exit 2; }

# ─── self-update: the deploy script travels with the commit it deploys ───────
# Fetch this file from the repo at $SHA. If it differs from the copy that is
# running, replace it and re-exec so the release is deployed by the script that
# release carried — a fix to the deploy script then needs no manual copy to the
# host. The fetch failure is not fatal: deploying with the installed script is
# better than not deploying.
NEW_SCRIPT="$(mktemp /tmp/gitferrum-deploy.XXXXXX.sh)"
if gh api -H "Accept: application/vnd.github.raw" \
    "repos/$REPO/contents/deploy/deploy.sh?ref=$SHA" > "$NEW_SCRIPT" 2>/dev/null \
    && [ -s "$NEW_SCRIPT" ]; then
  if ! cmp -s "$NEW_SCRIPT" "$0"; then
    log "deploy.sh changed at $SHA — updating $0 and re-executing"
    install -m 0755 "$NEW_SCRIPT" "$0"
    rm -f "$NEW_SCRIPT"
    exec "$0" "$RUN_ID" "$SHA"
  fi
fi
rm -f "$NEW_SCRIPT"

WORK="$(mktemp -d /tmp/gitferrum-release.XXXXXX)"
trap 'rm -rf "$WORK"' EXIT

# ─── the run must be the one for this sha ────────────────────────────────────
head_sha="$(gh api "repos/$REPO/actions/runs/$RUN_ID" --jq .head_sha)" \
  || die "cannot read run $RUN_ID"
[ "$head_sha" = "$SHA" ] || die "run $RUN_ID is for $head_sha, not $SHA"

# ─── fetch the release artifact of THIS run ──────────────────────────────────
ARTIFACT_ID="$(gh api "repos/$REPO/actions/runs/$RUN_ID/artifacts" \
  --jq '.artifacts[] | select(.name == "gitferrum-release") | .id' | head -1)"
[ -n "$ARTIFACT_ID" ] || die "no gitferrum-release artifact in run $RUN_ID"

log "downloading artifact $ARTIFACT_ID"
gh api "repos/$REPO/actions/artifacts/$ARTIFACT_ID/zip" > "$WORK/artifact.zip"
mkdir -p "$WORK/stage" "$WORK/payload"
unzip -q "$WORK/artifact.zip" -d "$WORK/stage"

# Verify BEFORE unpacking: a truncated download or a CDN error page cannot
# reach the release dir.
expected="$(tr -d '[:space:]' < "$WORK/stage/payload.sha256")"
actual="$(sha256sum "$WORK/stage/payload.tar.gz" | awk '{print $1}')"
[ "$actual" = "$expected" ] || die "digest mismatch: got $actual want $expected"

tar -C "$WORK/payload" -xzf "$WORK/stage/payload.tar.gz"

# Refuse an incomplete payload BEFORE touching the live release.
[ -x "$WORK/payload/GitFerrum" ] || die "payload has no executable GitFerrum"
[ -f "$WORK/payload/public/build/manifest.json" ] || die "payload is missing public/build/manifest.json"
[ -f "$WORK/payload/resources/views/app.html" ] || die "payload is missing resources/views/app.html"

# ─── install the release directory ───────────────────────────────────────────
REL="$RELEASES/$SHA"
rm -rf "$REL.new" "$REL"
mkdir -p "$REL.new"
cp -a "$WORK/payload/." "$REL.new/"
chown -R root:root "$REL.new"
chmod -R a+rX "$REL.new"
chmod 0755 "$REL.new/GitFerrum"
mv "$REL.new" "$REL"
log "release $SHA installed at $REL"

# ─── apply pending migrations with the NEW binary, before it serves ──────────
log "running migrations"
# cd into the release: the framework reads `.env` from the working directory and
# an unreadable one (e.g. /root/.env, when runuser inherits root's cwd) is fatal,
# not optional. The release dir has no .env; the environment comes from the
# process environment (optionally through DEPLOY_SECRET_WRAPPER).
MIGRATE=(runuser -u "$APP_USER" --)
if [[ -n "$SECRET_WRAPPER" ]]; then
  read -r -a WRAPPER_WORDS <<< "$SECRET_WRAPPER"
  MIGRATE+=("${WRAPPER_WORDS[@]}")
fi
MIGRATE+=("$REL/GitFerrum" migrate --force)
if ! ( cd "$REL" && "${MIGRATE[@]}" ); then
  die "migration failed — current symlink untouched, service left on the previous release"
fi

# ─── flip the symlink atomically and restart ─────────────────────────────────
prev="$(readlink -f "$CURRENT" 2>/dev/null || true)"
ln -sfn "$REL" "$APP_ROOT/current.next"
mv -Tf "$APP_ROOT/current.next" "$CURRENT"
systemctl restart "$SERVICE"
if [[ -n "$SSH_SERVICE" ]] && systemctl cat "$SSH_SERVICE" >/dev/null 2>&1; then
  systemctl restart "$SSH_SERVICE" || true
fi

# ─── health: the unit being active is not enough, /up must answer 200 ────────
ok=0
for _ in $(seq 1 30); do
  code="$(curl -s -o /dev/null -w '%{http_code}' --max-time 5 "$HEALTH_URL" || true)"
  if [ "$code" = "200" ]; then ok=1; break; fi
  sleep 1
done

if [ "$ok" != "1" ]; then
  log "health check failed: $HEALTH_URL returned ${code:-no response}"
  systemctl --no-pager -l status "$SERVICE" | head -30 || true
  journalctl -u "$SERVICE" -n 40 --no-pager || true
  # Best-effort rollback to the previous release.
  if [ -n "$prev" ] && [ -d "$prev" ]; then
    ln -sfn "$prev" "$APP_ROOT/current.next"
    mv -Tf "$APP_ROOT/current.next" "$CURRENT"
    systemctl restart "$SERVICE" || true
    log "rolled back to $prev"
  fi
  die "deploy of $SHA failed the /up health check"
fi

# ─── keep the last N releases, never deleting the live one ───────────────────
live="$(readlink -f "$CURRENT")"
# shellcheck disable=SC2012
ls -1dt "$RELEASES"/*/ 2>/dev/null | tail -n +"$((KEEP_RELEASES + 1))" | while read -r old; do
  [ "$(readlink -f "$old")" = "$live" ] && continue
  rm -rf "$old"
done

log "deployed $SHA — $HEALTH_URL is 200"
