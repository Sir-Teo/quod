//! Shorter ways to ask for derivatives, lengths and coefficients, and series, limits and sums of functions that the table of
//! elementary functions does not reach. Each comes down to a derivative, an integral or a series that is worked out elsewhere,
//! and is compared with numbers before it is shown.
use crate::calculus::unknown;
use crate::claims;
use crate::decimals::elements;
use crate::tool::*;
use quod_expr::{sym, Expr};
use quod_kernel::{attr::HOLD_FIRST, Basis, Cx, Found, Function, Kind, Stop};

type R<T> = Result<T, Stop>;
type F = R<Found>;

fn int(n: i64) -> Expr {
    Expr::from(n)
}
fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
/// `x` and the numbers behind it in `{x, a, b}`, or `x` alone.
fn of(e: &Expr) -> (Expr, Vec<Expr>) {
    match e.args_if(sym::LIST) {
        Some([x, r @ ..]) => (x.clone(), r.to_vec()),
        _ => (e.clone(), vec![]),
    }
}
/// The shortest form that is found soon.
fn short(cx: &mut Cx, e: &Expr) -> R<Expr> {
    Ok(found(cx, "Simplify[ee]", &[("ee", e)])?.unwrap_or(cx.value(e)?))
}
fn same(a: f64, b: f64, near: f64) -> bool {
    (a - b).abs() <= near * (1e-3 + b.abs())
}

// ---------- derivatives ----------
/// Every name counts as a function of the others: `Dt[x y] == y Dt[x] + x Dt[y]`.
fn total(cx: &mut Cx, a: &[Expr]) -> F {
    if let Some([l, r]) = a[0].args_if(sym::EQUAL) {
        let of = |e: &Expr| Expr::call("Dt", [vec![e.clone()], a[1..].to_vec()].concat());
        return Ok(Found::Again(equal(&of(l), &of(r))));
    }
    if a[0].is_list() {
        return Ok(Found::Again(list(a[0].args().iter().map(|e| Expr::call("Dt", [vec![e.clone()], a[1..].to_vec()].concat())).collect())));
    }
    let mut still: Vec<Expr> = vec![];
    let mut by = vec![];
    for e in &a[1..] {
        match e.args_if(sym::RULE) {
            Some([o, v]) if o.is_sym("Constants") => still.extend(v.args_if(sym::LIST).map_or(vec![v.clone()], |v| v.to_vec())),
            Some(_) => return cx.refuse(Kind::Input, format!("Dt does not know the option {}", e.text(60).0)),
            None => by.push(e.clone()),
        }
    }
    let times = match &by[..] {
        [] => 1,
        [v] => match of(v) {
            (_, r) if r.is_empty() => 1,
            (_, r) => match r[0].as_i64() { Some(n) if (0..=12).contains(&n) => n, _ => return cx.refuse(Kind::Input, "The order of a derivative is a whole number from 0 to 12 here") },
        },
        _ => return Ok(Found::Again(by.iter().fold(a[0].clone(), |f, v| Expr::call("Dt", [vec![f, v.clone()], a[1..].iter().filter(|e| e.args_if(sym::RULE).is_some()).cloned().collect()].concat())))),
    };
    let x = by.first().map(|v| of(v).0);
    if let Some(x) = &x {
        unknown(cx, x)?;
    }
    let call = |v: &Expr| match &x { Some(x) => Expr::call("Dt", vec![v.clone(), x.clone()]), None => Expr::call("Dt", vec![v.clone()]) };
    let mut f = a[0].clone();
    if f.as_sym().is_some_and(|s| !quod_expr::is_constant_sym(s)) && !still.contains(&f) && times == 1 {
        return Ok(if x.as_ref() == Some(&f) { Found::Again(int(1)) } else { Found::Nothing });
    }
    for _ in 0..times {
        let mut sum = vec![];
        for v in f.variables() {
            if still.contains(&v) { continue; }
            let d = cx.value(&Expr::call("D", vec![f.clone(), v.clone()]))?;
            sum.push(if x.as_ref() == Some(&v) { d } else { Expr::fn2(sym::TIMES, d, call(&v)) });
        }
        // What is a derivative itself has one of a higher order, which has no short name
        if sum.iter().any(|t| t.any(&mut |t| t.head_name() == Some("Dt") && !t.args()[0].as_sym().is_some())) { return Ok(Found::Nothing); }
        f = cx.value(&Expr::of(sym::PLUS, sum))?;
    }
    Ok(Found::Weak(f, Basis::Sampled))
}
/// The slope of the curve that an equation describes: `y' == -F_x/F_y`, and again for higher orders.
fn implicit(cx: &mut Cx, a: &[Expr]) -> F {
    let (f, q, y, x) = match a { [q, y, x] => (y.clone(), q, y, x), [f, q, y, x] => (f.clone(), q, y, x), _ => return Ok(Found::Nothing) };
    let (x, r) = of(x);
    let n = match r.first() { None => 1, Some(n) => match n.as_i64() { Some(n) if (1..=8).contains(&n) => n, _ => return cx.refuse(Kind::Input, "The order of a derivative is a whole number from 1 to 8 here") } };
    unknown(cx, &x)?;
    let y = if y.as_sym().is_some() { y.clone() } else { return cx.refuse(Kind::Input, "ImplicitSlope[equation, y, x] needs a name for y") };
    if y == x { return cx.refuse(Kind::Input, "ImplicitSlope[equation, y, x] needs two different names for y and x") }
    let Some([l, r]) = q.args_if(sym::EQUAL) else { return cx.refuse(Kind::Input, "ImplicitSlope needs an equation such as x^2 + y^2 == 1") };
    let g = minus(l, r);
    let w = &[("gg", &g), ("xx", &x), ("yy", &y)];
    let Some(s) = found(cx, "Simplify[-D[gg, xx]/D[gg, yy]]", w)? else { return cx.refuse(Kind::Undefined, format!("The equation does not make {y} a function of {x}")) };
    if s.any(&mut |t| t.is(sym::COMPLEX_INFINITY)) { return cx.refuse(Kind::Undefined, format!("The equation does not make {y} a function of {x}")); }
    let mut d = f;
    for _ in 0..n {
        let Some(e) = found(cx, "Simplify[D[dd, xx] + D[dd, yy] ss]", &[("dd", &d), ("xx", &x), ("yy", &y), ("ss", &s)])? else { return Ok(Found::Nothing) };
        d = e;
    }
    // On the curve itself the equation makes it shorter, as in -(x^2 + y^2)/y^3
    if n > 1 {
        if let Some(e) = found(cx, "Simplify[dd, qq]", &[("dd", &d), ("qq", q)])?.filter(|e| e.leaves() < d.leaves() && !e.any(&mut |t| t.head_sym() == Some(sym::EQUAL))) { d = e; }
    }
    cx.note(format!("This holds on the curve, where the derivative of the equation by {y} is not 0."));
    Ok(Found::Weak(d, Basis::Sampled))
}
/// `(f(x + h) - f(x))/h`, and with a third argument the same of that.
fn quotient(cx: &mut Cx, a: &[Expr]) -> F {
    let mut f = a[0].clone();
    for r in &a[1..] {
        let (x, r) = of(r);
        unknown(cx, &x)?;
        let (k, h) = match &r[..] { [h] => (1, h.clone()), [k, h] => match k.as_i64() { Some(k) if (1..=8).contains(&k) => (k, h.clone()), _ => return cx.refuse(Kind::Input, "The order is a whole number from 1 to 8 here") }, _ => return cx.refuse(Kind::Input, "Write StepQuotient[f, {x, h}]") };
        for _ in 0..k {
            f = Expr::call("Divide", vec![minus(&at(&f, &x, &Expr::fn2(sym::PLUS, x.clone(), h.clone())), &f), h.clone()]);
            f = short(cx, &f)?;
        }
    }
    Ok(Found::Weak(f, Basis::Sampled))
}
/// `f(x + h) - f(x)`, `f(x + h)/f(x)` and `f(x + h)`, several times.
fn steps(cx: &mut Cx, a: &[Expr], name: &str) -> F {
    let mut f = a[0].clone();
    for r in &a[1..] {
        let (x, r) = of(r);
        unknown(cx, &x)?;
        let k = match r.first() { None => 1, Some(k) => match k.as_i64() { Some(k) if (0..=20).contains(&k) => k, _ => return cx.refuse(Kind::Input, "How often is a whole number from 0 to 20 here") } };
        let to = Expr::fn2(sym::PLUS, x.clone(), r.get(1).cloned().unwrap_or(int(1)));
        for _ in 0..k {
            let g = at(&f, &x, &to);
            f = match name { "DifferenceDelta" => minus(&g, &f), "DiscreteRatio" => Expr::call("Divide", vec![g, f]), _ => g };
            if name != "DiscreteShift" {
                let e = found(cx, "FullSimplify[ee]", &[("ee", &f)])?;
                f = match e { Some(e) => e, None => cx.value(&f)? };
            }
        }
        f = cx.value(&f)?;
    }
    Ok(Found::Weak(f, Basis::Sampled))
}

// ---------- lengths ----------
/// The length of a curve: of a graph, of a point that moves, and of a figure with a name.
fn length(cx: &mut Cx, a: &[Expr]) -> F {
    let [f, r, rest @ ..] = a else {
        let n = match a[0].args().first().and_then(|p| p.args_if(sym::LIST)) { Some(p) if p.first().is_some_and(|q| q.is_list()) => p[0].len(), Some(p) => p.len(), None => 2 };
        let xs: Vec<Expr> = (0..n).map(|k| Expr::sym(&format!("\u{1}q{k}"))).collect();
        if !matches!(a[0].head_name(), Some("Circle" | "Line")) { return cx.refuse(Kind::Input, "PathLength needs a curve such as Circle[{0, 0}, 1] or a formula with a range, PathLength[{Cos[t], Sin[t]}, {t, 0, 1}]"); }
        return Ok(Found::Again(Expr::call("Integrate", vec![int(1), Expr::fn2(sym::ELEMENT, list(xs), a[0].clone())])));
    };
    if rest.iter().any(|c| c.as_str().is_none()) { return cx.refuse(Kind::Input, "After the range PathLength takes the name of coordinates only, \"Polar\""); }
    let (t, ends) = of(r);
    let [lo, hi] = &ends[..] else { return cx.refuse(Kind::Input, "The length of a curve needs a range such as {x, 0, 1}") };
    unknown(cx, &t)?;
    let parts: Vec<Expr> = match (f.args_if(sym::LIST), rest.first().and_then(|c| c.as_str())) {
        (None, None) => vec![t.clone(), f.clone()],
        (Some(v), None) => v.to_vec(),
        // {r, theta} along the curve
        (Some([p, q]), Some("Polar")) => vec![put("pp Cos[qq]", &[("pp", p), ("qq", q)]), put("pp Sin[qq]", &[("pp", p), ("qq", q)])],
        _ => return cx.refuse(Kind::Unsupported, "PathLength knows Cartesian coordinates, and \"Polar\" for {r, angle}"),
    };
    let sum = Expr::of(sym::PLUS, parts.iter().map(|p| put("D[pp, tt]^2", &[("pp", p), ("tt", &t)])).collect());
    let range = list(vec![t.clone(), lo.clone(), hi.clone()]);
    let want = value_of(cx, &put("NIntegrate[Sqrt[ss], rr]", &[("ss", &sum), ("rr", &range)]))?;
    let given = put("aa < tt < bb", &[("aa", lo), ("tt", &t), ("bb", hi)]);
    let Some(s) = found(cx, "Simplify[ss]", &[("ss", &sum)])? else { return Ok(Found::Nothing) };
    // The root of a square is the thing itself where it is not negative
    let mut tries = vec![];
    for how in ["PowerExpand[Sqrt[Factor[ss]]]", "PowerExpand[Sqrt[Simplify[ss, gg]]]", "Sqrt[ss]", "Sqrt[Expand[ss]]", "PowerExpand[Sqrt[Factor[TrigReduce[ss] /. Cos[u_] -> 2 Cos[u/2]^2 - 1]]]", "PowerExpand[Sqrt[Factor[TrigReduce[ss] /. Cos[u_] -> 1 - 2 Sin[u/2]^2]]]"] {
        if let Some(g) = found(cx, how, &[("ss", &s), ("gg", &given)])? { if !tries.contains(&g) { tries.push(g); } }
    }
    for g in tries {
        let Some(v) = found(cx, "Integrate[gg, rr]", &[("gg", &g), ("rr", &range)])? else { continue };
        if v.flags() & quod_expr::flag::INEXACT != 0 { continue; }
        let Some(v) = found(cx, "Simplify[vv]", &[("vv", &v)])? else { continue };
        match (want, value_of(cx, &v)?) {
            (Some(w), Some(n)) if same(n, w, 1e-7) => { cx.note("The integral of the speed, compared with a quadrature."); return Ok(Found::Weak(v, Basis::Certified)); }
            (None, None) => return Ok(Found::Weak(cx.value(&put("Integrate[gg, rr]", &[("gg", &put("Sqrt[ss]", &[("ss", &s)])), ("rr", &range)]))?, Basis::Sampled)),
            _ => {}
        }
    }
    match want {
        Some(w) => { cx.note("No formula was found for this length, so it is given in decimals."); Ok(Found::Weak(Expr::real(w), Basis::Machine)) }
        None => Ok(Found::Nothing),
    }
}

