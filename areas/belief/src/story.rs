//! Questions told as stories in several sentences: a coin and its flips, a test for an illness, numbered tanks, marked fish.
//! What does not fit one of them completely is left to others: half a story read is a wrong answer.
use crate::read::{call, list, rat, s, share, whole};
use quod_expr::Expr;
use quod_num::Rat;

/// What is asked and what is told before it or behind "given" and "if": the text behind the last number that belongs to the story.
pub fn asked(t: &str) -> (String, String) {
    let t = format!(" {} ", t.replace(['?', '!', ',', ';', ':'], " ").split_whitespace().collect::<Vec<_>>().join(" "));
    const ASKS: &[&str] = &[" how likely ", " how sure ", " how probable ", " how high ", " how many ", " what is ", " what's ", " whats ", " what are ", " what do ", " what can ", " which ", " who ", " where ", " probability ", " chance ", " is it ", " is he ", " is she ", " is this ", " is that ", " is the ", " is my ", " from what "];
    let from = ASKS.iter().filter_map(|w| t.find(w)).min().unwrap_or(0);
    let (told, q) = t.split_at(from);
    match [" given ", " if ", " when ", " knowing ", " after "].iter().filter_map(|w| q.find(w)).min() {
        Some(k) => (q[..k].to_string(), format!("{told} {}", &q[k..])),
        None => (q.to_string(), told.to_string()),
    }
}
fn has(t: &str, words: &[&str]) -> bool {
    words.iter().any(|w| t.contains(w))
}
pub const NOT: &[&str] = &[" not ", "n't ", " without ", " no ", " neither ", " never "];
/// Every number of a text with where it begins and ends. 12% is not one of them.
fn numbers(t: &str) -> Vec<(i64, usize, usize)> {
    let (mut v, mut at) = (vec![], 0);
    for w in t.split(' ') {
        let bare = w.trim_matches(|c: char| !c.is_alphanumeric());
        if let Some(n) = whole(bare).filter(|_| !matches!(bare, "no" | "none" | "one") && !w.contains('%')) { v.push((n, at, at + w.len())) }
        at += w.len() + 1;
    }
    v
}
pub fn read(t: &str) -> Option<Expr> {
    coin(t).or_else(|| ill(t)).or_else(|| tanks(t)).or_else(|| fish(t))
}
/// I flipped a coin 20 times and got 14 heads. Is it biased?
fn coin(t: &str) -> Option<Expr> {
    if !has(t, &["coin"]) || !has(t, &["head", "tail"]) || t.contains('%') { return None }
    let v = numbers(t);
    let [a, b] = v[..] else { return None };
    let side = |x: (i64, usize, usize)| { let r = t[x.2..].trim_start(); if r.starts_with("head") { Some("head") } else if r.starts_with("tail") { Some("tail") } else { None } };
    let many = |x: (i64, usize, usize)| has(t[x.2..].split(' ').nth(1)?, &["time", "flip", "toss", "throw"]).then_some(());
    let (hit, n, face) = match (side(a), side(b), many(a), many(b)) { (Some(f), None, _, Some(())) => (a.0, b.0, f), (None, Some(f), Some(()), _) => (b.0, a.0, f), _ => return None };
    if hit > n { return None }
    let (q, _) = asked(&t[a.2.max(b.2)..]);
    let seen = list(vec![Expr::from(hit), Expr::from(n)]);
    let bayes = has(t, &["bayes", "posterior", "credible", "prior"]);
    if has(&q, &["prior "]) && !has(&q, &["uniform prior", "flat prior"]) || has(&q, NOT) { return None }
    if has(&q, &["next"]) { return has(&q, &[face]).then(|| call("NextShare", vec![seen])).filter(|_| numbers(&q).is_empty()) }
    if has(&q, &["biased", "unfair", "loaded", "rigged"]) && (bayes || has(&q, &["likely", "sure", "probab", "chance"])) { return Some(call("BiasedCoin", vec![seen])) }
    if has(&q, &[" fair"]) && (bayes || has(&q, &["likely", "sure", "probab", "chance"])) { return Some(call("FairShare", vec![seen])) }
    (bayes || has(&q, &["do i know", "can i say", "do we know"])).then(|| call("ShareBelief", vec![seen]))
}
/// An illness has 1 in 1000 people. The test finds 99% of them and is falsely positive for 5%. How likely is it after a positive test?
fn ill(t: &str) -> Option<Expr> {
    if !has(t, &["test", "screening", "scan"]) || !has(t, &["disease", "illness", "infect", "sick", "condition", "virus", "cancer", " ill", "have it", "has it"]) { return None }
    let (mut before, mut finds, mut wrong): (Option<Expr>, Option<Rat>, Option<Rat>) = (None, None, None);
    let mut rest = String::new();
    for c in t.replace(" and ", ", ").replace(" but ", ", ").replace(" with ", ", ").split(['.', ',', ';', '?', ':']).fold(vec![], |mut v: Vec<String>, c| {
        // 0.5% is one number
        match v.last_mut() { Some(l) if l.ends_with(|x: char| x.is_ascii_digit()) && c.starts_with(|x: char| x.is_ascii_digit()) => { l.push('.'); l.push_str(c) } _ => v.push(c.to_string()) }
        v
    }) {
        let c = format!(" {} ", c.trim());
        let Some(x) = amount(&c)? else { rest += &c; continue };
        let one = Rat::one();
        let put = |to: &mut Option<Rat>, x: Rat| to.replace(x).is_none().then_some(());
        let (sick_not, positive) = (has(&c, &["healthy", "not have", "n't have", "without the", "not sick", "not ill", "not infected", "free of"]), has(&c, &["positive"]));
        if has(&c, &["false positive", "false alarm", "falsely positive", "wrongly positive"]) || sick_not && positive { put(&mut wrong, rat(&x))? }
        else if has(&c, &["false negative", "misses"]) { put(&mut finds, &one - &rat(&x))? }
        else if has(&c, &["specific"]) || sick_not && has(&c, &["negative"]) { put(&mut wrong, &one - &rat(&x))? }
        else if has(&c, &["accurate", "accuracy"]) { put(&mut finds, rat(&x))?; put(&mut wrong, &one - &rat(&x))? }
        else if has(&c, &["sensitiv", "detect", "finds", "true positive", "catches", "picks up", "correctly identifies"]) || positive && has(&c, &["have", "has", "sick", "ill ", "infected"]) { put(&mut finds, rat(&x))? }
        else if has(&c, &["affect", "prevalence", " have ", " has ", "suffer", "infected", "people", "population", "carry", "are ill", "are sick"]) && !has(&c, &["test", "negative"]) { if before.replace(x).is_some() { return None } }
        else { return None }
    }
    let (q, told) = asked(&rest);
    let all = format!("{q} {told}");
    if !has(&all, &["positive"]) || has(&all, &["negative", "twice", "second", "two ", "both", "again"]) || has(&all, NOT) || has(&q, &["test positive", "tests positive"]) { return None }
    let results = list(vec![s("positive")]);
    // One of the three numbers is missing, and without it nobody can say
    if before.is_none() && finds.is_none() && wrong.is_none() { return None }
    let (Some(before), Some(finds), Some(wrong)) = (before, finds, wrong) else { return Some(call("BeliefTestNumbers", vec![results])) };
    Some(call("BeliefAfterTests", vec![before, Expr::rat(finds), Expr::rat(&Rat::one() - &wrong), results]))
}
/// The one share of a clause: 99%, 1 in 1000, 1 out of 1000. Nothing inside if there is none; nothing at all if there are two.
fn amount(c: &str) -> Option<Option<Expr>> {
    let w: Vec<&str> = c.split_whitespace().collect();
    let mut v = vec![];
    for k in 0..w.len() {
        if w[k].ends_with('%') { v.push(share(w[k])?) } else if w.get(k + 1) == Some(&"percent") { v.push(share(&format!("{}%", w[k]))?) }
        let by = match (w.get(k + 1), w.get(k + 2)) { (Some(&"in"), _) => k + 2, (Some(&"out"), Some(&"of")) => k + 3, _ => continue };
        if let (Some(_), Some(n)) = (whole(w[k]), w.get(by).filter(|n| whole(n).is_some())) { v.push(share(&format!("{} in {n}", w[k]))?) }
    }
    if v.len() > 1 { return None }
    // A number that is no share, "after 3 days", is not understood here
    if v.is_empty() && !numbers(c).is_empty() { return None }
    Some(v.pop())
}
/// I saw 5 tanks, the highest serial number was 120. How many are there?
fn tanks(t: &str) -> Option<Expr> {
    const MOST: [&str; 5] = ["highest", "largest", "biggest", "maximum", "greatest"];
    if !has(t, &["tank", "serial", "numbered"]) || t.contains('%') || !has(&asked(t).0, &[" how many "]) { return None }
    let v = numbers(t);
    let [a, b] = v[..] else { return None };
    let most = MOST.iter().filter_map(|w| t.find(w)).min()?;
    let (largest, seen) = if most < a.1 { (a, b) } else if most < b.1 { (b, a) } else { return None };
    (largest.0 >= seen.0 && has(t, &["saw", "seen", "captured", "found", "spotted", "observed", "noted"])).then(|| call("TankProblem", vec![Expr::from(largest.0), Expr::from(seen.0)]))
}
/// 100 fish were marked. Later 80 were caught, 16 of them marked. How many are in the lake?
fn fish(t: &str) -> Option<Expr> {
    const MARK: &[&str] = &["mark", "tag", "ringed", "with a ring", "with rings", "banded"];
    if t.contains('%') || !has(&asked(t).0, &[" how many "]) { return None }
    let v = numbers(t);
    let [a, b, c] = v[..] else { return None };
    let (first, second, third) = (&t[..b.1], &t[a.2..c.1], &t[b.2..]);
    let told = |x: &str| asked(x).1;
    let good = has(first, MARK) && has(second, &["caught", "catch", "captur", "later", "netted"]) && has(&told(third), MARK) && !has(&told(third), NOT) && c.0 <= b.0 && c.0 <= a.0;
    good.then(|| call("MarkRecapture", [a, b, c].iter().map(|x| Expr::from(x.0)).collect()))
}

