//! Random questions under random assumptions. Where the kernel says `True` or `False`, it has to be so at every sample point
//! at which the conditions it names hold. The points are looked at here, with fractions, or machine numbers with a margin.
use quod_expr::{sym, Expr};
use quod_kernel::session;
use quod_num::Rat;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % n
    }
    fn pick<'a>(&mut self, v: &[&'a str]) -> &'a str {
        v[self.below(v.len() as u64) as usize]
    }
}
#[derive(Clone, Debug)]
enum V {
    Exact(Rat),
    About(f64),
    /// Certainly not a real number.
    Complex,
    /// No value, or not known here.
    Nothing,
}
use V::*;
const NAMES: [&str; 5] = ["x", "y", "z", "m", "n"];
fn float(v: &V) -> Option<f64> {
    match v {
        Exact(r) => Some(r.to_f64()),
        About(x) => Some(*x),
        _ => None,
    }
}
fn number(e: &Expr, at: &[Rat]) -> V {
    if let Some(r) = e.as_rat() {
        return Exact(r);
    }
    if let Some(s) = e.as_sym() {
        return match NAMES.iter().position(|n| *n == s.name()) {
            Some(k) => Exact(at[k].clone()),
            None if e.is(sym::PI) => About(std::f64::consts::PI),
            None if e.is(sym::E) => About(std::f64::consts::E),
            None => Nothing,
        };
    }
    let v: Vec<V> = e.args().iter().map(|a| number(a, at)).collect();
    if v.iter().any(|v| matches!(v, Nothing)) {
        return Nothing;
    }
    let h = e.head_sym().map_or("", |h| h.name());
    if v.iter().any(|v| matches!(v, Complex)) {
        // A sum with one part that is not real is not real, and of the rest nothing is said.
        return if h == "Plus" && v.iter().filter(|v| matches!(v, Complex)).count() == 1 { Complex } else { Nothing };
    }
    let about = |f: &dyn Fn(&[f64]) -> f64| {
        let x: Vec<f64> = v.iter().filter_map(float).collect();
        let y = f(&x);
        if y.is_finite() { About(y) } else { Nothing }
    };
    let exact: Option<Vec<Rat>> = v.iter().map(|v| if let Exact(r) = v { Some(r.clone()) } else { None }).collect();
    match (h, exact) {
        ("Plus", Some(r)) => Exact(r.into_iter().fold(Rat::zero(), |a, b| a + b)),
        ("Times", Some(r)) => Exact(r.into_iter().fold(Rat::from(1), |a, b| a * b)),
        ("Plus", _) => about(&|x| x.iter().sum()),
        ("Times", _) => {
            if v.iter().any(|v| matches!(v, Exact(r) if r.is_zero())) { Exact(Rat::zero()) } else { about(&|x| x.iter().product()) }
        }
        ("Power", Some(r)) => {
            let (b, x) = (&r[0], &r[1]);
            if b.is_zero() && (x.is_zero() || x.is_neg()) {
                return Nothing;
            }
            if let Some(n) = x.num().to_i64().filter(|n| x.is_int() && n.abs() < 40) {
                return Exact(b.pow(n));
            }
            if x.is_int() {
                return Nothing;
            }
            if b.is_zero() {
                return Exact(Rat::zero());
            }
            if b.is_neg() {
                return Complex;
            }
            // Perfect squares stay exact.
            let y = b.to_f64().powf(x.to_f64());
            let near = Rat::frac((y * 60.0).round() as i64, 60);
            if *x == Rat::frac(1, 2) && &near * &near == *b { Exact(near) } else { about(&|x| x[0].powf(x[1])) }
        }
        ("Power", _) => match (&v[0], &v[1]) {
            (b, _) if float(b).unwrap().abs() < 1e-9 => Nothing,
            (b, Exact(n)) if n.is_int() || float(b).unwrap() > 0.0 => about(&|x| x[0].powf(x[1])),
            (b, _) if float(b).unwrap() > 0.0 => about(&|x| x[0].powf(x[1])),
            (_, Exact(_)) => Complex,
            _ => Nothing,
        },
        ("Abs", Some(r)) => Exact(r[0].abs()),
        ("Max", Some(r)) => Exact(r.into_iter().reduce(|a, b| if a > b { a } else { b }).unwrap()),
        ("Min", Some(r)) => Exact(r.into_iter().reduce(|a, b| if a < b { a } else { b }).unwrap()),
        ("Floor", Some(r)) => Exact(r[0].floor().into()),
        ("Ceiling", Some(r)) => Exact((-(-&r[0]).floor()).into()),
        ("Mod", Some(r)) if !r[1].is_zero() => Exact(&r[0] - &(&r[1] * &Rat::from((&r[0] / &r[1]).floor()))),
        ("Sign", Some(r)) => Exact(Rat::from(if r[0].is_zero() { 0 } else if r[0].is_neg() { -1 } else { 1 })),
        ("Abs", _) => about(&|x| x[0].abs()),
        ("Max", _) => about(&|x| x.iter().copied().fold(f64::MIN, f64::max)),
        ("Min", _) => about(&|x| x.iter().copied().fold(f64::MAX, f64::min)),
        ("Sin", _) => about(&|x| x[0].sin()),
        ("Cos", _) => about(&|x| x[0].cos()),
        ("ArcTan", _) => about(&|x| x[0].atan()),
        ("Tanh", _) => about(&|x| x[0].tanh()),
        ("Cosh", _) => about(&|x| x[0].cosh()),
        ("Log", _) => match float(&v[0]).unwrap() {
            x if x > 1e-9 => about(&|x| x[0].ln()),
            x if x < -1e-9 => Complex,
            _ => Nothing,
        },
        _ => Nothing,
    }
}
/// The truth of a statement at a point, where it is clear. `Err` if it has none, because something in it is not real.
fn holds(p: &Expr, at: &[Rat]) -> Result<Option<bool>, ()> {
    let h = p.head_sym().map_or("", |h| h.name());
    let a = p.args();
    Ok(match h {
        _ if p.is(sym::TRUE) => Some(true),
        _ if p.is(sym::FALSE) => Some(false),
        "Not" => holds(&a[0], at)?.map(|b| !b),
        "And" | "Or" => {
            let end = h == "Or";
            let mut open = false;
            for x in a {
                match holds(x, at) {
                    Ok(Some(b)) if b == end => return Ok(Some(end)),
                    Ok(Some(_)) => {}
                    _ => open = true,
                }
            }
            if open { None } else { Some(!end) }
        }
        "Element" => {
            let v = number(&a[0], at);
            let d = a[1].as_sym().unwrap().name();
            match (v, d) {
                (Nothing, _) => None,
                (Complex, _) => Some(false),
                (_, "Reals" | "Complexes") => Some(true),
                (Exact(r), "Integers") => Some(r.is_int()),
                (Exact(_), "Rationals") => Some(true),
                (Exact(r), "Primes") if !r.is_neg() => Some(r.is_int() && matches!(r.num().to_i64(), Some(2 | 3 | 5 | 7 | 11 | 13 | 17 | 19 | 23 | 29 | 31 | 37)) && r < Rat::from(41)).filter(|b| *b || r < Rat::from(41)),
                (About(x), "Integers" | "Primes") if (x - x.round()).abs() > 1e-6 => Some(false),
                _ => None,
            }
        }
        _ => {
            for w in a.windows(2) {
                let (x, y) = (number(&w[0], at), number(&w[1], at));
                let equality = matches!(h, "Equal" | "Unequal");
                let ord = match (&x, &y) {
                    (Nothing, _) | (_, Nothing) => return Ok(None),
                    (Complex, Complex) => return Ok(None),
                    (Complex, _) | (_, Complex) => {
                        if !equality {
                            return Err(());
                        }
                        // Not real, so not equal to what is.
                        if h == "Equal" { return Ok(Some(false)) } else { continue }
                    }
                    (Exact(x), Exact(y)) => x.cmp(y),
                    _ => {
                        let (x, y) = (float(&x).unwrap(), float(&y).unwrap());
                        if (x - y).abs() <= 1e-7 * (1.0 + x.abs() + y.abs()) {
                            return Ok(None);
                        }
                        x.partial_cmp(&y).unwrap()
                    }
                };
                let ok = match h {
                    "Less" => ord.is_lt(),
                    "LessEqual" => ord.is_le(),
                    "Greater" => ord.is_gt(),
                    "GreaterEqual" => ord.is_ge(),
                    "Equal" => ord.is_eq(),
                    "Unequal" => ord.is_ne(),
                    o => panic!("{o}"),
                };
                if !ok {
                    return Ok(Some(false));
                }
            }
            Some(true)
        }
    })
}
fn term(r: &mut Rng, d: u32) -> String {
    if d == 0 || r.below(5) == 0 {
        return r.pick(&["x", "y", "x", "y", "z", "n", "m", "1", "2", "3", "(-1)", "(1/2)", "Pi"]).into();
    }
    let a = term(r, d - 1);
    match r.below(16) {
        0..=2 => format!("({a}+{})", term(r, d - 1)),
        3 => format!("({a}-{})", term(r, d - 1)),
        4..=6 => format!("({a}*{})", term(r, d - 1)),
        7 => format!("({a}/{})", term(r, d - 1)),
        8 | 9 => format!("{a}^{}", r.pick(&["2", "2", "3", "(-1)", "4", "(1/2)", "n"])),
        10 => format!("{}{a}]", r.pick(&["Abs[", "E^Plus["])),
        11 => format!("{}[{a},{}]", r.pick(&["Max", "Min"]), term(r, d - 1)),
        12 => format!("{}[{a}]", r.pick(&["Floor", "Ceiling", "Sign"])),
        13 => format!("Mod[{a},{}]", r.pick(&["2", "3", "4"])),
        _ => format!("{}[{a}]", r.pick(&["Sin", "Cos", "Log", "ArcTan", "Tanh", "Cosh"])),
    }
}
const ORDER: [&str; 6] = ["<", "<=", ">", ">=", "==", "!="];
fn given(r: &mut Rng) -> String {
    let (x, y) = (r.pick(&["x", "y", "z", "n", "m"]), r.pick(&["x", "y", "z", "n"]));
    let k = r.pick(&["0", "0", "0", "1", "-1", "2", "1/2", "3"]);
    match r.below(14) {
        0..=4 => format!("{x}{}{k}", r.pick(&["<", "<=", ">", ">=", ">", "!="])),
        5 => format!("0<{x}<{}", r.pick(&["1", "2", "Pi"])),
        6 => format!("{x}{}{y}", r.pick(&["<", "<=", ">"])),
        7 => format!("{x}+{y}{}{k}", r.pick(&["<", ">=", ">"])),
        8 => format!("Abs[{x}]{}2", r.pick(&["<", "<="])),
        9 => format!("{x}*{y}{}0", r.pick(&["<", ">"])),
        10 => format!("{x}^2{}{}", r.pick(&["<", ">"]), r.pick(&["1", "4"])),
        11 => format!("(Element[n,Integers]&&n{}{k})", r.pick(&[">", ">=", "<"])),
        12 => r.pick(&["Element[n,Integers]", "Element[m,Integers]&&Element[n,Integers]", "Element[n/2,Integers]", "Mod[n,2]==1", "Element[(m-1)/3,Integers]", "Element[n,Primes]"]).into(),
        _ => format!("({x}>{k}||{y}>1)"),
    }
}
fn question(r: &mut Rng) -> String {
    let a = term(r, 2);
    match r.below(12) {
        0 | 1 => format!("Element[{a},{}]", r.pick(&["Integers", "Reals", "Rationals", "Integers", "Primes"])),
        2 => format!("{a}{}{}&&{}{}{}", r.pick(&ORDER), term(r, 1), term(r, 1), r.pick(&ORDER), term(r, 1)),
        3 => format!("Not[{a}{}{}]", r.pick(&ORDER), term(r, 1)),
        4 => format!("{a}{}{}||{}>0", r.pick(&ORDER), term(r, 1), term(r, 1)),
        5..=8 => format!("{a}{}{}", r.pick(&ORDER), r.pick(&["0", "0", "0", "1", "-1", "2"])),
        _ => format!("{a}{}{}", r.pick(&ORDER), term(r, 1)),
    }
}
fn point(r: &mut Rng) -> Vec<Rat> {
    (0..5)
        .map(|k| {
            let most = [40, 7, 7][r.below(3) as usize];
            let n = r.below(most) as i64;
            let n = if r.below(5) < 2 { -n } else { n };
            // The last two are whole more often, as their names suggest.
            if r.below([2, 6][(k > 2) as usize]) == 0 { Rat::frac(n, 1 + r.below(6) as i64) } else { Rat::from(n) }
        })
        .collect()
}
fn ask(seed: u64, questions: u32) {
    let mut r = Rng(seed);
    let (mut asked, mut yes, mut no, mut points) = (0, 0, 0, 0u64);
    let mut bad = vec![];
    while asked < questions {
        let p = (0..r.below(4)).map(|_| given(&mut r)).collect::<Vec<_>>().join("&&");
        let q = question(&mut r);
        let text = if p.is_empty() { q.clone() } else { format!("Assuming[{p},{q}]") };
        let parsed = quod_expr::parse(&q).unwrap();
        let rec = session().answer(&quod_expr::parse(&text).unwrap(), quod_num::work::Limits { units: Some(20_000_000), ..Default::default() });
        // Assumptions that contradict each other are refused.
        let Ok(v) = rec.value() else { continue };
        asked += 1;
        if !(v.is(sym::TRUE) || v.is(sym::FALSE)) {
            continue;
        }
        let v = v.is(sym::TRUE);
        if v { yes += 1 } else { no += 1 }
        let conds: Vec<Expr> = rec.conditions().iter().map(|c| c.pred.clone()).collect();
        let mut found = 0;
        for _ in 0..1500 {
            let at = point(&mut r);
            if !conds.iter().all(|c| holds(c, &at) == Ok(Some(true))) {
                continue;
            }
            found += 1;
            points += 1;
            match holds(&parsed, &at) {
                Ok(None) => {}
                Ok(Some(b)) if b == v => {}
                other => {
                    bad.push(format!("{text}\n   says {v}, given {conds:?}\n   but at {at:?} it is {other:?}"));
                    break;
                }
            }
            if found == 50 {
                break;
            }
        }
    }
    println!("{asked} questions: {yes} True, {no} False; {points} points");
    assert!(bad.is_empty(), "{} wrong\n{}", bad.len(), bad[..bad.len().min(12)].join("\n"));
    assert!(yes + no > asked / 5);
}
// 20,000 questions, in four parts that run side by side.
#[test]
fn first() {
    ask(0x9E37_79B9_7F4A_7C15, 5000);
}
#[test]
fn second() {
    ask(0xD1B5_4A32_D192_ED03, 5000);
}
#[test]
fn third() {
    ask(0xA076_1D64_78BD_642F, 5000);
}
#[test]
fn fourth() {
    ask(0xE703_7ED1_A0B4_28DB, 5000);
}
/// More of the same, for `cargo test --release -- --ignored`.
#[test]
#[ignore]
fn many_more() {
    for k in 1..=40u64 {
        ask(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(2 * k + 1), 5000);
    }
}
