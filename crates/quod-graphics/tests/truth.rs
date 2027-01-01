//! Checks against values computed elsewhere (mpmath with 60 digits, SymPy, or by hand).
#[path = "data/reference.rs"]
mod reference;
use quod_expr::{parse, Expr};
use quod_graphics::iv::Iv;
use quod_graphics::prog::{Prog, J};
use quod_graphics::scene::*;
use quod_graphics::*;

fn go(s: &str) -> Result<Scene, String> {
    draw(&parse(s).unwrap(), &Request::default())
}
fn ok(s: &str) -> Scene {
    go(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}
fn flat(s: &Scene) -> &Scene2 {
    match &s.view { View::Flat(f) => f, _ => panic!("not flat") }
}
fn xs(s: &Scene, k: Kind) -> Vec<f64> {
    flat(s).features.iter().filter(|f| f.kind == k).map(|f| f.x).collect()
}
fn lines(s: &Scene) -> Vec<Vec<[f64; 2]>> {
    flat(s).items.iter().filter_map(|i| if let Item::Lines { style, paths } = i { (style.dash == Dash::Solid).then_some(paths.clone()) } else { None }).flatten().collect()
}
#[track_caller]
fn near(got: &[f64], want: &[f64], tol: f64) {
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() <= tol), "{got:?} is not {want:?}");
}

// ---------- intervals ----------
#[test]
fn enclosures_contain_the_true_values() {
    for (f, x, w) in reference::REF {
        let e = parse(f).unwrap();
        let p = Prog::new(&e, &[Expr::sym("x")], &[]).unwrap();
        assert!(p.sure, "{f}");
        let j = p.run(&[J::<Iv, 1>::var(Iv::pt(*x), 0)], &mut vec![]);
        for (k, v) in [j.v, j.d[0], j.h].into_iter().enumerate() {
            // the truth lies strictly between two neighbouring doubles
            assert!(v.lo <= w[2 * k + 1] && v.hi >= w[2 * k], "{f} at {x}, derivative {k}: {v:?} misses {:?}", &w[2 * k..2 * k + 2]);
            let tight = if f.starts_with("Gamma") { 1e-9 } else { 1e-11 };
            assert!(v.width() <= tight * (1.0 + v.mag()), "{f} at {x}, derivative {k}: {v:?} is too wide");
        }
    }
}
/// xorshift, so that runs repeat
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}
#[test]
fn boxes_contain_every_sample() {
    let fs = ["Sin[x] y", "x^2 - y^3", "x/y", "Tan[x + y]", "Sqrt[x y]", "Log[x^2 + y]", "x^y", "Floor[x] + y", "Mod[x, y]", "Max[x, y] - Min[x, 1]", "Abs[x - y]^(1/2)", "If[x < y, x^2, y - 3]", "Gamma[x] + y", "Sec[x] Csc[y]", "ArcTan[x, y]", "Erf[x y]", "x^-3 + y", "Sign[x] Cos[y]", "CubeRoot[x] + y^4", "Cosh[x] - Sinh[y]", "ArcSin[x/3] ArcCos[y/4]", "Exp[-x^2] + Tanh[y]", "Ceiling[x y]", "Round[x] - Cot[y]"];
    let v = [Expr::sym("x"), Expr::sym("y")];
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    let mut done = 0;
    for f in fs {
        let p = Prog::new(&parse(f).unwrap(), &v, &[]).unwrap_or_else(|e| panic!("{f}: {e}"));
        for _ in 0..400 {
            let w = 10f64.powf(-3.0 * r.unit());
            let b: [Iv; 2] = std::array::from_fn(|_| { let a = 6.0 * r.unit() - 3.0; Iv::new(a, a + w) });
            let i = p.iv(&b);
            for _ in 0..12 {
                let t: [f64; 2] = std::array::from_fn(|k| b[k].lo + (b[k].hi - b[k].lo) * r.unit());
                let y = p.f(&t);
                if y.is_nan() { continue }
                done += 1;
                assert!(!i.none(), "{f} on {b:?} was said to be undefined but is {y} at {t:?}");
                assert!(y >= i.lo - 1e-13 * y.abs() && y <= i.hi + 1e-13 * y.abs(), "{f}: {y} at {t:?} lies outside {i:?}");
            }
        }
    }
    assert!(done > 50_000);
}

