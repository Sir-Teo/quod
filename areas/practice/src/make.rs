//! The exercises. Every one is made backwards, from an answer that comes out well, so no engine has to solve it.
//!
//! FROZEN: the same topic, level, seed and number give the same exercise for ever, because sheets are printed and links are kept.
//! A better exercise is a new topic or a new edition, never another line here; `tests::never_changes` stands guard.
use crate::judge::poly_text;
use quod_area::Random;
use quod_num::{Int, Rat};

/// What makes a typed answer right, and in which form it is finished.
#[derive(Clone, Debug, PartialEq)]
pub enum Want {
    Number(Rat, Form),
    /// Numbers in this order: the parts of a share, a quotient with its remainder.
    InOrder(Vec<Rat>),
    /// `3:4`, in lowest terms.
    Ratio(Vec<Rat>),
    /// All solutions, in any order.
    Roots(Vec<Rat>),
    /// The values of x and y.
    Point(Rat, Rat),
    /// The same as the answer, written like that.
    Same(Shape),
    /// An antiderivative: the same up to a constant.
    UpToConstant,
    /// `x < 3`: the letter lies on this side of the number, with the number itself or without.
    Side { below: bool, with: bool, end: Rat },
    /// A product of prime numbers.
    Primes(u64),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Any,
    Lowest,
    Decimal,
    Percent,
    Standard,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Any,
    Expanded,
    Factored,
    /// `(x + p)^2 + q`
    Square,
    /// One power of one base.
    OnePower,
    /// As few and as small roots as possible, none below a line.
    Root,
}
/// `rule` makes `to` of `from`.
pub struct Step {
    pub rule: &'static str,
    pub from: String,
    pub to: String,
}
pub struct Exercise {
    /// What to do, in words, and on what.
    pub task: String,
    pub on: String,
    pub answer: String,
    pub want: Want,
    pub steps: Vec<Step>,
}
/// Name, other words for it, and what makes it.
pub struct Topic {
    pub name: &'static str,
    pub also: &'static str,
    make: fn(&mut Dice, usize) -> Exercise,
}
pub const LEVELS: [&str; 3] = ["easy", "medium", "hard"];

pub struct Dice(Random);
impl Dice {
    /// From `a` to `b`, both of them included.
    fn of(&mut self, a: i64, b: i64) -> i64 {
        a + self.0.below((b - a + 1) as u64) as i64
    }
    fn one<T: Copy>(&mut self, v: &[T]) -> T {
        v[self.0.below(v.len() as u64) as usize]
    }
    /// Not 0, with either sign.
    fn signed(&mut self, most: i64) -> i64 {
        let n = self.of(1, most);
        if self.0.below(2) == 0 { n } else { -n }
    }
    /// Throw until it fits. Every use has many that do.
    fn until<T>(&mut self, mut make: impl FnMut(&mut Dice) -> T, fits: impl Fn(&T) -> bool) -> T {
        loop {
            let v = make(self);
            if fits(&v) {
                return v;
            }
        }
    }
}

/// The first `count` exercises of a series, all different as long as there are any.
pub fn series(topic: &Topic, level: usize, seed: u64, count: usize) -> Vec<Exercise> {
    let mut dice = Dice(Random::new(seed, &format!("{} {}", topic.name, LEVELS[level])));
    let mut seen = std::collections::HashSet::new();
    let mut out: Vec<Exercise> = vec![];
    let mut again = 0;
    while out.len() < count {
        let e = (topic.make)(&mut dice, level);
        // A small topic runs out of them, and then they come again
        if seen.insert(format!("{} {}", e.task, e.on)) || again > 300 {
            out.push(e);
            again = 0;
        } else {
            again += 1;
        }
    }
    out
}

// ---------- writing ----------
fn ex(task: impl Into<String>, on: impl Into<String>, answer: impl Into<String>, want: Want) -> Exercise {
    Exercise { task: task.into(), on: on.into(), answer: answer.into(), want, steps: vec![] }
}
impl Exercise {
    fn by(mut self, rule: &'static str, from: impl Into<String>, to: impl Into<String>) -> Exercise {
        self.steps.push(Step { rule, from: from.into(), to: to.into() });
        self
    }
    fn by_if(self, yes: bool, rule: &'static str, from: impl Into<String>, to: impl Into<String>) -> Exercise {
        if yes { self.by(rule, from, to) } else { self }
    }
}
fn int(n: i64) -> Rat {
    Rat::from(n)
}
fn whole(task: &str, on: String, n: i64) -> Exercise {
    ex(task, on, n.to_string(), Want::Number(int(n), Form::Any))
}
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}
/// `-3` behind another sign needs brackets.
fn held(n: i64) -> String {
    if n < 0 { format!("({n})") } else { n.to_string() }
}
/// A number of hundredths and the like: `decimal(125, 2)` is 1.25.
fn decimal(n: i64, places: u32) -> String {
    let p = 10i64.pow(places);
    let sign = if n < 0 { "-" } else { "" };
    let (a, b) = (n.abs() / p, n.abs() % p);
    let t = format!("{sign}{a}.{b:0w$}", w = places as usize);
    if places == 0 { format!("{sign}{a}") } else { t.trim_end_matches('0').trim_end_matches('.').to_string() }
}
fn quad(a: i64, b: i64, c: i64) -> String {
    poly_text(&[(a, "x^2"), (b, "x"), (c, "")])
}
fn line(a: i64, b: i64) -> String {
    poly_text(&[(a, "x"), (b, "")])
}
/// `(x - 3)`; a root of 0 gives `x`.
fn root(r: i64) -> String {
    if r == 0 { "x".into() } else { format!("({})", line(1, -r)) }
}
fn mixed(r: &Rat) -> String {
    let (w, rest) = (r.floor(), r - &Rat::from(r.floor()));
    if rest.is_zero() || w.is_zero() { r.to_string() } else { format!("{w} {rest}") }
}
fn frac(a: i64, b: i64) -> String {
    format!("{a}/{b}")
}

