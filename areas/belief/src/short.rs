//! What people type in a few words: "disease 1% test 99% sensitive 95% specific positive", "coin landed heads 5 times in a row,
//! is it rigged?", "0 of 20 machines failed, how likely does the next one fail?". Every word has to be one that is expected
//! there; one that is not, and the question is left to others.
use crate::read::{call, exact, list, rat, s, share, whole};
use quod_expr::Expr;
use quod_num::Rat;

/// The kinds of question that are read here; the host asks only about texts that have one of these.
pub const SIGNS: &str = "sensitiv&%|specific&%|accura&%|coin&in a row|coin&% prior|coin&prior|coin&biased|coin&fair|coin&rigged|die&loaded|die&rigged|die&fair|die&biased|dice&loaded|next one|risen&tomorrow|upper limit|upper bound|true share|true rate|true proportion|credible interval|better than one that|serial numbers|serial&tank|predict&next|gamma&counts|gamma&data|dirichlet|beta prior|odds&bayes factor|odds&likelihood ratio|average&measurements&prior|mean&measurements&prior";
pub const HEADS: &[&str] = &["BeliefAfterTests", "BiasedCoin", "FairShare", "NextShare", "ShareBelief", "BetterShare", "TankProblem", "NextTriesRange", "CountBelief", "SharesBelief", "BayesOdds", "NormalUpdate"];

fn all_in(all: &str, w: &[&str]) -> bool {
    w.iter().all(|w| all.split(' ').any(|x| x == *w))
}
fn seen(k: i64, n: i64) -> Expr {
    list(vec![Expr::from(k), Expr::from(n)])
}
pub fn read(t: &str) -> Option<Expr> {
    if t.len() > 300 { return None }
    let t = quod_area::fold(t.trim()).replace(['?', '!', ';', ':', '(', ')', '\'', '’'], " ");
    // A comma or a point is a sign of its own, unless it stands inside of a number
    let mut v: Vec<String> = vec![];
    for w in t.split_whitespace() {
        let w = w.trim_end_matches(['.', ',']);
        if w.is_empty() { continue }
        // 10,000 is one number, and 2,1 are two
        if w.contains(',') && !w.split(',').skip(1).all(|p| p.len() == 3 && p.chars().all(|c| c.is_ascii_digit())) { v.extend(w.split(',').map(String::from)) } else { v.push(w.into()) }
    }
    let w: Vec<&str> = v.iter().map(String::as_str).collect();
    tests(&w).or_else(|| coin(&w)).or_else(|| die(&w)).or_else(|| next(&w)).or_else(|| one_share(&w)).or_else(|| two(&w)).or_else(|| tanks(&w)).or_else(|| ahead(&w)).or_else(|| counts(&w)).or_else(|| odds(&w)).or_else(|| average(&w))
}

