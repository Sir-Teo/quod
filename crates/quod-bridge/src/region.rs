//! Integrals over regions and over several variables. A region becomes one or several boxes of parameters: a disk by its
//! radius and its angle, a figure with corners by triangles, anything else that inequalities describe by its edges one
//! after the other. Then the integral is an ordinary one in each parameter, exact or by quadrature.
use crate::tool::*;
use quod_expr::{sym, Expr};
use quod_kernel::{Basis, Cx, Found, Kind, Stop};
use quod_numeric::quad;

type R<T> = Result<T, Stop>;
type F = R<Found>;

/// A part of a region: where the point is for the parameters, what one unit of them measures, and their ranges, the
/// outermost first.
pub struct Piece {
    at: Vec<Expr>,
    unit: Expr,
    ranges: Vec<(Expr, Expr, Expr)>,
}
fn int(n: i64) -> Expr {
    Expr::from(n)
}
fn list(e: &Expr) -> Option<Vec<Expr>> {
    crate::decimals::elements(e)
}
fn letter(k: usize) -> Expr {
    Expr::sym(&format!("\u{1}p{k}"))
}
/// `Integrate[Boole[conditions] f, {x, a, b}, {y, c, d}]` as the integral of f over the region that the conditions describe.
pub fn masked(cx: &mut Cx, a: &[Expr]) -> R<Option<(Expr, Vec<Expr>, Expr)>> {
    let mut qs = vec![];
    let mut rest = vec![];
    for g in crate::families::factors(&a[0]) { match g.args_of("Boole") { Some([c]) => qs.extend(crate::within::parts(c)), _ => rest.push(g) } }
    if qs.is_empty() { return Ok(None); }
    let mut xs = vec![];
    let squares = qs.len() == 1;
    let mut open = true;
    for r in &a[1..] {
        let Some([x, lo, hi]) = r.args_if(sym::LIST) else { return Ok(None) };
        let (lo, hi) = (cx.value(lo)?, cx.value(hi)?);
        xs.push(x.clone());
        for (b, less) in [(lo, true), (hi, false)] {
            if b.any(&mut |t| t.is(sym::INFINITY)) { continue; }
            open = false;
            qs.push(if less { Expr::fn2(sym::LESS_EQUAL, b, x.clone()) } else { Expr::fn2(sym::LESS_EQUAL, x.clone(), b) });
        }
    }
    let f = times(rest);
    // The inside of a circle is best described by its radius
    if squares && open && xs.len() <= 3 {
        if let Some([(l, op, r)]) = crate::within::links(&qs[0]).as_deref() {
            let (l, r) = if op.starts_with("Less") { (l, r) } else { (r, l) };
            let all = sum(xs.iter().map(|x| Expr::fn2(sym::POWER, x.clone(), int(2))).collect());
            if let Some(k) = found(cx, "Expand[rr - ll + aa]", &[("rr", r), ("ll", l), ("aa", &all)])?.filter(|k| !xs.iter().any(|x| k.contains(x))) {
                let (zero, k) = (Expr::list(vec![int(0); xs.len()]), Expr::fn1(sym::SQRT, k));
                return Ok(Some((f, xs.clone(), Expr::call(if xs.len() == 2 { "Disk" } else { "Ball" }, vec![zero, k]))));
            }
        }
    }
    let region = Expr::call("ImplicitRegion", vec![Expr::of(sym::AND, qs), Expr::list(xs.clone())]);
    Ok(pieces(cx, &region, &xs)?.map(|_| (f, xs, region)))
}
/// The letters and the region of `Element[{x, y}, region]`.
pub fn spec(e: &Expr) -> Option<(Vec<Expr>, Expr)> {
    // That a list is in a region is said of each of its letters once the kernel has looked at it
    if let Some(v) = e.args_if(sym::AND) {
        let each: Option<Vec<&[Expr]>> = v.iter().map(|q| q.args_if(sym::ELEMENT)).collect();
        let each = each?;
        let same = each.iter().all(|q| q.len() == 2 && q[1] == each[0][1] && !q[1].is_atom() && q[0].as_sym().is_some());
        return same.then(|| (each.iter().map(|q| q[0].clone()).collect(), each[0][1].clone()));
    }
    let [v, r] = e.args_if(sym::ELEMENT)? else { return None };
    let v = match v.args_if(sym::LIST) {
        Some(v) => v.to_vec(),
        None if r.head_sym().is_some() && !r.is_atom() => vec![v.clone()],
        None => return None,
    };
    (!r.is_atom() && v.iter().all(|x| x.as_sym().is_some())).then(|| (v, r.clone()))
}
fn minus_of(a: &[Expr], b: &[Expr]) -> Vec<Expr> {
    a.iter().zip(b).map(|(a, b)| minus(a, b)).collect()
}
fn sum(v: Vec<Expr>) -> Expr {
    Expr::of(sym::PLUS, v)
}
fn times(v: Vec<Expr>) -> Expr {
    Expr::of(sym::TIMES, v)
}
fn det(v: &[Vec<Expr>]) -> Expr {
    Expr::call("Det", vec![Expr::list(v.iter().map(|r| Expr::list(r.clone())).collect())])
}
/// A corner and the edges from it: the simplex with the parameters u, v (1 - u), ... from 0 to 1.
fn simplex(p: &[Vec<Expr>], unit: Expr) -> Piece {
    let n = p.len() - 1;
    let edges: Vec<Vec<Expr>> = p[1..].iter().map(|q| minus_of(q, &p[0])).collect();
    let names: Vec<Expr> = (0..n).map(letter).collect();
    let at = (0..p[0].len()).map(|k| sum(std::iter::once(p[0][k].clone()).chain(edges.iter().zip(&names).map(|(e, u)| times(vec![e[k].clone(), u.clone()]))).collect())).collect();
    let ranges = (0..n).map(|k| (names[k].clone(), int(0), sum(std::iter::once(int(1)).chain(names[..k].iter().map(|u| times(vec![int(-1), u.clone()]))).collect()))).collect();
    Piece { at, unit, ranges }
}
fn need_positive(cx: &mut Cx, r: &Expr) -> R<bool> {
    match value_of(cx, r)? {
        Some(v) => Ok(v > 0.0),
        None => { cx.covers(Expr::fn2(sym::GREATER, r.clone(), int(0)))?; Ok(true) }
    }
}
/// The pieces of a region with a name, for `n` letters. `None`: it is not one of these.
fn known(cx: &mut Cx, r: &Expr, n: usize) -> R<Option<Vec<Piece>>> {
    let h = r.head_name().unwrap_or("").to_string();
    let a: Vec<Expr> = r.args().to_vec();
    let centre = |k: usize| a.get(k).and_then(list).unwrap_or(vec![int(0); n]);
    let (u, v, w) = (letter(0), letter(1), letter(2));
    let turn = put("2 Pi", &[]);
    let cs = |t: &Expr| (Expr::call("Cos", vec![t.clone()]), Expr::call("Sin", vec![t.clone()]));
    let wrong = |cx: &Cx, n: usize| cx.refuse::<Option<Vec<Piece>>>(Kind::Input, format!("{} needs {n} letters for its coordinates here", r.text(80).0));
    Ok(Some(match h.as_str() {
        "Disk" | "Circle" | "Annulus" => {
            if n != 2 { return wrong(cx, 2); }
            let c = centre(0);
            if c.len() != 2 { return wrong(cx, 2); }
            let sizes = match a.get(1) { None => vec![int(1)], Some(r) => list(r).unwrap_or(vec![r.clone()]) };
            for s in &sizes { if !need_positive(cx, s)? { return Ok(None); } }
            let (from, to) = match a.get(2).and_then(list).as_deref() { Some([p, q]) => (p.clone(), q.clone()), None => (int(0), turn), _ => return Ok(None) };
            let (co, si) = cs(&u);
            if h == "Annulus" {
                let [r1, r2] = &sizes[..] else { return Ok(None) };
                return Ok(Some(vec![Piece { at: vec![sum(vec![c[0].clone(), times(vec![v.clone(), co])]), sum(vec![c[1].clone(), times(vec![v.clone(), si])])], unit: v.clone(), ranges: vec![(u, from, to), (v, r1.clone(), r2.clone())] }]));
            }
            let (ra, rb) = match &sizes[..] { [r] => (r.clone(), r.clone()), [a, b] => (a.clone(), b.clone()), _ => return Ok(None) };
            if h == "Circle" {
                if ra != rb { return Ok(None); }
                return Ok(Some(vec![Piece { at: vec![sum(vec![c[0].clone(), times(vec![ra.clone(), co])]), sum(vec![c[1].clone(), times(vec![ra.clone(), si])])], unit: ra, ranges: vec![(u, from, to)] }]));
            }
            vec![Piece { at: vec![sum(vec![c[0].clone(), times(vec![ra.clone(), v.clone(), co])]), sum(vec![c[1].clone(), times(vec![rb.clone(), v.clone(), si])])], unit: times(vec![ra, rb, v.clone()]), ranges: vec![(u, from, to), (v, int(0), int(1))] }]
        }
        "Ball" | "Sphere" | "Ellipsoid" => {
            let c = if a.is_empty() && n != 3 { vec![int(0); n] } else if a.is_empty() { vec![int(0); 3] } else { centre(0) };
            if c.len() != n { return wrong(cx, c.len()); }
            let radii = match a.get(1) { None => vec![int(1); n], Some(r) => list(r).unwrap_or(vec![r.clone(); n]) };
            for s in &radii { if !need_positive(cx, s)? { return Ok(None); } }
            if n == 2 { return known(cx, &Expr::call(if h == "Sphere" { "Circle" } else { "Disk" }, vec![Expr::list(c), if h == "Ellipsoid" { Expr::list(radii) } else { radii[0].clone() }]), 2); }
            if n == 1 && h != "Sphere" { return Ok(Some(vec![Piece { at: vec![u.clone()], unit: int(1), ranges: vec![(u, minus(&c[0], &radii[0]), sum(vec![c[0].clone(), radii[0].clone()]))] }])); }
            if n != 3 || radii.len() != 3 { return Ok(None); }
            let ((co, si), (ct, st)) = (cs(&u), cs(&v));
            let way = [times(vec![st.clone(), co]), times(vec![st.clone(), si]), ct];
            if h == "Sphere" {
                let r = radii[0].clone();
                vec![Piece { at: (0..3).map(|k| sum(vec![c[k].clone(), times(vec![r.clone(), way[k].clone()])])).collect(), unit: times(vec![r.clone(), r, st]), ranges: vec![(u, int(0), turn), (v, int(0), Expr::symbol(sym::PI))] }]
            } else {
                vec![Piece { at: (0..3).map(|k| sum(vec![c[k].clone(), times(vec![radii[k].clone(), w.clone(), way[k].clone()])])).collect(), unit: times([radii, vec![w.clone(), w.clone(), st]].concat()), ranges: vec![(u, int(0), turn), (v, int(0), Expr::symbol(sym::PI)), (w, int(0), int(1))] }]
            }
        }
        "Rectangle" | "Cuboid" | "Interval" => {
            let (p, q) = match (h.as_str(), &a[..]) {
                ("Interval", [s]) => { let Some(s) = list(s) else { return Ok(None) }; let [p, q] = &s[..] else { return Ok(None) }; (vec![p.clone()], vec![q.clone()]) }
                (_, []) => (vec![int(0); n], vec![int(1); n]),
                (_, [p]) => { let Some(p) = list(p) else { return Ok(None) }; let q = p.iter().map(|p| sum(vec![p.clone(), int(1)])).collect(); (p, q) }
                (_, [p, q]) => { let (Some(p), Some(q)) = (list(p), list(q)) else { return Ok(None) }; (p, q) }
                _ => return Ok(None),
            };
            if p.len() != n || q.len() != n { return wrong(cx, p.len()); }
            vec![Piece { at: (0..n).map(letter).collect(), unit: int(1), ranges: (0..n).map(|k| (letter(k), p[k].clone(), q[k].clone())).collect() }]
        }
        "Triangle" | "Polygon" | "Simplex" | "Tetrahedron" | "Line" => {
            let Some(p) = a.first().and_then(list).and_then(|v| v.iter().map(list).collect::<Option<Vec<Vec<Expr>>>>()) else { return Ok(None) };
            if p.is_empty() || p.iter().any(|q| q.len() != n) { return wrong(cx, p.first().map_or(2, |q| q.len())); }
            if h == "Line" {
                return Ok(Some(p.windows(2).map(|w| {
                    let e = minus_of(&w[1], &w[0]);
                    simplex(w, Expr::call("Sqrt", vec![sum(e.iter().map(|e| Expr::fn2(sym::POWER, e.clone(), int(2))).collect())]))
                }).collect()));
            }
            if h == "Polygon" || p.len() == 3 && n == 2 {
                if n != 2 || p.len() < 3 { return Ok(None); }
                // A fan of triangles from the first corner. Those that turn the other way count as negative, so dents are no matter
                let d: Vec<Expr> = (1..p.len() - 1).map(|k| det(&[minus_of(&p[k], &p[0]), minus_of(&p[k + 1], &p[0])])).collect();
                let Some(all) = value_of(cx, &sum(d.clone()))? else { return Ok(None) };
                return Ok(Some(d.into_iter().enumerate().map(|(k, d)| simplex(&[p[0].clone(), p[k + 1].clone(), p[k + 2].clone()], times(vec![int(if all < 0.0 { -1 } else { 1 }), d]))).collect()));
            }
            if p.len() != n + 1 { return Ok(None); }
            let d = det(&p[1..].iter().map(|q| minus_of(q, &p[0])).collect::<Vec<_>>());
            vec![simplex(&p, Expr::call("Abs", vec![d]))]
        }
        "Cylinder" | "Cone" => {
            // Along one of the axes
            if n != 3 { return wrong(cx, 3); }
            let ends = match a.first() { None => vec![vec![int(0), int(0), int(-1)], vec![int(0), int(0), int(1)]], Some(e) => { let Some(v) = list(e).and_then(|v| v.iter().map(list).collect::<Option<Vec<_>>>()) else { return Ok(None) }; v } };
            let [p, q] = &ends[..] else { return Ok(None) };
            let size = a.get(1).cloned().unwrap_or(int(1));
            if !need_positive(cx, &size)? || p.len() != 3 || q.len() != 3 { return Ok(None); }
            let apart: Vec<usize> = (0..3).filter(|k| p[*k] != q[*k]).collect();
            let [k] = apart[..] else { cx.note(format!("{h} works here along one of the axes")); return Ok(None) };
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            let (co, si) = cs(&u);
            let far = if h == "Cone" { times(vec![size.clone(), sum(vec![int(1), times(vec![int(-1), w.clone()])])]) } else { size };
            let mut at = vec![int(0); 3];
            at[i] = sum(vec![p[i].clone(), times(vec![v.clone(), co])]);
            at[j] = sum(vec![p[j].clone(), times(vec![v.clone(), si])]);
            at[k] = sum(vec![p[k].clone(), times(vec![w.clone(), minus(&q[k], &p[k])])]);
            vec![Piece { at, unit: times(vec![Expr::call("Abs", vec![minus(&q[k], &p[k])]), v.clone()]), ranges: vec![(u, int(0), turn), (w, int(0), int(1)), (v, int(0), far)] }]
        }
        _ => return Ok(None),
    }))
}
/// What a point has to satisfy to belong to the region.
fn rule_of(r: &Expr, xs: &[Expr]) -> Option<Expr> {
    let a = r.args();
    let many = |h| -> Option<Expr> { Some(Expr::of(h, a.iter().map(|r| rule_of(r, xs)).collect::<Option<Vec<_>>>()?)) };
    let round = |c: Vec<Expr>, s: Vec<Expr>| (c.len() == xs.len() && s.len() == xs.len()).then(|| Expr::fn2(sym::LESS_EQUAL, sum(xs.iter().zip(&c).zip(&s).map(|((x, c), s)| put("(xx - cc)^2/ss^2", &[("xx", x), ("cc", c), ("ss", s)])).collect()), int(1)));
    let n = xs.len();
    Some(match r.head_name()? {
        "RegionUnion" => many(sym::OR)?,
        "RegionIntersection" => many(sym::AND)?,
        "RegionDifference" => Expr::fn2(sym::AND, rule_of(a.first()?, xs)?, Expr::call("Not", vec![rule_of(a.get(1)?, xs)?])),
        "ImplicitRegion" => {
            let v = a.get(1).map_or(vec![], |v| v.args_if(sym::LIST).map_or(vec![v.clone()], |v| v.to_vec()));
            if v.len() != n { return None; }
            a[0].rebuild_with(&|t| v.iter().position(|x| x == t).map(|k| xs[k].clone()), &mut |t| t)
        }
        "Disk" | "Ball" | "Ellipsoid" if a.len() < 3 => round(a.first().and_then(list).unwrap_or(vec![int(0); n]), a.get(1).map_or(vec![int(1); n], |r| list(r).unwrap_or(vec![r.clone(); n])))?,
        "Annulus" => {
            let s = list(a.get(1)?)?;
            let c = list(a.first()?)?;
            Expr::fn2(sym::AND, round(c.clone(), vec![s.get(1)?.clone(); n])?, Expr::call("Not", vec![round(c, vec![s.first()?.clone(); n])?]))
        }
        "Rectangle" | "Cuboid" => {
            let p = a.first().and_then(list).unwrap_or(vec![int(0); n]);
            let q = match a.get(1) { Some(q) => list(q)?, None => p.iter().map(|p| sum(vec![p.clone(), int(1)])).collect() };
            Expr::of(sym::AND, xs.iter().zip(p.iter().zip(&q)).flat_map(|(x, (p, q))| [Expr::fn2(sym::LESS_EQUAL, p.clone(), x.clone()), Expr::fn2(sym::LESS_EQUAL, x.clone(), q.clone())]).collect())
        }
        "Triangle" => {
            let p = list(a.first()?)?.iter().map(list).collect::<Option<Vec<_>>>()?;
            if n != 2 || p.len() != 3 { return None; }
            // On the same side of each edge as the third corner
            let side = |p: &[Expr], q: &[Expr], x: &[Expr]| put("(qa - pa) (xb - pb) - (qb - pb) (xa - pa)", &[("qa", &q[0]), ("pa", &p[0]), ("qb", &q[1]), ("pb", &p[1]), ("xa", &x[0]), ("xb", &x[1])]);
            Expr::of(sym::AND, (0..3).map(|k| Expr::fn2(sym::GREATER_EQUAL, times(vec![side(&p[k], &p[(k + 1) % 3], xs), side(&p[k], &p[(k + 1) % 3], &p[(k + 2) % 3])]), int(0))).collect())
        }
        _ => return None,
    })
}
/// Lower and upper edges in an inequality for `x`, which stands alone on one side.
fn edges(q: &Expr, x: &Expr, lo: &mut Vec<Expr>, hi: &mut Vec<Expr>) -> Option<()> {
    let (args, ups): (Vec<Expr>, Vec<bool>) = match q.head_name()? {
        "Less" | "LessEqual" => (q.args().to_vec(), vec![true; q.len() - 1]),
        "Greater" | "GreaterEqual" => (q.args().to_vec(), vec![false; q.len() - 1]),
        "Inequality" => (q.args().iter().step_by(2).cloned().collect(), q.args().iter().skip(1).step_by(2).map(|s| s.as_sym().is_some_and(|s| s.name().starts_with("Less"))).collect()),
        "Unequal" => return Some(()),
        _ => return None,
    };
    let k = args.iter().position(|a| a == x)?;
    if args.iter().enumerate().any(|(i, a)| i != k && a.contains(x)) { return None; }
    if k > 0 { if ups[k - 1] { lo.push(args[k - 1].clone()) } else { hi.push(args[k - 1].clone()) } }
    if k + 1 < args.len() { if ups[k] { hi.push(args[k + 1].clone()) } else { lo.push(args[k + 1].clone()) } }
    Some(())
}
/// The parts of the region that inequalities describe, each between edges that depend on the letters before.
pub fn described(cx: &mut Cx, rule: &Expr, xs: &[Expr]) -> R<Option<Vec<Piece>>> {
    split(cx, rule, xs, 0)
}
fn split(cx: &mut Cx, rule: &Expr, xs: &[Expr], deep: usize) -> R<Option<Vec<Piece>>> {
    let Some(r) = cx.quietly(&put("Reduce[rr, vv, Reals]", &[("rr", rule), ("vv", &Expr::list(xs.to_vec()))]), 600_000_000)? else { return Ok(None) };
    if r.is(sym::FALSE) { return Ok(Some(vec![])); }
    // And and Or multiplied out
    fn spread(e: &Expr) -> Vec<Vec<Expr>> {
        match (e.args_if(sym::OR), e.args_if(sym::AND)) {
            (Some(v), _) => v.iter().flat_map(spread).collect(),
            (_, Some(v)) => v.iter().fold(vec![vec![]], |all: Vec<Vec<Expr>>, p| { let q = spread(p); all.iter().flat_map(|a| q.iter().map(move |b| [a.clone(), b.clone()].concat())).collect() }),
            _ => vec![vec![e.clone()]],
        }
    }
    let all = spread(&r);
    if all.len() > 60 { return Ok(None); }
    let mut out = vec![];
    'part: for p in all {
        let mut ranges = vec![];
        // 0 <= z < 1 - x - y says without words that x + y < 1. An integral would go backwards where that is not so
        let mut unsaid = vec![];
        for (k, x) in xs.iter().enumerate() {
            let (mut lo, mut hi) = (vec![], vec![]);
            for q in p.iter().filter(|q| q.contains(x) && !xs[k + 1..].iter().any(|y| q.contains(y))) {
                // A line or a point has no area
                if q.head_sym() == Some(sym::EQUAL) { continue 'part; }
                if edges(q, x, &mut lo, &mut hi).is_none() { return Ok(None); }
            }
            let before: Vec<Expr> = p.iter().filter(|q| !xs[k..].iter().any(|y| q.contains(y))).cloned().collect();
            for l in &lo { for h in &hi {
                if !xs.iter().any(|x| l.contains(x) || h.contains(x)) { continue; }
                let back = Expr::of(sym::AND, [before.clone(), vec![Expr::fn2(sym::LESS, h.clone(), l.clone())]].concat());
                let none = cx.quietly(&put("Reduce[rr, vv, Reals]", &[("rr", &back), ("vv", &Expr::list(xs[..k].to_vec()))]), 600_000_000)?.is_some_and(|r| r.is(sym::FALSE));
                if !none { unsaid.push(Expr::fn2(sym::LESS_EQUAL, l.clone(), h.clone())); }
            } }
            let one = |mut v: Vec<Expr>, name: &str, none: &str| match v.len() { 0 => put(none, &[]), 1 => v.remove(0), _ => Expr::call(name, v) };
            ranges.push((x.clone(), one(lo, "Max", "-Infinity"), one(hi, "Min", "Infinity")));
        }
        if !unsaid.is_empty() {
            if deep > 2 { return Ok(None); }
            let Some(v) = split(cx, &Expr::of(sym::AND, [p, unsaid].concat()), xs, deep + 1)? else { return Ok(None) };
            out.extend(v);
            continue;
        }
        out.push(Piece { at: xs.to_vec(), unit: int(1), ranges });
    }
    Ok(Some(out))
}
pub fn pieces(cx: &mut Cx, r: &Expr, xs: &[Expr]) -> R<Option<Vec<Piece>>> {
    let r = Expr::apply(r.head().clone(), r.args().iter().enumerate().map(|(k, a)| if r.head_name() == Some("ImplicitRegion") && k == 1 { Ok(a.clone()) } else { cx.value(a) }).collect::<R<Vec<_>>>()?);
    if let Some(p) = known(cx, &r, xs.len())? { return Ok(Some(p)); }
    match rule_of(&r, xs) { Some(c) => described(cx, &c, xs), None => Ok(None) }
}
/// Integrate[f, Element[{x, y}, region]].
pub fn integral(cx: &mut Cx, f: &Expr, xs: &[Expr], region: &Expr) -> F {
    let Some(ps) = pieces(cx, region, xs)? else { return cx.refuse(Kind::Unsupported, format!("{} could not be split into parts with known edges. Regions with a name work, such as Disk[{{0, 0}}, 2], Triangle, Polygon, Ball or Cuboid, and ImplicitRegion with inequalities", region.text(100).0)) };
    let mut all = vec![];
    for p in &ps {
        let g = xs.iter().zip(&p.at).fold(f.clone(), |g, (x, _)| at(&g, x, &Expr::sym(&format!("\u{1}{x}"))));
        let g = xs.iter().zip(&p.at).fold(g, |g, (x, v)| at(&g, &Expr::sym(&format!("\u{1}{x}")), v));
        let Some(g) = found(cx, "Simplify[gg uu]", &[("gg", &g), ("uu", &p.unit)])? else { return Ok(Found::Nothing) };
        let e = Expr::call("Integrate", std::iter::once(g).chain(p.ranges.iter().map(|(v, a, b)| Expr::list(vec![v.clone(), a.clone(), b.clone()]))).collect());
        all.push(e);
    }
    cx.note(format!("The region is taken apart into {} with known edges, and in each the integral is worked out for one variable after the other.", match ps.len() { 1 => "one part".into(), n => format!("{n} parts") }));
    let v = cx.value(&sum(all))?;
    Ok(if unfinished(&v) { Found::Nothing } else { Found::Again(Expr::call("Simplify", vec![v])) })
}

