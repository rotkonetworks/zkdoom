//! Public statement, honest executor / witness generator, and the prove / verify API.
//!
//! The executor is a microcode interpreter written independently of the tracer: it runs
//! the program from the public initial state and emits the full witness. Tests
//! cross-check its final state against `nub_exec`'s reference interpreter.

use std::collections::HashMap;

use ligerito_binary_fields::{BinaryFieldElement, BinaryElem32};
use nub_exec::ecall::{EcallHandler, EcallKind, EcallResult};
use nub_exec::exit::ExitReason;
use nub_exec::mem::{Access, MapError, MemAccess, Memory, perm};
use nub_exec::regs::Regs;
use nub_program::ProgramBlob;
use nub_program::abi::{CODE_BASE, DATA_BASE};

use crate::cpu::{CpuAir, CpuLayout, CpuPublic};
use crate::engine::{self, Air, Bus, Proof};
use crate::field::Fe;
use crate::md::{MdAir, MdRow};
use crate::micro::{Isa, M, MD_FLAGS, Micro, NM, NSLOTS, decode_program, flag, get, reg_field, slot_of};
use crate::tables::{MemAir, PageAir, RomAir, Word};

/// The public statement: "running `code` from this initial state halts (via `ecalli 0`)
/// after exactly `steps` instructions in this final state". Gas is not metered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    pub code: Vec<u8>,
    pub code_base: u32,
    pub muldiv: bool,
    pub bitmanip: bool,
    pub entry_pc: u32,
    pub init_regs: [u64; NSLOTS],
    /// The 8-byte words this execution touches (distinct), with initial and final values.
    /// The verifier of a run checks the initial values against the true memory state.
    pub words: Vec<Word>,
    pub steps: usize,
    pub exit_pc: u32,
    pub final_regs: [u64; NSLOTS],
    /// Gas at entry and at halt (PVM2 metering: block pre-reserve gate, block cost,
    /// copy-on-write page charges, host-call floor).
    pub gas_init: u64,
    pub gas_final: u64,
    /// Data pages this execution stores to: (base address, dirty before, dirty after).
    pub pages: Vec<(u32, bool, bool)>,
    /// Public host-call transcript (`ecalli k` / `ecall.jar`), in execution order.
    pub host_calls: Vec<HostCall>,
    /// How this execution (segment) ends.
    pub end: End,
    /// Whether the entry instruction must be a gas-block start (first segment, or the
    /// previous segment ended in a taken jump).
    pub entry_gbs: bool,
}

/// How a proven execution segment ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The last step is a host call that exits (reason in the transcript).
    Exit,
    /// The last step is `trap`.
    Trap,
    /// Execution continues in the next segment at `exit_pc`; `taken` = the last step was a
    /// taken jump (so the next segment's entry must be a block start).
    Continue { taken: bool },
}

/// One host call: what the host did, as seen by the guest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostCall {
    /// 0-based step index of the `ecalli` / `ecall.jar` instruction.
    pub step: usize,
    /// `ecalli` number (0 for `ecall.jar`).
    pub imm: u32,
    pub jar: bool,
    /// Full register file after the host returned.
    pub regs_out: [u64; NSLOTS],
    /// Memory words written by the host: (word address, new value), distinct addresses.
    pub writes: Vec<(u32, u64)>,
    /// `Some(reason)` if the host ended the execution here.
    pub exit: Option<ExitReason>,
}

impl Claim {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(b"pvm2-zkvm-claim-v1");
        b.extend_from_slice(&(self.code.len() as u64).to_le_bytes());
        b.extend_from_slice(&self.code);
        b.extend_from_slice(&self.code_base.to_le_bytes());
        b.push(self.muldiv as u8);
        b.push(self.bitmanip as u8);
        b.extend_from_slice(&self.entry_pc.to_le_bytes());
        for r in self.init_regs {
            b.extend_from_slice(&r.to_le_bytes());
        }
        b.extend_from_slice(&(self.words.len() as u64).to_le_bytes());
        for w in &self.words {
            b.extend_from_slice(&w.addr.to_le_bytes());
            b.extend_from_slice(&w.init.to_le_bytes());
            b.extend_from_slice(&w.fin.to_le_bytes());
            b.push(w.writable as u8);
        }
        b.extend_from_slice(&(self.steps as u64).to_le_bytes());
        b.extend_from_slice(&self.exit_pc.to_le_bytes());
        for r in self.final_regs {
            b.extend_from_slice(&r.to_le_bytes());
        }
        b.extend_from_slice(&self.gas_init.to_le_bytes());
        b.extend_from_slice(&self.gas_final.to_le_bytes());
        b.extend_from_slice(&(self.pages.len() as u64).to_le_bytes());
        for &(a, d0, d1) in &self.pages {
            b.extend_from_slice(&a.to_le_bytes());
            b.push(d0 as u8);
            b.push(d1 as u8);
        }
        b.extend_from_slice(&(self.host_calls.len() as u64).to_le_bytes());
        for h in &self.host_calls {
            b.extend_from_slice(&(h.step as u64).to_le_bytes());
            b.extend_from_slice(&h.imm.to_le_bytes());
            b.push(h.jar as u8);
            for r in h.regs_out {
                b.extend_from_slice(&r.to_le_bytes());
            }
            b.extend_from_slice(&(h.writes.len() as u64).to_le_bytes());
            for &(a, v) in &h.writes {
                b.extend_from_slice(&a.to_le_bytes());
                b.extend_from_slice(&v.to_le_bytes());
            }
            let e = h.exit.as_ref().map(|e| format!("{e:?}")).unwrap_or_default();
            b.extend_from_slice(&(e.len() as u64).to_le_bytes());
            b.extend_from_slice(e.as_bytes());
        }
        b.push(match self.end {
            End::Exit => 0,
            End::Trap => 1,
            End::Continue { taken: false } => 2,
            End::Continue { taken: true } => 3,
        });
        b.push(self.entry_gbs as u8);
        b
    }

    /// Structural well-formedness of the host transcript (checked by the verifier).
    pub fn well_formed(&self) -> bool {
        let mut a: Vec<u32> = self.words.iter().map(|w| w.addr).collect();
        a.sort_unstable();
        if a.windows(2).any(|w| w[0] == w[1]) || a.iter().any(|x| x % 8 != 0) {
            return false;
        }
        let mut p: Vec<u32> = self.pages.iter().map(|x| x.0).collect();
        p.sort_unstable();
        if p.windows(2).any(|w| w[0] == w[1]) {
            return false;
        }
        if self.steps == 0 {
            return false;
        }
        let mut prev: Option<usize> = None;
        for (i, h) in self.host_calls.iter().enumerate() {
            if h.step >= self.steps || prev.is_some_and(|p| h.step <= p) {
                return false;
            }
            prev = Some(h.step);
            if h.jar && h.imm != 0 {
                return false;
            }
            let mut addrs: Vec<u32> = h.writes.iter().map(|w| w.0).collect();
            addrs.sort_unstable();
            if addrs.windows(2).any(|w| w[0] == w[1]) || addrs.iter().any(|a| a % 8 != 0) {
                return false;
            }
            let is_last = i + 1 == self.host_calls.len();
            let should_exit = is_last && self.end == End::Exit && h.step + 1 == self.steps;
            if h.exit.is_some() != should_exit {
                return false;
            }
        }
        // an exiting segment must end with the exiting host call
        self.end != End::Exit || self.host_calls.last().is_some_and(|h| h.exit.is_some())
    }

    /// How the execution ended.
    pub fn exit_reason(&self) -> Option<ExitReason> {
        match self.end {
            End::Trap => Some(ExitReason::Trap),
            End::Exit => self.host_calls.last().and_then(|h| h.exit.clone()),
            End::Continue { .. } => None,
        }
    }

    pub fn isa(&self) -> Isa {
        Isa { muldiv: self.muldiv, bitmanip: self.bitmanip }
    }

    /// Value of the PVM2 return register `a0` (x10) at halt.
    pub fn return_value(&self) -> u64 {
        self.final_regs[slot_of(10).unwrap()]
    }
}

