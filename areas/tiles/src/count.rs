//! Things to count: frames of ten, blocks for hundreds, tens and ones, rows and columns, tallies, bonds, coins.
use crate::kit::*;
use quod_area::draw::{Picture, Way};
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;

// ---------- frames of ten ----------
/// `{8}` or `{8, 5}`: full counters, and rings for the second number.
pub fn is_counters(e: &Expr) -> bool {
    e.is_list() && (1..=2).contains(&e.len()) && (0..e.len()).all(|k| e.at(k).and_then(|x| x.as_i64()).is_some_and(|x| (0..=50).contains(&x)))
}
/// 8, 8 + 5, 8 and 5
pub fn counters(t: &str) -> Option<Expr> {
    let v = fold(t.trim()).split('+').flat_map(|p| p.split(" and ")).flat_map(|p| p.split(" plus ")).map(|p| p.trim().parse::<i64>().ok()).collect::<Option<Vec<_>>>()?;
    let e = ints(&v);
    is_counters(&e).then_some(e)
}
pub fn ten_frames(v: &[i64]) -> Picture {
    let n: i64 = v.iter().sum();
    let frames = ((n + 9) / 10).max(if v.len() > 1 { 2 } else { 1 });
    let (cell, across) = if frames == 1 { (12.0, 1) } else { (8.6, 2) };
    let wide = 5.0 * cell;
    let rows = (frames + across - 1) / across;
    let top = rows as f64 * (2.0 * cell + 4.0) + 7.0;
    let mut p = Picture::new([0.0, 100.0], [0.0, top]);
    let left = |f: i64| if across == 1 { 20.0 } else { 4.0 + (f % 2) as f64 * (wide + 6.0) };
    for k in 0..frames * 10 {
        let (f, i) = (k / 10, k % 10);
        let (x, y) = (left(f) + (i % 5) as f64 * cell, top - 1.0 - (f / across) as f64 * (2.0 * cell + 4.0) - (i / 5 + 1) as f64 * cell);
        p = p.frame([x, y], [x + cell, y + cell], 1.5);
        let c = [x + cell / 2.0, y + cell / 2.0];
        if k < v[0] { p = p.disc(c, cell * 0.36, "series1").name("counter", k as usize + 1, say!("Counter {k}", k = k + 1)); } else if k < n { p = p.circle(c, cell * 0.36, "series2", 3.0).name("counter", k as usize + 1, say!("Counter {k}, of the second number", k = k + 1)); }
    }
    let t = if let [a, b] = v { format!("{a} + {b} = {n}") } else { format!("{n}") };
    let t = if n % 10 > 0 && v.len() == 1 { format!("{t}, and {} more make {}", 10 - n % 10, (n / 10 + 1) * 10) } else { t };
    p = p.text([50.0, 1.5], t.clone(), "ink", 0);
    p = match v {
        [a, b] => p.dial("first number", *a, [0, 20.max(*a)], &[("#", list(vec![v_(), int(*b)]))]).dial("second number", *b, [0, 20.max(*b)], &[("#", list(vec![int(*a), v_()]))]),
        _ => p.dial("counters", n, [0, 20.max(n)], &[("#", list(vec![v_()]))]),
    };
    p.say(say!("{f} with 10 places each: {t}", f = many(frames, "frame"), t))
}
fn v_() -> Expr {
    v()
}
pub fn ten_frame(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(40_000)?;
    let v: Vec<i64> = (0..a[0].len()).filter_map(|k| a[0].at(k)?.as_i64()).collect();
    Ok(Out::Done(ten_frames(&v).done()))
}

