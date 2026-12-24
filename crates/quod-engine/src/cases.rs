//! Calculus of functions with cases: `If`, `Which`, `Piecewise`, `Abs`, `Sign`, `Max`, `Min`, `UnitStep`, `Boole`, and the steps
//! of `Floor`, `Mod` and their like.
//!
//! Between two neighbouring points where something changes, such a function is an ordinary formula. `pieces` finds these
//! points exactly, or says that it can't. Derivatives, integrals, limits and sums of the pieces are left to those who know
//! ordinary formulas; what is done here is the joints.
use crate::arith::*;
use crate::numeric;
use crate::simplify::*;
use crate::{diff, solve};
use quod_expr::{Expr, Node};
use quod_num::{work, Ball, Int, Rat};

/// The most pieces a range is cut into, and the most jumps of a step function that are looked for one by one.
const PIECES: usize = 2000;
/// Nothing here goes deeper into an expression than this.
const DEEP: usize = 400;

fn call(h: &str, a: Vec<Expr>) -> Expr {
    Expr::call(h, a)
}
fn head(t: &Expr) -> &'static str {
    t.head_sym().map_or("", |s| s.name())
}
fn stepping(h: &str) -> bool {
    matches!(h, "Floor" | "Ceiling" | "Round" | "IntegerPart" | "FractionalPart" | "Mod" | "Quotient")
}
fn choosing(h: &str) -> bool {
    matches!(h, "If" | "Which" | "Piecewise" | "Boole" | "UnitStep" | "Max" | "Min")
}
pub fn is_case(t: &Expr) -> bool {
    let (h, n) = (head(t), t.args().len());
    match h {
        "If" => n == 3,
        "Abs" | "Sign" | "Floor" | "Ceiling" | "Round" | "IntegerPart" | "FractionalPart" | "Boole" => n == 1,
        "Mod" | "Quotient" => n == 2,
        _ => choosing(h),
    }
}
/// Does the formula of `e` change with `x` at some points?
pub fn has(e: &Expr, x: &Expr) -> bool {
    e.any(&mut |t| is_case(t) && t.contains(x))
}
/// The same without `Abs` and `Sign`.
pub fn chooses(e: &Expr, x: &Expr) -> bool {
    e.any(&mut |t| (choosing(head(t)) || stepping(head(t))) && is_case(t) && t.contains(x))
}
/// Values with their conditions, and the value where none of them holds. `None` for a list that is not one of cases.
fn listed(t: &Expr) -> Option<(Vec<(Expr, Expr)>, Expr)> {
    let a = t.args();
    match head(t) {
        "If" if a.len() == 3 => Some((vec![(a[1].clone(), a[0].clone())], a[2].clone())),
        "Which" if a.len() % 2 == 0 => {
            let n = if a.len() >= 2 && a[a.len() - 2].is_sym("True") { a.len() - 2 } else { return None };
            Some((a[..n].chunks_exact(2).map(|c| (c[1].clone(), c[0].clone())).collect(), a[n + 1].clone()))
        }
        "Piecewise" if !a.is_empty() && a.len() <= 2 => {
            let v = a[0].args_of("List")?.iter().map(|c| match c.args_of("List") {
                Some([v, c]) => Some((v.clone(), c.clone())),
                _ => None,
            });
            Some((v.collect::<Option<_>>()?, a.get(1).cloned().unwrap_or(i(0))))
        }
        _ => None,
    }
}
/// The same cases with other values, in the form of `t`.
fn relisted(t: &Expr, v: Vec<Expr>, rest: Expr) -> Expr {
    let a = t.args();
    match head(t) {
        "If" => call("If", vec![a[0].clone(), v[0].clone(), rest]),
        "Which" => {
            let mut out: Vec<Expr> = v.into_iter().zip(a.chunks_exact(2)).flat_map(|(v, c)| [c[0].clone(), v]).collect();
            out.extend([s("True"), rest]);
            call("Which", out)
        }
        _ => write(v.into_iter().zip(a[0].args()).map(|(v, c)| (v, c.args()[1].clone())).collect(), rest),
    }
}
/// `Piecewise`, without cases that say what the rest says.
pub fn write(mut v: Vec<(Expr, Expr)>, rest: Expr) -> Expr {
    while v.last().is_some_and(|c| c.0 == rest) {
        v.pop();
    }
    if v.is_empty() { rest } else { call("Piecewise", vec![Expr::list(v.into_iter().map(|(v, c)| Expr::list(vec![v, c])).collect()), rest]) }
}

/// The branches of a list of cases, each with the condition under which it is the one that counts.
pub fn regions(t: &Expr) -> Option<Vec<(Expr, Expr)>> {
    let (v, rest) = listed(t)?;
    let mut before: Vec<Expr> = vec![];
    let mut out = vec![];
    for (v, c) in v.into_iter().chain([(rest, s("True"))]) {
        let mut all = before.clone();
        if !c.is_sym("True") {
            all.push(c.clone());
        }
        out.push((v, if all.len() == 1 { all.remove(0) } else { call("And", all) }));
        before.push(opposite(&c));
    }
    Some(out)
}
fn opposite(c: &Expr) -> Expr {
    let h = match head(c) {
        "Less" => "GreaterEqual",
        "LessEqual" => "Greater",
        "Greater" => "LessEqual",
        "GreaterEqual" => "Less",
        "Equal" => "Unequal",
        "Unequal" => "Equal",
        _ => return call("Not", vec![c.clone()]),
    };
    if c.args().len() == 2 { call(h, c.args().to_vec()) } else { call("Not", vec![c.clone()]) }
}
/// What is left of the condition `c` where it matters only while `when` holds: nothing if it always holds there.
pub fn within(c: &Expr, when: &Expr) -> Option<Expr> {
    let both = Some(call("Or", vec![c.clone(), opposite(when)]));
    let [x] = &c.variables()[..] else { return both };
    let broken = call("Boole", vec![call("And", vec![opposite(c), when.clone()])]);
    let (lo, hi) = whole_line();
    let Some(v) = pieces(&broken, x, &lo, &hi) else { return both };
    let at_joints: Option<Vec<Expr>> = v.windows(2).map(|w| resolve(&broken, &At(x, &w[0].to), 0)).collect();
    let Some(at_joints) = at_joints else { return both };
    if v.iter().map(|p| &p.f).chain(&at_joints).all(|b| b.is_int(0)) {
        return None;
    }
    // A single point is left out just as well without saying where it lies.
    if head(c) == "Unequal" { Some(c.clone()) } else { both }
}

