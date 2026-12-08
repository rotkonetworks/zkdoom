//! Browser WebAssembly module for zkDOOM:
//! - Pure-Rust PolkaVM v0.39 -> WebAssembly 1.0 MVP JIT (`jit_compile_polkavm`, zero tail calls, iOS-safe)
//! - `BatchProver16`: ultra-low-RAM `2^16` (1 frame, ~3 MB RAM, mobile/iOS-friendly) + HVZK simulator
//! - `BatchProver20`: `2^20` (16 frames fast / 13 frames True HVZK) + live HVZK Simulator + Tamper Test
//! - `BatchProver24Zk`: `2^24` Delayed Anti-Cheat True HVZK (64 frames, 16.7M elements)
//! - `ligerito-wots`: `272 B` post-quantum BLAKE3 WOTS+C receipts.

use std::marker::PhantomData;

use ligerito::eval_proof::EvalClaim;
use ligerito::{
    FiatShamir, ProverConfig, Transcript, VerifierConfig, ZkLayout, hardcoded_config_16,
    hardcoded_config_16_verifier, hardcoded_config_20, hardcoded_config_20_verifier,
    hardcoded_config_24, hardcoded_config_24_verifier, prove_with_post_commit_claims,
    prove_zk_with_evaluations, simulate_zk_with_evaluations, verify_with_post_commit_claims,
    verify_zk_with_evaluations,
};
use ligerito_binary_fields::{BinaryElem32, BinaryElem128, BinaryFieldElement};
use ligerito_wots::{Domain, SIGNATURE_BYTES, WotsKeyPair, verify_one};
use wasm_bindgen::prelude::*;

const HEADER_OFFSET: usize = 64_000;
const SLOT_ELEMS: usize = 1 << 16; // 65,536 elements per frame
const BATCH20_SLOTS: usize = 16;
const BATCH20_ELEMS: usize = 1 << 20;

#[inline]
fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0.0
    }
}

fn blake3_hash(label: &[u8], data: &[u8]) -> [u8; 32] {
    let mut fs = FiatShamir::new_blake3();
    fs.absorb_bytes(label, data);
    let c0 = fs.get_challenge::<BinaryElem128>().poly().value();
    let c1 = fs.get_challenge::<BinaryElem128>().poly().value();
    let mut out = [0u8; 32];
    out[..16].copy_from_slice(&c0.to_le_bytes());
    out[16..].copy_from_slice(&c1.to_le_bytes());
    out
}

fn hex_bytes(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn parse_hex_32(hex_str: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    let bytes = hex_str.as_bytes();
    for i in 0..32 {
        if i * 2 + 1 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&hex_str[i * 2..i * 2 + 2], 16) {
                out[i] = v;
            }
        }
    }
    out
}

/// Compile a 64-bit PolkaVM v0.39 program blob (`doom.polkavm`) into a 100% WebAssembly 1.0 MVP
/// binary (no tail-call proposal required — works on all iPhones, Safari, Firefox, and Chrome).
#[wasm_bindgen]
pub fn jit_compile_polkavm(program_bytes: &[u8]) -> Result<Vec<u8>, JsValue> {
    polkavm_wasm_jit::compile_polkavm_to_wasm(program_bytes)
        .map_err(|e| JsValue::from_str(&format!("polkavm-wasm-jit: {e}")))
}

/// Compute a domain-separated 32-byte BLAKE3 hex digest (matching Ligerito transcript hashing).
#[wasm_bindgen]
pub fn blake3_hex(label: &str, data: &[u8]) -> String {
    hex_bytes(&blake3_hash(label.as_bytes(), data))
}

/// Proof & verification report returned by `BatchProver16`, `BatchProver20`, and `BatchProver24Zk`.
#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct BatchProofReport {
    pub batch_num: u32,
    pub start_frame: u32,
    pub end_frame: u32,
    pub frame_count: u32,
    pub verified: bool,
    pub wots_verified: bool,
    pub batch_gas: f64,
    pub total_gas: f64,
    pub audited_claims: u32,
    pub log_size: u32,
    pub proof_bytes: u32,
    pub prove_ms: f64,
    pub verify_ms: f64,
    pub wots_ms: f64,
    batch_hash_hex: String,
    prev_hash_hex: String,
    ligerito_root_hex: String,
    wots_sig_hex: String,
}

#[wasm_bindgen]
impl BatchProofReport {
    #[wasm_bindgen(getter)]
    pub fn batch_hash_hex(&self) -> String { self.batch_hash_hex.clone() }
    #[wasm_bindgen(getter)]
    pub fn prev_hash_hex(&self) -> String { self.prev_hash_hex.clone() }
    #[wasm_bindgen(getter)]
    pub fn ligerito_root_hex(&self) -> String { self.ligerito_root_hex.clone() }
    #[wasm_bindgen(getter)]
    pub fn wots_sig_hex(&self) -> String { self.wots_sig_hex.clone() }
}

/// Adversarial tamper test report (3 live 1-bit forgery attacks in WASM).
#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct DoomTamperReport {
    pub honest_ok: bool,
    pub pixel_flip_rejected: bool,
    pub statement_flip_rejected: bool,
    pub wots_flip_rejected: bool,
    pub elapsed_ms: f64,
}

