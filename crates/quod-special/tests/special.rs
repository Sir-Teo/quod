//! Truths from outside the crate (mpmath 1.3.0, tests/refs.txt) and identities with random inputs.
use quod_expr::{parse, Expr, Node};
use quod_num::{Int, Rat};
use quod_special::*;

fn q(a: i64, b: i64) -> Arg<'static> {
    Arg::Exact(Rat::frac(a, b))
}
fn parse_arg(s: &str) -> Arg<'static> {
    match s.split_once(',') {
        Some((a, b)) => Arg::Complex(Rat::parse(a).unwrap(), Rat::parse(b).unwrap()),
        None => Arg::Exact(Rat::parse(s).unwrap()),
    }
}
/// "1.25e-40" as an exact fraction.
fn sci(s: &str) -> Rat {
    let (m, e) = s.split_once('e').unwrap_or((s, "0"));
    let m = m.strip_suffix('.').unwrap_or(m);
    let neg = m.starts_with('-');
    let v = Rat::parse(m.trim_start_matches('-')).unwrap() * Rat::from(10).pow(e.trim_start_matches('+').parse().unwrap());
    if neg { -v } else { v }
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn int(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % (hi - lo + 1) as u64) as i64
    }
    /// A fraction in [lo, hi] with an awkward denominator.
    fn rat(&mut self, lo: i64, hi: i64) -> Rat {
        let d = [1, 2, 3, 7, 64, 1000, 999_983][self.int(0, 6) as usize];
        Rat::frac(self.int(lo * d, hi * d), d)
    }
}

#[test]
fn encloses_thousands_of_mpmath_references() {
    let text = include_str!("refs.txt");
    let mut n = 0;
    for line in text.lines() {
        let f: Vec<&str> = line.split('|').collect();
        let (name, digits, k) = (f[0], f[1].parse::<usize>().unwrap(), f.len());
        let args: Vec<Arg> = f[2..k - 2].iter().map(|s| parse_arg(s)).collect();
        let (re, im) = (sci(f[k - 2]), sci(f[k - 1]));
        let v = eval(name, &args, digits).unwrap_or_else(|e| panic!("{line}: {e}"));
        // The reference is rounded to digits + 8 places.
        let size = if re.abs() > im.abs() { re.abs() } else { im.abs() };
        let tol = size * Rat::from(10).pow(-(digits as i64) - 6);
        for (x, r) in [(&v.re, &re), (&v.im, &im)] {
            let (lo, hi) = x.bounds().unwrap();
            assert!(&lo - &tol <= *r && *r <= &hi + &tol, "{line}: [{:e}, {:e}]", lo.to_f64(), hi.to_f64());
            assert!(&hi - &lo <= tol.clone() * Rat::from(10_000_000), "{line}: too wide");
        }
        n += 1;
    }
    assert!(n > 6000, "{n}");
}

