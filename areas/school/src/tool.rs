//! What the functions of this area share: asking the kernel, and the curve behind what was typed.
use quod_area::draw::num;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// The expression `text` with these for its names. Names of two small letters are used for that, `ff`, so none is a constant.
pub fn put(text: &str, with: &[(&str, &Expr)]) -> Expr {
    let e = quod_expr::parse(text).unwrap_or_else(|_| panic!("{text} cannot be read"));
    e.rebuild_with(&|t| t.as_sym().and_then(|s| with.iter().find(|w| w.0 == s.name())).map(|w| w.1.clone()), &mut |t| t)
}
pub fn ask(cx: &mut Cx, text: &str, with: &[(&str, &Expr)]) -> R<Expr> {
    cx.value(&put(text, with))
}
pub fn yes(cx: &mut Cx, text: &str, with: &[(&str, &Expr)]) -> bool {
    // The parts first: a statement about Simplify[...] is decided about what comes out
    match cx.value(&put(text, with)) { Ok(e) => e.is_sym("True") || !e.is_sym("False") && cx.decide(&e) == Some(true), Err(_) => false }
}
pub fn at(e: &Expr, x: &Expr, v: &Expr) -> Expr {
    e.subst_raw(x, v)
}
pub fn rules(v: Vec<(&str, Expr)>) -> Expr {
    Expr::list(v.into_iter().map(|(n, e)| Expr::call("Rule", vec![Expr::str(n), e])).collect())
}
/// A place in the plane as a page shows it: (3, 9).
pub fn spot(x: Expr, y: Expr) -> Expr {
    Expr::call("CurvePoint", vec![x, y])
}
/// About how large a number is; `None` for one with a letter in it, or that is no real number.
pub fn size(cx: &mut Cx, e: &Expr) -> R<Option<f64>> {
    if !e.variables().is_empty() {
        return Ok(None);
    }
    Ok(num(&ask(cx, "N[ee]", &[("ee", e)])?))
}
/// The letter that a formula is about: the one that was named, or else the only one there is, or x.
pub fn letter(f: &Expr, x: &Expr) -> Expr {
    if x.is_sym("Automatic") { only(f, "x") } else { x.clone() }
}
pub fn only(f: &Expr, x: &str) -> Expr {
    let x = &Expr::sym(x);
    match &f.variables()[..] { [one] if one != x && !one.is_sym("y") => one.clone(), _ => x.clone() }
}
/// The f of y = f(x), and its letter. An equation such as x^2 + y^2 = 25 is refused.
pub fn graph(cx: &mut Cx, f: &Expr, named: &Expr) -> R<(Expr, Expr)> {
    let f = side(f).unwrap_or(f.clone());
    if f.args_of("Equal").is_some() {
        return cx.refuse(No::Input, say!("This needs a curve that is written as y = ..., and {f} is not", f = f));
    }
    let x = letter(&f, named);
    if named.is_sym("Automatic") && f.contains(&Expr::sym("x")) && f.contains(&Expr::sym("y")) {
        return cx.refuse(No::Unsupported, say!("{f} has two variables, x and y, and this is about curves with one", f = f));
    }
    if named.is_sym("Automatic") && !f.contains(&x) && !f.variables().is_empty() {
        return cx.refuse(No::Input, say!("Which letter of {f} is the variable? Write it with x", f = f));
    }
    Ok((f, x))
}
/// x^2, from y == x^2, x^2 == y or f[x] == x^2.
pub fn side(e: &Expr) -> Option<Expr> {
    let [a, b] = e.args_of("Equal")? else { return None };
    let name = |a: &Expr, b: &Expr| a.is_sym("y") && !b.contains(a) || a.len() == 1 && a.head_name().is_some_and(|h| h.len() == 1) && a.args()[0].as_sym().is_some();
    if name(a, b) { Some(b.clone()) } else if name(b, a) { Some(a.clone()) } else { None }
}
/// Solutions of one equation as the kernel gives them: `x -> 2`, or with C[1] for any whole number.
pub fn roots(cx: &mut Cx, equation: &Expr, x: &Expr) -> R<Vec<Expr>> {
    let v = ask(cx, "Solve[ee, xx, Reals]", &[("ee", equation), ("xx", x)])?;
    let one = |s: &Expr| s.args().iter().find_map(|r| r.args_of("Rule").filter(|r| r[0] == *x)).map(|r| r[1].clone());
    match v.args().iter().map(one).collect::<Option<Vec<_>>>().filter(|_| v.is_list()) {
        Some(v) => Ok(v),
        None => cx.refuse(No::Unsupported, say!("The solutions of {e} could not be found exactly", e = equation)),
    }
}
/// The solutions from `lo` to `hi`, both ends included, the smallest first.
pub fn within(cx: &mut Cx, equation: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> R<Vec<Expr>> {
    let many = put("C[1]", &[]);
    let (Some(l), Some(h)) = (size(cx, lo)?, size(cx, hi)?) else { return cx.refuse(No::Input, "The two ends have to be numbers") };
    let mut out: Vec<(f64, Expr)> = vec![];
    for r in roots(cx, equation, x)? {
        let all = if r.contains(&many) {
            let (from, next) = (at(&r, &many, &Expr::from(0)), at(&r, &many, &Expr::from(1)));
            let (Some(a), Some(b)) = (size(cx, &from)?, size(cx, &next)?) else { return cx.refuse(No::Unsupported, "These solutions could not be counted out") };
            let ends = [(l - a) / (b - a), (h - a) / (b - a)];
            let (low, high) = (ends[0].min(ends[1]).floor() as i64, ends[0].max(ends[1]).ceil() as i64);
            if !(0..1000).contains(&(high - low)) {
                return cx.refuse(No::Unsupported, "There are too many solutions between these ends to list them");
            }
            (low..=high).map(|k| at(&r, &many, &Expr::from(k))).collect()
        } else {
            vec![r]
        };
        for e in all {
            let v = cx.value(&e)?;
            let Some(s) = size(cx, &v)? else { return cx.refuse(No::Unsupported, "A solution has no value that can be compared with the ends") };
            // Exactly, where the ends are met
            let inside = if (s - l).abs().min((s - h).abs()) > 1e-9 * (1.0 + l.abs() + h.abs()) { l < s && s < h } else { yes(cx, "ll <= vv && vv <= hh", &[("ll", lo), ("vv", &v), ("hh", hi)]) };
            if inside && !out.iter().any(|o| o.1 == v || (o.0 - s).abs() < 1e-12 * (1.0 + s.abs())) {
                out.push((s, v));
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(out.into_iter().map(|o| o.1).collect())
}
/// An angle in radians as a number of degrees: exact where it is a fraction, or else with six places.
pub fn in_degrees(cx: &mut Cx, e: &Expr) -> R<Expr> {
    let d = ask(cx, "180 ee/Pi", &[("ee", e)])?;
    if d.as_rat().is_some() {
        return Ok(d);
    }
    Ok(size(cx, &d)?.map_or(d, |s| Expr::real((s * 1e6).round() / 1e6)))
}
