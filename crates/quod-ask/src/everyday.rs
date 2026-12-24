//! Shopping, cooking, sport and small puzzles in everyday words. The wording is free, the numbers are not: a question is
//! only answered when every number in it has a part in the answer.
use crate::found::*;
use crate::page::*;
use crate::words::*;
use quod_engine::units;
use quod_area::unit::size;
use quod_num::Rat;

const AREA: &str = "everyday";
fn n(k: i64) -> Rat {
    Rat::from(k)
}
fn exact(read: String, title: &str, line: String, v: &Rat, why: &str) -> Found {
    let mut f = Found::new(AREA, read).answer(title, vec![line.into()], Grade::EXACT, why);
    f.answer.as_mut().unwrap().value = Some(quod_expr::Expr::rat(v.clone()));
    f
}
const PLAIN: &str = "Exact arithmetic";

// ---------- money ----------
/// An amount with the sign it was written with: £13.47, 2.30, 45p, 20 euros
#[derive(Clone, Debug, PartialEq)]
struct Money {
    v: Rat,
    sign: &'static str,
}
fn money(t: &str) -> Option<Money> {
    let t = t.trim().trim_end_matches([',', '?', '.']).trim();
    for s in ["£", "$", "€", "₹", "¥"] {
        if let Some(r) = t.strip_prefix(s) {
            return Some(Money { v: crate::numbers::rational(r)?, sign: s });
        }
    }
    for (w, s, k) in [("pounds", "£", 1), ("pound", "£", 1), ("euros", "€", 1), ("euro", "€", 1), ("dollars", "$", 1), ("dollar", "$", 1), ("pence", "£", 100), ("p", "£", 100), ("cents", "$", 100), ("cent", "$", 100), ("c", "$", 100)] {
        if let Some(r) = t.strip_suffix(w).map(str::trim_end).filter(|r| r.ends_with(|c: char| c.is_ascii_digit())) {
            return Some(Money { v: crate::numbers::rational(r)? / n(k), sign: s });
        }
    }
    t.starts_with(|c: char| c.is_ascii_digit() || c == '.').then_some(())?;
    Some(Money { v: crate::numbers::rational(t)?, sign: "" })
}
fn sum(sign: &str, v: &Rat) -> String {
    let c = crate::numbers::round_to(v, 2);
    let cents = (c.abs() * n(100)).to_i64_floor();
    format!("{}{sign}{}.{:02}", if c.is_neg() { "-" } else { "" }, cents / 100, cents % 100)
}
trait Floor {
    fn to_i64_floor(&self) -> i64;
}
impl Floor for Rat {
    fn to_i64_floor(&self) -> i64 {
        self.floor().to_i64().unwrap_or(0)
    }
}
/// One sign for the whole question; £ next to $ is a question about exchange rates.
fn one_sign(ms: &[&Money]) -> Option<&'static str> {
    let mut s = ms.iter().map(|m| m.sign).filter(|s| !s.is_empty());
    let first = s.next().unwrap_or("");
    s.all(|x| x == first).then_some(first)
}
/// Words for a thing that is bought: no numbers, at most four words
fn thing(t: &str) -> bool {
    !t.chars().any(|c| c.is_ascii_digit() || "%£$€=<>".contains(c)) && t.split(' ').count() <= 4
}
fn change(t: &str) -> Reply {
    let r = try_fit(t, &["(what|how) (is|much) (the|my) change (do) (i) (get) from|out-of * if|when|after|for (i) (spend|spent|pay|paid|buy|bought|spending) *", "(what|how) (is|much) (the|my) change for * from *", "(i) (pay|paid|have|had) (with) * and (i) (spend|spent|pay|paid) * (what|how) (is|much) (the|my) change (do) (i) (get)", "(i) (pay|paid) * with * (what|how) (is|much) (the|my) change (do) (i) (get)", "(i) (pay|paid) for * costing * with * (what|how) (is|much) (the|my) change (do) (i) (get)"], |c| {
        let from_last = fits(t, "(what|how) (is|much) (the|my) change for * from *").len() + fits(t, "(i) (pay|paid) * with * (what|how) (is|much) (the|my) change (do) (i) (get)").len() > 0;
        let (a, b) = if c.len() == 3 { (c[2], c[1]) } else if from_last { (c[1], c[0]) } else { (c[0], c[1]) };
        Some((money(a)?, money(b)?))
    });
    let (a, b) = r?;
    let s = one_sign(&[&a, &b])?;
    let d = &a.v - &b.v;
    if d.is_neg() {
        return Some(Err(format!("{} is not enough to pay {}", sum(s, &a.v), sum(s, &b.v))));
    }
    Some(Ok(exact(format!("change from {} for {}", sum(s, &a.v), sum(s, &b.v)), "Change", sum(s, &d), &d, PLAIN).steps(vec![Step::new("Take the price from the money", format!("{} - {} = {}", sum(s, &a.v), sum(s, &b.v), sum(s, &d)))])))
}
/// 2.5kg of potatoes at £1.20 per kg, 6 pens at 0.30 each
fn by_price(t: &str) -> Reply {
    try_fit(t, &["(how|what) (much|is|does|do) (is|are|for|do|does|the) (cost|price) (of) * at * per|a|an|each|every *", "(how|what) (much|is|does|do) (is|are|for|do|does|the) (cost|price) (of) * at * each (cost)", "(how|what) (much|is|does|do) (is|are|for|do|does|the) (cost|price) (of) * at * apiece"], |c| {
        let p = money(c[1])?;
        let (amount, what) = match c[0].split_once(" of ") {
            Some((a, w)) => (a.trim(), w.trim()),
            None => (c[0], ""),
        };
        if !thing(what) {
            return None;
        }
        let k = amount.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '/' | ' '))).unwrap_or(amount.len());
        let v = crate::numbers::rational(amount[..k].trim())?;
        let unit = amount[k..].trim();
        let (count, per) = match c.get(2) {
            // 2.5 kg at a price per kg; 300 g at a price per kg
            Some(u) => {
                let u = u.trim_end_matches(" cost");
                let f = units::convert(&v, unit, u).and_then(Result::ok).map(|c| c.value).or((unit == u || unit == format!("{u}s")).then(|| v.clone()))?;
                (f, format!(" per {u}"))
            }
            None if thing(unit) => (v.clone(), " each".into()),
            None => return None,
        };
        let total = &count * &p.v;
        let of = if what.is_empty() { String::new() } else { format!(" of {what}") };
        let f = exact(format!("the price of {amount}{of} at {}{per}", sum(p.sign, &p.v)), "Price", sum(p.sign, &total), &total, PLAIN);
        Some(Ok(f.steps(vec![Step::new("Amount times price", format!("{} * {} = {}", crate::numbers::plain(&count), sum(p.sign, &p.v), sum(p.sign, &total)))])))
    })
}
/// 6 eggs for 1.50 or 10 eggs for 2.30
fn cheaper(t: &str) -> Reply {
    try_fit(t, &["(which|what) (one) (is|gives) (the) cheaper|better|best|cheapest (value|deal|buy) (value|deal|buy|for|money) *", "(is) * or * (which|what) (one) (is) (the) cheaper|better|best|cheapest (value|deal|buy)", "* or * better|cheaper|best (value|deal|buy)"], |c| {
        let text = if c.len() == 1 { c[0].to_string() } else { format!("{} or {}", c[0], c[1]) };
        let text = text.trim_end_matches("which").trim_start_matches("for money ").trim();
        let sep = if text.contains(" or ") { " or " } else if text.contains(" vs ") { " vs " } else { ", " };
        let offers: Vec<(Rat, String, Money, String)> = text.split(sep).map(|o| {
            let o = o.trim().trim_end_matches([',', '?']);
            let (a, p) = o.rsplit_once(" for ").or(o.rsplit_once(" at ")).or(o.rsplit_once(" costing "))?;
            let k = a.find(|c: char| c.is_alphabetic()).unwrap_or(a.len());
            let v = crate::numbers::rational(a[..k].trim()).filter(|v| !v.is_zero())?;
            Some((v, a[k..].trim().to_string(), money(p)?, o.to_string()))
        }).collect::<Option<_>>()?;
        let [a, b, ..] = &offers[..] else { return None };
        let sign = one_sign(&offers.iter().map(|o| &o.2).collect::<Vec<_>>())?;
        // 500 g against 1.2 kg: everything in the unit of the first
        let word = |t: &str| t.split(" of ").next().unwrap_or("").to_string();
        let unit = word(&a.1);
        let stem = |t: &str| t.trim_end_matches('s').to_string();
        let count = |o: &(Rat, String, Money, String)| -> Option<Rat> {
            let u = word(&o.1);
            if stem(&u) == stem(&unit) || u.is_empty() || unit.is_empty() { Some(o.0.clone()) } else { units::convert(&o.0, &u, &unit)?.ok().map(|c| c.value) }
        };
        let each: Vec<Rat> = offers.iter().map(|o| Some(&o.2.v / &count(o)?)).collect::<Option<_>>()?;
        let best = each.iter().min()?;
        let one = if unit.is_empty() { word(&b.1) } else { unit.clone() };
        let one = if one.is_empty() || units::convert(&n(1), &one, &one).and_then(Result::ok).is_some() { one } else { stem(&one) };
        let show = |v: &Rat| format!("{sign}{}", short(&quod_expr::Expr::rat(v.clone()), 4));
        let winners: Vec<&str> = offers.iter().zip(&each).filter(|x| x.1 == best).map(|x| &x.0 .3[..]).collect();
        let line = if winners.len() == offers.len() { "They cost the same for the amount".to_string() } else { winners.join(" and ") };
        let rows = offers.iter().zip(&each).map(|(o, v)| vec![o.3.clone(), show(v)]).collect();
        let head = if one.is_empty() { "for one".to_string() } else { format!("for 1 {one}") };
        Some(Ok(exact(format!("the cheaper of {}", offers.iter().map(|o| o.3.clone()).collect::<Vec<_>>().join(" and ")), "Cheaper", line, best, "Exact arithmetic with the price for one").table("Price for one", &["offer", &head], rows)))
    })
}
/// 3 for 2, buy one get one free
fn small(t: &str) -> Option<i64> {
    match t { "one" | "a" | "another" => Some(1), "two" => Some(2), "three" => Some(3), "four" => Some(4), "five" => Some(5), t => t.parse().ok() }
}
fn offer(t: &str) -> Reply {
    let (get, pay, rest) = try_fit(t, &["(there) (is) (a|an) * for * (offer|deal) (on) *"], |c| Some((small(c[0])?, small(c[1])?, c[2]))).or_else(|| try_fit(t, &["(there) (is) (a) (offer) buy * get * (half) free (on) *"], |c| if has_word(t, &["half price"]) { None } else { let (a, b) = (small(c[0])?, small(c[1])?); Some((a + b, a, c[2])) }))?;
    if !(get > pay && pay > 0 && get < 20) {
        return None;
    }
    let (price, count) = try_fit(rest, &["* at * each (what|how) (much|do|is|does) (for|do|are|is|does|the) (cost) (of) *", "at * (each) (what|how) (much|do|is|does) (for|do|are|is|does|the) (cost) (of) *", "* costing|cost * each (what|how) (much|do|is|does) (for|do|are|is|does|the) (cost) (of) *"], |c| {
        let (p, k) = if c.len() == 3 { thing(c[0]).then_some((c[1], c[2]))? } else { (c[0], c[1]) };
        let k = k.trim_end_matches(['?', '.']).trim_end_matches(" cost");
        let (k, w) = k.split_once(' ').unwrap_or((k, ""));
        Some((money(p)?, small(k).filter(|_| thing(w)).filter(|k| *k > 0)?))
    })?;
    // What is left over costs its full price, but never more than another whole offer
    let paid = count / get * pay + (count % get).min(pay);
    let total = n(paid) * &price.v;
    let s = price.sign;
    Some(Ok(exact(format!("{count} at {} each with {get} for {pay}", sum(s, &price.v)), "Price", sum(s, &total), &total, PLAIN).steps(vec![Step::words(format!("Of every {get} you pay for {pay}, so of {count} you pay for {paid}")), Step::new("Times the price", format!("{paid} * {} = {}", sum(s, &price.v), sum(s, &total)))]).as_usual(format!("{get} for {pay} means that {get} of them cost as much as {pay}"))))
}
/// A given rate of exchange
fn exchange(t: &str) -> Reply {
    const NAMES: &[(&str, &str, &str)] = &[("dollars|dollar|usd|us dollars|$", "dollars", "$"), ("euros|euro|eur|€", "euros", "€"), ("pounds|pound|gbp|sterling|£", "pounds", "£"), ("yen|jpy|¥", "yen", "¥"), ("francs|franc|chf", "francs", "CHF "), ("rupees|rupee|inr", "rupees", "₹")];
    let coin = |w: &str| NAMES.iter().find(|n| n.0.split('|').any(|x| x.eq_ignore_ascii_case(w.trim())));
    let amount = |t: &str| {
        let t = t.trim();
        let k = t.find(|c: char| c.is_ascii_digit())?;
        let e = t.rfind(|c: char| c.is_ascii_digit())? + 1;
        let w = format!("{}{}", &t[..k], &t[e..]);
        Some((crate::numbers::rational(&t[k..e])?, coin(&w)?))
    };
    try_fit(t, &["(convert|what|how) (is|much) (is) * (to|in|into) (to|in|into) * (at|with|if|when) (a|an|the) (exchange) (rate) (of) (is) * per|to-the|for-a|a *", "(convert|what|how) (is|much) (is) * (at|with|if|when) (a|an|the) (exchange) (rate) (of) (is) * per|to-the|for-a|a *", "(convert|what|how) (is|much) (is) * to|in|into * (at|with|if|when) (a|an|the) (exchange) rate (of) (is) *", "(convert|what|how) (is|much) (is) * to|in|into * at *", "(convert|what|how) (is|much) (is) * in|to|into * if|when|at 1 * =|is|equals|buys *"], |c| {
        let (v, from) = amount(c[0])?;
        let bare = |t: &str| crate::numbers::rational(t.trim_end_matches(['?', '.']));
        let (rate, to) = match c.len() {
            4 => { let (to, (r, x)) = (coin(c[1])?, amount(c[2])?); (c[3].trim_end_matches('?') != "" && x.1 == to.1 && coin(c[3].trim_end_matches('?'))?.1 == from.1).then_some((r, to))? }
            3 => { let (r, x) = amount(c[1])?; (coin(c[2].trim_end_matches('?'))?.1 == from.1).then_some((r, x))? }
            _ => (bare(c[1].rsplit(' ').next()?).filter(|_| c[1].split(' ').count() == 1).or_else(|| None)?, from),
        };
        if to.1 == from.1 {
            return None;
        }
        let r = &v * &rate;
        Some(Ok(exact(format!("{} {} at {} {} for one {}", crate::numbers::plain(&v), from.1, crate::numbers::plain(&rate), to.1, from.1.trim_end_matches('s')), "Exchanged", format!("{}{}", to.2, sum("", &r)), &r, "Exact arithmetic with the rate you gave").steps(vec![Step::new("Times the rate", format!("{} * {} = {}", crate::numbers::plain(&v), crate::numbers::plain(&rate), crate::numbers::plain(&r)))]).note("Quod has no live exchange rates: this is the rate in the question.")))
    }).or_else(|| try_fit(t, &["(convert|what|how) (is|much) (is) * to|in|into * (at|with) (a|an|the) (exchange) (rate) (of) *"], |c| {
        let ((v, from), to) = (amount(c[0])?, coin(c[1])?);
        let rate = crate::numbers::rational(c[2].trim_end_matches(['?', '.'])).filter(|r| !r.is_zero() && !r.is_neg())?;
        if to.1 == from.1 {
            return None;
        }
        let r = &v * &rate;
        Some(Ok(exact(format!("{} {} at {} {} for one {}", crate::numbers::plain(&v), from.1, crate::numbers::plain(&rate), to.1, from.1.trim_end_matches('s')), "Exchanged", format!("{}{}", to.2, sum("", &r)), &r, "Exact arithmetic with the rate you gave").as_usual(format!("The rate is read as {} for one {}", to.1, from.1.trim_end_matches('s'))).note("Quod has no live exchange rates: this is the rate in the question.")))
    }))
}
/// Bought for 120, sold for 150
fn profit(t: &str) -> Reply {
    let (a, b) = try_fit(t, &["(if) (i) (he|she|we|they|someone) (a) bought|buys|buy * for * and sold|sells|sell (it|them|this|that) (for|at) * (what|find|how) (is|was|much) (my|the|his|her) (percentage|percent) (percentage|percent|%) (profit|loss|gain) (percentage|percent|%) (did|do) (i) (make)", "* bought for * and sold for * (what|find|how) (is|was|much) (my|the|his|her) (percentage|percent) (profit|loss|gain) (percentage|percent)"], |c| Some((money(c[1])?, money(c[2])?)).filter(|_| thing(c[0])))?;
    let s = one_sign(&[&a, &b])?;
    if a.v.is_zero() {
        return None;
    }
    let d = &b.v - &a.v;
    let share = &(&d / &a.v) * &n(100);
    let word = if d.is_neg() { "Loss" } else { "Profit" };
    let p = short(&quod_expr::Expr::rat(share.abs()), 6);
    Some(Ok(exact(format!("bought for {}, sold for {}", sum(s, &a.v), sum(s, &b.v)), word, format!("{}{p}% ({})", if all_digits(&share, 6) { "" } else { "≈ " }, sum(s, &d.abs())), &share, PLAIN).steps(vec![Step::new(word, format!("{} - {} = {}", sum(s, &b.v), sum(s, &a.v), sum(s, &d))), Step::new("As a share of the price paid", format!("{} / {} = {p}%", sum(s, &d.abs()), sum(s, &a.v)))])))
}
/// A car loses 15% of its value every year
fn yearly(t: &str) -> Reply {
    let lo = t.to_lowercase();
    let w: Vec<&str> = lo.split_whitespace().map(|w| w.trim_end_matches(['.', ',', '?', ';'])).filter(|w| !w.is_empty()).collect();
    let down = w.iter().any(|w| matches!(*w, "loses" | "lose" | "depreciates" | "falls" | "drops" | "decreases" | "depreciation" | "shrinks"));
    let up = w.iter().any(|w| matches!(*w, "gains" | "rises" | "grows" | "increases" | "appreciates"));
    if up == down {
        return None;
    }
    let p: Vec<usize> = (0..w.len()).filter(|k| w[*k].ends_with('%')).collect();
    let y: Vec<usize> = (0..w.len()).filter(|k| w.get(k + 1).is_some_and(|u| matches!(*u, "years" | "year")) && w[*k].chars().all(|c| c.is_ascii_digit())).collect();
    let m: Vec<usize> = (0..w.len()).filter(|k| !p.contains(k) && !y.contains(k) && w[*k].contains(|c: char| c.is_ascii_digit())).collect();
    let ([p], [y], [m]) = (&p[..], &y[..], &m[..]) else { return None };
    const KNOWN: &str = "a an the my his her its it car house home flat phone laptop computer van bike motorbike boat machine painting investment population town city village loses lose depreciates falls drops decreases shrinks gains rises grows increases appreciates by of value worth in price every each per year years annually yearly cost costs bought for was is new now after what how much will be at originally starts with and if then people has initial initially size does have";
    if !w.iter().enumerate().all(|(k, w)| k == *p || k == *y || k == *m || KNOWN.split(' ').any(|x| x == *w)) || !w.iter().any(|w| matches!(*w, "year" | "annually" | "yearly")) {
        return None;
    }
    let rate = crate::numbers::rational(w[*p].trim_end_matches('%'))? / n(100);
    let (start, years) = (money(w[*m])?, w[*y].parse::<u32>().ok().filter(|y| *y <= 200)?);
    let f = if down { n(1) - &rate } else { n(1) + &rate };
    if f.is_neg() {
        return None;
    }
    let v = (0..years).fold(start.v.clone(), |v, _| v * &f);
    let mut rows = vec![];
    let mut x = start.v.clone();
    for k in 0..=years.min(30) {
        rows.push(vec![k.to_string(), sum(start.sign, &x)]);
        x = x * &f;
    }
    let people = w.contains(&"population");
    let line = if people { format!("about {}", crate::numbers::round_to(&v, 0)) } else { sum(start.sign, &v) };
    Some(Ok(exact(format!("{} {} by {} a year for {years} years", sum(start.sign, &start.v), if down { "falling" } else { "growing" }, w[*p]), "Value then", line, &v, "Exact arithmetic, rounded at the end").steps(vec![Step::words(format!("Every year {}% of the value is left", crate::numbers::plain(&(&f * &n(100))))), Step::new("So after all the years", format!("{} * {}^{years} = {}", sum(start.sign, &start.v), crate::numbers::plain(&f), sum(start.sign, &v)))]).table("Year by year", &["after years", "value"], rows)))
}

