//! Which rule fits the first terms of a sequence? The rules are tried from the plainest on, each has to give every term that is
//! there, and what it says about the next ones is a guess: any numbers at all can follow.
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

/// How the terms go on, in words and in numbers, and as a formula in n where there is a plain one.
struct Rule {
    says: String,
    next: Vec<Rat>,
    formula: Option<String>,
}
const MORE: usize = 12;
fn r(n: i64) -> Rat {
    Rat::from(n)
}

// ---------- what is typed ----------

/// "2, 6, 12, 20, ...", "1/2 1/4 1/8", with a sign for the missing one behind.
pub fn numbers(t: &str) -> Option<Vec<Rat>> {
    let mut t = t.trim().trim_matches(['{', '}', '(', ')', '[', ']']).trim();
    loop {
        let s = t.trim_end_matches(['.', '…', '?', '_', ',', ';', ' ']).trim_end();
        let s = s.strip_suffix("and so on").or(s.strip_suffix("etc")).unwrap_or(s);
        if s.len() == t.len() { break }
        t = s;
    }
    let commas = t.contains([',', ';']);
    let v: Option<Vec<Rat>> = t.replace(" and ", if commas { "," } else { " " }).split(|c: char| if commas { matches!(c, ',' | ';') } else { c.is_whitespace() }).map(str::trim).filter(|w| !w.is_empty())
        .map(|w| match w.split_once('/') { Some((a, b)) => { let b = whole(b)?; if b.is_zero() { None } else { Some(whole(a)? / b) } } None => whole(w) }).collect();
    // Two are taken for the sentence that asks for a third
    v.filter(|v| (2..=60).contains(&v.len()))
}
fn whole(w: &str) -> Option<Rat> {
    let w = w.trim().replace('\u{2212}', "-");
    let d = w.strip_prefix('-').unwrap_or(&w);
    if d.is_empty() || d.len() > 60 || !d.starts_with(|c: char| c.is_ascii_digit()) || !d.chars().all(|c| c.is_ascii_digit() || c == '.') || d.matches('.').count() > 1 { return None }
    Rat::parse(&w)
}
pub fn is_terms(e: &Expr) -> bool {
    e.is_list() && (2..=60).contains(&e.len()) && terms(e).is_some()
}
fn terms(e: &Expr) -> Option<Vec<Rat>> {
    e.args().iter().map(Expr::as_rat).collect()
}
fn list(v: &[Rat]) -> Expr {
    Expr::list(v.iter().cloned().map(Expr::rat).collect())
}
pub fn read(t: &str) -> Option<Expr> {
    numbers(t).map(|v| list(&v))
}
/// A bare list is data to most people. Only the beginning of a sequence with a name of its own is taken for one.
pub fn read_famous(t: &str) -> Option<Expr> {
    if !t.contains(',') { return None }
    let v = numbers(t).filter(|v| v.len() >= 5)?;
    let plain = step(&v).is_some();
    (!plain && famous(&v).is_some_and(|f| f.0 == 0)).then(|| Expr::call("SequenceRule", vec![list(&v)]))
}
/// The call, and what comes out of it.
pub fn is_facts(e: &Expr) -> bool {
    e.args_of("SequenceRule").is_some() || e.is_list() && e.args().first().and_then(|x| x.args_of("Rule")).is_some_and(|x| x[0].as_str() == Some("rule"))
}
pub fn said_facts(e: &Expr) -> String {
    e.args_of("SequenceRule").map_or("a sequence".into(), |a| said(&a[0]))
}

// ---------- sequences with a name ----------

