//! `ask <question>...`, `page <question>...` (as the web page answers), `eval <expression>...`, `help <name>`, `docs <folder>` (the documentation; `docs --check` only looks for faults), `complete <part>`, `about <question>`, `check [area]` (gate, teeth, and what it changes for others), `gate [area]`, `teeth [area]`, `review [area]`, `lock`, `draw <question>`, `credits`, `score`, `size <costs> <core.wasm> <limit> [sizes]` (what each area and each crate costs the first download; it fails above the limit, and if a part has grown much since the join that wrote `sizes`), `sizes <costs>` (that file anew), `everyday [right|refused|unclear|wrong|each] [area]`, `depth` (counts the tasks of tests/depth and writes the table into docs/DEPTH.md), `depth [solved|refused|wrong|each] [field]` (those tasks), `answers <file> [part]...` and `retold <file> [part]...` (what is said to thousands of questions, to compare before and after a change; a part is docs, trust, ask/units or 1/20)
#![forbid(unsafe_code)]
use quod_host::{gate, help, page, System};
fn main() {
    // A reader that has seen enough, as in `quod-all page ... | head`, is no mistake
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| if p.to_string().contains("failed printing to stdout") { std::process::exit(0) } else { hook(p) }));
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.first().is_some_and(|w| w == "size") { size(&a[1..]) }
    if let [w, costs] = &a[..] { if w == "sizes" { return print!("{}", quod_all::size::sizes(&std::fs::read_to_string(costs).expect("a list of costs"))) } }
    // Where many questions are asked at a time, the seconds that each may take are its own
    if matches!(a.first().map(String::as_str), Some("docs" | "answers" | "gate" | "teeth" | "check" | "depth")) { quod_num::work::set_clock(quod_num::Busy::seconds) }
    // TRIAL=1 answers what waits for an expert, for the expert and the author
    let s = if matches!(a.first().map(String::as_str), Some("gate" | "teeth" | "check")) || std::env::var_os("TRIAL").is_some() { quod_all::trial() } else { quod_all::system() };
    s.left_out.iter().for_each(|(a, why)| eprintln!("The area {a} is left out: {why}"));
    let t = s.reader.table.clone();
    let rest = || a[1..].iter();
    let one = a.get(1).map_or("", String::as_str);
    match a.first().map(String::as_str) {
        Some("ask") => rest().for_each(|q| println!("{}", s.ask(q).text(&s.reader))),
        Some("page") => {
            let (cx, mut brain) = (quod_ask::Context { now: Some(1_798_718_400), ..quod_ask::Context::of_locale("en-GB", Some((2026, 12, 31))) }, s.kernel());
            rest().for_each(|q| { let (a, by) = quod_all::door::open(&s, q, &cx, &mut brain); let p = a.finish(&mut brain); println!("{by:?}\n{}", if std::env::var_os("JSON").is_some() { p.json() } else { p.text() }) })
        }
        Some("eval") => { let mut k = s.kernel(); rest().for_each(|q| match k.input(q) { Ok(r) => println!("{}   [{:?}]", r.show(), r.grade()), Err(m) => println!("{m}") }) }
        Some("help") => print!("{}", help::help(&t, one).unwrap_or("There is no such name\n".into())),
        Some("docs") => docs(one),
        Some("answers") => said(&s, &a[1..], &quod_all::answers::answers),
        Some("retold") => said(&s, &a[1..], &|_, v| quod_all::answers::retold(v)),
        Some("complete") => println!("{}", s.registry.complete(one).join(" ")),
        Some("about") => { let mut k = s.kernel(); if let Some(v) = s.reader.read(one).readings.first().and_then(|r| k.answer(&r.expr, page::limits(100_000_000)).value().ok().cloned()) { page::about(&s.reader, &v).iter().for_each(|f| println!("{}   {}", f.shown(), f.usage)) } }
        Some("credits") => help::credits(&t).iter().for_each(|c| println!("{c}")),
        Some("score") => help::score(&t).iter().for_each(|(n, x)| println!("{n:12} {} names ({} planned), {} wordings, {} laws, {} examples, {} reviewed", x[0], x[1], x[2], x[3], x[4], x[5])),
        Some("everyday") => everyday(&a[1..]),
        Some("depth") => depth(&a[1..]),
        Some("gate") => check(&s, one, &[gated], None),
        Some("teeth") => check(&s, one, &[teeth], None),
        Some("check") => check(&s, one, &[gated, teeth], Some(others)),
        // Ready to be put into reviewed.tsv of the area by a person who has read the entry and did not write it
        Some("review") => quod_all::DUE.lines().filter(|l| one.is_empty() || l.split('\t').next() == Some(one)).for_each(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            println!("{}\t{}\t<reader>\t<date>{}", f[1], f[2], if f[3].is_empty() { String::new() } else { format!("    # {}", f[3]) });
        }),
        Some("lock") => quod_all::lock::readings(&s).iter().for_each(|(a, text)| {
            let f = quod_all::lock::file(a);
            if std::fs::read_to_string(&f).unwrap_or_default() != *text {
                println!("{}", f.display());
                std::fs::write(f, text).expect("the folder can be written");
            }
        }),
        Some("freeze") => quod_all::frozen::calls(&s).iter().for_each(|(a, text)| {
            let f = quod_all::frozen::file(a);
            let old = std::fs::read_to_string(&f).unwrap_or_default();
            let new: String = text.split_inclusive('\n').filter(|l| !old.contains(*l)).collect();
            if !new.is_empty() {
                println!("{}: {} new", f.display(), new.lines().count());
                std::fs::create_dir_all(f.parent().expect("a folder")).and_then(|_| std::fs::write(&f, old + &new)).expect("the folder can be written");
            }
        }),
        Some("draw") => {
            let p = s.ask(one);
            let all = p.answers.iter().flat_map(|a| std::iter::once(&a.line).chain(&a.cards));
            match all.filter_map(|l| quod_host::draw::svg(l.record.value().ok()?, 400.0, &|e| t.say(e))).next() { Some(x) => println!("{x}"), None => println!("There is no picture") }
        }
        _ => println!("ask, page, eval, help, docs, complete, about, check, gate, teeth, review, lock, freeze, draw, credits, score, size, everyday, depth, answers or retold"),
    }
}
/// `scripts/build-web.sh` asks for it with what `quod-split` wrote.
fn size(a: &[String]) -> ! {
    let read = |f: &String| std::fs::read_to_string(f).unwrap_or_else(|e| { println!("{f}: {e}"); std::process::exit(2) });
    let [costs, core, limit, last @ ..] = a else { println!("size <costs> <core.wasm> <limit> [sizes]"); std::process::exit(2) };
    let costs = read(costs);
    let (text, fits) = quod_all::size::report(&costs, &std::fs::read(core).expect("the first half"), limit.parse().expect("a number of bytes"));
    print!("{text}");
    let grown = last.first().map_or(vec![], |f| quod_all::size::grown(&costs, &read(f)));
    grown.iter().for_each(|g| println!("{g}. If that has to be, its line in {} gets the reason; target/heavy.tsv has its functions", last[0]));
    std::process::exit((!fits || !grown.is_empty()) as i32)
}
/// The documentation, into the folder of this name; with --check it is only made and looked at.
fn docs(to: &str) {
    let start = std::time::Instant::now();
    let site = quod_all::docs::build(quod_all::shared(), &quod_all::docs::sources());
    site.faults.iter().for_each(|f| println!("    {f}"));
    site.unlike.iter().for_each(|f| println!("    the page and the kernel differ: {f}"));
    let size: usize = site.files.values().map(String::len).sum();
    println!("{} files, {} KB, {} answers, {} faults, {} names without a sentence or an example, {:.1} s", site.files.len(), size / 1000, site.answers, site.faults.len(), site.gaps.len(), start.elapsed().as_secs_f64());
    match to {
        "" | "--check" => println!("{}", site.gaps.join(" ")),
        to => quod_all::docs::write(&site, std::path::Path::new(to)).expect("the folder can be written"),
    }
    std::process::exit(!site.faults.is_empty() as i32);
}
/// What `make` says to the chosen questions, into the file that is named first.
fn said(s: &System, a: &[String], make: &dyn Fn(&System, &[String]) -> Vec<String>) {
    let start = std::time::Instant::now();
    let stop = |m: &str| -> ! { eprintln!("{m}"); std::process::exit(2) };
    let Some((to, only)) = a.split_first() else { stop("answers <file> [part]... or retold <file> [part]...") };
    // Before ten minutes of work, and not after them
    if let Err(e) = std::fs::write(to, "") { stop(&format!("{to}: {e}")) }
    let texts = quod_all::answers::questions(s, only).unwrap_or_else(|m| stop(&m));
    let lines = make(s, &texts);
    std::fs::write(to, lines.iter().map(|l| format!("{l}\n")).collect::<String>()).expect("it could be written a moment ago");
    println!("{} questions, {} lines, {:.1} s", texts.len(), lines.len(), start.elapsed().as_secs_f64());
}
/// How much of `tests/ask/everyday.tsv` is answered, and with the name of an outcome or an area those questions.
fn everyday(only: &[String]) {
    use quod_all::everyday::How;
    let (start, all) = (std::time::Instant::now(), quod_all::everyday::ask());
    let kinds = [How::Right, How::Refused, How::Unclear, How::Wrong];
    let word = |h: How| format!("{h:?}").to_lowercase();
    if !only.is_empty() {
        let named = |t: &quod_all::everyday::Told| only.iter().all(|w| *w == word(t.how) || w == t.area || w == "each");
        all.iter().filter(|t| named(t)).for_each(|t| println!("{}\t{}\t{}\t{}\t{}", word(t.how), t.area, t.question, t.want, t.said.replace('\n', " ")));
        return;
    }
    let row = |name: &str, of: &dyn Fn(&str) -> bool| {
        let n = kinds.map(|k| all.iter().filter(|t| t.how == k && of(t.area)).count());
        let sum: usize = n.iter().sum();
        println!("{name:14}{sum:6}{:7}{:9}{:16}{:7}{:7} %", n[0], n[1], n[2], n[3], 100 * n[0] / sum.max(1));
    };
    let there = |a: &str| quod_all::AREAS.iter().any(|x| x.name == a);
    let mut areas: Vec<&str> = all.iter().map(|t| t.area).collect();
    areas.dedup();
    println!("{:14}{:>6}{:>7}{:>9}{:>16}{:>7}", "", "asked", "right", "refused", "not understood", "wrong");
    areas.iter().filter(|a| there(a)).for_each(|a| row(a, &|x| x == *a));
    row("these areas", &there);
    areas.iter().filter(|a| !there(a)).for_each(|a| row(a, &|x| x == *a));
    row("areas to come", &|a| !there(a));
    row("all", &|_| true);
    println!("in {:.1} s", start.elapsed().as_secs_f64());
}
/// How much of `tests/depth` is solved. All of it writes the table; a field or an outcome shows its tasks and writes nothing.
fn depth(only: &[String]) {
    use quod_all::depth::{self, How};
    let start = std::time::Instant::now();
    std::panic::set_hook(Box::new(|_| {}));
    let word = |h: How| format!("{h:?}").to_lowercase();
    let outcome = |w: &str| ["solved", "refused", "wrong", "each"].contains(&w);
    let all: Vec<_> = depth::tasks().into_iter().filter(|t| only.iter().all(|w| outcome(w) || *w == t.field || *w == t.list)).collect();
    if all.is_empty() { println!("There is no such field"); std::process::exit(2) }
    let told = depth::ask(&all);
    if only.iter().any(|w| outcome(w)) {
        told.iter().filter(|t| only.iter().all(|w| !outcome(w) || w == "each" || *w == word(t.how))).for_each(|t| println!("{}\t{}\t{}\t{}\t{}{}", word(t.how), t.task.field, t.task.input.replace('\n', "\\n"), t.task.want, if t.graded && t.how == How::Wrong { "GRADED " } else { "" }, t.said));
        return;
    }
    let table = depth::table(&told);
    print!("{table}");
    let known = depth::known();
    told.iter().filter(|t| t.how == How::Wrong && !known.contains_key(&t.task.input)).for_each(|t| println!("wrong and not known: {}: {}", t.task.input, t.said));
    if only.is_empty() {
        let f = depth::folder().join("../../docs/DEPTH.md");
        let (from, to) = ("<!-- table: quod-all depth writes it -->\n", "<!-- end -->");
        let text = std::fs::read_to_string(&f).expect("docs/DEPTH.md");
        let (head, rest) = text.split_once(from).expect("a place for the table");
        std::fs::write(&f, format!("{head}{from}{table}{to}{}", rest.split_once(to).expect("an end of the table").1)).expect("the file can be written");
    }
    println!("{} tasks in {:.1} s", told.len(), start.elapsed().as_secs_f64());
}
/// For one area or for all, and the exit code says whether something is wrong. What areas change for others is asked once.
fn check(s: &System, only: &str, what: &[fn(&System, &str) -> usize], last: Option<fn(&str) -> usize>) {
    static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    std::panic::set_hook(Box::new(|p| *LAST.lock().unwrap() = p.to_string()));
    let v: Vec<&str> = s.reader.table.areas.iter().map(|a| a.name).filter(|n| only.is_empty() || *n == only).collect();
    // The gate looks for panics of the areas; this one is its own
    let one = |f: &fn(&System, &str) -> usize, n: &str| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(s, n))).unwrap_or_else(|_| { println!("{n:12} the check itself stopped: {}", LAST.lock().unwrap()); 1 });
    let bad: usize = v.iter().flat_map(|n| what.iter().map(|f| one(f, n))).sum::<usize>() + last.map_or(0, |f| f(only)) + s.left_out.iter().filter(|l| only.is_empty() || l.0 == only).count();
    if v.is_empty() {
        println!("There is no area {only}, or it is left out");
    }
    std::process::exit((bad > 0 || v.is_empty()) as i32);
}
fn gated(s: &System, n: &str) -> usize {
    let start = quod_num::Busy::start();
    let mut r = gate::check(s, n);
    r.faults.extend(quod_all::lock::unknown_rules(s, n));
    println!("{n:12} {:5} checks {:3} faults  {:?}", r.checks, r.faults.len(), start.took());
    r.faults.iter().for_each(|f| println!("    {f}"));
    r.open.iter().for_each(|f| println!("    has several readings: {f}"));
    r.gaps.iter().for_each(|f| println!("    look at: {f}"));
    if !r.unread.is_empty() {
        println!("    not reviewed by a second reader: {} entries, which quod-all review {n} lists", r.unread.len());
    }
    r.faults.len()
}
fn teeth(s: &System, n: &str) -> usize {
    let start = quod_num::Busy::start();
    let (v, tried) = gate::teeth(s, n);
    println!("{n:12} {tried} wrong answers planted, {} not noticed  {:?}", v.len(), start.took());
    v.iter().for_each(|f| println!("    {f}"));
    v.len()
}
/// What an area changes for the others: questions that are read as something else now, and calls saved long ago.
/// Asked as the program is delivered, where an entry that waits for its reader is off.
/// Without a name, all of it for all areas.
fn others(n: &str) -> usize {
    let s = quod_all::shared();
    let start = quod_num::Busy::start();
    let kept = s.reader.table.areas.iter().map(|a| a.name).filter(|a| n.is_empty() || *a == n);
    let mut v: Vec<String> = kept.flat_map(|a| quod_all::frozen::faults(s, &std::fs::read_to_string(quod_all::frozen::file(a)).unwrap_or_default())).collect();
    for (a, text) in quod_all::lock::readings(s).into_iter().filter(|(a, _)| *a != n) {
        let old = std::fs::read_to_string(quod_all::lock::file(a)).unwrap_or_default();
        // A question that is in no file yet belongs to somebody who is still at work
        let was = |l: &str| { let q = l.split('\t').next(); old.lines().find(|o| o.split('\t').next() == q) };
        v.extend(text.lines().filter_map(|l| was(l).filter(|o| *o != l).map(|o| format!("{a}: {l}\n        before: {o}"))));
    }
    println!("{:12} {} questions of others or saved calls are read as something else  {:?}", if n.is_empty() { "all" } else { n }, v.len(), start.took());
    v.iter().for_each(|f| println!("    {f}"));
    v.len()
}
