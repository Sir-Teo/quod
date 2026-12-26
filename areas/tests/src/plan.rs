//! Before and after a test: how many people, what a paper says, many tests at once, and which test there is for a question.
use crate::{out::*, read::*};
use quod_area::tails as dist;
use quod_area::forms::{chance, figure};
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;

/// A table from columns of values.
pub fn tabular(cx: &mut Cx, v: Vec<(&str, Vec<Expr>)>) -> R {
    let _ = cx;
    Ok(Out::Eval(Expr::call("Tabular", vec![Expr::list(v.into_iter().map(|(n, c)| rule(n, Expr::list(c))).collect())])))
}
/// S. Holm (1979): the smallest p times all of them, the next one times one fewer, and never less than the one before.
pub fn holm(p: &[f64]) -> Vec<f64> {
    let mut at: Vec<usize> = (0..p.len()).collect();
    at.sort_by(|a, b| p[*a].total_cmp(&p[*b]));
    let (mut out, mut last) = (vec![0.0; p.len()], 0f64);
    for (k, j) in at.into_iter().enumerate() { last = last.max((p[j] * (p.len() - k) as f64).min(1.0)); out[j] = last; }
    out
}
/// Y. Benjamini and Y. Hochberg (1995): how many of the ones called significant are expected to be false.
fn hochberg(p: &[f64]) -> Vec<f64> {
    let mut at: Vec<usize> = (0..p.len()).collect();
    at.sort_by(|a, b| p[*b].total_cmp(&p[*a]));
    let (mut out, mut last) = (vec![0.0; p.len()], 1f64);
    for (k, j) in at.into_iter().enumerate() { last = last.min(p[j] * p.len() as f64 / (p.len() - k) as f64); out[j] = last; }
    out
}
pub fn correct(cx: &mut Cx, a: &[Expr]) -> R {
    let p = data(&a[0]);
    cx.spend(100 * p.len() as u64)?;
    cx.rests_on(quod_area::Basis::Machine);
    let c = |v: Vec<f64>| v.into_iter().map(real).collect::<Vec<_>>();
    let l = percent(alpha(&a[1]));
    let (h, b) = (holm(&p), hochberg(&p));
    let few = |v: &[f64]| v.iter().filter(|x| **x < alpha(&a[1])).count();
    cx.note(say!("Below {l} are {n} of {m} as they stand, {h} after Holm and {b} after Benjamini and Hochberg", l, n = few(&p), m = p.len(), h = few(&h), b = few(&b)));
    cx.note("Bonferroni and Holm keep the chance of even one false alarm small, and Holm never finds less. Benjamini and Hochberg allow a small part of the findings to be false, which suits a search among many");
    tabular(cx, vec![("p", (0..p.len()).filter_map(|k| a[0].at(k)).collect()), ("Bonferroni", c(p.iter().map(|x| (x * p.len() as f64).min(1.0)).collect())), ("Holm", c(h.clone())), ("Benjamini-Hochberg", c(b)), ("Holds after Holm", h.iter().map(|x| s(if *x < alpha(&a[1]) { "yes" } else { "no" })).collect())])
}

