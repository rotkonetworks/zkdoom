//! Table-generic proof engine.
//!
//! A statement is a set of tables (AIRs). Each table has `2^n` rows, committed columns
//! (`GF(2^32)` values), public columns (recomputed by the verifier) and optional
//! "next-row" views of committed columns. Every table proves:
//!
//! 1. **Constraints** — `Σ_x eq(r,x)·Σ_k λ^k·C_k(row_x) = 0` (zerocheck), so every
//!    constraint holds on every row (up to `deg/|F|` error).
//! 2. **Bus leaves** — for each side (`Write`/`Read`) the product of its per-row leaf
//!    values, by a GKR grand product reduced to a sumcheck over the row polynomials.
//!
//! The verifier checks `Π(writes) == Π(reads)` across all tables plus verifier-computed
//! public multisets (multiset equality ⇒ memory/lookup/bus consistency).
//!
//! All committed columns are concatenated into ONE Ligerito polynomial. Every sumcheck
//! ends in claimed column evaluations, which are batched with a fresh challenge into a
//! single dense linear claim opened by `prove_with_post_commit_linear_claims`. Nothing the
//! prover asserts about the trace escapes the commitment.

use std::marker::PhantomData;

use ligerito::{
    FiatShamir, FinalizedLigeritoProof, LinearClaim, ProverConfig, Transcript, VerifierConfig,
    hardcoded_config_12, hardcoded_config_12_verifier, hardcoded_config_16,
    hardcoded_config_16_verifier, prove_with_post_commit_linear_claims, prover_config_for_log_size,
    verifier_config_for_log_size, verify_with_post_commit_linear_claims,
};
use rayon::prelude::*;

use crate::field::{B128, Fe, T, eq_eval, eq_table, mle, shift};
use crate::gkr::{self, ProductProof};
use crate::sumcheck::{self, SumcheckProof, absorb, challenge, challenges};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Write,
    Read,
}

/// Values of one row (or of the multilinear extensions at a point).
pub struct Row<'a> {
    /// committed columns
    pub c: &'a [Fe],
    /// next-row views, indexed by position in `Air::next_cols()`
    pub n: &'a [Fe],
    /// public columns
    pub p: &'a [Fe],
}

/// Random-linear-combination accumulator for constraints.
pub struct Acc {
    lambda: Fe,
    pow: Fe,
    pub sum: Fe,
    /// When set, records each constraint value (debugging / witness checks).
    pub log: Option<Vec<Fe>>,
}

impl Acc {
    pub fn new(lambda: Fe) -> Self {
        Self { lambda, pow: Fe::ONE, sum: Fe::ZERO, log: None }
    }
    pub fn recording() -> Self {
        Self { lambda: Fe::ONE, pow: Fe::ONE, sum: Fe::ZERO, log: Some(Vec::new()) }
    }
    /// Assert `e == 0` on every row.
    #[inline]
    pub fn push(&mut self, e: Fe) {
        self.sum += self.pow * e;
        self.pow *= self.lambda;
        if let Some(l) = &mut self.log {
            l.push(e);
        }
    }
    pub fn first_nonzero(&self) -> Option<usize> {
        self.log.as_ref()?.iter().position(|e| !e.is_zero())
    }
}

/// Multiset fingerprints: `fp(t) = γ + Σ_i β^i · t_i` (with `t_0` a domain tag).
pub struct Bus {
    pub gamma: Fe,
    pub beta_pows: Vec<Fe>,
}

impl Bus {
    pub fn new(gamma: Fe, beta: Fe, width: usize) -> Self {
        let mut beta_pows = Vec::with_capacity(width);
        let mut p = Fe::ONE;
        for _ in 0..width {
            beta_pows.push(p);
            p *= beta;
        }
        Self { gamma, beta_pows }
    }
    #[inline]
    pub fn fp(&self, comps: &[Fe]) -> Fe {
        assert!(comps.len() <= self.beta_pows.len(), "bus tuple too wide");
        let mut acc = self.gamma;
        for (i, &c) in comps.iter().enumerate() {
            acc += self.beta_pows[i] * c;
        }
        acc
    }
    /// `gate·fp(t) + (1 − gate)`: contributes `fp(t)` iff `gate == 1` (gate must be boolean).
    #[inline]
    pub fn gated(&self, gate: Fe, comps: &[Fe]) -> Fe {
        gate * self.fp(comps) + gate.not()
    }
}

pub const BUS_WIDTH: usize = 128;

