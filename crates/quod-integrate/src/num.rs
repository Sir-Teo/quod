//! Machine-precision complex evaluation, used only to pick signs and as the fallback check.
use quod_expr::{Expr, Node};
use quod_num::Rat;
use std::f64::consts::PI;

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
    pub fn sub(self, o: C) -> C {
        c(self.re - o.re, self.im - o.im)
    }
    pub fn mul(self, o: C) -> C {
        c(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
    pub fn scale(self, k: f64) -> C {
        c(self.re * k, self.im * k)
    }
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    pub fn inv(self) -> C {
        if self.im == 0.0 {
            return c(1.0 / self.re, 0.0);
        }
        let d = self.re * self.re + self.im * self.im;
        c(self.re / d, -self.im / d)
    }
    pub fn exp(self) -> C {
        let e = self.re.exp();
        if self.im == 0.0 { c(e, 0.0) } else { c(e * self.im.cos(), e * self.im.sin()) }
    }
    pub fn ln(self) -> C {
        c(self.abs().ln(), if self.im == 0.0 && self.re >= 0.0 { 0.0 } else { self.im.atan2(self.re) })
    }
    pub fn sqrt(self) -> C {
        if self.im == 0.0 {
            return if self.re >= 0.0 { c(self.re.sqrt(), 0.0) } else { c(0.0, (-self.re).sqrt()) };
        }
        let r = self.abs();
        let a = ((r + self.re.abs()) / 2.0).sqrt();
        let b = self.im.abs() / (2.0 * a);
        let (p, m) = if self.re >= 0.0 { (a, b) } else { (b, a) };
        c(p, if self.im < 0.0 { -m } else { m })
    }
    fn powi(self, n: i64) -> C {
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
    pub fn is_real(self) -> bool {
        self.finite() && self.im.abs() <= 1e-10 * (1e-3 + self.re.abs())
    }
}
const ONE: C = C { re: 1.0, im: 0.0 };
const I: C = C { re: 0.0, im: 1.0 };

pub fn constant(n: &str) -> Option<C> {
    Some(match n {
        "Pi" => c(PI, 0.0),
        "E" => c(std::f64::consts::E, 0.0),
        "I" => I,
        "EulerGamma" => c(0.577_215_664_901_532_9, 0.0),
        "GoldenRatio" => c(1.618_033_988_749_895, 0.0),
        "Catalan" => c(0.915_965_594_177_219, 0.0),
        "Degree" => c(PI / 180.0, 0.0),
        _ => return None,
    })
}
/// How special-function values are treated: as opaque quantities that depend only on their
/// arguments (enough to check an identity between derivatives), or not at all.
fn opaque(h: &str, a: &[C]) -> C {
    let mut s = h.bytes().fold(0xcbf2_9ce4_8422_2325u64, |s, b| (s ^ b as u64).wrapping_mul(0x100_0000_01b3));
    for v in a {
        for t in [v.re, v.im] {
            // round so that equal arguments computed two ways still agree
            let k = if t.abs() < 1e-9 { 0 } else { (t * 1e6 / 10f64.powi(t.abs().log10().floor() as i32)).round() as i64 };
            s = (s ^ k as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23);
        }
    }
    c(0.5 + (s % 100_003) as f64 / 100_003.0, 0.0)
}
/// Value of e; unknown symbols come from `env`.
pub fn eval(e: &Expr, env: &[(Expr, f64)]) -> Option<C> {
    let (h, a) = match &**e {
        Node::Int(n) => return Some(c(n.to_f64(), 0.0)),
        Node::Rat(r) | Node::Dec(r, _) => return Some(c(r.to_f64(), 0.0)),
        Node::Real(x) => return Some(c(*x, 0.0)),
        Node::Str(_) => return None,
        Node::Sym(y) => {
            return env.iter().find(|(k, _)| k == e).map(|(_, v)| c(*v, 0.0)).or_else(|| constant(y.name()));
        }
        Node::Fn(h, a) => (h.as_sym()?.name(), a),
    };
    match (h, a.len()) {
        ("Plus", _) => return a.iter().try_fold(c(0.0, 0.0), |s, x| Some(s.add(eval(x, env)?))),
        ("Times", _) => return a.iter().try_fold(ONE, |s, x| Some(s.mul(eval(x, env)?))),
        ("Power", 2) => {
            if a[0].is_sym("E") {
                return Some(eval(&a[1], env)?.exp());
            }
            let b = eval(&a[0], env)?;
            if a[1].as_rat().is_some_and(|r| r == Rat::frac(1, 2)) {
                return Some(b.sqrt());
            }
            if a[1].as_rat().is_some_and(|r| r == Rat::frac(-1, 2)) {
                return Some(b.sqrt().inv());
            }
            return Some(b.pow(eval(&a[1], env)?));
        }
        _ => {}
    }
    if crate::ops::SPECIAL.contains(&h) {
        let v: Option<Vec<C>> = a.iter().map(|x| eval(x, env)).collect();
        return Some(opaque(h, &v?));
    }
    if a.len() != 1 {
        return None;
    }
    unary(h, eval(&a[0], env)?)
}
pub fn unary(h: &str, x: C) -> Option<C> {
    let real = x.im == 0.0;
    let ex = |x: C| (x.exp(), x.scale(-1.0).exp());
    let sinh = |x: C| if x.im == 0.0 { c(x.re.sinh(), 0.0) } else { let (p, m) = ex(x); p.sub(m).scale(0.5) };
    let cosh = |x: C| if x.im == 0.0 { c(x.re.cosh(), 0.0) } else { let (p, m) = ex(x); p.add(m).scale(0.5) };
    let sin = |x: C| if x.im == 0.0 { c(x.re.sin(), 0.0) } else { sinh(x.mul(I)).mul(c(0.0, -1.0)) };
    let cos = |x: C| if x.im == 0.0 { c(x.re.cos(), 0.0) } else { cosh(x.mul(I)) };
    let asinh = |x: C| if x.im == 0.0 { c(x.re.asinh(), 0.0) } else { x.add(x.mul(x).add(ONE).sqrt()).ln() };
    let atanh = |x: C| {
        if x.im == 0.0 && x.re.abs() < 1.0 {
            return c(x.re.atanh(), 0.0);
        }
        ONE.add(x).ln().sub(ONE.sub(x).ln()).scale(0.5)
    };
    let asin = |x: C| {
        if x.im == 0.0 && x.re.abs() <= 1.0 { c(x.re.asin(), 0.0) } else { asinh(x.mul(I)).mul(c(0.0, -1.0)) }
    };
    let acos = |x: C| {
        if x.im == 0.0 && x.re.abs() <= 1.0 { c(x.re.acos(), 0.0) } else { c(PI / 2.0, 0.0).sub(asin(x)) }
    };
    let atan = |x: C| if x.im == 0.0 { c(x.re.atan(), 0.0) } else { atanh(x.mul(I)).mul(c(0.0, -1.0)) };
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
        "Sinh" => sinh(x),
        "Cosh" => cosh(x),
        "Tanh" => if real { c(x.re.tanh(), 0.0) } else { sinh(x).mul(cosh(x).inv()) },
        "ArcSin" => asin(x),
        "ArcCos" => acos(x),
        "ArcTan" => atan(x),
        "ArcCot" => atan(x.inv()),
        "ArcSec" => acos(x.inv()),
        "ArcCsc" => asin(x.inv()),
        "ArcSinh" => asinh(x),
        "ArcCosh" => x.add(x.add(ONE).sqrt().mul(x.sub(ONE).sqrt())).ln(),
        "ArcTanh" => atanh(x),
        "ArcCoth" => atanh(x.inv()),
        "Abs" => c(x.abs(), 0.0),
        "Sign" if real => c(if x.re == 0.0 { 0.0 } else { x.re.signum() }, 0.0),
        "Floor" if real => c(x.re.floor(), 0.0),
        _ => return None,
    })
}
/// Real value at one point, if it is real and finite.
pub fn real(e: &Expr, env: &[(Expr, f64)]) -> Option<f64> {
    eval(e, env).filter(|v| v.is_real()).map(|v| v.re)
}
