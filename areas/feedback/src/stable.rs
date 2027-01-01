//! Is it stable, and for which gains? Counted in fractions: no zero of a polynomial has to be found for that.
use crate::plant::{self, decimal, flat, formula, need, whole, Given, Plant};
use crate::poly::{self, add, common, degree, divide, int, mul, scale, sides, slope, Sides, Zeros, P};
use quod_area::forms::figure;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Rat, C64};

pub fn rule(k: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(k), v])
}
pub fn findings(call: &str, a: &[Expr], says: String, more: Vec<Expr>) -> Out {
    Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call(call, a.to_vec())]), Expr::list([rule("Says", Expr::str(says))].into_iter().chain(more).collect())]))
}
/// z = (1 + w)/(1 - w) takes the inside of the unit circle to the left half of the plane. Zeros at z = -1 go to infinity,
/// so the power falls; they lie on the circle.
fn from_steps(p: &P) -> P {
    let n = degree(p);
    let (up, down) = (vec![int(1), int(1)], vec![int(1), int(-1)]);
    let power = |b: &P, k: usize| (0..k).fold(vec![Rat::one()], |r, _| mul(&r, b));
    (0..=n).fold(vec![], |s, k| add(&s, &scale(&mul(&power(&up, k), &power(&down, n - k)), &p[k])))
}
/// Where the poles lie, for s and for z, counted in fractions.
pub fn places(p: &P, var: char) -> Sides {
    if var == 's' { return sides(p) }
    let w = from_steps(p);
    let lost = degree(p) - degree(&w);
    let mut s = sides(&w);
    s.on += lost;
    s.twice |= lost > 1;
    s
}
pub fn stable(s: &Sides) -> bool {
    s.on == 0 && s.right == 0
}
/// The zeros of a polynomial: fractions and square roots as they are, the others as machine numbers.
pub fn zeros(p: &P) -> Vec<Expr> {
    let mut rest = p.clone();
    let mut out = vec![];
    for (a, b) in Zeros::new(p).all() {
        if a != b { continue }
        let f = vec![-&a, Rat::one()];
        while rest.len() > 1 { let (q, r) = divide(&rest, &f); if !r.is_empty() { break } rest = q; out.push((a.to_f64(), 0.0, Expr::rat(a.clone()))) }
    }
    let one = divide(&rest, &common(&rest, &slope(&rest))).0;
    if degree(&one) == 2 {
        let q = poly::monic(&one);
        let (h, c) = (&q[1] * &Rat::frac(-1, 2), &q[0]);
        let d = &(&h * &h) - c;
        let r = d.abs().to_f64().sqrt();
        for _ in 0..degree(&rest) / 2 {
            for s in [1i64, -1] {
                let root = Expr::call("Times", vec![whole(s), Expr::call("Sqrt", vec![Expr::rat(d.clone())])]);
                let (x, y) = if d.is_neg() { (h.to_f64(), r * s as f64) } else { (h.to_f64() + r * s as f64, 0.0) };
                out.push((x, y, Expr::call("Plus", vec![Expr::rat(h.clone()), root])));
            }
        }
    } else if degree(&rest) > 0 {
        for z in poly::roots(&rest) { out.push((z.re, z.im, complex(z))) }
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1)));
    out.into_iter().map(|x| x.2).collect()
}
fn short(x: f64) -> f64 {
    format!("{x:.9e}").parse().unwrap_or(x)
}
fn complex(z: C64) -> Expr {
    if z.im == 0.0 { return Expr::real(short(z.re)) }
    let i = Expr::call("Times", vec![Expr::real(short(z.im)), Expr::sym("I")]);
    if z.re == 0.0 { i } else { Expr::call("Plus", vec![Expr::real(short(z.re)), i]) }
}
/// `-1 ± 2i, -5` for a sentence
pub fn listed(p: &P) -> String {
    let z = poly::roots(p);
    let v: Vec<String> = z.iter().filter(|z| z.im >= 0.0).map(|z| if z.im == 0.0 { figure(z.re) } else if z.re == 0.0 { format!("\u{b1}{}i", figure(z.im)) } else { format!("{} \u{b1} {}i", figure(z.re), figure(z.im)) }).collect();
    v.join(", ")
}
fn worked(cx: &mut Cx, p: &P) {
    if Zeros::new(p).all().iter().all(|z| z.0 == z.1) && Zeros::new(p).count() as usize == degree(&divide(p, &common(p, &slope(p))).0) || degree(&divide(p, &common(p, &slope(p))).0) < 3 { return }
    cx.rests_on(Basis::Machine);
}
pub fn poles(cx: &mut Cx, a: &[Expr]) -> R {
    let g = need(cx, &a[0])?;
    cancelled(cx, &g);
    if degree(&g.den) == 0 { cx.note("There is no pole: what comes out follows at once"); }
    worked(cx, &g.den);
    Ok(Out::Eval(Expr::list(zeros(&g.den))))
}
pub fn nulls(cx: &mut Cx, a: &[Expr]) -> R {
    let g = need(cx, &a[0])?;
    cancelled(cx, &g);
    worked(cx, &g.num);
    Ok(Out::Eval(Expr::list(zeros(&g.num))))
}
/// A pole and a zero in the same place: named, with what that means.
pub fn cancelled(cx: &mut Cx, g: &Given) -> P {
    let c = common(&g.num, &g.den);
    if c.len() > 1 {
        let at = listed(&c);
        if stable(&places(&c, g.var)) { cx.note(say!("A pole and a zero cancel each other at {at}. That movement inside dies away, but it does not show in what comes out", at)) }
        else { cx.note(say!("A pole and a zero cancel each other at {at}, and this pole does not die away. What comes out looks harmless on paper, but inside something grows or stays for ever, and the smallest error brings it out: never build a loop that relies on this", at)) }
    }
    c
}
pub fn check(cx: &mut Cx, a: &[Expr]) -> R {
    let g = need(cx, &a[0])?;
    judged(cx, "StableSystem", a, g)
}
pub fn judged(cx: &mut Cx, call: &str, a: &[Expr], mut g: Given) -> R {
    // A polynomial alone is what stands below the line of a closed loop
    if degree(&g.den) == 0 { cx.note("A polynomial alone is taken as what stands below the fraction line: the question is where its zeros lie"); g.den = std::mem::replace(&mut g.num, vec![Rat::one()]); }
    let s = places(&g.den, g.var);
    let c = common(&g.num, &g.den);
    let outside = places(&divide(&g.den, &c).0, g.var);
    let (good, bad) = if g.var == 's' { ("in the left half of the plane", "in the right half of the plane") } else { ("inside the unit circle", "outside the unit circle") };
    let n = degree(&g.den);
    let all = listed(&g.den);
    let says = if stable(&s) { if n == 0 { "Stable: there is no pole at all".to_string() } else { format!("Stable: {} {good}", if n == 1 { "its pole lies".into() } else { format!("all {n} poles lie") }) } }
        else if n == 1 && s.right > 0 { format!("Not stable: its pole lies {bad}, so what comes out grows without end") }
        else if s.right > 0 { format!("Not stable: {} of {n} poles {} {bad}, so what comes out grows without end", s.right, if s.right == 1 { "lies" } else { "lie" }) }
        else if s.twice { "Not stable: a pole on the edge counts more than once, so what comes out grows without end".into() }
        else { format!("On the edge, and so not stable: {} of {n} poles {} on the edge and none beyond it. It goes on swinging or drifting and never comes to rest", s.on, if s.on == 1 { "lies" } else { "lie" }) };
    let mut more = vec![rule("Stable", Expr::bool(stable(&s))), rule("Poles", Expr::str(all))];
    if c.len() > 1 {
        cancelled(cx, &g);
        if stable(&outside) != stable(&s) { more.push(rule("Stable from outside", Expr::bool(stable(&outside)))) }
    }
    cx.note("Whether it is stable was counted in fractions, by Routh, and does not depend on the rounded poles");
    Ok(findings(call, a, says, more))
}

