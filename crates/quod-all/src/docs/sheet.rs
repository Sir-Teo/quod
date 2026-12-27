//! All that the program knows about one name, read off its entries: the page of the documentation, the help beside the
//! notebook and the help of the terminal are written from this.
use super::html::{bare, call_in, sentence};
use quod_area::{Basis, Body};
use quod_host::read::wording;
use quod_host::table::{Does, Form, KindRow, Table};
use quod_host::System;
use quod_kernel::Function;

/// Subjects of the names that belong to no area: `slug <tab> title <tab> sentence <tab> names`. A line with the name of an area
/// puts the names there.
pub const SUBJECTS: &str = include_str!("subjects.tsv");
/// Sentences and examples for names of the kernel whose own row has none: `name <tab> sentence <tab> example <tab> example`.
pub const NAMES: &str = include_str!("names.tsv");
/// What the options of pictures do: `option <tab> sentence <tab> a value`.
pub const OPTIONS: &str = include_str!("options.tsv");

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Works,
    /// Understood and explained, and refused.
    Planned,
    /// Until this person has read it.
    Off(&'static str),
}
#[derive(Clone, PartialEq, Debug)]
pub struct Example {
    pub text: String,
    /// It is there to show what is refused.
    pub refused: bool,
    /// The option that it shows.
    pub option: Option<&'static str>,
}
pub struct Sheet<'a> {
    pub name: &'static str,
    /// Names the subject in the index.
    pub subject: String,
    /// One sentence. Calls in it are code.
    pub lede: String,
    /// Each way to call it, and what it does then.
    pub calls: Vec<(String, String)>,
    pub ask: Vec<(&'static str, String)>,
    pub examples: Vec<Example>,
    pub state: State,
    pub forms: Vec<&'a Form>,
    pub function: Option<&'a Function>,
    pub kind: Option<&'a KindRow>,
    /// Options of a picture.
    pub options: Vec<&'static str>,
    /// If it is itself an option: the pictures that use it.
    pub used_by: Vec<&'static str>,
}