// ---------- shares and scores ----------
/// 45 sweets in the ratio 2:3:4
fn in_ratio(t: &str) -> Reply {
    try_fit(t, &["split|share|divide * (up) in|into|by (the|a) (ratio) (of) *", "share out * in (the) ratio (of) *"], |c| {
        let r: Vec<Rat> = c[1].trim_end_matches(['?', '.']).split([':']).map(|p| crate::numbers::rational(p.trim())).collect::<Option<_>>()?;
        if r.len() < 2 || r.iter().any(|v| v.is_neg() || v.is_zero()) {
            return None;
        }
        let k = c[0].find(' ').unwrap_or(c[0].len());
        let (amount, what) = (money(&c[0][..k]).or_else(|| money(c[0]))?, c[0][k..].trim());
        if !thing(what) {
            return None;
        }
        let all = r.iter().fold(n(0), |a, b| a + b);
        let one = &amount.v / &all;
        let show = |v: &Rat| if amount.sign.is_empty() { format!("{}{}", if all_digits(v, 8) { "" } else { "≈ " }, short(&quod_expr::Expr::rat(v.clone()), 8)) } else { sum(amount.sign, v) };
        let v: Vec<String> = r.iter().map(|p| show(&(p * &one))).collect();
        let total = crate::numbers::plain(&all);
        let mut f = Found::new(AREA, format!("{} in the ratio {}", c[0], c[1].trim_end_matches(['?', '.']))).answer("Shares", vec![v.join(", ").into()], Grade::EXACT, PLAIN);
        f = f.steps(vec![Step::words(format!("There are {} = {total} parts", r.iter().map(crate::numbers::plain).collect::<Vec<_>>().join(" + "))), Step::new("One part", format!("{} / {total} = {}", show(&amount.v), show(&one))), Step::new("The shares", r.iter().zip(&v).map(|(p, v)| format!("{} * {} = {v}", crate::numbers::plain(p), show(&one))).collect::<Vec<_>>().join(", "))]);
        if !what.is_empty() && !amount.v.is_int() || !what.is_empty() && r.iter().any(|p| !(p * &one).is_int()) && units::convert(&n(1), what, what).and_then(Result::ok).is_none() {
            f = f.note("The shares are not whole numbers.");
        }
        Some(Ok(f))
    })
}
/// What is needed next for a certain average
fn needed(t: &str) -> Reply {
    try_fit(t, &["(if) my|the (test|exam|quiz) scores|marks|grades (so) (far) are|were * (what) (do|must|should|score|mark|would) (i) (need|get) (to) (get|score) (in|on) (the|my) (next|last|final|fourth|fifth|sixth|4th|5th|6th) (test|exam|quiz) (to|for) (get|have|reach) (an|a) (average|mean) (of) *", "(i) got|scored * (on|in) (my|the) (first|tests|exams) (tests|exams) (what) (do|must|should|score|mark) (i) (need|get) (to) (get|score) (in|on) (the|my) (next|last|final) (test|exam|quiz) (to|for) (get|have|reach) (an|a) average|mean (of) *"], |c| {
        has_word(t, &["average", "mean"]).then_some(())?;
        let v: Vec<Rat> = parts(c[0].trim_end_matches(['.', ' '])).iter().map(|p| crate::numbers::rational(p)).collect::<Option<_>>()?;
        let goal = crate::numbers::rational(c[1].trim_end_matches(['?', '.']))?;
        let have = v.iter().fold(n(0), |a, b| a + b);
        let k = n(v.len() as i64 + 1);
        let need = &(&goal * &k) - &have;
        let s = crate::numbers::plain;
        let f = exact(format!("the next score that makes the average of {} and it {}", c[0].trim_end_matches('.'), s(&goal)), "Score needed", short(&quod_expr::Expr::rat(need.clone()), 8), &need, PLAIN);
        let f = f.steps(vec![Step::new("All scores together have to come to", format!("{} * {} = {}", s(&k), s(&goal), s(&(&goal * &k)))), Step::new("So far there are", format!("{} = {}", v.iter().map(s).collect::<Vec<_>>().join(" + "), s(&have))), Step::new("The rest", format!("{} - {} = {}", s(&(&goal * &k)), s(&have), s(&need)))]);
        Some(Ok(if need > n(100) && v.iter().all(|v| *v <= n(100)) { f.note("If 100 is the highest possible score, this average is out of reach.") } else { f }))
    })
}
/// Won 18, lost 7 and drew 5
fn games(t: &str) -> Reply {
    let lo = t.to_lowercase();
    if !has_word(&lo, &["percentage", "percent", "win rate", "win percentage", "winning percentage"]) || !has_word(&lo, &["won", "wins", "win"]) {
        return None;
    }
    const KNOWN: &str = "a the my our his her team club player we i they he she won wins win lost losses loses lose drew draws drawn draw tied ties and of what is percentage percent games matches game did do does record with were rate winning their out played ,";
    let u: String = lo.chars().map(|c| if matches!(c, ',' | '.' | '?' | ';' | '%') { ' ' } else { c }).collect();
    let w: Vec<&str> = u.split_whitespace().collect();
    let mut got = [None, None, None];
    for (k, x) in w.iter().enumerate() {
        if x.chars().all(|c| c.is_ascii_digit()) {
            let kind = |w: Option<&&str>| w.and_then(|w| match *w { "won" | "wins" | "win" => Some(0), "lost" | "losses" | "lose" => Some(1), "drew" | "draws" | "drawn" | "tied" | "ties" => Some(2), _ => None });
            let j = kind(k.checked_sub(1).and_then(|k| w.get(k))).or(kind(w.get(k + 1)))?;
            if got[j].replace(x.parse::<i64>().ok()?).is_some() {
                return None;
            }
        } else if !KNOWN.split(' ').any(|y| y == *x) {
            return None;
        }
    }
    let (won, lost) = (got[0]?, got[1]?);
    let all = won + lost + got[2].unwrap_or(0);
    if all == 0 {
        return None;
    }
    let v = Rat::frac(won * 100, all);
    let p = short(&quod_expr::Expr::rat(v.clone()), 6);
    Some(Ok(exact(format!("{won} won out of {all} games"), "Games won", format!("{}{p}%", if all_digits(&v, 6) { "" } else { "≈ " }), &v, PLAIN).steps(vec![Step::new("All games", if let Some(d) = got[2] { format!("{won} + {lost} + {d} = {all}") } else { format!("{won} + {lost} = {all}") }), Step::new("The share that was won", format!("{won} / {all} = {p}%"))])))
}

