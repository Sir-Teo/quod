//! Questions about a table in everyday words: does price depend on size and city, survival curves by group, odds ratio of
//! smoking. The columns are found by their names; every other word has to mean something here, or the question is refused.
use crate::data::*;
use quod_area::forms::figure;
use quod_area::tables::Table;
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;

#[derive(Clone, Debug)]
struct Tok { w: String, raw: String, col: Option<usize> }
fn split(q: &str) -> Vec<(String, String)> {
    let mut v: Vec<String> = vec![];
    let mut word = String::new();
    let c: Vec<char> = q.chars().collect();
    for (k, x) in c.iter().enumerate() {
        let next = c.get(k + 1);
        let inner = matches!(x, '.' | ',' | '-' | '\'' | '_') && !word.is_empty() && next.is_some_and(|n| n.is_alphanumeric()) && (*x != ',' || word.ends_with(|w: char| w.is_ascii_digit()) && next.is_some_and(char::is_ascii_digit)) || *x == '-' && word.is_empty() && next.is_some_and(char::is_ascii_digit);
        if x.is_alphanumeric() || inner { word.push(*x); continue }
        if !word.is_empty() { v.push(std::mem::take(&mut word)) }
        if matches!(x, '~' | '*' | ',' | '=' | ':' | '+' | '&') { v.push(x.to_string()) }
    }
    if !word.is_empty() { v.push(word) }
    v.into_iter().map(|r| (fold(&r), r)).collect()
}
fn stem(t: &str) -> &str { t.strip_suffix('s').filter(|t| t.len() > 2).unwrap_or(t) }
/// size and sizes, city and cities
fn alike(a: &str, b: &str) -> bool { let y = |a: &str, b: &str| a.strip_suffix("ies").is_some_and(|a| a.len() > 1 && b.strip_suffix('y') == Some(a)); stem(a) == stem(b) || y(a, b) || y(b, a) }
/// Smoking, smokers and smoker are one thing.
fn root(t: &str) -> &str { ["ness", "ing", "ers", "er", "ed", "es", "s", "e"].iter().find_map(|e| t.strip_suffix(e).filter(|r| r.len() > 2)).unwrap_or(t) }
fn tokens(q: &str, t: &Table) -> Vec<Tok> {
    let v = split(q);
    let names: Vec<Vec<String>> = t.columns.iter().map(|c| split(&c.name.split(['(', '[']).next().filter(|n| !n.trim().is_empty()).unwrap_or(&c.name).replace('_', " ")).into_iter().map(|w| w.0).collect()).collect();
    let mut out = vec![];
    let mut k = 0;
    while k < v.len() {
        let words: Vec<String> = v[k..].iter().map(|w| w.0.clone()).collect();
        let fits = |n: &Vec<String>| !n.is_empty() && n.len() <= words.len() && n.iter().zip(&words).all(|(a, b)| alike(a, b) || n.len() == 1 && !PLAIN.contains(&&b[..]) && root(a) == root(b));
        // smoking_status typed as one word
        let one = |c: &str| fold(c) == words[0];
        match (0..names.len()).filter(|j| fits(&names[*j]) || one(&t.columns[*j].name)).max_by_key(|j| (names[*j].len(), names[*j].first() == words.first())) {
            Some(j) => { let n = if one(&t.columns[j].name) && !fits(&names[j]) { 1 } else { names[j].len() }; out.push(Tok { w: String::new(), raw: t.columns[j].name.clone(), col: Some(j) }); k += n }
            None => { out.push(Tok { w: v[k].0.clone(), raw: v[k].1.clone(), col: None }); k += 1 }
        }
    }
    out
}
/// Words that ask and join, and mean nothing by themselves.
const PLAIN: &[&str] = &[
    "slope", "p", "p-value", "significant", "significance", "per",
    "a", "an", "the", "of", "on", "and", "or", "by", "with", "for", "from", "to", "in", "at", "is", "are", "was", "does", "do", "did", "how", "what", "which", "whether", "if", "it", "its", "my", "this", "these", "that", "there", "me", "i", "we", "you", "can", "could", "would", "will", "be", "please", "show", "give", "get", "make", "find", "calculate",
    "compute", "run", "do", "fit", "build", "draw", "plot", "tell", "test", "check", "use", "using", "as", "between", "among", "each", "per", "when", "versus", "vs", "both", "much", "strongly", "really", "significantly", "significant", "statistically", "clearly", "have", "has", "had", "any", "an", "not", "s", "t", "ls",
    "depend", "depends", "dependent", "depending", "dependence", "effect", "effects", "influence", "influences", "influenced", "impact", "impacts", "affect", "affects", "affected", "explain", "explains", "explained", "determine", "determines", "determined", "drive", "drives", "driven", "predict", "predicts", "predicted", "prediction", "predictor", "predictors", "change", "changes", "matter", "matters", "increase", "increases", "raise", "raises", "cause", "causes", "lower", "lowers", "reduce", "reduces", "related", "relationship", "relation", "relate", "differ", "differs", "difference", "differences",
    "regression", "regress", "regressed", "regressions", "linear", "multiple", "multivariate", "multivariable", "model", "models", "modelling", "modeling", "logistic", "logit", "binary", "ols", "least", "squares", "poisson", "odds", "ratio", "ratios", "probability", "chance", "risk", "count", "counts", "rate", "rates", "exposure", "offset", "log",
    "anova", "analysis", "variance", "two-way", "one-way", "two", "one", "way", "factorial", "factors", "factor", "tukey", "tukey's", "hsd", "post-hoc", "post", "hoc", "pairwise", "comparison", "comparisons", "compare", "compared", "groups", "group", "means", "mean", "average", "interaction", "interactions", "interact",
    "survival", "survive", "surviving", "curve", "curves", "kaplan", "meier", "kaplan-meier", "km", "cox", "hazard", "hazards", "proportional", "log-rank", "logrank", "rank", "time", "times", "event", "events", "median", "long", "last", "until",
    "controlling", "controlled", "control", "adjusted", "adjusting", "adjust", "allowing", "allow", "holding", "hold", "keeping", "kept", "constant", "fixed", "same", "taking", "account", "into", "correcting", "corrected", "given", "after", "other", "others", "all", "everything", "else", "rest", "column", "columns", "variable", "variables", "cause", "causes", "table", "data", "rows",
    ",", "~", "*", "+", "&", ":", "=", "value", "expected", "estimate", "estimated", "about", "against", "reference", "baseline", "relative", "well", "people", "likely", "more", "less", "they", "he", "she", "number", "amount", "different", "difference", "differ", "differs", "stays", "stay", "remains", "go", "goes", "often", "being", "their", "who", "cause", "causes", "caused", "causing", "up", "down", "help", "helps", "hurt", "hurts", "improve", "improves", "worsen", "worsens", "boost", "boosts", "expect", "without", "grow", "grows", "rise", "rises", "every", "one", "extra", "matter", "matters", "got",
];
fn number(t: &str) -> Option<Expr> { quod_area::unit::typed(t).filter(|e| e.as_rat().is_some()) }
/// The columns behind `without` and `not`, which are taken out of the question: a model with them would answer another one
fn left_out(v: &mut Vec<Tok>) -> Vec<usize> {
    let mut out = vec![];
    let mut k = 0;
    while k < v.len() {
        let mut end = k + 1;
        let first = v[k].col.is_none() && (["without", "not", "excluding", "ignoring", "except", "minus"].contains(&&v[k].w[..]));
        loop {
            let mut at = end;
            while first && v.get(at).is_some_and(|x| x.col.is_none() && ["the", "for", "by", "column", "using", "with"].contains(&&x.w[..]) || end > k + 1 && x.col.is_none() && ["and", "or", "nor", ","].contains(&&x.w[..])) { at += 1 }
            match v.get(at).and_then(|x| x.col).filter(|_| first) { Some(c) => { out.push(c); end = at + 1 } None => break }
        }
        if end > k + 1 { v.drain(k..end); } else { k += 1 }
    }
    // `on size and` is left over
    while v.last().is_some_and(|x| x.col.is_none() && ["and", "or", "but", ","].contains(&&x.w[..])) { v.pop(); }
    out
}
/// A question that was understood: the model, and what is asked of it.
struct Plan { call: Expr, wrap: Option<Expr>, notes: Vec<String> }
type Read = Result<Option<Plan>, String>;
fn usable(t: &Table, k: usize) -> bool {
    let c = &t.columns[k];
    let rows: Vec<usize> = (0..t.rows).filter(|r| !c.missing(*r)).collect();
    // A number that only counts the rows is no cause
    let counts = rows.len() > 2 && c.numbers().is_some_and(|x| x.windows(2).all(|w| w[1] - w[0] == 1.0));
    if c.kind == "date" || rows.is_empty() || counts && ["id", "patient", "person", "row", "nr", "no", "number", "case", "subject", "#", "index"].iter().any(|w| fold(&c.name).split([' ', '_', '-', '.']).any(|p| p == *w)) { return false }
    let g = groups(c, &rows);
    g.len() > 1 && (c.kind == "number" || g.len() < rows.len() && g.len() <= 40)
}
fn two(t: &Table, k: usize) -> bool { groups(&t.columns[k], &(0..t.rows).filter(|r| !t.columns[k].missing(*r)).collect::<Vec<_>>()).len() == 2 }
fn plan(q: &str, e: &Expr, t: &Table) -> Read {
    let mut v = tokens(q, t);
    let out = left_out(&mut v);
    let has = |v: &[Tok], w: &[&str]| v.iter().any(|t| t.col.is_none() && w.contains(&&t.w[..]));
    let mut notes = vec![];
    if !out.is_empty() { notes.push(format!("Left out, as the question says: {}", listed(&out.iter().map(|k| t.columns[*k].name.clone()).collect::<Vec<_>>()))) }
    let list = |v: Vec<String>| Expr::list(v.into_iter().map(s).collect());
    let level = |w: &str, among: &dyn Fn(usize) -> bool| -> Option<(usize, String)> {
        (0..t.columns.len()).filter(|k| among(*k) && t.columns[*k].kind != "number").find_map(|k| groups(&t.columns[k], &(0..t.rows).filter(|r| !t.columns[k].missing(*r)).collect::<Vec<_>>()).into_iter().find(|g| fold(g) == w).map(|g| (k, g)))
    };
    // A is a group where it is typed as one, and a small word otherwise
    let group_of = |x: &Tok| level(&x.w, &|_| true).filter(|g| x.col.is_none() && (!PLAIN.contains(&&x.w[..]) || x.raw == g.1 && x.raw != x.w));
    // "with Oslo as reference", "against Oslo", "compared to placebo"
    let (mut refs, mut named): (Vec<(usize, String)>, Vec<usize>) = (vec![], vec![]);
    if let Some(word) = v.iter().position(|t| t.col.is_none() && ["reference", "baseline", "against", "compared", "relative", "versus", "vs"].contains(&&t.w[..])) {
        // Of "B compared to A" the reference is A
        if !["reference", "baseline"].contains(&&v[word].w[..]) && v[word..].iter().any(|x| group_of(x).is_some()) {
            while let Some((at, g)) = v[..word].iter().enumerate().find_map(|(k, x)| group_of(x).map(|g| (k, g))) {
                named.push(g.0);
                v[at] = Tok { w: "the".into(), raw: String::new(), col: None };
            }
        }
        while let Some((at, g)) = v.iter().enumerate().find_map(|(k, x)| group_of(x).map(|g| (k, g))) {
            if refs.iter().any(|r| r.0 == g.0) { break }
            named.push(g.0);
            refs.push(g);
            v.remove(at);
        }
    }
    let wants = has(&v, &["predict", "prediction", "predicted", "expected", "estimate", "estimated", "would", "chance", "probability", "likely", "much", "expect"]);
    // "for size 80 and city Rome": what a prediction is for
    let mut given: Vec<(usize, Expr)> = vec![];
    if wants {
        let mut k = 0;
        while k < v.len() {
            if let Some(c) = v[k].col {
                let mut j = k + 1;
                while v.get(j).is_some_and(|x| x.col.is_none() && ["=", ":", "is", "of"].contains(&&x.w[..])) { j += 1 }
                let val = v.get(j).filter(|x| x.col.is_none()).and_then(|x| if t.columns[c].kind == "number" { number(&x.raw) } else { level(&x.w, &|m| m == c).map(|g| s(g.1)) });
                if let Some(x) = val { given.push((c, x)); v.drain(k..=j); continue }
                // "after 10 hours", "without coffee"
                if let Some(x) = k.checked_sub(1).and_then(|p| v.get(p)).filter(|x| x.col.is_none()) {
                    let no = || { let g = groups(&t.columns[c], &(0..t.rows).filter(|r| !t.columns[c].missing(*r)).collect::<Vec<_>>()); g.iter().find(|g| ["no", "none", "false"].contains(&&fold(g)[..])).filter(|_| g.len() == 2).cloned().map(s) };
                    let val = if t.columns[c].kind == "number" { number(&x.raw) } else if x.w == "without" { no() } else { None };
                    if let Some(x) = val { given.push((c, x)); v.drain(k - 1..=k); k -= 1; continue }
                }
            } else if !given.is_empty() || v[..k].iter().any(|x| x.col.is_some()) {
                if let Some((c, g)) = level(&v[k].w, &|_| !PLAIN.contains(&&v[k].w[..])) { given.push((c, s(g))); v.remove(k); continue }
            }
            k += 1;
        }
    }
    // "survival after 14 days"
    let moment = if has(&v, &["survival", "survive", "surviving"]) { v.iter().position(|x| x.col.is_none() && number(&x.raw).is_some()).and_then(|k| number(&v.remove(k).raw)) } else { None };
    if has(&v, &["cause", "causes", "caused", "causing"]) { notes.push("Whether one thing causes the other cannot be seen in such a table, only whether they go together".into()) }
    if let Some(x) = v.iter().find(|x| x.col.is_none() && !PLAIN.contains(&&x.w[..])) {
        return Err(format!("“{}” is no column here, and it does not say what to do with one. The columns are {}", x.raw, listed(&t.columns.iter().map(|c| c.name.clone()).collect::<Vec<_>>())));
    }
    let cols = |v: &[Tok]| { let mut c: Vec<usize> = vec![]; for x in v.iter().filter_map(|x| x.col) { if !c.contains(&x) { c.push(x) } } c };
    let place = |v: &[Tok], w: &[&str]| v.iter().position(|t| t.col.is_none() && w.contains(&&t.w[..]));
    let name = |k: usize| t.columns[k].name.clone();
    // The other causes that are only kept in mind
    let mut also = vec![];
    if let Some(k) = place(&v, &["controlling", "controlled", "adjusted", "adjusting", "adjust", "allowing", "holding", "keeping", "taking", "correcting", "corrected", "given", "account"]) { also = cols(&v[k..]); v.truncate(k) }
    let mut all = cols(&v);
    // Its groups were named, so the column is meant
    if has(&v, &["survival", "cox", "hazard", "hazards", "log-rank", "logrank"]) { for k in named { if !all.contains(&k) { all.push(k) } } }
    let refs_e = |xs: &[String]| Expr::list(refs.iter().filter(|r| xs.contains(&name(r.0))).map(|r| rule(&name(r.0), s(&*r.1))).collect());
    let guess = |words: &[&str], fine: &dyn Fn(usize) -> bool| { let fit = |k: &usize| { let n = fold(&t.columns[*k].name); words.iter().any(|w| if w.len() < 5 { n.split([' ', '_', '-']).any(|p| p == *w) } else { n.contains(w) }) && fine(*k) }; all.iter().copied().find(fit).or_else(|| (0..t.columns.len()).find(fit)) };

    // The only column of yes and no
    let only_yes = || { let v: Vec<usize> = (0..t.columns.len()).filter(|k| two(t, *k) && groups(&t.columns[*k], &(0..t.rows).filter(|r| !t.columns[*k].missing(*r)).collect::<Vec<_>>()).iter().all(|g| ["yes", "no", "0", "1", "true", "false"].contains(&&fold(g)[..]))).collect(); if let [k] = v[..] { Some(k) } else { None } };
    // ---------- times until something happens ----------
    let cox = has(&v, &["cox", "hazard", "hazards"]);
    let rank = has(&v, &["log-rank", "logrank"]) || has(&v, &["log"]) && has(&v, &["rank"]);
    if cox || rank || has(&v, &["survival", "kaplan", "kaplan-meier", "km", "survive"]) {
        let Some(event) = guess(&["event", "status", "died", "death", "dead", "censored", "censoring", "relapse", "relapsed", "failed", "failure", "churned", "churn", "deceased", "outcome", "broken", "broke", "alive", "survived", "cancelled", "canceled", "quit", "recovered", "infected", "sold", "defect", "happened"], &|k| two(t, k) || t.columns[k].kind != "text").or_else(only_yes) else { return Err(format!("Survival needs a column that says whether the event happened, such as died or status with 1 and 0. The columns are {}", listed(&t.columns.iter().map(|c| c.name.clone()).collect::<Vec<_>>()))) };
        let Some(time) = guess(&["time", "duration", "survival", "followup", "follow-up", "tenure", "days", "weeks", "months", "years", "day", "week", "month", "lifetime", "t"], &|k| k != event && t.columns[k].kind == "number") else { return Err("Survival needs a column with the time, such as time, days or months".into()) };
        let xs: Vec<usize> = all.iter().chain(&also).copied().filter(|k| ![event, time].contains(k)).collect();
        notes.push(format!("{} is read as the time and {} as whether the event happened", name(time), name(event)));
        let (a, b) = (s(name(time)), s(name(event)));
        if cox {
            let xs = if xs.is_empty() { let v: Vec<usize> = (0..t.columns.len()).filter(|k| ![event, time].contains(k) && !out.contains(k) && usable(t, *k)).collect(); if v.is_empty() { return Err("There is no column left that could make a difference".into()) } v } else { xs };
            let xs: Vec<String> = xs.into_iter().map(name).collect();
            let r = refs_e(&xs);
            return Ok(Some(Plan { call: Expr::call("CoxModelFit", vec![e.clone(), a, b, list(xs), r]), wrap: None, notes }));
        }
        if has(&v, &["mean", "average"]) { notes.push("The mean time is known only when everybody has had the event. So the median is given: the time after which half are left".into()) }
        // "survival curves by group" in a table whose only other column is called arm
        let xs = if xs.is_empty() && has(&v, &["group", "groups"]) { (0..t.columns.len()).filter(|k| ![event, time].contains(k) && t.columns[*k].kind != "number" && usable(t, *k)).take(1).collect() } else { xs };
        if xs.len() > 1 { return Err("Curves are drawn for the groups of one column. For several causes at once there is Cox's model: ask for a cox regression".into()) }
        let mut c = vec![e.clone(), a, b];
        if let Some(g) = xs.first() { if t.columns[*g].kind == "number" && groups(&t.columns[*g], &(0..t.rows).filter(|r| !t.columns[*g].missing(*r)).collect::<Vec<_>>()).len() > 6 { return Err(format!("{} has many different values and makes no groups. For numbers there is Cox's model: ask for a cox regression", name(*g))) } c.push(s(name(*g))) }
        if rank && c.len() < 4 { return Err("The log-rank test compares groups. Say by which column, as in log-rank test by treatment".into()) }
        let call = Expr::call(if rank { "LogRankTest" } else { "SurvivalModelFit" }, c);
        return Ok(Some(Plan { call: match moment { Some(m) if !rank => Expr::call("SurvivalAt", vec![call, m]), _ => call }, wrap: None, notes }));
    }
    // ---------- which is the outcome, and which are the causes ----------
    let odds_ratio = has(&v, &["odds"]) && has(&v, &["ratio", "ratios"]);
    let tilde = place(&v, &["~"]);
    let active = place(&v, &["affect", "affects", "influence", "influences", "impact", "impacts", "predict", "predicts", "explain", "explains", "drive", "drives", "determine", "determines", "change", "changes", "increase", "increases", "raise", "raises", "cause", "causes", "lower", "lowers", "reduce", "reduces", "matter", "matters", "help", "helps", "hurt", "hurts", "improve", "improves", "worsen", "worsens", "boost", "boosts"]);
    let of = place(&v, &["effect", "effects", "influence", "impact", "interaction"]);
    let parts = |k: usize| (cols(&v[..k]), cols(&v[k..]));
    let (y, xs): (Option<usize>, Vec<usize>) = if let Some(k) = tilde {
        let (a, b) = parts(k);
        (a.first().copied(), b)
    } else if let Some((a, b)) = of.filter(|k| cols(&v[..*k]).is_empty() || has(&v[..*k], &["does", "do", "have", "has"])).and_then(|k| { let on = k + place(&v[k..], &["on"])?; let (a, b) = parts(on); (!a.is_empty() && !b.is_empty()).then_some((a, b)) }) {
        (Some(b[0]), a.into_iter().chain(b[1..].iter().copied()).collect())
    } else if let Some((a, b)) = active.map(parts).filter(|(a, b)| !a.is_empty() && !b.is_empty()) {
        (Some(b[0]), a.into_iter().chain(b[1..].iter().copied()).collect())
    } else if let Some((a, b)) = place(&v, &["often", "likely"]).map(parts).filter(|(a, b)| !a.is_empty() && !b.is_empty()) {
        // Are smokers more often sick?
        (Some(b[0]), a)
    } else if odds_ratio {
        // "odds ratio of smoking for disease", or without the disease if only one other column is yes or no
        let k = place(&v, &["for", "on", "and"]).filter(|k| !cols(&v[*k..]).is_empty() && !cols(&v[..*k]).is_empty());
        match k {
            Some(k) if v[k].w == "for" || v[k].w == "on" => { let (a, b) = parts(k); (Some(b[0]), a.into_iter().chain(b[1..].iter().copied()).collect()) }
            _ => {
                let rest: Vec<usize> = (0..t.columns.len()).filter(|k| !all.contains(k) && two(t, *k)).collect();
                if place(&v, &["by"]).is_some() && all.len() > 1 { (Some(all[0]), all[1..].to_vec()) } else if let [y] = rest[..] { notes.push(format!("{} is taken as the outcome, the only other column of two kinds", name(y))); (Some(y), all.clone()) } else { return Err(format!("Say for which outcome, as in odds ratio of smoking for disease{}", if rest.is_empty() { String::new() } else { format!(". Here it could be {}", listed(&rest.into_iter().map(name).collect::<Vec<_>>())) })) }
            }
        }
    } else { (all.first().copied(), all.get(1..).unwrap_or(&[]).to_vec()) };
    // "do the diets differ in weight", "which diets differ": the groups are named, and what is compared is a column of numbers
    let apart = has(&v, &["differ", "differs", "different", "difference", "differences"]);
    let numbers: Vec<usize> = (0..t.columns.len()).filter(|k| t.columns[*k].kind == "number" && usable(t, *k)).collect();
    let (y, mut xs) = match (y, &xs[..], &numbers[..]) {
        (Some(g), [n], _) if apart && t.columns[g].kind != "number" && t.columns[*n].kind == "number" => (Some(*n), vec![g]),
        (Some(g), [], [n]) if apart && t.columns[g].kind != "number" => { notes.push(format!("{} is compared, the only column of numbers", name(*n))); (Some(*n), vec![g]) }
        _ => (y, xs),
    };
    let Some(y) = y else { return Err(format!("Say which column is to be explained, as in does {} depend on {}", t.columns.first().map_or("price", |c| &c.name[..]), t.columns.get(1).map_or("size", |c| &c.name[..]))) };
    if place(&v, &["depend", "depends"]).is_some_and(|k| cols(&v[..k]).is_empty() && all.len() == 1) { return Err(format!("Say what depends on {}, as in does {} depend on it", name(y), t.columns.iter().find(|c| c.name != name(y)).map_or("price", |c| &c.name[..]))) }
    xs.extend(also);
    xs.extend(given.iter().map(|g| g.0));
    let mut seen = vec![];
    xs.retain(|x| *x != y && !seen.contains(x) && { seen.push(*x); true });
    let tukey = has(&v, &["tukey", "tukey's", "hsd", "post-hoc", "pairwise"]) || has(&v, &["post"]) && has(&v, &["hoc"]) || apart && has(&v, &["which"]) && xs.len() == 1 && groups(&t.columns[xs[0]], &(0..t.rows).filter(|r| !t.columns[xs[0]].missing(*r)).collect::<Vec<_>>()).len() > 2;
    let anova = has(&v, &["anova"]) || has(&v, &["analysis"]) && has(&v, &["variance"]);
    // "compare fields in yield": the means are those of the column of numbers
    let y = if (tukey || anova) && t.columns[y].kind != "number" && xs.len() == 1 && t.columns[xs[0]].kind == "number" && has(&v, &["compare", "comparison", "between"]) { std::mem::replace(&mut xs[0], y) } else { y };
    if xs.is_empty() && v.iter().filter(|x| x.col == Some(y)).count() > 1 { return Err(format!("{} cannot be explained by itself. Name another column", name(y))) }
    if xs.is_empty() {
        xs = (0..t.columns.len()).filter(|k| *k != y && !out.contains(k) && usable(t, *k) && !(tukey && t.columns[*k].kind == "number")).collect();
        if xs.is_empty() { return Err(format!("There is no other column that could explain {}", name(y))) }
        let useless: Vec<String> = (0..t.columns.len()).filter(|k| *k != y && !xs.contains(k) && !out.contains(k)).map(name).collect();
        if t.columns.len() > 2 { notes.push(format!("No cause was named, so all other columns are taken: {}{}", listed(&xs.iter().map(|k| name(*k)).collect::<Vec<_>>()), if useless.is_empty() { String::new() } else { format!(". Not {}, which cannot be compared", listed(&useless)) })) }
    }
    if tukey {
        let [g] = xs[..] else { return Err("Tukey's test compares the groups of one column, as in tukey test of yield by field".into()) };
        return Ok(Some(Plan { call: Expr::call("TukeyTest", vec![e.clone(), s(name(y)), s(name(g))]), wrap: None, notes }));
    }
    let numeric = t.columns[y].kind == "number";
    let odds = has(&v, &["logistic", "logit", "odds", "chance", "probability"]) || !numeric;
    let count = has(&v, &["poisson"]);
    // One number against another is a line, which the area of tables draws with its points
    if out.is_empty() && !odds && !count && !anova && xs.len() == 1 && given.is_empty() && t.columns[xs[0]].kind == "number" && tilde.is_none() && has(&v, &["regression", "regress", "fit", "relationship", "relation"]) { return Ok(None) }
    if anova && !numeric { return Err(format!("{} is no column of numbers. An analysis of variance compares means", name(y))) }
    let mut rate = None;
    if count { if let Some(k) = place(&v, &["exposure", "offset", "per"]) { if let Some(c) = v[k..].iter().find_map(|x| x.col).filter(|c| *c != y) { xs.retain(|x| *x != c); rate = Some(c) } } }
    let mut names: Vec<String> = xs.iter().map(|k| name(*k)).collect();
    // size*city, or an interaction asked for in words
    let star = v.windows(3).find_map(|w| match (&w[0].col, &w[1].w[..], &w[2].col) { (Some(a), "*", Some(b)) if *a != y && *b != y => Some((*a, *b)), _ => None });
    let pair = star.or_else(|| if (has(&v, &["interaction", "interact", "factorial", "two-way"]) || has(&v, &["two"]) && has(&v, &["way"])) && xs.len() >= 2 { Some((xs[0], xs[1])) } else { None });
    if let Some((a, b)) = pair { names.push(format!("{}*{}", name(a), name(b))) }
    let r = refs_e(&names);
    let mut c = vec![e.clone(), s(name(y)), list(names)];
    if !r.args().is_empty() || rate.is_some() { c.push(r) }
    if let Some(k) = rate { c.push(s(name(k))) }
    let call = Expr::call(if count { "PoissonModelFit" } else if odds { "LogitModelFit" } else { "LinearModelFit" }, c);
    if anova { return Ok(Some(Plan { call: Expr::call("AnovaTable", vec![call]), wrap: None, notes })) }
    let wrap = if given.is_empty() { None } else {
        let left: Vec<String> = xs.iter().filter(|x| !given.iter().any(|g| g.0 == **x)).map(|k| name(*k)).collect();
        if !left.is_empty() { return Err(format!("For a prediction a value of {} is needed too", listed(&left))) }
        Some(Expr::list(given.into_iter().map(|g| rule(&name(g.0), g.1)).collect()))
    };
    Ok(Some(Plan { call, wrap, notes }))
}
/// "how much does price rise per 10 size" and "change in price when size goes up by 10": the question without the step, and the step
fn stepped(q: &str) -> Option<(String, String)> {
    let w: Vec<&str> = q.trim().trim_end_matches(['?', '.']).split_whitespace().collect();
    let k = w.windows(2).position(|x| number(x[1]).is_some() && ["per", "by"].contains(&&fold(x[0])[..]))?;
    let low: Vec<String> = w.iter().map(|x| fold(x)).collect();
    let has = |v: &[&str]| low.iter().any(|x| v.contains(&&x[..]));
    if !has(&["rise", "rises", "change", "changes", "increase", "increases", "grow", "grows", "fall", "falls", "drop", "drops", "goes", "go", "slope"]) { return None }
    // "by" stands behind the verb, and "per" in front of the column
    let from = if low[k] == "by" { k } else { k + 1 };
    Some((w.iter().enumerate().filter(|(j, _)| *j < from || *j > k + 1).map(|x| *x.1).collect::<Vec<_>>().join(" "), w[k + 1].to_string()))
}
pub fn question(cx: &mut Cx, a: &[Expr]) -> R {
    let q = a[0].as_str().unwrap_or("");
    if q.len() > 1000 { return cx.refuse(No::Input, "This question is too long") }
    let pasted = a[1].as_str().is_some();
    let t = if pasted { cx.value(&Expr::call("SemanticImportString", vec![a[1].clone()]))? } else { a[1].clone() };
    let Some(table) = Table::of(&t) else { return cx.refuse(No::Input, "This text is no table with named columns") };
    cx.spend((q.len() * table.columns.len() * 20 + table.rows * table.columns.len() * 40) as u64)?;
    // "adjusted r squared of price on size and city" is one figure of the regression
    let low = q.to_ascii_lowercase();
    let figure = [("adjusted r squared of ", "AdjustedRSquared"), ("adjusted r-squared of ", "AdjustedRSquared"), ("adjusted r2 of ", "AdjustedRSquared")].iter().find(|f| low.starts_with(f.0));
    let asked = figure.map(|f| format!("model of {}", &q[f.0.len()..]));
    // "per 10 size" is a step and no size of 10
    let steps = stepped(asked.as_deref().unwrap_or(q));
    if let Some((_, n)) = &steps { cx.note(say!("This is for a step of 1. For {n} it is {n} times as much", n)) }
    match plan(steps.as_ref().map(|x| &*x.0).or(asked.as_deref()).unwrap_or(q), &t, &table) {
        Ok(Some(p)) if figure.is_some() && p.wrap.is_none() && p.call.head_name() == Some("LinearModelFit") => Ok(Out::Eval(Expr::call("ModelValue", vec![p.call, s(figure.map_or("", |f| f.1))]))),
        Ok(Some(p)) => {
            for n in p.notes { cx.note(say!("{n}", n)) }
            Ok(Out::Eval(match p.wrap { Some(w) => Expr::call("ModelPredict", vec![p.call, w]), None => p.call }))
        }
        Ok(None) if pasted => Ok(Out::Eval(Expr::call("TabularQuestion", a.to_vec()))),
        Ok(None) => cx.refuse(No::Input, "One number against another is a line: ask for LineOfBestFit of the table"),
        // The area of tables may understand it
        Err(t) => match if pasted { cx.attempt(&Expr::call("TabularQuestion", a.to_vec()), 20_000_000)?.ok() } else { None } { Some(v) => Ok(Out::Done(v)), None => cx.refuse(No::Input, say!("{t}", t)) },
    }
}
// ---------- typed without a table ----------
/// `6, 6, 6+, 7, 10+`, or groups: `drug: 6, 7+, 10; placebo: 1, 1, 2+`
pub fn times(t: &str) -> Option<Expr> {
    // "A: 5, 8, 12+ B: 1, 2, 3": the word before a colon begins a group
    let parted = (!t.contains(';') && t.matches(':').count() > 1).then(|| t.split_whitespace().enumerate().map(|(k, w)| format!("{}{w}", if k > 0 && w.ends_with(':') { "; " } else { " " })).collect::<String>().replace(",;", ";").replace(" vs;", ";").replace(" and;", ";"));
    let t = parted.as_deref().unwrap_or(t).trim();
    let groups: Vec<&str> = if t.contains(';') { t.split(';').collect() } else if t.contains(" vs ") { t.split(" vs ").collect() } else { t.split(" and ").collect() };
    // "3, 5+ and 8" is one row
    let groups = if groups.len() > 1 && groups.iter().any(|g| g.split([',', ' ']).filter(|p| !p.is_empty()).count() < 2) { vec![t] } else { groups };
    let v = groups.iter().enumerate().map(|(k, g)| {
        let (n, g) = g.split_once(':').map_or((if groups.len() > 1 { format!("group {}", k + 1) } else { String::new() }, *g), |(n, g)| (n.trim().to_string(), g));
        let v = g.replace(" and ", ",").split([',', ' ']).map(str::trim).filter(|p| !p.is_empty()).map(|p| { let (x, e) = p.strip_suffix(['+', '*']).map_or((p, 1), |x| (x, 0)); Some(Expr::list(vec![number(x)?, Expr::from(e)])) }).collect::<Option<Vec<_>>>()?;
        Some(rule(&n, Expr::list(v)))
    }).collect::<Option<Vec<_>>>()?;
    Some(Expr::list(v)).filter(is_times)
}
pub fn is_times(e: &Expr) -> bool {
    e.is_list() && !e.args().is_empty() && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str().is_some() && r[1].is_list() && r[1].args().len() > 1 && r[1].args().iter().all(|p| matches!(p.args(), [t, e] if num(t).is_some() && (e.is_int(0) || e.is_int(1))))))
}
pub fn said_times(e: &Expr) -> String {
    e.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| { let v = r[1].args().iter().take(12).map(|p| format!("{}{}", num(&p.args()[0]).unwrap_or(0.0), if p.args()[1].is_int(0) { "+" } else { "" })).collect::<Vec<_>>().join(", "); let n = r[0].as_str().unwrap_or(""); if n.is_empty() { v } else { format!("{n}: {v}") } }).collect::<Vec<_>>().join("; ")
}
/// `20 of 100 and 10 of 100`, `20/100 vs 10/100`, `a = 20, b = 80, c = 10, d = 90`
pub fn counts(t: &str) -> Option<Expr> {
    let t = fold(t);
    let low = t.replace(" out of ", "/").replace(" of ", "/").replace(" in ", "/").replace(" from ", "/");
    let v: Vec<Expr> = low.split([' ', ',', ';', '|', '=', '(', ')', '[', ']', '{', '}', '/']).filter(|p| !p.is_empty()).filter_map(|p| if p.bytes().all(|b| b.is_ascii_digit()) { p.parse::<i64>().ok().map(Expr::from) } else { None }).collect();
    let [a, b, c, d] = &v[..] else { return None };
    let words: Vec<&str> = low.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).collect();
    let shares = low.matches('/').count() == 2;
    let ok = if shares { ["and", "vs", "versus", "against", "to"] } else { ["a", "b", "c", "d", "and"] };
    if !words.iter().all(|w| ok.contains(w)) { return None }
    let whole = |a: &Expr, b: &Expr| if shares { b.clone() } else { Expr::from(a.as_i64().unwrap_or(0).saturating_add(b.as_i64().unwrap_or(0))) };
    Some(Expr::list(vec![Expr::list(vec![a.clone(), whole(a, b)]), Expr::list(vec![c.clone(), whole(c, d)])])).filter(is_counts)
}
/// `odds ratio if 30 of 80 smokers and 10 of 90 non smokers got ill`, `how much riskier is 12 out of 200 than 4 out of 200`:
/// two counts that are each of a whole, and a word for what is wanted. The rest names the groups.
pub fn share_story(t: &str) -> Option<Expr> {
    let low = fold(t);
    let odds = low.contains("odds ratio");
    if !odds && !["relative risk", "risk ratio", "riskier", "more likely", "less likely", "higher risk", "lower risk", "more often"].iter().any(|w| low.contains(w)) || low.contains("percent") || low.contains(['%', '\n', '±', '.']) && low.trim_end_matches(['.', '?']).contains(['%', '\n', '±', '.']) { return None }
    let w: Vec<&str> = low.split([' ', ',', '?', ':', ';']).filter(|w| !w.is_empty()).collect();
    let int = |k: usize| w.get(k).and_then(|w| w.parse::<i64>().ok());
    let mut v = vec![];
    let mut k = 0;
    while k < w.len() {
        if let Some(a) = int(k) {
            let skip = if matches!(w.get(k + 1), Some(&"of" | &"in")) { k + 2 } else if w.get(k + 1) == Some(&"out") && w.get(k + 2) == Some(&"of") { k + 3 } else { return None };
            let skip = if w.get(skip) == Some(&"the") { skip + 1 } else { skip };
            v.push(Expr::list(vec![Expr::from(a), Expr::from(int(skip)?)]));
            k = skip;
        } else if w[k].contains(|c: char| c.is_ascii_digit()) || ["years", "after", "days", "adjusted", "not", "didn't", "didnt"].contains(&w[k]) { return None }
        k += 1;
    }
    let c = Expr::list(v);
    is_counts(&c).then(|| Expr::call(if odds { "OddsRatio" } else { "RelativeRisk" }, vec![c]))
}
fn told_call(e: &Expr) -> &Expr { e.args_of("Findings").and_then(|r| r.first()?.args_of("Hold")?.first()).unwrap_or(e) }
pub fn is_share_story(e: &Expr) -> bool { matches!(told_call(e).head_name(), Some("OddsRatio" | "RelativeRisk")) }
pub fn said_share(e: &Expr) -> String {
    let e = told_call(e);
    format!("the {} of {}", if e.head_name() == Some("OddsRatio") { "odds ratio" } else { "relative risk" }, e.args().first().map_or(String::new(), said_counts))
}
pub fn is_counts(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && (0..2).all(|k| e.at(k).is_some_and(|p| { let v: Vec<i64> = (0..p.len()).filter_map(|k| p.at(k)?.as_i64()).collect(); p.is_list() && p.len() == 2 && matches!(v[..], [a, n] if a >= 0 && n > 0 && a <= n && n < 1 << 50) }))
}
pub fn said_counts(e: &Expr) -> String {
    let one = |k: usize| e.at(k).map_or(String::new(), |p| format!("{} of {}", p.at(0).map_or(String::new(), |x| x.to_string()), p.at(1).map_or(String::new(), |x| x.to_string())));
    format!("{} and {}", one(0), one(1))
}
// ---------- words ----------
const WORDS: &[(&str, &[&str], &str)] = &[
    ("linear regression with several causes", &["multiple regression", "multiple linear regression", "linear model", "multivariable regression"], "A linear model explains a number, such as a price, as a start value plus so much for each square metre, each room and each city. Every figure is meant with the other causes staying the same."),
    ("logistic regression", &["logistic regression", "logit model", "logit", "logistic model"], "Logistic regression explains an outcome of two kinds, such as bought or not. Each cause multiplies the odds of it, and the chance always stays between 0 and 100%."),
    ("odds ratio", &["odds ratio", "odds ratios", "odds"], "Odds compare how often something happens with how often it does not: 20 of 100 are odds of 20 to 80, or 0.25. An odds ratio divides the odds of two groups; 1 means no difference. For rare things it is nearly the ratio of the chances, for frequent ones it lies further from 1."),
    ("relative risk", &["relative risk", "risk ratio", "odds ratio vs relative risk", "odds ratio and relative risk", "relative risk and odds ratio", "relative risk vs odds ratio"], "The relative risk divides the share in one group by the share in another: 20% against 10% is 2. The odds ratio of the same groups is 2.25, because it compares odds and not shares."),
    ("hazard ratio", &["hazard ratio", "hazard ratios", "cox model", "cox regression", "proportional hazards"], "A hazard ratio compares how fast something happens in two groups among those for whom it has not happened yet. 2 means twice as fast at each moment. Cox's model finds it and supposes that it stays the same all the time."),
    ("survival curve", &["survival curve", "kaplan-meier curve", "kaplan-meier", "kaplan meier curve", "kaplan meier", "survival analysis", "kaplan-meier estimator"], "A survival curve shows for how large a share an event has not happened yet: a death, a repair, the end of a contract. It falls by a step at each event. Kaplan and Meier's way also uses those who were watched only for some time."),
    ("censoring", &["censoring", "censored data", "censored", "right censoring", "censored observation"], "A time is censored if the event had not happened when the watching ended: it is only known that it took longer. Such rows are written with a + and still count for the time that they were watched."),
    ("confounder", &["confounder", "confounding", "confounding variable", "confounders", "lurking variable"], "A confounder stands behind both cause and outcome, and makes them go together: ice cream sales and sunburns both rise with sunshine. A model can only allow for the confounders that are in the table."),
    ("interaction", &["interaction effect", "interaction term", "statistical interaction"], "Two causes interact if the effect of one depends on the other: a fertiliser that helps only where there is enough water. In a model it is written as water*fertiliser."),
    ("multicollinearity", &["multicollinearity", "collinearity", "vif", "variance inflation factor"], "Causes are collinear if they go up and down together, such as size and number of rooms. A model then cannot tell which of them matters, and both figures become uncertain. The variance inflation factor (VIF) measures it."),
    ("reference group", &["reference group", "reference category", "reference level", "dummy variable", "dummy variables", "dummy coding"], "Groups such as cities have no numbers. One of them becomes the reference group, and each other group gets a column of 0 and 1, whose figure is its difference from the reference group."),
    ("R squared", &["r squared", "r-squared", "r^2", "r2", "r²", "coefficient of determination", "adjusted r squared", "share explained"], "R squared says for how large a share the ups and downs of the outcome go along with the causes: 0 is nothing, 1 is all of it. It rises with every cause that is added, even a useless one, which the adjusted R squared allows for. A high value is no proof of a cause."),
    ("the slope of a regression", &["slope in a linear regression", "slope of a regression", "slope of a regression line", "slope of the regression line", "slope in a regression", "regression slope", "regression coefficient", "coefficient in a linear regression", "coefficient in a regression", "coefficients of a regression", "slope in linear regression", "coefficient in linear regression"], "The slope says by how much the outcome is higher, on average, where the cause is higher by 1. With a price in euros and a size in square metres it is in euros for each square metre. In a model with several causes the others are held still. It says what goes along with what, and does not prove that one makes the other."),
    ("dependence and cause", &["dependence and cause", "correlation and causation", "correlation vs causation", "correlation and cause", "does correlation imply causation", "does correlation mean causation", "does a high r squared prove cause", "does a high r squared prove causation", "does a high r squared mean causation", "does regression prove causation", "does a regression prove cause", "does a significant coefficient prove a cause"], "Two things that go up and down together need not cause each other. Something third can stand behind both, the cause can run the other way, or it is chance. That holds for a correlation, for a high R squared and for a small p. A cause is shown by an experiment in which chance decides who gets what, or by much care with everything else that differs."),
    ("overfitting", &["overfitting", "overfit", "overfitted model", "over-fitting"], "A model is overfitted if it has so many causes for so few rows that it follows chance: it fits these rows well and new ones badly. As a rule of thumb take at least 10 rows for each figure that has to be found."),
    ("adjusted for", &["adjusted for", "adjusting", "adjusted", "controlled for", "controlling for", "holding constant", "all else equal", "adjusted odds ratio", "adjusted for confounders"], "Adjusted for age means: compared as if the ages were the same. The model holds that cause still while it looks at another one. It can only do so for causes that are in the table."),
    ("complete separation", &["complete separation", "perfect separation", "quasi-complete separation", "separation"], "There is complete separation if a cause tells an outcome of two kinds without a mistake, such as every customer above 60 stayed. The best odds ratio is then infinite, and programs that give a figure all the same give a meaningless one."),
];
/// For the index: a text without one of these is none of this kind.
pub fn terms(f: &mut dyn FnMut(&str)) {
    WORDS.iter().for_each(|w| { f(w.0); w.1.iter().for_each(|w| f(w)) })
}
pub fn term(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_end_matches('?').trim().trim_start_matches("the ").trim_start_matches("an ").trim_start_matches("a ");
    let t = if let Some(x) = ["adjusted for ", "controlled for ", "adjusting for ", "controlling for "].iter().find(|x| t.starts_with(**x)).filter(|x| t[x.len()..].split(' ').count() < 4) { &x[..x.len() - 1] } else { t };
    WORDS.iter().find(|w| w.1.contains(&t) || w.0 == t).map(|w| s(w.0))
}
pub fn is_term(e: &Expr) -> bool { e.as_str().is_some_and(|t| WORDS.iter().any(|w| w.0 == t)) }
pub fn is_told(e: &Expr) -> bool { is_term(e.args_of("ModelTerm").and_then(|a| a.first()).unwrap_or(e)) || e.as_str().is_some_and(|t| WORDS.iter().any(|w| w.2 == t)) }
pub fn explain(_: &mut Cx, a: &[Expr]) -> R { Ok(Out::Done(WORDS.iter().find(|w| a[0].as_str() == Some(w.0)).map_or(Expr::sym("None"), |w| s(w.2)))) }
pub fn guide(_: &mut Cx, _: &[Expr]) -> R {
    let row = |v: [&str; 3]| Expr::list(v.map(s).to_vec());
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list(vec![
        row(["the outcome is", "model", "ask"]), row(["a number", "linear model", "does price depend on size and city"]), row(["a number, in groups", "analysis of variance", "anova of yield by field and fertiliser"]), row(["yes or no", "logistic regression", "logistic regression of churn on age and plan"]),
        row(["a count", "Poisson regression", "poisson regression of accidents on speed"]), row(["the time until something", "survival curves", "survival curves by group"]), row(["the time, with several causes", "Cox's model", "cox regression with age and treatment"]),
    ])])))
}

