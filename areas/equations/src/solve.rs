//! From an equation to what the page shows: the right method, the start values, the check, and where a solution ends.
use crate::first::{self, c1, Form, Found};
use crate::form::{open, Ode};
use crate::read::plain;
use crate::second;
use crate::tool::*;
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

/// The kernel first: linear equations come back from it proved. Otherwise the types of the textbook.
pub fn solve(cx: &mut Cx, a: &[Expr]) -> R<quod_area::Found> {
    let o = open(cx, &a[0])?;
    if o.order > 1 || first::types(cx, &o)?.list.iter().any(|t| matches!(*t, "linear" | "separable" | "direct integration")) || o.order == 0 {
        let q = o.dsolve(true);
        const NONE: &str = "No solution of this equation meets all of these conditions";
        // y(0) = 1 and y(0) = 2
        for (k, c) in o.at.iter().enumerate() {
            for d in &o.at[..k] { if c.0 == d.0 && c.1 == d.1 && zero(cx, &minus(&c.2, &d.2))? == Some(false) { return cx.refuse(No::Undefined, NONE); } }
        }
        // Values at two places may have no solution, and an empty list is no sentence
        if o.at.iter().any(|c| c.1 != o.at[0].1) && cx.quietly(&q, 40_000_000)?.is_some_and(|v| v.is_list() && v.is_empty()) {
            return cx.refuse(No::Undefined, NONE);
        }
        // A usual right side needs no trial, which would take half of the time there is
        let usual = o.order > 1 && constant(cx, &o)? && { let r = (0..=o.order).fold(o.f.clone(), |f, k| at(&f, &o.yy(k), &Expr::from(0))); gentle(&r, &o.x) };
        if usual { return Ok(quod_area::Found::Again(q)); }
        if let Some(v) = kernel(cx, &o, true)? {
            let mut sound = true;
            for e in &v { sound &= imaginary(&o.f) || !unreal(cx, e)?; if o.order == 1 { sound &= gap(cx, &o, e)?.is_none(); } }
            // y' = x/y has no slope at (0, 0): then it is told what goes through
            sound &= stuck(cx, &o).is_ok();
            if sound { return Ok(quod_area::Found::Again(q)); }
        }
    }
    // Put back into the equation there, but by the same kernel: no proof of the checker
    Ok(match by_type(cx, a)? { quod_area::Out::Done(v) => quod_area::Found::Answer(v, Basis::Sampled), _ => quod_area::Found::Nothing })
}
/// Linear with numbers before y and its derivatives?
fn constant(cx: &mut Cx, o: &Ode) -> R<bool> {
    if !is_linear(cx, o)? { return Ok(false); }
    for k in 0..=o.order { let d = slope(cx, &o.f, &o.yy(k))?; let d = plainly(cx, &d)?; if !free(&d).is_empty() { return Ok(false); } }
    Ok(true)
}
/// Sums and products of powers, E^(a x), Sin and Cos of a x: what the textbook has on the right side.
fn gentle(e: &Expr, x: &Expr) -> bool {
    let straight = |e: &Expr| match e.args_of("Times") { Some(t) => t.iter().all(|t| t == x || t.as_rat().is_some()), None => e == x };
    if !e.contains(x) { return free(e).is_empty(); }
    if e == x { return true; }
    let a = e.args();
    match e.head_name() {
        Some("Plus" | "Times") => a.iter().all(|t| gentle(t, x)),
        Some("Power") => a[0].is_sym("E") && straight(&a[1]) || a[0] == *x && a[1].as_i64().is_some_and(|n| n > 0),
        Some("Sin" | "Cos") => straight(&a[0]),
        _ => false,
    }
}
/// What the kernel's DSolve says, as right sides.
pub fn kernel(cx: &mut Cx, o: &Ode, with: bool) -> R<Option<Vec<Expr>>> {
    let Some(v) = dsolve(cx, &o.dsolve(with))? else { return Ok(None) };
    let v: Option<Vec<Expr>> = v.args().iter().map(|s| s.args().first()?.args_of("Rule").map(|r| r[1].clone())).collect();
    Ok(v.filter(|v| !v.is_empty()))
}
pub fn by_type(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    let r = match o.order { 1 => first::solve(cx, &o)?, 2..=4 => second::solve(cx, &o)?, _ => None };
    let Some(r) = r else {
        // It may still be one that the kernel solves
        if let Some(v) = kernel(cx, &o, true)? { return done(list(v.into_iter().map(|e| o.is(e)).collect())); }
        stuck(cx, &o)?;
        // Log[x] with a start at x = -1 has to be turned round first
        if !o.at.is_empty() && is_linear(cx, &o)? {
            if let Some(v) = kernel(cx, &o, false)? { return present(cx, &o, Found { kind: "linear", notes: vec![], general: v.into_iter().map(Form::Is).collect(), lost: vec![], all: true }); }
        }
        let near = if o.at.len() == o.order && o.at.iter().all(|c| c.1 == o.at[0].1) { "Ask for its value at a place, such as the value at 2, or for its graph: both work without a formula" } else { "With start values its graph and its values can be worked out without a formula" };
        return cx.refuse(No::Unsupported, say!("No method here finds a formula for the solutions of {eq}. Many equations have none. {near}", eq = crate::read::said(&a[0]), near));
    };
    present(cx, &o, r)
}
/// A start where the equation itself has no slope: y' = 1/x at x = 0.
fn stuck(cx: &mut Cx, o: &Ode) -> R<()> {
    let ([(0, x0, y0)], 1) = (&o.at[..], o.order) else { return Ok(()) };
    let typed = o.f.any(&mut |t| t.args_of("Power").is_some_and(|v| v[1].as_rat().is_some_and(|n| !n.is_int())));
    for f in o.slopes(cx)? {
        let g = at(&at(&f, &o.x, x0), &o.yy(0), y0);
        let mut roots = vec![];
        g.any(&mut |t| { if let Some([u, n]) = t.args_of("Power") { if n.as_rat().is_some_and(|n| !n.is_int()) { roots.push(u.clone()); } } false });
        for u in roots { if value_of(cx, &u).is_some_and(|v| v < 0.0) { return cx.refuse(No::Undefined, say!("At {x} = {x0}, {y} = {y0} the equation has a root of a negative number, so no real solution goes through this place{more}", x = o.x, x0 = x0, y = o.y, y0 = y0, more = if typed { ". Where a third root of -1 is meant to be -1, write it with Abs or with whole powers" } else { "" })); } }
        if free(&g).is_empty() && value_of(cx, &g).is_none() { return cx.refuse(No::Undefined, say!("At {x} = {x0}, {y} = {y0} the equation gives no slope, so this start fixes no solution. Choose another one", x = o.x, x0 = x0, y = o.y, y0 = y0)); }
    }
    Ok(())
}
/// A formula with logarithms of negative numbers only, turned round if that solves the equation as well.
fn mended(cx: &mut Cx, o: &Ode, e: &Expr) -> R<Option<Expr>> {
    if imaginary(&o.f) || !unreal(cx, e)? { return Ok(Some(e.clone())); }
    let mut wrong: Vec<Expr> = vec![];
    e.any(&mut |t| { if let Some([u]) = t.args_of("Log") { wrong.push(u.clone()); } false });
    let mut below = vec![];
    for u in wrong { if unreal(cx, &Expr::call("Log", vec![u.clone()]))? { below.push(u); } }
    if below.is_empty() { return Ok(None); }
    let f = turned(e, &mut |u| below.contains(u));
    Ok((!unreal(cx, &f)? && o.solves(cx, &f)? == Some(true)).then_some(f))
}
/// Is the curve G = C one of solutions? Its slope is -Gx/Gy.
fn follows(cx: &mut Cx, o: &Ode, g: &Expr) -> R<Option<bool>> {
    if o.order != 1 { return Ok(None); }
    if let Some((m, n)) = o.parts(cx)? {
        // M dx + N dy = 0 and the change of G are in proportion
        let r = put("mm dd - nn cc", &[("mm", &m), ("nn", &n), ("cc", &slope(cx, g, &o.x)?), ("dd", &slope(cx, g, &o.yy(0))?)]);
        return zero(cx, &r);
    }
    let slope = ask(cx, "Simplify[-D[gg, xx]/D[gg, yy]]", &[("gg", g), ("xx", &o.x), ("yy", &o.yy(0))])?;
    let r = at(&o.f, &o.yy(1), &slope);
    zero(cx, &r)
}
fn runs(cx: &mut Cx, o: &Ode, x: &Expr, y: &Expr) -> R<Option<bool>> {
    let p = o.yy(1);
    let r = at(&at(&o.f, &o.yy(0), y), &o.x, x);
    let s = ask(cx, "D[aa, pp] - pp D[bb, pp]", &[("aa", y), ("bb", x), ("pp", &p)])?;
    Ok(match (zero(cx, &r)?, zero(cx, &s)?) { (Some(a), Some(b)) => Some(a && b), _ => None })
}
const TRIED: &str = "Put back into the equation the solution fits at several places as far as a computer can count; it was not shown by algebra";
fn present(cx: &mut Cx, o: &Ode, r: Found) -> R {
    let Found { kind, notes, general, lost, all } = r;
    cx.step("ODEKind", o.eq.clone(), Expr::str(kind));
    for n in notes { cx.note(n); }
    let (mut good, mut sure, mut complex) = (vec![], true, 0);
    let mut lost = lost;
    for g in general {
        let g = match g {
            Form::Is(e) => match mended(cx, o, &e)? {
                Some(e) => Form::Is(e),
                None => {
                    // C E^(I x) is real for C = 0 alone
                    complex += 1;
                    let mut e0 = Some(e);
                    for k in 1..=o.order { e0 = match e0 { Some(e) => found(cx, "ee", &[("ee", &at(&e, &constant_of(k), &Expr::from(0)))])?, None => None }; }
                    if let Some(e0) = e0 { if !unreal(cx, &e0)? && !lost.contains(&e0) { lost.push(e0); } }
                    continue;
                }
            },
            // One of three cube roots is real
            Form::Curve(e) if imaginary(&e) && !imaginary(&o.f) => { complex += 1; continue; }
            g => g,
        };
        let ok = match &g { Form::Is(e) => o.solves(cx, e)?, Form::Curve(e) => follows(cx, o, e)?, Form::By(x, y) => runs(cx, o, x, y)? };
        // Sin[x + C] for y' = Sqrt[1 - y^2]: right wherever it rises
        if ok == Some(false) && !match &g { Form::Is(e) => partly(cx, o, e)?, _ => false } { continue; }
        sure &= ok == Some(true);
        good.push(g);
    }
    let mut extra = vec![];
    for l in lost {
        let l = plainly(cx, &l)?;
        if has_head(&l, "DirectedInfinity") || l.any(&mut |t| t.is_sym("Infinity")) { continue; }
        if !imaginary(&o.f) && unreal(cx, &l)? { complex += 1; continue; }
        if o.solves(cx, &l)? != Some(true) { continue; }
        // C = 0 may give it back
        let mut back = false;
        for g in &good {
            if let Form::Is(e) = g {
                let e0 = attempt(cx, "ee", &[("ee", &at(e, &c1(), &Expr::from(0)))])?;
                if let Some(e0) = e0 { let d = Expr::call("Plus", vec![e0, Expr::call("Times", vec![Expr::from(-1), l.clone()])]); back |= zero(cx, &d)? == Some(true); }
            }
        }
        if back { cx.note(say!("C[1] = 0 gives {y} = {l} back", y = o.y.to_string(), l = l)); } else { extra.push(l); }
    }
    if good.is_empty() && extra.is_empty() && complex > 0 {
        return cx.refuse(No::Undefined, "The solutions that the method finds are not real: no real function was found that solves this equation");
    }
    if complex > 0 { cx.note("Forms that gave no real number at any place that was tried are left out"); }
    if good.is_empty() && extra.is_empty() {
        return cx.refuse(No::Unsupported, say!("The method for the type {kind} did not lead to a formula that fits the equation", kind));
    }
    if !sure { cx.rests_on(Basis::Sampled); cx.note(TRIED); }
    for g in &good {
        let Form::Is(e) = g else { continue };
        if o.at.is_empty() { pieces(cx, o, e)?; }
    }
    if !o.at.is_empty() { return start(cx, o, good, extra); }
    for g in &good {
        let Form::Is(e) = g else { continue };
        // Log[u] ends where u is 0; on the other side Log[-u] has the same slope
        let mut logs = vec![];
        e.any(&mut |t| { if let (Some("Log"), [u]) = (t.head_name(), t.args()) { if u.contains(&o.x) { logs.push(u.clone()); } } false });
        logs.retain(|u| !matches!(u.head_name(), Some("Abs")));
        if logs.is_empty() { continue; }
        let Some(other) = attempt(cx, "ee", &[("ee", &turned(e, &mut |u| logs.contains(u)))])? else { continue };
        let r = o.residual(cx, &other)?;
        if scan(cx, &r)?.is_some_and(|s| s.real > 0 && s.off.is_empty()) {
            cx.note(say!("Where the logarithm has a negative number in it, the solution goes on as {other}", other = plain(&other)));
        }
    }
    let curves = good.iter().any(|g| matches!(g, Form::Curve(_)));
    let mut out: Vec<Expr> = vec![];
    for g in &good {
        out.push(match g {
            Form::Is(e) if curves => equal(o.call(), e.clone()),
            Form::Is(e) => o.is(e.clone()),
            Form::Curve(g) => equal(at(g, &o.yy(0), &o.call()), c1()),
            Form::By(x, y) => { let p = sym("p"); let put = |e: &Expr| at(e, &o.yy(1), &p); list(vec![Expr::call("Rule", vec![o.x.clone(), put(x)]), Expr::call("Rule", vec![o.call(), put(y)])]) }
        });
    }
    if good.iter().any(|g| matches!(g, Form::By(..))) { cx.note(say!("The curves run with the parameter p, which is the slope {y}'", y = o.y.to_string())); }
    if curves { cx.note(say!("The solutions are the curves on which the left side stays constant. Solving for {y} is not possible or gives something longer", y = o.y.to_string())); }
    for l in &extra { out.push(if curves { equal(o.call(), l.clone()) } else { o.is(l.clone()) }); }
    if all && sure {
        cx.note("These are all solutions, each as far as it reaches without a break");
    } else {
        cx.note("Each of these is a solution. That there are no others was not shown");
        cx.incomplete();
    }
    done(list(out))
}
/// A place where the formula does not solve the equation. Simplifying takes the positive root, so ask numbers on both sides.
fn gap(cx: &mut Cx, o: &Ode, e: &Expr) -> R<Option<String>> {
    let r = o.residual(cx, e)?;
    Ok(scan(cx, &r)?.filter(|s| s.off.len() > 2).and_then(|s| s.off.into_iter().next()).map(|p| p.iter().map(|(v, x)| format!("{v} = {x}")).collect::<Vec<_>>().join(", ")))
}
/// Does it solve the equation in a good part of the plane, though not everywhere?
fn partly(cx: &mut Cx, o: &Ode, e: &Expr) -> R<bool> {
    let r = o.residual(cx, e)?;
    Ok(scan(cx, &r)?.is_some_and(|s| s.near.1 >= 6 && 4 * s.near.1 >= s.near.0))
}
/// Does it solve the equation to the right or to the left of the start? `None` when no number says so.
fn beside(cx: &mut Cx, o: &Ode, e: &Expr) -> R<Option<bool>> {
    let r = o.residual(cx, e)?;
    let mut seen = false;
    // N gives no number for a difference that it cannot tell from 0; doubles do
    let (Some(x0), Ok(p)) = (value_of(cx, &o.at[0].1), cx.compile(std::slice::from_ref(&r), std::slice::from_ref(&o.x))) else { return Ok(None) };
    for side in [0.01, -0.01] {
        let v: Vec<f64> = [1.0, 7.0, 13.0].iter().filter_map(|k| p.run(&[x0 + side * k])).map(|v| v[0]).filter(|v| v.is_finite()).collect();
        if v.len() == 3 { seen = true; if v.iter().all(|v| v.abs() < 1e-9) { return Ok(Some(true)); } }
    }
    Ok(seen.then_some(false))
}
fn pieces(cx: &mut Cx, o: &Ode, e: &Expr) -> R<()> {
    if let Some(place) = gap(cx, o, e)? {
        cx.note(say!("Not every piece of {e} solves the equation: with {place} it does not. A root that was squared on the way must not be negative", e = plain(e), place));
    }
    Ok(())
}
fn constant_of(k: usize) -> Expr {
    Expr::call("C", vec![Expr::from(k as i64)])
}
/// The constants that fit: one equation with one unknown after the other, and only when there is none, all at once.
fn constants(cx: &mut Cx, eqs: &[Expr], names: &[Expr]) -> R<Vec<Vec<(Expr, Expr)>>> {
    let has = |e: &Expr| names.iter().filter(|n| e.contains(n)).cloned().collect::<Vec<_>>();
    let mut left = vec![];
    for q in eqs {
        let q = q.clone();
        if has(&q).is_empty() {
            let [a, b] = q.args() else { continue };
            if zero(cx, &minus(a, b))? != Some(true) { return Ok(vec![]); }
        } else { left.push(q); }
    }
    if left.is_empty() { return Ok(vec![vec![]]); }
    let Some(k) = left.iter().position(|q| has(q).len() == 1) else {
        let v = found(cx, "Solve[ee, vv]", &[("ee", &list(left)), ("vv", &list(names.to_vec()))])?;
        return Ok(v.filter(|v| v.is_list()).map(|v| v.args().iter().map(|s| s.args().iter().filter_map(|r| r.args_of("Rule").map(|r| (r[0].clone(), r[1].clone()))).collect()).collect()).unwrap_or_default());
    };
    let q = left.remove(k);
    let n = has(&q).remove(0);
    let mut out = vec![];
    for r in roots(cx, &q, &n)?.unwrap_or_default() {
        // One root for each whole number: two of them, and what is the same function again is dropped later
        let whole: Vec<Expr> = free(&r).into_iter().filter(|c| c.head_name() == Some("C")).collect();
        let each: Vec<Expr> = if whole.is_empty() { vec![r] } else { (0..2).map(|k| whole.iter().fold(r.clone(), |r, c| at(&r, c, &Expr::from(k)))).collect() };
        for r in each {
            let rest: Vec<Expr> = left.iter().map(|q| at(q, &n, &r)).collect();
            for mut s in constants(cx, &rest, names)? { s.insert(0, (n.clone(), r.clone())); out.push(s); }
        }
    }
    Ok(out)
}
/// The conditions with `e` put in, or nothing where it has no value.
fn conditions(cx: &mut Cx, o: &Ode, e: &Expr) -> R<Option<Vec<Expr>>> {
    let mut eqs = vec![];
    for (n, a, b) in &o.at {
        let mut d = e.clone();
        for _ in 0..*n { d = diff(cx, &d, &o.x)?; }
        let Some(v) = found(cx, "Simplify[dd]", &[("dd", &at(&d, &o.x, a))])? else { return Ok(None) };
        eqs.push(equal(v, b.clone()));
    }
    Ok(Some(eqs))
}
/// |u| and what else stands for two branches that meet at the start: u and -u.
fn both_branches(e: &Expr, x: &Expr) -> Vec<Expr> {
    let mut inside = None;
    e.any(&mut |t| { if let Some([u]) = t.args_of("Abs") { if u.contains(x) { inside = Some((t.clone(), u.clone())); } } false });
    match inside { Some((t, u)) => vec![at(e, &t, &u), at(e, &t, &Expr::call("Times", vec![Expr::from(-1), u.clone()]))], None => vec![e.clone()] }
}
/// The solutions of one form that go through the start. The second value: constants had to be 0 for a value there at all.
fn through(cx: &mut Cx, o: &Ode, e: &Expr) -> R<(Vec<Expr>, bool)> {
    let need = o.order;
    let names: Vec<Expr> = (1..=need).map(|k| sym(&format!("kk{k}"))).collect();
    let e = names.iter().enumerate().fold(e.clone(), |e, (k, n)| at(&e, &constant_of(k + 1), n));
    let mut ways: Vec<usize> = (0..1 << need).collect();
    ways.sort_by_key(|m| m.count_ones());
    let mut out: Vec<Expr> = vec![];
    for m in ways {
        let e = names.iter().enumerate().filter(|(k, _)| m >> k & 1 == 1).fold(e.clone(), |e, (_, n)| at(&e, n, &Expr::from(0)));
        let Some(e) = found(cx, "ee", &[("ee", &e)])? else { continue };
        // Log[x] with a start at x = -1 is Log[-x], and with a constant in it either may be meant
        let (a, mut turns) = (&o.at[0].1, vec![e.clone()]);
        let mut below = vec![];
        e.any(&mut |t| { let u = match (t.head_name(), t.args()) { (Some("Log"), [u]) => u, (Some("Power"), [u, n]) if n.as_rat().is_some_and(|n| !n.is_int()) => u, _ => return false }; if u.contains(&o.x) { below.push(u.clone()); } false });
        let mut negative = vec![];
        for u in &below { if value_of(cx, &at(u, &o.x, a)).is_some_and(|v| v < 0.0) { negative.push(u.clone()); } }
        if !negative.is_empty() { turns = vec![turned(&e, &mut |u| negative.contains(u))]; }
        if below.iter().any(|u| names.iter().any(|n| u.contains(n))) { turns.push(turned(&e, &mut |u| names.iter().any(|n| u.contains(n)))); }
        let mut any = false;
        for e in turns {
            let Some(eqs) = conditions(cx, o, &e)? else { continue };
            any = true;
            for s in constants(cx, &eqs, &names)? {
                let e = s.iter().fold(e.clone(), |e, (n, v)| at(&e, n, v));
                let e = names.iter().enumerate().fold(e, |e, (k, n)| at(&e, n, &constant_of(k + 1)));
                let e = simple(cx, &e)?;
                for e in both_branches(&e, &o.x) {
                    let real = imaginary(&o.f) || !unreal(cx, &e)?;
                    // a root may have chosen the other branch
                    let Some(eqs) = conditions(cx, o, &e)? else { continue };
                    let mut fits = real && match (o.solves(cx, &e)?, beside(cx, o, &e)?) { (Some(true), b) => b != Some(false), (_, b) => b == Some(true) && partly(cx, o, &e)? };
                    for q in &eqs { fits = fits && value_of(cx, &minus(&q.args()[0], &q.args()[1])).is_none_or(|v| v.abs() < 1e-9); }
                    if !fits { continue; }
                    let mut new = true;
                    for f in &out { new = new && !alike(cx, f, &e)?; }
                    if new { out.push(e); }
                }
            }
        }
        if any || !out.is_empty() { return Ok((out, m > 0)); }
    }
    Ok((out, false))
}
/// Those that go through the given place.
fn start(cx: &mut Cx, o: &Ode, good: Vec<Form>, extra: Vec<Expr>) -> R {
    let need = o.order;
    if o.at.len() > need { return cx.refuse(No::Input, say!("An equation of order {n} takes {many}, and there are more", n = need, many = if need == 1 { "one start value".to_string() } else { format!("{need} start values") })); }
    if o.at.len() < need { cx.note(say!("With fewer than {n} start values a constant stays open", n = need)); }
    if o.at.iter().any(|c| c.0 >= need) { return cx.refuse(No::Input, "The start values are for the function and its derivatives below the highest one"); }
    let mut out: Vec<Expr> = vec![];
    let mut whole = vec![];
    for g in &good {
        match g {
            Form::Is(e) => {
                let (v, forced) = through(cx, o, e)?;
                if forced && !v.is_empty() { cx.note(say!("With another constant the formula {e} has no value at this start", e = plain(e))); }
                for e in v { let mut new = true; for f in &out { new = new && !alike(cx, f, &e)?; } if new { out.push(e); } }
            }
            Form::Curve(c) if need == 1 => {
                let (_, a, b) = &o.at[0];
                if let Some(v) = found(cx, "Simplify[ee]", &[("ee", &at(&at(c, &o.x, a), &o.yy(0), b))])? { whole.push(equal(at(c, &o.yy(0), &o.call()), v)); }
            }
            _ => {}
        }
    }
    // Does one of them rest for a while, and then leave?
    let mut rest = false;
    for l in extra {
        let mut fits = true;
        for (n, a, b) in &o.at {
            let mut d = l.clone();
            for _ in 0..*n { d = diff(cx, &d, &o.x)?; }
            let e = Expr::call("Plus", vec![at(&d, &o.x, a), Expr::call("Times", vec![Expr::from(-1), b.clone()])]);
            fits &= zero(cx, &e)? == Some(true);
        }
        let mut new = true;
        for f in &out { new = new && !alike(cx, f, &l)?; }
        if fits && new { rest = !out.is_empty() && !l.contains(&o.x) && !o.f.contains(&o.x); out.push(l); whole.clear(); }
    }
    if out.is_empty() && whole.is_empty() {
        stuck(cx, o)?;
        return cx.refuse(No::Undefined, "The equation has solutions, but none of the forms found here goes through this place");
    }
    for e in &out { pieces(cx, o, e)?; }
    if out.len() > 1 { cx.note("More than one solution goes through this place: the start value does not decide"); }
    if rest { cx.note("One of them is constant. A solution can also follow it for any time and only then leave it, so there are more than these"); }
    if let ([e], true) = (&out[..], need == 1) { ends(cx, o, e)?; }
    let mut v: Vec<Expr> = out.iter().map(|e| o.is(e.clone())).collect();
    v.extend(whole);
    done(list(v))
}

