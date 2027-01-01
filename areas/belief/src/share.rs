//! A share that nobody knows: a coin, a conversion rate. What is known of it after some tries, and what comes next.
use crate::curve::{self, Beta};
use crate::read::*;
use quod_area::draw::Picture;
use quod_area::{say, tails, Basis::Machine, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Some figures and a sentence, with the call that they came from.
pub fn findings(cx: &mut Cx, name: &str, a: &[Expr], says: String, rows: Vec<(&str, Expr)>) -> R {
    cx.rests_on(Machine);
    let rows = [("Says", s(says))].into_iter().chain(rows).map(|(k, v)| rule(k, v)).collect();
    Ok(Out::Done(call("Findings", vec![call("Hold", vec![call(name, a.to_vec())]), list(rows)])))
}
/// `BeliefValue[findings, "average"]`: one of the figures, for calculating on.
pub fn value(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([_, r]) = a[0].args_of("Findings") else { return Ok(Out::Same) };
    let k = a[1].as_str().unwrap_or("");
    match quod_area::forms::said(r, k) {
        Some(v) => { if v.any(&mut |t| t.as_real().is_some()) { cx.rests_on(Machine); } Ok(Out::Done(v.clone())) }
        None => cx.refuse(No::Input, say!("This result has no figure {k}. It has {all}", k = a[1].clone(), all = r.args().iter().filter_map(|r| r.args().first()?.as_str()).collect::<Vec<_>>().join(", "))),
    }
}
pub fn pair_of(x: [f64; 2]) -> Expr {
    list(x.map(Expr::real).to_vec())
}
/// Yes and no of the data, a and b of the prior.
fn parts(seen: &Expr, prior: &Expr) -> (Rat, Rat) {
    let (k, n) = (rat(&at(seen, 0)), rat(&at(seen, 1)));
    (&rat(&at(prior, 0)) + &k, &rat(&at(prior, 1)) + &(&n - &k))
}
fn beta(ab: &(Rat, Rat)) -> Beta {
    Beta { a: ab.0.to_f64(), b: ab.1.to_f64() }
}
fn even(prior: &Expr) -> bool {
    num(&at(prior, 0)) == Some(1.0) && num(&at(prior, 1)) == Some(1.0)
}
/// What was believed before is said with every answer.
pub fn before(cx: &mut Cx, prior: &Expr) {
    let (a, b) = (num(&at(prior, 0)).unwrap_or(1.0), num(&at(prior, 1)).unwrap_or(1.0));
    if even(prior) { cx.note("Believed before the data (the prior): every share from 0% to 100% equally likely. Whoever knew more before should say so, for example with prior beta(2, 2), and the answer moves"); }
    else { cx.note(say!("Believed before the data (the prior): beta({a}, {b}), a share around {m} held as firmly as after {n} tries", a = at(prior, 0), b = at(prior, 1), m = percent(a / (a + b)), n = dec(&Expr::real(a + b)))); }
}
pub fn belief(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(200_000)?;
    let ab = parts(&a[0], &a[1]);
    let c = beta(&ab);
    let (lo, hi) = (c.place(0.025), c.place(0.975));
    let mean = &ab.0 / &(&ab.0 + &ab.1);
    before(cx, &a[1]);
    cx.supposes("independent", vec![])?;
    let mut rows = vec![("average", Expr::rat(mean.clone()))];
    if c.top().is_some() { let two = Rat::from(2); rows.push(("most likely", Expr::rat(&(&ab.0 - &Rat::one()) / &(&(&ab.0 + &ab.1) - &two)))); }
    rows.push(("standard deviation", Expr::real(c.sd())));
    rows.push(("95% interval", pair_of([lo, hi])));
    rows.push(("chance that it is above 1/2", Expr::real(1.0 - c.below(0.5))));
    rows.push(("chance that the next one succeeds", Expr::rat(mean.clone())));
    let says = format!("With {} before, and then {}, the true share lies between {} and {} with a chance of 95%. Its average is {}", if even(&a[1]) { "every share equally likely".to_string() } else { format!("the prior {}", said_prior(&a[1])) }, said_seen(&a[0]), percent(lo), percent(hi), percent(mean.to_f64()));
    // Nothing or everything seen: one end is what people want to know
    let (says, k, n) = (says, at(&a[0], 0).as_i64(), at(&a[0], 1).as_i64());
    let says = if k == Some(0) && n > Some(0) { let x = c.place(0.95); rows.push(("95% below", Expr::real(x))); format!("{says}. None was seen, so also: below {} with a chance of 95%", percent(x)) } else if k == n && n > Some(0) { let x = c.place(0.05); rows.push(("95% above", Expr::real(x))); format!("{says}. All succeeded, so also: above {} with a chance of 95%", percent(x)) } else { says };
    cx.note(say!("With whole numbers the curve of what is known is beta({p}, {q}): the yes and the no, each added to the prior", p = Expr::rat(ab.0.clone()), q = Expr::rat(ab.1.clone())));
    findings(cx, "ShareBelief", a, says, rows)
}
/// The chance that the share lies in the claim. A sum of fractions where that is short enough to be read.
pub fn sure(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(400_000)?;
    let ab = parts(&a[0], &a[2]);
    before(cx, &a[2]);
    cx.supposes("independent", vec![])?;
    let (lo, hi) = (rat(&at(&a[1], 0)), rat(&at(&a[1], 1)));
    if let (Some(p), Some(q)) = (ab.0.to_i64().filter(|p| *p > 0 && *p <= 60), ab.1.to_i64().filter(|q| *q > 0 && *q <= 60)) {
        let n = p + q - 1;
        let small = |x: &Rat| x.den().to_f64().powi(n as i32) < 1e15;
        if small(&lo) && small(&hi) {
            // The share is below x just as often as at least p of n tries with the chance x succeed
            let below = |x: &Rat| { let y = &Rat::one() - x; (p..=n).fold(Rat::zero(), |t, j| &t + &(&(&choose(n, j) * &x.pow(j)) * &y.pow(n - j))) };
            return Ok(Out::Done(Expr::rat(&below(&hi) - &below(&lo))));
        }
    }
    cx.rests_on(Machine);
    let c = beta(&ab);
    // Above the average from above, where 1 minus a number close to 1 would lose its digits
    let above = Beta { a: c.b, b: c.a };
    let up = |x: &Rat| above.below((&Rat::one() - x).to_f64());
    let p = if lo > &ab.0 / &(&ab.0 + &ab.1) { up(&lo) - up(&hi) } else { c.below(hi.to_f64()) - c.below(lo.to_f64()) };
    Ok(Out::Done(Expr::real(p.clamp(0.0, 1.0))))
}
pub fn choose(n: i64, k: i64) -> Rat {
    (0..k.min(n - k)).fold(Rat::one(), |t, i| &(&t * &Rat::from(n - i)) / &Rat::from(i + 1))
}
/// The rule of succession: (k + 1)/(n + 2) from an even start.
pub fn next(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(100)?;
    let (p, q) = parts(&a[0], &a[1]);
    before(cx, &a[1]);
    cx.supposes("independent", vec![])?;
    Ok(Out::Done(Expr::rat(&p / &(&p + &q))))
}
/// The chances of 0 to m successes in the next m tries.
fn ahead(ab: &(Rat, Rat), m: i64) -> Vec<Rat> {
    let up = |x: &Rat, n: i64| (0..n).fold(Rat::one(), |t, i| &t * &(x + &Rat::from(i)));
    let all = up(&(&ab.0 + &ab.1), m);
    (0..=m).map(|j| &(&(&choose(m, j) * &up(&ab.0, j)) * &up(&ab.1, m - j)) / &all).collect()
}
pub fn next_tries(cx: &mut Cx, a: &[Expr]) -> R {
    let m = a[2].as_i64().unwrap_or(0);
    if !(1..=200).contains(&m) { return cx.refuse(No::Input, "The next tries are between 1 and 200") }
    cx.spend((m * m * 400) as u64)?;
    let (lo, hi) = match (at(&a[1], 0).as_i64(), at(&a[1], 1)) { (Some(l), h) => (l, h.as_i64().unwrap_or(m)), _ => (m, m) };
    let (lo, hi) = if a[1].as_str().is_some() { (m, m) } else { (lo, hi) };
    if lo > m { return cx.refuse(No::Input, say!("Of {m} tries no {lo} can succeed", m = m as usize, lo = lo as usize)) }
    before(cx, &a[3]);
    cx.supposes("independent", vec![])?;
    let v = ahead(&parts(&a[0], &a[3]), m);
    Ok(Out::Done(Expr::rat(v[lo as usize..=hi.min(m) as usize].iter().fold(Rat::zero(), |t, x| &t + x))))
}
/// How many of the next tries succeed: the average, and from where to where with 95%.
pub fn next_range(cx: &mut Cx, a: &[Expr]) -> R {
    let m = a[1].as_i64().unwrap_or(0);
    if !(1..=200).contains(&m) { return cx.refuse(No::Input, "The next tries are between 1 and 200") }
    cx.spend((m * m * 400) as u64)?;
    before(cx, &a[2]);
    cx.supposes("independent", vec![])?;
    let ab = parts(&a[0], &a[2]);
    let v: Vec<f64> = ahead(&ab, m).iter().map(Rat::to_f64).collect();
    let mut sum = 0.0;
    let below: Vec<f64> = v.iter().map(|x| { sum += x; sum }).collect();
    let place = |p: f64| below.iter().position(|x| *x >= p - 1e-12).unwrap_or(m as usize) as i64;
    let (lo, hi) = (place(0.025), place(0.975));
    let sure = below[hi as usize] - if lo > 0 { below[lo as usize - 1] } else { 0.0 };
    let mean = &(&ab.0 * &Rat::from(m)) / &(&ab.0 + &ab.1);
    let best = v.iter().enumerate().fold(0, |b, (k, x)| if *x > v[b] * (1.0 + 1e-12) { k } else { b });
    let says = format!("Of the next {m} about {} succeed on average, and between {lo} and {hi} of them with a chance of {}", figure_of(mean.to_f64()), percent(sure));
    findings(cx, "NextTriesRange", a, says, vec![("average", Expr::rat(mean)), ("most likely", Expr::from(best as i64)), ("from", Expr::from(lo)), ("to", Expr::from(hi)), ("chance of this range", Expr::real(sure))])
}
fn figure_of(x: f64) -> String {
    quod_area::forms::figure(x)
}
/// Several shares that make a whole, and how often each was seen.
pub fn shares_after(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, p): (Vec<Rat>, Vec<Rat>) = (a[0].args().iter().map(rat).collect(), a[1].args().iter().map(rat).collect());
    if v.len() != p.len() || v.len() < 2 || v.iter().any(Rat::is_neg) || p.iter().any(|x| *x <= Rat::zero()) { return cx.refuse(No::Input, "This needs as many counts as numbers of the prior, which are above 0") }
    cx.spend(300_000 * v.len() as u64)?;
    let w: Vec<Rat> = v.iter().zip(&p).map(|(x, y)| x + y).collect();
    let all = w.iter().fold(Rat::zero(), |s, x| &s + x);
    cx.note("The numbers of the prior count like things that were seen before, and are added to the counts. With all of them 1 every mixture was equally likely");
    cx.supposes("independent", vec![])?;
    let means: Vec<Expr> = w.iter().map(|x| Expr::rat(x / &all)).collect();
    let ends: Vec<Expr> = w.iter().map(|x| { let c = Beta { a: x.to_f64(), b: (&all - x).to_f64() }; pair_of([c.place(0.025), c.place(0.975)]) }).collect();
    let says = format!("The shares are on average {}", w.iter().map(|x| percent((x / &all).to_f64())).collect::<Vec<_>>().join(", "));
    findings(cx, "SharesBelief", a, says, vec![("averages", list(means)), ("95% interval of each", list(ends)), ("prior and counts together", list(w.into_iter().map(Expr::rat).collect()))])
}
/// at least 2, all, exactly 3, no: from how many to how many.
pub fn count(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim());
    let t = t.trim_end_matches(" heads").trim_end_matches(" successes").trim_end_matches(" success").trim_end_matches(" hits").trim();
    let after = |all: &[&str]| all.iter().filter_map(|w| t.strip_prefix(w)).find_map(whole);
    let end = Expr::sym("Infinity");
    if t == "all" || t == "both" { return Some(s("all")) }
    let (a, b) = if let Some(n) = after(&["at least "]) { (n, end) } else if let Some(n) = after(&["more than "]) { (n + 1, end) } else if let Some(n) = after(&["at most "]) { (0, Expr::from(n)) } else if let Some(n) = after(&["fewer than ", "less than "]).filter(|n| *n > 0) { (0, Expr::from(n - 1)) } else { let n = whole(t.trim_start_matches("exactly "))?; (n, Expr::from(n)) };
    Some(list(vec![Expr::from(a), b]))
}
pub fn is_count(e: &Expr) -> bool {
    e.as_str() == Some("all") || e.is_list() && e.len() == 2 && at(e, 0).as_i64().is_some_and(|n| n >= 0) && (at(e, 1).is_sym("Infinity") || at(e, 1).as_i64() >= at(e, 0).as_i64())
}
pub fn said_count(e: &Expr) -> String {
    match (at(e, 0).as_i64(), at(e, 1).as_i64()) { _ if e.as_str().is_some() => "all".into(), (Some(a), None) => format!("at least {a}"), (Some(a), Some(b)) if a == b => a.to_string(), (Some(0), Some(b)) => format!("at most {b}"), (a, b) => format!("{} to {}", a.unwrap_or(0), b.unwrap_or(0)) }
}

