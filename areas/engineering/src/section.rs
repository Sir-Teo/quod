//! The shape of a cut through a bar: how much area it has and how it resists bending and twisting.
use crate::read::*;
use quod_area::draw::Picture;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// In metres. `x` is the usual way of bending, with the height up.
pub struct Section {
    pub area: Rat,
    pub ix: Rat,
    pub iy: Rat,
    pub wx: Rat,
    pub wy: Rat,
    /// Pi is in the figures, so they are rounded.
    pub round: bool,
}
const SHAPES: &[(&str, usize)] = &[("rectangle", 2), ("circle", 1), ("pipe", 2), ("box", 3), ("I", 4)];
fn sizes(e: &Expr) -> Option<(&str, Vec<Rat>)> {
    let (k, v) = e.args().split_first().filter(|_| e.is_list())?;
    let k = k.as_str()?;
    let n = SHAPES.iter().find(|s| s.0 == k)?.1;
    (v.len() == n && v.iter().all(|x| over(x, "m"))).then_some((k, v.iter().filter_map(si).collect()))
}
pub fn is_section(e: &Expr) -> bool {
    sizes(e).is_some()
}
pub fn of(e: &Expr) -> Option<Section> {
    let (k, v) = sizes(e)?;
    let (twelfth, half, two) = (Rat::frac(1, 12), Rat::frac(1, 2), int(2));
    let pi = Rat::from_f64(std::f64::consts::PI)?;
    let good = |x: &Rat| !x.is_neg() && !x.is_zero();
    let block = |b: &Rat, h: &Rat| &(b * &h.pow(3)) * &twelfth;
    let made = |area: Rat, ix: Rat, iy: Rat, b: &Rat, h: &Rat, round| { let (wx, wy) = (&ix / &(h * &half), &iy / &(b * &half)); Some(Section { area, ix, iy, wx, wy, round }) };
    match k {
        "rectangle" => made(&v[0] * &v[1], block(&v[0], &v[1]), block(&v[1], &v[0]), &v[0], &v[1], false),
        "circle" => { let i = &(&pi * &v[0].pow(4)) * &Rat::frac(1, 64); made(&(&pi * &v[0].pow(2)) * &Rat::frac(1, 4), i.clone(), i, &v[0], &v[0], true) }
        "pipe" => {
            let d = &v[0] - &(&v[1] * &two);
            if !good(&d) { return None }
            let i = &(&pi * &(&v[0].pow(4) - &d.pow(4))) * &Rat::frac(1, 64);
            made(&(&pi * &(&v[0].pow(2) - &d.pow(2))) * &Rat::frac(1, 4), i.clone(), i, &v[0], &v[0], true)
        }
        "box" => {
            let (b, h) = (&v[0] - &(&v[2] * &two), &v[1] - &(&v[2] * &two));
            if !good(&b) || !good(&h) { return None }
            made(&(&v[0] * &v[1]) - &(&b * &h), &block(&v[0], &v[1]) - &block(&b, &h), &block(&v[1], &v[0]) - &block(&h, &b), &v[0], &v[1], false)
        }
        // Height, width, web, flange, as such beams are named
        _ => {
            let (h, b, web, flange) = (&v[0], &v[1], &v[2], &v[3]);
            let inner = h - &(flange * &two);
            let side = b - web;
            if !good(&inner) || !good(&side) { return None }
            made(&(b * h) - &(&side * &inner), &block(b, h) - &block(&side, &inner), &(&block(flange, b) * &two) + &block(&inner, web), b, h, false)
        }
    }
}
pub fn said(e: &Expr) -> String {
    let a: Vec<String> = e.args().iter().map(show).collect();
    match e.args()[0].as_str() {
        Some("rectangle") => format!("a rectangle {} wide and {} high", a[1], a[2]),
        Some("circle") => format!("a circle {} across", a[1]),
        Some("pipe") => format!("a pipe {} across outside with a wall of {}", a[1], a[2]),
        Some("box") => format!("a box {} wide and {} high outside with a wall of {}", a[1], a[2], a[3]),
        Some("I") => format!("an I {} high and {} wide, with a web of {} and flanges of {}", a[1], a[2], a[3], a[4]),
        _ => e.to_string(),
    }
}
pub fn read(t: &str) -> Option<Expr> {
    let p = pieces(&format!(" {} ", quod_area::fold(t)).replace(" i-beam ", " ibeam ").replace(" i beam ", " ibeam ").replace(" h beam ", " ibeam ").replace(" h-beam ", " ibeam ").replace(" i section ", " ibeam ").replace(" i-section ", " ibeam ").replace(" i profile ", " ibeam "))?;
    let (groups, rest) = sides(&p)?;
    let mut shape = "";
    let (mut lone, mut wall, mut radius) = (vec![], None, false);
    for (k, x) in &rest {
        match x {
            Piece::Word(w) => match w.as_str() {
                "rectangle" | "rectangular" | "square" | "board" | "plank" | "joist" | "flat" => shape = if shape == "pipe" || shape == "box" { "box" } else { "rectangle" },
                "circle" | "circular" | "round" | "rod" | "solid" | "shaft" | "bolt" | "wire" => if shape != "pipe" && shape != "box" { shape = if w == "solid" && !shape.is_empty() { shape } else if w == "solid" { "" } else { "circle" } },
                "tube" | "pipe" | "tubing" | "hollow" => shape = if shape == "rectangle" { "box" } else if shape == "box" { "box" } else { "pipe" },
                "box" => shape = "box",
                "ibeam" => shape = "I",
                "radius" => radius = true,
                "wall" | "thickness" | "thick" => if let Some(j) = rest.iter().position(|r| r.0 == *k) {
                    let next = |j: Option<usize>| match j.and_then(|j| rest.get(j)) { Some((_, Piece::Of(e))) => Some(e.clone()), _ => None };
                    // "3 mm wall" before "wall thickness 3 mm"
                    wall = wall.or(next(j.checked_sub(1))).or(next(Some(j + 1))).or(next(Some(j + 2)));
                },
                "a" | "an" | "the" | "with" | "of" | "bar" | "beam" | "section" | "profile" | "diameter" | "dia" | "and" | "in" | "cross" | "cross-section" | "wide" | "high" | "side" | "sides" | "outer" | "outside" | "steel" | "wooden" => {}
                _ => return None,
            },
            Piece::Of(e) if over(e, "m") => lone.push(e.clone()),
            _ => return None,
        }
    }
    if groups.len() > 1 { return None }
    let mut v: Vec<Expr> = groups.into_iter().flatten().collect();
    if let Some(w) = &wall { let k = lone.iter().position(|x| x == w)?; lone.remove(k); }
    v.extend(lone);
    if radius && (shape == "circle" || shape.is_empty() && v.len() == 1) { shape = "circle"; let [n, u] = v.first()?.args() else { return None }; v[0] = rat(&n.as_rat()? * &int(2), u.as_str()?) } else if radius { return None }
    v.extend(wall);
    if shape.is_empty() { shape = match v.len() { 2 => "rectangle", 3 => "box", _ => return None } }
    if shape == "rectangle" && v.len() == 1 { v.push(v[0].clone()) }
    if shape == "pipe" && v.len() == 3 { shape = "box" }
    if shape == "box" && v.len() == 2 { v.insert(1, v[0].clone()) }
    Some(Expr::list([Expr::str(shape)].into_iter().chain(v).collect())).filter(is_section)
}
fn open(cx: &mut Cx, e: &Expr) -> R<Section> {
    match of(e) { Some(s) => { if s.round { cx.rests_on(Basis::Machine) } Ok(s) } None => cx.refuse(No::Input, "The walls are as thick as the whole shape, so nothing is left inside. Look at the sizes again") }
}
pub fn properties(cx: &mut Cx, a: &[Expr]) -> R {
    let s = open(cx, &a[0])?;
    let imperial = matches!(a[0].args()[1].args()[1].as_str(), Some("in" | "ft"));
    let u = |n: i32| if imperial { ["in", "in^2", "in^3", "in^4"][n as usize - 1] } else { ["mm", "cm^2", "cm^3", "cm^4"][n as usize - 1] };
    let q = |x: &Rat, n: i32| rat(figures(&per(x, u(n)), 5), u(n));
    let r = |i: &Rat| rat(near((&(i / &s.area)).to_f64().sqrt() / si(&rat(Rat::one(), u(1))).map_or(1.0, |x| x.to_f64()), 4), u(1));
    let mut out = vec![rule("area", q(&s.area, 2)), rule("second moment of area", q(&s.ix, 4)), rule("section modulus", q(&s.wx, 3)), rule("radius of gyration", r(&s.ix))];
    if s.ix != s.iy {
        out.extend([rule("second moment, bent sideways", q(&s.iy, 4)), rule("section modulus, bent sideways", q(&s.wy, 3)), rule("radius of gyration, sideways", r(&s.iy))]);
        cx.note(say!("Taken as {shape}, bent about its level middle line. Turned by a quarter it has the figures that are called sideways", shape = said(&a[0])));
    }
    if a[0].args()[0].as_str() == Some("box") || a[0].args()[0].as_str() == Some("I") { cx.note("Corners are taken as sharp. Rolled shapes have rounded ones, so the table of the maker differs a little") }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::list(out)))
}
pub fn second(cx: &mut Cx, a: &[Expr]) -> R {
    let s = open(cx, &a[0])?;
    let imperial = matches!(a[0].args()[1].args()[1].as_str(), Some("in" | "ft"));
    let u = if imperial { "in^4" } else { "cm^4" };
    if s.ix != s.iy { cx.note(say!("Taken as {shape}, bent about its level middle line. Sideways it is {y}", shape = said(&a[0]), y = rat(figures(&per(&s.iy, u), 5), u))) }
    Ok(Out::Done(rat(if s.round { figures(&per(&s.ix, u), 6) } else { per(&s.ix, u) }, u)))
}
pub fn modulus(cx: &mut Cx, a: &[Expr]) -> R {
    let s = open(cx, &a[0])?;
    let imperial = matches!(a[0].args()[1].args()[1].as_str(), Some("in" | "ft"));
    let u = if imperial { "in^3" } else { "cm^3" };
    if s.wx != s.wy { cx.note(say!("Taken as {shape}, bent about its level middle line. Sideways it is {y}", shape = said(&a[0]), y = rat(figures(&per(&s.wy, u), 5), u))) }
    Ok(Out::Done(rat(if s.round { figures(&per(&s.wx, u), 6) } else { per(&s.wx, u) }, u)))
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    open(cx, &a[0])?;
    let Some((k, v)) = sizes(&a[0]) else { return Ok(Out::Same) };
    let v: Vec<f64> = v.iter().map(Rat::to_f64).collect();
    let (w, h) = match k { "circle" | "pipe" => (v[0], v[0]), "I" => (v[1], v[0]), _ => (v[0], v[1]) };
    let big = w.max(h);
    let (w, h) = (w / big, h / big);
    let v: Vec<f64> = v.iter().map(|x| x / big).collect();
    let mut p = Picture::new([-0.95, 0.95], [-0.72, 0.72]);
    let block = |w: f64, h: f64| [[-w / 2.0, -h / 2.0], [w / 2.0, -h / 2.0], [w / 2.0, h / 2.0], [-w / 2.0, h / 2.0]];
    let ring = |d: f64| (0..=72).map(move |k| { let t = k as f64 * std::f64::consts::TAU / 72.0; [d / 2.0 * t.cos(), d / 2.0 * t.sin()] }).collect::<Vec<_>>();
    p = match k {
        "circle" => p.area(ring(1.0), "tint1").line(ring(1.0), "ink", 2.0),
        "pipe" => { let d = 1.0 - 2.0 * v[1]; p.area(ring(1.0), "tint1").area(ring(d), "ground").line(ring(1.0), "ink", 2.0).line(ring(d), "ink", 2.0) }
        "I" => {
            let (s, f) = (v[2] / 2.0, h / 2.0 - v[3]);
            let i = [[-w / 2.0, h / 2.0], [w / 2.0, h / 2.0], [w / 2.0, f], [s, f], [s, -f], [w / 2.0, -f], [w / 2.0, -h / 2.0], [-w / 2.0, -h / 2.0], [-w / 2.0, -f], [-s, -f], [-s, f], [-w / 2.0, f], [-w / 2.0, h / 2.0]];
            p.area(i, "tint1").line(i, "ink", 2.0)
        }
        _ => {
            let b = block(w, h);
            p = p.area(b, "tint1").line(b.into_iter().chain([b[0]]), "ink", 2.0);
            if k == "box" { let c = block(w - 2.0 * v[2], h - 2.0 * v[2]); p.area(c, "ground").line(c.into_iter().chain([c[0]]), "ink", 2.0) } else { p }
        }
    };
    let n = a[0].args();
    let (wide, high) = match k { "circle" | "pipe" => (&n[1], None), "I" => (&n[2], Some(&n[1])), _ => (&n[1], Some(&n[2])) };
    p = p.line([[-0.85, 0.0], [0.85, 0.0]], "series2", 1.2).text([0.0, -h / 2.0 - 0.1], show(wide), "ink", 0);
    if let Some(high) = high { p = p.text([w / 2.0 + 0.05, 0.12], show(high), "ink", 1) }
    Ok(Out::Done(p.say(say!("The cut through {shape}. The line across is the one about which it is bent: what lies far from it does most of the work", shape = said(&a[0]))).done()))
}
