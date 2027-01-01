//! Numbers up to a limit that a divisor divides, and rules for a row of numbers: found from the first ones, which is a guess and
//! is called so, or tried against a formula, which can prove it.
use crate::ways::{choose, done, int, text, whole, wholes};
use quod_area::{fold, say, Basis, Cx, No, Out, R};
use quod_expr::{parse, Expr};
use quod_num::{Int, Rat};

pub fn is_divisors(e: &Expr) -> bool {
    wholes(e).is_some_and(|v| (1..=12).contains(&v.len()) && v.iter().all(|n| (1..=1_000_000_000).contains(n)))
}
/// 3 or 5; 2, 3 and 7
pub fn read_divisors(t: &str) -> Option<Expr> {
    let v = t.replace(" or ", ",").replace(" and ", ",").replace(" nor ", ",").split(',').map(|w| crate::read::number(w).map(Expr::from)).collect::<Option<Vec<_>>>()?;
    (v.len() > 1).then(|| Expr::list(v))
}
pub fn is_how(e: &Expr) -> bool {
    matches!(e.as_str(), Some("any" | "all" | "none"))
}
fn lcm(a: i64, b: i64) -> i64 {
    let gcd = |mut a: i64, mut b: i64| { while b > 0 { (a, b) = (b, a % b) } a };
    (a / gcd(a, b)).checked_mul(b).unwrap_or(i64::MAX)
}
/// How many from 1 to n are divisible by at least one of them: added singly, taken away in pairs, and so on.
fn some(n: i64, by: &[i64]) -> i64 {
    (1..1u32 << by.len()).map(|s| {
        let m = by.iter().enumerate().filter(|(k, _)| s >> k & 1 == 1).fold(1, |m, (_, d)| lcm(m, *d));
        if s.count_ones() % 2 == 1 { n / m } else { -(n / m) }
    }).sum()
}
/// From 1 to n: divisible by one of `by`, by all or by none, and by none of `but`.
pub fn divisible(n: i64, by: &[i64], how: &str, but: &[i64]) -> i64 {
    let most = by.iter().fold(1, |m, d| lcm(m, *d));
    let clean = |n: i64, m: i64| n / m - some(n, &but.iter().map(|d| lcm(m, *d)).collect::<Vec<_>>());
    match how { "all" => clean(n, most), "none" => n - some(n, &[by, but].concat()), _ => some(n, &[by, but].concat()) - some(n, but) }
}
pub fn divisible_count(cx: &mut Cx, a: &[Expr]) -> R {
    let (hi, lo) = (whole(cx, &a[0], 0, 1_000_000_000_000_000, "The last number")?, whole(cx, &a[4], 1, 1_000_000_000_000_000, "The first number")?);
    let (by, how, but) = (wholes(&a[1]).unwrap_or_default(), a[2].as_str().unwrap_or("any"), wholes(&a[3]).unwrap_or_default());
    if lo > hi { return cx.refuse(No::Input, "The first number has to be the smaller one") }
    let r = divisible(hi, &by, how, &but) - divisible(lo - 1, &by, how, &but);
    if let ([p, q], "any" | "none", [], 1) = (&by[..], how, &but[..], lo) {
        cx.step("CountEach", text(format!("divisible by {p}: {}, by {q}: {}", hi / p, hi / q)), Expr::from(hi / p + hi / q));
        cx.step("TakeTwice", text(format!("divisible by both, that is by {}: {}", lcm(*p, *q), hi / lcm(*p, *q))), Expr::from(some(hi, &by)));
        if how == "none" { cx.step("TheOthers", text(format!("{hi} - {}", some(hi, &by))), Expr::from(r)) }
    }
    if by.len() > 1 { cx.note(match how { "all" => "Counted is what all of these numbers divide", "none" => "Counted is what none of these numbers divides", _ => "Counted is what at least one of these numbers divides" }) }
    cx.note(say!("Counted are the whole numbers from {lo} to {hi}, both ends with them", lo, hi));
    done(Expr::from(r))
}

