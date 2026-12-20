//! Generic sumcheck over `GF(2^128)`: proves `Σ_{x∈{0,1}^n} g(v_0(x), …, v_{m-1}(x)) = claim`
//! for multilinear `v_j` and a combiner `g` of total degree `≤ degree`.
//!
//! Each round the prover sends `g_round(0..=degree)`; the verifier checks
//! `g_round(0) + g_round(1) == claim`, absorbs, samples `r`, and continues with
//! `g_round(r)`. After `n` rounds the verifier is left with a claim on
//! `g(v_0(ρ), …, v_{m-1}(ρ))` that the caller must discharge.

use ligerito::{FiatShamir, Transcript};
use rayon::prelude::*;

use crate::field::{Fe, interpolate, point};

#[derive(Clone, Debug, Default)]
pub struct SumcheckProof {
    pub rounds: Vec<Vec<Fe>>,
}

pub fn absorb(fs: &mut FiatShamir, xs: &[Fe]) {
    for &x in xs {
        fs.absorb_elem(x.b());
    }
}

pub fn challenge(fs: &mut FiatShamir) -> Fe {
    Fe::from_b(fs.get_challenge())
}

pub fn challenges(fs: &mut FiatShamir, n: usize) -> Vec<Fe> {
    (0..n).map(|_| challenge(fs)).collect()
}

/// Prover. Consumes the tables (each of length `2^n`). Returns the proof, the random point
/// `ρ` (LSB first) and the final value of every table at `ρ`.
pub fn prove<G>(
    fs: &mut FiatShamir,
    mut tables: Vec<Vec<Fe>>,
    degree: usize,
    g: G,
) -> (SumcheckProof, Vec<Fe>, Vec<Fe>)
where
    G: Fn(&[Fe]) -> Fe + Sync,
{
    let m = tables.len();
    let len = tables[0].len();
    assert!(len.is_power_of_two());
    assert!(tables.iter().all(|t| t.len() == len));
    let n = len.trailing_zeros() as usize;
    fs.absorb_bytes(b"zkvm-sc", &[(n as u8), (degree as u8)]);

    let mut proof = SumcheckProof::default();
    let mut rho = Vec::with_capacity(n);
    for _ in 0..n {
        let half = tables[0].len() / 2;
        let evals = (0..half)
            .into_par_iter()
            .fold(
                || (vec![Fe::ZERO; degree + 1], vec![Fe::ZERO; m]),
                |(mut acc, mut buf), i| {
                    for k in 0..=degree {
                        let t = point(k);
                        for j in 0..m {
                            let lo = tables[j][2 * i];
                            let hi = tables[j][2 * i + 1];
                            buf[j] = lo + t * (hi + lo);
                        }
                        acc[k] += g(&buf);
                    }
                    (acc, buf)
                },
            )
            .map(|(acc, _)| acc)
            .reduce(
                || vec![Fe::ZERO; degree + 1],
                |mut a, b| {
                    for k in 0..=degree {
                        a[k] += b[k];
                    }
                    a
                },
            );
        absorb(fs, &evals);
        let r = challenge(fs);
        proof.rounds.push(evals);
        rho.push(r);
        tables = tables
            .into_par_iter()
            .map(|t| crate::field::fold(&t, r))
            .collect();
    }
    let finals: Vec<Fe> = tables.iter().map(|t| t[0]).collect();
    (proof, rho, finals)
}

/// Verifier. Returns `(ρ, claim_at_ρ)` or `None` if any round is inconsistent.
pub fn verify(
    fs: &mut FiatShamir,
    n: usize,
    degree: usize,
    mut claim: Fe,
    proof: &SumcheckProof,
) -> Option<(Vec<Fe>, Fe)> {
    if proof.rounds.len() != n || proof.rounds.iter().any(|r| r.len() != degree + 1) {
        return None;
    }
    fs.absorb_bytes(b"zkvm-sc", &[(n as u8), (degree as u8)]);
    let mut rho = Vec::with_capacity(n);
    for evals in &proof.rounds {
        if evals[0] + evals[1] != claim {
            return None;
        }
        absorb(fs, evals);
        let r = challenge(fs);
        claim = interpolate(evals, r);
        rho.push(r);
    }
    Some((rho, claim))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{eq_eval, eq_table, mle};

    fn fs() -> FiatShamir {
        FiatShamir::new_blake3()
    }

    #[test]
    fn zerocheck_accepts_valid_rejects_invalid() {
        // Constraint: c = a * b on every row.
        let n = 5;
        let len = 1 << n;
        let a: Vec<Fe> = (0..len).map(|i| Fe(i as u128 * 3 + 1)).collect();
        let b: Vec<Fe> = (0..len).map(|i| Fe(i as u128 * 5 + 7)).collect();
        let mut c: Vec<Fe> = a.iter().zip(&b).map(|(&x, &y)| x * y).collect();

        for corrupt in [false, true] {
            if corrupt {
                c[13] += Fe::ONE;
            }
            let mut pf = fs();
            let r: Vec<Fe> = challenges(&mut pf, n);
            let tables = vec![eq_table(&r), a.clone(), b.clone(), c.clone()];
            let g = |v: &[Fe]| v[0] * (v[1] * v[2] + v[3]);
            let (proof, rho, finals) = prove(&mut pf, tables, 3, g);

            let mut vf = fs();
            let rv = challenges(&mut vf, n);
            let ok = match verify(&mut vf, n, 3, Fe::ZERO, &proof) {
                None => false,
                Some((rho_v, claim)) => {
                    assert_eq!(rho, rho_v);
                    assert_eq!(finals[1], mle(&a, &rho));
                    // Discharge with the true multilinear evaluations.
                    eq_eval(&rv, &rho_v)
                        * (mle(&a, &rho_v) * mle(&b, &rho_v) + mle(&c, &rho_v))
                        == claim
                }
            };
            assert_eq!(ok, !corrupt, "corrupt={corrupt}");
        }
    }
}