/// Three shares, each with its name before or behind it, and a result.
fn tests(w: &[&str]) -> Option<Expr> {
    let (mut before, mut finds, mut wrong) = (None, None, None);
    let mut used = vec![false; w.len()];
    let word = |k: Option<usize>| k.and_then(|k| w.get(k)).copied().unwrap_or("");
    for k in 0..w.len() {
        let (x, n) = if w[k].ends_with('%') { (share(w[k])?, 1) } else if word(Some(k + 1)) == "in" && whole(w[k]).is_some() && whole(word(Some(k + 2))).is_some() { (share(&format!("{} in {}", w[k], word(Some(k + 2))))?, 3) } else { continue };
        used[k..k + n].fill(true);
        // "sensitivity of 90%" or "90% sensitive": a name before that no other share has taken comes first
        let mut j = k;
        while j > 0 && matches!(w[j - 1], "of" | "is" | "=" | "rate" | "a") && !used[j - 1] { j -= 1 }
        let named = |a: usize, t: &str| !used.get(a).copied().unwrap_or(true) && ["sensitiv", "specific", "prevalence", "accura"].iter().any(|s| t.starts_with(s));
        let near = [j.checked_sub(1), Some(k + n)].into_iter().flatten().find(|a| named(*a, word(Some(*a))));
        let own = near.is_some_and(|a| a < k);
        // "false positive rate 5%", "5% false positives"
        let false_at = |a: usize| word(Some(a)) == "false" && word(Some(a + 1)).starts_with("positive");
        if let Some(a) = [j.checked_sub(2), Some(k + n)].into_iter().flatten().find(|a| !own && false_at(*a) && !used[*a]) { used[a..a + 2].fill(true); if wrong.replace(rat(&x)).is_some() { return None } continue }
        let one = Rat::one();
        match near {
            Some(a) => {
                let t = w[a];
                used[a] = true;
                let old = if t.starts_with("sens") { finds.replace(rat(&x)) } else if t.starts_with("spec") { wrong.replace(&one - &rat(&x)) } else if t.starts_with("prev") { before.replace(x).map(|b| rat(&b)) } else { if wrong.replace(&one - &rat(&x)).is_some() { return None } finds.replace(rat(&x)) };
                if old.is_some() { return None }
            }
            None => if before.replace(x).is_some() { return None },
        }
    }
    let (before, finds, wrong) = (before?, finds?, wrong?);
    let rest: Vec<&str> = w.iter().zip(&used).filter(|u| !*u.1).map(|u| *u.0).collect();
    let has = |x: &str| rest.contains(&x);
    let many = |x: &str| rest.iter().filter(|w| **w == x || w.strip_suffix('s') == Some(x)).count();
    if many("positive") + many("negative") != 1 { return None }
    let twice = has("twice") || has("two") || has("both");
    // A test itself, a question whether one is ill, and nothing that turns it round
    const PLAIN: &str = "a an the my i am is was were are of for if and with test tests tested testing medical screening scan mammogram disease illness infected ill sick cancer condition virus infection it they have has had do does people population persons positive positives negative negatives result results twice two both times in row independent independently each other how likely what chance probability that anyway still really actually after when given prevalence rate base prior came back one person some this suffer affects percent true at all then";
    if !all_in(PLAIN, &rest) || !["test", "tests", "tested", "screening", "scan", "mammogram", "disease"].iter().any(|x| has(x)) { return None }
    let r = s(if many("positive") == 1 { "positive" } else { "negative" });
    Some(call("BeliefAfterTests", vec![before, Expr::rat(finds), Expr::rat(&Rat::one() - &wrong), list(vec![r; if twice { 2 } else { 1 }])]))
}
/// With every share equally likely before: said in full, so that the page can say it in words.
fn share_of(e: Expr) -> Expr {
    call("ShareBelief", vec![e, list(vec![Expr::from(1), Expr::from(1)])])
}
/// "K of N" in this place.
fn of(w: &[&str], k: usize) -> Option<(i64, i64)> {
    let (a, b) = (whole(w.get(k)?)?, whole(w.get(k + 2)?)?);
    matches!(w[k + 1], "of" | "/").then_some((a, b))
}
/// The one place with "K of N", and the words around it.
fn lone<'a>(w: &[&'a str]) -> Option<((i64, i64), Vec<&'a str>)> {
    let k = (0..w.len()).find(|k| of(w, *k).is_some())?;
    let rest: Vec<&str> = w[..k].iter().chain(&w[k + 3..]).copied().collect();
    // Another number would say something that is not used
    if rest.iter().any(|x| x.chars().any(|c| c.is_ascii_digit()) || crate::story::NOT.iter().any(|n| n.trim() == *x)) { return None }
    Some((of(w, k)?, rest))
}
const RIGGED: [&str; 5] = ["biased", "rigged", "loaded", "unfair", "fake"];
fn coin(w: &[&str]) -> Option<Expr> {
    if !w.contains(&"coin") { return None }
    let rigged = w.iter().any(|x| RIGGED.contains(x));
    if !rigged && !w.contains(&"fair") { return None }
    const PLAIN: &str = "a an the my this i got get is it that be likely probability chance how sure can does was if after when given with coin landed lands came up shows showed gave heads head tails tail times in row time out of biased rigged loaded unfair fake fair really still prior probably what are odds flipped tossed threw and";
    // "prior 50%" is that of the biased coin, or of the fair one if that is asked for
    let p = w.iter().position(|x| *x == "prior").and_then(|k| [Some(k + 1), k.checked_sub(1)].into_iter().flatten().find(|j| w.get(*j).is_some_and(|x| x.ends_with('%'))));
    let first = match p { Some(j) => Some(rat(&share(w[j])?)), None => None };
    let w: Vec<&str> = w.iter().enumerate().filter(|(j, _)| Some(*j) != p).map(|x| *x.1).collect();
    let heads = w.iter().any(|x| x.starts_with("head"));
    if heads == w.iter().any(|x| x.starts_with("tail")) { return None }
    let e = if let Some(j) = (0..w.len()).find(|j| w.get(j + 1..j + 5) == Some(&["times", "in", "a", "row"][..]) || w.get(j + 1..j + 4) == Some(&["in", "a", "row"][..])) {
        let n = whole(w[j])?;
        let rest: Vec<&str> = w[..j].iter().chain(&w[j + 1..]).copied().collect();
        if !all_in(PLAIN, &rest) || n < 1 { return None }
        seen(n, n)
    } else {
        let ((a, b), rest) = lone(&w)?;
        if !all_in(PLAIN, &rest) { return None }
        // More heads than flips: the entry says what is wrong with that
        if a > b { return Some(share_of(seen(a, b))) }
        // "9 heads of 10, is it fair" without a word of chance is the test of the area for tests
        if first.is_none() && !w.iter().any(|x| matches!(*x, "likely" | "probability" | "chance" | "sure" | "odds" | "probably")) { return None }
        seen(a, b)
    };
    let fair = first.map(|p| if rigged { &Rat::one() - &p } else { p });
    Some(call("FairShare", vec![e, Expr::frac(1, 2), fair.map_or(Expr::frac(1, 2), Expr::rat)]))
}
/// "I got 0 sixes in 20 rolls. Is my die loaded?"
fn die(w: &[&str]) -> Option<Expr> {
    if !w.iter().any(|x| matches!(*x, "die" | "dice")) || !w.iter().any(|x| RIGGED.contains(x) || *x == "fair") { return None }
    let k = (1..w.len()).find(|k| matches!(w[*k], "ones" | "twos" | "threes" | "fours" | "fives" | "sixes" | "six" | "one"))?;
    let (a, n) = (whole(w[k - 1])?, whole(w.get(k + 2)?)?);
    if !matches!(w[k + 1], "in" | "of" | "out") || a > n { return None }
    let rest: Vec<&str> = w[..k - 1].iter().chain(&w[k + 3..]).copied().collect();
    all_in("i got have rolled threw my the a is it that this die dice rolls throws times loaded rigged biased unfair fake fair how likely probability chance with six-sided", &rest).then(|| call("FairShare", vec![seen(a, n), Expr::frac(1, 6)]))
}
/// "0 of 20 machines failed. How likely does the next one fail?" The same word has to come again.
fn next(w: &[&str]) -> Option<Expr> {
    if w.contains(&"risen") && w.contains(&"tomorrow") && w.contains(&"sun") {
        let k = (0..w.len()).find(|k| whole(w[*k]).is_some())?;
        let rest: Vec<&str> = w[..k].iter().chain(&w[k + 1..]).copied().collect();
        let n = whole(w[k])?;
        return all_in("the sun has risen days times mornings in a row how sure likely is it tomorrow that will rise rises again what probability chance can i be every day so far", &rest).then(|| call("NextShare", vec![seen(n, n)]))
    }
    let at = w.windows(2).position(|p| p == ["next", "one"])?;
    let k = (0..at).find(|k| of(w, *k).is_some())?;
    let (a, n) = of(w, k)?;
    let told: Vec<&str> = w[k + 3..at].to_vec();
    let q = told.iter().position(|x| matches!(*x, "how" | "what"))?;
    let (did, ask) = told.split_at(q);
    let stem = |x: &str| x.trim_end_matches("ed").trim_end_matches('s').to_string();
    let verb = did.last()?;
    let last: Vec<&str> = w[at + 2..].to_vec();
    let [.., again] = last[..] else { return None };
    let good = a <= n && did.len() < 4 && !did.iter().any(|x| crate::story::NOT.iter().any(|n| n.trim() == *x)) && verb.len() > 3 && stem(verb) == stem(again) && all_in("how likely does is it that the what chance probability will of", ask) && all_in("will does", &last[..last.len() - 1]) && k < 3 && all_in("the last only", &w[..k]);
    good.then(|| call("NextShare", vec![seen(a, n)]))
}
fn one_share(w: &[&str]) -> Option<Expr> {
    let text = w.join(" ");
    let asks = ["upper limit", "upper bound", "true share", "true rate", "true proportion", "credible interval"].iter().any(|x| text.contains(x));
    if !asks { return None }
    const PLAIN: &str = "the a an what is are was were all only of my our in trials tests tries runs flights launches flips attempts failures failure failed errors accidents defects upper limit bound true share rate proportion 95% credible interval bayesian how many high can be for on with to patients customers people users visitors seeds plants eggs games shots parts machines products satisfied cured healed happy worked passed defective broken faulty well recovered responded clicked bought said yes voted successes heads treated and";
    // "no failures in 100 trials"
    let (e, rest) = if let Some(k) = (0..w.len()).find(|k| whole(w[*k]).is_some() && w.get(k + 2) == Some(&"in") && w.get(k + 3).is_some_and(|x| whole(x).is_some())) {
        (seen(whole(w[k])?, whole(w[k + 3])?), w[..k].iter().chain(&w[k + 1..k + 3]).chain(&w[k + 4..]).copied().collect::<Vec<_>>())
    } else { let w: Vec<&str> = w.iter().copied().filter(|x| *x != "95%").collect(); let ((a, n), r) = lone(&w)?; (seen(a, n), r) };
    all_in(PLAIN, &rest).then(|| share_of(e)).filter(|e| crate::read::is_seen(&e.args()[0]))
}
/// "is a drug that helped 14 of 20 better than one that helped 9 of 20": the first is A.
fn two(w: &[&str]) -> Option<Expr> {
    let k = w.windows(4).position(|p| p == ["better", "than", "one", "that"])?;
    let (a, b) = (&w[..k], &w[k + 4..]);
    let ([first @ .., _, _, _], [verb, _, _, _]) = (a, b) else { return None };
    let ((p, m), (q, n)) = (of(a, a.len() - 3)?, of(b, 1)?);
    let good = first.last() == Some(verb) && first.len() < 7 && first.contains(&"that") && first.first() == Some(&"is") && !first.iter().any(|x| crate::story::NOT.iter().any(|n| n.trim() == *x)) && matches!(*verb, "helped" | "worked" | "cured" | "healed" | "converted" | "sold" | "won" | "hit" | "passed" | "succeeded");
    (good && p <= m && q <= n).then(|| call("BetterShare", vec![list(vec![seen(p, m), seen(q, n)])]))
}
fn tanks(w: &[&str]) -> Option<Expr> {
    if !w.iter().any(|x| x.starts_with("tank")) { return None }
    let v: Vec<i64> = w.iter().filter_map(|x| whole(x)).collect();
    let rest: Vec<&str> = w.iter().copied().filter(|x| whole(x).is_none()).collect();
    let mut one = v.clone();
    one.sort_unstable();
    one.dedup();
    let good = v.len() > 1 && one.len() == v.len() && one[0] > 0 && (rest.contains(&"serial") || rest.contains(&"numbers")) && all_in("german tank problem tanks serial numbers with the and seen saw observed captured i we how many are there have were", &rest);
    // "4 seen, largest 60" is another form
    good.then(|| call("TankProblem", vec![Expr::from(*one.last().unwrap_or(&1)), Expr::from(v.len() as i64)]))
}
/// "predict number of successes in next 10 trials after 7 of 10".
fn ahead(w: &[&str]) -> Option<Expr> {
    if w.first() != Some(&"predict") { return None }
    let k = w.iter().position(|x| *x == "next")?;
    let m = whole(w.get(k + 1)?)?;
    let j = (k + 2..w.len()).find(|j| of(w, *j).is_some())?;
    let (a, n) = of(w, j)?;
    let rest: Vec<&str> = w[..k].iter().chain(&w[k + 2..j]).chain(&w[j + 3..]).copied().collect();
    (a <= n && all_in("predict the number of successes heads hits wins in how many trials tries flips shots games after given with from seeing succeed", &rest)).then(|| call("NextTriesRange", vec![seen(a, n), Expr::from(m)]))
}
/// "posterior poisson gamma(2,1) counts 3 4 5", "dirichlet prior 1 1 1 counts 5 3 2", "beta prior 1,1 7 of 10".
fn counts(w: &[&str]) -> Option<Expr> {
    if let ["beta", "prior", a, b, rest @ ..] = w {
        let ((k, n), rest) = lone(rest)?;
        let (a, b) = (exact(a)?, exact(b)?);
        return (rest.iter().all(|x| matches!(*x, "and" | "data" | "successes" | "heads" | "seen")) && k <= n && a > Rat::zero() && b > Rat::zero()).then(|| call("ShareBelief", vec![seen(k, n), list(vec![Expr::rat(a), Expr::rat(b)])]))
    }
    let k = w.iter().position(|x| *x == "counts" || *x == "data")?;
    let v: Vec<Expr> = w[k + 1..].iter().filter(|x| **x != "and").map(|x| whole(x).map(Expr::from)).collect::<Option<_>>()?;
    let p: Vec<Expr> = w[..k].iter().filter_map(|x| exact(x)).map(Expr::rat).collect();
    let rest: Vec<&str> = w[..k].iter().copied().filter(|x| exact(x).is_none()).collect();
    if v.is_empty() || !all_in("posterior bayesian update poisson gamma dirichlet prior multinomial with and the of for a rate", &rest) { return None }
    if rest.contains(&"gamma") && p.len() == 2 { return Some(call("CountBelief", vec![list(v), list(p)])) }
    (rest.contains(&"dirichlet") && p.len() == v.len() && v.len() > 1).then(|| call("SharesBelief", vec![list(v), list(p)]))
}
/// "odds 1 to 4 bayes factor 10": one for, four against.
fn odds(w: &[&str]) -> Option<Expr> {
    let w: Vec<&str> = w.iter().copied().filter(|x| !matches!(*x, "prior" | "of" | "are" | "is" | "and" | "with" | "a" | "the")).collect();
    let ["odds", a, "to" | "against", b, "bayes" | "likelihood", "factor" | "ratio", f] = w[..] else { return None };
    let (a, b, f) = (exact(a)?, exact(b)?, exact(f)?);
    let all = &a + &b;
    if a.is_neg() || b.is_neg() || all.is_zero() || f.is_neg() { return None }
    Some(call("BayesOdds", vec![Expr::rat(&a / &all), Expr::rat(f)]))
}
/// "posterior mean for average 5.2 from 10 measurements with sd 1, prior normal 5 sd 2".
fn average(w: &[&str]) -> Option<Expr> {
    let w: Vec<&str> = w.iter().copied().filter(|x| !matches!(*x, "posterior" | "for" | "with" | "a" | "an" | "the" | "and" | "normal" | "of" | "bayesian" | "each")).collect();
    let w = if w.first() == Some(&"mean") && w.get(1).is_some_and(|x| matches!(*x, "average" | "mean")) { &w[1..] } else { &w[..] };
    let ["average" | "mean", m, "from", n, "measurements" | "values" | "observations", "sd", e, "prior", rest @ ..] = w else { return None };
    let (p, d) = match rest { [p, "sd", d] | ["mean", p, "sd", d] => (p, d), _ => return None };
    let (m, e, p, d, n) = (exact(m)?, exact(e)?, exact(p)?, exact(d)?, whole(n)?);
    if n < 1 || e <= Rat::zero() || d <= Rat::zero() { return None }
    Some(call("NormalUpdate", vec![list(vec![Expr::rat(p), Expr::rat(d)]), list(vec![Expr::rat(m), if n == 1 { Expr::rat(e) } else { Expr::real(e.to_f64() / (n as f64).sqrt()) }])]))
}

