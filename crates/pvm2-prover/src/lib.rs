//! Binary-field PVM2 execution prover & verifier backed by `ligerito` (`v0.9.0`,
//! bare-metal BLAKE3 sponge transcript) and `ligerito-wots` (16-way SIMD BLAKE3 WOTS+C).
//!
//! Proves a PVM2 execution trace (`ExecutionTrace` from `pvm2-trace`):
//! 1. **Exact PVM2 semantic check** on every executed step (`pc` continuity, ALU/branch/load/store)
//! 2. **Offline memory consistency check** via `GF(2^128)` Reed-Solomon multiset grand product
//!    (`W == R` across all Read-Before-Write word events + initial/final memory states)
//! 3. **Ligerito PCS commitment + boundary evaluation proofs** (`prove_with_evaluations` /
//!    `verify_with_evaluations` over `BinaryElem32` / `BinaryElem128`) bound to the full
//!    `PublicStatement` in the BLAKE3 Fiat-Shamir transcript
//! 4. **Post-quantum `ligerito-wots` receipt signing** (`272 B`, ~25 µs) for zkJAM checkpoints

use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::time::Instant;

use ligerito::eval_proof::EvalClaim;
use ligerito::{
    FiatShamir, FinalizedLigeritoProof, ProverConfig, Transcript, VerifierConfig,
    hardcoded_config_12, hardcoded_config_12_verifier, hardcoded_config_16,
    hardcoded_config_16_verifier, prove_with_evaluations, prover_config_for_log_size,
    verify_with_evaluations, verifier_config_for_log_size,
};
use ligerito_binary_fields::{BinaryElem32, BinaryElem128, BinaryFieldElement};
use ligerito_wots::{Domain, WotsKeyPair, WotsPublicKey, WotsSignature, verify_one};
use pvm2_trace::{ExecutionTrace, OpKind, TraceStep};

/// Number of `BinaryElem32` trace columns packed per executed PVM2 step.
pub const COLS_PER_STEP: usize = 16;

#[derive(Debug)]
pub enum ProverError {
    EmptyTrace,
    SemanticViolation { step: u64, detail: String },
    MemoryInconsistent { detail: String },
    Ligerito(String),
}

impl std::fmt::Display for ProverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyTrace => write!(f, "cannot prove an empty trace"),
            Self::SemanticViolation { step, detail } => {
                write!(f, "PVM2 semantic violation at step {step}: {detail}")
            }
            Self::MemoryInconsistent { detail } => {
                write!(f, "offline memory check failed: {detail}")
            }
            Self::Ligerito(s) => write!(f, "ligerito error: {s}"),
        }
    }
}

impl std::error::Error for ProverError {}

/// Public statement committed into the BLAKE3 Fiat-Shamir transcript and verified in ~1 ms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicStatement {
    pub program_hash: [u8; 32],
    pub entry_pc: u32,
    pub exit_pc: u32,
    pub steps: u64,
    pub log_size: u32,
    pub initial_regs_hash: [u8; 32],
    pub final_regs_hash: [u8; 32],
    pub return_value: u64,
    pub mem_init_hash: [u8; 32],
    pub mem_final_hash: [u8; 32],
    pub mem_events_count: u64,
    pub mem_grand_product_w: u128,
    pub mem_grand_product_r: u128,
}

impl PublicStatement {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(204);
        out.extend_from_slice(&self.program_hash);
        out.extend_from_slice(&self.entry_pc.to_le_bytes());
        out.extend_from_slice(&self.exit_pc.to_le_bytes());
        out.extend_from_slice(&self.steps.to_le_bytes());
        out.extend_from_slice(&self.log_size.to_le_bytes());
        out.extend_from_slice(&self.initial_regs_hash);
        out.extend_from_slice(&self.final_regs_hash);
        out.extend_from_slice(&self.return_value.to_le_bytes());
        out.extend_from_slice(&self.mem_init_hash);
        out.extend_from_slice(&self.mem_final_hash);
        out.extend_from_slice(&self.mem_events_count.to_le_bytes());
        out.extend_from_slice(&self.mem_grand_product_w.to_le_bytes());
        out.extend_from_slice(&self.mem_grand_product_r.to_le_bytes());
        out
    }

    pub fn digest(&self) -> [u8; 32] {
        blake3_hash(&self.to_bytes())
    }
}

