//! Exercises and sheets as values, and what can be done with them. A sheet keeps only its topic, level, number and length: the
//! exercises are made again each time, and always the same.
use crate::judge::{judge, Mark};
use crate::make::{series, topic, Exercise, Topic, LEVELS, TOPICS};
use quod_area::layout::{Boxes, Grid, Look, Side};
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::{parse_math, Expr};

const MOST: i64 = 60;
/// More exercises of one series than anybody does, and still made at once.
const LAST: i64 = 500;

// ---------- what a value says ----------
struct One {
    topic: &'static Topic,
    level: usize,
    seed: u64,
    number: usize,
}
struct Sheet {
    topic: &'static Topic,
    /// 3 for one that begins easy and ends hard
    level: usize,
    seed: u64,
    count: usize,
}
fn level(e: &Expr) -> Option<usize> {
    LEVELS.iter().chain(&["mixed"]).position(|l| e.as_str() == Some(l))
}
fn seed(e: &Expr) -> Option<u64> {
    e.as_i64().filter(|s| (1..1 << 53).contains(s)).map(|s| s as u64)
}
fn one(e: &Expr) -> Result<One, &'static str> {
    let [t, l, s, n] = e.args_of("Exercise").unwrap_or(&[]) else { return Err("An exercise has a topic, a level, the number of its sheet and its own number") };
    Ok(One {
        topic: t.as_str().and_then(topic).ok_or("PracticeTopics[] lists the topics there are")?,
        level: level(l).filter(|l| *l < 3).ok_or("The level is \"easy\", \"medium\" or \"hard\"")?,
        seed: seed(s).ok_or("The number of a sheet is a whole number from 1 on")?,
        number: n.as_i64().filter(|n| (1..=LAST).contains(n)).ok_or("The exercises of a series are numbered from 1 to 500")? as usize,
    })
}
fn sheet(e: &Expr) -> Result<Sheet, &'static str> {
    let [t, l, s, n] = e.args_of("ExerciseSheet").unwrap_or(&[]) else { return Err("A sheet has a topic, a level, its number and how many exercises it has") };
    Ok(Sheet {
        topic: t.as_str().and_then(topic).ok_or("PracticeTopics[] lists the topics there are")?,
        level: level(l).ok_or("The level is \"easy\", \"medium\", \"hard\", or \"mixed\" for a sheet that begins easy and ends hard")?,
        seed: seed(s).ok_or("The number of a sheet is a whole number from 1 on")?,
        count: n.as_i64().filter(|n| (1..=MOST).contains(n)).ok_or("A sheet has from 1 to 60 exercises")? as usize,
    })
}
fn call(name: &str, t: &Topic, l: usize, seed: u64, n: usize) -> Expr {
    Expr::call(name, vec![Expr::str(t.name), Expr::str(LEVELS.get(l).copied().unwrap_or("mixed")), Expr::from(seed as i64), Expr::from(n as i64)])
}
impl One {
    fn made(&self) -> Exercise {
        series(self.topic, self.level, self.seed, self.number).pop().expect("a series has the length that was asked for")
    }
}
impl Sheet {
    /// How many of each level.
    fn parts(&self) -> [usize; 3] {
        let n = self.count;
        match self.level {
            3 => { let (a, c) = ((2 * n).div_ceil(5), n / 5); [a, n - a - c, c] }
            l => std::array::from_fn(|k| if k == l { n } else { 0 }),
        }
    }
    fn made(&self) -> Vec<(Expr, Exercise)> {
        self.parts().iter().enumerate().flat_map(|(l, n)| series(self.topic, l, self.seed, *n).into_iter().enumerate().map(move |(k, e)| (call("Exercise", self.topic, l, self.seed, k + 1), e))).collect()
    }
    fn title(&self) -> String {
        let n = self.topic.name;
        let mut c = n.chars();
        let first = c.next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
        format!("{first}{}, {}", c.as_str(), ["easy", "medium", "hard", "from easy to hard"][self.level])
    }
}

