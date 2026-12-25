//! Coins, dice, cards, birthdays, bags of marbles, and counting arrangements.
use crate::chance::*;
use crate::dist::{choose, Dist};
use crate::num::{count, fr, group, join, near, pct, r, show, Num};
use crate::text::Q;
use crate::{Bar, Intent, LifeAnswer, Out};
use quod_num::{Int, Rat};

pub(crate) const INTENTS: &[Intent] = &[birthday, children, opposite, coins, poker, cards, dice, urn, bayes, repeat, odds, lottery, letters, passwords, handshakes, seats, share, derange, arrange, roles, committee, pick];
const BUDGET: &str = "These numbers are too large for me to work out exactly within my budget";

fn ans(title: &str, read: impl Into<String>) -> LifeAnswer {
    LifeAnswer::new(title, read)
}
fn asks_chance(q: &Q) -> bool {
    q.has(&["probability", "chance", "chances", "odds", "likelihood", "prob", "likely", "p"])
}
const CHANCE: &[&str] = &["probability", "chance", "chances", "odds", "likelihood", "prob", "likely", "p", "that", "getting", "happening"];

/// How many successes were asked for.
#[derive(Clone, Debug, PartialEq)]
enum Want {
    Exactly(i64),
    AtLeast(i64),
    AtMost(i64),
    Between(i64, i64),
}
impl Want {
    fn range(&self, n: i64) -> (i64, i64) {
        match *self {
            Want::Exactly(k) => (k, k),
            Want::AtLeast(k) => (k, n),
            Want::AtMost(k) => (0, k),
            Want::Between(a, b) => (a.min(b), a.max(b)),
        }
    }
    fn say(&self) -> String {
        match self {
            Want::Exactly(k) => format!("exactly {k}"),
            Want::AtLeast(k) => format!("at least {k}"),
            Want::AtMost(k) => format!("at most {k}"),
            Want::Between(a, b) => format!("from {a} to {b}"),
        }
    }
}
fn int(q: &Q, i: usize) -> Option<i64> {
    if q.is_num(i) && !q.t[i].pct && q.t[i].cur.is_none() { q.val(i).to_i64().filter(|v| (0..1 << 40).contains(v)) } else { None }
}
/// Reads "at least 2", "2 or more", "between 2 and 5", "exactly 3", "no", followed by one of `what`.
fn want(q: &mut Q, what: &[&str]) -> Option<Want> {
    // Position of the thing counted: the word, or its adjective ("red ball")
    let hit = |q: &Q, i: usize| what.iter().map(|w| q.at(i, w)).max().unwrap_or(0);
    for i in 0..q.len() {
        let none = match q.raw(i) {
            "no" | "zero" => hit(q, i + 1),
            "without" => hit(q, i + 1).max(if q.raw(i + 1) == "a" || q.raw(i + 1) == "any" { hit(q, i + 2) + 1 } else { 0 }),
            _ => 0,
        };
        if none > 0 && !q.raw(i + 1).is_empty() {
            q.mark(i, none + 1);
            return Some(Want::Exactly(0));
        }
        let Some(k) = int(q, i) else { continue };
        let mut j = i + 1;
        let mut w = Want::Exactly(k);
        if q.at(j, "or more") + q.at(j, "or greater") > 0 {
            w = Want::AtLeast(k);
            j += 2;
        } else if q.at(j, "or fewer") + q.at(j, "or less") > 0 {
            w = Want::AtMost(k);
            j += 2;
        } else if matches!(q.raw(j), "to" | "and" | "-" | "or") {
            let paired = q.raw(j) != "and" || i > 0 && matches!(q.raw(i - 1), "between" | "from");
            if let Some(m) = int(q, j + 1).filter(|_| paired && hit(q, j + 2) > 0) {
                if q.raw(j) == "or" && m != k + 1 {
                    return None;
                }
                w = Want::Between(k, m);
                j += 2;
            }
        }
        for skip in ["of the", "of", "are", "is", "come up", "land on", "land", "will be", "be", "turn up"] {
            if q.at(j, skip) > 0 && hit(q, j + q.at(j, skip)) > 0 {
                j += q.at(j, skip);
            }
        }
        let n = hit(q, j);
        if n == 0 {
            continue;
        }
        let mut from = i;
        if w == Want::Exactly(k) {
            for (words, make) in [
                (&["at least", "minimum of", "no fewer than", "no less than", "not less than"][..], Want::AtLeast(k)),
                (&["at most", "up to", "maximum of", "no more than", "not more than"], Want::AtMost(k)),
                (&["more than", "over", "greater than", "above"], Want::AtLeast(k + 1)),
                (&["fewer than", "less than", "under", "below"], Want::AtMost(k - 1)),
                (&["exactly", "precisely", "only", "just"], Want::Exactly(k)),
            ] {
                if let Some(m) = words.iter().map(|p| p.split(' ').count()).filter(|&m| i >= m && words.iter().any(|p| q.at(i - m, p) == m)).max() {
                    w = make;
                    from = i - m;
                    break;
                }
            }
        } else if i >= 1 && matches!(q.raw(i - 1), "between" | "from" | "either") {
            from = i - 1;
        }
        q.mark(from, j + n - from);
        return Some(w);
    }
    None
}
fn plain_count(q: &mut Q, ws: &[&str]) -> Option<i64> {
    // Work on a copy, so that "-5 people" stays unread and is reported
    let mut p = q.clone();
    let v = p.before(ws)?;
    let i = (0..q.len()).find(|&i| q.is_num(i) && !p.is_num(i))?;
    int(q, i).filter(|k| r(*k) == v)?;
    *q = p;
    v.to_i64()
}
fn binomial_answer(title: &str, read: String, n: i64, p: &Rat, w: &Want, what: &str) -> Result<LifeAnswer, String> {
    let (a, b) = w.range(n);
    if a > n || b < 0 {
        return Ok(ans(title, read).chance(&Num::exact(r(0))).step("Why", format!("There are only {n} tries")));
    }
    let d = Dist::Binomial { n, p: p.clone() };
    let of = |a: i64, b: i64| d.between(Some((r(a), true)), Some((r(b), true)));
    let v = of(a, b)?;
    let mut x = ans(title, read).chance(&v);
    let f = r(1) - p;
    let base = |p: &Rat| if p.is_int() { p.to_string() } else { format!("({p})") };
    let (p1, f1) = (base(p), base(&f));
    let term = |k: i64| format!("C({n},{k}) × {p1}^{k} × {f1}^{}", n - k);
    if a == b {
        x = x.step(format!("Choose which {a} of the {n} are {what}"), format!("C({n},{a}) = {}", group(&choose(n, a).to_string()).chars().take(40).collect::<String>()));
        x = x.step("Multiply by the chance of each such pattern", term(a));
    } else if a > 0 && b == n && a <= 3 {
        x = x.step("Easier to count the opposite", format!("1 - ({})", (0..a).map(term).collect::<Vec<_>>().join(" + ")));
    } else if b - a < 4 {
        x = x.step("Add the cases", (a..=b).map(term).collect::<Vec<_>>().join(" + "));
    } else {
        x = x.step("Add the cases", format!("sum of C({n},k) × {p1}^k × {f1}^({n}-k) for k from {a} to {b}"));
    }
    if n <= 40 {
        x.bars = (0..=n).map(|k| Bar { label: k.to_string(), height: of(k, k).map_or(0.0, |v| v.mid().to_f64()), marked: (a..=b).contains(&k) }).collect();
    }
    let alt = |x: LifeAnswer, w: Want| -> Result<LifeAnswer, String> {
        let (a, b) = w.range(n);
        let v = ans("", "").chance(&of(a, b)?);
        let s = match &v.decimal { Some(d) if d != &v.result => format!("{} ({})", v.result, near(&Rat::parse(d).unwrap_or_else(|| r(0)))), _ => v.result.clone() };
        Ok(x.alt(format!("If {} was meant", w.say()), s))
    };
    if let Want::Exactly(k) = w {
        if *k > 0 && *k < n {
            x = alt(x, Want::AtLeast(*k))?;
        }
    }
    x = x.note(format!("The average number of {what} is {}", near(&(r(n) * p)).trim_start_matches("≈ ")));
    Ok(x)
}

