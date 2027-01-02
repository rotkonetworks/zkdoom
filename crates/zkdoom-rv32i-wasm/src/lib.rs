//! Browser WASM & native host for running pure RV32I DOOM guests on `ligerito-vm`.
//!
//! Zero WASM is ever proved: both guests (`doom_rv32i.elf` and `doom_logic_rv32i.elf`)
//! are pure little-endian RV32IM ELF32 binaries decoded by `ligerito-vm`.
//! - `LigeritoVmDoom`: runs real 1993 DOOM (`doomgeneric` + `doom1.wad`) on `FastMachine`
//!   using exact RV32IM opcode semantics and `Instr::gas_cost()` accounting.
//! - `LigeritoVmLogicProver`: runs one stateful DOOM game-logic tic (`doom_logic_rv32i.elf`)
//!   and produces + verifies a full sound BitZ-native packed RV32IM proof
//!   (`prove_vm_bitz` + `verify_vm_bitz`).

use ligerito_vm::{
    prove_vm_bitz_with_rate, simulate, AdmissionPolicy, BitzVmProof, FastMachine, Program,
    Statement, VmError,
};
use ligerito_vm::verify_vm_bitz;
#[cfg(feature = "webgpu")]
use ligerito_vm::{prove_vm_bitz_with_rate_webgpu_async, WebGpuBitzPcs};
#[cfg(feature = "webgpu-native")]
use ligerito_vm::{prove_vm_bitz_with_rate_webgpu, WebGpuBitzPcs as NativeWebGpuBitzPcs};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[cfg(all(target_arch = "wasm32", feature = "wasm-parallel"))]
pub use wasm_bindgen_rayon::init_thread_pool;

const RAM_BASE: u32 = 0x0010_0000;
const FB_W: usize = 320;
const FB_H: usize = 200;
const FB_LEN: usize = FB_W * FB_H;
const DEFAULT_MAX_DATA_MEMSZ: usize = 32 * 1024 * 1024;
const INIT_MAX_CYCLES: u64 = 2_000_000_000;
const TIC_MAX_CYCLES: u64 = 500_000_000;
const LOGIC_STACK_WORDS: usize = 32; // 128 bytes of stack headroom for doom_step_logic
const LOGIC_MAX_CYCLES: usize = 65_536;

#[inline]
fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64() * 1000.0)
            .unwrap_or(0.0)
    }
}

#[inline]
fn align_up(v: usize, align: usize) -> usize {
    (v + align - 1) & !(align - 1)
}

/// Statistics returned from a single real 1993 DOOM tic on `ligerito-vm`.
#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct TickStats {
    pub ms: f64,
    pub cycles: f64,
    pub gas: f64,
    pub alu_gas: f64,
    pub branch_gas: f64,
    pub ram_gas: f64,
    pub muldiv_gas: f64,
    pub out_of_gas: bool,
    pub frame_hash: u32,
}

/// Real 1993 DOOM (`doomgeneric` + `doom1.wad`) executing pure RV32IM on `ligerito_vm::FastMachine`.
#[wasm_bindgen]
pub struct LigeritoVmDoom {
    program: Program,
    machine: FastMachine,
    /// Reusable pre-tic RAM backup populated only when a finite `gas_limit` is active.
    backup_ram: Vec<u32>,
    sp_init: u32,
    fb_ptr: u32,
    colors_ptr: u32,
    console_ptr: u32,
    console_len_ptr: u32,
    rgba: Vec<u8>,
    pub init_ms: f64,
    pub init_cycles: f64,
    pub init_gas: f64,
    pub init_alu_gas: f64,
    pub init_branch_gas: f64,
    pub init_ram_gas: f64,
    pub init_muldiv_gas: f64,
    pub total_gas: f64,
    pub total_cycles: f64,
    pub total_tics: u32,
    pub peak_tic_gas: f64,
    pub code_instrs: u32,
    pub width: u32,
    pub height: u32,
}

#[wasm_bindgen]
impl LigeritoVmDoom {
    #[wasm_bindgen(constructor)]
    pub fn new(elf_bytes: &[u8], wad_bytes: &[u8]) -> Result<LigeritoVmDoom, JsValue> {
        Self::new_inner(elf_bytes, wad_bytes).map_err(|e| JsValue::from_str(&e))
    }

    pub fn tick(&mut self, keymask: u32) -> Result<TickStats, JsValue> {
        self.tick_with_gas_limit_inner(keymask, u64::MAX)
            .map_err(|e| JsValue::from_str(&e))
    }

    pub fn tick_with_gas_limit(&mut self, keymask: u32, gas_limit: f64) -> Result<TickStats, JsValue> {
        let limit = if !gas_limit.is_finite() || gas_limit <= 0.0 || gas_limit >= (u64::MAX as f64) {
            u64::MAX
        } else {
            gas_limit as u64
        };
        self.tick_with_gas_limit_inner(keymask, limit)
            .map_err(|e| JsValue::from_str(&e))
    }

    pub fn rgba_bytes(&self) -> Vec<u8> {
        self.rgba.clone()
    }

    pub fn console_tail(&self) -> String {
        let Ok(len) = self.machine.read_u32(self.console_len_ptr) else {
            return String::new();
        };
        let n = (len as usize).min(4096);
        let Ok(buf) = self.machine.read_bytes(self.console_ptr, n) else {
            return String::new();
        };
        String::from_utf8_lossy(&buf).into_owned()
    }
}

