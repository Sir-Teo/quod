//! What money is worth at another time: one amount, equal payments, any payments; what is left of a loan, the rate and the
//! time that an amount needs to grow. Equal payments are summed by the closed formula; the tests add them up one by one.
use crate::ask::price;
use crate::past::round;
use crate::pay::part;
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn call(h: &str, v: Vec<Expr>) -> Expr {
    Expr::call(h, v)
}
fn n(k: i64) -> Expr {
    Expr::from(k)
}
fn rule(name: &str, v: Expr) -> Expr {
    call("Rule", vec![Expr::str(name), v])
}
fn is_text(e: &Expr) -> bool {
    e.any(&mut |t| t.as_str().is_some())
}
/// A number, a letter or an amount in a currency.
fn is_cash(e: &Expr) -> bool {
    price(e).is_some() || e.as_real().is_some_and(f64::is_finite) || !e.is_list() && !is_text(e) && (e.as_sym().is_some() || matches!(e.head_name(), Some("Plus" | "Times" | "Power")))
}
/// So much for each year: 0.05, 1/20, 5 % or a letter.
pub fn is_rate(e: &Expr) -> bool {
    match e.args_of("Quantity") {
        Some([v, u]) => u.as_str() == Some("%") && v.as_rat().is_some_and(|r| r.to_f64() > -100.0),
        _ => match e.as_rat().map(|r| r.to_f64()).or(e.as_real()) { Some(x) => x > -1.0 && x <= 100.0, None => is_cash(e) && price(e).is_none() },
    }
}
pub fn read_rate(t: &str) -> Option<Expr> {
    crate::pay::read_percent(t)
}
fn rate(e: &Expr) -> Expr {
    match e.args_of("Quantity") { Some([v, _]) => call("Times", vec![v.clone(), Expr::frac(1, 100)]), _ => e.clone() }
}
/// `Annuity[payment, time, interval]`, its first and last extra amounts, and the number of payments; `None` for infinitely many.
struct Annuity { each: Expr, first: Expr, last: Expr, time: Expr, step: Expr, count: Option<i64>, due: bool }
fn annuity(e: &Expr) -> Option<Annuity> {
    let due = e.head_name() == Some("AnnuityDue");
    let v = e.args_of(if due { "AnnuityDue" } else { "Annuity" })?;
    let (p, time, step) = match v { [p, t] => (p, t, n(1)), [p, t, q] => (p, t, q.clone()), _ => return None };
    let (each, first, last) = match p.args_of("List") {
        Some([p, x]) => match x.args_of("List")? { [a, b] => (p.clone(), a.clone(), b.clone()), _ => return None },
        Some(_) => return None,
        None => (p.clone(), n(0), n(0)),
    };
    let count = if *time == call("DirectedInfinity", vec![n(1)]) || time.is_sym("Infinity") { None } else {
        let (t, q) = (time.as_rat().or_else(|| Rat::from_f64(time.as_real()?))?, step.as_rat().or_else(|| Rat::from_f64(step.as_real()?))?);
        let k = (!q.is_zero()).then(|| (&t * &q.recip()).to_f64())?;
        ((k - k.round()).abs() < 1e-9 && (1.0..=100_000.0).contains(&k.round())).then_some(Some(k.round() as i64))?
    };
    let step_ok = step.as_rat().map(|r| r.to_f64()).or(step.as_real()).is_some_and(|q| q > 0.0 && q <= 100.0);
    (step_ok && [&each, &first, &last].into_iter().all(is_cash)).then_some(Annuity { each, first, last, time: time.clone(), step, count, due })
}
pub fn is_annuity(e: &Expr) -> bool {
    annuity(e).is_some()
}
/// Times and amounts: `Cashflow[{-100, 60, 72}]`, `Cashflow[{{0, -100}, {5/2, 60}}]`, `Cashflow[{-100, 60}, 1/12]`.
fn flows(e: &Expr) -> Option<Vec<(Expr, Expr)>> {
    let (l, step) = match e.args_of("Cashflow")? { [l] => (l, n(1)), [l, q] => (l, q.clone()), _ => return None };
    let l = l.args_of("List").filter(|l| (1..=5000).contains(&l.len()))?;
    step.as_rat().filter(|q| !q.is_neg() && !q.is_zero())?;
    l.iter().enumerate().map(|(k, x)| match x.args_of("List") {
        Some([t, c]) if e.args().len() == 1 => (t.as_rat().is_some() || t.as_real().is_some()).then(|| (t.clone(), c.clone())),
        Some(_) => None,
        None => Some((call("Times", vec![n(k as i64), step.clone()]), x.clone())),
    }).collect::<Option<Vec<_>>>().filter(|v| v.iter().all(|(_, c)| is_cash(c)))
}
pub fn is_cashflow(e: &Expr) -> bool {
    flows(e).is_some()
}
pub fn is_plan(e: &Expr) -> bool {
    is_cash(e) || is_annuity(e) || is_cashflow(e)
}
/// What payments are worth at a time, when each of them earns interest until then or is counted back to it.
pub fn time_value(cx: &mut Cx, a: &[Expr]) -> R {
    let (i, s) = (cx.value(&rate(&a[1]))?, a[2].clone());
    let up = |t: Expr| call("Power", vec![call("Plus", vec![n(1), i.clone()]), t]);
    let less = |x: &Expr, y: &Expr| call("Plus", vec![x.clone(), call("Times", vec![n(-1), y.clone()])]);
    if let Some(v) = flows(&a[0]) {
        cx.spend(v.len() as u64 * 50)?;
        return Ok(Out::Eval(call("Plus", v.into_iter().map(|(t, c)| call("Times", vec![c, up(less(&s, &t))])).collect())));
    }
    let Some(p) = annuity(&a[0]) else { return Ok(Out::Eval(call("Times", vec![a[0].clone(), up(s)]))) };
    let zero = i.as_rat().is_some_and(|r| r.is_zero()) || i.as_real() == Some(0.0);
    let positive = i.as_rat().map(|r| r.to_f64()).or(i.as_real()).is_none_or(|r| r > 0.0);
    if p.count.is_none() && !positive {
        return cx.refuse(No::Undefined, "Payments that never end are worth a finite amount only at a rate above 0");
    }
    let (q, g) = (p.step.clone(), less(&up(p.step.clone()), &n(1)));
    let mut all = match p.count {
        Some(k) if zero => call("Times", vec![p.each, n(k)]),
        Some(_) => call("Times", vec![p.each, less(&n(1), &up(call("Times", vec![n(-1), p.time.clone()]))), call("Power", vec![g, n(-1)])]),
        None => call("Times", vec![p.each, call("Power", vec![g, n(-1)])]),
    };
    if p.due {
        all = call("Times", vec![all, up(q)]);
    }
    let end = if p.count.is_some() { call("Times", vec![p.last, up(call("Times", vec![n(-1), p.time]))]) } else { n(0) };
    cx.note(if p.due { "Each payment comes at the beginning of its interval" } else { "Each payment comes at the end of its interval" });
    Ok(Out::Eval(call("Times", vec![call("Plus", vec![all, p.first, end]), up(s)])))
}
pub fn is_interval(e: &Expr) -> bool {
    e.as_rat().map(|r| r.to_f64()).or(e.as_real()).is_some_and(|q| (0.0..=1.0).contains(&q))
}
pub fn is_plain_rate(e: &Expr) -> bool {
    is_rate(e) && e.args_of("Quantity").is_none()
}
/// The rate of a whole year when `r q` is added after every part `q` of it; with 0 at every moment.
pub fn effective(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, q) = (&a[0], &a[1]);
    if q.as_rat().is_some_and(|q| q.is_zero()) || q.as_real() == Some(0.0) {
        cx.note("Interest is added at every moment");
        return Ok(Out::Eval(call("Plus", vec![call("Exp", vec![r.clone()]), n(-1)])));
    }
    Ok(Out::Eval(call("Plus", vec![call("Power", vec![call("Plus", vec![n(1), call("Times", vec![r.clone(), q.clone()])]), call("Power", vec![q.clone(), n(-1)])]), n(-1)])))
}