// ---------- coins ----------
/// "at least one of 3 coins lands heads" becomes "at least one heads" with 3 coins.
fn n_of_coins(q: &mut Q) -> bool {
    for i in 0..q.len() {
        if int(q, i).is_some() && q.raw(i + 1) == "of" {
            let j = i + 2 + (q.raw(i + 2) == "the") as usize;
            if int(q, j).is_some() && matches!(q.raw(j + 1), "coins" | "flips" | "tosses" | "coin") {
                if let Some(h) = (j..q.len()).find(|&k| matches!(q.raw(k), "heads" | "head" | "tails" | "tail")) {
                    // Move the word next to its count
                    q.t[i + 1].raw = q.t[h].raw.clone();
                    q.mark(h, 1);
                    return true;
                }
            }
        }
    }
    false
}
/// "heads twice", "heads at least 3 times"
fn side_times(q: &mut Q) -> Option<Want> {
    for i in 0..q.len() {
        if !matches!(q.raw(i), "heads" | "head" | "tails" | "tail") {
            continue;
        }
        let mut j = i + 1;
        let least = q.at(j, "at least");
        let most = q.at(j, "at most");
        j += least + most + q.at(j, "exactly");
        let (k, n) = match q.raw(j) {
            "once" => (1, 1),
            "twice" => (2, 1),
            "thrice" => (3, 1),
            _ => match int(q, j) { Some(k) if q.raw(j + 1) == "times" => (k, 2), _ => continue },
        };
        q.mark(i + 1, j + n - i - 1);
        return Some(if least > 0 { Want::AtLeast(k) } else if most > 0 { Want::AtMost(k) } else { Want::Exactly(k) });
    }
    None
}
fn coins(q: &mut Q) -> Out {
    const SIDE: &[&str] = &["heads", "tails", "head", "tail"];
    if !(q.has(&["coin", "coins", "flips", "tosses", "coin flip", "coin toss", "flip", "toss", "flipping", "tossing"]) || q.has(SIDE) && asks_chance(q)) || !(q.has(SIDE) || asks_chance(q)) || q.has(&["die", "dice", "card", "cards"]) {
        return None;
    }
    q.claim("a coin-flipping question");
    let expected = q.takes(&["expected number", "expected", "on average", "average number"]);
    // A biased coin
    let mut p = q.after(&["probability of heads", "p ( heads )", "p ( h )", "chance of heads", "heads probability", "p"]).or_else(|| q.has(&["biased", "unfair", "weighted", "loaded", "bent"]).then(|| q.percent()).flatten());
    if let Some(v) = &p {
        if v.is_neg() || v > &r(1) {
            // "probability of heads 3 times": not a probability after all
            return Some(Err("The probability of heads must lie between 0 and 1".into()));
        }
    }
    if p.is_none() {
        // "a coin with 60% heads", "a 60% chance of heads"
        if let Some(i) = q.nums().into_iter().find(|&i| q.t[i].pct && ["heads", "chance of heads", "probability of heads", "chance of getting heads", "of heads"].iter().any(|w| q.at(i + 1, w) > 0)) {
            let n = ["heads", "chance of heads", "probability of heads", "chance of getting heads", "of heads"].iter().map(|w| q.at(i + 1, w)).max().unwrap_or(0);
            p = Some(q.frac(i));
            q.mark(i, n + 1);
        }
    }
    let biased = q.takes(&["biased", "unfair", "weighted", "loaded", "bent"]);
    if biased && p.is_none() {
        q.mark(0, q.len());
        return Some(Err("I need the probability of heads for an unfair coin, for example probability of heads 0.6".into()));
    }
    let tails = q.has(&["tails", "tail"]) && !q.has(&["heads", "head"]);
    if q.has(&["tails", "tail"]) && q.has(&["heads", "head"]) && !q.has(&["heads or tails"]) {
        // "3 heads and 2 tails": both counts fix the number of flips
        // "a head and a tail", "heads then tails": one of each
        let one = q.has(&["then", "followed by", "a head", "a tail"]);
        let a = plain_count(q, &["heads", "head"]).or(one.then_some(1))?;
        let b = plain_count(q, &["tails", "tail"]).or(one.then_some(1))?;
        q.allow(&["heads", "tails", "head", "tail"]);
        let n = plain_count(q, &["flips", "tosses", "coins", "times", "coin flips", "coin tosses", "fair coins", "throws"]).or_else(|| q.takes(&["twice"]).then_some(2));
        q.allow(CHANCE);
        q.allow(&["and", "fair", "coin", "coins", "flip", "flips", "flipping", "toss", "tosses", "tossing", "in", "exactly"]);
        if n.is_some_and(|n| n != a + b) {
            return Some(Err("The heads and tails do not add up to the number of flips".into()));
        }
        let half = p.unwrap_or_else(|| fr(1, 2));
        if q.takes(&["then", "followed by"]) {
            if a + b > 2000 {
                return Some(Err(BUDGET.into()));
            }
            let first_heads = q.t.iter().position(|t| t.raw.starts_with("head")) < q.t.iter().position(|t| t.raw.starts_with("tail"));
            let (x, y) = (count(a, "head"), count(b, "tail"));
            let v = half.pow(a) * (r(1) - &half).pow(b);
            return Some(Ok(ans("Coin flips", format!("the probability of {} in exactly that order", if first_heads { format!("{x} and then {y}") } else { format!("{y} and then {x}") })).chance(&Num::exact(v)).step("Multiply the chance of each flip", format!("({})^{a} × ({})^{b}", show(&half), show(&(r(1) - &half)))).assume("every flip is independent")));
        }
        return Some(binomial_answer("Coin flips", format!("the probability of {} and {} in {}", count(a, "head"), count(b, "tail"), count(a + b, "flip")), a + b, &half, &Want::Exactly(a), "heads"));
    }
    if n_of_coins(q) {
        q.allow(&["them", "those"]);
    }
    let row = q.takes(&["in a row", "consecutive", "consecutively", "straight", "streak of", "run of", "successive", "in succession"]);
    let exact_run = row && q.has(&["exactly", "precisely"]);
    let times = side_times(q);
    let mut n = plain_count(q, &["coin flips", "coin tosses", "fair coin flips", "fair coin tosses", "flips of a fair coin", "flips of a coin", "tosses of a coin", "tosses of a fair coin", "flips", "tosses", "throws", "coins", "fair coins", "times", "trials", "flip", "toss", "fair flips"]);
    if n.is_none() {
        for (w, k) in [("twice", 2), ("once", 1), ("thrice", 3)] {
            if n.is_none() && q.takes(&[w]) {
                n = Some(k);
            }
        }
    }
    if q.has(&["both heads", "both tails", "heads both times", "tails both times"]) {
        n = n.or(Some(2)).filter(|n| *n == 2);
        n?;
    }
    let every = q.takes(&["both heads", "both tails", "heads both times", "tails both times", "all heads", "all tails", "heads every time", "tails every time", "every flip heads", "only heads", "only tails", "all come up heads", "all land on heads", "all be heads", "all are heads", "all are tails"]);
    // "heads twice" with no number of flips means two flips, both heads
    if let (Some(Want::Exactly(k) | Want::AtLeast(k)), None) = (&times, n) {
        n = Some(*k);
    }
    let w = if every { None } else if times.is_some() { q.takes(SIDE); times.clone() } else { want(q, SIDE) };
    let one = w.is_none() && !every && q.takes(&["at least a head", "at least a tail", "any heads", "any tails", "some heads"]);
    let bare = w.is_none() && !every && !one && q.takes(&["a head", "a tail", "heads", "tails", "head", "tail"]);
    q.allow(CHANCE);
    q.allow(&["fair", "coin", "coins", "flip", "flips", "flipping", "flipped", "toss", "tosses", "tossing", "tossed", "throw", "throwing", "and", "lands", "land", "landing", "come", "comes", "up", "side", "until", "number", "see", "time", "each", "heads", "tails", "are", "exactly", "sequence", "you", "once"]);
    let half = p.take().unwrap_or_else(|| fr(1, 2));
    let p1 = if tails { r(1) - &half } else { half.clone() };
    let side = if tails { "tails" } else { "heads" };
    let coin = if half == fr(1, 2) { "a fair coin".to_string() } else { format!("a coin that lands heads with probability {}", show(&half)) };
    let fair = |a: LifeAnswer| a.assume(if half == fr(1, 2) { "the coin is fair and every flip is independent" } else { "every flip is independent" });
    Some((|| {
        if expected {
            let k = match &w { Some(Want::Exactly(k)) if *k > 0 => *k, None if bare => 1, _ => return Err("Ask, for example, for the expected number of flips to get 3 heads in a row".into()) };
            if let Some(n) = n {
                if w.is_some() {
                    return Err(format!("With {} the expected number of {side} is one number, so I don't know what the {k} asks for", count(n, "flip")));
                }
                let e = r(n) * &p1;
                return Ok(fair(ans("Expected number", format!("the average number of {side} in {} of {coin}", count(n, "flip"))).rat(&e).step("Flips times the chance each time", format!("{n} × {}", show(&p1)))));
            }
            if p1.is_zero() || k > 200 {
                return Err("That would never happen, or takes longer than I can count".into());
            }
            let e = if row { expected_run(k, &p1) } else { r(k) / &p1 };
            return Ok(fair(ans("Expected number of flips", format!("the average number of flips of {coin} until {k} {side}{}", if row { " in a row" } else { "" })).rat(&e).step(if row { "Formula for a run of k: (1 - p^k) / ((1 - p) p^k)" } else { "k successes take k/p tries on average" }, format!("with p = {} and k = {k}", show(&p1)))));
        }
        if row {
            let k = match &w { Some(Want::Exactly(k) | Want::AtLeast(k)) => *k, _ => return Err("Tell me how many in a row, for example 3 heads in a row in 10 flips".into()) };
            let n = n.unwrap_or(k);
            if k > n {
                return Ok(ans("Coin flips", format!("a run of {k} {side} in {}", count(n, "flip"))).chance(&Num::exact(r(0))));
            }
            if k > 2000 {
                return Err(BUDGET.into());
            }
            let v = if k == n { Num::exact(p1.pow(k)) } else { run_probability(n as usize, k as usize, &p1).ok_or(BUDGET)? };
            if exact_run && k < n {
                let longer = run_probability(n as usize, k as usize + 1, &p1).ok_or(BUDGET)?;
                let a = ans("Runs of coin flips", format!("the probability that the longest run of {side} in {} of {coin} is exactly {k}", count(n, "flip"))).chance(&v.minus(&longer));
                return Ok(fair(a.step(format!("A run of at least {k}, but none of {}", k + 1), format!("{} - {}", v.prob(8), longer.prob(8))).alt(format!("If at least {k} in a row was meant"), v.prob(8))));
            }
            let a = ans("Runs of coin flips", format!("the probability of at least {k} {side} in a row somewhere in {} of {coin}", count(n, "flip"))).chance(&v);
            return Ok(fair(if k == n { a.step("Every flip must succeed", format!("({})^{k}", show(&p1))) } else { a.step("Follow the length of the current run flip by flip", "adding up the chances of every history that never reaches the run, then taking them from 1") }));
        }
        let read = |s: String, n: i64| format!("the probability of {s} in {} of {coin}", count(n, "flip"));
        if every {
            if times.is_some() {
                return Err("“All” and a number of times can't both hold here, so please say only one of them".into());
            }
            let n = n.ok_or("I need the number of flips")?;
            return binomial_answer("Coin flips", read(format!("only {side}"), n), n, &p1, &Want::Exactly(n), side).map(fair);
        }
        if bare || one {
            let n = n.unwrap_or(1);
            let a = binomial_answer("Coin flips", read(if n == 1 { side.into() } else { format!("at least one {}", side.trim_end_matches('s')) }, n), n, &p1, &if n == 1 { Want::Exactly(1) } else { Want::AtLeast(1) }, side)?;
            return Ok(fair(if n > 1 && bare { a.alt("If exactly one was meant", ans("", "").chance(&Dist::Binomial { n, p: p1.clone() }.density(&r(1))?).result) } else { a }));
        }
        let w = w.ok_or("I need to know how many heads or tails, for example 3 heads in 5 flips")?;
        let n = match (n, &w) { (Some(n), _) => n, (None, Want::Exactly(k)) => { let k = *k; return binomial_answer("Coin flips", read(format!("only {side}"), k), k, &p1, &Want::Exactly(k), side).map(|a| fair(a.note("The number of flips was not given, so every flip was taken to count"))); } _ => return Err("I need the number of flips".into()) };
        binomial_answer("Coin flips", read(format!("{} {side}", w.say()), n), n, &p1, &w, side).map(fair)
    })())
}

