//! Is there a trend, what does the season do, how do the values follow each other, and what simple rules say about the next
//! ones. Every range of a forecast supposes that things go on as before, and says so.
use crate::{draw::*, read::*};
use quod_area::forms::{chance, figure};
use quod_area::tables::{Column, Table};
use quod_area::{say, tails, Basis, Cx, No, Out, R};
use quod_expr::Expr;

pub fn result(form: &str, name: &str, a: &[Expr], rows: Vec<Expr>) -> R {
    Ok(Out::Done(Expr::call(form, vec![Expr::call("Hold", vec![Expr::call(name, a.to_vec())]), Expr::list(rows)])))
}
fn mean(v: impl ExactSizeIterator<Item = f64>) -> f64 {
    let n = v.len() as f64;
    v.sum::<f64>() / n
}

// ---------- trend ----------
struct Line {
    slope: f64,
    middle: [f64; 2],
    /// Sum of the squares of the times, less their mean.
    wide: f64,
    /// What the values scatter around the line.
    rest: f64,
    n: f64,
}
impl Line {
    fn of(q: &[[f64; 2]]) -> Line {
        let (mx, my) = (mean(q.iter().map(|q| q[0])), mean(q.iter().map(|q| q[1])));
        let wide: f64 = q.iter().map(|q| (q[0] - mx).powi(2)).sum();
        let slope = q.iter().map(|q| (q[0] - mx) * (q[1] - my)).sum::<f64>() / wide;
        let left: f64 = q.iter().map(|q| (q[1] - my - slope * (q[0] - mx)).powi(2)).sum();
        let n = q.len() as f64;
        Line { slope, middle: [mx, my], wide, rest: if n > 2.0 { (left / (n - 2.0)).sqrt() } else { f64::NAN }, n }
    }
    fn at(&self, x: f64) -> f64 {
        self.middle[1] + self.slope * (x - self.middle[0])
    }
}
/// The chance of a sum of signs as far from 0 as this, if every order of n different values is equally likely.
fn orders(n: usize, s: i64) -> f64 {
    // Of n values, k pairs stand the wrong way round in so many of the n! orders
    let mut c = vec![1.0];
    for m in 2..=n {
        let mut next = vec![0.0; c.len() + m - 1];
        for (k, x) in c.iter().enumerate() { for j in 0..m { next[k + j] += x / m as f64; } }
        c = next;
    }
    let all = (n * (n - 1) / 2) as i64;
    c.iter().enumerate().filter(|(k, _)| (all - 2 * *k as i64).abs() >= s.abs()).map(|x| x.1).sum::<f64>().min(1.0)
}
/// The test of Mann and Kendall, with the slope of P. Sen (1968).
pub fn trend(cx: &mut Cx, a: &[Expr]) -> R {
    let d = open(cx, &a[0], 4)?;
    let q = d.there();
    let n = q.len();
    if n > 3000 { return cx.refuse(No::Unsupported, "This compares every value with every other and takes up to 3,000 of them") }
    cx.spend((n * n * 40) as u64)?;
    let (mut sum, mut slopes) = (0i64, vec![]);
    for j in 1..n {
        for i in 0..j {
            sum += (q[j][1] > q[i][1]) as i64 - (q[j][1] < q[i][1]) as i64;
            slopes.push((q[j][1] - q[i][1]) / (q[j][0] - q[i][0]));
        }
    }
    slopes.sort_by(f64::total_cmp);
    let sen = 0.5 * (slopes[(slopes.len() - 1) / 2] + slopes[slopes.len() / 2]);
    let mut v: Vec<f64> = q.iter().map(|q| q[1]).collect();
    v.sort_by(f64::total_cmp);
    if v[0] == v[n - 1] { return cx.refuse(No::Undefined, "All values are equal, so there is no trend to look for") }
    let ties: Vec<f64> = v.chunk_by(|a, b| a == b).map(|c| c.len() as f64).filter(|c| *c > 1.0).collect();
    let part = |t: f64| t * (t - 1.0) * (2.0 * t + 5.0);
    let counted = ties.is_empty() && n <= 40;
    let p = if counted { orders(n, sum) } else {
        let var = (part(n as f64) - ties.iter().map(|t| part(*t)).sum::<f64>()) / 18.0;
        (2.0 * tails::normal((sum.abs() as f64 - 1.0).max(0.0) / var.sqrt())).min(1.0)
    };
    let l = Line::of(&q);
    let part = tails::t_place(0.025, l.n - 2.0) * l.rest / l.wide.sqrt();
    let per = d.a_step();
    let clear = p < 0.05;
    // The two slopes can have different signs if nothing much happens
    let way = if l.slope > 0.0 { "rise" } else { "fall" };
    let much = d.show(l.slope.abs());
    let p_said = chance(p);
    let p_said = p_said.strip_prefix("less than ").map_or(format!("p = {p_said}"), |t| format!("p < {t}"));
    let says = if clear { format!("The values {way} by about {much} per {per}, more than chance easily explains ({p_said})") } else { format!("No clear trend: a line through the values {way}s by {much} per {per}, but values without any trend often look like that ({p_said})") };
    mind(cx, &d);
    cx.supposes("independent", vec![])?;
    cx.note("p is how often values without a trend, in an order made by chance alone, would go up or down at least this consistently. Values that depend on the one before, or a season, make it too small");
    if d.dated { cx.note("The slope is for each day") }
    cx.rests_on(Basis::Machine);
    let sign = |x: f64| d.with_unit(x);
    result("TestResult", "TrendTest", a, vec![
        rule("Test", s("test of Mann and Kendall for a trend")), rule("Says", s(says)), rule("Estimate", sign(l.slope)), rule("Interval", Expr::list(vec![real(l.slope - part), real(l.slope + part)])), rule("Sen", sign(sen)), rule("Statistic", Expr::from(sum)), rule("P", real(p)), rule("N", Expr::from(n as i64)),
        rule("Names", Expr::list(vec![rule("Estimate", s(format!("slope of the line, per {per}"))), rule("Interval", s("95% interval of this slope")), rule("Sen", s(format!("middle of the slopes between all pairs, per {per}"))), rule("Statistic", s("pairs that rise less pairs that fall")), rule("P", s(if counted { "p, by counting all orders" } else { "p, from the bell curve" }))])),
    ])
}
pub fn trend_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let d = open(cx, &a[0], 3)?;
    let l = Line::of(&d.there());
    let x = [d.t[0], d.t[d.t.len() - 1]];
    let f = Frame::new(x, d.v.iter().copied().chain(x.map(|x| l.at(x))), &|t| d.time_text(t)).line(&track(&d, &d.v), "dim", 1.0).dots(&track(&d, &d.v), "dim").line(&x.map(|x| [x, l.at(x)]), "series1", 2.5).name(0, "line through the values", "series1");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(f.p.say(say!("The values and the straight line that fits them best. It changes by {slope} per {per}", slope = d.show(l.slope), per = d.a_step())).done()))
}

