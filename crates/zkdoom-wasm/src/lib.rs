//! Browser WebAssembly module for zkDOOM — "Your Prover as a Function" architecture:
//! - Pure-Rust PolkaVM v0.39 -> WebAssembly 1.0 MVP JIT (`jit_compile_polkavm`, iOS-safe)
//! - Single polymorphic `ProofScheme` trait unifying all 4 Ligerito profiles (`Fast16`, `Fast20`,
//!   `Hvzk20`, `Hvzk24`) so prover and independent verifier share identical labels, layouts,
//!   active slices, and statement encodings (impossible to drift out of sync).
//! - Worker-side untrusted facade `DoomProver` (`prove` + `simulate_hvzk`) emitting raw
//!   serialized `FinalizedLigeritoProof` + `272 B` BLAKE3 WOTS+C bytes.
//! - Main-thread standalone zero-trust verifier `verify_batch_proof_independent`.

use std::marker::PhantomData;

use ligerito::eval_proof::EvalClaim;
#[cfg(feature = "webgpu")]
use ligerito::WebGpuProver;
use ligerito::{
    FiatShamir, FinalizedLigeritoProof, ProverConfig, Transcript, VerifierConfig, ZkLayout,
    hardcoded_config_16, hardcoded_config_16_verifier, hardcoded_config_20,
    hardcoded_config_20_verifier, hardcoded_config_24, hardcoded_config_24_verifier,
    prove_with_post_commit_claims, prove_zk_with_evaluations, simulate_zk_with_evaluations,
    verify_with_post_commit_claims, verify_zk_with_evaluations,
};
use ligerito_binary_fields::{BinaryElem32, BinaryElem128, BinaryFieldElement};
use ligerito_wots::{
    Domain, SIGNATURE_BYTES, WotsKeyPair, WotsPublicKey, WotsSignature, verify_one,
};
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

fn encode_u32_elems(vals: &[BinaryElem32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(vals.len() * 4);
    for v in vals {
        out.extend_from_slice(&v.poly().value().to_le_bytes());
    }
    out
}

fn decode_u32_elems(bytes: &[u8]) -> Option<Vec<BinaryElem32>> {
    if bytes.len() % 4 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 4);
    for chunk in bytes.chunks_exact(4) {
        out.push(BinaryElem32::from(u32::from_le_bytes([
            chunk[0], chunk[1], chunk[2], chunk[3],
        ])));
    }
    Some(out)
}

fn encode_domain(d: &Domain) -> Vec<u8> {
    let mut out = Vec::with_capacity(24);
    out.extend_from_slice(&d.entity_id);
    out.extend_from_slice(&d.slot.to_le_bytes());
    out
}

fn decode_domain(bytes: &[u8]) -> Option<Domain> {
    if bytes.len() != 24 {
        return None;
    }
    let mut entity = [0u8; 16];
    entity.copy_from_slice(&bytes[..16]);
    let slot = u64::from_le_bytes(bytes[16..24].try_into().ok()?);
    Some(Domain::new(entity, slot))
}

#[inline]
fn packed_word_at(packed_bytes: &[u8], word_idx: usize) -> BinaryElem32 {
    let off = word_idx * 4;
    if off + 4 <= packed_bytes.len() {
        BinaryElem32::from(u32::from_le_bytes([
            packed_bytes[off],
            packed_bytes[off + 1],
            packed_bytes[off + 2],
            packed_bytes[off + 3],
        ]))
    } else {
        BinaryElem32::zero()
    }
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

fn unpack_witness(packed_bytes: &[u8], max_words: usize) -> Vec<BinaryElem32> {
    let n = (packed_bytes.len() / 4).min(max_words);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let b = &packed_bytes[i * 4..i * 4 + 4];
        out.push(BinaryElem32::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]])));
    }
    out
}

/// Shared batch metadata used identically by both Prover and Independent Verifier.
struct BatchMeta {
    prog_hash: [u8; 32],
    wad_hash: [u8; 32],
    prev_hash: [u8; 32],
    batch_num: u32,
    start_frame: u32,
    end_frame: u32,
    frame_count: u32,
    batch_gas: u64,
    total_gas: u64,
}

impl BatchMeta {
    fn statement(&self, batch_hash: &[u8; 32]) -> Vec<u8> {
        let mut out = Vec::with_capacity(160);
        out.extend_from_slice(&self.prog_hash);
        out.extend_from_slice(&self.wad_hash);
        out.extend_from_slice(&self.batch_num.to_le_bytes());
        out.extend_from_slice(&self.start_frame.to_le_bytes());
        out.extend_from_slice(&self.end_frame.to_le_bytes());
        out.extend_from_slice(&self.frame_count.to_le_bytes());
        out.extend_from_slice(&self.batch_gas.to_le_bytes());
        out.extend_from_slice(&self.total_gas.to_le_bytes());
        out.extend_from_slice(&self.prev_hash);
        out.extend_from_slice(batch_hash);
        out
    }

    fn zk_public_words(&self, witness_hash: &[u8; 32]) -> Vec<BinaryElem32> {
        let mut words = Vec::with_capacity(20);
        words.push(BinaryElem32::from(self.batch_num));
        words.push(BinaryElem32::from(self.start_frame));
        words.push(BinaryElem32::from(self.end_frame));
        words.push(BinaryElem32::from(self.frame_count));
        words.push(BinaryElem32::from(self.batch_gas as u32));
        words.push(BinaryElem32::from((self.batch_gas >> 32) as u32));
        words.push(BinaryElem32::from(self.total_gas as u32));
        words.push(BinaryElem32::from((self.total_gas >> 32) as u32));
        for hash in [&self.prog_hash, &self.wad_hash, witness_hash] {
            for chunk in hash.chunks_exact(4).take(4) {
                words.push(BinaryElem32::from(u32::from_le_bytes(chunk.try_into().unwrap())));
            }
        }
        words
    }
}