/// "probability of 3 girls in 5 children"
fn children(q: &mut Q) -> Out {
    const KIDS: &[&str] = &["children", "kids", "births", "babies", "child", "kid"];
    if !asks_chance(q) || !q.has(KIDS) || !q.has(&["girls", "boys", "girl", "boy", "sons", "daughters"]) || q.has(&["birthday", "given"]) {
        return None;
    }
    q.claim("boys and girls in a family");
    let n = plain_count(q, KIDS)?;
    let all = q.takes(&["all"]);
    let side = if q.has(&["girls", "girl", "daughters"]) { "girls" } else { "boys" };
    let w = want(q, &["girls", "boys", "girl", "boy", "sons", "daughters"]);
    q.takes(&["girls", "boys"]);
    q.allow(CHANCE);
    q.allow(KIDS);
    q.allow(&["family", "having", "out", "are", "exactly", "couple", "and"]);
    let w = match (w, all) { (Some(w), false) => w, (None, true) => Want::Exactly(n), _ => return None };
    Some(binomial_answer("Boys and girls", format!("the probability of {} {side} among {n} children", w.say()), n, &fr(1, 2), &w, side).map(|a| a.assume("each child is equally likely to be a girl or a boy, independently of the others; real births lean slightly towards boys")))
}
/// "probability of not rolling a 6": one minus the plain question.
fn opposite(q: &mut Q) -> Out {
    if !asks_chance(q) || q.has(&["at least", "at most", "exactly", "all", "both", "more than", "less than", "and", "or", "between", "each", "every", "neither"]) {
        return None;
    }
    let i = q.take(&["not"])?;
    // "Roll 2 dice, the total is not 7" is fine, "3 are not red" is not
    let single = i > 1 && q.raw(i - 1) == "is" && matches!(q.raw(i - 2), "total" | "sum" | "number" | "it" | "result" | "card");
    if q.has(&["not"]) || !single && q.nums().iter().any(|&k| k < i) {
        return None;
    }
    let a = cards(q).or_else(|| dice(q))?;
    Some(a.and_then(|a| {
        let crate::Value::Rational(p) = &a.value else { return Err("I can't turn this question around".into()) };
        let mut b = ans(&a.title, format!("the opposite of {}", a.read_as)).chance(&Num::exact(r(1) - p)).step("Chance that it does happen", show(p)).step("Take it from 1", format!("1 - {}", show(p)));
        b.assumptions = a.assumptions;
        b.notes = a.notes;
        Ok(b)
    }))
}
// ---------- dice ----------
const FACES: [(&str, i64); 13] = [("ones", 1), ("twos", 2), ("threes", 3), ("fours", 4), ("fives", 5), ("sixes", 6), ("6s", 6), ("5s", 5), ("4s", 4), ("3s", 3), ("2s", 2), ("1s", 1), ("6es", 6)];
fn dice(q: &mut Q) -> Out {
    let notation = (0..q.len()).find(|&i| q.raw(i) == "d" && q.is_num(i + 1) && q.t[i + 1].tight);
    if !(q.has(&["dice", "die", "yahtzee", "snake eyes", "boxcars"]) || notation.is_some() || q.has(&["roll", "rolls", "rolling", "rolled"])) || q.has(&["coin", "coins", "card", "cards"]) {
        return None;
    }
    q.claim("a dice question");
    let mut n = None;
    let mut sides = None;
    if let Some(i) = notation {
        sides = int(q, i + 1);
        q.mark(i, 2);
        if i > 0 && q.t[i].tight {
            if let Some(k) = int(q, i - 1) {
                n = Some(k);
                q.mark(i - 1, 1);
            }
        }
        if n.is_none() {
            if let Some(k) = i.checked_sub(1).and_then(|i| int(q, i)) {
                n = Some(k);
                q.mark(i - 1, 1);
            }
        }
    }
    // "a 6 twice", "a 6 three times": the count belongs to the face, not to the rolls
    let face_times = (0..q.len()).find_map(|i| {
        let f = int(q, i).filter(|_| q.raw(i.wrapping_sub(1)) != "sum" && !q.used[i])?;
        match q.raw(i + 1) {
            "twice" => Some((i, f, 2, 2)),
            "once" => Some((i, f, 1, 2)),
            "thrice" => Some((i, f, 3, 2)),
            _ => int(q, i + 1).filter(|_| q.raw(i + 2) == "times").map(|k| (i, f, k, 3)),
        }
    });
    if let Some((i, _, _, len)) = face_times {
        q.mark(i, len);
        q.takes(&["in a row", "consecutively", "in succession"]);
    }
    // "an even number twice" wants two even rolls; "roll a die twice" only says how often it is rolled
    let again = (1..q.len()).find(|&i| matches!(q.raw(i - 1), "even" | "odd" | "prime" | "number" | "doubles" | "yahtzee" | "eyes" | "pair" | "triples") && (matches!(q.raw(i), "twice" | "thrice") || int(q, i).is_some() && q.raw(i + 1) == "times"));
    let mut repeated = None;
    if let Some(i) = again {
        if matches!(q.raw(i - 1), "doubles" | "yahtzee" | "eyes" | "pair" | "triples") {
            q.mark(0, q.len());
            return Some(Err("Ask for the chance of one such roll first; the chance of getting it every time is that chance multiplied by itself".into()));
        }
        repeated = match q.raw(i) { "twice" => Some(2), "thrice" => Some(3), _ => int(q, i) };
        q.mark(i, 1 + (q.raw(i + 1) == "times") as usize);
    }
    // "three 6s" is "three sixes"
    for i in 0..q.len() {
        if let (Some(f), "s", true) = (int(q, i), q.raw(i + 1), q.t.get(i + 1).is_some_and(|t| t.tight)) {
            if let Some((w, _)) = FACES.iter().find(|x| x.1 == f) {
                q.t[i].raw = w.to_string();
                q.t[i].num = None;
                q.mark(i + 1, 1);
            }
        }
    }
    if q.has(&["0 dice", "zero dice", "no dice"]) {
        q.mark(0, q.len());
        return Some(Err("Without a die nothing can be rolled".into()));
    }
    let expected = q.takes(&["expected value", "expected total", "expected sum", "average", "mean", "expected"]);
    if let Some(s) = q.before(&["sided dice", "sided die", "sided", "sides", "sided fair dice", "sided fair die"]) {
        sides = s.to_i64();
    }
    let yahtzee = q.takes(&["yahtzee"]);
    let mut rolls = plain_count(q, &["rolls of a die", "rolls of a fair die", "rolls of a dice", "rolls", "throws", "times", "tries", "attempts"]);
    if n.is_none() {
        n = plain_count(q, &["fair dice", "standard dice", "six sided dice", "dice", "fair six sided dice", "die", "regular dice"]);
    }
    if n.is_some_and(|n| n > 1) && sides.is_none() && (1..q.len()).any(|i| q.t[i].raw == "die" && q.t[i - 1].num.is_some()) {
        q.mark(0, q.len());
        return Some(Err("I can't tell whether that number counts dice or sides, so say for example 2 dice, or a 20-sided die".into()));
    }
    if q.takes(&["a pair of dice", "pair of dice"]) {
        n = Some(2);
    }
    for (w, k) in [("twice", 2), ("once", 1)] {
        if rolls.is_none() && q.takes(&[w]) {
            rolls = Some(k);
        }
    }
    if q.takes(&["outcomes", "possible outcomes", "combinations"]) && q.has(&["how many", "number of"]) {
        let k = n.or(rolls).unwrap_or(1);
        let s = sides.unwrap_or(6);
        q.allow(&["roll", "rolling", "rolled", "dice", "die", "possible", "different", "number", "total"]);
        if !(1..=2000).contains(&k) || !(1..=1_000_000).contains(&s) {
            return Some(Err(BUDGET.into()));
        }
        let v = Int::from(s).pow(k as u64);
        return Some(Ok(counted(ans("Counting outcomes", format!("the results of rolling {k} {s}-sided dice, told apart by which die shows what")), &v).step("Multiply the choices for each die", format!("{s}^{k}")).alt("If only the set of numbers matters, not which die shows which", group(&choose(s + k - 1, k).to_string()))));
    }
    let first = q.takes(&["until", "how many rolls", "number of rolls"]);
    let sum_word = q.takes(&["sum", "total", "totals", "totalling", "totaling", "sums", "add up to", "adding up to", "adds up to", "sum up to", "together"]);
    // Each extra roll of one die is one more die
    let many = match (n, rolls) { (Some(1) | None, Some(k)) => k, (Some(n), None | Some(1)) => n, (None, None) => 1, (Some(n), Some(k)) => { if k > 1 { q.mark(0, q.len()); return Some(Err(format!("Rolling {n} dice {k} times can be scored in several ways; ask about a single roll of {n} dice, or about one die rolled {k} times"))); } n } };
    let many = if yahtzee && n.is_none() { 5 } else { many };
    let s = sides.unwrap_or(6);
    if !(1..=1_000_000).contains(&s) || !(1..=1_000_000).contains(&many) {
        q.mark(0, q.len());
        return Some(Err("I need at least one die with at least one side, and at most a million of each".into()));
    }
    let set = if many == 1 { format!("one {s}-sided die") } else { format!("{many} {s}-sided dice") };
    let fair = |a: LifeAnswer| {
        let a = a.assume("the dice are fair and independent");
        if sides.is_none() { a.note("The number of sides was not given, so ordinary six-sided dice were used") } else { a }
    };
    let allow = |q: &mut Q| {
        q.allow(CHANCE);
        q.allow(&["roll", "rolls", "rolling", "rolled", "dice", "die", "fair", "throw", "throwing", "thrown", "tossed", "simultaneously", "obtaining", "standard", "regular", "number", "value", "when", "score", "and", "total", "up", "of", "face", "side", "result", "showing", "show", "them", "come", "comes", "ordinary", "normal", "numbers"]);
        if sum_word {
            q.allow(&["each"]);
        }
    };
    if expected {
        if first {
            let face = q.nums().first().and_then(|&i| int(q, i));
            if let Some(f) = face {
                q.mark(q.nums()[0], 1);
                allow(q);
                if f < 1 || f > s { return Some(Err(format!("A {s}-sided die has no {f}"))); }
                return Some(Ok(fair(ans("Expected number of rolls", format!("the average number of rolls until the first {f}")).rat(&r(s)).step("1 divided by the chance each time", format!("1 / (1/{s})")))));
            }
        }
        allow(q);
        let e = r(many) * fr(s + 1, 2);
        return Some(Ok(fair(ans("Average total", format!("the average total of {set}")).rat(&e).step("Average of one die", format!("(1 + {s}) / 2 = {}", show(&fr(s + 1, 2)))).step("Times the number of dice", format!("{many} × {}", show(&fr(s + 1, 2)))))));
    }
    // "all three are the same" with three dice
    if let Some(i) = (0..q.len()).find(|&i| q.raw(i) == "all" && int(q, i + 1) == Some(many)) {
        q.mark(i + 1, 1);
    }
    // Same number on every die
    if yahtzee || q.takes(&["all the same number", "the same number", "all the same", "same number", "same", "matching", "doubles", "double", "triples", "a pair"]) {
        allow(q);
        q.allow(&["all", "on", "every", "in", "one"]);
        let m = many.max(2);
        if m > 2000 { return Some(Err(BUDGET.into())); }
        let v = r(s).pow(1 - m);
        return Some(Ok(fair(ans("Dice", format!("the probability that {m} {s}-sided dice all show the same number")).chance(&Num::exact(v)).step("The first die can be anything; each other must match it", format!("(1/{s})^{}", m - 1)))));
    }
    if q.takes(&["all different", "different numbers", "distinct numbers", "no repeats"]) {
        allow(q);
        if many > s { return Some(Ok(fair(ans("Dice", format!("the probability that {set} all differ")).chance(&Num::exact(r(0)))))); }
        if many > 1000 { return Some(Err(BUDGET.into())); }
        return Some(Ok(fair(ans("Dice", format!("the probability that {set} all show different numbers")).chance(&Num::exact(Rat::new(permutations(s, many), Int::from(s).pow(many as u64)))).step("Choices for each die in turn", format!("{s} × {} × ... over {s}^{many}", s - 1)))));
    }
    let total = |w: &Want, q: &mut Q| -> Result<LifeAnswer, String> {
        allow(q);
        let (a, b) = w.range(many * s);
        let v = dice_totals(many as usize, s as usize).ok_or(BUDGET)?;
        let hits = v.iter().enumerate().filter(|(i, _)| (a..=b).contains(&(*i as i64 + many))).fold(Int::ZERO, |x, (_, y)| x + y);
        let all = Int::from(s).pow(many as u64);
        let mut x = ans("Dice total", format!("the probability that the total of {set} is {}", w.say())).chance(&Num::exact(Rat::new(hits.clone(), all.clone())));
        x = x.step("Equally likely rolls", format!("{s}^{many} = {}", group(&all.to_string()))).step("Rolls that work", group(&hits.to_string()));
        if v.len() <= 100 {
            x.bars = v.iter().enumerate().map(|(i, c)| Bar { label: (i as i64 + many).to_string(), height: Rat::new(c.clone(), all.clone()).to_f64(), marked: (a..=b).contains(&(i as i64 + many)) }).collect();
        }
        Ok(fair(x))
    };
    let per_die = |hits: i64, w: &Want, what: &str, q: &mut Q| -> Result<LifeAnswer, String> {
        allow(q);
        let p = fr(hits, s);
        binomial_answer("Dice", if many == 1 { format!("the probability that {set} shows {what}") } else { format!("the probability that {} of {set} show {what}", w.say()) }, many, &p, w, "successes").map(fair)
    };
    if let Some((_, f, k, _)) = face_times {
        if sum_word || !q.nums().is_empty() || k < 1 {
            return None;
        }
        if f < 1 || f > s { return Some(Err(format!("A {s}-sided die has no {f}"))); }
        allow(q);
        q.allow(&["exactly"]);
        let given = n.is_some() || rolls.is_some();
        let m = if given { many } else { k };
        return Some(binomial_answer("Dice", format!("the probability of a {f} exactly {k} times in {m} rolls of a {s}-sided die"), m, &fr(1, s), &Want::Exactly(k), "successes").map(|a| if given { fair(a) } else { fair(a).note("The number of rolls was not given, so every roll was taken to count") }));
    }
    if q.takes(&["snake eyes"]) {
        allow(q);
        return Some(Ok(fair(ans("Dice", "the probability of two ones with two dice").chance(&Num::exact(r(s * s).recip())))));
    }
    // Kinds of number
    for (w, f, name) in [("even", (|k: i64| k % 2 == 0) as fn(i64) -> bool, "an even number"), ("odd", |k| k % 2 == 1, "an odd number"), ("prime", |k| k > 1 && (2..k).take_while(|d| d * d <= k).all(|d| k % d != 0), "a prime number")] {
        if q.takes(&[w]) {
            if s > 10_000 { return Some(Err(BUDGET.into())); }
            if repeated.is_some() && sum_word {
                return Some(Err("Ask for the chance of one such total first; the chance of getting it every time is that chance multiplied by itself".into()));
            }
            if let Some(k) = repeated {
                let hits = (1..=s).filter(|k| f(*k)).count() as i64;
                allow(q);
                let m = if n.is_some() || rolls.is_some() { many } else { k };
                let a = binomial_answer("Dice", format!("the probability of {name} exactly {k} times in {m} rolls of a {s}-sided die"), m, &fr(hits, s), &Want::Exactly(k), "successes");
                return Some(a.map(|a| if m == k { fair(a).note("Every roll has to work, because no other number of rolls was given") } else { fair(a) }));
            }
            if sum_word || many > 1 && !q.has(&["all", "each", "both"]) {
                let v = match dice_totals(many as usize, s as usize) { Some(v) => v, None => return Some(Err(BUDGET.into())) };
                allow(q);
                let hits = v.iter().enumerate().filter(|(i, _)| f(*i as i64 + many)).fold(Int::ZERO, |x, (_, y)| x + y);
                return Some(Ok(fair(ans("Dice total", format!("the probability that the total of {set} is {name}")).chance(&Num::exact(Rat::new(hits, Int::from(s).pow(many as u64)))))));
            }
            q.allow(&["all", "each", "both"]);
            let hits = (1..=s).filter(|k| f(*k)).count() as i64;
            return Some(per_die(hits, &Want::Exactly(many), name, q));
        }
    }
    // Counts of a face: "two sixes", "at least one 6", "no sixes"
    for (word, f) in FACES {
        if q.has(&[word]) {
            let mut w = want(q, &[word]);
            if w.is_none() {
                q.takes(&[word]);
                w = Some(if q.takes(&["all"]) { Want::Exactly(many) } else { return None });
            }
            let w = w?;
            if f > s { return Some(Err(format!("A {s}-sided die has no {f}"))); }
            if let (Want::Exactly(k), None, None) = (&w, n, rolls) {
                // "two sixes" alone means every die shown is a six
                if *k > 1 {
                    let k = *k;
                    allow(q);
                    return Some(binomial_answer("Dice", format!("the probability that {k} {s}-sided dice all show a {f}"), k, &fr(1, s), &Want::Exactly(k), "successes").map(|a| fair(a).note("The number of dice was not given, so every die was taken to count")));
                }
            }
            return Some(per_die(1, &w, &format!("a {f}"), q));
        }
    }
    // "at least one 6", "exactly one six", "exactly two 4"
    for (phrase, least) in [("at least one", true), ("exactly one", false), ("at least 1", true), ("exactly 1", false), ("one or more", true), ("at least a", true)] {
        if let Some(i) = q.find(phrase) {
            let k = i + q.at(i, phrase);
            if let Some(f) = int(q, k) {
                q.mark(i, k + 1 - i);
                if f < 1 || f > s { return Some(Err(format!("A {s}-sided die has no {f}"))); }
                return Some(per_die(1, &if least { Want::AtLeast(1) } else { Want::Exactly(1) }, &format!("a {f}"), q));
            }
        }
    }
    // "no 6", "neither is 6"
    for phrase in ["no", "neither is", "neither is a", "none is", "none is a", "none are"] {
        if let Some(i) = q.find(phrase) {
            let k = i + q.at(i, phrase);
            if let Some(f) = int(q, k).filter(|_| !sum_word) {
                q.mark(i, k + 1 - i);
                if f < 1 || f > s { return Some(Err(format!("A {s}-sided die has no {f}"))); }
                return Some(per_die(1, &Want::Exactly(0), &format!("a {f}"), q));
            }
        }
    }
    // "a 1, 2 or 3" on one die
    let nums = q.nums();
    if nums.len() > 2 && many == 1 && !sum_word && q.raw(nums[nums.len() - 1] - 1) == "or" && nums.windows(2).all(|w| w[1] - w[0] <= 2) {
        let mut v: Vec<i64> = nums.iter().filter_map(|&i| int(q, i)).collect();
        if v.len() != nums.len() {
            return None;
        }
        q.mark(nums[0], nums[nums.len() - 1] - nums[0] + 1);
        allow(q);
        v.sort();
        v.dedup();
        if v[0] < 1 || v[v.len() - 1] > s { return Some(Err(format!("A {s}-sided die shows 1 to {s}"))); }
        return Some(per_die(v.len() as i64, &Want::Exactly(1), &format!("one of {}", join(&v.iter().map(|x| x.to_string()).collect::<Vec<_>>())), q));
    }
    // Lists: "a 1 or a 2"
    let nums: Vec<usize> = q.nums();
    if let ([i, j], 2, false) = (&nums[..], many, sum_word) {
        if q.raw(i + 1) == "and" && (*j == i + 3 && matches!(q.raw(i + 2), "a" | "an")) {
            let (a, b) = (int(q, *i)?, int(q, *j)?);
            q.mark(*i, 4);
            allow(q);
            if a < 1 || b < 1 || a > s || b > s { return Some(Err(format!("A {s}-sided die shows 1 to {s}"))); }
            return Some(Ok(fair(ans("Dice", format!("the probability that {set} show a {a} and a {b}, in either order")).chance(&Num::exact(fr(if a == b { 1 } else { 2 }, s * s))).step("Rolls that work", format!("{} of {}", if a == b { 1 } else { 2 }, s * s)))));
        }
    }
    let joined = nums.len() == 2 && (nums[0]..nums[1]).any(|i| q.raw(i) == "or") && (nums[0] + 1..nums[1]).all(|i| matches!(q.raw(i), "or" | "a" | "an" | "either" | ","));
    if joined {
        let (a, b) = (int(q, nums[0])?, int(q, nums[1])?);
        if many > 1 && (a > s || b > s) || sum_word {
            // Two possible totals
            q.mark(nums[0], nums[1] - nums[0] + 1);
            allow(q);
            q.allow(&["either"]);
            let v = match dice_totals(many as usize, s as usize) { Some(v) => v, None => return Some(Err(BUDGET.into())) };
            let at = |t: i64| if t < many { Int::ZERO } else { v.get((t - many) as usize).cloned().unwrap_or(Int::ZERO) };
            let hits = if a == b { at(a) } else { at(a) + at(b) };
            return Some(Ok(fair(ans("Dice total", format!("the probability that the total of {set} is {a} or {b}")).chance(&Num::exact(Rat::new(hits, Int::from(s).pow(many as u64)))))));
        }
        q.mark(nums[0], nums[1] - nums[0] + 1);
        q.allow(&["either"]);
        if a < 1 || b < 1 || a > s || b > s { return Some(Err(format!("A {s}-sided die shows 1 to {s}"))); }
        return Some(per_die(if a == b { 1 } else { 2 }, &if many == 1 { Want::Exactly(1) } else { Want::AtLeast(1) }, &format!("a {a} or a {b}"), q));
    }
    // "a 6 and a 6", "a 1 and a 2": one number for each of two dice
    let faces: Vec<usize> = q.nums();
    if let ([a, b], 2, false) = (faces.as_slice(), many, sum_word) {
        if (a + 1..*b).any(|i| q.raw(i) == "and") && (a + 1..*b).all(|i| matches!(q.raw(i), "and" | "a" | "an" | "one")) && !matches!(q.raw(a.wrapping_sub(1)), "between" | "from") {
            let (x, y) = (int(q, *a)?, int(q, *b)?);
            q.mark(*a, b - a + 1);
            allow(q);
            if [x, y].iter().any(|f| !(1..=s).contains(f)) {
                return Some(Err(format!("A {s}-sided die shows only 1 to {s}")));
            }
            let hits = if x == y { 1 } else { 2 };
            return Some(Ok(fair(ans("Dice", format!("the probability that one die shows {x} and the other {y}, in either order")).chance(&Num::exact(fr(hits, s * s))).step("Count ordered pairs", format!("{hits} of {s} × {s}")))));
        }
    }
    // One or two numbers with a comparison
    let every = many > 1 && !sum_word && q.takes(&["both", "all", "each", "every"]);
    let w = compare(q)?;
    if every {
        let (a, b) = w.range(s);
        let what = match w { Want::Exactly(k) => k.to_string(), _ => format!("a number that is {}", w.say()) };
        return Some(per_die((b.min(s) - a.max(1) + 1).max(0), &Want::Exactly(many), &what, q));
    }
    let single = matches!(w, Want::Exactly(_));
    if many == 1 {
        let (a, b) = w.range(s);
        let hits = (b.min(s) - a.max(1) + 1).max(0);
        allow(q);
        if let Want::Exactly(k) = w {
            if k < 1 || k > s {
                return Some(Ok(fair(ans("Dice", format!("the probability of {k} on {set}")).chance(&Num::exact(r(0))).step("Why", format!("The numbers on it are 1 to {s}")))));
            }
        }
        return Some(Ok(fair(ans("Dice", format!("the probability that {set} shows {}", w.say())).chance(&Num::exact(fr(hits, s))).step("Count the sides that work", format!("{hits} of {s}")))));
    }
    if let (Want::Exactly(k), false) = (&w, sum_word) {
        if *k <= s && *k >= 1 && rolls.is_some() {
            // "a 6 in 4 rolls": at least one of them
            let mut a = match per_die(1, &Want::AtLeast(1), &format!("a {k}"), q) { Ok(a) => a, e => return Some(e) };
            let v = Dist::Binomial { n: many, p: fr(1, s) }.density(&r(1)).ok()?;
            a = a.alt(format!("If exactly one {k} was meant"), ans("", "").chance(&v).result);
            return Some(Ok(a));
        }
    }
    let mut a = match total(&w, q) { Ok(a) => a, e => return Some(e) };
    if let (Want::Exactly(k), true, false) = (&w, single, sum_word) {
        if *k <= s {
            let v = Dist::Binomial { n: many, p: fr(1, s) }.between(Some((r(1), true)), None).ok()?;
            a = a.alt(format!("If at least one die showing {k} was meant"), ans("", "").chance(&v).result);
        }
    }
    Some(Ok(a))
}
/// "7", "at least 15", "more than 9", "between 5 and 9", "10 or higher", "≥ 10".
fn compare(q: &mut Q) -> Option<Want> {
    let n = q.nums();
    let paired = q.raw(n.first()? + 1) != "and" || n[0] > 0 && matches!(q.raw(n[0] - 1), "between" | "from");
    if n.len() == 2 && paired && matches!(q.raw(n[0] + 1), "and" | "to" | "-") && n[1] == n[0] + 2 {
        let (a, b) = (int(q, n[0])?, int(q, n[1])?);
        q.mark(n[0], 3);
        q.takes(&["between", "from"]);
        return Some(Want::Between(a, b));
    }
    let [i] = n[..] else { return None };
    let k = int(q, i)?;
    q.mark(i, 1);
    if q.takes(&["or more", "or higher", "or greater", "or above", "or better", "or over", "+"]) || q.takes(&["at least", "no less than", "≥", "minimum"]) {
        return Some(Want::AtLeast(k));
    }
    if q.takes(&["or less", "or lower", "or fewer", "or below", "or under"]) || q.takes(&["at most", "no more than", "≤", "up to", "maximum"]) {
        return Some(Want::AtMost(k));
    }
    if q.takes(&["more than", "greater than", "higher than", "over", "above", ">", "bigger than", "larger than", "exceeding", "exceeds"]) {
        return Some(Want::AtLeast(k + 1));
    }
    if q.takes(&["less than", "fewer than", "lower than", "under", "below", "<", "smaller than"]) {
        return Some(Want::AtMost(k - 1));
    }
    q.allow(&["exactly", "="]);
    Some(Want::Exactly(k))
}

