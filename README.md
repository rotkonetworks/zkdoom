# `zkDOOM` — Real 1993 PolkaVM DOOM in Browser WASM + Ligerito PCS & HVZK + BLAKE3 WOTS+C

**Live demo:** [https://ligerito.rotko.net/zkdoom](https://ligerito.rotko.net/zkdoom)

Real 1993 id Software **DOOM Shareware v1.9** (`doom.polkavm` + `doom1.wad`) JIT-compiled from 64-bit **PolkaVM (`RV64EM`) → WebAssembly 1.0 MVP** directly inside the browser at **locked 35 FPS (~295 FPS uncapped)**, streaming **Ligerito (`v0.9.0`, BLAKE3)** polynomial commitments (including true **HVZK + explicit zero-witness simulator**) and **`272 B` BLAKE3 WOTS+C** receipts in a background Web Worker — plus a native Alley OS **PVM2 (`RV64EM`)** execution-trace prover (`pvm2-prover`).

Built as a proving ground toward a **post-quantum, hash-only zkJAM** stack.

## Architecture

### 1. Browser zkDOOM (`polkavm-wasm-jit` + `zkdoom-wasm` + Web Worker)

```
  doom.polkavm (64-bit PolkaVM v0.39, 165,507 insts, 34,796 BBs) + doom1.wad
         │
         ▼  polkavm-wasm-jit (~31 ms in-browser, zero external deps, pure WASM 1.0 MVP)
  Native WebAssembly 1.0 Module (16-BB chunks, O(1)-stack trampoline, 32 MB linear mem)
         │  • Locked 35.0 FPS authentic DOOM ticrate (~3.1 ms/tic = 327 FPS uncapped!)
         │  • Exact cumulative gas (CGAS) & 13 PolkaVM registers (r0..r12)
         │  • Bit-exact SHA-256 pixel match vs official PolkaVM interpreter
         │  • Zero tail-call opcodes -> runs on Chrome, Firefox, and iPhone/iOS Safari
         │
         ▼  Prover-as-a-Function Service<Req, RawBundle> (AbortSignal cancelable, 0 ms stutter)
  Untrusted Web Worker: DoomProver (ProofScheme trait: Fast16 | Fast20 | Hvzk20 | Hvzk24)
         │  • PROOF: 2^16 (1F)      — ~3 MB RAM, ~160 ms prove, 9 ms independent verify (iOS default)
         │  • PROOF: 2^20 (16F)     — 16 frames/proof, 164 KB (10.3 KB/f), 30 ms independent verify
         │  • PROOF: 2^20 HVZK (13F)— True HVZK (deg-<148 RS row + 8-col GF(2^128) blinding)
         │  • PROOF: 2^24 HVZK (64F)— 16.7M-elem HVZK block, 261 KB (4.1 KB/f), 65 ms independent ver
         │
         ▼  Raw serialized FinalizedLigeritoProof + 272 B BLAKE3 WOTS+C bytes -> Main Thread
  Zero-Trust Filter Stack: hudMetrics -> hashChain -> independentVerify -> workerProve
         │  • Main Thread independently verifies every proof against its own rendered DOOM frames
         │  • Live [ZK SIMULATOR]  — Real proof vs zero-witness simulate_zk() bit-balance check
         │  • Live [TAMPER TEST]   — 4x 1-bit forgery attacks (proof/pixel/claim/WOTS) rejected
         │  • [SAVE/VERIFY .PROOF] — Export & independently verify self-contained .zkproof.json files
         │  • [AUDIO: ON/OFF]      — 44.1 kHz stereo DOOM PCM via Web Audio
```

> **Honest scope & threat model:**
> - **Browser scope**: The browser demo proves Ligerito commitments (and HVZK blinding) over the 320×200 framebuffers, PolkaVM register snapshots, and gas/cgas counters (plus `272 B` WOTS+C receipts) — *not* the full ~12M-instruction CPU execution trace per rendered frame yet. Full RV64EM execution-trace proving is prototyped natively in `crates/pvm2-prover`.
> - **What ZK stops (with full VM proving)**: memory/binary hacks (god mode, noclip, speedhacks, modified WADs/physics), forged scores/replays, client-side state fabrication, and cheating in hidden-information/fog-of-war games (using HVZK).
> - **What ZK does NOT stop**: read-only / external-oracle cheats — aimbots, TAS bots, wallhacks/ESP on client-known state, or running a second local instance to feed superhuman-but-legal inputs. ZK replaces *client binary trust & server re-execution*, not server-side visibility culling or input-stream bot detection.

### 2. Native Alley PVM2 Execution Prover (`pvm2-trace` + `pvm2-prover`)

```
  guests/doom_tic.c (freestanding 16.16 fixed-point C, RV64EM)
         │  clang -march=rv64em -mabi=lp64e + ld.lld + nub_linker::link_elf
         ▼
  pvm2-trace (bit-exact cross-checked vs Alley nub_exec::interp::Interpreter::run)
         ▼
  pvm2-prover (Ligerito v0.9.0 + GF(2^128) offline memory W == R + PC-continuity sumcheck + WOTS+C)
         │  • 80x48 raycaster (68,719 PVM2 cycles, 2^21 poly): 19.3 ms min / 28.4 ms avg (35.2 FPS)
         │  • Verifier: 1.37 ms (172.1 KB proof + 272 B WOTS+C receipt)
```

## Measured Benchmarks

### Browser PolkaVM → WASM 1.0 MVP JIT (V8)

| Metric | PolkaVM Interpreter (`musttail`) | **`polkavm-wasm-jit` (WASM 1.0 MVP)** |
|---|---:|---:|
| In-browser JIT compile (`doom.polkavm`) | — | **31.8 ms** |
| DOOM Boot (`ext_initialize`) | 1,760 ms | **82.8 ms** (**21× faster**) |
| E1M1 Hangar Tick (turning + moving) | 82.8 ms/tic (`12.1 FPS`) | **3.05 ms/tic (`327.9 FPS` uncapped)** |
| Browser Gameplay Framerate | ~12 FPS | **Locked 35.0 FPS** (0 ms prove stutter) |
| Frame #1 SHA-256 vs Interpreter | `07f81865...8a20847` | **`07f81865...8a20847` (bit-exact)** |

### Native CPU Prover (`cargo run --release --bin zkdoom-bench`, AMD Ryzen 9 7945HX, zero `RUSTFLAGS`, runtime AVX-512 + VPCLMULQDQ dispatch)

| Mode | Frames / Proof | Proof Size (Per Frame) | Prove (min / avg) | Verify | Proved FPS |
|---|---:|---:|---:|---:|---:|
| **`2^16` (1 frame)** | 1 | 88.9 KB (`88.9 KB/f`) | 3.24 / 3.68 ms | 0.85 ms | **272 FPS** |
| **`2^20` (16 frames)** | 16 | 146.3 KB (`9.14 KB/f`) | 15.39 / 16.24 ms | 1.32 ms | **985 FPS** |
| **`2^20` True HVZK (13 frames)** | 13 | 146.2 KB (`11.24 KB/f`) | 43.44 / 45.53 ms | 1.21 ms | **286 FPS** |
| **`2^24` True HVZK (223 frames)** | 223 | 236.6 KB (`1.06 KB/f`) | 690.2 / 733.5 ms | 2.57 ms | **304 FPS** |
| **BLAKE3 WOTS+C (`272 B`)** | 1 receipt | 272 B | 58.4 µs (derive+sign) | 27.4 µs | — |

PolkaVM → WASM 1.0 MVP JIT compile (`doom.polkavm` 1,016 KB → 4,036 KB): **11.57 ms** native / **31.8 ms** in-browser WASM.

### Background Web Worker Prover (Single-Threaded WASM `+simd128`, 533 KB `.wasm`)

| Mode | Frames / Proof | Proof Size (Per Frame) | Prove | Verify | WOTS+C (`272 B`) |
|---|---:|---:|---:|---:|---:|
| `2^16` (Mobile / iOS default) | 1 | 88.4 KB (`88.4 KB/f`) | 155 ms | 8.0 ms | 2 ms |
| `2^20` (Desktop default) | 16 | 145.4 KB (`9.09 KB/f`) | 1.92 s (`120 ms/f`) | 22.0 ms (`1.4 ms/f`) | 5 ms |
| `2^20` True HVZK | 13 | 145.4 KB (`11.2 KB/f`) | ~2.2 s | ~22 ms | 5 ms |
| `2^24` Delayed HVZK | 64 | 237.7 KB (`3.71 KB/f`) | ~52 s (bg) | 33.0 ms (`0.5 ms/f`) | 5 ms |

## Workspace Crates

- [`crates/polkavm-wasm-jit`](crates/polkavm-wasm-jit/) — Zero-dependency pure-Rust 64-bit PolkaVM v0.39 → WebAssembly 1.0 MVP JIT/AOT compiler.
- [`crates/zkdoom-wasm`](crates/zkdoom-wasm/) — Browser WASM bundle (`533 KB` uncompressed / `~180 KB` gzipped) exporting `jit_compile_polkavm`, `BatchProver16`, `BatchProver20`, `BatchProver24Zk`, and HVZK simulator / tamper tests.
- [`crates/pvm2-trace`](crates/pvm2-trace/) — RV64EM / Alley PVM2 tracer over `nub-exec` + `nub-program` + `nub-linker`.
- [`crates/pvm2-prover`](crates/pvm2-prover/) — Native Ligerito PVM2 trace prover (`GF(2^128)` offline memory `W == R`, `m`-round PC-continuity sumcheck, post-commit bytecode audit, `272 B` WOTS+C).
- [`crates/zkdoom-cli`](crates/zkdoom-cli/) — Native CLI runner & benchmark.
- [`web/`](web/) — Brutalist 1993 MS-DOS / CRT frontend (`index.html`, `prover-worker.js`, `roms/`).

## Quick Start

Requires Rust (`wasm32-unknown-unknown` target + `wasm-bindgen-cli 0.2.129`), and sibling checkouts of `../ligerito`, `../polkavm-latest`, and `../alley` (for native PVM2 crates).

```bash
# Build 100% client-side browser WASM bundle (iOS-safe, no +tail-call required)
RUSTFLAGS="-C target-feature=+simd128" cargo build --release --target wasm32-unknown-unknown -p zkdoom-wasm
wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/zkdoom_wasm.wasm

# Serve locally
python3 -m http.server 8080 --directory web

# Test PolkaVM -> WASM 1.0 MVP JIT compiler
cargo test --release -p polkavm-wasm-jit

# Run reproducible native benchmark suite (zero RUSTFLAGS)
cargo run --release --bin zkdoom-bench

# Native Alley PVM2 trace prover CLI
cargo test --release -p pvm2-prover
cargo run --release --bin zkdoom
```

## License

Code is MIT licensed. `web/roms/doom1.wad` is id Software's Shareware DOOM v1.9 WAD distributed under [`web/roms/doom-wad-shareware-license.txt`](web/roms/doom-wad-shareware-license.txt).