// ---------- where a solution ends ----------
/// What must not become 0 or fall below it: denominators, what stands under roots and logarithms, Cos for Tan.
fn dangers(cx: &mut Cx, e: &Expr, x: &Expr) -> Vec<Expr> {
    let mut v: Vec<Expr> = vec![];
    let _ = &cx;
    e.any(&mut |t| {
        if let Some([b, n]) = t.args_of("Power") {
            if b.contains(x) && n.as_rat().is_some_and(|n| n.is_neg() || !n.is_int()) { v.push(b.clone()); }
        }
        match (t.head_name(), t.args()) {
            (Some("Log"), [b]) if b.contains(x) => v.push(b.clone()),
            (Some("Tan" | "Sec"), [b]) if b.contains(x) => v.push(Expr::call("Cos", vec![b.clone()])),
            (Some("Cot" | "Csc"), [b]) if b.contains(x) => v.push(Expr::call("Sin", vec![b.clone()])),
            _ => {}
        }
        false
    });
    v
}
/// The interval around the start in which the formula has no break. `None` where a zero could not be found exactly.
pub fn life(cx: &mut Cx, e: &Expr, x: &Expr, x0: &Expr) -> R<Option<(Option<Expr>, Option<Expr>)>> {
    let Some(at0) = value_of(cx, x0) else { return Ok(None) };
    let (mut left, mut right): (Option<(f64, Expr)>, Option<(f64, Expr)>) = (None, None);
    for d in dangers(cx, e, x) {
        let Some(v) = found(cx, "Solve[dd == 0, xx, Reals]", &[("dd", &d), ("xx", x)])? else { return Ok(None) };
        if !v.is_list() { return Ok(None); }
        for s in v.args() {
            let Some(r) = s.args().first().and_then(|r| r.args_of("Rule")).map(|r| r[1].clone()) else { return Ok(None) };
            let c = c1();
            let near: Vec<Expr> = if r.contains(&c) {
                // one solution for each whole number: the ones next to the start
                let (Some(a), Some(b)) = (value_of(cx, &at(&r, &c, &Expr::from(0))), value_of(cx, &at(&r, &c, &Expr::from(1)))) else { return Ok(None) };
                let k = ((at0 - a) / (b - a)).floor();
                (-1..3).map(|j| at(&r, &c, &Expr::from(k as i64 + j))).collect()
            } else { vec![r] };
            for p in near {
                let Some(q) = value_of(cx, &p) else { return Ok(None) };
                let p = simple(cx, &p)?;
                if (q - at0).abs() < 1e-12 { return Ok(None); }
                if q < at0 && left.as_ref().is_none_or(|l| l.0 < q) { left = Some((q, p)); } else if q > at0 && right.as_ref().is_none_or(|l| l.0 > q) { right = Some((q, p)); }
            }
        }
    }
    Ok(Some((left.map(|l| l.1), right.map(|r| r.1))))
}
fn ends(cx: &mut Cx, o: &Ode, e: &Expr) -> R<()> {
    let x = o.x.to_string();
    match life(cx, e, &o.x, &o.at[0].1)? {
        Some((None, None)) | None => {}
        Some((Some(a), None)) => cx.note(say!("The solution through this place lives for {x} > {a} and ends there", x, a)),
        Some((None, Some(b))) => cx.note(say!("The solution through this place lives for {x} < {b} and ends there", x, b)),
        Some((Some(a), Some(b))) => cx.note(say!("The solution through this place lives between {x} = {a} and {x} = {b}", x, a, b)),
    }
    Ok(())
}
pub fn interval(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    if o.order != 1 || o.at.len() != 1 { return cx.refuse(No::Input, "This needs an equation of the first order with one start value, such as y' = y^2, y(0) = 1"); }
    let mut e = kernel(cx, &o, true)?;
    if e.is_none() {
        if let Some(v) = attempt(cx, "ODEByType[qq]", &[("qq", &a[0])])? { e = v.args().iter().map(|s| s.args().first()?.args_of("Rule").map(|r| r[1].clone())).collect(); }
    }
    let Some([e]) = e.as_deref() else { return cx.refuse(No::Unsupported, "Without a formula for one single solution its interval is not worked out here. The graph shows where it ends") };
    let Some((l, r)) = life(cx, e, &o.x, &o.at[0].1)? else { return cx.refuse(No::Unsupported, say!("The places where {e} breaks could not be found exactly", e)) };
    cx.note(say!("The solution is {y} = {e}. Outside of the interval the formula may have values again, but no solution gets there", y = o.y.to_string(), e = plain(e)));
    let (l, r) = (l.unwrap_or_else(|| put("-Infinity", &[])), r.unwrap_or_else(|| put("Infinity", &[])));
    done(cx.value(&Expr::call("Interval", vec![list(vec![l, r])]))?)
}

