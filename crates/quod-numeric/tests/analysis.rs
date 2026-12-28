//! Functions, integrals, transforms, interpolation and differential equations against mpmath
//! references and closed forms.
mod refs;
use quod_expr::{parse, Expr};
use quod_numeric::dense::c64;
use quod_numeric::interp::{Cheb, Ends, Spline};
use quod_numeric::ode::{self, End, Event, Method, Options};
use quod_numeric::{ask, fft, quad, vode, Grade, Iv, Kind, Program, C64};
use refs::*;
use std::f64::consts::PI;

fn w(s: &str) -> Expr {
    parse(s).unwrap()
}
fn prog(s: &str, vars: &str) -> Program {
    Program::compile(&s.split(';').map(w).collect::<Vec<_>>(), &vars.split(' ').map(w).collect::<Vec<_>>()).unwrap()
}
fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} vs {b}");
}

#[test]
fn interval_functions_hold_the_true_value() {
    for (name, x, below) in POINTS {
        let i = Iv::from(x);
        let v = match name {
            "exp" => i.exp(),
            "ln" => i.ln(),
            "sin" => i.sin(),
            "cos" => i.cos(),
            "tan" => i.tan(),
            "asin" => i.asin(),
            "acos" => i.acos(),
            "atan" => i.atan(),
            "sinh" => i.sinh(),
            "cosh" => i.cosh(),
            "tanh" => i.tanh(),
            "asinh" => i.asinh(),
            "acosh" => i.acosh(),
            "atanh" => i.atanh(),
            "erf" => i.erf(),
            _ => i.gamma(),
        };
        assert!(v.lo() <= below && v.hi() >= below.next_up(), "{name}({x}) = {v}, true value just above {below}");
        assert!(v.width() <= 2e-12 * v.mag() + 1e-320, "{name}({x}) = {v} is too wide");
    }
}
#[test]
fn every_exponent_terminates_and_agrees_with_the_standard_library() {
    type P = (fn(Iv) -> Iv, fn(f64) -> f64);
    let fs: [P; 15] = [
        (Iv::exp, f64::exp),
        (Iv::ln, f64::ln),
        (Iv::sin, f64::sin),
        (Iv::cos, f64::cos),
        (Iv::tan, f64::tan),
        (Iv::asin, f64::asin),
        (Iv::acos, f64::acos),
        (Iv::atan, f64::atan),
        (Iv::sinh, f64::sinh),
        (Iv::cosh, f64::cosh),
        (Iv::tanh, f64::tanh),
        (Iv::asinh, f64::asinh),
        (Iv::atanh, f64::atanh),
        (Iv::sqrt, f64::sqrt),
        (Iv::erf, quod_numeric::iv::erf),
    ];
    for e in (-1074..1024).step_by(5) {
        // 2^e is built by halving because powi underflows early
        let x = if e < -1000 { 2f64.powi(-1000) * 2f64.powi(e + 1000) } else { 2f64.powi(e) } * 1.37;
        for x in [x, -x, x.next_up()] {
            for (k, (f, g)) in fs.iter().enumerate() {
                let (v, y) = (f(Iv::from(x)), g(x));
                if y.is_nan() {
                    assert!(v.is_empty(), "{k} at {x:e}: {v}");
                } else if y.is_finite() {
                    let slack = 1e-13 * y.abs() + 1e-322;
                    assert!(v.lo() <= y + slack && v.hi() >= y - slack, "{k} at {x:e}: {v} vs {y}");
                }
            }
            Iv::from(x).gamma();
        }
    }
}
#[test]
fn interval_ranges_and_domains() {
    let i = Iv::new;
    assert!(i(0.0, 7.0).sin() == i(-1.0, 1.0));
    assert!(i(1.0, 2.0).sin().hi() == 1.0 && i(1.0, 2.0).sin().lo() > 0.84);
    assert!(i(-2.0, 3.0).sqr() == i(0.0, 9.0) && i(-2.0, 3.0).powi(3) == i(-8.0, 27.0));
    // Far out on the negative side (sin once came out wrong there)
    let v = Iv::from(-1.8387828736e8).sin();
    assert!(v.lo() <= -0.7680404466222875 && v.hi() >= -0.7680404466222874 && v.width() < 1e-14);
    // Exact arithmetic stays exact.
    assert!(Iv::from(3.0).mul(Iv::from(0.25)).add(Iv::ONE) == Iv::from(1.75));
    let third = Iv::ONE.div(Iv::from(3.0));
    assert!(third.lo().next_up() == third.hi());
    // Undefined parts are flagged, never hidden.
    assert!(!i(-1.0, 1.0).inv().is_ok() && !i(-1.0, 4.0).sqrt().is_ok() && i(-2.0, -1.0).sqrt().is_empty() && i(-2.0, -1.0).ln().is_empty());
    assert!(!i(1.0, 2.0).tan().is_ok() && i(0.5, 1.5).tan().is_ok());
    assert!(!i(0.5, 1.5).floor().is_ok() && i(0.25, 0.5).floor().is_ok() && !Iv::from(1.0).floor().is_ok());
    assert!(Iv::new(2.0, 1.0).is_empty() && Iv::from(f64::NAN).is_empty());
    assert_eq!(Iv::PI.digits().unwrap(), "3.14159265358979");
    assert_eq!(i(0.96, 1.04).digits(), Some("1".into()));
    assert_eq!(i(-1.0, 1.0).digits(), None);
}
#[test]
fn compiled_derivatives() {
    let p = prog("Sin[x y] + x^3/y - Exp[-x] Log[y] + ArcTan[x, y] + Sqrt[x + y] + y^x + Tanh[x] + Max[x, y] + Abs[x - 5]", "x y");
    let (x, y) = (1.3f64, 0.8f64);
    let h = 1e-6;
    let (_, g) = p.grad(&[x, y]);
    let e = |x: f64, y: f64| p.eval1(&[x, y]);
    close(g[0], (e(x + h, y) - e(x - h, y)) / (2.0 * h), 1e-8);
    close(g[1], (e(x, y + h) - e(x, y - h)) / (2.0 * h), 1e-8);
    let hs = p.hessian(&[x, y]);
    let gd = |x: f64, y: f64| p.grad(&[x, y]).1;
    close(hs[(0, 1)], (gd(x + h, y)[1] - gd(x - h, y)[1]) / (2.0 * h), 1e-8);
    close(hs[(0, 0)], (gd(x + h, y)[0] - gd(x - h, y)[0]) / (2.0 * h), 1e-8);
    // Enclosures hold the float results over a box.
    let b = [Iv::new(1.2, 1.4), Iv::new(0.7, 0.9)];
    let (v, d) = p.grad_iv(&b);
    assert!(v.contains(e(x, y)) && d[0].contains(g[0]) && d[1].contains(g[1]));
    let hi = p.hessian_iv(&b);
    assert!((0..2).all(|i| (0..2).all(|j| hi[i][j].contains(hs[(i, j)]))));
    // An exponent that is secretly whole works for negative bases; one that is not does not.
    for (e, v) in [("x^(3/3)", -2.0), ("x^(1/3 + 5/3)", 4.0), ("x^(4/2)", 4.0), ("x^(-(2/2))", -0.5), ("x^2.0", 4.0)] {
        assert!(prog(e, "x").eval_iv(&[Iv::from(-2.0)])[0].contains(v) && prog(e, "x").eval1(&[-2.0]) == v, "{e}");
    }
    assert!(prog("x^(1/3)", "x").eval1(&[-8.0]).is_nan());
    // Unknown things are refused by name.
    let bad = |s: &str| Program::compile(&[w(s)], &[w("x")]).unwrap_err().why;
    assert!(bad("BesselJ[0, x]").contains("BesselJ") && bad("x + z").contains('z') && bad("x + I").contains("imaginary"));
    assert!(Program::compile(&[], &[]).is_err() && Program::compile(&[w("x")], &[w("Pi")]).is_err() && Program::compile(&[w("x")], &[w("x"), w("x")]).is_err());
    assert!(prog("Gamma[x]", "x").differentiable().is_err());
    let mut deep = w("x");
    (0..5000).for_each(|_| deep = Expr::call("Sin", vec![deep.clone()]));
    assert_eq!(Program::compile(&[deep], &[w("x")]).unwrap_err().kind, Kind::Budget);
}
#[test]
fn integrals() {
    for (e, a, b, below) in INTEGRALS {
        let p = prog(e, "x");
        let r = quad::enclose(&p, Iv::from(a), Iv::from(b), 1e-13, 3000).unwrap();
        assert!(r.value.lo() <= below && r.value.hi() >= below.next_up(), "{e}: {}", r.value);
        assert!(r.value.width() < 1e-6, "{e}: width {:e}", r.value.width());
        let q = quad::integrate(&|x| p.eval1(&[x]), a, b, 1e-12, 0.0).unwrap();
        close(q.value, below, 1e-11);
        assert_eq!(q.status.grade, Grade::Estimate);
    }
    let f = |e: &'static str, a, b| {
        let p = prog(e, "x");
        quad::integrate(&move |x| p.eval1(&[x]), a, b, 1e-10, 1e-12)
    };
    let inf = f64::INFINITY;
    close(f("Exp[-x^2]", -inf, inf).unwrap().value, PI.sqrt(), 1e-10);
    close(f("1/(1+x^2)", 0.0, inf).unwrap().value, PI / 2.0, 1e-10);
    close(f("Exp[x]", -inf, 1.0).unwrap().value, 1f64.exp(), 1e-9);
    close(f("1/Sqrt[x]", 0.0, 1.0).unwrap().value, 2.0, 1e-8);
    close(f("Log[x]", 0.0, 1.0).unwrap().value, -1.0, 1e-9);
    close(f("Log[Abs[x]]", -1.0, 2.0).unwrap().value, 2.0 * 2f64.ln() - 3.0, 1e-7);
    close(f("Exp[-x^2]", 1.0, 0.0).unwrap().value, -0.746824132812427, 1e-12);
    // Infinite or meaningless integrals are refused.
    for (e, a, b) in [("1/x", 0.0, 1.0), ("1/x", -1.0, 1.0), ("1/x^2", 0.0, 1.0), ("1/x", 1.0, inf), ("1/(x-1/3)^2", 0.0, 1.0), ("Sqrt[x]", -1.0, 1.0), ("Tan[x]", 0.0, 2.0), ("Exp[x]", 0.0, inf)] {
        let r = f(e, a, b);
        assert!(r.is_err(), "{e} on [{a}, {b}] gave {:?}", r);
    }
    let v = ask::integrate(&w("Sin[x]"), &w("x"), &w("0"), &w("Pi")).unwrap();
    assert!(v.bounds.unwrap().contains(2.0) && v.status.grade == Grade::Enclosed);
    let v = ask::integrate(&w("Exp[-x]"), &w("x"), &w("0"), &w("Infinity")).unwrap();
    assert!(v.bounds.is_none() && (v.value - 1.0).abs() < 1e-12);
    // Spikes at an end, far out on an infinite range, and formulas that divide by zero throughout
    let q = |e: &str, a: &str, b: &str| ask::integrate(&w(e), &w("x"), &w(a), &w(b));
    let v = q("x^(-10^7)", "1", "2").unwrap();
    close(v.value * 9_999_999.0, 1.0, 1e-6);
    let v = q("Exp[-10^6 (x - 50)^2]", "-Infinity", "Infinity").unwrap();
    close(v.value / PI.sqrt() * 1e3, 1.0, 1e-12);
    assert!(q("1/(x/(x - x))", "1", "2").is_err() && q("x", "Infinity", "Infinity").is_err());
    // A narrow spike that sampling methods overlook is caught by the proof.
    let v = ask::integrate(&w("1/(1 + 10^10 (x - 1/3)^2)"), &w("x"), &w("0"), &w("1")).unwrap();
    close(v.value, 1e-5 * ((2e5f64 / 3.0).atan() + (1e5f64 / 3.0).atan()), 1e-13);
    assert!(v.bounds.is_some());
}
/// The figures are those of mpmath: quadosc, and for x^(-1/10) Gamma[9/10] Sin[9 Pi/20].
#[test]
fn waves_that_fade() {
    let q = |e: &str, a: &str, b: &str| ask::fading_wave(&w(e), &w("x"), &w(a), &w(b));
    for (e, a, b, want) in [
        ("Sin[x]/x", "0", "Infinity", PI / 2.0),
        ("Sin[x]/x", "-Infinity", "Infinity", PI),
        ("Sin[3 x/2]/x", "0", "Infinity", PI / 2.0),
        ("Cos[x]/(1+x^2)", "0", "Infinity", 0.5778636748954609),
        ("Sin[x]/x^(1/10)", "0", "Infinity", 1.0554721095085663),
        ("x Sin[2 x+1]/(x^2+4)", "1", "Infinity", -0.12222665789060681),
        ("(Sin[x]-x Cos[x])/x^2", "1", "Infinity", 0.8414709848078965),
        ("Sin[x]^3/x", "0", "Infinity", PI / 4.0),
        ("Cos[x-1]/Sqrt[x^2+1]", "-Infinity", "Infinity", 0.4549609496165858),
    ] {
        let v = q(e, a, b).unwrap_or_else(|| panic!("{e} is no wave")).unwrap();
        assert!((v.value - want).abs() <= v.error.max(1e-13) && v.error < 1e-9, "{e}: {} ± {:e}, not {want}", v.value, v.error);
    }
    // No end, a part that is no wave, two lengths, a bump far out, a wave that grows
    for e in ["Sin[x]", "Sin[x] (1+1/x)", "Sin[x]/x+1/x^2", "Sin[x]^2/x", "Sin[x]/x+Sin[2 x]/x", "Sin[x] (1/x+Exp[-(x-100000)^2])", "x Sin[x]", "Sin[x^2]"] {
        assert!(!matches!(q(e, "1", "Infinity"), Some(Ok(_))), "{e}: {:?}", q(e, "1", "Infinity"));
    }
}
#[test]
fn fourier() {
    for n in [1usize, 2, 3, 7, 8, 12, 64, 97, 100, 1000] {
        let x: Vec<C64> = (0..n).map(|k| c64(((k * k) % 17) as f64 - 5.0, (k % 5) as f64)).collect();
        let y = fft::fft(&x);
        for k in [0, 1 % n, n / 2, n - 1] {
            let s = (0..n).fold(c64(0.0, 0.0), |s, j| s + x[j] * C64::cis(-2.0 * PI * ((j * k) % n) as f64 / n as f64));
            assert!((s - y[k]).re.abs() + (s - y[k]).im.abs() < 1e-10 * n as f64, "{n} {k}");
        }
        let z = fft::ifft(&y);
        assert!(z.iter().zip(&x).all(|(a, b)| (*a - *b).re.abs() + (*a - *b).im.abs() < 1e-12));
    }
    let r: Vec<f64> = (0..11).map(|k| (k * k % 7) as f64).collect();
    let y = fft::fft_real(&r);
    assert!((1..11).all(|k| y[k].re == y[11 - k].re && y[k].im == -y[11 - k].im) && y[0].im == 0.0);
    let (a, b): (Vec<f64>, Vec<f64>) = ((0..90).map(|k| k as f64).collect(), (0..70).map(|k| 1.0 - k as f64).collect());
    let c = fft::convolve(&a, &b).unwrap();
    let naive = |k: usize| (0..90).filter(|i| k >= *i && k - i < 70).map(|i| a[i] * b[k - i]).sum::<f64>();
    assert!((0..159).all(|k| (c[k] - naive(k)).abs() < 1e-8));
    assert!(fft::convolve(&[], &[1.0]).is_err() && fft::fft(&[]).is_empty());
}
#[test]
fn interpolation() {
    let x = [0.0, 0.5, 1.2, 2.0, 3.0];
    let f = |x: f64| 2.0 * x.powi(3) - x * x + 4.0;
    let y: Vec<f64> = x.iter().map(|x| f(*x)).collect();
    // Not-a-knot and clamped splines reproduce a cubic.
    for e in [Ends::NotAKnot, Ends::Clamped(0.0, 48.0)] {
        let s = Spline::new(&x, &y, e).unwrap();
        for t in [0.0, 0.3, 1.9, 2.7, 3.0] {
            close(s.eval(t).unwrap(), f(t), 1e-12);
            close(s.derivative(t, 1).unwrap(), 6.0 * t * t - 2.0 * t, 1e-11);
        }
        close(s.integral(0.0, 3.0).unwrap(), 40.5 - 9.0 + 12.0, 1e-11);
        close(s.integral(2.0, 0.3).unwrap(), -(8.0 - 8.0 / 3.0 + 8.0 - (0.00405 - 0.009 + 1.2)), 1e-11);
    }
    let s = Spline::new(&x, &y, Ends::Natural).unwrap();
    close(s.derivative(0.0, 2).unwrap(), 0.0, 1e-12);
    close(s.derivative(3.0, 2).unwrap(), 0.0, 1e-11);
    assert!(s.eval(3.1).is_none() && s.eval(f64::NAN).is_none());
    assert!(Spline::new(&[0.0, 0.0], &[1.0, 2.0], Ends::Natural).is_err() && Spline::new(&[1.0], &[1.0], Ends::Natural).is_err());
    close(Spline::new(&[0.0, 1.0], &[1.0, 3.0], Ends::NotAKnot).unwrap().eval(0.5).unwrap(), 2.0, 1e-15);

    let g = |x: f64| (3.0 * x).sin() * (-x).exp();
    let c = Cheb::fit(&g, 0.0, 4.0, 1e-14).unwrap();
    for t in [0.0, 0.123, 2.0, 3.99, 4.0] {
        close(c.eval(t), g(t), 1e-14);
        close(c.derivative().eval(t), (3.0 * (3.0 * t).cos() - (3.0 * t).sin()) * (-t).exp(), 1e-11);
    }
    close(c.integral(), (3.0 - (-4f64).exp() * (12f64.sin() + 3.0 * 12f64.cos())) / 10.0, 1e-14);
    let r = c.roots().unwrap();
    assert_eq!(r.len(), 4);
    r.iter().enumerate().for_each(|(k, x)| close(*x, k as f64 * PI / 3.0, 1e-13));
    assert!(Cheb::fit(&|x: f64| x.signum(), -1.0, 1.0, 1e-14).is_err());
}

