//! Sums that need no table: pay, what comes back every month, a bill for several people, offers, coins, markup and break-even.
use crate::ask::{linked, price, read_price, written, Piece};
use crate::past::round;
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn int(n: i64) -> Rat {
    Rat::from(n)
}
fn rule(name: impl Into<String>, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
/// In whole cents. The page says that it was rounded.
fn money(cx: &mut Cx, r: &Rat, coin: &str) -> Expr {
    let c = round(r, 2);
    if c != *r { cx.note("Money is rounded to whole cents") }
    quantity(Expr::rat(c), coin)
}
fn sum(cx: &Cx, e: &Expr) -> R<(Rat, String)> {
    match price(e) { Some(p) => Ok(p), None => cx.refuse(No::Input, "This needs an amount of money, written as a number or as Quantity[20, \"EUR\"]") }
}
fn number(cx: &Cx, e: &Expr) -> R<Rat> {
    match written(e) { Some(r) => Ok(r), None => cx.refuse(No::Input, "This needs a number written out") }
}
/// How often a year; a year has 52 weeks here, as pay slips have it.
fn often(e: &str) -> Option<Rat> {
    Some(match e { "day" => int(365), "week" => int(52), "month" => int(12), "year" => int(1), _ => return None })
}

/// `60k salary per month`, `5 dollars a day how much a year`, `15.99 a month for 3 years`.
pub fn question(v: &[Piece]) -> Option<Expr> {
    const PAY: &str = "salary wage wages pay paid earn earns earning earnings income job making make makes gross rate overtime";
    const YEARLY: &str = "salary income";
    const COST: &str = "spend spending spends cost costs costing subscription subscriptions rent coffee cigarettes smoking lunch bill bills total altogether over fee membership gym netflix save saving put aside expenses pay paying paid each every if";
    const FILL: &str = "before tax take home full time work working when same gives";
    let within = |w: &str, l: &str| l.split(' ').any(|x| x == w);
    let has = |l: &str| v.iter().any(|p| matches!(p, Piece::Word(w) if within(w, l)));
    if v.iter().any(|p| matches!(p, Piece::Other)) { return None }
    let (mut sums, mut every, mut hours, mut k) = (vec![], vec![], None, 0);
    while k < v.len() {
        match (&v[k], v.get(k + 1), v.get(k + 2)) {
            // "37.5 hours a week", "40 hour week"
            (Piece::Sum(h, None), Some(Piece::Every("hour", _)), next) if !sums.is_empty() || matches!(next, Some(Piece::Every("week", _))) => {
                let n = if matches!(next, Some(Piece::Word("a" | "per" | "each"))) { 3 } else { 2 };
                matches!(v.get(k + n), Some(Piece::Every("week", _))).then_some(())?;
                hours = Some((*h).clone());
                k += n + 1;
                continue;
            }
            (Piece::Sum(x, c), ..) => sums.push((k, (*x).clone(), *c)),
            (Piece::Every(e, _), ..) => every.push((k, *e)),
            _ => {}
        }
        k += 1;
    }
    let ((at, x, c), more) = sums.split_first().map(|(a, b)| (a.clone(), b))?;
    // 200 days are a time, and no money: how many weeks in 200 days
    if c.is_none() && matches!(v.get(at + 1), Some(Piece::Every(_, false))) { return None }
    let large = x > int(2000) && c.is_none_or(|c| matches!(c.code, "USD" | "EUR" | "GBP"));
    let amount = match c { Some(c) => crate::ask::sum_of(x, c), None => Expr::rat(x) };
    price(&amount)?;
    let (before, after): (Vec<(usize, &str)>, Vec<_>) = every.iter().copied().partition(|e| e.0 < at);
    let paid = has(PAY) && !has("spend cost costs rent subscription bill save saving coffee") || every.iter().any(|e| e.1 == "hour") || hours.is_some();
    if paid && more.is_empty() {
        if !v.iter().all(|p| match p { Piece::Word(w) => linked(w) || within(w, PAY) || within(w, FILL), _ => true }) || has("overtime") { return None }
        // "60k salary", "salary of 60000": of a year, unless the words say something else
        let near = |from: usize, to: usize| v[from..to].iter().any(|p| matches!(p, Piece::Word(w) if within(w, YEARLY)));
        let of = at > 0 && matches!(v[at - 1], Piece::Word("of" | "is"));
        // "20 an hour" and "20 hourly" say what 20 is for, and "60000 as an hourly rate" says what is asked for
        let close = |k: usize| k == at + 1 || k == at + 2 && matches!(v[at + 1], Piece::Word("a" | "an" | "per" | "each" | "every"));
        // "annual salary 52000 per month" is 52000 a year, and "annual salary 5000 per month" is 5000 a month. The words are the
        // same, so the one that somebody can live on is taken, and nothing if both or neither are
        let living = |e: &str| { let y = (&amount_of(&amount) * &match e { "hour" => int(2080), "day" => int(260), e => often(e).unwrap_or(int(1)) }).to_f64(); (10_000.0..400_000.0).contains(&y) };
        let adjective = |k: usize| matches!((&v[k], v.get(k + 1)), (Piece::Every(_, true), Some(Piece::Word(w))) if within(w, PAY));
        let (from, to) = match (&before[..], &after[..]) {
            ([a], [b]) if adjective(a.0) && a.1 != b.1 && (of || close(b.0)) => {
                let known = c.is_none_or(|c| matches!(c.code, "USD" | "EUR" | "GBP"));
                match (living(a.1), living(b.1)) { (true, false) if known => (a.1, Some(b.1)), (false, true) if known => (b.1, Some(a.1)), _ => return None }
            }
            ([], [a, b]) if close(a.0) => (a.1, Some(b.1)),
            ([a], [b]) if of || !close(b.0) => (a.1, Some(b.1)),
            ([a], [b]) => (b.1, Some(a.1)),
            ([], [a]) if !close(a.0) => near(0, v.len()).then_some(("year", Some(a.1)))?,
            ([], [a]) if at > 0 && near(0, at) && !matches!(v[a.0 - 1], Piece::Word("a" | "an" | "per") | Piece::Sum(..)) => ("year", Some(a.1)),
            ([], [a]) => (a.1, None),
            ([a], []) if of || !near(at, v.len()) && !near(0, at) => (a.1, None),
            ([a], []) => ("year", Some(a.1)),
            ([], []) if near(0, v.len()) => ("year", None),
            _ => return None,
        };
        // "60000 as an hourly rate": nobody earns that in an hour, and nothing says that it is for a year
        if large && from == "hour" && every.len() == 1 { return None }
        let to = to.filter(|t| *t != from).unwrap_or(if from == "year" { "month" } else { "year" });
        return Some(Expr::call("PayConvert", [amount, Expr::str(from), Expr::str(to)].into_iter().chain(hours.map(Expr::rat)).collect()));
    }
    if !v.iter().all(|p| match p { Piece::Word(w) => linked(w) || within(w, COST), _ => true }) || hours.is_some() { return None }
    let (from, to) = match (&before[..], &after[..]) { ([], [a, b]) => (a, b), ([a], [b]) => (b, a), _ => return None };
    // "for 3 years": the number stands in front of the last word
    let many = match more { [] => int(1), [(k, n, None)] if k + 1 == to.0 => n.clone(), _ => return None };
    if from.1 == to.1 && many == int(1) { return None }
    Some(Expr::call("RecurringCost", vec![amount, Expr::str(from.1), Expr::rat(many), Expr::str(to.1)]))
}
/// Such a call, or the lines of one with names: a bare amount may come from anywhere.
pub fn is_answer(e: &Expr) -> bool {
    let named = || e.is_list() && e.args().first().and_then(|r| r.args_of("Rule")).and_then(|r| r[0].as_str()).is_some_and(|n| matches!(n, "a year" | "a month" | "a week" | "an hour" | "prices rose by") || crate::data::GOODS.iter().any(|g| n.contains(&format!(" of {}, ", g.name))));
    named() || matches!(e.head_name(), Some("PayConvert" | "RecurringCost" | "InflationAdjust" | "CurrencyConvert" | "InflationRate" | "InflationBetween" | "InflationHistory" | "ExchangeRateHistory" | "CommodityPrice" | "CommodityHistory" | "CoinsWorth" | "MultiBuy"))
}
pub fn is_every(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| crate::ask::EVERY.iter().any(|x| x.0 == t))
}
pub fn read_every(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    crate::ask::EVERY.iter().find(|x| x.1.split('|').any(|w| w == t)).map(|x| Expr::str(x.0))
}

