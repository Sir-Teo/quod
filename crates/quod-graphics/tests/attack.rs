//! Inputs that once gave a wrong picture, a false claim or no answer in time.
//! Truths come from mpmath and SymPy, or are plain arithmetic.
#[path = "data/reference.rs"]
mod reference;
use quod_expr::{parse, Expr};
use quod_graphics::iv::Iv;
use quod_graphics::prog::{Prog, J};
use quod_graphics::scene::*;
use quod_graphics::*;
use std::time::Instant;

fn go(s: &str) -> Result<Scene, String> {
    draw(&parse(s).unwrap(), &Request::default())
}
#[track_caller]
fn ok(s: &str) -> Scene {
    go(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}
#[track_caller]
fn no(s: &str, why: &str) {
    match go(s) { Err(e) => assert!(e.contains(why), "{s} was refused with: {e}"), Ok(_) => panic!("{s} was drawn") }
}
fn flat(s: &Scene) -> &Scene2 {
    match &s.view { View::Flat(f) => f, _ => panic!("not flat") }
}
#[track_caller]
fn said(s: &Scene, n: &str) {
    assert!(s.notes.iter().any(|m| m.contains(n)), "{n:?} is not in {:?}", s.notes);
}
fn kinds(s: &Scene, k: Kind) -> Vec<(f64, f64)> {
    flat(s).features.iter().filter(|f| f.kind == k).map(|f| (f.x, f.y)).collect()
}

#[test]
fn more_enclosures_contain_the_true_values() {
    for (f, x, w) in reference::MORE {
        let p = Prog::new(&parse(f).unwrap(), &[Expr::sym("x")], &[]).unwrap();
        let j = p.run(&[J::<Iv, 1>::var(Iv::pt(*x), 0)], &mut vec![]);
        for (k, v) in [j.v, j.d[0], j.h].into_iter().enumerate() {
            assert!(v.lo <= w[2 * k + 1] && v.hi >= w[2 * k], "{f} at {x}, derivative {k}: {v:?} misses {:?}", &w[2 * k..2 * k + 2]);
        }
        assert!(j.v.width() <= 1e-10 * (1.0 + j.v.mag()), "{f} at {x}: {:?} is too wide", j.v);
    }
}
#[test]
fn towers_and_long_sums_come_back() {
    let nest = |a: &str, z: &str, n: usize| format!("{}x{}", a.repeat(n), z.repeat(n));
    let sum: Vec<String> = (1..60).map(|k| format!("Sin[{k} x]/{k}")).collect();
    for (f, r) in [
        (nest("(", "^60)", 3), "x, -3, 3"), (nest("(", "^2)", 40), "x, -3, 3"), (nest("1/(1 + ", ")", 14), "x, -3, 3"), ("((((x - 1/2)^64)^64)^64)^64".into(), "x, -3, 3"), (nest("Sqrt[1 + ", "]", 60), "x, -3, 3"),
        (sum.join(" + "), "x, 0, 7"),
    ] {
        let t = Instant::now();
        let _ = go(&format!("Plot[{f}, {{{r}}}]"));
        assert!(t.elapsed().as_secs_f64() < 12.0, "{f} took {:?}", t.elapsed());
    }
    for s in ["ContourPlot[Sin[1/x] == y, {x, -1, 1}, {y, -2, 2}]", "Plot[Table[Sin[i j x], {i, 1000}, {j, 1000}], {x, 0, 1}]", "ListPlot[Table[Table[i j, {i, 5000}], {j, 5000}]]"] {
        let t = Instant::now();
        let _ = go(s);
        assert!(t.elapsed().as_secs_f64() < 12.0, "{s} took {:?}", t.elapsed());
    }
}
#[test]
fn rounding_noise_is_not_a_picture() {
    let s = ok("Plot[Sin[2 x] - 2 Sin[x] Cos[x], {x, -5, 5}]");
    said(&s, "stays at 0");
    assert!(flat(&s).y.hi - flat(&s).y.lo > 1.0 && flat(&s).features.len() < 3);
}
#[test]
fn crossings_are_real_crossings() {
    // touching at 0 is one meeting point, and the curves meet nowhere else: Sin[x] < x for x > 0
    let s = ok("Plot[{Sin[x], x}, {x, -3, 3}]");
    let c = kinds(&s, Kind::Crossing);
    assert!(c.len() == 1 && c[0].0.abs() < 1e-3, "{c:?}");
    assert!(kinds(&ok("Plot[{x^2, x^2 + 10^-3}, {x, -3, 3}]"), Kind::Crossing).is_empty());
    let c = kinds(&ok("Plot[{x, 2 x}, {x, -1, 1}]"), Kind::Crossing);
    assert_eq!(c, [(0.0, 0.0)]);
}
#[test]
fn complex_values_have_parts() {
    // Re[Sqrt[x]] is 0 for x < 0 and Im[Sqrt[x]] is Sqrt[-x]
    let v = |f: &str, x: f64| Prog::new(&parse(f).unwrap(), &[Expr::sym("x")], &[]).unwrap().f(&[x]);
    for (f, x, w) in [("Re[Sqrt[x]]", -4.0, 0.0), ("Im[Sqrt[x]]", -4.0, 2.0), ("Abs[Exp[I x]]", 2.0, 1.0), ("Arg[x]", -3.0, std::f64::consts::PI), ("Re[x^(1/3)]", -8.0, 1.0), ("Im[Log[x]]", -2.0, std::f64::consts::PI)] {
        assert!((v(f, x) - w).abs() < 1e-14, "{f} at {x} is {}", v(f, x));
    }
    no("Plot[Exp[I x], {x, 0, 1}]", "complex values");
}
#[test]
fn automatic_windows_find_the_action() {
    let f = |s: &str| { let s = ok(s); let f = flat(&s); [f.x.lo, f.x.hi, f.y.lo, f.y.hi] };
    let w = f("Plot[Sin[1000 x], x]");
    assert!(w[1] - w[0] < 1.0, "{w:?}");
    let w = f("Plot[(x - 1000) (x - 1001), x]");
    assert!(w[0] < 1000.0 && w[1] > 1001.0 && w[1] - w[0] < 50.0, "{w:?}");
    let w = f("ContourPlot[x^2 + y^2 == 10000]");
    assert!(w[0] < -100.0 && w[1] > 100.0 && w[1] < 400.0, "{w:?}");
    let w = f("ContourPlot[(x - 3)^2 + (y + 1/3)^2 == 0]");
    assert!(w[0] < 3.0 && w[1] > 3.0 && w[1] - w[0] > 0.1 && w[1] - w[0] < 5.0, "{w:?}");
    no("ContourPlot[x^2 + y^2 == -1]", "no solutions");
}
#[test]
fn an_unsettled_spot_is_never_called_proved() {
    let s = ok("ContourPlot[(x - Sqrt[2])^2 + y^2 == 0]");
    assert!(s.status.grade == Grade::Estimate);
    said(&s, "hatched spot");
}
#[test]
fn where_curves_cross_themselves() {
    // the leaves of Sin[x] == Sin[y] meet at x + y = Pi (2 k + 1), x - y = 2 Pi m
    let s = ok("ContourPlot[Sin[x] == Sin[y], {x, -3, 3}, {y, -3, 3}]");
    let mut c = kinds(&s, Kind::Singular);
    c.sort_by(|a, b| a.0.total_cmp(&b.0));
    let h = std::f64::consts::FRAC_PI_2;
    assert!(c.len() == 2 && c.iter().zip([-h, h]).all(|(p, w)| (p.0 - w).abs() < 1e-6 && (p.1 - w).abs() < 1e-6), "{c:?}");
}
#[test]
fn powers_of_zero_and_missing_functions() {
    let v = |f: &str, x: f64| Prog::new(&parse(f).unwrap(), &[Expr::sym("x")], &[]).unwrap().f(&[x]);
    assert!(v("0^x", 2.0) == 0.0 && v("0^x", -1.0).is_nan());
    assert!((v("ArcCot[x]", -1.0) + std::f64::consts::FRAC_PI_4).abs() < 1e-15);
    // 7*6*5/6, and Binomial[7/2, 2] = (7/2)(5/2)/2
    assert!((v("Binomial[x, 3]", 7.0) - 35.0).abs() < 1e-12 && (v("Binomial[7/2, x]", 2.0) - 4.375).abs() < 1e-11);
    assert!(v("Quotient[x, 3]", -4.0) == -2.0 && v("Clip[x]", 7.0) == 1.0);
    no("Plot[Min[], {x, 0, 1}]", "Min was given 0 arguments");
    no("Plot[10^400 x, {x, 0, 1}]", "too large");
}
#[test]
fn bins_hold_what_they_say() {
    let bars = |s: &str| -> Vec<f64> { let s = ok(s); let [Item::Bars { bars, .. }] = &flat(&s).items[..] else { panic!() }; bars.iter().map(|b| b.0[3]).collect() };
    // 0.3 lies a hair below 3 * 0.1 in binary; every value starts its own bin
    assert_eq!(bars("Histogram[{0.1, 0.2, 0.3, 0.4, 0.5}, {0.1}]"), [1.0; 5]);
    assert_eq!(bars("Histogram[{1, 2, 3, 4, 5, 6, 7}, {2}]"), [1.0, 2.0, 2.0, 2.0]);
}
#[test]
fn regions_with_holes_and_logic() {
    let s = ok("RegionPlot[x y != 0, {x, -2, 2}, {y, -2, 2}]");
    said(&s, "covers about 16 ");
    let s = ok("RegionPlot[Xor[x > 0, y > 0], {x, -1, 1}, {y, -1, 1}]");
    said(&s, "covers about 2 ");
}
#[test]
fn unclear_requests_are_refused() {
    for (s, why) in [
        ("Plot3D[x y, {x, -1, 1}, {x, -1, 1}]", "different variables"), ("Plot[x > 1, {x, 0, 2}]", "true or false"), ("Plot[Pi, {Pi, 0, 1}]", "fixed number"),
        ("Manipulate[Manipulate[Plot[a b x, {x, 0, 1}], {a, 0, 1}], {b, 0, 1}]", "one Manipulate"), ("LogPlot[-1 - x^2, {x, -1, 1}]", ""), ("ListLogPlot[{-1, -2}]", "positive"),
    ] { no(s, why) }
    said(&ok("ListLinePlot[{{1, 3, 2}, {2, 2, 5}}, PlotLegends -> {\"only one\"}]"), "1 name for 2");
}
#[test]
fn a_long_formula_does_not_flood_the_labels() {
    let s = ok(&format!("Plot[{{{}, 1}}, {{x, 0, 1}}]", (1..40).map(|k| format!("x^{k}")).collect::<Vec<_>>().join(" + ")));
    assert!(flat(&s).legend.iter().all(|l| l.1.chars().count() <= 60));
}
#[test]
fn spikes_in_space_are_found() {
    let s = ok("Plot3D[100 Exp[-10^6 ((x - 0.3137)^2 + (y - 0.0713)^2)], {x, -1, 1}, {y, -1, 1}]");
    let View::Solid(f) = &s.view else { panic!() };
    assert!(f.hi[2] > 99.0 && f.surfaces[0].mesh.pos.iter().any(|p| p[2] > 50.0));
    said(&s, "It reaches about 100 near (0.3137, 0.0713)");
    said(&ok("Plot3D[x^2 + y^2, {x, -1, 1}, {y, -1, 1}, PlotRange -> {0, 1}]"), "continues above or below");
    said(&ok("Plot3D[Sin[100 x y], {x, -3, 3}, {y, -3, 3}]"), "not reliable");
    // steep only at its tip, and smooth everywhere else
    assert!(ok("RevolutionPlot3D[Sqrt[x], {x, 0, 4}, RevolutionAxis -> \"X\"]").notes.is_empty());
    said(&ok("ListPointPlot3D[{{1, 2, 3}, {2, 3, 4}, {5, 5, 50}}, PlotRange -> {0, 10}]"), "1 of 3 points");
}
#[test]
fn big_data_makes_a_small_file() {
    let s = ok("ListPlot[Table[Sin[i^2], {i, 1, 100000}]]");
    assert!(s.svg(&Options::default()).len() < 2_500_000);
}
#[test]
fn curves_far_below_the_window_are_still_drawn() {
    // on a logarithmic axis Exp[-x^2] leaves the window long before x = 40
    let s = ok("LogPlot[Exp[-x^2], {x, -40, 40}]");
    let n: usize = flat(&s).items.iter().map(|i| if let Item::Lines { paths, .. } = i { paths.iter().map(|p| p.len()).sum() } else { 0 }).sum();
    assert!(n > 20, "{n}");
    // a curve that never moves is still a point
    assert!(flat(&ok("ParametricPlot[{1, 1}, {t, 0, 1}]")).items.iter().any(|i| matches!(i, Item::Dots { .. })));
}