pub trait Air: Sync {
    fn name(&self) -> &'static str;
    fn log_rows(&self) -> usize;
    fn n_committed(&self) -> usize;
    /// Committed column indices that also need a next-row view.
    fn next_cols(&self) -> Vec<usize> {
        Vec::new()
    }
    /// Public (verifier-computed) columns, each of length `2^log_rows`.
    fn public_cols(&self) -> Vec<Vec<Fe>> {
        Vec::new()
    }
    /// Maximum total degree of any constraint (without the `eq` factor).
    fn degree(&self) -> usize;
    fn eval(&self, row: &Row, acc: &mut Acc);
    /// Degree of the leaf polynomial for `side`; `0` means the table has no leaves there.
    fn leaf_degree(&self, _side: Side) -> usize {
        0
    }
    fn leaf(&self, _row: &Row, _bus: &Bus, _side: Side) -> Fe {
        Fe::ONE
    }
}

/// Public multiset contributions (verifier-computed): `(Π writes, Π reads)`.
pub type PublicProducts<'a> = &'a (dyn Fn(&Bus) -> (Fe, Fe) + Sync);

#[derive(Clone, Debug)]
pub struct BusProof {
    pub side: Side,
    pub product: ProductProof,
    pub leaf_sc: SumcheckProof,
    pub c: Vec<Fe>,
    pub n: Vec<Fe>,
}

#[derive(Clone, Debug)]
pub struct TableProof {
    pub zc: SumcheckProof,
    pub c: Vec<Fe>,
    pub n: Vec<Fe>,
    pub buses: Vec<BusProof>,
}

pub struct Proof {
    pub log_size: u32,
    pub pcs: FinalizedLigeritoProof<T, B128>,
    pub tables: Vec<TableProof>,
}

impl Proof {
    pub fn byte_size(&self) -> usize {
        let mut fe = 0usize;
        for t in &self.tables {
            fe += t.zc.rounds.iter().map(|r| r.len()).sum::<usize>() + t.c.len() + t.n.len();
            for b in &t.buses {
                fe += 1 + b.c.len() + b.n.len();
                fe += b.leaf_sc.rounds.iter().map(|r| r.len()).sum::<usize>();
                for (sc, _, _) in &b.product.layers {
                    fe += 2 + sc.rounds.iter().map(|r| r.len()).sum::<usize>();
                }
            }
        }
        self.pcs.size_of() + fe * 16
    }
}

fn select_log_size(n: usize) -> u32 {
    let mut log = 12u32;
    while (1usize << log) < n {
        log += 1;
    }
    match log {
        0..=12 => 12,
        13..=16 => 16,
        l => l.max(20),
    }
}

fn prover_config(log: u32) -> ProverConfig<T, B128> {
    match log {
        12 => hardcoded_config_12(PhantomData, PhantomData),
        16 => hardcoded_config_16(PhantomData, PhantomData),
        n => prover_config_for_log_size::<T, B128>(n),
    }
}

fn verifier_config(log: u32) -> VerifierConfig {
    match log {
        12 => hardcoded_config_12_verifier(),
        16 => hardcoded_config_16_verifier(),
        n => verifier_config_for_log_size(n),
    }
}

/// Column offsets in the concatenated polynomial.
struct Layout {
    offsets: Vec<Vec<usize>>,
    total: usize,
}

fn layout(airs: &[&dyn Air]) -> Layout {
    let mut off = 0usize;
    let mut offsets = Vec::new();
    for a in airs {
        let len = 1usize << a.log_rows();
        let mut v = Vec::new();
        for _ in 0..a.n_committed() {
            v.push(off);
            off += len;
        }
        offsets.push(v);
    }
    Layout { offsets, total: off }
}

fn absorb_header(fs: &mut FiatShamir, header: &[u8], airs: &[&dyn Air]) {
    fs.absorb_bytes(b"pvm2-zkvm-v1-statement", header);
    for a in airs {
        let mut buf = Vec::new();
        buf.extend_from_slice(a.name().as_bytes());
        buf.extend_from_slice(&(a.log_rows() as u32).to_le_bytes());
        buf.extend_from_slice(&(a.n_committed() as u32).to_le_bytes());
        buf.extend_from_slice(&(a.next_cols().len() as u32).to_le_bytes());
        buf.extend_from_slice(&(a.degree() as u32).to_le_bytes());
        fs.absorb_bytes(b"pvm2-zkvm-v1-table", &buf);
    }
}

