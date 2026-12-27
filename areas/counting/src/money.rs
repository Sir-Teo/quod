//! Amounts out of coins: how many ways there are, all of them, and what cannot be paid at all.
use crate::ways::{done, int, joined, numbers, text, told, whole, wholes};
use quod_area::tables::{Column, Table};
use quod_area::{fold, say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Int;

/// Code, the coins in hundredths, and what a hundredth is called. As the area tiles has them, whose sources are the United
/// States Code, the European Central Bank and the Bank of England.
const MONEY: [(&str, &[i64], &str); 3] = [("USD", &[1, 5, 10, 25, 50, 100], "¢"), ("EUR", &[1, 2, 5, 10, 20, 50, 100, 200], "ct"), ("GBP", &[1, 2, 5, 10, 20, 50, 100, 200], "p")];
pub fn coins(e: &Expr) -> Option<Vec<i64>> {
    if let Some(c) = e.as_str() { return MONEY.iter().find(|m| m.0 == c).map(|m| m.1.to_vec()) }
    let mut v = wholes(e).filter(|v| (1..=20).contains(&v.len()) && v.iter().all(|n| (1..=1_000_000).contains(n)))?;
    v.sort_unstable();
    if v.windows(2).any(|p| p[0] == p[1]) { None } else { Some(v) }
}
pub fn is_coins(e: &Expr) -> bool {
    coins(e).is_some()
}
pub fn read_coins(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(" and ", ", ").replace(" or ", ", ").replace("half dollars", "half-dollars").replace("half dollar", "half-dollar");
    // "using 6 coins" says how many, and not which
    if !t.contains(',') && t.strip_suffix(" coins").or(t.strip_suffix(" coin")).is_some_and(|n| crate::read::number(n).is_some()) { return None }
    let t = t.trim_start_matches("coins of ").trim_start_matches("only ").trim_matches(['{', '}']).trim_end_matches(" coins").trim_end_matches(" stamps");
    let one = |w: &str| -> Option<i64> {
        let w = w.trim().trim_end_matches(" coins").trim_end_matches(" coin").trim_end_matches('s');
        match w {
            "penny" | "pennie" | "cent" => Some(1), "nickel" => Some(5), "dime" => Some(10), "quarter" => Some(25), "half-dollar" => Some(50),
            _ => w.trim_end_matches(" cent").trim_end_matches('¢').trim_end_matches(|c: char| c == 'p').trim_end_matches("-cent").trim_end_matches(" ct").trim().parse().ok(),
        }
    };
    let v: Option<Vec<i64>> = t.split(',').map(str::trim).filter(|w| !w.is_empty()).map(one).collect();
    v.map(Expr::ints).filter(is_coins)
}
pub fn said_coins(e: &Expr) -> String {
    e.as_str().map_or_else(|| numbers(&coins(e).unwrap_or_default()), |c| format!("all coins of {}", match c { "USD" => "US money", "EUR" => "the euro", _ => "British money" }))
}
/// An amount in hundredths and its money: "a dollar", "50 cents", "$1.25", "2 pounds", "37p".
pub fn amount(t: &str) -> Option<(i64, &'static str)> {
    let t = fold(t.trim());
    let t = t.trim_start_matches("exactly ");
    if let Some(n) = [("a quarter", 25), ("a dime", 10), ("a nickel", 5), ("half a dollar", 50)].iter().find(|x| x.0 == t) { return Some((n.1, "USD")) }
    let hundredths = |w: &str| { let (a, b) = w.trim().split_once('.').unwrap_or((w.trim(), "0")); if b.len() > 2 || !b.bytes().all(|c| c.is_ascii_digit()) { return None } Some(crate::read::number(a)? * 100 + format!("{b:0<2}").parse::<i64>().ok()?) };
    let signs = [("$", "USD"), ("€", "EUR"), ("£", "GBP")];
    if let Some((s, c)) = signs.iter().find(|(s, _)| t.starts_with(s)) { return Some((hundredths(&t[s.len()..])?, c)) }
    for (words, c) in [(["dollars", "dollar", "dollar bill", "bucks"], "USD"), (["euros", "euro", "euro coin", "eur"], "EUR"), (["pounds", "pound", "pound coin", "quid"], "GBP")] {
        for w in words { if let Some(n) = t.strip_suffix(w).and_then(|n| n.strip_suffix(' ')) { return Some((if n == "half a" { 50 } else { hundredths(n)? }, c)) } }
    }
    for (w, c) in [(" euro cents", "EUR"), (" euro cent", "EUR"), (" cents", "USD"), (" cent", "USD"), ("¢", "USD"), (" pence", "GBP"), ("p", "GBP")] {
        if let Some(n) = t.strip_suffix(w) { return Some((crate::read::number(n)?, c)) }
    }
    None
}
#[cfg(test)]
pub fn all_ways(n: i64, v: &[i64]) -> usize {
    assert_eq!(int(all(n, v).len() as i64), count(n, v));
    all(n, v).len()
}
fn count(n: i64, coins: &[i64]) -> Int {
    let mut v = vec![Int::ZERO; n as usize + 1];
    v[0] = Int::ONE;
    for c in coins { for s in *c as usize..v.len() { v[s] = &v[s] + &v[s - *c as usize] } }
    v.pop().unwrap_or(Int::ZERO)
}
fn named(c: i64, unit: &str) -> String {
    format!("{c}{}{unit}", if unit == "ct" { " " } else { "" })
}
/// The coins of a call and the unit; those of the amount itself are no change.
fn given(cx: &mut Cx, a: &[Expr]) -> R<(i64, Vec<i64>, &'static str)> {
    let n = whole(cx, &a[0], 0, 1_000_000, "The amount in the smallest coin")?;
    let v = coins(&a[1]).unwrap_or_default();
    let unit = a[1].as_str().and_then(|c| MONEY.iter().find(|m| m.0 == c)).map_or("", |m| m.2);
    let v: Vec<i64> = if unit.is_empty() { v } else { v.into_iter().filter(|c| *c < n).collect() };
    if !unit.is_empty() { cx.note(say!("Taken are the coins {c}{b}", c = joined(&v.iter().map(|c| named(*c, unit)).collect::<Vec<_>>()), b = if coins(&a[1]).is_some_and(|v| v.contains(&n)) { ". The one coin of the whole amount is no change and is not counted" } else { "" })) }
    cx.spend(n as u64 * v.len() as u64 * 4)?;
    Ok((n, v, unit))
}
pub fn ways(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, v, _) = given(cx, a)?;
    // One sort of coin after the other: the step shows how the number grows
    let mut last = Int::ZERO;
    for k in 1..=v.len() {
        last = count(n, &v[..k]);
        if v.len() <= 8 { cx.step("OneMoreCoin", text(format!("with {}", numbers(&v[..k]))), Expr::int(last.clone())) }
    }
    cx.note("Only how many of each coin are used counts, and not the order. There are always enough coins");
    if n > 10_000 && a[1].as_str().is_some() { cx.note("Only coins are used here and no notes. To allow others, name them all, as in: ways to make 20 with 1, 5 and 10") }
    told(cx, last)
}
fn all(n: i64, v: &[i64]) -> Vec<Vec<i64>> {
    fn go(left: i64, v: &[i64], had: &mut Vec<i64>, all: &mut Vec<Vec<i64>>) {
        let Some((c, rest)) = v.split_first() else { if left == 0 { all.push(had.clone()) } return };
        if rest.is_empty() { if left % c == 0 { had.push(left / c); all.push(had.clone()); had.pop(); } return }
        for k in (0..=left / c).rev() { had.push(k); go(left - k * c, rest, had, all); had.pop(); }
    }
    let mut out = vec![];
    go(n, v, &mut vec![], &mut out);
    out
}
fn listed(cx: &mut Cx, n: i64, v: &[i64], most: i64) -> R<Vec<Vec<i64>>> {
    let c = count(n, v);
    if c > int(most) { return cx.refuse(No::Unsupported, say!("There are {c} ways, too many to write them all down", c = Expr::int(c))) }
    // What is left over at the end is tried in vain at most once for each way to use the others
    cx.spend(v.iter().skip(1).fold(100u64, |s, c| s.saturating_mul(1 + n as u64 / *c as u64)))?;
    Ok(all(n, v))
}
/// Every way as a row, the largest coins first.
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, mut v, unit) = given(cx, a)?;
    v.reverse();
    let rows = listed(cx, n, &v, 500)?;
    if rows.is_empty() { return cx.refuse(No::Undefined, "There is no way to make this amount with these coins") }
    let mut t = vec![];
    for (k, c) in v.iter().enumerate() { t.push(Column::of(cx, &if unit.is_empty() { format!("of {c}") } else { named(*c, unit) }, &Expr::ints(rows.iter().map(|r| r[k]).collect()))?) }
    done(Table::new(t).expr(cx)?)
}
/// `FrobeniusSolve[{6, 9, 20}, 43]`: how many of each make the sum.
pub fn solve(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = wholes(&a[0]).filter(|v| (1..=20).contains(&v.len()) && v.iter().all(|c| (1..=1_000_000).contains(c))) else { return cx.refuse(No::Input, "Up to 20 whole numbers above 0 are needed, as in {6, 9, 20}") };
    let n = whole(cx, &a[1], 0, 1_000_000, "The sum")?;
    cx.spend(n as u64 * v.len() as u64 * 4)?;
    let mut rows = listed(cx, n, &v, 3000)?;
    rows.sort_unstable();
    done(Expr::list(rows.into_iter().map(Expr::ints).collect()))
}
/// The largest sum that cannot be made. For each rest when divided by the smallest number: the smallest sum with this rest.
pub fn largest_unpaid(v: &[i64]) -> Option<i64> {
    let m = *v.iter().min()?;
    let mut least = vec![i64::MAX; m as usize];
    least[0] = 0;
    let gcd = |mut a: i64, mut b: i64| { while b > 0 { (a, b) = (b, a % b) } a };
    for c in v {
        for start in 0..gcd(*c, m) {
            // Twice round the ring of rests that this number joins
            let (mut r, turns) = (start, 2 * m / gcd(*c, m));
            for _ in 0..turns {
                let to = (r + c) % m;
                if least[r as usize] < i64::MAX { least[to as usize] = least[to as usize].min(least[r as usize] + c) }
                r = to;
            }
        }
    }
    let top = *least.iter().max()?;
    if top == i64::MAX { None } else { Some(top - m) }
}
pub fn frobenius(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = wholes(&a[0]).filter(|v| (1..=50).contains(&v.len()) && v.iter().all(|c| (1..=1_000_000).contains(c))) else { return cx.refuse(No::Input, "Whole numbers from 1 to 1,000,000 are needed, as in {6, 9, 20}") };
    cx.spend(*v.iter().min().unwrap_or(&1) as u64 * v.len() as u64 * 4)?;
    match largest_unpaid(&v) {
        None => cx.refuse(No::Undefined, "All these numbers have a common divisor, so there is no largest sum that cannot be made: whatever is not divisible by it never can"),
        Some(n) => {
            cx.note(if n < 0 { "With these numbers every sum can be made" } else { "Every larger whole number can be made" });
            done(Expr::from(n))
        }
    }
}