// ---------- numbers ----------
fn times_tables(d: &mut Dice, l: usize) -> Exercise {
    let (a, b) = match l {
        0 => (d.one(&[2, 3, 4, 5, 10]), d.of(2, 10)),
        1 => (d.of(3, 12), d.of(3, 12)),
        _ => (d.of(11, 25), d.of(3, 12)),
    };
    let e = whole("", format!("{a} × {b}"), a * b);
    let (big, small) = (a.max(b), a.min(b));
    let near = if big > 10 { 10 } else { 5 };
    if big <= 5 || big == 10 {
        e.by("CountInSteps", format!("{a} × {b}"), (a * b).to_string())
    } else {
        e.by("MultiplyInParts", format!("{big} × {small}"), format!("{near} × {small} + {} × {small}", big - near)).by("PlusLast", format!("{} + {}", near * small, (big - near) * small), (a * b).to_string())
    }
}
/// One table alone: up to ten times, up to twelve times, and backwards.
fn one_table<const N: i64>(d: &mut Dice, l: usize) -> Exercise {
    let b = d.of(if l == 0 { 1 } else { 2 }, if l == 0 { 10 } else { 12 });
    let p = N * b;
    if l == 2 { return whole("", format!("{p} ÷ {N}"), b).by("AskBackwards", format!("{p} ÷ {N}"), b.to_string()) }
    let on = if d.of(0, 1) == 0 { format!("{b} × {N}") } else { format!("{N} × {b}") };
    whole("", on.clone(), p).by("CountInSteps", on, p.to_string())
}
fn adding(d: &mut Dice, l: usize) -> Exercise {
    let (lo, hi) = [(5, 60), (100, 900), (1000, 9000)][l];
    let (a, b) = (d.of(lo, hi), d.of(lo, hi));
    let p = [10, 100, 1000][l];
    whole("", format!("{a} + {b}"), a + b)
        .by("AddByPlace", format!("{a} + {b}"), format!("{} + {}", a / p * p + b / p * p, a % p + b % p))
        .by("PlusLast", format!("{} + {}", a / p * p + b / p * p, a % p + b % p), (a + b).to_string())
}
fn subtracting(d: &mut Dice, l: usize) -> Exercise {
    let (lo, hi) = [(4, 40), (100, 600), (1000, 6000)][l];
    let b = d.of(lo, hi);
    let a = b + d.of(lo, hi / 2 + lo);
    let p = [10, 100, 1000][l];
    let (big, small) = (b / p * p, b % p);
    let e = whole("", format!("{a} - {b}"), a - b);
    if big == 0 || small == 0 {
        return e.by("CountUp", format!("{a} - {b}"), (a - b).to_string());
    }
    e.by("TakeAwayInParts", format!("{a} - {b}"), format!("{a} - {big} - {small}")).by("PlusLast", format!("{} - {small}", a - big), (a - b).to_string())
}
fn multiplying(d: &mut Dice, l: usize) -> Exercise {
    let (a, b) = [(d.of(12, 99), d.of(3, 9)), (d.of(12, 99), d.of(12, 99)), (d.of(112, 989), d.of(12, 99))][l];
    let p = if l == 0 { a } else { b };
    let q = if l == 0 { b } else { a };
    let (tens, ones) = (p / 10 * 10, p % 10);
    let e = whole("", format!("{a} × {b}"), a * b);
    if ones == 0 {
        return e.by("TenTimes", format!("{q} × {}", p / 10), (q * p / 10).to_string()).by("TimesNext", format!("{} × 10", q * p / 10), (a * b).to_string());
    }
    e.by("MultiplyInParts", format!("{q} × {p}"), format!("{q} × {tens} + {q} × {ones}")).by("PlusLast", format!("{} + {}", q * tens, q * ones), (a * b).to_string())
}
fn dividing(d: &mut Dice, l: usize) -> Exercise {
    if l == 2 {
        let (b, q) = (d.of(3, 12), d.of(12, 90));
        let r = d.of(1, b - 1);
        let a = b * q + r;
        return ex("Divide, and give the remainder:", format!("{a} ÷ {b}"), format!("{q} remainder {r}"), Want::InOrder(vec![int(q), int(r)]))
            .by("LargestMultiple", format!("{b} × {q}"), (b * q).to_string())
            .by("WhatIsLeft", format!("{a} - {}", b * q), r.to_string());
    }
    let (b, q) = if l == 0 { (d.of(2, 10), d.of(2, 10)) } else { (d.of(3, 9), d.of(12, 99)) };
    let e = whole("", format!("{} ÷ {b}", b * q), q);
    if l == 0 || q % 10 == 0 {
        return e.by("AskBackwards", format!("{b} × ? = {}", b * q), q.to_string());
    }
    let t = q / 10 * 10;
    e.by("DivideInParts", format!("{} ÷ {b}", b * q), format!("{} ÷ {b} + {} ÷ {b}", b * t, b * (q - t))).by("PlusLast", format!("{t} + {}", q - t), q.to_string())
}
fn negative(d: &mut Dice, l: usize) -> Exercise {
    // Something lies below 0 in every one
    let (a, b) = d.until(|d| (d.signed([9, 20, 12][l]), d.signed([9, 20, 12][l])), |(a, b)| l < 2 || *a < 0 || *b < 0);
    match (l, d.of(0, 2)) {
        (2, 0) => {
            let c = d.signed(9);
            whole("", format!("{a} × {} + {}", held(b), held(c)), a * b + c)
                .by("SignOfProduct", format!("{a} × {}", held(b)), (a * b).to_string())
                .by("SignsMeet", format!("{} + {}", a * b, held(c)), (a * b + c).to_string())
        }
        (2, 1) => {
            let b = if b.abs() == 1 { 7 } else { b };
            whole("", format!("{} ÷ {}", a * b, held(b)), a).by("SignOfProduct", format!("{} ÷ {}", a * b, held(b)), a.to_string())
        }
        (2, _) => {
            let c = d.signed(15);
            whole("", format!("{a} - {} - {}", held(b), held(c)), a - b - c).by("SignsMeet", format!("{a} - {}", held(b)), (a - b).to_string()).by("SignsMeet", format!("{} - {}", a - b, held(c)), (a - b - c).to_string())
        }
        (1, 0) if a < 0 || b < 0 => whole("", format!("{a} × {}", held(b)), a * b).by("SignOfProduct", format!("{a} × {}", held(b)), (a * b).to_string()),
        (_, 0 | 1) => {
            // At least one of the two is below 0
            let a = if a > 0 && b > 0 { -a } else { a };
            whole("", format!("{a} + {}", held(b)), a + b).by("SignsMeet", format!("{a} + {}", held(b)), (a + b).to_string())
        }
        _ => {
            let b = if a > 0 && b > 0 { a + b } else { b };
            whole("", format!("{a} - {}", held(b)), a - b).by("SignsMeet", format!("{a} - {}", held(b)), (a - b).to_string())
        }
    }
}
fn order(d: &mut Dice, l: usize) -> Exercise {
    let (a, b, c) = (d.of(2, 9), d.of(2, 9), d.of(2, 9));
    match (l, d.of(0, 2)) {
        (0, 0) => whole("", format!("{a} + {b} × {c}"), a + b * c).by("TimesNext", format!("{b} × {c}"), (b * c).to_string()).by("PlusLast", format!("{a} + {}", b * c), (a + b * c).to_string()),
        (0, 1) => whole("", format!("{} - {b} × {c}", b * c + a), a).by("TimesNext", format!("{b} × {c}"), (b * c).to_string()).by("PlusLast", format!("{} - {}", b * c + a, b * c), a.to_string()),
        (0, _) => whole("", format!("{a} + {} ÷ {c}", b * c), a + b).by("TimesNext", format!("{} ÷ {c}", b * c), b.to_string()).by("PlusLast", format!("{a} + {b}"), (a + b).to_string()),
        (1, 0) => whole("", format!("({a} + {b}) × {c}"), (a + b) * c).by("BracketsFirst", format!("{a} + {b}"), (a + b).to_string()).by("TimesNext", format!("{} × {c}", a + b), ((a + b) * c).to_string()),
        (1, 1) => whole("", format!("{a} + {b} × {c}^2"), a + b * c * c).by("PowerFirst", format!("{c}^2"), (c * c).to_string()).by("TimesNext", format!("{b} × {}", c * c), (b * c * c).to_string()).by("PlusLast", format!("{a} + {}", b * c * c), (a + b * c * c).to_string()),
        (1, _) => whole("", format!("{} ÷ ({a} + {b})", (a + b) * c), c).by("BracketsFirst", format!("{a} + {b}"), (a + b).to_string()).by("TimesNext", format!("{} ÷ {}", (a + b) * c, a + b), c.to_string()),
        (_, 0) => {
            let e = d.of(2, 9);
            whole("", format!("{e} × ({a} + {b})^2 - {c}"), e * (a + b).pow(2) - c)
                .by("BracketsFirst", format!("{a} + {b}"), (a + b).to_string())
                .by("PowerFirst", format!("{}^2", a + b), (a + b).pow(2).to_string())
                .by("TimesNext", format!("{e} × {}", (a + b).pow(2)), (e * (a + b).pow(2)).to_string())
                .by("PlusLast", format!("{} - {c}", e * (a + b).pow(2)), (e * (a + b).pow(2) - c).to_string())
        }
        (_, 1) => {
            // From the left to the right: 48 ÷ 6 × 2 is 16
            whole("", format!("{} ÷ {b} × {c}", a * b), a * c).by("LeftToRight", format!("{} ÷ {b}", a * b), a.to_string()).by("TimesNext", format!("{a} × {c}"), (a * c).to_string())
        }
        _ => {
            let e = d.of(2, 9);
            let v = a * b - c + e;
            whole("", format!("{a} × {b} - ({c} - {e})"), v)
                .by("BracketsFirst", format!("{c} - {e}"), (c - e).to_string())
                .by("TimesNext", format!("{a} × {b}"), (a * b).to_string())
                .by("PlusLast", format!("{} - {}", a * b, held(c - e)), v.to_string())
        }
    }
}
fn rounding(d: &mut Dice, l: usize) -> Exercise {
    // One digit more than is asked for never is a 5 with nothing behind it, for that is rounded in two ways
    let (n, places, to, name): (i64, u32, i64, &str) = match (l, d.of(0, 2)) {
        (0, 0) => (d.of(11, 999), 0, 10, "the nearest ten"),
        (0, 1) => (d.of(101, 9999), 0, 100, "the nearest hundred"),
        (0, _) => (d.of(11, 999), 1, 10, "the nearest whole number"),
        (1, 0) => (d.of(101, 9999), 2, 10, "1 decimal place"),
        (1, 1) => (d.of(1001, 99999), 3, 10, "2 decimal places"),
        (1, _) => (d.of(1001, 99999), 0, 1000, "the nearest thousand"),
        (_, k) => {
            let digits = d.of(1, 3);
            // So many figures stand before the cut, and at least one behind it
            let more = d.of(1, 2);
            let n = d.of(10i64.pow((digits + more - 1) as u32), 10i64.pow((digits + more) as u32) - 1);
            (n, if k == 0 { 0 } else { d.of(1, 4) as u32 }, 10i64.pow(more as u32), ["1 significant figure", "2 significant figures", "3 significant figures"][digits as usize - 1])
        }
    };
    let n = if n % to == to / 2 { n + 1 } else { n };
    let n = if n % to == 0 { n + to / 10 } else { n };
    let up = n % to > to / 2;
    let r = n / to * to + if up { to } else { 0 };
    ex(format!("Round to {name}:"), decimal(n, places), decimal(r, places), Want::Number(Rat::new(Int::from(r), Int::from(10i64.pow(places))), Form::Any))
        .by("NextDigitDecides", decimal(n, places), decimal(r, places))
}
fn decimals(d: &mut Dice, l: usize) -> Exercise {
    match (l, d.of(0, 2)) {
        (0, 0) | (1, 0) => {
            let p = 1 + l as u32;
            let (a, b) = (d.of(11, 99 * 10i64.pow(l as u32)), d.of(11, 99 * 10i64.pow(l as u32)));
            let r = decimal(a + b, p);
            ex("", format!("{} + {}", decimal(a, p), decimal(b, p)), &r, Want::Number(Rat::frac(a + b, 10i64.pow(p)), Form::Any)).by("LineUpPoints", format!("{} + {}", decimal(a, p), decimal(b, p)), r)
        }
        (0, 1) | (1, 1) => {
            let p = 1 + l as u32;
            let b = d.of(11, 60 * 10i64.pow(l as u32));
            let a = b + d.of(3, 60 * 10i64.pow(l as u32));
            let r = decimal(a - b, p);
            ex("", format!("{} - {}", decimal(a, p), decimal(b, p)), &r, Want::Number(Rat::frac(a - b, 10i64.pow(p)), Form::Any)).by("LineUpPoints", format!("{} - {}", decimal(a, p), decimal(b, p)), r)
        }
        (0, _) | (2, 0) | (1, _) => {
            let (a, p) = if l == 0 { (d.of(2, 99), 1) } else { (d.of(11, 99), 1 + d.of(0, 1) as u32) };
            let (b, q) = if l == 0 { (d.of(2, 9), 0) } else { (d.of(2, 9 + 40 * (l as i64 - 1)), 1) };
            let r = decimal(a * b, p + q);
            ex("", format!("{} × {}", decimal(a, p), decimal(b, q)), &r, Want::Number(Rat::frac(a * b, 10i64.pow(p + q)), Form::Any)).by("WithoutPoints", format!("{a} × {b}"), (a * b).to_string()).by("PutPointBack", (a * b).to_string(), r)
        }
        _ => {
            let (b, q) = (d.of(2, 9), d.of(11, 99));
            // b tenths into b q hundredths go q/10 times
            let (top, below) = (decimal(b * q, 2), decimal(b, 1));
            ex("", format!("{top} ÷ {below}"), decimal(q, 1), Want::Number(Rat::frac(q, 10), Form::Any))
                .by("WholeDivisor", format!("{top} ÷ {below}"), format!("{} ÷ {b}", decimal(b * q, 1)))
                .by("DivideOut", format!("{} ÷ {b}", decimal(b * q, 1)), decimal(q, 1))
        }
    }
}

