//! Deterministic RV64EM / PVM2 execution tracer built directly on Alley OS's
//! `nub-exec` + `nub-program` + `nub-linker`.
//!
//! Captures:
//! - Per-step instruction trace (`pc`, `next_pc`, opcode, registers, immediates, ALU inputs/outputs)
//! - Word-aligned 64-bit Read-Before-Write memory log (ready for `GF(2^128)` offline memory checking)
//! - Exact opcode histogram & touched memory state delta `(init_words -> final_words)`
//! - Reference cross-check against `nub_exec::interp::Interpreter::run` so trace semantics
//!   never drift from PVM2 consensus execution.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use nub_exec::ecall::{EcallHandler, EcallKind, EcallResult};
use nub_exec::exit::ExitReason;
use nub_exec::gas::GasCounter;
use nub_exec::instruction::Inst;
use nub_exec::interp::Interpreter;
use nub_exec::mem::{Access, CopyingMemory, Memory};
use nub_exec::predecode::{Predecode, predecode};
use nub_exec::regs::{REG_COUNT, RegClass, Regs, reg_class};
use nub_program::ProgramBlob;
use nub_program::abi::{CODE_BASE, DATA_BASE};

pub use nub_exec::exit::ExitReason as PvmExitReason;
pub use nub_program::ProgramBlob as PvmProgramBlob;

#[derive(Debug)]
pub enum TraceError {
    NoSuchEndpoint(u8),
    UnsupportedInst(String),
    Linker(String),
    Compiler(String),
    StepLimitExceeded(usize),
    Io(std::io::Error),
}

impl std::fmt::Display for TraceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoSuchEndpoint(e) => write!(f, "program has no endpoint {e}"),
            Self::UnsupportedInst(s) => write!(f, "unsupported PVM2 instruction in tracer: {s}"),
            Self::Linker(s) => write!(f, "PVM2 link error: {s}"),
            Self::Compiler(s) => write!(f, "RV64EM compile error: {s}"),
            Self::StepLimitExceeded(n) => write!(f, "step limit exceeded ({n} steps)"),
            Self::Io(e) => write!(f, "I/O error: {e}"),
        }
    }
}

impl std::error::Error for TraceError {}

impl From<std::io::Error> for TraceError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Compact opcode tag for RV64EM + PVM2 core instructions.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpKind {
    // Loads
    Lb = 0,
    Lh = 1,
    Lw = 2,
    Ld = 3,
    Lbu = 4,
    Lhu = 5,
    Lwu = 6,
    // Stores
    Sb = 7,
    Sh = 8,
    Sw = 9,
    Sd = 10,
    // 64-bit ALU imm
    Addi = 11,
    Slti = 12,
    Sltiu = 13,
    Andi = 14,
    Ori = 15,
    Xori = 16,
    Slli = 17,
    Srli = 18,
    Srai = 19,
    // 32-bit ALU imm
    Addiw = 20,
    Slliw = 21,
    Srliw = 22,
    Sraiw = 23,
    // 64-bit ALU reg
    Add = 24,
    Sub = 25,
    Sll = 26,
    Srl = 27,
    Sra = 28,
    Slt = 29,
    Sltu = 30,
    Xor = 31,
    Or = 32,
    And = 33,
    // 32-bit ALU reg
    Addw = 34,
    Subw = 35,
    Sllw = 36,
    Srlw = 37,
    Sraw = 38,
    // M extension
    Mul = 39,
    Mulh = 40,
    Mulhsu = 41,
    Mulhu = 42,
    Div = 43,
    Divu = 44,
    Rem = 45,
    Remu = 46,
    Mulw = 47,
    Divw = 48,
    Divuw = 49,
    Remw = 50,
    Remuw = 51,
    // Upper imm & control flow
    Lui = 52,
    Auipc = 53,
    Jal = 54,
    Jalr = 55,
    Beq = 56,
    Bne = 57,
    Blt = 58,
    Bge = 59,
    Bltu = 60,
    Bgeu = 61,
    // PVM2 host / control
    Fallthrough = 62,
    Ecalli = 63,
}

impl OpKind {
    pub const COUNT: usize = 64;