fn select_post_commit_16(fs: &mut FiatShamir) -> Vec<usize> {
    let mut indices = Vec::with_capacity(24);
    for h in 0..8 {
        indices.push(HEADER_OFFSET + h);
    }
    indices.extend(fs.get_distinct_queries(HEADER_OFFSET, 16));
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

/// Polymorphic Ligerito proof scheme: single source of truth shared by Prover and Verifier.
trait ProofScheme {
    const LOG_SIZE: u32;
    const BATCH_LABEL: &'static [u8];
    const STMT_LABEL: &'static [u8];
    const WOTS_ENTITY: [u8; 16];
    const WOTS_SEED: [u8; 32];

    fn prover_config() -> ProverConfig<BinaryElem32, BinaryElem128>;
    fn verifier_config() -> VerifierConfig;
    fn active_byte_len(packed_len: usize, frame_count: u32) -> usize;

    fn prove_pcs(
        cfg: &ProverConfig<BinaryElem32, BinaryElem128>,
        packed: &[u8],
        meta: &BatchMeta,
        batch_hash: &[u8; 32],
        stmt: &[u8],
    ) -> Result<(FinalizedLigeritoProof<BinaryElem32, BinaryElem128>, Vec<u8>, u32), String>;

    fn verify_pcs(
        proof: &FinalizedLigeritoProof<BinaryElem32, BinaryElem128>,
        expected_packed: Option<&[u8]>,
        meta: &BatchMeta,
        batch_hash: &[u8; 32],
        stmt: &[u8],
        opened_vals_bytes: &[u8],
    ) -> (bool, bool, u32, u32);
}

struct Fast16;
struct Fast20;
struct Hvzk20;
struct Hvzk24;

impl ProofScheme for Fast16 {
    const LOG_SIZE: u32 = 16;
    const BATCH_LABEL: &'static [u8] = b"zkdoom-frame16";
    const STMT_LABEL: &'static [u8] = b"zkdoom-frame16-v1";
    const WOTS_ENTITY: [u8; 16] = [0xD1u8; 16];
    const WOTS_SEED: [u8; 32] = [0x66u8; 32];

    fn prover_config() -> ProverConfig<BinaryElem32, BinaryElem128> {
        hardcoded_config_16(PhantomData::<BinaryElem32>, PhantomData::<BinaryElem128>)
    }
    fn verifier_config() -> VerifierConfig {
        hardcoded_config_16_verifier()
    }
    fn active_byte_len(packed_len: usize, _frame_count: u32) -> usize {
        packed_len.min(SLOT_ELEMS * 4)
    }

    fn prove_pcs(
        cfg: &ProverConfig<BinaryElem32, BinaryElem128>,
        packed: &[u8],
        _meta: &BatchMeta,
        _batch_hash: &[u8; 32],
        stmt: &[u8],
    ) -> Result<(FinalizedLigeritoProof<BinaryElem32, BinaryElem128>, Vec<u8>, u32), String> {
        let poly = unpack_poly(packed, SLOT_ELEMS);
        let mut fs = FiatShamir::new_blake3();
        fs.absorb_bytes(Self::STMT_LABEL, stmt);
        let (proof, claims) = prove_with_post_commit_claims(cfg, &poly, fs, select_post_commit_16)
            .map_err(|e| format!("ligerito16 prove: {e:?}"))?;
        let vals: Vec<BinaryElem32> = claims.iter().map(|c| c.value).collect();
        Ok((proof, encode_u32_elems(&vals), vals.len() as u32))
    }

    fn verify_pcs(
        proof: &FinalizedLigeritoProof<BinaryElem32, BinaryElem128>,
        expected_packed: Option<&[u8]>,
        _meta: &BatchMeta,
        _batch_hash: &[u8; 32],
        stmt: &[u8],
        opened_vals_bytes: &[u8],
    ) -> (bool, bool, u32, u32) {
        let Some(vals) = decode_u32_elems(opened_vals_bytes) else {
            return (false, false, 0, 0);
        };
        let vcfg = Self::verifier_config();
        let mut vfs = FiatShamir::new_blake3();
        vfs.absorb_bytes(Self::STMT_LABEL, stmt);
        match verify_with_post_commit_claims::<BinaryElem32, BinaryElem128, _, _>(
            &vcfg,
            proof,
            &vals,
            vfs,
            select_post_commit_16,
        ) {
            Ok(Some(vclaims)) => {
                let total = vclaims.len() as u32;
                let (f_ok, matched) = match expected_packed {
                    Some(exp) => {
                        let m = vclaims
                            .iter()
                            .filter(|c| c.index < SLOT_ELEMS && c.value == packed_word_at(exp, c.index))
                            .count() as u32;
                        (total > 0 && m == total && vclaims.len() == vals.len(), m)
                    }
                    None => (total > 0 && vclaims.len() == vals.len(), total),
                };
                (true, f_ok, total, matched)
            }
            _ => (false, false, vals.len() as u32, 0),
        }
    }
}

impl ProofScheme for Fast20 {
    const LOG_SIZE: u32 = 20;
    const BATCH_LABEL: &'static [u8] = b"zkdoom-batch20";
    const STMT_LABEL: &'static [u8] = b"zkdoom-batch20-stmt-v1";
    const WOTS_ENTITY: [u8; 16] = [0xD2u8; 16];
    const WOTS_SEED: [u8; 32] = [0x99u8; 32];

    fn prover_config() -> ProverConfig<BinaryElem32, BinaryElem128> {
        hardcoded_config_20(PhantomData::<BinaryElem32>, PhantomData::<BinaryElem128>)
    }
    fn verifier_config() -> VerifierConfig {
        hardcoded_config_20_verifier()
    }
    fn active_byte_len(packed_len: usize, frame_count: u32) -> usize {
        ((frame_count as usize).clamp(1, BATCH20_SLOTS) * SLOT_ELEMS * 4).min(packed_len)
    }

    fn prove_pcs(
        cfg: &ProverConfig<BinaryElem32, BinaryElem128>,
        packed: &[u8],
        meta: &BatchMeta,
        _batch_hash: &[u8; 32],
        stmt: &[u8],
    ) -> Result<(FinalizedLigeritoProof<BinaryElem32, BinaryElem128>, Vec<u8>, u32), String> {
        let poly = unpack_poly(packed, BATCH20_ELEMS);
        let mut fs = FiatShamir::new_blake3();
        fs.absorb_bytes(Self::STMT_LABEL, stmt);
        let fc = meta.frame_count as usize;
        let (proof, claims) =
            prove_with_post_commit_claims(cfg, &poly, fs, |tr| select_post_commit_20(fc, tr))
                .map_err(|e| format!("ligerito20 prove: {e:?}"))?;
        let vals: Vec<BinaryElem32> = claims.iter().map(|c| c.value).collect();
        Ok((proof, encode_u32_elems(&vals), vals.len() as u32))
    }

    fn verify_pcs(
        proof: &FinalizedLigeritoProof<BinaryElem32, BinaryElem128>,
        expected_packed: Option<&[u8]>,
        meta: &BatchMeta,
        _batch_hash: &[u8; 32],
        stmt: &[u8],
        opened_vals_bytes: &[u8],
    ) -> (bool, bool, u32, u32) {
        let Some(vals) = decode_u32_elems(opened_vals_bytes) else {
            return (false, false, 0, 0);
        };
        let vcfg = Self::verifier_config();
        let mut vfs = FiatShamir::new_blake3();
        vfs.absorb_bytes(Self::STMT_LABEL, stmt);
        let fc = meta.frame_count as usize;
        match verify_with_post_commit_claims::<BinaryElem32, BinaryElem128, _, _>(
            &vcfg,
            proof,
            &vals,
            vfs,
            |tr| select_post_commit_20(fc, tr),
        ) {
            Ok(Some(vclaims)) => {
                let total = vclaims.len() as u32;
                let (f_ok, matched) = match expected_packed {
                    Some(exp) => {
                        let m = vclaims
                            .iter()
                            .filter(|c| c.index < BATCH20_ELEMS && c.value == packed_word_at(exp, c.index))
                            .count() as u32;
                        (total > 0 && m == total && vclaims.len() == vals.len(), m)
                    }
                    None => (total > 0 && vclaims.len() == vals.len(), total),
                };
                (true, f_ok, total, matched)
            }
            _ => (false, false, vals.len() as u32, 0),
        }
    }
}

fn prove_hvzk_common(
    cfg: &ProverConfig<BinaryElem32, BinaryElem128>,
    vcfg: &VerifierConfig,
    stmt_label: &[u8],
    packed: &[u8],
    meta: &BatchMeta,
    batch_hash: &[u8; 32],
    stmt: &[u8],
) -> Result<(FinalizedLigeritoProof<BinaryElem32, BinaryElem128>, Vec<u8>, u32), String> {
    let layout = ZkLayout::for_config(vcfg, 1).map_err(|e| format!("zk layout: {e:?}"))?;
    let secret_witness = unpack_witness(packed, layout.private_capacity());
    let pub_words = meta.zk_public_words(batch_hash);
    let claims: Vec<EvalClaim<BinaryElem32>> = pub_words
        .iter()
        .enumerate()
        .map(|(slot, &value)| EvalClaim {
            index: layout.public_index(slot),
            value,
        })
        .collect();
    let mut fs = FiatShamir::new_blake3();
    fs.absorb_bytes(stmt_label, stmt);
    let mut rng = rand::thread_rng();
    let proof = prove_zk_with_evaluations(cfg, &layout, &pub_words, &secret_witness, &claims, fs, &mut rng)
        .map_err(|e| format!("hvzk prove: {e:?}"))?;
    Ok((proof, Vec::new(), claims.len() as u32))
}

#[cfg(feature = "webgpu")]
async fn prove_hvzk_webgpu_common(
    gpu: &WebGpuProver,
    cfg: &ProverConfig<BinaryElem32, BinaryElem128>,
    vcfg: &VerifierConfig,
    stmt_label: &[u8],
    packed: &[u8],
    meta: &BatchMeta,
    batch_hash: &[u8; 32],
    stmt: &[u8],
) -> Result<(FinalizedLigeritoProof<BinaryElem32, BinaryElem128>, Vec<u8>, u32), String> {
    let layout = ZkLayout::for_config(vcfg, 1).map_err(|e| format!("zk layout: {e:?}"))?;
    let secret_witness = unpack_witness(packed, layout.private_capacity());
    let pub_words = meta.zk_public_words(batch_hash);
    let claims: Vec<EvalClaim<BinaryElem32>> = pub_words
        .iter()
        .enumerate()
        .map(|(slot, &value)| EvalClaim {
            index: layout.public_index(slot),
            value,
        })
        .collect();
    let mut fs = FiatShamir::new_blake3();
    fs.absorb_bytes(stmt_label, stmt);
    let mut rng = rand::thread_rng();
    let proof = gpu
        .prove_zk_with_evaluations_async(cfg, &layout, &pub_words, &secret_witness, &claims, fs, &mut rng)
        .await
        .map_err(|e| format!("webgpu hvzk prove: {e}"))?;
    Ok((proof, Vec::new(), claims.len() as u32))
}

#[cfg(feature = "webgpu")]
async fn prove_pcs_webgpu(
    gpu: &WebGpuProver,
    mode: &str,
    cfg: &ProverConfig<BinaryElem32, BinaryElem128>,
    packed: &[u8],
    meta: &BatchMeta,
    batch_hash: &[u8; 32],
    stmt: &[u8],
) -> Result<(FinalizedLigeritoProof<BinaryElem32, BinaryElem128>, Vec<u8>, u32), String> {
    match mode {
        "16" => {
            let poly = unpack_poly(packed, SLOT_ELEMS);
            let mut fs = FiatShamir::new_blake3();
            fs.absorb_bytes(Fast16::STMT_LABEL, stmt);
            let (proof, claims) = gpu
                .prove_with_post_commit_claims_async(cfg, &poly, fs, select_post_commit_16)
                .await
                .map_err(|e| format!("webgpu ligerito16 prove: {e}"))?;
            let vals: Vec<BinaryElem32> = claims.iter().map(|c| c.value).collect();
            Ok((proof, encode_u32_elems(&vals), vals.len() as u32))
        }
        "20" => {
            let poly = unpack_poly(packed, BATCH20_ELEMS);
            let mut fs = FiatShamir::new_blake3();
            fs.absorb_bytes(Fast20::STMT_LABEL, stmt);
            let fc = meta.frame_count as usize;
            let (proof, claims) = gpu
                .prove_with_post_commit_claims_async(cfg, &poly, fs, |tr| {
                    select_post_commit_20(fc, tr)
                })
                .await
                .map_err(|e| format!("webgpu ligerito20 prove: {e}"))?;
            let vals: Vec<BinaryElem32> = claims.iter().map(|c| c.value).collect();
            Ok((proof, encode_u32_elems(&vals), vals.len() as u32))
        }
        "20_hvzk" => {
            prove_hvzk_webgpu_common(
                gpu,
                cfg,
                &Hvzk20::verifier_config(),
                Hvzk20::STMT_LABEL,
                packed,
                meta,
                batch_hash,
                stmt,
            )
            .await
        }
        "24_hvzk" => {
            prove_hvzk_webgpu_common(
                gpu,
                cfg,
                &Hvzk24::verifier_config(),
                Hvzk24::STMT_LABEL,
                packed,
                meta,
                batch_hash,
                stmt,
            )
            .await
        }
        other => Err(format!("unknown scheme: {other}")),
    }
}

fn verify_hvzk_common(
    vcfg: &VerifierConfig,
    stmt_label: &[u8],
    proof: &FinalizedLigeritoProof<BinaryElem32, BinaryElem128>,
    meta: &BatchMeta,
    batch_hash: &[u8; 32],
    stmt: &[u8],
) -> (bool, bool, u32, u32) {
    let Ok(layout) = ZkLayout::for_config(vcfg, 1) else {
        return (false, false, 0, 0);
    };
    let pub_words = meta.zk_public_words(batch_hash);
    let claims: Vec<EvalClaim<BinaryElem32>> = pub_words
        .iter()
        .enumerate()
        .map(|(slot, &value)| EvalClaim {
            index: layout.public_index(slot),
            value,
        })
        .collect();
    let mut vfs = FiatShamir::new_blake3();
    vfs.absorb_bytes(stmt_label, stmt);
    let ok = verify_zk_with_evaluations(vcfg, &layout, proof, &claims, vfs).unwrap_or(false);
    let n = claims.len() as u32;
    (ok, ok, n, if ok { n } else { 0 })
}

impl ProofScheme for Hvzk20 {
    const LOG_SIZE: u32 = 20;
    const BATCH_LABEL: &'static [u8] = b"zkdoom-batch20-hvzk";
    const STMT_LABEL: &'static [u8] = b"zkdoom-batch20-hvzk-v1";
    const WOTS_ENTITY: [u8; 16] = [0xD3u8; 16];
    const WOTS_SEED: [u8; 32] = [0x99u8; 32];

    fn prover_config() -> ProverConfig<BinaryElem32, BinaryElem128> {
        hardcoded_config_20(PhantomData::<BinaryElem32>, PhantomData::<BinaryElem128>)
    }
    fn verifier_config() -> VerifierConfig {
        hardcoded_config_20_verifier()
    }
    fn active_byte_len(packed_len: usize, _frame_count: u32) -> usize {
        let cap = ZkLayout::for_config(&Self::verifier_config(), 1)
            .map(|l| l.private_capacity())
            .unwrap_or(0);
        (packed_len / 4).min(cap) * 4
    }
    fn prove_pcs(
        cfg: &ProverConfig<BinaryElem32, BinaryElem128>,
        packed: &[u8],
        meta: &BatchMeta,
        batch_hash: &[u8; 32],
        stmt: &[u8],
    ) -> Result<(FinalizedLigeritoProof<BinaryElem32, BinaryElem128>, Vec<u8>, u32), String> {
        prove_hvzk_common(cfg, &Self::verifier_config(), Self::STMT_LABEL, packed, meta, batch_hash, stmt)
    }
    fn verify_pcs(
        proof: &FinalizedLigeritoProof<BinaryElem32, BinaryElem128>,
        _expected_packed: Option<&[u8]>,
        meta: &BatchMeta,
        batch_hash: &[u8; 32],
        stmt: &[u8],
        _opened_vals_bytes: &[u8],
    ) -> (bool, bool, u32, u32) {
        verify_hvzk_common(&Self::verifier_config(), Self::STMT_LABEL, proof, meta, batch_hash, stmt)
    }
}

impl ProofScheme for Hvzk24 {
    const LOG_SIZE: u32 = 24;
    const BATCH_LABEL: &'static [u8] = b"zkdoom-batch24-hvzk";
    const STMT_LABEL: &'static [u8] = b"zkdoom-batch24-hvzk-v1";
    const WOTS_ENTITY: [u8; 16] = [0xD4u8; 16];
    const WOTS_SEED: [u8; 32] = [0xA4u8; 32];

    fn prover_config() -> ProverConfig<BinaryElem32, BinaryElem128> {
        hardcoded_config_24(PhantomData::<BinaryElem32>, PhantomData::<BinaryElem128>)
    }
    fn verifier_config() -> VerifierConfig {
        hardcoded_config_24_verifier()
    }
    fn active_byte_len(packed_len: usize, _frame_count: u32) -> usize {
        let cap = ZkLayout::for_config(&Self::verifier_config(), 1)
            .map(|l| l.private_capacity())
            .unwrap_or(0);
        (packed_len / 4).min(cap) * 4
    }
    fn prove_pcs(
        cfg: &ProverConfig<BinaryElem32, BinaryElem128>,
        packed: &[u8],
        meta: &BatchMeta,
        batch_hash: &[u8; 32],
        stmt: &[u8],
    ) -> Result<(FinalizedLigeritoProof<BinaryElem32, BinaryElem128>, Vec<u8>, u32), String> {
        prove_hvzk_common(cfg, &Self::verifier_config(), Self::STMT_LABEL, packed, meta, batch_hash, stmt)
    }
    fn verify_pcs(
        proof: &FinalizedLigeritoProof<BinaryElem32, BinaryElem128>,
        _expected_packed: Option<&[u8]>,
        meta: &BatchMeta,
        batch_hash: &[u8; 32],
        stmt: &[u8],
        _opened_vals_bytes: &[u8],
    ) -> (bool, bool, u32, u32) {
        verify_hvzk_common(&Self::verifier_config(), Self::STMT_LABEL, proof, meta, batch_hash, stmt)
    }
}

fn finalize_and_sign_bundle<S: ProofScheme>(
    proof: FinalizedLigeritoProof<BinaryElem32, BinaryElem128>,
    opened_vals_bytes: Vec<u8>,
    audited_claims: u32,
    prove_ms: f64,
    backend: &'static str,
    batch_hash: [u8; 32],
    wots_slot: &mut u64,
    meta: &BatchMeta,
) -> Result<BatchProofBundle, JsValue> {
    let ligerito_root = proof.initial_ligero_cm.root.root.unwrap_or([0u8; 32]);
    let proof_bytes = postcard::to_allocvec(&proof)
        .map_err(|e| JsValue::from_str(&format!("proof serialize: {e:?}")))?;

    let t_wots = now_ms();
    let slot = ((meta.batch_num as u64) << 16) | (*wots_slot & 0xffff);
    *wots_slot += 1;
    let kp = WotsKeyPair::derive(&S::WOTS_SEED, Domain::new(S::WOTS_ENTITY, slot));
    let mut wots_msg = Vec::with_capacity(64);
    wots_msg.extend_from_slice(&batch_hash);
    wots_msg.extend_from_slice(&ligerito_root);
    let sig_bytes = kp.sign(&wots_msg).to_bytes();
    let wots_ms = now_ms() - t_wots;

    let claims_wire = if opened_vals_bytes.is_empty() {
        audited_claims as usize * 4
    } else {
        opened_vals_bytes.len()
    };

    Ok(BatchProofBundle {
        batch_num: meta.batch_num,
        start_frame: meta.start_frame,
        end_frame: meta.end_frame,
        frame_count: meta.frame_count,
        batch_gas: meta.batch_gas as f64,
        total_gas: meta.total_gas as f64,
        audited_claims,
        log_size: S::LOG_SIZE,
        proof_bytes_len: (proof_bytes.len() + claims_wire + SIGNATURE_BYTES) as u32,
        prove_ms,
        wots_ms,
        backend: backend.to_string(),
        batch_hash_hex: hex_bytes(&batch_hash),
        prev_hash_hex: hex_bytes(&meta.prev_hash),
        ligerito_root_hex: hex_bytes(&ligerito_root),
        wots_sig_hex: hex_bytes(&sig_bytes[..32]),
        proof_bytes,
        opened_vals_bytes,
        wots_pk_bytes: kp.pk.0.to_vec(),
        wots_domain_bytes: encode_domain(&kp.domain),
        wots_sig_bytes: sig_bytes.to_vec(),
    })
}

/// Generic pure prover-as-a-function parameterized by `S: ProofScheme`.
fn prove_and_sign<S: ProofScheme>(
    cfg: &ProverConfig<BinaryElem32, BinaryElem128>,
    wots_slot: &mut u64,
    packed: &[u8],
    meta: &BatchMeta,
) -> Result<BatchProofBundle, JsValue> {
    let active = S::active_byte_len(packed.len(), meta.frame_count);
    let batch_hash = blake3_hash(S::BATCH_LABEL, &packed[..active]);
    let stmt = meta.statement(&batch_hash);

    let t_prove = now_ms();
    let (proof, opened_vals_bytes, audited_claims) =
        S::prove_pcs(cfg, packed, meta, &batch_hash, &stmt).map_err(|e| JsValue::from_str(&e))?;
    let prove_ms = now_ms() - t_prove;

    finalize_and_sign_bundle::<S>(
        proof,
        opened_vals_bytes,
        audited_claims,
        prove_ms,
        "cpu",
        batch_hash,
        wots_slot,
        meta,
    )
}

#[cfg(feature = "webgpu")]
async fn prove_and_sign_webgpu_or_cpu<S: ProofScheme>(
    gpu: Option<&WebGpuProver>,
    mode: &str,
    cfg: &ProverConfig<BinaryElem32, BinaryElem128>,
    wots_slot: &mut u64,
    packed: &[u8],
    meta: &BatchMeta,
) -> Result<BatchProofBundle, JsValue> {
    let active = S::active_byte_len(packed.len(), meta.frame_count);
    let batch_hash = blake3_hash(S::BATCH_LABEL, &packed[..active]);
    let stmt = meta.statement(&batch_hash);

    let t_prove = now_ms();
    let (proof, opened_vals_bytes, audited_claims, backend) = if let Some(gpu_prover) = gpu {
        match prove_pcs_webgpu(gpu_prover, mode, cfg, packed, meta, &batch_hash, &stmt).await {
            Ok((p, vals, n)) => (p, vals, n, "webgpu"),
            Err(_) => {
                // Automatic CPU fallback if WebGPU fails (e.g. device lost or binding limit exceeded).
                let (p, vals, n) = S::prove_pcs(cfg, packed, meta, &batch_hash, &stmt)
                    .map_err(|e| JsValue::from_str(&e))?;
                (p, vals, n, "cpu-fallback")
            }
        }
    } else {
        let (p, vals, n) = S::prove_pcs(cfg, packed, meta, &batch_hash, &stmt)
            .map_err(|e| JsValue::from_str(&e))?;
        (p, vals, n, "cpu")
    };
    let prove_ms = now_ms() - t_prove;

    finalize_and_sign_bundle::<S>(
        proof,
        opened_vals_bytes,
        audited_claims,
        prove_ms,
        backend,
        batch_hash,
        wots_slot,
        meta,
    )
}

/// Generic standalone zero-trust verifier parameterized by `S: ProofScheme`.
/// When `expected_packed` is `Some(bytes)`, independently hashes the raw DOOM frames AND audits
/// opened pixel claims directly against them. When `None`, verifies a standalone exported proof
/// bundle against `claimed_batch_hash`.
fn verify_scheme<S: ProofScheme>(
    meta: &BatchMeta,
    expected_packed: Option<&[u8]>,
    claimed_batch_hash: Option<[u8; 32]>,
    proof_bytes: &[u8],
    opened_vals_bytes: &[u8],
    wots_pk_bytes: &[u8],
    wots_domain_bytes: &[u8],
    wots_sig_bytes: &[u8],
) -> IndependentVerifyReport {
    let t0 = now_ms();
    let fail = |msg: &str| IndependentVerifyReport {
        ok: false,
        ligerito_ok: false,
        wots_ok: false,
        frame_match_ok: false,
        audited_claims: 0,
        matched_claims: 0,
        verify_ms: now_ms() - t0,
        batch_hash_hex: String::new(),
        ligerito_root_hex: String::new(),
        error_msg: msg.to_string(),
    };

    let proof: FinalizedLigeritoProof<BinaryElem32, BinaryElem128> =
        match postcard::from_bytes(proof_bytes) {
            Ok(p) => p,
            Err(_) => return fail("proof deserialization failed"),
        };
    let Some(ligerito_root) = proof.initial_ligero_cm.root.root else {
        return fail("missing ligerito merkle root");
    };

    let batch_hash = match (expected_packed, claimed_batch_hash) {
        (Some(exp), _) => {
            let active = S::active_byte_len(exp.len(), meta.frame_count);
            blake3_hash(S::BATCH_LABEL, &exp[..active])
        }
        (None, Some(bh)) => bh,
        (None, None) => return fail("missing batch hash"),
    };
    let stmt = meta.statement(&batch_hash);

    let (ligerito_ok, frame_match_ok, audited_claims, matched_claims) = S::verify_pcs(
        &proof,
        expected_packed,
        meta,
        &batch_hash,
        &stmt,
        opened_vals_bytes,
    );

    let wots_ok = if wots_pk_bytes.len() == 16 && wots_sig_bytes.len() == SIGNATURE_BYTES {
        decode_domain(wots_domain_bytes).is_some_and(|domain| {
            let mut pk = [0u8; 16];
            pk.copy_from_slice(wots_pk_bytes);
            let mut sig = [0u8; SIGNATURE_BYTES];
            sig.copy_from_slice(wots_sig_bytes);
            let mut msg = Vec::with_capacity(64);
            msg.extend_from_slice(&batch_hash);
            msg.extend_from_slice(&ligerito_root);
            verify_one(&WotsPublicKey(pk), &domain, &msg, &WotsSignature::from_bytes(&sig))
        })
    } else {
        false
    };

    let ok = ligerito_ok && wots_ok && frame_match_ok;
    let error_msg = if ok {
        String::new()
    } else if !ligerito_ok {
        "Ligerito PCS verification failed".to_string()
    } else if !frame_match_ok {
        "Opened claims mismatched rendered DOOM frames".to_string()
    } else {
        "BLAKE3 WOTS+C 272B signature invalid".to_string()
    };

    IndependentVerifyReport {
        ok,
        ligerito_ok,
        wots_ok,
        frame_match_ok,
        audited_claims,
        matched_claims,
        verify_ms: now_ms() - t0,
        batch_hash_hex: hex_bytes(&batch_hash),
        ligerito_root_hex: hex_bytes(&ligerito_root),
        error_msg,
    }
}

fn proof_bit_balance(p: &FinalizedLigeritoProof<BinaryElem32, BinaryElem128>) -> (f64, f64) {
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

fn run_hvzk_sim_check(
    pcfg: &ProverConfig<BinaryElem32, BinaryElem128>,
    vcfg: &VerifierConfig,
    public_rows: usize,
    meta: &BatchMeta,
    packed_bytes: &[u8],
    log_size: u32,
) -> Result<ZkSimReport, JsValue> {
    let t0 = now_ms();
    let layout = ZkLayout::for_config(vcfg, public_rows)
        .map_err(|e| JsValue::from_str(&format!("zk layout: {e:?}")))?;
    let secret_witness = unpack_witness(packed_bytes, layout.private_capacity());
    let witness_hash = blake3_hash(b"zkdoom-hvzk-witness", &packed_bytes[..secret_witness.len() * 4]);
    let pub_words = meta.zk_public_words(&witness_hash);
    let claims: Vec<EvalClaim<BinaryElem32>> = pub_words
        .iter()
        .enumerate()
        .map(|(slot, &value)| EvalClaim {
            index: layout.public_index(slot),
            value,
        })
        .collect();

    let mut rng = rand::thread_rng();
    let mut fs_real = FiatShamir::new_blake3();
    fs_real.absorb_bytes(b"zkdoom-hvzk-sim-v1", &witness_hash);
    let real_proof = prove_zk_with_evaluations(
        pcfg, &layout, &pub_words, &secret_witness, &claims, fs_real, &mut rng,
    )
    .map_err(|e| JsValue::from_str(&format!("hvzk real prove: {e:?}")))?;

    let mut fs_sim = FiatShamir::new_blake3();
    fs_sim.absorb_bytes(b"zkdoom-hvzk-sim-v1", &witness_hash);
    let sim_proof = simulate_zk_with_evaluations(pcfg, &layout, &pub_words, &claims, fs_sim, &mut rng)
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

// ============================================================================
// Exported WASM API
// ============================================================================

/// Compile a 64-bit PolkaVM v0.39 program blob (`doom.polkavm`) into a 100% WebAssembly 1.0 MVP
/// binary (zero tail-calls — works on iPhones, Safari, Firefox, and Chrome).
#[wasm_bindgen]
pub fn jit_compile_polkavm(program_bytes: &[u8]) -> Result<Vec<u8>, JsValue> {
    polkavm_wasm_jit::compile_polkavm_to_wasm(program_bytes)
        .map_err(|e| JsValue::from_str(&format!("polkavm-wasm-jit: {e}")))
}

/// Domain-separated 32-byte BLAKE3 hex digest (matching Ligerito transcript hashing).
#[wasm_bindgen]
pub fn blake3_hex(label: &str, data: &[u8]) -> String {
    hex_bytes(&blake3_hash(label.as_bytes(), data))
}

/// Raw serialized proof bundle emitted by the Worker prover (`DoomProver`).
#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct BatchProofBundle {
    pub batch_num: u32,
    pub start_frame: u32,
    pub end_frame: u32,
    pub frame_count: u32,
    pub batch_gas: f64,
    pub total_gas: f64,
    pub audited_claims: u32,
    pub log_size: u32,
    pub proof_bytes_len: u32,
    pub prove_ms: f64,
    pub wots_ms: f64,
    backend: String,
    batch_hash_hex: String,
    prev_hash_hex: String,
    ligerito_root_hex: String,
    wots_sig_hex: String,
    proof_bytes: Vec<u8>,
    opened_vals_bytes: Vec<u8>,
    wots_pk_bytes: Vec<u8>,
    wots_domain_bytes: Vec<u8>,
    wots_sig_bytes: Vec<u8>,
}

#[wasm_bindgen]
impl BatchProofBundle {
    #[wasm_bindgen(getter)]
    pub fn backend(&self) -> String { self.backend.clone() }
    #[wasm_bindgen(getter)]
    pub fn batch_hash_hex(&self) -> String { self.batch_hash_hex.clone() }
    #[wasm_bindgen(getter)]
    pub fn prev_hash_hex(&self) -> String { self.prev_hash_hex.clone() }
    #[wasm_bindgen(getter)]
    pub fn ligerito_root_hex(&self) -> String { self.ligerito_root_hex.clone() }
    #[wasm_bindgen(getter)]
    pub fn wots_sig_hex(&self) -> String { self.wots_sig_hex.clone() }
    #[wasm_bindgen(getter)]
    pub fn proof_bytes(&self) -> Vec<u8> { self.proof_bytes.clone() }
    #[wasm_bindgen(getter)]
    pub fn opened_vals_bytes(&self) -> Vec<u8> { self.opened_vals_bytes.clone() }
    #[wasm_bindgen(getter)]
    pub fn wots_pk_bytes(&self) -> Vec<u8> { self.wots_pk_bytes.clone() }
    #[wasm_bindgen(getter)]
    pub fn wots_domain_bytes(&self) -> Vec<u8> { self.wots_domain_bytes.clone() }
    #[wasm_bindgen(getter)]
    pub fn wots_sig_bytes(&self) -> Vec<u8> { self.wots_sig_bytes.clone() }
}

/// Result of standalone Main-Thread cryptographic verification (`verify_batch_proof_independent`).
#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct IndependentVerifyReport {
    pub ok: bool,
    pub ligerito_ok: bool,
    pub wots_ok: bool,
    pub frame_match_ok: bool,
    pub audited_claims: u32,
    pub matched_claims: u32,
    pub verify_ms: f64,
    batch_hash_hex: String,
    ligerito_root_hex: String,
    error_msg: String,
}

#[wasm_bindgen]
impl IndependentVerifyReport {
    #[wasm_bindgen(getter)]
    pub fn batch_hash_hex(&self) -> String { self.batch_hash_hex.clone() }
    #[wasm_bindgen(getter)]
    pub fn ligerito_root_hex(&self) -> String { self.ligerito_root_hex.clone() }
    #[wasm_bindgen(getter)]
    pub fn error_msg(&self) -> String { self.error_msg.clone() }
}

/// Live HVZK Simulator check report comparing a REAL proof against a zero-witness simulated proof.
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

/// Single lazy-allocating Worker Prover facade covering all 4 schemes (`16`, `20`, `20_hvzk`, `24_hvzk`).
/// Allocates `ProverConfig` only for the active scheme (iOS-safe ~3 MB RAM in `16` mode).
#[wasm_bindgen]
pub struct DoomProver {
    prog_hash: [u8; 32],
    wad_hash: [u8; 32],
    cfg16: Option<ProverConfig<BinaryElem32, BinaryElem128>>,
    cfg20: Option<ProverConfig<BinaryElem32, BinaryElem128>>,
    cfg24: Option<ProverConfig<BinaryElem32, BinaryElem128>>,
    #[cfg(feature = "webgpu")]
    gpu: Option<WebGpuProver>,
    wots_slot: u64,
}

#[wasm_bindgen]
impl DoomProver {
    #[wasm_bindgen(constructor)]
    pub fn new(program_hash_hex: &str, wad_hash_hex: &str) -> DoomProver {
        DoomProver {
            prog_hash: parse_hex_32(program_hash_hex),
            wad_hash: parse_hex_32(wad_hash_hex),
            cfg16: None,
            cfg20: None,
            cfg24: None,
            #[cfg(feature = "webgpu")]
            gpu: None,
            wots_slot: 0,
        }
    }

    /// Attempt to initialize a persistent WebGPU prover on the browser's GPU.
    /// Returns `true` if WebGPU is active, or `false` if unavailable (automatic CPU fallback).
    #[cfg(feature = "webgpu")]
    pub async fn init_webgpu(&mut self) -> bool {
        match WebGpuProver::new_async().await {
            Ok(prover) => {
                self.gpu = Some(prover);
                true
            }
            Err(_) => {
                self.gpu = None;
                false
            }
        }
    }

    /// Whether WebGPU proving is currently initialized and active.
    pub fn webgpu_enabled(&self) -> bool {
        #[cfg(feature = "webgpu")]
        {
            self.gpu.is_some()
        }
        #[cfg(not(feature = "webgpu"))]
        {
            false
        }
    }

    /// Active proving backend label (adapter name + backend when WebGPU is active, else `"cpu"`).
    pub fn webgpu_adapter(&self) -> String {
        #[cfg(feature = "webgpu")]
        if let Some(ref gpu) = self.gpu {
            let caps = &gpu.device().capabilities;
            return format!("{} ({})", caps.adapter_name, caps.backend);
        }
        "cpu".to_string()
    }

    /// Pre-warm the RS tables for a specific scheme (`"16"`, `"20"`, `"20_hvzk"`, `"24_hvzk"`).
    pub fn warm(&mut self, mode: &str) {
        match mode {
            "16" => { self.cfg16.get_or_insert_with(Fast16::prover_config); }
            "24_hvzk" => { self.cfg24.get_or_insert_with(Hvzk24::prover_config); }
            _ => { self.cfg20.get_or_insert_with(Fast20::prover_config); }
        }
    }

    /// Polymorphic prover function: `(mode, packed_bytes, meta) -> RawProofBundle`.
    pub fn prove(
        &mut self,
        mode: &str,
        packed_bytes: &[u8],
        batch_num: u32,
        prev_hash_hex: &str,
        frame_count: u32,
        start_frame: u32,
        end_frame: u32,
        batch_gas: f64,
        total_gas: f64,
    ) -> Result<BatchProofBundle, JsValue> {
        let meta = BatchMeta {
            prog_hash: self.prog_hash,
            wad_hash: self.wad_hash,
            prev_hash: parse_hex_32(prev_hash_hex),
            batch_num,
            start_frame: if mode == "16" { end_frame } else { start_frame },
            end_frame,
            frame_count: if mode == "16" { 1 } else { frame_count },
            batch_gas: batch_gas.max(0.0) as u64,
            total_gas: total_gas.max(0.0) as u64,
        };
        match mode {
            "16" => {
                let cfg = self.cfg16.get_or_insert_with(Fast16::prover_config);
                prove_and_sign::<Fast16>(cfg, &mut self.wots_slot, packed_bytes, &meta)
            }
            "20" => {
                let cfg = self.cfg20.get_or_insert_with(Fast20::prover_config);
                prove_and_sign::<Fast20>(cfg, &mut self.wots_slot, packed_bytes, &meta)
            }
            "20_hvzk" => {
                let cfg = self.cfg20.get_or_insert_with(Hvzk20::prover_config);
                prove_and_sign::<Hvzk20>(cfg, &mut self.wots_slot, packed_bytes, &meta)
            }
            "24_hvzk" => {
                let cfg = self.cfg24.get_or_insert_with(Hvzk24::prover_config);
                prove_and_sign::<Hvzk24>(cfg, &mut self.wots_slot, packed_bytes, &meta)
            }
            other => Err(JsValue::from_str(&format!("unknown scheme: {other}"))),
        }
    }

    /// Async WebGPU-accelerated prover with automatic CPU fallback when WebGPU is unavailable
    /// or a scheme exceeds the browser adapter's buffer/binding limits.
    #[cfg(feature = "webgpu")]
    pub async fn prove_async(
        &mut self,
        mode: &str,
        packed_bytes: &[u8],
        batch_num: u32,
        prev_hash_hex: &str,
        frame_count: u32,
        start_frame: u32,
        end_frame: u32,
        batch_gas: f64,
        total_gas: f64,
    ) -> Result<BatchProofBundle, JsValue> {
        let meta = BatchMeta {
            prog_hash: self.prog_hash,
            wad_hash: self.wad_hash,
            prev_hash: parse_hex_32(prev_hash_hex),
            batch_num,
            start_frame: if mode == "16" { end_frame } else { start_frame },
            end_frame,
            frame_count: if mode == "16" { 1 } else { frame_count },
            batch_gas: batch_gas.max(0.0) as u64,
            total_gas: total_gas.max(0.0) as u64,
        };
        let gpu = self.gpu.as_ref();
        match mode {
            "16" => {
                let cfg = self.cfg16.get_or_insert_with(Fast16::prover_config);
                prove_and_sign_webgpu_or_cpu::<Fast16>(
                    gpu, mode, cfg, &mut self.wots_slot, packed_bytes, &meta,
                )
                .await
            }
            "20" => {
                let cfg = self.cfg20.get_or_insert_with(Fast20::prover_config);
                prove_and_sign_webgpu_or_cpu::<Fast20>(
                    gpu, mode, cfg, &mut self.wots_slot, packed_bytes, &meta,
                )
                .await
            }
            "20_hvzk" => {
                let cfg = self.cfg20.get_or_insert_with(Hvzk20::prover_config);
                prove_and_sign_webgpu_or_cpu::<Hvzk20>(
                    gpu, mode, cfg, &mut self.wots_slot, packed_bytes, &meta,
                )
                .await
            }
            "24_hvzk" => {
                let cfg = self.cfg24.get_or_insert_with(Hvzk24::prover_config);
                prove_and_sign_webgpu_or_cpu::<Hvzk24>(
                    gpu, mode, cfg, &mut self.wots_slot, packed_bytes, &meta,
                )
                .await
            }
            other => Err(JsValue::from_str(&format!("unknown scheme: {other}"))),
        }
    }

    /// Run real HVZK proof vs zero-witness `simulate_zk_with_evaluations`.
    pub fn simulate_hvzk(
        &mut self,
        mode: &str,
        packed_bytes: &[u8],
        frame_count: u32,
        start_frame: u32,
        end_frame: u32,
        batch_gas: f64,
        total_gas: f64,
    ) -> Result<ZkSimReport, JsValue> {
        let meta = BatchMeta {
            prog_hash: self.prog_hash,
            wad_hash: self.wad_hash,
            prev_hash: [0u8; 32],
            batch_num: 0,
            start_frame,
            end_frame,
            frame_count: if mode == "16" { 1 } else { frame_count },
            batch_gas: batch_gas.max(0.0) as u64,
            total_gas: total_gas.max(0.0) as u64,
        };
        if mode == "16" {
            let cfg = self.cfg16.get_or_insert_with(Fast16::prover_config);
            run_hvzk_sim_check(cfg, &Fast16::verifier_config(), 3, &meta, packed_bytes, 16)
        } else {
            let cfg = self.cfg20.get_or_insert_with(Hvzk20::prover_config);
            run_hvzk_sim_check(cfg, &Hvzk20::verifier_config(), 1, &meta, packed_bytes, 20)
        }
    }
}

fn dispatch_verify(
    mode: &str,
    meta: &BatchMeta,
    expected_packed: Option<&[u8]>,
    claimed_batch_hash: Option<[u8; 32]>,
    proof_bytes: &[u8],
    opened_vals_bytes: &[u8],
    wots_pk_bytes: &[u8],
    wots_domain_bytes: &[u8],
    wots_sig_bytes: &[u8],
) -> IndependentVerifyReport {
    match mode {
        "16" => verify_scheme::<Fast16>(
            meta, expected_packed, claimed_batch_hash, proof_bytes, opened_vals_bytes,
            wots_pk_bytes, wots_domain_bytes, wots_sig_bytes,
        ),
        "20" => verify_scheme::<Fast20>(
            meta, expected_packed, claimed_batch_hash, proof_bytes, opened_vals_bytes,
            wots_pk_bytes, wots_domain_bytes, wots_sig_bytes,
        ),
        "20_hvzk" => verify_scheme::<Hvzk20>(
            meta, expected_packed, claimed_batch_hash, proof_bytes, opened_vals_bytes,
            wots_pk_bytes, wots_domain_bytes, wots_sig_bytes,
        ),
        "24_hvzk" => verify_scheme::<Hvzk24>(
            meta, expected_packed, claimed_batch_hash, proof_bytes, opened_vals_bytes,
            wots_pk_bytes, wots_domain_bytes, wots_sig_bytes,
        ),
        _ => IndependentVerifyReport {
            ok: false,
            ligerito_ok: false,
            wots_ok: false,
            frame_match_ok: false,
            audited_claims: 0,
            matched_claims: 0,
            verify_ms: 0.0,
            batch_hash_hex: String::new(),
            ligerito_root_hex: String::new(),
            error_msg: format!("unknown scheme: {mode}"),
        },
    }
}

/// Standalone, zero-trust Main-Thread cryptographic verifier against live rendered DOOM frames.
#[wasm_bindgen]
pub fn verify_batch_proof_independent(
    mode: &str,
    program_hash_hex: &str,
    wad_hash_hex: &str,
    batch_num: u32,
    start_frame: u32,
    end_frame: u32,
    frame_count: u32,
    batch_gas: f64,
    total_gas: f64,
    prev_hash_hex: &str,
    expected_packed_bytes: &[u8],
    proof_bytes: &[u8],
    opened_vals_bytes: &[u8],
    wots_pk_bytes: &[u8],
    wots_domain_bytes: &[u8],
    wots_sig_bytes: &[u8],
) -> IndependentVerifyReport {
    let meta = BatchMeta {
        prog_hash: parse_hex_32(program_hash_hex),
        wad_hash: parse_hex_32(wad_hash_hex),
        prev_hash: parse_hex_32(prev_hash_hex),
        batch_num,
        start_frame: if mode == "16" { end_frame } else { start_frame },
        end_frame,
        frame_count: if mode == "16" { 1 } else { frame_count },
        batch_gas: batch_gas.max(0.0) as u64,
        total_gas: total_gas.max(0.0) as u64,
    };
    dispatch_verify(
        mode, &meta, Some(expected_packed_bytes), None, proof_bytes, opened_vals_bytes,
        wots_pk_bytes, wots_domain_bytes, wots_sig_bytes,
    )
}

/// Offline verifier for exported `.zkproof.json` files (verifies Ligerito PCS + statement + 272 B WOTS+C
/// without needing the 4–16 MB raw pixel buffer).
#[wasm_bindgen]
pub fn verify_proof_bundle_standalone(
    mode: &str,
    program_hash_hex: &str,
    wad_hash_hex: &str,
    batch_num: u32,
    start_frame: u32,
    end_frame: u32,
    frame_count: u32,
    batch_gas: f64,
    total_gas: f64,
    prev_hash_hex: &str,
    batch_hash_hex: &str,
    proof_bytes: &[u8],
    opened_vals_bytes: &[u8],
    wots_pk_bytes: &[u8],
    wots_domain_bytes: &[u8],
    wots_sig_bytes: &[u8],
) -> IndependentVerifyReport {
    let meta = BatchMeta {
        prog_hash: parse_hex_32(program_hash_hex),
        wad_hash: parse_hex_32(wad_hash_hex),
        prev_hash: parse_hex_32(prev_hash_hex),
        batch_num,
        start_frame: if mode == "16" { end_frame } else { start_frame },
        end_frame,
        frame_count: if mode == "16" { 1 } else { frame_count },
        batch_gas: batch_gas.max(0.0) as u64,
        total_gas: total_gas.max(0.0) as u64,
    };
    dispatch_verify(
        mode, &meta, None, Some(parse_hex_32(batch_hash_hex)), proof_bytes, opened_vals_bytes,
        wots_pk_bytes, wots_domain_bytes, wots_sig_bytes,
    )
}