// ---------- what it is ----------
pub fn kinds(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    let mut v = vec![rule("order", Expr::from(o.order as i64))];
    let t = if o.order == 1 { first::types(cx, &o)?.list } else { second::types(cx, &o)? };
    let straight = is_linear(cx, &o)?;
    v.push(rule("linear", Expr::str(if straight { "yes" } else { "no" })));
    if straight {
        let rest = (0..=o.order).fold(o.f.clone(), |f, k| at(&f, &o.yy(k), &Expr::from(0)));
        v.push(rule("right side", Expr::str(if is_zero(cx, &rest)? { "0 (homogeneous)" } else { "not 0 (inhomogeneous)" })));
    }
    let names: Vec<Expr> = t.iter().filter(|t| **t != "linear").map(|t| Expr::str(*t)).collect();
    if !names.is_empty() { v.push(rule("types", if names.len() == 1 { names[0].clone() } else { list(names) })); } else if !straight { cx.note("None of the types of the textbook that are looked for here fits"); }
    done(list(v))
}
pub fn is_kind(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    let name = a[1].as_str().unwrap_or("").to_string();
    let straight = is_linear(cx, &o)?;
    let t = if o.order == 1 { first::types(cx, &o)?.list } else { second::types(cx, &o)? };
    let yes = match name.as_str() {
        "linear" => straight,
        "nonlinear" => !straight,
        // two meanings of one word
        "homogeneous" if straight => {
            cx.note(say!("For a linear equation it means: no term without {y}. For the first order the word also means that the slope depends on {y}/{x} only", y = o.y, x = o.x));
            let rest = (0..=o.order).fold(o.f.clone(), |f, k| at(&f, &o.yy(k), &Expr::from(0)));
            vanishes(cx, &rest)
        }
        "separable" | "exact" if o.order != 1 => return cx.refuse(No::Input, "The word is used for equations of the first order"),
        "separable" | "exact" | "homogeneous" | "autonomous" | "Bernoulli" => {
            if name == "Bernoulli" && straight { cx.note("Every linear equation can be called a Bernoulli equation with n = 0 or n = 1. Here only the others are"); }
            t.contains(&name.as_str()) || name == "separable" && t.contains(&"direct integration") || name == "autonomous" && !o.f.contains(&o.x)
        }
        _ => return cx.refuse(No::Input, "The types are separable, linear, nonlinear, exact, homogeneous, autonomous and Bernoulli"),
    };
    if name == "separable" && yes { cx.note("The right side is a product of something in one letter and something in the other"); }
    done(sym(if yes { "True" } else { "False" }))
}
pub fn is_linear(cx: &mut Cx, o: &Ode) -> R<bool> {
    let all: Vec<Expr> = (0..=o.order).map(|k| o.yy(k)).collect();
    for y in &all {
        let d = slope(cx, &o.f, y)?;
        for z in &all { if moves(cx, &d, z)? { return Ok(false); } }
    }
    Ok(true)
}
pub fn characteristic(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    if !is_linear(cx, &o)? { return cx.refuse(No::Input, "Only linear equations have a characteristic equation"); }
    let r = sym("r");
    let mut p = vec![];
    for k in 0..=o.order {
        let c = diff(cx, &o.f, &o.yy(k))?;
        let c = simple(cx, &c)?;
        if c.contains(&o.x) { return cx.refuse(No::Input, "The coefficients have to be numbers. For Euler's equation x^2 y'' + b x y' + c y = 0 ask for the solution"); }
        p.push(if k == 0 { c } else { Expr::call("Times", vec![c, Expr::call("Power", vec![r.clone(), Expr::from(k as i64)])]) });
    }
    let p = cx.value(&Expr::call("Plus", p))?;
    let q = equal(p, Expr::from(0));
    let mut v = vec![rule("characteristic equation", q.clone())];
    if let Some(z) = roots(cx, &q, &r)? { v.push(rule("roots", list(z))); }
    cx.note("With E^(r x) put in for the function, this is what has to be 0");
    done(list(v))
}
pub fn factor(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    if o.order != 1 { return cx.refuse(No::Input, "An integrating factor is for an equation of the first order"); }
    let t = first::types(cx, &o)?;
    if t.list.contains(&"linear") {
        if let Some(f) = &t.slope {
            let p = diff(cx, f, &o.yy(0))?;
            if let Some(i) = integral(cx, &p, &o.x)? {
                let m = ask(cx, "Simplify[Exp[-(ii)]]", &[("ii", &i)])?;
                cx.note(say!("Written as {y}' + p {y} = q, the factor is E^(integral of p); then the left side is the derivative of {y} times the factor", y = o.y.to_string()));
                return done(m);
            }
        }
    }
    if t.list.contains(&"exact") { cx.note("It is exact already, so the factor is 1"); return done(Expr::from(1)); }
    match t.factor {
        Some(m) => { cx.note("Multiplied with it, the equation becomes exact"); done(m) }
        None => cx.refuse(No::Unsupported, "No factor that depends on one of the two letters alone makes this equation exact"),
    }
}
pub fn check(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[1])?;
    let s = match a[0].args_of("Equal") { Some([l, r]) if *l == o.y || *l == o.call() => r.clone(), Some(_) => return cx.refuse(No::Input, "Write the function as y = ..."), None => a[0].clone() };
    let raw = o.residual(cx, &s)?;
    let r = simple(cx, &raw)?;
    let ok = zero(cx, &r)?;
    let mut right = true;
    for (n, x0, y0) in &o.at {
        let mut d = s.clone();
        for _ in 0..*n { d = diff(cx, &d, &o.x)?; }
        let e = Expr::call("Plus", vec![at(&d, &o.x, x0), Expr::call("Times", vec![Expr::from(-1), y0.clone()])]);
        right &= zero(cx, &e)? == Some(true);
    }
    match ok {
        Some(true) if right => {
            // The rules of Simplify take x > 0 in a root for granted; numbers on both sides show where that goes wrong
            match scan(cx, &raw)?.and_then(|s| s.off.into_iter().next()) {
                Some(p) => cx.note(say!("Both sides are the same in one part of the plane only: not with {place}", place = p.iter().map(|(v, x)| format!("{v} = {x}")).collect::<Vec<_>>().join(", "))),
                None => cx.note("Put into the equation, both sides are the same"),
            }
            done(sym("True"))
        }
        Some(true) => { cx.note("It fits the equation, but not the start values"); done(sym("False")) }
        Some(false) => { cx.note(say!("Put into the equation, the left side minus the right side is {r}, and not 0", r)); done(sym("False")) }
        // y = x^2/4 for y' = Sqrt[y]: right for x > 0 alone, so neither yes nor no
        None if scan(cx, &raw)?.is_some_and(|s| !s.off.is_empty() && s.off.len() < s.real) => {
            let p = scan(cx, &raw)?.and_then(|s| s.off.into_iter().next()).unwrap_or_default();
            cx.refuse(No::Undefined, say!("In one part only: with {place} the two sides differ, elsewhere they are the same. A root or an absolute value has the other sign there", place = p.iter().map(|(v, x)| format!("{v} = {x}")).collect::<Vec<_>>().join(", ")))
        }
        None => cx.refuse(No::Unsupported, say!("Whether {r} is 0 everywhere could not be decided", r)),
    }
}
/// The constant solutions, and what their neighbours do.
pub fn equilibria(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    let v = o.slopes(cx)?;
    let ([f], 1) = (&v[..], o.order) else { return cx.refuse(No::Input, "This needs an equation of the first order that says what y' is, such as y' = y (1 - y)") };
    if f.contains(&o.x) { return cx.refuse(No::Input, say!("The right side changes with {x}, so there is no lasting balance. It has to depend on {y} alone", x = o.x, y = o.y)); }
    let Some(z) = roots(cx, &equal(f.clone(), Expr::from(0)), &o.yy(0))? else { return cx.refuse(No::Unsupported, say!("The zeros of {f} could not be found exactly", f = f)) };
    let mut out = vec![];
    for p in z {
        let Some(q) = value_of(cx, &p) else { continue };
        let mut sign = |s: f64| { let v = at(f, &o.yy(0), &Expr::real(q + s * 1e-4 * (1.0 + q.abs()))); value_of(cx, &v).map(|v| v.signum() as i64) };
        let kind = match (sign(-1.0), sign(1.0)) { (Some(1), Some(-1)) => "stable", (Some(-1), Some(1)) => "unstable", (Some(a), Some(b)) if a == b => "half stable: neighbours come nearer on one side and go away on the other", _ => "not decided" };
        out.push((q, rule(format!("{} = {}", o.y, p), Expr::str(kind))));
    }
    if out.is_empty() { return cx.refuse(No::Undefined, say!("{f} is never 0 for a real number, so there is no equilibrium", f = f)); }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    cx.note("Stable: what starts near by comes nearer. The sign of the right side on both sides of the zero decides");
    done(list(out.into_iter().map(|x| x.1).collect()))
}
/// The first terms of the power series, by differentiating the equation again and again.
pub fn series(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    let n = a[1].as_i64().unwrap_or(6);
    if !(1..=12).contains(&n) { return cx.refuse(No::Input, "From 1 to 12 terms"); }
    let top = o.yy(o.order);
    let v = if o.order == 1 { o.slopes(cx)? } else { roots(cx, &equal(o.f.clone(), Expr::from(0)), &top)?.unwrap_or_default() };
    let [h] = &v[..] else { return cx.refuse(No::Unsupported, "The equation could not be solved for the highest derivative in one way") };
    let x0 = o.at.first().map_or(Expr::from(0), |c| c.1.clone());
    if o.at.iter().any(|c| c.1 != x0 || c.0 >= o.order) { return cx.refuse(No::Input, "All start values have to be at one place, below the highest derivative"); }
    let at0: Vec<Expr> = (0..o.order).map(|k| o.at.iter().find(|c| c.0 == k).map_or_else(|| Expr::call("C", vec![Expr::from(k as i64 + 1)]), |c| c.2.clone())).collect();
    let here = |cx: &mut Cx, e: &Expr| -> R<Option<Expr>> { let mut e = at(e, &o.x, &x0); for (k, v) in at0.iter().enumerate() { e = at(&e, &o.yy(k), v); } found(cx, "Simplify[ee]", &[("ee", &e)]) };
    let mut d = at0.clone();
    let mut g = h.clone();
    while d.len() < n as usize + 1 {
        let Some(v) = here(cx, &g)? else { return cx.refuse(No::Undefined, say!("At {x} = {x0} the highest derivative has no value, so there is no ordinary power series there", x = o.x, x0 = x0)) };
        d.push(v);
        // along a solution
        let mut t = vec![diff(cx, &g, &o.x)?];
        for k in 0..o.order { let p = diff(cx, &g, &o.yy(k))?; t.push(Expr::call("Times", vec![p, if k + 1 == o.order { h.clone() } else { o.yy(k + 1) }])); }
        g = ask(cx, "Together[ee]", &[("ee", &Expr::call("Plus", t))])?;
        if g.to_string().len() > 6000 { return cx.refuse(No::Unsupported, "The derivatives grow too long. Ask for fewer terms"); }
    }
    let z = Expr::call("Plus", vec![o.x.clone(), Expr::call("Times", vec![Expr::from(-1), x0.clone()])]);
    let mut f = Rat::one();
    let mut terms = vec![];
    for (k, v) in d.iter().take(n as usize + 1).enumerate() {
        if k > 0 { f = &f * &Rat::from(k as i64); }
        terms.push(if k == 0 { v.clone() } else { Expr::call("Times", vec![v.clone(), Expr::rat(f.recip()), Expr::call("Power", vec![z.clone(), Expr::from(k as i64)])]) });
    }
    let s = cx.value(&Expr::call("Plus", terms))?;
    cx.note(say!("Up to the power {n}. The next terms are left away; near {x} = {x0} the series is good, how far was not worked out", x = o.x, x0, n = n));
    done(o.is(s).args()[0].clone())
}