#[derive(Debug)]
pub enum VmError {
    NoSuchEndpoint(u8),
    Unsupported { pc: u32, inst: String },
    Fault { pc: u32, addr: u32 },
    BadJump { pc: u32, target: u32 },
    OutOfGas { pc: u32 },
    StepLimit(usize),
    HostPanic { pc: u32 },
}

impl std::fmt::Display for VmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for VmError {}

/// Initial state for `blob` at `endpoint` with `args` in a0..a3 (mirrors the PVM2 loader).
pub fn initial_state(
    blob: &ProgramBlob,
    endpoint: u8,
    args: [u64; 4],
    ram_override: Option<&[u8]>,
) -> Result<(u32, [u64; NSLOTS], Vec<Word>, Vec<(u32, bool)>), VmError> {
    let ep = blob.endpoints.get(&endpoint).ok_or(VmError::NoSuchEndpoint(endpoint))?;
    let mut image = blob.memory_image();
    if let Some(o) = ram_override {
        let n = o.len().min(image.len());
        image[..n].copy_from_slice(&o[..n]);
    }
    let mut ro = vec![false; image.len()];
    for r in blob.regions.iter().filter(|r| r.kind.is_read_only()) {
        let off = (r.start() - DATA_BASE as u64) as usize;
        for b in ro.iter_mut().skip(off).take(r.size() as usize) {
            *b = true;
        }
    }
    let mut words = Vec::new();
    // Code is readable (read-only). Only whole words: a partial trailing word would admit
    // reads of bytes that fault in the interpreter.
    for (i, ch) in blob.code.chunks_exact(8).enumerate() {
        let v = u64::from_le_bytes(ch.try_into().unwrap());
        words.push(Word { addr: CODE_BASE + 8 * i as u32, init: v, fin: v, writable: false });
    }
    for (i, ch) in image.chunks_exact(8).enumerate() {
        let v = u64::from_le_bytes(ch.try_into().unwrap());
        let writable = !ro[8 * i..8 * i + 8].iter().any(|&b| b);
        words.push(Word { addr: DATA_BASE + 8 * i as u32, init: v, fin: v, writable });
    }
    let mut regs = [0u64; NSLOTS];
    for (&idx, &val) in &ep.initial_regs {
        if (idx as usize) < NSLOTS {
            regs[idx as usize] = val;
        }
    }
    for (i, v) in args.iter().enumerate() {
        regs[7 + i] = *v;
    }
    let page = nub_program::abi::PAGE_SIZE as usize;
    let pages = (0..image.len() / page)
        .filter(|&i| !ro[i * page..(i + 1) * page].iter().any(|&b| b))
        .map(|i| (DATA_BASE + (i * page) as u32, false))
        .collect();
    Ok((ep.entry_pc as u32, regs, words, pages))
}

/// Guest memory as seen by a host-call handler (nub's `Memory` trait), backed by the
/// executor's word store. Mirrors `CopyingMemory`: the data image is readable/writable by
/// the host regardless of page permissions; code is not visible.
pub struct HostMem<'a> {
    words: &'a mut [u64],
    meta: &'a [Word],
    word_of: &'a HashMap<u32, usize>,
    /// words written so far, with their value before the first write
    pub dirty: Vec<(usize, u64)>,
}

impl HostMem<'_> {
    fn idx(&self, addr: u32) -> Option<usize> {
        if addr < DATA_BASE {
            return None;
        }
        self.word_of.get(&(addr & !7)).copied()
    }
    fn rd(&self, addr: u32, n: u32) -> Option<u64> {
        let mut v = 0u64;
        for i in 0..n {
            let a = addr.wrapping_add(i);
            let w = self.idx(a)?;
            v |= ((self.words[w] >> (8 * (a & 7))) & 0xff) << (8 * i);
        }
        Some(v)
    }
    fn wr(&mut self, addr: u32, n: u32, val: u64) -> bool {
        if (0..n).any(|i| self.idx(addr.wrapping_add(i)).is_none()) {
            return false;
        }
        for i in 0..n {
            let a = addr.wrapping_add(i);
            let w = self.idx(a).unwrap();
            let sh = 8 * (a & 7);
            if !self.dirty.iter().any(|d| d.0 == w) {
                self.dirty.push((w, self.words[w]));
            }
            self.words[w] = (self.words[w] & !(0xff << sh)) | (((val >> (8 * i)) & 0xff) << sh);
        }
        true
    }
}

impl Memory for HostMem<'_> {
    fn read_u8(&self, a: u32) -> Option<u8> { self.rd(a, 1).map(|v| v as u8) }
    fn read_u16_le(&self, a: u32) -> Option<u16> { self.rd(a, 2).map(|v| v as u16) }
    fn read_u32_le(&self, a: u32) -> Option<u32> { self.rd(a, 4).map(|v| v as u32) }
    fn read_u64_le(&self, a: u32) -> Option<u64> { self.rd(a, 8) }
    fn write_u8(&mut self, a: u32, v: u8) -> bool { self.wr(a, 1, v as u64) }
    fn write_u16_le(&mut self, a: u32, v: u16) -> bool { self.wr(a, 2, v as u64) }
    fn write_u32_le(&mut self, a: u32, v: u32) -> bool { self.wr(a, 4, v as u64) }
    fn write_u64_le(&mut self, a: u32, v: u64) -> bool { self.wr(a, 8, v) }
    fn map_region(&mut self, _: u64, _: u64, _: Access, _: Option<&[u8]>) -> Result<(), MapError> {
        Err(MapError::Overflow)
    }
    fn perm_of(&self, a: u32) -> u8 {
        match self.idx(a) {
            Some(w) if self.meta[w].writable => perm::RW,
            Some(_) => perm::RO,
            None => perm::NONE,
        }
    }
    fn read(&self, addr: u32, len: usize) -> Result<Vec<u8>, MemAccess> {
        (0..len as u32)
            .map(|i| self.read_u8(addr.wrapping_add(i)).ok_or(MemAccess::PageFault(addr & !0xfff)))
            .collect()
    }
    fn write(&mut self, addr: u32, data: &[u8]) -> Result<(), MemAccess> {
        for (i, &b) in data.iter().enumerate() {
            if !self.write_u8(addr.wrapping_add(i as u32), b) {
                return Err(MemAccess::PageFault(addr & !0xfff));
            }
        }
        Ok(())
    }
}