/// Live HVZK Simulator check report comparing a REAL proof (with private DOOM witness) against
/// an explicit `simulate_zk_with_evaluations` proof generated with ZERO private witness.
#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct ZkSimReport {
    pub log_size: u32,
    pub real_verified: bool,
    pub sim_verified: bool,
    pub roots_distinct: bool,
    pub real_row_ones_ratio: f64,
    pub sim_row_ones_ratio: f64,
    pub real_yr_ones_ratio: f64,
    pub sim_yr_ones_ratio: f64,
    pub blinding_overhead_pct: f64,
    pub elapsed_ms: f64,
}

fn build_batch_statement(
    prog_hash: &[u8; 32],
    wad_hash: &[u8; 32],
    batch_num: u32,
    start_frame: u32,
    end_frame: u32,
    frame_count: u32,
    batch_gas: u64,
    total_gas: u64,
    prev_batch_hash: &[u8; 32],
    batch_hash: &[u8; 32],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(160);
    out.extend_from_slice(prog_hash);
    out.extend_from_slice(wad_hash);
    out.extend_from_slice(&batch_num.to_le_bytes());
    out.extend_from_slice(&start_frame.to_le_bytes());
    out.extend_from_slice(&end_frame.to_le_bytes());
    out.extend_from_slice(&frame_count.to_le_bytes());
    out.extend_from_slice(&batch_gas.to_le_bytes());
    out.extend_from_slice(&total_gas.to_le_bytes());
    out.extend_from_slice(prev_batch_hash);
    out.extend_from_slice(batch_hash);
    out
}

fn build_zk_public_words(
    prog_hash: &[u8; 32],
    wad_hash: &[u8; 32],
    batch_num: u32,
    start_frame: u32,
    end_frame: u32,
    frame_count: u32,
    batch_gas: u64,
    total_gas: u64,
    witness_hash: &[u8; 32],
) -> Vec<BinaryElem32> {
    let mut words = Vec::with_capacity(24);
    words.push(BinaryElem32::from(batch_num));
    words.push(BinaryElem32::from(start_frame));
    words.push(BinaryElem32::from(end_frame));
    words.push(BinaryElem32::from(frame_count));
    words.push(BinaryElem32::from(batch_gas as u32));
    words.push(BinaryElem32::from((batch_gas >> 32) as u32));
    words.push(BinaryElem32::from(total_gas as u32));
    words.push(BinaryElem32::from((total_gas >> 32) as u32));
    for chunk in prog_hash.chunks_exact(4).take(4) {
        words.push(BinaryElem32::from(u32::from_le_bytes(chunk.try_into().unwrap())));
    }
    for chunk in wad_hash.chunks_exact(4).take(4) {
        words.push(BinaryElem32::from(u32::from_le_bytes(chunk.try_into().unwrap())));
    }
    for chunk in witness_hash.chunks_exact(4).take(4) {
        words.push(BinaryElem32::from(u32::from_le_bytes(chunk.try_into().unwrap())));
    }
    words
}

fn unpack_poly(packed_bytes: &[u8], target_len: usize) -> Vec<BinaryElem32> {
    let mut poly = vec![BinaryElem32::zero(); target_len];
    let n = (packed_bytes.len() / 4).min(target_len);
    for i in 0..n {
        let b = &packed_bytes[i * 4..i * 4 + 4];
        poly[i] = BinaryElem32::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    }
    poly
}

fn select_post_commit_16(fs: &mut FiatShamir) -> Vec<usize> {
    let mut indices = Vec::with_capacity(24);
    for h in 0..8 {
        indices.push(HEADER_OFFSET + h);
    }
    for q in fs.get_distinct_queries(HEADER_OFFSET, 16) {
        indices.push(q);
    }
    indices
}

fn select_post_commit_20(frame_count: usize, fs: &mut FiatShamir) -> Vec<usize> {
    let slots = frame_count.clamp(1, BATCH20_SLOTS);
    let mut indices = Vec::with_capacity(slots * 4);
    for s in 0..slots {
        let base = s * SLOT_ELEMS;
        indices.push(base + HEADER_OFFSET);
        indices.push(base + HEADER_OFFSET + 4);
        for q in fs.get_distinct_queries(HEADER_OFFSET, 2) {
            indices.push(base + q);
        }
    }
    indices
}

fn proof_bit_balance(
    p: &ligerito::FinalizedLigeritoProof<BinaryElem32, BinaryElem128>,
) -> (f64, f64) {
    let row_ones: u64 = p
        .initial_ligero_proof
        .opened_rows
        .iter()
        .flat_map(|r| r.iter())
        .map(|e| e.poly().value().count_ones() as u64)
        .sum();
    let row_bits = (p.initial_ligero_proof.opened_rows.len()
        * p.initial_ligero_proof.opened_rows[0].len()
        * 32) as f64;
    let yr_ones: u64 = p
        .final_ligero_proof
        .yr
        .iter()
        .map(|e| e.poly().value().count_ones() as u64)
        .sum();
    let yr_bits = (p.final_ligero_proof.yr.len() * 128) as f64;
    (row_ones as f64 / row_bits, yr_ones as f64 / yr_bits)
}

