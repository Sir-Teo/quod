//! Dense univariate polynomials with integer coefficients, lowest degree first and trimmed,
//! so the zero polynomial is empty. GCD and resultants are modular (Brown 1971, Collins 1971);
//! factoring is Zassenhaus with Hensel lifting (von zur Gathen & Gerhard, Modern Computer
//! Algebra, ch. 15).
use crate::budget::{spend, Res};
use crate::modp::{big_prime, Crt, Fp, P};
use quod_num::{Int, Rat};
use std::cmp::Ordering;

#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct ZPoly(pub Vec<Int>);

fn trim(v: &mut Vec<Int>) {
    while v.last().is_some_and(|c| c.is_zero()) {
        v.pop();
    }
}
fn cost(a: &[Int]) -> u64 {
    a.iter().map(|c| c.bits() as u64 / 64 + 1).sum()
}
impl ZPoly {
    pub fn new(mut v: Vec<Int>) -> ZPoly {
        trim(&mut v);
        ZPoly(v)
    }
    pub fn from_i64(v: &[i64]) -> ZPoly {
        ZPoly::new(v.iter().map(|&c| Int::from(c)).collect())
    }
    /// Integer-primitive multiple of a rational polynomial with positive leading coefficient.
    pub fn from_rats(v: &[Rat]) -> ZPoly {
        let l = v.iter().fold(Int::ONE, |l, c| l.lcm(c.den()));
        ZPoly::new(v.iter().map(|c| &(c.num() * &l) / c.den()).collect()).prim()
    }
    pub fn x() -> ZPoly {
        ZPoly::from_i64(&[0, 1])
    }
    pub fn constant(c: Int) -> ZPoly {
        ZPoly::new(vec![c])
    }
    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    /// Degree; the zero polynomial has degree 0 here, so check `is_zero` where it matters.
    pub fn deg(&self) -> usize {
        self.0.len().saturating_sub(1)
    }
    pub fn lc(&self) -> Int {
        self.0.last().cloned().unwrap_or(Int::ZERO)
    }
    pub fn coef(&self, i: usize) -> Int {
        self.0.get(i).cloned().unwrap_or(Int::ZERO)
    }
    pub fn add(&self, o: &ZPoly) -> ZPoly {
        ZPoly::new((0..self.0.len().max(o.0.len())).map(|i| &self.coef(i) + &o.coef(i)).collect())
    }
    pub fn sub(&self, o: &ZPoly) -> ZPoly {
        ZPoly::new((0..self.0.len().max(o.0.len())).map(|i| &self.coef(i) - &o.coef(i)).collect())
    }
    pub fn neg(&self) -> ZPoly {
        ZPoly(self.0.iter().map(|c| -c).collect())
    }
    pub fn scale(&self, k: &Int) -> ZPoly {
        ZPoly::new(self.0.iter().map(|c| c * k).collect())
    }
    pub fn mul(&self, o: &ZPoly) -> ZPoly {
        if self.is_zero() || o.is_zero() {
            return ZPoly::default();
        }
        let mut r = vec![Int::ZERO; self.0.len() + o.0.len() - 1];
        for (i, a) in self.0.iter().enumerate() {
            if a.is_zero() {
                continue;
            }
            for (j, b) in o.0.iter().enumerate() {
                r[i + j] = &r[i + j] + &(a * b);
            }
        }
        ZPoly::new(r)
    }
    pub fn pow(&self, mut e: u32) -> ZPoly {
        let (mut b, mut r) = (self.clone(), ZPoly::from_i64(&[1]));
        while e > 0 {
            if e & 1 == 1 {
                r = r.mul(&b);
            }
            e >>= 1;
            if e > 0 {
                b = b.mul(&b);
            }
        }
        r
    }
    pub fn deriv(&self) -> ZPoly {
        ZPoly::new(self.0.iter().enumerate().skip(1).map(|(i, c)| c * &Int::from(i as i64)).collect())
    }
    pub fn content(&self) -> Int {
        self.0.iter().fold(Int::ZERO, |g, c| if g.is_one() { g } else { g.gcd(c) })
    }
    /// Divide by the content and make the leading coefficient positive.
    pub fn prim(&self) -> ZPoly {
        if self.is_zero() {
            return self.clone();
        }
        let g = self.content();
        let g = if self.lc().is_neg() { -g } else { g };
        if g.is_one() { self.clone() } else { ZPoly(self.0.iter().map(|c| c / &g).collect()) }
    }
    /// p(-x).
    pub fn reflect(&self) -> ZPoly {
        ZPoly(self.0.iter().enumerate().map(|(i, c)| if i % 2 == 1 { -c } else { c.clone() }).collect())
    }
    /// x^n p(1/x).
    pub fn reverse(&self) -> ZPoly {
        ZPoly::new(self.0.iter().rev().cloned().collect())
    }
    /// p(x + 1), by repeated synthetic division (Horner's scheme for the Taylor shift).
    pub fn shift1(&self) -> Res<ZPoly> {
        let mut a = self.0.clone();
        let n = a.len();
        spend((n * n) as u64 / 2 * (cost(&a) / n.max(1) as u64 + 1))?;
        for i in 0..n {
            for j in (i..n - 1).rev() {
                a[j] = &a[j] + &a[j + 1];
            }
        }
        Ok(ZPoly(a))
    }
    /// p(x + c) for an integer c.
    pub fn shift(&self, c: &Int) -> Res<ZPoly> {
        if c.is_zero() {
            return Ok(self.clone());
        }
        let mut a = self.0.clone();
        let n = a.len();
        spend((n * n) as u64 * (cost(&a) / n.max(1) as u64 + 2))?;
        for i in 0..n {
            for j in (i..n - 1).rev() {
                a[j] = &a[j] + &(&a[j + 1] * c);
            }
        }
        Ok(ZPoly(a))
    }
    /// 2^(k n) p(x / 2^k) as an integer polynomial: coefficient i times 2^(k (n - i)).
    pub fn halve(&self, k: usize) -> ZPoly {
        let n = self.deg();
        ZPoly(self.0.iter().enumerate().map(|(i, c)| c.shl(k * (n - i))).collect())
    }
    /// p(2^k x): coefficient i times 2^(k i).
    pub fn dilate(&self, k: usize) -> ZPoly {
        ZPoly(self.0.iter().enumerate().map(|(i, c)| c.shl(k * i)).collect())
    }
    /// d^n p(x / d) for x scaled by a rational: p(n/d x) -> primitive integer polynomial with
    /// the roots multiplied by d/n.
    pub fn scale_roots(&self, r: &Rat) -> ZPoly {
        // roots times r: q(x) = p(x / r) = sum c_i x^i (d/n)^i -> multiply by n^deg
        let (n, d) = (r.num(), r.den());
        let m = self.deg();
        ZPoly::new(self.0.iter().enumerate().map(|(i, c)| c * &d.pow(i as u64) * n.pow((m - i) as u64)).collect()).prim()
    }
    /// The polynomial whose roots are those of p plus a rational c: p(x - c), made primitive.
    pub fn translate_roots(&self, c: &Rat) -> Res<ZPoly> {
        // p(x - n/d) * d^deg = q(d x - n) where q = p; compute via p(y/d) scaling.
        let d = c.den();
        // roots of s(y) = p(y / d) d^m are d * roots; shift by -n then scale back by 1/d.
        let s = self.scale_roots(&Rat::from(d.clone()));
        let t = s.shift(&-c.num())?;
        Ok(t.scale_roots(&Rat::new(Int::ONE, d.clone())))
    }
    /// Value at a rational point.
    pub fn eval(&self, r: &Rat) -> Rat {
        if self.is_zero() {
            return Rat::zero();
        }
        Rat::new(self.eval_hom(r.num(), r.den()), r.den().pow(self.deg() as u64))
    }
    /// d^n p(n/d), an integer with the sign of p(n/d) when d > 0.
    pub fn eval_hom(&self, n: &Int, d: &Int) -> Int {
        let mut acc = Int::ZERO;
        let mut dp = Int::ONE;
        for c in self.0.iter().rev() {
            acc = &(&acc * n) + &(c * &dp);
            if !d.is_one() {
                dp = &dp * d;
            }
        }
        acc
    }
    pub fn sign_at(&self, r: &Rat) -> i32 {
        self.eval_hom(r.num(), r.den()).signum()
    }
    pub fn eval_int(&self, x: &Int) -> Int {
        self.0.iter().rev().fold(Int::ZERO, |a, c| &(&a * x) + c)
    }
    /// Quotient if `d` divides `self` exactly over the integers.
    pub fn div_exact(&self, d: &ZPoly) -> Option<ZPoly> {
        if d.is_zero() {
            return None;
        }
        if self.is_zero() {
            return Some(self.clone());
        }
        if self.0.len() < d.0.len() {
            return None;
        }
        let mut r = self.0.clone();
        let l = d.lc();
        let mut q = vec![Int::ZERO; r.len() - d.0.len() + 1];
        for i in (0..q.len()).rev() {
            let (c, m) = r[i + d.0.len() - 1].divrem(&l);
            if !m.is_zero() {
                return None;
            }
            if !c.is_zero() {
                for (j, y) in d.0.iter().enumerate() {
                    r[i + j] = &r[i + j] - &(&c * y);
                }
            }
            q[i] = c;
        }
        if r.iter().all(|c| c.is_zero()) { Some(ZPoly::new(q)) } else { None }
    }
    /// Pseudo-remainder: lc(d)^(deg a - deg d + 1) a mod d.
    pub fn prem(&self, d: &ZPoly) -> ZPoly {
        let mut r = self.clone();
        let l = d.lc();
        if self.is_zero() || self.deg() < d.deg() {
            return r;
        }
        let mut e = self.deg() - d.deg() + 1;
        while !r.is_zero() && r.deg() >= d.deg() {
            let k = r.deg() - d.deg();
            let c = r.lc();
            let mut t = vec![Int::ZERO; k];
            t.extend(d.0.iter().map(|x| x * &c));
            r = r.scale(&l).sub(&ZPoly::new(t));
            e -= 1;
        }
        // exactly lc(d)^(deg a - deg d + 1) times the remainder
        r.scale(&l.pow(e as u64))
    }
    pub fn modp(&self, f: &Fp) -> P {
        f.poly(&self.0)
    }
    pub fn max_bits(&self) -> usize {
        self.0.iter().map(|c| c.bits()).max().unwrap_or(0)
    }
    /// Sum of squares of the coefficients, rounded up to its square root (the 2-norm).
    pub fn norm2(&self) -> Int {
        self.0.iter().fold(Int::ZERO, |a, c| a + c * c).root(2) + Int::ONE
    }
    pub fn norm1(&self) -> Int {
        self.0.iter().fold(Int::ZERO, |a, c| a + c.abs())
    }
    /// Gcd, primitive with positive leading coefficient (modular, checked by division).
    pub fn gcd(&self, o: &ZPoly) -> Res<ZPoly> {
        if self.is_zero() {
            return Ok(o.prim());
        }
        if o.is_zero() {
            return Ok(self.prim());
        }
        let c = self.content().gcd(&o.content());
        let (a, b) = (self.prim(), o.prim());
        if a.deg() == 0 || b.deg() == 0 {
            return Ok(ZPoly::constant(c));
        }
        let g = gcd_prim(&a, &b)?;
        Ok(g.scale(&c).prim())
    }
    /// Squarefree part, primitive.
    pub fn squarefree_part(&self) -> Res<ZPoly> {
        let p = self.prim();
        if p.deg() == 0 {
            return Ok(p);
        }
        let g = p.gcd(&p.deriv())?;
        Ok(p.div_exact(&g).expect("gcd divides").prim())
    }
    /// Yun's squarefree decomposition of a primitive polynomial: factors with multiplicities.
    pub fn squarefree(&self) -> Res<Vec<(ZPoly, u32)>> {
        let f = self.prim();
        let mut out = vec![];
        if f.deg() == 0 {
            return Ok(out);
        }
        let d = f.deriv();
        let mut a = f.gcd(&d)?;
        let mut b = f.div_exact(&a).expect("gcd divides");
        let mut c = d.div_exact(&a).expect("gcd divides");
        let mut i = 1;
        loop {
            let e = c.sub(&b.deriv());
            if e.is_zero() {
                if b.deg() > 0 {
                    out.push((b.prim(), i));
                }
                break;
            }
            a = b.gcd(&e)?;
            if a.deg() > 0 {
                out.push((a.prim(), i));
            }
            b = b.div_exact(&a).expect("gcd divides");
            c = e.div_exact(&a).expect("gcd divides");
            i += 1;
            if b.deg() == 0 {
                break;
            }
        }
        Ok(out)
    }
    /// Number of sign changes in the coefficient sequence (Descartes).
    pub fn sign_changes(&self) -> usize {
        let mut last = 0;
        let mut n = 0;
        for c in &self.0 {
            let s = c.signum();
            if s != 0 {
                if last != 0 && s != last {
                    n += 1;
                }
                last = s;
            }
        }
        n
    }
    /// Upper bound 2^k on the absolute value of every complex root (Fujiwara).
    pub fn root_bound_log2(&self) -> usize {
        let n = self.deg();
        let l = self.lc().abs();
        let lb = l.bits() as i64;
        let mut best = 0i64;
        for i in 0..n {
            let c = &self.0[i];
            if c.is_zero() {
                continue;
            }
            // (|c_i| / |lc|)^(1/(n - i)) <= 2^ceil((bits(c) - bits(lc) + 1) / (n - i))
            let e = (c.bits() as i64 - lb + 1).max(0);
            let k = (n - i) as i64;
            let mut t = (e + k - 1) / k;
            if i == 0 {
                t += 0;
            }
            best = best.max(t);
        }
        (best + 1) as usize
    }
    /// Lower bound on the modulus of nonzero roots, as 2^-k.
    pub fn root_lower_log2(&self) -> usize {
        let z = self.0.iter().take_while(|c| c.is_zero()).count();
        ZPoly(self.0[z..].to_vec()).reverse().root_bound_log2()
    }
    pub fn to_rats(&self) -> Vec<Rat> {
        self.0.iter().map(|c| Rat::from(c.clone())).collect()
    }
    pub fn cmp_deg(&self, o: &ZPoly) -> Ordering {
        self.0.len().cmp(&o.0.len()).then_with(|| self.0.iter().rev().cmp(o.0.iter().rev()))
    }
}

