//! Heat that has come to rest in a flat plate: every side is kept at a temperature or lets no heat through. A rectangle is
//! worked out by separation of variables, with an end that is known; any other shape on three meshes.
use crate::mesh::{self, inside, settled, tangled, three, to_rim, Mesh, Settled, P};
use crate::tool::*;
use quod_area::tables::{Column, Table};
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::PI;

const SIDES: [&str; 4] = ["bottom", "right", "top", "left"];
/// `HeatPlate[{20 cm, 10 cm}, {"left" -> 100 degC, "top" -> "insulated", ...}]`, or the corners against the clock and
/// a condition for each side, the first from the first corner to the second.
pub fn formed(e: &Expr) -> bool {
    let Some([size, c]) = e.args_of("HeatPlate") else { return false };
    let cond = |c: &Expr| c.as_str() == Some("insulated") || warmth(c).is_some() || number(c).is_some();
    let long = |x: &Expr| over(x, "m") || number(x).is_some_and(|x| x > 0.0);
    if !size.is_list() || !c.is_list() { return false }
    match size.args() {
        [] => c.args().iter().all(|r| named(r).is_some_and(|r| cond(r.1))),
        [w, h] if long(w) && long(h) => over(w, "m") == over(h, "m") && c.args().iter().all(|r| named(r).is_some_and(|r| cond(r.1))),
        p => p.len() > 2 && p.len() <= 40 && p.iter().all(|p| corner(p).is_some()) && c.args().iter().all(cond),
    }
}
fn named(r: &Expr) -> Option<(usize, &Expr)> {
    let r = r.args_of("Rule")?;
    Some((SIDES.iter().position(|s| r[0].as_str() == Some(s))?, &r[1]))
}
fn corner(p: &Expr) -> Option<P> {
    let [x, y] = p.args() else { return None };
    p.is_list().then_some(())?;
    if is(x, "m") && is(y, "m") { Some([si(x)?, si(y)?]) } else { Some([number(x)?, number(y)?]) }
}
pub fn said(e: &Expr) -> String {
    let [size, c] = e.args() else { return e.to_string() };
    let cond = |c: &Expr| if c.as_str() == Some("insulated") { "insulated".to_string() } else { format!("at {}", show(c)) };
    match size.args() {
        [w, h] => format!("plate {} wide and {} high, {}", show(w), show(h), c.args().iter().filter_map(named).map(|(k, c)| format!("{} {}", SIDES[k], cond(c))).collect::<Vec<_>>().join(", ")),
        [] => "plate of unknown size".into(),
        p => format!("plate with {} corners; its sides in turn {}", p.len(), c.args().iter().map(cond).collect::<Vec<_>>().join(", ")),
    }
}
struct Plate { c: Vec<P>, side: Vec<Option<f64>>, flat: bool, long: &'static str, warm: &'static str }
fn open(cx: &mut Cx, e: &Expr) -> R<Plate> {
    let Some([size, c]) = e.args_of("HeatPlate").filter(|_| formed(e)) else { return cx.refuse(No::Input, "Say how large the plate is and how warm its sides are: plate 20 x 10 cm, left side 100 C, other sides 20 C") };
    if size.args().is_empty() { return cx.refuse(No::Input, "Say how wide and how high the plate is, as in plate 20 x 10 cm: the temperature inside depends on its shape. A square one needs no size") }
    let flat = size.args().len() == 2;
    let p: Vec<P> = if flat { let v = |e: &Expr| si(e).or_else(|| number(e)).unwrap_or(1.0); let (w, h) = (v(&size.args()[0]), v(&size.args()[1])); vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]] } else { size.args().iter().filter_map(corner).collect() };
    let conds: Vec<Option<&Expr>> = if flat { (0..4).map(|k| c.args().iter().filter_map(named).filter(|r| r.0 == k).map(|r| r.1).last()).collect() } else { (0..p.len()).map(|k| c.args().get(k)).collect() };
    if c.args().len() > p.len() { return cx.refuse(No::Input, "There are more conditions than sides") }
    if let Some(k) = conds.iter().position(Option::is_none) {
        return cx.refuse(No::Input, if flat { say!("Say how warm the {side} side is kept, or that it is insulated: the temperature inside depends on every side", side = SIDES[k]) } else { say!("Side {k} has no condition. Give one for each side in turn: a temperature, or insulated", k = k + 1) });
    }
    let conds: Vec<&Expr> = conds.into_iter().flatten().collect();
    let warm: Vec<Option<(f64, &'static str)>> = conds.iter().map(|c| warmth(c).or_else(|| number(c).map(|x| (x, "")))).collect();
    let Some(first) = warm.iter().flatten().next() else { return cx.refuse(No::Undefined, "Every side is insulated, so the plate keeps the heat it has, and nothing here says how much that is") };
    if warm.iter().flatten().any(|w| w.1 != first.1) { return cx.refuse(No::Input, "Give all temperatures in the same unit") }
    let zero = match first.1 { "degC" => -273.15, "degF" => -459.67, "K" => 0.0, _ => f64::MIN };
    if warm.iter().flatten().any(|w| w.0 < zero) { return cx.refuse(No::Input, "Nothing is colder than the absolute zero, -273.15 °C") }
    if !flat && tangled(&p) { return cx.refuse(No::Input, "The line round these corners crosses or touches itself. Give them in the order in which one walks round the plate") }
    if !flat && mesh::area(&p) < 0.0 { return cx.refuse(No::Input, "Give the corners against the clock, so that every side has the plate on its left; the conditions follow the sides") }
    let long = size.args()[0].args_of("Quantity").or_else(|| size.args()[0].args().first()?.args_of("Quantity")).and_then(|q| q[1].as_str()).map_or("", |u| ["mm", "cm", "m", "in", "ft"].into_iter().find(|x| *x == u).unwrap_or("m"));
    Ok(Plate { c: p, side: warm.iter().map(|w| w.map(|w| w.0)).collect(), flat, long, warm: first.1 })
}
/// A side at 1 and the three others at 0, by separation of variables: `u` from 0 to 1 along the side, `v` the distance from it,
/// `h` how deep the plate is, both in lengths of the side. Terms are added until the rest is below 1e-14.
fn one_side(u: f64, v: f64, h: f64) -> f64 {
    let mut s = 0.0;
    let mut n = 1.0;
    while n * PI * v < 34.0 {
        let a = n * PI;
        // sinh(a (h - v))/sinh(a h) without large numbers
        s += 4.0 / a * (a * u).sin() * (-a * v).exp() * (1.0 - (-2.0 * a * (h - v)).exp()) / (1.0 - (-2.0 * a * h).exp());
        n += 2.0;
    }
    s
}
/// The temperature inside a rectangle, all sides given.
fn four(w: f64, h: f64, t: [f64; 4], p: P) -> f64 {
    let [x, y] = p;
    let far = [y / w, (w - x) / h, (h - y) / w, x / h];
    let f = |k: usize| match k { 0 => one_side(x / w, far[0], h / w), 1 => one_side(y / h, far[1], w / h), 2 => one_side(x / w, far[2], h / w), _ => one_side(y / h, far[3], w / h) };
    // Close to a side its own sum is long; the four together are 1, so that one follows from the others
    let k = (0..4).min_by(|a, b| far[*a].total_cmp(&far[*b])).unwrap_or(0);
    let parts = [0, 1, 2, 3].map(|j| if j == k { 0.0 } else { f(j) });
    t[k] + (0..4).map(|j| parts[j] * (t[j] - t[k])).sum::<f64>()
}
/// With insulated sides: a mirror on each of them gives a larger plate without them.
fn rectangle(w: f64, h: f64, t: &[Option<f64>], p: P) -> f64 {
    match (t[3], t[1], t[0], t[2]) {
        (Some(l), Some(r), Some(b), Some(o)) => four(w, h, [b, r, o, l], p),
        (None, None, Some(b), Some(o)) => b + (o - b) * p[1] / h,
        (Some(l), Some(r), None, None) => l + (r - l) * p[0] / w,
        (None, None, b, o) => b.or(o).unwrap_or(0.0),
        (l, r, None, None) => l.or(r).unwrap_or(0.0),
        (None, r, b, o) => rectangle(2.0 * w, h, &[b, r, o, r], [w + p[0], p[1]]),
        (l, None, b, o) => rectangle(2.0 * w, h, &[b, l, o, l], p),
        (l, r, None, o) => rectangle(w, 2.0 * h, &[o, r, o, l], [p[0], h + p[1]]),
        (l, r, b, None) => rectangle(w, 2.0 * h, &[b, r, b, l], p),
    }
}
fn fixed(m: &Mesh, side: &[Option<f64>]) -> Vec<Option<f64>> {
    // Where two sides of different warmth meet, the point between them has the mean
    let mut sum = vec![(0.0, 0.0); m.p.len()];
    for (e, s) in &m.rim { if let Some(t) = side[*s] { for (k, w) in e.iter().zip([1.0, 2.0, 1.0]) { sum[*k as usize].0 += w * t; sum[*k as usize].1 += w } } }
    sum.iter().map(|s| (s.1 > 0.0).then(|| s.0 / s.1)).collect()
}
fn place(cx: &mut Cx, p: &Plate, e: &Expr) -> R<P> {
    if e.as_str() == Some("middle") {
        let c = [0, 1].map(|k| { let v = |f: fn(f64, f64) -> f64| p.c.iter().map(|c| c[k]).reduce(f).unwrap_or(0.0); (v(f64::min) + v(f64::max)) / 2.0 });
        if !p.flat && !inside(&p.c, c) { return cx.refuse(No::Input, "The middle of this shape lies outside the plate. Say at which point, as in {1 m, 0.5 m}") }
        return Ok(c);
    }
    let Some(q) = corner(e) else { return cx.refuse(No::Input, "Give the place as two lengths from the lower left corner, {5 cm, 3 cm}") };
    let bare = number(&e.args()[0]).is_some();
    if bare && !p.long.is_empty() || !bare && p.long.is_empty() { return cx.refuse(No::Input, "Give the place in the same way as the size of the plate, both with a unit or both without one") }
    let size = p.c.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
    if !inside(&p.c, q) && to_rim(&p.c, q) > 1e-9 * size { return cx.refuse(No::Input, "This place is not on the plate. It is counted from the lower left corner, to the right and upwards") }
    Ok(q)
}
/// On a side the temperature is that of the side; at a corner between two different ones there is none.
fn on_side(cx: &mut Cx, p: &Plate, q: P) -> R<Option<f64>> {
    let size = p.c.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
    let t: Vec<f64> = (0..p.c.len()).filter(|k| mesh::far(p.c[*k], p.c[(k + 1) % p.c.len()], q).0 < 1e-9 * size).filter_map(|k| p.side[k]).collect();
    if t.windows(2).any(|w| w[0] != w[1]) { return cx.refuse(No::Undefined, "In this corner two sides of different temperature meet, so the temperature jumps here and has no value") }
    Ok(t.first().copied())
}
fn meshes(cx: &mut Cx, p: &Plate, keep: Option<P>) -> R<Vec<(Mesh, Vec<f64>)>> {
    cx.spend(30_000_000)?;
    let Some(m) = three(&p.c, keep, if p.flat { 7.0 } else { 9.0 }) else { return cx.refuse(No::Unsupported, "This shape is too narrow somewhere for the meshes that fit here. At most some ten thousand points can be worked out") };
    let mut out = vec![];
    for m in m { match m.spread(0.0, &fixed(&m, &p.side)) { Some(v) => out.push((m, v)), None => return cx.refuse(No::Unsupported, "The equations on this mesh did not settle") } }
    Ok(out)
}
fn three_values(m: &[(Mesh, Vec<f64>)], q: P) -> [f64; 3] {
    [0, 1, 2].map(|k| m[k].0.at(&m[k].1, q).unwrap_or(f64::NAN))
}
fn spread_of(p: &Plate) -> f64 {
    let t = || p.side.iter().flatten().copied();
    (t().fold(f64::MIN, f64::max) - t().fold(f64::MAX, f64::min)).max(1e-9)
}
const REST: &str = "Heat at rest: the sides have been kept like this for a long time, the plate is of one material, and nothing goes through its two faces. Which material does not matter then";
pub fn temperature(cx: &mut Cx, a: &[Expr]) -> R {
    let p = open(cx, &a[0])?;
    let q = place(cx, &p, &a[1])?;
    cx.rests_on(Basis::Machine);
    if let Some(t) = on_side(cx, &p, q)? { cx.note("This place is on a side, so it has the temperature of the side"); return done(list(vec![rule("temperature", of(near(t, 8), p.warm))])) }
    let size = spread_of(&p);
    let answer = if p.flat {
        cx.spend(200_000)?;
        cx.note("By separation of variables: a sum of sines for each side, with the terms left out below a millionth");
        Settled { value: rectangle(p.c[2][0], p.c[2][1], &p.side, q), off: 1e-6 * size, order: 0.0 }
    } else {
        let m = meshes(cx, &p, Some(q))?;
        let s = settled(three_values(&m, q), size);
        cx.note(say!("On three meshes of triangles, the finest with {n} points. The error is estimated from how much the three differ, and is no bound", n = m[2].0.p.len()));
        if s.order > 0.0 && s.order < 2.5 { cx.note("The shape has corners that point inwards or sides of different warmth that meet: heat flows there without limit, and the meshes settle more slowly") }
        s
    };
    cx.note(REST);
    let step = match p.warm { "degC" => "K", "degF" => "degF", u => u };
    done(list(vec![rule("temperature", of(sure(answer.value, answer.off), p.warm)), rule(if p.flat { "error below" } else { "error, estimated" }, if step == "degF" { text(&format!("{} °F", short(near(answer.off, 1).to_f64()))) } else { of(near(answer.off, 1), step) })]))
}
/// Three meshes, what each gives, and beside a rectangle the sum of sines.
pub fn check(cx: &mut Cx, a: &[Expr]) -> R {
    let p = open(cx, &a[0])?;
    let q = place(cx, &p, &a[1])?;
    if on_side(cx, &p, q)?.is_some() { return cx.refuse(No::Input, "This place is on a side, where the temperature is given. Choose one inside") }
    let m = meshes(cx, &p, Some(q))?;
    let v = three_values(&m, q);
    let s = settled(v, spread_of(&p));
    if s.order > 0.0 { cx.note(say!("From mesh to mesh the change shrinks by the factor {f}, so the order of convergence is {o}", f = Expr::rat(near(2f64.powf(s.order), 2)), o = Expr::rat(near(s.order, 2)))) } else { cx.note("The changes from mesh to mesh are too small or too uneven to read an order of convergence from them") }
    cx.note(say!("Where the three lead to: {t}", t = of(sure(s.value, s.off), p.warm)));
    if p.flat { cx.note(say!("Separation of variables gives {t}", t = of(near(rectangle(p.c[2][0], p.c[2][1], &p.side, q), 7), p.warm))) }
    cx.rests_on(Basis::Machine);
    let n = |f: &dyn Fn(&Mesh) -> usize| m.iter().map(|m| f(&m.0) as f64).collect::<Vec<_>>();
    let t = Table::new(vec![Column::floats("triangles", "", n(&|m| m.t.len())), Column::floats("points", "", n(&|m| m.p.len())), Column::floats("temperature", p.warm, v.iter().map(|x| near(*x, 7).to_f64()).collect())]);
    done(t.expr(cx)?)
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let p = open(cx, &a[0])?;
    let m = meshes(cx, &p, None)?;
    let (m, v) = &m[2];
    // Where the middle lies outside, the place that is farthest from every side is marked
    let q = match place(cx, &p, &text("middle")) { Err(_) if a[1].as_str() == Some("middle") => m.p.iter().copied().max_by(|a, b| to_rim(&p.c, *a).total_cmp(&to_rim(&p.c, *b))).unwrap_or(p.c[0]), _ => place(cx, &p, &a[1])? };
    let here = on_side(cx, &p, q)?.or_else(|| m.at(v, q)).unwrap_or(0.0);
    cx.note(REST);
    cx.rests_on(Basis::Machine);
    let label = format!("{} {}", short(near(here, 4).to_f64()), p.warm.replace("deg", "\u{b0}"));
    let conds: Vec<String> = p.side.iter().map(|s| s.map_or("insulated".into(), |t| format!("{} {}", short(t), p.warm.replace("deg", "\u{b0}")))).collect();
    let t = || p.side.iter().flatten().copied();
    let (lo, hi) = (t().fold(f64::MAX, f64::min), t().fold(f64::MIN, f64::max));
    done(paint(m, v, p.warm, 300, &|d, to, _| {
        let mut d = d;
        if p.flat { let [w, h] = to(p.c[2]); d = d.text([w / 2.0, -0.045], conds[0].as_str(), "dim", 0).text([w / 2.0, h + 0.04], conds[2].as_str(), "dim", 0) }
        let c = to(q);
        d.disc(c, 0.009, "ink").text([c[0] + 0.02, c[1] - 0.03], label.as_str(), "ink", 1).say(say!("The temperature in the plate, from {lo} to {hi}, with lines of equal temperature. At the marked place it is {t}", lo = of(near(lo, 6), p.warm), hi = of(near(hi, 6), p.warm), t = of(near(here, 4), p.warm)))
    }))
}

