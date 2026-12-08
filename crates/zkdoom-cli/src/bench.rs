//! Reproducible native benchmark suite for zkDOOM:
//! - PolkaVM v0.39 -> WebAssembly 1.0 MVP JIT compiler (`doom.polkavm`)
//! - Ligerito v0.9.0 (`2^16`, `2^20`, `2^20 HVZK`, `2^24 HVZK`) frame-batch proving,
//!   verification, explicit zero-witness HVZK simulator, and `272 B` BLAKE3 WOTS+C receipts.
//!
//! Run with: `cargo run --release --bin zkdoom-bench` (zero RUSTFLAGS required; runtime SIMD dispatch).

use std::marker::PhantomData;
use std::time::Instant;

use ligerito::eval_proof::EvalClaim;
use ligerito::{
    FiatShamir, Transcript, ZkLayout, hardcoded_config_16, hardcoded_config_16_verifier,
    hardcoded_config_20, hardcoded_config_20_verifier, hardcoded_config_24,
    hardcoded_config_24_verifier, prove_with_post_commit_claims, prove_zk_with_evaluations,
    simulate_zk_with_evaluations, verify_with_post_commit_claims, verify_zk_with_evaluations,
};
use ligerito_binary_fields::{BinaryElem32, BinaryElem128};
use ligerito_wots::{Domain, SIGNATURE_BYTES, WotsKeyPair, verify_one};
use rand::SeedableRng;
use rand::rngs::StdRng;

const SLOT_ELEMS: usize = 1 << 16; // 64,000 320x200 pixels + metadata/registers = 65,536 u32s
const HEADER_OFFSET: usize = 64_000;

fn make_synthetic_frame_poly(len: usize) -> Vec<BinaryElem32> {
    (0..len)
        .map(|i| BinaryElem32::from(((i as u32).wrapping_mul(2654435761)) ^ 0xFF20_1993))
        .collect()
}

fn bench_wots() {
    let seed = [0x42u8; 32];
    let msg = [0xA5u8; 64];
    let iters = 200u64;
    let t0 = Instant::now();
    let mut last_kp = None;
    let mut last_sig = None;
    for slot in 0..iters {
        let kp = WotsKeyPair::derive(&seed, Domain::new([0xD0u8; 16], slot));
        let sig = kp.sign(&msg);
        last_kp = Some(kp);
        last_sig = Some(sig);
    }
    let sign_us = t0.elapsed().as_secs_f64() * 1e6 / iters as f64;

    let kp = last_kp.unwrap();
    let sig = last_sig.unwrap();
    let t1 = Instant::now();
    for _ in 0..iters {
        assert!(verify_one(&kp.pk, &kp.domain, &msg, &sig));
    }
    let ver_us = t1.elapsed().as_secs_f64() * 1e6 / iters as f64;
    println!(
        "| **BLAKE3 WOTS+C (`272 B`)** | 1 receipt | {SIGNATURE_BYTES} B | {sign_us:.1} µs (derive+sign) | {ver_us:.1} µs | — |"
    );
}

fn bench_jit() {
    let path = "web/roms/doom.polkavm";
    let Ok(prog) = std::fs::read(path) else {
        eprintln!("(skipping JIT bench: {path} not found from current dir)");
        return;
    };
    // Warmup + 5 runs
    let _ = polkavm_wasm_jit::compile_polkavm_to_wasm(&prog).unwrap();
    let mut best_ms = f64::MAX;
    let mut out_len = 0usize;
    for _ in 0..5 {
        let t0 = Instant::now();
        let wasm = polkavm_wasm_jit::compile_polkavm_to_wasm(&prog).unwrap();
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        if ms < best_ms {
            best_ms = ms;
        }
        out_len = wasm.len();
    }
    println!(
        "\nPolkaVM -> WASM 1.0 MVP JIT (`doom.polkavm` {} KB -> {} KB): **{best_ms:.2} ms** (native)",
        prog.len() / 1024,
        out_len / 1024
    );
}