/// Default host: `ecalli 0` halts, anything else panics (the PVM2 test convention).
pub struct HaltOnEcalli0;
impl EcallHandler for HaltOnEcalli0 {
    fn handle(&mut self, kind: EcallKind, _r: &mut Regs, _m: &mut dyn Memory) -> EcallResult {
        match kind {
            EcallKind::Ecalli(0) => EcallResult::Exit(ExitReason::Halt),
            _ => EcallResult::Exit(ExitReason::Panic),
        }
    }
}

/// A deliberately wrong step, for soundness testing: at `step`, XOR the value written to
/// `rd` with `xor` and keep executing consistently from the corrupted state.
#[derive(Clone, Copy, Debug)]
pub struct Tamper {
    pub step: usize,
    pub xor: u64,
}

/// Full witness: committed columns for every table, plus the resulting claim.
pub struct Witness {
    pub claim: Claim,
    pub cpu: Vec<Vec<u32>>,
    pub rom_lt: Vec<u32>,
    pub mem_lt: Vec<u32>,
    pub md: Vec<Vec<u32>>,
    pub zb: Vec<Vec<u32>>,
    pub page_lt: Vec<u32>,
    pub hostmem: Vec<Vec<u32>>,
}

fn log2_ceil(n: usize) -> usize {
    let mut l = 1;
    while (1usize << l) < n {
        l += 1;
    }
    l
}

pub struct Shapes {
    pub cpu: usize,
    pub rom: usize,
    pub mem: usize,
    pub md: usize,
    pub zb: usize,
    pub pages: usize,
    pub hostmem: usize,
}

pub fn shapes(claim: &Claim, n_insts: usize, n_md: usize, n_zb: usize) -> Shapes {
    Shapes {
        cpu: log2_ceil(claim.steps + 2),
        rom: log2_ceil(n_insts),
        mem: log2_ceil(claim.words.len()),
        md: log2_ceil(n_md.max(1)),
        zb: log2_ceil(n_zb.max(1)),
        pages: log2_ceil(claim.pages.len().max(1)),
        hostmem: log2_ceil(claim.host_calls.iter().map(|h| h.writes.len()).sum::<usize>().max(1)),
    }
}

#[inline]
fn tinv(v: u32) -> u32 {
    if v == 0 { 0 } else { BinaryElem32::from(v).inv().poly().value() }
}

fn bits_into(row: &mut [u32], start: usize, v: u64, w: usize) {
    for i in 0..w {
        row[start + i] = ((v >> i) & 1) as u32;
    }
}

/// Witness for `p + d + 1 == t`.
fn lt_witness(row: &mut [u32], p_at: usize, d_at: usize, c_at: usize, l: usize, p: u64, t: u64) {
    assert!(p < t, "timestamp order violated");
    let d = t - p - 1;
    bits_into(row, p_at, p, l);
    bits_into(row, d_at, d, l);
    let mut cin = 1u64;
    for i in 0..l {
        let (pi, di) = ((p >> i) & 1, (d >> i) & 1);
        let cout = (pi & di) | (cin & (pi ^ di));
        row[c_at + i] = cout as u32;
        cin = cout;
    }
}

/// Witness for `x − y` (no borrow expected): writes result bits (if requested) and carries.
fn sub_witness(row: &mut [u32], x: u64, y: u64, out: Option<usize>, car: usize) -> u64 {
    let yy = !y;
    let mut cin = 1u64;
    for i in 0..64 {
        let (xi, yi) = ((x >> i) & 1, (yy >> i) & 1);
        let cout = (xi & yi) | (cin & (xi ^ yi));
        row[car + i] = cout as u32;
        cin = cout;
    }
    let o = x.wrapping_sub(y);
    if let Some(at) = out {
        bits_into(row, at, o, 64);
    }
    o
}

/// MUL/DIV semantics (PVM2 = RISC-V M).
pub fn md_eval(m: &Micro, a: u64, b: u64) -> u64 {
    let f = |x: M| flag(m, x);
    let (sa, sb) = (a as i64, b as i64);
    let (wa, wb) = (a as i32, b as i32);
    if f(M::M_MUL) {
        a.wrapping_mul(b)
    } else if f(M::M_MULH) {
        (((sa as i128) * (sb as i128)) >> 64) as u64
    } else if f(M::M_MULHSU) {
        (((sa as i128) * (b as u128 as i128)) >> 64) as u64
    } else if f(M::M_MULHU) {
        (((a as u128) * (b as u128)) >> 64) as u64
    } else if f(M::M_MULW) {
        wa.wrapping_mul(wb) as i64 as u64
    } else if f(M::M_DIV) {
        if sb == 0 { u64::MAX } else if sa == i64::MIN && sb == -1 { a } else { (sa / sb) as u64 }
    } else if f(M::M_DIVU) {
        a.checked_div(b).unwrap_or(u64::MAX)
    } else if f(M::M_REM) {
        if sb == 0 { a } else if sa == i64::MIN && sb == -1 { 0 } else { (sa % sb) as u64 }
    } else if f(M::M_REMU) {
        if b == 0 { a } else { a % b }
    } else if f(M::M_DIVW) {
        (if wb == 0 { -1 } else if wa == i32::MIN && wb == -1 { wa } else { wa / wb }) as i64 as u64
    } else if f(M::M_DIVUW) {
        ((a as u32).checked_div(b as u32).unwrap_or(u32::MAX)) as i32 as i64 as u64
    } else if f(M::M_REMW) {
        (if wb == 0 { wa } else if wa == i32::MIN && wb == -1 { 0 } else { wa % wb }) as i64 as u64
    } else if f(M::M_REMUW) {
        (if b as u32 == 0 { a as u32 } else { (a as u32) % (b as u32) }) as i32 as i64 as u64
    } else {
        unreachable!("not a MUL/DIV op")
    }
}

/// One executed step (enough to rebuild any segment's witness).
#[derive(Clone, Debug)]
pub struct Step {
    pub idx: usize,
    pub pc: u32,
    pub regs: [u64; NSLOTS],
    pub rd_val: u64,
    pub npc: u32,
    pub taken: bool,
    pub mem: Option<MemStep>,
    pub md: Option<(u64, u64, u64)>,
    pub zb: Option<(crate::zb::Z, u64, u64)>,
    pub gas: u64,
    /// page index and dirty-before for the (up to two) pages a store touches
    pub pg: [Option<(usize, bool)>; 2],
    /// host memory writes: (word index, old value, new value)
    pub hw: Vec<(usize, u64, u64)>,
}