fn unlucky(a: &ZPoly, b: &ZPoly, f: &Fp) -> bool {
    f.int(&a.lc()) == 0 || f.int(&b.lc()) == 0
}
/// Brown's dense modular gcd for primitive inputs of positive degree.
fn gcd_prim(a: &ZPoly, b: &ZPoly) -> Res<ZPoly> {
    let lg = a.lc().gcd(&b.lc());
    let mut best: Option<(usize, Crt)> = None;
    let mut i = 0;
    loop {
        let f = big_prime(i);
        i += 1;
        spend(cost(&a.0) + cost(&b.0) + (a.0.len() * b.0.len()) as u64)?;
        if unlucky(a, b, &f) {
            continue;
        }
        let g = f.gcd(&a.modp(&f), &b.modp(&f));
        let d = g.len() - 1;
        if d == 0 {
            return Ok(ZPoly::from_i64(&[1]));
        }
        let g = f.scale(&g, f.int(&lg));
        let mut g = g.clone();
        g.resize(d + 1, 0);
        match &mut best {
            Some((bd, _)) if d > *bd => continue,
            Some((bd, crt)) if d == *bd => {
                let same = crt.push(&f, &g);
                if same {
                    let cand = ZPoly::new(crt.v.clone()).prim();
                    if a.div_exact(&cand).is_some() && b.div_exact(&cand).is_some() {
                        return Ok(cand);
                    }
                }
            }
            _ => {
                let mut crt = Crt::new(d + 1);
                crt.push(&f, &g);
                best = Some((d, crt));
            }
        }
    }
}