fn at(name: &str, args: &[Complex]) -> Complex {
    let f: Vec<Box<dyn Fn(usize) -> Option<Complex>>> = args.iter().map(|x| { let x = x.clone(); Box::new(move |_| Some(x.clone())) as _ }).collect();
    let a: Vec<Arg> = f.iter().map(|g| Arg::Refine(g.as_ref())).collect();
    let v = eval(name, &a, 25).unwrap_or_else(|e| panic!("{name} {:?}: {e}", args.iter().map(|z| z.to_f64()).collect::<Vec<_>>()));
    Complex::new(v.re, v.im)
}
/// Both sides must overlap and be tight.
fn same(what: &str, a: &Complex, b: &Complex) {
    let d = a - b;
    assert!(a.overlaps(b), "{what}: {:?} vs {:?}", a.to_f64(), b.to_f64());
    let size = a.abs_up().log2().max(b.abs_up().log2());
    assert!(d.radius().log2() < size - 40.0, "{what}: loose, {:?}", d.radius().log2() - size);
}
#[test]
fn functional_equations_hold_at_random_points() {
    let mut g = Rng(0x9E37_79B9_7F4A_7C15);
    let one = Complex::one();
    with_prec(400, || {
        for i in 0..60 {
            let c = |g: &mut Rng, s: i64| Complex::rat(&(g.rat(-s, s) + Rat::frac(1, 97)), &if i % 2 == 0 { Rat::zero() } else { g.rat(-s, s) });
            let z = c(&mut g, 12);
            let z1 = &z + &one;
            let gz = at("Gamma", &[z.clone()]);
            same("Gamma(z+1)", &at("Gamma", &[z1.clone()]), &(&z * &gz));
            same("reflection", &(&gz * &at("Gamma", &[&one - &z])), &(&Complex::real(pi()) / &z.scale(&pi()).sin()));
            same("LogGamma", &at("LogGamma", &[z.clone()]).exp(), &gz);
            same("digamma", &at("PolyGamma", &[z1.clone()]), &(&at("PolyGamma", &[z.clone()]) + &z.inv()));
            same("erf + erfc", &(&at("Erf", &[z.mul_2k(-2)]) + &at("Erfc", &[z.mul_2k(-2)])), &one);
            // Incomplete gamma: Gamma(a+1, x) = a Gamma(a, x) + x^a e^-x
            let (a, x) = (c(&mut g, 4), c(&mut g, 9));
            let r = &(&a * &at("Gamma", &[a.clone(), x.clone()])) + &(&x.pow(&a) * &(-&x).exp());
            same("Gamma(a+1, x)", &at("Gamma", &[&a + &one, x.clone()]), &r);
            // Zeta functional equation
            let s = c(&mut g, 7);
            let t = &one - &s;
            let r = &(&(&Complex::from(2).pow(&s) * &Complex::real(pi()).pow(&-&t)) * &s.mul_2k(-1).scale(&pi()).sin()) * &(&at("Gamma", &[t.clone()]) * &at("Zeta", &[t]));
            same("zeta", &at("Zeta", &[s]), &r);
            // Wronskians: J_{v+1} Y_v - J_v Y_{v+1} = 2/(pi x), I_v K_{v+1} + I_{v+1} K_v = 1/x
            let v = Complex::real(Real::rat(&if i % 3 == 0 { Rat::from(g.int(-4, 6)) } else { g.rat(-4, 6) }));
            let v1 = &v + &one;
            let x = c(&mut g, 25);
            let f = |n: &str, v: &Complex| at(n, &[v.clone(), x.clone()]);
            let w = &(&f("BesselJ", &v1) * &f("BesselY", &v)) - &(&f("BesselJ", &v) * &f("BesselY", &v1));
            assert!(w.overlaps(&x.scale(&pi()).inv().mul_2k(1)), "JY {:?} {:?}", v.to_f64(), x.to_f64());
            let w = &(&f("BesselI", &v) * &f("BesselK", &v1)) + &(&f("BesselI", &v1) * &f("BesselK", &v));
            assert!(w.overlaps(&x.inv()), "IK {:?} {:?}", v.to_f64(), x.to_f64());
            // Ai Bi' - Ai' Bi = 1/pi
            let f = |n: &str| at(n, &[x.clone()]);
            let w = &(&f("AiryAi") * &f("AiryBiPrime")) - &(&f("AiryAiPrime") * &f("AiryBi"));
            assert!(w.overlaps(&Complex::real(pi().inv())), "Airy {:?}", x.to_f64());
            // Legendre: E K' + E' K - K K' = pi/2
            let m = c(&mut g, 3);
            let n = &one - &m;
            if m.is_real() && (m.re.to_f64() - 0.5).abs() > 0.5 {
                continue; // the cut separates the two sides
            }
            let f = |n: &str, m: &Complex| at(n, &[m.clone()]);
            let w = &(&(&f("EllipticE", &m) * &f("EllipticK", &n)) + &(&f("EllipticE", &n) * &f("EllipticK", &m))) - &(&f("EllipticK", &m) * &f("EllipticK", &n));
            same("Legendre", &w, &Complex::real(pi().mul_2k(-1)));
        }
    });
}
#[test]
fn more_identities() {
    let mut g = Rng(77);
    let one = Complex::one();
    with_prec(400, || {
        for i in 0..60 {
            let r = |g: &mut Rng, a: i64, b: i64| Complex::real(Real::rat(&(g.rat(a, b) + Rat::frac(1, 89))));
            // W e^W = z on every branch
            let z = Complex::rat(&(g.rat(-9, 9) + Rat::frac(1, 83)), &if i % 2 == 0 { Rat::zero() } else { g.rat(-9, 9) });
            let k = Complex::from(g.int(-3, 3));
            let w = at("ProductLog", &[k, z.clone()]);
            same("W", &(&w * &w.exp()), &z);
            // Euler: Li2(x) + Li2(1-x) = pi^2/6 - log x log(1-x)
            let x = Complex::real(Real::rat(&Rat::frac(g.int(1, 996), 997)));
            let y = &one - &x;
            let two = Complex::from(2);
            let l = &at("PolyLog", &[two.clone(), x.clone()]) + &at("PolyLog", &[two.clone(), y.clone()]);
            same("Li2", &l, &(&Complex::real(pi().sqr().div_i(6)) - &(&x.ln() * &y.ln())));
            // Duplication Li_s(z) + Li_s(-z) = 2^(1-s) Li_s(z^2) inside the unit disc
            let s = r(&mut g, -3, 5);
            let l = &at("PolyLog", &[s.clone(), x.clone()]) + &at("PolyLog", &[s.clone(), -&x]);
            same("Li dup", &l, &(&two.pow(&(&one - &s)) * &at("PolyLog", &[s.clone(), x.sqr()])));
            // Gauss contiguous relation: (c-a) F(a-1) + (2a-c+(b-a)z) F + a(z-1) F(a+1) = 0
            let (a, b, c) = (r(&mut g, -3, 3), r(&mut g, -3, 3), r(&mut g, 1, 5));
            let t = Complex::rat(&(g.rat(-3, 3) + Rat::frac(1, 71)), &if i % 3 == 0 { Rat::zero() } else { g.rat(-2, 2) });
            let f = |a: Complex| at("Hypergeometric2F1", &[a, b.clone(), c.clone(), t.clone()]);
            let e = &(&(&c - &a) * &f(&a - &one)) + &(&(&(&a.mul_2k(1) - &c) + &(&(&b - &a) * &t)) * &f(a.clone()));
            same("2F1", &e, &(&(&a * &(&one - &t)) * &f(&a + &one)));
            // Kummer: 1F1(a; b; z) = e^z 1F1(b-a; b; -z), and the contiguous relation in a
            let t = r(&mut g, -60, 60);
            let f = |a: Complex, z: &Complex| at("Hypergeometric1F1", &[a, c.clone(), z.clone()]);
            same("Kummer", &f(a.clone(), &t), &(&t.exp() * &f(&c - &a, &-&t)));
            // Jacobi: theta3^4 = theta2^4 + theta4^4
            let nome = Complex::frac(g.int(1, 89), 97);
            let th = |k: i64| at("EllipticTheta", &[Complex::from(k), Complex::zero(), nome.clone()]).powi(4);
            same("theta", &th(3), &(&th(2) + &th(4)));
            // Hurwitz: zeta(s, a) - zeta(s, a+1) = a^-s; duplication at 1/2
            let (s, a) = (r(&mut g, -4, 7), r(&mut g, 0, 6));
            let d = &at("HurwitzZeta", &[s.clone(), a.clone()]) - &at("HurwitzZeta", &[s.clone(), &a + &one]);
            assert!(d.overlaps(&a.pow(&-&s)));
            // Beta(z; a, b) + Beta(1-z; b, a) = Beta(a, b)
            let (a, b) = (r(&mut g, 0, 5), r(&mut g, 0, 5));
            let l = &at("Beta", &[x.clone(), a.clone(), b.clone()]) + &at("Beta", &[y.clone(), b.clone(), a.clone()]);
            same("Beta", &l, &at("Beta", &[a, b]));
        }
    });
}

