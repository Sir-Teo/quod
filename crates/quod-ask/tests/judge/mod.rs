//! Questions with known true answers, asked the way a person asks them.
//!
//! Each line of `tests/ask/*.tsv` is `question <TAB> rule <TAB> truth`. `#` starts a comment, `\n` in a question is a new
//! line. The truths were computed with SymPy and mpmath or worked out by hand, never copied from Quod.
//!
//! | Rule | Passes when |
//! |---|---|
//! | `text` | a line of the answer, with its unit, is exactly the truth (alternatives separated by ` || `) |
//! | `has` | the answer contains the truth |
//! | `value` | the value of the answer equals the truth, compared numerically (at sample points if it has variables) |
//! | `near` | a line has a number that is the truth in every digit shown, at least four of them or all, before the unit given |
//! | `roots` | the solutions of an equation in one variable are exactly the listed set, e.g. `{2, 3}` |
//! | `proved`, `certified` | like `text`, and the grade is this one |
//! | `declines` | there is no answer, or one without a badge |
//! | `offers` | there is an answer, and the page links to this other reading |
//! | `corrects` | there is an answer, and the page shows that a word was read as this one |
//! | `word` | there is no answer, and the page names this word as the one that was not understood |
//! | `plot` | the page has a picture |
//! | `row:Name` | the row of this name in one of the cards is exactly the truth |
//! | `norow` | no card has a row of this name |
//! | `hole` | the picture leaves a point out here |
//! | `says` | there is no answer, and the reason contains the truth |
//!
//! `?text`, `?has`, `?value` and `?roots` also accept declining, but never a wrong answer with a badge.
//!
//! The second test asks the 1,277 questions of the trust gate in the same way. Where a page may do more than the
//! evaluator, or says the same in other words, `tests/ask/trust-differences.tsv` has the rule that holds here, each
//! difference with its reason. `crates/quod-all` asks the same questions where the areas read first; each of the two tests
//! says in `ask` how a question gets its page. `ASK=name` picks files, `ASK_DECLINED=1` with `--nocapture` lists what was declined.
use super::{ask, brain};
use quod_ask::{Body, Context, Page};
use quod_engine::{arith::canon, numeric};
use quod_expr::{parse, Expr};
use quod_num::{work, Busy, Rat};
use std::collections::HashMap;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

/// For the page with all its cards, of the processor, so that a busy machine changes nothing. One answer has ten seconds, as
/// on the real page: what takes longer ends as declined, and does not get here.
const LIMIT: Duration = Duration::from_secs(20);