// ---------- how it is written ----------
/// Arithmetic as a schoolbook prints it: 3 − 4 × 2³.
pub fn pretty(t: &str) -> String {
    let mut out = String::new();
    let mut c = t.replace("sqrt", "√").replace("pi", "π").replace("<=", "≤").replace(">=", "≥").chars().collect::<Vec<_>>().into_iter().peekable();
    while let Some(x) = c.next() {
        match x {
            '-' => out.push('−'),
            // √(12) needs no brackets
            '√' if c.peek() == Some(&'(') => {
                let inner: String = c.by_ref().skip(1).take_while(|c| *c != ')').collect();
                out += &if inner.bytes().all(|b| b.is_ascii_digit()) { format!("√{inner}") } else { format!("√({inner})") };
            }
            '^' if c.peek().is_some_and(|c| c.is_ascii_digit() || *c == '-') => {
                while let Some(d) = c.next_if(|c| c.is_ascii_digit() || *c == '-') {
                    out.push(match d { '-' => '⁻', d => "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(d as usize - '0' as usize).unwrap_or(d) });
                }
            }
            x => out.push(x),
        }
    }
    out
}
/// Is it a formula, or something that a formula would change: 3 × 4, 2 1/3, a list?
fn formula(t: &str) -> Option<Expr> {
    let words = t.contains(['×', '÷', ':', '?', '%', '$']) || t.contains(", ") || t.contains("...") || t.contains(" or ") || t.contains(" and ") || t.contains("gcd") || mixed(t);
    // Whole numbers are worked out in the head, so 3 + 4 has to stay 3 + 4
    let letters = t.contains(|c: char| c.is_ascii_alphabetic()) || t.contains('/');
    if words || !letters { None } else { parse_math(t).ok() }
}
fn mixed(t: &str) -> bool {
    let w: Vec<&str> = t.split(' ').collect();
    w.windows(2).any(|w| w[0].bytes().all(|b| b.is_ascii_digit()) && !w[0].is_empty() && w[1].contains('/') && w[1].starts_with(|c: char| c.is_ascii_digit()))
}
/// For a step or an answer.
pub fn expr(t: &str) -> Expr {
    formula(t).unwrap_or_else(|| Expr::str(pretty(t)))
}
fn fraction(t: &str) -> bool {
    t.split_once('/').is_some_and(|(a, b)| [a, b].iter().all(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())))
}
/// For a sheet: fractions stand as fractions also between signs that no formula has.
fn show(t: &str) -> Boxes {
    if let Some(e) = formula(t) {
        return Boxes::Of(e);
    }
    if !t.split(' ').any(fraction) {
        return Boxes::Text(pretty(t));
    }
    // As a formula, not as a number: a number 3/8 may be shown as 0.375
    Boxes::Row(t.split(' ').map(|p| match parse_math(p) { Ok(e) if fraction(p) => Boxes::Of(e), _ => Boxes::Text(pretty(p)) }).collect())
}
fn question(e: &Exercise, task: bool) -> Boxes {
    match (e.task.is_empty() || !task, e.on.is_empty()) {
        (true, _) => show(&e.on),
        (_, true) => Boxes::Text(e.task.clone()),
        _ => Boxes::Column(vec![Boxes::Text(e.task.clone()), show(&e.on)], Side::Left),
    }
}
fn small(t: String) -> Boxes {
    Boxes::Look(Look { size: -1, ..Look::default() }, Box::new(Boxes::Text(t)))
}
pub fn exercise_boxes(e: &Expr) -> Result<Boxes, &'static str> {
    let x = one(e)?;
    let made = x.made();
    let mut all = vec![Boxes::Text(if made.task.is_empty() { "Work out:".into() } else { made.task })];
    if !made.on.is_empty() {
        all.push(show(&made.on));
    }
    all.push(small(format!("It comes again with {e}")));
    Ok(Boxes::Column(all, Side::Left))
}
/// Where the answer goes. The page puts a field in its place.
const LINE: &str = "______________";
pub fn sheet_boxes(e: &Expr) -> Result<Boxes, &'static str> {
    let s = sheet(e)?;
    let v = s.made();
    // What all have to do is said once
    let first = &v[0].1.task;
    let shared = v.iter().all(|(_, e)| e.task == *first && !e.on.is_empty());
    let task = if !shared { String::new() } else if first.is_empty() { "Work out:".into() } else { first.clone() };
    let rows = v.iter().enumerate().map(|(k, (_, e))| vec![Boxes::Text(format!("{}.", k + 1)), question(e, !shared), Boxes::Text(LINE.into())]).collect();
    let mut all = vec![Boxes::Look(Look { bold: true, size: 2, ..Look::default() }, Box::new(Boxes::Text(s.title()))), Boxes::Text("Name ______________________   Date ______________".into())];
    if shared {
        all.push(Boxes::Text(task));
    }
    all.push(Boxes::Grid(Grid { rows, sides: vec![Side::Right, Side::Left], gaps: [3, 3], ..Grid::default() }));
    // The page reads from this line which sheet it is
    all.push(small(format!("Sheet {}. The same sheet comes again with {e}", s.seed)));
    Ok(Boxes::Column(all, Side::Left))
}

