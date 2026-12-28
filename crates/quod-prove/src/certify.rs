//! Certificates: a result together with the proof file that shows it. A search that is hard, as for the factors of n - 1, is
//! done here; the file has only what a reader needs to check it.
use crate::logic::*;
use crate::statement::{list, Claim, Letter, Rel, Sort, Statement, Values};
use crate::term::*;
use crate::ways::{algebra::{Atoms, Ideal}, Prover};
use crate::worked::Steps;
use crate::write::{questions, Book, Fact, Writer};
use crate::{accept, settle, solved, with_numbers, File, Judged, Outcome};
use quod_expr::Expr;
use quod_num::{prime, Int, Rat};
use quod_poly::Poly;
use std::collections::HashMap;
use std::sync::Arc;

type Made = Result<(String, File), String>;
/// `Certificate["what it says", {notes}, "the file"]` for a request such as `List["prime", 97]`. A text that is a file already gets
/// `List["lean", file]` as Lean and `List["check", file]` as what the checker says about it.
pub fn answer(e: &Expr) -> Result<Expr, String> {
    let a = e.args();
    let what = a.first().and_then(Expr::as_str).unwrap_or("");
    let of = |k: usize| a.get(k).cloned().ok_or_else(|| "Something is missing in this question.".to_string());
    let text = |e: &Expr| e.as_str().map(str::to_string).ok_or_else(|| "This is no proof file.".to_string());
    let (says, f) = match what {
        "lean" => return crate::lean::lean(&text(&of(1)?)?).map(|t| Expr::str(&t)).ok_or_else(|| "This file cannot be written for Lean.".into()),
        "check" => return check(&text(&of(1)?)?),
        "says" => statement(&text(&of(1)?)?)?,
        "prime" => prime_file(&int(&of(1)?)?)?,
        "factors" => factors(&int(&of(1)?)?)?,
        "gcd" => gcd(&int(&of(1)?)?, &int(&of(2)?)?)?,
        "gcd is" => { let (g, a, b) = (int(&of(1)?)?, int(&of(2)?)?, int(&of(3)?)?); let c = gcd(&a, &b)?; if !c.0.starts_with(&format!("{g} is ")) { return Err(format!("This is false: {}.", c.0)) } c }
        "same" => same(&of(1)?, &of(2)?)?,
        "ideal" => ideal(&of(1)?, of(2)?.args())?,
        "squares" => squares(&of(1)?)?,
        "derivative" => derivative(&of(1)?, &of(2)?, &of(3)?)?,
        "sum" => sum(&of(1)?, &of(2)?, &of(3)?, &of(4)?)?,
        "limit" => limit(&of(1)?, &of(2)?, &of(3)?, a.get(4)).map(|(_, s, f)| (s, f))?,
        "always true" => crate::truths::always(&of(1)?)?,
        "solutions" => solutions(&of(1)?, &of(2)?, &of(3)?)?,
        "balance" => balance(&fraction(&of(1)?)?, &fraction(&of(2)?)?, times_of(&of(3)?)?, &fraction(&of(4)?)?, a.get(5).map(fraction).transpose()?)?,
        "at least once" => at_least_once(&fraction(&of(1)?)?, times_of(&of(2)?)?)?,
        "birthdays" => birthdays(times_of(&of(1)?)?)?,
        "mean" => mean(&of(1)?.args().iter().map(fraction).collect::<Result<Vec<_>, _>>()?, a.get(2).map(fraction).transpose()?)?,
        _ => return Err("There is no certificate of this kind.".into()),
    };
    Ok(Expr::call("Certificate", vec![Expr::str(&says), Expr::call("List", f.notes.iter().map(|n| Expr::str(n)).collect()), Expr::str(&f.text)]))
}
/// What the checker says about a file that somebody gives
fn check(t: &str) -> Result<Expr, String> {
    Ok(Expr::str(&match quod_proof::check(t, &quod_proof::Limits::default()) {
        Ok(s) => s.iter().map(|s| s.to_string()).collect::<Vec<_>>().join("\n\n"),
        Err(e) => format!("REFUSED in line {}. This file proves nothing. {}", e.line, e),
    }))
}
fn statement(t: &str) -> Made {
    let j = crate::judge(t).ok_or("This statement was not understood.")?;
    of_judged(j, t)
}
fn of_judged(j: Judged, t: &str) -> Made {
    let reading = if j.reading.is_empty() { t.to_string() } else { j.reading };
    match j.outcome {
        Outcome::Proved(f) | Outcome::TrueIf(_, f) => Ok((reading, f)),
        Outcome::Shown(v, Some(f)) => Ok((format!("{reading}: {}", list(&v.iter().map(|(n, r)| format!("{n} = {r}")).collect::<Vec<_>>())), f)),
        Outcome::False(v, _) => Err(format!("This is false{}, so there is no certificate for it.", if v.is_empty() { String::new() } else { format!(" for {}", v.iter().map(|(n, r)| format!("{n} = {r}")).collect::<Vec<_>>().join(", ")) })),
        Outcome::Refuted(..) => Err("This is false, so there is no certificate for it.".into()),
        Outcome::CannotTell(m) => Err(format!("No proof was found. {m}")),
        _ => Err("No proof was found.".into()),
    }
}
/// That equations hold for these values and for no others. `solved`: a list of solutions, each a list of values in the order of the letters
fn solutions(equations: &Expr, letters: &Expr, solved: &Expr) -> Made {
    let hard = || "A certificate needs equations with +, -, * and /, and solutions that are fractions.".to_string();
    let names: Vec<Arc<str>> = letters.args().iter().map(|x| x.as_sym().map(|s| s.name().into())).collect::<Option<_>>().ok_or_else(hard)?;
    let both = |mut v: Vec<Claim>| if v.len() == 1 { v.remove(0) } else { Claim::And(v) };
    let all = both(equations.args().iter().map(|e| e.args_of("Equal").filter(|a| a.len() == 2).map(|a| Claim::Rel(Rel::Eq, a[0].clone(), a[1].clone()))).collect::<Option<Vec<_>>>().filter(|v| !v.is_empty()).ok_or_else(hard)?);
    let mut ways = vec![];
    for s in solved.args() {
        let v: Vec<Claim> = names.iter().zip(s.args()).map(|(n, v)| Some(Claim::Rel(Rel::Eq, Expr::sym(n), Expr::rat(v.as_rat()?)))).collect::<Option<_>>().ok_or_else(hard)?;
        if v.len() != names.len() { return Err(hard()) }
        // "If x is not 1, then ... if and only if x = 1" would be proved, and 1 is no solution of what has no value there
        let at: Values = names.iter().zip(s.args()).filter_map(|(n, v)| Some((n.clone(), v.as_rat()?))).collect();
        if all.holds(&at).is_none() { return Err(format!("For {} one side has no value, so this is no solution.", list(&names.iter().zip(s.args()).map(|(n, v)| format!("{n} = {v}")).collect::<Vec<_>>()))) }
        ways.push(both(v));
    }
    let claim = match ways.len() { 0 => Claim::Not(Box::new(all)), 1 => Claim::Iff(Box::new(all), Box::new(ways.remove(0))), _ => Claim::Iff(Box::new(all), Box::new(Claim::Or(ways))) };
    let s = Statement { there: false, letters: names.into_iter().map(|name| Letter { name, sort: Sort::Real }).collect(), given: vec![], added: 0, claim };
    of_judged(settle(s, true), "")
}
/// 0.05 means 5/100, as it is written
fn fraction(e: &Expr) -> Result<Rat, String> { e.as_rat().or_else(|| if e.is_number() { Rat::parse(&e.to_string()) } else { None }).ok_or_else(|| format!("{e} is not an exact number.")) }
fn times_of(e: &Expr) -> Result<u32, String> { e.as_i64().filter(|n| (1..=120).contains(n)).map(|n| n as u32).ok_or_else(|| "These files are written for 1 to 120 steps.".into()) }
/// As people read a number: 1157.625, or a fraction where the decimals never end, or `about` where they are too many
fn shown(r: &Rat) -> String {
    let t = (0..=8).find_map(|k| { let ten = Rat::from(10i64.pow(k)); let v = r * &ten; v.is_int().then(|| in_decimals(v.num(), k as usize)) });
    t.unwrap_or_else(|| if r.den().bits() < 24 { r.to_string() } else { format!("about {}", rounded(r, if r.abs() < Rat::one() { 6 } else { 2 })) })
}
fn in_decimals(v: &Int, k: usize) -> String {
    let d = format!("{:0>w$}", v.abs().to_string(), w = k + 1);
    let (a, b) = d.split_at(d.len() - k);
    format!("{}{a}{}{b}", if v.is_neg() { "-" } else { "" }, if k > 0 { "." } else { "" })
}
/// Halves go away from 0
fn rounded(r: &Rat, k: usize) -> String {
    let v = &(&r.abs() * &Rat::from(10i64.pow(k as u32))) + &Rat::frac(1, 2);
    in_decimals(&if r.is_neg() { -v.floor() } else { v.floor() }, k)
}
/// The steps one below the other, the ones in the middle of a long row left out
fn rows(s: &Steps, line: impl Fn(u32, &Rat) -> String) -> Vec<String> {
    let mut out = vec![];
    for j in 1..=s.n {
        if s.n <= 12 || j <= 5 || j + 3 > s.n { out.push(line(j, &Steps { n: j, ..s.clone() }.value())) } else if j == 6 { out.push("... and so on. The file has every step.".into()) }
    }
    out
}
fn balance(start: &Rat, rate: &Rat, n: u32, paid: &Rat, claimed: Option<Rat>) -> Made {
    let s = Steps { first: start.clone(), slope: Rat::zero(), level: &Rat::one() + rate, more: paid.clone(), n };
    let (v, years) = (s.value(), if n == 1 { "1 year".to_string() } else { format!("{n} years") });
    let percent = shown(&(rate * &Rat::from(100)));
    let says = format!("{} at {percent}% a year{} is {} after {years}", shown(start), if paid.is_zero() { String::new() } else if paid.is_neg() { format!(", with {} taken out at the end of every year,", shown(&paid.abs())) } else { format!(", with {} paid in at the end of every year,", shown(paid)) }, shown(&v));
    // A claim is right to the decimals that it has
    if let Some(c) = claimed {
        let k = (0..=8).find(|k| (&c * &Rat::from(10i64.pow(*k))).is_int()).ok_or("This claim has too many decimals.")?;
        if rounded(&v, k as usize) != in_decimals((&c * &Rat::from(10i64.pow(k))).num(), k as usize) { return Err(format!("This is false: {says}.")) }
    }
    let mut notes = vec![format!("What is supposed: the balance f begins with f(0) = {}, and f(k + 1) = {} · f(k){}. That is interest once a year, and nothing is rounded on the way.", shown(start), shown(&s.level), if paid.is_zero() { String::new() } else if paid.is_neg() { format!(" - {}", shown(&paid.abs())) } else { format!(" + {}", shown(paid)) })];
    notes.extend(rows(&s, |j, v| format!("After year {j}: {}", shown(v))));
    s.file("a balance with interest", false, notes).map(|f| (says, f)).ok_or_else(|| "The numbers get too long for a file.".into())
}
fn at_least_once(p: &Rat, n: u32) -> Made {
    if p.is_neg() || *p > Rat::one() { return Err("A chance is a number from 0 to 1.".into()) }
    let s = Steps { first: Rat::one(), slope: Rat::zero(), level: &Rat::one() - p, more: Rat::zero(), n };
    let v = &Rat::one() - &s.value();
    let mut notes = vec![format!("What is supposed: every try fails with the chance 1 - {} = {}, whatever the others do. Then the chance f(k) that the first k tries all fail has f(0) = 1 and f(k + 1) = {} · f(k).", shown(p), shown(&s.level), shown(&s.level))];
    notes.extend(rows(&s, |j, v| format!("{j} {}: {}", if j == 1 { "try fails" } else { "tries all fail" }, shown(v))));
    notes.push(format!("At least one success is all the rest: 1 - {} = {}", shown(&s.value()), shown(&v)));
    s.file("the chance of at least one success", true, notes).map(|f| (format!("the chance of at least one success in {n} {} with the chance {} {}is {}", if n == 1 { "try" } else { "tries" }, shown(p), if n == 1 { "" } else { "each " }, shown(&v)), f)).ok_or_else(|| "The numbers get too long for a file.".into())
}
fn birthdays(n: u32) -> Made {
    let s = Steps { first: Rat::one(), slope: Rat::frac(-1, 365), level: Rat::one(), more: Rat::zero(), n };
    let v = &Rat::one() - &s.value();
    let mut notes = vec!["What is supposed: 365 days, all equally likely, and every birthday has nothing to do with the others. If k people have k different days, the next one has a day of his own with the chance (365 - k)/365. So the chance f(k) that k people have different birthdays has f(0) = 1 and f(k + 1) = (1 - k/365) · f(k).".to_string()];
    notes.extend(rows(&s, |j, v| format!("{j} {}: {}", if j == 1 { "person" } else { "people, all birthdays different" }, shown(v))));
    notes.push(format!("A shared birthday is all the rest: {}", shown(&v)));
    let half = Rat::frac(1, 2);
    s.file("the birthday problem", true, notes).map(|f| (format!("the chance that at least two of {n} people share a birthday is {}{}", shown(&v), if v > half { ", and that is more than one half" } else { "" }), f)).ok_or_else(|| "The numbers get too long for a file.".into())
}
fn mean(list: &[Rat], claimed: Option<Rat>) -> Made {
    let (m, f) = crate::worked::mean(list, "a mean").ok_or("A mean with a file takes from 2 to 40 numbers.")?;
    let says = format!("the mean of {} is {}", list.iter().map(shown).collect::<Vec<_>>().join(", "), shown(&m));
    if claimed.is_some_and(|c| c != m) { return Err(format!("This is false: {says}.")) }
    Ok((says, f))
}
fn int(e: &Expr) -> Result<Int, String> { e.as_rat().filter(Rat::is_int).map(|r| r.num().clone()).ok_or_else(|| format!("{e} is not a whole number.")) }

