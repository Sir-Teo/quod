//! Best shapes, numbers and prices, each from one square that cannot be below 0, and the picture of a plan with two letters.
use crate::plan::{letters, linear, number, solve, Lp, Plan};
use crate::read::{list, rule, tidy};
use quod_area::draw::Picture;
use quod_area::unit::quantity;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn done(v: Vec<Expr>) -> R {
    Ok(Out::Done(list(v)))
}
/// A size as its number and unit; a plain number has none.
fn size(cx: &Cx, e: &Expr) -> R<(Rat, String)> {
    match crate::read::price(e) { Some((n, u)) if !n.is_neg() && !n.is_zero() => Ok((n, u)), _ => cx.refuse(No::Input, "This needs a number above 0 that is written out") }
}
fn with(n: Rat, u: &str, power: usize) -> Expr {
    if u.is_empty() { tidy(&n) } else { quantity(tidy(&n), &if power == 1 { u.to_string() } else { format!("{u}^{power}") }) }
}
/// Four digits that count, for a size that is no fraction.
fn about(x: f64) -> Rat {
    let k = 10f64.powi(3 - x.abs().max(1e-300).log10().floor() as i32);
    Rat::parse(&format!("{}", (x * k).round() / k)).unwrap_or_else(Rat::zero)
}
/// `length` metres of fence around `pens` equal pens side by side, along a wall or not.
pub fn fence(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, u) = size(cx, &a[0])?;
    let Some(pens) = a[1].as_i64().filter(|n| (1..=1000).contains(n)) else { return cx.refuse(No::Input, "The number of pens goes from 1 to 1000") };
    let wall = a[2].is_sym("True");
    // Along the front run `front` fences, across it pens + 1: front x + (pens + 1) y = l
    let (front, across) = (Rat::from(if wall { 1 } else { 2 }), Rat::from(pens + 1));
    let half = &l * &Rat::frac(1, 2);
    let (x, y) = (&half / &front, &half / &across);
    let area = &x * &y;
    let mut out = vec![rule("largest area", with(area.clone(), &u, 2)), rule(if wall { "along the wall" } else { "length" }, with(x.clone(), &u, 1)), rule(if wall { "away from the wall" } else { "width" }, with(y.clone(), &u, 1))];
    if pens > 1 { out.push(rule("each pen", with(&area / &Rat::from(pens), &u, 2))) }
    if pens == 1 && !wall {
        cx.note("A square is the largest rectangle. A circle with the same length around it would hold about 27 % more");
    }
    cx.note(say!("Nothing is larger: with the side x, the area is {a} minus {k}(x - {b})^2, and a square is never below 0", a = with(area, &u, 2), k = Expr::str(Some(tidy(&(&front / &across)).to_string()).filter(|k| k != "1").map_or(String::new(), |k| k + " ")), b = with(x, &u, 1)));
    done(out)
}
pub fn product(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, u) = size(cx, &a[0])?;
    let Some(n) = a[1].as_i64().filter(|n| (2..=100).contains(n)) else { return cx.refuse(No::Input, "From 2 to 100 numbers can share a sum") };
    let one = &s / &Rat::from(n);
    let mut out = vec![rule("largest product", with(one.pow(n), &u, n as usize)), rule("each number", with(one.clone(), &u, 1))];
    if s.is_int() && !one.is_int() && u.is_empty() {
        // Whole numbers as equal as they can be
        let low = Rat::from(one.floor());
        let high = (&s - &(&low * &Rat::from(n))).to_i64().unwrap_or(0);
        out.push(rule("with whole numbers", tidy(&(&(&low + &Rat::one()).pow(high) * &low.pow(n - high)))));
        out.push(rule("these are", Expr::str((0..n).map(|k| tidy(&if k < high { &low + &Rat::one() } else { low.clone() }).to_string()).collect::<Vec<_>>().join(", "))));
    }
    cx.note("The numbers are not below 0. Nothing is larger: as long as two of them differ, their product grows when both become their mean");
    done(out)
}
/// Two sides of a known area with the least way around it.
pub fn least_sum(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, u) = size(cx, &a[0])?;
    if !u.is_empty() { return cx.refuse(No::Input, "This is about plain numbers") }
    let root = cx.value(&Expr::call("Sqrt", vec![tidy(&p)]))?;
    let sum = cx.value(&Expr::call("Times", vec![2.into(), root.clone()]))?;
    cx.note("The numbers are above 0. Nothing is smaller: the square of the sum is four times the product and the square of the difference");
    done(vec![rule("smallest sum", sum), rule("each number", root)])
}
fn volume(cx: &Cx, e: &Expr) -> R<f64> {
    let v = quod_area::unit::of(e).zip(quod_area::unit::unit("cm^3")).filter(|(u, c)| u.dim == c.dim).and_then(|(u, c)| Some(&(&number(&e.args()[0])? * &u.factor) / &c.factor)).map(|r| r.to_f64());
    match v.filter(|v| *v > 0.0 && v.is_finite()) { Some(v) => Ok(v), None => cx.refuse(No::Input, "A volume above 0 is needed, such as 330 ml") }
}
pub fn can(cx: &mut Cx, a: &[Expr]) -> R {
    let v = volume(cx, &a[0])?;
    let open = a[1].is_sym("True");
    let pi = std::f64::consts::PI;
    let r = (v / if open { pi } else { 2.0 * pi }).cbrt();
    let (h, s) = if open { (r, 3.0 * pi * r * r) } else { (2.0 * r, 6.0 * pi * r * r) };
    cx.rests_on(Basis::Machine);
    let cm = |x: f64, p: usize| with(about(x), "cm", p);
    cx.note(if open { "Without a lid the radius is as long as the height. Rounded to four digits, and without the seams" } else { "The height is as long as the can is wide. Rounded to four digits, and without the seams" });
    cx.note("Nothing is smaller: the surface is a sum of three parts whose product is fixed by the volume, and such a sum is least when they are equal");
    done(vec![rule("radius", cm(r, 1)), rule("height", cm(h, 1)), rule("surface", cm(s, 2))])
}
pub fn tray(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, q] = a[0].args() else { return cx.refuse(No::Input, "The sheet has two sides") };
    let ((p, u), (q, w)) = (size(cx, p)?, size(cx, q)?);
    if u != w { return cx.refuse(No::Input, "Both sides of the sheet need the same unit") }
    // The derivative 12 x^2 - 4 (p + q) x + p q is 0 there, and only once below half of the shorter side
    let d = &(&(&p * &p) - &(&p * &q)) + &(&q * &q);
    let root = |n: &quod_num::Int| { let r = n.to_f64().sqrt().round(); quod_num::Int::from(r as i64) };
    let (n, m) = (root(d.num()), root(d.den()));
    let exact = d.num().to_f64() < 1e15 && d.den().to_f64() < 1e15 && &n * &n == *d.num() && &m * &m == *d.den();
    let x = if exact { &(&(&p + &q) - &Rat::new(n, m)) / &Rat::from(6) } else { cx.rests_on(Basis::Machine); about((p.to_f64() + q.to_f64() - d.to_f64().sqrt()) / 6.0) };
    let two = Rat::from(2);
    let (l, b) = (&p - &(&two * &x), &q - &(&two * &x));
    let v = &(&l * &b) * &x;
    let v = if exact { v } else { about(v.to_f64()) };
    cx.note(if exact { "Squares are cut from the four corners and the sides folded up" } else { "Squares are cut from the four corners and the sides folded up. Rounded to four digits" });
    cx.note("The volume grows with the cut up to this place and falls behind it, up to half of the shorter side: its derivative has no other zero there");
    done(vec![rule("cut", with(x, &u, 1)), rule("volume", with(v, &u, 3)), rule("bottom", Expr::str(format!("{} by {}", crate::read::shown(&with(l, &u, 1)), crate::read::shown(&with(b, &u, 1)))))])
}
/// The price with the most profit where so many are sold at a price p: a - b p.
fn best_price(cx: &mut Cx, a: Rat, b: Rat, cost: Rat) -> R {
    let zero = Rat::zero();
    if b <= zero || a <= zero { return cx.refuse(No::Input, "The number that is sold has to fall when the price rises, as in 100 - 2 p") }
    let highest = &a / &b;
    if cost >= highest { return cx.refuse(No::Undefined, "At a price that covers the cost nobody buys, so no price brings a profit") }
    let p = &(&highest + &cost) * &Rat::frac(1, 2);
    let n = &a - &(&b * &p);
    let gain = &(&p - &cost) * &n;
    cx.note(say!("Nothing is better: the profit is {g} minus {b} (p - {p})^2, and a square is never below 0. It is a guess that sales go on along a straight line", g = tidy(&gain), b = tidy(&b), p = tidy(&p)));
    done(vec![rule("best price", tidy(&p)), rule("sold", tidy(&n)), rule(if cost.is_zero() { "revenue" } else { "profit" }, tidy(&gain))])
}
pub fn price(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].variables();
    let [x] = &v[..] else { return cx.refuse(No::Input, "The number that is sold is a formula with one letter, the price: 100 - 2 p") };
    let (Some((b, k)), Some(c)) = (linear(&a[0], std::slice::from_ref(x)), number(&a[1])) else { return cx.refuse(No::Unsupported, "Only a straight line is understood here, such as 100 - 2 p. For others ask for the maximum of the formula itself") };
    best_price(cx, k, -&b[0], c)
}
pub fn price_steps(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<Rat> = a.iter().filter_map(|e| crate::read::price(e).map(|p| p.0)).collect();
    let [sold, price, fewer, step, cost] = &v[..] else { return cx.refuse(No::Input, "This needs numbers that are written out") };
    if step.is_zero() { return cx.refuse(No::Input, "The step of the price cannot be 0") }
    let b = fewer / step;
    best_price(cx, sold + &(&b * price), b, cost.clone())
}
pub fn lot(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<Rat> = a.iter().filter_map(|e| crate::read::price(e).map(|p| p.0)).filter(|r| !r.is_neg() && !r.is_zero()).collect();
    let [year, order, keep] = &v[..] else { return cx.refuse(No::Input, "This needs three numbers above 0: how many a year, the cost of an order, and the cost of keeping one for a year") };
    let q2 = &(&(&Rat::from(2) * year) * order) / keep;
    let q = q2.to_f64().sqrt();
    // Of the whole numbers on both sides the cheaper one; the cost falls up to the root and rises behind it
    let cost = |n: &Rat| &(&(year / n) * order) + &(&(n * keep) * &Rat::frac(1, 2));
    let low = Rat::from((q.floor() as i64).max(1));
    let n = [low.clone(), &low + &Rat::one()].into_iter().min_by_key(|n| cost(n)).unwrap_or(low);
    let c = cost(&n);
    let c = (&(&c * &Rat::from(100)) + &Rat::frac(1, 2)).floor();
    cx.note("The cost of ordering falls and that of keeping rises with the size of an order; here their sum is least. It is supposed that as much is used every day and that nothing runs out. Rounded to cents and tenths");
    let tenth = |r: Rat| Rat::new((&(&r * &Rat::from(10)) + &Rat::frac(1, 2)).floor(), 10.into());
    done(vec![rule("order each time", tidy(&n)), rule("orders in a year", tidy(&tenth(year / &n))), rule("cost in a year", tidy(&Rat::new(c, 100.into())))])
}