// ---------- the table of Routh ----------

/// The rows as they are taught; where a first number is 0 the table stops and says so.
fn table(p: &P) -> (Vec<Vec<Rat>>, Option<usize>) {
    let n = degree(p);
    let take = |from: usize| -> Vec<Rat> { (0..=n / 2).map(|j| from.checked_sub(2 * j).map_or_else(Rat::zero, |k| p[k].clone())).collect() };
    let mut t = vec![take(n)];
    if n > 0 { t.push(take(n - 1)) }
    while t.len() <= n {
        let (a, b) = (&t[t.len() - 2], &t[t.len() - 1]);
        if b[0].is_zero() { let k = t.len() - 1; return (t, Some(k)) }
        let z = Rat::zero();
        let r = (0..a.len()).map(|j| { let (x, y) = (a.get(j + 1).unwrap_or(&z), b.get(j + 1).unwrap_or(&z)); x - &(&(&a[0] * y) / &b[0]) }).collect();
        t.push(r);
    }
    let last = t.len() - 1;
    let end = t[last][0].is_zero().then_some(last);
    (t, end)
}
pub fn routh(cx: &mut Cx, a: &[Expr]) -> R {
    let g = need(cx, &a[0])?;
    let p = if degree(&g.den) == 0 { g.num.clone() } else { g.den.clone() };
    if g.var == 'z' { return cx.refuse(No::Input, "The table of Routh is for polynomials in s. For z ask whether the system is stable") }
    let n = degree(&p);
    let (t, stop) = table(&p);
    let s = sides(&p);
    let wide = n / 2 + 1;
    let rows = t.iter().enumerate().map(|(k, r)| Expr::list([Expr::str(match n - k { 0 => "1".into(), 1 => "s".into(), m => format!("s^{m}") })].into_iter().chain(r.iter().take(wide).map(|x| Expr::rat(x.clone()))).collect())).collect();
    match stop {
        Some(k) => cx.note(say!("The first number of row {k} is 0, so the usual table ends there: there are poles on the edge, or as many mirrored to the right as to the left. Counted another way: {right} on the right, {on} on the edge, {left} on the left", k = k + 1, right = s.right, on = s.on, left = s.left)),
        None => cx.note(say!("The first column changes its sign {k} times, and so many zeros lie in the right half of the plane. {end}", k = s.right, end = if stable(&s) { "It is stable" } else { "It is not stable" })),
    }
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list(rows)])))
}