// ---------- series of functions of the table ----------
const PLAIN: &[&str] = &["Plus", "Times", "Power", "List", "Exp", "Log", "Sin", "Cos", "Tan", "Cot", "Sec", "Csc", "Sinh", "Cosh", "Tanh", "Coth", "Sech", "Csch", "ArcSin", "ArcCos", "ArcTan", "ArcCot", "ArcSinh", "ArcCosh", "ArcTanh", "Sqrt", "Rational", "Complex", "Abs", "Erf", "Piecewise"];
/// The coefficients of `g` about `u = c`, up to `n`: from a known series at 0, otherwise by derivatives.
fn taylor(cx: &mut Cx, g: &Expr, u: &Expr, c: &Expr, n: i64) -> R<Option<Vec<Expr>>> {
    let k = Expr::sym("\u{1}k");
    let a = g.args();
    let term = |t: &str| put(t, &[("kk", &k), ("aa", &a[0])]);
    let even = |t: &str| put("If[EvenQ[kk], tt /. jj -> kk/2, 0]", &[("kk", &k), ("tt", &put(t, &[])), ("jj", &Expr::sym("jj"))]);
    let order = (a.len() == 2).then(|| a[0].as_i64()).flatten();
    let rule = if c.is_int(0) {
        match (g.head_name().unwrap_or(""), a.len()) {
            ("EllipticK", 1) => Some(term("Pi/2 (Binomial[2 kk, kk]/4^kk)^2")),
            ("EllipticE", 1) => Some(term("Pi/2 (Binomial[2 kk, kk]/4^kk)^2/(1 - 2 kk)")),
            ("PolyLog", 2) if *u == a[1] => Some(term("If[kk == 0, 0, kk^(-aa)]")),
            ("ProductLog", 1) => Some(term("If[kk == 0, 0, (-kk)^(kk - 1)/kk!]")),
            ("SinIntegral", 1) => Some(term("If[OddQ[kk], (-1)^((kk - 1)/2)/(kk kk!), 0]")),
            ("SinhIntegral", 1) => Some(term("If[OddQ[kk], 1/(kk kk!), 0]")),
            ("FresnelC", 1) => Some(term("If[Mod[kk, 4] == 1, (-1)^((kk - 1)/4) (Pi/2)^((kk - 1)/2)/(((kk - 1)/2)! kk), 0]")),
            ("FresnelS", 1) => Some(term("If[Mod[kk, 4] == 3, (-1)^((kk - 3)/4) (Pi/2)^((kk - 1)/2)/(((kk - 1)/2)! kk), 0]")),
            ("Sinc", 1) => Some(even("(-1)^jj/(2 jj + 1)!")),
            ("BesselJ" | "BesselI", 2) if order.is_some_and(|m| m >= 0) => {
                let sign = if g.head_name() == Some("BesselJ") { "(-1)^((kk - aa)/2)" } else { "1" };
                Some(term(&format!("If[kk >= aa && EvenQ[kk - aa], {sign}/(2^kk ((kk - aa)/2)! ((kk + aa)/2)!), 0]")))
            }
            _ => None,
        }
    } else { None };
    let mut out = vec![];
    if let Some(t) = rule {
        for j in 0..=n { let Some(v) = found(cx, "tt", &[("tt", &at(&t, &k, &int(j)))])? else { return Ok(None) }; out.push(v); }
        return Ok(Some(out));
    }
    let mut d = g.clone();
    let mut by = int(1);
    for j in 0..=n {
        if j > 0 {
            let Some(e) = found(cx, "Expand[D[dd, uu]]", &[("dd", &d), ("uu", u)])? else { return Ok(None) };
            d = e;
            by = Expr::fn2(sym::TIMES, by, int(j));
        }
        if d.leaves() > 4000 || has_head(&d, "Derivative") { return Ok(None); }
        let Some(v) = found(cx, "Simplify[vv/nn]", &[("vv", &at(&d, u, c)), ("nn", &by)])? else { return Ok(None) };
        if v.contains(u) { return Ok(None); }
        out.push(v);
    }
    Ok(Some(out))
}
const NAMELESS: &str = "\u{1}stieltjes";
/// `f` with its special functions replaced by what they are near `x = a`, up to the order `n` in each of them.
fn nearby(cx: &mut Cx, f: &Expr, x: &Expr, a: &Expr, n: i64) -> R<Option<Expr>> {
    let mut f = f.clone();
    for _ in 0..12 {
        let mut inner = None;
        f.visit(&mut |t| {
            let special = !t.is_atom() && t.contains(x) && t.head_name().is_some_and(|h| !PLAIN.contains(&h));
            if special { inner = Some(t.clone()); }
            true
        });
        let Some(t) = inner else { return Ok(Some(f)) };
        let on: Vec<usize> = (0..t.len()).filter(|k| t.args()[*k].contains(x)).collect();
        let [k] = on[..] else { return Ok(None) };
        let h = t.args()[k].clone();
        let Some(c) = found(cx, "Simplify[hh /. xx -> aa]", &[("hh", &h), ("xx", x), ("aa", a)])? else { return Ok(None) };
        let u = Expr::sym("\u{1}u");
        let mut args = t.args().to_vec();
        args[k] = u.clone();
        let g = t.with_args(args);
        // Poles are taken out by what the function does from one number to the next
        let whole = c.as_i64();
        let g = match t.head_name().unwrap_or("") {
            "Factorial" => put("Gamma[uu + 1]", &[("uu", &u)]),
            "HarmonicNumber" if t.len() == 1 => put("PolyGamma[0, uu + 1] + EulerGamma", &[("uu", &u)]),
            _ => g,
        };
        if g.head_sym() != t.head_sym() {
            f = f.rebuild_with(&|s| (*s == t).then(|| at(&g, &u, &h)), &mut |t| t);
            continue;
        }
        let new = match (t.head_name().unwrap_or(""), whole) {
            ("Gamma", Some(m)) if t.len() == 1 && (-40..=0).contains(&m) => {
                let low = Expr::of(sym::TIMES, (0..=-m).map(|j| Expr::fn2(sym::PLUS, h.clone(), int(j))).collect());
                let Some(s) = taylor(cx, &put("Gamma[uu]", &[("uu", &u)]), &u, &int(1), n + 2)? else { return Ok(None) };
                let d = minus(&h, &c);
                Expr::fn2(sym::TIMES, poly(&s, &d), Expr::fn2(sym::POWER, low, int(-1)))
            }
            ("PolyGamma", Some(m)) if (-40..=0).contains(&m) && t.args()[0].as_i64().is_some_and(|p| (0..=6).contains(&p)) => {
                let p = t.args()[0].as_i64().unwrap();
                let fall = (1..=p).product::<i64>() * if p % 2 == 0 { -1 } else { 1 };
                let Some(s) = taylor(cx, &put("PolyGamma[pp, uu]", &[("uu", &u), ("pp", &int(p))]), &u, &int(1), n + 2)? else { return Ok(None) };
                let low = (0..=-m).map(|j| put("ff/(hh + jj)^(pp + 1)", &[("ff", &int(fall)), ("hh", &h), ("jj", &int(j)), ("pp", &int(p))]));
                Expr::of(sym::PLUS, std::iter::once(poly(&s, &minus(&h, &c))).chain(low).collect())
            }
            ("Zeta", Some(1)) if t.len() == 1 => {
                let d = minus(&h, &int(1));
                // The next of Stieltjes' constants has no name here. A letter stands for it, and no answer may have it
                let more = std::iter::once(put("ss dd", &[("dd", &d), ("ss", &Expr::sym(NAMELESS))]));
                Expr::of(sym::PLUS, vec![put("1/dd + EulerGamma", &[("dd", &d)])].into_iter().chain(more).collect())
            }
            _ => match taylor(cx, &g, &u, &c, n)? { Some(s) => poly(&s, &minus(&h, &c)), None => return Ok(None) },
        };
        f = f.rebuild_with(&|s| (*s == t).then(|| new.clone()), &mut |t| t);
    }
    Ok(None)
}
fn poly(c: &[Expr], d: &Expr) -> Expr {
    Expr::of(sym::PLUS, c.iter().enumerate().filter(|c| !c.1.is_int(0)).map(|(k, c)| if k == 0 { c.clone() } else { Expr::fn2(sym::TIMES, c.clone(), Expr::fn2(sym::POWER, d.clone(), int(k as i64))) }).collect())
}
/// Series[f, {x, a, n}] for functions such as BesselJ and Gamma.
pub fn series(cx: &mut Cx, f: &Expr, x: &Expr, a: &Expr, n: i64) -> R<Option<Expr>> {
    if n > 24 || a.contains(x) { return Ok(None); }
    let spec = list(vec![x.clone(), a.clone(), int(n)]);
    let mut seen: Option<Expr> = None;
    // A pole in front takes some of the orders away. Once more of them change nothing, there are enough
    for more in [0, 2, 5, 9] {
        let Some(g) = nearby(cx, f, x, a, n.max(0) + more)? else { return Ok(None) };
        if g == *f { return Ok(None); }
        let Some(g) = cx.glance(&g, 100_000_000)? else { return Ok(None) };
        let Some(s) = cx.glance(&Expr::call("Series", vec![g, spec.clone()]), 200_000_000)?.filter(|s| !unfinished(s) && !s.contains(&Expr::sym(NAMELESS))) else { return Ok(None) };
        let same = match &seen { Some(t) => *t == s || cx.glance(&put("Simplify[Normal[ss] - Normal[tt]]", &[("ss", &s), ("tt", t)]), 60_000_000)?.is_some_and(|d| d.is_int(0)), None => false };
        if same { return compared(cx, f, x, a, n, s); }
        seen = Some(s);
    }
    Ok(None)
}
/// The function and its series at two places nearby.
fn compared(cx: &mut Cx, f: &Expr, x: &Expr, a: &Expr, n: i64, s: Expr) -> R<Option<Expr>> {
    let Some(p) = cx.glance(&Expr::call("Normal", vec![s.clone()]), 20_000_000)? else { return Ok(None) };
    if letters(f).iter().any(|l| l != x) { return Ok(Some(s)); }
    let Some(c) = value_of(cx, a)? else { return Ok(Some(s)) };
    let mut off = vec![];
    for h in [0.08, 0.04] {
        let to = Expr::real(c + h);
        let (Some(u), Some(v)) = (value_of(cx, &at(f, x, &to))?, value_of(cx, &at(&p, x, &to))?) else { return Ok(Some(s)) };
        off.push(((u - v).abs(), u.abs()));
    }
    let small = |k: usize| off[k].0 <= 1e-9 * (1.0 + off[k].1);
    // Half the distance has to divide the rest by 2^(n + 1), or nearly so
    Ok((small(0) && small(1) || small(1) || off[1].0 <= off[0].0 * 0.75f64.powi(n.max(0) as i32 + 1).max(1e-3) * 1.2).then_some(s))
}
/// Series[f, {x, a, n}, {y, b, m}]: by `x` first, and every coefficient by `y`.
pub fn several(cx: &mut Cx, a: &[Expr]) -> F {
    let mut ends = vec![];
    let mut sum = vec![a[0].clone()];
    for r in &a[1..] {
        let Some([x, at_, n]) = r.args_if(sym::LIST) else { return cx.refuse(Kind::Input, "Write series as Series[f, {x, a, n}, {y, b, m}]") };
        let Some(n) = n.as_i64().filter(|n| (0..=20).contains(n)) else { return cx.refuse(Kind::Input, "The order of a series in several letters is a whole number from 0 to 20 here") };
        unknown(cx, x)?;
        let mut next = vec![];
        for t in &sum {
            if !t.contains(x) { next.push(t.clone()); continue; }
            let Some(s) = found(cx, "Normal[Series[tt, {xx, aa, nn}]]", &[("tt", t), ("xx", x), ("aa", at_), ("nn", &int(n))])? else { return Ok(Found::Nothing) };
            if has_head(&s, "Series") || has_head(&s, "Normal") { return Ok(Found::Nothing); }
            next.extend(s.args_if(sym::PLUS).map_or(vec![s.clone()], |v| v.to_vec()));
        }
        sum = next;
        ends.push(Expr::call("O", vec![Expr::fn2(sym::POWER, minus(x, at_), int(n + 1))]));
    }
    let Some(v) = found(cx, "Expand[ee]", &[("ee", &Expr::of(sym::PLUS, sum))])? else { return Ok(Found::Nothing) };
    Ok(Found::Weak(cx.value(&Expr::of(sym::PLUS, std::iter::once(v).chain(ends).collect()))?, Basis::Sampled))
}
/// The coefficient of `x^n` for every `n`: of a quotient by its transform, otherwise by the rule behind the first ones, which
/// is tried on the next ones.
pub fn general(cx: &mut Cx, f: &Expr, x: &Expr, a: &Expr, n: &Expr) -> F {
    if n.as_sym().is_none() || f.contains(n) || a.contains(x) { return Ok(Found::Nothing); }
    let f = at(f, x, &Expr::fn2(sym::PLUS, x.clone(), a.clone()));
    let from = Expr::fn2(sym::GREATER_EQUAL, n.clone(), int(0));
    let rational = cx.glance(&put("PolynomialQ[Numerator[Together[ff]], xx] && PolynomialQ[Denominator[Together[ff]], xx]", &[("ff", &f), ("xx", x)]), 30_000_000)?.is_some_and(|v| v.is(sym::TRUE));
    let mut out = None;
    if rational {
        let z = Expr::sym("\u{1}z");
        out = found(cx, "Simplify[InverseZTransform[Together[ff /. xx -> 1/zz], zz, nn]]", &[("ff", &f), ("xx", x), ("zz", &z), ("nn", n)])?.filter(|v| !has_head(v, "InverseZTransform") && !has_head(v, "DiscreteDelta") && !has_head(v, "KroneckerDelta"));
    }
    // A power of a straight line has the binomial coefficients, for every exponent
    if let Some([b, p]) = f.args_if(sym::POWER).filter(|v| v[0].contains(x) && !v[1].contains(x)) {
        if let Some([c, d]) = found(cx, "CoefficientList[bb, xx]", &[("bb", b), ("xx", x)])?.and_then(|c| elements(&c)).as_deref() {
            if !c.is_int(0) && p.as_i64().is_none_or(|p| p > 0) && p.as_rat().is_none_or(|p| p.is_int()) {
                cx.covers(from)?;
                return Ok(Found::Weak(short(cx, &put("Binomial[pp, nn] cc^(pp - nn) dd^nn", &[("pp", p), ("nn", n), ("cc", c), ("dd", d)]))?, Basis::Certified));
            }
        }
    }
    let few = list(vec![x.clone(), int(0), int(27)]);
    let Some(c) = found(cx, "PadRight[CoefficientList[Normal[Series[ff, rr]], xx], 28]", &[("ff", &f), ("rr", &few), ("xx", x)])?.and_then(|c| elements(&c)) else { return Ok(Found::Nothing) };
    if c.len() != 28 || c.iter().any(|c| c.contains(x)) { return Ok(Found::Nothing); }
    let fits = |cx: &mut Cx, v: &Expr, c: &[Expr], from: usize| -> R<bool> {
        for (k, c) in c.iter().enumerate().skip(from) {
            let Some(d) = cx.glance(&put("Simplify[dd]", &[("dd", &minus(&at(v, n, &int(k as i64)), c))]), 20_000_000)? else { return Ok(false) };
            if !d.is_int(0) { return Ok(false); }
        }
        Ok(true)
    };
    if let Some(v) = out {
        if fits(cx, &v, &c, 0)? {
            cx.covers(from)?;
            return Ok(Found::Weak(v, Basis::Certified));
        }
    }
    // Every term, or every second one with zeros between them
    let odd = (c.iter().step_by(2).all(|c| c.is_int(0)), c.iter().skip(1).step_by(2).all(|c| c.is_int(0)));
    let row: Vec<Expr> = match odd { (true, false) => c.iter().skip(1).step_by(2).cloned().collect(), (false, true) => c.iter().step_by(2).cloned().collect(), _ => c.clone() };
    for skip in 0..2usize {
        let j = Expr::sym("\u{1}j");
        let first = list(row[skip..row.len() - 4].to_vec());
        let Some(v) = found(cx, "FindSequenceFunction[cc, jj]", &[("cc", &first), ("jj", &j)])?.filter(|v| !has_head(v, "FindSequenceFunction") && !has_head(v, "RSolve")) else { continue };
        let index = match odd { (true, false) => put("(nn - 1)/2 + 1 - ss", &[("nn", n), ("ss", &int(skip as i64))]), (false, true) => put("nn/2 + 1 - ss", &[("nn", n), ("ss", &int(skip as i64))]), _ => put("nn + 1 - ss", &[("nn", n), ("ss", &int(skip as i64))]) };
        // The sequence counts from 1, and Binomial[2 n + 2, n + 1] is 2 (2 n + 1)/(n + 1) Binomial[2 n, n]
        let up = put("nn + 1", &[("nn", n)]);
        let v = cx.value(&at(&v, &j, &index))?.rebuild_with(&|_| None, &mut |t| match t.args_of("Binomial") { Some([a, b]) if quod_engine::simplify::simplify(&minus(b, &up)).is_int(0) && quod_engine::simplify::simplify(&minus(a, &put("2 nn + 2", &[("nn", n)]))).is_int(0) => put("2 (2 nn + 1)/(nn + 1) Binomial[2 nn, nn]", &[("nn", n)]), _ => t });
        let mut forms = vec![short(cx, &v)?];
        for how in ["Simplify[Factor[vv]]", "FunctionExpand[FullSimplify[vv]]"] {
            if let Some(w) = found(cx, how, &[("vv", &v)])? { if w.leaves() < forms[0].leaves() && fits(cx, &w, &c[..skip + 8], skip)? { forms.insert(0, w); } }
        }
        let v = forms.remove(0);
        let v = match odd { (true, false) => put("Piecewise[{{vv, Mod[nn, 2] == 1}}, 0]", &[("vv", &v), ("nn", n)]), (false, true) => put("Piecewise[{{vv, Mod[nn, 2] == 0}}, 0]", &[("vv", &v), ("nn", n)]), _ => v };
        let first = if matches!(odd, (false, false)) { skip } else { 2 * skip };
        if !fits(cx, &v, &c, first)? { continue; }
        cx.covers(Expr::fn2(sym::GREATER_EQUAL, n.clone(), int(first as i64)))?;
        cx.note("The rule was found from the first coefficients, and the next ones agree with it. That is no proof for all of them.");
        return Ok(Found::Weak(v, Basis::Sampled));
    }
    Ok(Found::Nothing)
}
/// The coefficient of `x^n` about 0 where the function depends on `1/x` and has no other place without a value.
pub fn essential(cx: &mut Cx, f: &Expr, x: &Expr, n: i64) -> R<Option<Expr>> {
    let w = Expr::sym("\u{1}w");
    let Some(g) = found(cx, "PowerExpand[Simplify[ff /. xx -> 1/ww]]", &[("ff", f), ("xx", x), ("ww", &w)])? else { return Ok(None) };
    let mut fine = true;
    g.visit(&mut |t| {
        if !t.contains(&w) || t.is_atom() { return false; }
        fine &= match t.head_name() {
            Some("Plus" | "Times" | "Sin" | "Cos" | "Exp" | "Sinh" | "Cosh") => true,
            Some("Power") => match t.args() { [b, k] => if b.contains(&w) { k.as_i64().is_some_and(|k| k > 0 || *b == w) } else { true }, _ => false },
            _ => false,
        };
        true
    });
    // E^(1/w) would have to be expanded the other way at the same time
    let mut inside = false;
    g.visit(&mut |t| { if !matches!(t.head_name(), Some("Plus" | "Times")) && t.args().iter().any(|u| u.any(&mut |s| s.args_if(sym::POWER).is_some_and(|p| p[0] == w && p[1].as_rat().is_some_and(|k| k.is_neg())))) { inside = true; } true });
    if !fine || inside { return Ok(None); }
    found(cx, "SeriesCoefficient[gg, {ww, 0, nn}]", &[("gg", &g), ("ww", &w), ("nn", &int(-n))]).map(|v| v.filter(|v| !v.contains(&w) && !has_head(v, "SeriesCoefficient")))
}