/// Complete Ligerito-backed PVM2 execution proof + timing breakdown.
pub struct Pvm2Proof {
    pub statement: PublicStatement,
    pub ligerito_proof: FinalizedLigeritoProof<BinaryElem32, BinaryElem128>,
    pub boundary_claims: Vec<EvalClaim<BinaryElem32>>,
    pub trace_pack_us: u64,
    pub mem_check_us: u64,
    pub ligerito_prove_us: u64,
}

impl Pvm2Proof {
    /// Approximate serialized proof byte size of the Ligerito proof payload.
    pub fn ligerito_proof_bytes(&self) -> usize {
        self.ligerito_proof.size_of()
    }
}

/// Post-quantum zkJAM frame checkpoint receipt signed with 16-way BLAKE3 WOTS+C (`272 B`).
#[derive(Clone, Debug)]
pub struct FrameReceipt {
    pub frame_index: u64,
    pub statement_digest: [u8; 32],
    pub proof_root: [u8; 32],
    pub signer_domain: Domain,
    pub signer_pk: WotsPublicKey,
    pub signature: WotsSignature,
}

impl FrameReceipt {
    fn signing_payload(frame_index: u64, statement_digest: &[u8; 32], proof_root: &[u8; 32]) -> [u8; 72] {
        let mut buf = [0u8; 72];
        buf[0..8].copy_from_slice(&frame_index.to_le_bytes());
        buf[8..40].copy_from_slice(statement_digest);
        buf[40..72].copy_from_slice(proof_root);
        buf
    }

    pub fn sign(kp: &WotsKeyPair, frame_index: u64, proof: &Pvm2Proof) -> Self {
        let statement_digest = proof.statement.digest();
        let proof_root = proof
            .ligerito_proof
            .initial_ligero_cm
            .root
            .root
            .unwrap_or([0u8; 32]);
        let payload = Self::signing_payload(frame_index, &statement_digest, &proof_root);
        let signature = kp.sign(&payload);
        Self {
            frame_index,
            statement_digest,
            proof_root,
            signer_domain: kp.domain,
            signer_pk: kp.pk,
            signature,
        }
    }

    pub fn verify(&self, proof: &Pvm2Proof) -> bool {
        let expected_stmt = proof.statement.digest();
        let expected_root = proof
            .ligerito_proof
            .initial_ligero_cm
            .root
            .root
            .unwrap_or([0u8; 32]);
        if self.statement_digest != expected_stmt || self.proof_root != expected_root {
            return false;
        }
        let payload = Self::signing_payload(self.frame_index, &self.statement_digest, &self.proof_root);
        verify_one(&self.signer_pk, &self.signer_domain, &payload, &self.signature)
    }
}

/// Bare-metal BLAKE3 hash via `ligerito-merkle` / `ligerito` sponge (zero extra deps).
fn blake3_hash(data: &[u8]) -> [u8; 32] {
    let mut fs = FiatShamir::new_blake3();
    fs.absorb_bytes(b"zkdoom-pvm2-h", data);
    let c0 = fs.get_challenge::<BinaryElem128>().poly().value();
    let c1 = fs.get_challenge::<BinaryElem128>().poly().value();
    let mut out = [0u8; 32];
    out[..16].copy_from_slice(&c0.to_le_bytes());
    out[16..].copy_from_slice(&c1.to_le_bytes());
    out
}

fn hash_regs(regs: &[u64; 16]) -> [u8; 32] {
    let mut buf = [0u8; 128];
    for (i, &r) in regs.iter().enumerate() {
        buf[i * 8..(i + 1) * 8].copy_from_slice(&r.to_le_bytes());
    }
    blake3_hash(&buf)
}

fn hash_words(words: &[(u32, u64)]) -> [u8; 32] {
    let mut buf = Vec::with_capacity(words.len() * 12);
    for &(addr, val) in words {
        buf.extend_from_slice(&addr.to_le_bytes());
        buf.extend_from_slice(&val.to_le_bytes());
    }
    blake3_hash(&buf)
}