#[derive(Clone, Copy, Debug)]
pub struct MemStep {
    pub addr: u32,
    pub span: bool,
    pub w0: usize,
    pub w1: Option<usize>,
    pub old0: u64,
    pub old1: u64,
    pub new0: u64,
    pub new1: u64,
}

/// A complete execution, before it is cut into proven segments.
pub struct Trace {
    pub code: Vec<u8>,
    pub code_base: u32,
    pub isa: Isa,
    pub micro: Vec<Micro>,
    /// the full memory image (initial values) and writable data pages
    pub image: Vec<Word>,
    pub page_addrs: Vec<u32>,
    pub steps: Vec<Step>,
    pub host_calls: Vec<HostCall>,
    pub final_regs: [u64; NSLOTS],
    pub gas_final: u64,
    pub exit_pc: u32,
    pub trap: bool,
}

/// Run the program from its initial state, recording every step.
pub fn run(
    code: &[u8],
    code_base: u32,
    isa: Isa,
    entry_pc: u32,
    init_regs: [u64; NSLOTS],
    words: Vec<Word>,
    pages: Vec<(u32, bool)>,
    gas_init: u64,
    max_steps: usize,
    tamper: Option<Tamper>,
    host: &mut dyn EcallHandler,
) -> Result<Trace, VmError> {
    let (pre, micro) = decode_program(code, code_base, isa);
    let idx_of: HashMap<u32, usize> =
        micro.iter().enumerate().map(|(i, m)| (get(m, M::PC), i)).collect();
    let word_of: HashMap<u32, usize> =
        words.iter().enumerate().map(|(i, w)| (w.addr, i)).collect();
    let mut mem: Vec<u64> = words.iter().map(|w| w.init).collect();
    let page_of: HashMap<u32, usize> =
        pages.iter().enumerate().map(|(i, &(a, _))| (a, i)).collect();
    let mut dirty: Vec<bool> = pages.iter().map(|p| p.1).collect();
    let mut gas = gas_init;

    let mut regs = init_regs;
    let mut idx = *idx_of.get(&entry_pc).ok_or(VmError::BadJump { pc: entry_pc, target: entry_pc })?;
    if !flag(&micro[idx], M::GBS) {
        return Err(VmError::BadJump { pc: entry_pc, target: entry_pc });
    }
    let read = |regs: &[u64; NSLOTS], x: u8| slot_of(x).map(|s| regs[s]).unwrap_or(0);
    let mut steps: Vec<Step> = Vec::new();
    let mut host_calls: Vec<HostCall> = Vec::new();
    let (exit_pc, trap);
    loop {
        if steps.len() >= max_steps {
            return Err(VmError::StepLimit(max_steps));
        }
        let m = &micro[idx];
        let pc = get(m, M::PC);
        if flag(m, M::UNSUP) {
            return Err(VmError::Unsupported { pc, inst: format!("{:?}", pre.insts[idx].inst) });
        }
        let f = |x: M| flag(m, x);
        let gas_before = gas;
        let thr = (get(m, M::THR_LO) as u64) | ((get(m, M::THR_HI) as u64) << 32);
        let sch = (get(m, M::SCH_LO) as u64) | ((get(m, M::SCH_HI) as u64) << 32);
        if gas < thr || gas < sch {
            return Err(VmError::OutOfGas { pc });
        }
        gas -= sch;
        let mut pg: [Option<(usize, bool)>; 2] = [None, None];
        let rs1v = read(&regs, reg_field(m, M::RS10));
        let rs2v = read(&regs, reg_field(m, M::RS20));
        let a = rs1v;
        let imm = (get(m, M::IMM_LO) as u64) | ((get(m, M::IMM_HI) as u64) << 32);
        let b = if f(M::IMMSEL) { imm } else { rs2v };
        let s = if f(M::INV) { a.wrapping_sub(b) } else { a.wrapping_add(b) };
        let lts = ((a as i64) < (b as i64)) as u64;
        let ltu = (a < b) as u64;
        let shamt = (b & if f(M::WSH) { 31 } else { 63 }) as u32;
        let shr = if f(M::LEFT) {
            a.wrapping_shl(shamt)
        } else if f(M::WSH) {
            if f(M::ARITH) { ((a as i32) as i64 >> shamt) as u64 } else { ((a as u32) as u64) >> shamt }
        } else if f(M::ARITH) {
            ((a as i64) >> shamt) as u64
        } else {
            a >> shamt
        };
        let sext32 = |v: u64| v as u32 as i32 as i64 as u64;
        let sv = (get(m, M::SV_LO) as u64) | ((get(m, M::SV_HI) as u64) << 32);

        let mut access = None;
        let mut loaded = 0u64;
        if f(M::MEM) {
            let addr = s as u32;
            let size = [(M::SZ1, 1u32), (M::SZ2, 2), (M::SZ4, 4), (M::SZ8, 8)]
                .iter()
                .find(|(z, _)| f(*z))
                .unwrap()
                .1;
            let o = addr & 7;
            let a0 = addr & !7;
            let span = o + size > 8;
            let w0 = *word_of.get(&a0).ok_or(VmError::Fault { pc, addr })?;
            let w1 = if span {
                Some(*word_of.get(&a0.wrapping_add(8)).ok_or(VmError::Fault { pc, addr })?)
            } else {
                None
            };
            let old0 = mem[w0];
            let old1 = w1.map(|w| mem[w]).unwrap_or(0);
            let conc = (old0 as u128) | ((old1 as u128) << 64);
            let raw = (conc >> (8 * o)) as u64;
            let (mut new0, mut new1) = (old0, old1);
            if f(M::STORE) {
                if !words[w0].writable || w1.is_some_and(|w| !words[w].writable) {
                    return Err(VmError::Fault { pc, addr });
                }
                // copy-on-write gas: first write to each touched page
                let p0 = a0 & !0xfff;
                let p1 = a0.wrapping_add(8) & !0xfff;
                let touched = if span && p1 != p0 { vec![p0, p1] } else { vec![p0] };
                for (k, pa) in touched.into_iter().enumerate() {
                    let pi = *page_of.get(&pa).ok_or(VmError::Fault { pc, addr })?;
                    let d = dirty[pi];
                    if !d {
                        gas = gas.checked_sub(crate::cpu::COW).ok_or(VmError::OutOfGas { pc })?;
                        dirty[pi] = true;
                    }
                    pg[k] = Some((pi, d));
                }
                let mask: u128 = if size == 8 { u64::MAX as u128 } else { (1u128 << (8 * size)) - 1 };
                let nc = (conc & !(mask << (8 * o))) | (((rs2v as u128) & mask) << (8 * o));
                new0 = nc as u64;
                new1 = (nc >> 64) as u64;
            } else {
                loaded = match size {
                    1 => if f(M::SGN) { raw as u8 as i8 as i64 as u64 } else { raw as u8 as u64 },
                    2 => if f(M::SGN) { raw as u16 as i16 as i64 as u64 } else { raw as u16 as u64 },
                    4 => if f(M::SGN) { raw as u32 as i32 as i64 as u64 } else { raw as u32 as u64 },
                    _ => raw,
                };
            }
            access = Some(MemStep { addr, span, w0, w1, old0, old1, new0, new1 });
            mem[w0] = new0;
            if let Some(w) = w1 {
                mem[w] = new1;
            }
        }

        let mut md = None;
        let mut zb = None;
        let mut rd_val = if f(M::ZB) {
            let op = crate::micro::zb_op(m);
            zb = Some((op, a, b));
            crate::zb::zb_eval(op, a, b)
        } else if f(M::MD) {
            let v = md_eval(m, a, rs2v);
            md = Some((a, rs2v, v));
            v
        } else {
            let mut v = 0u64;
            if f(M::R_S) { v = s; }
            if f(M::R_SW) { v = sext32(s); }
            if f(M::R_LTS) { v = lts; }
            if f(M::R_LTU) { v = ltu; }
            if f(M::R_AND) { v = a & b; }
            if f(M::R_OR) { v = a | b; }
            if f(M::R_XOR) { v = a ^ b; }
            if f(M::R_SH) { v = shr; }
            if f(M::R_SHW) { v = sext32(shr); }
            if f(M::R_SV) { v = sv; }
            if f(M::R_LD) { v = loaded; }
            v
        };
        if let Some(t) = tamper {
            if t.step == steps.len() {
                rd_val ^= t.xor;
                if let Some((a, b, _)) = md {
                    md = Some((a, b, rd_val));
                }
            }
        }

        let eq = a == b;
        let taken = f(M::JAL)
            || f(M::JALR)
            || (f(M::BR_EQ) && eq)
            || (f(M::BR_NE) && !eq)
            || (f(M::BR_LT) && lts == 1)
            || (f(M::BR_GE) && lts == 0)
            || (f(M::BR_LTU) && ltu == 1)
            || (f(M::BR_GEU) && ltu == 0);
        let target = if f(M::JALR) { (s as u32).wrapping_sub(code_base) } else { get(m, M::TGT) };
        let npc = if taken { target } else { get(m, M::FALL) };

        let regs_before = regs;
        if f(M::WR) {
            if let Some(sl) = slot_of(reg_field(m, M::RD0)) {
                regs[sl] = rd_val;
            }
        }
        let mut hw = Vec::new();
        let mut host_exit = None;
        if f(M::HOST) {
            let kind = if f(M::JAR) { EcallKind::Ecall } else { EcallKind::Ecalli(get(m, M::IMM_LO)) };
            let mut r = Regs::new();
            r.gpr = regs;
            r.pc = npc as u64;
            let mut hm = HostMem { words: &mut mem, meta: &words, word_of: &word_of, dirty: Vec::new() };
            let res = host.handle(kind, &mut r, &mut hm);
            let mut d = hm.dirty.clone();
            d.sort_unstable_by_key(|x| x.0);
            for (w, old) in d {
                hw.push((w, old, mem[w]));
            }
            regs = r.gpr;
            host_calls.push(HostCall {
                step: steps.len(),
                imm: if f(M::JAR) { 0 } else { get(m, M::IMM_LO) },
                jar: f(M::JAR),
                regs_out: regs,
                writes: hw.iter().map(|&(w, _, v)| (words[w].addr, v)).collect(),
                exit: match &res {
                    EcallResult::Exit(e) => Some(e.clone()),
                    EcallResult::Continue => None,
                },
            });
            if let EcallResult::Exit(e) = res {
                host_exit = Some(e);
            }
        }
        steps.push(Step {
            idx, pc, regs: regs_before, rd_val, npc, taken, mem: access, md, zb, gas: gas_before, pg, hw,
        });

        if host_exit.is_some() {
            exit_pc = npc;
            trap = false;
            break;
        }
        if f(M::TRAP) {
            exit_pc = pc;
            trap = true;
            break;
        }
        if f(M::HOST) {
            // the interpreter resumes at the next instruction (no block-start requirement)
            idx = *idx_of.get(&npc).ok_or(VmError::HostPanic { pc })?;
            continue;
        }
        match idx_of.get(&npc) {
            Some(&ni) if !taken || flag(&micro[ni], M::GBS) => idx = ni,
            _ => return Err(VmError::BadJump { pc, target: npc }),
        }
    }
    Ok(Trace {
        code: code.to_vec(),
        code_base,
        isa,
        micro,
        image: words,
        page_addrs: pages.iter().map(|p| p.0).collect(),
        steps,
        host_calls,
        final_regs: regs,
        gas_final: gas,
        exit_pc,
        trap,
    })
}