// ---------- the picture of a plan ----------
type P = [f64; 2];
/// The part of a shape where a x + b y >= c.
fn cut(shape: &[P], a: f64, b: f64, c: f64) -> Vec<P> {
    let f = |p: &P| a * p[0] + b * p[1] - c;
    let mut out = vec![];
    for k in 0..shape.len() {
        let (p, q) = (shape[k], shape[(k + 1) % shape.len()]);
        let (u, v) = (f(&p), f(&q));
        if u >= 0.0 { out.push(p) }
        if (u > 0.0) != (v > 0.0) && u != v { let t = u / (u - v); out.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]) }
    }
    out
}
/// The same picture without a goal.
pub fn region(cx: &mut Cx, a: &[Expr]) -> R {
    picture(cx, &[Expr::from(0), a[0].clone(), Expr::bool(false)])
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let vars = letters(&a[0], &a[1]);
    let p = Plan::of(&a[0], &a[1], vars, a[2].is_sym("True")).filter(|p| p.vars.len() == 2 && !p.conds.is_empty());
    let Some(p) = p else { return cx.refuse(No::Unsupported, "A picture shows a plan with two letters where everything is linear") };
    let rows = p.rows();
    let best = match solve(cx, &p.c, &rows)? { Lp::Best(x, _) => (!p.c.iter().all(Rat::is_zero)).then_some(x), Lp::None(_) => return cx.refuse(No::Undefined, "Nothing keeps all the conditions, so there is nothing to draw"), Lp::Endless => None };
    // The corners: where two edges cross and everything else holds
    let mut corners: Vec<[Rat; 2]> = vec![];
    for i in 0..rows.len() {
        for j in i + 1..rows.len() {
            let (r, s) = (&rows[i], &rows[j]);
            let d = &(&r.a[0] * &s.a[1]) - &(&r.a[1] * &s.a[0]);
            if d.is_zero() { continue }
            let x = [&(&(&r.b * &s.a[1]) - &(&r.a[1] * &s.b)) / &d, &(&(&r.a[0] * &s.b) - &(&r.b * &s.a[0])) / &d];
            if crate::certify::holds(&rows, &x) && !corners.contains(&x) { corners.push(x) }
        }
    }
    let mut at: Vec<P> = corners.iter().map(|c| [c[0].to_f64(), c[1].to_f64()]).collect();
    at.extend(best.iter().map(|x| [x[0].to_f64(), x[1].to_f64()]));
    if at.is_empty() { return cx.refuse(No::Unsupported, "These conditions leave no corner that could be shown") }
    let range = |k: usize| { let (lo, hi) = at.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |s, p| (s.0.min(p[k]), s.1.max(p[k]))); let w = (hi - lo).max(hi.abs() * 0.2).max(1.0); [lo - 0.2 * w, hi + 0.3 * w] };
    let (x, y) = (range(0), range(1));
    let view = [[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]];
    let line = |a: f64, b: f64, c: f64| { let mut v: Vec<P> = vec![]; for k in 0..4 { let (p, q) = (view[k], view[(k + 1) % 4]); let (f, g) = (a * p[0] + b * p[1] - c, a * q[0] + b * q[1] - c); if (f > 0.0) != (g > 0.0) { let t = f / (f - g); v.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]) } } v };
    let f = |r: &crate::certify::Row| (r.a[0].to_f64(), r.a[1].to_f64(), r.b.to_f64());
    let mut shape = view.to_vec();
    for r in rows.iter().filter(|r| !r.equal) { let (a, b, c) = f(r); shape = cut(&shape, a, b, c) }
    let mut g = Picture::new(x, y).option("axes", Expr::bool(true)).option("stretch", Expr::bool(true));
    if shape.len() > 2 && !rows.iter().any(|r| r.equal) { g = g.area(shape, "tint1") }
    for (r, c) in rows.iter().zip(&p.conds) {
        let (a, b, k) = f(r);
        let l = line(a, b, k);
        if let [u, w] = l[..] {
            let top = if u[1] > w[1] { u } else { w };
            let low = if u[1] > w[1] { w } else { u };
            let axis = r.b.is_zero() && r.a.iter().any(Rat::is_zero);
            g = g.line([u, w], "series1", 1.5).mark(&c.said.to_string(), say!("the edge of {c}", c = c.said), None);
            if !axis { g = g.text([top[0] + 0.06 * (low[0] - top[0]), top[1] + 0.06 * (low[1] - top[1])], c.said.to_string(), "dim", if top[0] > (x[0] + x[1]) / 2.0 { -1 } else { 1 }) }
        }
    }
    for c in &corners { g = g.disc([c[0].to_f64(), c[1].to_f64()], 0.006 * (x[1] - x[0]), "ink") }
    let say = match &best {
        Some(b) => {
            let v = crate::certify::dot(&p.c, b);
            let l = line(p.c[0].to_f64(), p.c[1].to_f64(), v.to_f64());
            if l.len() == 2 { g = g.line(l, "series2", 2.0) }
            let q = [b[0].to_f64(), b[1].to_f64()];
            g = g.disc(q, 0.012 * (x[1] - x[0]), "series2").text([q[0] + 0.02 * (x[1] - x[0]), q[1] + 0.03 * (y[1] - y[0])], format!("({}, {}): {}", tidy(&b[0]), tidy(&b[1]), tidy(&p.value(&v))), "ink", 1);
            say!("What the conditions allow is coloured. The other line holds all points with the best value, {v}, and touches the area at {x}, {y}", v = tidy(&p.value(&v)), x = tidy(&b[0]), y = tidy(&b[1]))
        }
        None if p.c.iter().all(Rat::is_zero) => say!("What the conditions allow is coloured"),
        None => say!("What the conditions allow is coloured, and it goes on without end"),
    };
    Ok(Out::Done(g.say(say).done()))
}