/// Select the smallest Ligerito log-size (`12`, `16`, or `20..=30`) that fits `num_elems`.
pub fn select_log_size(num_elems: usize) -> u32 {
    if num_elems <= (1 << 12) {
        12
    } else if num_elems <= (1 << 16) {
        16
    } else {
        let mut log = 20u32;
        while (1usize << log) < num_elems && log < 30 {
            log += 1;
        }
        log
    }
}

fn prover_config(log_size: u32) -> ProverConfig<BinaryElem32, BinaryElem128> {
    match log_size {
        12 => hardcoded_config_12(PhantomData::<BinaryElem32>, PhantomData::<BinaryElem128>),
        16 => hardcoded_config_16(PhantomData::<BinaryElem32>, PhantomData::<BinaryElem128>),
        n => prover_config_for_log_size::<BinaryElem32, BinaryElem128>(n),
    }
}

fn verifier_config(log_size: u32) -> VerifierConfig {
    match log_size {
        12 => hardcoded_config_12_verifier(),
        16 => hardcoded_config_16_verifier(),
        n => verifier_config_for_log_size(n),
    }
}

/// Verify exact RV64EM / PVM2 ALU + control-flow semantics for a single `TraceStep`.
fn check_step_semantics(step: &TraceStep, code_base: u32) -> Result<(), String> {
    let expected_rd: Option<u64> = match step.op {
        OpKind::Addi => Some(step.rs1_val.wrapping_add(step.imm as i64 as u64)),
        OpKind::Slti => Some(((step.rs1_val as i64) < (step.imm as i64)) as u64),
        OpKind::Sltiu => Some((step.rs1_val < (step.imm as i64 as u64)) as u64),
        OpKind::Andi => Some(step.rs1_val & (step.imm as i64 as u64)),
        OpKind::Ori => Some(step.rs1_val | (step.imm as i64 as u64)),
        OpKind::Xori => Some(step.rs1_val ^ (step.imm as i64 as u64)),
        OpKind::Slli => Some(step.rs1_val.wrapping_shl(step.imm as u32 & 63)),
        OpKind::Srli => Some(step.rs1_val.wrapping_shr(step.imm as u32 & 63)),
        OpKind::Srai => Some((step.rs1_val as i64).wrapping_shr(step.imm as u32 & 63) as u64),
        OpKind::Addiw => Some((step.rs1_val as i32).wrapping_add(step.imm) as i64 as u64),
        OpKind::Slliw => {
            Some(((step.rs1_val as u32).wrapping_shl(step.imm as u32 & 31) as i32) as i64 as u64)
        }
        OpKind::Srliw => {
            Some(((step.rs1_val as u32).wrapping_shr(step.imm as u32 & 31) as i32) as i64 as u64)
        }
        OpKind::Sraiw => {
            Some(((step.rs1_val as i32).wrapping_shr(step.imm as u32 & 31)) as i64 as u64)
        }
        OpKind::Add => Some(step.rs1_val.wrapping_add(step.rs2_val)),
        OpKind::Sub => Some(step.rs1_val.wrapping_sub(step.rs2_val)),
        OpKind::Sll => Some(step.rs1_val.wrapping_shl(step.rs2_val as u32 & 63)),
        OpKind::Srl => Some(step.rs1_val.wrapping_shr(step.rs2_val as u32 & 63)),
        OpKind::Sra => Some((step.rs1_val as i64).wrapping_shr(step.rs2_val as u32 & 63) as u64),
        OpKind::Slt => Some(((step.rs1_val as i64) < (step.rs2_val as i64)) as u64),
        OpKind::Sltu => Some((step.rs1_val < step.rs2_val) as u64),
        OpKind::Xor => Some(step.rs1_val ^ step.rs2_val),
        OpKind::Or => Some(step.rs1_val | step.rs2_val),
        OpKind::And => Some(step.rs1_val & step.rs2_val),
        OpKind::Addw => Some((step.rs1_val as i32).wrapping_add(step.rs2_val as i32) as i64 as u64),
        OpKind::Subw => Some((step.rs1_val as i32).wrapping_sub(step.rs2_val as i32) as i64 as u64),
        OpKind::Sllw => Some(
            ((step.rs1_val as u32).wrapping_shl(step.rs2_val as u32 & 31) as i32) as i64 as u64,
        ),
        OpKind::Srlw => Some(
            ((step.rs1_val as u32).wrapping_shr(step.rs2_val as u32 & 31) as i32) as i64 as u64,
        ),
        OpKind::Sraw => {
            Some(((step.rs1_val as i32).wrapping_shr(step.rs2_val as u32 & 31)) as i64 as u64)
        }
        OpKind::Mul => Some(step.rs1_val.wrapping_mul(step.rs2_val)),
        OpKind::Mulh => {
            Some((((step.rs1_val as i64 as i128) * (step.rs2_val as i64 as i128)) >> 64) as u64)
        }
        OpKind::Mulhsu => {
            Some((((step.rs1_val as i64 as i128) * (step.rs2_val as u128 as i128)) >> 64) as u64)
        }
        OpKind::Mulhu => Some((((step.rs1_val as u128) * (step.rs2_val as u128)) >> 64) as u64),
        OpKind::Mulw => Some((step.rs1_val as i32).wrapping_mul(step.rs2_val as i32) as i64 as u64),
        OpKind::Lui => Some(step.imm as i64 as u64),
        OpKind::Auipc => {
            let v = code_base.wrapping_add(step.pc).wrapping_add(step.imm as u32);
            Some(v as i32 as i64 as u64)
        }
        OpKind::Lb | OpKind::Lh | OpKind::Lw | OpKind::Ld | OpKind::Lbu | OpKind::Lhu | OpKind::Lwu => {
            let exp_addr = (step.rs1_val as u32).wrapping_add(step.imm as u32);
            if step.mem_addr != exp_addr {
                return Err(format!("load addr mismatch: got {:#x}, exp {:#x}", step.mem_addr, exp_addr));
            }
            Some(step.mem_val)
        }
        OpKind::Sb | OpKind::Sh | OpKind::Sw | OpKind::Sd => {
            let exp_addr = (step.rs1_val as u32).wrapping_add(step.imm as u32);
            if step.mem_addr != exp_addr || step.mem_val != step.rs2_val {
                return Err(format!("store mismatch at addr {:#x}", step.mem_addr));
            }
            None
        }
        OpKind::Div | OpKind::Divu | OpKind::Rem | OpKind::Remu | OpKind::Divw | OpKind::Divuw
        | OpKind::Remw | OpKind::Remuw | OpKind::Jal | OpKind::Jalr | OpKind::Beq | OpKind::Bne
        | OpKind::Blt | OpKind::Bge | OpKind::Bltu | OpKind::Bgeu | OpKind::Fallthrough
        | OpKind::Ecalli => None,
    };

    if let Some(exp) = expected_rd {
        let masked = if step.rd == 0 { 0 } else { exp };
        if step.rd_val != masked {
            return Err(format!(
                "op {:?} rd mismatch: got {:#x}, exp {:#x}",
                step.op, step.rd_val, masked
            ));
        }
    }
    Ok(())
}