pub fn fields(table: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    table.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split('\t').collect())
}
/// The pictures of the program that take options.
pub fn pictures(t: &Table) -> Vec<&'static str> {
    let mut v: Vec<&str> = t.kinds.iter().filter(|k| k.def.picture).map(|k| k.name).chain(["Plot"]).collect();
    v.sort();
    v
}
/// Every name that has a page, in the order of the alphabet.
pub fn names(s: &System) -> Vec<&'static str> {
    let t = &s.reader.table;
    // `SortOf` is what the program itself calls where `Sort` of a kernel also has quantities
    let inner = |n: &&str| t.named(n).next().is_none() && n.strip_suffix("Of").is_some_and(|m| s.registry.get(quod_expr::Sym::new(m)).is_some() || t.has(m));
    let mut v: Vec<&str> = s.registry.all().map(Function::name).filter(|n| !inner(n)).chain(t.names()).chain(t.kinds.iter().filter(|k| has_page(k)).map(|k| k.name)).chain(fields(OPTIONS).map(|f| f[0])).collect();
    v.sort_by_key(|n| (n.trim_start_matches('$').to_lowercase(), *n));
    v.dedup();
    v
}
/// Tables, and values that are calls of their own name. The others are only what an argument can be, and share one page.
pub fn has_page(k: &KindRow) -> bool {
    k.facts.is_some() || k.def.is.is_none() && k.def.unit.is_empty() && k.area != "basics"
}
/// The text without what follows about options, which a page lists in full.
fn first(usage: &str) -> &str {
    usage.split_once("; option").map_or(usage, |u| u.0)
}
/// `Sort[l] puts the elements in order; Sort[l, p] in the order p`: each call and what it does. Without a call in it, nothing.
fn told(name: &str, usage: &str) -> Vec<(String, String)> {
    usage.split("; ").filter_map(|c| {
        let (a, b) = call_in(c).filter(|(a, b)| *a == 0 && c[..*b].starts_with(name))?;
        Some((c[a..b].to_string(), c[b..].trim_start_matches([':', ',']).trim().to_string()))
    }).collect()
}
/// Values of a kind as people type them. Two gaps of one kind get two values.
fn typed(t: &Table, k: usize, n: usize) -> String {
    let k = &t.kinds[k];
    let v = k.def.samples;
    match &k.facts {
        Some(f) => f.rows().rows.get(n).map_or(String::new(), |r| r[0].to_string()),
        None if v.is_empty() => format!("({})", k.name.to_lowercase()),
        None => v[n % v.len()].0.to_string(),
    }
}
/// The arguments of the first example that is a plain call of the form: an author chooses sensible ones, 70 kg and 175 cm.
fn chosen(t: &Table, f: &Form) -> Vec<String> {
    let call = |q: &str| quod_expr::parse(q).ok().filter(|e| e.head_name() == Some(f.name)).and_then(|e| f.given(e.args()));
    let args = f.entry.examples.iter().filter(|e| !e.1.starts_with("refused")).find_map(|e| call(e.0)).unwrap_or_default();
    args.iter().map(|e| e.as_str().map_or_else(|| t.say(e), String::from)).collect()
}
/// The questions in words that a form answers, each with values in its gaps, as far as they are read as this very form.
fn questions(s: &System, f: &Form) -> Vec<(&'static str, String)> {
    let t = &s.reader.table;
    let (holes, given) = (f.holes(), chosen(t, f));
    let mine = |q: &str| s.reader.read(q).readings.first().is_some_and(|r| r.form.is_some_and(|k| t.at(k).name == f.name));
    f.phrases.iter().skip(f.named()).filter_map(|(tag, p)| {
        let fill = |k: usize| typed(t, holes[k].1, holes[..k].iter().filter(|h| h.1 == holes[k].1).count());
        let same = |k: usize| typed(t, holes[k].1, 0);
        let own = |k: usize| given.get(k).cloned().unwrap_or_else(|| fill(k));
        [wording(p, &f.names(), &own), wording(p, &f.names(), &fill), wording(p, &f.names(), &same)].into_iter().find(|q| f.off.is_empty() && mine(q)).map(|q| (*tag, q))
    }).collect()
}
/// `Force[mass, acceleration]`
pub fn call(f: &Form) -> String {
    if f.constant {
        return f.name.into();
    }
    if let Does::System(l) = &f.does {
        // Whatever is given, the rest follows
        let name = |k: usize| l.letters.get(k).map_or("", |x| x.name);
        return format!("SolveFor[\"{}\", \"{}\", {{\"{}\" -> …}}]", f.name, name(0), name(1));
    }
    let args = f.prefix.iter().map(|p| p.to_string()).chain(f.params.iter().map(|p| if p.option { format!("{} -> {}", p.name, p.default.as_ref().map_or(String::new(), |d| d.to_string())) } else { p.name.to_string() }));
    format!("{}[{}]", f.name, args.collect::<Vec<_>>().join(", "))
}
/// Checks of the author that compare two calls say nothing to a reader.
fn shows(q: &str) -> bool {
    !q.contains("===") && !q.contains('\u{0}')
}
pub fn sheet<'a>(s: &'a System, name: &str) -> Option<Sheet<'a>> {
    let t = &*s.reader.table;
    let forms: Vec<&Form> = t.named(name).map(|k| t.at(k)).collect();
    let function = s.registry.get(quod_expr::Sym::new(name));
    let kind = t.kinds.iter().find(|k| k.name == name && has_page(k));
    let own = fields(OPTIONS).find(|f| f[0] == name);
    let name = forms.first().map(|f| f.name).or(kind.map(|k| k.name)).or(function.map(Function::name)).or(own.as_ref().map(|f| f[0]))?;
    // The usage of a function that is only in areas is that of their first entry
    let kernel = function.filter(|f| forms.iter().all(|x| matches!(x.does, Does::Known) || x.usage != f.usage()));
    let usage = kernel.map_or("", |f| if f.usage() == NAME { "" } else { f.usage() });
    let own_line = fields(NAMES).find(|l| l[0] == name && kernel.is_some());
    let mut calls = vec![];
    // Entries about the names of the kernel are written for people, so they come first
    let (known, others): (Vec<&Form>, Vec<&Form>) = forms.iter().partition(|f| matches!(f.does, Does::Known));
    let own_words = told(name, usage);
    known.iter().filter(|_| own_words.is_empty()).for_each(|f| calls.push((call(f), f.usage.clone())));
    calls.extend(own_words);
    let mut seen: Vec<&str> = vec![];
    for f in &others {
        // Largest and smallest exist for every column of every table: one of each table is enough
        let of = f.prefix.first().and_then(|p| p.as_str()).unwrap_or("");
        if of.is_empty() || !seen.contains(&of) {
            seen.push(of);
            calls.push((call(f), first(&f.usage).into()));
        }
    }
    if let Some(k) = kind {
        match &k.facts {
            Some(_) => calls.push((format!("Entity[\"{name}\", name]"), format!("one row of the table, {}", k.entry.usage.split('|').next().unwrap_or("")))),
            None => k.def.samples.iter().take(1).for_each(|x| calls.push((x.1.to_string(), first(k.entry.usage).into()))),
        }
    }
    let table = kind.filter(|k| k.facts.is_some());
    let lede = if let Some(k) = table {
        format!("A table of facts about {}", k.entry.usage.split('|').nth(1).unwrap_or("things"))
    } else if let Some(f) = known.first() {
        f.usage.clone()
    } else if let Some(l) = own_line.as_ref().filter(|l| !l[1].is_empty()) {
        l[1].into()
    } else if let (false, Some(c)) = (usage.is_empty(), usage.split("; ").next()) {
        c.into()
    } else if let Some(f) = others.iter().find(|f| f.area != "basics").or(others.first()) {
        first(&f.usage).into()
    } else if let Some(k) = kind {
        first(k.entry.usage).into()
    } else {
        own.as_ref().map_or(String::new(), |f| f[1].into())
    };
    calls.dedup();
    if let [(c, does)] = &calls[..] {
        // One way to call it that the first sentence shows already
        if lede.starts_with(c.as_str()) && lede.contains(does.as_str()) {
            calls.clear();
        }
    }
    let off = |f: &&&Form| !f.off.is_empty();
    let computes = kernel.is_some() || kind.is_some() || others.iter().any(|f| !matches!(f.does, Does::Planned)) || !known.is_empty();
    let state = if computes || forms.is_empty() { State::Works } else { forms.iter().find(off).map_or(State::Planned, |f| State::Off(f.off)) };
    let options: Vec<&'static str> = if pictures(t).contains(&name) { quod_graphics::known(name) } else { vec![] };
    let all_options: Vec<&'static str> = forms.iter().flat_map(|f| f.params.iter().filter(|p| p.option).map(|p| p.name)).chain(options.iter().copied()).collect();
    let mut examples: Vec<Example> = vec![];
    let mut add = |q: &str, a: &str| {
        let refused = a == "refused" || a.starts_with("refused ");
        let option = all_options.iter().find(|o| q.contains(&format!("{o} ->")) || q.contains(&format!("{o}->"))).copied();
        if shows(q) && !examples.iter().any(|e| e.text == q) {
            examples.push(Example { text: q.into(), refused, option });
        }
    };
    // What the name does by itself comes before what an area makes of it, such as sorting quantities
    if let Some(f) = kernel {
        let lent = quod_bridge::PACKAGES.iter().flat_map(|p| p.functions).find(|x| x.name() == name).filter(|_| f.shown().is_empty());
        lent.unwrap_or(f).shown().iter().for_each(|(q, a)| add(q, a));
    }
    own_line.iter().for_each(|l| l[2..].iter().for_each(|q| add(q.strip_prefix("refused ").unwrap_or(q), if q.starts_with("refused ") { "refused" } else { "" })));
    let mut entries: Vec<*const quod_area::Entry> = vec![];
    for e in known.iter().chain(&others).filter(|f| f.off.is_empty()).map(|f| f.entry).chain(kind.map(|k| k.entry)) {
        if !entries.contains(&std::ptr::from_ref(e)) {
            entries.push(e);
            e.examples.iter().for_each(|(q, a)| add(q, a));
        }
    }
    if let Some(k) = kind.filter(|k| k.facts.is_none()) {
        k.def.samples.iter().for_each(|x| add(x.1, ""));
    }
    if let Some(k) = table {
        // A table answers through its columns
        let column = |c: usize| k.facts.as_ref().and_then(|f| Some(format!("{}[Entity[\"{name}\", \"{}\"]]", f.columns.get(c)?.0, f.rows().rows.first()?[0])));
        [0, 1].iter().filter_map(|c| column(*c)).for_each(|q| add(&q, ""));
    }
    // A refusal is no beginning
    if let Some(k) = examples.iter().position(|e| !e.refused) {
        let e = examples.remove(k);
        examples.insert(0, e);
    }
    let used_by = if own.is_some() { pictures(t).into_iter().filter(|p| quod_graphics::known(p).contains(&name)).collect() } else { vec![] };
    if let (Some(o), true) = (&own, examples.is_empty()) {
        examples.push(Example { text: shown_with(name, o[2], &used_by), refused: false, option: None });
    }
    let ask = forms.iter().filter(|_| state == State::Works).flat_map(|f| questions(s, f)).fold(vec![], |mut v: Vec<(&'static str, String)>, q| { if !v.contains(&q) && !examples.iter().any(|e| e.text == q.1) { v.push(q) } v });
    Some(Sheet { name, subject: subject(t, name, &forms, kind, own.is_some()), lede, calls, ask, examples, state, forms, function: kernel, kind, options, used_by })
}
/// The usage of names that only stand inside calls of others.
pub const NAME: &str = "a name that other functions understand";
/// An option in a call that uses it: in Plot if that knows it, otherwise in the first picture that does.
pub fn shown_with(option: &str, value: &str, used_by: &[&str]) -> String {
    let (call, rest) = value.split_once(" in ").unwrap_or((value, ""));
    let picture = if !rest.is_empty() { rest } else if used_by.contains(&"Plot") { "Plot[Sin[x], {x, 0, 6}]" } else { match used_by.first() { Some(&"ArrayPlot") => "ArrayPlot[{{1, 0}, {0, 1}}]", Some(&"BarChart") => "BarChart[{3, 5, 2}]", Some(&"ContourPlot") => "ContourPlot[x^2 - y^2, {x, -2, 2}, {y, -2, 2}]", Some(p) if p.contains("3D") => "Plot3D[x y, {x, -1, 1}, {y, -1, 1}]", _ => "ListPlot[{1, 4, 9, 16}]" } };
    format!("{}, {option} -> {call}]", picture.strip_suffix(']').unwrap_or(picture))
}
fn subject(t: &Table, name: &str, forms: &[&Form], kind: Option<&KindRow>, option: bool) -> String {
    let common = |a: &str| matches!(a, "basics" | "measures");
    let area = forms.iter().map(|f| f.area).chain(kind.map(|k| k.area)).find(|a| !common(a));
    let listed = || fields(SUBJECTS).find(|l| l[3].split(' ').any(|n| n == name)).map(|l| l[0]);
    // A picture belongs to the pictures, also if another area has a word for it
    if t.kinds.iter().any(|k| k.name == name && k.def.picture) || option && forms.is_empty() {
        return "plots".into();
    }
    area.or_else(listed).unwrap_or(if forms.is_empty() { "other" } else { "basics" }).into()
}
/// How the answers of a form are found and how far that carries, in one sentence.
pub fn support(f: &Form) -> &'static str {
    match (&f.does, &f.entry.body) {
        (Does::Code(b, _), _) => match b {
            Basis::Exact => "Worked out exactly by a definition: no rounding anywhere, unless you give decimals.",
            Basis::Certified => "Worked out with bounds: every digit shown is certain.",
            Basis::Sourced => "Read in the source named here, or worked out from it.",
            Basis::Machine => "Worked out with machine numbers of about 16 digits, without bounds for the rounding.",
            Basis::Sampled | Basis::Unchecked => "Found by a method that is no proof.",
        },
        (Does::Search(..), Body::Search(_, quod_area::Claim::Whole(_))) => "The answer is looked for. Afterwards a separate checker tries to prove that it is right, and only then it is called proved.",
        (Does::Search(..), Body::Search(_, quod_area::Claim::Holds(_))) => "The answer is looked for, and a separate checker proves a part of what makes it right.",
        (Does::Search(..), _) => "The answer is looked for, and nothing here can check it afterwards.",
        (Does::Means(_), _) => "Defined by other functions, and as certain as they are.",
        (Does::Relation(_) | Does::System(_), _) => "The formula is solved for what you ask for, and the answer is put back into it before it is shown.",
        (Does::Column(..) | Does::Rows(_) | Does::Top(..) | Does::Where(..), _) => "Read in a table with the sources named here.",
        (Does::Known, _) => "Every answer says itself how far it was checked.",
        (Does::Planned, _) => "",
    }
}
impl Sheet<'_> {
    /// For the terminal.
    pub fn text(&self) -> String {
        let mut o = format!("{}\n    {}\n", self.name, sentence(&bare(&self.lede)));
        match self.state {
            State::Works => {}
            State::Planned if self.lede.starts_with("not offered") => {}
            State::Planned => o += "    It cannot be computed yet.\n",
            State::Off(who) => o += &format!("    It is off until {who} has read it, because a mistake could hurt somebody.\n"),
        }
        let mut list = |title: &str, v: Vec<String>| if !v.is_empty() { o += &format!("\n{title}\n{}", v.iter().map(|l| format!("    {l}\n")).collect::<String>()) };
        list("How to call it", self.calls.iter().map(|(c, d)| if d.is_empty() { c.clone() } else { format!("{c}\n        {}", sentence(d)) }).collect());
        list("Ask for it in words", self.ask.iter().filter(|q| q.0 == "en").take(5).map(|q| q.1.clone()).collect());
        list("Examples", self.examples.iter().filter(|e| !e.refused).take(6).map(|e| e.text.clone()).collect());
        list("Options", if self.options.is_empty() { vec![] } else { vec![self.options.join(", ")] });
        list("Always", self.forms.iter().flat_map(|f| f.entry.laws).map(|l| l.to_string()).collect());
        list("See", self.forms.iter().map(|f| f.entry.cite).filter(|c| !c.is_empty()).map(String::from).fold(vec![], |mut v: Vec<String>, c| { if !v.contains(&c) { v.push(c) } v }));
        o
    }
}