// ---------- cards ----------
fn poker(q: &mut Q) -> Out {
    const NAMES: &[(&[&str], usize)] = &[
        (&["royal flush"], 0), (&["straight flush"], 1), (&["four of a kind", "4 of a kind", "quads"], 2), (&["full house"], 3), (&["flush"], 4), (&["straight"], 5),
        (&["three of a kind", "3 of a kind", "trips"], 6), (&["two pair", "two pairs", "2 pair", "2 pairs"], 7), (&["one pair", "a pair", "pair", "1 pair"], 8), (&["high card", "nothing"], 9),
    ];
    if q.has(&["dice", "die", "coin", "coins", "toilet"]) {
        return None;
    }
    let k = NAMES.iter().filter_map(|(w, k)| q.clone().take(w).map(|_| *k)).next()?;
    if !(asks_chance(q) || q.has(&["poker", "hand", "hands", "how many"])) || (k >= 5 && !q.has(&["poker", "hand", "hands", "cards", "card", "deck", "dealt"])) {
        return None;
    }
    q.take(NAMES[k].0);
    q.claim("a poker hand");
    let better = q.takes(&["or better", "or higher", "at least"]);
    let n = q.before(&["cards", "card hand", "card poker hand", "card poker", "card draw", "card"]);
    q.allow(CHANCE);
    q.allow(&["poker", "hand", "hands", "deck", "standard", "dealt", "drawing", "draw", "being", "cards", "card", "random", "are", "in", "deal", "52", "number"]);
    if n.is_some_and(|n| n != r(5)) {
        return Some(Err("I count poker hands for five cards only; other games use other rules".into()));
    }
    let h = &HANDS[k];
    let ways = if better { HANDS[..=k].iter().map(|h| h.ways).sum() } else { h.ways };
    let mut a = ans("Poker hand", format!("the probability that a five-card hand is ranked “{}”{}", h.name, if better { " or better" } else { "" })).chance(&Num::exact(fr(ways, HANDS_TOTAL)));
    a = a.step("Hands of five cards", format!("C(52,5) = {}", group(&HANDS_TOTAL.to_string()))).step("Hands that count", if better { group(&ways.to_string()) } else { format!("{} ({})", group(&ways.to_string()), h.how) });
    a = a.note("Each hand counts only as its best rank, so a straight flush is not also a flush").assume("a well-shuffled 52-card deck");
    if !better && k > 0 {
        let sum: i64 = HANDS[..=k].iter().map(|h| h.ways).sum();
        a = a.alt(format!("{} or better", h.name), fr(sum, HANDS_TOTAL).to_string());
    }
    Some(Ok(a.rows(&["Hand", "Ways", "Probability"], HANDS.iter().map(|h| vec![h.name.into(), group(&h.ways.to_string()), pct(&fr(h.ways, HANDS_TOTAL))]).collect())))
}
/// A kind of card: name, words for it, and which of 52 cards belong (as a bit set).
fn card_kind(q: &Q, i: usize) -> Option<(String, u64, usize)> {
    let suit = |s: u32| 0x1fffu64 << (13 * s);
    let rank = |k: u32| (0..4).map(|s| 1u64 << (13 * s + k)).sum::<u64>();
    let w = q.raw(i);
    let s = w.strip_suffix('s').unwrap_or(w);
    const RANKS: [(&str, u32); 4] = [("ace", 0), ("jack", 10), ("queen", 11), ("king", 12)];
    const NUMS: [&str; 9] = ["twos", "threes", "fours", "fives", "sixes", "sevens", "eights", "nines", "tens"];
    const SUITS: [&str; 4] = ["heart", "diamond", "club", "spade"];
    let rank_at = |i: usize| -> Option<(String, u32)> {
        let w = q.raw(i);
        let s = w.strip_suffix('s').unwrap_or(w);
        RANKS.iter().find(|p| p.0 == s).map(|p| (p.0.to_string(), p.1)).or_else(|| NUMS.iter().position(|p| *p == w).map(|k| ((k + 2).to_string(), k as u32 + 1)))
    };
    if let Some((name, k)) = rank_at(i) {
        // ace of spades
        if q.raw(i + 1) == "of" {
            let t = q.raw(i + 2);
            if let Some(s) = SUITS.iter().position(|x| *x == t.strip_suffix('s').unwrap_or(t)) {
                return Some((format!("{name} of {}s", SUITS[s]), rank(k) & suit(s as u32), 3));
            }
        }
        return Some((name, rank(k), 1));
    }
    if let Some(k) = SUITS.iter().position(|x| *x == s) {
        return Some((s.to_string(), suit(k as u32), 1));
    }
    let red = suit(0) | suit(1);
    let face = rank(10) | rank(11) | rank(12);
    let color = |i: usize| match q.raw(i) { "red" => Some(("red", red)), "black" => Some(("black", red << 26)), _ => None };
    if let Some((c, m)) = color(i) {
        if let Some((name, k)) = rank_at(i + 1) {
            return Some((format!("{c} {name}"), m & rank(k), 2));
        }
        if q.at(i + 1, "face cards") + q.at(i + 1, "face card") > 0 {
            return Some((format!("{c} face card"), m & face, 3));
        }
        return Some((format!("{c} card"), m, 1 + matches!(q.raw(i + 1), "card" | "cards") as usize));
    }
    let n = q.at(i, "face cards").max(q.at(i, "face card")).max(q.at(i, "picture card")).max(q.at(i, "picture cards"));
    (n > 0).then_some(("face card".to_string(), face, n))
}
fn cards(q: &mut Q) -> Out {
    let deck = q.has(&["card", "cards", "deck", "drawing", "draw", "dealt", "pack"]);
    if !deck || q.has(&["marbles", "balls", "bag", "urn", "jar", "box"]) || q.has(&["dice", "coin"]) {
        return None;
    }
    let first = (0..q.len()).find(|&i| card_kind(q, i).is_some())?;
    q.claim("a question about playing cards");
    let back = q.takes(&["with replacement", "replacing", "with replacing"]);
    q.takes(&["without replacement", "without replacing"]);
    // The size of the deck is not the number drawn
    q.takes(&["from 52 cards", "out of 52 cards", "deck of 52 playing cards", "pack of 52 playing cards", "deck of 52 cards", "pack of 52 cards", "52 card deck", "52 cards deck", "deck of 52", "pack of 52", "52 playing cards"]);
    let mut n = plain_count(q, &["cards", "draws", "card hand", "card poker hand", "random cards"]);
    q.takes(&["in a row", "consecutively", "in succession", "back to back"]);
    if q.has(&["both"]) {
        n = n.or(Some(2));
    }
    let all = q.takes(&["both", "all"]);
    let every = !all && (q.has(&["are"]) && q.takes(&["each"]));
    // Kinds: "king or heart"
    let (mut name, mut set, len) = card_kind(q, first)?;
    let mut end = first + len;
    while matches!(q.raw(end), "or") {
        let k = end + 1 + matches!(q.raw(end + 1), "a" | "an") as usize;
        let (m, s, l) = card_kind(q, k)?;
        name = format!("{name} or {m}");
        set |= s;
        q.mark(end, k + l - end);
        end = k + l;
    }
    // "a king then a queen": two different things
    if let Some(k) = (end..q.len()).find(|&i| card_kind(q, i).is_some()) {
        let (m, t, l) = card_kind(q, k)?;
        let ordered = q.takes(&["then", "followed by", "first and"]) || q.takes(&["and"]) && q.has(&["second"]);
        q.mark(first, len);
        q.mark(k, l);
        q.allow(CHANCE);
        q.allow(&["card", "cards", "deck", "drawing", "draw", "drawn", "dealt", "and", "first", "second", "next", "standard", "one", "then", "two", "random"]);
        if n.is_some_and(|n| n != 2) || !ordered && set & t != 0 || all {
            return None;
        }
        let (x, y, z) = (set.count_ones() as i64, t.count_ones() as i64, (set & t).count_ones() as i64);
        let ways = |b: bool| if ordered { if b { x * y } else { x * y - z } } else { 2 * x * y };
        let total = |b: bool| if b { 52 * 52 } else { 52 * 51 };
        let v = |b: bool| Num::exact(fr(ways(b), total(b)));
        let read = format!("the probability of drawing {name} {} {m}, two cards {} replacement", if ordered { "and then" } else { "and" }, if back { "with" } else { "without" });
        let a = ans("Playing cards", read).chance(&v(back)).step("Ordered pairs of cards that work", ways(back).to_string()).step("All ordered pairs", if back { "52 × 52" } else { "52 × 51" });
        let a = a.alt(if back { "Without putting the first card back" } else { "If the first card is put back" }, v(!back).lo.to_string());
        return Some(Ok(if ordered { a } else { a.alt("In exactly that order", fr(ways(back) / 2, total(back)).to_string()) }.assume("a well-shuffled 52-card deck")));
    }
    let good = set.count_ones() as i64;
    // Put a marker word where the kind stood so that "at least 2 aces" can be read
    q.t[first].raw = "kind".into();
    q.mark(first + 1, end.max(first + 1) - first - 1);
    let w = want(q, &["kind"]);
    if w.is_none() {
        q.takes(&["kind"]);
    }
    let w = if w.is_none() && !all && q.takes(&["twice"]) { n = n.or(Some(2)); Some(Want::Exactly(2)) } else { w };
    q.allow(CHANCE);
    q.allow(&["card", "cards", "deck", "drawing", "draw", "drawn", "dealt", "deal", "pack", "standard", "playing", "random", "shuffled", "single", "one", "hand", "picking", "pick", "pulling", "pull", "and", "are", "regular", "full", "well", "each", "in", "any", "being", "selecting", "choosing", "at", "exactly", "poker"]);
    let w = match (w, all || every) {
        (Some(w), false) => w,
        (Some(Want::Exactly(k)), true) => { n = n.or(Some(k)); Want::Exactly(k) }
        (None, true) => Want::Exactly(n?),
        (None, false) => if n.unwrap_or(1) > 1 { Want::AtLeast(1) } else { Want::Exactly(1) },
        _ => return None,
    };
    let n = match (n, &w) { (Some(n), _) => n, (None, Want::Exactly(k)) => (*k).max(1), _ => return Some(Err("I need to know how many cards are drawn".into())) };
    if n > 52 && !back {
        return Some(Err("A deck has only 52 cards".into()));
    }
    let (a, b) = w.range(n);
    let read = if n == 1 { format!("the probability that one card from a full deck is: {name}") } else { format!("the probability of {} × {name} in {n} cards drawn {} replacement", w.say(), if back { "with" } else { "without" }) };
    Some(drawn(ans("Playing cards", read), 52, good, n, a, b, back).map(|x| {
        let x = x.step("Cards that count", format!("{good} of 52"));
        let x = if let (Want::Exactly(k), true) = (&w, n > 1) {
            if *k > 0 && *k < n { let v = Dist::Hypergeometric { total: 52, good, draws: n }.between(Some((r(*k), true)), None).map(|v| ans("", "").chance(&v).result).unwrap_or_default(); if back { x } else { x.alt(format!("If at least {k} was meant"), v) } } else { x }
        } else { x };
        x.assume("a well-shuffled 52-card deck")
    }))
}
/// Drawing n things from `total`, of which `good` count; between a and b successes.
fn drawn(x: LifeAnswer, total: i64, good: i64, n: i64, a: i64, b: i64, back: bool) -> Result<LifeAnswer, String> {
    let ends = (Some((r(a), true)), Some((r(b), true)));
    let hyper = Dist::Hypergeometric { total, good, draws: n };
    let binom = Dist::Binomial { n, p: fr(good, total) };
    let (d, o) = if back { (&binom, &hyper) } else { (&hyper, &binom) };
    let v = d.between(ends.0.clone(), ends.1.clone())?;
    let mut x = x.chance(&v);
    if n == 1 {
        return Ok(x);
    }
    x = if back {
        x.step("Every draw is alike and independent", format!("sum of C({n},k) × ({good}/{total})^k × ({}/{total})^({n}-k) for k from {a} to {b}", total - good))
    } else if a == b {
        x.step("Count hands", format!("C({good},{a}) × C({},{}) / C({total},{n}) = {} × {} / {}", total - good, n - a, choose(good, a), choose(total - good, n - a), choose(total, n)))
    } else {
        x.step("Count hands", format!("sum of C({good},k) × C({},{n}-k) / C({total},{n}) for k from {a} to {b}", total - good))
    };
    if let Ok(w) = o.between(ends.0, ends.1) {
        x = x.alt(if back { "Without putting anything back" } else { "If each one is put back before the next draw" }, ans("", "").chance(&w).result);
    }
    Ok(if back { x } else { x.note("Nothing is put back between draws") })
}