// ---------- decimals ----------
/// f over nested ranges by quadrature, the outermost first.
pub fn nested(cx: &mut Cx, f: &Expr, ranges: &[(Expr, Expr, Expr)]) -> R<Option<(f64, f64)>> {
    let xs: Vec<Expr> = ranges.iter().map(|r| r.0.clone()).collect();
    if xs.len() > 4 { return cx.refuse(Kind::Unsupported, "Quadrature works for at most 4 variables here"); }
    let ends = |e: &Expr| -> Option<f64> { if e.is(sym::INFINITY) { Some(f64::INFINITY) } else if e.args_if(sym::TIMES).is_some_and(|v| v.len() == 2 && v[0].is_int(-1) && v[1].is(sym::INFINITY)) { Some(f64::NEG_INFINITY) } else { None } };
    let whole = match cx.compile(std::slice::from_ref(f), &xs) { Ok(p) => p, Err(e) => return cx.refuse(Kind::Unsupported, format!("There are no decimals for {}", e.text(80).0)) };
    enum End { At(f64), By(quod_code::Program) }
    let mut limits = vec![];
    for (k, r) in ranges.iter().enumerate() {
        let mut two = vec![];
        for e in [&r.1, &r.2] {
            let e = cx.value(e)?;
            two.push(match ends(&e) { Some(v) => End::At(v), None => match cx.compile(std::slice::from_ref(&e), &xs[..k]) { Ok(p) => End::By(p), Err(e) => return cx.refuse(Kind::Input, format!("{} is no number that could be the end of a range", e.text(60).0)) } });
        }
        limits.push(two);
    }
    let end = |e: &End, at: &[f64]| match e { End::At(v) => *v, End::By(p) => p.run(at).map_or(f64::NAN, |v: Vec<f64>| v[0]) };
    let cost = whole.len() as u64 / 4 + 1;
    let wrong = std::cell::Cell::new(false);
    fn go(k: usize, at: &[f64], n: usize, leaf: &dyn Fn(&[f64]) -> f64, span: &dyn Fn(usize, &[f64]) -> (f64, f64), wrong: &std::cell::Cell<bool>) -> Option<(f64, f64)> {
        let (a, b) = span(k, at);
        if a.is_nan() || b.is_nan() { return None; }
        let worst = std::cell::Cell::new(0.0f64);
        let g = |x: f64| {
            if wrong.get() { return f64::NAN; }
            let mut here = at.to_vec();
            here.push(x);
            if k + 1 == n { return leaf(&here); }
            match go(k + 1, &here, n, leaf, span, wrong) { Some((v, e)) => { worst.set(worst.get().max(e)); v } None => { wrong.set(true); f64::NAN } }
        };
        // The inner ones have to be better than what the outer one is asked for
        let tol = [1e-10, 1e-11, 1e-12, 1e-12][k.min(3)];
        let r = quad::integrate(&g, a, b, tol, if k == 0 { 1e-13 } else { 1e-14 }).ok()?;
        let wide = if a.is_finite() && b.is_finite() { (b - a).abs() } else { 1.0 };
        Some((r.value, r.error + worst.get() * wide))
    }
    let r = go(0, &[], xs.len(), &|at| { 
        quod_num::work::spend(cost);
        if let Some(v) = whole.run(at).map(|v: Vec<f64>| v[0]).filter(|v| v.is_finite()) { return v; }
        // Far out E^(-x^2) is too small for a machine number, and then there is none. Was it that, or was it too large?
        if at.iter().all(|x| x.abs() < 20.0) { return f64::NAN; }
        let (mut l, mut h, mut last) = (0.0, 1.0, f64::NAN);
        for _ in 0..24 {
            let m = (l + h) / 2.0;
            match whole.run(&at.iter().map(|x| x * m).collect::<Vec<f64>>()).map(|v: Vec<f64>| v[0]).filter(|v| v.is_finite()) { Some(v) => { last = v; l = m } None => h = m }
        }
        if last.abs() < 1e-200 { 0.0 } else { f64::NAN }
    }, &|k, at| (end(&limits[k][0], at), end(&limits[k][1], at)), &wrong);
    cx.spend(0)?;
    Ok(r.filter(|r| r.0.is_finite()))
}
/// NIntegrate over a region or several ranges.
pub fn decimals(cx: &mut Cx, f: &Expr, ps: &[Piece], xs: &[Expr]) -> F {
    let (mut v, mut e) = (0.0, 0.0);
    for p in ps {
        let g = xs.iter().zip(&p.at).fold(f.clone(), |g, (x, _)| at(&g, x, &Expr::sym(&format!("\u{1}{x}"))));
        let g = xs.iter().zip(&p.at).fold(g, |g, (x, w)| at(&g, &Expr::sym(&format!("\u{1}{x}")), w));
        let g = times(vec![g, p.unit.clone()]);
        let g = cx.glance(&g, 20_000_000)?.unwrap_or(g);
        let Some((a, b)) = nested(cx, &g, &p.ranges)? else { return cx.refuse(Kind::Undefined, "The quadrature did not settle: the integral may be infinite, or the function has no value or jumps somewhere in the range") };
        v += a;
        e += b;
    }
    if e > 1e-5 * v.abs().max(1e-3) { return cx.refuse(Kind::Undefined, format!("The quadrature gives about {v:.3}, but not surely enough to show digits")); }
    Ok(Found::Weak(Expr::real(crate::numbers::rounded(cx, "NIntegrate", v, e)), Basis::Machine))
}
pub fn boxed(ranges: Vec<(Expr, Expr, Expr)>) -> Piece {
    Piece { at: ranges.iter().map(|r| r.0.clone()).collect(), unit: int(1), ranges }
}
