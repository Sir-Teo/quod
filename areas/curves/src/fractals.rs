//! Fractals from a rule that is repeated, with their dimension and their size after so many steps.
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

type P = [f64; 2];
struct Fractal {
    name: &'static str,
    also: &'static str,
    /// So many copies of itself, each smaller by the factor: the dimension is the quotient of their logarithms.
    parts: i64,
    smaller: &'static str,
    /// Steps that are drawn if nobody says how many, and at most.
    steps: [i64; 2],
    /// What is left after n steps from the size a, by name.
    after: &'static [(&'static str, &'static str)],
    say: &'static str,
}
macro_rules! fractal {
    ($n:literal, $also:literal, $parts:literal / $smaller:literal, [$d:literal, $m:literal], $after:expr, $say:literal) => {
        Fractal { name: $n, also: $also, parts: $parts, smaller: $smaller, steps: [$d, $m], after: $after, say: $say }
    };
}
const FRACTALS: &[Fractal] = &[
    fractal!("Koch snowflake", "koch flake|snowflake|von koch snowflake|koch island|snowflake fractal|snowflake curve", 4 / "3", [4, 7], &[("sides", "3 4^n"), ("length of a side", "a/3^n"), ("perimeter", "3 a (4/3)^n"), ("area", "Sqrt[3]/4 a^2 (8 - 3 (4/9)^n)/5")], "On the middle third of every side a smaller triangle is put. The line grows without end, by a third in every step, and the area comes as near as you like to 2 Sqrt[3] a^2/5, which is 8/5 of the first triangle"),
    fractal!("Koch curve", "von koch curve", 4 / "3", [4, 7], &[("pieces", "4^n"), ("length", "a (4/3)^n")], "The middle third of every piece is replaced by two sides of a triangle"),
    fractal!("Sierpinski triangle", "sierpinski gasket|sierpinski sieve|sierpinski", 3 / "2", [6, 8], &[("triangles", "3^n"), ("area", "Sqrt[3]/4 a^2 (3/4)^n"), ("total perimeter", "3 a (3/2)^n")], "The middle quarter of every triangle is taken out. Odd numbers in Pascal's triangle make the same pattern"),
    fractal!("Sierpinski carpet", "carpet fractal", 8 / "3", [4, 5], &[("squares", "8^n"), ("area", "a^2 (8/9)^n")], "Of the nine parts of every square the middle one is taken out"),
    fractal!("Cantor set", "cantor dust|cantors set|cantor ternary set|middle third set", 2 / "3", [6, 9], &[("pieces", "2^n"), ("length", "a (2/3)^n")], "The middle third of every piece is taken out. What is left has the length 0 and as many points as the whole line. The picture has the steps below each other"),
    fractal!("dragon curve", "heighway dragon|dragon fractal|jurassic park fractal", 2 / "Sqrt[2]", [11, 14], &[("pieces", "2^n"), ("length", "a Sqrt[2]^n")], "A strip of paper that is folded in half again and again and then opened at right angles"),
    fractal!("Hilbert curve", "hilberts curve|space filling curve|hilbert space filling curve", 4 / "2", [5, 7], &[("pieces", "4^n - 1"), ("length", "a (2^n - 1/2^n)")], "One line that comes near to every point of a square. The size a is the side of the square in which it stays"),
    fractal!("Lévy C curve", "levy curve|c curve|levy c curve", 2 / "Sqrt[2]", [11, 14], &[("pieces", "2^n"), ("length", "a Sqrt[2]^n")], "Every piece is replaced by the two short sides of a right-angled triangle, always on the same side"),
    fractal!("Vicsek fractal", "vicsek|box fractal|vicsek snowflake", 5 / "3", [4, 5], &[("squares", "5^n"), ("area", "a^2 (5/9)^n")], "Of the nine parts of every square the middle one and the four at the corners stay"),
    fractal!("Menger sponge", "menger|menger cube|sierpinski sponge", 20 / "3", [2, 2], &[("cubes", "20^n"), ("volume", "a^3 (20/27)^n"), ("surface", "a^2 (2 (20/9)^n + 4 (8/9)^n)")], "Of the 27 parts of every cube the middle one and the six in the middle of the faces are taken out. The volume goes to 0 and the surface grows without end"),
    fractal!("Pythagoras tree", "pythagorean tree|tree of pythagoras|fractal tree", 2 / "Sqrt[2]", [9, 12], &[("squares", "2^(n + 1) - 1"), ("area with overlaps", "a^2 (n + 1)")], "On every square stands a right-angled triangle with two smaller squares. By the theorem of Pythagoras every step adds the area of the first square"),
    fractal!("Barnsley fern", "fern|fern fractal|barnsleys fern|fractal fern", 0 / "0", [0, 0], &[], "Four maps, chosen by chance again and again, move one point. Most often it is a map that makes the fern a little smaller and turns it"),
];
fn find(t: &str) -> Option<&'static Fractal> {
    let t = plain(t);
    FRACTALS.iter().find(|c| plain(c.name) == t || c.also.split('|').any(|x| x == t)).or_else(|| t.strip_suffix(" fractal").and_then(find))
}
fn of(e: &Expr) -> &'static Fractal {
    e.as_str().and_then(find).unwrap_or(&FRACTALS[0])
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| FRACTALS.iter().any(|c| c.name == t))
}
pub fn read_name(t: &str) -> Option<Expr> {
    find(t).map(|c| s(c.name))
}
pub fn names(f: &mut dyn FnMut(&str)) {
    for c in FRACTALS { f(c.name); f(&plain(c.name)); c.also.split('|').for_each(&mut *f) }
}
pub fn all(_: &mut Cx, _: &[Expr]) -> R {
    done(list(FRACTALS.iter().map(|c| s(c.name)).chain([s("Mandelbrot set"), s("Julia set")]).collect()))
}
pub fn dimension(cx: &mut Cx, a: &[Expr]) -> R {
    let c = of(&a[0]);
    if c.parts == 0 { return cx.refuse(No::Undefined, "The four parts of the fern are pressed together by different amounts in height and width, so this simple dimension does not exist for it") }
    let v = ask(cx, "Log[p]/Log[s]", &[("p", &Expr::from(c.parts)), ("s", &read(c.smaller))])?;
    if matches!(c.name, "dragon curve" | "Lévy C curve" | "Pythagoras tree" | "Hilbert curve") { cx.note("The parts fill an area, so the dimension is that of the plane; the edge of such a figure may have another one") }
    cx.note(say!("It consists of {n} copies of itself that are smaller by the factor {k}, and the dimension is Log[{n}]/Log[{k}]", n = c.parts, k = read(c.smaller)));
    done(v)
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let c = of(&a[0]);
    let mut v = vec![rule("fractal", s(c.name))];
    if c.parts > 0 { v.extend([rule("copies of itself", Expr::from(c.parts)), rule("smaller by the factor", read(c.smaller)), rule("dimension", ask(cx, "Log[p]/Log[s]", &[("p", &Expr::from(c.parts)), ("s", &read(c.smaller))])?)]) }
    for (n, f) in c.after { v.push(rule(format!("{n} after n steps"), ask(cx, f, &[])?)) }
    cx.note(c.say);
    if !c.after.is_empty() { cx.note("Here a is the size of the figure at the start") }
    done(list(v))
}
pub fn after(cx: &mut Cx, a: &[Expr]) -> R {
    let c = of(&a[0]);
    if c.after.is_empty() { return cx.refuse(No::Undefined, "The fern is made by chance and has no steps that can be measured") }
    if a[1].as_i64().is_some_and(|n| !(0..=1000).contains(&n)) || !(a[1].as_i64().is_some() || has_letter(&a[1])) { return cx.refuse(No::Input, "The number of steps is a whole number from 0 to 1000") }
    let (n, u) = size(&a[2]);
    if !has_letter(&n) && float(cx, &n)? <= 0.0 { return cx.refuse(No::Input, "The size has to be above 0") }
    let mut v = vec![];
    for (name, f) in c.after {
        let x = ask(cx, f, &[("a", &n), ("n", &a[1])])?;
        let k = match *name { "area" | "surface" | "area with overlaps" => 2, "volume" => 3, "length" | "perimeter" | "total perimeter" | "length of a side" => 1, _ => 0 };
        v.push(rule(name, if k == 0 { x } else { sized(x, &u, k) }));
    }
    cx.note(c.say);
    done(list(v))
}

