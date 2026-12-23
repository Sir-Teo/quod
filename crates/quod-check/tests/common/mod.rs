//! Complex floating point with a running error bound, written only for these tests. A value
//! that cannot be trusted (a pole, a branch cut within the error, an unknown function) is None.
#![allow(dead_code)]
use quod_expr::{Expr, Node};
use std::f64::consts::PI;

const EPS: f64 = 4e-16;

/// re + im i, each known to within its error. `im == 0 && ei == 0` means exactly real.
#[derive(Clone, Copy, Debug)]
pub struct C {
    pub re: f64,
    pub im: f64,
    pub er: f64,
    pub ei: f64,
}
pub fn real(x: f64) -> C {
    C { re: x, im: 0.0, er: 0.0, ei: 0.0 }
}
const I: C = C { re: 0.0, im: 1.0, er: 0.0, ei: 0.0 };
fn near(re: f64, er: f64) -> C {
    C { re, im: 0.0, er: er + EPS * re.abs(), ei: 0.0 }
}
type V = Option<C>;
impl C {
    pub fn is_real(self) -> bool {
        self.im == 0.0 && self.ei == 0.0
    }
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    pub fn err(self) -> f64 {
        self.er + self.ei
    }
    fn exact(self) -> bool {
        self.err() == 0.0
    }
    fn ok(self) -> V {
        let fine = [self.re, self.im, self.er, self.ei].iter().all(|v| v.is_finite()) && self.abs() < 1e100;
        if fine { Some(self) } else { None }
    }
    pub fn add(self, o: C) -> C {
        let (re, im) = (self.re + o.re, self.im + o.im);
        let slack = |a: f64, b: f64, s: f64| if a == 0.0 || b == 0.0 { 0.0 } else { EPS * (s.abs() + a.abs() * 0.5) };
        C { re, im, er: self.er + o.er + slack(self.re, o.re, re), ei: self.ei + o.ei + slack(self.im, o.im, im) }
    }
    pub fn neg(self) -> C {
        C { re: -self.re, im: -self.im, ..self }
    }
    pub fn mul(self, o: C) -> C {
        if self.is_real() && o.is_real() {
            let whole = |c: C| c.er == 0.0 && c.re.fract() == 0.0 && c.re.abs() < 1e6;
            let e = self.re.abs() * o.er + o.re.abs() * self.er + self.er * o.er;
            return if whole(self) && whole(o) { real(self.re * o.re) } else { near(self.re * o.re, e) };
        }
        let e = self.abs() * o.err() + o.abs() * self.err() + self.err() * o.err() + 2.0 * EPS * self.abs() * o.abs();
        C { re: self.re * o.re - self.im * o.im, im: self.re * o.im + self.im * o.re, er: e, ei: e }
    }
    fn inv(self) -> V {
        let (a, e) = (self.abs(), self.err());
        if a <= 4.0 * e || a == 0.0 {
            return None;
        }
        if self.is_real() {
            return near(1.0 / self.re, 2.0 * e / (a * a)).ok();
        }
        let r = 2.0 * e / (a * a) + 4.0 * EPS / a;
        C { re: self.re / a / a, im: -self.im / a / a, er: r, ei: r }.ok()
    }
    fn exp(self) -> V {
        let m = self.re.exp();
        if m < 1e-100 {
            return None; // zero only by underflow
        }
        if self.is_real() {
            return near(m, m * self.er * 1.1 + m * EPS * self.re.abs()).ok().filter(|_| self.er < 0.1);
        }
        let e = m * (self.err() * 1.5 + EPS * (2.0 + self.re.abs() + self.im.abs()));
        C { re: m * self.im.cos(), im: m * self.im.sin(), er: e, ei: e }.ok().filter(|_| self.err() < 0.1)
    }
    fn ln(self) -> V {
        let (a, e) = (self.abs(), self.err());
        if a <= 4.0 * e || a == 0.0 {
            return None;
        }
        let r = 2.0 * e / a;
        if self.is_real() {
            let im = if self.re < 0.0 { PI } else { 0.0 };
            return Some(C { re: a.ln(), im, er: r + EPS * (1.0 + a.ln().abs()), ei: if im == 0.0 { 0.0 } else { EPS } });
        }
        if self.re < 0.0 && self.im.abs() <= 2.0 * self.ei + 1e-13 * a {
            return None; // which side of the cut?
        }
        Some(C { re: a.ln(), im: self.im.atan2(self.re), er: r + EPS * (1.0 + a.ln().abs()), ei: r + 4.0 * EPS })
    }
    fn powi(self, n: i64) -> V {
        if n == 0 {
            return if self.abs() > 2.0 * self.err() { Some(real(1.0)) } else { None };
        }
        let (mut b, mut r, mut e) = (self, real(1.0), n.unsigned_abs());
        while e > 0 {
            if e & 1 == 1 {
                r = r.mul(b).ok()?;
            }
            e >>= 1;
            if e > 0 {
                b = b.mul(b).ok()?;
            }
        }
        if n < 0 { r.inv() } else { Some(r) }
    }
    pub fn pow(self, n: C) -> V {
        if n.is_real() && n.exact() && n.re.fract() == 0.0 && n.re.abs() < 1000.0 {
            return self.powi(n.re as i64);
        }
        if self.abs() == 0.0 && self.exact() {
            return if n.re > n.er { Some(real(0.0)) } else { None };
        }
        if self.is_real() && self.re > 4.0 * self.er && n.is_real() {
            let v = self.re.powf(n.re);
            let l = self.re.ln().abs();
            if v < 1e-100 {
                return None;
            }
            return near(v, v * (2.0 * n.re.abs() * self.er / self.re + 1.5 * l * n.er + EPS * (1.0 + l * n.re.abs()))).ok().filter(|_| n.er * l < 0.1);
        }
        n.mul(self.ln()?).exp()
    }
    fn half(self) -> C {
        self.mul(real(0.5))
    }
    /// ((e^z - e^-z)/2, (e^z + e^-z)/2)
    fn hyp(self) -> Option<(C, C)> {
        let (p, m) = (self.exp()?, self.neg().exp()?);
        Some((p.add(m.neg()).half(), p.add(m).half()))
    }
    fn trig(self) -> Option<(C, C)> {
        if self.is_real() {
            let e = self.er + EPS * self.re.abs();
            return Some((near(self.re.sin(), e), near(self.re.cos(), e))).filter(|_| self.er < 0.1 && self.re.abs() < 1e6);
        }
        let (s, c) = self.mul(I).hyp()?;
        Some((s.mul(I.neg()), c))
    }
    fn asin(self) -> V {
        let r = real(1.0).add(self.mul(self).neg());
        if self.is_real() && self.exact() && self.re.abs() <= 1.0 {
            return Some(near(self.re.asin(), EPS));
        }
        if r.abs() < 1e-6 {
            return None;
        }
        if self.is_real() && self.re.abs() < 1.0 {
            return Some(near(self.re.asin(), 2.0 * self.er / r.re.sqrt()));
        }
        // On the real axis beyond 1, 1 - z^2 is exactly real, so the root lands on i |..|
        self.mul(I).add(r.pow(real(0.5))?).ln().map(|v| v.mul(I.neg()))
    }
    fn atan(self) -> V {
        if self.is_real() {
            return Some(near(self.re.atan(), self.er));
        }
        let iz = self.mul(I);
        let (p, m) = (real(1.0).add(iz.neg()).ln()?, real(1.0).add(iz).ln()?);
        Some(p.add(m.neg()).mul(I).half())
    }
    fn asinh(self) -> V {
        if self.is_real() {
            return Some(near(self.re.asinh(), self.er));
        }
        self.mul(I).asin().map(|v| v.mul(I.neg()))
    }
    fn atanh(self) -> V {
        let (p, m) = (real(1.0).add(self).ln()?, real(1.0).add(self.neg()).ln()?);
        Some(p.add(m.neg()).half())
    }
    fn modulus(self) -> C {
        if self.is_real() { C { re: self.re.abs(), ..self } } else { near(self.abs(), self.err()) }
    }
}
/// Gamma for real arguments away from its poles.
fn gamma(z: C) -> V {
    fn g(x: f64) -> f64 {
        if x == x.trunc() && x > 0.0 && x < 100.0 {
            return (1..x as u64).fold(1.0, |a, k| a * k as f64);
        }
        if x < 0.5 {
            return PI / ((PI * x).sin() * g(1.0 - x));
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
    let pole = z.re < 0.5 && (z.re - z.re.round()).abs() < 1e-3;
    if !z.is_real() || pole || z.re.abs() > 60.0 || z.er > 1e-4 {
        return None;
    }
    let v = g(z.re);
    near(v, v.abs() * (2000.0 * z.er + 1e-11)).ok()
}
fn erf(z: C) -> V {
    if !z.is_real() || z.re.abs() > 3.0 {
        return None;
    }
    let (x, mut t, mut s) = (z.re, z.re, z.re);
    for n in 1..120 {
        t *= -x * x / n as f64;
        s += t / (2 * n + 1) as f64;
    }
    Some(near(s * 2.0 / PI.sqrt(), 1.2 * z.er + 1e-12 * (x * x).exp()))
}
/// f and g, unknown to the checker, take complex values: nothing may be assumed about them.
fn unknown(name: &str, k: i64, z: C) -> V {
    let k0 = if name == "f" { 0.3 } else { -0.7 };
    let c = |a: f64, b: f64| C { re: a, im: b, er: 0.0, ei: 0.0 };
    let (a, b, d) = (c(k0, 0.9), c(0.5, -0.2), c(0.1, 0.7));
    match k {
        0 => a.mul(z).mul(z).add(b.mul(z)).add(d).ok(),
        1 => a.mul(z).mul(real(2.0)).add(b).ok(),
        2 => Some(a.mul(real(2.0))),
        _ => Some(real(0.0)),
    }
}
pub fn eval(e: &Expr, env: &[(&str, f64)]) -> V {
    let (h, a) = match e.node() {
        Node::Int(_) | Node::Rat(_) => {
            let r = e.as_rat()?;
            let x = r.to_f64();
            let dyadic = r.den().to_i64().is_some_and(|d| (d as u64).is_power_of_two()) && x.abs() < 1e9;
            return Some(if dyadic { real(x) } else { near(x, 0.0) });
        }
        Node::Sym(s) => {
            return match s.name() {
                "Pi" => Some(near(PI, 0.0)),
                "E" => Some(near(std::f64::consts::E, 0.0)),
                "I" => Some(I),
                n => env.iter().find(|v| v.0 == n).map(|v| real(v.1)),
            }
        }
        Node::Fn(h, a) => (h, a),
        _ => return None,
    };
    let v: Vec<C> = a.iter().map(|x| eval(x, env)).collect::<Option<_>>()?;
    let Some(h) = h.as_sym().map(|s| s.name()) else {
        // Derivative[k][f][u]
        let Node::Fn(d, f) = h.node() else { return None };
        return unknown(f.first()?.as_sym()?.name(), d.args().first()?.as_i64()?, *v.first()?);
    };
    let one = real(1.0);
    let step = |z: C, f: fn(f64) -> f64| if z.is_real() && (z.er == 0.0 || (z.re * 2.0 - (z.re * 2.0).round()).abs() > 4.0 * z.er) { Some(real(f(z.re))) } else { None };
    match (h, &v[..]) {
        ("Plus", v) => v.iter().fold(real(0.0), |s, x| s.add(*x)).ok(),
        ("Times", v) => v.iter().try_fold(one, |s, x| s.mul(*x).ok()),
        ("Subtract", [x, y]) => x.add(y.neg()).ok(),
        ("Divide", [x, y]) => x.mul(y.inv()?).ok(),
        ("Minus", [x]) => Some(x.neg()),
        ("Power", [_, n]) if a[0].is_sym("E") => n.exp(),
        ("Power", [b, n]) => b.pow(*n),
        ("Sqrt", [x]) => x.pow(real(0.5)),
        ("Cbrt", [x]) if x.is_real() => {
            let r = if x.er == 0.0 { 0.0 } else { x.er / x.re.abs().powf(2.0 / 3.0) };
            near(x.re.cbrt(), r).ok()
        }
        ("Exp", [x]) => x.exp(),
        ("Log", [x]) => x.ln(),
        ("Log", [b, x]) => x.ln()?.mul(b.ln()?.inv()?).ok(),
        ("Sin", [x]) => Some(x.trig()?.0),
        ("Cos", [x]) => Some(x.trig()?.1),
        ("Tan", [x]) => x.trig().and_then(|(s, c)| s.mul(c.inv()?).ok()),
        ("Cot", [x]) => x.trig().and_then(|(s, c)| c.mul(s.inv()?).ok()),
        ("Sec", [x]) => x.trig()?.1.inv(),
        ("Csc", [x]) => x.trig()?.0.inv(),
        ("Sinh", [x]) => Some(x.hyp()?.0),
        ("Cosh", [x]) => Some(x.hyp()?.1),
        ("Tanh", [x]) => x.hyp().and_then(|(s, c)| s.mul(c.inv()?).ok()),
        ("Coth", [x]) => x.hyp().and_then(|(s, c)| c.mul(s.inv()?).ok()),
        ("Sech", [x]) => x.hyp()?.1.inv(),
        ("Csch", [x]) => x.hyp()?.0.inv(),
        ("ArcSin", [x]) => x.asin(),
        ("ArcCos", [x]) => Some(near(PI / 2.0, 0.0).add(x.asin()?.neg())),
        ("ArcTan", [x]) => x.atan(),
        ("ArcCot", [x]) => if x.abs() == 0.0 { Some(near(PI / 2.0, 0.0)) } else { x.inv()?.atan() },
        ("ArcSinh", [x]) => x.asinh(),
        ("ArcTanh", [x]) => x.atanh(),
        ("ArcCoth", [x]) => x.inv()?.atanh(),
        ("ArcCosh", [x]) => {
            let r = x.add(one).pow(real(0.5))?.mul(x.add(one.neg()).pow(real(0.5))?);
            x.add(r).ln()
        }
        ("Erf", [x]) => erf(*x),
        ("Erfc", [x]) => Some(one.add(erf(*x)?.neg())),
        ("Gamma", [x]) => gamma(*x),
        ("Factorial", [x]) => gamma(x.add(one)),
        ("Binomial", [n, k]) => {
            // Conventions differ at n <= -1; the checker states n > -1 as a condition there
            if !(n.re > -1.0) {
                return None;
            }
            let d = |z: C| if z.is_real() && z.er == 0.0 && z.re < 0.0 && z.re.fract() == 0.0 { Some(real(0.0)) } else { gamma(z.add(one))?.inv() };
            gamma(n.add(one))?.mul(d(*k)?).mul(d(n.add(k.neg()))?).ok()
        }
        ("Abs", [x]) => Some(x.modulus()),
        ("Re", [x]) => Some(C { im: 0.0, ei: 0.0, ..*x }),
        ("Im", [x]) => Some(C { re: x.im, er: x.ei, im: 0.0, ei: 0.0 }),
        ("Conjugate", [x]) => Some(C { im: -x.im, ..*x }),
        ("Sign", [x]) if x.is_real() && (x.er == 0.0 || x.re.abs() > 4.0 * x.er) => Some(real(if x.re == 0.0 { 0.0 } else { x.re.signum() })),
        ("Floor", [x]) => step(*x, f64::floor),
        ("Ceiling", [x]) => step(*x, f64::ceil),
        ("Round", [x]) => step(*x, f64::round_ties_even),
        ("f" | "g", [x]) => unknown(h, 0, *x),
        _ => None,
    }
}
/// Do the two values differ by more than rounding can explain?
pub fn differ(a: C, b: C) -> bool {
    let d = (a.re - b.re).hypot(a.im - b.im);
    let size = 1.0 + a.abs() + b.abs();
    let e = a.err() + b.err();
    e < 1e-3 * size && d > 1e-8 * size + 20.0 * e
}

/// SplitMix64
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ z >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ z >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ z >> 31
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.below(v.len())]
    }
    /// Special values as often as ordinary ones: that is where identities break.
    pub fn point(&mut self) -> f64 {
        match self.below(8) {
            0..=2 => *self.pick(&[0.0, 1.0, -1.0, 2.0, -2.0, 0.5, -0.5, 3.0, -3.0, 0.25, 4.0, -4.0]),
            3 => self.unit() * 20.0 - 10.0,
            _ => self.unit() * 6.0 - 3.0,
        }
    }
}
/// A real point where a and b are both defined and clearly different.
pub fn counterexample(a: &Expr, b: &Expr, r: &mut Rng, tries: usize) -> Option<String> {
    for _ in 0..tries {
        let env = [("x", r.point()), ("y", r.point()), ("n", r.below(7) as f64)];
        if let (Some(u), Some(v)) = (eval(a, &env), eval(b, &env)) {
            if differ(u, v) {
                return Some(format!("at {env:?}\n    {u:?}\n    {v:?}"));
            }
        }
    }
    None
}
