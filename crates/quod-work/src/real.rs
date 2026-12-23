//! Values at a point, over the real numbers, with proof.
//!
//! Every function here answers only what it can prove: `None` always means "not settled".
//! Rational values are exact; the others are enclosed by interval arithmetic
//! (`quod_engine::numeric::ball`), and a zero is reported only when `quod_check` proves it.
use quod_engine::numeric;
use quod_expr::{Expr, Node};
use quod_num::{Ball, Int, Rat};

pub fn call(h: &str, a: &[&Expr]) -> Expr {
    Expr::call(h, a.iter().map(|x| (*x).clone()).collect())
}
pub fn minus(a: &Expr, b: &Expr) -> Expr {
    if b.is_int(0) {
        return a.clone();
    }
    Expr::call("Plus", vec![a.clone(), neg(b)])
}
pub fn neg(a: &Expr) -> Expr {
    match a.as_rat() {
        Some(r) => Expr::rat(-r),
        None => Expr::call("Times", vec![Expr::from(-1), a.clone()]),
    }
}
pub fn times(a: &Expr, b: &Expr) -> Expr {
    call("Times", &[a, b])
}
pub fn pow(a: &Expr, r: Rat) -> Expr {
    Expr::call("Power", vec![a.clone(), Expr::rat(r)])
}
pub fn has_imaginary(e: &Expr) -> bool {
    e.contains(&Expr::sym("I"))
}

/// Exact rational value of a constant, when it has one that is easy to see.
pub fn rational(e: &Expr) -> Option<Rat> {
    if let Some(r) = e.as_rat() {
        return Some(r);
    }
    let a = e.args();
    match (e.head_name()?, a) {
        ("Plus", _) => a.iter().try_fold(Rat::zero(), |s, t| Some(s + rational(t)?)),
        ("Times", _) => a.iter().try_fold(Rat::one(), |s, t| Some(s * rational(t)?)),
        ("Power", [b, n]) => {
            let (b, n) = (rational(b)?, rational(n)?);
            let k = n.num().to_i64().filter(|k| k.abs() <= 400)?;
            if b.is_zero() {
                return if k > 0 { Some(b) } else { None };
            }
            if (b.num().bits() + b.den().bits()) as u64 * k.unsigned_abs() > 20_000 {
                return None;
            }
            root(&b, n.den().to_u64()?).map(|r| r.pow(k))
        }
        ("Sqrt", [b]) => root(&rational(b)?, 2),
        ("Abs", [u]) => Some(rational(u)?.abs()),
        ("Factorial", [n]) => {
            let n = rational(n)?.to_i64().filter(|n| (0..=300).contains(n))?;
            Some(Rat::from(Int::factorial(n as u64)))
        }
        ("Exp" | "Cos", [u]) if rational(u)?.is_zero() => Some(Rat::one()),
        ("Sin" | "Tan" | "ArcSin" | "ArcTan", [u]) if rational(u)?.is_zero() => Some(Rat::zero()),
        ("Log", [u]) if rational(u)?.is_one() => Some(Rat::zero()),
        _ => None,
    }
}
fn root(b: &Rat, d: u64) -> Option<Rat> {
    if d == 1 {
        return Some(b.clone());
    }
    if d > 12 || b.is_neg() {
        return None; // the real cube root of a negative number is a matter of convention
    }
    let (n, m) = (b.num().root(d), b.den().root(d));
    if n.pow(d) == *b.num() && m.pow(d) == *b.den() { Some(Rat::new(n, m)) } else { None }
}