// ---------- what can be done with them ----------
fn grid(rows: Vec<Vec<Expr>>) -> Expr {
    Expr::call("Grid", vec![Expr::list(rows.into_iter().map(Expr::list).collect())])
}
fn text(t: impl Into<String>) -> Expr {
    Expr::str(t.into())
}
fn the<T>(cx: &Cx, r: Result<T, &'static str>) -> R<T> {
    match r { Ok(v) => Ok(v), Err(t) => cx.refuse(No::Input, t) }
}
pub fn practice(cx: &mut Cx, a: &[Expr]) -> R {
    let v = Expr::call("ExerciseSheet", vec![a[0].clone(), a[2].clone(), a[3].clone(), a[1].clone()]);
    the(cx, sheet(&v))?;
    Ok(Out::Done(v))
}
pub fn single(cx: &mut Cx, a: &[Expr]) -> R {
    let v = Expr::call("Exercise", vec![a[0].clone(), a[1].clone(), Expr::from(1), a[2].clone()]);
    the(cx, one(&v))?;
    Ok(Out::Done(v))
}
pub fn topics(_: &mut Cx, _: &[Expr]) -> R {
    Ok(Out::Done(Expr::list(TOPICS.iter().map(|t| text(t.name)).collect())))
}
pub fn exercises_of(cx: &mut Cx, a: &[Expr]) -> R {
    let s = the(cx, sheet(&a[0]))?;
    Ok(Out::Done(Expr::list(s.made().into_iter().map(|x| x.0).collect())))
}
/// A fraction as text, because as a number it may be shown as a decimal.
fn key(s: &Sheet) -> Expr {
    grid(s.made().iter().enumerate().map(|(k, (_, e))| vec![text(format!("{}.", k + 1)), if fraction(e.answer.trim_start_matches('-')) { text(pretty(&e.answer)) } else { expr(&e.answer) }]).collect())
}
pub fn answer_key(cx: &mut Cx, a: &[Expr]) -> R {
    let s = the(cx, sheet(&a[0]))?;
    Ok(Out::Done(key(&s)))
}
pub fn with_answers(cx: &mut Cx, a: &[Expr]) -> R {
    let Out::Done(v) = practice(cx, a)? else { return Ok(Out::Same) };
    let s = the(cx, sheet(&v))?;
    let title = Expr::call("Style", vec![text(format!("Answers to sheet {}", s.seed)), Expr::sym("Bold")]);
    Ok(Out::Done(Expr::call("Column", vec![Expr::list(vec![v, title, key(&s)])])))
}
pub fn another_sheet(cx: &mut Cx, a: &[Expr]) -> R {
    let s = the(cx, sheet(&a[0]))?;
    Ok(Out::Done(call("ExerciseSheet", s.topic, s.level, s.seed + 1, s.count)))
}
const NONE: &str = "There is no exercise here to go on from. Ask for some first, such as: ten fraction exercises";
pub fn another(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].args_of("Out").is_some() {
        return cx.refuse(No::Input, NONE);
    }
    if a[0].args_of("ExerciseSheet").is_some() {
        return another_sheet(cx, a);
    }
    let x = the(cx, one(&a[0]))?;
    let (seed, number) = if x.number as i64 == LAST { (x.seed + 1, 1) } else { (x.seed, x.number + 1) };
    Ok(Out::Done(call("Exercise", x.topic, x.level, seed, number)))
}
pub fn harder(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].args_of("Out").is_some() {
        return cx.refuse(No::Input, NONE);
    }
    let up = |l: usize| (l + 1).min(2);
    if a[0].args_of("ExerciseSheet").is_some() {
        let s = the(cx, sheet(&a[0]))?;
        return if s.level == 2 { cx.refuse(No::Input, "This is the hardest level already") } else { Ok(Out::Done(call("ExerciseSheet", s.topic, if s.level == 3 { 2 } else { up(s.level) }, s.seed, s.count))) };
    }
    let x = the(cx, one(&a[0]))?;
    if x.level == 2 { cx.refuse(No::Input, "This is the hardest level already") } else { Ok(Out::Done(call("Exercise", x.topic, up(x.level), x.seed, x.number))) }
}
pub fn solution(cx: &mut Cx, a: &[Expr]) -> R {
    let e = the(cx, one(&a[0]))?.made();
    if cx.explains() {
        for s in &e.steps {
            cx.step(s.rule, expr(&s.from), expr(&s.to));
        }
    }
    Ok(Out::Done(text(pretty(&e.answer))))
}
pub fn hint(cx: &mut Cx, a: &[Expr]) -> R {
    let e = the(cx, one(&a[0]))?.made();
    let n = a[1].as_i64().unwrap_or(1).max(1) as usize;
    let Some(s) = e.steps.get(n - 1) else { return cx.refuse(No::Input, say!("There are {n} hints for this exercise. SolutionOf shows the whole way", n = e.steps.len())) };
    let (says, hint) = cx.rule(s.rule).unwrap_or(("", ""));
    let t = if hint.is_empty() { says } else { hint };
    let mut c = t.chars();
    let first = c.next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    let end = if t.ends_with(['.', '?']) { "" } else { "." };
    Ok(Out::Done(text(format!("{first}{}{end}", c.as_str()))))
}
fn typed(e: &Expr) -> String {
    e.as_str().map_or_else(|| quod_expr::plain(e), str::to_string)
}
pub fn check(cx: &mut Cx, a: &[Expr]) -> R {
    let e = the(cx, one(&a[0]))?.made();
    let (mark, says) = judge(&e, &typed(&a[1]));
    // A letter that is not of this exercise may still get a value, so nothing is said about it
    if mark == Mark::Unclear && a[1].as_str().is_none() && !a[1].is_number() {
        return cx.refuse(No::Input, "This cannot be read as an answer to the exercise. Put it in quotes, as you would write it on paper");
    }
    Ok(Out::Done(text(says)))
}
pub fn mark(cx: &mut Cx, a: &[Expr]) -> R {
    let v = the(cx, sheet(&a[0]))?.made();
    let given = a[1].args();
    if given.len() > v.len() {
        return cx.refuse(No::Input, say!("There are {n} answers for {m} exercises", n = given.len(), m = v.len()));
    }
    let mut right = 0;
    let mut rows = vec![];
    for (k, (_, e)) in v.iter().enumerate() {
        let t = given.get(k).map(typed).unwrap_or_default();
        let (m, says) = if t.trim().is_empty() { (Mark::Unclear, "No answer.".to_string()) } else { judge(e, &t) };
        right += (m == Mark::Right) as usize;
        rows.push(vec![text(format!("{}.", k + 1)), text(t), text(says)]);
    }
    let head = Expr::call("Style", vec![text(format!("{right} of {} right", v.len())), Expr::sym("Bold")]);
    Ok(Out::Done(Expr::call("Column", vec![Expr::list(vec![head, grid(rows)])])))
}