    pub fn name(self) -> &'static str {
        match self {
            Self::Lb => "lb",
            Self::Lh => "lh",
            Self::Lw => "lw",
            Self::Ld => "ld",
            Self::Lbu => "lbu",
            Self::Lhu => "lhu",
            Self::Lwu => "lwu",
            Self::Sb => "sb",
            Self::Sh => "sh",
            Self::Sw => "sw",
            Self::Sd => "sd",
            Self::Addi => "addi",
            Self::Slti => "slti",
            Self::Sltiu => "sltiu",
            Self::Andi => "andi",
            Self::Ori => "ori",
            Self::Xori => "xori",
            Self::Slli => "slli",
            Self::Srli => "srli",
            Self::Srai => "srai",
            Self::Addiw => "addiw",
            Self::Slliw => "slliw",
            Self::Srliw => "srliw",
            Self::Sraiw => "sraiw",
            Self::Add => "add",
            Self::Sub => "sub",
            Self::Sll => "sll",
            Self::Srl => "srl",
            Self::Sra => "sra",
            Self::Slt => "slt",
            Self::Sltu => "sltu",
            Self::Xor => "xor",
            Self::Or => "or",
            Self::And => "and",
            Self::Addw => "addw",
            Self::Subw => "subw",
            Self::Sllw => "sllw",
            Self::Srlw => "srlw",
            Self::Sraw => "sraw",
            Self::Mul => "mul",
            Self::Mulh => "mulh",
            Self::Mulhsu => "mulhsu",
            Self::Mulhu => "mulhu",
            Self::Div => "div",
            Self::Divu => "divu",
            Self::Rem => "rem",
            Self::Remu => "remu",
            Self::Mulw => "mulw",
            Self::Divw => "divw",
            Self::Divuw => "divuw",
            Self::Remw => "remw",
            Self::Remuw => "remuw",
            Self::Lui => "lui",
            Self::Auipc => "auipc",
            Self::Jal => "jal",
            Self::Jalr => "jalr",
            Self::Beq => "beq",
            Self::Bne => "bne",
            Self::Blt => "blt",
            Self::Bge => "bge",
            Self::Bltu => "bltu",
            Self::Bgeu => "bgeu",
            Self::Fallthrough => "fallthrough",
            Self::Ecalli => "ecalli",
        }
    }

    pub fn from_u8(v: u8) -> Option<Self> {
        if (v as usize) < Self::COUNT {
            // SAFETY: OpKind is repr(u8) with contiguous discriminants 0..64.
            Some(unsafe { std::mem::transmute::<u8, Self>(v) })
        } else {
            None
        }
    }
}

/// One executed PVM2 instruction row.
#[derive(Clone, Copy, Debug)]
pub struct TraceStep {
    pub step: u64,
    pub pc: u32,
    pub next_pc: u32,
    pub op: OpKind,
    pub rd: u8,
    pub rs1: u8,
    pub rs2: u8,
    pub imm: i32,
    pub rs1_val: u64,
    pub rs2_val: u64,
    pub rd_val: u64,
    pub mem_addr: u32,
    pub mem_val: u64,
    pub mem_size: u8,
    pub mem_is_write: bool,
}

/// One 8-byte aligned Read-Before-Write memory event for offline memory checking.
///
/// Every touched 8-byte word `addr` satisfies:
/// - Initial write `(addr, 0, init_val)` in Write multiset `W`
/// - Each access reads `(addr, prev_ts, prev_val)` into Read multiset `R`
///   and writes `(addr, cur_ts, new_val)` into `W` (`prev_ts < cur_ts`)
/// - Final read `(addr, last_ts, final_val)` in `R`
/// Thus `W == R` as multisets iff every memory access is consistent!
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemEvent {
    pub addr: u32,
    pub prev_ts: u64,
    pub cur_ts: u64,
    pub prev_val: u64,
    pub new_val: u64,
}

/// Full execution trace and state delta produced by running a PVM2 `ProgramBlob`.
#[derive(Clone, Debug)]
pub struct ExecutionTrace {
    pub code: Vec<u8>,
    pub code_base: u32,
    pub data_base: u32,
    pub entry_pc: u32,
    pub exit_pc: u32,
    pub initial_regs: [u64; 16],
    pub final_regs: [u64; 16],
    pub return_value: u64,
    pub steps: Vec<TraceStep>,
    pub mem_events: Vec<MemEvent>,
    pub init_words: Vec<(u32, u64)>,
    pub final_words: Vec<(u32, u64)>,
    pub opcode_counts: [u64; OpKind::COUNT],
    pub exit_reason: ExitReason,
    /// Full final RAM image (from `data_base`) for extracting framebuffers / outputs.
    pub final_ram: Vec<u8>,
}

impl ExecutionTrace {
    /// Read a slice from the final RAM image at guest virtual address `guest_addr`.
    pub fn read_final_ram(&self, guest_addr: u32, len: usize) -> Option<&[u8]> {
        let off = guest_addr.checked_sub(self.data_base)? as usize;
        self.final_ram.get(off..off + len)
    }

    /// Return the top-K most executed opcodes sorted descending by count.
    pub fn top_opcodes(&self, k: usize) -> Vec<(OpKind, u64)> {
        let mut pairs: Vec<(OpKind, u64)> = self
            .opcode_counts
            .iter()
            .enumerate()
            .filter(|&(_, &c)| c > 0)
            .map(|(i, &c)| (OpKind::from_u8(i as u8).unwrap(), c))
            .collect();
        pairs.sort_by(|a, b| b.1.cmp(&a.1));
        pairs.truncate(k);
        pairs
    }
}

/// Minimal `EcallHandler` matching `nub-arch-local`'s `ExitingEcallHandler` (halts cleanly on `ecalli 0`).
struct HaltOnEcall0;

impl EcallHandler for HaltOnEcall0 {
    fn handle(&mut self, kind: EcallKind, _regs: &mut Regs, _mem: &mut dyn Memory) -> EcallResult {
        match kind {
            EcallKind::Ecalli(0) => EcallResult::Exit(ExitReason::Halt),
            _ => EcallResult::Exit(ExitReason::Panic),
        }
    }
}

#[inline(always)]
fn rv_read(regs: &Regs, rv: u8) -> u64 {
    match reg_class(rv) {
        RegClass::Zero => 0,
        RegClass::Gpr(slot) => regs.gpr[slot as usize],
        RegClass::Reserved => 0,
    }
}

