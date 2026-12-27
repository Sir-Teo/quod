//! Every picture says the same as the numbers: all small cases are drawn, and what was drawn is counted.
use crate::{count, kit::*, line, parts, sense, written};
use quod_area::draw::{self, num, Picture};
use quod_expr::Expr;

struct Seen { ids: Vec<String>, texts: Vec<String>, handles: Vec<Expr> }
/// What a picture holds. It is a proper one, and nothing in it lies outside of its frame.
fn seen(p: Picture) -> Seen {
    let e = p.done();
    assert!(draw::is(&e), "no proper drawing");
    let range = draw::setting(&e, "range").and_then(draw::points).unwrap();
    let inside = |p: &[f64; 2], more: f64| (0..2).all(|k| { let w = range[k][1] - range[k][0]; p[k] >= range[k][0] - 1e-6 * w - more && p[k] <= range[k][1] + 1e-6 * w + more });
    let a = e.args();
    let mut s = Seen { ids: vec![], texts: vec![], handles: a[2].args().to_vec() };
    let wide = range[0][1] - range[0][0];
    for shape in a[0].args() {
        let v = shape.args();
        let kind = v[0].as_str().unwrap();
        if kind == "text" {
            let t = v[2].as_str().unwrap().to_string();
            let q = draw::point(&v[1]).unwrap();
            // 15 pixels high of 400, a letter at most half as wide
            let long = t.chars().count() as f64 * wide / 54.0;
            let from = q[0] - match v[4].as_i64().unwrap() { 0 => long / 2.0, 1 => 0.0, _ => long };
            assert!(inside(&[from.max(range[0][0]), q[1]], 0.0) && from >= range[0][0] - 0.03 * wide && from + long <= range[0][1] + 0.03 * wide, "{t} does not fit: {from} to {}", from + long);
            s.texts.push(t);
        } else if matches!(kind, "circle" | "disc") {
            let (q, r) = (draw::point(&v[1]).unwrap(), num(&v[2]).unwrap());
            assert!(inside(&[q[0] - r, q[1] - r], 0.0) && inside(&[q[0] + r, q[1] + r], 0.0), "{shape}");
        } else {
            assert!(draw::points(&v[1]).unwrap().iter().all(|p| inside(p, 0.0)), "{shape} outside of {range:?}");
        }
        if let Some(id) = draw::mark(shape, "id") { s.ids.push(id.as_str().unwrap().into()) }
    }
    s
}
impl Seen {
    fn n(&self, id: &str) -> i64 {
        self.ids.iter().filter(|i| i.rsplit_once(' ').is_some_and(|i| i.0 == id)).count() as i64
    }
    fn says(&self, t: &str) {
        assert!(self.texts.iter().any(|x| x == t), "{t} is not in {:?}", self.texts)
    }
    fn at(&self, k: usize) -> [f64; 2] {
        draw::point(&self.handles[k].args()[0]).unwrap()
    }
}
#[test]
fn fractions() {
    for q in 1..=12 {
        for p in 0..=4 * q {
            let wholes = ((p + q - 1) / q).max(1);
            for s in [seen(parts::bars(p, q)), seen(parts::circles(p, q))] {
                assert_eq!((s.n("full part"), s.n("empty part")), (p, wholes * q - p), "{p}/{q}");
            }
            if p <= q { let x = seen(parts::bars(p, q)).at(0)[0]; assert!(((x - 6.0) / 88.0 - p as f64 / q as f64).abs() < 1e-6); }
        }
    }
    for q in 1..=8 { for p in 0..=2 * q { for s in 1..=8 { for r in 0..=2 * s {
        let d = parts::sign([p, q], [r, s]);
        let (x, y) = (p * s, r * q);
        assert_eq!(d, if x < y { "<" } else if x > y { ">" } else { "=" });
    } } } }
    for q in 2..=6 { for p in 1..=q { for s in 2..=6 { for r in 1..=s { let d = seen(parts::compared(&[[p, q], [r, s]])); assert_eq!(d.n("full part"), p + r); d.says(&format!("{p}/{q} {} {r}/{s}", parts::sign([p, q], [r, s]))); } } } }
    for q in 1..=8i64 { for p in 0..=q { for s in 1..=8i64 { for r in 0..=s {
        // The last bar has as much as the others together
        let d = seen(parts::added(&[[p, q], [r, s]]).unwrap());
        let all = d.ids.iter().filter(|i| i.starts_with("full part")).map(|i| i.rsplit(' ').next().unwrap().parse::<i64>().unwrap()).filter(|k| *k > 400).count() as i64;
        assert_eq!(2 * all, d.n("full part"), "{p}/{q} + {r}/{s}");
    } } } }
    assert!(parts::added(&[[1, 2], [1, 4]]).unwrap().done().to_string().contains("2/4 + 1/4 = 3/4"));
    assert_eq!(parts::chain(&[[3, 4], [1, 2], [2, 4]]), "1/2 = 2/4 < 3/4");
    for q in 1..=12 { for p in 1..=q {
        let s = seen(parts::wall(12, Some([p, q])));
        // In every row that can show it, exactly that much is full
        let want: i64 = (1..=12).filter(|n| p * n % q == 0).map(|n| p * n / q).sum();
        assert_eq!(s.n("full part"), want, "{p}/{q}");
        assert_eq!(s.n("full part") + s.n("empty part"), 78);
    } }
}
#[test]
fn counting() {
    for n in 0..=50 { let s = seen(count::ten_frames(&[n])); assert_eq!(s.n("counter"), n); }
    for a in 0..=20 { for b in 0..=20 { let s = seen(count::ten_frames(&[a, b])); assert_eq!(s.n("counter"), a + b); s.says(&format!("{a} + {b} = {}", a + b)); } }
    let worth = |s: &Seen| 100 * s.n("hundred") + 10 * s.n("ten") + s.n("one");
    for n in 0..1000 { let s = seen(count::blocks(n)); assert_eq!(worth(&s), n); assert!(s.n("ten") < 10 && s.n("one") < 10); }
    for a in 0..100 { for b in 0..100 {
        let last = count::sum_steps(a, b).len() as i64;
        for step in if a % 7 == b % 7 { 0 } else { last }..=last {
            let s = seen(count::blocks_sum(a, b, step));
            assert_eq!(worth(&s), a + b, "{a} + {b}, {step}");
            if step == last { assert!(s.n("ten") < 10 && s.n("one") < 10); }
        }
        if b <= a {
            for step in 0..=2 { let s = seen(count::blocks_less(a, b, step)); assert_eq!(worth(&s), a, "{a} - {b}"); }
            let e = count::blocks_less(a, b, 2).done();
            // Two lines cross out each block that goes: the rest is a - b
            let s = seen(count::blocks_less(a, b, 2));
            let gone = e.args()[0].args().iter().filter(|x| x.args()[0].as_str() == Some("line") && x.args()[2].as_str() == Some("bad")).count() as i64;
            assert_eq!(gone, 2 * (b / 10 + b % 10));
            assert!(s.n("ten") >= b / 10 && s.n("one") >= b % 10);
        }
    } }
    // Up to 999, with a hundred that is broken open where there is no ten
    let bad = |p: Picture| p.done().args()[0].args().iter().filter(|x| x.args()[0].as_str() == Some("line") && x.args()[2].as_str() == Some("bad")).count() as i64;
    for a in (100..1000).step_by(13).chain([100, 300, 500, 505, 900, 990, 999]) { for b in (0..1000).step_by(37).chain([1, 9, 10, 99, 167]) {
        if a + b < 1000 { for step in 0..=count::sum_steps(a, b).len() as i64 { assert_eq!(worth(&seen(count::blocks_sum(a, b, step))), a + b, "{a} + {b}, {step}") } }
        if b <= a {
            let v = count::less_steps(a, b);
            for step in 0..=v.len() as i64 { assert_eq!(worth(&seen(count::blocks_less(a, b, step))), a, "{a} - {b}, {step}") }
            let [h, t, o] = v.last().unwrap().0;
            assert!(h >= b / 100 && t >= b / 10 % 10 && o >= b % 10, "{a} - {b}");
            assert_eq!(bad(count::blocks_less(a, b, 9)), 2 * (b / 100 + b / 10 % 10 + b % 10));
        }
    } }
    assert_eq!(count::less_steps(300, 167).iter().map(|s| s.0).collect::<Vec<_>>(), [[3, 0, 0], [2, 10, 0], [2, 9, 10]]);
    for a in -20..=20i64 { for b in -20..=20i64 {
        let s = seen(count::charges(a, b));
        assert_eq!(s.n("plus") - s.n("minus"), a + b);
        if b < 0 { assert_eq!(count::signed(&format!("{a} + {b}")), Some(ints(&[a, b]))); assert_eq!(count::signed(&format!("{a} - {}", -b)), Some(ints(&[a, b]))); }
    } }
    for n in 0..=120 { for b in 1..=20 { assert_eq!(seen(count::shared(n, b)).n("counter"), n); } }
    for n in 0..=60i64 { for b in 1..=9 { let t = count::shared_text(n, b); let v: Vec<i64> = t.split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse().ok()).collect(); assert_eq!(v[0], v[1] * v[2] + v.get(3).unwrap_or(&0), "{t}"); } }
    for r in 1..=20 { for c in 1..=20 { let s = seen(count::array(r, c)); assert_eq!(s.n("dot"), r * c); assert_eq!(s.at(0), [c as f64, -r as f64]); } }
    for n in 0..=200 { assert_eq!(seen(count::tallies(n)).n("mark"), n); }
    for n in 1..=20 { for a in 0..=n { let s = seen(count::bond(n, a)); s.says(&format!("{a} + {} = {n}", n - a)); } }
    for k in 2..=100 { assert_eq!(seen(count::square(k)).n("multiple"), (1..=100).filter(|n| n % k == 0).count() as i64); }
}
#[test]
fn coins() {
    for m in &count::MONEY {
        // The fewest pieces, by going through all amounts from below
        let mut least = vec![0i64];
        for c in 1..=3000usize { least.push(1 + m.4.iter().filter(|p| **p as usize <= c).map(|p| least[c - *p as usize]).min().unwrap()); }
        for c in 0..=3000i64 {
            let v = count::pieces(m, c);
            assert_eq!((v.iter().sum::<i64>(), v.len() as i64), (c, least[c as usize]), "{c} {}", m.0);
            if c <= 1000 { let s = seen(count::coins(m, c)); assert_eq!(s.ids.iter().map(|i| i.split(' ').nth(1).unwrap().parse::<i64>().unwrap()).sum::<i64>(), c); }
        }
    }
    for (t, c, m) in [("67 cents", 67, "USD"), ("$1.35", 135, "USD"), ("83p", 83, "GBP"), ("2.40 euros", 240, "EUR"), ("€3", 300, "EUR"), ("20 euro cents", 20, "EUR")] {
        assert_eq!(count::money(t), Some(list(vec![Expr::frac(c, 100), Expr::str(m)])), "{t}");
    }
}
#[test]
fn lines() {
    for a in -20..=20 { for b in -20..=20 {
        let e = line::read_jumps(&format!("{a} {} {}", if b < 0 { "-" } else { "+" }, i64::abs(b)));
        assert_eq!(e, Some(ints(&[a, b, 1])), "{a} {b}");
        let ends = line::reach(&[a as f64, (a + b) as f64], 1);
        let s = seen(line::hops([a, b, 1], ends));
        s.says(&line::jump_text([a, b, 1]));
        // The point stands where the sum is
        let v = ends[0] as f64 + (s.at(0)[0] - 6.0) / 88.0 * (ends[1] - ends[0]) as f64;
        assert!((v - (a + b) as f64).abs() < 1e-4, "{a} + {b}: {v}");
    } }
    for n in 2..=12 { for d in 1..=12 { let s = seen(line::hops([0, d, n], line::reach(&[(n * d) as f64], 1))); assert_eq!(s.n("jump"), n); s.says(&format!("{n} × {d} = {}", n * d)); } }
    for q in 1..=12i64 { for p in -2 * q..=3 * q {
        let r = Expr::frac(p, q).as_rat().unwrap();
        let x = [r.num().to_i64().unwrap(), r.den().to_i64().unwrap()];
        let ends = line::reach(&[p as f64 / q as f64], x[1]);
        let s = seen(line::line(&[x], ends, x[1]));
        let v = ends[0] as f64 + (s.at(0)[0] - 6.0) / 88.0 * (ends[1] - ends[0]) as f64;
        assert!((v - p as f64 / q as f64).abs() < 1e-5, "{p}/{q}");
    } }
}
#[test]
fn the_scale_and_the_tiles() {
    for a in 0..=6 { for b in 0..=12 { for c in 0..=6 { for d in 0..=12 {
        let e = [a, b, c, d];
        let Some(x) = sense::balance_x(e) else { continue };
        assert_eq!(a * x + b, c * x + d);
        let v = sense::balance_steps(e);
        for (k, ([p, q, r, s], _)) in v.iter().enumerate() {
            assert_eq!(p * x + q, r * x + s, "{e:?}");
            if (a + b + c + d) % 5 == 0 { let g = seen(sense::scale(e, k as i64, None)); assert_eq!([g.n("left box"), g.n("left weight"), g.n("right box"), g.n("right weight")], [*p, *q, *r, *s]); }
        }
        let l = v.last().unwrap().0;
        assert!(l == [1, 0, 0, x] || l == [0, x, 1, 0], "{e:?} ends with {l:?}");
        // A guess is level only if it is right
        for g in 0..=x + 2 { let t = seen(sense::scale(e, 0, Some(g))); assert_eq!(t.texts.iter().any(|t| t.contains("equals")), g == x); }
    } } } }
    for a in -4..=4 { for b in -14..=14 { for c in -12..=12 {
        let s = seen(sense::rows([a, b, c]));
        assert_eq!([s.n("square tile"), s.n("bar tile"), s.n("one tile")], [i64::abs(a), i64::abs(b), i64::abs(c)]);
        assert_eq!(sense::tiles(&format!("{a}x^2 + {b}x + {c}")), Some(ints(&[a, b, c])));
        if let Some(f) = sense::factors([a, b, c]) {
            let [p, q, r, t] = f;
            assert_eq!([p * r, p * t + q * r, q * t], [a, b, c]);
            if q + t <= 20 { let s = seen(sense::rectangle([a, b, c], f)); assert_eq!([s.n("square tile"), s.n("bar tile"), s.n("one tile")], [a, b, c]); }
        } else if a > 0 && b >= 0 && c >= 0 {
            // Then the roots are no fractions that would give whole factors
            let d = b * b - 4 * a * c;
            let w = (d.max(0) as f64).sqrt().round() as i64;
            assert!(d < 0 || w * w != d, "{a} {b} {c}");
        }
    } } }
    assert_eq!(sense::tiles("(x + 2)(x - 3)"), Some(ints(&[1, -1, -6])));
}
#[test]
fn the_clock() {
    for t in 0..1440 {
        let s = seen(sense::clock(t));
        assert_eq!(sense::time(&sense::spoken(t)), Some(int(t % 720)), "{}", sense::spoken(t));
        // Both hands point where the time is, clockwise from the top
        let turn = |p: [f64; 2]| p[0].atan2(p[1]).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
        let near = |a: f64, b: f64| { let d = (a - b).abs(); d.min(1.0 - d) < 1e-5 };
        assert!(near(turn(s.at(0)), (t % 60) as f64 / 60.0) && near(turn(s.at(1)), (t % 720) as f64 / 720.0), "{t}");
    }
    for (t, m) in [("3:30", 210), ("3:30 pm", 930), ("12:05 am", 5), ("12:05 pm", 725), ("15:45", 945), ("half past four", 270), ("a quarter to one", 45), ("ten to six", 350), ("7 o'clock", 420), ("noon", 720), ("twenty five past two", 145)] { assert_eq!(sense::time(t), Some(int(m)), "{t}"); }
    for t in ["25:00", "3:75", "13 o'clock", "half", "seventy past two", "0 past 3", "13 pm"] { assert_eq!(sense::time(t), None, "{t}"); }
}
fn text(n: i64) -> String {
    n.to_string()
}
#[test]
fn written_work() {
    for a in 0..=130 { for b in 0..=130 {
        assert_eq!(written::add(&[a, b], 0).row(3.0), text(a + b), "{a} + {b}");
        if b <= a { for austrian in [false, true] {
            let s = written::less(a, b, 0, austrian);
            assert_eq!(s.row(3.0), text(a - b), "{a} - {b}");
            // What stands above in the end is still worth the upper number
            if !austrian {
                let top: i64 = (0..text(a).len() as i64).map(|k| 10i64.pow(k as u32) * s.marks.iter().filter(|m| m.0 == -(k as f64) && m.1 <= 1.0).min_by(|x, y| x.1.total_cmp(&y.1)).unwrap().2.parse::<i64>().unwrap()).sum();
                assert_eq!(top, a, "{a} - {b}");
            }
        } }
        let s = written::times(a, b);
        assert_eq!(s.row(if b > 9 { 3.0 + text(b).len() as f64 } else { 3.0 }), text(a * b), "{a} × {b}");
        if a > 0 && b > 0 {
            let s = seen(written::area(a, b));
            let (x, y) = (written::split(a), written::split(b));
            assert_eq!((x.iter().sum(), y.iter().sum(), s.n("part")), (a, b, (x.len() * y.len()) as i64));
            for p in &x { for q in &y { s.says(&text(p * q)); } }
            s.says(&format!("{a} × {b} = {}", a * b));
        }
    } }
    // 503 - 278 goes over a zero; 4.75 + 2.9 needs a place that is not written
    assert_eq!(written::less(503, 278, 0, false).row(3.0), "225");
    assert_eq!(written::add(&[475, 290], 2).row(3.0), "7.65");
    assert_eq!(written::less(500, 1, 2, false).row(3.0), "4.99");
}
#[test]
fn division_in_four_forms() {
    for a in 0..=1200 { for b in 1..=30 {
        let v = written::division(a, b, 0);
        let q = v.iter().fold(0, |q, s| 10 * q + s.2);
        assert_eq!((q, v.last().unwrap().3), (a / b, a % b), "{a} : {b}");
        assert!(v.iter().all(|s| s.2 < 10 && s.1 == s.2 * b + s.3 && s.3 < b));
        assert!(v.len() == 1 || v[0].2 > 0, "a zero in front: {a} : {b}");
        let s = written::divide(a, b, 0, "English");
        assert_eq!(s.row(0.0), text(a / b));
        assert_eq!(written::divide(a, b, 0, "German").row(1.0), format!("{a}:{b}={}", a / b));
        assert!(written::divide(a, b, 0, "French").row(2.0).ends_with(&text(a / b)));
        assert_eq!(s.says.last().unwrap().contains("remainder"), a % b > 0);
        assert_eq!(s.says.len(), v.len() + 2);
    } }
    for a in 0..=1200 { for b in 1..=12 {
        let s = written::short(a, b);
        assert_eq!(s.row(0.0), text(a / b), "{a} : {b}");
        assert_eq!(s.row(1.0), format!("{b}){a}"));
        // Each small number stands for what the digits so far leave over
        let small = |t: &str| t.chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|d| d == c).unwrap() as i64).fold(0, |n, d| 10 * n + d);
        let begin = text(a).len() - text(a / b).len();
        for k in begin..text(a).len() - 1 {
            let left = text(a)[..=k].parse::<i64>().unwrap() % b;
            let seen = s.marks.iter().find(|m| m.1 == 0.75 && m.0 == k as f64 + 0.55).map_or(0, |m| small(&m.2));
            assert_eq!(seen, left, "{a} : {b}, digit {k}");
        }
        assert_eq!(s.says.last().unwrap().contains("remainder"), a % b > 0);
    } }
    // The examples of the source: 127 : 4 = 31,75 and 6359 : 17 = 374 with a remainder of 1
    assert_eq!(written::divide(127, 4, 2, "German").row(1.0), "127:4=31,75");
    assert_eq!(written::quotient(127, 4, 2), ("31.75".into(), 0));
    assert_eq!(written::quotient(6359, 17, 0), ("374".into(), 1));
    assert_eq!(written::quotient(500, 4, 3), ("125".into(), 0));
}