/// Run and build a single-segment witness for the whole execution.
pub fn execute(
    code: &[u8],
    code_base: u32,
    isa: Isa,
    entry_pc: u32,
    init_regs: [u64; NSLOTS],
    words: Vec<Word>,
    pages: Vec<(u32, bool)>,
    gas_init: u64,
    max_steps: usize,
    tamper: Option<Tamper>,
    host: &mut dyn EcallHandler,
) -> Result<Witness, VmError> {
    let tr = run(code, code_base, isa, entry_pc, init_regs, words, pages, gas_init, max_steps, tamper, host)?;
    let n = tr.steps.len();
    Ok(segment(&tr, 0, n))
}

/// Witness for steps `a..b` of a trace, as a self-contained segment.
pub fn segment(tr: &Trace, a: usize, b: usize) -> Witness {
    assert!(a < b && b <= tr.steps.len());
    let steps = &tr.steps[a..b];
    let n = tr.steps.len();
    let micro = &tr.micro;
    let read = |regs: &[u64; NSLOTS], x: u8| slot_of(x).map(|s| regs[s]).unwrap_or(0);

    // touched words and pages, in first-touch order
    let mut wloc: HashMap<usize, usize> = HashMap::new();
    let mut words: Vec<Word> = Vec::new();
    let mut touch = |w: usize, old: u64, new: u64, words: &mut Vec<Word>| {
        let i = *wloc.entry(w).or_insert_with(|| {
            let g = &tr.image[w];
            words.push(Word { addr: g.addr, init: old, fin: old, writable: g.writable });
            words.len() - 1
        });
        words[i].fin = new;
    };
    let mut ploc: HashMap<usize, usize> = HashMap::new();
    let mut pages: Vec<(u32, bool, bool)> = Vec::new();
    for st in steps {
        if let Some(ma) = st.mem {
            touch(ma.w0, ma.old0, ma.new0, &mut words);
            if let Some(w1) = ma.w1 {
                touch(w1, ma.old1, ma.new1, &mut words);
            }
        }
        for &(w, old, new) in &st.hw {
            touch(w, old, new, &mut words);
        }
        for &(pi, d) in st.pg.iter().flatten() {
            if !ploc.contains_key(&pi) {
                ploc.insert(pi, pages.len());
                pages.push((tr.page_addrs[pi], d, true));
            }
        }
    }
    let last = b == n;
    let (final_regs, gas_final, end, exit_pc) = if last {
        (tr.final_regs, tr.gas_final, if tr.trap { End::Trap } else { End::Exit }, tr.exit_pc)
    } else {
        let nx = &tr.steps[b];
        (nx.regs, nx.gas, End::Continue { taken: tr.steps[b - 1].taken }, nx.pc)
    };
    let claim = Claim {
        code: tr.code.clone(),
        code_base: tr.code_base,
        muldiv: tr.isa.muldiv,
        bitmanip: tr.isa.bitmanip,
        entry_pc: steps[0].pc,
        init_regs: steps[0].regs,
        words,
        steps: b - a,
        exit_pc,
        final_regs,
        gas_init: steps[0].gas,
        gas_final,
        pages,
        host_calls: tr
            .host_calls
            .iter()
            .filter(|h| h.step >= a && h.step < b)
            .map(|h| HostCall { step: h.step - a, ..h.clone() })
            .collect(),
        end,
        entry_gbs: a == 0 || tr.steps[a - 1].taken,
    };

    let n_md = steps.iter().filter(|s| s.md.is_some()).count();
    let n_zb = steps.iter().filter(|s| s.zb.is_some()).count();
    let sh = shapes(&claim, micro.len(), n_md, n_zb);
    let lay = CpuLayout::new(sh.cpu);
    let l = lay.l;
    let rows = 1usize << sh.cpu;
    let code_base = tr.code_base;
    let mut grid = vec![vec![0u32; lay.ncols]; rows];
    let mut md_rows: Vec<MdRow> = Vec::new();
    let mut hm_rows: Vec<Vec<u32>> = Vec::new();
    let mut zb_rows: Vec<crate::zb::ZbRow> = Vec::new();
    let mut rom_last = vec![0u64; micro.len()];
    let mut mem_last = vec![0u64; claim.words.len()];
    let mut page_last = vec![0u64; claim.pages.len()];

    for (k, st) in steps.iter().enumerate() {
        let t = (k + 1) as u64;
        let row = &mut grid[k + 1];
        let m = &micro[st.idx];
        let f = |x: M| flag(m, x);
        row[lay.f..lay.f + NM].copy_from_slice(m);
        lt_witness(row, lay.pf, lay.df, lay.cf, l, rom_last[st.idx], t);
        rom_last[st.idx] = t;
        for s in 0..NSLOTS {
            row[lay.reg_lo + s] = st.regs[s] as u32;
            row[lay.reg_hi + s] = (st.regs[s] >> 32) as u32;
        }
        let rs1v = read(&st.regs, reg_field(m, M::RS10));
        let rs2v = read(&st.regs, reg_field(m, M::RS20));
        row[lay.rs1_lo] = rs1v as u32;
        row[lay.rs1_hi] = (rs1v >> 32) as u32;
        row[lay.rs2_lo] = rs2v as u32;
        row[lay.rs2_hi] = (rs2v >> 32) as u32;
        let a = rs1v;
        let imm = (get(m, M::IMM_LO) as u64) | ((get(m, M::IMM_HI) as u64) << 32);
        let b = if f(M::IMMSEL) { imm } else { rs2v };
        bits_into(row, lay.a, a, 64);
        bits_into(row, lay.b, b, 64);
        let inv = f(M::INV) as u64;
        let bp = if inv == 1 { !b } else { b };
        let mut cin = inv;
        let mut s = 0u64;
        for i in 0..64 {
            let (ai, bi) = ((a >> i) & 1, (bp >> i) & 1);
            s |= (ai ^ bi ^ cin) << i;
            let cout = (ai & bi) | (cin & (ai ^ bi));
            row[lay.c + i] = cout as u32;
            cin = cout;
        }
        let (slo, shi) = (s as u32, (s >> 32) as u32);
        row[lay.zi_lo] = tinv(slo);
        row[lay.zi_hi] = tinv(shi);
        row[lay.zl] = (slo == 0) as u32;
        row[lay.zh] = (shi == 0) as u32;
        let x: u64 = if f(M::WSH) {
            if f(M::ARITH) { (a as u32 as i32 as i64) as u64 } else { a as u32 as u64 }
        } else {
            a
        };
        let fill = f(M::ARITH) && (x >> 63) & 1 == 1;
        let mut cur = x;
        for kk in 0..6 {
            let sk = if kk == 5 { (b >> 5) & 1 == 1 && !f(M::WSH) } else { (b >> kk) & 1 == 1 };
            if sk {
                let d = 1u32 << kk;
                cur = if f(M::LEFT) {
                    cur << d
                } else {
                    let v = cur >> d;
                    if fill { v | (!0u64 << (64 - d)) } else { v }
                };
            }
            bits_into(row, lay.sh + kk * 64, cur, 64);
        }
        let jt = (s as u32).wrapping_sub(code_base);
        bits_into(row, lay.jt, jt as u64, 32);
        let mut cin = 0u32;
        for i in 0..31 {
            let (ji, ci) = ((jt >> i) & 1, (code_base >> i) & 1);
            let cout = (ji & ci) | (cin & (ji ^ ci));
            row[lay.jc + i] = cout;
            cin = cout;
        }
        row[lay.rd_lo] = st.rd_val as u32;
        row[lay.rd_hi] = (st.rd_val >> 32) as u32;
        if !f(M::WR) && !f(M::MD) {
            row[lay.rd_lo] = 0;
            row[lay.rd_hi] = 0;
        }
        row[lay.npc] = st.npc;
        let mut carry = (s >> 3) & 1;
        for i in 4..32 {
            if i >= 5 {
                row[lay.k + i - 5] = carry as u32;
            }
            carry &= (s >> i) & 1;
        }
        bits_into(row, lay.vb, rs2v, 64);
        if let Some(ma) = st.mem {
            row[lay.span] = ma.span as u32;
            bits_into(row, lay.old, ma.old0, 64);
            bits_into(row, lay.old + 64, ma.old1, 64);
            bits_into(row, lay.new, ma.new0, 64);
            bits_into(row, lay.new + 64, ma.new1, 64);
            let conc = (ma.old0 as u128) | ((ma.old1 as u128) << 64);
            let o = ma.addr & 7;
            bits_into(row, lay.lb, (conc >> (8 * o)) as u64, 64);
            let w0 = wloc[&ma.w0];
            row[lay.wf0] = claim.words[w0].writable as u32;
            lt_witness(row, lay.p0, lay.d0, lay.c0, l, mem_last[w0], t);
            mem_last[w0] = t;
            if let Some(w1g) = ma.w1 {
                let w1 = wloc[&w1g];
                row[lay.wf1] = claim.words[w1].writable as u32;
                lt_witness(row, lay.p1, lay.d1, lay.c1, l, mem_last[w1], t);
                mem_last[w1] = t;
            }
        }
        if let Some((a, b, r)) = st.md {
            md_rows.push(MdRow::new(m, a, b, r));
        }
        if let Some((op, a, b)) = st.zb {
            zb_rows.push(crate::zb::ZbRow::new(op, a, b, st.rd_val));
        }
        let thr = (get(m, M::THR_LO) as u64) | ((get(m, M::THR_HI) as u64) << 32);
        let sch = (get(m, M::SCH_LO) as u64) | ((get(m, M::SCH_HI) as u64) << 32);
        let g = st.gas;
        bits_into(row, lay.gb, g, 64);
        bits_into(row, lay.thrb, thr, 64);
        bits_into(row, lay.schb, sch, 64);
        sub_witness(row, g, thr, None, lay.gc);
        let g1 = sub_witness(row, g, sch, Some(lay.g1), lay.g1c);
        let cow = |k: usize| st.pg[k].is_some_and(|(_, d)| !d) as u64 * crate::cpu::COW;
        let g2 = sub_witness(row, g1, cow(0), Some(lay.g2), lay.g2c);
        sub_witness(row, g2, cow(1), Some(lay.g3), lay.g3c);
        for &(wg, old, _new) in &st.hw {
            let w = wloc[&wg];
            let mut hr = vec![0u32; 3 + 3 * l];
            hr[crate::tables::HM_OLD_LO] = old as u32;
            hr[crate::tables::HM_OLD_HI] = (old >> 32) as u32;
            hr[crate::tables::HM_WF] = claim.words[w].writable as u32;
            lt_witness(&mut hr, 3, 3 + l, 3 + 2 * l, l, mem_last[w], t);
            mem_last[w] = t;
            hm_rows.push(hr);
        }
        for (kk, (dz, pp, pd, pq)) in
            [(lay.dz0, lay.pp0, lay.pd0, lay.pq0), (lay.dz1, lay.pp1, lay.pd1, lay.pq1)].into_iter().enumerate()
        {
            if let Some((pig, d)) = st.pg[kk] {
                let pi = ploc[&pig];
                row[dz] = d as u32;
                lt_witness(row, pp, pd, pq, l, page_last[pi], t);
                page_last[pi] = t;
            }
        }
    }
    let nst = steps.len();
    bits_into(&mut grid[nst + 1], lay.gb, claim.gas_final, 64);
    for s in 0..NSLOTS {
        grid[nst + 1][lay.reg_lo + s] = claim.final_regs[s] as u32;
        grid[nst + 1][lay.reg_hi + s] = (claim.final_regs[s] >> 32) as u32;
    }

    let cpu: Vec<Vec<u32>> = (0..lay.ncols).map(|c| grid.iter().map(|r| r[c]).collect()).collect();
    let pad = |v: &[u64], log: usize| {
        let mut out = vec![0u32; 1 << log];
        for (i, &x) in v.iter().enumerate() {
            out[i] = x as u32;
        }
        out
    };
    let rom_lt = pad(&rom_last, sh.rom);
    let mem_lt = pad(&mem_last, sh.mem);
    let page_lt = pad(&page_last, sh.pages);
    let md = crate::md::columns(&md_rows, sh.md);
    let zb = crate::zb::columns(&zb_rows, sh.zb);
    let mut hostmem = vec![vec![0u32; 1 << sh.hostmem]; 3 + 3 * l];
    for (x, r) in hm_rows.iter().enumerate() {
        for (c, &v) in r.iter().enumerate() {
            hostmem[c][x] = v;
        }
    }
    let _ = MD_FLAGS;
    Witness { claim, cpu, rom_lt, mem_lt, md, zb, page_lt, hostmem }
}