// ---------- notable points ----------
#[test]
fn roots_and_turning_points_match_sympy() {
    let s = ok("Plot[x^5 - 4 x + 1, {x, -2, 2}]");
    near(&xs(&s, Kind::Root), &[-1.470_818_204_817_975_4, 0.250_245_340_932_336_5, 1.343_246_088_957_207_5], 1e-14);
    near(&xs(&s, Kind::Max), &[-0.945_741_609_003_175_8], 1e-12);
    near(&xs(&s, Kind::Min), &[0.945_741_609_003_175_8], 1e-12);
    assert!(flat(&s).features.iter().filter(|f| f.kind == Kind::Root).all(|f| f.grade == Grade::Rigorous && f.lo <= f.x && f.x <= f.hi));

    let s = ok("Plot[(x^3 - x)/(x^2 - 4), {x, -5, 5}]");
    near(&xs(&s, Kind::Root), &[-1.0, 0.0, 1.0], 0.0);
    near(&xs(&s, Kind::Pole), &[-2.0, 2.0], 0.0);
    near(&xs(&s, Kind::Max), &[-3.259_367_328_636_003_7, 0.613_616_017_571_413_1], 1e-11);
    near(&xs(&s, Kind::Min), &[-0.613_616_017_571_413_1, 3.259_367_328_636_003_7], 1e-11);

    let s = ok("Plot[Gamma[x], {x, -4, 4}]");
    near(&xs(&s, Kind::Pole), &[-4.0, -3.0, -2.0, -1.0, 0.0], 0.0);
    near(&xs(&s, Kind::Min), &[-3.635_293_366_436_901, -1.573_498_473_162_390_5, 1.461_632_144_968_362_3], 1e-9);
    near(&xs(&s, Kind::Max), &[-2.610_720_868_444_144_6, -0.504_083_008_264_455_4], 1e-9);

    let s = ok("Plot[Sin[x]/x, {x, 1, 9}]");
    near(&xs(&s, Kind::Min), &[4.493_409_457_909_064], 1e-12);
    near(&xs(&s, Kind::Max), &[7.725_251_836_937_707], 1e-12);

    let s = ok("Plot[{Cos[x], x}, {x, -1, 2}]");
    near(&xs(&s, Kind::Crossing), &[0.739_085_133_215_160_6], 1e-12);
    let s = ok("Plot[x^x, {x, 0, 2}]");
    let m = flat(&s).features.iter().find(|f| f.kind == Kind::Min).unwrap();
    near(&[m.x, m.y], &[0.367_879_441_171_442_3, 0.692_200_627_555_346_4], 1e-9);
}
#[test]
fn exact_names_are_exact() {
    let s = ok("Plot[Sin[x], {x, 0, 7}]");
    let t: Vec<&str> = flat(&s).features.iter().map(|f| f.text.as_str()).collect();
    for w in ["Root at x = 0", "Root at x = π", "Root at x = 2π", "Local maximum at x = π/2, value 1", "Local minimum at x = 3π/2, value −1"] { assert!(t.contains(&w), "{w} not in {t:?}") }
    assert!(flat(&s).features.iter().all(|f| f.grade == Grade::Exact));
    // 22/7 is close to Pi, but it isn't Pi, and 1.4142 isn't Sqrt[2]
    let s = ok("Plot[Sin[x - 22/7 + Pi], {x, 3, 13/4}]");
    let r = flat(&s).features.iter().find(|f| f.kind == Kind::Root).unwrap();
    near(&[r.x], &[22.0 / 7.0], 1e-14);
    assert!(!r.text.contains('π'), "{}", r.text);
    let s = ok("Plot[x^2 - 2, {x, 0, 2}]");
    assert_eq!(flat(&s).features[0].text, "Root at x ≈ 1.41421");
}
#[test]
fn underflow_is_not_a_root() {
    for f in ["Plot[Exp[-x^2], x]", "Plot[Exp[x], {x, -1000, 1000}]", "Plot[Exp[-x^2], {x, -100, 100}]"] { assert_eq!(xs(&ok(f), Kind::Root), [0.0; 0], "{f}") }
    near(&xs(&ok("Plot[x Exp[-x^2], {x, -100, 100}]"), Kind::Root), &[0.0], 0.0);
    near(&xs(&ok("Plot[x^200, {x, -1, 1}]"), Kind::Root), &[0.0], 0.0);
    // never zero, although it comes within 10^-9
    assert_eq!(xs(&ok("Plot[(x - 1)^2 + 10^-9, {x, 0, 3}]"), Kind::Root), [0.0; 0]);
}