// ---------- fractions ----------
fn lowest(d: &mut Dice, most: i64) -> (i64, i64) {
    d.until(|d| { let b = d.of(2, most); (d.of(1, b - 1), b) }, |(a, b)| gcd(*a, *b) == 1)
}
fn simplify_fractions(d: &mut Dice, l: usize) -> Exercise {
    let (a, b) = lowest(d, [6, 12, 20][l]);
    let k = match l { 0 => d.of(2, 5), 1 => d.of(3, 12), _ => d.one(&[6, 8, 9, 12, 14, 15, 18, 21, 24, 26, 34]) };
    ex("Write in lowest terms:", frac(a * k, b * k), frac(a, b), Want::Number(Rat::frac(a, b), Form::Lowest))
        .by("LargestSharedDivisor", format!("gcd({}, {})", a * k, b * k), k.to_string())
        .by("CancelFraction", frac(a * k, b * k), frac(a, b))
}
fn add_fractions(d: &mut Dice, l: usize) -> Exercise {
    let minus = d.of(0, 1) == 1;
    let sign = if minus { '-' } else { '+' };
    let ((a, b), (c, e)) = match l {
        // The same denominator, which stays in lowest terms as typed
        0 => d.until(|d| { let b = d.of(3, 12); ((d.of(1, b - 1), b), (d.of(1, b - 1), b)) }, |((a, b), (c, _))| a != c && gcd(*a, *b) == 1 && gcd(*c, *b) == 1),
        1 => d.until(|d| (lowest(d, 10), lowest(d, 10)), |(p, q)| p.1 != q.1),
        _ => d.until(|d| (lowest(d, 8), lowest(d, 8)), |(p, q)| p.1 != q.1),
    };
    let (x, y) = (Rat::frac(a, b), Rat::frac(c, e));
    let (x, y, a, c) = if l == 2 {
        let (u, v) = (d.of(1, 5), d.of(1, 5));
        (&x + &int(u), &y + &int(v), a + u * b, c + v * e)
    } else { (x, y, a, c) };
    // The larger one first, so that nothing lies below 0
    let (x, y, a, b, c, e) = if minus && x < y { (y, x, c, e, a, b) } else { (x, y, a, b, c, e) };
    let r = if minus { &x - &y } else { &x + &y };
    let on = format!("{} {sign} {}", if l == 2 { mixed(&x) } else { x.to_string() }, if l == 2 { mixed(&y) } else { y.to_string() });
    let m = b / gcd(b, e) * e;
    let (p, q) = (a * (m / b), c * (m / e));
    let n = if minus { p - q } else { p + q };
    let top = frac(n, m);
    ex("", &on, r.to_string(), Want::Number(r.clone(), Form::Lowest))
        .by_if(l == 2, "MixedToTopHeavy", &on, format!("{} {sign} {}", frac(a, b), frac(c, e)))
        .by_if(b != e, "CommonDenominator", format!("{} {sign} {}", frac(a, b), frac(c, e)), format!("{} {sign} {}", frac(p, m), frac(q, m)))
        .by("AddNumerators", format!("{} {sign} {}", frac(p, m), frac(q, m)), &top)
        .by_if(top != r.to_string(), "CancelFraction", &top, r.to_string())
}
fn multiply_fractions(d: &mut Dice, l: usize) -> Exercise {
    let ((a, b), (c, e)) = (lowest(d, [6, 10, 7][l]), lowest(d, [6, 10, 7][l]));
    let (a, c) = if l == 2 { (a + d.of(1, 3) * b, c + d.of(1, 3) * e) } else { (a, c) };
    let over = d.of(0, 1) == 1;
    let (x, y) = (Rat::frac(a, b), Rat::frac(c, e));
    let show = |r: &Rat| if l == 2 { mixed(r) } else { r.to_string() };
    let on = format!("{} {} {}", show(&x), if over { '÷' } else { '×' }, show(&y));
    let r = if over { &x / &y } else { &x * &y };
    let (c, e) = if over { (e, c) } else { (c, e) };
    let top = frac(a * c, b * e);
    ex("", &on, r.to_string(), Want::Number(r.clone(), Form::Lowest))
        .by_if(l == 2, "MixedToTopHeavy", &on, format!("{x} {} {y}", if over { '÷' } else { '×' }))
        .by_if(over, "FlipDivisor", format!("{x} ÷ {y}"), format!("{} × {}", frac(a, b), frac(c, e)))
        .by("MultiplyAcross", format!("{} × {}", frac(a, b), frac(c, e)), &top)
        .by_if(top != r.to_string(), "CancelFraction", &top, r.to_string())
}
fn convert(d: &mut Dice, l: usize) -> Exercise {
    let b = match l { 0 => d.one(&[2, 4, 5, 10]), 1 => d.one(&[4, 5, 8, 20, 25, 50]), _ => d.one(&[8, 16, 40, 80, 125]) };
    let a = d.until(|d| d.of(1, b - 1), |a| gcd(*a, b) == 1);
    let r = Rat::frac(a, b);
    let n = a * (10_000 / b);
    let (dec, per) = (decimal(n, 4), decimal(n, 2));
    match d.of(0, 3) {
        0 => ex("Write as a decimal:", frac(a, b), &dec, Want::Number(r, Form::Decimal)).by("DivideOut", format!("{a} ÷ {b}"), dec),
        1 => {
            let places = dec.len() as u32 - 2;
            let p = 10i64.pow(places);
            let top = a * (p / b);
            ex("Write as a fraction in lowest terms:", &dec, frac(a, b), Want::Number(r, Form::Lowest)).by("ReadPlaces", &dec, frac(top, p)).by_if(p != b, "CancelFraction", frac(top, p), frac(a, b))
        }
        2 => ex("Write as a percentage:", frac(a, b), format!("{per}%"), Want::Number(r, Form::Percent)).by("DivideOut", format!("{a} ÷ {b}"), &dec).by("TimesHundred", dec, format!("{per}%")),
        _ => {
            let (p, q) = (n, 1_000_000 / 100);
            ex("Write as a fraction in lowest terms:", format!("{per}%"), frac(a, b), Want::Number(r, Form::Lowest)).by("PercentIsHundredth", format!("{per}%"), format!("{per}/100")).by_if(b != 100, "CancelFraction", if n % 100 == 0 { frac(p / 100, q / 100) } else { frac(p, q) }, frac(a, b))
        }
    }
}
fn percent(d: &mut Dice, l: usize) -> Exercise {
    let p = match l { 0 => d.one(&[10, 20, 25, 50, 75]), 1 => d.of(1, 19) * 5, _ => d.one(&[4, 8, 12, 15, 16, 18, 24, 30, 35, 40, 45, 60]) };
    let part = 100 / gcd(p, 100);
    // So that the part of it is a whole number
    let v = part * d.of(2, [20, 40, 30][l].max(200 / part));
    let of = v * p / 100;
    match (l, d.of(0, 2)) {
        (0, _) | (1, 0) => whole(&format!("What is {p}% of {v}?"), String::new(), of).by("PercentIsHundredth", format!("{p}%"), format!("{p}/100")).by("TimesNext", format!("{p}/100 × {v}"), of.to_string()),
        (1, 1) => ex(format!("What percentage of {v} is {of}?"), "", format!("{p}%"), Want::Number(Rat::frac(p, 100), Form::Percent)).by("PartOfWhole", format!("{of}/{v}"), decimal(p, 2)).by("TimesHundred", decimal(p, 2), format!("{p}%")),
        (1, _) | (2, 0) => {
            let up = d.of(0, 1) == 1;
            let (r, m) = if up { (v + of, 100 + p) } else { (v - of, 100 - p) };
            whole(&format!("{} {v} by {p}%.", if up { "Increase" } else { "Decrease" }), String::new(), r)
                .by("Multiplier", format!("100% {} {p}%", if up { '+' } else { '-' }), decimal(m, 2))
                .by("TimesNext", format!("{v} × {}", decimal(m, 2)), r.to_string())
        }
        (_, 1) => {
            let r = v - of;
            whole(&format!("After a discount of {p}% a coat costs ${r}. What did it cost before, in dollars?"), String::new(), v)
                .by("Multiplier", format!("100% - {p}%"), decimal(100 - p, 2))
                .by("DivideByMultiplier", format!("{r} ÷ {}", decimal(100 - p, 2)), v.to_string())
        }
        _ => {
            let up = d.of(0, 1) == 1;
            let r = if up { v + of } else { v - of };
            ex(format!("A price {} from ${v} to ${r}. By how many percent?", if up { "rises" } else { "falls" }), "", format!("{p}%"), Want::Number(Rat::frac(p, 100), Form::Percent))
                .by("Difference", format!("{} - {}", v.max(r), v.min(r)), of.to_string())
                .by("PartOfWhole", format!("{of}/{v}"), decimal(p, 2))
                .by("TimesHundred", decimal(p, 2), format!("{p}%"))
        }
    }
}
fn ratio(d: &mut Dice, l: usize) -> Exercise {
    let (a, b) = d.until(|d| (d.of(1, 9), d.of(1, 9)), |(a, b)| a != b && gcd(*a, *b) == 1);
    let k = d.of(2, [9, 12, 15][l]);
    match (l, d.of(0, 1)) {
        (0, _) => ex("Write in lowest terms:", format!("{}:{}", a * k, b * k), format!("{a}:{b}"), Want::Ratio(vec![int(a), int(b)])).by("LargestSharedDivisor", format!("gcd({}, {})", a * k, b * k), k.to_string()).by("DivideAllParts", format!("{}:{}", a * k, b * k), format!("{a}:{b}")),
        (1, 0) => ex(format!("Share {} in the ratio {a}:{b}.", (a + b) * k), "", format!("{} and {}", a * k, b * k), Want::InOrder(vec![int(a * k), int(b * k)]))
            .by("OnePartFirst", format!("{} ÷ ({a} + {b})", (a + b) * k), k.to_string())
            .by("TimesNext", format!("{a} × {k}, {b} × {k}"), format!("{}, {}", a * k, b * k)),
        (1, _) => whole(&format!("{} ${}. What {}, in dollars?", if a == 1 { "1 pen costs".into() } else { format!("{a} pens cost") }, a * k, if b == 1 { "does 1 pen cost".into() } else { format!("do {b} pens cost") }), String::new(), b * k)
            .by("OnePartFirst", format!("{} ÷ {a}", a * k), k.to_string())
            .by("TimesNext", format!("{b} × {k}"), (b * k).to_string()),
        (_, 0) => {
            let c = d.of(1, 9);
            let v = [a * k, b * k, c * k];
            ex(format!("Share {} in the ratio {a}:{b}:{c}.", v.iter().sum::<i64>()), "", format!("{}, {} and {}", v[0], v[1], v[2]), Want::InOrder(v.iter().map(|x| int(*x)).collect()))
                .by("OnePartFirst", format!("{} ÷ ({a} + {b} + {c})", v.iter().sum::<i64>()), k.to_string())
                .by("TimesNext", format!("{a} × {k}, {b} × {k}, {c} × {k}"), format!("{}, {}, {}", v[0], v[1], v[2]))
        }
        _ => {
            let (big, small) = (a.max(b), a.min(b));
            whole(&format!("Ann and Ben share some money in the ratio {big}:{small}. Ann gets ${} more than Ben. How many dollars does Ben get?", (big - small) * k), String::new(), small * k)
                .by("OnePartFirst", format!("{} ÷ ({big} - {small})", (big - small) * k), k.to_string())
                .by("TimesNext", format!("{small} × {k}"), (small * k).to_string())
        }
    }
}
fn standard_form(d: &mut Dice, l: usize) -> Exercise {
    let digits = d.until(|d| d.of(11, [99, 999, 99][l]), |n| n % 10 != 0);
    let places = if digits > 99 { 2 } else { 1 };
    let m = decimal(digits, places);
    if l == 2 {
        let (p, q) = (d.of(2, 9), d.of(2, 9));
        let k = d.of(2, 9);
        // The product of the two numbers in front may reach 10, then the point moves once more
        let n = digits * k;
        let (r, e) = if n >= 100 { (decimal(n, 2), p + q + 1) } else { (decimal(n, 1), p + q) };
        let v = &Rat::frac(n, 10) * &int(10).pow(p + q);
        return ex("Work out, and write in standard form:", format!("({m} × 10^{p}) × ({k} × 10^{q})"), format!("{r} × 10^{e}"), Want::Number(v, Form::Standard))
            .by("AddExponents", format!("10^{p} × 10^{q}"), format!("10^{}", p + q))
            .by("TimesNext", format!("{m} × {k}"), decimal(n, 1))
            .by("MoveThePoint", format!("{} × 10^{}", decimal(n, 1), p + q), format!("{r} × 10^{e}"));
    }
    let e = if l == 0 || d.of(0, 1) == 0 { d.of(3, 8) } else { -d.of(1, 6) };
    let v = &Rat::frac(digits, 10i64.pow(places)) * &int(10).pow(e);
    let long = if e > 0 { v.to_string() } else { format!("0.{}{digits}", "0".repeat((-e - 1) as usize)) };
    if d.of(0, 2) > 0 {
        ex("Write in standard form:", &long, format!("{m} × 10^{e}"), Want::Number(v, Form::Standard)).by("MoveThePoint", long, format!("{m} × 10^{e}"))
    } else {
        ex("Write as an ordinary number:", format!("{m} × 10^{e}"), &long, Want::Number(v, Form::Decimal)).by("MoveThePoint", format!("{m} × 10^{e}"), long)
    }
}
fn primes_of(mut n: i64) -> Vec<i64> {
    let (mut v, mut p) = (vec![], 2);
    while n > 1 {
        while n % p == 0 {
            v.push(p);
            n /= p;
        }
        p += 1;
    }
    v
}
/// `2^3 × 5`
fn primes_text(n: i64) -> String {
    let v = primes_of(n);
    let mut out: Vec<String> = vec![];
    let mut k = 0;
    while k < v.len() {
        let m = v[k..].iter().take_while(|p| **p == v[k]).count();
        out.push(if m == 1 { v[k].to_string() } else { format!("{}^{m}", v[k]) });
        k += m;
    }
    out.join(" × ")
}
fn prime_factors(d: &mut Dice, l: usize) -> Exercise {
    let n = d.until(|d| d.of([12, 60, 300][l], [60, 300, 1500][l]), |n| primes_of(*n).len() > 1 && primes_of(*n).last() < Some(&30));
    let mut e = ex("Write as a product of prime numbers:", n.to_string(), primes_text(n), Want::Primes(n as u64));
    let mut rest = n;
    let v = primes_of(n);
    for p in &v[..v.len() - 1] {
        e = e.by("DivideByPrime", format!("{rest} ÷ {p}"), (rest / p).to_string());
        rest /= p;
    }
    e
}
fn gcd_lcm(d: &mut Dice, l: usize) -> Exercise {
    let g = d.of(2, [6, 12, 18][l]);
    let (a, b) = d.until(|d| (d.of(1, [5, 8, 11][l]), d.of(1, [5, 8, 11][l])), |(a, b)| a != b && gcd(*a, *b) == 1);
    let (x, y) = (a * g, b * g);
    if d.of(0, 1) == 0 {
        whole(&format!("What is the greatest common factor of {x} and {y}?"), String::new(), g)
            .by("SplitIntoPrimes", format!("{x}, {y}"), format!("{}, {}", primes_text(x), primes_text(y)))
            .by("SharedPrimes", format!("gcd({x}, {y})"), g.to_string())
    } else {
        whole(&format!("What is the least common multiple of {x} and {y}?"), String::new(), a * b * g)
            .by("SplitIntoPrimes", format!("{x}, {y}"), format!("{}, {}", primes_text(x), primes_text(y)))
            .by("AllPrimes", format!("lcm({x}, {y})"), (a * b * g).to_string())
    }
}