// ---------- is it fair ----------
/// One fixed share against "any share, all equally likely".
pub fn fair(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, n) = (at(&a[0], 0).as_i64().unwrap_or(0), at(&a[0], 1).as_i64().unwrap_or(0));
    let (p, first) = (rat(&a[1]), rat(&a[2]));
    let one = Rat::one();
    if p.is_zero() || p.is_one() { return cx.refuse(No::Input, "A coin that always or never shows heads needs no such sum: one result of the other kind settles it") }
    if first.is_zero() || first.is_one() { return cx.refuse(No::Input, "Whoever is certain before learns nothing from data. Take a chance between 0 and 1 for a fair coin") }
    cx.spend(100_000)?;
    // Chance of the data with the fixed share, and averaged over every share, which is 1/(n + 1)
    let (factor, exact) = if n <= 60 && p.den().bits() < 8 {
        let f = &(&(&choose(n, k) * &p.pow(k)) * &(&one - &p).pow(n - k)) * &Rat::from(n + 1);
        (f.to_f64(), Some(f))
    } else {
        let x = p.to_f64();
        ((tails::ln_choose(n as f64, k as f64) + k as f64 * x.ln() + (n - k) as f64 * (-x).ln_1p() + (n as f64 + 1.0).ln()).exp(), None)
    };
    let w = first.to_f64();
    let after = w * factor / (w * factor + 1.0 - w);
    cx.supposes("independent", vec![])?;
    let name = if p == Rat::frac(1, 2) { "a fair coin".to_string() } else { format!("a share of exactly {}", percent(p.to_f64())) };
    let lean = if (0.8..1.25).contains(&factor) { format!("speak neither for nor against {name}") } else if factor > 1.0 { format!("fit {name} {} times as well as an unknown share", figure(factor)) } else { format!("fit an unknown share {} times as well as {name}", figure(1.0 / factor)) };
    cx.note(say!("Believed before: {name} with a chance of {w}, and otherwise any share from 0% to 100%, all equally likely. Another belief about what an unfair one looks like gives another factor", name = name.clone(), w = percent(w)));
    cx.note("This compares two stories. It does not say how large a bias would be, and no coin is fair to the last digit");
    let says = format!("{} {lean}. Whoever gave {name} a chance of {} before should now give it {}", subject(&said_seen(&a[0])), percent(w), percent(after));
    let mut rows = vec![("Bayes factor", exact.filter(|f| f.den().bits() < 60 && f.num().bits() < 60).map_or(Expr::real(factor), Expr::rat))];
    rows.push(("chance before", a[2].clone()));
    let after = rows[0].1.as_rat().map_or(Expr::real(after), |f| { let x = &first * &f; Expr::rat(&x / &(&(&x + &one) - &first)) });
    rows.push(("chance after", after));
    findings(cx, "FairShare", a, says, rows)
}
pub fn figure(x: f64) -> String {
    if x >= 1e5 { "more than 100,000".into() } else { format!("{:.*}", (2 - x.log10().floor() as i32).clamp(0, 2) as usize, x) }
}
fn subject(t: &str) -> String {
    format!("The data, {t},")
}

