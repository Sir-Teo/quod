//! Digital filters and controllers whose numbers are rounded: what becomes of their coefficients, and whether they can
//! overflow. All of it is counted in fractions, so a bound that is given is a proof.
use crate::format::{self, decimal, figure, findings, fitting, format as kept, grid, number, round, row, rule, Format};
use quod_area::{draw::Picture, fold, say, unit, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

/// y[n] = b0 x[n] + b1 x[n-1] + ... - a1 y[n-1] - ..., with a[0] = 1.
#[derive(Clone)]
pub struct Filter { pub b: Vec<Rat>, pub a: Vec<Rat> }

/// More than this is not one filter but several behind each other.
const MOST: usize = 40;
impl Filter {
    fn new(mut b: Vec<Rat>, mut a: Vec<Rat>) -> Option<Filter> {
        while a.len() > 1 && a.last().is_some_and(Rat::is_zero) { a.pop(); }
        while b.len() > 1 && b.last().is_some_and(Rat::is_zero) { b.pop(); }
        let first = a.first().filter(|x| !x.is_zero())?.recip();
        if b.is_empty() || b.iter().all(Rat::is_zero) || a.len() > MOST || b.len() > 512 { return None }
        Some(Filter { b: b.iter().map(|x| x * &first).collect(), a: a.iter().map(|x| x * &first).collect() })
    }
    /// As the shared form has it: powers of z, the highest first, both of the same length.
    fn expr(&self) -> Expr {
        let n = self.a.len().max(self.b.len());
        let row = |v: &[Rat]| Expr::list((0..n).map(|k| Expr::rat(v.get(k).cloned().unwrap_or_else(Rat::zero))).collect());
        let part = [&self.b, &self.a].map(|v| Expr::list(vec![row(v)]));
        let [over, under] = part;
        Expr::call("LinearSystem", vec![Expr::list(vec![Expr::str("transfer"), over, under]), Expr::list(vec![rule("variable", Expr::str("z"))])])
    }
    pub fn text(&self) -> String {
        let mut t = String::new();
        for (v, name, sign) in [(&self.b[..], 'x', 1), (&self.a[1..], 'y', -1)] {
            for (k, c) in v.iter().enumerate().filter(|c| !c.1.is_zero()) {
                let c = if sign < 0 { -c } else { c.clone() };
                let back = k + (sign < 0) as usize;
                let size = c.abs();
                t += if c.is_neg() { if t.is_empty() { "-" } else { " - " } } else if t.is_empty() { "" } else { " + " };
                if !size.is_one() { t += &decimal(&size); t.push(' ') }
                t += &if back == 0 { format!("{name}[n]") } else { format!("{name}[n-{back}]") };
            }
        }
        format!("y[n] = {t}")
    }
}
fn times(a: &[Rat], b: &[Rat]) -> Vec<Rat> {
    let mut r = vec![Rat::zero(); (a.len() + b.len()).saturating_sub(1)];
    for (i, x) in a.iter().enumerate() { for (j, y) in b.iter().enumerate() { r[i + j] = &r[i + j] + &(x * y) } }
    r
}
pub fn of(e: &Expr) -> Option<Filter> {
    let [what, about] = e.args_of("LinearSystem")? else { return None };
    if quod_area::forms::said(about, "variable").and_then(Expr::as_str) != Some("z") { return None }
    let numbers = |e: &Expr| e.args().iter().map(format::exact).collect::<Option<Vec<Rat>>>();
    match what.args() {
        [kind, over, under] if kind.as_str() == Some("transfer") => {
            let [over, under] = [over, under].map(|e| numbers(e.args().first()?));
            let (mut over, mut under) = (over?, under?);
            while under.len() > 1 && under[0].is_zero() { under.remove(0); }
            while over.len() > 1 && over[0].is_zero() { over.remove(0); }
            // More zeros than poles would need values that have not come yet
            let late = under.len().checked_sub(over.len())?;
            over.splice(0..0, vec![Rat::zero(); late]);
            Filter::new(over, under)
        }
        [kind, parts] if kind.as_str() == Some("sections") => {
            let (mut b, mut a) = (vec![Rat::one()], vec![Rat::one()]);
            for p in parts.args() {
                let v = numbers(p).filter(|v| v.len() == 6)?;
                b = times(&b, &v[..3]);
                a = times(&a, &v[3..]);
            }
            Filter::new(b, a)
        }
        _ => None,
    }
}
pub fn is(e: &Expr) -> bool {
    of(e).is_some()
}
pub fn said(e: &Expr) -> String {
    of(e).map_or_else(|| e.to_string(), |f| f.text())
}
fn list(t: &str) -> Option<Vec<Rat>> {
    let t = t.trim().trim_start_matches(['{', '[', '(']).trim_end_matches(['}', ']', ')']);
    let v = if t.contains(',') { t.split(',').collect::<Vec<_>>() } else { t.split_whitespace().collect() };
    v.into_iter().map(|x| unit::exact(x.trim())?.as_rat()).collect()
}
/// `y[n] = 0.5 x[n] + 0.9 y[n-1]`, `b = {0.2, 0.3}, a = {1, -0.5}`, `fir {0.25, 0.5, 0.25}`
pub fn read(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace('\u{2212}', "-");
    let t = ["the ", "a ", "filter ", "digital filter ", "iir filter ", "difference equation "].iter().fold(low.as_str(), |t, w| t.strip_prefix(w).unwrap_or(t));
    if let Some(r) = ["fir filter", "fir", "h =", "coefficients"].iter().find_map(|w| t.strip_prefix(w)) {
        return Filter::new(list(r.trim_start_matches([' ', ':', '=']))?, vec![Rat::one()]).map(|f| f.expr());
    }
    if let Some(r) = t.strip_prefix("moving average") {
        // "of 8 values" is all that it takes: eight coefficients of 1/8
        let r = r.trim_start_matches([' ', ':', '=']).trim_start_matches("of ").trim_start_matches("over ");
        let n: Option<i64> = r.trim_end_matches(" values").trim_end_matches(" samples").trim_end_matches(" points").parse().ok().filter(|n| (2..=64).contains(n));
        let b = match n { Some(n) => vec![Rat::frac(1, n); n as usize], None => list(r)? };
        return Filter::new(b, vec![Rat::one()]).map(|f| f.expr());
    }
    if let Some(r) = t.strip_prefix('b').map(|r| r.trim_start()).and_then(|r| r.strip_prefix(['=', ':'])) {
        let k = r.char_indices().find(|(k, c)| *c == 'a' && r[k + 1..].trim_start().starts_with(['=', ':']))?.0;
        let b = r[..k].trim().trim_end_matches("and").trim().trim_end_matches([',', ';']);
        return Filter::new(list(b)?, list(r[k + 1..].trim_start().trim_start_matches(['=', ':']))?).map(|f| f.expr());
    }
    rule_of(t).map(|f| f.expr())
}
/// The terms of `y[n] = ...`: a number, perhaps `*`, and x or y with how many steps it lies back.
fn rule_of(t: &str) -> Option<Filter> {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect::<String>().replace(['(', '{'], "[").replace([')', '}'], "]");
    // The right side alone says it all: 0.5 x[n] + 0.9 y[n-1]
    let r = t.strip_prefix("y[n]=").or(Some(&*t).filter(|t| t.contains("x[n")))?;
    let (mut b, mut a, mut r) = (vec![Rat::zero()], vec![Rat::one()], r);
    while !r.is_empty() {
        let minus = r.starts_with('-');
        r = r.trim_start_matches(['+', '-']);
        let at = r.find(['x', 'y'])?;
        let c = r[..at].trim_end_matches('*');
        let c = if c.is_empty() { Rat::one() } else { unit::exact(c)?.as_rat()? };
        let c = if minus { -c } else { c };
        let own = r[at..].starts_with('y');
        let inner = r[at + 1..].strip_prefix("[n")?;
        let end = inner.find(']')?;
        let back = if end == 0 { 0 } else { inner[..end].strip_prefix('-')?.parse::<usize>().ok()? };
        if back > MOST || own && back == 0 { return None }
        let v = if own { &mut a } else { &mut b };
        if v.len() <= back { v.resize(back + 1, Rat::zero()) }
        v[back] = if own { &v[back] - &c } else { &v[back] + &c };
        r = &inner[end + 1..];
        // 0.5 x[n]/2 is not read
        if !r.is_empty() && !r.starts_with(['+', '-']) { return None }
    }
    Filter::new(b, a)
}
fn filter(cx: &Cx, e: &Expr) -> R<Filter> {
    match of(e) { Some(f) => Ok(f), None => cx.refuse(No::Input, "A filter is written as y[n] = 0.5 x[n] + 0.9 y[n-1], or as b = {0.2, 0.3}, a = {1, -0.5}") }
}
/// All poles inside the unit circle, by the test of Schur and Cohn: each step takes one power away.
fn stable(a: &[Rat]) -> bool {
    let mut p = a.to_vec();
    while p.len() > 1 {
        let k = &p[p.len() - 1] / &p[0];
        if k.abs() >= Rat::one() { return false }
        let q: Vec<Rat> = p.iter().rev().cloned().collect();
        p = p.iter().zip(&q).map(|(x, y)| x - &(&k * y)).collect();
        p.pop();
    }
    true
}

// ---------- the bound ----------
/// Sums over the absolute answer to a single 1: of the whole filter, and of its feedback alone, which is what an error of
/// rounding goes through. Upper ends of both, and the answer itself for as long as it counts.
struct Sums { whole: Rat, back: Rat, answer: Vec<f64> }
/// Let g be what the feedback does to a single 1, so that a * g = 1. A finite list G is taken for g, in whole multiples of
/// 2^-60, and a * G - 1 = c is worked out exactly. Then g (1 + c) = G, so the sum of |g| is at most the sum of |G| through
/// 1 - |c|, provided that |c| < 1. The end that G leaves out is in c, so nothing is left to trust.
fn sums(cx: &Cx, f: &Filter) -> R<Sums> {
    let a: Vec<f64> = f.a.iter().map(Rat::to_f64).collect();
    let n = a.len() - 1;
    let (mut g, mut quiet) = (vec![1.0f64], 0);
    while n > 0 && quiet <= n {
        let k = g.len();
        if k > 20_000 { return cx.refuse(No::Unsupported, "This filter hardly dies away, and a bound for it would take too long. Its poles lie almost on the edge of stability") }
        let v = -(1..=n.min(k)).map(|j| a[j] * g[k - j]).sum::<f64>();
        quiet = if v.abs() < 1e-15 { quiet + 1 } else { 0 };
        g.push(v);
    }
    cx.spend((40 * g.len() * (f.a.len() + f.b.len())) as u64)?;
    let grain = Int::from(1i64).shl(60);
    let wide: Vec<Int> = g.iter().map(|x| Rat::from_f64(x * 2f64.powi(60)).map_or_else(Int::default, |r| r.floor())).collect();
    // Coefficients over one denominator, so that everything is whole
    let through = |v: &[Rat]| {
        let d = v.iter().fold(Int::from(1i64), |d, x| d.lcm(x.den()));
        let v: Vec<Int> = v.iter().map(|x| &(&d / x.den()) * x.num()).collect();
        let r: Vec<Int> = (0..wide.len() + v.len() - 1).map(|k| (0..v.len()).filter(|j| *j <= k && k - j < wide.len()).fold(Int::default(), |s, j| &s + &(&v[j] * &wide[k - j]))).collect();
        (r, &d * &grain)
    };
    let total = |v: &[Int], d: &Int| Rat::new(v.iter().fold(Int::default(), |s, x| &s + &x.abs()), d.clone());
    let (mut c, d) = through(&f.a);
    c[0] = &c[0] - &d;
    let off = total(&c, &d);
    if off >= Rat::one() { return cx.refuse(No::Unsupported, "The answer of this filter to a single value could not be bounded: its poles lie too near to the edge of stability") }
    let more = (&Rat::one() - &off).recip();
    let (h, d) = through(&f.b);
    let answer = h.iter().map(|x| Rat::new(x.clone(), d.clone()).to_f64()).collect();
    Ok(Sums { whole: &total(&h, &d) * &more, back: &total(&wide, &grain) * &more, answer })
}
/// The filter as a processor runs it: exact products, their sum rounded once to the grid of the output.
fn run(f: &Filter, x: &[Rat], step: &Rat) -> Vec<Rat> {
    let mut y: Vec<Rat> = vec![];
    for n in 0..x.len() {
        let mut v = Rat::zero();
        for (k, b) in f.b.iter().enumerate().take(n + 1).filter(|b| !b.1.is_zero()) { v = &v + &(b * &x[n - k]) }
        for (k, a) in f.a.iter().enumerate().take(n + 1).skip(1).filter(|a| !a.1.is_zero()) { v = &v - &(a * &y[n - k]) }
        y.push(&Rat::from(round(&(&v / step), "nearest").unwrap_or_default()) * step);
    }
    y
}
/// The input that drives the output furthest: the largest value each time, with the sign that adds up.
fn worst(s: &Sums, most: &Rat, up: bool) -> Vec<Rat> {
    let all: f64 = s.answer.iter().map(|x| x.abs()).sum();
    let mut left = all;
    let n = s.answer.iter().position(|x| { left -= x.abs(); left < 1e-4 * all }).map_or(s.answer.len(), |k| k + 1).min(400);
    s.answer[..n].iter().rev().map(|x| if (*x < 0.0) == up { -most } else { most.clone() }).collect()
}
struct Case { f: Filter, w: Format, most: Rat, s: Sums, bound: Rat, input: Vec<Rat>, output: Vec<Rat>, peak: Rat }
fn case(cx: &mut Cx, a: &[Expr]) -> R<Option<Case>> {
    let (f, w, most) = (filter(cx, &a[0])?, kept(cx, &a[1])?, number(cx, &a[2])?);
    if !(most > Rat::zero()) { return cx.refuse(No::Input, "The input has to have a size above 0") }
    if !stable(&f.a) { return Ok(None) }
    let s = sums(cx, &f)?;
    let half = &w.step() * &Rat::frac(1, 2);
    // A filter without feedback rounds each result once, and that error goes nowhere else
    let bound = &(&s.whole * &most) + &(&s.back * &half);
    // Every output is a value of the format, so what lies between two of them does not count
    let bound = w.value(&(&bound / &w.step()).floor());
    cx.spend(400_000)?;
    let mut best: Option<(Vec<Rat>, Vec<Rat>, Rat)> = None;
    for up in [false, true] {
        let x = worst(&s, &most, up);
        let y = run(&f, &x, &w.step());
        let peak = y.iter().max_by_key(|v| v.abs()).cloned().unwrap_or_else(Rat::zero);
        if best.as_ref().is_none_or(|b| !inside(&w, &b.2) < !inside(&w, &peak) || peak.abs() > b.2.abs()) { best = Some((x, y, peak)) }
    }
    let Some((input, output, peak)) = best else { return Ok(None) };
    Ok(Some(Case { f, w, most, s, bound, input, output, peak }))
}
fn inside(w: &Format, v: &Rat) -> bool {
    let [lo, hi] = w.range();
    *v >= lo && *v <= hi
}
const GROWS: &str = "The filter is not stable: a pole lies on or outside the unit circle, so its output can grow without end and overflows every word";
pub fn overflow(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(c) = case(cx, a)? else { return findings("FilterOverflow", a, GROWS.into(), vec![rule("Never overflows", Expr::bool(false)), rule("Stable", Expr::bool(false))]) };
    let [lo, hi] = c.w.range();
    // What comes out can have both signs, whatever the input, so the narrower side counts
    let limit = if -&lo < hi { -&lo } else { hi.clone() };
    let safe = c.bound <= limit;
    let hit = !inside(&c.w, &c.peak);
    if !c.w.signed { cx.note("The word has no sign, and what comes out of a filter can be below 0") }
    let up = |r: &Rat| shown(r, true);
    let input = format!("an input between -{m} and {m}", m = decimal(&c.most));
    let says = if safe { format!("Never overflows: for {input} the output stays within {}, and {} reaches {}", up(&c.bound), c.w.name(), decimal(&hi)) }
        else if hit { format!("Can overflow: {input} can drive the output to {}, and {} ends at {}", shown(&c.peak, false), c.w.name(), decimal(if c.peak.is_neg() { &lo } else { &hi })) }
        else { format!("Not settled: for {input} the output stays within {}, which is more than {} holds, but the worst input found reaches only {}", up(&c.bound), c.w.name(), shown(&c.peak, false)) };
    cx.rests_on(quod_area::Basis::Certified);
    cx.note(say!("The rule is {t}, with these coefficients taken as they are and the sum of the products rounded once, to the nearest value of {f}. The sum itself needs a longer register", t = c.f.text(), f = c.w.name()));
    cx.note("The bound is a proof, counted in fractions: the largest input times the sum of the absolute answer to a single 1, and the rounding errors on top. It is safe, and may be a little more than what can happen");
    let mut v = vec![rule("Never overflows", if safe { Expr::bool(true) } else if hit { Expr::bool(false) } else { Expr::str("not settled") }), row("Output at most (proved)", up(&c.bound)), row("Worst found", format!("{}, after {} values", shown(&c.peak, false), c.input.len())), row("Gain in the worst case", up(&c.s.whole)), row("Rounding adds at most", format!("{} steps", up(&(&c.s.back * &Rat::frac(1, 2)))))];
    if !safe {
        // Halving the input until the bound fits, with the rounding errors that stay
        let shift = (1..=64i64).find(|k| &(&(&c.s.whole * &c.most) * &format::two(-*k)) + &(&c.s.back * &(&c.w.step() * &Rat::frac(1, 2))) <= limit);
        if let Some(k) = shift { v.push(row("Safe if the input is shifted right by", if k == 1 { "1 bit".to_string() } else { format!("{k} bits") })) }
        let frac = (-64..c.w.frac).rev().map(|frac| Format { frac, signed: true, ..c.w }).find(|w| &(&c.s.whole * &c.most) + &(&c.s.back * &(&w.step() * &Rat::frac(1, 2))) <= w.range()[1]);
        if let Some(w) = frac { v.push(row("Or with the output in", w.name())) }
    }
    findings("FilterOverflow", a, says, v)
}
/// Six digits, rounded away from 0 for a bound so that it stays one.
fn shown(r: &Rat, up: bool) -> String {
    let digits = (5 - r.to_f64().abs().max(1e-30).log10().floor() as i64).clamp(0, 30) as u64;
    let ten = Rat::from(Int::from(10i64).pow(digits));
    let n = &r.abs() * &ten;
    let n = if up { -(-n).floor() } else { (&n + &Rat::frac(1, 2)).floor() };
    let v = &Rat::from(n) / &ten;
    decimal(&if r.is_neg() { -v } else { v })
}
pub fn overflow_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(c) = case(cx, a)? else { return cx.refuse(No::Undefined, GROWS) };
    let [lo, hi] = c.w.range().map(|r| r.to_f64());
    let y: Vec<f64> = c.output.iter().map(Rat::to_f64).collect();
    let n = y.len() as f64;
    let top = [hi, -lo, c.most.to_f64(), c.peak.to_f64().abs()].into_iter().fold(0.0, f64::max) * 1.15;
    let mut p = Picture::new([-0.03 * n - 0.5, 1.03 * n], [-top, top]).option("axes", Expr::bool(true)).option("stretch", Expr::bool(true));
    for (v, t) in [(hi, "largest"), (lo, "smallest")] { p = p.line([[0.0, v], [n, v]], "bad", 1.5).text([0.99 * n, v + 0.05 * top], format!("{t} {}", c.w.name()), "bad", -1) }
    let stairs = |v: &[f64]| v.iter().enumerate().flat_map(|(k, y)| [[k as f64, *y], [k as f64 + 1.0, *y]]).collect::<Vec<_>>();
    p = p.line(stairs(&c.input.iter().map(Rat::to_f64).collect::<Vec<_>>()), "series2", 1.0).line(stairs(&y), "series1", 2.5);
    let says = if inside(&c.w, &c.peak) { "It stays inside" } else { "It leaves the range" };
    Ok(Out::Done(p.say(say!("The worst input found, thin, and what the filter makes of it, thick: up to {v}. {says}: {f} goes from {lo} to {hi}", v = shown(&c.peak, false), says, f = c.w.name(), lo = decimal(&c.w.range()[0]), hi = decimal(&c.w.range()[1]))).done()))
}

