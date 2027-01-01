//! Numeric evaluation: fast complex floating point, and rigorous ball arithmetic.
use crate::arith::*;
use quod_expr::{Expr, Node};
use quod_num::{Ball, Rat};
use std::f64::consts::PI;

mod enclose;
mod quad;
mod sums;
pub use enclose::{cover, enclose_integral};
pub use sums::sum_infinite;
pub use quad::{integral, quad, NoQuad, Quad};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct C {
    pub re: f64,
    pub im: f64,
}
pub fn c(re: f64, im: f64) -> C {
    C { re, im }
}
impl C {
    pub fn add(self, o: C) -> C {
        c(self.re + o.re, self.im + o.im)
    }
    pub fn mul(self, o: C) -> C {
        if self.im == 0.0 && o.im == 0.0 {
            return c(self.re * o.re, 0.0);
        }
        c(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
    pub fn inv(self) -> C {
        if self.im == 0.0 {
            return c(1.0 / self.re, 0.0);
        }
        let d = self.re * self.re + self.im * self.im;
        c(self.re / d, -self.im / d)
    }
    pub fn scale(self, k: f64) -> C {
        c(self.re * k, self.im * k)
    }
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    fn exp(self) -> C {
        let m = self.re.exp();
        if self.im == 0.0 { c(m, 0.0) } else { c(m * self.im.cos(), m * self.im.sin()) }
    }
    fn ln(self) -> C {
        c(self.abs().ln(), if self.im == 0.0 && self.re >= 0.0 { 0.0 } else { self.im.atan2(self.re) })
    }
    fn sqrt(self) -> C {
        if self.im == 0.0 {
            return if self.re >= 0.0 { c(self.re.sqrt(), 0.0) } else { c(0.0, (-self.re).sqrt()) };
        }
        self.ln().scale(0.5).exp()
    }
    fn powi(self, n: i64) -> C {
        if self.im == 0.0 {
            return c(self.re.powi(n.clamp(-100_000, 100_000) as i32), 0.0);
        }
        let (mut b, mut r, mut e) = (if n < 0 { self.inv() } else { self }, c(1.0, 0.0), n.unsigned_abs());
        while e > 0 {
            if e & 1 == 1 {
                r = r.mul(b);
            }
            b = b.mul(b);
            e >>= 1;
        }
        r
    }
    pub fn pow(self, e: C) -> C {
        if e.im == 0.0 && e.re == e.re.trunc() && e.re.abs() < 1e6 {
            return self.powi(e.re as i64);
        }
        if self.im == 0.0 && e.im == 0.0 && self.re >= 0.0 {
            return c(self.re.powf(e.re), 0.0);
        }
        self.ln().mul(e).exp()
    }
    pub fn finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}
pub fn erf(x: f64) -> f64 {
    let a = x.abs();
    if a > 6.0 {
        return x.signum();
    }
    if a < 2.5 {
        let (mut t, mut s, mut n) = (x, x, 0.0);
        while t.abs() > 1e-17 * s.abs().max(1e-300) && n < 200.0 {
            n += 1.0;
            t *= -x * x / n;
            s += t / (2.0 * n + 1.0);
        }
        return s * 2.0 / PI.sqrt();
    }
    // Continued fraction for erfc
    let mut f = 0.0;
    for k in (1..=80).rev() {
        f = k as f64 / 2.0 / (a + f);
    }
    x.signum() * (1.0 - (-a * a).exp() / PI.sqrt() / (a + f))
}
pub fn gamma(x: f64) -> f64 {
    if x == x.trunc() && x > 0.0 && x < 171.0 {
        return (1..x as u64).fold(1.0, |a, k| a * k as f64);
    }
    if x < 0.5 {
        return PI / ((PI * x).sin() * gamma(1.0 - x));
    }
    const G: [f64; 9] = [
        0.999_999_999_999_809_9, 676.5203681218851, -1259.1392167224028, 771.323_428_777_653_1, -176.615_029_162_140_6,
        12.507343278686905, -0.13857109526572012, 9.984_369_578_019_572e-6, 1.5056327351493116e-7,
    ];
    let x = x - 1.0;
    let t = x + 7.5;
    let a = G.iter().enumerate().skip(1).fold(G[0], |a, (k, g)| a + g / (x + k as f64));
    (2.0 * PI).sqrt() * t.powf(x + 0.5) * (-t).exp() * a
}
/// Log[Gamma[x]] for x > 0, by Stirling's series from 12 on.
fn ln_gamma(x: f64) -> f64 {
    let (mut y, mut p) = (x, 1.0);
    while y < 12.0 {
        p *= y;
        y += 1.0;
    }
    let z = 1.0 / (y * y);
    (y - 0.5) * y.ln() - y + 0.5 * (2.0 * PI).ln() + (1.0 / 12.0 - z * (1.0 / 360.0 - z * (1.0 / 1260.0 - z * (1.0 / 1680.0 - z / 1188.0)))) / y - p.ln()
}

/// The real w with w E^w = z: branch 0 from -1 up, branch -1 from -1 down.
fn lambert(branch: i64, z: f64) -> Option<f64> {
    if z == 0.0 && branch == 0 { return Some(0.0); }
    let low = -(-1f64).exp();
    if !z.is_finite() || z < low || !(branch == 0 || branch == -1 && z < 0.0) { return None; }
    // Near -1/E both branches leave -1 like a square root
    let p = (2.0 * (z / -low + 1.0)).max(0.0).sqrt();
    let mut w = match branch { 0 if z > 3.0 => z.ln() - z.ln().ln(), 0 => p.min(1.0 + z.abs()) - 1.0, _ if z > -0.25 => (-z).ln() - (-(-z).ln()).ln(), _ => -1.0 - p };
    for _ in 0..60 {
        // Halley's step for w - z E^-w
        let t = z * (-w).exp();
        let (f, up) = (w - t, 1.0 + t);
        let d = f / (up + 0.5 * f * t / up);
        if !d.is_finite() { break; }
        w -= d;
        if d.abs() <= 1e-16 * (1.0 + w.abs()) { break; }
    }
    ((w * w.exp() - z).abs() <= 1e-13 * (z.abs() + 1e-300)).then_some(w)
}
/// Complex floating-point value with variables bound by `env`.
pub fn eval(e: &Expr, env: &[(Expr, C)]) -> Option<C> {
    let (h, a) = match e.node() {
        Node::Int(_) | Node::Rat(_) | Node::Real(_) | Node::Dec(..) => return Some(c(num_f64(e), 0.0)),
        Node::Sym(y) => {
            if let Some((_, v)) = env.iter().find(|(k, _)| k == e) {
                return Some(*v);
            }
            return Some(c(
                match y.name() {
                    "Pi" => PI,
                    "E" => std::f64::consts::E,
                    "I" => return Some(c(0.0, 1.0)),
                    "Degree" => PI / 180.0,
                    "EulerGamma" => 0.577_215_664_901_532_9,
                    "GoldenRatio" => 1.618_033_988_749_895,
                    "Catalan" => 0.915_965_594_177_219,
                    "Infinity" => f64::INFINITY,
                    _ => return None,
                },
                0.0,
            ));
        }
        Node::Str(_) => return None,
        Node::Fn(h, a) => (h.as_sym()?.name(), a),
    };
    let one = c(1.0, 0.0);
    let i = c(0.0, 1.0);
    match (h, a.len()) {
        ("ProductLog", 1 | 2) => {
            let branch = if a.len() == 2 { a[0].as_i64()? } else { 0 };
            let z = eval(a.last()?, env)?;
            return if z.im == 0.0 { lambert(branch, z.re).map(|w| c(w, 0.0)) } else { None };
        }
        ("Plus", _) => return a.iter().try_fold(c(0.0, 0.0), |s, x| Some(s.add(eval(x, env)?))),
        ("Times", _) => return a.iter().try_fold(one, |s, x| Some(s.mul(eval(x, env)?))),
        ("Power", 2) => {
            if a[0].is_sym("E") {
                return Some(eval(&a[1], env)?.exp());
            }
            let b = eval(&a[0], env)?;
            if a[1].as_rat().is_some_and(|r| r == Rat::frac(1, 2)) {
                return Some(b.sqrt());
            }
            return Some(b.pow(eval(&a[1], env)?));
        }
        ("Log", 2) => return Some(eval(&a[1], env)?.ln().mul(eval(&a[0], env)?.ln().inv())),
        ("If", 2 | 3) => {
            return eval(if truth(&a[0], env)? { &a[1] } else { a.get(2)? }, env);
        }
        ("Which", _) => {
            let k = a.chunks_exact(2).map(|p| truth(&p[0], env)).position(|t| t != Some(false))?;
            return truth(&a[2 * k], env).and_then(|_| eval(&a[2 * k + 1], env));
        }
        ("Piecewise", 1 | 2) => {
            for c in a[0].args_of("List")? {
                let [v, c] = c.args_of("List")? else { return None };
                if truth(c, env)? {
                    return eval(v, env);
                }
            }
            return a.get(1).map_or(Some(c(0.0, 0.0)), |r| eval(r, env));
        }
        ("Boole", 1) => return truth(&a[0], env).map(|b| c(b as i64 as f64, 0.0)),
        ("UnitStep", _) => {
            let v: Vec<f64> = a.iter().map(|x| real_at(x, env)).collect::<Option<_>>()?;
            return Some(c(v.iter().all(|x| *x >= 0.0) as i64 as f64, 0.0));
        }
        ("Quotient", 2) => return Some(c((real_at(&a[0], env)? / real_at(&a[1], env)?).floor(), 0.0)),
        ("Max" | "Min", _) => {
            let mut it = a.iter().map(|x| real_at(x, env));
            let first = it.next()??;
            return it.try_fold(first, |m, x| Some(if h == "Max" { m.max(x?) } else { m.min(x?) })).map(|v| c(v, 0.0));
        }
        ("Mod", 2) => {
            let (x, y) = (real_at(&a[0], env)?, real_at(&a[1], env)?);
            return Some(c(x - (x / y).floor() * y, 0.0));
        }
        ("Binomial", 2) => {
            let (n, k) = (real_at(&a[0], env)?, real_at(&a[1], env)?);
            return Some(c(gamma(n + 1.0) / gamma(k + 1.0) / gamma(n - k + 1.0), 0.0));
        }
        (_, 1) => {}
        _ => return None,
    }
    let x = eval(&a[0], env)?;
    let real = x.im == 0.0;
    let e2 = |x: C| (x.exp(), x.scale(-1.0).exp());
    let sinh = |x: C| { let (p, m) = e2(x); p.add(m.scale(-1.0)).scale(0.5) };
    let cosh = |x: C| { let (p, m) = e2(x); p.add(m).scale(0.5) };
    let sin = |x: C| if x.im == 0.0 { c(x.re.sin(), 0.0) } else { sinh(x.mul(i)).mul(c(0.0, -1.0)) };
    let cos = |x: C| if x.im == 0.0 { c(x.re.cos(), 0.0) } else { cosh(x.mul(i)) };
    let asinh = |x: C| if x.im == 0.0 { c(x.re.asinh(), 0.0) } else { x.add(x.mul(x).add(one).sqrt()).ln() };
    let atanh = |x: C| one.add(x).ln().add(one.add(x.scale(-1.0)).ln().scale(-1.0)).scale(0.5);
    Some(match h {
        "Sqrt" => x.sqrt(),
        "Exp" => x.exp(),
        "Log" => x.ln(),
        "Sin" => sin(x),
        "Cos" => cos(x),
        "Tan" => sin(x).mul(cos(x).inv()),
        "Cot" => cos(x).mul(sin(x).inv()),
        "Sec" => cos(x).inv(),
        "Csc" => sin(x).inv(),
        "Sinh" => if real { c(x.re.sinh(), 0.0) } else { sinh(x) },
        "Cosh" => if real { c(x.re.cosh(), 0.0) } else { cosh(x) },
        "Tanh" => if real { c(x.re.tanh(), 0.0) } else { sinh(x).mul(cosh(x).inv()) },
        "Sech" => cosh(x).inv(),
        "Csch" => sinh(x).inv(),
        "Coth" => cosh(x).mul(sinh(x).inv()),
        "ArcSin" => if real && x.re.abs() <= 1.0 { c(x.re.asin(), 0.0) } else { asinh(x.mul(i)).mul(c(0.0, -1.0)) },
        "ArcCos" => if real && x.re.abs() <= 1.0 { c(x.re.acos(), 0.0) } else {
            c(PI / 2.0, 0.0).add(asinh(x.mul(i)).mul(i))
        },
        "ArcTan" => if real { c(x.re.atan(), 0.0) } else { atanh(x.mul(i)).mul(c(0.0, -1.0)) },
        "ArcSinh" => asinh(x),
        "ArcCosh" => if real && x.re >= 1.0 { c(x.re.acosh(), 0.0) } else {
            x.add(x.add(one).sqrt().mul(x.add(c(-1.0, 0.0)).sqrt())).ln()
        },
        "ArcTanh" => if real && x.re.abs() < 1.0 { c(x.re.atanh(), 0.0) } else { atanh(x) },
        "Abs" => c(x.abs(), 0.0),
        "Erf" if real => c(erf(x.re), 0.0),
        "Gamma" if real => c(gamma(x.re), 0.0),
        "Factorial" if real => c(gamma(x.re + 1.0), 0.0),
        "Cbrt" if real => c(x.re.cbrt(), 0.0),
        "Sign" if real => c(if x.re == 0.0 { 0.0 } else { x.re.signum() }, 0.0),
        "Floor" if real => c(x.re.floor(), 0.0),
        "Ceiling" if real => c(x.re.ceil(), 0.0),
        "Round" if real => c(x.re.round_ties_even(), 0.0),
        "IntegerPart" if real => c(x.re.trunc(), 0.0),
        "FractionalPart" if real => c(x.re.fract(), 0.0),
        "Re" => c(x.re, 0.0),
        "Im" => c(x.im, 0.0),
        "Conjugate" => c(x.re, -x.im),
        _ => return None,
    })
}
fn real_at(e: &Expr, env: &[(Expr, C)]) -> Option<f64> {
    eval(e, env).filter(|v| v.im == 0.0).map(|v| v.re)
}
/// A comparison of real numbers, or a combination of them.
pub fn truth(e: &Expr, env: &[(Expr, C)]) -> Option<bool> {
    let a = e.args();
    let chain = |f: &dyn Fn(f64, f64) -> bool| {
        let v: Vec<f64> = a.iter().map(|t| real_at(t, env).filter(|v| v.is_finite() || is_infinite(t))).collect::<Option<_>>()?;
        Some(v.windows(2).all(|w| f(w[0], w[1])))
    };
    match e.head_name() {
        Some("Less") => chain(&|a, b| a < b),
        Some("LessEqual") => chain(&|a, b| a <= b),
        Some("Greater") => chain(&|a, b| a > b),
        Some("GreaterEqual") => chain(&|a, b| a >= b),
        // Rounded values tell equal from different only where they are the same or clearly not.
        Some(h @ ("Equal" | "Unequal")) if a.len() == 2 => {
            let (p, q) = (real_at(&a[0], env)?, real_at(&a[1], env)?);
            if p != q && (p - q).abs() < 1e-12 * (p.abs() + q.abs()) { None } else { Some((p == q) == (h == "Equal")) }
        }
        Some("And") => a.iter().try_fold(true, |s, t| Some(s & truth(t, env)?)),
        Some("Or") => a.iter().try_fold(false, |s, t| Some(s | truth(t, env)?)),
        Some("Not") => Some(!truth(a.first()?, env)?),
        None if e.is_sym("True") => Some(true),
        None if e.is_sym("False") => Some(false),
        _ => None,
    }
}
/// Real value as m 2^k, for quotients such as e^x/(1 + e^x)^2 whose parts overflow.
pub(crate) fn scaled(e: &Expr, x: &Expr, t: f64) -> Option<(f64, f64)> {
    let norm = |m: f64, k: f64| -> Option<(f64, f64)> {
        if m == 0.0 {
            return Some((0.0, 0.0));
        }
        if !m.is_finite() || !k.is_finite() {
            return None;
        }
        let d = m.abs().log2().floor();
        Some((m / 2f64.powf(d), k + d))
    };
    let expo = |u: f64| { let k = (u / std::f64::consts::LN_2).floor(); norm((u - k * std::f64::consts::LN_2).clamp(0.0, 1.0).exp(), k) };
    let plus = |a: (f64, f64), b: (f64, f64)| {
        let (a, b) = if b.0 == 0.0 || a.0 != 0.0 && a.1 >= b.1 { (a, b) } else { (b, a) };
        norm(a.0 + if b.0 == 0.0 { 0.0 } else { b.0 * 2f64.powf((b.1 - a.1).max(-1100.0)) }, a.1)
    };
    let small = |v: (f64, f64)| if v.1 < 1000.0 { Some(v.0 * 2f64.powf(v.1)) } else { None };
    let a = e.args();
    let sub = |t0: &Expr| scaled(t0, x, t);
    // Gamma overflows early, and what is made of it then need not show that.
    let steep = |e: &Expr| e.any(&mut |t| t.contains(x) && matches!(t.head_name(), Some("Gamma" | "Factorial" | "Binomial")));
    if let Some(v) = real_at(e, &[(x.clone(), c(t, 0.0))]).filter(|v| v.is_finite() && *v != 0.0 && !steep(e)) {
        return norm(v, 0.0);
    }
    if e.contains(x) && steep(e) {
        let up = |k: usize, by: f64| small(sub(&a[k])?).map(|u| u + by);
        match (e.head_name()?, a.len()) {
            ("Gamma" | "Factorial", 1) => {
                let u = up(0, if e.head_name() == Some("Gamma") { 0.0 } else { 1.0 })?;
                return if u > 0.0 { expo(ln_gamma(u)) } else { norm(gamma(u), 0.0) };
            }
            ("Binomial", 2) => {
                let (n, k) = (up(0, 1.0)?, up(1, 1.0)?);
                return if n > 0.0 && k > 0.0 && n - k + 1.0 > 0.0 { expo(ln_gamma(n) - ln_gamma(k) - ln_gamma(n - k + 1.0)) } else { None };
            }
            ("Log", 1) => {
                let (m, k) = sub(&a[0])?;
                return if m > 0.0 { norm(m.ln() + k * std::f64::consts::LN_2, 0.0) } else { None };
            }
            _ => {}
        }
    }
    if e == x {
        return Some((0.0, 0.0));
    }
    match (e.head_name()?, a.len()) {
        ("Plus", _) => a[1..].iter().try_fold(sub(&a[0])?, |s, u| plus(s, sub(u)?)),
        ("Times", _) => a[1..].iter().try_fold(sub(&a[0])?, |s, u| sub(u).and_then(|v| norm(s.0 * v.0, s.1 + v.1))),
        ("Power", 2) if a[0].is_sym("E") => expo(small(sub(&a[1])?)?),
        ("Power", 2) => {
            let ((m, k), n) = (sub(&a[0])?, small(sub(&a[1])?)?);
            let whole = n == n.trunc() && n.abs() < 1e15;
            if m == 0.0 || (m < 0.0 && !whole) {
                return if m == 0.0 && n > 0.0 { Some((0.0, 0.0)) } else { None };
            }
            let (r, k) = expo(n * (m.abs().ln() + k * std::f64::consts::LN_2))?;
            Some((if m < 0.0 && n % 2.0 != 0.0 { -r } else { r }, k))
        }
        ("Cosh" | "Sinh", 1) => {
            let u = small(sub(&a[0])?)?;
            let (m, k) = expo(u.abs())?;
            Some((if e.head_name() == Some("Sinh") { m * u.signum() } else { m }, k - 1.0))
        }
        _ => norm(real_at(e, &[(x.clone(), c(t, 0.0))])?, 0.0),
    }
}
pub fn at(e: &Expr, x: &Expr, v: f64) -> Option<f64> {
    let r = eval(e, &[(x.clone(), c(v, 0.0))])?;
    if r.re.is_finite() && r.im.abs() <= 1e-9 * (1.0 + r.re.abs()) { Some(r.re) } else { None }
}
/// Real floating-point value of a constant.
pub fn real(e: &Expr) -> Option<f64> {
    let v = eval(e, &[])?;
    if v.im.abs() <= 1e-14 * v.re.abs() && v.re.is_finite() { Some(v.re) } else { None }
}
pub fn unary_f64(h: &str, x: f64) -> Option<Expr> {
    if matches!(h, "Floor" | "Ceiling" | "Round" | "IntegerPart") {
        let y = match h { "Floor" => x.floor(), "Ceiling" => x.ceil(), "IntegerPart" => x.trunc(), _ => x.round_ties_even() };
        return Rat::from_f64(y).map(Expr::rat);
    }
    if h == "Sign" {
        return Some(i(if x == 0.0 { 0 } else { x.signum() as i64 }));
    }
    if !supported(h) && !matches!(h, "Gamma" | "Factorial") {
        return None;
    }
    let v = eval(&Expr::call(h, vec![Expr::real(x)]), &[])?;
    Some(complex_expr(v))
}
pub fn complex_expr(v: C) -> Expr {
    if v.im == 0.0 { Expr::real(v.re) } else { plus(vec![Expr::real(v.re), times(vec![Expr::real(v.im), s("I")])]) }
}
/// Is every function in e one that `eval` knows?
pub fn supported_at_all(e: &Expr) -> bool {
    !e.any(&mut |t| {
        t.head_name().is_some_and(|h| {
            !supported(h) && !matches!(h, "Plus" | "Times" | "Power" | "If" | "Which" | "Piecewise" | "List" | "Boole" | "UnitStep" | "IntegerPart" | "FractionalPart" | "Quotient" | "Equal" | "Unequal" | "Max" | "Min" | "Mod" | "Binomial" | "Gamma" | "Factorial" | "Sign" | "Cbrt" | "Floor" | "Ceiling"
                | "Round" | "Re" | "Im" | "Conjugate" | "Less" | "LessEqual" | "Greater" | "GreaterEqual" | "And" | "Or" | "Not")
        })
    })
}
pub fn supported(h: &str) -> bool {
    matches!(h, "Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc" | "ArcSin" | "ArcCos" | "ArcTan" | "Sinh" | "Cosh" | "Tanh" | "Sech" | "Csch" | "Coth"
        | "ArcSinh" | "ArcCosh" | "ArcTanh" | "Log" | "Exp" | "Sqrt" | "Erf" | "Abs")
}

/// Rigorous enclosure at precision p; None if undefined, complex, or unsupported.
pub fn ball(e: &Expr, env: &[(Expr, Ball)], p: usize) -> Option<Ball> {
    let (h, a) = match e.node() {
        Node::Int(_) | Node::Rat(_) => return Some(Ball::rat(&e.as_rat()?, p)),
        Node::Dec(r, _) => return Some(Ball::rat(r, p)),
        Node::Real(_) | Node::Str(_) => return None,
        Node::Sym(y) => {
            if let Some((_, v)) = env.iter().find(|(k, _)| k == e) {
                return Some(v.clone());
            }
            return match y.name() {
                "Pi" => Some(Ball::pi(p)),
                "E" => Ball::from_i64(1, p).exp(),
                "Degree" => Ball::pi(p).div(&Ball::from_i64(180, p)),
                "GoldenRatio" => Some(Ball::from_i64(1, p).add(&Ball::from_i64(5, p).sqrt()?).mul(&Ball::rat(&Rat::frac(1, 2), p))),
                _ => None,
            };
        }
        Node::Fn(h, a) => (h.as_sym()?.name(), a),
    };
    // Searches call this very often, and they have to stop when the work they were given is done
    if !quod_num::work::spend(20 * p as u64) {
        return None;
    }
    let b = |k: usize| ball(&a[k], env, p);
    // Sampling a function has no use for values beyond e^1000, and they are slow.
    let grow = |u: Ball| if !env.is_empty() && u.hi().shr(p) > quod_num::Int::from(1000) { None } else { u.exp() };
    let one = Ball::from_i64(1, p);
    let half = Ball::rat(&Rat::frac(1, 2), p);
    match (h, a.len()) {
        ("Plus", _) => a.iter().try_fold(Ball::from_i64(0, p), |s, x| Some(s.add(&ball(x, env, p)?))),
        ("Times", _) => a.iter().try_fold(one, |s, x| Some(s.mul(&ball(x, env, p)?))),
        ("Power", 2) => {
            if a[0].is_sym("E") {
                return grow(b(1)?);
            }
            let x = b(0)?;
            if let Some(r) = a[1].as_rat() {
                let n = r.num().to_i64()?;
                if r.is_int() {
                    return x.powi(n);
                }
                let d = r.den().to_u64()?;
                return if d <= 64 { x.root(d)?.powi(n) } else { grow(x.ln()?.mul(&b(1)?)) };
            }
            grow(x.ln()?.mul(&b(1)?))
        }
        ("Sqrt", 1) => b(0)?.sqrt(),
        ("Exp", 1) => grow(b(0)?),
        ("Log", 1) => b(0)?.ln(),
        ("Sin", 1) => Some(b(0)?.sin()),
        ("Cos", 1) => Some(b(0)?.cos()),
        ("Tan", 1) => b(0).and_then(|x| x.sin().div(&x.cos())),
        ("Cot", 1) => b(0).and_then(|x| x.cos().div(&x.sin())),
        ("Sec", 1) => b(0)?.cos().inv(),
        ("Csc", 1) => b(0)?.sin().inv(),
        ("ArcTan", 1) => Some(b(0)?.atan()),
        ("ArcSin", 1) => b(0)?.asin(),
        ("ArcCos", 1) => b(0)?.acos(),
        ("Sinh" | "Cosh" | "Tanh" | "Sech" | "Csch" | "Coth", 1) => {
            let x = b(0)?;
            let (u, v) = (grow(x.clone())?, grow(x.neg())?);
            match h {
                "Sinh" => Some(u.sub(&v).mul(&half)),
                "Cosh" => Some(u.add(&v).mul(&half)),
                "Sech" => u.add(&v).mul(&half).inv(),
                "Csch" => u.sub(&v).mul(&half).inv(),
                "Coth" => u.add(&v).div(&u.sub(&v)),
                _ => u.sub(&v).div(&u.add(&v)),
            }
        }
        ("ArcSinh", 1) => {
            let x = b(0)?;
            x.add(&x.powi(2)?.add(&one).sqrt()?).ln()
        }
        ("ArcCosh", 1) => {
            let x = b(0)?;
            x.add(&x.powi(2)?.sub(&one).sqrt()?).ln()
        }
        ("ArcTanh", 1) => {
            let x = b(0)?;
            Some(one.add(&x).div(&one.sub(&x))?.ln()?.mul(&half))
        }
        ("Erf", 1) => b(0)?.erf(),
        ("Abs", 1) => {
            let x = b(0)?;
            match x.sign() {
                Some(v) if v < 0 => Some(x.neg()),
                Some(_) => Some(x),
                None => x.powi(2)?.sqrt(),
            }
        }
        _ if crate::cases::is_case(e) => ball(&crate::cases::resolve(e, &crate::cases::Within(env, p), 0)?, env, p),
        _ => None,
    }
}
pub fn ball_const(e: &Expr, p: usize) -> Option<Ball> {
    ball(e, &[], p)
}
/// Proven sign of a real constant. A nonzero value is separated from zero by ball
/// arithmetic; zero is reported only when the checker proves it.
pub fn sign(e: &Expr) -> Option<i32> {
    if let Some(r) = e.as_rat() {
        return Some(r.num().signum());
    }
    if let Node::Real(x) = e.node() {
        return Some(if *x == 0.0 { 0 } else { x.signum() as i32 });
    }
    if let Node::Dec(r, _) = e.node() {
        return Some(r.num().signum());
    }
    if e.is_sym("Pi") || e.is_sym("E") {
        return Some(1);
    }
    for p in [80, 300] {
        if let Some(v) = ball(e, &[], p)?.sign() {
            return Some(v);
        }
    }
    if quod_check::prove_zero(e) {
        return Some(0);
    }
    ball(e, &[], 3000)?.sign()
}
/// Like `sign`, but None quickly for anything containing variables.
pub fn sign_real(e: &Expr) -> Option<i32> {
    if e.is_number() || e.variables().is_empty() { sign(e) } else { None }
}
/// Decimal value with guaranteed digits, if it is found for a tenth of what a question may cost.
pub fn digits(e: &Expr, n: usize) -> Option<Expr> {
    let (v, stopped) = quod_num::work::limited(300_000_000, || find_digits(e, n));
    v.filter(|_| stopped.is_none())
}
fn find_digits(e: &Expr, n: usize) -> Option<Expr> {
    // These balls count places after the point, so for a small number the first digits stand far behind it. How far is known
    // well enough from machine numbers. What is still not there after a few more tries is 0, or as good as.
    let far = scaled(e, &Expr::list(vec![]), 0.0).map_or(0.0, |v| (-v.1).max(0.0));
    let mut p = n * 10 / 3 + 40 + far.min(1e6) as usize;
    for _ in 0..8 {
        if let Some(r) = ball(e, &[], p)?.round_digits(n) {
            return Some(if r.is_zero() { i(0) } else { Expr::dec(r, n as u32) });
        }
        p *= 2;
        if p > 4_000_000 {
            break;
        }
    }
    None
}
/// (real part, imaginary part) of an expression built by field operations and exponentials
/// from i and parts that are provably real. Variables are real.
pub fn complex_parts(e: &Expr) -> Option<(Expr, Expr)> {
    if !e.contains(&s("I")) {
        let constant = e.variables().is_empty() && (e.is_number() || real(e).is_some());
        return if constant || crate::funcs::bounds(e).is_some() { Some((e.clone(), i(0))) } else { None };
    }
    if e.is_sym("I") {
        return Some((i(0), i(1)));
    }
    match e.head_name()? {
        "Plus" => {
            let (mut a, mut b) = (vec![], vec![]);
            for t in e.args() {
                let (x, y) = complex_parts(t)?;
                a.push(x);
                b.push(y);
            }
            Some((plus(a), plus(b)))
        }
        "Times" => e.args().iter().try_fold((i(1), i(0)), |(a, b), t| {
            let (x, y) = complex_parts(t)?;
            Some((sub(&mul(&a, &x), &mul(&b, &y)), add(&mul(&a, &y), &mul(&b, &x))))
        }),
        "Power" => {
            let (b, x) = (&e.args()[0], &e.args()[1]);
            if b.is_sym("E") {
                let (r, t) = complex_parts(x)?;
                let m = exp(&r);
                return Some((mul(&m, &f("Cos", &t)), mul(&m, &f("Sin", &t))));
            }
            let n = x.as_i64().filter(|n| n.abs() <= 64)?;
            let (p, r) = complex_parts(b)?;
            let (mut a, mut c) = (i(1), i(0));
            for _ in 0..n.abs() {
                (a, c) = (sub(&mul(&a, &p), &mul(&c, &r)), add(&mul(&a, &r), &mul(&c, &p)));
            }
            let ex = |e: &Expr| crate::simplify::expand(e);
            let (a, c) = (ex(&a), ex(&c));
            if n < 0 {
                let d = ex(&add(&powi(&a, 2), &powi(&c, 2)));
                return Some((div(&a, &d), neg(&div(&c, &d))));
            }
            Some((a, c))
        }
        _ => None,
    }
}
/// Do two expressions agree at many sample points? Some(count) if they never disagree.
pub fn agree(a: &Expr, b: &Expr) -> Option<usize> {
    let d = sub(a, b);
    let mut vars = d.variables();
    for v in a.variables().into_iter().chain(b.variables()) {
        if !vars.contains(&v) {
            vars.push(v);
        }
    }
    let mut seed = 0x2545F4914F6CDD1Du64;
    let mut n = 0;
    for k in 0..60 {
        let env: Vec<(Expr, C)> = vars
            .iter()
            .map(|v| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let u = (seed >> 11) as f64 / (1u64 << 53) as f64;
                (v.clone(), c(if k % 2 == 0 { u * 2.0 + 0.05 } else { u * 8.0 - 4.0 }, 0.0))
            })
            .collect();
        let (Some(x), Some(y)) = (eval(a, &env), eval(b, &env)) else { return None };
        if !x.finite() || !y.finite() {
            continue;
        }
        let err = x.add(y.scale(-1.0)).abs();
        if err > 1e-7 * (1.0 + x.abs() + y.abs()) {
            return None;
        }
        n += 1;
        if vars.is_empty() {
            return Some(1);
        }
    }
    if n >= 8 { Some(n) } else { None }
}

#[cfg(test)]
mod tests {
    use super::lambert;
    #[test]
    fn product_logarithm_undoes_w_times_e_to_the_w() {
        for k in -79..400 {
            let w = k as f64 / 80.0;
            let got = lambert(0, w * w.exp()).unwrap();
            assert!((got - w).abs() < 1e-7 * (1.0 + w.abs()), "{w} {got}");
            let (v, z) = (-1.0 - (k + 80) as f64 / 40.0, |v: f64| v * v.exp());
            let got = lambert(-1, z(v)).unwrap();
            assert!((got - v).abs() < 1e-7 * v.abs(), "{v} {got}");
        }
        assert_eq!(lambert(0, -0.4), None);
        assert_eq!(lambert(-1, 1.0), None);
        assert!((lambert(0, 1.0).unwrap() - 0.567_143_290_409_783_8).abs() < 1e-15);
    }
}