type Make = fn(usize) -> Vec<Int>;
/// The words for it, a formula in n that counts from 1, and how its first terms are made.
const FAMOUS: &[(&str, &str, Make)] = &[
    ("the square numbers", "n^2", |k| by(k, |n| n * n)),
    ("the triangular numbers, 1 + 2 + ... + n", "n (n + 1)/2", |k| by(k, |n| n * (n + 1) / 2)),
    ("the cube numbers", "n^3", |k| by(k, |n| n * n * n)),
    ("the prime numbers", "", |k| those(k, prime)),
    ("the Fibonacci numbers: each is the sum of the two before it", "Fibonacci[n]", |k| from(k, &[1, 1], |v| &v[v.len() - 1] + &v[v.len() - 2])),
    ("the factorials, 1 · 2 · ... · n", "n!", |k| factorials(k)),
    ("the powers of 2", "2^(n - 1)", |k| from(k, &[1], |v| &v[v.len() - 1] * &Int::from(2))),
    ("the Catalan numbers", "Binomial[2 n - 2, n - 1]/n", catalan),
    ("the Lucas numbers: they begin with 2 and 1, and each is the sum of the two before it", "", |k| from(k, &[2, 1], |v| &v[v.len() - 1] + &v[v.len() - 2])),
    ("the tetrahedral numbers, the sums of the triangular ones", "n (n + 1) (n + 2)/6", |k| by(k, |n| n * (n + 1) * (n + 2) / 6)),
    ("the sums of the first squares", "n (n + 1) (2 n + 1)/6", |k| by(k, |n| n * (n + 1) * (2 * n + 1) / 6)),
    ("the pentagonal numbers", "n (3 n - 1)/2", |k| by(k, |n| n * (3 * n - 1) / 2)),
    ("the numbers that are one below a power of 2", "2^n - 1", |k| from(k, &[1], |v| &(&v[v.len() - 1] * &Int::from(2)) + &Int::from(1))),
    ("the Bell numbers: in how many ways n things can be put into groups", "", bell),
    ("in how many ways a number can be written as a sum of whole numbers, the partition numbers", "", partitions),
    ("the numbers with a divisor other than 1 and themselves, the composite numbers", "", |k| those(k, |n| n > 3 && !prime(n))),
    ("each term describes the one before, digit by digit: \"one 1\", \"two 1s\", \"one 2, one 1\"", "", look_and_say),
    ("the perfect numbers, which are the sum of their smaller divisors", "", |k| [6i64, 28, 496, 8128, 33550336, 8589869056, 137438691328].iter().take(k).map(|n| Int::from(*n)).collect()),
    ("the binomial numbers in the middle of Pascal's triangle", "Binomial[2 n - 2, n - 1]", |k| catalan(k).iter().enumerate().map(|(n, c)| c * &Int::from(n as i64 + 1)).collect()),
    ("the numbers of derangements: in how many ways nothing stays in its place", "", |k| { let mut v = vec![Int::from(0), Int::from(1)]; while v.len() < k { let n = v.len(); let s = &v[n - 1] + &v[n - 2]; v.push(&s * &Int::from(n as i64)); } v.truncate(k); v }),
    ("the tribonacci numbers: each is the sum of the three before it", "", |k| from(k, &[0, 0, 1], |v| v[v.len() - 3..].iter().fold(Int::from(0), |s, x| &s + x))),
    ("the Pell numbers: twice the last one and the one before it", "", |k| from(k, &[1, 2], |v| &(&v[v.len() - 1] * &Int::from(2)) + &v[v.len() - 2])),
    ("the whole numbers in base 2", "", |k| (1..=k).filter_map(|n| format!("{n:b}").parse::<i64>().ok()).map(Int::from).collect()),
    ("how many divisors 1, 2, 3 and so on have", "", |k| by(k, |n| (1..=n).filter(|d| n % d == 0).count() as i64)),
    ("each number to the power of itself", "n^n", |k| (1..=k as i64).map(|n| (0..n).fold(Int::from(1), |p, _| &p * &Int::from(n))).collect()),
    ("the days of the months from January on, in a year that is not a leap year", "", |k| (0..k).map(|n| Int::from([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][n % 12])).collect()),
    ("the exponents of the Mersenne primes: 2 to this power, less 1, is a prime", "", |k| [2, 3, 5, 7, 13, 17, 19, 31, 61, 89, 107, 127, 521, 607, 1279].iter().take(k).map(|n| Int::from(*n)).collect()),
    ("the products of the first primes", "", |k| { let mut p = Int::from(1); those(k, prime).iter().map(|q| { p = &p * q; p.clone() }).collect() }),
];
fn by(k: usize, f: impl Fn(i64) -> i64) -> Vec<Int> {
    (1..=k as i64).map(|n| Int::from(f(n))).collect()
}
fn those(k: usize, f: impl Fn(i64) -> bool) -> Vec<Int> {
    (1..).filter(|n| f(*n)).take(k).map(Int::from).collect()
}
fn from(k: usize, first: &[i64], f: impl Fn(&[Int]) -> Int) -> Vec<Int> {
    let mut v: Vec<Int> = first.iter().map(|n| Int::from(*n)).collect();
    while v.len() < k { let x = f(&v); v.push(x) }
    v.truncate(k);
    v
}
fn prime(n: i64) -> bool {
    n > 1 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}
