//! Field helpers. Committed values live in `T = GF(2^32)`; every protocol computation
//! (challenges, sumchecks, products) happens in `Fe = GF(2^128)` via the field embedding
//! `T -> Fe` (a ring homomorphism, checked in tests).

use core::ops::{Add, AddAssign, Mul, MulAssign, Sub};

use ligerito_binary_fields::{BinaryElem32, BinaryElem128, BinaryFieldElement};

pub type T = BinaryElem32;
pub type B128 = BinaryElem128;

/// Ergonomic wrapper around `GF(2^128)` with operator overloads. Characteristic 2:
/// `a + b == a - b` (XOR of coefficients).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Fe(pub u128);

impl Fe {
    pub const ZERO: Fe = Fe(0);
    pub const ONE: Fe = Fe(1);

    #[inline]
    pub fn b(self) -> B128 {
        B128::from_value(self.0)
    }
    #[inline]
    pub fn from_b(b: B128) -> Self {
        Fe(b.poly().value())
    }
    /// Embed a `GF(2^32)` element.
    #[inline]
    pub fn lift(t: T) -> Self {
        Fe::from_b(B128::from(t))
    }
    /// Embed the `GF(2^32)` element whose bit pattern is `v` (a "packed 32-bit limb").
    #[inline]
    pub fn t32(v: u32) -> Self {
        Self::lift(T::from(v))
    }
    #[inline]
    pub fn bit(b: bool) -> Self {
        if b { Fe::ONE } else { Fe::ZERO }
    }
    #[inline]
    pub fn inv(self) -> Self {
        Fe::from_b(self.b().inv())
    }
    #[inline]
    pub fn is_zero(self) -> bool {
        self.0 == 0
    }
    /// `1 + self` (logical NOT for a boolean value).
    #[inline]
    pub fn not(self) -> Self {
        Fe(self.0 ^ 1)
    }
}

impl Add for Fe {
    type Output = Fe;
    #[inline]
    fn add(self, o: Fe) -> Fe {
        Fe(self.0 ^ o.0)
    }
}
impl Sub for Fe {
    type Output = Fe;
    #[inline]
    fn sub(self, o: Fe) -> Fe {
        Fe(self.0 ^ o.0)
    }
}
impl AddAssign for Fe {
    #[inline]
    fn add_assign(&mut self, o: Fe) {
        self.0 ^= o.0;
    }
}
impl Mul for Fe {
    type Output = Fe;
    #[inline]
    fn mul(self, o: Fe) -> Fe {
        Fe::from_b(self.b().mul(&o.b()))
    }
}
impl MulAssign for Fe {
    #[inline]
    fn mul_assign(&mut self, o: Fe) {
        *self = *self * o;
    }
}
impl core::iter::Sum for Fe {
    fn sum<I: Iterator<Item = Fe>>(iter: I) -> Fe {
        iter.fold(Fe::ZERO, |a, b| a + b)
    }
}

/// `E[i] = lift(1 << i)`: packing basis for a 32-bit limb, `pack(bits) = Σ b_i·E[i]`.
pub fn ebasis() -> &'static [Fe; 32] {
    use std::sync::OnceLock;
    static E: OnceLock<[Fe; 32]> = OnceLock::new();
    E.get_or_init(|| core::array::from_fn(|i| Fe::t32(1u32 << i)))
}

/// Pack up to 32 bit-values (each a field element expected to be 0/1) into a limb.
#[inline]
pub fn pack(bits: &[Fe]) -> Fe {
    let e = ebasis();
    let mut acc = Fe::ZERO;
    for (i, &b) in bits.iter().enumerate() {
        acc += b * e[i];
    }
    acc
}

/// `eq(r, x) = Π_i (x_i ? r_i : 1 + r_i)` with `r_i` bound to bit `i` (LSB first) of `x`.
pub fn eq_table(r: &[Fe]) -> Vec<Fe> {
    let mut t = vec![Fe::ONE];
    for &ri in r {
        let mut nt = vec![Fe::ZERO; t.len() * 2];
        // new index = old | (bit << level); level = current len's log
        let half = t.len();
        for (i, &v) in t.iter().enumerate() {
            let hi = v * ri;
            nt[i] = v + hi; // v * (1 + ri)
            nt[i + half] = hi;
        }
        t = nt;
    }
    // At step j the new bit is bit j, bound to r[j] (LSB first).
    t
}