impl LigeritoVmDoom {
    pub fn new_inner(elf_bytes: &[u8], wad_bytes: &[u8]) -> Result<Self, String> {
        let (program, segs) = Program::from_elf_segments(elf_bytes, DEFAULT_MAX_DATA_MEMSZ)
            .map_err(|e| format!("from_elf_segments: {e}"))?;

        let mut max_data_end = RAM_BASE as usize;
        for seg in &segs {
            let end = (seg.vaddr as usize)
                .checked_add(seg.memsz)
                .ok_or_else(|| "segment end overflow".to_string())?;
            if end > max_data_end {
                max_data_end = end;
            }
        }
        let iwad_addr = align_up(max_data_end + 4096, 4096);
        let min_ram_end = align_up(iwad_addr + wad_bytes.len() + 2 * 1024 * 1024, 4096);
        let ram_bytes = (min_ram_end - RAM_BASE as usize).max(24 * 1024 * 1024);
        let sp_init = ((RAM_BASE as usize) + ram_bytes - 16) as u32;

        let mut machine = FastMachine::new(RAM_BASE, ram_bytes);
        machine
            .load_segments(&segs)
            .map_err(|e| format!("load_segments: {e}"))?;
        machine
            .write_bytes(iwad_addr as u32, wad_bytes)
            .map_err(|e| format!("write IWAD: {e}"))?;

        machine.regs = [0u32; 32];
        machine.regs[2] = sp_init;
        machine.regs[10] = 0; // cmd = zk_init
        machine.regs[11] = iwad_addr as u32;
        machine.regs[12] = wad_bytes.len() as u32;
        machine.pc = program.entry_pc;

        let t0 = now_ms();
        let res = machine
            .run_until_halt(&program, INIT_MAX_CYCLES)
            .map_err(|e| format!("zk_init error: {e}"))?;
        let init_ms = now_ms() - t0;
        if !res.halted {
            return Err(format!("zk_init did not halt within {INIT_MAX_CYCLES} cycles"));
        }

        let info_ptr = machine.regs[10];
        let fb_ptr = machine
            .read_u32(info_ptr)
            .map_err(|e| format!("read fb_ptr: {e}"))?;
        let colors_ptr = machine
            .read_u32(info_ptr + 4)
            .map_err(|e| format!("read colors_ptr: {e}"))?;
        let width = machine
            .read_u32(info_ptr + 8)
            .map_err(|e| format!("read width: {e}"))?;
        let height = machine
            .read_u32(info_ptr + 12)
            .map_err(|e| format!("read height: {e}"))?;
        let console_ptr = machine
            .read_u32(info_ptr + 16)
            .map_err(|e| format!("read console_ptr: {e}"))?;
        let console_len_ptr = machine
            .read_u32(info_ptr + 20)
            .map_err(|e| format!("read console_len_ptr: {e}"))?;

        let code_instrs = program.instrs.len() as u32;
        let mut this = Self {
            program,
            machine,
            backup_ram: Vec::new(),
            sp_init,
            fb_ptr,
            colors_ptr,
            console_ptr,
            console_len_ptr,
            rgba: vec![255u8; FB_LEN * 4],
            init_ms,
            init_cycles: res.cycles as f64,
            init_gas: res.gas_used as f64,
            init_alu_gas: res.alu_gas as f64,
            init_branch_gas: res.branch_gas as f64,
            init_ram_gas: res.ram_gas as f64,
            init_muldiv_gas: res.muldiv_gas as f64,
            total_gas: res.gas_used as f64,
            total_cycles: res.cycles as f64,
            total_tics: 0,
            peak_tic_gas: 0.0,
            code_instrs,
            width,
            height,
        };
        this.refresh_rgba()?;
        Ok(this)
    }

    pub fn tick_inner(&mut self, keymask: u32) -> Result<TickStats, String> {
        self.tick_with_gas_limit_inner(keymask, u64::MAX)
    }

    pub fn tick_with_gas_limit_inner(
        &mut self,
        keymask: u32,
        gas_limit: u64,
    ) -> Result<TickStats, String> {
        if gas_limit < u64::MAX {
            if self.backup_ram.len() != self.machine.ram.len() {
                self.backup_ram.resize(self.machine.ram.len(), 0);
            }
            self.backup_ram.copy_from_slice(&self.machine.ram);
        }

        self.machine.regs = [0u32; 32];
        self.machine.regs[2] = self.sp_init;
        self.machine.regs[10] = 1; // cmd = zk_tic
        self.machine.regs[11] = keymask;
        self.machine.pc = self.program.entry_pc;

        let t0 = now_ms();
        let res = self
            .machine
            .run_until_halt_with_gas(&self.program, TIC_MAX_CYCLES, gas_limit)
            .map_err(|e| format!("zk_tic error: {e}"))?;
        let ms = now_ms() - t0;
        if !res.halted {
            return Err(format!("zk_tic did not halt within {TIC_MAX_CYCLES} cycles"));
        }
        if res.out_of_gas {
            // Restore pre-tic RAM so raising the budget later resumes cleanly without corruption.
            self.machine.ram.copy_from_slice(&self.backup_ram);
            return Ok(TickStats {
                ms,
                cycles: res.cycles as f64,
                gas: res.gas_used as f64,
                alu_gas: res.alu_gas as f64,
                branch_gas: res.branch_gas as f64,
                ram_gas: res.ram_gas as f64,
                muldiv_gas: res.muldiv_gas as f64,
                out_of_gas: true,
                frame_hash: 0,
            });
        }
        let tic_gas = res.gas_used as f64;
        self.total_gas += tic_gas;
        self.total_cycles += res.cycles as f64;
        self.total_tics += 1;
        if tic_gas > self.peak_tic_gas {
            self.peak_tic_gas = tic_gas;
        }
        let frame_hash = self.machine.regs[10];
        self.refresh_rgba()?;
        Ok(TickStats {
            ms,
            cycles: res.cycles as f64,
            gas: tic_gas,
            alu_gas: res.alu_gas as f64,
            branch_gas: res.branch_gas as f64,
            ram_gas: res.ram_gas as f64,
            muldiv_gas: res.muldiv_gas as f64,
            out_of_gas: false,
            frame_hash,
        })
    }

    pub fn rgba_slice(&self) -> &[u8] {
        &self.rgba
    }

    fn refresh_rgba(&mut self) -> Result<(), String> {
        let fb_start = (self.fb_ptr - self.machine.ram_base) as usize;
        let col_start = (self.colors_ptr - self.machine.ram_base) as usize;
        let fb_words = FB_LEN / 4;
        let fb_wi = fb_start >> 2;
        let col_wi = col_start >> 2;
        if fb_wi + fb_words > self.machine.ram.len() || col_wi + 256 > self.machine.ram.len() {
            return Err("framebuffer or palette out of RAM bounds".into());
        }
        let ram = &self.machine.ram;
        // Build 256 RGBA entries from DOOM's little-endian `struct color { b, g, r, a }`.
        let mut pal = [[0u8; 4]; 256];
        for i in 0..256 {
            let w = ram[col_wi + i];
            let b = (w & 0xff) as u8;
            let g = ((w >> 8) & 0xff) as u8;
            let r = ((w >> 16) & 0xff) as u8;
            pal[i] = [r, g, b, 255];
        }
        let out = &mut self.rgba;
        for w_idx in 0..fb_words {
            let word = ram[fb_wi + w_idx];
            let base = w_idx * 16;
            let p0 = pal[(word & 0xff) as usize];
            let p1 = pal[((word >> 8) & 0xff) as usize];
            let p2 = pal[((word >> 16) & 0xff) as usize];
            let p3 = pal[((word >> 24) & 0xff) as usize];
            out[base..base + 4].copy_from_slice(&p0);
            out[base + 4..base + 8].copy_from_slice(&p1);
            out[base + 8..base + 12].copy_from_slice(&p2);
            out[base + 12..base + 16].copy_from_slice(&p3);
        }
        Ok(())
    }
}

