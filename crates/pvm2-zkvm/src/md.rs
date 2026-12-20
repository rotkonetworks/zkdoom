//! MUL/DIV coprocessor table. The CPU sends `(op flags, rs1, rs2, rd)` tuples over the bus;
//! each live row of this table receives one and proves `rd = op(rs1, rs2)` bit by bit:
//!
//! * inputs are widened (`sext32`/`zext32` for `*W` ops) to `X`, `Y`;
//! * MUL family: `P = X·Y` (unsigned 128-bit, shift-and-add), then the signed high-word
//!   corrections `mulh = P_hi − X63·Y − Y63·X`, `mulhsu = P_hi − X63·Y`;
//! * DIV family: magnitudes `|X|`, `|Y|`, witness `Q`, `R'` with `Q·|Y| + R' = |X|` exactly
//!   (128-bit product, no carry), `R' < |Y|` unless `|Y| = 0` (then `Q = 2^64−1`), and the
//!   signs reapplied (`q` gets `sign(X)⊕sign(Y)`, `r` gets `sign(X)`), with the RISC-V
//!   divide-by-zero rule `q = −1`.

use crate::cpu::{TAG_MD, maj};
use crate::engine::{Acc, Air, Bus, Row, Side};
use crate::field::{Fe, pack};
use crate::micro::{M, MD_FLAGS, Micro, flag};

#[derive(Clone, Debug)]
pub struct MdLayout {
    pub mult: usize,
    pub fl: usize,
    pub a: usize,
    pub b: usize,
    pub r: usize,
    pub xw: usize,
    pub yw: usize,
    pub sa: usize,
    pub sb: usize,
    pub mx: usize,
    pub mxc: usize,
    pub my: usize,
    pub myc: usize,
    pub q: usize,
    pub rm: usize,
    pub px: usize,
    pub py: usize,
    /// 64 stages × (65 sum bits + 63 carries)
    pub prod: usize,
    pub h1: usize,
    pub h1c: usize,
    pub h2: usize,
    pub h2c: usize,
    pub dc: usize,
    pub cc: usize,
    pub zi_lo: usize,
    pub zi_hi: usize,
    pub zl: usize,
    pub zh: usize,
    pub nq: usize,
    pub nqc: usize,
    pub nr: usize,
    pub nrc: usize,
    pub ncols: usize,
    pub bool_cols: Vec<usize>,
}

pub const STAGE_W: usize = 128;

impl MdLayout {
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
        let fl = alloc(13, true);
        let a = alloc(64, true);
        let b = alloc(64, true);
        let r = alloc(64, true);
        let xw = alloc(64, true);
        let yw = alloc(64, true);
        let sa = alloc(1, true);
        let sb = alloc(1, true);
        let mx = alloc(64, true);
        let mxc = alloc(64, true);
        let my = alloc(64, true);
        let myc = alloc(64, true);
        let q = alloc(64, true);
        let rm = alloc(64, true);
        let px = alloc(64, true);
        let py = alloc(64, true);
        let prod = alloc(64 * STAGE_W, true);
        let h1 = alloc(64, true);
        let h1c = alloc(64, true);
        let h2 = alloc(64, true);
        let h2c = alloc(64, true);
        let dc = alloc(64, true);
        let cc = alloc(64, true);
        let zi_lo = alloc(1, false);
        let zi_hi = alloc(1, false);
        let zl = alloc(1, true);
        let zh = alloc(1, true);
        let nq = alloc(64, true);
        let nqc = alloc(64, true);
        let nr = alloc(64, true);
        let nrc = alloc(64, true);
        Self {
            mult, fl, a, b, r, xw, yw, sa, sb, mx, mxc, my, myc, q, rm, px, py, prod, h1, h1c, h2, h2c,
            dc, cc, zi_lo, zi_hi, zl, zh, nq, nqc, nr, nrc, ncols: n, bool_cols: bools,
        }
    }
    /// Sum bit `k` (0..=64) of stage `j`.
    #[inline]
    pub fn ps(&self, j: usize, k: usize) -> usize {
        self.prod + j * STAGE_W + k
    }
    /// Carry into bit `k` (1..=63) of stage `j`.
    #[inline]
    pub fn pc(&self, j: usize, k: usize) -> usize {
        self.prod + j * STAGE_W + 65 + (k - 1)
    }
}

