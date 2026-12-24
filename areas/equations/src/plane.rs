//! Systems of equations: linear ones with a formula, two unknowns as a picture in the plane.
use crate::flow;
use crate::numbers::{range, short};
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, R};
use quod_expr::{Expr, Node};

pub struct System {
    /// the letters of the functions, and their right sides with these letters
    pub ys: Vec<Expr>,
    pub f: Vec<Expr>,
    pub x: Expr,
    pub at: Vec<(Expr, Expr, Expr)>,
    pub eqs: Vec<Expr>,
}
fn slope(y: &Expr, x: &Expr) -> Expr {
    Expr::apply(Expr::apply(Expr::call("Derivative", vec![Expr::from(1)]), vec![y.clone()]), vec![x.clone()])
}
pub fn open(cx: &mut Cx, e: &Expr) -> R<System> {
    if !crate::read::is_system(e) { return cx.refuse(No::Input, "These are no differential equations that can be read here"); }
    let a = e.args();
    let (all, ys, x) = (a[0].args().to_vec(), a[1].args().to_vec(), a[2].clone());
    let (eqs, conds) = all.split_at(ys.len());
    let ds: Vec<Expr> = (0..ys.len()).map(|k| sym(&format!("dd{k}"))).collect();
    let letters = |e: &Expr| ys.iter().zip(&ds).fold(e.clone(), |e, (y, d)| at(&at(&e, &slope(y, &x), d), &Expr::apply(y.clone(), vec![x.clone()]), y));
    let q: Vec<Expr> = eqs.iter().map(letters).collect();
    if q.iter().any(|e| has_head(e, "Derivative")) { return cx.refuse(No::Unsupported, "Systems are taken here with first derivatives only. Give y' a name of its own and write one more equation"); }
    let v = found(cx, "Solve[qq, dd]", &[("qq", &list(q)), ("dd", &list(ds.clone()))])?;
    let one = v.as_ref().and_then(|v| match v.args_of("List") { Some([s]) => Some(s.clone()), _ => None });
    let Some(s) = one else { return cx.refuse(No::Unsupported, "The equations do not say in one way what the derivatives are") };
    let f: Option<Vec<Expr>> = ds.iter().map(|d| s.args().iter().find_map(|r| r.args_of("Rule").filter(|r| r[0] == *d).map(|r| r[1].clone()))).collect();
    let Some(f) = f else { return cx.refuse(No::Unsupported, "The equations do not say in one way what the derivatives are") };
    let at = conds.iter().filter_map(|q| { let q = q.args_of("Equal")?; let Node::Fn(h, p) = q[0].node() else { return None }; Some((h.clone(), p[0].clone(), q[1].clone())) }).collect();
    Ok(System { ys, f, x, at, eqs: eqs.to_vec() })
}
impl System {
    /// The matrix and the rest, when it is linear with constant coefficients.
    fn matrix(&self, cx: &mut Cx) -> R<Option<(Expr, Vec<Expr>)>> {
        let zero = Expr::from(0);
        let rest: Vec<Expr> = self.f.iter().map(|f| self.ys.iter().fold(f.clone(), |f, y| at(&f, y, &zero))).collect();
        let mut rows = vec![];
        for f in &self.f {
            let mut row = vec![];
            for y in &self.ys {
                let d = diff(cx, f, y)?;
                let d = simple(cx, &d)?;
                if d.contains(&self.x) || self.ys.iter().any(|y| d.contains(y)) { return Ok(None); }
                row.push(d);
            }
            rows.push(list(row));
        }
        let rest = rest.iter().map(|r| simple(cx, r)).collect::<R<Vec<_>>>()?;
        Ok(Some((list(rows), rest)))
    }
}
/// Independent solutions of v' = A v in real form, by the eigenvalues; the exponential of the matrix for the rest.
fn basis(cx: &mut Cx, m: &Expr, x: &Expr) -> R<Option<Vec<Vec<Expr>>>> {
    let n = m.args().len();
    let Some(e) = found(cx, "Eigensystem[mm]", &[("mm", m)])? else { return Ok(None) };
    if let [l, v] = e.args() {
        if l.args().len() == n && v.args().iter().all(|v| v.args().iter().any(|c| !c.as_rat().is_some_and(|r| r.is_zero()))) {
            let mut out: Vec<Vec<Expr>> = vec![];
            let mut fine = true;
            for (l, v) in l.args().iter().zip(v.args()) {
                let im = ask(cx, "Im[ll]", &[("ll", l)])?;
                let Some(i) = value_of(cx, &im) else { fine = false; break };
                if i == 0.0 {
                    out.push(v.args().iter().map(|c| ask(cx, "cc Exp[ll xx]", &[("cc", c), ("ll", l), ("xx", x)])).collect::<R<_>>()?);
                } else if i > 0.0 {
                    let re = ask(cx, "Re[ll]", &[("ll", l)])?;
                    let (mut p, mut q) = (vec![], vec![]);
                    for c in v.args() {
                        let w: &[(&str, &Expr)] = &[("aa", &ask(cx, "Re[cc]", &[("cc", c)])?), ("bb", &ask(cx, "Im[cc]", &[("cc", c)])?), ("rr", &re), ("ii", &im), ("xx", x)];
                        p.push(ask(cx, "Exp[rr xx] (aa Cos[ii xx] - bb Sin[ii xx])", w)?);
                        q.push(ask(cx, "Exp[rr xx] (aa Sin[ii xx] + bb Cos[ii xx])", w)?);
                    }
                    out.push(p);
                    out.push(q);
                }
            }
            if fine && out.len() == n { return Ok(Some(out)); }
        }
    }
    // a double eigenvalue with one direction only: E^(l x) (1 + (A - l) x + ...)
    if let [l, _] = e.args() {
        let first = &l.args()[0];
        if l.args().iter().all(|k| k == first) && n < 4 {
            let one = ask(cx, "IdentityMatrix[nn]", &[("nn", &Expr::from(n as i64))])?;
            let k = ask(cx, "mm - ll ii", &[("mm", m), ("ll", first), ("ii", &one)])?;
            let p = ask(cx, "Exp[ll xx] (ii + xx kk + xx^2/2 kk . kk)", &[("ll", first), ("xx", x), ("ii", &one), ("kk", &k)])?;
            return Ok(Some((0..n).map(|j| p.args().iter().map(|r| r.args()[j].clone()).collect()).collect()));
        }
    }
    Ok(None)
}
fn fits(cx: &mut Cx, s: &System, v: &[Expr]) -> R<bool> {
    for q in &s.eqs {
        let mut e = q.clone();
        for (y, v) in s.ys.iter().zip(v) {
            let d = diff(cx, v, &s.x)?;
            e = at(&at(&e, &slope(y, &s.x), &d), &Expr::apply(y.clone(), vec![s.x.clone()]), v);
        }
        let a = e.args();
        let r = Expr::call("Plus", vec![a[0].clone(), Expr::call("Times", vec![Expr::from(-1), a[1].clone()])]);
        if !is_zero(cx, &r)? { return Ok(false); }
    }
    Ok(true)
}
pub fn solve(cx: &mut Cx, a: &[Expr]) -> R {
    let s = open(cx, &a[0])?;
    let n = s.ys.len();
    let Some((m, rest)) = s.matrix(cx)? else { return cx.refuse(No::Unsupported, "Only linear systems with constant coefficients are solved with a formula here. For two unknowns ask for the phase portrait") };
    let Some(b) = basis(cx, &m, &s.x)? else { return cx.refuse(No::Unsupported, "The eigenvalues of this system could not be found exactly") };
    let e = found(cx, "Eigenvalues[mm]", &[("mm", &m)])?;
    if let Some(e) = &e { cx.step("ODEEigen", m.clone(), e.clone()); }
    // variation of the constants: columns times the integral of the inverse times the rest
    let w = list((0..n).map(|i| list(b.iter().map(|c| c[i].clone()).collect())).collect());
    let mut part = vec![Expr::from(0); n];
    if rest.iter().any(|r| !r.as_rat().is_some_and(|r| r.is_zero())) {
        let u = ask(cx, "Simplify[Inverse[ww] . rr]", &[("ww", &w), ("rr", &list(rest))])?;
        let mut i = vec![];
        for u in u.args() { match integral(cx, u, &s.x)? { Some(v) => i.push(v), None => return cx.refuse(No::Unsupported, "An integral that this system leads to has no short formula") } }
        let p = ask(cx, "Simplify[ww . ii]", &[("ww", &w), ("ii", &list(i))])?;
        part = p.args().to_vec();
    }
    let names: Vec<Expr> = (0..n).map(|k| sym(&format!("kk{k}"))).collect();
    let whole = |c: &[Expr]| -> Vec<Expr> { (0..n).map(|i| Expr::call("Plus", b.iter().zip(c).map(|(b, c)| Expr::call("Times", vec![c.clone(), b[i].clone()])).chain([part[i].clone()]).collect())).collect() };
    let mut c: Vec<Expr> = (1..=n).map(|k| Expr::call("C", vec![Expr::from(k as i64)])).collect();
    if !s.at.is_empty() {
        let v = whole(&names);
        let mut eqs = vec![];
        for (y, x0, y0) in &s.at { let Some(k) = s.ys.iter().position(|z| z == y) else { continue }; eqs.push(equal(at(&v[k], &s.x, x0), y0.clone())); }
        let r = found(cx, "Solve[qq, vv]", &[("qq", &list(eqs)), ("vv", &list(names.clone()))])?;
        let r = r.and_then(|r| r.args().first().map(|r| r.args().to_vec())).unwrap_or_default();
        for (k, n) in names.iter().enumerate() { if let Some(v) = r.iter().find_map(|r| r.args_of("Rule").filter(|r| r[0] == *n)) { c[k] = v[1].clone(); } }
        if c.iter().any(|c| names.iter().any(|n| c.contains(n))) || s.at.len() != n { return cx.refuse(No::Input, say!("{n} start values are needed, one for each function", n = n)); }
    }
    let v = whole(&c).iter().map(|e| ask(cx, "Simplify[ee]", &[("ee", e)])).collect::<R<Vec<_>>>()?;
    if !fits(cx, &s, &v)? { return cx.refuse(No::Unsupported, "What was found could not be confirmed by putting it back into the equations"); }
    cx.note("Put back into the equations, both sides agree");
    if s.at.is_empty() { cx.note("These are all solutions: a linear system has as many constants as functions"); }
    done(list(vec![list(s.ys.iter().zip(v).map(|(y, v)| Expr::call("Rule", vec![Expr::apply(y.clone(), vec![s.x.clone()]), v])).collect())]))
}
/// What the neighbourhood of a point of rest looks like, from trace and determinant.
fn sort(cx: &mut Cx, s: &System, p: &[Expr]) -> R<Option<(&'static str, bool)>> {
    let mut j = [[0.0; 2]; 2];
    for i in 0..2 { for k in 0..2 { let d = diff(cx, &s.f[i], &s.ys[k])?; let d = at(&at(&d, &s.ys[0], &p[0]), &s.ys[1], &p[1]); let Some(v) = value_of(cx, &d) else { return Ok(None) }; j[i][k] = v; } }
    let (t, d) = (j[0][0] + j[1][1], j[0][0] * j[1][1] - j[0][1] * j[1][0]);
    let size = 1e-9 * (1.0 + j.iter().flatten().map(|v| v.abs()).fold(0.0, f64::max));
    let disc = t * t - 4.0 * d;
    Ok(Some(if d.abs() < size { ("not decided by the linear part", false) }
        else if d < 0.0 { ("saddle, unstable", true) }
        else if t.abs() < size { ("centre of the linear part", true) }
        else {
            let near = disc.abs() < size * (1.0 + t.abs());
            (match (near, disc > 0.0, t < 0.0) { (true, _, true) => "stable node, just between node and spiral", (true, _, false) => "unstable node, just between node and spiral", (_, true, true) => "stable node", (_, true, false) => "unstable node", (_, false, true) => "stable spiral", _ => "unstable spiral" }, true)
        }))
}
fn rests(cx: &mut Cx, s: &System) -> R<Option<Vec<Vec<Expr>>>> {
    let z = Expr::from(0);
    let q = list(s.f.iter().map(|f| equal(f.clone(), z.clone())).collect());
    let Some(v) = found(cx, "Solve[qq, vv]", &[("qq", &q), ("vv", &list(s.ys.clone()))])? else { return Ok(None) };
    if !v.is_list() { return Ok(None); }
    let mut out = vec![];
    for r in v.args() {
        let p: Option<Vec<Expr>> = s.ys.iter().map(|y| r.args().iter().find_map(|r| r.args_of("Rule").filter(|r| r[0] == *y).map(|r| r[1].clone()))).collect();
        let Some(p) = p.filter(|p| p.iter().all(|e| !s.ys.iter().any(|y| e.contains(y)) && !has_head(e, "C"))) else { return Ok(None) };
        let mut fine = true;
        for e in &p { fine &= real(cx, e) || !e.variables().is_empty(); }
        if fine { out.push(p); }
    }
    Ok(Some(out))
}
/// An equation of the second order without x, as a system for y and v = y'.
fn plane(cx: &mut Cx, e: &Expr) -> R<System> {
    if crate::read::is_system(e) {
        let s = open(cx, e)?;
        if s.ys.len() != 2 { return cx.refuse(No::Input, "A plane needs two functions"); }
        return Ok(s);
    }
    let o = crate::form::open(cx, e)?;
    let v = if o.order == 2 { roots(cx, &equal(o.f.clone(), Expr::from(0)), &o.yy(2))?.unwrap_or_default() } else { vec![] };
    let [h] = &v[..] else { return cx.refuse(No::Input, "This needs two equations of the first order, such as x' = y, y' = -x, or one of the second order") };
    let w = if o.y == sym("v") { sym("w") } else { sym("v") };
    let f = at(&at(h, &o.yy(0), &o.y), &o.yy(1), &w);
    let at = o.at.iter().map(|(n, a, b)| (if *n == 0 { o.y.clone() } else { w.clone() }, a.clone(), b.clone())).collect();
    cx.note(say!("Written as two equations of the first order with {w} = {y}'", w = w, y = o.y.to_string()));
    Ok(System { ys: vec![o.y.clone(), w.clone()], f: vec![w, f], x: o.x, at, eqs: vec![] })
}
pub fn equilibria(cx: &mut Cx, a: &[Expr]) -> R {
    if crate::read::is_single(&a[0]) && crate::form::open(cx, &a[0])?.order == 1 { return crate::solve::equilibria(cx, a); }
    let s = plane(cx, &a[0])?;
    if s.f.iter().any(|f| f.contains(&s.x)) { return cx.refuse(No::Input, say!("The equations change with {x}, so there is no point of rest", x = s.x)); }
    let Some(v) = rests(cx, &s)? else { return cx.refuse(No::Unsupported, "The points where both right sides are 0 could not be found exactly") };
    if v.is_empty() { return cx.refuse(No::Undefined, "Both right sides are nowhere 0 together, so there is no point of rest"); }
    let linear = s.matrix(cx)?.is_some();
    let mut out = vec![];
    for p in v {
        let k = sort(cx, &s, &p)?.map_or("not decided, it depends on the letters", |k| if linear && k.0 == "centre of the linear part" { "centre" } else { k.0 });
        out.push(rule(format!("({}, {})", p[0], p[1]), Expr::str(k)));
        if k == "centre of the linear part" { cx.note("Where the linear part is a centre, the full equations can still be a slow spiral: that is not decided here"); }
    }
    cx.note("Decided by the eigenvalues of the matrix of slopes at the point");
    done(list(out))
}
pub fn portrait(cx: &mut Cx, a: &[Expr]) -> R {
    let s = plane(cx, &a[0])?;
    if s.f.iter().any(|f| f.contains(&s.x)) { return cx.refuse(No::Input, say!("The equations change with {x}. A phase portrait needs equations that do not", x = s.x)); }
    let f = flow::build(cx, &s.f, &[s.x.clone(), s.ys[0].clone(), s.ys[1].clone()])?;
    let rest = rests(cx, &s)?.unwrap_or_default();
    let mut dots = vec![];
    for p in &rest { if let (Some(x), Some(y)) = (value_of(cx, &p[0]), value_of(cx, &p[1])) { dots.push(([x, y], sort(cx, &s, p)?.map_or("point of rest", |k| k.0))); } }
    // a window that shows the points of rest
    let start: Option<[f64; 2]> = { let mut v = [f64::NAN; 2]; for (y, _, b) in &s.at { if let Some(k) = s.ys.iter().position(|z| z == y) { v[k] = value_of(cx, b).unwrap_or(f64::NAN); } } v.iter().all(|v| v.is_finite()).then_some(v) };
    let mut w = [3.0f64, 3.0];
    let mut mid = [0.0, 0.0];
    let all: Vec<[f64; 2]> = dots.iter().map(|d| d.0).chain(start).collect();
    if !all.is_empty() {
        for k in 0..2 {
            let (lo, hi) = all.iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p[k]), r.1.max(p[k])));
            mid[k] = (lo + hi) / 2.0;
            w[k] = w[k].max(0.85 * (hi - lo));
        }
    }
    let x = range(cx, &a[1])?.unwrap_or([mid[0] - w[0], mid[0] + w[0]]);
    let y = range(cx, &a[2])?.unwrap_or([mid[1] - w[1], mid[1] + w[1]]);
    let (dx, dy) = (x[1] - x[0], y[1] - y[0]);
    let mut p = Picture::new(x, y).option("axes", sym("True")).option("stretch", sym("True"));
    let n = 17usize;
    for i in 0..n {
        for j in 0..n {
            let at = [x[0] + dx * (i as f64 + 0.5) / n as f64, y[0] + dy * (j as f64 + 0.5) / n as f64];
            let Some(v) = f.f(0.0, &at) else { continue };
            let l = (v[0] / dx).hypot(v[1] / dy);
            if l < 1e-12 { continue; }
            let k = 0.36 / n as f64 / l;
            let (a, b) = ([at[0] - k * v[0], at[1] - k * v[1]], [at[0] + k * v[0], at[1] + k * v[1]]);
            // the head, in units of the picture
            let (ux, uy) = (v[0] / dx / l * 0.011, v[1] / dy / l * 0.011);
            let side = |s: f64| [b[0] + dx * (-ux - s * 0.6 * uy), b[1] + dy * (-uy + s * 0.6 * ux)];
            p = p.line([a, b], "dim", 0.8).line([side(1.0), b, side(-1.0)], "dim", 0.8);
        }
    }
    let limit = 2.0 * all.iter().flatten().chain(&x).chain(&y).fold(1.0f64, |a, b| a.max(b.abs()));
    // time enough to cross the window a few times
    let speed = (0..25).filter_map(|k| f.f(0.0, &[x[0] + dx * ((k % 5) as f64 + 0.5) / 5.0, y[0] + dy * ((k / 5) as f64 + 0.5) / 5.0])).map(|v| (v[0] / dx).hypot(v[1] / dy)).fold(0.0f64, f64::max).max(1e-6);
    let long = 14.0 / speed;
    let starts: Vec<[f64; 2]> = match start { Some(s) => vec![s], None => [(0.1, 0.1), (0.9, 0.1), (0.1, 0.9), (0.9, 0.9), (0.5, 0.15), (0.5, 0.85), (0.2, 0.5), (0.8, 0.5), (0.38, 0.6), (0.62, 0.4)].iter().map(|(u, v)| [x[0] + dx * u, y[0] + dy * v]).collect() };
    for s in &starts {
        let one = start.is_some();
        for t in [long, -long] {
            if one && t < 0.0 { continue; }
            let path = f.follow(cx, 0.0, s, t, 1e-4, limit)?;
            let mut piece: Vec<[f64; 2]> = vec![];
            for q in &path.at {
                let q = [q.1[0], q.1[1]];
                if q[0] >= x[0] && q[0] <= x[1] && q[1] >= y[0] && q[1] <= y[1] { piece.push(q); } else { if piece.len() > 1 { p = p.line(std::mem::take(&mut piece), "series1", 1.6); } piece.clear(); }
            }
            if piece.len() > 1 { p = p.line(piece, "series1", if one { 2.4 } else { 1.6 }); }
        }
        if one { p = p.disc(*s, 0.009 * dx, "series1").mark("start", say!("start ({a}, {b})", a = short(s[0]), b = short(s[1])), None); }
    }
    for (d, k) in &dots { if d[0] >= x[0] && d[0] <= x[1] && d[1] >= y[0] && d[1] <= y[1] { p = p.disc(*d, 0.011 * dx, "series2").mark("rest", say!("({a}, {b}): {kind}", a = short(d[0]), b = short(d[1]), kind = *k), None); } }
    let names = (s.ys[0].to_string(), s.ys[1].to_string());
    if !dots.is_empty() { cx.note(say!("Points of rest: {all}", all = dots.iter().map(|(d, k)| format!("({}, {}) {k}", short(d[0]), short(d[1]))).collect::<Vec<_>>().join("; "))); }
    cx.note("The arrows show where a point moves; their length says nothing. The curves are followed in small steps");
    done(numbered(p, x, y).say(say!("The phase portrait: {a} to the right, {b} upwards", a = names.0, b = names.1)).done())
}