/// Statistics returned by a real full-step `ligerito-vm` proof over `doom_logic_rv32i.elf`.
#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct LogicProofStats {
    pub ok: bool,
    pub tics_proved: u32,
    pub log_inv_rate: u8,
    pub cycles: u32,
    pub num_cycles_padded: u32,
    pub gas_used: u32,
    pub num_instrs: u32,
    pub log1: u32,
    pub log2: u32,
    pub proof_bytes: u32,
    pub prove_ms: f64,
    pub verify_ms: f64,
    pub state_hash: u32,
    pub px: i32,
    pub py: i32,
    pub angle: u32,
    pub ammo: i32,
    pub kills: u32,
}

/// Result returned by [`LigeritoVmLogicVerifier::verify_payload`].
#[wasm_bindgen]
#[derive(Clone, Copy, Debug)]
pub struct VerifyPayloadResult {
    pub ok: bool,
    pub verify_ms: f64,
    pub state_hash: u32,
}

/// Wire format passed between the GPU prover worker and a dedicated verifier worker.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct ProofPayload {
    stmt: Statement,
    proof: BitzVmProof,
    /// 0 = Release128, 1 = Release100, 2 = Experimental
    policy_tag: u8,
}

#[inline]
fn policy_to_tag(policy: AdmissionPolicy) -> u8 {
    match policy {
        AdmissionPolicy::Release128 => 0,
        AdmissionPolicy::Release100 => 1,
        AdmissionPolicy::Experimental => 2,
    }
}

#[inline]
fn policy_from_tag(tag: u8) -> Result<AdmissionPolicy, String> {
    match tag {
        0 => Ok(AdmissionPolicy::Release128),
        1 => Ok(AdmissionPolicy::Release100),
        2 => Ok(AdmissionPolicy::Experimental),
        other => Err(format!("unknown AdmissionPolicy tag: {other}")),
    }
}

const FAULTY_ATTACKS: [&str; 6] = [
    "forged_state_hash",
    "forged_ammo_ram",
    "forged_input_keymask",
    "forged_gas",
    "forged_oog",
    "corrupted_proof_byte",
];

const BITFLIP_LABELS: [&str; 8] = [
    "if_col_claims",
    "cm2_merkle_root",
    "cm1_merkle_root",
    "sumcheck_0_round",
    "sumcheck_1_round",
    "bitwise_zc_round",
    "gp_proof_round",
    "final_pc",
];

const FORGED_PROVE_ATTACKS: [&str; 3] = [
    "forged_state_hash",
    "forged_ammo_ram",
    "forged_gas",
];

fn bytes_to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn tamper_statement(stmt: &mut Statement, attack: &str) -> Result<(), String> {
    const AMMO_ADDR: u32 = 0x0010_0204 + 20;
    match attack {
        "forged_state_hash" => {
            stmt.expected_final_regs[10] ^= 1;
        }
        "forged_ammo_ram" => {
            if let Some((_, val)) = stmt
                .expected_public_final_ram
                .iter_mut()
                .find(|(a, _)| *a == AMMO_ADDR)
            {
                *val = val.wrapping_add(99);
            } else if let Some((_, val)) = stmt.expected_public_final_ram.first_mut() {
                *val ^= 0x100;
            } else {
                stmt.expected_final_regs[11] = stmt.expected_final_regs[11].wrapping_add(99);
            }
        }
        "forged_input_keymask" => {
            stmt.initial_regs[10] ^= 1;
        }
        "forged_gas" => {
            stmt.expected_gas_used = if stmt.expected_gas_used > 0 {
                stmt.expected_gas_used - 1
            } else {
                1
            };
        }
        "forged_oog" => {
            stmt.expected_out_of_gas = !stmt.expected_out_of_gas;
        }
        other => return Err(format!("unknown statement attack: {other}")),
    }
    Ok(())
}

/// Mutate a serialized [`ProofPayload`] so postcard still decodes a structurally valid
/// payload that MUST fail cryptographic verification in `verify_vm_bitz`.
pub fn tamper_payload(payload: &[u8], attack: &str) -> Result<Vec<u8>, String> {
    let mut decoded: ProofPayload =
        postcard::from_bytes(payload).map_err(|e| format!("decode proof payload: {e}"))?;
    match attack {
        "corrupted_proof_byte" => {
            if let Some(claim) = decoded.proof.if_col_claims.first_mut() {
                *claim ^= 1;
            } else if let Some(root) = decoded
                .proof
                .cm2_proof
                .proof
                .initial_ligero_cm
                .root
                .root
                .as_mut()
            {
                root[0] ^= 1;
            } else {
                decoded.proof.final_pc ^= 1;
            }
        }
        other => tamper_statement(&mut decoded.stmt, other)?,
    }
    postcard::to_allocvec(&decoded).map_err(|e| format!("encode tampered payload: {e}"))
}

/// Replace the proof inside `stmt_from` with the proof from `proof_from` to test
/// cross-batch / frame-replay substitution rejection.
pub fn swap_payload_proof(stmt_from: &[u8], proof_from: &[u8]) -> Result<Vec<u8>, String> {
    let mut target: ProofPayload =
        postcard::from_bytes(stmt_from).map_err(|e| format!("decode stmt payload: {e}"))?;
    let donor: ProofPayload =
        postcard::from_bytes(proof_from).map_err(|e| format!("decode proof payload: {e}"))?;
    target.proof = donor.proof;
    postcard::to_allocvec(&target).map_err(|e| format!("encode swapped payload: {e}"))
}

/// Flip a single bit inside one of 8 spread-out cryptographic fields of the proof
/// while keeping the postcard wire format completely valid.
pub fn flip_proof_field_bit(payload: &[u8], slot: usize) -> Result<Vec<u8>, String> {
    let mut decoded: ProofPayload =
        postcard::from_bytes(payload).map_err(|e| format!("decode proof payload: {e}"))?;
    match slot % 8 {
        0 => {
            if let Some(c) = decoded.proof.if_col_claims.first_mut() {
                *c ^= 1u128 << 7;
            } else {
                decoded.proof.final_pc ^= 1;
            }
        }
        1 => {
            if let Some(root) = decoded
                .proof
                .cm2_proof
                .proof
                .initial_ligero_cm
                .root
                .root
                .as_mut()
            {
                root[15] ^= 0x04;
            }
        }
        2 => {
            if let Some(root) = decoded
                .proof
                .cm1_proof
                .pcs
                .proof
                .initial_ligero_cm
                .root
                .root
                .as_mut()
            {
                root[0] ^= 0x80;
            }
        }
        3 => {
            if let Some(g) = decoded.proof.sub_proofs[0].rounds.first_mut() {
                g[0] ^= 1;
            }
        }
        4 => {
            if let Some(g) = decoded.proof.sub_proofs[1].rounds.last_mut() {
                g[1] ^= 1;
            }
        }
        5 => {
            if let Some(g) = decoded.proof.bitwise_zc.rounds.first_mut() {
                g[0] ^= 1;
            }
        }
        6 => {
            if let Some(g) = decoded.proof.gp_proof.rounds.first_mut() {
                g[0] ^= 1;
            }
        }
        _ => {
            decoded.proof.final_pc ^= 4;
        }
    }
    postcard::to_allocvec(&decoded).map_err(|e| format!("encode bit-flipped payload: {e}"))
}

