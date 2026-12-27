//! The Mandelbrot set and Julia sets: z -> z^2 + c again and again. Whether a number belongs is said only where it is certain:
//! by the exact form of the two largest parts, by a row that repeats, or by leaving the circle of radius 2 with a bound for
//! the rounding. A picture is a picture and says how far it looked.
use crate::tool::*;
use quod_area::draw::{Picture, Way};
use quod_area::pixels::{base64, Pixels};
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

/// The picture with an image under everything else, between two corners.
pub fn with_image(p: Expr, corners: [[f64; 2]; 2], png: &[u8]) -> Expr {
    let shape = list(vec![s("image"), list(corners.iter().map(|c| list(c.map(Expr::real).to_vec())).collect()), s(base64(png))]);
    let a = p.args();
    call("Drawing", vec![list([shape].into_iter().chain(a[0].args().iter().cloned()).collect()), a[1].clone(), a[2].clone()])
}
fn complex(cx: &mut Cx, e: &Expr) -> R<[Expr; 2]> {
    Ok([ask(cx, "Re[z]", &[("z", e)])?, ask(cx, "Im[z]", &[("z", e)])?])
}
/// How many steps it takes to leave the circle, with the part of a step that makes colours smooth, or that it stayed.
fn steps(mut x: f64, mut y: f64, c: [f64; 2], most: u32) -> (Option<f64>, u32) {
    let (mut old, mut next) = ([f64::NAN; 2], 8);
    for k in 0..most {
        let (u, v) = (x * x, y * y);
        // A circle of 16 gives smoother colours than one of 2; whoever leaves the one leaves the other
        if u + v > 256.0 { return (Some(k as f64 + 1.0 - ((u + v).ln() / 2.0 / 2f64.ln()).log2()), k) }
        (x, y) = (u - v + c[0], 2.0 * x * y + c[1]);
        if old == [x, y] { return (None, k) }
        if k == next { (old, next) = ([x, y], next * 2) }
    }
    (None, most)
}
fn colour(t: f64) -> [u8; 3] {
    // Dark blue, blue, white, yellow, brown and back
    const C: [[f64; 3]; 5] = [[10.0, 20.0, 80.0], [40.0, 110.0, 200.0], [240.0, 250.0, 255.0], [255.0, 175.0, 20.0], [90.0, 30.0, 10.0]];
    let t = (t.max(0.0) * 0.12 + 0.2).sqrt() * 2.2;
    let (k, f) = (t.floor() as usize, t.fract());
    std::array::from_fn(|j| (C[k % 5][j] * (1.0 - f) + C[(k + 1) % 5][j] * f) as u8)
}
fn image(cx: &mut Cx, at: [f64; 2], wide: f64, most: u32, julia: Option<[f64; 2]>) -> R<(Vec<u8>, [[f64; 2]; 2])> {
    // The two largest parts need no steps at all
    let inside = |p: [f64; 2]| {
        let (x, y) = (p[0] - 0.25, p[1] * p[1]);
        let q = x * x + y;
        q * (q + x) < 0.2499 * y || (p[0] + 1.0) * (p[0] + 1.0) + y < 0.0624
    };
    let dot = |p: [f64; 2]| match julia { Some(c) => steps(p[0], p[1], c, most), None if inside(p) => (None, 0), None => steps(0.0, 0.0, p, most) };
    // Close to the edge every dot may need thousands of steps. A few dots tell what the picture costs, and how fine it can be
    let few: u64 = (0..24 * 18).map(|k| u64::from(dot([at[0] + ((k % 24) as f64 - 11.5) / 24.0 * wide, at[1] + ((k / 24) as f64 - 8.5) / 24.0 * wide]).1)).sum();
    cx.spend(6 * few)?;
    let w = if cx.drafts() { 160.0 } else { (480.0 * (12_000_000.0 / (few as f64 * 400.0)).sqrt()).clamp(160.0, 480.0) } as usize / 4 * 4;
    if w < 480 && !cx.drafts() { cx.note("Many dots need thousands of steps here, so the picture has fewer dots than others") }
    let h = w * 3 / 4;
    let d = wide / w as f64;
    let mut dots = Vec::with_capacity(w * h * 3);
    for j in 0..h {
        let mut work = 0u64;
        for i in 0..w {
            let p = [at[0] + (i as f64 + 0.5 - w as f64 / 2.0) * d, at[1] + (h as f64 / 2.0 - j as f64 - 0.5) * d];
            let (t, k) = dot(p);
            work += k as u64;
            dots.extend(t.map_or([0, 0, 0], colour));
        }
        cx.spend(6 * work + 100 * w as u64)?;
    }
    let (a, b) = (wide / 2.0, wide * 3.0 / 8.0);
    Ok((Pixels::new(w, h, 3, dots).png(), [[at[0] - a, at[1] - b], [at[0] + a, at[1] + b]]))
}
/// How often the rule is repeated: more the closer one looks.
fn limit(cx: &mut Cx, given: &Expr, wide: f64, whole: f64) -> R<u32> {
    if given.is_sym("Automatic") { return Ok((250.0 + 180.0 * (whole / wide).log2().max(0.0)) as u32) }
    match given.as_i64() { Some(n) if (10..=20_000).contains(&n) => Ok(n as u32), _ => cx.refuse(No::Input, "MaxIterations is a whole number from 10 to 20,000") }
}
fn window(cx: &mut Cx, wide: &Expr) -> R<f64> {
    let w = float(cx, wide)?;
    if !(w > 0.0 && w <= 100.0) { return cx.refuse(No::Input, "The width of the picture is a number above 0 and at most 100") }
    // Below that two neighbouring dots would be the same machine number
    if w < 1e-11 { return cx.refuse(No::Unsupported, "Deeper than a width of 10^(-11) the machine numbers used here cannot tell neighbouring dots apart") }
    Ok(w)
}
pub fn mandelbrot(cx: &mut Cx, a: &[Expr]) -> R {
    let c = complex(cx, &a[0])?;
    let at = [float(cx, &c[0])?, float(cx, &c[1])?];
    let wide = window(cx, &a[1])?;
    let most = limit(cx, &a[2], wide, 3.0)?;
    let (png, f) = image(cx, at, wide, most, None)?;
    cx.note(say!("Black dots did not leave the circle of radius 2 in {most} steps, so close to the edge a few may be black that do not belong. The colour says how soon the others left", most = most as i64));
    let p = Picture::new([f[0][0], f[1][0]], [f[0][1], f[1][1]]).say(say!("The Mandelbrot set, {wide} wide around {at}", wide = a[1].clone(), at = a[0].clone()));
    let new = call("Plus", vec![Expr::sym("x"), call("Times", vec![Expr::sym("I"), Expr::sym("y")])]);
    let p = p.handle(at, Way::Plane([[f[0][0], f[1][0]], [f[0][1], f[1][1]]]), &["x", "y"], &[("#1", new)]).grip("the middle of the picture", None);
    done(with_image(p.done(), f, &png))
}
pub fn julia(cx: &mut Cx, a: &[Expr]) -> R {
    let c = complex(cx, &a[0])?;
    let c = [float(cx, &c[0])?, float(cx, &c[1])?];
    if c[0].hypot(c[1]) > 4.0 { return cx.refuse(No::Input, "Take a number c that is at most 4 away from 0; for others the set is fine dust around two points") }
    let wide = window(cx, &a[1])?;
    let most = limit(cx, &a[2], wide, 4.0)?;
    let (png, f) = image(cx, [0.0, 0.0], wide, most, Some(c))?;
    cx.note(say!("Black dots stay near for {most} steps of z^2 + c. If c belongs to the Mandelbrot set, the set is in one piece, and otherwise it is dust", most = most as i64));
    let new = call("Plus", vec![Expr::sym("x"), call("Times", vec![Expr::sym("I"), Expr::sym("y")])]);
    let p = Picture::new([f[0][0], f[1][0]], [f[0][1], f[1][1]]).say(say!("The Julia set for c = {c}", c = a[0].clone()));
    let p = if (f[0][0]..f[1][0]).contains(&c[0]) && (f[0][1]..f[1][1]).contains(&c[1]) { p.handle(c, Way::Plane([[f[0][0], f[1][0]], [f[0][1], f[1][1]]]), &["x", "y"], &[("#1", new)]).grip("the number c", None) } else { p };
    done(with_image(p.done(), f, &png))
}
/// Does a small circle around z lie inside itself after p steps, or fewer if it comes back sooner? Its radius grows by the size
/// of the slope, and by more than machine numbers can be off. Then the row stays near for ever.
fn trapped(z: [f64; 2], c: [f64; 2], p: i64) -> Option<i64> {
    [1e-3, 1e-4, 1e-5, 1e-6].into_iter().find_map(|r| {
        let (mut a, mut s) = (z, r);
        (1..=p).find(|_| {
            s = 2.0 * a[0].hypot(a[1]) * s * (1.0 + 1e-12) + s * s + 1e-14;
            a = [a[0] * a[0] - a[1] * a[1] + c[0], 2.0 * a[0] * a[1] + c[1]];
            (a[0] - z[0]).hypot(a[1] - z[1]) + s < r * (1.0 - 1e-9)
        })
    })
}
pub fn member(cx: &mut Cx, a: &[Expr]) -> R {
    let c = complex(cx, &a[0])?;
    let exact: Option<[Rat; 2]> = match (c[0].as_rat(), c[1].as_rat()) { (Some(x), Some(y)) => Some([x, y]), _ => None };
    let truth = |b| done(Expr::bool(b));
    // For other numbers a fraction near by, and how far it may be off
    let (x, y, mut off) = match &exact {
        Some([x, y]) => (x.clone(), y.clone(), Rat::zero()),
        None => {
            cx.rests_on(Basis::Machine);
            let r = |cx: &mut Cx, e: &Expr| -> R<Rat> { let v = float(cx, e)?; match Rat::from_f64(v) { Some(v) => Ok(v), None => cx.refuse(No::Input, "A number is needed here") } };
            (r(cx, &c[0])?, r(cx, &c[1])?, Rat::frac(1, 1 << 48))
        }
    };
    let n = |k: i64| Rat::from(k);
    let sq = |a: &Rat| a * a;
    if &sq(&x) + &sq(&y) > n(4) && (exact.is_some() || &sq(&x) + &sq(&y) > n(5)) { cx.note("It is more than 2 away from 0, and no number of the set is"); return truth(false) }
    if exact.is_some() {
        if y.is_zero() { cx.note("On the real line the set is exactly the piece from -2 to 1/4"); return truth(x >= n(-2) && x <= Rat::frac(1, 4)) }
        let d = &x - &Rat::frac(1, 4);
        let q = &sq(&d) + &sq(&y);
        if &q * &(&q + &d) <= &sq(&y) / &n(4) { cx.note("It lies in the large heart-shaped part, where the row comes to rest"); return truth(true) }
        if &sq(&(&x + &n(1))) + &sq(&y) <= Rat::frac(1, 16) { cx.note("It lies in the round part around -1, where the row goes to and fro between two places"); return truth(true) }
        // The row itself, while its fractions stay short: a value that comes back settles it
        let mut seen = vec![[Rat::zero(), Rat::zero()]];
        for _ in 0..40 {
            let [u, v] = &seen[seen.len() - 1];
            let z = [&(&sq(u) - &sq(v)) + &x, &(&(u * v) * &n(2)) + &y];
            if &sq(&z[0]) + &sq(&z[1]) > n(4) { cx.note(say!("After {k} steps of z^2 + c it is more than 2 away from 0", k = seen.len() as i64)); return truth(false) }
            if seen.contains(&z) { cx.note(say!("After {k} steps of z^2 + c the values repeat, so they stay near for ever", k = seen.len() as i64)); return truth(true) }
            if z.iter().any(|z| z.den().bits() > 400) { break }
            seen.push(z);
        }
    }
    // With fractions cut off after 300 binary places and a bound for what that can do
    let cut = |r: &Rat| { let p = Rat::from(1i64 << 60); let p = &(&(&p * &p) * &(&p * &p)) * &p; &Rat::from((r * &p).floor()) / &p };
    let tiny = { let p = Rat::frac(1, 1 << 60); &(&(&p * &p) * &(&p * &p)) * &Rat::frac(1, 1 << 59) };
    let c_off = off.clone();
    let (mut u, mut v) = (x.clone(), y.clone());
    let c = [x.to_f64(), y.to_f64()];
    // Where the row was at a power of two, to see whether it comes back
    let (mut old, mut then) = ([f64::NAN; 2], 0);
    for k in 1..=2000i64 {
        cx.spend(2000)?;
        // |z| - off > 2: with |z|^2 > (2 + off)^2
        let w = &n(2) + &off;
        if &sq(&u) + &sq(&v) > sq(&w) { cx.note(say!("After {k} steps of z^2 + c it is more than 2 away from 0", k)); return truth(false) }
        let z = [u.to_f64(), v.to_f64()];
        if (z[0] - old[0]).hypot(z[1] - old[1]) < 1e-7 && off < Rat::frac(1, 1 << 40) {
            if let Some(p) = trapped(z, c, k - then) { cx.note(say!("From step {k} on every row that starts in a small circle around z is back in it after {p} steps, so it stays near for ever", k, p)); return truth(true) }
        }
        if k & (k - 1) == 0 { (old, then) = (z, k) }
        let (a, b) = (&(&sq(&u) - &sq(&v)) + &x, &(&(&u * &v) * &n(2)) + &y);
        // The error of z^2 is at most 2 |z| off + off^2
        let size = Rat::from_f64(z[0].hypot(z[1]) * 1.000001 + 1e-9).unwrap_or(n(3));
        off = cut(&(&(&(&(&(&size * &off) * &n(2)) + &sq(&off)) + &c_off) + &(&tiny * &n(2))));
        (u, v) = (cut(&a), cut(&b));
        if off > Rat::frac(1, 2) { break }
    }
    cx.refuse(No::Undefined, "It stays near for as long as could be followed with certainty. So it lies in the set or very close to its edge, and nobody can tell from that which")
}
