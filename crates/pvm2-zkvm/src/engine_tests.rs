//! Engine-level soundness tests on toy tables.

use ligerito::{
    FiatShamir, LinearClaim, Transcript, prove_with_post_commit_linear_claims,
    prover_config_for_log_size, verifier_config_for_log_size,
    verify_with_post_commit_linear_claims,
};

use crate::engine::{self, Acc, Air, Bus, Row, Side};
use crate::field::{B128, Fe, T, eq_table, mle};

/// Ligerito must bind a dense multilinear-evaluation claim at a post-commit point.
#[test]
fn ligerito_binds_dense_mle_claims() {
    let log = 20u32;
    let len = 1usize << log;
    let poly: Vec<T> = (0..len).map(|i| T::from((i as u32).wrapping_mul(2654435761))).collect();
    let pl: Vec<Fe> = poly.iter().map(|&t| Fe::lift(t)).collect();
    let cfg = prover_config_for_log_size::<T, B128>(log);
    let vcfg = verifier_config_for_log_size(log);

    for lie in [false, true] {
        let mut claimed = Fe::ZERO;
        let (proof, ()) = prove_with_post_commit_linear_claims(
            &cfg,
            &poly,
            FiatShamir::new_blake3(),
            |fs, _| {
                let p: Vec<Fe> = (0..log).map(|_| Fe::from_b(fs.get_challenge())).collect();
                let e = eq_table(&p);
                let mut v = mle(&pl, &p);
                if lie {
                    v += Fe::ONE;
                }
                claimed = v;
                let weights = e.iter().enumerate().map(|(i, w)| (i, w.b())).collect();
                Ok((vec![LinearClaim { weights, value: v.b() }], ()))
            },
        )
        .unwrap();
        let ok = verify_with_post_commit_linear_claims::<T, B128, _, _>(
            &vcfg,
            &proof,
            FiatShamir::new_blake3(),
            |fs, _| {
                let p: Vec<Fe> = (0..log).map(|_| Fe::from_b(fs.get_challenge())).collect();
                let e = eq_table(&p);
                let weights = e.iter().enumerate().map(|(i, w)| (i, w.b())).collect();
                Some(vec![LinearClaim { weights, value: claimed.b() }])
            },
        );
        assert_eq!(matches!(ok, Ok(true)), !lie, "lie={lie}");
    }
}

/// Toy statement: table A has rows (a, b, c) with `c = a·b` on active rows and
/// `a[x+1] = c[x]` chaining; it writes `(tag, c)` to the bus. Table B reads the same
/// tuples. Public: the first `a` value.
struct TabA {
    n: usize,
    active: usize,
    a0: u32,
}
impl Air for TabA {
    fn name(&self) -> &'static str {
        "toyA"
    }
    fn log_rows(&self) -> usize {
        self.n
    }
    fn n_committed(&self) -> usize {
        3
    }
    fn next_cols(&self) -> Vec<usize> {
        vec![0]
    }
    fn public_cols(&self) -> Vec<Vec<Fe>> {
        let len = 1 << self.n;
        let act = (0..len).map(|x| Fe::bit(x < self.active)).collect();
        let act_nl = (0..len).map(|x| Fe::bit(x + 1 < self.active)).collect();
        let first = (0..len).map(|x| Fe::bit(x == 0)).collect();
        vec![act, act_nl, first]
    }
    fn degree(&self) -> usize {
        3
    }
    fn eval(&self, r: &Row, acc: &mut Acc) {
        let (a, b, c) = (r.c[0], r.c[1], r.c[2]);
        let (act, act_nl, first) = (r.p[0], r.p[1], r.p[2]);
        acc.push(act * (a * b + c));
        acc.push(act_nl * (r.n[0] + c));
        acc.push(first * (a + Fe::t32(self.a0)));
    }
    fn leaf_degree(&self, side: Side) -> usize {
        if side == Side::Write { 2 } else { 0 }
    }
    fn leaf(&self, r: &Row, bus: &Bus, _side: Side) -> Fe {
        bus.gated(r.p[0], &[Fe(7), r.c[2]])
    }
}

struct TabB {
    n: usize,
}
impl Air for TabB {
    fn name(&self) -> &'static str {
        "toyB"
    }
    fn log_rows(&self) -> usize {
        self.n
    }
    fn n_committed(&self) -> usize {
        2 // value, mult
    }
    fn degree(&self) -> usize {
        2
    }
    fn eval(&self, r: &Row, acc: &mut Acc) {
        acc.push(r.c[1] * r.c[1].not()); // mult boolean
    }
    fn leaf_degree(&self, side: Side) -> usize {
        if side == Side::Read { 2 } else { 0 }
    }
    fn leaf(&self, r: &Row, bus: &Bus, _side: Side) -> Fe {
        bus.gated(r.c[1], &[Fe(7), r.c[0]])
    }
}

fn toy_witness(n: usize, active: usize, a0: u32) -> Vec<Vec<Vec<u32>>> {
    let len = 1 << n;
    let mul = |x: u32, y: u32| T::from(x).mul_raw(T::from(y));
    let mut a = vec![0u32; len];
    let mut b = vec![0u32; len];
    let mut c = vec![0u32; len];
    let mut cur = a0;
    for x in 0..active {
        a[x] = cur;
        b[x] = (x as u32) * 0x9e37 + 3;
        c[x] = mul(a[x], b[x]);
        cur = c[x];
    }
    let mut bv = vec![0u32; len];
    let mut bm = vec![0u32; len];
    for x in 0..active {
        bv[x] = c[x];
        bm[x] = 1;
    }
    vec![vec![a, b, c], vec![bv, bm]]
}

trait MulRaw {
    fn mul_raw(self, o: Self) -> u32;
}
impl MulRaw for T {
    fn mul_raw(self, o: T) -> u32 {
        use ligerito_binary_fields::BinaryFieldElement;
        self.mul(&o).poly().value()
    }
}

#[test]
fn toy_engine_complete_and_sound() {
    let (n, active, a0) = (6usize, 50usize, 0x1234u32);
    let a = TabA { n, active, a0 };
    let b = TabB { n };
    let airs: [&dyn Air; 2] = [&a, &b];
    let none = |_: &Bus| (Fe::ONE, Fe::ONE);
    let w = toy_witness(n, active, a0);
    let proof = engine::prove(b"toy", &airs, &w, &none);
    assert!(engine::verify(b"toy", &airs, &none, &proof));
    assert!(!engine::verify(b"toy-other-statement", &airs, &none, &proof));

    // Flip every single committed cell on interesting rows: each must be rejected,
    // except cells the statement genuinely does not constrain.
    let mut rejected = 0;
    let mut accepted = Vec::new();
    for t in 0..2 {
        for col in 0..w[t].len() {
            for x in [0usize, 1, 17, 48, 49, 50, 63] {
                let mut bad = w.clone();
                bad[t][col][x] ^= 1;
                let p = engine::prove_unchecked(b"toy", &airs, &bad, &none);
                if engine::verify(b"toy", &airs, &none, &p) {
                    accepted.push((t, col, x));
                } else {
                    rejected += 1;
                }
            }
        }
    }
    // Rows >= active in table A are unconstrained padding; b on the last active row is free
    // only through c... (c is bound by the bus). Table B padding rows (mult = 0) may hold any value.
    for &(t, col, x) in &accepted {
        let free = (t == 0 && x >= active) || (t == 1 && col == 0 && x >= active);
        assert!(free, "forgery accepted: table {t} col {col} row {x}");
    }
    assert!(rejected > 20);
}