// ---------- cooking ----------
/// Grams in one US cup: what cooks measure, with the usual range
const CUPS: &[(&str, &str, i64, i64)] = &[
    ("flour|plain flour|all purpose flour|all-purpose flour|white flour|self raising flour|bread flour", "flour", 120, 130), ("sugar|white sugar|granulated sugar|caster sugar", "sugar", 195, 205), ("brown sugar", "brown sugar", 200, 220), ("icing sugar|powdered sugar|confectioners sugar", "icing sugar", 115, 125), ("butter", "butter", 225, 230),
    ("rice|white rice|uncooked rice", "uncooked rice", 185, 200), ("oats|rolled oats|porridge oats", "rolled oats", 85, 100), ("milk", "milk", 240, 245), ("water", "water", 236, 237), ("honey", "honey", 335, 340), ("cocoa|cocoa powder", "cocoa powder", 85, 100), ("oil|olive oil|vegetable oil", "oil", 215, 220),
];
fn cups(t: &str) -> Reply {
    let food = |t: &str| { let t = t.trim_end_matches(['?', '.']).to_lowercase(); CUPS.iter().find(|c| c.0.split('|').any(|n| n == t)) };
    if let Some(r) = try_fit(t, &["(what|how) (is|many|much) (are) (convert) * cups|cup (of) * in|to|into grams|g|gram", "how many grams|g (is|are|in) (is|are|in) (a) * cup|cups of *", "how many grams|g in a cup of *", "how much does|do * cups|cup of * weigh"], |c| {
        let (k, f) = if c.len() == 1 { (n(1), food(c[0])?) } else { (match c[0] { "a" | "one" => n(1), "half a" | "half" => Rat::frac(1, 2), x => crate::numbers::rational(x)? }, food(c[1])?) };
        let (a, b) = (&k * &n(f.2), &k * &n(f.3));
        let mid = (&a + &b) / n(2);
        let s = |v: &Rat| crate::numbers::round_to(v, 0).to_string();
        let mut p = Found::new(AREA, format!("{} US cups of {} in grams", crate::numbers::plain(&k), f.1)).answer("Weight", vec![if a == b { format!("about {} g", s(&a)) } else { format!("about {} to {} g", s(&a), s(&b)) }.into()], Grade::ESTIMATE, "Kitchen tables differ, because it depends on how tightly the cup is packed");
        p.answer.as_mut()?.value = Some(quod_expr::Expr::rat(mid));
        Some(Ok(p.as_usual(format!("One US cup of {} is taken as {} to {} g", f.1, f.2, f.3)).note("A metric cup of 250 ml holds about 6% more than a US cup of 237 ml.")))
    }) {
        return Some(r);
    }
    try_fit(t, &["(what|how) (is|many|much) (are) (convert) * grams|g|gram (of) * in|to|into cups|cup", "how many cups (is|are|in) (is|are|in) * grams|g|gram of *"], |c| {
        let (g, f) = (crate::numbers::rational(c[0])?, food(c[1])?);
        let s = |v: Rat| short(&quod_expr::Expr::rat(v), 2);
        let (a, b) = (s(&g / &n(f.3)), s(&g / &n(f.2)));
        let p = Found::new(AREA, format!("{} g of {} in US cups", c[0], f.1)).answer("Volume", vec![if a == b { format!("about {a} cups") } else { format!("about {a} to {b} cups") }.into()], Grade::ESTIMATE, "Kitchen tables differ, because it depends on how tightly the cup is packed");
        Some(Ok(p.as_usual(format!("One US cup of {} is taken as {} to {} g", f.1, f.2, f.3))))
    })
}
/// "30 x 40 cm in inches" is a size and stays one: each side in the other unit, or the area or the volume if that is asked for.
pub fn size_in(t: &str) -> Reply {
    let low = t.trim().trim_end_matches('?').to_lowercase();
    let low = low.strip_prefix("convert ").unwrap_or(&low);
    let (a, to) = [" to ", " into ", " in "].iter().find_map(|w| low.rsplit_once(w))?;
    let sides: Vec<(&str, &str)> = a.split(['x', '×']).flat_map(|p| p.split(" by ")).map(|p| { let p = p.trim(); p.split_at(p.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(p.len())) }).collect();
    let last = sides.last()?.1.trim();
    let sides: Vec<(Rat, &str)> = sides.iter().map(|(v, u)| Some((Rat::parse(v)?, if u.trim().is_empty() { last } else { u.trim() }))).collect::<Option<_>>()?;
    if !(2..=3).contains(&sides.len()) || !sides.iter().all(|(v, u)| !v.is_neg() && units::convert(v, u, "m").is_some_and(|c| c.is_ok())) {
        return None;
    }
    let read = format!("{} in {to}", sides.iter().map(|(v, u)| format!("{} {u}", short(&quod_expr::Expr::rat(v.clone()), 8))).collect::<Vec<_>>().join(" x "));
    let each: Option<Vec<Rat>> = sides.iter().map(|(v, u)| Some(units::convert(v, u, to)?.ok()?.value)).collect();
    let show = |v: &Rat| short(&quod_expr::Expr::rat(v.clone()), 5);
    if let Some(v) = each {
        let line = format!("{} {to}", v.iter().map(show).collect::<Vec<_>>().join(" x "));
        let mut f = Found::new(AREA, read).answer("Size", vec![line.into()], Grade::EXACT, "Exact arithmetic with the legal definitions of the units, shown rounded");
        f.answer.as_mut()?.value = Some(quod_expr::Expr::list(v.into_iter().map(quod_expr::Expr::rat).collect()));
        return Some(Ok(f.as_usual("Read as a size, side by side. For a product write *")));
    }
    let all = sides.iter().map(|(v, u)| Some(units::convert(v, u, "m")?.ok()?.value)).collect::<Option<Vec<_>>>()?.into_iter().fold(n(1), |p, v| &p * &v);
    let v = units::convert(&all, if sides.len() == 2 { "m^2" } else { "m^3" }, to)?.ok()?.value;
    Some(Ok(exact(read, if sides.len() == 2 { "Area" } else { "Volume" }, format!("{} {to}", show(&v)), &v, "Exact arithmetic with the legal definitions of the units, shown rounded")))
}
/// `U+2713`: nobody means a sum by that.
fn code_point(t: &str) -> Reply {
    let hex = t.trim().trim_end_matches('?').strip_prefix(['u', 'U'])?.strip_prefix('+').filter(|h| (4..=6).contains(&h.len()) && h.chars().all(|c| c.is_ascii_hexdigit()))?;
    let c = u32::from_str_radix(hex, 16).ok().and_then(char::from_u32).filter(|c| !c.is_control())?;
    let mut f = Found::new(AREA, format!("the character U+{}", hex.to_uppercase())).answer("Character", vec![c.to_string().into()], Grade::EXACT, "The number is the place of the character in Unicode");
    f.answer.as_mut()?.value = Some(quod_expr::Expr::str(c.to_string()));
    Some(Ok(f.note(format!("Number {} in Unicode, and &#x{}; in HTML", c as u32, hex.to_uppercase()))))
}
fn oven(t: &str) -> Reply {
    const MARKS: &[(&str, i64, i64)] = &[("1/4", 110, 225), ("1/2", 120, 250), ("1", 140, 275), ("2", 150, 300), ("3", 170, 325), ("4", 180, 350), ("5", 190, 375), ("6", 200, 400), ("7", 220, 425), ("8", 230, 450), ("9", 240, 475)];
    let table = |f: Found| f.table("Gas marks", &["gas mark", "°C", "°F"], MARKS.iter().map(|m| vec![m.0.into(), m.1.to_string(), m.2.to_string()]).collect());
    if let Some(m) = try_fit(t, &["(what|convert) (is) (temperature) (is) gas mark * (to|in|into) (celsius|fahrenheit|degrees|c|f|°c|°f) (celsius|fahrenheit|c|f)", "gas mark *"], |c| MARKS.iter().find(|m| m.0 == c[0].trim_end_matches('?'))) {
        let hot = has_word(t, &["fahrenheit", "f"]);
        let line = if hot { format!("{} °F ({} °C)", m.2, m.1) } else { format!("{} °C ({} °F)", m.1, m.2) };
        let mut f = Found::new(AREA, format!("gas mark {} as a temperature", m.0)).answer("Oven temperature", vec![line.into()], Grade::ESTIMATE, "The usual table of gas marks, which is rounded to what ovens can be set to");
        f.answer.as_mut()?.value = Some(quod_expr::Expr::from(if hot { m.2 } else { m.1 }));
        return Some(Ok(table(f).note("In a fan oven, use about 20 °C less.")));
    }
    // Fahrenheit goes in steps of 25 from mark to mark
    if let Some((f, m)) = try_fit(t, &["(what|convert) (is) * (degrees) f|fahrenheit|°f (oven) (in|to|into|as) (a) gas mark", "(what) gas mark (is) * (degrees) (f|fahrenheit|°f)"], |c| {
        let f = c[0].parse::<i64>().ok()?;
        Some((f, MARKS.iter().find(|m| (m.2 - f).abs() <= 10)?))
    }) {
        let p = Found::new(AREA, format!("{f} °F as a gas mark")).answer("Gas mark", vec![format!("gas mark {}", m.0).into()], Grade::ESTIMATE, "The usual table of gas marks, which is rounded to what ovens can be set to");
        return Some(Ok(table(p)));
    }
    let c = try_fit(t, &["(what|convert) (is) * (degrees) c|celsius|°c|degrees (in|to|into|as) (a) gas mark", "(what) gas mark (is) * (degrees) (c|celsius|°c)"], |c| c[0].trim_end_matches("°c").trim_end_matches("°C").trim_end_matches(['c', 'C', '°', ' ']).parse::<i64>().ok())?;
    let m = MARKS.iter().find(|m| m.1 == c).or_else(|| MARKS.iter().find(|m| (m.1 - c).abs() <= 5))?;
    let f = Found::new(AREA, format!("{c} °C as a gas mark")).answer("Gas mark", vec![format!("gas mark {}", m.0).into()], Grade::ESTIMATE, "The usual table of gas marks, which is rounded to what ovens can be set to");
    Some(Ok(table(f)))
}
fn roast(t: &str) -> Reply {
    try_fit(t, &["how long to|do|does|should|will (i|you|it) (take) (to) cook|roast (a|an) * turkey|chicken (for)", "how long to|do|does|should|will (i|you|it) (take) (to) cook|roast (a) turkey|chicken of|weighing *", "cooking|roasting time (of|for) (a|an) * turkey|chicken", "how long does (a|an) * turkey|chicken take (to) (cook|roast)"], |c| {
        let kg = units::convert(&crate::numbers::rational(c[0].trim_end_matches(|c: char| c.is_alphabetic() || c == ' '))?, c[0].trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ' ')), "kg")?.ok()?.value;
        let turkey = has_word(t, &["turkey"]);
        if kg < n(1) || kg > n(if turkey { 12 } else { 4 }) {
            return None;
        }
        // 20 minutes for each kg and 90 on top; for small birds 45 for each kg and 20 on top
        let (per, more) = if turkey && kg >= n(4) { (20, 90) } else if turkey { (20, 70) } else { (45, 20) };
        let min = &(&kg * &n(per)) + &n(more);
        let bird = if turkey { "turkey" } else { "chicken" };
        let f = Found::new(AREA, format!("roasting time of a {} {bird}", c[0])).answer("Roasting time", vec![format!("about {}", clock(min.to_f64() * 60.0)).into()], Grade::ESTIMATE, "A rule of thumb from the kitchen, not a measurement: ovens and birds differ");
        Some(Ok(f.as_usual(format!("{per} minutes for each kg and {more} minutes on top, at 180 °C, thawed and without stuffing")).note("It is done when the thickest part has reached 74 °C and the juices run clear. Other kitchens count more for each kg, so check early and do not go by the clock alone.").steps(vec![Step::new("Minutes", format!("{} * {per} + {more} = {}", crate::numbers::plain(&kg), crate::numbers::plain(&min)))])))
    })
}