/// `eq(a, b)` for two points.
pub fn eq_eval(a: &[Fe], b: &[Fe]) -> Fe {
    assert_eq!(a.len(), b.len());
    let mut acc = Fe::ONE;
    for (&x, &y) in a.iter().zip(b) {
        acc *= x * y + (Fe::ONE + x) * (Fe::ONE + y);
    }
    acc
}

/// Fold the lowest variable: `v'[i] = v[2i] + r·(v[2i+1] + v[2i])`.
pub fn fold(v: &[Fe], r: Fe) -> Vec<Fe> {
    v.chunks(2).map(|c| c[0] + r * (c[1] + c[0])).collect()
}

/// Multilinear extension of `v` (length `2^n`) evaluated at `p` (length `n`, LSB first).
pub fn mle(v: &[Fe], p: &[Fe]) -> Fe {
    assert_eq!(v.len(), 1usize << p.len());
    let mut cur = v.to_vec();
    for &r in p {
        cur = fold(&cur, r);
    }
    cur[0]
}

/// Shifted view `next[x] = v[x+1]` (and `0` past the end).
pub fn shift(v: &[Fe]) -> Vec<Fe> {
    let mut out = Vec::with_capacity(v.len());
    out.extend_from_slice(&v[1..]);
    out.push(Fe::ZERO);
    out
}

/// Evaluation points `0, 1, 2, …, d` (as field elements; distinct polynomials).
#[inline]
pub fn point(k: usize) -> Fe {
    Fe(k as u128)
}

/// Lagrange-interpolate the polynomial through `(point(k), evals[k])` and evaluate at `r`.
pub fn interpolate(evals: &[Fe], r: Fe) -> Fe {
    let m = evals.len();
    let mut acc = Fe::ZERO;
    for k in 0..m {
        let mut num = Fe::ONE;
        let mut den = Fe::ONE;
        for j in 0..m {
            if j != k {
                num *= r + point(j);
                den *= point(k) + point(j);
            }
        }
        acc += evals[k] * num * den.inv();
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lift_is_ring_homomorphism() {
        let xs = [0u32, 1, 2, 3, 0xdead_beef, 0x8000_0001, 0xffff_ffff, 12345];
        for &a in &xs {
            for &b in &xs {
                let ta = T::from(a);
                let tb = T::from(b);
                assert_eq!(Fe::lift(ta.mul(&tb)), Fe::lift(ta) * Fe::lift(tb));
                assert_eq!(Fe::lift(ta.add(&tb)), Fe::lift(ta) + Fe::lift(tb));
            }
        }
        assert_eq!(Fe::t32(1), Fe::ONE);
    }

    #[test]
    fn pack_matches_lift() {
        for v in [0u32, 1, 0xabcd_1234, 0xffff_ffff] {
            let bits: Vec<Fe> = (0..32).map(|i| Fe::bit((v >> i) & 1 == 1)).collect();
            assert_eq!(pack(&bits), Fe::t32(v));
        }
    }

    #[test]
    fn eq_table_and_mle_agree() {
        let r = [Fe(3), Fe(0x1234), Fe(99)];
        let t = eq_table(&r);
        for x in 0..8usize {
            let xb: Vec<Fe> = (0..3).map(|i| Fe::bit((x >> i) & 1 == 1)).collect();
            assert_eq!(t[x], eq_eval(&r, &xb));
        }
        let v: Vec<Fe> = (0..8).map(|i| Fe(i * 7 + 1)).collect();
        let direct: Fe = (0..8).map(|x| t[x] * v[x]).sum();
        assert_eq!(direct, mle(&v, &r));
    }

    #[test]
    fn interpolation_roundtrip() {
        // p(X) = 5 + 7X + 11X^2 + 13X^3
        let p = |x: Fe| Fe(5) + Fe(7) * x + Fe(11) * x * x + Fe(13) * x * x * x;
        let evals: Vec<Fe> = (0..4).map(|k| p(point(k))).collect();
        let r = Fe(0xdead_beef_cafe);
        assert_eq!(interpolate(&evals, r), p(r));
    }
}