// ---------- how many ----------
fn planned(cx: &mut Cx) {
    cx.note("Power is how often such a study finds the difference, if it is really that large. Take the smallest difference that would matter, not the one you hope for");
}
/// The smallest whole number from `from` on with enough power.
fn least(cx: &mut Cx, power: f64, f: impl Fn(f64) -> f64) -> R<i64> {
    cx.spend(3_000_000)?;
    let mut hi = 2i64;
    while f(hi as f64) < power { hi *= 2; if hi > 1 << 33 { return cx.refuse(No::Unsupported, "So small a difference would take more than eight billion values"); } }
    let mut lo = 1;
    while hi - lo > 1 { let m = lo + (hi - lo) / 2; if f(m as f64) < power { lo = m } else { hi = m } }
    Ok(hi)
}
/// Beyond so many degrees of freedom the t curve is the normal one to all digits that count here.
fn power_of(d: f64, n: f64, two: bool, level: f64) -> f64 {
    let (e, df) = if two { (d * (n / 2.0).sqrt(), 2.0 * n - 2.0) } else { (d * n.sqrt(), n - 1.0) };
    if e > 30.0 { return 1.0 }
    if df > 20_000.0 { let c = dist::normal_place(level / 2.0); return dist::normal(c - e) + dist::normal(c + e) }
    dist::t_power(e, df, level, true)
}
pub fn size_t(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, power, level) = (num(&a[0]).unwrap_or(0.5).abs(), num(&a[1]).unwrap_or(0.8), alpha(&a[2]));
    let n = least(cx, power, |n| if n < 2.0 { 0.0 } else { power_of(d, n, true, level) })?;
    let m = least(cx, power, |n| if n < 2.0 { 0.0 } else { power_of(d, n, false, level) })?;
    planned(cx);
    cx.note(say!("For a two-sided t test at the {l} level and an effect of {d} standard deviations", l = percent(level), d = figure(d)));
    cx.rests_on(quod_area::Basis::Machine);
    Ok(Out::Done(Expr::list(vec![rule("in each of two groups", Expr::from(n)), rule("in both together", Expr::from(2 * n)), rule("pairs, if the same people are measured twice", Expr::from(m)), rule("power with that many", s(percent(power_of(d, n as f64, true, level))))])))
}
pub fn power(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, n, level) = (num(&a[0]).unwrap_or(0.5).abs(), num(&a[1]).unwrap_or(2.0), alpha(&a[2]));
    cx.spend(200_000)?;
    planned(cx);
    cx.rests_on(quod_area::Basis::Machine);
    let (two, one) = (power_of(d, n, true, level), power_of(d, n, false, level));
    cx.note(say!("Effect {d}, {n} in each group, two-sided at the {l} level. If those {n} are pairs or one group, the power is {p}", d = figure(d), n = n as i64, l = percent(level), p = percent(one)));
    // Ten digits: the last ones of the sum are no better than that
    Ok(Out::Done(real((two * 1e10).round() / 1e10)))
}
pub fn size_shares(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q, power, level) = (num(&a[0]).unwrap_or(0.0), num(&a[1]).unwrap_or(0.0), num(&a[2]).unwrap_or(0.8), alpha(&a[3]));
    if p == q { return cx.refuse(No::Input, "Two equal shares have no difference that could be found"); }
    let (x, y, m) = (dist::normal_place(level / 2.0), dist::normal_place(1.0 - power), (p + q) / 2.0);
    let n = ((x * (2.0 * m * (1.0 - m)).sqrt() + y * (p * (1.0 - p) + q * (1.0 - q)).sqrt()) / (p - q)).powi(2);
    if n > 1e12 { return cx.refuse(No::Unsupported, "These shares are so close that no study could tell them apart"); }
    planned(cx);
    cx.note(say!("To tell {p} from {q} with a power of {w}, two-sided at the {l} level, by the normal curve", p = percent(p), q = percent(q), w = percent(power), l = percent(level)));
    cx.rests_on(quod_area::Basis::Machine);
    Ok(Out::Done(Expr::list(vec![rule("in each of two groups", Expr::from(n.ceil() as i64)), rule("in both together", Expr::from(2 * n.ceil() as i64))])))
}

// ---------- borders ----------
/// The place on a curve beyond which the level lies.
fn border(cx: &mut Cx, level: f64) -> R<()> {
    cx.spend(100_000)?;
    cx.rests_on(quod_area::Basis::Machine);
    cx.note(say!("A test at the {l} level is significant if its figure lies beyond this", l = percent(level)));
    Ok(())
}
/// Ten digits, because the search ends in the last ones.
fn ten(x: f64) -> Expr {
    let k = 10f64.powi(9 - x.abs().max(1e-300).log10().floor() as i32);
    real((x * k).round() / k)
}
pub fn border_t(cx: &mut Cx, a: &[Expr]) -> R {
    let (df, l) = (num(&a[0]).unwrap_or(1.0), alpha(&a[1]));
    border(cx, l)?;
    Ok(Out::Done(Expr::list(vec![rule("two-sided", ten(dist::t_place(l / 2.0, df))), rule("one-sided", ten(dist::t_place(l, df)))])))
}
pub fn border_chi(cx: &mut Cx, a: &[Expr]) -> R {
    let (df, l) = (num(&a[0]).unwrap_or(1.0), alpha(&a[1]));
    border(cx, l)?;
    Ok(Out::Done(ten(dist::place(|x| dist::chi(x, df), l, 0.0, 10.0))))
}
pub fn border_f(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, n, l) = (num(&a[0]).unwrap_or(1.0), num(&a[1]).unwrap_or(1.0), alpha(&a[2]));
    border(cx, l)?;
    cx.note("The first number belongs to the groups, above the fraction, and the second to the values within them");
    Ok(Out::Done(ten(dist::place(|x| dist::f(x, m, n), l, 0.0, 10.0))))
}
/// What one p says, and what it does not.
pub fn p_means(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, l) = (num(&a[0]).unwrap_or(1.0), alpha(&a[1]));
    cx.note("The level is settled before the test. Just below and just above it the evidence is nearly the same");
    cx.note("How large the difference is and whether it matters, p does not say. An interval says more");
    let head = if p < l { format!("Significant at the {} level", percent(l)) } else { format!("Not significant at the {} level, which is no proof that there is nothing", percent(l)) };
    Ok(Out::Done(s(format!("{head}. If there were really nothing to find, chance alone would give data at least this far off in about {} of studies. It is not the chance that there is nothing, nor is {} the chance that you are right", percent(p), percent(1.0 - p)))))
}