#[test]
fn known_digits() {
    let d = |n: &str, a: &[Arg], k: usize| decimal(n, a, k).unwrap().to_string();
    assert_eq!(d("Gamma", &[q(1, 3)], 50), "2.6789385347077476336556929409746776441286893779573");
    assert_eq!(d("EulerGamma", &[], 50), "0.57721566490153286060651209008240243104215933593992");
    assert_eq!(d("Catalan", &[], 50), "0.91596559417721901505460351493238411077414937428167");
    assert_eq!(d("Zeta", &[q(3, 1)], 50), "1.2020569031595942853997381615114499907649862923405");
    assert_eq!(d("BesselJ", &[q(0, 1), q(1, 1)], 30), "0.765197686557966551449717526103");
    assert_eq!(d("Erfc", &[q(10, 1)], 20), "2.0884875837625447570e-45");
    assert_eq!(d("Gamma", &[q(5, 1)], 3), "24.0");
    assert_eq!(d("Gamma", &[q(21, 1)], 3), "2.43e18");
    assert_eq!(d("Zeta", &[q(0, 1)], 3), "-0.500");
    assert_eq!(d("LogGamma", &[q(-5, 2)], 10), "-0.05624371650 - 9.424777961 i");
    let e = decimal("LogGamma", &[q(-5, 2)], 5).unwrap().to_expr().unwrap();
    assert_eq!(e, Expr::call("Plus", vec![Expr::dec(Rat::frac(-56244, 1_000_000), 5), Expr::call("Times", vec![Expr::dec(Rat::frac(-94248, 10_000), 5), Expr::sym("I")])]));
    // Rounding to one digit of an exact tie shows one digit more instead of guessing a rule.
    assert_eq!(d("Erf", &[q(100, 1)], 12), "1.00000000000");
    assert_eq!(d("Gamma", &[q(1, 3), q(2, 1), q(5, 1)], 30), "0.0660698273565591824723070501735");
    assert_eq!(d("Gamma", &[q(-5, 2), q(1, 2), q(3, 1)], 30), "1.07193639292294606477807494133");
    // The tiny imaginary part keeps its own digits: pi I_3(x)
    let x = Arg::Exact(Rat::parse("-1773/500000000000000000000000000000").unwrap());
    assert_eq!(d("BesselK", &[q(-3, 1), x], 24), "-1.79421214960061886266892e80 - 2.91826568956658163356237e-81 i");
    // 1000 digits against mpmath: the last 40.
    let last = |n: &str, a: &[Arg]| { let s = d(n, a, 1000); s[s.len() - 40..].to_string() };
    assert_eq!(last("Gamma", &[q(1, 3)]), GAMMA_THIRD_1000);
    assert_eq!(last("Gamma", &[q(-22, 7)]), GAMMA_22_7_1000);
    assert_eq!(last("EulerGamma", &[]), EULER_1000);
    assert_eq!(last("Zeta", &[q(5, 1)]), ZETA5_1000);
    assert_eq!(last("BesselJ", &[q(0, 1), q(1, 1)]), J0_1000);
}
const GAMMA_THIRD_1000: &str = "8378860132965855031655988545306600969729";
const GAMMA_22_7_1000: &str = "9405220379392350832106702919603272721940";
const EULER_1000: &str = "7364288253954925873629596133298574739302";
const ZETA5_1000: &str = "6483801674555519028962314673904837885168";
const J0_1000: &str = "6492898207024174623456245616225543705327";