// ---------- truthful curves ----------
/// Does any drawn piece join two sides of `at`?
fn crosses(s: &Scene, at: f64) -> bool {
    lines(s).iter().any(|p| p.windows(2).any(|w| w[0][0] < at - 1e-7 && w[1][0] > at + 1e-7))
}
#[test]
fn breaks_are_never_joined() {
    for (f, at) in [("Tan[x], {x, -5, 5}", &[-1.5707963267948966, 1.5707963267948966][..]), ("1/x, {x, -3, 3}", &[0.0]), ("Floor[x], {x, -3, 3}", &[-2.0, -1.0, 0.0, 1.0, 2.0]), ("1/(x - 1/7)^3, {x, -1, 1}", &[1.0 / 7.0]), ("If[x < 1/3, 0, 10^-3], {x, 0, 1}", &[1.0 / 3.0]), ("Exp[1/x], {x, -1, 1}", &[0.0]), ("ArcTan[1/x], {x, -1, 1}", &[0.0])] {
        let s = ok(&format!("Plot[{f}]"));
        assert_eq!(s.status.grade, Grade::Rigorous, "{f}");
        for a in at { assert!(!crosses(&s, *a), "{f} is joined across {a}") }
    }
    near(&xs(&ok("Plot[Exp[1/x], {x, -1, 1}]"), Kind::Pole), &[0.0], 1e-9);
    // a kink is not a break
    let s = ok("Plot[Abs[x - 1/3], {x, 0, 1}]");
    assert!(crosses(&s, 1.0 / 3.0));
    near(&xs(&ok("Plot[Floor[x], {x, -3/2, 3/2}]"), Kind::Jump), &[-1.0, 0.0, 1.0], 0.0);
    // Values that are only the noise of rounding beside a hole are no pole
    for f in ["(x^2 - 1)/(x - 1)", "(x^2 - 2x + 1)/(x - 1)^2", "2x/(x - 1) - (x^2 - 1)/(x - 1)^2"] {
        let s = ok(&format!("Plot[{f}, {{x, -3, 3}}]"));
        assert_eq!((xs(&s, Kind::Hole), xs(&s, Kind::Pole)), (vec![1.0], vec![]), "{f}");
    }
    let e = ok("Plot[Sqrt[x^2 - 1], {x, -3, 3}]");
    near(&xs(&e, Kind::Edge), &[-1.0, 1.0], 0.0);
    assert!(!crosses(&e, 0.0));
}
#[test]
fn spikes_are_found_wherever_they_are() {
    let mut r = Rng(42);
    for _ in 0..12 {
        let at = (r.unit() * 1e6).round() / 1e6;
        let s = ok(&format!("Plot[1/(1 + 10^10 (x - {at})^2), {{x, 0, 1}}]"));
        assert_eq!(s.status.grade, Grade::Rigorous);
        near(&xs(&s, Kind::Max), &[at], 1e-9);
        let top = lines(&s).iter().flatten().map(|p| p[1]).fold(0.0, f64::max);
        let band = flat(&s).items.iter().any(|i| matches!(i, Item::Dense { boxes, .. } if boxes.iter().any(|b| b[0] <= at && b[1] >= at && b[3] >= 0.99)));
        assert!(top > 0.99 || band, "spike at {at} missing, top {top}");
        assert!(flat(&s).y.hi >= 1.0);
    }
}
#[test]
fn curves_stay_within_a_pixel() {
    for (f, a, b) in [("Sin[x^2]", -4.0, 4.0), ("Exp[-x] Sin[20 x]", 0.0, 3.0), ("Sqrt[x]", 0.0, 9.0), ("x^3 - x", -2.0, 2.0), ("Gamma[x]", 0.2, 5.0)] {
        let s = ok(&format!("Plot[{f}, {{x, {a}, {b}}}]"));
        let p = Prog::new(&parse(f).unwrap(), &[Expr::sym("x")], &[]).unwrap();
        let (y0, y1) = (flat(&s).y.lo, flat(&s).y.hi);
        let mut n = 0;
        for l in lines(&s) {
            for w in l.windows(2) {
                for t in [0.25, 0.5, 0.8] {
                    let x = w[0][0] + (w[1][0] - w[0][0]) * t;
                    let y = w[0][1] + (w[1][1] - w[0][1]) * t;
                    if y < y0 || y > y1 { continue }
                    // distance to the curve in pixels, measured along the steeper direction
                    let d = (y - p.f(&[x])).abs() / (y1 - y0) * 400.0;
                    let slope = ((w[1][1] - w[0][1]) / (y1 - y0) * 400.0 / ((w[1][0] - w[0][0]) / (b - a) * 640.0)).abs();
                    assert!(d / (1.0 + slope * slope).sqrt() < 0.75, "{f} is {d} px off at {x}");
                    n += 1;
                }
            }
        }
        assert!(n > 30, "{f}: {n}");
    }
}
/// Distance in pixels from a point to everything drawn.
fn reach(s: &Scene, x: f64, y: f64) -> f64 {
    let f = flat(s);
    let to = |p: [f64; 2]| [(p[0] - x) / (f.x.hi - f.x.lo) * 640.0, (p[1] - y) / (f.y.hi - f.y.lo) * 400.0];
    let mut best = f64::INFINITY;
    for i in &f.items {
        match i {
            Item::Lines { paths, .. } => for p in paths { for w in p.windows(2) {
                let (a, b) = (to(w[0]), to(w[1]));
                let d = [b[0] - a[0], b[1] - a[1]];
                let l = d[0] * d[0] + d[1] * d[1];
                let t = if l > 0.0 { (-(a[0] * d[0] + a[1] * d[1]) / l).clamp(0.0, 1.0) } else { 0.0 };
                best = best.min((a[0] + t * d[0]).hypot(a[1] + t * d[1]));
            } },
            Item::Dots { pts, .. } => for p in pts { let a = to(*p); best = best.min(a[0].hypot(a[1])) },
            Item::Dense { boxes, .. } | Item::Unresolved { boxes, .. } => for b in boxes { let a = to([x.clamp(b[0], b[1]), y.clamp(b[2], b[3])]); best = best.min(a[0].hypot(a[1])) },
            _ => {}
        }
    }
    best
}
/// The function's own values, taken anywhere, must lie on what was drawn.
#[test]
fn nothing_is_left_out() {
    let mut r = Rng(0xdead_beef_1234_5677);
    let part = ["x", "Sin[7 x]", "1/(x - 1/3)", "Floor[2 x]", "Exp[-50 x^2]", "Tan[3 x]", "Sqrt[x + 1]", "Abs[x - 1]", "Log[x + 2]", "Mod[x, 1/2]", "If[x > 1/5, 1, -x]", "1/(1 + 10^6 (x - 1/7)^2)", "x^3", "Gamma[x + 1/9]", "Sign[Sin[9 x]]", "Cos[20/x]", "ArcTan[9 x]", "x^(1/3)"];
    let mut seen = 0;
    for _ in 0..70 {
        let mut p = || part[(r.unit() * part.len() as f64) as usize];
        let (a, b, c) = (p(), p(), p());
        let f = match (r.unit() * 5.0) as usize { 0 => format!("({a}) ({b})"), 1 => format!("({a}) + ({b}) ({c})"), 2 => format!("({a})/({b})"), 3 => format!("Sin[({a}) + ({b})]"), _ => format!("Max[{a}, {b}] - ({c})") };
        let Ok(s) = go(&format!("Plot[{f}, {{x, -2, 2}}]")) else { continue };
        let q = Prog::new(&parse(&f).unwrap(), &[Expr::sym("x")], &[]).unwrap();
        for _ in 0..150 {
            let x = 4.0 * r.unit() - 2.0;
            let y = q.f(&[x]);
            if y.is_nan() || y < flat(&s).y.lo || y > flat(&s).y.hi { continue }
            let d = reach(&s, x, y);
            assert!(d < 1.5, "{f}: ({x}, {y}) is {d} px from anything drawn");
            seen += 1;
        }
    }
    assert!(seen > 4000, "{seen}");
}
/// Wherever an equation changes sign between two neighbours, a curve is drawn between them.
#[test]
fn no_branch_is_left_out() {
    let mut r = Rng(0x1357_9bdf_0246_8ace);
    for f in ["Sin[x^2 + y^2] - Cos[x y]", "x^3 + y^3 - 3 x y", "Sin[3 x] Cos[2 y] - 1/5", "Exp[x y] - 2 + y", "y^2 - x^3 + 2 x - 1/9", "(x^2 + y^2 - 1)^3 - x^2 y^3", "Sin[x] - y Cos[5 x]", "x^4 + y^4 - 3 x^2 + y"] {
        let s = ok(&format!("ContourPlot[{f} == 0, {{x, -3, 3}}, {{y, -3, 3}}]"));
        let p = Prog::new(&parse(f).unwrap(), &[Expr::sym("x"), Expr::sym("y")], &[]).unwrap();
        let mut seen = 0;
        for _ in 0..12_000 {
            let (x, y) = (5.8 * r.unit() - 2.9, 5.8 * r.unit() - 2.9);
            if p.f(&[x, y]) * p.f(&[x + 0.02, y + 0.01]) >= 0.0 { continue }
            let d = reach(&s, x + 0.01, y + 0.005);
            assert!(d < 2.5, "{f} has a branch at ({x}, {y}), {d} px from anything drawn");
            seen += 1;
        }
        assert!(seen > 20, "{f}: {seen}");
    }
}
#[test]
fn wild_curves_say_so() {
    let s = ok("Plot[Sin[1/x], {x, -1, 1}]");
    assert!(flat(&s).items.iter().any(|i| matches!(i, Item::Dense { boxes, .. } if !boxes.is_empty() && boxes.iter().all(|b| b[2] >= -1.001 && b[3] <= 1.001))));
    assert!(s.notes.iter().any(|n| n.contains("at least")), "endless roots were counted: {:?}", s.notes);
    let s = ok("Plot[Mod[10^6 x, 1], {x, 0, 1}]");
    assert!(flat(&s).items.iter().any(|i| matches!(i, Item::Dense { boxes, .. } if !boxes.is_empty() && boxes.iter().all(|b| b[2] >= -1e-3 && b[3] <= 1.001))));
    let s = ok("Plot[Tan[1/x], {x, -1, 1}]");
    assert_eq!(s.status.grade, Grade::Estimate);
    assert!(flat(&s).items.iter().any(|i| matches!(i, Item::Unresolved { boxes, .. } if !boxes.is_empty())));
}
#[test]
fn automatic_windows_show_what_matters() {
    for (f, see) in [("(2 x + 1)/(x - 1)", &[-0.5, 1.0][..]), ("x^3 - 3 x", &[-1.75, 0.0, 1.75]), ("Exp[-(x - 40)^2]", &[39.0, 40.0, 41.0]), ("Log[x]", &[0.0, 1.0]), ("(x - 100) (x - 101)", &[100.0, 100.5, 101.0]), ("x^2 - 10^6", &[-1000.0, 0.0, 1000.0])] {
        let s = ok(&format!("Plot[{f}, x]"));
        let a = &flat(&s).x;
        assert!(see.iter().all(|x| a.lo <= *x && *x <= a.hi), "{f}: {} to {}", a.lo, a.hi);
        let w = see[see.len() - 1] - see[0];
        assert!(a.hi - a.lo < 12.0 * w.max(1.0), "{f}: {} to {} is too wide", a.lo, a.hi);
    }
}
#[test]
fn limits_far_out() {
    let far = |f: &str| -> Vec<(f64, f64, Grade)> { flat(&ok(f)).features.iter().filter(|f| f.kind == Kind::Asymptote).map(|f| (f.x, f.y, f.grade)).collect() };
    for (x, y, _) in far("Plot[(2 x + 1)/(x - 1), {x, -30, 30}]") { assert!(x.is_infinite() && (y - 2.0).abs() < 1e-9) }
    assert_eq!(far("Plot[1/x, {x, -9, 9}]").iter().map(|t| (t.1, t.2)).collect::<Vec<_>>(), [(0.0, Grade::Exact); 2]);
    assert!(far("Plot[Sin[x], {x, -9, 9}]").is_empty());
    assert!(far("Plot[Log[x], {x, 1, 9}]").is_empty());
}