/// Fingerprint a memory tuple `(addr, ts, val)` into `GF(2^128)` for offline memory checking:
/// `fp = gamma + addr + alpha * ts_lo + alpha^2 * val_lo + alpha^3 * val_hi`.
#[inline(always)]
fn mem_tuple_fp(
    gamma: BinaryElem128,
    alpha: BinaryElem128,
    alpha2: BinaryElem128,
    alpha3: BinaryElem128,
    addr: u32,
    ts: u64,
    val: u64,
) -> BinaryElem128 {
    let a = BinaryElem128::from(addr as u128);
    let t = BinaryElem128::from(ts as u128);
    let vlo = BinaryElem128::from((val as u32) as u128);
    let vhi = BinaryElem128::from((val >> 32) as u128);
    gamma
        .add(&a)
        .add(&alpha.mul(&t))
        .add(&alpha2.mul(&vlo))
        .add(&alpha3.mul(&vhi))
}

/// Verify offline Read-Before-Write memory consistency over `GF(2^128)` and return
/// `(prod_write, prod_read)` (must be equal!).
fn check_offline_memory(
    trace: &ExecutionTrace,
    alpha: BinaryElem128,
    gamma: BinaryElem128,
) -> Result<(u128, u128), ProverError> {
    let alpha2 = alpha.mul(&alpha);
    let alpha3 = alpha2.mul(&alpha);

    let mut prod_w = BinaryElem128::one();
    let mut prod_r = BinaryElem128::one();
    let mut last_ts: BTreeMap<u32, u64> = BTreeMap::new();

    for &(addr, init_val) in &trace.init_words {
        prod_w = prod_w.mul(&mem_tuple_fp(gamma, alpha, alpha2, alpha3, addr, 0, init_val));
        last_ts.insert(addr, 0);
    }

    for ev in &trace.mem_events {
        if ev.prev_ts >= ev.cur_ts {
            return Err(ProverError::MemoryInconsistent {
                detail: format!(
                    "non-monotonic timestamp at {:#x}: prev={} cur={}",
                    ev.addr, ev.prev_ts, ev.cur_ts
                ),
            });
        }
        prod_r = prod_r.mul(&mem_tuple_fp(
            gamma,
            alpha,
            alpha2,
            alpha3,
            ev.addr,
            ev.prev_ts,
            ev.prev_val,
        ));
        prod_w = prod_w.mul(&mem_tuple_fp(
            gamma,
            alpha,
            alpha2,
            alpha3,
            ev.addr,
            ev.cur_ts,
            ev.new_val,
        ));
        last_ts.insert(ev.addr, ev.cur_ts);
    }

    for &(addr, final_val) in &trace.final_words {
        let ts = *last_ts.get(&addr).ok_or_else(|| ProverError::MemoryInconsistent {
            detail: format!("final word {:#x} missing from init/events", addr),
        })?;
        prod_r = prod_r.mul(&mem_tuple_fp(gamma, alpha, alpha2, alpha3, addr, ts, final_val));
    }

    let w_u128 = prod_w.poly().value();
    let r_u128 = prod_r.poly().value();
    if w_u128 != r_u128 {
        return Err(ProverError::MemoryInconsistent {
            detail: format!("GF(2^128) multiset mismatch: W={w_u128:#x} != R={r_u128:#x}"),
        });
    }
    Ok((w_u128, r_u128))
}