#[test]
fn exact_values_lie_in_their_enclosures() {
    let mut args1 = vec![];
    for d in [1i64, 2, 3, 4] {
        for n in -12 * d..=12 * d {
            args1.push(Rat::frac(n, d));
        }
    }
    let small: Vec<Rat> = [(-3, 1), (-2, 1), (-3, 2), (-1, 1), (-1, 2), (0, 1), (1, 3), (1, 2), (1, 1), (3, 2), (2, 1), (5, 2), (3, 1), (4, 1), (7, 2), (7, 1)].iter().map(|(a, b)| Rat::frac(*a, *b)).collect();
    let mut n = 0;
    let mut check = |name: &str, a: &[Rat]| {
        let Some(e) = exact(name, a) else { return };
        if e.as_rat().is_some_and(|r| r.is_zero()) {
            return; // no enclosure can confirm a zero
        }
        // An uncertainty of 2^-p hides the rational values, so this takes the numerical path. Zeros
        // and boundary points stay exact.
        let g: Vec<Box<dyn Fn(usize) -> Option<Complex>>> = a.iter().map(|r| { let r = r.clone(); Box::new(move |p: usize| {
            let x = Real::rat(&r);
            Some(Complex::real(if r.is_int() { x } else { x.plus_error(Mag::pow2(-(p as i64) - 40)) }))
        }) as _ }).collect();
        let w: Vec<Arg> = g.iter().map(|g| Arg::Refine(g.as_ref())).collect();
        let x = eval(name, &w, 30).unwrap_or_else(|x| panic!("{name}{a:?} = {e}: {x}"));
        let y = eval_expr(&e, 30).unwrap_or_else(|x| panic!("{e}: {x}"));
        assert!(x.re.overlaps(&y.re) && x.im.overlaps(&y.im), "{name}{a:?} = {e}: {:?} vs {:?}", x.to_f64(), y.to_f64());
        n += 1;
    };
    for f in FUNCTIONS {
        if f.arity.contains(&1) {
            args1.iter().for_each(|a| check(f.name, &[a.clone()]));
        }
        for a in &small {
            for b in &small {
                if f.arity.contains(&2) {
                    check(f.name, &[a.clone(), b.clone()]);
                }
                for c in small.iter().filter(|_| f.arity.contains(&3)).step_by(2) {
                    check(f.name, &[a.clone(), b.clone(), c.clone()]);
                }
                for (c, z) in [((3, 2), (1, 3)), ((2, 1), (-1, 2)), ((1, 2), (-3, 1))].iter().filter(|_| f.arity.contains(&4)) {
                    check(f.name, &[a.clone(), b.clone(), Rat::frac(c.0, c.1), Rat::frac(z.0, z.1)]);
                }
            }
        }
    }
    assert!(n > 700, "{n}");
    assert_eq!(exact("Gamma", &[Rat::frac(1, 2)]).unwrap().to_string(), "Sqrt[Pi]");
    // Euler numbers: beta(-4) = 5/2, beta(-6) = -61/2; eta(-3) = -1/8
    for (f, s, v) in [("DirichletBeta", -4, "5/2"), ("DirichletBeta", -6, "-61/2"), ("DirichletBeta", -9, "0"), ("DirichletEta", -3, "-1/8"), ("DirichletEta", -8, "0")] {
        assert_eq!(exact(f, &[Rat::from(s)]).unwrap().as_rat(), Rat::parse(v));
        assert_eq!(eval(f, &[q(s, 1)], 200).unwrap().exact, Rat::parse(v));
    }
    assert_eq!(exact("Zeta", &[Rat::from(2)]).unwrap().to_string(), parse("Pi^2/6").unwrap().to_string());
}