fn run_hvzk_sim_check_impl(
    pcfg: &ProverConfig<BinaryElem32, BinaryElem128>,
    vcfg: &VerifierConfig,
    public_rows: usize,
    prog_hash: &[u8; 32],
    wad_hash: &[u8; 32],
    packed_bytes: &[u8],
    frame_count: u32,
    start_frame: u32,
    end_frame: u32,
    batch_gas: f64,
    total_gas: f64,
    log_size: u32,
) -> Result<ZkSimReport, JsValue> {
    let t0 = now_ms();
    let layout = ZkLayout::for_config(vcfg, public_rows)
        .map_err(|e| JsValue::from_str(&format!("zk layout: {e:?}")))?;
    let active_words = (packed_bytes.len() / 4).min(layout.private_capacity());
    let mut secret_witness = Vec::with_capacity(active_words);
    for i in 0..active_words {
        let b = &packed_bytes[i * 4..i * 4 + 4];
        secret_witness.push(BinaryElem32::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]])));
    }
    let witness_hash = blake3_hash(b"zkdoom-hvzk-witness", &packed_bytes[..active_words * 4]);
    let pub_words = build_zk_public_words(
        prog_hash,
        wad_hash,
        0,
        start_frame,
        end_frame,
        frame_count,
        batch_gas.max(0.0) as u64,
        total_gas.max(0.0) as u64,
        &witness_hash,
    );
    let claims: Vec<EvalClaim<BinaryElem32>> = pub_words
        .iter()
        .enumerate()
        .map(|(slot, &val)| EvalClaim {
            index: layout.public_index(slot),
            value: val,
        })
        .collect();

    let mut rng = rand::thread_rng();
    let mut fs_real = FiatShamir::new_blake3();
    fs_real.absorb_bytes(b"zkdoom-hvzk-sim-v1", &witness_hash);
    let real_proof = prove_zk_with_evaluations(
        pcfg,
        &layout,
        &pub_words,
        &secret_witness,
        &claims,
        fs_real,
        &mut rng,
    )
    .map_err(|e| JsValue::from_str(&format!("hvzk real prove: {e:?}")))?;

    let mut fs_sim = FiatShamir::new_blake3();
    fs_sim.absorb_bytes(b"zkdoom-hvzk-sim-v1", &witness_hash);
    let sim_proof = simulate_zk_with_evaluations(
        pcfg,
        &layout,
        &pub_words,
        &claims,
        fs_sim,
        &mut rng,
    )
    .map_err(|e| JsValue::from_str(&format!("hvzk sim prove: {e:?}")))?;

    let mut vfs_real = FiatShamir::new_blake3();
    vfs_real.absorb_bytes(b"zkdoom-hvzk-sim-v1", &witness_hash);
    let real_verified = verify_zk_with_evaluations(vcfg, &layout, &real_proof, &claims, vfs_real)
        .unwrap_or(false);

    let mut vfs_sim = FiatShamir::new_blake3();
    vfs_sim.absorb_bytes(b"zkdoom-hvzk-sim-v1", &witness_hash);
    let sim_verified = verify_zk_with_evaluations(vcfg, &layout, &sim_proof, &claims, vfs_sim)
        .unwrap_or(false);

    let roots_distinct =
        real_proof.initial_ligero_cm.root.root != sim_proof.initial_ligero_cm.root.root;
    let (real_row_ones_ratio, real_yr_ones_ratio) = proof_bit_balance(&real_proof);
    let (sim_row_ones_ratio, sim_yr_ones_ratio) = proof_bit_balance(&sim_proof);

    Ok(ZkSimReport {
        log_size,
        real_verified,
        sim_verified,
        roots_distinct,
        real_row_ones_ratio,
        sim_row_ones_ratio,
        real_yr_ones_ratio,
        sim_yr_ones_ratio,
        blinding_overhead_pct: layout.blinding_overhead_pct(),
        elapsed_ms: now_ms() - t0,
    })
}

/// Ultra-low-RAM `2^16` (1 frame) Prover + HVZK Simulator + Tamper Test — designed for
/// iPhones / mobile browsers (~3 MB RAM, ~140 ms prove, ~7 ms verify, zero iOS Jetsam OOM).
#[wasm_bindgen]
pub struct BatchProver16 {
    prover_cfg_16: ProverConfig<BinaryElem32, BinaryElem128>,
    program_hash: [u8; 32],
    wad_hash: [u8; 32],
    prev_batch_hash: [u8; 32],
    batch_num: u32,
    wots_seed: [u8; 32],
    wots_slot: u64,
}

#[wasm_bindgen]
impl BatchProver16 {
    #[wasm_bindgen(constructor)]
    pub fn new(program_hash_hex: &str, wad_hash_hex: &str) -> BatchProver16 {
        BatchProver16 {
            prover_cfg_16: hardcoded_config_16(
                PhantomData::<BinaryElem32>,
                PhantomData::<BinaryElem128>,
            ),
            program_hash: parse_hex_32(program_hash_hex),
            wad_hash: parse_hex_32(wad_hash_hex),
            prev_batch_hash: [0u8; 32],
            batch_num: 0,
            wots_seed: [0x66u8; 32],
            wots_slot: 0,
        }
    }

