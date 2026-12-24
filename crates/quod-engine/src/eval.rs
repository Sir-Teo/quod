//! The evaluator: user definitions, control flow, lists, and dispatch to the algorithms.
use crate::arith::*;
use crate::pattern::{fill, first_match, head_of};
use crate::{cases, diff, discrete, funcs, integrate, numeric, ode, series, simplify as sp, solve};
use quod_expr::{cmp, sym, Expr, Node, Sym};
use quod_num::{prime, work, Int, Rat};
use std::collections::HashMap;
use std::sync::Arc;

pub enum Stop {
    Error(String),
    Return(Expr),
    Break,
    Continue,
    Throw(Expr),
}
type R = Result<Expr, Stop>;
fn err<T>(m: impl Into<String>) -> Result<T, Stop> {
    Err(Stop::Error(m.into()))
}

/// Gives the value of a call or a name that belongs to the host; `None` if there is none and the computation must end.
pub type Host<'h> = &'h mut dyn FnMut(&Expr) -> Option<Expr>;
pub struct Engine<'h> {
    own: HashMap<Sym, Expr>,
    /// Shared, so that a call can go through its rules while they are being redefined.
    down: HashMap<Sym, Arc<Vec<(Expr, Expr)>>>,
    depth: usize,
    pub ops: u64,
    pub limit: u64,
    uniq: usize,
    pub printed: Vec<String>,
    pub history: Vec<Expr>,
    /// Caveats about the last result that the user must see, such as a factorization that may
    /// not be complete. Cleared by each `run`.
    pub warnings: Vec<String>,
    /// Where the engine works for another evaluator: who knows the names and functions that it does not.
    host: Option<Host<'h>>,
    /// Names that stand for all numbers at the moment, and whether only for whole ones.
    free: Vec<(Sym, bool)>,
}
impl Default for Engine<'_> {
    fn default() -> Self {
        Engine::new()
    }
}
/// How many leading arguments are held: 0 none, 1 first, 2 all, 3 all but the first.
fn hold(h: &str) -> u8 {
    match h {
        "Set" | "AddTo" | "SubtractFrom" | "TimesBy" | "DivideBy" | "Increment" | "Decrement" => 1,
        "SetDelayed" | "Module" | "With" | "Block" | "Table" | "Do" | "Function" | "Hold" | "HoldForm" | "While" | "For"
        | "RuleDelayed" | "And" | "Or" | "CompoundExpression" | "Clear" | "Sum" | "Product" | "Plot" | "HoldPattern" | "Pattern"
        | "Catch" | "NIntegrate" | "Which" | "Piecewise" => 2,
        "If" | "Condition" | "Switch" => 3,
        _ => 0,
    }
}
fn listable(h: &str) -> bool {
    matches!(
        h,
        "Plus" | "Times" | "Power" | "Sqrt" | "Exp" | "Log" | "Abs" | "Sign" | "Floor" | "Ceiling" | "Round" | "Factorial" | "Gamma" | "Mod"
            | "Quotient" | "Binomial" | "PrimeQ" | "EvenQ" | "OddQ" | "Prime" | "Fibonacci" | "GCD" | "LCM" | "Re" | "Im" | "Conjugate" | "Erf"
            | "Minus" | "Subtract" | "Divide" | "Cbrt" | "EulerPhi" | "FactorInteger" | "Divisors" | "IntegerDigits" | "Simplify" | "Expand" | "Factor" | "Together" | "Apart"
    ) || numeric::supported(h)
}
/// Work allowed for one top-level evaluation: a few seconds (see `quod_num::work`).
pub const WORK: u64 = 1_500_000_000;
/// A sum over more numbers than this is added up by a formula if there is one.
const LONG: usize = 20_000;
/// Work allowed for one integer factorization before it reports the part it could not split.
pub const FACTOR_WORK: u64 = 250_000_000;
/// Browsers give WebAssembly far less stack than a native thread has.
const MAX_DEPTH: usize = if cfg!(target_arch = "wasm32") { 1000 } else { 20_000 };