#[test]
fn refuses_with_a_reason() {
    let err = |n: &str, a: &[Arg]| eval(n, a, 20).unwrap_err();
    for (n, a) in [
        ("Gamma", vec![q(0, 1)]), ("Gamma", vec![q(-3, 1)]), ("LogGamma", vec![q(-1, 1)]), ("PolyGamma", vec![q(-7, 1)]), ("Zeta", vec![q(1, 1)]),
        ("ExpIntegralEi", vec![q(0, 1)]), ("LogIntegral", vec![q(1, 1)]), ("CosIntegral", vec![q(0, 1)]), ("BesselY", vec![q(2, 1), q(0, 1)]),
        ("BesselK", vec![q(1, 2), q(0, 1)]), ("BesselJ", vec![q(-1, 2), q(0, 1)]), ("EllipticK", vec![q(1, 1)]), ("PolyLog", vec![q(1, 1), q(1, 1)]),
        ("ProductLog", vec![q(-1, 1), q(0, 1)]), ("Hypergeometric2F1", vec![q(1, 1), q(1, 1), q(2, 1), q(1, 1)]), ("Gamma", vec![q(0, 1), q(0, 1)]),
        ("ExpIntegralE", vec![q(1, 1), q(0, 1)]), ("Beta", vec![q(-1, 1), q(3, 1)]), ("Factorial", vec![q(-1, 1)]), ("HurwitzZeta", vec![q(2, 1), q(-3, 1)]),
    ] {
        assert!(matches!(err(n, &a), Why::Pole(_)), "{n}: {:?}", err(n, &a));
    }
    assert!(matches!(err("Gama", &[q(1, 1)]), Why::UnknownFunction(_)));
    assert!(matches!(err("Gamma", &[]), Why::BadArguments(_)));
    assert!(matches!(eval("Gamma", &[q(1, 3)], 0), Err(Why::BadArguments(_))));
    assert!(matches!(eval("Gamma", &[q(1, 3)], usize::MAX), Err(Why::BadArguments(_))));
    assert!(matches!(err("PolyGamma", &[q(1, 2), q(1, 1)]), Why::BadArguments(_)));
    assert!(matches!(err("Hypergeometric1F1", &[q(1, 2), q(-2, 1), q(1, 1)]), Why::Undefined(_)));
    assert!(matches!(err("Hypergeometric1F1", &[q(-2, 1), q(-2, 1), q(1, 1)]), Why::Undefined(_)));
    assert!(matches!(err("EllipticTheta", &[q(3, 1), q(0, 1), q(1, 1)]), Why::Undefined(_)));
    let huge = Arg::Exact(Rat::from(Int::from(10).pow(40)));
    assert_eq!(err("Gamma", &[huge.clone()]), Why::TooBig);
    assert_eq!(err("Erfc", &[huge.clone()]), Why::TooBig);
    assert_eq!(eval_with_budget("BesselJ", &[q(100_000, 1), q(100_000, 1)], 30, 10_000_000).unwrap_err(), Why::Budget);
    // Large but fine
    assert_eq!(decimal("Erf", &[huge.clone()], 5).unwrap().to_string(), "1.0000");
    assert_eq!(decimal("Zeta", &[huge], 5).unwrap().to_string(), "1.0000");
    // A value that is zero, given in a way that hides it: undecided, not guessed.
    let e = parse("Sin[Pi]").unwrap();
    assert!(matches!(eval_expr(&e, 10), Err(Why::Undecided(_))));
    for w in [Why::TooBig, Why::Budget, Why::TooWide] {
        assert!(w.to_string().ends_with('.'));
    }
}