// ---------- for which gains ----------

/// The polynomial under the line of the closed loop, whose coefficients are polynomials in the gain.
type B = plant::B;
fn with(b: &B, k: &Rat) -> P {
    poly::trim(b.iter().map(|c| poly::at(c, k)).collect())
}
/// The last but one determinant of Hurwitz: it is 0 wherever two zeros lie mirrored about the middle, as they do on the edge.
fn hurwitz(p: &[Rat]) -> Rat {
    let n = p.len() - 1;
    let m = n - 1;
    let mut a: Vec<Vec<Rat>> = (0..m).map(|i| (0..m).map(|j| (n + i + 1).checked_sub(2 * (j + 1)).filter(|k| *k <= n).map_or_else(Rat::zero, |k| p[k].clone())).collect()).collect();
    let mut d = Rat::one();
    for c in 0..m {
        let Some(r) = (c..m).find(|r| !a[*r][c].is_zero()) else { return Rat::zero() };
        if r != c { a.swap(r, c); d = -&d }
        d = &d * &a[c][c];
        for r in c + 1..m { if a[r][c].is_zero() { continue } let f = &a[r][c] / &a[c][c]; for k in c..m { a[r][k] = &a[r][k] - &(&f * &a[c][k]) } }
    }
    d
}
/// The polynomial of this degree through its values at 0, 1, 2, ...
fn through(v: &[Rat]) -> P {
    let mut d = v.to_vec();
    let mut out = vec![];
    let mut base: P = vec![Rat::one()];
    for k in 0..v.len() {
        out = add(&out, &scale(&base, &d[0]));
        d = d.windows(2).map(|w| &(&w[1] - &w[0]) * &Rat::frac(1, k as i64 + 1)).collect();
        base = mul(&base, &vec![int(-(k as i64)), Rat::one()]);
    }
    out
}
pub type Edge = (Rat, Rat);
/// The open ranges of the letter for which every zero lies on the left, exactly: between two neighbours of the places
/// where a zero can come to the edge nothing changes, so one value of each range decides.
pub fn ranges(p: &B) -> Vec<(Option<Edge>, Option<Edge>)> {
    let n = p.len() - 1;
    let deep = p.iter().map(|c| c.len()).max().unwrap_or(1);
    let mut edge = p[n].clone();
    if n > 0 {
        edge = mul(&edge, &p[0]);
        if n > 1 { let m = (n - 1) * (deep - 1) + 1; edge = mul(&edge, &through(&(0..m as i64).map(|k| hurwitz(&p.iter().map(|c| poly::at(c, &int(k))).collect::<Vec<_>>())).collect::<Vec<_>>())) }
    }
    if edge.is_empty() { return vec![] }
    let z = Zeros::new(&edge).all();
    let mut out: Vec<(Option<Edge>, Option<Edge>)> = vec![];
    for k in 0..=z.len() {
        let (a, b) = (k.checked_sub(1).map(|k| z[k].clone()), z.get(k).cloned());
        let x = match (&a, &b) { (None, None) => Rat::one(), (Some(a), None) => &a.1 + &Rat::one(), (None, Some(b)) => &b.0 - &Rat::one(), (Some(a), Some(b)) => poly::simplest(&(&(&(&a.1 * &int(3)) + &b.0) * &Rat::frac(1, 4)), &(&(&a.1 + &(&b.0 * &int(3))) * &Rat::frac(1, 4))) };
        let good = |x: &Rat| { let q = with(p, x); degree(&q) == n && stable(&sides(&q)) };
        if !good(&x) { continue }
        // Two ranges that only touch in a place that is good itself are one
        match out.last_mut() { Some(l) if l.1 == a && a.as_ref().is_some_and(|a| a.0 == a.1 && good(&a.0)) => l.1 = b, _ => out.push((a, b)) }
    }
    out
}
fn edge(e: &Edge) -> Expr {
    if e.0 == e.1 { Expr::rat(e.0.clone()) } else { Expr::real(short(e.0.to_f64())) }
}
fn edge_text(e: &Edge) -> String {
    if e.0 == e.1 { decimal(&e.0) } else { figure(e.0.to_f64()) }
}
/// How fast it swings where the last range ends: the zero on the edge.
fn swing(p: &B, e: &Edge) -> Option<f64> {
    let z = poly::roots(&with(p, &e.0));
    let far = z.iter().map(|z| poly::size(*z)).fold(0.0, f64::max);
    z.iter().filter(|z| z.im >= 0.0 && z.re.abs() < 1e-6 * far.max(1e-300)).map(|z| z.im).max_by(f64::total_cmp)
}
/// Below the line of the closed loop: denominator plus numerator. A polynomial with a letter is that already.
fn closed(cx: &mut Cx, p: &Plant) -> R<B> {
    let one: B = vec![vec![Rat::one()]];
    if p.var == 'z' { return cx.refuse(No::Unsupported, "For which gains a loop in z is stable is not worked out yet; ask with a number for the gain") }
    if p.den == one { cx.note("Taken as the polynomial below the line of the closed loop"); return Ok(p.num.clone()) }
    let z = vec![];
    cx.note("The loop is closed with what comes out subtracted from what is wanted: 1 + G(s) = 0 gives the poles");
    Ok((0..p.num.len().max(p.den.len())).map(|k| add(p.num.get(k).unwrap_or(&z), p.den.get(k).unwrap_or(&z))).collect())
}
fn few(cx: &Cx, p: &B) -> R<()> {
    if p.len() > 14 || p.iter().any(|c| c.len() > 4) { return cx.refuse(No::Unsupported, "This works up to the power 13 of s, and up to the third power of the letter") }
    cx.spend(20_000 * (p.len() * p.len()) as u64)
}
pub fn gains(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(p) = plant::open(&a[0]).filter(|p| p.letter.is_some()) else { return cx.refuse(No::Input, "Write the loop with a letter for the gain, such as K/(s(s+1)(s+5))") };
    let c = closed(cx, &p)?;
    few(cx, &c)?;
    let l = p.letter.clone().unwrap_or_default();
    let k = Expr::sym(&l);
    let v = ranges(&c);
    let call = |h: &str, a: Vec<Expr>| Expr::call(h, a);
    if v.is_empty() { cx.note(say!("There is no {k} for which it is stable: for every one a pole lies in the right half of the plane or on its edge", k = l.clone())); return Ok(Out::Done(Expr::bool(false))) }
    if v == [(None, None)] { cx.note(say!("It is stable for every {k}", k = l.clone())); return Ok(Out::Done(Expr::bool(true))) }
    let mut out = vec![];
    for (a, b) in &v {
        out.push(match (a, b) {
            (Some(a), Some(b)) => call("Less", vec![edge(a), k.clone(), edge(b)]),
            (Some(a), None) => call("Greater", vec![k.clone(), edge(a)]),
            (None, Some(b)) => call("Less", vec![k.clone(), edge(b)]),
            (None, None) => Expr::bool(true),
        });
        for e in [a, b].into_iter().flatten() {
            if e.0 != e.1 { cx.rests_on(Basis::Certified) }
            match swing(&c, e) {
                Some(w) if w > 0.0 => cx.note(say!("At {k} = {x} it swings for ever, with {w} rad/s or {f} Hz", k = l.clone(), x = edge_text(e), w = figure(w), f = figure(w / std::f64::consts::TAU))),
                Some(_) => cx.note(say!("At {k} = {x} a pole lies at 0", k = l.clone(), x = edge_text(e))),
                None => {}
            }
        }
    }
    cx.note("Between these values it is stable, at them and beyond not. Near an end it swings for a long time, so keep well inside");
    Ok(Out::Done(if out.len() == 1 { out.remove(0) } else { call("Or", out) }))
}
/// The gain from which the closed loop swings, and how fast: `None` if no gain above 0 does that.
pub fn critical(num: &P, den: &P) -> Option<(Edge, f64)> {
    let z = Rat::zero();
    let p: B = (0..num.len().max(den.len())).map(|k| poly::trim(vec![den.get(k).unwrap_or(&z).clone(), num.get(k).unwrap_or(&z).clone()])).collect();
    let e = ranges(&p).into_iter().find(|r| r.0.as_ref().is_none_or(|a| !a.1.is_neg() || a.1.is_zero() || a.0.is_neg()) && r.1.as_ref().is_some_and(|b| !b.0.is_neg() && !b.1.is_zero()))?.1?;
    let w = swing(&p, &e).filter(|w| *w > 0.0)?;
    Some((e, w))
}
pub fn ultimate(cx: &mut Cx, a: &[Expr]) -> R {
    let g = plant::in_time(cx, &a[0])?;
    if g.den.len() > 14 { return cx.refuse(No::Unsupported, "This works up to the power 13 of s") }
    cx.spend(20_000 * (g.den.len() * g.den.len()) as u64)?;
    cancelled(cx, &g);
    match critical(&g.num, &g.den) {
        Some((e, w)) => {
            cx.rests_on(Basis::Machine);
            cx.note("With this gain alone in the loop it swings for ever, neither growing nor dying away");
            Ok(Out::Done(Expr::list(vec![rule("critical gain", edge(&e)), rule("rad/s", Expr::real(short(w))), rule("period in s", Expr::real(short(std::f64::consts::TAU / w)))])))
        }
        None => cx.refuse(No::Undefined, "There is no gain above 0 at which this loop begins to swing: with a plain gain it stays stable, or it is never stable"),
    }
}