pub fn pay(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, coin) = sum(cx, &a[0])?;
    let (from, to, hours) = (a[1].as_str().unwrap_or(""), a[2].as_str().unwrap_or(""), number(cx, &a[3])?);
    if hours <= int(0) || hours > int(168) { return cx.refuse(No::Input, "A week has 168 hours, and the hours of work have to be more than 0 of them") }
    // So many of each in a year of work
    let count = |e: &str| match e { "hour" => &int(52) * &hours, "day" => int(260), e => often(e).unwrap_or(int(1)) };
    let year = &x * &count(from);
    if [from, to].contains(&"hour") || a[3].as_i64() != Some(40) {
        cx.note(say!("For {h} hours of work a week and 52 paid weeks a year", h = Expr::rat(hours.clone())));
    } else {
        cx.note("A year has 12 months, 52 weeks and 260 days of work here");
    }
    cx.note("Before taxes and other deductions, which differ from country to country");
    let mut v = vec![];
    for e in [to].into_iter().chain(["year", "month", "week", "hour"].into_iter().filter(|e| *e != from && *e != to)) {
        let each = money(cx, &(&year * &count(e).recip()), &coin);
        v.push(rule(format!("{} {e}", if e == "hour" { "an" } else { "a" }), each));
    }
    Ok(Out::Done(Expr::list(v)))
}
fn amount_of(e: &Expr) -> Rat {
    price(e).map_or(int(0), |p| p.0)
}
/// Hours at a wage, all of them paid alike.
pub fn hourly(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, coin), h) = (sum(cx, &a[0])?, number(cx, &a[1])?);
    if h.is_neg() || h > int(8784) { return cx.refuse(No::Input, "The hours have to lie between 0 and those of a year") }
    cx.note("Every hour at the same wage, before taxes. Hours of overtime are often paid more");
    Ok(Out::Done(money(cx, &(&x * &h), &coin)))
}
/// What a price went down by.
pub fn percent_off(cx: &mut Cx, a: &[Expr]) -> R {
    let ((was, coin), (now, unit)) = (sum(cx, &a[0])?, sum(cx, &a[1])?);
    if !coin.is_empty() && !unit.is_empty() && coin != unit { return cx.refuse(No::Input, "The two prices are in two currencies") }
    if was <= int(0) || now > was { return cx.refuse(No::Input, "The price went up or began at 0, so nothing is off") }
    let off = &was - &now;
    let v = vec![rule("off", percent(cx, &(&off * &was.recip()))), rule("saved", money(cx, &off, if coin.is_empty() { &unit } else { &coin }))];
    Ok(Out::Done(Expr::list(v)))
}
pub fn second_half(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, coin) = sum(cx, &a[0])?;
    let two = &x * &Rat::frac(3, 2);
    let v = vec![rule("for 2", money(cx, &two, &coin)), rule("for one of them", money(cx, &(&two * &Rat::frac(1, 2)), &coin)), rule("saved", percent(cx, &Rat::frac(1, 4)))];
    cx.note("Two things of the same price. If they differ, the cheaper one is mostly the one at half price");
    Ok(Out::Done(Expr::list(v)))
}
pub fn net(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, coin), r) = (sum(cx, &a[0])?, part(cx, &a[1])?);
    let net = &x * &(&int(1) + &r).recip();
    let v = vec![rule("without tax", money(cx, &net, &coin)), rule("tax", money(cx, &(&x - &net), &coin))];
    cx.note("The tax is a part of the price without tax, so taking the percentage off the full price would be too much");
    Ok(Out::Done(Expr::list(v)))
}
pub fn buy_sell(cx: &mut Cx, a: &[Expr]) -> R {
    let ((c, coin), (p, unit)) = (sum(cx, &a[0])?, sum(cx, &a[1])?);
    if !coin.is_empty() && !unit.is_empty() && coin != unit { return cx.refuse(No::Input, "The two prices are in two currencies") }
    if c <= int(0) || p <= int(0) { return cx.refuse(No::Input, "Both prices have to be above 0") }
    let gain = &p - &c;
    let v = vec![rule(if gain.is_neg() { "loss" } else { "profit" }, money(cx, &gain.abs(), if coin.is_empty() { &unit } else { &coin })), rule("margin", percent(cx, &(&gain * &p.recip()))), rule("markup", percent(cx, &(&gain * &c.recip())))];
    cx.note("A margin is a part of the price, a markup is a part of the cost");
    Ok(Out::Done(Expr::list(v)))
}
pub fn contract(cx: &mut Cx, a: &[Expr]) -> R {
    let ((each, coin), n, (first, unit)) = (sum(cx, &a[0])?, number(cx, &a[1])?, sum(cx, &a[2])?);
    if !coin.is_empty() && !unit.is_empty() && coin != unit { return cx.refuse(No::Input, "The two prices are in two currencies") }
    if n <= int(0) || !n.is_int() || n > int(1200) { return cx.refuse(No::Input, "The number of months has to be a whole number from 1 to 1200") }
    let all = &(&each * &n) + &first;
    let coin = if coin.is_empty() { unit } else { coin };
    let v = vec![rule("in all", money(cx, &all, &coin)), rule("a month on average", money(cx, &(&all * &n.recip()), &coin))];
    Ok(Out::Done(Expr::list(v)))
}
pub fn instalments(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, coin), n) = (sum(cx, &a[0])?, number(cx, &a[1])?);
    if n <= int(0) || !n.is_int() || n > int(1200) { return cx.refuse(No::Input, "The number of payments has to be a whole number from 1 to 1200") }
    let each = round(&(&x * &n.recip()), 2);
    let left = &x - &(&each * &n);
    if !left.is_zero() { let d = money(cx, &left.abs(), &coin); cx.note(say!("{n} such payments differ from the price by {d}, which goes into the last one", n = Expr::rat(n.clone()), d)) }
    cx.note("Without interest and without fees. Many such offers charge a high interest on everything if one payment is late");
    Ok(Out::Done(money(cx, &each, &coin)))
}
pub fn cash(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, coin), n) = (sum(cx, &a[0])?, number(cx, &a[1])?);
    if n <= int(0) || !n.is_int() || n > int(1000) { return cx.refuse(No::Input, "Round to a whole number of cents, such as 5") }
    let step = &n * &Rat::frac(1, 100);
    let k = &x * &step.recip();
    let down = Rat::from(k.floor());
    let rest = &k - &down;
    if rest == Rat::frac(1, 2) { cx.note("It lies just in the middle, which goes up here. Some countries round such a price down") }
    let k = if rest >= Rat::frac(1, 2) { &down + &int(1) } else { down };
    cx.note("Only the sum of a cash payment is rounded like this, and not each thing in the basket");
    Ok(Out::Done(money(cx, &(&k * &step), &coin)))
}
pub fn per_use(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, coin), n) = (sum(cx, &a[0])?, number(cx, &a[1])?);
    if n <= int(0) { return cx.refuse(No::Input, "It has to be used at least once") }
    Ok(Out::Done(money(cx, &(&x * &n.recip()), &coin)))
}
pub fn to_margin(cx: &mut Cx, a: &[Expr]) -> R {
    let m = part(cx, &a[0])?;
    cx.note("A markup is a part of the cost, a margin is a part of the price");
    Ok(Out::Done(percent(cx, &(&m * &(&int(1) + &m).recip()))))
}
pub fn to_markup(cx: &mut Cx, a: &[Expr]) -> R {
    let m = part(cx, &a[0])?;
    if m >= int(1) { return cx.refuse(No::Undefined, "A margin is a part of the price, so it stays below 100 %. A markup can be more") }
    cx.note("A margin is a part of the price, a markup is a part of the cost");
    Ok(Out::Done(percent(cx, &(&m * &(&int(1) - &m).recip()))))
}
pub fn recurring(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, coin) = sum(cx, &a[0])?;
    let (from, to, n) = (a[1].as_str().unwrap_or(""), a[3].as_str().unwrap_or(""), number(cx, &a[2])?);
    // Seven days are a week, but no whole number of weeks is a year
    let times = match (from, to) {
        ("day", "week") => int(7),
        ("week", "day") => Rat::frac(1, 7),
        _ => match (often(from), often(to)) { (Some(a), Some(b)) => &a * &b.recip(), _ => return cx.refuse(No::Input, "Say how often: \"day\", \"week\", \"month\" or \"year\"") },
    };
    if n <= int(0) { return cx.refuse(No::Input, "The time has to be longer than 0") }
    let times = &times * &n;
    if !times.is_int() {
        cx.note(say!("Counted as {n} times on average", n = shown(&times, 2)));
    } else if from != "month" || to != "year" {
        cx.note(say!("Counted as {n} times", n = Expr::rat(times.clone())));
    }
    if from == "day" && to == "year" { cx.note("In a leap year it is one day more") }
    if from == "week" && to == "year" { cx.note("A year has 52 weeks and one day, so every few years a payment falls into it 53 times") }
    let v = money(cx, &(&x * &times), &coin);
    Ok(Out::Done(v))
}
pub fn overtime(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, coin) = sum(cx, &a[0])?;
    let (h, normal, k) = (number(cx, &a[1])?, number(cx, &a[2])?, number(cx, &a[3])?);
    if h.is_neg() || h > int(168) || normal.is_neg() || k < int(1) { return cx.refuse(No::Input, "The hours have to lie between 0 and 168, and the factor for overtime at 1 or above") }
    let over = if h > normal { &h - &normal } else { int(0) };
    let base = &(&h - &over) * &x;
    let more = &(&over * &x) * &k;
    if normal.is_zero() {
        cx.note(say!("Every hour counts as overtime, paid {k} times. When that begins, and how much it is, stands in the contract or the law of the country", k = Expr::rat(k.clone())));
        return Ok(Out::Done(money(cx, &more, &coin)));
    }
    cx.note(say!("Hours above {n} a week are paid {k} times, as US law has it for most jobs. Contracts and other countries differ", n = Expr::rat(normal.clone()), k = Expr::rat(k.clone())));
    let v = [("pay", &base + &more), ("for the normal hours", base), ("for overtime", more)].map(|(n, v)| rule(n, money(cx, &v, &coin)));
    Ok(Out::Done(Expr::list(v.into())))
}

