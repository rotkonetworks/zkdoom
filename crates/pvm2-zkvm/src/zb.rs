//! Bit-manipulation coprocessor: Zbb (count/extend/rev8/orc.b/min/max/andn/orn/xnor/rotates),
//! Zba (shNadd[.uw], add.uw, slli.uw), Zbs (bclr/bset/binv/bext) and Zicond (czero.*).
//!
//! The CPU sends `(op one-hot as two packed limbs, rs1, B, rd)` over the bus, where `B` is
//! `rs2` or the immediate. Each live row proves `rd = op(rs1, B)` at the bit level.

use crate::cpu::maj;
use crate::engine::{Acc, Air, Bus, Row, Side};
use crate::field::{Fe, pack};

pub const TAG_ZB: Fe = Fe(5);

macro_rules! zbops {
    ($($name:ident),* $(,)?) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(usize)]
        pub enum Z { $($name),*, COUNT }
    };
}

zbops!(
    CLZ, CLZW, CTZ, CTZW, CPOP, CPOPW, SEXTB, SEXTH, ZEXTH, REV8, ORCB,
    MIN, MINU, MAX, MAXU, ANDN, ORN, XNOR,
    ROL, ROR, ROLW, RORW,
    SH1ADD, SH2ADD, SH3ADD, SH1ADDUW, SH2ADDUW, SH3ADDUW, ADDUW, SLLIUW,
    BCLR, BSET, BINV, BEXT, CZEROEQZ, CZERONEZ,
);
pub const NZ: usize = Z::COUNT as usize;

/// Reference semantics (mirrors `nub_exec::interp`).
pub fn zb_eval(op: Z, a: u64, b: u64) -> u64 {
    let sext32 = |v: u32| v as i32 as i64 as u64;
    match op {
        Z::CLZ => a.leading_zeros() as u64,
        Z::CLZW => (a as u32).leading_zeros() as u64,
        Z::CTZ => a.trailing_zeros() as u64,
        Z::CTZW => (a as u32).trailing_zeros() as u64,
        Z::CPOP => a.count_ones() as u64,
        Z::CPOPW => (a as u32).count_ones() as u64,
        Z::SEXTB => a as i8 as i64 as u64,
        Z::SEXTH => a as i16 as i64 as u64,
        Z::ZEXTH => a & 0xffff,
        Z::REV8 => a.swap_bytes(),
        Z::ORCB => (0..8).fold(0u64, |o, i| if (a >> (8 * i)) & 0xff != 0 { o | (0xff << (8 * i)) } else { o }),
        Z::MIN => (a as i64).min(b as i64) as u64,
        Z::MINU => a.min(b),
        Z::MAX => (a as i64).max(b as i64) as u64,
        Z::MAXU => a.max(b),
        Z::ANDN => a & !b,
        Z::ORN => a | !b,
        Z::XNOR => !(a ^ b),
        Z::ROL => a.rotate_left((b & 63) as u32),
        Z::ROR => a.rotate_right((b & 63) as u32),
        Z::ROLW => sext32((a as u32).rotate_left((b & 31) as u32)),
        Z::RORW => sext32((a as u32).rotate_right((b & 31) as u32)),
        Z::SH1ADD => (a << 1).wrapping_add(b),
        Z::SH2ADD => (a << 2).wrapping_add(b),
        Z::SH3ADD => (a << 3).wrapping_add(b),
        Z::SH1ADDUW => ((a as u32 as u64) << 1).wrapping_add(b),
        Z::SH2ADDUW => ((a as u32 as u64) << 2).wrapping_add(b),
        Z::SH3ADDUW => ((a as u32 as u64) << 3).wrapping_add(b),
        Z::ADDUW => (a as u32 as u64).wrapping_add(b),
        Z::SLLIUW => (a as u32 as u64).wrapping_shl((b & 63) as u32),
        Z::BCLR => a & !(1u64 << (b & 63)),
        Z::BSET => a | (1u64 << (b & 63)),
        Z::BINV => a ^ (1u64 << (b & 63)),
        Z::BEXT => (a >> (b & 63)) & 1,
        Z::CZEROEQZ => if b == 0 { 0 } else { a },
        Z::CZERONEZ => if b != 0 { 0 } else { a },
        Z::COUNT => unreachable!(),
    }
}