/// One pending opening: MLE of committed column `col` of table `t` (optionally shifted)
/// at `point` equals `value`.
struct Opening {
    t: usize,
    col: usize,
    shifted: bool,
    point: Vec<Fe>,
    value: Fe,
}

fn build_linear_claim(
    openings: &[Opening],
    lay: &Layout,
    poly_len: usize,
    mu: Fe,
) -> LinearClaim<B128> {
    use std::collections::HashMap;
    // Coefficient μ^k for opening k, value Σ μ^k·v_k.
    let mut value = Fe::ZERO;
    let mut coefs = Vec::with_capacity(openings.len());
    let mut coef = Fe::ONE;
    for o in openings {
        value += coef * o.value;
        coefs.push(coef);
        coef *= mu;
    }
    // One eq table per distinct point (there are only a handful), shared by all columns.
    let mut point_id: HashMap<Vec<u128>, usize> = HashMap::new();
    let mut eqs: Vec<Vec<Fe>> = Vec::new();
    let pid: Vec<usize> = openings
        .iter()
        .map(|o| {
            let key: Vec<u128> = o.point.iter().map(|f| f.0).collect();
            *point_id.entry(key).or_insert_with(|| {
                eqs.push(eq_table(&o.point));
                eqs.len() - 1
            })
        })
        .collect();
    // Group openings by committed column; columns occupy disjoint ranges, so fill in parallel.
    let mut by_col: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (k, o) in openings.iter().enumerate() {
        by_col.entry((o.t, o.col)).or_default().push(k);
    }
    let mut cols: Vec<(usize, Vec<usize>)> =
        by_col.into_iter().map(|((t, c), ks)| (lay.offsets[t][c], ks)).collect();
    cols.sort_unstable_by_key(|(b, _)| *b);
    let weights: Vec<(usize, B128)> = cols
        .par_iter()
        .flat_map_iter(|(base, ks)| {
            let len = eqs[pid[ks[0]]].len();
            let mut w = vec![Fe::ZERO; len];
            for &k in ks {
                let (c, e, sh) = (coefs[k], &eqs[pid[k]], openings[k].shifted);
                debug_assert_eq!(e.len(), len);
                if sh {
                    for x in 0..len - 1 {
                        w[x + 1] += c * e[x];
                    }
                } else {
                    for x in 0..len {
                        w[x] += c * e[x];
                    }
                }
            }
            let base = *base;
            w.into_iter()
                .enumerate()
                .filter(|(_, v)| !v.is_zero())
                .map(move |(x, v)| (base + x, v.b()))
                .collect::<Vec<_>>()
        })
        .collect();
    debug_assert!(weights.last().map_or(true, |(i, _)| *i < poly_len));
    LinearClaim { weights, value: value.b() }
}

fn row_tables(cols: &[Vec<Fe>], next_idx: &[usize], publics: &[Vec<Fe>]) -> Vec<Vec<Fe>> {
    let mut v: Vec<Vec<Fe>> = Vec::with_capacity(cols.len() + next_idx.len() + publics.len());
    v.extend(cols.iter().cloned());
    v.extend(next_idx.iter().map(|&j| shift(&cols[j])));
    v.extend(publics.iter().cloned());
    v
}

fn split<'a>(vals: &'a [Fe], nc: usize, nn: usize) -> Row<'a> {
    Row { c: &vals[..nc], n: &vals[nc..nc + nn], p: &vals[nc + nn..] }
}

/// Row-by-row witness self-checks are expensive; they run in tests, debug builds, or with
/// `ZKVM_CHECK` set. They only guard the honest prover against bugs, not soundness.
fn full_checks() -> bool {
    cfg!(test) || cfg!(debug_assertions) || std::env::var_os("ZKVM_CHECK").is_some()
}

/// Prove. `committed[t][c]` holds column `c` of table `t` as raw `u32` limbs.
/// Panics if the witness violates a constraint or the multiset equality.
pub fn prove(
    header: &[u8],
    airs: &[&dyn Air],
    committed: &[Vec<Vec<u32>>],
    publics: PublicProducts,
) -> Proof {
    prove_inner(header, airs, committed, publics, full_checks())
}

/// Cheating-prover entry point for soundness tests: proves whatever witness it is given,
/// without any sanity checks. A sound verifier must reject invalid witnesses.
#[doc(hidden)]
pub fn prove_unchecked(
    header: &[u8],
    airs: &[&dyn Air],
    committed: &[Vec<Vec<u32>>],
    publics: PublicProducts,
) -> Proof {
    prove_inner(header, airs, committed, publics, false)
}