impl Default for MdLayout {
    fn default() -> Self {
        Self::new()
    }
}

fn fl_index(m: M) -> usize {
    MD_FLAGS.iter().position(|&x| x == m).unwrap()
}

/// Product bit `i` (0..128) of `PX·PY`.
fn prod_bit(l: &MdLayout, c: &dyn Fn(usize) -> Fe, i: usize) -> Fe {
    if i < 64 { c(l.ps(i, 0)) } else { c(l.ps(63, i - 63)) }
}

pub struct MdAir {
    pub log_rows: usize,
}

struct Derived {
    is_w: Fe,
    is_mul: Fe,
    is_div: Fe,
    sgn: Fe,
    x: [Fe; 64],
    y: [Fe; 64],
    wx: [Fe; 64],
    wy: [Fe; 64],
}

fn derive(l: &MdLayout, r: &Row) -> Derived {
    let fl = |m: M| r.c[l.fl + fl_index(m)];
    let is_w = fl(M::M_MULW) + fl(M::M_DIVW) + fl(M::M_DIVUW) + fl(M::M_REMW) + fl(M::M_REMUW);
    let sw = fl(M::M_MULW) + fl(M::M_DIVW) + fl(M::M_REMW);
    let is_mul = fl(M::M_MUL) + fl(M::M_MULH) + fl(M::M_MULHSU) + fl(M::M_MULHU) + fl(M::M_MULW);
    let is_div = fl(M::M_DIV) + fl(M::M_DIVU) + fl(M::M_REM) + fl(M::M_REMU) + fl(M::M_DIVW)
        + fl(M::M_DIVUW) + fl(M::M_REMW) + fl(M::M_REMUW);
    let sgn = fl(M::M_DIV) + fl(M::M_REM) + fl(M::M_DIVW) + fl(M::M_REMW);
    let widen = |base: usize| -> [Fe; 64] {
        let b31 = r.c[base + 31];
        core::array::from_fn(|i| {
            let v = r.c[base + i];
            if i < 32 { v } else { is_w.not() * v + is_w * sw * b31 }
        })
    };
    Derived {
        is_w,
        is_mul,
        is_div,
        sgn,
        x: core::array::from_fn(|i| r.c[l.xw + i]),
        y: core::array::from_fn(|i| r.c[l.yw + i]),
        wx: widen(l.a),
        wy: widen(l.b),
    }
}

/// `out = (x XOR g) + g` (conditional two's-complement negation).
fn neg_constraints(acc: &mut Acc, gate: Fe, x: &[Fe; 64], g: Fe, out: usize, car: usize, c: &dyn Fn(usize) -> Fe) {
    for i in 0..64 {
        let cin = if i == 0 { g } else { c(car + i - 1) };
        let xi = x[i] + g;
        acc.push(gate * (c(out + i) + xi + cin));
        acc.push(gate * (c(car + i) + xi * cin));
    }
}

/// `out = x − g·y (mod 2^64)`.
fn sub_constraints(acc: &mut Acc, gate: Fe, x: &[Fe; 64], y: &[Fe; 64], g: Fe, out: usize, car: usize, c: &dyn Fn(usize) -> Fe) {
    for i in 0..64 {
        let cin = if i == 0 { Fe::ONE } else { c(car + i - 1) };
        let yi = (g * y[i]).not();
        acc.push(gate * (c(out + i) + x[i] + yi + cin));
        acc.push(gate * (c(car + i) + maj(x[i], yi, cin)));
    }
}

