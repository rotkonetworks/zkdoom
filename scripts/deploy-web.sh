#!/usr/bin/env bash
# Build the WebGPU-first wasm bundle and deploy web/ to ligerito.rotko.net/zkdoom/.
#
# The server side is not in this repo (web/pkg-rv32i is gitignored, no CI), so
# the deploy is a manual/rsync step run from a machine with SSH access.
#
# Env overrides (no credentials embedded):
#   DEPLOY_HOST   SSH host/user, e.g. deploy@ligerito.rotko.net   (default: unset)
#   DEPLOY_PATH   Remote docroot for this site, e.g. /var/www/zkdoom (default: unset)
#   DEPLOY_SSH    SSH options passed to rsync, e.g. "-i ~/.ssh/id_*" (default: -e ssh)
#   SKIP_BUILD    1 to reuse an existing web/pkg-rv32i build
set -euo pipefail

cd "$(dirname "$0")/.."
ROOT="$(pwd)"

if [ "${SKIP_BUILD:-0}" != "1" ]; then
  ./crates/zkdoom-rv32i-wasm/build_wasm_parallel.sh
fi

# Guard: refuse to ship a stale build that lacks the WebGPU-first exports.
DTS_FILE="$ROOT/web/pkg-rv32i/zkdoom_rv32i_wasm.d.ts"
WASM_FILE="$ROOT/web/pkg-rv32i/zkdoom_rv32i_wasm_bg.wasm"
[ -f "$WASM_FILE" ] || {
  echo "error: $WASM_FILE missing — build first" >&2; exit 1; }
[ -f "$DTS_FILE" ] || {
  echo "error: $DTS_FILE missing — build first" >&2; exit 1; }
for sym in init_webgpu step_and_prove_batch_async webgpu_adapter; do
  grep -q "$sym" "$DTS_FILE" || {
    echo "error: $DTS_FILE missing export '$sym' — stale build?" >&2; exit 1; }
done
md5sum "$WASM_FILE"

if [ -z "${DEPLOY_HOST:-}" ] || [ -z "${DEPLOY_PATH:-}" ]; then
  echo "Built web/ locally, but DEPLOY_HOST/DEPLOY_PATH not set — nothing uploaded."
  echo "Set them, e.g.: DEPLOY_HOST=deploy@host DEPLOY_PATH=/var/www/zkdoom $0"
  exit 0
fi

# shellcheck disable=SC2086
rsync -avz --delete --exclude serve.py ${DEPLOY_SSH:--e ssh} web/ "$DEPLOY_HOST:$DEPLOY_PATH/"
echo "Deployed web/ to $DEPLOY_HOST:$DEPLOY_PATH"