// ---------- curves given by equations ----------
fn pieces(s: &Scene) -> (usize, usize) {
    let l = lines(s);
    let closed = l.iter().filter(|p| p[0] == p[p.len() - 1]).count();
    (closed, l.len() - closed)
}
#[test]
fn implicit_curves_have_the_right_pieces() {
    for (f, closed, open) in [
        ("x^2 + y^2 == 1, {x, -2, 2}, {y, -2, 2}", 1, 0),
        ("(x^2 + y^2 - 1) ((x - 3)^2 + y^2 - 1/4) == 0, {x, -2, 4}, {y, -2, 2}", 2, 0),
        // a tiny circle that a coarse grid would miss
        ("(x - 1/3)^2 + (y - 1/5)^2 == 10^-5, {x, -2, 2}, {y, -2, 2}", 1, 0),
        // two ovals a hair apart, then merged: Cassini ovals
        ("(x^2 + y^2)^2 - 2 (x^2 - y^2) + 1 == 99/100, {x, -2, 2}, {y, -2, 2}", 2, 0),
        ("(x^2 + y^2)^2 - 2 (x^2 - y^2) + 1 == 101/100, {x, -2, 2}, {y, -2, 2}", 1, 0),
        ("x y == 1, {x, -4, 4}, {y, -4, 4}", 0, 2),
        ("1/(x y) == 1, {x, -4, 4}, {y, -4, 4}", 0, 2),
        ("y^2 == x^3 - x, {x, -2, 2}, {y, -2, 2}", 1, 1),
        ("Tan[x] == y, {x, -4, 4}, {y, -4, 4}", 0, 3),
        ("Cos[x] + Cos[y] == 1, {x, -4, 4}, {y, -4, 4}", 1, 0),
    ] {
        let s = ok(&format!("ContourPlot[{f}]"));
        assert_eq!(pieces(&s), (closed, open), "{f}");
        assert_eq!(s.status.grade, Grade::Rigorous, "{f}: {}", s.status.reason);
        // every point drawn satisfies the equation
        let e = parse(f.split(", {").next().unwrap()).unwrap();
        let [a, b] = e.args_of("Equal").unwrap() else { panic!() };
        let v = [Expr::sym("x"), Expr::sym("y")];
        let (p, q) = (Prog::new(a, &v, &[]).unwrap(), Prog::new(b, &v, &[]).unwrap());
        for t in lines(&s).iter().flatten() {
            let j = p.run(&[J::<f64, 2>::var(t[0], 0), J::var(t[1], 1)], &mut vec![]);
            let g = j.d[0].hypot(j.d[1]).max(1e-3);
            assert!((j.v - q.f(t)).abs() / g < 0.02, "{f}: ({}, {}) is off the curve", t[0], t[1]);
        }
    }
}
#[test]
fn singular_points_are_marked() {
    let s = ok("ContourPlot[y^2 == x^3 + x^2, {x, -2, 2}, {y, -2, 2}]");
    let f: Vec<_> = flat(&s).features.iter().filter(|f| f.kind == Kind::Singular).collect();
    assert_eq!(f.len(), 1);
    assert!(f[0].x == 0.0 && f[0].y == 0.0 && f[0].text.contains("4 branches"));
    let s = ok("ContourPlot[x^2 + y^2 == 0]");
    assert!(flat(&s).features[0].text.contains("Isolated point at (0, 0)"));
    assert!(go("ContourPlot[x^2 + y^2 == -1/1000]").unwrap_err().contains("proved"));
}
#[test]
fn regions_have_the_right_area() {
    let area = |s: &Scene| -> f64 { flat(s).items.iter().filter_map(|i| if let Item::Area { loops, .. } = i { Some(loops) } else { None }).flatten().map(|l| (0..l.len()).map(|i| { let (p, q) = (l[i], l[(i + 1) % l.len()]); (p[0] * q[1] - p[1] * q[0]) / 2.0 }).sum::<f64>()).sum::<f64>().abs() };
    for (f, a) in [("x^2 + y^2 < 1, {x, -2, 2}, {y, -2, 2}", std::f64::consts::PI), ("1 < x^2 + y^2 < 4 && y > 0, {x, -3, 3}, {y, -3, 3}", 1.5 * std::f64::consts::PI), ("Abs[x] + Abs[y] <= 1 || (x - 3)^2 + y^2 < 1/4, {x, -2, 4}, {y, -3, 3}", 2.0 + std::f64::consts::PI / 4.0), ("! (x > 0), {x, -1, 1}, {y, -1, 1}", 2.0)] {
        let s = ok(&format!("RegionPlot[{f}]"));
        assert!((area(&s) - a).abs() < 0.012 * a, "{f}: {} is not {a}", area(&s));
    }
}