/// The tables of a statement, rebuilt deterministically from the claim by both sides.
pub struct Statement {
    pub cpu: CpuAir,
    pub rom: RomAir,
    pub mem: MemAir,
    pub md: Option<MdAir>,
    pub zb: Option<crate::zb::ZbAir>,
    pub pages: PageAir,
    pub hostmem: crate::tables::HostMemAir,
    pub header: Vec<u8>,
}

impl Statement {
    pub fn new(claim: &Claim, n_md: usize, n_zb: usize) -> Self {
        let (_, micro) = crate::micro::decode_program(&claim.code, claim.code_base, claim.isa());
        let sh = shapes(claim, micro.len(), n_md, n_zb);
        let mut header = claim.to_bytes();
        header.extend_from_slice(&(n_md as u64).to_le_bytes());
        header.extend_from_slice(&(n_zb as u64).to_le_bytes());
        Statement {
            cpu: CpuAir {
                lay: CpuLayout::new(sh.cpu),
                pub_: CpuPublic {
                    log_rows: sh.cpu,
                    steps: claim.steps,
                    code_base: claim.code_base,
                    entry_pc: claim.entry_pc,
                    exit_pc: claim.exit_pc,
                    init_regs: claim.init_regs,
                    final_regs: claim.final_regs,
                    gas_init: claim.gas_init,
                    gas_final: claim.gas_final,
                    host: claim
                        .host_calls
                        .iter()
                        .map(|h| crate::cpu::HostRow { t: h.step + 1, imm: h.imm, jar: h.jar, regs_out: h.regs_out })
                        .collect(),
                    end: claim.end,
                    entry_gbs: claim.entry_gbs,
                },
            },
            rom: RomAir { log_rows: sh.rom, micro },
            mem: MemAir { log_rows: sh.mem, words: claim.words.clone() },
            md: claim.muldiv.then(|| MdAir { log_rows: sh.md }),
            zb: claim.bitmanip.then(|| crate::zb::ZbAir { log_rows: sh.zb }),
            pages: PageAir { log_rows: sh.pages, pages: claim.pages.clone() },
            hostmem: crate::tables::HostMemAir {
                log_rows: sh.hostmem,
                l: sh.cpu,
                writes: claim
                    .host_calls
                    .iter()
                    .flat_map(|h| h.writes.iter().map(move |&(a, v)| (a, v, h.step + 1)))
                    .collect(),
            },
            header,
        }
    }