// ---------- birthdays ----------
fn birthday(q: &mut Q) -> Out {
    if !q.has(&["birthday", "birthdays"]) || !q.has(&["share", "shared", "same", "problem", "paradox", "sharing", "match", "matching", "common"]) {
        return None;
    }
    q.claim("the birthday problem");
    let days = plain_count(q, &["days in a year", "days a year", "day year", "days"]).unwrap_or(365);
    let words = |q: &mut Q| {
        q.allow(CHANCE);
        q.takes(&["at least two", "at least 2", "two or more", "2 or more", "more than one", "more than 1"]);
        q.allow(&["birthday", "birthdays", "share", "shared", "sharing", "same", "problem", "paradox", "match", "matching", "room", "group", "people", "person", "two", "class", "any", "common", "between", "among", "students", "needed", "before", "them", "party", "greater", "than", "over", "and", "kids", "children"]);
        if let Some(i) = q.nums().into_iter().find(|&i| int(q, i) == Some(2)) { q.mark(i, 1); }
    };
    let fair = |a: LifeAnswer| a.assume(format!("birthdays are spread evenly over {days} days and leap days are ignored"));
    if !(1..=100_000).contains(&days) {
        q.mark(0, q.len());
        return Some(Err("I need a year of 1 to 100,000 days".into()));
    }
    let n = plain_count(q, &["people", "persons", "students", "person", "kids", "children", "friends", "guests", "players"]).filter(|n| *n != 2 || q.nums().is_empty()).or_else(|| {
        // On a copy, so that "a room of 20%" stays unread and is reported
        let mut p = q.clone();
        let i = p.after_at(&["group of", "class of", "room of", "party of", "room with"])?;
        let v = int(q, i)?;
        *q = p;
        Some(v)
    });
    let goal = if n.is_none() { q.percent() } else { None };
    if let Some(g) = &goal {
        words(q);
        if g <= &r(0) || g > &r(1) {
            return Some(Err("I need a probability above 0% and up to 100%".into()));
        }
        let Some(k) = people_for_birthday(g, days) else { return Some(Err(BUDGET.into())) };
        let say = |k: i64| shared_birthday(k, days).prob(7);
        return Some(Ok(fair(ans("Birthday problem", format!("the smallest group with at least a {} chance that two share a birthday", pct(g))).rat(&r(k)).words(count(k, "person").replace("persons", "people")).step(format!("With {k}"), say(k)).step(format!("With {}", k - 1), say(k - 1)))));
    }
    let n = n.or_else(|| q.nums().iter().rev().find_map(|&i| int(q, i).map(|v| (i, v))).filter(|p| p.1 > 2).map(|(i, v)| { q.mark(i, 1); v }));
    words(q);
    let Some(n) = n else { return Some(Err("I need the number of people, for example 23 people".into())) };
    let v = shared_birthday(n, days);
    Some(Ok(fair(ans("Birthday problem", format!("the probability that at least two of {n} people share a birthday")).chance(&v).step("Find the chance that all birthdays differ", format!("{days}/{days} × {}/{days} × ... ({n} factors) ≈ {}", days - 1, v.one_minus("").dec(7))).step("Take it from 1", "1 - that"))))
}

// ---------- bags ----------
const COLORS: &[&str] = &["red", "blue", "green", "yellow", "black", "white", "orange", "purple", "brown", "pink", "grey", "gray", "defective", "good", "bad", "broken", "faulty", "gold", "silver", "striped", "plain", "male", "female", "boys", "girls", "men", "women"];
const ITEMS: &[&str] = &["balls", "ball", "marbles", "marble", "socks", "sock", "candies", "candy", "beads", "bead", "chips", "chip", "cards", "items", "item", "bulbs", "tokens", "counters", "sweets", "jellybeans", "beans", "discs", "blocks", "parts", "ones", "one", "pens", "apples"];
fn urn(q: &mut Q) -> Out {
    if !(q.has(&["bag", "urn", "jar", "box", "drawer", "bowl", "hat", "container", "contains", "basket", "batch"]) || q.has(&["marbles", "balls", "socks"])) || !(asks_chance(q) || q.has(&["draw", "drawn", "pick", "choose", "taken"])) {
        return None;
    }
    q.claim("drawing from a bag");
    q.takes(&["one after the other", "one after another", "one by one", "one at a time"]);
    let back = q.takes(&["with replacement", "replacing", "put back", "replaced"]);
    q.takes(&["without replacement", "without replacing"]);
    // Contents: the first run of "5 red", "3 blue"
    let mut kinds: Vec<(String, i64)> = vec![];
    let mut i = 0;
    while i < q.len() {
        let color = |q: &Q, k: usize| COLORS.contains(&q.raw(k)).then(|| q.raw(k).to_string());
        if let (Some(n), Some(c)) = (int(q, i), color(q, i + 1)) {
            if kinds.iter().any(|k| k.0 == c) {
                break;
            }
            // Once drawing words begin, counts describe the draw
            let verb = (0..i).rev().find(|k| matches!(q.raw(*k), "draw" | "drawing" | "drawn" | "pick" | "picking" | "picked" | "chosen"));
            // "draw 2 from an urn with 4 red 6 white" goes on to say what is in it
            if verb.is_some_and(|k| !(k..i).any(|j| matches!(q.raw(j), "from" | "with" | "containing" | "contains" | "holding"))) && !kinds.is_empty() {
                break;
            }
            kinds.push((c, n));
            q.mark(i, 2);
            i += 2;
            if ITEMS.contains(&q.raw(i)) {
                q.mark(i, 1);
            }
            continue;
        }
        i += 1;
    }
    // "10 marbles, 4 of which are red"
    if kinds.is_empty() {
        let found = (0..q.len()).find_map(|i| {
            let k = int(q, i)?;
            let n = ["of which are", "of them are", "of them", "are", "of these are"].iter().map(|w| q.at(i + 1, w)).max()?;
            (n > 0 && COLORS.contains(&q.raw(i + 1 + n))).then(|| (i, n + 2, q.raw(i + 1 + n).to_string(), k))
        });
        if let Some((i, n, c, k)) = found {
            q.mark(i, n);
            kinds.push((c, k));
        }
    }
    if kinds.is_empty() {
        return None;
    }
    // "20 bulbs, 4 defective" gives the total instead of the other kind
    let total = if kinds.len() == 1 { plain_count(q, &["bulbs", "items", "balls", "marbles", "parts", "people", "chips", "cards", "candies", "socks", "beads", "students"]).or_else(|| q.after(&["box of", "bag of", "batch of", "lot of", "shipment of", "carton of"]).and_then(|v| v.to_i64())) } else { None };
    let sum: i64 = kinds.iter().map(|k| k.1).sum();
    let all = total.unwrap_or(sum);
    if kinds.len() == 1 && total.is_none() || all < sum {
        return Some(Err("I need to know everything that is in the bag, for example 5 red and 3 blue".into()));
    }
    let mut n = None;
    for v in ["draw", "drawing", "pick", "picking", "choose", "choosing", "take", "taking", "select", "selecting", "drawn", "taken", "chosen", "picked", "selected"] {
        for i in 0..q.len() {
            if q.raw(i) == v {
                if let Some(k) = int(q, i + 1).filter(|_| !COLORS.contains(&q.raw(i + 2))) {
                    n = Some(k);
                    q.mark(i, 2);
                } else if let Some(k) = i.checked_sub(1).and_then(|j| int(q, j).map(|k| (j, k))).or_else(|| i.checked_sub(2).and_then(|j| int(q, j).filter(|_| ITEMS.contains(&q.raw(j + 1)) || q.raw(j + 1) == "are").map(|k| (j, k)))).or_else(|| i.checked_sub(3).and_then(|j| int(q, j).filter(|_| ITEMS.contains(&q.raw(j + 1)) && q.raw(j + 2) == "are").map(|k| (j, k)))) {
                    n = Some(k.1);
                    q.mark(k.0, i + 1 - k.0);
                }
            }
        }
        if n.is_some() {
            break;
        }
    }
    if let Some(n) = n.filter(|n| *n > all && !back) {
        q.mark(0, q.len());
        return Some(Err(format!("{n} cannot be drawn, because there are only {all} in it")));
    }
    let differ = q.takes(&["different color", "different colour", "different colors", "different colours", "not the same color", "not the same colour"]);
    let same = q.takes(&["same color", "same colour", "matching pair", "match", "matching", "same"]);
    // "The first is red and the second is blue", "one after the other"
    let first = q.takes(&["first is", "first one is", "first ball is", "first marble is", "first"]);
    let second = q.takes(&["second is", "second one is", "second ball is", "second marble is", "second"]);
    let turn = first && second;
    if q.has(&["both"]) || turn {
        n = n.filter(|n| *n > 1).or(Some(2));
    }
    let allow = |q: &mut Q| {
        q.allow(CHANCE);
        q.allow(ITEMS);
        q.allow(&["bag", "urn", "jar", "box", "drawer", "bowl", "hat", "container", "contains", "contain", "containing", "basket", "batch", "and", "draw", "drawing", "drawn", "pick", "picking", "picked", "choose", "choosing", "chosen", "take", "taking", "taken", "random", "at", "randomly", "are", "color", "colour", "of", "same", "one", "after", "holds", "there", "select", "selected", "selecting", "a", "being", "them", "exactly", "two", "each", "out"]);
    };
    let inside = join(&kinds.iter().map(|(c, k)| format!("{k} {c}")).chain((total.is_some()).then(|| format!("{} others", all - sum))).collect::<Vec<_>>());
    let how = if back { "putting each one back" } else { "putting nothing back" };
    let fair = |a: LifeAnswer| a.assume("every item is equally likely to be drawn");
    let drawable = |n: i64| if n < 1 || n > all && !back { Err(format!("There are only {all} to draw from")) } else if n > 2000 { Err(BUDGET.to_string()) } else { Ok(()) };
    if same || differ {
        let n = n.unwrap_or(2);
        allow(q);
        q.allow(&["they", "both", "all"]);
        return Some((|| {
            drawable(n)?;
            if n < 2 {
                return Err("I need at least two draws to compare colours".into());
            }
            if total.is_some() {
                return Err("To compare colours I need to know every colour in the bag".into());
            }
            if differ {
                // Coefficient of t^n in the product of (1 + k t): one of each of n different colours
                let mut e = vec![Int::ONE];
                for (_, k) in &kinds {
                    let up: Vec<Int> = e.iter().map(|c| c * &Int::from(*k)).collect();
                    e.push(Int::ZERO);
                    up.into_iter().enumerate().for_each(|(i, c)| e[i + 1] = &e[i + 1] + &c);
                }
                let ways = e.get(n as usize).cloned().unwrap_or(Int::ZERO);
                let v = if back { Rat::new(ways * Int::factorial(n as u64), Int::from(all).pow(n as u64)) } else { Rat::new(ways, choose(all, n)) };
                let a = ans("Drawing from a bag", format!("the probability that {n} drawn from {inside} all have different colours, {how}")).chance(&Num::exact(v));
                return Ok(fair(a.step("Count the draws with one item from each of that many colours", if back { format!("divided by {all}^{n}") } else { format!("divided by C({all},{n})") })));
            }
            let mut v = r(0);
            for (_, k) in &kinds {
                let d = if back { Dist::Binomial { n, p: fr(*k, all) } } else { Dist::Hypergeometric { total: all, good: *k, draws: n } };
                v = v + d.density(&r(n))?.lo;
            }
            let a = ans("Drawing from a bag", format!("the probability that {n} drawn from {inside} are all the same colour, {how}")).chance(&Num::exact(v));
            Ok(fair(a.step("Add the chance of each colour", kinds.iter().map(|(c, k)| if back { format!("({k}/{all})^{n} for {c}") } else { format!("C({k},{n})/C({all},{n}) for {c}") }).collect::<Vec<_>>().join(" + "))))
        })());
    }
    // The colours asked for, each with its place and number
    let size = |c: &str| kinds.iter().find(|k| k.0 == c).map(|k| k.1);
    let mut goals: Vec<(String, i64)> = vec![];
    if q.takes(&["one of each color", "one of each colour", "1 of each color", "1 of each colour", "one of each", "one each color"]) {
        goals = kinds.iter().map(|k| (k.0.clone(), 1)).collect();
    }
    let at: Vec<usize> = (0..q.len()).filter(|&i| COLORS.contains(&q.raw(i)) && !ITEMS.contains(&q.raw(i))).collect();
    if goals.is_empty() && at.is_empty() {
        return Some(Err("I need to know which colour you want, for example that both are red".into()));
    }
    if let Some(c) = at.iter().map(|&i| q.raw(i)).find(|c| size(c).is_none()) {
        return Some(Err(format!("The bag has nothing {c} in it, as far as I was told")));
    }
    if at.len() == 2 && q.raw(at[0] + 1 + matches!(q.raw(at[0] + 1), "one" | "marble" | "ball") as usize) == "or" && n.unwrap_or(1) == 1 && q.raw(at[0]) != q.raw(at[1]) {
        let (c, d) = (q.raw(at[0]).to_string(), q.raw(at[1]).to_string());
        at.iter().for_each(|&i| q.mark(i, 1));
        allow(q);
        q.allow(&["or", "either"]);
        let good = size(&c)? + size(&d)?;
        return Some(Ok(fair(ans("Drawing from a bag", format!("the probability of {c} or {d} when drawing 1 from {inside}")).chance(&Num::exact(fr(good, all))).step("In the bag", format!("{all}, of which {good} are {c} or {d}")))));
    }
    if at.len() > 1 {
        for &i in &at {
            let (c, before) = (q.raw(i).to_string(), i.checked_sub(1).and_then(|j| int(q, j)));
            if before.is_some() {
                q.mark(i - 1, 1);
            }
            q.mark(i, 1);
            goals.push((c, before.unwrap_or(1)));
        }
    }
    if !goals.is_empty() {
        let mut ordered = turn;
        while q.takes(&["and then", "then", "followed by"]) {
            ordered = true;
        }
        allow(q);
        return Some((|| {
            let want = goals.iter().map(|g| g.1).sum::<i64>();
            let n = n.unwrap_or(want);
            drawable(n)?;
            if want != n {
                return Err(format!("The colours asked for add up to {want}, but {n} are drawn, so please say what the others should be"));
            }
            let words = goals.iter().map(|(c, k)| format!("{k} {c}")).collect::<Vec<_>>();
            if ordered {
                let mut left = kinds.clone();
                let (mut v, mut out, mut parts) = (r(1), 0, vec![]);
                for (c, k) in &goals {
                    let slot = left.iter_mut().find(|x| x.0 == *c).ok_or("I lost track of a colour")?;
                    for _ in 0..*k {
                        v = v * fr(slot.1.max(0), all - out);
                        if parts.len() < 12 { parts.push(format!("{}/{}", slot.1.max(0), all - out)); }
                        if !back { slot.1 -= 1; out += 1; }
                    }
                }
                let a = ans("Drawing from a bag", format!("the probability of {} in exactly that order from {inside}, {how}", words.join(" and then "))).chance(&Num::exact(v));
                return Ok(fair(a.step("Multiply the chance of each draw in turn", parts.join(" × "))));
            }
            let mut distinct: Vec<(String, i64)> = vec![];
            for (c, k) in &goals {
                match distinct.iter_mut().find(|d| d.0 == *c) { Some(d) => d.1 += k, None => distinct.push((c.clone(), *k)) }
            }
            let orders = multinomial(&distinct.iter().map(|d| d.1).collect::<Vec<_>>());
            let v = if back {
                distinct.iter().fold(Rat::from(orders), |v, (c, k)| v * fr(size(c).unwrap_or(0), all).pow(*k))
            } else {
                Rat::new(distinct.iter().fold(Int::ONE, |v, (c, k)| v * choose(size(c).unwrap_or(0), *k)), choose(all, n))
            };
            let a = ans("Drawing from a bag", format!("the probability of {} in any order from {inside}, {how}", join(&words))).chance(&Num::exact(v));
            Ok(fair(if back { a.step("Orders times the chance of each", format!("each draw has {all} possibilities")) } else { a.step("Choose the items of each colour", format!("{} / C({all},{n})", distinct.iter().map(|(c, k)| format!("C({},{k})", size(c).unwrap_or(0))).collect::<Vec<_>>().join(" × "))) }))
        })());
    }
    let goal = q.raw(at[0]).to_string();
    let good = size(&goal)?;
    // Of one draw alone nothing is known but what was in the bag, whichever it is
    if first != second && !q.has(&["both", "all", "none", "neither", "not", "at least", "at most", "exactly", "given", "if"]) {
        q.mark(at[0], 1);
        allow(q);
        let n = n.unwrap_or(1).max(1 + second as i64);
        return Some(drawable(n).map(|()| fair(ans("Drawing from a bag", format!("the probability that the {} of {n} drawn is {goal}, from {inside}, {how}", if first { "first" } else { "second" })).chance(&Num::exact(fr(good, all))).step("In the bag", format!("{all}, of which {good} are {goal}")).note("Every draw has the same chance as long as nobody has looked at the others"))));
    }
    let none = n.unwrap_or(1) == 1 && at[0] > 0 && q.raw(at[0] - 1) == "not";
    if none {
        q.mark(at[0] - 1, 1);
    }
    // "none is red"
    if q.takes(&["none is", "none are", "none of them is", "none of them are", "neither is", "none"]) {
        if n.is_none() {
            return Some(Err("I need to know how many are drawn".into()));
        }
        q.mark(at[0], 1);
        allow(q);
        let n = n?;
        return Some(drawable(n).and_then(|()| drawn(ans("Drawing from a bag", format!("the probability of no {goal} when drawing {n} from {inside}, {how}")), all, good, n, 0, 0, back)).map(fair));
    }
    let every = q.takes(&["both", "all"]);
    let w = if every || none { None } else { want(q, &[&goal]) };
    if w.is_none() {
        q.takes(&[&goal]);
    }
    allow(q);
    let assumed = n.is_none();
    let (w, n) = match (w, every, n) {
        _ if none => (Want::Exactly(0), 1),
        (Some(Want::Exactly(k)), _, None) if k > 0 => (Want::Exactly(k), k),
        (Some(_), _, None) => return Some(Err("I need to know how many are drawn".into())),
        (Some(w), _, Some(n)) => (w, n),
        (None, true, Some(n)) => (Want::Exactly(n), n),
        (None, true, None) => return Some(Err("I need to know how many are drawn".into())),
        (None, false, n) => { let n = n.unwrap_or(1); (if n == 1 { Want::Exactly(1) } else { Want::AtLeast(1) }, n) }
    };
    if let Err(e) = drawable(n) {
        q.mark(0, q.len());
        return Some(Err(e));
    }
    let (a, b) = w.range(n);
    Some(drawn(ans("Drawing from a bag", format!("the probability of {} {goal} when drawing {n} from {inside}, {how}", w.say())), all, good, n, a, b, back).map(|x| {
        let x = fair(x.step("In the bag", format!("{all}, of which {good} are {goal}")));
        if assumed && n > 1 { x.note(format!("The number drawn was not given, so {n} was used")) } else { x }
    }))
}