// ---------- rounded coefficients ----------
/// How large the largest pole is, for people to see; stability itself is decided in fractions.
fn radius(a: &[Rat]) -> f64 {
    let a: Vec<f64> = a.iter().map(Rat::to_f64).collect();
    let n = a.len() - 1;
    if n == 0 { return 0.0 }
    if n == 1 { return a[1].abs() }
    if n == 2 {
        let d = a[1] * a[1] / 4.0 - a[2];
        return if d < 0.0 { a[2].sqrt() } else { a[1].abs() / 2.0 + d.sqrt() };
    }
    // All zeros at once, by Weierstrass and Durand
    let mul = |x: [f64; 2], y: [f64; 2]| [x[0] * y[0] - x[1] * y[1], x[0] * y[1] + x[1] * y[0]];
    let mut z: Vec<[f64; 2]> = (0..n).map(|k| { let t = 0.4 + std::f64::consts::TAU * k as f64 / n as f64; [0.9 * t.cos(), 0.9 * t.sin()] }).collect();
    for _ in 0..500 {
        for k in 0..n {
            let p = a.iter().fold([0.0, 0.0], |s, c| { let s = mul(s, z[k]); [s[0] + c, s[1]] });
            let q = (0..n).filter(|j| *j != k).fold([1.0, 0.0], |s, j| mul(s, [z[k][0] - z[j][0], z[k][1] - z[j][1]]));
            let d = q[0] * q[0] + q[1] * q[1];
            if d > 0.0 { let s = mul(p, [q[0] / d, -q[1] / d]); z[k] = [z[k][0] - s[0], z[k][1] - s[1]] }
        }
    }
    z.iter().map(|z| z[0].hypot(z[1])).fold(0.0, f64::max)
}
fn gain(f: &Filter, w: f64) -> f64 {
    let at = |v: &[Rat]| { let (c, s) = v.iter().enumerate().fold((0.0, 0.0), |(c, s), (k, x)| (c + x.to_f64() * (w * k as f64).cos(), s - x.to_f64() * (w * k as f64).sin())); c.hypot(s) };
    at(&f.b) / at(&f.a)
}
fn rounded(cx: &Cx, f: &Filter, w: &Format) -> R<Filter> {
    let one = |x: &Rat| {
        let n = round(&(x / &w.step()), "nearest").unwrap_or_default();
        if w.holds(&n) { return Ok(w.value(&n)) }
        let all: Vec<&Rat> = f.b.iter().chain(&f.a[1..]).collect();
        let (lo, hi) = (all.iter().min().map_or_else(Rat::zero, |x| (*x).clone()), all.iter().max().map_or_else(Rat::zero, |x| (*x).clone()));
        let better = fitting(&lo, &hi, w.bits, true).map_or(String::new(), |b| format!(". {} holds all of them", b.name()));
        cx.refuse(No::Undefined, say!("The coefficient {x} does not fit into {w}{better}", x = decimal(x), w = w.name(), better))
    };
    let b = f.b.iter().map(one).collect::<R<Vec<_>>>()?;
    // The 1 before y[n] is not stored
    let a = f.a[1..].iter().map(one).collect::<R<Vec<_>>>()?;
    if b.iter().all(Rat::is_zero) { return cx.refuse(No::Undefined, say!("All coefficients of the input are rounded to 0 in {w}, so nothing would come out", w = w.name())) }
    Ok(Filter { b, a: [Rat::one()].into_iter().chain(a).collect() })
}
pub fn coefficients(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, w) = (filter(cx, &a[0])?, kept(cx, &a[1])?);
    let r = rounded(cx, &f, &w)?;
    cx.spend(200_000)?;
    let most = f.b.iter().chain(&f.a).zip(r.b.iter().chain(&r.a)).map(|(x, y)| (x - y).abs()).max().unwrap_or_else(Rat::zero);
    let (before, after) = (stable(&f.a), stable(&r.a));
    let mut v = vec![rule("Stable before", Expr::bool(before)), rule("Stable after", Expr::bool(after))];
    if f.a.len() > 1 { v.push(row("Largest pole", format!("{} before, {} after", quod_area::forms::figure(radius(&f.a)), quod_area::forms::figure(radius(&r.a))))) }
    if before && after {
        let far = (0..=512).map(|k| std::f64::consts::PI * k as f64 / 512.0).map(|w| (w, gain(&f, w), gain(&r, w))).max_by(|x, y| (x.1 - x.2).abs().total_cmp(&(y.1 - y.2).abs()));
        v.push(row("Gain for a constant input", format!("{} before, {} after", figure4(gain(&f, 0.0)), figure4(gain(&r, 0.0)))));
        if let Some((at, x, y)) = far.filter(|_| !most.is_zero()) { v.push(row("Gain is off most", format!("{} instead of {}, at {} of the sampling rate", figure4(y), figure4(x), figure4(at / std::f64::consts::TAU)))) }
    }
    v.push(row("Largest error of a coefficient", decimal(&most)));
    v.push(row("Rule with rounded coefficients", r.text()));
    let says = match (before, after) {
        (true, true) if most.is_zero() => format!("All coefficients fit into {} without an error", w.name()),
        (true, true) => format!("Rounded to {} the filter stays stable, and no coefficient is off by more than {}", w.name(), decimal(&most)),
        (true, false) => format!("Rounded to {} the filter is no longer stable. It needs more bits after the point, or sections of the second order", w.name()),
        (false, _) => format!("The filter is not stable to begin with{}", if after { ", though its rounded form is" } else { "" }),
    };
    if !v.is_empty() && f.a.len() > 4 { cx.note("With so many poles in one rule small errors move them far. Sections of the second order, one behind the other, bear rounding much better") }
    findings("RoundedFilter", a, says, v)
}
fn figure4(x: f64) -> String {
    quod_area::forms::figure(x)
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, w) = (filter(cx, &a[0])?, kept(cx, &a[1])?);
    let r = rounded(cx, &f, &w)?;
    let mut rows = vec![["coefficient", "wanted", "stored", "hex", "value", "error"].map(String::from).to_vec()];
    for (name, x, y, from) in [("b", &f.b, &r.b, 0), ("a", &f.a, &r.a, 1)] {
        for (k, (x, y)) in x.iter().zip(y).enumerate().skip(from) {
            let n = (y / &w.step()).floor();
            rows.push(vec![format!("{name}{k}"), decimal(x), n.to_string(), w.hex(&n), decimal(y), decimal(&(y - x))]);
        }
    }
    cx.note("b belongs to the input. The rule subtracts a1 y[n-1] and so on, so the a have the opposite sign of the numbers in front of y in the rule");
    grid(rows)
}
/// Without input a rounded filter may go on by itself: rounding puts back what the feedback takes away.
pub fn cycle(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, w) = (filter(cx, &a[0])?, kept(cx, &a[1])?);
    if !stable(&f.a) { return cx.refuse(No::Undefined, GROWS) }
    let n = f.a.len() - 1;
    if n == 0 { return cx.refuse(No::Input, "Only a filter with feedback, one that uses its own output again, can go on by itself") }
    if n > 8 { return cx.refuse(No::Unsupported, "This is tried for filters of up to eight poles") }
    let step = w.step();
    let mut y = vec![w.range()[1].clone(); n];
    let mut seen = std::collections::HashMap::new();
    for t in 0..20_000usize {
        cx.spend(200)?;
        if let Some(from) = seen.insert(y.iter().map(|v| (v / &step).floor()).collect::<Vec<Int>>(), t) {
            // Round the cycle once more, to see all of it
            let mut round_trip = vec![];
            for _ in from..t { round_trip.push(y[0].clone()); y = next(&f, &y, &step, &w) }
            let top = round_trip.iter().map(Rat::abs).max().unwrap_or_else(Rat::zero);
            cx.note(say!("Tried from one start: the last {n} outputs at {v}, the largest value of the word. Each new output is rounded to the nearest. Another start can end otherwise", n, v = decimal(&w.range()[1])));
            let says = if top.is_zero() { format!("It dies away: after {from} values the output is 0 and stays so") } else if round_trip.len() == 1 { format!("It never reaches 0: after {from} values the output stands still at {}, {} steps", decimal(&round_trip[0]), &round_trip[0] / &step) } else { format!("It never comes to rest: after {from} values the output repeats every {} values and swings up to {}, {} steps", round_trip.len(), decimal(&top), &top / &step) };
            return findings("LimitCycle", a, says, vec![rule("Dies away", Expr::bool(top.is_zero())), rule("Length", Expr::from(round_trip.len() as i64)), row("Values", round_trip.iter().take(16).map(decimal).collect::<Vec<_>>().join(", ") + if round_trip.len() > 16 { ", ..." } else { "" }), row("Without rounding", "would die away, because the filter is stable")]);
        }
        y = next(&f, &y, &step, &w);
    }
    cx.refuse(No::Unsupported, "After 20,000 values it had neither died away nor repeated")
}
fn next(f: &Filter, y: &[Rat], step: &Rat, w: &Format) -> Vec<Rat> {
    let v = f.a[1..].iter().zip(y).fold(Rat::zero(), |s, (a, y)| &s - &(a * y));
    let v = w.value(&w.clamp(&round(&(&v / step), "nearest").unwrap_or_default()));
    [v].into_iter().chain(y[..y.len() - 1].iter().cloned()).collect()
}
/// A controller by differences: u[n] = u[n-1] + q0 e[n] + q1 e[n-1] + q2 e[n-2].
pub fn controller(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = vec![];
    for e in &a[..3] { v.push(number(cx, e)?) }
    let t = match a[3].args_of("Quantity") { Some(_) => unit::base(&a[3]).and_then(|(v, _)| format::exact(&v)), None => format::exact(&a[3]) };
    let Some(t) = t.filter(|t| *t > Rat::zero()) else { return cx.refuse(No::Input, "The time between two values has to be above 0") };
    let w = kept(cx, &a[4])?;
    let [kp, ki, kd] = &v[..] else { return cx.refuse(No::Input, "A controller has three gains") };
    let (i, d) = (ki * &t, kd / &t);
    let q = [&(kp + &i) + &d, -(kp + &(&d * &Rat::from(2))), d];
    let mut r = vec![];
    for x in &q {
        let n = round(&(x / &w.step()), "nearest").unwrap_or_default();
        if !w.holds(&n) {
            let (lo, hi) = (q.iter().min().cloned().unwrap_or_else(Rat::zero), q.iter().max().cloned().unwrap_or_else(Rat::zero));
            let better = fitting(&lo, &hi, w.bits, true).map_or(String::new(), |b| format!(". {} holds all three", b.name()));
            return cx.refuse(No::Undefined, say!("The number {x} of the rule does not fit into {w}{better}", x = decimal(x), w = w.name(), better));
        }
        r.push(w.value(&n));
    }
    // Back from the rounded numbers to the gains that they stand for
    let real = [-(&r[1] + &(&r[2] * &Rat::from(2))), &(&(&r[0] + &r[1]) + &r[2]) / &t, &r[2] * &t];
    let off = |x: &Rat, y: &Rat| if x.is_zero() { if y.is_zero() { "exact".to_string() } else { "should be 0".into() } } else if x == y { "exact".into() } else { format!("{} % off", figure(&(&(&(y - x) / x).abs() * &Rat::from(100)))) };
    let mut more = vec![row("Rule", "u[n] = u[n-1] + q0 e[n] + q1 e[n-1] + q2 e[n-2]")];
    for (k, (x, y)) in q.iter().zip(&r).enumerate() { more.push(row(["q0", "q1", "q2"][k], format!("{} becomes {}, stored as {}", decimal(x), decimal(y), (y / &w.step()).floor()))) }
    for (k, (x, y)) in [kp, ki, kd].into_iter().zip(&real).enumerate() { more.push(row(["Kp in fact", "Ki in fact", "Kd in fact"][k], format!("{} instead of {}: {}", shown(y, false), decimal(x), off(x, y)))) }
    cx.note("The integral is a sum over the steps, and the derivative a difference of two values (backward Euler). Other forms of the rule have other numbers");
    let lost = !ki.is_zero() && (real[1].is_zero() || (&(&real[1] - ki) / ki).abs() > Rat::frac(1, 10));
    let says = if lost { format!("In {} the integral part suffers: Ki is {} instead of {}. It is the small difference of large numbers, so it needs more bits after the point", w.name(), shown(&real[1], false), decimal(ki)) } else { format!("In {} the controller works with Kp = {}, Ki = {} and Kd = {}", w.name(), shown(&real[0], false), shown(&real[1], false), shown(&real[2], false)) };
    findings("RoundedController", a, says, more)
}
