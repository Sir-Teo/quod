//! The trust gate: hostile and everyday questions with known true answers.
//!
//! Each line of `tests/trust/*.tsv` is `question <TAB> rule <TAB> truth`. `#` starts a comment.
//! A question may hold several inputs separated by ` ;;; `, run in one session; the last is judged.
//!
//! | Rule | Passes when |
//! |---|---|
//! | `text` | the words or result shown are exactly the truth (alternatives separated by ` || `) |
//! | `value` | the result equals the truth, compared numerically (at sample points if it has variables) |
//! | `roots` | the solutions of a one-variable equation are exactly the listed set, e.g. `{2, 3}` |
//! | `declines` | an error is given, or an answer with no "proved" or "checked" badge |
//! | `proved` | like `text`, and the grade must be "proved", "exact" or "certified" |
//!
//! `?text`, `?value` and `?roots` also accept declining. What none of them ever accept is a
//! wrong answer wearing a badge. Set `TRUST=name` to run only files whose name contains it, and
//! `TRUST_DIR=path` to run another set of questions. `TRUST_DECLINED=1` with `--nocapture`
//! lists the questions that were declined although an answer exists.
use quod_engine::{arith::canon, numeric};
use quod_expr::{parse, Expr};
use quod_num::{work, Busy};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

/// Of the processor, so that a busy machine changes nothing.
const LIMIT: Duration = Duration::from_secs(20);