impl<'h> Engine<'h> {
    pub fn new() -> Engine<'h> {
        Engine { own: HashMap::new(), down: HashMap::new(), depth: 0, ops: 0, limit: 50_000_000, uniq: 0, printed: vec![], history: vec![], warnings: vec![], host: None, free: vec![] }
    }
    /// An engine that lends its built-in functions to another evaluator. The arguments are evaluated already; names,
    /// functions given as arguments and everything that is not built in are the host's.
    pub fn hosted(host: Host<'h>) -> Engine<'h> {
        Engine { host: Some(host), ..Engine::new() }
    }
    /// The value of a call whose arguments are values already, or `None` if it stands for itself. The arguments are
    /// brought into this engine's own normal form first, so that the order of a sum does not count as a change.
    pub fn lend(&mut self, name: &str, args: &[Expr]) -> Result<Option<Expr>, String> {
        let held = hold(name) == 2;
        let args = args.iter().map(|x| if held { Ok(x.clone()) } else { self.run(x) }).collect::<Result<_, _>>()?;
        let now = Expr::call(name, args);
        self.run(&now).map(|v| Some(v).filter(|v| *v != now))
    }
    fn ask(&mut self, e: &Expr) -> Option<R> {
        let v = self.host.as_mut()?(e);
        Some(v.map_or_else(|| err("This computation was stopped"), Ok))
    }
    pub fn is_defined(&self, e: &Expr) -> bool {
        e.any(&mut |t| t.as_sym().is_some_and(|s| self.own.contains_key(&s) || self.down.contains_key(&s)))
    }
    /// Evaluate at top level, turning control-flow escapes into values or messages.
    pub fn run(&mut self, e: &Expr) -> Result<Expr, String> {
        self.depth = 0;
        self.ops = 0;
        self.free.clear();
        self.warnings.clear();
        let (r, why) = work::limited(WORK, || self.eval(e));
        if let Some(why) = why {
            return Err(why);
        }
        match r {
            Ok(v) | Err(Stop::Return(v)) | Err(Stop::Throw(v)) => Ok(v),
            Err(Stop::Error(m)) => Err(m),
            Err(Stop::Break | Stop::Continue) => Err("Break or Continue was used outside a loop".into()),
        }
    }
    pub fn eval(&mut self, e: &Expr) -> R {
        self.ops += 1;
        if self.ops > self.limit || !work::spend(150) {
            return err("This computation was stopped because it ran too long");
        }
        match e.node() {
            Node::Sym(s) => match self.own.get(s).cloned() {
                Some(v) if v != *e => self.nested(&v),
                None if self.host.is_some() && !is_protected(s.name()) => self.ask(e).unwrap(),
                _ => Ok(e.clone()),
            },
            Node::Fn(..) => self.nested(e),
            _ => Ok(e.clone()),
        }
    }
    fn nested(&mut self, e: &Expr) -> R {
        if self.depth >= MAX_DEPTH {
            return err("Recursion went too deep. Is a base case missing?");
        }
        self.depth += 1;
        let r = match e.node() {
            Node::Fn(h, a) => self.call(e, h, a),
            _ => self.eval(e),
        };
        self.depth -= 1;
        r
    }
    fn call(&mut self, e: &Expr, h: &Expr, a: &[Expr]) -> R {
        let h = self.eval(h)?;
        let name = h.as_sym().map_or("", |s| s.name());
        let held = hold(name);
        if let ("ReplaceAll", [f, r]) = (name, a) {
            if let Some(v) = self.numbers_first(f, r)? {
                return Ok(v);
            }
        }
        if let ("Assuming", [c, body]) = (name, a) {
            if let Some(v) = self.numbers_assumed(c, body)? {
                return Ok(v);
            }
        }
        let ready = self.prepared(name, a)?;
        let mut args = ready.unwrap_or_else(|| Vec::with_capacity(a.len()));
        for (k, x) in a.iter().enumerate().skip(args.len()) {
            let keep = held == 2 || (held == 1 && k == 0) || (held == 3 && k > 0);
            let v = if keep { x.clone() } else { self.eval(x)? };
            match v.args_of("Sequence") {
                Some(s) if held != 2 => args.extend_from_slice(s),
                _ => args.push(v),
            }
        }
        if let Some(m) = arity_message(name, args.len()) {
            return err(m);
        }
        if self.host.is_some() && builtin_info(name).is_none() {
            return self.ask(&Expr::apply(h, args)).unwrap();
        }
        if let Some([params @ .., body]) = h.args_of("Function") {
            return self.apply_function(params, body, &args);
        }
        if listable(name) && args.iter().any(|x| x.args_of("List").is_some()) {
            let n = args.iter().filter_map(|x| x.args_of("List")).map(|l| l.len()).max().unwrap();
            if args.iter().filter_map(|x| x.args_of("List")).any(|l| l.len() != n) {
                return err(format!("{name} was given lists of different lengths"));
            }
            let rows: Result<Vec<Expr>, Stop> = (0..n)
                .map(|k| {
                    let row = args.iter().map(|x| x.args_of("List").map_or(x.clone(), |l| l[k].clone())).collect();
                    self.eval(&Expr::apply(h.clone(), row))
                })
                .collect();
            return Ok(Expr::list(rows?));
        }
        let now = Expr::apply(h.clone(), args.clone());
        // User definitions attach to the outermost symbol, so f[x_][y_] := ... works too.
        let mut base = h.clone();
        while let Node::Fn(g, _) = base.clone().node() {
            base = g.clone();
        }
        if let Some(sym) = base.as_sym() {
            if let Some(rules) = self.down.get(&sym).cloned() {
                if !self.free.is_empty() {
                    if let Some(v) = self.by_cases(&rules, &now)? {
                        return Ok(v);
                    }
                }
                for (p, rhs) in rules.iter() {
                    if let Some(b) = first_match(self, p, &now) {
                        return match self.eval(&fill(rhs, &b)) {
                            Err(Stop::Return(v)) => Ok(v),
                            r => r,
                        };
                    }
                }
            }
        }
        if name.is_empty() {
            return self.apply_other(&h, args);
        }
        if !self.free.is_empty() {
            if let Some(v) = self.undecided(name, &args)? {
                return Ok(v);
            }
        }
        match self.builtin(name, &args)? {
            Some(v) => Ok(v),
            None if held == 2 => Ok(if now == *e { e.clone() } else { now }),
            None => Ok(funcs::apply(name, args)),
        }
    }
    fn apply_other(&mut self, h: &Expr, args: Vec<Expr>) -> R {
        // Derivative[n][f][x] for a defined f
        if let (Node::Fn(d, g), [x]) = (h.node(), &args[..]) {
            if d.head_name() == Some("Derivative") && g.len() == 1 {
                let n = d.args()[0].as_i64().unwrap_or(1);
                let v = self.fresh("x");
                let call = Expr::apply(g[0].clone(), vec![v.clone()]);
                let fv = self.open(&call, std::slice::from_ref(&v), false)?;
                if !fv.contains(&call) {
                    let (r, fits) = cases::derivatives(&fv, &[(v.clone(), n.clamp(0, 1000) as u32)]);
                    // Where two cases meet there may be no slope.
                    for c in fits {
                        if self.eval(&c.subst_raw(&v, x))?.is_sym("False") {
                            return Ok(s("Indeterminate"));
                        }
                    }
                    return self.eval(&r.subst_raw(&v, x));
                }
            }
        }
        Ok(Expr::apply(h.clone(), args))
    }
    fn fresh(&mut self, n: &str) -> Expr {
        self.uniq += 1;
        s(&format!("{}${}", n.split('$').next().unwrap(), self.uniq))
    }
    fn apply_function(&mut self, params: &[Expr], body: &Expr, args: &[Expr]) -> R {
        if params.is_empty() {
            fn slots(e: &Expr, a: &[Expr]) -> Expr {
                match (e.head_name(), e.args()) {
                    (Some("Slot"), [n]) => n.as_i64().and_then(|n| a.get(n as usize - 1).cloned()).unwrap_or_else(|| e.clone()),
                    (Some("SlotSequence"), [n]) => Expr::call("Sequence", a.get(n.as_i64().unwrap_or(1) as usize - 1..).unwrap_or(&[]).to_vec()),
                    (Some("Function"), [_]) => e.clone(),
                    _ => match e.node() {
                        Node::Fn(h, v) => Expr::apply(slots(h, a), v.iter().map(|x| slots(x, a)).collect()),
                        _ => e.clone(),
                    },
                }
            }
            return self.eval(&slots(body, args));
        }
        let ps = params[0].args_of("List").map_or(vec![params[0].clone()], |v| v.to_vec());
        if args.len() < ps.len() {
            return err(format!("This function needs {} arguments but got {}", ps.len(), args.len()));
        }
        let b = ps.iter().filter_map(|p| p.as_sym()).zip(args.iter().cloned()).collect();
        self.eval(&fill(body, &b))
    }
    pub fn apply(&mut self, g: &Expr, a: Vec<Expr>) -> R {
        let e = Expr::apply(g.clone(), a);
        self.ask(&e).unwrap_or_else(|| self.eval(&e))
    }
    fn truth(&mut self, e: &Expr) -> Result<Option<bool>, Stop> {
        let v = self.eval(e)?;
        Ok(if v.is_sym("True") { Some(true) } else if v.is_sym("False") { Some(false) } else { None })
    }
    fn assign(&mut self, l: &Expr, r: &Expr, delayed: bool) -> Result<(), Stop> {
        match l.node() {
            Node::Sym(s) => {
                if is_protected(s.name()) {
                    return err(protected_message(s.name()));
                }
                self.own.insert(*s, r.clone());
                Ok(())
            }
            Node::Fn(h, a) if h.is_sym("List") => {
                let Some(v) = r.args_of("List").filter(|v| v.len() == a.len()) else {
                    return err("Both sides of a list assignment need the same length");
                };
                for (x, y) in a.iter().zip(v) {
                    self.assign(x, y, delayed)?;
                }
                Ok(())
            }
            Node::Fn(h, a) if h.is_sym("Part") => {
                let Some(y) = a[0].as_sym() else { return err("Only parts of a named list can be assigned") };
                let cur = self.eval(&a[0])?;
                let idx: Result<Vec<Expr>, Stop> = a[1..].iter().map(|x| self.eval(x)).collect();
                fn put(e: &Expr, ix: &[Expr], v: &Expr) -> Option<Expr> {
                    let Some(i0) = ix.first() else { return Some(v.clone()) };
                    let Node::Fn(h, a) = e.node() else { return None };
                    let n = i0.as_i64()?;
                    let k = if n < 0 { a.len() as i64 + n } else { n - 1 };
                    let mut a = a.to_vec();
                    let slot = a.get_mut(usize::try_from(k).ok()?)?;
                    *slot = put(slot, &ix[1..], v)?;
                    Some(Expr::apply(h.clone(), a))
                }
                let Some(v) = put(&cur, &idx?, r) else { return err("That part does not exist") };
                self.own.insert(y, v);
                Ok(())
            }
            Node::Fn(..) => {
                // f[x_] := v /; c is the same as f[x_] /; c := v
                let (l, r) = &match r.args_of("Condition").filter(|_| delayed) {
                    Some([v, c]) => (Expr::call("Condition", vec![l.clone(), c.clone()]), v.clone()),
                    _ => (l.clone(), r.clone()),
                };
                let (pat, rhs) = match l.args_of("Condition") {
                    Some([p, _]) => (l.clone(), (p.clone(), r.clone())),
                    _ => (l.clone(), (l.clone(), r.clone())),
                };
                let mut base = rhs.0.clone();
                while let Node::Fn(g, _) = base.clone().node() {
                    base = g.clone();
                }
                let Some(y) = base.as_sym() else { return err("This can't be given a definition") };
                if is_protected(y.name()) {
                    return err(protected_message(y.name()));
                }
                let general = |p: &Expr| {
                    let mut n = 0;
                    p.any(&mut |t| {
                        n += match t.head_sym() {
                            Some(sym::BLANK) => if t.args().is_empty() { 10 } else { 5 },
                            Some(sym::BLANK_SEQ | sym::BLANK_NULL_SEQ) => 100,
                            Some(sym::CONDITION) => -3,
                            _ => 0,
                        };
                        false
                    });
                    n
                };
                let rules = Arc::make_mut(self.down.entry(y).or_default());
                rules.retain(|(p, _)| *p != pat);
                rules.push((pat, rhs.1));
                rules.sort_by_cached_key(|(p, _)| general(p)); // specific definitions first
                Ok(())
            }
            _ => err("The left side of an assignment must be a name or a pattern"),
        }
    }
    /// Apply rules once, at the largest matching parts.
    fn replace(&mut self, e: &Expr, rules: &[(Expr, Expr)]) -> R {
        for (p, r) in rules {
            if let Some(b) = first_match(self, p, e) {
                return self.eval(&fill(r, &b));
            }
        }
        match e.node() {
            Node::Fn(h, a) => {
                let h = self.replace(h, rules)?;
                let v: Result<Vec<Expr>, Stop> = a.iter().map(|x| self.replace(x, rules)).collect();
                Ok(Expr::apply(h, v?))
            }
            _ => Ok(e.clone()),
        }
    }
    /// Evaluates with the name `k` standing for `v`, or for itself. The name gets its own value back afterwards.
    fn bound<T>(&mut self, k: &Expr, v: Option<&Expr>, f: impl FnOnce(&mut Self) -> T) -> T {
        let Some(y) = k.as_sym() else { return f(self) };
        let old = self.own.remove(&y);
        if let Some(v) = v {
            self.own.insert(y, v.clone());
        }
        let r = f(self);
        match old {
            Some(o) => self.own.insert(y, o),
            None => self.own.remove(&y),
        };
        r
    }
    fn has_value(&self, x: &Expr) -> bool {
        x.as_sym().is_some_and(|y| self.own.get(&y).is_some_and(|v| v != x))
    }
    /// The value of an expression in which some names stand for all numbers at once (`whole`: for all whole numbers). They
    /// have no value here, and what would ask such a name about a single number is refused: see `undecided`.
    fn open(&mut self, e: &Expr, names: &[Expr], whole: bool) -> R {
        if self.host.is_some() {
            return self.eval(e); // the arguments are values already
        }
        let names: Vec<Sym> = names.iter().filter_map(|x| x.as_sym()).collect();
        let old: Vec<(Sym, Expr)> = names.iter().filter_map(|y| Some((*y, self.own.remove(y)?))).collect();
        let n = self.free.len();
        self.free.extend(names.iter().map(|y| (*y, whole)));
        let r = self.eval(e).and_then(|v| self.branches(&v));
        self.free.truncate(n);
        names.iter().for_each(|y| drop(self.own.remove(y)));
        self.own.extend(old);
        r
    }
    /// The branches of the cases in an argument, which are held until it is known which one counts. Calculus reads them all.
    fn branches(&mut self, e: &Expr) -> R {
        if !e.any(&mut |t| matches!(t.head_name(), Some("If" | "Which"))) {
            return Ok(e.clone());
        }
        let Node::Fn(h, a) = e.node() else { return Ok(e.clone()) };
        let cond = |k: usize| if h.is_sym("If") { k == 0 } else { !h.is_sym("Which") || k % 2 == 0 };
        let a = a.iter().enumerate().map(|(k, t)| {
            let t = if cond(k) { t.clone() } else { self.eval(t)? };
            self.branches(&t)
        });
        Ok(Expr::apply(h.clone(), a.collect::<Result<_, _>>()?))
    }
    /// The arguments of the operations of calculus, or `None` for anything else. The variable of an integral from a to b, of a
    /// limit or of a search is a name of its own: a value that this name has outside has nothing to do with it. Where the
    /// answer is a formula in the variable, a value makes the question meaningless, and it is refused.
    fn prepared(&mut self, name: &str, a: &[Expr]) -> Result<Option<Vec<Expr>>, Stop> {
        if self.host.is_some() || a.len() < 2 {
            return Ok(None);
        }
        let last = match name {
            "D" | "Integrate" => a.len(),
            "Solve" | "NSolve" | "Roots" | "Reduce" | "TangentLine" | "Limit" | "Series" | "FindRoot" | "NIntegrate" | "Plot" => 2,
            "DSolve" => 3,
            _ => return Ok(None),
        };
        let mut vars: Vec<Expr> = vec![];
        let mut out = vec![];
        for (k, spec) in a.iter().enumerate().skip(1) {
            if k >= last || name == "DSolve" && k == 1 {
                out.push(self.open(spec, &vars, false)?);
                continue;
            }
            let v = match name {
                "Limit" => spec.args_of("Rule"),
                "Solve" | "NSolve" | "Reduce" | "Roots" | "TangentLine" | "DSolve" => None,
                _ => spec.args_of("List"),
            };
            match v {
                Some([x, rest @ ..]) if x.as_sym().is_some() => {
                    if matches!(name, "D" | "Series") {
                        self.no_value(x)?;
                    }
                    // What stands beside the variable belongs to the outside, where the name has its value.
                    let rest: Vec<Expr> = rest.iter().map(|t| self.open(t, &vars, false)).collect::<Result<_, _>>()?;
                    out.push(Expr::call(spec.head_name().unwrap(), std::iter::once(x.clone()).chain(rest).collect()));
                    vars.push(x.clone());
                }
                _ => {
                    let several = spec.args_of("List").map_or(vec![spec.clone()], |v| v.to_vec());
                    several.iter().try_for_each(|x| self.no_value(x))?;
                    let v = self.eval(spec)?;
                    vars.extend(v.args_of("List").map_or(vec![v.clone()], |v| v.to_vec()));
                    out.push(v);
                }
            }
        }
        let first = self.open(&a[0], &vars, false)?;
        out.insert(0, first);
        Ok(Some(out))
    }
    /// `Sum[k, {k, 3, n}] /. n -> 1`: a formula for all n may not hold for this one, so the number is put into the question.
    fn numbers_first(&mut self, f: &Expr, r: &Expr) -> Result<Option<Expr>, Stop> {
        if self.host.is_some() || !matches!(f.head_name(), Some("Sum" | "Product" | "Integrate" | "NIntegrate")) {
            return Ok(None);
        }
        let r = self.eval(r)?;
        let rules = r.args_of("List").unwrap_or(std::slice::from_ref(&r));
        let mut g = f.clone();
        for t in rules {
            let Some([p, v]) = t.args_of("Rule") else { return Ok(None) };
            if p.as_sym().is_none() || !v.is_number() || own_name(f, p) || self.has_value(p) {
                return Ok(None);
            }
            g = g.subst_raw(p, v);
        }
        let v = self.eval(&g)?;
        Ok(Some(v).filter(|v| !is_unevaluated(v)))
    }
    /// `Assuming[a == 0, ...]`: a name that is said to be a number is that number, before a formula for every `a` is found.
    fn numbers_assumed(&mut self, c: &Expr, body: &Expr) -> Result<Option<Expr>, Stop> {
        if self.host.is_some() {
            return self.ask(&Expr::call("Assuming", vec![c.clone(), body.clone()])).transpose();
        }
        let c = self.eval(c)?;
        let mut g = body.clone();
        for t in c.args_of("And").or(c.args_of("List")).unwrap_or(std::slice::from_ref(&c)) {
            match t.args_of("Equal") {
                Some([p, v]) if p.as_sym().is_some() && v.is_number() && !own_name(body, p) && !self.has_value(p) => g = g.subst_raw(p, v),
                _ => return Ok(None),
            }
        }
        self.eval(&g).map(Some)
    }
    fn no_value(&mut self, x: &Expr) -> Result<(), Stop> {
        if !self.has_value(x) {
            return Ok(());
        }
        let v = self.eval(x)?;
        // Another name does as well.
        if v.as_sym().is_some() { Ok(()) } else { err(format!("{x} has the value {} already, so it can't be the variable here. Use another name, or Clear[{x}] first", short(&v))) }
    }
    /// The arguments of a call as it sees them, for those who explain and check its result. A variable of its own stays a name.
    pub fn arguments(&mut self, h: &str, a: &[Expr]) -> Result<Vec<Expr>, String> {
        self.depth = 0;
        if let ("Sum" | "Product", [b, spec]) = (h, a) {
            if let Some([k, rest @ ..]) = spec.args_of("List") {
                let rest: Vec<Expr> = rest.iter().map(|t| self.run(t).unwrap_or(t.clone())).collect();
                // Only the term as a formula says the same for a name as for a number.
                let term = self.open(b, std::slice::from_ref(k), true).unwrap_or(b.clone());
                return Ok(vec![term, Expr::list(std::iter::once(k.clone()).chain(rest).collect())]);
            }
        }
        match self.prepared(h, a) {
            Ok(Some(v)) => Ok(v),
            Ok(None) => Ok(a.iter().map(|t| self.run(t).unwrap_or(t.clone())).collect()),
            Err(Stop::Error(m)) => Err(m),
            Err(_) => Err("This could not be evaluated".into()),
        }
    }
    /// What becomes of a call that is given a name standing for many numbers. A question about a single number has no answer
    /// then, although the name itself would give one: `EvenQ[k]` is False for a name. If `k` is known to be whole it can
    /// often be asked about the value instead; if not, this is an error.
    fn undecided(&mut self, name: &str, args: &[Expr]) -> Result<Option<Expr>, Stop> {
        const ASKS: &[&str] = &["EvenQ", "OddQ", "PrimeQ", "IntegerQ", "NumberQ", "NumericQ", "AtomQ", "Divisible", "Positive", "Negative", "SameQ", "UnsameQ", "MatchQ", "MemberQ", "FreeQ",
            "Head", "Switch", "Cases", "Count", "Position", "DeleteCases", "ToString", "While", "For", "NestWhile", "FixedPoint", "Sort", "SortBy", "Union", "Intersection", "Complement",
            "DeleteDuplicates", "Tally", "Counts", "GroupBy", "MaximalBy", "MinimalBy", "Median"];
        const READS: &[&str] = &["Length", "First", "Last", "Rest", "Most", "Reverse", "Part", "Take", "Drop", "Append", "Prepend", "Map", "Apply", "Select", "Total", "Accumulate", "Differences",
            "Flatten", "Partition", "Characters", "StringLength", "StringJoin", "StringReverse", "Mean", "Variance", "StandardDeviation", "MapIndexed", "MapApply"];
        const CHANGES: &[&str] = &["Set", "SetDelayed", "AddTo", "SubtractFrom", "TimesBy", "DivideBy", "Increment", "Decrement", "Clear", "Print", "RandomInteger", "RandomReal", "Throw", "Break", "Continue"];
        let free = |e: &Expr| e.any(&mut |t| t.as_sym().is_some_and(|y| self.free.iter().any(|f| f.0 == y)));
        let whole = self.free.iter().any(|f| f.1);
        // What a term of a sum does besides having a value, it does once for each number.
        let own = args.first().and_then(|x| x.as_sym()).is_some_and(|y| y.name().contains('$'));
        let refuse = || err(format!("{name} asks about a single number here, but the variable stands for all of them, so there is no formula"));
        if whole && !own && CHANGES.contains(&name) {
            return refuse();
        }
        let data = if name == "Map" || name == "Apply" { args.get(1) } else { args.first() };
        let asks = ASKS.contains(&name) && args.iter().any(free) || READS.contains(&name) && data.is_some_and(|d| free(d) && d.args_of("List").is_none());
        if !asks {
            return Ok(None);
        }
        let e = Expr::call(name, args.to_vec());
        for (y, whole) in self.free.clone() {
            let v = if whole { cases::spelled(&e, &Expr::from(y)) } else { e.clone() };
            if v != e {
                return self.eval(&v).map(Some);
            }
        }
        refuse()
    }
    /// The definitions of a function applied to such a name: which of them counts may depend on the number, and then the
    /// value is one with cases. `None` if there is no definition for it.
    fn by_cases(&mut self, rules: &[(Expr, Expr)], now: &Expr) -> Result<Option<Expr>, Stop> {
        // A recursion that ends at a number never ends at a name.
        if self.depth > 500 {
            return err(format!("{} refers to itself again and again for a variable, so there is no formula", now.head()));
        }
        let mut found: Vec<(Expr, Expr)> = vec![];
        let mut rest = None;
        for (p, rhs) in rules {
            let mut conds = vec![];
            let Some(q) = self.relaxed(p, now, &mut conds, 0) else {
                return err(format!("Which definition of {} counts depends on the number that the variable stands for, so there is no formula", now.head()));
            };
            let Some(b) = q.and_then(|q| first_match(self, &q, now)) else { continue };
            let mut left = vec![];
            let mut never = false;
            for c in &conds {
                let c = self.eval(&fill(c, &b))?;
                never |= c.is_sym("False");
                if !c.is_sym("True") {
                    left.push(c);
                }
            }
            if never {
                continue;
            }
            let v = match self.eval(&fill(rhs, &b)) {
                Err(Stop::Return(v)) => v,
                r => r?,
            };
            if left.is_empty() {
                rest = Some(v);
                break;
            }
            found.push((v, if left.len() == 1 { left.remove(0) } else { Expr::call("And", left) }));
        }
        if found.is_empty() {
            return Ok(rest);
        }
        let Some(rest) = rest else {
            return err(format!("{} has no definition for some values of the variable, so there is no formula", now.head()));
        };
        Ok(Some(found.into_iter().rev().fold(rest, |r, (v, c)| Expr::call("If", vec![c, v, r]))))
    }
    /// The pattern without the parts that a name can't settle, which become conditions. `Some(None)` if it can't fit, `None` if
    /// that is not known.
    fn relaxed(&mut self, p: &Expr, e: &Expr, conds: &mut Vec<Expr>, deep: usize) -> Option<Option<Expr>> {
        let blank = || Expr::call("Blank", vec![]);
        if deep > 50 {
            return None;
        }
        if let Some([q, c]) = p.args_of("Condition") {
            let q = self.relaxed(q, e, conds, deep + 1)?;
            conds.push(c.clone());
            return Some(q);
        }
        let free: Vec<(Sym, bool)> = self.free.iter().filter(|f| e.any(&mut |t| t.as_sym() == Some(f.0))).copied().collect();
        if free.is_empty() || p == e {
            return Some(Some(p.clone()));
        }
        match (p.head_name(), p.args()) {
            (Some("Blank"), []) => Some(Some(p.clone())),
            (Some("Blank"), [h]) => {
                let whole = h.is_sym("Integer") && free.iter().all(|f| f.1) && cases::whole(e, &free.iter().map(|f| Expr::from(f.0)).collect::<Vec<_>>());
                whole.then(|| Some(blank()))
            }
            (Some("Pattern"), [n, q]) => Some(self.relaxed(q, e, conds, deep + 1)?.map(|q| Expr::call("Pattern", vec![n.clone(), q]))),
            (Some("PatternTest"), [q, t]) => {
                conds.push(Expr::apply(t.clone(), vec![e.clone()]));
                self.relaxed(q, e, conds, deep + 1)
            }
            _ if p.as_rat().is_some() => {
                conds.push(Expr::call("Equal", vec![e.clone(), p.clone()]));
                Some(Some(blank()))
            }
            (_, ps) if !ps.is_empty() && p.head() == e.head() && !matches!(p.head_name(), Some("Plus" | "Times" | "Power")) => {
                let plain = |q: &Expr| !q.any(&mut |t| matches!(t.head_name(), Some("BlankSequence" | "BlankNullSequence" | "Optional" | "Alternatives" | "Except")));
                if !ps.iter().all(plain) {
                    return None;
                }
                if ps.len() != e.args().len() {
                    return Some(None);
                }
                let mut names = vec![];
                p.visit(&mut |t| { names.extend(t.args_of("Pattern").map(|a| a[0].clone())); true });
                if names.iter().enumerate().any(|(k, n)| names[..k].contains(n)) {
                    return None;
                }
                let mut out = vec![];
                for (q, x) in ps.iter().zip(e.args()) {
                    match self.relaxed(q, x, conds, deep + 1)? {
                        Some(q) => out.push(q),
                        None => return Some(None),
                    }
                }
                Some(Some(Expr::apply(p.head().clone(), out)))
            }
            _ => None,
        }
    }
    /// Run body for each iterator value. The loop variable is put into the body, and is the value of its name meanwhile, for
    /// definitions that mention it.
    fn iterate(&mut self, specs: &[Expr], body: &Expr, f: &mut dyn FnMut(&mut Engine, &Expr) -> Result<(), Stop>) -> Result<(), Stop> {
        let Some(sp) = specs.first() else { return f(self, body) };
        let v = match sp.args_of("List") {
            Some(v) => v.to_vec(),
            None => vec![sp.clone()],
        };
        if v.is_empty() || v.len() > 4 {
            return err("Each iterator must look like {i, 1, 10}, {i, 10} or {10}");
        }
        let vals = if v.len() == 1 {
            let n = self.eval(&v[0])?;
            range(&i(1), &n, &i(1))
        } else {
            let r: Result<Vec<Expr>, Stop> = v[1..].iter().map(|x| self.eval(x)).collect();
            let r = r?;
            match &r[..] {
                [l] if l.args_of("List").is_some() => l.args_of("List").map(|v| v.to_vec()),
                [n] => range(&i(1), n, &i(1)),
                [a, b] => range(a, b, &i(1)),
                [a, b, c] => range(a, b, c),
                _ => None,
            }
        };
        let Some(vals) = vals else { return err("The iteration bounds must be numbers") };
        for x in vals {
            let (rest, bd) = if v.len() > 1 {
                (specs[1..].iter().map(|t| t.subst_raw(&v[0], &x)).collect::<Vec<_>>(), body.subst_raw(&v[0], &x))
            } else {
                (specs[1..].to_vec(), body.clone())
            };
            if v.len() > 1 {
                self.bound(&v[0], Some(&x), |en| en.iterate(&rest, &bd, f))?;
            } else {
                self.iterate(&rest, &bd, f)?;
            }
        }
        Ok(())
    }
    fn table(&mut self, specs: &[Expr], body: &Expr) -> R {
        if specs.len() > 1 {
            let mut out = vec![];
            let inner = Expr::call("Table", std::iter::once(body.clone()).chain(specs[1..].iter().cloned()).collect());
            self.iterate(&specs[..1], &inner, &mut |en, b| {
                out.push(en.eval(b)?);
                Ok(())
            })?;
            return Ok(Expr::list(out));
        }
        let mut out = vec![];
        self.iterate(specs, body, &mut |en, b| {
            out.push(en.eval(b)?);
            Ok(())
        })?;
        Ok(Expr::list(out))
    }

    fn builtin(&mut self, h: &str, a: &[Expr]) -> Result<Option<Expr>, Stop> {
        let some = |e: Expr| Ok(Some(e));
        let null = || Ok(Some(s("Null")));
        match (h, a) {
            // ----- definitions and scoping -----
            ("Set", [l, r]) => {
                let l2 = match l.node() {
                    Node::Fn(h, v) if !h.is_sym("List") && !h.is_sym("Part") => {
                        let v: Result<Vec<Expr>, Stop> = v.iter().map(|x| self.eval(x)).collect();
                        Expr::apply(h.clone(), v?)
                    }
                    _ => l.clone(),
                };
                self.assign(&l2, r, false)?;
                return some(r.clone());
            }
            ("SetDelayed", [l, r]) => {
                self.assign(l, r, true)?;
                return null();
            }
            ("AddTo" | "SubtractFrom" | "TimesBy" | "DivideBy", [l, r]) => {
                let v = self.eval(l)?;
                let v = match h {
                    "AddTo" => add(&v, r),
                    "SubtractFrom" => sub(&v, r),
                    "TimesBy" => mul(&v, r),
                    _ => div(&v, r),
                };
                let v = self.eval(&v)?;
                self.assign(l, &v, false)?;
                return some(v);
            }
            ("Increment" | "Decrement", [l]) => {
                let v = self.eval(l)?;
                self.assign(l, &add(&v, &i(if h == "Increment" { 1 } else { -1 })), false)?;
                return some(v);
            }
            ("Clear", _) => {
                for x in a {
                    if let Some(y) = x.as_sym() {
                        self.own.remove(&y);
                        self.down.remove(&y);
                    }
                }
                return null();
            }
            ("Module" | "With" | "Block", [vars, body]) => {
                let Some(vs) = vars.args_of("List") else { return err(format!("{h} needs a list of local variables")) };
                let mut b = vec![];
                let mut saved = vec![];
                for v in vs {
                    let (name, init) = match v.args_of("Set") {
                        Some([n, x]) => (n.clone(), Some(self.eval(x)?)),
                        _ => (v.clone(), None),
                    };
                    let Some(y) = name.as_sym() else { return err("Local variables must be names") };
                    match h {
                        "With" => b.push((y, init.unwrap_or(name))),
                        "Module" => {
                            let u = self.fresh(y.name());
                            if let Some(x) = init {
                                self.own.insert(u.as_sym().unwrap(), x);
                            }
                            b.push((y, u));
                        }
                        _ => {
                            saved.push((y, self.own.remove(&y), self.down.remove(&y)));
                            if let Some(x) = init {
                                self.own.insert(y, x);
                            }
                        }
                    }
                }
                let r = self.eval(&fill(body, &b));
                for (y, o, d) in saved {
                    self.own.remove(&y);
                    self.down.remove(&y);
                    o.map(|o| self.own.insert(y, o));
                    d.map(|d| self.down.insert(y, d));
                }
                return r.map(Some);
            }
            ("CompoundExpression", _) => {
                let mut r = s("Null");
                for x in a {
                    r = self.eval(x)?;
                }
                return some(r);
            }
            // ----- control flow -----
            ("If", [c, t, rest @ ..]) => {
                let v = self.eval(c)?;
                return match (v.is_sym("True"), v.is_sym("False"), rest) {
                    (true, ..) => self.eval(t).map(Some),
                    (_, true, [f, ..]) => self.eval(f).map(Some),
                    (_, true, _) => null(),
                    (.., [_, u]) => self.eval(u).map(Some),
                    _ => some(Expr::call("If", std::iter::once(v).chain(a[1..].iter().cloned()).collect())),
                };
            }
            ("Which", _) => {
                let mut left = a;
                while let [c, v, rest @ ..] = left {
                    let c = self.eval(c)?;
                    if c.is_sym("True") {
                        return self.eval(v).map(Some);
                    }
                    if !c.is_sym("False") {
                        // Not decided: the cases that are left, as `If`s, which everything else here understands.
                        let none = |r: &[Expr]| if let [t, v] = r { t.is_sym("True").then(|| v.clone()) } else { None };
                        let end = none(&left[left.len().saturating_sub(2)..]);
                        let cases = &left[2..if end.is_some() { left.len() - 2 } else { left.len() }];
                        let nest = |rest: Option<Expr>, p: &[Expr]| Some(Expr::call("If", p.iter().cloned().chain(rest).collect()));
                        return Ok(nest(cases.rchunks_exact(2).fold(end, nest), &[c, v.clone()]));
                    }
                    left = rest;
                }
                return null();
            }
            ("Piecewise", [l, rest @ ..]) if rest.len() < 2 => {
                let l = if l.args_of("List").is_some() { l.clone() } else { self.eval(l)? };
                let Some(l) = l.args_of("List") else { return Ok(None) };
                let rest = rest.first().cloned().unwrap_or(i(0));
                let mut left = vec![];
                for c in l {
                    let Some([v, c]) = c.args_of("List") else { return err("Write cases as Piecewise[{{value, condition}, ...}, value otherwise]") };
                    let c = self.eval(c)?;
                    if c.is_sym("True") {
                        let v = self.eval(v)?;
                        return some(cases::write(left, v));
                    }
                    if !c.is_sym("False") {
                        left.push((self.eval(v)?, c));
                    }
                }
                let rest = self.eval(&rest)?;
                return some(cases::write(left, rest));
            }
            ("Boole", [c]) if c.is_sym("True") || c.is_sym("False") => return some(i(c.is_sym("True") as i64)),
            ("UnitStep", _) => {
                let v: Vec<Option<bool>> = a.iter().map(|x| compare("GreaterEqual", x, &i(0))).collect();
                return Ok(if v.contains(&Some(false)) { Some(i(0)) } else { v.iter().all(|b| b.is_some()).then(|| i(1)) });
            }
            ("Switch", [e, rest @ ..]) => {
                for p in rest.chunks(2) {
                    if let [pt, v] = p {
                        if first_match(self, pt, e).is_some() {
                            return self.eval(v).map(Some);
                        }
                    }
                }
                return Ok(None);
            }
            ("While", [c, rest @ ..]) => {
                while self.truth(c)? == Some(true) {
                    if let Some(b) = rest.first() {
                        match self.eval(b) {
                            Err(Stop::Break) => break,
                            Err(Stop::Continue) | Ok(_) => {}
                            Err(x) => return Err(x),
                        }
                    }
                }
                return null();
            }
            ("For", [st, c, inc, b]) => {
                self.eval(st)?;
                while self.truth(c)? == Some(true) {
                    match self.eval(b) {
                        Err(Stop::Break) => break,
                        Err(Stop::Continue) | Ok(_) => {}
                        Err(x) => return Err(x),
                    }
                    self.eval(inc)?;
                }
                return null();
            }
            ("Do", [b, specs @ ..]) => {
                let r = self.iterate(specs, b, &mut |en, b| match en.eval(b) {
                    Err(Stop::Continue) | Ok(_) => Ok(()),
                    Err(x) => Err(x),
                });
                return match r {
                    Ok(()) | Err(Stop::Break) => null(),
                    Err(x) => Err(x),
                };
            }
            ("Table", [b, specs @ ..]) if !specs.is_empty() => return self.table(specs, b).map(Some),
            ("Return", _) => return Err(Stop::Return(a.first().cloned().unwrap_or(s("Null")))),
            ("Break", []) => return Err(Stop::Break),
            ("Continue", []) => return Err(Stop::Continue),
            ("Throw", [x]) => return Err(Stop::Throw(x.clone())),
            ("Catch", [x]) => {
                return match self.eval(x) {
                    Err(Stop::Throw(v)) => some(v),
                    r => r.map(Some),
                }
            }
            ("Print", _) => {
                let t: Vec<String> = a.iter().map(text).collect();
                self.printed.push(t.join(""));
                return null();
            }
            ("Out", []) => return some(self.history.last().cloned().unwrap_or(s("Null"))),
            ("Out", [n]) => {
                let k = n.as_i64().unwrap_or(0);
                let k = if k < 0 { self.history.len() as i64 + k } else { k - 1 };
                return Ok(usize::try_from(k).ok().and_then(|k| self.history.get(k).cloned()));
            }
            ("ReleaseHold", [x]) => {
                return match x.args_of("Hold").or(x.args_of("HoldForm")) {
                    Some([y]) => self.eval(y).map(Some),
                    _ => some(x.clone()),
                }
            }
            ("Evaluate" | "Identity", [x]) => return some(x.clone()),
            // ----- logic -----
            ("And" | "Or", _) => {
                let stop = h == "Or";
                let mut out = vec![];
                for x in a {
                    let v = self.eval(x)?;
                    if v.is_sym(if stop { "True" } else { "False" }) {
                        return some(Expr::bool(stop));
                    }
                    if !v.is_sym(if stop { "False" } else { "True" }) {
                        out.push(v);
                    }
                }
                return some(match out.len() {
                    0 => Expr::bool(!stop),
                    1 => out.pop().unwrap(),
                    _ => Expr::call(h, out),
                });
            }
            ("Not", [x]) => return Ok(if x.is_sym("True") { Some(s("False")) } else if x.is_sym("False") { Some(s("True")) } else { None }),
            ("SameQ", _) => return some(Expr::bool(a.windows(2).all(|w| w[0] == w[1]))),
            ("UnsameQ", _) => return some(Expr::bool(a.windows(2).all(|w| w[0] != w[1]))),
            ("Equal" | "Unequal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual", _) if a.len() >= 2 => {
                let mut all = true;
                for w in a.windows(2) {
                    match compare(h, &w[0], &w[1]) {
                        Some(false) => return some(Expr::bool(false)),
                        Some(true) => {}
                        None => all = false,
                    }
                }
                return Ok(if all { Some(Expr::bool(true)) } else { None });
            }
            // ----- rules -----
            ("ReplaceAll" | "ReplaceRepeated", [e, r]) => {
                let rs = r.args_of("List").map_or(vec![r.clone()], |v| v.to_vec());
                if rs.first().is_some_and(|t| t.args_of("List").is_some()) {
                    let v: Result<Vec<Expr>, Stop> = rs.iter().map(|t| self.eval(&Expr::call(h, vec![e.clone(), t.clone()]))).collect();
                    return some(Expr::list(v?));
                }
                let mut rules = vec![];
                for t in &rs {
                    match (t.head_name(), t.args()) {
                        (Some("Rule" | "RuleDelayed"), [p, v]) => rules.push((p.clone(), v.clone())),
                        _ => return err(format!("{t} is not a replacement rule")),
                    }
                }
                let mut cur = e.clone();
                for _ in 0..if h == "ReplaceAll" { 1 } else { 65536 } {
                    let t = self.replace(&cur, &rules)?;
                    let n = self.eval(&t)?;
                    if n == cur {
                        break;
                    }
                    cur = n;
                }
                return some(cur);
            }
            ("MatchQ", [e, p]) => {
                let m = first_match(self, p, e).is_some();
                return some(Expr::bool(m));
            }
            ("Cases" | "Count" | "DeleteCases", [l, p]) if !l.is_atom() => {
                let (pt, rhs) = match (p.head_name(), p.args()) {
                    (Some("Rule" | "RuleDelayed"), [q, r]) => (q.clone(), Some(r.clone())),
                    _ => (p.clone(), None),
                };
                let mut out = vec![];
                for x in l.args() {
                    let m = first_match(self, &pt, x);
                    match (m, h) {
                        (Some(b), "Cases" | "Count") => out.push(match &rhs {
                            Some(r) => self.eval(&fill(r, &b))?,
                            None => x.clone(),
                        }),
                        (None, "DeleteCases") => out.push(x.clone()),
                        _ => {}
                    }
                }
                return some(if h == "Count" { i(out.len() as i64) } else { Expr::list(out) });
            }
            ("MemberQ", [l, p]) => {
                let m = l.args().iter().any(|x| first_match(self, p, x).is_some());
                return some(Expr::bool(m));
            }
            ("FreeQ", [e, p]) => {
                let mut parts = vec![];
                e.any(&mut |t| {
                    parts.push(t.clone());
                    false
                });
                let m = parts.iter().any(|x| first_match(self, p, x).is_some());
                return some(Expr::bool(!m));
            }
            // ----- functional programming -----
            ("Map", [g, l]) => {
                let Node::Fn(k, v) = l.node() else { return some(l.clone()) };
                let v: Result<Vec<Expr>, Stop> = v.iter().map(|x| self.apply(g, vec![x.clone()])).collect();
                return self.eval(&Expr::apply(k.clone(), v?)).map(Some);
            }
            ("Apply", [g, l]) => return if l.is_atom() { some(l.clone()) } else { self.apply(g, l.args().to_vec()).map(Some) },
            ("MapApply", [g, l]) => {
                let v: Result<Vec<Expr>, Stop> = l.args().iter().map(|x| self.apply(g, x.args().to_vec())).collect();
                return some(Expr::list(v?));
            }
            ("MapIndexed", [g, l]) => {
                let v: Result<Vec<Expr>, Stop> = l.args().iter().enumerate().map(|(k, x)| self.apply(g, vec![x.clone(), Expr::list(vec![i(k as i64 + 1)])])).collect();
                return some(Expr::list(v?));
            }
            ("MapThread", [g, l]) => {
                let Some(m) = l.args_of("List").and_then(|r| r.iter().map(|x| x.args_of("List").map(|v| v.to_vec())).collect::<Option<Vec<_>>>()) else { return Ok(None) };
                let n = m.iter().map(|r| r.len()).min().unwrap_or(0);
                let v: Result<Vec<Expr>, Stop> = (0..n).map(|k| self.apply(g, m.iter().map(|r| r[k].clone()).collect())).collect();
                return some(Expr::list(v?));
            }
            ("Select", [l, g]) if !l.is_atom() => {
                let mut out = vec![];
                for x in l.args() {
                    if self.apply(g, vec![x.clone()])?.is_sym("True") {
                        out.push(x.clone());
                    }
                }
                return some(Expr::list(out));
            }
            ("Nest" | "NestList", [g, x, n]) => {
                let Some(n) = n.as_i64() else { return Ok(None) };
                let mut v = vec![x.clone()];
                for _ in 0..n {
                    let y = self.apply(g, vec![v.last().unwrap().clone()])?;
                    if h == "Nest" { v[0] = y } else { v.push(y) }
                }
                return some(if h == "Nest" { v.pop().unwrap() } else { Expr::list(v) });
            }
            ("Fold" | "FoldList", [g, x, l]) => {
                let mut v = vec![x.clone()];
                for y in l.args() {
                    let z = self.apply(g, vec![v.last().unwrap().clone(), y.clone()])?;
                    if h == "Fold" { v[0] = z } else { v.push(z) }
                }
                return some(if h == "Fold" { v.pop().unwrap() } else { Expr::list(v) });
            }
            ("FixedPoint", [g, x, rest @ ..]) if rest.len() <= 1 => {
                // With a step limit the last value is the answer; without one, running out is an error.
                let cap = match rest.first() {
                    Some(n) => match n.as_i64().filter(|n| *n >= 0) {
                        Some(n) => n,
                        None => return err("The step limit of FixedPoint must be a whole number"),
                    },
                    None => 100_000,
                };
                let mut c = x.clone();
                for _ in 0..cap {
                    let y = self.apply(g, vec![c.clone()])?;
                    if y == c {
                        return some(c);
                    }
                    c = y;
                }
                if rest.is_empty() {
                    return err(format!("FixedPoint did not reach a fixed point in {cap} steps. Give a step limit as a third argument to see where it got"));
                }
                return some(c);
            }
            ("NestWhile", [g, x, t]) => {
                let mut c = x.clone();
                while self.apply(t, vec![c.clone()])?.is_sym("True") {
                    c = self.apply(g, vec![c])?;
                }
                return some(c);
            }
            ("Array", [g, n]) => {
                let v: Result<Vec<Expr>, Stop> = (1..=n.as_i64().unwrap_or(0)).map(|k| self.apply(g, vec![i(k)])).collect();
                return some(Expr::list(v?));
            }
            ("SortBy" | "GroupBy" | "MaximalBy" | "MinimalBy", [l, g]) => {
                let mut ks = vec![];
                for x in l.args() {
                    ks.push((self.apply(g, vec![x.clone()])?, x.clone()));
                }
                ks.sort_by(|p, r| num_cmp(&p.0, &r.0));
                if h == "SortBy" {
                    return some(Expr::list(ks.into_iter().map(|t| t.1).collect()));
                }
                let pick = if h == "MaximalBy" { ks.last() } else { ks.first() }.map(|t| t.0.clone());
                if h == "GroupBy" {
                    let mut out: Vec<(Expr, Vec<Expr>)> = vec![];
                    for (k, x) in ks {
                        match out.iter_mut().find(|t| t.0 == k) {
                            Some(t) => t.1.push(x),
                            None => out.push((k, vec![x])),
                        }
                    }
                    return some(Expr::list(out.into_iter().map(|(k, v)| Expr::call("Rule", vec![k, Expr::list(v)])).collect()));
                }
                return some(Expr::list(ks.into_iter().filter(|t| Some(&t.0) == pick.as_ref()).map(|t| t.1).collect()));
            }
            ("Sort", [l, g]) if !l.is_atom() => {
                // Merge sort with a user-supplied order
                let mut v = l.args().to_vec();
                let mut w = 1;
                while w < v.len() {
                    let mut out = Vec::with_capacity(v.len());
                    for ch in v.chunks(2 * w) {
                        let (p, r) = ch.split_at(w.min(ch.len()));
                        let (mut a, mut b) = (0, 0);
                        while a < p.len() && b < r.len() {
                            if self.apply(g, vec![r[b].clone(), p[a].clone()])?.is_sym("True") { out.push(r[b].clone()); b += 1 } else { out.push(p[a].clone()); a += 1 }
                        }
                        out.extend_from_slice(&p[a..]);
                        out.extend_from_slice(&r[b..]);
                    }
                    v = out;
                    w *= 2;
                }
                return some(Expr::list(v));
            }
            // ----- iterated algorithms needing evaluation of held arguments -----
            ("Sum" | "Product", [b, specs @ ..]) if !specs.is_empty() => return self.sum(h, b, specs).map(Some),
            ("NIntegrate", [b, sp]) => {
                let Some([x, lo, hi]) = sp.args_of("List") else { return Ok(None) };
                let lim = |e: &Expr| if is_neg_infinity(e) { Some(f64::NEG_INFINITY) } else { numeric::eval(e, &[]).filter(|v| v.im == 0.0).map(|v| v.re) };
                let (Some(p), Some(r)) = (lim(&lo), lim(&hi)) else { return err("NIntegrate needs real numbers as limits") };
                return match numeric::integral(&b, x, p, r) {
                    Ok(q) => some(numeric::complex_expr(q.val)),
                    Err(n) => err(n.reason(x)),
                };
            }
            _ => {}
        }
        if let Some(v) = lists(h, a) {
            return self.eval(&v).map(Some);
        }
        if let Some(v) = factored(h, a) {
            return v.map(Some).or_else(err);
        }
        if let Some(v) = numbers(h, a) {
            return some(v);
        }
        self.algebra(h, a)
    }
    /// `Sum` and `Product`. A range of numbers is gone through term by term, because a term may do anything with the number
    /// it gets. A formula takes the index as a name, so it is asked for only if the range is not one of numbers or is very
    /// long, only for terms that treat a name as any number, and it has to agree with real terms.
    fn sum(&mut self, h: &str, b: &Expr, specs: &[Expr]) -> R {
        let add_up = h == "Sum";
        let v: Vec<Expr> = specs[0].args_of("List").map(|v| v.to_vec()).unwrap_or_default();
        if !v.first().is_some_and(|k| k.as_sym().is_some()) || !(2..=4).contains(&v.len()) {
            return err(format!("{h} needs a range such as {{k, 1, n}}"));
        }
        let k = v[0].clone();
        let r: Vec<Expr> = v[1..].iter().map(|t| self.eval(t)).collect::<Result<_, _>>()?;
        let list = r[0].args_of("List").filter(|_| r.len() == 1).map(|l| l.to_vec());
        let (lo, hi) = if r.len() == 1 { (i(1), r[0].clone()) } else { (r[0].clone(), r[1].clone()) };
        let step = r.get(2).cloned().unwrap_or(i(1));
        // Several ranges: the first one is the outermost, and the others may depend on its index.
        let inner = if specs.len() > 1 { Expr::call(h, std::iter::once(b.clone()).chain(specs[1..].iter().cloned()).collect()) } else { b.clone() };
        let count = match &list {
            Some(l) => Some(l.len() as f64),
            None if is_infinite(&hi) || is_infinite(&lo) || step.is_int(0) => None,
            None => f("Floor", &div(&sub(&hi, &lo), &step)).as_rat().map(|n| n.to_f64() + 1.0),
        };
        if let Some(n) = count {
            let long = n > LONG as f64;
            let formula = if long && step.is_int(1) && list.is_none() { self.closed(h, &inner, &k, &lo, &hi) } else { None };
            if let Some(v) = formula {
                return Ok(v);
            }
            let Some(vals) = list.or_else(|| range(&lo, &hi, &step)) else { return err(format!("This has {} terms, too many to go through one by one, and no formula was found", big_count(n))) };
            let join = |v: Vec<Expr>| if add_up { plus(v) } else { times(v) };
            let (mut out, mut parts) = (vec![], vec![]);
            for x in vals {
                out.push(self.bound(&k, Some(&x), |en| en.eval(&inner.subst_raw(&k, &x)))?);
                if out.len() == 1000 {
                    // Terms that are alike meet here already.
                    parts.push(join(std::mem::take(&mut out)));
                    if !work::spend(200 * parts.last().unwrap().args().len() as u64) {
                        return err("This computation was stopped because it ran too long");
                    }
                }
            }
            let r = join(parts.into_iter().chain(out).collect());
            // Simplifying looks at all pairs of terms in many ways, and is of no use for a long sum of different roots.
            return Ok(if add_up && r.args().len() <= 200 { sp::simplify(&r) } else { r });
        }
        if step.is_int(1) {
            if let Some(v) = self.closed(h, &inner, &k, &lo, &hi) {
                return Ok(v);
            }
        }
        let mut spec = vec![k, lo, hi];
        spec.extend(r.get(2).cloned());
        Ok(Expr::call(h, vec![inner, Expr::list(spec)]))
    }
    /// A formula for the sum or product, if one is found and real terms agree with it.
    fn closed(&mut self, h: &str, b: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> Option<Expr> {
        let body = self.open(b, std::slice::from_ref(k), true).ok()?;
        let split = cases::has(&body, k);
        let find = |hi: &Expr| match h {
            "Sum" if split => cases::sum(&body, k, lo, hi),
            "Sum" => discrete::sum(&body, k, lo, hi),
            _ if split => None,
            _ if body == *k => lo.as_i64().filter(|l| *l >= 1).map(|l| div(&f("Factorial", hi), &f("Factorial", &i(l - 1)))),
            _ if !body.contains(k) => Some(power(&body, &add(&sub(hi, lo), &i(1)))),
            _ => None,
        };
        let v = find(hi)?;
        if ["Indeterminate", "ComplexInfinity"].iter().any(|n| v.contains(&s(n))) && !v.is_sym("Indeterminate") {
            return None;
        }
        let Some(l) = lo.as_i64() else { return Some(v).filter(|_| !split) };
        if hi.is_sym("Infinity") {
            if !body.variables().iter().all(|x| x == k) {
                return Some(v);
            }
            return match numeric::sum_infinite(&body, k, l) {
                Ok(q) => numeric::eval(&v, &[]).is_none_or(|w| w.add(q.val.scale(-1.0)).abs() <= 10.0 * q.err + 1e-8 * q.mass) && !is_infinite(&v),
                Err(numeric::NoQuad::Undefined(_)) => false,
                Err(numeric::NoQuad::Diverges(_)) => is_infinite(&v) || v.is_sym("Indeterminate"),
                Err(_) => true,
            }
            .then_some(v);
        }
        // A closed form that the terms themselves contradict is no answer.
        let m = s("\u{1}m");
        let general = if hi.as_sym().is_some() { subst(&v, hi, &m) } else { find(&m)? };
        // The last index may stand in the terms as well, as in Sum[Binomial[n, k], {k, 0, n}]
        let moves = hi.as_sym().is_some() && b.contains(hi);
        let empty = i((h != "Sum") as i64);
        let mut total = empty.clone();
        for j in l..l + 14 {
            if moves {
                total = empty.clone();
            }
            for t in if moves { l } else { j }..=j {
                let b = if moves { b.subst_raw(hi, &i(j)) } else { b.clone() };
                let t = self.bound(k, Some(&i(t)), |en| en.eval(&b.subst_raw(k, &i(t)))).ok()?;
                total = if h == "Sum" { add(&total, &t) } else { mul(&total, &t) };
            }
            let here = self.eval(&canon(&general.subst_raw(&m, &i(j)))).ok()?;
            if !sp::is_zero(&sub(&total, &here)) {
                return None;
            }
        }
        Some(if hi.as_sym().is_some() { v } else { self.eval(&v).ok()? })
    }

    fn algebra(&mut self, h: &str, a: &[Expr]) -> Result<Option<Expr>, Stop> {
        let some = |e: Expr| Ok(Some(e));
        let var = |e: &Expr| e.variables().into_iter().next();
        match (h, a) {
            ("D", [e, xs @ ..]) if !xs.is_empty() => {
                let mut list = vec![];
                for x in xs {
                    let (x, n) = match x.args_of("List") {
                        Some([x, n]) => match n.as_i64() {
                            Some(n) if n >= 0 => (x.clone(), n),
                            _ => return Ok(None),
                        },
                        _ => (x.clone(), 1),
                    };
                    if x.is_number() {
                        return err(format!("{x} is not a variable"));
                    }
                    list.push((x, n as u32));
                }
                let (r, joints) = cases::derivatives(e, &list);
                // At the top of a question the conditions are shown with the answer.
                if self.depth > 1 && !joints.is_empty() {
                    let c: Vec<String> = joints.iter().flat_map(crate::conditions::tidy_condition).map(|c| c.to_string()).collect();
                    self.warnings.push(format!("The derivative used here holds only where {}", c.join(" and ")));
                }
                some(r)
            }
            ("Integrate", [e, x]) => match x.args_of("List") {
                Some([x, p, r]) => match integrate::definite(e, x, p, r) {
                    integrate::Definite::Value(v, ..) => some(v),
                    integrate::Definite::Numeric(q) => some(numeric::complex_expr(q.val)),
                    integrate::Definite::Diverges(m) => err(format!("This integral diverges: {m}")),
                    integrate::Definite::Unknown => Ok(None),
                },
                _ => Ok(integrate::integrate(e, x).map(|r| r.0)),
            },
            ("Integrate", [e, rest @ .., last]) => {
                // Innermost variable is the last one, as in the Wolfram Language.
                if let Some([x, p, r]) = last.args_of("List") {
                    if !integrate::holds_across(&integrate::definite_report(e, x, p, r).conditions, rest) {
                        return Ok(None);
                    }
                }
                let inner = self.eval(&Expr::call("Integrate", vec![e.clone(), last.clone()]))?;
                let mut v = vec![inner];
                v.extend_from_slice(rest);
                self.eval(&Expr::call("Integrate", v)).map(Some)
            }
            ("TangentLine", [e, x, p]) => {
                let at = |g: &Expr| sp::simplify(&subst(g, x, p));
                let line = sp::expand(&add(&at(e), &mul(&at(&diff::d(e, x)), &sub(x, p))));
                some(Expr::call("Equal", vec![s("y"), line]))
            }
            ("Limit", [e, r, opt @ ..]) => {
                let Some([x, p]) = r.args_of("Rule") else { return err("Write limits as Limit[f, x -> a]") };
                let side = match opt.first().and_then(|o| o.args_of("Rule")).map(|o| o[1].to_string()) {
                    Some(d) if d.contains("FromAbove") || d == "-1" => series::Side::Right,
                    Some(d) if d.contains("FromBelow") || d == "1" => series::Side::Left,
                    _ => series::Side::Both,
                };
                Ok(match series::limit(e, x, p, side) {
                    // Values that persistently stay away from the claim refute it.
                    Some(Ok(v)) if series::refuted(e, x, p, side, &v) => None,
                    Some(Ok(v)) => Some(v),
                    Some(Err(_)) => Some(s("Indeterminate")),
                    None => None,
                })
            }
            ("Series", [e, sp]) => {
                let Some([x, p, n]) = sp.args_of("List") else { return err("Write series as Series[f, {x, a, n}]") };
                let Some(n) = n.as_i64() else { return Ok(None) };
                let Some(r) = series::expand_at(e, x, p, n.min(60)) else { return Ok(None) };
                let t = if is_infinite(p) { powi(x, -1) } else { sub(x, p) };
                let mut v: Vec<Expr> = r.t.iter().map(|(k, c)| mul(&sp::simplify(c), &power(&t, &Expr::rat(k.clone())))).collect();
                if let Some(o) = r.order {
                    v.push(Expr::call("O", vec![power(&t, &Expr::rat(o))]));
                }
                some(plus(v))
            }
            ("Normal", [e]) if e.head_name() == Some("O") => some(Expr::from(0)),
            ("Normal", [e]) => some(plus(e.args_of("Plus").map_or(vec![e.clone()], |v| v.iter().filter(|t| t.head_name() != Some("O")).cloned().collect()))),
            ("Solve" | "Roots", [e, rest @ ..]) => match solve::request(e, rest) {
                Ok(r) => Ok(r.map(|r| r.to_expr())),
                Err(m) => err(m),
            },
            ("Reduce", [e, rest @ ..]) => {
                // Only the real line is supported, which is what an inequality is about.
                if rest.len() > 2 || rest.get(1).is_some_and(|d| solve::domain(d) != Some(solve::Domain::REAL)) {
                    return err("Reduce works over the real numbers only");
                }
                let x = rest.first().cloned().or_else(|| var(e));
                Ok(x.and_then(|x| solve::inequality(e, &x)))
            }
            ("NSolve", [e, rest @ ..]) => match solve::request(e, rest) {
                Ok(Some(r)) => self.eval(&Expr::call("N", vec![r.to_expr()])).map(Some),
                Ok(None) => Ok(None),
                Err(m) => err(m),
            },
            ("FindRoot", [e, sp]) => {
                let Some([x, x0]) = sp.args_of("List") else { return Ok(None) };
                let g = solve::residual(e);
                let dg = diff::d(&g, x);
                let Some(mut t) = numeric::real(x0) else { return Ok(None) };
                for _ in 0..200 {
                    let (Some(p), Some(r)) = (numeric::at(&g, x, t), numeric::at(&dg, x, t)) else { return err("Newton's method left the domain; try another starting point") };
                    let st = p / r;
                    t -= st;
                    if st.abs() < 1e-15 * (1.0 + t.abs()) {
                        break;
                    }
                }
                if numeric::at(&g, x, t).is_none_or(|v| v.abs() > 1e-8) {
                    return err("Newton's method did not converge; try another starting point");
                }
                some(Expr::list(vec![Expr::call("Rule", vec![x.clone(), Expr::real(t)])]))
            }
            ("DSolve", [e, y, x]) => {
                let (y0, applied) = match y.node() {
                    Node::Fn(h, _) => (h.clone(), y.clone()),
                    _ => (y.clone(), Expr::apply(y.clone(), vec![x.clone()])),
                };
                let r = match e.args_of("List") {
                    Some(l) => ode::with_conditions(l, &y0, x),
                    None => ode::dsolve(e, &y0, x),
                };
                Ok(r.map(|r| Expr::list(r.solutions.into_iter().map(|s| Expr::list(vec![Expr::call("Rule", vec![applied.clone(), s])])).collect())))
            }
            ("Simplify" | "FullSimplify", [e, rest @ ..]) => {
                if !rest.is_empty() {
                    self.warnings.push("The assumptions were not used: Quod can't simplify under assumptions yet, so a shorter form may exist".into());
                }
                some(sp::simplify(e))
            }
            ("Expand" | "ExpandAll", [e]) => {
                let n = sp::expand_size(e);
                if n > sp::EXPAND_TERMS as f64 {
                    return err(format!("Expanding this would give about {} terms, more than the {} Quod expands", big_count(n), big_count(sp::EXPAND_TERMS as f64)));
                }
                some(sp::expand(e))
            }
            ("Factor", [e]) => {
                let (r, full) = sp::factor_full(e);
                if !full {
                    self.warnings.push("Some factors shown may still factor further: the search for factors stopped at its limit".into());
                }
                some(r)
            }
            ("Together" | "Cancel", [e]) => some(sp::together(e)),
            ("Apart", [e, rest @ ..]) => Ok(match rest.first() {
                Some(x) => Some(sp::apart(e, x)),
                // No variable named: split in the one that gives the most terms; ties go to the last (x over a).
                None => e.variables().iter().map(|x| sp::apart(e, x)).max_by_key(|r| r.args_of("Plus").map_or(1, |a| a.len())),
            }),
            ("TrigExpand", [e]) => some(sp::trig_expand(e)),
            ("TrigReduce", [e]) => some(sp::trig_reduce(e)),
            ("TrigFactor", [e]) => some(sp::factor(&sp::trig_expand(e))),
            ("Numerator", [e]) => some(sp::numden(e).0),
            ("Denominator", [e]) => some(sp::numden(e).1),
            ("Collect", [e, x]) => Ok(sp::coeffs(&sp::expand(e), x).map(|c| sp::from_coeffs(&c, x))),
            ("CoefficientList", [e, x]) => Ok(sp::coeffs(&sp::expand(e), x).map(Expr::list)),
            ("Coefficient", [e, x, rest @ ..]) => {
                let (x, n) = if rest.is_empty() { let (b, n) = x.base_exp(); (b, n.as_i64()) } else { (x.clone(), rest[0].as_i64()) };
                Ok(n.and_then(|n| sp::coeffs(&sp::expand(e), &x).map(|c| c.get(n as usize).cloned().unwrap_or(i(0)))))
            }
            ("Exponent", [e, x]) => Ok(sp::coeffs(&sp::expand(e), x).map(|c| i(c.len() as i64 - 1))),
            ("PolynomialGCD" | "PolynomialLCM" | "PolynomialQuotient" | "PolynomialRemainder", [p, r, rest @ ..]) => {
                let mut c = sp::Conv::default();
                let (Some(x), Some(y)) = (c.frac(p), c.frac(r)) else { return Ok(None) };
                if !x.1.is_one() || !y.1.is_one() {
                    return Ok(None);
                }
                if h == "PolynomialGCD" {
                    return some(c.expr(&x.0.gcd(&y.0)));
                }
                if h == "PolynomialLCM" {
                    return Ok(x.0.mul(&y.0).div_exact(&x.0.gcd(&y.0)).map(|p| c.expr(&p)));
                }
                let Some(v) = rest.first().cloned().or_else(|| var(r)).and_then(|v| c.kernels.iter().position(|k| *k == v)) else { return Ok(None) };
                if y.0.lc(v).as_constant().is_none() {
                    return Ok(None);
                }
                let (q, m) = x.0.divrem_uni(&y.0, v);
                some(c.expr(if h == "PolynomialQuotient" { &q } else { &m }))
            }
            ("GroebnerBasis", [l, vs]) => {
                let (Some(l), Some(vs)) = (l.args_of("List"), vs.args_of("List")) else { return Ok(None) };
                let mut c = sp::Conv::default();
                for v in vs {
                    c.kernel(v);
                }
                let ps: Option<Vec<_>> = l.iter().map(|e| c.frac(&solve::residual(e)).map(|t| t.0)).collect();
                Ok(ps.and_then(|p| quod_poly::groebner(&p, 5000)).map(|g| Expr::list(g.iter().rev().map(|p| c.expr(p)).collect())))
            }
            ("N", [e, rest @ ..]) => {
                if let Node::Fn(k, v) = e.node() {
                    if matches!(k.as_sym().map(|s| s.name()), Some("List" | "Rule" | "Equal" | "Plus")) && (!e.variables().is_empty() || k.is_sym("List")) {
                        let v: Result<Vec<Expr>, Stop> = v
                            .iter()
                            .enumerate()
                            .map(|(j, x)| {
                                if k.is_sym("Rule") && j == 0 {
                                    return Ok(x.clone());
                                }
                                let mut t = vec![x.clone()];
                                t.extend_from_slice(rest);
                                self.eval(&Expr::call("N", t))
                            })
                            .collect();
                        return self.eval(&Expr::apply(k.clone(), v?)).map(Some);
                    }
                }
                if let Some(n) = rest.first() {
                    let Some(n) = n.as_i64().filter(|n| (1..=100_000).contains(n)) else { return err("The number of digits must be between 1 and 100000") };
                    if let Some(v) = numeric::digits(e, n as usize) {
                        return some(v);
                    }
                    if let Some((re, im)) = numeric::complex_parts(e) {
                        if let (Some(p), Some(r)) = (numeric::digits(&re, n as usize), numeric::digits(&im, n as usize)) {
                            return some(add(&p, &mul(&r, &s("I"))));
                        }
                    }
                    return err("I can't guarantee that many digits for this expression");
                }
                if let Some(v) = numeric::eval(e, &[]).filter(|v| v.finite()) {
                    // Drop imaginary dust left by rounding.
                    let im = if v.im.abs() < 1e-15 * v.re.abs() { 0.0 } else { v.im };
                    return some(numeric::complex_expr(numeric::c(v.re, im)));
                }
                fn go(e: &Expr) -> Expr {
                    if let Some(v) = numeric::eval(e, &[]).filter(|v| v.finite()) {
                        return numeric::complex_expr(v);
                    }
                    match e.node() {
                        Node::Fn(h, a) => {
                            let keep = h.is_sym("Power");
                            Expr::apply(h.clone(), a.iter().enumerate().map(|(k, x)| if keep && k == 1 && x.as_int().is_some() { x.clone() } else { go(x) }).collect())
                        }
                        _ => e.clone(),
                    }
                }
                some(canon(&go(e)))
            }
            // ----- matrices -----
            ("Dot", [x, y, rest @ ..]) => {
                let one = |e: &Expr| e.args_of("List").filter(|v| v.iter().all(|t| t.args_of("List").is_none())).map(|v| v.to_vec());
                let r = match (discrete::matrix(x), discrete::matrix(y), one(x), one(y)) {
                    (Some(p), Some(q), ..) => discrete::dot(&p, &q).map(|m| discrete::from_matrix(&m)),
                    (Some(p), _, _, Some(v)) => discrete::dot(&p, &v.into_iter().map(|t| vec![t]).collect()).map(|m| Expr::list(m.into_iter().map(|r| r[0].clone()).collect())),
                    (_, Some(q), Some(v), _) => discrete::dot(&vec![v], &q).map(|m| Expr::list(m[0].clone())),
                    (_, _, Some(u), Some(v)) if u.len() == v.len() => Some(plus(u.iter().zip(&v).map(|(p, q)| mul(p, q)).collect())),
                    (None, _, None, _) | (_, None, _, None) => return Ok(None),
                    _ => None,
                };
                let Some(r) = r else { return err("These matrix dimensions don't match") };
                if rest.is_empty() {
                    return some(r);
                }
                let mut v = vec![r];
                v.extend_from_slice(rest);
                self.eval(&Expr::call("Dot", v)).map(Some)
            }
            ("IdentityMatrix", [n]) => Ok(n.as_i64().filter(|n| (1..=500).contains(n)).map(|n| discrete::from_matrix(&discrete::identity(n as usize)))),
            ("DiagonalMatrix", [l]) => Ok(l.args_of("List").map(|v| Expr::list((0..v.len()).map(|r| Expr::list((0..v.len()).map(|c| if r == c { v[r].clone() } else { i(0) }).collect())).collect()))),
            ("LinearSolve", [m, b]) => {
                let (Some(m), Some(b)) = (discrete::matrix(m), b.args_of("List")) else { return Ok(None) };
                if m.len() != b.len() {
                    return err("The matrix and the right-hand side have different heights");
                }
                let aug = m.iter().zip(b).map(|(r, y)| r.iter().cloned().chain([y.clone()]).collect()).collect();
                let (r, piv, _) = discrete::rref(&aug);
                let n = m[0].len();
                if piv.contains(&n) {
                    return err("This linear system has no solution");
                }
                let mut v = vec![i(0); n];
                for (row, &p) in piv.iter().enumerate() {
                    v[p] = r[row][n].clone();
                }
                some(Expr::list(v))
            }
            ("Cross", [u, v]) => {
                let (Some([a1, a2, a3]), Some([b1, b2, b3])) = (u.args_of("List"), v.args_of("List")) else { return Ok(None) };
                let m = |p, q, r, t| sub(&mul(p, q), &mul(r, t));
                some(Expr::list(vec![m(a2, b3, a3, b2), m(a3, b1, a1, b3), m(a1, b2, a2, b1)]))
            }
            ("Norm", [v]) => Ok(v.args_of("List").map(|v| sp::simplify(&sqrt(&plus(v.iter().map(|t| powi(&f("Abs", t), 2)).collect()))))),
            ("Det" | "Inverse" | "Transpose" | "RowReduce" | "MatrixRank" | "Tr" | "Eigenvalues" | "Eigenvectors" | "Eigensystem" | "NullSpace" | "CharacteristicPolynomial" | "MatrixPower", [m, rest @ ..]) => {
                // Numbers that are equal have to look equal, or a pivot is 0 unseen.
                let Some(m) = discrete::matrix(&solve::one_form(m)) else { return Ok(None) };
                let square = m.len() == m[0].len();
                if !square && !matches!(h, "Transpose" | "RowReduce" | "MatrixRank" | "NullSpace" | "Tr") {
                    return err(format!("{h} needs a square matrix, but this one is {}×{}", m.len(), m[0].len()));
                }
                Ok(match h {
                    "Det" => discrete::det(&m),
                    "Inverse" => match discrete::inverse(&m) {
                        Some(v) => Some(discrete::from_matrix(&v)),
                        None => return err("This matrix is singular, so it has no inverse"),
                    },
                    "Transpose" => Some(discrete::from_matrix(&discrete::transpose(&m))),
                    "RowReduce" => Some(discrete::from_matrix(&discrete::rref(&m).0)),
                    "MatrixRank" => Some(i(discrete::rref(&m).1.len() as i64)),
                    "Tr" => Some(plus((0..m.len().min(m[0].len())).map(|k| m[k][k].clone()).collect())),
                    "NullSpace" => Some(Expr::list(discrete::null_space(&m).into_iter().map(Expr::list).collect())),
                    "CharacteristicPolynomial" => rest.first().map(|x| discrete::char_poly(&m, x)),
                    "MatrixPower" => match rest.first().and_then(|n| n.as_i64()) {
                        Some(n) => {
                            let mut b = if n < 0 {
                                match discrete::inverse(&m) {
                                    Some(v) => v,
                                    None => return err("This matrix is singular, so it has no negative powers"),
                                }
                            } else {
                                m.clone()
                            };
                            let (mut r, mut e) = (discrete::identity(m.len()), n.unsigned_abs());
                            while e > 0 {
                                if e & 1 == 1 {
                                    r = discrete::dot(&r, &b).unwrap();
                                }
                                b = discrete::dot(&b, &b).unwrap();
                                e >>= 1;
                            }
                            Some(sp::expand(&discrete::from_matrix(&r)))
                        }
                        None => None,
                    },
                    "Eigenvalues" => discrete::eigenvalues(&m).map(|v| Expr::list(v.0)),
                    _ => {
                        let Some((vals, _)) = discrete::eigenvalues(&m) else { return Ok(None) };
                        let mut vecs = vec![];
                        let mut missing = 0;
                        let mut seen: Vec<Expr> = vec![];
                        for l in &vals {
                            if seen.contains(l) {
                                continue;
                            }
                            seen.push(l.clone());
                            let t = m.iter().enumerate().map(|(r, row)| row.iter().enumerate().map(|(c, x)| if r == c { sub(x, l) } else { x.clone() }).collect()).collect();
                            let mut ns = discrete::null_space(&t);
                            if ns.is_empty() {
                                // Every eigenvalue has a vector. A rounded one has it only nearly.
                                let Some(v) = discrete::near_null(&t) else { return err(format!("The eigenvectors that belong to the eigenvalue {l} could not be worked out")) };
                                ns.push(v);
                            }
                            let mult = vals.iter().filter(|v| *v == l).count();
                            missing += mult.saturating_sub(ns.len());
                            for k in 0..mult {
                                vecs.push(Expr::list(ns.get(k).cloned().unwrap_or(vec![i(0); m.len()])));
                            }
                        }
                        if missing > 0 {
                            self.warnings.push("The matrix has fewer independent eigenvectors than eigenvalues. A row of zeros stands for each one that does not exist".into());
                        }
                        Some(if h == "Eigenvectors" { Expr::list(vecs) } else { Expr::list(vec![Expr::list(vals), Expr::list(vecs)]) })
                    }
                })
            }
            _ => Ok(None),
        }
    }
}
/// What a built-in name is: a mathematical function whose unevaluated form is a value (Sin[1]),
/// an operation that should have computed something (Integrate), or structure and programming.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Function,
    Operation,
    Structure,
}
use Kind::*;
const ANY: u8 = u8::MAX; // no upper limit
/// Every built-in name, with the numbers of arguments it accepts. This one table decides which
/// names are protected from redefinition, which calls have the wrong number of arguments,
/// and which unevaluated heads mean that a computation was not done.
#[rustfmt::skip]
const BUILTINS: &[(&str, u8, u8, Kind)] = &[
    ("Sin Cos Tan Cot Sec Csc ArcSin ArcCos Sinh Cosh Tanh ArcSinh ArcCosh ArcTanh Exp Sqrt Cbrt Abs Sign IntegerPart FractionalPart Factorial Re Im Conjugate Arg Minus", 1, 1, Function),
    ("ArcTan Log Floor Ceiling Round Gamma Fibonacci Erf", 1, 2, Function),
    ("Binomial Subtract Divide Divisible", 2, 2, Function),
    ("Assuming", 2, 2, Operation),
    ("Mod Quotient", 2, 3, Function),
    ("PowerMod", 3, 3, Function),
    ("Plus Times GCD LCM Max Min", 0, ANY, Function),
    ("Power", 2, ANY, Function),
    ("Piecewise", 1, 2, Function),
    ("UnitStep", 1, ANY, Function),
    ("Boole", 1, 1, Function),
    ("D Integrate Sum Product NIntegrate Table Do", 2, ANY, Operation),
    ("Limit Solve NSolve Roots Reduce Simplify FullSimplify Expand ExpandAll Factor Series N Apart", 1, 3, Operation),
    ("DSolve Coefficient", 2, 3, Operation),
    ("FindRoot CoefficientList Exponent", 2, 2, Operation),
    ("GroebnerBasis Collect", 2, 3, Operation),
    ("Plot", 2, ANY, Operation),
    ("PolynomialGCD PolynomialLCM", 2, ANY, Operation),
    ("PolynomialQuotient PolynomialRemainder", 2, 3, Operation),
    ("TangentLine", 3, 3, Operation),
    ("Together Cancel TrigExpand TrigReduce TrigFactor Numerator Denominator Normal Det Inverse RowReduce MatrixRank NullSpace Tr IdentityMatrix DiagonalMatrix", 1, 1, Operation),
    ("Eigenvalues Eigenvectors Eigensystem FunctionDomain", 1, 2, Operation),
    ("FactorInteger EulerPhi MoebiusMu Prime PrimePi Divisors Mean Median Variance StandardDeviation Total", 1, 2, Operation),
    ("CharacteristicPolynomial MatrixPower LinearSolve Cross DivisorSigma", 2, 2, Operation),
    ("NextPrime Transpose Norm Rationalize FromDigits", 1, 2, Operation),
    ("IntegerDigits", 1, 3, Operation),
    ("List Sequence Hold Alternatives And Or SameQ UnsameQ CompoundExpression Print StringJoin Join Union Clear Dot Which", 0, ANY, Structure),
    ("Equal Unequal Less Greater LessEqual GreaterEqual Intersection Complement Part Derivative Switch", 1, ANY, Structure),
    ("Rule RuleDelayed Set SetDelayed AddTo SubtractFrom TimesBy DivideBy Pattern Condition PatternTest ReplaceAll ReplaceRepeated MatchQ MemberQ FreeQ MapApply MapIndexed Take Drop Append Prepend ConstantArray Position Module With Block", 2, 2, Structure),
    ("MapThread Array GroupBy MaximalBy MinimalBy", 2, 3, Structure),
    ("SortBy Tuples", 1, 2, Structure),
    ("Integer Real Rational Complex String Symbol All Automatic None Direction FromAbove FromBelow", 0, ANY, Structure),
    ("Not Increment Decrement HoldForm ReleaseHold Evaluate Identity HoldPattern Verbatim Length Rest Most Reverse Accumulate Head StringLength ToString StringReverse ToUpperCase ToLowerCase Characters ToExpression IntegerQ NumberQ NumericQ ListQ AtomQ StringQ EvenQ OddQ PrimeQ Positive Negative C Counts", 1, 1, Structure),
    ("If", 2, 4, Structure),
    ("While Optional Except Sort First Last Flatten DeleteDuplicates Tally Differences Permutations Subsets Throw", 1, 2, Structure),
    ("Cases Count DeleteCases Map Apply Select Fold FoldList FixedPoint Range Catch Function", 1, 3, Structure),
    ("Nest NestList", 3, 3, Structure),
    ("NestWhile", 3, 6, Structure),
    ("For", 3, 4, Structure),
    ("Partition", 2, 4, Structure),
    ("O", 1, 2, Structure),
    ("Return Out Slot SlotSequence Blank BlankSequence BlankNullSequence", 0, 1, Structure),
    ("Break Continue", 0, 0, Structure),
    ("RandomInteger RandomReal", 0, 2, Structure),
];
/// Does some call in `e` have `x` as a variable of its own: `D[f, x]`, `Sum[f, {x, a, b}]`, `Limit[f, x -> a]`?
fn own_name(e: &Expr, x: &Expr) -> bool {
    let first = |t: &Expr| t == x || t.args_of("List").or(t.args_of("Rule")).and_then(|v| v.first()) == Some(x);
    e.any(&mut |t| match t.head_name() {
        None | Some("List" | "Rule" | "Plus" | "Times" | "Power") => false,
        Some("Function" | "Module" | "Block" | "With") => t.contains(x),
        Some(_) => t.args().iter().skip(1).any(first),
    })
}
/// Operations that Quod does not have yet. Left in a result, they mean nothing was computed.
const NOT_YET: &str = "Minimize Maximize NMinimize NMaximize MinValue MaxValue ArgMin ArgMax FindMinimum FindMaximum NDSolve NDSolveValue DSolveValue RSolve RecurrenceTable Refine FunctionExpand ComplexExpand PowerExpand LaplaceTransform InverseLaplaceTransform FourierTransform InverseFourierTransform ZTransform Residue FindInstance Resolve Eliminate SolveAlways NSum NProduct NLimit Fit FindFit Interpolation Expectation Probability Plot3D ContourPlot ParametricPlot ListPlot Manipulate";
/// Mathematical functions Quod has no rules for; a derivative of one is not a result.
const FOREIGN: &str = "Zeta BesselJ BesselY BesselI BesselK Erfc Erfi PolyLog LogGamma Beta Hypergeometric2F1 Hypergeometric1F1 LegendreP ChebyshevT ChebyshevU HermiteH LaguerreL AiryAi AiryBi ExpIntegralEi ExpIntegralE SinIntegral CosIntegral EllipticK EllipticE EllipticF ProductLog PolyGamma Digamma StruveH FresnelS FresnelC LerchPhi DirichletEta HarmonicNumber";
fn table() -> &'static HashMap<&'static str, (u8, u8, Kind)> {
    static T: std::sync::OnceLock<HashMap<&'static str, (u8, u8, Kind)>> = std::sync::OnceLock::new();
    T.get_or_init(|| BUILTINS.iter().flat_map(|&(ns, lo, hi, k)| ns.split(' ').map(move |n| (n, (lo, hi, k)))).collect())
}
/// The names in the table.
pub fn builtins() -> impl Iterator<Item = &'static str> {
    BUILTINS.iter().flat_map(|b| b.0.split(' '))
}
/// The table entry of a built-in name: (fewest arguments, most arguments, kind).
pub fn builtin_info(name: &str) -> Option<(u8, u8, Kind)> {
    table().get(name).copied()
}
/// Names a user may not define: built-in functions and constants.
pub fn is_protected(name: &str) -> bool {
    (builtin_info(name).is_some() && name != "Derivative") || quod_expr::is_constant(name)
}
fn arity_message(name: &str, n: usize) -> Option<String> {
    let (lo, hi, _) = builtin_info(name)?;
    if n >= lo as usize && (hi == ANY || n <= hi as usize) {
        return None;
    }
    let want = match (lo, hi) {
        (a, b) if a == b => format!("{a} argument{}", if a == 1 { "" } else { "s" }),
        (a, ANY) => format!("at least {a} argument{}", if a == 1 { "" } else { "s" }),
        (a, b) => format!("{a} to {b} arguments"),
    };
    Some(format!("{name} takes {want}, but was given {n}"))
}
/// The first call in e with a wrong number of arguments, as a message for the user.
pub fn arity_error(e: &Expr) -> Option<String> {
    let mut out = None;
    e.any(&mut |t| {
        if let Node::Fn(h, a) = t.node() {
            if let Some(n) = h.as_sym() {
                out = arity_message(n.name(), a.len());
            }
        }
        out.is_some()
    });
    out
}
/// True when e still contains an operation that was returned undone: an unevaluated
/// Integrate, Solve, Minimize, Assuming and the like, or the derivative of a known function
/// that Quod could not differentiate. Unevaluated mathematical functions (Sin[1], Zeta[3]) and
/// unknown user functions are values, not undone work.
pub fn is_unevaluated(e: &Expr) -> bool {
    let Node::Fn(h, a) = e.node() else { return false };
    let undone = match h.as_sym().map(|s| s.name()) {
        Some("Hold" | "HoldForm") => return false, // held on purpose
        Some(n) => builtin_info(n).is_some_and(|b| b.2 == Operation) || NOT_YET.split(' ').any(|w| w == n),
        // Derivative[n][f] applied to arguments
        None => match h.node() {
            Node::Fn(d, g) if d.head_name() == Some("Derivative") && !a.is_empty() => {
                g.first().and_then(|f| f.as_sym()).is_some_and(|f| builtin_info(f.name()).is_some() || FOREIGN.split(' ').any(|w| w == f.name()))
            }
            _ => false,
        },
    };
    undone || is_unevaluated(h) || a.iter().any(is_unevaluated)
}
fn protected_message(n: &str) -> String {
    let what = if quod_expr::is_constant(n) { "a built-in constant" } else { "a built-in function" };
    format!("{n} is {what} and can't be redefined. Choose another name, such as my{n}")
}
pub fn text(e: &Expr) -> String {
    if let Node::Str(t) = e.node() { t.to_string() } else { e.to_string() }
}
/// A value within a sentence.
fn short(e: &Expr) -> String {
    let t = e.to_string();
    if t.chars().count() > 40 { "it was given".into() } else { t }
}
fn num_cmp(a: &Expr, b: &Expr) -> std::cmp::Ordering {
    match compare("Less", a, b) {
        Some(true) => std::cmp::Ordering::Less,
        Some(false) if compare("Equal", a, b) == Some(true) => std::cmp::Ordering::Equal,
        Some(false) => std::cmp::Ordering::Greater,
        None => cmp(a, b),
    }
}
/// Decide a comparison only when it is certain.
fn compare(h: &str, a: &Expr, b: &Expr) -> Option<bool> {
    if a == b {
        return Some(matches!(h, "Equal" | "LessEqual" | "GreaterEqual"));
    }
    if let (Some(x), Some(y)) = (a.args_of("List"), b.args_of("List")) {
        if h != "Equal" && h != "Unequal" {
            return None;
        }
        let r = if x.len() != y.len() { Some(false) } else { x.iter().zip(y).try_fold(true, |r, (p, q)| Some(r && compare("Equal", p, q)?)) };
        return r.map(|v| v == (h == "Equal"));
    }
    if matches!((a.node(), b.node()), (Node::Str(_), Node::Str(_))) {
        return match h { "Equal" => Some(false), "Unequal" => Some(true), _ => None };
    }
    let inf = |e: &Expr| if e.is_sym("Infinity") { Some(1) } else if is_neg_infinity(e) { Some(-1) } else if numeric::real(e).is_some() { Some(0) } else { None };
    if is_infinite(a) || is_infinite(b) {
        let (x, y) = (inf(a)?, inf(b)?);
        return Some(match h { "Less" | "LessEqual" => x < y, "Greater" | "GreaterEqual" => x > y, "Equal" => false, _ => true });
    }
    let d = sub(a, b);
    if !d.variables().is_empty() {
        return None;
    }
    if d.contains(&s("I")) {
        let (re, im) = numeric::complex_parts(&d)?;
        let z = numeric::sign(&re)? == 0 && numeric::sign(&im)? == 0;
        return match h { "Equal" => Some(z), "Unequal" => Some(!z), _ => None };
    }
    let v = numeric::sign(&d)?;
    Some(match h {
        "Equal" => v == 0,
        "Unequal" => v != 0,
        "Less" => v < 0,
        "Greater" => v > 0,
        "LessEqual" => v <= 0,
        _ => v >= 0,
    })
}
fn range(a: &Expr, b: &Expr, st: &Expr) -> Option<Vec<Expr>> {
    let n = f("Floor", &div(&sub(b, a), st));
    let n = n.as_i64()?;
    if n > 5_000_000 {
        return None;
    }
    Some((0..=n).map(|k| add(a, &mul(&i(k), st))).collect())
}
fn index(n: i64, len: usize) -> Option<usize> {
    let k = if n < 0 { len as i64 + n } else { n - 1 };
    usize::try_from(k).ok().filter(|k| *k < len)
}
fn part(e: &Expr, ix: &[Expr]) -> Option<Expr> {
    let Some(i0) = ix.first() else { return Some(e.clone()) };
    if i0.is_sym("All") {
        return Some(Expr::list(e.args().iter().map(|x| part(x, &ix[1..])).collect::<Option<_>>()?));
    }
    if let Some(l) = i0.args_of("List") {
        return Some(Expr::list(l.iter().map(|k| part(&part(e, &[k.clone()])?, &ix[1..])).collect::<Option<_>>()?));
    }
    let n = i0.as_i64()?;
    if n == 0 {
        return Some(head_of(e));
    }
    part(&e.args()[index(n, e.args().len())?], &ix[1..])
}
fn lists(h: &str, a: &[Expr]) -> Option<Expr> {
    let l0 = a.first().map(|x| x.args());
    let is_list = a.first().is_some_and(|x| x.args_of("List").is_some());
    let same = |v: Vec<Expr>| match a[0].node() {
        Node::Fn(h, _) => Expr::apply(h.clone(), v),
        _ => Expr::list(v),
    };
    Some(match (h, a) {
        ("Range", [n]) => Expr::list(range(&i(1), n, &i(1))?),
        ("Range", [p, r]) => Expr::list(range(p, r, &i(1))?),
        ("Range", [p, r, st]) => Expr::list(range(p, r, st)?),
        ("Length", [x]) => i(x.args().len() as i64),
        ("Part", [e, ix @ ..]) => part(e, ix)?,
        ("First", [_]) => l0?.first()?.clone(),
        ("Last", [_]) => l0?.last()?.clone(),
        ("Rest", [_]) => same(l0?.get(1..)?.to_vec()),
        ("Most", [_]) => same(l0?.split_last()?.1.to_vec()),
        ("Take" | "Drop", [x, n]) => {
            let v = x.args();
            let (lo, hi) = match (n.as_i64(), n.args_of("List")) {
                (Some(n), _) if n >= 0 => (0, n as usize),
                (Some(n), _) => (v.len().checked_sub(n.unsigned_abs() as usize)?, v.len()),
                (_, Some([p, r])) => (index(p.as_i64()?, v.len())?, index(r.as_i64()?, v.len())? + 1),
                _ => return None,
            };
            if hi > v.len() || lo > hi { return None; }
            same(if h == "Take" { v[lo..hi].to_vec() } else { [&v[..lo], &v[hi..]].concat() })
        }
        ("Append", [x, y]) if !x.is_atom() => same([x.args(), std::slice::from_ref(y)].concat()),
        ("Prepend", [x, y]) if !x.is_atom() => same([std::slice::from_ref(y), x.args()].concat()),
        ("Join", []) => Expr::list(vec![]),
        ("Join", _) if a.iter().all(|x| !x.is_atom()) => same(a.iter().flat_map(|x| x.args().to_vec()).collect()),
        ("Reverse", [_]) if is_list => same(l0?.iter().rev().cloned().collect()),
        ("Flatten", [x, rest @ ..]) => {
            fn go(e: &Expr, d: i64, out: &mut Vec<Expr>) {
                for x in e.args() {
                    if d != 0 && x.args_of("List").is_some() { go(x, d - 1, out) } else { out.push(x.clone()) }
                }
            }
            let mut out = vec![];
            go(x, rest.first().map_or(-1, |n| n.as_i64().unwrap_or(-1)), &mut out);
            Expr::list(out)
        }
        ("Sort", [x]) if !x.is_atom() => {
            let mut v = x.args().to_vec();
            v.sort_by(num_cmp);
            same(v)
        }
        ("Union" | "DeleteDuplicates", _) => {
            let mut v: Vec<Expr> = vec![];
            let mut seen = std::collections::HashSet::new();
            for x in a.iter().flat_map(|x| x.args()) {
                if seen.insert(x.clone()) {
                    v.push(x.clone());
                }
            }
            if h == "Union" {
                v.sort_by(num_cmp);
            }
            Expr::list(v)
        }
        ("Intersection" | "Complement", [x, rest @ ..]) => {
            let mut v: Vec<Expr> = x.args().iter().filter(|t| rest.iter().all(|r| r.args().contains(t) == (h == "Intersection"))).cloned().collect();
            v.sort_by(num_cmp);
            v.dedup();
            Expr::list(v)
        }
        ("Tally" | "Counts", [x]) => {
            let mut v: Vec<(Expr, i64)> = vec![];
            for t in x.args() {
                match v.iter_mut().find(|p| p.0 == *t) {
                    Some(p) => p.1 += 1,
                    None => v.push((t.clone(), 1)),
                }
            }
            Expr::list(v.into_iter().map(|(t, n)| Expr::list(vec![t, i(n)])).collect())
        }
        ("Total", [_]) if is_list => Expr::call("Plus", l0?.to_vec()),
        ("Accumulate", [_]) if is_list => {
            let mut t = i(0);
            Expr::list(l0?.iter().map(|x| { t = add(&t, x); t.clone() }).collect())
        }
        ("Differences", [_]) if is_list => Expr::list(l0?.windows(2).map(|w| sub(&w[1], &w[0])).collect()),
        ("Mean", [_]) if is_list && !l0?.is_empty() => div(&plus(l0?.to_vec()), &i(l0?.len() as i64)),
        ("Median", [_]) if is_list && !l0?.is_empty() => {
            let mut v = l0?.to_vec();
            v.sort_by(num_cmp);
            let n = v.len();
            if n % 2 == 1 { v[n / 2].clone() } else { mul(&q(1, 2), &add(&v[n / 2 - 1], &v[n / 2])) }
        }
        ("Variance" | "StandardDeviation", [_]) if is_list && l0?.len() > 1 => {
            let v = l0?;
            let n = v.len() as i64;
            let m = div(&plus(v.to_vec()), &i(n));
            let r = sp::simplify(&mul(&q(1, n - 1), &plus(v.iter().map(|x| powi(&sub(x, &m), 2)).collect())));
            if h == "Variance" { r } else { sqrt(&r) }
        }
        ("ConstantArray", [x, n]) => Expr::list(vec![x.clone(); usize::try_from(n.as_i64()?).ok().filter(|n| *n < 5_000_000)?]),
        ("Partition", [x, n]) => {
            let n = usize::try_from(n.as_i64()?).ok().filter(|n| *n > 0)?;
            Expr::list(x.args().chunks_exact(n).map(|c| Expr::list(c.to_vec())).collect())
        }
        ("Position", [x, y]) => Expr::list(x.args().iter().enumerate().filter(|(_, t)| *t == y).map(|(k, _)| Expr::list(vec![i(k as i64 + 1)])).collect()),
        ("Permutations", [x]) if x.args().len() <= 8 => {
            let mut out: Vec<Vec<Expr>> = vec![vec![]];
            let v = x.args();
            for k in 0..v.len() {
                out = out.into_iter().flat_map(|p| {
                    let used = p.clone();
                    let mut opts: Vec<Expr> = vec![];
                    for t in v {
                        let left = v.iter().filter(|z| *z == t).count() - used.iter().filter(|z| *z == t).count();
                        if left > 0 && !opts.contains(t) { opts.push(t.clone()); }
                    }
                    opts.into_iter().map(move |t| { let mut q = p.clone(); q.push(t); q }).collect::<Vec<_>>()
                }).collect();
                let _ = k;
            }
            Expr::list(out.into_iter().map(Expr::list).collect())
        }
        ("Subsets", [x, rest @ ..]) if x.args().len() <= 18 && !x.is_atom() => {
            let v = x.args();
            // Subsets[l, k]: up to k elements; {k}: exactly k; {lo, hi}: between
            let (lo, hi) = match rest.first() {
                None => (0, v.len() as i64),
                Some(k) => match (k.as_i64(), k.args_of("List")) {
                    (Some(k), _) => (0, k),
                    (_, Some([k])) => (k.as_i64()?, k.as_i64()?),
                    (_, Some([p, q])) => (p.as_i64()?, q.as_i64()?),
                    _ => return None,
                },
            };
            let mut out: Vec<Vec<usize>> = (0u32..1 << v.len()).map(|m| (0..v.len()).filter(|k| m >> k & 1 == 1).collect()).collect();
            out.retain(|t: &Vec<usize>| (lo..=hi).contains(&(t.len() as i64)));
            out.sort_by(|p, q| p.len().cmp(&q.len()).then(p.cmp(q)));
            Expr::list(out.into_iter().map(|t| Expr::list(t.into_iter().map(|k| v[k].clone()).collect())).collect())
        }
        ("Tuples", [x, n]) => {
            let (v, n) = (x.args(), n.as_i64()?);
            if (v.len() as f64).powi(n as i32) > 200_000.0 { return None; }
            let mut out: Vec<Vec<Expr>> = vec![vec![]];
            for _ in 0..n {
                out = out.iter().flat_map(|p| v.iter().map(move |t| { let mut q = p.clone(); q.push(t.clone()); q })).collect();
            }
            Expr::list(out.into_iter().map(Expr::list).collect())
        }
        ("Head", [x]) => head_of(x),
        ("StringJoin", _) => Expr::str(a.iter().map(text).collect::<String>()),
        ("StringLength", [x]) => i(text(x).chars().count() as i64),
        ("ToString", [x]) => Expr::str(text(x)),
        ("StringReverse", [x]) => Expr::str(text(x).chars().rev().collect::<String>()),
        ("ToUpperCase", [x]) => Expr::str(text(x).to_uppercase()),
        ("ToLowerCase", [x]) => Expr::str(text(x).to_lowercase()),
        ("Characters", [x]) => Expr::list(text(x).chars().map(|c| Expr::str(c.to_string())).collect()),
        ("ToExpression", [x]) => quod_expr::parse(&text(x)).ok()?,
        _ => return None,
    })
}
fn numbers(h: &str, a: &[Expr]) -> Option<Expr> {
    let n = a.first().and_then(|x| x.as_int());
    let yes = |b: bool| Some(Expr::bool(b));
    Some(match (h, a) {
        // A whole number too large to write out, such as 2^(2^40) + 1: nothing is known about it here
        ("IntegerQ" | "EvenQ" | "OddQ" | "PrimeQ", [x]) if n.is_none() && x.any(&mut |t| matches!(t.args_of("Power"), Some([b, e]) if b.as_int().is_some() && e.as_int().is_some())) => return None,
        ("IntegerQ", [x]) => return yes(x.as_int().is_some()),
        ("NumberQ", [x]) => return yes(x.is_number()),
        ("NumericQ", [x]) => return yes(numeric::eval(x, &[]).is_some_and(|v| v.finite())),
        ("ListQ", [x]) => return yes(x.args_of("List").is_some()),
        ("AtomQ", [x]) => return yes(x.is_atom()),
        ("StringQ", [x]) => return yes(matches!(x.node(), Node::Str(_))),
        ("EvenQ", [_]) => return yes(n.is_some_and(|n| n.is_even())),
        ("OddQ", [_]) => return yes(n.is_some_and(|n| !n.is_even())),
        ("PrimeQ", [_]) => return yes(match n {
            Some(n) => prime::is_prime(n)?,
            None => false,
        }),
        ("Positive" | "Negative", [x]) => return yes(numeric::sign_real(x)? == if h == "Positive" { 1 } else { -1 }),
        ("Prime", [x]) => {
            let k = usize::try_from(x.as_i64()?).ok().filter(|k| (1..=2_000_000).contains(k))?;
            let m = ((k as f64) * ((k as f64).ln() + (k as f64).ln().max(1.0).ln()) + 20.0) as usize;
            i(sieve(m).into_iter().nth(k - 1)? as i64)
        }
        ("PrimePi", [x]) => i(sieve(usize::try_from(f("Floor", x).as_i64()?).ok().filter(|n| *n <= 50_000_000)?).len() as i64),
        ("NextPrime", [_]) => Expr::int(prime::next_prime(n?)?),
        ("IntegerDigits", [_, rest @ ..]) => {
            let b = rest.first().map_or(Some(10), |b| b.as_i64()).filter(|b| *b > 1)? as u64;
            // Divide and conquer, so that a million digits take a moment rather than an hour.
            fn go(m: &Int, b: u64, pad: usize, out: &mut Vec<u64>) {
                if m.bits() < 2048 {
                    let (mut m, mut v) = (m.clone(), vec![]);
                    while !m.is_zero() {
                        let (q, r) = m.divrem(&Int::from(b));
                        v.push(r.to_u64().unwrap());
                        m = q;
                    }
                    out.extend(std::iter::repeat_n(0, pad.saturating_sub(v.len())));
                    out.extend(v.iter().rev());
                    return;
                }
                let lo = (m.bits() as f64 / (b as f64).log2() / 2.0) as usize;
                let (q, r) = m.divrem(&Int::from(b).pow(lo as u64));
                go(&q, b, pad.saturating_sub(lo), out);
                go(&r, b, lo, out);
            }
            let mut v = vec![];
            go(&n?.abs(), b, 1, &mut v);
            if let Some(len) = rest.get(1) {
                let len = usize::try_from(len.as_i64()?).ok()?;
                v = std::iter::repeat_n(0, len.saturating_sub(v.len())).chain(v.iter().copied().skip(v.len().saturating_sub(len))).collect();
            }
            Expr::list(v.into_iter().map(|d| Expr::int(Int::from(d))).collect())
        }
        ("FromDigits", [x, rest @ ..]) => {
            let b = rest.first().cloned().unwrap_or(i(10));
            x.args().iter().fold(i(0), |s, d| add(&mul(&s, &b), d))
        }
        ("Rationalize", [x]) => match x.node() {
            Node::Real(v) => {
                // Simplest continued-fraction convergent that rounds to the same float
                let (mut y, mut p0, mut q0, mut p1, mut q1) = (*v, Int::ZERO, Int::ONE, Int::ONE, Int::ZERO);
                for _ in 0..40 {
                    let t = Rat::from_f64(y.floor())?.num().clone();
                    let (p2, q2) = (&t * &p1 + &p0, &t * &q1 + &q0);
                    (p0, q0, p1, q1) = (p1, q1, p2, q2);
                    if Rat::new(p1.clone(), q1.clone()).to_f64() == *v { break; }
                    y = 1.0 / (y - y.floor());
                }
                Expr::rat(Rat::new(p1, q1))
            }
            _ => x.clone(),
        },
        ("RandomInteger" | "RandomReal", _) => return None,
        _ => return None,
    })
}
/// "1,221,759"
fn big_count(n: f64) -> String {
    if n >= 1e15 {
        return format!("{n:.1e}");
    }
    let d = (n.round() as u64).to_string();
    let mut out = String::new();
    for (k, c) in d.chars().enumerate() {
        if k > 0 && (d.len() - k) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}
/// The complete prime factorization of a nonzero integer, or a message saying what part
/// could not be split in the time allowed. Composite parts are never passed off as primes.
pub fn prime_factors(n: &Int) -> Result<Vec<(Int, u32)>, String> {
    let (ps, left) = prime::factor_parts(n, FACTOR_WORK);
    if left.is_empty() {
        return Ok(ps);
    }
    let found: Vec<String> = ps.iter().map(|(p, k)| if *k == 1 { p.to_string() } else { format!("{p}^{k}") }).collect();
    let parts: Vec<String> = left.iter().map(|(m, _)| {
        let t = m.to_string();
        let shown = if t.len() > 24 { format!("{}…{}", &t[..10], &t[t.len() - 10..]) } else { t.clone() };
        format!("{shown} ({} digits)", t.len())
    }).collect();
    Err(format!(
        "{} could not be completely factored in the time allowed. {}The remaining part {} is composite, but no factor of it was found",
        if n.to_string().len() > 30 { "This number".to_string() } else { n.to_string() },
        if found.is_empty() { String::new() } else { format!("Prime factors found: {}. ", found.join(", ")) },
        parts.join(" and ")
    ))
}
/// Is this FactorInteger result a complete factorization into primes? Every listed base must
/// pass the primality test (proved below 3.3e24, Baillie-PSW above; see `prime::certify` for a
/// proof) and the product must be n. For the answer layer.
pub fn factorization_complete(n: &Expr, r: &Expr) -> bool {
    let Some(n) = n.as_rat() else { return false };
    let Some(v) = r.args_of("List") else { return false };
    let mut prod = Rat::one();
    for t in v {
        let Some([p, k]) = t.args_of("List") else { return false };
        let (Some(p), Some(k)) = (p.as_int(), k.as_i64()) else { return false };
        if !(p.is_one() || *p == Int::from(-1) || prime::is_prime(p) == Some(true)) {
            return false;
        }
        prod = prod * Rat::from(p.clone()).pow(k);
    }
    prod == n
}
/// Number theory that needs the prime factors; an error when they could not all be found.
fn factored(h: &str, a: &[Expr]) -> Option<Result<Expr, String>> {
    if !matches!(h, "FactorInteger" | "Divisors" | "DivisorSigma" | "EulerPhi" | "MoebiusMu") {
        return None;
    }
    let x = if h == "DivisorSigma" { a.get(1)? } else { a.first()? };
    let need = || Some(Err(format!("{h} needs an integer{}, not {x}", if h == "FactorInteger" { " or a fraction" } else { "" })));
    if h == "FactorInteger" {
        let Some(r) = x.as_rat() else { return need() };
        if r.is_zero() {
            return Some(Err("0 has no prime factorization: every prime divides it".into()));
        }
        let mut out = vec![];
        if r.is_neg() {
            out.push(Expr::list(vec![i(-1), i(1)]));
        }
        for (p, sg) in [(r.num(), 1), (r.den(), -1)] {
            if p.abs().is_one() {
                continue;
            }
            match prime_factors(p) {
                Ok(fs) => out.extend(fs.into_iter().map(|(p, k)| Expr::list(vec![Expr::int(p), i(sg * k as i64)]))),
                Err(m) => return Some(Err(m)),
            }
        }
        out.sort_by(|p, q| cmp(&p.args()[0], &q.args()[0]));
        if out.is_empty() {
            out.push(Expr::list(vec![i(1), i(1)])); // as Mathematica writes 1
        }
        return Some(Ok(Expr::list(out)));
    }
    let Some(n) = x.as_int().filter(|n| !n.is_zero()) else { return if x.is_number() && !x.is_int(0) { need() } else { None } };
    let fs = match prime_factors(n) {
        Ok(fs) => fs,
        Err(m) => return Some(Err(format!("{h} needs the prime factors of its argument. {m}"))),
    };
    Some(Ok(match h {
        "Divisors" => {
            let count: f64 = fs.iter().map(|(_, k)| (*k + 1) as f64).product();
            if count > 1e6 {
                return Some(Err(format!("This number has {} divisors, too many to list", big_count(count))));
            }
            let mut v = vec![Int::ONE];
            for (p, k) in &fs {
                v = v.iter().flat_map(|d| (0..=*k).map(|j| d * &p.pow(j as u64)).collect::<Vec<_>>()).collect();
            }
            v.sort();
            Expr::list(v.into_iter().map(Expr::int).collect())
        }
        "DivisorSigma" => {
            let k = u64::try_from(a[0].as_i64()?).ok()?;
            Expr::int(fs.iter().fold(Int::ONE, |a, (p, e)| a * (0..=*e as u64).fold(Int::ZERO, |s, j| s + p.pow(j * k))))
        }
        "EulerPhi" => Expr::int(fs.iter().fold(Int::ONE, |a, (p, k)| a * p.pow(*k as u64 - 1) * (p - &Int::ONE))),
        _ => i(if fs.iter().any(|t| t.1 > 1) { 0 } else if fs.len() % 2 == 0 { 1 } else { -1 }),
    }))
}
fn sieve(m: usize) -> Vec<usize> {
    let mut c = vec![true; m + 1];
    let mut out = vec![];
    for k in 2..=m {
        if c[k] {
            out.push(k);
            let mut j = k * k;
            while j <= m {
                c[j] = false;
                j += k;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(src: &str) -> Result<Expr, String> {
        let mut en = Engine::new();
        let mut r = Err(String::new());
        for q in src.split(" ;; ") {
            r = en.run(&quod_expr::parse(q).unwrap());
        }
        r
    }
    #[test]
    fn every_name_the_engine_handles_is_in_the_table() {
        let src = [include_str!("eval.rs"), include_str!("funcs.rs"), include_str!("numeric.rs")].concat();
        for lit in src.split('"').skip(1).step_by(2) {
            let name = lit.chars().next().is_some_and(|c| c.is_ascii_uppercase()) && lit.chars().all(|c| c.is_ascii_alphanumeric());
            if name && !quod_expr::is_constant(lit) {
                assert!(builtin_info(lit).is_some(), "{lit} is handled but missing from BUILTINS");
            }
        }
    }
    #[test]
    fn arity_and_protection() {
        assert!(run("Sin[1, 2]").unwrap_err().contains("takes 1 argument"));
        assert!(run("Power[]").unwrap_err().contains("at least 2"));
        assert!(run("Plus @@ Range[1000]").is_ok());
        for d in ["PrimeQ[x_] := True", "Eigenvalues[a_] := {7}", "Mean[l_] := 0", "Pi = 3", "Sin = 2", "GCD[a_, b_] := 1"] {
            assert!(run(d).unwrap_err().contains("built-in"), "{d}");
        }
        assert_eq!(run("f[x_] := x^2 ;; f[3]"), Ok(Expr::from(9)));
        assert_eq!(run("g'[x_] := 5 ;; g'[1]"), Ok(Expr::from(5)));
        assert_eq!(arity_error(&quod_expr::parse("f[Sin[1, 2]]").unwrap()).as_deref(), Some("Sin takes 1 argument, but was given 2"));
    }
    #[test]
    fn unevaluated_operations() {
        let u = |t: &str| is_unevaluated(&quod_expr::parse(t).unwrap());
        for t in ["Minimize[x^2, x]", "NDSolve[y'[x] == y[x], y, x]", "Derivative[1][Zeta][x]", "Assuming[x > 0, Sqrt[x^2]]", "1 + Integrate[f[x], x]", "Derivative[2][Sin][x]"] {
            assert!(u(t), "{t}");
        }
        for t in ["Sin[1]", "Zeta[3]", "f[x]", "Derivative[1][f][x]", "Hold[Integrate[x, x]]", "{1, x -> 2}"] {
            assert!(!u(t), "{t}");
        }
    }
    #[test]
    fn factoring_never_hides_a_composite() {
        let m = run("FactorInteger[10^71 - 1]").unwrap_err();
        assert!(m.contains("composite") && m.contains("3^2"), "{m}");
        assert!(run("EulerPhi[(2^257 - 1)]").unwrap_err().contains("EulerPhi needs the prime factors"));
        assert_eq!(run("EulerPhi[(10^15 + 37) (10^15 + 91)]").unwrap(), Expr::int(Int::parse("1000000000000126000000000003240").unwrap()));
        assert!(run("FactorInteger[0]").is_err() && run("FactorInteger[x]").is_err() && run("FactorInteger[1.5]").is_err());
        let r = run("FactorInteger[-360/7]").unwrap();
        assert!(factorization_complete(&Expr::rat(Rat::new(Int::from(-360), Int::from(7))), &r));
        assert!(!factorization_complete(&Expr::from(15), &quod_expr::parse("{{15, 1}}").unwrap()));
    }
    #[test]
    fn guards_instead_of_panics() {
        for t in ["Table[{}, {}]", "FixedPoint[# + 1 &, 0]", "Expand[(a + b + c + d + e + f)^40]", "Divisors[2^257 - 1]"] {
            assert!(run(t).is_err(), "{t}");
        }
        assert_eq!(run("Join[]"), Ok(Expr::list(vec![])));
        assert_eq!(run("Subsets[{a, b, c}, 1]").unwrap().to_string(), "{{}, {a}, {b}, {c}}");
        assert_eq!(run("FixedPoint[Floor[#/2] &, 100, 3]"), Ok(Expr::from(12)));
    }
}