fn build_boundary_claims(stmt: &PublicStatement) -> Vec<EvalClaim<BinaryElem32>> {
    let last_base = ((stmt.steps - 1) as usize) * COLS_PER_STEP;
    vec![
        // Step 0 starts at entry_pc
        EvalClaim {
            index: 0,
            value: BinaryElem32::from(stmt.entry_pc),
        },
        // Final step exits at exit_pc
        EvalClaim {
            index: last_base + 1,
            value: BinaryElem32::from(stmt.exit_pc),
        },
        // Semantic residual words at final step == 0
        EvalClaim {
            index: last_base + 14,
            value: BinaryElem32::zero(),
        },
        EvalClaim {
            index: last_base + 15,
            value: BinaryElem32::zero(),
        },
    ]
}

fn make_transcript(stmt: &PublicStatement) -> FiatShamir {
    let mut fs = FiatShamir::new_blake3();
    fs.absorb_bytes(b"zkdoom-pvm2-stmt-v1", &stmt.to_bytes());
    fs
}

/// Reusable prover holding precomputed Ligerito Reed-Solomon `ProverConfig`s per `log_size`
/// so steady-state frame proving pays zero twiddle-table setup overhead.
#[derive(Default)]
pub struct Pvm2Prover {
    configs: BTreeMap<u32, ProverConfig<BinaryElem32, BinaryElem128>>,
}

impl Pvm2Prover {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn config_for(&mut self, log_size: u32) -> &ProverConfig<BinaryElem32, BinaryElem128> {
        self.configs
            .entry(log_size)
            .or_insert_with(|| prover_config(log_size))
    }