// ---------- repeated tries, tests, odds ----------
/// "1% drop rate, chance of at least one in 100 tries"
fn repeat(q: &mut Q) -> Out {
    const TRY: &[&str] = &["days", "weeks", "months", "years", "nights", "tries", "attempts", "times", "trials", "kills", "pulls", "draws", "tests", "shots", "chances", "runs", "spins", "people", "products", "items", "games", "boxes", "students", "patients", "bulbs", "parts", "seeds"];
    if !q.nums().iter().any(|&i| q.t[i].pct || q.val(i) < r(1) && q.val(i) > r(0)) || q.has(&["flips", "coin", "dice", "normal", "binomial", "poisson", "interest", "confidence", "tip", "tax", "off"]) {
        return None;
    }
    // "3 of 10", "3 out of 10"
    let part = (0..q.len()).find(|&i| int(q, i).is_some() && !q.raw(i + 1).is_empty() && {
        let j = i + 1 + q.at(i + 1, "out of").max(q.at(i + 1, "of the").max(q.at(i + 1, "of")));
        j > i + 1 && int(q, j).is_some()
    });
    if !(asks_chance(q) || q.has(&["success", "successes", "drop rate"])) || !(q.has(TRY) || part.is_some() || q.has(&["sample of"])) {
        return None;
    }
    q.claim("repeated independent tries");
    let mut n = None;
    if let Some(i) = part {
        let j = i + 1 + q.at(i + 1, "out of").max(q.at(i + 1, "of the").max(q.at(i + 1, "of")));
        n = int(q, j);
        // "3 of 10" becomes "3 successes"
        q.mark(i + 1, j - i);
        q.t[i + 1].raw = "success".into();
        q.used[i + 1] = false;
        // Words said twice name the thing that happens
        for k in 0..q.len() {
            let w = q.t[k].raw.clone();
            if w.len() > 2 && !["not", "least", "most", "more", "than", "less", "fewer"].contains(&w.as_str()) && q.t.iter().filter(|t| t.raw == w).count() > 1 {
                q.used[k] = q.t[k].num.is_none() && k != i + 1 || q.used[k];
            }
        }
        q.allow(&["player", "makes", "make", "making", "throws", "free", "basketball", "people", "population", "randomly", "random", "selected", "chosen", "sample", "group", "makes", "shots", "exactly?", "patients", "students", "customers", "products", "items"]);
    }
    let n = match n { Some(n) => n, None => match q.after(&["sample of", "batch of"]).and_then(|v| v.to_i64()) { Some(n) => n, None => plain_count(q, TRY)? } };
    let p = match q.percent() { Some(p) => p, None => { let i = q.nums().into_iter().find(|&i| q.val(i) < r(1) && !q.val(i).is_neg())?; q.mark(i, 1); q.val(i) } };
    let w = want(q, &["success", "successes", "hit", "hits", "drop", "drops", "win", "wins", "time", "defective", "defects", "failure", "failures", "rainy days", "rain", "rains", "pass", "germinate", "survive", "recover", "respond"]).or_else(|| (q.takes(&["at least once", "at least one", "at least 1", "one or more"])).then_some(Want::AtLeast(1))).or_else(|| q.takes(&["never", "none", "not once"]).then_some(Want::Exactly(0)));
    q.allow(CHANCE);
    q.allow(&["defective", "rain", "rains", "raining", "day", "year", "week", "days", "years", "success", "successes", "drop", "rate", "each", "time", "per", "try", "attempt", "event", "happens", "happen", "happening", "after", "and", "win", "winning", "item", "over", "out", "of", "has", "hit", "are", "shot", "trial", "with", "a", "one", "every", "independent", "sample", "in", "if", "machine", "produces", "items", "item", "products", "student", "students", "passes", "takes", "take", "test", "exam", "parts", "part", "bulbs", "seed", "seeds", "patient", "patients", "germinates", "survives", "recovers", "responds", "random"]);
    let Some(w) = w else { return Some(Err("I need to know how many successes you want, for example at least once".into())) };
    if p > r(1) || p.is_neg() {
        return Some(Err("A probability must lie between 0 and 1".into()));
    }
    Some(binomial_answer("Repeated tries", format!("{} success(es) in {} with a {} chance each time", w.say(), count(n, "try").replace("trys", "tries"), pct(&p)).replace("success(es)", if w == Want::Exactly(1) || w == Want::AtLeast(1) { "success" } else { "successes" }), n, &p, &w, "successes").map(|a| a.assume("every try has the same chance and none affects another")))
}
fn bayes(q: &mut Q) -> Out {
    // "1% prevalence 90% sensitivity": where the first number stands in front of its word, the others do so as well
    let word = |q: &Q, i: usize| matches!(q.raw(i), "prevalence" | "base" | "prior" | "incidence" | "sensitivity" | "specificity");
    let ahead = (0..q.len()).find(|&i| word(q, i)).is_some_and(|k| q.nums().iter().any(|&i| i < k));
    let mut rate = |names: &[&str], before: &[&str]| if ahead { q.before(before).or_else(|| q.after(names)) } else { q.after(names).or_else(|| q.before(before)) };
    let prev = rate(&["prevalence", "base rate", "prior", "incidence"], &["prevalence", "base rate", "prior", "of people have it", "of people have", "of the population has", "of the population have", "incidence"]);
    let sens = rate(&["sensitivity", "true positive rate"], &["sensitivity", "sensitive", "true positive rate"]);
    let spec = rate(&["specificity", "true negative rate"], &["specificity", "specific", "true negative rate"]).or_else(|| q.after(&["false positive rate", "false positives"]).or_else(|| q.before(&["false positive rate", "false positives"])).map(|f| r(1) - f));
    let acc = q.after(&["accuracy"]).or_else(|| q.before(&["accurate", "accuracy"]));
    let (sens, spec) = (sens.or_else(|| acc.clone()), spec.or_else(|| acc.clone()));
    if prev.is_none() || (sens.is_none() && spec.is_none()) {
        return None;
    }
    q.claim("a medical-test question");
    q.allow(CHANCE);
    q.allow(&["test", "tests", "positive", "disease", "rate", "bayes", "theorem", "and", "having", "sick", "given", "person", "people", "medical", "tested", "result", "actually", "true", "means", "probability", "ill", "infected", "condition"]);
    let (Some(p), Some(s), Some(c)) = (prev, sens, spec) else { return Some(Err("I need the prevalence, the sensitivity and the specificity (or the false positive rate)".into())) };
    if [&p, &s, &c].iter().any(|x| x.is_neg() || **x > r(1)) {
        return Some(Err("Each rate must lie between 0% and 100%".into()));
    }
    let (tp, fp) = (&p * &s, (r(1) - &p) * (r(1) - &c));
    let all = &tp + &fp;
    if all.is_zero() {
        return Some(Err("With these rates nobody ever tests positive".into()));
    }
    let v = &tp / &all;
    let neg = (r(1) - &p) * &c;
    let no = &neg + &p * (r(1) - &s);
    let mut a = ans("What a positive test means", format!("the chance of having the condition after a positive test, with prevalence {}, sensitivity {} and specificity {}", pct(&p), pct(&s), pct(&c))).chance(&Num::exact(v));
    a = a.step("Have it and test positive", format!("{} × {} = {}", show(&p), show(&s), show(&tp))).step("Don't have it but test positive", format!("{} × {} = {}", show(&(r(1) - &p)), show(&(r(1) - &c)), show(&fp))).step("Share of positives that are real", format!("{} / {}", show(&tp), show(&all)));
    a = a.note(format!("Out of 10,000 people: about {} real positives and {} false ones", crate::num::fixed(&(&tp * r(10_000)), 0), crate::num::fixed(&(&fp * r(10_000)), 0)));
    if !no.is_zero() {
        a = a.note(format!("After a negative test, the chance of not having it is {}", pct(&(neg / no))));
    }
    if acc.is_some() {
        a = a.note("“Accurate” was read as both the sensitivity and the specificity");
    }
    Some(Ok(a.assume("the tested person is an ordinary member of that population")))
}
fn odds(q: &mut Q) -> Out {
    if !q.has(&["odds"]) || !q.has(&["probability", "percent", "percentage", "chance"]) {
        return None;
    }
    let n = q.nums();
    let [a, b] = n[..] else { return None };
    if b != a + 2 || !matches!(q.raw(a + 1), "to" | ":" | "-" | "/") {
        return None;
    }
    q.claim("converting odds");
    let (x, y) = (q.val(a), q.val(b));
    q.mark(a, 3);
    q.takes(&["in favor", "in favour", "for", "on"]);
    let against = q.takes(&["against"]);
    q.allow(&["odds", "probability", "percent", "percentage", "chance", "as", "convert", "into", "implied"]);
    if x.is_neg() || y.is_neg() || (&x + &y).is_zero() {
        return Some(Err("Odds need two numbers that are not negative and not both 0".into()));
    }
    let (win, lose) = (&x / &(&x + &y), &y / &(&x + &y));
    let (v, w) = if against { (&lose, &win) } else { (&win, &lose) };
    Some(Ok(ans("Odds as a probability", format!("odds of {} to {} {}", show(&x), show(&y), if against { "against" } else { "in favour" })).chance(&Num::exact(v.clone())).step("Share of the total", format!("{} / ({} + {})", show(if against { &y } else { &x }), show(&x), show(&y))).alt(if against { "If the odds are in favour" } else { "If the odds are against, as bookmakers quote them" }, w.to_string())))
}
fn lottery(q: &mut Q) -> Out {
    if !q.has(&["lottery", "lotto", "jackpot"]) {
        return None;
    }
    q.claim("a lottery");
    if let Some(i) = q.find("from 1 to").or_else(|| q.find("between 1 and")) {
        q.mark(i + 1, 2);
    }
    let n = q.nums();
    let v: Vec<i64> = n.iter().filter_map(|&i| int(q, i)).collect();
    let drawn = n.len() == 2 && (n[0]..n[1]).any(|i| matches!(q.raw(i), "from" | "of"));
    q.allow(CHANCE);
    q.allow(&["lottery", "lotto", "jackpot", "winning", "win", "pick", "picking", "numbers", "number", "from", "out", "of", "ticket", "one", "matching", "match", "all", "balls", "/", "a", "draw", "drawn", "choose", "single"]);
    let (Some(a), Some(b), 2) = (v.first(), v.get(1), n.len()) else {
        q.mark(0, q.len());
        return Some(Err("Lottery rules differ and change, so tell me how many numbers are drawn from how many, for example lottery 6 from 49".into()));
    };
    if a > b && drawn {
        q.mark(0, q.len());
        return Some(Err(format!("No more than {b} numbers can be drawn from {b}")));
    }
    n.iter().for_each(|&i| q.mark(i, 1));
    let (k, m) = (*a, *b);
    if k > m {
        return Some(Err(format!("Fewer numbers are drawn than there are, so {k} from {m} is no lottery. Say it as in lottery 6 from 49")));
    }
    if !(1..=1000).contains(&k) || m > 1_000_000 {
        return Some(Err(BUDGET.into()));
    }
    let c = choose(m, k);
    Some(Ok(ans("Lottery", format!("the probability that one ticket matches all {k} numbers drawn from {m}")).chance(&Num::exact(Rat::new(Int::ONE, c.clone()))).step("Possible draws", format!("C({m},{k}) = {}", group(&c.to_string()))).note("Order does not matter, and extra or bonus balls are not included").assume("every combination is equally likely")))
}