impl Air for MdAir {
    fn name(&self) -> &'static str {
        "muldiv"
    }
    fn log_rows(&self) -> usize {
        self.log_rows
    }
    fn n_committed(&self) -> usize {
        MdLayout::new().ncols
    }
    fn degree(&self) -> usize {
        7
    }

    fn eval(&self, r: &Row, acc: &mut Acc) {
        let l = MdLayout::new();
        let c = |i: usize| r.c[i];
        let mult = c(l.mult);
        acc.push(mult * mult.not());
        for &i in &l.bool_cols {
            acc.push(mult * c(i) * c(i).not());
        }
        let d = derive(&l, r);
        let fl = |m: M| c(l.fl + fl_index(m));
        let bits = |base: usize| -> [Fe; 64] { core::array::from_fn(|i| c(base + i)) };

        // widened inputs (sext32 / zext32 for *W ops)
        for i in 0..64 {
            acc.push(mult * (d.x[i] + d.wx[i]));
            acc.push(mult * (d.y[i] + d.wy[i]));
        }
        // signs (only for signed division)
        acc.push(mult * (c(l.sa) + d.sgn * d.x[63]));
        acc.push(mult * (c(l.sb) + d.sgn * d.y[63]));
        // magnitudes
        neg_constraints(acc, mult, &d.x, c(l.sa), l.mx, l.mxc, &c);
        neg_constraints(acc, mult, &d.y, c(l.sb), l.my, l.myc, &c);
        let mx = bits(l.mx);
        let my = bits(l.my);
        let q = bits(l.q);
        let rm = bits(l.rm);

        // multiplier operands
        for i in 0..64 {
            acc.push(mult * (c(l.px + i) + d.is_mul * d.x[i] + d.is_div * q[i]));
            acc.push(mult * (c(l.py + i) + d.is_mul * d.y[i] + d.is_div * my[i]));
        }
        // shift-and-add multiplier: stage j adds PY_j·PX into accumulator bits j..j+64
        for j in 0..64 {
            let pyj = c(l.py + j);
            for k in 0..64 {
                let inp = if j == 0 { Fe::ZERO } else { c(l.ps(j - 1, k + 1)) };
                let add = pyj * c(l.px + k);
                let cin = if k == 0 { Fe::ZERO } else { c(l.pc(j, k)) };
                acc.push(mult * (c(l.ps(j, k)) + inp + add + cin));
                let cout = if k == 63 { c(l.ps(j, 64)) } else { c(l.pc(j, k + 1)) };
                acc.push(mult * (cout + maj(inp, add, cin)));
            }
        }
        let p = |i: usize| prod_bit(&l, &c, i);
        let p_lo: [Fe; 64] = core::array::from_fn(|i| p(i));
        let p_hi: [Fe; 64] = core::array::from_fn(|i| p(64 + i));

        // signed high-word corrections
        let g1 = (fl(M::M_MULH) + fl(M::M_MULHSU)) * d.x[63];
        sub_constraints(acc, mult, &p_hi, &d.y, g1, l.h1, l.h1c, &c);
        let h1 = bits(l.h1);
        let g2 = fl(M::M_MULH) * d.y[63];
        sub_constraints(acc, mult, &h1, &d.x, g2, l.h2, l.h2c, &c);

        // division: Q·|Y| + R' == |X| exactly
        let gd = mult * d.is_div;
        for i in 0..64 {
            let cin = if i == 0 { Fe::ZERO } else { c(l.dc + i - 1) };
            acc.push(gd * (p_lo[i] + rm[i] + cin + mx[i]));
            acc.push(gd * (c(l.dc + i) + maj(p_lo[i], rm[i], cin)));
            acc.push(gd * p_hi[i]);
        }
        acc.push(gd * c(l.dc + 63));
        // |Y| == 0 test
        let my_lo = pack(&my[..32]);
        let my_hi = pack(&my[32..]);
        acc.push(mult * my_lo * c(l.zl));
        acc.push(mult * (c(l.zl) + Fe::ONE + my_lo * c(l.zi_lo)));
        acc.push(mult * my_hi * c(l.zh));
        acc.push(mult * (c(l.zh) + Fe::ONE + my_hi * c(l.zi_hi)));
        let bz = c(l.zl) * c(l.zh);
        // R' < |Y| unless |Y| == 0:  R' + ~|Y| + 1 has no carry out
        for i in 0..64 {
            let cin = if i == 0 { Fe::ONE } else { c(l.cc + i - 1) };
            acc.push(gd * (c(l.cc + i) + maj(rm[i], my[i].not(), cin)));
        }
        acc.push(gd * bz.not() * c(l.cc + 63));
        // divide by zero: Q = all ones
        for i in 0..64 {
            acc.push(gd * bz * q[i].not());
        }
        // reapply signs
        let sq = c(l.sa) + c(l.sb);
        neg_constraints(acc, mult, &q, sq, l.nq, l.nqc, &c);
        neg_constraints(acc, mult, &rm, c(l.sa), l.nr, l.nrc, &c);
        let nq = bits(l.nq);
        let nr = bits(l.nr);
        let qf: [Fe; 64] = core::array::from_fn(|i| bz + bz.not() * nq[i]);

        // result
        let h2 = bits(l.h2);
        let sext = |v: &[Fe; 64], i: usize| if i < 32 { v[i] } else { v[31] };
        for i in 0..64 {
            let out = fl(M::M_MUL) * p_lo[i]
                + fl(M::M_MULW) * sext(&p_lo, i)
                + fl(M::M_MULHU) * p_hi[i]
                + fl(M::M_MULHSU) * h1[i]
                + fl(M::M_MULH) * h2[i]
                + (fl(M::M_DIV) + fl(M::M_DIVU)) * qf[i]
                + (fl(M::M_REM) + fl(M::M_REMU)) * nr[i]
                + (fl(M::M_DIVW) + fl(M::M_DIVUW)) * sext(&qf, i)
                + (fl(M::M_REMW) + fl(M::M_REMUW)) * sext(&nr, i);
            acc.push(mult * (c(l.r + i) + out));
        }
        let _ = d.is_w;
    }

    fn leaf_degree(&self, side: Side) -> usize {
        if side == Side::Read { 2 } else { 0 }
    }

    fn leaf(&self, r: &Row, bus: &Bus, _side: Side) -> Fe {
        let l = MdLayout::new();
        let mut t = vec![TAG_MD];
        t.extend_from_slice(&r.c[l.fl..l.fl + 13]);
        for base in [l.a, l.b, l.r] {
            t.push(pack(&r.c[base..base + 32]));
            t.push(pack(&r.c[base + 32..base + 64]));
        }
        bus.gated(r.c[l.mult], &t)
    }
}

