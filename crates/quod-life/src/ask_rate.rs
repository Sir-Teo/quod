//! Percentages, ratios, unit prices, speed and work.
use crate::num::{count, eq, fixed, fr, group, money, near, pct, plural, r, show};
use crate::text::{duration, Clock, Q};
use crate::{Intent, LifeAnswer, Out, Value};
use quod_num::Rat;

pub(crate) const INTENTS: &[Intent] = &[chain, fuel, two_movers, average_speed, motion, pace, together, tip, off, tax, margin, change, percent_of, as_percent, ratio, bill, same_rate];

fn ans(title: &str, read: impl Into<String>) -> LifeAnswer {
    LifeAnswer::new(title, read)
}
/// A number, with its currency when it has one.
fn say(x: &Rat, cur: Option<char>) -> String {
    match cur {
        Some(_) => money(x, cur),
        None => group(&show(x)),
    }
}
fn give(a: LifeAnswer, x: &Rat, cur: Option<char>) -> LifeAnswer {
    if cur.is_some() { a.cash(x, cur) } else { a.rat(x) }
}
fn percent_answer(a: LifeAnswer, x: &Rat) -> LifeAnswer {
    let mut a = a.rat(x);
    let v = x * r(100);
    a.result = match crate::num::terminating(&v, 6) {
        Some(t) => format!("{}%", group(&t)),
        None => format!("{}%", crate::num::sig(&v, 8)),
    };
    if !v.is_int() && crate::num::terminating(&v, 6).is_none() {
        a.notes.push(format!("Exactly {v} percent"));
    }
    a
}

// ---------- percentages ----------
const THING: &[&str] = &["number", "price", "cost", "item", "bill", "meal", "dinner", "check", "restaurant", "total", "value", "amount", "answer", "result", "salary", "shirt", "jacket", "shoes", "product", "purchase", "order", "original", "sale", "pay", "costs", "priced", "ticket", "each", "someone", "exam", "test", "people", "students"];