fn prove_inner(
    header: &[u8],
    airs: &[&dyn Air],
    committed: &[Vec<Vec<u32>>],
    publics: PublicProducts,
    check: bool,
) -> Proof {
    assert_eq!(airs.len(), committed.len());
    for (a, c) in airs.iter().zip(committed) {
        assert_eq!(c.len(), a.n_committed(), "{}: column count", a.name());
        for col in c {
            assert_eq!(col.len(), 1 << a.log_rows(), "{}: column height", a.name());
        }
    }
    let lay = layout(airs);
    let log_size = select_log_size(lay.total.max(1));
    let poly_len = 1usize << log_size;
    let mut poly = vec![T::from(0u32); poly_len];
    for (t, cols) in committed.iter().enumerate() {
        for (c, col) in cols.iter().enumerate() {
            let base = lay.offsets[t][c];
            for (x, &v) in col.iter().enumerate() {
                poly[base + x] = T::from(v);
            }
        }
    }
    let lifted: Vec<Vec<Vec<Fe>>> = committed
        .par_iter()
        .map(|cols| cols.iter().map(|c| c.iter().map(|&v| Fe::t32(v)).collect()).collect())
        .collect();

    let mut fs = FiatShamir::new_blake3();
    absorb_header(&mut fs, header, airs);
    let config = prover_config(log_size);

    let mut tables_out: Vec<TableProof> = Vec::new();
    let timing = std::env::var_os("ZKVM_TIMING").is_some();
    let tm = |what: &str, t0: std::time::Instant| {
        if timing {
            eprintln!("  [timing] {what}: {:.2?}", t0.elapsed());
        }
    };
    if timing {
        eprintln!("  [timing] poly 2^{log_size} ({} used)", lay.total);
    }
    let t_all = std::time::Instant::now();
    let mut t_inner = std::time::Duration::ZERO;
    let (pcs, ()) = prove_with_post_commit_linear_claims(&config, &poly, fs, |fs, _root| {
        let t_cb = std::time::Instant::now();
        let beta = challenge(fs);
        let gamma = challenge(fs);
        let bus = Bus::new(gamma, beta, BUS_WIDTH);
        let mut openings: Vec<Opening> = Vec::new();
        let (mut pw, mut pr) = publics(&bus);

        for (ti, air) in airs.iter().enumerate() {
            let n = air.log_rows();
            let nc = air.n_committed();
            let next_idx = air.next_cols();
            let nn = next_idx.len();
            let pubs = air.public_cols();
            let cols = &lifted[ti];

            // (1) constraints
            fs.absorb_bytes(b"zkvm-table", air.name().as_bytes());
            let lambda = challenge(fs);
            let r = challenges(fs, n);
            let mut tabs = vec![eq_table(&r)];
            tabs.extend(row_tables(cols, &next_idx, &pubs));
            let g = |v: &[Fe]| {
                let mut acc = Acc::new(lambda);
                air.eval(&split(&v[1..], nc, nn), &mut acc);
                v[0] * acc.sum
            };
            if check {
                check_constraints(*air, cols, &next_idx, &pubs);
                check_degree(air.name(), nc + nn + pubs.len(), air.degree(), &|v: &[Fe]| {
                    let mut acc = Acc::new(lambda);
                    air.eval(&split(v, nc, nn), &mut acc);
                    acc.sum
                });
                for side in [Side::Write, Side::Read] {
                    let ld = air.leaf_degree(side);
                    if ld > 0 {
                        check_degree(air.name(), nc + nn + pubs.len(), ld, &|v: &[Fe]| {
                            air.leaf(&split(v, nc, nn), &bus, side)
                        });
                    }
                }
            }
            let t0 = std::time::Instant::now();
            let (zc, rho, finals) = sumcheck::prove(fs, tabs, air.degree() + 1, g);
            tm(&format!("{} zerocheck ({} cols, deg {})", air.name(), nc + nn + pubs.len(), air.degree()), t0);
            let c_ev = finals[1..1 + nc].to_vec();
            let n_ev = finals[1 + nc..1 + nc + nn].to_vec();
            absorb(fs, &c_ev);
            absorb(fs, &n_ev);
            push_openings(&mut openings, ti, &next_idx, &rho, &c_ev, &n_ev);
            let (zc_c, zc_n) = (c_ev, n_ev);

            // (2) bus leaves
            let mut buses = Vec::new();
            for side in [Side::Write, Side::Read] {
                let ld = air.leaf_degree(side);
                if ld == 0 {
                    continue;
                }
                let t0 = std::time::Instant::now();
                let base = row_tables(cols, &next_idx, &pubs);
                let len = 1usize << n;
                let leaves: Vec<Fe> = (0..len)
                    .into_par_iter()
                    .map(|x| {
                        let vals: Vec<Fe> = base.iter().map(|t| t[x]).collect();
                        air.leaf(&split(&vals, nc, nn), &bus, side)
                    })
                    .collect();
                let (product, rho_p, claim) = gkr::prove(fs, leaves);
                match side {
                    Side::Write => pw *= product.root,
                    Side::Read => pr *= product.root,
                }
                let mut tabs = vec![eq_table(&rho_p)];
                tabs.extend(base);
                let g = |v: &[Fe]| v[0] * air.leaf(&split(&v[1..], nc, nn), &bus, side);
                let (leaf_sc, rho_l, finals) = sumcheck::prove(fs, tabs, ld + 1, g);
                let _ = (claim, &rho_l);
                let _ = claim;
                let c_ev = finals[1..1 + nc].to_vec();
                let n_ev = finals[1 + nc..1 + nc + nn].to_vec();
                absorb(fs, &c_ev);
                absorb(fs, &n_ev);
                push_openings(&mut openings, ti, &next_idx, &rho_l, &c_ev, &n_ev);
                tm(&format!("{} bus {:?} (leaves+gkr+leaf sumcheck)", air.name(), side as u8), t0);
                buses.push(BusProof { side, product, leaf_sc, c: c_ev, n: n_ev });
            }
            tables_out.push(TableProof { zc, c: zc_c, n: zc_n, buses });
        }
        if check {
            assert_eq!(pw, pr, "multiset equality fails: witness is inconsistent");
        }

        let mu = challenge(fs);
        let t0 = std::time::Instant::now();
        let lc = build_linear_claim(&openings, &lay, poly_len, mu);
        tm(&format!("linear claim ({} openings)", openings.len()), t0);
        t_inner = t_cb.elapsed();
        Ok((vec![lc], ()))
    })
    .expect("ligerito prove");
    tm("total prove", t_all);
    if timing {
        eprintln!("  [timing] => ligerito (commit+open) = {:.2?}", t_all.elapsed() - t_inner);
    }
    Proof { log_size, pcs, tables: tables_out }
}