// ---------- counting ----------
fn counted(a: LifeAnswer, n: &Int) -> LifeAnswer {
    let mut a = a.rat(&Rat::from(n.clone()));
    if n.bits() > 60 {
        let d = n.to_string().len();
        a = a.note(format!("That is about {}, a number with {d} digits", crate::num::sig(&Rat::from(n.clone()), 4)));
    }
    a
}
const COUNT: &[&str] = &["ways", "way", "number", "different", "possible", "distinct", "there", "are", "combinations", "permutations", "can", "arrangements", "orders", "total", "unique", "possibilities"];
fn letters(q: &mut Q) -> Out {
    // "letters in france" asks how many there are
    if !["arrang", "rearrang", "anagram", "permut", "order", "way", "word"].iter().any(|p| (0..q.len()).any(|k| q.raw(k).to_lowercase().starts_with(p))) {
        return None;
    }
    let i = q.take(&["letters in the word", "letters of the word", "letters in", "letters of", "anagrams of the word", "anagrams of", "anagrams does", "arrangements of the word", "permutations of the word", "rearrange the word", "arrange the word", "anagrams for", "rearrangements of", "the word"])?;
    let mut j = i;
    while j < q.len() && (q.used[j] || matches!(q.raw(j), "the" | "word" | ":")) {
        j += 1;
    }
    let w = q.raw(j).to_string();
    if w.is_empty() || !w.chars().all(|c| c.is_alphabetic()) || w.len() > 60 {
        return None;
    }
    q.mark(j, 1);
    // "how many anagrams does banana have"
    q.claim("arranging the letters of a word");
    q.allow(COUNT);
    q.allow(&["arrange", "arranged", "rearrange", "rearranged", "anagrams", "word", "letters", "be", "have", "arranging", "permute"]);
    let mut c: Vec<(char, i64)> = vec![];
    for ch in w.chars() {
        match c.iter_mut().find(|p| p.0 == ch) { Some(p) => p.1 += 1, None => c.push((ch, 1)) }
    }
    let n = w.chars().count() as i64;
    let v = multinomial(&c.iter().map(|p| p.1).collect::<Vec<_>>());
    let rep: Vec<&(char, i64)> = c.iter().filter(|p| p.1 > 1).collect();
    let mut a = counted(ans("Arranging letters", format!("the number of different arrangements of the {n} letters of {}", w.to_uppercase())), &v);
    a = a.step(if rep.is_empty() { "All letters differ" } else { "Divide by the orders of repeated letters, which look alike" }, format!("{n}!{}", rep.iter().map(|p| format!(" / {}!", p.1)).collect::<String>()));
    for p in rep {
        a = a.note(format!("{} appears {} times", p.0.to_uppercase(), p.1));
    }
    Some(Ok(a.note("Every arrangement is counted, not only real words")))
}
fn passwords(q: &mut Q) -> Out {
    let words = q.takes(&["words"]);
    if words && !q.has(&["letter", "letters"]) {
        return None;
    }
    if !words && !q.has(&["password", "passwords", "pin", "pins", "codes", "code", "plates", "license plates", "plate", "digit numbers", "bit strings", "strings", "passcodes", "passcode", "binary strings"]) {
        return None;
    }
    q.claim("counting codes");
    let distinct = q.takes(&["no repeats", "without repeats", "without repetition", "no repetition", "no repeated", "distinct digits", "distinct letters", "different digits", "different letters", "without repeating", "all different", "no repeating"]);
    let numbers = q.has(&["digit numbers"]);
    let mut parts: Vec<(i64, i64, String)> = vec![];
    for (ws, size, name) in [(&["digits", "digit", "numbers", "number"][..], 10, "digits"), (&["lowercase letters", "letters", "letter", "uppercase letters", "capital letters", "lower case letters"], 26, "letters"), (&["bit", "bits", "binary digits"], 2, "bits"), (&["alphanumeric characters", "letters or digits", "letters and digits"], 36, "letters or digits")] {
        while let Some(k) = plain_count(q, ws) {
            parts.push((k, size, name.to_string()));
        }
    }
    if parts.is_empty() {
        // "8 character password with lowercase letters"
        let k = plain_count(q, &["characters", "character", "chars", "symbols", "long"]).or_else(|| q.after(&["length", "of length"]).and_then(|v| v.to_i64()))?;
        let mut size = 0;
        let mut name = vec![];
        for (ws, s, n) in [(&["lowercase and uppercase letters", "uppercase and lowercase letters", "upper and lowercase letters", "upper and lower case letters", "upper and lowercase"][..], 52, "upper- and lower-case letters"), (&["lowercase letters", "lowercase", "uppercase letters", "letters", "lower case letters"], 26, "letters"), (&["digits", "numbers"], 10, "digits"), (&["binary"], 2, "bits")] {
            if q.takes(ws) {
                size += s;
                name.push(n);
            }
        }
        if q.takes(&["alphanumeric"]) {
            size += 36;
            name.push("letters (one case) and digits");
        }
        if size == 0 {
            return Some(Err("I need to know which characters are allowed, for example lowercase letters and digits".into()));
        }
        parts.push((k, size, name.join(" and ")));
    }
    // "5 letters from 26 letters": one of the numbers is how many there are to choose from
    if let [(a, _, name), (b, _, other)] = &parts[..] {
        let out_of = |m: i64| (0..q.len()).any(|i| matches!(q.raw(i), "from" | "of" | "using") && q.t.get(i + 1).is_some_and(|n| n.num == Some(r(m))));
        if name == other && (out_of(*a) || out_of(*b)) {
            let (k, m) = if out_of(*b) { (*a, *b) } else { (*b, *a) };
            parts = vec![(k, m, format!("{name} out of {m}"))];
        }
    }
    q.allow(COUNT);
    q.allow(&["from", "password", "passwords", "pin", "pins", "codes", "code", "license", "plates", "plate", "followed", "and", "then", "with", "numbers", "strings", "length", "characters", "passcodes", "passcode", "case", "long", "character", "only", "using", "made", "digits", "have", "exist", "be", "made?", "repetition", "allowed", "car"]);
    let n: i64 = parts.iter().map(|p| p.0).sum();
    if !(1..=2000).contains(&n) {
        return Some(Err("I need a length from 1 to 2000".into()));
    }
    let read = join(&parts.iter().map(|p| format!("{} {}", p.0, p.2)).collect::<Vec<_>>());
    let count_ = |distinct: bool| parts.iter().fold(Int::ONE, |a, p| a * if distinct { permutations(p.1, p.0) } else { Int::from(p.1).pow(p.0 as u64) });
    let mut v = count_(distinct);
    if numbers && parts.len() == 1 && parts[0].1 == 10 {
        // A 4-digit number does not start with 0
        v = if distinct { Int::from(9i64) * permutations(9, n - 1) } else { Int::from(9i64) * Int::from(10i64).pow(n as u64 - 1) };
        return Some(Ok(counted(ans("Counting numbers", format!("the whole numbers with {n} digits{}", if distinct { ", all different" } else { "" })), &v).step("The first digit cannot be 0", format!("9 choices, then {}", if distinct { "one fewer each time from 9" } else { "10 for each other digit" })).alt("If leading zeros are allowed, as in a PIN", group(&count_(distinct).to_string()))));
    }
    let a = counted(ans("Counting codes", format!("codes made of {read}{}", if distinct { ", none repeated" } else { "" })), &v).step("Multiply the choices for each place", parts.iter().map(|p| if distinct { format!("{} × {} × ... ({} factors)", p.1, p.1 - 1, p.0) } else { format!("{}^{}", p.1, p.0) }).collect::<Vec<_>>().join(" × "));
    let a = if words { a.note("Any run of letters counts, not only real words") } else { a };
    Some(Ok(if distinct { a } else { a.note("Characters may repeat, and order matters").alt("Without repeats", group(&count_(true).to_string())) }))
}
fn handshakes(q: &mut Q) -> Out {
    let games = q.has(&["round robin", "matches", "games"]);
    if q.has(&["handshakes"]) {
        q.takes(&["shake hands", "shakes hands"]);
    }
    if !(q.takes(&["handshakes", "handshake", "shake hands", "shakes hands"]) || games && q.has(&["round robin", "everyone plays", "each other once", "every team plays"])) {
        return None;
    }
    q.claim("counting pairs");
    let n = plain_count(q, &["people", "persons", "guests", "teams", "players", "friends", "men", "women"]).or_else(|| q.number().and_then(|v| v.to_i64()))?;
    q.allow(COUNT);
    q.allow(&["each", "other", "everyone", "every", "people", "once", "among", "between", "party", "all", "if", "with", "shakes", "hands", "shake", "round", "robin", "matches", "games", "plays", "play", "team", "tournament", "person", "one", "and", "another", "exactly", "group", "take", "place", "happen", "league"]);
    let v = choose(n, 2);
    Some(Ok(counted(ans("Counting pairs", format!("pairs that can be formed from {n}")), &v).step("Each of n meets n - 1 others, and every pair is counted twice", format!("{n} × {} / 2", (n - 1).max(0)))))
}
fn seats(q: &mut Q) -> Out {
    let ring = q.takes(&["round table", "circular table", "around a table", "in a circle", "circle", "circular", "circular arrangement", "round a table"]);
    if !ring {
        return None;
    }
    let n = plain_count(q, &["people", "persons", "guests", "friends", "children", "students", "men", "women", "knights"])?;
    q.claim("seating people in a circle");
    q.allow(COUNT);
    q.allow(&["seat", "seating", "seated", "sit", "arrange", "arranged", "around", "table", "be", "arrangements", "people", "round"]);
    if !(1..=2000).contains(&n) {
        return Some(Err("I need from 1 to 2000 people".into()));
    }
    let v = Int::factorial(n as u64 - 1);
    Some(Ok(counted(ans("Circular seating", format!("ways to seat {n} people in a circle, where turning the whole circle changes nothing")), &v).step("Fix one person, then order the rest", format!("({n} - 1)! = {}!", n - 1)).alt("If the seats are numbered, so that turning matters", group(&Int::factorial(n as u64).to_string())).alt("If mirror images also count as the same", if n > 2 { group(&(v / Int::from(2)).to_string()) } else { "1".into() })))
}
/// Stars and bars: identical things among people.
fn share(q: &mut Q) -> Out {
    let same = q.takes(&["identical", "indistinguishable"]);
    if !same || !q.has(&["distribute", "give", "divide", "share", "put", "place", "among", "into", "between", "distributed", "divided"]) {
        return None;
    }
    let n = q.nums();
    let [a, b] = n[..] else { return None };
    let (x, k) = (int(q, a)?, int(q, b)?);
    q.mark(a, 1);
    q.mark(b, 1);
    // The things and the receivers are named by one word each
    q.noun(a);
    q.noun(b);
    q.claim("sharing identical things");
    let min = q.takes(&["each gets at least one", "at least one each", "none empty", "no empty", "each child gets at least one", "nonempty", "each person gets at least one"]);
    q.allow(COUNT);
    q.allow(&["distribute", "give", "divide", "share", "put", "place", "among", "into", "between", "distributed", "divided", "boxes", "be", "distinct", "people", "children", "bins", "candies", "balls"]);
    if k < 1 || x > 100_000 || k > 100_000 {
        return Some(Err(BUDGET.into()));
    }
    let f = |min: bool| if min { choose(x - 1, k - 1) } else { choose(x + k - 1, k - 1) };
    let v = f(min);
    if v.bits() > 200_000 {
        return Some(Err(BUDGET.into()));
    }
    let a = counted(ans("Sharing identical things", format!("ways to share {x} identical things among {k}{}", if min { ", each getting at least one" } else { "" })), &v);
    Some(Ok(a.step("Place dividers between the things", if min { format!("C({x} - 1, {k} - 1)") } else { format!("C({x} + {k} - 1, {k} - 1)") }).alt(if min { "If some may get nothing" } else { "If each must get at least one" }, group(&f(!min).to_string()))))
}
/// "derangements of 5", "5 people, nobody gets their own hat"
fn derange(q: &mut Q) -> Out {
    if !q.takes(&["derangements of", "derangements", "derangement of"]) {
        return None;
    }
    let i = *q.nums().first()?;
    let n = int(q, i)?;
    q.claim("counting derangements");
    q.noun(i);
    q.mark(i, 1);
    q.allow(COUNT);
    if n > 2000 {
        return Some(Err(BUDGET.into()));
    }
    let v = derangements(n);
    Some(Ok(counted(ans("Derangements", format!("orders of {n} things in which nothing stays in its own place")), &v)
        .step("Add one thing at a time", "D(n) = n × D(n - 1) + 1 when n is even, and n × D(n - 1) - 1 when n is odd, starting from D(0) = 1")
        .note(format!("As a share of all {n}! orders that is about {}", crate::num::sig(&Rat::new(v, Int::factorial(n as u64)), 6)))))
}
fn arrange(q: &mut Q) -> Out {
    if !(q.has(&["chairs", "seats", "arrange", "arranged", "order", "ordered", "line up", "lined up", "arrangements", "queue", "permute", "arranging", "sit in a row", "ranked"]) && q.has(&["ways", "how many", "number of", "orders", "arrangements"])) || q.has(&["probability", "word", "letters"]) {
        return None;
    }
    let n = q.nums();
    if n.is_empty() || n.len() > 2 {
        return None;
    }
    q.claim("counting arrangements");
    let v: Vec<i64> = n.iter().filter_map(|&i| int(q, i)).collect();
    if v.len() != n.len() {
        return None;
    }
    for &i in &n {
        q.mark(i, 1);
        // The things arranged: one word after the number
        q.noun(i + matches!(q.raw(i + 1), "different" | "distinct") as usize);
        q.allow(&["different", "distinct"]);
    }
    q.allow(COUNT);
    q.allow(&["chairs", "seats", "seated", "fill", "arrange", "arranged", "order", "ordered", "line", "up", "lined", "arranging", "queue", "permute", "row", "shelf", "be", "people", "books", "objects", "things", "sit", "ranked", "taken", "at", "time", "a", "out", "selected", "chosen", "from"]);
    let (k, m) = if v.len() == 2 { (v[0].min(v[1]), v[0].max(v[1])) } else { (v[0], v[0]) };
    if m > 5000 {
        return Some(Err(BUDGET.into()));
    }
    let x = permutations(m, k);
    let a = if k == m && v.len() == 1 { counted(ans("Arrangements", format!("orders for {m} different things")), &x).step("Choices for each place in turn", format!("{m}! = {m} × {} × ... × 1", (m - 1).max(1))) } else { counted(ans("Arrangements", format!("ordered selections of {k} from {m} different things")), &x).step("Choices for each place in turn", format!("{m}! / {}!", m - k)).alt("If order does not matter", group(&choose(m, k).to_string())) };
    Some(Ok(a.assume("the things can be told apart")))
}
/// "a president, a vice president and a secretary from 10 people"
fn roles(q: &mut Q) -> Out {
    let mut k = 0;
    for w in ["vice president", "president", "secretary", "treasurer", "chairman", "chairperson", "chair", "captain", "co captain", "vice captain", "goalkeeper"] {
        k += q.takes(&[w]) as i64;
    }
    if k < 2 || asks_chance(q) {
        return None;
    }
    let m = q.number()?.to_i64().filter(|m| (0..=1_000_000).contains(m))?;
    q.claim("filling different posts");
    q.allow(COUNT);
    q.allow(&[",", "and", "choose", "elect", "select", "pick", "choosing", "chosen", "elected", "selected", "people", "members", "club", "group", "class", "students", "candidates", "person", "committee", "officers", "team", "be"]);
    Some(Ok(counted(ans("Filling posts", format!("ways to give {k} different posts to {k} of {m} people")), &permutations(m, k)).step("Choices for each post in turn", format!("{m} × {} × ... ({k} factors)", m - 1)).assume("nobody holds two posts")))
}
/// So many from two groups, with a condition on one of them.
fn with_some(q: &mut Q, size: usize, groups: [usize; 2], few: usize) -> Out {
    let single = |w: &str| match w { "men" => "man".into(), "women" => "woman".into(), w => w.trim_end_matches('s').to_string() };
    let word = |q: &Q, i: usize| q.raw(i + 1).to_string();
    let [g, h] = groups;
    if few <= size || few < h || !(size..g).any(|i| q.raw(i) == "from") {
        return None;
    }
    let who = single(&word(q, few));
    let (this, other) = if who == single(&word(q, g)) { (g, h) } else if who == single(&word(q, h)) { (h, g) } else { return None };
    let (n, good, rest, k) = (int(q, size)?, int(q, this)?, int(q, other)?, int(q, few).unwrap_or(1));
    let (lo, hi, how) = if few > 1 && q.at(few - 2, "at least") > 0 { (k, n, "at least ") } else if few > 1 && q.at(few - 2, "at most") > 0 { (0, k, "at most ") } else { (k, k, "exactly ") };
    let (one, two) = (word(q, this), word(q, other));
    q.claim("choosing from two groups");
    q.mark(0, q.len());
    if [n, good, rest].iter().any(|v| *v > 2000) {
        return Some(Err(BUDGET.into()));
    }
    let ways = |j: i64| choose(good, j) * choose(rest, n - j);
    let all: Vec<i64> = (lo.max(0)..=hi.min(n).min(good)).filter(|j| n - j <= rest).collect();
    let v = all.iter().fold(Int::ZERO, |s, j| s + ways(*j));
    let parts = all.iter().take(12).map(|j| format!("C({good},{j})·C({rest},{})", n - j)).collect::<Vec<_>>().join(" + ");
    Some(Ok(counted(ans("Counting selections", format!("ways to choose {n} from {good} {one} and {rest} {two}, with {how}{k} {who}")), &v)
        .step("Add up the ways for every number that is allowed", if parts.is_empty() { "there is none".into() } else { parts })))
}
/// "3 men and 2 women from 7 men and 5 women": choose each kind by itself.
fn committee(q: &mut Q) -> Out {
    // "a committee of 3 from 5 men and 4 women with at least one woman"
    if !asks_chance(q) && q.has(&["ways", "how many", "committee", "committees", "team", "teams"]) {
        let mut n = q.nums();
        n.extend((n.len() == 3).then(|| (0..q.len()).find(|&i| q.raw(i) == "one")).flatten());
        if let Some(r) = if let [size, a, b, few] = n[..] { with_some(q, size, [a, b], few) } else { None } {
            return Some(r);
        }
    }
    if !q.has(&["ways", "how many"]) || asks_chance(q) || !q.has(&["choose", "chosen", "select", "selected", "pick", "picked", "form", "formed", "from", "committee", "team", "committees", "teams"]) {
        return None;
    }
    let n = q.nums();
    let [a, b, x, y] = n[..] else { return None };
    let (one, two) = (q.raw(a + 1).to_string(), q.raw(b + 1).to_string());
    if one == two || q.raw(x + 1) != one || q.raw(y + 1) != two || !(b..x).any(|i| matches!(q.raw(i), "from" | "of" | "out")) {
        return None;
    }
    q.claim("choosing from two groups");
    let v = [int(q, a)?, int(q, b)?, int(q, x)?, int(q, y)?];
    n.iter().for_each(|&i| q.noun(i));
    n.iter().for_each(|&i| q.mark(i, 1));
    q.allow(COUNT);
    q.allow(&["committee", "committees", "team", "teams", "group", "choose", "chosen", "select", "selected", "pick", "picked", "form", "formed", "from", "out", "be", "and", "consisting", "of"]);
    if v.iter().any(|v| *v > 20_000) {
        return Some(Err(BUDGET.into()));
    }
    let (c, d) = (choose(v[2], v[0]), choose(v[3], v[1]));
    Some(Ok(counted(ans("Counting selections", format!("ways to choose {} {one} from {} and {} {two} from {}", v[0], v[2], v[1], v[3])), &(&c * &d))
        .step("Choose each group by itself", format!("C({},{}) = {c} and C({},{}) = {d}", v[2], v[0], v[3], v[1])).step("Multiply, because the choices don't affect each other", format!("{c} × {d}"))))
}
fn pick(q: &mut Q) -> Out {
    // "5 cards from a deck", "5 card hands"
    if q.has(&["how many", "number of", "ways"]) && !asks_chance(q) && q.has(&["deck", "card hands", "cards"]) && q.nums().len() == 1 {
        let k = plain_count(q, &["card hands", "cards", "card poker hands", "different card hands"])?;
        q.allow(COUNT);
        q.allow(&["deck", "hands", "hand", "poker", "pick", "choose", "draw", "deal", "dealt", "select", "standard", "from", "different", "be", "cards", "drawn", "chosen"]);
        q.claim("counting hands of cards");
        return Some(Ok(counted(ans("Counting hands of cards", format!("hands of {k} cards from a deck of 52")), &choose(52, k)).step("Order does not matter", format!("C(52,{k})")).alt("If the order of the cards matters", group(&if k <= 52 { permutations(52, k) } else { Int::ZERO }.to_string()))));
    }
    let n = q.nums();
    let [a, b] = n[..] else { return None };
    let (x, y) = (int(q, a)?, int(q, b)?);
    let tight = |q: &Q, w: &str| (a + 1..b).any(|i| q.raw(i) == w);
    let order;
    let (m, k);
    if tight(q, "choose") || tight(q, "ncr") || (tight(q, "c") && q.t[a + 1].tight) || tight(q, "nc") {
        (m, k, order) = (x, y, false);
        q.takes(&["choose", "ncr", "c", "nc"]);
    } else if tight(q, "permute") || tight(q, "npr") || (tight(q, "p") && q.t[a + 1].tight) || tight(q, "pick") {
        (m, k, order) = (x, y, true);
        q.takes(&["permute", "npr", "p", "pick"]);
    } else if q.has(&["ways", "combinations", "combination", "permutations", "permutation", "committees", "committee", "teams", "groups", "selections", "subsets", "how many"]) && q.has(&["choose", "pick", "select", "combinations", "combination", "permutations", "permutation", "committee", "committees", "choosing", "picking", "selecting", "form", "subsets", "chosen", "selected", "elect"]) {
        order = q.has(&["permutations", "permutation", "in order", "order matters", "president", "ordered"]);
        (m, k) = (x.max(y), x.min(y));
        // The things chosen: one word after each number
        for i in [a, b] {
            q.noun(i);
        }
        q.allow(COUNT);
        q.allow(&["choose", "pick", "select", "combination", "permutation", "committee", "committees", "choosing", "picking", "selecting", "form", "formed", "subsets", "from", "out", "group", "groups", "team", "teams", "people", "selections", "taken", "at", "time", "a", "chosen", "selected", "be", "order", "matters", "members", "size", "objects", "things", "items", "set", "elements", "order", "class", "ordered"]);
    } else {
        return None;
    }
    q.claim("counting selections");
    q.mark(a, 1);
    q.mark(b, 1);
    q.allow(&["(", ")"]);
    if m > 1_000_000 || k.min(m - k) > 5_000 || order && k > 5000 {
        return Some(Err(BUDGET.into()));
    }
    let (c, p) = (choose(m, k), if k <= 5000 { permutations(m, k) } else { Int::ZERO });
    let a = if order { counted(ans("Permutations", format!("ordered selections of {k} from {m}")), &p).step("Choices for each place in turn", format!("{m}! / ({m} - {k})!")).alt("If order does not matter", group(&c.to_string())) } else {
        let a = counted(ans("Combinations", format!("selections of {k} from {m}, order ignored")), &c).step("Ordered selections divided by the orders of each group", format!("{m}! / ({k}! × ({m} - {k})!)"));
        if k <= 60 && k > 1 { a.alt("If order matters", group(&p.to_string())) } else { a }
    };
    Some(Ok(if k > m { a.note("There are not enough things to choose from, so the count is 0") } else { a }))
}