#[inline(always)]
fn rv_write(regs: &mut Regs, rv: u8, val: u64) {
    if let RegClass::Gpr(slot) = reg_class(rv) {
        regs.gpr[slot as usize] = val;
    }
}

fn snapshot_rv16(regs: &Regs) -> [u64; 16] {
    let mut out = [0u64; 16];
    for rv in 1..16u8 {
        out[rv as usize] = rv_read(regs, rv);
    }
    out
}

fn build_memory_and_regs(
    blob: &ProgramBlob,
    endpoint: u8,
    args: [u64; 4],
    initial_ram_patch: Option<(u32, &[u8])>,
) -> Result<(Regs, CopyingMemory, Vec<u8>), TraceError> {
    let ep = blob
        .endpoints
        .get(&endpoint)
        .ok_or(TraceError::NoSuchEndpoint(endpoint))?;

    let mut mem_image = blob.memory_image();
    if let Some((addr, bytes)) = initial_ram_patch {
        if let Some(off) = addr.checked_sub(DATA_BASE) {
            let off = off as usize;
            if off + bytes.len() <= mem_image.len() {
                mem_image[off..off + bytes.len()].copy_from_slice(bytes);
            }
        }
    }

    let mut mem = CopyingMemory::new();
    mem.base = DATA_BASE;
    if !mem_image.is_empty() {
        mem.map_region(
            DATA_BASE as u64,
            mem_image.len() as u64,
            Access::ReadWrite,
            Some(&mem_image),
        )
        .expect("map RW data image");
    }
    for r in blob.regions.iter().filter(|r| r.kind.is_read_only()) {
        let start = r.start();
        let off = (start - u64::from(DATA_BASE)) as usize;
        let len = r.size() as usize;
        mem.map_region(
            start,
            len as u64,
            Access::ReadOnly,
            Some(&mem_image[off..off + len]),
        )
        .expect("map RO overlay");
    }
    mem.set_code_region(CODE_BASE, blob.code.len() as u32);

    let mut regs = Regs::new();
    regs.pc = ep.entry_pc;
    for (&idx, &val) in &ep.initial_regs {
        if (idx as usize) < REG_COUNT {
            regs.gpr[idx as usize] = val;
        }
    }
    for (i, v) in args.iter().enumerate() {
        regs.gpr[7 + i] = *v;
    }
    Ok((regs, mem, mem_image))
}

#[inline]
fn find_idx_for_pc(pre: &Predecode, pc: u32) -> Option<usize> {
    pre.insts.binary_search_by_key(&pc, |i| i.pc).ok()
}

/// Read an 8-byte aligned word from `mem` (or `code` if inside `[code_base, code_base+code.len())`).
fn read_word64(mem: &CopyingMemory, code: &[u8], code_base: u32, word_addr: u32) -> u64 {
    let mut buf = [0u8; 8];
    for i in 0..8u32 {
        let a = word_addr.wrapping_add(i);
        if a >= code_base && ((a - code_base) as usize) < code.len() {
            buf[i as usize] = code[(a - code_base) as usize];
        } else if let Some(b) = mem.read_u8(a) {
            buf[i as usize] = b;
        }
    }
    u64::from_le_bytes(buf)
}

struct MemTracker {
    /// For each touched 8-byte aligned word: `(init_val, last_ts, cur_val)`
    words: BTreeMap<u32, (u64, u64, u64)>,
    events: Vec<MemEvent>,
    next_ts: u64,
}

impl MemTracker {
    fn new() -> Self {
        Self {
            words: BTreeMap::new(),
            events: Vec::new(),
            next_ts: 1,
        }
    }

    fn record_read(&mut self, mem: &CopyingMemory, code: &[u8], code_base: u32, addr: u32, size: u32) {
        let w0 = addr & !7;
        let w1 = (addr + size - 1) & !7;
        for w in if w0 == w1 { vec![w0] } else { vec![w0, w1] } {
            let cur_val = read_word64(mem, code, code_base, w);
            let ts = self.next_ts;
            self.next_ts += 1;
            let entry = self.words.entry(w).or_insert((cur_val, 0, cur_val));
            self.events.push(MemEvent {
                addr: w,
                prev_ts: entry.1,
                cur_ts: ts,
                prev_val: entry.2,
                new_val: cur_val,
            });
            entry.1 = ts;
            entry.2 = cur_val;
        }
    }

    fn record_write_before_after(
        &mut self,
        mem: &CopyingMemory,
        code: &[u8],
        code_base: u32,
        addr: u32,
        size: u32,
        before_words: &[(u32, u64)],
    ) {
        for &(w, before) in before_words {
            let after = read_word64(mem, code, code_base, w);
            let ts = self.next_ts;
            self.next_ts += 1;
            let entry = self.words.entry(w).or_insert((before, 0, before));
            self.events.push(MemEvent {
                addr: w,
                prev_ts: entry.1,
                cur_ts: ts,
                prev_val: entry.2,
                new_val: after,
            });
            entry.1 = ts;
            entry.2 = after;
        }
        let _ = (addr, size);
    }
}