// ---------- a line of a paper ----------
pub fn check(cx: &mut Cx, a: &[Expr]) -> R {
    let e = a[0].args();
    let printed = |k: usize| e[k].as_str().and_then(digits).unwrap_or((0.0, 2));
    let (name, df, x, half) = (e[0].as_str().unwrap_or(""), data(&e[1]), printed(2).0.abs(), 0.5 * 10f64.powi(-printed(2).1));
    if name == "r" && x > 1.0 { return cx.refuse(No::Input, "A correlation lies between -1 and 1"); }
    let p = |x: f64| { let x = x.max(0.0); match name {
        "t" => 2.0 * dist::t(x, df[0]), "z" => 2.0 * dist::normal(x), "f" => dist::f(x, df[0], df[1]), "chi2" => dist::chi(x, df[0]),
        _ => if x >= 1.0 { 0.0 } else { 2.0 * dist::t(x * (df[0] / (1.0 - x * x)).sqrt(), df[0]) },
    }.min(1.0) };
    // What was printed is rounded, and so is p
    let (now, hi, lo) = (p(x), p(x - half), p(x + half));
    let (said, slip) = (printed(4).0, 0.5 * 10f64.powi(-printed(4).1));
    let fits = |k: f64| { let (l, h) = (lo * k, hi * k); match e[3].as_str() { Some("<") => l < said, Some(">") => h > said, _ => h >= said - slip * (1.0 + 1e-9) && l <= said + slip * (1.0 + 1e-9) } };
    let both = matches!(name, "t" | "z" | "r");
    let (ok, one) = (fits(1.0), both && fits(0.5));
    let turns = !ok && match e[3].as_str() { Some("=") => (said < 0.05) != (now < 0.05), Some("<") => said <= 0.05 && now >= 0.05, _ => now < 0.05 };
    let text = if ok { format!("This fits: {} is what the figures give{}", p_text(now), if both { " on both sides" } else { "" }) } else if one { format!("This fits only a one-sided test: on both sides {}, on one side {}", p_text(now), p_text(now / 2.0)) } else { format!("This does not fit: the figures give {}{}", p_text(now), if both { " on both sides" } else { "" }) };
    cx.note("Figures in papers are rounded, and that is allowed for. A line that does not fit is a reason to ask, and no proof of a fault");
    if turns { cx.note(if one { "On both sides this would not be significant at the 5% level" } else { "It also changes whether this is significant at the 5% level" }); }
    let mut r = Result::new("CheckReport", "a figure from a paper, worked out again").says(text).row("P", real(now));
    if both { r = r.called("P1", "p, one-sided", real(now / 2.0)); }
    r.row("given", s(format!("p {} {}", e[3].as_str().unwrap_or(""), chance(said).replace("less than 0.000001", "0")))).row("fits", s(if ok { "yes" } else if one { "one-sided only" } else { "no" })).end(cx, a)
}

