//! What stands beside an answer: the working, a picture, what else one may want to know, and all of it as JSON for the
//! notebook. Nothing here changes the answer. Questions of its own go to a kernel beside the one that answered, so that
//! `%` and the definitions stay as they are.
use crate::reply::{expression, grouped, limits, name, Reply};
use quod_check as check;
use quod_engine::answer::{arr, ex, js, plot_of, reading, readable, result_js, step_js, unevaluated, window};
use quod_engine::arith::is_neg_infinity;
pub use quod_engine::answer::Plot;
pub use quod_engine::diff::Step as Working;
use quod_engine::natural::main_var;
use quod_engine::{numeric, simplify as sp, solve};
use quod_expr::Expr;
use quod_kernel::{Grade, Kernel, Saved, Step};

/// The lines of the working, if the kernel was told to explain itself.
pub fn working(r: &Reply) -> Vec<Working> {
    r.record.as_ref().map_or(vec![], |r| r.steps().iter().map(line).collect())
}
fn line(s: &Step) -> Working {
    let say = match (s.rule, s.with.first()) {
        ("text", Some(t)) => t.as_str().unwrap_or("").to_string(),
        ("replacement", Some(r)) => format!("Use the rule ⟦{r}⟧"),
        (rule, _) => rule.replace('-', " "),
    };
    Working::new(say, s.from.clone(), s.to.clone(), s.inner.iter().map(line).collect())
}
/// The arguments with what the session has defined put in. A definition waits: `fib[n_] := fib[n - 1] + fib[n - 2]` has no end
/// before `fib[0]` is known.
pub fn arguments(k: &Kernel, e: &Expr) -> Vec<Expr> {
    // The right side of `fib[n_] := fib[n - 1] + fib[n - 2]` has no value, and to look for one takes as long as is allowed
    if defines(e) {
        return e.args().to_vec();
    }
    let mut side = k.fork();
    // fib[x] with a letter goes down for ever; a look ahead need not follow it as far as an answer may go
    side.depth = LOOK;
    // The variable of a plot or an integral stands for itself there, whatever value it has outside.
    for x in e.args().iter().skip(1).filter_map(|r| r.args_of("List").filter(|r| r.len() == 3)?[0].as_sym()).filter(|x| k.valued(*x)) {
        let _ = side.answer(&Expr::call("Unset", vec![Expr::symbol(x)]), limits());
    }
    let own = e.variables().iter().any(|v| v.as_sym().is_some_and(|s| k.knows(s))) || e.any(&mut |t| t.head_sym().is_some_and(|s| quod_engine::eval::builtin_info(s.name()).is_none() && k.knows(s)));
    e.args().iter().map(|a| if own { side.answer(a, limits()).value().cloned().unwrap_or(a.clone()) } else { quod_engine::arith::canon(a) }).collect()
}
/// How deep a recursion may go where an expression with a letter in it is only tried.
pub const LOOK: usize = 20_000;
/// Does this give a name another meaning? Doing it a second time could change more than was asked for.
pub fn defines(e: &Expr) -> bool {
    e.any(&mut |t| matches!(t.head_name(), Some("Set" | "SetDelayed" | "UpSet" | "UpSetDelayed" | "TagSet" | "TagSetDelayed" | "Clear" | "ClearAll" | "Unset" | "AddTo" | "SubtractFrom" | "TimesBy" | "DivideBy" | "Increment" | "Decrement" | "PreIncrement" | "PreDecrement")))
}
/// A picture that goes with the answer, if there is one.
pub fn picture(k: &Kernel, r: &Reply) -> Option<Plot> {
    r.beside(UNITS, || drawn(k, r)).flatten()
}
/// What a picture, or all related questions together, may cost.
const UNITS: u64 = 3_000_000_000;
fn drawn(k: &Kernel, r: &Reply) -> Option<Plot> {
    let e = &r.question;
    if quod_engine::eval::is_unevaluated(e) && e.any(&mut |t| matches!(t.head_name(), Some("Set" | "SetDelayed" | "CompoundExpression"))) {
        return None;
    }
    let h = e.head_name().unwrap_or("");
    let v = r.value.as_ref();
    let real = |e: &Expr| numeric::real(e).filter(|v| v.is_finite());
    let one = |f: &Expr, x: &Expr| {
        let w = window(f, x);
        plot_of(std::slice::from_ref(f), x, w.0, w.1)
    };
    let list = |f: &Expr| f.args_of("List").map_or(vec![f.clone()], |v| v.to_vec());
    let mut args = arguments(k, e);
    // The picture is one of the formula as typed: x^3/x is x^2 with a hole.
    for (a, t) in args.iter_mut().zip(e.args()) {
        if quod_engine::arith::canon(t) == *a {
            *a = t.clone();
        }
    }
    match (h, &args[..]) {
        ("Plot", [f, s]) => {
            let [x, a, b] = s.args_of("List")? else { return None };
            plot_of(&list(f), x, real(a)?, real(b)?)
        }
        // y = f(x) is a graph
        ("Equal", [y, b]) if y.is_sym("y") => one(b, &main_var(b)?),
        ("Integrate" | "NIntegrate", [f, s]) => {
            let Some([x, a, b]) = s.args_of("List") else {
                let fs: Vec<Expr> = [f].into_iter().chain(r.result.as_ref()).cloned().collect();
                let w = window(f, s);
                return plot_of(&fs, s, w.0, w.1);
            };
            let w = real(a).zip(real(b)).map_or_else(|| window(f, x), |(a, b)| (a.min(b), a.max(b)));
            plot_of(std::slice::from_ref(f), x, w.0, w.1)
        }
        ("D", [f, x]) if x.as_sym().is_some() => {
            let w = window(f, x);
            let mut p = plot_of(&[f.clone(), v?.clone()], x, w.0, w.1)?;
            // Where the function has no value it has no slope either.
            if let [of, slope] = &mut p.holes[..] {
                slope.extend(of.iter().filter(|c| slope.iter().all(|s| s.0 != c.0)).filter_map(|c| Some((c.0, numeric::at(v?, x, c.0)?))).collect::<Vec<_>>());
            }
            Some(p)
        }
        ("Simplify" | "FullSimplify" | "Expand" | "Factor" | "Together" | "Cancel" | "Apart", _) => {
            let [x] = &v?.variables()[..] else { return None };
            one(v?, x)
        }
        ("Solve", [f, x]) if !f.is_list() => {
            let x = x.args_of("List").map_or(x, |v| &v[0]);
            let g = solve::residual(f);
            let w = window(&g, x);
            match f.args_of("Equal") {
                Some([a, b]) if !b.is_number() => plot_of(&[a.clone(), b.clone()], x, w.0, w.1),
                Some([a, b]) if b.is_int(0) => plot_of(std::slice::from_ref(a), x, w.0, w.1),
                _ => plot_of(&[g], x, w.0, w.1),
            }
        }
        ("Limit", [f, to, ..]) => {
            let [x, p] = to.args_of("Rule")? else { return None };
            let w = match real(p) {
                Some(p) => (p - 5.0, p + 5.0),
                None if is_neg_infinity(p) => (-50.0, 0.0),
                None => (0.0, 50.0),
            };
            plot_of(std::slice::from_ref(f), x, w.0, w.1)
        }
        ("Series", [f, s]) => {
            let [x, p, _] = s.args_of("List")? else { return None };
            let n = k.fork().answer(&Expr::call("Normal", vec![v?.clone()]), limits()).value().ok()?.clone();
            let p = real(p)?;
            plot_of(&[f.clone(), n], x, p - 4.0, p + 4.0)
        }
        ("TangentLine", [f, x, p]) => {
            let ([_, l], p) = (v?.args_of("Equal")?, real(p)?) else { return None };
            plot_of(&[f.clone(), l.clone()], x, p - 4.0, p + 4.0)
        }
        _ if readable(e) => {
            let [x] = &v?.variables()[..] else { return None };
            // Where the formula as typed has no value, its picture has a gap that the tidy form does not show.
            one(if r.conditions.iter().any(|c| c.contains(x)) { e } else { v? }, x)
        }
        _ => None,
    }
}
pub struct Related {
    pub title: &'static str,
    pub result: Expr,
    pub grade: Grade,
    pub conditions: Vec<Expr>,
    pub query: String,
}
/// What else someone who typed a formula probably wants to know.
pub fn related(k: &Kernel, r: &Reply) -> Vec<Related> {
    let mut out = vec![];
    // Those that were answered in time are shown.
    r.beside(UNITS, || relate(k, r, &mut out));
    out
}
fn relate(k: &Kernel, r: &Reply, out: &mut Vec<Related>) {
    let graph = r.question.args_of("Equal").filter(|v| v.len() == 2 && v[0].is_sym("y"));
    let Some(e) = graph.map(|v| &v[1]).or(r.value.as_ref()).filter(|_| graph.is_some() || readable(&r.question)) else { return };
    let mut side = k.fork();
    let mut ask = |title: &'static str, h: &str, a: Vec<Expr>| {
        let q = Expr::call(h, a);
        let Ok(r) = expression(&mut side, &q) else { return };
        let Some(v) = r.value.filter(|v| v != e && r.words.is_none() && !unevaluated(h, v)) else { return };
        let vouched = !matches!(r.grade, Grade::Unverified | Grade::NoClaim);
        if v.leaves() < 160 && vouched {
            let s = sp::simplify(&v);
            let shorter = (h == "D" && s.leaves() + 2 < v.leaves()).then(|| check::equal(&s, &v)).flatten();
            let mut conditions = r.conditions;
            let result = match shorter {
                Some(p) => {
                    // Equal only where both have a value, and the shorter form no longer shows where that is.
                    let shown = quod_engine::conditions::conditions(&[&s]);
                    let of = quod_engine::conditions::conditions(&[&v]).into_iter().filter(|c| !shown.contains(c));
                    of.chain(p.conditions().iter().cloned()).for_each(|c| if !conditions.contains(&c) { conditions.push(c) });
                    s
                }
                None => v,
            };
            out.push(Related { title, result, grade: r.grade, conditions: grouped(&conditions), query: q.to_string() });
        }
    };
    if let Some(n) = e.as_int() {
        if n.bits() > 1 && n.bits() < 200 {
            ask("Prime factorization", "FactorInteger", vec![e.clone()]);
        }
        return;
    }
    let vs = e.variables();
    let Some(x) = main_var(e).filter(|_| vs.len() <= 3) else { return };
    let (factored, expanded, simple) = (sp::factor(e), sp::expand(e), sp::simplify(e));
    let product = factored.args_of("Times").or(factored.args_of("Power")).is_some();
    if factored != *e && product {
        ask("Factored form", "Factor", vec![e.clone()]);
    }
    if expanded != *e && !sp::numden(e).1.contains(&x) && sp::coeffs(&expanded, &x).is_some() {
        ask("Expanded form", "Expand", vec![e.clone()]);
    }
    if simple != *e && simple != expanded && !(product && simple == factored) {
        ask("Simplified form", "Simplify", vec![e.clone()]);
    }
    let zero = Expr::from(0);
    // Roots and slopes belong to the formula as typed: x^3/x is x^2 without the point 0, and so has no root.
    let f = if graph.is_none() && r.conditions.iter().any(|c| c.contains(&x)) { &r.question } else { e };
    ask(if vs.len() == 1 { "Roots" } else { "Zeros" }, "Solve", vec![Expr::call("Equal", vec![f.clone(), zero.clone()]), x.clone()]);
    ask("Derivative", "D", vec![f.clone(), x.clone()]);
    ask("Indefinite integral", "Integrate", vec![f.clone(), x.clone()]);
    if sp::coeffs(e, &x).is_none() {
        ask("Series at 0", "Series", vec![e.clone(), Expr::list(vec![x, zero, Expr::from(5)])]);
    }
}
/// A record as text for a notebook file, unless it is long: `Record::save` in hexadecimal digits.
fn saved(r: &Reply) -> Option<String> {
    // A definition has no value that could go out of date.
    let b = r.record.as_ref().filter(|r| r.value().is_ok_and(|v| *v != Expr::null()))?.save();
    (b.len() <= 8192).then(|| b.iter().map(|b| format!("{b:02x}")).collect())
}
/// Did a function that this saved record was made with change since, or disappear? What cannot be read is out of date too.
pub fn stale(k: &Kernel, record: &str) -> bool {
    let pairs = record.as_bytes().chunks(2).map(|p| std::str::from_utf8(p).ok().filter(|p| p.len() == 2).and_then(|p| u8::from_str_radix(p, 16).ok()));
    pairs.collect::<Option<Vec<u8>>>().and_then(|b| Saved::load(&b, k).ok()).is_none_or(|s| s.stale(k))
}
/// The answer with everything beside it.
pub fn to_json(src: &str, k: &Kernel, r: &Result<Reply, String>) -> String {
    let r = match r {
        Err(m) => return format!("{{\"ok\":false,\"query\":{},\"error\":{}}}", js(src), js(m)),
        Ok(r) => r,
    };
    let opt = |e: &Option<Expr>| e.as_ref().map_or("null".into(), ex);
    let num = |v: f64| if v.is_finite() { format!("{v:.6e}") } else { "null".into() };
    let plot = picture(k, r).map_or("null".to_string(), |p| {
        let curves = arr(p.curves.iter().zip(&p.holes).map(|((l, v), holes)| {
            let label = quod_expr::parse(l).map_or("null".into(), |e| js(&quod_expr::to_mathml(&e)));
            let holes = arr(holes.iter().map(|h| format!("[{},{}]", num(h.0), num(h.1))));
            format!("{{\"label\":{},\"mathml\":{label},\"y\":{},\"holes\":{holes}}}", js(l), arr(v.iter().map(|y| y.map_or("null".into(), num))))
        }));
        format!("{{\"x\":{},\"from\":{},\"to\":{},\"curves\":{curves}}}", js(&p.x.to_string()), p.from, p.to)
    });
    let mut left = 60;
    let h = r.question.head_name().unwrap_or("");
    let defines = defines(&r.question);
    // What was printed says it all where there is no value.
    let words = r.words.as_ref().filter(|_| r.printed.is_empty() || r.value.as_ref().is_some_and(|v| *v != Expr::null()));
    let steps = working(r).iter().map(|s| step_js(s, 0, &mut left)).collect::<Vec<_>>();
    format!(
        "{{\"ok\":true,\"query\":{},\"title\":{},\"input\":{},\"result\":{},\"words\":{},\"grade\":{},\"reason\":{},\"decimal\":{},\"ends\":{},\"conditions\":{},\"notes\":{},\"sources\":{},\"steps\":{},\"related\":{},\"printed\":{},\"show_steps\":{},\"defines\":{defines},\"record\":{},\"reading\":{},\"plot\":{plot}}}",
        js(src),
        js(&r.title),
        ex(&r.question),
        r.result.as_ref().map_or("null".into(), |v| result_js(h, v)),
        words.map_or("null".into(), |w| js(w)),
        js(name(r.grade)),
        js(&r.reason),
        opt(&r.decimal),
        r.ends,
        arr(grouped(&r.conditions).iter().map(ex)),
        arr(r.notes.iter().map(|n| js(n))),
        arr(r.sources().iter().map(|s| js(s))),
        arr(steps.into_iter()),
        arr(related(k, r).iter().map(|r| format!("{{\"title\":{},\"result\":{},\"grade\":{},\"conditions\":{},\"query\":{}}}", js(r.title), result_js(r.query.split('[').next().unwrap_or(""), &r.result), js(name(r.grade)), arr(r.conditions.iter().map(ex)), js(&r.query)))),
        arr(r.printed.iter().map(|p| js(p))),
        quod_engine::natural::wants_steps(src),
        saved(r).map_or("null".into(), |t| js(&t)),
        if r.question.is_sym("Null") { "null".into() } else { reading(&r.question) },
    )
}