#[cfg(test)]
mod tests {
    use quod_area::fold;
    fn r(t: &str) -> String {
        crate::cause::story(&fold(t)).map_or("-".into(), |e| e.to_string())
    }
    #[test]
    fn stories() {
        for (t, want) in [
            ("I flipped a coin 20 times and got 14 heads. How likely is it that the coin is biased?", "BiasedCoin[{14, 20}]"),
            ("I got 14 heads in 20 flips of a coin. What is the probability that the next flip is heads?", "NextShare[{14, 20}]"),
            ("I got 14 heads in 20 flips of a coin. What is the probability that the next flip is tails?", "-"),
            ("I flip a coin 20 times. What is the probability of 14 heads?", "-"),
            ("A rare disease affects 1 in 1000 people. A test detects it 99% of the time and gives a false positive 5% of the time. How likely is the disease after a positive test?", "BeliefAfterTests[1/1000, 99/100, 19/20, {\"positive\"}]"),
            ("0.5% of people have an illness. The test is 95% accurate. I test positive, what is the chance that I have it?", "BeliefAfterTests[1/200, 19/20, 19/20, {\"positive\"}]"),
            ("A rare disease affects 1 in 1000 people. A test detects it 99% of the time and gives a false positive 5% of the time. How likely is the disease after a negative test?", "-"),
            ("A disease affects 1% of people. A test finds 90% and gives a false positive 5% of the time. How likely is it after two positive tests?", "-"),
            ("A disease affects 1% of people. A test finds 90% and gives a false positive 5% of the time. What is the probability to test positive?", "-"),
            ("A test is 99% accurate. I tested positive. How likely am I ill?", "BeliefTestNumbers[{\"positive\"}]"),
            ("The disease affects 1% of people. A test detects it 90% of the time. I tested positive. How likely is it that I have it?", "BeliefTestNumbers[{\"positive\"}]"),
            ("30% of days are rainy. On 80% of rainy days there are clouds in the morning, on 40% of the other days too. There are clouds this morning, how likely is rain?", "BayesTheorem[3/10, 4/5, 2/5]"),
            ("I saw 5 german tanks, the highest serial number was 120. How many are there?", "TankProblem[120, 5]"),
            ("40% of students are boys. 30% of boys play chess, 10% of the other students do. A student plays chess, how likely is it a boy?", "BayesTheorem[2/5, 3/10, 1/10]"),
            ("40% of students are boys. 30% of boys play chess, 10% of the other students do. What is the chance that a student plays chess?", "-"),
            ("40% of students are boys. 30% of boys play chess, 10% of the other students do. What is the chance that a student plays chess if he is a boy?", "-"),
            ("20% of mails are spam. 50% of spam contains free, 5% of other mails do. A mail does not contain free. Is it spam?", "BayesTheorem[1/5, 1/2, 19/20]"),
            ("20% of mails are spam. 50% of spam contains free, 5% of other mails do. A mail contains free. How likely is it not spam?", "-"),
            ("Machine A makes 60% of the parts and machine B 40%. 1% of A's and 3% of B's are faulty. A part is faulty, which machine made it?", "WhichCause[{3/5, 2/5}, {1/100, 3/100}, {\"machine A\", \"machine B\"}]"),
            ("Machine A makes 60% of the parts and machine B 40%. 1% of A's and 3% of B's are faulty. What is the probability that a part is faulty?", "-"),
            ("Bag A has 3 red 1 blue, bag B has 1 red 3 blue. A green marble is drawn. Which bag is it from?", "-"),
            ("We marked 100 fish, later caught 80 and 16 had marks. How many fish are in the lake?", "MarkRecapture[100, 80, 16]"),
            ("We marked 100 fish, later caught 80 and 16 had no marks. How many fish are in the lake?", "-"),
            ("Tim has 45 marbles, 12 are marked, he gives away 5. How many does he have left?", "-"),
        ] { assert_eq!(r(t), want, "{t}"); }
    }
}