fn load_bytes(mem: &CopyingMemory, code: &[u8], code_base: u32, addr: u32, size: usize) -> Option<u64> {
    let mut buf = [0u8; 8];
    for i in 0..size {
        let a = addr.wrapping_add(i as u32);
        if a >= code_base && ((a - code_base) as usize) < code.len() {
            buf[i] = code[(a - code_base) as usize];
        } else {
            buf[i] = mem.read_u8(a)?;
        }
    }
    Some(u64::from_le_bytes(buf))
}

fn store_bytes(mem: &mut CopyingMemory, addr: u32, size: usize, val: u64) -> bool {
    let bytes = val.to_le_bytes();
    for i in 0..size {
        let a = addr.wrapping_add(i as u32);
        if !mem.write_u8(a, bytes[i]) {
            return false;
        }
    }
    true
}

/// Run the official Alley `nub_exec::interp::Interpreter::run` as a reference oracle.
pub fn execute_reference(
    blob: &ProgramBlob,
    endpoint: u8,
    args: [u64; 4],
    initial_ram_patch: Option<(u32, &[u8])>,
    gas_limit: u64,
) -> Result<(ExitReason, [u64; 16], u64, Vec<u8>), TraceError> {
    let (mut regs, mut mem, init_img) =
        build_memory_and_regs(blob, endpoint, args, initial_ram_patch)?;
    let pre = predecode(&blob.code);
    let mut gas = GasCounter::new(gas_limit);
    let mut handler = HaltOnEcall0;
    let exit = Interpreter::run(&pre, &blob.code, CODE_BASE, &mut regs, &mut mem, &mut gas, &mut handler);
    let final_rv = snapshot_rv16(&regs);
    let ret = regs.gpr[7]; // a0 = x10 -> slot 7
    let mut final_ram = vec![0u8; init_img.len()];
    for (i, b) in final_ram.iter_mut().enumerate() {
        *b = mem.read_u8(DATA_BASE + i as u32).unwrap_or(0);
    }
    Ok((exit, final_rv, ret, final_ram))
}