// ---------- as it is typed ----------

pub fn is_place(e: &Expr) -> bool {
    e.as_str() == Some("middle") || corner(e).is_some() && e.args().len() == 2
}
pub fn said_place(e: &Expr) -> String {
    match e.args() { [x, y] => format!("({}, {})", show(x), show(y)), _ => "the middle".into() }
}
/// "the middle", "(5, 3) cm", "(0.2, 0.3)".
pub fn read_place(t: &str) -> Option<Expr> {
    let toks = tokens(t)?;
    match &toks[..] {
        [T::Pt(x, y)] => Some(list(vec![Expr::rat(x.clone()), Expr::rat(y.clone())])),
        [T::Pt(x, y), T::Word(u)] if matches!(u.as_str(), "m" | "cm" | "mm" | "in" | "ft") => Some(list(vec![of(x.clone(), u), of(y.clone(), u)])),
        w => w.iter().all(|w| matches!(word(Some(w)), "the" | "middle" | "centre" | "center" | "in" | "at" | "very")).then(|| text("middle")).filter(|_| w.iter().any(|w| matches!(word(Some(w)), "middle" | "centre" | "center"))),
    }
}
enum Item { Side(Vec<usize>), Rest, Is(Expr) }
/// `plate 20 x 10 cm with the left side at 100 C and the others at 20 C`; "sides" beside top and bottom are left and right.
pub fn read(t: &str) -> Option<Expr> {
    if !signed(t, &["side", "edge", "top", "bottom", "left", "right", "insul"]) { return None }
    let t = quod_area::fold(t).replace("edge", "side").replace("everything else", "others").replace("the rest", "others").replace("remaining", "other").replace("all around", "all sides").replace("lower", "bottom").replace("upper", "top");
    let toks = tokens(&t)?;
    let mut size: Vec<Expr> = vec![];
    let (mut items, mut square, mut plate, mut points) = (vec![], false, false, vec![]);
    let mut k = 0;
    // A number behind "at" without a unit has that of the other temperatures
    let warm = toks.iter().find_map(|t| match t { T::Of(e) => warmth(e).map(|w| w.1), _ => None }).unwrap_or("");
    let mut bare = vec![];
    while k < toks.len() {
        let next = |j: usize| word(toks.get(k + j));
        match &toks[k] {
            T::Pt(x, y) => points.push((x.clone(), y.clone())),
            T::Num(n) => if next(1) == "x" || next(1) == "by" || k > 0 && matches!(word(toks.get(k - 1)), "x" | "by") { bare.push((size.len(), n.clone())); size.push(Expr::rat(n.clone())) } else if matches!(toks.get(k.wrapping_sub(1)), Some(T::Word(w)) if matches!(w.as_str(), "at" | "to" | "is" | "are" | "of" | "and" | "with" | "side" | "sides" | "others" | "other" | "top" | "bottom" | "left" | "right" | "held" | "kept")) { items.push(Item::Is(of(n.clone(), warm))) } else { return None },
            T::Of(e) if over(e, "m") => size.push(e.clone()),
            T::Of(e) if warmth(e).is_some() => items.push(Item::Is(e.clone())),
            T::Of(_) => return None,
            T::Word(w) => match w.as_str() {
                "left" => items.push(Item::Side(vec![3])), "right" => items.push(Item::Side(vec![1])), "top" => items.push(Item::Side(vec![2])), "bottom" => items.push(Item::Side(vec![0])),
                "other" | "others" => { items.push(Item::Rest); while matches!(word(toks.get(k + 1)), "side" | "sides" | "three" | "two" | "3" | "2") || matches!(toks.get(k + 1), Some(T::Num(_))) && word(toks.get(k + 2)) == "sides" { k += 1 } }
                "one" | "a" if next(1) == "side" || matches!(next(1), "hot" | "warm" | "cold" | "heated") && next(2) == "side" => items.push(Item::Side(vec![3])),
                "all" | "every" | "each" => items.push(Item::Rest),
                "sides" | "side" => { let before = word(toks.get(k.wrapping_sub(1))); if w == "sides" && !matches!(before, "all" | "other" | "left" | "right" | "top" | "bottom" | "four" | "of" | "its") { items.push(Item::Rest) } }
                "insulated" | "insulating" | "adiabatic" => items.push(Item::Is(text("insulated"))),
                "m" | "cm" | "mm" | "ft" if k > 0 && matches!(toks[k - 1], T::Pt(..)) => {}
                "square" => square = true,
                "plate" => plate = true,
                "x" | "by" | "a" | "an" | "the" | "with" | "of" | "and" | "is" | "are" | "at" | "to" | "on" | "held" | "kept" | "while" | "where" | "its" | "metal" | "steel" | "copper" | "aluminium" | "flat" | "thin" | "rectangular" | "wide" | "high" | "tall" | "long" | "hot" | "cold" | "warm" | "heated" | "cooled" | "temperature" | "but" | "whose" | "side's" | "corners" | "in" | "turn" | "four" | "one" | "if" => {}
                _ => return None,
            },
        }
        k += 1;
    }
    if !plate || items.is_empty() { return None }
    // Either every side is followed by its warmth, or every warmth by its side
    let mut set: Vec<(Vec<usize>, bool, Option<Expr>)> = vec![];
    if points.is_empty() {
        let first = matches!(items[0], Item::Is(_));
        if first { items.reverse() }
        let (mut now, mut rest) = (vec![], false);
        for i in items { match i { Item::Side(s) => now.extend(s), Item::Rest => rest = true, Item::Is(c) => { if now.is_empty() && !rest { return None } set.push((std::mem::take(&mut now), std::mem::take(&mut rest), Some(c))) } } }
        if !now.is_empty() || rest { return None }
    } else {
        // Corners: the conditions in turn
        let u = size.first().and_then(|e| e.args_of("Quantity")).and_then(|q| q[1].as_str()).map(String::from);
        if !size.is_empty() { return None }
        let unit = toks.iter().zip(toks.iter().skip(1)).filter(|(a, _)| matches!(a, T::Pt(..))).filter_map(|(_, b)| Some(word(Some(b))).filter(|w| matches!(*w, "m" | "cm" | "mm" | "in" | "ft"))).last().map(String::from).or(u).unwrap_or_default();
        let c: Vec<Expr> = items.into_iter().filter_map(|i| match i { Item::Is(e) => Some(e), _ => None }).collect();
        return Some(Expr::call("HeatPlate", vec![list(points.into_iter().map(|(x, y)| list(vec![of(x, &unit), of(y, &unit)])).collect()), list(c)])).filter(formed);
    }
    let mut cond: [Option<Expr>; 4] = Default::default();
    for (s, _, c) in &set { for k in s { if cond[*k].replace(c.clone()?).is_some() { return None } } }
    let mut rest = set.iter().filter(|s| s.1);
    if let Some(r) = rest.next() { for c in cond.iter_mut().filter(|c| c.is_none()) { *c = r.2.clone() } }
    if rest.next().is_some() { return None }
    if let Some(u) = size.iter().find_map(|e| e.args_of("Quantity").and_then(|q| q[1].as_str()).map(String::from)) { for (k, n) in bare { size[k] = of(n, &u) } }
    let size = match (size.len(), square) { (2, _) => size, (1, true) => vec![size[0].clone(), size[0].clone()], (0, true) => vec![of(1.into(), "m"), of(1.into(), "m")], (0, false) => vec![], _ => return None };
    let c = [3, 2, 1, 0].iter().filter_map(|k| Some(rule(SIDES[*k], cond[*k].clone()?))).collect();
    Some(Expr::call("HeatPlate", vec![list(size), list(c)])).filter(formed)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Against the sum of separation worked out with mpmath, and the meaning of a mirror.
    #[test]
    fn rectangles() {
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} {b}");
        near(four(1.0, 1.0, [0.0, 0.0, 0.0, 100.0], [0.5, 0.5]), 25.0);
        near(rectangle(1.0, 1.0, &[Some(3.0), Some(3.0), None, Some(3.0)], [0.2, 0.9]), 3.0);
        // The same point reached from two sides that swap
        near(four(2.0, 1.0, [0.0, 0.0, 7.0, 0.0], [0.3, 0.8]), four(2.0, 1.0, [7.0, 0.0, 0.0, 0.0], [0.3, 0.2]));
        near(four(2.0, 1.0, [0.0, 5.0, 0.0, 0.0], [1.999, 0.5]) + four(2.0, 1.0, [5.0, 0.0, 5.0, 5.0], [1.999, 0.5]), 5.0);
    }
}