// ---------- one place ----------
/// Where the cases are to be decided: at a point, all along a piece, or close to a limit.
pub trait Place {
    /// The sign that `g` has there, if it is certain.
    fn sign(&self, g: &Expr) -> Option<i32>;
    /// The greatest whole number not above `u`.
    fn floor(&self, u: &Expr) -> Option<Expr>;
}
/// At one value of the variable, put in exactly.
pub struct At<'a>(pub &'a Expr, pub &'a Expr);
impl Place for At<'_> {
    fn sign(&self, g: &Expr) -> Option<i32> {
        let v = simplify(&subst(g, self.0, self.1));
        if is_infinite(&v) {
            return if is_neg_infinity(&v) { Some(-1) } else { v.is_sym("Infinity").then_some(1) };
        }
        if v.variables().is_empty() { numeric::sign(&v) } else { None }
    }
    fn floor(&self, u: &Expr) -> Option<Expr> {
        Some(f("Floor", &simplify(&subst(u, self.0, self.1)))).filter(|n| n.as_int().is_some())
    }
}
/// Everywhere between two neighbouring points where something changes, so any point between them will do.
struct Inside<'a>(&'a Expr, Rat);
impl Inside<'_> {
    fn ball(&self, g: &Expr) -> Option<Ball> {
        numeric::ball(g, &[(self.0.clone(), Ball::rat(&self.1, 300))], 300)
    }
}
impl Place for Inside<'_> {
    fn sign(&self, g: &Expr) -> Option<i32> {
        if !g.contains(self.0) {
            return if g.variables().is_empty() { numeric::sign(g) } else { None };
        }
        match self.ball(g).and_then(|b| b.sign()) {
            Some(v) if v != 0 => Some(v),
            _ => numeric::at(g, self.0, self.1.to_f64()).filter(|v| v.abs() > 1e-9).map(|v| v.signum() as i32),
        }
    }
    fn floor(&self, u: &Expr) -> Option<Expr> {
        whole_in(&self.ball(u)?)
    }
}
/// Wherever the variables are within the balls given for them.
pub struct Within<'a>(pub &'a [(Expr, Ball)], pub usize);
impl Place for Within<'_> {
    fn sign(&self, g: &Expr) -> Option<i32> {
        numeric::ball(g, self.0, self.1)?.sign()
    }
    fn floor(&self, u: &Expr) -> Option<Expr> {
        whole_in(&numeric::ball(u, self.0, self.1)?)
    }
}
/// The floor of a number in the ball, if it is the same for all of them.
fn whole_in(b: &Ball) -> Option<Expr> {
    let one = Int::ONE.shl(b.p);
    let (lo, hi) = (Rat::new(b.lo(), one.clone()).floor(), Rat::new(b.hi(), one).floor());
    (lo == hi).then(|| Expr::int(lo))
}
/// For all large values of the variable.
pub struct Far<'a>(pub &'a Expr);
impl Place for Far<'_> {
    fn sign(&self, g: &Expr) -> Option<i32> {
        crate::series::sign_far(g, self.0)
    }
    fn floor(&self, u: &Expr) -> Option<Expr> {
        let l = if u.contains(self.0) { crate::series::at_infinity(u, self.0)? } else { u.clone() };
        if is_infinite(&l) {
            // What is cut off goes through everything from 0 to 1 again and again, just as this sine does.
            return Some(sub(u, &mul(&q(1, 2), &add(&i(1), &f("Sin", &mul(&sqrt(&i(2)), u))))));
        }
        let n = f("Floor", &l);
        n.as_int()?;
        let below = n == l && u.contains(self.0) && self.sign(&sub(u, &l))? < 0;
        Some(if below { sub(&n, &i(1)) } else { n })
    }
}
/// The truth of a condition made of comparisons.
fn holds(c: &Expr, at: &dyn Place, deep: usize) -> Option<bool> {
    let a = c.args();
    if deep > DEEP || !work::spend(20) {
        return None;
    }
    let chain = |fits: &dyn Fn(i32) -> bool| {
        let mut all = Some(true);
        for w in a.windows(2) {
            let (p, q) = (resolve(&w[0], at, deep + 1), resolve(&w[1], at, deep + 1));
            match p.zip(q).and_then(|(p, q)| at.sign(&sub(&p, &q))).map(fits) {
                Some(false) => return Some(false),
                Some(true) => {}
                None => all = None,
            }
        }
        all
    };
    match head(c) {
        "Less" => chain(&|v| v < 0),
        "LessEqual" => chain(&|v| v <= 0),
        "Greater" => chain(&|v| v > 0),
        "GreaterEqual" => chain(&|v| v >= 0),
        "Equal" => chain(&|v| v == 0),
        "Unequal" if a.len() == 2 => chain(&|v| v != 0),
        "Not" => holds(a.first()?, at, deep + 1).map(|b| !b),
        h @ ("And" | "Or") => {
            // One that settles the matter is enough, whatever the others are.
            let v: Vec<Option<bool>> = a.iter().map(|t| holds(t, at, deep + 1)).collect();
            let settles = h == "Or";
            if v.contains(&Some(settles)) { Some(settles) } else { v.into_iter().collect::<Option<Vec<_>>>().map(|_| !settles) }
        }
        _ if c.is_sym("True") => Some(true),
        _ if c.is_sym("False") => Some(false),
        _ => None,
    }
}
/// `e` with every case decided as it is at that place.
pub fn resolve(e: &Expr, at: &dyn Place, deep: usize) -> Option<Expr> {
    if deep > DEEP || !work::spend(20) {
        return None;
    }
    let Node::Fn(h, a) = e.node() else { return Some(e.clone()) };
    if !e.any(&mut |t| is_case(t)) {
        return Some(e.clone());
    }
    if listed(e).is_some() {
        return resolve(&settled(e, at, deep)?, at, deep + 1);
    }
    if head(e) == "Boole" {
        return settled(e, at, deep);
    }
    let a: Vec<Expr> = a.iter().map(|t| resolve(t, at, deep + 1)).collect::<Option<_>>()?;
    settled(&Expr::apply(h.clone(), a), at, deep)
}
/// `e` with the cases decided that depend on no variable.
pub fn decided(e: &Expr) -> Expr {
    map(e, &|t| if is_case(t) && t.variables().is_empty() { resolve(t, &Within(&[], 100), 0) } else { None })
}
/// The same for `e` itself, without a look at the cases inside it.
fn settled(e: &Expr, at: &dyn Place, deep: usize) -> Option<Expr> {
    let Node::Fn(h, a) = e.node() else { return Some(e.clone()) };
    if let Some((v, rest)) = listed(e) {
        for (v, c) in v {
            if holds(&c, at, deep + 1)? {
                return Some(v);
            }
        }
        return Some(rest);
    }
    if head(e) == "Boole" {
        return holds(&a[0], at, deep + 1).map(|b| i(b as i64));
    }
    let whole = |u: &Expr| at.floor(u);
    Some(match (head(e), &a[..]) {
        ("Abs", [u]) => match at.sign(u)? {
            0 => i(0),
            v => if v < 0 { neg(u) } else { u.clone() },
        },
        ("Sign", [u]) => i(at.sign(u)? as i64),
        ("UnitStep", v) => i(v.iter().map(|u| at.sign(u).map(|v| v >= 0)).collect::<Option<Vec<_>>>()?.iter().all(|b| *b) as i64),
        (m @ ("Max" | "Min"), [first, v @ ..]) => {
            let mut best = first.clone();
            for u in v {
                if (at.sign(&sub(u, &best))? > 0) == (m == "Max") {
                    best = u.clone();
                }
            }
            best
        }
        ("Floor", [u]) => whole(u)?,
        ("Ceiling", [u]) => neg(&whole(&neg(u))?),
        ("Round", [u]) => {
            let (h, up) = (add(u, &q(1, 2)), whole(&add(u, &q(1, 2)))?);
            // Halfway between two whole numbers the even one is taken.
            if up.as_int().is_some_and(|n| !n.is_even()) && at.sign(&sub(&h, &up))? == 0 { sub(&up, &i(1)) } else { up }
        }
        (p @ ("IntegerPart" | "FractionalPart"), [u]) => {
            let n = if at.sign(u)? < 0 { neg(&whole(&neg(u))?) } else { whole(u)? };
            if p == "IntegerPart" { n } else { sub(u, &n) }
        }
        ("Mod", [u, m]) => sub(u, &mul(m, &whole(&div(u, m))?)),
        ("Quotient", [u, m]) => whole(&div(u, m))?,
        _ => match h.as_sym() {
            Some(n) => crate::funcs::apply(n.name(), a.to_vec()),
            None => e.clone(),
        },
    })
}