fn percent_of(q: &mut Q) -> Out {
    let n = q.nums();
    let cur = q.cur;
    if n.len() < 2 {
        // "15% of what is 12" has two numbers as well
        return None;
    }
    let of = |q: &Q, i: usize| q.at(i, "of") + q.at(i, "of the") + q.at(i, "of a") > 0;
    let whatpct = q.has(&["what percent", "what percentage", "what %", "which percent", "percentage", "percent", "as a percent", "as a percentage", "%"]) && !n.iter().any(|&i| q.t[i].pct);
    if whatpct && n.len() == 2 {
        let (a, b) = (n[0], n[1]);
        // "what percent of 80 is 20" puts the whole first
        let lead = q.at(a.saturating_sub(1), "of") > 0 && (q.raw(a + 1) == "is" || q.raw(a + 1) == "are") && !q.has(&["out of"]);
        let good = lead || q.has(&["out of"]) || (a + 1..b).any(|i| q.raw(i) == "of");
        if !good || q.has(&["from", "change", "increase", "decrease", "difference", "error", "tip", "tax"]) {
            return None;
        }
        q.claim("what percentage one number is of another");
        q.mark(a, 1);
        q.mark(b, 1);
        q.allow(&["percent", "percentage", "%", "out", "score", "scored", "marks", "correct", "right", "points", "questions", "grade", "express", "convert", "and"]);
        q.allow(THING);
        let (whole, part) = if lead { (q.val(a), q.val(b)) } else { (q.val(b), q.val(a)) };
        if whole.is_zero() {
            return Some(Err("Nothing can be a percentage of 0".into()));
        }
        let x = &part / &whole;
        return Some(Ok(percent_answer(ans("Percentage", format!("{} as a percentage of {}", say(&part, cur), say(&whole, cur))), &x).step("Divide the part by the whole", format!("{} / {} {}", show(&part), show(&whole), eq(&x))).step("Multiply by 100", pct(&x))));
    }
    // 12 is 15% of what
    if let Some(&p) = n.iter().find(|&&i| q.t[i].pct) {
        if n.len() == 2 && of(q, p + 1) && q.has(&["of what", "of which", "of what number"]) {
            let o = n.iter().copied().find(|&i| i != p)?;
            q.claim("finding the whole from a percentage");
            q.mark(p, 1);
            q.mark(o, 1);
            q.allow(THING);
            let (f, v) = (q.frac(p), q.val(o));
            if f.is_zero() {
                return Some(Err("0% of every number is 0, so this has no single answer".into()));
            }
            let x = &v / &f;
            return Some(Ok(give(ans("Finding the whole", format!("the number of which {} is {}", pct(&f), say(&v, cur))), &x, cur).step("Divide by the percentage as a decimal", format!("{} / {} {}", show(&v), show(&f), eq(&x))).step("Check", format!("{} of {} = {}", pct(&f), near(&x), say(&v, cur)))));
        }
        // 10% of 20% of 50
        let mut chain = vec![p];
        while of(q, chain[chain.len() - 1] + 1) {
            let k = chain[chain.len() - 1] + 2;
            let k = if q.is_num(k) { k } else { k + 1 };
            if !q.is_num(k) {
                break;
            }
            chain.push(k);
            if !q.t[k].pct {
                break;
            }
        }
        if chain.len() < 2 || chain.len() != n.len() || q.t[chain[chain.len() - 1]].pct && chain.len() > 2 {
            return None;
        }
        q.claim("a percentage of a number");
        let v: Vec<Rat> = chain.iter().map(|&i| q.frac(i)).collect();
        let read = chain.iter().map(|&i| if q.t[i].pct { pct(&q.frac(i)) } else { say(&q.val(i), cur) }).collect::<Vec<_>>().join(" of ");
        chain.iter().for_each(|&i| q.mark(i, 1));
        q.allow(THING);
        let x = v.iter().fold(r(1), |a, b| a * b);
        let last = &v[v.len() - 1];
        let mut a = give(ans("Percentage of a number", read), &x, cur).step("Write each percentage as a decimal and multiply", format!("{} {}", v.iter().map(show).collect::<Vec<_>>().join(" × "), eq(&x)));
        if v.len() == 2 {
            a = a.note(format!("{} with it added is {}; with it taken off, {}", say(last, cur), say(&(last + &x), cur), say(&(last - &x), cur)));
        }
        return Some(Ok(a));
    }
    None
}
/// Who asks so wants what is added or taken off, and not what is there after it
const CHANGE: &[&str] = &[
    "how much is the discount", "how much was the discount", "what is the discount", "what was the discount", "whats the discount",
    "how much is the reduction", "how much was the reduction", "what is the reduction", "what was the reduction", "whats the reduction",
    "how much is the increase", "how much was the increase", "what is the increase", "what was the increase", "whats the increase",
    "how much is the decrease", "how much was the decrease", "what is the decrease", "what was the decrease", "whats the decrease",
    "how much is the raise", "how much was the raise", "what is the raise", "what was the raise", "whats the raise",
    "how much is the rise", "how much was the rise", "what is the rise", "what was the rise", "whats the rise",
    "how much is the drop", "how much was the drop", "what is the drop", "what was the drop", "whats the drop",
    "how much do i save", "how much will i save", "how much did i save", "how much do you save", "how much do we save",
    "how much is saved",
];
/// 200 increased by 10% then decreased by 10%
fn chain(q: &mut Q) -> Out {
    let n = q.nums();
    let base = n.iter().copied().filter(|&i| !q.t[i].pct).collect::<Vec<_>>();
    if n.len() < 3 || base.len() != 1 || q.has(&["tax", "off", "discount", "tip", "interest", "chance", "probability", "loan", "mortgage"]) {
        return None;
    }
    let part = q.takes(CHANGE);
    let way = |w: &str| match w {
        "increase" | "increased" | "up" | "raised" | "rises" | "rose" | "rise" | "raise" | "grows" | "grew" | "growth" | "plus" | "+" | "increases" | "gains" | "gain" => Some(true),
        "decrease" | "decreased" | "down" | "reduced" | "reduction" | "falls" | "fell" | "fall" | "drops" | "dropped" | "drop" | "minus" | "-" | "decreases" | "loses" | "loss" => Some(false),
        _ => None,
    };
    // "up 20%, then down 20%" has the word in front, "a 20% increase and then a 20% decrease" has it behind
    let first = (0..q.len()).find(|&i| q.is_num(i) && q.t[i].pct)?;
    let behind = !(0..first).any(|i| way(q.raw(i)).is_some());
    let mut last = None;
    let mut moves: Vec<(bool, Rat)> = vec![];
    for i in 0..q.len() {
        if q.is_num(i) && q.t[i].pct {
            let up = if behind { way(q.raw(i + 1)) } else { last };
            moves.push((up?, q.frac(i)));
        } else if let Some(up) = way(q.raw(i)) {
            last = Some(up);
        } else {
            continue;
        }
        q.mark(i, 1);
    }
    let cur = q.cur;
    let v = q.val(base[0]);
    q.mark(base[0], 1);
    q.claim("a chain of percentage changes");
    q.allow(&["then", "and", "again", "first", "after", "price", "stock", "value", "followed", "goes", "go", "another", "result"]);
    let k = moves.iter().fold(r(1), |k, (up, p)| k * if *up { r(1) + p } else { r(1) - p });
    // "grew 5% and then 10% to 2100": that is the end, and the beginning is asked for
    let end = base[0] > first && q.raw(base[0] - 1) == "to";
    if end && (k.is_zero() || part) { return None }
    let (v, x) = if end { (&v / &k, v) } else { (v.clone(), &v * &k) };
    if part && moves.iter().any(|m| m.0 != moves[0].0) { return None }
    let said = moves.iter().map(|(up, p)| format!("{} {}", if *up { "up" } else { "down" }, pct(p))).collect::<Vec<_>>().join(", then ");
    let whole = |x: &Rat| ans(if part { "The change" } else { "Percentage changes in a row" }, format!("{}{} {said}", if part { "what changes in " } else { "" }, say(x, cur)));
    let mut a = if end { give(ans("Before the changes", format!("what becomes {} when it goes {said}", say(&x, cur))), &v, cur) } else { give(whole(&v), &if part { (&x - &v).abs() } else { x.clone() }, cur) };
    let mut t = v.clone();
    for (up, p) in &moves {
        let f = if *up { r(1) + p } else { r(1) - p };
        a = a.step(format!("{} {}", if *up { "Up" } else { "Down" }, pct(p)), format!("{} × {} {}", show(&t), show(&f), eq(&(&t * &f))));
        t = &t * &f;
    }
    if part { a = a.step("From the first to the last", format!("{} - {} {}", show(if x > v { &x } else { &v }), show(if x > v { &v } else { &x }), eq(&(&x - &v).abs()))); }
    Some(Ok(a.note(format!("Altogether that is a change of {}, because each percentage is of the new amount", signed_pct(&(k - r(1)))))))
}
fn change(q: &mut Q) -> Out {
    let n = q.nums();
    let cur = q.cur;
    let pcts = n.iter().filter(|&&i| q.t[i].pct).count();
    const UP: &[&str] = &["increase", "increased", "raise", "raised", "more than", "add", "plus", "+", "up", "grow", "grown", "grew", "increases", "raising", "increasing", "higher than", "greater than", "added to", "rise", "rises", "rose"];
    const DOWN: &[&str] = &["decrease", "decreased", "reduce", "reduced", "less than", "subtract", "minus", "-", "down", "fall", "fell", "fallen", "drop", "dropped", "drops", "decreases", "reducing", "decreasing", "lower than", "shrink", "cut", "loses", "lost"];
    if n.len() == 2 && pcts == 0 {
        let (a, b) = (q.val(n[0]), q.val(n[1]));
        let ask = q.has(&["percent", "percentage", "%", "pct"]);
        if ask && q.takes(&["difference"]) {
            q.mark(n[0], 1);
            q.mark(n[1], 1);
            q.claim("a percentage difference");
            q.allow(&["percent", "percentage", "%", "between", "and"]);
            let m = (&a + &b) / r(2);
            if m.is_zero() {
                return Some(Err("The average of the two numbers is 0, so a percentage difference has no meaning".into()));
            }
            let x = (&a - &b).abs() / m.abs();
            let mut y = percent_answer(ans("Percentage difference", format!("the difference between {} and {}, compared with their average", show(&a), show(&b))), &x).step("Difference divided by the average", format!("{} / {} {}", show(&(&a - &b).abs()), show(&m), eq(&x)));
            if !a.is_zero() {
                y = y.alt(format!("Change from {} to {}", show(&a), show(&b)), signed_pct(&((&b - &a) / a.abs())));
            }
            if !b.is_zero() {
                y = y.alt(format!("Change from {} to {}", show(&b), show(&a)), signed_pct(&((&a - &b) / b.abs())));
            }
            return Some(Ok(y));
        }
        // "what percent more is 120 than 100", "80 is what percent less than 100"
        let (more, less) = (q.has(&["more", "greater", "higher", "larger", "bigger"]), q.has(&["less", "smaller", "lower", "fewer"]));
        if ask && more != less && q.raw(n[1] - 1) == "than" {
            q.mark(n[0], 1);
            q.mark(n[1], 1);
            q.claim("a percentage comparison");
            q.allow(&["percent", "percentage", "%", "than", "more", "greater", "higher", "larger", "bigger", "less", "smaller", "lower", "fewer"]);
            if b.is_zero() {
                return Some(Err("Nothing can be compared with 0 as a percentage".into()));
            }
            let x = (&a - &b) / b.abs();
            let y = percent_answer(ans("Percentage comparison", format!("how much {} {} is than {}", if more { "more" } else { "less" }, say(&a, cur), say(&b, cur))), &x.abs());
            let word = if x.is_neg() { "less" } else { "more" };
            let y = y.step("Difference divided by the number after “than”", format!("({} - {}) / {} {}", show(&a), show(&b), show(&b.abs()), eq(&x)));
            let said = format!("{} {word}", y.result);
            let y = y.words(said);
            return Some(Ok(if x.is_neg() == less || x.is_zero() { y } else { y.note(format!("{} is {word} than {}, not {}", say(&a, cur), say(&b, cur), if more { "more" } else { "less" })) }));
        }
        let joined = (n[0]..n[1]).any(|i| q.raw(i) == "to" || q.raw(i) == "->");
        if ask && joined && (q.has(&["change", "increase", "decrease", "growth", "from", "rise", "drop", "grow", "difference", "gain", "loss", "reduction", "fall", "raise", "went", "increased", "decreased", "dropped", "fell", "rose", "grew"])) {
            q.mark(n[0], 1);
            q.mark(n[1], 1);
            q.claim("a percentage change");
            q.allow(&["percent", "percentage", "%", "change", "increase", "decrease", "growth", "rise", "drop", "grow", "went", "gain", "loss", "reduction", "fall", "goes", "price", "and", "go", "up", "down", "raise", "salary", "rent", "stock", "value", "population", "wage", "pay", "score", "weight", "sales", "cost", "went from", "increased", "decreased", "dropped", "fell", "rose", "grew", "changed", "much"]);
            if a.is_zero() {
                return Some(Err("A percentage change from 0 has no meaning, because it compares with the starting value".into()));
            }
            let x = (&b - &a) / a.abs();
            let mut y = percent_answer(ans("Percentage change", format!("the change from {} to {}", say(&a, cur), say(&b, cur))), &x);
            y.result = signed_pct(&x);
            y = y.step("Change", format!("{} - {} = {}", show(&b), show(&a), show(&(&b - &a)))).step("Divide by the starting value", format!("{} / {} {}", show(&(&b - &a)), show(&a.abs()), eq(&x)));
            if !b.is_zero() && a != b {
                y = y.note(format!("Going back from {} to {} is a change of {}", say(&b, cur), say(&a, cur), signed_pct(&((&a - &b) / b.abs()))));
            }
            return Some(Ok(y));
        }
        return None;
    }
    if n.len() != 2 || pcts != 1 {
        return None;
    }
    let (p, v) = if q.t[n[0]].pct { (n[0], n[1]) } else { (n[1], n[0]) };
    // "15% of 80 more" and the like are not this pattern
    if q.has(&["tax", "tip", "vat", "gst", "discount", "years", "year", "month", "months", "interest", "inflation", "confidence", "of what"]) {
        return None;
    }
    // "50 is 10% more than what", "what increased by 10% is 50"
    let asked = |q: &Q| q.find("what").or_else(|| q.find("which number"));
    let back = v < p && (0..q.len()).any(|i| i > p && q.raw(i) == "than" && matches!(q.raw(i + 1), "what" | "which"))
        || p < v && v > 0 && matches!(q.raw(v - 1), "is" | "=" | "gives" | "makes" | "equals") && (asked(q).is_some_and(|i| i < p) || p > 0 && q.raw(p - 1) == "by" && q.has(&["a number", "the number", "price", "it", "when"]));
    // "Up 25% to 100": 100 is what came out. "Add 25% to 100" is another thing
    let back = back || p < v && v > 0 && q.raw(v - 1) == "to" && (0..p).any(|i| matches!(q.raw(i), "up" | "down" | "rises" | "rose" | "rise" | "risen" | "increases" | "increased" | "grew" | "grown" | "grow" | "falls" | "fell" | "fall" | "fallen" | "drops" | "dropped" | "drop" | "decreases" | "decreased" | "reduced" | "cut" | "raised")) && !(0..v).any(|i| matches!(q.raw(i), "add" | "added"));
    let part = q.takes(CHANGE);
    let (up, down) = if part { (q.has(UP), q.has(DOWN)) } else { (q.takes(UP), q.takes(DOWN)) };
    if up == down {
        return None;
    }
    if part { q.takes(UP); q.takes(DOWN); if back { return None } }
    if back { q.allow(&["to", "was", "it", "before", "were"]) }
    q.claim("changing a number by a percentage");
    q.mark(p, 1);
    q.mark(v, 1);
    q.takes(&["percent"]);
    q.allow(&["and", "new", "than", "after", "goes", "increase", "if"]);
    q.allow(THING);
    let (f, v) = (q.frac(p), q.val(v));
    let k = if up { r(1) + &f } else { r(1) - &f };
    if back {
        q.allow(&["what", "which", "number", "gives", "makes", "equals", "="]);
        if k.is_zero() {
            return Some(Err("Taking 100% away always leaves 0, so the starting number can't be found".into()));
        }
        let x = &v / &k;
        return Some(Ok(give(ans("Before a percentage change", format!("the number that becomes {} when {} by {}", say(&v, cur), if up { "increased" } else { "decreased" }, pct(&f))), &x, cur)
            .step("The change multiplies by", show(&k)).step("So divide by it", format!("{} / {} {}", show(&v), show(&k), eq(&x)))));
    }
    let x = &v * &k;
    // "By how much", "how much is the increase": what is added or taken off, and not what comes out
    if part {
        let d = &v * &f;
        return Some(Ok(give(ans(if up { "The increase" } else { "The decrease" }, format!("{} of {}", pct(&f), say(&v, cur))), &d, cur).step("The change", format!("{} × {} {}", show(&v), show(&f), eq(&d))).note(format!("It is {} after it", say(&x, cur)))));
    }
    Some(Ok(give(ans(if up { "Percentage increase" } else { "Percentage decrease" }, format!("{} {} by {}", say(&v, cur), if up { "increased" } else { "decreased" }, pct(&f))), &x, cur)
        .step(if up { "Keep 100% and add the rest" } else { "Take the percentage off 100%" }, format!("multiply by {}", show(&k))).step("Multiply", format!("{} × {} {}", show(&v), show(&k), eq(&x)))))
}
fn signed_pct(x: &Rat) -> String {
    let p = pct(&x.abs());
    if x.is_zero() { "no change".into() } else if x.is_neg() { format!("-{p} (a decrease)") } else { format!("+{p} (an increase)") }
}
fn as_percent(q: &mut Q) -> Out {
    if q.nums().len() != 1 {
        return None;
    }
    let i = q.nums()[0];
    let f = q.frac(i);
    let to = q.takes(&["as a percent", "as a percentage", "as percent", "as percentage", "to a percent", "to a percentage", "to percent", "to percentage", "into a percent", "into a percentage", "in percent", "in percentage", "as a %", "as %", "to %"]);
    let from = q.t[i].pct && q.takes(&["as a fraction", "as fraction", "to a fraction", "to fraction", "as a decimal", "as decimal", "to a decimal", "to decimal", "into a fraction", "into a decimal"]);
    if !(to || from) {
        return None;
    }
    q.claim("rewriting a percentage");
    q.mark(i, 1);
    q.allow(&["convert", "write", "express", "change", "turn"]);
    Some(Ok(if from { ans("Percentage as a number", format!("{} as a fraction and a decimal", pct(&f))).rat(&f).words(if f.is_int() { f.to_string() } else { format!("{f} = {}", show(&f)) }).step("Divide by 100", format!("{} / 100", show(&(&f * r(100))))) } else { percent_answer(ans("Percentage", format!("{f} as a percentage")), &f).step("Multiply by 100", pct(&f)) }))
}
/// How many people share, when that was said.
fn split(q: &mut Q) -> Option<Rat> {
    let n = q.before(&["ways", "people", "friends", "persons", "way", "of us", "guests", "diners"]).or_else(|| q.after(&["split between", "split among", "shared by", "divided by", "split by"]));
    if n.is_some() {
        q.allow(&["split", "between", "among", "shared", "divided", "each", "per", "person", "everyone", "and", "party"]);
    }
    n
}
fn tip(q: &mut Q) -> Out {
    if !q.takes(&["tip", "gratuity", "tipping", "service charge"]) {
        return None;
    }
    q.claim("a tip");
    let cur = q.cur;
    let people = split(q);
    let tax = q.has(&["tax"]);
    let p = q.percent();
    let Some(bill) = q.amount() else { return Some(Err("I need the size of the bill, for example 15% tip on 45.60".into())) };
    q.allow(&["and", "including", "split", "leave", "included", "add", "plus", "+", "should", "good", "?"]);
    q.allow(THING);
    if tax {
        return None;
    }
    if people.as_ref().is_some_and(|n| !n.is_int() || n <= &r(0)) {
        return Some(Err("A bill is shared by a whole number of people".into()));
    }
    let row = |p: &Rat| {
        let t = crate::num::round_to(&(&bill * p), 2);
        let all = &bill + &t;
        let mut v = vec![pct(p), money(&t, cur), money(&all, cur)];
        if let Some(n) = &people {
            v.push(money(&(&all / n), cur));
        }
        v
    };
    let mut head = vec!["Tip", "Amount", "Total"];
    if people.is_some() {
        head.push("Each");
    }
    let Some(f) = p else {
        let rows: Vec<_> = [15, 18, 20, 25].iter().map(|k| row(&fr(*k, 100))).collect();
        let mut a = ans("Tip", format!("tips on a bill of {}", money(&bill, cur))).rows(&head, rows).words(format!("{} at 15%, {} at 18%, {} at 20%", money(&(&bill * fr(3, 20)), cur), money(&(&bill * fr(9, 50)), cur), money(&(&bill * fr(1, 5)), cur)));
        a.value = Value::Table;
        return Some(Ok(a.note("No percentage was given, so common ones are shown; customs differ from place to place")));
    };
    let t = &bill * &f;
    let paid = &bill + &t;
    let mut a = ans("Tip", format!("a tip of {} on a bill of {}{}", pct(&f), money(&bill, cur), people.as_ref().map_or(String::new(), |n| format!(", shared by {}", plural(n, "person").replace("persons", "people")))));
    a = match &people {
        None => a.cash(&t, cur),
        Some(n) => {
            let each = &paid / n;
            let mut a = a.cash(&each, cur).unit("each");
            let up = Rat::from(crate::num::ceil(&(&each * r(100)))) / r(100);
            if up != each {
                a = a.note(format!("If everyone pays {}, that covers the bill with {} to spare", money(&up, cur), money(&(&up * n - &paid), cur)));
            }
            a
        }
    };
    a = a.step("Tip", format!("{} × {} {}", show(&bill), show(&f), eq(&t))).step("Total", money(&paid, cur));
    Some(Ok(a.rows(&head, [fr(15, 100), fr(18, 100), fr(1, 5), f.clone()].iter().enumerate().filter(|(i, p)| *i == 3 || **p != f).map(|p| row(p.1)).collect())))
}
fn off(q: &mut Q) -> Out {
    let cur = q.cur;
    if !(q.has(&["off", "discount", "discounted", "sale", "reduction"]) && q.nums().iter().any(|&i| q.t[i].pct)) {
        return None;
    }
    // A sales tax is no sale
    if q.has(&["tax", "vat", "gst"]) && !q.has(&["off", "discount", "discounted", "reduction"]) {
        return None;
    }
    let tax = q.has(&["tax", "vat", "gst"]).then(|| q.before(&["sales tax", "tax", "vat", "gst"]).or_else(|| q.after(&["sales tax", "tax", "vat", "gst"]))).flatten();
    q.claim("a discount");
    // "What was the discount" asks for what is taken off, and not for the price after it
    let part = q.takes(CHANGE);
    let back = q.takes(&["original price", "original cost", "original", "before the discount", "before discount", "price before", "full price", "regular price"]);
    let mut cuts = vec![];
    while let Some(p) = q.percent() {
        cuts.push(p);
    }
    let v = q.amount()?;
    q.allow(&["off", "discount", "discounted", "sale", "reduction", "then", "additional", "extra", "another", "further", "and", "after", "plus", "+", "now", "sales", "tax", "paid", "before", "new", "final", "save", "less", "marked", "down", "off?"]);
    q.allow(THING);
    if cuts.iter().any(|p| p > &r(1) || p.is_neg()) {
        return Some(Err("A discount must be between 0% and 100%".into()));
    }
    let keep = cuts.iter().fold(r(1), |a, p| a * (r(1) - p));
    let list = cuts.iter().map(pct).collect::<Vec<_>>().join(", then ");
    if back && part { return Some(Err("Is the price the one before the discount or after it? Say for example 80 with 20% off".into())); }
    if back {
        if keep.is_zero() {
            return Some(Err("After 100% off every price is 0, so the original cannot be recovered".into()));
        }
        let x = &v / &keep;
        return Some(Ok(ans("Original price", format!("the price before {list} off, if {} was paid", money(&v, cur))).cash(&x, cur).step("The part that is left", show(&keep)).step("Divide by it", format!("{} / {} {}", show(&v), show(&keep), eq(&x)))));
    }
    let mid = &v * &keep;
    let x = tax.as_ref().map_or(mid.clone(), |t| &mid * &(r(1) + t));
    let mut a = ans("Discount", format!("{} with {list} off{}", money(&v, cur), tax.as_ref().map_or(String::new(), |t| format!(", plus {} tax", pct(t))))).cash(&x, cur);
    let mut at = v.clone();
    for p in &cuts {
        let to = &at * &(r(1) - p);
        a = a.step(format!("Take off {}", pct(p)), format!("{} × {} {}", near(&at), show(&(r(1) - p)), eq(&to)));
        at = to;
    }
    if let Some(t) = &tax {
        a = a.step("Add the tax", format!("{} × {} {}", near(&mid), show(&(r(1) + t)), eq(&x)));
    }
    if part {
        if tax.is_some() { return Some(Err("Is this about what is taken off before the tax or after it? Ask without the tax".into())); }
        let saved = &v - &mid;
        let mut b = ans("Taken off", format!("what {list} off takes from {}", money(&v, cur))).cash(&saved, cur);
        b = b.step(if cuts.len() > 1 { "The price before and after" } else { "The share of the price" }, if let [p] = &cuts[..] { format!("{} × {} {}", near(&v), show(p), eq(&saved)) } else { format!("{} - {} {}", near(&v), near(&mid), eq(&saved)) });
        return Some(Ok(b.note(format!("The price after it is {}", money(&mid, cur)))));
    }
    a = a.note(format!("You save {}", money(&(&v - &mid), cur)));
    if tax.is_none() && !keep.is_zero() {
        a = a.alt(format!("If {} is already the reduced price, the original", money(&v, cur)), money(&(&v / &keep), cur));
    }
    if cuts.len() > 1 {
        a = a.note(format!("Together that is {} off, not {}, because each discount applies to the already reduced price", pct(&(r(1) - &keep)), pct(&cuts.iter().fold(r(0), |a, b| a + b))));
    }
    Some(Ok(a))
}
fn tax(q: &mut Q) -> Out {
    let cur = q.cur;
    if !q.has(&["tax", "vat", "gst"]) || q.has(&["income", "bracket", "brackets", "after tax salary"]) {
        return None;
    }
    let included = q.takes(&["included in", "including", "inclusive", "included", "includes", "without tax", "without vat", "excluding", "pre tax", "net of"]);
    // "price before 19% tax if it costs 119" starts from what is paid, and "100 before tax" from what the tax is added to
    let paid = q.has(&["before"]) && q.takes(&["if it costs", "if the total is", "if i paid", "if i pay", "when it costs", "if the price is", "i paid", "costs", "paid", "total is"]);
    let first = (1..q.len()).any(|i| q.raw(i) == "before" && q.is_num(i - 1));
    if q.has(&["before"]) && !paid && !first && !included {
        q.mark(0, q.len());
        return Some(Err("Is this the price with the tax in it or without? Say for example 119 including 19% tax, or 100 plus 19% tax".into()));
    }
    // "The bill is 240 with 20% VAT": who names what is paid names it with the tax in it
    let bill = q.has(&["with"]) && q.has(&["price is", "price was", "bill is", "bill was", "total is", "total was", "costs", "cost", "i paid", "we paid", "i pay"]);
    let included = included || paid;
    let part = q.takes(&["how much is the tax", "how much is the vat", "how much is the gst", "what is the tax", "what is the vat", "what is the gst", "how much tax", "how much vat", "how much gst", "how much of it is tax", "how much of that is tax", "how much of it is vat", "how much of that is vat"]);
    q.takes(&["sales tax", "tax", "vat", "gst"]);
    let f = q.percent()?;
    let v = q.amount()?;
    q.claim("a sales tax");
    q.allow(&["sales", "tax", "vat", "gst", "plus", "+", "and", "after", "rate", "add", "total", "before", "of", "final", "was", "with", "sale", "if", "it"]);
    q.allow(THING);
    if f.is_neg() {
        return Some(Err("A tax rate cannot be negative".into()));
    }
    let k = r(1) + &f;
    // "How much is the VAT" asks for the tax and not for a price
    if part {
        let included = included || bill;
        let x = if included { &v - &(&v / &k) } else { &v * &f };
        let (read, first) = if included { (format!("the {} tax in a total of {}", pct(&f), money(&v, cur)), ("The price before tax", format!("{} / {} {}", show(&v), show(&k), eq(&(&v / &k))))) } else { (format!("{} tax on {}", pct(&f), money(&v, cur)), ("The total with it", money(&(&v * &k), cur))) };
        return Some(Ok(ans("The tax alone", read).cash(&x, cur).step(first.0, first.1).step("The tax", if included { format!("{} - {} {}", show(&v), show(&(&v / &k)), eq(&x)) } else { format!("{} × {} {}", show(&v), show(&f), eq(&x)) })));
    }
    if included {
        let x = &v / &k;
        return Some(Ok(ans("Price before tax", format!("the price before {} tax, if the total is {}", pct(&f), money(&v, cur))).cash(&x, cur).step("Divide by 1 plus the rate", format!("{} / {} {}", show(&v), show(&k), eq(&x))).step("Tax part", money(&(&v - &x), cur)).note(format!("Taking {} off the total would be wrong, because the tax was worked out on the smaller price", pct(&f)))));
    }
    let x = &v * &k;
    Some(Ok(ans("Total with the tax", format!("{} plus {} tax", money(&v, cur), pct(&f))).cash(&x, cur).step("Tax", format!("{} × {} {}", show(&v), show(&f), eq(&(&v * &f)))).step("Total", money(&x, cur)).alt("The tax alone", money(&(&v * &f), cur)).alt(format!("If {} already includes the tax, the price before tax", money(&v, cur)), money(&(&v / &k), cur))))
}
fn margin(q: &mut Q) -> Out {
    if !q.has(&["markup", "mark up", "margin", "profit"]) || q.has(&["error", "poll", "survey", "confidence"]) {
        return None;
    }
    let cur = q.cur;
    // "profit if i buy for 40 and sell for 55" asks for money
    let money_only = !q.has(&["margin", "markup", "mark up", "percent", "percentage", "%", "rate"]);
    let on_price = q.takes(&["profit margin", "gross margin", "margin"]);
    q.takes(&["markup", "mark up"]);
    let p = q.percent();
    let cost = q.after(&["cost", "costs", "cost price", "bought for", "buy for", "buying price", "costing", "bought at"]);
    let price = q.after(&["selling price", "sell for", "sold for", "sale price", "revenue", "price", "selling for", "sells for", "sold at", "sell at", "sell"]);
    q.allow(&["percentage", "percent", "%", "and", "if", "i", "profit", "item", "product", "gross", "selling", "price", "sell", "cost", "rate", "buy", "bought", "for", "at"]);
    match (p, cost, price) {
        (None, Some(c), Some(s)) if !c.is_zero() && !s.is_zero() => {
            q.claim("profit");
            let g = &s - &c;
            let (m, u) = (&g / &s, &g / &c);
            if money_only {
                return Some(Ok(ans("Profit", format!("cost {} and selling price {}", money(&c, cur), money(&s, cur))).cash(&g, cur).step("The selling price less the cost", format!("{} - {} {}", show(&s), show(&c), eq(&g))).alt("Markup, compared with the cost", pct(&u)).alt("Margin, compared with the selling price", pct(&m))));
            }
            let a = percent_answer(ans(if on_price { "Profit margin" } else { "Markup" }, format!("cost {} and selling price {}", money(&c, cur), money(&s, cur))), if on_price { &m } else { &u });
            Some(Ok(a.step("Profit", money(&g, cur)).step(if on_price { "Divide by the selling price" } else { "Divide by the cost" }, format!("{} / {}", show(&g), show(if on_price { &s } else { &c }))).note("Margin compares the profit with the selling price; markup compares it with the cost").alt(if on_price { "Markup, compared with the cost" } else { "Margin, compared with the selling price" }, pct(if on_price { &u } else { &m }))))
        }
        (Some(f), c, None) => {
            let c = c.or_else(|| q.amount())?;
            q.claim("a selling price");
            if on_price && f >= r(1) {
                return Some(Err("A margin is a share of the selling price, so it must be below 100%".into()));
            }
            let (as_margin, as_markup) = ((f < r(1)).then(|| &c / &(r(1) - &f)), &c * &(r(1) + &f));
            let x = if on_price { as_margin.clone()? } else { as_markup.clone() };
            let a = ans("Selling price", format!("cost {} with a {} of {}", money(&c, cur), if on_price { "margin" } else { "markup" }, pct(&f))).cash(&x, cur);
            let a = if on_price { a.step("Divide by 1 minus the margin", format!("{} / {} {}", show(&c), show(&(r(1) - &f)), eq(&x))) } else { a.step("Multiply by 1 plus the markup", format!("{} × {} {}", show(&c), show(&(r(1) + &f)), eq(&x))) };
            Some(Ok(if on_price { a.alt("If the percentage is a markup on the cost", money(&as_markup, cur)) } else { match as_margin { Some(m) => a.alt("If the percentage is a margin on the selling price", money(&m, cur)), None => a } }))
        }
        _ => None,
    }
}

