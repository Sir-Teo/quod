//! Walk through the working and judge every claim against what came before.
use crate::calc::{has_integral, main_var, opaque, pretty, resolve, Def, Notes};
use crate::decide::{self, avoids, compare, crosses, equal_when, holds, only_roots, roots, separate, singular, Diff, Point, Tested};
use crate::read::{differential_letter, read_piece, Read, Reading, Stmt};
use crate::real::*;
use crate::slips::{self, Slip};
use crate::text::Line;
use crate::{Check, LineReport, Status, Witness};
use quod_check::{diff, prove_derivative, prove_equal};
use quod_engine::{arith, conditions, numeric, simplify, solve};
use quod_expr::Expr;
use quod_num::{Ball, Rat};

#[derive(Clone, Debug)]
enum Cur {
    None,
    Expr(Expr),
    Form(Form),
}
/// One claim with the words around it.
struct Item {
    line: usize,
    pre: String,
    post: String,
    after: String,
    fresh: bool,
    read: Read,
}
struct Flow<'a> {
    lines: &'a [Line],
    items: Vec<Item>,
    /// Index of the item being judged.
    now: usize,
    defs: Vec<Def>,
    cur: Cur,
    cur_line: Option<usize>,
    orig: Option<Form>,
    /// Conditions stated in the working.
    given: Form,
    /// "when x = 3"
    env: Vec<(Expr, Expr)>,
    /// y, x and g(x) from "dy/dx = g(x)".
    slope: Option<(Expr, Expr, Expr)>,
    /// The last statement as typed, before letters such as u were replaced by their meaning.
    typed: Option<Form>,
    anti: Option<Expr>,
    /// The integrand whose antiderivative is being worked out, for naming slips.
    goal: Option<Goal>,
    /// The last expression written, which "= ..." continues.
    last: Option<(Expr, Notes)>,
    parent: Option<(Form, Form)>,
    systems: Vec<(Vec<Form>, Vec<Expr>, Vec<Vec<(Expr, Expr)>>, bool)>,
    solving: bool,
    rounded: bool,
    broken: bool,
    unread: Option<usize>,
    identity_of: Option<(Expr, Expr)>,
    /// A double inequality being worked on in parts.
    split: Option<Form>,
    /// The chain being judged began with a name: E = ...
    named: bool,
    /// y and the letter that stands for dy/dx.
    implicit: Option<(Expr, Expr)>,
}
#[derive(Clone)]
enum Goal {
    Diff(Expr, Expr),
    Anti
}

const REJECT: &[&str] = &[
    "reject", "extraneous", "discard", "not valid", "invalid", "doesn't work", "does not work", "fails", "not a solution", "✗", "can't be", "cannot be",
    "not allowed", "doesn't satisfy", "does not satisfy", "isn't a solution", "throw out", "not in the domain", "no good", "rule out", "ruled out", "ignore",
    "not true", "false", "contradiction", "not possible", "impossible", "doesn't fit", "outside", "exclude", "makes the denominator", "denominator zero", "denominator is zero",
    "denominators zero", "denominator equal to zero", "division by zero", "divide by zero", "dividing by zero", "undefined",
];
/// Words that show a quantity can't be negative.
const MEASURE: &[&str] = &["pythagoras", "pythagorean", "length", "hypotenuse", "distance", "radius", "diameter", "triangle", "rectangle", "square", "circle", "speed", "area", "volume", "width", "height", "perimeter", "mass", "age", "cm", "km", "metres", "meters", "positive"];
const COND: &[&str] = &[
    "since", "because", "as", "if", "when", "where", "for", "with", "given", "assuming", "assume", "provided", "suppose", "at", "using", "substitute",
    "substituting", "sub", "plug", "plugging", "putting", "into", "whenever", "that", "domain", "need", "require", "requires", "must", "needs", "range", "interval", "on",
];
/// "t = 4 s": a number followed by a unit at the end.
fn measured_in(s: &str) -> bool {
    let t = s.trim().trim_end_matches('.');
    t.contains('=') && ["s", "m", "cm", "mm", "km", "kg", "seconds", "hours", "minutes", "days", "years"].iter().any(|u| t.strip_suffix(u).is_some_and(|h| h.ends_with(' ') && h.trim_end().ends_with(|c: char| c.is_ascii_digit())))
}
fn has(s: &str, ws: &[&str]) -> bool {
    ws.iter().any(|w| s.contains(w))
}
fn word(s: &str, ws: &[&str]) -> bool {
    s.split(|c: char| !(c.is_alphanumeric() || c == '\'')).any(|t| ws.contains(&t))
}

pub fn run(lines: &[Line], rd: Reading) -> Vec<LineReport> {
    let mut items = vec![];
    for (k, l) in lines.iter().enumerate() {
        for p in &l.pieces {
            items.push(Item { line: k, pre: p.pre.clone(), post: p.post.clone(), after: p.after.clone(), fresh: p.fresh, read: read_piece(p, rd) });
        }
    }
    let mut f = Flow {
        lines,
        items,
        now: 0,
        defs: vec![],
        cur: Cur::None,
        cur_line: None,
        orig: None,
        given: Form::All,
        env: vec![],
        slope: None,
        typed: None,
        anti: None,
        goal: None,
        last: None,
        parent: None,
        systems: vec![],
        solving: false,
        rounded: false,
        broken: false,
        unread: None,
        identity_of: None,
        implicit: None,
        split: None,
        named: false,
    };
    let mut out = vec![];
    for k in 0..lines.len() {
        out.push(f.line(k));
    }
    out
}

/// Words that leave the meaning of a formula alone. A line with any other word is never called
/// wrong: "Discriminant = k^2 - 36 = 0" and "so (x - 1) is a factor" taught me that.
const HARMLESS: &[&str] = &[
    "able", "about", "above", "according", "actually", "add", "added", "adding", "after", "again", "algebra", "all", "also", "always", "and", "another", "answer", "answers", "antiderivative", "any", "apply",
    "applying", "are", "back", "because", "become", "becomes", "been", "before", "being", "below", "both", "bottom", "bracket", "brackets", "but", "calculate", "calculating", "can", "cancel", "canceling",
    "cancelling", "cancels", "chain", "change", "check", "checking", "clear", "coefficient", "collect", "collecting", "combine", "combined", "combining", "common", "complete", "completing", "compute", "cross", "multiplication", "addition", "subtraction", "exam", "homework", "teacher", "says", "said",
    "computing", "constant", "constants", "correct", "denominator", "denominators", "derivative", "derivatives", "did", "difference", "differentiate", "differentiating", "distribute", "distributed",
    "distributing", "distributive", "divide", "divided", "dividing", "division", "does", "done", "each", "easy", "either", "eliminate", "equal", "equals", "equation", "equations", "equivalent", "evaluate",
    "evaluating", "even", "every", "exact", "exactly", "expand", "expanded", "expanding", "exponent", "exponents", "expression", "factor", "factored", "factoring", "factorise", "factorising", "factorize",
    "factorizing", "factors", "final", "finally", "find", "finding", "finds", "first", "flip", "follows", "following", "for", "formula", "fraction", "fractions", "from", "fully", "function", "get", "gets",
    "getting", "give", "gives", "giving", "going", "got", "group", "grouping", "had", "has", "have", "hello", "help", "hence", "here", "hey", "how", "identity", "inequality", "inside", "integral",
    "integrate", "integrating", "integration", "into", "inverse", "isolate", "isolating", "its", "just", "know", "last", "left", "let", "lhs", "like", "line", "logarithm", "logarithms", "logs", "look",
    "lowest", "make", "makes", "means", "method", "move", "moved", "moving", "multiplied", "multiply", "multiplying", "must", "need", "negative", "next", "not", "note", "notice", "now", "number", "numbers",
    "numerator", "obtain", "one", "only", "original", "our", "out", "outside", "over", "parentheses", "part", "parts", "positive", "possible", "power", "powers", "problem", "product", "property", "prove",
    "question", "quotient", "radical", "real", "rearrange", "rearranging", "recall", "reciprocal", "reduce", "reduces", "rejected", "remember", "remove", "removing", "replace", "rest", "result", "rewrite",
    "rewriting", "rhs", "right", "root", "roots", "rule", "same", "satisfies", "second", "set", "setting", "shift", "should", "show", "side", "sides", "sign", "simple", "simplified", "simplifies",
    "simplify", "simplifying", "since", "slope", "solution", "solutions", "solve", "solved", "solves", "solving", "some", "split", "splitting", "square", "squared", "squares", "squaring", "start", "step",
    "steps", "still", "substitute", "substituting", "substitution", "subtract", "subtracting", "sure", "take", "taking", "term", "terms", "test", "than", "that", "the", "their", "them", "then", "there",
    "therefore", "these", "they", "think", "third", "this", "those", "thus", "time", "times", "together", "top", "tried", "true", "turn", "turns", "two", "undo", "using", "use", "value", "values", "variable",
    "variables", "verify", "want", "was", "way", "well", "what", "when", "where", "which", "will", "with", "work", "working", "works", "would", "write", "writing", "yes", "you", "your", "zero", "respect",
    "case", "cases", "three", "four", "five", "half", "double", "between", "radians", "degrees", "indefinite", "definite", "trig", "quadratic", "linear", "cubic", "polynomial", "whole", "once", "rational",
    "expect", "please", "okay", "right-hand", "left-hand", "hand", "given", "might", "could", "simply", "directly", "numerically", "approximately", "roughly", "around", "rounded", "exponential", "natural",
    "allowed", "critical", "boundary", "point", "points", "arithmetic", "geometric", "sequence", "nth", "rationalise", "rationalising", "rationalize", "rationalizing", "conjugate", "thanks", "thank", "teach", "someone", "really", "discriminant",
    "max", "min", "maximum", "minimum", "vertex", "height", "form", "completing", "fits", "tangent", "sine", "cosine", "lines", "pythagorean", "pythagoras", "theorem", "angle", "range", "interval", "domain",
];
fn strange(plain: &str) -> Option<String> {
    let mut t = String::new();
    for w in plain.split(|c: char| !(c.is_alphabetic() || c == '\'' || c == '\\')) {
        let w = w.trim_matches('\'');
        if w.chars().count() < 3 || w.contains('\\') || crate::text::math_word(w) || HARMLESS.contains(&w) || w.split('\'').next().is_some_and(|h| h.len() < w.len()) || REJECT.contains(&w) {
            continue;
        }
        t = w.into();
        break;
    }
    if t.is_empty() { None } else { Some(t) }
}

/// Words that change the meaning of a formula in ways this crate doesn't model. The names of
/// quantities (`SOFT`) can't change whether two plain numbers are equal.
fn vague(s: &str, numbers: bool) -> Option<&'static str> {
    const WORDS: &[&str] = &["remainder", "mod", "modulo", "modular", "lim", "limit", "base", "binary", "octal", "hexadecimal", "hex", "clock", "choose", "vector", "matrix", "det", "gcd", "lcm", "gcf", "hcf", "floor", "ceil"];
    const SOFT: &[&str] = &["sum", "average", "mean", "probability", "tangent", "normal", "slope", "gradient", "coefficient"];
    const ROUGH: &[&str] = &["approximately", "roughly", "nearly", "about", "estimate", "estimated", "almost"];
    const SIGNS: &[&str] = &["∑", "∏", "∞", "≡", "→", "∂", "∇", "×10"];
    const MONEY: &[&str] = &["%", "$ ", "€"];
    const PHRASES: &[&str] = &["is a factor", "is a root", "is a solution", "are factors", "are roots", "number of", "factor of", "times as", "more than", "less than"];
    if let Some(p) = PHRASES.iter().find(|p| s.contains(**p)) {
        return Some(p);
    }
    let word = |ws: &'static [&'static str]| s.split(|c: char| !c.is_alphabetic()).find_map(|t| ws.iter().find(|w| **w == t));
    // ∞ as a limit of integration is understood
    let sign = |ws: &'static [&'static str]| ws.iter().find(|t| s.contains(**t) && !(**t == "∞" && s.contains(['∫', '['])));
    word(WORDS).or_else(|| sign(SIGNS)).or_else(|| if numbers { word(ROUGH) } else { word(SOFT).or_else(|| sign(MONEY)) }).copied()
}
fn show_form(f: &Form) -> String {
    human(&f.to_string())
}
fn plain(e: &Expr) -> String {
    human(&e.to_string())
}
fn values(v: &[Expr]) -> Vec<String> {
    v.iter().map(|e| plain(e)).collect()
}
fn point_text(at: &[(Expr, Expr)]) -> String {
    at.iter().map(|(k, v)| format!("{} = {}", plain(k), show_point(v))).collect::<Vec<_>>().join(", ")
}
fn witness(at: &[(Expr, Expr)], l: Option<&Expr>, r: Option<&Expr>) -> Witness {
    Witness { solution: false, at: at.iter().map(|(k, v)| (plain(k), show_point(v))).collect(), left: l.map(show), right: r.map(show) }
}

