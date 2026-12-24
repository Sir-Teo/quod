//! Statistics of data: averages, spread, quartiles, regression, tests, confidence intervals.
use crate::dist::Dist;
use crate::num::{ceil, eq, fixed, fr, join, near, pct, plural, pretty, r, show, sig, sqrt, Num};
use crate::stats::*;
use crate::text::Q;
use crate::{Bar, Intent, LifeAnswer, Out, Value};
use quod_num::Rat;

pub(crate) const INTENTS: &[Intent] = &[grade, weighted, sample_size, margin, proportion, confidence, chi, t_test, z_score, pairs, histo, data_percentile, summary];
const NORMAL: &str = "the values come from a population that is roughly normal, or there are many of them";
const LEGAL: &[&str] = &["(", ")", "{", "}", "[", "]", ",", ";", ":", "and", "=", "data", "set", "dataset", "numbers", "values", "list", "sample", "scores", "following", "observations", "points", "measurements", "|", "/"];

fn ans(title: &str, read: impl Into<String>) -> LifeAnswer {
    LifeAnswer::new(title, read)
}
/// Runs of numbers. "and" joins a run unless `split`, where two or more numbers on both sides
/// make it a border between lists.
fn lists(q: &mut Q, split: bool) -> Vec<Vec<Rat>> {
    let mut out: Vec<Vec<Rat>> = vec![];
    let (mut open, mut comma) = (false, false);
    let mut i = 0;
    while i < q.len() {
        if q.is_num(i) && !q.t[i].ord {
            // "1,2,3 4,5,6": once commas separate values, a gap without one starts a new list
            let gap = comma && i > 0 && q.t[i - 1].num.is_some();
            if !open || gap {
                out.push(vec![]);
                comma = false;
            }
            open = true;
            let v = q.val(i);
            if let Some(l) = out.last_mut() {
                l.push(v);
            }
            q.used[i] = true;
        } else {
            let joins = match q.raw(i) {
                "," => {
                    comma = true;
                    true
                }
                // "1, 2 and 3": one list, unless lists are wanted and both sides are long
                "and" | "&" => !split || !(out.last().is_some_and(|l| l.len() >= 2) && q.is_num(i + 1) && (matches!(q.raw(i + 2), ",") && q.is_num(i + 3) || q.is_num(i + 2))),
                _ => false,
            };
            open = open && joins;
        }
        i += 1;
    }
    out
}
/// All the data in one list. "1 to 100" and "1, 2, ..., 10" stand for every number in between.
fn data(q: &mut Q) -> Vec<Rat> {
    let n = q.nums();
    let plain = |k: usize| q.raw(n[k] + 1) == "to" && n[k + 1] == n[k] + 2;
    let holes: Vec<usize> = (0..n.len().saturating_sub(1)).filter(|&k| plain(k) || (n[k] + 1..n[k + 1]).any(|i| q.raw(i) == "…")).collect();
    if let Some(&k) = holes.first() {
        let (from, to) = (q.val(n[k]), q.val(n[k + 1]));
        let known = k > 0 && !(q.raw(n[k] + 1) == "to" && n[k + 1] == n[k] + 2);
        let step = if known { &from - q.val(n[k - 1]) } else if to < from { r(-1) } else { r(1) };
        let count = if step.is_zero() || holes.len() > 1 { None } else { ((&to - &from) / &step).to_i64().filter(|c| (1..=5000).contains(c)) };
        if let Some(count) = count.filter(|_| known || from.is_int()) {
            q.mark(n[k], n[k + 1] + 1 - n[k]);
            let mut v: Vec<Rat> = n[..k].iter().map(|&i| q.val(i)).collect();
            v.extend((0..=count).map(|i| &from + &step * r(i)));
            v.extend(n[k + 2..].iter().map(|&i| q.val(i)));
            n.iter().for_each(|&i| q.mark(i, 1));
            q.notes.push(format!("Every number from {} to {} in steps of {} was used", show(&v[0]), show(&to), show(&step)));
            return v;
        }
        // Not a run of numbers: leave the gap to be reported
        q.t[n[k] + 1].raw = "…".into();
    }
    lists(q, false).concat()
}
/// The other reading of 1,234 and 5: groups of three digits glued to a comma are one number.
fn thousands(q: &Q) -> Option<Vec<Rat>> {
    let digits = |i: usize| q.is_num(i) && q.raw(i).chars().all(|c| c.is_ascii_digit());
    let (mut out, mut i, mut found): (Vec<Rat>, usize, bool) = (vec![], 0, false);
    while i < q.len() {
        if !q.is_num(i) {
            i += 1;
            continue;
        }
        let mut v = q.val(i);
        if digits(i) && q.raw(i).len() <= 3 && !q.raw(i).starts_with('0') {
            while q.raw(i + 1) == "," && q.t[i + 1].tight && digits(i + 2) && q.t[i + 2].tight && q.raw(i + 2).len() == 3 {
                v = v * r(1000) + q.val(i + 2);
                i += 2;
                found = true;
            }
        }
        out.push(v);
        i += 1;
    }
    found.then_some(out)
}
fn n_of(v: &[Rat]) -> Rat {
    r(v.len() as i64)
}
fn listing(v: &[Rat]) -> String {
    let s: Vec<String> = v.iter().take(12).map(show).collect();
    if v.len() > 12 { format!("{}, ... ({} values)", s.join(", "), v.len()) } else { s.join(", ") }
}
fn adding(v: &[Rat]) -> String {
    if v.len() > 12 { format!("the {} values", v.len()) } else { v.iter().enumerate().map(|(i, x)| if x.is_neg() && i > 0 { format!("({})", show(x)) } else { show(x) }).collect::<Vec<_>>().join(" + ") }
}
fn dec(v: &Num) -> String {
    match v.as_rat() { Some(x) => near(x).trim_start_matches("≈ ").to_string(), None => v.dec(8) }
}