#[test]
fn never_panics_on_hostile_arguments() {
    let mut g = Rng(4242);
    let nasty: Vec<Rat> = ["0", "1", "-1", "1/2", "-1/2", "2", "-2", "7", "-40", "1000", "-1000", "100000", "99999999999", "-99999999999"].iter().map(|s| Rat::parse(s).unwrap())
        .chain([Rat::from(10).pow(-30), -Rat::from(10).pow(-30), Rat::from(10).pow(30), -Rat::from(10).pow(30), Rat::from(10).pow(400), Rat::from(10).pow(-400)])
        .chain([Rat::one() - Rat::from(10).pow(-25), Rat::one() + Rat::from(10).pow(-25), Rat::from(-3) + Rat::from(10).pow(-20), Rat::frac(355, 113)])
        .collect();
    for f in FUNCTIONS {
        for &k in f.arity {
            for _ in 0..if k == 0 { 1 } else { 90 } {
                let a: Vec<Arg> = (0..k)
                    .map(|_| {
                        let mut r = || nasty[g.next() as usize % nasty.len()].clone();
                        let (x, y) = (r(), r());
                        if g.next() % 4 == 0 { Arg::Complex(x, y) } else { Arg::Exact(x) }
                    })
                    .collect();
                if let Ok(v) = eval_with_budget(f.name, &a, 15, 3_000_000) {
                    assert!(v.re.is_finite() && v.im.is_finite());
                }
            }
        }
    }
}

#[test]
fn intervals_enclose_every_point() {
    let mut g = Rng(99);
    for (name, k) in [("Gamma", 0), ("Erf", 0), ("Zeta", 0), ("AiryAi", 0), ("EllipticE", 0), ("ProductLog", 0), ("SinIntegral", 0), ("BesselJ", 1), ("PolyLog", 1), ("BesselK", 1)] {
        for i in 0..12 {
            let lo = Rat::frac(g.int(100, 900), 1000) + if name == "Zeta" { Rat::from(1) } else { Rat::zero() };
            let w = Rat::frac(1, [10, 1000, 10_000_000][i % 3]);
            let hi = if name == "PolyLog" || name == "EllipticE" { &lo + &(w * Rat::frac(1, 10)) } else { &lo + &w };
            let mut a = vec![Arg::from(2i64); k];
            a.push(Arg::Interval(lo.clone(), hi.clone()));
            let Ok(v) = eval(name, &a, 20) else { continue };
            for j in 0..5 {
                let x = &lo + &(&(&hi - &lo) * &Rat::frac(j, 4));
                *a.last_mut().unwrap() = Arg::Exact(x);
                let t = eval(name, &a, 20).unwrap();
                assert!(v.re.overlaps(&t.re), "{name}");
            }
        }
    }
    // A pole inside the interval is refused.
    assert_eq!(eval("Gamma", &[Arg::Interval(Rat::frac(-3, 2), Rat::frac(-1, 2))], 10).unwrap_err(), Why::TooWide);
}

#[test]
fn expressions_mixing_functions() {
    let v = |s: &str, n: usize| decimal_expr(&parse(s).unwrap(), n).unwrap().to_string();
    assert_eq!(v("Gamma[1/3] + Sqrt[Pi] Zeta[3]", 30), "4.80952892172052948078587148023");
    assert_eq!(v("BesselJ[0, Pi] Exp[-EulerGamma]", 30), "-0.170819655939317477539786028117");
    assert_eq!(v("Log[-2]", 12), "0.693147180560 + 3.14159265359 i");
    assert_eq!(v("ArcSin[2]", 12), "1.57079632679 - 1.31695789692 i");
    assert_eq!(v("1/3", 5), "0.33333");
    assert!(matches!(eval_expr(&parse("Foo[2]").unwrap(), 5), Err(Why::UnknownFunction(_))));
    assert!(matches!(eval_expr(&parse("x + 1").unwrap(), 5), Err(Why::BadArguments(_))));
    assert!(matches!(eval_expr(&parse("1 + Gamma[-2]").unwrap(), 5), Err(Why::Pole(_))));
    let _ = |e: &Expr| matches!(e.node(), Node::Int(_));
}