fn factorials(k: usize) -> Vec<Int> {
    let mut p = Int::from(1);
    (1..=k as i64).map(|n| { p = &p * &Int::from(n); p.clone() }).collect()
}
fn catalan(k: usize) -> Vec<Int> {
    let mut v = vec![Int::from(1)];
    while v.len() < k { let n = v.len(); let x = (0..n).fold(Int::from(0), |s, j| &s + &(&v[j] * &v[n - 1 - j])); v.push(x) }
    v.truncate(k);
    v
}
fn bell(k: usize) -> Vec<Int> {
    let (mut row, mut v) = (vec![Int::from(1)], vec![]);
    while v.len() < k {
        v.push(row[0].clone());
        let mut next = vec![row[row.len() - 1].clone()];
        for x in &row { let y = &next[next.len() - 1] + x; next.push(y) }
        row = next;
    }
    v
}
fn partitions(k: usize) -> Vec<Int> {
    let mut p = vec![Int::from(0); k + 1];
    p[0] = Int::from(1);
    for part in 1..=k { for n in part..=k { p[n] = &p[n] + &p[n - part] } }
    p[1..].to_vec()
}
fn look_and_say(k: usize) -> Vec<Int> {
    let (mut t, mut v) = (String::from("1"), vec![]);
    while v.len() < k {
        v.extend(Rat::parse(&t).map(|n| n.num().clone()));
        let c: Vec<char> = t.chars().collect();
        t = c.chunk_by(|a, b| a == b).map(|run| format!("{}{}", run.len(), run[0])).collect();
    }
    v
}
/// Which one it is, and at which of its terms the given ones begin. A few terms alone say little, so from later on in a
/// sequence they have to be more of them.
fn famous(v: &[Rat]) -> Option<(usize, usize)> {
    if v.len() < 4 || !v.iter().all(Rat::is_int) || v.len() > 25 { return None }
    let same = |a: &[Int]| a.iter().zip(v).all(|(a, b)| a == b.num());
    (0..FAMOUS.len()).find_map(|k| {
        let all = FAMOUS[k].2(v.len() + 12);
        (0..=12).find(|s| all.len() >= s + v.len() && (*s < 2 || v.len() >= 5) && same(&all[*s..s + v.len()])).map(|s| (s, k))
    })
}

// ---------- rules that are worked out from the terms ----------

