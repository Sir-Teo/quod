//! Questions as people type them, put to a kernel: plain English through the old reader, bare equations, units, `%`, and
//! what is said in words beside a value.
use quod_check as check;
use quod_engine::arith::canon;
use quod_engine::answer::{no_answer, places, short, title};
use quod_engine::conditions::conditions;
use quod_engine::natural::{assigned, interpret, main_var, named, remarks, Request};
pub use quod_engine::natural::wants_steps;
use quod_expr::{sym, Expr, Node, Sym};
use quod_kernel::{Grade, Kernel, Kind, Record, Why};
use quod_num::work::{within, Limits};
use quod_num::Rat;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// The seconds that one question may take. Whoever works in a notebook can allow more.
static PATIENCE: AtomicU32 = AtomicU32::new(10);
pub fn allow(seconds: u32) {
    PATIENCE.store(seconds.clamp(1, 3600), Relaxed);
}
/// What one question may cost, from now on: ten seconds or what was allowed, and a gigabyte.
pub fn limits() -> Limits {
    let s = PATIENCE.load(Relaxed);
    Limits { units: Some(300_000_000 * s as u64), bytes: Some(1 << 30), late: quod_num::work::after(s as f64), ..Default::default() }
}
/// When the last thing has to be done that is said about an answer, given that the question begins now: one clock for the
/// decimal, the picture and the related questions together.
fn last() -> Late {
    quod_num::work::after(PATIENCE.load(Relaxed) as f64 + 2.0)
}
type Late = Option<std::sync::Arc<dyn Fn() -> bool + Send + Sync>>;