// ---------- which of two ----------
pub fn better(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, q] = [0, 1].map(|k| beta(&parts(&at(&a[0], k), &a[1])));
    cx.spend(6_000_000)?;
    let up = curve::above(p, q);
    let (lo, hi) = (curve::difference(p, q, 0.025), curve::difference(p, q, 0.975));
    let (name, sure) = if up >= 0.5 { ("B", up) } else { ("A", 1.0 - up) };
    before(cx, &a[1]);
    cx.supposes("independent", vec![])?;
    cx.note("Better means the larger true share. Where fewer is better, as with faults or complaints, read it the other way round");
    if sure < 0.95 { cx.note("That is no certainty: more tries would settle it better than any other way of counting"); }
    let says = if (up - 0.5).abs() < 0.005 { "A and B are equally likely to be the better one".to_string() } else { format!("{name} is better with a chance of {}. A stands at {} and B at {}", percent(sure), said_seen(&at(&a[0], 0)), said_seen(&at(&a[0], 1))) };
    findings(cx, "BetterShare", a, says, vec![("A is better", Expr::real(1.0 - up)), ("B is better", Expr::real(up)), ("average of A", Expr::real(p.mean())), ("average of B", Expr::real(q.mean())), ("B minus A, 95% interval", pair_of([lo, hi]))])
}