// ---------- pictures ----------
/// Every piece of a line replaced by pieces through these points, given for the piece from 0 to 1.
fn replaced(mut p: Vec<P>, by: &[P], n: i64) -> Vec<P> {
    for _ in 0..n {
        let mut q = Vec::with_capacity(p.len() * (by.len() + 1));
        for w in p.windows(2) {
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            q.push(w[0]);
            q.extend(by.iter().map(|b| [w[0][0] + b[0] * d[0] - b[1] * d[1], w[0][1] + b[0] * d[1] + b[1] * d[0]]));
        }
        q.extend(p.last());
        p = q;
    }
    p
}
/// The squares that stay when each is divided into nine again and again.
fn squares(stay: &dyn Fn(usize, usize) -> bool, n: i64) -> Vec<(P, f64)> {
    let mut v = vec![([0.0, 0.0], 1.0)];
    for _ in 0..n { v = v.iter().flat_map(|(p, s)| (0..9).filter(|k| stay(k % 3, k / 3)).map(move |k| ([p[0] + s / 3.0 * (k % 3) as f64, p[1] + s / 3.0 * (k / 3) as f64], s / 3.0))).collect() }
    v
}
fn square(p: P, s: f64) -> [P; 4] {
    [p, [p[0] + s, p[1]], [p[0] + s, p[1] + s], [p[0], p[1] + s]]
}
const HIGH: f64 = 0.8660254037844386;
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let c = of(&a[0]);
    let n = if a[1].is_sym("Automatic") { c.steps[0] } else {
        match a[1].as_i64() { Some(n) if (0..=c.steps[1]).contains(&n) => n, Some(n) if n > 0 => return cx.refuse(No::Unsupported, say!("At most {m} steps are drawn for this one; more would be finer than the dots of a screen", m = c.steps[1])), _ => return cx.refuse(No::Input, "The number of steps is a whole number, 0 or more") }
    };
    cx.spend(20_000_000)?;
    cx.note(c.say);
    let said = say!("{name} after {n} steps", name = c.name, n);
    let koch: &[P] = &[[1.0 / 3.0, 0.0], [0.5, HIGH / 3.0], [2.0 / 3.0, 0.0]];
    let line = |p: Vec<P>, fill: bool| {
        let e = |k: usize| p.iter().fold([f64::MAX, f64::MIN], |m, q| [m[0].min(q[k]), m[1].max(q[k])]);
        let (x, y) = (e(0), e(1));
        let m = 0.05 * (x[1] - x[0]).max(y[1] - y[0]);
        let q = Picture::new([x[0] - m, x[1] + m], [y[0] - m, y[1] + m]);
        let q = if fill { q.area(p.iter().copied(), "tint1") } else { q };
        q.line(p.iter().copied(), "series1", if n > 5 { 1.0 } else { 1.5 })
    };
    let p = match c.name {
        // Against the clock the bumps would go inwards, so the triangle goes with it
        "Koch snowflake" => line(replaced(vec![[0.0, 0.0], [0.5, HIGH], [1.0, 0.0], [0.0, 0.0]], koch, n), true),
        "Koch curve" => line(replaced(vec![[0.0, 0.0], [1.0, 0.0]], koch, n), false),
        "Lévy C curve" => line(replaced(vec![[0.0, 0.0], [1.0, 0.0]], &[[0.5, 0.5]], n), false),
        "dragon curve" => {
            // The fold at piece k is left or right by the bit above the lowest one of k
            let (mut at, mut d) = ([0.0, 0.0], [1.0, 0.0]);
            let mut p = vec![at];
            for k in 1..=1i64 << n {
                at = [at[0] + d[0], at[1] + d[1]];
                p.push(at);
                d = if (k >> (k.trailing_zeros() + 1)) & 1 == 0 { [-d[1], d[0]] } else { [d[1], -d[0]] };
            }
            line(p, false)
        }
        "Hilbert curve" => {
            let m = 1usize << n;
            let at = |k: usize| {
                let (mut x, mut y, mut t, mut s) = (0, 0, k, 1);
                while s < m {
                    let (rx, ry) = (t / 2 & 1, (t ^ (t / 2)) & 1);
                    if ry == 0 { if rx == 1 { (x, y) = (s - 1 - x, s - 1 - y) } (x, y) = (y, x) }
                    (x, y, t, s) = (x + s * rx, y + s * ry, t / 4, s * 2);
                }
                [(x as f64 + 0.5) / m as f64, (y as f64 + 0.5) / m as f64]
            };
            Picture::new([0.0, 1.0], [0.0, 1.0]).line(square([0.0, 0.0], 1.0).into_iter().chain([[0.0, 0.0]]), "faint", 1.0).line((0..m * m).map(at), "series1", 1.5)
        }
        "Sierpinski triangle" => {
            let mut v = vec![([0.0, 0.0], 1.0)];
            for _ in 0..n { v = v.iter().flat_map(|(p, s): &(P, f64)| { let h = s / 2.0; [(*p, h), ([p[0] + h, p[1]], h), ([p[0] + h / 2.0, p[1] + HIGH * h], h)] }).collect() }
            v.iter().fold(Picture::new([-0.03, 1.03], [-0.03, 0.9]), |q, (p, s)| q.area([*p, [p[0] + s, p[1]], [p[0] + s / 2.0, p[1] + HIGH * s]], "series1"))
        }
        "Sierpinski carpet" => squares(&|x, y| x != 1 || y != 1, n).iter().fold(Picture::new([-0.02, 1.02], [-0.02, 1.02]), |q, (p, s)| q.area(square(*p, *s), "series1")),
        "Vicsek fractal" => squares(&|x, y| (x + y) % 2 == 0, n).iter().fold(Picture::new([-0.02, 1.02], [-0.02, 1.02]), |q, (p, s)| q.area(square(*p, *s), "series1")),
        "Cantor set" => {
            let mut q = Picture::new([-0.02, 1.02], [-0.5, 0.05]);
            let mut v = vec![(0.0, 1.0)];
            for k in 0..=n {
                let y = -0.48 * k as f64 / (n + 1) as f64;
                for (x, l) in &v { q = q.area([[*x, y], [x + l, y], [x + l, y - 0.03], [*x, y - 0.03]], "series1") }
                v = v.iter().flat_map(|(x, l)| [(*x, l / 3.0), (x + l * 2.0 / 3.0, l / 3.0)]).collect();
            }
            q
        }
        "Pythagoras tree" => {
            let mut v: Vec<(P, P)> = vec![([-0.5, 0.0], [1.0, 0.0])];
            let mut q = Picture::new([-3.2, 3.2], [-0.1, 4.2]);
            for k in 0..=n {
                let mut w = vec![];
                for (p, d) in &v {
                    let u = [-d[1], d[0]];
                    let (a, b) = ([p[0] + u[0], p[1] + u[1]], [p[0] + d[0] + u[0], p[1] + d[1] + u[1]]);
                    let top = [(a[0] + b[0] + u[0]) / 2.0, (a[1] + b[1] + u[1]) / 2.0];
                    q = q.area([*p, [p[0] + d[0], p[1] + d[1]], b, a], if k * 2 > n { "good" } else { "series3" });
                    w.extend([(a, [top[0] - a[0], top[1] - a[1]]), (top, [b[0] - top[0], b[1] - top[1]])]);
                }
                v = w;
            }
            q
        }
        "Menger sponge" => {
            let m = 3i64.pow(n as u32);
            let hole = |mut x: i64, mut y: i64, mut z: i64| { while x + y + z > 0 { if [x % 3, y % 3, z % 3].iter().filter(|k| **k == 1).count() > 1 { return true } (x, y, z) = (x / 3, y / 3, z / 3) } false };
            let mut v = vec![Expr::sym("LightBlue")];
            for k in 0..m * m * m {
                let [x, y, z] = [k % m, k / m % m, k / m / m];
                if !hole(x, y, z) { v.push(call("Cuboid", vec![list([x, y, z].map(Expr::from).to_vec()), list([x + 1, y + 1, z + 1].map(Expr::from).to_vec())])) }
            }
            return done(call("Graphics3D", vec![list(v), call("Rule", vec![Expr::sym("PlotLabel"), s(if n == 1 { "Menger sponge after 1 step".into() } else { format!("Menger sponge after {n} steps") })])]));
        }
        _ => {
            // Barnsley's four maps with their chances. The same row of numbers every time, so that the picture is always the same
            const MAPS: [([f64; 6], f64); 4] = [([0.0, 0.0, 0.0, 0.16, 0.0, 0.0], 0.01), ([0.85, 0.04, -0.04, 0.85, 0.0, 1.6], 0.86), ([0.2, -0.26, 0.23, 0.22, 0.0, 1.6], 0.93), ([-0.15, 0.28, 0.26, 0.24, 0.0, 0.44], 1.0)];
            let (wide, high) = (300usize, 600usize);
            let mut dots = vec![255u8; wide * high * 4];
            dots.chunks_exact_mut(4).for_each(|c| c[3] = 0);
            let (mut at, mut seed) = ([0.0f64, 0.0f64], 1u64);
            for k in 0..cx.fine(200_000) {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let r = (seed >> 33) as f64 / (1u64 << 31) as f64;
                let m = MAPS.iter().find(|m| r < m.1).unwrap_or(&MAPS[1]).0;
                at = [m[0] * at[0] + m[1] * at[1] + m[4], m[2] * at[0] + m[3] * at[1] + m[5]];
                let (x, y) = (((at[0] + 2.5) / 5.5 * wide as f64) as usize, ((10.2 - at[1]) / 10.4 * high as f64) as usize);
                if k > 20 && x < wide && y < high { dots[(y * wide + x) * 4..][..4].copy_from_slice(&[34, 139, 60, 255]) }
            }
            let png = quod_area::pixels::Pixels::new(wide, high, 4, dots).png();
            return done(crate::escape::with_image(Picture::new([-2.5, 3.0], [-0.2, 10.2]).say("The fern of Barnsley").done(), [[-2.5, -0.2], [3.0, 10.2]], &png));
        }
    };
    done(p.say(said).done())
}
