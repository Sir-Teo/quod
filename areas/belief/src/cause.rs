//! Which of several explanations is behind what was seen: Bayes' theorem in fractions, tests one after the other, and stories.
use crate::read::*;
use crate::story::{asked, NOT};
use quod_area::draw::Picture;
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// P(A | B) from P(A), P(B | A) and P(B | not A).
pub fn theorem(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, hit, other] = [0, 1, 2].map(|k| rat(&a[k]));
    let one = Rat::one();
    cx.spend(100)?;
    let (with, without) = (&p * &hit, &(&one - &p) * &other);
    let all = &with + &without;
    if all.is_zero() { return cx.refuse(No::Undefined, "With these numbers B never happens, so nothing can be learned from it") }
    let r = &with / &all;
    cx.step("BayesBoth", s("A and B together"), Expr::rat(with.clone()));
    cx.step("BayesOther", s("B without A"), Expr::rat(without));
    cx.step("BayesShare", s("the part of all B that has A"), Expr::rat(r.clone()));
    let part = |x: &Rat| { let v = (x * &Rat::from(1000)).to_f64(); let t = format!("{v:.1}"); t.trim_end_matches(".0").to_string() };
    cx.note(say!("Of 1,000 cases B happens in {all}, and in {with} of these A is true", all = part(&all), with = part(&with)));
    if let Some(back) = Some(&one - &all).filter(|x| !x.is_zero()) { cx.note(say!("Where B does not happen, A is still true with a chance of {q}", q = percent((&(&p * &(&one - &hit)) / &back).to_f64()))); }
    Ok(Out::Done(Expr::rat(r)))
}
/// P(A | B) from P(B | A), P(A) and P(B).
pub fn inverse(cx: &mut Cx, a: &[Expr]) -> R {
    let [hit, p, q] = [0, 1, 2].map(|k| rat(&a[k]));
    cx.spend(100)?;
    if q.is_zero() { return cx.refuse(No::Undefined, "B never happens, so there is no chance of A given B") }
    let both = &hit * &p;
    if both > q { return cx.refuse(No::Input, say!("These numbers contradict each other: A and B together would have the chance {x}, more than B alone", x = percent(both.to_f64()))) }
    if &(&Rat::one() - &p) + &both < q { return cx.refuse(No::Input, "These numbers contradict each other: B would happen without A more often than there are cases without A") }
    Ok(Out::Done(Expr::rat(&both / &q)))
}
/// Names, chances before, and how often each explanation leads to what was seen.
struct Causes {
    names: Vec<String>,
    first: Vec<Rat>,
    after: Vec<Rat>,
}
fn causes(cx: &mut Cx, a: &[Expr]) -> R<Causes> {
    let all = |e: &Expr| (0..e.len()).map(|k| rat(&at(e, k))).collect::<Vec<_>>();
    let (first, hit) = (all(&a[0]), all(&a[1]));
    if first.len() != hit.len() { return cx.refuse(No::Input, say!("There are {a} chances from before and {b} for what was seen. Each explanation needs one of both", a = first.len(), b = hit.len())) }
    cx.spend(1000 * first.len() as u64)?;
    let sum = first.iter().fold(Rat::zero(), |t, x| &t + x);
    if (sum.to_f64() - 1.0).abs() > 1e-9 { return cx.refuse(No::Input, say!("The chances before have to add up to 100%, and these give {x}. If an explanation is missing, add it", x = percent_over(sum.to_f64()))) }
    let both: Vec<Rat> = first.iter().zip(&hit).map(|(p, h)| p * h).collect();
    let all = both.iter().fold(Rat::zero(), |t, x| &t + x);
    if all.is_zero() { return cx.refuse(No::Undefined, "None of these explanations can lead to what was seen") }
    let names = a.get(2).filter(|n| n.is_list() && n.len() == first.len() && !n.is_empty()).map(|n| n.args().iter().map(|n| n.as_str().map_or(n.to_string(), String::from)).collect()).unwrap_or_else(|| (1..=first.len()).map(|k| format!("number {k}")).collect());
    if a.get(2).is_some_and(|n| n.is_list() && !n.is_empty() && n.len() != first.len()) { return cx.refuse(No::Input, "Give as many names as there are explanations") }
    Ok(Causes { names, after: both.iter().map(|b| b / &all).collect(), first })
}
fn percent_over(x: f64) -> String {
    format!("{}%", quod_area::forms::figure(100.0 * x))
}
pub fn which(cx: &mut Cx, a: &[Expr]) -> R {
    let c = causes(cx, a)?;
    let k = (0..c.after.len()).fold(0, |b, k| if c.after[k] > c.after[b] { k } else { b });
    cx.note(say!("Likeliest is {name} with {p}. Before anything was seen it had {q}", name = c.names[k].clone(), p = percent(c.after[k].to_f64()), q = percent(c.first[k].to_f64())));
    cx.note("The chance of each explanation is what it was before, times how often it leads to what was seen, and all of them together are made 100% again");
    Ok(Out::Done(list(c.names.iter().zip(&c.after).map(|(n, p)| rule(n, Expr::rat(p.clone()))).collect())))
}
pub fn which_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let c = causes(cx, a)?;
    let n = c.names.len();
    if n > 12 { return cx.refuse(No::Unsupported, "More than 12 explanations do not fit into this picture") }
    let high = 14.0 * n as f64 + 12.0;
    let most = c.first.iter().chain(&c.after).map(Rat::to_f64).fold(0.0, f64::max);
    let mut d = Picture::new([0.0, 100.0], [0.0, high]);
    d = crate::share::legend(crate::share::legend(d, [30.0, high - 6.0], "series2", "before"), [52.0, high - 6.0], "series1", "after");
    for (k, name) in c.names.iter().enumerate() {
        let y = high - 12.0 - 14.0 * k as f64;
        d = d.text([27.0, y - 6.5], name.clone(), "ink", -1);
        for (j, (v, colour)) in [(&c.first[k], "series2"), (&c.after[k], "series1")].into_iter().enumerate() {
            let (v, top) = (v.to_f64(), y - 5.2 * j as f64);
            let r = 30.0 + 54.0 * v / most;
            d = d.area([[30.0, top], [r, top], [r, top - 4.4], [30.0, top - 4.4]], colour).text([r + 1.5, top - 3.6], percent(v), "ink", 1);
        }
    }
    let words: Vec<String> = c.names.iter().zip(c.first.iter().zip(&c.after)).map(|(n, (p, q))| format!("{n} from {} to {}", percent(p.to_f64()), percent(q.to_f64()))).collect();
    Ok(Out::Done(d.say(say!("How the chances move with what was seen: {all}", all = words.join(", "))).done()))
}
/// Is one bag as likely as the other before the draw? The names and what is in them come from the text.
pub fn bags(cx: &mut Cx, a: &[Expr]) -> R {
    let mut hit = vec![];
    for b in a[1].args() {
        let v: Vec<i64> = b.args().iter().filter_map(Expr::as_i64).collect();
        let [k, n] = v[..] else { return cx.refuse(No::Input, "For each bag two whole numbers are needed: how many of that colour, and how many together. Such as {{3, 4}, {1, 4}}") };
        if n < 1 || k > n { return cx.refuse(No::Input, "A bag needs something in it") }
        hit.push(Expr::frac(k, n));
    }
    let n = a[0].len() as i64;
    if hit.len() as i64 != n { return cx.refuse(No::Input, "Give as many names as there are bags") }
    cx.note("Nothing was said about how the bag was chosen, so each is taken to be equally likely");
    which(cx, &[list(vec![Expr::frac(1, n); n as usize]), list(hit), a[0].clone()])
}