// ---------- which test ----------
struct Case { words: &'static [&'static str], test: &'static str, name: &'static str, else_: &'static str, ask: &'static str }
/// Two groups, more, pairs, one group, shares, relations: what there is for each, and what to take if the bell curve is no good.
const CASES: [(&str, Case); 9] = [
    ("two groups", Case { words: &["two groups", "2 groups", "two independent groups", "two samples", "two means", "two averages", "men and women", "treatment and control", "control group"], test: "Welch's t test", name: "TTest", else_: "MannWhitneyTest", ask: "t test 5, 7, 8 and 9, 10, 12" }),
    ("pairs", Case { words: &["pairs", "paired data", "paired", "paired samples", "before and after", "same people twice", "the same people twice", "two related groups", "matched pairs", "dependent samples"], test: "t test for pairs", name: "PairedTTest", else_: "SignedRankTest", ask: "paired t test 5, 7, 8, 6 and 6, 9, 8, 9" }),
    ("three or more groups", Case { words: &["three groups", "3 groups", "more than two groups", "several groups", "four groups", "4 groups", "many groups", "three or more groups", "5 groups", "five groups", "three means"], test: "analysis of variance", name: "AnovaTest", else_: "KruskalWallisTest", ask: "anova 1, 2, 3 and 2, 4, 5 and 6, 7, 8" }),
    ("three or more times", Case { words: &["repeated measures", "the same people three times", "same people three times", "three or more times", "several times", "three conditions"], test: "rank test of Friedman", name: "FriedmanTest", else_: "FriedmanTest", ask: "friedman test 1, 2, 3 and 2, 4, 5 and 6, 7, 8" }),
    ("one group", Case { words: &["one group", "one sample", "a single group", "one mean", "a known value", "a fixed value", "a target"], test: "t test of one group", name: "TTest", else_: "SignedRankTest", ask: "t test 5, 7, 8, 6 against 5" }),
    ("two shares", Case { words: &["two shares", "two percentages", "two proportions", "percentages", "proportions", "an a/b test", "ab test", "a/b test", "conversion rates", "yes or no answers", "yes no answers", "yes/no answers"], test: "test of two shares", name: "TwoSharesTest", else_: "FisherExactTest", ask: "200 of 5000 vs 250 of 5000" }),
    ("counts", Case { words: &["counts", "categories", "categorical data", "a table of counts", "a contingency table", "frequencies", "two categorical variables", "nominal data"], test: "chi-square test", name: "IndependenceTest", else_: "FisherExactTest", ask: "chi square test {{10, 20}, {30, 25}}" }),
    ("a relation", Case { words: &["a relation", "a relationship", "a correlation", "correlation", "two variables", "a connection", "two measurements", "association"], test: "test of a correlation", name: "CorrelationTest", else_: "SpearmanRankTest", ask: "correlation test 1, 2, 3, 4 and 2, 4, 5, 9" }),
    ("a normal curve", Case { words: &["normality", "a normal distribution", "normal distribution", "a bell curve"], test: "test of Shapiro and Wilk", name: "ShapiroWilkTest", else_: "ShapiroWilkTest", ask: "is 1, 2, 3, 4, 10 normally distributed" }),
];
const CROOKED: &[&str] = &["not normal", "not normally distributed", "non normal", "nonnormal", "skewed", "without normal distribution", "ranks", "ordinal data", "ordinal", "not bell shaped", "nonparametric", "non parametric", "outliers"];
/// `{"pairs", "not normal"}`
pub fn case(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('-', " ");
    let mut left: Vec<&str> = vec![];
    let mut crooked = false;
    let mut rest = t.clone();
    for w in CROOKED { if let Some(k) = rest.find(w) { crooked = true; rest.replace_range(k..k + w.len(), " "); break } }
    left.extend(rest.split_whitespace().filter(|w| !matches!(*w, "with" | "of" | "that" | "are" | "is" | "and" | "data" | "values" | "measured" | "for" | "a" | "the" | "which" | "if" | "when")));
    let key = |w: &str| w.split_whitespace().filter(|w| !matches!(*w, "with" | "of" | "that" | "are" | "is" | "and" | "data" | "values" | "measured" | "for" | "a" | "the" | "which" | "if" | "when")).collect::<Vec<_>>().join(" ");
    let left = left.join(" ");
    let found = CASES.iter().find(|c| c.1.words.iter().any(|w| key(&w.replace('-', " ")) == left));
    // "two paired groups": both words are there
    let found = found.or_else(|| if left.contains("paired") && left.contains("group") { CASES.iter().find(|c| c.0 == "pairs") } else { None })?;
    Some(Expr::list(vec![s(found.0), s(if crooked { "not normal" } else { "normal" })]))
}
pub fn is_case(e: &Expr) -> bool {
    matches!(e.args(), [a, b] if CASES.iter().any(|c| a.as_str() == Some(c.0)) && matches!(b.as_str(), Some("normal" | "not normal")))
}
pub fn case_said(e: &Expr) -> String {
    match e.args() { [a, b] => format!("{}{}", a.as_str().unwrap_or(""), if b.as_str() == Some("not normal") { ", not normal" } else { "" }), _ => String::new() }
}
pub fn which(cx: &mut Cx, a: &[Expr]) -> R {
    let [c, n] = a[0].args() else { return Ok(Out::Same) };
    let Some((_, k)) = CASES.iter().find(|x| c.as_str() == Some(x.0)) else { return Ok(Out::Same) };
    let crooked = n.as_str() == Some("not normal");
    cx.note("You decide whether it fits. Settle on a test before you look at p, and do not try several until one is significant");
    let mut v = vec![rule("test", s(if crooked { k.else_ } else { k.test })), rule("name here", s(if crooked { k.else_ } else { k.name }))];
    if !crooked && k.else_ != k.name { v.push(rule(if matches!(k.name, "TwoSharesTest" | "IndependenceTest") { "with small counts" } else { "if the values are far from a bell curve" }, s(k.else_))); }
    // The question for the test that is named, not for the one that needs a bell curve
    let ranks = match (crooked, k.name, k.else_) {
        (true, "TTest", "MannWhitneyTest") => "mann whitney test 5, 7, 8 and 9, 10, 12",
        (true, "PairedTTest", _) => "signed rank test 5, 7, 8, 6 and 6, 9, 8, 9",
        (true, "TTest", _) => "signed rank test 5, 7, 8, 6, 9 against 4",
        (true, "AnovaTest", _) => "kruskal wallis test 1, 2, 3 and 2, 4, 5 and 6, 7, 8",
        (true, "CorrelationTest", _) => "spearman correlation 1, 2, 3, 4 and 2, 4, 5, 9",
        (true, _, "FisherExactTest") => "fisher exact test 3 1 1 3",
        _ => k.ask,
    };
    v.push(rule("ask it as", s(ranks)));
    Ok(Out::Done(Expr::list(v)))
}
/// Three questions, and the test behind every answer.
pub fn guide(_: &mut Cx, _: &[Expr]) -> R {
    let head = Expr::list(["What do you compare?", "Usual test", "Not a bell curve, or small counts", "Ask for example"].map(s).to_vec());
    let rows = CASES.iter().map(|(what, c)| Expr::list(vec![s(*what), s(c.name), s(if c.else_ == c.name { "the same" } else { c.else_ }), s(c.ask)]));
    let bold = Expr::list(head.args().iter().map(|h| Expr::call("Style", vec![h.clone(), Expr::sym("Bold")])).collect());
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list([bold].into_iter().chain(rows).collect()), Expr::call("Rule", vec![Expr::sym("Alignment"), Expr::sym("Left")])])))
}
/// What there is to say about two or more groups: the tests side by side, for the person to choose.
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    let two = g.len() == 2;
    let pairs = two && g[0].v.len() == g[1].v.len();
    let tests: &[(&str, &str)] = if two { &[("TTest", "do the means differ?"), ("MannWhitneyTest", "does one group tend to larger values?")] } else { &[("AnovaTest", "do the means differ?"), ("KruskalWallisTest", "does a group tend to other values?")] };
    let more: &[(&str, &str)] = if pairs { &[("PairedTTest", "if these are pairs: do they differ on average?"), ("SignedRankTest", "if these are pairs: do they differ in one direction?")] } else { &[] };
    let (mut n, mut q, mut p) = (vec![], vec![], vec![]);
    for (t, w) in tests.iter().chain(more) {
        let r = cx.quietly(&Expr::call("TestValue", vec![Expr::call(t, vec![a[0].clone()]), s("P")]), 50_000_000)?;
        n.push(s(*t));
        q.push(s(*w));
        p.push(r.unwrap_or_else(|| Expr::call("Missing", vec![])));
    }
    cx.rests_on(quod_area::Basis::Machine);
    let t = joined(g.iter().map(|g| mean(&g.v)));
    cx.note(say!("The means are {t}. Which test is right depends on how the data came about, not on which p is smallest{pairs}", t, pairs = if pairs { ": the last two are for the same persons measured twice" } else { "" }));
    cx.note("p is how often chance alone gives data at least this far apart if there is no difference. It is not the chance that there is none");
    tabular(cx, vec![("test", n), ("question", q), ("p", p)])
}

