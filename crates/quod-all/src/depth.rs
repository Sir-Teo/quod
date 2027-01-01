//! How deep each field goes: the tasks of `tests/depth`, asked as the page asks and counted as solved, refused or wrong.
//! `docs/DEPTH.md` says how the tasks were chosen, how a truth is written, and what counts.
use crate::{door, everyday};
use quod_ask::{Body, Grade, Page};
use quod_engine::{arith::canon, numeric};
use quod_expr::{parse, Expr};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    Solved,
    /// No answer, the question handed back, or a decimal where the exact value was asked for: nothing false was said.
    Refused,
    Wrong,
}
#[derive(Clone, Debug)]
pub struct Task {
    /// The folder of `tests/depth`: which list it is, frozen when it was made.
    pub list: String,
    pub field: String,
    pub topic: String,
    pub input: String,
    pub want: String,
    /// Who found the truth: sympy, mpmath, python, hand, law, source.
    pub by: String,
}
pub struct Told {
    pub task: Task,
    pub how: How,
    /// The answer stood there with a grade that vouches for it.
    pub graded: bool,
    pub said: String,
}
pub fn folder() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/depth"))
}
/// The files of tasks with what stands in them, as `first/algebra`. A new list or a new field is a new file and nothing else.
pub fn files() -> Vec<(String, String, String)> {
    let mut out = vec![];
    let dirs = std::fs::read_dir(folder()).into_iter().flatten().flatten().filter(|d| d.path().is_dir());
    for d in dirs {
        for f in std::fs::read_dir(d.path()).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "tsv")) {
            let name = f.file_stem().unwrap_or_default().to_string_lossy().to_string();
            out.push((d.file_name().to_string_lossy().to_string(), name, std::fs::read_to_string(&f).expect("a file of tasks can be read")));
        }
    }
    out.sort();
    out
}
pub fn tasks() -> Vec<Task> {
    let mut out = vec![];
    for (list, field, text) in files() {
        let mut topic = String::new();
        for l in text.lines() {
            if let Some(t) = l.strip_prefix("## ") {
                topic = t.into();
            } else if !l.starts_with('#') && !l.is_empty() {
                let [input, want, by] = l.split('\t').collect::<Vec<_>>()[..] else { panic!("{list}/{field}.tsv: expected input, truth and referee with tabs between them: {l}") };
                out.push(Task { list: list.clone(), field: field.clone(), topic: topic.clone(), input: input.replace("\\n", "\n"), want: want.into(), by: by.into() });
            }
        }
    }
    out
}
/// Wrong answers that are known, with the reason, by what was asked.
pub fn known() -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(folder().join("known.tsv")).unwrap_or_default();
    text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).map(|(q, why)| (q.replace("\\n", "\n"), why.to_string())).collect()
}
/// Answers that are true and short of what was asked, by question and answer, with the reason. Another answer is judged anew.
fn short() -> &'static BTreeMap<(String, String), String> {
    static ALL: std::sync::LazyLock<BTreeMap<(String, String), String>> = std::sync::LazyLock::new(|| {
        let text = std::fs::read_to_string(folder().join("short.tsv")).unwrap_or_default();
        text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| if let [q, said, why] = l.split('\t').collect::<Vec<_>>()[..] { Some(((q.replace("\\n", "\n"), said.into()), why.into())) } else { None }).collect()
    });
    &ALL
}
/// What a file says apart from its comments, so that nobody changes a task unseen.
pub fn print(text: &str) -> String {
    let lines = text.lines().filter(|l| !l.is_empty() && (!l.starts_with('#') || l.starts_with("## ")));
    format!("{:016x}", lines.flat_map(|l| l.bytes().chain([b'\n'])).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)))
}