// ---------- algebra ----------
fn substitution(d: &mut Dice, l: usize) -> Exercise {
    let (a, b) = (d.of(2, 9), d.signed(12));
    let x = if l == 0 { d.of(2, 10) } else { d.signed(6) };
    let (sign, c) = (if b < 0 { '-' } else { '+' }, b.abs());
    let (on, at, put, v) = match l {
        0 => (line(a, b), format!("x = {x}"), format!("{a} × {x} {sign} {c}"), a * x + b),
        1 => (quad(1, b, 0), format!("x = {x}"), format!("{}^2 {sign} {c} × {}", held(x), held(x)), x * x + b * x),
        _ => {
            let y = d.signed(6);
            (poly_text(&[(a, "x^2"), (b, "y")]), format!("x = {x} and y = {y}"), format!("{a} × {}^2 {sign} {c} × {}", held(x), held(y)), a * x * x + b * y)
        }
    };
    whole(&format!("What is the value for {at}?"), on.clone(), v).by("PutIn", on, &put).by("WorkedOut", put, v.to_string())
}
fn like_terms(d: &mut Dice, l: usize) -> Exercise {
    let (a, b, c, e) = (d.of(2, 9), d.signed(9), d.signed(9), d.signed(9));
    let (p, q) = ([("x", ""), ("a", "b"), ("x^2", "x")][l], (a + c, b + e));
    if q.0 == 0 || q.1 == 0 {
        return like_terms(d, l);
    }
    let on = poly_text(&[(a, p.0), (b, p.1), (c, p.0), (e, p.1)]);
    let r = poly_text(&[(q.0, p.0), (q.1, p.1)]);
    ex("Simplify:", &on, &r, Want::Same(Shape::Expanded)).by("SortTerms", &on, poly_text(&[(a, p.0), (c, p.0), (b, p.1), (e, p.1)])).by("CollectTerms", poly_text(&[(a, p.0), (c, p.0), (b, p.1), (e, p.1)]), r)
}
fn expanding(d: &mut Dice, l: usize) -> Exercise {
    let (a, b, c, e) = (d.of(2, 9), d.signed(9), d.of(2, 5), d.signed(9));
    match l {
        0 => {
            let r = line(a * c, a * b);
            ex("Expand:", format!("{a}({})", line(c, b)), &r, Want::Same(Shape::Expanded)).by("EachInBrackets", format!("{a}({})", line(c, b)), r)
        }
        1 => {
            let a = d.signed(9);
            let on = format!("({})({})", line(1, a), line(1, b));
            let all = poly_text(&[(1, "x^2"), (b, "x"), (a, "x"), (a * b, "")]);
            let r = quad(1, a + b, a * b);
            ex("Expand and simplify:", &on, &r, Want::Same(Shape::Expanded)).by("EachWithEach", on, &all).by("CollectTerms", all, r)
        }
        _ if d.of(0, 2) == 0 => {
            let on = format!("({})^2", line(c, b));
            let r = quad(c * c, 2 * b * c, b * b);
            ex("Expand and simplify:", &on, &r, Want::Same(Shape::Expanded)).by("SquareOfSum", on, r)
        }
        _ => {
            let k = d.of(1, 5);
            let on = format!("({})({})", line(c, b), line(k, e));
            let all = poly_text(&[(c * k, "x^2"), (c * e, "x"), (b * k, "x"), (b * e, "")]);
            let r = quad(c * k, c * e + b * k, b * e);
            ex("Expand and simplify:", &on, &r, Want::Same(Shape::Expanded)).by("EachWithEach", on, &all).by("CollectTerms", all, r)
        }
    }
}
fn factoring(d: &mut Dice, l: usize) -> Exercise {
    if l == 0 && d.of(0, 1) == 0 {
        let k = d.of(2, 9);
        let (a, b) = d.until(|d| (d.of(1, 9), d.signed(9)), |(a, b)| gcd(*a, *b) == 1);
        let (on, r) = (line(k * a, k * b), format!("{k}({})", line(a, b)));
        return ex("Factorise completely:", &on, &r, Want::Same(Shape::Factored)).by("TakeOutShared", on, r);
    }
    if l < 2 {
        let (p, q) = d.until(|d| if l == 0 { (d.of(1, 9), d.of(1, 9)) } else { (d.signed(10), d.signed(10)) }, |(p, q)| p <= q && (l == 0 || *p < 0));
        let (on, r) = (quad(1, -p - q, p * q), format!("{}{}", root(p), root(q)));
        // Both level 0 roots are taken below 0, so that every sign in the question is a plus
        let (on, r, p, q) = if l == 0 { (quad(1, p + q, p * q), format!("{}{}", root(-p), root(-q)), -p, -q) } else { (on, r, p, q) };
        let r = if p == q { format!("{}^2", root(p)) } else { r };
        if p == -q {
            return ex("Factorise completely:", &on, &r, Want::Same(Shape::Factored)).by("DifferenceOfSquares", on, r);
        }
        return ex("Factorise completely:", &on, &r, Want::Same(Shape::Factored)).by("FindTwoNumbers", format!("? + ? = {}, ? × ? = {}", -p - q, p * q), format!("{}, {}", -p, -q)).by("WriteAsBrackets", on, r);
    }
    // (a x + b)(x + c), or k times two brackets
    if d.of(0, 1) == 0 {
        let k = d.of(2, 5);
        let (p, q) = d.until(|d| (d.signed(6), d.signed(6)), |(p, q)| p < q);
        let (on, inner) = (quad(k, -k * (p + q), k * p * q), quad(1, -p - q, p * q));
        let r = format!("{k}{}{}", root(p), root(q));
        return ex("Factorise completely:", &on, &r, Want::Same(Shape::Factored)).by("TakeOutShared", &on, format!("{k}({inner})")).by(if p == -q { "DifferenceOfSquares" } else { "WriteAsBrackets" }, inner, format!("{}{}", root(p), root(q)));
    }
    let (a, b) = d.until(|d| (d.of(2, 5), d.signed(7)), |(a, b)| gcd(*a, *b) == 1);
    let c = d.signed(6);
    let (on, r) = (quad(a, a * c + b, b * c), format!("({})({})", line(a, b), line(1, c)));
    let split = poly_text(&[(a, "x^2"), (a * c, "x"), (b, "x"), (b * c, "")]);
    ex("Factorise completely:", &on, &r, Want::Same(Shape::Factored))
        .by("FindTwoNumbers", format!("? + ? = {}, ? × ? = {}", a * c + b, a * b * c), format!("{}, {}", a * c, b))
        .by("SplitMiddle", on, &split)
        .by("FactorByGrouping", split, r)
}
fn linear(d: &mut Dice, l: usize) -> Exercise {
    let x = if l == 0 { d.of(2, 12) } else { d.signed(12) };
    let (a, b) = (d.of(2, 9), if l == 0 { d.of(1, 20) } else { d.signed(15) });
    let done = |on: &str| ex("Solve:", on, format!("x = {x}"), Want::Roots(vec![int(x)]));
    match (l, d.of(0, 2)) {
        (0, 0) => {
            let b = d.signed(20);
            let on = format!("{} = {}", line(1, b), x + b);
            done(&on).by("SameOnBothSides", on, format!("x = {x}"))
        }
        (0, _) => {
            let on = format!("{} = {}", line(a, b), a * x + b);
            done(&on).by("SameOnBothSides", on, format!("{a}x = {}", a * x)).by("DivideBothSides", format!("{a}x = {}", a * x), format!("x = {x}"))
        }
        (1, k) => {
            let c = d.until(|d| d.of(1, 8), |c| *c != a);
            if k == 0 {
                let on = format!("{a}({}) = {}", line(1, b), a * (x + b));
                return done(&on).by("EachInBrackets", &on, format!("{} = {}", line(a, a * b), a * (x + b))).by("SameOnBothSides", format!("{} = {}", line(a, a * b), a * (x + b)), format!("{a}x = {}", a * x)).by("DivideBothSides", format!("{a}x = {}", a * x), format!("x = {x}"));
            }
            let e = (a - c) * x + b;
            let on = format!("{} = {}", line(a, b), line(c, e));
            done(&on)
                .by("SameOnBothSides", &on, format!("{} = {e}", line(a - c, b)))
                .by("SameOnBothSides", format!("{} = {e}", line(a - c, b)), format!("{} = {}", line(a - c, 0), (a - c) * x))
                .by_if(a - c != 1, "DivideBothSides", format!("{} = {}", line(a - c, 0), (a - c) * x), format!("x = {x}"))
        }
        (_, 0) => {
            // (x + b)/a = q
            let q = d.signed(9);
            let x = a * q - b;
            let on = format!("({})/{a} = {q}", line(1, b));
            ex("Solve:", &on, format!("x = {x}"), Want::Roots(vec![int(x)])).by("MultiplyBothSides", on, format!("{} = {}", line(1, b), a * q)).by("SameOnBothSides", format!("{} = {}", line(1, b), a * q), format!("x = {x}"))
        }
        _ => {
            // a (x + b) - c (x + e) = r
            let (c, e) = (d.until(|d| d.of(2, 9), |c| *c != a), d.signed(9));
            let r = a * (x + b) - c * (x + e);
            let (k, m) = (a - c, a * b - c * e);
            let on = format!("{a}({}) - {c}({}) = {r}", line(1, b), line(1, e));
            let open = format!("{} = {r}", poly_text(&[(a, "x"), (a * b, ""), (-c, "x"), (-c * e, "")]));
            done(&on)
                .by("EachInBrackets", on, &open)
                .by("CollectTerms", open, format!("{} = {r}", line(k, m)))
                .by_if(m != 0, "SameOnBothSides", format!("{} = {r}", line(k, m)), format!("{} = {}", line(k, 0), k * x))
                .by_if(k != 1, "DivideBothSides", format!("{} = {}", line(k, 0), k * x), format!("x = {x}"))
        }
    }
}
fn simultaneous(d: &mut Dice, l: usize) -> Exercise {
    let most = [6, 8, 9][l];
    let (x, y) = if l == 0 { (d.of(1, 9), d.of(1, 9)) } else { (d.signed(9), d.signed(9)) };
    let two = |a: i64, b: i64| poly_text(&[(a, "x"), (b, "y")]);
    let (a, b, c, e) = d.until(|d| {
        let (a, b) = (d.of(1, most), if l == 0 { d.of(1, most) } else { d.signed(most) });
        match l {
            // One letter falls away at once
            0 => (a, b, d.of(1, most), if d.of(0, 1) == 0 { b } else { -b }),
            // One equation has to be multiplied
            1 => (a, b, a * d.of(2, 3), d.signed(most)),
            _ => (a, b, d.of(2, most), d.signed(most)),
        }
    }, |(a, b, c, e)| a * e != b * c && a != c);
    let (p, q) = (a * x + b * y, c * x + e * y);
    let (f, g) = (format!("{} = {p}", two(a, b)), format!("{} = {q}", two(c, e)));
    let on = format!("{f}, {g}");
    let mut s = ex("Solve for x and y:", &on, format!("x = {x} and y = {y}"), Want::Point(int(x), int(y)));
    // Make the numbers before y (level 0) or x the same
    let (u, v) = if l == 0 { (1, 1) } else { let m = a / gcd(a, c) * c; (m / a, m / c) };
    let (a, b, p, c, e, q) = (a * u, b * u, p * u, c * v, e * v, q * v);
    let (f, g) = (format!("{} = {p}", two(a, b)), format!("{} = {q}", two(c, e)));
    let both = format!("{f}, {g}");
    s = s.by_if((u, v) != (1, 1), "MultiplyEquation", on, &both);
    let (one, left) = if b == -e && l == 0 { ("AddEquations", format!("{} = {}", two(a + c, 0), p + q)) } else { ("SubtractEquations", format!("{} = {}", two(a - c, b - e), p - q)) };
    let first = if l == 0 { format!("x = {x}") } else { format!("y = {y}") };
    let last = if l == 0 { format!("y = {y}") } else { format!("x = {x}") };
    s = s.by(one, both, &left);
    s.by_if(left != first, "DivideBothSides", left, &first).by("PutBack", format!("{first}, {f}"), last)
}
fn quadratic(d: &mut Dice, l: usize) -> Exercise {
    if l == 2 {
        // (a x - b)(x - q): one root is a fraction
        let (a, b) = d.until(|d| (d.of(2, 5), d.signed(9)), |(a, b)| gcd(*a, *b) == 1);
        let q = d.signed(7);
        let on = format!("{} = 0", quad(a, -a * q - b, b * q));
        let split = format!("({})({}) = 0", line(a, -b), line(1, -q));
        let r = Rat::frac(b, a);
        let (u, v) = if int(q) < r { (int(q), r) } else { (r, int(q)) };
        return ex("Solve:", &on, format!("x = {u} or x = {v}"), Want::Roots(vec![u.clone(), v.clone()])).by("IntoFactors", on, &split).by("FactorIsZero", split, format!("x = {u}, x = {v}"));
    }
    let (p, q) = d.until(|d| if l == 0 { (d.of(1, 9), d.of(1, 9)) } else { (d.signed(10), d.signed(10)) }, |(p, q)| p < q);
    // Everything on one side at first; on the middle level half of them have to be brought there
    let (b, c) = (-p - q, p * q);
    let k = if l == 1 && d.of(0, 1) == 0 { d.signed(9) } else { 0 };
    let on = format!("{} = {}", quad(1, b, c + k), k);
    let zero = format!("{} = 0", quad(1, b, c));
    let split = format!("{}{} = 0", root(p), root(q));
    ex("Solve:", &on, format!("x = {p} or x = {q}"), Want::Roots(vec![int(p), int(q)]))
        .by_if(k != 0, "OneSide", &on, &zero)
        .by("FindTwoNumbers", format!("? + ? = {b}, ? × ? = {c}"), format!("{}, {}", -p, -q))
        .by("IntoFactors", zero, &split)
        .by("FactorIsZero", split, format!("x = {p}, x = {q}"))
}
fn square(d: &mut Dice, l: usize) -> Exercise {
    let p = match l { 0 => d.of(1, 8), 1 => d.signed(9), _ => d.signed(6) };
    let q = d.signed(20);
    let inner = |q: i64| poly_text(&[(1, &format!("({})^2", line(1, p))), (q, "")]);
    if l == 2 {
        let a = d.of(2, 5);
        let on = quad(a, 2 * a * p, a * p * p + q);
        let r = poly_text(&[(a, &format!("({})^2", line(1, p))), (q, "")]);
        let start = poly_text(&[(a, &format!("({})", quad(1, 2 * p, 0))), (a * p * p + q, "")]);
        return ex("Complete the square:", &on, &r, Want::Same(Shape::Square)).by("TakeOutFactor", on, &start).by("HalfTheMiddle", (2 * p).to_string(), p.to_string()).by("AddAndTakeAway", start, r);
    }
    let on = quad(1, 2 * p, p * p + q);
    ex("Complete the square:", &on, inner(q), Want::Same(Shape::Square)).by("HalfTheMiddle", (2 * p).to_string(), p.to_string()).by("AddAndTakeAway", on, inner(q))
}
fn inequality(d: &mut Dice, l: usize) -> Exercise {
    let x = if l == 0 { d.of(1, 12) } else { d.signed(12) };
    let (a, b) = (if l == 2 { -d.of(2, 9) } else { d.of(2, 9) }, if l == 0 { d.of(1, 20) } else { d.signed(15) });
    let c = if l == 1 && a > 2 { d.of(1, a - 1) } else { 0 };
    let k = a - c;
    let sign = d.one(&["<", ">", "<=", ">="]);
    let turned = match sign { "<" => ">", ">" => "<", "<=" => ">=", _ => "<=" };
    let end = if k < 0 { turned } else { sign };
    let on = format!("{} {sign} {}", line(a, b), line(c, k * x + b));
    let r = format!("x {end} {x}");
    let one = format!("{} {sign} {}", line(k, b), k * x + b);
    let bare = format!("{} {sign} {}", line(k, 0), k * x);
    ex("Solve:", &on, &r, Want::Side { below: end.starts_with('<'), with: end.len() == 2, end: int(x) })
        .by_if(c != 0, "SameOnBothSides", on, &one)
        .by("SameOnBothSides", one, &bare)
        .by_if(k > 1, "DivideBothSides", &bare, &r)
        .by_if(k < 0, "TurnTheSign", bare, r)
}
fn powers(d: &mut Dice, l: usize) -> Exercise {
    let x = d.one(&["x", "a", "y", "m"]);
    let (p, q) = (d.of(2, 9), d.of(2, 9));
    let pow = |n: i64| if n == 1 { x.to_string() } else { format!("{x}^{n}") };
    let task = "Write as a single power:";
    let shape = Want::Same(Shape::OnePower);
    match (l, d.of(0, 2)) {
        (0, 0) | (0, 1) => ex(task, format!("{x}^{p} × {x}^{q}"), pow(p + q), shape).by("AddExponents", format!("{x}^{p} × {x}^{q}"), pow(p + q)),
        (0, _) | (1, 0) => ex(task, format!("{x}^{} ÷ {x}^{q}", p + q), pow(p), shape).by("SubtractExponents", format!("{x}^{} ÷ {x}^{q}", p + q), pow(p)),
        (1, 1) => ex(task, format!("({x}^{p})^{q}"), pow(p * q), shape).by("MultiplyExponents", format!("({x}^{p})^{q}"), pow(p * q)),
        (1, _) => {
            let (a, b) = (d.of(2, 9), d.of(2, 9));
            ex("Simplify:", format!("{a}{x}^{p} × {b}{x}^{q}"), format!("{}{}", a * b, pow(p + q)), shape).by("TimesNext", format!("{a} × {b}"), (a * b).to_string()).by("AddExponents", format!("{x}^{p} × {x}^{q}"), pow(p + q))
        }
        (_, 0) => {
            let r = d.of(1, p + q - 1);
            ex(task, format!("{x}^{p} × {x}^{q} ÷ {x}^{r}"), pow(p + q - r), shape).by("AddExponents", format!("{x}^{p} × {x}^{q}"), pow(p + q)).by("SubtractExponents", format!("{x}^{} ÷ {x}^{r}", p + q), pow(p + q - r))
        }
        (_, 1) => {
            let (a, n) = (d.of(2, 5), d.of(2, 3));
            ex("Simplify:", format!("({a}{x}^{p})^{n}"), format!("{}{}", a.pow(n as u32), pow(p * n)), shape).by("PowerOfEach", format!("({a}{x}^{p})^{n}"), format!("{a}^{n} × ({x}^{p})^{n}")).by("MultiplyExponents", format!("({x}^{p})^{n}"), pow(p * n))
        }
        _ => {
            // 8^(2/3) is 4
            let (b, n) = d.one(&[(2, 2), (3, 2), (4, 2), (5, 2), (6, 2), (7, 2), (8, 2), (9, 2), (10, 2), (2, 3), (3, 3), (4, 3), (5, 3), (10, 3), (2, 4), (3, 4), (2, 5)]);
            let m = d.one(&[1, -1, 2, 3, -2]);
            let m = if gcd(m, n as i64) == 1 { m } else { 1 };
            let big = i64::pow(b, n);
            let r = int(b).pow(m);
            ex("Work out:", format!("{big}^({m}/{n})"), r.to_string(), Want::Number(r.clone(), Form::Any)).by("RootFirst", format!("{big}^(1/{n})"), b.to_string()).by_if(m != 1, "PowerFirst", format!("{b}^{}", held(m)), r.to_string())
        }
    }
}
/// The part of n that comes out of its root, and what stays in it.
fn out_of_root(n: i64) -> (i64, i64) {
    let mut k = (n as f64).sqrt() as i64;
    while n % (k * k) != 0 {
        k -= 1;
    }
    (k, n / (k * k))
}
fn surd(a: i64, n: i64) -> String {
    match (a, n) { (_, 1) => a.to_string(), (1, _) => format!("sqrt({n})"), _ => format!("{a}sqrt({n})") }
}
fn roots(d: &mut Dice, l: usize) -> Exercise {
    let n = d.one(&[2, 3, 5, 6, 7, 10]);
    let want = || Want::Same(Shape::Root);
    let (a, b) = d.until(|d| (d.of(2, 6), d.of(2, 6)), |(a, b)| a != b);
    match (l, d.of(0, 1)) {
        (0, _) => {
            let k = d.of(2, 9);
            ex("Simplify:", format!("sqrt({})", k * k * n), surd(k, n), want()).by("SquareInside", format!("sqrt({})", k * k * n), format!("sqrt({}) sqrt({n})", k * k)).by("RootOfSquare", format!("sqrt({})", k * k), k.to_string())
        }
        (1, 0) => {
            let on = format!("sqrt({}) + sqrt({})", a * a * n, b * b * n);
            let each = format!("{} + {}", surd(a, n), surd(b, n));
            ex("Simplify:", &on, surd(a + b, n), want()).by("SquareInside", on, &each).by("CollectTerms", each, surd(a + b, n))
        }
        (1, _) => {
            let m = d.until(|d| d.one(&[2, 3, 5, 6, 7, 10, 12, 15]), |m| *m != n);
            let (k, r) = out_of_root(n * m);
            ex("Simplify:", format!("sqrt({n}) sqrt({m})"), surd(k, r), want()).by("RootsTogether", format!("sqrt({n}) sqrt({m})"), format!("sqrt({})", n * m)).by_if(k > 1, "SquareInside", format!("sqrt({})", n * m), surd(k, r))
        }
        (_, 0) => {
            // k n / √n is k√n
            let k = d.of(1, 9);
            ex("Write without a root in the denominator:", format!("{}/sqrt({n})", k * n), surd(k, n), want())
                .by("RootOutOfDenominator", format!("{}/sqrt({n})", k * n), format!("({} sqrt({n}))/{n}", k * n))
                .by("CancelFraction", format!("({} sqrt({n}))/{n}", k * n), surd(k, n))
        }
        _ => {
            let on = format!("(sqrt({n}) + {a})(sqrt({n}) - {b})");
            let (w, m) = (n - a * b, a - b);
            let r = if w == 0 { surd(m, n) } else { format!("{w} {} {}", if m < 0 { '-' } else { '+' }, surd(m.abs(), n)) }.replace("-1sqrt", "-sqrt");
            let all = format!("{n} - {} + {} - {}", surd(b, n), surd(a, n), a * b);
            ex("Expand and simplify:", &on, &r, want()).by("EachWithEach", on, &all).by("CollectTerms", all, r)
        }
    }
}
fn sequences(d: &mut Dice, l: usize) -> Exercise {
    let (a, s) = (d.signed(20), d.signed([9, 9, 12][l]));
    let a = if l == 0 { a.abs() } else { a };
    let term = |n: i64| a + s * (n - 1);
    let start = format!("{}, {}, {}, {}, ...", term(1), term(2), term(3), term(4));
    let step = |e: Exercise| e.by("CommonDifference", format!("{} - {}", term(2), held(term(1))), s.to_string());
    match (l, d.of(0, 1)) {
        (0, _) => step(whole("An arithmetic sequence begins like this. What is the next term?", start, term(5))).by("NextTerm", format!("{} + {}", term(4), held(s)), term(5).to_string()),
        (1, 0) => {
            let n = d.of(10, 60);
            step(whole(&format!("An arithmetic sequence begins like this. What is term number {n}?"), start, term(n))).by("PutInNumber", format!("{a} + {} × {}", n - 1, held(s)), term(n).to_string())
        }
        (1, _) => {
            let r = poly_text(&[(s, "n"), (a - s, "")]);
            step(ex("An arithmetic sequence begins like this. What is term number n?", start, &r, Want::Same(Shape::Expanded))).by("CollectTerms", format!("{a} + (n - 1) × {}", held(s)), r)
        }
        (_, 0) => {
            let n = d.of(10, 40);
            let v = n * (term(1) + term(n)) / 2;
            step(whole(&format!("An arithmetic sequence begins like this. What is the sum of its first {n} terms?"), start, v)).by("PutInNumber", format!("{a} + {} × {}", n - 1, held(s)), term(n).to_string()).by("ArithmeticSum", format!("{n} × ({a} + {})/2", held(term(n))), v.to_string())
        }
        _ => {
            let (a, r, n) = (d.of(1, 6), d.one(&[2i64, 3, -2, 4]), d.of(6, 8));
            let t = |k: i64| a * r.pow(k as u32 - 1);
            whole(&format!("A geometric sequence begins like this. What is term number {n}?"), format!("{}, {}, {}, {}, ...", t(1), t(2), t(3), t(4)), t(n)).by("CommonRatio", format!("{} ÷ {}", t(2), t(1)), r.to_string()).by("PutInNumber", format!("{a} × {}^{}", held(r), n - 1), t(n).to_string())
        }
    }
}