fn plus(d: &Rat) -> String {
    if d.is_neg() { format!("minus {}", d.abs()) } else { format!("plus {d}") }
}
fn step(v: &[Rat]) -> Option<Rat> {
    let d = &v[1] - &v[0];
    v.windows(2).all(|w| &w[1] - &w[0] == d).then_some(d)
}
fn go(v: &[Rat], f: impl Fn(&[Rat]) -> Rat) -> Vec<Rat> {
    let mut w = v.to_vec();
    for _ in 0..MORE { let x = f(&w); w.push(x) }
    w.split_off(v.len())
}
fn arithmetic(v: &[Rat]) -> Option<Rule> {
    let d = step(v)?;
    let says = if d.is_zero() { "all terms are the same".to_string() } else { format!("each term is the one before {}", plus(&d)) };
    let c = &v[0] - &d;
    Some(Rule { says, next: go(v, |w| &w[w.len() - 1] + &d), formula: Some(format!("({d}) n + ({c})")) })
}
fn geometric(v: &[Rat]) -> Option<Rule> {
    if v.iter().any(Rat::is_zero) { return None }
    let q = &v[1] / &v[0];
    if !v.windows(2).all(|w| &w[1] / &w[0] == q) { return None }
    let says = if !q.is_int() && q.num().to_string() == "1" { format!("each term is the one before divided by {}", q.den()) } else { format!("each term is the one before times {q}") };
    Some(Rule { says, next: go(v, |w| &w[w.len() - 1] * &q), formula: Some(format!("({}) ({q})^(n - 1)", v[0])) })
}
fn known(v: &[Rat]) -> Option<Rule> {
    let (s, k) = famous(v)?;
    let all = FAMOUS[k].2(s + v.len() + MORE);
    let next: Vec<Rat> = all.get(s + v.len()..)?.iter().map(|n| Rat::from(n.clone())).collect();
    if next.is_empty() { return None }
    let says = if s == 0 { FAMOUS[k].0.to_string() } else { format!("{}, from number {} on", FAMOUS[k].0, s + 1) };
    let f = FAMOUS[k].1;
    Some(Rule { says, next, formula: (s == 0 && !f.is_empty()).then(|| f.to_string()) })
}
/// Constant differences of the second, third or fourth order; there has to be one more term than the rule needs.
fn polynomial(v: &[Rat]) -> Option<Rule> {
    let mut rows = vec![v.to_vec()];
    loop {
        let last = &rows[rows.len() - 1];
        if last.len() < 2 || rows.len() > 5 { return None }
        if last.iter().all(|x| *x == last[0]) { break }
        rows.push(last.windows(2).map(|w| &w[1] - &w[0]).collect());
    }
    let d = rows.len() - 1;
    if d < 2 { return None }
    let next = go(v, |w| {
        // The next term is a sum of the last ones with the signs of (1 - 1)^(d + 1)
        let (mut s, mut c) = (Rat::zero(), Rat::one());
        for k in 1..=d + 1 { c = &c * &Rat::frac((d + 2 - k) as i64, k as i64); s = &s + &(&(&c * &w[w.len() - k]) * &r(if k % 2 == 1 { 1 } else { -1 })) }
        s
    });
    let mut f = format!("({})", rows[0][0]);
    let mut b = String::from("1");
    for (k, row) in rows.iter().enumerate().skip(1) { b = format!("{b} (n - {k})/{k}"); f = format!("{f} + ({}) {b}", row[0]) }
    let steps = rows[1].iter().take(4).map(Rat::to_string).collect::<Vec<_>>().join(", ");
    let says = if d == 2 { format!("the steps from term to term are {steps}, ..., each {} {} than the last", rows[2][0].abs(), if rows[2][0].is_neg() { "less" } else { "more" }) } else { format!("the differences of the differences, taken {d} times, are always {}", rows[d][0]) };
    Some(Rule { says, next, formula: Some(f) })
}
/// a(n) = p a(n - 1) + q, with a factor that somebody would think of.
fn linear(v: &[Rat]) -> Option<Rule> {
    if v.len() < 4 { return None }
    let d = &v[1] - &v[0];
    if d.is_zero() { return None }
    let p = (&v[2] - &v[1]) / d;
    let q = &v[1] - &(&p * &v[0]);
    let small = |x: &Rat| x.num().to_string().len() < 5 && x.den().to_string().len() < 3;
    if p.is_zero() || !small(&p) || !small(&q) || !v.windows(2).all(|w| w[1] == &(&p * &w[0]) + &q) { return None }
    Some(Rule { says: format!("each term is {p} times the one before {}", plus(&q)), next: go(v, |w| &(&p * &w[w.len() - 1]) + &q), formula: None })
}
/// a(n) = p a(n - 1) + q a(n - 2).
fn two_back(v: &[Rat]) -> Option<Rule> {
    if v.len() < 5 { return None }
    let det = &(&v[1] * &v[1]) - &(&v[0] * &v[2]);
    if det.is_zero() { return None }
    let p = (&(&v[2] * &v[1]) - &(&v[0] * &v[3])) / det.clone();
    let q = (&(&v[1] * &v[3]) - &(&v[2] * &v[2])) / det;
    let small = |x: &Rat| x.is_int() && x.num().to_string().len() < 4;
    if !small(&p) || !small(&q) || !v.windows(3).all(|w| w[2] == &(&p * &w[1]) + &(&q * &w[0])) { return None }
    let says = if p.is_one() && q.is_one() { "each term is the sum of the two before it".into() } else { format!("each term is {p} times the one before {} times the one before that", plus(&q)) };
    Some(Rule { says, next: go(v, |w| &(&p * &w[w.len() - 1]) + &(&q * &w[w.len() - 2])), formula: None })
}
/// The factors from term to term go up by the same number: 2, 4, 12, 48 is times 2, 3, 4.
fn growing_factor(v: &[Rat]) -> Option<Rule> {
    if v.len() < 4 || v.iter().any(Rat::is_zero) { return None }
    let q: Vec<Rat> = v.windows(2).map(|w| &w[1] / &w[0]).collect();
    let d = step(&q).filter(|d| !d.is_zero())?;
    let last = q[q.len() - 1].clone();
    let n = v.len();
    let says = format!("the factors from term to term are {}, ...", q.iter().take(4).map(Rat::to_string).collect::<Vec<_>>().join(", "));
    Some(Rule { says, next: go(v, |w| &w[w.len() - 1] * &(&last + &(&d * &r((w.len() - n + 1) as i64)))), formula: None })
}
/// Two steps by turns, each of them seen twice: "plus 3, times 2".
fn by_turns(v: &[Rat]) -> Option<Rule> {
    if v.len() < 5 { return None }
    let part = |s: usize| -> Option<(bool, Rat)> {
        let w: Vec<(&Rat, &Rat)> = v.windows(2).skip(s).step_by(2).map(|w| (&w[0], &w[1])).collect();
        let d = w[0].1 - w[0].0;
        if w.iter().all(|(a, b)| *b - *a == d) { return Some((false, d)) }
        if w.iter().any(|(a, _)| a.is_zero()) { return None }
        let q = w[0].1 / w[0].0;
        w.iter().all(|(a, b)| *b / *a == q).then_some((true, q))
    };
    let two = [part(0)?, part(1)?];
    let word = |(t, x): &(bool, Rat)| if !t { plus(x) } else if !x.is_int() && x.num().to_string() == "1" { format!("divided by {}", x.den()) } else { format!("times {x}") };
    let next = go(v, |w| { let (t, x) = &two[(w.len() - 1) % 2]; let l = &w[w.len() - 1]; if *t { l * x } else { l + x } });
    Some(Rule { says: format!("by turns {} and {}", word(&two[0]), word(&two[1])), next, formula: None })
}
/// Two sequences that take turns: 1, 10, 2, 20, 3, 30.
fn two_in_one(v: &[Rat], deep: bool) -> Option<Rule> {
    if v.len() < 6 { return None }
    let part = |s: usize| v.iter().skip(s).step_by(2).cloned().collect::<Vec<_>>();
    let (a, b) = (part(0), part(1));
    let one = |w: &[Rat]| arithmetic(w).or_else(|| geometric(w)).or_else(|| if deep { known(w).or_else(|| polynomial(w)) } else { None });
    let (x, y) = (one(&a)?, one(&b)?);
    let (mut p, mut q) = (x.next.into_iter(), y.next.into_iter());
    let next = (0..MORE).map_while(|k| if (v.len() + k) % 2 == 0 { p.next() } else { q.next() }).collect();
    let show = |w: &[Rat]| w.iter().map(Rat::to_string).collect::<Vec<_>>().join(", ");
    Some(Rule { says: format!("two sequences that take turns: {}, ... ({}) and {}, ... ({})", show(&a), x.says, show(&b), y.says), next, formula: None })
}
/// The steps from term to term are themselves a sequence with a rule.
fn of_steps(v: &[Rat]) -> Option<Rule> {
    if v.len() < 5 { return None }
    let d: Vec<Rat> = v.windows(2).map(|w| &w[1] - &w[0]).collect();
    let x = geometric(&d).or_else(|| known(&d)).or_else(|| if d.len() > 4 { by_turns(&d) } else { None })?;
    let mut s = v[v.len() - 1].clone();
    let next = x.next.iter().map(|d| { s = &s + d; s.clone() }).collect();
    Some(Rule { says: format!("the steps from term to term are {}, ...: {}", d.iter().take(5).map(Rat::to_string).collect::<Vec<_>>().join(", "), x.says), next, formula: None })
}
/// a(n) = a(n - 1)^2 + c.
fn squared(v: &[Rat]) -> Option<Rule> {
    if v.len() < 4 { return None }
    let c = &v[1] - &(&v[0] * &v[0]);
    if v.windows(2).any(|w| w[1] != &(&w[0] * &w[0]) + &c) || v.iter().all(|x| x == &v[0]) { return None }
    let mut w = v[v.len() - 1].clone();
    let next = (0..3).map(|_| { w = &(&w * &w) + &c; w.clone() }).collect();
    Some(Rule { says: if c.is_zero() { "each term is the square of the one before".into() } else { format!("each term is the square of the one before {}", plus(&c)) }, next, formula: None })
}
/// a(n) = a(n - 1) + the sum of its digits.
fn digits(v: &[Rat]) -> Option<Rule> {
    if v.len() < 5 || !v.iter().all(|x| x.is_int() && !x.is_neg()) { return None }
    let up = |x: &Rat| x + &r(x.to_string().bytes().map(|b| i64::from(b - b'0')).sum());
    v.windows(2).all(|w| w[1] == up(&w[0])).then(|| Rule { says: "each term is the one before plus the sum of its digits".into(), next: go(v, |w| up(&w[w.len() - 1])), formula: None })
}
/// Above and below the line each has a rule of its own: 1/2, 3/4, 5/6.
fn fractions(v: &[Rat]) -> Option<Rule> {
    if v.len() < 4 || v.iter().filter(|x| !x.is_int()).count() + 1 < v.len() { return None }
    let part = |f: fn(&Rat) -> &Int| v.iter().map(|x| Rat::from(f(x).clone())).collect::<Vec<_>>();
    let one = |w: &[Rat]| arithmetic(w).or_else(|| geometric(w)).or_else(|| known(w)).or_else(|| polynomial(w));
    let (a, b) = (one(&part(Rat::num))?, one(&part(Rat::den))?);
    let next: Vec<Rat> = a.next.iter().zip(&b.next).map_while(|(a, b)| if b.is_zero() { None } else { Some(a / b) }).collect();
    if next.is_empty() { return None }
    Some(Rule { says: format!("above the line: {}; below it: {}", a.says, b.says), next, formula: None })
}
/// The same few terms again and again.
fn round(v: &[Rat]) -> Option<Rule> {
    let p = (2..=v.len() / 2).find(|p| (*p..v.len()).all(|k| v[k] == v[k - p]))?;
    let show = v[..p].iter().map(Rat::to_string).collect::<Vec<_>>().join(", ");
    Some(Rule { says: format!("{show} again and again"), next: (0..MORE).map(|k| v[(v.len() + k) % p].clone()).collect(), formula: None })
}
/// Every rule that gives all terms, the plainest first.
fn all(v: &[Rat]) -> Vec<Rule> {
    let mut o: Vec<Rule> = vec![];
    if step(v).is_some() { return arithmetic(v).into_iter().collect() }
    o.extend(geometric(v));
    o.extend(known(v));
    o.extend(round(v));
    if v.len() > 3 { o.extend(polynomial(v)) }
    for f in [linear, two_back, growing_factor, by_turns, of_steps, fractions, squared, digits] { o.extend(f(v)) }
    o.extend(two_in_one(v, true));
    // A rule that says the same in other words is no second one
    let mut k = 1;
    while k < o.len() { if o[..k].iter().any(|x| x.next.iter().zip(&o[k].next).all(|(a, b)| a == b)) { o.remove(k); } else { k += 1 } }
    o
}
fn found(cx: &mut Cx, e: &Expr) -> R<(Vec<Rat>, Vec<Rule>)> {
    let Some(v) = terms(e).filter(|v| v.len() > 2) else { return cx.refuse(No::Input, "Give at least three terms, whole numbers or fractions, as in 2, 6, 12, 20") };
    if v.iter().any(|x| x.num().to_string().len() > 60 || x.den().to_string().len() > 60) { return cx.refuse(No::Input, "Give terms with up to 60 digits") }
    cx.spend(20_000 * v.len() as u64)?;
    let o = all(&v);
    if o.is_empty() { return cx.refuse(No::Undefined, say!("Nothing that is tried here fits {e}: steps, factors, powers, primes, sums of the terms before, and some 25 sequences with a name. There may well be a rule all the same; more terms can help", e = said(e))) }
    Ok((v, o))
}
pub fn said(e: &Expr) -> String {
    e.args().iter().map(Expr::to_string).collect::<Vec<_>>().join(", ")
}
fn some(v: &[Rat], k: usize) -> String {
    v.iter().take(k).map(Rat::to_string).collect::<Vec<_>>().join(", ")
}
const GUESS: &str = "It is one rule that fits. Any other numbers could follow as well, by a rule that is harder to say";
fn others(cx: &mut Cx, o: &[Rule]) {
    cx.note(GUESS);
    if let Some(x) = o[1..].iter().find(|x| x.next.first() != o[0].next.first()) { cx.note(say!("Another one that fits: {says}. Then it goes on with {n}", says = x.says.as_str(), n = some(&x.next, 3))) }
}
/// The next terms by the plainest rule.
pub fn next(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[1].as_i64().filter(|k| (1..=MORE as i64).contains(k)) else { return cx.refuse(No::Input, "Ask for 1 to 12 terms") };
    let (_, o) = found(cx, &a[0])?;
    let k = k as usize;
    if o[0].next.len() < k { return cx.refuse(No::Unsupported, say!("Only {n} more are known or short enough to write down: {t}", n = o[0].next.len(), t = some(&o[0].next, MORE))) }
    cx.note(say!("By the rule: {says}. It goes on with {n}", says = o[0].says.as_str(), n = some(&o[0].next, k.max(4))));
    others(cx, &o);
    Ok(Out::Done(if k == 1 { Expr::rat(o[0].next[0].clone()) } else { list(&o[0].next[..k]) }))
}
pub fn rule(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, o) = found(cx, &a[0])?;
    let word = |t: &str, v: Expr| Expr::call("Rule", vec![Expr::str(t), v]);
    let mut v = vec![word("rule", Expr::str(o[0].says.as_str())), word("next", list(&o[0].next[..o[0].next.len().min(4)]))];
    if let Some(f) = o[0].formula.as_ref().and_then(|f| quod_expr::parse(f).ok()) {
        let named = f.any(&mut |t| ["Binomial", "Fibonacci", "Factorial"].iter().any(|h| t.head_name() == Some(h)));
        let f = cx.value(&if named { f } else { Expr::call("Expand", vec![f]) })?;
        v.push(word("term number n", f));
    }
    others(cx, &o);
    Ok(Out::Done(Expr::list(v)))
}

