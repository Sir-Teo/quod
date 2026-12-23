//! Algebraic numbers as nested radicals when that is possible and readable, otherwise as
//! `Root` objects. Formulas: quadratic formula, Cardano and Viete for cubics (Viete's
//! trigonometric form in the casus irreducibilis, where no real radical form exists), Ferrari
//! for quartics whose resolvent cubic has a rational root, pure radicals x^n = a, and
//! polynomials in x^k. Quadratic, pure and biquadratic forms are proved equal with exact
//! arithmetic; Cardano, Viete and Ferrari forms rest on the formula and are matched to the
//! isolating interval with rigorous interval arithmetic.
use crate::budget::{unsupported, Res};
use crate::ex::*;
use crate::ralg::RealAlg;
use crate::zpoly::ZPoly;
use quod_expr::{Expr, Node};
use quod_num::{Ball, Int, Rat};

/// How a closed form was established.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormProof {
    /// Proved equal by exact algebraic arithmetic.
    Exact,
    /// Given by a classical formula and confirmed by interval arithmetic to many digits.
    Formula,
}

/// The number as a readable closed form: radicals when possible, otherwise `Root[f, k]`.
pub fn to_expr(x: &RealAlg) -> Expr {
    closed_form(x).map_or_else(|| root_object(&x.minpoly(), x.index()), |c| c.0)
}
/// `Root[f, k]` in Wolfram's convention: real roots first, increasing.
pub fn root_object(p: &ZPoly, k: usize) -> Expr {
    let f = poly(&p.to_rats(), &call("Slot", vec![int(1)]));
    call("Root", vec![call("Function", vec![f]), int(k as i64)])
}
/// A radical (or trigonometric, for three real cubic roots) closed form, if one is known.
pub fn closed_form(x: &RealAlg) -> Option<(Expr, FormProof)> {
    if let Some(r) = x.as_rat() {
        return Some((num(r.clone()), FormProof::Exact));
    }
    let p = x.minpoly();
    let cs: Vec<Rat> = p.to_rats();
    let n = p.deg();
    // candidates for the real roots, with whether they can be checked exactly
    let mut cands: Vec<(Expr, bool)> = vec![];
    // x^n = a
    if n >= 2 && cs[1..n].iter().all(|c| c.is_zero()) {
        let a = -(&cs[0] / &cs[n]);
        let r = root_rat(&a.abs(), n as u32);
        let r = if a.is_neg() { neg(&r) } else { r };
        cands.push((r.clone(), true));
        if n % 2 == 0 {
            cands.push((neg(&r), true));
        }
    } else if n == 2 {
        for s in quadratic(&cs[0], &cs[1], &cs[2]) {
            cands.push((s.expr(), true));
        }
    } else if n == 3 {
        cands.extend(cubic(&cs).into_iter().map(|e| (e, false)));
    } else if n == 4 {
        cands.extend(quartic(&cs));
    } else if let Some(k) = (2..=n / 2).rev().find(|k| n % k == 0 && cs.iter().enumerate().all(|(i, c)| i % k == 0 || c.is_zero())) {
        // f(x) = g(x^k): x^k is a root of g
        let g: Vec<Rat> = cs.iter().step_by(k).cloned().collect();
        let y = x.powi(k as i64).ok()?;
        if ZPoly::from_rats(&g) != y.minpoly() {
            return None;
        }
        let (ye, _) = closed_form(&y)?;
        let r = if y.sign() < 0 { neg(&pow(&neg(&ye), num(Rat::frac(1, k as i64)))) } else { pow(&ye, num(Rat::frac(1, k as i64))) };
        cands.push((r.clone(), true));
        if k % 2 == 0 {
            cands.push((neg(&r), true));
        }
    }
    pick(x, cands)
}
fn pick(x: &RealAlg, cands: Vec<(Expr, bool)>) -> Option<(Expr, FormProof)> {
    let (lo, hi) = x.bounds(80);
    for (e, exact) in cands {
        let Some(b) = ball(&e, 200) else { continue };
        let (bl, bh) = (Rat::new(b.lo(), Int::ONE.shl(b.p)), Rat::new(b.hi(), Int::ONE.shl(b.p)));
        // The ball must sit inside the isolating interval to name this root.
        let (il, ih) = x.interval();
        if !(bl > il && bh < ih) && !(bh >= lo && bl <= hi && exact) {
            continue;
        }
        if exact {
            match eval_real(&e) {
                Ok(v) if &v == x => return Some((e, FormProof::Exact)),
                Ok(_) => continue,
                Err(_) => {}
            }
        }
        if bl > il && bh < ih {
            return Some((e, FormProof::Formula));
        }
    }
    None
}