#[cfg(target_arch = "wasm32")]
fn stats_and_payload_to_js(stats: &LogicProofStats, payload: &[u8]) -> Result<JsValue, JsValue> {
    let obj = js_sys::Object::new();
    let set = |k: &str, v: JsValue| -> Result<(), JsValue> {
        js_sys::Reflect::set(&obj, &JsValue::from_str(k), &v).map(|_| ())
    };
    set("ok", JsValue::from_bool(stats.ok))?;
    set("verified", JsValue::from_bool(false))?;
    set("tics_proved", JsValue::from_f64(stats.tics_proved as f64))?;
    set("log_inv_rate", JsValue::from_f64(stats.log_inv_rate as f64))?;
    set("cycles", JsValue::from_f64(stats.cycles as f64))?;
    set(
        "num_cycles_padded",
        JsValue::from_f64(stats.num_cycles_padded as f64),
    )?;
    set("gas_used", JsValue::from_f64(stats.gas_used as f64))?;
    set("num_instrs", JsValue::from_f64(stats.num_instrs as f64))?;
    set("log1", JsValue::from_f64(stats.log1 as f64))?;
    set("log2", JsValue::from_f64(stats.log2 as f64))?;
    set("proof_bytes", JsValue::from_f64(stats.proof_bytes as f64))?;
    set("prove_ms", JsValue::from_f64(stats.prove_ms))?;
    set("verify_ms", JsValue::from_f64(stats.verify_ms))?;
    set("state_hash", JsValue::from_f64(stats.state_hash as f64))?;
    set("px", JsValue::from_f64(stats.px as f64))?;
    set("py", JsValue::from_f64(stats.py as f64))?;
    set("angle", JsValue::from_f64(stats.angle as f64))?;
    set("ammo", JsValue::from_f64(stats.ammo as f64))?;
    set("kills", JsValue::from_f64(stats.kills as f64))?;
    set("proof_payload", js_sys::Uint8Array::from(payload).into())?;
    Ok(obj.into())
}

/// Standalone verifier for pipelined proof verification inside a dedicated Web Worker.
#[wasm_bindgen]
pub struct LigeritoVmLogicVerifier {
    program: Program,
}

#[wasm_bindgen]
impl LigeritoVmLogicVerifier {
    #[wasm_bindgen(constructor)]
    pub fn new(logic_elf: &[u8]) -> Result<LigeritoVmLogicVerifier, String> {
        let (program, _ram) = Program::from_elf_with_ram(logic_elf)
            .map_err(|e| format!("verifier from_elf_with_ram: {e}"))?;
        Ok(Self { program })
    }

    pub fn verify_payload(&self, payload: &[u8]) -> Result<VerifyPayloadResult, String> {
        let decoded: ProofPayload = postcard::from_bytes(payload)
            .map_err(|e| format!("decode proof payload: {e}"))?;
        let policy = policy_from_tag(decoded.policy_tag)?;
        let t0 = now_ms();
        let ok = verify_vm_bitz(&self.program, &decoded.stmt, &decoded.proof, policy)
            .map(|()| true)
            .map_err(|e| format!("verify_vm_bitz: {e}"))?;
        let verify_ms = now_ms() - t0;
        Ok(VerifyPayloadResult {
            ok,
            verify_ms,
            state_hash: decoded.stmt.expected_final_regs[10],
        })
    }

    /// Run a live adversarial faulty-frame soundness audit on an honest serialized payload.
    /// Confirms the honest payload verifies, then tampers 6 independent fields and confirms
    /// every forged frame is cryptographically rejected (`verify_vm_bitz:`).
    pub fn run_faulty_frame_audit(&self, honest_payload: &[u8]) -> Result<String, String> {
        let t0 = now_ms();
        let honest_ok = self.verify_payload(honest_payload).map(|r| r.ok)?;
        let mut rejected = 0usize;
        let mut cases_json = Vec::with_capacity(FAULTY_ATTACKS.len());
        for attack in FAULTY_ATTACKS {
            let bad = tamper_payload(honest_payload, attack)?;
            let (is_rejected, err_msg) = match self.verify_payload(&bad) {
                Ok(_) => (false, "UNEXPECTEDLY ACCEPTED".to_string()),
                Err(e) => {
                    let crypto_reject = e.starts_with("verify_vm_bitz:");
                    if crypto_reject {
                        rejected += 1;
                    }
                    (crypto_reject, e)
                }
            };
            cases_json.push(format!(
                r#"{{"attack":"{attack}","rejected":{is_rejected},"error":"{}"}}"#,
                json_escape(&err_msg)
            ));
        }
        let elapsed_ms = now_ms() - t0;
        Ok(format!(
            r#"{{"honest_ok":{honest_ok},"rejected":{rejected},"total":{},"elapsed_ms":{elapsed_ms:.2},"cases":[{}]}}"#,
            FAULTY_ATTACKS.len(),
            cases_json.join(",")
        ))
    }

    /// Flip a single bit across 8 independent cryptographic fields of an honest proof
    /// and confirm every mutation fails cryptographic verification (`verify_vm_bitz:`).
    pub fn run_bitflip_audit(&self, honest_payload: &[u8]) -> Result<String, String> {
        let t0 = now_ms();
        let honest_ok = self.verify_payload(honest_payload).map(|r| r.ok)?;
        let mut rejected = 0usize;
        let mut cases_json = Vec::with_capacity(BITFLIP_LABELS.len());
        for (slot, label) in BITFLIP_LABELS.iter().enumerate() {
            let bad = flip_proof_field_bit(honest_payload, slot)?;
            let (is_rejected, err_msg) = match self.verify_payload(&bad) {
                Ok(_) => (false, "UNEXPECTEDLY ACCEPTED".to_string()),
                Err(e) => {
                    let crypto_reject = e.starts_with("verify_vm_bitz:");
                    if crypto_reject {
                        rejected += 1;
                    }
                    (crypto_reject, e)
                }
            };
            cases_json.push(format!(
                r#"{{"attack":"{label}","rejected":{is_rejected},"error":"{}"}}"#,
                json_escape(&err_msg)
            ));
        }
        let elapsed_ms = now_ms() - t0;
        Ok(format!(
            r#"{{"suite":"bitflip","honest_ok":{honest_ok},"rejected":{rejected},"total":{},"elapsed_ms":{elapsed_ms:.2},"cases":[{}]}}"#,
            BITFLIP_LABELS.len(),
            cases_json.join(",")
        ))
    }