pub fn z_from(i: usize) -> Z {
    assert!(i < NZ);
    // SAFETY: Z is repr(usize) with contiguous discriminants 0..NZ.
    unsafe { core::mem::transmute::<usize, Z>(i) }
}

#[derive(Clone, Debug)]
pub struct ZbLayout {
    pub mult: usize,
    pub fl: usize,
    pub a: usize,
    pub b: usize,
    pub r: usize,
    /// masks: leading-zero 64, leading-zero 32, trailing-zero 64, trailing-zero 32
    pub lz64: usize,
    pub lz32: usize,
    pub tz64: usize,
    pub tz32: usize,
    /// popcount: 64 stages × (7 count bits + 7 carries)
    pub cnt: usize,
    /// rotator / shifter: 6 stages × 64
    pub sh: usize,
    pub addc: usize,
    pub subc: usize,
    pub oh: usize,
    pub ob: usize,
    pub zi_lo: usize,
    pub zi_hi: usize,
    pub zl: usize,
    pub zh: usize,
    pub ncols: usize,
    pub bool_cols: Vec<usize>,
}

impl ZbLayout {
    pub fn new() -> Self {
        let mut n = 0usize;
        let mut bools = Vec::new();
        let mut alloc = |w: usize, boolean: bool| {
            let s = n;
            n += w;
            if boolean {
                bools.extend(s..s + w);
            }
            s
        };
        let mult = alloc(1, false);
        let fl = alloc(NZ, true);
        let a = alloc(64, true);
        let b = alloc(64, true);
        let r = alloc(64, true);
        let lz64 = alloc(64, true);
        let lz32 = alloc(32, true);
        let tz64 = alloc(64, true);
        let tz32 = alloc(32, true);
        let cnt = alloc(64 * 14, true);
        let sh = alloc(6 * 64, true);
        let addc = alloc(64, true);
        let subc = alloc(64, true);
        let oh = alloc(64, true);
        let ob = alloc(8, true);
        let zi_lo = alloc(1, false);
        let zi_hi = alloc(1, false);
        let zl = alloc(1, true);
        let zh = alloc(1, true);
        Self {
            mult, fl, a, b, r, lz64, lz32, tz64, tz32, cnt, sh, addc, subc, oh, ob, zi_lo, zi_hi,
            zl, zh, ncols: n, bool_cols: bools,
        }
    }
    /// Count bit `j` after stage `i` (i.e. popcount of V[0..=i]).
    pub fn cb(&self, i: usize, j: usize) -> usize {
        self.cnt + i * 14 + j
    }
    /// Carry into count bit `j+1` at stage `i`.
    pub fn cc(&self, i: usize, j: usize) -> usize {
        self.cnt + i * 14 + 7 + j
    }
}

impl Default for ZbLayout {
    fn default() -> Self {
        Self::new()
    }
}

pub struct ZbAir {
    pub log_rows: usize,
}

struct Ctx {
    f: [Fe; NZ],
    a: [Fe; 64],
    b: [Fe; 64],
}

impl ZbAir {
    /// Shifter stage source bit (rotations and the zero-filling left shift of slli.uw).
    fn src(i: usize, d: usize, left: Fe, rot: Fe, w: Fe, inp: &dyn Fn(usize) -> Fe) -> Fe {
        let l64 = if i >= d { inp(i - d) } else { rot * inp(i + 64 - d) };
        let r64 = if i + d < 64 { inp(i + d) } else { rot * inp(i + d - 64) };
        let (l32, r32) = if i < 32 {
            (
                if i >= d { inp(i - d) } else { inp(i + 32 - d) },
                if i + d < 32 { inp(i + d) } else { inp(i + d - 32) },
            )
        } else {
            (Fe::ZERO, Fe::ZERO)
        };
        let lv = w * l32 + w.not() * l64;
        let rv = w * r32 + w.not() * r64;
        left * lv + left.not() * rv
    }
}