// ---------- pieces ----------
/// Something may change where the first is zero, or where the second is a whole number.
enum Turn {
    Zero(Expr),
    Whole(Expr),
}
/// What the conditions in `c` compare.
fn compared(c: &Expr, out: &mut Vec<Turn>, deep: usize) -> Option<()> {
    if deep > DEEP {
        return None;
    }
    match head(c) {
        "Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Equal" | "Unequal" => out.extend(c.args().windows(2).map(|w| Turn::Zero(sub(&w[0], &w[1])))),
        "And" | "Or" | "Not" => c.args().iter().try_for_each(|t| compared(t, out, deep + 1))?,
        _ if c.is_sym("True") || c.is_sym("False") => {}
        _ => return None,
    }
    Some(())
}
fn turns(t: &Expr) -> Option<Vec<Turn>> {
    let a = t.args();
    let mut out = vec![];
    if let Some((v, _)) = listed(t) {
        v.iter().try_for_each(|(_, c)| compared(c, &mut out, 0))?;
        return Some(out);
    }
    match head(t) {
        "Boole" => compared(&a[0], &mut out, 0)?,
        "Abs" | "Sign" | "UnitStep" => out.extend(a.iter().cloned().map(Turn::Zero)),
        "Max" | "Min" if a.len() <= 8 => (0..a.len()).for_each(|j| out.extend((0..j).map(|k| Turn::Zero(sub(&a[j], &a[k]))))),
        "Round" => out.push(Turn::Whole(add(&a[0], &q(1, 2)))),
        "Mod" | "Quotient" => out.push(Turn::Whole(div(&a[0], &a[1]))),
        h if stepping(h) => out.push(Turn::Whole(a[0].clone())),
        _ => return None,
    }
    Some(out)
}
/// A function with cases whose turning points do not depend on other cases.
fn innermost(e: &Expr, x: &Expr) -> Option<Expr> {
    let mut found = None;
    e.visit(&mut |t| {
        if t.contains(x) && is_case(t) {
            // The last one visited stands inside those before it or beside them.
            found = Some(t.clone());
        }
        found.is_none() && t.contains(x)
    });
    let t = found?;
    let deeper = match listed(&t) {
        Some((v, _)) => v.iter().find_map(|(_, c)| innermost(c, x)),
        None => t.args().iter().find_map(|a| innermost(a, x)),
    };
    Some(deeper.unwrap_or(t))
}
fn value(e: &Expr) -> Option<f64> {
    if e.is_sym("Infinity") { Some(f64::INFINITY) } else if is_neg_infinity(e) { Some(f64::NEG_INFINITY) } else { numeric::real(e) }
}
/// Every point between `lo` and `hi` where the sign of `g` may change: zeros, poles and ends of the domain.
fn zeros(g: &Expr, x: &Expr, lo: f64, hi: f64) -> Option<Vec<Expr>> {
    let mut out = vec![];
    for p in solve::edges(g, x)? {
        if !p.contains(x) || p.args_of("Power").is_some_and(|a| a[0].is_sym("E")) {
            continue;
        }
        let r = solve::exactly(&p, x)?;
        if r.approx || r.everywhere || !r.conditions.is_empty() || !(r.complete || r.all_real) {
            return None;
        }
        let n = call("C", vec![i(1)]);
        for z in r.roots {
            if !z.contains(&n) {
                out.extend(value(&z).filter(|v| lo < *v && *v < hi).map(|_| z));
                continue;
            }
            // A family a + b n: only so many of them are in the range.
            let (b, a) = linear(&z, &n)?;
            let (a, b) = (numeric::real(&a)?, numeric::real(&b)?);
            let (p, r) = ((lo - a) / b, (hi - a) / b);
            let (p, r) = (p.min(r).floor(), p.max(r).ceil());
            if !(r - p <= PIECES as f64) {
                return None;
            }
            let all = (p as i64..=r as i64).map(|k| subst(&z, &n, &i(k)));
            out.extend(all.filter(|z| value(z).is_some_and(|v| lo < v && v < hi)));
        }
    }
    Some(out)
}
/// Every point between `lo` and `hi` where `u` passes a whole number.
fn crossings(u: &Expr, x: &Expr, lo: f64, hi: f64) -> Option<Vec<Expr>> {
    if let Some((a, b)) = linear(u, x) {
        let (p, r) = (numeric::real(&a)?, numeric::real(&b)?);
        let (l, h) = (p * lo + r, p * hi + r);
        let (l, h) = (l.min(h).floor(), l.max(h).ceil());
        if !(h - l <= PIECES as f64) {
            return None;
        }
        return Some((l as i64..=h as i64).map(|m| div(&sub(&i(m), &b), &a)).filter(|z| value(z).is_some_and(|v| lo < v && v < hi)).collect());
    }
    // Between its turning points u goes only up or only down, so its values lie between those at the ends.
    if !lo.is_finite() || !hi.is_finite() {
        return None;
    }
    let mut out = zeros(&diff::d(u, x), x, lo, hi)?;
    let mut ends: Vec<f64> = out.iter().filter_map(value).chain([lo, hi]).collect();
    ends.sort_by(f64::total_cmp);
    let v: Vec<f64> = ends.iter().map(|t| numeric::at(u, x, *t)).collect::<Option<_>>()?;
    let (l, h) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(*v), h.max(*v)));
    if !(h - l <= 200.0) {
        return None;
    }
    for m in l.floor() as i64..=h.ceil() as i64 {
        out.extend(zeros(&sub(u, &i(m)), x, lo, hi)?);
    }
    Some(out)
}
/// The formula `f` between two points where something changes.
#[derive(Clone, Debug)]
pub struct Piece {
    pub from: Expr,
    pub to: Expr,
    pub f: Expr,
}
/// A number between the two, away from both ends.
fn middle(p: f64, r: f64) -> Option<Rat> {
    let m = match (p.is_finite(), r.is_finite()) {
        (true, true) => (p + r) / 2.0,
        (true, false) => p + 1.0,
        (false, true) => r - 1.0,
        _ => 0.0,
    };
    let near = 1e-12 * (1.0 + m.abs());
    if m - p > near && r - m > near { Rat::from_f64(m) } else { None }
}
/// The ordinary formulas that `e` consists of from `lo` to `hi`, in order. What `e` is at the points between them is
/// another matter: see `resolve` with `At`. `None` if the points can't all be found exactly.
pub fn pieces(e: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> Option<Vec<Piece>> {
    let mut todo = vec![Piece { from: lo.clone(), to: hi.clone(), f: e.clone() }];
    let mut out: Vec<Piece> = vec![];
    while let Some(p) = todo.pop() {
        if !work::spend(200) || todo.len() + out.len() > PIECES {
            return None;
        }
        let Some(t) = innermost(&p.f, x) else {
            out.push(p);
            continue;
        };
        let (l, h) = (value(&p.from)?, value(&p.to)?);
        let mut cuts: Vec<(f64, Expr)> = vec![];
        for g in turns(&t)? {
            let v = match g {
                Turn::Zero(g) if g.contains(x) => zeros(&g, x, l, h)?,
                Turn::Whole(u) if u.contains(x) => crossings(&u, x, l, h)?,
                _ => vec![],
            };
            cuts.extend(v.into_iter().filter_map(|z| Some((value(&z)?, z))));
        }
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        cuts.dedup_by(|b, a| a.1 == b.1 || (a.0 - b.0).abs() < 1e-9 * (1.0 + a.0.abs()) && is_zero(&sub(&a.1, &b.1)));
        let ends: Vec<(f64, Expr)> = std::iter::once((l, p.from.clone())).chain(cuts).chain([(h, p.to.clone())]).collect();
        for w in ends.windows(2).rev() {
            let at = Inside(x, middle(w[0].0, w[1].0)?);
            let v = settled(&t, &at, 0)?;
            let f = canon(&p.f.subst_raw(&t, &v));
            if f == p.f {
                return None;
            }
            todo.push(Piece { from: w[0].1.clone(), to: w[1].1.clone(), f });
        }
    }
    Some(out)
}
/// Neighbours with the same formula as one, where a single point does not matter.
pub fn merged(v: Vec<Piece>) -> Vec<Piece> {
    let mut out: Vec<Piece> = vec![];
    for p in v {
        match out.last_mut() {
            Some(o) if o.f == p.f => o.to = p.to,
            _ => out.push(p),
        }
    }
    out
}
fn whole_line() -> (Expr, Expr) {
    (neg(&infinity()), infinity())
}
fn finite(e: &Expr) -> bool {
    !["ComplexInfinity", "Indeterminate", "Infinity"].iter().any(|n| e.contains(&s(n)))
}
/// The value that an ordinary formula tends to at the end `c` of its piece.
fn end_value(e: &Expr, x: &Expr, c: &Expr, side: crate::series::Side) -> Option<Expr> {
    if !is_infinite(c) {
        let v = simplify(&subst(e, x, c));
        if finite(&v) {
            return Some(v);
        }
    }
    crate::series::limit(e, x, c, side)?.ok().filter(finite)
}

// ---------- derivatives ----------
/// The derivative of a function with cases where it does not switch, in the same cases.
pub fn derivative(e: &Expr, x: &Expr) -> Option<Expr> {
    let a = e.args();
    if let Some((v, rest)) = listed(e) {
        let v: Vec<Expr> = v.iter().map(|(v, _)| diff::d(v, x)).collect();
        let rest = diff::d(&rest, x);
        return Some(if v.iter().all(|v| *v == rest) { rest } else { relisted(e, v, rest) });
    }
    Some(match (head(e), a) {
        ("Boole" | "UnitStep" | "IntegerPart", _) => i(0),
        ("FractionalPart", [u]) => diff::d(u, x),
        ("Quotient", [_, m]) if !m.contains(x) => i(0),
        ("Mod", [u, m]) if !m.contains(x) => diff::d(u, x),
        (h @ ("Max" | "Min"), [u, rest @ ..]) if !rest.is_empty() => {
            let other = if let [v] = rest { v.clone() } else { call(h, rest.to_vec()) };
            let (p, r) = (diff::d(u, x), diff::d(&other, x));
            if p == r { p } else { call("If", vec![call(if h == "Max" { "Greater" } else { "Less" }, vec![u.clone(), other]), p, r]) }
        }
        _ => return None,
    })
}
/// Where the formula `d` for the derivative of `e` holds as far as the cases are concerned: not at the joints, unless both
/// sides meet there with the same slope and `d` gives it.
pub fn joints(e: &Expr, x: &Expr, d: &Expr) -> Vec<Expr> {
    if !has(e, x) {
        return vec![];
    }
    let (lo, hi) = whole_line();
    if let Some(v) = pieces(e, x, &lo, &hi) {
        let smooth = |c: &Expr, l: &Expr, r: &Expr| {
            let at = At(x, c);
            let same = |a: &Expr, b: &Expr| finite(a) && finite(b) && is_zero(&sub(a, b));
            let put = |e: &Expr| simplify(&subst(e, x, c));
            let (Some(f0), Some(d0)) = (resolve(e, &at, 0), resolve(d, &at, 0)) else { return false };
            let (f0, d0) = (put(&f0), put(&d0));
            same(&put(l), &f0) && same(&put(r), &f0) && same(&put(&diff::d(l, x)), &d0) && same(&put(&diff::d(r, x)), &d0)
        };
        return v.windows(2).filter(|w| !smooth(&w[0].to, &w[0].f, &w[1].f)).map(|w| call("Unequal", vec![sub(x, &w[0].to), i(0)])).collect();
    }
    let mut out: Vec<Expr> = vec![];
    let mut push = |c: Expr| if !out.contains(&c) { out.push(c) };
    e.visit(&mut |t| {
        if is_case(t) && t.contains(x) {
            for g in turns(t).unwrap_or_default() {
                match g {
                    Turn::Zero(g) if g.contains(x) => push(call("Unequal", vec![g, i(0)])),
                    Turn::Whole(u) if u.contains(x) => push(call("Not", vec![call("Element", vec![u, s("Integers")])])),
                    _ => {}
                }
            }
        }
        t.contains(x)
    });
    out
}
/// Derivatives one after the other, and where the result holds as far as the cases are concerned.
pub fn derivatives(e: &Expr, by: &[(Expr, u32)]) -> (Expr, Vec<Expr>) {
    let (mut e, mut out): (Expr, Vec<Expr>) = (e.clone(), vec![]);
    for (x, n) in by {
        for _ in 0..*n {
            let d = diff::d(&e, x);
            for c in joints(&e, x, &d) {
                if !out.contains(&c) {
                    out.push(c);
                }
            }
            e = d;
        }
    }
    (e, out)
}
/// Are these the slopes of `e` between its joints? The checker's own differentiator says so, piece by piece.
pub fn slopes_proved(e: &Expr, x: &Expr, n: u32, d: &Expr) -> bool {
    let (lo, hi) = whole_line();
    let Some(v) = pieces(e, x, &lo, &hi) else { return false };
    v.len() <= 50 && v.iter().all(|p| {
        let (Some(a), Some(b)) = (value(&p.from), value(&p.to)) else { return false };
        // The derivative switches at the same points, or not at all.
        let inside = pieces(d, x, &p.from, &p.to).map(merged);
        let Some(there) = inside.filter(|v| v.len() == 1).map(|v| v[0].f.clone()) else { return false };
        a < b && quod_check::nth_derivative(&p.f, x, n, &there).is_some()
    })
}

// ---------- integrals ----------
/// An antiderivative that is continuous where the pieces of `e` meet.
pub fn antiderivative(e: &Expr, x: &Expr) -> Option<(Expr, diff::Step)> {
    // A condition without the variable is decided once for the whole line.
    if let Some((v, rest)) = listed(e).filter(|(v, _)| v.iter().all(|c| !c.1.contains(x))) {
        let v: Vec<(Expr, diff::Step)> = v.iter().map(|c| &c.0).chain([&rest]).map(|c| crate::integrate::integrate(c, x)).collect::<Option<_>>()?;
        let (mut v, kids): (Vec<Expr>, Vec<diff::Step>) = v.into_iter().unzip();
        let rest = v.pop()?;
        let r = relisted(e, v, rest);
        return Some((r.clone(), diff::Step::new("Integrate each case", call("Integrate", vec![e.clone(), x.clone()]), r, kids)));
    }
    let (lo, hi) = whole_line();
    let v = merged(pieces(e, x, &lo, &hi)?);
    if v.len() > 40 {
        return None;
    }
    let (mut out, mut kids): (Vec<(Expr, Expr)>, _) = (vec![], vec![]);
    let mut at: Option<(Expr, Expr)> = None;
    for p in &v {
        let (mut big, step) = crate::integrate::integrate(&p.f, x)?;
        kids.push(step);
        if let Some((c, before)) = &at {
            // The constant that makes this piece start where the last one ended.
            let here = end_value(&big, x, c, crate::series::Side::Right)?;
            big = expand(&add(&big, &simplify(&sub(before, &here))));
        }
        if !is_infinite(&p.to) {
            at = Some((p.to.clone(), end_value(&big, x, &p.to, crate::series::Side::Left)?));
        }
        out.push((big, call("LessEqual", vec![x.clone(), p.to.clone()])));
    }
    let rest = out.pop()?.0;
    let r = write(out, rest);
    Some((r.clone(), diff::Step::new("Integrate each piece, with constants that make the pieces meet", call("Integrate", vec![e.clone(), x.clone()]), r, kids)))
}
/// Is `big` an antiderivative of `e`: on every piece by the checker, and without a jump where they meet?
pub fn integral_proved(big: &Expr, e: &Expr, x: &Expr) -> bool {
    // Where |x - a| changes is a number once x counts from a.
    let mut from = None;
    e.any(&mut |t| {
        if matches!(head(t), "Abs" | "Sign") && from.is_none() && t.len() == 1 && t.variables().len() > 1 {
            from = crate::simplify::coeffs(&t.args()[0], x).filter(|c| c.len() == 2 && c[1].is_number()).map(|c| crate::simplify::expand(&neg(&div(&c[0], &c[1]))));
        }
        from.is_some()
    });
    if let Some(z) = from.filter(|z| !z.variables().is_empty()) {
        let moved = |e: &Expr| crate::simplify::map(&canon(&subst(e, x, &add(x, &z))), &|t| (matches!(head(t), "Abs" | "Sign") && t.len() == 1).then(|| canon(&call(head(t), vec![crate::simplify::expand(&t.args()[0])]))));
        let (big, e) = (moved(big), moved(e));
        return z.variables().iter().all(|p| !e.any(&mut |t| is_case(t) && t.contains(p))) && integral_proved(&big, &e, x);
    }
    let (lo, hi) = whole_line();
    if let Some((v, rest)) = listed(e).filter(|(v, _)| v.iter().all(|c| !c.1.contains(x))) {
        let Some((w, last)) = listed(big).filter(|(w, _)| w.len() == v.len() && w.iter().zip(&v).all(|(a, b)| a.1 == b.1)) else { return false };
        return w.iter().zip(&v).map(|(a, b)| (&a.0, &b.0)).chain([(&last, &rest)]).all(|(a, b)| quod_check::derivative(a, x, b).is_some());
    }
    let (Some(f), Some(g)) = (pieces(e, x, &lo, &hi), pieces(big, x, &lo, &hi)) else { return false };
    let meet = |w: &[Piece]| {
        let c = &w[0].to;
        let (l, r) = (end_value(&w[0].f, x, c, crate::series::Side::Left), end_value(&w[1].f, x, c, crate::series::Side::Right));
        l.zip(r).is_some_and(|(l, r)| is_zero(&sub(&l, &r)))
    };
    let Some(ends) = g.iter().map(|p| Some((value(&p.from)?, value(&p.to)?))).collect::<Option<Vec<_>>>() else { return false };
    g.windows(2).all(meet) && f.iter().all(|p| {
        let (Some(a), Some(b)) = (value(&p.from), value(&p.to)) else { return false };
        g.iter().zip(&ends).filter(|(_, e)| e.0.max(a) < e.1.min(b)).all(|(t, _)| quod_check::derivative(&t.f, x, &p.f).is_some())
    })
}
/// The integral from `a` to `b`, piece by piece.
pub fn definite(e: &Expr, x: &Expr, a: &Expr, b: &Expr) -> Option<(Expr, Vec<diff::Step>)> {
    let v = merged(pieces(e, x, a, b)?);
    let (mut parts, mut steps) = (vec![], vec![]);
    for p in v {
        let r = if !p.f.contains(x) && !is_infinite(&p.from) && !is_infinite(&p.to) {
            mul(&p.f, &sub(&p.to, &p.from))
        } else {
            match crate::integrate::definite(&p.f, x, &p.from, &p.to) {
                crate::integrate::Definite::Value(v, ..) => v,
                _ => return None,
            }
        };
        if steps.len() < 40 {
            let piece = call("Integrate", vec![p.f.clone(), Expr::list(vec![x.clone(), p.from.clone(), p.to.clone()])]);
            steps.push(diff::Step::new("The formula on this piece", piece, r.clone(), vec![]));
        }
        parts.push(r);
    }
    Some((simplify(&plus(parts)), steps))
}

// ---------- sums ----------
/// `EvenQ[k]`, `k === 3` and the like ask how something is written. Of a number put for `k` they ask something about its
/// value, and that is what they mean in a term of a sum over whole numbers `k`.
pub fn spelled(e: &Expr, k: &Expr) -> Expr {
    if !e.contains(k) {
        return e.clone();
    }
    let zero = |u: Expr| call("Equal", vec![u, i(0)]);
    let rest = |u: &Expr, m: &Expr| call("Mod", vec![u.clone(), m.clone()]);
    let sign = |h: &str, u: &Expr| call(h, vec![u.clone(), i(0)]);
    // Arithmetic of k and numbers: whether it is whole can be read from its value.
    fn number(e: &Expr, k: &Expr) -> bool {
        e == k || e.as_rat().is_some() || matches!(head(e), "Plus" | "Times" | "Subtract" | "Minus") && e.args().iter().all(|t| number(t, k))
            || matches!(head(e), "Divide" | "Power") && e.args().len() == 2 && number(&e.args()[0], k) && e.args()[1].as_i64().is_some_and(|n| n != 0)
    }
    e.rebuild_with(&|t| if t.contains(k) { None } else { Some(t.clone()) }, &mut |t| match (head(&t), t.args()) {
        ("EvenQ", [u]) if number(u, k) => zero(rest(u, &i(2))),
        ("OddQ", [u]) if number(u, k) => call("Equal", vec![rest(u, &i(2)), i(1)]),
        ("IntegerQ", [u]) if number(u, k) => zero(rest(u, &i(1))),
        ("Divisible", [u, m]) if number(u, k) && m.as_rat().is_some_and(|m| !m.is_zero()) => zero(rest(u, m)),
        ("Positive", [u]) if number(u, k) => sign("Greater", u),
        ("Negative", [u]) if number(u, k) => sign("Less", u),
        ("NumberQ" | "NumericQ" | "AtomQ", [u]) if number(u, k) => s("True"),
        ("SameQ", [u, v]) if number(u, k) && number(v, k) => call("Equal", vec![u.clone(), v.clone()]),
        ("UnsameQ", [u, v]) if number(u, k) && number(v, k) => call("Unequal", vec![u.clone(), v.clone()]),
        ("MemberQ", [l, u]) if number(u, k) && l.args_of("List").is_some_and(|v| v.iter().all(|x| x.as_rat().is_some())) => {
            call("Or", l.args().iter().map(|x| call("Equal", vec![u.clone(), x.clone()])).chain([s("False")]).collect())
        }
        ("Switch", [u, v @ ..]) if number(u, k) && v.len() % 2 == 0 && v.chunks(2).all(|c| c[0].as_rat().is_some() || c[0].args_of("Blank").is_some_and(|b| b.is_empty())) => {
            call("Which", v.chunks(2).flat_map(|c| [if c[0].as_rat().is_some() { call("Equal", vec![u.clone(), c[0].clone()]) } else { s("True") }, c[1].clone()]).collect())
        }
        _ => t,
    })
}
/// Is `e` a whole number whenever the names in `ks` are?
pub fn whole(e: &Expr, ks: &[Expr]) -> bool {
    e.as_int().is_some() || ks.contains(e) || matches!(head(e), "Plus" | "Times" | "Subtract" | "Minus" | "Floor" | "Ceiling" | "Round" | "Abs") && e.args().iter().all(|t| whole(t, ks))
        || head(e) == "Power" && whole(&e.args()[0], ks) && e.args()[1].as_i64().is_some_and(|n| n > 0)
}
/// The number after which the steps in `e` repeat, for whole numbers `k`; `None` if there is none.
fn period(e: &Expr, k: &Expr) -> Option<i64> {
    let (mut m, mut ok) = (1i64, true);
    e.visit(&mut |t| {
        if stepping(head(t)) && t.contains(k) {
            let u = match (head(t), t.args()) {
                ("Mod" | "Quotient", [u, m]) => div(u, m),
                (_, [u]) => u.clone(),
                _ => s("Indeterminate"),
            };
            match linear(&u, k).and_then(|(a, b)| Some((a.as_rat()?, b.as_rat()?))).and_then(|(a, _)| a.den().to_i64()) {
                Some(d) if d <= 60 => m = m / Int::from(m).gcd(&Int::from(d)).to_i64().unwrap_or(1) * d,
                _ => ok = false,
            }
            ok &= m <= 60;
        }
        ok
    });
    ok.then_some(m)
}
/// At a whole number of the form p j + r, for every whole j at once: only steps are decided here.
fn on_class(e: &Expr, k: &Expr, j: &Expr, p: i64, r: i64) -> Option<Expr> {
    let e = canon(&e.subst_raw(k, &add(&mul(&i(p), j), &i(r))));
    let mut fine = true;
    let whole = |u: &Expr| -> Option<Expr> {
        let (a, b) = if u.contains(j) { linear(u, j)? } else { (i(0), u.clone()) };
        Some(add(&mul(&Expr::int(a.as_int()?.clone()), j), &Expr::int(b.as_rat()?.floor())))
    };
    let v = map(&e, &|t| match (head(t), t.args()) {
        ("Floor", [u]) => whole(u),
        ("Ceiling", [u]) => Some(neg(&whole(&neg(u))?)),
        ("Mod", [u, m]) => Some(sub(u, &mul(m, &whole(&div(u, m))?))),
        ("Quotient", [u, m]) => whole(&div(u, m)),
        ("FractionalPart" | "IntegerPart", [u]) if whole(u).is_some_and(|v| v == *u) => Some(if head(t) == "IntegerPart" { u.clone() } else { i(0) }),
        // What no longer depends on the number is decided.
        _ if is_case(t) && !t.contains(j) => resolve(t, &Within(&[], 100), 0),
        _ => None,
    });
    v.any(&mut |t| {
        fine &= !(stepping(head(t)) && t.contains(j));
        !fine
    });
    fine.then_some(v)
}
/// The sum of `e` for whole numbers `k` from `lo` to `hi`, where the terms have cases. `lo` is a number; `hi` a number, a
/// name or infinity.
pub fn sum(e: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> Option<Expr> {
    let lo = lo.as_i64()?;
    if !is_infinite(hi) && hi.as_i64().is_none() && hi.as_sym().is_none() {
        return None;
    }
    let j = s("\u{1}j");
    let p = period(e, k)?;
    let classes: Vec<Expr> = (0..p).map(|r| on_class(e, k, &j, p, r)).collect::<Option<_>>()?;
    let line = whole_line();
    // For each class, its formulas and where they end, counted in k.
    let mut ends: Vec<i64> = vec![];
    let mut formulas: Vec<Vec<Piece>> = vec![];
    for (r, term) in classes.iter().enumerate() {
        let v = pieces(term, &j, &line.0, &line.1)?;
        for c in &v[..v.len() - 1] {
            let at = add(&mul(&i(p), &c.to), &i(r as i64));
            let b = f64::floor(value(&at)?);
            if b.abs() > 1e15 {
                return None;
            }
            let b = f("Floor", &at).as_i64()?;
            // Where the change falls on a whole number, that one stands alone.
            if at.as_int().is_some() {
                ends.push(b - 1);
            }
            ends.push(b);
        }
        formulas.push(v);
    }
    ends.retain(|b| *b >= lo && hi.as_i64().is_none_or(|h| *b < h));
    ends.sort_unstable();
    ends.dedup();
    if ends.len() > 200 {
        return None;
    }
    // Sum over the class r from a to b, where one formula holds. A name `b` stands for a number not above `most`.
    let class = |r: usize, a: i64, b: &Expr, most: Option<i64>| -> Option<Expr> {
        let first = (a - r as i64 + p - 1).div_euclid(p);
        let last = match b.as_i64().or(most.filter(|m| *m == a)) {
            Some(b) => i((b - r as i64).div_euclid(p)),
            None if is_infinite(b) => infinity(),
            None => s("\u{1}n"),
        };
        if last.as_i64().or(most.map(|b| (b - r as i64).div_euclid(p))).is_some_and(|l| l < first) {
            return Some(i(0));
        }
        // The place where this formula is read: its first number.
        let here = i(first);
        let here_f = formulas[r].iter().find(|p| At(&j, &here).sign(&sub(&j, &p.from)) == Some(1) && At(&j, &here).sign(&sub(&j, &p.to)) == Some(-1)).map(|p| p.f.clone());
        let single = || simplify(&subst(&resolve(&classes[r], &At(&j, &here), 0).unwrap_or(s("Indeterminate")), &j, &here));
        if last == here {
            return Some(single());
        }
        let term = here_f?;
        if term.is_int(0) {
            return Some(term);
        }
        let v = crate::discrete::sum(&term, &j, &here, &last)?;
        if last.as_sym().is_none() || is_infinite(&last) {
            return Some(v).filter(finite);
        }
        // An empty class has the sum 0, and the formula has to say so.
        if !is_zero(&subst(&v, &last, &i(first - 1))) {
            return None;
        }
        Some(subst(&v, &last, &if p == 1 { hi.clone() } else { f("Floor", &div(&sub(hi, &i(r as i64)), &i(p))) }))
    };
    let segment = |a: i64, b: &Expr, most: Option<i64>| -> Option<Expr> { Some(plus((0..p as usize).map(|r| class(r, a, b, most)).collect::<Option<_>>()?)) };
    let (mut before, mut from) = (i(0), lo);
    // A formula, the numbers it holds for
    let mut out: Vec<(Expr, i64, i64)> = vec![];
    for b in ends {
        if hi.as_i64().is_none() && !is_infinite(hi) {
            out.push((tidy(&add(&before, &segment(from, hi, Some(b))?)), from, b));
        }
        before = add(&before, &segment(from, &i(b), None)?);
        from = b + 1;
    }
    let last = tidy(&add(&before, &segment(from, hi, None)?));
    // A formula that also gives the values before or after it says those as well.
    let gives = |g: &Expr, v: &Expr, a: i64, b: i64| (a..=b.min(a + 3)).all(|n| is_zero(&sub(&subst(g, hi, &i(n)), &subst(v, hi, &i(n))))) && (b - a < 4 || g == v);
    let mut cases: Vec<(Expr, i64)> = vec![];
    let mut next = last.clone();
    for (v, a, b) in out.into_iter().rev() {
        if gives(&next, &v, a, b) {
            continue;
        }
        next = v.clone();
        cases.push((v, b));
    }
    Some(write(cases.into_iter().rev().map(|(v, b)| (v, call("LessEqual", vec![hi.clone(), i(b)]))).collect(), last))
}
fn tidy(e: &Expr) -> Expr {
    let (a, b) = (simplify(e), factor(e));
    if b.leaves() < a.leaves() { b } else { a }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::Engine;

    /// Random functions with cases, small enough that every turning point is a simple number.
    struct Dice(u64);
    impl Dice {
        fn roll(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % n
        }
        fn line(&mut self) -> String {
            format!("({}*x+{}/2)", self.roll(5) as i64 - 2, self.roll(9) as i64 - 4)
        }
        fn test(&mut self) -> String {
            let op = ["<", "<=", ">", ">="][self.roll(4) as usize];
            match self.roll(4) {
                0 => format!("x^2{op}{}", 1 + self.roll(5)),
                1 => format!("{}{op}0&&x<{}", self.line(), self.roll(4)),
                _ => format!("{}{op}{}", self.line(), self.line()),
            }
        }
        fn function(&mut self, deep: u32) -> String {
            let n = self.roll(if deep == 0 { 3 } else { 14 });
            let g = |d: &mut Dice| d.function(deep - 1);
            match n {
                0 => self.line(),
                1 => format!("({}*x^2+1)", self.roll(3) as i64 - 1),
                2 => format!("{}", self.roll(4)),
                3 | 4 => format!("If[{},{},{}]", self.test(), g(self), g(self)),
                5 => format!("Piecewise[{{{{{},{}}},{{{},{}}}}},{}]", g(self), self.test(), g(self), self.test(), g(self)),
                6 => format!("Abs[{}]", g(self)),
                7 => format!("Max[{},{}]", g(self), g(self)),
                8 => format!("Min[{},{}]", g(self), self.line()),
                9 => format!("({}*Sign[{}])", g(self), self.line()),
                10 => format!("({}+UnitStep[{}])", g(self), self.line()),
                11 => format!("Floor[{}]", self.line()),
                12 => format!("Mod[{},{}]", self.line(), 1 + self.roll(3)),
                _ => format!("({}+{})", g(self), g(self)),
            }
        }
    }
    fn run(q: &str) -> Expr {
        Engine::new().run(&quod_expr::parse(q).unwrap()).unwrap_or_else(|m| panic!("{q}: {m}"))
    }
    /// Values from the definition of each function, the way a drawing gets them
    fn at(e: &Expr, v: f64) -> Option<f64> {
        numeric::at(e, &s("x"), v)
    }

    #[test]
    fn pieces_have_the_values_of_the_whole() {
        let (mut d, mut cut) = (Dice(7), 0);
        for _ in 0..400 {
            let f = d.function(3);
            let e = run(&f);
            let x = s("x");
            let Some(v) = pieces(&e, &x, &i(-3), &i(4)) else { continue };
            cut += (v.len() > 1) as usize;
            for p in &v {
                let (a, b) = (value(&p.from).unwrap(), value(&p.to).unwrap());
                assert!(!has(&p.f, &x) && a < b, "{f}: {p:?}");
                for k in 1..8 {
                    let t = a + (b - a) * k as f64 / 8.0 + 1e-7 * (b - a);
                    let (l, r) = (at(&e, t).unwrap(), at(&p.f, t).unwrap());
                    assert!((l - r).abs() < 1e-6, "{f} at {t}: {l} but {} gives {r}", p.f);
                }
            }
        }
        assert!(cut > 200, "{cut}");
    }
    #[test]
    fn integrals_match_added_strips() {
        let (mut d, mut found) = (Dice(11), 0);
        for _ in 0..150 {
            let f = d.function(2);
            let (e, r) = (run(&f), run(&format!("Integrate[{f},{{x,-2,3}}]")));
            let n = 40_000;
            let strips: f64 = (0..n).map(|k| at(&e, -2.0 + 5.0 * (k as f64 + 0.5) / n as f64).unwrap()).sum::<f64>() * 5.0 / n as f64;
            let v = numeric::real(&r).unwrap_or_else(|| panic!("{f}: {r}"));
            assert!((v - strips).abs() < 0.01, "{f}: {r} but {strips}");
            // Without ends: the same number from the antiderivative
            let big = run(&format!("Integrate[{f},x]"));
            if big.head_name() != Some("Integrate") {
                found += 1;
                let w = at(&big, 3.0).unwrap() - at(&big, -2.0).unwrap();
                assert!((w - strips).abs() < 0.01, "{f}: {big} gives {w}, not {strips}");
            }
        }
        assert!(found > 50, "{found}");
    }
    #[test]
    fn derivatives_hold_where_they_say() {
        let mut d = Dice(13);
        let x = s("x");
        for _ in 0..200 {
            let f = d.function(2);
            let e = run(&f);
            let (r, joints) = derivatives(&e, &[(x.clone(), 1)]);
            // Every number on a grid that meets the turning points
            for k in -24..=24 {
                let t = k as f64 / 8.0;
                let q = Expr::rat(Rat::frac(k, 8));
                let allowed = |c: &Expr| match (c.head_name(), &c.args()[0]) {
                    (Some("Unequal"), u) => !subst(u, &x, &q).is_int(0),
                    (_, inside) => subst(&inside.args()[0], &x, &q).as_int().is_none(),
                };
                if !joints.iter().all(allowed) {
                    continue;
                }
                let h = 1e-6;
                let (a, b, c) = (at(&e, t - h).unwrap(), at(&e, t).unwrap(), at(&e, t + h).unwrap());
                // u/|u| has no value at u = 0, which is one of the conditions on the formula itself
                let Some(slope) = at(&r, t) else { continue };
                assert!(((c - b) / h - slope).abs() < 1e-3 && ((b - a) / h - slope).abs() < 1e-3, "{f} at {t}: {slope}, from {a} {b} {c}, with {joints:?}");
            }
        }
    }
    #[test]
    fn sums_match_added_terms() {
        let mut d = Dice(17);
        let mut found = 0;
        for _ in 0..120 {
            let f = d.function(2);
            let r = run(&format!("Sum[{f},{{x,-1,n}}]"));
            if r.head_name() == Some("Sum") {
                continue;
            }
            found += 1;
            let (mut all, e) = (Rat::zero(), run(&f));
            for n in -1..30 {
                all = all + At(&s("x"), &i(n)).value(&e).as_rat().unwrap();
                let v = decided(&subst(&r, &s("n"), &i(n)));
                assert_eq!(v.as_rat(), Some(all.clone()), "{f} up to {n}: {r}");
            }
        }
        assert!(found > 60, "{found}");
    }
    #[test]
    fn limits_match_values_nearby() {
        let mut d = Dice(19);
        for _ in 0..150 {
            let f = d.function(2);
            let e = run(&f);
            let p = d.roll(9) as i64 - 4;
            for (side, h) in [("FromAbove", 1e-7), ("FromBelow", -1e-7)] {
                let r = run(&format!("Limit[{f},x->{p}/2,Direction->\"{side}\"]"));
                let v = at(&e, p as f64 / 2.0 + h).unwrap();
                let w = numeric::real(&r).unwrap_or_else(|| panic!("{f} at {p}/2: {r}"));
                assert!((v - w).abs() < 1e-4, "{f} at {p}/2 {side}: {r} but {v}");
            }
        }
    }
    impl At<'_> {
        fn value(&self, e: &Expr) -> Expr {
            simplify(&subst(&resolve(e, self, 0).unwrap(), self.0, self.1))
        }
    }
}