    pub fn prove_frame(
        &mut self,
        packed_bytes: &[u8],
        frame_num: u32,
        frame_gas: f64,
        total_gas: f64,
    ) -> Result<BatchProofReport, JsValue> {
        let poly = unpack_poly(packed_bytes, SLOT_ELEMS);
        let batch_num = self.batch_num + 1;
        let active = packed_bytes.len().min(SLOT_ELEMS * 4);
        let batch_hash = blake3_hash(b"zkdoom-frame16", &packed_bytes[..active]);
        let prev_hash = self.prev_batch_hash;
        let stmt_bytes = build_batch_statement(
            &self.program_hash,
            &self.wad_hash,
            batch_num,
            frame_num,
            frame_num,
            1,
            frame_gas.max(0.0) as u64,
            total_gas.max(0.0) as u64,
            &prev_hash,
            &batch_hash,
        );

        let t_prove = now_ms();
        let mut fs = FiatShamir::new_blake3();
        fs.absorb_bytes(b"zkdoom-frame16-v1", &stmt_bytes);
        let (proof, claims) =
            prove_with_post_commit_claims(&self.prover_cfg_16, &poly, fs, select_post_commit_16)
                .map_err(|e| JsValue::from_str(&format!("ligerito16 prove: {e:?}")))?;
        let prove_ms = now_ms() - t_prove;

        let opened_vals: Vec<BinaryElem32> = claims.iter().map(|c| c.value).collect();
        let ligerito_root = proof.initial_ligero_cm.root.root.unwrap_or([0u8; 32]);

        let t_wots = now_ms();
        let slot = self.wots_slot;
        self.wots_slot += 1;
        let kp = WotsKeyPair::derive(&self.wots_seed, Domain::new([0xD1u8; 16], slot));
        let mut wots_msg = Vec::with_capacity(64);
        wots_msg.extend_from_slice(&batch_hash);
        wots_msg.extend_from_slice(&ligerito_root);
        let wots_sig = kp.sign(&wots_msg);
        let wots_ms = now_ms() - t_wots;

        let t_ver = now_ms();
        let vcfg = hardcoded_config_16_verifier();
        let mut vfs = FiatShamir::new_blake3();
        vfs.absorb_bytes(b"zkdoom-frame16-v1", &stmt_bytes);
        let mut verified = false;
        if let Ok(Some(vclaims)) = verify_with_post_commit_claims::<BinaryElem32, BinaryElem128, _, _>(
            &vcfg,
            &proof,
            &opened_vals,
            vfs,
            select_post_commit_16,
        ) {
            verified = vclaims.len() == opened_vals.len()
                && vclaims.iter().all(|c| c.index < SLOT_ELEMS && c.value == poly[c.index]);
        }
        let wots_verified = verify_one(&kp.pk, &kp.domain, &wots_msg, &wots_sig);
        let verify_ms = now_ms() - t_ver;

        self.batch_num = batch_num;
        self.prev_batch_hash = batch_hash;

        Ok(BatchProofReport {
            batch_num,
            start_frame: frame_num,
            end_frame: frame_num,
            frame_count: 1,
            verified,
            wots_verified,
            batch_gas: frame_gas,
            total_gas,
            audited_claims: opened_vals.len() as u32,
            log_size: 16,
            proof_bytes: (proof.size_of() + opened_vals.len() * 4 + SIGNATURE_BYTES) as u32,
            prove_ms,
            verify_ms,
            wots_ms,
            batch_hash_hex: hex_bytes(&batch_hash),
            prev_hash_hex: hex_bytes(&prev_hash),
            ligerito_root_hex: hex_bytes(&ligerito_root),
            wots_sig_hex: hex_bytes(&wots_sig.to_bytes()[..32]),
        })
    }

    pub fn run_tamper_test(
        &self,
        packed_bytes: &[u8],
        frame_num: u32,
        frame_gas: f64,
        total_gas: f64,
    ) -> Result<DoomTamperReport, JsValue> {
        let t0 = now_ms();
        let poly = unpack_poly(packed_bytes, SLOT_ELEMS);
        let active = packed_bytes.len().min(SLOT_ELEMS * 4);
        let batch_hash = blake3_hash(b"zkdoom-frame16", &packed_bytes[..active]);
        let stmt_bytes = build_batch_statement(
            &self.program_hash,
            &self.wad_hash,
            self.batch_num,
            frame_num,
            frame_num,
            1,
            frame_gas.max(0.0) as u64,
            total_gas.max(0.0) as u64,
            &self.prev_batch_hash,
            &batch_hash,
        );
        let mut fs = FiatShamir::new_blake3();
        fs.absorb_bytes(b"zkdoom-frame16-v1", &stmt_bytes);
        let (proof, claims) =
            prove_with_post_commit_claims(&self.prover_cfg_16, &poly, fs, select_post_commit_16)
                .map_err(|e| JsValue::from_str(&format!("tamper16 prove: {e:?}")))?;
        let mut opened: Vec<BinaryElem32> = claims.iter().map(|c| c.value).collect();
        let root = proof.initial_ligero_cm.root.root.unwrap_or([0u8; 32]);
        let kp = WotsKeyPair::derive(&self.wots_seed, Domain::new([0xFDu8; 16], self.wots_slot));
        let mut wots_msg = Vec::with_capacity(64);
        wots_msg.extend_from_slice(&batch_hash);
        wots_msg.extend_from_slice(&root);
        let wots_sig = kp.sign(&wots_msg);

        let vcfg = hardcoded_config_16_verifier();
        let check = |vals: &[BinaryElem32], stmt: &[u8]| -> bool {
            let mut vfs = FiatShamir::new_blake3();
            vfs.absorb_bytes(b"zkdoom-frame16-v1", stmt);
            verify_with_post_commit_claims::<BinaryElem32, BinaryElem128, _, _>(
                &vcfg,
                &proof,
                vals,
                vfs,
                select_post_commit_16,
            )
            .ok()
            .flatten()
            .is_some()
        };

        let honest_ok = check(&opened, &stmt_bytes) && verify_one(&kp.pk, &kp.domain, &wots_msg, &wots_sig);
        opened[8] = opened[8].add(&BinaryElem32::one());
        let pixel_flip_rejected = !check(&opened, &stmt_bytes);
        opened[8] = opened[8].add(&BinaryElem32::one());
        let mut bad_stmt = stmt_bytes.clone();
        bad_stmt[0] ^= 1;
        let statement_flip_rejected = !check(&opened, &bad_stmt);
        let mut bad_msg = wots_msg.clone();
        bad_msg[0] ^= 1;
        let wots_flip_rejected = !verify_one(&kp.pk, &kp.domain, &bad_msg, &wots_sig);

        Ok(DoomTamperReport {
            honest_ok,
            pixel_flip_rejected,
            statement_flip_rejected,
            wots_flip_rejected,
            elapsed_ms: now_ms() - t0,
        })
    }

