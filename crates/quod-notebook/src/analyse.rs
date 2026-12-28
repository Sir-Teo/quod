//! Which names a cell reads, sets and changes.
//!
//! Reading comes in two kinds. `b = a + 1` needs a at once. `f[x_] := a x` needs a only when
//! f is used, so the cost of a change to a falls on the cells that call f. The analysis
//! follows the evaluator's scoping (Module, Table, Function, patterns) and errs on the side
//! of reporting a read: an unnecessary re-run is harmless, a missed one is a wrong answer.
use crate::builtins::BUILTINS;
use crate::code::{self, as_ref, CodeError, Control, Ref, Statement};
use crate::guard::{self, Variable};
use crate::live;
use crate::model::{Cell, Kind};
use quod_expr::{Expr, Node, Sym};
use std::collections::BTreeSet;

pub type Names = BTreeSet<&'static str>;

/// One definition made by a cell.
#[derive(Clone, Debug, PartialEq)]
pub struct Def {
    pub name: &'static str,
    /// The left side of a definition with patterns, such as `f[0]` or `f[x_]`, with its
    /// pattern names numbered. None for a plain value and for changes such as x++.
    pub clause: Option<String>,
    /// Names the right side will read when the definition is used.
    pub later: Names,
    /// Names the right side will change when the definition is used.
    pub changes: Names,
    /// Names the right side uses as variables, as x in Solve[x^2 == 9, x].
    pub vars: Vec<Variable>,
}
impl Def {
    fn plain(name: &'static str) -> Def {
        Def { name, clause: None, later: Names::new(), changes: Names::new(), vars: vec![] }
    }
}
/// `f::few`, `Options[f]` and `Attributes[f]` are names of their own here: setting one neither needs f nor sets it, but who
/// uses f needs it.
fn side(e: &Expr) -> Option<&'static str> {
    let n = match (e.head_name()?, e.args()) {
        ("MessageName", [f, t]) => format!("{}::{}", f.as_sym()?.name(), t.as_sym().map(|t| t.name()).or(t.as_str())?),
        (h @ ("Options" | "Attributes"), [f]) => format!("{h}[{}]", f.as_sym()?.name()),
        _ => return None,
    };
    Some(Sym::new(&n).name())
}
/// The f of such a name.
pub fn side_of(n: &str) -> Option<&str> {
    n.split_once("::").map(|p| p.0).or_else(|| n.strip_suffix(']')?.split_once('[').map(|p| p.1))
}
#[derive(Clone, Debug, Default)]
pub struct Analysis {
    /// Names read at once and not set earlier in the same cell.
    pub reads: Names,
    pub defs: Vec<Def>,
    /// References to earlier results that leave the cell.
    pub refs: Vec<Ref>,
    /// Uses random numbers or the clock, so a re-run may differ.
    pub volatile: bool,
    pub statements: Vec<Statement>,
    /// Inputs of a slider cell or of a Manipulate.
    pub controls: Vec<Control>,
    /// Options that change nothing here.
    pub idle: Vec<String>,
    pub error: Option<CodeError>,
}
impl Analysis {
    pub fn sets(&self) -> Names {
        self.defs.iter().map(|d| d.name).collect()
    }
}

/// How plain-English cells are turned into expressions. None: the text is not mathematics.
pub type Reader = fn(&str) -> Option<Expr>;