// ---------- space ----------
fn solid(s: &Scene) -> &mesh::Scene3 {
    match &s.view { View::Solid(f) => f, _ => panic!("not solid") }
}
/// Vertices minus edges plus faces, and the number of edges with only one face,
/// after merging vertices in the same place.
fn euler(m: &mesh::Mesh, eps: f64) -> (i64, usize) {
    use std::collections::{HashMap, HashSet};
    let key = |p: [f64; 3]| p.map(|x| (x / eps).round() as i64);
    let mut id = HashMap::new();
    let mut edges: HashMap<(usize, usize), usize> = HashMap::new();
    let (mut faces, mut used) = (0, HashSet::new());
    for t in &m.tri {
        let v = t.map(|i| { let n = id.len(); *id.entry(key(m.pos[i as usize])).or_insert(n) });
        if v[0] == v[1] || v[1] == v[2] || v[0] == v[2] { continue }
        faces += 1;
        for (a, b) in [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])] { *edges.entry((a.min(b), a.max(b))).or_default() += 1; used.insert(a); }
    }
    (used.len() as i64 - edges.len() as i64 + faces, edges.values().filter(|n| **n == 1).count())
}
#[test]
fn surfaces_are_close_and_whole() {
    let s = ok("Plot3D[Sin[x] Cos[y] + x/9, {x, -3, 3}, {y, -3, 3}]");
    assert_eq!(s.status.grade, Grade::Rigorous);
    let m = &solid(&s).surfaces[0].mesh;
    for t in &m.tri {
        let c: [f64; 3] = std::array::from_fn(|k| t.iter().map(|&i| m.pos[i as usize][k]).sum::<f64>() / 3.0);
        assert!((c[2] - c[0].sin() * c[1].cos() - c[0] / 9.0).abs() < 0.004 * 2.8);
    }
    // a disc has Euler characteristic 1, a torus 0
    assert_eq!(euler(m, 1e-9).0, 1);
    let s = ok("ParametricPlot3D[{(3 + Cos[v]) Cos[u], (3 + Cos[v]) Sin[u], Sin[v]}, {u, 0, 2 Pi}, {v, 0, 2 Pi}]");
    assert_eq!(euler(&solid(&s).surfaces[0].mesh, 1e-7), (0, 0));
}
#[test]
fn implicit_surfaces_are_closed() {
    for (f, chi) in [("x^2 + y^2 + z^2 == 1", 2), ("(x^2 + y^2 + z^2 + 9/16)^2 == 4 (x^2 + y^2) * 25/36", 0), ("x^4 + y^4 + z^4 - (x^2 + y^2 + z^2) == -2/5", -8)] {
        let s = ok(&format!("ContourPlot3D[{f}, {{x, -3/2, 3/2}}, {{y, -3/2, 3/2}}, {{z, -3/2, 3/2}}]"));
        let m = &solid(&s).surfaces[0].mesh;
        assert_eq!(euler(m, 1e-9), (chi, 0), "{f}");
        if chi == 2 { for p in &m.pos { assert!((p.iter().map(|x| x * x).sum::<f64>() - 1.0).abs() < 1e-3) } }
    }
}
#[test]
fn surfaces_stop_where_the_function_does() {
    let s = ok("Plot3D[Sqrt[4 - x^2 - y^2], {x, -2, 2}, {y, -2, 2}]");
    let m = &solid(&s).surfaces[0].mesh;
    let rim = m.pos.iter().filter(|p| p[2] < 1e-3).map(|p| p[0].hypot(p[1])).fold((9.0f64, 0.0f64), |a, r| (a.0.min(r), a.1.max(r)));
    assert!(rim.0 > 1.999 && rim.1 <= 2.0 + 1e-9, "{rim:?}");
    let s = ok("Plot3D[Floor[x], {x, -3/2, 3/2}, {y, 0, 1}]");
    let m = &solid(&s).surfaces[0].mesh;
    assert!(m.tri.iter().all(|t| { let z = t.map(|i| m.pos[i as usize][2]); z[0] == z[1] && z[1] == z[2] }), "a jump was joined");
}
#[test]
fn solids_of_revolution() {
    let s = ok("RevolutionPlot3D[Sqrt[x], {x, 0, 4}, RevolutionAxis -> \"X\", Capped -> True]");
    let r = solid(&s).surfaces.iter().flat_map(|s| &s.mesh.pos).map(|p| (p[1].hypot(p[2]), p[0])).fold(0.0f64, |m, (r, x)| m.max(r - x.max(0.0).sqrt()));
    assert!(r < 0.01, "{r}");
}