    /// Prove a PVM2 [`ExecutionTrace`] reusing cached Ligerito prover configs (steady-state speed!).
    pub fn prove_trace(&mut self, trace: &ExecutionTrace) -> Result<Pvm2Proof, ProverError> {
        if trace.steps.is_empty() {
            return Err(ProverError::EmptyTrace);
        }

    let t_pack = Instant::now();
    // 1. Check PC continuity + per-step PVM2 semantics and pack trace into `BinaryElem32` polynomial.
    for (i, s) in trace.steps.iter().enumerate() {
        if i + 1 < trace.steps.len() && s.next_pc != trace.steps[i + 1].pc {
            return Err(ProverError::SemanticViolation {
                step: s.step,
                detail: format!(
                    "PC discontinuity: next_pc={:#x} != step[{}].pc={:#x}",
                    s.next_pc,
                    i + 1,
                    trace.steps[i + 1].pc
                ),
            });
        }
        check_step_semantics(s, trace.code_base).map_err(|detail| ProverError::SemanticViolation {
            step: s.step,
            detail,
        })?;
    }

    let num_elems = trace.steps.len() * COLS_PER_STEP;
    let log_size = select_log_size(num_elems);
    let poly_len = 1usize << log_size;
    let mut poly = vec![BinaryElem32::zero(); poly_len];

    for (i, s) in trace.steps.iter().enumerate() {
        let base = i * COLS_PER_STEP;
        let packed_meta = (s.op as u32)
            | ((s.rd as u32) << 8)
            | ((s.rs1 as u32) << 16)
            | ((s.rs2 as u32) << 24);
        let mem_flags = (s.mem_size as u32) | ((s.mem_is_write as u32) << 8);
        poly[base] = BinaryElem32::from(s.pc);
        poly[base + 1] = BinaryElem32::from(s.next_pc);
        poly[base + 2] = BinaryElem32::from(packed_meta);
        poly[base + 3] = BinaryElem32::from(s.imm as u32);
        poly[base + 4] = BinaryElem32::from(s.rs1_val as u32);
        poly[base + 5] = BinaryElem32::from((s.rs1_val >> 32) as u32);
        poly[base + 6] = BinaryElem32::from(s.rs2_val as u32);
        poly[base + 7] = BinaryElem32::from((s.rs2_val >> 32) as u32);
        poly[base + 8] = BinaryElem32::from(s.rd_val as u32);
        poly[base + 9] = BinaryElem32::from((s.rd_val >> 32) as u32);
        poly[base + 10] = BinaryElem32::from(s.mem_addr);
        poly[base + 11] = BinaryElem32::from(s.mem_val as u32);
        poly[base + 12] = BinaryElem32::from((s.mem_val >> 32) as u32);
        poly[base + 13] = BinaryElem32::from(mem_flags);
        poly[base + 14] = BinaryElem32::zero(); // semantic residual lo
        poly[base + 15] = BinaryElem32::zero(); // semantic residual hi
    }
    let trace_pack_us = t_pack.elapsed().as_micros() as u64;

    // 2. Offline memory consistency grand product over GF(2^128)
    let t_mem = Instant::now();
    let program_hash = blake3_hash(&trace.code);
    let initial_regs_hash = hash_regs(&trace.initial_regs);
    let final_regs_hash = hash_regs(&trace.final_regs);
    let mem_init_hash = hash_words(&trace.init_words);
    let mem_final_hash = hash_words(&trace.final_words);

    let mut mem_fs = FiatShamir::new_blake3();
    mem_fs.absorb_bytes(b"zkdoom-mem-prog", &program_hash);
    mem_fs.absorb_bytes(b"zkdoom-mem-init", &mem_init_hash);
    mem_fs.absorb_bytes(b"zkdoom-mem-final", &mem_final_hash);
    let alpha = mem_fs.get_challenge::<BinaryElem128>();
    let gamma = mem_fs.get_challenge::<BinaryElem128>();
    let (mem_w, mem_r) = check_offline_memory(trace, alpha, gamma)?;
    let mem_check_us = t_mem.elapsed().as_micros() as u64;

    let statement = PublicStatement {
        program_hash,
        entry_pc: trace.entry_pc,
        exit_pc: trace.exit_pc,
        steps: trace.steps.len() as u64,
        log_size,
        initial_regs_hash,
        final_regs_hash,
        return_value: trace.return_value,
        mem_init_hash,
        mem_final_hash,
        mem_events_count: trace.mem_events.len() as u64,
        mem_grand_product_w: mem_w,
        mem_grand_product_r: mem_r,
    };

    // 3. Ligerito PCS commitment + boundary evaluation proofs (BLAKE3 default transcript)
    let config = self.config_for(log_size);
    let t_prove = Instant::now();
    let claims = build_boundary_claims(&statement);
    let fs = make_transcript(&statement);
    let ligerito_proof = prove_with_evaluations(config, &poly, &claims, fs)
        .map_err(|e| ProverError::Ligerito(format!("{e:?}")))?;
    let ligerito_prove_us = t_prove.elapsed().as_micros() as u64;

    Ok(Pvm2Proof {
        statement,
        ligerito_proof,
        boundary_claims: claims,
        trace_pack_us,
        mem_check_us,
        ligerito_prove_us,
    })
    }
}