// ---------- one test after the other ----------
pub fn tests(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, hit, clear] = [0, 1, 2].map(|k| rat(&a[k]));
    let one = Rat::one();
    cx.spend(20_000)?;
    let mut now = p.clone();
    let mut rows = vec![("before any test".to_string(), Expr::rat(p.clone()))];
    for (k, r) in a[3].args().iter().enumerate() {
        let yes = r.as_str() == Some("positive");
        let (with, without) = if yes { (hit.clone(), &one - &clear) } else { (&one - &hit, clear.clone()) };
        let both = &now * &with;
        let all = &both + &(&(&one - &now) * &without);
        if all.is_zero() { return cx.refuse(No::Undefined, say!("With these numbers test {k} can never be {r}", k = k + 1, r = r.clone())) }
        let new = &both / &all;
        cx.step("TestAfterTest", s(format!("test {} {}: {} is the new beginning", k + 1, r.as_str().unwrap_or(""), percent(now.to_f64()))), s(percent(new.to_f64())));
        now = new;
        rows.push((format!("after test {}, {}", k + 1, r.as_str().unwrap_or("")), Expr::rat(now.clone())));
    }
    if p.is_zero() || p.is_one() { cx.note("Whoever is certain before stays certain: a chance of 0% or 100% cannot be moved by any test") }
    if a[3].len() > 1 { cx.note("The answer after one test is the beginning for the next one") }
    if a[3].len() > 1 { cx.note("This holds if the tests err independently of each other. If the same thing can fool both of them, as when the same test is done twice on the same sample, a second result says less than this") }
    cx.note("It is arithmetic with the numbers that were given, for somebody like everybody else in the group, and it says nothing about a single person. What a result means for somebody is a matter for a doctor who knows them");
    Ok(Out::Done(list(rows.into_iter().map(|(n, v)| rule(&n, v)).collect())))
}
/// "I have a cough. Do I have covid?"
pub fn no_diagnosis(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(1)?;
    cx.refuse(No::Unsupported, "This cannot be worked out, and nothing here is a diagnosis: whether somebody is ill is a question for a doctor. What can be calculated is what a test result means for a whole group, if it is known how common the illness is, how much the test finds and how much it clears, as in: positive test, prevalence 1%, sensitivity 90%, specificity 91%")
}
/// Nobody ever knows that a coin is fair; how near one gets with so many flips.
pub fn flips(cx: &mut Cx, a: &[Expr]) -> R {
    let m = num(&a[0]).unwrap_or(0.0);
    if !(0.0001..=0.4).contains(&m) { return cx.refuse(No::Input, "How near it is to be known is a share between 0.01% and 40%, such as 5%") }
    cx.spend(100)?;
    cx.rests_on(quod_area::Basis::Machine);
    let z = quod_area::tails::normal_place(0.025);
    cx.note(say!("Never for certain: a coin with 50.001% heads looks the same. After so many flips the share of heads is known to {m} up or down with a chance of 95%", m = percent(m)));
    cx.note("Half as far takes four times as many flips. Counted with the bell curve for a share near one half");
    Ok(Out::Done(Expr::from((z / (2.0 * m)).powi(2).ceil() as i64)))
}
/// Without three numbers nobody can say what a result means, and this says which.
pub fn numbers(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(1)?;
    Ok(Out::Done(s("The result alone does not say it. For this three numbers are needed: how common it is, how much the test finds and how much it clears. For example: two positive tests, prevalence 1%, sensitivity 90%, specificity 91%. What a result means for a person is a matter for a doctor")))
}
/// Odds times factor.
pub fn odds(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, f) = (rat(&a[0]), rat(&a[1]));
    cx.spend(50)?;
    if f.is_neg() { return cx.refuse(No::Input, "A Bayes factor is never negative") }
    let one = Rat::one();
    let with = &p * &f;
    let all = &with + &(&one - &p);
    if all.is_zero() { return cx.refuse(No::Undefined, "What was certain cannot be moved by a factor of 0") }
    let r = &with / &all;
    if !p.is_zero() && !p.is_one() && !f.is_zero() {
        let odds = |x: &Rat| { let o = x / &(&one - x); if o.is_int() { format!("{} to 1", o.num()) } else if o.recip().is_int() { format!("1 to {}", o.recip().num()) } else { format!("{} to {}", o.num(), o.den()) } };
        cx.note(say!("As odds: {a} becomes {b}", a = odds(&p), b = odds(&r)));
    }
    Ok(Out::Done(Expr::rat(r)))
}
pub fn is_factor(e: &Expr) -> bool {
    e.is_number() && num(e).is_some_and(|x| x >= 0.0)
}
pub fn factor(t: &str) -> Option<Expr> {
    Some(Expr::rat(exact(t.trim().trim_start_matches("of ").trim_start_matches("= "))?)).filter(is_factor)
}