// ---------- Is it the same? ----------
fn number(e: &Expr) -> Option<numeric::C> {
    let own = |e: &Expr| quod_special::decimal_expr(e, 17).ok().and_then(|d| Some(numeric::C { re: d.re.parse().ok()?, im: d.im.map_or(Some(0.0), |i| i.parse().ok())? }));
    numeric::eval(e, &[]).or_else(|| own(e))
}
/// Numbers to `tol`, formulas at sample points, everything else part by part.
fn same(a: &Expr, b: &Expr, tol: f64) -> bool {
    if a == b {
        return true;
    }
    if a.variables().is_empty() && b.variables().is_empty() {
        if let (Some(x), Some(y)) = (number(a), number(b)) {
            return x.finite() && y.finite() && (x.re - y.re).hypot(x.im - y.im) <= tol * x.abs().max(y.abs()).max(if tol > 1e-8 { 1e-3 } else { 0.0 });
        }
    }
    // Lists, rules, intervals: the same parts in the same order
    if let (Some(h), true) = (a.head_name(), a.head_name() == b.head_name()) {
        if let (Some(p), Some(q)) = (a.args_of(h), b.args_of(h)) {
            if p.len() == q.len() && p.iter().zip(q).all(|(p, q)| same(p, q, tol)) {
                return true;
            }
        }
    }
    let list = |e: &Expr| e.args_of("List").is_some() || e.args_of("Rule").is_some();
    !list(a) && !list(b) && !a.variables().is_empty() && numeric::agree(a, b).is_some()
}
fn rounded(e: &Expr) -> bool {
    e.any(&mut |t| matches!(t.node(), quod_expr::Node::Real(_) | quod_expr::Node::Dec(..)))
}
/// The solutions of equations, however they are written: {{x -> 1}, {x -> 2}}, x == 1 || x == 2, or one of them alone.
fn solutions(e: &Expr) -> Option<Vec<BTreeMap<String, Expr>>> {
    let one = |e: &Expr| -> Option<(String, Expr)> { let [x, v] = e.args_of("Rule").or(e.args_of("Equal"))? else { return None }; Some((x.to_string(), v.clone())) };
    if let Some(p) = one(e) {
        return Some(vec![BTreeMap::from([p])]);
    }
    if let Some(all) = e.args_of("Or").or(e.args_of("List").filter(|v| v.iter().all(|x| x.args_of("List").is_some()))) {
        return all.iter().map(|x| solutions(x).filter(|v| v.len() == 1).and_then(|mut v| v.pop())).collect();
    }
    e.args_of("And").or(e.args_of("List").filter(|v| !v.is_empty()))?.iter().map(one).collect::<Option<BTreeMap<_, _>>>().map(|m| vec![m])
}
fn all_found(said: &Expr, want: &Expr, tol: f64) -> bool {
    let Some(w) = solutions(want) else { return false };
    let equal = |a: &BTreeMap<String, Expr>, b: &BTreeMap<String, Expr>| a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|u| same(v, u, tol)));
    // A bare list of values, where only one letter was asked for
    let bare = || said.args_of("List").map(|v| v.iter().map(|x| BTreeMap::from([(w[0].keys().next().cloned().unwrap_or_default(), x.clone())])).collect::<Vec<_>>());
    let Some(s) = solutions(said).or_else(|| bare().filter(|_| w.first().is_some_and(|f| f.len() == 1))) else { return false };
    s.len() == w.len() && w.iter().all(|a| s.iter().any(|b| equal(a, b))) && s.iter().all(|a| w.iter().any(|b| equal(a, b)))
}
/// Is a condition true at this point? None where it cannot be told.
fn holds(e: &Expr, at: &[(Expr, numeric::C)]) -> Option<bool> {
    let Some(h) = e.head_name() else { return match e.to_string().as_str() { "True" => Some(true), "False" => Some(false), _ => None } };
    let a = e.args_of(h)?;
    let compare = |op: &str, x: f64, y: f64| match op {
        "Less" => Some(x < y), "LessEqual" => Some(x <= y), "Greater" => Some(x > y), "GreaterEqual" => Some(x >= y),
        "Equal" => Some((x - y).abs() < 1e-9), "Unequal" => Some((x - y).abs() >= 1e-9), _ => None,
    };
    let value = |e: &Expr| numeric::eval(e, at).filter(|v| v.finite() && v.im.abs() < 1e-9).map(|v| v.re);
    match h {
        "And" => a.iter().try_fold(true, |s, t| Some(s & holds(t, at)?)),
        "Or" => a.iter().try_fold(false, |s, t| Some(s | holds(t, at)?)),
        "Not" => holds(a.first()?, at).map(|b| !b),
        "Element" => Some(true),
        "Inequality" => a.windows(3).step_by(2).try_fold(true, |s, w| Some(s & compare(&w[1].to_string(), value(&w[0])?, value(&w[2])?)?)),
        _ => a.windows(2).try_fold(true, |s, w| Some(s & compare(h, value(&w[0])?, value(&w[1])?)?)),
    }
}
/// The same truth at 900 points, whole and halves among them so that ends count.
fn same_region(a: &Expr, b: &Expr) -> bool {
    let vars: BTreeSet<String> = b.variables().iter().chain(&a.variables()).map(|v| v.to_string()).filter(|v| v != "True" && v != "False").collect();
    let vars: Vec<Expr> = vars.iter().map(|v| Expr::sym(v)).collect();
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut told = 0;
    for k in 0..900 {
        let mut next = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed >> 11) as f64 / (1u64 << 53) as f64 };
        let at: Vec<(Expr, numeric::C)> = vars.iter().map(|v| {
            let u = next() * 20.0 - 10.0;
            (v.clone(), numeric::c(match k % 4 { 0 => u.round(), 1 => (2.0 * u).round() / 2.0, 2 => u / 5.0, _ => u }, 0.0))
        }).collect();
        match (holds(a, &at), holds(b, &at)) {
            (Some(p), Some(q)) if p != q => return false,
            (Some(_), Some(_)) => told += 1,
            _ => {}
        }
    }
    told > 300
}
/// Is `f` the slope of the answer in `x`, wherever both can be computed?
fn slope(said: &Expr, f: &Expr, x: &Expr) -> bool {
    let others: Vec<Expr> = said.variables().into_iter().filter(|v| v != x).collect();
    let mut told = 0;
    for k in 0..40 {
        let at = 0.13 + 0.097 * k as f64;
        let env = |t: f64| others.iter().enumerate().map(|(i, v)| (v.clone(), numeric::c(1.3 + 0.6 * i as f64, 0.0))).chain([(x.clone(), numeric::c(t, 0.0))]).collect::<Vec<_>>();
        let (Some(a), Some(b), Some(w)) = (numeric::eval(said, &env(at - 1e-4)), numeric::eval(said, &env(at + 1e-4)), numeric::eval(f, &env(at))) else { continue };
        let d = b.add(a.scale(-1.0)).scale(5e3);
        if !d.finite() || !w.finite() { continue }
        if d.add(w.scale(-1.0)).abs() > 1e-5 * (1.0 + w.abs()) { return false }
        told += 1;
    }
    told >= 8
}

