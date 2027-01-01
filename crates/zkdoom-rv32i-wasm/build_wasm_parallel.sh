#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
OUT_DIR="$REPO_ROOT/web/pkg-rv32i"
WASM_FILE="$REPO_ROOT/target/wasm32-unknown-unknown/release/zkdoom_rv32i_wasm.wasm"

mkdir -p "$OUT_DIR"

# Shared, imported linear memory + atomics + SIMD128 + TLS exports required by
# wasm-bindgen-rayon threads transform (matching ligerito/scripts/build-wasm-parallel.sh).
RUSTFLAGS='-C target-feature=+atomics,+bulk-memory,+mutable-globals,+simd128 -C link-arg=--shared-memory -C link-arg=--import-memory -C link-arg=--max-memory=4294967296 -C link-arg=--export=__wasm_init_tls -C link-arg=--export=__tls_size -C link-arg=--export=__tls_align -C link-arg=--export=__tls_base' \
cargo +nightly build \
  --manifest-path "$REPO_ROOT/Cargo.toml" \
  --release \
  --target wasm32-unknown-unknown \
  -p zkdoom-rv32i-wasm \
  --features wasm-parallel,webgpu \
  -Z build-std=panic_abort,std

wasm-bindgen \
  "$WASM_FILE" \
  --out-dir "$OUT_DIR" \
  --target web

ls -lh "$OUT_DIR"