/// Writes the file for the closed statement `goal`; `letters` are the names in it that are no names of the lemmas
fn file(about: &str, goal: &Term, letters: &[Arc<str>], notes: Vec<String>, example: &[Term], how: impl FnOnce(&mut Writer) -> Try) -> Option<File> {
    let mut w = Writer::new(Book::shared(), letters.iter().map(|l| (l.clone(), "num".to_string())).collect())?;
    w.most = 60_000;
    let c = how(&mut w).filter(|c| c.says == *goal)?;
    let (means, can) = questions(goal);
    let means = match means { Some(q) => Some(solved(&mut w, &q)?), None => None };
    let can = can.filter(|_| !example.is_empty()).and_then(|q| with_numbers(&mut w, &q, &mut |w, q| Prover::new(w).example(q, example)));
    accept(&w, about, &[], &[], &c, means.as_ref(), can.as_ref(), None, notes)
}
const LONG: &str = "The proof file would be too long.";

// ---------- whole numbers ----------
fn num(n: &Int) -> Term { number(Rat::from(n.clone())) }
/// That a written number is natural: small ones by counting, sixteen digits of the others with one lemma
fn natural(w: &mut Writer, n: &Int) -> Fact {
    if *n < Int::from(60) { return w.nat(&num(n), &mut |_, _| None).expect("a natural number") }
    let (above, mut low) = n.div_floor(&Int::from(2).pow(64));
    let mut digits = vec![Int::from(0); 16];
    for d in digits.iter_mut().rev() { (low, *d) = low.div_floor(&Int::from(16)); }
    let things: Vec<Term> = [&above].into_iter().chain(&digits).chain([n]).map(num).collect();
    let mut from: Vec<Fact> = [&above].into_iter().chain(&digits).map(|d| natural(w, d)).collect();
    let long = things[1..17].iter().fold(things[0].clone(), |s, d| plus(&times(&s, &number(16)), d));
    from.push(w.rule_ri(&things[17], &long));
    w.lemma("natHex", &things.iter().collect::<Vec<_>>(), &from.iter().collect::<Vec<_>>())
}
/// a^k leaves c when divided by n, as a fact of the file
#[derive(Clone)]
struct Left { k: Int, c: Int, f: Fact }
struct Powers { n: Int, a: Term, sure: Fact }
impl Powers {
    fn times(&self, w: &mut Writer, x: &Left, y: &Left) -> Left {
        let (k, p) = (&x.k + &y.k, &x.c * &y.c);
        let (q, c) = p.div_floor(&self.n);
        let nq = natural(w, &q);
        let [n, tk, tc, tq, xc, yc, xk, yk] = [&self.n, &k, &c, &q, &x.c, &y.c, &x.k, &y.k].map(num);
        let e = w.rule_ri(&times(&xc, &yc), &plus(&tc, &times(&n, &tq)));
        let s = w.rule_ri(&tk, &plus(&xk, &yk));
        let f = w.lemma("modMul", &[&n, &self.a, &xk, &yk, &xc, &yc, &tc, &tq, &tk], &[&self.sure, &x.f, &y.f, &nq, &e, &s]);
        Left { k, c, f }
    }
    /// x to the power e, from the left, some binary digits at a time
    fn power(&self, w: &mut Writer, x: &Left, e: &Int) -> Left {
        let two = Int::from(2);
        let (mut bits, mut r) = (vec![], e.clone());
        while !r.is_zero() { let (q, b) = r.div_floor(&two); bits.push(!b.is_zero()); r = q; }
        bits.reverse();
        let width = match bits.len() { 0..=8 => 1, 9..=24 => 2, 25..=70 => 3, _ => 4 };
        let mut odd = vec![x.clone()];
        let mut out: Option<Left> = None;
        let mut at = 0;
        while at < bits.len() {
            if !bits[at] { let o = out.expect("the first digit is 1"); out = Some(self.times(w, &o, &o)); at += 1; continue }
            // The longest piece of at most `width` digits that ends in 1
            let end = (at + 1..=(at + width).min(bits.len())).rev().find(|e| bits[e - 1]).expect("a 1");
            let v = bits[at..end].iter().fold(0usize, |v, b| 2 * v + usize::from(*b));
            while odd.len() <= v / 2 { let s = self.times(w, x, x); let n = self.times(w, odd.last().expect("x"), &s); odd.push(n); }
            if let Some(mut o) = out { for _ in at..end { o = self.times(w, &o, &o); } out = Some(self.times(w, &o, &odd[v / 2])); } else { out = Some(odd[v / 2].clone()); }
            at = end;
        }
        out.expect("a power above 0")
    }
    /// From b = a^(m / (p1 p2 ...)) all the a^(m / p)
    fn leaves(&self, w: &mut Writer, b: Left, ps: &[Int], out: &mut Vec<Left>) {
        if ps.len() == 1 { return out.push(b) }
        let product = |v: &[Int]| v.iter().fold(Int::from(1), |a, b| &a * b);
        let half = (1..ps.len()).find(|k| { let l = product(&ps[..*k]); &l * &l >= product(ps) }).unwrap_or(ps.len() - 1);
        let l = self.power(w, &b, &product(&ps[half..]));
        self.leaves(w, l, &ps[..half], out);
        let r = self.power(w, &b, &product(&ps[..half]));
        self.leaves(w, r, &ps[half..], out);
    }
}
/// What was found out about a prime n: a number a, and the primes in n - 1
struct Test { a: i64, primes: Vec<(Int, u32)> }
fn test(n: &Int) -> Result<Test, String> {
    let m = n - &Int::from(1);
    let (primes, all) = prime::factor_with(&m, 40_000_000);
    if !all { return Err(format!("{n} is prime, but the certificate needs the prime factors of {m}, and they were not found.")) }
    let one = Int::from(1);
    let a = (2..2000).find(|a| { let a = Int::from(*a); primes.iter().all(|p| a.modpow(&m.div_floor(&p.0).0, n) != one) }).ok_or(LONG)?;
    Ok(Test { a, primes })
}
struct Primes { known: HashMap<Int, Fact>, notes: Vec<String> }
impl Primes {
    fn sure(&mut self, w: &mut Writer, n: &Int) -> Result<Fact, String> {
        if let Some(f) = self.known.get(n) { return Ok(f.clone()) }
        let f = if *n < Int::from(60) { Prover::new(w).is_prime(&call("prime", &[&num(n)])).ok_or(LONG)? } else { self.pratt(w, n)? };
        self.known.insert(n.clone(), f.clone());
        Ok(f)
    }
    fn pratt(&mut self, w: &mut Writer, n: &Int) -> Result<Fact, String> {
        let t = test(n)?;
        let sure: Vec<Fact> = t.primes.iter().map(|p| self.sure(w, &p.0)).collect::<Result<_, _>>()?;
        if w.stuck() { return Err(LONG.into()) }
        let (one, m) = (Int::from(1), n - &Int::from(1));
        let [tn, tm, ta] = [n.clone(), m.clone(), t.a.into()].map(|k| num(&k));
        let product = t.primes.iter().map(|p| if p.1 == 1 { p.0.to_string() } else { format!("{}^{}", p.0, p.1) }).collect::<Vec<_>>().join(" * ");
        self.notes.push(format!("{n} is prime: {m} = {product}, and {}^{m} leaves 1 when it is divided by {n}, while none of the powers with {} leaves 1.", t.a, t.primes.iter().map(|p| format!("{m}/{}", p.0)).collect::<Vec<_>>().join(", ")));
        let nn_ = natural(w, n);
        let p = Powers { n: n.clone(), a: ta.clone(), sure: nn_.clone() };
        let na = natural(w, &t.a.into());
        let first = w.lemma("modOne", &[&tn, &ta], &[&na]);
        // As the lemma says it, a^1 leaves a
        let first = Left { k: one.clone(), c: t.a.into(), f: first };
        let ps: Vec<Int> = t.primes.iter().map(|p| p.0.clone()).collect();
        let rest = ps.iter().fold(m.clone(), |r, p| r.div_floor(p).0);
        let base = if rest == one { first } else { p.power(w, &first, &rest) };
        let mut leaves = vec![];
        p.leaves(w, base, &ps, &mut leaves);
        let end = p.power(w, &leaves[0], &ps[0]);
        let end = w.lemma("modEnd", &[&tn, &ta, &tm], &[&end.f]);
        let mut units = vec![];
        for l in &leaves {
            let d = &l.c - &one;
            let u = inverse(&d, n).ok_or(LONG)?;
            let v = (&(&u * &d) - &one).div_floor(n).0;
            let (nu, nv) = (natural(w, &u), natural(w, &v));
            let [tk, tc, tu, tv] = [&l.k, &l.c, &u, &v].map(num);
            let e = w.rule_ri(&times(&tu, &minus(&tc, &number(1))), &plus(&number(1), &times(&tn, &tv)));
            units.push(w.lemma("modUnit", &[&tn, &ta, &tk, &tc, &tu, &tv], &[&l.f, &nu, &nv, &e]));
        }
        let every = self.every(w, &tn, &ta, &m, &t.primes, &sure, &units).ok_or(LONG)?;
        let (nm, e) = (natural(w, &m), w.rule_ri(&tn, &plus(&tm, &number(1))));
        let pm = w.rule_li(&Rat::from(m));
        Ok(w.lemma("pratt", &[&tn, &tm, &ta], &[&nn_, &nm, &na, &e, &pm, &end, &every]))
    }
    /// Whatever prime q divides m, it is one of the primes of m, and a^(m/q) - 1 has an inverse
    #[allow(clippy::too_many_arguments)]
    fn every(&self, w: &mut Writer, n: &Term, a: &Term, m: &Int, primes: &[(Int, u32)], sure: &[Fact], units: &[Fact]) -> Try {
        let [q, k] = ["qa", "ka"].map(|x| w.letter(x));
        let unit = |k: &Term| some("ua", &and(&whole(&name("ua")), &some("ub", &and(&whole(&name("ub")), &eq(&times(&name("ua"), &minus(&power(a, k), &number(1))), &plus(&number(1), &times(n, &name("ub"))))))));
        let goal = unit(&k);
        let tm = num(m);
        let multiple = |t: &Term| some("ub", &and(&nat(&name("ub")), &eq(t, &times(&q, &name("ub")))));
        let list: Vec<(usize, Int)> = primes.iter().enumerate().flat_map(|(i, p)| std::iter::repeat_n((i, p.0.clone()), p.1 as usize)).collect();
        let f = w.suppose(&call("prime", &[&q]), |w, hq| w.suppose(&nat(&k), |w, hk| w.suppose(&eq(&tm, &times(&q, &k)), |w, he| {
            let b = w.both(hk, he);
            let h = w.there_is("ub", &and(&nat(&name("ub")), &eq(&tm, &times(&q, &name("ub")))), &k, &b);
            // q = p
            let found = |w: &mut Writer, i: usize, e: &Fact| {
                let p = &primes[i].0;
                let r = number(Rat::from(p.clone()).recip());
                let tp = num(p);
                let x = w.rule_rw("uc", &eq(&tm, &times(&name("uc"), &k)), e, he);
                let s = w.rule_ri(&k, &times(&r, &times(&tp, &k)));
                let x = w.turned(&x);
                let s = w.rule_rw("uc", &eq(&k, &times(&r, &name("uc"))), &x, &s);
                let v = w.rule_ri(&times(&r, &tm), &num(&m.div_floor(p).0));
                let s = w.rule_rw("uc", &eq(&k, &name("uc")), &v, &s);
                let s = w.turned(&s);
                w.rule_rw("uc", &unit(&name("uc")), &s, &units[i])
            };
            let c = Cases { q: &q, hq, sure, goal: &goal, multiple: &multiple, found: &found };
            c.go(w, m.clone(), &h, &list)
        }))).ok()?;
        let f = w.rule_ge("ka", &f);
        Some(w.rule_ge("qa", &f))
    }
}
/// The primes of m one after the other: q is this one, or q divides what is left
struct Cases<'t> { q: &'t Term, hq: &'t Fact, sure: &'t [Fact], goal: &'t Term, multiple: &'t dyn Fn(&Term) -> Term, found: &'t dyn Fn(&mut Writer, usize, &Fact) -> Fact }
impl Cases<'_> {
    fn go(&self, w: &mut Writer, at: Int, h: &Fact, list: &[(usize, Int)]) -> Result<Fact, ()> {
        let Some((i, p)) = list.first() else {
            // q divides 1
            return w.take(h, self.goal, |w, h| {
                let (hu, he) = w.halves(h).ok_or(())?;
                let (u, one) = (name("ub"), number(1));
                let wu = w.lemma("natWhole", &[&u], &[&hu]);
                let e = w.turned(&he);
                let (p1, pq) = (w.rule_li(&1.into()), w.lemma("primeAbove", &[self.q], &[self.hq]));
                let f = w.lemma("wholeNone", &[&u, self.q, &one], &[&wu, &e, &p1, &pq]);
                Ok(w.anything(&f, self.goal))
            });
        };
        let next = at.div_floor(p).0;
        let (tp, tx) = (num(p), num(&next));
        let e = w.rule_ri(&num(&at), &times(&tp, &tx));
        let h = w.rule_rw("uc", &(self.multiple)(&name("uc")), &e, h);
        let nx = natural(w, &next);
        let c = w.lemma("primeAmong", &[self.q, &tp, &tx], &[self.hq, &self.sure[*i], &nx, &h]);
        w.cases(&c, self.goal, |w, e| Ok((self.found)(w, *i, e)), |w, h| self.go(w, next, h, &list[1..]))
    }
}
/// u with u d = 1 + n v, from 1 to n - 1
fn inverse(d: &Int, n: &Int) -> Option<Int> {
    let (mut a, mut b, mut x, mut y) = (d.clone(), n.clone(), Int::from(1), Int::from(0));
    while !b.is_zero() { let (q, r) = a.div_floor(&b); (a, b) = (b, r); let z = &x - &(&q * &y); (x, y) = (y, z); }
    (a == Int::from(1)).then(|| x.div_floor(n).1)
}
fn no_prime(n: &Int) -> Result<(), String> {
    if *n < Int::from(2) { return Err(format!("{n} is not prime: a prime is a whole number above 1.")) }
    if prime::is_prime(n) == Some(true) { return Ok(()) }
    let (f, _) = prime::factor_with(n, 20_000_000);
    Err(match f.first() { Some(p) if p.0 != *n && p.0 > Int::from(1) => format!("{n} is not prime: it is {} * {}.", p.0, n.div_floor(&p.0).0), _ => format!("{n} is not prime.") })
}
fn prime_file(n: &Int) -> Made {
    no_prime(n)?;
    let mut p = Primes { known: HashMap::new(), notes: vec![] };
    let mut why = LONG.to_string();
    let f = file(&format!("{n} is prime"), &call("prime", &[&num(n)]), &[], vec![], &[], |w| p.sure(w, n).map_err(|e| why = e).ok());
    let mut f = f.ok_or(why)?;
    p.notes.reverse();
    if p.notes.is_empty() { p.notes.push(format!("No number from 2 on whose square is at most {n} divides {n}.")); } else { p.notes.insert(0, "Pratt's test: if a^(n - 1) leaves 1 when it is divided by n, and a^((n - 1)/q) - 1 has no divisor above 1 in common with n for every prime q in n - 1, then n is prime.".into()); }
    f.notes = p.notes;
    Ok((format!("{n} is prime"), f))
}
fn factors(n: &Int) -> Made {
    if *n < Int::from(2) { return Err(format!("{n} has no prime factors.")) }
    let (list, all) = prime::factor_with(n, 60_000_000);
    if !all { return Err(format!("The prime factors of {n} were not all found.")) }
    if list.len() == 1 && list[0].1 == 1 { return prime_file(n) }
    let part = |p: &(Int, u32)| if p.1 == 1 { num(&p.0) } else { power(&num(&p.0), &number(p.1 as i64)) };
    let product = list[1..].iter().fold(part(&list[0]), |s, p| times(&s, &part(p)));
    let e = eq(&num(n), &product);
    let goal = and(&e, &join(list.iter().map(|p| call("prime", &[&num(&p.0)])).collect()).expect("a prime"));
    let said = format!("{n} = {}, and these factors are prime", list.iter().map(|p| if p.1 == 1 { p.0.to_string() } else { format!("{}^{}", p.0, p.1) }).collect::<Vec<_>>().join(" * "));
    let mut p = Primes { known: HashMap::new(), notes: vec![] };
    let mut why = LONG.to_string();
    let f = file(&said, &goal, &[], vec![], &[], |w| {
        let e = w.rule_ri(&num(n), &product);
        let mut sure: Vec<Fact> = list.iter().map(|q| p.sure(w, &q.0).map_err(|m| why = m).ok()).collect::<Option<_>>()?;
        let mut f = sure.pop()?;
        while let Some(g) = sure.pop() { f = w.both(&g, &f); }
        Some(w.both(&e, &f))
    });
    let mut f = f.ok_or(why)?;
    f.notes = vec!["The product is multiplied out, and there is a proof for every prime in it.".into()];
    f.notes.extend(p.notes.into_iter().rev());
    Ok((said, f))
}
fn gcd(a: &Int, b: &Int) -> Made {
    let zero = Int::from(0);
    if *a <= zero || *b <= zero { return Err("This certificate is for two whole numbers above 0.".into()) }
    let (mut r, mut s, mut x) = ((a.clone(), b.clone()), (Int::from(1), zero.clone()), (zero, Int::from(1)));
    while !r.1.is_zero() {
        let q = r.0.div_floor(&r.1).0;
        for p in [&mut r, &mut s, &mut x] { let n = &p.0 - &(&q * &p.1); *p = (p.1.clone(), n); }
    }
    let (g, u, v) = (r.0, s.0, x.0);
    let (ka, kb) = (a.div_floor(&g).0, b.div_floor(&g).0);
    let [ta, tb, tg, tu, tv, tka, tkb] = [a, b, &g, &u, &v, &ka, &kb].map(num);
    let [d, k, l, m] = ["na", "ka", "kb", "ub"].map(name);
    let facts = [eq(&ta, &times(&tg, &tka)), eq(&tb, &times(&tg, &tkb)), eq(&tg, &plus(&times(&tu, &ta), &times(&tv, &tb)))];
    let there = some("ub", &and(&whole(&m), &eq(&tg, &times(&d, &m))));
    let every = all("na", &all("ka", &all("kb", &imp(&whole(&k), &imp(&whole(&l), &imp(&eq(&ta, &times(&d, &k)), &imp(&eq(&tb, &times(&d, &l)), &there)))))));
    let goal = and(&facts[0], &and(&facts[1], &and(&facts[2], &every)));
    let said = format!("{g} is the greatest common divisor of {a} and {b}, and {g} = {}", combination(&u, a, &v, b));
    let signed = |w: &mut Writer, n: &Int| -> Fact {
        if !n.is_neg() { let f = natural(w, n); return w.lemma("natWhole", &[&num(n)], &[&f]) }
        let f = natural(w, &n.abs());
        let f = w.lemma("natWhole", &[&num(&n.abs())], &[&f]);
        let f = w.lemma("wholeNeg", &[&num(&n.abs())], &[&f]);
        let e = w.rule_ri(&neg(&num(&n.abs())), &num(n));
        w.rule_rw("uc", &whole(&name("uc")), &e, &f)
    };
    let f = file(&said, &goal, &[], vec![
        format!("{g} divides both: {a} = {g} * {ka} and {b} = {g} * {kb}."),
        format!("{g} = {}. So whatever divides {a} and {b} divides {g} too, and no common divisor is larger.", combination(&u, a, &v, b)),
    ], &[], |w| {
        let e: Vec<Fact> = facts.iter().map(|f| { let [s, t] = f.of("=").expect("an equation"); w.rule_ri(s, t) }).collect();
        let (wu, wv) = (signed(w, &u), signed(w, &v));
        let f = w.suppose(&whole(&k), |w, hk| w.suppose(&whole(&l), |w, hl| w.suppose(&eq(&ta, &times(&d, &k)), |w, ha| w.suppose(&eq(&tb, &times(&d, &l)), |w, hb| -> Result<Fact, ()> {
            let (x, y) = (w.lemma("wholeMul", &[&tu, &k], &[&wu, hk]), w.lemma("wholeMul", &[&tv, &l], &[&wv, hl]));
            let q = plus(&times(&tu, &k), &times(&tv, &l));
            let wq = w.lemma("wholeAdd", &[&times(&tu, &k), &times(&tv, &l)], &[&x, &y]);
            let s = w.rule_rw("uc", &eq(&tg, &plus(&times(&tu, &name("uc")), &times(&tv, &tb))), ha, &e[2]);
            let s = w.rule_rw("uc", &eq(&tg, &plus(&times(&tu, &times(&d, &k)), &times(&tv, &name("uc")))), hb, &s);
            let r = w.rule_ri(&plus(&times(&tu, &times(&d, &k)), &times(&tv, &times(&d, &l))), &times(&d, &q));
            let s = w.rule_rw("uc", &eq(&tg, &name("uc")), &r, &s);
            let b = w.both(&wq, &s);
            Ok(w.there_is("ub", &and(&whole(&m), &eq(&tg, &times(&d, &m))), &q, &b))
        })))).ok()?;
        let f = ["kb", "ka", "na"].iter().fold(f, |f, x| w.rule_ge(x, &f));
        let f = w.both(&e[2], &f);
        let f = w.both(&e[1], &f);
        Some(w.both(&e[0], &f))
    }).ok_or(LONG)?;
    Ok((said, f))
}
/// `3 * 12 - 2 * 17`
fn combination(u: &Int, a: &Int, v: &Int, b: &Int) -> String { let b_ = |v: &Int| if v.is_neg() { format!("({v})") } else { v.to_string() }; format!("{} * {a} + {} * {b}", b_(u), b_(v)) }