/// What was answered, by whichever evaluator.
pub struct Got {
    pub shown: String,
    pub result: Option<Expr>,
    /// Does it carry a promise: proved, exact, certain by bounds, or checked?
    pub badge: bool,
    pub proved: bool,
    pub line: String,
}
/// Answers the last of several inputs of one session.
pub type Ask = fn(&[&str]) -> Result<Got, String>;
/// The truth column in the form in which values are compared. No evaluator has a hand in it.
fn truth(t: &str) -> Result<Expr, String> {
    let e = parse(t).map_err(|e| format!("bad truth {t}: {}", e.msg))?;
    Ok(canon(&e))
}
fn same(a: &Expr, b: &Expr) -> bool {
    if a == b {
        return true;
    }
    if let (Some(x), Some(y)) = (a.args_of("List"), b.args_of("List")) {
        return x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q));
    }
    if let (Some([p, q]), Some([r, t])) = (a.args_of("Equal"), b.args_of("Equal")) {
        return same(p, r) && same(q, t);
    }
    if a.variables().is_empty() && b.variables().is_empty() {
        let (Some(x), Some(y)) = (numeric::eval(a, &[]), numeric::eval(b, &[])) else { return false };
        let size = x.abs().max(y.abs());
        return x.finite() && y.finite() && (x.re - y.re).hypot(x.im - y.im) <= 1e-9 * size;
    }
    numeric::agree(a, b).is_some()
}
/// The right-hand sides of {{x -> a}, {x -> b}}.
fn roots(r: &Expr) -> Option<Vec<Expr>> {
    r.args_of("List")?
        .iter()
        .map(|t| match t.args_of("List") {
            Some([rule]) => rule.args_of("Rule").map(|p| p[1].clone()),
            _ => None,
        })
        .collect()
}
/// Ok(true) for the right answer, Ok(false) where declining was accepted instead.
fn judge(rule: &str, want: &str, got: &Result<Got, String>) -> Result<bool, String> {
    let (soft, rule) = match rule.strip_prefix('?') {
        Some(r) => (true, r),
        None => (false, rule),
    };
    let a = match got {
        Ok(a) => a,
        Err(e) => return if soft || rule == "declines" { Ok(rule == "declines") } else { Err(format!("error: {e}")) },
    };
    let badge = a.badge;
    if rule == "declines" {
        return if badge { Err("a badge was given".into()) } else { Ok(true) };
    }
    let right = match rule {
        "text" => want.split(" || ").any(|w| w == a.shown),
        "proved" => want.split(" || ").any(|w| w == a.shown) && a.proved,
        // The page says no more than that. The programs that ask one evaluator alone have their own names for it
        "certified" => want.split(" || ").any(|w| w == a.shown) && a.badge,
        "value" => {
            let t = truth(want)?;
            // A single solution {{x -> v}} counts as the value v
            a.result.as_ref().is_some_and(|r| same(r, &t) || roots(r).is_some_and(|v| matches!(&v[..], [v] if same(v, &t))))
        }
        "roots" => {
            let t = truth(want)?;
            let t = t.args_of("List").ok_or("the truth must be a list")?.to_vec();
            a.result.as_ref().and_then(roots).is_some_and(|r| r.len() == t.len() && t.iter().all(|w| r.iter().any(|g| same(g, w))))
        }
        _ => return Err(format!("unknown rule {rule}")),
    };
    if right || soft && !badge { Ok(right) } else { Err("wrong".into()) }
}
struct Case {
    at: String,
    question: String,
    rule: String,
    truth: String,
}
fn load() -> Vec<Case> {
    let dir = std::env::var("TRUST_DIR").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/trust").into());
    let only = std::env::var("TRUST").unwrap_or_default();
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "tsv")).collect();
    files.sort();
    let mut out = vec![];
    for p in files {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if !name.contains(&only) {
            continue;
        }
        for (k, l) in std::fs::read_to_string(&p).unwrap().lines().enumerate() {
            if l.trim().is_empty() || l.starts_with('#') {
                continue;
            }
            let c: Vec<&str> = l.split('\t').collect();
            assert!(c.len() >= 2, "{name}:{} needs tab-separated columns", k + 1);
            out.push(Case { at: format!("{name}:{}", k + 1), question: c[0].into(), rule: c[1].into(), truth: c.get(2).unwrap_or(&"").trim().to_string() });
        }
    }
    out
}
fn run(c: &Case, ask: Ask) -> Result<(bool, String), String> {
    let (tx, rx) = mpsc::channel();
    let (question, rule, want) = (c.question.clone(), c.rule.clone(), c.truth.clone());
    let (own, busy) = mpsc::channel();
    std::thread::Builder::new()
        .stack_size(1 << 29)
        .spawn(move || {
            let _ = own.send(Busy::start());
            let got = ask(&question.split(" ;;; ").collect::<Vec<_>>());
            let line = match &got {
                Ok(a) => a.line.clone(),
                Err(e) => format!("error: {e}"),
            };
            let _ = tx.send((judge(&rule, &want, &got), line));
        })
        .unwrap();
    match busy.recv().map_err(|_| "crashed")?.wait(&rx, LIMIT) {
        Ok((Ok(right), line)) => Ok((right, line)),
        Ok((Err(why), line)) => Err(format!("{why}\n    got   {line}")),
        Err(mpsc::RecvTimeoutError::Timeout) => Err(format!("no answer after {LIMIT:?} of computing")),
        Err(_) => Err("crashed".into()),
    }
}
/// Ask everything.
pub fn gate(ask: Ask) {
    // The ten seconds of a question are its own too
    work::set_clock(Busy::seconds);
    let cases = load();
    assert!(!cases.is_empty() || std::env::var("TRUST").is_ok(), "no trust cases found");
    let total = cases.len();
    // For comparing two evaluators question by question.
    let everything = std::env::var("TRUST_ALL").is_ok();
    let queue = Arc::new(Mutex::new(cases.into_iter()));
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
    let handles: Vec<_> = (0..workers)
        .map(|_| {
            let queue = queue.clone();
            std::thread::spawn(move || {
                let (mut bad, mut shy) = (vec![], vec![]);
                loop {
                    let Some(c) = queue.lock().unwrap().next() else { return (bad, shy) };
                    let r = run(&c, ask);
                    if everything {
                        let line = |s: &str| s.lines().map(str::trim).collect::<Vec<_>>().join(" | ");
                        let (state, said) = match &r { Ok((true, l)) => ("right", l), Ok((false, l)) => ("declined", l), Err(l) => ("WRONG", l) };
                        println!("@\t{}\t{}\t{state}\t{}", c.at, c.question, line(said));
                    }
                    match r {
                        Ok((true, _)) => {}
                        Ok((false, _)) => shy.push(format!("{}  {}", c.at, c.question)),
                        Err(why) => bad.push(format!("{}  {}\n    want  {} {}\n    {why}", c.at, c.question, c.rule, c.truth)),
                    }
                }
            })
        })
        .collect();
    let (mut bad, mut shy) = (vec![], vec![]);
    for h in handles {
        let (b, s) = h.join().unwrap();
        bad.extend(b);
        shy.extend(s);
    }
    println!("{} right, {} declined where an answer exists, {} failed", total - bad.len() - shy.len(), shy.len(), bad.len());
    if std::env::var("TRUST_DECLINED").is_ok() {
        shy.sort();
        println!("{}", shy.join("\n"));
    }
    bad.sort();
    assert!(bad.is_empty(), "{} of {total} trust cases failed\n\n{}", bad.len(), bad.join("\n\n"));
}
