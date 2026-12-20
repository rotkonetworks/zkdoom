//! CPU table: one row per executed instruction (row `t` executes step `t-1`, so the row
//! index is the global timestamp; row 0 is unused, row `N+1` holds the final state).
//!
//! Every row carries the full register file, the fetched microcode, bit-decomposed ALU
//! operands, a 64-bit adder/subtractor, a 6-stage barrel shifter, zero tests, the
//! load/store byte lanes and two memory-word slots with timestamp range checks.

use crate::engine::{Acc, Air, Bus, Row, Side};
use crate::field::{Fe, ebasis, pack};
use crate::micro::{M, MD_FLAGS, NM, NSLOTS, vreg_of_slot};

pub const TAG_FETCH: Fe = Fe(1);
pub const TAG_MEM: Fe = Fe(2);
pub const TAG_MD: Fe = Fe(3);
pub const TAG_PAGE: Fe = Fe(4);
/// Copy-on-write charge for the first write to a data page.
pub const COW: u64 = nub_exec::gas_const::COW_COST;

/// Column layout of the CPU table.
#[derive(Clone, Debug)]
pub struct CpuLayout {
    pub l: usize,
    pub f: usize,
    pub pf: usize,
    pub df: usize,
    pub cf: usize,
    pub reg_lo: usize,
    pub reg_hi: usize,
    pub rs1_lo: usize,
    pub rs1_hi: usize,
    pub rs2_lo: usize,
    pub rs2_hi: usize,
    pub a: usize,
    pub b: usize,
    pub c: usize,
    pub zi_lo: usize,
    pub zi_hi: usize,
    pub zl: usize,
    pub zh: usize,
    pub sh: usize,
    pub jt: usize,
    pub jc: usize,
    pub rd_lo: usize,
    pub rd_hi: usize,
    pub npc: usize,
    pub span: usize,
    /// incrementer carries into bits 5..=31 (`k[i-5]`)
    pub k: usize,
    /// old word bits, slot0 then slot1 (128)
    pub old: usize,
    /// new word bits, slot0 then slot1 (128)
    pub new: usize,
    pub wf0: usize,
    pub wf1: usize,
    pub vb: usize,
    pub lb: usize,
    pub p0: usize,
    pub d0: usize,
    pub c0: usize,
    pub p1: usize,
    pub d1: usize,
    pub c1: usize,
    /// gas register bits (state), threshold & static-charge bits, sub-results
    pub gb: usize,
    pub thrb: usize,
    pub schb: usize,
    pub gc: usize,
    pub g1: usize,
    pub g1c: usize,
    pub g2: usize,
    pub g2c: usize,
    pub g3: usize,
    pub g3c: usize,
    /// page dirty bits (before the store) and page-access timestamp gadgets
    pub dz0: usize,
    pub dz1: usize,
    pub pp0: usize,
    pub pd0: usize,
    pub pq0: usize,
    pub pp1: usize,
    pub pd1: usize,
    pub pq1: usize,
    pub ncols: usize,
    pub bool_cols: Vec<usize>,
}