fn lorenz() -> Program {
    prog("10 (y - x); x (28 - z) - y; x y - 8/3 z", "t x y z")
}
#[test]
fn ordinary_differential_equations() {
    // Harmonic oscillator over many periods, both methods, forwards and backwards
    let f = |_t: f64, y: &[f64], d: &mut [f64]| (d[0], d[1]) = (y[1], -y[0]);
    for (m, tol) in [(Method::DormandPrince, 1e-7), (Method::Radau, 1e-5)] {
        for t1 in [20.0f64, -20.0] {
            let o = Options { method: m, ..Default::default() };
            let s = ode::solve(&f, None, 0.0, &[0.0, 1.0], t1, &[], &o).unwrap();
            assert_eq!(s.end, End::Reached);
            assert_eq!(s.t_end(), t1);
            close(s.y_end()[0], t1.sin(), tol);
            for k in 0..50 {
                let t = t1 * k as f64 / 49.0;
                close(s.at(t).unwrap()[0], t.sin(), 10.0 * tol);
            }
            assert!(s.at(t1 * 1.01).is_none());
        }
    }
    // Lorenz: digits hold early and the report admits when they are gone
    let p = lorenz();
    let o = Options { rtol: 1e-11, atol: 1e-11, ..Default::default() };
    let r = ask::ode_program(&p, 0.0, &[1.0, 1.0, 1.0], 10.0, &o).unwrap();
    for (t, y) in LORENZ.iter().take(3) {
        r.solution.at(*t).unwrap().iter().zip(y).for_each(|(a, b)| close(*a, *b, 1e-5));
    }
    let r = ask::ode_program(&p, 0.0, &[1.0, 1.0, 1.0], 100.0, &Options::default()).unwrap();
    assert!(r.trusted_until > 10.0 && r.trusted_until < 45.0, "{}", r.trusted_until);
    assert!(r.status.why.contains("not trustworthy"));
}
#[test]
fn stiff_problems() {
    // Robertson's reaction at t = 40 (Hairer & Wanner II; literature values)
    let p = prog("-4/100 a + 10^4 b c; 4/100 a - 10^4 b c - 3*10^7 b^2; 3*10^7 b^2", "t a b c");
    let o = Options { rtol: 1e-9, atol: 1e-13, ..Default::default() };
    let r = ask::ode_program(&p, 0.0, &[1.0, 0.0, 0.0], 40.0, &o).unwrap();
    let y = r.solution.y_end();
    close(y[0], 0.7158270688, 1e-8);
    close(y[1] / 9.185534765e-6, 1.0, 1e-7);
    close(y[2], 0.2841637457, 1e-8);
    assert!(!r.solution.switches.is_empty() && r.solution.evals < 100_000, "{}", r.solution.evals);
    // Van der Pol, mu = 1000, at t = 2000 (Bari/Pisa test set reference)
    let p = prog("y; 1000 (1 - x^2) y - x", "t x y");
    let r = ask::ode_program(&p, 0.0, &[2.0, 0.0], 2000.0, &Options { rtol: 1e-8, atol: 1e-10, ..Default::default() }).unwrap();
    let y = r.solution.y_end();
    close(y[0], 1.706167732170483, 1e-6);
    close(y[1], -8.928097010247975e-4, 1e-9);
    // Without the exact Jacobian too
    let f = |t: f64, y: &[f64], d: &mut [f64]| d[0] = -1e6 * (y[0] - t.cos());
    let s = ode::solve(&f, None, 0.0, &[0.0], 3.0, &[], &Options::default()).unwrap();
    close(s.y_end()[0], 3f64.cos(), 1e-6);
    assert!(s.evals < 20_000 && s.end == End::Reached);
}
#[test]
fn events_and_blow_up() {
    // Falling ball: hits the ground at sqrt(2 h / g)
    let f = |_: f64, y: &[f64], d: &mut [f64]| (d[0], d[1]) = (y[1], -9.81);
    let ground = |_: f64, y: &[f64]| y[0];
    let ev = [Event { g: &ground, direction: -1, terminal: true }];
    let s = ode::solve(&f, None, 0.0, &[10.0, 0.0], 100.0, &ev, &Options::default()).unwrap();
    assert_eq!(s.end, End::Event(0));
    close(s.t_end(), (20.0f64 / 9.81).sqrt(), 1e-13);
    // Every zero of sin t on (0, 30], through a non-terminal event
    let f = |_: f64, y: &[f64], d: &mut [f64]| (d[0], d[1]) = (y[1], -y[0]);
    let g = |_: f64, y: &[f64]| y[0];
    let s = ode::solve(&f, None, 0.0, &[0.0, 1.0], 30.0, &[Event { g: &g, direction: 0, terminal: false }], &Options::default()).unwrap();
    assert_eq!(s.hits.len(), 9);
    s.hits.iter().enumerate().for_each(|(k, h)| close(h.t, PI * (k + 1) as f64, 1e-6));
    // y' = y^2 blows up at t = 1; going past it silently would be a lie
    let f = |_: f64, y: &[f64], d: &mut [f64]| d[0] = y[0] * y[0];
    let r = ode::solve_checked(&f, None, 0.0, &[1.0], 2.0, &[], &Options::default()).unwrap();
    assert_eq!(r.solution.end, End::BlowUp);
    close(r.solution.t_end(), 1.0, 1e-3);
    assert!(r.status.why.contains("blow up"));
    // y' = -1/(2 sqrt y) stops existing at t = 1
    let f = |_: f64, y: &[f64], d: &mut [f64]| d[0] = -0.5 / y[0].sqrt();
    let s = ode::solve(&f, None, 0.0, &[1.0], 2.0, &[], &Options::default()).unwrap();
    assert_eq!(s.end, End::BlowUp);
    let bad = |y0: &[f64], t1: f64| ode::solve(&|_, _, d| d[0] = 0.0, None, 0.0, y0, t1, &[], &Options::default()).is_err();
    assert!(bad(&[], 1.0) && bad(&[f64::NAN], 1.0) && bad(&[1.0], f64::INFINITY));
    let z = ode::solve(&|_, _, d| d[0] = 0.0, None, 0.0, &[1.0], 0.0, &[], &Options::default()).unwrap();
    assert_eq!(z.y_end(), [1.0]);
}
#[test]
fn proven_ode_bounds() {
    let p = lorenz();
    let times: Vec<f64> = LORENZ.iter().map(|l| l.0).collect();
    let r = vode::enclose(&p, 0.0, &[Iv::ONE; 3], &times, &vode::Options::default()).unwrap();
    assert!(r.complete, "{}", r.status.why);
    for ((t, y), v) in LORENZ.iter().zip(&r.y) {
        for (b, v) in y.iter().zip(v) {
            assert!(v.lo() <= *b && v.hi() >= b.next_up(), "t={t}: {v} misses {b}");
        }
    }
    assert!(r.y[0].iter().all(|v| v.width() < 1e-11) && r.y[3].iter().all(|v| v.width() < 1e-4), "{:?}", r.y);
    // Time-dependent and backwards: y' = -2 t y, y = e^(-t^2)
    let q = prog("-2 t y", "t y");
    let r = vode::enclose(&q, 0.0, &[Iv::ONE], &[-1.5], &vode::Options::default()).unwrap();
    assert!(r.y[0][0].contains((-2.25f64).exp()) && r.y[0][0].width() < 1e-13);
    // Blow-up at t = 1: proved up to somewhere before, never beyond
    let q = prog("y^2", "t y");
    let r = vode::enclose(&q, 0.0, &[Iv::ONE], &[0.5, 0.9, 2.0], &vode::Options::default()).unwrap();
    assert!(!r.complete && r.t == [0.5, 0.9] && r.y[1][0].contains(10.0) && r.status.why.contains("only up to"));
    // Uncertain start: every solution is covered
    let q = prog("-y", "t y");
    let r = vode::enclose(&q, 0.0, &[Iv::new(0.9, 1.1)], &[1.0], &vode::Options { max_width: 1.0, ..Default::default() }).unwrap();
    let e = (-1f64).exp();
    assert!(r.y[0][0].lo() <= 0.9 * e && r.y[0][0].hi() >= 1.1 * e && r.y[0][0].width() < 0.2001 * e);
    let a = ask::ode(&[w("y"), w("-x")], &w("t"), &[w("x"), w("y")], 0.0, &[w("0"), w("1")], 10.0, true).unwrap();
    let t = a.tube.unwrap();
    assert!(t.complete && t.y[9][0].contains(10f64.sin()) && t.y[9][0].width() < 1e-12);
}