// ---------- sport and travel ----------
const RACES: &[(&str, &str, &str)] = &[("half marathon|half-marathon", "21.0975", "half marathon"), ("marathon|full marathon", "42.195", "marathon"), ("5k", "5", "5 km race"), ("10k", "10", "10 km race")];
/// 27 minutes 30 seconds, 4 hours, 3:45:00, 27:30 in seconds
fn seconds(t: &str) -> Option<Rat> {
    let t = t.trim().trim_end_matches(['?', '.']).replace(" and ", " ");
    if t.contains(':') {
        let p: Vec<i64> = t.split(':').map(|p| p.parse().ok()).collect::<Option<_>>()?;
        return match p[..] {
            [h, m, s] if m < 60 && s < 60 => Some(n(h * 3600 + m * 60 + s)),
            [m, s] if s < 60 => Some(n(m * 60 + s)),
            _ => None,
        };
    }
    let c = units::calculate(&t)?.ok()?;
    (c.si.1 == "s").then_some(c.si.0)
}
/// 3 h 10 min, 5 min 30 s
pub fn clock(s: f64) -> String {
    let s = s.round() as i64;
    let (h, m, s) = (s / 3600, s % 3600 / 60, s % 60);
    let mut v = vec![];
    if h > 0 {
        v.push(format!("{h} h"));
    }
    if m > 0 {
        v.push(format!("{m} min"));
    }
    if s > 0 && h < 10 {
        v.push(format!("{s} s"));
    }
    if v.is_empty() { "0 s".into() } else { v.join(" ") }
}
fn distance(t: &str) -> Option<(Rat, String)> {
    let t = t.trim().trim_start_matches("a ").trim_start_matches("the ");
    if let Some(r) = RACES.iter().find(|r| r.0.split('|').any(|n| n == t)) {
        return Some((Rat::parse(r.1)? * n(1000), r.2.into()));
    }
    let t = t.trim_end_matches(" race").trim_end_matches(" run");
    let c = units::calculate(t)?.ok()?;
    (c.si.1 == "m" && t.starts_with(|c: char| c.is_ascii_digit())).then(|| (c.si.0, t.to_string()))
}
/// Up by 10% and then down by 10%: the second percentage is one of the new price.
fn in_turn(t: &str) -> Reply {
    let (up, down) = ("rises|rose|increases|increased|grows|grew|up|gains|gained|raised", "falls|fell|drops|dropped|decreases|decreased|down|loses|lost|reduced|cut");
    let same = format!("(if) (a|the) (price|value|share|stock|number|salary|population) (is|goes|was|went) {up}|{down} (by) *% (and) (then) (it) (is|goes|was|went) {up}|{down} (by) *% (again) (what|find) (is|was) (the) (overall|total|net) (percentage|percent) (change)");
    let c = fits(t, &same.replace("*%", "*")).into_iter().find(|c| c.len() == 2 && c.iter().all(|p| p.ends_with('%')))?;
    let p: Vec<Rat> = c.iter().map(|p| crate::numbers::rational(p.trim_end_matches('%'))).collect::<Option<_>>()?;
    let at = [t.find(c[0])?, t.rfind(c[1])?];
    let sign = |k: usize| t[if k == 0 { 0 } else { at[0] + c[0].len() }..at[k]].split(' ').any(|w| down.split('|').any(|d| d == w));
    let by = |k: usize| if sign(k) { &n(1) - &(&p[k] / &n(100)) } else { &n(1) + &(&p[k] / &n(100)) };
    let v = &(&by(0) * &by(1) - n(1)) * &n(100);
    let said = |k: usize| format!("{} by {}", if sign(k) { "down" } else { "up" }, c[k]);
    let line = if v.is_zero() { "no change".into() } else { format!("{}{}%", if v.is_neg() { "" } else { "+" }, crate::numbers::plain(&v)) };
    Some(Ok(exact(format!("{}, then {}", said(0), said(1)), "Overall change", line, &(&v / &n(100)), PLAIN).as_usual("The second percentage is one of what the first change left")))
}
fn racing(t: &str) -> Reply {
    if let Some(r) = try_fit(t, &["(how|what) (far|long|is) (is) (the) (length|distance) (of) (a|the) half-marathon|marathon (length|distance) (in|race) (race|in) (km|miles|mi|kilometers|kilometres|metres|meters|m)", "half-marathon|marathon distance|length (in) (km|miles|mi|kilometers|kilometres|metres|meters|m)", "how many km|miles|kilometers|kilometres|metres|meters (is|are) (in|there) (in) (a|the) half-marathon|marathon"], |_| {
        let half = has_word(t, &["half"]);
        let m = Rat::parse(if half { "21097.5" } else { "42195" })?;
        let unit = if has_word(t, &["miles", "mi"]) { ("miles", "mi") } else if has_word(t, &["metres", "meters", "m"]) { ("m", "m") } else { ("km", "km") };
        let say = |u: (&str, &str)| { let v = &m / &size(u.1); format!("{} {}", short(&quod_expr::Expr::rat(v.clone()), 5 + (unit.0 == "m") as usize), u.0) };
        let other = if unit.0 == "miles" { ("km", "km") } else { ("miles", "mi") };
        let exact_km = if half { "21.0975 km" } else { "42.195 km" };
        let line = if unit.0 == "miles" { format!("about {}", say(unit)) } else if unit.0 == "km" { exact_km.to_string() } else { say(unit) };
        let mut f = Found::new(AREA, format!("the length of a {}marathon", if half { "half " } else { "" })).answer("Distance", vec![line.into()], Grade::EXACT, format!("The rules of athletics fix the distance at {exact_km}"));
        f.answer.as_mut()?.value = Some(quod_expr::Expr::rat(&m / &size(unit.1)));
        Some(Ok(f.rows("properties", "Also", vec![Row::new("In other units", if other.0 == "km" { exact_km.to_string() } else { format!("about {}", say(other)) }, Grade::EXACT)])))
    }) {
        return Some(r);
    }
    // Distance and time: pace or speed. A name in front of the distance changes nothing, and the page says so.
    if let Some(r) = try_fit(t, &["(i) (run|ran|runs|cycled|walked|swam|rowed|jogged|did|finished|complete|completed) * in * (what|find|how) (is|was|fast) (is|was) (that|my|the|his|her) (average) (pace) (per|in) (km|mile|kilometre|kilometer|min/km|min/mile|100m) (of) (that)", "(what) (is) (the|my) pace (for|of) * in * (per) (km|mile)", "* in * (what) (is) (the|my) pace|speed|average (speed) (per|in) (km|mile|km/h|mph|m/s|kph)", "* in * speed|pace (in|per) *", "(what) (is) (the) (average) speed (of|for|if) * in * (in) (km/h|mph|m/s|kph)"], |c| {
        has_word(t, &["pace", "speed", "fast"]).then_some(())?;
        let w: Vec<&str> = c[0].split(' ').collect();
        let (k, (d, dt)) = (0..w.len()).find_map(|k| distance(&w[k..].join(" ")).map(|d| (k, d)))?;
        let who = w[..k].join(" ");
        if who.chars().any(|c| c.is_ascii_digit()) || w[..k].len() > 4 || !dt.contains(|c: char| c.is_alphabetic()) {
            return None;
        }
        let s = seconds(c[1]).filter(|s| !s.is_zero() && !s.is_neg())?;
        let tail = c.get(2).copied().unwrap_or("").trim_end_matches('?');
        if !tail.is_empty() && !["km", "mile", "km/h", "mph", "m/s", "kph"].contains(&tail) {
            return None;
        }
        let mile = size("mi");
        let pace = |u: &Rat, w: &str| format!("{} per {w}", minutes(&(&s * &(u / &d))));
        let speed = |k: &str, u: &str| { let v = &(&d / &s) * &Rat::parse(k).unwrap(); format!("{}{} {u}", if all_digits(&v, 6) { "" } else { "≈ " }, short(&quod_expr::Expr::rat(v), 6)) };
        let speeds = [("km/h", speed("3.6", "km/h")), ("mph", { let v = &(&d / &s) * &(n(3600) / &mile); format!("{}{} mph", if all_digits(&v, 6) { "" } else { "≈ " }, short(&quod_expr::Expr::rat(v), 6)) }), ("m/s", speed("1", "m/s"))];
        let wants_mile = has_word(t, &["mile", "miles"]);
        let by_pace = has_word(t, &["pace"]);
        // Whoever counts in miles thinks in mph
        let mut unit = t.trim_end_matches('?').rsplit(' ').next()?.replace("kph", "km/h");
        if !speeds.iter().any(|s| s.0 == unit) && ["mi", "mile", "miles"].iter().any(|m| dt.ends_with(&format!(" {m}"))) {
            unit = "mph".into();
        }
        let (title, line) = if by_pace { ("Pace", if wants_mile { pace(&mile, "mile") } else { pace(&n(1000), "km") }) } else { ("Average speed", speeds.iter().find(|s| s.0 == unit).unwrap_or(&speeds[0]).1.clone()) };
        let mut rows = vec![Row::new("Pace per km", pace(&n(1000), "km"), Grade::EXACT), Row::new("Pace per mile", pace(&mile, "mile"), Grade::EXACT)];
        rows.extend(speeds.iter().map(|s| Row::new(format!("Speed in {}", s.0), s.1.clone(), Grade::EXACT)));
        rows.retain(|r| r.value.text != line);
        let v = if by_pace { &s * &((if wants_mile { mile.clone() } else { n(1000) }) / &d) } else { &d / &s };
        let mut f = exact(format!("{dt} in {}", c[1]), title, line, &v, "Exact arithmetic, rounded for show").rows("properties", "Also", rows);
        if let Some(r) = RACES.iter().find(|r| r.2 == dt) {
            f = f.as_usual(format!("A {} is {} km", r.2, r.1));
        }
        Some(Ok(if who.is_empty() { f } else { f.as_usual(format!("“{who}” was left out: only the distance and the time count")) }))
    }) {
        return Some(r);
    }
    // Finishing time at a pace
    try_fit(t, &["(what|how) (is|long) (the) (finish|finishing) (time) (for|of) (a|the) * at (a) (pace) (of) * per|a|/ km|mile", "how long (does|will|would) (a|the) * take at (a) (pace) (of) * per|a|/ km|mile"], |c| {
        let ((d, dt), p) = (distance(c[0])?, seconds(c[1])?);
        let one = if t.trim_end_matches('?').ends_with("mile") { size("mi") } else { n(1000) };
        let s = &(&d / &one) * &p;
        Some(Ok(exact(format!("{dt} at {} per {}", c[1], if one == n(1000) { "km" } else { "mile" }), "Time", clock(s.to_f64()), &s, "Exact arithmetic, rounded to the second")))
    })
}
/// 5:30, 9:09
fn minutes(s: &Rat) -> String {
    let k = crate::numbers::round_to(s, 0).to_i64_floor();
    format!("{}:{:02} min", k / 60, k % 60)
}
fn map_scale(t: &str) -> Reply {
    let scale = |s: &str| { let (a, b) = s.trim_end_matches([',', '.', '?']).split_once(':')?; (a.trim() == "1").then(|| crate::numbers::rational(b.trim()))?.filter(|v| !v.is_zero() && !v.is_neg()) };
    try_fit(t, &["(a|the|on|with) (a|the) (map) (has) (a) (with) (a) scale (of|is) * (,) (how|what) (far|long|distance|is) (is|are|does) * (on) (the) (map) (in|represent) (real|reality|the|on) (life|ground|the) (ground|represent)", "(what|how) (is|far|long|distance) (is) * (cm) on (a|the) (map) (with|of) (a) (scale) (of) *"], |c| {
        let (s, l) = if let Some(s) = scale(c[0]) { (s, c[1]) } else { (scale(c[1])?, c[0]) };
        let real = has_word(t, &["on the map"]) && has_word(t, &["km"]);
        let l = l.trim_end_matches(" in real").trim_end_matches('?');
        let m = units::calculate(l)?.ok().filter(|c| c.si.1 == "m")?.si.0;
        let v = if real { &m / &s } else { &m * &s };
        let line = if real { format!("{} cm", crate::numbers::plain(&(&v * &n(100)))) } else if v >= n(1000) { format!("{} km", short(&quod_expr::Expr::rat(&v / &n(1000)), 8)) } else { format!("{} m", short(&quod_expr::Expr::rat(v.clone()), 8)) };
        Some(Ok(exact(format!("{l} on a map at 1:{}", crate::numbers::plain(&s)), if real { "On the map" } else { "In reality" }, line, &v, PLAIN).as_usual(if real { "A distance in km is one in reality" } else { "The distance given is the one on the map" })))
    })
}
/// Leaves 22:15 and takes 7 hours 50 minutes
fn landing(t: &str) -> Option<String> {
    try_fit(t, &["(a|the|my|if) (a|the|my) flight|train|plane|bus|ferry|film|movie|match|lesson|meeting leaves|departs|starts|begins (at) * and takes|lasts|is|runs (for) * (long) (what|when) (time) (does|will|is) (it) (land|arrive|end|finish|get) (there|in) (finish|end|over|arrive|land)", "(a|the|my|if) (a|the|my) flight|train|plane|bus|ferry|film|movie|match|lesson|meeting leaves|departs|starts|begins (at) * and takes|lasts (for) *"], |c| {
        // 2h 20 is short for 2 hours 20 minutes
        let long = c[1].split_once('h').filter(|(h, m)| h.trim().parse::<u32>().is_ok() && m.trim().parse::<u32>().is_ok()).map(|(h, m)| format!("{} hours {} minutes", h.trim(), m.trim()));
        Some(format!("what time is {} after {}", long.as_deref().unwrap_or(c[1]), c[0]))
    })
}