#[test]
fn machine_values_respect_their_error_estimate() {
    let mut g = Rng(31337);
    let mut n = 0;
    for f in FUNCTIONS {
        for &k in f.arity.iter().filter(|k| **k > 0) {
            for _ in 0..40 {
                let a: Vec<f64> = (0..k).map(|_| g.int(-3000, 9000) as f64 / 1000.0).collect();
                let Some(v) = fast(f.name, &a) else { continue };
                let x: Vec<Arg> = a.iter().map(|x| Arg::Exact(Rat::from_f64(*x).unwrap())).collect();
                let t = eval(f.name, &x, 20).unwrap().re.to_f64();
                // An estimate, so allow a factor 4.
                assert!((v.value - t).abs() <= 4.0 * v.error + 1e-300, "{}{a:?}: {} vs {t}, error {}", f.name, v.value, v.error);
                assert!(v.error <= 1e-11 * t.abs(), "{}{a:?}", f.name);
                n += 1;
            }
        }
    }
    assert!(n > 1000, "{n}");
}

// ---------- found by an adversarial review ----------
#[test]
fn a_tiny_imaginary_part_still_picks_the_side_of_a_cut() {
    let v = |s: &str| decimal_expr(&parse(s).unwrap(), 15).unwrap().to_string();
    assert_eq!(v("Log[-1 - 10^-400 I]"), "0e-800 - 3.14159265358979 i");
    assert_eq!(v("Log[-1 + 10^-400 I]"), "0e-800 + 3.14159265358979 i");
    assert_eq!(v("(-1 - 10^-30000 I)^(1/3)"), "0.500000000000000 - 0.866025403784439 i");
    assert_eq!(v("LogIntegral[-2 - 10^-400 I]"), "0.0355322759135605 - 3.73515048255125 i");
}
#[test]
fn intervals_across_a_cut_or_zero_stay_honest() {
    // theta_2(0, q) = 2 q^(1/4) + ... is complex for q < 0.
    let v = eval("EllipticTheta", &[q(2, 1), q(0, 1), Arg::Interval(Rat::frac(-1, 100), Rat::frac(1, 100))], 10).unwrap();
    for x in [q(-1, 100), q(-1, 300), q(1, 100)] {
        let t = eval("EllipticTheta", &[q(2, 1), q(0, 1), x], 20).unwrap();
        assert!(v.re.overlaps(&t.re) && v.im.overlaps(&t.im));
    }
    // Once an endless recursion.
    for (s, a, b) in [(2, -3, 3), (3, -3, 1), (2, -1, 1)] {
        assert_eq!(eval("PolyLog", &[q(s, 1), Arg::Interval(Rat::from(a), Rat::from(b))], 10).unwrap_err(), Why::TooWide);
    }
}
#[test]
fn a_series_may_end_before_its_lower_parameter_reaches_zero() {
    for (a, b) in [(-5, -1), (-1, -5)] {
        assert_eq!(eval("Hypergeometric2F1", &[q(a, 1), q(b, 1), q(-3, 1), q(1, 2)], 10).unwrap().exact, Some(Rat::frac(1, 6)));
    }
    // Small whole arguments: no panic.
    for i in 0..9i64.pow(3) {
        let a = [i % 9 - 6, i / 9 % 9 - 6, i / 81 - 6].map(Rat::from);
        let x = [a[0].clone(), a[1].clone(), a[2].clone(), Rat::frac(1, 3)];
        let _ = (exact("Hypergeometric2F1", &x), exact("Hypergeometric1F1", &a), exact("Beta", &a), exact("BetaRegularized", &a), exact("Gamma", &a));
    }
}
#[test]
fn conventions_and_missing_values() {
    let v = |s: &str| decimal_expr(&parse(s).unwrap(), 12).map(|d| d.to_string());
    assert!(matches!(v("0^0"), Err(Why::Undefined(_))));
    assert!(matches!(v("0^I"), Err(Why::Undefined(_))));
    assert!(v("0^Erf[0]").is_err());
    for s in ["1/(1 - 1)", "Log[0]", "Log[1, 8]", "Cot[0]", "ArcTanh[1]", "ArcTan[I]", "HurwitzZeta[3, -2]", "BesselY[-1, 0]", "BetaRegularized[-2, -1/2, 1/2]"] {
        assert!(matches!(v(s), Err(Why::Pole(_))), "{s}: {:?}", v(s));
    }
    // Q(a, 0) has no value when a is 0, -1, ...
    assert!(v("GammaRegularized[0, 0]").is_err() && v("GammaRegularized[-1, 0]").is_err());
    assert_eq!(v("GammaRegularized[-1, 2]").unwrap(), "0");
    // The Hurwitz sum has no division by zero for s <= 0.
    for (s, x) in [("HurwitzZeta[-2, -3]", "14.0000000000"), ("HurwitzZeta[0, 0]", "0.500000000000"), ("HurwitzZeta[3, -1/2]", "0.414398322117"), ("Zeta[2, -1/2]", "8.93480220054")] {
        assert_eq!(v(s).unwrap(), x);
    }
    assert_eq!(v("HurwitzZeta[-3/2, -2]").unwrap(), "-0.0254852018898 - 3.82842712475 i");
    // Mathematica's Zeta[3, a] uses |k + a|^-3.
    assert!(matches!(v("Zeta[3, -1/2]"), Err(Why::Undefined(_))));
    assert_eq!(v("BesselY[-3/2, 0]").unwrap(), "0");
    assert_eq!(v("Gamma[1/3, 2, 2]").unwrap(), "0");
    assert_eq!(v("ArithmeticGeometricMean[1, -2 + I]").unwrap(), "-0.178866979357 + 0.985872907298 i");
    assert_eq!(v("CoshIntegral[3 - 38999 I]").unwrap(), "-0.000172374851034 - 1.57060510711 i");
    assert_eq!(v("Coth[1] + ArcCot[0]").unwrap(), "2.88383161229");
}
#[test]
fn rounded_inputs_give_no_more_digits_than_they_carry() {
    let v = |e: &Expr| decimal_expr(e, 30).unwrap();
    let e = v(&parse("Erf[0.5]").unwrap());
    assert!(e.digits < 17 && "0.520499877813046537682746653892".starts_with(&e.re[..e.re.len() - 1]), "{e}");
    let e = v(&Expr::call("Gamma", vec![Expr::dec(Rat::frac(314, 100), 3)]));
    assert!((1..=4).contains(&e.digits), "{e}");
    assert!(!eval_expr(&parse("0.1").unwrap(), 20).unwrap().is_exact());
    assert_eq!(decimal_expr(&parse("0.5").unwrap(), 5).unwrap().re, "0.50000");
}
#[test]
fn work_is_bounded() {
    // Powers of powers are not multiplied out.
    assert!(decimal_expr(&parse("((((9^64)^64)^64)^64)^64").unwrap(), 5).is_ok());
    // Once a budget is spent everything stops at once, and the budget outside is untouched.
    for (f, a) in [("Gamma", vec![q(1, 3)]), ("EllipticK", vec![q(1, 3)]), ("Pi", vec![]), ("Zeta", vec![q(3, 1)]), ("Catalan", vec![]), ("Erf", vec![q(1, 3)])] {
        assert_eq!(eval_with_budget(f, &a, 1_000_000, 1_000_000).unwrap_err(), Why::Budget, "{f}");
    }
    assert!(eval_with_budget("PolyLog", &[q(-1999, 1), q(-7, 3)], 20, 1_000_000).is_err());
    assert!(budget_left() > 1 << 60);
    assert!(Real::one().exp().is_finite());
    let used = with_budget(1_000_000, || { eval("Erf", &[q(1, 3)], 20).unwrap(); 1_000_000 - budget_left() });
    assert!((1..1_000_000).contains(&used));
    // The error of erf here is near 2^-60000000; its bounds are widened, not written out.
    let e = eval("Erf", &[q(-6468, 1)], 20).unwrap();
    assert!(e.contains(&Rat::from(-1), &Rat::zero()) && !e.contains(&(Rat::from(-1) + Rat::frac(1, 2).pow(2000)), &Rat::zero()));
}
#[test]
fn underflow_is_not_reported_as_an_exact_zero() {
    let v = fast("Erfc", &[30.0]).unwrap();
    assert!(v.value == 0.0 && v.error > 0.0);
    assert_eq!(fast("Erf", &[0.0]), Some(Fast { value: 0.0, error: 0.0 }));
}
