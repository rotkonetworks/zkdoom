#!/usr/bin/env bash
# Build the WebGPU-first wasm bundle and deploy web/ to ligerito.rotko.net/zkdoom/.
#
# The server side is not in this repo (web/pkg is gitignored, no CI), so the
# deploy is a manual/rsync step run from a machine with SSH access.
#
# Env overrides (no credentials embedded):
#   DEPLOY_HOST   SSH host/user, e.g. deploy@ligerito.rotko.net   (default: unset)
#   DEPLOY_PATH   Remote docroot for this site, e.g. /var/www/zkdoom (default: unset)
#   DEPLOY_SSH    SSH options passed to rsync, e.g. "-i ~/.ssh/id_*" (default: -e ssh)
#   SKIP_BUILD    1 to reuse an existing web/pkg build
set -euo pipefail

cd "$(dirname "$0")/.."
ROOT="$(pwd)"

if [ "${SKIP_BUILD:-0}" != "1" ]; then
  (cd crates/zkdoom-wasm && wasm-pack build --release --target web --out-dir "$ROOT/web/pkg")
fi

# Guard: refuse to ship a stale build that lacks the WebGPU-first worker path.
grep -q 'init_webgpu' web/prover-worker.js || {
  echo "error: web/prover-worker.js missing init_webgpu — stale build?" >&2; exit 1; }
grep -q 'prove_async' web/prover-worker.js || {
  echo "error: web/prover-worker.js missing prove_async — stale build?" >&2; exit 1; }
[ -f web/pkg/zkdoom_wasm_bg.wasm ] || {
  echo "error: web/pkg/zkdoom_wasm_bg.wasm missing — build first" >&2; exit 1; }
md5sum web/pkg/zkdoom_wasm_bg.wasm

if [ -z "${DEPLOY_HOST:-}" ] || [ -z "${DEPLOY_PATH:-}" ]; then
  echo "Built web/ locally, but DEPLOY_HOST/DEPLOY_PATH not set — nothing uploaded."
  echo "Set them, e.g.: DEPLOY_HOST=deploy@host DEPLOY_PATH=/var/www/zkdoom $0"
  exit 0
fi

# shellcheck disable=SC2086
rsync -avz --delete ${DEPLOY_SSH:- -e ssh} web/ "$DEPLOY_HOST:$DEPLOY_PATH/"
echo "Deployed web/ to $DEPLOY_HOST:$DEPLOY_PATH"