// ---------- puzzles in words ----------
/// "I think of a number, double it, add 5 and get 17"
fn think(t: &str) -> Reply {
    let lo = t.to_lowercase();
    let r = ["i think of a number", "i'm thinking of a number", "i am thinking of a number", "think of a number", "a number is"].iter().find_map(|p| lo.strip_prefix(p))?;
    let mut e = "n".to_string();
    let mut said = vec![];
    let u: String = r.chars().map(|c| if matches!(c, ',' | '?' | ';') { ' ' } else { c }).collect();
    let u = u.replace(". ", " ");
    let w: Vec<&str> = u.split_whitespace().map(|w| w.trim_end_matches('.')).filter(|w| !matches!(*w, "and" | "then" | "it" | "i" | "the" | "result" | "by" | "that" | "to" | "if" | "from" | "is" | "answer")).collect();
    let num = |w: Option<&&str>| w.and_then(|w| crate::numbers::rational(w)).map(|r| crate::numbers::plain(&r));
    let mut k = 0;
    let mut end = None;
    while k < w.len() {
        let (f, step): (String, usize) = match (w[k], num(w.get(k + 1))) {
            ("double" | "doubled", _) => (format!("2*({e})"), 1),
            ("triple" | "treble" | "tripled", _) => (format!("3*({e})"), 1),
            ("halve" | "halved", _) => (format!("({e})/2"), 1),
            ("square" | "squared", _) => (format!("({e})^2"), 1),
            ("add" | "added" | "adding" | "plus", Some(n)) => (format!("({e}) + {n}"), 2),
            ("subtract" | "minus" | "subtracted" | "subtracting", Some(n)) => (format!("({e}) - {n}"), 2),
            ("take", _) if w.get(k + 1) == Some(&"away") && num(w.get(k + 2)).is_some() => (format!("({e}) - {}", num(w.get(k + 2))?), 3),
            ("take", Some(n)) => (format!("({e}) - {n}"), if w.get(k + 2) == Some(&"away") { 3 } else { 2 }),
            ("multiply" | "multiplied" | "times", Some(n)) => (format!("{n}*({e})"), 2),
            ("divide" | "divided", Some(n)) => (format!("({e})/{n}"), 2),
            ("get" | "equals" | "gives" | "="| "makes", Some(n)) => {
                end = Some(n);
                k += 2;
                break;
            }
            (_, _) if num(w.get(k)).is_some() && k > 0 && end.is_none() => {
                end = num(w.get(k));
                k += 1;
                break;
            }
            _ => return None,
        };
        e = f;
        said.push(w[k..k + step].join(" "));
        k += step;
    }
    let rest = w[k..].join(" ");
    if !matches!(rest.as_str(), "" | "what number" | "what was number" | "what my number" | "what was my number" | "find number" | "what number was" | "what number did think of") || said.is_empty() {
        return None;
    }
    let q = quod_expr::parse(&format!("{e} == {}", end?)).ok()?;
    let x = quod_expr::Expr::sym("n");
    let s = quod_engine::solve::exactly(&undecimal(&q), &x).filter(|s| s.complete && !s.approx && !s.roots.is_empty())?;
    let v: Vec<quod_expr::Expr> = s.roots.iter().map(neat).filter(|v| quod_engine::numeric::real(v).is_some()).collect();
    if v.is_empty() {
        return Some(Err("No number does that".into()));
    }
    let shown = quod_engine::simplify::simplify(&q.args()[0]);
    let mut f = Found::new("algebra", format!("the number n with {} = {}", shown, q.args()[1])).answer("The number", vec![v.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" or ").into()], Grade::EXACT, "The equation was solved exactly");
    f.answer.as_mut()?.value = Some(v[0].clone());
    Some(Ok(f.steps(vec![Step::new("Call the number n and write down what happens to it", &equals(&shown, &q.args()[1])), Step::new("Solve for n", v.iter().map(|v| format!("n = {v}")).collect::<Vec<_>>().join(" or "))])))
}
/// 3 pens and 2 pencils cost 2.10, 1 pen and 4 pencils cost 1.70
fn shopping(t: &str) -> Reply {
    let lo = t.to_lowercase();
    if !has_word(&lo, &["cost", "costs"]) {
        return None;
    }
    let ask = lo.rfind("how much").or(lo.rfind("what does")).or(lo.rfind("what is the")).or(lo.rfind("find the"))?;
    let (facts, question) = (&lo[..ask], &lo[ask..]);
    let stem = |w: &str| w.trim_end_matches(['?', '.', ',']).trim_end_matches('s').to_string();
    let mut names: Vec<String> = vec![];
    let mut rows: Vec<(Vec<(usize, Rat)>, Money, String)> = vec![];
    // A clause ends after its price
    let w: Vec<&str> = facts.split_whitespace().filter(|w| !matches!(*w, "if" | "and" | "while" | "but" | "the" | "together" | "altogether" | "in" | "total" | "of")).collect();
    let mut now: Vec<(usize, Rat)> = vec![];
    let mut k = 0;
    let mut start = 0;
    while k < w.len() {
        if matches!(w[k], "cost" | "costs" | "is" | "are") {
            let m = money(w.get(k + 1)?)?;
            if now.is_empty() {
                return None;
            }
            rows.push((std::mem::take(&mut now), m, w[start..k + 2].join(" ").trim_end_matches([',', '.']).to_string()));
            k += 2;
            start = k;
            continue;
        }
        let c = match w[k] { "a" | "an" | "one" => n(1), "two" => n(2), "three" => n(3), "four" => n(4), "five" => n(5), "six" => n(6), x => crate::numbers::rational(x)? };
        let name = stem(w.get(k + 1).filter(|w| w.chars().all(|c| c.is_alphabetic() || c == ','))?);
        let j = names.iter().position(|n| *n == name).unwrap_or_else(|| { names.push(name); names.len() - 1 });
        now.push((j, c));
        k += 2;
    }
    if rows.len() != names.len() || !(2..=4).contains(&names.len()) || !now.is_empty() {
        return None;
    }
    let sign = one_sign(&rows.iter().map(|r| &r.1).collect::<Vec<_>>())?;
    let q: Vec<&str> = question.split_whitespace().filter(|w| !matches!(*w, "how" | "much" | "is" | "does" | "do" | "a" | "an" | "one" | "each" | "cost" | "cost?" | "costs" | "the" | "price" | "of" | "what" | "find" | "are" | "and" | "single" | "1")).collect();
    let asked: Vec<usize> = q.iter().map(|w| names.iter().position(|n| *n == stem(w))).collect::<Option<_>>()?;
    let asked = if asked.is_empty() { (0..names.len()).collect() } else { asked };
    // Elimination in exact fractions
    let k = names.len();
    let mut m: Vec<Vec<Rat>> = rows.iter().map(|(l, p, _)| (0..k).map(|j| l.iter().filter(|x| x.0 == j).fold(n(0), |a, x| a + &x.1)).chain([p.v.clone()]).collect()).collect();
    for c in 0..k {
        let Some(p) = (c..k).find(|r| !m[*r][c].is_zero()) else { return Some(Err("These prices do not settle the question: the same information is given twice, or it does not fit together".into())) };
        m.swap(c, p);
        let d = m[c][c].clone();
        m[c].iter_mut().for_each(|v| *v = &*v / &d);
        for r in (0..k).filter(|r| *r != c).collect::<Vec<_>>() {
            let f = m[r][c].clone();
            let top = m[c].clone();
            m[r].iter_mut().zip(&top).for_each(|(v, t)| *v = &*v - &(&f * t));
        }
    }
    let price: Vec<Rat> = m.iter().map(|r| r[k].clone()).collect();
    let line = asked.iter().map(|j| if asked.len() == 1 { sum(sign, &price[*j]) } else { format!("{}: {}", names[*j], sum(sign, &price[*j])) }).collect::<Vec<_>>().join(", ");
    let mut f = exact(rows.iter().map(|r| r.2.clone()).collect::<Vec<_>>().join("; "), &format!("Price of a {}", if asked.len() == 1 { names[asked[0]].clone() } else { "piece of each".into() }), line, &price[asked[0]], "The equations were solved exactly");
    if price.iter().any(Rat::is_neg) {
        f = f.note("A price comes out below zero, so something in the question does not fit.");
    }
    let eqs = rows.iter().map(|(l, p, _)| format!("{} = {}", l.iter().map(|(j, c)| format!("{} {}", crate::numbers::plain(c), names[*j])).collect::<Vec<_>>().join(" + "), sum(sign, &p.v))).collect::<Vec<_>>().join(", ");
    Some(Ok(f.steps(vec![Step::new("Write one equation for each purchase", eqs), Step::new("Solve them together", names.iter().zip(&price).map(|(n, p)| format!("{n} = {}", sum(sign, p))).collect::<Vec<_>>().join(", "))])))
}
/// £3.50 + £2.20: sums of money with one sign
fn money_sum(t: &str) -> Reply {
    let sign = ["£", "€", "$", "₹"].into_iter().find(|s| t.contains(s))?;
    let u = t.replace(sign, "");
    if u.chars().any(|c| !(c.is_ascii_digit() || " .,+-*/()%×÷".contains(c))) || t.matches(sign).count() == 0 || !u.contains(['+', '-', '*', '/', '×', '÷']) {
        return None;
    }
    // Money times money is no money, and money by money is a plain number
    if t.matches(sign).count() > 1 && u.contains(['*', '/', '×', '÷']) || u.contains('%') {
        return None;
    }
    let v = quod_engine::arith::canon(&undecimal(&constant(&u.replace('×', "*").replace('÷', "/"))?)).as_rat()?;
    Some(Ok(exact(t.to_string(), "Sum of money", sum(sign, &v), &v, PLAIN)))
}