// ---------- blocks ----------
struct Unit { u: f64 }
impl Unit {
    /// A rod of ten.
    fn ten(&self, mut p: Picture, x: f64, y: f64, n: usize) -> Picture {
        p = p.area([[x, y], [x + self.u, y], [x + self.u, y + 10.0 * self.u], [x, y + 10.0 * self.u]], "tint1");
        for k in 1..10 { p = p.line([[x, y + self.u * k as f64], [x + self.u, y + self.u * k as f64]], "dim", 1.0); }
        p.frame([x, y], [x + self.u, y + 10.0 * self.u], 1.5).name("ten", n, "A ten")
    }
    fn one(&self, p: Picture, x: f64, y: f64, n: usize) -> Picture {
        p.area([[x, y], [x + self.u, y], [x + self.u, y + self.u], [x, y + self.u]], "tint4").frame([x, y], [x + self.u, y + self.u], 1.5).name("one", n, "A one")
    }
    fn hundred(&self, mut p: Picture, x: f64, y: f64, n: usize) -> Picture {
        let s = 10.0 * self.u;
        p = p.area([[x, y], [x + s, y], [x + s, y + s], [x, y + s]], "tint2");
        for k in 1..10 { let t = self.u * k as f64; p = p.line([[x, y + t], [x + s, y + t]], "dim", 1.0).line([[x + t, y], [x + t, y + s]], "dim", 1.0); }
        p.frame([x, y], [x + s, y + s], 1.5).name("hundred", n, "A hundred")
    }
}
pub fn places(n: i64) -> String {
    let v = [(n / 100, "hundred"), (n / 10 % 10, "ten"), (n % 10, "one")];
    let t: Vec<String> = v.iter().filter(|x| x.0 > 0).map(|x| many(x.0, x.1)).collect();
    if t.is_empty() { "0 ones".into() } else { joined(&t) }
}
/// 0 to 999 in hundreds, tens and ones.
pub fn blocks(n: i64) -> Picture {
    let (h, t, o) = (n / 100, n / 10 % 10, n % 10);
    let b = Unit { u: if h == 0 { 3.0 } else { 1.6 } };
    let s = 10.0 * b.u;
    let rows = (h + 4) / 5;
    let low = if t + o > 0 || h == 0 { s + 3.0 } else { 0.0 };
    let top = rows as f64 * (s + 3.0) + low + 7.0;
    let mut p = Picture::new([0.0, 100.0], [0.0, top]);
    for k in 0..h { p = b.hundred(p, 3.0 + (k % 5) as f64 * (s + 3.0), top - 1.0 - (k / 5 + 1) as f64 * (s + 3.0) + 3.0, k as usize + 1); }
    let mut x = 3.0;
    for k in 0..t { p = b.ten(p, x, 7.0, k as usize + 1); x += b.u + 2.0; }
    x += 3.0;
    for k in 0..o { p = b.one(p, x + (k / 5) as f64 * (b.u + 2.0), 7.0 + (k % 5) as f64 * (b.u + 1.2), k as usize + 1); }
    p.text([50.0, 1.5], format!("{n} = {}", places(n)), "ink", 0)
        .dial("hundreds", h, [0, 9], &[("#", plus(call("Times", vec![int(100), v()]), n - 100 * h))]).dial("tens", t, [0, 9], &[("#", plus(call("Times", vec![int(10), v()]), n - 10 * t))]).dial("ones", o, [0, 9], &[("#", plus(v(), n - o))])
        .say(say!("Blocks for {n}: {t}", n, t = places(n)))
}
/// Rods and cubes from the left, ones in columns of five; `gone` of each are crossed out.
fn heap(mut p: Picture, y: f64, hundreds: i64, tens: i64, ones: i64, gone: [i64; 2], from: [usize; 2]) -> Picture {
    let b = Unit { u: 2.6 };
    let mut x = 3.0;
    for k in 0..hundreds { p = b.hundred(p, x, y, k as usize + 1); x += 10.0 * b.u + 3.0; }
    let cross = |p: Picture, a: P, c: P| p.line([a, c], "bad", 2.0).line([[a[0], c[1]], [c[0], a[1]]], "bad", 2.0);
    for k in 0..tens {
        p = b.ten(p, x, y, from[0] + k as usize + 1);
        if k >= tens - gone[0] { p = cross(p, [x, y], [x + b.u, y + 10.0 * b.u]); }
        x += b.u + 1.0;
    }
    x += 3.0;
    for k in 0..ones {
        let a = [x + (k / 5) as f64 * (b.u + 1.4), y + (k % 5) as f64 * (b.u + 1.4)];
        p = b.one(p, a[0], a[1], from[1] + k as usize + 1);
        if k >= ones - gone[1] { p = cross(p, a, [a[0] + b.u, a[1] + b.u]); }
    }
    p
}
/// What is there after each step of a + b: hundreds, tens, ones, and what was done.
pub fn sum_steps(a: i64, b: i64) -> Vec<([i64; 3], String)> {
    let (t, o) = (a / 10 + b / 10, a % 10 + b % 10);
    let mut v = vec![([0, t, o], format!("Together: {} and {}", many(t, "ten"), many(o, "one")))];
    let (mut h, mut t, mut o) = (0, t, o);
    if o > 9 { t += 1; o -= 10; v.push(([h, t, o], "Ten ones are changed into one ten".into())); }
    if t > 9 { h += 1; t -= 10; v.push(([h, t, o], "Ten tens are changed into one hundred".into())); }
    v
}
pub fn blocks_sum(a: i64, b: i64, step: i64) -> Picture {
    let v = sum_steps(a, b);
    let last = v.len() as i64;
    let step = step.clamp(0, last);
    let mut p = Picture::new([0.0, 100.0], [0.0, if step == 0 { 70.0 } else { 41.0 }]);
    let t = if step == 0 {
        p = heap(p, 41.0, 0, a / 10, a % 10, [0, 0], [0, 0]).text([97.0, 52.0], a.to_string(), "ink", -1);
        p = heap(p, 8.0, 0, b / 10, b % 10, [0, 0], [(a / 10) as usize, (a % 10) as usize]).text([97.0, 19.0], format!("+ {b}"), "ink", -1);
        format!("{a} and {b}")
    } else {
        let ([h, t, o], what) = &v[step as usize - 1];
        p = heap(p, 8.0, *h, *t, *o, [0, 0], [0, 0]);
        if step == last { format!("{what}. {a} + {b} = {}", a + b) } else { what.clone() }
    };
    p.text([50.0, 1.5], t.clone(), "ink", 0).dial("step", step, [0, last], &[("#", int(a)), ("Step", v_())]).say(say!("Blocks for {a} + {b}, step {step} of {last}. {t}", a, b, step, last, t))
}
/// The same for a - b: a ten is broken open if there are too few ones, and then b is taken away.
pub fn blocks_less(a: i64, b: i64, step: i64) -> Picture {
    let open = a % 10 < b % 10;
    let last = 1 + i64::from(open);
    let step = step.clamp(0, last);
    let (t, o) = if open && step > 0 { (a / 10 - 1, a % 10 + 10) } else { (a / 10, a % 10) };
    let gone = if step == last { [b / 10, b % 10] } else { [0, 0] };
    let says = if step == last { format!("{b} taken away: {a} - {b} = {}", a - b) } else if step == 0 { format!("{a} = {}", places(a)) } else { format!("One ten is changed into ten ones: {} and {}", many(t, "ten"), many(o, "one")) };
    heap(Picture::new([0.0, 100.0], [0.0, 41.0]), 8.0, 0, t, o, gone, [0, 0]).text([50.0, 1.5], says.clone(), "ink", 0)
        .dial("step", step, [0, last], &[("#", int(a)), ("Step", v_())]).say(say!("Blocks for {a} - {b}, step {step} of {last}. {t}", a, b, step, last, t = says))
}
fn small(cx: &Cx, e: &Expr, most: i64) -> R<i64> {
    e.as_i64().filter(|n| (0..=most).contains(n)).map_or_else(|| cx.refuse(No::Unsupported, say!("The blocks go from 0 to {most}", most)), Ok)
}
pub fn show_blocks(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    let n = small(cx, &a[0], 999)?;
    Ok(Out::Done(blocks(n).done()))
}
pub fn show_sum(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    let (x, y) = (small(cx, &a[0], 99)?, small(cx, &a[1], 99)?);
    Ok(Out::Done(blocks_sum(x, y, a[2].as_i64().unwrap_or(3)).done()))
}
pub fn show_less(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    let (x, y) = (small(cx, &a[0], 99)?, small(cx, &a[1], 99)?);
    if y > x { return cx.refuse(No::Input, say!("From {x} blocks {y} cannot be taken away. A number line shows it: {x} - {y} on a number line", x, y)) }
    Ok(Out::Done(blocks_less(x, y, a[2].as_i64().unwrap_or(3)).done()))
}