fn push_openings(
    openings: &mut Vec<Opening>,
    t: usize,
    next_idx: &[usize],
    rho: &[Fe],
    c_ev: &[Fe],
    n_ev: &[Fe],
) {
    for (col, &value) in c_ev.iter().enumerate() {
        openings.push(Opening { t, col, shifted: false, point: rho.to_vec(), value });
    }
    for (k, &value) in n_ev.iter().enumerate() {
        openings.push(Opening { t, col: next_idx[k], shifted: true, point: rho.to_vec(), value });
    }
}

/// Checks that `g` restricted to a random line has degree ≤ `deg` (declared degree is honest).
/// An under-declared degree makes honest proofs fail; this pinpoints it at prove time.
fn check_degree(name: &str, width: usize, deg: usize, g: &(dyn Fn(&[Fe]) -> Fe + Sync)) {
    let mut seed = 0x243f_6a88_85a3_08d3_1319_8a2e_0370_7344u128;
    let mut rnd = || {
        seed = seed.wrapping_mul(0x2545_f491_4f6c_dd1d_9e37_79b9_7f4a_7c15).wrapping_add(1);
        Fe(seed)
    };
    let p0: Vec<Fe> = (0..width).map(|_| rnd()).collect();
    let dir: Vec<Fe> = (0..width).map(|_| rnd()).collect();
    let at = |t: Fe| -> Fe {
        let v: Vec<Fe> = p0.iter().zip(&dir).map(|(&a, &d)| a + t * d).collect();
        g(&v)
    };
    let evals: Vec<Fe> = (0..=deg).map(|k| at(crate::field::point(k))).collect();
    let probe = Fe(0x9e37_79b9_7f4a_7c15_f39c_c060_5ced_c834);
    assert_eq!(
        crate::field::interpolate(&evals, probe),
        at(probe),
        "{name}: polynomial degree exceeds declared degree {deg}"
    );
}