impl CpuLayout {
    pub fn new(l: usize) -> Self {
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
        let f = alloc(NM, false);
        let pf = alloc(l, true);
        let df = alloc(l, true);
        let cf = alloc(l, true);
        let reg_lo = alloc(NSLOTS, false);
        let reg_hi = alloc(NSLOTS, false);
        let rs1_lo = alloc(1, false);
        let rs1_hi = alloc(1, false);
        let rs2_lo = alloc(1, false);
        let rs2_hi = alloc(1, false);
        let a = alloc(64, true);
        let b = alloc(64, true);
        let c = alloc(64, true);
        let zi_lo = alloc(1, false);
        let zi_hi = alloc(1, false);
        let zl = alloc(1, true);
        let zh = alloc(1, true);
        let sh = alloc(6 * 64, true);
        let jt = alloc(32, true);
        let jc = alloc(31, true);
        let rd_lo = alloc(1, false);
        let rd_hi = alloc(1, false);
        let npc = alloc(1, false);
        let span = alloc(1, true);
        let k = alloc(27, true);
        let old = alloc(128, true);
        let new = alloc(128, true);
        let wf0 = alloc(1, false);
        let wf1 = alloc(1, false);
        let vb = alloc(64, true);
        let lb = alloc(64, true);
        let p0 = alloc(l, true);
        let d0 = alloc(l, true);
        let c0 = alloc(l, true);
        let p1 = alloc(l, true);
        let d1 = alloc(l, true);
        let c1 = alloc(l, true);
        let gb = alloc(64, true);
        let thrb = alloc(64, true);
        let schb = alloc(64, true);
        let gc = alloc(64, true);
        let g1 = alloc(64, true);
        let g1c = alloc(64, true);
        let g2 = alloc(64, true);
        let g2c = alloc(64, true);
        let g3 = alloc(64, true);
        let g3c = alloc(64, true);
        let dz0 = alloc(1, true);
        let dz1 = alloc(1, true);
        let pp0 = alloc(l, true);
        let pd0 = alloc(l, true);
        let pq0 = alloc(l, true);
        let pp1 = alloc(l, true);
        let pd1 = alloc(l, true);
        let pq1 = alloc(l, true);
        Self {
            l, f, pf, df, cf, reg_lo, reg_hi, rs1_lo, rs1_hi, rs2_lo, rs2_hi, a, b, c, zi_lo,
            zi_hi, zl, zh, sh, jt, jc, rd_lo, rd_hi, npc, span, k, old, new, wf0, wf1, vb, lb,
            p0, d0, c0, p1, d1, c1, gb, thrb, schb, gc, g1, g1c, g2, g2c, g3, g3c, dz0, dz1,
            pp0, pd0, pq0, pp1, pd1, pq1, ncols: n, bool_cols: bools,
        }
    }
    #[inline]
    pub fn fm(&self, m: M) -> usize {
        self.f + m as usize
    }
}

// Public column indices.
pub const P_ACT: usize = 0;
pub const P_ACTNL: usize = 1;
pub const P_FIRST: usize = 2;
pub const P_LAST: usize = 3;
pub const P_FIN: usize = 4;
pub const P_TPACK: usize = 5;
pub const P_TB: usize = 6;

// Next-row view indices.
pub const N_REG_LO: usize = 0;
pub const N_REG_HI: usize = NSLOTS;
pub const N_PC: usize = 2 * NSLOTS;
pub const N_GBS: usize = 2 * NSLOTS + 1;
pub const N_GB: usize = 2 * NSLOTS + 2;

/// Public data the CPU constraints refer to.
#[derive(Clone, Debug)]
pub struct CpuPublic {
    pub log_rows: usize,
    pub steps: usize,
    pub code_base: u32,
    pub entry_pc: u32,
    pub exit_pc: u32,
    pub init_regs: [u64; NSLOTS],
    pub final_regs: [u64; NSLOTS],
    pub gas_init: u64,
    pub gas_final: u64,
    /// Host calls: (row, call number, is ecall.jar, registers after the call).
    pub host: Vec<HostRow>,
    pub end: crate::vm::End,
    pub entry_gbs: bool,
}

#[derive(Clone, Debug)]
pub struct HostRow {
    pub t: usize,
    pub imm: u32,
    pub jar: bool,
    pub regs_out: [u64; NSLOTS],
}

pub struct CpuAir {
    pub lay: CpuLayout,
    pub pub_: CpuPublic,
}

#[inline]
pub fn maj(x: Fe, y: Fe, z: Fe) -> Fe {
    x * y + z * (x + y)
}

/// `Π_k (v_k ? b_k : 1 + b_k)` — selector for the 4-bit index `v`.
#[inline]
pub fn sel4(v: usize, bits: [Fe; 4]) -> Fe {
    let mut acc = Fe::ONE;
    for k in 0..4 {
        acc *= if (v >> k) & 1 == 1 { bits[k] } else { bits[k].not() };
    }
    acc
}

/// `Π_k (o_k ? b_k : 1 + b_k)` over 3 bits.
#[inline]
pub fn sel3(o: usize, bits: [Fe; 3]) -> Fe {
    let mut acc = Fe::ONE;
    for k in 0..3 {
        acc *= if (o >> k) & 1 == 1 { bits[k] } else { bits[k].not() };
    }
    acc
}