/// Resultant of two integer polynomials (modular with a Hadamard bound).
pub fn resultant(a: &ZPoly, b: &ZPoly) -> Res<Int> {
    if a.is_zero() || b.is_zero() {
        return Ok(Int::ZERO);
    }
    if a.deg() == 0 {
        return Ok(a.lc().pow(b.deg() as u64));
    }
    if b.deg() == 0 {
        return Ok(b.lc().pow(a.deg() as u64));
    }
    // |res| <= |a|_2^deg b * |b|_2^deg a
    let bound = a.norm2().pow(b.deg() as u64) * b.norm2().pow(a.deg() as u64);
    let need = bound.bits() + 2;
    let mut crt = Crt::new(1);
    let mut i = 0;
    while crt.m.bits() <= need {
        let f = big_prime(i);
        i += 1;
        spend((a.0.len() * b.0.len()) as u64 + cost(&a.0) + cost(&b.0))?;
        let (pa, pb): (Vec<u64>, Vec<u64>) = (a.0.iter().map(|c| f.int(c)).collect(), b.0.iter().map(|c| f.int(c)).collect());
        let r = f.resultant(&pa, &pb);
        crt.push(&f, &[r]);
    }
    Ok(crt.v[0].clone())
}
pub fn discriminant(a: &ZPoly) -> Res<Int> {
    let n = a.deg() as u64;
    let r = resultant(a, &a.deriv())?;
    let r = &r / &a.lc();
    Ok(if (n * (n - 1) / 2) % 2 == 1 { -r } else { r })
}