    pub fn run_zk_simulator_check(
        &self,
        packed_bytes: &[u8],
        frame_num: u32,
        frame_gas: f64,
        total_gas: f64,
    ) -> Result<ZkSimReport, JsValue> {
        // At 2^16, data_cols = 8, so 3 public rows = 24 public slots.
        run_hvzk_sim_check_impl(
            &self.prover_cfg_16,
            &hardcoded_config_16_verifier(),
            3,
            &self.program_hash,
            &self.wad_hash,
            packed_bytes,
            1,
            frame_num,
            frame_num,
            frame_gas,
            total_gas,
            16,
        )
    }
}

/// `2^20` Ligerito + BLAKE3 WOTS+C batch prover (16 frames fast / 13 frames True HVZK).
#[wasm_bindgen]
pub struct BatchProver20 {
    prover_cfg_20: ProverConfig<BinaryElem32, BinaryElem128>,
    program_hash: [u8; 32],
    wad_hash: [u8; 32],
    prev_batch_hash: [u8; 32],
    batch_num: u32,
    wots_seed: [u8; 32],
    wots_slot: u64,
}

#[wasm_bindgen]
impl BatchProver20 {
    #[wasm_bindgen(constructor)]
    pub fn new(program_hash_hex: &str, wad_hash_hex: &str) -> BatchProver20 {
        BatchProver20 {
            prover_cfg_20: hardcoded_config_20(
                PhantomData::<BinaryElem32>,
                PhantomData::<BinaryElem128>,
            ),
            program_hash: parse_hex_32(program_hash_hex),
            wad_hash: parse_hex_32(wad_hash_hex),
            prev_batch_hash: [0u8; 32],
            batch_num: 0,
            wots_seed: [0x99u8; 32],
            wots_slot: 0,
        }
    }

    pub fn prove_batch(
        &mut self,
        packed_bytes: &[u8],
        frame_count: u32,
        start_frame: u32,
        end_frame: u32,
        batch_gas: f64,
        total_gas: f64,
    ) -> Result<BatchProofReport, JsValue> {
        let poly = unpack_poly(packed_bytes, BATCH20_ELEMS);
        let batch_num = self.batch_num + 1;
        let active = ((frame_count as usize).clamp(1, BATCH20_SLOTS) * SLOT_ELEMS * 4).min(packed_bytes.len());
        let batch_hash = blake3_hash(b"zkdoom-batch20", &packed_bytes[..active]);
        let prev_hash = self.prev_batch_hash;
        let stmt_bytes = build_batch_statement(
            &self.program_hash,
            &self.wad_hash,
            batch_num,
            start_frame,
            end_frame,
            frame_count,
            batch_gas.max(0.0) as u64,
            total_gas.max(0.0) as u64,
            &prev_hash,
            &batch_hash,
        );

        let t_prove = now_ms();
        let mut fs = FiatShamir::new_blake3();
        fs.absorb_bytes(b"zkdoom-batch20-stmt-v1", &stmt_bytes);
        let (proof, claims) =
            prove_with_post_commit_claims(&self.prover_cfg_20, &poly, fs, |tr| {
                select_post_commit_20(frame_count as usize, tr)
            })
            .map_err(|e| JsValue::from_str(&format!("ligerito20 prove: {e:?}")))?;
        let prove_ms = now_ms() - t_prove;

        let opened_vals: Vec<BinaryElem32> = claims.iter().map(|c| c.value).collect();
        let ligerito_root = proof.initial_ligero_cm.root.root.unwrap_or([0u8; 32]);

        let t_wots = now_ms();
        let slot = self.wots_slot;
        self.wots_slot += 1;
        let kp = WotsKeyPair::derive(&self.wots_seed, Domain::new([0xD2u8; 16], slot));
        let mut wots_msg = Vec::with_capacity(64);
        wots_msg.extend_from_slice(&batch_hash);
        wots_msg.extend_from_slice(&ligerito_root);
        let wots_sig = kp.sign(&wots_msg);
        let wots_ms = now_ms() - t_wots;

        let t_ver = now_ms();
        let vcfg = hardcoded_config_20_verifier();
        let mut vfs = FiatShamir::new_blake3();
        vfs.absorb_bytes(b"zkdoom-batch20-stmt-v1", &stmt_bytes);
        let mut verified = false;
        if let Ok(Some(vclaims)) = verify_with_post_commit_claims::<BinaryElem32, BinaryElem128, _, _>(
            &vcfg,
            &proof,
            &opened_vals,
            vfs,
            |tr| select_post_commit_20(frame_count as usize, tr),
        ) {
            verified = vclaims.len() == opened_vals.len()
                && vclaims.iter().all(|c| c.index < BATCH20_ELEMS && c.value == poly[c.index]);
        }
        let wots_verified = verify_one(&kp.pk, &kp.domain, &wots_msg, &wots_sig);
        let verify_ms = now_ms() - t_ver;

        self.batch_num = batch_num;
        self.prev_batch_hash = batch_hash;

        Ok(BatchProofReport {
            batch_num,
            start_frame,
            end_frame,
            frame_count,
            verified,
            wots_verified,
            batch_gas,
            total_gas,
            audited_claims: opened_vals.len() as u32,
            log_size: 20,
            proof_bytes: (proof.size_of() + opened_vals.len() * 4 + SIGNATURE_BYTES) as u32,
            prove_ms,
            verify_ms,
            wots_ms,
            batch_hash_hex: hex_bytes(&batch_hash),
            prev_hash_hex: hex_bytes(&prev_hash),
            ligerito_root_hex: hex_bytes(&ligerito_root),
            wots_sig_hex: hex_bytes(&wots_sig.to_bytes()[..32]),
        })
    }

