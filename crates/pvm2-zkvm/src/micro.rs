//! Static microcode: every predecoded PVM2 instruction becomes a fixed row of control
//! fields. The verifier recomputes this table from the public bytecode, and the CPU's
//! fetched columns are pinned to it by the instruction-fetch lookup, so every control
//! signal the constraints rely on is trustworthy.
//!
//! Fail-closed: any instruction whose semantics are not constrained gets `UNSUP = 1`,
//! and an active CPU row with `UNSUP = 1` is unsatisfiable.

use nub_exec::instruction::Inst;
use nub_exec::predecode::{Predecode, predecode};
use nub_exec::regs::{RegClass, reg_class};

use crate::zb::Z;

macro_rules! fields {
    ($($name:ident),* $(,)?) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(usize)]
        pub enum M { $($name),* , COUNT }
        pub const NAMES: &[&str] = &[$(stringify!($name)),*];
    };
}

fields!(
    PC, FALL, GBS, UNSUP,
    RD0, RD1, RD2, RD3, RS10, RS11, RS12, RS13, RS20, RS21, RS22, RS23,
    IMM_LO, IMM_HI, TGT, SV_LO, SV_HI,
    WR, IMMSEL, INV, MEM, STORE, SZ1, SZ2, SZ4, SZ8, SGN, LEFT, ARITH, WSH, MD,
    R_S, R_SW, R_LTS, R_LTU, R_AND, R_OR, R_XOR, R_SH, R_SHW, R_SV, R_LD,
    BR_EQ, BR_NE, BR_LT, BR_GE, BR_LTU, BR_GEU, JAL, JALR, HOST, JAR, TRAP,
    M_MUL, M_MULH, M_MULHSU, M_MULHU, M_MULW,
    M_DIV, M_DIVU, M_REM, M_REMU, M_DIVW, M_DIVUW, M_REMW, M_REMUW,
    THR_LO, THR_HI, SCH_LO, SCH_HI,
    ZB, ZB_LO, ZB_HI,
);

pub const NM: usize = M::COUNT as usize;
/// The 13 MUL/DIV opcode flags, in bus order.
pub const MD_FLAGS: [M; 13] = [
    M::M_MUL, M::M_MULH, M::M_MULHSU, M::M_MULHU, M::M_MULW,
    M::M_DIV, M::M_DIVU, M::M_REM, M::M_REMU, M::M_DIVW, M::M_DIVUW, M::M_REMW, M::M_REMUW,
];

pub type Micro = [u32; NM];

/// PVM2 register slot for architectural register `x` (0..16), `None` for x0.
pub fn slot_of(x: u8) -> Option<usize> {
    match reg_class(x) {
        RegClass::Gpr(s) => Some(s as usize),
        _ => None,
    }
}

/// Inverse map: architectural register index (1..16) owning slot `s`.
pub fn vreg_of_slot(s: usize) -> u8 {
    (1u8..16).find(|&x| slot_of(x) == Some(s)).expect("slot has a register")
}

pub const NSLOTS: usize = nub_exec::regs::REG_COUNT; // 15

/// Options controlling which instruction classes are admitted (fail-closed otherwise).
#[derive(Clone, Copy, Debug)]
pub struct Isa {
    pub muldiv: bool,
    pub bitmanip: bool,
}

impl Isa {
    pub const BASE: Isa = Isa { muldiv: false, bitmanip: false };
    pub const FULL: Isa = Isa { muldiv: true, bitmanip: true };
    pub const fn with_muldiv(self) -> Isa {
        Isa { muldiv: true, ..self }
    }
}

