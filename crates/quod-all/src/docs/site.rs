//! The pages themselves: what stands on which, and that every link leads somewhere.
use super::guide::{self, Block, Guide};
use super::html::{bare, encoded, sentence, Html};
use super::run::{self, Answers, Job};
use super::sheet::{self, fields, Example, Sheet, State, NAME};
use super::show::{How, Shown};
use super::topics::{self, Topic, COMMON};
use super::tutorial::{self, Tutorial};
use quod_host::table::{Does, Form, KindRow, Table};
use quod_host::System;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

pub struct Site {
    /// Name and text, in the folder of the documentation.
    pub files: BTreeMap<String, String>,
    /// What has to be put right before the pages go out.
    pub faults: Vec<String>,
    /// Names that compute something and have no sentence, or no example.
    pub gaps: Vec<String>,
    /// Examples where the page of the program and the kernel do not say the same. They are left out of the pages.
    pub unlike: Vec<String>,
    /// How many answers were worked out.
    pub answers: usize,
}
/// Examples that a page shows at once behind its first one; the others stand behind one click.
const FIRST: usize = 3;
/// Ways to call a function that stand above its first example.
const CALLS: usize = 4;
/// Whoever needs more finds them at the other names.
const EXAMPLES: usize = 14;

struct Subject {
    slug: String,
    title: String,
    sentence: String,
    names: Vec<&'static str>,
}
struct World<'a> {
    s: &'a System,
    t: &'a Table,
    sheets: BTreeMap<&'static str, Sheet<'a>>,
    order: Vec<&'static str>,
    subjects: Vec<Subject>,
    guides: Vec<Guide>,
    tutorials: Vec<Tutorial>,
    topics: Vec<Topic>,
    answers: Answers,
    /// Which guides speak of a name.
    told: HashMap<&'static str, Vec<usize>>,
    /// Which names speak of a name.
    speaks: HashMap<&'static str, Vec<&'static str>>,
    /// The areas with rules, each with its rules and the examples whose working names them.
    rules: Vec<(&'static quod_area::Area, Vec<Rule>)>,
}
/// A rule with the examples whose working names it.
struct Rule {
    entry: &'static quod_area::Entry,
    at_work: Vec<&'static str>,
}
pub fn file(name: &str) -> String {
    format!("ref/{}.html", name.replace('$', "_"))
}
pub fn rule_file(name: &str) -> String {
    format!("rule/{name}.html")
}
/// The rules of all areas, each with up to two examples.
fn rules(s: &System) -> Vec<(&'static quod_area::Area, Vec<Rule>)> {
    let areas = &s.reader.table.areas;
    // Every calculation needs a deep stack, and areas have nothing to do with each other
    let used: Vec<_> = std::thread::scope(|t| {
        let all: Vec<_> = areas.iter().map(|a| std::thread::Builder::new().stack_size(1 << 28).spawn_scoped(t, || quod_host::rules::at_work(s, a.name)).expect("a thread")).collect();
        all.into_iter().map(|t| t.join().expect("nobody panics")).collect()
    });
    areas.iter().zip(used).map(|(a, used)| {
        let of = |n: &str| used.iter().filter(|(_, v)| v.contains(&n)).map(|u| u.0).take(2).collect();
        (*a, a.all().filter(|e| matches!(e.body, quod_area::Body::Rule(..))).map(|e| Rule { entry: e, at_work: of(e.signature()) }).collect::<Vec<_>>())
    }).filter(|a| !a.1.is_empty()).collect()
}
/// Everything that stands on the pages, before an answer is worked out.
struct Gathered<'a> {
    sheets: BTreeMap<&'static str, Sheet<'a>>,
    order: Vec<&'static str>,
    guides: Vec<Guide>,
    tutorials: Vec<Tutorial>,
    topics: Vec<Topic>,
    rules: Vec<(&'static quod_area::Area, Vec<Rule>)>,
    /// The examples of all of them, each once.
    jobs: Vec<Job>,
    faults: Vec<String>,
}
fn gathered<'a>(s: &'a System, from: &Path) -> Gathered<'a> {
    let t = &*s.reader.table;
    let mut faults = vec![];
    let order = sheet::names(s);
    let sheets: BTreeMap<&'static str, Sheet> = order.iter().filter_map(|n| Some((*n, sheet::sheet(s, n)?))).collect();
    let (topics, bad) = topics::all(s);
    faults.extend(bad);
    let is_name = |n: &str| sheets.contains_key(n);
    let guides = files(&from.join("guides"), "md", &mut faults, &|n, g, text| guide::read(n, g, text, &is_name));
    let tutorials = files(&from.join("tutorials"), "quod", &mut faults, &tutorial::read);
    let mut jobs: BTreeMap<String, Job> = BTreeMap::new();
    let mut job = |text: &str, how: How, want| {
        let j = jobs.entry(text.into()).or_insert(Job { text: text.into(), how, want });
        j.how = if how == How::Whole { how } else { j.how };
        j.want = j.want.or(want);
    };
    sheets.values().for_each(|p| shown(p).enumerate().for_each(|(k, e)| job(&e.text, if k == 0 { How::Whole } else { How::Short }, None)));
    guides.iter().for_each(|g| g.blocks.iter().for_each(|b| if let Block::Example { text, .. } = b { job(text, How::Short, None) }));
    topics.iter().for_each(|t| t.questions.iter().for_each(|(q, want)| job(q, How::Short, *want)));
    fields(sheet::OPTIONS).for_each(|f| job(&option_example(t, f[0], f[2]), How::Short, None));
    let rules = rules(s);
    rules.iter().flat_map(|a| &a.1).flat_map(|r| &r.at_work).for_each(|q| job(q, How::Whole, None));
    Gathered { sheets, order, guides, tutorials, topics, rules, jobs: jobs.into_values().collect(), faults }
}
/// The questions that the pages answer.
pub fn jobs(s: &System, from: &Path) -> Vec<Job> {
    gathered(s, from).jobs
}
pub fn build(s: &System, from: &Path) -> Site {
    let t = &*s.reader.table;
    let Gathered { sheets, order, guides, tutorials, topics, rules, jobs, faults } = gathered(s, from);
    let answers = run::all(s, &jobs);
    let subjects = subjects(t, &sheets, &order);
    let mut w = World { s, t, sheets, order, subjects, guides, tutorials, topics, answers, told: HashMap::new(), speaks: HashMap::new(), rules };
    w.connect();
    let mut site = Site { files: BTreeMap::new(), faults, gaps: vec![], unlike: vec![], answers: jobs.len() };
    w.check(&mut site);
    w.pages(&mut site);
    links(&mut site);
    site
}
/// Guides or tutorials, in the order of their list. One that is not in it, or not there, is a fault.
fn files<T>(folder: &Path, end: &str, faults: &mut Vec<String>, read: &dyn Fn(&str, &str, &str) -> Result<T, String>) -> Vec<T> {
    let list = guide::order(&std::fs::read_to_string(folder.join("order.txt")).unwrap_or_default());
    let there: BTreeSet<String> = std::fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|f| f.path().file_name()?.to_str()?.strip_suffix(&format!(".{end}")).map(String::from)).collect();
    faults.extend(there.iter().filter(|n| !list.iter().any(|l| l.1 == **n)).map(|n| format!("{n}.{end} is not in order.txt")));
    list.iter().filter_map(|(group, name)| {
        let text = std::fs::read_to_string(folder.join(format!("{name}.{end}"))).map_err(|e| e.to_string());
        text.and_then(|t| read(name, group, &t)).map_err(|e| faults.push(format!("{name}.{end}: {e}"))).ok()
    }).collect()
}
fn shown<'p>(p: &'p Sheet) -> impl Iterator<Item = &'p Example> {
    let main = p.examples.iter().filter(|e| !e.refused && e.option.is_none()).take(EXAMPLES);
    main.chain(p.examples.iter().filter(|e| !e.refused && e.option.is_some()).take(EXAMPLES)).chain(p.examples.iter().filter(|e| e.refused).take(6)).filter(|_| p.state == State::Works)
}
fn option_example(t: &Table, option: &str, value: &str) -> String {
    let used: Vec<&str> = sheet::pictures(t).into_iter().filter(|p| quod_graphics::known(p).contains(&option)).collect();
    sheet::shown_with(option, value, &used)
}
fn subjects(t: &Table, sheets: &BTreeMap<&'static str, Sheet>, order: &[&'static str]) -> Vec<Subject> {
    let rows: Vec<Vec<&str>> = fields(sheet::SUBJECTS).collect();
    let row = |slug: &str| rows.iter().find(|r| r[0] == slug);
    // An area that has the name of a subject is that subject: its names stand there once
    let areas = t.areas.iter().map(|a| (a.name, a.title)).filter(|a| row(a.0).is_none_or(|r| r[1].is_empty()));
    rows.iter().filter(|r| !r[1].is_empty()).map(|r| (r[0], r[1])).chain(areas).chain([("other", "More names")]).map(|(slug, title)| Subject {
        slug: slug.into(),
        title: title.into(),
        sentence: row(slug).map_or(String::new(), |r| r[2].into()),
        names: order.iter().copied().filter(|n| sheets[n].subject == slug).collect(),
    }).filter(|s| !s.names.is_empty()).collect()
}
/// Names of functions in a text: capital letter, no quotes around it.
fn mentions(t: &str) -> impl Iterator<Item = &str> {
    t.split('"').step_by(2).flat_map(|t| t.split(|c: char| !c.is_ascii_alphanumeric() && c != '$')).filter(|w| w.starts_with(|c: char| c.is_ascii_uppercase() || c == '$') && w.len() > 1)
}
impl World<'_> {
    fn connect(&mut self) {
        let mut speaks: HashMap<&'static str, Vec<&'static str>> = HashMap::new();
        for (n, p) in &self.sheets {
            // What an example happens to use is not related to it
            let texts = p.calls.iter().flat_map(|c| [c.0.as_str(), c.1.as_str()]).chain(p.lede.split_once(' ').map(|l| l.1)).chain(p.forms.iter().filter_map(|f| match f.entry.body { quod_area::Body::Means(m) => Some(m), _ => None })).chain(p.forms.iter().flat_map(|f| f.entry.laws.iter().copied()));
            for m in texts.flat_map(mentions).filter_map(|m| self.sheets.get(m)).filter(|m| m.name != *n) {
                let v = speaks.entry(n).or_default();
                if !v.contains(&m.name) {
                    v.push(m.name);
                }
            }
        }
        self.speaks = speaks;
        for (k, g) in self.guides.iter().enumerate() {
            let names = g.blocks.iter().flat_map(|b| match b {
                Block::Names(v) => v.clone(),
                Block::Text(t) => t.split('`').skip(1).step_by(2).map(String::from).collect(),
                Block::Example { text, .. } => mentions(text).map(String::from).collect(),
                _ => vec![],
            });
            for n in names {
                if let Some(p) = self.sheets.get(n.as_str()) {
                    let v = self.told.entry(p.name).or_default();
                    if !v.contains(&k) {
                        v.push(k);
                    }
                }
            }
        }
    }
    fn answer(&self, text: &str) -> &Shown {
        &self.answers[text]
    }
    fn check(&self, site: &mut Site) {
        for (n, p) in &self.sheets {
            // What only stands inside the calls of others, and what is switched off, promises nothing
            if p.state == State::Works && (p.lede.is_empty() || p.lede == NAME || p.examples.iter().all(|e| e.refused)) {
                site.gaps.push(n.to_string());
            }
            for e in shown(p) {
                let a = self.answer(&e.text);
                if let Some(k) = &a.unlike {
                    site.unlike.push(format!("{} — the kernel says {k}", e.text));
                }
                match &a.refused {
                    Some(m) if !e.refused && a.unlike.is_none() => site.faults.push(format!("{n}: {} is refused: {m}", e.text)),
                    None if e.refused && a.unlike.is_none() => site.faults.push(format!("{n}: {} is answered and was to be refused", e.text)),
                    None if a.is_empty() => site.faults.push(format!("{n}: {} shows nothing", e.text)),
                    _ => {}
                }
            }
        }
        for g in &self.guides {
            for b in &g.blocks {
                let Block::Example { text, refused } = b else { continue };
                let a = self.answer(text);
                if a.refused.is_some() != *refused || a.is_empty() {
                    site.faults.push(format!("guide {}: {text} {}", g.name, a.refused.as_ref().map_or(if a.is_empty() { "shows nothing".into() } else { "is answered and was to be refused".into() }, |m| format!("is refused: {m}"))));
                }
            }
        }
        for t in &self.topics {
            if self.questions(t).count() < 3 {
                site.faults.push(format!("topic {}: fewer than three questions are answered", t.name));
            }
        }
    }
    /// The questions of a topic that are answered as they should be.
    fn questions<'t>(&'t self, t: &'t Topic) -> impl Iterator<Item = (&'t str, &'t Shown)> {
        t.questions.iter().map(|q| (q, self.answer(&q.0))).filter(|((_, want), a)| !a.wrong && !a.is_empty() && (a.refused.is_none() || *want == Some("refuse"))).map(|(q, a)| (q.0.as_str(), a))
    }
    fn href(&self, root: &str, name: &str) -> String {
        format!("{root}{}", file(name))
    }
    fn name(&self, h: &mut Html, root: &str, name: &str) {
        h.put("<a class=\"name\"").attr("href", &self.href(root, name)).put(">").code(name).put("</a>");
    }
    /// A link in a guide or a tutorial: a name, `guide:x`, `tutorial:x`, or a file of the documentation.
    fn target(&self, root: &str, to: &str) -> Option<String> {
        if let Some(g) = to.strip_prefix("guide:") {
            return self.guides.iter().any(|x| x.name == g).then(|| format!("{root}guide/{g}.html"));
        }
        if let Some(g) = to.strip_prefix("tutorial:") {
            return self.tutorials.iter().any(|x| x.name == g).then(|| format!("{root}tutorial/{g}.html"));
        }
        if let Some(f) = to.strip_prefix("docs/") {
            return Some(format!("{root}{f}"));
        }
        self.sheets.get(to.split('[').next().unwrap_or(to)).filter(|_| !to.contains(' ')).map(|p| self.href(root, p.name))
    }
    /// Names with their sentences.
    fn table(&self, h: &mut Html, root: &str, names: &[&'static str]) {
        h.put("<dl class=\"names\">");
        for n in names {
            let Some(p) = self.sheets.get(n) else { continue };
            h.put("<div><dt>");
            self.name(h, root, n);
            h.put("</dt><dd>").words(&brief(p)).put(match p.state { State::Works => "", State::Planned if p.lede.starts_with("not offered") => "", State::Planned => " <span class=\"dim\">(not yet)</span>", State::Off(_) => " <span class=\"dim\">(switched off)</span>" }).put("</dd></div>");
        }
        h.put("</dl>");
    }
    fn example(&self, h: &mut Html, text: &str, whole: bool) {
        example(h, text, self.answer(text), whole);
    }
    /// The examples that go onto the page of a name.
    fn good<'p>(&'p self, p: &'p Sheet) -> impl Iterator<Item = &'p Example> {
        shown(p).filter(|e| self.answer(&e.text).unlike.is_none())
    }
    fn pages(&self, site: &mut Site) {
        for p in self.sheets.values() {
            let title = format!("{} · Quod", p.name);
            let mut h = self.sheet(p);
            h.light(50_000);
            put(site, file(p.name), page("../", &title, &sentence(&bare(&p.lede)), "sheet", &h));
        }
        for g in &self.guides {
            let h = self.guide(g, &mut site.faults);
            put(site, format!("guide/{}.html", g.name), page("../", &format!("{} · Quod", g.title), &guide::plain(&g.summary), "guide", &h));
        }
        let results = self.tutorials.iter().map(|t| tutorial::results(self.s, t, &crate::everyday::context()));
        // A session needs a deep stack, as every calculation does
        let results: Vec<_> = std::thread::scope(|s| std::thread::Builder::new().stack_size(1 << 28).spawn_scoped(s, || results.collect()).expect("a thread").join().expect("nobody panics"));
        for (t, (cells, bad)) in self.tutorials.iter().zip(results) {
            site.faults.extend(bad);
            let h = self.tutorial(t, &cells, &mut site.faults);
            put(site, format!("tutorial/{}.html", t.name), page("../", &format!("{} · Quod", t.title), &guide::plain(&t.summary), "guide", &h));
            site.files.insert(format!("tutorial/{}.quod", t.name), t.source.clone());
        }
        for t in &self.topics {
            put(site, format!("examples/{}.html", t.name), page("../", &format!("{} · Examples · Quod", t.title), t.sentence, "topic", &self.topic(t)));
        }
        for (a, v) in &self.rules {
            for r in v {
                let says = sentence(r.entry.usage);
                if r.at_work.is_empty() {
                    site.faults.push(format!("the working of no example of {} names the rule {}", a.name, r.entry.signature()));
                }
                put(site, rule_file(r.entry.signature()), page("../", &format!("{} · Quod", r.entry.signature()), &says, "sheet", &self.rule(a, r)));
            }
        }
        put(site, "rules.html".into(), page("", "Rules of a working · Quod", "The steps that a working of Quod can name, each with a sentence and an example.", "index", &self.rule_list()));
        put(site, "examples.html".into(), page("", "Examples · Quod", "Questions to tap: school, money, cooking, dates, science and the world, each with its answer.", "hub", &self.examples()));
        put(site, "names.html".into(), page("", "Functions · Quod", "Every function of Quod by subject.", "index", &self.names()));
        put(site, "letters.html".into(), page("", "Functions by letter · Quod", "Every function of Quod in the order of the alphabet.", "index", &self.letters()));
        put(site, "learn.html".into(), page("", "Learn · Quod", "Tutorials that open as notebooks, and a guide for each subject.", "learn", &self.learn()));
        put(site, "kinds.html".into(), page("", "What an argument can be · Quod", "The kinds of values that functions of Quod take, with an example of each.", "index", &self.kinds()));
        put(site, "index.html".into(), page("", "Documentation · Quod", "What Quod can do and how to ask for it: guides, tutorials, examples by topic, and a page for every function.", "home", &self.home()));
        site.files.insert("search.js".into(), self.search());
    }
    // ---------- rules ----------
    fn rule(&self, a: &quod_area::Area, r: &Rule) -> Html {
        let mut h = Html::new();
        h.put("<p class=\"path\">").link("../names.html", "Functions").put(" <span aria-hidden=\"true\">/</span> ").link("../rules.html", "Rules").put(" <span aria-hidden=\"true\">/</span> ").link(&format!("../rules.html#{}", a.name), a.title).put("</p>\n<h1>").text(r.entry.signature()).put("</h1>\n<p class=\"lede\">").prose(&sentence(r.entry.usage)).put("</p>\n<p>This is the name of one step. When Quod shows how it got an answer, each line says by which rule it follows.</p>");
        if !r.entry.hint.is_empty() {
            h.part("hint", "As a hint", Html::new().put("<p>").prose(&sentence(r.entry.hint)).put("</p>"));
        }
        let mut b = Html::new();
        r.at_work.iter().for_each(|q| self.example(&mut b, q, true));
        h.part("examples", "Where it is used", &b);
        leaf(&h, &Html::new())
    }
    fn rule_list(&self) -> Html {
        let mut h = Html::new();
        h.put("<p class=\"path\">").link("names.html", "Functions").put("</p>\n<h1>Rules of a working</h1>\n<p class=\"lede\">").text(&format!("{} rules. A working names one of them on each line, and so do the hints of an exercise.", self.rules.iter().map(|a| a.1.len()).sum::<usize>())).put("</p>\n");
        for (a, v) in &self.rules {
            let first: Vec<&str> = v.iter().take(6).map(|r| r.entry.signature()).collect();
            let mut b = Html::new();
            b.put("<dl class=\"names\">");
            for r in v {
                b.put("<div><dt><a class=\"name\"").attr("href", &rule_file(r.entry.signature())).put(">").code(r.entry.signature()).put("</a></dt><dd>").prose(&sentence(r.entry.usage)).put("</dd></div>");
            }
            b.put("</dl>");
            h.fold(Some(a.name), a.title, &first.join(", "), false, &b);
        }
        leaf(&h, &Html::new())
    }
    // ---------- a function ----------
    fn sheet(&self, p: &Sheet) -> Html {
        let mut h = Html::new();
        let subject = self.subjects.iter().find(|s| s.slug == p.subject);
        h.put("<p class=\"path\">").link("../names.html", "Functions");
        if let Some(s) = subject {
            h.put(" <span aria-hidden=\"true\">/</span> ").link(&format!("../names.html#{}", s.slug), &s.title);
        }
        // Where the ways to call it are listed below, the sentence says it without repeating the first of them
        let says = if p.calls.is_empty() { sentence(&p.lede) } else { sentence(&brief(p)) };
        h.put("</p>\n<h1>").text(p.name).put("</h1>\n<p class=\"lede\">").words(&says).put("</p>\n");
        match p.state {
            State::Works => {}
            State::Planned if p.lede.starts_with("not offered") => _ = h.put("<p class=\"state\"><b>Not offered.</b> Quod knows the name. If you ask for it, it says why it is not here and what is.</p>"),
            State::Planned => _ = h.put("<p class=\"state\"><b>Not yet.</b> Quod knows what this name means, and it cannot compute it so far. If you ask for it, it says so instead of guessing.</p>"),
            State::Off(who) => _ = h.put("<p class=\"state\"><b>Switched off.</b> A mistake here could hurt somebody, so this gives no answers until ").text(who).put(" has read it.</p>"),
        }
        let mut b = Html::new();
        if !p.calls.is_empty() {
            b.put("<dl class=\"calls\">");
            for (k, (c, does)) in p.calls.iter().enumerate() {
                if k == CALLS && p.calls.len() > CALLS + 1 {
                    b.put("</dl><details class=\"rest\"><summary>").text(&format!("{} more ways", p.calls.len() - CALLS)).put("</summary><dl class=\"calls\">");
                }
                b.put("<div><dt>").code(c).put("</dt>");
                // The sentence above says it already
                if sentence(does) != says {
                    b.put("<dd>").words(&sentence(does)).put("</dd>");
                }
                b.put("</div>");
            }
            b.put(if p.calls.len() > CALLS + 1 { "</dl></details>" } else { "</dl>" });
        }
        h.part("calls", "How to write it", &b);
        let main: Vec<&Example> = self.good(p).filter(|e| !e.refused && e.option.is_none()).collect();
        let mut b = Html::new();
        main.iter().take(1).for_each(|e| self.example(&mut b, &e.text, true));
        if p.forms.iter().any(|f| f.entry.acts) {
            b.put("<p class=\"dim\">This works with files. The results here were made with two small files, example.txt and example.csv. At the terminal it uses the files you allow, and in the browser only those you give it.</p>");
        }
        h.part("examples", "Example", &b);
        // So much is seen first. The rest has a list of its parts beside it
        let head = std::mem::take(&mut h);
        let more = main.get(1..).unwrap_or(&[]);
        let mut b = Html::new();
        for (k, e) in more.iter().enumerate() {
            if k == FIRST && more.len() > FIRST + 1 {
                b.put("<details class=\"rest\"><summary>").text(&format!("{} more examples", more.len() - FIRST)).put("</summary>");
            }
            self.example(&mut b, &e.text, false);
        }
        b.put(if more.len() > FIRST + 1 { "</details>" } else { "" });
        h.part("more", "More examples", &b);
        h.part("words", "Ask in words", &self.asks(p));
        h.part("options", "Options", &self.options(p));
        let mut b = Html::new();
        self.good(p).filter(|e| e.refused).for_each(|e| self.example(&mut b, &e.text, false));
        h.part("refused", "What it refuses", &b);
        h.part("details", "Details", &self.details(p));
        let laws: BTreeSet<&str> = p.forms.iter().flat_map(|f| f.entry.laws.iter().copied()).collect();
        let mut b = Html::new();
        if !laws.is_empty() {
            b.put("<p>Every new version is tried on these with many values, and is not let out if one fails.</p><ul class=\"laws\">");
            laws.iter().for_each(|l| _ = b.put("<li>").code(l).put("</li>"));
            b.put("</ul>");
        }
        h.part("laws", "What always holds", &b);
        h.part("checked", "How far to trust it", &self.checked(p));
        h.part("see", "Related", &self.related(p));
        leaf(&head, &h)
    }
    fn asks(&self, p: &Sheet) -> Html {
        let mut h = Html::new();
        for (lang, title) in [("en", ""), ("de", "Auf Deutsch")] {
            // A wording is filled with samples, and some of them do not go together: "exactly 1 an ace", "3 card cards"
            let odd = |q: &String| {
                let w: Vec<&str> = q.split(' ').collect();
                matches!(w.last(), Some(&("in" | "of" | "with" | "at" | "for")))
                    || w.windows(2).any(|p| matches!(p[1], "a" | "an") && p[0].parse::<f64>().is_ok() || p[0] == p[1] || format!("{}s", p[0]) == p[1])
            };
            let all: Vec<&String> = p.ask.iter().filter(|a| a.0 == lang).map(|a| &a.1).collect();
            let good: Vec<&String> = all.iter().copied().filter(|q| !odd(q)).collect();
            let v: Vec<&String> = if good.is_empty() { all } else { good }.into_iter().take(8).collect();
            if v.is_empty() {
                continue;
            }
            if !title.is_empty() {
                h.put("<h3>").text(title).put("</h3>");
            }
            h.put("<ul class=\"asks\">");
            v.iter().for_each(|q| _ = h.put("<li>").link(&ask(q), q).put("</li>"));
            h.put("</ul>");
        }
        h
    }
    fn options(&self, p: &Sheet) -> Html {
        let mut h = Html::new();
        let own: Vec<_> = p.forms.iter().flat_map(|f| f.params.iter().filter(|x| x.option)).collect();
        if !own.is_empty() {
            h.put("<dl class=\"calls\">");
            let mut seen = vec![];
            for o in own {
                if !seen.contains(&o.name) {
                    seen.push(o.name);
                    h.put("<div><dt>").code(o.name).put("</dt><dd>");
                    self.kind(&mut h, o.kind);
                    if let Some(d) = &o.default {
                        h.put(". Without it: ").code(&d.to_string());
                    }
                    h.put("</dd></div>");
                }
            }
            h.put("</dl>");
        }
        self.good(p).filter(|e| !e.refused && e.option.is_some()).for_each(|e| self.example(&mut h, &e.text, false));
        if !p.options.is_empty() {
            h.put("<p>Options stand behind the rest, as a name, an arrow and a value. Tap one to see it at work.</p><dl class=\"names\">");
            for o in &p.options {
                let says = fields(sheet::OPTIONS).find(|f| f[0] == *o).map_or("", |f| f[1]);
                h.put("<div><dt>");
                self.name(&mut h, "../", o);
                h.put("</dt><dd>").words(&sentence(says)).put("</dd></div>");
            }
            h.put("</dl>");
        }
        if !p.used_by.is_empty() {
            h.put("<p>For ");
            for (k, u) in p.used_by.iter().enumerate() {
                h.put(if k > 0 { ", " } else { "" });
                self.name(&mut h, "../", u);
            }
            h.put(".</p>");
        }
        h
    }
    /// What an argument can be, with a link to the list of kinds.
    fn kind(&self, h: &mut Html, k: usize) {
        let k = &self.t.kinds[k];
        let to = if sheet::has_page(k) { self.href("../", k.name) } else { format!("../kinds.html#{}", k.name) };
        h.link(&to, &described(k));
    }
    fn details(&self, p: &Sheet) -> Html {
        let mut h = Html::new();
        let many = p.forms.iter().filter(|f| explains(f)).count() > 1;
        for f in p.forms.iter().filter(|f| explains(f)) {
            if many {
                h.put("<h3>").code(&sheet::call(f)).put("</h3>");
            }
            let words: HashMap<&str, (&str, &str)> = match &f.does { Does::Relation(l) | Does::System(l) => l.letters.iter().map(|x| (x.name, (x.words.first().copied().unwrap_or(""), x.unit))).collect(), _ => HashMap::new() };
            let rows: Vec<_> = match &f.does { Does::System(_) => f.holes().into_iter().map(|(n, k)| (n, k, None)).collect(), _ => f.params.iter().filter(|x| !x.option).map(|x| (x.name, x.kind, x.default.as_ref())).collect() };
            if !rows.is_empty() {
                h.put("<dl class=\"calls\">");
                for (n, k, default) in rows {
                    h.put("<div><dt>").code(n).put("</dt><dd>");
                    if let Some((w, unit)) = words.get(n).filter(|w| !w.0.is_empty()) {
                        h.text(w).put(", ");
                        self.kind(&mut h, k);
                        if !unit.is_empty() {
                            h.put(" in ").text(unit);
                        }
                    } else {
                        self.kind(&mut h, k);
                    }
                    if let Some(d) = default {
                        h.put(". Without it: ").code(&d.to_string());
                    }
                    h.put("</dd></div>");
                }
                h.put("</dl>");
            }
            if !matches!(f.does, Does::System(_)) && !f.constant {
                h.put("<p>Gives ");
                self.kind(&mut h, f.gives);
                h.put(".</p>");
            }
            if let (Does::Relation(_) | Does::System(_), Some(e)) = (&f.does, relation(f)) {
                h.put("<p>The formula is ").code(e).put(". Any one of the letters can be the unknown: give the others and ask for it.</p>");
            }
            for (_, c) in f.valid() {
                h.put("<p>Only where ").code(c).put(".</p>");
            }
            if !f.entry.taken.is_empty() {
                h.put("<p>").prose(&sentence(f.entry.taken)).put("</p>");
            }
        }
        if let Some(f) = p.kind.and_then(|k| k.facts.as_ref()) {
            h.put("<p>").text(&format!("{} rows, with these columns:", f.rows().rows.len())).put("</p><dl class=\"names\">");
            for (n, unit, words) in &f.columns {
                h.put("<div><dt>");
                match self.sheets.get(*n) { Some(_) => self.name(&mut h, "../", n), None => _ = h.code(n) }
                h.put("</dt><dd>").text(&words.replace(',', ", "));
                if !matches!(*unit, "Text" | "Number" | "Integer") {
                    h.put(" <span class=\"dim\">").text(unit).put("</span>");
                }
                h.put("</dd></div>");
            }
            h.put("</dl>");
        }
        if let Some(f) = p.function {
            let (a, b) = f.arity();
            let n = |k: usize| if k == 1 { "1 argument".to_string() } else { format!("{k} arguments") };
            // What a page shows goes before what a row counts
            let counted = |e: &Example| quod_expr::parse(&e.text).ok().and_then(|x| Some(x.args_of(p.name)?.iter().filter(|x| x.args_of("Rule").is_none()).count())).is_none_or(|n| (a..=b).contains(&n));
            if b > 0 && p.lede != NAME && p.examples.iter().filter(|e| !e.refused).all(counted) {
                h.put("<p>").text(&if a == b { format!("Takes {}.", n(a)) } else if b > 20 { if a == 0 { "Takes any number of arguments.".into() } else { format!("Takes {} or more.", n(a)) } } else { format!("Takes {a} to {}.", n(b)) }).put("</p>");
            }
            if !f.domain_text().is_empty() {
                h.put("<p>As a function of real numbers it is defined where ").code(f.domain_text()).put(" holds.</p>");
            }
        }
        h
    }
    fn checked(&self, p: &Sheet) -> Html {
        let mut h = Html::new();
        if p.state != State::Works || p.lede == NAME {
            return h;
        }
        let ways: BTreeSet<&str> = p.forms.iter().map(|f| sheet::support(f)).chain(p.function.map(|_| "Every answer says itself how far it was checked.")).filter(|w| !w.is_empty()).collect();
        for w in &ways {
            h.put("<p>").text(w).put("</p>");
        }
        if !h.is_empty() {
            h.put("<p>").link("../../credits.html#marks", "What the marks mean").put("</p>");
        }
        let cites: BTreeSet<&str> = p.forms.iter().map(|f| f.entry.cite).filter(|c| !c.is_empty()).collect();
        let packs: BTreeSet<String> = p.forms.iter().filter_map(|f| match f.does { Does::Column(k, _) | Does::Rows(k) | Does::Top(k, ..) | Does::Where(k, ..) => self.t.kinds[k].facts.as_ref(), _ => None }).chain(p.kind.and_then(|k| k.facts.as_ref())).flat_map(|f| f.sources.iter().map(|s| format!("{}, {}, {}", s.name, s.licence, s.retrieved))).collect();
        if !cites.is_empty() || !packs.is_empty() {
            h.put("<h3>").put(if packs.is_empty() { "To read it up" } else { "Sources" }).put("</h3><ul class=\"cites\">");
            cites.iter().map(|c| c.to_string()).chain(packs).for_each(|c| _ = h.put("<li>").text(&c).put("</li>"));
            h.put("</ul>");
        }
        let entries: Vec<_> = p.forms.iter().filter(|f| f.area != "basics").collect();
        if !entries.is_empty() {
            let read = entries.iter().filter(|f| f.reviewed).count();
            h.put("<p>").put(if read == entries.len() { "A person who did not write it has read this entry." } else if read > 0 { "A person who did not write it has read a part of this entry." } else { "No person has read this entry against its sources yet." }).put("</p>");
        }
        h
    }
    fn related(&self, p: &Sheet) -> Html {
        let mut h = Html::new();
        let mut v: Vec<&'static str> = vec![];
        let mut add = |n: &'static str| if n != p.name && !v.contains(&n) && self.sheets.get(n).is_some_and(|x| x.lede != NAME && matches!(x.state, State::Works) || p.state != State::Works) { v.push(n) };
        // First what this page speaks of itself, then what others say who speak of it, then its neighbours in the subject
        self.speaks.get(p.name).into_iter().flatten().filter(|n| !["List", "Range", "Rule", "Table", "Quantity", "True", "False", "Entity"].contains(n)).take(5).for_each(|n| add(n));
        self.speaks.iter().filter(|(n, v)| v.contains(&p.name) && self.sheets[*n].subject == p.subject).map(|x| *x.0).collect::<BTreeSet<_>>().into_iter().take(5).for_each(&mut add);
        if let Some(row) = fields(sheet::SUBJECTS).find(|r| r[3].split(' ').any(|n| n == p.name)) {
            let names: Vec<&'static str> = row[3].split(' ').collect();
            let k = names.iter().position(|n| *n == p.name).unwrap_or(0);
            names[k.saturating_sub(3)..(k + 4).min(names.len())].iter().for_each(|n| add(n));
        } else if let Some(f) = p.forms.first() {
            let all: Vec<&'static str> = self.t.of_area(f.area).map(|k| self.t.at(k).name).collect();
            let k = all.iter().position(|n| *n == p.name).unwrap_or(0);
            all[k.saturating_sub(4)..(k + 5).min(all.len())].iter().for_each(|n| add(n));
        }
        // Whom nobody speaks of stands beside those with the next names of its subject
        if let (true, Some(s)) = (v.is_empty(), self.subjects.iter().find(|s| s.names.contains(&p.name))) {
            let k = s.names.iter().position(|n| *n == p.name).unwrap_or(0);
            v = s.names[k.saturating_sub(3)..(k + 4).min(s.names.len())].iter().filter(|n| **n != p.name).copied().collect();
        }
        v.truncate(10);
        if !v.is_empty() {
            self.table(&mut h, "../", &v);
        }
        if let Some(g) = self.told.get(p.name) {
            h.put("<h3>Guides that use it</h3><ul class=\"cites\">");
            g.iter().map(|k| &self.guides[*k]).for_each(|g| _ = h.put("<li>").link(&format!("../guide/{}.html", g.name), &g.title).put("</li>"));
            h.put("</ul>");
        }
        h
    }
    // ---------- guides and tutorials ----------
    fn guide(&self, g: &Guide, faults: &mut Vec<String>) -> Html {
        let mut h = Html::new();
        let mut bad = |m: String| faults.push(format!("guide {}: {m}", g.name));
        let to = |t: &str| self.target("../", t);
        h.put("<p class=\"path\">").link("../learn.html", "Learn").put(" <span aria-hidden=\"true\">/</span> ").link("../learn.html#guides", "Guides").put(" <span aria-hidden=\"true\">/</span> ").text(&g.group).put("</p>\n<h1>").text(&g.title).put("</h1>\n<p class=\"lede\">");
        guide::inline(&mut h, &g.summary, &to, &mut bad);
        h.put("</p>\n");
        let head = std::mem::take(&mut h);
        let mut part = 0;
        for b in &g.blocks {
            match b {
                Block::Heading(t) => {
                    part += 1;
                    h.put("<h2").attr("id", &format!("part-{part}")).put(">").text(t).put("</h2>\n");
                }
                Block::Text(t) => {
                    h.put("<p>");
                    guide::inline(&mut h, t, &to, &mut bad);
                    h.put("</p>\n");
                }
                Block::Names(v) => self.table(&mut h, "../", &v.iter().filter_map(|n| Some(self.sheets.get(n.as_str())?.name)).collect::<Vec<_>>()),
                Block::Items(v) => {
                    h.put("<ul class=\"items\">");
                    for i in v {
                        h.put("<li>");
                        guide::inline(&mut h, i, &to, &mut bad);
                        h.put("</li>");
                    }
                    h.put("</ul>\n");
                }
                Block::Example { text, .. } => self.example(&mut h, text, false),
            }
        }
        turn(&mut h, "guide", &self.guides.iter().map(|g| (g.name.as_str(), g.title.as_str())).collect::<Vec<_>>(), &g.name);
        leaf(&head, &h)
    }
    fn tutorial(&self, t: &Tutorial, results: &[Html], faults: &mut Vec<String>) -> Html {
        let mut h = Html::new();
        let mut bad = |m: String| faults.push(format!("tutorial {}: {m}", t.name));
        let to = |x: &str| self.target("../", x);
        h.put("<p class=\"path\">").link("../learn.html", "Learn").put(" <span aria-hidden=\"true\">/</span> ").link("../learn.html#tutorials", "Tutorials").put(" <span aria-hidden=\"true\">/</span> ").text(&t.group).put("</p>\n");
        let (mut head, mut part) = (Html::new(), 0);
        let live = format!("../../notebook.html#open={}", t.name);
        for (k, (c, r)) in t.cells.iter().zip(results).enumerate() {
            match c.kind.as_str() {
                "heading" if k == 0 => {
                    h.put("<h1>").text(&t.title).put("</h1>\n<p class=\"live\"><a class=\"button\"").attr("href", &live).put(">Open it as a notebook</a> <span class=\"dim\">There every line can be changed and run.</span></p>\n");
                    head = std::mem::take(&mut h);
                }
                "heading" if c.level < 3 => {
                    part += 1;
                    h.put("<h2").attr("id", &format!("part-{part}")).put(">").text(&c.text).put("</h2>\n");
                }
                "heading" => _ = h.put("<h3>").text(&c.text).put("</h3>\n"),
                "text" => {
                    for p in c.text.split("\n\n") {
                        let list = p.lines().all(|l| l.starts_with("- "));
                        h.put(if list { "<ul class=\"items\">" } else { "<p>" });
                        for l in p.split('\n') {
                            h.put(if list { "<li>" } else { "" });
                            guide::formulas(&mut h, l.strip_prefix("- ").filter(|_| list).unwrap_or(l), &to, &mut bad);
                            h.put(if list { "</li>" } else { " " });
                        }
                        h.put(if list { "</ul>\n" } else { "</p>\n" });
                    }
                }
                _ => {
                    h.put("<div class=\"example fixed\"><pre class=\"in\"><code>").text(if c.kind == "ask" { "= " } else { "" }).text(&c.text).put("</code></pre>");
                    if !r.is_empty() {
                        h.put("<div class=\"out\">").add(r).put("</div>");
                    }
                    h.put("</div>\n");
                }
            }
        }
        h.put("<p class=\"live\"><a class=\"button\"").attr("href", &live).put(">Open it as a notebook</a></p>");
        turn(&mut h, "tutorial", &self.tutorials.iter().map(|t| (t.name.as_str(), t.title.as_str())).collect::<Vec<_>>(), &t.name);
        leaf(&head, &h)
    }
    // ---------- examples by topic ----------
    fn topic(&self, t: &Topic) -> Html {
        let mut h = Html::new();
        h.put("<p class=\"path\">").link("../examples.html", "Examples").put(" <span aria-hidden=\"true\">/</span> ").link(&format!("../examples.html#{}", slug(t.group)), t.group).put("</p>\n<h1>").text(t.title).put("</h1>\n<p class=\"lede\">").text(t.sentence).put("</p>\n<div class=\"tap\">");
        for (q, a) in self.questions(t) {
            h.put("<details><summary><span>").text(q).put("</span>");
            if let Some(a) = &a.short {
                h.put(" <span class=\"a\">").prose(a).put("</span>");
            }
            h.put("</summary>");
            example(&mut h, q, a, false);
            h.put("</details>\n");
        }
        h.put("</div>\n");
        let mut b = Html::new();
        b.put("<ul class=\"tiles\">");
        for o in self.topics.iter().filter(|o| o.group == t.group && o.name != t.name) {
            b.put("<li>").link(&format!("{}.html", o.name), o.title).put("</li>");
        }
        b.put("</ul>");
        h.part("others", t.group, &b);
        leaf(&h, &Html::new())
    }
    /// The topics by group: name of the group, its line, its topics.
    fn groups(&self) -> Vec<(&'static str, &'static str, Vec<&Topic>)> {
        let mut v: Vec<(&str, &str, Vec<&Topic>)> = vec![];
        for t in &self.topics {
            match v.last_mut().filter(|g| g.0 == t.group) { Some(g) => g.2.push(t), None => v.push((t.group, t.about, vec![t])) }
        }
        v
    }
    fn examples(&self) -> Html {
        let mut h = Html::new();
        h.put("<h1>Examples</h1>\n<p class=\"lede\">Questions that people ask, each with its answer. Open a group, choose a topic, then tap a question. Every question can be changed.</p>\n");
        for (k, (group, about, topics)) in self.groups().into_iter().enumerate() {
            let mut b = Html::new();
            b.put("<ul class=\"entries\">");
            for t in topics {
                b.put("<li><h3>").link(&format!("examples/{}.html", t.name), t.title).put("</h3><p>").text(t.sentence).put("</p><p class=\"tries\">");
                let all: Vec<&str> = self.questions(t).map(|q| q.0).filter(|q| q.len() < 40).collect();
                // Three from different places of the list say most about it
                for k in [0, all.len() / 3, 2 * all.len() / 3].into_iter().filter(|k| *k < all.len()).collect::<BTreeSet<_>>() {
                    b.link(&format!("examples/{}.html#q={}", t.name, encoded(all[k])), all[k]).put(" ");
                }
                b.put("</p></li>");
            }
            b.put("</ul>");
            h.fold(Some(&slug(group)), group, about, k == 0, &b);
        }
        leaf(&h, &Html::new())
    }
    // ---------- indexes ----------
    fn list(&self, names: &[&'static str]) -> Html {
        let mut h = Html::new();
        h.put("<ul class=\"list\">");
        for n in names {
            h.put("<li><a").attr("href", &file(n)).put(if self.sheets[n].state == State::Works { ">" } else { " class=\"later\">" }).text(n).put("</a></li>");
        }
        h.put("</ul>");
        h
    }
    fn names(&self) -> Html {
        let mut h = Html::new();
        h.put("<h1>Functions</h1>\n<p class=\"lede\">").text(&format!("{} names by subject. Most of the time you need none of them: ask in words. The search above finds a name by what it does.", self.order.len())).put("</p>\n<p class=\"ways-on\">").link("letters.html", "By letter").put(" ").link("kinds.html", "What an argument can be").put(" ").link("rules.html", "Rules of a working").put("</p>\n");
        for s in &self.subjects {
            h.fold(Some(&s.slug), &s.title, &s.sentence, false, &self.list(&s.names));
        }
        h.put("<p class=\"dim after\">Names in grey cannot be computed yet.</p>");
        leaf(&h, &Html::new())
    }
    fn letters(&self) -> Html {
        let mut h = Html::new();
        h.put("<p class=\"path\">").link("names.html", "Functions").put("</p>\n<h1>Functions by letter</h1>\n<p class=\"lede\">").text(&format!("{} names. Those in grey cannot be computed yet.", self.order.len())).put("</p>\n");
        let letter = |n: &str| n.trim_start_matches('$').chars().next().map_or('A', |c| c.to_ascii_uppercase());
        for v in self.order.chunk_by(|a, b| letter(a) == letter(b)) {
            let l = letter(v[0]).to_string();
            let line = if v.len() > 1 { format!("{} to {}", v[0], v[v.len() - 1]) } else { v[0].to_string() };
            h.fold(Some(&l), &l, &line, false, &self.list(v));
        }
        leaf(&h, &Html::new())
    }
    fn kinds(&self) -> Html {
        let mut h = Html::new();
        h.put("<p class=\"path\">").link("names.html", "Functions").put("</p>\n<h1>What an argument can be</h1>\n<p class=\"lede\">Every function says what it takes. These are the words it uses for that, how you would type such a value in a question, and how the language writes it.</p>\n");
        let mut v: Vec<(String, &KindRow)> = self.t.kinds.iter().filter(|k| !sheet::has_page(k)).map(|k| (described(k), k)).collect();
        v.sort_by_key(|k| k.0.to_lowercase());
        // An article is no letter to look under, and what begins with a sign stands with the digits
        let letter = |t: &str| ["a ", "an ", "the "].iter().find_map(|a| t.strip_prefix(a)).unwrap_or(t).chars().next().filter(char::is_ascii_alphabetic).map_or('0', |c| c.to_ascii_uppercase());
        v.sort_by_key(|k| letter(&k.0));
        for v in v.chunk_by(|a, b| letter(&a.0) == letter(&b.0)) {
            let mut b = Html::new();
            b.put("<div class=\"wide\" data-name=\"Kinds\"><table><thead><tr><th scope=\"col\">Kind</th><th scope=\"col\">In a question</th><th scope=\"col\">In the language</th></tr></thead><tbody>");
            for (says, k) in v {
                let (typed, code) = k.def.samples.first().copied().unwrap_or_default();
                b.put("<tr").attr("id", k.name).put("><td>").text(says).put("</td><td>").text(typed).put("</td><td>").code(code).put("</td></tr>");
            }
            b.put("</tbody></table></div>");
            let l = letter(&v[0].0);
            let first: Vec<&str> = v.iter().take(5).map(|k| k.0.as_str()).collect();
            h.fold(None, &if l == '0' { "Others".to_string() } else { l.to_string() }, &first.join("; "), false, &b);
        }
        leaf(&h, &Html::new())
    }
    fn home(&self) -> Html {
        let mut h = Html::new();
        h.put("<h1>Documentation</h1>\n<p class=\"lede\">How to ask, what Quod can do, and a page for every function. Every example can be changed and run where it stands.</p>\n<ul class=\"ways\">");
        for (to, title, says) in [
            ("learn.html", "Learn it step by step", format!("{} tutorials that open as notebooks, and {} guides, one for each subject.", self.tutorials.len(), self.guides.len())),
            ("examples.html", "Look at examples", "Questions from school, work and every day, each with its answer.".into()),
            ("names.html", "Find a function", format!("{} names by subject, and what each of them takes and gives.", self.order.len())),
        ] {
            h.put("<li><a").attr("href", to).put("><b>").text(title).put("</b> <span>").text(&says).put("</span></a></li>");
        }
        h.put("</ul>\n<h2 class=\"by\">Topics</h2>\n");
        for (group, about, topics) in self.groups() {
            let mut b = Html::new();
            b.put("<ul class=\"tiles\">");
            topics.iter().for_each(|t| _ = b.put("<li>").link(&format!("examples/{}.html", t.name), t.title).put("</li>"));
            b.put("</ul>");
            h.fold(None, group, about, false, &b);
        }
        leaf(&h, &Html::new())
    }
    /// The tutorials and the guides, each group with a line that names what is in it.
    fn learn(&self) -> Html {
        let mut h = Html::new();
        h.put("<h1>Learn</h1>\n<p class=\"lede\">A tutorial is a notebook: read it, change it, run it. A guide explains one subject with examples that work.</p>\n");
        let head = std::mem::take(&mut h);
        let mut list = |id: &'static str, title: &str, folder: &str, v: Vec<(&str, &str, &str, String)>| {
            if v.is_empty() {
                return;
            }
            h.put("<h2").attr("id", id).put(">").text(title).put("</h2>\n");
            for (k, g) in v.chunk_by(|a, b| a.0 == b.0).enumerate() {
                let mut b = Html::new();
                b.put("<ul class=\"entries\">");
                for (_, name, title, says) in g {
                    b.put("<li><h4>").link(&format!("{folder}/{name}.html"), title).put("</h4><p>").text(says).put("</p></li>");
                }
                b.put("</ul>");
                h.fold(None, g[0].0, &g.iter().map(|x| x.2).collect::<Vec<_>>().join(", "), k == 0, &b);
            }
        };
        list("tutorials", "Tutorials", "tutorial", self.tutorials.iter().map(|t| (t.group.as_str(), t.name.as_str(), t.title.as_str(), guide::plain(&t.summary))).collect());
        list("guides", "Guides", "guide", self.guides.iter().map(|g| (g.group.as_str(), g.name.as_str(), g.title.as_str(), guide::plain(&g.summary))).collect());
        leaf(&head, &h)
    }
    /// What the search knows, as a script, because a page that is opened from a disk may not fetch anything: for each entry its
    /// kind, title, address, sentence and the words that people use for it.
    fn search(&self) -> String {
        let mut o = String::from("// Written by quod-all docs. See web/docs.js.\nself.QuodIndex = [\n");
        let mut row = |kind: &str, title: &str, to: &str, says: &str, words: &str| {
            let short: String = if says.chars().count() > 96 { says.chars().take(94).collect::<String>() + "…" } else { says.into() };
            o += &format!("[{},{},{},{},{}],\n", script(kind), script(title), script(to), script(&short), script(words));
        };
        for n in &self.order {
            let p = &self.sheets[n];
            let title = n.to_lowercase();
            let mut words: Vec<String> = vec![];
            for w in p.forms.iter().flat_map(|f| f.phrases.iter().filter(|p| p.0 == "en")).flat_map(|p| p.1.split(|c: char| !c.is_alphanumeric())).map(str::to_lowercase) {
                // The gaps of a phrase are single letters or names of parameters
                if w.len() > 2 && !COMMON.contains(&w.as_str()) && !title.contains(&w) && !words.contains(&w) && !p.forms.iter().any(|f| f.names().iter().any(|n| *n == w)) {
                    words.push(w);
                }
            }
            words.truncate(12);
            // `sort a list` is Sort, which says nothing of lists itself
            if p.function.is_some() {
                words.extend(self.subjects.iter().find(|x| x.slug == p.subject).map(|x| x.title.clone()));
            }
            if !p.options.is_empty() || p.forms.iter().any(|f| f.params.iter().any(|x| x.option)) {
                words.push("options".into());
            }
            if p.options.is_empty() && !p.used_by.is_empty() {
                words.push("option".into());
            }
            row(match p.state { State::Works => "f", _ => "p" }, n, &file(n), &sentence(&bare(&brief(p))), &words.join(" "));
        }
        for g in &self.guides {
            row("g", &g.title, &format!("guide/{}.html", g.name), &guide::plain(&g.summary), "guide");
        }
        for (a, v) in &self.rules {
            v.iter().for_each(|r| row("r", r.entry.signature(), &rule_file(r.entry.signature()), &sentence(r.entry.usage), &format!("rule {}", a.title)));
        }
        for t in &self.tutorials {
            row("t", &t.title, &format!("tutorial/{}.html", t.name), &guide::plain(&t.summary), "tutorial");
        }
        for t in &self.topics {
            row("x", t.title, &format!("examples/{}.html", t.name), t.sentence, "examples");
            self.questions(t).for_each(|(q, _)| row("q", q, &format!("examples/{}.html#q={}", t.name, encoded(q)), t.title, ""));
        }
        o + "];\n"
    }
}
/// The first sentence without the call in front: `Sort[l] puts the elements in order` as "puts the elements in order".
fn brief(p: &Sheet) -> String {
    if p.lede.is_empty() {
        return String::new();
    }
    let t = p.calls.first().filter(|c| p.lede.starts_with(c.0.as_str()) && !c.1.is_empty()).map_or(p.lede.as_str(), |c| c.1.as_str());
    t.strip_prefix("is ").filter(|_| !t.ends_with('?')).unwrap_or(t).into()
}
fn described(k: &KindRow) -> String {
    // Of a table, one row; of a quantity its first word
    let one = k.entry.usage.split('|').next().unwrap_or("");
    if k.def.unit.is_empty() { one.into() } else { format!("{one} ({})", k.def.unit) }
}
/// The arguments of the kernel's own functions stand in their usage.
fn explains(f: &Form) -> bool {
    !matches!(f.does, Does::Top(..) | Does::Where(..) | Does::Known | Does::Rows(_)) && !(matches!(f.does, Does::Column(..)) && f.params.is_empty())
}
fn relation(f: &Form) -> Option<&'static str> {
    match f.entry.body { quod_area::Body::Relation(e) => Some(e), _ => None }
}
fn ask(q: &str) -> String {
    format!("../../index.html#q={}", encoded(q))
}
/// An example with its answer. web/docs.js makes it live; without that the links lead to the two other doors.
fn example(h: &mut Html, text: &str, a: &Shown, whole: bool) {
    let code = quod_expr::parse(text).is_ok_and(|_| text.contains('[')) || text.contains(":=");
    h.put("<div class=\"example\"").put(if whole { " data-whole" } else { "" }).put(if a.moves { " data-moves" } else { "" }).put("><pre class=\"in\"><code>").text(text).put("</code></pre><div class=\"out\">").add(&a.html).put("</div><p class=\"go\">").link(&ask(text), "Ask this");
    if code {
        h.put(" ").link(&format!("../../notebook.html#code={}", encoded(text)), "Open in the notebook");
    }
    h.put("</p></div>\n");
}
/// A string of JavaScript that cannot end the script around it.
fn script(t: &str) -> String {
    let mut o = String::from("\"");
    for c in t.chars() {
        match c {
            '"' | '\\' => o.extend(['\\', c]),
            '<' | '\u{2028}' | '\u{2029}' => o += &format!("\\u{:04x}", c as u32),
            c if c.is_control() => o.push(' '),
            c => o.push(c),
        }
    }
    o + "\""
}
/// `At school` as a place in an address.
fn slug(t: &str) -> String {
    t.to_lowercase().split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-")
}
/// What a page begins with, then the list of its parts, then the parts. The list stands beside them where there is room, and is
/// one line to tap where there is none.
fn leaf(head: &Html, text: &Html) -> Html {
    let mut h = Html::new();
    h.put("<div class=\"begin\">").add(head).put("</div>\n");
    let mut parts = vec![];
    let mut before = "";
    for r in text.as_str().split(" id=\"") {
        if let Some((id, r)) = r.split_once("\">").filter(|_| !before.is_empty()) {
            let title = if before.ends_with("<h2") { Some(r) } else { r.strip_prefix("<header>").unwrap_or(r).strip_prefix("<h2>") };
            parts.extend(title.and_then(|t| Some((id, t.split_once("</h2>")?.0))));
        }
        before = r;
    }
    if parts.len() > 2 {
        h.put("<nav class=\"here\" aria-label=\"On this page\"><details><summary>On this page</summary><ul>");
        // The titles were escaped when they were written
        parts.iter().for_each(|(id, t)| _ = h.put("<li><a").attr("href", &format!("#{id}")).put(">").drawn(t).put("</a></li>"));
        h.put("</ul></details></nav>\n");
    }
    if !text.is_empty() {
        h.put("<div class=\"text\">").add(text).put("</div>");
    }
    h
}
/// The way to the one before and the next one, at the end of a guide or a tutorial.
fn turn(h: &mut Html, what: &str, all: &[(&str, &str)], name: &str) {
    let k = all.iter().position(|x| x.0 == name).unwrap_or(0);
    h.put("<nav class=\"turn\"").attr("aria-label", &format!("Other {what}s")).put(">");
    for (k, word) in [(k.wrapping_sub(1), "Previous"), (k + 1, "Next")] {
        if let Some((name, title)) = all.get(k) {
            h.put("<a").attr("href", &format!("{name}.html")).put(if word == "Next" { " rel=\"next\"><span>" } else { " rel=\"prev\"><span>" }).text(&format!("{word} {what}")).put("</span> <b>").text(title).put("</b></a>");
        }
    }
    h.put("</nav>");
}
fn put(site: &mut Site, name: String, h: Html) {
    // On some systems Sec.html and sec.html are one file
    if site.files.keys().any(|k| k.eq_ignore_ascii_case(&name)) {
        site.faults.push(format!("two pages are called {name}"));
    }
    site.files.insert(name, h.as_str().to_string());
}
/// The page around the content. `root` leads to the first folder of the documentation.
fn page(root: &str, title: &str, says: &str, class: &str, body: &Html) -> Html {
    let mut h = Html::new();
    let to = |f: &str| format!("{root}{f}");
    h.put("<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>").text(title).put("</title>\n<meta name=\"description\"").attr("content", says);
    h.put(">\n<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data: blob:; connect-src 'self'; worker-src 'self'; base-uri 'none'; form-action 'none'\">\n<meta name=\"color-scheme\" content=\"light dark\">\n<link rel=\"icon\" href=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Crect x='3' y='1' width='10' height='14' fill='%23006c10'/%3E%3C/svg%3E\">\n<script");
    h.attr("src", &to("../theme.js")).put("></script>");
    for f in ["../style.css", "../cards.css", "../docs.css"] {
        h.put("<link rel=\"stylesheet\"").attr("href", &to(f)).put(">");
    }
    h.put("<script").attr("src", &to("../docs.js")).put(" defer></script></head>\n<body class=\"docs\"").attr("data-root", root).put(">\n<a class=\"skip\" href=\"#main\">To the text</a>\n<header class=\"top\"><a class=\"brand\"").attr("href", &to("../index.html")).put(" aria-label=\"Quod, ask a question\">quod<i class=\"mark proved\" aria-hidden=\"true\"></i></a><nav aria-label=\"Pages\">").link(&to("../notebook.html"), "Notebook").put(" <a").attr("href", &to("index.html")).attr("aria-current", if class == "home" { "page" } else { "true" }).put(">Documentation</a></nav></header>\n<div class=\"bar\"><nav aria-label=\"Parts of the documentation\">");
    let part = match class { "home" => "", "guide" | "learn" => "learn.html", "hub" | "topic" => "examples.html", _ => "names.html" };
    for (f, name) in [("learn.html", "Learn"), ("examples.html", "Examples"), ("names.html", "Functions")] {
        h.put(" <a").attr("href", &to(f));
        if f == part {
            h.attr("aria-current", "true");
        }
        h.put(">").text(name).put("</a>");
    }
    h.put("</nav></div>\n<main id=\"main\"").attr("class", class).put(">\n").add(body).put("\n</main>\n<footer><p>Written by the program from its own entries. The answers were worked out when this page was made, for 31 December 2026.</p><p>").link(&to("../credits.html"), "Sources and credits").put("</p></footer>\n</body></html>\n");
    h
}
/// Every link has to lead to a page of the documentation, to a file of web/, or to a place on such a page.
fn links(site: &mut Site) {
    let mut faults = BTreeSet::new();
    let ids: HashMap<&String, BTreeSet<&str>> = site.files.iter().map(|(n, t)| (n, t.split(" id=\"").skip(1).filter_map(|r| r.split('"').next()).collect())).collect();
    for (name, text) in site.files.iter().filter(|f| f.0.ends_with(".html")) {
        let folder: Vec<&str> = name.split('/').rev().skip(1).collect();
        if text.matches(" id=\"").count() > ids[name].len() {
            faults.insert(format!("{name}: a place is there twice"));
        }
        for l in text.split(" href=\"").chain(text.split(" src=\"")).filter_map(|r| r.split('"').next()).filter(|l| !l.starts_with(['<', '\n']) && !l.starts_with("https://") && !l.starts_with("data:")) {
            let (file, place) = l.split_once('#').unwrap_or((l, ""));
            let mut at = folder.clone();
            let mut above = false;
            for p in file.split('/').filter(|p| !p.is_empty()) {
                if p != ".." { at.push(p) } else if at.pop().is_none() { above = true }
            }
            let to = if file.is_empty() { name.clone() } else { at.join("/") };
            let there = if above { ["index.html", "notebook.html", "credits.html", "theme.js", "style.css", "cards.css", "docs.css", "docs.js"].contains(&to.as_str()) } else { site.files.contains_key(&to) };
            // What stands behind q=, code= and open= is for a script
            let marked = above || place.is_empty() || place.contains('=') || ids.get(&to).is_some_and(|i| i.contains(place));
            if !there || !marked {
                faults.insert(format!("{name}: the link {l} leads nowhere"));
            }
        }
    }
    site.faults.extend(faults);
}
