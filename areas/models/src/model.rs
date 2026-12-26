//! What a model says: the letters with their ranges, in a sentence and in a table, and what can be asked of it afterwards. A
//! model keeps the call that made it, table and all, so everything that is asked later is worked out from the same rows.
use crate::{data::*, solve::*};
use quod_area::draw::Picture;
use quod_area::forms::{chance, figure};
use quod_area::tables::{Column, Table};
use quod_area::{say, tails, Basis, Cx, No, Out, R};
use quod_expr::Expr;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Line, Odds, Count, Hazard }
pub struct Fit {
    pub kind: Kind,
    pub y: String,
    /// What the odds are the odds of: `churn = yes`
    pub what: String,
    pub unit: String,
    pub d: Design,
    pub target: Vec<f64>,
    pub b: Vec<f64>,
    pub cov: Vec<f64>,
    /// Of what is left over; infinite where the bell curve is used
    pub freedom: f64,
    pub fitted: Vec<f64>,
    pub leverage: Vec<f64>,
    /// Spread about the line
    pub scatter: f64,
    pub rest: f64,
    pub like: f64,
    pub null: f64,
    pub offset: Vec<f64>,
    pub event: Vec<bool>,
    pub pearson: f64,
}
fn table(cx: &Cx, e: &Expr) -> R<Table> {
    match Table::of(e) { Some(t) => Ok(t), None => cx.refuse(No::Input, "A model needs a table with named columns") }
}
fn text(e: Option<&Expr>) -> String { e.and_then(Expr::as_str).unwrap_or("").to_string() }
const YES: &[&str] = &["1", "yes", "y", "true", "t", "event", "dead", "died", "death", "deceased", "failed", "failure", "relapse", "relapsed", "churned", "broken", "broke", "left", "bought", "won", "success", "positive"];
const NO: &[&str] = &["0", "no", "n", "false", "f", "censored", "alive", "lives", "living", "working", "ok", "active", "none", "stayed", "running", "lost", "negative"];
/// Whether it happened, row after row. A column of censored rows says the opposite.
pub fn events(cx: &mut Cx, t: &Table, name: &str, rows: &[usize]) -> R<Vec<bool>> {
    let c = t.need(cx, name)?;
    let lives = ["alive", "surviv", "living"].iter().any(|w| fold_has(name, w));
    let turn = lives || fold_has(name, "censor");
    let mut v = vec![];
    for k in rows {
        let g = quod_area::fold(&c.at(*k).map(|x| group(&x)).unwrap_or_default());
        let e = if YES.contains(&&g[..]) { !(turn && !["event", "dead", "died", "death", "deceased"].contains(&&g[..])) } else if NO.contains(&&g[..]) { turn && !["censored", "alive", "lives", "living"].contains(&&g[..]) } else {
            return cx.refuse(No::Input, say!("{name} has the value {g}. Whether the event happened is written as 1 and 0, yes and no, or dead and alive", name, g));
        };
        v.push(e);
    }
    if lives { cx.note(say!("{name} says that somebody or something was still there, so yes and 1 mean that the end had not come yet", name)) } else if turn { cx.note(say!("{name} says that a row was censored, so 1 means that the event had not happened yet", name)) }
    Ok(v)
}
fn fold_has(t: &str, w: &str) -> bool { quod_area::fold(t).contains(w) }
pub fn kind(name: &str) -> Option<Kind> {
    Some(match name { "LinearModelFit" => Kind::Line, "LogitModelFit" => Kind::Odds, "PoissonModelFit" => Kind::Count, "CoxModelFit" => Kind::Hazard, _ => return None })
}
/// The call as `[table, y, causes, reference, exposure]`, or `[table, time, event, causes, reference]` for Cox.
pub fn fit(cx: &mut Cx, name: &str, a: &[Expr]) -> R<Fit> {
    let Some(kind) = kind(name) else { return cx.refuse(No::Input, "This is no model of a table") };
    let t = table(cx, &a[0])?;
    let at = if kind == Kind::Hazard { 3 } else { 2 };
    let y = text(a.get(1));
    let xs = names(&a[at]);
    if xs.is_empty() || xs.len() != a[at].len() { return cx.refuse(No::Input, "Name the columns that may be causes, as in {\"size\", \"city\"}") }
    let none = Expr::list(vec![]);
    let refs = a.get(at + 1).unwrap_or(&none);
    let time = text(a.get(2));
    let exposure = if kind == Kind::Count { a.get(4).and_then(Expr::as_str).unwrap_or("").to_string() } else { String::new() };
    let ys: Vec<&str> = [Some(&y[..]), (kind == Kind::Hazard).then_some(&time[..]), (!exposure.is_empty()).then_some(&exposure[..])].into_iter().flatten().collect();
    let d = design(cx, &t, &ys, &xs, refs, kind != Kind::Hazard)?;
    let (n, p) = (d.n(), d.p());
    let c = t.need(cx, &y)?.clone();
    let numbers = |cx: &mut Cx, c: &Column| -> R<Vec<f64>> { match c.numbers() { Some(v) => Ok(d.rows.iter().map(|k| v[*k]).collect()), None => cx.refuse(No::Input, say!("{y} is no column of numbers. For an outcome of two kinds there are the odds: LogitModelFit", y = c.name.clone())) } };
    let (mut what, mut offset, mut event) = (y.clone(), vec![0.0; n], vec![]);
    let target = match kind {
        Kind::Line => {
            let v = numbers(cx, &c)?;
            if v.iter().all(|x| *x == 0.0 || *x == 1.0) { cx.note(say!("{y} is only 0 and 1. For such an outcome the odds are the better question: logistic regression", y)) }
            v
        }
        Kind::Odds => {
            let g = groups(&c, &d.rows);
            if g.len() != 2 { return cx.refuse(No::Input, if g.len() < 2 { say!("{y} is {g} in every row that is complete, so there is nothing to compare", y, g = g.first().cloned().unwrap_or_default()) } else { say!("{y} has {n} different values. The odds need an outcome of two kinds, such as yes and no", y, n = g.len()) }) }
            // no before yes, whatever the alphabet says
            let yes = usize::from(!(YES.contains(&&quod_area::fold(&g[0])[..]) && !YES.contains(&&quod_area::fold(&g[1])[..])));
            what = if ["yes", "1"].contains(&&g[yes][..]) { y.clone() } else { format!("{y} = {}", g[yes]) };
            d.rows.iter().map(|k| f64::from(u8::from(c.at(*k).is_some_and(|x| group(&x) == g[yes])))).collect()
        }
        Kind::Count => {
            let v = numbers(cx, &c)?;
            if v.iter().any(|x| *x < 0.0 || x.fract() != 0.0) { return cx.refuse(No::Input, say!("{y} has values that are no counts. A count is 0, 1, 2, ...", y)) }
            if v.iter().all(|x| *x == 0.0) { return cx.refuse(No::Undefined, say!("{y} is 0 in every row", y)) }
            if !exposure.is_empty() {
                let e = numbers(cx, &t.need(cx, &exposure)?.clone())?;
                if e.iter().any(|x| *x <= 0.0) { return cx.refuse(No::Input, say!("{exposure} has to be above 0 in every row", exposure = exposure.clone())) }
                offset = e.iter().map(|x| x.ln()).collect();
                what = format!("{y} per {exposure}");
            }
            v
        }
        Kind::Hazard => {
            let v = numbers(cx, &c)?;
            if v.iter().any(|x| *x < 0.0) { return cx.refuse(No::Input, say!("{y} is below 0 in a row. A time cannot be that", y)) }
            event = events(cx, &t, &time, &d.rows)?;
            if !event.contains(&true) { return cx.refuse(No::Undefined, "In no row did the event happen, so nothing can be compared") }
            what = "the event".into();
            v
        }
    };
    let mut f = Fit { kind, y, what, unit: c.unit.clone(), target, b: vec![], cov: vec![], freedom: f64::INFINITY, fitted: vec![], leverage: vec![], scatter: 0.0, rest: 0.0, like: 0.0, null: 0.0, offset, event, pearson: 0.0, d };
    if n <= p { return cx.refuse(No::Undefined, say!("{n} complete rows are too few for {p} figures to find. Take fewer causes or more rows", n, p)) }
    let idle = match kind {
        Kind::Line => {
            let l = least(cx, &f.d.x, p, &f.target, None)?;
            f.freedom = (n - p + l.idle.len()) as f64;
            let all = { let m = f.target.iter().sum::<f64>() / n as f64; f.target.iter().map(|y| (y - m).powi(2)).sum::<f64>() };
            if all == 0.0 { return cx.refuse(No::Undefined, say!("{y} is the same in every row, so nothing has to be explained", y = f.y.clone())) }
            // What the machine rounds is no scatter
            f.rest = if l.rest < 1e-22 * f.target.iter().map(|y| y * y).sum::<f64>() { 0.0 } else { l.rest };
            f.scatter = (f.rest / f.freedom).sqrt();
            f.cov = l.inverse.iter().map(|v| v * f.scatter * f.scatter).collect();
            f.null = all;
            f.like = -(n as f64) / 2.0 * ((std::f64::consts::TAU * f.rest / n as f64).ln() + 1.0);
            (f.b, f.leverage) = (l.b, l.leverage);
            l.idle
        }
        Kind::Odds | Kind::Count => {
            let w = newton(cx, if kind == Kind::Odds { Family::Yes } else { Family::Count }, &f.d.x, p, &f.target, &f.offset)?;
            if w.away { return separated(cx, &f, &t) }
            (f.like, f.null, f.rest, f.pearson, f.fitted) = (w.like, w.null, w.deviance, w.pearson, w.fitted);
            (f.b, f.cov, f.leverage) = (w.least.b, w.least.inverse, w.least.leverage);
            w.least.idle
        }
        Kind::Hazard => {
            let h = cox(cx, &f.d.x, p, &f.target, &f.event)?;
            if h.away { return separated(cx, &f, &t) }
            (f.b, f.cov, f.like, f.null, f.fitted) = (h.b, h.inverse, h.like, h.null, h.eta);
            h.idle
        }
    };
    if kind == Kind::Line { f.fitted = (0..n).map(|k| f.d.row(k).iter().zip(&f.b).map(|(x, b)| x * b).sum()).collect() }
    f.d.dropped = idle.iter().map(|k| f.d.terms[*k].name.clone()).collect();
    if !idle.is_empty() { cx.note(say!("{names} says nothing new: the other columns settle it already. It is left out, and its figures stand at 0", names = listed(&f.d.dropped))) }
    cx.rests_on(Basis::Machine);
    Ok(f)
}
/// No best place: some cause, or several together, tell the outcome without a mistake. Name the one that does it alone.
fn separated(cx: &mut Cx, f: &Fit, t: &Table) -> R<Fit> {
    let yes: Vec<bool> = if f.kind == Kind::Hazard { f.event.clone() } else { f.target.iter().map(|y| *y > 0.0).collect() };
    for c in &f.d.columns {
        match c {
            Cause::Number(n, _) if f.kind == Kind::Odds => {
                let v = t.need(cx, n)?.numbers().map(|v| f.d.rows.iter().map(|k| v[*k]).collect::<Vec<_>>()).unwrap_or_default();
                let ends = |w: bool| v.iter().zip(&yes).filter(|x| *x.1 == w).fold((f64::MAX, f64::MIN), |m, x| (m.0.min(*x.0), m.1.max(*x.0)));
                let ((a, b), (c, d)) = (ends(false), ends(true));
                let (way, at) = if c >= b { ("from", c) } else if a >= d { ("up to", d) } else { continue };
                return cx.refuse(No::Undefined, say!("{n} alone tells the outcome: every row {way} {at} has {what}, and the others do not. The odds then have no finite figure. This is called complete separation; with more rows it often goes away", n, way = way.to_string(), at = figure(at), what = f.what.clone()));
            }
            Cause::Groups(n, g) => {
                let col = t.need(cx, n)?;
                for x in g {
                    let at: Vec<bool> = f.d.rows.iter().zip(&yes).filter(|r| col.at(*r.0).is_some_and(|v| group(&v) == *x)).map(|r| *r.1).collect();
                    if at.iter().all(|y| *y) && f.kind == Kind::Odds || at.iter().all(|y| !*y) {
                        let all = if at.first() == Some(&true) { "all" } else { "none" };
                        return cx.refuse(No::Undefined, say!("In the group {x} of {n} there are {k} rows, and {all} of them have {what}. The figure for this group is then infinite, which is called complete separation. Join small groups, or leave {n} out", x = x.clone(), n, k = at.len(), all = all.to_string(), what = f.what.clone()));
                    }
                }
            }
            _ => {}
        }
    }
    cx.refuse(No::Undefined, say!("Their figures run away to infinity: together the causes tell {what} without a mistake, at least for some of the rows. This is called separation. Leave a cause out, or take more rows", what = f.what.clone()))
}
impl Fit {
    pub fn se(&self, k: usize) -> f64 { self.cov[k * self.d.p() + k].max(0.0).sqrt() }
    /// Both tails for so many standard errors.
    pub fn tail(&self, z: f64) -> f64 { let z = z.abs(); 2.0 * if self.freedom.is_finite() { tails::t(z, self.freedom) } else { tails::normal(z) } }
    pub fn wide(&self) -> f64 { if self.freedom.is_finite() { tails::t_place(0.025, self.freedom) } else { tails::normal_place(0.025) } }
    fn times(&self) -> bool { self.kind != Kind::Line }
    fn idle(&self, k: usize) -> bool { self.d.dropped.contains(&self.d.terms[k].name) }
    pub fn terms(&self) -> impl Iterator<Item = usize> + '_ { (usize::from(self.d.constant)..self.d.p()).filter(|k| !self.idle(*k)) }
    /// Whether a cause matters as a whole: all its letters at once (Wald).
    pub fn cause(&self, of: usize) -> Option<f64> {
        let v: Vec<usize> = self.terms().filter(|k| self.d.terms[*k].of == of).collect();
        if v.is_empty() || v.iter().any(|k| self.se(*k) == 0.0) { return None }
        let p = self.d.p();
        let q = v.len();
        // In units of their errors, by elimination
        let mut m: Vec<Vec<f64>> = v.iter().map(|i| v.iter().map(|j| self.cov[i * p + j] / self.se(*i) / self.se(*j)).chain([self.b[*i] / self.se(*i)]).collect()).collect();
        let z: Vec<f64> = m.iter().map(|r| r[q]).collect();
        for k in 0..q {
            let at = (k..q).max_by(|a, b| m[*a][k].abs().total_cmp(&m[*b][k].abs()))?;
            m.swap(k, at);
            if m[k][k].abs() < 1e-13 { return None }
            let row = m[k].clone();
            for (i, r) in m.iter_mut().enumerate() { if i != k { let f = r[k] / row[k]; r.iter_mut().zip(&row).for_each(|(x, y)| *x -= f * y) } }
        }
        let w: f64 = (0..q).map(|k| z[k] * m[k][q] / m[k][k]).sum();
        Some(if self.freedom.is_finite() { tails::f(w / q as f64, q as f64, self.freedom) } else { tails::chi(w, q as f64) })
    }
}
fn small(p: f64) -> String { if p < 0.001 { "p < 0.001".into() } else { format!("p = {}", chance(p)) } }
/// What one step of a cause goes with, in words.
fn effect(f: &Fit, k: usize) -> String {
    let t = &f.d.terms[k];
    let b = f.b[k];
    let y = if f.kind == Kind::Line { f.y.clone() } else { f.what.clone() };
    let size = |x: f64| if f.unit.is_empty() || f.kind != Kind::Line { figure(x) } else { format!("{} {}", figure(x), f.unit) };
    let more = if b >= 0.0 { "more" } else { "less" };
    match (&t.against, f.kind) {
        (Some(r), Kind::Line) => format!("{} has {} {more} {y} than {r}", t.name.replace(": ", " "), size(b.abs())),
        (Some(r), _) => format!("{} has {} times the {} of {r}", t.name.replace(": ", " "), figure(b.exp()), measure(f)),
        (None, _) if t.name.contains(" with ") => format!("the two causes of {} change each other's effect", t.name),
        (None, Kind::Line) => format!("1 {}more {} goes with {} {more} {y}", if t.unit.is_empty() { String::new() } else { format!("{} ", t.unit) }, t.name, size(b.abs())),
        (None, _) => format!("1 {}more {} multiplies the {} by {}", if t.unit.is_empty() { String::new() } else { format!("{} ", t.unit) }, t.name, measure(f), figure(b.exp())),
    }
}
fn measure(f: &Fit) -> String {
    match f.kind { Kind::Odds => format!("odds of {}", f.what), Kind::Count => format!("expected {}", f.what), Kind::Hazard => "rate of events".into(), Kind::Line => f.y.clone() }
}
pub fn run(cx: &mut Cx, name: &'static str, a: &[Expr]) -> R {
    let f = fit(cx, name, a)?;
    let (n, p) = (f.d.n(), f.d.p() - f.d.dropped.len());
    let sure = f.scatter > 0.0 || f.kind != Kind::Line;
    let (mut clear, mut not, mut seen, mut apart) = (vec![], vec![], vec![], None);
    for (of, c) in f.d.causes.iter().enumerate() {
        let Some(q) = f.cause(of) else { continue };
        let v: Vec<usize> = f.terms().filter(|k| f.d.terms[*k].of == of).collect();
        // The part of a cause that works together with another says nothing by itself
        let joined = f.d.made.iter().any(|m| m.len() == 2 && f.d.made[of].len() == 1 && m.contains(&f.d.made[of][0]));
        if q >= 0.05 { not.push(format!("{c} ({})", small(q))); if let [k] = v[..] { seen.push(effect(&f, k)) } } else if joined { clear.push(format!("{c} ({})", small(q))) } else if let [k] = v[..] { clear.push(format!("{c} ({}): {}", small(q), effect(&f, k))) } else { clear.push(format!("{c} ({}), with differences between its groups", small(q))); apart = Some(format!("{c} ({})", small(q))) }
    }
    let y = if f.kind == Kind::Odds { format!("the chance of {}", f.what) } else if f.kind == Kind::Hazard { "the time to the event".into() } else { f.what.clone() };
    let rest = if f.d.causes.len() > 1 && !clear.is_empty() { ", the other causes staying the same" } else { "" };
    let mut says = if !sure { format!("{y} follows from these causes without any rest") } else if clear.is_empty() { format!("No dependence of {y} on {} is shown{}", listed(&not), match &seen[..] { [e] if not.len() == 1 => format!(". In these rows {e}, which chance alone can do"), _ => String::new() }) } else if let (1, Some(a)) = (clear.len(), &apart) { format!("{y} differs between the groups of {a}{rest}") } else { format!("{y} goes with {}{rest}", clear.join("; ")) };
    if !clear.is_empty() && !not.is_empty() { says += &format!(". Nothing is shown for {}", listed(&not)) }
    let mut rows = vec![rule("Says", s(says))];
    let mut hide = vec![];
    if f.d.constant {
        let u = if f.kind == Kind::Line { &f.unit[..] } else { "" };
        let v = if f.times() { f.b[0].exp() } else { f.b[0] };
        rows.push(rule("start, with all causes at 0 or in their first group", s(match f.kind { Kind::Odds => format!("odds {}", figure(v)), _ => format!("{} {u}", figure(v)).trim().to_string() })));
    }
    let w = f.wide();
    for k in f.terms() {
        let t = &f.d.terms[k];
        let (b, e) = (f.b[k], f.se(k));
        let g = |x: f64| if f.times() { figure(x.exp()) } else { figure(x) };
        let name = match &t.against { Some(r) => format!("{}, against {r}", t.name), None if t.unit.is_empty() => t.name.clone(), None => format!("{}, for each {}", t.name, t.unit) };
        let value = format!("{}{}", if f.times() { "× " } else { "" }, g(b));
        rows.push(rule(&name, s(if sure { format!("{value} (95%: {} to {}), {}", g(b - w * e), g(b + w * e), small(f.tail(b / e))) } else { value })));
    }
    match f.kind {
        Kind::Line => {
            let r2 = 1.0 - f.rest / f.null;
            rows.push(rule("RSquared", Expr::real(r2)));
            rows.push(rule("AdjustedRSquared", Expr::real(1.0 - (f.rest / f.freedom) / (f.null / (n - 1) as f64))));
            rows.push(rule("Scatter", Expr::real(f.scatter)));
            if p > 1 && sure { let q = (f.null - f.rest) / (p - 1) as f64 / (f.scatter * f.scatter); rows.push(rule("F", Expr::real(q))); rows.push(rule("P", Expr::real(tails::f(q, (p - 1) as f64, f.freedom)))) }
            hide.extend([("RSquared", "share explained, R²"), ("AdjustedRSquared", "the same, corrected for the number of causes"), ("Scatter", if f.unit.is_empty() { "typical distance from the model" } else { "typical distance from the model, in the unit of the outcome" }), ("P", "p of all causes together")]);
            cx.note(say!("{p} of the ups and downs of {y} go along with these causes. That is no proof that they cause them: something else can stand behind both", p = percent(r2), y = f.y.clone()));
        }
        _ => {
            let (lr, df) = (2.0 * (f.like - f.null), (p - usize::from(f.d.constant)) as f64);
            rows.push(rule("ChiSquared", Expr::real(lr)));
            rows.push(rule("P", Expr::real(tails::chi(lr, df))));
            rows.push(rule("LogLikelihood", Expr::real(f.like)));
            hide.extend([("ChiSquared", "likelihood ratio, χ²"), ("P", "p of all causes together"), ("LogLikelihood", "log likelihood")]);
            match f.kind {
                Kind::Odds => { let k = f.target.iter().sum::<f64>(); rows.push(rule("happened", s(format!("{} of {n}", k as usize)))); cx.note("The figures with × are odds ratios: 2 means that the odds double. Odds are not chances: odds of 1 to 1 are 50%, 2 to 1 are 67%") }
                Kind::Count => { let q = f.pearson / (n - p) as f64; rows.push(rule("Dispersion", Expr::real(q))); hide.push(("Dispersion", "scatter against that of pure counts, 1 is expected")); if q > 1.5 { cx.note(say!("The counts scatter {q} times as much as pure chance would have it. The ranges are then too narrow", q = figure(q))) } }
                _ => { rows.push(rule("events", s(format!("{} in {n} rows", f.event.iter().filter(|e| **e).count())))); cx.note("The figures with × are hazard ratios: 2 means that at each moment the event is twice as frequent among those who are left. The model supposes that this factor stays the same all the time; the curves of the groups should then not cross. Rows with the same time are taken by Efron's way; other programs may take Breslow's, which gives slightly other figures") }
            }
            cx.note("A dependence is no proof of a cause: something else can stand behind both");
        }
    }
    let aic = 2.0 * (p + usize::from(f.kind == Kind::Line)) as f64 - 2.0 * f.like;
    if sure { rows.push(rule("AIC", Expr::real(aic))); if f.kind == Kind::Line { cx.note("The AIC counts the scatter as one of the parameters. A program that does not gives a number smaller by 2, and the comparison of models stays the same") } }
    rows.push(rule("N", Expr::from(n as i64)));
    hide.push(("N", "rows used"));
    // What others can calculate with
    rows.push(rule("Estimate", Expr::list((0..f.d.p()).map(|k| rule(&f.d.terms[k].name, Expr::real(f.b[k]))).collect())));
    rows.push(rule("Covariance", Expr::list(f.cov.chunks(f.d.p()).map(|r| Expr::reals(r.to_vec())).collect())));
    rows.push(rule("Freedom", if f.freedom.is_finite() { Expr::real(f.freedom) } else { Expr::sym("Infinity") }));
    hide.extend([("Estimate", ""), ("Covariance", ""), ("Freedom", "")]);
    rows.push(rule("Names", Expr::list(hide.iter().map(|h| rule(h.0, s(h.1))).collect())));
    let few = match f.kind { Kind::Line => n, Kind::Count => f.target.iter().sum::<f64>() as usize, Kind::Odds => { let k = f.target.iter().sum::<f64>() as usize; k.min(n - k) } Kind::Hazard => f.event.iter().filter(|e| **e).count() };
    if few < 10 * (p - usize::from(f.d.constant)) { cx.note(say!("As a rule of thumb a model needs 10 {what} for each figure that it finds. Here there are {few} for {k}, so take the ranges with care", few, what = match f.kind { Kind::Line => "rows", Kind::Odds => "rows of the rarer outcome", _ => "events" }.to_string(), k = p - usize::from(f.d.constant))) }
    Ok(Out::Done(Expr::call("FittedModel", vec![Expr::call("Hold", vec![Expr::call(name, a.to_vec())]), Expr::list(rows)])))
}
pub fn percent(x: f64) -> String { let p = 100.0 * x; format!("{}%", if p > 0.0 && p < 1.0 || p > 99.0 && p < 100.0 { figure((p * 100.0).round() / 100.0) } else { figure(p.round()) }) }
/// The model again, from the call that it keeps.
pub fn open(cx: &mut Cx, m: &Expr) -> R<Fit> {
    let call = m.args().first().and_then(|h| h.args_of("Hold")).and_then(|h| h.first()).filter(|c| c.head_name().and_then(kind).is_some() && Table::of(&c.args()[0]).is_some() && c.args().len() > 2).cloned();
    match call { Some(c) => fit(cx, c.head_name().unwrap_or(""), c.args()), None => cx.refuse(No::Input, "This asks for a model of a table: LinearModelFit, LogitModelFit, PoissonModelFit or CoxModelFit") }
}
/// All figures as a table, for whoever wants to go on with them.
pub fn figures(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    let v: Vec<usize> = (0..f.d.p()).filter(|k| !f.idle(*k)).collect();
    let w = f.wide();
    let col = |n: &str, g: &dyn Fn(usize) -> f64| Column::floats(n, "", v.iter().map(|k| g(*k)).collect());
    let mut c = vec![Column::of(cx, "term", &Expr::list(v.iter().map(|k| s(&*f.d.terms[*k].name)).collect()))?];
    if f.times() { c.push(col(match f.kind { Kind::Odds => "odds ratio", Kind::Hazard => "hazard ratio", _ => "ratio" }, &|k| f.b[k].exp())); c.push(col("from", &|k| (f.b[k] - w * f.se(k)).exp())); c.push(col("to", &|k| (f.b[k] + w * f.se(k)).exp())) }
    c.push(col("estimate", &|k| f.b[k]));
    c.push(col("standard error", &|k| f.se(k)));
    if !f.times() { c.push(col("from", &|k| f.b[k] - w * f.se(k))); c.push(col("to", &|k| f.b[k] + w * f.se(k))) }
    c.push(col(if f.freedom.is_finite() { "t" } else { "z" }, &|k| if f.se(k) > 0.0 { f.b[k] / f.se(k) } else { f64::NAN }));
    c.push(col("p", &|k| if f.se(k) > 0.0 { f.tail(f.b[k] / f.se(k)) } else { f64::NAN }));
    if f.times() { cx.note("The estimates are natural logarithms of the ratios") }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
/// Each cause as a whole: how much worse the model is without it. A cause that also works together with another is judged
/// without that term, which is called type II.
pub fn variance(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    if f.kind == Kind::Line && f.scatter == 0.0 { return cx.refuse(No::Undefined, "Nothing is left over in this model, so there is nothing to compare a cause with") }
    let (mut names, mut sum, mut free, mut test, mut ps) = (vec![], vec![], vec![], vec![], vec![]);
    // How good a model with these columns is: what is left over, or twice the log likelihood with a minus; and its letters
    let worth = |cx: &mut Cx, of: &dyn Fn(usize) -> bool| -> R<(f64, f64)> {
        let (x, p) = f.d.without(of);
        Ok(match f.kind {
            Kind::Line => { let l = least(cx, &x, p, &f.target, None)?; (l.rest, (p - l.idle.len()) as f64) }
            Kind::Hazard => if p == 0 { (-2.0 * f.null, 0.0) } else { let h = cox(cx, &x, p, &f.target, &f.event)?; (-2.0 * h.like, (p - h.idle.len()) as f64) },
            k => { let w = newton(cx, if k == Kind::Odds { Family::Yes } else { Family::Count }, &x, p, &f.target, &f.offset)?; (-2.0 * w.like, (p - w.least.idle.len()) as f64) }
        })
    };
    for (of, c) in f.d.causes.iter().enumerate() {
        let over = |k: usize| k != usize::MAX && k != of && f.d.made[k].len() > f.d.made[of].len() && f.d.made[of].iter().all(|m| f.d.made[k].contains(m));
        let (with, p) = worth(cx, &|k| over(k))?;
        let (without, q) = worth(cx, &|k| k == of || over(k))?;
        let (d, df) = ((without - with).max(0.0), p - q);
        if df < 0.5 { continue }
        names.push(s(&**c)); sum.push(d); free.push(df);
        let (t, q) = if f.kind == Kind::Line { let t = d / df / (f.scatter * f.scatter); (t, tails::f(t, df, f.freedom)) } else { (d, tails::chi(d, df)) };
        test.push(t); ps.push(q);
    }
    if f.kind == Kind::Line { names.push(s("left over")); sum.push(f.rest); free.push(f.freedom); test.push(f64::NAN); ps.push(f64::NAN) }
    let line = f.kind == Kind::Line;
    let mut c = vec![Column::of(cx, "cause", &Expr::list(names))?];
    if line { c.push(Column::floats("sum of squares", "", sum)) }
    c.push(Column::floats("degrees of freedom", "", free));
    c.push(Column::floats(if line { "F" } else { "chi squared" }, "", test));
    c.push(Column::floats("p", "", ps));
    if f.d.causes.len() > 1 { cx.note("Each cause is judged with all others in the model, apart from terms that contain it (type II). Other programs may take them one after the other, which gives other sums if the groups are not equally large") }
    if line { cx.note("The test supposes that the rows are independent and scatter alike in all groups") }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
/// Do the causes overlap, and does one row alone move the model?
pub fn checks(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    if f.kind != Kind::Line { return cx.refuse(No::Unsupported, "These checks are there for linear models only") }
    if f.scatter == 0.0 { return cx.refuse(No::Undefined, "Nothing is left over in this model") }
    let (n, p) = (f.d.n(), f.d.p());
    let mut rows = vec![];
    let mut worst = (0.0, String::new());
    for k in f.terms() {
        let y: Vec<f64> = (0..n).map(|r| f.d.row(r)[k]).collect();
        let x: Vec<f64> = (0..n).flat_map(|r| (0..p).filter(|j| *j != k).map(move |j| (r, j))).map(|(r, j)| f.d.row(r)[j]).collect();
        let l = least(cx, &x, p - 1, &y, None)?;
        let m = y.iter().sum::<f64>() / n as f64;
        let v = y.iter().map(|y| (y - m).powi(2)).sum::<f64>() / l.rest;
        if v > worst.0 { worst = (v, f.d.terms[k].name.clone()) }
        rows.push(rule(&format!("overlap of {} (VIF)", f.d.terms[k].name), Expr::real(v)));
    }
    let own = (p - f.d.dropped.len()) as f64;
    let cook: Vec<f64> = (0..n).map(|k| { let (e, h) = (f.target[k] - f.fitted[k], f.leverage[k]); if h > 1.0 - 1e-10 { f64::INFINITY } else { e * e * h / (own * f.scatter.powi(2) * (1.0 - h).powi(2)) } }).collect();
    let top = (0..n).max_by(|a, b| cook[*a].total_cmp(&cook[*b])).unwrap_or(0);
    let mut says = vec![];
    if worst.0 > 5.0 { says.push(format!("{} is mostly settled by the other causes (VIF {}), so its own figure is uncertain", worst.1, figure(worst.0))) } else { says.push("The causes overlap little".into()) }
    if cook[top] > 1.0 { says.push(format!("row {} alone moves the model a lot: look whether it is right", f.d.rows[top] + 1)) } else { says.push("no row alone moves the model much".into()) }
    let mut all = vec![rule("Says", s(says.join("; ")))];
    all.append(&mut rows);
    all.push(rule("row with the largest influence", Expr::from(f.d.rows[top] as i64 + 1)));
    all.push(rule("its Cook distance", if cook[top].is_finite() { Expr::real(cook[top]) } else { s("the row is alone in its group") }));
    cx.note("As rules of thumb, an overlap above 5 to 10 and a distance above 1 deserve a look");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call("ModelChecks", a.to_vec())]), Expr::list(all)])))
}
pub fn is_inputs(e: &Expr) -> bool { e.is_list() && !e.args().is_empty() && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str().is_some())) }
/// `{"size" -> 80, "city" -> "Rome"}`
pub fn predict(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    if f.kind == Kind::Hazard { return cx.refuse(No::Unsupported, "A Cox model compares rates and gives no time by itself. The curves of the groups show times: SurvivalModelFit") }
    let mut given: Vec<(String, Expr)> = a[1].args().iter().filter_map(|r| r.args_of("Rule")).map(|r| (r[0].as_str().unwrap_or("").to_string(), r[1].clone())).collect();
    let mut values = vec![];
    let mut taken = vec![];
    for (j, c) in f.d.columns.iter().enumerate() {
        let Some(k) = given.iter().position(|g| g.0 == c.name()) else { return cx.refuse(No::Input, say!("A value for {n} is missing. The model has {all}", n = c.name().to_string(), all = listed(&f.d.columns.iter().map(|c| c.name().to_string()).collect::<Vec<_>>()))) };
        let v = given.remove(k).1;
        match c {
            Cause::Number(n, u) => {
                let v = if v.args_of("Quantity").is_some() && !u.is_empty() { cx.value(&Expr::call("QuantityMagnitude", vec![Expr::call("ConvertTo", vec![v, s(&**u)])]))? } else { v };
                let Some(x) = num(&v) else { return cx.refuse(No::Input, say!("{n} needs a number, and {v} is none", n, v)) };
                // Outside of what the table holds
                let at = f.terms().find(|k| f.d.made[f.d.terms[*k].of] == [j]);
                if let Some(at) = at { let (lo, hi) = (0..f.d.n()).map(|r| f.d.row(r)[at]).fold((f64::MAX, f64::MIN), |m, x| (m.0.min(x), m.1.max(x))); if x < lo || x > hi { cx.note(say!("{n} = {x} lies outside of the rows, which reach from {lo} to {hi}. The model is a guess there", n, x = figure(x), lo = figure(lo), hi = figure(hi))) } }
                taken.push(format!("{n} {}{}", figure(x), if u.is_empty() { String::new() } else { format!(" {u}") }));
                values.push(vec![x]);
            }
            Cause::Groups(n, g) => {
                let w = group(&v);
                let Some(k) = g.iter().position(|x| quod_area::fold(x) == quod_area::fold(&w)) else { return cx.refuse(No::Input, say!("{n} has no group {w}. It has {all}", n, w, all = listed(g))) };
                taken.push(format!("{n} {}", g[k]));
                values.push((1..g.len()).map(|i| f64::from(u8::from(i == k))).collect());
            }
        }
    }
    if let Some(g) = given.first() { return cx.refuse(No::Input, say!("The model has no cause {g}", g = g.0.clone())) }
    let x = f.d.line(&values);
    let p = x.len();
    let eta: f64 = x.iter().zip(&f.b).map(|(x, b)| x * b).sum();
    let e = (0..p).map(|i| (0..p).map(|j| x[i] * f.cov[i * p + j] * x[j]).sum::<f64>()).sum::<f64>().max(0.0).sqrt();
    let w = f.wide();
    let back = |t: f64| match f.kind { Kind::Odds => 1.0 / (1.0 + (-t).exp()), Kind::Count => t.exp(), _ => t };
    let show = |t: f64| match f.kind { Kind::Odds => percent(t), _ if f.unit.is_empty() => figure(t), _ => format!("{} {}", figure(t), f.unit) };
    let at = listed(&taken);
    let mut rows = vec![rule("Says", s(match f.kind { Kind::Odds => format!("The chance of {} is about {} for {at}", f.what, show(back(eta))), Kind::Count => format!("About {} {} for {at}", figure(back(eta)), f.what), _ => format!("{} is about {} for {at}", f.y, show(back(eta))) })), rule("value", Expr::real(back(eta))), rule("95% range of the mean", s(format!("{} to {}", show(back(eta - w * e)), show(back(eta + w * e)))))];
    if f.kind == Kind::Line { let r = w * (e * e + f.scatter * f.scatter).sqrt(); rows.push(rule("95% range of a single new one", s(format!("{} to {}", show(eta - r), show(eta + r))))); cx.note("The mean of many such rows lies in the first range, a single new one in the second") }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call("ModelPredict", a.to_vec())]), Expr::list(rows)])))
}
/// The effects one below the other with their ranges. Causes of different units are made alike by one typical step each.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    let v: Vec<usize> = f.terms().take(30).collect();
    let n = f.d.n();
    let w = f.wide();
    let step = |k: usize| if f.d.terms[k].against.is_some() { 1.0 } else { let m = (0..n).map(|r| f.d.row(r)[k]).sum::<f64>() / n as f64; ((0..n).map(|r| (f.d.row(r)[k] - m).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt() };
    let rows: Vec<(String, [f64; 3])> = v.iter().map(|k| { let (b, e, d) = (f.b[*k], w * f.se(*k), step(*k)); (match &f.d.terms[*k].against { Some(r) => format!("{}, against {r}", f.d.terms[*k].name), None => format!("{}, {} more", f.d.terms[*k].name, figure((d * 100.0).round() / 100.0)) }, [(b - e) * d, b * d, (b + e) * d]) }).collect();
    let (lo, hi) = rows.iter().flat_map(|r| r.1).fold((0f64, 0f64), |m, x| (m.0.min(x), m.1.max(x)));
    let pad = (hi - lo).max(1e-300) * 0.08;
    let m = rows.len() as f64;
    let mut d = Picture::new([lo - pad, hi + pad], [-m - 0.4, 0.5]).option("stretch", Expr::bool(true)).line([[0.0, -m], [0.0, 0.3]], "dim", 1.0);
    let g = |x: f64| if f.times() { format!("× {}", figure((x.exp() * 100.0).round() / 100.0)) } else { figure(x) };
    for (k, (t, [a, b, c])) in rows.iter().enumerate() {
        let y = -(k as f64) - 0.55;
        d = d.line([[*a, y], [*c, y]], "series1", 3.0).disc([*b, y], (hi - lo + 2.0 * pad) / 160.0, "series1").text([*b, y + 0.28], format!("{t}: {}", g(*b)), "ink", 0);
    }
    let all = rows.iter().map(|r| format!("{}: {}, from {} to {}", r.0, g(r.1[1]), g(r.1[0]), g(r.1[2]))).collect::<Vec<_>>().join("; ");
    cx.note("Numbers are shown for one typical step, their standard deviation, so that the causes can be compared. A range that touches the middle line is not clear");
    Ok(Out::Done(d.say(say!("The effect of each cause with its 95% range, and a line where there is none. {all}", all)).done()))
}
/// What is left over against what the model says: a bow or a funnel shows that the model is too simple.
pub fn rests(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    if f.kind != Kind::Line { return cx.refuse(No::Unsupported, "What is left over is drawn for linear models only") }
    let e: Vec<f64> = f.target.iter().zip(&f.fitted).map(|(y, m)| y - m).collect();
    let ends = |v: &[f64]| { let m = v.iter().fold((f64::MAX, f64::MIN), |m, x| (m.0.min(*x), m.1.max(*x))); let w = (m.1 - m.0).max(1e-12) * 0.06; [m.0 - w, m.1 + w] };
    let (x, y) = (ends(&f.fitted), ends(&e));
    let r = (x[1] - x[0]) / 160.0;
    let mut d = Picture::new(x, y).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true)).line([[x[0], 0.0], [x[1], 0.0]], "dim", 1.0);
    for (m, e) in f.fitted.iter().zip(&e).take(3000) { d = d.disc([*m, *e], r, "series1") }
    Ok(Out::Done(d.say(say!("What is left over of {y} in each of {n} rows, upwards, against what the model says, to the right. The points should lie about the line without a shape", y = f.y.clone(), n = e.len())).done()))
}
/// The numbers that a model really works with: one column for each letter.
pub fn matrix(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let none = Expr::list(vec![]);
    let d = design(cx, &t, &[], &names(&a[1]), a.get(2).unwrap_or(&none), true)?;
    let p = d.p();
    let c = (0..p).map(|j| Column::floats(&d.terms[j].name, "", (0..d.n()).map(|r| d.row(r)[j]).collect())).collect();
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
/// Several choices of causes for one outcome, side by side, on the rows that all of them can use.
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let y = text(a.get(1));
    let sets: Vec<Vec<String>> = a[2].args().iter().map(names).collect();
    if sets.len() < 2 || sets.iter().any(Vec::is_empty) { return cx.refuse(No::Input, "Give two lists of causes or more, as in {{\"size\"}, {\"size\", \"city\"}}") }
    let mut need: Vec<String> = sets.iter().flatten().flat_map(|n| if t.column(n).is_some() { vec![n.clone()] } else { n.split(['*', ':']).map(|p| p.trim().to_string()).collect() }).collect();
    need.push(y.clone());
    let rows = whole(cx, &t, &need.iter().map(|n| &n[..]).collect::<Vec<_>>())?;
    let part = Table::new(t.columns.iter().filter(|c| need.contains(&c.name)).map(|c| { let l = Expr::list(rows.iter().filter_map(|k| c.at(*k)).collect()); Column::of(cx, &c.name, &l) }).collect::<R<Vec<_>>>()?).expr(cx)?;
    let odds = t.need(cx, &y)?.kind != "number";
    let mut v = vec![];
    for x in &sets { let call = [part.clone(), s(&*y), Expr::list(x.iter().map(|x| s(&**x)).collect()), Expr::list(vec![])]; v.push(fit(cx, if odds { "LogitModelFit" } else { "LinearModelFit" }, &call)?) }
    let size = |f: &Fit| (f.d.p() - f.d.dropped.len() + usize::from(!odds)) as f64;
    let aic: Vec<f64> = v.iter().map(|f| 2.0 * size(f) - 2.0 * f.like).collect();
    if aic.iter().any(|x| !x.is_finite()) { return cx.refuse(No::Undefined, "One of these models leaves nothing over, so they cannot be compared this way") }
    let least = aic.iter().copied().fold(f64::MAX, f64::min);
    let mut c = vec![Column::of(cx, "causes", &Expr::list(sets.iter().map(|x| s(listed(x))).collect()))?];
    if !odds { c.push(Column::floats("share explained", "", v.iter().map(|f| 1.0 - f.rest / f.null).collect())); c.push(Column::floats("corrected", "", v.iter().map(|f| 1.0 - (f.rest / f.freedom) / (f.null / (f.d.n() - 1) as f64)).collect())) }
    c.push(Column::floats("AIC", "", aic.clone()));
    c.push(Column::floats("above the best", "", aic.iter().map(|x| x - least).collect()));
    c.push(Column::floats("BIC", "", v.iter().map(|f| size(f) * (f.d.n() as f64).ln() - 2.0 * f.like).collect()));
    cx.note("A smaller AIC is better: it counts each further cause against the model. A difference below 2 decides nothing");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
pub fn call_of(m: &Expr) -> Option<&Expr> { m.args().first()?.args_of("Hold")?.first() }