/// Honest witness row for one MUL/DIV operation.
pub struct MdRow(pub Vec<u32>);

fn put(row: &mut [u32], at: usize, v: u64) {
    for i in 0..64 {
        row[at + i] = ((v >> i) & 1) as u32;
    }
}

fn neg_witness(row: &mut [u32], x: u64, g: bool, out: usize, car: usize) -> u64 {
    let gm = if g { u64::MAX } else { 0 };
    let xs = x ^ gm;
    let mut cin = g as u64;
    let mut o = 0u64;
    for i in 0..64 {
        let xi = (xs >> i) & 1;
        o |= (xi ^ cin) << i;
        let cout = xi & cin;
        row[car + i] = cout as u32;
        cin = cout;
    }
    put(row, out, o);
    o
}

fn sub_witness(row: &mut [u32], x: u64, y: u64, g: bool, out: usize, car: usize) -> u64 {
    let yy = !(if g { y } else { 0 });
    let mut cin = 1u64;
    let mut o = 0u64;
    for i in 0..64 {
        let (xi, yi) = ((x >> i) & 1, (yy >> i) & 1);
        o |= (xi ^ yi ^ cin) << i;
        let cout = (xi & yi) | (cin & (xi ^ yi));
        row[car + i] = cout as u32;
        cin = cout;
    }
    put(row, out, o);
    o
}