/// Execute `blob` at `endpoint` and record a complete step-by-step PVM2 execution trace +
/// word-aligned Read-Before-Write memory log.
pub fn execute_and_trace(
    blob: &ProgramBlob,
    endpoint: u8,
    args: [u64; 4],
    initial_ram_patch: Option<(u32, &[u8])>,
    max_steps: usize,
) -> Result<ExecutionTrace, TraceError> {
    let (mut regs, mut mem, init_img) =
        build_memory_and_regs(blob, endpoint, args, initial_ram_patch)?;
    let pre = predecode(&blob.code);
    let insts = &pre.insts;
    let entry_pc = regs.pc as u32;
    let initial_regs = snapshot_rv16(&regs);

    let mut idx = match find_idx_for_pc(&pre, entry_pc) {
        Some(i) if insts[i].is_gas_block_start => i,
        _ => return Err(TraceError::UnsupportedInst(format!("invalid entry pc {entry_pc:#x}"))),
    };

    let mut steps = Vec::new();
    let mut mem_tracker = MemTracker::new();
    let mut opcode_counts = [0u64; OpKind::COUNT];
    let mut exit_reason = ExitReason::Halt;
    let mut exit_pc = entry_pc;

    for step_num in 0..max_steps {
        let pinst = &insts[idx];
        let pc = pinst.pc;
        let fall_pc = pinst.next_pc;
        let mut next_idx: Option<usize> = None;

        let mut rd = 0u8;
        let mut rs1 = 0u8;
        let mut rs2 = 0u8;
        let mut imm = 0i32;
        let mut rs1_val = 0u64;
        let mut rs2_val = 0u64;
        let mut rd_val = 0u64;
        let mut mem_addr = 0u32;
        let mut mem_val = 0u64;
        let mut mem_size = 0u8;
        let mut mem_is_write = false;

        let op = match pinst.inst {
            Inst::Lb { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                mem_addr = (rs1_val as u32).wrapping_add(im as u32);
                mem_size = 1;
                mem_tracker.record_read(&mem, &blob.code, CODE_BASE, mem_addr, 1);
                let raw = load_bytes(&mem, &blob.code, CODE_BASE, mem_addr, 1).ok_or_else(|| {
                    TraceError::UnsupportedInst(format!("load fault at {mem_addr:#x}"))
                })?;
                mem_val = raw as u8 as i8 as i64 as u64;
                rd_val = mem_val;
                rv_write(&mut regs, d, rd_val);
                OpKind::Lb
            }
            Inst::Lh { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                mem_addr = (rs1_val as u32).wrapping_add(im as u32);
                mem_size = 2;
                mem_tracker.record_read(&mem, &blob.code, CODE_BASE, mem_addr, 2);
                let raw = load_bytes(&mem, &blob.code, CODE_BASE, mem_addr, 2).ok_or_else(|| {
                    TraceError::UnsupportedInst(format!("load fault at {mem_addr:#x}"))
                })?;
                mem_val = raw as u16 as i16 as i64 as u64;
                rd_val = mem_val;
                rv_write(&mut regs, d, rd_val);
                OpKind::Lh
            }
            Inst::Lw { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                mem_addr = (rs1_val as u32).wrapping_add(im as u32);
                mem_size = 4;
                mem_tracker.record_read(&mem, &blob.code, CODE_BASE, mem_addr, 4);
                let raw = load_bytes(&mem, &blob.code, CODE_BASE, mem_addr, 4).ok_or_else(|| {
                    TraceError::UnsupportedInst(format!("load fault at {mem_addr:#x}"))
                })?;
                mem_val = raw as u32 as i32 as i64 as u64;
                rd_val = mem_val;
                rv_write(&mut regs, d, rd_val);
                OpKind::Lw
            }
            Inst::Ld { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                mem_addr = (rs1_val as u32).wrapping_add(im as u32);
                mem_size = 8;
                mem_tracker.record_read(&mem, &blob.code, CODE_BASE, mem_addr, 8);
                mem_val = load_bytes(&mem, &blob.code, CODE_BASE, mem_addr, 8).ok_or_else(|| {
                    TraceError::UnsupportedInst(format!("load fault at {mem_addr:#x}"))
                })?;
                rd_val = mem_val;
                rv_write(&mut regs, d, rd_val);
                OpKind::Ld
            }
            Inst::Lbu { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                mem_addr = (rs1_val as u32).wrapping_add(im as u32);
                mem_size = 1;
                mem_tracker.record_read(&mem, &blob.code, CODE_BASE, mem_addr, 1);
                mem_val = load_bytes(&mem, &blob.code, CODE_BASE, mem_addr, 1).ok_or_else(|| {
                    TraceError::UnsupportedInst(format!("load fault at {mem_addr:#x}"))
                })? & 0xff;
                rd_val = mem_val;
                rv_write(&mut regs, d, rd_val);
                OpKind::Lbu
            }
            Inst::Lhu { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                mem_addr = (rs1_val as u32).wrapping_add(im as u32);
                mem_size = 2;
                mem_tracker.record_read(&mem, &blob.code, CODE_BASE, mem_addr, 2);
                mem_val = load_bytes(&mem, &blob.code, CODE_BASE, mem_addr, 2).ok_or_else(|| {
                    TraceError::UnsupportedInst(format!("load fault at {mem_addr:#x}"))
                })? & 0xffff;
                rd_val = mem_val;
                rv_write(&mut regs, d, rd_val);
                OpKind::Lhu
            }
            Inst::Lwu { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                mem_addr = (rs1_val as u32).wrapping_add(im as u32);
                mem_size = 4;
                mem_tracker.record_read(&mem, &blob.code, CODE_BASE, mem_addr, 4);
                mem_val = load_bytes(&mem, &blob.code, CODE_BASE, mem_addr, 4).ok_or_else(|| {
                    TraceError::UnsupportedInst(format!("load fault at {mem_addr:#x}"))
                })? & 0xffff_ffff;
                rd_val = mem_val;
                rv_write(&mut regs, d, rd_val);
                OpKind::Lwu
            }
            Inst::Sb { rs1: s1, rs2: s2, imm: im }
            | Inst::Sh { rs1: s1, rs2: s2, imm: im }
            | Inst::Sw { rs1: s1, rs2: s2, imm: im }
            | Inst::Sd { rs1: s1, rs2: s2, imm: im } => {
                let (sz, kind) = match pinst.inst {
                    Inst::Sb { .. } => (1usize, OpKind::Sb),
                    Inst::Sh { .. } => (2usize, OpKind::Sh),
                    Inst::Sw { .. } => (4usize, OpKind::Sw),
                    Inst::Sd { .. } => (8usize, OpKind::Sd),
                    _ => unreachable!(),
                };
                rs1 = s1; rs2 = s2; imm = im;
                rs1_val = rv_read(&regs, s1);
                rs2_val = rv_read(&regs, s2);
                mem_addr = (rs1_val as u32).wrapping_add(im as u32);
                mem_val = rs2_val;
                mem_size = sz as u8;
                mem_is_write = true;
                let w0 = mem_addr & !7;
                let w1 = (mem_addr + sz as u32 - 1) & !7;
                let before: Vec<(u32, u64)> = if w0 == w1 {
                    vec![(w0, read_word64(&mem, &blob.code, CODE_BASE, w0))]
                } else {
                    vec![
                        (w0, read_word64(&mem, &blob.code, CODE_BASE, w0)),
                        (w1, read_word64(&mem, &blob.code, CODE_BASE, w1)),
                    ]
                };
                if !store_bytes(&mut mem, mem_addr, sz, rs2_val) {
                    return Err(TraceError::UnsupportedInst(format!("store fault at {mem_addr:#x}")));
                }
                mem_tracker.record_write_before_after(
                    &mem,
                    &blob.code,
                    CODE_BASE,
                    mem_addr,
                    sz as u32,
                    &before,
                );
                kind
            }
            Inst::Addi { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                rd_val = rs1_val.wrapping_add(im as i64 as u64);
                rv_write(&mut regs, d, rd_val);
                OpKind::Addi
            }
            Inst::Slti { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                rd_val = ((rs1_val as i64) < (im as i64)) as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Slti
            }
            Inst::Sltiu { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                rd_val = (rs1_val < (im as i64 as u64)) as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Sltiu
            }
            Inst::Andi { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                rd_val = rs1_val & (im as i64 as u64);
                rv_write(&mut regs, d, rd_val);
                OpKind::Andi
            }
            Inst::Ori { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                rd_val = rs1_val | (im as i64 as u64);
                rv_write(&mut regs, d, rd_val);
                OpKind::Ori
            }
            Inst::Xori { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                rd_val = rs1_val ^ (im as i64 as u64);
                rv_write(&mut regs, d, rd_val);
                OpKind::Xori
            }
            Inst::Slli { rd: d, rs1: s1, shamt } => {
                rd = d; rs1 = s1; imm = shamt as i32;
                rs1_val = rv_read(&regs, s1);
                rd_val = rs1_val.wrapping_shl(shamt as u32 & 63);
                rv_write(&mut regs, d, rd_val);
                OpKind::Slli
            }
            Inst::Srli { rd: d, rs1: s1, shamt } => {
                rd = d; rs1 = s1; imm = shamt as i32;
                rs1_val = rv_read(&regs, s1);
                rd_val = rs1_val.wrapping_shr(shamt as u32 & 63);
                rv_write(&mut regs, d, rd_val);
                OpKind::Srli
            }
            Inst::Srai { rd: d, rs1: s1, shamt } => {
                rd = d; rs1 = s1; imm = shamt as i32;
                rs1_val = rv_read(&regs, s1);
                rd_val = (rs1_val as i64).wrapping_shr(shamt as u32 & 63) as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Srai
            }
            Inst::Addiw { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                rd_val = (rs1_val as i32).wrapping_add(im) as i64 as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Addiw
            }
            Inst::Slliw { rd: d, rs1: s1, shamt } => {
                rd = d; rs1 = s1; imm = shamt as i32;
                rs1_val = rv_read(&regs, s1);
                rd_val = ((rs1_val as u32).wrapping_shl(shamt as u32 & 31) as i32) as i64 as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Slliw
            }
            Inst::Srliw { rd: d, rs1: s1, shamt } => {
                rd = d; rs1 = s1; imm = shamt as i32;
                rs1_val = rv_read(&regs, s1);
                rd_val = ((rs1_val as u32).wrapping_shr(shamt as u32 & 31) as i32) as i64 as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Srliw
            }
            Inst::Sraiw { rd: d, rs1: s1, shamt } => {
                rd = d; rs1 = s1; imm = shamt as i32;
                rs1_val = rv_read(&regs, s1);
                rd_val = ((rs1_val as i32).wrapping_shr(shamt as u32 & 31)) as i64 as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Sraiw
            }
            Inst::Add { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = rs1_val.wrapping_add(rs2_val);
                rv_write(&mut regs, d, rd_val);
                OpKind::Add
            }
            Inst::Sub { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = rs1_val.wrapping_sub(rs2_val);
                rv_write(&mut regs, d, rd_val);
                OpKind::Sub
            }
            Inst::Sll { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = rs1_val.wrapping_shl(rs2_val as u32 & 63);
                rv_write(&mut regs, d, rd_val);
                OpKind::Sll
            }
            Inst::Srl { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = rs1_val.wrapping_shr(rs2_val as u32 & 63);
                rv_write(&mut regs, d, rd_val);
                OpKind::Srl
            }
            Inst::Sra { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = (rs1_val as i64).wrapping_shr(rs2_val as u32 & 63) as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Sra
            }
            Inst::Slt { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = ((rs1_val as i64) < (rs2_val as i64)) as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Slt
            }
            Inst::Sltu { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = (rs1_val < rs2_val) as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Sltu
            }
            Inst::Xor { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = rs1_val ^ rs2_val;
                rv_write(&mut regs, d, rd_val);
                OpKind::Xor
            }
            Inst::Or { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = rs1_val | rs2_val;
                rv_write(&mut regs, d, rd_val);
                OpKind::Or
            }
            Inst::And { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = rs1_val & rs2_val;
                rv_write(&mut regs, d, rd_val);
                OpKind::And
            }
            Inst::Addw { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = (rs1_val as i32).wrapping_add(rs2_val as i32) as i64 as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Addw
            }
            Inst::Subw { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = (rs1_val as i32).wrapping_sub(rs2_val as i32) as i64 as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Subw
            }
            Inst::Sllw { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = ((rs1_val as u32).wrapping_shl(rs2_val as u32 & 31) as i32) as i64 as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Sllw
            }
            Inst::Srlw { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = ((rs1_val as u32).wrapping_shr(rs2_val as u32 & 31) as i32) as i64 as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Srlw
            }
            Inst::Sraw { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = ((rs1_val as i32).wrapping_shr(rs2_val as u32 & 31)) as i64 as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Sraw
            }
            Inst::Mul { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = rs1_val.wrapping_mul(rs2_val);
                rv_write(&mut regs, d, rd_val);
                OpKind::Mul
            }
            Inst::Mulh { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = (((rs1_val as i64 as i128) * (rs2_val as i64 as i128)) >> 64) as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Mulh
            }
            Inst::Mulhsu { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = (((rs1_val as i64 as i128) * (rs2_val as u128 as i128)) >> 64) as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Mulhsu
            }
            Inst::Mulhu { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = (((rs1_val as u128) * (rs2_val as u128)) >> 64) as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Mulhu
            }
            Inst::Div { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                let (a, b) = (rs1_val as i64, rs2_val as i64);
                rd_val = if b == 0 {
                    u64::MAX
                } else if a == i64::MIN && b == -1 {
                    i64::MIN as u64
                } else {
                    (a / b) as u64
                };
                rv_write(&mut regs, d, rd_val);
                OpKind::Div
            }
            Inst::Divu { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = if rs2_val == 0 { u64::MAX } else { rs1_val / rs2_val };
                rv_write(&mut regs, d, rd_val);
                OpKind::Divu
            }
            Inst::Rem { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                let (a, b) = (rs1_val as i64, rs2_val as i64);
                rd_val = if b == 0 {
                    a as u64
                } else if a == i64::MIN && b == -1 {
                    0
                } else {
                    (a % b) as u64
                };
                rv_write(&mut regs, d, rd_val);
                OpKind::Rem
            }
            Inst::Remu { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = if rs2_val == 0 { rs1_val } else { rs1_val % rs2_val };
                rv_write(&mut regs, d, rd_val);
                OpKind::Remu
            }
            Inst::Mulw { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                rd_val = (rs1_val as i32).wrapping_mul(rs2_val as i32) as i64 as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Mulw
            }
            Inst::Divw { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                let (a, b) = (rs1_val as i32, rs2_val as i32);
                rd_val = if b == 0 {
                    u64::MAX
                } else if a == i32::MIN && b == -1 {
                    i32::MIN as i64 as u64
                } else {
                    (a / b) as i64 as u64
                };
                rv_write(&mut regs, d, rd_val);
                OpKind::Divw
            }
            Inst::Divuw { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                let (a, b) = (rs1_val as u32, rs2_val as u32);
                rd_val = if b == 0 { u64::MAX } else { (a / b) as i32 as i64 as u64 };
                rv_write(&mut regs, d, rd_val);
                OpKind::Divuw
            }
            Inst::Remw { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                let (a, b) = (rs1_val as i32, rs2_val as i32);
                rd_val = if b == 0 {
                    a as i64 as u64
                } else if a == i32::MIN && b == -1 {
                    0
                } else {
                    (a % b) as i64 as u64
                };
                rv_write(&mut regs, d, rd_val);
                OpKind::Remw
            }
            Inst::Remuw { rd: d, rs1: s1, rs2: s2 } => {
                rd = d; rs1 = s1; rs2 = s2;
                rs1_val = rv_read(&regs, s1); rs2_val = rv_read(&regs, s2);
                let (a, b) = (rs1_val as u32, rs2_val as u32);
                rd_val = if b == 0 { a as i32 as i64 as u64 } else { (a % b) as i32 as i64 as u64 };
                rv_write(&mut regs, d, rd_val);
                OpKind::Remuw
            }
            Inst::Lui { rd: d, imm: im } => {
                rd = d; imm = im;
                rd_val = im as i64 as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Lui
            }
            Inst::Auipc { rd: d, imm: im } => {
                rd = d; imm = im;
                let v = CODE_BASE.wrapping_add(pc).wrapping_add(im as u32);
                rd_val = v as i32 as i64 as u64;
                rv_write(&mut regs, d, rd_val);
                OpKind::Auipc
            }
            Inst::Jal { rd: d, imm: im } => {
                rd = d; imm = im;
                if d != 0 {
                    rd_val = CODE_BASE.wrapping_add(fall_pc) as u64;
                    rv_write(&mut regs, d, rd_val);
                }
                let target = (pc as i64).wrapping_add(im as i64) as u32;
                next_idx = Some(find_idx_for_pc(&pre, target).ok_or_else(|| {
                    TraceError::UnsupportedInst(format!("invalid jal target {target:#x}"))
                })?);
                OpKind::Jal
            }
            Inst::Jalr { rd: d, rs1: s1, imm: im } => {
                rd = d; rs1 = s1; imm = im;
                rs1_val = rv_read(&regs, s1);
                let target_va = (rs1_val as u32).wrapping_add(im as u32);
                if d != 0 {
                    rd_val = CODE_BASE.wrapping_add(fall_pc) as u64;
                    rv_write(&mut regs, d, rd_val);
                }
                let target_off = target_va.wrapping_sub(CODE_BASE);
                next_idx = Some(find_idx_for_pc(&pre, target_off).ok_or_else(|| {
                    TraceError::UnsupportedInst(format!("invalid jalr target {target_off:#x}"))
                })?);
                OpKind::Jalr
            }
            Inst::Beq { rs1: s1, rs2: s2, imm: im }
            | Inst::Bne { rs1: s1, rs2: s2, imm: im }
            | Inst::Blt { rs1: s1, rs2: s2, imm: im }
            | Inst::Bge { rs1: s1, rs2: s2, imm: im }
            | Inst::Bltu { rs1: s1, rs2: s2, imm: im }
            | Inst::Bgeu { rs1: s1, rs2: s2, imm: im } => {
                rs1 = s1; rs2 = s2; imm = im;
                rs1_val = rv_read(&regs, s1);
                rs2_val = rv_read(&regs, s2);
                let (taken, kind) = match pinst.inst {
                    Inst::Beq { .. } => (rs1_val == rs2_val, OpKind::Beq),
                    Inst::Bne { .. } => (rs1_val != rs2_val, OpKind::Bne),
                    Inst::Blt { .. } => ((rs1_val as i64) < (rs2_val as i64), OpKind::Blt),
                    Inst::Bge { .. } => ((rs1_val as i64) >= (rs2_val as i64), OpKind::Bge),
                    Inst::Bltu { .. } => (rs1_val < rs2_val, OpKind::Bltu),
                    Inst::Bgeu { .. } => (rs1_val >= rs2_val, OpKind::Bgeu),
                    _ => unreachable!(),
                };
                if taken {
                    let target = (pc as i64).wrapping_add(im as i64) as u32;
                    next_idx = Some(find_idx_for_pc(&pre, target).ok_or_else(|| {
                        TraceError::UnsupportedInst(format!("invalid branch target {target:#x}"))
                    })?);
                }
                kind
            }
            Inst::Fallthrough | Inst::Fence | Inst::FenceI => OpKind::Fallthrough,
            Inst::Ecalli { imm: im } => {
                imm = im;
                opcode_counts[OpKind::Ecalli as usize] += 1;
                steps.push(TraceStep {
                    step: step_num as u64,
                    pc,
                    next_pc: fall_pc,
                    op: OpKind::Ecalli,
                    rd: 0,
                    rs1: 0,
                    rs2: 0,
                    imm,
                    rs1_val: 0,
                    rs2_val: 0,
                    rd_val: 0,
                    mem_addr: 0,
                    mem_val: 0,
                    mem_size: 0,
                    mem_is_write: false,
                });
                exit_pc = fall_pc;
                exit_reason = if im == 0 { ExitReason::Halt } else { ExitReason::Panic };
                break;
            }
            other => {
                return Err(TraceError::UnsupportedInst(format!("{other:?} at pc={pc:#x}")));
            }
        };

        let resolved_next_idx = next_idx.unwrap_or(idx + 1);
        let resolved_next_pc = if resolved_next_idx < insts.len() {
            insts[resolved_next_idx].pc
        } else {
            fall_pc
        };

        opcode_counts[op as usize] += 1;
        steps.push(TraceStep {
            step: step_num as u64,
            pc,
            next_pc: resolved_next_pc,
            op,
            rd,
            rs1,
            rs2,
            imm,
            rs1_val,
            rs2_val,
            rd_val: if rd == 0 { 0 } else { rd_val },
            mem_addr,
            mem_val,
            mem_size,
            mem_is_write,
        });

        if resolved_next_idx >= insts.len() {
            exit_pc = resolved_next_pc;
            exit_reason = ExitReason::Panic;
            break;
        }
        idx = resolved_next_idx;
        if step_num + 1 == max_steps {
            return Err(TraceError::StepLimitExceeded(max_steps));
        }
    }

    let final_regs = snapshot_rv16(&regs);
    let return_value = regs.gpr[7]; // a0 (x10)
    let init_words: Vec<(u32, u64)> = mem_tracker
        .words
        .iter()
        .map(|(&addr, &(init_v, _, _))| (addr, init_v))
        .collect();
    let final_words: Vec<(u32, u64)> = mem_tracker
        .words
        .iter()
        .map(|(&addr, &(_, _, final_v))| (addr, final_v))
        .collect();
    let mut final_ram = vec![0u8; init_img.len()];
    for (i, b) in final_ram.iter_mut().enumerate() {
        *b = mem.read_u8(DATA_BASE + i as u32).unwrap_or(0);
    }

    Ok(ExecutionTrace {
        code: blob.code.clone(),
        code_base: CODE_BASE,
        data_base: DATA_BASE,
        entry_pc,
        exit_pc,
        initial_regs,
        final_regs,
        return_value,
        steps,
        mem_events: mem_tracker.events,
        init_words,
        final_words,
        opcode_counts,
        exit_reason,
        final_ram,
    })
}

