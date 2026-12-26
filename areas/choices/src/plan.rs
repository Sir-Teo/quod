//! Linear planning. The kernel finds a point (`LinearProgramming`); what is said about it rests on the weights of the
//! conditions, which are found as the answer of the opposite problem and tried in `certify`, in fractions.
use crate::certify::{at_least, contradict, dot, endless, holds, Row};
use crate::read::{list, rule, tidy};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

/// One condition as it was typed, and as `a.x >= b`.
#[derive(Clone)]
pub struct Cond {
    pub said: Expr,
    pub row: Row,
    /// It was turned round, because it was `<=`.
    turned: bool,
    strict: bool,
}
pub struct Plan {
    pub vars: Vec<Expr>,
    /// What is to be least; for the largest value its opposite.
    pub c: Vec<Rat>,
    /// What stands beside the letters.
    plus: Rat,
    pub max: bool,
    pub conds: Vec<Cond>,
    pub whole: Vec<bool>,
    /// A condition without letters that is false, such as 3 < 2.
    never: Option<Expr>,
}
pub fn number(e: &Expr) -> Option<Rat> {
    e.as_rat().or_else(|| Rat::parse(&format!("{}", e.as_real().filter(|x| x.is_finite())?)))
}
/// `3 x - y/2 + 7` as the factors of the letters and what is left. Nothing if it is not of this kind.
pub fn linear(e: &Expr, vars: &[Expr]) -> Option<(Vec<Rat>, Rat)> {
    let zero = || vec![Rat::zero(); vars.len()];
    if let Some(r) = number(e) {
        return Some((zero(), r));
    }
    if let Some(k) = vars.iter().position(|v| v == e) {
        let mut v = zero();
        v[k] = Rat::one();
        return Some((v, Rat::zero()));
    }
    let a = e.args();
    let scale = |(v, k): (Vec<Rat>, Rat), f: &Rat| (v.iter().map(|x| x * f).collect(), &k * f);
    let flat = |v: &(Vec<Rat>, Rat)| v.0.iter().all(Rat::is_zero);
    match (e.head_name()?, a) {
        ("Plus", a) => a.iter().try_fold((zero(), Rat::zero()), |s, x| { let x = linear(x, vars)?; Some((s.0.iter().zip(&x.0).map(|(p, q)| p + q).collect(), &s.1 + &x.1)) }),
        ("Times", a) => a.iter().try_fold((zero(), Rat::one()), |s, x| { let x = linear(x, vars)?; if flat(&s) { Some(scale(x, &s.1)) } else if flat(&x) { Some(scale(s, &x.1)) } else { None } }),
        ("Power", [b, n]) => { let (b, n) = (linear(b, vars)?, n.as_i64()?); if n == 1 { Some(b) } else if flat(&b) && n.abs() < 64 && !(b.1.is_zero() && n <= 0) { Some((zero(), b.1.pow(n))) } else { None } }
        ("Minus", [x]) => Some(scale(linear(x, vars)?, &Rat::from(-1))),
        ("Subtract", [x, y]) => { let (x, y) = (linear(x, vars)?, linear(y, vars)?); Some((x.0.iter().zip(&y.0).map(|(p, q)| p - q).collect(), &x.1 - &y.1)) }
        ("Divide", [x, y]) => { let y = linear(y, vars)?; if flat(&y) && !y.1.is_zero() { Some(scale(linear(x, vars)?, &y.1.recip())) } else { None } }
        _ => None,
    }
}
pub const SIGNS: [&str; 5] = ["LessEqual", "GreaterEqual", "Less", "Greater", "Equal"];
/// Every single comparison in it: `0 <= x <= 5` is two. Nothing if there is something else.
pub fn single(e: &Expr) -> Option<Vec<Expr>> {
    let a = e.args();
    match e.head_name() {
        Some("List" | "And") => a.iter().map(single).collect::<Option<Vec<_>>>().map(|v| v.concat()),
        Some("Inequality") if a.len() > 2 && a.len() % 2 == 1 => a.windows(3).step_by(2).map(|w| Some(Expr::call(w[1].as_sym().map(|s| s.name()).filter(|s| SIGNS.contains(s))?, vec![w[0].clone(), w[2].clone()]))).collect(),
        Some(s) if SIGNS.contains(&s) && a.len() > 1 => Some(a.windows(2).map(|w| Expr::call(s, w.to_vec())).collect()),
        // Element[{x, y}, Integers]
        Some("Element") if a.len() == 2 && a[1].is_sym("Integers") => Some(a[0].args_of("List").or(a[0].args_of("Alternatives")).map_or(vec![e.clone()], |l| l.iter().map(|x| Expr::call("Element", vec![x.clone(), a[1].clone()])).collect())),
        None if e.is_sym("True") || e.is_sym("False") => Some(vec![e.clone()]),
        _ => None,
    }
}
/// The letters of the goal first, in the order of the alphabet, then those that only the conditions have.
pub fn letters(f: &Expr, conds: &Expr) -> Vec<Expr> {
    let own = |e: &Expr| { let mut v: Vec<Expr> = e.variables().into_iter().filter(|x| !["Integers", "True", "False"].iter().any(|n| x.is_sym(n))).collect(); v.sort_by_key(|x| x.to_string()); v };
    let mut v = own(f);
    for x in own(conds) { if !v.contains(&x) { v.push(x) } }
    v
}
impl Plan {
    /// `None` if the goal or a condition is not linear.
    pub fn of(f: &Expr, conds: &Expr, vars: Vec<Expr>, max: bool) -> Option<Plan> {
        let (c, plus) = linear(f, &vars)?;
        let all = single(conds)?;
        let whole: Vec<bool> = vars.iter().map(|v| all.iter().any(|e| e.args_of("Element").is_some_and(|a| a[0] == *v))).collect();
        let mut p = Plan { c: if max { c.iter().map(|x| -x).collect() } else { c }, plus, vars, max, conds: vec![], whole, never: None };
        for e in all {
            if e.args_of("Element").is_some() || e.is_sym("True") { continue }
            if e.is_sym("False") { p.never = Some(e); continue }
            p.conds.push(p.cond(e)?);
        }
        Some(p)
    }
    fn cond(&self, e: Expr) -> Option<Cond> {
        // 2 <= a is said as a >= 2, so that every limit stands on the right
        let other = |s: &str| match s { "LessEqual" => "GreaterEqual", "GreaterEqual" => "LessEqual", "Less" => "Greater", "Greater" => "Less", _ => "Equal" }.to_string();
        let e = if e.args()[0].variables().is_empty() && !e.args()[1].variables().is_empty() { Expr::call(&other(e.head_name()?), vec![e.args()[1].clone(), e.args()[0].clone()]) } else { e };
        let (l, r) = (linear(&e.args()[0], &self.vars)?, linear(&e.args()[1], &self.vars)?);
        let (mut a, mut b): (Vec<Rat>, Rat) = (l.0.iter().zip(&r.0).map(|(x, y)| x - y).collect(), &r.1 - &l.1);
        let (turned, mut strict, equal) = match e.head_name()? { "LessEqual" => (true, false, false), "Less" => (true, true, false), "GreaterEqual" => (false, false, false), "Greater" => (false, true, false), _ => (false, false, true) };
        if turned {
            a.iter_mut().for_each(|x| *x = -&*x);
            b = -&b;
        }
        // Whole numbers go in steps, so that x < 5 is x <= 4
        let used: Vec<usize> = (0..a.len()).filter(|j| !a[*j].is_zero()).collect();
        if !used.is_empty() && used.iter().all(|j| self.whole[*j]) {
            let den = used.iter().fold(Int::ONE, |d, j| d.lcm(a[*j].den()));
            let step = Rat::new(used.iter().fold(Int::ZERO, |d, j| d.gcd((&a[*j] * &Rat::from(den.clone())).num())), den);
            let q = &b / &step;
            if !equal {
                let up = -&Rat::from((-&q).floor());
                b = &step * &if strict && up == q { &up + &Rat::one() } else { up };
                strict = false;
            }
        }
        Some(Cond { said: e, row: Row { a, b, equal }, turned, strict })
    }
    pub fn rows(&self) -> Vec<Row> {
        self.conds.iter().map(|c| c.row.clone()).collect()
    }
    /// The value of the goal as it was asked for, of the sum that is made least.
    pub fn value(&self, v: &Rat) -> Rat {
        &(if self.max { -v } else { v.clone() }) + &self.plus
    }
    fn free(&self) -> Vec<&Expr> {
        (0..self.vars.len()).filter(|j| !self.conds.iter().any(|c| { let a = &c.row.a; a.iter().enumerate().all(|(k, x)| (k == *j) != x.is_zero()) && (c.row.equal || !a[*j].is_neg()) })).map(|j| &self.vars[j]).collect()
    }
}
pub enum Lp {
    /// The point and the weight of each row.
    Best(Vec<Rat>, Vec<Rat>),
    /// The weights with which the rows contradict each other.
    None(Vec<Rat>),
    Endless,
}
/// The x >= 0 that keeps the rows and has the least c.x, from the kernel. Nothing if there is none, or no answer in time.
fn kernel(cx: &mut Cx, c: &[Rat], rows: &[(Vec<Rat>, Rat, i64)]) -> R<Option<Vec<Rat>>> {
    let row = |v: &[Rat]| Expr::list(v.iter().map(|x| Expr::rat(x.clone())).collect());
    let e = Expr::call("LinearProgramming", vec![row(c), Expr::list(rows.iter().map(|r| row(&r.0)).collect()), Expr::list(rows.iter().map(|r| Expr::list(vec![Expr::rat(r.1.clone()), r.2.into()])).collect())]);
    let v = cx.quietly(&e, 30_000_000)?;
    Ok(v.and_then(|v| v.args_of("List")?.iter().map(|x| x.as_rat()).collect::<Option<Vec<_>>>()).filter(|v| v.len() == c.len()))
}
/// Letters that may be below 0 go in as the difference of two.
fn point(cx: &mut Cx, c: &[Rat], rows: &[Row], equal: &[(Vec<Rat>, Rat)]) -> R<Option<Vec<Rat>>> {
    let n = c.len();
    let up: Vec<bool> = (0..n).map(|j| rows.iter().any(|r| !r.b.is_neg() && r.a.iter().enumerate().all(|(k, x)| if k == j { !x.is_neg() && !x.is_zero() } else { x.is_zero() }))).collect();
    let wide = |a: &[Rat]| a.iter().cloned().chain((0..n).filter(|j| !up[*j]).map(|j| -&a[j])).collect::<Vec<_>>();
    let mut all: Vec<_> = rows.iter().map(|r| (wide(&r.a), r.b.clone(), if r.equal { 0 } else { 1 })).collect();
    all.extend(equal.iter().map(|(a, b)| (wide(a), b.clone(), 0)));
    let v = kernel(cx, &wide(c), &all)?;
    Ok(v.map(|v| { let mut k = n; (0..n).map(|j| if up[j] { v[j].clone() } else { k += 1; &v[j] - &v[k - 1] }).collect() }))
}
/// Weights for the rows with `sum of weight times row = to` and the largest `sum of weight times b`; or, with `last`, any with
/// that sum equal to `last`.
fn weights(cx: &mut Cx, rows: &[Row], to: &[Rat], last: Option<&Rat>) -> R<Option<Vec<Rat>>> {
    let twice: Vec<usize> = (0..rows.len()).filter(|i| rows[*i].equal).collect();
    let line = |f: &dyn Fn(&Row) -> Rat| rows.iter().map(f).chain(twice.iter().map(|i| -&f(&rows[*i]))).collect::<Vec<_>>();
    let mut all: Vec<_> = to.iter().enumerate().map(|(j, t)| (line(&|r| r.a[j].clone()), t.clone(), 0)).collect();
    let c = match last { None => line(&|r| -&r.b), Some(l) => { all.push((line(&|r| r.b.clone()), l.clone(), 0)); vec![Rat::zero(); rows.len() + twice.len()] } };
    let v = kernel(cx, &c, &all)?;
    Ok(v.map(|v| { let mut y = v[..rows.len()].to_vec(); for (k, i) in twice.iter().enumerate() { y[*i] = &y[*i] - &v[rows.len() + k] } y }))
}
const UNCLEAR: &str = "No answer was found that could also be shown to be the best one. The plan may be too large";
/// The best point of a linear plan, or why there is none, each with a reason that was tried.
pub fn solve(cx: &mut Cx, c: &[Rat], rows: &[Row]) -> R<Lp> {
    let n = c.len();
    if let Some(x) = point(cx, c, rows, &[])? {
        if let Some(y) = weights(cx, rows, c, None)?.filter(|y| holds(rows, &x) && at_least(rows, c, y, &dot(c, &x))) {
            return Ok(Lp::Best(x, y));
        }
        return cx.refuse(No::Unsupported, UNCLEAR);
    }
    let none = vec![Rat::zero(); n];
    if let Some(y) = weights(cx, rows, &none, Some(&Rat::one()))?.filter(|y| contradict(rows, y, n)) {
        return Ok(Lp::None(y));
    }
    let flat: Vec<Row> = rows.iter().map(|r| Row { b: Rat::zero(), ..r.clone() }).collect();
    let way = point(cx, &none, &flat, &[(c.to_vec(), Rat::from(-1))])?;
    let x = point(cx, &none, rows, &[])?;
    match (x, way) {
        (Some(x), Some(d)) if endless(rows, c, &x, &d) => Ok(Lp::Endless),
        _ => cx.refuse(No::Unsupported, UNCLEAR),
    }
}
/// The best whole numbers: the problem without that demand gives a bound, and where its point is broken it is cut into two.
pub struct Search {
    pub best: Option<(Vec<Rat>, Rat)>,
    /// Parts that were closed, each by a bound or a contradiction that was tried.
    pub closed: usize,
    /// If not everything was looked at: nothing better than this can be in the rest.
    pub open: Option<Rat>,
}
const PARTS: usize = 1500;
pub fn search(cx: &mut Cx, p: &Plan) -> R<Search> {
    let rows = p.rows();
    let lattice = p.whole.iter().zip(&p.c).all(|(w, c)| *w || c.is_zero());
    let step = lattice.then(|| {
        let den = p.c.iter().fold(Int::ONE, |d, c| d.lcm(c.den()));
        Rat::new(p.c.iter().fold(Int::ZERO, |d, c| d.gcd((c * &Rat::from(den.clone())).num())), den)
    }).filter(|s| !s.is_zero());
    // Values lie on a grid, so that a bound can be moved up to the next of its points
    let up = |v: Rat| match &step { Some(s) => s * &-&Rat::from((-&(&v / s)).floor()), None => v };
    let mut s = Search { best: None, closed: 0, open: None };
    let mut stack: Vec<(Vec<Row>, Option<Rat>)> = vec![(vec![], None)];
    while let Some((more, bound)) = stack.pop() {
        let done = |s: &Search, v: &Rat| s.best.as_ref().is_some_and(|b| *v >= b.1);
        if bound.as_ref().is_some_and(|v| done(&s, v)) { s.closed += 1; continue }
        if s.closed + stack.len() > PARTS {
            let rest = stack.iter().map(|x| &x.1).chain([&bound]).flatten().min().cloned();
            s.open = rest;
            return Ok(s);
        }
        let all: Vec<Row> = rows.iter().chain(&more).cloned().collect();
        let (x, v) = match solve(cx, &p.c, &all)? {
            Lp::None(_) => { s.closed += 1; continue }
            Lp::Endless => return cx.refuse(No::Unsupported, "Without the demand for whole numbers there is no best value: it goes on without end while all conditions hold. Another condition is needed"),
            Lp::Best(x, _) => { let v = up(dot(&p.c, &x)); (x, v) }
        };
        if done(&s, &v) { s.closed += 1; continue }
        let half = Rat::frac(1, 2);
        let broken = (0..x.len()).filter(|j| p.whole[*j] && !x[*j].is_int()).min_by_key(|j| (&(&x[*j] - &Rat::from(x[*j].floor())) - &half).abs());
        let Some(j) = broken else { s.best = Some((x, v)); s.closed += 1; continue };
        let f = Rat::from(x[j].floor());
        let unit = |k: i64| (0..x.len()).map(|i| if i == j { Rat::from(k) } else { Rat::zero() }).collect::<Vec<_>>();
        let low = [&more[..], &[Row { a: unit(-1), b: -&f, equal: false }]].concat();
        let high = [&more[..], &[Row { a: unit(1), b: &f + &Rat::one(), equal: false }]].concat();
        let near_high = &x[j] - &f > half;
        let (first, last) = if near_high { (high, low) } else { (low, high) };
        stack.push((last, Some(v.clone())));
        stack.push((first, Some(v)));
    }
    Ok(s)
}
/// The smallest set of conditions that cannot all be true: taking any one away leaves a point.
fn conflict(cx: &mut Cx, p: &Plan) -> R<Option<Vec<usize>>> {
    let c = vec![Rat::zero(); p.vars.len()];
    let rows = p.rows();
    let Lp::None(y) = solve(cx, &c, &rows)? else { return Ok(None) };
    let mut keep: Vec<usize> = (0..rows.len()).filter(|i| !y[*i].is_zero()).collect();
    for i in keep.clone() {
        let less: Vec<usize> = keep.iter().copied().filter(|k| *k != i).collect();
        let some: Vec<Row> = less.iter().map(|k| rows[*k].clone()).collect();
        if !less.is_empty() && matches!(solve(cx, &c, &some)?, Lp::None(_)) { keep = less }
    }
    Ok(Some(keep))
}
fn impossible(cx: &mut Cx, p: &Plan) -> R<Option<Expr>> {
    if let Some(e) = &p.never {
        return Ok(Some(list(vec![e.clone()])));
    }
    Ok(conflict(cx, p)?.map(|k| list(k.into_iter().map(|i| p.conds[i].said.clone()).collect())))
}
/// Another point with the same value, if the best one is not alone; an empty one if they go on without end.
fn twin(cx: &mut Cx, p: &Plan, x: &[Rat]) -> R<Option<Vec<Rat>>> {
    let n = x.len();
    if n < 2 || n > 12 || p.conds.iter().any(|c| c.strict) { return Ok(None) }
    let rows = [p.rows(), vec![Row { a: p.c.clone(), b: dot(&p.c, x), equal: true }]].concat();
    for j in 0..n {
        for way in [1, -1] {
            let c: Vec<Rat> = (0..n).map(|k| Rat::from(if k == j { way } else { 0 })).collect();
            match solve(cx, &c, &rows)? { Lp::Best(z, _) if z[j] != x[j] => return Ok(Some(z)), Lp::Endless => return Ok(Some(vec![])), _ => {} }
        }
    }
    Ok(None)
}
/// The answer to "maximise ... with ..." where everything is linear.
pub fn answer(cx: &mut Cx, p: &Plan) -> R {
    if let Some(c) = impossible(cx, p)? {
        return cx.refuse(No::Undefined, say!("Nothing keeps all the conditions. These contradict each other, and without any one of them the others go together: {c}", c));
    }
    let name = if p.max { "maximum" } else { "minimum" };
    let place = |x: &[Rat]| p.vars.iter().zip(x).map(|(v, x)| rule(v.to_string(), tidy(x))).collect::<Vec<_>>();
    if p.whole.contains(&true) {
        let s = search(cx, p)?;
        let Some((x, v)) = s.best else {
            return if s.open.is_none() && s.closed <= PARTS { cx.refuse(No::Undefined, "No whole numbers keep all the conditions, though other numbers do") } else { cx.refuse(No::Unsupported, "No whole numbers were found that keep all the conditions, and not every case could be tried") };
        };
        if !holds(&p.rows(), &x) { return cx.refuse(No::Unsupported, UNCLEAR) }
        let mut out = vec![rule(if s.open.is_some() { "best found" } else { name }, tidy(&p.value(&v)))];
        out.extend(place(&x));
        if let Some(b) = s.open.filter(|b| *b < v) {
            out.push(rule("nothing can be better than", tidy(&p.value(&b))));
            cx.rests_on(quod_area::Basis::Sampled);
            cx.note("This is the best that was found and may not be the best there is: the search was stopped");
        } else {
            cx.note(say!("Nothing is better: with the whole numbers divided into parts, {n} in all, in each part a weighted sum of the conditions, tried in fractions, shows it. Other whole numbers may give the same value", n = s.closed));
        }
        return Ok(Out::Done(list(out)));
    }
    let rows = p.rows();
    let (x, y) = match solve(cx, &p.c, &rows)? {
        Lp::Best(x, y) => (x, y),
        Lp::Endless => return cx.refuse(No::Undefined, if p.max { "There is no largest value: it grows without end while all conditions hold" } else { "There is no least value: it falls without end while all conditions hold" }),
        Lp::None(_) => return cx.refuse(No::Undefined, "Nothing keeps all the conditions"),
    };
    let v = p.value(&dot(&p.c, &x));
    // An edge that does not belong to it: with a weight above 0 every best point lies on it
    let tight = |i: usize| dot(&rows[i].a, &x) == rows[i].b;
    if let Some(i) = (0..rows.len()).find(|i| p.conds[*i].strict && tight(*i)) {
        let c = &p.conds[i].said;
        if y[i].is_zero() {
            return cx.refuse(No::Unsupported, say!("The best points lie at the edge that {c} leaves out. Write it with <= or >=", c));
        }
        return cx.refuse(No::Undefined, say!("The value comes as close to {v} as one likes and never reaches it, because {c} leaves out the edge. With <= or >= the answer is {v}", v = tidy(&v), c));
    }
    let mut out = vec![rule(name, tidy(&v))];
    out.extend(place(&x));
    let own = |i: usize| { let r = &p.conds[i].row; r.b.is_zero() && r.a.iter().filter(|x| !x.is_zero()).count() == 1 };
    let binds: Vec<usize> = (0..rows.len()).filter(|i| tight(*i)).collect();
    let real: Vec<Expr> = binds.iter().filter(|i| !own(**i)).map(|i| p.conds[*i].said.clone()).collect();
    if !real.is_empty() { out.push(rule("limits that hold it back", list(real))) }
    for i in (0..rows.len()).filter(|i| !y[*i].is_zero() && !own(*i)) {
        let d = if p.conds[i].turned != p.max { -&y[i] } else { y[i].clone() };
        out.push(rule(format!("one more on the right of {}", p.conds[i].said), tidy(&d)));
    }
    if binds.len() > x.len() {
        cx.note("More limits meet here than are needed, so what one more unit brings holds for a small change in one direction only, or for none");
    }
    match twin(cx, p, &x)? {
        Some(z) if z.is_empty() => cx.note("This is not the only best place: the value stays the same along a line that goes on without end"),
        Some(z) => cx.note(say!("This is not the only best place: {z} gives the same value, and so does everything between the two", z = Expr::str(p.vars.iter().zip(&z).map(|(v, z)| format!("{v} = {}", tidy(z))).collect::<Vec<_>>().join(", ")))),
        None => {}
    }
    let free = p.free();
    if !free.is_empty() {
        cx.note(say!("Nothing says that {l} cannot be below 0", l = Expr::str(free.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "))));
    }
    cx.note(if p.max { "Nothing is better: the conditions, added up with their weights, say that no value is larger. This was tried in fractions" } else { "Nothing is better: the conditions, added up with their weights, say that no value is smaller. This was tried in fractions" });
    Ok(Out::Done(list(out)))
}
pub fn conflicts(cx: &mut Cx, a: &[Expr]) -> R {
    let vars = letters(&Expr::from(0), &a[0]);
    let Some(p) = Plan::of(&Expr::from(0), &a[0], vars, false) else { return cx.refuse(No::Unsupported, "Only sums of letters with numbers in front can be compared here, such as x + 2 y <= 7") };
    if let Some(c) = impossible(cx, &p)? {
        cx.note("Added up with their weights they say that 0 is larger than 0. Take away any one of them and the others go together");
        return Ok(Out::Done(list(vec![rule("possible", Expr::str("no")), rule("these contradict each other", c)])));
    }
    let s = if p.whole.contains(&true) { search(cx, &p)?.best.map(|b| b.0) } else {
        match solve(cx, &p.c, &p.rows())? { Lp::Best(x, _) => Some(x), _ => None }
    };
    let Some(x) = s else { return cx.refuse(No::Undefined, "Some numbers keep all the conditions, but no whole numbers do, or none were found") };
    if p.conds.iter().any(|c| c.strict && dot(&c.row.a, &x) == c.row.b) {
        return cx.refuse(No::Unsupported, "They go together at the edge at least; whether also with < in place of <= is not settled here");
    }
    let mut out = vec![rule("possible", Expr::str("yes"))];
    out.extend(p.vars.iter().zip(&x).map(|(v, x)| rule(format!("for example {v}"), tidy(x))));
    Ok(Out::Done(list(out)))
}