// ---------- data ----------
#[test]
fn statistics_match_numpy() {
    // numpy.quantile([1, 2, 3, 4, 5, 20], [.25, .5, .75]) = 2.25, 3.5, 4.75
    assert_eq!([0.25, 0.5, 0.75].map(|q| data::quantile(&[1.0, 2.0, 3.0, 4.0, 5.0, 20.0], q)), [2.25, 3.5, 4.75]);
    let s = ok("Histogram[{1, 2, 2, 3, 3, 3, 4, 4, 9}]");
    let Some(Item::Bars { bars, .. }) = flat(&s).items.first() else { panic!() };
    assert_eq!(bars.iter().map(|b| b.0[3]).sum::<f64>(), 9.0);
    let s = ok("BarChart[{1, -2, 3}]");
    let Some(Item::Bars { bars, .. }) = flat(&s).items.first() else { panic!() };
    assert_eq!(bars.iter().map(|b| b.0[3]).collect::<Vec<_>>(), [1.0, -2.0, 3.0]);
}
#[test]
fn numbers_read_well() {
    use quod_graphics::ticks::*;
    for (v, d, s) in [(0.0, 6, "0"), (-1.5, 6, "−1.5"), (12345.0, 6, "12,345"), (1e7, 6, "10⁷"), (0.1 + 0.2, 6, "0.3"), (1.0 / 3.0, 3, "0.333"), (2.5e-9, 6, "2.5×10⁻⁹"), (999999.9, 3, "1,000,000")] { assert_eq!(number(v, d), s) }
    let t: Vec<String> = pi(-3.2, 3.2, 5.0).into_iter().map(|t| t.label).collect();
    assert_eq!(t, ["−π", "−π/2", "0", "π/2", "π"]);
    let t: Vec<f64> = linear(-1.0, 1.0, 5.0).into_iter().map(|t| t.at).collect();
    assert_eq!(t, [-1.0, -0.5, 0.0, 0.5, 1.0]);
}
/// Written as a product, the slope of x^4 - 1 is lost in rounding close to 0. That is one flat spot, not hundreds of notable points.
#[test]
fn a_flat_spot_is_one_point() {
    for f in ["(x-1)*(x+1)*(x^2+1)", "(x-1)*(x+1)*(x^2+x+1)*(x^2-x+1)"] {
        let s = ok(&format!("Plot[{f}, {{x, -1.6, 1.6}}]"));
        near(&xs(&s, Kind::Root), &[-1.0, 1.0], 1e-12);
        assert!(xs(&s, Kind::Min).iter().all(|x| x.abs() < 1e-9) && xs(&s, Kind::Max).is_empty(), "{f}: {:?}", flat(&s).features);
        assert!(!s.notes.iter().any(|n| n.contains("too many")), "{f}: {:?}", s.notes);
    }
}
/// Around a root that counts three times the digits are noise. A polynomial of degree n has at most n roots and n - 1 turning points.
#[test]
fn noise_at_a_multiple_root_is_no_crowd_of_points() {
    for f in ["(x + 2)^3", "x^3 + 6 x^2 + 12 x + 8", "(x - 1)^5"] {
        for w in [0.01, 5.0, 10.0, 60.0] {
            let s = ok(&format!("Plot[{f}, {{x, -{w} - 2, {w} + 1}}]"));
            assert!(xs(&s, Kind::Root).len() <= 1 && xs(&s, Kind::Min).len() + xs(&s, Kind::Max).len() == 0, "{f}: {:?}", flat(&s).features);
            assert!(!s.notes.iter().any(|n| n.contains("too many")), "{f}: {:?}", s.notes);
        }
    }
}