/// Simple rewriting that is true everywhere: log_b(u) as a quotient of natural logarithms.
pub fn plain_logs(e: &Expr) -> Expr {
    if e.is_atom() {
        return e.clone();
    }
    let a: Vec<Expr> = e.args().iter().map(plain_logs).collect();
    match (e.head_name(), &a[..]) {
        (Some("Sin" | "Cos" | "Tan"), [u]) => of_inverse(e.head_name().unwrap(), u).unwrap_or_else(|| Expr::call(e.head_name().unwrap(), a.clone())),
        (Some("Log"), [b, u]) => times(&call("Log", &[u]), &pow(&call("Log", &[b]), Rat::from(-1))),
        (Some(h), _) => Expr::call(h, a),
        _ => e.clone(),
    }
}
/// sin, cos or tan of k*Pi ± arcsin/arccos/arctan u, written without them (Abramowitz and
/// Stegun 4.4.31-33; the forms used hold for all real u where the inverse is real).
fn of_inverse(f: &str, u: &Expr) -> Option<Expr> {
    let ts = u.args_of("Plus").map_or(vec![u.clone()], |v| v.to_vec());
    let mut turns = Rat::zero();
    let mut rest: Option<(i32, Expr)> = None;
    for t in ts {
        if t.is_sym("Pi") {
            turns = turns + Rat::one();
            continue;
        }
        let (k, v) = match t.args_of("Times") {
            Some([k, v]) if k.as_rat().is_some() => (k.as_rat()?, v.clone()),
            _ => (Rat::one(), t.clone()),
        };
        if v.is_sym("Pi") {
            turns = turns + k;
        } else if rest.is_none() && k.abs().is_one() && matches!(v.head_name(), Some("ArcSin" | "ArcCos" | "ArcTan")) && v.args().len() == 1 {
            rest = Some((k.num().signum(), v));
        } else {
            return None;
        }
    }
    let (s, v) = rest?;
    if !turns.is_int() {
        return None;
    }
    let odd = !(&turns * &Rat::frac(1, 2)).is_int();
    let z = &v.args()[0];
    let one = Expr::from(1);
    let half = Rat::frac(1, 2);
    let sq = times(z, z);
    let (c, d) = (pow(&minus(&one, &sq), half.clone()), pow(&Expr::call("Plus", vec![one.clone(), sq.clone()]), half));
    let inv = |t: &Expr| pow(t, Rat::from(-1));
    let (sin, cos) = match v.head_name()? {
        "ArcSin" => (z.clone(), c),
        "ArcCos" => (c, z.clone()),
        _ => (times(z, &inv(&d)), inv(&d)),
    };
    let sin = if (s < 0) != odd { neg(&sin) } else { sin };
    let cos = if odd { neg(&cos) } else { cos };
    Some(quod_engine::arith::canon(&match f {
        "Sin" => sin,
        "Cos" => cos,
        _ if v.head_name() == Some("ArcTan") => if s < 0 { neg(z) } else { z.clone() },
        _ => times(&sin, &inv(&cos)),
    }))
}
thread_local! {
    static BUDGET: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static SEEN: std::cell::RefCell<std::collections::BTreeMap<String, Option<i32>>> = const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}