// ---------- one list ----------
#[derive(Clone, Copy, PartialEq, Debug)]
enum What { Mean, Median, Mode, Range, Sd, Var, Quartile(usize), Quarters, Iqr, Five, Geometric, Harmonic, Rms, Mad, Outliers, Skew, Sum, Count, Min, Max, Midrange, Cv, Se, All }
const WORDS: &[(&[&str], What)] = &[
    (&["summary statistics", "descriptive statistics", "summary stats", "summarize", "summarise", "describe", "statistics", "stats"], What::All),
    (&["five number summary", "5 number summary", "box plot", "boxplot", "box and whisker"], What::Five),
    (&["geometric mean", "geometric average"], What::Geometric), (&["harmonic mean", "harmonic average"], What::Harmonic), (&["root mean square", "rms", "quadratic mean"], What::Rms),
    (&["mean absolute deviation", "average absolute deviation"], What::Mad), (&["standard error of the mean", "standard error"], What::Se), (&["coefficient of variation"], What::Cv),
    (&["interquartile range", "iqr", "inter quartile range"], What::Iqr), (&["first quartile", "lower quartile", "1st quartile", "q1", "q 1"], What::Quartile(0)), (&["third quartile", "upper quartile", "3rd quartile", "q3", "q 3"], What::Quartile(2)), (&["second quartile", "2nd quartile", "q2", "q 2"], What::Quartile(1)),
    (&["quartiles", "quartile"], What::Quarters), (&["outliers", "outlier"], What::Outliers), (&["skewness", "skew"], What::Skew), (&["midrange", "mid range"], What::Midrange),
    (&["standard deviation", "standard deviations", "std dev", "stdev", "std", "sd", "std deviation"], What::Sd), (&["variance", "var"], What::Var),
    (&["mean", "average", "avg", "arithmetic mean"], What::Mean), (&["median", "middle value"], What::Median), (&["mode", "modes", "most common value", "most common number", "most frequent"], What::Mode),
    (&["range", "spread"], What::Range), (&["sum", "total"], What::Sum), (&["minimum", "smallest", "min"], What::Min), (&["maximum", "largest", "max"], What::Max), (&["count"], What::Count),
];
fn summary(q: &mut Q) -> Out {
    let mut want: Vec<(usize, What)> = vec![];
    for (ws, w) in WORDS {
        if let Some(i) = q.take(ws) {
            want.push((i, *w));
        }
    }
    if want.is_empty() || q.nums().len() < 2 && !(q.nums().len() == 1 && q.has(&["{", "["])) {
        return None;
    }
    want.sort_by_key(|w| w.0);
    // "what does 100 dollars in 1950 mean" asks for a meaning
    if want.last().is_some_and(|w| w.0 + 1 == q.len()) && q.has(&["does", "do", "did"]) {
        return None;
    }
    let at = q.nums();
    if !want.iter().any(|w| w.1 == What::Outliers) && want.iter().any(|w| at.iter().any(|&i| i < w.0) && at.iter().any(|&i| i > w.0)) {
        q.claim("a question about a list of numbers");
        return Some(Err("Some numbers come before the word for the statistic and some after it, so I can't tell which ones are the data. Put all the data together, for example mean of 3, 4, 5".into()));
    }
    // Totals and extremes alone belong to ordinary arithmetic
    if want.iter().all(|w| matches!(w.1, What::Sum | What::Count | What::Min | What::Max)) && q.nums().len() < 3 {
        return None;
    }
    let population = q.takes(&["population", "entire population"]);
    let sample = q.takes(&["sample"]);
    q.claim("a question about a list of numbers");
    // "is 15 an outlier in 1, 2, 3, 4, 15": the first number is the one asked about
    let asked = match want[..] {
        [(i, What::Outliers)] => q.nums().first().copied().filter(|&k| k < i && q.raw(k + 1) == "an"),
        _ => None,
    }.map(|k| { q.mark(k, 1); q.val(k) });
    // "mode 7 of 1, 2, 2": a number that is not part of the list
    if q.nums().first().is_some_and(|&i| q.nums().len() > 1 && (want.iter().any(|w| w.0 < i) && matches!(q.raw(i + 1), "of" | "in") || want.iter().any(|w| w.0 == i + 1))) {
        return Some(Err("I can't tell what the first number means here. Give the data after “of”, for example mean of 3, 4, 5".into()));
    }
    let percents = q.nums().iter().filter(|&&i| q.t[i].pct).count();
    if percents > 0 && percents < q.nums().len() {
        return Some(Err("Some of these numbers are percentages and some are not, so I can't tell how to combine them".into()));
    }
    let joined = thousands(q);
    let v = data(q);
    q.allow(LEGAL);
    q.allow(&["(", "between", "scores", "grades", "test", "exam", "class", "student", "both", "all", "age", "ages", "height", "heights", "weight", "weights", "price", "prices", "temperature", "temperatures", "score", "salary", "salaries", "income", "incomes", "wages", "rents", "marks", "results", "times"]);
    if v.is_empty() {
        return None;
    }
    if let Some(x) = asked {
        return Some(if !v.contains(&x) { Err(format!("{} is not in the list", show(&x))) } else {
            single(What::Outliers, &v, false, false).map(|mut a| {
                let is = |s: &str| if s.split([',', ' ']).any(|t| t == show(&x)) { "Yes" } else { "No" };
                a.read_as = format!("whether {} is an outlier in {}", show(&x), listing(&v));
                a.result = is(&a.result).into();
                a.alternatives.iter_mut().for_each(|b| b.result = is(&b.result).into());
                let r = a.result.clone();
                a.alternatives.retain(|b| b.result != r);
                a
            })
        });
    }
    let one = |w| single(w, &v, population, sample);
    if want.len() == 1 {
        return Some(one(want[0].1).map(|mut a| {
            if percents > 0 && want[0].1 != What::Var { a.result.push('%') }
            let amounts = matches!(want[0].1, What::Mean | What::Median | What::Range | What::Sum | What::Min | What::Max | What::Midrange | What::Mode);
            if let (true, Some(cur), Value::Rational(x)) = (amounts, q.cur, a.value.clone()) { a = a.cash(&x, Some(cur)); }
            if let Some(m) = joined.filter(|m| m.len() >= 2) {
                if let Ok(b) = single(want[0].1, &m, population, sample) {
                    a = a.note("Every comma was read as separating two numbers; put a space after separating commas to avoid doubt").alt(format!("If commas inside numbers separate thousands ({})", m.iter().map(show).collect::<Vec<_>>().join("; ")), b.result);
                }
            }
            a
        }));
    }
    Some((|| {
        let mut rows = vec![];
        let mut parts: Vec<LifeAnswer> = vec![];
        for w in &want {
            let a = one(w.1)?;
            rows.push(vec![a.title.clone(), a.result.clone()]);
            parts.push(a);
        }
        let words = parts.iter().map(|a| format!("{}: {}", a.title, a.result)).collect::<Vec<_>>().join("; ");
        let mut out = ans("Summary of data", format!("{} of {}", join(&parts.iter().map(|a| a.title.to_lowercase()).collect::<Vec<_>>()), listing(&v))).words(words);
        for a in parts {
            if a.status != crate::Status::Exact { out.enclosed(); }
            out.steps.extend(a.steps);
            for n in a.notes { if !out.notes.contains(&n) { out.notes.push(n); } }
            out.alternatives.extend(a.alternatives.into_iter().map(|mut x| { x.reading = format!("{}: {}", a.title, x.reading); x }));
        }
        Ok(out.rows(&["Statistic", "Value"], rows))
    })())
}
const HOW: [(Quartiles, &str); 3] = [
    (Quartiles::Exclusive, "medians of the two halves, leaving out the middle value (Moore and McCabe, used by many schools and TI calculators)"),
    (Quartiles::Inclusive, "medians of the two halves, keeping the middle value in both (Tukey's hinges)"),
    (Quartiles::Linear, "interpolating between ranks (Excel's QUARTILE.INC, NumPy and R by default)"),
];
/// Adds the other quartile conventions wherever they change the answer.
fn conventions(mut a: LifeAnswer, s: &[Rat], f: impl Fn([Rat; 3]) -> String) -> LifeAnswer {
    a = a.note(format!("Quartiles have several definitions; this one takes {}", HOW[0].1));
    for (m, how) in &HOW[1..] {
        a = a.alt(format!("Quartiles by {how}"), f(quartiles(s, *m)));
    }
    a
}
fn single(w: What, v: &[Rat], population: bool, sample: bool) -> Result<LifeAnswer, String> {
    let s = sorted(v);
    let n = n_of(v);
    let list = listing(v);
    let name = |t: &str| ans(t, format!("the {} of {list}", t.to_lowercase()));
    let deviations = |a: LifeAnswer| a.step("Mean", format!("({}) / {} = {}", adding(v), show(&n), show(&mean(v)))).step("Sum of squared distances from the mean", show(&sxx(v)));
    let two = || if v.len() < 2 { Err("This needs at least two values".to_string()) } else { Ok(()) };
    Ok(match w {
        What::Mean => name("Mean").rat(&mean(v)).step("Add the values", format!("{} = {}", adding(v), show(&sum(v)))).step("Divide by how many there are", format!("{} / {} {}", show(&sum(v)), show(&n), eq(&mean(v)))),
        What::Median => {
            let a = name("Median").rat(&median(&s)).step("Put the values in order", listing(&s));
            if v.len() % 2 == 1 { a.step("Take the middle one", format!("value number {} of {}", v.len() / 2 + 1, v.len())) } else { a.step("Average the two middle ones", format!("({} + {}) / 2", show(&s[v.len() / 2 - 1]), show(&s[v.len() / 2]))) }
        }
        What::Mode => {
            let (m, k) = modes(&s);
            let a = name("Mode");
            if k == 1 && v.len() > 1 || m.is_empty() {
                a.words("no mode").step("Count repeats", "every value appears equally often").note("Some books say instead that every value is a mode in this case")
            } else {
                let a = if let [x] = &m[..] { a.rat(x) } else { a.words(join(&m.iter().map(show).collect::<Vec<_>>())) };
                a.step("Count repeats", format!("{} {} {k} times", join(&m.iter().map(show).collect::<Vec<_>>()), if m.len() == 1 { "appears" } else { "each appear" }))
            }
        }
        What::Range => name("Range").rat(&(&s[s.len() - 1] - &s[0])).step("Largest minus smallest", format!("{} - {}", show(&s[s.len() - 1]), show(&s[0]))),
        What::Sum => name("Sum").rat(&sum(v)).step("Add", adding(v)),
        What::Count => name("Count").rat(&n),
        What::Min => name("Minimum").rat(&s[0]),
        What::Max => name("Maximum").rat(&s[s.len() - 1]),
        What::Midrange => name("Midrange").rat(&((&s[s.len() - 1] + &s[0]) / r(2))).step("Halfway between smallest and largest", format!("({} + {}) / 2", show(&s[0]), show(&s[s.len() - 1]))),
        What::Var | What::Sd => {
            let from_sample = !population || sample;
            if from_sample { two()?; }
            let x = variance(v, from_sample);
            let other = if v.len() > 1 || from_sample { Some(variance(v, !from_sample)) } else { None };
            let (kind, not) = if from_sample { ("sample", "population") } else { ("population", "sample") };
            let by = if from_sample { format!("{} - 1", show(&n)) } else { show(&n) };
            let t = if w == What::Var { "variance" } else { "standard deviation" };
            let mut a = ans(if w == What::Var { "Variance" } else { "Standard deviation" }, format!("the {kind} {t} of {list}"));
            a = if w == What::Var { a.rat(&x) } else { a.number(&sqrt(&x)) };
            a = deviations(a).step(if from_sample { "Divide by one less than the count (sample variance)" } else { "Divide by the count (population variance)" }, format!("{} / ({by}) {}", show(&sxx(v)), eq(&x)));
            if w == What::Sd { a = a.step("Take the square root", format!("√({}) {}", show(&x), if sqrt(&x).is_exact() { format!("= {}", dec(&sqrt(&x))) } else { format!("≈ {}", dec(&sqrt(&x))) })); }
            a = a.note(if from_sample { "Divided by n - 1, the usual choice when the numbers are a sample from something larger" } else { "Divided by n, right when the numbers are the whole population" });
            if let Some(o) = other {
                a = a.alt(format!("If the numbers are the {}", if not == "population" { "whole population (divide by n)" } else { "a sample (divide by n - 1)" }).replace("the a", "a"), if w == What::Var { short(&Num::exact(o)) } else { short(&sqrt(&o)) });
            }
            a
        }
        What::Se => {
            two()?;
            let x = variance(v, true) / &n;
            deviations(name("Standard error of the mean")).number(&sqrt(&x)).step("Sample standard deviation divided by √n", format!("√({} / {})", show(&variance(v, true)), show(&n)))
        }
        What::Cv => {
            two()?;
            let m = mean(v);
            if m.is_zero() { return Err("The mean is 0, so the coefficient of variation is undefined".into()); }
            deviations(name("Coefficient of variation")).number(&sqrt(&(variance(v, true) / (&m * &m)))).step("Sample standard deviation divided by the size of the mean", format!("√({}) / {}", show(&variance(v, true)), show(&m.abs())))
        }
        What::Quartile(k) => {
            two()?;
            let x = quartiles(&s, Quartiles::Exclusive);
            conventions(ans(["First quartile", "Second quartile", "Third quartile"][k], format!("the {} of {list}", ["first quartile", "second quartile (the median)", "third quartile"][k])).rat(&x[k]).step("Put the values in order", listing(&s)), &s, |x| show(&x[k]))
        }
        What::Quarters => {
            two()?;
            let x = quartiles(&s, Quartiles::Exclusive);
            let say = |x: [Rat; 3]| format!("Q1 = {}, Q2 = {}, Q3 = {}", show(&x[0]), show(&x[1]), show(&x[2]));
            let rows = x.iter().zip(["Q1", "Q2 (median)", "Q3"]).map(|(x, n)| vec![n.into(), show(x)]).collect();
            conventions(name("Quartiles").words(say(x)).step("Put the values in order", listing(&s)), &s, say).rows(&["Quartile", "Value"], rows)
        }
        What::Iqr => {
            two()?;
            let x = quartiles(&s, Quartiles::Exclusive);
            conventions(name("Interquartile range").rat(&(&x[2] - &x[0])).step("Put the values in order", listing(&s)).step("Q3 - Q1", format!("{} - {}", show(&x[2]), show(&x[0]))), &s, |x| show(&(&x[2] - &x[0])))
        }
        What::Five => {
            two()?;
            let say = |x: [Rat; 3]| format!("{}, {}, {}, {}, {}", show(&s[0]), show(&x[0]), show(&x[1]), show(&x[2]), show(&s[s.len() - 1]));
            let x = quartiles(&s, Quartiles::Exclusive);
            let rows = [("Minimum", &s[0]), ("Q1", &x[0]), ("Median", &x[1]), ("Q3", &x[2]), ("Maximum", &s[s.len() - 1])].iter().map(|(n, x)| vec![n.to_string(), show(x)]).collect();
            conventions(name("Five-number summary").words(say(x.clone())), &s, say).rows(&["", "Value"], rows)
        }
        What::Outliers => {
            two()?;
            let find = |x: [Rat; 3]| {
                let w = (&x[2] - &x[0]) * fr(3, 2);
                let (a, b) = (&x[0] - &w, &x[2] + &w);
                let o: Vec<String> = s.iter().filter(|x| *x < &a || *x > &b).map(show).collect();
                (if o.is_empty() { "none".to_string() } else { join(&o) }, a, b)
            };
            let (o, a, b) = find(quartiles(&s, Quartiles::Exclusive));
            conventions(name("Outliers").words(o).step("Fences: Q1 - 1.5 × IQR and Q3 + 1.5 × IQR", format!("{} and {}", show(&a), show(&b))).note("This is the common 1.5 × IQR rule; an outlier is not necessarily a mistake"), &s, |x| find(x).0)
        }
        What::Geometric => name("Geometric mean").number(&geometric_mean(v)?).step("Multiply the values and take the root of that order", format!("n = {}", show(&n))),
        What::Harmonic => {
            if v.iter().any(|x| x <= &r(0)) { return Err("A harmonic mean needs values greater than 0".into()); }
            name("Harmonic mean").rat(&(&n / sum(&v.iter().map(|x| x.recip()).collect::<Vec<_>>()))).step("Count divided by the sum of 1/x", format!("{} / ({})", show(&n), if v.len() > 12 { "...".into() } else { v.iter().map(|x| format!("1/{}", show(x))).collect::<Vec<_>>().join(" + ") }))
        }
        What::Rms => name("Root mean square").number(&sqrt(&mean(&v.iter().map(|x| x * x).collect::<Vec<_>>()))).step("Square, average, take the root", format!("√({})", show(&mean(&v.iter().map(|x| x * x).collect::<Vec<_>>())))),
        What::Mad => {
            let m = mean(v);
            let d: Vec<Rat> = v.iter().map(|x| (x - &m).abs()).collect();
            let c = median(&s);
            let e = sorted(&v.iter().map(|x| (x - &c).abs()).collect::<Vec<_>>());
            name("Mean absolute deviation").rat(&mean(&d)).step("Mean", show(&m)).step("Average distance from it", format!("({}) / {}", adding(&d), show(&n))).alt("If the median absolute deviation was meant", show(&median(&e)))
        }
        What::Skew => {
            if v.len() < 3 { return Err("Skewness needs at least three values".into()); }
            let m = mean(v);
            let m2 = variance(v, false);
            if m2.is_zero() { return Err("All the values are equal, so skewness is undefined".into()); }
            let m3 = mean(&v.iter().map(|x| (x - &m).pow(3)).collect::<Vec<_>>());
            let g = signed_root(&(&m3 * &m3 / m2.pow(3)), m3.is_neg());
            // Fisher-Pearson adjusted: g × √(n(n-1))/(n-2)
            let k = &n * (&n - r(1)) / (&n - r(2)).pow(2);
            name("Skewness").number(&g).note("This is the plain moment coefficient g1 = m3 / m2^(3/2)").alt("With the small-sample adjustment used by Excel and SPSS", dec(&signed_root(&(&m3 * &m3 / m2.pow(3) * k), m3.is_neg())))
        }
        What::All => {
            let mut rows = vec![vec!["Count".to_string(), show(&n)], vec!["Sum".into(), show(&sum(v))], vec!["Mean".into(), short(&Num::exact(mean(v)))]];
            if v.len() > 1 {
                let x = quartiles(&s, Quartiles::Exclusive);
                rows.push(vec!["Standard deviation (sample)".into(), short(&sqrt(&variance(v, true)))]);
                rows.push(vec!["Standard deviation (population)".into(), short(&sqrt(&variance(v, false)))]);
                for (n, x) in [("Minimum", &s[0]), ("Q1", &x[0]), ("Median", &x[1]), ("Q3", &x[2]), ("Maximum", &s[s.len() - 1])] { rows.push(vec![n.into(), show(x)]); }
            }
            let (m, k) = modes(&s);
            rows.push(vec!["Mode".into(), if k == 1 || m.is_empty() { "none".into() } else { join(&m.iter().map(show).collect::<Vec<_>>()) }]);
            let words = rows.iter().map(|r| format!("{}: {}", r[0], r[1])).collect::<Vec<_>>().join("; ");
            let mut a = ans("Summary of data", format!("the usual statistics of {list}")).words(words);
            if v.len() > 1 {
                if !sqrt(&variance(v, true)).is_exact() || !sqrt(&variance(v, false)).is_exact() { a.enclosed(); }
                a = conventions(a, &s, |x| format!("Q1 = {}, Q3 = {}", show(&x[0]), show(&x[2])));
            }
            a.rows(&["Statistic", "Value"], rows)
        }
    })
}
/// Exact form with a decimal where that helps.
fn short(v: &Num) -> String {
    match v.as_rat() {
        Some(x) => { let (a, b) = (show(x), near(x)); if a == b { a } else { format!("{a} ({b})") } }
        None if !v.form.is_empty() && v.form.len() < 24 => format!("{} (≈ {})", pretty(&v.form), v.dec(8)),
        None => format!("≈ {}", v.dec(8)),
    }
}
fn data_percentile(q: &mut Q) -> Out {
    let i = q.nums().into_iter().find(|&i| q.t[i].ord && q.raw(i + 1) == "percentile")?;
    let p = q.val(i) / r(100);
    q.mark(i, 2);
    q.claim("a percentile of data");
    let v = data(q);
    if v.is_empty() {
        return None;
    }
    q.allow(LEGAL);
    if p > r(1) {
        return Some(Err("Percentiles run from 0 to 100".into()));
    }
    let s = sorted(&v);
    let x = percentile(&s, &p);
    Some(Ok(ans("Percentile of data", format!("the value {} of the way up {}", pct(&p), listing(&v))).rat(&x).step("Put the values in order", listing(&s)).step("Rank: p × (n - 1), counted from 0", format!("{} × {} = {}", show(&p), v.len() - 1, show(&(&p * r(v.len() as i64 - 1))))).note("Percentiles of data have several definitions; this one interpolates between ranks, as Excel's PERCENTILE.INC and NumPy do").alt("By nearest rank, without interpolation", show(&percentile_nearest_rank(&s, &p)))))
}
fn histo(q: &mut Q) -> Out {
    if q.nums().is_empty() {
        return None;
    }
    let freq = q.takes(&["frequency table", "frequency distribution", "frequencies", "tally"]);
    if !(q.takes(&["histogram"]) || freq) {
        return None;
    }
    let bins = q.before(&["bins", "bars", "classes", "groups", "buckets"]);
    q.claim("a histogram");
    let v = data(q);
    q.allow(LEGAL);
    if v.is_empty() {
        return Some(Err("I need the numbers to count, for example histogram of 1, 2, 2, 3".into()));
    }
    let bins = match bins.map(|b| b.to_i64().filter(|b| (1..=200).contains(b))) { Some(None) => return Some(Err("I need from 1 to 200 bins".into())), Some(Some(b)) => Some(b as usize), None => None };
    let s = sorted(&v);
    let mut distinct = s.clone();
    distinct.dedup();
    if freq && bins.is_none() && distinct.len() <= 200 {
        let c = |x: &Rat| s.iter().filter(|y| *y == x).count();
        let rows: Vec<Vec<String>> = distinct.iter().map(|x| vec![show(x), c(x).to_string(), pct(&fr(c(x) as i64, s.len() as i64))]).collect();
        let mut a = ans("Frequency table", format!("how often each value appears in {}", listing(&v))).words(rows.iter().map(|r| format!("{}: {}", r[0], r[1])).collect::<Vec<_>>().join("; "));
        a.bars = distinct.iter().map(|x| Bar { label: show(x), height: c(x) as f64, marked: false }).collect();
        return Some(Ok(a.rows(&["Value", "Count", "Share"], rows)));
    }
    let b = histogram(&s, bins);
    let label = |b: &Bin| if b.from == b.to { show(&b.from) } else { format!("{} to {}", show(&b.from), show(&b.to)) };
    let mut a = ans("Histogram", format!("{} in {}", listing(&v), plural(&r(b.len() as i64), "bin"))).words(b.iter().map(|b| format!("{}: {}", label(b), b.count)).collect::<Vec<_>>().join("; "));
    a = a.note("Each bin includes its lower end and not its upper end, except the last, which includes both");
    if bins.is_none() { a = a.note("The number of bins was not given, so Sturges' rule and round bin edges were used"); }
    a.bars = b.iter().map(|b| Bar { label: label(b), height: b.count as f64, marked: false }).collect();
    Some(Ok(a.rows(&["Bin", "Count"], b.iter().map(|b| vec![label(b), b.count.to_string()]).collect())))
}
const SD: &[&str] = &["sample standard deviation", "population standard deviation", "standard deviation", "std dev", "std deviation", "stdev", "std", "sd", "sigma", "σ", "s", "deviation"];
const MEAN: &[&str] = &["sample mean", "population mean", "mean", "average", "mu", "μ", "x bar", "xbar", "avg"];
const SIZE: &[&str] = &["sample size", "n", "sample of", "size", "sample of size"];
fn size(q: &mut Q) -> Option<Rat> {
    q.after(SIZE).or_else(|| q.before(&["observations", "people", "samples", "measurements", "students", "subjects", "respondents", "voters", "participants"]))
}
fn z_score(q: &mut Q) -> Out {
    // "what z-score corresponds to 95%" is a percentile
    if q.nums().len() == 1 && q.t[q.nums()[0]].pct || !q.takes(&["z score", "z scores", "zscore", "standard score", "z value"]) {
        return None;
    }
    q.claim("a z-score");
    let (m, s) = (q.after(MEAN), q.after(SD).or_else(|| q.before(SD)));
    let x = q.after(&["score", "of", "x", "value", "for"]).or_else(|| q.number());
    let Some(x) = x else { return Some(Err("I need the value, the mean and the standard deviation, for example z-score of 85 with mean 75 and sd 5".into())) };
    let (m, var, note) = match (m, s) {
        (Some(m), Some(s)) => { if s <= r(0) { return Some(Err("A standard deviation must be greater than 0".into())); } (m, &s * &s, None) }
        _ => {
            let v = data(q);
            if v.len() < 2 { return Some(Err("I need the mean and the standard deviation as well, for example z-score of 85 with mean 75 and sd 5".into())); }
            let var = variance(&v, true);
            if var.is_zero() { return Some(Err("All the values are equal, so a z-score is undefined".into())); }
            (mean(&v), var, Some(variance(&v, false)))
        }
    };
    q.allow(LEGAL);
    q.allow(&["score", "x", "value", "population", "test", "distribution", "normal", "given"]);
    let d = &x - &m;
    let z = signed_root(&(&d * &d / &var), d.is_neg());
    let mut a = ans("z-score", format!("how many standard deviations {} lies from the mean {}", show(&x), near(&m).trim_start_matches("≈ "))).number(&z).step("(value - mean) / standard deviation", format!("({} - {}) / {}", show(&x), show(&m), pretty(&sqrt(&var).form)));
    if let Ok(p) = (Dist::Normal { mean: r(0), var: r(1) }).between(None, Some((z.mid(), true))) {
        a = a.note(format!("If the values are normally distributed, about {}% of them lie below this one", fixed(&(p.mid() * r(100)), 2)));
    }
    if let Some(p) = note {
        a = a.note("The sample standard deviation (n - 1) of the list was used").alt("With the population standard deviation", dec(&signed_root(&(&d * &d / p), d.is_neg())));
    }
    Some(Ok(a))
}

