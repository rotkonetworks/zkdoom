//! GKR grand-product argument: proves `root = Π_x leaves[x]` and reduces it to a single
//! claim `leaves~(ρ) = v` on the multilinear extension of the leaf vector.
//!
//! Layers: `L_n = leaves`, `L_k[y] = L_{k+1}[2y] · L_{k+1}[2y+1]`, `L_0[0] = root`.
//! A claim `L_k~(r) = c` becomes, by sumcheck over `y`,
//! `c = Σ_y eq(r,y)·L_{k+1}~(0,y)·L_{k+1}~(1,y)`; the prover reveals
//! `a = L_{k+1}~(0,s)`, `b = L_{k+1}~(1,s)` and the claim moves to
//! `L_{k+1}~(τ, s) = a + τ·(a + b)` for a fresh challenge `τ`.

use ligerito::{FiatShamir, Transcript};

use crate::field::{Fe, eq_eval, eq_table};
use crate::sumcheck::{self, SumcheckProof, absorb, challenge};

#[derive(Clone, Debug, Default)]
pub struct ProductProof {
    pub root: Fe,
    /// One entry per layer transition `k -> k+1` (`k = 0..n`).
    pub layers: Vec<(SumcheckProof, Fe, Fe)>,
}

/// Returns the proof plus the final claim `(ρ, leaves~(ρ))`.
pub fn prove(fs: &mut FiatShamir, leaves: Vec<Fe>) -> (ProductProof, Vec<Fe>, Fe) {
    let n = leaves.len().trailing_zeros() as usize;
    assert_eq!(leaves.len(), 1 << n);
    let mut layers_v: Vec<Vec<Fe>> = vec![leaves];
    while layers_v.last().unwrap().len() > 1 {
        let prev = layers_v.last().unwrap();
        let next: Vec<Fe> = prev.chunks(2).map(|c| c[0] * c[1]).collect();
        layers_v.push(next);
    }
    layers_v.reverse(); // layers_v[k] has length 2^k
    let root = layers_v[0][0];
    fs.absorb_bytes(b"zkvm-gkr", &[n as u8]);
    absorb(fs, &[root]);

    let mut proof = ProductProof { root, layers: Vec::with_capacity(n) };
    let mut r: Vec<Fe> = Vec::new();
    let mut claim = root;
    for k in 0..n {
        let child = &layers_v[k + 1];
        let even: Vec<Fe> = child.iter().step_by(2).copied().collect();
        let odd: Vec<Fe> = child.iter().skip(1).step_by(2).copied().collect();
        let (sc, s, a, b) = if k == 0 {
            (SumcheckProof::default(), Vec::new(), even[0], odd[0])
        } else {
            let tables = vec![eq_table(&r), even, odd];
            let (sc, s, finals) = sumcheck::prove(fs, tables, 3, |v| v[0] * v[1] * v[2]);
            (sc, s, finals[1], finals[2])
        };
        absorb(fs, &[a, b]);
        let tau = challenge(fs);
        claim = a + tau * (a + b);
        r = std::iter::once(tau).chain(s).collect();
        proof.layers.push((sc, a, b));
    }
    (proof, r, claim)
}

/// Verifies the layer chain for `n`-variable leaves. Returns `(ρ, claimed leaves~(ρ))`.
pub fn verify(fs: &mut FiatShamir, n: usize, proof: &ProductProof) -> Option<(Vec<Fe>, Fe)> {
    if proof.layers.len() != n {
        return None;
    }
    fs.absorb_bytes(b"zkvm-gkr", &[n as u8]);
    absorb(fs, &[proof.root]);
    let mut r: Vec<Fe> = Vec::new();
    let mut claim = proof.root;
    for (k, (sc, a, b)) in proof.layers.iter().enumerate() {
        let s = if k == 0 {
            if *a * *b != claim {
                return None;
            }
            Vec::new()
        } else {
            let (s, fin) = sumcheck::verify(fs, k, 3, claim, sc)?;
            if eq_eval(&r, &s) * *a * *b != fin {
                return None;
            }
            s
        };
        absorb(fs, &[*a, *b]);
        let tau = challenge(fs);
        claim = *a + tau * (*a + *b);
        r = std::iter::once(tau).chain(s).collect();
    }
    Some((r, claim))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::mle;

    #[test]
    fn product_roundtrip_and_binding() {
        for n in [0usize, 1, 2, 5] {
            let leaves: Vec<Fe> = (0..1u128 << n).map(|i| Fe(i * 31 + 5)).collect();
            let expect = leaves.iter().fold(Fe::ONE, |a, &b| a * b);
            let mut pf = FiatShamir::new_blake3();
            let (proof, rho, val) = prove(&mut pf, leaves.clone());
            assert_eq!(proof.root, expect);
            assert_eq!(val, mle(&leaves, &rho));

            let mut vf = FiatShamir::new_blake3();
            let (rv, cv) = verify(&mut vf, n, &proof).expect("verify");
            assert_eq!((rv, cv), (rho.clone(), val));

            // Lying about the root must fail, or move the claim off the true leaves.
            let mut bad = proof.clone();
            bad.root += Fe::ONE;
            let mut vf = FiatShamir::new_blake3();
            match verify(&mut vf, n, &bad) {
                None => {}
                Some((rv, cv)) => assert_ne!(cv, mle(&leaves, &rv)),
            }
        }
    }
}