    pub fn prove_batch_zk(
        &mut self,
        packed_bytes: &[u8],
        frame_count: u32,
        start_frame: u32,
        end_frame: u32,
        batch_gas: f64,
        total_gas: f64,
    ) -> Result<BatchProofReport, JsValue> {
        let vcfg = hardcoded_config_20_verifier();
        let layout = ZkLayout::for_config(&vcfg, 1)
            .map_err(|e| JsValue::from_str(&format!("zk20 layout: {e:?}")))?;
        let active_words = (packed_bytes.len() / 4).min(layout.private_capacity());
        let mut secret_witness = Vec::with_capacity(active_words);
        for i in 0..active_words {
            let b = &packed_bytes[i * 4..i * 4 + 4];
            secret_witness.push(BinaryElem32::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]])));
        }
        let batch_num = self.batch_num + 1;
        let batch_hash = blake3_hash(b"zkdoom-batch20-hvzk", &packed_bytes[..active_words * 4]);
        let prev_hash = self.prev_batch_hash;
        let stmt_bytes = build_batch_statement(
            &self.program_hash,
            &self.wad_hash,
            batch_num,
            start_frame,
            end_frame,
            frame_count,
            batch_gas.max(0.0) as u64,
            total_gas.max(0.0) as u64,
            &prev_hash,
            &batch_hash,
        );
        let pub_words = build_zk_public_words(
            &self.program_hash,
            &self.wad_hash,
            batch_num,
            start_frame,
            end_frame,
            frame_count,
            batch_gas.max(0.0) as u64,
            total_gas.max(0.0) as u64,
            &batch_hash,
        );
        let claims: Vec<EvalClaim<BinaryElem32>> = pub_words
            .iter()
            .enumerate()
            .map(|(slot, &val)| EvalClaim {
                index: layout.public_index(slot),
                value: val,
            })
            .collect();

        let t_prove = now_ms();
        let mut fs = FiatShamir::new_blake3();
        fs.absorb_bytes(b"zkdoom-batch20-hvzk-v1", &stmt_bytes);
        let mut rng = rand::thread_rng();
        let proof = prove_zk_with_evaluations(
            &self.prover_cfg_20,
            &layout,
            &pub_words,
            &secret_witness,
            &claims,
            fs,
            &mut rng,
        )
        .map_err(|e| JsValue::from_str(&format!("ligerito20 hvzk prove: {e:?}")))?;
        let prove_ms = now_ms() - t_prove;

        let ligerito_root = proof.initial_ligero_cm.root.root.unwrap_or([0u8; 32]);

        let t_wots = now_ms();
        let slot = self.wots_slot;
        self.wots_slot += 1;
        let kp = WotsKeyPair::derive(&self.wots_seed, Domain::new([0xD3u8; 16], slot));
        let mut wots_msg = Vec::with_capacity(64);
        wots_msg.extend_from_slice(&batch_hash);
        wots_msg.extend_from_slice(&ligerito_root);
        let wots_sig = kp.sign(&wots_msg);
        let wots_ms = now_ms() - t_wots;

        let t_ver = now_ms();
        let mut vfs = FiatShamir::new_blake3();
        vfs.absorb_bytes(b"zkdoom-batch20-hvzk-v1", &stmt_bytes);
        let verified =
            verify_zk_with_evaluations(&vcfg, &layout, &proof, &claims, vfs).unwrap_or(false);
        let wots_verified = verify_one(&kp.pk, &kp.domain, &wots_msg, &wots_sig);
        let verify_ms = now_ms() - t_ver;

        self.batch_num = batch_num;
        self.prev_batch_hash = batch_hash;

        Ok(BatchProofReport {
            batch_num,
            start_frame,
            end_frame,
            frame_count,
            verified,
            wots_verified,
            batch_gas,
            total_gas,
            audited_claims: claims.len() as u32,
            log_size: 20,
            proof_bytes: (proof.size_of() + claims.len() * 4 + SIGNATURE_BYTES) as u32,
            prove_ms,
            verify_ms,
            wots_ms,
            batch_hash_hex: hex_bytes(&batch_hash),
            prev_hash_hex: hex_bytes(&prev_hash),
            ligerito_root_hex: hex_bytes(&ligerito_root),
            wots_sig_hex: hex_bytes(&wots_sig.to_bytes()[..32]),
        })
    }

    pub fn run_tamper_test(
        &self,
        packed_bytes: &[u8],
        frame_count: u32,
        start_frame: u32,
        end_frame: u32,
        batch_gas: f64,
        total_gas: f64,
    ) -> Result<DoomTamperReport, JsValue> {
        let t0 = now_ms();
        let poly = unpack_poly(packed_bytes, BATCH20_ELEMS);
        let active = ((frame_count as usize).clamp(1, BATCH20_SLOTS) * SLOT_ELEMS * 4).min(packed_bytes.len());
        let batch_hash = blake3_hash(b"zkdoom-batch20", &packed_bytes[..active]);
        let stmt_bytes = build_batch_statement(
            &self.program_hash,
            &self.wad_hash,
            self.batch_num,
            start_frame,
            end_frame,
            frame_count,
            batch_gas.max(0.0) as u64,
            total_gas.max(0.0) as u64,
            &self.prev_batch_hash,
            &batch_hash,
        );
        let mut fs = FiatShamir::new_blake3();
        fs.absorb_bytes(b"zkdoom-batch20-stmt-v1", &stmt_bytes);
        let (proof, claims) =
            prove_with_post_commit_claims(&self.prover_cfg_20, &poly, fs, |tr| {
                select_post_commit_20(frame_count as usize, tr)
            })
            .map_err(|e| JsValue::from_str(&format!("tamper20 prove: {e:?}")))?;
        let mut opened: Vec<BinaryElem32> = claims.iter().map(|c| c.value).collect();
        let root = proof.initial_ligero_cm.root.root.unwrap_or([0u8; 32]);
        let kp = WotsKeyPair::derive(&self.wots_seed, Domain::new([0xFEu8; 16], self.wots_slot));
        let mut wots_msg = Vec::with_capacity(64);
        wots_msg.extend_from_slice(&batch_hash);
        wots_msg.extend_from_slice(&root);
        let wots_sig = kp.sign(&wots_msg);

        let vcfg = hardcoded_config_20_verifier();
        let check = |vals: &[BinaryElem32], stmt: &[u8]| -> bool {
            let mut vfs = FiatShamir::new_blake3();
            vfs.absorb_bytes(b"zkdoom-batch20-stmt-v1", stmt);
            verify_with_post_commit_claims::<BinaryElem32, BinaryElem128, _, _>(
                &vcfg,
                &proof,
                vals,
                vfs,
                |tr| select_post_commit_20(frame_count as usize, tr),
            )
            .ok()
            .flatten()
            .is_some()
        };

        let honest_ok = check(&opened, &stmt_bytes) && verify_one(&kp.pk, &kp.domain, &wots_msg, &wots_sig);
        opened[2] = opened[2].add(&BinaryElem32::one());
        let pixel_flip_rejected = !check(&opened, &stmt_bytes);
        opened[2] = opened[2].add(&BinaryElem32::one());
        let mut bad_stmt = stmt_bytes.clone();
        bad_stmt[0] ^= 1;
        let statement_flip_rejected = !check(&opened, &bad_stmt);
        let mut bad_msg = wots_msg.clone();
        bad_msg[0] ^= 1;
        let wots_flip_rejected = !verify_one(&kp.pk, &kp.domain, &bad_msg, &wots_sig);

        Ok(DoomTamperReport {
            honest_ok,
            pixel_flip_rejected,
            statement_flip_rejected,
            wots_flip_rejected,
            elapsed_ms: now_ms() - t0,
        })
    }

    pub fn run_zk_simulator_check(
        &self,
        packed_bytes: &[u8],
        frame_count: u32,
        start_frame: u32,
        end_frame: u32,
        batch_gas: f64,
        total_gas: f64,
    ) -> Result<ZkSimReport, JsValue> {
        run_hvzk_sim_check_impl(
            &self.prover_cfg_20,
            &hardcoded_config_20_verifier(),
            1,
            &self.program_hash,
            &self.wad_hash,
            packed_bytes,
            frame_count,
            start_frame,
            end_frame,
            batch_gas,
            total_gas,
            20,
        )
    }
}