// ---------- season ----------
struct Parts {
    trend: Vec<f64>,
    /// One for each place in the round, that of the first value first.
    season: Vec<f64>,
    rest: Vec<f64>,
}
/// The classical way: an average over a whole round, what is left by the place in it, and the rest.
fn split(cx: &mut Cx, d: &Data, p: usize, times: bool) -> R<Parts> {
    even(cx, d)?;
    let (n, v) = (d.v.len(), &d.v);
    if n < 2 * p { return cx.refuse(No::Input, say!("A season of {p} steps shows only in two whole rounds or more, that is {need} values, and there are {n}", p, need = 2 * p, n)) }
    if times && v.iter().any(|v| *v <= 0.0) { return cx.refuse(No::Input, "Seasons that multiply need values above 0. Use \"adding\" here") }
    cx.spend((n * p * 2) as u64)?;
    let h = p / 2;
    let trend: Vec<f64> = (0..n).map(|k| {
        if k < h || k + h >= n { return f64::NAN }
        if p % 2 == 1 { v[k - h..=k + h].iter().sum::<f64>() / p as f64 } else { (0.5 * (v[k - h] + v[k + h]) + v[k - h + 1..k + h].iter().sum::<f64>()) / p as f64 }
    }).collect();
    let off = |k: usize| if times { v[k] / trend[k] } else { v[k] - trend[k] };
    let mut season: Vec<f64> = (0..p).map(|j| { let l: Vec<f64> = (j..n).step_by(p).map(off).filter(|x| !x.is_nan()).collect(); mean(l.iter().copied()) }).collect();
    let m = mean(season.iter().copied());
    season.iter_mut().for_each(|x| if times { *x /= m } else { *x -= m });
    let rest = (0..n).map(|k| if times { off(k) / season[k % p] } else { off(k) - season[k % p] }).collect();
    Ok(Parts { trend, season, rest })
}
fn seasonal(cx: &mut Cx, a: &[Expr]) -> R<(Data, Parts, usize, bool)> {
    let d = open(cx, &a[0], 4)?;
    let p = a[1].as_i64().and_then(|p| usize::try_from(p).ok()).unwrap_or(4);
    let times = a[2].as_str() == Some("multiplying");
    let q = split(cx, &d, p, times)?;
    cx.rests_on(Basis::Machine);
    Ok((d, q, p, times))
}
pub fn season_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, q, p, times) = seasonal(cx, a)?;
    let best = |f: fn(f64, f64) -> bool| (0..p).fold(0, |b, k| if f(q.season[k], q.season[b]) { k } else { b });
    let (hi, lo) = (best(|a, b| a > b), best(|a, b| a < b));
    let show = |k: usize| if times { format!("{} times the usual", figure(q.season[k])) } else { format!("{} {} the usual", d.show(q.season[k].abs()), if q.season[k] < 0.0 { "below" } else { "above" }) };
    // How much of what the trend leaves is season
    let both: Vec<[f64; 2]> = (0..d.v.len()).filter(|k| !q.rest[*k].is_nan()).map(|k| { let r = q.rest[k]; if times { [r.ln(), (r * q.season[k % p]).ln()] } else { [r, r + q.season[k % p]] } }).collect();
    let var = |j: usize| { let m = mean(both.iter().map(|b| b[j])); both.iter().map(|b| (b[j] - m).powi(2)).sum::<f64>() };
    let strong = if var(1) > 0.0 { (1.0 - var(0) / var(1)).max(0.0) } else { 0.0 };
    cx.note(say!("Place 1 is that of the first value. The trend is the average over a whole round of {p} steps; the season is what is left on average at each place", p));
    if d.v.len() < 3 * p { cx.note("With only two rounds the season and chance can hardly be told apart") }
    let says = if q.season[hi] == q.season[lo] { "There is no season of this length in the values".into() } else { format!("In a round of {p}, place {} is the highest, {}, and place {} the lowest, {}", hi + 1, show(hi), lo + 1, show(lo)) };
    result("Findings", "SeasonalPattern", a, vec![rule("Says", s(says)), rule("Season", Expr::list(q.season.iter().map(|x| real(*x)).collect())), rule("Strength", real(strong)), rule("Rounds", real(d.v.len() as f64 / p as f64)),
        rule("Names", Expr::list(vec![rule("Season", s(if times { "times the usual, by place" } else { "above the usual, by place" })), rule("Strength", s("strength of the season, from 0 to 1")), rule("Rounds", s("whole rounds seen"))]))])
}
pub fn season_table(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, q, p, times) = seasonal(cx, a)?;
    let n = d.v.len();
    let time = Column::of(cx, "time", &d.times(d.t.iter().copied()))?;
    let season: Vec<f64> = (0..n).map(|k| q.season[k % p]).collect();
    let free = (0..n).map(|k| if times { d.v[k] / season[k] } else { d.v[k] - season[k] }).collect();
    let u = if times { "" } else { &*d.unit };
    let c = vec![time, Column::floats("value", &d.unit, d.v.clone()), Column::floats("trend", &d.unit, q.trend), Column::floats("season", u, season), Column::floats("rest", u, q.rest), Column::floats("without the season", &d.unit, free)];
    cx.note(if times { "The value is trend times season times rest. At both ends there is no trend, because the average would reach out of the series" } else { "The value is trend plus season plus rest. At both ends there is no trend, because the average would reach out of the series" });
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
pub fn season_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, q, p, times) = seasonal(cx, a)?;
    let free: Vec<f64> = (0..d.v.len()).map(|k| if times { d.v[k] / q.season[k % p] } else { d.v[k] - q.season[k % p] }).collect();
    let f = Frame::new([d.t[0], d.t[d.t.len() - 1]], d.v.iter().chain(&free).copied(), &|t| d.time_text(t)).line(&track(&d, &d.v), "dim", 1.0).dots(&track(&d, &d.v), "dim").line(&track(&d, &free), "series2", 1.5).line(&track(&d, &q.trend), "series1", 2.5).name(0, "trend", "series1").name(1, "without the season", "series2");
    Ok(Out::Done(f.p.say(say!("The values in grey, the same without a season of {p} steps, and the trend as a thick line", p)).done()))
}