// ---------- limits and sums ----------
/// `3^n + 5^n` as `5^n (1 + (3/5)^n)` in powers and logarithms, and `Exp[1/x - Exp[-x]]` in a sum as `Exp[1/x] Exp[-Exp[-x]]`.
fn leading(cx: &mut Cx, f: &Expr, x: &Expr, more: bool) -> R<Option<Expr>> {
    // c b^(k x) with a number b
    let base = |t: &Expr| -> Option<f64> {
        let mut b = 1.0;
        for g in crate::families::factors(t) {
            if let Some([p, e]) = g.args_if(sym::POWER) {
                if !p.contains(x) && e.contains(x) { b *= quod_engine::numeric::real(p)?.powf(quod_engine::numeric::real(&at(e, x, &int(1)))? - quod_engine::numeric::real(&at(e, x, &int(0)))?); }
            }
        }
        (b.is_finite() && b > 0.0).then_some(b)
    };
    let mut change = false;
    let g = f.rebuild_with(&|_| None, &mut |t| {
        let (log, sum) = match (t.head_name(), t.args()) { (Some("Log"), [u]) => (true, u.clone()), (Some("Power"), [u, k]) if k.contains(x) => (false, u.clone()), _ => return t };
        let Some(v) = sum.args_if(sym::PLUS) else { return t };
        let Some(b) = v.iter().map(&base).collect::<Option<Vec<f64>>>() else { return t };
        let big = (0..v.len()).max_by(|i, j| b[*i].total_cmp(&b[*j])).unwrap();
        let ok = b[big] > 1.0 && b.iter().enumerate().all(|(i, c)| i == big || *c < b[big] * (1.0 - 1e-12)) && v[big].args_if(sym::POWER).is_some_and(|p| p[1] == *x && p[0].as_rat().is_some());
        if !ok { return t; }
        change = true;
        let top = v[big].args()[0].clone();
        let rest = Expr::of(sym::PLUS, std::iter::once(int(1)).chain(v.iter().enumerate().filter(|(i, _)| *i != big).map(|(_, w)| match w.args_if(sym::POWER) { Some([p, e]) if e == x => put("(pp/tt)^xx", &[("pp", p), ("tt", &top), ("xx", x)]), _ => put("ww tt^(-xx)", &[("ww", w), ("tt", &top), ("xx", x)]) })).collect());
        if log { put("xx Log[tt] + Log[rr]", &[("xx", x), ("tt", &top), ("rr", &rest)]) } else { put("tt^(xx kk) rr^kk", &[("tt", &top), ("xx", x), ("rr", &rest), ("kk", &t.args()[1])]) }
    });
    if change { return cx.glance(&g, 20_000_000); }
    let e = put("E", &[]);
    let split = |t: &Expr| t.args_if(sym::POWER).is_some_and(|p| p[0] == e && p[1].args_if(sym::PLUS).is_some_and(|v| v.iter().any(|s| s.any(&mut |q| q.args_if(sym::POWER).is_some_and(|q| q[0] == e && q[1].contains(x))) && v.iter().any(|s| s.contains(x)))));
    if !f.any(&mut |t| split(t)) { return Ok(None); }
    // Kept apart by letters, or the product becomes one power again
    let mut parts: Vec<(Expr, Expr)> = vec![];
    let g = f.rebuild_with(&|_| None, &mut |t| {
        if !split(&t) { return t; }
        let (deep, flat): (Vec<Expr>, Vec<Expr>) = t.args()[1].args().iter().cloned().partition(|s| s.any(&mut |q| q.args_if(sym::POWER).is_some_and(|q| q[0] == e && q[1].contains(x))));
        let (d, r) = (Expr::of(sym::PLUS, deep), Expr::fn2(sym::POWER, e.clone(), Expr::of(sym::PLUS, flat)));
        // Small ones only: Exp[d] = 1 + d + d^2/2 + ...
        let name = Expr::sym(&format!("\u{1}d{}", parts.len()));
        parts.push((name.clone(), d));
        Expr::fn2(sym::TIMES, r, Expr::fn2(sym::PLUS, int(1), name))
    });
    let mut g = g;
    for (n, d) in &parts {
        if !cx.glance(&put("Limit[dd, xx -> Infinity]", &[("dd", d), ("xx", x)]), 50_000_000)?.is_some_and(|v| v.is_int(0)) { return Ok(None); }
        g = at(&g, n, &put(if more { "dd + dd^2/2 + dd^3/6 + dd^4/24 + dd^5" } else { "dd + dd^2/2 + dd^3/6 + dd^4/24" }, &[("dd", d)]));
    }
    Ok(cx.glance(&put("Expand[gg]", &[("gg", &g)]), 50_000_000)?.filter(|g| g != f))
}
/// Limits towards Infinity of harmonic numbers and their like, and of a sign that changes all the time.
pub fn limit(cx: &mut Cx, f: &Expr, x: &Expr, to: &Expr) -> F {
    if to.is(sym::INFINITY) { match of_quotient(cx, f, x)? { Found::Nothing => {} r => return Ok(r) } }
    match one_limit(cx, f, x, to)? { Found::Nothing => {} r => return Ok(r) }
    if let Some(g) = split_logs(cx, f, x, to)? {
        if let Some(v) = cx.glance(&put("Limit[gg, xx -> aa]", &[("gg", &g), ("xx", x), ("aa", to)]), 200_000_000)?.filter(|v| !has_head(v, "Limit")) { return Ok(Found::Weak(v, Basis::Certified)); }
    }
    if to.is(sym::INFINITY) { if let Some(v) = by_growth(cx, f, x)? { return Ok(Found::Weak(v, Basis::Certified)); } }
    if to.is_int(0) {
        // As 1/x grows. That it goes to 0 is true for complex powers, from the left, as well
        let log = Expr::fn1(sym::LOG, x.clone());
        let g = at(&at(&at(f, &log, &Expr::sym("\u{1}l")), x, &put("1/xx", &[("xx", x)])), &Expr::sym("\u{1}l"), &minus(&int(0), &log));
        if let Some(g) = found(cx, "PowerExpand[gg]", &[("gg", &g)])? { if let Some(v) = by_growth(cx, &g, x)?.filter(|v| v.is_int(0)) { return Ok(Found::Weak(v, Basis::Certified)); } }
    }
    Ok(Found::Nothing)
}
/// A limit that is claimed for all letters, such as 0 for a^x/x, is wrong if it is another one for some number in their place.
/// This can only take a claim away: that none of these numbers speaks against it is no proof.
pub fn contradicted(cx: &mut Cx, f: &Expr, x: &Expr, to: &Expr, how: Option<&Expr>, v: &Expr) -> R<Option<String>> {
    let names: Vec<Expr> = letters(f).into_iter().filter(|l| l != x).collect();
    if names.is_empty() || names.len() > 4 || x.as_sym().is_none() { return Ok(None); }
    const TRY: [(i64, i64); 6] = [(2, 7), (41, 1), (-9, 7), (1, 50), (13, 9), (-37, 1)];
    for k in 0..3 {
        let (mut g, mut want, mut end, mut said) = (f.clone(), v.clone(), to.clone(), vec![]);
        for (i, n) in names.iter().enumerate() {
            let fits = (0..TRY.len()).map(|j| TRY[(k + i + j) % TRY.len()]).map(|(p, q)| Expr::frac(p, q)).find(|c| {
                [sym::GREATER, sym::LESS, sym::UNEQUAL].iter().all(|h| cx.decide(&Expr::fn2(*h, n.clone(), c.clone())) != Some(true)) && cx.decide(&Expr::fn2(sym::EQUAL, n.clone(), c.clone())) != Some(false)
                    && [sym::GREATER, sym::LESS].iter().all(|h| cx.decide(&Expr::fn2(*h, n.clone(), int(0))) != Some(true) || cx.decide(&Expr::fn2(*h, c.clone(), int(0))) == Some(true))
                    && (cx.decide(&Expr::call("Element", vec![n.clone(), Expr::sym("Integers")])) != Some(true) || c.as_i64().is_some())
            });
            let Some(c) = fits else { return Ok(None) };
            (g, want, end) = (at(&g, n, &c), at(&want, n, &c), at(&end, n, &c));
            said.push(format!("{n} = {c}"));
        }
        let Some(r) = cx.glance(&Expr::call("Limit", [vec![g, Expr::fn2(sym::RULE, x.clone(), end)], how.cloned().into_iter().collect()].concat()), 100_000_000)? else { continue };
        let Some(w) = cx.glance(&want, 20_000_000)? else { continue };
        if r == w || [&r, &w].iter().any(|e| ["Limit", "Interval"].iter().any(|h| has_head(e, h)) || e.any(&mut |t| ["Indeterminate", "ComplexInfinity", "I"].iter().any(|n| t.is_sym(n)))) { continue; }
        let (a, b) = (r.any(&mut |t| t.is(sym::INFINITY)), w.any(&mut |t| t.is(sym::INFINITY)));
        let differ = if a || b { a != b || crate::improper::is_up(&r).is_some() && crate::improper::is_up(&w).is_some() } else {
            match (crate::tool::value_of(cx, &r)?, crate::tool::value_of(cx, &w)?) { (Some(r), Some(w)) => (r - w).abs() > 1e-7 * (1.0 + r.abs()), _ => false }
        };
        if differ { return Ok(Some(format!("This limit depends on the letters: with {} it is {}, which is not what holds for other values. Say what is known about them, as in Assumptions -> {} > 1", said.join(", "), r.text(60).0, names[0]))); }
    }
    Ok(None)
}
/// Exp[c x^k] is nothing against x^p below it, and that nothing against Log[x]^q: the first exponent with a sign decides.
fn by_growth(cx: &mut Cx, f: &Expr, x: &Expr) -> R<Option<Expr>> {
    let (mut up, mut p, mut q, mut front) = (vec![], vec![], vec![], vec![]);
    let log = Expr::fn1(sym::LOG, x.clone());
    for g in crate::families::factors(f) {
        if !g.contains(x) { front.push(g); continue; }
        let (b, e) = match g.args_if(sym::POWER) { Some([b, e]) => (b.clone(), e.clone()), _ => (g.clone(), int(1)) };
        if !b.contains(x) { up.push(Expr::of(sym::TIMES, vec![e, Expr::fn1(sym::LOG, b)])); } else if e.contains(x) { return Ok(None); } else if b == *x { p.push(e); } else if b == log { q.push(e); } else { return Ok(None); }
    }
    let mut signs = vec![];
    // b^(c x) alone: the sign of Log[b] is which side of 1 the base is on
    let alone = match &up[..] { [u] => u.args_if(sym::TIMES).and_then(|v| v.iter().position(|t| t.args_if(sym::LOG).is_some_and(|b| !b[0].is(sym::E))).map(|k| (v[k].args()[0].clone(), Expr::of(sym::TIMES, v.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, t)| t.clone()).collect())))), _ => None };
    if let Some((b, e)) = alone {
        let Some(c) = found(cx, "Coefficient[Expand[ee], xx]", &[("ee", &e), ("xx", x)])? else { return Ok(None) };
        if found(cx, "Expand[ee - cc xx]", &[("ee", &e), ("cc", &c), ("xx", x)])?.is_none_or(|r| r.contains(x)) { return Ok(None); }
        let mut known = |h, e: &Expr, v: i64| cx.decide(&Expr::fn2(h, e.clone(), int(v))) == Some(true);
        let side = if known(sym::GREATER, &b, 0) && known(sym::LESS, &b, 1) { -1 } else if known(sym::GREATER, &b, 1) { 1 } else { return Ok(None) };
        let way = if known(sym::GREATER, &c, 0) { 1 } else if known(sym::LESS, &c, 0) { -1 } else { return Ok(None) };
        signs.push(int(side * way));
    } else if !up.is_empty() {
        let Some(c) = found(cx, "CoefficientList[Expand[uu], xx]", &[("uu", &Expr::of(sym::PLUS, up)), ("xx", x)])?.and_then(|c| elements(&c)) else { return Ok(None) };
        signs.extend(c.into_iter().skip(1).rev());
    }
    for v in [p, q] { if !v.is_empty() { signs.push(Expr::of(sym::PLUS, v)); } }
    for s in signs {
        let s = cx.value(&s)?;
        if cx.decide(&Expr::fn2(sym::LESS, s.clone(), int(0))) == Some(true) { return Ok(Some(int(0))); }
        if cx.decide(&Expr::fn2(sym::GREATER, s.clone(), int(0))) == Some(true) {
            let front = Expr::of(sym::TIMES, front);
            for (h, v) in [(sym::GREATER, 1), (sym::LESS, -1)] { if cx.decide(&Expr::fn2(h, front.clone(), int(0))) == Some(true) { return Ok(Some(cx.value(&Expr::of(sym::TIMES, vec![int(v), Expr::symbol(sym::INFINITY)]))?)); } }
            return Ok(None);
        }
        if !s.is_int(0) { return Ok(None); }
    }
    Ok(None)
}
/// Log[Cosh[u]] as u + Log[(1 + Exp[-2 u])/2], and Log[a + Exp[u]] as u + Log[1 + a Exp[-u]], where u grows.
fn split_logs(cx: &mut Cx, f: &Expr, x: &Expr, to: &Expr) -> R<Option<Expr>> {
    if !to.is(sym::INFINITY) { return Ok(None); }
    let mut all: Vec<(Expr, Expr, Expr)> = vec![];
    f.visit(&mut |t| {
        if let Some([w]) = t.args_if(sym::LOG) {
            match (w.head_name(), w.args()) {
                (Some("Cosh"), [u]) => all.push((t.clone(), u.clone(), put("uu + Log[(1 + Exp[-2 uu])/2]", &[("uu", u)]))),
                (Some("Sinh"), [u]) => all.push((t.clone(), u.clone(), put("uu + Log[(1 - Exp[-2 uu])/2]", &[("uu", u)]))),
                (Some("Plus"), v) => if let Some(u) = v.iter().find_map(|e| e.args_if(sym::POWER).filter(|p| p[0].is(sym::E) && p[1].contains(x)).map(|p| p[1].clone())) {
                    let with = Expr::of(sym::PLUS, v.iter().map(|e| put("Expand[ee Exp[-uu]]", &[("ee", e), ("uu", &u)])).collect());
                    all.push((t.clone(), u.clone(), put("uu + Log[ww]", &[("uu", &u), ("ww", &with)])));
                }
                _ => {}
            }
        }
        true
    });
    let mut g = f.clone();
    for (t, u, w) in &all {
        if !cx.glance(&put("Limit[uu, xx -> Infinity]", &[("uu", u), ("xx", x)]), 30_000_000)?.is_some_and(|v| v.is(sym::INFINITY)) { continue; }
        g = at(&g, t, w);
    }
    if g == *f { return Ok(None); }
    Ok(found(cx, "Expand[gg]", &[("gg", &g)])?.filter(|g| g != f))
}
/// A quotient of polynomials with letters in them, far out: the coefficients of the highest powers.
fn of_quotient(cx: &mut Cx, f: &Expr, x: &Expr) -> F {
    if !f.contains(x) || letters(f).iter().all(|l| l == x) { return Ok(Found::Nothing); }
    let Some(r) = found(cx, "With[{t = Together[ff]}, If[PolynomialQ[Numerator[t], xx] && PolynomialQ[Denominator[t], xx], {CoefficientList[Expand[Numerator[t]], xx], CoefficientList[Expand[Denominator[t]], xx]}, 0]]", &[("ff", f), ("xx", x)])?.and_then(|r| elements(&r)) else { return Ok(Found::Nothing) };
    let [p, q] = &r[..] else { return Ok(Found::Nothing) };
    let (Some(p), Some(q)) = (elements(p), elements(q)) else { return Ok(Found::Nothing) };
    let (Some(up), Some(low)) = (p.last(), q.last()) else { return Ok(Found::Nothing) };
    if p.len() <= q.len() {
        let v = if p.len() < q.len() { int(0) } else { cx.value(&put("Simplify[uu/ll]", &[("uu", up), ("ll", low)]))? };
        if !low.variables().is_empty() { cx.covers(Expr::fn2(sym::UNEQUAL, low.clone(), int(0)))?; }
        return Ok(Found::Weak(v, Basis::Certified));
    }
    let s = cx.value(&Expr::of(sym::TIMES, vec![up.clone(), low.clone()]))?;
    for (h, v) in [(sym::GREATER, 1), (sym::LESS, -1)] { if cx.decide(&Expr::fn2(h, s.clone(), int(0))) == Some(true) { return Ok(Found::Weak(cx.value(&Expr::of(sym::TIMES, vec![int(v), Expr::symbol(sym::INFINITY)]))?, Basis::Certified)); } }
    Ok(Found::Nothing)
}
fn one_limit(cx: &mut Cx, f: &Expr, x: &Expr, to: &Expr) -> F {
    if !to.is(sym::INFINITY) {
        if to.any(&mut |t| t.is(sym::INFINITY)) || to.contains(x) { return Ok(Found::Nothing); }
        // The functions as they are near that place. If more orders change nothing, there are enough
        let mut ends = vec![];
        for n in [3, 6] {
            let Some(g) = nearby(cx, f, x, to, n)?.filter(|g| g != f) else { return Ok(Found::Nothing) };
            let Some(v) = cx.glance(&put("Limit[gg, xx -> aa]", &[("gg", &g), ("xx", x), ("aa", to)]), 200_000_000)?.filter(|v| !has_head(v, "Limit") && !v.contains(&Expr::sym(NAMELESS))) else { return Ok(Found::Nothing) };
            ends.push(v);
        }
        return Ok(if ends[0] == ends[1] { Found::Weak(ends[0].clone(), Basis::Certified) } else { Found::Nothing });
    }
    // What is left out of an exponential series is less than one more power of it. That much more must change nothing
    let mut seen: Option<Expr> = None;
    for more in [false, true] {
        let Some(g) = leading(cx, f, x, more)? else { break };
        let Some(v) = cx.glance(&put("Limit[gg, xx -> Infinity]", &[("gg", &g), ("xx", x)]), 300_000_000)?.filter(|v| !has_head(v, "Limit")) else { return Ok(Found::Nothing) };
        match seen { None => seen = Some(v), Some(s) => return Ok(if s == v { Found::Weak(v, Basis::Certified) } else { Found::Nothing }) }
    }
    // (-1)^n: along the even and along the odd numbers
    let turns = |t: &Expr| t.args_if(sym::POWER).is_some_and(|p| p[0].is_int(-1) && p[1].contains(x));
    if f.any(&mut |t| turns(t)) {
        let m = Expr::sym("\u{1}m");
        let mut ends = vec![];
        for r in [0, 1] {
            let g = f.rebuild_with(&|t| turns(t).then(|| put("(-1)^pp", &[("pp", &at(&t.args()[1], x, &put("2 mm + rr", &[("mm", &m), ("rr", &int(r))])))])), &mut |t| t);
            let g = at(&g, x, &put("2 mm + rr", &[("mm", &m), ("rr", &int(r))]));
            let Some(g) = found(cx, "Simplify[gg, Element[mm, Integers]]", &[("gg", &g), ("mm", &m)])? else { return Ok(Found::Nothing) };
            if g.any(&mut |t| t.args_if(sym::POWER).is_some_and(|p| p[0].is_int(-1))) { return Ok(Found::Nothing); }
            let Some(v) = cx.glance(&put("Limit[gg, mm -> Infinity]", &[("gg", &g), ("mm", &m)]), 200_000_000)?.filter(|v| !has_head(v, "Limit")) else { return Ok(Found::Nothing) };
            ends.push(v);
        }
        if ends[0] == ends[1] || cx.glance(&put("Simplify[aa - bb]", &[("aa", &ends[0]), ("bb", &ends[1])]), 20_000_000)?.is_some_and(|d| d.is_int(0)) {
            cx.note(format!("For whole {x}: the even and the odd numbers lead to the same value."));
            return Ok(Found::Weak(ends[0].clone(), Basis::Certified));
        }
        return cx.refuse(Kind::Undefined, format!("This limit does not exist: along the even numbers it goes to {}, along the odd ones to {}", ends[0].text(60).0, ends[1].text(60).0));
    }
    // What is left out is smaller than 1/u^9. If that much more changes nothing, the limit is the right one
    let mut ends = vec![];
    for extra in [0, 1] {
        let mut any = false;
        let g = f.rebuild_with(&|_| None, &mut |t| {
            let way = match (t.head_name(), t.args()) {
                (Some("HarmonicNumber"), [_]) => "Log[uu] + EulerGamma + 1/(2 uu) - 1/(12 uu^2) + 1/(120 uu^4) - 1/(252 uu^6) + 1/(240 uu^8) + ee/uu^9",
                (Some("PolyGamma"), [o, _]) if o.is_int(0) => "Log[uu] - 1/(2 uu) - 1/(12 uu^2) + 1/(120 uu^4) - 1/(252 uu^6) + 1/(240 uu^8) + ee/uu^9",
                (Some("PolyGamma"), [o, _]) if o.is_int(1) => "1/uu + 1/(2 uu^2) + 1/(6 uu^3) - 1/(30 uu^5) + 1/(42 uu^7) + ee/uu^8",
                (Some("LogGamma"), [_]) => "(uu - 1/2) Log[uu] - uu + Log[2 Pi]/2 + 1/(12 uu) - 1/(360 uu^3) + 1/(1260 uu^5) + ee/uu^7",
                (Some("Erfc"), [_]) => "Exp[-uu^2]/(uu Sqrt[Pi]) (1 - 1/(2 uu^2) + 3/(4 uu^4) - 15/(8 uu^6) + ee/uu^8)",
                (Some("Erf"), [_]) => "1 - Exp[-uu^2]/(uu Sqrt[Pi]) (1 - 1/(2 uu^2) + 3/(4 uu^4) - 15/(8 uu^6) + ee/uu^8)",
                (Some("Erfi"), [_]) => "Exp[uu^2]/(uu Sqrt[Pi]) (1 + 1/(2 uu^2) + 3/(4 uu^4) + 15/(8 uu^6) + ee/uu^8)",
                (Some("ExpIntegralEi" | "LogIntegral"), [_]) => "Exp[uu]/uu (1 + 1/uu + 2/uu^2 + 6/uu^3 + 24/uu^4 + ee/uu^5)",
                _ => return t,
            };
            // LogIntegral[u] is ExpIntegralEi[Log[u]]
            let u = if t.head_name() == Some("LogIntegral") { Expr::fn1(sym::LOG, t.args()[0].clone()) } else { t.args()[t.len() - 1].clone() };
            if !u.contains(x) { return t; }
            any = true;
            put(way, &[("uu", &u), ("ee", &int(extra))])
        });
        if !any { return Ok(Found::Nothing); }
        // All arguments have to grow
        let mut us = vec![];
        f.visit(&mut |t| { if matches!(t.head_name(), Some("HarmonicNumber" | "PolyGamma" | "LogGamma" | "Erf" | "Erfc" | "Erfi" | "ExpIntegralEi" | "LogIntegral")) && t.contains(x) { us.push(t.args()[t.len() - 1].clone()); } true });
        for u in us { if !cx.glance(&put("Limit[uu, xx -> Infinity]", &[("uu", &u), ("xx", x)]), 60_000_000)?.is_some_and(|v| v.is(sym::INFINITY)) { return Ok(Found::Nothing); } }
        let Some(v) = cx.glance(&put("Limit[gg, xx -> Infinity]", &[("gg", &g), ("xx", x)]), 300_000_000)?.filter(|v| !has_head(v, "Limit")) else { return Ok(Found::Nothing) };
        ends.push(v);
    }
    Ok(if ends[0] == ends[1] { Found::Weak(ends[0].clone(), Basis::Certified) } else { Found::Nothing })
}
/// A sum with `Zeta[k] - 1`: written out as a double sum and added up the other way round.
pub fn zetas(cx: &mut Cx, f: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> F {
    if !hi.is(sym::INFINITY) { return Ok(Found::Nothing); }
    let mut all = vec![];
    f.visit(&mut |t| { if t.head_name() == Some("Zeta") && t.len() == 1 && t.contains(k) && !all.contains(t) { all.push(t.clone()); } true });
    let [z] = &all[..] else { return Ok(Found::Nothing) };
    let (w, m) = (Expr::sym("\u{1}w"), Expr::sym("\u{1}m"));
    let g = f.rebuild_with(&|t| (t == z).then(|| w.clone()), &mut |t| t);
    let Some(v) = found(cx, "{Simplify[gg /. ww -> 1], Simplify[D[gg, ww]]}", &[("gg", &g), ("ww", &w)])?.and_then(|v| elements(&v)) else { return Ok(Found::Nothing) };
    if !v[0].is_int(0) || v[1].contains(&w) { return Ok(Found::Nothing); }
    let row = put("dd mm^(-uu)", &[("dd", &v[1]), ("mm", &m), ("uu", &z.args()[0])]);
    let given = put("Element[mm, Integers] && mm >= 2", &[("mm", &m)]);
    let Some(inner) = found(cx, "Assuming[aa, Simplify[Sum[rr, {kk, ll, Infinity}]]]", &[("aa", &given), ("rr", &row), ("kk", k), ("ll", lo)])?.filter(|v| !v.contains(k)) else { return Ok(Found::Nothing) };
    let mut v = None;
    for how in ["Simplify[Sum[ii, {mm, 2, Infinity}]]", "Simplify[Sum[Apart[ii], {mm, 2, Infinity}]]"] {
        if v.is_none() { v = found(cx, how, &[("ii", &inner), ("mm", &m)])?.filter(|v| !v.contains(&m)); }
    }
    let Some(v) = v else { return Ok(Found::Nothing) };
    let want = value_of(cx, &put("NSum[ff, {kk, ll, Infinity}]", &[("ff", f), ("kk", k), ("ll", lo)]))?;
    // By hand, if that gave none: Zeta[k] - 1 falls by half from one to the next
    let direct = match (want, lo.as_i64()) { (None, Some(l)) => { let mut s = 0.0; for j in l..l + 60 { match value_of(cx, &at(f, k, &int(j)))? { Some(v) => s += v, None => return Ok(Found::Nothing) } } Some(s) } (w, _) => w };
    let (Some(a), Some(b)) = (value_of(cx, &v)?, direct) else { return Ok(Found::Nothing) };
    if !same(a, b, 1e-6) { return Ok(Found::Nothing); }
    cx.note("Zeta[s] - 1 is the sum of m^(-s) from m = 2, and the two sums were taken in the other order.");
    Ok(Found::Weak(v, Basis::Certified))
}
/// What Abel makes of a sum that does not converge: the limit of the power series from below.
pub fn abel(cx: &mut Cx, f: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> F {
    if !hi.is(sym::INFINITY) { return Ok(Found::Again(Expr::call("Sum", vec![f.clone(), list(vec![k.clone(), lo.clone(), hi.clone()])]))); }
    let t = Expr::sym("\u{1}t");
    let Some(s) = found(cx, "Assuming[0 < tt < 1, Simplify[Sum[ff tt^kk, {kk, ll, Infinity}]]]", &[("tt", &t), ("ff", f), ("kk", k), ("ll", lo)])?.filter(|s| !s.contains(k)) else { return Ok(Found::Nothing) };
    let Some(v) = cx.glance(&put("Limit[ss, tt -> 1, Direction -> \"FromBelow\"]", &[("ss", &s), ("tt", &t)]), 100_000_000)?.filter(|v| !has_head(v, "Limit")) else { return Ok(Found::Nothing) };
    if v.any(&mut |t| t.is(sym::INFINITY) || t.is(sym::INDETERMINATE)) { return cx.refuse(Kind::Undefined, "This sum has no value in Abel's sense either"); }
    cx.note(format!("The sum itself may not converge. Abel's value is the limit of {} for {} towards 1.", at(&s, &t, &Expr::sym("t")).text(80).0, "t"));
    Ok(Found::Weak(v, Basis::Certified))
}

// ---------- recurrences that are not linear ----------
/// `a[n + 1]` as a fraction of linear formulas of `a[n]`, by the power of a matrix; and the quadratic ones that a change of the
/// letter brings to `b -> b^2` or to `b -> b^2 - 2`, which doubles an angle. Powers `c a[n]^k` with a whole `k` as well.
pub fn curved(cx: &mut Cx, eqs: &Expr, f: &Expr, n: &Expr) -> R<Option<Expr>> {
    let eqs = crate::within::parts(eqs);
    let calls = |e: &Expr| -> Vec<Expr> { let mut v = vec![]; e.visit(&mut |t| { if let (true, [u]) = (t.head() == f && !t.is_atom(), t.args()) { v.push(u.clone()); } true }); v };
    let (steps, starts): (Vec<Expr>, Vec<Expr>) = eqs.into_iter().partition(|q| calls(q).iter().any(|u| u.contains(n)));
    let ([step], [start]) = (&steps[..], &starts[..]) else { return Ok(None) };
    let Some([k0, v0]) = start.args_if(sym::EQUAL).and_then(|q| { let (l, r) = if q[0].head() == f { (&q[0], &q[1]) } else { (&q[1], &q[0]) }; (l.head() == f && l.len() == 1).then(|| [l.args()[0].clone(), r.clone()]) }) else { return Ok(None) };
    let mut shifts = vec![];
    for u in calls(step) { let Some(s) = quod_engine::simplify::simplify(&minus(&u, n)).as_i64() else { return Ok(None) }; if !shifts.contains(&s) { shifts.push(s); } }
    shifts.sort();
    let [low, high] = shifts[..] else { return Ok(None) };
    if high - low != 1 { return Ok(None); }
    let (now, next) = (Expr::sym("\u{1}a"), Expr::sym("\u{1}b"));
    let e = step.rebuild_with(&|_| None, &mut |t| if t.head() == f && t.len() == 1 && !t.is_atom() { if quod_engine::simplify::simplify(&minus(&t.args()[0], n)).as_i64() == Some(low) { now.clone() } else { next.clone() } } else { t });
    let Some(r) = found(cx, "bb /. First[Solve[qq, bb]]", &[("bb", &next), ("qq", &e)])?.filter(|r| !r.contains(n) && !r.contains(&next) && r.contains(&now)) else { return Ok(None) };
    if found(cx, "D[rr, aa]", &[("rr", &r), ("aa", &now)])?.is_none_or(|d| !d.contains(&now)) { return Ok(None); }
    let m = put("nn - kk", &[("nn", n), ("kk", &k0)]);
    let mut out = None;
    let Some(parts) = found(cx, "{Numerator[Together[rr]], Denominator[Together[rr]]}", &[("rr", &r)])?.and_then(|p| elements(&p)) else { return Ok(None) };
    let Some(cs) = found(cx, "{CoefficientList[pp, aa], CoefficientList[qq, aa]}", &[("pp", &parts[0]), ("qq", &parts[1]), ("aa", &now)])?.and_then(|p| p.args().iter().map(elements).collect::<Option<Vec<_>>>()) else { return Ok(None) };
    let of = |v: &[Expr], k: usize| v.get(k).cloned().unwrap_or(int(0));
    if cs.iter().all(|c| c.len() <= 2) {
        let mat = list(vec![list(vec![of(&cs[0], 1), of(&cs[0], 0)]), list(vec![of(&cs[1], 1), of(&cs[1], 0)])]);
        out = found(cx, "Simplify[Assuming[Element[nn, Integers], With[{v = MatrixPower[mm, kk] . {aa, 1}}, v[[1]]/v[[2]]]]]", &[("nn", n), ("mm", &mat), ("kk", &m), ("aa", &v0)])?;
        cx.note("A fraction of linear formulas: its steps one after the other are the power of a matrix.");
    } else if cs[1].len() == 1 && cs[0].len() == 3 {
        let (c, b, a) = (put("cc/dd", &[("cc", &of(&cs[0], 0)), ("dd", &cs[1][0])]), put("cc/dd", &[("cc", &of(&cs[0], 1)), ("dd", &cs[1][0])]), put("cc/dd", &[("cc", &of(&cs[0], 2)), ("dd", &cs[1][0])]));
        let w = &[("aa", &a), ("bb", &b), ("cc", &c), ("vv", &v0), ("mm", &m)];
        let kind = found(cx, "Simplify[bb/2 + aa cc - bb^2/4]", w)?;
        // b = a x + b/2 goes to b^2 + kind
        let b0 = found(cx, "Simplify[aa vv + bb/2]", w)?;
        let (Some(kind), Some(b0)) = (kind, b0) else { return Ok(None) };
        let w = &[("aa", &a), ("bb", &b), ("zz", &b0), ("mm", &m)];
        if kind.is_int(0) { out = found(cx, "Simplify[(zz^(2^mm) - bb/2)/aa]", w)?; }
        if kind.is_int(-2) { out = found(cx, "Simplify[(2 Cos[2^mm ArcCos[zz/2]] - bb/2)/aa]", w)?; cx.note("Every step doubles an angle."); }
    } else if cs[1].len() == 1 && cs[0].iter().rev().skip(1).all(|c| c.is_int(0)) {
        let w = &[("cc", &cs[0][cs[0].len() - 1]), ("dd", &cs[1][0]), ("kk", &int(cs[0].len() as i64 - 1)), ("vv", &v0), ("mm", &m)];
        out = found(cx, "Simplify[(cc/dd)^((kk^mm - 1)/(kk - 1)) vv^(kk^mm)]", w)?;
    }
    let Some(out) = out else { return Ok(None) };
    // The first steps one by one
    let set = |e: &Expr| letters(&list(vec![r.clone(), v0.clone()])).into_iter().filter(|l| *l != now).enumerate().fold(e.clone(), |e, (i, l)| at(&e, &l, &Expr::frac([3, 5, 7, 4][i % 4], 11)));
    let (r, mut a, Some(k0)) = (set(&r), set(&v0), k0.as_i64()) else { return Ok(None) };
    for k in 0..5 {
        let (Some(x), Some(y)) = (value_of(cx, &a)?, value_of(cx, &at(&set(&out), n, &int(k0 + k)))?) else { return Ok(None) };
        if (x - y).abs() > 1e-9 * (1e-3 + x.abs()) { return Ok(None); }
        a = at(&r, &now, &a);
        a = match cx.glance(&a, 5_000_000)? { Some(a) => a, None => return Ok(None) };
    }
    Ok(Some(out))
}
// ---------- recurrences for several sequences ----------
/// As many sequences as equations, each next term made of the last ones with constant factors: the powers of a matrix.
pub fn sequences(cx: &mut Cx, a: &[Expr]) -> F {
    let n = &a[2];
    unknown(cx, n)?;
    let fs: Vec<Expr> = a[1].args().iter().map(|f| if f.is_atom() { f.clone() } else { f.head().clone() }).collect();
    let m = fs.len();
    let eqs = crate::within::parts(&a[0]);
    let calls = |e: &Expr| -> Vec<(usize, Expr)> { let mut v = vec![]; e.visit(&mut |t| { if let (Some(i), [u]) = (fs.iter().position(|f| t.head() == f), t.args()) { v.push((i, u.clone())); } true }); v };
    let (steps, starts): (Vec<Expr>, Vec<Expr>) = eqs.into_iter().partition(|q| calls(q).iter().any(|c| c.1.contains(n)));
    if steps.len() != m || steps.iter().any(|q| q.args_if(sym::EQUAL).is_none_or(|q| q.len() != 2)) { return Ok(Found::Nothing); }
    let mut shifts = vec![];
    for q in &steps { for c in calls(q) { let Some(s) = cx.glance(&put("Simplify[uu - nn]", &[("uu", &c.1), ("nn", n)]), 5_000_000)?.and_then(|s| s.as_i64()) else { return Ok(Found::Nothing) }; shifts.push(s); } }
    let (Some(low), Some(high)) = (shifts.iter().min().copied(), shifts.iter().max().copied()) else { return Ok(Found::Nothing) };
    if high - low != 1 { return Ok(Found::Nothing); }
    let (now, next): (Vec<Expr>, Vec<Expr>) = ((0..m).map(|k| Expr::sym(&format!("\u{1}a{k}"))).collect(), (0..m).map(|k| Expr::sym(&format!("\u{1}b{k}"))).collect());
    let back = put("nn - ss", &[("nn", n), ("ss", &int(low))]);
    let mut plain = vec![];
    for q in &steps {
        let mut wrong = false;
        let e = q.rebuild_with(&|_| None, &mut |t| match (fs.iter().position(|f| t.head() == f), t.args()) {
            (Some(i), [u]) => match quod_engine::simplify::simplify(&minus(u, n)).as_i64() { Some(s) if s == low => now[i].clone(), Some(s) if s == high => next[i].clone(), _ => { wrong = true; t } },
            _ => t,
        });
        if wrong { return Ok(Found::Nothing); }
        plain.push(at(&e, n, &back));
    }
    let Some(s) = found(cx, "vv /. First[Solve[qq, vv]]", &[("vv", &list(next.clone())), ("qq", &list(plain))])?.and_then(|s| elements(&s)) else { return Ok(Found::Nothing) };
    let here = list(now.clone());
    let Some(mat) = found(cx, "Simplify[Table[D[ss[[ii]], vv[[jj]]], {ii, mm}, {jj, mm}]]", &[("ss", &list(s.clone())), ("vv", &here), ("mm", &int(m as i64))])? else { return Ok(Found::Nothing) };
    if now.iter().chain([n]).any(|v| mat.contains(v)) { return Ok(Found::Nothing); }
    let mut rest = vec![];
    for e in &s { let e = now.iter().fold(e.clone(), |e, v| at(&e, v, &int(0))); rest.push(cx.value(&e)?); }
    // Where the starting values are
    let mut first: Option<i64> = None;
    for q in &starts { for c in calls(q) { let Some(k) = c.1.as_i64() else { return Ok(Found::Nothing) }; first = Some(first.map_or(k, |f| f.min(k))); } }
    let first = first.unwrap_or(0);
    let cs: Vec<Expr> = (1..=m).map(|k| Expr::sym(&format!("\u{1}c{k}"))).collect();
    let Some(mut v) = found(cx, "MatrixPower[mm, nn - ff].cc", &[("mm", &mat), ("nn", n), ("ff", &int(first)), ("cc", &list(cs.clone()))])?.and_then(|v| elements(&v)) else { return Ok(Found::Nothing) };
    if rest.iter().any(|r| !r.is_int(0)) {
        let j = Expr::sym("\u{1}j");
        let c = list(rest.iter().map(|r| at(r, n, &j)).collect());
        let Some(w) = found(cx, "Simplify[MatrixPower[mm, nn - 1 - jj].cc]", &[("mm", &mat), ("nn", n), ("jj", &j), ("cc", &c)])?.and_then(|v| elements(&v)) else { return Ok(Found::Nothing) };
        for (v, w) in v.iter_mut().zip(w) {
            let mut s = None;
            for how in ["Sum[Expand[ww], {jj, ff, nn - 1}]", "Sum[ww, {jj, ff, nn - 1}]", "Simplify[Sum[Expand[ww], {jj, ff, kk}] /. kk -> nn - 1]"] {
                if s.is_none() { s = found(cx, how, &[("ww", &w), ("jj", &j), ("ff", &int(first)), ("nn", n), ("kk", &Expr::sym("\u{1}k"))])?.filter(|s| !s.contains(&j)); }
            }
            let Some(s) = s else { return Ok(Found::Nothing) };
            *v = Expr::fn2(sym::PLUS, v.clone(), s);
        }
    }
    let with = |e: &Expr, v: &[Expr]| e.rebuild_with(&|_| None, &mut |t| match (fs.iter().position(|f| t.head() == f), t.args()) { (Some(i), [u]) => at(&v[i], n, u), _ => t });
    if !starts.is_empty() {
        let q: Vec<Expr> = starts.iter().map(|q| with(q, &v)).collect();
        let Some(r) = found(cx, "Solve[qq, cc]", &[("qq", &list(q)), ("cc", &list(cs.clone()))])? else { return Ok(Found::Nothing) };
        let Some(r) = r.args().first().cloned() else { cx.note("No choice of the constants satisfies the starting values"); return Ok(Found::Weak(list(vec![]), Basis::Certified)) };
        for v in &mut v { *v = put("vv /. rr", &[("vv", v), ("rr", &r)]); }
    }
    for v in &mut v {
        for (k, c) in cs.iter().enumerate() { *v = at(v, c, &constant(k + 1)); }
        *v = short(cx, v)?;
    }
    // Put back in, for several numbers
    for q in &steps {
        for k in first - low..first - low + 6 {
            let q = with(&at(q, n, &int(k)), &v);
            if !cx.glance(&put("Simplify[ll - rr]", &[("ll", &q.args()[0]), ("rr", &q.args()[1])]), 60_000_000)?.is_some_and(|d| d.is_int(0)) { return Ok(Found::Nothing); }
        }
    }
    cx.covers(Expr::fn2(sym::GREATER_EQUAL, n.clone(), int(first)))?;
    cx.note("The sequences together are a vector, and each step is a matrix times it.");
    Ok(Found::Weak(list(vec![list(a[1].args().iter().zip(&v).map(|(f, v)| rule(f, &if f.is_atom() { Expr::fn2(sym::FUNCTION, list(vec![n.clone()]), v.clone()) } else { v.clone() })).collect())]), Basis::Certified))
}

// ---------- Fourier, Mellin, convolutions ----------
#[derive(Clone, Copy, PartialEq)]
enum Wave { Sin, Cos, Both }
/// The coefficient number `n` on the range from -Pi to Pi, or from 0 to Pi for sines or cosines alone.
fn wave(cx: &mut Cx, f: &Expr, x: &Expr, n: &Expr, kind: Wave) -> R<Option<Expr>> {
    let text = |n_is_0: bool| match (kind, n_is_0) {
        (Wave::Sin, _) => "2/Pi Integrate[ff Sin[nn xx], {xx, 0, Pi}]",
        (Wave::Cos, true) => "1/Pi Integrate[ff, {xx, 0, Pi}]",
        (Wave::Cos, _) => "2/Pi Integrate[ff Cos[nn xx], {xx, 0, Pi}]",
        (Wave::Both, true) => "1/(2 Pi) Integrate[ff, {xx, -Pi, Pi}]",
        (Wave::Both, _) => "1/(2 Pi) (Integrate[ff Cos[nn xx], {xx, -Pi, Pi}] - I Integrate[ff Sin[nn xx], {xx, -Pi, Pi}])",
    };
    let one = |cx: &mut Cx, n: &Expr| found(cx, &format!("Simplify[{}]", text(n.is_int(0))), &[("ff", f), ("nn", n), ("xx", x)]);
    if n.as_i64().is_some() { return one(cx, n); }
    if f.contains(n) { return Ok(None); }
    let Some(v) = one(cx, n)?.filter(|v| !v.contains(x)) else { return Ok(None) };
    let Some(v) = found(cx, "Simplify[vv, Element[nn, Integers]]", &[("vv", &v), ("nn", n)])? else { return Ok(None) };
    // Numbers at which the formula has no value are worked out by themselves
    let mut alone = vec![];
    let Some(low) = found(cx, "Denominator[Together[vv]]", &[("vv", &v)])? else { return Ok(None) };
    if low.contains(n) {
        let Some(s) = found(cx, "Solve[ll == 0, nn, Integers]", &[("ll", &low), ("nn", n)])? else { return Ok(None) };
        for s in s.args() { let Some(k) = s.args().first().and_then(|r| r.args_if(sym::RULE)).and_then(|r| r[1].as_i64()) else { return Ok(None) }; alone.push(k); }
    }
    if kind != Wave::Sin && !alone.contains(&0) { alone.push(0); }
    alone.retain(|k| match kind { Wave::Sin => *k > 0, Wave::Cos => *k >= 0, Wave::Both => true });
    alone.sort();
    let mut cases = vec![];
    for k in &alone {
        let Some(w) = one(cx, &int(*k))? else { return Ok(None) };
        // The same formula may cover it
        let here = cx.glance(&at(&v, n, &int(*k)), 5_000_000)?;
        if here.is_some_and(|h| h == w) { continue; }
        cases.push(list(vec![w, equal(n, &int(*k))]));
    }
    for k in [1, 2, 3, 6] {
        if alone.contains(&k) { continue; }
        let t = match kind { Wave::Sin => "NIntegrate[2/Pi ff Sin[nn xx], {xx, 0, Pi}]", Wave::Cos => "NIntegrate[2/Pi ff Cos[nn xx], {xx, 0, Pi}]", Wave::Both => "NIntegrate[1/(2 Pi) ff Cos[nn xx], {xx, -Pi, Pi}] - I NIntegrate[1/(2 Pi) ff Sin[nn xx], {xx, -Pi, Pi}]" };
        let d = minus(&put(t, &[("ff", f), ("nn", &int(k)), ("xx", x)]), &at(&v, n, &int(k)));
        if value_of(cx, &Expr::call("Abs", vec![d]))?.is_none_or(|d| d > 1e-6) { return Ok(None); }
    }
    Ok(Some(if cases.is_empty() { v } else { Expr::call("Piecewise", vec![list(cases), v]) }))
}
fn coefficient(cx: &mut Cx, a: &[Expr], kind: Wave) -> F {
    unknown(cx, &a[1])?;
    match wave(cx, &a[0], &a[1], &a[2], kind)? {
        Some(v) => {
            if a[2].as_i64().is_none() { cx.covers(Expr::fn2(sym::ELEMENT, a[2].clone(), Expr::symbol(sym::INTEGERS)))?; }
            Ok(Found::Weak(v, Basis::Certified))
        }
        None => Ok(Found::Nothing),
    }
}
/// The first `n` waves of a function.
fn waves(cx: &mut Cx, a: &[Expr], kind: Wave) -> F {
    unknown(cx, &a[1])?;
    let Some(n) = a[2].as_i64().filter(|n| (0..=60).contains(n)) else { return cx.refuse(Kind::Input, "The number of waves is a whole number from 0 to 60 here") };
    let (f, x) = (&a[0], &a[1]);
    let k = Expr::sym("\u{1}n");
    let mut sum = vec![];
    let (s, c) = match kind {
        Wave::Sin => (Some(f.clone()), None),
        Wave::Cos => (None, Some(f.clone())),
        // The odd part has the sines, the even one the cosines
        Wave::Both => {
            let back = at(f, x, &put("-xx", &[("xx", x)]));
            let w = &[("ff", f), ("gg", &back)];
            (found(cx, "Simplify[(ff - gg)/2]", w)?, found(cx, "Simplify[(ff + gg)/2]", w)?)
        }
    };
    if kind == Wave::Both && (s.is_none() || c.is_none()) { return Ok(Found::Nothing); }
    for (g, kind, from, name) in [(s, Wave::Sin, 1, "Sin"), (c, Wave::Cos, 0, "Cos")] {
        let Some(g) = g.filter(|g| !g.is_int(0)) else { continue };
        let all = if n > 3 { wave(cx, &g, x, &k, kind)? } else { None };
        for j in from..=n {
            let v = match &all { Some(v) => cx.glance(&at(v, &k, &int(j)), 20_000_000)?, None => wave(cx, &g, x, &int(j), kind)? };
            let Some(v) = v else { return Ok(Found::Nothing) };
            sum.push(Expr::fn2(sym::TIMES, v, if j == 0 { int(1) } else { Expr::call(name, vec![Expr::fn2(sym::TIMES, int(j), x.clone())]) }));
        }
    }
    Ok(Found::Weak(cx.value(&Expr::of(sym::PLUS, sum))?, Basis::Certified))
}
fn mellin(cx: &mut Cx, a: &[Expr]) -> F {
    unknown(cx, &a[1])?;
    unknown(cx, &a[2])?;
    let q = put("Integrate[xx^(ss - 1) ff, {xx, 0, Infinity}]", &[("xx", &a[1]), ("ss", &a[2]), ("ff", &a[0])]);
    let v = cx.value(&q)?;
    if unfinished(&v) { return Ok(Found::Nothing); }
    Ok(Found::Weak(v, Basis::Certified))
}
/// Zeta[s, z] and Zeta[s, 1 - z] differ, or add up, by a derivative of the cotangent.
pub fn reflected(cx: &mut Cx, v: Expr) -> R<Expr> {
    let mut all: Vec<(i64, quod_num::Rat)> = vec![];
    v.visit(&mut |t| { if let Some([s, z]) = t.args_of("Zeta") { if let (Some(s), Some(z)) = (s.as_i64(), z.as_rat()) { all.push((s, z.clone())); } } true });
    let mut w = v.clone();
    for (s, z) in &all {
        let other = quod_num::Rat::from(1) - z;
        if !(2..=9).contains(s) || *z >= quod_num::Rat::frac(1, 2) || !all.contains(&(*s, other.clone())) { continue; }
        let x = Expr::sym("\u{1}z");
        let with = &[("ss", &int(*s)), ("xx", &x), ("zz", &Expr::rat(z.clone()))];
        let Some(r) = found(cx, "Simplify[-Pi/(ss - 1)! (D[Cot[Pi xx], {xx, ss - 1}] /. xx -> zz)]", with)? else { continue };
        let zeta = |a: &quod_num::Rat| Expr::call("Zeta", vec![int(*s), Expr::rat(a.clone())]);
        w = at(&w, &zeta(&other), &put("rr - (-1)^ss ww", &[("rr", &r), ("ss", &int(*s)), ("ww", &zeta(z))]));
    }
    if w == v { return Ok(v); }
    Ok(match found(cx, "Simplify[Expand[ww]]", &[("ww", &w)])? { Some(w) if w.leaves() < v.leaves() => w, _ => v })
}
/// The first term of a series, or the function with what is known of Gamma and its like; the quotient has to go to 1.
fn asymptotic(cx: &mut Cx, a: &[Expr]) -> F {
    if let Some([x, p, n]) = a[1].args_if(sym::LIST) { return Ok(Found::Again(put("Normal[Series[ff, {xx, pp, nn}]]", &[("ff", &a[0]), ("xx", x), ("pp", p), ("nn", n)]))); }
    let Some([x, p]) = a[1].args_if(sym::RULE) else { return cx.refuse(Kind::Input, "Asymptotic needs a place such as x -> 0 or x -> Infinity, or {x, 0, 3} for more terms") };
    unknown(cx, x)?;
    let f = &a[0];
    let mut tries = vec![];
    let far = p.is(sym::INFINITY);
    let near = f.rebuild_with(&|_| None, &mut |t| {
        let way = match (t.head_name(), t.args()) {
            (Some("Gamma"), [_]) if far => "Sqrt[2 Pi/uu] (uu/E)^uu",
            (Some("Factorial"), [_]) if far => "Sqrt[2 Pi uu] (uu/E)^uu",
            (Some("LogGamma"), [_]) if far => "uu Log[uu]",
            (Some("HarmonicNumber"), [_]) if far => "Log[uu]",
            (Some("PolyGamma"), [o, _]) if far && o.is_int(0) => "Log[uu]",
            (Some("Erfc"), [_]) if far => "Exp[-uu^2]/(uu Sqrt[Pi])",
            (Some("BesselK"), [_, _]) if far => "Sqrt[Pi/(2 uu)] Exp[-uu]",
            (Some("BesselI"), [_, _]) if far => "Exp[uu]/Sqrt[2 Pi uu]",
            (Some("ExpIntegralEi"), [_]) if far => "Exp[uu]/uu",
            (Some("LogIntegral"), [_]) if far => "uu/Log[uu]",
            (Some("PrimePi"), [_]) if far => "uu/Log[uu]",
            (Some("Prime"), [_]) if far => "uu Log[uu]",
            (Some("Binomial"), [n, k]) if far && *n == quod_engine::simplify::simplify(&Expr::of(sym::TIMES, vec![int(2), k.clone()])) => return put("4^kk/Sqrt[Pi kk]", &[("kk", k)]),
            _ => return t,
        };
        if t.contains(x) { put(way, &[("uu", &t.args()[t.len() - 1])]) } else { t }
    });
    // Known without a limit that is computed here
    let plain = matches!(f.head_name(), Some("PrimePi" | "Prime")) && f.args() == std::slice::from_ref(x);
    if near != *f { if let Some(v) = found(cx, "Simplify[vv]", &[("vv", &near)])? { if plain { return Ok(Found::Weak(v, Basis::Unchecked)); } tries.push(v); } }
    for n in [1, 2, 4, 8] {
        let Some(s) = cx.glance(&put("Normal[Series[ff, {xx, pp, nn}]]", &[("ff", f), ("xx", x), ("pp", p), ("nn", &int(n))]), 100_000_000)? else { break };
        if has_head(&s, "Series") { break; }
        if s.is_int(0) { continue; }
        // The one term that the others are nothing against
        let ts = s.args_if(sym::PLUS).map_or(vec![s.clone()], |v| v.to_vec());
        tries.extend(ts);
        break;
    }
    if let Some(ts) = f.args_if(sym::PLUS) { tries.extend(ts.to_vec()); }
    tries.push(f.clone());
    for v in tries {
        if v.is_int(0) { continue; }
        let r = if v == *f { Some(int(1)) } else { cx.glance(&put("Limit[Simplify[ff/vv], xx -> pp]", &[("ff", f), ("vv", &v), ("xx", x), ("pp", p)]), 300_000_000)? };
        if r.is_some_and(|r| r.is_int(1)) {
            cx.note(format!("The quotient of both goes to 1 for {x} -> {p}."));
            return Ok(Found::Weak(v, Basis::Certified));
        }
    }
    Ok(Found::Nothing)
}
/// Newton's method with series: each step doubles the number of terms that are right.
fn perturbed(cx: &mut Cx, a: &[Expr]) -> F {
    let (x, only) = match a[1].args_if(sym::RULE) { Some([x, b]) => (x.clone(), Some(b.clone())), _ => (a[1].clone(), None) };
    let (Some([l, r]), Some([e, p, n])) = (a[0].args_if(sym::EQUAL), a[2].args_if(sym::LIST)) else { return cx.refuse(Kind::Input, "AsymptoticSolve needs an equation, its unknown and a range such as {e, 0, 2}") };
    let Some(top) = n.as_i64().filter(|n| (0..=12).contains(n)) else { return cx.refuse(Kind::Input, "The highest power is from 0 to 12 here") };
    let f = minus(l, r);
    let starts = match only { Some(b) => vec![b], None => {
        let Some(s) = found(cx, "xx /. Solve[qq, xx]", &[("xx", &x), ("qq", &equal(&at(&f, e, p), &int(0)))])?.and_then(|s| elements(&s)) else { return Ok(Found::Nothing) };
        s
    } };
    let Some(d) = found(cx, "D[ff, xx]", &[("ff", &f), ("xx", &x)])? else { return Ok(Found::Nothing) };
    let mut out: Vec<Expr> = vec![];
    for b in starts {
        if out.iter().any(|o| o.args()[0].args()[1] == b) { continue; }
        let zero = |cx: &mut Cx, g: &Expr| -> R<Option<bool>> { Ok(found(cx, "Simplify[gg]", &[("gg", &at(&at(g, e, p), &x, &b))])?.map(|v| v.is_int(0))) };
        if zero(cx, &f)? != Some(true) { return cx.refuse(Kind::Input, format!("{} does not solve the equation for {e} = {p}", b.text(60).0)); }
        if zero(cx, &d)? != Some(false) { return cx.refuse(Kind::Unsupported, format!("Several solutions start together at {}: they are no series in whole powers of {e}", b.text(60).0)); }
        let mut v = b.clone();
        let mut k = 1;
        loop {
            let to = k.min(top);
            let step = put("Normal[Series[vv - ff/dd, {ee, pp, nn}]]", &[("vv", &v), ("ff", &at(&f, &x, &v)), ("dd", &at(&d, &x, &v)), ("ee", e), ("pp", p), ("nn", &int(to))]);
            let Some(w) = found(cx, "Collect[Expand[ss], ee, Simplify]", &[("ss", &step), ("ee", e)])? else { return Ok(Found::Nothing) };
            if k >= top && w == v || top == 0 { break; }
            v = w;
            k *= 2;
            if k > 200 { return Ok(Found::Nothing); }
        }
        // What is left over starts above the last power
        let left = put("Normal[Series[ff, {ee, pp, nn}]]", &[("ff", &at(&f, &x, &v)), ("ee", e), ("pp", p), ("nn", n)]);
        if found(cx, "Simplify[gg]", &[("gg", &left)])?.is_none_or(|g| !g.is_int(0)) { return Ok(Found::Nothing); }
        out.push(list(vec![rule(&x, &v)]));
    }
    cx.note(format!("Put into the equation, nothing is left up to the power {top} of {e}."));
    Ok(Found::Weak(list(out), Basis::Certified))
}
/// By the exact limit, or by values closer and closer whose errors are extrapolated away.
fn numeric_limit(cx: &mut Cx, a: &[Expr]) -> F {
    let Some([x, p]) = a[1].args_if(sym::RULE) else { return cx.refuse(Kind::Input, "NLimit needs a place such as x -> 0") };
    if let Some(v) = cx.glance(&put("N[Limit[ff, xx -> pp]]", &[("ff", &a[0]), ("xx", x), ("pp", p)]), 400_000_000)?.filter(|v| !has_head(v, "Limit")) { return Ok(Found::Weak(v, Basis::Machine)); }
    let f = if p.is(sym::INFINITY) { at(&a[0], x, &put("1/xx", &[("xx", x)])) } else { at(&a[0], x, &put("pp + xx", &[("pp", p), ("xx", x)])) };
    let Ok(g) = cx.compile(std::slice::from_ref(&f), std::slice::from_ref(x)) else { return Ok(Found::Nothing) };
    let mut row: Vec<f64> = vec![];
    let mut last = f64::NAN;
    for k in 0..14 {
        let Some(mut v) = g.run(&[0.5f64.powi(k + 1)]).map(|v: Vec<f64>| v[0]).filter(|v| v.is_finite()) else { return Ok(Found::Nothing) };
        for (j, r) in row.iter_mut().enumerate() { let old = std::mem::replace(r, v); v += (v - old) / (2f64.powi(j as i32 + 1) - 1.0); }
        row.push(v);
        if (v - last).abs() <= 1e-9 * (1.0 + v.abs()) { return Ok(Found::Weak(Expr::real(v), Basis::Machine)); }
        last = v;
    }
    cx.refuse(Kind::Unsupported, "The values near this place do not settle on a number")
}
/// A series with Fibonacci or Lucas numbers, by powers of (1 + Sqrt[5])/2 and (1 - Sqrt[5])/2.
pub fn golden(cx: &mut Cx, f: &Expr, k: &Expr, lo: &Expr) -> R<Option<Expr>> {
    let g = f.rebuild_with(&|_| None, &mut |t| match t.args() {
        [n] if n.contains(k) && t.head_name() == Some("Fibonacci") => put("(((1 + Sqrt[5])/2)^nn - ((1 - Sqrt[5])/2)^nn)/Sqrt[5]", &[("nn", n)]),
        [n] if n.contains(k) && t.head_name() == Some("LucasL") => put("((1 + Sqrt[5])/2)^nn + ((1 - Sqrt[5])/2)^nn", &[("nn", n)]),
        _ => t,
    });
    let Some(g) = found(cx, "Expand[gg]", &[("gg", &g)])? else { return Ok(None) };
    let mut all = vec![];
    for t in g.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(&g)) {
        // b^(c k) as one base, so that the sum is a geometric one
        let t = cx.value(&put("FullSimplify[PowerExpand[tt]]", &[("tt", t)]))?;
        let Some(v) = found(cx, "Sum[tt, {kk, aa, Infinity}]", &[("tt", &t), ("kk", k), ("aa", lo)])? else { return Ok(None) };
        all.push(v);
    }
    let Some(v) = found(cx, "FullSimplify[vv]", &[("vv", &Expr::of(sym::PLUS, all))])? else { return Ok(None) };
    if !letters(&list(vec![f.clone(), v.clone()])).iter().all(|l| l == k) { return Ok(None); }
    let first = put("N[Sum[ff, {kk, aa, aa + 400}]]", &[("ff", f), ("kk", k), ("aa", lo)]);
    let Some(w) = cx.glance(&first, 200_000_000)? else { return Ok(None) };
    Ok(match (value_of(cx, &w)?, value_of(cx, &v)?) { (Some(w), Some(u)) if (w - u).abs() < 1e-9 * (1.0 + u.abs()) => Some(v), _ => None })
}
/// Where the place or the function has letters: (x - a)^k f has a value at a for some k, and its derivative is the residue.
fn residue(cx: &mut Cx, a: &[Expr]) -> F {
    let Some([x, p]) = a[1].args_if(sym::LIST) else { return Ok(Found::Nothing) };
    if x.as_sym().is_none() || p.contains(x) || p.any(&mut |t| t.is(sym::INFINITY) || t.is_sym("ComplexInfinity")) || letters(&list(vec![a[0].clone(), p.clone()])).iter().all(|l| l == x) { return Ok(Found::Nothing); }
    let Some(parts) = found(cx, "With[{t = Together[ff]}, {Numerator[t], Denominator[t]}]", &[("ff", &a[0])])?.and_then(|v| elements(&v)) else { return Ok(Found::Nothing) };
    let (mut low, mut k) = (parts[1].clone(), 0);
    if [&parts[0], &low].iter().any(|e| found(cx, "PolynomialQ[ee, xx]", &[("ee", e), ("xx", x)]).ok().flatten().is_none_or(|v| !v.is(sym::TRUE))) { return Ok(Found::Nothing); }
    // The factor x - a taken out of the denominator as often as it goes
    let left = loop {
        let Some(v) = found(cx, "Simplify[Expand[ll /. xx -> pp]]", &[("ll", &low), ("xx", x), ("pp", p)])? else { return Ok(Found::Nothing) };
        if !v.is_int(0) { break v; }
        k += 1;
        let Some(q) = found(cx, "PolynomialQuotient[ll, xx - pp, xx]", &[("ll", &low), ("xx", x), ("pp", p)])?.filter(|_| k <= 12) else { return Ok(Found::Nothing) };
        low = q;
    };
    if k == 0 { return Ok(Found::Weak(int(0), Basis::Certified)); }
    let v = put("Simplify[(D[nn/ll, {xx, kk}] /. xx -> pp)/kk!]", &[("nn", &parts[0]), ("ll", &low), ("xx", x), ("kk", &int(k - 1)), ("pp", p)]);
    let Some(v) = found(cx, "vv", &[("vv", &v)])? else { return Ok(Found::Nothing) };
    let left = Expr::of(sym::TIMES, crate::families::factors(&left).into_iter().filter(|t| !t.variables().is_empty()).collect());
    if !left.variables().is_empty() { cx.covers(Expr::fn2(sym::UNEQUAL, left, int(0)))?; }
    Ok(Found::Weak(v, Basis::Certified))
}
/// The letter, the place, the first power that is left out, and the coefficients below it of a series in whole powers.
fn taken(cx: &mut Cx, s: &Expr) -> R<Option<(Expr, Expr, i64, Vec<Expr>)>> {
    let Some(o) = s.args_if(sym::PLUS).and_then(|v| v.iter().find(|t| t.head_name() == Some("O"))) else { return Ok(None) };
    let (b, k) = match o.args() { [t] => match t.args_if(sym::POWER) { Some([b, k]) => (b.clone(), k.as_i64()), _ => (t.clone(), Some(1)) }, _ => return Ok(None) };
    let [x] = &b.variables()[..] else { return Ok(None) };
    let (x, Some(k)) = (x.clone(), k.filter(|k| (1..=60).contains(k))) else { return Ok(None) };
    let a = quod_engine::simplify::simplify(&minus(&x, &b));
    if a.contains(&x) { return Ok(None); }
    let rest = Expr::of(sym::PLUS, s.args().iter().filter(|t| *t != o).cloned().collect());
    let u = Expr::sym("\u{1}u");
    let Some(c) = found(cx, "With[{c = CoefficientList[Expand[ss], uu]}, If[PolynomialQ[Expand[ss], uu], c, 0]]", &[("ss", &at(&rest, &x, &put("aa + uu", &[("aa", &a), ("uu", &u)]))), ("uu", &u)])?.and_then(|c| elements(&c)) else { return Ok(None) };
    let c = (0..k as usize).map(|i| c.get(i).cloned().unwrap_or(int(0))).collect();
    Ok(Some((x, a, k, c)))
}
fn series_of(c: &[Expr], t: &Expr) -> Expr {
    let mut v: Vec<Expr> = c.iter().enumerate().map(|(k, c)| if k == 0 { c.clone() } else { Expr::of(sym::TIMES, vec![c.clone(), Expr::fn2(sym::POWER, t.clone(), int(k as i64))]) }).collect();
    v.push(Expr::call("O", vec![Expr::fn2(sym::POWER, t.clone(), int(c.len() as i64))]));
    Expr::of(sym::PLUS, v)
}
/// c times d without the powers from c.len() on.
fn short_product(cx: &mut Cx, c: &[Expr], d: &[Expr]) -> R<Vec<Expr>> {
    (0..c.len()).map(|n| cx.value(&Expr::call("Expand", vec![Expr::of(sym::PLUS, (0..=n).map(|i| Expr::of(sym::TIMES, vec![c[i].clone(), d[n - i].clone()])).collect())]))).collect()
}
fn inverse_series(cx: &mut Cx, a: &[Expr]) -> F {
    let Some((x, p, k, c)) = taken(cx, &a[0])? else { return cx.refuse(Kind::Input, "InverseSeries needs a series in whole powers, as Series gives it") };
    if c.len() < 2 || c[1].is_int(0) { return cx.refuse(Kind::Undefined, "Without a first power the function has no inverse with a series in whole powers there"); }
    let y = a.get(1).cloned().unwrap_or(x);
    // Lagrange: the coefficient of y^n is that of u^(n - 1) in (u/(f(u) - f(0)))^n, divided by n
    let n = k as usize;
    let mut q: Vec<Expr> = vec![];
    for i in 0..n - 1 {
        let s = Expr::of(sym::PLUS, [vec![int((i == 0) as i64)], (1..=i).map(|j| Expr::of(sym::TIMES, vec![int(-1), c[j + 1].clone(), q[i - j].clone()])).collect()].concat());
        q.push(cx.value(&put("Simplify[ss/cc]", &[("ss", &s), ("cc", &c[1])]))?);
    }
    let (mut out, mut pow) = (vec![p], q.clone());
    for m in 1..n {
        out.push(cx.value(&put("Simplify[cc/mm]", &[("cc", &pow[m - 1]), ("mm", &int(m as i64))]))?);
        if m + 1 < n { pow = short_product(cx, &pow, &q)?; }
    }
    Ok(Found::Again(series_of(&out, &minus(&y, &c[0]))))
}
fn compose_series(cx: &mut Cx, a: &[Expr]) -> F {
    let (Some((_, p, k, c)), Some((y, q, m, d))) = (taken(cx, &a[0])?, taken(cx, &a[1])?) else { return cx.refuse(Kind::Input, "ComposeSeries needs two series in whole powers, as Series gives them") };
    if quod_engine::simplify::simplify(&minus(&d[0], &p)) != int(0) { return cx.refuse(Kind::Undefined, format!("The second series starts at {}, and the first one is about {}", d[0].text(40).0, p.text(40).0)); }
    // The first power of the second series that is there says how far the first one reaches
    let low = d.iter().skip(1).position(|c| !c.is_int(0)).map_or(m, |i| i as i64 + 1);
    let n = m.min(k * low) as usize;
    let mut e: Vec<Expr> = (0..n).map(|i| if i == 0 { int(0) } else { d[i].clone() }).collect();
    e.truncate(n);
    let mut out = vec![int(0); n];
    for c in c.iter().rev() { out = short_product(cx, &out, &e)?; out[0] = cx.value(&Expr::fn2(sym::PLUS, out[0].clone(), c.clone()))?; }
    Ok(Found::Again(series_of(&out, &minus(&y, &q))))
}
fn pade(cx: &mut Cx, a: &[Expr]) -> F {
    let Some([x, p, d]) = a[1].args_if(sym::LIST) else { return cx.refuse(Kind::Input, "PadeApproximant needs {x, a, {m, n}}") };
    let degrees = match d.args_if(sym::LIST) { Some([m, n]) => m.as_i64().zip(n.as_i64()), None => d.as_i64().map(|d| (d, d)), _ => None };
    let Some((m, n)) = degrees.filter(|(m, n)| (0..=15).contains(m) && (0..=15).contains(n)) else { return cx.refuse(Kind::Input, "The degrees are from 0 to 15 here") };
    let Some(c) = found(cx, "Table[SeriesCoefficient[ff, {xx, pp, kk}], {kk, 0, nn}]", &[("ff", &a[0]), ("xx", x), ("pp", p), ("nn", &int(m + n)), ("kk", &Expr::sym("\u{1}k"))])?.and_then(|c| elements(&c)).filter(|c| !c.iter().any(|c| has_head(c, "SeriesCoefficient"))) else { return Ok(Found::Nothing) };
    let co = |k: i64| if k < 0 { int(0) } else { c[k as usize].clone() };
    // q0 = 1, and the powers m + 1 to m + n of f q are 0
    let q = if n == 0 { vec![] } else {
        let rows = list((1..=n).map(|i| list((1..=n).map(|j| co(m + i - j)).collect())).collect());
        let right = list((1..=n).map(|i| minus(&int(0), &co(m + i))).collect());
        match cx.quietly(&Expr::call("LinearSolve", vec![rows, right]), 200_000_000)?.and_then(|q| elements(&q)) { Some(q) => q, None => return cx.refuse(Kind::Undefined, "There is no such quotient with these degrees") }
    };
    let q: Vec<Expr> = std::iter::once(int(1)).chain(q).collect();
    let t = minus(x, p);
    let poly = |v: &[Expr]| Expr::of(sym::PLUS, v.iter().enumerate().map(|(k, c)| if k == 0 { c.clone() } else { Expr::of(sym::TIMES, vec![c.clone(), Expr::fn2(sym::POWER, t.clone(), int(k as i64))]) }).collect());
    let mut up = vec![];
    for k in 0..=m { up.push(cx.value(&Expr::call("Expand", vec![Expr::of(sym::PLUS, (0..=k.min(n)).map(|j| Expr::of(sym::TIMES, vec![q[j as usize].clone(), co(k - j)])).collect())]))?); }
    Ok(Found::Again(Expr::of(sym::TIMES, vec![poly(&up), Expr::fn2(sym::POWER, poly(&q), int(-1))])))
}
fn coefficient_arrays(cx: &mut Cx, a: &[Expr]) -> F {
    let xs = elements(&a[1]).unwrap_or(vec![a[1].clone()]);
    for x in &xs { unknown(cx, x)?; }
    let single = !a[0].is_list();
    let ps: Vec<Expr> = elements(&a[0]).unwrap_or(vec![a[0].clone()]).iter().map(|p| p.args_if(sym::EQUAL).filter(|q| q.len() == 2).map_or(p.clone(), |q| minus(&q[0], &q[1]))).collect();
    let (pl, xl) = (list(ps.clone()), list(xs.clone()));
    let Some(d) = found(cx, "If[TrueQ[And @@ Table[PolynomialQ[p, xs], {p, pp}]], Max[Table[Exponent[Expand[p /. Thread[xs -> tt xs]], tt], {p, pp}]], -1]", &[("pp", &pl), ("xs", &xl), ("tt", &Expr::sym("\u{1}t"))])? else { return Ok(Found::Nothing) };
    let Some(d) = d.as_i64().or(Some(0).filter(|_| d.any(&mut |t| t.is(sym::INFINITY)))).filter(|d| *d >= 0) else { return cx.refuse(Kind::Unsupported, "CoefficientArrays needs polynomials of the letters") };
    if (xs.len() as f64).powi(d as i32) * ps.len() as f64 > 2e4 { return cx.refuse(Kind::Budget, "These arrays have more than 20000 parts"); }
    let zero = |e: Expr| xs.iter().fold(e, |e, x| at(&e, x, &int(0)));
    // The product x y stands once, where the letters come in their order
    fn build(cx: &mut Cx, p: &Expr, xs: &[Expr], d: usize, from: &mut Vec<usize>, zero: &dyn Fn(Expr) -> Expr) -> R<Expr> {
        if from.len() == d {
            if from.windows(2).any(|w| w[0] > w[1]) { return Ok(int(0)); }
            let mut e = p.clone();
            for (i, x) in xs.iter().enumerate() {
                let k = from.iter().filter(|f| **f == i).count() as i64;
                e = put("Coefficient[ee, xx, kk]", &[("ee", &e), ("xx", x), ("kk", &int(k))]);
            }
            let e = cx.value(&e)?;
            return cx.value(&zero(e));
        }
        let mut v = vec![];
        for i in 0..xs.len() { from.push(i); v.push(build(cx, p, xs, d, from, zero)?); from.pop(); }
        Ok(list(v))
    }
    let mut out = vec![];
    for k in 0..=d as usize {
        let mut rows = vec![];
        for p in &ps { let p = cx.value(&Expr::call("Expand", vec![p.clone()]))?; rows.push(build(cx, &p, &xs, k, &mut vec![], &zero)?); }
        out.push(if single { rows.remove(0) } else { list(rows) });
    }
    Ok(Found::Again(list(out)))
}
/// Over all complex numbers: the minimal polynomial has no zero twice.
fn diagonalizable(cx: &mut Cx, a: &[Expr]) -> F {
    if square(cx, &a[0], "DiagonalizableMatrixQ", 12)?.is_none() { return Ok(Found::Nothing); }
    if !a[0].variables().is_empty() || elements(&a[0]).is_some_and(|r| r.iter().any(|r| r.any(&mut |t| t.as_real().is_some()))) { return cx.refuse(Kind::Unsupported, "DiagonalizableMatrixQ needs exact numbers: a decimal that is off by a little changes the answer"); }
    let x = Expr::sym("\u{1}x");
    let Some(p) = found(cx, "MatrixMinimalPolynomial[mm, xx]", &[("mm", &a[0]), ("xx", &x)])? else { return Ok(Found::Nothing) };
    if found(cx, "Exponent[pp, xx]", &[("pp", &p), ("xx", &x)])?.is_some_and(|d| d.is_int(1)) { return Ok(Found::Weak(Expr::bool(true), Basis::Certified)); }
    let Some(d) = found(cx, "Simplify[Discriminant[pp, xx]]", &[("pp", &p), ("xx", &x)])? else { return Ok(Found::Nothing) };
    Ok(match cx.decide(&Expr::fn2(sym::UNEQUAL, d.clone(), int(0))) { Some(t) => Found::Weak(Expr::bool(t), Basis::Certified), None => Found::Nothing })
}
/// The product of (x^d - 1)^MoebiusMu[n/d] over the divisors d.
fn cyclotomic(cx: &mut Cx, a: &[Expr]) -> F {
    let Some(n) = a[0].as_i64() else { return Ok(Found::Nothing) };
    if !(1..=20_000).contains(&n) { return cx.refuse(Kind::Input, "Cyclotomic needs a whole number from 1 to 20000"); }
    let n = n as usize;
    let mu = |mut k: usize| { let (mut m, mut p) = (1i64, 2); while k > 1 { if k % p == 0 { k /= p; if k % p == 0 { return 0; } m = -m; } p += 1; } m };
    let ds: Vec<(usize, i64)> = (1..=n).filter(|d| n % d == 0).map(|d| (d, mu(n / d))).filter(|d| d.1 != 0).collect();
    cx.spend(ds.len() as u64 * 4 * n as u64)?;
    let mut c: Vec<i128> = vec![1];
    for (d, _) in ds.iter().filter(|d| d.1 == 1) { let mut r = vec![0; c.len() + d]; for (i, v) in c.iter().enumerate() { r[i + d] += v; r[i] -= v; } c = r; }
    for (d, _) in ds.iter().filter(|d| d.1 == -1) { let m = c.len() - d; let mut q = vec![0i128; m]; for i in 0..m { q[i] = (if i >= *d { q[i - d] } else { 0 }) - c[i]; } c = q; }
    let x = &a[1];
    Ok(Found::Again(Expr::of(sym::PLUS, c.iter().enumerate().filter(|c| *c.1 != 0).map(|(k, v)| Expr::of(sym::TIMES, vec![int(*v as i64), Expr::fn2(sym::POWER, x.clone(), int(k as i64))])).collect())))
}
type Row = Vec<quod_num::Rat>;
fn rats(cx: &mut Cx, p: &Expr, x: &Expr) -> R<Option<Row>> {
    Ok(found(cx, "CoefficientList[pp, xx]", &[("pp", p), ("xx", x)])?.and_then(|c| elements(&c)).and_then(|c| c.iter().map(|c| c.as_rat()).collect()))
}
fn product(a: &Row, b: &Row) -> Row {
    let mut r = vec![quod_num::Rat::from(0); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() { for (j, y) in b.iter().enumerate() { r[i + j] = &r[i + j] + &(x * y); } }
    r
}
/// f = g(h) with h of degree s: the highest coefficients of f give those of h one after the other, and f written in powers of h
/// must have numbers as digits.
fn composed(f: &Row) -> Option<(Row, Row)> {
    let n = f.len() - 1;
    let zero = quod_num::Rat::from(0);
    for s in (2..n).filter(|s| n % s == 0) {
        let r = n / s;
        let mut h = vec![zero.clone(); s + 1];
        h[s] = 1.into();
        for k in 1..s {
            let p = (1..r).fold(h.clone(), |p, _| product(&p, &h));
            h[s - k] = (&(&f[n - k] / &f[n]) - &p[n - k]) / quod_num::Rat::from(r as i64);
        }
        let (mut g, mut rest) = (vec![], f.clone());
        let mut fine = true;
        while !rest.is_empty() {
            let mut q = vec![zero.clone(); rest.len().saturating_sub(s)];
            for i in (s..rest.len()).rev() { let c = rest[i].clone(); q[i - s] = c.clone(); for j in 0..=s { rest[i - s + j] = &rest[i - s + j] - &(&c * &h[j]); } }
            fine &= rest.iter().skip(1).all(|c| c.is_zero());
            g.push(rest[0].clone());
            rest = q;
        }
        if fine { return Some((g, h)); }
    }
    None
}
fn decompose(cx: &mut Cx, a: &[Expr]) -> F {
    let Some(f) = rats(cx, &a[0], &a[1])?.filter(|f| f.len() > 1 && f.len() <= 200) else { return cx.refuse(Kind::Unsupported, format!("{} is no polynomial of {} with fractions and a degree from 1 to 199", a[0].text(60).0, a[1])) };
    cx.spend(f.len().pow(3) as u64 * 20)?;
    let mut parts = vec![f];
    while let Some((g, h)) = composed(&parts[0]) { parts[0] = g; parts.insert(1, h); }
    let write = |f: &Row| Expr::of(sym::PLUS, f.iter().enumerate().map(|(k, c)| Expr::of(sym::TIMES, vec![Expr::rat(c.clone()), Expr::fn2(sym::POWER, a[1].clone(), int(k as i64))])).collect());
    Ok(Found::Again(list(parts.iter().map(write).collect())))
}
/// Determinants of what is left of Sylvester's matrix without its outermost rows and columns.
fn subresultants(cx: &mut Cx, a: &[Expr]) -> F {
    let mut of = vec![];
    for p in &a[..2] { let Some(mut c) = found(cx, "CoefficientList[pp, xx]", &[("pp", p), ("xx", &a[2])])?.and_then(|c| elements(&c)).filter(|c| !c.is_empty()) else { return Ok(Found::Nothing) }; c.reverse(); of.push(c); }
    let (m, n) = (of[0].len() - 1, of[1].len() - 1);
    if m + n > 40 { return cx.refuse(Kind::Budget, "The degrees are above 40 together"); }
    let mut out = vec![];
    for j in 0..=m.min(n) {
        let size = m + n - 2 * j;
        let row = |c: &[Expr], k: usize| list((0..size).map(|i| if i >= k { c.get(i - k).cloned().unwrap_or(int(0)) } else { int(0) }).collect());
        let rows: Vec<Expr> = (0..n - j).map(|k| row(&of[0], k)).chain((0..m - j).map(|k| row(&of[1], k))).collect();
        out.push(if size == 0 { int(1) } else { cx.value(&Expr::call("Expand", vec![Expr::call("Det", vec![list(rows)])]))? });
    }
    Ok(Found::Again(list(out)))
}
fn square(cx: &mut Cx, e: &Expr, name: &str, most: usize) -> R<Option<Vec<Vec<Expr>>>> {
    let Some(m) = elements(e).and_then(|r| r.iter().map(elements).collect::<Option<Vec<_>>>()) else { return Ok(None) };
    if m.is_empty() || m.iter().any(|r| r.len() != m.len()) { return cx.refuse(Kind::Input, format!("{name} needs a square matrix")); }
    if m.len() > most { return cx.refuse(Kind::Budget, format!("{name} works up to {most} rows here")); }
    Ok(Some(m))
}
fn adjugate(cx: &mut Cx, a: &[Expr]) -> F {
    let Some(m) = square(cx, &a[0], "Adjugate", 10)? else { return Ok(Found::Nothing) };
    let n = m.len();
    if n == 1 { return Ok(Found::Again(list(vec![list(vec![int(1)])]))); }
    let minor = |i: usize, j: usize| Expr::of(sym::TIMES, vec![int(if (i + j) % 2 == 0 { 1 } else { -1 }), Expr::call("Det", vec![list((0..n).filter(|r| *r != i).map(|r| list((0..n).filter(|c| *c != j).map(|c| m[r][c].clone()).collect())).collect())])]);
    Ok(Found::Again(list((0..n).map(|i| list((0..n).map(|j| minor(j, i)).collect())).collect())))
}
/// Row by row, for every set of columns that are used: n 2^n products in place of n!.
fn permanent(cx: &mut Cx, a: &[Expr]) -> F {
    let Some(m) = square(cx, &a[0], "Permanent", 14)? else { return Ok(Found::Nothing) };
    let n = m.len();
    if n > 7 && !a[0].variables().is_empty() { return cx.refuse(Kind::Budget, "Permanent works with letters up to 7 rows"); }
    let mut by: Vec<Expr> = vec![int(0); 1 << n];
    by[0] = int(1);
    for set in 1usize..1 << n {
        let row = &m[set.count_ones() as usize - 1];
        let v = Expr::of(sym::PLUS, (0..n).filter(|c| set >> c & 1 == 1).map(|c| Expr::of(sym::TIMES, vec![row[c].clone(), by[set & !(1 << c)].clone()])).collect());
        by[set] = cx.value(&v)?;
    }
    Ok(Found::Again(Expr::call("Expand", vec![by.pop().unwrap()])))
}
/// With a power k from which on the rank stays the same: m^k . (m^(2 k + 1))^+ . m^k.
fn drazin(cx: &mut Cx, a: &[Expr]) -> F {
    let Some(m) = square(cx, &a[0], "DrazinInverse", 12)? else { return Ok(Found::Nothing) };
    let (e, n) = (&a[0], int(m.len() as i64));
    let Some(d) = found(cx, "With[{p = MatrixPower[mm, nn]}, p . PseudoInverse[MatrixPower[mm, 2 nn + 1]] . p]", &[("mm", e), ("nn", &n)])?.filter(|d| elements(d).is_some()) else { return Ok(Found::Nothing) };
    // Its three laws
    let fits = found(cx, "Max[Abs[N[Flatten[{mm . dd - dd . mm, dd . mm . dd - dd, MatrixPower[mm, nn + 1] . dd - MatrixPower[mm, nn]}]]]] < 10^-7", &[("mm", e), ("dd", &d), ("nn", &n)])?;
    Ok(if fits.is_some_and(|t| t.is(sym::TRUE)) { Found::Weak(d, Basis::Certified) } else { Found::Nothing })
}
/// The first power of the matrix that is a sum of the lower ones.
fn least_polynomial(cx: &mut Cx, a: &[Expr]) -> F {
    let Some(m) = square(cx, &a[0], "MatrixMinimalPolynomial", 12)? else { return Ok(Found::Nothing) };
    let mut rows = vec![];
    for k in 0..=m.len() {
        let Some(r) = found(cx, "Flatten[MatrixPower[mm, kk]]", &[("mm", &a[0]), ("kk", &int(k as i64))])? else { return Ok(Found::Nothing) };
        rows.push(r);
        let Some(z) = found(cx, "NullSpace[Transpose[rr]]", &[("rr", &list(rows.clone()))])?.and_then(|z| elements(&z)) else { return Ok(Found::Nothing) };
        if let Some(c) = z.first().and_then(elements) {
            let p = Expr::of(sym::PLUS, c.iter().enumerate().map(|(k, c)| put("cc/dd xx^kk", &[("cc", c), ("dd", &c_last(&z[0])), ("xx", &a[1]), ("kk", &int(k as i64))])).collect());
            return Ok(Found::Again(Expr::call("Expand", vec![p])));
        }
    }
    Ok(Found::Nothing)
}
fn c_last(e: &Expr) -> Expr {
    e.args().last().cloned().unwrap_or(int(1))
}
/// The different real zeros and how often each is one.
fn real_zeros(cx: &mut Cx, p: &Expr, x: &Expr) -> R<Vec<(quod_reals::ralg::RealAlg, u32)>> {
    let cs: Option<Vec<quod_num::Rat>> = found(cx, "CoefficientList[pp, xx]", &[("pp", p), ("xx", x)])?.and_then(|c| elements(&c)).and_then(|c| c.iter().map(crate::decimals::exactly).collect());
    let Some(cs) = cs.filter(|c| c.iter().any(|c| !c.is_zero())) else { return cx.refuse(Kind::Unsupported, format!("{} is no polynomial of {x} with fractions", p.text(60).0)) };
    cx.spend(1000 * (cs.len() * cs.len()) as u64)?;
    match quod_reals::ralg::RealAlg::roots_of(&cs) { Ok(r) => Ok(r), Err(_) => cx.refuse(Kind::Budget, "The real zeros took too long") }
}
fn count_roots(cx: &mut Cx, a: &[Expr]) -> F {
    let (x, ends) = match a[1].args_if(sym::LIST) { Some([x, lo, hi]) => (x.clone(), Some((lo.clone(), hi.clone()))), Some(_) => return cx.refuse(Kind::Input, "The range of CountRoots is {x, a, b}"), None => (a[1].clone(), None) };
    unknown(cx, &x)?;
    let z = real_zeros(cx, &a[0], &x)?;
    let ends = match ends { None => None, Some((lo, hi)) => { let (Some(l), Some(h)) = (lo.as_rat(), hi.as_rat()) else { return cx.refuse(Kind::Unsupported, "The ends of the range have to be fractions") }; Some((quod_reals::ralg::RealAlg::rat(l.clone()), quod_reals::ralg::RealAlg::rat(h.clone()))) } };
    let n: u32 = z.iter().filter(|z| ends.as_ref().is_none_or(|(l, h)| z.0 >= *l && z.0 <= *h)).map(|z| z.1).sum();
    Ok(Found::Weak(int(n as i64), Basis::Certified))
}
fn root_intervals(cx: &mut Cx, a: &[Expr]) -> F {
    let [x] = &a[0].variables()[..] else { return cx.refuse(Kind::Input, "RootIntervals needs a polynomial of one letter") };
    let z = real_zeros(cx, &a[0], x)?;
    let pair = |r: &quod_reals::ralg::RealAlg| { let (l, h) = r.bounds(8); list(vec![Expr::rat(l), Expr::rat(h)]) };
    Ok(Found::Weak(list(vec![list(z.iter().map(|z| pair(&z.0)).collect()), list(z.iter().map(|z| int(z.1 as i64)).collect())]), Basis::Certified))
}
/// The transform with Cos or Sin over the positive numbers; each is its own inverse.
fn half_wave(cx: &mut Cx, a: &[Expr], wave: &str) -> F {
    unknown(cx, &a[1])?;
    unknown(cx, &a[2])?;
    let body = put("ff hh[ww xx]", &[("ff", &a[0]), ("hh", &Expr::sym(wave)), ("ww", &a[2]), ("xx", &a[1])]);
    let q = put("Assuming[ww > 0, Integrate[bb, {xx, 0, Infinity}]]", &[("bb", &body), ("ww", &a[2]), ("xx", &a[1])]);
    let v = cx.value(&q)?;
    if unfinished(&v) { return Ok(Found::Nothing); }
    Ok(Found::Again(put("Simplify[Sqrt[2/Pi] vv]", &[("vv", &v)])))
}
/// Where a formula with cases, steps or absolute values changes, as numbers.
fn breaks(cx: &mut Cx, f: &Expr, x: &Expr) -> R<Option<Vec<(f64, Expr)>>> {
    let mut at_: Vec<Expr> = vec![];
    f.visit(&mut |t| {
        match (t.head_name(), t.args()) {
            (Some("HeavisideTheta" | "UnitStep" | "Abs" | "Sign" | "RealAbs"), [u]) if u.contains(x) => at_.push(u.clone()),
            (Some("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Equal"), v) if t.contains(x) => at_.extend(v.windows(2).map(|w| minus(&w[0], &w[1]))),
            (Some("Inequality"), v) if t.contains(x) => at_.extend(v.windows(3).step_by(2).map(|w| minus(&w[0], &w[2]))),
            _ => {}
        }
        true
    });
    let mut out = vec![];
    for u in at_.iter().filter(|u| u.contains(x)) {
        let Some(s) = found(cx, "Solve[uu == 0, xx, Reals]", &[("uu", u), ("xx", x)])? else { return Ok(None) };
        for s in s.args() { let Some(v) = s.args().first().and_then(|r| r.args_if(sym::RULE)).map(|r| r[1].clone()) else { return Ok(None) }; let Some(n) = value_of(cx, &v)? else { return Ok(None) }; out.push((n, v)); }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-12);
    Ok(Some(out))
}
/// The formula without cases that holds around `x = m`.
fn around(cx: &mut Cx, f: &Expr, x: &Expr, m: f64) -> R<Option<Expr>> {
    let to = Expr::real(m);
    let mut stop = None;
    let mut open = false;
    let mut ask = |cx: &mut Cx, e: &Expr| match cx.glance(&at(e, x, &to), 2_000_000) { Ok(v) => v, Err(s) => { stop = Some(s); None } };
    let g = f.rebuild_with(&|_| None, &mut |t| {
        if !t.contains(x) { return t; }
        match (t.head_name(), t.args()) {
            (Some("Piecewise"), [l, other @ ..]) => {
                for c in l.args() {
                    let [v, q] = c.args() else { open = true; return t };
                    match ask(cx, q) { Some(b) if b.is(sym::TRUE) => return v.clone(), Some(b) if b.is(sym::FALSE) => {} _ => { open = true; return t.clone() } }
                }
                other.first().cloned().unwrap_or(int(0))
            }
            (Some("HeavisideTheta" | "UnitStep" | "Abs" | "Sign" | "RealAbs"), [u]) => {
                let Some(v) = ask(cx, u).as_ref().and_then(quod_engine::numeric::real) else { open = true; return t.clone() };
                match t.head_name().unwrap() { "HeavisideTheta" | "UnitStep" => int((v > 0.0) as i64), "Sign" => int(v.signum() as i64), _ => if v > 0.0 { u.clone() } else { Expr::fn2(sym::TIMES, int(-1), u.clone()) } }
            }
            _ => t,
        }
    });
    if let Some(s) = stop { return Err(s); }
    Ok((!open).then_some(g))
}
/// The integral of `f(x) g(y - x)` over all `x`, for each range of `y` in which the pieces lie the same way.
fn convolve(cx: &mut Cx, a: &[Expr]) -> F {
    let (x, y) = (&a[2], &a[3]);
    unknown(cx, x)?;
    unknown(cx, y)?;
    let (f, g) = (cx.value(&a[0])?, cx.value(&a[1])?);
    let (Some(p), Some(q)) = (breaks(cx, &f, x)?, breaks(cx, &g, x)?) else { return Ok(Found::Nothing) };
    let mut cuts = vec![];
    for (u, a) in &p { for (v, b) in &q { cuts.push((u + v, cx.value(&Expr::fn2(sym::PLUS, a.clone(), b.clone()))?)); } }
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
    cuts.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-12);
    if cuts.len() > 40 { return cx.refuse(Kind::Budget, "There are more than 40 ranges to tell apart"); }
    let n = cuts.len();
    let mut pieces: Vec<Expr> = vec![];
    for k in 0..=n {
        let (l, h) = (if k == 0 { None } else { Some(&cuts[k - 1]) }, cuts.get(k));
        let y0 = match (l, h) { (Some(l), Some(h)) => l.0 + (h.0 - l.0) * 0.437, (None, Some(h)) => h.0 - 1.37, (Some(l), None) => l.0 + 1.37, _ => 0.7317 };
        let given = match (l, h) {
            (Some(l), Some(h)) => Expr::of(sym::LESS, vec![l.1.clone(), y.clone(), h.1.clone()]),
            (None, Some(h)) => Expr::fn2(sym::LESS, y.clone(), h.1.clone()),
            (Some(l), None) => Expr::fn2(sym::GREATER, y.clone(), l.1.clone()),
            _ => Expr::fn2(sym::ELEMENT, y.clone(), Expr::symbol(sym::REALS)),
        };
        let mut xs: Vec<(f64, Expr)> = p.clone();
        xs.extend(q.iter().map(|(v, b)| (y0 - v, minus(y, b))));
        xs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut sum, mut want) = (vec![], 0.0);
        for j in 0..=xs.len() {
            let (a, b) = (if j == 0 { None } else { Some(&xs[j - 1]) }, xs.get(j));
            let m = match (a, b) { (Some(a), Some(b)) => (a.0 + b.0) / 2.0, (None, Some(b)) => b.0 - 1.0, (Some(a), None) => a.0 + 1.0, _ => 0.3 };
            let (Some(u), Some(v)) = (around(cx, &f, x, m)?, around(cx, &g, x, y0 - m)?) else { return Ok(Found::Nothing) };
            let e = cx.value(&Expr::fn2(sym::TIMES, u, at(&v, x, &minus(y, x))))?;
            if e.is_int(0) { continue; }
            let (lo, hi) = (a.map_or(put("-Infinity", &[]), |a| a.1.clone()), b.map_or(Expr::symbol(sym::INFINITY), |b| b.1.clone()));
            let w = &[("gg", &given), ("ee", &e), ("xx", x), ("ll", &lo), ("hh", &hi)];
            let Some(v) = found(cx, "Assuming[gg, Integrate[ee, {xx, ll, hh}]]", w)?.filter(|v| !v.contains(x)) else { return Ok(Found::Nothing) };
            let r = put("NIntegrate[ee, {xx, ll, hh}]", &[("ee", &e), ("xx", x), ("ll", &lo), ("hh", &hi)]);
            let Some(r) = value_of(cx, &at(&r, y, &Expr::real(y0)))? else { return Ok(Found::Nothing) };
            want += r;
            sum.push(v);
        }
        let Some(v) = found(cx, "Simplify[ss, gg]", &[("ss", &Expr::of(sym::PLUS, sum)), ("gg", &given)])? else { return Ok(Found::Nothing) };
        if value_of(cx, &at(&v, y, &Expr::real(y0)))?.is_none_or(|v| !same(v, want, 1e-6)) { return Ok(Found::Nothing); }
        pieces.push(v);
    }
    if n == 0 { return Ok(Found::Weak(pieces.remove(0), Basis::Certified)); }
    let mut rows = vec![];
    let mut k = 0;
    while k <= n {
        let from = k;
        while k < n && pieces[k + 1] == pieces[from] { k += 1; }
        if !pieces[from].is_int(0) {
            let q = match (from, k) { (0, k) if k == n => Expr::bool(true), (0, k) => Expr::fn2(sym::LESS, y.clone(), cuts[k].1.clone()), (f, k) if k == n => Expr::fn2(sym::GREATER_EQUAL, y.clone(), cuts[f - 1].1.clone()), (f, k) => Expr::of(sym::LESS_EQUAL, vec![cuts[f - 1].1.clone(), y.clone(), cuts[k].1.clone()]) };
            rows.push(list(vec![pieces[from].clone(), q]));
        }
        k += 1;
    }
    Ok(Found::Weak(cx.value(&Expr::call("Piecewise", vec![list(rows), int(0)]))?, Basis::Certified))
}

