//! Real number fields Q(theta) with theta a real algebraic number, polynomials over them, and
//! their real roots. A root of h in K[y] is located among the real roots of the norm
//! N(y) = res_t(m(t), h(t, y)) by the exact signs of h at the ends of each isolating interval
//! (Loos 1982; Trager 1976 for the primitive element). Coprimality is first tried modulo a
//! prime where m has a root, which settles most cases without any gcd over K.
use crate::budget::{spend, unsupported, Res};
use quod_poly::modp::{big_prime, Fp};
use crate::isolate::{real_roots_sqf, Iso};
use crate::ralg::{identify, iv_add, iv_mul, Iv, RealAlg};
use crate::zpoly::{resultant_xz, ZPoly};
use quod_num::{Int, Rat};
use quod_poly::Poly;
use std::cell::OnceCell;
use std::rc::Rc;

pub type El = Vec<Rat>;
pub type KPoly = Vec<El>;

fn trim(a: &mut El) {
    while a.last().is_some_and(|c| c.is_zero()) {
        a.pop();
    }
}
fn ktrim(a: &mut KPoly) {
    while a.last().is_some_and(|c| c.is_empty()) {
        a.pop();
    }
}

/// Q(theta), theta a root of the irreducible integer polynomial m.
#[derive(Debug)]
pub struct Field {
    pub m: ZPoly,
    pub theta: RealAlg,
    mr: Vec<Rat>,
    /// Primes p with a simple root of m modulo p (found on first use).
    spots: OnceCell<Vec<(Fp, u64)>>,
}
impl Field {
    pub fn rationals() -> Rc<Field> {
        Rc::new(Field { m: ZPoly::from_i64(&[0, 1]), theta: RealAlg::int(0), mr: vec![Rat::zero(), Rat::one()], spots: OnceCell::new() })
    }
    pub fn new(theta: RealAlg) -> Rc<Field> {
        let m = theta.minpoly();
        let mr = m.to_rats();
        Rc::new(Field { m, theta, mr, spots: OnceCell::new() })
    }
    fn spots(&self) -> &[(Fp, u64)] {
        self.spots.get_or_init(|| {
            let mut out = vec![];
            for i in 0..24 {
                let f = big_prime(i);
                let mp = self.m.modp(&f);
                if mp.len() != self.m.0.len() || f.gcd(&mp, &f.deriv(&mp)).len() > 1 {
                    continue;
                }
                let Some((g, _)) = f.distinct_degree(&f.monic(&mp)).into_iter().flatten().find(|(g, d)| *d == 1 && g.len() > 1) else { continue };
                let mut lin = vec![];
                let _ = f.equal_degree(&g, 1, &mut lin);
                if let Some(l) = lin.first().filter(|l| l.len() == 2) {
                    let l = f.monic(l);
                    out.push((f, f.sub(0, l[0])));
                }
                if out.len() == 2 {
                    break;
                }
            }
            out
        })
    }
    pub fn deg(&self) -> usize {
        self.m.deg()
    }
    pub fn c(&self, r: Rat) -> El {
        let mut v = vec![r];
        trim(&mut v);
        v
    }
    /// The generator itself.
    pub fn gen(&self) -> El {
        if self.deg() == 1 {
            return self.c(self.theta.as_rat().cloned().unwrap_or_else(Rat::zero));
        }
        vec![Rat::zero(), Rat::one()]
    }
    fn reduce(&self, mut a: El) -> El {
        let d = self.deg();
        let lc = self.mr[d].clone();
        while a.len() > d {
            let k = a.len() - 1;
            let c = &a[k] / &lc;
            for i in 0..=d {
                let t = &a[k - d + i] - &(&c * &self.mr[i]);
                a[k - d + i] = t;
            }
            trim(&mut a);
        }
        trim(&mut a);
        a
    }
    pub fn add(&self, a: &El, b: &El) -> El {
        let mut r: El = (0..a.len().max(b.len())).map(|i| &a.get(i).cloned().unwrap_or_else(Rat::zero) + &b.get(i).cloned().unwrap_or_else(Rat::zero)).collect();
        trim(&mut r);
        r
    }
    pub fn neg(&self, a: &El) -> El {
        a.iter().map(|c| -c).collect()
    }
    pub fn sub(&self, a: &El, b: &El) -> El {
        self.add(a, &self.neg(b))
    }
    pub fn mul(&self, a: &El, b: &El) -> El {
        if a.is_empty() || b.is_empty() {
            return vec![];
        }
        let mut r = vec![Rat::zero(); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                r[i + j] = &r[i + j] + &(x * y);
            }
        }
        self.reduce(r)
    }
    pub fn scale(&self, a: &El, k: &Rat) -> El {
        let mut r: El = a.iter().map(|c| c * k).collect();
        trim(&mut r);
        r
    }
    /// Inverse of a nonzero element (extended Euclid with m).
    pub fn inv(&self, a: &El) -> El {
        if a.len() == 1 {
            return vec![a[0].recip()];
        }
        // s a + t m = g (constant)
        let (mut r0, mut r1) = (self.mr.clone(), a.clone());
        let (mut s0, mut s1): (El, El) = (vec![], vec![Rat::one()]);
        while r1.len() > 1 {
            // charge for the size of the numbers (a later budget check stops runaway growth)
            if spend((r0.len() * r1.len()) as u64 * size_cost(&r0, &r1)).is_err() {
                crate::budget::poison();
                return vec![];
            }
            let (q, r) = qdivrem(&r0, &r1);
            r0 = std::mem::replace(&mut r1, r);
            let s = qsub(&s0, &qmul(&q, &s1));
            s0 = std::mem::replace(&mut s1, s);
        }
        // r1 is a nonzero constant
        let k = r1[0].recip();
        self.reduce(s1.iter().map(|c| c * &k).collect())
    }
    pub fn is_zero(&self, a: &El) -> bool {
        a.is_empty()
    }
    /// Enclosure of the element's value with theta refined to 2^-bits.
    pub fn iv(&self, a: &El, bits: usize) -> Iv {
        if a.len() <= 1 {
            let c = a.first().cloned().unwrap_or_else(Rat::zero);
            return (c.clone(), c);
        }
        crate::ralg::iv_poly(a, &self.theta.bounds(bits))
    }
    pub fn sign(&self, a: &El) -> i32 {
        if a.is_empty() {
            return 0;
        }
        if a.len() == 1 {
            return a[0].num().signum();
        }
        let mut bits = 16;
        loop {
            let (lo, hi) = self.iv(a, bits);
            if !lo.is_neg() && !lo.is_zero() {
                return 1;
            }
            if hi.is_neg() {
                return -1;
            }
            bits += bits / 2;
        }
    }
    /// The element as a real algebraic number.
    pub fn real(&self, a: &El) -> Res<RealAlg> {
        if a.len() <= 1 {
            return Ok(RealAlg::rat(a.first().cloned().unwrap_or_else(Rat::zero)));
        }
        // res_t(m(t), z*den - num(t)) has the conjugates of a as roots
        let (az, den) = clear(a);
        let r = norm_of(&self.m, &[az.neg(), ZPoly::constant(den.clone())])?;
        let me = a.clone();
        identify(&r, &mut |bits| self.iv(&me, bits + 8))
    }
}
/// Integer polynomial and positive denominator with a = poly / den.
fn clear(a: &[Rat]) -> (ZPoly, Int) {
    let l = a.iter().fold(Int::ONE, |l, c| l.lcm(c.den()));
    (ZPoly::new(a.iter().map(|c| &(c.num() * &l) / c.den()).collect()), l)
}
fn qsub(a: &[Rat], b: &[Rat]) -> El {
    let mut r: El = (0..a.len().max(b.len())).map(|i| &a.get(i).cloned().unwrap_or_else(Rat::zero) - &b.get(i).cloned().unwrap_or_else(Rat::zero)).collect();
    trim(&mut r);
    r
}
fn qmul(a: &[Rat], b: &[Rat]) -> El {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut r = vec![Rat::zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            r[i + j] = &r[i + j] + &(x * y);
        }
    }
    trim(&mut r);
    r
}
fn qdivrem(a: &[Rat], b: &[Rat]) -> (El, El) {
    let mut r = a.to_vec();
    if r.len() < b.len() {
        return (vec![], r);
    }
    let lc = b.last().unwrap();
    let mut q = vec![Rat::zero(); r.len() - b.len() + 1];
    for i in (0..q.len()).rev() {
        let c = &r[i + b.len() - 1] / lc;
        for (j, y) in b.iter().enumerate() {
            r[i + j] = &r[i + j] - &(&c * y);
        }
        q[i] = c;
    }
    trim(&mut q);
    trim(&mut r);
    (q, r)
}