/// Is this a question in words? A cell for questions always is one, and so is "calories in 3 eggs" in a cell for code: as code it
/// would be the product of its words.
pub fn asks(c: &Cell) -> bool {
    const BETWEEN: &[&str] = &["of", "in", "from", "to", "at", "with", "per", "for", "is", "the", "how", "what", "many", "much"];
    let words = || c.source.split_whitespace();
    c.kind == Kind::Ask || c.kind == Kind::Code && !c.source.contains(['[', ']', '{', '}', '=', ';', '"', '(', '%', '\n']) && words().count() > 2 && words().any(|w| BETWEEN.contains(&w.to_lowercase().as_str()))
        && words().filter(|w| w.chars().count() > 1 && w.chars().all(char::is_alphabetic)).count() > 1
}
pub fn analyse(c: &Cell, read_words: Reader) -> Analysis {
    let mut a = Analysis::default();
    match if asks(c) { &Kind::Ask } else { &c.kind } {
        Kind::Slider => match code::slider(&c.source) {
            Ok(s) => {
                let name = Sym::new(&s.name).name();
                let mut w = Walk::default();
                match s.exact() {
                    Ok(v) => w.eager(&v),
                    Err(m) => a.error = Some(CodeError { msg: m, pos: 0 }),
                }
                a.reads = w.reads;
                a.defs.push(Def::plain(name));
                a.controls.push(s);
            }
            Err(m) => a.error = Some(CodeError { msg: m, pos: 0 }),
        },
        Kind::Code => match code::statements(&c.source) {
            Ok(mut v) => {
                if let Some(m) = v.iter().filter(|s| matches!(s.expr.head_name(), Some("Manipulate" | "Animate"))).find_map(|s| live::live(&s.expr)) {
                    if v.len() > 1 {
                        a.error = Some(CodeError { msg: "Give Manipulate a cell of its own".into(), pos: 0 });
                        return a;
                    }
                    match m {
                        Ok(mut l) => {
                            let names: Vec<String> = l.controls.iter().map(|k| k.name.clone()).collect();
                            for n in names {
                                // Positions the reader has chosen are kept with the cell
                                // One that the input no longer allows is forgotten
                                if let Some(v) = c.attr(&format!("at-{n}")) {
                                    _ = l.clone().put(&n, v).and_then(|()| l.put(&n, v));
                                }
                            }
                            match l.now() {
                                Ok(e) => v = vec![Statement { expr: e, show: true }],
                                Err(m) => {
                                    a.error = Some(CodeError { msg: m, pos: 0 });
                                    return a;
                                }
                            }
                            a.idle = l.idle;
                            a.controls = l.controls;
                        }
                        Err(m) => {
                            a.error = Some(CodeError { msg: m, pos: 0 });
                            return a;
                        }
                    }
                }
                run(&mut a, v);
            }
            Err(e) => a.error = Some(e),
        },
        Kind::Ask => {
            let t = code::mark(&c.source, true);
            a.refs = code::refs_in(&t).into_iter().map(|r| r.1).collect();
            if let Some(e) = read_words(&t) {
                let refs = std::mem::take(&mut a.refs);
                run(&mut a, vec![Statement { expr: e, show: true }]);
                a.refs = refs;
            }
            a.statements.clear();
        }
        _ => {}
    }
    let builtin = |n: &str| BUILTINS.iter().any(|b| b.0 == n);
    if a.error.is_some() && a.defs.is_empty() {
        a.defs = guess(&c.source);
    } else if let Some(n) = a.defs.iter().map(|d| d.name).find(|n| builtin(n)) {
        a.error = Some(CodeError { msg: format!("{n} is built in, so it can't be given another meaning. Choose another name"), pos: 0 });
    }
    // The built-in function goes on working elsewhere
    a.defs.retain(|d| !builtin(d.name));
    a
}
/// What a cell with a mistake in it was meant to set, going by lines that look like
/// `name = ...` or `name[...] := ...`. Cells that need those names must wait for the
/// repair; running them with the name undefined would be a silent wrong answer.
fn guess(src: &str) -> Vec<Def> {
    let mut v: Vec<Def> = vec![];
    for l in src.split(['\n', ';']) {
        let l = l.trim_start();
        let n = l.find(|c: char| !c.is_alphanumeric() && c != '$').unwrap_or(l.len());
        let (name, mut rest) = (&l[..n], l[n..].trim_start());
        if rest.starts_with('[') {
            rest = rest.find('=').map_or("", |k| &rest[k..]);
        }
        let rest = rest.strip_prefix(':').unwrap_or(rest);
        if name.starts_with(|c: char| c.is_alphabetic()) && rest.starts_with('=') && !rest.starts_with("==") {
            v.push(Def::plain(Sym::new(name).name()));
        }
    }
    v
}
fn run(a: &mut Analysis, v: Vec<Statement>) {
    let mut w = Walk::default();
    for (k, s) in v.iter().enumerate() {
        w.eager(&s.expr);
        // % after the first statement of a cell refers to the statement before
        s.expr.any(&mut |t| {
            match as_ref(t) {
                Some(Ref::Back(n)) if n > k => a.refs.push(Ref::Back(n - k)),
                Some(r @ Ref::Label(_)) => a.refs.push(r),
                _ => {}
            }
            false
        });
    }
    a.reads = w.reads;
    a.defs = w.defs;
    a.volatile = w.volatile;
    a.statements = v;
}

