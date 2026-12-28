//! Averages, rates and numbers of things that nobody has counted: what is known of them.
use crate::curve::{self, halve};
use crate::read::*;
use crate::share::{findings, pair_of};
use quod_area::forms::figure;
use quod_area::{say, tails, Basis::Machine, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Something believed before and something measured, both as bell curves.
pub fn combine(cx: &mut Cx, a: &[Expr]) -> R {
    let [m, sd, x, e] = [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(i, k)| rat(&at(&a[i], k)));
    cx.spend(500)?;
    let (p, q) = ((&sd * &sd).recip(), (&e * &e).recip());
    let all = &p + &q;
    let mean = &(&(&m * &p) + &(&x * &q)) / &all;
    let w = (&q / &all).to_f64();
    let (mid, wide) = (mean.to_f64(), all.to_f64().powf(-0.5));
    let z = tails::normal_place(0.025);
    cx.note(say!("Each counts by how sharp it is: the measured value with {w}, what was believed before with {v}", w = percent(w), v = percent(1.0 - w)));
    cx.supposes("normal", vec![])?;
    let says = format!("Together {} ± {}: between {} and {} with a chance of 95%", figure(mid), figure(wide), figure(mid - z * wide), figure(mid + z * wide));
    findings(cx, "NormalUpdate", a, says, vec![("average", Expr::rat(mean)), ("standard deviation", Expr::real(wide)), ("95% interval", pair_of([mid - z * wide, mid + z * wide])), ("weight of the measured value", Expr::real(w))])
}
/// The average behind some values, whose spread is not known either: a t curve around the mean.
fn known(e: &Expr) -> Option<[f64; 3]> {
    let v: Vec<f64> = (0..e.len()).filter_map(|k| num(&at(e, k))).collect();
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    let sd = (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0)).sqrt();
    (sd > 0.0).then_some([m, sd / n.sqrt(), n - 1.0])
}
const ALIKE: &str = "All values are the same, so they say nothing about how much such values scatter";
const VAGUE: &str = "Believed before the data (the prior): every average equally likely, and every order of magnitude of the spread as well. With this the interval has the same ends as the confidence interval of the t test";
pub fn average(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(200_000 + 10 * a[0].len() as u64)?;
    let Some([m, se, df]) = known(&a[0]) else { return cx.refuse(No::Undefined, ALIKE) };
    let t = tails::t_place(0.025, df);
    cx.note(VAGUE);
    cx.supposes("independent", vec![])?;
    cx.supposes("normal", vec![])?;
    findings(cx, "AverageBelief", a, format!("The true average lies between {} and {} with a chance of 95%", figure(m - t * se), figure(m + t * se)), vec![("average", Expr::real(m)), ("95% interval", pair_of([m - t * se, m + t * se])), ("chance that it is above 0", Expr::real(1.0 - tails::t(m / se, df)))])
}
pub fn better(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(3_000_000)?;
    let (Some(p), Some(q)) = (known(&a[0]), known(&a[1])) else { return cx.refuse(No::Undefined, ALIKE) };
    let up = curve::means_above(p, q);
    cx.note(VAGUE);
    cx.supposes("independent", vec![])?;
    cx.supposes("normal", vec![])?;
    let (name, sure) = if up >= 0.5 { ("first", up) } else { ("second", 1.0 - up) };
    findings(cx, "BetterAverage", a, format!("The {name} group has the larger true average with a chance of {}", percent(sure)), vec![("first is larger", Expr::real(up)), ("second is larger", Expr::real(1.0 - up)), ("average of the first", Expr::real(p[0])), ("average of the second", Expr::real(q[0]))])
}
/// Two measured values with their errors: how sure is it that the first is larger?
pub fn larger(cx: &mut Cx, a: &[Expr]) -> R {
    let v = |i: usize, k: usize| num(&at(&a[i], k)).unwrap_or(0.0);
    cx.spend(5000)?;
    cx.supposes("normal", vec![])?;
    cx.supposes("independent", vec![])?;
    cx.note("What stands behind ± is taken as one standard deviation. If it is the half of a 95% interval, divide it by 1.96 first");
    cx.rests_on(Machine);
    Ok(Out::Done(Expr::real(1.0 - tails::normal((v(0, 0) - v(1, 0)) / v(0, 1).hypot(v(1, 1))))))
}
/// So many in so much time: what is known of the rate, and what the next unit of time brings.
pub fn rate(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(300_000)?;
    let k = at(&a[0], 0).as_i64().unwrap_or(0);
    let (t, unit) = time_of(&at(&a[0], 1));
    let (t, shape) = (rat(&t), Rat::from(k + 1));
    let (lo, hi) = (curve::rate_place(0.025, k as f64 + 1.0, t.to_f64()), curve::rate_place(0.975, k as f64 + 1.0, t.to_f64()));
    let none = (&t / &(&t + &Rat::one())).pow(k + 1);
    let mean = &shape / &t;
    cx.note(say!("Believed before the data (the prior): every rate equally likely. With 0 seen that still leaves room for {hi} per {unit}", hi = figure(curve::rate_place(0.975, 1.0, t.to_f64())), unit = unit.clone()));
    cx.supposes("independent", vec![])?;
    let says = if k == 0 { format!("Nothing seen so far: with a chance of 95% the true rate is below {} per {unit}", figure(curve::rate_place(0.95, 1.0, t.to_f64()))) } else { format!("The true rate lies between {} and {} per {unit} with a chance of 95%", figure(lo), figure(hi)) };
    let none = if none.den().bits() < 60 { Expr::rat(none) } else { Expr::real(none.to_f64()) };
    let mut rows = vec![("average rate", Expr::rat(mean)), ("95% interval", pair_of([lo, hi]))];
    if k == 0 { rows.pop(); rows.push(("95% below", Expr::real(curve::rate_place(0.95, 1.0, t.to_f64())))); }
    let says = format!("{says}. The chance of none in the next {unit} is {}", percent(num(&none).unwrap_or(0.0)));
    let label: &'static str = match &unit[..] { "year" => "chance of none in the next year", "month" => "chance of none in the next month", "week" => "chance of none in the next week", "day" => "chance of none on the next day", "hour" => "chance of none in the next hour", _ => "chance of none in the next unit of time" };
    rows.push((label, none));
    findings(cx, "RateBelief", a, says, rows)
}

