//! One form for what every test says: a sentence, the figures, and what p does not mean.
use crate::read::*;
use quod_area::forms::{chance, figure};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

pub struct Result {
    name: &'static str,
    rows: Vec<Expr>,
    names: Vec<Expr>,
}
pub fn real(x: f64) -> Expr {
    if x.fract() == 0.0 && x.abs() < 1e15 { Expr::from(x as i64) } else { Expr::real(x) }
}
/// "p = 0.0424", or only a bound where p is almost nothing.
pub fn p_text(p: f64) -> String {
    let t = chance(p);
    t.strip_prefix("less than ").map_or(format!("p = {t}"), |t| format!("p < {t}"))
}
/// The level, from the last argument.
pub fn alpha(e: &Expr) -> f64 {
    num(e).unwrap_or(0.05)
}
pub fn side_of(e: &Expr) -> &str {
    e.as_str().unwrap_or("two-sided")
}
impl Result {
    pub fn new(name: &'static str, test: &str) -> Result {
        Result { name, rows: vec![rule("Test", s(test))], names: vec![] }
    }
    pub fn row(mut self, key: &str, v: Expr) -> Result {
        // A machine number has lost what is smaller than it can be: p is never 0
        let v = if matches!(key, "P" | "P1" | "P2") && v.as_i64() == Some(0) { s("less than 10^-15") } else { v };
        self.rows.push(rule(key, v));
        self
    }
    pub fn fig(self, key: &str, x: f64) -> Result {
        self.row(key, real(x))
    }
    /// A figure of the common form, with the name that it has in this test.
    pub fn called(mut self, key: &str, name: &str, v: Expr) -> Result {
        self.names.push(rule(key, s(name)));
        self.row(key, v)
    }
    /// The curve on which p is an area: `{"t", 28}`.
    pub fn curve(mut self, name: &str, df: &[f64]) -> Result {
        self.names.push(rule("Curve", Expr::list([s(name)].into_iter().chain(df.iter().map(|d| real(*d))).collect())));
        self
    }
    pub fn interval(self, of: &str, level: f64, lo: f64, hi: f64) -> Result {
        self.called("Interval", &format!("{} interval of {of}", percent(1.0 - level)), Expr::list(vec![real(lo), real(hi)]))
    }
    /// The p that was asked for, from what lies above and below what was seen; the other one stands beside it.
    pub fn sided(self, cx: &mut Cx, side: &str, up: f64, low: f64, two: f64) -> (Result, f64) {
        let one = up.min(low);
        let (r, p) = match side {
            "greater" => (self.called("P", "p, one-sided (greater)", real(up)), up),
            "less" => (self.called("P", "p, one-sided (less)", real(low)), low),
            "one-sided" => {
                cx.note("One-sided in the direction that the data show. That is fair only if the direction was settled before anybody saw them");
                (self.called("P", "p, one-sided", real(one)), one)
            }
            _ => return (self.called("P", "p, two-sided", real(two)).called("P1", "p, one-sided, in the direction seen", real(one)), two),
        };
        (r.called("P2", "p, two-sided", real(two)), p)
    }
    /// `null`: what p supposes. `yes` and `no`: what is said if p is below the level, and if not.
    pub fn done(mut self, cx: &mut Cx, a: &[Expr], p: f64, level: f64, null: &str, yes: String, no: String) -> R {
        let l = percent(level);
        let small = p < level;
        self.rows.push(rule("Says", s(format!("{} ({}, {}significant at the {l} level)", if small { yes } else { no }, p_text(p), if small { "" } else { "not " }))));
        cx.note(say!("p is how often chance alone gives data at least this far off if {null}. It is not the chance that this is so", null = null.to_string()));
        if !small { cx.note("Not significant is no proof that there is nothing: with few values even a real difference often stays hidden"); }
        self.end(cx, a)
    }
    pub fn says(mut self, text: String) -> Result {
        self.rows.push(rule("Says", s(text)));
        self
    }
    pub fn end(mut self, cx: &mut Cx, a: &[Expr]) -> R {
        cx.rests_on(quod_area::Basis::Machine);
        self.rows.push(rule("Names", Expr::list(self.names)));
        Ok(Out::Done(Expr::call("TestResult", vec![Expr::call("Hold", vec![Expr::call(self.name, a.to_vec())]), Expr::list(self.rows)])))
    }
}
/// `TestValue[r, "P"]`
pub fn value(cx: &mut Cx, a: &[Expr]) -> R {
    let [_, r] = a[0].args() else { return Ok(Out::Same) };
    let k = match a[1].as_str().unwrap_or("") { "TestStatistic" => "Statistic", "PValue" => "P", k => k };
    let have = || r.args().iter().filter_map(|r| r.args().first()?.as_str()).filter(|k| *k != "Names").collect::<Vec<_>>().join(", ");
    match quod_area::forms::said(r, k).filter(|_| k != "Names") {
        Some(v) => { if v.any(&mut |t| t.as_real().is_some()) { cx.rests_on(quod_area::Basis::Machine); } Ok(Out::Done(v.clone())) }
        None => cx.refuse(No::Input, say!("This result has no figure \"{k}\". It has {all}", k, all = have())),
    }
}
pub fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}
/// The sum of the squares of the distances from the mean.
pub fn squares(v: &[f64]) -> f64 {
    let m = mean(v);
    v.iter().map(|x| (x - m) * (x - m)).sum()
}
pub fn variance(v: &[f64]) -> f64 {
    squares(v) / (v.len() as f64 - 1.0)
}
pub fn median(v: &[f64]) -> f64 {
    let mut w = v.to_vec();
    w.sort_by(f64::total_cmp);
    0.5 * (w[(w.len() - 1) / 2] + w[w.len() / 2])
}
/// The places in order, equal values sharing theirs, all doubled so that they stay whole.
pub fn ranks(v: &[f64]) -> Vec<i64> {
    let mut w: Vec<f64> = v.to_vec();
    w.sort_by(f64::total_cmp);
    v.iter().map(|x| (w.partition_point(|y| y < x) + w.partition_point(|y| y <= x) + 1) as i64).collect()
}
/// Sum of t^3 - t over the groups of equal values.
pub fn ties(v: &[f64]) -> f64 {
    let mut w = v.to_vec();
    w.sort_by(f64::total_cmp);
    w.chunk_by(|a, b| a == b).map(|c| (c.len() as f64).powi(3) - c.len() as f64).sum()
}
pub fn list(v: impl IntoIterator<Item = f64>) -> Expr {
    Expr::list(v.into_iter().map(real).collect())
}
pub fn joined(v: impl IntoIterator<Item = f64>) -> String {
    let t: Vec<String> = v.into_iter().map(figure).collect();
    match t.split_last() { Some((l, r)) if !r.is_empty() => format!("{} and {l}", r.join(", ")), Some((l, _)) => l.clone(), None => String::new() }
}
/// The groups of a call, with at least so many values in each.
pub fn groups_of(cx: &mut Cx, e: &Expr, least: usize) -> R<Vec<Group>> {
    let g = open(e);
    if let Some(x) = g.iter().find(|g| g.v.len() < least) { return cx.refuse(No::Input, say!("{name} needs at least {least} values here", name = x.name.clone(), least)); }
    cx.spend(200 * g.iter().map(|g| g.v.len() as u64).sum::<u64>())?;
    Ok(g)
}