    /// Cross-swap proofs between two distinct verified batches and confirm both
    /// substitutions fail cryptographic verification (`verify_vm_bitz:`).
    pub fn run_replay_audit(&self, payload_a: &[u8], payload_b: &[u8]) -> Result<String, String> {
        let t0 = now_ms();
        let va = self.verify_payload(payload_a)?;
        let vb = self.verify_payload(payload_b)?;
        if va.state_hash == vb.state_hash {
            return Err(
                "run_replay_audit requires 2 distinct frame payloads (state hashes match)".into(),
            );
        }
        let honest_ok = va.ok && vb.ok;
        let swaps = [
            ("replay_a_on_b", swap_payload_proof(payload_b, payload_a)?),
            ("replay_b_on_a", swap_payload_proof(payload_a, payload_b)?),
        ];
        let mut rejected = 0usize;
        let mut cases_json = Vec::with_capacity(swaps.len());
        for (label, bad) in swaps {
            let (is_rejected, err_msg) = match self.verify_payload(&bad) {
                Ok(_) => (false, "UNEXPECTEDLY ACCEPTED".to_string()),
                Err(e) => {
                    let crypto_reject = e.starts_with("verify_vm_bitz:");
                    if crypto_reject {
                        rejected += 1;
                    }
                    (crypto_reject, e)
                }
            };
            cases_json.push(format!(
                r#"{{"attack":"{label}","rejected":{is_rejected},"error":"{}"}}"#,
                json_escape(&err_msg)
            ));
        }
        let elapsed_ms = now_ms() - t0;
        Ok(format!(
            r#"{{"suite":"replay","honest_ok":{honest_ok},"rejected":{rejected},"total":2,"hash_a":{},"hash_b":{},"elapsed_ms":{elapsed_ms:.2},"cases":[{}]}}"#,
            va.state_hash,
            vb.state_hash,
            cases_json.join(",")
        ))
    }

    /// Confirm an honest proof verifies for `self` yet fails cryptographically
    /// against a verifier instantiated for a different guest ELF binary.
    pub fn run_wrong_guest_audit(
        &self,
        honest_payload: &[u8],
        other_elf: &[u8],
    ) -> Result<String, String> {
        let t0 = now_ms();
        let honest_ok = self.verify_payload(honest_payload).map(|r| r.ok)?;
        let other_verifier = LigeritoVmLogicVerifier::new(other_elf)?;
        let (is_rejected, err_msg) = match other_verifier.verify_payload(honest_payload) {
            Ok(_) => (false, "UNEXPECTEDLY ACCEPTED BY WRONG GUEST".to_string()),
            Err(e) => (e.starts_with("verify_vm_bitz:"), e),
        };
        let rejected = usize::from(is_rejected);
        let elapsed_ms = now_ms() - t0;
        Ok(format!(
            r#"{{"suite":"wrong_guest","honest_ok":{honest_ok},"rejected":{rejected},"total":1,"elapsed_ms":{elapsed_ms:.2},"cases":[{{"attack":"wrong_guest_elf","rejected":{is_rejected},"error":"{}"}}]}}"#,
            json_escape(&err_msg)
        ))
    }

    /// Instantiate a fresh local prover and confirm it refuses to produce proofs
    /// for 3 unsatisfiable forged statements (state_hash, ammo_ram, gas).
    pub fn run_forged_prove_audit(&self, logic_elf: &[u8]) -> Result<String, String> {
        let t0 = now_ms();
        let prover = LigeritoVmLogicProver::new_inner(logic_elf)?;
        let mut rejected = 0usize;
        let mut cases_json = Vec::with_capacity(FORGED_PROVE_ATTACKS.len());
        for attack in FORGED_PROVE_ATTACKS {
            let (is_rejected, err_msg) = match prover.try_prove_forged_frame(1, 2, attack) {
                Ok(()) => (false, "PROVER UNEXPECTEDLY PROVED FORGED FRAME".to_string()),
                Err(e) => {
                    rejected += 1;
                    (true, e)
                }
            };
            cases_json.push(format!(
                r#"{{"attack":"{attack}","rejected":{is_rejected},"error":"{}"}}"#,
                json_escape(&err_msg)
            ));
        }
        let elapsed_ms = now_ms() - t0;
        Ok(format!(
            r#"{{"suite":"forged_prove","honest_ok":true,"rejected":{rejected},"total":{},"elapsed_ms":{elapsed_ms:.2},"cases":[{}]}}"#,
            FORGED_PROVE_ATTACKS.len(),
            cases_json.join(",")
        ))
    }

    /// Decode a serialized [`ProofPayload`] and return live cryptographic metadata
    /// (Merkle commitment roots, policy, PC, state hash, gas, ammo RAM, proof counts).
    pub fn inspect_payload(&self, payload: &[u8]) -> Result<String, String> {
        const AMMO_ADDR: u32 = 0x0010_0204 + 20;
        let decoded: ProofPayload = postcard::from_bytes(payload)
            .map_err(|e| format!("decode proof payload: {e}"))?;
        let policy = match decoded.policy_tag {
            0 => "rel128",
            1 => "rel100",
            2 => "exp",
            _ => "unknown",
        };
        let ammo_json = decoded
            .stmt
            .expected_public_final_ram
            .iter()
            .find(|(a, _)| *a == AMMO_ADDR)
            .map(|(_, v)| v.to_string())
            .unwrap_or_else(|| "null".to_string());
        let cm1_root_hex = decoded
            .proof
            .cm1_proof
            .pcs
            .proof
            .initial_ligero_cm
            .root
            .root
            .as_ref()
            .map(|r| bytes_to_hex(r))
            .unwrap_or_default();
        let cm2_root_hex = decoded
            .proof
            .cm2_proof
            .proof
            .initial_ligero_cm
            .root
            .root
            .as_ref()
            .map(|r| bytes_to_hex(r))
            .unwrap_or_default();
        Ok(format!(
            r#"{{"payload_bytes":{},"policy":"{policy}","cycles":{},"state_hash":{},"final_pc":{},"gas_used":{},"out_of_gas":{},"input_keymask":{},"ammo_ram":{ammo_json},"cm1_root_hex":"{cm1_root_hex}","cm2_root_hex":"{cm2_root_hex}","sub_proofs_count":{},"if_col_claims_count":{}}}"#,
            payload.len(),
            decoded.stmt.num_cycles,
            decoded.stmt.expected_final_regs[10],
            decoded.proof.final_pc,
            decoded.stmt.expected_gas_used,
            decoded.stmt.expected_out_of_gas,
            decoded.stmt.initial_regs[10],
            decoded.proof.sub_proofs.len(),
            decoded.proof.if_col_claims.len(),
        ))
    }
}