// ---------- what people type ----------
pub fn read_topic(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('-', " ");
    let t = t.strip_prefix("the ").unwrap_or(&t);
    let t = t.strip_prefix("simple ").or_else(|| t.strip_prefix("basic ")).unwrap_or(t);
    let hit = |t: &str| TOPICS.iter().find(|x| fold(x.name) == t || x.also.split('|').any(|w| fold(w) == t)).map(|x| text(x.name));
    hit(t).or_else(|| hit(&format!("{t}s"))).or_else(|| one_table(t))
}
/// `7 times table`, `7x table`, `times tables 7`, `the table of seven`.
fn one_table(t: &str) -> Option<Expr> {
    let t = t.replace("x table", " times table").replace("times tables", "table").replace("times table", "table").replace("tables", "table");
    let (a, b) = t.split_once("table")?;
    let n = format!("{} {}", a.trim(), b.trim().trim_start_matches("of ").trim_start_matches("the "));
    let n = read_count(n.trim())?.as_i64()?;
    topic(&format!("{n} times table")).map(|x| text(x.name))
}
/// For what there are no exercises, so that somebody learns what there is.
pub fn missing(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("").trim().trim_end_matches('?').to_string();
    if let Some(t) = read_topic(&t) { return practice(cx, &[t, Expr::from(10), text("mixed"), Expr::from(1)]) }
    // practice problems pythagoras; multiplication problems up to 12: the topic is known, the limit is not kept in silence
    let words: Vec<&str> = t.split_whitespace().collect();
    let filler = |w: &&str| ["problems", "problem", "questions", "exercises", "tasks", "sums", "some", "random", "a", "of", "on", "for", "about", "the", "with", "practice"].contains(w);
    let known = (1..=words.len().min(5)).rev().flat_map(|n| words.windows(n).enumerate().map(move |(k, w)| (k, n, w))).filter(|(_, _, w)| *w != ["table"]).find_map(|(k, n, w)| Some((read_topic(&w.join(" "))?, words[..k].to_vec(), words[k + n..].to_vec())));
    if let Some((topic, mut rest, behind)) = known {
        // A number in front is how many
        let count = rest.iter().position(|w| w.parse::<i64>().is_ok()).map(|k| rest.remove(k)).and_then(|w| w.parse().ok()).unwrap_or(10);
        rest.extend(behind);
        while rest.first().is_some_and(filler) { rest.remove(0); }
        if rest.iter().all(filler) { return practice(cx, &[topic, Expr::from(count), text("mixed"), Expr::from(1)]) }
        let topic = topic.as_str().unwrap_or("").to_string();
        return cx.refuse(No::Unsupported, quod_area::Say::raw(format!("There are exercises on {topic}, but \"{}\" cannot be asked for. The levels are easy, medium and hard: 10 easy {topic}", rest.join(" "))));
    }
    cx.refuse(No::Undefined, quod_area::Say::raw(format!("There are no exercises about \"{t}\" yet. There are {} topics, from times tables, fractions and percentages to equations, derivatives and integrals. Ask \"what can I practise\" for the list", TOPICS.len())))
}
pub fn own_hint(cx: &mut Cx, _: &[Expr]) -> R {
    cx.refuse(No::Unsupported, "Hints belong to the exercises that are made here. For a task of your own type the task itself, such as \"solve 3x - 7 = 2x + 5\": the answer comes with its steps, and you can stop reading after the first one")
}
/// `another one` speaks of the last result. Where there is none, Out[] stands for itself, and that is said here.
pub fn is_either(e: &Expr) -> bool {
    one(e).is_ok() || sheet(e).is_ok() || e.args_of("Out").is_some()
}
pub fn is_topic(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| topic(t).is_some())
}
pub fn is_level(e: &Expr) -> bool {
    level(e).is_some()
}
pub fn read_level(t: &str) -> Option<Expr> {
    Some(text(match &fold(t.trim())[..] {
        "easy" | "simple" | "basic" | "beginner" | "beginners" | "easier" | "very easy" => "easy",
        "medium" | "intermediate" | "normal" | "average" | "moderate" => "medium",
        "hard" | "difficult" | "challenging" | "advanced" | "harder" | "tricky" | "tough" | "very hard" => "hard",
        "mixed" | "from easy to hard" => "mixed",
        _ => return None,
    }))
}
/// Any number: how many a sheet can have is said by the sheet.
pub fn is_count(e: &Expr) -> bool {
    e.as_i64().is_some()
}
pub fn read_count(t: &str) -> Option<Expr> {
    const N: [&str; 21] = ["", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty"];
    let t = fold(t.trim());
    let n = match &t[..] {
        "a few" | "a couple of" | "several" => 5,
        "some" | "more" => 10,
        "a dozen" | "dozen" => 12,
        "zero" | "no" => 0,
        "thirty" => 30,
        "forty" => 40,
        "fifty" => 50,
        "a hundred" | "one hundred" | "hundred" => 100,
        t => t.parse().ok().or_else(|| N.iter().position(|n| !n.is_empty() && *n == t).map(|k| k as i64))?,
    };
    Some(Expr::from(n))
}