/// Compile a freestanding C source file directly to RV64EM ELF via `clang` + `ld.lld`
/// and link it into a runnable Alley PVM2 [`ProgramBlob`] via `nub_linker::link_elf`.
pub fn compile_c_to_pvm2(c_source: &Path, work_dir: &Path) -> Result<ProgramBlob, TraceError> {
    std::fs::create_dir_all(work_dir)?;
    let obj = work_dir.join("guest.o");
    let elf = work_dir.join("guest.elf");

    let cc = Command::new("clang")
        .args([
            "--target=riscv64-unknown-none-elf",
            "-march=rv64em",
            "-mabi=lp64e",
            "-fPIE",
            "-O2",
            "-ffreestanding",
            "-fno-builtin",
            "-fno-stack-protector",
            "-fno-jump-tables",
            "-ffunction-sections",
            "-fdata-sections",
            "-c",
        ])
        .arg(c_source)
        .arg("-o")
        .arg(&obj)
        .output()?;
    if !cc.status.success() {
        return Err(TraceError::Compiler(
            String::from_utf8_lossy(&cc.stderr).into_owned(),
        ));
    }

    let ld = Command::new("ld.lld")
        .args([
            "--emit-relocs",
            "--unique",
            "--gc-sections",
            "-e",
            "__nub_rt_ep_0_trampoline",
        ])
        .arg(&obj)
        .arg("-o")
        .arg(&elf)
        .output()?;
    if !ld.status.success() {
        return Err(TraceError::Compiler(
            String::from_utf8_lossy(&ld.stderr).into_owned(),
        ));
    }

    let elf_bytes = std::fs::read(&elf)?;
    nub_linker::link_elf(&elf_bytes).map_err(|e| TraceError::Linker(e.to_string()))
}