// ---------- shares and offers ----------

/// `40%`, `40 percent`, or 40 where only a percentage can stand.
pub fn read_percent(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let n = ["%", "percent", "per cent"].iter().find_map(|s| t.strip_suffix(s)).unwrap_or(&t);
    quod_area::unit::exact(n.trim()).map(|v| quantity(v, "%")).filter(is_percent)
}
pub fn is_percent(e: &Expr) -> bool {
    share(e).is_some_and(|r| !r.is_neg())
}
/// `40 %` as 0.4
fn share(e: &Expr) -> Option<Rat> {
    match e.args_of("Quantity") { Some([v, u]) if u.as_str() == Some("%") => Some(&written(v)? * &Rat::frac(1, 100)), _ => None }
}
pub fn part(cx: &Cx, e: &Expr) -> R<Rat> {
    match share(e) { Some(r) => Ok(r), None => cx.refuse(No::Input, "This needs a percentage, such as Quantity[18, \"%\"]") }
}
fn percent(cx: &mut Cx, r: &Rat) -> Expr {
    rounded(cx, &(r * &int(100)), 2)
}
/// A percentage with at most so many places, and a note if digits were left out.
fn rounded(cx: &mut Cx, r: &Rat, places: i64) -> Expr {
    if round(r, places) != *r { cx.note(say!("Percentages are rounded to {places} decimal places", places = Expr::from(places))) }
    quantity(shown(r, places), "%")
}
/// The number itself if it ends after so many places, else a decimal: a rounded number is no fraction.
fn shown(r: &Rat, places: i64) -> Expr {
    let v = round(r, places);
    if v == *r { return Expr::rat(v) }
    let front = v.abs().floor().to_string();
    Expr::dec(v, (places as usize + if front == "0" { 0 } else { front.len() }) as u32)
}
/// Of every `get` things `pay` are paid.
pub fn offer(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(get), Some(paid), (x, coin)) = (a[0].as_i64(), a[1].as_i64(), sum(cx, &a[2])?) else { return cx.refuse(No::Input, "An offer needs whole numbers: MultiBuy[3, 2, 4.99] is 3 for the price of 2") };
    if paid < 1 || get <= paid || get > 1000 { return cx.refuse(No::Input, "An offer gives more things than are paid, such as 3 for the price of 2") }
    let n = a[3].as_i64().filter(|n| *n != 0).unwrap_or(get);
    if !(1..=1_000_000).contains(&n) { return cx.refuse(No::Input, "The number of things has to be 1 or more") }
    let count = n / get * paid + (n % get).min(paid);
    let total = &x * &int(count);
    let v = vec![rule(format!("for {n}"), money(cx, &total, &coin)), rule("for one of them", money(cx, &(&total * &Rat::frac(1, n)), &coin)), rule("saved", percent(cx, &(&int(1) - &Rat::frac(count, n))))];
    if n % get != 0 { cx.note(say!("Of {n} things {k} are paid: the offer counts whole groups of {g}", n = Expr::from(n), k = Expr::from(count), g = Expr::from(get))) }
    Ok(Out::Done(Expr::list(v)))
}
pub fn markup(cx: &mut Cx, a: &[Expr]) -> R {
    let ((cost, coin), m) = (sum(cx, &a[0])?, part(cx, &a[1])?);
    let price = &cost * &(&int(1) + &m);
    let gain = &price - &cost;
    let mut v = vec![rule("price", money(cx, &price, &coin)), rule("profit", money(cx, &gain, &coin))];
    if !price.is_zero() { v.push(rule("margin", percent(cx, &(&gain * &price.recip())))) }
    cx.note("A markup is a part of the cost, a margin is a part of the price");
    Ok(Out::Done(Expr::list(v)))
}
/// The part of the cost that a part of the price comes to.
fn over_cost(cx: &mut Cx, m: &Rat) -> R<Expr> {
    if *m >= int(1) { return cx.refuse(No::Undefined, "A margin is a part of the price, so it stays below 100 %. A markup can be more") }
    Ok(percent(cx, &(m * &(&int(1) - m).recip())))
}
pub fn margin(cx: &mut Cx, a: &[Expr]) -> R {
    let ((cost, coin), m) = (sum(cx, &a[0])?, part(cx, &a[1])?);
    let up = over_cost(cx, &m)?;
    let price = &cost * &(&int(1) - &m).recip();
    let gain = &price - &cost;
    let v = vec![rule("price", money(cx, &price, &coin)), rule("profit", money(cx, &gain, &coin)), rule("markup", up)];
    cx.note("A margin is a part of the price, a markup is a part of the cost");
    Ok(Out::Done(Expr::list(v)))
}
pub fn commission(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, coin), m) = (sum(cx, &a[0])?, part(cx, &a[1])?);
    let c = &x * &m;
    let v = vec![rule("commission", money(cx, &c, &coin)), rule("what is left", money(cx, &(&x - &c), &coin))];
    Ok(Out::Done(Expr::list(v)))
}
pub fn break_even(cx: &mut Cx, a: &[Expr]) -> R {
    let ((fixed, _), (p, coin), (c, _)) = (sum(cx, &a[0])?, sum(cx, &a[1])?, sum(cx, &a[2])?);
    if p <= c { return cx.refuse(No::Undefined, "Each piece costs as much as it brings in, or more, so there is no number of pieces from which on it pays") }
    let n = &fixed * &(&p - &c).recip();
    let up = -&Rat::from((-&n).floor());
    if up != n { cx.note(say!("It is reached between {a} and {b} pieces", a = Expr::rat(&up - &int(1)), b = Expr::rat(up.clone()))) }
    cx.note(say!("Each piece brings in {d} more than it costs", d = quantity(Expr::rat(&p - &c), &coin)));
    let v = vec![rule("pieces", Expr::rat(up.clone())), rule("sales", money(cx, &(&up * &p), &coin))];
    Ok(Out::Done(Expr::list(v)))
}
pub fn depreciation(cx: &mut Cx, a: &[Expr]) -> R {
    let ((new, coin), (rest, _), y) = (sum(cx, &a[0])?, sum(cx, &a[1])?, number(cx, &a[2])?);
    if y <= int(0) || y > int(1000) || rest > new { return cx.refuse(No::Input, "The value at the end has to be below the price, and the time between 0 and 1000 years") }
    let each = &(&new - &rest) * &y.recip();
    let mut v = vec![rule("a year", money(cx, &each, &coin))];
    if !new.is_zero() { v.push(rule("of the price", percent(cx, &(&each * &new.recip())))) }
    if let Some(n) = y.to_i64().filter(|_| y.is_int()).filter(|n| (2..=12).contains(n)) {
        for k in 1..n { v.push(rule(format!("value after {k} {}", if k == 1 { "year" } else { "years" }), money(cx, &(&new - &(&each * &int(k))), &coin))) }
    }
    cx.note("The same amount every year (straight line). What a used thing sells for falls faster at first, and taxes have rules of their own");
    Ok(Out::Done(Expr::list(v)))
}
pub fn seventy_two(cx: &mut Cx, a: &[Expr]) -> R {
    let r = part(cx, &a[0])?;
    if r.is_zero() { return cx.refuse(No::Undefined, "Without interest nothing doubles") }
    let p = &r * &int(100);
    let exact = std::f64::consts::LN_2 / r.to_f64().ln_1p();
    if r > Rat::frac(1, 5) || r < Rat::frac(1, 50) { cx.note("The rule is made for rates between 2 % and 20 %, and is less close here") }
    cx.note("72 divided by the rate in percent, for interest that is added every year");
    let years = |v: Expr| quantity(v, "years");
    Ok(Out::Done(Expr::list(vec![rule("doubles after about", years(Expr::rat(round(&(&int(72) * &p.recip()), 1)))), rule("worked out exactly", years(Expr::rat(round(&Rat::from_f64(exact).unwrap_or(int(0)), 2))))])))
}
pub fn effective(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, n) = (part(cx, &a[0])?, a[1].as_i64().unwrap_or(0));
    if !(1..=366).contains(&n) || r > int(10) { return cx.refuse(No::Input, "Interest can be added between once and 366 times a year, at a rate of up to 1000 %") }
    let v = &(&int(1) + &(&r * &Rat::frac(1, n))).pow(n) - &int(1);
    let p = percent_long(cx, &(&r * &Rat::frac(1, n)));
    cx.note(say!("Each of {n} times a year {p} is added, and earns interest from then on", n = Expr::from(n), p));
    let v = percent_long(cx, &v);
    Ok(Out::Done(v))
}
fn percent_long(cx: &mut Cx, r: &Rat) -> Expr {
    rounded(cx, &(r * &int(100)), 4)
}
pub fn read_times(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let n = [("yearly", 1), ("annually", 1), ("half-yearly", 2), ("semiannually", 2), ("twice a year", 2), ("quarterly", 4), ("monthly", 12), ("weekly", 52), ("daily", 365)].iter().find(|x| x.0 == t).map(|x| x.1);
    n.or_else(|| ["times a year", "times per year", "times"].iter().find_map(|s| t.strip_suffix(s))?.trim().parse().ok()).map(Expr::from).filter(is_times)
}
pub fn is_times(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| (1..=366).contains(&n))
}

