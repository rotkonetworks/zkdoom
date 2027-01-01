# `zkDOOM` — Real 1993 DOOM on BitZ-native `ligerito-vm`

**Live demo:** [https://ligerito.rotko.net/zkdoom](https://ligerito.rotko.net/zkdoom)

Real 1993 id Software **DOOM Shareware v1.9** (`doom_rv32i.elf` + `doom1.wad`) and a
freestanding E1M1 game-logic guest (`doom_logic_rv32i.elf`) executing and proving
**pure RV32IM** on `ligerito-vm` in the browser — no WASM is ever proved, only the
RV32IM ELFs are. Public validity only (no HVZK blinding).

## Architecture

```
  doom_rv32i.elf (pure RV32IM, doomgeneric) + doom1.wad
         │
         ▼  LigeritoVmDoom (ligerito_vm::FastMachine, weighted gas)
  Main thread: 320×200 renderer, RV32IM gas accounting (ALU 1, branch 2, RAM 3, M 3)

  doom_logic_rv32i.elf (freestanding E1M1 physics/AI/combat)
         │
         ▼  LigeritoVmLogicProver (dedicated Web Worker, wasm-bindgen-rayon, multithreaded)
  prove_vm_bitz_with_rate + verify_vm_bitz (BitZ-native, `cm_1` + `cm_2` memory checking)
```

Proof system: `Pack32(bits)` BitZ commitment (`cm_1`, free 32-bit range checks),
dual-prime integer R1CS zerocheck, `GF(2)` bitwise zerocheck directly on `cm_1`,
and `GF(2^128)` offline State/Reg/RAM/ROM memory checking (`cm_2`).

## Layout

- `crates/zkdoom-rv32i-wasm/` — only crate: `LigeritoVmDoom` + `LigeritoVmLogicProver` wasm-bindgen bindings.
- `web/index.html` — single frontend (formerly `rv32i.html`); `web/rv32i-prover-worker.js` — proving worker.
- `web/pkg-rv32i/` — `wasm-bindgen` output of `crates/zkdoom-rv32i-wasm` (gitignored).
- `web/roms/` — `doom_rv32i.elf`, `doom_logic_rv32i.elf`, `doom1.wad`.
- `guests/doom/` — RV32IM doomgeneric build (`build_rv32i.sh`); `guests/doom_logic_rv32i.c` — logic guest.
- `web/serve.py` — COOP/COEP static server for SharedArrayBuffer + rayon thread pool.

## Build

Requires sibling `../ligerito` checkout plus Rust (`wasm32-unknown-unknown` target,
`wasm-bindgen-cli 0.2.129`, nightly for `+nightly -Z build-std`).

```sh
guests/doom/build_rv32i.sh                       # rebuild doom_rv32i.elf
crates/zkdoom-rv32i-wasm/build_wasm_parallel.sh  # wasm-bindgen -> web/pkg-rv32i
cargo check -p zkdoom-rv32i-wasm                 # native check
cargo check -p zkdoom-rv32i-wasm --target wasm32-unknown-unknown   # wasm check
RUSTFLAGS='-C target-feature=+atomics,+bulk-memory,+mutable-globals,+simd128 -C link-arg=--shared-memory -C link-arg=--import-memory -C link-arg=--max-memory=4294967296 -C link-arg=--export=__wasm_init_tls -C link-arg=--export=__tls_size -C link-arg=--export=__tls_align -C link-arg=--export=__tls_base' \
  cargo check -p zkdoom-rv32i-wasm --target wasm32-unknown-unknown --features wasm-parallel
```

Serve with COOP/COEP (required for `SharedArrayBuffer`/rayon):

```sh
python3 web/serve.py 8080   # open http://127.0.0.1:8080/
```