// ---------- in words ----------

fn cash(cx: &Cx, e: &Expr) -> R<(Rat, String)> {
    match price(e).filter(|p| !p.0.is_neg() && !p.0.is_zero()) { Some(p) => Ok(p), None => cx.refuse(No::Input, "This needs an amount of money above 0") }
}
fn time(cx: &Cx, e: &Expr, steps: i64) -> R<i64> {
    let k = e.as_rat().map(|y| &y * &Rat::from(steps)).filter(|k| k.is_int()).map(|k| k.to_f64());
    match k.filter(|k| (1.0..=1200.0).contains(k)) { Some(k) => Ok(k as i64), None => cx.refuse(No::Input, "The time has to be a whole number of months, up to 100 years") }
}
fn shown(x: &Rat, coin: &str) -> Expr {
    quantity(Expr::rat(round(x, 2)), coin)
}
const MONTHLY: &str = "Paid at the end of every month, with a twelfth of the yearly rate added each month, as most loans and savings plans have it. Money is rounded to whole cents at the end; a bank that rounds every month differs by some cents. Fees and taxes are not in it";
pub fn loan_left(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, coin), i) = (cash(cx, &a[0])?, &part(cx, &a[1])? * &Rat::frac(1, 12));
    let (all, done) = (time(cx, &a[2], 12)?, time(cx, &a[3], 12)?);
    if done > all {
        return cx.refuse(No::Input, "The loan is paid back before that");
    }
    cx.spend(20_000)?;
    let one = Rat::from(1);
    let each = if i.is_zero() { &x * &Rat::frac(1, all) } else { &(&x * &i) * &(&one - &(&one + &i).pow(-all)).recip() };
    let left = if i.is_zero() { &x - &(&each * &Rat::from(done)) } else { let g = (&one + &i).pow(done); &(&x * &g) - &(&each * &(&(&g - &one) * &i.recip())) };
    let paid = &each * &Rat::from(done);
    let back = &x - &left;
    cx.note(MONTHLY);
    Ok(Out::Done(Expr::list(vec![rule("still owed", shown(&left, &coin)), rule("paid back", shown(&back, &coin)), rule("interest paid until then", shown(&(&paid - &back), &coin)), rule("a month", shown(&each, &coin))])))
}
pub fn saved(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, coin), i) = (cash(cx, &a[0])?, &part(cx, &a[2])? * &Rat::frac(1, 12));
    let k = time(cx, &a[1], 12)?;
    cx.spend(20_000)?;
    let one = Rat::from(1);
    let all = if i.is_zero() { &x * &Rat::from(k) } else { &x * &(&(&(&one + &i).pow(k) - &one) * &i.recip()) };
    let paid = &x * &Rat::from(k);
    cx.note(MONTHLY);
    Ok(Out::Done(Expr::list(vec![rule("in the end", shown(&all, &coin)), rule("paid in", shown(&paid, &coin)), rule("interest", shown(&(&all - &paid), &coin))])))
}
pub fn is_growth(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| r.to_f64() > 1.0 && r.to_f64() <= 1e6)
}
pub fn read_growth(t: &str) -> Option<Expr> {
    Some(Expr::from(match t.trim() { "double" | "doubles" | "be doubled" | "twice" => 2, "triple" | "triples" | "treble" => 3, "quadruple" | "quadruples" => 4, _ => return None }))
}
pub fn rate_for(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, y) = (a[0].as_rat().map_or(0.0, |r| r.to_f64()), a[1].as_rat().map_or(0.0, |r| r.to_f64()));
    if f <= 1.0 || !(0.01..=1000.0).contains(&y) {
        return cx.refuse(No::Input, "This needs a growth to more than 1 times and a time between some days and 1000 years");
    }
    let Some(r) = Rat::from_f64((f.ln() / y).exp_m1() * 100.0) else { return cx.refuse(No::Undefined, "No rate does this") };
    cx.note("With interest added once a year");
    Ok(Out::Done(quantity(Expr::rat(round(&r, 3)), "%")))
}
pub fn rate_between(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = two(cx, &a[0], &a[1])?;
    rate_for(cx, &[Expr::rat(&y * &x.recip()), a[2].clone()])
}
fn two(cx: &Cx, a: &Expr, b: &Expr) -> R<(Rat, Rat)> {
    let ((x, c), (y, d)) = (cash(cx, a)?, cash(cx, b)?);
    if c != d && !c.is_empty() && !d.is_empty() {
        return cx.refuse(No::Input, "These are amounts in two currencies");
    }
    if y <= x {
        return cx.refuse(No::Input, "The second amount has to be more than the first one: interest makes it grow");
    }
    Ok((x, y))
}
pub fn time_between(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, y), i) = (two(cx, &a[0], &a[1])?, part(cx, &a[2])?);
    if i.is_zero() {
        return cx.refuse(No::Undefined, "Without interest it never grows");
    }
    let t = (&y * &x.recip()).to_f64().ln() / i.to_f64().ln_1p();
    let Some(r) = Rat::from_f64(t) else { return cx.refuse(No::Undefined, "No time does this") };
    cx.note(say!("With interest added once a year it is enough after {k} whole years", k = n((t - 1e-9).ceil() as i64)));
    Ok(Out::Done(quantity(Expr::rat(round(&r, 2)), "years")))
}
pub fn is_lot(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| (2..=50).contains(&v.len()) && v.iter().all(|p| matches!(p.args_of("List"), Some([k, x]) if k.as_rat().is_some_and(|k| k.to_f64() > 0.0) && price(x).is_some_and(|p| !p.0.is_neg()))))
}
/// `10 shares at 20 and 30 shares at 28`
pub fn read_lot(t: &str) -> Option<Expr> {
    let v = t.replace(", and ", " and ").replace(", ", " and ");
    let one = |p: &str| {
        let (k, x) = p.split_once(" at ").or_else(|| p.split_once(" for "))?;
        let k = k.trim().trim_end_matches("shares").trim_end_matches("share").trim_end_matches("pieces").trim_end_matches("units").trim();
        let x = x.trim().trim_end_matches(" each").trim_end_matches(" a share").trim_end_matches(" per share");
        Some(Expr::list(vec![Expr::rat(Rat::parse(k)?), crate::ask::read_price(x)?]))
    };
    v.split(" and ").map(one).collect::<Option<Vec<_>>>().map(Expr::list).filter(is_lot)
}
pub fn average_cost(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut all, mut sum, mut coin) = (Rat::from(0), Rat::from(0), None);
    for p in a[0].args() {
        let ([k, x], true) = (p.args(), is_lot(&a[0])) else { return cx.refuse(No::Input, "Write each purchase as its number and its price: {{10, 20}, {30, 28}}") };
        let (Some((x, c)), Some(k)) = (price(x), k.as_rat()) else { continue };
        if coin.get_or_insert(c.clone()) != &c {
            return cx.refuse(No::Input, "These are prices in two currencies");
        }
        sum = &sum + &(&k * &x);
        all = &all + &k;
    }
    let coin = coin.unwrap_or_default();
    Ok(Out::Done(Expr::list(vec![rule("each on average", shown(&(&sum * &all.recip()), &coin)), rule("in all", shown(&sum, &coin)), rule("pieces", Expr::rat(all))])))
}
pub fn gain(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, c), (y, d)) = (cash(cx, &a[0])?, cash(cx, &a[1])?);
    if c != d && !c.is_empty() && !d.is_empty() {
        return cx.refuse(No::Input, "These are amounts in two currencies");
    }
    let (by, coin) = (&y - &x, if c.is_empty() { d } else { c });
    let down = by.is_neg();
    let by = if down { -&by } else { by };
    let part = quantity(Expr::rat(round(&(&(&by * &x.recip()) * &Rat::from(100)), 2)), "%");
    cx.note("In percent of what was paid; fees and taxes are not in it");
    Ok(Out::Done(Expr::list(vec![rule(if down { "loss in percent" } else { "gain in percent" }, part), rule(if down { "loss" } else { "gain" }, shown(&by, &coin))])))
}