fn truth(t: &str) -> Result<Expr, String> {
    let e = parse(t).map_err(|e| format!("bad truth {t}: {}", e.msg))?;
    Ok(canon(&e))
}
fn number(e: &Expr) -> Option<numeric::C> {
    numeric::eval(e, &[]).or_else(|| Some(numeric::C { re: quod_special::decimal_expr(e, 17).ok().filter(|d| d.im.is_none())?.re.parse().ok()?, im: 0.0 }))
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
        let (Some(x), Some(y)) = (number(a), number(b)) else { return false };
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
/// Does the text show this number, rounded correctly to the digits it has, followed by the unit?
fn near(l: &str, want: &Rat, unit: &str) -> bool {
    let c: Vec<char> = l.chars().collect();
    let mut k = 0;
    while k < c.len() {
        if !c[k].is_ascii_digit() {
            k += 1;
            continue;
        }
        let neg = k > 0 && matches!(c[k - 1], '-' | '−');
        let from = k;
        while k < c.len() && (c[k].is_ascii_digit() || matches!(c[k], '.' | ',') && c.get(k + 1).is_some_and(|d| d.is_ascii_digit())) {
            k += 1;
        }
        let t: String = c[from..k].iter().filter(|d| **d != ',').collect();
        let rest: String = c[k..].iter().collect();
        let (ten, rest) = match rest.trim_start().strip_prefix("× 10^") {
            Some(r) => {
                let e: String = r.chars().take_while(|d| d.is_ascii_digit() || *d == '-').collect();
                (e.parse::<i64>().unwrap_or(0), r[e.len()..].to_string())
            }
            None => (0, rest),
        };
        let Some(v) = Rat::parse(&t) else { continue };
        let places = t.split_once('.').map_or(0, |p| p.1.len() as i64);
        let shown = t.trim_start_matches(['0', '.']).chars().filter(|d| d.is_ascii_digit()).count();
        let scale = Rat::from(10).pow(ten);
        let v = if neg { -(v * &scale) } else { v * &scale };
        let off = (&v - want).abs();
        // Half a unit in the last place, and a little for a truth that is itself rounded
        let last = Rat::from(10).pow(-places) * &scale * Rat::frac(500_001, 1_000_000);
        if (off.is_zero() || shown >= 4 && off <= last) && rest.contains(unit) {
            return true;
        }
    }
    false
}
/// Ok(true) for the right answer, Ok(false) where declining was accepted instead.
fn judge(rule: &str, want: &str, p: &Page) -> Result<bool, String> {
    let (soft, rule) = rule.strip_prefix('?').map_or((false, rule), |r| (true, r));
    let badge = p.answer.as_ref().is_some_and(|a| a.grade.is_badge());
    if rule == "declines" {
        return if badge { Err("a badge was given".into()) } else { Ok(true) };
    }
    if rule == "word" {
        let w = p.problem.as_ref().and_then(|p| p.word.clone());
        return if w.as_deref() == Some(want) { Ok(true) } else { Err(format!("the word is {w:?}")) };
    }
    if rule == "plot" {
        return if p.cards.iter().any(|c| matches!(c.body, Body::Plot(_))) { Ok(true) } else { Err("no picture".into()) };
    }
    let rows = || p.cards.iter().filter_map(|c| if let Body::Rows(r) = &c.body { Some(r) } else { None }).flatten();
    if let Some(name) = rule.strip_prefix("row:") {
        let r: Vec<&str> = rows().filter(|r| r.label == name).map(|r| r.value.text.as_str()).collect();
        return if r == [want] { Ok(true) } else { Err(format!("the row says {r:?}")) };
    }
    if rule == "norow" {
        return if rows().any(|r| r.label == want) { Err("there is such a row".into()) } else { Ok(true) };
    }
    if rule == "hole" {
        let at = format!("Hole at x = {want}:");
        return if p.cards.iter().any(|c| matches!(&c.body, Body::Plot(s) if matches!(&s.view, quod_graphics::View::Flat(v) if v.features.iter().any(|f| f.text.starts_with(&at))))) { Ok(true) } else { Err("no hole".into()) };
    }
    if rule == "says" {
        return if p.answer.is_none() && p.problem.as_ref().is_some_and(|p| p.message.contains(want)) { Ok(true) } else { Err("other words".into()) };
    }
    if rule == "ans" {
        // What a program shows at its end, or the answer itself, number by number
        let shown = p.cards.iter().find_map(|c| if let Body::Layout { text, .. } = &c.body { Some(text.rsplit('=').next().unwrap_or("").to_string()) } else { None }).or(p.answer.as_ref().map(|a| a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" "))).ok_or("no answer")?;
        let numbers = |t: &str| -> Option<Vec<f64>> { t.split(|c: char| c.is_whitespace() || "{},".contains(c)).filter(|w| !w.is_empty()).map(|w| w.split_once('/').map_or(w.parse().ok(), |(a, b)| Some(a.parse::<f64>().ok()? / b.parse::<f64>().ok()?))).collect() };
        let same = numbers(&shown).zip(numbers(want)).is_some_and(|(a, b)| a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| (a - b).abs() <= 1e-4 * b.abs().max(1.0)));
        return if same { Ok(true) } else { Err(format!("it shows {shown}")) };
    }
    let Some(a) = &p.answer else { return if soft { Ok(false) } else { Err("no answer".into()) } };
    let unit = a.unit.as_ref().map_or(String::new(), |u| format!(" {u}"));
    let mut lines: Vec<String> = a.lines.iter().map(|l| format!("{}{unit}", l.text)).collect();
    lines.push(lines.join("; "));
    lines.extend(a.value.as_ref().map(|v| v.to_string()));
    let right = match rule {
        "text" => want.split(" || ").any(|w| lines.iter().any(|l| l == w)),
        "proved" | "certified" => want.split(" || ").any(|w| lines.iter().any(|l| l == w)) && a.grade.name() == rule,
        "has" => want.split(" || ").any(|w| lines.iter().any(|l| l.contains(w)) || a.decimal.as_ref().is_some_and(|d| d.contains(w))),
        "near" => {
            let (n, u) = want.split_once(' ').unwrap_or((want, ""));
            let n = Rat::parse(n).ok_or("bad number")?;
            let more = a.decimal.as_ref().map(|d| format!("{d}{unit}"));
            lines.iter().chain(&more).any(|l| near(l, &n, u))
        }
        "offers" => !p.reading.others.is_empty() && (want.is_empty() || p.reading.others.iter().any(|l| l.query == want)),
        "corrects" => p.reading.corrected.iter().any(|c| c.1 == want),
        "value" => {
            let t = truth(want)?;
            a.value.as_ref().is_some_and(|r| same(r, &t) || roots(r).is_some_and(|v| matches!(&v[..], [v] if same(v, &t))))
        }
        "roots" => {
            let t = truth(want)?;
            let t = t.args_of("List").ok_or("the truth must be a list")?.to_vec();
            a.value.as_ref().and_then(roots).is_some_and(|r| r.len() == t.len() && t.iter().all(|w| r.iter().any(|g| same(g, w))))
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
/// `everyday.tsv` has a form of its own: `quod-all everyday` counts it. So has `bare.tsv`, which `quod-all` tests.
fn read(dir: &str, skip: &[&str]) -> Vec<Case> {
    let dir = format!("{}/../../tests/{dir}", env!("CARGO_MANIFEST_DIR"));
    let only = std::env::var("ASK").unwrap_or_default();
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "tsv")).collect();
    files.sort();
    let mut out = vec![];
    for p in files {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if !name.contains(&only) || skip.contains(&name.as_str()) {
            continue;
        }
        out.extend(lines(&std::fs::read_to_string(&p).unwrap(), &name));
    }
    out
}
fn lines(text: &str, name: &str) -> Vec<Case> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|(n, l)| {
            let c: Vec<&str> = l.split('\t').collect();
            assert!(c.len() == 3 || c.len() == 2, "{name}:{}: expected question, rule and truth separated by tabs", n + 1);
            Case { at: format!("{name}:{}", n + 1), question: c[0].replace("\\n", "\n"), rule: c[1].into(), truth: c.get(2).unwrap_or(&"").to_string() }
        })
        .collect()
}
fn run(c: &Case) -> Result<bool, String> {
    let (send, receive) = mpsc::channel();
    let question = c.question.clone();
    let (own, busy) = mpsc::channel();
    let thread = std::thread::Builder::new().stack_size(1 << 29).spawn(move || {
        let _ = own.send(Busy::start());
        let mut en = brain();
        let cx = Context { today: Some((2026, 12, 23)), ..Context::default() };
        let mut last = None;
        for q in question.split(" ;;; ") {
            last = Some(ask(q, &cx, &mut en));
        }
        // A picture is a card, and cards may not crash either
        let _ = send.send(last.unwrap().map(|p| p.finish(&mut en)));
    });
    let busy = busy.recv().map_err(|_| "the thread did not start")?;
    match busy.wait(&receive, LIMIT) {
        // Not the business of this test
        Ok(None) => Ok(true),
        Ok(Some(p)) => judge(&c.rule, &c.truth, &p).map_err(|e| format!("{e}\n    got   {}   ({:.1?})", brief(&p), busy.took())),
        Err(mpsc::RecvTimeoutError::Timeout) => Err(format!("no page after {LIMIT:?} of computing")),
        Err(_) => Err(format!("crashed: {:?}", thread.unwrap().join().err().and_then(|e| e.downcast_ref::<String>().cloned()))),
    }
}
fn brief(p: &Page) -> String {
    let a = p.answer.as_ref().map(|a| format!("[{}] {}: {} {}", a.grade.name(), a.title, a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" ; "), a.unit.clone().unwrap_or_default()));
    let e = p.problem.as_ref().map(|p| format!("no answer: {}", p.message));
    let t = format!("{}   read as {} {:?} {:?}", a.or(e).unwrap_or_default(), p.reading.text, p.reading.others.iter().map(|l| &l.query).collect::<Vec<_>>(), p.reading.corrected);
    t.chars().take(500).collect()
}
fn all(cases: Vec<Case>) {
    work::set_clock(Busy::seconds);
    let total = cases.len();
    let queue = Arc::new(Mutex::new(cases.into_iter()));
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
    let handles: Vec<_> = (0..workers)
        .map(|_| {
            let queue = queue.clone();
            std::thread::spawn(move || {
                let (mut bad, mut shy) = (vec![], vec![]);
                loop {
                    let Some(c) = queue.lock().unwrap().next() else { return (bad, shy) };
                    match run(&c) {
                        Ok(true) => {}
                        Ok(false) => shy.push(format!("{}  {}", c.at, c.question)),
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
    if std::env::var("ASK_DECLINED").is_ok() {
        shy.sort();
        println!("{}", shy.join("\n"));
    }
    bad.sort();
    assert!(bad.is_empty(), "{} of {total} questions failed\n\n{}", bad.len(), bad.join("\n\n"));
}
#[test]
fn everyday_questions() {
    all(read("ask", &["trust-differences.tsv", "everyday.tsv", "bare.tsv"]));
}
#[test]
fn trust_questions() {
    let other: HashMap<String, Case> = lines(include_str!("../../../../tests/ask/trust-differences.tsv"), "trust-differences.tsv").into_iter().map(|c| (c.question.clone(), c)).collect();
    let mut cases = read("trust", &[]);
    let mut used = 0;
    for c in &mut cases {
        if let Some(d) = other.get(&c.question) {
            (c.rule, c.truth) = (d.rule.clone(), d.truth.clone());
            used += 1;
        }
    }
    if std::env::var("ASK").is_err() {
        assert!(used >= other.len(), "a question in trust-differences.tsv is not in the trust gate");
    }
    all(cases);
}