/// Prepared (measured + simulated) proof batch, ready for CPU or WebGPU proving.
struct PreparedProof {
    stmt: Statement,
    policy: AdmissionPolicy,
    grind_bits: u32,
    rate: usize,
    raw_cycles: u64,
    num_cycles_padded: usize,
    tics: u32,
}

/// Stateful RV32I DOOM game-logic prover backed directly by `ligerito_vm::prove_vm` + `verify_vm`.
#[wasm_bindgen]
pub struct LigeritoVmLogicProver {
    program: Program,
    ram: Vec<(u32, u32)>,
    sp_init: u32,
    state_addr: u32,
    /// Opt-in flag for the fast GPU GKR path (wired in Phase 3 to `WebGpuBitzPcs`).
    fast_gpu_gkr: bool,
    /// Resident WebGPU BitZ prover (`cm_1` + bucketed GKR + `cm_2` on GPU).
    /// `None` until `init_webgpu()` succeeds; proving falls back to CPU.
    #[cfg(feature = "webgpu")]
    gpu_pcs: Option<WebGpuBitzPcs>,
    #[cfg(feature = "webgpu")]
    last_webgpu_error: Option<String>,
}

#[wasm_bindgen]
impl LigeritoVmLogicProver {
    #[wasm_bindgen(constructor)]
    pub fn new(logic_elf_bytes: &[u8]) -> Result<LigeritoVmLogicProver, JsValue> {
        Self::new_inner(logic_elf_bytes).map_err(|e| JsValue::from_str(&e))
    }

    pub fn step_and_prove(
        &mut self,
        input_mask: u32,
        hvzk: bool,
        experimental: bool,
    ) -> Result<LogicProofStats, JsValue> {
        self.step_and_prove_batch_inner(input_mask, 1, hvzk, experimental, 3)
            .map_err(|e| JsValue::from_str(&e))
    }

    pub fn step_and_prove_batch(
        &mut self,
        input_mask: u32,
        num_tics: u32,
        experimental: bool,
        log_inv_rate: u32,
    ) -> Result<LogicProofStats, JsValue> {
        self.step_and_prove_batch_inner(input_mask, num_tics, false, experimental, log_inv_rate)
            .map_err(|e| JsValue::from_str(&e))
    }

    /// Try to bring up a resident WebGPU BitZ prover (shared `wgpu::Device` +
    /// `WebGpuProver` + `WebGpuGkrProver`). Returns `true` on success and keeps
    /// `self` on the CPU path otherwise; proving never fails just because the
    /// GPU adapter is unavailable.
    #[cfg(feature = "webgpu")]
    pub async fn init_webgpu(&mut self) -> bool {
        match WebGpuBitzPcs::new_async().await {
            Ok(pcs) => {
                pcs.set_fast_gpu_gkr(self.fast_gpu_gkr);
                self.gpu_pcs = Some(pcs);
                self.last_webgpu_error = None;
                true
            }
            Err(e) => {
                self.gpu_pcs = None;
                self.last_webgpu_error = Some(e.to_string());
                false
            }
        }
    }

    /// Last error returned by `init_webgpu()`, if initialization failed.
    pub fn webgpu_error(&self) -> Option<String> {
        #[cfg(feature = "webgpu")]
        {
            return self.last_webgpu_error.clone();
        }
        #[cfg(not(feature = "webgpu"))]
        None
    }

    /// Toggle the fast GPU GKR prover flag live on the resident WebGPU prover.
    pub fn set_fast_gpu_gkr(&mut self, enabled: bool) {
        self.fast_gpu_gkr = enabled;
        #[cfg(feature = "webgpu")]
        if let Some(pcs) = self.gpu_pcs.as_ref() {
            pcs.set_fast_gpu_gkr(enabled);
        }
    }

    /// Current value of the fast GPU GKR prover flag.
    pub fn fast_gpu_gkr(&self) -> bool {
        self.fast_gpu_gkr
    }

    /// `"webgpu"` when a resident GPU prover is bound, else `"cpu"`.
    pub fn webgpu_adapter(&self) -> String {
        #[cfg(feature = "webgpu")]
        {
            if self.gpu_pcs.is_some() {
                return "webgpu".to_string();
            }
        }
        "cpu".to_string()
    }

    /// Human-readable WebGPU adapter name and device type (e.g. `"AMD ... (DiscreteGpu)"`).
    pub fn webgpu_adapter_name(&self) -> Option<String> {
        #[cfg(feature = "webgpu")]
        {
            if let Some(pcs) = self.gpu_pcs.as_ref() {
                let info = pcs.device().adapter.get_info();
                let name = if !info.name.trim().is_empty() {
                    info.name.trim().to_string()
                } else if !info.driver_info.trim().is_empty() {
                    info.driver_info.trim().to_string()
                } else if !info.driver.trim().is_empty() {
                    info.driver.trim().to_string()
                } else {
                    format!("{:?}", info.backend)
                };
                return Some(format!("{name} ({:?})", info.device_type));
            }
        }
        None
    }

    /// Async proving path: uses the resident WebGPU prover when bound and
    /// falls back to the synchronous CPU prover otherwise (same prepare /
    /// verify / commit pipeline as the sync path).
    pub async fn step_and_prove_batch_async(
        &mut self,
        input_mask: u32,
        num_tics: u32,
        experimental: bool,
        log_inv_rate: u32,
    ) -> Result<LogicProofStats, JsValue> {
        let prep = self
            .prepare_prove_batch(input_mask, num_tics, experimental, log_inv_rate)
            .map_err(|e| JsValue::from_str(&e))?;
        #[cfg(feature = "webgpu")]
        if let Some(gpu_pcs) = self.gpu_pcs.as_ref() {
            let t0 = now_ms();
            let proof = prove_vm_bitz_with_rate_webgpu_async(
                gpu_pcs,
                &self.program,
                &prep.stmt,
                prep.policy,
                prep.grind_bits,
                prep.rate,
            )
            .await
            .map_err(|e: VmError| JsValue::from_str(&format!("prove_vm_bitz_with_rate_webgpu_async: {e}")))?;
            let prove_ms = now_ms() - t0;
            return self
                .finish_prove_batch(prep, proof, prove_ms)
                .map_err(|e| JsValue::from_str(&e));
        }
        let t0 = now_ms();
        let proof = prove_vm_bitz_with_rate(
            &self.program,
            &prep.stmt,
            prep.policy,
            prep.grind_bits,
            prep.rate,
        )
        .map_err(|e: VmError| JsValue::from_str(&format!("prove_vm_bitz_with_rate: {e}")))?;
        let prove_ms = now_ms() - t0;
        self.finish_prove_batch(prep, proof, prove_ms)
            .map_err(|e| JsValue::from_str(&e))
    }