/// Everyday wording turned into a question that another reader answers
pub fn rephrase(t: &str) -> Vec<String> {
    let mut out = vec![];
    if let Some(q) = landing(t) {
        out.push(q);
    }
    // I cycled 36 km in 2 hours, what was my speed
    if let Some(c) = fits(t, "(if) (i|we|you|he|she|they|it) (a|the|my) (car|train|bus|cyclist|runner|plane|man|woman) (has|have) cycled|cycles|cycle|ran|runs|run|drove|drives|drive|walked|walks|walk|travelled|traveled|travels|rode|rides|ride|swam|swims|swim|covered|covers|flew|flies|goes|went * in * (,) (and) what|find|how|calculate (is|was|fast) (was|did) (my|our|your|his|her|their|its|the|i|it|he|she|they) (average|mean) (speed) (go)").first() {
        out.push(format!("speed if {} in {}", c[0], c[1]));
    }
    // Bought and sold, the other way round
    if let Some(c) = fits(t, "(if) (i) (he|she|we|they|someone) (a) sold|sell * for * and bought|buy (it|them|this) (for|at) * what|find|how * percentage|percent *").first().filter(|c| c.len() == 5) {
        out.push(format!("i bought {} for {} and sold it for {} what is my percentage {}", c[0], c[2], c[1], c[4]));
    }
    // 2 cups of water in ml: only a weight depends on what is in the cup
    if let Some(c) = fits(t, "(convert) * cup|cups|tbsp|tsp|tablespoons|teaspoons|pint|pints of * in|to|into ml|litres|liters|l|cups|tbsp|tsp").first().filter(|c| CUPS.iter().any(|f| f.0.split('|').any(|n| n == c[1])) || ["water", "liquid", "oil"].contains(&c[1])) {
        let w: Vec<&str> = t.trim_end_matches('?').split(' ').collect();
        if let Some(u) = w.iter().position(|w| *w == "of").and_then(|k| w.get(k.wrapping_sub(1))) {
            out.push(format!("{} {u} in {}", c[0], w[w.len() - 1]));
        }
    }
    // Recipe for 4 people uses 300 g of flour, how much for 6
    if let Some(q) = try_fit(t, &["(a|the|my) recipe for|serving|serves * (people|persons|servings) (uses|needs|takes|has|requires) * (of) * how much|many (flour|sugar|butter|rice|do|does) (do|i) (i|need) (need) (for|do|to|serve) (serve) * (people|persons|servings) (need)"], |c| {
        let q = format!("{} {}", c[1], c[2]);
        (q.contains(' ') && c[1].starts_with(|c: char| c.is_ascii_digit())).then_some(())?;
        let to = c[3].trim_end_matches(['?', '.']).trim_end_matches(" people");
        whole(to)?;
        let first = c[1].split(" of").next()?;
        Some(format!("if {} people need {first}, how much do {to} people need", c[0]))
    }) {
        out.push(q);
    }
    // Price including 20% VAT is 60
    for (p, a, r) in [("(the|a) price|cost|total (including|with|incl|inc) (the) * vat|tax|gst (tax) is|was * what (is|was) (it|the) (price|cost) (it) (before|without|excluding) (the) (vat|tax|gst) (tax)", 1, 0), ("(what|how) (is|much|was) (is) (the) (price|cost) (of) * (including|with|incl|inc) (the) * vat|tax|gst (tax) (before|without|excluding) (the) (vat|tax|gst)", 0, 1), ("* including|incl|inc|with * vat|tax|gst (tax) (,) what|find|how (is|was|much) (is|was) (it|the) (price|cost) (it) before|without|excluding (the) (vat|tax|gst) (tax)", 0, 1), ("(what|find) (is|was) (the) price|cost before|without|excluding * vat|tax|gst (tax) if (it|the) (total|price|cost) (is|was|costs) *", 1, 0)] {
        for c in fits(t, p) {
            if let (Some(m), true) = (money(c[a]), c[r].ends_with('%')) {
                out.push(format!("what increased by {} is {}", c[r], crate::numbers::plain(&m.v)));
            }
        }
    }
    if let Some(c) = fits(t, "(the|a) price|cost|total before|without|excluding|excl|ex (the) * vat|tax|gst (tax) is|was * what (is|was) (it|the) (price|cost|total) (it) (including|with|after) (the) (vat|tax|gst) (tax)").first().filter(|c| c[0].ends_with('%')) {
        if let Some(m) = money(c[1]) {
            out.push(format!("{} increased by {}", crate::numbers::plain(&m.v), c[0]));
        }
    }
    if let Some(c) = fits(t, "how tall|long|high|wide|big is * in feet and inches").first() {
        out.push(format!("{} in feet and inches", c[0]));
    }
    if let Some(c) = fits(t, "how tall|long|high|wide|heavy|far|big is * in *").first() {
        out.push(format!("{} in {}", c[0], c[1]));
    }
    // if 4 pens cost ... : "2 and a half tsp"
    for (a, b) in [(" and a half", "1/2"), (" and a quarter", "1/4"), (" and three quarters", "3/4"), (" and 1/2", "1/2")] {
        if let Some(k) = t.find(a) {
            let from = t[..k].rfind(' ').map_or(0, |k| k + 1);
            if let Some(v) = t[from..k].parse::<i64>().ok().and_then(|v| Some(&n(v) + &crate::numbers::rational(b)?)) {
                out.push(format!("{}{}{}", &t[..from], crate::numbers::plain(&v), &t[k + a.len()..]));
            }
        }
    }
    // half of 3/4 cup
    if let Some(q) = try_fit(t, &["(what) (is) half|quarter|third|double|twice (of) (a|an) * cup|cups|tsp|tbsp|teaspoon|teaspoons|tablespoon|tablespoons|litre|litres|liter|pint|pound|pounds|kg|g|ml|oz (of) (flour|sugar|butter|milk|water|rice)"], |c| {
        let k = if has_word(t, &["half"]) { Rat::frac(1, 2) } else if has_word(t, &["third"]) { Rat::frac(1, 3) } else if has_word(t, &["quarter"]) { Rat::frac(1, 4) } else { n(2) };
        let v = &crate::numbers::rational(c[0])? * &k;
        let at = t.find(c[0])? + c[0].len();
        Some(format!("{v} {}", t[at..].split_whitespace().next()?))
    }) {
        out.push(q);
    }
    out
}
/// A fraction of a kitchen measure: 3/8 cup, with what it is in spoons
fn kitchen(t: &str) -> Reply {
    try_fit(t, &["(what) (is) half|quarter|third|double|twice (of) (a|an) * cup|cups|tsp|tbsp|teaspoon|teaspoons|tablespoon|tablespoons (of) (flour|sugar|butter|milk|water|rice)"], |c| {
        let (k, w) = if has_word(t, &["half"]) { (Rat::frac(1, 2), "half") } else if has_word(t, &["third"]) { (Rat::frac(1, 3), "a third") } else if has_word(t, &["quarter"]) { (Rat::frac(1, 4), "a quarter") } else { (n(2), "twice") };
        let v = &crate::numbers::rational(c[0])? * &k;
        let at = t.find(c[0])? + c[0].len();
        let u = t[at..].split_whitespace().next()?.trim_end_matches('?').trim_end_matches('s');
        let u = match u { "teaspoon" => "tsp", "tablespoon" => "tbsp", u => u };
        let mut rows = vec![];
        for x in ["cup", "tbsp", "tsp", "ml"].iter().filter(|x| **x != u) {
            let c = units::convert(&v, u, x)?.ok()?.value;
            rows.push(Row::new(format!("In {}", match *x { "cup" => "US cups", "tbsp" => "tablespoons", "tsp" => "teaspoons", x => x }), format!("{}{}", if all_digits(&c, 5) { "" } else { "≈ " }, short(&quod_expr::Expr::rat(c), 5)), Grade::EXACT));
        }
        let line = if v.is_one() || v < n(1) { format!("{v} {u}") } else { format!("{v} {u}{}", if u == "cup" { "s" } else { "" }) };
        Some(Ok(exact(format!("{w} of {} {u}", c[0]), "Amount", line, &v, PLAIN).rows("properties", "Also", rows).as_usual("Cups and spoons are the US ones")))
    })
}
/// Paid by the hour, and saving up
fn by_the_hour(t: &str) -> Reply {
    if let Some(r) = try_fit(t, &["(if) i|you|he|she|we|they (get|am|are|is|gets) (paid|earn|earns|make|makes|charge|charges) * an|a|per hour|day|week|month (,) (and) (work|works) (for) (how) (much) (do|will|would|is|does) (i|you|he|she|we|they|it) (get|earn|make) (paid) (that) (for|in|if) (working|i|work) (work) * hours|days|weeks|months"], |c| {
        let (a, k) = (money(c[0])?, crate::numbers::rational(c[1])?);
        let w: Vec<&str> = t.trim_end_matches(['?', '.']).split(' ').collect();
        let unit = ["hour", "day", "week", "month"].into_iter().find(|u| w.last().is_some_and(|l| l.trim_end_matches('s') == *u))?;
        // Paid by the hour and asked about days needs the hours of a day
        if !w.windows(2).any(|p| matches!(p[0], "an" | "a" | "per") && p[1].trim_end_matches(',') == unit) || a.v.is_neg() || k.is_neg() {
            return None;
        }
        let v = &a.v * &k;
        let n = crate::numbers::plain(&k);
        Some(Ok(exact(format!("{} an hour for {n} hours", sum(a.sign, &a.v)).replace("an hour", if unit == "hour" { "an hour" } else { "a UNIT" }).replace("UNIT", unit).replace("hours", &format!("{unit}s")), "Pay", sum(a.sign, &v), &v, PLAIN).steps(vec![Step::new(format!("The pay for one {unit}, times the number of {unit}s"), format!("{} * {n} = {}", sum(a.sign, &a.v), sum(a.sign, &v)))]).as_usual("Before tax")))
    }) {
        return Some(r);
    }
    try_fit(t, &["(if) (i) (am|i'm) saving|save|saves (up) * a|per|each|every day|week|month|year (,) (and) how long|many (weeks|months|days|years) until|till|before|to|will|does|for (it) (take) (to) (i|me) (can) (have|get|reach|save) (up) *"], |c| {
        let (a, b) = (money(c[0])?, money(c[1])?);
        let s = one_sign(&[&a, &b])?;
        let unit = ["day", "week", "month", "year"].into_iter().find(|u| fits(t, &format!("* a|per|each|every {u} *")).iter().any(|f| f[0].ends_with(c[0])))?;
        if a.v <= Rat::zero() || b.v <= Rat::zero() {
            return None;
        }
        let k = &b.v / &a.v;
        let up = -(-&k).floor();
        let whole = k.is_int();
        let line = format!("{up} {unit}{}", if up.to_string() == "1" { "" } else { "s" });
        let mut f = exact(format!("saving {} a {unit} until there is {}", sum(s, &a.v), sum(s, &b.v)), "Time needed", line, &Rat::from(up.clone()), PLAIN);
        if !whole {
            f = f.note(format!("The last {unit} is needed only in part: after {up} there is {}.", sum(s, &(&a.v * &Rat::from(up.clone())))));
        }
        Some(Ok(f.steps(vec![Step::new(format!("Divide the total by what is saved in a {unit}"), format!("{} / {} = {}", sum(s, &b.v), sum(s, &a.v), if whole { crate::numbers::plain(&k) } else { format!("{:.2}...", k.to_f64()) }))])))
    })
}
/// How many words of so many letters
fn letter_words(t: &str) -> Reply {
    try_fit(t, &["(how) (many) (different) * letter words|codes|strings|arrangements|passwords (can) (be|i|you|we) (be) (make|made|form|formed) (there) (are) (from|with|using|of|out) (of) (a|the|an) (alphabet) (of|with) * (different|distinct) letters", "(how) (many) (different) * letter words|codes|strings|arrangements|passwords (can) (be|i|you|we) (be) (make|made|form|formed) (are) (there) (from|with|using|of|in) (the) (english) (alphabet)"], |c| {
        let k = small(c[0])?;
        let n = c.get(1).map_or(Some(26), |c| small(c))?;
        if !(1..=30).contains(&k) || !(1..=100).contains(&n) {
            return None;
        }
        let all = Rat::from(n).pow(k);
        let once = (0..k).fold(Rat::one(), |a, j| a * Rat::from(n - j));
        let mut f = exact(format!("words of {k} letters from {n} letters, with or without sense"), "Number of words", format!("{all} if letters may repeat"), &all, "Counted exactly");
        let a = f.answer.as_mut()?;
        a.lines.push(format!("{} if every letter is used at most once", if k > n { Rat::zero() } else { once }).into());
        Some(Ok(f.steps(vec![Step::new("Letters may repeat: the same number of choices every time", format!("{n}^{k} = {all}")), Step::words("Each letter once: one choice fewer every time")])))
    })
}
/// 48 * 21 with round numbers, as it is done at school
fn estimate(t: &str) -> Reply {
    try_fit(t, &["estimate (the) (value) (answer) (of|to) *"], |c| {
        // Every number to one significant digit; nothing else may be in there
        let q = c[0].trim_end_matches('?').replace(" x ", " * ").replace(['×', '·'], "*").replace('÷', "/");
        if !q.chars().all(|c| c.is_ascii_digit() || " .+-*/()".contains(c)) || !q.contains(['+', '-', '*', '/']) {
            return None;
        }
        let mut out = String::new();
        let mut n = String::new();
        for ch in q.chars().chain([' ']) {
            if ch.is_ascii_digit() || ch == '.' {
                n.push(ch);
                continue;
            }
            if !n.is_empty() {
                let v = Rat::parse(&n)?;
                let k = if v.is_zero() { 0 } else { crate::numbers::scientific(&v, 1).split_once("10^").map_or(0, |p| p.1.trim_matches(['(', ')']).parse::<i64>().unwrap_or(0)) };
                out += &crate::numbers::plain(&crate::numbers::round_to(&v, -k));
                n.clear();
            }
            out.push(ch);
        }
        let out = out.trim().to_string();
        let r = quod_engine::arith::canon(&math(&out)?);
        let exact = quod_engine::arith::canon(&math(&q)?);
        let show = |r: &Rat| { let d = crate::numbers::plain(r); if d.len() < 16 { d } else { crate::numbers::plain(&crate::numbers::round_to(r, 6 - crate::numbers::scientific(r, 1).split_once("10^").and_then(|p| p.1.trim_matches(['(', ')']).parse::<i64>().ok()).unwrap_or(0))) } };
        let (r, exact) = (r.as_rat()?, exact.as_rat()?);
        Some(Ok(Found::new(AREA, format!("{} with round numbers", q.trim())).answer("Estimate", vec![format!("≈ {}", show(&r)).into()], Grade::ESTIMATE, "Every number was rounded to one significant digit first").steps(vec![Step::new("Round every number to one significant digit", out)]).rows("properties", "Also", vec![Row::new("Exact value", exact.to_string(), Grade::EXACT), Row::new("As a decimal", show(&exact), Grade::EXACT)])))
    })
}
pub fn read(t: &str) -> Reply {
    if !t.contains(|c: char| c.is_ascii_digit()) && !has_word(t, &["marathon", "cup"]) {
        return None;
    }
    code_point(t).or_else(|| estimate(t)).or_else(|| in_turn(t)).or_else(|| by_the_hour(t)).or_else(|| letter_words(t)).or_else(|| money_sum(t)).or_else(|| change(t)).or_else(|| cheaper(t)).or_else(|| offer(t)).or_else(|| exchange(t)).or_else(|| profit(t)).or_else(|| yearly(t)).or_else(|| in_ratio(t)).or_else(|| needed(t)).or_else(|| games(t)).or_else(|| kitchen(t)).or_else(|| cups(t)).or_else(|| oven(t)).or_else(|| roast(t)).or_else(|| racing(t)).or_else(|| map_scale(t)).or_else(|| think(t)).or_else(|| shopping(t)).or_else(|| by_price(t))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t) {
            Some(Ok(f)) => f.answer.unwrap().lines[0].text.clone(),
            Some(Err(m)) => format!("! {m}"),
            None => "-".into(),
        }
    }
    #[test]
    fn everyday_sums() {
        for (q, a) in [
            ("change from £20 if i spend £13.47", "£6.53"),
            ("how much change from $5 for $5.20", "! $5.00 is not enough to pay $5.20"),
            ("how much is 2.5kg of potatoes at £1.20 per kg", "£3.00"),
            ("how much is 300 g of cheese at 9 per kg", "2.70"),
            ("which is cheaper 6 eggs for 1.50 or 10 eggs for 2.30", "10 eggs for 2.30"),
            ("which is better value 500 g for £2 or 1.2 kg for £4.50", "1.2 kg for £4.50"),
            ("3 for 2 on shampoo at 4.50 each how much for 6", "18.00"),
            ("buy one get one free on soap at £2 each how much for 5", "£6.00"),
            ("a price rises 10% then falls 10%, what is the overall change", "-1%"), ("up 20% then up 10%", "+32%"), ("reduced by 20% and then increased by 25%", "no change"),
            ("150 miles in 2 hours 30 minutes, what is my average speed", "60 mph"),
            ("i bought a bike for 120 and sold it for 150 what is my percentage profit", "25% (30.00)"),
            ("a car loses 15% of its value every year. it cost 12000. value after 3 years", "7369.50"),
            ("split 45 sweets in the ratio 2:3:4", "10, 15, 20"),
            ("my scores are 72, 85, 90. what do i need on the next test to get an average of 85", "93"),
            ("a team won 18 lost 7 and drew 5. what percentage of games did they win", "60%"),
            ("i ran 5km in 27 minutes 30 seconds what is my pace per km", "5:30 min per km"),
            ("marathon in 4 hours what pace per mile", "9:09 min per mile"),
            ("map scale 1:50000 how far is 6cm in real life", "3 km"),
            ("i think of a number, double it and add 5 and get 17. what is the number", "6"),
            ("3 pens and 2 pencils cost 2.10, 1 pen and 4 pencils cost 1.70. how much is a pen", "0.50"),
            ("£3.50 + £2.20", "£5.70"),
            ("what is half of 3/4 cup", "3/8 cup"),
            ("gas mark 6 in celsius", "200 °C (400 °F)"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
        for (q, a) in [("u+2713", "✓"), ("350 f oven in gas mark", "gas mark 4"), ("u+2", "-")] {
            assert_eq!(say(q), a, "{q}");
        }
    }
    #[test]
    fn sizes_stay_sizes() {
        let line = |t: &str| size_in(t).map(|f| f.unwrap().answer.unwrap().lines[0].text.clone());
        for (q, a) in [("30 x 40 cm in inches", "11.811 x 15.748 inches"), ("8 x 10 in to cm", "20.32 x 25.4 cm"), ("5 by 4 m in m^2", "20 m^2"), ("60 x 40 x 30 cm in litres", "72 litres")] {
            assert_eq!(line(q).as_deref(), Some(a), "{q}");
        }
        assert!(["2 x 3 kg in g", "3 x 4 in decimal", "30 * 40 cm in m", "5 x 4 m in litres"].iter().all(|q| line(q).is_none()));
    }
}