// ---------- The picture ----------
/// The markup of every picture on the page.
fn pictures(p: &Page) -> Vec<String> {
    p.cards.iter().filter_map(|c| match &c.body {
        Body::Plot(s) => Some(s.svg(&Default::default())),
        Body::Drawing { svg, .. } => Some(svg.clone()),
        // Pictures beside each other stand there as pictures of their own; what is written in them is not looked for
        Body::Layout { html, .. } if ["<svg", "data:image/svg+xml", "data:image/png"].iter().any(|k| html.contains(k)) => Some(html.clone()),
        _ => None,
    }).collect()
}
/// A text that stands in the picture by itself, a part of one between stars, or something that is painted in this colour.
fn shows(svg: &str, what: &str) -> bool {
    let what = what.trim();
    if let Some(c) = what.strip_prefix("colour ") {
        let hue = |r: u8, g: u8, b: u8| match c { "red" => r > 150 && g < 100 && b < 100, "green" => g > 100 && r < 100 && b < 120, "blue" => b > 150 && r < 100 && g < 130, "orange" => r > 200 && (90..190).contains(&g) && b < 90, _ => false };
        // A drawing names its colours by the variables of the page, web/notebook.css: a curve is red there as well as here
        const PAGE: [&str; 8] = ["#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac", "#008a17", "#6a4ce2", "#ec4647"];
        let svg = PAGE.iter().enumerate().fold(svg.to_string(), |t, (k, c)| t.replace(&format!("var(--series{})", k + 1), c));
        return svg.match_indices('#').any(|(k, _)| {
            let t: String = svg[k + 1..].chars().take_while(char::is_ascii_hexdigit).collect();
            let t = if t.len() == 3 { t.chars().flat_map(|c| [c, c]).collect() } else { t };
            let part = |i: usize| t.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok());
            t.len() == 6 && part(0).zip(part(2)).zip(part(4)).is_some_and(|((r, g), b)| hue(r, g, b))
        });
    }
    // The texts between tags, without the tags inside of a text
    let mut texts = vec![String::new()];
    let mut rest = svg;
    while let Some((t, r)) = rest.split_once('<') {
        texts.last_mut().expect("never empty").push_str(t);
        let (tag, r) = r.split_once('>').unwrap_or((r, ""));
        if !tag.trim_start_matches('/').starts_with("tspan") { texts.push(String::new()) }
        rest = r;
    }
    let clean = |t: &str| t.replace("&amp;", "&").replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").trim().to_string();
    match what.strip_prefix('*').and_then(|w| w.strip_suffix('*')) {
        Some(w) => texts.iter().any(|t| clean(t).contains(w)),
        None => texts.iter().any(|t| clean(t) == what),
    }
}