    /// Async pipelined prove-only path: proves the batch (WebGPU when bound, else CPU),
    /// optimistically commits `self.ram` so batch `N+1` can begin immediately, and returns
    /// all `LogicProofStats` fields plus `verified: false` and `proof_payload: Uint8Array`
    /// for parallel verification in [`LigeritoVmLogicVerifier::verify_payload`].
    pub async fn step_and_prove_only_batch_async(
        &mut self,
        input_mask: u32,
        num_tics: u32,
        experimental: bool,
        log_inv_rate: u32,
    ) -> Result<JsValue, JsValue> {
        let (stats, payload) = self
            .step_and_prove_only_batch_async_inner(
                input_mask,
                num_tics,
                experimental,
                log_inv_rate,
            )
            .await
            .map_err(|e| JsValue::from_str(&e))?;
        #[cfg(target_arch = "wasm32")]
        {
            return stats_and_payload_to_js(&stats, &payload);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (stats, payload);
            Err(JsValue::from_str(
                "step_and_prove_only_batch_async JS object return is wasm32-only; use step_and_prove_only_batch_inner on native",
            ))
        }
    }
}

impl LigeritoVmLogicProver {
    pub fn new_inner(logic_elf_bytes: &[u8]) -> Result<Self, String> {
        let (program, mut ram) = Program::from_elf_with_ram(logic_elf_bytes)
            .map_err(|e| format!("logic from_elf_with_ram: {e}"))?;
        let max_addr = ram.iter().map(|&(a, _)| a).max().unwrap_or(RAM_BASE);
        let stack_base = align_up((max_addr as usize) + 4, 16) as u32;
        for i in 0..LOGIC_STACK_WORDS {
            ram.push((stack_base + (i as u32) * 4, 0));
        }
        let sp_init = stack_base + (LOGIC_STACK_WORDS as u32) * 4;
        // G_STATE sits right after SIN_Q12 (0x104 bytes) + E1M1_MAP (0x100 bytes) at 0x0010_0204.
        let state_addr = 0x0010_0204u32;
        Ok(Self {
            program,
            ram,
            sp_init,
            state_addr,
            fast_gpu_gkr: false,
            #[cfg(feature = "webgpu")]
            gpu_pcs: None,
            #[cfg(feature = "webgpu")]
            last_webgpu_error: None,
        })
    }

    pub fn measure_cycles(&self, input_mask: u32) -> Result<(u64, u64, u32), String> {
        self.measure_cycles_batch(input_mask, 1)
    }

    pub fn measure_cycles_batch(
        &self,
        input_mask: u32,
        num_tics: u32,
    ) -> Result<(u64, u64, u32), String> {
        let tics = num_tics.clamp(1, 64);
        let mut fm = FastMachine::new(RAM_BASE, 0x1000);
        for &(a, v) in &self.ram {
            fm.write_u32(a, v).map_err(|e| format!("write: {e}"))?;
        }
        fm.regs[2] = self.sp_init;
        fm.regs[10] = input_mask;
        fm.regs[11] = tics;
        fm.pc = self.program.entry_pc;
        let res = fm
            .run_until_halt(&self.program, LOGIC_MAX_CYCLES as u64)
            .map_err(|e| format!("measure run: {e}"))?;
        if !res.halted {
            return Err(format!("doom_step_logic(tics={tics}) did not halt within {LOGIC_MAX_CYCLES} cycles"));
        }
        Ok((res.cycles, res.gas_used, fm.regs[10]))
    }

    pub fn step_and_prove_inner(
        &mut self,
        input_mask: u32,
        hvzk: bool,
        experimental: bool,
    ) -> Result<LogicProofStats, String> {
        self.step_and_prove_batch_inner(input_mask, 1, hvzk, experimental, 3)
    }

    /// Shared prepare step for both CPU and WebGPU proving: measures the batch,
    /// runs the padded `simulate`, and picks the admission policy / grind.
    fn prepare_prove_batch(
        &self,
        input_mask: u32,
        num_tics: u32,
        experimental: bool,
        log_inv_rate: u32,
    ) -> Result<PreparedProof, String> {
        let tics = num_tics.clamp(1, 64);
        let rate = log_inv_rate.clamp(1, 3) as usize;
        let (raw_cycles, _, _) = self.measure_cycles_batch(input_mask, tics)?;
        let num_cycles_padded = (raw_cycles as usize).next_power_of_two().max(64);
        let mut init_regs = [0u32; 32];
        init_regs[2] = self.sp_init;
        init_regs[10] = input_mask;
        init_regs[11] = tics;

        let (stmt, _trace) = simulate(
            &self.program,
            num_cycles_padded,
            init_regs,
            self.ram.clone(),
            0x0020_0000,
            &[],
            u32::MAX,
        )
        .map_err(|e| format!("simulate: {e}"))?;

        Ok(PreparedProof {
            stmt,
            policy: if experimental {
                AdmissionPolicy::Release100
            } else {
                AdmissionPolicy::Release128
            },
            grind_bits: 12,
            rate,
            raw_cycles,
            num_cycles_padded,
            tics,
        })
    }

    /// Shared finish step: CPU-verify the proof, commit the final RAM only
    /// when verification passes, and build the stats payload.
    fn finish_prove_batch(
        &mut self,
        prep: PreparedProof,
        proof: BitzVmProof,
        prove_ms: f64,
    ) -> Result<LogicProofStats, String> {
        let PreparedProof {
            stmt,
            policy,
            grind_bits: _,
            rate: _,
            raw_cycles,
            num_cycles_padded,
            tics,
        } = prep;
        let t1 = now_ms();
        // `verify_vm_bitz` returns `Result<(), VerifyError>` since the
        // verifier-bounds patch (ligerito-vm 0002, #7): `Ok(())` == valid.
        let ok = verify_vm_bitz(&self.program, &stmt, &proof, policy)
            .map(|()| true)
            .map_err(|e| format!("verify_vm_bitz: {e}"))?;
        let verify_ms = now_ms() - t1;

        if ok {
            self.ram = stmt.expected_public_final_ram.clone();
        }
        let (px, py, angle, ammo, kills) = self.read_state_fields();

        Ok(LogicProofStats {
            ok,
            tics_proved: tics,
            log_inv_rate: proof.log_inv_rate,
            cycles: raw_cycles as u32,
            num_cycles_padded: num_cycles_padded as u32,
            gas_used: stmt.expected_gas_used,
            num_instrs: self.program.instrs.len() as u32,
            log1: proof.log1,
            log2: proof.log2,
            proof_bytes: proof.approx_byte_size() as u32,
            prove_ms,
            verify_ms,
            state_hash: stmt.expected_final_regs[10],
            px,
            py,
            angle,
            ammo,
            kills,
        })
    }

    fn read_state_fields(&self) -> (i32, i32, u32, i32, u32) {
        let read_field = |off: u32| -> u32 {
            self.ram
                .iter()
                .find(|&&(a, _)| a == self.state_addr + off)
                .map(|&(_, v)| v)
                .unwrap_or(0)
        };
        (
            read_field(4) as i32,
            read_field(8) as i32,
            read_field(12),
            read_field(20) as i32,
            read_field(24),
        )
    }