#[derive(Default)]
struct Walk {
    reads: Names,
    defs: Vec<Def>,
    known: Names,
    bound: Vec<&'static str>,
    volatile: bool,
}
/// Names bound by the patterns in e.
pub(crate) fn pattern_names(e: &Expr) -> Vec<&'static str> {
    let mut v = vec![];
    e.any(&mut |t| {
        if let Some([n, _]) = t.args_of("Pattern") {
            v.extend(n.as_sym().map(|s| s.name()));
        }
        false
    });
    v
}
const VOLATILE: &[&str] = &["RandomInteger", "RandomReal", "RandomChoice", "RandomSample", "RandomPrime", "RandomVariate", "SeedRandom", "Now", "Today", "AbsoluteTime", "SessionTime", "DateObject", "Timing", "AbsoluteTiming"];

impl Walk {
    fn read(&mut self, n: &'static str) {
        if VOLATILE.contains(&n) {
            self.volatile = true;
        }
        if !quod_expr::is_constant(n) && !self.bound.contains(&n) && !self.known.contains(n) {
            self.reads.insert(n);
        }
    }
    fn def(&mut self, d: Def) {
        if !self.bound.contains(&d.name) {
            self.known.insert(d.name);
            self.defs.push(d);
        }
    }
    fn within(&mut self, names: Vec<&'static str>, f: impl FnOnce(&mut Walk)) {
        let n = self.bound.len();
        self.bound.extend(names);
        f(self);
        self.bound.truncate(n);
    }
    /// Collect what an expression will do when it runs later.
    fn later(&mut self, names: Vec<&'static str>, parts: &[&Expr]) -> (Names, Names) {
        let mut w = Walk { bound: self.bound.clone(), ..Walk::default() };
        w.bound.extend(names);
        parts.iter().for_each(|p| w.eager(p));
        self.volatile |= w.volatile;
        let changes = w.defs.iter().map(|d| d.name).collect();
        let mut reads = w.reads;
        w.defs.into_iter().for_each(|d| reads.extend(d.later));
        (reads, changes)
    }
    fn assign(&mut self, l: &Expr, r: Option<&Expr>, delayed: bool) {
        if let Node::Sym(s) = l.node() {
            let (later, ch) = match r {
                Some(r) if delayed => self.later(vec![], &[r]),
                _ => Default::default(),
            };
            let vars = r.filter(|_| delayed).map_or(vec![], guard::variables);
            return self.def(Def { later, changes: ch, vars, ..Def::plain(s.name()) });
        }
        if let Some(n) = side(l) {
            return self.def(Def::plain(n));
        }
        if let Some(v) = l.args_of("List") {
            return v.iter().for_each(|x| self.assign(x, r, delayed));
        }
        let (target, cond) = match l.args_of("Condition") {
            Some([p, c]) => (p, Some(c)),
            _ => (l, None),
        };
        let mut base = target.clone();
        while let Node::Fn(h, _) = base.clone().node() {
            base = h.clone();
        }
        // m[[2]] = 5 changes m
        if let Some([m, ix @ ..]) = target.args_of("Part") {
            ix.iter().for_each(|x| self.eager(x));
            if let Some(s) = m.as_sym() {
                self.read(s.name());
                self.def(Def::plain(s.name()));
            }
            return;
        }
        let Some(s) = base.as_sym() else { return };
        let names = pattern_names(l);
        // Heads and literal arguments of the pattern are evaluated by Set
        if !delayed {
            let ns = names.clone();
            self.within(ns, |w| target.args().iter().for_each(|x| w.eager(x)));
        }
        let mut parts: Vec<&Expr> = cond.into_iter().collect();
        if delayed {
            parts.extend(r);
            parts.extend(target.args());
        }
        let (later, ch) = self.later(names, &parts);
        let vars = r.filter(|_| delayed).map_or(vec![], |r| guard::variables(&Expr::call("SetDelayed", vec![l.clone(), r.clone()])));
        self.def(Def { name: s.name(), clause: Some(guard::clause(l).0), later, changes: ch, vars });
    }
    fn eager(&mut self, e: &Expr) {
        let (h, a) = match e.node() {
            Node::Sym(s) => {
                if as_ref(e).is_none() {
                    self.read(s.name());
                }
                return;
            }
            Node::Fn(h, a) => (h, a),
            _ => return,
        };
        let name = h.as_sym().map_or("", |s| s.name());
        match (name, &a[..]) {
            ("Set", [l, r]) => {
                self.eager(r);
                self.assign(l, Some(r), false);
            }
            ("SetDelayed", [l, r]) => self.assign(l, Some(r), true),
            ("AddTo" | "SubtractFrom" | "TimesBy" | "DivideBy" | "ApplyTo" | "AppendTo" | "PrependTo", [l, r]) => {
                self.eager(r);
                self.eager(l);
                self.assign(if l.args_of("Part").is_some() { &l.args()[0] } else { l }, None, false);
            }
            ("Increment" | "Decrement" | "PreIncrement" | "PreDecrement", [l]) => {
                self.eager(l);
                self.assign(if l.args_of("Part").is_some() { &l.args()[0] } else { l }, None, false);
            }
            ("MessageName", [_, _]) if side(e).is_some() => self.read(side(e).unwrap()),
            ("SetAttributes" | "ClearAttributes", [f, x]) if f.as_sym().is_some() => {
                self.eager(x);
                self.assign(&Expr::call("Attributes", vec![f.clone()]), None, false);
            }
            ("Clear" | "ClearAll" | "Unset" | "Remove", _) => {
                for x in a {
                    if let Some(s) = x.as_sym() {
                        self.def(Def::plain(s.name()));
                    }
                }
            }
            ("Module" | "With" | "Block" | "DynamicModule", [vars, body @ ..]) => {
                let mut ns = vec![];
                for v in vars.args() {
                    let n = match v.args_of("Set").or(v.args_of("SetDelayed")) {
                        Some([n, x]) => {
                            self.eager(x);
                            n
                        }
                        _ => v,
                    };
                    ns.extend(n.as_sym().map(|s| s.name()));
                }
                self.within(ns, |w| body.iter().for_each(|b| w.eager(b)));
            }
            ("Table" | "Do" | "Sum" | "Product" | "Plot" | "NIntegrate" | "NSum" | "Plot3D" | "ContourPlot" | "DensityPlot" | "ParametricPlot" | "PolarPlot" | "Manipulate" | "Animate" | "Array2D", [body, specs @ ..]) => {
                let mut ns = vec![];
                for s in specs {
                    if let Some([v, rest @ ..]) = s.args_of("List") {
                        self.within(ns.clone(), |w| rest.iter().for_each(|x| w.eager(x)));
                        let v = v.args_of("List").and_then(|l| l.first()).unwrap_or(v);
                        match v.as_sym() {
                            Some(s) if !rest.is_empty() => ns.push(s.name()),
                            _ => self.eager(v),
                        }
                    } else {
                        self.eager(s);
                    }
                }
                self.within(ns, |w| w.eager(body));
            }
            ("Function", [ps, body, ..]) => {
                let ns = ps.args_of("List").unwrap_or(std::slice::from_ref(ps)).iter().filter_map(|p| p.as_sym()).map(|s| s.name()).collect();
                self.within(ns, |w| w.eager(body));
            }
            ("RuleDelayed", [l, r]) => {
                let ns = pattern_names(l);
                self.within(ns, |w| {
                    w.eager(l);
                    w.eager(r);
                });
            }
            ("Rule", [l, r]) => {
                self.within(pattern_names(l), |w| w.eager(l));
                self.eager(r);
            }
            ("Pattern", [_, b]) => self.eager(b),
            ("Blank" | "BlankSequence" | "BlankNullSequence", _) => {}
            ("MatchQ" | "Cases" | "Count" | "DeleteCases" | "Switch" | "Replace", _) => {
                let ns = pattern_names(e);
                self.within(ns, |w| a.iter().for_each(|x| w.eager(x)));
            }
            _ => {
                self.eager(h);
                a.iter().for_each(|x| self.eager(x));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn go(src: &str) -> Analysis {
        analyse(&Cell::new("c1", Kind::Code, src), |t| quod_expr::parse_math(t).ok())
    }
    fn small(n: &Names) -> String {
        // Built-in names are reads too; they never matter because nobody can set them.
        n.iter().filter(|n| n.starts_with(|c: char| c.is_lowercase())).copied().collect::<Vec<_>>().join(" ")
    }
    fn reads(s: &str) -> String {
        small(&go(s).reads)
    }
    #[test]
    fn eager_reads() {
        for (s, r) in [
            ("b = a + 1", "a"),
            ("a = 2; b = a + c", "c"),
            ("x = x + 1", "x"),
            ("f[a] + Sin[b]", "a b f"),
            ("Table[k^n, {k, 1, m}]", "m n"),
            ("Table[i j, {i, 3}, {j, i}]", ""),
            ("Table[k, {k}]", "k"),
            ("Sum[1/k^p, {k, 1, n}] + k", "k n p"),
            ("Plot[a Sin[x], {x, 0, b}]", "a b"),
            ("Module[{s = t, u}, s = s + u + v; s]", "t v"),
            ("Function[{x}, x + y][z]", "y z"),
            ("# + y & /@ l", "l y"),
            ("e /. x_ :> x^p", "e p"),
            ("e /. y -> z", "e y z"),
            ("Integrate[x^2, x]", "x"),
            ("m[[i]] = q", "i m q"),
            ("AppendTo[l, v]", "l v"),
            ("Cases[l, {u_, w_} -> u]", "l"),
            ("\"a b\" (* c *)", ""),
            ("If[c, a = 1, a = 2]; a", "c"),
        ] {
            assert_eq!(reads(s), r, "{s}");
        }
    }
    #[test]
    fn definitions_and_what_they_read_later() {
        let a = go("f[x_, n_:2] := a x + g[n]");
        let _ = a;
        let a = go("f[x_] := a x + g[x]");
        assert_eq!((a.defs[0].name, a.defs[0].clause.as_deref(), small(&a.defs[0].later)), ("f", Some("f[$0_]"), "a g".into()));
        assert_eq!(small(&a.reads), "");
        let a = go("f[x_] = a x");
        assert_eq!((small(&a.reads), small(&a.defs[0].later)), ("a x".into(), "".into()));
        let a = go("fib[n_] := fib[n] = fib[n-1] + b");
        assert_eq!((small(&a.defs[0].later), small(&a.defs[0].changes)), ("b fib".into(), "fib".into()));
        let a = go("next[] := (count = count + 1; count)");
        assert_eq!(small(&a.defs[0].changes), "count");
        let a = go("f[x_] /; x > lo := x");
        assert_eq!(small(&a.defs[0].later), "lo");
        let a = go("{p, q} = {1, r}");
        assert_eq!((small(&a.sets()), small(&a.reads)), ("p q".into(), "r".into()));
        assert_eq!(small(&go("Clear[x, y]").sets()), "x y");
        assert!(go("RandomInteger[5]").volatile && go("f[] := RandomReal[]").volatile && !go("2").volatile);
    }
    #[test]
    fn what_is_said_about_a_function_neither_needs_nor_sets_it() {
        for (s, sets) in [("f::few = \"two\"", "f::few"), ("Options[f] = {k -> a}", "Options[f]"), ("SetAttributes[f, HoldAll]", "Attributes[f]")] {
            let a = go(s);
            assert!(a.sets().iter().eq([&sets]) && !a.reads.contains("f") && side_of(sets) == Some("f"), "{s}: {:?} {:?}", a.sets(), a.reads);
        }
        assert!(go("f[x_] := Message[f::few, x]").defs[0].later.contains("f::few"));
    }
    #[test]
    fn broken_cells_still_claim_their_names() {
        let a = go("a = (1\nf[x_] := x\nb == 2");
        assert!(a.error.is_some());
        assert_eq!(small(&a.sets()), "a f");
    }
    #[test]
    fn references_that_leave_the_cell() {
        assert_eq!(go("% + 1").refs, [Ref::Back(1)]);
        assert_eq!(go("a\n% + 1\n%%% + Out[4]").refs, [Ref::Back(1), Ref::Label(4)]);
    }
    #[test]
    fn manipulate_keeps_the_chosen_position() {
        let mut c = Cell::new("c1", Kind::Code, "Manipulate[Expand[(x + a)^2], {a, 0, 5, 0.5}]");
        c.set_attr("at-a", Some("1.5"));
        let a = analyse(&c, |_| None);
        assert_eq!(code::full(&a.statements[0].expr), "Expand[Power[Plus[x,Times[3,Power[2,-1]]],2]]".replace("Times[3,Power[2,-1]]", "Times[15,Power[10,-1]]"));
        assert_eq!(small(&a.reads), "x");
        c.set_attr("at-a", Some("99"));
        assert_eq!(analyse(&c, |_| None).controls[0].value, "0");
    }
}