// ---------- averages with weights, grades ----------
fn weighted(q: &mut Q) -> Out {
    // "average of 2 and 3 with weights 1, 4", and not "average of the weights 60, 70"
    let apart = q.find("weights").is_some_and(|at| { let n = q.nums(); n.iter().any(|&i| i < at) && n.iter().any(|&i| i > at) });
    if !q.takes(&["weighted average", "weighted mean", "weighted avg"]) && !(apart && q.takes(&["average", "mean", "avg"])) {
        return None;
    }
    q.claim("a weighted average");
    let n = q.nums();
    let mixed: Vec<usize> = n.iter().copied().filter(|&i| q.t[i].pct).collect();
    let (v, w): (Vec<Rat>, Vec<Rat>) = if 2 * mixed.len() == n.len() {
        // 90 at 30%, 80 at 70%
        (n.iter().filter(|&&i| !q.t[i].pct).map(|&i| q.val(i)).collect(), mixed.iter().map(|&i| q.frac(i)).collect())
    } else if let Some(at) = q.find("weights").or_else(|| q.find("weight")) {
        let sing = q.find("weights").is_none();
        if sing && n.len() >= 4 {
            // 90 weight 2, 80 weight 3
            (n.iter().step_by(2).map(|&i| q.val(i)).collect(), n.iter().skip(1).step_by(2).map(|&i| q.val(i)).collect())
        } else {
            (n.iter().filter(|&&i| i < at).map(|&i| q.val(i)).collect(), n.iter().filter(|&&i| i > at).map(|&i| q.val(i)).collect())
        }
    } else {
        let l = lists(&mut q.clone(), true);
        match &l[..] { [a, b] => (a.clone(), b.clone()), _ => (vec![], vec![]) }
    };
    n.iter().for_each(|&i| q.mark(i, 1));
    q.allow(LEGAL);
    q.allow(&["weights", "weight", "weighted", "worth", "counts", "respectively", "grades", "each", "×", "x", "*"]);
    if v.is_empty() || v.len() != w.len() {
        return Some(Err("I need one weight for every value, for example weighted average of 90, 80 with weights 0.3, 0.7".into()));
    }
    let all = sum(&w);
    if w.iter().any(|x| x.is_neg()) || all.is_zero() {
        return Some(Err("Weights cannot be negative, and they cannot all be 0".into()));
    }
    let t = sum(&v.iter().zip(&w).map(|(a, b)| a * b).collect::<Vec<_>>());
    let mut a = ans("Weighted average", format!("{} with weights {}", listing(&v), listing(&w))).rat(&(&t / &all)).step("Multiply each value by its weight and add", show(&t)).step("Divide by the sum of the weights", format!("{} / {}", show(&t), show(&all)));
    if !all.is_one() { a = a.note(format!("The weights add up to {}, not 1, so the sum was divided by that", show(&all))); }
    Some(Ok(a))
}
fn grade(q: &mut Q) -> Out {
    if !q.has(&["final", "final exam", "exam"]) || !q.has(&["need", "needed", "get", "score", "want"]) || !q.has(&["grade", "currently", "current", "average", "worth", "counts"]) && !q.has(&["final is", "exam is"]) || q.has(&["probability", "chance"]) {
        return None;
    }
    let w = q.nums().into_iter().find(|&i| q.t[i].pct && (0..i).rev().take(4).any(|k| matches!(q.raw(k), "worth" | "counts" | "weight" | "weighs") || q.at(k, "final is") + q.at(k, "exam is") > 0))?;
    q.claim("the grade needed on a final exam");
    q.mark(w, 1);
    let w = q.frac(w);
    // Points out of 100, whether written 85 or 85%
    let want = q.after_at(&["to get a", "to get an", "to get", "to end with", "to finish with", "for a", "for an", "to have", "end up with", "to pass with", "to earn", "to make", "goal", "want", "want a", "want to get", "target"]).map(|i| q.val(i));
    let have = q.after_at(&["have", "current grade", "current", "currently", "grade is", "average is", "have an", "have a", "at"]).map(|i| q.val(i)).or_else(|| q.nums().first().copied().map(|i| { q.mark(i, 1); q.val(i) }));
    q.allow(&["final", "exam", "need", "needed", "grade", "currently", "current", "average", "worth", "counts", "class", "overall", "course", "score", "my", "get", "end", "finish", "earn", "and", "weight", "right", "now", "total", "pass", "up", "make", "want", "have", "with", "if", ",", "?"]);
    let (Some(t), Some(c)) = (want, have) else { return Some(Err("I need your current grade, the grade you want and what the final is worth".into())) };
    if w <= r(0) || w > r(1) {
        return Some(Err("The final must be worth more than 0% and at most 100%".into()));
    }
    let x = (&t - &c * (r(1) - &w)) / &w;
    let mut a = ans("Grade needed", format!("the score needed on a final worth {} to turn {} into {}", pct(&w), show(&c), show(&t))).rat(&x).step("target = current × (1 - w) + final × w", format!("({} - {} × {}) / {} {}", show(&t), show(&c), show(&(r(1) - &w)), show(&w), eq(&x)));
    a.result = near(&x).replace("≈ ", "about ");
    if x > r(100) { a = a.note("That is above 100, so without extra credit the target is out of reach"); }
    if x <= r(0) { a = a.note("That is 0 or less, so the target is already safe"); }
    Some(Ok(a.assume(format!("the current grade covers the other {} of the course", pct(&(r(1) - &w))))))
}

