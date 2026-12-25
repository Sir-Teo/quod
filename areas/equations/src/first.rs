//! Equations of the first order that the kernel does not solve itself, by the types of the textbook.
//!
//! Every method returns what it found and what it may have lost. Whatever is returned was put back into the equation.
use crate::form::Ode;
use crate::read::plain;
use crate::tool::*;
use quod_area::{say, Cx, Say, R};
use quod_expr::Expr;
use quod_num::Rat;

pub enum Form {
    /// y = e
    Is(Expr),
    /// e = C, with the letter y
    Curve(Expr),
    /// x and y by the parameter p
    By(Expr, Expr),
}
pub struct Found {
    pub kind: &'static str,
    pub notes: Vec<Say>,
    pub general: Vec<Form>,
    /// Solutions that no value of the constant gives.
    pub lost: Vec<Expr>,
    /// Was it shown that there are no others?
    pub all: bool,
}
pub fn c1() -> Expr {
    Expr::call("C", vec![Expr::from(1)])
}
fn one() -> Expr {
    Expr::from(1)
}
/// The names of all types that an equation has.
pub struct Types {
    pub list: Vec<&'static str>,
    pub slope: Option<Expr>,
    pub bernoulli: Option<(Expr, Expr, Expr)>,
    pub shift: Option<Expr>,
    pub factor: Option<Expr>,
}
/// Decided with numbers at several places; a method that does not belong to the equation fails when its result is put back.
pub fn types(cx: &mut Cx, o: &Ode) -> R<Types> {
    let mut t = Types { list: vec![], slope: None, bernoulli: None, shift: None, factor: None };
    let (x, y, p) = (o.x.clone(), o.yy(0), o.yy(1));
    let Some((m, n)) = o.parts(cx)? else {
        // y = x p + g(p)
        if let Some((a, _)) = lagrange_parts(cx, o)? { t.list.push(if a == p { "Clairaut" } else { "Lagrange (d'Alembert)" }); }
        t.list.push("not linear in y'");
        return Ok(t);
    };
    let f = ask(cx, "-(mm)", &[("mm", &m)])?;
    let f = ask(cx, "ff oo", &[("ff", &f), ("oo", &upside(&n))])?;
    let (fy, fx) = (slope(cx, &f, &y)?, slope(cx, &f, &x)?);
    let flat = vanishes(cx, &fy);
    if flat { t.list.push("direct integration"); }
    if vanishes(cx, &fx) && !flat { t.list.push("autonomous"); }
    let fyy = slope(cx, &fy, &y)?;
    let mixed = { let d = slope(cx, &fx, &y)?; put("ff dd - aa bb", &[("ff", &f), ("dd", &d), ("aa", &fx), ("bb", &fy)]) };
    if !flat && vanishes(cx, &mixed) { t.list.push("separable"); }
    let linear = vanishes(cx, &fyy);
    if linear { t.list.push("linear"); }
    t.slope = Some(f.clone());
    if !linear {
        t.bernoulli = bernoulli_parts(cx, &f, &x, &y)?;
        if t.bernoulli.is_some() { t.list.push("Bernoulli"); }
    }
    let same = put("xx aa + yy bb", &[("xx", &x), ("aa", &fx), ("yy", &y), ("bb", &fy)]);
    if !flat && vanishes(cx, &same) { t.list.push("homogeneous"); }
    if !linear {
        let third = slope(cx, &fyy, &y)?;
        if vanishes(cx, &third) { t.list.push("Riccati"); }
        // the slopes in x and in y are in the same proportion everywhere
        if let Some(k) = steady(cx, &Expr::call("Times", vec![fx.clone(), upside(&fy)]), [&x, &y])? {
            if !k.as_rat().is_some_and(|r| r.is_zero()) { t.list.push("of the form y' = g(a x + b y + c)"); t.shift = Some(k); }
        }
        if !t.list.contains(&"homogeneous") && t.shift.is_none() && linear_quotient(cx, &m, &n, &x, &y)?.is_some() { t.list.push("homogeneous after a shift"); }
    }
    let gap = { let (a, b) = (slope(cx, &m, &y)?, slope(cx, &n, &x)?); put("aa - bb", &[("aa", &a), ("bb", &b)]) };
    if vanishes(cx, &gap) {
        if m.contains(&y) || n.contains(&x) { t.list.push("exact"); }
    } else if !linear {
        let by_x = Expr::call("Times", vec![gap.clone(), upside(&n)]);
        let by_y = Expr::call("Times", vec![Expr::from(-1), gap, upside(&m)]);
        for (e, own, other) in [(by_x, &x, &y), (by_y, &y, &x)] {
            if moves(cx, &e, other)? { continue; }
            let e = simple(cx, &at(&e, other, &Expr::from(2)))?;
            if let Some(l) = integral(cx, &e, own)? {
                t.factor = Some(ask(cx, "Simplify[Exp[ll]]", &[("ll", &l)])?);
                t.list.push("exact with an integrating factor");
                break;
            }
        }
    }
    Ok(t)
}
/// n, a and b of y' = a y + b y^n: n from the slopes of f/y, a and b from the values at y = 1 and y = 2.
fn bernoulli_parts(cx: &mut Cx, f: &Expr, x: &Expr, y: &Expr) -> R<Option<(Expr, Expr, Expr)>> {
    let g = Expr::call("Times", vec![f.clone(), upside(y)]);
    let (g1, g2) = { let a = slope(cx, &g, y)?; let b = slope(cx, &a, y)?; (a, b) };
    let Some(e) = steady(cx, &Expr::call("Plus", vec![Expr::from(2), Expr::call("Times", vec![y.clone(), g2, upside(&g1)])]), [x, y])? else { return Ok(None) };
    if e.as_rat().is_some_and(|n| n == Rat::one()) { return Ok(None); }
    let value = |k: i64| at(f, y, &Expr::from(k));
    let b = ask(cx, "Simplify[(uu - 2 vv)/(2^ee - 2)]", &[("uu", &value(2)), ("vv", &value(1)), ("ee", &e)])?;
    let a = ask(cx, "Simplify[vv - bb]", &[("vv", &value(1)), ("bb", &b)])?;
    Ok((!a.as_rat().is_some_and(|r| r.is_zero())).then_some((e, a, b)))
}
/// Where the lines M = 0 and N = 0 cross, if both are linear.
fn linear_quotient(cx: &mut Cx, m: &Expr, n: &Expr, x: &Expr, y: &Expr) -> R<Option<(Expr, Expr)>> {
    // without a common denominator
    let q = ask(cx, "Together[mm]", &[("mm", m)])?;
    let below = ask(cx, "Denominator[qq]", &[("qq", &q)])?;
    let (n, d) = if below.contains(x) || below.contains(y) { (ask(cx, "Numerator[qq]", &[("qq", &q)])?, below) } else { (m.clone(), n.clone()) };
    let v = ask(cx, "{D[nn, xx], D[nn, yy], D[dd, xx], D[dd, yy]}", &[("nn", &n), ("dd", &d), ("xx", x), ("yy", y)])?;
    if v.args().iter().any(|e| e.contains(x) || e.contains(y)) { return Ok(None); }
    let det = ask(cx, "Simplify[aa dd - bb cc]", &[("aa", &v.args()[0]), ("bb", &v.args()[1]), ("cc", &v.args()[2]), ("dd", &v.args()[3])])?;
    if det.as_rat().is_none_or(|r| r.is_zero()) { return Ok(None); }
    let zero = Expr::from(0);
    let at0 = |e: &Expr| at(&at(e, x, &zero), y, &zero);
    let (c, g) = (at0(&n), at0(&d));
    let u = ask(cx, "Simplify[(bb gg - ee cc)/dd]", &[("bb", &v.args()[1]), ("gg", &g), ("ee", &v.args()[3]), ("cc", &c), ("dd", &det)])?;
    let w = ask(cx, "Simplify[(kk cc - aa gg)/dd]", &[("kk", &v.args()[2]), ("aa", &v.args()[0]), ("gg", &g), ("cc", &c), ("dd", &det)])?;
    Ok(Some((u, w)))
}
/// The two places in one period.
fn both(cx: &mut Cx, h: &Expr, y: &Expr, how: [&str; 2], r: &Expr) -> R<Option<Vec<Expr>>> {
    let mut v = vec![];
    for t in how {
        let r = ask(cx, t, &[("rr", r)])?;
        let Some(w) = isolate(cx, h, y, &r)? else { return Ok(None) };
        v.extend(w);
    }
    Ok(Some(v))
}
/// Takes y out of `h(y) = r`, where y stands at one place or where Solve knows better.
pub fn isolate(cx: &mut Cx, h: &Expr, y: &Expr, r: &Expr) -> R<Option<Vec<Expr>>> {
    if h == y { return Ok(Some(vec![r.clone()])); }
    let places = { let mut n = 0; h.any(&mut |t| { n += usize::from(t == y); false }); n };
    let head = h.head_name().map(str::to_string);
    let a = h.args().to_vec();
    if let (Some("Plus" | "Times"), 1) = (head.as_deref(), places.min(1)) {
        let (with, without): (Vec<Expr>, Vec<Expr>) = a.iter().cloned().partition(|t| t.contains(y));
        if with.len() == 1 && !without.is_empty() {
            let rest = Expr::call(head.as_deref().unwrap_or("Plus"), without);
            let r = ask(cx, if head.as_deref() == Some("Plus") { "rr - ss" } else { "rr/(ss)" }, &[("rr", r), ("ss", &rest)])?;
            return isolate(cx, &with[0], y, &r);
        }
    }
    let inner = |cx: &mut Cx, k: usize, how: &str| -> R<Option<Vec<Expr>>> { let r = ask(cx, how, &[("rr", r)])?; isolate(cx, &a[k], y, &r) };
    match head.as_deref() {
        Some("Log") if a.len() == 1 => return inner(cx, 0, "Exp[rr]"),
        Some("ArcTan") if a.len() == 1 => return inner(cx, 0, "Tan[rr]"),
        Some("ArcSin") => return inner(cx, 0, "Sin[rr]"),
        Some("ArcCos") => return inner(cx, 0, "Cos[rr]"),
        Some("ArcSinh") => return inner(cx, 0, "Sinh[rr]"),
        Some("ArcTanh") => return inner(cx, 0, "Tanh[rr]"),
        Some("Sin") => return both(cx, &a[0], y, ["ArcSin[rr]", "Pi - ArcSin[rr]"], r),
        Some("Cos") => return both(cx, &a[0], y, ["ArcCos[rr]", "-ArcCos[rr]"], r),
        Some("Tan") => return inner(cx, 0, "ArcTan[rr]"),
        Some("Sinh") => return inner(cx, 0, "ArcSinh[rr]"),
        Some("Power") if !a[0].contains(y) => { let r = ask(cx, "Log[rr]/Log[bb]", &[("rr", r), ("bb", &a[0])])?; return isolate(cx, &a[1], y, &r); }
        Some("Power") if a[0] != *y || a[1].as_rat().is_some() => {
            if let Some(n) = a[1].as_rat() {
                let r1 = ask(cx, "(rr)^(1/nn)", &[("rr", r), ("nn", &a[1])])?;
                let mut v = isolate(cx, &a[0], y, &r1)?;
                let even = n.is_int() && (&n * &Rat::frac(1, 2)).is_int() || !n.is_int() && Rat::from(n.num().clone()).to_f64() as i64 % 2 == 0;
                if even {
                    let r2 = ask(cx, "-(rr)", &[("rr", &r1)])?;
                    match (&mut v, isolate(cx, &a[0], y, &r2)?) { (Some(v), Some(w)) => v.extend(w), _ => return Ok(None) }
                }
                return Ok(v);
            }
        }
        _ => {}
    }
    // y on several places: polynomials and quotients of them
    let k = sym("kk");
    let v = roots(cx, &equal(h.clone(), k.clone()), y)?;
    Ok(v.filter(|v| !v.is_empty() && v.len() < 3).map(|v| v.iter().map(|e| at(e, &k, r)).collect()))
}
/// sum r_i Log[u_i] as (product of powers, the factor before it), when nothing else is there.
fn as_log(cx: &mut Cx, h: &Expr, y: &Expr) -> R<Option<(Expr, Rat)>> {
    let e = ask(cx, "Expand[ee]", &[("ee", h)])?;
    let terms = if e.head_name() == Some("Plus") { e.args().to_vec() } else { vec![e] };
    let mut logs: Vec<(Rat, Expr)> = vec![];
    for t in terms {
        if !t.contains(y) { continue; }
        let (c, l) = match t.args_of("Times") { Some([c, l]) => (c.as_rat(), l.clone()), _ => (Some(Rat::one()), t.clone()) };
        match (c, l.args_of("Log")) { (Some(c), Some([u])) => logs.push((c, u.clone())), _ => return Ok(None) }
    }
    if logs.is_empty() { return Ok(None); }
    // the smallest whole number that clears all fractions
    let Some(k) = (1..25i64).find(|k| logs.iter().all(|l| (&l.0 * &Rat::from(*k)).is_int())) else { return Ok(None) };
    let g = logs.iter().map(|l| (&l.0 * &Rat::from(k)).to_f64().abs() as i64).fold(0, |a, b| { let (mut a, mut b) = (a, b); while b > 0 { (a, b) = (b, a % b); } a }).max(1);
    let k = Rat::frac(k, g);
    let k = if logs[0].0.is_neg() { -&k } else { k };
    let u = Expr::call("Times", logs.into_iter().map(|(c, u)| Expr::call("Power", vec![u, Expr::rat(&c * &k)])).collect());
    let u = simple(cx, &u)?;
    Ok(Some((u, k)))
}
pub struct Split {
    /// H(y) = G(x) + C or U(y) = C E^(k G)
    pub curve: Expr,
    pub explicit: Option<Vec<Expr>>,
    pub lost: Vec<Expr>,
    pub smooth: bool,
    /// Are these all the zeros?
    pub known: bool,
    /// Do they repeat with the period of a sine or a cosine?
    pub again: bool,
}
/// y' = g(x) h(y). `None` when an integral is not known.
pub fn separate(cx: &mut Cx, g: &Expr, h: &Expr, x: &Expr, y: &Expr, c: &Expr) -> R<Option<Split>> {
    // factors without y go to the other side
    let (own, h): (Vec<Expr>, Expr) = match h.args_of("Times") {
        Some(t) => { let (a, b): (Vec<Expr>, Vec<Expr>) = t.iter().cloned().partition(|t| !t.contains(y)); (a, Expr::call("Times", b)) }
        None => (vec![], h.clone()),
    };
    let h = &plainly(cx, &h)?;
    let g = &if own.is_empty() { g.clone() } else { plainly(cx, &Expr::call("Times", own.into_iter().chain([g.clone()]).collect()))? };
    let one_over = ask(cx, "oo", &[("oo", &upside(h))])?;
    let (Some(left), Some(right)) = (integral(cx, &one_over, y)?, integral(cx, g, x)?) else { return Ok(None) };
    let smooth = !h.any(&mut |t| t.args_of("Power").is_some_and(|a| a[0].contains(y) && a[1].as_rat().is_none_or(|n| !n.is_int())) || matches!(t.head_name(), Some("Abs" | "Log")) && t.contains(y));
    // Sin and Cos come to 0 again and again: the zeros of one period, from which the others follow
    let waves = |e: &Expr| e.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc")) && t.contains(y));
    let never = h.args_of("Power").is_some_and(|a| !a[0].contains(y) || a[1].as_rat().is_some_and(|n| n.is_neg()));
    let lost = if never || !h.contains(y) { Some(vec![]) } else if waves(h) { isolate(cx, h, y, &Expr::from(0))? } else { roots(cx, &equal(h.clone(), Expr::from(0)), y)? };
    let known = lost.is_some() && !waves(h) && !waves(&left);
    let mut keep = vec![];
    for l in lost.unwrap_or_default() { if (real(cx, &l) || !l.variables().is_empty()) && !keep.contains(&l) { keep.push(l); } }
    let logs = as_log(cx, &left, y)?;
    let (curve, explicit) = match logs {
        Some((u, k)) => {
            let k = Expr::rat(k);
            // U / E^(k G) = C
            let e = ask(cx, "Simplify[Exp[kk gg]]", &[("kk", &k), ("gg", &right)])?;
            let r = Expr::call("Times", vec![c.clone(), e.clone()]);
            let v = isolate(cx, &u, y, &r)?;
            (Expr::call("Times", vec![u, Expr::call("Power", vec![e, Expr::from(-1)])]), v)
        }
        None => {
            let curve = ask(cx, "ll - rr", &[("ll", &left), ("rr", &right)])?;
            let r = Expr::call("Plus", vec![right, c.clone()]);
            (curve, isolate(cx, &left, y, &r)?)
        }
    };
    let curve = simple(cx, &curve)?;
    Ok(Some(Split { curve, explicit, again: !keep.is_empty() && waves(h), lost: keep, smooth, known }))
}
fn forms(s: &Split) -> Vec<Form> {
    match &s.explicit { Some(v) => v.iter().cloned().map(Form::Is).collect(), None => vec![Form::Curve(s.curve.clone())] }
}
const AGAIN: &str = "The sine and the cosine repeat, so further ones of the same kind follow after each period";
fn listed(v: &[Expr], o: &Ode) -> String {
    v.iter().map(|e| format!("{} = {}", o.y, plain(e))).collect::<Vec<_>>().join(", ")
}
/// Tries the types one after the other. The start values are not looked at here.
pub fn solve(cx: &mut Cx, o: &Ode) -> R<Option<Found>> {
    let t = types(cx, o)?;
    let (x, y) = (o.x.clone(), o.yy(0));
    let has = |n: &str| t.list.contains(&n);
    if has("Clairaut") || has("Lagrange (d'Alembert)") { return lagrange(cx, o); }
    let Some(f) = t.slope.clone() else { return branches(cx, o) };
    if has("Bernoulli") {
        if let Some(b) = t.bernoulli.as_ref() { if let Some(r) = bernoulli(cx, o, b)? { return Ok(Some(r)); } }
    }
    if has("separable") || has("autonomous") {
        if let Some((g, h)) = halves(cx, &f, &x, &y)? {
            if let Some(s) = separate(cx, &g, &h, &x, &y, &c1())? {
                let v = h.clone();
                let mut notes = vec![say!("Separable: y' is {g} times {h}. Bring all y to one side and integrate both", g = g, h = v)];
                if !s.lost.is_empty() { notes.push(say!("Dividing by {h} loses the constant solutions {all}", h = h.clone(), all = listed(&s.lost, o))); }
                if s.again { notes.push(AGAIN.into()); }
                if !s.smooth { notes.push("Where the right side has no slope in y, a solution can follow a constant one for a while and then leave it. Such joined solutions are not listed".into()); }
                return Ok(Some(Found { kind: "separable", notes, general: forms(&s), all: s.smooth && s.known, lost: s.lost }));
            }
        }
    }
    if has("exact") {
        if let Some((m, n)) = o.parts(cx)? {
            if let Some(r) = exact(cx, o, &m, &n, None)? { return Ok(Some(r)); }
        }
    }
    if has("homogeneous") {
        if let Some(r) = homogeneous(cx, o, &f, None)? { return Ok(Some(r)); }
    }
    if let Some(k) = &t.shift {
        if let Some(r) = shifted_line(cx, o, &f, k)? { return Ok(Some(r)); }
    }
    if let Some(mu) = &t.factor {
        if let Some((m, n)) = o.parts(cx)? {
            let (a, b) = (ask(cx, "Simplify[mm uu]", &[("mm", &m), ("uu", mu)])?, ask(cx, "Simplify[mm uu]", &[("mm", &n), ("uu", mu)])?);
            if let Some(r) = exact(cx, o, &a, &b, Some(mu))? { return Ok(Some(r)); }
        }
    }
    if has("Riccati") {
        if let Some(r) = riccati(cx, o, &f)? { return Ok(Some(r)); }
    }
    if has("homogeneous after a shift") {
        if let Some((m, n)) = o.parts(cx)? {
            if let Some(c) = linear_quotient(cx, &m, &n, &x, &y)? { if let Some(r) = homogeneous(cx, o, &f, Some(c))? { return Ok(Some(r)); } }
        }
    }
    swapped(cx, o, &f)
}
/// y' = 1/(a(y) x + b(y)): then x as a function of y is linear, x' = a x + b.
fn swapped(cx: &mut Cx, o: &Ode, f: &Expr) -> R<Option<Found>> {
    let (x, y) = (&o.x, o.yy(0));
    let g = ask(cx, "Simplify[1/(ff)]", &[("ff", f)])?;
    let a = { let d = diff(cx, &g, x)?; simple(cx, &d)? };
    if a.contains(x) || !g.contains(&y) { return Ok(None); }
    let b = simple(cx, &at(&g, x, &Expr::from(0)))?;
    let Some(own) = linear(cx, &a, &b, &y, &c1())? else { return Ok(None) };
    // x = C h(y) + k(y), so (x - k)/h stays constant
    let k = at(&own, &c1(), &Expr::from(0));
    let curve = ask(cx, "Simplify[(xx - (kk))/(ee - (kk))]", &[("xx", x), ("kk", &k), ("ee", &at(&own, &c1(), &one()))])?;
    let lost: Vec<Expr> = roots(cx, &equal(f.clone(), Expr::from(0)), &y)?.unwrap_or_default().into_iter().filter(|l| !l.contains(x)).collect();
    let mut notes = vec![say!("Not linear in {y}, but linear in {x}: as a function of {y} it is d{x}/d{y} = {g}", x = x, y = o.y.to_string(), g = g.clone())];
    if !lost.is_empty() { notes.push(say!("Turning the equation round loses {all}", all = listed(&lost, o))); }
    Ok(Some(Found { kind: "linear in x as a function of y", notes, general: vec![Form::Curve(curve)], lost, all: false }))
}
/// g(x) and h(y) of a product, taken at a place where neither is 0.
pub fn halves(cx: &mut Cx, f: &Expr, x: &Expr, y: &Expr) -> R<Option<(Expr, Expr)>> {
    if !f.contains(x) { return Ok(Some((one(), f.clone()))); }
    if !f.contains(y) { return Ok(Some((f.clone(), one()))); }
    // by the factors, which keeps the numbers pretty
    let p = ask(cx, "Factor[Together[ff]]", &[("ff", f)])?;
    for e in [p, f.clone()] {
        let parts = if e.head_name() == Some("Times") { e.args().to_vec() } else { vec![e] };
        if parts.iter().all(|t| !t.contains(x) || !t.contains(y)) {
            let (a, b): (Vec<Expr>, Vec<Expr>) = parts.into_iter().partition(|t| !t.contains(y));
            let g = if a.is_empty() { one() } else { plainly(cx, &Expr::call("Times", a))? };
            let h = plainly(cx, &Expr::call("Times", b))?;
            return Ok(Some((g, h)));
        }
    }
    for (a, b) in [(1i64, 1i64), (1, 2), (2, 3), (3, 5)] {
        let (a, b) = (Expr::from(a), Expr::from(b));
        let k = at(&at(f, x, &a), y, &b);
        let k = simple(cx, &k)?;
        if value_of(cx, &k).is_some_and(|k| k.abs() > 1e-9) {
            let g = ask(cx, "Simplify[(ff)/(kk)]", &[("ff", &at(f, y, &b)), ("kk", &k)])?;
            let h = simple(cx, &at(f, x, &a))?;
            let r = ask(cx, "gg hh - ff", &[("gg", &g), ("hh", &h), ("ff", f)])?;
            if is_zero(cx, &r)? { return Ok(Some((g, h))); }
        }
    }
    Ok(None)
}
/// y' = a y + b: e^A (∫ e^-A b + C).
pub fn linear(cx: &mut Cx, a: &Expr, b: &Expr, x: &Expr, c: &Expr) -> R<Option<Expr>> {
    let Some(big) = integral(cx, a, x)? else { return Ok(None) };
    let e = ask(cx, "Simplify[Exp[aa]]", &[("aa", &big)])?;
    let inside = ask(cx, "Simplify[(bb)/(ee)]", &[("bb", b), ("ee", &e)])?;
    let Some(i) = integral(cx, &inside, x)? else { return Ok(None) };
    Ok(Some(ask(cx, "Expand[ee (ii + cc)]", &[("ee", &e), ("ii", &i), ("cc", c)])?))
}
/// a v + b, as one writes it.
fn straight(cx: &mut Cx, a: &Expr, b: &Expr) -> R<String> {
    Ok(plain(&ask(cx, "aa vv + bb", &[("aa", a), ("bb", b), ("vv", &sym("v"))])?))
}
fn bernoulli(cx: &mut Cx, o: &Ode, (n, a, b): &(Expr, Expr, Expr)) -> R<Option<Found>> {
    let m = ask(cx, "1 - nn", &[("nn", n)])?;
    let (a1, b1) = (ask(cx, "mm aa", &[("mm", &m), ("aa", a)])?, ask(cx, "mm bb", &[("mm", &m), ("bb", b)])?);
    let Some(v) = linear(cx, &a1, &b1, &o.x, &c1())? else { return Ok(None) };
    let v = ask(cx, "Together[vv]", &[("vv", &v)])?;
    let plus = ask(cx, "Simplify[(vv)^(1/mm)]", &[("vv", &v), ("mm", &m)])?;
    let mut general = vec![Form::Is(plus.clone())];
    let whole = m.as_rat().filter(|r| r.is_int()).map(|r| r.to_f64() as i64);
    if whole.is_some_and(|m| m % 2 == 0) { general.push(Form::Is(ask(cx, "-(vv)", &[("vv", &plus)])?)); }
    let mut notes = vec![say!("A Bernoulli equation: {y}' = a {y} + b {y}^n with a = {a}, b = {b}, n = {n}. With v = {y}^({m}) it becomes linear: v' = {r}", y = o.y.to_string(), a = a, b = b, n = n, m = m, r = straight(cx, &a1, &b1)?)];
    let lost = if n.as_rat().is_some_and(|r| r > Rat::zero()) { notes.push(say!("Dividing by {y}^n loses the solution {y} = 0", y = o.y.to_string())); vec![Expr::from(0)] } else { vec![] };
    let all = n.as_rat().is_some_and(|r| r.is_int() && r > Rat::one());
    Ok(Some(Found { kind: "Bernoulli", notes, general, lost, all }))
}
/// y = x u, and with a point (h, k) in the middle: y - k = (x - h) u.
fn homogeneous(cx: &mut Cx, o: &Ode, f: &Expr, middle: Option<(Expr, Expr)>) -> R<Option<Found>> {
    let (x, y, u) = (o.x.clone(), o.yy(0), sym("u"));
    let zero = Expr::from(0);
    let (h, k) = middle.clone().unwrap_or((zero.clone(), zero));
    let g = at(&at(f, &x, &Expr::call("Plus", vec![h.clone(), one()])), &y, &Expr::call("Plus", vec![k.clone(), u.clone()]));
    let g = simple(cx, &g)?;
    let turned = ask(cx, "Together[gg - uu]", &[("gg", &g), ("uu", &u)])?;
    let from = ask(cx, "xx - hh", &[("xx", &x), ("hh", &h)])?;
    let up = ask(cx, "yy - kk", &[("yy", &y), ("kk", &k)])?;
    let quotient = Expr::call("Times", vec![up.clone(), Expr::call("Power", vec![from.clone(), Expr::from(-1)])]);
    if is_zero(cx, &turned)? {
        let e = ask(cx, "kk + cc (ff)", &[("kk", &k), ("cc", &c1()), ("ff", &from)])?;
        return Ok(Some(Found { kind: "homogeneous", notes: vec!["The slope is that of the line to the middle: the solutions are these lines".into()], general: vec![Form::Is(e)], lost: vec![], all: true }));
    }
    let t = sym("tt");
    let over = ask(cx, "1/tt", &[])?;
    let Some(s) = separate(cx, &over, &turned, &t, &u, &c1())? else { return Ok(None) };
    let back = |cx: &mut Cx, e: &Expr| -> R<Expr> { let e = at(&at(e, &u, &quotient), &t, &from); simple(cx, &e) };
    let curve = back(cx, &s.curve)?;
    let lines: Vec<Expr> = s.lost.iter().map(|c| ask(cx, "Expand[kk + cc (ff)]", &[("kk", &k), ("cc", c), ("ff", &from)])).collect::<R<_>>()?;
    // y itself, from u = y/x, or else out of the curve
    let mut general = vec![];
    if let Some(v) = &s.explicit {
        for e in v { let e = at(e, &t, &from); let e = ask(cx, "Simplify[kk + (ff) (ee)]", &[("kk", &k), ("ff", &from), ("ee", &e)])?; general.push(Form::Is(e)); }
    } else if let Some(v) = isolate_curve(cx, &curve, &y)? {
        general = v.into_iter().map(Form::Is).collect();
    } else {
        general.push(Form::Curve(curve));
    }
    let mut notes = if middle.is_some() {
        vec![say!("The lines above and below cross at ({h}, {k}). Seen from there the slope depends on the direction only; u = (y - {k})/(x - {h}) separates", h = h, k = k)]
    } else {
        vec![say!("Homogeneous: the slope depends on {y}/{x} only. With {y} = {x} u it separates: {x} u' = {r}", y = o.y.to_string(), x = x, r = turned.clone())]
    };
    if !lines.is_empty() { notes.push(say!("Dividing loses the straight lines {all}", all = listed(&lines, o))); }
    if s.again { notes.push(AGAIN.into()); }
    Ok(Some(Found { kind: if middle.is_some() { "homogeneous after a shift" } else { "homogeneous" }, notes, general, lost: lines, all: s.smooth && s.known }))
}
/// y out of curve = C, only when it stays short.
fn isolate_curve(cx: &mut Cx, curve: &Expr, y: &Expr) -> R<Option<Vec<Expr>>> {
    let v = isolate(cx, curve, y, &c1())?;
    Ok(v.filter(|v| v.iter().all(|e| e.to_string().len() < 120)))
}
/// y' = g(y + k x): with u = y + k x it is u' = k + g(u).
fn shifted_line(cx: &mut Cx, o: &Ode, f: &Expr, k: &Expr) -> R<Option<Found>> {
    let (x, y, u) = (o.x.clone(), o.yy(0), sym("u"));
    let g = at(f, &y, &put("uu - kk xx", &[("uu", &u), ("kk", k), ("xx", &x)]));
    let g = simple(cx, &g)?;
    let g = if g.contains(&x) { simple(cx, &at(&g, &x, &Expr::from(0)))? } else { g };
    let r = ask(cx, "Together[kk + gg]", &[("kk", k), ("gg", &g)])?;
    let line = ask(cx, "yy + kk xx", &[("yy", &y), ("kk", k), ("xx", &x)])?;
    if is_zero(cx, &r)? { return Ok(None); }
    let Some(s) = separate(cx, &one(), &r, &x, &u, &c1())? else { return Ok(None) };
    let lost: Vec<Expr> = s.lost.iter().map(|c| ask(cx, "cc - kk xx", &[("cc", c), ("kk", k), ("xx", &x)])).collect::<R<_>>()?;
    let general = match &s.explicit { Some(v) => v.iter().map(|e| Ok(Form::Is(ask(cx, "Simplify[ee - kk xx]", &[("ee", e), ("kk", k), ("xx", &x)])?))).collect::<R<_>>()?, None => vec![Form::Curve(at(&s.curve, &u, &line))] };
    let mut notes = vec![say!("The slope depends on u = {u} only, and u' = {r} separates", u = line.clone(), r = r.clone())];
    if !lost.is_empty() { notes.push(say!("Dividing loses {all}", all = listed(&lost, o))); }
    if s.again { notes.push(AGAIN.into()); }
    Ok(Some(Found { kind: "of the form y' = g(a x + b y + c)", notes, general, lost, all: s.smooth && s.known }))
}
fn exact(cx: &mut Cx, o: &Ode, m: &Expr, n: &Expr, mu: Option<&Expr>) -> R<Option<Found>> {
    let (x, y) = (&o.x, o.yy(0));
    let Some(a) = integral(cx, m, x)? else { return Ok(None) };
    let rest = ask(cx, "Simplify[Expand[nn - D[aa, yy]]]", &[("nn", n), ("aa", &a), ("yy", &y)])?;
    if rest.contains(x) { return Ok(None); }
    let Some(b) = integral(cx, &rest, &y)? else { return Ok(None) };
    let phi = ask(cx, "Expand[aa + bb]", &[("aa", &a), ("bb", &b)])?;
    let v = isolate_curve(cx, &phi, &y)?;
    let mut notes = vec![];
    if let Some(mu) = mu { notes.push(say!("With the integrating factor {mu} it becomes exact", mu = mu.clone())); }
    notes.push(say!("Exact: ({m}) dx + ({n}) dy is the change of {phi}, which therefore stays constant", m = ask(cx, "mm", &[("mm", m)])?, n = ask(cx, "nn", &[("nn", n)])?, phi = phi.clone()));
    let mut lost = vec![];
    if let Some(mu) = mu.filter(|mu| mu.contains(&y)) {
        // Where the factor is infinite, a solution may have been divided away
        let one_over = ask(cx, "Simplify[1/(uu)]", &[("uu", mu)])?;
        for c in roots(cx, &equal(one_over, Expr::from(0)), &y)?.unwrap_or_default() {
            if !c.contains(x) && o.solves(cx, &c)? == Some(true) { lost.push(c); }
        }
        if !lost.is_empty() { notes.push(say!("Multiplying by the factor loses {all}", all = listed(&lost, o))); }
    }
    Ok(Some(Found { kind: if mu.is_some() { "exact with an integrating factor" } else { "exact" }, notes, general: v.map_or(vec![Form::Curve(phi)], |v| v.into_iter().map(Form::Is).collect()), lost, all: mu.is_none() }))
}
fn riccati(cx: &mut Cx, o: &Ode, f: &Expr) -> R<Option<Found>> {
    let (x, y) = (&o.x, o.yy(0));
    let zero = Expr::from(0);
    let q2 = ask(cx, "Simplify[D[ff, {yy, 2}]/2]", &[("ff", f), ("yy", &y)])?;
    let q1 = { let d = diff(cx, f, &y)?; simple(cx, &at(&d, &y, &zero))? };
    // a solution to begin with: c x^k, c + x, c - x, c E^x
    let c = sym("cc");
    let mut first = None;
    'try_: for shape in ["cc", "cc xx", "cc/xx", "cc xx^2", "cc/xx^2", "cc + xx", "cc - xx", "cc Exp[xx]", "cc Exp[-xx]", "xx + cc/xx", "-xx + cc/xx", "cc Tan[xx]", "cc Cot[xx]"] {
        let s = put(shape, &[("xx", x)]);
        let r = o.residual(cx, &s)?;
        // at two places the same number has to do
        let r1 = simple(cx, &at(&r, x, &Expr::from(1)))?;
        let candidates = if r1.contains(&c) { roots(cx, &equal(r1, zero.clone()), &c)?.unwrap_or_default() } else { vec![] };
        for v in candidates {
            if !real(cx, &v) { continue; }
            let s = simple(cx, &at(&s, &c, &v))?;
            if o.solves(cx, &s)? == Some(true) { first = Some(s); break 'try_; }
        }
    }
    let Some(y1) = first else { return Ok(None) };
    let a = ask(cx, "Simplify[-(aa + 2 bb ss)]", &[("aa", &q1), ("bb", &q2), ("ss", &y1)])?;
    let b = ask(cx, "-(bb)", &[("bb", &q2)])?;
    let Some(v) = linear(cx, &a, &b, x, &c1())? else { return Ok(None) };
    let e = ask(cx, "Simplify[ss + 1/(vv)]", &[("ss", &y1), ("vv", &v)])?;
    Ok(Some(Found {
        kind: "Riccati",
        notes: vec![say!("A Riccati equation: the right side is a quadratic in {y}. {y} = {s} is a solution that can be seen, and {y} = {s} + 1/v makes the equation linear: v' = {r}", y = o.y.to_string(), s = y1, r = straight(cx, &a, &b)?)],
        general: vec![Form::Is(e)], lost: vec![y1], all: true,
    }))
}
/// y = x a(p) + b(p), with y' for p.
fn lagrange_parts(cx: &mut Cx, o: &Ode) -> R<Option<(Expr, Expr)>> {
    let Some(v) = roots(cx, &equal(o.f.clone(), Expr::from(0)), &o.yy(0))? else { return Ok(None) };
    let [r] = &v[..] else { return Ok(None) };
    let a = diff(cx, r, &o.x)?;
    let a = simple(cx, &a)?;
    if a.contains(&o.x) { return Ok(None); }
    let b = ask(cx, "Simplify[rr - xx aa]", &[("rr", r), ("xx", &o.x), ("aa", &a)])?;
    Ok((!b.contains(&o.x)).then_some((a, b)))
}
fn lagrange(cx: &mut Cx, o: &Ode) -> R<Option<Found>> {
    let Some((a, b)) = lagrange_parts(cx, o)? else { return Ok(None) };
    let (x, p) = (&o.x, o.yy(1));
    if a == p {
        let line = ask(cx, "xx cc + bb", &[("xx", x), ("cc", &c1()), ("bb", &at(&b, &p, &c1()))])?;
        let db = diff(cx, &b, &p)?;
        let hull = roots(cx, &equal(Expr::call("Plus", vec![x.clone(), db.clone()]), Expr::from(0)), &p)?;
        let mut lost = vec![];
        for q in hull.iter().flatten().cloned().collect::<Vec<_>>() {
            let e = ask(cx, "Simplify[xx qq + bb]", &[("xx", x), ("qq", &q), ("bb", &at(&b, &p, &q))])?;
            if o.solves(cx, &e)? == Some(true) { lost.push(e); }
        }
        let mut notes = vec![say!("A Clairaut equation, {y} = {x} {y}' + g({y}'): every number put in for {y}' gives a straight line", y = o.y.to_string(), x = x)];
        let all = hull.as_ref().is_some_and(|h| h.len() == lost.len());
        let mut general = vec![Form::Is(line)];
        if hull.is_none() {
            notes.push("The curve that all these lines touch is a solution too, given here with the slope p. It is singular, no constant gives it".into());
            general.push(Form::By(ask(cx, "-(dd)", &[("dd", &db)])?, ask(cx, "Simplify[bb - pp dd]", &[("bb", &b), ("pp", &p), ("dd", &db)])?));
        }
        if !lost.is_empty() { notes.push(say!("The curve that all these lines touch is a solution too: {all}. It is singular, no constant gives it. Pieces of it can be joined to its tangents", all = listed(&lost, o))); }
        return Ok(Some(Found { kind: "Clairaut", notes, general, lost, all }));
    }
    // dx/dp = (a' x + b')/(p - a)
    let gap = ask(cx, "Simplify[pp - aa]", &[("pp", &p), ("aa", &a)])?;
    let u = ask(cx, "Simplify[Together[D[aa, pp]/(gg)]]", &[("aa", &a), ("pp", &p), ("gg", &gap)])?;
    let w = ask(cx, "Simplify[Together[D[bb, pp]/(gg)]]", &[("bb", &b), ("pp", &p), ("gg", &gap)])?;
    let Some(by) = linear(cx, &u, &w, &p, &c1())? else { return Ok(None) };
    let mut lost = vec![];
    for q in roots(cx, &equal(gap, Expr::from(0)), &p)?.unwrap_or_default() {
        if !real(cx, &q) { continue; }
        let e = ask(cx, "Simplify[xx aa + bb]", &[("xx", x), ("aa", &at(&a, &p, &q)), ("bb", &at(&b, &p, &q))])?;
        if o.solves(cx, &e)? == Some(true) { lost.push(e); }
    }
    let y_by = ask(cx, "Simplify[xx aa + bb]", &[("xx", &by), ("aa", &a), ("bb", &b)])?;
    // p out of x = X(p), if that is easy
    let mut general = vec![];
    if let Some(v) = isolate(cx, &by, &p, x)? {
        for q in v {
            let e = ask(cx, "Simplify[xx aa + bb]", &[("xx", x), ("aa", &at(&a, &p, &q)), ("bb", &at(&b, &p, &q))])?;
            if o.solves(cx, &e)? == Some(true) && e.to_string().len() < 160 { general.push(Form::Is(e)); }
        }
    }
    if general.is_empty() { general.push(Form::By(by, y_by)); }
    let mut notes = vec![say!("A Lagrange (d'Alembert) equation, {y} = {x} a(p) + b(p) with p = {y}'. Its derivative is a linear equation for {x} as a function of p", y = o.y.to_string(), x = x)];
    if !lost.is_empty() { notes.push(say!("Dividing by p - a(p) loses {all}", all = listed(&lost, o))); }
    Ok(Some(Found { kind: "Lagrange (d'Alembert)", notes, general, lost, all: false }))
}
/// (y')^2 and the like: each branch for itself.
fn branches(cx: &mut Cx, o: &Ode) -> R<Option<Found>> {
    let v = o.slopes(cx)?;
    if v.is_empty() || v.len() > 3 { return Ok(None); }
    let mut all = Found { kind: "not linear in y'", notes: vec![say!("Solved for {y}' first: {n} equations", y = o.y.to_string(), n = v.len())], general: vec![], lost: vec![], all: false };
    let real = v.iter().any(|f| !imaginary(f));
    for f in v {
        // Two of the three cube roots are complex
        if real && imaginary(&f) && !imaginary(&o.f) { continue; }
        let one = Ode { f: ask(cx, "pp - ff", &[("pp", &o.yy(1)), ("ff", &f)])?, eq: equal(Expr::sym("pp"), f.clone()), order: 1, y: o.y.clone(), x: o.x.clone(), at: vec![] };
        let lin = { let d = diff(cx, &f, &o.yy(0))?; let d2 = diff(cx, &d, &o.yy(0))?; is_zero(cx, &d2)?.then_some(d) };
        if let Some(d) = lin {
            let rest = simple(cx, &at(&f, &o.yy(0), &Expr::from(0)))?;
            let d = simple(cx, &d)?;
            let Some(e) = linear(cx, &d, &rest, &o.x, &c1())? else { return Ok(None) };
            all.general.push(Form::Is(e));
            continue;
        }
        let Some(r) = solve(cx, &one)? else { return Ok(None) };
        if r.kind == "separable" { all.notes.extend(r.notes.into_iter().skip(1)); }
        all.general.extend(r.general);
        for l in r.lost { if !all.lost.contains(&l) { all.lost.push(l); } }
    }
    Ok(Some(all))
}