/// Counts such as calls in an hour: a gamma curve before, and after.
pub fn counts(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<Rat> = a[0].args().iter().map(rat).collect();
    let (p, q) = (rat(&at(&a[1], 0)), rat(&at(&a[1], 1)));
    if v.is_empty() || v.iter().any(|x| x.is_neg() || !x.is_int()) || p <= Rat::zero() || q <= Rat::zero() { return cx.refuse(No::Input, "This needs whole counts, and two numbers above 0 for the prior: shape and rate") }
    cx.spend(300_000 + 50 * v.len() as u64)?;
    let (shape, time) = (v.iter().fold(p.clone(), |s, x| &s + x), &q + &Rat::from(v.len() as i64));
    let mean = &shape / &time;
    let [lo, hi] = [0.025, 0.975].map(|x| curve::rate_place(x, shape.to_f64(), time.to_f64()));
    cx.note(say!("Believed before the data (the prior): gamma({a}, {b}) with shape and rate, an average of {m}. If the second number is meant as a scale, give 1 divided by it", a = Expr::rat(p.clone()), b = Expr::rat(q.clone()), m = figure((&p / &q).to_f64())));
    cx.note(say!("After the data it is gamma({a}, {b}): the counts are added to the first number, and how many there are to the second", a = Expr::rat(shape), b = Expr::rat(time)));
    cx.supposes("independent", vec![])?;
    findings(cx, "CountBelief", a, format!("The average count lies between {} and {} with a chance of 95%. The best single guess, the average of all this, is {}", figure(lo), figure(hi), figure(mean.to_f64())), vec![("average", Expr::rat(mean)), ("95% interval", pair_of([lo, hi]))])
}