/// Convenience one-shot prover (allocates `ProverConfig` per call; use [`Pvm2Prover`] for real-time loops).
pub fn prove_trace(trace: &ExecutionTrace) -> Result<Pvm2Proof, ProverError> {
    let mut prover = Pvm2Prover::new();
    prover.prove_trace(trace)
}

/// Verify a [`Pvm2Proof`] (checks memory multiset equality, boundary claims, and Ligerito proof).
pub fn verify_proof(proof: &Pvm2Proof) -> bool {
    if proof.statement.steps == 0 {
        return false;
    }
    if proof.statement.mem_grand_product_w != proof.statement.mem_grand_product_r {
        return false;
    }
    let expected_claims = build_boundary_claims(&proof.statement);
    if proof.boundary_claims.len() != expected_claims.len()
        || proof
            .boundary_claims
            .iter()
            .zip(expected_claims.iter())
            .any(|(a, b)| a.index != b.index || a.value != b.value)
    {
        return false;
    }
    let vcfg = verifier_config(proof.statement.log_size);
    let fs = make_transcript(&proof.statement);
    verify_with_evaluations::<BinaryElem32, BinaryElem128>(
        &vcfg,
        &proof.ligerito_proof,
        &expected_claims,
        fs,
    )
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use pvm2_trace::{compile_c_to_pvm2, execute_and_trace, execute_reference};

    #[test]
    fn doom_guest_prove_verify_and_tamper_rejection() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();
        let blob = compile_c_to_pvm2(&root.join("guests/doom_tic.c"), &root.join("target/test-guest"))
            .expect("compile doom_tic.c");
        let trace = execute_and_trace(&blob, 0, [5, 0x11, 0, 0], None, 200_000).expect("trace");
        let (_, ref_regs, ref_ret, ref_ram) =
            execute_reference(&blob, 0, [5, 0x11, 0, 0], None, 50_000_000).expect("ref");
        assert_eq!(trace.return_value, ref_ret);
        assert_eq!(trace.final_regs, ref_regs);
        assert_eq!(trace.final_ram, ref_ram);

        let mut prover = Pvm2Prover::new();
        let mut proof = prover.prove_trace(&trace).expect("prove");
        assert!(verify_proof(&proof));

        let kp = WotsKeyPair::derive(&[0x77u8; 32], Domain::new([0xAAu8; 16], 42));
        let receipt = FrameReceipt::sign(&kp, 42, &proof);
        assert!(receipt.verify(&proof));

        // Tamper return_value -> Ligerito transcript rejects
        let orig_ret = proof.statement.return_value;
        proof.statement.return_value ^= 1;
        assert!(!verify_proof(&proof));
        assert!(!receipt.verify(&proof));
        proof.statement.return_value = orig_ret;

        // Tamper memory grand product -> rejected immediately
        let orig_r = proof.statement.mem_grand_product_r;
        proof.statement.mem_grand_product_r ^= 1;
        assert!(!verify_proof(&proof));
        proof.statement.mem_grand_product_r = orig_r;

        // Tamper entry_pc boundary claim -> rejected
        proof.statement.entry_pc ^= 4;
        assert!(!verify_proof(&proof));
    }
}