// ---------- rows and columns ----------
pub fn array(r: i64, c: i64) -> Picture {
    let side = r.max(c).max(if r.max(c) > 12 { 20 } else { 12 }) as f64;
    // A dot stands in the middle of each square, so the corner that is pulled is at whole numbers
    let mut p = Picture::new([-0.6, side + 0.6], [-side - 0.12 * side, 0.6]);
    for k in 0..r * c { p = p.disc([(k % c) as f64 + 0.5, -((k / c) as f64) - 0.5], 0.32, "series1").name("dot", k as usize + 1, say!("Row {r}, column {c}", r = k / c + 1, c = k % c + 1)); }
    p = p.frame([0.0, -r as f64], [c as f64, 0.0], 1.5);
    for k in 1..r { p = p.line([[0.0, -k as f64], [c as f64, -k as f64]], "faint", 1.0); }
    let t = format!("{} of {c} = {r} × {c} = {}", many(r, "row"), r * c);
    p.text([side / 2.0, -side - 0.09 * side], t.clone(), "ink", 0)
        .pull([c as f64, -r as f64], Way::Plane([[1.0, side], [-side, -1.0]]), "The corner of the rows and columns", [1, 1], &[("#", call("Times", vec![int(-1), Expr::sym("y")])), ("#2", Expr::sym("x"))])
        .say(say!("Dots in {t}", t))
}
pub fn show_array(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    let of = |e: &Expr| e.as_i64().filter(|n| (1..=20).contains(n));
    let (Some(r), Some(c)) = (of(&a[0]), of(&a[1])) else { return cx.refuse(No::Unsupported, "Rows and columns go from 1 to 20 each. Larger products are drawn as an area: area model 23 x 47") };
    Ok(Out::Done(array(r, c).done()))
}