// ---------- geometry ----------
fn slopes(d: &mut Dice, l: usize) -> Exercise {
    let (run, rise) = d.until(|d| (d.of(1, [4, 5, 6][l]), d.signed(8)), |(a, b)| gcd(*a, *b) == 1);
    let k = d.of(1, 3);
    let (x, y) = (d.signed(6), d.signed(9));
    let (u, v) = (x + run * k, y + rise * k);
    let m = Rat::frac(rise, run);
    let up = |e: Exercise| e.by("SlopeOfLine", format!("({v} - {})/({u} - {})", held(y), held(x)), m.to_string());
    if l == 0 {
        return up(ex(format!("What is the slope of the line through ({x}, {y}) and ({u}, {v})?"), "", m.to_string(), Want::Number(m.clone(), Form::Any)));
    }
    // y = m x + b with a whole b
    let b = d.signed(9);
    let m = if l == 1 { int(rise) } else { m };
    let (x, u) = if l == 1 { (x, x + k) } else { (run * d.of(-2, 1), run * d.of(2, 3)) };
    let at = |x: i64| (&(&m * &int(x)) + &int(b)).to_string();
    let mx = |m: &Rat| if m.is_int() { line(m.to_i64().unwrap_or(0), 0) } else if m.is_neg() { format!("-{}x", bracket(&m.abs())) } else { format!("{}x", bracket(m)) };
    let r = format!("y = {} {} {}", mx(&m), if b < 0 { '-' } else { '+' }, b.abs());
    let (y, v) = (at(x), at(u));
    ex(format!("What is the equation of the line through ({x}, {y}) and ({u}, {v})?"), "", &r, Want::Same(Shape::Any))
        .by("SlopeOfLine", format!("({v} - {})/({u} - {})", held(y.parse().unwrap_or(0)), held(x)), m.to_string())
        .by("PutInPoint", format!("{y} = {} × {} + b", bracket(&m), held(x)), format!("b = {b}"))
        .by("FormulaNow", "y = m x + b", r)
}
fn bracket(r: &Rat) -> String {
    if r.is_int() { r.to_string() } else { format!("({r})") }
}
fn pythagoras(d: &mut Dice, l: usize) -> Exercise {
    const TRIPLES: [(i64, i64, i64); 10] = [(3, 4, 5), (5, 12, 13), (8, 15, 17), (7, 24, 25), (20, 21, 29), (9, 40, 41), (12, 35, 37), (11, 60, 61), (28, 45, 53), (33, 56, 65)];
    let (a, b, c) = d.one(&TRIPLES[..[3, 7, 10][l]]);
    let k = d.of(1, [8, 5, 3][l]);
    let (a, b, c) = if d.of(0, 1) == 0 { (a * k, b * k, c * k) } else { (b * k, a * k, c * k) };
    if l == 2 && d.of(0, 1) == 0 {
        // The answer is a root
        let (a, b) = (d.of(2, 12), d.of(2, 12));
        let (p, q) = out_of_root(a * a + b * b);
        return ex(format!("The legs of a right triangle are {a} cm and {b} cm. How long is the hypotenuse, exactly, in cm?"), "", surd(p, q), Want::Same(Shape::Root))
            .by("Pythagoras", format!("{a}^2 + {b}^2"), (a * a + b * b).to_string())
            .by("RootOfSquare", format!("sqrt({})", a * a + b * b), surd(p, q));
    }
    if l == 0 || d.of(0, 1) == 0 {
        whole(&format!("The legs of a right triangle are {a} cm and {b} cm. How long is the hypotenuse, in cm?"), String::new(), c).by("Pythagoras", format!("{a}^2 + {b}^2"), (c * c).to_string()).by("RootOfSquare", format!("sqrt({})", c * c), c.to_string())
    } else {
        whole(&format!("The hypotenuse of a right triangle is {c} cm and one leg is {a} cm. How long is the other leg, in cm?"), String::new(), b).by("PythagorasBack", format!("{c}^2 - {a}^2"), (b * b).to_string()).by("RootOfSquare", format!("sqrt({})", b * b), b.to_string())
    }
}
fn area(d: &mut Dice, l: usize) -> Exercise {
    let (a, b) = (d.of(2, 15), d.of(2, 15));
    let rule = "AreaFormula";
    match (l, d.of(0, 2)) {
        (0, 0) => whole(&format!("What is the area of a rectangle of {a} cm by {b} cm, in cm²?"), String::new(), a * b).by(rule, format!("{a} × {b}"), (a * b).to_string()),
        (0, 1) => whole(&format!("What is the perimeter of a rectangle of {a} cm by {b} cm, in cm?"), String::new(), 2 * (a + b)).by("AllSides", format!("2 × {a} + 2 × {b}"), (2 * (a + b)).to_string()),
        (0, _) => whole(&format!("A square has the area {} cm². How long is a side, in cm?", a * a), String::new(), a).by("RootOfSquare", format!("sqrt({})", a * a), a.to_string()),
        (1, 0) => whole(&format!("A triangle has a base of {} cm and a height of {b} cm. What is its area, in cm²?", 2 * a), String::new(), a * b).by(rule, format!("1/2 × {} × {b}", 2 * a), (a * b).to_string()),
        (1, 1) => whole(&format!("A rectangle has the area {} cm², and one side is {a} cm. How long is the other side, in cm?", a * b), String::new(), b).by("DivideOut", format!("{} ÷ {a}", a * b), b.to_string()),
        (1, _) => {
            let (c, h) = (d.of(1, 9), 2 * d.of(1, 6));
            let v = (a + a + c) * h / 2;
            whole(&format!("The parallel sides of a trapezoid are {a} cm and {} cm, and its height is {h} cm. What is its area, in cm²?", a + c), String::new(), v).by(rule, format!("({a} + {}) × {h} ÷ 2", a + c), v.to_string())
        }
        (_, 0) => ex(format!("What is the area of a circle with the radius {a} cm, in cm²? Give it with π."), "", format!("{}pi", a * a), Want::Same(Shape::Any)).by(rule, format!("pi × {a}^2"), format!("{}pi", a * a)),
        (_, 1) => ex(format!("What is the circumference of a circle with the radius {a} cm, in cm? Give it with π."), "", format!("{}pi", 2 * a), Want::Same(Shape::Any)).by("AllSides", format!("2 × pi × {a}"), format!("{}pi", 2 * a)),
        _ => {
            // An L: a rectangle without a corner
            let (c, e) = (a + d.of(1, 9), b + d.of(1, 9));
            let v = c * e - a * b;
            whole(&format!("From a rectangle of {c} cm by {e} cm a corner of {a} cm by {b} cm is cut off. What area is left, in cm²?"), String::new(), v).by(rule, format!("{c} × {e}, {a} × {b}"), format!("{}, {}", c * e, a * b)).by("PlusLast", format!("{} - {}", c * e, a * b), v.to_string())
        }
    }
}
fn averages(d: &mut Dice, l: usize) -> Exercise {
    let n = [5, 6, 8][l];
    let mut v: Vec<i64> = (0..n).map(|_| d.of(1, [12, 30, 60][l])).collect();
    let show = |v: &[i64]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
    match (l, d.of(0, 2)) {
        (_, 0) => {
            // The last number makes the mean come out
            let sum: i64 = v[1..].iter().sum();
            v[0] = n - sum % n + n * d.of(0, 1);
            let sum = sum + v[0];
            let m = whole("What is the mean of these numbers?", show(&v), sum / n);
            m.by("SumOfAll", show(&v).replace(", ", " + "), sum.to_string()).by("DivideByCount", format!("{sum} ÷ {n}"), (sum / n).to_string())
        }
        (_, 1) => {
            let mut s = v.clone();
            s.sort();
            let k = s.len() / 2;
            let (r, e) = if s.len() % 2 == 1 { (int(s[k]), s[k].to_string()) } else { (Rat::frac(s[k - 1] + s[k], 2), decimal((s[k - 1] + s[k]) * 5, 1)) };
            let m = ex("What is the median of these numbers?", show(&v), &e, Want::Number(r, Form::Any)).by("SortThem", show(&v), show(&s));
            if s.len() % 2 == 1 { m.by("MiddleOne", show(&s), e) } else { m.by("MiddleTwo", format!("({} + {})/2", s[k - 1], s[k]), e) }
        }
        (2, _) => {
            // One number is missing
            let mean = d.of(10, 40);
            v.truncate(4);
            let v: Vec<i64> = v.iter().map(|x| x % mean + 1).collect();
            let sum: i64 = v.iter().sum();
            whole(&format!("The mean of five numbers is {mean}. Four of them are {}. What is the fifth?", show(&v)), String::new(), 5 * mean - sum).by("TotalFromMean", format!("{mean} × 5"), (5 * mean).to_string()).by("PlusLast", format!("{} - {sum}", 5 * mean), (5 * mean - sum).to_string())
        }
        _ => {
            let (a, b) = (v.iter().max().copied().unwrap_or(0), v.iter().min().copied().unwrap_or(0));
            whole("What is the range of these numbers, the largest less the smallest?", show(&v), a - b).by("Difference", format!("{a} - {b}"), (a - b).to_string())
        }
    }
}