// ---------- words ----------
const WORDS: &[(&str, &[&str], &str)] = &[
    ("p-value", &["p value", "p values", "pvalue", "the p value", "p"], "How often chance alone would give data at least as far off as yours, if there were really nothing to find. A small p says that the data and \"nothing there\" do not go well together. It is not the chance that there is nothing, and it says nothing about how large or important a difference is."),
    ("null hypothesis", &["null hypothesis", "h0"], "The statement that a test tries to shake: no difference, no relation, the coin is fair. A test can speak against it. It can never show that it is true."),
    ("alternative hypothesis", &["alternative hypothesis", "h1"], "What holds if the null hypothesis does not: there is a difference, there is a relation."),
    ("statistical significance", &["statistical significance", "statistically significant", "significance", "significant result", "significant difference", "p < 0.05", "p < .05", "p<0.05", "p<.05"], "A result is called significant if p is below a level that was settled beforehand, mostly 5%. It means: chance alone would rarely give this. It does not mean important, large or certain."),
    ("significance level", &["significance level", "level of significance", "alpha level"], "The border for p that is settled before the test, mostly 5%. Where there is really nothing, a test at the 5% level still raises a false alarm in 5 of 100 cases."),
    ("confidence interval", &["confidence interval", "95% confidence interval", "confidence intervals"], "A range for the true value, made by a rule that catches it in 95 of 100 studies. It says more than p: how large a difference could be, not only whether it is 0."),
    ("effect size", &["effect size", "cohens d", "cohen's d"], "How large a difference is, apart from how sure one can be. Cohen's d counts it in standard deviations: 0.2 is called small, 0.5 medium and 0.8 large."),
    ("power", &["statistical power", "power of a test"], "How often a study finds a difference of a certain size, if it is there. 80% is the usual aim. More people, larger effects and less noise raise it."),
    ("type I error", &["type 1 error", "type i error", "false positive error"], "A false alarm: the test is significant although there is nothing. Its rate is the significance level."),
    ("type II error", &["type 2 error", "type ii error"], "A miss: there is a difference and the test does not find it. Its rate is 100% minus the power."),
    ("type I and type II errors", &["type 1 and type 2 errors", "type 1 and type 2 error", "type i and type ii errors", "type i and type ii error", "type 1 and 2 errors", "type i and ii errors", "type 1 error and type 2 error", "type i error and type ii error"], "Type I is a false alarm: the test finds something that is not there. Type II is a miss: something is there and the test does not find it. Fewer false alarms mean more misses, unless more is measured."),
    ("one-sided and two-sided", &["one sided test", "two sided test", "one tailed test", "two tailed test", "one and two tailed tests", "one tailed and two tailed test"], "A two-sided test looks for a difference either way, a one-sided test only for one direction, with half the p. One-sided is fair only if the direction was settled before anybody saw the data."),
    ("degrees of freedom", &["degrees of freedom"], "How many values are still free once the means are known: with 10 values and their mean, 9. They choose which curve the p-value comes from."),
    ("multiple testing", &["multiple testing", "multiple comparisons", "p hacking", "bonferroni correction"], "Who does 20 tests at the 5% level finds one significant by luck alone. Corrections such as Bonferroni or Holm ask for smaller p the more tests there are."),
    ("nonparametric test", &["nonparametric test", "non parametric test", "rank test"], "A test that looks at the order of the values and not at the values themselves, so the bell curve is not needed. Examples: MannWhitneyTest, KruskalWallisTest."),
    ("standard error", &["standard error"], "How far the mean of a sample usually lies from the true mean: the standard deviation divided by the root of the number of values. Four times as many values halve it."),
    ("statistical proof", &["statistical proof"], "There is none: a test weighs evidence. Several careful studies that agree are worth more than one small p."),
];
/// For the index: a text without one of these is none of this kind.
pub fn terms(f: &mut dyn FnMut(&str)) {
    WORDS.iter().flat_map(|w| w.1).for_each(|w| f(w))
}
pub fn term(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('-', " ");
    let t = t.trim_start_matches("the ").trim_start_matches("an ").trim_start_matches("a ");
    WORDS.iter().find(|w| w.1.contains(&t)).map(|w| s(w.0))
}
pub fn is_term(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| WORDS.iter().any(|w| w.0 == t))
}
pub fn explain(_: &mut Cx, a: &[Expr]) -> R {
    Ok(WORDS.iter().find(|w| a[0].as_str() == Some(w.0)).map_or(Out::Same, |w| Out::Done(s(w.2))))
}
/// The call for such a word, or what it says.
pub fn is_told(e: &Expr) -> bool {
    e.args_of("ExplainTerm").is_some_and(|a| a.len() == 1 && is_term(&a[0])) || WORDS.iter().any(|w| e.as_str() == Some(w.2))
}
