//! Quotients of numbers given as limbs from the lowest up. No instruction of the processor for division is used: a limb of
//! the quotient comes from a product with a reciprocal that is worked out once (Möller and Granlund, "Improved division by
//! invariant integers", 2011).

/// What a divisor of one limb is prepared to: d 2^s with its top bit set, and floor((B^2 - 1) / d 2^s) - B.
#[derive(Clone, Copy)]
pub(crate) struct Small {
    d: u64,
    v: u64,
    s: u32,
}
impl Small {
    pub(crate) fn new(d: u64) -> Small {
        let s = d.leading_zeros();
        let d = d << s;
        Small { d, v: (u128::MAX / d as u128) as u64, s }
    }
    /// Quotient and remainder of high B + low, where high < d.
    #[inline(always)]
    fn step(self, high: u64, low: u64) -> (u64, u64) {
        let q = (self.v as u128 * high as u128).wrapping_add((high as u128) << 64 | low as u128);
        let (mut q1, q0) = (((q >> 64) as u64).wrapping_add(1), q as u64);
        let mut r = low.wrapping_sub(q1.wrapping_mul(self.d));
        if r > q0 {
            q1 = q1.wrapping_sub(1);
            r = r.wrapping_add(self.d);
        }
        if r >= self.d {
            q1 = q1.wrapping_add(1);
            r -= self.d;
        }
        (q1, r)
    }
    /// Puts the quotient in place of `a` and gives the remainder.
    pub(crate) fn divide(self, a: &mut [u64]) -> u64 {
        let mut r = 0;
        if self.s == 0 {
            for x in a.iter_mut().rev() {
                (*x, r) = self.step(r, *x);
            }
            return r;
        }
        let Some(top) = a.last() else { return 0 };
        r = top >> (64 - self.s);
        for i in (0..a.len()).rev() {
            let below = if i > 0 { a[i - 1] >> (64 - self.s) } else { 0 };
            (a[i], r) = self.step(r, a[i] << self.s | below);
        }
        r >> self.s
    }
}
/// The school's way (Knuth's Algorithm D). The top bit of `v` is set and `u` has a spare limb. Leaves the remainder in `u`.
pub(crate) fn school(q: &mut [u64], u: &mut [u64], v: &[u64]) {
    let n = v.len();
    let (v1, v2) = (v[n - 1], v[n - 2]);
    let first = Small::new(v1);
    for j in (0..u.len() - n).rev() {
        let (u0, u1, u2) = (u[j + n], u[j + n - 1], u[j + n - 2]);
        // From the first limbs: never too small, and with the second limb of v at most one too large
        let (mut qh, mut rh) = if u0 >= v1 { (u64::MAX, u1.checked_add(v1)) } else { let (q, r) = first.step(u0, u1); (q, Some(r)) };
        while let Some(r) = rh.filter(|r| qh as u128 * v2 as u128 > (*r as u128) << 64 | u2 as u128) {
            qh -= 1;
            rh = r.checked_add(v1);
        }
        let row = &mut u[j..j + n];
        let mut over = 0u64;
        for (u, &v) in row.iter_mut().zip(v) {
            let p = qh as u128 * v as u128 + over as u128;
            let (d, b) = u.overflowing_sub(p as u64);
            *u = d;
            over = (p >> 64) as u64 + b as u64;
        }
        if u0 < over {
            qh -= 1;
            let mut c = false;
            for (u, &v) in row.iter_mut().zip(v) {
                let (s, c1) = u.overflowing_add(v);
                let (s, c2) = s.overflowing_add(c as u64);
                (*u, c) = (s, c1 | c2);
            }
        }
        u[j + n] = 0;
        q[j] = qh;
    }
}