pub fn decode_program(code: &[u8], code_base: u32, isa: Isa) -> (Predecode, Vec<Micro>) {
    let pre = predecode(code);
    let micro = pre
        .insts
        .iter()
        .enumerate()
        .map(|(i, pi)| {
            let mut m =
                decode_one(pi.inst, pi.pc, pi.next_pc, pi.is_gas_block_start, code_base, isa);
            // Gas: at a block start with nonzero cost, the block is entered only if
            // gas >= cost + reserve (THR) and `cost` is charged; `ecalli` additionally
            // charges HOST_CALL_FLOOR (checked before charging). SCH = total static charge.
            let (mut cost, mut reserve) = (0u64, 0u64);
            if pi.is_gas_block_start && pre.block_costs[i] != 0 {
                cost = pre.block_costs[i] as u64;
                reserve = pre.block_reserves[i] as u64;
            }
            let ecost = if m[M::HOST as usize] != 0 {
                nub_exec::gas_const::ecall_dynamic_cost(m[M::JAR as usize] == 0)
            } else {
                0
            };
            let thr = if cost != 0 { cost + reserve } else { 0 };
            let sch = cost + ecost;
            m[M::THR_LO as usize] = thr as u32;
            m[M::THR_HI as usize] = (thr >> 32) as u32;
            m[M::SCH_LO as usize] = sch as u32;
            m[M::SCH_HI as usize] = (sch >> 32) as u32;
            m
        })
        .collect();
    (pre, micro)
}