// ---------- letters ----------

/// Rows whose first letters people ask for.
const ROWS: [(&str, &str); 8] = [
    ("O T T F F S S E N T E T", "the first letters of One, Two, Three and so on"),
    ("F S T F F S S E N T", "the first letters of First, Second, Third and so on"),
    ("J F M A M J J A S O N D", "the first letters of the months"),
    ("M T W T F S S", "the first letters of the days from Monday on"),
    ("S M T W T F S", "the first letters of the days from Sunday on"),
    ("M V E M J S U N", "the first letters of the planets, from the Sun outwards"),
    ("R O Y G B I V", "the first letters of the colours of the rainbow"),
    ("Q W E R T Y U I O P", "the upper row of an English keyboard"),
];
fn letters(t: &str) -> Option<Vec<char>> {
    let t = t.trim().trim_end_matches(['.', '…', '?', '_', ',', ' ']);
    let v: Vec<&str> = t.split(|c: char| c == ',' || c == ' ').filter(|w| !w.is_empty()).collect();
    if v.len() < 3 || v.len() > 26 || !v.iter().all(|w| w.len() == 1 && w.as_bytes()[0].is_ascii_alphabetic()) { return None }
    Some(v.iter().map(|w| w.as_bytes()[0].to_ascii_uppercase() as char).collect())
}
pub fn read_letters(t: &str) -> Option<Expr> {
    letters(t).map(|v| Expr::str(v.iter().map(char::to_string).collect::<Vec<_>>().join(", ")))
}
pub fn is_letters(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| letters(t).is_some())
}
pub fn next_letter(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].as_str().and_then(letters).unwrap_or_default();
    let fits = |row: &str| { let row: Vec<char> = row.chars().filter(|c| *c != ' ').collect(); (row.len() > v.len() && row[..v.len()] == v[..]).then(|| row[v.len()..].to_vec()) };
    if let Some((rest, why)) = ROWS.iter().find_map(|(row, why)| Some((fits(row)?, *why))).filter(|_| v.len() > 3 || !v.windows(2).all(|w| w[0] < w[1])) {
        cx.note(say!("They are {why}", why));
        cx.note(GUESS);
        return Ok(Out::Done(Expr::str(rest[0].to_string())));
    }
    let places: Vec<Rat> = v.iter().map(|c| r(*c as i64 - 64)).collect();
    let o = all(&places);
    let Some((x, n)) = o.iter().find_map(|x| x.next.first().and_then(Rat::to_i64).map(|n| (x, n))) else { return cx.refuse(No::Undefined, "Nothing that is tried here fits these letters: steps in the alphabet, months, days, numbers, planets, colours and the keyboard") };
    // After Z comes A again
    let at = |n: i64| char::from(b'A' + (n - 1).rem_euclid(26) as u8).to_string();
    cx.note(say!("As places in the alphabet they are {p}: {says}", p = some(&places, 26), says = x.says.as_str()));
    cx.note(GUESS);
    Ok(Out::Done(Expr::str(at(n))))
}