/// u + v sqrt(t), t a squarefree integer other than 1 (or v = 0).
#[derive(Clone, Debug)]
pub struct Surd {
    pub u: Rat,
    pub v: Rat,
    pub t: Int,
}
impl Surd {
    pub fn rat(u: Rat) -> Surd {
        Surd { u, v: Rat::zero(), t: Int::ONE }
    }
    /// sqrt(r) for a rational r >= 0.
    pub fn sqrt(r: &Rat) -> Surd {
        let d = r.den();
        let (o, rest) = kth_part(&(r.num().abs() * d.clone()), 2);
        let c = Rat::new(o, d.clone());
        if rest.is_one() { Surd::rat(c) } else { Surd { u: Rat::zero(), v: c, t: rest } }
    }
    pub fn expr(&self) -> Expr {
        if self.v.is_zero() {
            return num(self.u.clone());
        }
        add(vec![num(self.u.clone()), mul(vec![num(self.v.clone()), sqrt(&Expr::from(self.t.clone()))])])
    }
    pub fn scale(&self, k: &Rat) -> Surd {
        Surd { u: &self.u * k, v: &self.v * k, t: self.t.clone() }
    }
    pub fn add_rat(&self, k: &Rat) -> Surd {
        Surd { u: &self.u + k, v: self.v.clone(), t: self.t.clone() }
    }
    pub fn value(&self) -> Res<RealAlg> {
        let s = RealAlg::rat(Rat::from(self.t.clone())).sqrt()?;
        RealAlg::rat(self.u.clone()).add(&RealAlg::rat(self.v.clone()).mul(&s)?)
    }
    /// sqrt of this surd, denested when u^2 - v^2 t is a square (sqrt(a + b sqrt t) =
    /// sqrt((a + w)/2) + sign(b) sqrt((a - w)/2) with w^2 = a^2 - b^2 t).
    pub fn sqrt_expr(&self) -> Expr {
        if self.v.is_zero() {
            return sqrt_rat(&self.u);
        }
        let n = &(&self.u * &self.u) - &(&(&self.v * &self.v) * &Rat::from(self.t.clone()));
        if !n.is_neg() {
            let w = Surd::sqrt(&n);
            if w.v.is_zero() {
                let h = Rat::frac(1, 2);
                let (a, b) = ((&self.u + &w.u) * h.clone(), (&self.u - &w.u) * h);
                if !a.is_neg() && !b.is_neg() {
                    let s2 = sqrt_rat(&b);
                    return add(vec![sqrt_rat(&a), if self.v.is_neg() { neg(&s2) } else { s2 }]);
                }
            }
        }
        sqrt(&self.expr())
    }
}
/// Roots of a x^2 + b x + c with a real square root.
fn quadratic(c: &Rat, b: &Rat, a: &Rat) -> Vec<Surd> {
    let d = &(b * b) - &(&(a * c) * &Rat::from(4));
    if d.is_neg() {
        return vec![];
    }
    let s = Surd::sqrt(&d);
    let k = (Rat::from(2) * a.clone()).recip();
    let m = -(b * &k);
    vec![Surd { u: &m + &(&s.u * &k), v: &s.v * &k, t: s.t.clone() }, Surd { u: &m - &(&s.u * &k), v: -(&s.v * &k), t: s.t.clone() }]
}
fn cbrt(z: &Surd) -> Expr {
    let third = num(Rat::frac(1, 3));
    if z.v.is_zero() {
        return root_rat(&z.u, 3);
    }
    if z.value().map(|v| v.sign()).unwrap_or(1) < 0 {
        neg(&pow(&z.scale(&Rat::from(-1)).expr(), third))
    } else {
        pow(&z.expr(), third)
    }
}
/// arccos of a few special values as rational multiples of pi.
fn acos_special(a: &Rat, surd: Option<i64>) -> Option<Rat> {
    let h = Rat::frac(1, 2);
    Some(match surd {
        None if a.is_zero() => h,
        None if a.is_one() => Rat::zero(),
        None if *a == Rat::from(-1) => Rat::one(),
        None if *a == h => Rat::frac(1, 3),
        None if *a == -h.clone() => Rat::frac(2, 3),
        Some(2) if *a == h => Rat::frac(1, 4),
        Some(2) if *a == -h.clone() => Rat::frac(3, 4),
        Some(3) if *a == h => Rat::frac(1, 6),
        Some(3) if *a == -h => Rat::frac(5, 6),
        _ => return None,
    })
}
/// Real roots of a cubic: Cardano when one is real, Viete's cosines when all three are.
fn cubic(cs: &[Rat]) -> Vec<Expr> {
    let a = &cs[3];
    let (b, c, d) = (&cs[2] / a, &cs[1] / a, &cs[0] / a);
    let third = Rat::frac(1, 3);
    let shift = -(&b * &third);
    // y^3 + p y + q with x = y - b/3
    let p = &c - &(&(&b * &b) * &third);
    let q = &(&(&(&b * &b) * &b) * &Rat::frac(2, 27)) - &(&(&b * &c) * &third) + d.clone();
    let disc = &(&(&q * &q) * &Rat::frac(1, 4)) + &(&(&(&p * &p) * &p) * &Rat::frac(1, 27));
    let sh = num(shift);
    if !disc.is_neg() {
        // one real root: y = cbrt(-q/2 + sqrt(D)) + cbrt(-q/2 - sqrt(D))
        let s = Surd::sqrt(&disc);
        let h = -(&q * &Rat::frac(1, 2));
        let (a1, a2) = (Surd { u: &h + &s.u, v: s.v.clone(), t: s.t.clone() }, Surd { u: &h - &s.u, v: -s.v.clone(), t: s.t.clone() });
        let (u, v) = match (cbrt_surd(&a1), cbrt_surd(&a2)) {
            (Some(u), Some(v)) => (u.expr(), v.expr()),
            _ => (cbrt(&a1), cbrt(&a2)),
        };
        return vec![add(vec![sh, u, v])];
    }
    // three real roots: y_k = 2 sqrt(-p/3) cos(acos(3q/(2p) sqrt(-3/p))/3 - 2 pi k/3)
    let m = mul(vec![int(2), sqrt_rat(&-(&p * &third))]);
    let ar = Surd::sqrt(&-(Rat::from(3) / p.clone())).scale(&(&(&q * &Rat::from(3)) / &(&p * &Rat::from(2))));
    let special = if ar.v.is_zero() { acos_special(&ar.u, None) } else { ar.t.to_i64().and_then(|t| acos_special(&(&ar.v * &Rat::from(t)), Some(t))) };
    let th = match special.clone() {
        Some(k) => mul(vec![num(k * third.clone()), sym("Pi")]),
        None => mul(vec![num(third.clone()), call("ArcCos", vec![ar.expr()])]),
    };
    (0..3)
        .map(|k| {
            let ang = match &special {
                Some(t) => {
                    // cos is even and 2 pi periodic: bring the multiple of pi into [0, 1]
                    let mut a = t * &third - Rat::frac(2 * k, 3);
                    a = &a - &Rat::from((&a * &Rat::frac(1, 2)).floor() * Int::from(2));
                    if a > Rat::one() {
                        a = Rat::from(2) - a;
                    }
                    mul(vec![num(a), sym("Pi")])
                }
                None => add(vec![th.clone(), mul(vec![num(Rat::frac(-2 * k, 3)), sym("Pi")])]),
            };
            add(vec![sh.clone(), mul(vec![m.clone(), call("Cos", vec![ang])])])
        })
        .collect()
}
/// cbrt(u + v sqrt t) = c + d sqrt t with rational c, d, when it exists.
fn cbrt_surd(z: &Surd) -> Option<Surd> {
    if z.v.is_zero() {
        return None;
    }
    let t = Rat::from(z.t.clone());
    let nn = &(&z.u * &z.u) - &(&(&z.v * &z.v) * &t);
    // N = cbrt(u^2 - v^2 t) must be rational
    let num3 = nn.num().abs().root(3);
    let den3 = nn.den().root(3);
    if num3.pow(3) != nn.num().abs() || den3.pow(3) != *nn.den() {
        return None;
    }
    let n = Rat::new(if nn.is_neg() { -num3 } else { num3 }, den3);
    // 4c^3 - 3Nc - u = 0
    let cubic = [-z.u.clone(), -(&n * &Rat::from(3)), Rat::zero(), Rat::from(4)];
    for (r, _) in RealAlg::roots_of(&cubic).ok()? {
        let Some(c) = r.as_rat() else { continue };
        let den = &(&(c * c) * &Rat::from(4)) - &n;
        if den.is_zero() {
            continue;
        }
        let d = &z.v / &den;
        // confirm (c + d sqrt t)^3 = u + v sqrt t exactly
        let u3 = &(&(c * c) * c) + &(&(&(c * &d) * &d) * &(&t * &Rat::from(3)));
        let v3 = &(&(&(c * c) * &d) * &Rat::from(3)) + &(&(&(&d * &d) * &d) * &t);
        if u3 == z.u && v3 == z.v {
            return Some(Surd { u: c.clone(), v: d, t: z.t.clone() });
        }
    }
    None
}
/// Real roots of a quartic: biquadratic, or Ferrari with a rational resolvent root.
fn quartic(cs: &[Rat]) -> Vec<(Expr, bool)> {
    let a = &cs[4];
    let (b, c, d, e) = (&cs[3] / a, &cs[2] / a, &cs[1] / a, &cs[0] / a);
    let shift = -(&b * &Rat::frac(1, 4));
    let b2 = &b * &b;
    // y^4 + p y^2 + q y + r with x = y - b/4
    let p = &c - &(&b2 * &Rat::frac(3, 8));
    let q = &(&(&b2 * &b) * &Rat::frac(1, 8)) - &(&(&b * &c) * &Rat::frac(1, 2)) + d.clone();
    let r = &(&(&b2 * &b2) * &Rat::frac(-3, 256)) + &(&(&b2 * &c) * &Rat::frac(1, 16)) - (&(&b * &d) * &Rat::frac(1, 4)) + e.clone();
    let sh = num(shift.clone());
    let mut out = vec![];
    if q.is_zero() {
        for z in quadratic(&r, &p, &Rat::one()) {
            if z.value().map(|v| v.sign() >= 0).unwrap_or(false) {
                let s = z.sqrt_expr();
                out.push((add(vec![sh.clone(), s.clone()]), true));
                out.push((add(vec![sh.clone(), neg(&s)]), true));
            }
        }
        return out;
    }
    // 8m^3 + 8p m^2 + (2p^2 - 8r) m - q^2 = 0
    let res = [-(&q * &q), &(&(&p * &p) * &Rat::from(2)) - &(&r * &Rat::from(8)), &p * &Rat::from(8), Rat::from(8)];
    let Ok(rs) = RealAlg::roots_of(&res) else { return out };
    let Some(m) = rs.iter().filter_map(|(x, _)| x.as_rat().filter(|m| !m.is_neg() && !m.is_zero()).cloned()).next() else { return out };
    let s = Surd::sqrt(&(&m * &Rat::from(2)));
    for sg in [1i64, -1] {
        // y = (sg s +- sqrt(R)) / 2, R = -2m - 2p - sg (q/m) sqrt(2m)
        let k = -(&(&q / &m) * &Rat::from(sg));
        let rr = Surd { u: &(&m * &Rat::from(-2)) - &(&p * &Rat::from(2)) + &s.u * &k, v: &s.v * &k, t: s.t.clone() };
        let Ok(v) = rr.value() else { continue };
        if v.sign() < 0 {
            continue;
        }
        let root = rr.sqrt_expr();
        let half = num(Rat::frac(1, 2));
        let ss = mul(vec![int(sg), s.expr()]);
        out.push((add(vec![sh.clone(), mul(vec![half.clone(), add(vec![ss.clone(), root.clone()])])]), false));
        out.push((add(vec![sh.clone(), mul(vec![half, add(vec![ss, neg(&root)])])]), false));
    }
    out
}