// ---------- stories ----------
/// Every percentage of a text, or "1 in 100", with the words before it since the last one and those behind it.
fn percents(t: &str) -> Vec<(Rat, usize, usize)> {
    let (b, mut v, mut k) = (t.as_bytes(), vec![], 0);
    while k < b.len() {
        let from = k;
        while k < b.len() && (b[k].is_ascii_digit() || b[k] == b'.' && b.get(k + 1).is_some_and(u8::is_ascii_digit)) { k += 1; }
        if k > from {
            let rest = &t[k..];
            let more = ["%", " %", " percent", " per cent"].iter().find(|w| rest.starts_with(**w)).map(|w| w.len());
            if let (Some(m), Some(x)) = (more, exact(&t[from..k])) { v.push((&x / &Rat::from(100), from, k + m)); k += m; }
        } else { k += 1; }
    }
    v
}
/// A question told as a story: bags with marbles, machines with faulty parts, mail that is spam, and those of `story`. What does
/// not fit one of the shapes completely is left to others.
pub fn story(t: &str) -> Option<Expr> {
    if t.len() > 600 { return None }
    let t = fold(t.trim()).replace(['\n', '\r'], " ");
    draw(&t).or_else(|| machines(&t)).or_else(|| groups(&t)).or_else(|| crate::story::read(&t))
}
const BAGS: [&str; 10] = ["bag", "urn", "box", "jar", "bowl", "basket", "bags", "urns", "boxes", "pot"];
fn draw(t: &str) -> Option<Expr> {
    let t = t.replace("first bag", "bag 1").replace("second bag", "bag 2").replace("third bag", "bag 3").replace("first urn", "urn 1").replace("second urn", "urn 2").replace("first box", "box 1").replace("second box", "box 2").replace("one bag", "bag 1").replace("the other bag", "bag 2").replace("another bag", "bag 2");
    let w: Vec<&str> = t.split(|c: char| c.is_whitespace() || matches!(c, ',' | '.' | ';' | ':' | '?')).filter(|w| !w.is_empty()).collect();
    let (mut names, mut inside): (Vec<String>, Vec<Vec<(String, i64)>>) = (vec![], vec![]);
    let mut k = 0;
    // "bag a has 3 red 1 blue"
    while k + 2 < w.len() {
        if BAGS.contains(&w[k]) && ["has", "contains", "holds", "with", "have"].contains(&w[k + 2]) && w[k + 1].len() < 3 {
            names.push(format!("{} {}", w[k], w[k + 1].to_uppercase()));
            let mut v = vec![];
            k += 3;
            while k + 1 < w.len() {
                if ["and", "marbles", "balls", "marble", "ball", "chips", "coins", "beads"].contains(&w[k]) { k += 1; continue }
                let Some(n) = whole(w[k]) else { break };
                let colour = w[k + 1];
                if !colour.chars().all(char::is_alphabetic) || colour.len() < 3 { return None }
                v.push((colour.to_string(), n));
                k += 2;
            }
            inside.push(v);
        } else { k += 1; }
    }
    if names.len() < 2 || inside.iter().any(Vec::is_empty) { return None }
    // What was drawn: one, and of a colour that is there
    let rest = &w[..];
    let drawn = rest.iter().position(|x| ["drawn", "draw", "drew", "picked", "pick", "taken", "chosen", "take", "took", "selected", "pulled"].contains(x))?;
    let near = &rest[drawn.saturating_sub(5)..(drawn + 7).min(rest.len())];
    let known = |x: &str| inside.iter().flatten().any(|c| c.0 == x);
    let last = |v: &[&str]| v.iter().copied().filter(|x| known(x)).map(String::from).collect::<Vec<_>>();
    let mut colours = last(near);
    colours.dedup();
    // A colour of the last bag may stand close before: only what follows a or one counts then
    if colours.len() > 1 { colours = near.windows(2).filter(|p| ["a", "one", "is", "it's", "was"].contains(&p[0]) && known(p[1])).map(|p| p[1].to_string()).collect(); colours.dedup(); }
    let [colour] = &colours[..] else { return None };
    // A green one, of which no bag has any
    let odd = |p: &[&str]| ["a", "one", "the"].contains(&p[0]) && ["marble", "ball", "chip", "bead"].contains(&p[2]) && !known(p[1]) && !["random", "single"].contains(&p[1]);
    if near.windows(3).any(odd) { return None }
    // Two marbles, "not" and "neither" ask for another sum
    if w[k.min(w.len())..].iter().any(|x| matches!(*x, "two" | "2" | "three" | "both" | "not" | "neither" | "again" | "replacement" | "next")) { return None }
    let counts = inside.iter().map(|v| list(vec![Expr::from(v.iter().filter(|c| c.0 == *colour).map(|c| c.1).sum::<i64>()), Expr::from(v.iter().map(|c| c.1).sum::<i64>())])).collect();
    Some(call("WhichBag", vec![list(names.into_iter().map(s).collect()), list(counts)]))
}
/// Machine A makes 50% of the parts, B 30%, C 20%; 1%, 2% and 3% of them are faulty. Either all shares first, or in turn.
fn machines(t: &str) -> Option<Expr> {
    if !["machine", "factory", "factories", "plant", "supplier", "assembly line"].iter().any(|w| t.contains(w)) || !["defect", "faulty", "broken", "flaw", "bad"].iter().any(|w| t.contains(w)) { return None }
    if t.contains(" not ") || t.contains("not defective") || t.contains("two ") && t.contains("parts are") { return None }
    let p = percents(t);
    // Where a faulty part comes from is asked, and not how many are faulty
    let (q, _) = asked(&t[p.last()?.2..]);
    let end = q.trim().trim_end_matches('.').rsplit(' ').next().unwrap_or("").to_string();
    if !["which", "who", "from", "machine", "factory", "plant", "supplier"].iter().any(|w| q.contains(w)) || ["defect", "fault", "broken", "flaw", "bad"].iter().any(|w| end.starts_with(w)) { return None }
    let n = p.len() / 2;
    if n < 2 || p.len() % 2 != 0 || n > 9 { return None }
    let sum = |v: &[&Rat]| v.iter().fold(Rat::zero(), |t, x| &t + *x).is_one();
    let (a, b): (Vec<&Rat>, Vec<&Rat>) = (p[..n].iter().map(|x| &x.0).collect(), p[n..].iter().map(|x| &x.0).collect());
    let (c, d): (Vec<&Rat>, Vec<&Rat>) = (p.iter().step_by(2).map(|x| &x.0).collect(), p.iter().skip(1).step_by(2).map(|x| &x.0).collect());
    let (first, hit) = match (sum(&a) && !sum(&b), sum(&c) && !sum(&d)) { (true, false) => (a, b), (false, true) => (c, d), _ => return None };
    let word = if t.contains("supplier") { "supplier" } else if t.contains("factor") { "factory" } else if t.contains("plant") { "plant" } else { "machine" };
    let letters = t.contains(&format!("{word} a ")) || t.contains(" a, b") || t.contains(" a b") || t.contains("a makes") || t.contains("a produces");
    let names = (0..n).map(|k| s(if letters { format!("{word} {}", (b'A' + k as u8) as char) } else { format!("{word} {}", k + 1) })).collect();
    let row = |v: Vec<&Rat>| list(v.into_iter().map(|r| Expr::rat(r.clone())).collect());
    Some(call("WhichCause", vec![row(first), row(hit), list(names)]))
}
/// 20% of the mails are spam. 50% of spam contains free, 5% of the others do.
fn groups(t: &str) -> Option<Expr> {
    let p = percents(t);
    let [a, b, c] = &p[..] else { return None };
    let first = &t[a.2..b.1];
    let first = first.trim_start().strip_prefix("of ").or_else(|| Some(first).filter(|_| t[..a.1].contains("of ") || first.contains("are") || first.contains("is") || first.contains("have")))?;
    // What the first group is called: the words behind are, is, have
    let kind = [" are ", " is ", " have ", " has "].iter().find_map(|w| Some(first.split_once(w)?.1))?;
    let kind: Vec<&str> = kind.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 2 && !["the", "and", "that", "with"].contains(w)).take(3).collect();
    let second = &t[b.2..c.1];
    let third = &t[c.2..];
    let part = third.split(['.', '?', ';']).next().unwrap_or("");
    let one = |x: &str| kind.iter().any(|k| x.contains(k.trim_end_matches('s').trim_end_matches('y')));
    if kind.is_empty() || !one(second) || second.contains("other") || second.contains("without") { return None }
    let others = ["other", "rest", "non-", "without", "not ", "normal", "healthy", "remaining", "good ", "real ", "legitimate", "ham"].iter().any(|w| part.contains(w));
    // Behind the figures only what was seen and the question whether it is one of the first group: a "not" in the question asks
    // for another sum, and so does the first group among what was seen
    let tail = &third[part.len()..];
    let (q, told) = asked(tail);
    let nots = NOT.iter().map(|w| told.matches(w).count()).sum::<usize>();
    if !others || !one(&q) || one(&told) || nots > 1 || NOT.iter().any(|w| q.contains(w)) { return None }
    // What was seen is that it does not have it
    let (hit, other) = if nots == 1 { (&Rat::one() - &b.0, &Rat::one() - &c.0) } else { (b.0.clone(), c.0.clone()) };
    Some(call("BayesTheorem", vec![Expr::rat(a.0.clone()), Expr::rat(hit), Expr::rat(other)]))
}
/// P(A) = 0.01, P(B|A) = 0.9, P(B|not A) = 0.05: with any two letters. P(B) in place of the last one works too.
pub fn letters(t: &str) -> Option<Expr> {
    // Any word that is not one of these may ask for something else
    const PLAIN: &str = "find what is whats calculate compute if given and with not the using use bayes theorem rule formula by for then where law";
    if t.len() > 300 || fold(t).split(|c: char| !c.is_alphabetic()).any(|w| w.len() > 1 && !PLAIN.split(' ').any(|p| p == w)) { return None }
    let t: String = fold(t).replace(['¬', '~', '!'], "not").replace("given", "|").chars().filter(|c| !c.is_whitespace()).collect();
    let mut known: Vec<(String, Expr)> = vec![];
    let mut at_ = 0;
    while let Some(k) = t[at_..].find("p(") {
        let from = at_ + k + 2;
        let end = from + t[from..].find(')')?;
        let name = t[from..end].replace("'", "^c").replace("^c", "~");
        // not a and a~ are the same thing
        let name = name.split('|').map(|x| x.strip_prefix("not").map_or(x.to_string(), |x| format!("{x}~"))).collect::<Vec<_>>().join("|");
        at_ = end + 1;
        let Some(r) = t[at_..].strip_prefix('=') else { continue };
        let len = r.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '/' | '%'))).unwrap_or(r.len());
        // 1.5 goes on as it is: the theorem says that a chance is no more than 1
        let x = r[..len].trim_end_matches('.');
        known.push((name, share(x).or_else(|| Some(Expr::rat(crate::read::exact(x)?)))?));
        at_ += 1 + len;
    }
    let get = |n: &str| known.iter().find(|k| k.0 == n).map(|k| k.1.clone());
    // P(B|A) says which letters are meant
    let (b, a) = known.iter().find_map(|k| { let (b, a) = k.0.split_once('|')?; (!a.contains('~') && !b.contains('~')).then(|| (b.to_string(), a.to_string())) })?;
    let hit = get(&format!("{b}|{a}"))?;
    let p = get(&a).or_else(|| Some(Expr::rat(&Rat::one() - &rat(&get(&format!("{a}~"))?))))?;
    // The answer is P(A|B); whoever asks for another one of the four gets no wrong one
    let asked = |n: &str| t.contains(&format!("p({n})")) && get(n).is_none();
    let wanted = [format!("{a}~|{b}"), format!("{a}|{b}~"), format!("not{a}|{b}"), format!("{a}|not{b}"), format!("{a}'|{b}"), format!("{a}|{b}'")].iter().any(|n| asked(n));
    if wanted || asked(&b) && !t.contains(&format!("p({a}|{b})")) || known.len() != 3 { return None }
    let other = get(&format!("{b}|{a}~")).or_else(|| Some(Expr::rat(&Rat::one() - &rat(&get(&format!("{b}~|{a}~"))?))));
    match (other, get(&b)) {
        (Some(o), None) => Some(call("BayesTheorem", vec![p, hit, o])),
        (None, Some(q)) => Some(call("BayesInverse", vec![hit, p, q])),
        _ => None,
    }
}
