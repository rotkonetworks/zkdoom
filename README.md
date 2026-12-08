# `zkDOOM` — Post-Quantum Hash-Only zkJAM Prototype

End-to-end prototype combining **Alley OS PVM2 (`RV64EM`)**, **Ligerito PCS (`v0.9.0`, BLAKE3 default transcript)**, and **`ligerito-wots` (16-way SIMD BLAKE3 WOTS+C)** to execute, prove, sign, and verify real DOOM-style fixed-point game frames in ~1 ms.

Built as a proving ground toward a **full post-quantum, hash-only zkJAM** stack.

## Architecture

```
  guests/doom_tic.c (freestanding 16.16 fixed-point C, zero libc, zero FPU)
         │  clang --target=riscv64-unknown-none-elf -march=rv64em -mabi=lp64e
         │  + ld.lld --emit-relocs --unique + nub_linker::link_elf
         ▼
  Alley PVM2 ProgramBlob (.nubp)
         │
         ├──► pvm2-trace (Alley nub-exec semantics, bit-exact cross-checked!)
         │        • Per-step RV64EM instruction trace (pc, next_pc, op, regs, imm, mem)
         │        • 8-byte word-aligned Read-Before-Write memory event log
         │
         ▼
  pvm2-prover (Ligerito v0.9.0 + GF(2^128) offline memory check + WOTS+C)
         │  • Step-by-step PVM2 semantic check + PC continuity
         │  • GF(2^128) multiset grand-product offline memory consistency (W == R)
         │  • Ligerito PCS commitment + boundary EvalClaims (BLAKE3 Fiat-Shamir)
         │  • 272 B BLAKE3 WOTS+C checkpoint receipt (~37 µs sign / ~25 µs verify)
         ▼
  Verifier: ~1.08 ms (145.3 KB proof + 272 B WOTS+C receipt)
```

## Measured Performance (AMD Ryzen 9 7945HX, plain `cargo run --release`, zero `RUSTFLAGS`)

| Workload | PVM2 Cycles | Mem Ops | Trace Poly | Prove Time | Verify Time | Proof Size |
|---|---:|---:|---:|---:|---:|---:|
| **Pure `G_Ticker` (10 tics)** (`endpoint 0`) | 4,672 | 1,443 | `2²⁰` (`BinaryElem32`) | **83.7 ms** (pack `0.14 ms`, `GF(2¹²⁸)` mem `0.10 ms`) | **1.16 ms** | 145.2 KB + 272 B |
| **Full `G_Ticker` + 64×24 Raycaster** (`endpoint 1`) | 62,666 | 7,459 | `2²⁰` (`BinaryElem32`) | **77.0 ms min** (pack `0.53 ms`, `GF(2¹²⁸)` mem `0.47 ms`) | **1.08 ms** | 145.3 KB + 272 B |

*(Note: `prove_with_evaluations` currently runs a single-threaded `eval_sumcheck` over the lifted `2²⁰` `BinaryElem128` polynomial, accounting for ~65 ms of the ~78 ms; parallelizing `eval_sumcheck` in `ligerito` will bring steady-state frame proving down to ~15–20 ms / **50+ FPS**.)*

## Workspace Crates

- [`crates/pvm2-trace`](crates/pvm2-trace/) — RV64EM / PVM2 tracer over Alley OS `nub-exec` + `nub-program` + `nub-linker`, cross-checked bit-for-bit against `nub_exec::interp::Interpreter::run`.
- [`crates/pvm2-prover`](crates/pvm2-prover/) — Ligerito-backed PVM2 prover/verifier with `GF(2^128)` offline memory checking, boundary `EvalClaim`s, cached `Pvm2Prover`, and `ligerito-wots` `FrameReceipt`.
- [`crates/zkdoom-cli`](crates/zkdoom-cli/) — Compiles `guests/doom_tic.c` → PVM2, cross-checks against `nub-exec`, proves a 10-frame stream, verifies every proof + WOTS+C receipt, and renders the proved 64×24 DOOM viewport straight from verified PVM2 RAM.
- [`guests/doom_tic.c`](guests/doom_tic.c) — Freestanding C 16.16 fixed-point DOOM engine (`G_Ticker` physics/AI/hitscan + 64×24 fixed-point DDA raycaster) compiled to Alley PVM2.

## Quick Start

Requires `clang`, `ld.lld`, and local sibling checkouts of `../ligerito` and `../alley`.

```bash
cargo test --release
cargo run --release --bin zkdoom
```

## Roadmap to Full zkDOOM & zkJAM

1. **Parallelize `eval_sumcheck` in `ligerito`** → drop `2²⁰` proving with evaluation claims from `~78 ms` to `~15 ms` (**50+ FPS**).
2. **Full algebraic AIR / lookup-ALU sumcheck in `pvm2-prover`** — replace prover-side semantic audit with succinct polynomial/lookup verification of every RV64EM opcode & register/RAM grand product inside Ligerito.
3. **Compile full `doomgeneric` + Shareware `doom1.wad`** to PVM2 via `clang -march=rv64em` + `nub_linker`.
4. **Live browser zkDOOM** — stream inputs to prover, render frames, and verify `~145 KB` Ligerito proofs + `272 B` WOTS+C receipts in **~1 ms WASM**.
5. **Formal soundness in Lean 4** — prove PVM2 arithmetization equivalence directly against `alley/spec/Jar/PVM2`.