// ---------- ratios ----------
/// "split $90 between 4 people"
fn bill(q: &mut Q) -> Out {
    if !q.has(&["split", "share", "divide"]) || q.nums().len() != 2 || q.nums().iter().any(|&i| q.t[i].pct) || !q.has(&["people", "friends", "ways", "persons", "kids", "children", "roommates"]) {
        return None;
    }
    let cur = q.cur;
    let people = split(q).or_else(|| q.before(&["people", "friends", "ways", "persons", "kids", "children", "roommates"]))?;
    let x = q.amount()?;
    q.claim("sharing equally");
    q.allow(&["split", "share", "divide", "between", "among", "equally", "evenly", "bill", "people", "friends", "ways", "kids", "children", "roommates", "each", "pay", "does", "person", "and"]);
    // "between 0 people" arrives here as nothing for 100 people
    if people <= r(0) || !people.is_int() || x.is_zero() {
        return Some(Err("I need something to share and a whole number of people, at least one".into()));
    }
    let v = &x / &people;
    let mut a = give(ans("Equal shares", format!("{} shared equally by {}", say(&x, cur), show(&people))), &v, cur).unit("each").step("Divide", format!("{} / {} {}", show(&x), show(&people), eq(&v)));
    // Four times $31.63 is more than $126.50: some pay a cent more than others
    let cents = &x * r(100);
    if let (Some(_), true, false) = (cur.filter(|c| *c != '¥'), cents.is_int(), (&v * r(100)).is_int()) {
        let low = Rat::from((&cents / &people).floor());
        let more = &cents - &low * &people;
        let (lo, hi) = (&low / r(100), (&low + r(1)) / r(100));
        a = a.words(format!("{} pay {} and {} pay {}", show(&more), money(&hi, cur), show(&(&people - &more)), money(&lo, cur))).step("Whole cents only", format!("{} × {} + {} × {} = {}", show(&more), money(&hi, cur), show(&(&people - &more)), money(&lo, cur), money(&x, cur)));
        a.notes.clear();
    }
    Some(Ok(a))
}
fn ratio(q: &mut Q) -> Out {
    let cur = q.cur;
    // 3 is to 4 as 9 is to what
    if let (Some(_), Some(_)) = (q.find("is to"), q.find("as")) {
        let n = q.nums();
        if n.len() == 3 && q.raw(n[0] + 1) == "is" && q.raw(n[1] + 1) == "as" {
            n.iter().for_each(|&i| q.mark(i, 1));
            q.claim("a proportion");
            q.allow(&["as", "x", "what"]);
            let last = (n[2] + 1..q.len()).any(|i| q.at(i, "is to") > 0) || q.t.get(n[2] + 1).is_some_and(|t| t.raw == "is");
            let v: Vec<Rat> = n.iter().map(|&i| q.val(i)).collect();
            let slots = if last { [Some(&v[0]), Some(&v[1]), Some(&v[2]), None] } else { [Some(&v[0]), Some(&v[1]), None, Some(&v[2])] };
            return Some(proportion(slots));
        }
    }
    // a:b(:c), where a token may be a letter
    let part = |q: &Q, i: usize| q.is_num(i) || matches!(q.raw(i), "x" | "?" | "y" | "n");
    let chain = |q: &Q, i: usize| -> Vec<usize> {
        let mut v = vec![];
        let mut k = i;
        while part(q, k) {
            v.push(k);
            if q.raw(k + 1) != ":" || !part(q, k + 2) {
                break;
            }
            k += 2;
        }
        if v.len() > 1 { v } else { vec![] }
    };
    let mut found: Vec<Vec<usize>> = vec![];
    let mut i = 0;
    while i < q.len() {
        let c = chain(q, i);
        i = c.last().map_or(i + 1, |k| k + 1);
        if !c.is_empty() {
            found.push(c);
        }
    }
    // "in the ratio 2 to 3"
    if found.is_empty() && q.has(&["ratio"]) {
        if let Some(&i) = q.nums().iter().find(|&&i| q.raw(i + 1) == "to" && q.is_num(i + 2)) {
            found.push(vec![i, i + 2]);
        }
    }
    let take = |q: &mut Q, c: &[usize]| q.mark(c[0], c[c.len() - 1] - c[0] + 1);
    match found.as_slice() {
        [a, b] if a.len() == 2 && b.len() == 2 && q.has(&["=", "as", "equals", "is", "::", ":"]) => {
            // 25:00 to 3:00 is a mistyped time, not a comparison of ratios
            // "leaves at 9:40 and arrives at 13:05": the reader of times has it
            if q.has(&["arrives", "arrive", "arrived", "ends", "ended", "finishes", "finished"]) {
                return None;
            }
            if !q.has(&["ratio", "ratios", "proportion", "::"]) && a.iter().chain(b).all(|&i| q.is_num(i)) && [a[1], b[1]].iter().any(|&i| q.raw(i).len() == 2 && q.raw(i).starts_with('0')) {
                // 9:30 to 13:00 are both on the clock, and what is asked about them is for others
                if [a, b].iter().all(|c| q.val(c[0]) < Rat::from(24) && q.val(c[1]) < Rat::from(60)) {
                    return None;
                }
                q.mark(0, q.len());
                return Some(Err("These look like times of day, but one of them is not on the clock. Hours go up to 23 and minutes up to 59".into()));
            }
            let vals: Vec<Option<Rat>> = a.iter().chain(b).map(|&i| q.is_num(i).then(|| q.val(i))).collect();
            take(q, a);
            take(q, b);
            q.claim("a proportion");
            q.allow(&["=", "as", "equals", "solve", "x", "proportion", ":", "ratio", "missing", "same"]);
            let s: Vec<Option<&Rat>> = vals.iter().map(|v| v.as_ref()).collect();
            Some(proportion([s[0], s[1], s[2], s[3]]))
        }
        [c] => {
            if c.iter().any(|&i| !q.is_num(i)) {
                return None;
            }
            let v: Vec<Rat> = c.iter().map(|&i| q.val(i)).collect();
            let share = q.has(&["split", "divide", "share", "shared", "divided", "distribute"]) || q.has(&["ratio"]) && q.nums().len() == c.len() + 1;
            if !share && !q.has(&["ratio", "simplify"]) {
                return None;
            }
            take(q, c);
            q.claim("a ratio");
            if v.iter().any(|x| x <= &r(0)) {
                return Some(Err("The parts of a ratio must be greater than 0".into()));
            }
            let total = v.iter().fold(r(0), |a, b| a + b);
            let read = v.iter().map(show).collect::<Vec<_>>().join(":");
            if share {
                let x = q.amount()?;
                let _ = split(q);
                q.allow(&["split", "divide", "share", "shared", "divided", "distribute", "ratio", "parts", "between", "people", "into", "among", "and", "mix", "mixed", "mixing", "total", "ml", "liters", "litres", "grams", "g", "kg", "cups", "make"]);
                let parts: Vec<Rat> = v.iter().map(|p| &x * p / &total).collect();
                let mut a = ans("Sharing in a ratio", format!("{} divided in the ratio {read}", say(&x, cur))).words(parts.iter().map(|p| match cur { Some(_) => money(p, cur), None => crate::num::terminating(p, 6).map_or_else(|| p.to_string(), |t| group(&t)) }).collect::<Vec<_>>().join(" : "));
                a.value = Value::Table;
                return Some(Ok(a.step("Total number of parts", show(&total)).step("Size of one part", format!("{} / {} {}", show(&x), show(&total), eq(&(&x / &total)))).rows(&["Parts", "Share", "Exact"], v.iter().zip(&parts).map(|(p, s)| vec![show(p), if cur.is_some() { money(s, cur) } else { near(s) }, s.to_string()]).collect())));
            }
            q.allow(&["ratio", "simplify", "simplified", "simplest", "reduced", "form", "lowest", "terms", "reduce", "and"]);
            // Scale to whole numbers without a common factor
            let l = v.iter().fold(quod_num::Int::ONE, |l, x| l.lcm(x.den()));
            let w: Vec<quod_num::Int> = v.iter().map(|x| (x * Rat::from(l.clone())).num().clone()).collect();
            let g = w.iter().fold(quod_num::Int::ZERO, |g, x| g.gcd(x));
            let w: Vec<String> = w.iter().map(|x| (x / &g).to_string()).collect();
            let mut a = ans("Ratio in lowest terms", format!("the ratio {read}"));
            if let [x, y] = v.as_slice() {
                a = a.rat(&(x / y)).note(format!("As a single number, {}", near(&(x / y)))).note(format!("Out of the total, the parts are {} and {}", pct(&(x / &total)), pct(&(y / &total))));
            }
            Some(Ok(a.words(w.join(":")).step("Divide every part by the same number", format!("{} each", eq(&(Rat::from(g) / Rat::from(l))).trim_start_matches("= ")))))
        }
        _ => None,
    }
}
fn proportion(v: [Option<&Rat>; 4]) -> Result<LifeAnswer, String> {
    let [a, b, c, d] = v;
    let show_ = |x: Option<&Rat>| x.map_or("x".to_string(), show);
    let read = format!("{} : {} = {} : {}", show_(a), show_(b), show_(c), show_(d));
    // a d = b c
    let (p, q, k) = match (a, b, c, d) {
        (None, Some(b), Some(c), Some(d)) => (b, c, d),
        (Some(a), None, Some(c), Some(d)) => (a, d, c),
        (Some(a), Some(b), None, Some(d)) => (a, d, b),
        (Some(a), Some(b), Some(c), None) => (b, c, a),
        (Some(a), Some(b), Some(c), Some(d)) => return Ok(ans("Proportion", format!("whether {read}")).words(if a * d == b * c { "Yes, the ratios are equal" } else { "No, the ratios are different" }).step("Compare the cross products", format!("{} and {}", show(&(a * d)), show(&(b * c))))),
        _ => return Err("A proportion can have only one unknown".into()),
    };
    if k.is_zero() {
        return Err("This proportion divides by 0, so it has no solution".into());
    }
    let x = p * q / k;
    Ok(ans("Proportion", read).rat(&x).step("Cross products are equal", format!("x × {} = {} × {}", show(k), show(p), show(q))).step("Divide", format!("x = {} / {} {}", show(&(p * q)), show(k), eq(&x))))
}
fn label_of(unit: &Option<String>) -> String {
    unit.as_ref().map_or("time".into(), |u| many(u, &r(2)))
}
fn many(noun: &str, n: &Rat) -> String {
    match noun {
        _ if n.is_one() => noun.into(),
        "person" => "people".into(),
        "man" => "men".into(),
        "woman" => "women".into(),
        "child" => "children".into(),
        _ => match noun.strip_suffix('y') {
            Some(s) if !s.ends_with(['a', 'e', 'o']) => format!("{s}ies"),
            _ => format!("{noun}s"),
        },
    }
}
/// If 3 apples cost $2, how much do 12 apples cost?
fn same_rate(q: &mut Q) -> Out {
    let n = q.nums();
    let cur = q.cur;
    if n.len() != 3 || n.iter().any(|&i| q.t[i].pct || q.t[i].ord) {
        return None;
    }
    let noun = |q: &Q, i: usize| -> Option<String> {
        let w = q.raw(i + 1);
        (q.t[i].cur.is_none() && w.len() > 1 && w.chars().all(|c| c.is_alphabetic()) && !["to", "is", "at", "for", "and", "or", "as", "of", "if", "then", "per", "in", "times", "plus", "heads", "tails", "how", "what", "do", "does", "will", "can", "would", "should", "it", "the", "total", "altogether"].contains(&w)).then(|| match w {
            "people" => "person".into(),
            "men" => "man".into(),
            "women" => "woman".into(),
            "children" => "child".into(),
            w => w.strip_suffix("ies").map(|s| format!("{s}y")).or_else(|| w.strip_suffix('s').map(String::from)).unwrap_or(w.to_string()),
        })
    };
    // "5 pencils cost $2, how much do 12 cost": the last number counts the same things
    let c = noun(q, n[2]).filter(|w| w != "cost" && w != "weigh").or_else(|| noun(q, n[0]).filter(|_| q.t[n[1]].cur.is_some() && matches!(q.raw(n[2] + 1), "" | "?" | "cost" | "costs")))?;
    // Which of the first two shares its noun with the last
    let (k, v) = if noun(q, n[0]).as_ref() == Some(&c) { (n[0], n[1]) } else if noun(q, n[1]).as_ref() == Some(&c) { (n[1], n[0]) } else { return None };
    let asks = q.has(&["how much", "how many", "how long", "what", "cost", "?"]);
    if !asks {
        return None;
    }
    q.claim("a fixed rate");
    let (a, b, val) = (q.val(k), q.val(n[2]), q.val(v));
    let unit = noun(q, v);
    let span = q.span_at(v).is_some();
    const HANDS: &[&str] = &["worker", "man", "woman", "person", "painter", "machine", "pump", "tap", "builder", "farmer", "printer", "robot", "student", "volunteer", "gardener", "cleaner", "bricklayer", "carpenter", "plumber", "electrician", "roofer", "mason", "tiler", "plasterer", "cook", "baker", "labourer", "laborer", "mechanic", "engineer", "programmer", "developer", "employee", "helper", "child", "boy", "girl"];
    // More hands need less time, and less time needs more hands
    // "5 roofers cover the roof in 12 days": whoever does one job together, whatever they are called
    const WORK: &[&str] = &["build", "paint", "finish", "complete", "dig", "fill", "empty", "mow", "clean", "harvest", "plough", "plow", "repair", "tile", "cover", "erect", "drain"];
    let one_job = WORK.contains(&q.raw(k + 2)) && ["a", "an", "the", "one"].contains(&q.raw(k + 3));
    let inverse = span && (one_job || HANDS.contains(&c.as_str())) || q.span_at(k).is_some() && unit.as_ref().is_some_and(|u| HANDS.contains(&u.as_str()));
    // Nurses who need 6 hours do one thing together, and loaves that need 40 minutes lie beside each other in the oven
    let person = ["er", "or", "ist", "ian", "man"].iter().any(|e| c.ends_with(e));
    // "It takes 5 nurses 6 hours"
    let taken = k > 0 && ["takes", "take", "took"].contains(&q.raw(k - 1));
    if span && !inverse && (taken || ["need", "needs"].contains(&q.raw(k + 2)) || person && ["take", "takes"].contains(&q.raw(k + 2))) {
        let (time, all) = (label_of(&unit), many(&c, &r(2)));
        return Some(Err(format!("Do more {all} need more {time}, or do they share the work? Say \"{} workers need {} {time}, how many {time} for {} workers\" if they share it, and give the {time} for one if they do not.", show(&a), show(&val), show(&b))));
    }
    for &i in &n {
        q.mark(i, 1);
        if noun(&Q { used: vec![false; q.len()], ..q.clone() }, i).is_some() {
            q.mark(i + 1, 1);
        }
    }
    if let Some(u) = &unit {
        q.allow(&[u.as_str(), &format!("{u}s"), "hours", "days", "minutes", "weeks"]);
    }
    q.allow(&["fill", "fills", "tank", "pool", "feed", "feeds", "need", "needed", "cost", "costs", "cost?", "price", "weigh", "weighs", "uses", "use", "needs", "requires", "require", "takes", "take", "makes", "make", "and", "buy", "same", "recipe", "then", "serves", "calls", "rate", "earn", "earns", "produce", "produces", "print", "prints", "job", "build", "paint", "finish", "house", "wall", "long", "same", "cups", "flour", "sugar", "people", "of", "sell", "sells", "contains", "contain", "hold", "holds", "worth", "will"]);
    if a <= r(0) || b.is_neg() || (inverse && b.is_zero()) {
        return Some(Err("The amounts must be greater than 0".into()));
    }
    let x = if inverse { &val * &a / &b } else { &val * &b / &a };
    let label = |n: &Rat, u: &Option<String>| u.as_ref().map_or(String::new(), |u| format!(" {}", many(u, n)));
    let mut y = ans(if inverse { "Sharing work" } else { "Fixed rate" }, format!("{} {} for {}{}, so how much for {} {}", show(&a), many(&c, &a), say(&val, q.t[v].cur), label(&val, &unit), show(&b), many(&c, &b)));
    y = give(y, &x, q.t[v].cur.and(cur));
    if let Some(u) = &unit {
        y = y.unit(&many(u, &x));
    }
    Some(Ok(if inverse {
        y.step("Total work", format!("{} × {} = {} {c}-{}s", show(&a), show(&val), show(&(&a * &val)), unit.unwrap_or_default())).step("Share it out", format!("{} / {} {}", show(&(&a * &val)), show(&b), eq(&x))).assume(format!("every {c} works at the same steady rate and they do not get in each other's way"))
    } else {
        y.step("For one", format!("{} / {} {}", show(&val), show(&a), eq(&(&val / &a)))).step(format!("For {}", show(&b)), format!("{} × {} / {} {}", show(&val), show(&b), show(&a), eq(&x))).assume("the rate stays the same for any amount")
    }))
}

