//! Plain floating-point evaluation, used only to cross-check results and for estimates.
//! Nothing here can earn the status `Exact`.
use quod_expr::{Expr, Node};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct C(pub f64, pub f64);
macro_rules! ops { ($($T:ident $f:ident |$a:ident, $b:ident| $e:expr;)*) => {$(
    impl std::ops::$T for C { type Output = C; fn $f(self, o: C) -> C { let ($a, $b) = (self, o); $e } })*}
}
ops! {
    Add add |a, b| C(a.0 + b.0, a.1 + b.1);
    Sub sub |a, b| C(a.0 - b.0, a.1 - b.1);
    Mul mul |a, b| C(a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    Div div |a, b| { let m = b.0.abs().max(b.1.abs()); let b = C(b.0 / m, b.1 / m); let d = (b.0 * b.0 + b.1 * b.1) * m; C((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d) };
}
impl C {
    pub fn re(x: f64) -> C {
        C(x, 0.0)
    }
    pub fn abs(self) -> f64 {
        self.0.hypot(self.1)
    }
    pub fn exp(self) -> C {
        let r = self.0.exp();
        C(r * self.1.cos(), r * self.1.sin())
    }
    pub fn ln(self) -> C {
        C(self.abs().ln(), self.1.atan2(self.0))
    }
    pub fn scale(self, k: f64) -> C {
        C(self.0 * k, self.1 * k)
    }
    pub fn pow(self, e: C) -> C {
        if self.abs() == 0.0 {
            return if e.0 > 0.0 { C(0.0, 0.0) } else { C(if e.0 == 0.0 { 1.0 } else { f64::INFINITY }, 0.0) };
        }
        if e.1 == 0.0 && e.0.fract() == 0.0 && e.0.abs() < 200.0 {
            let (mut r, mut b, mut k) = (C::re(1.0), self, e.0.abs() as u32);
            while k > 0 {
                if k & 1 == 1 {
                    r = r * b;
                }
                b = b * b;
                k >>= 1;
            }
            return if e.0 < 0.0 { C::re(1.0) / r } else { r };
        }
        if self.1 == 0.0 && self.0 > 0.0 && e.1 == 0.0 {
            return C::re(self.0.powf(e.0));
        }
        (e * self.ln()).exp()
    }
    pub fn sqrt(self) -> C {
        self.pow(C::re(0.5))
    }
}
pub fn gamma(z: C) -> C {
    if z.0 < 0.5 {
        // reflection
        let s = sin(z.scale(PI));
        return C::re(PI) / (s * gamma(C(1.0 - z.0, -z.1)));
    }
    const G: [f64; 9] = [
        0.999_999_999_999_809_9, 676.5203681218851, -1259.1392167224028, 771.323_428_777_653_1, -176.615_029_162_140_6,
        12.507343278686905, -0.13857109526572012, 9.984_369_578_019_572e-6, 1.5056327351493116e-7,
    ];
    let z = C(z.0 - 1.0, z.1);
    let mut x = C::re(G[0]);
    for (i, g) in G.iter().enumerate().skip(1) {
        x = x + C::re(*g) / C(z.0 + i as f64, z.1);
    }
    let t = C(z.0 + 7.5, z.1);
    (C(z.0 + 0.5, z.1) * t.ln() - t).exp() * x.scale((2.0 * PI).sqrt())
}
fn ln_gamma(x: f64) -> f64 {
    // Stirling's series after stepping up to where it is accurate
    let (mut x, mut s) = (x, 0.0);
    while x < 12.0 {
        s -= x.ln();
        x += 1.0;
    }
    let y = 1.0 / (x * x);
    s + (x - 0.5) * x.ln() - x + 0.5 * (2.0 * PI).ln() + (1.0 / 12.0 - y * (1.0 / 360.0 - y * (1.0 / 1260.0 - y / 1680.0))) / x
}
/// ln|e| and the sign of a real product of powers and factorials that is too large or too
/// small part by part, such as k^k/k!.
fn logarithm(e: &Expr, env: &[(Expr, C)]) -> Option<(f64, f64)> {
    let real = |e: &Expr| eval(e, env).filter(|v| v.1 == 0.0 && v.0.is_finite()).map(|v| v.0);
    if let Some(fs) = e.args_of("Times") {
        return fs.iter().try_fold((0.0, 1.0), |a, f| logarithm(f, env).map(|b| (a.0 + b.0, a.1 * b.1)));
    }
    let (b, x) = e.base_exp();
    if !x.is_int(1) {
        let ((l, s), x) = (logarithm(&b, env)?, real(&x)?);
        let sign = if s > 0.0 { 1.0 } else if x.fract() == 0.0 { if x % 2.0 == 0.0 { 1.0 } else { -1.0 } } else { return None };
        return Some((l * x, sign));
    }
    let g = |x: f64| if x > 0.0 { Some(ln_gamma(x)) } else { None };
    match (e.head_name(), e.args()) {
        (Some("Factorial"), [x]) => Some((g(real(x)? + 1.0)?, 1.0)),
        (Some("Gamma"), [x]) => Some((g(real(x)?)?, 1.0)),
        (Some("Binomial"), [n, k]) => {
            let (n, k) = (real(n)?, real(k)?);
            Some((g(n + 1.0)? - g(k + 1.0)? - g(n - k + 1.0)?, 1.0))
        }
        _ => real(e).filter(|v| *v != 0.0).map(|v| (v.abs().ln(), v.signum())),
    }
}
/// `eval`, by logarithms where the parts leave the range of floating point.
pub fn eval_wide(e: &Expr, env: &[(Expr, C)]) -> Option<C> {
    let v = eval(e, env).filter(|v| v.0.is_finite() && v.1.is_finite());
    v.or_else(|| logarithm(e, env).map(|(l, s)| C::re(s * l.exp())).filter(|v| v.0.is_finite()))
}
pub fn sin(z: C) -> C {
    C(z.0.sin() * z.1.cosh(), z.0.cos() * z.1.sinh())
}
pub fn cos(z: C) -> C {
    C(z.0.cos() * z.1.cosh(), -z.0.sin() * z.1.sinh())
}
const B: [f64; 10] = [
    1.0 / 6.0, -1.0 / 30.0, 1.0 / 42.0, -1.0 / 30.0, 5.0 / 66.0, -691.0 / 2730.0, 7.0 / 6.0, -3617.0 / 510.0, 43867.0 / 798.0,
    -174611.0 / 330.0,
];
/// Hurwitz zeta for real s > 1 (or s < 1 by the same formula where it converges), a > 0.
pub fn hurwitz(s: f64, a: f64) -> f64 {
    let n = 20.0;
    let mut r: f64 = (0..20).map(|k| (a + k as f64).powf(-s)).sum();
    let x = a + n;
    r += x.powf(1.0 - s) / (s - 1.0) + 0.5 * x.powf(-s);
    let (mut p, mut f) = (s, 2.0);
    for (i, b) in B.iter().enumerate() {
        r += b / f * p * x.powf(-s - 2.0 * i as f64 - 1.0);
        let j = 2.0 * i as f64;
        p *= (s + j + 1.0) * (s + j + 2.0);
        f *= (j + 3.0) * (j + 4.0);
    }
    r
}
pub fn digamma(z: C) -> C {
    let (mut z, mut r) = (z, C::re(0.0));
    while z.0 < 12.0 {
        r = r - C::re(1.0) / z;
        z.0 += 1.0;
    }
    r = r + z.ln() - C::re(0.5) / z;
    let z2 = z * z;
    let mut p = z2;
    for (i, b) in B.iter().enumerate().take(8) {
        r = r - C::re(b / (2.0 * i as f64 + 2.0)) / p;
        p = p * z2;
    }
    r
}
pub fn polygamma(m: i64, x: f64) -> f64 {
    if m == 0 {
        return digamma(C::re(x)).0;
    }
    let f: f64 = (1..=m).map(|i| i as f64).product();
    let mut s = 0.0;
    let mut x = x;
    while x <= 0.0 {
        s += x.powi(-(m as i32) - 1);
        x += 1.0;
    }
    (if m % 2 == 0 { -f } else { f }) * (s + hurwitz(m as f64 + 1.0, x))
}
fn polylog(s: f64, z: C) -> Option<C> {
    let r = z.abs();
    if r > 1.0 + 1e-12 {
        return None;
    }
    if z.1 == 0.0 && (r - 1.0).abs() < 1e-12 {
        return if z.0 > 0.0 {
            if s > 1.0 { Some(C::re(hurwitz(s, 1.0))) } else { None }
        } else {
            // eta function by the difference of two Hurwitz values
            Some(C::re(if s == 1.0 { -std::f64::consts::LN_2 } else { -(hurwitz(s, 0.5) - hurwitz(s, 1.0)) * 2f64.powf(-s) }))
        };
    }
    let (mut p, mut t) = (z, C::re(0.0));
    for k in 1..400_000 {
        let q = p.scale((k as f64).powf(-s));
        t = t + q;
        if q.abs() < 1e-17 * (1.0 - r) * t.abs().max(1e-300) {
            return Some(t);
        }
        p = p * z;
    }
    None
}
/// Bessel J (sign = -1) or I (sign = 1) by the power series.
fn bessel(nu: f64, z: C, sign: f64) -> Option<C> {
    if z.abs() > 30.0 {
        return None;
    }
    let h = z.scale(0.5);
    let q = (h * h).scale(sign);
    let mut t = if nu == 0.0 { C::re(1.0) } else { h.pow(C::re(nu)) / gamma(C::re(nu + 1.0)) };
    let mut s = t;
    for k in 1..200 {
        t = (t * q).scale(1.0 / (k as f64 * (k as f64 + nu)));
        s = s + t;
        if t.abs() < 1e-18 * s.abs() {
            break;
        }
    }
    Some(s)
}
pub fn erf(z: C) -> Option<C> {
    if z.abs() > 5.5 {
        return if z.1 == 0.0 { Some(C::re(z.0.signum())) } else { None };
    }
    let (mut t, mut s) = (z, z);
    for k in 1..300 {
        t = (t * z * z).scale(-1.0 / k as f64);
        let u = t.scale(1.0 / (2.0 * k as f64 + 1.0));
        s = s + u;
        if u.abs() < 1e-18 * s.abs() {
            break;
        }
    }
    Some(s.scale(2.0 / PI.sqrt()))
}
fn pfq(a: &[C], b: &[C], z: C) -> Option<C> {
    let (mut t, mut s) = (C::re(1.0), C::re(1.0));
    for k in 0..200_000 {
        let k = k as f64;
        a.iter().for_each(|x| t = t * C(x.0 + k, x.1));
        b.iter().for_each(|x| t = t / C(x.0 + k, x.1));
        t = (t * z).scale(1.0 / (k + 1.0));
        s = s + t;
        if t.abs() <= 1e-17 * s.abs() {
            return Some(s);
        }
        if !s.abs().is_finite() {
            return None;
        }
    }
    None
}
/// E_1(x) for x > 0: power series, or a continued fraction for larger x.
fn e1(x: f64) -> f64 {
    if x < 2.0 {
        let (mut s, mut t) = (-0.577_215_664_901_532_9 - x.ln(), 1.0);
        for k in 1..60 {
            t *= -x / k as f64;
            s -= t / k as f64;
        }
        return s;
    }
    let f = (1..=200).rev().fold(0.0, |f, k| k as f64 / (1.0 + k as f64 / (x + f)));
    (-x).exp() / (x + f)
}
/// Evaluate with the given values for symbols.
pub fn eval(e: &Expr, env: &[(Expr, C)]) -> Option<C> {
    if let Some(v) = env.iter().find(|v| &v.0 == e) {
        return Some(v.1);
    }
    let one = C::re(1.0);
    let r = match e.node() {
        Node::Int(n) => C::re(n.to_f64()),
        Node::Rat(r) | Node::Dec(r, _) => C::re(r.to_f64()),
        Node::Real(x) => C::re(*x),
        Node::Sym(s) => match s.name() {
            "Pi" => C::re(PI),
            "E" => C::re(std::f64::consts::E),
            "I" => C(0.0, 1.0),
            "EulerGamma" => C::re(0.577_215_664_901_532_9),
            "Catalan" => C::re(0.915_965_594_177_219),
            "GoldenRatio" => C::re((1.0 + 5f64.sqrt()) / 2.0),
            _ => return None,
        },
        Node::Fn(h, a) => {
            if h.to_string() == "Derivative[1][Zeta]" {
                // central differences
                let x = eval(&a[0], env)?.0;
                let (e, g) = (1e-3, |t: f64| hurwitz(x + t, 1.0));
                return Some(C::re((8.0 * (g(e) - g(-e)) - g(2.0 * e) + g(-2.0 * e)) / (12.0 * e)));
            }
            let name = h.as_sym()?.name();
            if name == "RootSum" {
                return root_sum(a, env);
            }
            if name == "Piecewise" {
                for c in a.first()?.args() {
                    let [v, c] = c.args() else { return None };
                    if truth(c, env)? {
                        return eval(v, env);
                    }
                }
                return a.get(1).map_or(Some(C::re(0.0)), |d| eval(d, env));
            }
            if name == "HypergeometricPFQ" && a.len() == 3 {
                let v = |l: &Expr| l.args().iter().map(|x| eval(x, env)).collect::<Option<Vec<_>>>();
                return pfq(&v(&a[0])?, &v(&a[1])?, eval(&a[2], env)?);
            }
            let v: Vec<C> = a.iter().map(|x| eval(x, env)).collect::<Option<_>>()?;
            let x = v.first().copied()?;
            let int = |c: C| if c.1 == 0.0 && c.0.fract() == 0.0 { Some(c.0 as i64) } else { None };
            match (name, v.len()) {
                ("Plus", _) => v.iter().fold(C::re(0.0), |s, x| s + *x),
                ("Times", _) => v.iter().fold(one, |s, x| s * *x),
                ("Power", 2) => x.pow(v[1]),
                ("Sqrt", 1) => x.sqrt(),
                ("Exp", 1) => x.exp(),
                ("Log", 1) => x.ln(),
                ("Log", 2) => v[1].ln() / x.ln(),
                ("Sin", 1) => sin(x),
                ("Cos", 1) => cos(x),
                ("Tan", 1) => sin(x) / cos(x),
                ("Cot", 1) => cos(x) / sin(x),
                ("Sec", 1) => one / cos(x),
                ("Csc", 1) => one / sin(x),
                ("Sinh", 1) => (x.exp() - x.scale(-1.0).exp()).scale(0.5),
                ("Cosh", 1) => (x.exp() + x.scale(-1.0).exp()).scale(0.5),
                ("Tanh" | "Coth", 1) => {
                    let y = x.scale(-2.0).exp();
                    if name == "Tanh" { (one - y) / (one + y) } else { (one + y) / (one - y) }
                }
                ("ArcTan", 1) if x.1 == 0.0 => C::re(x.0.atan()),
                ("ArcTan", 1) => {
                    let i = C(0.0, 1.0);
                    ((one - i * x).ln() - (one + i * x).ln()) * C(0.0, 0.5)
                }
                ("ArcTanh", 1) => ((one + x).ln() - (one - x).ln()).scale(0.5),
                ("ArcSinh", 1) => (x + (x * x + one).sqrt()).ln(),
                ("ArcSin", 1) => {
                    let i = C(0.0, 1.0);
                    (i * x + (one - x * x).sqrt()).ln() * C(0.0, -1.0)
                }
                ("ArcCos", 1) => C::re(PI / 2.0) - eval(&Expr::call("ArcSin", vec![a[0].clone()]), env)?,
                ("Abs", 1) => C::re(x.abs()),
                ("Sign", 1) => C::re(if x.0 == 0.0 { 0.0 } else { x.0.signum() }),
                ("Floor", 1) => C::re(x.0.floor()),
                ("Gamma", 1) => gamma(x),
                ("Factorial", 1) => gamma(x + one),
                ("Binomial", 2) => {
                    if let (Some(n), Some(k)) = (int(x), int(v[1])) {
                        if n >= 0 {
                            return Some(C::re(crate::util::binomial(n, k).to_f64()));
                        }
                    }
                    gamma(x + one) / (gamma(v[1] + one) * gamma(x - v[1] + one))
                }
                ("Pochhammer", 2) => match int(v[1]).filter(|k| (0..2000).contains(k)) {
                    Some(k) => (0..k).fold(one, |s, i| s * (x + C::re(i as f64))),
                    None => gamma(x + v[1]) / gamma(x),
                },
                ("Beta", 2) => gamma(x) * gamma(v[1]) / gamma(x + v[1]),
                ("CatalanNumber", 1) => C::re(crate::util::binomial(2 * int(x)?, int(x)?).to_f64() / (x.0 + 1.0)),
                ("Fibonacci" | "LucasL", 1) => {
                    let g = (1.0 + 5f64.sqrt()) / 2.0;
                    let (n, s) = (int(x)?, if int(x)? % 2 == 0 { 1.0 } else { -1.0 });
                    let (p, q) = (g.powi(n as i32), s * g.powi(-n as i32));
                    C::re(if name == "LucasL" { p + q } else { (p - q) / 5f64.sqrt() })
                }
                ("AiryAi", 1) if x.abs() == 0.0 => C::re(0.355_028_053_887_817_24),
                ("AiryAiPrime", 1) if x.abs() == 0.0 => C::re(-0.258_819_403_792_806_8),
                ("AiryBi", 1) if x.abs() == 0.0 => C::re(0.614_926_627_446_000_7),
                ("AiryBiPrime", 1) if x.abs() == 0.0 => C::re(0.448_288_357_353_826_36),
                ("HarmonicNumber", 1) => digamma(x + one) + C::re(0.577_215_664_901_532_9),
                ("HarmonicNumber", 2) => C::re(hurwitz(v[1].0, 1.0) - hurwitz(v[1].0, x.0 + 1.0)),
                ("Zeta", 1) if x.1 == 0.0 && x.0 > 1.0 => C::re(hurwitz(x.0, 1.0)),
                ("Zeta", 2) if x.0 > 1.0 && v[1].0 > 0.0 => C::re(hurwitz(x.0, v[1].0)),
                ("PolyGamma", 1) => digamma(x),
                ("PolyGamma", 2) if int(x) == Some(0) => digamma(v[1]),
                ("PolyGamma", 2) if v[1].1 == 0.0 => C::re(polygamma(int(x)?, v[1].0)),
                ("PolyLog", 2) if x.1 == 0.0 => polylog(x.0, v[1])?,
                ("Erf", 1) => erf(x)?,
                ("Erfc", 1) => one - erf(x)?,
                ("Sech", 1) => one / cos(C(0.0, 1.0) * x),
                ("Csch", 1) => C(0.0, 1.0) / sin(C(0.0, 1.0) * x),
                ("ExpIntegralE", 2) if v[1].1 == 0.0 && v[1].0 > 0.0 && int(x) == Some(1) => C::re(e1(v[1].0)),
                ("Erfi", 1) => erf(C(0.0, 1.0) * x)? * C(0.0, -1.0),
                ("BesselJ", 2) if x.1 == 0.0 => bessel(x.0, v[1], -1.0)?,
                ("BesselI", 2) if x.1 == 0.0 => bessel(x.0, v[1], 1.0)?,
                ("EllipticK", 1) => {
                    let (mut p, mut q) = (one, (one - x).sqrt());
                    for _ in 0..40 {
                        (p, q) = ((p + q).scale(0.5), (p * q).sqrt());
                    }
                    C::re(PI / 2.0) / p
                }
                ("HeavisideTheta" | "UnitStep", 1) => C::re((x.0 >= 0.0) as i32 as f64),
                ("DiracDelta", _) if x.0 != 0.0 => C::re(0.0),
                ("Sinc", 1) => if x.abs() == 0.0 { one } else { sin(x) / x },
                _ => return None,
            }
        }
        _ => return None,
    };
    if r.0.is_nan() || r.1.is_nan() { None } else { Some(r) }
}
pub fn truth(e: &Expr, env: &[(Expr, C)]) -> Option<bool> {
    if e.is_sym("True") {
        return Some(true);
    }
    let a = e.args();
    match e.head_name()? {
        h @ ("Element" | "NotElement") if a.len() == 2 && a[1].is_sym("Integers") => {
            let x = eval(&a[0], env)?;
            Some((x.1 == 0.0 && x.0.fract() == 0.0) == (h == "Element"))
        }
        "And" => a.iter().try_fold(true, |s, x| Some(s && truth(x, env)?)),
        "Or" => a.iter().try_fold(false, |s, x| Some(s || truth(x, env)?)),
        h => {
            let v: Vec<f64> = a.iter().map(|x| eval(x, env).map(|c| c.0)).collect::<Option<_>>()?;
            Some(v.windows(2).all(|w| match h {
                "Less" => w[0] < w[1],
                "LessEqual" => w[0] <= w[1],
                "Greater" => w[0] > w[1],
                "GreaterEqual" => w[0] >= w[1],
                "Equal" => w[0] == w[1],
                "Unequal" => w[0] != w[1],
                _ => false,
            }))
        }
    }
}
fn root_sum(a: &[Expr], env: &[(Expr, C)]) -> Option<C> {
    let slot = Expr::call("Slot", vec![Expr::from(1)]);
    let body = |f: &Expr| f.args_of("Function").map(|v| v[0].clone());
    let (p, f) = (body(&a[0])?, body(&a[1])?);
    let mut ctx = crate::rf::Ctx::new(&[&slot]);
    let c: Vec<f64> = ctx.read(&p, &[])?.poly()?.univariate(0)?.iter().map(|c| c.to_f64()).collect();
    let roots = roots(&c);
    roots.iter().try_fold(C::re(0.0), |s, r| {
        let mut e2 = env.to_vec();
        e2.push((slot.clone(), *r));
        Some(s + eval(&f, &e2)?)
    })
}
/// All complex roots by Durand-Kerner iteration (lowest coefficient first).
pub fn roots(c: &[f64]) -> Vec<C> {
    let d = c.len() - 1;
    let lead = c[d];
    let f = |z: C| c.iter().rev().fold(C::re(0.0), |s, k| s * z + C::re(k / lead));
    let big = 1.0 + c[..d].iter().map(|x| (x / lead).abs()).fold(0.0, f64::max);
    let mut z: Vec<C> = (0..d).map(|i| C(0.0, 0.4 + 2.0 * PI * i as f64 / d as f64).exp().scale(big.min(3.0))).collect();
    for _ in 0..500 {
        let mut worst = 0f64;
        for i in 0..d {
            let q = (0..d).filter(|j| *j != i).fold(C::re(1.0), |s, j| s * (z[i] - z[j]));
            let w = f(z[i]) / q;
            z[i] = z[i] - w;
            worst = worst.max(w.abs());
        }
        if worst < 1e-15 * big {
            break;
        }
    }
    z
}
pub fn close(a: C, b: C, tol: f64) -> bool {
    (a - b).abs() <= tol * (1.0 + a.abs().max(b.abs()))
}
/// Integral over [a, b] by tanh-sinh quadrature.
pub fn integral(f: &dyn Fn(f64) -> Option<C>, a: f64, b: f64) -> Option<C> {
    let (c, h) = ((a + b) / 2.0, (b - a) / 2.0);
    let step = 1.0 / 32.0;
    let mut s = C::re(0.0);
    for i in -130i32..=130 {
        let t = i as f64 * step;
        let u = PI / 2.0 * t.sinh();
        let w = PI / 2.0 * t.cosh() / u.cosh().powi(2);
        // distance from the nearer end, computed without cancellation
        let gap = h * 2.0 / (1.0 + (2.0 * u.abs()).exp());
        let x = if u > 0.0 { b - gap } else if u < 0.0 { a + gap } else { c };
        if w < 1e-300 || gap <= 0.0 || x == a || x == b {
            continue;
        }
        s = s + f(x)?.scale(w);
    }
    Some(s.scale(h * step))
}

#[cfg(test)]
mod tests {
    use super::*;
    use quod_expr::parse;
    #[test]
    fn against_mpmath() {
        for (s, v) in [
            ("Gamma[1/3]", 2.678938534707747),
            ("PolyGamma[0,1/3]", -3.132033780020806),
            ("PolyGamma[1,1/4]", 17.19732915450711),
            ("PolyGamma[2,3/2]", -0.8287966442343199),
            ("Zeta[3]", 1.2020569031595942),
            ("PolyLog[2,-1]", -0.8224670334241132),
            ("PolyLog[3,1/2]", 0.5372131936080402),
            ("BesselJ[1,3]", 0.33905895852593646),
            ("BesselI[0,2]", 2.279585302336067),
            ("Erf[1/2]", 0.5204998778130465),
            ("EllipticK[1/2]", 1.8540746773013719),
            ("HypergeometricPFQ[{1/2,1/3},{2/3},1/2]", 1.18565146419742),
        ] {
            let x = eval(&parse(s).unwrap(), &[]).unwrap();
            assert!((x.0 - v).abs() < 2e-9 * v.abs().max(1.0), "{s}: {x:?}");
        }
        let i = integral(&|x| Some(C::re((-x).exp() * x)), 0.0, 1.0).unwrap();
        assert!((i.0 - (1.0 - 2.0 / std::f64::consts::E)).abs() < 1e-13, "{i:?}");
    }
}