// ---------- The verdict ----------
/// Heads that an answer may have although the question has them too.
const PLAIN: &[&str] = &["List", "Rule", "Association", "Plus", "Times", "Power", "Sqrt", "Exp", "Log", "Sin", "Cos", "Tan", "ArcSin", "ArcCos", "ArcTan", "Sinh", "Cosh", "Tanh", "Abs", "Equal", "Less", "LessEqual", "Greater", "GreaterEqual", "And", "Or", "Not", "Quantity", "DateObject", "Interval", "Around", "Graph", "Slot", "Function", "Rational", "Complex", "Gamma", "Element", "Derivative"];
/// The question came back, whole or with one of its calls undone.
fn handed_back(input: &str, value: &Expr) -> bool {
    let Ok(q) = parse(input.rsplit(";").next().unwrap_or(input)) else { return false };
    let (q, v) = (canon(&q), canon(value));
    let calls = |h: &str| h == "Derivative" && input.contains('\'') || !PLAIN.contains(&h) && input.contains(&format!("{h}["));
    let first = q.head_name().and_then(|h| q.args_of(h)).and_then(|a| a.first().cloned());
    q == v || first.is_some_and(|f| f == v && f.head_name().is_some_and(|h| h != "List")) || v.any(&mut |t| t.head_name().is_some_and(calls))
}
/// A truth: its kind, how near a number has to be, and what stands behind.
fn kind(want: &str) -> (&str, f64, &str) {
    let (k, rest) = want.split_once(' ').unwrap_or((want, ""));
    let (k, tol) = k.split_once('(').map_or((k, None), |(k, t)| (k, t.trim_end_matches(')').parse().ok()));
    (k, tol.unwrap_or(if k == "close" { 1e-6 } else { 1e-9 }), rest)
}
const KINDS: &[&str] = &["exact", "value", "close", "roots", "holds", "slope", "digits", "says", "drawn", "refuse"];
/// Why this truth cannot be used, if that is so.
pub fn unusable(t: &Task) -> Option<String> {
    let (k, _, rest) = kind(&t.want);
    if !KINDS.contains(&k) { return Some(format!("there is no kind of truth {k}")) }
    if (k == "refuse") != rest.is_empty() { return Some("a truth has something behind its kind, and refuse has nothing".into()) }
    if matches!(k, "exact" | "value" | "close" | "roots" | "holds" | "slope") {
        for w in rest.split(" || ").take(if k == "holds" { 0 } else { 9 }) {
            let e = match parse(w) { Ok(e) => canon(&e), Err(m) => return Some(format!("{w}: {}", m.msg)) };
            if k == "roots" && solutions(&e).is_none() { return Some(format!("{w} are no solutions")) }
        }
    }
    None
}
fn judge(t: &Task, p: &Page) -> (How, String) {
    let (k, tol, want) = kind(&t.want);
    let text = p.answer.iter().flat_map(|a| a.lines.iter().map(|l| match &a.unit { Some(u) => format!("{} {u}", l.text), None => l.text.clone() }).chain(a.decimal.clone())).collect::<Vec<_>>().join(" ; ");
    if k == "refuse" {
        let nothing = p.answer.is_none() || p.answer.as_ref().and_then(|a| a.value.as_ref()).is_some_and(|v| handed_back(&t.input, v));
        return (if nothing { How::Solved } else { How::Wrong }, if nothing { p.problem.as_ref().map_or(text, |m| m.message.clone()) } else { text });
    }
    if k == "drawn" {
        let all = pictures(p);
        let met = !all.is_empty() && want.split(" & ").filter(|w| w.trim() != "picture").all(|w| all.iter().any(|s| shows(s, w)));
        if met { return (How::Solved, "a picture".into()) }
        if !all.is_empty() { return (How::Wrong, format!("a picture without {}", want.split(" & ").filter(|w| !all.iter().any(|s| shows(s, w))).collect::<Vec<_>>().join(", "))) }
    }
    // "a table of 2 rows" stands above the table, which is the answer
    let whole = p.answer.as_ref().and_then(|a| a.value.as_ref()).filter(|v| v.head_name() == Some("Tabular")).and_then(|_| {
        let rows = p.cards.iter().find_map(|c| match &c.body { Body::Table { head, rows } => Some(std::iter::once(head).chain(rows).map(|r| r.join(" ")).collect::<Vec<_>>()), _ => None })?;
        let mut p = p.clone();
        p.answer.as_mut()?.lines.extend(rows.into_iter().map(Into::into));
        Some(p)
    });
    let p = whole.as_ref().unwrap_or(p);
    if k == "says" {
        let (how, said) = everyday::judge(p, want);
        if how == everyday::How::Right { return (How::Solved, said) }
        // The answer is there, and the working or the picture that was asked for is not
        let less: Vec<&str> = want.split(" & ").filter(|w| !matches!(*w, "steps" | "picture")).collect();
        if want.contains(" & ") && less.len() < want.split(" & ").count() && everyday::judge(p, &less.join(" & ")).0 == everyday::How::Right { return (How::Refused, format!("without the working or the picture: {said}")) }
    }
    // Tables and texts that are laid out are an answer although the headline is empty
    let laid = p.cards.iter().find_map(|c| match &c.body { Body::Layout { text, .. } if p.answer.is_none() && p.problem.is_none() => Some(text.trim().to_string()), _ => None });
    let Some(a) = &p.answer else { return laid.map_or_else(|| (How::Refused, p.problem.as_ref().map_or("nothing".into(), |m| m.message.clone())), |l| (How::Wrong, l)) };
    let shown = a.lines.iter().filter_map(|l| parse(&l.text).ok());
    let values: Vec<Expr> = a.value.iter().cloned().chain(shown).map(|e| canon(&e)).collect();
    let any = |f: &dyn Fn(&Expr, &Expr) -> bool| want.split(" || ").filter_map(|w| parse(w).ok()).any(|w| { let w = canon(&w); values.iter().any(|v| f(v, &w)) });
    // One solution in braces is the value that was asked for: {x -> 3}
    let value = |v: &Expr, w: &Expr| same(v, w, tol) || solutions(v).is_some_and(|s| s.len() == 1 && s[0].len() == 1 && s[0].values().all(|x| same(x, w, tol)));
    let met = match k {
        "exact" | "value" | "close" => any(&value),
        "roots" => any(&|v, w| all_found(v, w, tol) || solutions(w).is_some_and(|s| s.len() == 1 && s[0].len() == 1 && s[0].values().all(|x| same(v, x, tol)))),
        "holds" => parse(want).ok().is_some_and(|w| values.iter().any(|v| same_region(v, &canon(&w)))),
        "slope" => any(&|v, w| match w.args_of("List") { Some([f, x]) => slope(v, f, x), _ => slope(v, w, &Expr::sym("x")) }),
        "digits" => { let d = &want[..want.len() - 1]; text.replace(' ', "").contains(d) }
        _ => false,
    };
    // About 0.5772 is right as far as it goes
    if !met && matches!(k, "exact" | "value" | "close" | "digits") {
        let near = |w: &str| parse(w).ok().map(|e| canon(&e)).filter(|e| e.variables().is_empty()).and_then(|e| number(&e)).is_some_and(|w| w.im.abs() < 1e-12 && everyday::numbers(&text).iter().any(|(x, step, _)| *step > 0.0 && step * 1e3 <= w.re.abs() && (x - w.re).abs() <= 0.500_001 * step));
        if want.split(" || ").any(near) { return (How::Refused, format!("only a few digits: {text}")) }
    }
    if met && k == "exact" && values.iter().all(rounded) { return (How::Refused, format!("only a decimal: {text}")) }
    if met { return (How::Solved, text) }
    // Read by a person: it is true, and it is not what was asked for
    if let Some(why) = short().get(&(t.input.clone(), text.replace(['\n', '\t'], " "))) { return (How::Refused, format!("{why}: {text}")) }
    if a.value.as_ref().is_some_and(|v| handed_back(&t.input, v)) || text.is_empty() { return (How::Refused, format!("handed back: {text}")) }
    (How::Wrong, text)
}
fn told(task: &Task, brain: &mut quod_kernel::Kernel) -> Told {
    let page = door::open(crate::shared(), &task.input, &everyday::context(), brain).0;
    let page = if task.want.starts_with("drawn") || task.want.contains("steps") { page.finish(brain) } else { page.page };
    let (how, said) = judge(task, &page);
    let graded = page.answer.as_ref().is_some_and(|a| ![Grade::NO_CLAIM, Grade::UNVERIFIED].contains(&a.grade));
    Told { task: task.clone(), how, graded, said: said.replace(['\n', '\t'], " ") }
}
/// The same from the door of the notebook and the terminal, with what it shows put on a page.
fn told_in_notebook(task: &Task, brain: &mut quod_kernel::Kernel) -> Told {
    let page = match crate::reply(brain, &task.input, &everyday::context()) {
        Ok(t) => {
            let (r, shown) = (&t.reply, t.reply.shown());
            let value = r.value.clone().or(r.result.clone()).or(t.formula.clone());
            let answer = quod_ask::Answer { title: r.title.clone(), lines: vec![shown.as_str().into()], value, decimal: r.decimal.as_ref().map(|d| d.to_string()), unit: None, grade: Grade::of(r.grade), reason: r.reason.clone(), conditions: vec![] };
            Page { answer: Some(answer).filter(|_| !shown.is_empty()), cards: t.cards, ..Page::of(&task.input) }
        }
        Err(m) => Page { problem: Some(quod_ask::Problem { message: m, word: None, nearest: vec![] }), ..Page::of(&task.input) },
    };
    let (how, said) = judge(task, &page);
    let graded = page.answer.as_ref().is_some_and(|a| ![Grade::NO_CLAIM, Grade::UNVERIFIED].contains(&a.grade));
    Told { task: task.clone(), how, graded, said: said.replace(['\n', '\t'], " ") }
}
/// Every task with what became of it, in their order.
pub fn ask(all: &[Task]) -> Vec<Told> {
    each(all, told)
}
/// The same as `ask`, for the notebook and the terminal.
pub fn ask_in_notebook(all: &[Task]) -> Vec<Told> {
    each(all, told_in_notebook)
}
/// A kernel with a clock, as the page and the terminal lend it one.
fn kernel() -> quod_kernel::Kernel {
    static START: std::sync::LazyLock<std::time::Instant> = std::sync::LazyLock::new(std::time::Instant::now);
    let (mut k, mut shelf) = (crate::shared().kernel(), quod_host::shelf::Shelf::new("There are no files here"));
    shelf.clock = Some(|| START.elapsed().as_secs_f64());
    k.lend_outside(std::sync::Arc::new(shelf));
    k
}
fn each(all: &[Task], told: fn(&Task, &mut quod_kernel::Kernel) -> Told) -> Vec<Told> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![]));
    let work = || loop {
        let k = next.fetch_add(1, Ordering::Relaxed);
        let Some(t) = all.get(k) else { return };
        // A new kernel each time: what one task defines is not there for the next. One that stops the program is wrong
        let one = std::panic::catch_unwind(|| told(t, &mut kernel())).unwrap_or_else(|_| Told { task: t.clone(), how: How::Wrong, graded: false, said: "the program stopped".into() });
        out.lock().expect("nobody panics").push((k, one));
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|t| (0..threads).for_each(|_| _ = std::thread::Builder::new().stack_size(1 << 28).spawn_scoped(t, work)));
    let mut v = out.into_inner().expect("nobody panics");
    v.sort_by_key(|t| t.0);
    v.into_iter().map(|t| t.1).collect()
}
/// The table of docs/DEPTH.md, per list and field.
pub fn table(all: &[Told]) -> String {
    let mut o = String::new();
    let lists: BTreeSet<&str> = all.iter().map(|t| t.task.list.as_str()).collect();
    for list in lists {
        let of: Vec<&Told> = all.iter().filter(|t| t.task.list == list).collect();
        let fields: BTreeSet<&str> = of.iter().map(|t| t.task.field.as_str()).collect();
        o += &format!("The list `{list}`:\n\n| Field | Tasks | Solved | Refused | Wrong | of these with a grade |\n|---|---|---|---|---|---|\n");
        let mut row = |name: &str, v: Vec<&&Told>| {
            let n = |h: How| v.iter().filter(|t| t.how == h).count();
            let sum = v.len().max(1);
            o += &format!("| {name} | {} | {} ({} %) | {} | {} | {} |\n", v.len(), n(How::Solved), 100 * n(How::Solved) / sum, n(How::Refused), n(How::Wrong), v.iter().filter(|t| t.how == How::Wrong && t.graded).count());
        };
        for f in fields { row(f, of.iter().filter(|t| t.task.field == f).collect()) }
        row("**All**", of.iter().collect());
        o.push('\n');
    }
    o
}
#[test]
fn a_judge_that_can_be_trusted() {
    let e = |t: &str| canon(&parse(t).unwrap());
    for (a, b) in [("{1, 1/2}", "{1.0, 0.5}"), ("(x + 1)^2", "x^2 + 2 x + 1"), ("{a -> 2}", "{a -> 2}"), ("Sqrt[8]", "2 Sqrt[2]")] {
        assert!(same(&e(a), &e(b), 1e-9), "{a} {b}");
    }
    for (a, b) in [("{1, 2}", "{2, 1}"), ("x", "x + 1"), ("2", "2.001"), ("{1}", "1"), ("x", "2")] {
        assert!(!same(&e(a), &e(b), 1e-9), "{a} {b}");
    }
    assert!(all_found(&e("x == 2 || x == 1"), &e("{{x -> 1}, {x -> 2}}"), 1e-9) && all_found(&e("{1, 2}"), &e("{{x -> 2}, {x -> 1}}"), 1e-9));
    assert!(!all_found(&e("{{x -> 1}}"), &e("{{x -> 1}, {x -> 2}}"), 1e-9) && !all_found(&e("{{x -> 1}, {x -> 3}}"), &e("{{x -> 1}, {x -> 2}}"), 1e-9));
    assert!(same_region(&e("x > 2 || x < -2"), &e("x^2 > 4")) && !same_region(&e("x >= 2 || x < -2"), &e("x^2 > 4")));
    assert!(slope(&e("x^3/3 + 7"), &e("x^2"), &e("x")) && !slope(&e("x^3"), &e("x^2"), &e("x")));
    assert!(handed_back("BesselJ[1/2, x]", &e("BesselJ[1/2, x]")) && handed_back("Simplify[x f[x]]", &e("x f[x]")) && !handed_back("Limit[n!/2^n, n -> Infinity]", &e("0")));
    let svg = "<text x=\"1\">left</text><text>12 <tspan>kg</tspan></text><path fill=\"#e01010\"/>";
    assert!(shows(svg, "left") && shows(svg, "12 kg") && shows(svg, "*kg*") && shows(svg, "colour red") && !shows(svg, "lef") && !shows(svg, "colour blue"));
}