// ---------- tallies, bonds, the hundred square ----------
pub fn tallies(n: i64) -> Picture {
    let rows = ((n + 24) / 25).max(1);
    let top = rows as f64 * 13.0 + 7.0;
    let mut p = Picture::new([0.0, 100.0], [0.0, top]);
    for k in 0..n {
        let (g, i) = (k / 5, k % 5);
        let (x, y) = (5.0 + (g % 5) as f64 * 19.0, top - 11.0 - (g / 5) as f64 * 13.0);
        let l = if i == 4 { [[x - 1.5, y + 2.0], [x + 12.5, y + 8.0]] } else { [[x + 1.0 + 3.0 * i as f64, y], [x + 1.0 + 3.0 * i as f64, y + 10.0]] };
        p = p.line(l, "ink", 2.5).name("mark", k as usize + 1, say!("Mark {k}", k = k + 1));
    }
    let t = if n > 4 { format!("{n} = {} of five{}", many(n / 5, "bundle"), if n % 5 > 0 { format!(" and {} more", n % 5) } else { String::new() }) } else { n.to_string() };
    p.text([50.0, 1.5], t.clone(), "ink", 0).dial("count", n, [0, 25.max(n)], &[("#", v_())]).say(say!("Tally marks: {t}", t))
}
pub fn show_tallies(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20_000)?;
    let Some(n) = a[0].as_i64().filter(|n| (0..=200).contains(n)) else { return cx.refuse(No::Unsupported, "Tally marks are drawn for 0 to 200") };
    Ok(Out::Done(tallies(n).done()))
}
pub fn bond(n: i64, a: i64) -> Picture {
    let b = n - a;
    let mut p = Picture::new([0.0, 100.0], [0.0, 55.0]).line([[50.0, 42.0], [28.0, 19.0]], "ink", 2.0).line([[50.0, 42.0], [72.0, 19.0]], "ink", 2.0);
    for (at, x, w) in [([50.0, 43.0], n, "whole"), ([28.0, 19.0], a, "part"), ([72.0, 19.0], b, "part")] { p = p.disc(at, 9.0, "ground").circle(at, 9.0, "ink", 2.0).name(w, x as usize, say!("The {w}: {x}", w, x)).text([at[0], at[1] - 1.5], x.to_string(), "ink", 0); }
    p.text([50.0, 1.5], format!("{a} + {b} = {n}"), "ink", 0).dial("first part", a, [0, n], &[("#", int(n)), ("Part", v_())]).say(say!("A number bond: {n} is made of {a} and {b}", n, a, b))
}
pub fn show_bond(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| (1..=100).contains(n)) else { return cx.refuse(No::Unsupported, "Number bonds are drawn for 1 to 100") };
    let part = if a[1].is_sym("Automatic") { n / 2 } else { match a[1].as_i64() { Some(p) if (0..=n).contains(&p) => p, _ => return cx.refuse(No::Input, say!("A part of {n} is from 0 to {n}", n)) } };
    if n <= 20 { cx.note(say!("All bonds of {n}: {all}", n, all = (0..=n / 2).map(|k| format!("{k} + {}", n - k)).collect::<Vec<_>>().join(", "))) }
    Ok(Out::Done(bond(n, part).done()))
}
pub fn square(k: i64) -> Picture {
    let c = 9.6;
    let mut p = Picture::new([0.0, 100.0], [-7.0, 98.0]);
    for n in 1..=100 {
        let (x, y) = (2.0 + ((n - 1) % 10) as f64 * c, 97.0 - ((n - 1) / 10 + 1) as f64 * c);
        let hit = k > 1 && n % k == 0;
        if hit { p = p.area([[x, y], [x + c, y], [x + c, y + c], [x, y + c]], "tint1"); }
        p = p.frame([x, y], [x + c, y + c], 1.0);
        // A ring as well, for whoever does not see the colour
        if hit { p = p.circle([x + c / 2.0, y + c / 2.0], 4.2, "ink", 1.5).name("multiple", n as usize, say!("{n} = {a} × {k}", n, a = n / k, k)); }
        p = p.text([x + c / 2.0, y + 3.2], n.to_string(), "ink", 0);
    }
    let t = if k > 1 { format!("Marked: the multiples of {k}, {} of them", 100 / k) } else { "The numbers from 1 to 100".into() };
    p.text([50.0, -5.0], t.clone(), "ink", 0).dial("multiples of", k, [1, 20.max(k)], &[("#", v_())]).say(say!("{t}", t))
}
pub fn show_square(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    let Some(k) = a[0].as_i64().filter(|k| (1..=100).contains(k)) else { return cx.refuse(No::Input, "The square marks the multiples of a number from 2 to 100") };
    Ok(Out::Done(square(k).done()))
}