/// Constraints for `p + d + 1 == t` over `l` bits (proves `p < t`).
pub fn range_lt(acc: &mut Acc, gate: Fe, p: &[Fe], d: &[Fe], c: &[Fe], t: &[Fe]) {
    let l = p.len();
    for i in 0..l {
        let cin = if i == 0 { Fe::ONE } else { c[i - 1] };
        acc.push(gate * (t[i] + p[i] + d[i] + cin));
        acc.push(gate * (c[i] + maj(p[i], d[i], cin)));
    }
    acc.push(gate * c[l - 1]);
}

pub const ONES32: u32 = 0xffff_ffff;

/// `out = x − y` over 64 bits with **no borrow** (proves `x ≥ y`); `out` may be `None`
/// when only the comparison is needed.
pub fn sub_no_borrow(acc: &mut Acc, gate: Fe, x: &[Fe], y: &[Fe], out: Option<&[Fe]>, car: &[Fe]) {
    for i in 0..64 {
        let cin = if i == 0 { Fe::ONE } else { car[i - 1] };
        let yi = y[i].not();
        if let Some(o) = out {
            acc.push(gate * (o[i] + x[i] + yi + cin));
        }
        acc.push(gate * (car[i] + maj(x[i], yi, cin)));
    }
    acc.push(gate * car[63].not());
}

fn const_bits(v: u64, gate: Fe) -> [Fe; 64] {
    core::array::from_fn(|i| if (v >> i) & 1 == 1 { gate } else { Fe::ZERO })
}

impl CpuAir {
    fn bits<'a>(&self, r: &'a Row, start: usize, w: usize) -> &'a [Fe] {
        &r.c[start..start + w]
    }

    /// Adder sum bits `S_i = A_i + B'_i + cin_i`.
    fn sum_bits(&self, r: &Row) -> [Fe; 64] {
        let l = &self.lay;
        let inv = r.c[l.fm(M::INV)];
        core::array::from_fn(|i| {
            let cin = if i == 0 { inv } else { r.c[l.c + i - 1] };
            r.c[l.a + i] + r.c[l.b + i] + inv + cin
        })
    }

    /// Shifter input `X`.
    fn shifter_input(&self, r: &Row) -> [Fe; 64] {
        let l = &self.lay;
        let wsh = r.c[l.fm(M::WSH)];
        let arith = r.c[l.fm(M::ARITH)];
        let a31 = r.c[l.a + 31];
        core::array::from_fn(|i| {
            let ai = r.c[l.a + i];
            if i < 32 { ai } else { wsh.not() * ai + wsh * arith * a31 }
        })
    }

    /// Loaded value bits from the raw byte lanes.
    fn loaded(&self, r: &Row) -> [Fe; 64] {
        let l = &self.lay;
        let lb = &r.c[l.lb..l.lb + 64];
        let sgn = r.c[l.fm(M::SGN)];
        let (s1, s2, s4, s8) =
            (r.c[l.fm(M::SZ1)], r.c[l.fm(M::SZ2)], r.c[l.fm(M::SZ4)], r.c[l.fm(M::SZ8)]);
        core::array::from_fn(|j| {
            let pick = |w: usize| if j < w { lb[j] } else { sgn * lb[w - 1] };
            s8 * lb[j] + s4 * pick(32) + s2 * pick(16) + s1 * pick(8)
        })
    }

    pub fn lts(&self, r: &Row, s: &[Fe; 64]) -> Fe {
        let l = &self.lay;
        let a63 = r.c[l.a + 63];
        let b63 = r.c[l.b + 63];
        a63 * b63.not() + (Fe::ONE + a63 + b63) * s[63]
    }

    pub fn ltu(&self, r: &Row) -> Fe {
        r.c[self.lay.c + 63].not()
    }

    fn taken(&self, r: &Row, s: &[Fe; 64]) -> Fe {
        let l = &self.lay;
        let f = |m: M| r.c[l.fm(m)];
        let eq = r.c[l.zl] * r.c[l.zh];
        let lts = self.lts(r, s);
        let ltu = self.ltu(r);
        f(M::JAL)
            + f(M::JALR)
            + f(M::BR_EQ) * eq
            + f(M::BR_NE) * eq.not()
            + f(M::BR_LT) * lts
            + f(M::BR_GE) * lts.not()
            + f(M::BR_LTU) * ltu
            + f(M::BR_GEU) * ltu.not()
    }

    /// Word address of slot 1 (`w0 + 8`) as bits 3..32.
    fn w1_bits(&self, r: &Row, s: &[Fe; 64]) -> [Fe; 32] {
        let l = &self.lay;
        core::array::from_fn(|i| match i {
            0..=2 => Fe::ZERO,
            3 => s[3].not(),
            4 => s[4] + s[3],
            _ => s[i] + r.c[l.k + i - 5],
        })
    }
}