/// R(z) = res_x(A(x), B(x, z)), where `b[k]` is the coefficient of z^k as a polynomial in x.
/// `bound` must bound every coefficient of R in absolute value. Evaluation at small integer
/// points modulo several primes, interpolation, and Chinese remaindering.
pub fn resultant_xz(a: &ZPoly, b: &[ZPoly], deg_z: usize, bound: &Int) -> Res<ZPoly> {
    let need = bound.bits() + 2;
    let mut crt = Crt::new(deg_z + 1);
    let dx = b.iter().map(|c| c.0.len()).max().unwrap_or(1).max(1) - 1;
    let mut i = 0;
    while crt.m.bits() <= need {
        let f = big_prime(i);
        i += 1;
        let pa: Vec<u64> = a.0.iter().map(|c| f.int(c)).collect();
        let pb: Vec<Vec<u64>> = b.iter().map(|c| c.0.iter().map(|x| f.int(x)).collect()).collect();
        let mut vals = Vec::with_capacity(deg_z + 1);
        for z in 0..=deg_z as u64 {
            spend(((dx + 1) * (b.len() + a.0.len())) as u64 + (a.0.len() * (dx + 1)) as u64)?;
            // B(x, z) evaluated at z, as a polynomial in x of formal degree dx
            let mut bz = vec![0u64; dx + 1];
            let mut zp = 1u64;
            for c in &pb {
                for (j, &x) in c.iter().enumerate() {
                    bz[j] = f.add(bz[j], f.mul(x, zp));
                }
                zp = f.mul(zp, z % f.p);
            }
            vals.push(f.resultant(&pa, &bz));
        }
        let r = f.interpolate(&vals);
        crt.push(&f, &r);
    }
    Ok(ZPoly::new(crt.v.clone()))
}