// ---------- formulas ----------
/// A formula with letters, + - * / and written powers, as a term. The denominators are collected
fn term(e: &Expr, below: &mut Vec<Term>) -> Result<Term, String> {
    if let Some(r) = e.as_rat() { return Ok(number(r)) }
    if let Some(n) = e.as_sym().map(|n| n.to_string()) { let n = &*n; return if n.chars().all(|c| c.is_ascii_alphanumeric()) && !Book::shared().knows(n) { Ok(name(n)) } else { Err(format!("Use another letter than {n}.")) } }
    let mut v = |k: usize| term(&e.args()[k], below);
    Ok(match (e.head_name().unwrap_or(""), e.args()) {
        (w @ ("Plus" | "Times"), a) if !a.is_empty() => { let mut s = v(0)?; for k in 1..a.len() { let t = v(k)?; s = if w == "Plus" { plus(&s, &t) } else { times(&s, &t) }; } s }
        ("Power", [_, n]) if n.as_i64().is_some_and(|n| (-40..=40).contains(&n) && n != 0) => {
            let n = n.as_i64().unwrap_or(1);
            let b = v(0)?;
            // 1/(x^3) is x to the power -3
            let (b, n) = match b.of("^").and_then(|[c, m]| Some((c.clone(), crate::term::natural(m)?))) { Some((c, m)) if m * n.abs() <= 40 => (c, m * n), _ => (b, n) };
            if n < 0 && b.as_number().is_none() && !below.contains(&b) { below.push(b.clone()); }
            let p = if n.abs() == 1 { b } else { power(&b, &number(n.abs())) };
            if n < 0 { inv(&p) } else { p }
        }
        _ => return Err(format!("The checker works with letters, whole powers and + - * / only, so {} cannot stand in a certificate.", crate::statement::say(e))),
    })
}
fn letters(es: &[&Term]) -> Vec<Arc<str>> { let mut v: Vec<Arc<str>> = vec![]; for e in es { for l in e.letters() { if !v.contains(&l) && l.chars().next().is_some_and(char::is_alphabetic) && !matches!(&*l, "inv") { v.push(l) } } } v.sort(); v }
fn polynomial(a: &mut Atoms, t: &Term) -> Result<Poly, String> { if has_inverse(t) { return Err("This certificate is for polynomials: no letter may stand below a line.".into()) } a.poly(t).ok_or_else(|| LONG.into()) }
fn has_inverse(t: &Term) -> bool { let mut v = vec![]; crate::ways::equal::inverses(t, &mut v); !v.is_empty() }
fn same(a: &Expr, b: &Expr) -> Made {
    let ls: Vec<Letter> = {
        let mut v = [a, b].map(crate::sentence::symbols).concat();
        v.sort();
        v.dedup();
        v
    }.into_iter().map(|name| Letter { name, sort: Sort::Real }).collect();
    let t = format!("{} = {}", crate::statement::say(a), crate::statement::say(b));
    of_judged(settle(Statement { there: false, letters: ls, given: vec![], added: 0, claim: Claim::Rel(Rel::Eq, a.clone(), b.clone()) }, true), &t)
}
/// f(from) + ... + f(n) = s, by going from n to n + 1
/// 2^(k - 1) as 2^k/2 and 2^(-n) as 1/2^n: exponents in a file are natural
fn upwards(e: &Expr) -> Expr {
    let Some(h) = e.head_name() else { return e.clone() };
    let a: Vec<Expr> = e.args().iter().map(upwards).collect();
    if let ("Power", [b, x]) = (h, &a[..]) {
        if b.as_rat().is_some_and(|b| !b.is_zero()) && x.as_rat().is_none() {
            let terms = if x.head_name() == Some("Plus") { x.args().to_vec() } else { vec![x.clone()] };
            let below = |t: &Expr| t.as_rat().or(t.args().first().filter(|_| t.head_name() == Some("Times")).and_then(Expr::as_rat)).is_some_and(|r| r.is_neg());
            let (down, up): (Vec<_>, Vec<_>) = terms.into_iter().partition(below);
            if !down.is_empty() {
                let part = |v: Vec<Expr>| if v.len() == 1 && v[0].is_int(1) { b.clone() } else { Expr::call("Power", vec![b.clone(), if v.len() == 1 { v[0].clone() } else { Expr::call("Plus", v) }]) };
                let down = part(down.iter().map(|t| match t.as_rat() { Some(r) => Expr::from(-r), None => { let c = -t.args()[0].as_rat().expect("a factor"); let more = &t.args()[1..]; if c == Rat::one() && more.len() == 1 { more[0].clone() } else { Expr::call("Times", [Expr::from(c)].into_iter().chain(more.iter().cloned()).collect()) } } }).collect());
                let under = Expr::call("Power", vec![down, (-1).into()]);
                return if up.is_empty() { under } else { Expr::call("Times", vec![part(up), under]) };
            }
        }
    }
    Expr::call(h, a)
}
fn sum(f: &Expr, k: &Expr, range: &Expr, s: &Expr) -> Made {
    let (f, s) = (&upwards(f), &upwards(s));
    let [from, n] = range.args() else { return Err("A sum needs a first and a last number.".into()) };
    let (Some(k), Some(n)) = (k.as_sym(), n.as_sym()) else { return Err("This certificate is for sums up to a letter.".into()) };
    if from.as_i64().is_none_or(|a| !(0..=1000).contains(&a)) { return Err("This certificate is for sums that begin at a number from 0 to 1000.".into()) }
    if crate::sentence::symbols(f).iter().any(|l| **l != *k.to_string()) { return Err(format!("This certificate is for sums of terms in which only {k} stands.")) }
    let counter = Expr::sym("k#");
    let text = format!("the sum of {} from {k} = {from} to {n}", crate::statement::say(f));
    let dots = Expr::call(crate::statement::DOTS, vec![f.subst_raw(&k.into(), &counter), Expr::call("List", vec![counter, from.clone(), n.into()]), Expr::str(&text)]);
    let ask = |given| settle(Statement { there: false, letters: vec![Letter { name: n.to_string().into(), sort: Sort::Natural }], given, added: 0, claim: Claim::Rel(Rel::Eq, dots.clone(), s.clone()) }, true);
    // From 0 on there is no condition. From 1 on the statement may hold for n = 0 as well, where nothing is added, and that is easier with powers
    let first = if from.is_int(0) { ask(vec![]) } else { ask(vec![Claim::Rel(Rel::Ge, n.into(), from.clone())]) };
    of_judged(if from.is_int(1) && matches!(first.outcome, Outcome::CannotTell(_)) { ask(vec![]) } else { first }, &text)
}
fn ideal(f: &Expr, gs: &[Expr]) -> Made {
    let mut below = vec![];
    let (tf, tg) = (term(f, &mut below)?, gs.iter().map(|g| term(g, &mut below)).collect::<Result<Vec<_>, _>>()?);
    if tg.is_empty() { return Err("The list of polynomials is empty.".into()) }
    let mut atoms = Atoms::default();
    let ls = letters(&[&tf].into_iter().chain(&tg).collect::<Vec<_>>());
    for l in &ls { atoms.poly(&name(l)); }
    let (pf, pg) = (polynomial(&mut atoms, &tf)?, tg.iter().map(|g| polynomial(&mut atoms, g)).collect::<Result<Vec<_>, _>>()?);
    let (rest, q) = Ideal::new(&pg).rest(&pf).ok_or("The work limit was reached before this was settled.")?;
    let words = crate::statement::say(f);
    if !rest.is_zero() { return Err(format!("No way was found to write {words} with these polynomials. {} is left over. This is no proof that there is none.", say(&atoms.term(&rest)))) }
    let list: Vec<(Term, &Term)> = q.iter().zip(&tg).filter(|q| !q.0.is_zero()).map(|(q, g)| (atoms.term(q), g)).collect();
    let sum = list.iter().map(|(q, g)| times(q, g)).reduce(|a, b| plus(&a, &b)).unwrap_or_else(|| number(0));
    let goal = tg.iter().rev().fold(zero(&tf), |s, g| imp(&zero(g), &s));
    let goal = ls.iter().rev().fold(and(&eq(&tf, &sum), &goal), |s, l| all(l, &s));
    let shown = list.iter().map(|(q, g)| if *q == number(1) { bracket(g) } else { format!("{} {}", bracket(q), bracket(g)) }).collect::<Vec<_>>().join(" + ");
    let said = format!("{words} = {}", if shown.is_empty() { "0" } else { &shown });
    let f = file(&said, &goal, &ls, vec!["Multiplied out, both sides are the same.".into(), format!("So {words} is 0 wherever the given polynomials are 0.")], &[], |w| {
        let e = w.rule_ri(&tf, &sum);
        fn under(w: &mut Writer, tg: &[Term], have: &mut Vec<Fact>, then: &mut dyn FnMut(&mut Writer, &[Fact]) -> Fact) -> Fact {
            let Some((g, more)) = tg.split_first() else { return then(w, have) };
            w.suppose::<()>(&zero(g), |w, h| { have.push(h.clone()); let f = under(w, more, have, then); have.pop(); Ok(f) }).expect("a proof")
        }
        let f = under(w, &tg, &mut vec![], &mut |w, have| {
            let mut left = sum.clone();
            let mut f = e.clone();
            for g in &tg { let h = have.iter().find(|h| h.says == zero(g)).expect("supposed"); let next = left.swap(g, &number(0)); if next != left && left.swap(g, &name("uc")).put("uc", g) == left { f = w.rule_rw("uc", &eq(&tf, &left.swap(g, &name("uc"))), h, &f); left = next; } }
            let z = w.rule_ri(&left, &number(0));
            w.rule_rw("uc", &eq(&tf, &name("uc")), &z, &f)
        });
        let f = w.both(&e, &f);
        Some(ls.iter().rev().fold(f, |f, l| w.rule_ge(l, &f)))
    }).ok_or(LONG)?;
    Ok((said, f))
}
fn bracket(t: &Term) -> String { let s = say(t); if s.chars().all(char::is_alphanumeric) { s } else { format!("({s})") } }
fn squares(f: &Expr) -> Made {
    let t = term(f, &mut vec![])?;
    let ls = letters(&[&t]);
    let mut atoms = Atoms::default();
    for l in &ls { atoms.poly(&name(l)); }
    let p = polynomial(&mut atoms, &t)?;
    let words = crate::statement::say(f);
    // Numbers for which it is below 0 settle it at once
    let claim = Statement { there: false, letters: ls.iter().map(|n| Letter { name: n.clone(), sort: Sort::Real }).collect(), given: vec![], added: 0, claim: Claim::Rel(Rel::Ge, f.clone(), 0.into()) };
    if let Some(v) = crate::refute::search(&claim).found { return Err(format!("{words} is below 0 for {}, so it is no sum of squares.", v.iter().map(|(n, r)| format!("{n} = {r}")).collect::<Vec<_>>().join(", "))) }
    let list = crate::ways::signs::squares(&p, ls.len()).ok_or_else(|| format!("{words} was not found to be below 0 anywhere, and no way to write it as a sum of squares was found. Not everything that is never below 0 is such a sum."))?;
    let part = |(c, s): &(Rat, Poly)| { if s.is_one() { return number(c.clone()) } let q = power(&atoms.term(s), &number(2)); if *c == Rat::one() { q } else { times(&number(c.clone()), &q) } };
    let sum = list.iter().map(part).reduce(|a, b| plus(&a, &b)).unwrap_or_else(|| number(0));
    let goal = ls.iter().rev().fold(and(&eq(&t, &sum), &le(&number(0), &t)), |s, l| imp(&real(&name(l)), &s));
    let goal = ls.iter().rev().fold(goal, |s, l| all(l, &s));
    let said = format!("{words} = {}", list.iter().map(|(c, s)| { let s = bracket(&atoms.term(s)); if s == "1" { c.to_string() } else if *c == Rat::one() { format!("{s}^2") } else if c.is_int() { format!("{c} {s}^2") } else { format!("({c}) {s}^2") } }).collect::<Vec<_>>().join(" + "));
    let f = file(&said, &goal, &ls, vec!["Multiplied out, both sides are the same.".into(), format!("A square of a real number is never below 0, so {words} is never below 0.")], &ls.iter().map(|_| number(1)).collect::<Vec<_>>(), |w| {
        Prover::new(w).solve(&goal)
    }).ok_or(LONG)?;
    Ok((said, f))
}