// ---------- movement ----------
/// Names, and the plural for display; the last name is the one in the table of units.
const LENGTHS: &[(&[&str], &str)] = &[
    (&["mile", "miles", "mi"], "miles"),
    (&["kilometer", "kilometers", "kilometre", "kilometres", "kms", "k", "km"], "km"),
    (&["meter", "meters", "metre", "metres", "m"], "m"),
    (&["foot", "feet", "ft"], "feet"),
    (&["yard", "yards", "yds", "yd"], "yards"),
];
#[derive(Clone)]
struct Way {
    n: Rat,
    u: usize,
}
impl Way {
    fn metres(&self) -> Rat {
        &self.n * metre(self.u)
    }
    fn say(&self) -> String {
        format!("{} {}", group(&show(&self.n)), LENGTHS[self.u].1)
    }
}
#[derive(Clone)]
struct Speed {
    /// Metres per second
    v: Rat,
    /// Length unit and seconds in the time unit, for answers in the same style
    u: usize,
    per: i64,
    said: String,
}
fn length_unit(w: &str) -> Option<usize> {
    LENGTHS.iter().position(|l| l.0.contains(&w))
}
fn per_unit(w: &str) -> Option<(i64, &'static str)> {
    Some(match w {
        "hour" | "hr" | "h" => (3600, "hour"),
        "minute" | "min" => (60, "minute"),
        "second" | "sec" | "s" => (1, "second"),
        "day" => (86400, "day"),
        _ => return None,
    })
}
fn speed_name(u: usize, per: i64) -> String {
    match (u, per) {
        (0, 3600) => "mph".into(),
        (1, 3600) => "km/h".into(),
        (2, 1) => "m/s".into(),
        _ => format!("{} per {}", LENGTHS[u].1, match per { 3600 => "hour", 60 => "minute", 1 => "second", _ => "day" }),
    }
}
fn metre(u: usize) -> Rat {
    quod_area::unit::size(LENGTHS[u].0.last().unwrap_or(&"m"))
}
fn speed_at(q: &Q, i: usize) -> Option<(Speed, usize)> {
    if !q.is_num(i) || q.t[i].pct || q.t[i].cur.is_some() {
        return None;
    }
    let n = q.val(i);
    let mk = |u: usize, per: i64, len: usize| Some((Speed { v: &n * metre(u) / r(per), u, per, said: format!("{} {}", show(&n), speed_name(u, per)) }, len));
    match q.raw(i + 1) {
        "mph" => return mk(0, 3600, 2),
        "kph" | "kmh" | "kmph" => return mk(1, 3600, 2),
        "mps" => return mk(2, 1, 2),
        "fps" => return mk(3, 1, 2),
        "knot" | "knots" => return Some((Speed { v: &n * fr(1852, 3600), u: 1, per: 3600, said: format!("{} knots", show(&n)) }, 2)),
        _ => {}
    }
    let u = length_unit(q.raw(i + 1))?;
    if !matches!(q.raw(i + 2), "per" | "an" | "a" | "/" | "each" | "every") {
        return None;
    }
    let (per, _) = per_unit(q.raw(i + 3))?;
    mk(u, per, 4)
}
fn way_at(q: &Q, i: usize) -> Option<(Way, usize)> {
    if !q.is_num(i) || q.t[i].pct || q.t[i].cur.is_some() || speed_at(q, i).is_some() {
        return None;
    }
    let u = length_unit(q.raw(i + 1))?;
    // "5k run" but not "$5 k"
    (q.raw(i + 1) != "k" || q.t[i + 1].tight).then(|| (Way { n: q.val(i), u }, 2))
}
struct Found {
    speeds: Vec<Speed>,
    ways: Vec<Way>,
    spans: Vec<Rat>,
    clocks: Vec<(i64, Clock)>,
}
/// "A second train": the next one, and no second of time
fn next_one(q: &Q, i: usize) -> bool {
    matches!(q.raw(i), "a" | "the" | "one") && q.raw(i + 1) == "second" && q.raw(i + 2).starts_with(char::is_alphabetic) && !matches!(q.raw(i + 2), "later" | "earlier" | "after" | "before" | "and" | "of" | "to" | "at" | "from" | "with" | "ago" | "in" | "for")
}
/// Takes every speed, distance, length of time and time of day, leaving other numbers alone.
fn quantities(q: &mut Q) -> Found {
    let mut f = Found { speeds: vec![], ways: vec![], spans: vec![], clocks: vec![] };
    let mut i = 0;
    while i < q.len() {
        let n = if let Some((s, n)) = speed_at(q, i) {
            f.speeds.push(s);
            n
        } else if let Some((w, n)) = way_at(q, i) {
            f.ways.push(w);
            n
        } else if let Some((s, n)) = q.span_at(i).filter(|_| !next_one(q, i)).and_then(|(s, n)| s.seconds().map(|s| (s, n))) {
            f.spans.push(s);
            n
        } else if let Some((s, k, n)) = q.clock_at(i) {
            f.clocks.push((s, k));
            n
        } else {
            i += 1;
            continue;
        };
        q.mark(i, n);
        i += n;
    }
    f
}
const MOVERS: &[&str] = &[
    "train", "trains", "car", "cars", "bus", "plane", "planes", "cyclist", "cyclists", "bike", "bicycle", "runner", "runners", "person", "man", "woman", "truck", "boat", "ship", "driver", "walker", "hiker", "jogger", "airplane", "flight", "one", "other", "another", "second", "first", "two", "both", "object", "ball", "snail", "horse", "dog", "leaves", "leave", "left", "departs", "depart", "departed", "travels",
    "travel", "traveling", "travelling", "traveled", "travelled", "goes", "going", "go", "moving", "moves", "drive", "drives", "driving", "drove", "driven", "run", "runs", "running", "ran", "walk", "walks", "walking", "walked", "flies", "fly", "flying", "cycles", "ride", "rides", "riding", "sails", "speed", "constant", "steady", "average", "averaging", "distance", "far",
    "long", "time", "take", "takes", "took", "cover", "covers", "covered", "traverse", "and", "station", "city", "home", "house", "trip", "journey", "race", "marathon?", "each", "after", "later", "until", "arrive", "arrives", "reach", "reaches", "starts", "start", "starting", "started", "heading", "heads", "sets", "off", "same", "rate", "am", "pm", "hour", "hours", "miles", "km", "kilometers", "minutes", "apart", "away", "or", "up", "down", "per", "mph", "along", "road", "direction", "towns", "cities", "between", "keep", "keeps", "went", "gone", "stop", "stopping", "nonstop", "straight", "?", "complete", "finish", "did", "made", "x", "its", "velocity", "bird", "rocket", "a", "town", "toward", "a:", "covering", "do",
];
fn nice(v: &Rat) -> String {
    group(&crate::num::terminating(v, 4).unwrap_or_else(|| fixed(v, 2)))
}
fn about(v: &Rat) -> String {
    format!("{}{}", if crate::num::terminating(v, 4).is_none() { "about " } else { "" }, nice(v))
}
fn rounded(a: LifeAnswer, x: &Rat) -> LifeAnswer {
    if crate::num::terminating(x, 4).is_some() { a } else { a.note(format!("The headline is rounded to 2 decimals; exactly {x}")) }
}
fn clock_text(s: i64, k: Clock) -> String {
    let t = s.rem_euclid(86400);
    let (h, m) = (t / 3600, t / 60 % 60);
    match k {
        Clock::Said => format!("{}:{m:02} {}", (h + 11) % 12 + 1, if h < 12 { "am" } else { "pm" }),
        Clock::Bare => format!("{}:{m:02}", (h + 11) % 12 + 1),
        Clock::Day24 => format!("{h:02}:{m:02}"),
    }
}
/// The end of a trip as a time of day, rounded to the nearest minute when it falls between.
fn arrival(a: LifeAnswer, start: (i64, Clock), secs: &Rat) -> LifeAnswer {
    let t = r(start.0) + secs;
    let near = (&t / r(60) + fr(1, 2)).floor().to_i64().unwrap_or(0) * 60;
    let day = near.div_euclid(86400);
    let mut s = clock_text(near, start.1);
    if day > 0 {
        s += &format!(", {} later", count(day, "day"));
    }
    let exact = t == r(near);
    let mut a = a.step("Add that to the starting time", format!("{} + {} = {s}", clock_text(start.0, start.1), duration(secs)));
    a = a.words(if exact { s } else { format!("about {s}") });
    a.value = Value::Clock { seconds: near.rem_euclid(86400), day };
    a.exact = None;
    a.expr = None;
    a.decimal = None;
    a
}
fn gap(a: (i64, Clock), b: (i64, Clock)) -> (Rat, bool) {
    let m = if a.1 == Clock::Bare || b.1 == Clock::Bare { 43200 } else { 86400 };
    let d = (b.0 - a.0).rem_euclid(m);
    (r(if d == 0 { m } else { d }), b.0 < a.0)
}
fn in_hours(a: LifeAnswer, secs: &Rat) -> LifeAnswer {
    let mut a = a.rat(&(secs / r(3600))).words(duration(secs));
    a.value = Value::Duration(secs.clone());
    let h = secs / r(3600);
    a.exact = Some(format!("{h} hours"));
    if crate::num::round_to(secs, 0) != *secs {
        a.notes.push("Seconds are rounded; the exact value is in hours".into());
    }
    a.decimal = Some(crate::num::sig(&h, 10));
    a
}
fn motion(q: &mut Q) -> Out {
    let f = quantities(q);
    let what = (f.speeds.len(), f.ways.len(), f.spans.len(), f.clocks.len());
    let known = matches!(what, (1, 0, 1, 0) | (1, 0, 0, 2) | (1, 1, 0, 0 | 1) | (0, 1, 1, 0) | (0, 1, 0, 2) | (1, 0, 1, 1));
    if !known {
        return None;
    }
    let speedy = q.has(&["speed", "fast", "mph", "velocity", "how fast", "average", "pace", "km/h"]);
    if f.speeds.is_empty() && !speedy {
        return None;
    }
    if q.has(&["pace"]) || (f.speeds.len() == 1 && f.ways.is_empty() && f.spans.len() == 1 && q.has(&["accelerate", "acceleration"])) {
        return None;
    }
    q.claim("speed, distance and time");
    q.allow(MOVERS);
    q.allow(&["fast", "from"]);
    // Time spent: a length, or from one time of day to another
    let time = match (f.spans.first(), f.clocks.as_slice()) {
        (Some(s), _) => Some((s.clone(), false)),
        (_, [a, b]) => Some(gap(*a, *b)),
        _ => None,
    };
    Some((|| {
        if let (Some(v), Some((t, over))) = (f.speeds.first(), &time) {
            // Distance, in the unit of the speed
            if v.v <= r(0) || t <= &r(0) {
                return Err("Speed and time must be greater than 0".into());
            }
            let x = &v.v * t / metre(v.u);
            let mut a = ans("Distance", format!("the distance covered at {} in {}", v.said, duration(t))).rat(&x).words(format!("{} {}", about(&x), LENGTHS[v.u].1));
            a = rounded(a, &x);
            if f.clocks.len() == 2 {
                a = a.step("Time on the way", format!("{} to {}: {}", clock_text(f.clocks[0].0, f.clocks[0].1), clock_text(f.clocks[1].0, f.clocks[1].1), duration(t)));
            }
            let shown = a.result.clone();
            a = a.step("Distance = speed × time", format!("{} × {} = {}", v.said, if v.per == 3600 { format!("{} hours", near(&(t / r(3600)))) } else { duration(t) }, shown));
            if *over {
                a = a.note("The end time is on the next day");
            }
            let o = if v.u == 0 { 1 } else { 0 };
            a = a.note(format!("That is {} {}", nice(&(&x * metre(v.u) / metre(o))), LENGTHS[o].1));
            return Ok(a.assume("the speed stays the same the whole way"));
        }
        let d = f.ways.first().ok_or("I need a distance")?;
        if d.n <= r(0) {
            return Err("A distance must be greater than 0".into());
        }
        if let Some(v) = f.speeds.first() {
            if v.v <= r(0) {
                return Err("A speed must be greater than 0".into());
            }
            let t = d.metres() / &v.v;
            let mut a = in_hours(ans("Travel time", format!("the time to cover {} at {}", d.say(), v.said)), &t);
            a = a.step("Time = distance / speed", format!("{} / {} = {}", d.say(), v.said, duration(&t)));
            if LENGTHS[d.u].1 != LENGTHS[v.u].1 {
                a = a.note(format!("{} is {} {}", d.say(), nice(&(d.metres() / metre(v.u))), LENGTHS[v.u].1));
            }
            if let [start] = f.clocks.as_slice() {
                a = arrival(a, *start, &t);
            }
            return Ok(a.assume("the speed stays the same the whole way"));
        }
        let (t, _) = time.ok_or("I need a time")?;
        if t <= r(0) {
            return Err("A time must be greater than 0".into());
        }
        let per = if d.u >= 2 && d.metres() < r(1000) { 1 } else { 3600 };
        let ms = d.metres() / &t;
        let x = &ms * r(per) / metre(d.u);
        let name = speed_name(d.u, per);
        let other = |u: usize, p: i64| format!("{} {}", nice(&(&ms * r(p) / metre(u))), speed_name(u, p));
        let a = ans("Average speed", format!("{} in {}", d.say(), duration(&t))).rat(&x).words(format!("{} {name}", about(&x)));
        Ok(rounded(a, &x).step("Speed = distance / time", format!("{} / {} = {} {name}", d.say(), if per == 3600 { format!("{} hours", near(&(&t / r(3600)))) } else { duration(&t) }, nice(&x))).note(format!("That is {}, or {}", if d.u == 0 { other(1, 3600) } else { other(0, 3600) }, other(2, 1))))
    })())
}
fn average_speed(q: &mut Q) -> Out {
    if !q.has(&["average", "overall", "mean speed"]) {
        return None;
    }
    // "average of 60 mph and 40 mph" says nothing of a journey
    let plain = q.has(&["average of", "mean of"]) && !q.has(&["average speed", "trip", "drive", "drove", "back", "return", "there", "distance", "way", "half", "travel", "travels"]);
    let times = q.takes(&["half the time", "half of the time", "half the trip time", "equal times", "same time", "same amount of time", "equal time"]);
    q.takes(&["other half the time", "half the time", "half of the time", "other half of the time"]);
    let f = quantities(q);
    if f.speeds.len() < 2 || !f.clocks.is_empty() {
        return None;
    }
    q.claim("an average speed");
    q.allow(MOVERS);
    q.allow(&["there", "back", "return", "returns", "returning", "way", "round", "overall", "half", "halfway", "then", "for", "way?", "rest", "whole", "total", "mean", "mph", "of", "work", "hill"]);
    let n = f.speeds.len();
    if f.speeds.iter().any(|s| s.v <= r(0)) {
        return Some(Err("Speeds must be greater than 0".into()));
    }
    let (u, per) = (f.speeds[0].u, f.speeds[0].per);
    let to = |v: &Rat| v * r(per) / metre(u);
    let name = speed_name(u, per);
    let list = crate::num::join(&f.speeds.iter().map(|s| s.said.clone()).collect::<Vec<_>>());
    let by_way = |w: &dyn Fn(usize) -> Rat| {
        let d = (0..n).fold(r(0), |a, i| a + w(i));
        let t = (0..n).fold(r(0), |a, i| a + w(i) / &f.speeds[i].v);
        d / t
    };
    let by_time = |t: &dyn Fn(usize) -> Rat| {
        let d = (0..n).fold(r(0), |a, i| a + t(i) * &f.speeds[i].v);
        d / (0..n).fold(r(0), |a, i| a + t(i))
    };
    let same_way = by_way(&|_| r(1));
    let same_time = by_time(&|_| r(1));
    let (v, how, step) = if f.spans.len() == n && f.ways.is_empty() {
        (by_time(&|i| f.spans[i].clone()), "each for the time given", "Total distance / total time")
    } else if f.ways.len() == n && f.spans.is_empty() {
        (by_way(&|i| f.ways[i].metres()), "each over the distance given", "Total distance / total time")
    } else if plain && f.spans.is_empty() && f.ways.is_empty() {
        (same_time.clone(), "as plain numbers", "Add the speeds and divide by how many there are")
    } else if times && f.spans.len() <= 1 && f.ways.is_empty() {
        (same_time.clone(), "each for the same time", "Total distance / total time, which for equal times is the plain average")
    } else if f.spans.is_empty() && f.ways.len() <= 1 {
        (same_way.clone(), "over equal distances", "Average speed = total distance / total time, which for equal distances is the harmonic mean")
    } else {
        return Some(Err("I need a time or a distance for every speed, or none at all for equal distances".into()));
    };
    let x = to(&v);
    let mut a = ans("Average speed", format!("{list}, {how}")).rat(&x).words(format!("{} {name}", nice(&x)));
    a = a.step(step, format!("{} {name}", eq(&x)));
    if how == "as plain numbers" {
        a = a.note("This is also the average speed when each lasts for the same time").alt("If the same distance is covered at each speed", format!("{} {name}", nice(&to(&same_way))));
    }
    if how == "over equal distances" {
        a = a.alt("If each speed lasts for the same time instead of the same distance", format!("{} {name}", nice(&to(&same_time)))).note("More time is spent at the slower speed, so the average is below the midpoint");
    }
    Some(Ok(a))
}
fn two_movers(q: &mut Q) -> Out {
    let meet = q.takes(&["towards each other", "toward each other", "towards one another", "toward one another", "head towards", "towards", "toward", "approach each other"]) | q.takes(&["meet", "pass each other", "collide"]);
    let chase = q.takes(&["catch up", "catches up", "catch", "catches", "overtake", "overtakes", "catch up to", "catch up with"]);
    let part = q.takes(&["opposite directions", "away from each other", "opposite direction"]);
    if !(meet || chase || part) {
        return None;
    }
    // "A at 80 mph leaves 1 hour after B at 60 mph": here the first one named starts last
    let after = (0..q.len()).filter(|&i| q.raw(i) == "after").any(|k| (0..k).any(|i| speed_at(q, i).is_some()) && (k..q.len()).any(|i| speed_at(q, i).is_some()));
    let lead = q.has(&["head start"]);
    let f = quantities(q);
    let [a, b] = f.speeds.as_slice() else { return None };
    q.claim("two moving objects");
    q.allow(MOVERS);
    q.allow(&["b", "follows", "later", "after", "behind", "another", "first", "second", "each", "other", "when", "where", "them", "it", "head", "start", "apart", "same", "opposite", "directions", "direction", "in", "point", "with", "before", "they", "at", "place", "how", "ahead", "approaching", "facing"]);
    if a.v <= r(0) || b.v <= r(0) {
        return Some(Err("Speeds must be greater than 0".into()));
    }
    let start = f.clocks.first().copied();
    let u = a.u;
    let dist = |m: &Rat| format!("{} {}", nice(&(m / metre(u))), LENGTHS[u].1);
    if part && !meet && !chase {
        let sum = &a.v + &b.v;
        return Some(match (f.spans.as_slice(), f.ways.as_slice()) {
            ([t], []) => {
                let d = &sum * t;
                let x = &d / metre(u);
                Ok(ans("Moving apart", format!("{} and {} in opposite directions for {}", a.said, b.said, duration(t))).rat(&x).words(format!("{} apart", dist(&d))).step("The gap grows at the sum of the speeds", format!("{} {}", nice(&(&sum * r(a.per) / metre(u))), speed_name(u, a.per))).step("Multiply by the time", dist(&d)).assume("both start together and keep a steady speed"))
            }
            ([], [d]) => Ok(in_hours(ans("Moving apart", format!("{} and {} in opposite directions until {} apart", a.said, b.said, d.say())), &(d.metres() / &sum)).step("The gap grows at the sum of the speeds", format!("{} {}", nice(&(&sum * r(a.per) / metre(u))), speed_name(u, a.per))).assume("both start together and keep a steady speed")),
            _ => Err("I need either how long they travel or how far apart they end up".into()),
        });
    }
    if chase {
        // Head start: a distance, a time, or two starting times
        let (lead_time, late) = match (f.spans.as_slice(), f.clocks.as_slice()) {
            ([t], []) => (Some(t.clone()), if after || lead && a.v > b.v { a } else { b }),
            ([], [x, y]) => {
                let (g, h) = (gap(*x, *y).0, gap(*y, *x).0);
                if h < g { (Some(h), a) } else { (Some(g), b) }
            }
            _ => (None, b),
        };
        let (slow, fast) = if a.v < b.v { (a, b) } else { (b, a) };
        let head = match (&lead_time, f.ways.as_slice()) { (Some(t), []) => &slow.v * t, (None, [d]) => d.metres(), _ => return Some(Err("I need the head start: a distance, a time, or both starting times".into())) };
        if a.v == b.v || (lead_time.is_some() && late.v < fast.v) {
            return Some(Err("The one behind is not faster, so it never catches up".into()));
        }
        let t = &head / &(&fast.v - &slow.v);
        let mut x = in_hours(ans("Catching up", format!("{} chasing {} that is {} ahead", fast.said, slow.said, dist(&head))), &t).words(format!("{} after the faster one starts", duration(&t)));
        x = x.step("Head start", dist(&head)).step("The gap closes at the difference of the speeds", format!("{} {}", nice(&((&fast.v - &slow.v) * r(fast.per) / metre(fast.u))), speed_name(fast.u, fast.per))).step("Time = head start / closing speed", duration(&t));
        x = x.note(format!("By then the faster one has covered {}", dist(&(&fast.v * &t))));
        if let [first, second] = f.clocks.as_slice() {
            x = arrival(x, if std::ptr::eq(late, a) { *first } else { *second }, &t);
        }
        return Some(Ok(x.assume("both keep a steady speed along the same route")));
    }
    let [d] = f.ways.as_slice() else { return Some(Err("I need the distance between them at the start".into())) };
    if f.clocks.len() > 1 || !f.spans.is_empty() {
        return Some(Err("I can only do this when both start at the same time".into()));
    }
    let t = d.metres() / &(&a.v + &b.v);
    let mut x = in_hours(ans("Meeting point", format!("{} apart, moving towards each other at {} and {}", d.say(), a.said, b.said)), &t);
    x = x.step("The gap closes at the sum of the speeds", format!("{} {}", nice(&((&a.v + &b.v) * r(a.per) / metre(u))), speed_name(u, a.per))).step("Time = distance / closing speed", duration(&t));
    x = x.note(format!("They meet {} from where the first one started", dist(&(&a.v * &t))));
    if let Some(s) = start {
        x = arrival(x, s, &t);
    }
    Some(Ok(x.assume("both start at the same moment and keep a steady speed")))
}
fn pace(q: &mut Q) -> Out {
    if !q.has(&["pace"]) {
        return None;
    }
    let f = quantities(q);
    q.allow(&["pace", "race", "run", "running", "marathon", "minutes", "per", "km", "mile", "and", "my", "average"]);
    let ([d], [t]) = (f.ways.as_slice(), f.spans.as_slice()) else { return None };
    q.claim("a running pace");
    if d.n <= r(0) || t <= &r(0) {
        return Some(Err("Distance and time must be greater than 0".into()));
    }
    let per = |u: usize| t / &(d.metres() / metre(u));
    let show_ = |u: usize| {
        let s = crate::num::round_to(&per(u), 0);
        let s = s.to_i64().unwrap_or(0);
        format!("{}:{:02} per {}", s / 60, s % 60, if u == 0 { "mile" } else { "km" })
    };
    let u = if d.u == 0 { 0 } else { 1 };
    let mut a = ans("Pace", format!("{} in {}", d.say(), duration(t))).words(show_(u));
    a.value = Value::Duration(per(u));
    Some(Ok(a.step("Divide the time by the distance", format!("{} / {}", duration(t), d.say())).alt(if u == 0 { "Per kilometre" } else { "Per mile" }, show_(1 - u)).note("Rounded to the nearest second").note(format!("That is {} km/h or {} mph", nice(&(d.metres() / t * fr(18, 5))), nice(&(d.metres() / t * r(3600) / metre(0)))))))
}
fn together(q: &mut Q) -> Out {
    if !q.takes(&["together", "working together", "work together", "both", "jointly"]) {
        return None;
    }
    let drains = q.find("drains").or_else(|| q.find("drain")).or_else(|| q.find("empties")).or_else(|| q.find("empty"));
    let mut spans = vec![];
    let mut i = 0;
    while i < q.len() {
        if let Some((s, n)) = q.span_at(i) {
            spans.push((s.seconds()?, drains.is_some_and(|d| d < i && !spans.iter().any(|x: &(Rat, bool)| x.1))));
            q.mark(i, n);
            i += n;
        } else {
            i += 1;
        }
    }
    q.allow(&["together", "both", "work", "working", "paint", "paints", "house", "room", "fence", "wall", "fill", "fills", "tank", "pool", "pipe", "pipes", "finish", "finishes", "complete", "completes", "job", "mow", "lawn", "mows", "alone", "task", "build", "another", "one", "take", "takes", "long", "and", "person", "worker", "hose", "tap", "drain", "drains", "empties", "empty", "bath", "bathtub", "clean", "cleans", "same", "other", "while", "b", "c", "x", "y", "tom", "bob", "alice", "john", "mary", "sam", "jane", "ann", "anna", "ben", "second", "first", "machine", "takes", "open", "opened", "are", "if", "time", "do", "does", "full"]);
    if spans.len() < 2 || !q.nums().is_empty() {
        return None;
    }
    q.claim("working together");
    if spans.iter().any(|s| s.0 <= r(0)) {
        return Some(Err("Each time must be greater than 0".into()));
    }
    let rate = spans.iter().fold(r(0), |a, (s, neg)| if *neg { a - s.recip() } else { a + s.recip() });
    if rate <= r(0) {
        return Some(Err("The drain is at least as fast as the filling, so the job is never finished".into()));
    }
    let t = rate.recip();
    let x = in_hours(ans("Working together", format!("one job, done alone in {}", crate::num::join(&spans.iter().map(|(s, n)| format!("{}{}", duration(s), if *n { " (undoing it)" } else { "" })).collect::<Vec<_>>()))), &t);
    Some(Ok(x.step("Add up the share of the job done per hour", format!("{} of the job per hour", (&rate * r(3600)))).step("Turn it over", duration(&t)).assume("everyone keeps their own steady rate when working together")))
}
fn fuel(q: &mut Q) -> Out {
    let (l100, mpg);
    if let Some(v) = q.before(&["mpg", "miles per gallon", "miles / gallon", "miles a gallon"]) {
        (mpg, l100) = (Some(v), None);
    } else {
        (mpg, l100) = (None, q.before(&["l / 100 km", "l / 100km", "liters per 100 km", "litres per 100 km", "l per 100 km"]));
    }
    if mpg.is_none() && l100.is_none() {
        return None;
    }
    let cur = q.cur;
    let price = q.nums().into_iter().find(|&i| q.t[i].cur.is_some());
    let price = price.map(|i| {
        q.mark(i, 1);
        q.val(i)
    });
    let f = quantities(q);
    let [d] = f.ways.as_slice() else { return None };
    q.claim("fuel for a trip");
    q.allow(MOVERS);
    q.allow(&["gas", "gasoline", "petrol", "fuel", "gallon", "gallons", "liter", "litre", "liters", "litres", "/", "per", "cost", "price", "l", "use", "used", "gets", "at", "costs", "mile", "trip"]);
    let (used, unit) = match (&mpg, &l100) {
        (Some(m), _) if m > &r(0) => (d.metres() / metre(0) / m, "gallons"),
        (_, Some(l)) => (d.metres() / r(100_000) * l, "litres"),
        _ => return Some(Err("The fuel economy must be greater than 0".into())),
    };
    let read = format!("{} at {}", d.say(), match (&mpg, &l100) { (Some(m), _) => format!("{} miles per gallon", show(m)), (_, Some(l)) => format!("{} litres per 100 km", show(l)), _ => String::new() });
    Some(Ok(match price {
        Some(p) => ans("Fuel cost", format!("{read}, at {} per {}", money(&p, cur), unit.trim_end_matches('s'))).cash(&(&used * &p), cur).step("Fuel used", format!("{} {unit}", near(&used))).step("Times the price", format!("{} × {} {}", near(&used), show(&p), eq(&(&used * &p)))),
        None => ans("Fuel used", read).rat(&used).words(format!("{} {unit}", nice(&used))).step("Divide the distance by the economy", format!("{} {unit}", eq(&used))),
    }))
}