// ---------- intervals and sample sizes ----------
/// The confidence level, if one is named.
fn level(q: &mut Q) -> Option<Rat> {
    let l = q.before(&["confidence level", "confidence interval", "confidence", "ci", "level of confidence"]).or_else(|| q.after(&["confidence level", "level of confidence", "confidence", "confident"])).or_else(|| q.percent())?;
    // "95 confidence" means 95%, but 150% stays above 1 and is refused
    let percent = q.t.iter().any(|t| t.pct && t.num.as_ref().is_some_and(|v| v / r(100) == l));
    Some(if l > r(1) && !percent { l / r(100) } else { l })
}
fn between(a: LifeAnswer, lo: &Num, hi: &Num, m: &Num, unit: impl Fn(&Num) -> String) -> LifeAnswer {
    let mut a = a.words(format!("{} to {}", unit(lo), unit(hi)));
    a.enclosed();
    a.value = Value::Between(lo.clone(), hi.clone());
    a.rows(&["", "Value"], vec![vec!["Lower end".into(), unit(lo)], vec!["Upper end".into(), unit(hi)], vec!["Margin of error".into(), unit(m)]])
}
const MEANING: &str = "The level describes the method: out of many such samples, that share of the intervals would contain the true value";
fn confidence(q: &mut Q) -> Out {
    if !q.has(&["confidence interval", "ci", "confidence"]) {
        return None;
    }
    q.claim("a confidence interval");
    let known = q.takes(&["known population standard deviation", "known sigma", "population standard deviation is known", "known", "z interval"]) || q.has(&["population standard deviation", "sigma", "σ"]);
    let l = q.clone().before(&["confidence level", "confidence interval", "confidence", "ci"]).is_some() || q.clone().after(&["confidence level", "confidence"]).is_some() || q.nums().iter().any(|&i| q.t[i].pct);
    let l = if l { level(q) } else { None };
    q.takes(&["confidence interval", "confidence level", "confidence", "ci"]);
    let s = q.after(SD).or_else(|| q.before(SD));
    let m = if s.is_some() { q.after(MEAN) } else { None };
    let given = l.is_some();
    let l = l.unwrap_or_else(|| fr(19, 20));
    q.allow(&["interval", "population", "true", "level", "mean", "sample", "average", "t"]);
    let (centre, var, n, list) = match (s, m) {
        (Some(s), Some(m)) => match size(q) { Some(n) => (m, &s * &s, n, None), None => return Some(Err("I need the sample size too, for example n = 30".into())) },
        (None, _) => {
            let v = data(q);
            if v.len() < 2 { return Some(Err("I need either the data, or the mean, the standard deviation and the sample size".into())); }
            (mean(&v), variance(&v, true), n_of(&v), Some(v))
        }
        _ => return Some(Err("I need the sample mean too".into())),
    };
    q.allow(LEGAL);
    Some((|| {
        if n < r(2) || !n.is_int() { return Err("The sample size must be a whole number of at least 2".into()); }
        let z = Dist::Normal { mean: r(0), var: r(1) };
        let t = Dist::StudentT { df: &n - r(1) };
        let (d, o) = if known && list.is_none() { (&z, &t) } else { (&t, &z) };
        let (lo, hi, m, k) = interval(&centre, &(&var / &n), &l, d)?;
        let read = match &list { Some(v) => format!("a {} confidence interval for the mean behind {}", pct(&l), listing(v)), None => format!("a {} confidence interval for a mean, from a sample of {} with mean {} and standard deviation {}", pct(&l), show(&n), show(&centre), dec(&sqrt(&var))) };
        let mut a = between(ans("Confidence interval", read), &lo, &hi, &m, |x| x.dec(6));
        a = a.step("Standard error: sd / √n", sqrt(&(&var / &n)).dec(8)).step(format!("Critical value of {}", d.name()), k.dec(8)).step("Mean ± critical value × standard error", format!("{} ± {}", near(&centre).trim_start_matches("≈ "), m.dec(6)));
        let (lo, hi, ..) = interval(&centre, &(&var / &n), &l, o)?;
        a = a.alt(if known && list.is_none() { "If the standard deviation came from the sample itself (t)" } else { "If that standard deviation is the known population value (z)" }, format!("{} to {}", lo.dec(6), hi.dec(6)));
        if !given { a = a.note("No level was given, so 95% was used"); }
        Ok(a.assume(NORMAL).assume("the sample was drawn at random").note(MEANING))
    })())
}
/// Confidence interval for a share: 60 out of 100.
fn proportion(q: &mut Q) -> Out {
    if !q.has(&["confidence interval", "ci", "confidence"]) || !(q.has(&["proportion"]) || (0..q.len()).any(|i| q.is_num(i) && (q.raw(i + 1) == "/" && q.is_num(i + 2) || q.at(i + 1, "out of") > 0 || q.at(i + 1, "successes") > 0))) || q.has(SD) {
        return None;
    }
    q.claim("a confidence interval for a proportion");
    let hit = (0..q.len()).find_map(|i| if !q.is_num(i) { None } else if q.raw(i + 1) == "/" && q.is_num(i + 2) { Some((i, i + 2)) } else if q.at(i + 1, "out of") > 0 && q.is_num(i + 3) { Some((i, i + 3)) } else { None });
    let (x, n) = if let Some((a, b)) = hit { q.mark(a, b + 1 - a); (q.val(a), q.val(b)) } else {
        let x = q.before(&["successes", "success"]);
        let n = size(q).or_else(|| q.before(&["trials"]));
        let p = if x.is_none() { q.after(&["proportion of", "proportion", "p hat"]) } else { None };
        match (x, p, n) { (Some(x), _, Some(n)) => (x, n), (None, Some(p), Some(n)) => (&p * &n, n), _ => return Some(Err("I need the count and the sample size, for example 60 out of 100".into())) }
    };
    let l = level(q);
    let given = l.is_some();
    let l = l.unwrap_or_else(|| fr(19, 20));
    q.allow(LEGAL);
    q.allow(&["confidence", "interval", "proportion", "ci", "level", "population", "true", "successes", "trials", "people", "voters", "said", "yes", "?"]);
    Some((|| {
        if n < r(1) || !n.is_int() || x.is_neg() || x > n { return Err("The count must lie between 0 and the sample size".into()); }
        let p = &x / &n;
        let z = Dist::Normal { mean: r(0), var: r(1) };
        let (lo, hi, m, k) = interval(&p, &(&p * (r(1) - &p) / &n), &l, &z)?;
        let say = |v: &Num| format!("{}%", fixed(&(v.mid() * r(100)), 2));
        let title = || ans("Confidence interval for a proportion", format!("a {} confidence interval for a share seen as {} out of {}", pct(&l), show(&x), show(&n)));
        let few = x < r(10) || &n - &x < r(10);
        let mut a = between(title(), &lo, &hi, &m, say);
        a = a.step("Observed share", format!("{} / {} = {}", show(&x), show(&n), pct(&p))).step("Standard error: √(p(1 - p)/n)", sqrt(&(&p * (r(1) - &p) / &n)).dec(6)).step("Critical value of the standard normal distribution", k.dec(6));
        // Wilson (1927): solve |p - q| = z √(q(1-q)/n) for q
        let z2 = k.mid() * k.mid();
        let c = (&p + &z2 / (r(2) * &n)) / (r(1) + &z2 / &n);
        let h = sqrt(&((&p * (r(1) - &p) / &n + &z2 / (r(4) * &n * &n)) / (r(1) + &z2 / &n).pow(2))).mid() * k.mid();
        let near_to = |x: Rat| { let e = fr(1, 1 << 50); Num { lo: &x - &e, hi: &x + &e, form: String::new() } };
        let (wl, wh, wm) = (near_to((&c - &h).max(r(0))), near_to((&c + &h).min(r(1))), near_to(h.clone()));
        if few {
            // The textbook formula gives nonsense here, such as 0% to 0% for 0 out of 20
            let plain = a.result;
            a = between(title(), &wl, &wh, &wm, say).step("Observed share", format!("{} / {} = {}", show(&x), show(&n), pct(&p))).step("Critical value of the standard normal distribution", k.dec(6)).step("Solve |p - q| = z × √(q(1 - q)/n) for q", format!("centre {} and half-width {}", w_pct(&c), w_pct(&h)));
            a = a.note("Fewer than 10 on one side, so Wilson's interval was used; the textbook formula p ± z × √(p(1 - p)/n) is poor there").alt("By the textbook formula, unreliable here", plain);
        } else {
            a = a.alt("Wilson's interval, better for small samples and shares near 0% or 100%", format!("{} to {}", say(&wl), say(&wh)));
        }
        if !given { a = a.note("No level was given, so 95% was used"); }
        Ok(a.assume("the sample was drawn at random").note(MEANING).estimate("The method treats a count as if it were normally distributed, which is only approximately true"))
    })())
}
fn w_pct(x: &Rat) -> String {
    format!("{}%", fixed(&(x * r(100)), 2))
}
fn margin(q: &mut Q) -> Out {
    if !q.has(&["margin of error", "margin"]) || q.has(&["sample size", "how many people", "profit", "how large"]) && q.after(&["n", "sample size"]).is_none() {
        return None;
    }
    q.takes(&["margin of error", "margin"]);
    q.claim("a margin of error");
    let s = q.after(SD);
    let p = q.after(&["proportion"]);
    let n = size(q).or_else(|| q.after(&["poll of", "survey of"]));
    let l = level(q);
    let given = l.is_some();
    let l = l.unwrap_or_else(|| fr(19, 20));
    let n = n.or_else(|| q.number());
    q.allow(LEGAL);
    q.allow(&["poll", "survey", "confidence", "level", "sample", "people", "size"]);
    let Some(n) = n else { return Some(Err("I need the sample size, for example margin of error for a poll of 1000 people".into())) };
    Some((|| {
        if n < r(1) || !n.is_int() { return Err("The sample size must be a whole number of at least 1".into()); }
        let z = Dist::Normal { mean: r(0), var: r(1) };
        if let Some(s) = s {
            let (_, _, m, k) = interval(&r(0), &(&s * &s / &n), &l, &z)?;
            let a = ans("Margin of error", format!("the {} margin of error of a mean from {} values with standard deviation {}", pct(&l), show(&n), show(&s))).number(&m);
            return Ok(a.step("Critical value × sd / √n", format!("{} × {} / √{}", k.dec(6), show(&s), show(&n))).assume(NORMAL).note("The normal critical value was used, right when the standard deviation is known or the sample is large"));
        }
        let q = p.clone().unwrap_or_else(|| fr(1, 2));
        if q.is_neg() || q > r(1) { return Err("A proportion must lie between 0 and 1".into()); }
        let (_, _, m, k) = interval(&r(0), &(&q * (r(1) - &q) / &n), &l, &z)?;
        let mut a = ans("Margin of error", format!("the {} margin of error of a poll of {} people", pct(&l), show(&n))).number(&m);
        a.result = format!("±{}%", fixed(&(m.mid() * r(100)), 2));
        a = a.step("Critical value × √(p(1 - p)/n)", format!("{} × √({} × {} / {})", k.dec(6), show(&q), show(&(r(1) - &q)), show(&n)));
        if p.is_none() { a = a.note("The share was not given, so 50% was used, which gives the largest margin"); }
        if !given { a = a.note("No level was given, so 95% was used"); }
        Ok(a.assume("people were chosen at random").estimate("It treats a count as normally distributed, and real polls have other errors too"))
    })())
}
fn sample_size(q: &mut Q) -> Out {
    if !q.has(&["sample size", "how many people", "how large a sample", "sample"]) || !q.has(&["margin of error", "margin", "within"]) || q.clone().after(&["sample size", "n"]).is_some() {
        return None;
    }
    q.claim("a sample size");
    // "3% margin of error" before "margin of error 3%": the number after it may be the confidence level
    let e = (0..q.len()).find(|&i| q.is_num(i) && q.at(i + 1, "margin") > 0).or_else(|| q.after_at(&["margin of error", "margin", "within"]));
    let Some(e) = e else { return Some(Err("I need the margin of error, for example 3%".into())) };
    q.mark(e, 1);
    let share = q.t[e].pct || q.val(e) < r(1);
    let e = q.frac(e);
    let s = q.after(SD);
    let l = level(q);
    let given = l.is_some();
    let l = l.unwrap_or_else(|| fr(19, 20));
    let p = q.after(&["proportion"]);
    q.allow(LEGAL);
    q.allow(&["sample", "size", "margin", "error", "confidence", "level", "large", "people", "survey", "needed", "required", "poll", "within", "points", "mean", "estimate", "proportion"]);
    Some((|| {
        if e <= r(0) || l <= r(0) || l >= r(1) { return Err("The margin must be greater than 0, and the confidence level between 0% and 100%".into()); }
        let var = match (&s, &p) { (Some(s), _) => s * s, (None, Some(p)) => p * (r(1) - p), _ if share => fr(1, 4), _ => return Err("I need the standard deviation for a margin that is not a percentage".into()) };
        let z = Dist::Normal { mean: r(0), var: r(1) }.quantile(&((r(1) + &l) / r(2)))?;
        let f = |z: &Rat| z * z * &var / (&e * &e);
        let (a, b) = (ceil(&f(&z.lo)), ceil(&f(&z.hi)));
        if a != b { return Err("The size falls too close to a whole number to round safely".into()); }
        let mut x = ans("Sample size", format!("how many to ask for a margin of {} at {} confidence", if share && s.is_none() { pct(&e) } else { show(&e) }, pct(&l))).rat(&Rat::from(a)).step("n = (critical value / margin)² × variance", format!("({} / {})² × {} = {}", z.dec(6), show(&e), show(&var), sig(&f(&z.mid()), 7))).step("Round up", "a smaller sample would miss the target");
        if s.is_none() && p.is_none() { x = x.note("The share was not given, so 50% was used, the safest choice"); }
        if !given { x = x.note("No confidence level was given, so 95% was used"); }
        Ok(x.assume("the sample is random and the population much larger").estimate("It treats the sample average as normally distributed, which is only approximately true"))
    })())
}