fn decode_one(inst: Inst, pc: u32, fall: u32, gbs: bool, code_base: u32, isa: Isa) -> Micro {
    let mut m = [0u32; NM];
    m[M::PC as usize] = pc;
    m[M::FALL as usize] = fall;
    m[M::GBS as usize] = gbs as u32;
    let mut set = |f: M| m[f as usize] = 1;
    let (mut rd, mut rs1, mut rs2, mut imm): (u8, u8, u8, i64) = (0, 0, 0, 0);
    let mut unsup = false;
    let ra = code_base.wrapping_add(fall) as u64; // return address VA, zero-extended
    let mut sv: u64 = 0;
    let mut tgt: u32 = 0;

    macro_rules! load {
        ($d:expr, $s:expr, $i:expr, $sz:expr, $sgn:expr) => {{
            rd = $d; rs1 = $s; imm = $i as i64;
            set(M::MEM); set(M::IMMSEL); set(M::WR); set(M::R_LD); set($sz);
            if $sgn { set(M::SGN); }
        }};
    }
    macro_rules! store {
        ($s1:expr, $s2:expr, $i:expr, $sz:expr) => {{
            rs1 = $s1; rs2 = $s2; imm = $i as i64;
            set(M::MEM); set(M::STORE); set(M::IMMSEL); set($sz);
        }};
    }
    macro_rules! alui {
        ($d:expr, $s:expr, $i:expr, $($f:expr),*) => {{
            rd = $d; rs1 = $s; imm = $i as i64; set(M::IMMSEL); set(M::WR); $(set($f);)*
        }};
    }
    macro_rules! alur {
        ($d:expr, $s1:expr, $s2:expr, $($f:expr),*) => {{
            rd = $d; rs1 = $s1; rs2 = $s2; set(M::WR); $(set($f);)*
        }};
    }
    macro_rules! branch {
        ($s1:expr, $s2:expr, $i:expr, $f:expr) => {{
            rs1 = $s1; rs2 = $s2; set(M::INV); set($f);
            tgt = (pc as i64).wrapping_add($i as i64) as u32;
        }};
    }
    let mut zb_op: Option<crate::zb::Z> = None;
    macro_rules! zbr {
        ($d:expr, $s1:expr, $s2:expr, $z:expr) => {{
            rd = $d; rs1 = $s1; rs2 = $s2; set(M::WR); set(M::ZB); zb_op = Some($z);
            if !isa.bitmanip { unsup = true; }
        }};
    }
    macro_rules! zbi {
        ($d:expr, $s1:expr, $i:expr, $z:expr) => {{
            rd = $d; rs1 = $s1; imm = $i as i64; set(M::WR); set(M::ZB); set(M::IMMSEL); zb_op = Some($z);
            if !isa.bitmanip { unsup = true; }
        }};
    }
    macro_rules! md {
        ($d:expr, $s1:expr, $s2:expr, $f:expr) => {{
            rd = $d; rs1 = $s1; rs2 = $s2; set(M::WR); set(M::MD); set($f);
            if !isa.muldiv { unsup = true; }
        }};
    }

    match inst {
        Inst::Lb { rd: d, rs1: s, imm: i } => load!(d, s, i, M::SZ1, true),
        Inst::Lh { rd: d, rs1: s, imm: i } => load!(d, s, i, M::SZ2, true),
        Inst::Lw { rd: d, rs1: s, imm: i } => load!(d, s, i, M::SZ4, true),
        Inst::Ld { rd: d, rs1: s, imm: i } => load!(d, s, i, M::SZ8, false),
        Inst::Lbu { rd: d, rs1: s, imm: i } => load!(d, s, i, M::SZ1, false),
        Inst::Lhu { rd: d, rs1: s, imm: i } => load!(d, s, i, M::SZ2, false),
        Inst::Lwu { rd: d, rs1: s, imm: i } => load!(d, s, i, M::SZ4, false),
        Inst::Sb { rs1: s1, rs2: s2, imm: i } => store!(s1, s2, i, M::SZ1),
        Inst::Sh { rs1: s1, rs2: s2, imm: i } => store!(s1, s2, i, M::SZ2),
        Inst::Sw { rs1: s1, rs2: s2, imm: i } => store!(s1, s2, i, M::SZ4),
        Inst::Sd { rs1: s1, rs2: s2, imm: i } => store!(s1, s2, i, M::SZ8),

        Inst::Addi { rd: d, rs1: s, imm: i } => alui!(d, s, i, M::R_S),
        Inst::Slti { rd: d, rs1: s, imm: i } => alui!(d, s, i, M::INV, M::R_LTS),
        Inst::Sltiu { rd: d, rs1: s, imm: i } => alui!(d, s, i, M::INV, M::R_LTU),
        Inst::Andi { rd: d, rs1: s, imm: i } => alui!(d, s, i, M::R_AND),
        Inst::Ori { rd: d, rs1: s, imm: i } => alui!(d, s, i, M::R_OR),
        Inst::Xori { rd: d, rs1: s, imm: i } => alui!(d, s, i, M::R_XOR),
        Inst::Slli { rd: d, rs1: s, shamt } => alui!(d, s, shamt & 63, M::R_SH, M::LEFT),
        Inst::Srli { rd: d, rs1: s, shamt } => alui!(d, s, shamt & 63, M::R_SH),
        Inst::Srai { rd: d, rs1: s, shamt } => alui!(d, s, shamt & 63, M::R_SH, M::ARITH),
        Inst::Addiw { rd: d, rs1: s, imm: i } => alui!(d, s, i, M::R_SW),
        Inst::Slliw { rd: d, rs1: s, shamt } => alui!(d, s, shamt & 31, M::R_SHW, M::WSH, M::LEFT),
        Inst::Srliw { rd: d, rs1: s, shamt } => alui!(d, s, shamt & 31, M::R_SHW, M::WSH),
        Inst::Sraiw { rd: d, rs1: s, shamt } => {
            alui!(d, s, shamt & 31, M::R_SHW, M::WSH, M::ARITH)
        }

        Inst::Add { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::R_S),
        Inst::Sub { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::INV, M::R_S),
        Inst::Sll { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::R_SH, M::LEFT),
        Inst::Srl { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::R_SH),
        Inst::Sra { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::R_SH, M::ARITH),
        Inst::Slt { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::INV, M::R_LTS),
        Inst::Sltu { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::INV, M::R_LTU),
        Inst::Xor { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::R_XOR),
        Inst::Or { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::R_OR),
        Inst::And { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::R_AND),
        Inst::Addw { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::R_SW),
        Inst::Subw { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::INV, M::R_SW),
        Inst::Sllw { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::R_SHW, M::WSH, M::LEFT),
        Inst::Srlw { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::R_SHW, M::WSH),
        Inst::Sraw { rd: d, rs1: a, rs2: b } => alur!(d, a, b, M::R_SHW, M::WSH, M::ARITH),

        Inst::Mul { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_MUL),
        Inst::Mulh { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_MULH),
        Inst::Mulhsu { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_MULHSU),
        Inst::Mulhu { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_MULHU),
        Inst::Mulw { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_MULW),
        Inst::Div { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_DIV),
        Inst::Divu { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_DIVU),
        Inst::Rem { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_REM),
        Inst::Remu { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_REMU),
        Inst::Divw { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_DIVW),
        Inst::Divuw { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_DIVUW),
        Inst::Remw { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_REMW),
        Inst::Remuw { rd: d, rs1: a, rs2: b } => md!(d, a, b, M::M_REMUW),

        Inst::Clz { rd: d, rs1: a } => zbr!(d, a, 0, Z::CLZ),
        Inst::Clzw { rd: d, rs1: a } => zbr!(d, a, 0, Z::CLZW),
        Inst::Ctz { rd: d, rs1: a } => zbr!(d, a, 0, Z::CTZ),
        Inst::Ctzw { rd: d, rs1: a } => zbr!(d, a, 0, Z::CTZW),
        Inst::Cpop { rd: d, rs1: a } => zbr!(d, a, 0, Z::CPOP),
        Inst::Cpopw { rd: d, rs1: a } => zbr!(d, a, 0, Z::CPOPW),
        Inst::SextB { rd: d, rs1: a } => zbr!(d, a, 0, Z::SEXTB),
        Inst::SextH { rd: d, rs1: a } => zbr!(d, a, 0, Z::SEXTH),
        Inst::ZextH { rd: d, rs1: a } => zbr!(d, a, 0, Z::ZEXTH),
        Inst::Rev8 { rd: d, rs1: a } => zbr!(d, a, 0, Z::REV8),
        Inst::OrcB { rd: d, rs1: a } => zbr!(d, a, 0, Z::ORCB),
        Inst::Min { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::MIN),
        Inst::Minu { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::MINU),
        Inst::Max { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::MAX),
        Inst::Maxu { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::MAXU),
        Inst::Andn { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::ANDN),
        Inst::Orn { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::ORN),
        Inst::Xnor { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::XNOR),
        Inst::Rol { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::ROL),
        Inst::Ror { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::ROR),
        Inst::Rolw { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::ROLW),
        Inst::Rorw { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::RORW),
        Inst::Rori { rd: d, rs1: a, shamt } => zbi!(d, a, shamt & 63, Z::ROR),
        Inst::Roriw { rd: d, rs1: a, shamt } => zbi!(d, a, shamt & 31, Z::RORW),
        Inst::Sh1add { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::SH1ADD),
        Inst::Sh2add { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::SH2ADD),
        Inst::Sh3add { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::SH3ADD),
        Inst::Sh1adduw { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::SH1ADDUW),
        Inst::Sh2adduw { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::SH2ADDUW),
        Inst::Sh3adduw { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::SH3ADDUW),
        Inst::Adduw { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::ADDUW),
        Inst::Slliuw { rd: d, rs1: a, shamt } => zbi!(d, a, shamt & 63, Z::SLLIUW),
        Inst::Bclr { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::BCLR),
        Inst::Bset { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::BSET),
        Inst::Binv { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::BINV),
        Inst::Bext { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::BEXT),
        Inst::Bclri { rd: d, rs1: a, shamt } => zbi!(d, a, shamt & 63, Z::BCLR),
        Inst::Bseti { rd: d, rs1: a, shamt } => zbi!(d, a, shamt & 63, Z::BSET),
        Inst::Binvi { rd: d, rs1: a, shamt } => zbi!(d, a, shamt & 63, Z::BINV),
        Inst::Bexti { rd: d, rs1: a, shamt } => zbi!(d, a, shamt & 63, Z::BEXT),
        Inst::CzeroEqz { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::CZEROEQZ),
        Inst::CzeroNez { rd: d, rs1: a, rs2: b } => zbr!(d, a, b, Z::CZERONEZ),
        Inst::Lui { rd: d, imm: i } => {
            rd = d;
            set(M::WR);
            set(M::R_SV);
            sv = i as i64 as u64;
        }
        Inst::Auipc { rd: d, imm: i } => {
            rd = d;
            set(M::WR);
            set(M::R_SV);
            sv = code_base.wrapping_add(pc).wrapping_add(i as u32) as i32 as i64 as u64;
        }
        Inst::Jal { rd: d, imm: i } => {
            rd = d;
            set(M::WR);
            set(M::R_SV);
            set(M::JAL);
            sv = ra;
            tgt = (pc as i64).wrapping_add(i as i64) as u32;
        }
        Inst::Jalr { rd: d, rs1: s, imm: i } => {
            rd = d;
            rs1 = s;
            imm = i as i64;
            set(M::WR);
            set(M::R_SV);
            set(M::JALR);
            set(M::IMMSEL);
            sv = ra;
        }
        Inst::Beq { rs1: a, rs2: b, imm: i } => branch!(a, b, i, M::BR_EQ),
        Inst::Bne { rs1: a, rs2: b, imm: i } => branch!(a, b, i, M::BR_NE),
        Inst::Blt { rs1: a, rs2: b, imm: i } => branch!(a, b, i, M::BR_LT),
        Inst::Bge { rs1: a, rs2: b, imm: i } => branch!(a, b, i, M::BR_GE),
        Inst::Bltu { rs1: a, rs2: b, imm: i } => branch!(a, b, i, M::BR_LTU),
        Inst::Bgeu { rs1: a, rs2: b, imm: i } => branch!(a, b, i, M::BR_GEU),
        Inst::Fallthrough | Inst::Fence | Inst::FenceI => {}
        Inst::Ecalli { imm: i } => {
            set(M::HOST);
            imm = i as u32 as i64; // host-call number (IMM_LO); not an ALU operand
        }
        Inst::EcallJar => {
            set(M::HOST);
            set(M::JAR);
        }
        Inst::Trap => set(M::TRAP),
        _ => unsup = true,
    }

    for (r, base) in [(rd, M::RD0), (rs1, M::RS10), (rs2, M::RS20)] {
        if r >= 16 {
            unsup = true;
        }
        for k in 0..4 {
            m[base as usize + k] = ((r >> k) & 1) as u32;
        }
    }
    let imm64 = imm as u64;
    m[M::IMM_LO as usize] = imm64 as u32;
    m[M::IMM_HI as usize] = (imm64 >> 32) as u32;
    m[M::SV_LO as usize] = sv as u32;
    m[M::SV_HI as usize] = (sv >> 32) as u32;
    m[M::TGT as usize] = tgt;
    m[M::UNSUP as usize] = unsup as u32;
    if let Some(z) = zb_op {
        let k = z as usize;
        if k < 32 {
            m[M::ZB_LO as usize] = 1 << k;
        } else {
            m[M::ZB_HI as usize] = 1 << (k - 32);
        }
    }
    m
}

/// The bit-manipulation op of a `ZB` instruction.
pub fn zb_op(m: &Micro) -> crate::zb::Z {
    let lo = m[M::ZB_LO as usize];
    let hi = m[M::ZB_HI as usize];
    let k = if lo != 0 { lo.trailing_zeros() as usize } else { 32 + hi.trailing_zeros() as usize };
    crate::zb::z_from(k)
}

#[inline]
pub fn get(m: &Micro, f: M) -> u32 {
    m[f as usize]
}
#[inline]
pub fn flag(m: &Micro, f: M) -> bool {
    m[f as usize] != 0
}
pub fn reg_field(m: &Micro, base: M) -> u8 {
    (0..4).map(|k| (m[base as usize + k] as u8) << k).sum()
}