impl MdRow {
    pub fn new(m: &Micro, a: u64, b: u64, result: u64) -> Self {
        let l = MdLayout::new();
        let mut row = vec![0u32; l.ncols];
        let f = |x: M| flag(m, x);
        row[l.mult] = 1;
        for (k, &fm) in MD_FLAGS.iter().enumerate() {
            row[l.fl + k] = f(fm) as u32;
        }
        put(&mut row, l.a, a);
        put(&mut row, l.b, b);
        put(&mut row, l.r, result);
        let is_w = f(M::M_MULW) || f(M::M_DIVW) || f(M::M_DIVUW) || f(M::M_REMW) || f(M::M_REMUW);
        let sw = f(M::M_MULW) || f(M::M_DIVW) || f(M::M_REMW);
        let widen = |v: u64| if !is_w { v } else if sw { v as u32 as i32 as i64 as u64 } else { v as u32 as u64 };
        let (x, y) = (widen(a), widen(b));
        put(&mut row, l.xw, x);
        put(&mut row, l.yw, y);
        let is_mul = f(M::M_MUL) || f(M::M_MULH) || f(M::M_MULHSU) || f(M::M_MULHU) || f(M::M_MULW);
        let sgn = f(M::M_DIV) || f(M::M_REM) || f(M::M_DIVW) || f(M::M_REMW);
        let sa = sgn && (x >> 63) & 1 == 1;
        let sb = sgn && (y >> 63) & 1 == 1;
        row[l.sa] = sa as u32;
        row[l.sb] = sb as u32;
        let mx = neg_witness(&mut row, x, sa, l.mx, l.mxc);
        let my = neg_witness(&mut row, y, sb, l.my, l.myc);
        let (q, rm) = if is_mul { (0, 0) } else if my == 0 { (u64::MAX, mx) } else { (mx / my, mx % my) };
        put(&mut row, l.q, q);
        put(&mut row, l.rm, rm);
        let (px, py) = if is_mul { (x, y) } else { (q, my) };
        put(&mut row, l.px, px);
        put(&mut row, l.py, py);
        // shift-and-add stages
        let mut accv: u128 = 0;
        for j in 0..64 {
            let addend: u128 = if (py >> j) & 1 == 1 { px as u128 } else { 0 };
            let inp = (accv >> j) as u64; // bits j..j+64 of acc (acc < 2^(j+64))
            let mut cin = 0u64;
            for k in 0..64 {
                let (ik, ak) = ((inp >> k) & 1, ((addend >> k) & 1) as u64);
                row[l.ps(j, k)] = (ik ^ ak ^ cin) as u32;
                let cout = (ik & ak) | (cin & (ik ^ ak));
                if k < 63 {
                    row[l.pc(j, k + 1)] = cout as u32;
                } else {
                    row[l.ps(j, 64)] = cout as u32;
                }
                cin = cout;
            }
            accv += addend << j;
        }
        let p_lo = accv as u64;
        let p_hi = (accv >> 64) as u64;
        let x63 = (x >> 63) & 1 == 1;
        let y63 = (y >> 63) & 1 == 1;
        let h1 = sub_witness(&mut row, p_hi, y, (f(M::M_MULH) || f(M::M_MULHSU)) && x63, l.h1, l.h1c);
        sub_witness(&mut row, h1, x, f(M::M_MULH) && y63, l.h2, l.h2c);
        // division adders
        let mut cin = 0u64;
        for i in 0..64 {
            let (pi, ri) = ((p_lo >> i) & 1, (rm >> i) & 1);
            let cout = (pi & ri) | (cin & (pi ^ ri));
            row[l.dc + i] = cout as u32;
            cin = cout;
        }
        let mut cin = 1u64;
        for i in 0..64 {
            let (ri, yi) = ((rm >> i) & 1, (!my >> i) & 1);
            let cout = (ri & yi) | (cin & (ri ^ yi));
            row[l.cc + i] = cout as u32;
            cin = cout;
        }
        let tinv = |v: u32| -> u32 {
            use ligerito_binary_fields::{BinaryElem32, BinaryFieldElement};
            if v == 0 { 0 } else { BinaryElem32::from(v).inv().poly().value() }
        };
        row[l.zi_lo] = tinv(my as u32);
        row[l.zi_hi] = tinv((my >> 32) as u32);
        row[l.zl] = (my as u32 == 0) as u32;
        row[l.zh] = ((my >> 32) as u32 == 0) as u32;
        neg_witness(&mut row, q, sa ^ sb, l.nq, l.nqc);
        neg_witness(&mut row, rm, sa, l.nr, l.nrc);
        MdRow(row)
    }
}

pub fn columns(rows: &[MdRow], log: usize) -> Vec<Vec<u32>> {
    let l = MdLayout::new();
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