// ---------- limits ----------
/// The statement that f has the limit l at a, among the numbers for which P holds. The lemmas say it in the same words
fn tends(p: &Term, f: &Term, a: &Term, l: &Term) -> Term {
    let [e, s, t] = ["ea", "sa", "ta"].map(name);
    let (d, v) = (minus(&t, a), minus(&f.apply(&t), l));
    let near = and(&pos(&minus(&e, &v)), &pos(&plus(&e, &v)));
    let near = imp(&pos(&minus(&s, &d)), &imp(&pos(&plus(&s, &d)), &imp(&p.apply(&t), &near)));
    all("ea", &imp(&pos(&e), &some("sa", &and(&pos(&s), &all("ta", &imp(&real(&t), &near))))))
}
/// A formula over the product of its denominators, each as often as it is needed
fn over(a: &mut Atoms, t: &Term, below: &[Term]) -> Option<(Poly, Vec<u32>)> {
    let up = |a: &mut Atoms, p: Poly, from: &[u32], to: &[u32]| -> Option<Poly> { let mut p = p; for (k, b) in below.iter().enumerate() { if to[k] > from[k] { p = p.try_mul(&a.poly(b)?.pow(to[k] - from[k]))?; } } Some(p) };
    if let Some([x, y]) = t.of("+") {
        let ((p, m), (q, n)) = (over(a, x, below)?, over(a, y, below)?);
        let l: Vec<u32> = m.iter().zip(&n).map(|(a, b)| *a.max(b)).collect();
        return Some((up(a, p, &m, &l)?.add(&up(a, q, &n, &l)?), l));
    }
    if let Some([x, y]) = t.of("*") {
        let ((p, m), (q, n)) = (over(a, x, below)?, over(a, y, below)?);
        return Some((p.try_mul(&q)?, m.iter().zip(&n).map(|(a, b)| a + b).collect()));
    }
    if let Some([x]) = t.of("inv") {
        let (b, n) = if let Some([b, n]) = x.of("^") { (b, natural_(n)?) } else { (x, 1) };
        if let Some(r) = b.as_number() { return (!r.is_zero()).then(|| (Poly::constant(r.pow(-(n as i64))), vec![0; below.len()])) }
        let k = below.iter().position(|t| t == b)?;
        return Some((Poly::one(), (0..below.len()).map(|j| if j == k { n } else { 0 }).collect()));
    }
    if let Some([x, n]) = t.of("^") { let (p, m) = over(a, x, below)?; let n = natural_(n)?; return (p.len() < 60).then(|| (p.pow(n), m.iter().map(|m| m * n).collect())) }
    Some((a.poly(t)?, vec![0; below.len()]))
}
fn natural_(t: &Term) -> Option<u32> { crate::term::natural(t).filter(|n| *n <= 40).map(|n| n as u32) }
/// c0 + u (c1 + u (c2 + ...)) for the letter with the number v
fn nested(a: &Atoms, p: &Poly, v: usize, u: &Term) -> Term {
    let c = p.coeffs(v);
    let mut s = a.term(c.last().unwrap_or(&Poly::zero()));
    for c in c.iter().rev().skip(1) { let up = times(u, &s); s = if c.is_zero() { up } else { plus(&a.term(c), &up) }; }
    s
}
/// With products in the place of written powers, for which there is a lemma about limits
fn products(t: &Term) -> Term {
    if let Some([a, b]) = t.of("+") { return plus(&products(a), &products(b)) }
    if let Some([a, b]) = t.of("*") { return times(&products(a), &products(b)) }
    if let Some([a, n]) = t.of("^") { let a = products(a); return (1..crate::term::natural(n).unwrap_or(1)).fold(a.clone(), |s, _| times(&s, &a)) }
    t.clone()
}
/// Without sums with 0
fn shorter(t: &Term) -> Term {
    if let Some([a, b]) = t.of("+") { let (a, b) = (shorter(a), shorter(b)); return if b == number(0) { a } else if a == number(0) { b } else { plus(&a, &b) } }
    if let Some([a, b]) = t.of("*") { return times(&shorter(a), &shorter(b)) }
    if let Some([a, n]) = t.of("^") { return power(&shorter(a), n) }
    t.clone()
}
/// The limits of the formulas in the letter ua at one place
struct Limit { p: Term, a: Term }
impl Limit {
    /// The limit of e as a term, and the fact
    fn of(&self, me: &mut Prover, e: &Term) -> Option<(Term, Fact)> {
        let u = name("ua");
        let f = |e: &Term| fun("ua", e);
        if !e.has(&u) { return Some((e.clone(), me.w.lemma("limConst", &[&self.p, &self.a, e], &[]))) }
        if *e == u { return Some((self.a.clone(), me.w.lemma("limSelf", &[&self.p, &self.a], &[]))) }
        if let Some([x, y]) = e.of("+") {
            let ((l, g), (k, h)) = (self.of(me, x)?, self.of(me, y)?);
            return Some((plus(&l, &k), me.w.lemma("limAdd", &[&self.p, &f(x), &f(y), &self.a, &l, &k], &[&g, &h])));
        }
        if let Some([x, y]) = e.of("*") {
            let ((l, g), (k, h)) = (self.of(me, x)?, self.of(me, y)?);
            let (rl, rk) = (me.real(&l)?, me.real(&k)?);
            return Some((times(&l, &k), me.w.lemma("limMul", &[&self.p, &f(x), &f(y), &self.a, &l, &k], &[&rl, &rk, &g, &h])));
        }
        let [x] = e.of("inv")?;
        let (long, g) = self.of(me, x)?;
        // x + 0 is x, and that x is not 0 may be known
        let l = shorter(&long);
        let q = me.w.rule_ri(&long, &l);
        let g = me.w.rule_rw("uc", &tends(&self.p, &f(x), &self.a, &name("uc")), &q, &g);
        let (r, z) = (me.real(&l)?, me.nonzero(&l)?);
        Some((inv(&l), me.w.lemma("limInv", &[&self.p, &f(x), &self.a, &l], &[&r, &z, &g])))
    }
    /// That f has the limit l, where e is f without what makes trouble at the place. `sure` shows what e needs so that it has a value
    fn shows(&self, me: &mut Prover, f: &Term, l: &Term, e: &Term, sure: &mut dyn FnMut(&mut Prover) -> Option<()>) -> Try {
        let (k, h) = self.of(me, e)?;
        let q = me.equal(&k, l)?;
        let h = me.w.rule_rw("uc", &tends(&self.p, &fun("ua", e), &self.a, &name("uc")), &q, &h);
        let t = me.w.letter("ta");
        let (et, ft) = (e.put("ua", &t), f.apply(&t));
        let same = me.suppose(&real(&t), |me, _| me.suppose(&self.p.apply(&t), |me, _| { sure(me)?; me.equal(&et, &ft) }))?;
        let same = me.w.rule_ge("ta", &same);
        Some(me.w.lemma("limSame", &[&self.p, &fun("ua", e), f, &self.a, l], &[&same, &h]))
    }
}
/// Proves `=> p1 (=> p2 ... goal)`
fn supposing(me: &mut Prover, given: &[Term], then: &mut dyn FnMut(&mut Prover) -> Try) -> Try {
    match given.split_first() { None => then(me), Some((g, more)) => me.suppose(g, |me, _| supposing(me, more, then)) }
}
fn unlike_zero(below: &[Term], x: &Term, at: &Term) -> Vec<Term> { below.iter().map(|b| not(&zero(&b.swap(x, at)))).collect() }
fn product(below: &[Term], m: &[u32]) -> Term { below.iter().zip(m).flat_map(|(b, m)| std::iter::repeat_n(b.clone(), *m as usize)).reduce(|a, b| times(&a, &b)).unwrap_or_else(|| number(1)) }
fn an_example(given: &[Term], x: &Arc<str>) -> Option<Rat> { (0..40).map(Rat::from).find(|r| given.iter().all(|g| g.of::<1>("~").and_then(|[p]| p.of::<2>("=")).is_none_or(|[l, _]| Atoms::default().poly(&l.put(x, &number(r.clone()))).and_then(|p| p.as_constant()).is_some_and(|c| !c.is_zero())))) }
/// F' = f by the definition of the derivative
fn derivative(big: &Expr, small: &Expr, x: &Expr) -> Made {
    let (mut below, mut more) = (vec![], vec![]);
    let (tf, tg) = (term(big, &mut below)?, term(small, &mut more)?);
    let xs = &*x.as_sym().ok_or("The second thing has to be a letter.")?.to_string();
    let tx = name(xs);
    let ls = letters(&[&tf, &tg, &tx]);
    if ls.len() > 1 { return Err("This certificate is for formulas with one letter.".into()) }
    if below.len() > 6 || more.len() > 6 { return Err(LONG.into()) }
    for m in &more { if !below.contains(m) { below.push(m.clone()) } }
    let u = name("ua");
    let mut atoms = Atoms::default();
    atoms.poly(&tx);
    atoms.poly(&u);
    let (n, m) = over(&mut atoms, &tf, &below).ok_or(LONG)?;
    let (c, k) = over(&mut atoms, &tg, &below).ok_or(LONG)?;
    let (d, e) = (product(&below, &m), product(&below, &k));
    let (pd, pe) = (atoms.poly(&d).ok_or(LONG)?, atoms.poly(&e).ok_or(LONG)?);
    if pd.is_zero() || pe.is_zero() { return Err("A denominator is 0 everywhere.".into()) }
    let (w1, w2) = (crate::statement::say(big), crate::statement::say(small));
    let slope = n.derivative(0).mul(&pd).sub(&n.mul(&pd.derivative(0)));
    if slope.mul(&pe) != c.mul(&pd.mul(&pd)) { return Err(format!("This is false: the derivative of {w1} is not {w2}.")) }
    let there = Poly::var(0).add(&Poly::var(1));
    let top = n.subst(0, &there).mul(&pd).sub(&n.mul(&pd.subst(0, &there))).div_exact(&Poly::var(1)).ok_or(LONG)?;
    let dx = |at: &Term| d.swap(&tx, at);
    let next = plus(&tx, &u);
    let bottom = products(&times(&d, &dx(&next)));
    let mut form = nested(&atoms, &top, 1, &u);
    if d != number(1) { form = times(&form, &inv(&bottom)); }
    let used: Vec<Term> = below.iter().zip(&m).filter(|b| *b.1 > 0).map(|b| b.0.clone()).collect();
    let p = fun("ua", &join([not(&zero(&u))].into_iter().chain(unlike_zero(&used, &tx, &next)).collect()).expect("a condition"));
    let quotient = fun("ua", &times(&minus(&tf.swap(&tx, &next), &tf), &inv(&u)));
    let place = Limit { p, a: number(0) };
    let given: Vec<Term> = [real(&tx)].into_iter().chain(unlike_zero(&below, &tx, &tx)).collect();
    let goal = given.iter().rev().fold(tends(&place.p, &quotient, &place.a, &tg), |s, g| imp(g, &s));
    let goal = all(xs, &goal);
    let mut notes = vec![format!("The derivative of F at {xs} is the limit of (F({xs} + h) - F({xs}))/h when h goes to 0. Here F({xs}) = {w1}.")];
    notes.push(format!("For h other than 0 this quotient is {}, where nothing is divided by h any more.", crate::statement::say(&expr(&form.put("ua", &name("h"))))));
    notes.push(format!("Its limit follows from the limits of sums, products and quotients, which are proved in the file from the definition with e and s. It is {w2}."));
    let example: Vec<Term> = an_example(&given, &ls[0]).into_iter().map(number).collect();
    let f = file(&format!("the derivative of {w1} is {w2}"), &goal, &ls, notes, &example, |w| {
        let mut me = Prover::new(w);
        let f = supposing(&mut me, &given, &mut |me| place.shows(me, &quotient, &tg, &form, &mut |me| if d == number(1) { Some(()) } else { let z = me.nonzero(&bottom.put("ua", &name("ta")))?; me.know(&z); Some(()) }))?;
        Some(w.rule_ge(xs, &f))
    }).ok_or("No proof was found.")?;
    let where_ = if below.is_empty() { String::new() } else { format!(" wherever {}", below.iter().map(|b| format!("{} is not 0", say(b))).collect::<Vec<_>>().join(" and ")) };
    Ok((format!("the derivative of {w1} is {w2}{where_}"), f))
}
/// The limit of a fraction of polynomials at a number, the sentence about it and the file
/// `claimed`: what somebody says that the limit is
pub(crate) fn limit(f: &Expr, x: &Expr, at: &Expr, claimed: Option<&Expr>) -> Result<(Rat, String, File), String> {
    let mut below = vec![];
    let tf = term(f, &mut below)?;
    let xs = &*x.as_sym().ok_or("The second thing has to be a letter.")?.to_string();
    let r = at.as_rat().ok_or("This certificate is for limits at a number.")?;
    if letters(&[&tf, &name(xs)]).len() > 1 { return Err("This certificate is for formulas with one letter.".into()) }
    let u = name("ua");
    let (tu, below): (Term, Vec<Term>) = (tf.swap(&name(xs), &u), below.iter().map(|b| b.swap(&name(xs), &u)).collect());
    let mut atoms = Atoms::default();
    atoms.poly(&u);
    let (n, m) = over(&mut atoms, &tu, &below).ok_or(LONG)?;
    let d = product(&below, &m);
    let pd = atoms.poly(&d).filter(|d| !d.is_zero()).ok_or("A denominator is 0 everywhere.")?;
    let g = n.gcd(&pd);
    let (n1, d1) = (n.div_exact(&g).ok_or(LONG)?, pd.div_exact(&g).ok_or(LONG)?);
    let value = |p: &Poly| p.subst(0, &Poly::constant(r.clone())).as_constant().unwrap_or_else(Rat::zero);
    let words = crate::statement::say(f);
    if value(&d1).is_zero() { return Err(format!("{words} grows without bound near {xs} = {r}, so there is no number that is its limit.")) }
    let l = &value(&n1) / &value(&d1);
    if let Some(c) = claimed.filter(|c| c.as_rat().as_ref() != Some(&l)) { return Err(format!("This is false: the limit of {words} as {xs} approaches {r} is {l} and not {}.", crate::statement::say(c))) }
    let (ta, tl) = (number(r.clone()), number(l.clone()));
    let (en, ed) = (nested(&atoms, &n1, 0, &u), nested(&atoms, &d1, 0, &u));
    let form = if d1.as_constant().is_some() { nested(&atoms, &n1.scale(&value(&d1).recip()), 0, &u) } else { times(&en, &inv(&ed)) };
    let p = fun("ua", &join([not(&eq(&u, &ta))].into_iter().chain(below.iter().map(|b| not(&zero(b)))).collect()).expect("a condition"));
    let place = Limit { p, a: ta.clone() };
    let tf = fun("ua", &tu);
    let goal = tends(&place.p, &tf, &ta, &tl);
    let simple = crate::statement::say(&expr(&form.put("ua", &name(xs))));
    let notes = vec![
        format!("To show: for every e > 0 there is an s > 0, so that {words} is less than e away from {l} for every {xs} that is less than s away from {r} and is not {r}."),
        format!("For these {xs} it is the same as {simple}, which has a value at {r} too."),
        "The limits of sums, products and quotients are proved in the file from this definition.".into(),
    ];
    let rest = atoms.term(&g.scale(&if d1.as_constant().is_some() { value(&d1) } else { Rat::one() }));
    let said = format!("the limit of {words} as {xs} approaches {r} is {l}");
    let f = file(&said, &goal, &[], notes, &[], |w| {
        let mut me = Prover::new(w);
        place.shows(&mut me, &tf, &tl, &form, &mut |me| {
            if d1.as_constant().is_some() { return Some(()) }
            // The denominator that is left divides the one that was there
            let t = name("ta");
            let [dt, et, gt] = [&d, &ed, &rest].map(|x| x.put("ua", &t));
            let z = me.nonzero(&dt)?;
            let q = me.w.rule_ri(&dt, &times(&et, &gt));
            let f = me.w.deny::<()>(&zero(&et), |w, h| {
                let m = w.lemma("mulZero", &[&et, &gt], &[h]);
                let q = w.turned(&q);
                let m = w.rule_rw("uc", &zero(&name("uc")), &q, &m);
                Ok(w.clash(&m, &z, &name("False")))
            }).ok()?;
            me.know(&f);
            Some(())
        })
    }).ok_or("No proof was found.")?;
    Ok((l, said, f))
}