impl Air for ZbAir {
    fn name(&self) -> &'static str {
        "bitmanip"
    }
    fn log_rows(&self) -> usize {
        self.log_rows
    }
    fn n_committed(&self) -> usize {
        ZbLayout::new().ncols
    }
    fn degree(&self) -> usize {
        10
    }

    fn eval(&self, r: &Row, acc: &mut Acc) {
        let l = ZbLayout::new();
        let c = |i: usize| r.c[i];
        let mult = c(l.mult);
        acc.push(mult * mult.not());
        for &i in &l.bool_cols {
            acc.push(mult * c(i) * c(i).not());
        }
        let x = Ctx {
            f: core::array::from_fn(|k| c(l.fl + k)),
            a: core::array::from_fn(|i| c(l.a + i)),
            b: core::array::from_fn(|i| c(l.b + i)),
        };
        let f = |z: Z| x.f[z as usize];
        let (a, b) = (&x.a, &x.b);

        // -- zero masks
        for i in (0..64).rev() {
            let prev = if i == 63 { Fe::ONE } else { c(l.lz64 + i + 1) };
            acc.push(mult * (c(l.lz64 + i) + prev * a[i].not()));
        }
        for i in (0..32).rev() {
            let prev = if i == 31 { Fe::ONE } else { c(l.lz32 + i + 1) };
            acc.push(mult * (c(l.lz32 + i) + prev * a[i].not()));
        }
        for i in 0..64 {
            let prev = if i == 0 { Fe::ONE } else { c(l.tz64 + i - 1) };
            acc.push(mult * (c(l.tz64 + i) + prev * a[i].not()));
        }
        for i in 0..32 {
            let prev = if i == 0 { Fe::ONE } else { c(l.tz32 + i - 1) };
            acc.push(mult * (c(l.tz32 + i) + prev * a[i].not()));
        }
        // -- popcount of the selected vector V
        let v = |i: usize| -> Fe {
            let lo = i < 32;
            f(Z::CPOP) * a[i]
                + f(Z::CLZ) * c(l.lz64 + i)
                + f(Z::CTZ) * c(l.tz64 + i)
                + if lo {
                    f(Z::CPOPW) * a[i] + f(Z::CLZW) * c(l.lz32 + i) + f(Z::CTZW) * c(l.tz32 + i)
                } else {
                    Fe::ZERO
                }
        };
        for i in 0..64 {
            let vi = v(i);
            for j in 0..7 {
                let prev = if i == 0 { Fe::ZERO } else { c(l.cb(i - 1, j)) };
                let cin = if j == 0 { vi } else { c(l.cc(i, j - 1)) };
                acc.push(mult * (c(l.cb(i, j)) + prev + cin));
                acc.push(mult * (c(l.cc(i, j)) + prev * cin));
            }
        }
        let count: [Fe; 7] = core::array::from_fn(|j| c(l.cb(63, j)));

        // -- shifter: rotations (ROL/ROR/ROLW/RORW) and SLLI.UW (zero-filled left shift)
        let wrot = f(Z::ROLW) + f(Z::RORW);
        let left = f(Z::ROL) + f(Z::ROLW) + f(Z::SLLIUW);
        let rot = f(Z::ROL) + f(Z::ROR) + wrot;
        let uw_in = f(Z::SLLIUW);
        for k in 0..6 {
            let d = 1usize << k;
            let sk = if k == 5 { b[5] * wrot.not() } else { b[k] };
            let inp = |i: usize| -> Fe {
                if k == 0 {
                    if i < 32 { a[i] } else { uw_in.not() * a[i] }
                } else {
                    c(l.sh + (k - 1) * 64 + i)
                }
            };
            for i in 0..64 {
                let s = Self::src(i, d, left, rot, wrot, &inp);
                acc.push(mult * (c(l.sh + k * 64 + i) + inp(i) + sk * (s + inp(i))));
            }
        }
        let shr: [Fe; 64] = core::array::from_fn(|i| c(l.sh + 5 * 64 + i));

        // -- adder for shNadd[.uw] / add.uw: S = (uw ? zext32(A) : A) << n  +  B
        let uw = f(Z::SH1ADDUW) + f(Z::SH2ADDUW) + f(Z::SH3ADDUW) + f(Z::ADDUW);
        let n1 = f(Z::SH1ADD) + f(Z::SH1ADDUW);
        let n2 = f(Z::SH2ADD) + f(Z::SH2ADDUW);
        let n3 = f(Z::SH3ADD) + f(Z::SH3ADDUW);
        let n0 = f(Z::ADDUW);
        let za = |i: usize| if i < 32 { a[i] } else { uw.not() * a[i] };
        let ash = |i: usize| -> Fe {
            let g = |s: usize| if i >= s { za(i - s) } else { Fe::ZERO };
            n0 * g(0) + n1 * g(1) + n2 * g(2) + n3 * g(3)
        };
        let mut sum = [Fe::ZERO; 64];
        for i in 0..64 {
            let cin = if i == 0 { Fe::ZERO } else { c(l.addc + i - 1) };
            sum[i] = ash(i) + b[i] + cin;
            acc.push(mult * (c(l.addc + i) + maj(ash(i), b[i], cin)));
        }
        // -- compare A vs B (A − B): ltu = no carry out; lts from signs
        for i in 0..64 {
            let cin = if i == 0 { Fe::ONE } else { c(l.subc + i - 1) };
            acc.push(mult * (c(l.subc + i) + maj(a[i], b[i].not(), cin)));
        }
        let d63 = a[63] + b[63].not() + c(l.subc + 62);
        let ltu = c(l.subc + 63).not();
        let lts = a[63] * b[63].not() + (Fe::ONE + a[63] + b[63]) * d63;
        // -- one-hot of B[0..6]
        for i in 0..64 {
            let mut sel = Fe::ONE;
            for k in 0..6 {
                sel *= if (i >> k) & 1 == 1 { b[k] } else { b[k].not() };
            }
            acc.push(mult * (c(l.oh + i) + sel));
        }
        let oh: [Fe; 64] = core::array::from_fn(|i| c(l.oh + i));
        // -- orc.b byte flags
        for k in 0..8 {
            let mut z = Fe::ONE;
            for j in 0..8 {
                z *= a[8 * k + j].not();
            }
            acc.push(mult * (c(l.ob + k) + z.not()));
        }
        // -- B == 0 test (Zicond)
        let b_lo = pack(&b[..32]);
        let b_hi = pack(&b[32..]);
        acc.push(mult * b_lo * c(l.zl));
        acc.push(mult * (c(l.zl) + Fe::ONE + b_lo * c(l.zi_lo)));
        acc.push(mult * b_hi * c(l.zh));
        acc.push(mult * (c(l.zh) + Fe::ONE + b_hi * c(l.zi_hi)));
        let bz = c(l.zl) * c(l.zh);

        // -- result
        let cnt_ops = f(Z::CLZ) + f(Z::CLZW) + f(Z::CTZ) + f(Z::CTZW) + f(Z::CPOP) + f(Z::CPOPW);
        let bext: Fe = (0..64).map(|i| oh[i] * a[i]).sum();
        for i in 0..64 {
            let byte = i / 8;
            let rev = a[8 * (7 - byte) + i % 8];
            let mut out = cnt_ops * if i < 7 { count[i] } else { Fe::ZERO };
            out += f(Z::SEXTB) * if i < 8 { a[i] } else { a[7] };
            out += f(Z::SEXTH) * if i < 16 { a[i] } else { a[15] };
            out += f(Z::ZEXTH) * if i < 16 { a[i] } else { Fe::ZERO };
            out += f(Z::REV8) * rev;
            out += f(Z::ORCB) * c(l.ob + byte);
            out += f(Z::MIN) * (lts * a[i] + lts.not() * b[i]);
            out += f(Z::MAX) * (lts * b[i] + lts.not() * a[i]);
            out += f(Z::MINU) * (ltu * a[i] + ltu.not() * b[i]);
            out += f(Z::MAXU) * (ltu * b[i] + ltu.not() * a[i]);
            out += f(Z::ANDN) * a[i] * b[i].not();
            out += f(Z::ORN) * (a[i] + b[i].not() + a[i] * b[i].not());
            out += f(Z::XNOR) * (a[i] + b[i]).not();
            out += (f(Z::ROL) + f(Z::ROR) + f(Z::SLLIUW)) * shr[i];
            out += wrot * if i < 32 { shr[i] } else { shr[31] };
            out += (n0 + n1 + n2 + n3) * sum[i];
            out += f(Z::BCLR) * a[i] * oh[i].not();
            out += f(Z::BSET) * (a[i] + oh[i] + a[i] * oh[i]);
            out += f(Z::BINV) * (a[i] + oh[i]);
            out += f(Z::BEXT) * if i == 0 { bext } else { Fe::ZERO };
            out += f(Z::CZEROEQZ) * bz.not() * a[i];
            out += f(Z::CZERONEZ) * bz * a[i];
            acc.push(mult * (c(l.r + i) + out));
        }
    }

    fn leaf_degree(&self, side: Side) -> usize {
        if side == Side::Read { 2 } else { 0 }
    }

    fn leaf(&self, r: &Row, bus: &Bus, _side: Side) -> Fe {
        let l = ZbLayout::new();
        let fl = &r.c[l.fl..l.fl + NZ];
        let mut t = vec![TAG_ZB, pack(&fl[..32]), pack(&fl[32..])];
        for base in [l.a, l.b, l.r] {
            t.push(pack(&r.c[base..base + 32]));
            t.push(pack(&r.c[base + 32..base + 64]));
        }
        bus.gated(r.c[l.mult], &t)
    }
}