pub struct Reply {
    pub title: String,
    pub question: Expr,
    /// Read best as words, where there are any.
    pub words: Option<String>,
    pub result: Option<Expr>,
    /// The value itself, where what is shown is rounded or put in words.
    pub value: Option<Expr>,
    pub decimal: Option<Expr>,
    /// Is the decimal the value itself, and not rounded?
    pub ends: bool,
    pub grade: Grade,
    /// What the grade rests on, in a sentence.
    pub reason: String,
    pub conditions: Vec<Expr>,
    pub notes: Vec<String>,
    /// What `Print` was given.
    pub printed: Vec<String>,
    /// What the kernel said, unless the question was answered without it.
    pub record: Option<Record>,
    /// Where the figures come from, if a reader and not the kernel took them there.
    pub sources: Vec<String>,
    late: Late,
}
impl Reply {
    pub fn new(title: &str, question: &Expr, grade: Grade) -> Reply {
        Reply { title: title.into(), question: question.clone(), words: None, result: None, value: None, decimal: None, ends: false, grade, reason: String::new(), conditions: vec![], notes: vec![], printed: vec![], record: None, sources: vec![], late: last() }
    }
    /// Every source once, as a line of text.
    pub fn sources(&self) -> Vec<String> {
        self.record.iter().flat_map(|r| r.sources()).map(|s| s.to_string()).chain(self.sources.iter().cloned()).collect()
    }
    /// `f` within what is left of the time for this question, and within `units`. `None`: it was not done in time.
    pub(crate) fn beside<T>(&self, units: u64, f: impl FnOnce() -> T) -> Option<T> {
        let ran = within(Limits { units: Some(units), late: self.late.clone(), ..Default::default() }, f);
        Some(ran.value).filter(|_| ran.why.is_none())
    }
    pub fn shown(&self) -> String {
        self.words.clone().or(self.result.as_ref().map(|r| r.to_string())).unwrap_or_default()
    }
}
pub fn name(g: Grade) -> &'static str {
    match g {
        Grade::Proved => "proved",
        Grade::Exact => "exact",
        Grade::Certified => "certified",
        Grade::Sourced => "sourced",
        Grade::Checked => "checked",
        Grade::Unverified => "unverified",
        _ => "none",
    }
}
/// `?Plot`, `<<file` and names such as `$Context` are the language and nothing that school or plain English writes.
fn language(src: &str) -> Option<Expr> {
    let mut before = ' ';
    let dollar = src.chars().zip(src.chars().skip(1)).any(|(c, next)| {
        let is = c == '$' && next.is_ascii_uppercase() && !before.is_alphanumeric();
        before = c;
        is
    });
    let s = src.trim_start();
    if dollar || s.starts_with("<<") || s.strip_prefix('?').is_some_and(|r| r.starts_with(|c: char| c.is_alphabetic() || c == '$')) { quod_expr::parse(src).ok() } else { None }
}
/// `rent = 900` gives a word a value, `x = 3; x^2` is a small program, and where a word has a value a line with it is in
/// the language. A letter alone is left to school notation, in which `x = 3` is an equation.
fn program(k: &Kernel, src: &str) -> Option<Result<Expr, String>> {
    let src = src.trim();
    let word = |n: &str| n.chars().count() > 1 && !n.starts_with(|c: char| c.is_ascii_digit());
    let set = |t: &str| assigned(t.trim()).is_some();
    if let Some((first, last)) = src.split_once(';').and_then(|_| Some((src.split(';').next()?, src.split(';').next_back()?))) {
        return if set(first) && !set(last) { quod_expr::parse(src).ok().map(Ok) } else { None };
    }
    let valued = |t: &str| t.split(|c: char| !c.is_alphanumeric()).any(|w| word(w) && k.valued(Sym::new(w)));
    let free = |n: &str| !k.knows(Sym::new(n)) || k.valued(Sym::new(n));
    // `r = 3 > 2` and `a = b = 3` name what stands on the right, even with a letter: as an equation they would say nothing
    if let Some((n, v)) = assigned(src).filter(|a| free(a.0) && a.1.contains(['=', '<', '>'])) {
        let plain = || quod_expr::parse(v).map_err(|e| e.msg);
        let value = match interpret(v) {
            _ if assigned(v).is_some() => program(k, v).unwrap_or_else(plain),
            Ok(Request::Math(e)) if !valued(v) => Ok(e),
            _ => plain(),
        };
        return Some(value.map(|v| Expr::call("Set", vec![Expr::sym(n), v])));
    }
    match named(src) {
        Some((n, v)) if word(n) && free(n) => {
            let value = if valued(v) { quod_expr::parse(v).map_err(|e| e.msg) } else {
                match interpret(v) {
                    Ok(Request::Math(e)) => Ok(e),
                    Ok(Request::Quantity(c)) => Ok(quantity(&c.value, &c.unit)),
                    Ok(_) => return None,
                    Err(m) => Err(m),
                }
            };
            Some(value.map(|v| Expr::call("Set", vec![Expr::sym(n), v])))
        }
        _ if valued(src) && !sentence(k, src) => quod_expr::parse(src).ok().map(Ok),
        _ => None,
    }
}
/// Two words side by side, and one of them has no value: "a room at 20 c" is said to somebody, also after `room = 20`, and no
/// product of its words.
fn sentence(k: &Kernel, src: &str) -> bool {
    let plain: String = src.split('"').step_by(2).collect::<Vec<_>>().join("\"");
    let word = |w: &str| w.chars().count() > 1 && w.chars().all(char::is_alphabetic);
    let v: Vec<&str> = plain.split_whitespace().collect();
    v.windows(2).any(|p| word(p[0]) && word(p[1]) && !p.iter().all(|w| k.knows(Sym::new(w))))
}
/// The decimal of an answer that is there already may cost a second or two, and no more: a product of thousands of sines is so
/// close to 0 that finding its first digit takes minutes.
pub fn decimals(v: &Expr, n: usize) -> Option<Expr> {
    let lim = Limits { units: Some(300_000_000), late: quod_num::work::after(2.0), ..Default::default() };
    quod_num::work::within(lim, || quod_engine::numeric::digits(v, n)).value
}
/// Is this a formula, or a sentence that this reader knows? Whether there is an answer is another matter.
pub fn reads(src: &str) -> bool {
    language(src).is_some() || interpret(src).is_ok()
}
pub fn reply(k: &mut Kernel, src: &str) -> Result<Reply, String> {
    let request = match language(src).map(Ok).or_else(|| program(k, src)) {
        Some(e) => Request::Math(e?),
        None => interpret(src)?,
    };
    match request {
        Request::Math(e) => {
            let mut r = expression(k, &measured(src, &recall(k, &e)?))?;
            for n in remarks(src) {
                if !r.notes.contains(&n) {
                    r.notes.push(n);
                }
            }
            Ok(r)
        }
        Request::Convert(v, a, b) => convert(k, &v, &a, &b),
        Request::Quantity(c) => {
            let e = quantity(&c.value, &c.unit);
            let mut r = Reply::new("Unit calculation", &e, Grade::Exact);
            // A letter with a unit is no unknown, so it keeps its value for the lines that follow
            let is = named(src).filter(|(n, _)| k.answer(&Expr::call("Set", vec![Expr::sym(n), e.clone()]), limits()).value().is_ok()).map_or(String::new(), |(n, _)| format!("{n} is "));
            r.words = Some(format!("{is}{} {}", short(&c.value), c.unit).trim().into());
            r.result = Some(Expr::rat(c.value.clone()));
            let numbers = src.split(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | ',')).filter(|w| !w.is_empty()).count();
            r.reason = BY_LAW.into();
            if numbers < 2 && ![" in ", " to ", " into ", " as "].iter().any(|w| src.contains(w)) {
                (r.grade, r.reason) = (Grade::NoClaim, String::new());
            }
            if c.si.1 != c.unit && !c.si.1.is_empty() {
                r.notes.push(format!("In SI base units: {} {}.", short(&c.si.0), c.si.1));
            }
            r.notes.extend(c.notes);
            Ok(r)
        }
        Request::Constant(n, to) => {
            let c = Expr::call("PhysicalConstant", vec![Expr::str(n)]);
            let rec = k.answer(&c, limits());
            let v = rec.value().map_err(|r| r.text.clone())?.clone();
            let [q, u] = v.args() else { return Err("I don't know that constant".into()) };
            let (Some(q), Some(u)) = (q.as_rat(), u.as_str()) else { return Err("I don't know that constant".into()) };
            let mut r = match to {
                Some(to) => convert(k, &q, u, &to)?,
                None => {
                    let mut r = Reply::new("Physical constant", &c, rec.grade());
                    r.result = Some(Expr::rat(q.clone()));
                    r.words = Some(format!("{} {u}", short(&q)));
                    r.reason = BY_LAW.into();
                    r
                }
            };
            r.notes.extend(rec.notes().iter().cloned());
            r.record = Some(rec);
            Ok(r)
        }
    }
}
fn quantity(v: &Rat, u: &str) -> Expr {
    Expr::call("Quantity", vec![Expr::rat(v.clone()), Expr::str(u)])
}
fn convert(k: &mut Kernel, v: &Rat, a: &str, b: &str) -> Result<Reply, String> {
    let e = Expr::call("UnitConvert", vec![quantity(v, a), Expr::str(b)]);
    let rec = k.answer(&e, limits());
    let q = rec.value().map_err(|r| r.text.clone())?.clone();
    let [w, to] = q.args() else { return Err("I don't know one of those units".into()) };
    let w = w.as_rat().ok_or("I don't know one of those units")?;
    let mut r = Reply::new("Unit conversion", &e, rec.grade());
    // The names of units that were typed are shown in full.
    let from = quod_engine::units::convert(v, a, b).and_then(|c| c.ok()).map_or(a.to_string(), |c| c.from.to_string());
    let shown = |v: &Rat| quod_expr::powers(&short(v));
    let digits = short(&w);
    let (m, up) = digits.split_once("*^").unwrap_or((&digits, "0"));
    let whole = Rat::parse(m).zip(up.parse().ok()).is_some_and(|(m, up)| &m * &Rat::from(10).pow(up) == w);
    r.words = Some(format!("{} {from} {} {} {}", shown(v), if whole { "=" } else { "≈" }, shown(&w), to.as_str().unwrap_or(b)));
    r.result = Some(Expr::rat(w));
    r.reason = BY_LAW.into();
    r.notes = rec.notes().to_vec();
    r.record = Some(rec);
    Ok(r)
}
/// `%`, `%%` and `%3` by the results they stand for.
fn recall(k: &Kernel, e: &Expr) -> Result<Expr, String> {
    let out = Expr::sym("Out");
    if !e.contains(&out) {
        return Ok(e.clone());
    }
    let mut bad = false;
    let mut n = 0;
    while k.out(n).is_some() {
        n += 1;
    }
    let find = |t: &Expr| {
        let i = match t.args_of("Out")? {
            [] => -1,
            [i] => i.as_i64()?,
            _ => return None,
        };
        let at = if i < 0 { n as i64 + i } else { i - 1 };
        usize::try_from(at).ok().and_then(|at| k.out(at)).map(|v| v.expr().clone())
    };
    let r = e.rebuild_with(&find, &mut |t| {
        bad |= t.head_name() == Some("Out");
        t
    });
    if bad { Err("There is no such earlier result".into()) } else { Ok(r) }
}
/// In a formula 0.5 is one half. But who asks whether Pi == 3.141592653589793 asks about the digits, so in a comparison of
/// numbers a decimal is what it is in the language: a number of which so many digits are known.
fn measured(src: &str, e: &Expr) -> Expr {
    if !matches!(e.head_name(), Some("Equal" | "Unequal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual")) || !e.variables().is_empty() {
        return e.clone();
    }
    let typed = src.split(|c: char| !c.is_ascii_digit() && c != '.').filter(|w| w.contains('.') && w.len() > 1);
    let typed: Vec<(Expr, Expr)> = typed.filter_map(|w| Some((Expr::rat(Rat::parse(w)?), quod_expr::parse(w).ok()?))).collect();
    e.rebuild_with(&|t| typed.iter().find(|(r, _)| t == r).map(|(_, d)| d.clone()), &mut |t| t)
}
/// Sentences that are the answer and not a remark about it.
fn headline(s: &str) -> bool {
    ["There are no solutions", "There are no real solutions", "No real solutions were found", "True wherever", "The limit does not exist", "This sum diverges", "No solution of the equation"].iter().any(|p| s.starts_with(p))
}
/// Functions whose remarks may be the answer.
const SEARCHES: &[&str] = &["Solve", "NSolve", "Roots", "Reduce", "Limit", "Sum", "Integrate", "DSolve"];
/// Is there a function in the question that means nothing here? What became of the rest is no answer then.
fn unknown(k: &Kernel, e: &Expr) -> bool {
    let mut names = vec![];
    e.visit(&mut |t| {
        names.extend(t.head_sym().filter(|s| s.name().starts_with(|c: char| c.is_ascii_uppercase()) && s.name().len() > 1));
        // The numbers of an array have no names, and a photograph has millions of them
        t.head_name() != Some("NumericArray")
    });
    names.into_iter().any(|s| !k.knows(s))
}
/// The question again, or for a search for another form, what it was given.
fn restated(h: &str, e: &Expr, v: &Expr) -> bool {
    let e = if matches!(h, "N" | "Simplify" | "FullSimplify" | "Expand" | "Factor" | "Together" | "Cancel" | "Apart" | "TrigExpand" | "TrigReduce" | "TrigFactor") { &e.args()[0] } else { e };
    // The order of terms and the way quotients are written are no news.
    let letters = |e: &Expr| {
        let mut b = e.to_string().into_bytes();
        b.sort_unstable();
        b
    };
    !v.is_atom() && e.size().abs_diff(v.size()) < 1000 && letters(e) == letters(v) && canon(e) == canon(v)
}
/// What a grade rests on, where the test of the answer has not said it itself.
pub fn reason(r: &Record) -> String {
    let machine = || r.value().is_ok_and(|v| v.flags() & quod_expr::flag::INEXACT != 0);
    r.because().map_or_else(|| match r.grade() {
        Grade::Proved => "The checker proved it, whatever way it was found",
        Grade::Exact => "Worked out exactly, by rules that always hold or hold under the conditions named here",
        Grade::Certified if machine() => "Rigorous bounds guarantee every digit",
        Grade::Certified => "It follows from exact steps and rigorous bounds",
        Grade::Sourced => "It follows from the source named below",
        Grade::Checked if machine() => "Worked out with machine numbers, which have about 15 digits",
        // Only the areas work with quantities, and they say so themselves
        Grade::Checked if r.value().is_ok_and(|v| v.any(&mut |t| t.head_name() == Some("Quantity"))) => "Worked out by one method, and no person has read over the formula behind it yet",
        Grade::Checked => "An independent test with numbers agrees; that is not a proof",
        Grade::Unverified => "One method gave this and nothing has confirmed it",
        _ => "",
    }, |s| s).into()
}
const NO_VALUE: &str = "There is no value that could be tested";
const BY_LAW: &str = "Exact arithmetic with the legal definitions of the units";
/// An expression that is already understood.
pub fn expression(k: &mut Kernel, e: &Expr) -> Result<Reply, String> {
    let h = e.head_name().unwrap_or("");
    if matches!(h, "Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual") && e.len() == 2 && !e.variables().is_empty() {
        let mut side = k.fork();
        if !e.variables().iter().any(|v| side.answer(v, limits()).value().is_ok_and(|w| w != v)) {
            return equation(k, h, e);
        }
    }
    let late = last();
    let mut rec = k.answer(e, limits());
    let mut r = Reply { late: late.clone(), ..Reply::new(title(h), e, rec.grade()) };
    (r.notes, r.printed, r.reason) = (rec.notes().to_vec(), rec.printed().to_vec(), reason(&rec));
    let v = match rec.value() {
        Ok(v) => v.clone(),
        Err(why) if why.kind == Kind::Undefined => {
            // This says why there is no answer, and is none
            r.words = Some(why.text.clone());
            (r.grade, r.reason) = (Grade::NoClaim, String::new());
            r.record = Some(rec);
            return Ok(r);
        }
        Err(why) => return Err(why.text.clone()),
    };
    r.conditions = rec.conditions().iter().map(|c| c.pred.clone()).collect();
    // The answer is there. What is said about it has to come soon as well, or the answer is shown as it is.
    let bare = Reply { late: late.clone(), result: Some(v.clone()), value: Some(v.clone()), conditions: r.conditions.clone(), notes: r.notes.clone(), printed: r.printed.clone(), reason: r.reason.clone(), ..Reply::new(&r.title, e, r.grade) };
    let ran = within(Limits { late, ..Default::default() }, || dressed(k, h, e, v, &mut rec, r));
    let mut r = if ran.why.is_none() { ran.value? } else { Reply { grade: rec.grade(), reason: reason(&rec), ..bare } };
    r.result = r.result.map(|v| k.brief(&v));
    r.record = Some(rec);
    Ok(r)
}
/// The value `v` of `e` as people want to see it.
fn dressed(k: &mut Kernel, h: &str, e: &Expr, v: Expr, rec: &mut Record, mut r: Reply) -> Result<Reply, String> {
    if matches!(r.grade, Grade::Exact | Grade::Certified) && !h.is_empty() && v.leaves() < 2000 && !crate::beside::defines(e) {
        let args = crate::beside::arguments(k, e);
        let own = args.iter().zip(e.args()).any(|(a, b)| canon(b) != *a);
        let asked = if own { e.with_args(args.clone()) } else { e.clone() };
        // What the session worked out before the checker saw it is not proved by a claim about the rest.
        if let Some((p, why, when)) = crate::old::confirm(&asked, &args, &v)?.filter(|_| !own) {
            rec.settle(p, why);
            (r.grade, r.reason) = (rec.grade(), reason(rec));
            r.conditions.extend(when.into_iter().filter(|c| !r.conditions.contains(c)).collect::<Vec<_>>());
        }
    }
    if let Some(k) = r.notes.iter().position(|n| headline(n)).filter(|_| SEARCHES.contains(&h)) {
        r.words = Some(r.notes.remove(k));
        r.notes.retain(|n| !headline(n));
        // "There are no real solutions" says already what kind of number is meant.
        if r.words.as_ref().is_some_and(|w| w.contains("real solutions")) {
            r.conditions.retain(|c| !c.args_of("Element").is_some_and(|a| a[1].is_sym("Reals")));
        }
    }
    r.value = Some(v.clone());
    let v = with_i(k, &v).unwrap_or(v);
    if v == Expr::null() {
        r.words = Some(if r.printed.is_empty() { "Done".into() } else { r.printed.join("\n") });
        r.grade = Grade::NoClaim;
    } else if h == "Plot" && v.head_name() == Some("Graphics") {
        // The picture is shown beside the words, and its points are nothing to read.
        r.reason = if r.notes.is_empty() { String::new() } else { r.notes.remove(0) };
        r.grade = Grade::NoClaim;
    } else if (rec.grade() == Grade::NoClaim || unknown(k, e)) && v.any(&mut |t| t.head_name() == Some(h)) && operation(h) {
        // A note says which function is not known, if that is why.
        r.words = Some(match no_answer(h) {
            w if !w.starts_with("This stayed") => w,
            _ if unknown(k, e) => "This stays as it is written.".into(),
            _ => format!("{h} found no answer to this question."),
        });
        r.grade = Grade::NoClaim;
    } else if unknown(k, e) || unknown(k, &v) || restated(h, e, &v) {
        r.grade = Grade::NoClaim;
        if quod_engine::answer::readable(e) {
            r.title = "Expression".into();
        }
        present(k, &mut r, h, e, v);
    } else if h == "Sum" && (endless(&v) || v.is_sym("Indeterminate")) {
        r.words.get_or_insert(if v.is(sym::INFINITY) { "The series diverges to infinity" } else if endless(&v) { "The series diverges to minus infinity" } else if e.any(&mut |t| t.is(sym::INFINITY)) { "The series diverges, so it has no sum" } else { "One of the terms has no value, so the sum has none" }.into());
        r.result = Some(v);
    // $RecursionLimit is infinite, and nothing went wrong with that
    } else if endless(&v) && e.as_sym().is_none() && !operation(h) && !e.any(&mut |t| t.is(sym::INFINITY)) {
        r.words = Some(format!("Undefined: there is no such number. Close to it, the values go to {v}"));
        (r.grade, r.reason) = (Grade::Unverified, NO_VALUE.into());
        r.result = Some(v);
    } else if rec.lost().is_some_and(|w| w != Why::Rewrite) {
        r.words = Some("This was worked out under a condition that does not hold here, so it says nothing about this case".into());
        (r.grade, r.result) = (Grade::NoClaim, Some(v));
    } else if (v.is_sym("ComplexInfinity") || v.is_sym("Indeterminate")) && h != "Limit" {
        r.words = Some("Undefined: this divides by zero or has no single value".into());
        (r.grade, r.reason) = (Grade::Unverified, NO_VALUE.into());
        r.result = Some(v);
    } else {
        present(k, &mut r, h, e, v);
    }
    if !rec.complete() {
        r.notes.push("There may be other solutions.".into());
    }
    if r.grade == Grade::NoClaim && h != "Plot" {
        r.reason.clear();
    }
    Ok(r)
}
/// `(-1)^(1/3)` as `1/2 + I Sqrt[3]/2`, which is how people write it.
fn with_i(k: &Kernel, v: &Expr) -> Option<Expr> {
    if v.leaves() > 200 || !v.any(&mut |t| matches!(t.args_if(sym::POWER), Some([b, n]) if b.is_int(-1) && n.as_int().is_none())) {
        return None;
    }
    let w = v.rebuild_with(&|_| None, &mut |t| match t.args_if(sym::POWER) {
        Some([b, n]) if b.is_int(-1) && n.as_rat().is_some() => {
            let r = k.fork().answer(&Expr::call("ComplexExpand", vec![t.clone()]), limits());
            r.value().ok().filter(|w| !w.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos")))).cloned().unwrap_or(t)
        }
        _ => t,
    });
    let w = k.fork().answer(&w, limits()).value().ok()?.clone();
    Some(w).filter(|w| !w.any(&mut |t| matches!(t.args_if(sym::POWER), Some([b, _]) if b.is_int(-1))) && w.leaves() < 3 * v.leaves() + 12)
}
/// Plus or minus infinity.
fn endless(v: &Expr) -> bool {
    v.is(sym::INFINITY) || quod_engine::arith::is_neg_infinity(v)
}
/// Is a call of this left standing no answer at all?
fn operation(h: &str) -> bool {
    quod_engine::names::is_unevaluated(&Expr::call(h, vec![]))
}
/// What the unknowns of `Reduce[statement, x, Integers]` are, in words.
pub fn kind_of_number(e: &Expr) -> &'static str {
    match e.args().get(2).and_then(|d| d.as_sym()).map(|d| d.name()) {
        Some("Integers") => "whole numbers",
        Some("Complexes") => "complex numbers",
        Some("Rationals") => "fractions",
        _ => "real numbers",
    }
}
/// Does the statement speak of an unknown number? `Sum[1/k, {k, 1, 9}] > 2` does not, and is just true or false.
fn open(e: &Expr) -> bool {
    let mut bound = vec![];
    e.visit(&mut |t| {
        bound.extend(t.args().iter().skip(1).filter_map(|r| r.args_of("List").filter(|r| r.len() > 1)?.first().cloned()));
        true
    });
    e.variables().iter().any(|x| !bound.contains(x))
}
fn present(k: &Kernel, r: &mut Reply, h: &str, e: &Expr, v: Expr) {
    if matches!(v.head_name(), Some("FullForm" | "InputForm" | "OutputForm" | "TeXForm" | "BaseForm" | "StandardForm" | "TraditionalForm" | "Short" | "Defer")) {
        r.words = Some(quod_expr::plain(&v));
    }
    if h == "FunctionDomain" && v.is_sym("True") {
        r.words = Some("All real numbers".into());
    }
    if h == "Reduce" && (v.is_sym("True") || v.is_sym("False")) && e.args().first().is_some_and(open) {
        r.words = Some(format!("{} {}{}", if v.is_sym("True") { "True for all" } else { "No" }, kind_of_number(e), if v.is_sym("True") { "" } else { " satisfy it" }));
    }
    if h == "Integrate" && e.args().get(1).is_some_and(|x| x.as_sym().is_some()) {
        r.notes.push("Add any constant to get every antiderivative.".into());
    }
    if r.words.as_ref().is_some_and(|w| w.starts_with("True wherever")) {
        r.result = Some(Expr::bool(true));
        return;
    }
    // A rounded value is a decimal, not a fraction.
    let rounding = e.any(&mut |t| matches!(t.head_name(), Some("Round" | "Floor" | "Ceiling")));
    if let Some((q, n)) = v.as_rat().filter(|q| rounding && !q.is_int()).and_then(|q| places(&q).map(|n| (q, n))) {
        r.title = "Rounded value".into();
        r.result = Some(Expr::dec(q, n));
        return;
    }
    let decimal = |v: &Expr| v.any(&mut |t| matches!(t.node(), Node::Real(_) | Node::Dec(..)));
    if v.variables().is_empty() && !decimal(&v) && !matches!(v.node(), Node::Int(_) | Node::Str(_)) && !v.is_list() {
        // A number that is not found soon has thousands of factors or cannot be told from 0.
        let n = Expr::fn2(sym::N, v.clone(), Expr::from(20));
        let found = r.beside(200_000_000, || k.fork().answer(&n, limits()).value().ok().cloned()).flatten().filter(|d| matches!(d.node(), Node::Dec(..)));
        // 1/4 is 0.25, and its other digits are all 0
        let whole = v.as_rat().and_then(|q| places(&q).filter(|n| *n <= 20).map(|n| Expr::dec(q, n)));
        r.ends = found.is_some() && whole.is_some();
        r.decimal = whole.filter(|_| r.ends).or(found);
    }
    r.result = Some(v);
}
/// A bare equation asks "is this always true?", or "for which x?", or is the name of a graph.
fn equation(k: &mut Kernel, h: &str, e: &Expr) -> Result<Reply, String> {
    let (a, b) = (&e.args()[0], &e.args()[1]);
    if let Some(p) = if h == "Equal" { check::equal(a, b) } else { None } {
        let mut r = Reply::new("Identity", e, if p.is_trivial() { Grade::NoClaim } else { Grade::Proved });
        r.words = Some("True wherever both sides are defined".into());
        r.result = Some(Expr::bool(true));
        r.conditions = conditions(&[a, b]);
        r.conditions.extend(p.conditions().iter().filter(|c| !r.conditions.contains(c)).cloned().collect::<Vec<_>>());
        r.reason = if p.is_trivial() { "Both sides are the same expression" } else { "The checker proved that both sides are equal" }.into();
        // The two sides are different to look at, so the equation stays as it is; that their difference is 0 can be kept.
        let mut rec = k.answer(&Expr::call("Simplify", vec![e.clone()]), limits());
        if rec.value().is_ok_and(|v| v.is(sym::TRUE)) {
            rec.settle(p, r.reason.clone());
            r.record = Some(rec);
        }
        return Ok(r);
    }
    if h == "Equal" && a.is_sym("y") && !b.contains(a) && b.variables().len() == 1 {
        let mut r = Reply::new("Function", e, Grade::NoClaim);
        r.result = Some(e.clone());
        return Ok(r);
    }
    let x = main_var(e).ok_or("This has no unknown to solve for")?;
    expression(k, &Expr::call(if h == "Equal" { "Solve" } else { "Reduce" }, vec![e.clone(), x]))
}
/// `-1 < x < 1` as its two halves, `x - 1 != 0` as `x != 1`, and `x^2 - 1 != 0` as `x != 1` and `x != -1`, where all roots are fractions.
fn solved(c: &Expr) -> Vec<Expr> {
    let same = || vec![c.clone()];
    if let (Some(h @ (sym::LESS | sym::LESS_EQUAL | sym::GREATER | sym::GREATER_EQUAL)), [a, x, b]) = (c.head_sym(), c.args()) {
        return [Expr::fn2(h, a.clone(), x.clone()), Expr::fn2(h, x.clone(), b.clone())].iter().flat_map(solved).collect();
    }
    let ([a, b], [x], Some(h)) = (c.args(), &c.variables()[..], c.head_sym()) else { return same() };
    if a == x && b.is_number() || !matches!(h, sym::LESS | sym::LESS_EQUAL | sym::GREATER | sym::GREATER_EQUAL | sym::UNEQUAL) {
        return same();
    }
    let Some(k) = quod_engine::simplify::coeffs(&quod_engine::arith::sub(a, b), x) else { return same() };
    let Some(k) = k.iter().map(|k| k.as_rat()).collect::<Option<Vec<Rat>>>() else { return same() };
    if let [c, k] = &k[..] {
        let turned = match h {
            _ if !k.is_neg() => h,
            sym::LESS => sym::GREATER,
            sym::LESS_EQUAL => sym::GREATER_EQUAL,
            sym::GREATER => sym::LESS,
            sym::GREATER_EQUAL => sym::LESS_EQUAL,
            _ => h,
        };
        return vec![Expr::fn2(turned, x.clone(), Expr::rat(-(c / k)))];
    }
    let roots = quod_engine::conditions::tidy_condition(c);
    let plain = h == sym::UNEQUAL && roots.len() + 1 == k.len() && roots.iter().all(|r| matches!(r.args_if(sym::UNEQUAL), Some([y, v]) if y == x && v.as_rat().is_some()));
    if plain { roots } else { same() }
}
/// The conditions as a reader wants them: what is said about one thing stands together, two bounds are one statement, and
/// what follows from another condition is not said, nor that a number other than 0 is not 0. Nothing else is left out.
pub fn grouped(all: &[Expr]) -> Vec<Expr> {
    /// `10.5 != 0` and `Quantity[4, "m"] != 0`, once a name in it got its value.
    fn plain(c: &Expr) -> bool {
        let Some([a, b]) = c.args_if(sym::UNEQUAL) else { return false };
        let v = a.args_of("Quantity").filter(|q| q.len() == 2).map_or(a, |q| &q[0]);
        b.is_int(0) && (v.as_rat().is_some_and(|v| !v.is_zero()) || v.as_real().is_some_and(|v| v != 0.0 && v.is_finite()))
    }
    let all: Vec<Expr> = all.iter().filter(|c| !plain(c)).flat_map(solved).collect();
    /// The thing, the relation as if the thing stood on its left, and the number on the other side.
    fn bound(c: &Expr) -> Option<(Expr, Sym, Rat)> {
        let ([a, b], h) = (c.args(), c.head_sym()?) else { return None };
        let turned = match h {
            sym::LESS => sym::GREATER,
            sym::LESS_EQUAL => sym::GREATER_EQUAL,
            sym::GREATER => sym::LESS,
            sym::GREATER_EQUAL => sym::LESS_EQUAL,
            sym::UNEQUAL => h,
            _ => return None,
        };
        let (x, h, q) = if let Some(q) = b.as_rat().filter(|_| !a.is_number()) { (a, h, q) } else { (b, turned, a.as_rat()?) };
        // `Abs[x]/2 < 1` is `Abs[x] < 2`.
        match x.args_of("Times") {
            Some([c, y]) if c.as_rat().is_some_and(|c| !c.is_neg() && !c.is_zero()) => Some((y.clone(), h, &q / &c.as_rat()?)),
            _ => Some((x.clone(), h, q)),
        }
    }
    let above = |h: Sym| h == sym::GREATER || h == sym::GREATER_EQUAL;
    let below = |h: Sym| h == sym::LESS || h == sym::LESS_EQUAL;
    // `Abs[x] < 1` where another condition bounds x, so that x is real: a bound on each side, like the other.
    let ordered: Vec<Expr> = all.iter().filter_map(bound).filter(|b| b.1 != sym::UNEQUAL).map(|b| b.0).collect();
    let sides = |c: &Expr| match bound(c) {
        Some((m, h, b)) if below(h) && m.args_of("Abs").is_some_and(|x| ordered.contains(&x[0])) => {
            let x = &m.args()[0];
            vec![Expr::fn2(if h == sym::LESS { sym::GREATER } else { sym::GREATER_EQUAL }, x.clone(), Expr::rat(-b.clone())), Expr::fn2(h, x.clone(), Expr::rat(b))]
        }
        _ => vec![c.clone()],
    };
    let all: Vec<Expr> = all.iter().flat_map(sides).collect();
    let known: Vec<Option<(Expr, Sym, Rat)>> = all.iter().map(bound).collect();
    // Does `p` say all that `q` says about the same thing?
    let implies = |p: &(Expr, Sym, Rat), q: &(Expr, Sym, Rat)| {
        let ((x, g, a), (y, h, b)) = (p, q);
        x == y && match () {
            _ if above(*g) && above(*h) => a > b || a == b && (g == h || *g == sym::GREATER),
            _ if below(*g) && below(*h) => a < b || a == b && (g == h || *g == sym::LESS),
            _ if *h == sym::UNEQUAL => above(*g) && (a > b || a == b && *g == sym::GREATER) || below(*g) && (a < b || a == b && *g == sym::LESS) || g == h && a == b,
            _ => false,
        }
    };
    let needed = |k: usize| known[k].as_ref().is_none_or(|q| !known.iter().enumerate().any(|(j, p)| j != k && p.as_ref().is_some_and(|p| implies(p, q) && !(implies(q, p) && j > k))));
    let keep: Vec<usize> = (0..all.len()).filter(|k| needed(*k) && !all[..*k].contains(&all[*k])).collect();
    let (mut out, mut done) = (vec![], vec![]);
    for &k in &keep {
        if done.contains(&k) {
            continue;
        }
        let Some((x, _, _)) = &known[k] else {
            out.push(all[k].clone());
            continue;
        };
        let same: Vec<usize> = keep.iter().copied().filter(|j| known[*j].as_ref().is_some_and(|q| q.0 == *x)).collect();
        let find = |f: &dyn Fn(Sym) -> bool| same.iter().copied().find(|j| known[*j].as_ref().is_some_and(|q| f(q.1)));
        // `0 < x < 5` where both ends are of one kind
        if let (Some(a), Some(b)) = (find(&above), find(&below)) {
            let ((_, g, lo), (_, h, hi)) = (known[a].as_ref().unwrap(), known[b].as_ref().unwrap());
            if lo < hi && (*g == sym::GREATER) == (*h == sym::LESS) {
                out.push(Expr::of(*h, vec![Expr::rat(lo.clone()), x.clone(), Expr::rat(hi.clone())]));
                done.extend([a, b]);
            }
        }
        for j in same {
            if !done.contains(&j) {
                out.push(all[j].clone());
                done.push(j);
            }
        }
    }
    out
}
