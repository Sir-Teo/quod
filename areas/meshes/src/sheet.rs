//! Stress in flat sheets that are pulled in their plane: beside a round hole, and in sheets of any shape.
use crate::mesh::{self, inside, mapped, settled, tangled, three, to_rim, turned, Mesh, Settled, P};
use crate::plate::is_place;
use crate::tool::*;
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::{FRAC_PI_2, PI};

const NO_LIMIT: &str = "What a part may carry is not decided here: that depends on the material, on how often the load comes back, and on safety factors";

// ---------- a round hole ----------

/// A quarter of a strip six times as long as wide with a hole; `a` is the radius in half widths. The sides are 0 at the
/// right of the hole, 1 the cut above it, 2 outside, 3 the cut beside it.
fn quarter(a: f64, n: usize) -> Mesh {
    const LONG: f64 = 3.0;
    let turn = (1.0 / LONG).atan();
    // Cells about as deep as wide at the hole
    let rows = ((LONG / a).ln() / FRAC_PI_2).ceil().max(1.0) as usize;
    turned(mapped(n, n * rows, &|s, t| {
        let w = if s <= 0.5 { turn * 2.0 * s } else { turn + (FRAC_PI_2 - turn) * (2.0 * s - 1.0) };
        let r = a * (if s <= 0.5 { LONG / w.cos() } else { 1.0 / w.sin() } / a).powf(t);
        [r * w.cos(), r * w.sin()]
    }))
}
fn pulled(a: f64, n: usize) -> Option<(Mesh, Vec<[f64; 3]>)> {
    let m = quarter(a, n);
    let mut f = vec![None; 2 * m.p.len()];
    for (e, s) in &m.rim { for k in e { if *s == 1 { f[2 * *k as usize] = Some(0.0) } if *s == 3 { f[2 * *k as usize + 1] = Some(0.0) } } }
    let u = m.sheet(0.3, &|s, n| if s == 2 && n[0] > 0.5 { [1.0, 0.0] } else { [0.0; 2] }, &f)?;
    let s = m.stress(0.3, &u);
    Some((m, s))
}
/// The largest stress beside the hole against the stress far away.
fn raised(a: f64) -> Option<Settled> {
    let mut v = [0.0; 3];
    for (v, n) in v.iter_mut().zip([6, 12, 24]) { *v = pulled(a, n)?.1[2 * n][0] }
    Some(settled(v, 3.0))
}
fn factor_of(cx: &mut Cx, a: &[Expr]) -> R<(Settled, f64)> {
    let (d, w) = (si(&a[0]).unwrap_or(0.0), si(&a[1]).unwrap_or(0.0));
    if d <= 0.0 || w <= 0.0 { return cx.refuse(No::Input, "The hole and the width have to be above 0") }
    let r = d / w;
    if r >= 1.0 { return cx.refuse(No::Input, "The hole is as wide as the plate or wider. The width of the hole comes first, then that of the plate") }
    if r > 0.8 { return cx.refuse(No::Unsupported, "So little is left beside this hole that the meshes here do not settle") }
    cx.rests_on(Basis::Machine);
    if r < 0.02 {
        cx.note("The hole is so small against the plate that the exact value for an endless plate is taken, 3 (Kirsch)");
        return Ok((Settled { value: 3.0, off: 0.01, order: 0.0 }, r));
    }
    cx.spend(30_000_000)?;
    let Some(s) = raised(r) else { return cx.refuse(No::Unsupported, "The equations on this mesh did not settle") };
    cx.note(say!("From three meshes of triangles; the error is estimated at {p}", p = of(near(100.0 * s.off / s.value, 1), "%")));
    Ok((s, r))
}
const HOLE: &str = "A round hole in the middle of a long flat plate that is pulled along its length, elastic, thin against the hole";
pub fn hole_factor(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, r) = factor_of(cx, a)?;
    cx.note(HOLE);
    done(list(vec![rule("against the stress far from the hole", of(sure(s.value, s.off), "")), rule("against the mean stress beside the hole", of(sure(s.value * (1.0 - r), s.off), ""))]))
}
pub fn hole_stress(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, r) = factor_of(cx, a)?;
    let p = si(&a[2]).unwrap_or(0.0) / 1e6;
    cx.note(HOLE);
    cx.note(NO_LIMIT);
    done(list(vec![rule("largest stress, at the edge of the hole", of(sure(s.value * p, s.off * p.abs()), "MPa")), rule("mean stress beside the hole", of(near(p / (1.0 - r), 4), "MPa")), rule("far from the hole", of(near(p, 4), "MPa"))]))
}
pub fn hole_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, w) = (si(&a[0]).unwrap_or(0.0), si(&a[1]).unwrap_or(0.0));
    let r = d / w;
    if !(0.05..=0.8).contains(&r) { return cx.refuse(No::Input, "For a picture the hole has to be between a twentieth and four fifths of the width of the plate") }
    cx.spend(30_000_000)?;
    let Some((m, s)) = pulled(r, 14) else { return cx.refuse(No::Unsupported, "The equations on this mesh did not settle") };
    // The quarter on all four sides of the hole, cut off where nothing changes any more
    let mut all = Mesh::default();
    let mut v = vec![];
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        let from = all.p.len() as u32;
        all.p.extend(m.p.iter().map(|p| [x * p[0], y * p[1]]));
        all.t.extend(m.t.iter().map(|t| t.map(|k| k + from)));
        all.rim.extend(m.rim.iter().filter(|e| e.1 != 1 && e.1 != 3).map(|e| (e.0.map(|k| k + from), e.1)));
        v.extend(s.iter().map(|s| s[0]));
    }
    // Straight sides stay where they are, only their length is less
    for p in &mut all.p { let r = p[0].hypot(p[1]); if r > 1.0 { p[0] *= 1.0 - 0.5 * ((p[0].abs() - 1.0).max(0.0) / 2.0).min(1.0) } }
    cx.note(HOLE);
    cx.rests_on(Basis::Machine);
    done(paint(&all, &v, "times", 320, &|d, _, _| d.say(say!("The stress along the pull, from left to right, against the stress far from the hole. It is largest above and below the hole; the two ends are drawn shorter than they are"))))
}