/// Honest witness row.
pub struct ZbRow(pub Vec<u32>);

fn put(row: &mut [u32], at: usize, v: u64, w: usize) {
    for i in 0..w {
        row[at + i] = ((v >> i) & 1) as u32;
    }
}

impl ZbRow {
    pub fn new(op: Z, a: u64, b: u64, result: u64) -> Self {
        let l = ZbLayout::new();
        let mut row = vec![0u32; l.ncols];
        row[l.mult] = 1;
        row[l.fl + op as usize] = 1;
        put(&mut row, l.a, a, 64);
        put(&mut row, l.b, b, 64);
        put(&mut row, l.r, result, 64);
        // masks
        let mut m = 1u64;
        for i in (0..64).rev() {
            m &= !(a >> i) & 1;
            row[l.lz64 + i] = m as u32;
        }
        let mut m = 1u64;
        for i in (0..32).rev() {
            m &= !(a >> i) & 1;
            row[l.lz32 + i] = m as u32;
        }
        let mut m = 1u64;
        for i in 0..64 {
            m &= !(a >> i) & 1;
            row[l.tz64 + i] = m as u32;
        }
        let mut m = 1u64;
        for i in 0..32 {
            m &= !(a >> i) & 1;
            row[l.tz32 + i] = m as u32;
        }
        // popcount
        let vbit = |i: usize| -> u32 {
            match op {
                Z::CPOP => row[l.a + i],
                Z::CPOPW => if i < 32 { row[l.a + i] } else { 0 },
                Z::CLZ => row[l.lz64 + i],
                Z::CLZW => if i < 32 { row[l.lz32 + i] } else { 0 },
                Z::CTZ => row[l.tz64 + i],
                Z::CTZW => if i < 32 { row[l.tz32 + i] } else { 0 },
                _ => 0,
            }
        };
        let vs: Vec<u32> = (0..64).map(vbit).collect();
        let mut cnt = 0u32;
        for i in 0..64 {
            let mut carry = vs[i];
            for j in 0..7 {
                let bit = (cnt >> j) & 1;
                row[l.cb(i, j)] = bit ^ carry;
                let cout = bit & carry;
                row[l.cc(i, j)] = cout;
                carry = cout;
            }
            cnt += vs[i];
        }
        // shifter
        let wrot = matches!(op, Z::ROLW | Z::RORW);
        let left = matches!(op, Z::ROL | Z::ROLW | Z::SLLIUW);
        let rot = matches!(op, Z::ROL | Z::ROR | Z::ROLW | Z::RORW);
        let mut cur: u64 = if op == Z::SLLIUW { a as u32 as u64 } else { a };
        for k in 0..6 {
            let d = 1u32 << k;
            let sk = if k == 5 { (b >> 5) & 1 == 1 && !wrot } else { (b >> k) & 1 == 1 };
            if sk {
                cur = if wrot {
                    // 32-bit rotation of the low half; the upper half is cleared (unused)
                    let lo = cur as u32;
                    (if left { lo.rotate_left(d) } else { lo.rotate_right(d) }) as u64
                } else if left {
                    if rot { cur.rotate_left(d) } else { cur << d }
                } else if rot {
                    cur.rotate_right(d)
                } else {
                    cur >> d
                };
            }
            put(&mut row, l.sh + k * 64, cur, 64);
        }
        // adder
        let (sh, uw) = match op {
            Z::SH1ADD => (1, false),
            Z::SH2ADD => (2, false),
            Z::SH3ADD => (3, false),
            Z::SH1ADDUW => (1, true),
            Z::SH2ADDUW => (2, true),
            Z::SH3ADDUW => (3, true),
            Z::ADDUW => (0, true),
            _ => (99, false),
        };
        let ash = if sh == 99 { 0 } else { (if uw { a as u32 as u64 } else { a }) << sh };
        let mut cin = 0u64;
        for i in 0..64 {
            let (x, y) = ((ash >> i) & 1, (b >> i) & 1);
            let cout = (x & y) | (cin & (x ^ y));
            row[l.addc + i] = cout as u32;
            cin = cout;
        }
        let mut cin = 1u64;
        for i in 0..64 {
            let (x, y) = ((a >> i) & 1, (!b >> i) & 1);
            let cout = (x & y) | (cin & (x ^ y));
            row[l.subc + i] = cout as u32;
            cin = cout;
        }
        row[l.oh + (b & 63) as usize] = 1;
        for k in 0..8 {
            row[l.ob + k] = ((a >> (8 * k)) & 0xff != 0) as u32;
        }
        let tinv = |v: u32| -> u32 {
            use ligerito_binary_fields::{BinaryElem32, BinaryFieldElement};
            if v == 0 { 0 } else { BinaryElem32::from(v).inv().poly().value() }
        };
        row[l.zi_lo] = tinv(b as u32);
        row[l.zi_hi] = tinv((b >> 32) as u32);
        row[l.zl] = (b as u32 == 0) as u32;
        row[l.zh] = ((b >> 32) as u32 == 0) as u32;
        ZbRow(row)
    }
}

pub fn columns(rows: &[ZbRow], log: usize) -> Vec<Vec<u32>> {
    let l = ZbLayout::new();
    let len = 1usize << log;
    let mut cols = vec![vec![0u32; len]; l.ncols];
    for (x, r) in rows.iter().enumerate() {
        for (c, &v) in r.0.iter().enumerate() {
            cols[c][x] = v;
        }
    }
    cols
}

pub fn row_count(cols: &[Vec<u32>]) -> usize {
    cols.first().map(|c| c.iter().filter(|&&v| v == 1).count()).unwrap_or(0)
}