    pub fn airs(&self) -> Vec<&dyn Air> {
        let mut v: Vec<&dyn Air> = vec![&self.cpu, &self.rom, &self.mem, &self.pages, &self.hostmem];
        if let Some(md) = &self.md {
            v.push(md);
        }
        if let Some(zb) = &self.zb {
            v.push(zb);
        }
        v
    }

    pub fn public_products(&self, bus: &Bus) -> (Fe, Fe) {
        (
            self.rom.init_product(bus) * self.mem.init_product(bus) * self.pages.init_product(bus),
            Fe::ONE,
        )
    }
}

/// A complete proof: the number of MUL/DIV chip rows is part of the statement shape.
pub struct VmProof {
    pub n_md: usize,
    pub n_zb: usize,
    pub inner: Proof,
}

fn committed(st: &Statement, w: &Witness) -> Vec<Vec<Vec<u32>>> {
    let mut v = vec![
        w.cpu.clone(),
        vec![w.rom_lt.clone()],
        vec![w.mem_lt.clone()],
        vec![w.page_lt.clone()],
        w.hostmem.clone(),
    ];
    if st.md.is_some() {
        v.push(w.md.clone());
    }
    if st.zb.is_some() {
        v.push(w.zb.clone());
    }
    v
}

pub fn md_count(w: &Witness) -> usize {
    w.md.first().map(|c| c.iter().filter(|&&x| x != 0).count()).unwrap_or(0)
}