// ---------- factoring ----------

/// Irreducible factors (primitive, positive leading coefficient) with multiplicities, and the
/// content with its sign. Refuses only when recombination exceeds the budget.
pub fn factor(f: &ZPoly) -> Res<(Int, Vec<(ZPoly, u32)>)> {
    if f.is_zero() {
        return Ok((Int::ZERO, vec![]));
    }
    let c = if f.lc().is_neg() { -f.content() } else { f.content() };
    let mut out = vec![];
    let z = f.0.iter().take_while(|c| c.is_zero()).count();
    if z > 0 {
        out.push((ZPoly::x(), z as u32));
    }
    let g = ZPoly(f.0[z..].to_vec());
    for (s, k) in g.squarefree()? {
        for q in factor_sqf(&s)? {
            out.push((q, k));
        }
    }
    out.sort_by(|a, b| a.0.cmp_deg(&b.0));
    Ok((c, out))
}
/// Factors of a primitive squarefree polynomial.
pub fn factor_sqf(f: &ZPoly) -> Res<Vec<ZPoly>> {
    let f = f.prim();
    let n = f.deg();
    if n <= 1 {
        return Ok(if n == 1 { vec![f] } else { vec![] });
    }
    if n == 2 {
        // Rational roots exist iff the discriminant is a square.
        let d = &(&f.0[1] * &f.0[1]) - &(&(&f.0[0] * &f.0[2]) * &Int::from(4));
        if d.is_neg() || &d.root(2) * &d.root(2) != d {
            return Ok(vec![f]);
        }
    }
    let lc = f.lc();
    // Eisenstein's criterion: a cheap proof of irreducibility
    for p in [2i64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31] {
        let p = Int::from(p);
        let pp = &p * &p;
        if !(&lc % &p).is_zero() && f.0[..n].iter().all(|c| (c % &p).is_zero()) && !(&f.0[0] % &pp).is_zero() {
            return Ok(vec![f]);
        }
    }
    // distinct-degree factorisation modulo a few primes; split only for the best one
    let mut best: Option<(Fp, Vec<(P, usize)>, usize)> = None;
    let mut tries = 0;
    let mut i = 0;
    while tries < 5 {
        let fp = big_prime(i + 3);
        i += 1;
        spend((n * n) as u64 * 40)?;
        if fp.int(&lc) == 0 {
            continue;
        }
        let g = f.modp(&fp);
        if fp.gcd(&g, &fp.deriv(&g)).len() != 1 {
            continue;
        }
        tries += 1;
        spend(6 * (n * n * n) as u64)?;
        let m = fp.monic(&g);
        let dd = fp.distinct_degree(&m);
        let count: usize = dd.iter().map(|(h, d)| (h.len() - 1) / d).sum();
        if count == 1 {
            return Ok(vec![f]);
        }
        if best.as_ref().is_none_or(|b| count < b.2) {
            best = Some((fp, dd, count));
        }
    }
    let (fp, dd, _) = best.expect("a prime was found");
    let mut fs = vec![];
    for (h, d) in dd {
        spend(6 * (n * n * n) as u64)?;
        fp.equal_degree(&h, d, &mut fs);
    }
    // Factor coefficients are bounded by 2^n |f|_2 (Mignotte); lift beyond twice that times lc.
    let bound = (f.norm2() * lc.abs()).shl(n + 1);
    let p = Int::from(fp.p);
    let (mut k, mut pk) = (1u32, p.clone());
    while pk <= bound {
        pk = &pk * &p;
        k += 1;
    }
    let lifted = hensel(&f, fs, &fp, k, &pk)?;
    recombine(&f, lifted, &pk)
}
fn zmods(a: &[Int], m: &Int) -> Vec<Int> {
    let half = m.shr(1);
    let mut r: Vec<Int> = a
        .iter()
        .map(|c| {
            let x = c.div_floor(m).1;
            if x > half { x - m } else { x }
        })
        .collect();
    trim(&mut r);
    r
}
/// Lift f = lc * prod(fs) mod p to mod p^k, one factor at a time; returns monic lifts.
fn hensel(f: &ZPoly, fs: Vec<P>, fp: &Fp, k: u32, pk: &Int) -> Res<Vec<ZPoly>> {
    let mut out = vec![];
    let mut target = ZPoly::new(zmods(&f.0, pk));
    let pi = Int::from(fp.p);
    let int = |a: &P| -> ZPoly { ZPoly::new(a.iter().map(|&c| Int::from(c)).collect()) };
    for i in 0..fs.len() - 1 {
        let g0 = &fs[i];
        let lc = fp.int(&target.lc());
        let h0 = fs[i + 1..].iter().fold(vec![lc], |a, b| fp.pmul(&a, b));
        let (s, t) = fp.bezout(g0, &h0);
        let (mut g, mut h) = (int(g0), int(&h0));
        let hn = h.0.len();
        h.0[hn - 1] = target.lc();
        let mut q = pi.clone();
        for _ in 1..k {
            spend(((target.0.len()) * (target.0.len())) as u64 * 4 + cost(&target.0))?;
            let e = target.sub(&g.mul(&h));
            let e: Vec<Int> = e.0.iter().map(|c| c.div_floor(pk).1.div_floor(&q).0).collect();
            let e = fp.poly(&e);
            let (quo, dg) = fp.divrem(&fp.pmul(&t, &e), g0);
            let dh = fp.padd(&fp.pmul(&s, &e), &fp.pmul(&quo, &h0));
            g = g.add(&int(&dg).scale(&q));
            let mut dhz = int(&dh).scale(&q);
            dhz.0.truncate(h.0.len());
            h = h.add(&dhz);
            q = &q * &pi;
            g = ZPoly::new(zmods(&g.0, pk));
            h = ZPoly::new(zmods(&h.0, pk));
        }
        out.push(g);
        target = h;
    }
    let inv = target.lc().xgcd(pk).1;
    out.push(ZPoly::new(zmods(&target.scale(&inv).0, pk)));
    Ok(out)
}
fn subsets(n: usize, k: usize) -> impl Iterator<Item = Vec<usize>> {
    let mut idx: Option<Vec<usize>> = if k <= n { Some((0..k).collect()) } else { None };
    std::iter::from_fn(move || {
        let cur = idx.clone()?;
        let mut nx = cur.clone();
        let mut i = k;
        idx = loop {
            if i == 0 {
                break None;
            }
            i -= 1;
            if nx[i] < n - k + i {
                nx[i] += 1;
                for j in i + 1..k {
                    nx[j] = nx[j - 1] + 1;
                }
                break Some(nx);
            }
        };
        Some(cur)
    })
}
fn recombine(f: &ZPoly, mut lifted: Vec<ZPoly>, pk: &Int) -> Res<Vec<ZPoly>> {
    let (mut rest, mut out, mut size) = (f.clone(), vec![], 1);
    while size * 2 <= lifted.len() {
        let mut found = None;
        for s in subsets(lifted.len(), size) {
            spend(8 + lifted.len() as u64)?;
            let l = rest.lc();
            // Constant-term test first: it rules out almost every wrong subset cheaply.
            let c0 = s.iter().fold(l.clone(), |a, &i| (&a * &lifted[i].coef(0)).div_floor(pk).1);
            let c0 = zmods(&[c0], pk).pop().unwrap_or(Int::ZERO);
            if c0.is_zero() || !(&l * &rest.0[0]).divrem(&c0).1.is_zero() {
                continue;
            }
            let g = s.iter().fold(ZPoly::constant(l), |a, &i| ZPoly::new(zmods(&a.mul(&lifted[i]).0, pk)));
            let g = g.prim();
            if let Some(q) = rest.div_exact(&g) {
                found = Some((s, g, q));
                break;
            }
        }
        match found {
            Some((s, g, q)) => {
                out.push(g);
                rest = q.prim();
                let mut i = 0;
                lifted.retain(|_| {
                    i += 1;
                    !s.contains(&(i - 1))
                });
            }
            None => size += 1,
        }
    }
    if rest.deg() > 0 {
        out.push(rest);
    }
    Ok(out)
}

