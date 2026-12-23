//! Distribution values against mpmath 1.3.0 (50 digits). Regenerating them needs only the
//! textbook formulas: erfc, erfinv, gammainc, betainc and root finding.
use quod_life::dist::Dist::{self, *};
use quod_life::num::{r, Num};
use quod_num::Rat;

const ROWS: &[(&str, &str, &str, &str)] = &[
    ("normal 0 1", "cdf", "1.96", "0.975002104852"),
    ("normal 0 1", "pdf", "1.96", "0.0584409443335"),
    ("normal 0 1", "cdf", "-3", "0.00134989803163"),
    ("normal 0 1", "pdf", "-3", "0.00443184841194"),
    ("normal 0 1", "cdf", "9", "1"),
    ("normal 0 1", "pdf", "9", "1.02797735717 × 10^-18"),
    ("normal 0 1", "cdf", "-20", "2.75362411861 × 10^-89"),
    ("normal 0 1", "pdf", "-20", "5.52094836216 × 10^-88"),
    ("normal 100 225", "cdf", "130", "0.977249868052"),
    ("normal 100 225", "pdf", "130", "0.00359939776755"),
    ("normal 1 2", "cdf", "0", "0.239750061093"),
    ("normal 1 2", "pdf", "0", "0.219695644734"),
    ("normal 0 1", "q", "0.975", "1.95996398454"),
    ("normal 0 1", "q", "0.0001", "-3.71901648546"),
    ("normal 100 225", "q", "0.95", "124.672804404"),
    ("normal 1 2", "q", "0.3", "0.258385682813"),
    ("normal 0 1", "q", "0.999999999", "5.99780701501"),
    ("t 1", "cdf", "1", "0.75"),
    ("t 1", "pdf", "1", "0.159154943092"),
    ("t 10", "cdf", "2.228", "0.974994114091"),
    ("t 10", "pdf", "2.228", "0.0423946247064"),
    ("t 7.5", "cdf", "-3.1", "0.00794207594543"),
    ("t 7.5", "pdf", "-3.1", "0.0115924020562"),
    ("t 200", "cdf", "0.01", "0.503984372423"),
    ("t 200", "pdf", "0.01", "0.398423894871"),
    ("t 3", "cdf", "-40", "0.0000171903403946"),
    ("t 3", "pdf", "-40", "0.00000128734502896"),
    ("t 10", "q", "0.975", "2.22813885199"),
    ("t 1", "q", "0.95", "6.31375151468"),
    ("t 30", "q", "0.005", "-2.74999565357"),
    ("t 4.5", "q", "0.9", "1.50088531751"),
    ("chi 1", "cdf", "3.84", "0.949956478751"),
    ("chi 1", "sf", "3.84", "0.0500435212487"),
    ("chi 1", "pdf", "3.84", "0.0298468874831"),
    ("chi 5", "cdf", "11", "0.948620016517"),
    ("chi 5", "sf", "11", "0.0513799834831"),
    ("chi 5", "pdf", "11", "0.0198270539523"),
    ("chi 50", "cdf", "30", "0.0111647802716"),
    ("chi 50", "sf", "30", "0.988835219728"),
    ("chi 50", "pdf", "30", "0.00414989705024"),
    ("chi 2.5", "cdf", "0.1", "0.0202982665796"),
    ("chi 2.5", "sf", "0.1", "0.97970173342"),
    ("chi 2.5", "pdf", "0.1", "0.248128527125"),
    ("chi 3", "cdf", "90", "1"),
    ("chi 3", "sf", "90", "2.19057011929 × 10^-19"),
    ("chi 3", "pdf", "90", "1.08337705882 × 10^-19"),
    ("chi 3", "q", "0.95", "7.81472790325"),
    ("chi 1", "q", "0.05", "0.00393214000002"),
    ("chi 100", "q", "0.5", "99.334129236"),
    ("f 3 20", "cdf", "4", "0.977923000338"),
    ("f 3 20", "pdf", "4", "0.0193199063219"),
    ("f 1 1", "cdf", "2.5", "0.640982964029"),
    ("f 1 1", "pdf", "2.5", "0.057519099548"),
    ("f 10 5", "cdf", "0.2", "0.0148688004081"),
    ("f 10 5", "pdf", "0.2", "0.240765948445"),
    ("f 2.5 60", "cdf", "9", "0.999864234417"),
    ("f 2.5 60", "pdf", "9", "0.000120965346576"),
    ("f 3 20", "q", "0.95", "3.09839121214"),
    ("f 10 5", "q", "0.01", "0.177420533643"),
    ("poisson 3", "pdf", "2", "0.224041807655"),
    ("poisson 3", "cdf", "2", "0.423190081127"),
    ("poisson 3", "pdf", "0", "0.0497870683679"),
    ("poisson 3", "cdf", "0", "0.0497870683679"),
    ("poisson 0.5", "pdf", "4", "0.00157950692633"),
    ("poisson 0.5", "cdf", "4", "0.99982788437"),
    ("poisson 100", "pdf", "80", "0.00519785412598"),
    ("poisson 100", "cdf", "80", "0.0226491766423"),
    ("poisson 1000", "pdf", "1100", "0.000094989442423"),
    ("poisson 1000", "cdf", "1100", "0.999132359037"),
    ("binomial 5 0.5", "pdf", "3", "0.3125"),
    ("binomial 5 0.5", "cdf", "3", "0.8125"),
    ("binomial 20 0.3", "pdf", "4", "0.130420974374"),
    ("binomial 20 0.3", "cdf", "4", "0.237507778878"),
    ("binomial 1000 0.1", "pdf", "80", "0.00434634494407"),
    ("binomial 1000 0.1", "cdf", "80", "0.0176115746758"),
    ("binomial 10000 0.5", "pdf", "5050", "0.00483949514232"),
    ("binomial 10000 0.5", "cdf", "5050", "0.843752395245"),
    ("binomial 100000 0.01", "pdf", "900", "0.000071792387969"),
    ("binomial 100000 0.01", "cdf", "900", "0.00066084133345"),
];
fn dist(s: &str) -> Dist {
    let v: Vec<&str> = s.split(' ').collect();
    let q = |i: usize| Rat::parse(v[i]).unwrap();
    match v[0] {
        "normal" => Normal { mean: q(1), var: q(2) },
        "t" => StudentT { df: q(1) },
        "chi" => ChiSquare { df: q(1) },
        "f" => F { d1: q(1), d2: q(2) },
        "poisson" => Poisson { rate: q(1) },
        _ => Binomial { n: q(1).to_i64().unwrap(), p: q(2) },
    }
}
fn value(d: &Dist, op: &str, x: Rat) -> Num {
    match op {
        "cdf" => d.between(None, Some((x, true))),
        "sf" => d.between(Some((x, false)), None),
        "pdf" => d.density(&x),
        _ => d.quantile(&x),
    }
    .unwrap()
}
#[test]
fn agrees_with_mpmath() {
    for (d, op, x, want) in ROWS {
        let v = value(&dist(d), op, Rat::parse(x).unwrap());
        assert_eq!(v.dec(12), *want, "{d} {op} {x}");
    }
}
#[test]
fn quantiles_invert_the_cdf() {
    for d in ["normal 3 7", "t 6", "chi 9", "f 4 11"].map(dist) {
        for p in [1, 20, 50, 77, 999] {
            let p = Rat::frac(p, 1000);
            let v = d.quantile(&p).unwrap();
            let below = d.between(None, Some((v.lo.clone(), true))).unwrap();
            let above = d.between(None, Some((v.hi.clone(), true))).unwrap();
            assert!(v.lo <= v.hi && below.lo <= p && p <= above.hi, "{d:?} {p}");
        }
    }
    for d in ["binomial 40 0.3", "poisson 6"].map(dist) {
        for p in [1, 20, 500, 770, 999] {
            let p = Rat::frac(p, 1000);
            let k = d.quantile(&p).unwrap().as_rat().unwrap().clone();
            assert!(d.between(None, Some((k.clone(), true))).unwrap().lo >= p);
            assert!(d.between(None, Some((k, false))).unwrap().hi < p);
        }
    }
}
#[test]
fn exact_where_rational() {
    let half = Rat::frac(1, 2);
    let p = |d: Dist, a, b| d.between(Some((r(a), true)), Some((r(b), true))).unwrap().as_rat().cloned().unwrap();
    assert_eq!(p(Binomial { n: 5, p: half.clone() }, 3, 3), Rat::frac(5, 16));
    assert_eq!(p(Binomial { n: 10, p: Rat::frac(1, 6) }, 2, 10), r(1) - Rat::frac(5, 6).pow(10) - Rat::frac(5, 6).pow(9) * Rat::frac(10, 6));
    assert_eq!(p(Hypergeometric { total: 52, good: 4, draws: 5 }, 2, 2), Rat::frac(2162, 54145));
    assert_eq!(p(Hypergeometric { total: 10, good: 8, draws: 5 }, 0, 2), r(0));
    assert_eq!(p(Geometric { p: Rat::frac(1, 6) }, 3, 3), Rat::frac(25, 216));
    assert_eq!(p(Uniform { a: r(0), b: r(10) }, 2, 5), Rat::frac(3, 10));
    assert_eq!(p(DiscreteUniform { a: 1, b: 20 }, 15, 99), Rat::frac(3, 10));
    let e = Exponential { rate: half.clone() }.between(Some((r(3), false)), None).unwrap();
    assert_eq!((e.form.as_str(), e.dec(10).as_str()), ("E^(-3/2)", "0.2231301601"));
    assert_eq!(Normal { mean: r(2), var: r(9) }.between(None, Some((r(2), false))).unwrap().as_rat(), Some(&half));
}
#[test]
fn extremes_stay_honest() {
    let z = Normal { mean: r(0), var: r(1) };
    let far = z.between(Some((r(100), false)), None).unwrap();
    assert!(far.lo.is_zero() && far.hi > r(0) && far.hi < Rat::from(10).pow(-360), "{}", far.dec(5));
    assert!(z.between(None, Some((r(9), true))).unwrap().prob(10).starts_with("1 - 1.13"));
    let tiny = Binomial { n: 1 << 45, p: Rat::frac(1, 3) }.between(None, Some((r(1 << 43), true))).unwrap();
    assert!(tiny.lo.is_zero() && tiny.hi < Rat::from(10).pow(-380));
    assert!(Hypergeometric { total: 1 << 45, good: 1 << 44, draws: 1 << 43 }.between(None, Some((r(9), true))).is_err());
    for d in [Normal { mean: r(0), var: r(0) }, Binomial { n: 3, p: r(2) }, Geometric { p: r(0) }, StudentT { df: r(0) }, Uniform { a: r(1), b: r(1) }] {
        assert!(d.between(None, Some((r(1), true))).is_err() && d.quantile(&Rat::frac(1, 2)).is_err() && d.density(&r(1)).is_err());
    }
}