#[cfg(test)]
mod tests {
    #[test]
    fn short_questions() {
        let r = |t: &str| super::read(t).map_or("-".into(), |e| e.to_string());
        for (t, want) in [
            ("disease 1% test 99% sensitive 95% specific positive", "BeliefAfterTests[1/100, 99/100, 19/20, {\"positive\"}]"),
            ("disease 0% test 99% sensitive 95% specific positive", "BeliefAfterTests[0, 99/100, 19/20, {\"positive\"}]"),
            ("My test was negative. 2% are infected, sensitivity 80%, specificity 98%. Am I infected anyway?", "BeliefAfterTests[1/50, 4/5, 49/50, {\"negative\"}]"),
            ("I tested positive twice, prevalence 1%, sensitivity 90%, specificity 95%, independent", "BeliefAfterTests[1/100, 9/10, 19/20, {\"positive\", \"positive\"}]"),
            ("is my positive mammogram cancer? 1% have it, 80% sensitivity, 9.6% false positives", "BeliefAfterTests[1/100, 4/5, 113/125, {\"positive\"}]"),
            ("test 99% sensitive 95% specific positive", "-"),
            ("disease 1% test 99% sensitive 95% specific positive 7", "-"),
            ("disease 1% test 99% sensitive 95% specific, chance to test positive without the disease", "-"),
            ("disease 1% test 99% sensitive 95% specific, positive then negative", "-"),
            ("My coin landed heads 5 times in a row, is it rigged?", "FairShare[{5, 5}, 1/2, 1/2]"),
            ("12 of 10 heads, is the coin fair", "ShareBelief[{12, 10}, {1, 1}]"),
            ("probability that the coin is biased if it was heads 8 of 10 times, prior 50%", "FairShare[{8, 10}, 1/2, 1/2]"),
            ("probability that the coin is biased if it was heads 8 of 10 times, prior 10%", "FairShare[{8, 10}, 1/2, 9/10]"),
            ("heads 8 of 10 times and tails 2, is the coin fair, prior 50%", "-"),
            ("I got 0 sixes in 20 rolls. Is my die loaded?", "FairShare[{0, 20}, 1/6]"),
            ("0 of 20 machines failed. How likely does the next one fail?", "NextShare[{0, 20}]"),
            ("0 of 20 machines failed. How likely does the next one work?", "-"),
            ("3 of 20 machines did not fail. How likely does the next one fail?", "-"),
            ("The sun has risen 10000 days in a row, how sure is it tomorrow", "NextShare[{10000, 10000}]"),
            ("no failures in 100 trials what is the upper limit", "ShareBelief[{0, 100}, {1, 1}]"),
            ("all 10 of 10 customers were satisfied. What is the true share?", "ShareBelief[{10, 10}, {1, 1}]"),
            ("3 of 10 customers were not satisfied. What is the true share?", "-"),
            ("how many patients cured 15 of 15, 95% credible interval", "ShareBelief[{15, 15}, {1, 1}]"),
            ("is a drug that helped 14 of 20 better than one that helped 9 of 20", "BetterShare[{{14, 20}, {9, 20}}]"),
            ("is a drug that helped 14 of 20 better than one that killed 9 of 20", "-"),
            ("german tank problem serial numbers 19 40 42 60", "TankProblem[60, 4]"),
            ("german tank problem serial numbers 19 40 40 60", "-"),
            ("predict number of successes in next 10 trials after 7 of 10", "NextTriesRange[{7, 10}, 10]"),
            ("posterior poisson gamma(2,1) counts 3 4 5", "CountBelief[{3, 4, 5}, {2, 1}]"),
            ("beta prior 1,1 7 of 10", "ShareBelief[{7, 10}, {1, 1}]"),
            ("beta prior 1/2 1/2 7 of 10", "ShareBelief[{7, 10}, {1/2, 1/2}]"),
            ("dirichlet prior 1 1 1 counts 5 3 2", "SharesBelief[{5, 3, 2}, {1, 1, 1}]"),
            ("dirichlet prior 1 1 counts 5 3 2", "-"),
            ("odds 1 to 4 bayes factor 10", "BayesOdds[1/5, 10]"),
            ("posterior mean for average 5.2 from 100 measurements with sd 1 prior normal 5 sd 2", "NormalUpdate[{5, 2}, {26/5, 0.1}]"),
        ] { assert_eq!(r(t), want, "{t}"); }
    }
}