// ---------- how values follow each other ----------
/// Pairs with a gap are left out of the sum.
fn like(d: &Data, k: usize) -> f64 {
    let m = mean(d.there().iter().map(|q| q[1]));
    let all: f64 = d.v.iter().filter(|v| !v.is_nan()).map(|v| (v - m).powi(2)).sum();
    (k..d.v.len()).map(|j| (d.v[j] - m) * (d.v[j - k] - m)).filter(|x| !x.is_nan()).sum::<f64>() / all
}
fn stepped(cx: &mut Cx, e: &Expr) -> R<Data> {
    let d = open(cx, e, 3)?;
    if d.step.is_none() { return cx.refuse(No::Input, "A shift by steps needs times that are evenly spaced, and these are not. Give a value or a gap for every step") }
    let q = d.there();
    if q.iter().all(|x| x[1] == q[0][1]) { return cx.refuse(No::Undefined, "All values are equal, so there is nothing to compare") }
    Ok(d)
}
pub fn auto(cx: &mut Cx, a: &[Expr]) -> R {
    let d = stepped(cx, &a[0])?;
    let Some(k) = a[1].as_i64().and_then(|k| usize::try_from(k).ok()).filter(|k| *k < d.v.len()) else { return cx.refuse(No::Input, say!("The shift is a whole number from 0 on and below {n}", n = d.v.len())) };
    mind(cx, &d);
    if d.gaps() > 0 { cx.note("Pairs with a gap in them are left out of the sum of products, which makes the figure a little too small") }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(real(like(&d, k))))
}
pub fn auto_table(cx: &mut Cx, a: &[Expr]) -> R {
    let d = stepped(cx, &a[0])?;
    let n = d.v.len();
    let most = match a[1].as_i64() { Some(0) => (n / 4).clamp(1, 24).max(3.min(n - 1)), Some(k) if k > 0 && (k as u64) < n as u64 => k as usize, _ => return cx.refuse(No::Input, say!("The largest shift is a whole number from 1 on and below {n}", n)) };
    cx.spend((n * most * 6) as u64)?;
    mind(cx, &d);
    let r: Vec<f64> = (1..=most).map(|k| like(&d, k)).collect();
    let edge = 1.96 / ((n - d.gaps()) as f64).sqrt();
    cx.note(say!("Values without any connection stay between -{edge} and {edge} at 95 of 100 shifts, so one or two beyond that among many mean nothing", edge = figure(edge)));
    cx.rests_on(Basis::Machine);
    let far = r.iter().map(|r| Expr::bool(r.abs() > edge)).collect();
    let c = vec![Column::of(cx, "steps later", &Expr::ints((1..=most as i64).collect()))?, Column::floats("autocorrelation", "", r), Column::of(cx, "beyond chance", &Expr::list(far))?];
    Ok(Out::Done(Table::new(c).expr(cx)?))
}

