//! Probability distributions: probabilities, percentiles, critical values, p-values.
use crate::dist::{t_two_tail, Dist, End};
use crate::num::{eq, fr, near, pct, plural, r, show, sqrt, Num};
use crate::stats::z_p;
use crate::text::Q;
use crate::{Bar, Intent, LifeAnswer, Out};
use quod_num::Rat;

pub(crate) const INTENTS: &[Intent] = &[p_value, critical, rule_of_sd, quantile, moments, probability, between_waits];
const MEAN: &[&str] = &["mean", "mu", "μ", "average", "avg"];
const SD: &[&str] = &["standard deviation", "std dev", "std deviation", "stdev", "std", "sd", "s . d .", "sigma", "σ", "deviation"];
const VAR: &[&str] = &["variance", "var"];

fn ans(title: &str, read: impl Into<String>) -> LifeAnswer {
    LifeAnswer::new(title, read)
}
fn int(v: Rat, what: &str) -> Result<i64, String> {
    v.to_i64().filter(|v| v.abs() < 1 << 50).ok_or_else(|| format!("The {what} must be a whole number of reasonable size"))
}
/// Numbers in brackets right after token `i`: `binomial(10, 0.3)`.
fn args(q: &mut Q, i: usize) -> Option<Vec<Rat>> {
    if q.raw(i) != "(" {
        return None;
    }
    let mut v = vec![];
    let mut j = i + 1;
    while q.is_num(j) {
        let mut x = q.frac(j);
        // N(100, 15^2)
        if q.raw(j + 1) == "^" && q.is_num(j + 2) {
            x = x.pow(q.val(j + 2).to_i64().filter(|k| (0..=4).contains(k))?);
            j += 2;
        }
        v.push(x);
        j += 1;
        match q.raw(j) {
            "," | ";" => j += 1,
            ")" => {
                q.mark(i, j + 1 - i);
                return Some(v);
            }
            _ => return None,
        }
    }
    None
}
const CUT: &str = "distribution";
/// Reads the distribution and its parameters. `Some(Err)` when it is named but incomplete.
fn dist(q: &mut Q) -> Option<Result<Dist, String>> {
    // A unit changes nothing as long as only one is used
    const UNITS: &[&str] = &["cm", "mm", "m", "km", "kg", "g", "grams", "inches", "inch", "feet", "lbs", "pounds", "ml", "liters", "litres", "minutes", "hours", "seconds", "days", "years", "months", "points", "ounces", "oz", "miles", "degrees"];
    let at: Vec<usize> = (1..q.len()).filter(|&i| q.t[i - 1].num.is_some() && UNITS.contains(&q.raw(i)) && !(q.raw(i) == "degrees" && q.raw(i + 1) == "of")).collect();
    let singular = |w: &str| w.trim_end_matches('s').to_string();
    // "3 per hour" with "10 minutes" needs a conversion, so the unit must stay visible
    let per = (0..q.len()).find(|&i| matches!(q.raw(i), "per" | "every" | "each")).map(|i| singular(q.raw(i + 1))).filter(|w| crate::text::span_unit(w).is_some());
    if at.windows(2).all(|w| singular(q.raw(w[0])) == singular(q.raw(w[1]))) && at.first().is_none_or(|&i| per.as_ref().is_none_or(|p| *p == singular(q.raw(i)))) {
        at.iter().for_each(|&i| q.mark(i, 1));
    }
    let word = |q: &mut Q, ws: &[&str]| -> Option<usize> {
        let i = q.take(ws)?;
        let mut j = i;
        while j < q.len() && q.used[j] {
            j += 1;
        }
        if q.raw(j) == CUT || q.raw(j) == "random" || q.raw(j) == "variable" {
            q.mark(j, 1);
            j += 1;
        }
        Some(j)
    };
    let need = |s: &str| Some(Err(s.to_string()));
    q.takes(&["~", "follows", "distributed as"]);
    if let Some(j) = word(q, &["binomial", "binom", "bin", "binomially distributed"]) {
        q.claim("a binomial distribution");
        let (n, p) = match args(q, j).as_deref() {
            Some([n, p]) => (Some(n.clone()), Some(p.clone())),
            _ => (q.after(&["n", "number of trials"]).or_else(|| q.before(&["trials", "tries", "attempts"])).or_else(|| q.after(&["trials"])), q.percent().or_else(|| q.after(&["success probability", "probability of success", "chance of success", "success rate", "p"]))),
        };
        let (Some(n), Some(p)) = (n, p) else { return need("I need the number of trials and the success probability, for example binomial n=10 p=0.3") };
        return Some(int(n, "number of trials").map(|n| Dist::Binomial { n, p }));
    }
    if let Some(j) = word(q, &["hypergeometric"]) {
        q.claim("a hypergeometric distribution");
        let v = match args(q, j) {
            Some(v) => v,
            None => {
                let mut v = vec![];
                // N = 52, K = 4, n = 5
                let named = |cap: bool, w: &str| (0..q.len()).find(|&i| q.t[i].cap == cap && q.raw(i) == w && q.raw(i + 1) == "=" && q.is_num(i + 2)).map(|i| (i, q.val(i + 2)));
                if let (Some((i, total)), Some((j, good)), Some((k, draws))) = (named(true, "n"), named(true, "k").or(named(true, "m")), named(false, "n")) {
                    [i, j, k].iter().for_each(|&i| q.mark(i, 3));
                    return Some((|| Ok(Dist::Hypergeometric { draws: int(draws, "number of draws")?, good: int(good, "number of successes")?, total: int(total, "number of items")? }))());
                }
                for w in ["n", "k", "n", "m"] {
                    if let Some(x) = q.after(&[w]) {
                        v.push(x);
                    }
                    if v.len() == 3 { break; }
                }
                v
            }
        };
        let [a, b, c] = v.as_slice() else { return need("I need three numbers: how many items there are, how many of them count, and how many are drawn, for example hypergeometric(52, 4, 5)") };
        let mut v = vec![a.clone(), b.clone(), c.clone()];
        let big = (0..3).max_by(|&i, &j| v[i].cmp(&v[j]).then(j.cmp(&i))).unwrap_or(0);
        let total = v.remove(big);
        v.push(total);
        // Swapping the two smaller numbers gives the same distribution
        q.notes.push("The largest number was read as how many items there are; the other two can be swapped without changing anything".into());
        return Some((|| Ok(Dist::Hypergeometric { draws: int(v[1].clone(), "number of draws")?, good: int(v[0].clone(), "number of successes")?, total: int(v[2].clone(), "number of items")? }))());
    }
    if let Some(j) = word(q, &["poisson"]) {
        q.claim("a Poisson distribution");
        let l = match args(q, j).as_deref() { Some([l]) => Some(l.clone()), _ => q.after(&["lambda", "λ", "rate", "mean", "average", "mu", "μ"]) };
        let Some(rate) = l else { return need("I need the average number of events, for example Poisson with mean 3") };
        return Some(Ok(Dist::Poisson { rate }));
    }
    if let Some(j) = word(q, &["geometric"]) {
        q.claim("a geometric distribution");
        let p = match args(q, j).as_deref() { Some([p]) => Some(p.clone()), _ => q.after(&["success probability", "probability of success", "p"]).or_else(|| q.percent()) };
        let Some(p) = p else { return need("I need the success probability, for example geometric p=0.2") };
        return Some(Ok(Dist::Geometric { p }));
    }
    if let Some(j) = word(q, &["exponential", "exponentially distributed"]) {
        q.claim("an exponential distribution");
        if let Some([v]) = args(q, j).as_deref() {
            q.notes.push(format!("The number {} was read as the rate; if it is the mean, say mean {}", show(v), show(v)));
            return Some(Ok(Dist::Exponential { rate: v.clone() }));
        }
        if let Some(rate) = q.after(&["rate", "lambda", "λ"]) {
            return Some(Ok(Dist::Exponential { rate }));
        }
        return match q.after(MEAN) {
            Some(m) if m > r(0) => Some(Ok(Dist::Exponential { rate: m.recip() })),
            Some(_) => need("The mean must be greater than 0"),
            None => need("I need the rate or the mean, for example exponential with rate 0.5"),
        };
    }
    if let Some(j) = word(q, &["uniform", "uniformly distributed"]) {
        q.claim("a uniform distribution");
        let discrete = q.takes(&["discrete", "integer", "integers", "whole number", "whole numbers"]);
        let v = match args(q, j).as_deref() {
            Some([a, b]) => Some((a.clone(), b.clone())),
            _ => (0..q.len()).find(|&i| q.is_num(i) && matches!(q.raw(i + 1), "to" | "and" | ",") && q.is_num(i + 2) && i > 0 && matches!(q.t[i - 1].raw.as_str(), "uniform" | "distribution" | "from" | "between" | "on" | "[" | "(" | "over")).map(|i| {
                q.mark(i, 3);
                for k in [i - 1, i + 3] {
                    if matches!(q.raw(k), "from" | "between" | "on" | "over" | "[" | "(" | "]" | ")") {
                        q.mark(k, 1);
                    }
                }
                (q.val(i), q.val(i + 2))
            }),
        };
        let Some((a, b)) = v else { return need("I need both ends, for example uniform from 0 to 10") };
        if discrete {
            return Some((|| Ok(Dist::DiscreteUniform { a: int(a, "lower end")?, b: int(b, "upper end")? }))());
        }
        return Some(Ok(Dist::Uniform { a, b }));
    }
    let df = |q: &mut Q| q.after(&["degrees of freedom", "degree of freedom", "df", "d . f .", "dof", "ν", "nu"]).or_else(|| q.before(&["degrees of freedom", "degree of freedom", "df", "dof"]));
    if let Some(j) = word(q, &["chi squared", "chi square", "chisquare", "chisq", "chi2", "χ", "chi"]) {
        // chi 2 and χ²: the 2 right behind the word, and no other one
        let squared = matches!(q.raw(j), "²" | "2") && j > 0 && matches!(q.raw(j - 1), "chi" | "χ");
        let j = if squared { q.mark(j, 1); j + 1 } else { j };
        q.claim("a chi-square distribution");
        let k = match args(q, j).as_deref() { Some([k]) => Some(k.clone()), _ => df(q) };
        let Some(df) = k else { return need("I need the degrees of freedom, for example chi-square with df 3") };
        return Some(Ok(Dist::ChiSquare { df }));
    }
    if q.has(&["t distribution", "students t", "student t", "t score", "t value", "t statistic", "t test", "tdist"]) || q.find("t").is_some() && q.has(&["df", "degrees of freedom", "degree of freedom", "dof"]) {
        let j = word(q, &["students t distribution", "student t distribution", "students t", "student t", "t distribution", "t score", "t value", "t statistic", "tdist"]);
        q.claim("a t distribution");
        let k = match j.and_then(|j| args(q, j)).as_deref() { Some([k]) => Some(k.clone()), _ => df(q) };
        let Some(df) = k else { return need("I need the degrees of freedom, for example t with df 10") };
        return Some(Ok(Dist::StudentT { df }));
    }
    if q.has(&["f distribution", "f score", "f value", "f statistic", "f test", "f critical", "fdist"]) || q.find("f").is_some() && q.has(&["df", "degrees of freedom", "dof"]) {
        let j = word(q, &["f distribution", "f score", "f value", "f statistic", "fdist"]);
        q.claim("an F distribution");
        let v = match j.and_then(|j| args(q, j)) {
            Some(v) if v.len() == 2 => Some((v[0].clone(), v[1].clone())),
            _ => {
                let i = q.after_at(&["degrees of freedom", "df", "dof"]);
                match i {
                    Some(i) if matches!(q.raw(i + 1), "," | "and" | "/") && q.is_num(i + 2) => {
                        q.mark(i + 1, 2);
                        Some((q.val(i), q.val(i + 2)))
                    }
                    Some(i) if q.is_num(i + 1) => {
                        q.mark(i + 1, 1);
                        Some((q.val(i), q.val(i + 1)))
                    }
                    _ => (0..q.len()).find(|&i| q.is_num(i) && matches!(q.raw(i + 1), "," | "and") && q.is_num(i + 2) && q.at(i + 3, "degrees of freedom") + q.at(i + 3, "df") > 0).map(|i| {
                        q.mark(i, 3);
                        q.takes(&["degrees of freedom", "df"]);
                        (q.val(i), q.val(i + 2))
                    }),
                }
            }
        };
        let Some((d1, d2)) = v else { return need("An F distribution needs two degrees of freedom, for example F with df 3 and 20") };
        return Some(Ok(Dist::F { d1, d2 }));
    }
    // Normal
    if let Some(i) = (0..q.len()).find(|&i| q.raw(i) == "n" && q.raw(i + 1) == "(" && q.is_num(i + 2)) {
        q.mark(i, 1);
        q.claim("a normal distribution");
        let squared = (i..q.len()).any(|k| q.raw(k) == "^");
        let Some([m, v]) = args(q, i + 1).as_deref().map(|v| v.to_vec()).and_then(|v| <[Rat; 2]>::try_from(v).ok()) else { return need("I need a mean and a variance, for example N(100, 15^2)") };
        if m.is_zero() && v.is_one() || squared {
            return Some(Ok(Dist::Normal { mean: m, var: v }));
        }
        // N(100, 15): statistics books put the variance second, many courses the deviation
        q.by_variance = Some((m.clone(), v.clone()));
        q.notes.push(format!("N({}, {}) was read with {} as the standard deviation; many books put the variance there instead, so write N({}, {}^2) or say sd to be sure", show(&m), show(&v), show(&v), show(&m), show(&v)));
        return Some(Ok(Dist::Normal { mean: m, var: &v * &v }));
    }
    let named = word(q, &["normally distributed", "standard normal", "normal", "gaussian", "bell curve", "normal curve"]);
    if let Some([m, s]) = named.and_then(|j| args(q, j)).as_deref() {
        q.claim("a normal distribution");
        q.notes.push("The second number was read as the standard deviation".into());
        return Some(Ok(Dist::Normal { mean: m.clone(), var: s * s }));
    }
    let var = q.after(VAR);
    let sd = q.after(SD).or_else(|| q.before(SD));
    let mean = if named.is_some() || var.is_some() || sd.is_some() { q.after(MEAN) } else { None };
    if named.is_none() && (mean.is_none() || (sd.is_none() && var.is_none())) {
        return None;
    }
    q.claim("a normal distribution");
    if let Some(s) = &sd {
        if s <= &r(0) {
            return need("A standard deviation must be greater than 0");
        }
    }
    if named.is_none() {
        q.notes.push("Only a mean and a standard deviation were given, so a normal distribution was assumed".into());
    }
    let v = match (&sd, var) { (Some(s), None) => s * s, (None, Some(v)) => v, (None, None) if mean.is_none() => r(1), (None, None) => return need("I need the standard deviation as well as the mean"), _ => return need("I was given both a variance and a standard deviation; give me one of them") };
    Some(Ok(Dist::Normal { mean: mean.unwrap_or_else(|| r(0)), var: v }))
}
/// The event: a range, and whether it is about the absolute value.
struct Event {
    lo: End,
    hi: End,
    abs: bool,
}
const NAME: &[&str] = &["x", "z", "t", "y", "f", "k", "chi", "score", "value", "result", "outcome", "number", "it"];
fn event(q: &mut Q) -> Option<Event> {
    q.allow(&["p", "pr", "prob"]);
    let op = |q: &Q, i: usize| matches!(q.raw(i), "<" | "≤" | ">" | "≥" | "=");
    // a < X < b and X < b in symbols
    for i in 0..q.len() {
        if !op(q, i) {
            continue;
        }
        let o = q.raw(i).to_string();
        let strict = matches!(o.as_str(), "<" | ">");
        let below = matches!(o.as_str(), "<" | "≤");
        let bar = |q: &Q, k: usize| q.raw(k) == "|";
        if i >= 1 && q.is_num(i - 1) && (NAME.contains(&q.raw(i + 1)) || bar(q, i + 1)) {
            let a = q.frac(i - 1);
            let k = i + 2;
            if op(q, k) && q.is_num(k + 1) && !bar(q, i + 1) {
                let same = matches!(q.raw(k), "<" | "≤") == below && q.raw(k) != "=" && o != "=";
                if !same {
                    return None;
                }
                let s2 = matches!(q.raw(k), "<" | ">");
                let b = q.frac(k + 1);
                q.mark(i - 1, k + 3 - i);
                return Some(if below { Event { lo: Some((a, !strict)), hi: Some((b, !s2)), abs: false } } else { Event { lo: Some((b, !s2)), hi: Some((a, !strict)), abs: false } });
            }
            if !bar(q, i + 1) {
                q.mark(i - 1, 3);
                return Some(match o.as_str() { "=" => Event { lo: Some((a.clone(), true)), hi: Some((a, true)), abs: false }, _ if below => Event { lo: Some((a, !strict)), hi: None, abs: false }, _ => Event { lo: None, hi: Some((a, !strict)), abs: false } });
            }
        }
        if i >= 1 && q.is_num(i + 1) && (NAME.contains(&q.raw(i - 1)) || bar(q, i - 1)) {
            let b = q.frac(i + 1);
            let abs = bar(q, i - 1);
            let from = if abs { i.checked_sub(3)? } else { i - 1 };
            q.mark(from, i + 2 - from);
            return Some(match o.as_str() { "=" => Event { lo: Some((b.clone(), true)), hi: Some((b, true)), abs }, _ if below => Event { lo: None, hi: Some((b, !strict)), abs }, _ => Event { lo: Some((b, !strict)), hi: None, abs } });
        }
    }
    // Words
    let n = q.nums();
    for i in 0..q.len() {
        if q.raw(i) == "between" && q.is_num(i + 1) && matches!(q.raw(i + 2), "and" | "to") && q.is_num(i + 3) {
            let (a, b) = (q.val(i + 1), q.val(i + 3));
            q.mark(i, 4);
            return Some(Event { lo: Some((a.clone().min(b.clone()), true)), hi: Some((a.max(b), true)), abs: false });
        }
    }
    for &i in &n {
        let v = q.val(i);
        let after = |q: &Q, ws: &[&str]| ws.iter().map(|w| q.at(i + 1, w)).max().unwrap_or(0);
        let up = after(q, &["or more", "or higher", "or greater", "or above", "or over"]);
        let down = after(q, &["or less", "or fewer", "or lower", "or below", "or under"]);
        if up + down > 0 {
            q.mark(i, 1 + up.max(down));
            return Some(if up > 0 { Event { lo: Some((v, true)), hi: None, abs: false } } else { Event { lo: None, hi: Some((v, true)), abs: false } });
        }
        for (ws, below, incl) in [
            (&["at least", "no less than", "no fewer than", "minimum of", "not less than"][..], false, true), (&["more than", "greater than", "above", "over", "exceeds", "exceeding", "higher than", "larger than", "beyond", "exceed", "taller than", "heavier than", "longer than", "to the right of", "right of"], false, false),
            (&["at most", "no more than", "up to", "not more than", "cdf at", "cdf of", "cdf"], true, true), (&["less than", "fewer than", "below", "under", "lower than", "smaller than", "shorter than", "lighter than", "to the left of", "left of"], true, false),
        ] {
            for w in ws {
                let k = w.split(' ').count();
                if i >= k && q.at(i - k, w) == k {
                    q.mark(i - k, k + 1);
                    return Some(if below { Event { lo: None, hi: Some((v, incl)), abs: false } } else { Event { lo: Some((v, incl)), hi: None, abs: false } });
                }
            }
        }
    }
    // Exactly k, k successes, k events
    if let Some(v) = q.after(&["exactly", "probability of", "chance of", "pmf at", "pdf at", "density at", "pmf", "pdf", "pmf of", "pdf of"]) {
        q.allow(&["successes", "success", "events", "event", "arrivals", "calls", "customers", "goals", "times", "exactly"]);
        return Some(Event { lo: Some((v.clone(), true)), hi: Some((v, true)), abs: false });
    }
    if let Some(v) = q.before(&["successes", "success", "events", "event", "arrivals", "calls", "customers", "goals"]) {
        return Some(Event { lo: Some((v.clone(), true)), hi: Some((v, true)), abs: false });
    }
    None
}
fn event_text(lo: &End, hi: &End, abs: bool) -> String {
    let x = if abs { "|X|" } else { "X" };
    match (lo, hi) {
        (Some((a, _)), Some((b, _))) if a == b => format!("{x} = {}", show(a)),
        (Some((a, i)), Some((b, j))) => format!("{} {} {x} {} {}", show(a), if *i { "≤" } else { "<" }, if *j { "≤" } else { "<" }, show(b)),
        (Some((a, i)), None) => format!("{x} {} {}", if *i { "≥" } else { ">" }, show(a)),
        (None, Some((b, j))) => format!("{x} {} {}", if *j { "≤" } else { "<" }, show(b)),
        _ => x.into(),
    }
}
const TALK: &[&str] = &["probability", "chance", "chances", "prob", "p", "pr", "that", "distribution", "random", "variable", "where", "and", "follows", "following", "x", "z", "y", "k", "cdf", "pdf", "pmf", "density", "function", "cumulative", "percentage", "percent", "proportion", "fraction", "scores", "score", "score?", "values", "people", "than", "area", "under", "curve", "given", "~", "=", "variable", "t", "f", "events", "event", "successes", "success", "times", "adults", "students", "data", "population", "iq", "heights", "height", "weights", "weight", "exactly", "or", "per", "hour", "minute", "day", "week", "calls", "customers", "arrivals", "occur", "occurring", "likely", "having", "trials", "falls", "|", "with", "rate", "test", "let", "suppose", "are", "taller", "heavier", "longer", "shorter", "lighter", "men", "women", "lengths", "lifetimes", "last", "lasts", "longer", "weigh", "weighs", "battery", "male", "female", "randomly", "random", "selected", "chosen", "person", "student", "will", "have", "having"];
fn probability(q: &mut Q) -> Out {
    let asked = q.has(&["probability", "chance", "chances", "p", "pr", "prob", "cdf", "pdf", "pmf", "density", "percentage", "percent", "proportion", "fraction", "area", "how likely", "what percent", "percentile", "what fraction"]);
    if !asked {
        return None;
    }
    let density = q.has(&["pdf", "density"]);
    let percentile = q.takes(&["percentile of", "percentile rank of", "what percentile is", "percentile rank", "percentile"]);
    let has_symbol = (0..q.len()).any(|i| matches!(q.raw(i), "<" | "≤" | ">" | "≥" | "="));
    let var = (0..q.len()).find(|&i| q.raw(i) == "(" || q.raw(i) == "|").map(|i| q.raw(i + 1).to_string()).unwrap_or_default();
    let mut d = dist(q);
    let mut e = event(q);
    if percentile && e.is_none() {
        let v = q.number()?;
        e = Some(Event { lo: None, hi: Some((v, true)), abs: false });
    }
    let e = e?;
    let mut defaulted = false;
    if d.is_none() {
        // P(X < 1.96) alone: the standard normal is what tables use
        let z = q.find("z").is_some() || var == "z";
        let single = matches!((&e.lo, &e.hi), (Some(a), Some(b)) if a.0 == b.0);
        if !has_symbol || !q.has(&["p", "pr", "prob", "probability", "cdf", "z", "area", "("]) && !(0..q.len()).any(|i| q.used[i] && matches!(q.t[i].raw.as_str(), "p" | "pr" | "prob")) {
            return None;
        }
        q.claim("a probability");
        q.allow(TALK);
        if single && !z {
            return Some(Err("I need to know the distribution of X, for example binomial n=10 p=0.3".into()));
        }
        if var == "t" || var == "f" {
            return Some(Err("I need the degrees of freedom, for example P(T > 2) with df 10".into()));
        }
        defaulted = !z;
        d = Some(Ok(Dist::Normal { mean: r(0), var: r(1) }));
    }
    let d = d?;
    let twin = q.by_variance.clone();
    q.allow(TALK);
    q.allow(&["area"]);
    Some((|| {
        let d = d?;
        d.check()?;
        let single = matches!((&e.lo, &e.hi), (Some(a), Some(b)) if a.0 == b.0);
        let text = event_text(&e.lo, &e.hi, e.abs);
        if single && !d.is_discrete() {
            let x = e.lo.as_ref().map(|e| e.0.clone()).unwrap_or_else(|| r(0));
            let h = d.density(&x)?;
            if density {
                return Ok(ans("Density", format!("the height of the density curve at {} for {}", show(&x), d.name())).number(&h).note("A density is not a probability; areas under the curve are"));
            }
            return Ok(ans("Probability", format!("P({text}) for {}", d.name())).chance(&Num::exact(r(0))).note("A single exact value has probability 0 when every value in a range is possible").alt("The height of the density curve there", h.dec(8)));
        }
        let v = if e.abs {
            // P(|X| > c) and P(|X| < c)
            let c = match (&e.lo, &e.hi) { (Some(c), None) => (c.clone(), true), (None, Some(c)) => (c.clone(), false), _ => return Err("I can only compare |X| with one number".into()) };
            if c.0 .0.is_neg() {
                return Err("|X| is never negative, so compare it with a positive number".into());
            }
            let inside = d.between(Some((-&c.0 .0, c.0 .1 != c.1)), Some((c.0 .0.clone(), c.0 .1 != c.1)))?;
            let two = |t: &Rat, df: Option<&Rat>| Num::real("", &|p| match df { Some(df) => t_two_tail(&(t * t), df, p), None => crate::dist::z_two_tail(&(t * t), p) });
            match (&d, c.1) {
                (Dist::Normal { mean, var }, true) if mean.is_zero() && !c.0 .0.is_zero() => z_p(&(&c.0 .0 * &c.0 .0 / var))?,
                (Dist::StudentT { df }, true) if !c.0 .0.is_zero() => two(&c.0 .0, Some(df))?,
                (_, true) => inside.one_minus(""),
                (_, false) => inside,
            }
        } else {
            d.between(e.lo.clone(), e.hi.clone())?
        };
        let title = if percentile { "Percentile rank" } else { "Probability" };
        let mut a = ans(title, format!("P({text}) for {}", d.name())).chance(&v);
        if percentile {
            a.result = format!("{} percentile", ordinal(&v.scale(&r(100), "").dec(4)));
        }
        if defaulted {
            a = a.note("No distribution was named, so the standard normal (mean 0, standard deviation 1) was used; name another one if you meant it");
        }
        a = working(a, &d, &e, single);
        if let (Some((mean, var)), false) = (twin, e.abs) {
            let v = Dist::Normal { mean, var: var.clone() }.between(e.lo.clone(), e.hi.clone())?;
            a = a.alt(format!("If {} is the variance", show(&var)), v.prob(8));
        }
        if d.is_discrete() {
            a = shape(a, &d, &e);
            if single {
                let k = e.lo.as_ref().map(|e| e.0.clone()).unwrap_or_else(|| r(0));
                for (w, lo, hi) in [("at most", None, Some((k.clone(), true))), ("at least", Some((k.clone(), true)), None)] {
                    a = a.alt(format!("If {w} {} was meant", show(&k)), short(&d.between(lo, hi)?));
                }
            } else if let (None, Some((k, _))) | (Some((k, _)), None) = (&e.lo, &e.hi) {
                let flip = |e: &End| e.as_ref().map(|(k, i)| (k.clone(), !i));
                a = a.alt(format!("If {} {}", show(k), if e.lo.as_ref().or(e.hi.as_ref()).is_some_and(|e| e.1) { "itself should not count" } else { "itself should count too" }), short(&d.between(flip(&e.lo), flip(&e.hi))?));
            }
        }
        if let Dist::Geometric { p } = &d {
            // The other convention counts failures before the first success
            let up = |e: &End| e.as_ref().map(|(k, i)| (k + r(1), *i));
            a = a.note("X counts the trials up to and including the first success").alt("If X counts only the failures before the first success", short(&Dist::Geometric { p: p.clone() }.between(up(&e.lo), up(&e.hi))?));
        }
        Ok(a)
    })())
}
fn short(v: &Num) -> String {
    match v.as_rat() { Some(x) if x.is_int() => x.to_string(), Some(x) if x.to_string().len() < 20 => format!("{x} ({})", near(x)), _ => v.prob(8) }
}
fn ordinal(s: &str) -> String {
    if s.contains('.') { return format!("{s}th"); }
    let n: i64 = s.parse().unwrap_or(0);
    format!("{s}{}", match (n % 10, n % 100) { (_, 11..=13) => "th", (1, _) => "st", (2, _) => "nd", (3, _) => "rd", _ => "th" })
}
fn working(a: LifeAnswer, d: &Dist, e: &Event, single: bool) -> LifeAnswer {
    let x = e.lo.as_ref().or(e.hi.as_ref()).map(|e| e.0.clone()).unwrap_or_else(|| r(0));
    match d {
        Dist::Normal { mean, var } => {
            let mut a = a;
            if !(mean.is_zero() && var.is_one()) {
                let sd = sqrt(var);
                for b in [&e.lo, &e.hi].into_iter().flatten() {
                    let z = crate::stats::signed_root(&((&b.0 - mean).pow(2) / var), (&b.0 - mean).is_neg());
                    a = a.step("Standardise: z = (x - mean) / sd", format!("({} - {}) / {} = {}", show(&b.0), show(mean), crate::num::pretty(&sd.form), z.dec(6)));
                }
            }
            a.step("Area under the standard normal curve", "found from the error function with a guaranteed error bound")
        }
        Dist::Binomial { n, p } if single => a.step("Formula", format!("C({n},{0}) × {1}^{0} × {2}^{3}", show(&x), show(p), show(&(r(1) - p)), show(&(r(*n) - &x)))),
        Dist::Binomial { n, p } => a.step("Add up", format!("C({n},k) × {}^k × {}^({n}-k) over the values of k in the range", show(p), show(&(r(1) - p)))),
        Dist::Poisson { rate } if single => a.step("Formula", format!("{0}^{1} × e^(-{0}) / {1}!", show(rate), show(&x))),
        Dist::Poisson { rate } => a.step("Add up", format!("{0}^k × e^(-{0}) / k! over the values of k in the range", show(rate))),
        Dist::Geometric { p } => a.step("Formula", format!("P(X = k) = {}^(k-1) × {}", show(&(r(1) - p)), show(p))),
        Dist::Hypergeometric { total, good, draws } => a.step("Formula", format!("C({good},k) × C({},{draws}-k) / C({total},{draws})", total - good)),
        Dist::Uniform { a: l, b: h } => a.step("Length of the range divided by the whole length", format!("whole length {}", show(&(h - l)))),
        Dist::Exponential { rate } => a.step("Formula", format!("P(X > x) = e^(-{} x)", show(rate))),
        _ => a,
    }
}
fn shape(mut a: LifeAnswer, d: &Dist, e: &Event) -> LifeAnswer {
    let (Some(m), Some(v)) = (d.mean(), d.variance()) else { return a };
    let s = v.to_f64().sqrt();
    let (lo, hi) = ((m.to_f64() - 4.0 * s).floor().max(0.0) as i64, (m.to_f64() + 4.0 * s).ceil() as i64);
    if hi - lo > 60 {
        return a;
    }
    let inside = |k: i64| {
        let k = r(k);
        e.lo.as_ref().is_none_or(|(x, i)| &k > x || *i && &k == x) && e.hi.as_ref().is_none_or(|(x, i)| &k < x || *i && &k == x)
    };
    a.bars = (lo..=hi).filter_map(|k| d.density(&r(k)).ok().map(|v| Bar { label: k.to_string(), height: v.mid().to_f64(), marked: inside(k) })).filter(|b| b.height > 0.0).collect();
    a
}
fn moments(q: &mut Q) -> Out {
    let what = if q.takes(&["expected value of", "expected value", "expectation of", "expectation"]) || q.has(&["mean of", "mean and variance", "average of", "whats the mean", "what is the mean"]) && q.takes(&["mean of", "mean and variance", "average of", "mean"]) { "mean" } else if q.takes(&["variance of"]) { "variance" } else if q.takes(&["standard deviation of", "sd of"]) { "standard deviation" } else { return None };
    q.allow(&["distribution", "and", "random", "variable", "variance", "standard", "deviation"]);
    if !q.has(&["binomial", "poisson", "geometric", "hypergeometric", "uniform", "exponential", "normal", "chi", "chi square", "t", "f", "bin"]) {
        return None;
    }
    if q.nums().is_empty() && q.has(&["normal"]) {
        return None;
    }
    let d = dist(q)?;
    Some((|| {
        let d = d?;
        d.check()?;
        let v = if what == "mean" { d.mean() } else { d.variance() }.ok_or("This distribution has no finite value for that with these degrees of freedom")?;
        let a = ans(match what { "mean" => "Mean of a distribution", "variance" => "Variance of a distribution", _ => "Standard deviation of a distribution" }, format!("the {what} of {}", d.name()));
        let mut a = if what == "standard deviation" { a.number(&sqrt(&v)) } else { a.rat(&v) };
        if what == "mean" {
            if let Some(v) = d.variance() {
                a = a.note(format!("Its variance is {} and its standard deviation {}", near(&v), sqrt(&v).dec(6)));
            }
        }
        let f = match (&d, what) {
            (Dist::Binomial { .. }, "mean") => "n × p", (Dist::Binomial { .. }, _) => "n × p × (1 - p)", (Dist::Geometric { .. }, "mean") => "1 / p", (Dist::Geometric { .. }, _) => "(1 - p) / p^2",
            (Dist::Exponential { .. }, "mean") => "1 / rate", (Dist::Exponential { .. }, _) => "1 / rate^2", (Dist::Poisson { .. }, _) => "both the mean and the variance equal the rate", (Dist::Uniform { .. }, "mean") => "(a + b) / 2", (Dist::Uniform { .. }, _) => "(b - a)^2 / 12",
            (Dist::Hypergeometric { .. }, "mean") => "draws × successes / items", _ => return Ok(a),
        };
        Ok(a.step("Formula", format!("{f}{}", if what == "standard deviation" { ", then the square root" } else { "" })))
    })())
}
fn quantile(q: &mut Q) -> Out {
    let word = q.takes(&["inverse normal", "invnorm", "inverse of the normal", "normal inverse", "inverse cdf", "quantile", "inverse normal cdf", "norm inv", "norminv", "inverse standard normal"]);
    let i = q.nums().into_iter().find(|&i| q.t[i].ord && q.raw(i + 1) == "percentile" || q.raw(i.wrapping_sub(1)) == "percentile" && i > 0);
    let top = q.has(&["top", "highest", "upper", "best"]);
    let low = q.has(&["bottom", "lowest", "lower", "worst"]);
    if !(word || i.is_some() || q.has(&["z score", "z value"]) && q.nums().len() == 1 && q.t[q.nums()[0]].pct && !q.has(&["confidence"]) || ((top || low) && q.nums().iter().any(|&i| q.t[i].pct) && q.has(&["cutoff", "score", "cut off", "above", "minimum", "value"]))) {
        return None;
    }
    let p = if let Some(i) = i {
        q.mark(i, 1);
        q.takes(&["percentile"]);
        q.val(i) / r(100)
    } else {
        r(0)
    };
    let zfor = !word && i.is_none() && q.takes(&["z score", "z value", "z scores"]);
    q.claim("a percentile of a distribution");
    let mut d = dist(q);
    if d.is_none() {
        if !word && !zfor && !q.has(&["z"]) {
            return None;
        }
        d = Some(Ok(Dist::Normal { mean: r(0), var: r(1) }));
        q.notes.push("The standard normal distribution (mean 0, standard deviation 1) was used".into());
    }
    let p = if i.is_some() { p } else {
        let k = q.nums().into_iter().find(|&i| q.t[i].pct || q.val(i) < r(1))?;
        q.mark(k, 1);
        let v = q.frac(k);
        if top { q.takes(&["top", "highest", "upper", "best"]); r(1) - v } else { if low { q.takes(&["bottom", "lowest", "lower", "worst"]); } v }
    };
    q.allow(TALK);
    q.allow(&["(", ")", "cutoff", "cut", "off", "z", "value", "minimum", "need", "score", "be", "of", "inverse", "corresponds", "corresponding"]);
    let d = d?;
    let twin = q.by_variance.clone();
    Some((|| {
        let d = d?;
        let v = d.quantile(&p)?;
        let mut a = ans("Percentile", format!("the value with probability {} at or below it, for {}", show(&p), d.name())).number(&v);
        if let Dist::Normal { mean, var } = &d {
            if !(mean.is_zero() && var.is_one()) {
                let z = Dist::Normal { mean: r(0), var: r(1) }.quantile(&p)?;
                a = a.step("z for that probability", z.dec(8)).step("Scale back: mean + z × sd", format!("{} + {} × {} = {}", show(mean), z.dec(6), crate::num::pretty(&sqrt(var).form), v.dec(8)));
            }
        }
        if let Some((mean, var)) = twin {
            a = a.alt(format!("If {} is the variance", show(&var)), Dist::Normal { mean, var }.quantile(&p)?.dec(8));
        }
        if zfor && p > fr(1, 2) {
            a = a.alt(format!("With the middle {} between -z and z", pct(&p)), d.quantile(&((r(1) + &p) / r(2)))?.dec(8));
        }
        if d.is_discrete() {
            a = a.note("For whole-number distributions this is the smallest value that reaches the probability");
        } else {
            a = a.note(format!("Values above it have probability {}", show(&(r(1) - &p))));
        }
        Ok(a)
    })())
}
/// z, t, chi-square and F critical values.
fn critical(q: &mut Q) -> Out {
    if !(q.takes(&["critical values", "critical value", "critical t", "critical z"]) || q.has(&["z score for", "z for", "z value for", "z star", "t value for", "t score for"]) && q.has(&["confidence"])) {
        return None;
    }
    q.claim("a critical value");
    let one = q.takes(&["one tailed", "one sided", "1 tailed", "1 sided", "one tail", "right tailed", "left tailed", "upper tail", "upper tailed", "single tailed"]);
    let two = q.takes(&["two tailed", "two sided", "2 tailed", "2 sided", "two tail"]);
    let alpha = q.after(&["significance level", "significance", "alpha", "α", "level"]).or_else(|| q.before(&["significance level", "significance", "level of significance"])).or_else(|| {
        q.before(&["confidence level", "confidence interval", "confidence", "ci"]).or_else(|| q.after(&["confidence level", "confidence"])).map(|c| r(1) - c)
    });
    let kind = if q.has(&["chi", "chi square", "chi squared", "χ"]) { 'c' } else if q.find("f").is_some() { 'f' } else if q.find("t").is_some() || q.has(&["df", "degrees of freedom"]) { 't' } else { 'z' };
    let n = if kind == 't' { q.after(&["n", "sample size"]) } else { None };
    let d = if kind == 'z' { Ok(Dist::Normal { mean: r(0), var: r(1) }) } else if let Some(n) = n { Ok(Dist::StudentT { df: n - r(1) }) } else { match dist(q) { Some(d) => d, None => Err("I need the degrees of freedom, for example df 10".into()) } };
    let alpha = alpha.or_else(|| {
        let i = q.nums().into_iter().find(|&i| q.t[i].pct || q.val(i) < r(1))?;
        q.mark(i, 1);
        let v = q.frac(i);
        // 95% and 0.95 are confidence levels, 5% and 0.05 significance levels
        Some(if v >= fr(1, 2) { r(1) - v } else { v })
    });
    q.allow(TALK);
    q.allow(&["z", "level", "confidence", "significance", "interval", "table", "star", "value", "score", "of", "test", "tailed", "square", "squared", "chi"]);
    Some((|| {
        let d = d?;
        d.check()?;
        let alpha = alpha.ok_or("I need a confidence or significance level, for example 95% confidence or alpha 0.05")?;
        if alpha <= r(0) || alpha >= r(1) {
            return Err("A significance level must lie strictly between 0 and 1".into());
        }
        let symmetric = matches!(kind, 'z' | 't');
        let both = symmetric && !one || two;
        let tail = if both { &alpha / r(2) } else { alpha.clone() };
        let v = d.quantile(&(r(1) - &tail))?;
        let mut a = ans("Critical value", format!("the {} critical value of {} at significance level {}", if both { "two-sided" } else { "upper one-sided" }, d.name(), show(&alpha))).number(&v);
        if symmetric && both {
            a.result = format!("±{}", a.result);
        }
        a = a.step("Probability left in each tail used", show(&tail)).step("Find the value with that much above it", v.dec(8));
        let other = d.quantile(&(r(1) - if both { alpha.clone() } else { &alpha / r(2) }))?;
        a = a.alt(if both { "For a one-sided test" } else { "For the upper end of a two-sided test" }, other.dec(8));
        if two && !symmetric {
            a = a.note(format!("The lower end is {}", d.quantile(&tail)?.dec(8)));
        }
        Ok(a)
    })())
}
fn p_value(q: &mut Q) -> Out {
    if !q.takes(&["p value", "pvalue", "p values"]) {
        return None;
    }
    q.claim("a p-value");
    let one = q.takes(&["one tailed", "one sided", "1 tailed", "1 sided", "one tail", "right tailed", "upper tail", "upper tailed", "left tailed", "lower tail"]);
    let two = q.takes(&["two tailed", "two sided", "2 tailed", "2 sided", "two tail"]);
    let kind = if q.has(&["chi", "chi square", "chi squared", "χ"]) { 'c' } else if q.find("f").is_some() { 'f' } else if q.find("t").is_some() { 't' } else if q.find("z").is_some() { 'z' } else { return None };
    let d = if kind == 'z' { Ok(Dist::Normal { mean: r(0), var: r(1) }) } else {
        let n = if kind == 't' { q.after(&["n", "sample size"]) } else { None };
        // Keep the statistic's name for reading its value
        let mut p = q.clone();
        let d = match n { Some(n) => Ok(Dist::StudentT { df: n - r(1) }), None => match dist(&mut p) { Some(d) => d, None => Err("I need the degrees of freedom, for example df 10".to_string()) } };
        let free = p.nums();
        for i in 0..q.len() {
            if p.used[i] && !free.contains(&i) {
                q.used[i] = true;
            }
        }
        d
    };
    let x = q.after(&["statistic", "score", "value", "z", "t", "f", "chi square", "chi squared"]).or_else(|| q.number());
    q.allow(TALK);
    q.allow(&["z", "statistic", "of", "score", "value", "test", "tailed", "square", "squared", "chi", "²"]);
    Some((|| {
        let d = d?;
        d.check()?;
        let x = x.ok_or("I need the test statistic, for example z = 2.1")?;
        let upper = d.between(Some((x.clone(), true)), None)?;
        let (v, how) = match (kind, one) {
            ('z' | 't', false) => {
                let s = &x * &x;
                (if s.is_zero() { Num::exact(r(1)) } else if let Dist::StudentT { df } = &d { Num::real("", &|p| t_two_tail(&s, df, p))? } else { z_p(&s)? }, "two-sided")
            }
            ('z' | 't', true) if x.is_neg() => (d.between(None, Some((x.clone(), true)))?, "lower one-sided"),
            _ => (upper, "upper one-sided"),
        };
        let mut a = ans("p-value", format!("the {how} p-value of {} for {}", show(&x), d.name())).chance(&v);
        a.result = v.prob(10);
        a = a.step(if how == "two-sided" { "Probability of a value at least this far from 0 on either side" } else { "Probability of a value at least this extreme" }, v.prob(8));
        if matches!(kind, 'z' | 't') {
            a = if one { a.alt("Two-sided", v.scale(&r(2), "").dec(8)) } else { a.alt("One-sided, in the direction observed", v.scale(&fr(1, 2), "").dec(8)) };
        } else if two {
            return Err("Chi-square and F tests use the upper tail only".into());
        }
        Ok(a.note("A small p-value means such data would be rare if the null hypothesis were true; it is not the probability that the hypothesis is true"))
    })())
}
/// "what percent of data is within 2 standard deviations of the mean"
fn rule_of_sd(q: &mut Q) -> Out {
    if !q.has(&["within"]) {
        return None;
    }
    let k = q.before(&["standard deviations of the mean", "standard deviation of the mean", "standard deviations", "standard deviation", "sds", "sd", "sigma", "sigmas", "std devs"])?;
    q.claim("the share of values near the mean");
    q.takes(&["within"]);
    q.allow(TALK);
    q.allow(&["normal", "normally", "distributed", "mean", "of", "lies", "lie", "fall", "falls", "observations"]);
    Some((|| {
        if k <= r(0) {
            return Err("The number of standard deviations must be greater than 0".into());
        }
        let v = z_p(&(&k * &k))?.one_minus(&format!("Erf[({k})/Sqrt[2]]"));
        let mut a = ans("Share near the mean", format!("the share of a normal distribution within {} of its mean", plural(&k, "standard deviation"))).chance(&v);
        a = a.assume("the values follow a normal distribution");
        if k > r(1) {
            a = a.alt("Guaranteed for any distribution at all (Chebyshev's inequality), at least", pct(&(r(1) - (&k * &k).recip())));
        }
        Ok(a)
    })())
}
/// "average 3 calls per hour, probability of 5 calls": Poisson in words.
fn between_waits(q: &mut Q) -> Out {
    if !q.has(&["probability", "chance"]) || !q.has(&["per", "an", "every", "each", "a"]) {
        return None;
    }
    const EVENTS: &[&str] = &["calls", "customers", "arrivals", "events", "accidents", "emails", "goals", "cars", "visitors", "errors", "typos", "orders", "buses", "defects", "earthquakes", "messages", "patients"];
    let what = EVENTS.iter().find(|w| q.has(&[w]))?;
    // "the average number of accidents per month is 3" is "3 accidents per month"
    if let Some(i) = (0..q.len()).find(|&i| q.raw(i) == *what && matches!(q.raw(i + 1), "per" | "a" | "every" | "each") && q.raw(i + 3) == "is" && q.is_num(i + 4)) {
        q.t[i..i + 5].rotate_right(1);
        q.mark(i + 4, 1);
    }
    let rate_at = q.nums().into_iter().find(|&i| q.raw(i + 1) == *what && matches!(q.raw(i + 2), "per" | "an" | "a" | "every" | "each") || matches!(q.raw(i.wrapping_sub(1)), "averages" | "average" | "of") && q.raw(i + 1) == *what && matches!(q.raw(i + 2), "per" | "an" | "a"))?;
    let unit = q.raw(rate_at + 3).to_string();
    crate::text::span_unit(&unit)?;
    q.mark(rate_at, 4);
    let rate = q.val(rate_at);
    // "in 2 hours" or "in an hour"
    let base = crate::text::span_unit(&unit)?.seconds();
    let len = q.span_if(|s| s.seconds().is_some()).and_then(|s| s.seconds());
    let scale = match (len, base) { (Some(l), Some(b)) => l / b, _ => r(1) };
    let e = event(q)?;
    q.claim("counting random events");
    q.allow(TALK);
    q.allow(EVENTS);
    q.allow(&["average", "averages", "mean", "on", "rate", "receives", "gets", "receive", "center", "centre", "store", "shop", "call", "office", "arrive", "come", "comes", "next", "number", "one", "same", &unit]);
    let d = Dist::Poisson { rate: &rate * &scale };
    Some((|| {
        d.check()?;
        let v = d.between(e.lo.clone(), e.hi.clone())?;
        let mut a = ans("Random events", format!("P({}) for a count that averages {}", event_text(&e.lo, &e.hi, false), show(&(&rate * &scale)))).chance(&v);
        a = working(a, &d, &e, e.lo == e.hi);
        if !scale.is_one() {
            a = a.step("Average over the whole time", format!("{} × {} {}", show(&rate), show(&scale), eq(&(&rate * &scale))));
        }
        Ok(shape(a, &d, &e).assume("events happen independently at a steady average rate, so the count follows a Poisson distribution"))
    })())
}