// ---------- any sheet ----------

/// `PulledSheet[{{0 mm, 0 mm}, ...}, {"fixed", "free", 10 MPa, {0 MPa, -2 MPa}}, {"E" -> ..., "nu" -> 0.3}]`
pub fn formed(e: &Expr) -> bool {
    let Some([c, s, o]) = e.args_of("PulledSheet") else { return false };
    let side = |e: &Expr| matches!(e.as_str(), Some("fixed" | "free" | "held")) || is(e, "Pa") || e.is_list() && e.args().len() == 2 && e.args().iter().all(|x| is(x, "Pa"));
    c.is_list() && s.is_list() && o.is_list() && (3..=40).contains(&c.args().len()) && c.args().len() == s.args().len()
        && c.args().iter().all(|p| p.is_list() && p.args().len() == 2 && p.args().iter().all(|x| is(x, "m"))) && s.args().iter().all(side)
        && o.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| match r[0].as_str() { Some("E") => over(&r[1], "Pa"), Some("nu") => number(&r[1]).is_some_and(|x| (0.0..0.5).contains(&x)), _ => false }))
}
pub fn said(e: &Expr) -> String {
    let [c, s, _] = e.args() else { return e.to_string() };
    let one = |e: &Expr| match (e.as_str(), e.args()) { (Some("held"), _) => "held, free to slide".to_string(), (Some(t), _) => t.into(), (_, [x, y]) if e.is_list() => format!("pulled by {} to the right and {} upwards", show(x), show(y)), _ => format!("pulled outwards by {}", show(e)) };
    format!("sheet with the corners {}; its sides in turn: {}", c.args().iter().map(|p| format!("({}, {})", show(&p.args()[0]), show(&p.args()[1]))).collect::<Vec<_>>().join(" "), s.args().iter().map(one).collect::<Vec<_>>().join(", "))
}
#[derive(Clone, Copy, PartialEq)]
enum Side { Fixed, Held, Pull(P), Out(f64) }
struct Sheet { c: Vec<P>, side: Vec<Side>, e: Option<f64>, nu: f64 }
fn open(cx: &mut Cx, e: &Expr) -> R<Sheet> {
    let Some([c, s, o]) = e.args_of("PulledSheet").filter(|_| formed(e)) else { return cx.refuse(No::Input, "Say how large the sheet is and what is done to its sides: sheet 100 x 50 mm, left side fixed, right side pulled with 10 MPa") };
    let c: Vec<P> = c.args().iter().filter_map(|p| Some([si(&p.args()[0])?, si(&p.args()[1])?])).collect();
    let side: Vec<Side> = s.args().iter().map(|e| match (e.as_str(), e.args()) { (Some("fixed"), _) => Side::Fixed, (Some("held"), _) => Side::Held, (Some(_), _) => Side::Pull([0.0; 2]), (_, [x, y]) if e.is_list() => Side::Pull([si(x).unwrap_or(0.0), si(y).unwrap_or(0.0)]), _ => Side::Out(si(e).unwrap_or(0.0)) }).collect();
    if tangled(&c) { return cx.refuse(No::Input, "The line round these corners crosses or touches itself. Give them in the order in which one walks round the sheet") }
    if mesh::area(&c) < 0.0 { return cx.refuse(No::Input, "Give the corners against the clock, so that every side has the sheet on its left") }
    let n = c.len();
    let along = |k: usize, i: usize| (c[k][i] - c[(k + 1) % n][i]).abs() < 1e-9 * (c[k][0] - c[(k + 1) % n][0]).hypot(c[k][1] - c[(k + 1) % n][1]);
    if (0..n).any(|k| side[k] == Side::Held && !along(k, 0) && !along(k, 1)) { return cx.refuse(No::Unsupported, "A side that is held but may slide has to be level or upright here") }
    let held = |i: usize| (0..n).any(|k| side[k] == Side::Held && along(k, i));
    if !side.contains(&Side::Fixed) && !(held(0) && held(1)) { return cx.refuse(No::Input, "Nothing holds this sheet, so it would fly away. Say which side is fixed") }
    let get = |k: &str| o.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() == Some(k)).map(|r| r[1].clone());
    let nu = get("nu").and_then(|e| number(&e));
    if nu.is_none() { cx.note("The narrowing across a pull is taken as 0.3 of the stretching, as in most metals; say nu = 0.45 for another one") }
    Ok(Sheet { c, side, e: get("E").as_ref().and_then(si), nu: nu.unwrap_or(0.3) })
}
/// Corners at which the stress has no limit, by the known exponents: free sides from a half turn on, a fixed side beside
/// another from about 60 degrees on, and a side that may slide as a mirror.
fn sharp(s: &Sheet) -> Vec<usize> {
    let n = s.c.len();
    (0..n).filter(|k| {
        let (a, b, d) = (s.c[(k + n - 1) % n], s.c[*k], s.c[(k + 1) % n]);
        let (u, v) = ([d[0] - b[0], d[1] - b[1]], [a[0] - b[0], a[1] - b[1]]);
        let w = (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).rem_euclid(2.0 * PI).to_degrees();
        let (x, y) = (s.side[(k + n - 1) % n], s.side[*k]);
        let count = |z: Side| (x == z) as u8 + (y == z) as u8;
        w > match (count(Side::Fixed), count(Side::Held)) { (2, _) | (0, 0) => 180.1, (1, 1) | (0, 1 | 2) => 90.1, _ => 60.0 }
    }).collect()
}
type Moves = [Vec<f64>; 2];
fn solve(cx: &mut Cx, s: &Sheet, keep: Option<P>) -> R<Vec<(Mesh, Moves)>> {
    cx.spend(30_000_000)?;
    let Some(m) = three(&s.c, keep, 6.0).filter(|m| 2 * m[2].p.len() <= mesh::MOST) else { return cx.refuse(No::Unsupported, "This shape is too narrow somewhere for the meshes that fit here") };
    let n = s.c.len();
    let mut out = vec![];
    for m in m {
        let mut f = vec![None; 2 * m.p.len()];
        for (e, k) in &m.rim { for p in e { let p = 2 * *p as usize; match s.side[*k] {
            Side::Fixed => { f[p] = Some(0.0); f[p + 1] = Some(0.0) }
            Side::Held => { let up = (s.c[*k][0] - s.c[(k + 1) % n][0]).abs() < (s.c[*k][1] - s.c[(k + 1) % n][1]).abs(); f[p + !up as usize] = Some(0.0) }
            _ => {}
        } } }
        match m.sheet(s.nu, &|k, n| match s.side[k] { Side::Pull(p) => p, Side::Out(p) => n.map(|x| p * x), _ => [0.0; 2] }, &f) { Some(u) => out.push((m, u)), None => return cx.refuse(No::Unsupported, "The equations on this mesh did not settle") }
    }
    Ok(out)
}
fn place(cx: &mut Cx, s: &Sheet, e: &Expr) -> R<P> {
    let q = if e.as_str() == Some("middle") { [0, 1].map(|k| { let v = |f: fn(f64, f64) -> f64| s.c.iter().map(|c| c[k]).reduce(f).unwrap_or(0.0); (v(f64::min) + v(f64::max)) / 2.0 }) } else {
        let v: Vec<f64> = e.args().iter().filter_map(si).collect();
        let [x, y] = v[..] else { return cx.refuse(No::Input, "Give the place as two lengths, {50 mm, 10 mm}") };
        [x, y]
    };
    let size = s.c.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
    if !is_place(e) || !inside(&s.c, q) && to_rim(&s.c, q) > 1e-9 * size { return cx.refuse(No::Input, "This place is not on the sheet") }
    Ok(q)
}
const THIN: &str = "A thin flat sheet that is pulled only in its plane, elastic, with small movements";
fn mises(s: [f64; 3]) -> f64 {
    (s[0] * s[0] - s[0] * s[1] + s[1] * s[1] + 3.0 * s[2] * s[2]).sqrt()
}
pub fn stress(cx: &mut Cx, a: &[Expr]) -> R {
    let s = open(cx, &a[0])?;
    let q = place(cx, &s, &a[1])?;
    let size = s.c.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
    let bad = sharp(&s);
    if bad.iter().any(|k| (s.c[*k][0] - q[0]).hypot(s.c[*k][1] - q[1]) < 1e-6 * size) { return cx.refuse(No::Undefined, "At this corner the stress has no limit: it grows with every finer mesh. Ask for a place a little away from it, or take into account how round the corner is") }
    let m = solve(cx, &s, Some(q))?;
    let load = s.side.iter().map(|s| match s { Side::Pull(p) => p[0].hypot(p[1]), Side::Out(p) => p.abs(), _ => 0.0 }).fold(0.0, f64::max).max(1e-300);
    let v: Vec<[f64; 3]> = m.iter().map(|(m, u)| { let t = m.stress(s.nu, u); [0, 1, 2].map(|k| m.at(&t.iter().map(|t| t[k]).collect::<Vec<_>>(), q).unwrap_or(f64::NAN)) }).collect();
    let r = [0, 1, 2].map(|k| settled([v[0][k], v[1][k], v[2][k]], load));
    let off = r.iter().map(|r| r.off).fold(1e-6 * load, f64::max);
    cx.note(THIN);
    if !bad.is_empty() { cx.note(say!("At {n} of its corners the stress has no limit, by the sharp corners or where a fixed side ends; the values here are for the place that was asked for", n = bad.len())) }
    cx.note(NO_LIMIT);
    cx.rests_on(Basis::Machine);
    let p = |x: f64| of(sure(x / 1e6, off / 1e6), "MPa");
    done(list(vec![rule("to the right", p(r[0].value)), rule("upwards", p(r[1].value)), rule("shear", p(r[2].value)), rule("as one number (von Mises)", p(mises([r[0].value, r[1].value, r[2].value]))), rule("error, estimated", of(near(off / 1e6, 1), "MPa"))]))
}
pub fn movement(cx: &mut Cx, a: &[Expr]) -> R {
    let s = open(cx, &a[0])?;
    let q = place(cx, &s, &a[1])?;
    let Some(e) = s.e else { return cx.refuse(No::Input, "Say how stiff the material is, such as E = 210 GPa for steel") };
    let m = solve(cx, &s, Some(q))?;
    let v: Vec<P> = m.iter().map(|(m, u)| [0, 1].map(|k| m.at(&u[k], q).unwrap_or(f64::NAN) / e)).collect();
    let most = m[2].1.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs())) / e;
    let r = [0, 1].map(|k| settled([v[0][k], v[1][k], v[2][k]], most.max(1e-300)));
    let off = r[0].off.max(r[1].off).max(1e-6 * most);
    let u = if most < 1e-4 { "um" } else { "mm" };
    let f = factor(u);
    cx.note(THIN);
    cx.rests_on(Basis::Machine);
    done(list(vec![rule("to the right", of(sure(r[0].value / f, off / f), u)), rule("upwards", of(sure(r[1].value / f, off / f), u)), rule("error, estimated", of(near(off / f, 1), u))]))
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let s = open(cx, &a[0])?;
    let m = solve(cx, &s, None)?;
    let (m, u) = &m[1];
    let mut v: Vec<f64> = m.stress(s.nu, u).into_iter().map(|t| mises(t) / 1e6).collect();
    let bad = sharp(&s);
    if !bad.is_empty() {
        // What a mesh shows at such a corner is the size of its triangles and nothing else
        let size = s.c.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
        let away = |p: P| bad.iter().all(|k| (s.c[*k][0] - p[0]).hypot(s.c[*k][1] - p[1]) > 0.08 * size);
        let top = m.p.iter().zip(&v).filter(|(p, _)| away(**p)).map(|(_, v)| *v).fold(0.0, f64::max);
        v.iter_mut().for_each(|v| *v = v.min(top));
        cx.note("At the marked corners the stress has no limit, so the colours end at the largest value a little away from them");
    }
    cx.note(THIN);
    cx.rests_on(Basis::Machine);
    done(paint(m, &v, "MPa", 300, &|mut d, to, _| {
        for k in &bad { d = d.circle(to(s.c[*k]), 0.02, "bad", 2.0) }
        d.say(say!("The stress in the sheet as one number (von Mises), with lines of equal stress; its largest movement is not drawn"))
    }))
}