// ---------- a rule from the first numbers ----------
type M = Vec<Vec<Rat>>;
/// The solution of a linear system that has exactly one, by elimination with fractions.
fn solve(mut m: M) -> Option<Vec<Rat>> {
    let cols = m.first()?.len() - 1;
    for c in 0..cols {
        let p = (c..m.len()).find(|r| !m[*r][c].is_zero())?;
        m.swap(c, p);
        let lead = m[c][c].clone();
        m[c].iter_mut().for_each(|x| *x = &*x / &lead);
        for r in (0..m.len()).filter(|r| *r != c) {
            let f = m[r][c].clone();
            if f.is_zero() { continue }
            for k in c..=cols { let d = &f * &m[c][k]; m[r][k] = &m[r][k] - &d }
        }
    }
    if m[cols..].iter().any(|r| !r[cols].is_zero()) { return None }
    Some(m[..cols].iter().map(|r| r[cols].clone()).collect())
}
/// a[n] == sum of p_j(n) a[n - j] + p_0(n), with the leading factor l(n): `order` numbers before, polynomials up to `degree`, a
/// part without a if `free`, and whether a[n] itself has a factor that changes with n.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Form { order: usize, degree: usize, free: bool, lead: bool }
#[derive(Clone, Debug)]
pub struct Found { form: Form, c: Vec<Rat>, spare: usize }
fn row(f: Form, v: &[Rat], k: usize, first: i64) -> Vec<Rat> {
    let n = Rat::from(first + k as i64);
    let powers: Vec<Rat> = (0..=f.degree).map(|d| n.pow(d as i64)).collect();
    let mut r = vec![];
    for j in 1..=f.order { r.extend(powers.iter().map(|p| p * &v[k - j])) }
    if f.free { r.extend(powers.iter().cloned()) }
    // The factor of a[n] is l0 + l1 n + ... + n^degree; all but its last term are brought to the other side
    if f.lead { r.extend(powers[..f.degree].iter().map(|p| -&(p * &v[k]))) }
    r.push(if f.lead { &powers[f.degree] * &v[k] } else { v[k].clone() });
    r
}
pub fn guess(v: &[Rat], first: i64) -> Option<Found> {
    let mut forms = vec![];
    for degree in 0..4 { for order in 1..6 { for free in [false, true] { for lead in [false, true] { if !lead || degree > 0 { forms.push(Form { order, degree, free, lead }) } } } } }
    let unknown = |f: Form| (f.order + f.free as usize) * (f.degree + 1) + f.lead as usize * f.degree;
    forms.sort_by_key(|f| (unknown(*f), f.degree));
    forms.into_iter().find_map(|form| {
        // Two equations more than there are unknowns have to agree, or nothing speaks for the rule
        let spare = v.len().checked_sub(form.order)?.checked_sub(unknown(form)).filter(|s| *s >= 2)?;
        let c = solve((form.order..v.len()).map(|k| row(form, v, k, first)).collect())?;
        Some(Found { form, c, spare })
    })
}
impl Found {
    fn poly(&self, c: &[Rat]) -> Expr {
        Expr::call("Plus", c.iter().enumerate().filter(|(_, x)| !x.is_zero()).map(|(d, x)| Expr::call("Times", vec![Expr::rat(x.clone()), Expr::call("Power", vec![Expr::sym("n"), Expr::from(d as i64)])])).collect())
    }
    fn part(&self, j: usize) -> &[Rat] {
        let w = self.form.degree + 1;
        &self.c[j * w..(j + 1) * w]
    }
    fn lead(&self) -> Vec<Rat> {
        self.c[(self.form.order + self.form.free as usize) * (self.form.degree + 1)..].iter().cloned().chain([Rat::from(1)]).collect()
    }
    /// Multiplied so that only whole numbers stand in it.
    fn equation(&self) -> Expr {
        let all = self.c.iter().fold(Int::ONE, |m, x| m.lcm(x.den()));
        let by = |e: Expr| Expr::call("Times", vec![Expr::int(all.clone()), e]);
        let a = |j: usize| Expr::call("a", vec![Expr::call("Plus", vec![Expr::sym("n"), Expr::from(-(j as i64))])]);
        let mut right: Vec<Expr> = (1..=self.form.order).filter(|j| self.part(j - 1).iter().any(|x| !x.is_zero())).map(|j| Expr::call("Times", vec![Expr::call("Factor", vec![by(self.poly(self.part(j - 1)))]), a(j)])).collect();
        if self.form.free { right.push(by(self.poly(self.part(self.form.order)))) }
        let left = if self.form.lead { Expr::call("Factor", vec![by(self.poly(&self.lead()))]) } else { Expr::int(all.clone()) };
        Expr::call("Equal", vec![Expr::call("Times", vec![left, Expr::call("a", vec![Expr::sym("n")])]), Expr::call("Plus", right)])
    }
    fn next(&self, v: &mut Vec<Rat>, first: i64) -> bool {
        let k = v.len();
        let n = Rat::from(first + k as i64);
        let poly = |c: &[Rat]| c.iter().enumerate().fold(Rat::from(0), |s, (d, x)| &s + &(x * &n.pow(d as i64)));
        let mut s = (1..=self.form.order).fold(Rat::from(0), |s, j| &s + &(&poly(self.part(j - 1)) * &v[k - j]));
        if self.form.free { s = &s + &poly(self.part(self.form.order)) }
        if self.form.lead { let l = poly(&self.lead()); if l.is_zero() { return false } s = &s / &l }
        v.push(s);
        true
    }
}
/// Rows that count something, with their rule: a row of a few numbers can only be recognised, not found out.
type Known = (&'static str, &'static str, i64, fn(usize) -> Vec<Int>);
fn grown(k: usize, start: &[i64], f: fn(i64, &[Int]) -> Int) -> Vec<Int> {
    let mut v: Vec<Int> = start.iter().map(|x| int(*x)).collect();
    while v.len() < k { v.push(f(v.len() as i64, &v)) }
    v.truncate(k);
    v
}
pub const KNOWN: &[Known] = &[
    ("the central Delannoy numbers: ways of a king from corner to corner of a board, never backwards", "n a[n] == 3 (2 n - 1) a[n - 1] - (n - 1) a[n - 2]", 0, |k| grown(k, &[1, 3], |n, v| &(&(&int(3 * (2 * n - 1)) * &v[v.len() - 1]) - &(&int(n - 1) * &v[v.len() - 2])) / &int(n))),
    ("the Catalan numbers: pairs of brackets, or ways under a diagonal", "(n + 1) a[n] == 2 (2 n - 1) a[n - 1]", 0, |k| grown(k, &[1], |n, v| &(&int(2 * (2 * n - 1)) * &v[v.len() - 1]) / &int(n + 1))),
    ("the middle numbers of Pascal's triangle", "n a[n] == 2 (2 n - 1) a[n - 1]", 0, |k| (0..k as i64).map(|n| choose(2 * n, n)).collect()),
    ("the Motzkin numbers: ways to join points on a circle by chords that do not cross", "(n + 2) a[n] == (2 n + 1) a[n - 1] + 3 (n - 1) a[n - 2]", 0, |k| grown(k, &[1, 1], |n, v| &(&(&int(2 * n + 1) * &v[v.len() - 1]) + &(&int(3 * (n - 1)) * &v[v.len() - 2])) / &int(n + 2))),
    ("the large Schroeder numbers: ways of a king that stays under the diagonal", "(n + 1) a[n] == 3 (2 n - 1) a[n - 1] - (n - 2) a[n - 2]", 0, |k| grown(k, &[1, 2], |n, v| &(&(&int(3 * (2 * n - 1)) * &v[v.len() - 1]) - &(&int(n - 2) * &v[v.len() - 2])) / &int(n + 1))),
    ("orders in which nothing stays in its place", "a[n] == (n - 1) (a[n - 1] + a[n - 2])", 0, |k| (0..k as i64).map(crate::ways::moved).collect()),
    ("the factorials", "a[n] == n a[n - 1]", 0, |k| (0..k as i64).map(crate::ways::factorial).collect()),
];
fn known(v: &[Rat]) -> Option<(&'static Known, i64)> {
    KNOWN.iter().find_map(|w| {
        let all = (w.3)(v.len() + 2);
        (0..3).find(|k| all[*k as usize..].iter().zip(v).all(|(a, b)| Rat::from(a.clone()) == *b)).map(|k| (w, k))
    })
}
pub fn terms(e: &Expr) -> Option<Vec<Rat>> {
    if !e.is_list() || !(3..=60).contains(&e.len()) { return None }
    (0..e.len()).map(|k| e.at(k)?.as_rat()).collect()
}
pub fn is_terms(e: &Expr) -> bool {
    terms(e).is_some()
}
pub fn read_terms(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches(['{', '}']).trim_end_matches("...").trim_end_matches('…').replace(',', " ");
    t.split_whitespace().map(|w| Rat::parse(w).map(Expr::rat)).collect::<Option<Vec<_>>>().map(Expr::list).filter(is_terms)
}
const GUESS: &str = "This is a guess: a finite row of numbers never proves its rule. To prove it, a formula or a reason for the numbers is needed";
pub fn find(cx: &mut Cx, a: &[Expr]) -> R {
    let v = terms(&a[0]).unwrap_or_default();
    let first = whole(cx, &a[1], -1000, 1000, "The number of the first place")?;
    cx.spend(v.len() as u64 * 20_000)?;
    cx.rests_on(Basis::Sampled);
    if let Some(f) = guess(&v, first) {
        cx.note(GUESS);
        cx.note(say!("Found from {k} numbers; the first one is a[{first}]. {s} of them were not needed to find the rule, and agree with it", k = v.len(), first, s = f.spare));
        let e = cx.value(&f.equation())?;
        return done(e);
    }
    let Some((w, k)) = known(&v) else {
        return cx.refuse(No::Undefined, say!("No simple rule fits these {n} numbers with enough of them left over to speak for it. More numbers may help", n = v.len()));
    };
    cx.note(GUESS);
    cx.note(say!("These {n} numbers are too few to find a rule from them alone. They are recognised as {w}. Here the first number is a[{k}]", n = v.len(), w = w.0, k = w.2 + k));
    done(parse(w.1).unwrap_or(Expr::sym("n")))
}
pub fn next(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = terms(&a[0]).unwrap_or_default();
    let more = whole(cx, &a[1], 1, 100, "How many numbers follow")?;
    let had = v.len();
    cx.spend(20_000 * had as u64)?;
    cx.rests_on(Basis::Sampled);
    if let Some(f) = guess(&v, 0) {
        for _ in 0..more { if !f.next(&mut v, 0) { break } }
    } else if let Some((w, k)) = known(&v) {
        v = (w.3)(had + k as usize + more as usize)[k as usize..].iter().map(|x| Rat::from(x.clone())).collect();
    } else { return cx.refuse(No::Undefined, "No simple rule fits these numbers with enough of them left over to speak for it") }
    cx.note(GUESS);
    done(Expr::list(v[had..].iter().cloned().map(Expr::rat).collect()))
}