// ---------- tests ----------
fn verdict(a: LifeAnswer, p: &Num) -> LifeAnswer {
    let small = p.hi < fr(1, 20);
    a.note(format!("At the common 5% level this is {}", if small { "significant: such data would be unusual if there were no real difference" } else { "not significant: the data are compatible with no real difference, which is not proof that there is none" }))
}
fn t_test(q: &mut Q) -> Out {
    if !(q.takes(&["t test", "ttest", "students t test", "student t test", "welch", "welchs t test", "welch t test", "welchs test"])) {
        return None;
    }
    q.claim("a t-test");
    let paired = q.takes(&["paired", "matched", "dependent"]);
    let pooled = q.takes(&["pooled", "equal variances", "equal variance"]);
    let one = q.takes(&["one tailed", "one sided", "1 tailed"]);
    q.takes(&["two tailed", "two sided", "two sample", "2 sample", "one sample", "1 sample", "unpaired", "independent", "unequal variances"]);
    let s = q.after(SD).or_else(|| q.before(SD));
    let xbar = if s.is_some() { q.after(&["sample mean", "x bar", "xbar"]) } else { None };
    let mu = q.after(&["null hypothesis", "hypothesized mean", "population mean", "mu", "μ", "mean of", "against", "mean", "null mean", "h 0", "test value"]);
    q.allow(&["t", "statistic", "vs", "versus", "between", "test", "mean", "mu", "x", "y", "a", "b", "group", "groups", "against", "samples", "comparing", "compare"]);
    let two = |t: &TTest, name: &str, read: String| {
        let v = t.t();
        let mut a = ans(name, read).number(&t.p);
        a.result = format!("t = {}, p = {}", v.dec(6), t.p.prob(6));
        a = a.step("Difference", near(&t.diff).trim_start_matches("≈ ")).step("Difference divided by its standard error", format!("t = {}", v.dec(8))).step("Degrees of freedom", near(&t.df).trim_start_matches("≈ "));
        a = a.step("Two-sided p-value from the t distribution", t.p.prob(8)).rows(&["", "Value"], vec![vec!["t".into(), v.dec(8)], vec!["Degrees of freedom".into(), near(&t.df).trim_start_matches("≈ ").into()], vec!["p (two-sided)".into(), t.p.prob(8)]]);
        let half = t.p.scale(&fr(1, 2), "");
        a = a.alt("One-sided p-value, in the direction observed", half.prob(8));
        if one { a.result = format!("t = {}, one-sided p = {}", v.dec(6), half.prob(6)); }
        verdict(a.assume(NORMAL), if one { &half } else { &t.p })
    };
    if let Some(s) = &s {
        let n = size(q);
        q.allow(LEGAL);
        let (Some(n), Some(m), Some(x)) = (n, mu, xbar) else { return Some(Err("I need the sample mean, the mean it is tested against, the standard deviation and the sample size, for example t-test sample mean 52, population mean 50, sd 5, n 30".into())) };
        if n < r(2) || !n.is_int() || s <= &r(0) {
            return Some(Err("I need a whole sample size of at least 2 and a standard deviation greater than 0".into()));
        }
        return Some(TTest::new(&x - &m, s * s / &n, &n - r(1)).map(|t| two(&t, "One-sample t-test", format!("whether a sample of {} with mean {} and standard deviation {} differs from {}", show(&n), show(&x), show(s), show(&m)))));
    }
    let mut l = lists(q, true);
    q.allow(LEGAL);
    if mu.is_some() && l.len() > 1 { l = vec![l.concat()]; }
    Some((|| match (&l[..], mu) {
        ([v], m) => {
            let given = m.is_some();
            let m = m.unwrap_or_else(|| r(0));
            let t = t_one_sample(v, &m)?;
            let a = two(&t, "One-sample t-test", format!("whether the mean behind {} differs from {}", listing(v), show(&m)));
            Ok(if given { a } else { a.note("No mean to test against was given, so 0 was used") })
        }
        ([x, y], None) => {
            let read = |k: &str| format!("whether the means behind {} and {} differ ({k})", listing(x), listing(y));
            let other = |a: LifeAnswer, n: &str, t: Result<TTest, String>| match t { Ok(t) => a.alt(n, format!("t = {}, df = {}, p = {}", t.t().dec(6), near(&t.df).trim_start_matches("≈ "), t.p.prob(6))), Err(_) => a };
            if paired {
                return Ok(two(&t_paired(x, y)?, "Paired t-test", read("pairs matched in order")));
            }
            let t = t_two_sample(x, y, pooled)?;
            let welch = "The t statistic is exact, but Welch's test takes its p-value from a t distribution that only approximates the true one";
            let mut a = two(&t, "Two-sample t-test", read(if pooled { "assuming equal variances" } else { "Welch's test, which does not assume equal variances" }));
            a = other(a, if pooled { "Without assuming equal variances (Welch)" } else { "Assuming equal variances (pooled, Student)" }, t_two_sample(x, y, !pooled));
            if x.len() == y.len() { a = other(a, "If the values are matched pairs", t_paired(x, y)); }
            Ok(if pooled || t.square.is_zero() { a } else { a.estimate(welch) })
        }
        _ => Err("I need one list and a mean to test against, or two lists, for example t-test 5,6,7 vs 8,9,9".into()),
    })())
}
fn chi(q: &mut Q) -> Out {
    if !q.takes(&["chi square test", "chi squared test", "chisquare test", "chi square", "chi squared", "goodness of fit", "test of independence", "chi 2 test"]) {
        return None;
    }
    q.claim("a chi-square test");
    q.takes(&["goodness of fit", "test of independence", "independence", "test for independence"]);
    let named = q.takes(&["expected", "expecting"]);
    q.takes(&["observed", "observing"]);
    let l = lists(q, true);
    q.allow(LEGAL);
    q.allow(&["test", "table", "observed", "expected", "uniform", "equal", "vs", "counts", "contingency", "goodness", "fit", "square", "²", "against", "rows", "row", "frequencies"]);
    Some((|| {
        let finish = |a: LifeAnswer, x: Rat, df: i64, low: bool| -> Result<LifeAnswer, String> {
            let p = Dist::ChiSquare { df: r(df) }.between(Some((x.clone(), true)), None)?;
            let mut a = a.number(&p);
            a.result = format!("χ² = {}, p = {}", dec(&Num::exact(x.clone())), p.prob(6));
            a = a.step("Statistic: sum of (observed - expected)² / expected", short(&Num::exact(x.clone()))).step("Degrees of freedom", df.to_string()).step("Upper tail of the chi-square distribution", p.prob(8));
            a = verdict(a, &p).rows(&["", "Value"], vec![vec!["χ²".into(), short(&Num::exact(x))], vec!["Degrees of freedom".into(), df.to_string()], vec!["p".into(), p.prob(8)]]);
            if low { a = a.note("Some expected counts are below 5, so the chi-square approximation is rough here"); }
            Ok(a.estimate("The statistic is exact, but its p-value comes from the chi-square distribution, which counts follow only approximately"))
        };
        let five = r(5);
        // A table: three or more rows, or two rows when nothing is called expected
        if l.len() >= 3 || (l.len() == 2 && !named) {
            let e = expected_table(&l)?;
            let x = chi_square(&l.concat(), &e.concat())?;
            let df = (l.len() as i64 - 1) * (l[0].len() as i64 - 1);
            let a = ans("Chi-square test of independence", format!("whether rows and columns are related in a table with rows {}", l.iter().map(|r| format!("({})", listing(r))).collect::<Vec<_>>().join(", ")));
            let a = a.step("Expected count: row total × column total / grand total", e.iter().map(|r| format!("({})", r.iter().map(|x| near(x).trim_start_matches("≈ ").to_string()).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(", "));
            let low = e.concat().iter().any(|e| e < &five);
            let mut a = finish(a, x, df, low)?;
            if l.len() == 2 && l[0].len() == 2 {
                let y = sum(&l.concat().iter().zip(e.concat().iter()).map(|(o, e)| { let d = (o - e).abs() - fr(1, 2); let d = if d.is_neg() { r(0) } else { d }; &d * &d / e }).collect::<Vec<_>>());
                let p = Dist::ChiSquare { df: r(1) }.between(Some((y.clone(), true)), None)?;
                a = a.alt("With Yates' correction for 2 by 2 tables", format!("χ² = {}, p = {}", dec(&Num::exact(y)), p.prob(6)));
            }
            if l.len() == 2 {
                if let Ok(x) = chi_square(&l[0], &l[1]) {
                    let p = Dist::ChiSquare { df: r(l[0].len() as i64 - 1) }.between(Some((x.clone(), true)), None)?;
                    a = a.alt("If the second list holds expected counts", format!("χ² = {}, p = {}", dec(&Num::exact(x)), p.prob(6)));
                }
            }
            return Ok(a);
        }
        let (o, e, even) = match &l[..] {
            [o, e] => (o.clone(), e.clone(), false),
            [o] if o.len() >= 2 => (o.clone(), vec![mean(o); o.len()], true),
            _ => return Err("I need the observed counts, for example chi-square test observed 10, 20, 30 expected 20, 20, 20".into()),
        };
        let x = chi_square(&o, &e)?;
        if o.len() < 2 { return Err("This test needs at least two categories".into()); }
        let mut a = ans("Chi-square goodness of fit", format!("whether counts {} fit expected counts {}", listing(&o), listing(&e)));
        if even { a = a.note("No expected counts were given, so equal ones were used"); }
        if sum(&o) != sum(&e) { a = a.note(format!("The observed counts add up to {} but the expected ones to {}; they should agree", show(&sum(&o)), show(&sum(&e)))); }
        finish(a, x, o.len() as i64 - 1, e.iter().any(|e| e < &five))
    })())
}

// ---------- two lists ----------
fn pairs(q: &mut Q) -> Out {
    let fit = q.takes(&["linear regression", "line of best fit", "best fit line", "least squares line", "regression line", "regression", "least squares", "trend line", "trendline", "linear fit", "fit a line", "best fit", "best fitting line"]);
    let spearman = q.takes(&["spearman correlation", "spearmans correlation", "spearman rank correlation", "spearmans rank correlation", "rank correlation", "spearmans rho", "spearman"]);
    let square = q.takes(&["r squared", "r 2", "r2", "r ²", "coefficient of determination"]);
    let cov = q.takes(&["covariance", "cov"]);
    let cor = q.takes(&["pearson correlation coefficient", "correlation coefficient", "pearson correlation", "pearsons r", "r value", "correlation", "corr", "pearson"]);
    if !(fit || spearman || square || cov || cor) {
        return None;
    }
    q.claim(if fit { "a line of best fit" } else { "a correlation" });
    let population = q.takes(&["population"]);
    // Prediction: "predict y at x = 5", "when x is 10"
    let at = if fit { q.after(&["predict y at x", "predict at x", "predict for x", "predict y when x", "when x is", "when x", "at x", "predict y for x", "for x", "predict at", "predict"]) } else { None };
    if at.is_some() { q.takes(&["predict"]); }
    let l = lists(q, true);
    q.allow(LEGAL);
    q.allow(&["x", "y", "xs", "ys", "between", "vs", "versus", "through", "line", "fit", "linear", "against", "predict", "slope", "intercept", "equation", "sample", "a", "coefficient"]);
    let (x, y): (Vec<Rat>, Vec<Rat>) = if l.len() == 2 && l[0].len() > 2 || l.len() == 2 && !q.t.iter().any(|t| t.raw == "(") {
        (l[0].clone(), l[1].clone())
    } else if l.len() >= 2 && l.iter().all(|p| p.len() == 2) {
        (l.iter().map(|p| p[0].clone()).collect(), l.iter().map(|p| p[1].clone()).collect())
    } else {
        return Some(Err("I need two lists of the same length, or points, for example (1,2), (2,3), (3,5)".into()));
    };
    let read = format!("x = {} and y = {}", listing(&x), listing(&y));
    Some((|| {
        if x.len() != y.len() { return Err(format!("The two lists must have the same length, but they have {} and {} values", x.len(), y.len())); }
        if x.len() < 2 { return Err("I need at least two pairs of values".into()); }
        if cov {
            let s = sxy(&x, &y);
            let n = n_of(&x);
            let (a, b) = (&s / (&n - r(1)), &s / &n);
            let (a, b, w) = if population { (b, a, "sample (divide by n - 1)") } else { (a, b, "whole population (divide by n)") };
            return Ok(ans("Covariance", format!("the {} covariance of {read}", if population { "population" } else { "sample" })).rat(&a).step("Sum of products of distances from the means", show(&s)).step("Divide", format!("{} / {}", show(&s), if population { show(&n) } else { show(&(&n - r(1))) })).alt(format!("If the data are a {w}"), short(&Num::exact(b))));
        }
        let ranked = (ranks(&x), ranks(&y));
        let (u, v) = if spearman { (&ranked.0, &ranked.1) } else { (&x, &y) };
        let f = regression(u, v);
        let flat = "One of the lists does not vary, so a correlation is undefined";
        if !fit {
            let f = f.map_err(|_| flat.to_string())?;
            let (r2, neg) = f.r2.ok_or(flat)?;
            let c = signed_root(&r2, neg);
            if square { return Ok(ans("R squared", format!("the share of the variation of y explained by a straight line, for {read}")).rat(&r2)); }
            let mut a = ans(if spearman { "Spearman rank correlation" } else { "Correlation" }, format!("the {} correlation of {read}", if spearman { "Spearman (rank)" } else { "Pearson" })).number(&c);
            if spearman { a = a.step("Ranks of x", listing(u)).step("Ranks of y", listing(v)).note("Equal values share the average of their ranks"); } else { a = a.step("Sum of products over the root of the sums of squares", format!("{} / √({} × {})", show(&sxy(u, v)), show(&sxx(u)), show(&sxx(v)))); }
            return Ok(a.note(format!("R squared is {}", short(&Num::exact(r2)))).note("Correlation measures how close the points are to a line; it does not show that one causes the other"));
        }
        let f = f?;
        let line = |s: &dyn Fn(&Rat) -> String| {
            let (m, b) = (&f.slope, &f.intercept);
            let head = if m.is_zero() { String::new() } else if m.is_one() { "x".into() } else if (-m).is_one() { "-x".into() } else { format!("{} x", s(m)) };
            if head.is_empty() { format!("y = {}", s(b)) } else if b.is_zero() { format!("y = {head}") } else { format!("y = {head} {} {}", if b.is_neg() { "-" } else { "+" }, s(&b.abs())) }
        };
        let approx = |x: &Rat| near(x).trim_start_matches("≈ ").to_string();
        let mut rows = vec![vec!["Slope".into(), short(&Num::exact(f.slope.clone()))], vec!["Intercept".into(), short(&Num::exact(f.intercept.clone()))]];
        if let Some((r2, neg)) = &f.r2 {
            rows.push(vec!["Correlation r".into(), dec(&signed_root(r2, *neg))]);
            rows.push(vec!["R squared".into(), short(&Num::exact(r2.clone()))]);
        }
        let mut a = ans("Line of best fit", format!("the least-squares line through {read}")).words(line(&show));
        let d = line(&approx);
        if a.result != d { a.decimal = Some(d); }
        a.expr = Some(format!("({})*x + ({})", f.slope, f.intercept));
        a = a.step("Slope: Σ(x - x̄)(y - ȳ) / Σ(x - x̄)²", format!("{} / {} {}", show(&sxy(&x, &y)), show(&sxx(&x)), eq(&f.slope))).step("Intercept: ȳ - slope × x̄", format!("{} - {} × {} {}", show(&mean(&y)), show(&f.slope), show(&mean(&x)), eq(&f.intercept)));
        if let Some(at) = at {
            let v = &f.slope * &at + &f.intercept;
            let l = a.result.clone();
            a.title = "Prediction from a line of best fit".into();
            a = a.rat(&v).step(format!("Put x = {} into {l}", show(&at)), short(&Num::exact(v.clone())));
            let s = sorted(&x);
            if at < s[0] || at > s[s.len() - 1] { a = a.note("This x lies outside the data, so the prediction is an extrapolation and less trustworthy"); }
        }
        Ok(a.rows(&["", "Value"], rows).note("The line minimises the sum of squared vertical distances"))
    })())
}