/// Delayed `2^24` True HVZK Batch Prover (`16,777,216` elements = 64 frames in ONE ~238 KB proof).
#[wasm_bindgen]
pub struct BatchProver24Zk {
    prover_cfg_24: ProverConfig<BinaryElem32, BinaryElem128>,
    layout: ZkLayout,
    program_hash: [u8; 32],
    wad_hash: [u8; 32],
    prev_batch_hash: [u8; 32],
    batch_num: u32,
    wots_seed: [u8; 32],
    wots_slot: u64,
}

#[wasm_bindgen]
impl BatchProver24Zk {
    #[wasm_bindgen(constructor)]
    pub fn new(program_hash_hex: &str, wad_hash_hex: &str) -> Result<BatchProver24Zk, JsValue> {
        let prover_cfg_24 =
            hardcoded_config_24(PhantomData::<BinaryElem32>, PhantomData::<BinaryElem128>);
        let vcfg = hardcoded_config_24_verifier();
        let layout = ZkLayout::for_config(&vcfg, 1)
            .map_err(|e| JsValue::from_str(&format!("zk24 layout: {e:?}")))?;
        Ok(BatchProver24Zk {
            prover_cfg_24,
            layout,
            program_hash: parse_hex_32(program_hash_hex),
            wad_hash: parse_hex_32(wad_hash_hex),
            prev_batch_hash: [0u8; 32],
            batch_num: 0,
            wots_seed: [0xA4u8; 32],
            wots_slot: 0,
        })
    }