fn second(a: &[Expr]) -> Vec<Expr> {
    a.iter().skip(1).filter(|e| e.args_if(sym::RULE).is_none()).map(|e| of(e).0).collect()
}
fn ranged(a: &[Expr]) -> Vec<Expr> {
    a.get(1).map(|e| of(e).0).into_iter().collect()
}
const fn f(name: &'static str, usage: &'static str, lo: usize, hi: usize) -> Function {
    Function::new(name, usage).args(lo, hi)
}
pub const FUNCTIONS: &[Function] = &[
    f("Dt", "Dt[f] is the total derivative, where every letter may depend on the others; Dt[f, x] the one by x; Constants -> {a} names letters that stand still", 1, usize::MAX).search(total, claims::never).examples(&[("Dt[x y]", "y Dt[x]+x Dt[y]"), ("Dt[a x^2,x,Constants->{a}]", "2 a x")]),
    f("ImplicitSlope", "ImplicitSlope[equation, y, x] is the derivative of the y that the equation makes a function of x; {x, 2} in place of x the second one", 3, 4).search(implicit, claims::never).examples(&[("ImplicitSlope[x^2+y^2==1,y,x]", "-x/y")]),
    f("StepQuotient", "StepQuotient[f, {x, h}] is (f(x + h) - f(x))/h", 2, usize::MAX).binds(second).search(quotient, claims::never).examples(&[("StepQuotient[x^2,{x,h}]", "h+2 x")]),
    f("DifferenceDelta", "DifferenceDelta[f, x] is f(x + 1) - f(x); {x, n} takes it n times, and {x, n, h} in steps of h", 2, usize::MAX).binds(second).search(|cx, a| steps(cx, a, "DifferenceDelta"), claims::never).examples(&[("DifferenceDelta[x^2,x]", "1+2 x")]),
    f("DiscreteRatio", "DiscreteRatio[f, x] is f(x + 1)/f(x)", 2, usize::MAX).binds(second).search(|cx, a| steps(cx, a, "DiscreteRatio"), claims::never).examples(&[("DiscreteRatio[n!,n]", "n+1")]),
    f("DiscreteShift", "DiscreteShift[f, x] is f(x + 1), and DiscreteShift[f, {x, n}] is f(x + n)", 2, usize::MAX).binds(second).search(|cx, a| steps(cx, a, "DiscreteShift"), claims::never).examples(&[("DiscreteShift[a^n,{n,2}]", "a^(n+2)")]),
    f("FourierCoefficient", "FourierCoefficient[f, x, n] is the factor of E^(I n x) in the Fourier series of f on the range from -Pi to Pi", 3, 3).binds(ranged).search(|cx, a| coefficient(cx, a, Wave::Both), claims::never).examples(&[("FourierCoefficient[x^2,x,1]", "-2")]),
    f("FourierSinCoefficient", "FourierSinCoefficient[f, x, n] is the factor of Sin[n x] in the series of sines on the range from 0 to Pi", 3, 3).binds(ranged).search(|cx, a| coefficient(cx, a, Wave::Sin), claims::never).examples(&[("FourierSinCoefficient[x,x,2]", "-1")]),
    f("FourierCosCoefficient", "FourierCosCoefficient[f, x, n] is the factor of Cos[n x] in the series of cosines on the range from 0 to Pi", 3, 3).binds(ranged).search(|cx, a| coefficient(cx, a, Wave::Cos), claims::never).examples(&[("FourierCosCoefficient[x^2,x,2]", "1")]),
    f("FourierTrigSeries", "FourierTrigSeries[f, x, n] is the Fourier series of f on the range from -Pi to Pi up to Sin[n x] and Cos[n x]", 3, 3).binds(ranged).search(|cx, a| waves(cx, a, Wave::Both), claims::never).examples(&[("FourierTrigSeries[x,x,2]", "2 Sin[x]-Sin[2 x]")]),
    f("FourierSinSeries", "FourierSinSeries[f, x, n] is the series of sines of f on the range from 0 to Pi, up to Sin[n x]", 3, 3).binds(ranged).search(|cx, a| waves(cx, a, Wave::Sin), claims::never).examples(&[("FourierSinSeries[1,x,3]", "4 Sin[x]/Pi+4 Sin[3 x]/(3 Pi)")]),
    f("FourierCosSeries", "FourierCosSeries[f, x, n] is the series of cosines of f on the range from 0 to Pi, up to Cos[n x]", 3, 3).binds(ranged).search(|cx, a| waves(cx, a, Wave::Cos), claims::never).examples(&[("FourierCosSeries[x,x,1]", "Pi/2-4 Cos[x]/Pi")]),
    f("MellinTransform", "MellinTransform[f, x, s] is the integral of x^(s - 1) f over x from 0 to Infinity", 3, 3).binds(ranged).search(mellin, claims::never).examples(&[("MellinTransform[E^(-x),x,s]", "Gamma[s]")]),
    f("FourierCosTransform", "FourierCosTransform[f, x, w] is Sqrt[2/Pi] times the integral of f Cos[w x] over x from 0 to Infinity, for w > 0", 3, 3).binds(ranged).search(|cx, a| half_wave(cx, a, "Cos"), claims::never).examples(&[("FourierCosTransform[E^(-x),x,w]", "Sqrt[2/Pi]/(1+w^2)")]),
    f("FourierSinTransform", "FourierSinTransform[f, x, w] is Sqrt[2/Pi] times the integral of f Sin[w x] over x from 0 to Infinity, for w > 0", 3, 3).binds(ranged).search(|cx, a| half_wave(cx, a, "Sin"), claims::never).examples(&[("FourierSinTransform[E^(-x),x,w]", "Sqrt[2/Pi] w/(1+w^2)")]),
    f("InverseFourierCosTransform", "InverseFourierCosTransform[f, x, w] is Sqrt[2/Pi] times the integral of f Cos[w x] over x from 0 to Infinity, for w > 0", 3, 3).binds(ranged).search(|cx, a| half_wave(cx, a, "Cos"), claims::never).examples(&[("InverseFourierCosTransform[E^(-x),x,w]", "Sqrt[2/Pi]/(1+w^2)")]),
    f("InverseFourierSinTransform", "InverseFourierSinTransform[f, x, w] is Sqrt[2/Pi] times the integral of f Sin[w x] over x from 0 to Infinity, for w > 0", 3, 3).binds(ranged).search(|cx, a| half_wave(cx, a, "Sin"), claims::never).examples(&[("InverseFourierSinTransform[E^(-x),x,w]", "Sqrt[2/Pi] w/(1+w^2)")]),
    f("CountRoots", "CountRoots[p, x] is the number of real zeros of a polynomial, each as often as it is one; CountRoots[p, {x, a, b}] counts those from a to b", 2, 2).search(count_roots, claims::never).examples(&[("CountRoots[x^5-3x+1,x]", "3"), ("CountRoots[(x-1)^2(x+2),{x,0,5}]", "2")]),
    f("RootIntervals", "RootIntervals[p] gives for each different real zero of a polynomial an interval that has no other, and how often it is one", 1, 1).search(root_intervals, claims::never).examples(&[("Length[First[RootIntervals[x^5-3x+1]]]", "3"), ("RootIntervals[(x-1)^2(x+2)]", "{{{-2,-2},{1,1}},{1,2}}")]),
    f("PathLength", "PathLength[f, {x, a, b}] is the length of the graph of f, PathLength[{x, y}, {t, a, b}] the length of the way of a point, and PathLength[Circle[{0, 0}, r]] the length of a figure", 1, 3).attrs(HOLD_FIRST).binds(ranged).search(length, claims::never).examples(&[("PathLength[{3 Cos[t],3 Sin[t]},{t,0,Pi/2}]", "3 Pi/2")]),
    f("Asymptotic", "Asymptotic[f, x -> a] is the simplest function that f comes close to near a: the quotient of both goes to 1; Asymptotic[f, {x, a, n}] is the series up to the power n", 2, 2).search(asymptotic, claims::never).examples(&[("Asymptotic[Sin[x]-x,x->0]", "-x^3/6"), ("Asymptotic[HarmonicNumber[n],n->Infinity]", "Log[n]")]),
    f("DiscreteAsymptotic", "DiscreteAsymptotic[f, n -> Infinity] is the simplest function that the sequence f comes close to", 2, 2).search(asymptotic, claims::never).examples(&[("DiscreteAsymptotic[Binomial[2n,n],n->Infinity]", "4^n/Sqrt[Pi n]")]),
    f("AsymptoticSolve", "AsymptoticSolve[equation, x, {e, 0, n}] gives the solutions x of an equation with a small number e as series in e up to the power n; x -> b in place of x only the one that starts at b", 3, 3).search(perturbed, claims::never).examples(&[("AsymptoticSolve[x^2+e x-1==0,x->1,{e,0,2}]", "{{x->1-e/2+e^2/8}}")]),
    f("NLimit", "NLimit[f, x -> a] is a limit as a decimal", 2, 2).search(|cx, a| numeric_limit(cx, a), claims::never).examples(&[("NLimit[Sin[x]/x,x->0]", "1.")]),
    f("ND", "ND[f, x, a] is the slope of f at a as a decimal, ND[f, {x, n}, a] the n-th derivative there", 3, 3).search(|_, a| Ok(Found::Again(put("N[D[ff, xx] /. yy -> aa]", &[("ff", &a[0]), ("xx", &a[1]), ("yy", &a[1].args_if(sym::LIST).and_then(|v| v.first().cloned()).unwrap_or(a[1].clone())), ("aa", &a[2])]))), claims::never).examples(&[("ND[x^3,x,2]", "12.")]),
    f("Cyclotomic", "Cyclotomic[n, x] is the polynomial whose zeros are the primitive n-th roots of 1", 2, 2).search(cyclotomic, claims::never).examples(&[("Cyclotomic[12,x]", "x^4-x^2+1")]),
    f("Decompose", "Decompose[p, x] writes a polynomial as polynomials put into one another: the first one of the second one and so on", 2, 2).search(decompose, claims::never).examples(&[("Decompose[x^4+2x^2+3,x]", "{x^2+2x+3,x^2}")]),
    f("Subresultants", "Subresultants[p, q, x] are the principal subresultants: as many of the first ones are 0 as the polynomials have zeros in common", 3, 3).search(subresultants, claims::never).examples(&[("Subresultants[x^2-1,x^3-1,x]", "{0,1,1}")]),
    f("Adjugate", "Adjugate[m] has the minors of a square matrix with their signs, turned over: m . Adjugate[m] is Det[m] times the unit matrix", 1, 1).search(adjugate, claims::never).examples(&[("Adjugate[{{1,2},{3,4}}]", "{{4,-2},{-3,1}}")]),
    f("Permanent", "Permanent[m] is the determinant with a plus before every product", 1, 1).search(permanent, claims::never).examples(&[("Permanent[{{1,2},{3,4}}]", "10")]),
    f("DrazinInverse", "DrazinInverse[m] inverts a square matrix where it can be inverted and is 0 on what a power of it sends to 0", 1, 1).search(drazin, claims::never).examples(&[("DrazinInverse[{{1,1},{0,0}}]", "{{1,1},{0,0}}")]),
    f("MatrixMinimalPolynomial", "MatrixMinimalPolynomial[m, x] is the polynomial of least degree that gives 0 for the matrix in the place of x", 2, 2).search(least_polynomial, claims::never).examples(&[("MatrixMinimalPolynomial[{{2,0},{0,2}},x]", "x-2")]),
    f("ResidueAt", "ResidueAt[f, {x, a}] is the coefficient of 1/(x - a) in the series of f at a, also where a or f has letters", 2, 2).attrs(HOLD_FIRST).nearly().binds(crate::calculus::expanding).search(residue, claims::never).examples(&[("ResidueAt[1/(x^2+a^2),{x,I a}]", "-I/(2 a)")]),
    f("PadeApproximant", "PadeApproximant[f, {x, a, {m, n}}] is the quotient of a polynomial of degree m by one of degree n whose series at a is that of f up to the power m + n", 2, 2).attrs(HOLD_FIRST).nearly().binds(crate::calculus::expanding).search(pade, claims::never).examples(&[("PadeApproximant[Exp[x],{x,0,{1,1}}]", "(1+x/2)/(1-x/2)")]),
    f("InverseSeries", "InverseSeries[s] is the series of the inverse function; InverseSeries[s, y] writes it with the letter y", 1, 2).search(inverse_series, claims::never).examples(&[("Normal[InverseSeries[Series[Sin[x],{x,0,3}]]]", "x+x^3/6")]),
    f("ComposeSeries", "ComposeSeries[s, t] puts the series t into the series s", 2, 2).search(compose_series, claims::never).examples(&[("Normal[ComposeSeries[Series[Exp[x],{x,0,2}],Series[Sin[x],{x,0,2}]]]", "1+x+x^2/2")]),
    f("CoefficientArrays", "CoefficientArrays[{equations or polynomials}, {x, y}] are the constants, the coefficients of the letters, those of their products and so on: m0 + m1 . {x, y} + ({x, y} . m2 . {x, y}) + ...", 2, 2).search(coefficient_arrays, claims::never).examples(&[("CoefficientArrays[{x+2y==3,4x-y==2},{x,y}]", "{{-3,-2},{{1,2},{4,-1}}}")]),
    f("DiagonalizableMatrixQ", "has the square matrix as many independent eigenvectors as rows?", 1, 1).search(diagonalizable, claims::never).examples(&[("DiagonalizableMatrixQ[{{1,1},{0,1}}]", "False"), ("DiagonalizableMatrixQ[{{1,1},{0,2}}]", "True")]),
    f("Convolve", "Convolve[f, g, x, y] is the integral of f(x) g(y - x) over all x", 4, 4).binds(|a| vec![a[2].clone()]).search(convolve, claims::never).examples(&[("Convolve[E^(-x^2),E^(-x^2),x,y]", "Sqrt[Pi/2] E^(-y^2/2)")]),
];
