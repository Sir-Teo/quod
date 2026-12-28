//! Balls and intervals must contain the true value. "True" here is the same function at a much higher precision,
//! compared where possible with the old fixed-point `Ball`, which uses other algorithms, and with the platform's `f64`.
use quod_num::{constant, work, Ball, ComplexBall, Int, Iv, Mag, Rat, RealBall};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Mostly ordinary numbers in [a, b], some of them very close to an end or to zero.
    fn within(&mut self, a: f64, b: f64) -> f64 {
        let t = self.unit();
        match self.next() % 8 {
            0 => a + (b - a) * t * 2f64.powi(-((self.next() % 40) as i32)),
            1 => b - (b - a) * t * 2f64.powi(-((self.next() % 40) as i32)),
            2 if a <= 0.0 && b >= 0.0 => (a + (b - a) * t) * 2f64.powi(-((self.next() % 60) as i32)),
            _ => a + (b - a) * t,
        }
        .clamp(a, b)
    }
}
struct Fun {
    name: &'static str,
    from: f64,
    to: f64,
    ball: fn(&RealBall) -> RealBall,
    old: fn(&Ball) -> Option<Ball>,
    iv: fn(Iv) -> Iv,
    f64: fn(f64) -> f64,
}
fn half(x: RealBall) -> RealBall {
    x.mul_2k(-1)
}
fn both(x: &RealBall, minus: bool) -> RealBall {
    let (a, b) = (x.exp(), (-x).exp());
    half(if minus { &a - &b } else { &a + &b })
}
const FUNS: &[Fun] = &[
    Fun { name: "exp", from: -30.0, to: 30.0, ball: RealBall::exp, old: Ball::exp, iv: Iv::exp, f64: f64::exp },
    Fun { name: "ln", from: 1e-9, to: 1e6, ball: RealBall::ln, old: Ball::ln, iv: Iv::ln, f64: f64::ln },
    Fun { name: "sin", from: -100.0, to: 100.0, ball: RealBall::sin, old: |b| Some(b.sin()), iv: Iv::sin, f64: f64::sin },
    Fun { name: "cos", from: -100.0, to: 100.0, ball: RealBall::cos, old: |b| Some(b.cos()), iv: Iv::cos, f64: f64::cos },
    Fun { name: "atan", from: -50.0, to: 50.0, ball: RealBall::atan, old: |b| Some(b.atan()), iv: Iv::atan, f64: f64::atan },
    Fun { name: "sqrt", from: 0.0, to: 1e6, ball: RealBall::sqrt, old: Ball::sqrt, iv: Iv::sqrt, f64: f64::sqrt },
    Fun { name: "sinh", from: -20.0, to: 20.0, ball: |x| both(x, true), old: |_| None, iv: Iv::sinh, f64: f64::sinh },
    Fun { name: "cosh", from: -20.0, to: 20.0, ball: |x| both(x, false), old: |_| None, iv: Iv::cosh, f64: f64::cosh },
    Fun { name: "tanh", from: -20.0, to: 20.0, ball: |x| &both(x, true) / &both(x, false), old: |_| None, iv: Iv::tanh, f64: f64::tanh },
    Fun {
        name: "asin",
        from: -1.0,
        to: 1.0,
        ball: |x| RealBall::atan2(x, &(&RealBall::one() - &x.sqr()).sqrt()),
        old: |_| None,
        iv: Iv::asin,
        f64: f64::asin,
    },
    Fun {
        name: "acos",
        from: -0.999,
        to: 0.999,
        ball: |x| &half(constant::pi()) - &RealBall::atan2(x, &(&RealBall::one() - &x.sqr()).sqrt()),
        old: |_| None,
        iv: Iv::acos,
        f64: f64::acos,
    },
    Fun {
        name: "asinh",
        from: -1000.0,
        to: 1000.0,
        ball: |x| (x + &x.sqr().add_i(1).sqrt()).ln(),
        old: |_| None,
        iv: Iv::asinh,
        f64: f64::asinh,
    },
    Fun {
        name: "acosh",
        from: 1.001,
        to: 1000.0,
        ball: |x| (x + &x.sqr().add_i(-1).sqrt()).ln(),
        old: |_| None,
        iv: Iv::acosh,
        f64: f64::acosh,
    },
    Fun {
        name: "atanh",
        from: -0.999,
        to: 0.999,
        ball: |x| half((&x.add_i(1) / &(&RealBall::one() - x)).ln()),
        old: |_| None,
        iv: Iv::atanh,
        f64: f64::atanh,
    },
];
fn at<T>(bits: u32, f: impl FnOnce() -> T) -> T {
    work::with_prec(bits, f)
}
/// Rational ends of the value at high precision.
fn truth(f: &Fun, x: f64) -> (Rat, Rat) {
    at(300, || (f.ball)(&RealBall::f64(x))).bounds().unwrap_or_else(|| panic!("{} {x:?}", f.name))
}

