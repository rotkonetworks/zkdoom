#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
SRC="$SCRIPT_DIR/doom_logic_fast_rv32i.c"
LD="$SCRIPT_DIR/doom_logic_rv32i.ld"
OBJ="${TMPDIR:-/tmp}/doom_logic_fast_rv32i.o"
OUT="$REPO_ROOT/web/roms/doom_logic_fast_rv32i.elf"

mkdir -p "$(dirname "$OUT")"

clang \
  --target=riscv32-unknown-none-elf \
  -march=rv32im \
  -mabi=ilp32 \
  -mno-relax \
  -Os \
  -ffreestanding \
  -fno-builtin \
  -fno-stack-protector \
  -fno-jump-tables \
  -ffunction-sections \
  -fdata-sections \
  -c "$SRC" \
  -o "$OBJ"

ld.lld \
  --no-relax \
  --gc-sections \
  -z separate-loadable-segments \
  -z norelro \
  -T "$LD" \
  -e _start \
  "$OBJ" \
  -o "$OUT"

rm -f "$OBJ"
llvm-objdump -h -t "$OUT"
ls -lh "$OUT"