/// Columns typed one after the other: `logistic regression hours 1 2 3 4 5 6 pass 0 0 1 0 1 1`, `multiple regression y = 1, 3, 4, 6
/// on x1 = 0 1 1 2 and x2 = 0 0 1 1`. What is explained stands before `on`, is called y, or is the only column of 0 and 1
pub fn typed_columns(t: &str) -> Option<Expr> {
    let low = fold(t);
    let low = low.trim_start_matches("fit ").trim_start_matches("a ");
    let (kind, r) = [("logistic regression", "LogitModelFit"), ("poisson regression", "PoissonModelFit"), ("multiple linear regression", "LinearModelFit"), ("multiple regression", "LinearModelFit")].iter().find_map(|(w, f)| Some((*f, low.strip_prefix(w)?)))?;
    let mut columns: Vec<(String, Vec<Expr>)> = vec![];
    let mut on = None;
    for w in r.split([' ', ',', ';', ':', '=', '(', ')', '{', '}', '[', ']']).map(|w| w.trim_end_matches(['?', '.'])).filter(|w| !w.is_empty()) {
        if let Some(x) = number(w) { columns.last_mut()?.1.push(x); continue }
        match w {
            "on" | "for" | "against" | "by" if columns.len() == 1 && on.is_none() => on = Some(()),
            "of" | "and" | "with" | "from" | "where" | "the" => {}
            _ if w.starts_with(char::is_alphabetic) && w.len() < 24 && columns.last().is_none_or(|c| !c.1.is_empty()) && !columns.iter().any(|c| c.0 == w) => columns.push((w.into(), vec![])),
            _ => return None,
        }
    }
    let n = columns.first()?.1.len();
    if n < 3 || columns.len() < 2 || columns.len() > 10 || columns.iter().any(|c| c.1.len() != n) { return None }
    let two: Vec<usize> = (0..columns.len()).filter(|k| columns[*k].1.iter().all(|x| x.is_int(0) || x.is_int(1))).collect();
    let y = if on.is_some() { 0 } else if let Some(k) = columns.iter().position(|c| c.0 == "y") { k } else if let ("LogitModelFit", [k]) = (kind, &two[..]) { *k } else { return None };
    let xs = (0..columns.len()).filter(|k| *k != y).map(|k| s(&*columns[k].0)).collect();
    let y = s(&*columns[y].0);
    Some(Expr::call(kind, vec![Expr::call("Tabular", vec![Expr::list(columns.into_iter().map(|(n, v)| rule(&n, Expr::list(v))).collect())]), y, Expr::list(xs)]))
}
fn fitted(e: &Expr) -> &Expr { e.args_of("FittedModel").and_then(|a| a.first()?.args_of("Hold")?.first()).unwrap_or(e) }
pub fn is_typed(e: &Expr) -> bool { let e = fitted(e); matches!(e.head_name(), Some("LogitModelFit" | "PoissonModelFit" | "LinearModelFit")) && e.args().len() > 2 }
pub fn said_typed(e: &Expr) -> String {
    let e = fitted(e);
    let xs: Vec<String> = e.args().get(2).map_or(vec![], |l| l.args().iter().filter_map(|x| x.as_str().map(String::from)).collect());
    format!("{} of {} on {}", match e.head_name() { Some("LogitModelFit") => "logistic regression", Some("PoissonModelFit") => "Poisson regression", _ => "linear regression" }, e.args().get(1).and_then(Expr::as_str).unwrap_or(""), listed(&xs))
}
/// Which of two models the AIC prefers, and how clearly
pub fn better(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(x), Some(y)) = (num(&a[0]), num(&a[1])) else { return cx.refuse(No::Input, "Give two numbers, as in 210 and 215") };
    cx.note("This holds only if both models were fitted to the same rows and the same outcome. It says which of the two is better, and not that either is good");
    let (d, low) = ((x - y).abs(), x.min(y));
    let text = if d == 0.0 { "Both models are equally well supported".to_string() } else {
        format!("The model with AIC {} is better: the other one is {} as well supported, by exp(-{}/2){}", figure(low), crate::model::percent((-d / 2.0).exp()), figure(d), if d < 2.0 { ". A difference below 2 decides nothing" } else { "" })
    };
    Ok(Out::Done(s(text)))
}
/// The share that has had the illness when it is over: z = 1 - exp(-r z), by halving
pub fn final_size(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(r) = num(&a[0]).filter(|r| *r > 0.0 && r.is_finite()) else { return cx.refuse(No::Input, "R0 is a number above 0") };
    if r <= 1.0 { return cx.refuse(No::Undefined, "With R0 of 1 or less each case infects at most one other, so the illness dies out and there is no large outbreak") }
    // Above the root the right side lags behind z, and below it is ahead
    let (mut lo, mut hi) = (1e-9_f64.max((r - 1.0) / (r * r)), 1.0);
    for _ in 0..200 { let z = 0.5 * (lo + hi); if 1.0 - (-r * z).exp() > z { lo = z } else { hi = z } }
    cx.note("This is for a population in which nobody is immune at first, everybody meets everybody alike, and nobody changes what they do. Real outbreaks mostly stay smaller");
    Ok(Out::Done(Expr::real(0.5 * (lo + hi))))
}