fn main() {
    println!("# zkDOOM Native Benchmarks (plain `cargo run --release`, runtime SIMD dispatch)\n");
    println!("| Mode | Frames / Proof | Proof Size (Per Frame) | Prove (min / avg) | Verify | Proved FPS |");
    println!("|---|---:|---:|---:|---:|---:|");

    // 1. 2^16 (1 frame, 24 post-commit claims)
    {
        let pcfg = hardcoded_config_16(PhantomData::<BinaryElem32>, PhantomData::<BinaryElem128>);
        let vcfg = hardcoded_config_16_verifier();
        let poly = make_synthetic_frame_poly(1 << 16);
        let select = |fs: &mut FiatShamir| {
            let mut idx = Vec::with_capacity(24);
            for h in 0..8 {
                idx.push(HEADER_OFFSET + h);
            }
            idx.extend(fs.get_distinct_queries(HEADER_OFFSET, 16));
            idx
        };
        // Warmup
        let _ = prove_with_post_commit_claims(&pcfg, &poly, FiatShamir::new_blake3(), select).unwrap();

        let runs = 10;
        let mut p_min = f64::MAX;
        let mut p_sum = 0.0;
        let mut v_sum = 0.0;
        let mut bytes = 0usize;
        for _ in 0..runs {
            let t0 = Instant::now();
            let (proof, claims) =
                prove_with_post_commit_claims(&pcfg, &poly, FiatShamir::new_blake3(), select)
                    .unwrap();
            let pm = t0.elapsed().as_secs_f64() * 1e3;
            p_min = p_min.min(pm);
            p_sum += pm;
            let vals: Vec<BinaryElem32> = claims.iter().map(|c| c.value).collect();
            bytes = proof.size_of() + vals.len() * 4 + SIGNATURE_BYTES;

            let t1 = Instant::now();
            let ok = verify_with_post_commit_claims::<BinaryElem32, BinaryElem128, _, _>(
                &vcfg,
                &proof,
                &vals,
                FiatShamir::new_blake3(),
                select,
            )
            .unwrap()
            .is_some();
            assert!(ok);
            v_sum += t1.elapsed().as_secs_f64() * 1e3;
        }
        let p_avg = p_sum / runs as f64;
        let v_avg = v_sum / runs as f64;
        let kb = bytes as f64 / 1024.0;
        println!(
            "| **`2^16` (1 frame)** | 1 | {kb:.1} KB ({kb:.1} KB/f) | {p_min:.2} / {p_avg:.2} ms | {v_avg:.2} ms | **{:.0} FPS** |",
            1000.0 / p_avg
        );
    }

    // 2. 2^20 (16 frames, 64 post-commit claims)
    {
        let pcfg = hardcoded_config_20(PhantomData::<BinaryElem32>, PhantomData::<BinaryElem128>);
        let vcfg = hardcoded_config_20_verifier();
        let poly = make_synthetic_frame_poly(1 << 20);
        let select = |fs: &mut FiatShamir| {
            let mut idx = Vec::with_capacity(64);
            for s in 0..16 {
                let base = s * SLOT_ELEMS;
                idx.push(base + HEADER_OFFSET);
                idx.push(base + HEADER_OFFSET + 4);
                for q in fs.get_distinct_queries(HEADER_OFFSET, 2) {
                    idx.push(base + q);
                }
            }
            idx
        };
        let _ = prove_with_post_commit_claims(&pcfg, &poly, FiatShamir::new_blake3(), select).unwrap();

        let runs = 8;
        let mut p_min = f64::MAX;
        let mut p_sum = 0.0;
        let mut v_sum = 0.0;
        let mut bytes = 0usize;
        for _ in 0..runs {
            let t0 = Instant::now();
            let (proof, claims) =
                prove_with_post_commit_claims(&pcfg, &poly, FiatShamir::new_blake3(), select)
                    .unwrap();
            let pm = t0.elapsed().as_secs_f64() * 1e3;
            p_min = p_min.min(pm);
            p_sum += pm;
            let vals: Vec<BinaryElem32> = claims.iter().map(|c| c.value).collect();
            bytes = proof.size_of() + vals.len() * 4 + SIGNATURE_BYTES;

            let t1 = Instant::now();
            let ok = verify_with_post_commit_claims::<BinaryElem32, BinaryElem128, _, _>(
                &vcfg,
                &proof,
                &vals,
                FiatShamir::new_blake3(),
                select,
            )
            .unwrap()
            .is_some();
            assert!(ok);
            v_sum += t1.elapsed().as_secs_f64() * 1e3;
        }
        let p_avg = p_sum / runs as f64;
        let v_avg = v_sum / runs as f64;
        let kb = bytes as f64 / 1024.0;
        println!(
            "| **`2^20` (16 frames)** | 16 | {kb:.1} KB ({:.2} KB/f) | {p_min:.2} / {p_avg:.2} ms | {v_avg:.2} ms | **{:.0} FPS** |",
            kb / 16.0,
            16_000.0 / p_avg
        );
    }

    // 3. 2^20 True HVZK (13 frames + explicit simulator verification)
    {
        let pcfg = hardcoded_config_20(PhantomData::<BinaryElem32>, PhantomData::<BinaryElem128>);
        let vcfg = hardcoded_config_20_verifier();
        let layout = ZkLayout::for_config(&vcfg, 1).unwrap();
        let pub_words: Vec<BinaryElem32> = (0..20).map(|i| BinaryElem32::from(0x1993_0000 + i)).collect();
        let claims: Vec<EvalClaim<BinaryElem32>> = pub_words
            .iter()
            .enumerate()
            .map(|(s, &v)| EvalClaim {
                index: layout.public_index(s),
                value: v,
            })
            .collect();
        let secret = make_synthetic_frame_poly(13 * SLOT_ELEMS);
        let mut rng = StdRng::seed_from_u64(0xD00D);

        // Warmup + verify explicit zero-witness simulator
        let sim = simulate_zk_with_evaluations(&pcfg, &layout, &pub_words, &claims, FiatShamir::new_blake3(), &mut rng).unwrap();
        assert!(verify_zk_with_evaluations(&vcfg, &layout, &sim, &claims, FiatShamir::new_blake3()).unwrap());

        let runs = 8;
        let mut p_min = f64::MAX;
        let mut p_sum = 0.0;
        let mut v_sum = 0.0;
        let mut bytes = 0usize;
        for _ in 0..runs {
            let t0 = Instant::now();
            let proof = prove_zk_with_evaluations(
                &pcfg,
                &layout,
                &pub_words,
                &secret,
                &claims,
                FiatShamir::new_blake3(),
                &mut rng,
            )
            .unwrap();
            let pm = t0.elapsed().as_secs_f64() * 1e3;
            p_min = p_min.min(pm);
            p_sum += pm;
            bytes = proof.size_of() + claims.len() * 4 + SIGNATURE_BYTES;

            let t1 = Instant::now();
            assert!(verify_zk_with_evaluations(&vcfg, &layout, &proof, &claims, FiatShamir::new_blake3()).unwrap());
            v_sum += t1.elapsed().as_secs_f64() * 1e3;
        }
        let p_avg = p_sum / runs as f64;
        let v_avg = v_sum / runs as f64;
        let kb = bytes as f64 / 1024.0;
        println!(
            "| **`2^20` True HVZK (13 frames)** | 13 | {kb:.1} KB ({:.2} KB/f) | {p_min:.2} / {p_avg:.2} ms | {v_avg:.2} ms | **{:.0} FPS** |",
            kb / 13.0,
            13_000.0 / p_avg
        );
    }

    // 4. 2^24 True HVZK Delayed Anti-Cheat Block (220 full frames = 6.3s of 35 FPS DOOM!)
    {
        let pcfg = hardcoded_config_24(PhantomData::<BinaryElem32>, PhantomData::<BinaryElem128>);
        let vcfg = hardcoded_config_24_verifier();
        let layout = ZkLayout::for_config(&vcfg, 1).unwrap();
        let frames = layout.private_capacity() / SLOT_ELEMS; // 223 frames!
        let pub_words: Vec<BinaryElem32> = (0..20).map(|i| BinaryElem32::from(0x2026_0000 + i)).collect();
        let claims: Vec<EvalClaim<BinaryElem32>> = pub_words
            .iter()
            .enumerate()
            .map(|(s, &v)| EvalClaim {
                index: layout.public_index(s),
                value: v,
            })
            .collect();
        let secret = make_synthetic_frame_poly(frames * SLOT_ELEMS);
        let mut rng = StdRng::seed_from_u64(0x2424);

        // Warmup
        let _ = prove_zk_with_evaluations(&pcfg, &layout, &pub_words, &secret, &claims, FiatShamir::new_blake3(), &mut rng).unwrap();

        let runs = 3;
        let mut p_min = f64::MAX;
        let mut p_sum = 0.0;
        let mut v_sum = 0.0;
        let mut bytes = 0usize;
        for _ in 0..runs {
            let t0 = Instant::now();
            let proof = prove_zk_with_evaluations(
                &pcfg,
                &layout,
                &pub_words,
                &secret,
                &claims,
                FiatShamir::new_blake3(),
                &mut rng,
            )
            .unwrap();
            let pm = t0.elapsed().as_secs_f64() * 1e3;
            p_min = p_min.min(pm);
            p_sum += pm;
            bytes = proof.size_of() + claims.len() * 4 + SIGNATURE_BYTES;

            let t1 = Instant::now();
            assert!(verify_zk_with_evaluations(&vcfg, &layout, &proof, &claims, FiatShamir::new_blake3()).unwrap());
            v_sum += t1.elapsed().as_secs_f64() * 1e3;
        }
        let p_avg = p_sum / runs as f64;
        let v_avg = v_sum / runs as f64;
        let kb = bytes as f64 / 1024.0;
        println!(
            "| **`2^24` True HVZK ({frames} frames)** | {frames} | {kb:.1} KB ({:.2} KB/f) | {p_min:.1} / {p_avg:.1} ms | {v_avg:.2} ms | **{:.0} FPS** |",
            kb / frames as f64,
            (frames as f64 * 1000.0) / p_avg
        );
    }

    bench_wots();
    bench_jit();
}