// ---------- a rule against a formula ----------
/// "a(n) = 2 a(n-1) + 1" as an equation with a[n].
pub fn read_rule(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    if !t.contains("a(n") && !t.contains("a[n") && !t.contains("a_n") { return None }
    let mut out = String::new();
    let b: Vec<char> = t.replace("a_{", "a(").replace("}", ")").replace("a_n", "a(n)").chars().collect();
    let mut open = vec![];
    for (k, c) in b.iter().enumerate() {
        match c {
            '(' => { let call = k > 0 && b[k - 1] == 'a' && (k < 2 || !b[k - 2].is_alphanumeric()); open.push(call); out.push(if call { '[' } else { '(' }) }
            ')' => out.push(if open.pop()? { ']' } else { ')' }),
            '=' if !(k > 0 && b[k - 1] == '=') => out.push_str(if b.get(k + 1) == Some(&'=') { "=" } else { "==" }),
            // "2a(n-1)" is a product
            'a' if k > 0 && (b[k - 1].is_ascii_digit() || b[k - 1] == 'n') => out.push_str(" a"),
            c => out.push(*c),
        }
    }
    parse(&out).ok().filter(is_rule)
}
fn places(e: &Expr, v: &mut Vec<Expr>) {
    if let Some(a) = e.args_of("a") { v.extend(a.iter().cloned()) }
    e.args().iter().for_each(|x| places(x, v));
}
pub fn is_rule(e: &Expr) -> bool {
    let mut v = vec![];
    places(e, &mut v);
    e.args_of("Equal").is_some_and(|a| a.len() == 2) && v.len() > 1 && v.iter().all(|x| x.contains(&Expr::sym("n")))
}
pub fn said_rule(e: &Expr) -> String {
    let [l, r] = e.args() else { return e.to_string() };
    format!("{l} = {r}").replace('[', "(").replace(']', ")")
}
fn put(e: &Expr, f: &Expr) -> Expr {
    let n = Expr::sym("n");
    if let Some([at]) = e.args_of("a") { return f.subst_raw(&n, at) }
    if e.is_atom() { e.clone() } else { Expr::apply(e.head().clone(), e.args().iter().map(|x| put(x, f)).collect()) }
}
pub fn holds(cx: &mut Cx, a: &[Expr]) -> R {
    let n = Expr::sym("n");
    let mut at = vec![];
    places(&a[1], &mut at);
    let Some(sides) = a[1].args_of("Equal").filter(|_| is_rule(&a[1])) else { return cx.refuse(No::Input, "The rule is an equation for a(n), as in a(n) = 2 a(n-1) + 1") };
    let (l, r) = (put(&sides[0], &a[0]), put(&sides[1], &a[0]));
    // The first places where all of them are 0 or more
    for k in 0..12i64 {
        let k = Expr::from(k);
        let mut inside = true;
        for p in &at { inside &= cx.value(&p.subst_raw(&n, &k))?.as_i64().is_some_and(|x| x >= 0) }
        if !inside { continue }
        let two = [&l, &r].map(|e| e.subst_raw(&n, &k));
        let (Some(x), Some(y)) = (cx.quietly(&two[0], 100_000)?, cx.quietly(&two[1], 100_000)?) else { continue };
        if x.as_rat().zip(y.as_rat()).is_some_and(|(x, y)| x != y) {
            cx.note(say!("For n = {k} the left side is {x} and the right side {y}", k, x, y));
            return done(Expr::bool(false));
        }
    }
    let gap = Expr::call("Plus", vec![l.clone(), Expr::call("Times", vec![Expr::from(-1), r.clone()])]);
    let gap = cx.value(&Expr::call("FullSimplify", vec![Expr::call("Expand", vec![gap])]))?;
    if gap.is_int(0) {
        cx.step("PutFormulaIn", Expr::call("HoldForm", vec![a[1].clone()]), Expr::call("HoldForm", vec![Expr::call("Equal", vec![l, r])]));
        cx.note("The formula was put into the rule, and both sides are the same for every n. That is a proof, not a test with a few numbers");
        cx.note("The rule fixes the numbers only together with the first of them");
        return done(Expr::bool(true));
    }
    cx.refuse(No::Undefined, "The first numbers fit, but the two sides could not be shown to be the same for every n")
}
/// The proof file for a formula: the rule as an identity. With n in an exponent it is a sentence about natural numbers, and n begins
/// where every place of the rule is 0 or more
pub fn proof(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(sides) = a[1].args_of("Equal").filter(|_| is_rule(&a[1])) else { return cx.refuse(No::Input, "The rule is an equation for a(n), as in a(n) = 2 a(n-1) + 1") };
    let n = Expr::sym("n");
    let above = |t: &Expr| matches!(t.head_name(), Some("Factorial")) || t.args_of("Power").is_some_and(|p| p[1].contains(&n));
    if !a[0].any(&mut |t| above(t)) { return Ok(Out::Eval(Expr::call("IdentityCertificate", vec![put(&sides[0], &a[0]), put(&sides[1], &a[0])]))) }
    let (mut at, mut by) = (vec![], vec![]);
    places(&a[1], &mut at);
    for p in &at {
        let gap = Expr::call("Plus", vec![p.clone(), Expr::call("Times", vec![Expr::from(-1), n.clone()])]);
        let Some(k) = cx.value(&gap)?.as_i64().filter(|k| k.abs() < 100) else { return cx.refuse(No::Unsupported, "A proof file is written for rules with a(n), a(n-1), a(n+1) and the like") };
        by.push((p.clone(), k));
    }
    let start = by.iter().map(|b| -b.1).max().unwrap_or(0).max(0);
    let later = |k: i64| if k == 0 { n.clone() } else { Expr::call("Plus", vec![n.clone(), Expr::from(k)]) };
    fn moved(e: &Expr, f: &Expr, by: &[(Expr, i64)], start: i64, later: &dyn Fn(i64) -> Expr) -> Expr {
        let n = Expr::sym("n");
        if let Some([at]) = e.args_of("a") { return by.iter().find(|b| b.0 == *at).map_or(e.clone(), |b| f.subst_raw(&n, &later(b.1 + start))) }
        if *e == n { return later(start) }
        if e.is_atom() { e.clone() } else { Expr::apply(e.head().clone(), e.args().iter().map(|x| moved(x, f, by, start, later)).collect()) }
    }
    let [l, r] = [0, 1].map(|k| moved(&sides[k], &a[0], &by, start, &later));
    Ok(Out::Eval(Expr::call("StatementCertificate", vec![Expr::str(&format!("{l} = {r} for every natural number n"))])))
}