/// Work allowed for one report; when it runs out, sign tests answer "unknown".
pub fn refill() {
    BUDGET.with(|b| b.set(300_000));
    SEEN.with(|m| m.borrow_mut().clear());
}
pub fn spend(n: u32) -> bool {
    BUDGET.with(|b| {
        let left = b.get();
        b.set(left.saturating_sub(n));
        left >= n
    })
}
/// Proven sign of a real constant.
pub fn sign(e: &Expr) -> Option<i32> {
    if let Some(r) = rational(e) {
        return Some(r.num().signum());
    }
    if e.leaves() > 400 || has_imaginary(e) {
        return None;
    }
    let e = plain_logs(e);
    match rational(&e) {
        Some(r) => Some(r.num().signum()),
        None => {
            let key = e.to_string();
            if let Some(v) = SEEN.with(|m| m.borrow().get(&key).copied()) {
                return v;
            }
            let v = hard_sign(&e);
            SEEN.with(|m| m.borrow_mut().insert(key, v));
            v
        }
    }
}
/// Does it contain a power such as e^50000? Its digits would take seconds to work out.
fn huge(e: &Expr) -> bool {
    e.args().iter().any(huge)
        || e.args_of("Power").is_some_and(|a| match a[1].as_rat() {
            Some(r) => r.abs() > Rat::from(5000),
            None => numeric::ball(&a[1], &[], 60).is_none_or(|b| b.to_f64().abs() > 2000.0),
        })
        || matches!(e.head_name(), Some("Exp" | "Sinh" | "Cosh" | "Tanh")) && numeric::ball(&e.args()[0], &[], 60).is_none_or(|b| b.to_f64().abs() > 2000.0)
}
/// The engine's own test climbs to 3000 bits, too slow for hundreds of candidates.
fn hard_sign(e: &Expr) -> Option<i32> {
    if huge(e) {
        return None;
    }
    let w = e.leaves() as u32;
    for p in [80, 300] {
        if !spend(w * p / 80) {
            return None;
        }
        if let Some(v) = numeric::ball(e, &[], p as usize)?.sign() {
            return Some(v);
        }
    }
    if !spend(20 * w) {
        return None;
    }
    if quod_check::prove_zero(e) { Some(0) } else { None }
}
/// Is it proved to be smaller than 10^-60?
pub fn tiny(e: &Expr) -> bool {
    let e = plain_logs(e);
    if huge(&e) || !spend(4 * e.leaves() as u32) {
        return false;
    }
    let eps = Int::ONE.shl(100);
    numeric::ball(&e, &[], 300).is_some_and(|b| b.lo().abs() < eps && b.hi().abs() < eps)
}
/// Does this constant expression name a real number? `Some(false)` is a proof that it does not.
pub fn defined(e: &Expr) -> Option<bool> {
    if rational(e).is_some() {
        return Some(true);
    }
    let all = |a: &[Expr]| {
        let mut ok = Some(true);
        for t in a {
            match defined(t) {
                Some(true) => {}
                Some(false) => return Some(false),
                None => ok = None,
            }
        }
        ok
    };
    match e.node() {
        Node::Int(_) | Node::Rat(_) | Node::Dec(..) => return Some(true),
        Node::Sym(s) => return if matches!(s.name(), "Pi" | "E" | "Degree" | "GoldenRatio") { Some(true) } else { None },
        Node::Fn(..) => {}
        _ => return None,
    }
    let a = e.args();
    let inner = all(a);
    if inner != Some(true) {
        return inner;
    }
    match (e.head_name()?, a) {
        ("Plus" | "Times" | "Abs" | "Sin" | "Cos" | "Exp" | "ArcTan" | "Sinh" | "Cosh" | "Tanh" | "ArcSinh" | "Erf", _) => Some(true),
        ("Power", [b, n]) => {
            if b.is_sym("E") {
                return Some(true);
            }
            let s = sign(b)?;
            let Some(r) = rational(n) else { return if s > 0 { Some(true) } else { None } };
            match s {
                1 => Some(true),
                0 if r.is_zero() => None,
                0 => Some(!r.is_neg()),
                _ if r.is_int() => Some(true),
                _ if r.den().is_even() => Some(false),
                _ => None,
            }
        }
        ("Sqrt", [b]) => Some(sign(b)? >= 0),
        ("Log", [u]) => Some(sign(u)? > 0),
        ("Log", [b, u]) => Some(sign(b)? > 0 && sign(u)? > 0 && sign(&minus(b, &Expr::from(1)))? != 0),
        ("Tan" | "Sec", [u]) => Some(sign(&call("Cos", &[u]))? != 0),
        ("Cot" | "Csc", [u]) => Some(sign(&call("Sin", &[u]))? != 0),
        ("ArcSin" | "ArcCos", [u]) => Some(sign(&minus(&Expr::from(1), &pow(u, Rat::from(2))))? >= 0),
        _ => None,
    }
}
/// Engine notation as it is written on paper: Sqrt[3] becomes √(3), Log[2] ln(2), E e.
pub fn human(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i].is_alphabetic() {
            let st = i;
            while i < c.len() && c[i].is_alphanumeric() {
                i += 1;
            }
            let w: String = c[st..i].iter().collect();
            let call = c.get(i) == Some(&'[');
            o += &match w.as_str() {
                "Pi" => "π".to_string(),
                "E" => "e".into(),
                "I" => "i".into(),
                "Infinity" => "∞".into(),
                "Degree" => "°".into(),
                "Sqrt" if call => "√".into(),
                "Log" if call => "ln".into(),
                _ if call && w.len() > 1 => w.to_lowercase(),
                _ => w,
            };
            continue;
        }
        o.push(match c[i] {
            '[' => '(',
            ']' => ')',
            t => t,
        });
        i += 1;
    }
    o.replace("!=", "≠").replace(">=", "≥").replace("<=", "≤")
}
/// A readable value: exact when short, otherwise a decimal marked "about".
pub fn show(e: &Expr) -> String {
    if let Some(r) = rational(e) {
        let t = r.to_string();
        if t.len() <= 14 {
            return t;
        }
        return format!("about {}", decimal(r.to_f64()));
    }
    match numeric::ball_const(&plain_logs(e), 120) {
        Some(b) => format!("about {}", decimal(b.to_f64())),
        None => human(&e.to_string()),
    }
}
/// The point itself: short exact forms stay as they are.
pub fn show_point(e: &Expr) -> String {
    if e.is_number() || e.leaves() <= 14 { human(&e.to_string()) } else { show(e) }
}
pub fn decimal(v: f64) -> String {
    if v == 0.0 || (1e-3..1e7).contains(&v.abs()) {
        let d = (5 - v.abs().max(1e-3).log10().floor() as i32).clamp(0, 8) as usize;
        let t = format!("{v:.d$}");
        return if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    }
    format!("{v:.4e}")
}