#[test]
fn balls_contain_the_value() {
    let mut r = Rng(0x9E3779B97F4A7C15);
    for f in FUNS {
        for _ in 0..300 {
            let x = r.within(f.from, f.to);
            let (lo, hi) = truth(f, x);
            for bits in [53, 64, 113] {
                let y = at(bits, || (f.ball)(&RealBall::f64(x)));
                if !y.is_finite() {
                    assert!(f.name == "asin" && x.abs() > 0.999, "{}({x:?}) unknown", f.name);
                    continue;
                }
                assert!(y.contains(&lo) && y.contains(&hi), "{}({x:?}) at {bits} bits", f.name);
            }
            // The platform's library agrees to 11 digits, so the truth is the right function.
            let (v, w) = ((f.f64)(x), lo.to_f64());
            assert!((v - w).abs() <= 1e-11 * v.abs() + 1e-300 || ["sin", "cos", "asinh"].contains(&f.name) && (v - w).abs() < 1e-9, "{}({x:?}): {v} and {w}", f.name);
        }
    }
}
#[test]
fn wide_balls_contain_all_values() {
    let mut r = Rng(77);
    for f in FUNS {
        for _ in 0..200 {
            let c = r.within(f.from, f.to);
            let rad = (c.abs() + 0.01) * 2f64.powi(-((r.next() % 50) as i32) - 1);
            let y = at(64, || (f.ball)(&RealBall::f64(c).plus_error(Mag::from_f64(rad))));
            for t in [c - rad, c + rad, c + rad * (2.0 * r.unit() - 1.0)] {
                if t < f.from || t > f.to || (Rat::from_f64(t).unwrap() - Rat::from_f64(c).unwrap()).abs() > Rat::from_f64(rad).unwrap() {
                    continue;
                }
                let (lo, hi) = truth(f, t);
                assert!(!y.is_finite() || y.contains(&lo) && y.contains(&hi), "{}({c:?} +- {rad:?}) misses {t:?}", f.name);
            }
        }
    }
}
#[test]
fn intervals_contain_all_values() {
    let mut r = Rng(4711);
    let rat = |x: f64| Rat::from_f64(x);
    for f in FUNS {
        for k in 0..400 {
            let a = r.within(f.from, f.to);
            let b = if k % 3 == 0 { a } else { r.within(f.from, f.to) };
            let (a, b) = (a.min(b), a.max(b));
            let y = (f.iv)(Iv::new(a, b));
            assert!(!y.is_empty() && y.is_ok(), "{}([{a:?}, {b:?}]) = {y}", f.name);
            for t in [a, b, (a + (b - a) * r.unit()).clamp(a, b)] {
                let (lo, hi) = truth(f, t);
                let inside = rat(y.lo()).is_none_or(|l| l <= lo) && rat(y.hi()).is_none_or(|h| hi <= h);
                // At a point where the value is a machine number the high-precision ball is a little wider than it.
                let near = |v: f64| rat(v).is_some_and(|v| (&v - &lo).abs() < Rat::new(Int::ONE, Int::ONE.shl(200)));
                assert!(inside || near(y.lo()) || near(y.hi()), "{}([{a:?}, {b:?}]) = {y} misses {t:?}", f.name);
            }
            if a == b {
                assert!(y.width() <= 1e-13 * y.mag() + 1e-300, "{}({a:?}) = {y} is too wide", f.name);
            }
        }
    }
}
#[test]
fn agrees_with_the_old_ball() {
    let mut r = Rng(5);
    for f in FUNS {
        for _ in 0..200 {
            let x = r.within(f.from.max(-20.0), f.to.min(20.0));
            let Some(b) = (f.old)(&Ball::rat(&Rat::from_f64(x).unwrap(), 200)) else { continue };
            let (lo, hi) = truth(f, x);
            let one = Int::ONE.shl(200);
            let (a, b) = (Rat::new(b.lo(), one.clone()), Rat::new(b.hi(), one));
            assert!(a <= hi && lo <= b, "{}({x:?})", f.name);
        }
    }
}
#[test]
fn arithmetic_contains_the_value() {
    let mut r = Rng(99);
    for _ in 0..20_000 {
        let mut num = || (r.unit() - 0.5) * 2f64.powi((r.next() % 80) as i32 - 40);
        let (x, y) = (num(), num());
        let (p, q) = (Rat::from_f64(x).unwrap(), Rat::from_f64(y).unwrap());
        let (a, b) = (RealBall::f64(x), RealBall::f64(y));
        let (i, j) = (Iv::from(x), Iv::from(y));
        at(40, || {
            for (e, u, v) in [(&p + &q, &a + &b, i.add(j)), (&p - &q, &a - &b, i.sub(j)), (&p * &q, &a * &b, i.mul(j))] {
                assert!(u.contains(&e) && Rat::from_f64(v.lo()).unwrap() <= e && e <= Rat::from_f64(v.hi()).unwrap(), "{x:?} {y:?}");
            }
            if !q.is_zero() {
                let (e, v) = (&p / &q, i.div(j));
                assert!((&a / &b).contains(&e) && Rat::from_f64(v.lo()).unwrap() <= e && e <= Rat::from_f64(v.hi()).unwrap(), "{x:?} / {y:?}");
            }
        });
    }
}
#[test]
fn constants_have_their_known_digits() {
    let digits = [
        ("3.1415926535897932384626433832795028841971693993751058", constant::pi as fn() -> RealBall),
        ("0.6931471805599453094172321214581765680755001343602552", constant::ln2),
        ("0.5772156649015328606065120900824024310421593359399235", constant::euler_gamma),
        ("0.9159655941772190150546035149323841107741493742816721", constant::catalan),
        ("1.2020569031595942853997381615114499907649862923404988", constant::zeta3),
    ];
    for (d, f) in digits {
        let v = Rat::parse(d).unwrap();
        for bits in [30, 53, 100, 160] {
            assert!(at(bits, || f().plus_error(Mag::pow2(-170))).contains(&v), "{d} at {bits}");
        }
        assert!(at(160, || f().rel_bits() > 140.0), "{d}");
    }
    let b = constant::bernoulli(10).unwrap();
    let want = [(1, 6), (-1, 30), (1, 42), (-1, 30), (5, 66), (-691, 2730), (7, 6), (-3617, 510)];
    for ((n, d), (p, q)) in b.iter().zip(want) {
        assert_eq!(Rat::new(n.clone(), d.clone()), Rat::frac(p, q));
    }
}
#[test]
fn complex_identities() {
    let mut r = Rng(3);
    for _ in 0..500 {
        let mut z = || ComplexBall::new(RealBall::f64(6.0 * (r.unit() - 0.5)), RealBall::f64(6.0 * (r.unit() - 0.5)));
        let (a, b) = (z(), z());
        assert!((&a + &b).exp().overlaps(&(&a.exp() * &b.exp())));
        assert!(a.ln().exp().overlaps(&a) && a.sqrt().sqr().overlaps(&a) && a.sqrt().re.to_f64() >= 0.0);
        assert!((&(&a * &b) / &b).overlaps(&a) && a.powi(-3).overlaps(&(&a * &a.sqr()).inv()));
        let (s, c) = a.sin_cos();
        assert!((&s.sqr() + &c.sqr()).overlaps(&ComplexBall::one()));
        let (s, c) = (&a.scale(&constant::pi())).sin_cos();
        let (u, v) = a.sin_cos_pi();
        assert!(s.overlaps(&u) && c.overlaps(&v));
    }
    let i = ComplexBall::i();
    assert!((&i.ln() - &ComplexBall::new(RealBall::zero(), constant::pi().mul_2k(-1))).contains_zero());
    assert_eq!(i.powi(2).as_i64(), Some(-1));
}
#[test]
fn gamma_and_error_function() {
    let mut r = Rng(8);
    for _ in 0..500 {
        let x = r.within(0.05, 160.0);
        let (g, h) = (Iv::from(x).gamma(), Iv::from(x).add(Iv::ONE).gamma());
        let m = g.mul(Iv::from(x));
        assert!(!m.meet(&h).is_empty(), "Gamma({x:?})");
        let y = r.within(-5.0, 5.0);
        let (e, c) = (Iv::from(y).erf(), Iv::from(y).erfc());
        assert!(e.add(c).contains(1.0), "erf({y:?})");
        let old = Ball::rat(&Rat::from_f64(y).unwrap(), 160).erf().unwrap();
        let one = Int::ONE.shl(160);
        let (lo, hi) = (Rat::new(old.lo(), one.clone()), Rat::new(old.hi(), one));
        assert!(Rat::from_f64(e.lo()).unwrap() <= hi && lo <= Rat::from_f64(e.hi()).unwrap(), "erf({y:?})");
    }
    let g = Iv::from(0.5).gamma().sqr();
    assert!(!g.meet(&Iv::PI).is_empty() && Iv::from(5.0).gamma().contains(24.0));
}
/// When the budget ends in the middle, a ball may become wide or unknown, never wrong.
#[test]
fn running_out_never_makes_a_ball_wrong() {
    let mut r = Rng(21);
    for f in FUNS {
        for _ in 0..60 {
            let x = r.within(f.from, f.to);
            let (lo, hi) = truth(f, x);
            let units = 1 << (r.next() % 18);
            let (y, _) = work::limited(units, || at(200, || (f.ball)(&RealBall::f64(x))));
            assert!(!y.is_finite() || y.contains(&lo) && y.contains(&hi), "{}({x:?}) with {units} units", f.name);
        }
    }
}
/// One value too large to write down says nothing, and stops nothing.
#[test]
fn an_overflow_is_local() {
    let r = work::within(work::Limits { units: Some(1 << 40), ..Default::default() }, || {
        assert!(!RealBall::from(1i64 << 55).exp().is_finite());
        let s = RealBall::from(1).mul_2k(200_000).sin();
        assert!(s.contains(&Rat::from(1)) && s.contains(&Rat::from(-1)));
        assert!(!RealBall::from(1).mul_2k(1 << 59).is_finite());
        (RealBall::from(2).sqrt().to_f64(), work::stopped())
    });
    assert_eq!((r.value, r.why), ((2f64.sqrt(), false), None));
    // A sequence of values that was not finished is not returned as if it were.
    std::thread::spawn(|| assert!(work::limited(1000, || constant::bernoulli(200)).0.is_none())).join().unwrap();
}
/// Powers of a base that touches zero: undefined points are left out, but an empty result must mean undefined everywhere.
#[test]
fn powers_at_zero() {
    let r = Iv::new(-1.0, 1.0);
    let p = Iv::ZERO.pow(r);
    assert!(p.contains(0.0) && !p.is_ok());
    assert!(Iv::ZERO.pow(Iv::ZERO).is_empty() && !Iv::new(0.0, 1.0).pow(Iv::ZERO).is_ok());
    assert!(Iv::ZERO.pow(Iv::new(-2.0, -1.0)).is_empty());
    assert!(Iv::new(0.0, 2.0).pow(Iv::new(0.5, 1.0)).is_ok());
}
/// The angle of a large number needs pi to 1,300 bits, and the work of the question may end in the middle of that. Whatever
/// comes out then is used by nobody, but there has to be something.
#[test]
fn stopped_while_an_angle_is_reduced() {
    let sine = || Iv::from(1e300).sin();
    let whole = work::within(work::Limits { units: Some(1 << 40), ..Default::default() }, sine);
    assert!(whole.why.is_none() && whole.value.mag() <= 1.0);
    let mut stopped = 0;
    for n in 0..=whole.units {
        let r = work::within(work::Limits { units: Some(n), ..Default::default() }, sine);
        stopped += r.why.is_some() as u64;
        // Within what it needs it is the same as without a limit
        assert!(r.why.is_some() || r.value == whole.value, "{n}: {:?}", r.value);
    }
    assert!(stopped > 0 && whole.units > 0, "{stopped} of {}", whole.units);
}
