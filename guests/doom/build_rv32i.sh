#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
DOOMGENERIC_DIR="$REPO_ROOT/../doomgeneric/doomgeneric"
WORK="$REPO_ROOT/target/rv32i-guests/doom"
OUT="$REPO_ROOT/web/roms/doom_rv32i.elf"

mkdir -p "$WORK" "$(dirname "$OUT")"

SOURCES=(
  dummy am_map doomdef doomstat dstrings d_event d_items d_iwad
  d_loop d_main d_mode d_net f_finale f_wipe g_game hu_lib
  hu_stuff info i_cdmus i_endoom i_joystick i_scale i_sound
  i_system i_timer memio m_argv m_bbox m_cheat m_config m_controls
  m_fixed m_menu m_misc m_random p_ceilng p_doors p_enemy p_floor
  p_inter p_lights p_map p_maputl p_mobj p_plats p_pspr p_saveg
  p_setup p_sight p_spec p_switch p_telept p_tick p_user r_bsp
  r_data r_draw r_main r_plane r_segs r_sky r_things sha1
  sounds statdump st_lib st_stuff s_sound tables v_video wi_stuff
  w_checksum w_file w_main w_wad z_zone w_file_stdc i_input
  i_video doomgeneric
)

CFLAGS=(
  --target=riscv32-unknown-none-elf
  -march=rv32im
  -mabi=ilp32
  -mno-relax
  -mstrict-align
  -O2
  -ffreestanding
  -fno-builtin
  -fno-stack-protector
  -fno-jump-tables
  -ffunction-sections
  -fdata-sections
  -DCMAP256
  -DDOOMGENERIC_RESX=320
  -DDOOMGENERIC_RESY=200
  -DRV32I_EXTERNAL_IWAD
  -I"$SCRIPT_DIR/libc/include"
  -I"$DOOMGENERIC_DIR"
  -include "$SCRIPT_DIR/libc/include/pvm_hidden.h"
  -w
)

OBJS=()
compile_one() {
  local src="$1"
  local obj="$2"
  clang "${CFLAGS[@]}" -c "$src" -o "$obj"
}

export -f compile_one 2>/dev/null || true

# Compile in parallel using background jobs capped at nproc.
MAX_JOBS="$(nproc 2>/dev/null || echo 8)"
running=0
for f in "${SOURCES[@]}"; do
  src="$DOOMGENERIC_DIR/$f.c"
  obj="$WORK/$f.o"
  OBJS+=("$obj")
  clang "${CFLAGS[@]}" -c "$src" -o "$obj" &
  running=$((running + 1))
  if [ "$running" -ge "$MAX_JOBS" ]; then
    wait -n
    running=$((running - 1))
  fi
done

for pair in \
  "$SCRIPT_DIR/doomgeneric_rv32i.c:$WORK/doomgeneric_rv32i.o" \
  "$SCRIPT_DIR/libc/pvmlibc.c:$WORK/pvmlibc.o" \
  "$SCRIPT_DIR/rv32i_rt.c:$WORK/rv32i_rt.o"; do
  src="${pair%%:*}"
  obj="${pair##*:}"
  OBJS+=("$obj")
  clang "${CFLAGS[@]}" -c "$src" -o "$obj" &
  running=$((running + 1))
  if [ "$running" -ge "$MAX_JOBS" ]; then
    wait -n
    running=$((running - 1))
  fi
done
wait

ld.lld --no-relax --gc-sections -z separate-loadable-segments -z norelro \
  -T "$SCRIPT_DIR/rv32i.ld" -e _start \
  "${OBJS[@]}" -o "$OUT"

ls -lh "$OUT"