impl Flow<'_> {
    fn line(&mut self, k: usize) -> LineReport {
        let l = &self.lines[k];
        let plain_text = l.plain.clone();
        let (number, source) = (l.number, l.source.clone());
        if plain_text.starts_with('\u{5}') && !matches!(self.cur, Cur::None) {
            self.reset();
        }
        let was_broken = self.broken;
        let mut checks: Vec<Check> = vec![];
        let mut ids: Vec<usize> = (0..self.items.len()).filter(|&i| self.items[i].line == k).collect();
        // "x = 5 (since x > 0)", "find dy/dx if y = ...": conditions and definitions come first
        ids.sort_by_key(|&i| {
            let it = &self.items[i];
            let side = |f: &Form| !f.atoms().is_empty() && f.atoms().iter().all(|a| a.1 != Rel::Eq);
            let first = word(&it.pre, COND) && match &it.read.stmts[..] {
                [Stmt::Claim(f)] => side(f),
                [Stmt::Chain { open: false, sides, .. }] if sides.len() == 2 => matches!(self.cur, Cur::None) && (sides[0].is_atom() || sides[0].args().len() == 1),
                _ => false,
            };
            // "y'' + y = 0 has y = sin x as a solution"
            let named = matches!(&it.read.stmts[..], [Stmt::Chain { open: false, sides, .. }] if sides.len() == 2 && sides[0].as_sym().is_some() && !sides[1].contains(&sides[0])
                && self.items.iter().any(|t| t.line == k && t.read.stmts.iter().any(|s| mentions_deriv(s, &sides[0]))));
            !(first || named)
        });
        let env0 = self.env.clone();
        let mut compared = None;
        let mut misread = false;
        // a new task starts a new problem
        let task = ["solve", "simplify", "expand", "factor", "differentiate", "integrate", "evaluate", "prove", "show that", "find the derivative", "verify that", "compute", "calculate"]
            .iter()
            .any(|t| plain_text.trim_start().starts_with(t));
        if task && !ids.is_empty() && !matches!(self.cur, Cur::None) && !word(&plain_text, &["for"]) && self.lines[k].pieces.iter().any(|p| p.parts.len() == 1 && p.parts[0].1.len() > 4) && !has(&plain_text, &["both sides"]) && k > 0 && self.finished() && !self.is_step(ids[0]) {
            self.reset();
        }
        let any_rel = ids.iter().any(|&i| !word(&self.items[i].pre, COND) && !matches!(&self.items[i].read.stmts[..], [Stmt::Chain { open: false, sides, .. }] if sides.len() == 1) && !matches!(self.items[i].read.stmts[..], [Stmt::Unreadable(_)]));
        let count = ids.iter().filter(|&&i| !word(&self.items[i].pre, COND)).count();
        let limit = word(&plain_text, &["lim"]);
        // 1 + 2 + ... + 100, 0.333...
        let dots = ["...", "…", "⋯", "\\cdots", "\\ldots", "\\dots"].iter().any(|d| {
            source.split(d).zip(source.split(d).skip(1)).any(|(a, b)| a.trim_end().ends_with(|c: char| c.is_ascii_digit() || "+-*·×,".contains(c)) || b.trim_start().starts_with(['+', '-', '*', '×', '=']))
        });
        if (limit || dots) && !ids.is_empty() {
            self.unread = Some(number);
            let mut c = Check::new(Status::CannotTell, if limit { "I can't check limits yet." } else { "I can't read the dots as an exact expression, so I can't check this line." });
            c.read_as = source.clone();
            checks.push(c);
            ids.clear();
        }
        for &i in &ids {
            self.now = i;
            // "Evaluate x^2 - 2x at x = 5"
            let task_here = matches!(self.cur, Cur::None) && word(&self.items[i].pre, &["evaluate", "simplify", "expand", "factor", "differentiate", "integrate", "find", "compute", "calculate", "value"]);
            let any_rel = any_rel && !task_here;
            let stmts = self.items[i].read.stmts.clone();
            let text = self.items[i].read.text.clone();
            let bare = matches!(&stmts[..], [Stmt::Chain { open: false, sides, .. }] if sides.len() == 1);
            let unread = matches!(&stmts[..], [Stmt::Unreadable(_)]);
            // "through (1, 2) and (3, 8)" names points
            if unread && !crate::text::has_rel(&text) && text.starts_with('(') && text.contains(',') {
                continue;
            }
            if (bare && (any_rel || !self.worth_reading(count) && !task_here)) || (unread && !crate::text::has_rel(&text) && (any_rel || !self.worth_reading(count) && !task_here)) {
                continue;
            }
            for s in stmts {
                let from = self.unread.or(self.cur_line);
                let mut c = self.statement(s, &plain_text);
                if c.read_as.is_empty() {
                    c.read_as = crate::text::as_read(&text);
                }
                if !matches!(c.status, Status::Prose | Status::Given) && compared.is_none() {
                    compared = from.filter(|n| *n != number);
                }
                if c.status == Status::Breaks {
                    let relative = c.witness.as_ref().is_some_and(|w| !w.at.is_empty());
                    // "Compound interest: 3 * 4 = 13": strange words don't touch a claim about
                    // plain numbers unless one follows it directly, as in "1/2 + 1/4 = 3 quarters"
                    let numbers = !relative && c.lost.is_empty() && c.invented.is_empty();
                    let odd = vague(&plain_text, numbers).map(|w| w.to_string()).or_else(|| strange(if numbers { &self.items[i].after } else { &plain_text }));
                    if let (Some(u), true) = (self.unread, relative) {
                        c = Check::new(Status::CannotTell, format!("This doesn't fit the last line I could read, but I couldn't read line {u} in between, so I can't say where the slip is."));
                    } else if let Some(w) = odd {
                        c = Check::new(Status::CannotTell, format!("Read literally this isn't true, but I don't understand “{w}” yet, so I may be misreading the line."));
                        if relative {
                            self.unread = Some(number);
                            misread = true;
                        }
                    } else {
                        self.broken = true;
                    }
                    c.read_as = crate::text::as_read(&text);
                }
                if !matches!(c.status, Status::Prose) && !matches!(self.cur, Cur::None) {
                    self.cur_line = Some(number);
                    if c.status != Status::CannotTell && !misread && (c.status != Status::Given || c.why == "The starting point.") {
                        self.unread = None;
                    }
                }
                checks.push(c);
            }
        }
        // statements made in words
        if !checks.iter().any(|c| c.status == Status::Breaks) {
            if let Some(c) = self.words(&plain_text, !checks.is_empty()) {
                if c.status == Status::Breaks {
                    self.broken = true;
                }
                compared = compared.or(self.cur_line);
                checks.push(c);
            }
        }
        // "2x + 1 when x = 3" sets the value for the whole chain
        let started = self.env.len() > env0.len() && checks.len() > 1 && checks.iter().all(|c| c.status == Status::Given) && matches!(self.cur, Cur::Expr(_));
        if !started && !self.persistent_env(&plain_text) {
            self.env = env0;
        }
        for c in &mut checks {
            let own = |s: &mut String| *s = s.replace('Ɛ', "E").replace('Ɩ', "I");
            own(&mut c.why);
            [&mut c.when, &mut c.lost, &mut c.invented].into_iter().flatten().for_each(own);
            c.caution.iter_mut().for_each(own);
            if let Some(w) = &mut c.witness {
                w.at.iter_mut().for_each(|(k, v)| {
                    own(k);
                    own(v);
                });
                w.left.iter_mut().chain(w.right.iter_mut()).for_each(own);
            }
        }
        let status = checks.iter().map(|c| c.status).max_by_key(|s| s.rank()).unwrap_or(Status::Prose);
        LineReport { number, source, status, checks, compared_to: compared, after_break: was_broken }
    }
    fn persistent_env(&self, s: &str) -> bool {
        matches!(self.cur, Cur::None | Cur::Expr(_)) && has(s, &["evaluate", "find the value", "compute", "value of"]) || (s.starts_with("let") || s.starts_with("given") || s.starts_with("when") || s.starts_with("for ")) && !self.solving && self.items.iter().filter(|i| i.line == self.items[self.now.min(self.items.len() - 1)].line).count() == 1
    }
    /// "Factor both: ..." names a step; "Factor x^2 - 4" sets a new task.
    fn is_step(&self, i: usize) -> bool {
        const FILL: &[&str] = &["|", "the", "following", "this", "expression", "problem", "function", "integral", "derivative", "of", "equation", "for", "x"];
        let it = &self.items[i];
        let extra = it.pre.split_whitespace().skip(1).any(|w| !FILL.contains(&w));
        let same = match (&self.cur, &it.read.stmts[..]) {
            (Cur::Expr(e), [Stmt::Chain { open: false, sides, .. }]) => {
                let mut n = Notes::default();
                resolve(&sides[0], &self.defs, &mut n).is_ok_and(|v| !heavy(&v) && self.quick_identity(e, &v))
            }
            _ => false,
        };
        it.fresh && extra || same
    }
    /// "First term a = 5, difference d = 3": once d has a value, a = 5 is one too and not an
    /// equation to go on with.
    fn name_value(&mut self) {
        let Cur::Form(p @ Form::Atom(a, Rel::Eq, b)) = &self.cur else { return };
        if a.as_sym().is_some() && b.variables().is_empty() && self.orig.as_ref() == Some(p) && self.parent.is_none() && !self.defs.iter().any(|d| a.is_sym(&d.name)) {
            self.defs.push(Def { name: a.to_string(), param: None, body: b.clone() });
            self.cur = Cur::None;
            self.orig = None;
        }
    }
    /// The previous formula was a final answer.
    fn finished(&self) -> bool {
        match &self.cur {
            Cur::Form(f) => f.vars().first().is_some_and(|x| f.solved(x)),
            _ => true,
        }
    }
    fn reset(&mut self) {
        self.defs.clear();
        self.cur = Cur::None;
        self.cur_line = None;
        self.orig = None;
        self.given = Form::All;
        self.env.clear();
        self.typed = None;
        self.slope = None;
        self.anti = None;
        self.goal = None;
        self.last = None;
        self.parent = None;
        self.systems.clear();
        self.solving = false;
        self.rounded = false;
        self.unread = None;
        self.identity_of = None;
        self.implicit = None;
        self.split = None;
    }
    /// Is a formula without "=" the subject of the line, or just mentioned in a sentence?
    fn worth_reading(&self, n: usize) -> bool {
        const OK: &[&str] = &[
            "simplify", "expand", "factor", "differentiate", "integrate", "evaluate", "the", "answer", "final", "result", "so", "therefore", "thus", "we", "get", "gives", "is",
            "hence", "then", "which", "find", "derivative", "integral", "of", "compute", "calculate", "simplifies", "to", "now", "finally", "expression", "function", "fully",
            "completely", "a", "becomes", "and", "problem", "start", "starting", "original", "distribute", "combine", "like", "terms", "rewrite", "simplifying", "expanding", "factoring", "cancel", "it", "has", "you", "i", "or", "that", "be", "equals", "write", "as", "first", "next", "finding", "check", "distributing", "combining", "group", "multiply", "add", "subtract", "divide", "apply", "rule", "power", "chain", "product", "quotient", "using", "use", "by", "in", "simplified", "form", "work", "out", "value", "exactly", "solution", "with", "respect", "✓", "indefinite", "definite",
        ];
        let it = &self.items[self.now];
        const LEAD: &[&str] = &["is", "get", "gives", "equals", "answer", "result", "so", "therefore", "have", "becomes", "to", "obtain", "thus", "hence", "then", "finally", "now", "simplify", "expand", "evaluate"];
        // "multiply by 2" mentions a number; "we get 2x" claims a result
        const STEP: &[&str] = &["factor", "expand", "cancel", "distribute", "simplify", "combine", "collect", "multiply", "divide", "rewrite", "group", "rearrange", "add", "subtract", "substitute", "apply", "step", "result", "answer"];
        let line = &self.lines[it.line].plain;
        let last = self.items.get(self.now + 1).is_none_or(|t| t.line != it.line);
        // "Q: 15 - 3 × 2" followed by "= 15 - 6"
        let next = self.items.get(self.now + 1);
        if it.fresh && next.is_some_and(|t| t.line == it.line + 1 && matches!(t.read.stmts[..], [Stmt::Chain { open: true, .. }])) && it.read.text.contains(['+', '-', '*', '/', '^', '(']) {
            return true;
        }
        // "Cancel (x-3) and x: 2/3"
        if it.fresh && last && it.post.trim().is_empty() && line.contains(':') && word(line.split(' ').next().unwrap_or(""), STEP) {
            return true;
        }
        if n > 1 {
            return false;
        }
        let leads = it.fresh || it.pre.split_whitespace().last().is_none_or(|w| LEAD.contains(&w));
        leads && it.pre.split_whitespace().chain(it.post.split_whitespace()).all(|w| OK.contains(&w))
    }
    /// Statements before the current one are done; what comes later about the same unknown?
    fn upcoming(&self, x: &Expr) -> Vec<Form> {
        let mut out = vec![];
        for it in self.items.iter().skip(self.now + 1).take(24) {
            if self.lines[it.line].plain.starts_with('\u{5}') {
                break;
            }
            if has(&it.pre, REJECT) || has(&it.post, REJECT) || has(&self.lines[it.line].plain, &["check", "verify"]) {
                continue;
            }
            for s in &it.read.stmts {
                let f = match s {
                    Stmt::Claim(f) => f.clone(),
                    Stmt::Chain { open: false, sides, .. } if sides.len() >= 2 => Form::eq(&sides[0], &sides[1]),
                    _ => continue,
                };
                let mut n = Notes::default();
                let f = f.map(&mut |e| resolve(e, &self.defs, &mut n).unwrap_or(e.clone()));
                if f.vars() == [x.clone()] {
                    out.push(f);
                }
            }
        }
        out
    }
    fn rejected_later(&self) -> bool {
        let l = self.items[self.now].line;
        self.lines.iter().skip(l).take_while(|t| t.number == self.lines[l].number || !t.plain.starts_with('\u{5}')).any(|t| has(&t.plain, REJECT) || t.plain.contains('≠') || has(&t.plain, &["only x", "only solution", "only the"]))
    }

    // ---------- one statement ----------
    fn statement(&mut self, s: Stmt, plain_text: &str) -> Check {
        let (pre, post) = (self.items[self.now].pre.clone(), self.items[self.now].post.clone());
        let reject = has(&pre, REJECT) || has(&post, REJECT);
        let checking = has(plain_text, &["check", "verif", "plug", "test"]) && !plain_text.contains("solve");
        // "from x = 1 to x = 3" names a range
        if word(pre.split_whitespace().last().unwrap_or(""), &["from", "to", "between"]) && matches!(&s, Stmt::Chain { open: false, sides, .. } if sides.len() == 2 && sides[0].as_sym().is_some() && sides[1].variables().is_empty()) {
            return Check::new(Status::Prose, "An end of a range.");
        }
        match s {
            Stmt::Unreadable(m) => {
                self.unread = Some(self.lines[self.items[self.now].line].number);
                Check::new(Status::CannotTell, format!("{m}. The next line is compared with the last one I could read."))
            }
            Stmt::Differential(v) => {
                let mut out = Check::new(Status::CannotTell, "I can't read this differential.");
                for w in v.windows(2) {
                    // du = 2x dx = ...: each side is compared with the first
                    out = self.differential(&v[0], &w[1]);
                    if matches!(out.status, Status::Breaks | Status::CannotTell) {
                        break;
                    }
                }
                out
            }
            // r(t) = 2 sin t, r'(t) = 2 cos t
            Stmt::Claim(Form::And(v)) if !matches!(self.cur, Cur::Form(_)) && v.len() > 1 && split_claims(&v) => {
                let mut worst: Option<Check> = None;
                for f in &v {
                    let Form::Atom(a, _, b) = f else { continue };
                    let c = self.chain(false, vec![a.clone(), b.clone()], false, &pre, reject, checking);
                    if worst.as_ref().is_none_or(|w| c.status.rank() > w.status.rank()) {
                        worst = Some(c);
                    }
                }
                worst.unwrap_or_else(|| Check::new(Status::CannotTell, "I can't read this line."))
            }
            // dy/du = 3u^2, du/dx = cos x: each is a claim of its own
            Stmt::Claim(Form::And(v)) if !matches!(self.cur, Cur::Form(_)) && v.len() > 1 && v.iter().all(|f| matches!(f, Form::Atom(a, Rel::Eq, _) if a.head_name() == Some("Deriv"))) => {
                let mut worst: Option<Check> = None;
                for f in &v {
                    if let Form::Atom(a, _, b) = f {
                        let c = self.chain(false, vec![a.clone(), b.clone()], false, &pre, reject, checking);
                        if worst.as_ref().is_none_or(|w| c.status.rank() > w.status.rank()) {
                            worst = Some(c);
                        }
                    }
                }
                worst.unwrap_or_else(|| Check::new(Status::CannotTell, "I can't read this line."))
            }
            Stmt::Claim(f) => {
                // f(x) = 3x + 2, g(x) = x^2
                let fun = |a: &Expr| a.head_name().is_some_and(|h| h.chars().count() == 1) && a.args().len() == 1 && a.args()[0].as_sym().is_some();
                if matches!(f, Form::And(_)) && f.atoms().iter().all(|(a, r, _)| *r == Rel::Eq && fun(a) && !self.defs.iter().any(|d| Some(d.name.as_str()) == a.head_name())) {
                    for (a, _, b) in f.atoms() {
                        self.defs.push(Def { name: a.head_name().unwrap().into(), param: Some(a.args()[0].clone()), body: b.clone() });
                    }
                    return Check::new(Status::Given, "I take these as the meaning of the functions.");
                }
                // u = x², v = sin x, when u' comes up later
                if let (Form::And(v), true) = (&f, matches!(self.cur, Cur::None | Cur::Expr(_))) {
                    let names: Vec<Expr> = v.iter().filter_map(|g| match g {
                        Form::Atom(a, Rel::Eq, b) if a.as_sym().is_some() && !b.variables().is_empty() && !b.contains(a) => Some(a.clone()),
                        _ => None,
                    }).collect();
                    let used = |n: &Expr| self.items[self.now + 1..].iter().any(|i| i.read.text.contains(&format!("Deriv(({n})")));
                    let own = |f: &Form| f.vars().iter().filter(|x| !names.contains(x)).count() == 1;
                    if names.len() == v.len() && names.iter().any(used) && v.iter().all(|g| own(g) && g.vars().len() == 2) && !names.iter().any(|n| self.defs.iter().any(|d| n.is_sym(&d.name))) {
                        for g in v {
                            if let Form::Atom(a, _, b) = g {
                                self.defs.push(Def { name: a.to_string(), param: None, body: b.clone() });
                            }
                        }
                        return Check::new(Status::Given, "I take these as the meaning of the letters.");
                    }
                }
                // u = sin x, y = u^3 beside y = (sin x)^3
                if let (true, Form::And(_), false) = (matches!(self.cur, Cur::Expr(_)) && !self.solving && !reject, &f, f.atoms().is_empty()) {
                    let ok = f.atoms().iter().all(|(a, r, b)| *r == Rel::Eq && a.as_sym().is_some() && !b.contains(a) && !b.variables().is_empty());
                    if ok {
                        let atoms: Vec<(Expr, Expr)> = f.atoms().iter().map(|(a, _, b)| ((*a).clone(), (*b).clone())).collect();
                        let (old, new): (Vec<_>, Vec<_>) = atoms.into_iter().partition(|(a, _)| self.defs.iter().any(|d| a.is_sym(&d.name)));
                        for (a, b) in new {
                            self.defs.push(Def { name: a.to_string(), param: None, body: b });
                        }
                        for (a, b) in old {
                            if let (Ok((u, _)), Ok((v, _))) = (self.side(&a), self.side(&b)) {
                                let c = self.equal(&u, &v, false);
                                if c.status != Status::Follows {
                                    return c;
                                }
                            }
                        }
                        return Check::new(Status::Given, "I take this as notation.");
                    }
                }
                let typed = f.clone();
                let f = match self.resolve_form(&f) {
                    Ok(f) => f,
                    Err(m) => return Check::new(Status::CannotTell, m),
                };
                if reject {
                    return self.rejection(&f);
                }
                if !(checking && self.rejected_later()) {
                    if let Some(c) = self.false_number(&f) {
                        return c;
                    }
                }
                // critical points x = 4, x = -2, then the ranges: these belong to the inequality
                if let (Some(o), Cur::Form(p), [x]) = (&self.orig, &self.cur, &f.vars()[..]) {
                    let eq = |g: &Form| !g.atoms().is_empty() && g.atoms().iter().all(|a| a.1 == Rel::Eq);
                    let ineq = |g: &Form| !g.atoms().is_empty() && g.atoms().iter().all(|a| !matches!(a.1, Rel::Eq | Rel::Ne));
                    if o.vars() == [x.clone()] && ineq(o) && eq(p) && ineq(&f) && f.solved(x) && !word(&pre, COND) {
                        self.cur = Cur::Form(o.clone());
                        self.parent = None;
                        return self.claim(f);
                    }
                }
                if self.is_condition(&f, &pre) {
                    return self.condition(f, &pre);
                }
                // let u = x and v = e^x
                if word(&pre, &["let", "put", "choose", "with", "define"]) && matches!(f, Form::And(_)) && f.atoms().iter().all(|(a, r, b)| *r == Rel::Eq && a.as_sym().is_some() && !b.contains(a)) {
                    for (a, _, b) in f.atoms() {
                        if self.defs.iter().any(|d| a.is_sym(&d.name)) {
                            continue;
                        }
                        self.defs.push(Def { name: a.to_string(), param: None, body: b.clone() });
                    }
                    return Check::new(Status::Given, "I take this as notation.");
                }
                // 4(8) - 7 = 25 and 2(8) + 9 = 25
                if f.vars().is_empty() && !f.atoms().is_empty() && (!matches!(self.cur, Cur::None) || f.truth() == Some(true)) {
                    if let Some(c) = self.numbers(&f, checking) {
                        return c;
                    }
                }
                // e^(ln 5) = 5 and ln(e^x) = x
                if matches!(self.cur, Cur::None) && !self.solving && f.atoms().len() > 1 && f.atoms().iter().all(|(a, r, b)| *r == Rel::Eq && self.quick_identity(a, b)) {
                    return Check::new(Status::Follows, "Both sides are equal in each of these.");
                }
                let c = self.claim(f);
                self.in_letters(typed, c)
            }
            Stmt::Chain { open, sides, approx } => self.chain(open, sides, approx, &pre, reject, checking),
        }
    }
    fn resolve_form(&mut self, f: &Form) -> Result<Form, String> {
        let mut n = Notes::default();
        let mut bad = None;
        let g = f.map(&mut |e| match resolve(e, &self.defs, &mut n) {
            Ok(v) => v,
            Err(m) => {
                bad.get_or_insert(m);
                e.clone()
            }
        });
        if n.anti.is_some() || n.blow.is_some() || n.endless.is_some() || !n.env.is_empty() {
            return Err("I can't follow an integral inside this statement yet".into());
        }
        if let Some(m) = bad { Err(m) } else { Ok(g) }
    }
    /// The first part of a statement that is about plain numbers and false: "9 - 28 = -11 < 0".
    fn false_number(&mut self, f: &Form) -> Option<Check> {
        if matches!(f, Form::Or(_)) || !self.systems.is_empty() {
            return None;
        }
        let gap = |f: &Form| f.atoms().iter().any(|(a, _, b)| never(a, b));
        // 0 = 5 closes an equation that has no solution
        if f.atoms().iter().any(|(a, _, b)| !(a.variables().is_empty() && b.variables().is_empty()) && never(a, b)) || f.atoms().len() == 1 && matches!(&self.cur, Cur::Form(p) if gap(p)) {
            return None;
        }
        let approx = self.items[self.now].read.text.contains('≈');
        for (a, r, b) in f.atoms() {
            if !a.variables().is_empty() || !b.variables().is_empty() || Form::Atom(a.clone(), r, b.clone()).truth() != Some(false) {
                continue;
            }
            if r == Rel::Eq {
                let c = self.equal(a, b, approx);
                if c.status == Status::Breaks {
                    return Some(c);
                }
                continue;
            }
            let mut c = Check::new(Status::Breaks, format!("{} {} {} is not true: the left is {}, the right is {}.", plain(a), r.text(), plain(b), show(a), show(b)));
            c.witness = Some(witness(&[], Some(a), Some(b)));
            return Some(c);
        }
        None
    }
    /// A statement about plain numbers stands on its own unless it closes an argument.
    fn numbers(&mut self, f: &Form, checking: bool) -> Option<Check> {
        let f = &f.map(&mut |e| if e.is_atom() { e.clone() } else { arith::canon(e) });
        if let Cur::Form(p) = &self.cur {
            if let [x] = &p.vars()[..] {
                if compare(&Form::And(vec![p.clone(), self.given.clone()]), &Form::And(vec![f.clone(), self.given.clone()]), x).same() {
                    return None;
                }
            }
        }
        match f.truth() {
            Some(true) => Some(Check::new(Status::Follows, "True: both sides are exactly the same number.")),
            Some(false) if checking && self.rejected_later() => Some(Check::new(Status::Follows, "This test fails, so the value being tested is not a solution.")),
            Some(false) => {
                let (a, r, b) = f.atoms().into_iter().find(|(a, r, b)| Form::Atom((*a).clone(), *r, (*b).clone()).truth() == Some(false))?;
                let mut c = Check::new(Status::Breaks, format!("{} {} {} is not true: the left is {}, the right is {}.", plain(a), r.text(), plain(b), show(a), show(b)));
                c.witness = Some(witness(&[], Some(a), Some(b)));
                Some(c)
            }
            None => Some(Check::new(Status::CannotTell, "I can't settle this statement about numbers.")),
        }
    }
    /// "since x > 0", "x ≠ 1", "for 0 ≤ x < 2π"
    fn is_condition(&self, f: &Form, pre: &str) -> bool {
        let at = f.atoms();
        if at.is_empty() {
            return false;
        }
        let side = at.iter().all(|a| a.1 != Rel::Eq);
        if side && at.iter().all(|a| a.1 == Rel::Ne) {
            return !f.vars().is_empty();
        }
        let equation = match &self.cur {
            Cur::Form(p) => p.atoms().iter().any(|a| a.1 == Rel::Eq),
            Cur::Expr(_) => true,
            Cur::None => false,
        };
        side && !f.vars().is_empty() && (equation || word(pre, COND)) && (word(pre, COND) || f.vars().iter().all(|x| f.solved(x)))
    }
    fn condition(&mut self, f: Form, pre: &str) -> Check {
        let mut c = Check::new(Status::Given, "I take this as a condition for the lines that follow.");
        // a condition that throws away a real solution deserves a word
        if let (Cur::Form(p), [x]) = (&self.cur, &f.vars()[..]) {
            if p.vars() == [x.clone()] {
                let d = compare(&Form::And(vec![p.clone(), self.given.clone()]), &f, x);
                if let Some(v) = d.lost.first() {
                    if !word(pre, &["given", "assuming", "assume", "where", "for", "domain", "suppose", "with"]) {
                        c.caution = Some(format!("{} = {} solves the line before, and this condition leaves it out.", plain(x), plain(v)));
                    }
                }
            }
        }
        self.given = Form::and(match std::mem::replace(&mut self.given, Form::All) {
            Form::All => vec![f],
            Form::And(mut v) => {
                v.push(f);
                v
            }
            g => vec![g, f],
        });
        c
    }
    /// (t - 3)(t + 1) = 0, then t = 3 or t = -9 with t = √x: as statements about x both say
    /// √x = 3, but -9 is still a wrong value for t.
    fn in_letters(&mut self, s: Form, c: Check) -> Check {
        let old = self.typed.replace(s.clone());
        let (Some(p), Status::Follows, [t]) = (old, c.status, &s.vars()[..]) else { return c };
        if p.vars() != [t.clone()] || !s.solved(t) || !self.defs.iter().any(|d| t.is_sym(&d.name)) || !s.atoms().iter().all(|a| a.1 == Rel::Eq) {
            return c;
        }
        let d = compare(&p, &s, t);
        let Some(v) = d.gained.first() else { return c };
        let mut k = Check::new(Status::Breaks, format!("{t} = {} does not satisfy the line before it.", show_point(v)));
        k.witness = Some(witness(&[(t.clone(), v.clone())], None, None));
        k.invented = values(&d.gained);
        k
    }
    /// "t = 5, since t = -1 is not possible": is x = v ruled out by the words of this line?
    fn dismissed(&self, x: &Expr, v: &Expr) -> bool {
        let line = self.items[self.now].line;
        self.items[self.now + 1..].iter().take_while(|i| i.line == line).any(|i| {
            (has(&i.post, REJECT) || has(&i.pre, REJECT))
                && matches!(&i.read.stmts[..], [Stmt::Chain { sides, .. }] if sides.len() == 2 && sides[0] == *x && sides[1].variables().is_empty() && sign(&minus(&sides[1], v)) == Some(0))
        })
    }
    /// "f'(x) = 0 when x = 3": the value belongs to the equation just written.
    fn pinned(&mut self, x: &Expr, v: &Expr, pre: &str) -> Option<Check> {
        let it = &self.items[self.now];
        let near = self.now > 0 && !it.fresh && self.items[self.now - 1].line == it.line && matches!(self.items[self.now - 1].read.stmts[..], [Stmt::Chain { open: false, .. }]);
        let Cur::Form(Form::Atom(l, Rel::Eq, r)) = &self.cur else { return None };
        if !near || !word(pre, &["at", "when"]) || Form::eq(l, r).vars() != [x.clone()] {
            return None;
        }
        let (l, r) = (l.subst_raw(x, v), r.subst_raw(x, v));
        if sign(&minus(&l, &r)) == Some(0) && defined(&l) == Some(true) {
            return Some(Check::new(Status::Follows, format!("{} = {} does satisfy this equation.", plain(x), show(v))));
        }
        if !(defined(&l) == Some(true) && defined(&r) == Some(true) && sign(&minus(&l, &r)).is_some_and(|s| s != 0)) {
            return None;
        }
        let mut c = Check::new(Status::Breaks, format!("{} = {} does not satisfy this equation: the left is {}, the right is {}.", plain(x), show(v), show(&l), show(&r)));
        c.witness = Some(witness(&[(x.clone(), v.clone())], Some(&l), Some(&r)));
        Some(c)
    }
    /// Does x = v solve any equation written so far? Only then is there something to rule out.
    fn proposed(&self, x: &Expr, v: &Expr) -> bool {
        let fits = |a: &Expr, b: &Expr| {
            let f = Form::eq(a, b);
            f.vars() == [x.clone()] && holds(&f, x, v) != Some(false)
        };
        matches!(&self.cur, Cur::Form(p) if holds(p, x, v) != Some(false))
            || self.items[..self.now].iter().any(|i| i.read.stmts.iter().any(|s| match s {
                Stmt::Chain { open: false, sides, .. } => sides.windows(2).any(|w| fits(&w[0], &w[1])),
                Stmt::Claim(f) => f.atoms().iter().any(|(a, r, b)| *r == Rel::Eq && fits(a, b)),
                _ => false,
            }))
    }
    /// "x = 1 is extraneous"
    fn rejection(&mut self, f: &Form) -> Check {
        let vars = f.vars();
        if let (Some(o), [x]) = (&self.orig, &vars[..]) {
            if f.solved(x) && f.atoms().iter().all(|a| a.1 == Rel::Eq) && o.vars() == vars {
                for (a, _, b) in f.atoms() {
                    let v = if a == x { b } else { a };
                    match holds(&Form::And(vec![o.clone(), self.given.clone()]), x, v) {
                        Some(true) if !self.broken => {
                            let it = &self.items[self.now];
                            const VERB: &[&str] = &["reject", "discard", "exclude", "ignore", "eliminate"];
                            let clear = it.pre.split_whitespace().last().is_some_and(|w| VERB.contains(&w)) || has(it.post.split(',').next().unwrap_or(""), &["is extraneous", "rejected", "discarded", "is not a solution", "isn't a solution", "doesn't work", "does not work", "is invalid"]);
                            if !clear && matches!(&self.cur, Cur::Form(p) if holds(p, x, v) == Some(false)) {
                                return Check::new(Status::Prose, "A value that is being ruled out.");
                            }
                            if !clear {
                                // "without the extraneous root, x = 3"
                                return self.claim(f.clone());
                            }
                            let mut c = Check::new(Status::Breaks, format!("{} = {} does satisfy the original line, so it shouldn't be thrown out.", plain(x), plain(v)));
                            c.lost = vec![plain(v)];
                            c.witness = Some(witness(&[(x.clone(), v.clone())], None, None));
                            return c;
                        }
                        Some(false) if !self.broken && !self.proposed(x, v) => {
                            // "width can't be negative, so w = 9" when 9 was never a candidate
                            return self.claim(f.clone());
                        }
                        Some(false) if self.broken => return Check::new(Status::Prose, "A value that is being ruled out."),
                        Some(false) => {
                            // what remains
                            if let Cur::Form(p) = &self.cur {
                                let rest = Form::And(vec![p.clone(), Form::Atom(x.clone(), Rel::Ne, v.clone())]);
                                self.cur = Cur::Form(rest);
                            }
                            return Check::new(Status::Follows, format!("Right: {} = {} doesn't satisfy the original line.", plain(x), plain(v)));
                        }
                        _ => return Check::new(Status::CannotTell, "I can't settle whether this value satisfies the original line."),
                    }
                }
            }
        }
        if vars.is_empty() {
            return match f.truth() {
                Some(false) => Check::new(Status::Follows, "Right, this statement is false."),
                Some(true) if f.atoms().iter().any(|a| a.1 == Rel::Ne) => Check::new(Status::Follows, "Right: the two sides are different, so the value being tested fails."),
                Some(true) => Check::new(Status::CannotTell, "The formula here is true, so I may have misread the sentence."),
                None => Check::new(Status::Prose, "A value that is being ruled out."),
            };
        }
        Check::new(Status::Prose, "A value that is being ruled out.")
    }
    fn words(&mut self, s: &str, had: bool) -> Option<Check> {
        let none = has(s, &["no solution", "no real solution", "no real root", "has no solutions", "no solutions", "∅", "never true", "no such x"]) || (s.contains("contradiction") && !had);
        let all = has(s, &["all real numbers", "infinitely many solutions", "every real number", "true for all", "always true", "any real number"]);
        if s.contains("no solution for") || !(none || all) || (had && !matches!(self.cur, Cur::Form(_))) {
            return None;
        }
        let Cur::Form(_) = &self.cur else { return None };
        self.now = self.now.min(self.items.len().saturating_sub(1));
        let target = if none { Form::None } else { Form::All };
        let o = self.orig.clone()?;
        let vars = o.vars();
        if !self.broken && vars.len() == 1 {
            let d = compare(&Form::And(vec![o.clone(), self.given.clone()]), &Form::And(vec![target.clone(), self.given.clone()]), &vars[0]);
            if d.same() {
                self.cur = Cur::Form(target);
                let mut c = Check::new(Status::Follows, if none { "Right: no real number satisfies the original line." } else { "Right: every real number for which both sides make sense satisfies it." });
                c.read_as = if none { "no solution".into() } else { "all real numbers".into() };
                return Some(c);
            }
        }
        let c = self.claim(target);
        Some(c)
    }

    // ---------- chains of "=" ----------
    fn side(&mut self, e: &Expr) -> Result<(Expr, Notes), String> {
        let mut n = Notes::default();
        // LHS / RHS of an identity being proved
        let e = match &self.identity_of {
            Some((l, r)) => e.subst_raw(&Expr::sym("LHS"), l).subst_raw(&Expr::sym("lhs"), l).subst_raw(&Expr::sym("RHS"), r).subst_raw(&Expr::sym("rhs"), r),
            None => e.clone(),
        };
        let v = resolve(&e, &self.defs, &mut n)?;
        if heavy(&v) {
            return Err("This expression is too large for me to check".into());
        }
        n.whole = matches!(e.head_name(), Some("Integ" | "Brack"));
        Ok((v, n))
    }
    fn mentions(&self, ws: &[&str]) -> bool {
        self.lines.iter().any(|l| has(&l.plain, ws))
    }
    fn is_def(&self, name: &str, body: &Expr, pre: &str) -> bool {
        if self.defs.iter().any(|d| d.name == name) {
            return false;
        }
        let v = Expr::sym(name);
        if body.contains(&v) {
            return false;
        }
        if word(pre, &["let", "define", "put", "set", "substitution", "call", "choose", "pick", "take"]) && !(self.solving && body.variables().is_empty()) {
            return true;
        }
        let dy = [format!("d{name}/d"), format!("d{name} /"), format!("{name}'"), format!("{name}′")];
        if self.lines.iter().any(|l| dy.iter().any(|t| l.plain.contains(t.as_str())) || l.plain.contains(&format!("{{d{name}}}")) ) || self.items.iter().any(|i| i.read.stmts.iter().any(|s| mentions_deriv(s, &v) || matches!(s, Stmt::Differential(..)) && i.read.text.contains(&format!("d{name}")))) {
            return true;
        }
        match &self.cur {
            Cur::Form(p) => !p.vars().contains(&v) && self.systems.iter().all(|s| !s.1.contains(&v)),
            Cur::Expr(p) => !p.contains(&v),
            Cur::None => false,
        }
    }
    fn chain(&mut self, open: bool, sides: Vec<Expr>, approx: bool, pre: &str, reject: bool, checking: bool) -> Check {
        let mut raw = sides;
        self.named = !open && raw.len() > 2 && raw[0].as_sym().is_some();
        // "v = 0 at t = 1" after v(t) = ... asks about v(t)
        if let ([a, b], false) = (&raw[..], open) {
            let own = a.as_sym().and_then(|n| self.defs.iter().rev().find(|d| d.name == n.name()));
            if let (Some(Def { name, param: Some(t), .. }), true) = (own, b.variables().is_empty()) {
                raw[0] = Expr::call(name, vec![t.clone()]);
            }
        }
        if reject && !open && raw.len() == 2 && raw[0].as_sym().is_some() && raw[1].variables().is_empty() && matches!(self.cur, Cur::Form(_)) {
            return self.rejection(&Form::eq(&raw[0], &raw[1]));
        }
        if !open && !self.systems.is_empty() && raw.len() >= 2 {
            self.settle(&raw.iter().flat_map(|e| e.variables()).collect::<Vec<_>>());
        }
        // "Tangent: y = 9(x - 2) + 2 = 9x - 16" is a new line, not the old y
        if !open && raw.len() >= 2 && raw[0].as_sym().is_some() && word(pre, &["tangent", "normal"]) {
            raw.remove(0);
            self.reset();
            return self.links(raw, approx);
        }
        if let (false, true, Some(h)) = (open, raw.len() == 2, raw[0].head_name().filter(|h| h.starts_with("Inver"))) {
            return self.inverse(&h.to_string(), &raw[0].args()[0].clone(), &raw[1]);
        }
        // definitions: f(x) = ..., y = ..., let u = ...
        if !open && raw.len() >= 2 {
            let lhs = raw[0].clone();
            let fun = lhs.head_name().filter(|h| h.chars().count() == 1 && lhs.args().len() == 1 && lhs.args()[0].as_sym().is_some()).map(|h| (h.to_string(), Some(lhs.args()[0].clone())));
            let name = fun.or_else(|| lhs.as_sym().filter(|_| !lhs.variables().is_empty()).map(|s| (s.name().to_string(), None)));
            if let Some((name, param)) = name {
                let known = self.defs.iter().any(|d| d.name == name && (param.is_none() || d.param.is_some()));
                if !known && (param.is_some() || self.is_def(&name, &raw[1], pre)) {
                    let body = match self.side(&raw[1]) {
                        Ok((b, n)) if n.anti.is_none() && n.blow.is_none() && n.endless.is_none() && n.env.is_empty() => b,
                        Ok((b, n)) => {
                            // I = ∫ ...: the name is only a label
                            raw.remove(0);
                            if n.anti.is_some() && has_integral(&b) {
                                self.defs.push(Def { name, param: None, body: b });
                            }
                            return self.links(raw, approx);
                        }
                        Err(m) => return Check::new(Status::CannotTell, m),
                    };
                    if param.is_none() && body.variables().is_empty() {
                        self.name_value();
                    }
                    self.defs.push(Def { name: name.clone(), param: param.clone(), body: body.clone() });
                    if matches!(self.cur, Cur::None) || (param.is_some() && !self.solving) {
                        if !matches!(self.cur, Cur::Form(_)) {
                            self.cur = Cur::Expr(body.clone());
                        }
                    }
                    // "let u = x^2" is an aside: "= ..." still continues the main line
                    let aside = self.items.iter().any(|i| i.read.stmts.iter().any(|s| matches!(s, Stmt::Differential(..)))) || word(pre, &["let", "put", "set", "substitution", "choose", "pick", "take"]) || matches!(&self.cur, Cur::Expr(e) if has_integral(e));
                    if !aside || self.last.is_none() {
                        self.last = Some((body, Notes::default()));
                    }
                    if raw.len() > 2 {
                        raw.remove(0);
                        return self.links(raw, approx);
                    }
                    // v = e^x after dv = e^x dx
                    if let Some(c) = self.pending_differential(&name) {
                        return c;
                    }
                    if let Some(c) = self.solves_slope(&name, &raw[1]) {
                        return c;
                    }
                    return Check::new(Status::Given, format!("I take this as the meaning of {name}."));
                }
            }
        }
        if raw.len() == 1 && !open {
            return self.bare(&raw[0]);
        }
        if !open && word(pre, &["at", "when", "if", "for", "substitute", "substituting", "sub", "plug", "plugging", "putting", "given", "let", "suppose", "using"]) && raw.len() == 2 {
            // "when x = 3"
            let (a, b) = (&raw[0], &raw[1]);
            if a.as_sym().is_some() && b.variables().is_empty() && !(self.solving && matches!(self.cur, Cur::None)) {
                if let Ok((b, _)) = self.side(b) {
                    if let Some(c) = self.pinned(a, &b, pre) {
                        return c;
                    }
                    self.env.retain(|(k, _)| k != a);
                    self.env.push((a.clone(), b));
                    return Check::new(Status::Given, format!("I use {} = {} in this step.", plain(a), plain(&raw[1])));
                }
            }
        }
        // "speed = 150 / 2.5 = 60": the word names the value
        const JOIN: &[&str] = &["so", "is", "are", "we", "get", "gives", "which", "this", "that", "to", "then", "thus", "hence", "therefore", "now", "and", "or", "it", "equals", "becomes", "simplify", "expand", "factor", "have", "obtain", "finally", "terms", "sides", "answer", "result"];
        if open && !self.items[self.now].fresh && pre.split_whitespace().last().is_some_and(|w| w.chars().count() > 1 && !JOIN.contains(&w)) {
            self.named = true;
            if raw.len() == 1 {
                return match self.side(&raw[0]) {
                    Ok((v, n)) => {
                        if !matches!(self.cur, Cur::Form(_)) {
                            self.start(&v, &n);
                        } else {
                            self.last = Some((v, n));
                        }
                        Check::new(Status::Given, "I take this as the value of the name in front of it.")
                    }
                    Err(m) => self.lost_track(m),
                };
            }
            // "Discriminant = k^2 - 36 = 0" sets up an equation
            if let ([a, b], false) = (&raw[..], raw[0].variables().is_empty()) {
                if let (Ok((u, _)), Ok((v, _)), true) = (self.side(a), self.side(b), b.variables().is_empty()) {
                    if !u.variables().is_empty() && !self.quick_identity(&u, &v) {
                        self.reset();
                        return self.claim(Form::eq(&u, &v));
                    }
                }
            }
            if !matches!(self.cur, Cur::Form(_)) {
                self.cur = Cur::None;
            }
            self.anti = None;
            return self.links(raw, approx);
        }
        // "= 8x - 4 - 3x - 6 = 5" under an equation is the whole equation again
        if open && self.unread.is_none() {
            if let (Cur::Form(Form::Atom(l, Rel::Eq, r)), Ok((v, _))) = (self.cur.clone(), self.side(&raw[0])) {
                if l.variables().len() + r.variables().len() > 0 && !self.quick_identity(&r, &v) {
                    if raw.len() == 2 {
                        if let Ok((w, _)) = self.side(&raw[1]) {
                            return self.claim(Form::eq(&v, &w));
                        }
                    } else if raw.len() == 1 && self.quick_identity(&l, &v) {
                        return Check::new(Status::Follows, "This rewrites the left side, and its value is the same.");
                    }
                }
            }
        }
        if open {
            let Some((e, _)) = self.last.clone() else {
                if self.unread.is_none() && matches!(self.cur, Cur::None) {
                    // "Speed = distance ÷ time", then "= 120 ÷ 1.5"
                    if raw.len() > 1 {
                        return self.links(raw, approx);
                    }
                    if let Ok((v, n)) = self.side(&raw[0]) {
                        self.start(&v, &n);
                        return Check::new(Status::Given, "The starting point.");
                    }
                }
                return Check::new(Status::CannotTell, "This line begins with “=”, but I found nothing before it to continue.");
            };
            if let Some(u) = self.unread {
                let mut best = None;
                for r in &raw {
                    if let Ok((v, n)) = self.side(r) {
                        self.remember_forward(&n, &v);
                        best = Some((v, n));
                    }
                }
                if let Some((v, n)) = best {
                    if matches!(self.cur, Cur::Expr(_)) {
                        self.cur = Cur::Expr(v.clone());
                    }
                    self.last = Some((v, n));
                    self.unread = None;
                }
                return Check::new(Status::CannotTell, format!("This continues line {u}, which I couldn't read."));
            }
            // after an equation, "= 3" continues its right side
            let c = self.links_from(Some(e), raw, approx);
            return c;
        }
        // implicit differentiation: dy/dx when x and y are tied by an equation
        let dys: Vec<(Expr, Expr)> = {
            let mut v = vec![];
            for e in &raw {
                e.any(&mut |t| {
                    if let Some([y, x]) = t.args_of("Deriv") {
                        v.push((y.clone(), x.clone()));
                    }
                    false
                });
            }
            v
        };
        if let [(y, x0), ..] = &dys[..] {
            let known = y.as_sym().is_none_or(|n| self.defs.iter().any(|d| d.name == n.name()));
            if !known && self.implicit.is_none() {
                if let Cur::Form(Form::Atom(a, Rel::Eq, b)) = &self.cur {
                    let r = minus(a, b);
                    let x = if x0.is_sym("Main") { r.variables().into_iter().find(|v| v != y) } else { Some(x0.clone()) };
                    if let (Some(x), true) = (x, r.contains(y)) {
                        if let (Some(fx), Some(fy)) = (diff(&r, &x), diff(&r, y)) {
                            let p = Expr::sym(&format!("{y}'"));
                            let f = Form::eq(&Expr::call("Plus", vec![fx, times(&fy, &p)]), &Expr::from(0));
                            self.implicit = Some((y.clone(), p));
                            self.orig = Some(f.clone());
                            self.cur = Cur::Form(f);
                        }
                    }
                }
            }
            if let Some((v, p)) = self.implicit.clone() {
                if dys.iter().all(|(y, _)| *y == v) {
                    for e in &mut raw {
                        for (_, x) in &dys {
                            *e = e.subst_raw(&call("Deriv", &[&v, x]), &p);
                        }
                    }
                }
            }
        }
        // "∫ e^x sin x dx = I" names the integral
        if let ([a, b], true) = (&raw[..], raw.len() == 2 && !open) {
            if let (Some(n), true) = (b.as_sym(), a.head_name() == Some("Integ") && !b.variables().is_empty() && !a.contains(b) && !b.is_sym("C")) {
                let name = n.name().to_string();
                if let (Ok((v, n)), false) = (self.side(&raw[0]), self.defs.iter().any(|d| d.name == name)) {
                    self.remember(&n, &v);
                    if n.anti.is_some() {
                        self.defs.push(Def { name: name.clone(), param: None, body: v.clone() });
                    }
                    self.start(&v, &n);
                    return Check::new(Status::Given, format!("I take {name} as a name for this integral."));
                }
            }
        }
        // equation or identity?
        let special = raw[0].any(&mut |t| matches!(t.head_name(), Some("Deriv" | "Integ" | "Brack" | "At"))) || raw[0].any(&mut |t| t.head_name().is_some_and(|h| self.defs.iter().any(|d| d.param.is_some() && d.name == h)));
        let lead = match self.side(&raw[0]) {
            Ok(v) => v,
            Err(_) if self.slope_rule(&raw).is_some() => return self.slope_rule(&raw).unwrap(),
            Err(_) if raw.len() > 2 && matches!(self.cur, Cur::None) && raw[0].head_name() == Some("Deriv") => {
                // f'(x) = 3x^2 - 12 = 0 with f unknown
                raw.remove(0);
                return self.chain(false, raw, approx, pre, reject, checking);
            }
            Err(m) => {
                // "f'(x) = ..." before f is known by name: use the expression at hand
                if let (Cur::Expr(e), true) = (&self.cur, special) {
                    let e = e.clone();
                    let mut trial = self.defs.clone();
                    for (n, p) in [("y", None), ("f", main_var(&e))] {
                        if !trial.iter().any(|d| d.name == n) {
                            trial.push(Def { name: n.into(), param: p.clone(), body: e.clone() });
                        }
                    }
                    let old = std::mem::replace(&mut self.defs, trial);
                    match self.side(&raw[0]) {
                        Ok(v) => v,
                        Err(m) => {
                            self.defs = old;
                            return self.lost_track(m);
                        }
                    }
                } else {
                    return self.lost_track(m);
                }
            }
        };
        if opaque(&lead.0).is_some() && !special {
            return self.lost_track("I don't know which function this is, so I can't check it".into());
        }
        if special {
            // f'(x) = 0 asks a new question
            let rhs0 = self.side(&raw[1]).ok().map(|r| r.0);
            let zero = rhs0.as_ref().is_some_and(|r| r.variables().is_empty() && rational(r).is_some_and(|r| r.is_zero()));
            let constant = rhs0.as_ref().is_some_and(|r| r.variables().is_empty());
            // h(t) = 15 asks when the function takes this value
            let value = matches!(raw[0].args(), [t] if t.as_sym().is_some()) && raw[0].head_name().is_some_and(|h| self.defs.iter().any(|d| d.param.is_some() && d.name == h));
            if raw.len() == 2 && !lead.0.variables().is_empty() && lead.1.blow.is_none() && lead.1.endless.is_none() && lead.1.area.is_none() && lead.1.anti.is_none() && self.env.is_empty() && (zero || constant && (value || word(pre, &["set", "solve", "when", "want", "need", "where"]))) && !prove_equal(&lead.0, rhs0.as_ref().unwrap()) {
                self.solving = true;
                self.orig = None;
                self.parent = None;
                self.cur = Cur::None;
                return self.claim(Form::eq(&lead.0, rhs0.as_ref().unwrap()));
            }
            return self.links(raw, approx);
        }
        let second = match self.side(&raw[1]) {
            Ok(v) => v,
            Err(m) => return self.lost_track(m),
        };
        let vars = Form::eq(&lead.0, &second.0).vars();
        if vars.is_empty() {
            // a number claim such as 2(3) + 1 = 7, or the end of an equation such as 0 = 5
            if raw.len() == 2 && !checking && !reject {
                if let Cur::Form(p) = &self.cur {
                    let f = Form::eq(&lead.0, &second.0);
                    if f == *p {
                        return Check::new(Status::Follows, "This repeats the line before.");
                    }
                    if f.truth() == Some(false) && !p.vars().is_empty() {
                        let p1 = p.vars();
                        if p1.len() == 1 && p.atoms().iter().any(|(a, _, b)| never(a, b)) {
                            return self.claim(f);
                        }
                        if !self.systems.is_empty() || p1.len() > 1 {
                            return Check::new(Status::CannotTell, "This says two different numbers are equal. I can't settle whether the lines above force that.");
                        }
                    }
                    if f.truth() == Some(true) && p.vars().len() == 1 && compare(p, &f, &p.vars()[0]).same() {
                        return self.claim(f);
                    }
                }
            }
            let (keep, last) = (self.cur.clone(), self.last.clone());
            let wrong = self.discriminant(&lead.0);
            let mut c = self.links(raw, approx);
            if let (Some(k), false) = (wrong, c.status == Status::Breaks) {
                c = k;
            }
            if !matches!(keep, Cur::None) {
                (self.cur, self.last) = (keep, last);
            }
            if c.status == Status::Breaks && (reject || checking && self.rejected_later()) {
                let w = c.witness.clone();
                c = Check::new(Status::Follows, if checking { "This test fails, so the value being tested is not a solution." } else { "Right, this statement is false." });
                c.witness = w;
            }
            return c;
        }
        let first = self.quick_identity(&lead.0, &second.0);
        let chained = raw.len() > 2 && !second.0.variables().is_empty() && matches!(self.side(&raw[2]), Ok((t, _)) if self.quick_identity(&second.0, &t));
        let mode = self.equation_mode(&lead.0, &second.0, first, chained, pre);
        if !mode || first {
            // identities
            if first && self.solving && raw.len() == 3 && matches!(self.cur, Cur::Form(_) | Cur::None) {
                // 2(x+3) = 2x + 6 = 10
                if let Ok((t, _)) = self.side(&raw[2]) {
                    if !self.quick_identity(&second.0, &t) {
                        return self.claim(Form::eq(&second.0, &t));
                    }
                }
            }
            return self.links(raw, approx);
        }
        self.solving = true;
        // approximations of solutions: x ≈ 1.41
        if let Some(c) = self.second_meaning(&raw[0], &lead.0, &second.0) {
            return c;
        }
        let mut c = self.claim(Form::eq(&lead.0, &second.0));
        c = self.in_letters(Form::eq(&raw[0], &raw[1]), c);
        if c.status == Status::Given && raw.len() == 2 {
            if let Some(k) = self.lone_rule(&lead.0, &second.0) {
                c = k;
            }
        }
        self.last = Some(second.clone());
        if raw.len() > 2 {
            let keep = self.cur.clone();
            let t = self.links_from(Some(second.0), raw[2..].to_vec(), approx);
            self.cur = keep;
            if t.status == Status::Follows && c.status == Status::Given {
                c.why = "I read the first “=” as an equation to solve. What follows it has the same value.".into();
                // A = πr² = 9π gives a letter its value: what is claimed is the rest
                if raw[0].as_sym().is_some() || raw[0].args_of("Power").is_some_and(|p| p[0].as_sym().is_some()) {
                    c = Check::new(Status::Follows, format!("What stands after {} = is worked out correctly.", plain(&raw[0])));
                }
            } else if t.status.rank() > c.status.rank() || c.status == Status::Given {
                c = t;
            }
        }
        c
    }
    /// f^(-1)(x) = E is tested by putting E into f, and f into E.
    fn inverse(&mut self, name: &str, x: &Expr, e: &Expr) -> Check {
        let f = &name[5..];
        let Some(d) = self.defs.iter().rev().find(|d| d.name == f && d.param.is_some()).cloned() else {
            return self.lost_track(format!("I don't know the formula of {f}, so I can't check its inverse"));
        };
        if x.as_sym().is_none() {
            return self.lost_track("I can only check the inverse as a formula in one letter".into());
        }
        let g = match self.side(e) {
            Ok((g, _)) => g,
            Err(m) => return self.lost_track(m),
        };
        let p = d.param.unwrap();
        let mut c = self.equal(&d.body.subst_raw(&p, &g), x, false);
        match c.status {
            Status::Follows => {
                let back = self.equal(&g.subst_raw(x, &d.body), &p, false);
                if back.status == Status::Conditional {
                    c = back;
                    c.why = format!("Putting this into {f} gives back {x}. The other way round: {}", c.why);
                } else if back.status == Status::Follows {
                    c.why = format!("Putting this into {f} gives back {x}, and the other way round.");
                } else {
                    c = Check::new(Status::CannotTell, format!("Putting this into {f} gives back {x}, but I can't settle the other direction, so {f} may need a smaller domain."));
                }
            }
            Status::Breaks => {
                if let Some(w) = &c.witness {
                    c.why = format!("Putting this into {f} should give back {x}. At {} it gives {}.", w.at.iter().map(|(k, v)| format!("{k} = {v}")).collect::<Vec<_>>().join(", "), w.left.clone().unwrap_or_default());
                }
            }
            _ => {}
        }
        self.defs.push(Def { name: name.into(), param: Some(x.clone()), body: g });
        c
    }
    /// "The discriminant is 16 + 12" beside x^2 + 4x + 3 = 0.
    fn discriminant(&self, v: &Expr) -> Option<Check> {
        if !self.lines[self.items[self.now].line].plain.contains("discriminant") || self.broken {
            return None;
        }
        let mut seen = None;
        let known = [match &self.cur { Cur::Form(f) => Some(f.clone()), Cur::Expr(e) => Some(Form::eq(e, &Expr::from(0))), Cur::None => None }, self.orig.clone()];
        for f in known.into_iter().flatten() {
            let (Form::Atom(a, Rel::Eq, b), [x]) = (&f, &f.vars()[..]) else { continue };
            let r = minus(a, b);
            let at = |n: i64| rational(&r.subst_raw(x, &Expr::from(n)));
            let (Some(c), Some(p), Some(q)) = (at(0), at(1), at(-1)) else { continue };
            let half = Rat::frac(1, 2);
            let (a, b) = (&(&p + &q) * &half - c.clone(), &(&p - &q) * &half);
            let e = |r: &Rat| Expr::rat(r.clone());
            if a.is_zero() || !prove_equal(&r, &Expr::call("Plus", vec![times(&e(&a), &pow(x, Rat::from(2))), times(&e(&b), x), e(&c)])) {
                continue;
            }
            let d = &b * &b - &(&Rat::from(4) * &a) * &c;
            // D/4 is used with an even middle term
            if [d.clone(), &d * &Rat::frac(1, 4)].iter().any(|d| sign(&minus(v, &e(d))) != Some(1) && sign(&minus(v, &e(d))) != Some(-1)) {
                return None;
            }
            seen.get_or_insert((a, b, c));
        }
        let (a, b, c) = seen?;
        let mut k = Check::new(Status::Breaks, format!("With a = {a}, b = {b} and c = {c}, b² − 4ac is not {}.", show(v)));
        k.witness = Some(Witness { at: vec![("a".into(), a.to_string()), ("b".into(), b.to_string()), ("c".into(), c.to_string())], ..Default::default() });
        Some(k)
    }
    /// dy/dx = g(x) with y unknown: the solution written later is differentiated.
    fn slope_rule(&mut self, raw: &[Expr]) -> Option<Check> {
        let [d, g] = raw else { return None };
        let [y, x] = d.args_of("Deriv")? else { return None };
        if y.as_sym().is_none() || g.contains(y) || opaque(g).is_some() || has_integral(g) || !matches!(self.cur, Cur::None) {
            return None;
        }
        let x = if x.is_sym("Main") { main_var(g)? } else { x.clone() };
        self.slope = Some((y.clone(), x, g.clone()));
        Some(Check::new(Status::Given, format!("I take this as what is known about {}.", plain(y))))
    }
    fn solves_slope(&mut self, name: &str, body: &Expr) -> Option<Check> {
        let (y, x, g) = self.slope.clone()?;
        if !y.is_sym(name) || !body.contains(&x) || has_integral(body) {
            return None;
        }
        let d = arith::canon(&diff(body, &x)?);
        let mut c = self.equal(&d, &g, false);
        c.why = match c.status {
            Status::Follows => format!("Differentiating this gives back {}.", pretty(&g)),
            Status::Breaks => format!("Differentiating this gives {}, but it should give {}.", pretty(&d), pretty(&g)),
            _ => return None,
        };
        self.slope = None;
        Some(c)
    }
    fn lost_track(&mut self, m: String) -> Check {
        self.unread = Some(self.lines[self.items[self.now].line].number);
        Check::new(Status::CannotTell, m)
    }
    fn quick_identity(&self, a: &Expr, b: &Expr) -> bool {
        a == b || prove_equal(a, b)
    }
    /// Is "a = b" an equation to work with, or a claim that a and b are the same?
    fn equation_mode(&mut self, a: &Expr, b: &Expr, identity: bool, chained: bool, pre: &str) -> bool {
        if self.solving {
            return true;
        }
        if matches!(self.cur, Cur::Form(_)) {
            return true;
        }
        if has(pre, &["simplify", "expand", "factor", "prove", "show that", "verify", "identity", "evaluate"]) || word(pre, &["show", "simplify"]) {
            if word(pre, &["prove", "show", "verify"]) {
                self.identity_of = Some((a.clone(), b.clone()));
            }
            return false;
        }
        if word(pre, &["solve", "equation", "root", "roots", "zero"]) || self.mentions(&["solve", "solution", "roots", "solutions", "no real", "solving", "both sides"]) {
            return true;
        }
        if identity {
            return false;
        }
        let vars = Form::eq(a, b).vars();
        // a later line of the form "x = number" means that this is an equation
        let later = self.items.iter().skip(self.now).any(|i| {
            i.read.stmts.iter().any(|s| match s {
                Stmt::Claim(f) => vars.iter().any(|x| f.atoms().iter().any(|t| t.0 == x || t.2 == x)),
                Stmt::Chain { sides, open, .. } => !open && sides.len() >= 2 && vars.iter().any(|x| (sides[0] == *x && !sides[1].contains(x)) || (sides[1] == *x && !sides[0].contains(x))),
                _ => false,
            })
        });
        let slip = slips::identity(a, b).is_some();
        // the next formula: "= ..." continues an identity, a new left side means an equation
        let next = self.items.iter().skip(self.now + 1).take_while(|i| !self.lines[i.line].plain.starts_with('\u{5}')).find_map(|i| match &i.read.stmts[..] {
            [Stmt::Chain { open: true, .. }] => Some(false),
            [Stmt::Chain { open: false, sides, .. }] if sides.len() == 2 && sides[0] != *a => Some(true),
            [Stmt::Chain { open: false, sides, .. }] if sides.len() == 2 && matches!(self.cur, Cur::Expr(_)) => Some(false),
            [Stmt::Claim(_)] => Some(true),
            _ => None,
        });
        if let Cur::Expr(e) = &self.cur {
            if self.quick_identity(e, a) {
                let constant = b.variables().is_empty() && !a.variables().is_empty();
                return !slip && (later || constant || next == Some(true));
            }
        }
        if later {
            return true;
        }
        // a = b = c with b and c the same everywhere claims that a is the same too
        if chained && next != Some(true) {
            return false;
        }
        // √(x^2) = x on its own is a rule someone wants checked
        if self.items.len() == 1 && equal_when(a, b).is_some() {
            return false;
        }
        if next == Some(false) {
            return false;
        }
        // PV = nRT is a formula: an identity has the same letters on both sides
        let formula = vars.iter().any(|v| a.contains(v) != b.contains(v));
        if slip || (vars.len() >= 2 && !formula && matches!(self.cur, Cur::None)) {
            return next == Some(true);
        }
        true
    }
    /// The next claims in this problem.
    fn rest(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().skip(self.now + 1).take_while(|i| !self.lines[i.line].plain.starts_with('\u{5}'))
    }
    /// y = x + 1/x, then y = x + 5/x: a second formula, or a wrong rewriting?
    fn second_meaning(&mut self, name: &Expr, old: &Expr, new: &Expr) -> Option<Check> {
        let n = name.as_sym()?.name().to_string();
        if new.variables().is_empty() || !self.defs.iter().any(|d| d.param.is_none() && d.name == n) || !matches!(self.cur, Cur::Expr(_)) {
            return None;
        }
        let Tested::Differ(p) = separate(old, new, &Form::All) else { return None };
        // two curves that are set equal later
        let mut notes = Notes::default();
        let meet = self.rest().any(|i| i.read.stmts.iter().any(|s| matches!(s, Stmt::Chain { open: false, sides, .. } if sides.len() == 2 && [(0, 1), (1, 0)].iter().any(|(j, k)| {
            matches!((resolve(&sides[*j], &[], &mut notes), resolve(&sides[*k], &[], &mut notes)), (Ok(a), Ok(b)) if self.quick_identity(&a, old) && self.quick_identity(&b, new))
        }))));
        if meet {
            return None;
        }
        self.defs.retain(|d| d.name != n);
        self.defs.push(Def { name: n.clone(), param: None, body: new.clone() });
        self.cur = Cur::Expr(new.clone());
        self.last = Some((new.clone(), Notes::default()));
        Some(Check::new(Status::CannotTell, format!("This isn't the {n} from before: at {} that was {}, and this is {}. If you rewrote it, check the step. If it is a new formula, all is well.", point_text(&p.at), show(&p.left), show(&p.right))))
    }
    /// An equation with nothing after it: is it meant as a rule? Then a counterexample matters.
    fn lone_rule(&self, a: &Expr, b: &Expr) -> Option<Check> {
        let (u, v) = (a.variables(), b.variables());
        let same = !u.is_empty() && u.iter().all(|x| v.contains(x)) && v.iter().all(|x| u.contains(x));
        // "for x ≥ 5" on the same line is not a further step
        let line = self.items[self.now].line;
        let side = |i: &Item| i.line == line && i.read.stmts.iter().all(|s| matches!(s, Stmt::Claim(f) if f.atoms().iter().all(|a| a.1 != Rel::Eq)));
        if !same || self.rest().any(|i| crate::text::has_rel(&i.read.text) && !side(i)) || self.mentions(&["solve", "solution", "root", "find", "equation"]) {
            return None;
        }
        let Tested::Differ(p) = separate(a, b, &self.given) else { return None };
        let mut c = Check::new(
            Status::Conditional,
            format!("As a rule for every value this is not true: at {} the left is {}, the right is {}. As an equation to solve it is fine; add your next step.", point_text(&p.at), show(&p.left), show(&p.right)),
        );
        c.when = vec!["it is meant as an equation to solve".into()];
        c.witness = Some(witness(&p.at, Some(&p.left), Some(&p.right)));
        Some(c)
    }
    /// "(x² - 1)/(x - 1) = x + 1 for all x" fails where only one side is defined.
    fn holes(&self, a: &Expr, b: &Expr) -> Option<Check> {
        let x = Form::eq(a, b).vars();
        let [x] = &x[..] else { return None };
        if !has(&self.lines[self.items[self.now].line].plain, &["for all", "for every", "for any", "for each"]) {
            return None;
        }
        let mut pts = vec![];
        singular(a, x, &mut pts)?;
        singular(b, x, &mut pts)?;
        let p = pts.iter().find(|p| {
            let at = |e: &Expr| defined(&e.subst_raw(x, p));
            (at(a) == Some(true)) != (at(b) == Some(true)) && at(a).is_some() && at(b).is_some() && holds(&self.given, x, p) == Some(true)
        })?;
        let mut c = Check::new(Status::Conditional, format!("Both sides are equal wherever both are defined, but at {x} = {} only one of them is.", show_point(p)));
        c.when = vec![format!("{x} ≠ {}", show_point(p))];
        Some(c)
    }
    /// A formula without "=".
    fn bare(&mut self, e: &Expr) -> Check {
        let (v, mut n) = match self.side(e) {
            Ok(v) => v,
            Err(m) => return self.lost_track(m),
        };
        let l = self.lines[self.items[self.now].line].plain.clone();
        if n.deriv.is_some() && e.args_of("Deriv").is_some() && !matches!(self.cur, Cur::Form(_)) {
            self.start(&v, &n);
            return Check::new(Status::Given, "This is what has to be found.");
        }
        // "2. 7y - y" after a finished chain is the next exercise
        let it = &self.items[self.now];
        let numbered = {
            let t = self.lines[it.line].source.trim_start_matches(['(', '*', ' ']);
            let d = t.chars().take_while(|c| c.is_ascii_digit()).count();
            (1..=2).contains(&d) && t[d..].starts_with(['.', ')'])
        };
        let chained = self.now > 0 && matches!(self.items[self.now - 1].read.stmts[..], [Stmt::Chain { open: true, .. }]);
        if let Cur::Expr(q) = &self.cur {
            let (u, w) = (q.variables(), v.variables());
            let apart = !u.is_empty() && !w.is_empty() && w.iter().all(|t| !u.contains(t));
            if (apart || numbered && chained) && it.pre.is_empty() && self.defs.is_empty() && self.env.is_empty() && !self.quick_identity(q, &v) {
                self.reset();
            }
        }
        match self.cur.clone() {
            Cur::Expr(p) => {
                if self.task(&v, &mut n, &l) {
                    return Check::new(Status::Given, "The starting point.");
                }
                let from = self.last.clone().map_or(p, |t| t.0);
                let (last, broken) = (self.last.clone(), self.broken);
                let c = self.links_from(Some(from), vec![e.clone()], false);
                if c.status == Status::Breaks && word(&l, &["divide", "dividing", "multiply", "multiplying", "times", "add", "adding", "subtract", "subtracting", "square", "squaring", "both", "invert", "reciprocal"]) {
                    (self.last, self.broken) = (last, broken);
                    self.start(&v, &n);
                    return Check::new(Status::Given, "This step changes the value on purpose, so I take the result as a new starting point.");
                }
                c
            }
            Cur::Form(_) => {
                if n.anti.is_some() || n.area.is_some() {
                    self.last = Some((v.clone(), n.clone()));
                    self.anti = n.anti.clone();
                    self.cur = Cur::Expr(v);
                    return Check::new(Status::Given, "A new starting point.");
                }
                Check::new(Status::Prose, "A formula without a claim.")
            }
            Cur::None => {
                self.task(&v, &mut n, &l);
                Check::new(Status::Given, "The starting point.")
            }
        }
    }
    /// "Differentiate x^2 sin x" sets the target the next lines are compared with.
    fn task(&mut self, v: &Expr, n: &mut Notes, l: &str) -> bool {
        let new = matches!(self.cur, Cur::None);
        let x = main_var(v).unwrap_or(Expr::sym("x"));
        if has(l, &["differentiate", "find the derivative", "derivative of"]) && n.deriv.is_none() {
            if let Some(d) = diff(v, &x) {
                for (name, p) in [("y", None), ("f", Some(x.clone()))] {
                    self.defs.push(Def { name: name.into(), param: p, body: v.clone() });
                }
                self.goal = Some(Goal::Diff(v.clone(), x));
                self.cur = Cur::Expr(d.clone());
                self.last = Some((d, Notes::default()));
                return true;
            }
        }
        if has(l, &["integrate", "antiderivative", "find the integral"]) && n.anti.is_none() && n.area.is_none() {
            let i = call("Integrate", &[v, &x]);
            self.goal = Some(Goal::Anti);
            self.anti = Some(x.clone());
            n.anti = Some(x);
            self.cur = Cur::Expr(i.clone());
            self.last = Some((i, n.clone()));
            return true;
        }
        if new {
            self.start(v, n);
        }
        new
    }
    fn start(&mut self, v: &Expr, n: &Notes) {
        self.cur = Cur::Expr(v.clone());
        self.last = Some((v.clone(), n.clone()));
        self.remember(n, v);
    }
    fn remember(&mut self, n: &Notes, v: &Expr) {
        if let Some(x) = &n.anti {
            self.anti = Some(x.clone());
            if v.head_name() == Some("Integrate") {
                self.goal = Some(Goal::Anti);
            }
        } else if let Some((f, x)) = &n.deriv {
            self.goal = Some(Goal::Diff(f.clone(), x.clone()));
            self.anti = None;
        } else if n.area.is_some() {
            self.anti = None;
            self.goal = None;
        }
    }
    fn links(&mut self, raw: Vec<Expr>, approx: bool) -> Check {
        self.links_from(None, raw, approx)
    }
    /// Judge a = b = c link by link; the first problem decides.
    fn links_from(&mut self, start: Option<Expr>, mut raw: Vec<Expr>, approx: bool) -> Check {
        // h'(t) = -10t + 20 = 0: the last "=" sets up an equation
        if raw.len() + start.is_some() as usize >= 3 && raw.len() >= 2 && raw.last().is_some_and(|z| z.is_int(0)) && self.env.is_empty() {
            if let Ok((v, n)) = self.side(&raw[raw.len() - 2]) {
                if !v.variables().is_empty() && n.anti.is_none() && n.area.is_none() && self.anti.is_none() && !self.quick_identity(&v, &Expr::from(0)) {
                    raw.pop();
                    let new = !matches!(self.cur, Cur::Form(_)) || raw[0].any(&mut |t| matches!(t.head_name(), Some("Deriv" | "At")) || t.head_name().is_some_and(|h| self.defs.iter().any(|d| d.param.is_some() && d.name == h)));
                    let mut c = self.links_from(start, raw, approx);
                    if c.status == Status::Breaks {
                        return c;
                    }
                    if new {
                        self.orig = None;
                        self.parent = None;
                        self.cur = Cur::None;
                    }
                    let e = self.claim(Form::eq(&v, &Expr::from(0)));
                    if e.status.rank() > c.status.rank() {
                        c = e;
                    }
                    return c;
                }
            }
        }
        let mut sides: Vec<(Expr, Notes, Option<Expr>)> = vec![];
        if let Some(s) = start {
            let n = self.last.as_ref().filter(|l| l.0 == s).map(|l| l.1.clone()).unwrap_or_default();
            sides.push((s, n, None));
        }
        for r in &raw {
            match self.side(r) {
                Ok((v, n)) => sides.push((v, n, Some(r.clone()))),
                Err(m) => {
                    if sides.len() < 2 {
                        return self.lost_track(m);
                    }
                    let mut c = self.judge_links(&sides, approx);
                    if c.status.rank() < Status::CannotTell.rank() {
                        c = Check::new(Status::CannotTell, m);
                    }
                    return c;
                }
            }
        }
        // n!/(n - 2)! = n(n - 1) = 20: the last "=" sets up an equation
        if let ([.., y, z], true, true) = (&sides[..], sides.len() > 2 && !matches!(self.cur, Cur::Expr(_)), self.env.is_empty()) {
            let plain = |s: &(Expr, Notes, Option<Expr>)| s.1.anti.is_none() && s.1.deriv.is_none() && s.1.area.is_none() && s.1.brack.is_none();
            if z.0.variables().is_empty() && y.0.variables().len() == 1 && sides.iter().all(plain) && !self.quick_identity(&y.0, &z.0) && compare(&Form::eq(&y.0, &z.0), &Form::None, &y.0.variables()[0]).lost.len() > 0 {
                let f = Form::eq(&y.0, &z.0);
                let c = self.judge_links(&sides[..sides.len() - 1], approx);
                if c.status != Status::Breaks {
                    self.solving = true;
                    self.parent = None;
                    self.orig = Some(Form::eq(&sides[0].0, &z.0));
                    self.cur = Cur::Form(f);
                }
                return c;
            }
        }
        self.judge_links(&sides, approx)
    }
    fn judge_links(&mut self, sides: &[(Expr, Notes, Option<Expr>)], approx: bool) -> Check {
        // a chain whose left side is new makes a claim of its own
        let connected = match (&self.cur, sides[0].2.is_some()) {
            (_, false) => true,
            (Cur::Expr(e), true) => sides[0].1.deriv.is_some() || sides[0].1.anti.is_some() || self.quick_identity(e, &sides[0].0),
            _ => true,
        };
        if sides[0].1.anti.is_some() || sides[0].1.deriv.is_some() || sides[0].1.area.is_some() {
            let (n, v) = (sides[0].1.clone(), sides[0].0.clone());
            self.remember(&n, &v);
        }
        let mut best: Option<Check> = None;
        for w in sides.windows(2) {
            self.remember_forward(&w[1].1, &w[1].0);
            let mut c = self.identity(&w[0].0, &w[0].1, &w[1].0, &w[1].1, approx);
            // E = m v^2/2 = (1/2)(2)(3)^2: values were put in
            let named = self.named || w[0].0.variables().len() > 1;
            if c.status == Status::Breaks && named && self.env.is_empty() && !w[0].0.variables().is_empty() && w[1].0.variables().is_empty() && w[0].1.anti.is_none() {
                c = Check::new(Status::CannotTell, "It looks as if values were put in for the letters. Write them down first, for example “when m = 2 and v = 3”, and I can check this.");
            }
            let stop = c.status == Status::Breaks;
            if best.as_ref().is_none_or(|b| c.status.rank() > b.status.rank() || (c.status == b.status && b.when.is_empty() && !c.when.is_empty()) || (c.status == b.status && c.caution.is_some())) {
                best = Some(c);
            }
            if stop {
                break;
            }
        }
        let l = sides.last().unwrap();
        self.last = Some((l.0.clone(), l.1.clone()));
        if connected && !matches!(self.cur, Cur::Form(_)) {
            self.cur = Cur::Expr(l.0.clone());
        }
        best.unwrap_or_else(|| Check::new(Status::Given, "The starting point."))
    }
    fn remember_forward(&mut self, n: &Notes, v: &Expr) {
        if n.anti.is_some() {
            self.remember(n, v);
        }
    }

    // ---------- a = b for all values ----------
    fn identity(&mut self, a: &Expr, na: &Notes, b: &Expr, nb: &Notes, approx: bool) -> Check {
        // integrals across a pole
        if let Some((f, c)) = na.blow.as_ref().or(nb.blow.as_ref()) {
            if na.blow.is_some() && nb.blow.is_some() {
                return Check::new(Status::CannotTell, format!("The function shoots off to infinity at {}, inside the range, so neither integral has a value.", plain(c)));
            }
            let mut k = Check::new(Status::Breaks, format!("{} has no value at {} and grows without bound there. That point is in the range, so this integral has no finite value.", pretty(f), plain(c)));
            let x = main_var(f).unwrap_or(Expr::sym("x"));
            k.witness = Some(witness(&[(x, c.clone())], None, None));
            k.slip = Some(slips::POLE);
            return k;
        }
        if let Some(f) = na.endless.as_ref().or(nb.endless.as_ref()) {
            let other = if na.endless.is_some() { b } else { a };
            if na.endless.is_some() && nb.endless.is_some() || other.contains(&Expr::sym("Infinity")) {
                return Check::new(Status::CannotTell, "This integral grows without bound, so it has no value to compare.");
            }
            let mut k = Check::new(Status::Breaks, format!("The area under {} grows without bound as the range goes on, so this integral has no finite value.", pretty(f)));
            k.witness = Some(Witness { at: vec![(plain(&main_var(f).unwrap_or(Expr::sym("x"))), "∞".into())], ..Default::default() });
            return k;
        }
        // [F] must come from an antiderivative of the integrand
        if let (Some((f, x)), Some((g, y))) = (&na.area, &nb.brack) {
            if x == y && na.whole && nb.whole && !prove_derivative(g, x, f) {
                if let Some(d) = diff(g, x) {
                    if let Tested::Differ(p) = separate(&d, f, &Form::All) {
                        let mut k = Check::new(
                            Status::Breaks,
                            format!("The derivative of your antiderivative should give back the function. At {} it is {}, but the function is {}.", point_text(&p.at), show(&p.left), show(&p.right)),
                        );
                        k.witness = Some(witness(&p.at, Some(&p.left), Some(&p.right)));
                        k.slip = slips::integral(f, x, g);
                        return k;
                    }
                }
            }
        }
        // indefinite integrals are compared through their derivatives
        let anti = na.anti.clone().or(nb.anti.clone()).or_else(|| if has_integral(a) || has_integral(b) { self.anti.clone() } else { None }).or_else(|| self.anti.clone());
        if let Some(x) = anti {
            let (Some(da), Some(db)) = (diff(a, &x), diff(b, &x)) else {
                return Check::new(Status::CannotTell, "I can't differentiate this to check it.");
            };
            let mut c = self.equal(&da, &db, false);
            let done = !has_integral(b) && has_integral(a);
            match c.status {
                Status::Follows => {
                    c.why = if done { "Differentiating your answer gives back the function, so this antiderivative is right.".into() } else { "Both sides have the same derivative, so they agree up to a constant.".into() };
                    if !has_integral(b) && !b.any(&mut |t| ["C", "K", "c", "k"].iter().any(|n| t.is_sym(n) && !x.is_sym(n))) {
                        c.caution = Some("An indefinite integral stands for a whole family of functions. Add “+ C”.".into());
                    }
                }
                Status::Breaks => {
                    let p = c.witness.clone().unwrap_or_default();
                    let at = p.at.iter().map(|(k, v)| format!("{k} = {v}")).collect::<Vec<_>>().join(", ");
                    c.why = format!(
                        "The derivative of this should be the same as before. At {at} it should be {}, but yours gives {}.",
                        p.left.clone().unwrap_or_default(),
                        p.right.clone().unwrap_or_default()
                    );
                    c.slip = match (&a.args_of("Integrate"), has_integral(b)) {
                        (Some([f, y]), false) => slips::integral(f, y, b),
                        (Some([f, y]), true) => split_slip(f, y, b).or_else(|| slips::identity(&da, &db)),
                        _ if !has_integral(a) && !has_integral(b) => slips::identity(a, b),
                        _ => None,
                    };
                }
                _ => {}
            }
            return c;
        }
        let mut env = na.env.clone();
        for (k, v) in &nb.env {
            // both sides number their integrals from zero
            env.push((k.clone(), v.clone()));
        }
        if !env.is_empty() {
            if !na.env.is_empty() && !nb.env.is_empty() {
                return Check::new(Status::CannotTell, "Both sides contain integrals I only know approximately.");
            }
            return match numeric::ball(&minus(a, b), &env, 80).map(|d| (d.sign(), d)) {
                Some((Some(s), _)) if s != 0 => {
                    let v = |e: &Expr| numeric::ball(e, &env, 80).map_or("?".into(), |b| format!("about {}", decimal(b.to_f64())));
                    let mut c = Check::new(Status::Breaks, format!("The two sides differ: the left is {}, the right is {}.", v(a), v(b)));
                    c.witness = Some(Witness { left: Some(v(a)), right: Some(v(b)), ..Default::default() });
                    c
                }
                Some((None, _)) => Check::new(Status::Checked, "Numerical integration with an error bound gives the same value to about six digits; I found no exact proof."),
                _ => Check::new(Status::CannotTell, "I can't put a number to one of the sides."),
            };
        }
        let mut c = self.equal(a, b, approx);
        if na.weak || nb.weak {
            match c.status {
                Status::Follows => {
                    c.status = Status::Checked;
                    c.why = "This is the value I get as well, but the integral is improper and I can't prove its value yet.".into();
                }
                Status::Breaks => {
                    c = Check::new(Status::CannotTell, "I get a different value for this improper integral, but I can't prove mine yet. Please check this line again.");
                }
                _ => {}
            }
        }
        if let (Status::Follows, Some((f, x))) = (c.status, &na.area) {
            if nb.brack.is_none() && f.contains(x) && nb.area.is_none() {
                c.why = "The function has no break in the range, and its antiderivative gives the same value.".into();
            }
        }
        if let (Some((f, x)), None) = (&na.deriv, &nb.deriv) {
            if c.status == Status::Follows {
                c.why = "This is the derivative: differentiating with independent rules gives the same expression.".into();
            }
            if c.status == Status::Breaks {
                c.slip = slips::derivative(f, x, b);
                if let Some(w) = &c.witness {
                    let at = w.at.iter().map(|(k, v)| format!("{k} = {v}")).collect::<Vec<_>>().join(", ");
                    let (l, r) = (w.left.clone().unwrap_or_default(), w.right.clone().unwrap_or_default());
                    c.why = if at.is_empty() { format!("The derivative there is {l}, but this line says {r}.") } else { format!("At {at} the slope is {l}, but this line gives {r}.") };
                }
            }
        } else if c.status == Status::Breaks && c.slip.is_none() {
            c.slip = match &self.goal {
                Some(Goal::Diff(f, x)) if diff(f, x).as_ref() == Some(a) => slips::derivative(f, x, b),
                _ => None,
            }
            .or_else(|| slips::identity(a, b));
        }
        if c.status == Status::Follows && !has_integral(a) {
            if let Some(w) = self.domain_note(a, b) {
                c.when = w;
            }
        }
        c
    }
    /// Conditions one side needs and the other doesn't.
    fn domain_note(&self, a: &Expr, b: &Expr) -> Option<Vec<String>> {
        if a.variables().len() > 2 || a.variables().is_empty() || a.leaves() > 60 || b.leaves() > 60 || a.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot"))) {
            return None;
        }
        let c = |e: &Expr| conditions::conditions(&[&arith::canon(e)]);
        let (p, q) = (c(a), c(b));
        let v: Vec<String> = p.iter().filter(|t| !q.contains(t)).chain(q.iter().filter(|t| !p.contains(t))).map(plain).collect();
        if v.is_empty() { None } else { Some(v) }
    }
    /// The core test for a = b, under the stated conditions.
    fn equal(&mut self, a0: &Expr, b0: &Expr, approx: bool) -> Check {
        let (a, b) = (subst(a0, &self.env), subst(b0, &self.env));
        let (a, b) = (&a, &b);
        if has_imaginary(a) || has_imaginary(b) {
            return complex_equal(a, b);
        }
        if opaque(a).is_some() || opaque(b).is_some() {
            if a == b || prove_equal(a, b) {
                return Check::new(Status::Follows, "Both sides are the same expression, rearranged.");
            }
            return Check::new(Status::CannotTell, "This uses a function I haven't been told the formula of.");
        }
        let constant = a.variables().is_empty() && b.variables().is_empty();
        if a == b || prove_equal(a, b) {
            if constant && defined(a) == Some(false) {
                return Check::new(Status::CannotTell, format!("{} is not a real number.", plain(a)));
            }
            if (a, b) != (a0, b0) && !prove_equal(a0, b0) {
                let at: Vec<(Expr, Expr)> = self.env.iter().filter(|(k, _)| a0.contains(k) || b0.contains(k)).cloned().collect();
                return Check::new(Status::Follows, format!("With {} both sides are equal.", point_text(&at)));
            }
            if let Some(c) = self.holes(a, b) {
                return c;
            }
            return Check::new(Status::Follows, if constant { "Both sides are exactly the same number." } else { "Both sides are equal for every value where they are defined." });
        }
        let test = separate(a, b, &self.given);
        if let Tested::Differ(p) = &test {
            if let Some(c) = self.rounding(a, b, approx, p) {
                return c;
            }
        }
        // sqrt(x^2) = x and similar
        if !constant {
            if let Some(need) = equal_when(a, b) {
                let need = Form::and(need);
                let when: Vec<String> = need.atoms().iter().map(|(u, r, v)| self.short_condition(u, *r, v)).fold(vec![], |mut v, s| {
                    if !v.contains(&s) {
                        v.push(s);
                    }
                    v
                });
                return match &test {
                    Tested::Differ(p) => {
                        let mut c = Check::new(
                            Status::Conditional,
                            format!("This is true only when {}. At {} the left is {}, the right is {}.", when.join(" and "), point_text(&p.at), show(&p.left), show(&p.right)),
                        );
                        c.witness = Some(witness(&p.at, Some(&p.left), Some(&p.right)));
                        c.when = when;
                        c
                    }
                    Tested::Agree(_) => {
                        let mut c = Check::new(Status::Follows, "Both sides are equal wherever both are real numbers.");
                        c.when = when;
                        c
                    }
                };
            }
        }
        match test {
            Tested::Differ(p) => {
                let why = if p.at.is_empty() {
                    format!("The left is {}, the right is {}.", show(&p.left), show(&p.right))
                } else {
                    format!("At {} the left is {}, the right is {}.", point_text(&p.at), show(&p.left), show(&p.right))
                };
                let mut c = Check::new(Status::Breaks, why);
                c.witness = Some(witness(&p.at, Some(&p.left), Some(&p.right)));
                c
            }
            Tested::Agree(n) if n >= 5 || (constant && n == 1) => {
                Check::new(Status::Checked, if constant { "The two numbers agree to more than 60 digits, but I found no exact proof.".into() } else { format!("Both sides agree at all {n} points I tested, but I found no exact proof.") })
            }
            _ => Check::new(Status::CannotTell, "I found neither a proof nor a counterexample."),
        }
    }
    fn short_condition(&self, u: &Expr, r: Rel, v: &Expr) -> String {
        let h = match r {
            Rel::Ge => "GreaterEqual",
            Rel::Gt => "Greater",
            Rel::Le => "LessEqual",
            Rel::Lt => "Less",
            _ => return show_form(&Form::Atom(u.clone(), r, v.clone())),
        };
        let vs = u.variables();
        if let [x] = &vs[..] {
            if let Some(s) = solve::inequality(&Expr::call(h, vec![arith::canon(u), v.clone()]), x) {
                if s.args().len() == 2 {
                    return plain(&s);
                }
            }
        }
        format!("{} {} {}", pretty(u), r.text(), plain(v))
    }
    /// Could the decimals typed here have been rounded?
    fn rounding(&mut self, a: &Expr, b: &Expr, approx: bool, p: &Point) -> Option<Check> {
        let mut decs = self.items[self.now].read.decs.clone();
        // a decimal that the line before already had is exact
        if !self.rounded {
            decs.retain(|(v, _)| !a.any(&mut |t| (t.is_number() || t.leaves() <= 4) && rational(t).is_some_and(|r| r.abs() == *v)));
        } else {
            for it in &self.items[..self.now] {
                for d in &it.read.decs {
                    if !decs.contains(d) {
                        decs.push(d.clone());
                    }
                }
            }
        }
        if approx || self.rounded {
            if let Some(r) = b.as_rat().filter(|r| r.is_int()) {
                decs.push((r.abs(), Rat::one()));
            }
        }
        // 1024 ≈ 10^3: a rough size, not a rounded value
        if approx && a.variables().is_empty() && b.variables().is_empty() && b.as_rat().is_none_or(|r| r.is_int()) {
            let gap = numeric::ball(&call("Abs", &[&minus(&times(&Expr::from(20), b), &times(&Expr::from(20), a))]), &[], 80)?.to_f64();
            let size = numeric::ball(a, &[], 80)?.to_f64().abs();
            if gap <= size && gap > 0.0 && b.any(&mut |t| t.head_name() == Some("Power") || t.as_rat().is_some_and(|r| r.is_int() && r.to_string().ends_with('0'))) {
                return Some(Check::new(Status::CannotTell, "This is close, but only as a rough size. I can't say whether that is good enough here."));
            }
        }
        if decs.is_empty() {
            return None;
        }
        // one number written as a decimal: rounded to the nearest or cut off, nothing looser
        if let (Some(r), true, false) = (b.as_rat(), a.variables().is_empty(), self.rounded) {
            if let Some((_, u)) = decs.iter().find(|(v, _)| *v == r.abs()) {
                let t = if r.is_neg() { neg(a) } else { a.clone() };
                let lo = Expr::rat(r.abs() - u * &Rat::frac(1, 2));
                let hi = Expr::rat(r.abs() + u.clone());
                if sign(&minus(&t, &lo)).is_some_and(|s| s < 0) || sign(&minus(&hi, &t)).is_some_and(|s| s <= 0) {
                    return None;
                }
            }
        }
        let mut env: Vec<(Expr, Ball)> = vec![];
        let (x, y) = (if self.rounded { loosen(&subst(a, &p.at), &decs, &mut env, 80) } else { subst(a, &p.at) }, loosen(b, &decs, &mut env, 80));
        let d = numeric::ball(&minus(&x, &subst(&y, &p.at)), &env, 80);
        match d {
            Some(d) if d.sign().is_some_and(|s| s != 0) => None,
            Some(_) if a.variables().is_empty() && b.variables().is_empty() => {
                let bare = b.as_rat().is_some() && !self.rounded;
                self.rounded = true;
                let mut c = if bare { Check::new(Status::Follows, "This is the right value, rounded to the digits shown.") } else { Check::new(Status::Checked, "This agrees within the rounding of the numbers used.") };
                if !approx {
                    c.caution = Some("The number is rounded, so “≈” is more accurate than “=”. Keep the exact value for later steps.".into());
                }
                Some(c)
            }
            Some(_) => {
                self.rounded = true;
                Some(Check::new(Status::CannotTell, "The numbers here look rounded, and within rounding this line could be right. Exact fractions would let me check it."))
            }
            None => Some(Check::new(Status::CannotTell, "The numbers here look rounded, so I can't settle this line exactly.")),
        }
    }

    // ---------- du = 2x dx ----------
    fn differential(&mut self, a: &Expr, b: &Expr) -> Check {
        let ds: Vec<Expr> = a.variables().into_iter().chain(b.variables()).filter(|v| differential_letter(v).is_some()).collect();
        let (mut p, mut q) = (a.clone(), b.clone());
        let mut base: Option<Expr> = None;
        for d in &ds {
            let n = differential_letter(d).unwrap();
            if let Some(t) = self.defs.iter().rev().find(|t| t.name == n && t.param.is_none()) {
                let Some(x) = main_var(&t.body) else { return Check::new(Status::CannotTell, "This substitution has no variable.") };
                let Some(du) = diff(&t.body, &x) else { return Check::new(Status::CannotTell, "I can't differentiate this substitution.") };
                let dx = Expr::sym(&format!("D{x}{x}"));
                let r = times(&du, &dx);
                p = p.subst_raw(d, &r);
                q = q.subst_raw(d, &r);
                base = Some(x);
            }
        }
        let Some(x) = base else {
            // dv = e^x dx: v is worked out on a later line
            if let Some(n) = differential_letter(a) {
                let dx = ds.iter().find(|d| *d != a).cloned();
                if let Some(dx) = dx {
                    let g = arith::canon(&b.subst_raw(&dx, &Expr::from(1)));
                    self.defs.push(Def { name: format!("\u{1}d{n}"), param: None, body: g });
                    return Check::new(Status::Given, format!("I take this as the choice of {n}."));
                }
            }
            return Check::new(Status::CannotTell, "I don't know what this substitution refers to.");
        };
        let mut n = Notes::default();
        let (p, q) = match (resolve(&p, &self.defs, &mut n), resolve(&q, &self.defs, &mut n)) {
            (Ok(p), Ok(q)) => (p, q),
            _ => return Check::new(Status::CannotTell, "I can't follow this substitution."),
        };
        let one = |e: &Expr| e.subst_raw(&Expr::sym(&format!("D{x}{x}")), &Expr::from(1));
        let (p, q) = (one(&p), one(&q));
        let mut c = self.equal(&p, &q, false);
        match c.status {
            Status::Follows => c.why = "This is the derivative of the substitution.".into(),
            Status::Breaks => {
                if let Some(d) = self.defs.iter().rev().find(|t| t.param.is_none() && ds.iter().any(|d| differential_letter(d).as_deref() == Some(&t.name))) {
                    c.slip = slips::derivative(&d.body, &x, &q);
                }
                if let Some(w) = &c.witness {
                    c.why = format!("Differentiating the substitution gives something else: at {} = {} the factor should be {}, not {}.", plain(&x), w.at.first().map_or(String::new(), |t| t.1.clone()), w.left.clone().unwrap_or_default(), w.right.clone().unwrap_or_default());
                }
            }
            _ => {}
        }
        c
    }
    fn pending_differential(&mut self, name: &str) -> Option<Check> {
        let g = self.defs.iter().find(|d| d.name == format!("\u{1}d{name}"))?.body.clone();
        let body = self.defs.iter().rev().find(|d| d.name == name)?.body.clone();
        let x = main_var(&body).or_else(|| main_var(&g))?;
        let d = diff(&body, &x)?;
        let mut c = self.equal(&g, &d, false);
        match c.status {
            Status::Follows => c.why = format!("Differentiating {name} gives back d{name}."),
            Status::Breaks => c.slip = slips::integral(&g, &x, &body),
            _ => {}
        }
        Some(c)
    }

    // ---------- statements about an unknown ----------
    fn claim(&mut self, s: Form) -> Check {
        self.solving = true;
        self.last = match &s {
            Form::Atom(_, Rel::Eq, b) => Some((b.clone(), Notes::default())),
            _ => None,
        };
        // x = (-2 ± sqrt(-16))/2 names complex numbers
        let s = if s.atoms().iter().any(|(a, r, b)| *r == Rel::Eq && a.is_atom() && b.variables().is_empty() && defined(b) == Some(false)) {
            s.map(&mut |e| { let c = arith::canon(e); if e.variables().is_empty() && has_imaginary(&c) { c } else { e.clone() } })
        } else {
            s
        };
        if s.atoms().iter().any(|(a, _, b)| has_imaginary(a) || has_imaginary(b)) {
            return self.complex_claim(s);
        }
        let p = match &self.cur {
            Cur::Form(p) => p.clone(),
            _ => {
                // "tan x = 1, 0 < x < 90": an equation and the range it is asked for
                let s = match &s {
                    Form::And(v) if s.vars().len() == 1 => {
                        let (eq, rest): (Vec<Form>, Vec<Form>) = v.iter().cloned().partition(|f| f.atoms().iter().any(|a| a.1 == Rel::Eq));
                        if eq.len() == 1 && !rest.is_empty() && rest.iter().all(|f| f.solved(&s.vars()[0])) {
                            self.condition(Form::and(rest), "for");
                            eq.into_iter().next().unwrap()
                        } else {
                            s.clone()
                        }
                    }
                    // "y = 2x + 3 and y = x^2" are two curves, not two values
                    Form::Or(v) if v.iter().all(|f| matches!(f, Form::Atom(a, Rel::Eq, _) if a.is_atom())) && v.iter().any(|f| f.vars().len() > 1) => Form::And(v.clone()),
                    _ => s.clone(),
                };
                if let Form::And(v) = &s {
                    // x^2 = 49, x = 7: an equation and its answer
                    if let [x] = &s.vars()[..] {
                        let k = v.iter().position(|f| f.solved(x)).unwrap_or(0);
                        if k > 0 && s.atoms().iter().all(|a| a.1 == Rel::Eq) && v[k..].iter().all(|f| f.solved(x)) {
                            let (first, rest) = (Form::and(v[..k].to_vec()), Form::and(v[k..].to_vec()));
                            self.orig = Some(first.clone());
                            self.cur = Cur::Form(first);
                            return self.claim(rest);
                        }
                    }
                    // 2 = 3 - b, b = -1 can't both be meant
                    for f in v {
                        let Form::Atom(b, Rel::Eq, w) = f else { continue };
                        if b.as_sym().is_none() || !w.variables().is_empty() {
                            continue;
                        }
                        let env = [(b.clone(), w.clone())];
                        for g in v {
                            let Form::Atom(l, Rel::Eq, r) = g else { continue };
                            if g != f && g.vars() == [b.clone()] && g.at(&env).truth() == Some(false) {
                                let (l, r) = (subst(l, &env), subst(r, &env));
                                let c = self.equal(&l, &r, false);
                                if c.status == Status::Breaks {
                                    let mut k = Check::new(Status::Breaks, format!("These don't fit together: with {} = {}, {} would say {} = {}.", plain(b), show(w), show_form(g), show(&l), show(&r)));
                                    k.witness = Some(witness(&env, Some(&l), Some(&r)));
                                    return k;
                                }
                            }
                        }
                    }
                }
                // several equations in several unknowns form a system
                self.orig = Some(s.clone());
                self.cur = Cur::Form(s.clone());
                self.add_system(&s);
                return Check::new(Status::Given, "The starting point.");
            }
        };
        if p == s {
            return Check::new(Status::Follows, "This repeats the line before.");
        }
        // the inverse of y = (x + 1)/2 begins with x = (y + 1)/2
        if let ([x, y], true) = (&p.vars()[..], self.mentions(&["inverse", "swap", "interchange", "switch"])) {
            let hold = Expr::sym("\u{1}t");
            let swap = |e: &Expr| e.subst_raw(x, &hold).subst_raw(y, x).subst_raw(&hold, y);
            if let (Form::Atom(a, Rel::Eq, b), Form::Atom(c, Rel::Eq, d)) = (&p, &s) {
                if prove_equal(&swap(a), c) && prove_equal(&swap(b), d) {
                    self.orig = Some(s.clone());
                    self.parent = None;
                    self.cur = Cur::Form(s);
                    return Check::new(Status::Given, "The letters are swapped, as for an inverse function. I go on from here.");
                }
            }
        }
        // s = 5t², s = 80: the value goes into the formula
        if let (Form::Atom(n, Rel::Eq, e), Form::Atom(m, Rel::Eq, v), true) = (&p, &s, self.env.is_empty() && self.systems.is_empty()) {
            if n == m && n.as_sym().is_some() && e.variables().len() == 1 && !e.is_atom() && !e.contains(n) && v.variables().is_empty() && defined(v) == Some(true) {
                let f = Form::eq(e, v);
                self.parent = None;
                self.orig = Some(f.clone());
                self.cur = Cur::Form(f);
                return Check::new(Status::Given, format!("I put this into the formula: {} = {}.", plain(e), show(v)));
            }
        }
        if let Some(c) = self.fitted(&p, &s) {
            return c;
        }
        let (pv, sv) = (p.vars(), s.vars());
        if !self.systems.is_empty() || self.second_equation(&p, &s) {
            return self.system_claim(s);
        }
        let mut vars = pv.clone();
        for v in &sv {
            if !vars.contains(v) {
                vars.push(v.clone());
            }
        }
        if !sv.is_empty() && !pv.is_empty() && sv.iter().all(|v| !pv.contains(v)) {
            // m = 3 is finished; y - 1 = 3(x - 2) starts something new
            if let (Form::Atom(a, Rel::Eq, b), true) = (&s, pv.len() == 1 && p.solved(&pv[0]) && sv.len() > 1) {
                if a.as_sym().is_none() && b.as_sym().is_none() {
                    self.orig = Some(s.clone());
                    self.parent = None;
                    self.cur = Cur::Form(s);
                    return Check::new(Status::Given, "New letters, so I take this as a new equation.");
                }
            }
            // other letters: notation such as a = 1, b = -5
            if matches!(&s, Form::Atom(n, Rel::Eq, v) if n.as_sym().is_some() && v.variables().is_empty()) {
                self.name_value();
            }
            for (a, r, b) in s.atoms() {
                if let (Some(n), Rel::Eq) = (a.as_sym(), r) {
                    self.defs.push(Def { name: n.name().into(), param: None, body: b.clone() });
                }
            }
            return Check::new(Status::Given, "New letters, so I take this as notation.");
        }
        // "1 > 2x, x < 1/2" are two steps, not one double inequality
        if let (Form::And(v), [x], [y]) = (&s, &sv[..], &pv[..]) {
            if let ([f, g], true) = (&v[..], x == y) {
                let one = |f: &Form| matches!(f, Form::Atom(_, Rel::Lt | Rel::Le | Rel::Gt | Rel::Ge, _));
                if one(f) && one(g) && !f.solved(x) && g.solved(x) && (compare(f, &s, x).same() || compare(g, &s, x).same()) {
                    let (f, g) = (f.clone(), g.clone());
                    let c = self.claim(f);
                    return if c.status == Status::Breaks { c } else { self.claim(g) };
                }
            }
        }
        let case = {
            let it = &self.items[self.now];
            word(self.lines[it.line].plain.split(' ').next().unwrap_or(""), &["case"]) && (self.now == 0 || self.items[self.now - 1].line != it.line)
        };
        let (orig, parent) = (self.orig.clone(), self.parent.clone());
        let c = match vars.len() {
            0 => match (p.truth(), s.truth()) {
                (Some(a), Some(b)) if a == b => Check::new(Status::Follows, "Both lines say the same."),
                _ => Check::new(Status::CannotTell, "I can't compare this line with the one before."),
            },
            1 => {
                let c = self.one_unknown(&p, &s, &vars[0]);
                // after a finished answer, an unrelated equation starts the next problem
                if c.status == Status::Breaks && !case && !c.invented.is_empty() && p.solved(&vars[0]) && !s.solved(&vars[0]) && self.orig.as_ref() != Some(&p) {
                    self.reset();
                    self.solving = true;
                    self.orig = Some(s.clone());
                    self.cur = Cur::Form(s);
                    return Check::new(Status::Given, "The line before was a finished answer that doesn't fit here, so I take this as a new problem.");
                }
                c
            }
            _ => self.many_unknowns(&p, &s, &vars),
        };
        if case && matches!(c.status, Status::Breaks | Status::CannotTell) {
            // the answer is tested against the first line in any case
            self.parent = parent.or(Some((p.clone(), Form::None))).map(|(p, seen)| (p, Form::or(vec![seen, s.clone()])));
            self.orig = orig;
            self.cur = Cur::Form(s);
            return Check::new(Status::Given, "I take this as a case to look at.");
        }
        if c.status == Status::Breaks {
            self.orig = Some(s.clone());
            self.parent = None;
        }
        if !matches!(c.why.as_str(), "This holds for every value, so it doesn't change the problem.") {
            self.cur = Cur::Form(s);
        }
        c
    }
    fn one_unknown(&mut self, p: &Form, s: &Form, x: &Expr) -> Check {
        let g = self.given.clone();
        let with = |f: &Form| if g == Form::All || g.vars() != [x.clone()] { f.clone() } else { Form::And(vec![f.clone(), g.clone()]) };
        if let Form::Atom(a, Rel::Eq, b) = s {
            if s.vars().len() == 1 && !p.vars().is_empty() && prove_equal(a, b) {
                return Check::new(Status::Follows, "This holds for every value, so it doesn't change the problem.");
            }
        }
        let (pg, sg) = (with(p), with(s));
        let trig = |f: &Form| f.atoms().iter().any(|(a, _, b)| [a, b].iter().any(|e| e.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot")) && t.contains(x))));
        if trig(&pg) && s.solved(x) {
            if let Some(c) = self.trig_solution(p, s, x) {
                return c;
            }
        }
        // x - 3 < 2x + 1 < 9 taken apart: each half follows, and together they give everything
        if let Some(whole) = self.split.clone() {
            let e = compare(&with(&whole), &sg, x);
            if e.complete && e.lost.is_empty() {
                if e.gained.is_empty() {
                    self.split = None;
                    return Check::new(Status::Follows, "This brings the parts together.");
                }
                if is_part(&whole, s) {
                    return Check::new(Status::Follows, "This follows from the line that was taken apart.");
                }
                self.split = None;
                return self.one_unknown(&whole, s, x);
            }
        }
        if p.atoms().iter().all(|a| a.1 != Rel::Eq) && s.atoms().iter().all(|a| a.1 != Rel::Eq) && matches!(p, Form::And(_)) {
            let d = compare(&pg, &sg, x);
            if d.complete && d.lost.is_empty() && !d.gained.is_empty() {
                let mut all = vec![sg.clone()];
                for f in self.upcoming(x).into_iter().filter(|_| is_part(p, s)).into_iter().take(8) {
                    all.push(f);
                    if compare(&pg, &Form::And(all.clone()), x).same() {
                        self.split = Some(p.clone());
                        return Check::new(Status::Follows, "This is one part of the line before.");
                    }
                }
            }
        }
        let free = trig(&pg) && !self.bounded(x);
        let mut d = compare(&pg, &sg, x);
        if d.same() {
            // two equations without real solutions agree for the wrong reason
            if !matches!(s, Form::None) && !s.vars().is_empty() && !p.vars().is_empty() && !same_zero_set(p, s) && self.by_sides(p, s).is_none() && compare(&sg, &Form::None, x).same() && p.atoms().iter().chain(s.atoms().iter()).all(|a| a.1 == Rel::Eq) {
                return Check::new(Status::CannotTell, "Neither line has a real solution, so comparing solutions doesn't show whether this step is right.");
            }
            // 7 - 3(x+2) = 4 and 4(x+2) = 4 share their solution by accident
            if let (Form::Atom(a, Rel::Eq, b), Form::Atom(c, Rel::Eq, e)) = (p, s) {
                let odd = |u: &Expr, v: &Expr, k: &Expr, l: &Expr| u.contains(x) && v.contains(x) && prove_equal(k, l) && rational(k).is_some_and(|r| !r.is_zero() && !r.is_one()) && !prove_equal(u, v);
                if odd(a, c, b, e) || odd(b, e, a, c) {
                    let (u, v) = if odd(a, c, b, e) { (a, c) } else { (b, e) };
                    if let Tested::Differ(q) = separate(u, v, &Form::All) {
                        let mut k = Check::new(Status::Follows, "This has the same solutions as the line before.");
                        k.caution = Some(format!("That may be luck: only one side was changed, and its value is no longer the same. At {} it was {} and is now {}.", point_text(&q.at), show(&q.left), show(&q.right)));
                        return k;
                    }
                }
            }
            if let (Form::Atom(a, Rel::Eq, b), Form::Atom(c, Rel::Eq, e)) = (p, s) {
                // x^3 - 8 = 0 and (x - 2)^3 = 0 have the same real solution, but the step is wrong
                let (u, v) = (minus(a, b), minus(c, e));
                if a.contains(x) && c.contains(x) && prove_equal(b, e) && !s.solved(x) && decide::degree(a, x) == decide::degree(c, x) && decide::degree(a, x) > 1 && ratio(&u, &v).is_some_and(|(n, m)| n.contains(x) || m.contains(x)) {
                    if let Tested::Differ(q) = separate(a, c, &Form::All) {
                        let mut k = Check::new(Status::Checked, "This has the same real solutions as the line before, but it isn't the same expression.");
                        k.caution = Some(format!("Only one side was changed, and its value is no longer the same. At {} it was {} and is now {}.", point_text(&q.at), show(&q.left), show(&q.right)));
                        return k;
                    }
                }
                // 2x + 1 = 2x + 5, then 1 = 7: both are never true, for different reasons
                if let (Some(g), Some(h)) = (gap(a, b), gap(c, e)) {
                    if !g.is_zero() && !h.is_zero() && g.abs() != h.abs() {
                        let mut k = Check::new(Status::Checked, "Neither line can ever be true.");
                        k.caution = Some(format!("The numbers changed, though: the two sides were {} apart and are now {} apart.", g.abs(), h.abs()));
                        return k;
                    }
                }
            }
            // the values may still fail the first line of the problem
            return self.against_original(s, x).unwrap_or_else(|| Check::new(Status::Follows, same_words(p, s, x)));
        }
        // x^2 - 2x - 8 ≤ 0, critical points x = 4 and x = -2
        let all_eq = |f: &Form| !f.atoms().is_empty() && f.atoms().iter().all(|a| a.1 == Rel::Eq);
        if all_eq(s) && matches!(p, Form::Atom(_, r, _) if !matches!(r, Rel::Eq | Rel::Ne)) {
            let Form::Atom(a, _, b) = p else { return Check::new(Status::CannotTell, "I can't read this line.") };
            if compare(&Form::eq(a, b), s, x).same() {
                return Check::new(Status::Follows, "These are the points where both sides are equal. The solution of the inequality still has to be worked out.");
            }
            if has(&self.lines[self.items[self.now].line].plain, &["critical", "boundary", "zeros", "zeroes", "roots"]) {
                let e = compare(&Form::eq(a, b), s, x);
                let gap = |v: &Expr| defined(&minus(a, b).subst_raw(x, v));
                if s.solved(x) && e.complete && e.lost.is_empty() && e.gained.iter().all(|v| gap(v) == Some(false)) {
                    return Check::new(Status::Follows, "These are the points where the sides are equal or one of them is undefined. The solution of the inequality still has to be worked out.");
                }
                let real = |v: &&Expr| gap(v) == Some(true);
                if let Some(v) = e.gained.iter().find(real).filter(|_| s.solved(x)) {
                    let mut c = Check::new(Status::Breaks, format!("{x} = {} is not a point where both sides of the inequality are equal.", show_point(v)));
                    c.witness = Some(witness(&[(x.clone(), v.clone())], Some(&a.subst_raw(x, v)), Some(&b.subst_raw(x, v))));
                    c.invented = values(&e.gained);
                    return c;
                }
            }
        }
        if !d.complete && d.lost.is_empty() && d.gained.is_empty() && same_zero_set(p, s) {
            return Check::new(Status::Follows, "One line is a nonzero multiple of the other, so they have the same solutions.");
        }
        // rounded answers
        if let Some(c) = self.rounded_roots(&pg, s, x) {
            return c;
        }
        let o = self.orig.clone().map(|o| with(&o));
        let fails = |v: &Expr| o.as_ref().and_then(|o| holds(o, x, v)) == Some(false);
        let dropped: Vec<Expr> = d.lost.iter().filter(|v| fails(v)).cloned().collect();
        d.lost.retain(|v| !fails(v));
        if d.complete && d.lost.is_empty() && d.gained.is_empty() {
            let mut c = Check::new(Status::Follows, format!("Leaving out {} is right: it doesn't satisfy the original line.", values(&dropped).iter().map(|v| format!("{x} = {v}")).collect::<Vec<_>>().join(", ")));
            if dropped.len() > 1 && !p.atoms().iter().all(|a| a.1 == Rel::Eq) {
                c.why = "The values left out don't satisfy the original line, so leaving them out is right.".into();
            }
            return c;
        }
        // back to cases of an earlier line
        if let Some((parent, seen)) = self.parent.clone() {
            let e = compare(&with(&parent), &sg, x);
            if e.same() {
                self.parent = None;
                return self.against_original(s, x).unwrap_or_else(|| Check::new(Status::Follows, "This brings the cases together."));
            }
            // "x - 1 = -3, so x = -1" is judged against its own case
            let own = !s.solved(x) || p.solved(x) || { let t = compare(&seen, s, x); t.complete && t.gained.is_empty() };
            if e.complete && e.gained.is_empty() && !d.gained.is_empty() && own {
                let all = Form::Or(vec![seen, s.clone()]);
                self.parent = Some((parent, all));
                return Check::new(Status::Follows, "This is the next case.");
            }
            if !e.gained.is_empty() && s.solved(x) && !d.gained.is_empty() && !d.lost.is_empty() && p.solved(x) {
                d = e; // a wrong case is judged against the line that split
                d.lost.clear();
            }
        }
        let is_eq = |f: &Form| f.atoms().iter().all(|a| a.1 == Rel::Eq);
        // sin x = 1/2 out of "sin x = 1/2 or sin x = -1"
        if let (Form::Or(v), true) = (p, trig(&pg) && !s.solved(x)) {
            if v.contains(s) {
                self.parent = Some((p.clone(), s.clone()));
                return Check::new(Status::Follows, "This is one of the cases of the line before.");
            }
        }
        // a line about one of several cases
        if d.gained.is_empty() && !d.lost.is_empty() && d.complete {
            let mut all = s.clone();
            let mut others = Form::None;
            let mut steps = 0;
            // a wrong line followed by the right answer is not a case
            let genuine = s.solved(x) && is_eq(s) && is_eq(p) && holds_some(&pg, s, x) || is_case(p, s) || word(self.lines[self.items[self.now].line].plain.split(' ').next().unwrap_or(""), &["case", "if", "either", "when", "first"]);
            for f in self.upcoming(x) {
                let e = compare(&pg, &with(&f), x);
                if !e.complete {
                    break;
                }
                if !e.gained.is_empty() {
                    // the list goes on with a wrong value; that line will be judged itself
                    if f.solved(x) && s.solved(x) && steps == 0 && is_eq(&f) && is_eq(s) && !compare(&f, s, x).same() && d.lost.len() == 1 {
                        self.parent = Some((p.clone(), s.clone()));
                        return Check::new(Status::Follows, "This is one of the cases of the line before.");
                    }
                    break;
                }
                steps += 1;
                others = Form::Or(vec![others, f.clone()]);
                if !genuine && compare(&pg, &with(&others), x).lost.iter().all(&fails) {
                    break;
                }
                all = Form::Or(vec![all, f.clone()]);
                let mut rest = compare(&pg, &with(&all), x);
                rest.lost.retain(|v| !fails(v));
                if rest.lost.is_empty() {
                    self.parent = Some((p.clone(), s.clone()));
                    return Check::new(Status::Follows, "This is one of the cases of the line before.");
                }
            }
        }
        let line = |v: &Expr| format!("{x} = {}", show_point(v));
        // solutions that don't belong: is that harmless for now?
        if d.lost.is_empty() && !d.gained.is_empty() {
            let v = d.gained[0].clone();
            let final_form = s.solved(x);
            let later = self.upcoming(x).iter().any(|f| f.solved(x) && holds(f, x, &v) == Some(false)) || self.rejected_later();
            let known = explained(p, s, x, &v);
            if known && (!final_form || later) {
                let mut c = Check::new(Status::Follows, "Every solution of the line before still works here.");
                c.caution = Some(format!("This step can let in extra values: {} satisfies this line but not the one before. Test your answers in the original equation at the end.", line(&v)));
                return c;
            }
            if !d.complete && !final_form {
                let mut c = Check::new(Status::CannotTell, format!("{} satisfies this line but not the one before. That can be harmless if you test your answers at the end.", line(&v)));
                c.invented = vec![plain(&v)];
                return c;
            }
        }
        let ineq = !is_eq(p) || !is_eq(s);
        let both = !d.gained.is_empty() && !d.lost.is_empty();
        // a wrong value shows the slip without giving the right one away
        let pick = if both && !ineq { d.gained.first() } else { d.lost.first().or(d.gained.first()) };
        if let Some(v) = pick.cloned() {
            let lost = !d.lost.is_empty() && (ineq || !both);
            let mut c = Check::new(Status::Breaks, "");
            c.why = if lost && ineq {
                format!("{} fits the line before but not this one.", line(&v))
            } else if ineq {
                format!("{} fits this line but not the one before.", line(&v))
            } else if lost {
                format!("The solution {} got lost: it solves the line before but not this one.", line(&v))
            } else if s.solved(x) {
                format!("{} does not satisfy the line before it.", line(&v))
            } else {
                format!("{} solves this line but not the one before.", line(&v))
            };
            let atom = if lost { s } else { p };
            let mut w = witness(&[(x.clone(), v.clone())], None, None);
            if let Form::Atom(a, _, b) = atom {
                let (l, r) = (a.subst_raw(x, &v), b.subst_raw(x, &v));
                if defined(&l) == Some(true) && defined(&r) == Some(true) && !atom.solved(x) {
                    let which = if lost { "This line" } else { "The line before" };
                    c.why += &format!(" {which} would say {} {} {}.", show(&l), atom.atoms()[0].1.text(), show(&r));
                    (w.left, w.right) = (Some(show(&l)), Some(show(&r)));
                }
            }
            // a restriction that was stated rather than derived
            let excluded = lost && !both && g_excludes(&self.given, x, &v);
            // c² = 169 for a side of a triangle
            let measured = lost && !both && d.lost.iter().all(|v| sign(v).is_some_and(|s| s < 0)) && s.solved(x) && self.lines.iter().any(|l| measured_in(&l.source) || word(&l.plain, MEASURE) || l.plain.replace(' ', "").contains("a^2+b^2"));
            let told = has(&self.lines[self.items[self.now].line].plain, &["be negative", "be positive", "is positive", "not negative", "non-negative", "nonnegative"]);
            if measured && told || lost && !both && !d.lost.is_empty() && d.lost.iter().all(|v| self.dismissed(x, v)) {
                // the equation alone allows it, so the reason carries the step
                let mut c = Check::new(Status::Conditional, format!("Leaving out {} rests on the reason you give, which I can't check.", line(&v)));
                c.when = vec![format!("{x} ≠ {}", show_point(&v))];
                return c;
            }
            if measured {
                c.status = Status::Conditional;
                c.why += &format!(" That is fine if {x} stands for something that can't be negative, such as a length.");
                c.when = vec![format!("{x} ≥ 0")];
            }
            // an acute angle has a positive cosine
            if free && !s.solved(x) && self.lines.iter().any(|l| word(&l.plain, &["acute", "obtuse", "quadrant", "triangle", "reflex"])) {
                c.status = Status::CannotTell;
                c.why += " The angle is described in words that I don't use yet, and that may exclude this value.";
            }
            if free && lost && !both && s.solved(x) {
                c.status = Status::Conditional;
                c.why += &format!(" If the question limits {x} to a range, write that range down.");
                c.when = vec!["the question asks only for these values".into()];
            }
            if excluded {
                c.status = Status::Conditional;
            }
            w.solution = lost;
            c.witness = Some(w);
            if !ineq {
                c.lost = if both { vec![] } else { values(&d.lost) };
                c.invented = values(&d.gained);
            }
            c.slip = if c.status == Status::Breaks { slips::equation(p, s, x, &d.lost, &d.gained) } else { None };
            if c.slip == Some(slips::INVENTED) && !explained(p, s, x, &v) {
                c.slip = None;
            }
            return c;
        }
        if !d.complete {
            if let Some(c) = self.by_sides(p, s) {
                return c;
            }
            // approximate roots of a polynomial without a formula
            if let Some(c) = self.isolated_roots(p, s, x).filter(|_| !free) {
                return c;
            }
            // every solution found works in both
            let rs: Vec<Expr> = p.atoms().iter().chain(s.atoms().iter()).flat_map(|(a, _, b)| roots(&minus(a, b), x)).collect();
            let ok = rs.iter().filter(|v| holds(&pg, x, v) == Some(true) && holds(&sg, x, v) == Some(true)).count();
            // x^(2/3) = 4: -8 counts when the cube root of a negative number does
            for t in &rs {
                let v = arith::canon(&neg(t));
                if holds(&pg, x, &v).is_none() && holds(&real_roots(&pg).at(&[(x.clone(), v.clone())]), x, &v) == Some(true) && holds(&sg, x, &v) == Some(false) {
                    let mut c = Check::new(Status::Conditional, format!("{} works too if you use the real root of a negative number, as with ∛(−8) = −2.", line(&v)));
                    c.when = vec![format!("{x} ≥ 0")];
                    c.witness = Some(witness(&[(x.clone(), v.clone())], None, None));
                    c.lost = vec![plain(&v)];
                    return c;
                }
            }
            if ok > 0 && is_eq(p) && is_eq(s) {
                return Check::new(Status::Checked, "Every solution I could find works in both lines, but I can't prove that there are no others.");
            }
        }
        Check::new(Status::CannotTell, "I can't settle whether this line has the same solutions as the one before.")
    }
    /// A final answer must also satisfy the first line of the problem.
    fn against_original(&mut self, s: &Form, x: &Expr) -> Option<Check> {
        let o = self.orig.clone()?;
        if !s.solved(x) || self.broken || o.vars() != [x.clone()] {
            return None;
        }
        let o = Form::And(vec![o, self.given.clone()]);
        let d = compare(&o, &Form::And(vec![s.clone(), self.given.clone()]), x);
        let v = d.gained.first()?.clone();
        let later = self.upcoming(x).iter().any(|f| f.solved(x) && holds(f, x, &v) == Some(false)) || self.rejected_later();
        let at = format!("{x} = {}", show_point(&v));
        if later {
            let mut c = Check::new(Status::Follows, "This has the same solutions as the line before.");
            c.caution = Some(format!("{at} does not satisfy the original line, so it still has to be ruled out."));
            return Some(c);
        }
        let mut c = Check::new(Status::Breaks, format!("{at} does not satisfy the original line."));
        let mut w = witness(&[(x.clone(), v.clone())], None, None);
        if let Some(Form::Atom(a, r, b)) = &self.orig {
            let (l, q) = (a.subst_raw(x, &v), b.subst_raw(x, &v));
            if defined(&l) == Some(true) && defined(&q) == Some(true) {
                c.why += &format!(" There it would say {} {} {}.", show(&l), r.text(), show(&q));
                (w.left, w.right) = (Some(show(&l)), Some(show(&q)));
            } else if defined(&l) == Some(false) || defined(&q) == Some(false) {
                c.why += " One of its sides has no real value there.";
            }
        }
        c.witness = Some(w);
        c.invented = values(&d.gained);
        c.slip = Some(slips::INVENTED);
        Some(c)
    }
    /// Do the stated conditions confine x to a finite range?
    fn bounded(&self, x: &Expr) -> bool {
        let side = |up: bool| self.given.atoms().iter().any(|(a, r, b)| {
            let less = matches!(r, Rel::Lt | Rel::Le);
            let more = matches!(r, Rel::Gt | Rel::Ge);
            if up { (*a == x && less) || (*b == x && more) } else { (*a == x && more) || (*b == x && less) }
        });
        side(true) && side(false)
    }
    /// The same operation applied to both sides, when no complete list of solutions is available.
    fn by_sides(&self, p: &Form, s: &Form) -> Option<Check> {
        let (Form::Atom(a, Rel::Eq, b), Form::Atom(c, Rel::Eq, d)) = (p, s) else { return None };
        let same = |a: &Expr, b: &Expr| (prove_equal(a, c) && prove_equal(b, d)) || (prove_equal(a, d) && prove_equal(b, c));
        if same(a, b) {
            return Some(Check::new(Status::Follows, "Only one side was rewritten, and its value is the same."));
        }
        let e = |t: &Expr| call("Power", &[&Expr::sym("E"), t]);
        if same(&e(a), &e(b)) {
            return Some(Check::new(Status::Follows, "Applying e^( ) to both sides keeps the same solutions."));
        }
        let (ec, ed) = (e(c), e(d));
        if (prove_equal(&ec, a) && prove_equal(&ed, b)) || (prove_equal(&ec, b) && prove_equal(&ed, a)) {
            return Some(Check::new(Status::Follows, "Taking logarithms of both sides keeps the same solutions."));
        }
        None
    }
    /// x ≈ 1.32 for an equation without a formula for its roots, and similar rounded answers.
    fn rounded_roots(&mut self, p: &Form, s: &Form, x: &Expr) -> Option<Check> {
        let decs = self.items[self.now].read.decs.clone();
        let approx = self.items[self.now].read.text.contains('≈');
        if !s.solved(x) || !s.atoms().iter().all(|a| a.1 == Rel::Eq) || s.atoms().is_empty() || (decs.is_empty() && !approx) {
            return None;
        }
        let Form::Atom(a, Rel::Eq, b) = (match p {
            Form::And(v) if v.len() == 2 => &v[0],
            f => f,
        }) else {
            // several exact solutions, each rounded
            return self.rounded_list(p, s, x, &decs);
        };
        // x ≈ 36.87°: count in degrees
        let deg = Expr::sym("Degree");
        let trig = [a, b].iter().any(|e| e.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot")) && t.contains(x)));
        if s.atoms().iter().any(|(_, _, v)| v.contains(&deg)) {
            let turn = [(x.clone(), times(x, &deg))];
            let t = s.map(&mut |e| if e.contains(&deg) { arith::canon(&times(e, &pow(&deg, Rat::from(-1)))) } else { e.clone() });
            if t.atoms().iter().any(|(_, _, v)| v.contains(&deg)) {
                return None;
            }
            let mut c = self.rounded_roots(&p.at(&turn), &t, x)?;
            c.lost.iter_mut().for_each(|v| v.push('°'));
            if let Some(w) = &mut c.witness {
                w.at.iter_mut().for_each(|(_, v)| v.push('°'));
            }
            return Some(c);
        }
        let r = minus(a, b);
        let mut boxes = vec![];
        for (u, _, v) in s.atoms() {
            let v = rational(if u == x { v } else { u })?;
            let ulp = decs.iter().find(|(d, _)| *d == v.abs()).map(|d| d.1.clone()).or(if approx { Some(Rat::one()) } else { None })?;
            boxes.push((&v - &ulp, &v + &ulp));
        }
        let mut hit = 0;
        for (lo, hi) in &boxes {
            if avoids(&r, x, lo, hi) {
                let m = (lo + hi) * Rat::frac(1, 2);
                let mut c = Check::new(Status::Breaks, format!("No number that rounds to {} solves the line before.", decimal(m.to_f64())));
                c.witness = Some(witness(&[(x.clone(), Expr::rat(m.clone()))], Some(&a.subst_raw(x, &Expr::rat(m.clone()))), Some(&b.subst_raw(x, &Expr::rat(m)))));
                return Some(c);
            }
            let exact = roots(&r, x).iter().any(|t| sign(&minus(t, &Expr::rat(lo.clone()))).is_some_and(|s| s >= 0) && sign(&minus(&Expr::rat(hi.clone()), t)).is_some_and(|s| s >= 0));
            hit += (exact || crosses(&r, x, lo, hi)) as usize;
        }
        if hit < boxes.len() {
            return None;
        }
        self.rounded = true;
        // are there others?
        let outside: Vec<Expr> = decide::zeros(&r, x, 0).unwrap_or_else(|| roots(&r, x)).into_iter().filter(|t| holds(p, x, t) == Some(true) && !boxes.iter().any(|(lo, hi)| sign(&minus(t, &Expr::rat(lo.clone()))).is_none_or(|s| s >= 0) && sign(&minus(&Expr::rat(hi.clone()), t)).is_none_or(|s| s >= 0))).collect();
        if let Some(v) = outside.first() {
            let mut c = Check::new(Status::Breaks, format!("This value is right, but {x} = {} also solves the line before and is missing here.", show_point(v)));
            c.lost = values(&outside);
            c.witness = Some(witness(&[(x.clone(), v.clone())], None, None));
            if trig && !self.bounded(x) {
                c.status = Status::Conditional;
                c.why += &format!(" If the question limits {x} to a range, write that range down.");
                c.when = vec!["the question asks only for these values".into()];
                return Some(c);
            }
            c.slip = slips::equation(p, s, x, &outside, &[]);
            return Some(c);
        }
        let all = decide::zeros(&r, x, 0).is_some();
        let mut c = Check::new(if all { Status::Follows } else { Status::Checked }, "The line before has a solution that rounds to each value given.");
        if !all {
            c.why += " I can't rule out further solutions.";
        }
        c.caution = Some("These values are rounded. Keep the exact form for later steps.".into());
        Some(c)
    }
    fn rounded_list(&mut self, p: &Form, s: &Form, x: &Expr, decs: &[(Rat, Rat)]) -> Option<Check> {
        if !p.solved(x) || !p.atoms().iter().all(|a| a.1 == Rel::Eq) {
            return None;
        }
        let vals = |f: &Form| f.atoms().iter().map(|(a, _, b)| (if *a == x { *b } else { *a }).clone()).collect::<Vec<_>>();
        let (ps, ss) = (vals(p), vals(s));
        let near = |t: &Expr, v: &Expr| -> bool {
            let Some(v) = rational(v) else { return false };
            let Some((_, u)) = decs.iter().find(|(d, _)| *d == v.abs()) else { return false };
            sign(&minus(t, &Expr::rat(&v - u))).is_some_and(|s| s >= 0) && sign(&minus(&Expr::rat(&v + u), t)).is_some_and(|s| s >= 0)
        };
        if ps.iter().all(|t| ss.iter().any(|v| near(t, v))) && ss.iter().all(|v| ps.iter().any(|t| near(t, v))) {
            self.rounded = true;
            let mut c = Check::new(Status::Follows, "These are the same values, rounded.");
            c.caution = Some("These values are rounded. Keep the exact form for later steps.".into());
            return Some(c);
        }
        None
    }
    /// A sign change pins down a root of `p` that `s` excludes.
    fn isolated_roots(&self, p: &Form, s: &Form, x: &Expr) -> Option<Check> {
        let (Form::Atom(a, Rel::Eq, b), Form::Atom(c, Rel::Eq, d)) = (p, s) else { return None };
        let (f, g) = (minus(a, b), minus(c, d));
        let near = crate::real::scan_roots(&arith::canon(&f), x);
        for t in near.into_iter().take(6) {
            let v = Rat::from_f64(t)?;
            let e = Rat::frac(1, 1 << 30);
            let (lo, hi) = (&v - &e, &v + &e);
            if crosses(&f, x, &lo, &hi) && avoids(&g, x, &lo, &hi) {
                let at = Expr::rat(v);
                let mut k = Check::new(Status::Breaks, format!("The line before has a solution near {x} = {}, and this line doesn't.", decimal(t)));
                k.witness = Some(witness(&[(x.clone(), at)], None, None));
                k.lost = vec![format!("about {}", decimal(t))];
                k.slip = slips::equation(p, s, x, &[], &[]);
                return Some(k);
            }
        }
        None
    }

    // ---------- trigonometric equations ----------
    fn trig_solution(&mut self, p: &Form, s: &Form, x: &Expr) -> Option<Check> {
        let Form::Atom(a, Rel::Eq, b) = p else { return None };
        let r = minus(a, b);
        if s.vars().iter().any(|v| v != x) {
            return None;
        }
        let claimed: Vec<Expr> = s.atoms().iter().map(|(u, _, v)| (if *u == x { *v } else { *u }).clone()).collect();
        if s.atoms().iter().any(|a| a.1 != Rel::Eq) {
            return None;
        }
        let at = |v: &Expr| format!("{x} = {}", show_point(v));
        for v in &claimed {
            if holds(p, x, v) == Some(false) {
                if self.items[self.now].read.decs.iter().any(|_| true) {
                    return None;
                }
                let mut c = Check::new(Status::Breaks, format!("{} does not satisfy the line before it: the left is {}, the right is {}.", at(v), show(&a.subst_raw(x, v)), show(&b.subst_raw(x, v))));
                c.invented = vec![plain(v)];
                c.witness = Some(witness(&[(x.clone(), v.clone())], Some(&a.subst_raw(x, v)), Some(&b.subst_raw(x, v))));
                return Some(c);
            }
        }
        let known: Vec<Expr> = {
            let mut k = roots(&r, x);
            k.extend(claimed.iter().cloned());
            k.retain(|v| holds(p, x, v) == Some(true));
            k
        };
        let bound = |lower: bool| -> Option<Expr> {
            self.given.atoms().iter().filter_map(|(a, r, b)| {
                let (e, r) = if *a == x { (*b, *r) } else if *b == x { (*a, match r { Rel::Lt => Rel::Gt, Rel::Le => Rel::Ge, Rel::Gt => Rel::Lt, Rel::Ge => Rel::Le, q => *q }) } else { return None };
                let ok = if lower { matches!(r, Rel::Gt | Rel::Ge) } else { matches!(r, Rel::Lt | Rel::Le) };
                if ok && e.variables().is_empty() { Some(e.clone()) } else { None }
            }).next()
        };
        let missing: Vec<Expr> = known.iter().filter(|v| holds(&self.given, x, v) != Some(false) && holds(s, x, v) == Some(false)).cloned().collect();
        if let (Some(lo), Some(hi)) = (bound(true), bound(false)) {
            let inside: Vec<Expr> = missing.into_iter().filter(|v| holds(&self.given, x, v) == Some(true)).collect();
            if let Some(v) = inside.first() {
                let mut c = Check::new(Status::Breaks, format!("{} is also in the given range and solves the line before, but it is missing here.", at(v)));
                c.lost = values(&inside);
                c.witness = Some(witness(&[(x.clone(), v.clone())], None, None));
                c.slip = Some(slips::MISSING_SOLUTION);
                return Some(c);
            }
            if let Some(v) = claimed.iter().find(|v| holds(&self.given, x, v) == Some(false)) {
                let mut c = Check::new(Status::Breaks, format!("{} is outside the given range.", at(v)));
                c.invented = vec![plain(v)];
                c.witness = Some(witness(&[(x.clone(), v.clone())], None, None));
                return Some(c);
            }
            let (l, h) = (numeric::real(&lo)?, numeric::real(&hi)?);
            let e = Rat::frac(1, 64);
            let (l, h) = (Rat::from_f64((l * 64.0).floor() / 64.0)? - e.clone(), Rat::from_f64((h * 64.0).ceil() / 64.0)? + e);
            if only_roots(&r, x, &l, &h, &known) {
                return Some(Check::new(Status::Follows, "Each value works, and interval arithmetic rules out any others in the range."));
            }
            return Some(Check::new(Status::Checked, "Each value works. I can't prove that these are all of them in the range."));
        }
        if let Some(v) = missing.first() {
            let mut c = Check::new(Status::Conditional, format!("What you have works, but so does {}. If the question limits {x} to a range, write that range down; otherwise more solutions are needed.", at(v)));
            c.lost = values(&missing[..missing.len().min(3)]);
            c.witness = Some(witness(&[(x.clone(), v.clone())], None, None));
            c.when = vec!["the question asks only for these values".into()];
            return Some(c);
        }
        None
    }
    /// x = π/6 + 2πn for a whole number n
    fn family(&mut self, p: &Form, s: &Form, x: &Expr, n: &Expr) -> Option<Check> {
        let Form::Atom(a, Rel::Eq, b) = p else { return None };
        let r = minus(a, b);
        let mut fam = vec![];
        for (u, q, v) in s.atoms() {
            let v = if u == x { v } else { u };
            if q != Rel::Eq || v.contains(x) {
                return None;
            }
            let (k, o) = if v.contains(n) { simplify::linear(&arith::canon(v), n)? } else { (Expr::from(0), v.clone()) };
            fam.push((o, k));
        }
        for (o, k) in &fam {
            for j in [0, 1, -1, 2] {
                let v = arith::canon(&Expr::call("Plus", vec![o.clone(), times(k, &Expr::from(j))]));
                if holds(p, x, &v) == Some(false) {
                    let mut c = Check::new(Status::Breaks, format!("With {n} = {j} this gives {x} = {}, which does not satisfy the line before it.", plain(&v)));
                    c.invented = vec![plain(&v)];
                    c.witness = Some(witness(&[(x.clone(), v.clone())], Some(&a.subst_raw(x, &v)), Some(&b.subst_raw(x, &v))));
                    return Some(c);
                }
            }
        }
        let member = |t: &Expr| fam.iter().map(|(o, k)| {
            let d = minus(t, o);
            if k.is_int(0) {
                return sign(&d).map(|s| s == 0);
            }
            let q = simplify::together(&arith::canon(&times(&d, &pow(k, Rat::from(-1)))));
            if let Some(r) = rational(&q) { return Some(r.is_int()) }
            // not a whole number if strictly between two
            let f = numeric::real(&q)?.floor() as i64;
            if sign(&minus(&q, &Expr::from(f)))? > 0 && sign(&minus(&q, &Expr::from(f + 1)))? < 0 { Some(false) } else { None }
        }).fold(Some(false), |a, b| if a == Some(true) || b == Some(true) { Some(true) } else if a.is_none() || b.is_none() { None } else { Some(false) });
        let known: Vec<Expr> = roots(&r, x).into_iter().filter(|v| holds(p, x, v) == Some(true)).collect();
        let missing: Vec<Expr> = known.iter().filter(|v| member(v) == Some(false)).cloned().collect();
        if let Some(v) = missing.first() {
            let mut c = Check::new(Status::Breaks, format!("{x} = {} solves the line before, but no whole number {n} produces it here.", plain(v)));
            c.lost = values(&missing[..missing.len().min(3)]);
            c.witness = Some(witness(&[(x.clone(), v.clone())], None, None));
            c.slip = Some(slips::MISSING_SOLUTION);
            return Some(c);
        }
        // complete over one period?
        for t in ["Pi", "2 Pi", "4 Pi", "6 Pi", "180 Degree", "360"] {
            let t = match t {
                "Pi" => Expr::sym("Pi"),
                "2 Pi" => times(&Expr::from(2), &Expr::sym("Pi")),
                "4 Pi" => times(&Expr::from(4), &Expr::sym("Pi")),
                "6 Pi" => times(&Expr::from(6), &Expr::sym("Pi")),
                "360" => Expr::from(360),
                _ => Expr::from(180),
            };
            if !prove_equal(&r.subst_raw(x, &Expr::call("Plus", vec![x.clone(), t.clone()])), &r) {
                continue;
            }
            let steady = fam.iter().all(|(_, k)| !k.is_int(0) && rational(&simplify::together(&arith::canon(&times(&t, &pow(k, Rat::from(-1)))))).is_some_and(|q| q.is_int()));
            let top = numeric::real(&t)?;
            let mut all = vec![];
            for (o, k) in &fam {
                let (o0, k0) = (numeric::real(o)?, numeric::real(k)?);
                if k0 == 0.0 || top / k0.abs() > 40.0 {
                    return None;
                }
                let (j0, j1) = ((-1.0 - o0) / k0, (top + 1.0 - o0) / k0);
                for j in (j0.min(j1).floor() as i64)..=(j0.max(j1).ceil() as i64) {
                    all.push(arith::canon(&Expr::call("Plus", vec![o.clone(), times(k, &Expr::from(j))])));
                }
            }
            all.retain(|v| holds(p, x, v) == Some(true));
            let mut uniq: Vec<Expr> = vec![];
            for v in all {
                if !uniq.iter().any(|u| sign(&minus(u, &v)) == Some(0)) {
                    uniq.push(v);
                }
            }
            if steady && only_roots(&r, x, &Rat::frac(-1, 64), &(Rat::from_f64((top * 64.0).ceil() / 64.0)? + Rat::frac(1, 64)), &uniq) {
                return Some(Check::new(Status::Follows, "Each value works, and over one full period there are no others."));
            }
            break;
        }
        Some(Check::new(Status::Checked, format!("The values for {n} = 0, 1, −1 and 2 all work. I can't prove that no solution is missing.")))
    }

    // ---------- several unknowns ----------
    fn many_unknowns(&mut self, p: &Form, s: &Form, vars: &[Expr]) -> Check {
        // x = π/6 + 2πn
        if let ([x], true) = (&p.vars()[..], s.vars().len() == 2) {
            if let Some(n) = s.vars().into_iter().find(|v| v != x && ["n", "k", "m"].iter().any(|t| v.is_sym(t))) {
                if let Some(c) = self.family(p, s, x, &n) {
                    return c;
                }
            }
        }
        let target = vars.iter().find(|v| s.solved(v)).cloned().or_else(|| main_var(&Expr::list(vars.to_vec())));
        if let (Form::Atom(a, r1, b), Form::Atom(c, r2, d)) = (p, s) {
            let (r, q) = (minus(a, b), minus(c, d));
            if *r1 == Rel::Eq && *r2 == Rel::Eq {
                if let Some((kn, kd)) = ratio(&r, &q) {
                    let risky: Vec<Expr> = [&kn, &kd].iter().filter(|k| !k.variables().is_empty()).map(|k| (*k).clone()).collect();
                    if risky.iter().all(|k| target.as_ref().is_none_or(|t| !k.contains(t))) {
                        // a factor that can be zero hides solutions, unless the new line has no value there
                        let bare = |q: &Expr, k: &Expr| {
                            let f = simplify::factor(&arith::canon(k));
                            let den = simplify::numden(&simplify::together(&arith::canon(q))).1;
                            f.args_of("Times").map_or(vec![f.clone()], |v| v.to_vec()).iter().map(|t| t.base_exp().0).filter(|t| !t.variables().is_empty()).any(|t| {
                                let left = simplify::numden(&arith::canon(&times(&den, &pow(&t, Rat::from(-1))))).1;
                                !left.variables().is_empty()
                            })
                        };
                        if !kn.variables().is_empty() && bare(&q, &kn) {
                            let when: Vec<String> = nonzero_text(&kn).into_iter().collect();
                            let mut c = Check::new(Status::Conditional, format!("This divides by {}, so it is right only when {}. The case where that is zero needs its own line.", plain(&simplify::factor(&arith::canon(&kn))), when.join(", ")));
                            c.when = when;
                            c.slip = Some(slips::DIVIDED_BY_ZERO);
                            return c;
                        }
                        let mut c = Check::new(Status::Follows, "One line is a multiple of the other, so they say the same thing.");
                        c.when = risky.iter().filter_map(|k| nonzero_text(k)).collect();
                        return c;
                    }
                }
                // the letters are used as in a formula: both sides rewritten?
                if prove_equal(a, c) && prove_equal(b, d) {
                    return Check::new(Status::Follows, "Both sides keep their values.");
                }
            }
        }
        // cut down to one unknown by giving the others values
        let Some(x) = target else { return Check::new(Status::CannotTell, "I can't settle this line.") };
        let others: Vec<Expr> = vars.iter().filter(|v| **v != x).cloned().collect();
        let mut agree = 0;
        let mut found: Option<(Vec<(Expr, Expr)>, Diff)> = None;
        for (t, k) in [([2, 3, 5], 1), ([3, 5, 2], 1), ([5, 2, 7], 1), ([1, 4, 3], 1), ([7, 3, 2], 1), ([1, 3, 2], 5), ([3, 1, 4], 7)] {
            if others.len() > 3 {
                break;
            }
            let env: Vec<(Expr, Expr)> = others.iter().cloned().zip(t.iter().map(|n| Expr::frac(*n, k))).collect();
            let (u, v) = (p.at(&env), s.at(&env));
            let d = compare(&u, &v, &x);
            if d.same() {
                // two lines without any solution there agree about nothing
                agree += !compare(&u, &Form::None, &x).same() as usize;
            } else if !d.lost.is_empty() && found.is_none() {
                found = Some((env, d));
            }
        }
        let text = &self.lines[self.items[self.now].line].plain;
        if found.is_some() && matches!(p, Form::Or(_)) | word(text, &["case", "either", "if", "when"]) {
            return Check::new(Status::CannotTell, "This looks like one case of several, and I can't follow cases with several letters yet.");
        }
        if let Some((mut env, d)) = found {
            let v = d.lost[0].clone();
            let positive = d.lost.iter().all(|v| sign(v).is_some_and(|s| s < 0)) && d.gained.is_empty();
            env.push((x.clone(), v.clone()));
            let mut c = Check::new(if positive { Status::Conditional } else { Status::Breaks }, format!("At {} the line before is true, but this one is not.", point_text(&env)));
            if positive {
                c.why += &format!(" It is fine if {x} can't be negative, for example when it stands for a length.");
                c.when = vec![format!("{x} ≥ 0")];
            }
            let mut w = witness(&env, None, None);
            if let Form::Atom(l, _, r) = &s.at(&env) {
                (w.left, w.right) = (Some(show(l)), Some(show(r)));
            }
            c.witness = Some(w);
            if let (Form::Atom(..), Form::Atom(..), false) = (p, s, positive) {
                let one = &env[..env.len() - 1];
                c.slip = slips::equation(&p.at(one), &s.at(one), &x, &d.lost, &d.gained);
            }
            // l w = 50 beside 2(l + w) = 30 is a second fact, not a wrong step
            let (mut u, mut v) = (p.vars(), s.vars());
            u.sort_by_key(|x| x.to_string());
            v.sort_by_key(|x| x.to_string());
            let kept = match (p, s) {
                (Form::Atom(a, _, b), Form::Atom(c, _, d)) => [(a, c), (b, d), (a, d), (b, c)].iter().any(|(p, q)| prove_equal(p, q))
                    || [a, b, c, d].iter().all(|e| slips::parts(&arith::canon(e), "Plus").len() == 1),
                _ => false,
            };
            // solving a formula for one of its letters
            let kept = kept || v.iter().any(|x| s.solved(x)) && (v.len() > 2 || self.orig.as_ref() != Some(p));
            // y - 1 = 3(x - 2), then y = 3x - 7: parallel lines can't both be meant
            let apart = match (p, s) {
                (Form::Atom(a, Rel::Eq, b), Form::Atom(c, Rel::Eq, d)) => parallel(&minus(a, b), &minus(c, d)),
                _ => false,
            };
            if c.status == Status::Breaks && !apart && (u != v || c.slip.is_none() && !kept) {
                return Check::new(Status::CannotTell, "This doesn't follow from the line before alone. It may be a new fact about these letters, so I can't call it wrong.");
            }
            return c;
        }
        if agree >= 3 {
            return Check::new(Status::Checked, format!("With {agree} sets of numbers for the other letters, both lines have the same solutions. I found no general proof."));
        }
        Check::new(Status::CannotTell, "I can't settle this line for general letters.")
    }

    /// Partial fractions and similar: capital letters are constants that make an equation in x
    /// hold for every x. They are fixed by comparing the sides at as many points as constants.
    fn fitted(&self, p: &Form, s: &Form) -> Option<Check> {
        let cap = |v: &Expr| v.as_sym().is_some_and(|n| matches!(n.name().as_bytes(), [b'A'..=b'F' | b'P'..=b'R']) || n.name() == "Ɛ");
        let base = match (&self.orig, p) {
            (Some(o @ Form::Atom(_, Rel::Eq, _)), _) if o.vars().iter().any(cap) => o.clone(),
            _ => return None,
        };
        let (ks, xs): (Vec<Expr>, Vec<Expr>) = base.vars().into_iter().partition(cap);
        let ([x], 1..=4) = (&xs[..], ks.len()) else { return None };
        if s.vars().iter().any(|v| v != x && !ks.contains(v)) || s.vars().is_empty() {
            return None;
        }
        let Form::Atom(a, _, b) = &base else { return None };
        // a constant alone on one side would make this an ordinary formula
        if ks.contains(a) || ks.contains(b) || a.contains(x) && b.contains(x) && ks.iter().any(|k| a.contains(k) && b.contains(k)) {
            return None;
        }
        let points = [2, 3, 5, 7, 11, 13, 17];
        let eqs: Vec<Form> = points.iter().map(|n| base.at(&[(x.clone(), Expr::from(*n))])).filter(|f| f.atoms().iter().all(|(a, _, b)| defined(&subst(&minus(a, b), &ks.iter().map(|k| (k.clone(), Expr::from(1))).collect::<Vec<_>>())) == Some(true))).take(ks.len()).collect();
        if eqs.len() < ks.len() {
            return None;
        }
        let (pts, true) = solve_system(&eqs, &ks)? else { return None };
        let [pt] = &pts[..] else { return None };
        if !prove_equal(&subst(a, pt), &subst(b, pt)) {
            return None;
        }
        let t = s.at(pt);
        if let ([], true) = (&t.vars()[..], !s.vars().is_empty()) {
            return Some(match t.truth()? {
                true => Check::new(Status::Follows, format!("This is what the constants must satisfy for the two sides to agree at every {x}.")),
                false => {
                    let mut c = Check::new(Status::Breaks, format!("The constants that make the two sides agree at every {x} don't satisfy this."));
                    let mut w = witness(pt, None, None);
                    w.solution = true;
                    c.witness = Some(w);
                    c
                }
            });
        }
        if s.vars() == [x.clone()] {
            return if s.solved(x) { Some(Check::new(Status::Given, format!("The two sides agree at every {x}, so any value may be put in."))) } else { None };
        }
        let Form::Atom(c, Rel::Eq, d) = &t else { return None };
        if prove_equal(c, d) {
            return Some(Check::new(Status::Follows, "With the right constants this holds for the same values."));
        }
        if let Tested::Differ(q) = separate(c, d, &Form::All) {
            let mut k = Check::new(Status::Breaks, format!("With the constants that fit the first line, this line fails at {}: the left is {}, the right is {}.", point_text(&q.at), show(&q.left), show(&q.right)));
            k.witness = Some(witness(&q.at, Some(&q.left), Some(&q.right)));
            return Some(k);
        }
        None
    }

    // ---------- systems ----------
    fn second_equation(&self, p: &Form, s: &Form) -> bool {
        // two equations in the same two unknowns, each solved for later
        let v = p.vars();
        if v.len() != 2 || self.systems.len() > 1 || self.orig.as_ref() != Some(p) || s.vars().iter().any(|x| !v.contains(x)) || s.vars().len() != 2 {
            return false;
        }
        let (Form::Atom(a, Rel::Eq, b), Form::Atom(c, Rel::Eq, d)) = (p, s) else { return false };
        if ratio(&minus(a, b), &minus(c, d)).is_some_and(|(n, m)| n.variables().is_empty() && m.variables().is_empty()) {
            return false; // the same equation, rearranged
        }
        let solved = |x: &Expr| self.items.iter().skip(self.now + 1).any(|i| i.read.stmts.iter().any(|t| match t {
            Stmt::Chain { sides, open: false, .. } => sides.len() >= 2 && sides[0] == *x && sides[1].variables().is_empty(),
            Stmt::Claim(f) => f.atoms().iter().any(|a| a.0 == x && a.2.variables().is_empty()),
            _ => false,
        }));
        v.iter().any(solved) || self.mentions(&["system", "simultaneous"])
    }
    fn add_system(&mut self, s: &Form) {
        let Form::And(v) = s else { return };
        let eqs: Vec<Form> = v.iter().filter(|f| matches!(f, Form::Atom(_, Rel::Eq, _))).cloned().collect();
        let vars = s.vars();
        if eqs.len() < 2 || vars.len() < 2 || vars.len() > 4 {
            return;
        }
        if let Some((pts, ok)) = solve_system(&eqs, &vars) {
            self.systems = vec![(eqs, vars, pts, ok)];
        }
    }
    /// A solved system followed by a new letter: its values become notation.
    fn settle(&mut self, vars: &[Expr]) -> Option<Vec<(Expr, Expr)>> {
        let (_, known, pts, true) = self.systems.first()? else { return None };
        let ([pt], true) = (&pts[..], vars.iter().any(|v| !known.contains(v))) else { return None };
        let pt = pt.clone();
        for (v, e) in &pt {
            self.defs.push(Def { name: v.to_string(), param: None, body: e.clone() });
        }
        self.systems.clear();
        self.cur = Cur::None;
        Some(pt)
    }
    fn system_claim(&mut self, s: Form) -> Check {
        if self.systems.is_empty() {
            let Cur::Form(p) = self.cur.clone() else { return Check::new(Status::CannotTell, "I lost track of the system here.") };
            let both = Form::And(vec![p.clone(), s.clone()]);
            self.add_system(&both);
            if self.systems.is_empty() {
                self.cur = Cur::Form(s);
                return Check::new(Status::CannotTell, "I can't solve this system, so I can't check the steps against its solution.");
            }
            self.orig = Some(both);
            return Check::new(Status::Given, "I take this as the second equation of a system.");
        }
        let known = self.systems[0].1.clone();
        if s.vars().iter().any(|v| !known.contains(v)) {
            // a = 3, b = 4, then c^2 = a^2 + b^2
            if let Some(pt) = self.settle(&s.vars()) {
                return self.claim(s.at(&pt));
            }
            return Check::new(Status::CannotTell, "This line uses a letter that isn't in the system.");
        }
        let truth = |sys: &(Vec<Form>, Vec<Expr>, Vec<Vec<(Expr, Expr)>>, bool)| -> Vec<Option<bool>> { sys.2.iter().map(|pt| s.at(pt).truth()).collect() };
        for sys in &self.systems {
            let t = truth(sys);
            if !t.is_empty() && t.iter().all(|v| *v == Some(true)) {
                let full = s.vars().len() == sys.1.len() && sys.1.iter().all(|v| s.atoms().iter().any(|a| a.0 == v || a.2 == v)) && s.atoms().iter().all(|a| a.0.is_atom() && a.2.variables().is_empty());
                let mut c = Check::new(if sys.3 { Status::Follows } else { Status::Checked }, if full { "These values satisfy every equation of the system." } else { "This holds at the solution of the system." });
                if !sys.3 {
                    c.why += " I can't prove that the system has no other solution.";
                }
                self.cur = Cur::Form(s);
                return c;
            }
            if sys.2.is_empty() && sys.3 && s.truth() == Some(false) {
                self.cur = Cur::Form(s);
                return Check::new(Status::Follows, "Right: the equations contradict each other.");
            }
        }
        let sys = self.systems[0].clone();
        let t = truth(&sys);
        // values put into the equations
        let env: Vec<(Expr, Expr)> = s.atoms().iter().filter(|a| a.0.is_atom() && a.1 == Rel::Eq && a.2.variables().is_empty()).map(|a| (a.0.clone(), a.2.clone())).collect();
        // a = 2, b = 5, c = -3 are given outright, whatever else the system says
        let fixed: Vec<(Expr, Expr)> = sys.0.iter().flat_map(|f| f.atoms()).filter(|a| a.0.is_atom() && a.2.variables().is_empty()).map(|a| (a.0.clone(), a.2.clone())).collect();
        let refuted = s.at(&fixed).truth() == Some(false) || matches!(s, Form::Atom(..) | Form::And(_)) && !env.is_empty() && sys.0.iter().any(|e| e.at(&env).truth() == Some(false));
        // a one-line comparison names the slip without showing the solution
        let local = match &self.cur {
            Cur::Form(p) if p.vars().len() == 1 && p.vars() == s.vars() => {
                let (p, x) = (p.clone(), p.vars()[0].clone());
                let sys_ok = sys.2.iter().all(|pt| p.at(pt).truth() == Some(true));
                if sys_ok && sys.3 {
                    let orig = self.orig.replace(p.clone());
                    let c = self.one_unknown(&p, &s, &x);
                    self.orig = orig;
                    Some(c).filter(|c| c.status == Status::Breaks && !c.invented.is_empty())
                } else {
                    None
                }
            }
            _ => None,
        };
        let out = if t.iter().any(|v| v.is_none()) {
            Check::new(Status::CannotTell, "I can't settle whether the solution of the system satisfies this line.")
        } else if t.iter().any(|v| *v == Some(true)) {
            Check::new(Status::CannotTell, "This is true for one solution of the system but not for all of them, so it may be one case.")
        } else if !sys.3 && !refuted {
            Check::new(Status::CannotTell, "The solution I found for the system doesn't satisfy this line, but there may be others.")
        } else if let Some(c) = local {
            c
        } else if let Some(pt) = sys.2.first() {
            let mut c = Check::new(Status::Breaks, "The solution of the system does not satisfy this line.");
            let mut w = witness(pt, None, None);
            w.solution = true;
            if let Form::Atom(a, r, b) = &s {
                let (l, q) = (subst(a, pt), subst(b, pt));
                if defined(&l) == Some(true) && defined(&q) == Some(true) && !(a.is_atom() && b.variables().is_empty()) {
                    c.why += &format!(" There it would say {} {} {}.", show(&l), r.text(), show(&q));
                    (w.left, w.right) = (Some(show(&l)), Some(show(&q)));
                } else if a.is_atom() {
                    // say what fails without giving the solution away
                    if let Some(e) = sys.0.iter().find(|e| e.at(&[(a.clone(), b.clone())]).vars().is_empty() && e.at(&[(a.clone(), b.clone())]).truth() == Some(false)) {
                        c.why = format!("With this value the equation {} is not true.", show_form(e));
                        w = witness(&[(a.clone(), b.clone())], None, None);
                    } else {
                        c.why = format!("No solution of the system has {}.", show_form(&s));
                    }
                }
            }
            if let Form::And(_) = &s {
                if let Some(e) = sys.0.iter().find(|e| {
                    let env: Vec<(Expr, Expr)> = s.atoms().iter().map(|a| (a.0.clone(), a.2.clone())).collect();
                    e.at(&env).truth() == Some(false)
                }) {
                    c.why = format!("These values don't satisfy {}.", show_form(e));
                }
            }
            c.witness = Some(w);
            // the slip may be a one-line one
            if let Cur::Form(Form::Atom(a, Rel::Eq, b)) = &self.cur {
                let p = Form::eq(a, b);
                if let ([x], [y]) = (&p.vars()[..], &s.vars()[..]) {
                    if x == y {
                        let d = compare(&p, &s, x);
                        c.slip = slips::equation(&p, &s, x, &d.lost, &d.gained);
                    }
                }
            }
            c
        } else {
            Check::new(Status::CannotTell, "The system has no solution that I could find.")
        };
        // later lines may rest on this one together with any of the given equations
        if out.status == Status::Breaks {
            let mut next = vec![];
            for e in &sys.0 {
                let eqs = vec![s.clone(), e.clone()];
                if let Form::Atom(..) = &s {
                    if let Some((pts, ok)) = solve_system(&eqs, &sys.1) {
                        if !pts.is_empty() {
                            next.push((eqs, sys.1.clone(), pts, ok));
                        }
                    }
                }
            }
            if !next.is_empty() {
                self.systems = next;
            }
        }
        self.cur = Cur::Form(s);
        out
    }

    // ---------- complex solutions ----------
    fn complex_claim(&mut self, s: Form) -> Check {
        let Cur::Form(p) = self.cur.clone() else {
            self.orig = Some(s.clone());
            self.cur = Cur::Form(s);
            return Check::new(Status::Given, "The starting point.");
        };
        self.cur = Cur::Form(s.clone());
        let v = p.vars();
        // one list of complex numbers after another
        if let [x] = &v[..] {
            let list = |f: &Form| -> Option<Vec<Expr>> { f.atoms().iter().map(|t| if t.0 == x && t.1 == Rel::Eq && !t.2.contains(x) { Some(t.2.clone()) } else { None }).collect() };
            if let (Some(ps), Some(ss)) = (list(&p), list(&s)) {
                if let Some(t) = ss.iter().find(|t| ps.iter().all(|q| complex_equal(q, t).status == Status::Breaks)) {
                    let mut c = Check::new(Status::Breaks, format!("{x} = {} is not one of the values in the line before.", plain(t)));
                    c.witness = Some(witness(&[(x.clone(), t.clone())], None, None));
                    c.invented = vec![plain(t)];
                    return c;
                }
                if let Some(t) = ps.iter().find(|t| ss.iter().all(|q| complex_equal(q, t).status == Status::Breaks)) {
                    let mut c = Check::new(Status::Breaks, "One of the values in the line before is missing here.");
                    c.witness = Some(witness(&[(x.clone(), t.clone())], None, None));
                    c.lost = vec![plain(t)];
                    c.slip = Some(slips::MISSING_SOLUTION);
                    return c;
                }
                let all = |a: &[Expr], b: &[Expr]| a.iter().all(|t| b.iter().any(|q| prove_equal(t, q)));
                if all(&ps, &ss) && all(&ss, &ps) {
                    return Check::new(Status::Follows, "These are the same complex numbers.");
                }
                return Check::new(Status::CannotTell, "I can't settle whether these are the same complex numbers.");
            }
        }
        let ([x], Form::Atom(a, Rel::Eq, b)) = (&v[..], &p) else { return Check::new(Status::CannotTell, "I can't compare complex numbers in this step yet.") };
        let claimed: Vec<Expr> = s.atoms().iter().filter(|t| t.0 == x && t.1 == Rel::Eq && !t.2.contains(x)).map(|t| t.2.clone()).collect();
        if claimed.len() != s.atoms().len() {
            return Check::new(Status::CannotTell, "I can't compare complex numbers in this step yet.");
        }
        let r = minus(a, b);
        for t in &claimed {
            let c = complex_equal(&a.subst_raw(x, t), &b.subst_raw(x, t));
            if c.status == Status::Breaks {
                let mut k = Check::new(Status::Breaks, format!("{x} = {} does not satisfy the line before it: the left is {}, the right is {}.", plain(t), c.witness.as_ref().and_then(|w| w.left.clone()).unwrap_or_default(), c.witness.as_ref().and_then(|w| w.right.clone()).unwrap_or_default()));
                k.witness = c.witness.map(|w| Witness { at: vec![(plain(x), plain(t))], ..w });
                return k;
            }
            if c.status != Status::Follows {
                return Check::new(Status::CannotTell, "I can't settle whether these complex numbers satisfy the line before.");
            }
        }
        match solve::solve(&call("Equal", &[&arith::canon(&r), &Expr::from(0)]), x).filter(|z| z.complete && !z.approx && z.conditions.is_empty()) {
            Some(z) => match z.roots.iter().find(|t| !claimed.iter().any(|c| prove_equal(c, t))) {
                None => Check::new(Status::Follows, "Each value works, and the factors show that there are no others."),
                Some(t) if claimed.iter().all(|c| complex_equal(c, t).status == Status::Breaks) => {
                    let mut c = Check::new(Status::Breaks, "Each value works, but this equation has another solution.");
                    c.lost = vec![plain(t)];
                    c.witness = Some(witness(&[(x.clone(), t.clone())], None, None));
                    c.slip = Some(slips::MISSING_SOLUTION);
                    c
                }
                _ => Check::new(Status::CannotTell, "Each value works, but I can't settle whether any are missing."),
            },
            None => Check::new(Status::Checked, "Each value works. I can't prove that there are no others."),
        }
    }
}

fn mentions_deriv(s: &Stmt, v: &Expr) -> bool {
    let f = |e: &Expr| e.any(&mut |t| t.args_of("Deriv").is_some_and(|a| a[0] == *v));
    match s {
        Stmt::Chain { sides, .. } => sides.iter().any(f),
        Stmt::Claim(g) => g.atoms().iter().any(|a| f(a.0) || f(a.2)),
        _ => false,
    }
}
/// Do the two sides differ by the same nonzero number for every value of the letters?
fn never(a: &Expr, b: &Expr) -> bool {
    gap(a, b).is_some_and(|g| !g.is_zero())
}
fn gap(a: &Expr, b: &Expr) -> Option<Rat> {
    let r = minus(a, b);
    let at = |n: i64| rational(&subst(&r, &r.variables().into_iter().map(|v| (v, Expr::from(n))).collect::<Vec<_>>()));
    let g = [2, 3, 5].into_iter().find_map(at)?;
    if prove_equal(&r, &Expr::rat(g.clone())) { Some(g) } else { None }
}
/// Is `s` one of the alternatives that `p` splits into: a member of a list, a factor of a
/// product, or an absolute value with one sign chosen?
fn is_case(p: &Form, s: &Form) -> bool {
    if let Form::Or(v) = s {
        return v.iter().all(|t| is_case(p, t));
    }
    let Form::Atom(c, r, d) = s else { return false };
    let q = minus(c, d);
    let mut open: Vec<(Expr, Rel)> = match p {
        Form::Atom(a, r, b) => vec![(minus(a, b), *r)],
        Form::Or(v) => v.iter().filter_map(|f| if let Form::Atom(a, r, b) = f { Some((minus(a, b), *r)) } else { None }).collect(),
        _ => return false,
    };
    for _ in 0..3 {
        open = open.into_iter().flat_map(|(e, r)| {
            let mut bars = None;
            e.any(&mut |t| {
                if bars.is_none() && t.head_name() == Some("Abs") {
                    bars = Some(t.clone());
                }
                bars.is_some()
            });
            match bars {
                Some(t) => vec![(e.subst_raw(&t, &t.args()[0]), r), (e.subst_raw(&t, &neg(&t.args()[0])), r)],
                None => vec![(e, r)],
            }
        }).collect();
    }
    open.iter().any(|(e, rel)| ratio(e, &q).is_some_and(|(n, m)| {
        if *rel == Rel::Eq {
            return *r == Rel::Eq && m.variables().is_empty();
        }
        // both are "side - side": the same direction needs a positive factor
        let flip = matches!((rel, r), (Rel::Lt, Rel::Gt) | (Rel::Gt, Rel::Lt) | (Rel::Le, Rel::Ge) | (Rel::Ge, Rel::Le));
        let k = times(&n, &m);
        k.variables().is_empty() && sign(&k).is_some_and(|k| k > 0 && rel == r || k < 0 && flip)
    }))
}
/// Does every inequality in `s` come from one in `p`, up to a constant factor?
fn is_part(p: &Form, s: &Form) -> bool {
    let whole = Form::Or(p.atoms().into_iter().map(|(a, r, b)| Form::Atom(a.clone(), r, b.clone())).collect());
    s.atoms().into_iter().all(|(a, r, b)| is_case(&whole, &Form::Atom(a.clone(), r, b.clone())))
}
/// f(x) = ... first, then statements about derivatives.
fn split_claims(v: &[Form]) -> bool {
    let head = |f: &Form| match f {
        Form::Atom(a, Rel::Eq, _) => a.head_name().map(|h| if h.chars().count() == 1 { 1 } else if matches!(h, "Deriv" | "At") { 2 } else { 0 }).unwrap_or(0),
        _ => 0,
    };
    let k: Vec<i32> = v.iter().map(head).collect();
    k[0] == 1 && k.contains(&2) && !k.contains(&0) && k.windows(2).all(|w| w[0] <= w[1])
}
fn g_excludes(g: &Form, x: &Expr, v: &Expr) -> bool {
    *g != Form::All && holds(g, x, v) == Some(false)
}
/// kn / kd = r / q, proved; both free of common factors.
fn ratio(r: &Expr, q: &Expr) -> Option<(Expr, Expr)> {
    if q.is_int(0) || r.is_int(0) || heavy(r) || heavy(q) {
        return None;
    }
    let k = arith::canon(&times(r, &pow(q, Rat::from(-1))));
    if k.any(&mut |t| t.is_sym("ComplexInfinity") || t.is_sym("Indeterminate")) {
        return None;
    }
    let (n, d) = simplify::numden(&k);
    if !n.is_int(0) && prove_equal(&times(r, &d), &times(q, &n)) { Some((n, d)) } else { None }
}
/// Are the two statements nonzero constant multiples of each other, with nothing that could be
/// undefined on one side only?
fn same_zero_set(p: &Form, s: &Form) -> bool {
    let (Form::Atom(a, Rel::Eq, b), Form::Atom(c, Rel::Eq, d)) = (p, s) else { return false };
    let Some((n, m)) = ratio(&minus(a, b), &minus(c, d)) else { return false };
    let risky = |e: &Expr| e.any(&mut |t| matches!(t.head_name(), Some("Log" | "Sqrt" | "Tan" | "Sec" | "Cot" | "Csc" | "ArcSin" | "ArcCos")) || t.args_of("Power").is_some_and(|q| q[1].as_i64().is_none_or(|n| n < 0) && !q[0].variables().is_empty()));
    let safe = [a, b].iter().any(|e| risky(e)) == [c, d].iter().any(|e| risky(e));
    n.variables().is_empty() && m.variables().is_empty() && safe && sign(&n).is_some_and(|s| s != 0)
}
/// Every power with an odd root of a negative number, read as the real one: (-8)^(2/3) = 4.
fn real_roots(f: &Form) -> RealRoots<'_> {
    RealRoots(f)
}
struct RealRoots<'a>(&'a Form);
impl RealRoots<'_> {
    fn at(&self, env: &[(Expr, Expr)]) -> Form {
        fn go(e: &Expr) -> Expr {
            if e.is_atom() {
                return e.clone();
            }
            let a: Vec<Expr> = e.args().iter().map(go).collect();
            if let (Some("Power"), [b, n]) = (e.head_name(), &a[..]) {
                if let (Some(r), Some(-1)) = (rational(n), if b.variables().is_empty() { sign(b) } else { None }) {
                    if !r.is_int() && !r.den().is_even() {
                        let v = pow(&arith::canon(&neg(b)), r.clone());
                        return if r.num().is_even() { v } else { neg(&v) };
                    }
                }
            }
            e.head_name().map_or(e.clone(), |h| Expr::call(h, a))
        }
        self.0.at(env).map(&mut |e| go(e))
    }
}
/// Two linear expressions whose zeros never meet: proportional except for the constant.
fn parallel(r: &Expr, q: &Expr) -> bool {
    let vars = Form::eq(r, q).vars();
    let row = |e: &Expr| -> Option<(Vec<Rat>, Rat)> {
        let at = |w: Option<&Expr>| rational(&subst(e, &vars.iter().map(|v| (v.clone(), Expr::from((Some(v) == w) as i64))).collect::<Vec<_>>()));
        let c = at(None)?;
        let k: Vec<Rat> = vars.iter().map(|v| at(Some(v)).map(|t| t - c.clone())).collect::<Option<_>>()?;
        let lin = Expr::call("Plus", vars.iter().zip(&k).map(|(v, k)| times(&Expr::rat(k.clone()), v)).chain([Expr::rat(c.clone())]).collect());
        if prove_equal(&lin, e) { Some((k, c)) } else { None }
    };
    let (Some((a, c)), Some((b, d))) = (row(r), row(q)) else { return false };
    let Some(j) = a.iter().position(|t| !t.is_zero()) else { return false };
    let cross = |u: &Rat, v: &Rat| u * &b[j] == v * &a[j];
    !b[j].is_zero() && a.iter().zip(&b).all(|(u, v)| cross(u, v)) && !cross(&c, &d)
}
/// Does some value listed in `s` solve `p`?
fn holds_some(p: &Form, s: &Form, x: &Expr) -> bool {
    s.atoms().iter().any(|(a, _, b)| holds(p, x, if *a == x { b } else { a }) == Some(true))
}
/// Can an extra solution `v` be put down to squaring or to multiplying by something?
fn explained(p: &Form, s: &Form, x: &Expr, v: &Expr) -> bool {
    let residual = |f: &Form| -> Option<Expr> {
        match f {
            Form::Atom(a, Rel::Eq, b) => Some(minus(a, b)),
            Form::Or(g) => {
                let r: Option<Vec<Expr>> = g.iter().map(|t| if let Form::Atom(a, Rel::Eq, b) = t { Some(minus(a, b)) } else { None }).collect();
                r.map(|r| Expr::call("Times", r))
            }
            _ => None,
        }
    };
    // a side of the earlier line has no value there: 1/x, log x, sqrt x
    if p.atoms().iter().any(|(a, _, b)| [a, b].iter().any(|e| defined(&e.subst_raw(x, v)) == Some(false))) {
        return true;
    }
    let (Some(r), Some(q)) = (residual(p), residual(s)) else { return false };
    if arith::canon(&r).contains(x) && ratio(&r, &q).is_some_and(|(n, _)| !n.contains(x)) {
        return true;
    }
    let poly = !r.any(&mut |t| matches!(t.head_name(), Some("Sqrt" | "Abs" | "Log")) || t.args_of("Power").is_some_and(|a| a[1].as_i64().is_none()));
    !poly && decide::zeros(&r, x, 0).is_some_and(|z| z.iter().any(|t| sign(&minus(t, v)) == Some(0)))
}
fn nonzero_text(k: &Expr) -> Option<String> {
    let f = simplify::factor(&arith::canon(k));
    let fs = f.args_of("Times").map_or(vec![f.clone()], |v| v.to_vec());
    let v: Vec<String> = fs.iter().map(|t| t.base_exp().0).filter(|t| !t.variables().is_empty()).map(|t| format!("{} ≠ 0", plain(&t))).collect();
    if v.is_empty() { None } else { Some(v.join(", ")) }
}
fn same_words(p: &Form, s: &Form, x: &Expr) -> &'static str {
    if s.solved(x) && !p.solved(x) {
        "These are exactly the solutions of the line before."
    } else if matches!((p, s), (Form::Atom(_, Rel::Eq, _), Form::Atom(_, Rel::Eq, _))) {
        "This has the same solutions as the line before."
    } else {
        "This says the same as the line before."
    }
}
fn complex_equal(a: &Expr, b: &Expr) -> Check {
    // |3 + 4i| through its parts
    fn modulus(e: &Expr) -> Expr {
        if e.is_atom() {
            return e.clone();
        }
        let v: Vec<Expr> = e.args().iter().map(modulus).collect();
        if let (Some("Abs"), [z]) = (e.head_name(), &v[..]) {
            if let Some((p, q)) = numeric::complex_parts(&arith::canon(z)).filter(|_| z.variables().is_empty()) {
                return arith::canon(&call("Sqrt", &[&Expr::call("Plus", vec![times(&p, &p), times(&q, &q)])]));
            }
        }
        e.head_name().map_or(e.clone(), |h| Expr::call(h, v))
    }
    let (a, b) = (&modulus(a), &modulus(b));
    if a == b || prove_equal(a, b) {
        return Check::new(Status::Follows, "Both sides are the same complex number.");
    }
    if a.variables().is_empty() && b.variables().is_empty() {
        let (a, b) = (arith::canon(a), arith::canon(b));
        if let (Some((p, q)), Some((r, s))) = (numeric::complex_parts(&a), numeric::complex_parts(&b)) {
            let off = |u: &Expr, v: &Expr| defined(u) == Some(true) && defined(v) == Some(true) && sign(&minus(u, v)).is_some_and(|s| s != 0);
            if off(&p, &r) || off(&q, &s) {
                let t = |u: &Expr, v: &Expr| format!("{} + {}i", show(u), show(v)).replace("+ -", "- ");
                let mut c = Check::new(Status::Breaks, format!("The left is {}, the right is {}.", t(&p, &q), t(&r, &s)));
                c.witness = Some(Witness { left: Some(t(&p, &q)), right: Some(t(&r, &s)), ..Default::default() });
                return c;
            }
        }
    }
    Check::new(Status::CannotTell, "I can't settle this step with complex numbers.")
}
/// ∫(f + g) or ∫ f g split up wrongly while integral signs remain.
fn split_slip(f: &Expr, x: &Expr, b: &Expr) -> Option<Slip> {
    let fs: Vec<Expr> = f.args_of("Times")?.iter().filter(|t| t.contains(x)).cloned().collect();
    let count = {
        let mut n = 0;
        b.any(&mut |t| {
            n += (t.head_name() == Some("Integrate")) as usize;
            false
        });
        n
    };
    if fs.len() >= 2 && count >= 2 && b.args_of("Times").is_some() { Some(slips::INTEGRAL_PRODUCT) } else { None }
}
type System = (Vec<Vec<(Expr, Expr)>>, bool);
/// Solutions of a system, each verified, and whether they are proved to be all.
fn solve_system(eqs: &[Form], vars: &[Expr]) -> Option<System> {
    let es: Vec<Expr> = eqs.iter().map(|f| if let Form::Atom(a, Rel::Eq, b) = f { Some(arith::canon(&call("Equal", &[a, b]))) } else { None }).collect::<Option<_>>()?;
    if es.iter().any(heavy) || es.iter().any(|e| e.args_of("Equal").is_none() || vars.iter().any(|x| decide::degree(e, x) > 8)) {
        return None;
    }
    let found = solve::system(&es, vars)?;
    // An empty list would then mean "no solutions", which is the opposite of the truth.
    if found.everywhere {
        return None;
    }
    let mut out = vec![];
    for s in found.list {
        let pt: Vec<(Expr, Expr)> = s.iter().map(|r| (r.args()[0].clone(), r.args()[1].clone())).collect();
        if pt.len() != vars.len() || pt.iter().any(|(_, v)| !v.variables().is_empty()) {
            return None;
        }
        if pt.iter().any(|(_, v)| has_imaginary(v)) {
            continue;
        }
        if eqs.iter().all(|e| e.at(&pt).truth() == Some(true)) {
            out.push(pt);
        } else {
            return None;
        }
    }
    // complete when the equations are linear with an invertible matrix
    let row = |e: &Expr| -> Option<Vec<Rat>> {
        let r = minus(&e.args()[0], &e.args()[1]);
        let zero: Vec<(Expr, Expr)> = vars.iter().map(|v| (v.clone(), Expr::from(0))).collect();
        let c0 = rational(&subst(&r, &zero))?;
        let mut row = vec![];
        for v in vars {
            let one: Vec<(Expr, Expr)> = vars.iter().map(|w| (w.clone(), Expr::from((w == v) as i64))).collect();
            row.push(rational(&subst(&r, &one))? - c0.clone());
        }
        let lin = Expr::call("Plus", vars.iter().zip(&row).map(|(v, k)| times(&Expr::rat(k.clone()), v)).chain([Expr::rat(c0)]).collect());
        if prove_equal(&lin, &r) { Some(row) } else { None }
    };
    let rows: Option<Vec<Vec<Rat>>> = es.iter().map(row).collect();
    let full = rows.is_some_and(|m| rank(m) == vars.len());
    if !full {
        if let Some(all) = by_substitution(eqs, &es, vars) {
            return Some((all, true));
        }
    }
    if out.is_empty() {
        return Some((out, false));
    }
    Some((out, full))
}
/// Two unknowns, one equation linear in one of them: every real solution comes from a zero of
/// what is left after substituting, and `zeros` lists all of those.
fn by_substitution(eqs: &[Form], es: &[Expr], vars: &[Expr]) -> Option<Vec<Vec<(Expr, Expr)>>> {
    let [x, y] = vars else { return None };
    for (k, e) in es.iter().enumerate() {
        let r = arith::canon(&minus(&e.args()[0], &e.args()[1]));
        for (u, v) in [(x, y), (y, x)] {
            let Some((a, b)) = simplify::linear(&r, u) else { continue };
            if !a.variables().is_empty() || sign(&a).is_none_or(|s| s == 0) || !prove_equal(&Expr::call("Plus", vec![times(&a, u), b.clone()]), &r) {
                continue;
            }
            let f = arith::canon(&times(&neg(&b), &pow(&a, Rat::from(-1))));
            let j = (0..es.len()).find(|j| *j != k)?;
            let g = arith::canon(&minus(&es[j].args()[0], &es[j].args()[1]).subst_raw(u, &f));
            if g.is_int(0) || !g.contains(v) {
                continue;
            }
            let Some(z) = decide::zeros(&g, v, 0) else { continue };
            let mut out: Vec<Vec<(Expr, Expr)>> = vec![];
            for t in z {
                let w = simplify::simplify(&arith::canon(&f.subst_raw(v, &t)));
                let pt = if u == x { vec![(u.clone(), w), (v.clone(), t)] } else { vec![(v.clone(), t), (u.clone(), w)] };
                let truth: Option<Vec<bool>> = eqs.iter().map(|e| e.at(&pt).truth()).collect();
                if truth?.iter().all(|t| *t) {
                    out.push(pt);
                }
            }
            return Some(out);
        }
    }
    None
}
fn rank(mut m: Vec<Vec<Rat>>) -> usize {
    let (mut r, cols) = (0, m.first().map_or(0, |v| v.len()));
    for c in 0..cols {
        let Some(k) = (r..m.len()).find(|&k| !m[k][c].is_zero()) else { continue };
        m.swap(r, k);
        for i in 0..m.len() {
            if i != r && !m[i][c].is_zero() {
                let q = &m[i][c] / &m[r][c];
                for j in 0..cols {
                    let t = &m[r][j] * &q;
                    m[i][j] = &m[i][j] - &t;
                }
            }
        }
        r += 1;
    }
    r
}