fn check_constraints(air: &dyn Air, cols: &[Vec<Fe>], next_idx: &[usize], pubs: &[Vec<Fe>]) {
    let base = row_tables(cols, next_idx, pubs);
    let nc = cols.len();
    let nn = next_idx.len();
    let len = base.first().map(|t| t.len()).unwrap_or(0);
    let lambda = Fe(0x1234_5678_9abc_def0_0fed_cba9_8765_4321);
    for x in 0..len {
        let vals: Vec<Fe> = base.iter().map(|t| t[x]).collect();
        let mut acc = Acc::new(lambda);
        air.eval(&split(&vals, nc, nn), &mut acc);
        if !acc.sum.is_zero() {
            // Locate the failing constraint index by probing with λ = 0 on prefixes.
            let mut probe = Acc::recording();
            air.eval(&split(&vals, nc, nn), &mut probe);
            panic!("{}: constraint #{:?} violated at row {x}", air.name(), probe.first_nonzero());
        }
    }
}

/// Verify. Returns `true` iff the proof is valid for this statement.
pub fn verify(header: &[u8], airs: &[&dyn Air], publics: PublicProducts, proof: &Proof) -> bool {
    let lay = layout(airs);
    let log_size = select_log_size(lay.total.max(1));
    if proof.log_size != log_size || proof.tables.len() != airs.len() {
        return false;
    }
    let poly_len = 1usize << log_size;
    let mut fs = FiatShamir::new_blake3();
    absorb_header(&mut fs, header, airs);
    let vcfg = verifier_config(log_size);

    let res = verify_with_post_commit_linear_claims::<T, B128, _, _>(
        &vcfg,
        &proof.pcs,
        fs,
        |fs, _root| {
            let beta = challenge(fs);
            let gamma = challenge(fs);
            let bus = Bus::new(gamma, beta, BUS_WIDTH);
            let mut openings: Vec<Opening> = Vec::new();
            let (mut pw, mut pr) = publics(&bus);

            for (ti, air) in airs.iter().enumerate() {
                let tp = &proof.tables[ti];
                let n = air.log_rows();
                let nc = air.n_committed();
                let next_idx = air.next_cols();
                let nn = next_idx.len();
                let pubs = air.public_cols();
                if tp.c.len() != nc || tp.n.len() != nn {
                    return None;
                }

                fs.absorb_bytes(b"zkvm-table", air.name().as_bytes());
                let lambda = challenge(fs);
                let r = challenges(fs, n);
                let (rho, fin) = sumcheck::verify(fs, n, air.degree() + 1, Fe::ZERO, &tp.zc)?;
                let p_ev: Vec<Fe> = pubs.iter().map(|p| mle(p, &rho)).collect();
                let mut acc = Acc::new(lambda);
                air.eval(&Row { c: &tp.c, n: &tp.n, p: &p_ev }, &mut acc);
                if eq_eval(&r, &rho) * acc.sum != fin {
                    return None;
                }
                absorb(fs, &tp.c);
                absorb(fs, &tp.n);
                push_openings(&mut openings, ti, &next_idx, &rho, &tp.c, &tp.n);

                let expected_sides: Vec<Side> = [Side::Write, Side::Read]
                    .into_iter()
                    .filter(|&s| air.leaf_degree(s) > 0)
                    .collect();
                if tp.buses.len() != expected_sides.len() {
                    return None;
                }
                for (bp, &side) in tp.buses.iter().zip(&expected_sides) {
                    if bp.side != side || bp.c.len() != nc || bp.n.len() != nn {
                        return None;
                    }
                    let (rho_p, claim) = gkr::verify(fs, n, &bp.product)?;
                    match side {
                        Side::Write => pw *= bp.product.root,
                        Side::Read => pr *= bp.product.root,
                    }
                    let ld = air.leaf_degree(side);
                    let (rho_l, fin) = sumcheck::verify(fs, n, ld + 1, claim, &bp.leaf_sc)?;
                    let p_ev: Vec<Fe> = pubs.iter().map(|p| mle(p, &rho_l)).collect();
                    let leaf = air.leaf(&Row { c: &bp.c, n: &bp.n, p: &p_ev }, &bus, side);
                    if eq_eval(&rho_p, &rho_l) * leaf != fin {
                        return None;
                    }
                    absorb(fs, &bp.c);
                    absorb(fs, &bp.n);
                    push_openings(&mut openings, ti, &next_idx, &rho_l, &bp.c, &bp.n);
                }
            }
            if pw != pr {
                return None;
            }
            let mu = challenge(fs);
            Some(vec![build_linear_claim(&openings, &lay, poly_len, mu)])
        },
    );
    matches!(res, Ok(true))
}