    /// Finish step for pipelined prove-only mode: optimistically commits final RAM
    /// and serializes `(stmt, proof, policy)` for [`LigeritoVmLogicVerifier::verify_payload`].
    fn finish_prove_only_batch(
        &mut self,
        prep: PreparedProof,
        proof: BitzVmProof,
        prove_ms: f64,
    ) -> Result<(LogicProofStats, Vec<u8>), String> {
        let PreparedProof {
            stmt,
            policy,
            grind_bits: _,
            rate: _,
            raw_cycles,
            num_cycles_padded,
            tics,
        } = prep;
        let log_inv_rate = proof.log_inv_rate;
        let log1 = proof.log1;
        let log2 = proof.log2;
        let proof_bytes = proof.approx_byte_size() as u32;
        let gas_used = stmt.expected_gas_used;
        let state_hash = stmt.expected_final_regs[10];

        self.ram = stmt.expected_public_final_ram.clone();
        let (px, py, angle, ammo, kills) = self.read_state_fields();

        let payload = ProofPayload {
            stmt,
            proof,
            policy_tag: policy_to_tag(policy),
        };
        let payload_bytes = postcard::to_allocvec(&payload)
            .map_err(|e| format!("encode proof payload: {e}"))?;

        Ok((
            LogicProofStats {
                ok: true,
                tics_proved: tics,
                log_inv_rate,
                cycles: raw_cycles as u32,
                num_cycles_padded: num_cycles_padded as u32,
                gas_used,
                num_instrs: self.program.instrs.len() as u32,
                log1,
                log2,
                proof_bytes,
                prove_ms,
                verify_ms: 0.0,
                state_hash,
                px,
                py,
                angle,
                ammo,
                kills,
            },
            payload_bytes,
        ))
    }

    pub async fn step_and_prove_only_batch_async_inner(
        &mut self,
        input_mask: u32,
        num_tics: u32,
        experimental: bool,
        log_inv_rate: u32,
    ) -> Result<(LogicProofStats, Vec<u8>), String> {
        let prep = self.prepare_prove_batch(input_mask, num_tics, experimental, log_inv_rate)?;
        #[cfg(feature = "webgpu")]
        if let Some(gpu_pcs) = self.gpu_pcs.as_ref() {
            let t0 = now_ms();
            let proof = prove_vm_bitz_with_rate_webgpu_async(
                gpu_pcs,
                &self.program,
                &prep.stmt,
                prep.policy,
                prep.grind_bits,
                prep.rate,
            )
            .await
            .map_err(|e: VmError| format!("prove_vm_bitz_with_rate_webgpu_async: {e}"))?;
            let prove_ms = now_ms() - t0;
            return self.finish_prove_only_batch(prep, proof, prove_ms);
        }
        let t0 = now_ms();
        let proof = prove_vm_bitz_with_rate(
            &self.program,
            &prep.stmt,
            prep.policy,
            prep.grind_bits,
            prep.rate,
        )
        .map_err(|e: VmError| format!("prove_vm_bitz_with_rate: {e}"))?;
        let prove_ms = now_ms() - t0;
        self.finish_prove_only_batch(prep, proof, prove_ms)
    }

    pub fn step_and_prove_only_batch_inner(
        &mut self,
        input_mask: u32,
        num_tics: u32,
        experimental: bool,
        log_inv_rate: u32,
    ) -> Result<(LogicProofStats, Vec<u8>), String> {
        let prep = self.prepare_prove_batch(input_mask, num_tics, experimental, log_inv_rate)?;
        let t0 = now_ms();
        let proof = prove_vm_bitz_with_rate(
            &self.program,
            &prep.stmt,
            prep.policy,
            prep.grind_bits,
            prep.rate,
        )
        .map_err(|e: VmError| format!("prove_vm_bitz_with_rate: {e}"))?;
        let prove_ms = now_ms() - t0;
        self.finish_prove_only_batch(prep, proof, prove_ms)
    }

    /// Native-only WebGPU prove-only helper for integration testing.
    #[cfg(feature = "webgpu-native")]
    pub fn step_and_prove_only_batch_webgpu_native(
        &mut self,
        input_mask: u32,
        num_tics: u32,
        experimental: bool,
        log_inv_rate: u32,
    ) -> Result<(LogicProofStats, Vec<u8>), String> {
        let gpu_pcs = NativeWebGpuBitzPcs::new().map_err(|e| format!("NativeWebGpuBitzPcs::new: {e}"))?;
        gpu_pcs.set_fast_gpu_gkr(self.fast_gpu_gkr);
        let prep = self.prepare_prove_batch(input_mask, num_tics, experimental, log_inv_rate)?;
        let t0 = now_ms();
        let proof = prove_vm_bitz_with_rate_webgpu(
            &gpu_pcs,
            &self.program,
            &prep.stmt,
            prep.policy,
            prep.grind_bits,
            prep.rate,
        )
        .map_err(|e: VmError| format!("prove_vm_bitz_with_rate_webgpu: {e}"))?;
        let prove_ms = now_ms() - t0;
        self.finish_prove_only_batch(prep, proof, prove_ms)
    }

    /// Attempt to prove a statement whose expected output/gas/RAM has been forged.
    /// A sound prover MUST refuse to produce a proof for an unsatisfiable statement.
    pub fn try_prove_forged_frame(
        &self,
        input_mask: u32,
        num_tics: u32,
        attack: &str,
    ) -> Result<(), String> {
        let mut prep = self.prepare_prove_batch(input_mask, num_tics, false, 1)?;
        tamper_statement(&mut prep.stmt, attack)?;
        match prove_vm_bitz_with_rate(
            &self.program,
            &prep.stmt,
            prep.policy,
            prep.grind_bits,
            prep.rate,
        ) {
            Ok(_) => Ok(()),
            Err(e) => Err(format!("prove refused forged frame ({attack}): {e}")),
        }
    }

    pub fn step_and_prove_batch_inner(
        &mut self,
        input_mask: u32,
        num_tics: u32,
        _hvzk: bool,
        experimental: bool,
        log_inv_rate: u32,
    ) -> Result<LogicProofStats, String> {
        let prep = self.prepare_prove_batch(input_mask, num_tics, experimental, log_inv_rate)?;
        let t0 = now_ms();
        let proof = prove_vm_bitz_with_rate(
            &self.program,
            &prep.stmt,
            prep.policy,
            prep.grind_bits,
            prep.rate,
        )
        .map_err(|e: VmError| format!("prove_vm_bitz_with_rate: {e}"))?;
        let prove_ms = now_ms() - t0;
        self.finish_prove_batch(prep, proof, prove_ms)
    }
}