/// Sturm sequence of a squarefree polynomial.
pub fn sturm(p: &ZPoly) -> Vec<ZPoly> {
    let mut s = vec![p.clone(), p.deriv()];
    loop {
        let n = s.len();
        if s[n - 1].is_zero() || s[n - 1].deg() == 0 {
            break;
        }
        // -prem, with a positive multiplier so signs are preserved; then reduce content.
        let l = s[n - 1].lc();
        let mut r = s[n - 2].prem(&s[n - 1]);
        let e = s[n - 2].deg() - s[n - 1].deg() + 1;
        if l.is_neg() && e % 2 == 1 {
            r = r.neg();
        }
        let r = r.neg();
        if r.is_zero() {
            break;
        }
        let c = r.content();
        s.push(ZPoly(r.0.iter().map(|x| x / &c).collect()));
    }
    s
}
/// Number of distinct real roots in (a, b] from a Sturm sequence; None means -infinity or
/// +infinity for the endpoints.
pub fn sturm_count(s: &[ZPoly], a: Option<&Rat>, b: Option<&Rat>) -> usize {
    let var = |x: Option<&Rat>, plus: bool| {
        let signs: Vec<i32> = s
            .iter()
            .map(|p| match x {
                Some(r) => p.sign_at(r),
                None => {
                    let s = p.lc().signum();
                    if plus || p.deg() % 2 == 0 { s } else { -s }
                }
            })
            .filter(|&v| v != 0)
            .collect();
        signs.windows(2).filter(|w| w[0] != w[1]).count()
    };
    var(a, false).saturating_sub(var(b, true))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn z(v: &[i64]) -> ZPoly {
        ZPoly::from_i64(v)
    }
    #[test]
    fn gcd_and_squarefree() {
        let a = z(&[-1, 0, 1]).mul(&z(&[2, 3]));
        let b = z(&[-1, 0, 1]).mul(&z(&[5, 0, 7]));
        assert_eq!(a.gcd(&b).unwrap(), z(&[-1, 0, 1]));
        let f = z(&[1, 1]).pow(3).mul(&z(&[-2, 0, 1]).pow(2)).mul(&z(&[3, 1]));
        let sq = f.squarefree().unwrap();
        assert_eq!(sq, vec![(z(&[3, 1]), 1), (z(&[-2, 0, 1]), 2), (z(&[1, 1]), 3)]);
    }
    #[test]
    fn resultants() {
        // res(x^2 - 2, x^2 - 3) = (2-3)^2 = 1
        assert_eq!(resultant(&z(&[-2, 0, 1]), &z(&[-3, 0, 1])).unwrap(), Int::ONE);
        assert_eq!(discriminant(&z(&[1, 1, 1])).unwrap(), Int::from(-3));
        assert_eq!(discriminant(&z(&[-2, -1, 0, 1])).unwrap(), Int::from(4 * 1 - 27 * 4));
        // minimal polynomial of sqrt2 + sqrt3 via res_x(x^2-2, (z-x)^2-3)
        let b = vec![z(&[-3 + 0, 0, 1]), z(&[0, -2]), z(&[1])];
        let r = resultant_xz(&z(&[-2, 0, 1]), &b, 4, &Int::from(1000)).unwrap();
        assert_eq!(r, z(&[1, 0, -10, 0, 1]));
    }
    #[test]
    fn factoring() {
        let f = z(&[-1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
        let (_, fs) = factor(&f).unwrap();
        assert_eq!(fs.len(), 6);
        let sd = z(&[576, 0, -960, 0, 352, 0, -40, 0, 1]);
        assert_eq!(factor(&sd).unwrap().1.len(), 1);
        let g = z(&[3, 6]).mul(&z(&[-5, 2])).pow(2).mul(&z(&[1, 0, 1]));
        let (c, fs) = factor(&g).unwrap();
        assert_eq!(c, Int::from(9));
        assert_eq!(fs.len(), 3);
        let back = fs.iter().fold(ZPoly::constant(c), |a, (p, k)| a.mul(&p.pow(*k)));
        assert_eq!(back, g);
    }
    #[test]
    fn sturm_counts() {
        let p = z(&[-2, 0, 1]).mul(&z(&[-1, 3]));
        let s = sturm(&p);
        assert_eq!(sturm_count(&s, None, None), 3);
        assert_eq!(sturm_count(&s, Some(&Rat::from(0)), Some(&Rat::from(2))), 2);
    }
}