// ---------- coins ----------

/// Coins and notes with names of their own, in cents.
pub const PIECES: &[(&str, i64, &str)] = &[("penny", 1, "$"), ("pennies", 1, "$"), ("cent", 1, "$"), ("cents", 1, "$"), ("nickel", 5, "$"), ("nickels", 5, "$"), ("dime", 10, "$"), ("dimes", 10, "$"), ("quarter", 25, "$"), ("quarters", 25, "$"), ("half dollar", 50, "$"), ("half dollars", 50, "$"), ("fiver", 500, "GBP"), ("fivers", 500, "GBP"), ("tenner", 1000, "GBP"), ("tenners", 1000, "GBP")];
/// Only among coins: "how many dollars are 20 euros" is about an exchange.
const DOLLARS: &[(&str, i64, &str)] = &[("dollar", 100, "$"), ("dollars", 100, "$")];
/// `quarters`, `20p coins`, `5 dollar bills`, `50 euro notes`: what one of them is worth.
pub fn read_coin(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    if let Some(p) = PIECES.iter().find(|p| p.0 == t) { return Some(quantity(Expr::rat(Rat::frac(p.1, 100)), p.2)) }
    let t = ["coins", "coin", "bills", "bill", "notes", "note", "pieces", "piece"].iter().find_map(|w| t.strip_suffix(w))?.trim();
    read_price(t).filter(|e| e.as_rat().is_none() && is_coin(e))
}
pub fn is_coin(e: &Expr) -> bool {
    price(e).is_some_and(|p| p.0 > int(0) && !p.1.is_empty())
}
pub fn coins(cx: &mut Cx, a: &[Expr]) -> R {
    let ((c, unit), (x, coin)) = (sum(cx, &a[0])?, sum(cx, &a[1])?);
    if !coin.is_empty() && coin != unit { return cx.refuse(No::Input, "The coin and the amount are in two currencies") }
    if c.is_zero() { return cx.refuse(No::Input, "The coin has to be worth something") }
    let n = Rat::from((&x * &c.recip()).floor());
    let left = &x - &(&n * &c);
    if !left.is_zero() { cx.note(say!("{r} is left over", r = quantity(Expr::rat(left), &unit))) }
    Ok(Out::Done(Expr::rat(n)))
}
/// `buy 2 get 1 free on $15`: three things for the price of two.
pub fn read_offer(t: &str) -> Option<Expr> {
    let t = t.to_lowercase().replace([',', '?'], " ").replace(" one ", " 1 ").replace(" two ", " 2 ").replace(" three ", " 3 ");
    let w: Vec<&str> = t.split_whitespace().filter(|w| !matches!(*w, "and" | "on" | "at" | "for" | "each" | "with")).collect();
    let ["buy", a, "get", b, "free", price @ ..] = &w[..] else { return None };
    let (a, b): (i64, i64) = (a.parse().ok()?, b.parse().ok()?);
    ((1..100).contains(&a) && (1..100).contains(&b)).then_some(())?;
    Some(Expr::call("MultiBuy", vec![Expr::from(a + b), Expr::from(a), read_price(&price.join(" "))?]))
}
/// `3 quarters, 2 dimes and a penny`: at least two sorts, because 3 quarters alone may be a fraction.
pub fn read_heap(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace(" and ", ", ").replace([',', '+'], " ");
    let w: Vec<&str> = t.split_whitespace().collect();
    let (mut v, mut k) = (vec![], 0);
    while k < w.len() {
        let n = if matches!(w[k], "a" | "one") { 1 } else { w[k].parse::<i64>().ok().filter(|n| (1..1_000_000).contains(n))? };
        let (p, used) = (1..3usize).rev().filter(|j| k + j < w.len()).find_map(|j| Some((PIECES.iter().chain(DOLLARS).find(|p| p.0 == w[k + 1..=k + j].join(" "))?, j)))?;
        v.push(Expr::list(vec![Expr::from(n), quantity(Expr::rat(Rat::frac(p.1, 100)), p.2)]));
        k += used + 1;
    }
    Some(Expr::list(v)).filter(is_heap)
}
pub fn is_heap(e: &Expr) -> bool {
    let v = if e.is_list() { e.args() } else { &[] };
    let one = |x: &Expr| match x.args_of("List") { Some([n, c]) => n.as_i64().filter(|n| (1..1_000_000).contains(n)).and(price(c)), _ => None };
    let of: Option<Vec<_>> = v.iter().map(one).collect();
    v.len() > 1 && v.len() < 20 && of.is_some_and(|v| v.iter().all(|c| c.1 == v[0].1 && !c.1.is_empty() && c.0 > int(0)))
}
pub fn said_heap(e: &Expr) -> String {
    let name = |n: i64, c: &Expr| price(c).and_then(|(v, u)| PIECES.iter().chain(DOLLARS).filter(|p| p.2 == u && Rat::frac(p.1, 100) == v).nth((n > 1) as usize)).map_or_else(|| c.to_string(), |p| p.0.into());
    e.args().iter().filter_map(|x| x.args_of("List")).map(|x| format!("{} {}", x[0], name(x[0].as_i64().unwrap_or(0), &x[1]))).collect::<Vec<_>>().join(", ")
}
pub fn heap(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut s, mut unit) = (int(0), String::new());
    for x in a[0].args() {
        let (v, u) = sum(cx, &x.args()[1])?;
        s = &s + &(&v * &number(cx, &x.args()[0])?);
        unit = u;
    }
    Ok(Out::Done(money(cx, &s, &unit)))
}