impl Air for CpuAir {
    fn name(&self) -> &'static str {
        "cpu"
    }
    fn log_rows(&self) -> usize {
        self.pub_.log_rows
    }
    fn n_committed(&self) -> usize {
        self.lay.ncols
    }
    fn next_cols(&self) -> Vec<usize> {
        let l = &self.lay;
        let mut v: Vec<usize> = (0..NSLOTS).map(|s| l.reg_lo + s).collect();
        v.extend((0..NSLOTS).map(|s| l.reg_hi + s));
        v.push(l.fm(M::PC));
        v.push(l.fm(M::GBS));
        v.extend(l.gb..l.gb + 64);
        v
    }
    fn public_cols(&self) -> Vec<Vec<Fe>> {
        let len = 1usize << self.pub_.log_rows;
        let n = self.pub_.steps;
        let col = |f: &dyn Fn(usize) -> bool| (0..len).map(|x| Fe::bit(f(x))).collect::<Vec<_>>();
        let mut v = vec![
            col(&|x| x >= 1 && x <= n),
            col(&|x| x >= 1 && x < n),
            col(&|x| x == 1),
            col(&|x| x == n),
            col(&|x| x == n + 1),
            (0..len).map(|x| Fe::t32(x as u32)).collect(),
        ];
        for i in 0..self.lay.l {
            v.push(col(&|x| (x >> i) & 1 == 1));
        }
        // host-call columns: HROW, HKIND, HJAR, HREG_LO[15], HREG_HI[15]
        let mut h = vec![vec![Fe::ZERO; len]; 3 + 2 * NSLOTS];
        for hr in &self.pub_.host {
            h[0][hr.t] = Fe::ONE;
            h[1][hr.t] = Fe::t32(hr.imm);
            h[2][hr.t] = Fe::bit(hr.jar);
            for s in 0..NSLOTS {
                h[3 + s][hr.t] = Fe::t32(hr.regs_out[s] as u32);
                h[3 + NSLOTS + s][hr.t] = Fe::t32((hr.regs_out[s] >> 32) as u32);
            }
        }
        v.extend(h);
        v
    }
    fn degree(&self) -> usize {
        8
    }

    fn eval(&self, r: &Row, acc: &mut Acc) {
        let l = &self.lay;
        let pb = &self.pub_;
        let c = |i: usize| r.c[i];
        let f = |m: M| r.c[l.fm(m)];
        let act = r.p[P_ACT];
        let actnl = r.p[P_ACTNL];
        let first = r.p[P_FIRST];
        let last = r.p[P_LAST];
        let fin = r.p[P_FIN];
        let tb = &r.p[P_TB..P_TB + l.l];
        let e = ebasis();

        // -- booleanity of every bit column (active rows)
        for &i in &l.bool_cols {
            acc.push(act * c(i) * c(i).not());
        }
        // -- fail closed
        acc.push(act * f(M::UNSUP));

        // -- instruction-fetch timestamp: prev < t
        range_lt(
            acc,
            act,
            self.bits(r, l.pf, l.l),
            self.bits(r, l.df, l.l),
            self.bits(r, l.cf, l.l),
            tb,
        );

        // -- register reads
        let rbits = |base: M| -> [Fe; 4] { core::array::from_fn(|k| r.c[l.fm(base) + k]) };
        let (rd_b, rs1_b, rs2_b) = (rbits(M::RD0), rbits(M::RS10), rbits(M::RS20));
        let read = |bits: [Fe; 4], base: usize| -> Fe {
            (0..NSLOTS).map(|s| sel4(vreg_of_slot(s) as usize, bits) * r.c[base + s]).sum()
        };
        acc.push(act * (c(l.rs1_lo) + read(rs1_b, l.reg_lo)));
        acc.push(act * (c(l.rs1_hi) + read(rs1_b, l.reg_hi)));
        acc.push(act * (c(l.rs2_lo) + read(rs2_b, l.reg_lo)));
        acc.push(act * (c(l.rs2_hi) + read(rs2_b, l.reg_hi)));

        // -- host calls happen exactly at the public transcript rows, with the public kind
        let ph = P_TB + l.l;
        let hrow = r.p[ph];
        acc.push(act * (f(M::HOST) + hrow));
        acc.push(act * hrow * (f(M::IMM_LO) + r.p[ph + 1]));
        acc.push(act * hrow * (f(M::JAR) + r.p[ph + 2]));

        // -- register file transition + boundaries (host rows: registers from the transcript)
        let wr = f(M::WR);
        for s in 0..NSLOTS {
            let w = wr * sel4(vreg_of_slot(s) as usize, rd_b);
            for (base, nb, rdv, hreg) in [
                (l.reg_lo, N_REG_LO, c(l.rd_lo), r.p[ph + 3 + s]),
                (l.reg_hi, N_REG_HI, c(l.rd_hi), r.p[ph + 3 + NSLOTS + s]),
            ] {
                let cur = c(base + s);
                acc.push(act * hrow.not() * (r.n[nb + s] + cur + w * (rdv + cur)));
                acc.push(act * hrow * (r.n[nb + s] + hreg));
            }
            let (il, ih) = split64(pb.init_regs[s]);
            let (fl, fh) = split64(pb.final_regs[s]);
            acc.push(first * (c(l.reg_lo + s) + il));
            acc.push(first * (c(l.reg_hi + s) + ih));
            acc.push(fin * (c(l.reg_lo + s) + fl));
            acc.push(fin * (c(l.reg_hi + s) + fh));
        }

        // -- ALU operands
        let a = self.bits(r, l.a, 64);
        let b = self.bits(r, l.b, 64);
        acc.push(act * (pack(&a[..32]) + c(l.rs1_lo)));
        acc.push(act * (pack(&a[32..]) + c(l.rs1_hi)));
        let immsel = f(M::IMMSEL);
        acc.push(act * (pack(&b[..32]) + immsel * f(M::IMM_LO) + immsel.not() * c(l.rs2_lo)));
        acc.push(act * (pack(&b[32..]) + immsel * f(M::IMM_HI) + immsel.not() * c(l.rs2_hi)));

        // -- adder / subtractor: S = A + (B ^ INV) + INV
        let inv = f(M::INV);
        for i in 0..64 {
            let cin = if i == 0 { inv } else { c(l.c + i - 1) };
            acc.push(act * (c(l.c + i) + maj(a[i], b[i] + inv, cin)));
        }
        let s = self.sum_bits(r);
        let s_lo = pack(&s[..32]);
        let s_hi = pack(&s[32..]);
        // zero tests: zl == [S_lo == 0], zh == [S_hi == 0]
        acc.push(act * s_lo * c(l.zl));
        acc.push(act * (c(l.zl) + Fe::ONE + s_lo * c(l.zi_lo)));
        acc.push(act * s_hi * c(l.zh));
        acc.push(act * (c(l.zh) + Fe::ONE + s_hi * c(l.zi_hi)));

        // -- barrel shifter
        let x = self.shifter_input(r);
        let wsh = f(M::WSH);
        let left = f(M::LEFT);
        let fill = f(M::ARITH) * x[63];
        for k in 0..6 {
            let d = 1usize << k;
            let sk = if k == 5 { b[5] * wsh.not() } else { b[k] };
            let inp = |i: usize| if k == 0 { x[i] } else { c(l.sh + (k - 1) * 64 + i) };
            for i in 0..64 {
                let lft = if i >= d { inp(i - d) } else { Fe::ZERO };
                let rgt = if i + d < 64 { inp(i + d) } else { fill };
                let shifted = left * lft + left.not() * rgt;
                acc.push(act * (c(l.sh + k * 64 + i) + inp(i) + sk * (shifted + inp(i))));
            }
        }
        let shr = self.bits(r, l.sh + 5 * 64, 64);

        // -- jalr target: JT + code_base == S[0..32] (mod 2^32)
        for i in 0..32 {
            let cb = Fe::bit((pb.code_base >> i) & 1 == 1);
            let cin = if i == 0 { Fe::ZERO } else { c(l.jc + i - 1) };
            acc.push(act * (s[i] + c(l.jt + i) + cb + cin));
            if i < 31 {
                acc.push(act * (c(l.jc + i) + maj(c(l.jt + i), cb, cin)));
            }
        }
        let jtp = pack(self.bits(r, l.jt, 32));

        // -- result selection (everything except MUL/DIV, whose RD comes over the bus)
        let ones = Fe::t32(ONES32);
        let lts = self.lts(r, &s);
        let ltu = self.ltu(r);
        let and: Vec<Fe> = (0..64).map(|i| a[i] * b[i]).collect();
        let or: Vec<Fe> = (0..64).map(|i| a[i] + b[i] + a[i] * b[i]).collect();
        let xor: Vec<Fe> = (0..64).map(|i| a[i] + b[i]).collect();
        let lv = self.loaded(r);
        let res_lo = f(M::R_S) * s_lo
            + f(M::R_SW) * s_lo
            + f(M::R_LTS) * lts
            + f(M::R_LTU) * ltu
            + f(M::R_AND) * pack(&and[..32])
            + f(M::R_OR) * pack(&or[..32])
            + f(M::R_XOR) * pack(&xor[..32])
            + (f(M::R_SH) + f(M::R_SHW)) * pack(&shr[..32])
            + f(M::R_SV) * f(M::SV_LO)
            + f(M::R_LD) * pack(&lv[..32]);
        let res_hi = f(M::R_S) * s_hi
            + f(M::R_SW) * s[31] * ones
            + f(M::R_AND) * pack(&and[32..])
            + f(M::R_OR) * pack(&or[32..])
            + f(M::R_XOR) * pack(&xor[32..])
            + f(M::R_SH) * pack(&shr[32..])
            + f(M::R_SHW) * shr[31] * ones
            + f(M::R_SV) * f(M::SV_HI)
            + f(M::R_LD) * pack(&lv[32..]);
        let not_md = (f(M::MD) + f(M::ZB)).not();
        acc.push(act * not_md * (c(l.rd_lo) + res_lo));
        acc.push(act * not_md * (c(l.rd_hi) + res_hi));

        // -- control flow
        let taken = self.taken(r, &s);
        let jalr = f(M::JALR);
        let target = jalr * jtp + jalr.not() * f(M::TGT);
        acc.push(act * (c(l.npc) + f(M::FALL) + taken * (target + f(M::FALL))));
        acc.push(actnl * (r.n[N_PC] + c(l.npc)));
        acc.push(actnl * taken * r.n[N_GBS].not());
        acc.push(first * (f(M::PC) + Fe::t32(pb.entry_pc)));
        if pb.entry_gbs {
            acc.push(first * f(M::GBS).not());
        }
        // segment end: exiting host call (exit pc = next pc), `trap` (exit pc = its pc), or
        // continuation (exit pc = next pc; the taken bit is public for the next segment)
        match pb.end {
            crate::vm::End::Trap => {
                acc.push(last * (f(M::PC) + Fe::t32(pb.exit_pc)));
                acc.push(last * f(M::TRAP).not());
            }
            crate::vm::End::Exit => {
                acc.push(last * (c(l.npc) + Fe::t32(pb.exit_pc)));
                acc.push(last * f(M::HOST).not());
            }
            crate::vm::End::Continue { taken: tk } => {
                acc.push(last * (c(l.npc) + Fe::t32(pb.exit_pc)));
                acc.push(last * f(M::TRAP));
                acc.push(last * (taken + Fe::bit(tk)));
            }
        }
        acc.push(act * last.not() * f(M::TRAP));

        // -- memory
        let mem = f(M::MEM);
        let store = f(M::STORE);
        let span = c(l.span);
        let g0 = act * mem;
        let g1 = g0 * span;
        let o = [s[0], s[1], s[2]];
        let (z1, z2, z4, z8) = (f(M::SZ1), f(M::SZ2), f(M::SZ4), f(M::SZ8));
        let span_expr = z2 * o[0] * o[1] * o[2]
            + z4 * o[2] * (o[0] + o[1] + o[0] * o[1])
            + z8 * (Fe::ONE + o[0].not() * o[1].not() * o[2].not());
        acc.push(g0 * (span + span_expr));
        // incrementer carries: k_i = carry into bit i of (w0 + 8); k_4 = s_3
        for i in 5..32 {
            let kin = if i == 5 { s[3] * s[4] } else { s[i - 1] * c(l.k + i - 6) };
            acc.push(act * (c(l.k + i - 5) + kin));
        }
        let sels: [Fe; 8] = core::array::from_fn(|ov| sel3(ov, o));
        let conc = |j: usize| c(l.old + j);
        // raw byte lanes
        for k in 0..8 {
            for i in 0..8 {
                let sum: Fe = (0..8).map(|ov| sels[ov] * conc(8 * (ov + k) + i)).sum();
                acc.push(g0 * (c(l.lb + 8 * k + i) + sum));
            }
        }
        // store lanes: NEW = OLD with the addressed bytes replaced by rs2 bytes
        let vb = self.bits(r, l.vb, 64);
        acc.push(act * (pack(&vb[..32]) + c(l.rs2_lo)));
        acc.push(act * (pack(&vb[32..]) + c(l.rs2_hi)));
        for j in 0..128 {
            let byte = j / 8;
            let bit = j % 8;
            let mut upd = Fe::ZERO;
            for ov in 0..8 {
                if byte < ov {
                    continue;
                }
                let rel = byte - ov; // byte index within the stored value
                let mut szsel = Fe::ZERO;
                for (z, w) in [(z1, 1), (z2, 2), (z4, 4), (z8, 8)] {
                    if rel < w {
                        szsel += z;
                    }
                }
                if rel < 8 {
                    upd += sels[ov] * szsel * (vb[8 * rel + bit] + conc(j));
                }
            }
            acc.push(act * (c(l.new + j) + conc(j) + store * upd));
        }
        acc.push(act * store * c(l.wf0).not());
        acc.push(act * store * span * c(l.wf1).not());
        range_lt(
            acc,
            g0,
            self.bits(r, l.p0, l.l),
            self.bits(r, l.d0, l.l),
            self.bits(r, l.c0, l.l),
            tb,
        );
        range_lt(
            acc,
            g1,
            self.bits(r, l.p1, l.l),
            self.bits(r, l.d1, l.l),
            self.bits(r, l.c1, l.l),
            tb,
        );
        // -- gas: gate (G >= THR), G1 = G - SCH, G2 = G1 - cow0·COW, G3 = G2 - cow1·COW
        let gb = self.bits(r, l.gb, 64);
        let thrb = self.bits(r, l.thrb, 64);
        let schb = self.bits(r, l.schb, 64);
        acc.push(act * (pack(&thrb[..32]) + f(M::THR_LO)));
        acc.push(act * (pack(&thrb[32..]) + f(M::THR_HI)));
        acc.push(act * (pack(&schb[..32]) + f(M::SCH_LO)));
        acc.push(act * (pack(&schb[32..]) + f(M::SCH_HI)));
        sub_no_borrow(acc, act, gb, thrb, None, self.bits(r, l.gc, 64));
        sub_no_borrow(acc, act, gb, schb, Some(self.bits(r, l.g1, 64)), self.bits(r, l.g1c, 64));
        let k12 = c(l.k + 12 - 5);
        let gp0 = act * store;
        let gp1 = gp0 * span * k12;
        let cow0 = gp0 * c(l.dz0).not();
        let cow1 = gp1 * c(l.dz1).not();
        sub_no_borrow(acc, act, self.bits(r, l.g1, 64), &const_bits(COW, cow0), Some(self.bits(r, l.g2, 64)), self.bits(r, l.g2c, 64));
        sub_no_borrow(acc, act, self.bits(r, l.g2, 64), &const_bits(COW, cow1), Some(self.bits(r, l.g3, 64)), self.bits(r, l.g3c, 64));
        for i in 0..64 {
            acc.push(act * (r.n[N_GB + i] + c(l.g3 + i)));
        }
        let (gil, gih) = split64(pb.gas_init);
        let (gfl, gfh) = split64(pb.gas_final);
        acc.push(first * (pack(&gb[..32]) + gil));
        acc.push(first * (pack(&gb[32..]) + gih));
        acc.push(fin * (pack(&gb[..32]) + gfl));
        acc.push(fin * (pack(&gb[32..]) + gfh));
        // -- page dirty-bit accesses (stores only): prev < t
        range_lt(acc, gp0, self.bits(r, l.pp0, l.l), self.bits(r, l.pd0, l.l), self.bits(r, l.pq0, l.l), tb);
        range_lt(acc, gp1, self.bits(r, l.pp1, l.l), self.bits(r, l.pd1, l.l), self.bits(r, l.pq1, l.l), tb);
        let _ = e;
    }

    fn leaf_degree(&self, side: Side) -> usize {
        match side {
            Side::Write => 23,
            Side::Read => 17,
        }
    }

    fn leaf(&self, r: &Row, bus: &Bus, side: Side) -> Fe {
        let l = &self.lay;
        let c = |i: usize| r.c[i];
        let f = |m: M| r.c[l.fm(m)];
        let act = r.p[P_ACT];
        let tpack = r.p[P_TPACK];
        let s = self.sum_bits(r);
        let mem = f(M::MEM);
        let g0 = act * mem;
        let g1 = g0 * c(l.span);
        let w0 = pack(&[&[Fe::ZERO; 3][..], &s[3..32]].concat());
        let w1 = pack(&self.w1_bits(r, &s));
        let gp0 = act * f(M::STORE);
        let gp1 = gp0 * c(l.span) * c(l.k + 12 - 5);
        let page0 = pack(&[&[Fe::ZERO; 12][..], &s[12..32]].concat());
        let page1 = pack(&[&[Fe::ZERO; 12][..], &self.w1_bits(r, &s)[12..32]].concat());
        let word = |base: usize| (pack(&r.c[base..base + 32]), pack(&r.c[base + 32..base + 64]));

        let mut fetch = Vec::with_capacity(NM + 2);
        fetch.push(TAG_FETCH);
        fetch.extend_from_slice(&r.c[l.f..l.f + NM]);
        match side {
            Side::Write => {
                fetch.push(tpack);
                let (n0l, n0h) = word(l.new);
                let (n1l, n1h) = word(l.new + 64);
                let mut md = vec![TAG_MD];
                md.extend(MD_FLAGS.iter().map(|&m| f(m)));
                md.extend([c(l.rs1_lo), c(l.rs1_hi), c(l.rs2_lo), c(l.rs2_hi), c(l.rd_lo), c(l.rd_hi)]);
                bus.gated(act, &fetch)
                    * bus.gated(g0, &[TAG_MEM, w0, n0l, n0h, c(l.wf0), tpack])
                    * bus.gated(g1, &[TAG_MEM, w1, n1l, n1h, c(l.wf1), tpack])
                    * bus.gated(act * f(M::MD), &md)
                    * bus.gated(act * f(M::ZB), &[
                        crate::zb::TAG_ZB,
                        f(M::ZB_LO),
                        f(M::ZB_HI),
                        c(l.rs1_lo),
                        c(l.rs1_hi),
                        pack(&r.c[l.b..l.b + 32]),
                        pack(&r.c[l.b + 32..l.b + 64]),
                        c(l.rd_lo),
                        c(l.rd_hi),
                    ])
                    * bus.gated(gp0, &[TAG_PAGE, page0, Fe::ONE, tpack])
                    * bus.gated(gp1, &[TAG_PAGE, page1, Fe::ONE, tpack])
            }
            Side::Read => {
                fetch.push(pack(&r.c[l.pf..l.pf + l.l]));
                let (o0l, o0h) = word(l.old);
                let (o1l, o1h) = word(l.old + 64);
                let p0 = pack(&r.c[l.p0..l.p0 + l.l]);
                let p1 = pack(&r.c[l.p1..l.p1 + l.l]);
                bus.gated(act, &fetch)
                    * bus.gated(g0, &[TAG_MEM, w0, o0l, o0h, c(l.wf0), p0])
                    * bus.gated(g1, &[TAG_MEM, w1, o1l, o1h, c(l.wf1), p1])
                    * bus.gated(gp0, &[TAG_PAGE, page0, c(l.dz0), pack(&r.c[l.pp0..l.pp0 + l.l])])
                    * bus.gated(gp1, &[TAG_PAGE, page1, c(l.dz1), pack(&r.c[l.pp1..l.pp1 + l.l])])
            }
        }
    }
}

#[inline]
pub fn split64(v: u64) -> (Fe, Fe) {
    (Fe::t32(v as u32), Fe::t32((v >> 32) as u32))
}
