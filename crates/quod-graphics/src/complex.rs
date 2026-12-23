//! Real and imaginary parts of a formula, written out as real formulas.
//!
//! `Re[Exp[I x]]` becomes `Exp[0] Cos[x]`, `Abs[Sqrt[x]]` becomes `Sqrt[Abs[x]]`, and the
//! rest of the crate only ever sees real numbers. Branch cuts are the principal ones
//! (Abramowitz and Stegun, chapter 4).
use quod_expr::Expr;

/// `re + I im`, both real for real variables. `im` is `None` when it is 0.
pub struct Z {
    pub re: Expr,
    pub im: Option<Expr>,
}
fn f(h: &str, x: &Expr) -> Expr {
    Expr::call(h, vec![x.clone()])
}
fn int(n: i64) -> Expr {
    Expr::from(n)
}
fn add(a: Expr, b: Expr) -> Expr {
    if a.is_int(0) { b } else if b.is_int(0) { a } else { Expr::call("Plus", vec![a, b]) }
}
fn mul(a: Expr, b: Expr) -> Expr {
    if a.is_int(0) || b.is_int(0) { return int(0) }
    if a.is_int(1) { return b }
    if b.is_int(1) { return a }
    if let (Some(p), Some(q)) = (a.as_rat(), b.as_rat()) { return Expr::rat(&p * &q) }
    Expr::call("Times", vec![a, b])
}
fn neg(a: Expr) -> Expr {
    mul(int(-1), a)
}
fn sq(a: &Expr) -> Expr {
    Expr::call("Power", vec![a.clone(), int(2)])
}
fn max0(a: Expr) -> Expr {
    Expr::call("Max", vec![a, int(0)])
}
fn less0(a: &Expr) -> Expr {
    match a.as_rat() { Some(r) => int(r.is_neg() as i64), None => Expr::call("Less", vec![a.clone(), int(0)]) }
}
fn clip(a: &Expr) -> Expr {
    Expr::call("Max", vec![Expr::call("Min", vec![a.clone(), int(1)]), int(-1)])
}
impl Z {
    fn real(re: Expr) -> Z {
        Z { re, im: None }
    }
    fn new(re: Expr, im: Expr) -> Z {
        Z { re, im: (!im.is_int(0)).then_some(im) }
    }
    fn i(&self) -> Expr {
        self.im.clone().unwrap_or_else(|| int(0))
    }
    fn plus(self, o: Z) -> Z {
        let i = add(self.i(), o.i());
        Z::new(add(self.re, o.re), i)
    }
    fn times(&self, o: &Z) -> Z {
        let (a, b, c, d) = (&self.re, self.i(), &o.re, o.i());
        Z::new(add(mul(a.clone(), c.clone()), neg(mul(b.clone(), d.clone()))), add(mul(a.clone(), d), mul(b, c.clone())))
    }
    fn norm2(&self) -> Expr {
        self.im.as_ref().map_or_else(|| sq(&self.re), |i| add(sq(&self.re), sq(i)))
    }
    fn over(&self, o: &Z) -> Z {
        let by = |a: Expr, d: &Expr| if a.is_int(0) { a } else { Expr::call("Divide", vec![a, d.clone()]) };
        if o.im.is_none() { return Z::new(by(self.re.clone(), &o.re), by(self.i(), &o.re)) }
        let (p, d) = (self.times(&Z::new(o.re.clone(), neg(o.i()))), o.norm2());
        Z::new(by(p.re.clone(), &d), by(p.i(), &d))
    }
    fn abs(&self) -> Expr {
        if self.im.is_none() { f("Abs", &self.re) } else { f("Sqrt", &self.norm2()) }
    }
    fn arg(&self) -> Expr {
        match &self.im { None => mul(Expr::sym("Pi"), less0(&self.re)), Some(i) => Expr::call("ArcTan", vec![self.re.clone(), i.clone()]) }
    }
    fn exp(&self) -> Z {
        let r = f("Exp", &self.re);
        match &self.im { None => Z::real(r), Some(i) => Z::new(mul(r.clone(), f("Cos", i)), mul(r, f("Sin", i))) }
    }
    fn log(&self) -> Z {
        Z::new(if self.im.is_none() { f("Log", &f("Abs", &self.re)) } else { mul(Expr::frac(1, 2), f("Log", &self.norm2())) }, self.arg())
    }
    fn sqrt(&self) -> Z {
        let Some(i) = &self.im else { return Z::new(f("Sqrt", &max0(self.re.clone())), f("Sqrt", &max0(neg(self.re.clone())))) };
        let half = |s: i64| f("Sqrt", &mul(Expr::frac(1, 2), max0(add(self.abs(), mul(int(s), self.re.clone())))));
        // the root lies in the right half-plane, on the same side of the real axis
        Z::new(half(1), mul(half(-1), Expr::call("If", vec![Expr::call("Less", vec![i.clone(), int(0)]), int(-1), int(1)])))
    }
    /// (p(a) p2(b), s q(a) q2(b)) for the addition theorems of Sin, Cos, Sinh and Cosh.
    fn wave(&self, h: [&str; 4], s: i64) -> Z {
        let Some(i) = &self.im else { return Z::real(f(h[0], &self.re)) };
        Z::new(mul(f(h[0], &self.re), f(h[1], i)), mul(int(s), mul(f(h[2], &self.re), f(h[3], i))))
    }
}
/// Heads that can leave the real numbers although their argument is real.
fn risky(e: &Expr) -> bool {
    e.any(&mut |s| s.is_sym("I") || matches!(s.head_name(), Some("Sqrt" | "Log" | "Log10" | "Log2" | "ArcSin" | "ArcCos" | "ArcCosh" | "ArcTanh")) || matches!(s.args_of("Power"), Some([b, n]) if n.as_i64().is_none() && !b.is_sym("E")))
}
/// Split `e` into real and imaginary part, or `None` when no rule applies or the parts get too large.
pub fn split(e: &Expr) -> Option<Z> {
    if e.is_sym("I") { return Some(Z::new(int(0), int(1))) }
    if !risky(e) { return real_form(e).ok().map(Z::real) }
    let a = e.args();
    let power = |b: &Expr, n: &Expr| -> Option<Z> {
        if b.is_sym("E") { return Some(split(n)?.exp()) }
        let (b, w) = (split(b)?, split(n)?);
        let r = if w.im.is_none() { w.re.as_rat() } else { None };
        if let Some(k) = r.as_ref().and_then(|r| r.to_i64()) {
            if b.im.is_none() { return Some(Z::real(Expr::call("Power", vec![b.re, int(k)]))) }
            if k.abs() > 12 { return None }
            let p = (0..k.abs()).fold(Z::real(int(1)), |p, _| p.times(&b));
            return Some(if k < 0 { Z::real(int(1)).over(&p) } else { p });
        }
        if let (Some(r), None) = (&r, &b.im) {
            let turn = |h: &str| if r.den().to_i64() == Some(2) { int(if h == "Cos" { 0 } else if r.num().to_i64()?.rem_euclid(4) == 1 { 1 } else { -1 }) } else { f(h, &mul(Expr::sym("Pi"), Expr::rat(r.clone()))) }.into();
            let p = |x: Expr| Expr::call("Power", vec![x, Expr::rat(r.clone())]);
            let (c, s): (Option<Expr>, Option<Expr>) = (turn("Cos"), turn("Sin"));
            if !r.is_neg() {
                let m = p(max0(neg(b.re.clone())));
                return Some(Z::new(add(p(max0(b.re)), mul(c?, m.clone())), mul(s?, m)));
            }
            let (m, n) = (p(f("Abs", &b.re)), less0(&b.re));
            return Some(Z::new(mul(m.clone(), Expr::call("If", vec![n.clone(), c?, int(1)])), mul(m, mul(s?, n))));
        }
        if let (None, Some(i)) = (&b.im, &Some(b.arg())) {
            if w.im.is_none() {
                let size = match b.re.as_rat() { Some(r) => Expr::rat(r.abs()), None => f("Abs", &b.re) };
                let (m, t) = (if size.is_int(1) { size } else { Expr::call("Power", vec![size, w.re.clone()]) }, mul(w.re.clone(), i.clone()));
                return Some(if t.is_int(0) { Z::real(m) } else { Z::new(mul(m.clone(), f("Cos", &t)), mul(m, f("Sin", &t))) });
            }
        }
        Some(w.times(&b.log()).exp())
    };
    let z = match (e.head_name()?, a) {
        ("Plus", a) => a.iter().try_fold(Z::real(int(0)), |s, x| Some(s.plus(split(x)?)))?,
        ("Times", a) => a.iter().try_fold(Z::real(int(1)), |s, x| Some(s.times(&split(x)?)))?,
        ("Subtract", [a, b]) => split(a)?.plus(split(b)?.times(&Z::real(int(-1)))),
        ("Minus", [a]) => split(a)?.times(&Z::real(int(-1))),
        ("Divide", [a, b]) => split(a)?.over(&split(b)?),
        ("Power", [b, n]) => power(b, n)?,
        ("Exp", [x]) => split(x)?.exp(),
        ("Sqrt", [x]) => split(x)?.sqrt(),
        ("Log", [x]) => split(x)?.log(),
        ("Log", [b, x]) => split(x)?.log().over(&split(b)?.log()),
        ("Log10", [x]) => split(x)?.log().over(&Z::real(f("Log", &int(10)))),
        ("Log2", [x]) => split(x)?.log().over(&Z::real(f("Log", &int(2)))),
        ("Sin", [x]) => split(x)?.wave(["Sin", "Cosh", "Cos", "Sinh"], 1),
        ("Cos", [x]) => split(x)?.wave(["Cos", "Cosh", "Sin", "Sinh"], -1),
        ("Sinh", [x]) => split(x)?.wave(["Sinh", "Cos", "Cosh", "Sin"], 1),
        ("Cosh", [x]) => split(x)?.wave(["Cosh", "Cos", "Sinh", "Sin"], 1),
        ("Tan" | "Cot" | "Sec" | "Csc" | "Tanh" | "Coth" | "Sech" | "Csch", [x]) if split(x)?.im.is_some() => {
            let q = |n: Option<&str>, d: &str| Expr::call("Divide", vec![n.map_or(int(1), |n| f(n, x)), f(d, x)]);
            split(&match e.head_name()? { "Tan" => q(Some("Sin"), "Cos"), "Cot" => q(Some("Cos"), "Sin"), "Sec" => q(None, "Cos"), "Csc" => q(None, "Sin"), "Tanh" => q(Some("Sinh"), "Cosh"), "Coth" => q(Some("Cosh"), "Sinh"), "Sech" => q(None, "Cosh"), _ => q(None, "Sinh") })?
        }
        (h @ ("ArcSin" | "ArcCos" | "ArcCosh"), [x]) => {
            let x = split(x).filter(|z| z.im.is_none())?.re;
            let far = f("ArcCosh", &Expr::call("Max", vec![f("Abs", &x), int(1)]));
            match h { "ArcCosh" => Z::new(far, f("ArcCos", &clip(&x))), _ => Z::new(f(h, &clip(&x)), mul(mul(int(if h == "ArcSin" { -1 } else { 1 }), f("Sign", &x)), far)) }
        }
        ("Re" | "Im" | "Abs" | "Arg", [_]) => Z::real(real_form(e).ok()?),
        ("Conjugate", [x]) => { let z = split(x)?; let i = neg(z.i()); Z::new(z.re, i) }
        // any other function: fine as long as everything inside is real
        (h, a) => { if h.starts_with("ArcTanh") { return None } let v = a.iter().map(|x| split(x).filter(|z| z.im.is_none()).map(|z| z.re)).collect::<Option<Vec<_>>>()?; Z::real(Expr::call(h, v)) }
    };
    (z.re.leaves() + z.im.as_ref().map_or(0, |i| i.leaves()) < 2000).then_some(z)
}
/// |e|, keeping powers and products whole so that the formula stays small.
fn abs(e: &Expr) -> Option<Expr> {
    if !risky(e) { return Some(f("Abs", &real_form(e).ok()?)) }
    Some(match (e.head_name(), e.args()) {
        (Some("Times"), a) => Expr::call("Times", a.iter().map(abs).collect::<Option<_>>()?),
        (Some("Divide"), [a, b]) => Expr::call("Divide", vec![abs(a)?, abs(b)?]),
        (Some("Sqrt"), [a]) => f("Sqrt", &abs(a)?),
        (Some("Exp"), [a]) => f("Exp", &split(a)?.re),
        (Some("Power"), [b, a]) if b.is_sym("E") => f("Exp", &split(a)?.re),
        (Some("Power"), [b, r]) if r.as_rat().is_some() => Expr::call("Power", vec![abs(b)?, r.clone()]),
        _ => split(e)?.abs(),
    })
}
/// The same formula with `Re`, `Im`, `Abs`, `Arg` and `Conjugate` worked out, so that no
/// imaginary unit is left.
pub fn real_form(e: &Expr) -> Result<Expr, String> {
    fn go(e: &Expr) -> Result<Expr, String> {
        let bad = || format!("This plotter can't separate {} into real and imaginary parts", crate::plot::pretty(&e.args()[0]));
        match (e.head_name(), e.args()) {
            (Some("Abs"), [x]) => if risky(x) { Ok(match abs(x) { Some(a) => a, None if x.any(&mut |s| s.is_sym("I")) => return Err(bad()), None => f("Abs", &go(x)?) }) } else { Ok(f("Abs", &go(x)?)) },
            (Some(h @ ("Re" | "Im" | "Arg" | "Conjugate")), [x]) => {
                let z = split(x).ok_or_else(bad)?;
                match h { "Re" => Ok(z.re), "Im" => Ok(z.i()), "Arg" => Ok(z.arg()), _ if z.im.is_none() => Ok(z.re), _ => Err(COMPLEX.into()) }
            }
            (Some(h), a) => Ok(Expr::call(h, a.iter().map(go).collect::<Result<_, _>>()?)),
            _ => Ok(e.clone()),
        }
    }
    if !e.any(&mut |s| s.is_sym("I") || matches!(s.head_name(), Some("Re" | "Im" | "Abs" | "Arg" | "Conjugate"))) { return Ok(e.clone()) }
    let r = go(e)?;
    if !r.any(&mut |s| s.is_sym("I")) { return Ok(r) }
    match split(&r) { Some(Z { re, im: None }) => Ok(re), _ => Err(COMPLEX.into()) }
}
const COMPLEX: &str = "This formula has complex values, and only real ones can be plotted. Plot Re[...], Im[...], Abs[...] or Arg[...] of it instead";