// ---------- polynomials over K ----------
pub fn kp_add(k: &Field, a: &KPoly, b: &KPoly) -> KPoly {
    let mut r: KPoly = (0..a.len().max(b.len())).map(|i| k.add(a.get(i).unwrap_or(&vec![]), b.get(i).unwrap_or(&vec![]))).collect();
    ktrim(&mut r);
    r
}
pub fn kp_sub(k: &Field, a: &KPoly, b: &KPoly) -> KPoly {
    let mut r: KPoly = (0..a.len().max(b.len())).map(|i| k.sub(a.get(i).unwrap_or(&vec![]), b.get(i).unwrap_or(&vec![]))).collect();
    ktrim(&mut r);
    r
}
pub fn kp_mul(k: &Field, a: &KPoly, b: &KPoly) -> KPoly {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut r = vec![vec![]; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            r[i + j] = k.add(&r[i + j], &k.mul(x, y));
        }
    }
    ktrim(&mut r);
    r
}
pub fn kp_deriv(k: &Field, a: &KPoly) -> KPoly {
    let mut r: KPoly = a.iter().enumerate().skip(1).map(|(i, c)| k.scale(c, &Rat::from(i as i64))).collect();
    ktrim(&mut r);
    r
}
pub fn kp_divrem(k: &Field, a: &KPoly, b: &KPoly) -> Res<(KPoly, KPoly)> {
    let mut r = a.clone();
    if r.len() < b.len() {
        return Ok((vec![], r));
    }
    let li = k.inv(b.last().unwrap());
    let mut q = vec![vec![]; r.len() - b.len() + 1];
    for i in (0..q.len()).rev() {
        spend(b.len() as u64 * (k.deg() * k.deg()) as u64 * size_cost(&r[i + b.len() - 1], &li))?;
        let c = k.mul(&r[i + b.len() - 1], &li);
        if !c.is_empty() {
            for (j, y) in b.iter().enumerate() {
                r[i + j] = k.sub(&r[i + j], &k.mul(&c, y));
            }
        }
        q[i] = c;
    }
    ktrim(&mut q);
    ktrim(&mut r);
    Ok((q, r))
}
/// Relative cost of multiplying elements with coefficients this large (quadratic in their
/// size in machine words, plus the gcd that normalises each rational).
pub fn size_cost(a: &El, b: &El) -> u64 {
    let per = |e: &El| if e.is_empty() { 0 } else { el_bits(e) / e.len() } as u64;
    let w = (per(a) + per(b)) / 64 + 1;
    w * w * 4
}
/// Total size in bits of an element's coefficients.
pub fn el_bits(e: &El) -> usize {
    e.iter().map(|c| c.num().bits() + c.den().bits()).sum()
}
pub fn kp_monic(k: &Field, a: &KPoly) -> KPoly {
    match a.last() {
        Some(l) => {
            let i = k.inv(l);
            a.iter().map(|c| k.mul(c, &i)).collect()
        }
        None => vec![],
    }
}
/// Image modulo the prime of K given by (p, root of m), if the leading coefficient survives.
fn image(f: &Fp, t: u64, a: &KPoly) -> Option<Vec<u64>> {
    let mut out = vec![];
    for c in a {
        let mut acc = 0;
        for x in c.iter().rev() {
            let d = f.int(x.den());
            if d == 0 {
                return None;
            }
            acc = f.add(f.mul(acc, t), f.mul(f.int(x.num()), f.inv(d)));
        }
        out.push(acc);
    }
    (out.last() != Some(&0)).then_some(out)
}
/// True only when a and b are proven coprime: their images modulo a prime of K are coprime
/// and keep their degrees.
fn kp_coprime(k: &Field, a: &KPoly, b: &KPoly) -> bool {
    k.spots().iter().any(|(f, t)| match (image(f, *t, a), image(f, *t, b)) {
        (Some(x), Some(y)) => f.gcd(&x, &y).len() == 1,
        _ => false,
    })
}
pub fn kp_gcd(k: &Field, a: &KPoly, b: &KPoly) -> Res<KPoly> {
    if a.is_empty() || b.is_empty() {
        return Ok(kp_monic(k, if a.is_empty() { b } else { a }));
    }
    spend((a.len() * b.len() + a.len() + b.len()) as u64 * k.deg() as u64)?;
    if a.len() == 1 || b.len() == 1 || kp_coprime(k, a, b) {
        return Ok(vec![k.c(Rat::one())]);
    }
    let (mut a, mut b) = (a.clone(), b.clone());
    while !b.is_empty() {
        let r = kp_divrem(k, &a, &b)?.1;
        a = std::mem::replace(&mut b, r);
    }
    Ok(kp_monic(k, &a))
}
pub fn kp_eval(k: &Field, a: &KPoly, x: &Rat) -> El {
    let mut acc: El = vec![];
    for c in a.iter().rev() {
        acc = k.add(&k.scale(&acc, x), c);
    }
    acc
}
/// Squarefree factorization over K (Yun): (factor, multiplicity).
pub fn kp_sqf(k: &Field, f: &KPoly) -> Res<Vec<(KPoly, u32)>> {
    let mut out = vec![];
    if f.len() <= 1 {
        return Ok(out);
    }
    let d = kp_deriv(k, f);
    let a = kp_gcd(k, f, &d)?;
    let mut b = kp_divrem(k, f, &a)?.0;
    let mut c = kp_divrem(k, &d, &a)?.0;
    let mut i = 1;
    loop {
        let e = kp_sub(k, &c, &kp_deriv(k, &b));
        if e.is_empty() {
            if b.len() > 1 {
                out.push((kp_monic(k, &b), i));
            }
            break;
        }
        let g = kp_gcd(k, &b, &e)?;
        if g.len() > 1 {
            out.push((g.clone(), i));
        }
        b = kp_divrem(k, &b, &g)?.0;
        c = kp_divrem(k, &e, &g)?.0;
        i += 1;
        if b.len() <= 1 {
            break;
        }
    }
    Ok(out)
}
/// Whether the squarefree h has a root in the open interval, which must hold at most one
/// root of h, a simple one: exactly then its signs at the two ends differ. An end that is
/// itself a root of h is moved inward by `shrink`.
fn has_root(k: &Field, h: &KPoly, r: &mut KRoot) -> bool {
    loop {
        let (a, b) = r.iv();
        let (sa, sb) = (k.sign(&kp_eval(k, h, &a)), k.sign(&kp_eval(k, h, &b)));
        if a == b {
            return sa == 0;
        }
        if sa != 0 && sb != 0 {
            return sa != sb;
        }
        r.refine();
    }
}
/// Enclosure of h(y) for y in an interval, theta refined to 2^-bits.
pub fn kp_iv(k: &Field, h: &KPoly, y: &Iv, bits: usize) -> Iv {
    let mut acc: Iv = (Rat::zero(), Rat::zero());
    for c in h.iter().rev() {
        acc = iv_add(&iv_mul(&acc, y), &k.iv(c, bits));
    }
    acc
}
/// h as an integer polynomial in (t, y): coefficient of y^j as a polynomial in t.
fn lift(h: &KPoly) -> Vec<ZPoly> {
    let l = h.iter().flatten().fold(Int::ONE, |l, c| l.lcm(c.den()));
    h.iter().map(|c| ZPoly::new(c.iter().map(|x| &(x.num() * &l) / x.den()).collect())).collect()
}
/// res_t(m(t), B(t, y)) with B given by its y-coefficients (each a polynomial in t).
fn norm_of(m: &ZPoly, b: &[ZPoly]) -> Res<ZPoly> {
    let dt = b.iter().map(|c| c.0.len()).max().unwrap_or(1).max(1) - 1;
    let hb = b.iter().fold(Int::ZERO, |a, c| a + c.norm1());
    let bound = m.norm1().pow(dt as u64) * hb.pow(m.deg() as u64);
    let dz = m.deg() * (b.len() - 1);
    resultant_xz(m, b, dz, &bound)
}