/// Replace each decimal in `decs` by a name bound to the range of numbers it could have been
/// rounded or cut off from.
pub fn loosen(e: &Expr, decs: &[(Rat, Rat)], env: &mut Vec<(Expr, Ball)>, p: usize) -> Expr {
    if let Some(r) = e.as_rat() {
        for (v, ulp) in decs {
            if r.abs() == *v {
                let key = Expr::sym(&format!("\u{1}{v}"));
                if !env.iter().any(|(k, _)| *k == key) {
                    env.push((key.clone(), Ball::interval(&(v - ulp), &(v + ulp), p)));
                }
                return if r.is_neg() { neg(&key) } else { key };
            }
        }
        return e.clone();
    }
    match e.node() {
        Node::Fn(h, a) => Expr::apply(h.clone(), a.iter().map(|t| loosen(t, decs, env, p)).collect()),
        _ => e.clone(),
    }
}

/// Relation between two sides.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rel {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}
impl Rel {
    pub fn holds(self, s: i32) -> bool {
        match self {
            Rel::Eq => s == 0,
            Rel::Ne => s != 0,
            Rel::Lt => s < 0,
            Rel::Le => s <= 0,
            Rel::Gt => s > 0,
            Rel::Ge => s >= 0,
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Rel::Eq => "=",
            Rel::Ne => "≠",
            Rel::Lt => "<",
            Rel::Le => "≤",
            Rel::Gt => ">",
            Rel::Ge => "≥",
        }
    }
}
/// A statement about unknowns. It is false wherever one of its sides is undefined.
#[derive(Clone, PartialEq, Debug)]
pub enum Form {
    All,
    None,
    Atom(Expr, Rel, Expr),
    And(Vec<Form>),
    Or(Vec<Form>),
}
impl Form {
    pub fn eq(a: &Expr, b: &Expr) -> Form {
        Form::Atom(a.clone(), Rel::Eq, b.clone())
    }
    pub fn and(v: Vec<Form>) -> Form {
        if v.len() == 1 { v.into_iter().next().unwrap() } else if v.is_empty() { Form::All } else { Form::And(v) }
    }
    pub fn or(v: Vec<Form>) -> Form {
        if v.len() == 1 { v.into_iter().next().unwrap() } else if v.is_empty() { Form::None } else { Form::Or(v) }
    }
    pub fn atoms(&self) -> Vec<(&Expr, Rel, &Expr)> {
        match self {
            Form::All | Form::None => vec![],
            Form::Atom(a, r, b) => vec![(a, *r, b)],
            Form::And(v) | Form::Or(v) => v.iter().flat_map(|f| f.atoms()).collect(),
        }
    }
    pub fn map(&self, g: &mut dyn FnMut(&Expr) -> Expr) -> Form {
        match self {
            Form::Atom(a, r, b) => Form::Atom(g(a), *r, g(b)),
            Form::And(v) => Form::And(v.iter().map(|f| f.map(g)).collect()),
            Form::Or(v) => Form::Or(v.iter().map(|f| f.map(g)).collect()),
            f => f.clone(),
        }
    }
    pub fn vars(&self) -> Vec<Expr> {
        let mut out: Vec<Expr> = vec![];
        for (a, _, b) in self.atoms() {
            for v in a.variables().into_iter().chain(b.variables()) {
                if !out.contains(&v) {
                    out.push(v);
                }
            }
        }
        out
    }
    pub fn at(&self, env: &[(Expr, Expr)]) -> Form {
        self.map(&mut |e| subst(e, env))
    }
    /// Proven truth value of a statement without free variables.
    pub fn truth(&self) -> Option<bool> {
        match self {
            Form::All => Some(true),
            Form::None => Some(false),
            Form::Atom(a, r, b) => match (defined(a), defined(b)) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (Some(true), Some(true)) => Some(r.holds(sign(&minus(a, b))?)),
                _ => None,
            },
            Form::And(v) => {
                let t: Vec<_> = v.iter().map(|f| f.truth()).collect();
                if t.contains(&Some(false)) { Some(false) } else if t.contains(&None) { None } else { Some(true) }
            }
            Form::Or(v) => {
                let t: Vec<_> = v.iter().map(|f| f.truth()).collect();
                if t.contains(&Some(true)) { Some(true) } else if t.contains(&None) { None } else { Some(false) }
            }
        }
    }
    /// "x = c", "x < c", or several of these joined, for one letter.
    pub fn solved(&self, x: &Expr) -> bool {
        match self {
            Form::All | Form::None => true,
            _ => self.atoms().iter().all(|(a, _, b)| (*a == x && !b.contains(x)) || (*b == x && !a.contains(x))),
        }
    }
}
impl std::fmt::Display for Form {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let join = |v: &[Form], s: &str| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(s);
        match self {
            Form::All => write!(f, "every real number"),
            Form::None => write!(f, "no solution"),
            Form::Atom(a, r, b) => write!(f, "{a} {} {b}", r.text()),
            Form::And(v) => write!(f, "{}", join(v, " and ")),
            Form::Or(v) => write!(f, "{}", join(v, " or ")),
        }
    }
}
pub fn subst(e: &Expr, env: &[(Expr, Expr)]) -> Expr {
    if env.is_empty() {
        return e.clone();
    }
    if let Some((_, v)) = env.iter().find(|(k, _)| k == e) {
        return v.clone();
    }
    match e.node() {
        Node::Fn(h, a) => Expr::apply(h.clone(), a.iter().map(|t| subst(t, env)).collect()),
        _ => e.clone(),
    }
}
/// Places where e changes sign between -50 and 50 and is small: likely roots, found by sampling. Evidence, not proof.
pub fn scan_roots(e: &Expr, x: &Expr) -> Vec<f64> {
    if e.variables().iter().any(|v| v != x) {
        return vec![];
    }
    let g = |t: f64| numeric::at(e, x, t);
    let mut out: Vec<f64> = vec![];
    let n = 20_000;
    let pt = |k: i32| -50.0 + 100.0 * k as f64 / n as f64 + 1.234e-7;
    for k in 0..n {
        let (mut a, mut b) = (pt(k), pt(k + 1));
        let (Some(mut fa), Some(fb)) = (g(a), g(b)) else { continue };
        if fa * fb > 0.0 {
            continue;
        }
        for _ in 0..80 {
            let m = (a + b) / 2.0;
            let Some(fm) = g(m) else { break };
            if fa * fm <= 0.0 { b = m } else { a = m; fa = fm }
        }
        let r = (a + b) / 2.0;
        // A pole also changes sign; a root has a small value.
        if g(r).is_some_and(|v| v.abs() < 1e-6 * (1.0 + r.abs())) {
            out.push(if r.abs() < 1e-14 { 0.0 } else { r });
        }
        if out.len() >= 40 {
            break;
        }
    }
    out
}
/// Rough size of the fully expanded expression; symbolic proofs are skipped above a limit.
pub fn weight(e: &Expr) -> f64 {
    match (e.head_name(), e.args()) {
        (Some("Plus"), a) => a.iter().map(weight).sum(),
        (Some("Times"), a) => a.iter().map(weight).product(),
        (Some("Power"), [b, n]) => {
            let k = if n.variables().is_empty() { numeric::eval(n, &[]).map_or(1.0, |v| v.abs()) } else { 1.0 };
            let w = weight(b).max(weight(n));
            if k.is_nan() || k > 1e5 {
                return f64::INFINITY;
            }
            let digits = if b.is_number() { k / 40.0 } else { k / 4.0 };
            if w > 1.0 { w.powf(k.min(60.0)).max(digits) } else { digits.max(w) }
        }
        (Some(_), a) => a.iter().map(weight).fold(1.0, f64::max),
        _ => 1.0,
    }
}
pub fn heavy(e: &Expr) -> bool {
    // NaN counts as heavy.
    e.leaves() > 500 || !(weight(e) <= 1500.0)
}