// ---------- calculus ----------
fn derivatives(d: &mut Dice, l: usize) -> Exercise {
    let want = || Want::Same(Shape::Any);
    let task = "Differentiate with respect to x:";
    let (a, b, c) = (d.of(2, 9), d.signed(9), d.signed(9));
    match (l, d.of(0, 3)) {
        (0, _) => {
            let n = d.of(2, 5);
            let on = poly_text(&[(a, &format!("x^{n}")), (b, "x"), (c, "")]);
            let r = poly_text(&[(a * n, &if n == 2 { "x".to_string() } else { format!("x^{}", n - 1) }), (b, "")]);
            ex(task, &on, &r, want()).by("PowerRule", on, r)
        }
        (1, 0 | 1) => {
            let (f, g, s) = d.one(&[("sin", "cos", 1), ("cos", "sin", -1)]);
            let r = format!("{}{g}({a}x)", match s * a * b { 1 => String::new(), -1 => "-".into(), k => k.to_string() });
            let on = format!("{}{f}({a}x)", match b { 1 => String::new(), -1 => "-".into(), k => k.to_string() });
            ex(task, &on, &r, want()).by("ChainRule", on, r)
        }
        (1, 2) => {
            let r = format!("{}e^({a}x)", match a * b { 1 => String::new(), -1 => "-".into(), k => k.to_string() });
            let on = format!("{}e^({a}x)", match b { 1 => String::new(), -1 => "-".into(), k => k.to_string() });
            ex(task, &on, &r, want()).by("ChainRule", on, r)
        }
        (1, _) => {
            let n = d.of(3, 6);
            let on = format!("({})^{n}", line(a, b));
            let r = format!("{}({})^{}", a * n, line(a, b), n - 1);
            ex(task, &on, &r, want()).by("ChainRule", on, r)
        }
        (_, 0 | 1) => {
            let n = d.of(1, 4);
            let x = if n == 1 { "x".to_string() } else { format!("x^{n}") };
            let below = match n { 1 => "1".to_string(), 2 => "2x".into(), _ => format!("{n}x^{}", n - 1) };
            let (f, g) = d.one(&[("sin(x)", "cos(x)"), ("cos(x)", "-sin(x)"), ("e^x", "e^x"), ("ln(x)", "1/x")]);
            let on = format!("{x} {f}");
            // ln x is simpler with the fraction taken in
            let r = if f == "ln(x)" {
                let y = match n { 1 => "1".to_string(), 2 => "x".into(), _ => format!("x^{}", n - 1) };
                if n == 1 { "ln(x) + 1".into() } else { format!("{below} ln(x) + {y}") }
            } else {
                let first = if n == 1 { f.to_string() } else { format!("{below} {f}") };
                if let Some(g) = g.strip_prefix('-') { format!("{first} - {x} {g}") } else { format!("{first} + {x} {g}") }
            };
            ex(task, &on, &r, want()).by("FirstPart", &x, below).by("SecondPart", f, g).by("ProductRule", on, r)
        }
        (_, 2) => {
            // (a x + b)/(x + c): the top of the derivative is a c - b
            let (b, c) = if a * c == b { (b + 1, c) } else { (b, c) };
            let k = a * c - b;
            let on = format!("({})/({})", line(a, b), line(1, c));
            let r = format!("{k}/({})^2", line(1, c));
            ex(task, &on, &r, want()).by("AboveLine", line(a, b), a.to_string()).by("BelowLine", line(1, c), "1").by("QuotientRule", on, r)
        }
        _ => {
            let (f, g) = d.one(&[("sin", "2x cos"), ("cos", "-2x sin"), ("ln", "")]);
            let k = d.of(1, 9);
            let on = format!("{f}(x^2 + {k})");
            let r = if f == "ln" { format!("2x/(x^2 + {k})") } else { format!("{g}(x^2 + {k})") };
            ex(task, &on, &r, want()).by("InnerPart", format!("x^2 + {k}"), "2x").by("ChainRule", on, r)
        }
    }
}
fn integrals(d: &mut Dice, l: usize) -> Exercise {
    let (a, b, c) = (d.signed(6), d.signed(6), d.signed(9));
    let n = d.of(2, 4);
    let x = |n: i64| if n == 1 { "x".to_string() } else { format!("x^{n}") };
    match (l, d.of(0, 2)) {
        (0, _) => {
            let on = poly_text(&[(a * (n + 1), &x(n)), (2 * b, "x"), (c, "")]);
            let r = poly_text(&[(a, &x(n + 1)), (b, "x^2"), (c, "x")]);
            ex("Integrate with respect to x:", &on, format!("{r} + C"), Want::UpToConstant).by("PowerRuleBack", on, format!("{r} + C"))
        }
        (1, 0) => {
            // From 0 or 1 to a small number
            let (p, q) = (d.of(0, 1), d.of(2, 4));
            let (a, b) = (a.abs(), b.abs());
            let on = poly_text(&[(3 * a, "x^2"), (2 * b, "x")]);
            let f = poly_text(&[(a, "x^3"), (b, "x^2")]);
            let v = |t: i64| a * t * t * t + b * t * t;
            whole(&format!("Integrate from {p} to {q}:"), on.clone(), v(q) - v(p)).by("PowerRuleBack", on, f).by("PutInEnds", format!("{} - {}", v(q), v(p)), (v(q) - v(p)).to_string())
        }
        (1, _) => {
            let k = d.of(2, 9);
            let (f, g, s) = d.one(&[("sin", "cos", -1), ("cos", "sin", 1), ("e^", "e^", 1)]);
            let one = |c: i64| match c { 1 => String::new(), -1 => "-".into(), k => k.to_string() };
            let on = format!("{}{f}({k}x)", one(a * k));
            let r = format!("{}{g}({k}x) + C", one(a * s));
            ex("Integrate with respect to x:", &on, &r, Want::UpToConstant).by("ReverseChain", on, r)
        }
        (_, 0) => {
            // k n (k x + b)^(n - 1)
            let k = d.of(2, 5);
            let on = format!("{}({})^{n}", k * (n + 1), line(k, b));
            let r = format!("({})^{} + C", line(k, b), n + 1);
            ex("Integrate with respect to x:", &on, &r, Want::UpToConstant).by("ReverseChain", on, r)
        }
        (_, 1) => {
            let (f, r) = d.one(&[("e^x", "x e^x - e^x"), ("cos(x)", "x sin(x) + cos(x)"), ("sin(x)", "sin(x) - x cos(x)")]);
            let k = d.of(1, 9);
            let on = if k == 1 { format!("x {f}") } else { format!("{k}x {f}") };
            let r = if k == 1 { format!("{r} + C") } else { format!("{k}({r}) + C") };
            ex("Integrate with respect to x:", &on, &r, Want::UpToConstant).by("ByParts", on, r)
        }
        _ => {
            let k = d.of(1, 9);
            let on = format!("2x/(x^2 + {k})");
            let r = format!("ln(x^2 + {k}) + C");
            ex("Integrate with respect to x:", &on, &r, Want::UpToConstant).by("TopIsDerivative", on, r)
        }
    }
}