/// A real root of a polynomial over K.
#[derive(Clone, Debug)]
pub struct KRoot {
    /// Squarefree norm whose real roots the interval separates.
    pub n: Rc<ZPoly>,
    pub iso: Iso,
    pub val: RealAlg,
    /// Multiplicity in the polynomial it came from.
    pub mult: u32,
    /// The squarefree factor it is a root of.
    pub h: Rc<KPoly>,
}
impl KRoot {
    /// Halve the separating interval (the norm's sign decides the half).
    pub fn refine(&mut self) {
        if let Iso::Open(a, b) = &self.iso {
            let sa = self.n.sign_at(a);
            self.iso = crate::isolate::bisect(&self.n, a, b, sa);
        }
    }
    pub fn iv(&self) -> Iv {
        (self.iso.lo().clone(), self.iso.hi().clone())
    }
}
/// Real roots of a nonzero polynomial over K with multiplicities, increasing.
pub fn kp_roots(k: &Field, f: &KPoly) -> Res<Vec<KRoot>> {
    let mut out = vec![];
    for (h, mult) in kp_sqf(k, f)? {
        if h.len() <= 1 {
            continue;
        }
        let hr = Rc::new(h.clone());
        // over the rationals h is its own norm
        let nrm = if k.deg() == 1 {
            ZPoly::from_rats(&h.iter().map(|c| c.first().cloned().unwrap_or_else(Rat::zero)).collect::<Vec<_>>())
        } else {
            norm_of(&k.m, &lift(&h))?.squarefree_part()?
        };
        let n = Rc::new(nrm.clone());
        // isolating intervals and exact values of the same roots, both in increasing order
        for (iso, (val, _)) in real_roots_sqf(&nrm)?.into_iter().zip(RealAlg::roots(&nrm)?) {
            spend(16 * h.len() as u64)?;
            let mut kr = KRoot { n: n.clone(), iso, val, mult, h: hr.clone() };
            if k.deg() == 1 || has_root(k, &h, &mut kr) {
                out.push(kr);
            }
        }
    }
    out.sort_by(|a, b| a.val.cmp(&b.val));
    Ok(out)
}
/// Sign of g at a root of h (both over K), exactly.
pub fn kp_sign_at(k: &Field, g: &KPoly, h: &KPoly, r: &mut KRoot) -> Res<i32> {
    if g.is_empty() {
        return Ok(0);
    }
    if g.len() == 1 {
        return Ok(k.sign(&g[0]));
    }
    if let Some(x) = r.val.as_rat() {
        return Ok(k.sign(&kp_eval(k, g, x)));
    }
    let d = kp_gcd(k, g, h)?;
    // d divides h, so its only possible root in the interval is this one
    if d.len() > 1 && has_root(k, &d, r) {
        return Ok(0);
    }
    let mut bits = 16;
    loop {
        spend(g.len() as u64 * 8)?;
        r.refine();
        let y = r.val.bounds(bits);
        let (lo, hi) = kp_iv(k, g, &y, bits);
        if !lo.is_neg() && !lo.is_zero() {
            return Ok(1);
        }
        if hi.is_neg() {
            return Ok(-1);
        }
        bits += bits / 2;
        if bits > 1 << 20 {
            return unsupported("Internal error: a sign could not be decided.");
        }
    }
}
/// K(beta) for a root beta of h in K[y], as Q(eta) with eta = beta + c theta, together with
/// theta and beta written in the new field.
pub fn extend(k: &Rc<Field>, h: &KPoly, beta: &KRoot) -> Res<(Rc<Field>, El, El)> {
    if let Some(r) = beta.val.as_rat() {
        return Ok((k.clone(), k.gen(), k.c(r.clone())));
    }
    if k.deg() == 1 {
        let l = Field::new(beta.val.clone());
        let th = l.c(k.theta.as_rat().cloned().unwrap_or_else(Rat::zero));
        let b = l.gen();
        return Ok((l, th, b));
    }
    // arithmetic in fields of high degree grows faster than the work it is charged for
    let deg = k.deg() * (h.len() - 1);
    if deg > 24 {
        return unsupported(format!("The exact numbers involved are too tangled to combine: they need a number system of degree {deg}, and the limit here is 24."));
    }
    let hz = lift(h);
    for c in [1i64, -1, 2, -2, 3, -3, 5, -5, 7, -7, 11] {
        spend(64)?;
        // H(t, z) = h(t, z - c t): expand each y^j = (z - c t)^j
        let e = hz.len() - 1;
        let mut b = vec![ZPoly::default(); e + 1];
        let mut binom = vec![Int::ONE];
        for (j, hj) in hz.iter().enumerate() {
            if j > 0 {
                let mut nb = vec![Int::ONE; j + 1];
                for i in 1..j {
                    nb[i] = &binom[i - 1] + &binom[i];
                }
                binom = nb;
            }
            // (z - c t)^j = sum_i C(j, i) z^i (-c t)^(j - i)
            for i in 0..=j {
                let w = &binom[i] * &Int::from(-c).pow((j - i) as u64);
                let mut tpow = vec![Int::ZERO; j - i + 1];
                tpow[j - i] = w;
                b[i] = b[i].add(&hj.mul(&ZPoly::new(tpow)));
            }
        }
        let r = norm_of(&k.m, &b)?;
        if r.gcd(&r.deriv())?.deg() > 0 {
            continue;
        }
        let th = k.theta.clone();
        let mut bt = beta.clone();
        let eta = identify(&r, &mut |bits| {
            bt.refine();
            let y = bt.val.bounds(bits);
            let t = th.bounds(bits + 4);
            iv_add(&y, &iv_mul(&(Rat::from(c), Rat::from(c)), &t))
        })?;
        let l = Field::new(eta);
        // theta = the common root of m(t) and h(t, eta - c t) over L
        let mt: KPoly = k.m.0.iter().map(|x| l.c(Rat::from(x.clone()))).collect();
        let g = l.gen();
        let mut hl: KPoly = vec![];
        // y = eta - c t as a polynomial in t over L
        let ylin: KPoly = vec![g.clone(), l.c(Rat::from(-c))];
        let mut ypow: KPoly = vec![l.c(Rat::one())];
        for hj in h.iter() {
            // hj(t) * y^j, hj has rational coefficients in t
            let hjt: KPoly = hj.iter().map(|x| l.c(x.clone())).collect();
            hl = kp_add(&l, &hl, &kp_mul(&l, &hjt, &ypow));
            ypow = kp_mul(&l, &ypow, &ylin);
        }
        let Some(theta) = common_root(&l, &mt, &hl)? else { continue };
        let beta_l = l.sub(&g, &l.scale(&theta, &Rat::from(c)));
        return Ok((l, theta, beta_l));
    }
    unsupported("Could not find a primitive element within the limits.")
}
/// The common root of a and b over K when they have exactly one: their first subresultant
/// s1 t + s0 is nonzero exactly when the gcd has degree at most 1, and is then a multiple of
/// it (Collins, Subresultants and reduced polynomial remainder sequences, 1967). It is read
/// off the Sylvester rows by elimination, which avoids the coefficient growth of a remainder
/// sequence over K.
fn common_root(k: &Field, a: &KPoly, b: &KPoly) -> Res<Option<El>> {
    let (da, db) = (a.len().saturating_sub(1), b.len().saturating_sub(1));
    let root = if da <= 1 || db <= 1 {
        let g = kp_gcd(k, a, b)?;
        if g.len() != 2 {
            return Ok(None);
        }
        k.neg(&g[0])
    } else {
        let n = da + db - 2;
        let cols = n + 1;
        let mut rows: Vec<Vec<El>> = vec![];
        for (p, shifts) in [(a, db - 1), (b, da - 1)] {
            for s in 0..shifts {
                let mut r = vec![vec![]; cols];
                for (i, c) in p.iter().enumerate() {
                    r[cols - 1 - (i + s)] = c.clone();
                }
                rows.push(r);
            }
        }
        for col in 0..n - 1 {
            spend((n * cols * k.deg() * k.deg()) as u64)?;
            let Some(p) = (col..n).find(|&i| !rows[i][col].is_empty()) else { return Ok(None) };
            rows.swap(col, p);
            let inv = k.inv(&rows[col][col]);
            for i in col + 1..n {
                if rows[i][col].is_empty() {
                    continue;
                }
                let f = k.mul(&rows[i][col], &inv);
                for j in col..cols {
                    spend((k.deg() * k.deg()) as u64 * size_cost(&f, &rows[col][j]))?;
                    let t = k.mul(&f, &rows[col][j]);
                    rows[i][j] = k.sub(&rows[i][j], &t);
                }
            }
        }
        let (s1, s0) = (&rows[n - 1][cols - 2], &rows[n - 1][cols - 1]);
        if s1.is_empty() {
            return Ok(None);
        }
        k.neg(&k.mul(s0, &k.inv(s1)))
    };
    // a common root, so the only one
    let at = |p: &KPoly| p.iter().rev().fold(vec![], |acc: El, c| k.add(&k.mul(&acc, &root), c));
    Ok((at(a).is_empty() && at(b).is_empty()).then_some(root))
}
/// The smallest field (up to a primitive element) containing the given real algebraic numbers,
/// and each number in it.
pub fn field_of(vals: &[RealAlg]) -> Res<(Rc<Field>, Vec<El>)> {
    let mut k = Field::rationals();
    let mut els: Vec<El> = vec![];
    for v in vals {
        spend(64)?;
        if let Some(r) = v.as_rat() {
            els.push(k.c(r.clone()));
            continue;
        }
        let p: KPoly = v.minpoly().0.iter().map(|c| k.c(Rat::from(c.clone()))).collect();
        let roots = kp_roots(&k, &p)?;
        let Some(r) = roots.into_iter().find(|r| &r.val == v) else { return unsupported("Internal error: a number is not a root of its minimal polynomial.") };
        // already in K when its factor over K is linear
        if r.h.len() == 2 {
            let lin = &r.h;
            let x = k.neg(&k.mul(&lin[0], &k.inv(&lin[1])));
            els.push(x);
            continue;
        }
        let (l, th, be) = extend(&k, &r.h.clone(), &r)?;
        els = els.iter().map(|e| {
            let mut acc: El = vec![];
            for c in e.iter().rev() {
                acc = l.add(&l.mul(&acc, &th), &l.c(c.clone()));
            }
            acc
        }).collect();
        els.push(be);
        k = l;
    }
    Ok((k, els))
}
/// Substitute field elements for variables 0..k-1 of p, giving a polynomial in variable k.
pub fn subst(kf: &Field, p: &Poly, coords: &[El], v: usize) -> KPoly {
    let mut out: KPoly = vec![vec![]; p.degree(v) as usize + 1];
    let mut cache: Vec<Vec<El>> = vec![vec![kf.c(Rat::one())]; coords.len()];
    for (m, c) in p.terms() {
        let mut t = kf.c(c.clone());
        for (i, &e) in m.iter().enumerate() {
            if i == v || e == 0 {
                continue;
            }
            while cache[i].len() <= e as usize {
                let nx = kf.mul(cache[i].last().unwrap(), &coords[i]);
                cache[i].push(nx);
            }
            t = kf.mul(&t, &cache[i][e as usize]);
        }
        let e = *m.get(v).unwrap_or(&0) as usize;
        out[e] = kf.add(&out[e], &t);
    }
    ktrim(&mut out);
    out
}