// ---------- forecasts ----------
/// Simple smoothing: the errors of each step, and where it stands at the end.
fn smooth(v: &[f64], a: f64) -> (Vec<f64>, f64) {
    let mut l = v[0];
    (v[1..].iter().map(|x| { let e = x - l; l += a * e; e }).collect(), l)
}
/// With a trend (C. Holt). It begins with the first value and the average of the first three steps.
fn double(v: &[f64], a: f64, g: f64) -> (Vec<f64>, f64, f64) {
    let k = 3.min(v.len() - 1);
    let (mut l, mut b) = (v[0], (v[k] - v[0]) / k as f64);
    let e = v[1..].iter().map(|x| { let e = x - l - b; let next = a * x + (1.0 - a) * (l + b); b = g * (next - l) + (1.0 - g) * b; l = next; e }).collect();
    (e, l, b)
}
fn squares(e: &[f64]) -> f64 {
    e.iter().map(|e| e * e).sum()
}
/// The place between 0 and 1 in every direction where `f` is smallest: a coarse grid, then ever finer around the best.
fn least(f: &dyn Fn([f64; 2]) -> f64, two: bool) -> [f64; 2] {
    let (mut at, mut wide) = ([0.5, if two { 0.5 } else { 0.0 }], 0.5);
    let mut best = f(at);
    for _ in 0..16 {
        let from = at;
        for i in -10..=10 {
            for j in if two { -10..=10 } else { 0..=0 } {
                let x = [from[0] + wide * i as f64 / 10.0, from[1] + wide * j as f64 / 10.0].map(|x| x.clamp(0.0, 1.0));
                let y = f(x);
                if y < best { best = y; at = x; }
            }
        }
        wide *= 0.4;
    }
    at
}
struct Ahead {
    /// What is expected at each step, and how far off it may be, in standard deviations of one normal step.
    at: Vec<f64>,
    wide: Vec<f64>,
    /// Degrees of freedom. The scatter is a guess from few values, so its places are those of Student and not of the bell curve.
    free: f64,
    about: String,
}
const NEED: [(&str, usize); 7] = [("line", 3), ("last value", 3), ("mean", 2), ("drift", 4), ("smoothing", 4), ("smoothing with trend", 5), ("last season", 3)];
/// `v` has no gaps unless the rule is the line or the mean, which go by the times.
fn ahead(q: &[[f64; 2]], step: f64, h: usize, how: &str, round: usize) -> Ahead {
    let v: Vec<f64> = q.iter().map(|q| q[1]).collect();
    let n = v.len();
    let (nf, last) = (n as f64, v[n - 1]);
    let k = 1..=h;
    match how {
        "mean" => {
            let m = mean(v.iter().copied());
            let d = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (nf - 1.0)).sqrt();
            Ahead { at: vec![m; h], wide: vec![d * (1.0 + 1.0 / nf).sqrt(); h], free: nf - 1.0, about: "the average of all values".into() }
        }
        "last value" => {
            let d = (squares(&v.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>()) / (nf - 1.0)).sqrt();
            Ahead { at: vec![last; h], wide: k.map(|k| d * (k as f64).sqrt()).collect(), free: nf - 1.0, about: "the last value once more".into() }
        }
        "drift" => {
            let b = (last - v[0]) / (nf - 1.0);
            let d = (v.windows(2).map(|w| (w[1] - w[0] - b).powi(2)).sum::<f64>() / (nf - 2.0)).sqrt();
            Ahead { at: k.clone().map(|k| last + b * k as f64).collect(), wide: k.map(|k| d * (k as f64 * (1.0 + k as f64 / (nf - 1.0))).sqrt()).collect(), free: nf - 2.0, about: format!("from the last value on by the average step so far, {}", figure(b)) }
        }
        "smoothing" => {
            let a = least(&|x| squares(&smooth(&v, x[0]).0), false)[0];
            let (e, l) = smooth(&v, a);
            let d = (squares(&e) / (nf - 2.0)).sqrt();
            Ahead { at: vec![l; h], wide: k.map(|k| d * (1.0 + (k as f64 - 1.0) * a * a).sqrt()).collect(), free: nf - 2.0, about: format!("simple exponential smoothing, where the newest value weighs {}, which fits the past best", figure(a)) }
        }
        "smoothing with trend" => {
            let [a, g] = least(&|x| squares(&double(&v, x[0], x[1]).0), true);
            let (e, l, b) = double(&v, a, g);
            let d = (squares(&e) / (nf - 3.0)).sqrt();
            let far = |k: usize| (1..k).map(|j| (a + a * g * j as f64).powi(2)).sum::<f64>();
            Ahead { at: k.clone().map(|k| l + b * k as f64).collect(), wide: k.map(|k| d * (1.0 + far(k)).sqrt()).collect(), free: nf - 3.0, about: format!("smoothing with a trend by Holt; the weights {} for the value and {} for the trend fit the past best", figure(a), figure(g)) }
        }
        "last season" => {
            let d = (squares(&(round..n).map(|j| v[j] - v[j - round]).collect::<Vec<_>>()) / (n - round) as f64).sqrt();
            Ahead { at: k.clone().map(|k| v[n - round + (k - 1) % round]).collect(), wide: k.map(|k| d * (((k - 1) / round + 1) as f64).sqrt()).collect(), free: (n - round) as f64, about: format!("the same as one round of {round} steps before") }
        }
        _ => {
            let l = Line::of(q);
            let x: Vec<f64> = k.map(|k| q[n - 1][0] + step * k as f64).collect();
            Ahead { at: x.iter().map(|x| l.at(*x)).collect(), wide: x.iter().map(|x| l.rest * (1.0 + 1.0 / nf + (x - l.middle[0]).powi(2) / l.wide).sqrt()).collect(), free: nf - 2.0, about: format!("the straight line through all values, which changes by {} per step of time", figure(l.slope)) }
        }
    }
}
/// The arguments of a forecast: values, how many steps, the rule, how sure, the round of a season.
fn cast(cx: &mut Cx, a: &[Expr]) -> R<(Data, Ahead, Vec<f64>, f64)> {
    let d = open(cx, &a[0], 3)?;
    let (how, n) = (a[2].as_str().unwrap_or("line"), d.v.len());
    let h = match a[1].as_i64() { Some(h) if h >= 1 && h as u64 <= n as u64 => h as usize, _ => return cx.refuse(No::Input, say!("From {n} values this looks 1 to {n} steps ahead. Further than the whole past says nothing", n)) };
    let round = a[4].as_i64().and_then(|p| usize::try_from(p).ok()).unwrap_or(0);
    if how == "last season" && round < 2 { return cx.refuse(No::Input, "How long is a season? Say so, as in SeriesForecast[values, 4, \"last season\", 95/100, 4] for quarters of a year") }
    if how != "last season" && round != 0 { return cx.refuse(No::Input, "Only the rule \"last season\" goes by the length of a season") }
    if how == "last season" && n < 2 * round { return cx.refuse(No::Input, say!("A season of {round} steps needs two whole rounds, and there are {n} values", round, n)) }
    if !matches!(how, "line" | "mean") { even(cx, &d)?; }
    let q = d.there();
    let least = NEED.iter().find(|x| x.0 == how).map_or(3, |x| x.1);
    if q.len() < least { return cx.refuse(No::Input, say!("This rule needs at least {least} values", least)) }
    cx.spend(n as u64 * if how == "smoothing with trend" { 80_000 } else if how == "smoothing" { 4_000 } else { 50 })?;
    // Where the times are uneven, the next ones are taken at the average distance
    let step = d.step.unwrap_or((d.t[n - 1] - d.t[0]) / (n - 1) as f64);
    if d.step.is_none() { cx.note(say!("These times are not evenly spaced. The forecasts are for times {step} further each, the average distance", step = figure(step))) }
    // The line goes on from the last time, also if there is a gap
    let mut all = ahead(&q, step, h, how, round);
    if how == "line" && d.v[n - 1].is_nan() { let l = Line::of(&q); all.at = (1..=h).map(|k| l.at(d.t[n - 1] + step * k as f64)).collect(); all.wide = (1..=h).map(|k| l.rest * (1.0 + 1.0 / l.n + (d.t[n - 1] + step * k as f64 - l.middle[0]).powi(2) / l.wide).sqrt()).collect(); }
    let sure = num(&a[3]).unwrap_or(0.95);
    let out = 0.5 * (1.0 - sure);
    let z = tails::t_place(out, all.free);
    // What is left of values that follow the rule exactly is rounding and no scatter
    let large = d.v.iter().filter(|v| !v.is_nan()).fold(0.0f64, |m, v| m.max(v.abs()));
    if all.wide[0] <= 1e-9 * large { all.wide.iter_mut().for_each(|w| *w = 0.0) }
    all.wide.iter_mut().for_each(|w| *w *= z);
    let times = (1..=h).map(|k| d.t[n - 1] + step * k as f64).collect();
    mind(cx, &d);
    cx.rests_on(Basis::Machine);
    Ok((d, all, times, sure))
}
pub fn forecast(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, f, t, sure) = cast(cx, a)?;
    let end = f.at.len() - 1;
    let exact = f.wide[0] == 0.0;
    let one = |k: usize| format!("about {}{}", d.show(f.at[k]), if exact { String::new() } else { format!(", and with {} certainty between {} and {}", percent(sure), figure(f.at[k] - f.wide[k]), figure(f.at[k] + f.wide[k])) });
    let says = if end == 0 { format!("If it goes on as before, the next value is {}", one(0)) } else { format!("If it goes on as before, the next value is {}; {} steps ahead it is {}", one(0), end + 1, one(end)) };
    cx.note(if exact { "This is a forecast and no knowledge. It draws the past further by a simple rule and cannot see anything new coming" } else { "This is a forecast and no knowledge. It draws the past further by a simple rule and cannot see anything new coming, and its range holds only if things go on as they did" });
    cx.note(say!("The rule: {about}. Other rules give other values, see how they did in the past", about = f.about.clone()));
    if a[2].as_str().is_some_and(|r| r.starts_with("smoothing")) { cx.note("The weights are taken as if they were known for certain. They are fitted, so the real range is somewhat wider") }
    if exact { cx.note("The values follow the rule without any scatter, so no range can be told. That does not make the next value certain") }
    else if d.v.len() - d.gaps() < 10 { cx.note("These are few values, so even the range is rough") }
    if d.unit == "%" || d.v.iter().all(|v| v.is_nan() || *v >= 0.0) && f.at.iter().zip(&f.wide).any(|(a, w)| a - w < 0.0) { cx.note("The range reaches below 0. If your values cannot do that, take 0 as its lower end") }
    let mut rows = vec![rule("Says", s(says))];
    for k in 0..=end.min(23) { rows.push(rule(&format!("{} {}", if d.dated { "on" } else { "at" }, d.time_text(t[k])), s(if exact { d.show(f.at[k]) } else { format!("{} ({} to {})", d.show(f.at[k]), figure(f.at[k] - f.wide[k]), figure(f.at[k] + f.wide[k])) }))); }
    rows.push(rule("Values", Expr::list(f.at.iter().map(|x| real(*x)).collect())));
    rows.push(rule("Low", Expr::list(f.at.iter().zip(&f.wide).map(|(a, w)| real(a - w)).collect())));
    rows.push(rule("High", Expr::list(f.at.iter().zip(&f.wide).map(|(a, w)| real(a + w)).collect())));
    rows.push(rule("Names", Expr::list(["Values", "Low", "High"].map(|k| rule(k, s(""))).to_vec())));
    result("Findings", "SeriesForecast", a, rows)
}
pub fn forecast_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, f, t, sure) = cast(cx, a)?;
    let edge = |sign: f64| -> Vec<[f64; 2]> { t.iter().zip(f.at.iter().zip(&f.wide)).map(|(t, (a, w))| [*t, a + sign * w]).collect() };
    // From the last value on, so that the picture is one line
    let from = d.there().last().copied().unwrap_or([0.0, 0.0]);
    let to: Vec<[f64; 2]> = [from].into_iter().chain(t.iter().zip(&f.at).map(|(t, a)| [*t, *a])).collect();
    let with = |v: Vec<[f64; 2]>| [from].into_iter().chain(v).collect::<Vec<_>>();
    let (low, high) = (with(edge(-1.0)), with(edge(1.0)));
    let p = Frame::new([d.t[0], t[t.len() - 1]], d.v.iter().copied().chain(low.iter().chain(&high).map(|q| q[1])), &|t| d.time_text(t)).band(&low, &high, "faint").line(&track(&d, &d.v), "ink", 1.5).dots(&track(&d, &d.v), "ink").line(&to, "series1", 2.5).dots(&to[1..], "series1").name(0, "forecast with its range", "series1");
    Ok(Out::Done(p.p.say(say!("The values so far, and {n} drawn further with their range of {sure}. The range is right only if things go on as before", n = if t.len() == 1 { "1 step".to_string() } else { format!("{} steps", t.len()) }, sure = percent(sure))).done()))
}
/// Every rule goes through the past and foretells each value from those before it.
pub fn contest(cx: &mut Cx, a: &[Expr]) -> R {
    let d = open(cx, &a[0], 6)?;
    even(cx, &d)?;
    let round = a[1].as_i64().and_then(|p| usize::try_from(p).ok()).unwrap_or(0);
    let q = d.there();
    let n = q.len();
    if n > 120 { return cx.refuse(No::Unsupported, "This tries every rule at every place and takes up to 120 values") }
    if round == 1 || round > 0 && n < 2 * round + 2 { return cx.refuse(No::Input, "A season is 2 steps long or longer, and needs two whole rounds and two values more") }
    cx.spend((n * n) as u64 * 40_000)?;
    let from = 5.max(n / 2).max(2 * round);
    let step = d.step.unwrap_or(1.0);
    let mut l: Vec<(&str, f64)> = RULES.iter().map(|r| r.0).filter(|r| *r != "last season" || round > 1).map(|how| (how, mean((from..n).map(|k| (ahead(&q[..k], step, 1, how, round).at[0] - q[k][1]).abs())))).collect();
    l.sort_by(|a, b| a.1.total_cmp(&b.1));
    cx.note(say!("Each rule had to foretell the last {n} values one by one, each only from those before it. The figure is how far off it was on average", n = n - from));
    if n - from < 8 { cx.note("These are few trials, so a small difference between two rules means nothing") }
    cx.note("The rule that did best in the past need not be the best from now on");
    cx.rests_on(Basis::Machine);
    let names = Expr::list(l.iter().map(|x| s(x.0)).collect());
    let c = vec![Column::of(cx, "rule", &names)?, Column::floats("off by on average", &d.unit, l.iter().map(|x| x.1).collect())];
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
/// What there is to say at first sight.
pub fn overview(cx: &mut Cx, a: &[Expr]) -> R {
    let d = open(cx, &a[0], 2)?;
    let q = d.there();
    let n = q.len();
    let by = |f: fn(f64, f64) -> bool| q.iter().fold(q[0], |b, x| if f(x[1], b[1]) { *x } else { b });
    let (hi, lo, first, last) = (by(|a, b| a > b), by(|a, b| a < b), q[0], q[n - 1]);
    let m = mean(q.iter().map(|q| q[1]));
    let at = |q: [f64; 2]| format!("{} at {}", d.show(q[1]), d.time_text(q[0]));
    let mut rows = vec![rule("Says", s(format!("{n} values from {} to {}: {} at the beginning, {} at the end{}", d.time_text(first[0]), d.time_text(last[0]), d.show(first[1]), d.show(last[1]), if first[1] > 0.0 && first[1] != last[1] { format!(", {} {}", percent((last[1] / first[1] - 1.0).abs()), if last[1] > first[1] { "more" } else { "less" }) } else { String::new() }))),
        rule("largest", s(at(hi))), rule("smallest", s(at(lo))), rule("average", d.with_unit(m)), rule("average change per step of the list", d.with_unit((last[1] - first[1]) / (n as f64 - 1.0)))];
    if n > 2 && hi[1] > lo[1] && d.step.is_some() { rows.push(rule("likeness to the value before, from -1 to 1", real(like(&d, 1)))) }
    if d.gaps() > 0 { rows.push(rule("missing values", Expr::from(d.gaps() as i64))) }
    if d.step.is_none() { rows.push(rule("times", s("not evenly spaced"))) }
    mind(cx, &d);
    cx.rests_on(Basis::Machine);
    result("Findings", "SeriesOverview", a, rows)
}