// ---------- pictures ----------
/// A box in a picture with its own scale.
pub struct Frame {
    pub at: [f64; 4],
    pub x: [f64; 2],
    pub y: [f64; 2],
}
impl Frame {
    pub fn place(&self, x: f64, y: f64) -> [f64; 2] {
        let part = |v: f64, r: [f64; 2]| ((v - r[0]) / (r[1] - r[0])).clamp(0.0, 1.0);
        [self.at[0] + self.at[2] * part(x, self.x), self.at[1] + self.at[3] * part(y, self.y)]
    }
    pub fn curve(&self, d: Picture, f: &dyn Fn(f64) -> f64, colour: &str, width: f64, n: usize) -> Picture {
        d.line((0..=n).map(|k| self.x[0] + (self.x[1] - self.x[0]) * k as f64 / n as f64).map(|x| self.place(x, f(x))), colour, width)
    }
    pub fn fill(&self, d: Picture, f: &dyn Fn(f64) -> f64, from: f64, to: f64, colour: &str) -> Picture {
        let mid = (0..=120).map(|k| from + (to - from) * k as f64 / 120.0).map(|x| self.place(x, f(x)));
        d.area(std::iter::once(self.place(from, self.y[0])).chain(mid).chain([self.place(to, self.y[0])]), colour)
    }
    pub fn base(&self, d: Picture, ticks: &[(f64, String)]) -> Picture {
        let d = d.line([self.place(self.x[0], self.y[0]), self.place(self.x[1], self.y[0])], "dim", 1.0);
        ticks.iter().fold(d, |d, (x, t)| { let p = self.place(*x, self.y[0]); d.line([p, [p[0], p[1] - 0.8]], "dim", 1.0).text([p[0], p[1] - 4.0], t.clone(), "dim", 0) })
    }
}
pub fn legend(d: Picture, at: [f64; 2], c: &str, t: &str) -> Picture {
    d.disc([at[0], at[1] + 1.1], 1.0, c).text([at[0] + 2.2, at[1]], t, "ink", 1)
}
/// The window that shows both curves, in tenths.
fn window(cs: &[Beta]) -> [f64; 2] {
    let lo = cs.iter().map(|c| c.place(0.0005)).fold(1.0, f64::min);
    let hi = cs.iter().map(|c| c.place(0.9995)).fold(0.0, f64::max);
    if hi - lo > 0.35 { return [0.0, 1.0] }
    let step = 10f64.powf((hi - lo).log10().floor());
    [((lo / step).floor() * step).max(0.0), ((hi / step).ceil() * step).min(1.0)]
}
fn ticks(x: [f64; 2]) -> Vec<(f64, String)> {
    (0..=4).map(|k| x[0] + (x[1] - x[0]) * k as f64 / 4.0).map(|v| (v, percent(v))).collect()
}
/// Two sliders for the prior: where it stands, and as how many tries it counts.
fn sliders(d: Picture, prior: &Expr, whole: Expr) -> Picture {
    // The prior is the second argument, and a call may have been written without it
    let make = |prior: Expr| [("call", call("Hold", vec![whole.clone()])), ("#2", prior)];
    let (a, b) = (rat(&at(prior, 0)), rat(&at(prior, 1)));
    let n = &a + &b;
    let v = Expr::sym("v");
    let times = |x: Expr, y: Expr| call("Times", vec![x, y]);
    let rest = |x: Expr| call("Plus", vec![Expr::from(1), times(Expr::from(-1), x)]);
    let m = Expr::rat(&a / &n);
    let mid = num(&m).unwrap_or(0.5);
    let d = d.slider("share believed before", mid, [0.02f64.min(mid), 0.98f64.max(mid)], &make(list(vec![times(v.clone(), Expr::rat(n.clone())), times(rest(v.clone()), Expr::rat(n.clone()))])));
    let d = if (&(&a / &n) * &Rat::from(50)).is_int() { d.grip("the share that was believed before the data", Some([1, 50])) } else { d };
    let far = n.to_f64().max(100.0);
    let d = d.slider("how many tries that belief counts as", n.to_f64(), [1f64.min(n.to_f64()), far], &make(list(vec![times(v.clone(), m.clone()), times(v, rest(m))])));
    if n.is_int() { d.grip("as how many tries the belief from before counts", Some([1, 1])) } else { d }
}
/// Before, after, and what the next ten tries will bring.
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(400_000)?;
    let ab = parts(&a[0], &a[1]);
    let (c, first) = (beta(&ab), Beta { a: num(&at(&a[1], 0)).unwrap_or(1.0), b: num(&at(&a[1], 1)).unwrap_or(1.0) });
    let (lo, hi) = (c.place(0.025), c.place(0.975));
    let x = window(&[c]);
    let peak = (1..400).map(|k| c.height(x[0] + (x[1] - x[0]) * k as f64 / 400.0)).fold(0.0, f64::max);
    let f = Frame { at: [5.0, 42.0, 90.0, 30.0], x, y: [0.0, 1.12 * peak] };
    let mut d = Picture::new([0.0, 100.0], [0.0, 84.0]);
    d = f.fill(d, &|x| c.height(x), lo, hi, "tint1");
    d = f.curve(d, &|x| first.height(x.clamp(1e-6, 1.0 - 1e-6)), "series2", 1.6, 200);
    d = f.base(f.curve(d, &|x| c.height(x), "series1", 2.2, 300), &ticks(x));
    d = legend(legend(d, [6.0, 79.0], "series2", "before"), [24.0, 79.0], "series1", "after the data");
    d = d.text([98.0, 79.0], format!("95% between {} and {}", percent(lo), percent(hi)), "dim", -1);
    // The next ten tries
    let v: Vec<f64> = ahead(&ab, 10).iter().map(Rat::to_f64).collect();
    let most = v.iter().copied().fold(0.0, f64::max);
    d = d.text([5.0, 32.0], "how many of the next 10 succeed", "ink", 1).line([[5.0, 8.0], [95.0, 8.0]], "dim", 1.0);
    for (k, p) in v.iter().enumerate() {
        let (l, r, h) = (5.0 + 90.0 * (k as f64 + 0.12) / 11.0, 5.0 + 90.0 * (k as f64 + 0.88) / 11.0, 8.0 + 18.0 * p / most);
        d = d.area([[l, 8.0], [l, h], [r, h], [r, 8.0]], "series3").text([0.5 * (l + r), 4.0], k.to_string(), "dim", 0);
        if *p >= 0.005 { d = d.text([0.5 * (l + r), h + 1.0], format!("{:.0}%", 100.0 * p), "dim", 0); }
    }
    let d = sliders(d, &a[1], call("ShareBeliefPlot", a.to_vec()));
    Ok(Out::Done(d.say(say!("What is known of the share after {seen}: 95% of the curve lies between {lo} and {hi}. The curve from before is drawn beside it, and below are the chances for the next 10 tries", seen = said_seen(&a[0]), lo = percent(lo), hi = percent(hi))).done()))
}
pub fn better_plot(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(3_000_000)?;
    let [p, q] = [0, 1].map(|k| beta(&parts(&at(&a[0], k), &a[1])));
    let x = window(&[p, q]);
    let peak = (1..600).map(|k| x[0] + (x[1] - x[0]) * k as f64 / 600.0).map(|t| p.height(t).max(q.height(t))).fold(0.0, f64::max);
    let f = Frame { at: [5.0, 8.0, 90.0, 40.0], x, y: [0.0, 1.05 * peak] };
    let mut d = Picture::new([0.0, 100.0], [0.0, 60.0]);
    d = f.curve(d, &|x| p.height(x), "series1", 2.2, 400);
    d = f.base(f.curve(d, &|x| q.height(x), "series2", 2.2, 400), &ticks(x));
    let up = curve::above(p, q);
    d = legend(legend(d, [6.0, 54.0], "series1", &format!("A: {}", said_seen(&at(&a[0], 0)))), [32.0, 54.0], "series2", &format!("B: {}", said_seen(&at(&a[0], 1))));
    d = d.text([98.0, 54.0], format!("B is better: {}", percent(up)), "dim", -1);
    let d = sliders(d, &a[1], call("BetterSharePlot", a.to_vec()));
    Ok(Out::Done(d.say(say!("Two curves of what is known of A and of B. The less they overlap, the surer the choice. B is better with a chance of {p}", p = percent(up))).done()))
}
/// Which way a coin leans, and how sure that is.
pub fn biased(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(200_000)?;
    let c = beta(&parts(&a[0], &a[1]));
    let up = 1.0 - c.below(0.5);
    before(cx, &a[1]);
    cx.supposes("independent", vec![])?;
    cx.note("How sure it is that the coin leans at all depends on what one takes for an ordinary coin: with any share equally likely before, no coin is exactly fair. Below, a fair coin is given a chance of one half first");
    let (way, sure) = if up >= 0.5 { ("towards", up) } else { ("against", 1.0 - up) };
    findings(cx, "BiasedCoin", a, format!("It leans {way} what was counted with a chance of {}: the true share is {} one half", percent(sure), if up >= 0.5 { "above" } else { "below" }), vec![("leans towards yes", Expr::real(up)), ("leans towards no", Expr::real(1.0 - up)), ("average share", Expr::real(c.mean()))])
}