/// The value of p with every variable substituted.
pub fn subst_all(kf: &Field, p: &Poly, coords: &[El]) -> El {
    subst(kf, p, coords, coords.len()).first().cloned().unwrap_or_default()
}
/// Lazard's evaluation of p, a polynomial that vanishes identically over the point: the
/// coordinates are substituted one at a time, and whenever x_i - a_i divides what is left it
/// is divided out first, as often as it goes. The real roots of the result mark where the
/// other polynomials' cells may change (McCallum, Parusinski & Paunescu 2019).
pub fn lazard_subst(kf: &Field, p: &Poly, coords: &[El], v: usize) -> Res<KPoly> {
    use std::collections::BTreeMap;
    // terms keyed by the exponents of the variables not yet substituted
    let mut terms: BTreeMap<Vec<u32>, El> = BTreeMap::new();
    for (m, c) in p.terms() {
        let mut key: Vec<u32> = (0..=v).map(|i| m.get(i).copied().unwrap_or(0)).collect();
        key.reverse();
        terms.insert(key, kf.c(c.clone()));
    }
    for a in coords {
        // group by the remaining variables: each group is a polynomial in x_i
        let mut groups: BTreeMap<Vec<u32>, KPoly> = BTreeMap::new();
        for (mut key, c) in terms {
            let e = key.pop().unwrap_or(0) as usize;
            let g = groups.entry(key).or_default();
            if g.len() <= e {
                g.resize(e + 1, vec![]);
            }
            g[e] = kf.add(&g[e], &c);
        }
        // Taylor coefficients at a: repeatedly divide every group by x - a until some
        // remainder is nonzero
        loop {
            spend(groups.len() as u64 * 16)?;
            let mut rems: BTreeMap<Vec<u32>, El> = BTreeMap::new();
            let mut quos: BTreeMap<Vec<u32>, KPoly> = BTreeMap::new();
            for (key, g) in &groups {
                let mut acc: El = vec![];
                let mut q: KPoly = vec![];
                for (i, c) in g.iter().enumerate().rev() {
                    acc = kf.add(&kf.mul(&acc, a), c);
                    if i > 0 {
                        q.push(acc.clone());
                    }
                }
                q.reverse();
                ktrim(&mut q);
                if !acc.is_empty() {
                    rems.insert(key.clone(), acc);
                }
                if !q.is_empty() {
                    quos.insert(key.clone(), q);
                }
            }
            if !rems.is_empty() || quos.is_empty() {
                terms = rems;
                break;
            }
            groups = quos;
        }
    }
    let mut out: KPoly = vec![];
    for (key, c) in terms {
        let e = key.first().copied().unwrap_or(0) as usize;
        if out.len() <= e {
            out.resize(e + 1, vec![]);
        }
        out[e] = c;
    }
    ktrim(&mut out);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fields() {
        let s2 = RealAlg::int(2).sqrt().unwrap();
        let k = Field::new(s2.clone());
        let g = k.gen();
        assert_eq!(k.mul(&g, &g), k.c(Rat::from(2)));
        let one_plus = k.add(&g, &k.c(Rat::one()));
        let inv = k.inv(&one_plus);
        assert_eq!(k.mul(&inv, &one_plus), k.c(Rat::one()));
        // y^2 - 3 over Q(sqrt 2): roots +-sqrt 3
        let h: KPoly = vec![k.c(Rat::from(-3)), vec![], k.c(Rat::one())];
        let rs = kp_roots(&k, &h).unwrap();
        assert_eq!(rs.len(), 2);
        assert_eq!(rs[1].val, RealAlg::int(3).sqrt().unwrap());
        // y^2 - 2 over Q(sqrt 2) splits: roots -+theta, each simple
        let h2: KPoly = vec![k.c(Rat::from(-2)), vec![], k.c(Rat::one())];
        let rs2 = kp_roots(&k, &h2).unwrap();
        assert_eq!(rs2.len(), 2);
        assert_eq!(rs2[0].val, s2.neg());
        // (y - theta)^2: one double root
        let sq = kp_mul(&k, &vec![k.neg(&g), k.c(Rat::one())], &vec![k.neg(&g), k.c(Rat::one())]);
        let r3 = kp_roots(&k, &sq).unwrap();
        assert_eq!(r3.len(), 1);
        assert_eq!(r3[0].mult, 2);
        // extend Q(sqrt2) by sqrt3: sqrt2 and sqrt3 expressed in Q(eta)
        let mut b = rs[1].clone();
        let (l, th, be) = extend(&k, &h, &b).unwrap();
        assert_eq!(l.deg(), 4);
        assert_eq!(l.real(&th).unwrap(), s2);
        assert_eq!(l.real(&be).unwrap(), RealAlg::int(3).sqrt().unwrap());
        assert_eq!(kp_sign_at(&k, &vec![k.c(Rat::from(-1)), k.c(Rat::one())], &h, &mut b).unwrap(), 1);
    }
}