macro_rules! topics {
    ($($name:literal, $also:literal, $make:expr;)*) => { &[$(Topic { name: $name, also: $also, make: $make }),*] };
}
/// The order is the order of a schoolbook. Names stay for ever, for they are part of every link to a sheet.
pub const TOPICS: &[Topic] = topics![
    "times tables", "times tables up to 12|times tables up to 10|tables|times table|multiplication table|multiplication tables|multiplication facts", times_tables;
    "addition", "adding|add|sums|adding numbers|plus|addition with carrying|addition with regrouping", adding;
    "subtraction", "subtracting|subtract|taking away|minus|subtraction with borrowing|borrowing", subtracting;
    "multiplication", "multiplying|multiply|long multiplication|times", multiplying;
    "division", "dividing|divide|long division|division with remainder|division with remainders|remainders|short division", dividing;
    "negative numbers", "integers|signed numbers|directed numbers|adding and subtracting integers|adding negative numbers|subtracting negative numbers|adding and subtracting negative numbers|negatives|negative number", negative;
    "order of operations", "bodmas|pemdas|bidmas|brackets", order;
    "rounding", "rounding numbers|round|significant figures|rounding to significant figures|rounding to decimal places|decimal places|rounding to the nearest ten|rounding to the nearest hundred|rounding to the nearest 10|rounding to the nearest 100", rounding;
    "decimals", "decimal|decimal numbers|adding decimals|multiplying decimals", decimals;
    "simplifying fractions", "reducing fractions|cancelling fractions|equivalent fractions|simplify fractions|fractions in lowest terms", simplify_fractions;
    "fractions", "fraction|adding fractions|add fractions|subtracting fractions|adding and subtracting fractions|addition of fractions|fraction addition|fraction subtraction|fraction sums|mixed numbers", add_fractions;
    "multiplying fractions", "dividing fractions|multiplying and dividing fractions|multiply fractions|divide fractions|fraction multiplication|fraction division|multiplication of fractions|division of fractions", multiply_fractions;
    "fractions, decimals and percentages", "fractions to decimals|fraction to decimal conversion|decimal to fraction conversion|percent to decimal|converting fractions to decimals|converting decimals to fractions|percentages to decimals|decimals to fractions|converting fractions|fractions decimals and percentages|fractions decimals percents|fraction to decimal|decimal to fraction|percentages to fractions|fractions to percentages", convert;
    "percentages", "percentage|percent|percents|discounts|percentage change|percentage increase", percent;
    "ratios", "ratio|proportion|proportions|ratio and proportion|sharing in a ratio", ratio;
    "standard form", "scientific notation", standard_form;
    "prime factors", "prime factorization|prime factorisation|prime numbers|primes|prime factor", prime_factors;
    "common factors and multiples", "gcd|lcm|hcf|gcf|gcd and lcm|hcf and lcm|gcf and lcm|greatest common factor|greatest common factors|greatest common divisor|highest common factor|highest common factors|least common multiple|least common multiples|lowest common multiple|common factors|common multiples", gcd_lcm;
    "substitution", "substituting|substituting into expressions|evaluating expressions|evaluate expressions|plugging in", substitution;
    "like terms", "collecting like terms|combine like terms|collect like terms|combining like terms|simplifying expressions|collecting terms", like_terms;
    "expanding brackets", "expanding|expand brackets|expanding expressions|distributive property|distributive law|multiplying out|multiplying out brackets|foil|expanding double brackets|multiplying binomials", expanding;
    "factoring", "factorising|factorise|factorize|factorise quadratics|factorize quadratics|factorizing|factorisation|factorization|factoring quadratics|factorising quadratics|factorizing quadratics|factoring polynomials|factoring trinomials|factor quadratics", factoring;
    "linear equations", "linear equation|equations|solving equations|solving for x|solve for x|equations with x|simple equations|solving linear equations|algebra|one step equations|two step equations|multi step equations|equation", linear;
    "simultaneous equations", "systems of equations|system of equations|systems of linear equations|equations with two unknowns|simultaneous equation", simultaneous;
    "quadratic equations", "quadratics|the quadratic equation|quadratic equation|quadratic|solving quadratics|solving quadratic equations|quadratic formula|the quadratic formula", quadratic;
    "completing the square", "complete the square", square;
    "inequalities", "inequality|linear inequalities|solving inequalities", inequality;
    "powers", "exponents|indices|laws of exponents|laws of indices|index laws|exponent rules|exponent|exponent laws|index notation", powers;
    "roots", "surds|radicals|square roots|simplifying radicals|simplifying surds|simplifying square roots|surd", roots;
    "sequences", "sequence|arithmetic sequences|geometric sequences|arithmetic progressions|nth term|number sequences", sequences;
    "slopes and lines", "slope|slope intercept form|slope-intercept form|linear functions|gradient|gradients|slopes|equations of lines|equation of a line|straight lines|straight line graphs|lines", slopes;
    "Pythagoras", "the pythagorean theorem|pythagorean theorem|pythagoras theorem|pythagoras' theorem|right triangles", pythagoras;
    "area and perimeter", "area|perimeter|areas|circle area|area of circles|area of a circle|circumference|area of triangles|area of rectangles|area of a rectangle|perimeters|geometry|area of shapes|circles", area;
    "averages", "mean|median|mean and median|median and mean|averages and range|mean median and range|mean median mode|mean median mode range|average|statistics|the mean|the median", averages;
    "derivatives", "derivative|differentiation|differentiating|chain rule|product rule|the chain rule|the product rule|power rule|calculus", derivatives;
    "integrals", "integral|integration|integrating|antiderivatives|indefinite integrals", integrals;
];
/// They belong to "times tables" and are not in the list of topics.
pub const TABLES: &[Topic] = topics![
    "2 times table", "", one_table::<2>;
    "3 times table", "", one_table::<3>;
    "4 times table", "", one_table::<4>;
    "5 times table", "", one_table::<5>;
    "6 times table", "", one_table::<6>;
    "7 times table", "", one_table::<7>;
    "8 times table", "", one_table::<8>;
    "9 times table", "", one_table::<9>;
    "10 times table", "", one_table::<10>;
    "11 times table", "", one_table::<11>;
    "12 times table", "", one_table::<12>;
];
pub fn topic(name: &str) -> Option<&'static Topic> {
    TOPICS.iter().chain(TABLES).find(|t| t.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::{judge, Mark};
    /// A sheet that is printed comes again in ten years. If this fails, take the change back: a better exercise is a new topic.
    #[test]
    fn never_changes() {
        for (t, frozen) in TOPICS.iter().zip(FROZEN).chain(TABLES.iter().zip(FROZEN_TABLES)) {
            let all = [(0, 1), (0, 7), (1, 1), (1, 7), (2, 1), (2, 7)].into_iter().flat_map(|(l, s)| series(t, l, s, 60));
            let text: String = all.map(|e| format!("{}|{}|{};", e.task, e.on, e.answer)).collect();
            let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
            assert_eq!(hash, frozen, "{}", t.name);
        }
        assert_eq!(TOPICS.len(), FROZEN.len());
    }
    const FROZEN_TABLES: [u64; 11] = [0x927c46eb83c8d2c1, 0x7779159c8237743a, 0x8bf4c00de8276306, 0x0d48eada58fa92a8, 0x8a65a64a41de015f, 0xab9507f6860a2045, 0x4d1c53eefc15330a, 0xcb0f7ab2fee4db99, 0x9fdda874ff516eb7, 0x1012a7e4fc99549e, 0x1a34a3cf7ec530c1];
    const FROZEN: [u64; 36] = [0xce761e938a3a3ec8, 0x88be95e14605a36a, 0xe6e3a395f0438cea, 0xe16f330064e801ce, 0x8f37040aada737fd, 0x0eccb5d8dac326a8, 0x63da922749abd2ee, 0x9e668f9bd9ffdd28, 0x9ff01acf0574fcba, 0x077c4c9c636f0be2, 0x27d57c9b0cf0f079, 0x0b9dc435a5896a45, 0x8ded577f51e1b7ea, 0xc280cf237dda084a, 0x80c3e3de1e1e6dd4, 0x65f2d5b020ab26ce, 0xa23777e1319e5ebe, 0x58f1840257e43100, 0x644ef13b6a79f236, 0xd305d3fadf42c53b, 0x1be8e9b6ee35c681, 0xe941d384690bff52, 0x5679551ae780641f, 0xb94808b0d4dccba5, 0x77637cd29299fb79, 0x86eb1f02b71049de, 0xf4c2597343c81bc3, 0x347c783110a93c3d, 0x119d509b8c8e9939, 0x5194c9e32bcef833, 0xaab865eebb58da7d, 0x20359caefa139add, 0x74a9ee8d4ec98ee4, 0x6dc21500ac951a17, 0x145bdec3c7fdc191, 0x8e725fee459f635d];
    #[test]
    fn its_own_answer_is_right() {
        for t in TOPICS.iter().chain(TABLES) {
            for l in 0..3 {
                for e in series(t, l, 3, 200) {
                    assert_eq!(judge(&e, &e.answer).0, Mark::Right, "{} {} {}", e.task, e.on, e.answer);
                    assert!(!e.steps.is_empty(), "{} {}", e.task, e.on);
                }
            }
        }
    }
}
