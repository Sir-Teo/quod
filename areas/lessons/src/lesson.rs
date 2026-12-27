//! What is made of a sheet: the lesson to work with, the paper, the notebook, the notes for the teacher, and the report about files that a
//! class hands in.
use crate::judge::{agrees, judge, own, written, Mark};
use crate::sheets::{all, find, Sheet, NAMES};
use quod_area::document::{import, Kind};
use quod_area::tables::{Column, Table};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::{parse, Expr};
use std::collections::BTreeMap;

const DRAFT: &str = "Written for Quod and solved again by the engine, but not yet read by a teacher.";
/// Words that mean several lessons: the grade decides between them.
const GROUPS: [(&str, &[&str]); 3] = [
    ("fractions", &["equal fractions", "adding fractions", "multiplying fractions"]),
    ("algebra", &["linear equations", "straight lines", "quadratic equations"]),
    ("geometry", &["area and perimeter", "circles", "pythagoras"]),
];
/// The name of a lesson or of a group, from the words that somebody uses.
pub fn named(t: &str) -> Option<&'static str> {
    let t = t.trim().to_lowercase().replace('’', "'");
    let t = ["the ", "how to do ", "how to ", "solve ", "do ", "use ", "maths ", "math "].iter().fold(&*t, |t, w| t.strip_prefix(w).unwrap_or(t));
    GROUPS.iter().map(|g| g.0).find(|g| *g == t).or_else(|| NAMES.iter().find(|n| n.0 == t || n.2.split('|').any(|w| w == t)).map(|n| n.0))
}
/// Every name of a lesson, for the index.
pub fn names(f: &mut dyn FnMut(&str)) {
    GROUPS.iter().map(|g| g.0).chain(NAMES.iter().flat_map(|n| std::iter::once(n.0).chain(n.2.split('|')))).for_each(f);
}
pub fn is_topic(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| named(t) == Some(t))
}
fn text(t: impl Into<String>) -> Expr {
    Expr::str(t.into())
}
fn styled(t: impl Into<String>, s: &str) -> Expr {
    Expr::call("Style", vec![text(t), Expr::str(s)])
}
fn italic(t: impl Into<String>) -> Expr {
    Expr::call("Style", vec![text(t), Expr::sym("Italic")])
}
fn column(v: Vec<Expr>) -> Out {
    Out::Done(Expr::call("Column", vec![Expr::list(v)]))
}
/// The sheet that is meant. A group leaves a choice, and the grade makes it.
fn sheet(cx: &mut Cx, a: &[Expr], tell: bool) -> R<&'static Sheet> {
    let t = a[0].as_str().unwrap_or("");
    let grade = a.get(1).and_then(Expr::as_i64).unwrap_or(0);
    let within = |s: &Sheet| (s.grades[0]..=s.grades[1]).contains(&grade);
    let s = if let Some((_, v)) = GROUPS.iter().find(|g| g.0 == t) {
        let v: Vec<&Sheet> = v.iter().filter_map(|n| find(n)).collect();
        let s = v.iter().find(|s| within(s)).or(if grade > v[0].grades[1] { v.last() } else { v.first() }).copied();
        if tell && s.is_some() {
            cx.note(say!("There are {n} lessons about this: {names}", n = v.len(), names = v.iter().map(|s| s.name).collect::<Vec<_>>().join(", ")));
        }
        s
    } else { find(t) };
    let Some(s) = s else { return cx.refuse(No::Input, "This lesson is not there. Ask: which lessons are there") };
    if tell && grade != 0 && !within(s) {
        cx.note(say!("This one is meant for about grade {from} to {to}, and not for grade {grade}", from = s.grades[0], to = s.grades[1], grade = grade));
    }
    Ok(s)
}
fn task<'a>(cx: &mut Cx, s: &'a Sheet, k: &Expr) -> R<&'a crate::sheets::Task> {
    match k.as_i64().and_then(|k| usize::try_from(k).ok()).and_then(|k| k.checked_sub(1)).and_then(|k| s.tasks.get(k)) {
        Some(t) => Ok(t),
        None => cx.refuse(No::Input, say!("The lesson {name} has the tasks 1 to {n}", name = s.name, n = s.tasks.len())),
    }
}
fn head(s: &Sheet) -> Vec<Expr> {
    vec![styled(s.title, "Section"), text(format!("For about grade {} to {}. Needed before: {}.", s.grades[0], s.grades[1], s.needs)), italic(s.goal), text(s.read),
        text(format!("Example. {}", s.shown.0)), text(s.shown.1)]
}
/// The lesson to work with: a field and a button for every task. Nothing is told before somebody has tried.
/// In the order in which they are taught; behind a group comes what follows its last one.
pub fn next(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let name = a[0].as_str().unwrap_or("");
    let last = GROUPS.iter().find(|g| g.0 == name).map_or(name, |g| g.1[g.1.len() - 1]);
    match NAMES.iter().skip_while(|n| n.0 != last).nth(1) {
        Some(n) => lesson(cx, &[Expr::str(n.0), Expr::sym("Automatic")]),
        None => cx.refuse(No::Undefined, "This is the last lesson that there is"),
    }
}
/// A field for an answer, with the name that a screen reader says
fn field(typed: &Expr, name: String) -> Expr {
    Expr::call("InputField", vec![Expr::call("Dynamic", vec![typed.clone()]), Expr::sym("String"), Expr::call("Rule", vec![Expr::sym("FieldHint"), text(name)])])
}
pub fn lesson(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let s = sheet(cx, a, true)?;
    let (mut first, mut v) = (vec![], head(s));
    v.push(styled("Now you", "Subsection"));
    for (k, t) in s.tasks.iter().enumerate() {
        let k = k as i64 + 1;
        let (typed, help) = (Expr::sym(&format!("a{k}")), Expr::sym(&format!("h{k}")));
        let live = |e: Expr| Expr::call("Dynamic", vec![e]);
        let more = Expr::call("Set", vec![help.clone(), Expr::call("Plus", vec![help.clone(), Expr::from(1)])]);
        first.extend([Expr::call("Set", vec![typed.clone(), Expr::str("")]), Expr::call("Set", vec![help.clone(), Expr::from(0)])]);
        v.push(text(format!("{k}. {}", t.text)));
        v.push(Expr::call("Row", vec![Expr::list(vec![field(&typed, format!("Answer to task {k}")), Expr::call("Button", vec![text(format!("Help with {k}")), more])]), Expr::str("  ")]));
        v.push(live(Expr::call("LessonMark", vec![Expr::str(s.name), Expr::from(k), typed, help])));
    }
    v.push(italic(DRAFT));
    cx.note("Try first: a field marks your answer. The button gives two hints, and then the answer to somebody who has tried");
    cx.note(say!("Nothing is sent, and no name is asked. For a class: notebook for a lesson on {name}. On paper: printable sheet on {name}. For the teacher: lesson plan on {name}", name = s.name));
    let body = Expr::call("Column", vec![Expr::list(v)]);
    Ok(Out::Done(Expr::call("DynamicModule", vec![Expr::list(first), body])))
}
/// What stands below a field: the mark, the hints asked for, and the answer at the end.
fn below(said: String, mark: Mark, hints: &[&str], help: i64, end: Expr) -> Expr {
    let mut v: Vec<Expr> = Some(said).filter(|s| !s.is_empty()).map(text).into_iter().collect();
    // Whoever has it needs no more hints
    if mark != Mark::Right { v.extend(hints.iter().take(help.max(0) as usize).enumerate().map(|(k, h)| text(format!("Hint {}: {h}", k + 1)))) }
    if help > hints.len() as i64 { v.push(if mark == Mark::Empty { text("Write something first, even a guess. Then the answer opens.") } else { end }) }
    if v.len() > 1 { Expr::call("Column", vec![Expr::list(v)]) } else { v.pop().unwrap_or_else(|| text("")) }
}
pub fn mark(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let s = sheet(cx, &a[..1], false)?;
    let t = task(cx, s, &a[1])?;
    let (mark, said) = judge(cx, t, a[2].as_str().unwrap_or(""))?;
    Ok(Out::Done(below(said, mark, &t.hints, a[3].as_i64().unwrap_or(0), text(format!("Answer: {}. {}", written(t), t.way)))))
}
/// The same for a cell of a notebook, where the answer stands between quotes.
pub fn attempt(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let s = sheet(cx, &a[..1], false)?;
    let t = task(cx, s, &a[1])?;
    let (mark, said) = judge(cx, t, a[2].as_str().unwrap_or(""))?;
    Ok(Out::Done(text(if mark == Mark::Empty { "Write your answer between the last two quotes.".into() } else { said })))
}
pub fn hint(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let s = sheet(cx, &a[..1], false)?;
    let t = task(cx, s, &a[1])?;
    let n = a[2].as_i64().unwrap_or(1);
    match usize::try_from(n - 1).ok().and_then(|k| t.hints.get(k)) {
        Some(h) => Ok(Out::Done(text(*h))),
        None => cx.refuse(No::Input, say!("There are {n} hints for this task", n = t.hints.len())),
    }
}
/// The answers stand on the engine as well: it solves the task, and a sheet that says something else is refused.
fn solved(cx: &mut Cx, s: &Sheet, t: &crate::sheets::Task) -> R<()> {
    let v = parse(t.call).map_err(|_| ()).or_else(|()| cx.refuse(No::Input, say!("The call {call} cannot be read", call = t.call)))?;
    let v = cx.value(&v)?;
    if agrees(cx, t, &v)? { return Ok(()) }
    cx.refuse(No::Undefined, say!("The sheet {name} and the engine do not agree about: {task}", name = s.name, task = t.text))
}
pub fn answer(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let s = sheet(cx, &a[..1], false)?;
    let t = task(cx, s, &a[1])?;
    solved(cx, s, t)?;
    cx.note(say!("{way}", way = t.way));
    Ok(Out::Done(text(written(t))))
}
pub fn paper(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let s = sheet(cx, a, true)?;
    let mut v = vec![styled(s.title, "Section"), italic(s.goal), text(format!("Example. {}", s.shown.0)), text(s.shown.1)];
    for (k, t) in s.tasks.iter().enumerate() { v.extend([text(format!("{}. {}", k + 1, t.text)), text("________________________________")]) }
    cx.note(DRAFT);
    cx.note(say!("The answers: LessonKey[\"{name}\"]", name = s.name));
    Ok(column(v))
}
fn words(name: &str, v: Vec<String>) -> Column {
    Column { name: name.into(), kind: "text", unit: String::new(), values: Expr::list(v.into_iter().map(Expr::str).collect()), gaps: vec![] }
}
fn counts(name: &str, v: Vec<i64>) -> Column {
    Column { name: name.into(), kind: "number", unit: String::new(), values: Expr::ints(v), gaps: vec![] }
}
pub fn key(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let s = sheet(cx, a, true)?;
    for t in &s.tasks { solved(cx, s, t)? }
    let of = |f: &dyn Fn(&crate::sheets::Task) -> String| s.tasks.iter().map(f).collect::<Vec<_>>();
    Ok(Out::Done(Table::new(vec![counts("task", (1..=s.tasks.len() as i64).collect()), words("question", of(&|t| t.text.into())), words("answer", of(&written)), words("way", of(&|t| t.way.into()))]).expr(cx)?))
}
pub fn notes(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let s = sheet(cx, a, true)?;
    let mut v = vec![styled(format!("{}: for the teacher", s.title), "Section"), text(format!("For about grade {} to {}. Needed before: {}.", s.grades[0], s.grades[1], s.needs)), text(format!("Goal: {}", s.goal)), text(s.notes), styled("Slips to look out for", "Subsection")];
    for (k, t) in s.tasks.iter().enumerate() {
        v.push(text(format!("{}. {} Answer: {}.", k + 1, t.text, written(t))));
        v.extend(t.slips.iter().map(|(w, say)| text(format!("    {}: {say}", w.replace('-', "\u{2212}")))));
    }
    v.push(italic(DRAFT));
    Ok(column(v))
}
/// A notebook that a pupil saves and hands in: the answers stand in its cells.
pub fn notebook(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let s = sheet(cx, a, true)?;
    let cell = |t: String, style: &str| Expr::call("Cell", vec![text(t), Expr::str(style)]);
    let mut v = vec![cell(s.title.into(), "Title"), cell(s.goal.into(), "Text"), cell(s.read.into(), "Text"), cell(format!("Example. {}\n\n{}", s.shown.0, s.shown.1), "Text"),
        cell("Write each answer between the last two quotes and run the cell. If you are stuck, run the cell below it: 1 is the first hint, 2 the second.".into(), "Text")];
    for (k, t) in s.tasks.iter().enumerate() {
        let k = k + 1;
        v.push(cell(format!("{k}. {}", t.text), "Section"));
        v.push(cell(format!("LessonTry[\"{}\", {k}, \"\"]", s.name), "Input"));
        v.push(cell(format!("LessonHint[\"{}\", {k}, 1]", s.name), "Input"));
    }
    v.push(cell(DRAFT.into(), "Text"));
    cx.note("The answers are not in this file, but whoever looks for them finds them: LessonAnswer gives them to everybody. It is a help to practise, and no exam");
    cx.note("To keep it: NotebookSave[LessonNotebook[...], \"lesson.quod\"]. The files that a class hands in are read by: LessonReport[]");
    Ok(Out::Done(Expr::call("Notebook", vec![Expr::list(v)])))
}
fn listed(cx: &mut Cx, v: Vec<&'static Sheet>) -> R<Out> {
    let of = |f: &dyn Fn(&Sheet) -> String| v.iter().map(|s| f(s)).collect::<Vec<_>>();
    cx.note("Ask for one by its name, as: lesson on percentages. Or on paper: LessonPaper[\"percentages\"]");
    cx.note(DRAFT);
    Ok(Out::Done(Table::new(vec![words("lesson", of(&|s| s.name.into())), words("grades", of(&|s| format!("{} to {}", s.grades[0], s.grades[1]))), words("what it is for", of(&|s| s.goal.into()))]).expr(cx)?))
}
pub fn topics(cx: &mut Cx, _: &[Expr]) -> R<Out> {
    listed(cx, all().iter().collect())
}
pub fn for_grade(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let g = a[0].as_i64().unwrap_or(0);
    let v: Vec<_> = all().iter().filter(|s| (s.grades[0]..=s.grades[1]).contains(&g)).collect();
    if v.is_empty() { return cx.refuse(No::Input, "The lessons go from grade 2 to grade 10") }
    cx.note("Grades are only a guide, because schools differ. Look at what a lesson needs before");
    listed(cx, v)
}
// ---------- tasks of one's own ----------
pub fn try_first(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let hints = a[2].args();
    if hints.iter().any(|h| h.as_str().is_none()) { return cx.refuse(No::Input, "Every hint is a text in quotes: TryFirst[\"What is 7 times 8?\", 56, {\"7 times 7 is 49\"}]") }
    let (typed, help) = (Expr::sym("typed"), Expr::sym("help"));
    let live = |e: Expr| Expr::call("Dynamic", vec![e]);
    let set = |l: &Expr, v: Expr| Expr::call("Set", vec![l.clone(), v]);
    let row = Expr::call("Row", vec![Expr::list(vec![field(&typed, "Your answer".into()), Expr::call("Button", vec![Expr::str("Help"), set(&help, Expr::call("Plus", vec![help.clone(), Expr::from(1)]))])]), Expr::str("  ")]);
    let body = Expr::call("Column", vec![Expr::list(vec![a[0].clone(), row, live(Expr::call("TryMark", vec![a[1].clone(), typed.clone(), a[2].clone(), help.clone()]))])]);
    cx.note("The answer is locked and not secret: it stands in the text of this input, and in a notebook that holds it");
    Ok(Out::Done(Expr::call("DynamicModule", vec![Expr::list(vec![set(&typed, Expr::str("")), set(&help, Expr::from(0))]), body])))
}
pub fn try_mark(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let (mark, said) = own(cx, &a[0], a[1].as_str().unwrap_or(""))?;
    let hints: Vec<&str> = a[2].args().iter().filter_map(Expr::as_str).collect();
    let end = Expr::call("Row", vec![Expr::list(vec![Expr::str("Answer: "), a[0].clone()])]);
    Ok(Out::Done(below(said, mark, &hints, a[3].as_i64().unwrap_or(0), end)))
}
// ---------- what a class hands in ----------
/// What somebody tried: the lesson, the number of the task, the answer.
type Tried = (String, i64, String);
/// The attempts in the cells of a file.
fn attempts(name: &str, content: &str) -> Option<Vec<Tried>> {
    let n = import::import(name, content).ok()?.notebook;
    let mut v = vec![];
    for c in n.cells.iter().filter(|c| c.kind == Kind::Code && c.source.len() < 2000 && c.source.contains("LessonTry")) {
        let Ok(e) = parse(&c.source) else { continue };
        if let Some([t, k, typed]) = e.args_of("LessonTry") {
            if let (Some(t), Some(k), Some(typed)) = (t.as_str(), k.as_i64(), typed.as_str()) { v.push((t.into(), k, typed.into())) }
        }
    }
    Some(v)
}
struct Report {
    /// file, lesson, right, tried, tasks, what is open
    rows: Vec<(String, String, i64, i64, i64, String)>,
    /// lesson, task, answer: how many files, and what is said to it
    slips: BTreeMap<(String, i64, String), (i64, String)>,
}
/// Every answer is judged again, so what a file says about its own marks does not count.
fn judged(cx: &mut Cx, work: &[(String, Vec<Tried>)]) -> R<Report> {
    let mut r = Report { rows: vec![], slips: BTreeMap::new() };
    for (file, v) in work {
        // The last answer to a task counts
        let mut last: BTreeMap<&str, BTreeMap<i64, &str>> = BTreeMap::new();
        for (t, k, typed) in v { last.entry(t).or_default().insert(*k, typed); }
        for (t, tasks) in last {
            let Some(s) = find(t) else { continue };
            let (mut right, mut tried, mut open) = (0, 0, vec![]);
            for (k, t) in (1..).zip(&s.tasks) {
                cx.spend(1000)?;
                let typed = tasks.get(&k).copied().unwrap_or("");
                let (m, said) = judge(cx, t, typed)?;
                tried += (m != Mark::Empty) as i64;
                right += (m == Mark::Right) as i64;
                if m != Mark::Right { open.push(k.to_string()) }
                if m == Mark::Wrong { r.slips.entry((s.name.into(), k, typed.trim().into())).or_insert((0, said)).0 += 1 }
            }
            r.rows.push((file.clone(), s.name.into(), right, tried, s.tasks.len() as i64, open.join(", ")));
        }
    }
    Ok(r)
}
fn report_table(cx: &Cx, r: Report) -> R<Expr> {
    let (mut c, mut n): ([Vec<String>; 3], [Vec<i64>; 3]) = Default::default();
    for (f, l, right, tried, tasks, open) in r.rows {
        for (c, x) in c.iter_mut().zip([f, l, open]) { c.push(x) }
        for (n, x) in n.iter_mut().zip([right, tried, tasks]) { n.push(x) }
    }
    let ([f, l, open], [right, tried, tasks]) = (c, n);
    Table::new(vec![words("file", f), words("lesson", l), counts("right", right), counts("tried", tried), counts("tasks", tasks), words("still open", open)]).expr(cx)
}
fn slips_table(cx: &Cx, r: Report) -> R<Expr> {
    let mut v: Vec<_> = r.slips.into_iter().collect();
    v.sort_by_key(|s| std::cmp::Reverse(s.1.0));
    let of = |f: &dyn Fn(&((String, i64, String), (i64, String))) -> String| v.iter().map(f).collect::<Vec<_>>();
    let question = |s: &((String, i64, String), (i64, String))| find(&s.0.0).and_then(|l| l.tasks.get(s.0.1 as usize - 1)).map_or(String::new(), |t| t.text.into());
    Table::new(vec![counts("files", v.iter().map(|s| s.1.0).collect()), words("lesson", of(&|s| s.0.0.clone())), words("task", of(&|s| format!("{}. {}", s.0.1, question(s)))), words("answer", of(&|s| s.0.2.clone())), words("what is said to it", of(&|s| s.1.1.trim_start_matches("Not yet.").trim().into()))]).expr(cx)
}
/// `{"a.html" -> {{"percentages", 1, "15"}}}`
fn given(cx: &Cx, e: &Expr) -> R<Vec<(String, Vec<Tried>)>> {
    let one = |r: &Expr| -> Option<(String, Vec<Tried>)> {
        let [f, v] = r.args_of("Rule")? else { return None };
        let v = v.args_of("List")?.iter().map(|t| match t.args() { [t, k, a] => Some((named(t.as_str()?)?.to_string(), k.as_i64()?, a.as_str()?.to_string())), _ => None }).collect::<Option<Vec<_>>>()?;
        Some((f.as_str()?.into(), v))
    };
    match e.args().iter().map(one).collect() {
        Some(v) => Ok(v),
        None => cx.refuse(No::Input, "Write it as {\"one.html\" -> {{\"percentages\", 1, \"15\"}}}: for each file the lesson, the number of the task, and the answer in quotes"),
    }
}
pub fn report_of(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let w = given(cx, &a[0])?;
    let r = judged(cx, &w)?;
    Ok(Out::Done(report_table(cx, r)?))
}
pub fn slips_of(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let w = given(cx, &a[0])?;
    let r = judged(cx, &w)?;
    Ok(Out::Done(slips_table(cx, r)?))
}
/// The files of a folder that hold work for a lesson.
fn handed_in(cx: &mut Cx, folder: &str) -> R<Vec<(String, Vec<Tried>)>> {
    let names: Vec<_> = cx.list(folder)?.into_iter().filter(|f| !f.folder && [".html", ".quod", ".qd", ".txt", ".md", ".nb", ".ipynb"].iter().any(|e| f.name.to_lowercase().ends_with(e))).collect();
    if names.len() > 500 { return cx.refuse(No::Input, "At most 500 files at a time") }
    let (mut work, mut other) = (vec![], 0i64);
    for f in names {
        let path = if folder.is_empty() { f.name.clone() } else { format!("{}/{}", folder.trim_end_matches('/'), f.name) };
        if f.size > 20_000_000 { other += 1; continue }
        let b = cx.read(&path)?;
        cx.spend(b.len() as u64)?;
        match std::str::from_utf8(&b).ok().and_then(|t| attempts(&f.name, t)) { Some(v) if !v.is_empty() => work.push((f.name, v)), _ => other += 1 }
    }
    if work.is_empty() { return cx.refuse(No::Input, "There is no file here with the work of a lesson in it. Give a class LessonNotebook[\"percentages\"], and put the notebooks that come back into one folder; on the page, add them as files first") }
    if other > 0 { cx.note(say!("{n} other files hold no work for a lesson and were left out", n = other)) }
    cx.note("Every answer was marked again here. Only the names of the files are shown, and nothing leaves this machine");
    Ok(work)
}
pub fn report(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let w = handed_in(cx, a[0].as_str().unwrap_or(""))?;
    let r = judged(cx, &w)?;
    Ok(Out::Done(report_table(cx, r)?))
}
pub fn slips(cx: &mut Cx, a: &[Expr]) -> R<Out> {
    let w = handed_in(cx, a[0].as_str().unwrap_or(""))?;
    let r = judged(cx, &w)?;
    Ok(Out::Done(slips_table(cx, r)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use quod_area::document::{write, Notebook, Outputs};

    #[test]
    fn the_table_is_whole() {
        assert_eq!(all().len(), NAMES.len());
        for (s, n) in all().iter().zip(NAMES) {
            assert_eq!((s.name, s.grades), (n.0, n.1));
            assert!(![s.title, s.goal, s.needs, s.read, s.notes, s.shown.0, s.shown.1].contains(&""), "{}", s.name);
            assert!(s.tasks.len() >= 5, "{}", s.name);
            for t in &s.tasks {
                assert!(t.hints.len() == 2 && !t.way.is_empty() && !t.slips.is_empty() && t.slips.iter().all(|x| !x.1.is_empty()), "{}", t.text);
                assert!(parse(t.call).is_ok(), "{}", t.call);
            }
        }
        for g in GROUPS { assert!(g.1.iter().all(|n| find(n).is_some())) }
        // One word for one lesson
        let mut w: Vec<&str> = NAMES.iter().flat_map(|n| n.2.split('|').chain([n.0])).chain(GROUPS.map(|g| g.0)).collect();
        let n = w.len();
        w.sort();
        w.dedup();
        assert_eq!(w.len(), n);
    }
    /// The answers of a pupil come back out of the file that the notebook saves.
    #[test]
    fn a_saved_notebook_gives_the_answers_back() {
        let mut n = Notebook::new("Adding");
        n.push(Kind::Text, "Two sevenths");
        n.push(Kind::Code, "LessonTry[\"adding fractions\", 1, \"5/7\"]");
        n.push(Kind::Code, "LessonTry[\"adding fractions\", 2, \"2/5\"]");
        n.push(Kind::Code, "1 + 1");
        let v = attempts("ada.quod", &write(&n, Outputs::Omit)).unwrap();
        assert_eq!(v, [("adding fractions".to_string(), 1, "5/7".to_string()), ("adding fractions".into(), 2, "2/5".into())]);
    }
}