// ---------- how many are there ----------
/// Things numbered 1 to N, k of them seen, the largest number m. Every N equally likely before.
pub fn tanks(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, k) = (a[0].as_i64().unwrap_or(0), a[1].as_i64().unwrap_or(0));
    if !(1..=1_000_000).contains(&m) || k < 1 || k > m { return cx.refuse(No::Input, "This needs the largest number seen, and how many different ones were seen, which are no more than that") }
    if k == 1 { return cx.refuse(No::Undefined, "One number alone settles nothing if every total was equally likely before: the chances do not add up to a whole. Two or more numbers do") }
    // The chance that there are more than n: product of (m - 1 - i)/(n - i) over i below k - 1
    let more = |n: f64| (0..k - 1).map(|i| (m - 1 - i) as f64 / (n - i as f64)).product::<f64>();
    cx.spend(200 * k as u64 + 1000)?;
    let place = |p: f64| { let mut hi = m as f64; while more(hi) > p { hi *= 2.0; if hi > 1e15 { break } } let x = halve(|n| -more(n), -p, m as f64 - 1.0, hi).ceil().max(m as f64); if x > m as f64 && more(x - 1.0) <= p * (1.0 + 1e-12) { x - 1.0 } else { x } };
    let (half, most) = (place(0.5), place(0.05));
    let mut rows = vec![("half of the chance up to", Expr::from(half as i64)), ("95% of the chance up to", Expr::from(most as i64))];
    if k > 2 { rows.insert(0, ("average", Expr::frac((m - 1) * (k - 1), k - 2))); }
    rows.push(("usual estimate m + m/k - 1", Expr::frac(m * (k + 1) - k, k)));
    cx.note("Believed before the data (the prior): every total equally likely, and each number equally easy to come upon");
    if k == 2 { cx.note("With two numbers there is no average: very large totals still count too much") }
    findings(cx, "TankProblem", a, format!("There are at least {m}, and with a chance of 95% no more than {most}. As likely above as below {half}"), rows)
}
/// Marked, caught later, and how many of those had a mark. Every total equally likely before.
pub fn recapture(cx: &mut Cx, a: &[Expr]) -> R {
    let [m, c, r] = [0, 1, 2].map(|k| a[k].as_i64().unwrap_or(0));
    if m < 1 || c < 1 || r < 0 || r > m.min(c) { return cx.refuse(No::Input, "The caught ones with a mark are part of the marked and part of the caught ones") }
    if r < 2 { return cx.refuse(No::Undefined, "With fewer than two marked ones caught again there is no upper end that data could give: catch more") }
    if m > 100_000 || c > 100_000 { return cx.refuse(No::Unsupported, "This is worked out for up to 100,000 marked and caught ones") }
    // Weights of the totals n = m + c - r, ... each from the one before, down to nothing
    let from = (m + c - r) as f64;
    let (mut w, mut n, mut sum) = (1.0f64, from, 0.0f64);
    let (mut v, mut top) = (vec![], 1.0f64);
    let _room = cx.room(32_000_000)?;
    while v.len() < 2_000_000 {
        v.push(w);
        sum += w;
        // C(n+1-m, c-r) C(m, r) / C(n+1, c) over the same for n
        let next = n + 1.0;
        w *= (next - m as f64) / (next - (m + c - r) as f64) * (next - c as f64) / next;
        n = next;
        top = top.max(w);
        // Behind here lies less than n w/(r - 1)
        if n * w / (r as f64 - 1.0) < 1e-9 * sum { break }
        if w > 1e280 { let q = 1e-280; v.iter_mut().for_each(|x| *x *= q); sum *= q; w *= q; top *= q; }
    }
    cx.spend(20 * v.len() as u64)?;
    if n * w / (r as f64 - 1.0) > 1e-4 * sum { return cx.refuse(No::Unsupported, "Too few marked ones were caught again for a bound: very large totals still count. Catch more") }
    let place = |p: f64| { let mut t = 0.0; for (k, x) in v.iter().enumerate() { t += x / sum; if t >= p { return from + k as f64 } } n };
    let best = v.iter().position(|x| *x >= top * (1.0 - 1e-13)).unwrap_or(0) as f64 + from;
    let (lo, mid, hi) = (place(0.025), place(0.5), place(0.975));
    cx.note("Believed before the data (the prior): every total equally likely. Taken for granted: marks stay on, marked ones mix with the others and are caught as easily, and nobody comes, goes, is born or dies in between");
    findings(cx, "MarkRecapture", a, format!("Between {lo} and {hi} with a chance of 95%, and as likely above as below {mid}"), vec![("most likely", Expr::from(best as i64)), ("half of the chance up to", Expr::from(mid as i64)), ("95% interval", list(vec![Expr::from(lo as i64), Expr::from(hi as i64)])), ("simple estimate, marked times caught by marked again", Expr::frac(m * c, r))])
}