    pub fn prove_batch_zk(
        &mut self,
        packed_bytes: &[u8],
        frame_count: u32,
        start_frame: u32,
        end_frame: u32,
        batch_gas: f64,
        total_gas: f64,
    ) -> Result<BatchProofReport, JsValue> {
        let active_words = (packed_bytes.len() / 4).min(self.layout.private_capacity());
        let mut secret_witness = Vec::with_capacity(active_words);
        for i in 0..active_words {
            let b = &packed_bytes[i * 4..i * 4 + 4];
            secret_witness.push(BinaryElem32::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]])));
        }

        let batch_num = self.batch_num + 1;
        let batch_hash = blake3_hash(b"zkdoom-batch24-hvzk", &packed_bytes[..active_words * 4]);
        let prev_hash = self.prev_batch_hash;
        let stmt_bytes = build_batch_statement(
            &self.program_hash,
            &self.wad_hash,
            batch_num,
            start_frame,
            end_frame,
            frame_count,
            batch_gas.max(0.0) as u64,
            total_gas.max(0.0) as u64,
            &prev_hash,
            &batch_hash,
        );
        let pub_words = build_zk_public_words(
            &self.program_hash,
            &self.wad_hash,
            batch_num,
            start_frame,
            end_frame,
            frame_count,
            batch_gas.max(0.0) as u64,
            total_gas.max(0.0) as u64,
            &batch_hash,
        );
        let claims: Vec<EvalClaim<BinaryElem32>> = pub_words
            .iter()
            .enumerate()
            .map(|(slot, &val)| EvalClaim {
                index: self.layout.public_index(slot),
                value: val,
            })
            .collect();

        let t_prove = now_ms();
        let mut fs = FiatShamir::new_blake3();
        fs.absorb_bytes(b"zkdoom-batch24-hvzk-v1", &stmt_bytes);
        let mut rng = rand::thread_rng();
        let proof = prove_zk_with_evaluations(
            &self.prover_cfg_24,
            &self.layout,
            &pub_words,
            &secret_witness,
            &claims,
            fs,
            &mut rng,
        )
        .map_err(|e| JsValue::from_str(&format!("ligerito24 hvzk prove: {e:?}")))?;
        let prove_ms = now_ms() - t_prove;

        let ligerito_root = proof.initial_ligero_cm.root.root.unwrap_or([0u8; 32]);

        let t_wots = now_ms();
        let slot = self.wots_slot;
        self.wots_slot += 1;
        let kp = WotsKeyPair::derive(&self.wots_seed, Domain::new([0xD4u8; 16], slot));
        let mut wots_msg = Vec::with_capacity(64);
        wots_msg.extend_from_slice(&batch_hash);
        wots_msg.extend_from_slice(&ligerito_root);
        let wots_sig = kp.sign(&wots_msg);
        let wots_ms = now_ms() - t_wots;

        let t_ver = now_ms();
        let vcfg = hardcoded_config_24_verifier();
        let mut vfs = FiatShamir::new_blake3();
        vfs.absorb_bytes(b"zkdoom-batch24-hvzk-v1", &stmt_bytes);
        let verified =
            verify_zk_with_evaluations(&vcfg, &self.layout, &proof, &claims, vfs).unwrap_or(false);
        let wots_verified = verify_one(&kp.pk, &kp.domain, &wots_msg, &wots_sig);
        let verify_ms = now_ms() - t_ver;

        self.batch_num = batch_num;
        self.prev_batch_hash = batch_hash;

        Ok(BatchProofReport {
            batch_num,
            start_frame,
            end_frame,
            frame_count,
            verified,
            wots_verified,
            batch_gas,
            total_gas,
            audited_claims: claims.len() as u32,
            log_size: 24,
            proof_bytes: (proof.size_of() + claims.len() * 4 + SIGNATURE_BYTES) as u32,
            prove_ms,
            verify_ms,
            wots_ms,
            batch_hash_hex: hex_bytes(&batch_hash),
            prev_hash_hex: hex_bytes(&prev_hash),
            ligerito_root_hex: hex_bytes(&ligerito_root),
            wots_sig_hex: hex_bytes(&wots_sig.to_bytes()[..32]),
        })
    }
}