// ---------- coins ----------
/// Name, sign, whether it stands in front, the sign of the hundredth, pieces in hundredths, and from which on they are notes.
type Money = (&'static str, &'static str, bool, &'static str, &'static [i64], i64);
/// United States: 31 U.S. Code § 5112(a) and uscurrency.gov, without the half dollar and the dollar coin, which are rare in
/// change. Euro: European Central Bank. Pound: Bank of England, and Wikipedia, Coins of the pound sterling. Read on 26 and 27
/// December 2026.
pub const MONEY: [Money; 3] = [
    ("USD", "$", true, "¢", &[10000, 5000, 2000, 1000, 500, 100, 25, 10, 5, 1], 100),
    ("EUR", "€", false, "c", &[20000, 10000, 5000, 2000, 1000, 500, 200, 100, 50, 20, 10, 5, 2, 1], 500),
    ("GBP", "£", true, "p", &[5000, 2000, 1000, 500, 200, 100, 50, 20, 10, 5, 2, 1], 500),
];
fn sum_text(m: &Money, c: i64) -> String {
    let t = if c % 100 == 0 { (c / 100).to_string() } else { format!("{}.{:02}", c / 100, c % 100) };
    if c < 100 { format!("{c}{}", m.3) } else if m.2 { format!("{}{t}", m.1) } else { format!("{t} {}", m.1) }
}
pub fn pieces(m: &Money, mut c: i64) -> Vec<i64> {
    let mut v = vec![];
    for p in m.4 { while c >= *p { v.push(*p); c -= p; } }
    v
}
pub fn coins(m: &Money, c: i64) -> Picture {
    let v = pieces(m, c);
    // Rows from the left, notes are wider than coins
    let (mut rows, mut x) = (vec![vec![]], 3.0);
    for p in &v {
        let w = if *p >= m.5 { 22.0 } else { 14.0 };
        if x + w > 99.0 { rows.push(vec![]); x = 3.0; }
        if let Some(r) = rows.last_mut() { r.push((*p, x + w / 2.0)) }
        x += w + 1.5;
    }
    let top = rows.len() as f64 * 15.0 + 7.0;
    let mut d = Picture::new([0.0, 100.0], [0.0, top]);
    let mut n = 0;
    for (r, row) in rows.iter().enumerate() {
        let y = top - 8.0 - 15.0 * r as f64;
        for (p, x) in row {
            n += 1;
            let t = sum_text(m, *p).replace(' ', "");
            d = if *p >= m.5 { d.area([[x - 11.0, y - 5.5], [x + 11.0, y - 5.5], [x + 11.0, y + 5.5], [x - 11.0, y + 5.5]], "tint2").frame([x - 9.8, y - 4.3], [x + 9.8, y + 4.3], 1.0).frame([x - 11.0, y - 5.5], [x + 11.0, y + 5.5], 1.5) } else { d.disc([*x, y], 6.8, if *p < 10 { "tint4" } else { "tint3" }).circle([*x, y], 5.7, "dim", 1.0).circle([*x, y], 6.8, "ink", 1.5) };
            d = d.name(&format!("piece {p}"), n, say!("{t}", t = t.clone())).text([*x, y - 1.6], t, "ink", 0);
        }
    }
    let mut each: Vec<(i64, i64)> = vec![];
    for p in &v { match each.last_mut() { Some(l) if l.0 == *p => l.1 += 1, _ => each.push((*p, 1)) } }
    let t = if v.is_empty() { "nothing".into() } else { each.iter().map(|(p, n)| format!("{n} × {}", sum_text(m, *p))).collect::<Vec<_>>().join(", ") };
    let most = if c <= 100 { 100 } else if c <= 500 { 500 } else { c };
    d.text([50.0, 1.5], sum_text(m, c), "ink", 0).dial("smallest coins", c, [0, most], &[own_call(call("CoinPicture", vec![Expr::frac(c, 100), Expr::str(m.0)])), ("#", call("Times", vec![v_(), Expr::frac(1, 100)]))]).say(say!("{sum} in as few pieces as possible: {t}", sum = sum_text(m, c), t))
}
pub fn show_coins(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    let Some(m) = MONEY.iter().find(|m| Some(m.0) == a[1].as_str()) else { return cx.refuse(No::Unsupported, "Coins are drawn for USD, EUR and GBP") };
    let c = a[0].as_rat().map(|r| &r * &quod_num::Rat::from(100)).filter(|r| r.is_int()).and_then(|r| r.num().to_i64()).filter(|c| (0..=100_000).contains(c));
    let Some(c) = c else { return cx.refuse(No::Unsupported, "Coins are drawn for amounts from 0 to 1000, in whole hundredths") };
    if m.0 == "USD" { cx.note("Without the half dollar and the dollar coin, which are seldom in change") }
    cx.note("As few pieces as possible. They are drawn as plain discs and sheets with their value, and not in their true size");
    Ok(Out::Done(coins(m, c).done()))
}
/// 67 cents, $1.35, 2 euros 40, 83p, 3.20 €: the amount and the currency.
pub fn money(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let exact = |t: &str| quod_area::unit::exact(t.trim()).filter(|x| x.as_rat().is_some());
    let small = |t: &str, m: &str| Some(list(vec![Expr::rat(&exact(t)?.as_rat()? * &quod_num::Rat::new(1.into(), 100.into())), Expr::str(m)]));
    let whole = |t: &str, m: &str| Some(list(vec![exact(t)?, Expr::str(m)]));
    for (end, m) in [("euro cents", "EUR"), ("euro cent", "EUR"), ("eurocents", "EUR"), ("cents", "USD"), ("cent", "USD"), ("¢", "USD"), ("pence", "GBP"), ("p", "GBP")] { if let Some(n) = t.strip_suffix(end) { return small(n, m) } }
    for (sign, m) in [("$", "USD"), ("£", "GBP"), ("€", "EUR"), ("us dollars", "USD"), ("dollars", "USD"), ("dollar", "USD"), ("euros", "EUR"), ("euro", "EUR"), ("pounds", "GBP"), ("pound", "GBP"), ("usd", "USD"), ("eur", "EUR"), ("gbp", "GBP")] {
        if let Some(n) = t.strip_prefix(sign).or_else(|| t.strip_suffix(sign)) { return whole(n, m) }
    }
    None
}
pub fn said_money(e: &Expr) -> String {
    let sum = || { let m = MONEY.iter().find(|m| Some(m.0) == e.at(1).as_ref().and_then(|c| c.as_str()))?; Some(sum_text(m, (&e.at(0)?.as_rat()? * &quod_num::Rat::from(100)).num().to_i64()?)) };
    sum().unwrap_or_else(|| e.to_string())
}
pub fn is_money(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && e.at(0).is_some_and(|x| x.as_rat().is_some()) && e.at(1).is_some_and(|m| MONEY.iter().any(|x| Some(x.0) == m.as_str()))
}
/// `CoinsFor` with an amount as people type it.
pub fn typed_coins(_: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Eval(call("CoinPicture", (0..2).filter_map(|k| a[0].at(k)).collect())))
}