/// Rigorous interval value of a closed form built from numbers, + * ^, Sqrt, Cos, ArcCos, Pi.
pub fn ball(e: &Expr, p: usize) -> Option<Ball> {
    match &**e {
        Node::Int(n) => Some(Ball::int(n, p)),
        Node::Rat(r) => Some(Ball::rat(r, p)),
        Node::Sym(s) if s.name() == "Pi" => Some(Ball::pi(p)),
        Node::Fn(..) => {
            let a = e.args();
            match (e.head_name()?, a) {
                ("Plus", _) => a.iter().try_fold(Ball::from_i64(0, p), |s, x| Some(s.add(&ball(x, p)?))),
                ("Times", _) => a.iter().try_fold(Ball::from_i64(1, p), |s, x| Some(s.mul(&ball(x, p)?))),
                ("Power", [b, x]) => {
                    let bb = ball(b, p)?;
                    let r = x.as_rat()?;
                    let k = r.den().to_u64()?;
                    let base = if k == 1 { bb } else { bb.root(k)? };
                    base.powi(r.num().to_i64()?)
                }
                ("Sqrt", [b]) => ball(b, p)?.sqrt(),
                ("Cos", [b]) => Some(ball(b, p)?.cos()),
                ("ArcCos", [b]) => ball(b, p)?.acos(),
                _ => None,
            }
        }
        _ => None,
    }
}
/// Exact value of a real radical expression (numbers, + * ^ with rational exponents, Sqrt,
/// CubeRoot, Surd, Root). Even roots of negative numbers are refused.
pub fn eval_real(e: &Expr) -> Res<RealAlg> {
    if let Some(r) = e.as_rat() {
        return Ok(RealAlg::rat(r));
    }
    let a = e.args();
    match (e.head_name(), a) {
        (Some("Plus"), _) => a.iter().try_fold(RealAlg::int(0), |s, x| s.add(&eval_real(x)?)),
        (Some("Times"), _) => a.iter().try_fold(RealAlg::int(1), |s, x| s.mul(&eval_real(x)?)),
        (Some("Power"), [b, x]) => {
            let Some(r) = x.as_rat() else { return unsupported("Only rational powers are algebraic.") };
            let b = eval_real(b)?;
            let k = r.den().to_u64().filter(|k| *k <= 64).ok_or_else(|| crate::budget::Refusal { kind: crate::budget::Kind::Unsupported, reason: "Root index too large.".into(), hint: None })?;
            let base = if k == 1 { b } else { b.nth_root(k as u32)? };
            base.powi(r.num().to_i64().unwrap_or(i64::MAX))
        }
        (Some("Sqrt"), [b]) => eval_real(b)?.sqrt(),
        (Some("CubeRoot"), [b]) => eval_real(b)?.nth_root(3),
        (Some("Surd"), [b, k]) => eval_real(b)?.nth_root(k.as_i64().filter(|k| (1..=64).contains(k)).unwrap_or(0) as u32),
        (Some("Root"), [f, k]) => {
            let (Some([body]), Some(k)) = (f.args_of("Function"), k.as_i64()) else { return unsupported("Not a Root object.") };
            let y = sym("\u{1}root");
            let cs = crate::formula::univariate_coeffs(&body.subst_raw(&call("Slot", vec![int(1)]), &y), &y)?;
            let rs = RealAlg::roots_of(&cs)?;
            let mut distinct: Vec<RealAlg> = rs.into_iter().map(|r| r.0).collect();
            distinct.dedup();
            distinct.get(k as usize - 1).cloned().ok_or_else(|| crate::budget::Refusal { kind: crate::budget::Kind::Unsupported, reason: "This Root object is not a real number.".into(), hint: None })
        }
        _ => unsupported(format!("{e} is not an exact real radical expression.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn roots(v: &[i64]) -> Vec<RealAlg> {
        RealAlg::roots(&ZPoly::from_i64(v)).unwrap().into_iter().map(|r| r.0).collect()
    }
    fn show(v: &[i64]) -> Vec<String> {
        roots(v).iter().map(|r| to_expr(r).to_string()).collect()
    }
    #[test]
    fn forms() {
        assert_eq!(show(&[-2, 0, 1]).len(), 2);
        let r = roots(&[-1, -1, 1]);
        assert_eq!(closed_form(&r[1]).unwrap().1, FormProof::Exact);
        let c = roots(&[-2, 0, 0, 1]);
        assert_eq!(closed_form(&c[0]).unwrap().1, FormProof::Exact);
        // casus irreducibilis: x^3 - 3x + 1 has three real roots
        let t = roots(&[1, -3, 0, 1]);
        assert_eq!(t.len(), 3);
        for x in &t {
            let (e, how) = closed_form(x).unwrap();
            assert_eq!(how, FormProof::Formula);
            assert!(e.to_string().contains("Cos"), "{e}");
        }
        // one real root: x^3 + x + 1
        let o = roots(&[1, 1, 0, 1]);
        assert!(closed_form(&o[0]).is_some());
        // denestable Cardano: x^3 - 6x - 9 = (x - 3)(x^2 + 3x + 3) is reducible; use x^3+3x-4: root 1
        // quartic with Ferrari: x^4 - 2x^2 + 4x ... ; biquadratic x^4 - 10x^2 + 1 = (sqrt2 + sqrt3) etc.
        let b = roots(&[1, 0, -10, 0, 1]);
        for x in &b {
            let (e, how) = closed_form(x).unwrap();
            assert_eq!(how, FormProof::Exact, "{e}");
        }
        assert_eq!(to_expr(&b[3]).to_string().matches("Sqrt").count(), 2);
        // degree 5: Root object
        let q = roots(&[-1, -1, 0, 0, 0, 1]);
        assert!(to_expr(&q[0]).to_string().starts_with("Root["));
    }
}