// ---------- systems put together ----------

fn made(p: Plant) -> R {
    Ok(Out::Done(p.told()))
}
fn pair(cx: &mut Cx, a: &[Expr]) -> R<(Given, Given)> {
    let (p, q) = (need(cx, &a[0])?, need(cx, &a[1])?);
    let still = |g: &Given| degree(&g.num) == 0 && degree(&g.den) == 0;
    if p.var != q.var && !still(&p) && !still(&q) || p.rate.is_some() && q.rate.is_some() && p.rate != q.rate { return cx.refuse(No::Input, "One of these runs in steps and the other one does not, or their steps differ. Bring both to the same form first") }
    Ok((p, q))
}
fn kind(p: &Given, q: &Given) -> (char, Option<Rat>) {
    (if p.var == 'z' || q.var == 'z' { 'z' } else { 's' }, p.rate.clone().or(q.rate.clone()))
}
pub fn series(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = pair(cx, a)?;
    let (v, r) = kind(&p, &q);
    let g = Given { num: mul(&p.num, &q.num), den: mul(&p.den, &q.den), var: v, rate: r.clone() };
    cancelled(cx, &g);
    made(Plant::of(g.num, g.den, v, r))
}
pub fn parallel(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = pair(cx, a)?;
    let (v, r) = kind(&p, &q);
    let g = common(&p.den, &q.den);
    let (x, y) = (divide(&q.den, &g).0, divide(&p.den, &g).0);
    let n = add(&mul(&p.num, &x), &mul(&q.num, &y));
    if n.is_empty() { return cx.refuse(No::Undefined, "These two cancel each other: nothing comes out") }
    made(Plant::of(n, mul(&p.den, &x), v, r))
}
/// G/(1 + G H), with what cancels between G and H still in it.
pub fn close(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = pair(cx, a)?;
    let (v, r) = kind(&p, &q);
    let (n, d) = (mul(&p.num, &q.den), add(&mul(&p.den, &q.den), &mul(&p.num, &q.num)));
    if d.is_empty() { return cx.refuse(No::Undefined, "1 + G is 0 here, so this loop has no answer") }
    let hidden = common(&p.num, &q.den);
    let other = common(&p.den, &q.num);
    let g = Given { num: mul(&hidden, &other), den: mul(&hidden, &other), var: v, rate: None };
    cancelled(cx, &g);
    cx.note(if stable(&places(&d, v)) { "The closed loop is stable" } else { "The closed loop is not stable" });
    made(Plant::of(n, d, v, r))
}
pub fn as_formula(cx: &mut Cx, a: &[Expr]) -> R {
    let g = need(cx, &a[0])?;
    let x = Expr::sym(&g.var.to_string());
    cancelled(cx, &g);
    Ok(Out::Eval(Expr::call("Times", vec![formula(&g.num, &x), Expr::call("Power", vec![formula(&g.den, &x), whole(-1)])])))
}
/// The letter is named beside it. A system with another letter has been read as something else.
pub fn model_in(cx: &mut Cx, a: &[Expr]) -> R {
    let own = crate::plant::open(&a[0]).map_or('s', |p| p.var);
    let steady = crate::plant::open(&a[0]).is_some_and(|p| p.num.len() < 2 && p.den.len() < 2);
    if !(a[1].is_sym(&own.to_string()) || steady && (a[1].is_sym("s") || a[1].is_sym("z"))) { return cx.refuse(No::Input, "The letter of a system is s, or z for one that runs in steps, and it is the one in its formula") }
    model(cx, &a[..1])
}
pub fn model(cx: &mut Cx, a: &[Expr]) -> R {
    match plant::open(&a[0]) { Some(p) => { if let Some((num, den)) = flat(&p.num).zip(flat(&p.den)) { if !num.is_empty() { cancelled(cx, &Given { num, den, var: p.var, rate: None }); } } made(p) } None => cx.refuse(No::Input, "Give a fraction of two polynomials in s or z, such as 1/(s^2+s+1)") }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Known from the table of Routh by hand, and each range tried on both sides of its ends.
    #[test]
    fn gains_are_exact() {
        for (t, want) in [("K/(s(s+1)(s+5))", "0..30"), ("K/(s^3+3s^2+3s+1)", "-1..8"), ("K(s+1)/(s(s-1)(s+6))", "7.5.."), ("K/((s-1)(s-2))", ""), ("K(s-1)/(s+2)", "-1..2"), ("s^4+2s^3+3s^2+K s+1", "0.7639..5.236")] {
            let p = plant::open(&plant::read_gain(t).unwrap()).unwrap();
            let z = vec![];
            let c: B = if p.den.len() == 1 { p.num.clone() } else { (0..p.num.len().max(p.den.len())).map(|k| add(p.num.get(k).unwrap_or(&z), p.den.get(k).unwrap_or(&z))).collect() };
            let r = ranges(&c);
            let text: Vec<String> = r.iter().map(|(a, b)| format!("{}..{}", a.as_ref().map_or(String::new(), edge_text), b.as_ref().map_or(String::new(), edge_text))).collect();
            assert_eq!(text.join(" "), want, "{t}");
            for (a, b) in &r { for (e, s) in [(a, -1i64), (b, 1)] { if let Some(e) = e { let x = (if s < 0 { &e.0 } else { &e.1 }) + &Rat::frac(s, 1000); assert!(!stable(&sides(&with(&c, &x))), "{t} at {x}") } } }
        }
    }
    #[test]
    fn steps_are_judged_by_the_circle() {
        let p = |v: &[(i64, i64)]| -> P { v.iter().fold(vec![Rat::one()], |q, (a, b)| mul(&q, &vec![Rat::frac(-a, *b), Rat::one()])) };
        assert!(stable(&places(&p(&[(1, 2), (-9, 10)]), 'z')));
        assert!(!stable(&places(&p(&[(1, 2), (-11, 10)]), 'z')) && !stable(&places(&p(&[(1, 2), (-1, 1)]), 'z')) && !stable(&places(&p(&[(1, 1)]), 'z')));
    }
}
