//! Asking the kernel, and saying things.
use quod_area::draw::{num, Picture};
use quod_area::{Cx, No, Out, R};
use quod_expr::Expr;

pub fn done(v: Expr) -> R {
    Ok(Out::Done(v))
}
/// The expression `text` with these for its names. Names of two small letters are used for that, `ff`, so none is a constant.
pub fn put(text: &str, with: &[(&str, &Expr)]) -> Expr {
    let e = quod_expr::parse(text).unwrap_or_else(|_| panic!("{text} cannot be read"));
    e.rebuild_with(&|t| t.as_sym().and_then(|s| with.iter().find(|w| w.0 == s.name())).map(|w| w.1.clone()), &mut |t| t)
}
pub fn ask(cx: &mut Cx, text: &str, with: &[(&str, &Expr)]) -> R<Expr> {
    // In silence, because the notes and conditions of these steps are about letters that nobody has typed. What comes out in
    // the end is put back into the equation.
    let e = put(text, with);
    if let Some(v) = cx.quietly(&e, 20_000_000)? { return Ok(v); }
    match cx.attempt(&e, 20_000_000)? { Ok(e) => Ok(e), Err(why) => cx.refuse(No::Unsupported, why) }
}
/// The value of `e`, in silence like all the steps here.
pub fn plainly(cx: &mut Cx, e: &Expr) -> R<Expr> {
    ask(cx, "ee", &[("ee", e)])
}
/// The value, or nothing when the kernel gives up. Work is limited, because this is a guess among several.
pub fn attempt(cx: &mut Cx, text: &str, with: &[(&str, &Expr)]) -> R<Option<Expr>> {
    cx.quietly(&put(text, with), 3_000_000)
}
/// The kernel's own DSolve gets more work: what it finds is proved.
pub fn dsolve(cx: &mut Cx, q: &Expr) -> R<Option<Expr>> {
    Ok(cx.quietly(q, 40_000_000)?.filter(|v| v.is_list() && !v.is_empty() && !has_head(v, "DSolve") && !has_head(v, "Integrate") && !bad(v)))
}
/// Like `attempt`, but nothing also when a call with this head is left in the result.
pub fn found(cx: &mut Cx, text: &str, with: &[(&str, &Expr)]) -> R<Option<Expr>> {
    Ok(attempt(cx, text, with)?.filter(|e| !has_head(e, "Integrate") && !has_head(e, "Solve") && !has_head(e, "Undefined") && !has_head(e, "DSolve") && !bad(e)))
}
pub fn has_head(e: &Expr, h: &str) -> bool {
    e.any(&mut |t| t.head_name() == Some(h))
}
fn bad(e: &Expr) -> bool {
    e.any(&mut |t| ["Indeterminate", "ComplexInfinity", "$Failed", "Undefined"].iter().any(|n| t.is_sym(n)))
}
pub fn sym(t: &str) -> Expr {
    Expr::sym(t)
}
pub fn at(e: &Expr, x: &Expr, v: &Expr) -> Expr {
    e.subst_raw(x, v)
}
pub fn rule(name: impl Into<String>, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn equal(a: Expr, b: Expr) -> Expr {
    Expr::call("Equal", vec![a, b])
}
pub fn value_of(cx: &mut Cx, e: &Expr) -> Option<f64> {
    let v = cx.quietly(&Expr::call("N", vec![e.clone()]), 500_000).ok()??;
    num(&v)
}
/// Is it 0 for every value of its letters? First by the kernel; `Some(true)` only when it says so. A number that is far from 0
/// at some place says no.
pub fn zero(cx: &mut Cx, e: &Expr) -> R<Option<bool>> {
    if e.as_rat().is_some_and(|r| r.is_zero()) {
        return Ok(Some(true));
    }
    let vars = free(e);
    for seed in 0..4u32 {
        let mut f = e.clone();
        for (k, v) in vars.iter().enumerate() {
            let n = [7i64, 13, 19, 29, 41, 53, 61][k % 7] + 6 * seed as i64;
            f = at(&f, v, &Expr::frac(n, 17 + 2 * k as i64));
        }
        if let Some(x) = value_of(cx, &f) {
            if x.abs() > 1e-6 { return Ok(Some(false)); }
        }
    }
    for how in ["Expand[ee]", "Simplify[ee]", "Simplify[Together[ee]]", "FullSimplify[ee]", "Simplify[TrigToExp[ee]]"] {
        if let Some(v) = attempt(cx, how, &[("ee", e)])? {
            if v.as_rat().is_some_and(|r| r.is_zero()) || v.as_real() == Some(0.0) { return Ok(Some(true)); }
        }
    }
    Ok(None)
}
/// What `e` is if it is the same everywhere: a number if one will do, which leaves no condition about a letter behind.
pub fn steady(cx: &mut Cx, e: &Expr, letters: [&Expr; 2]) -> R<Option<Expr>> {
    for l in letters { let d = slope(cx, e, l)?; if !vanishes(cx, &d) { return Ok(None); } }
    let mut f = e.clone();
    for (k, v) in free(e).iter().enumerate() { f = at(&f, v, &Expr::frac(11 + 3 * k as i64, 7)); }
    if let Some(v) = found(cx, "Simplify[ee]", &[("ee", &f)])? {
        if vanishes(cx, &Expr::call("Plus", vec![e.clone(), Expr::call("Times", vec![Expr::from(-1), v.clone()])])) { return Ok(Some(v)); }
    }
    // Where most cancels first
    for (a, b) in [(0, 1), (2, 3)] {
        if let Some(v) = found(cx, "Simplify[ee]", &[("ee", &at(&at(e, letters[0], &Expr::from(a)), letters[1], &Expr::from(b)))])? { return Ok(Some(v)); }
    }
    Ok(None)
}
/// Is it 0 as far as numbers at eight places tell? For choosing a method: what comes out is put back anyway. No condition about
/// a letter arises here, as it would where the kernel cancels something.
pub fn vanishes(cx: &mut Cx, e: &Expr) -> bool {
    let vars = free(e);
    if vars.is_empty() { return value_of(cx, e).is_some_and(|v| v.abs() < 1e-9); }
    let program = cx.compile(std::slice::from_ref(e), &vars).ok();
    let mut seen = 0;
    for seed in 0..14i64 {
        let place: Vec<Expr> = (0..vars.len() as i64).map(|k| Expr::frac(11 + (7 * k + 5 * seed + 3 * k * seed) % 31, 19 + 2 * k)).collect();
        let v = match &program {
            Some(p) => {
                let at: Vec<f64> = place.iter().filter_map(num).collect();
                let here = |k: f64| p.run(&at.iter().map(|x| x * (1.0 + k * 3e-15)).collect::<Vec<f64>>()).map(|v| v[0]).filter(|v| v.is_finite());
                // What is left of large numbers because of rounding jumps about from one neighbour to the next: that is no value
                here(0.0).filter(|v| v.abs() < 1e-9 || [1.0, 2.0, 3.0].iter().filter_map(|k| here(*k)).all(|w| (w - v).abs() < 0.3 * v.abs()))
            }
            None => { let f = vars.iter().zip(&place).fold(e.clone(), |f, (v, p)| at(&f, v, p)); value_of(cx, &f) }
        };
        let Some(v) = v else { continue };
        if v.abs() > 1e-8 { return false; }
        seen += 1;
        if seen == 8 { break; }
    }
    seen > 2
}
/// What a formula gives at places on both sides of 0, near and far.
pub struct Scan {
    /// At how many of them it is a real number.
    pub real: usize,
    /// Where it is a real number and not 0.
    pub off: Vec<Vec<(Expr, Expr)>>,
    /// Of the places with small numbers: how many there are, and at how many it is 0. Far out E^(-x) is 0 as well.
    pub near: (usize, usize),
}
/// `None` when no number comes out anywhere, not even a complex one.
pub fn scan(cx: &mut Cx, e: &Expr) -> R<Option<Scan>> {
    let vars = free(e);
    let program = cx.compile(std::slice::from_ref(e), &vars).ok();
    let mut s = Scan { real: 0, off: vec![], near: (0, 0) };
    let mut known = program.is_some();
    for seed in 0..if program.is_some() { 96i64 } else { 9 } {
        let place: Vec<Expr> = (0..vars.len() as i64).map(|k| Expr::frac((2 * ((37 * (seed + 1) + 61 * k * (seed + 2)) % 59) - 57) * [1, 10, 1, 100][(seed >> (2 * k).min(6)) as usize % 4], 20)).collect();
        let v = match &program {
            Some(p) => {
                let at: Vec<f64> = place.iter().filter_map(num).collect();
                let here = |k: f64| p.run(&at.iter().map(|x| x * (1.0 + k * 3e-15)).collect::<Vec<f64>>()).map(|v| v[0]).filter(|v| v.is_finite());
                // What is left of large numbers because of rounding jumps about from one neighbour to the next: that is no value
                here(0.0).filter(|v| v.abs() < 1e-9 || [1.0, 2.0, 3.0].iter().filter_map(|k| here(*k)).all(|w| (w - v).abs() < 0.3 * v.abs()))
            }
            None => {
                let f = vars.iter().zip(&place).fold(e.clone(), |f, (v, p)| at(&f, v, p));
                let v = cx.quietly(&Expr::call("N", vec![f]), 500_000)?;
                known |= v.as_ref().is_some_and(|v| num(v).is_some() || v.variables().is_empty() && imaginary(v));
                v.as_ref().and_then(num)
            }
        };
        let Some(v) = v else { continue };
        s.real += 1;
        if place.iter().filter_map(num).all(|v| v.abs() <= 3.0) { s.near.0 += 1; s.near.1 += (v.abs() < 1e-9) as usize; }
        if v.abs() > 1e-3 { s.off.push(vars.iter().cloned().zip(place).collect()); }
    }
    Ok(known.then_some(s))
}
/// Does the letter I stand in it?
pub fn imaginary(e: &Expr) -> bool {
    e.to_string().split(|c: char| !c.is_alphanumeric()).any(|w| w == "I")
}
/// Is it a real number nowhere?
pub fn unreal(cx: &mut Cx, e: &Expr) -> R<bool> {
    Ok(scan(cx, e)?.is_some_and(|s| s.real == 0))
}
pub fn minus(a: &Expr, b: &Expr) -> Expr {
    Expr::call("Plus", vec![a.clone(), Expr::call("Times", vec![Expr::from(-1), b.clone()])])
}
/// The same function, on both sides of 0?
pub fn alike(cx: &mut Cx, a: &Expr, b: &Expr) -> R<bool> {
    Ok(a == b || scan(cx, &minus(a, b))?.is_some_and(|s| s.real > 0 && s.off.is_empty()))
}
/// `e` with the logarithms and roots turned round that `wrong` names: Log[-u] for Log[u].
pub fn turned(e: &Expr, wrong: &mut dyn FnMut(&Expr) -> bool) -> Expr {
    let neg = |u: &Expr| Expr::call("Times", vec![Expr::from(-1), u.clone()]);
    let mut all: Vec<(Expr, Expr)> = vec![];
    e.any(&mut |t| {
        match (t.head_name(), t.args()) {
            (Some("Log"), [u]) => all.push((t.clone(), Expr::call("Log", vec![neg(u)]))),
            (Some("Power"), [u, n]) if n.as_rat().is_some_and(|n| !n.is_int()) => all.push((t.clone(), Expr::call("Power", vec![neg(u), n.clone()]))),
            _ => {}
        }
        false
    });
    all.retain(|(t, _)| wrong(&t.args()[0]));
    all.iter().fold(e.clone(), |e, (t, new)| at(&e, t, new))
}
/// The derivative by the rules and nothing else: not simplified, and without a word about where it holds. For choosing a method.
pub fn slope(cx: &mut Cx, e: &Expr, x: &Expr) -> R<Expr> {
    if e == x { return Ok(Expr::from(1)); }
    if !e.contains(x) { return Ok(Expr::from(0)); }
    let times = |v: Vec<Expr>| Expr::call("Times", v);
    let a = e.args();
    let outer = match (e.head_name().unwrap_or(""), a.len()) {
        ("Plus", _) => { let v = a.iter().map(|t| slope(cx, t, x)).collect::<R<Vec<_>>>()?; return Ok(Expr::call("Plus", v)); }
        ("Times", _) => {
            let mut v = vec![];
            for k in 0..a.len() { let mut t = a.to_vec(); t[k] = slope(cx, &a[k], x)?; v.push(times(t)); }
            return Ok(Expr::call("Plus", v));
        }
        ("Power", 2) if !a[1].contains(x) => times(vec![a[1].clone(), Expr::call("Power", vec![a[0].clone(), Expr::call("Plus", vec![a[1].clone(), Expr::from(-1)])])]),
        ("Power", 2) if !a[0].contains(x) => { let d = slope(cx, &a[1], x)?; return Ok(times(vec![e.clone(), Expr::call("Log", vec![a[0].clone()]), d])); }
        ("Sin", 1) => Expr::call("Cos", a.to_vec()),
        ("Cos", 1) => times(vec![Expr::from(-1), Expr::call("Sin", a.to_vec())]),
        ("Tan", 1) => put("Cos[aa]^(-2)", &[("aa", &a[0])]),
        ("Log", 1) => upside(&a[0]),
        ("Sqrt", 1) => put("(aa)^(-1/2)/2", &[("aa", &a[0])]),
        _ => return diff(cx, e, x),
    };
    let d = slope(cx, &a[0], x)?;
    Ok(times(vec![outer, d]))
}
/// Does it change with x?
pub fn moves(cx: &mut Cx, e: &Expr, x: &Expr) -> R<bool> {
    if !e.contains(x) { return Ok(false); }
    let d = slope(cx, e, x)?;
    Ok(!vanishes(cx, &d))
}
/// 1/e, written by turning the powers of its factors around, so that nothing is cancelled.
pub fn upside(e: &Expr) -> Expr {
    match e.head_name() {
        Some("Times") => Expr::call("Times", e.args().iter().map(upside).collect()),
        Some("Power") => Expr::call("Power", vec![e.args()[0].clone(), Expr::call("Times", vec![Expr::from(-1), e.args()[1].clone()])]),
        _ => Expr::call("Power", vec![e.clone(), Expr::from(-1)]),
    }
}
pub fn is_zero(cx: &mut Cx, e: &Expr) -> R<bool> {
    Ok(zero(cx, e)? == Some(true))
}
/// The letters, constants of integration among them, without Pi and E.
pub fn free(e: &Expr) -> Vec<Expr> {
    let mut v: Vec<Expr> = e.variables().into_iter().collect();
    e.any(&mut |t| { if t.head_name() == Some("C") && !v.contains(t) { v.push(t.clone()); } false });
    v
}
pub fn simple(cx: &mut Cx, e: &Expr) -> R<Expr> {
    Ok(attempt(cx, "Simplify[ee]", &[("ee", e)])?.unwrap_or_else(|| e.clone()))
}
pub fn diff(cx: &mut Cx, e: &Expr, x: &Expr) -> R<Expr> {
    ask(cx, "D[ee, xx]", &[("ee", e), ("xx", x)])
}
pub fn integral(cx: &mut Cx, e: &Expr, x: &Expr) -> R<Option<Expr>> {
    found(cx, "Integrate[ee, xx]", &[("ee", e), ("xx", x)])
}
/// All right-hand sides of `Solve[e, x]`, or nothing if the kernel does not find them all.
pub fn roots(cx: &mut Cx, equation: &Expr, x: &Expr) -> R<Option<Vec<Expr>>> {
    let Some(v) = found(cx, "Solve[ee, xx]", &[("ee", equation), ("xx", x)])? else { return Ok(None) };
    if !v.is_list() { return Ok(None); }
    let one = |s: &Expr| s.args().iter().find_map(|r| r.args_of("Rule").filter(|r| r[0] == *x)).map(|r| r[1].clone());
    let all: Option<Vec<Expr>> = v.args().iter().map(one).collect();
    Ok(all.filter(|v| !v.iter().any(|r| has_head(r, "ConditionalExpression") || has_head(r, "Root") || r.contains(x))))
}
pub fn real(cx: &mut Cx, e: &Expr) -> bool {
    value_of(cx, e).is_some()
}
/// Numbers along both axes, which lie at 0 or at the edge.
pub fn numbered(mut p: Picture, x: [f64; 2], y: [f64; 2]) -> Picture {
    let (w, h) = (x[1] - x[0], y[1] - y[0]);
    let step = |w: f64| { let t = 10f64.powf((w / 7.0).log10().floor()); [1.0, 2.0, 5.0, 10.0].iter().map(|k| k * t).find(|s| w / s < 7.5).unwrap_or(w) };
    let places = |r: [f64; 2], s: f64| { let k = (r[0] / s).ceil() as i64; (k..k + 9).map(move |k| k as f64 * s).filter(move |v| *v > r[0] + 0.04 * (r[1] - r[0]) && *v < r[1] - 0.04 * (r[1] - r[0])) };
    let (ox, oy) = (0f64.clamp(x[0], x[1]), 0f64.clamp(y[0], y[1]));
    let write = |v: f64, s: f64| format!("{:.*}", (-s.log10().floor()).max(0.0) as usize, v);
    let (sx, sy) = (step(w), step(h));
    let below = if oy - y[0] > 0.08 * h { oy - 0.05 * h } else { oy + 0.025 * h };
    for v in places(x, sx).filter(|v| v.abs() > sx / 2.0) { p = p.line([[v, oy - 0.008 * h], [v, oy + 0.008 * h]], "dim", 1.0).text([v, below], write(v, sx), "dim", 0); }
    for v in places(y, sy).filter(|v| v.abs() > sy / 2.0) { p = p.line([[ox - 0.005 * w, v], [ox + 0.005 * w, v]], "dim", 1.0).text([ox + 0.012 * w, v - 0.015 * h], write(v, sy), "dim", 1); }
    p
}