/// Chip row counts are part of the statement shape (absorbed into the transcript).
fn chip_counts(w: &Witness) -> (usize, usize) {
    (crate::md::row_count(&w.md), crate::zb::row_count(&w.zb))
}

/// Prove an honest witness.
pub fn prove_witness(w: &Witness) -> VmProof {
    let (n_md, n_zb) = chip_counts(w);
    let st = Statement::new(&w.claim, n_md, n_zb);
    let pp = |bus: &Bus| st.public_products(bus);
    let inner = engine::prove(&st.header, &st.airs(), &committed(&st, w), &pp);
    VmProof { n_md, n_zb, inner }
}

/// Cheating prover (soundness tests only): proves an arbitrary, possibly invalid witness.
#[doc(hidden)]
pub fn prove_witness_unchecked(w: &Witness) -> VmProof {
    let (n_md, n_zb) = chip_counts(w);
    let st = Statement::new(&w.claim, n_md, n_zb);
    let pp = |bus: &Bus| st.public_products(bus);
    let inner = engine::prove_unchecked(&st.header, &st.airs(), &committed(&st, w), &pp);
    VmProof { n_md, n_zb, inner }
}

pub fn verify(claim: &Claim, proof: &VmProof) -> bool {
    if !claim.well_formed() {
        return false;
    }
    let st = Statement::new(claim, proof.n_md, proof.n_zb);
    let pp = |bus: &Bus| st.public_products(bus);
    engine::verify(&st.header, &st.airs(), &pp, &proof.inner)
}

/// End-to-end: execute `blob` at `endpoint` and prove it.
pub fn prove(
    blob: &ProgramBlob,
    endpoint: u8,
    args: [u64; 4],
    ram_override: Option<&[u8]>,
    gas: u64,
    max_steps: usize,
    isa: Isa,
    host: &mut dyn EcallHandler,
) -> Result<(Claim, VmProof), VmError> {
    let (entry, regs, words, pages) = initial_state(blob, endpoint, args, ram_override)?;
    let w = execute(&blob.code, CODE_BASE, isa, entry, regs, words, pages, gas, max_steps, None, host)?;
    let p = prove_witness(&w);
    Ok((w.claim, p))
}

/// Public starting point of a run: the program, its full initial memory, registers, gas.
#[derive(Clone, Debug)]
pub struct RunStart {
    pub code: Vec<u8>,
    pub code_base: u32,
    pub isa: Isa,
    pub entry_pc: u32,
    pub init_regs: [u64; NSLOTS],
    pub image: Vec<Word>,
    pub pages: Vec<(u32, bool)>,
    pub gas: u64,
}

impl RunStart {
    pub fn from_blob(
        blob: &ProgramBlob,
        endpoint: u8,
        args: [u64; 4],
        ram_override: Option<&[u8]>,
        gas: u64,
        isa: Isa,
    ) -> Result<Self, VmError> {
        let (entry_pc, init_regs, image, pages) = initial_state(blob, endpoint, args, ram_override)?;
        Ok(RunStart { code: blob.code.clone(), code_base: CODE_BASE, isa, entry_pc, init_regs, image, pages, gas })
    }

    pub fn run(&self, max_steps: usize, host: &mut dyn EcallHandler) -> Result<Trace, VmError> {
        run(
            &self.code, self.code_base, self.isa, self.entry_pc, self.init_regs, self.image.clone(),
            self.pages.clone(), self.gas, max_steps, None, host,
        )
    }
}

/// Final state of a verified run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunEnd {
    pub exit: ExitReason,
    pub exit_pc: u32,
    pub regs: [u64; NSLOTS],
    pub gas: u64,
    /// final value of every memory word
    pub memory: Vec<Word>,
    pub host_calls: usize,
    pub steps: usize,
}

/// Prove a trace as a chain of segments of at most `seg_steps` instructions each.
pub fn prove_run(tr: &Trace, seg_steps: usize) -> Vec<(Claim, VmProof)> {
    let n = tr.steps.len();
    (0..n)
        .step_by(seg_steps.max(1))
        .map(|a| {
            let w = segment(tr, a, (a + seg_steps).min(n));
            let p = prove_witness(&w);
            (w.claim, p)
        })
        .collect()
}

/// Verify a chain of segment proofs from a public starting point. Each segment's claimed
/// initial state must equal the state left by its predecessor (registers, pc, gas, every
/// touched word, every touched page bit); the verifier keeps the global memory itself, so
/// no hashing is needed inside the proofs.
pub fn verify_run(start: &RunStart, segs: &[(Claim, VmProof)]) -> Option<RunEnd> {
    let mut mem: HashMap<u32, Word> = start.image.iter().map(|w| (w.addr, *w)).collect();
    let mut dirty: HashMap<u32, bool> = start.pages.iter().copied().collect();
    let (mut pc, mut regs, mut gas) = (start.entry_pc, start.init_regs, start.gas);
    let mut need_gbs = true;
    let (mut steps, mut hcalls) = (0usize, 0usize);
    for (i, (c, p)) in segs.iter().enumerate() {
        let last = i + 1 == segs.len();
        if c.code != start.code
            || c.code_base != start.code_base
            || c.isa().muldiv != start.isa.muldiv
            || c.isa().bitmanip != start.isa.bitmanip
            || c.entry_pc != pc
            || c.init_regs != regs
            || c.gas_init != gas
            || c.entry_gbs != need_gbs
        {
            return None;
        }
        match c.end {
            End::Continue { .. } if last => return None,
            End::Exit | End::Trap if !last => return None,
            _ => {}
        }
        for w in &c.words {
            let g = mem.get(&w.addr)?;
            if g.init != w.init || g.writable != w.writable {
                return None;
            }
        }
        for &(a, d0, _) in &c.pages {
            if *dirty.get(&a)? != d0 {
                return None;
            }
        }
        if !verify(c, p) {
            return None;
        }
        for w in &c.words {
            mem.get_mut(&w.addr)?.init = w.fin;
        }
        for &(a, _, d1) in &c.pages {
            dirty.insert(a, d1);
        }
        pc = c.exit_pc;
        regs = c.final_regs;
        gas = c.gas_final;
        need_gbs = matches!(c.end, End::Continue { taken: true });
        steps += c.steps;
        hcalls += c.host_calls.len();
    }
    let lastc = &segs.last()?.0;
    let mut memory: Vec<Word> = mem.into_values().map(|w| Word { fin: w.init, ..w }).collect();
    memory.sort_by_key(|w| w.addr);
    Some(RunEnd {
        exit: lastc.exit_reason()?,
        exit_pc: pc,
        regs,
        gas,
        memory,
        host_calls: hcalls,
        steps,
    })
}

pub use crate::micro::Isa as VmIsa;
pub const CODE_BASE_VA: u32 = CODE_BASE;
pub const DATA_BASE_VA: u32 = DATA_BASE;
