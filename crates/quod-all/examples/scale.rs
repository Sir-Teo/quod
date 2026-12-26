//! 200 invented areas beside the real ones: how long the start and a question take, and how often questions become
//! ambiguous. `cargo run --release --example scale [areas]`; `scale start` measures the start alone, with no area, with
//! ours, and with 10, 50 and 200 more.
use quod_area::{Area, Basis, Cx, Entry, Out, R};
use quod_expr::Expr;
use quod_host::{index::Index, read::{wording, Reader}, table::Table, Nowhere, System};
use std::{collections::BTreeSet, sync::Arc, time::Instant};

fn first(_: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(a[0].clone()))
}
/// Common words of many fields, some of them used by several.
const WORDS: &str = "rate order degree number mean area volume density index class period phase field force power level range depth height weight speed ratio factor root angle axis base cell chain code color count curve cycle date distance edge energy error event exponent flow form frequency function gain gap grade graph group heat image length limit line load loss map mass matrix measure mode model moment node norm orbit pair part path pattern peak pitch plane point pole price pressure product profile rank reading region residue return rule sample scale score section sequence series set shape share sign size slope source span spread stage state step strength stress sum surface symbol table tension term test text tide time tone total trace track tree trend type unit value vector voltage wave width word year yield";
/// Names that things of different kinds share, or that are words of a question as well. Real tables are full of them.
const NAMES: &str = "mercury gold silver iron copper lead tin titanium jupiter saturn venus mars earth moon sun orange apple lemon peach olive rose violet lily iris ruby pearl amber jade java python basic london paris rome berlin athens boston cambridge victoria georgia jordan chad china turkey guinea jersey washington lincoln jackson houston phoenix columbia amazon nile delta cancer leo virgo libra gemini aries taurus aquarius bass drum horn viola crane seal swift robin falcon eagle jaguar puma mustang beetle hydrogen oxygen neon radon nickel cobalt newton pascal joule watt kelvin ohm darwin euler gauss mean light force pressure time water salt sugar rice corn cotton silk";
fn leak(s: String) -> &'static str {
    String::leak(s)
}
fn invented(n: usize) -> Vec<&'static Area> {
    let w: Vec<&str> = WORDS.split(' ').collect();
    let mut x = 88172645463325252u64;
    let mut roll = move |m: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % m as u64) as usize };
    (0..n).map(|a| {
        let kind = leak(format!("Thing{a}"));
        let own = leak(format!("thing{a}"));
        let mut e = vec![Entry::kind(kind, leak(format!("a {own}")), |e| e.as_str().is_some()).read(|t| t.strip_prefix("no").filter(|d| d.bytes().all(|b| b.is_ascii_digit()) && !d.is_empty()).map(Expr::str)).samples(Vec::leak(vec![("no5", "\"5\"")]))];
        for f in 0..40 {
            // Half of the phrases have a word of their own, as real ones do; the others live on common words
            let (p, q) = (w[roll(w.len())], w[roll(w.len())]);
            let ask = if f % 2 == 0 { format!("({p} {q}|{q} {p}{a}) of {{x}}") } else { format!("(term{a}x{f}|{p}) {q} & of {{x}} & [at {{y}}]") };
            e.push(Entry::run(leak(format!("F{a}x{f}[x: {kind}, y: Number = 1] -> {kind}")), "an invented function", Basis::Exact, first).cite("-").ask(Vec::leak(vec![leak(ask)])).examples(Vec::leak(vec![(leak(format!("F{a}x{f}[\"5\"]")), "\"5\"")])).laws(Vec::leak(vec!["True"])));
        }
        // Every second area brings a table
        if a % 2 == 0 {
            let names: Vec<&str> = NAMES.split(' ').collect();
            let rows: BTreeSet<&str> = (0..30).map(|_| names[roll(names.len())]).collect();
            let rows: String = rows.iter().map(|n| format!("{n}\t\t{}\t{}\n", roll(900) + 1, roll(900) + 1)).collect();
            let (p, q) = (w[roll(w.len())], w[roll(w.len())]);
            e.push(Entry::facts(leak(format!("Table{a}")), leak(format!("a row{a}|rows{a}")), leak(format!("#source\tinvented\tnone\t2026\nkey\tnames\tT{a}p:m:{p}\tT{a}q:kg:{q} {p}\n{rows}"))));
        }
        &*Box::leak(Box::new(Area::new(leak(format!("invented{a}")), "Invented", Vec::leak(e))))
    }).collect()
}
/// The best of twenty, in milliseconds: everything that a program does before it can answer. The index is there already, as it is
/// in a program that was built with these areas.
fn start(areas: &[&'static Area]) {
    let mut best = [f64::MAX; 5];
    let index = Index::new(Vec::leak(quod_host::index::make(areas, "").unwrap())).unwrap();
    for _ in 0..20 {
        let mut t = Instant::now();
        let mut lap = |k: usize| { best[k] = best[k].min(t.elapsed().as_secs_f64() * 1e3); t = Instant::now() };
        let table = Arc::new(Table::with(areas, index));
        lap(0);
        let registry = quod_host::link::registry(&table, Arc::new(Nowhere), None).unwrap();
        lap(1);
        let reader = Reader::new(table, "").unwrap();
        lap(2);
        let s = System { reader, registry, left_out: vec![], world: Arc::new(Nowhere) };
        std::hint::black_box(s.ask("what is the area of a circle with radius 3 cm"));
        lap(3);
        std::hint::black_box(s.ask("what is the area of a circle with radius 3 cm"));
        lap(4);
    }
    println!("{:3} areas: table {:.2}, registry {:.2}, reader {:.2}, first question {:.2}, the same again {:.2} ms", areas.len(), best[0], best[1], best[2], best[3], best[4]);
}
fn main() {
    if std::env::args().nth(1).is_some_and(|a| a == "start") {
        start(&[]);
        for n in [0, 10, 50, 200] {
            start(&[quod_all::AREAS, &invented(n)].concat());
        }
        return;
    }
    let n = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(200);
    let more = invented(n);
    let all: Vec<&'static Area> = quod_all::AREAS.iter().copied().chain(more.iter().copied()).collect();
    let t = Instant::now();
    let table = Arc::new(Table::new(&all, "").unwrap());
    let t1 = t.elapsed();
    let reader = Reader::new(table.clone(), "").unwrap();
    let t2 = t.elapsed();
    let registry = quod_host::link::registry(&table, Arc::new(Nowhere), None).unwrap();
    println!("{} areas, {} names, {:?} (phrase forms, words, most under one word)", all.len(), table.len(), reader.size());
    println!("start: table {t1:?}, reader {:?}, registry {:?}", t2 - t1, t.elapsed() - t2);
    let s = System { reader, registry, left_out: vec![], world: Arc::new(Nowhere) };
    // The questions of the real areas are read as before.
    let alone = quod_all::system();
    let (mut same, mut changed) = (0, vec![]);
    for q in quod_all::AREAS.iter().flat_map(|a| a.all()).flat_map(|e| e.examples_of()).filter(|q| !q.0.contains('[')) {
        let r = |s: &System| s.reader.read(q.0).readings.iter().map(|r| r.expr.to_string()).collect::<BTreeSet<_>>();
        if r(&alone) == r(&s) { same += 1 } else { changed.push(q.0) }
    }
    println!("questions of the real areas: {same} read as before, changed: {changed:?}");
    // Names that many tables share: how many meanings does a page have to show?
    let mut many = [0usize; 6];
    let (mut worst, mut most) = (String::new(), 0);
    for p in WORDS.split(' ') {
        for n in NAMES.split(' ') {
            let q = format!("{p} of {n}");
            let k = s.reader.read(&q).readings.len();
            many[k.min(5)] += 1;
            if k > most { (worst, most) = (q, k) }
        }
    }
    println!("\"word of name\": {} are not understood, {} mean one thing, {} two, {} three, {} four, {} more; the most is {most} ({worst})", many[0], many[1], many[2], many[3], many[4], many[5]);
    let t = Instant::now();
    let page = s.ask(&worst);
    println!("that page: {} answers worked out, {} named with a link, {:?}", page.answers.len(), page.more.len(), t.elapsed());
    // The two rules on the wordings of everybody
    let (mut asked, mut one, mut silent, mut longest) = (0, 0, 0, std::time::Duration::ZERO);
    let t = Instant::now();
    for f in s.reader.table.forms().filter(|f| f.prefix.is_empty()) {
        for (_, p) in &f.phrases {
            let q = wording(p, &f.names(), &|k| if s.reader.table.kinds[f.holes()[k].1].area.starts_with("inv") { "no5".into() } else { "2".into() });
            let start = Instant::now();
            let r = s.reader.read(&q).readings;
            longest = longest.max(start.elapsed());
            asked += 1;
            one += (r.len() == 1) as usize;
            // Counting words instead would have chosen one of these and said nothing.
            let c = s.reader.candidates(&q);
            let most = c.iter().map(|r| r.words.count_ones()).max();
            let best: BTreeSet<String> = c.iter().filter(|r| Some(r.words.count_ones()) == most).map(|r| r.expr.to_string()).collect();
            silent += (r.len() > 1 && best.len() == 1) as usize;
        }
    }
    println!("{asked} wordings: {one} have one reading, {silent} have several of which counting words would have picked one in silence");
    println!("{:?} for a question with both rules, longest {longest:?}", t.elapsed() / asked.max(1) as u32);
}