// ---------- as it is typed ----------

/// `sheet 100 x 50 mm, left side fixed, right side pulled with 10 MPa`; or its corners with a condition for each side.
pub fn read(t: &str) -> Option<Expr> {
    if !signed(t, &["fixed", "clamped", "welded", "glued", "slid"]) { return None }
    let t = quod_area::fold(t).replace("edge", "side").replace("clamped", "fixed").replace("welded", "fixed").replace("glued", "fixed").replace("lower", "bottom").replace("upper", "top").replace("poisson's ratio", "nu").replace("poisson ratio", "nu").replace("young's modulus", "e").replace(" end", " side");
    let toks = tokens(&t)?;
    let (mut size, mut points, mut turn): (Vec<Expr>, Vec<Expr>, Vec<Expr>) = (vec![], vec![], vec![]);
    let mut side: [Option<Expr>; 4] = Default::default();
    let (mut more, mut thing) = (vec![], false);
    let unit = toks.iter().enumerate().find_map(|(k, t)| match t { T::Of(e) if over(e, "m") => e.args()[1].as_str().map(String::from), T::Word(w) if k > 0 && matches!(toks[k - 1], T::Pt(..)) && matches!(w.as_str(), "mm" | "cm" | "m" | "in") => Some(w.clone()), _ => None })?;
    let (mut now, mut way, mut k): (Option<usize>, i32, usize) = (None, 0, 0);
    while k < toks.len() {
        let mut put = |e: Expr, now: &mut Option<usize>| match now.take() { Some(s) => side[s].replace(e).is_none(), None => { turn.push(e); true } };
        match &toks[k] {
            T::Pt(x, y) => points.push(list(vec![of(x.clone(), &unit), of(y.clone(), &unit)])),
            T::Num(n) => match word(toks.get(k.wrapping_sub(1))) { "nu" => more.push(rule("nu", Expr::rat(n.clone()))), _ => size.push(of(n.clone(), &unit)) },
            T::Of(e) if over(e, "m") => size.push(e.clone()),
            T::Of(e) if is(e, "Pa") => {
                if word(toks.get(k.wrapping_sub(1))) == "e" { more.push(rule("E", e.clone())); k += 1; continue }
                let zero = of(quod_num::Rat::zero(), e.args()[1].as_str()?);
                let minus = |e: &Expr| Some(of(-&e.args()[0].as_rat()?, e.args()[1].as_str()?));
                // The way can stand behind the number: 5 MPa down
                let after = match word(toks.get(k + 1)) { "down" | "downwards" => 1, "up" | "upwards" => 2, _ => 0 };
                let v = match if after > 0 { k += 1; after } else { way } { 1 => list(vec![zero, minus(e)?]), 2 => list(vec![zero, e.clone()]), 3 => minus(e)?, _ => e.clone() };
                way = 0;
                if !put(v, &mut now) { return None }
            }
            T::Of(_) => return None,
            T::Word(w) => match w.as_str() {
                "left" => now = Some(3), "right" => now = Some(1), "top" => now = Some(2), "bottom" => now = Some(0),
                "fixed" | "free" => {
                    // "fixed at the left side"
                    if now.is_none() { let j = (k + 1..(k + 4).min(toks.len())).find_map(|j| ["bottom", "right", "top", "left"].iter().position(|s| *s == word(toks.get(j))).map(|s| (j, s))); if let Some((j, s)) = j { now = Some(s); k = j } }
                    if !put(text(w), &mut now) { return None }
                }
                "sliding" | "slides" => if !put(text("held"), &mut now) { return None },
                "down" | "downwards" => way = 1, "up" | "upwards" => way = 2, "pushed" | "pressed" => way = 3, "pulled" | "loaded" | "stretched" => {
                    if now.is_none() { let j = (k + 1..(k + 5).min(toks.len())).find_map(|j| ["bottom", "right", "top", "left"].iter().position(|s| *s == word(toks.get(j))).map(|s| (j, s))); if let Some((j, s)) = j {
                        now = Some(s);
                        // "pulled down at the right"
                        for w in &toks[k + 1..j] { match word(Some(w)) { "down" | "downwards" => way = 1, "up" | "upwards" => way = 2, _ => {} } }
                        k = j;
                    } }
                }
                "sheet" | "plate" | "panel" => thing = true,
                "x" | "by" | "a" | "an" | "the" | "with" | "of" | "and" | "is" | "are" | "at" | "on" | "side" | "sides" | "steel" | "aluminium" | "metal" | "thin" | "flat" | "corners" | "e" | "nu" | "its" | "in" | "turn" | "that" | "to" | "outwards" | "rectangular" | "mm" | "cm" | "m" => {}
                _ => return None,
            },
        }
        k += 1;
    }
    if !thing || now.is_some() { return None }
    let sides = if points.is_empty() {
        let [w, h] = &size[..] else { return None };
        if !turn.is_empty() || side.iter().all(Option::is_none) { return None }
        let z = of(quod_num::Rat::zero(), w.args()[1].as_str()?);
        points = [[&z, &z], [w, &z], [w, h], [&z, h]].map(|p| list(p.map(Expr::clone).to_vec())).to_vec();
        side.into_iter().map(|s| s.unwrap_or_else(|| text("free"))).collect()
    } else if size.is_empty() && side.iter().all(Option::is_none) { turn } else { return None };
    Some(Expr::call("PulledSheet", vec![list(points), list(sides), list(more)])).filter(formed)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Against a sum of complex potentials that fits the conditions at the border by least squares (mpmath, no mesh):
    /// 3.0361, 3.3744 and 4.346 for holes of 0.1, 0.3 and 0.5 of the width.
    #[test]
    fn holes() {
        for (r, k, near) in [(0.1, 3.0361, 0.01), (0.3, 3.3744, 0.01), (0.5, 4.346, 0.02)] {
            let s = raised(r).expect("solved");
            assert!((s.value - k).abs() < near && (s.value - k).abs() < 1.5 * s.off + 0.003, "{r}: {} +- {}", s.value, s.off);
        }
    }
}
