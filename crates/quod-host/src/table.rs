//! From the lists of the areas to the one table that the kernel, the reader, the page, the help and the gate use.
//!
//! A start reads the kinds and no more. Which functions there are and what they are asked for stands in the [`Index`], and an
//! entry, with its formulas or rows, is read when a question comes to it, because there will be thousands and a question
//! needs two or three. Every build with checks and the gate read all of them at once: see [`Table::check`].
use crate::index::{self, flag, Index, Part};
use crate::solve::{Laws, Letter};
use quod_area::{fold, unit, Area, Body, Claim, Entry, KindDef, Run, Search, KIND};
use quod_expr::{Expr, Source};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock};

/// Is this expression a value of the kind?
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fit {
    Yes,
    No,
    /// It may become one: a name without a value, a call that stands for itself.
    Open,
}
pub struct Param {
    pub name: &'static str,
    pub kind: usize,
    pub default: Option<Expr>,
    /// Given as `Name -> value`.
    pub option: bool,
}
pub struct KindRow {
    pub name: &'static str,
    pub area: &'static str,
    pub entry: &'static Entry,
    pub def: KindDef,
    pub facts: Option<Facts>,
}
impl KindRow {
    pub(crate) fn new(a: &'static Area, e: &'static Entry) -> Result<KindRow, String> {
        let table = KindDef { also: &["Entity"], ..KIND };
        let (def, facts) = match e.body {
            Body::Facts(text) => (table, Some(Facts::new(Text::Plain(text))?)),
            Body::Pack(p) => (table, Some(Facts::new(Text::Packed(quod_data::Packed::later(p)?))?)),
            Body::Packed(b) => (table, Some(Facts::new(Text::Packed(quod_data::Packed::new(b)?))?)),
            Body::Kind(d) => (d, None),
            _ => (KIND, None),
        };
        Ok(KindRow { name: e.sig, area: a.name, entry: e, def, facts })
    }
    /// Does the first sample stand for a call of a function with such a name?
    pub(crate) fn call_of(&self, name: &dyn Fn(&str) -> bool) -> bool {
        self.def.samples.first().and_then(|s| s.1.split_once('[')).is_some_and(|(h, _)| name(h))
    }
}
/// The kinds of all areas. There will be thousands, and a question means a few: each is read when somebody asks for it by its
/// number. What has to be known of all of them stands in the [`Index`].
pub struct Kinds {
    areas: Vec<&'static Area>,
    /// The number of the first entry of every area.
    starts: Vec<usize>,
    /// Which entry each kind is.
    entries: index::Row,
    rows: Vec<OnceLock<KindRow>>,
}
impl Kinds {
    pub fn len(&self) -> usize {
        self.rows.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    /// All of them, for lists and checks.
    pub fn iter(&self) -> impl Iterator<Item = &KindRow> + Clone {
        (0..self.len()).map(|k| &self[k])
    }
    fn entry(&self, k: usize) -> (&'static Area, &'static Entry) {
        let a = self.starts.partition_point(|s| *s <= k) - 1;
        (self.areas[a], self.areas[a].entry(k - self.starts[a]))
    }
}
impl std::ops::Index<usize> for Kinds {
    type Output = KindRow;
    fn index(&self, k: usize) -> &KindRow {
        self.rows[k].get_or_init(|| {
            let (a, e) = self.entry(self.entries.at(k));
            // The index was made of this very entry, and found no fault in it
            KindRow::new(a, e).unwrap_or_else(|m| unreachable!("{}: {m}", e.sig))
        })
    }
}
/// A table of facts. The columns are known at once, the rows when they are first asked for.
pub struct Facts {
    pub columns: Vec<(&'static str, &'static str, &'static str)>,
    pub sources: Vec<Arc<Source>>,
    /// Which source each column has.
    pub from: Vec<usize>,
    text: Text,
    rows: OnceLock<Rows>,
}
#[derive(Clone, Copy)]
enum Text {
    Plain(&'static str),
    Packed(quod_data::Packed<'static>),
}
/// A missing figure is an empty field.
#[derive(Default)]
pub struct Rows {
    pub rows: Vec<Vec<&'static str>>,
    /// Words without accents to rows. Several rows may share a name, as London does.
    pub names: HashMap<String, Vec<usize>>,
    /// Row and column to the time for which a figure is true.
    pub times: HashMap<(usize, usize), &'static str>,
    /// Why there are none.
    pub fault: Option<String>,
}
/// A formula of an entry, read when it is used.
pub struct Late(&'static str, OnceLock<Expr>);
impl Late {
    fn new(text: &'static str) -> Late {
        Late(text, OnceLock::new())
    }
    /// What cannot be read is no value at all. `Table::check` has seen that it can.
    pub fn get(&self) -> &Expr {
        self.1.get_or_init(|| quod_expr::parse(self.0).unwrap_or_else(|_| Expr::sym("$Failed")))
    }
}
pub enum Does {
    Planned,
    /// The kernel computes it.
    Known,
    Code(quod_area::Basis, Run),
    /// With what the checker is to prove, and whether that settles the answer.
    Search(Search, Option<(Late, bool)>),
    Means(Late),
    Relation(Laws),
    System(Laws),
    Column(usize, usize),
    /// All rows, the rows with the most or least in a column, those above or below a value.
    Rows(usize),
    Top(usize, usize, bool),
    Where(usize, usize, bool),
}
/// One signature of one name.
pub struct Form {
    pub area: &'static str,
    pub name: &'static str,
    pub entry: &'static Entry,
    /// Arguments that are part of what the form is, before the parameters: `EntityMax["Planet", "Radius"]`.
    pub prefix: Vec<Expr>,
    pub params: Vec<Param>,
    pub gives: usize,
    pub usage: String,
    /// Written without brackets: a constant, or the name of an option.
    pub constant: bool,
    valid: OnceLock<Vec<(Expr, String)>>,
    pub does: Does,
    pub phrases: Vec<(&'static str, String)>,
    /// Has a person other than the author read it as it is now?
    pub reviewed: bool,
    /// Who has to read it before it answers; it is off until then.
    pub off: &'static str,
}
/// What most answers look like. A value of any other form is shown to every kind, which opens some 900 entries, and in the browser
/// everything that is opened by an everyday question belongs to the first download: hence dates, times and drawings stand here.
const SHAPES: [&str; 16] = [
    "a text", "a whole number", "a number", "a truth", "a name", "Quantity", "List", "Plus", "Times", "Power", "DateObject", "TimeObject", "Entity", "HolidayDate", "DiceSet", "Drawing",
];
pub struct Table {
    pub areas: Vec<&'static Area>,
    pub kinds: Kinds,
    pub(crate) index: Index,
    /// The forms of every entry that somebody has asked for.
    made: Vec<OnceLock<Vec<Form>>>,
}
/// What is wrong, and whose fault it is: that area is left out, and the others work.
#[derive(Debug)]
pub struct Bad {
    pub area: &'static str,
    pub text: String,
}
struct Sig {
    name: &'static str,
    /// Name, kind, default, option?
    params: Vec<(&'static str, &'static str, &'static str, bool)>,
    gives: &'static str,
    /// `$MachineEpsilon`, without brackets
    constant: bool,
}
fn signature(s: &'static str) -> Result<Sig, String> {
    let bad = || format!("this signature cannot be read: {s}");
    let (call, gives) = s.rsplit_once("->").ok_or_else(bad)?;
    // A constant has no brackets
    let Some((name, rest)) = call.trim().split_once('[') else { return Ok(Sig { name: call.trim(), params: vec![], gives: gives.trim(), constant: true }) };
    let inner = rest.strip_suffix(']').ok_or_else(bad)?;
    let mut v = vec![];
    // Defaults may contain commas inside brackets
    let (mut depth, mut from) = (0, 0);
    let ends: Vec<usize> = inner.char_indices().filter_map(|(k, c)| match c {
        '[' | '{' => { depth += 1; None }
        ']' | '}' => { depth -= 1; None }
        ',' if depth == 0 => Some(k),
        _ => None,
    }).chain([inner.len()]).collect();
    for k in ends {
        let p = inner[from..k].trim();
        from = (k + 1).min(inner.len());
        if !p.is_empty() {
            let (head, d) = p.split_once('=').unwrap_or((p, ""));
            let (n, k, option) = match head.split_once("->") {
                Some((n, k)) => (n, k, true),
                None => head.split_once(':').map(|(n, k)| (n, k, false)).ok_or_else(bad)?,
            };
            if option && d.is_empty() {
                return Err(format!("the option {} has no default", n.trim()));
            }
            v.push((n.trim(), k.trim(), d.trim(), option));
        }
    }
    Ok(Sig { name, params: v, gives: gives.trim(), constant: false })
}
pub fn put(e: &Expr, names: &[&str], args: &[Expr]) -> Expr {
    e.rebuild_with(&|t| t.as_sym().and_then(|s| names.iter().position(|p| *p == s.name())).and_then(|k| args.get(k)).cloned(), &mut |t| t)
}
/// A default goes to the area as it stands in the signature, so 1/10 has to be the number and not a product.
fn fractions(e: Expr) -> Expr {
    match e.args_of("Times") {
        Some([a, b]) => match (a.as_i64(), b.args_of("Power").map(|p| (p[0].as_i64(), p[1].as_i64()))) { (Some(n), Some((Some(d), Some(-1)))) if d != 0 => Expr::frac(n, d), _ => e },
        _ => match e.head_name() { Some(h) if !e.is_atom() => Expr::call(h, e.args().iter().cloned().map(fractions).collect()), _ => e },
    }
}

/// The expression with `x` in place of `#`.
pub fn slot(card: &Expr, x: &Expr) -> Expr {
    card.rebuild_with(&|t| if t.args_of("Slot").is_some() { Some(x.clone()) } else { None }, &mut |t| t)
}
impl Table {
    /// The areas as they are now, whatever they are: the index is made first. The program itself has its index from the time
    /// when it was built.
    pub fn new(areas: &[&'static Area], reviewed: &str) -> Result<Table, Bad> {
        Ok(Table::with(areas, Index::new(Vec::leak(index::make(areas, reviewed)?)).expect("it was just made")))
    }
    /// With an index of these very areas.
    pub fn with(areas: &[&'static Area], index: Index) -> Table {
        let areas = index::all(areas);
        let mut n = 0;
        let starts = areas.iter().map(|a| { n += a.count(); n - a.count() }).collect();
        let entries = index.row(Part::Kinds);
        let kinds = Kinds { areas: areas.clone(), starts, entries, rows: std::iter::repeat_with(OnceLock::new).take(entries.len()).collect() };
        Table { areas, kinds, index, made: std::iter::repeat_with(OnceLock::new).take(n).collect() }
    }
    pub(crate) fn entry(&self, k: usize) -> (&'static Area, &'static Entry) {
        self.kinds.entry(k)
    }
    pub(crate) fn has_flag(&self, k: usize, f: usize) -> bool {
        self.index.row(Part::Flags).at(k) & f != 0
    }
    /// The kinds with one of these flags.
    pub(crate) fn flagged(&self, f: usize) -> impl Iterator<Item = usize> + '_ {
        self.index.row(Part::Flags).iter().enumerate().filter(move |x| x.1 & f != 0).map(|x| x.0)
    }
    /// The name of a kind, which alone does not open it.
    pub fn name(&self, k: usize) -> &'static str {
        self.index.texts(Part::KindNames).get(self.index.row(Part::KindAt).at(k))
    }
    /// Does the kind `k` belong to `kind`, or is it that?
    pub fn is(&self, k: usize, kind: usize) -> bool {
        self.index.list(Part::Above, k).iter().any(|x| x == kind)
    }
    /// The kinds whose values may stand where one of `kind` is wanted. Any quantity may, and is looked at then.
    pub(crate) fn stand(&self, kind: usize) -> Vec<usize> {
        let mut v: Vec<usize> = self.index.list(Part::Below, kind).iter().collect();
        if let Some(q) = self.kind("Quantity").ok().filter(|q| self.has_flag(kind, flag::UNIT) && !v.contains(q)) {
            v.push(q);
            v.sort();
        }
        v
    }
    /// The kinds that can be turned into this one, each with the way to do it.
    pub(crate) fn turns(&self, kind: usize) -> impl Iterator<Item = (usize, &'static str)> + '_ {
        let r = self.index.row(Part::Turns);
        (0..r.len() / 3).filter(move |k| r.at(3 * k) == kind).map(move |k| (r.at(3 * k + 1), self.kinds[r.at(3 * k + 1)].def.becomes[r.at(3 * k + 2)].1))
    }
    /// What a value looks like, if it is one of those that most answers are: then the index knows which kinds cannot have it.
    fn shape(e: &Expr) -> Option<usize> {
        SHAPES.iter().position(|s| *s == match e.head_name() {
            Some(h) if !e.is_atom() => h,
            _ if e.as_str().is_some() => "a text",
            _ if e.as_int().is_some() => "a whole number",
            _ if e.is_number() => "a number",
            _ if e.is_sym("True") || e.is_sym("False") => "a truth",
            _ if e.as_sym().is_some() => "a name",
            _ => "",
        })
    }
    /// Which of these shapes each kind takes. A kind decides with code of its own, so it is asked about each value in the
    /// samples and examples of all areas. Builds with checks look at every answer again: see [`Table::kind_of`].
    pub(crate) fn takes(&self) -> Vec<Vec<usize>> {
        let samples = self.kinds.iter().flat_map(|k| k.def.samples.iter()).map(|s| s.1);
        let examples = self.areas.iter().flat_map(|a| a.all()).flat_map(|e| e.examples.iter().map(|x| x.1));
        let mut texts: Vec<&str> = samples.chain(examples).chain(["2/3", "0.5", "1 + 2 I", "True", "x", "x + 1", "2 x", "x^2", "{}", "{x -> 2}", "DateObject[\"Today\"]", "Entity[\"Planet\", \"Mars\"]"]).filter(|t| !t.starts_with("refused")).collect();
        texts.sort();
        texts.dedup();
        let mut all: Vec<(usize, Expr)> = texts.into_iter().filter_map(|t| quod_expr::parse(t).ok()).filter_map(|e| Some((Table::shape(&e)?, e))).collect();
        all.sort_by_key(|x| x.0);
        (0..self.kinds.len()).map(|k| {
            if self.has_flag(k, flag::HEAD | flag::FACTS) { vec![] } else { all.chunk_by(|a, b| a.0 == b.0).filter(|g| g.iter().any(|x| self.fit(&x.1, k) == Fit::Yes)).map(|g| g[0].0).collect() }
        }).collect()
    }
    /// Can this kind have this value, as far as the index knows? `shape`: what it looks like.
    fn may(&self, e: &Expr, shape: Option<usize>, k: usize) -> bool {
        if matches!(self.name(k), "Layout" | "Picture") {
            return true;
        }
        if self.has_flag(k, flag::HEAD) {
            return e.head_name() == Some(self.name(k));
        }
        if self.has_flag(k, flag::FACTS) {
            return e.args_of("Entity").and_then(|a| a.first()?.as_str()) == Some(self.name(k));
        }
        shape.is_none_or(|s| self.index.list(Part::Takes, k).iter().any(|x| x == s))
    }
    /// How many forms there are.
    pub fn len(&self) -> usize {
        let first = self.index.row(Part::First);
        first.at(first.len().saturating_sub(1))
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// The form with this number.
    pub fn at(&self, k: usize) -> &Form {
        let first = self.index.row(Part::First);
        let n = first.below(k);
        &self.made[n].get_or_init(|| self.settled(n, first.at(n)))[k - first.at(n)]
    }
    /// All of them, which takes the time of reading them.
    pub fn forms(&self) -> impl Iterator<Item = &Form> {
        (0..self.len()).map(|k| self.at(k))
    }
    /// The numbers of the forms of an area.
    pub fn of_area(&self, name: &str) -> std::ops::Range<usize> {
        let first = self.index.row(Part::First);
        let starts = &self.kinds.starts;
        self.areas.iter().position(|a| a.name == name).map_or(0..0, |a| first.at(starts[a])..first.at(starts[a] + self.areas[a].count()))
    }
    /// The numbers of the forms of a name.
    pub fn named(&self, name: &str) -> impl Iterator<Item = usize> + Clone {
        self.index.texts(Part::Names).find(name).map(|k| self.index.list(Part::Named, k).iter()).into_iter().flatten()
    }
    pub fn names(&self) -> impl Iterator<Item = &'static str> {
        self.index.texts(Part::Names).iter()
    }
    pub fn has(&self, name: &str) -> bool {
        self.index.texts(Part::Names).find(name).is_some()
    }
    /// The tables that have a row of this name, written as `fold` writes it. The others are not even read.
    pub fn tables_with(&self, name: &str) -> Vec<usize> {
        let mut v: Vec<usize> = self.index.tables(name).chain(self.index.row(Part::Packed).iter()).filter(|k| self.kinds[*k].facts.as_ref().is_some_and(|f| !f.named(name).is_empty())).collect();
        v.sort();
        v
    }
    /// The rule that a working names.
    pub fn rule(&self, name: &str) -> Option<&'static Entry> {
        self.index.row(Part::Rules).iter().map(|k| self.entry(k).1).find(|e| e.sig == name)
    }
    /// Those that wait for a reader from the field.
    pub fn waiting(&self) -> impl Iterator<Item = &Form> {
        self.index.row(Part::Off).iter().map(|k| self.at(k))
    }
    /// The forms of an entry as they answer: with their words in other languages, and with who has read them.
    fn settled(&self, n: usize, first: usize) -> Vec<Form> {
        let (a, e) = self.entry(n);
        let mut v = self.forms_of(a, e).unwrap_or_default();
        let read = self.index.row(Part::Read);
        let reviewed = read.len() > 0 && read.at(read.below(n)) == n;
        for (k, f) in v.iter_mut().enumerate() {
            f.reviewed = reviewed;
            for l in a.languages.iter().flat_map(|(tag, text)| text.lines().map(move |l| (*tag, l.split('\t').collect::<Vec<_>>()))).filter(|l| l.1[0] == f.name) {
                if self.named(f.name).find(|k| self.of_area(a.name).contains(k)) == Some(first + k) {
                    f.phrases.extend(l.1.get(2).into_iter().flat_map(|p| p.split(" ; ")).map(|p| (l.0, p.to_string())));
                }
            }
            if reviewed || matches!(f.does, Does::Planned) {
                continue;
            }
            f.off = if e.expert.is_empty() { a.expert } else { e.expert };
            if !f.off.is_empty() {
                // The words of a formula are the names of its result, which only a formula that answers can read
                if matches!(f.does, Does::Relation(_) | Does::System(_)) {
                    f.phrases.clear();
                }
                f.does = Does::Planned;
            }
        }
        v
    }
    /// Is every name in the texts of other languages one of the area?
    pub(crate) fn languages(&self) -> Result<(), Bad> {
        for a in &self.areas {
            for (tag, text) in a.languages {
                if let Some(n) = text.lines().filter(|l| !l.is_empty()).map(|l| l.split('\t').next().unwrap_or(l)).find(|n| !self.named(n).any(|k| self.of_area(a.name).contains(&k))) {
                    return Err(Bad { area: a.name, text: format!("{tag}: there is no {n}") });
                }
            }
        }
        Ok(())
    }
    /// Reads everything that a start leaves unread: a mistake in it is the author's, and is found before anybody asks.
    pub fn check(&self) -> Result<(), Bad> {
        for k in self.kinds.iter() {
            let bad = |text: String| Bad { area: k.area, text: format!("{}: {text}", k.name) };
            let Some(f) = &k.facts else { continue };
            if let Some(m) = &f.rows().fault {
                return Err(bad(m.clone()));
            }
            for (c, (name, unit, _)) in f.columns.iter().enumerate() {
                let gives = self.column(unit).map_err(bad)?;
                let to = &self.kinds[gives];
                // A figure that cannot be read would later be taken for a missing one
                let fits = |v: &str| v.is_empty() || match to.name {
                    "Integer" => unit::is_number(v) && !v.contains(['.', 'e', 'E']),
                    "Number" | "Quantity" => unit::is_number(v),
                    _ => to.facts.as_ref().is_none_or(|t| t.named(&fold(v)).len() == 1),
                };
                if let Some(r) = f.rows().rows.iter().find(|r| !fits(r[c + 2])) {
                    return Err(bad(format!("{name} of {}: \"{}\" is not {}. Write figures as 1400000000 or 1.4e9, and leave the field empty if there is none", r[0], r[c + 2], self.describe(gives))));
                }
            }
        }
        let mut rules = HashSet::new();
        for (a, e) in self.areas.iter().flat_map(|a| a.all().map(move |e| (a, e))) {
            let bad = |text: String| Bad { area: a.name, text: format!("{}: {text}", e.sig) };
            if let Body::Rule(a, b) = e.body {
                for s in [a, b] {
                    quod_expr::parse(s).map_err(|m| bad(format!("{s}: {}", m.msg)))?;
                }
                if !rules.insert(e.sig) {
                    return Err(bad("there is a rule with this name already".into()));
                }
            }
            for f in self.forms_of(a, e).map_err(bad)? {
                match &f.does {
                    Does::Means(e) | Does::Search(_, Some((e, _))) => drop(quod_expr::parse(e.0).map_err(|m| bad(format!("{}: {}", e.0, m.msg)))?),
                    Does::Relation(l) | Does::System(l) => if let Some(m) = &l.law().fault { return Err(bad(m.clone())) },
                    _ => drop(conditions(f.entry).map_err(bad)?),
                }
            }
        }
        Ok(())
    }
    /// What the figures of a column are, from what the head of the table says about it.
    fn column(&self, unit: &str) -> Result<usize, String> {
        self.kind(if self.kind(unit).is_ok() { unit } else if unit.is_empty() { "Number" } else { "Quantity" })
    }
    pub fn kind(&self, n: &str) -> Result<usize, String> {
        self.index.texts(Part::KindNames).find(n).map(|k| self.index.row(Part::KindOf).at(k)).ok_or_else(|| format!("there is no kind {n}"))
    }
    /// Is it a table?
    pub fn is_table(&self, k: usize) -> bool {
        self.has_flag(k, flag::FACTS)
    }
    /// The letters of a formula or a system.
    fn laws(&self, e: &'static Entry, name: Option<&'static str>, letters: Vec<(&'static str, &'static str, usize)>) -> Result<Laws, String> {
        // A letter that is a word is called by it: `height: Length` is the height and then the length
        let spoken = |n: &str| matches!(e.body, Body::Relation(_)) && n.len() > 3 && n.starts_with(char::is_lowercase) && !e.letters.iter().any(|l| l.0 == n);
        let words: Vec<Vec<&'static str>> = letters.iter().map(|l| {
            let own = Some(l.0).filter(|n| spoken(n));
            own.into_iter().chain(l.1.split('|').filter(|w| !w.is_empty() && own != Some(w))).collect()
        }).collect();
        if let Some(k) = words.iter().position(Vec::is_empty) {
            return Err(format!("nobody can ask for {n}: write .letters(&[(\"{n}\", \"what people call it\")])", n = letters[k].0));
        }
        let list: Vec<Letter> = letters.iter().enumerate().map(|(k, l)| {
            let shared = words.iter().enumerate().any(|(j, w)| j != k && w[0] == words[k][0]);
            Letter { name: l.0, words: words[k].clone(), kind: l.2, unit: self.kinds[l.2].def.unit, key: if shared { format!("{} {}", words[k][0], l.0) } else { words[k][0].into() } }
        }).collect();
        if let Some(u) = e.units.iter().find(|u| !unit::unit(u).is_some_and(|u| list.iter().any(|l| unit::unit(l.unit).is_some_and(|k| k.dim == u.dim)))) {
            return Err(format!("{u} is not a unit of any letter"));
        }
        Ok(Laws::new(e, name, list))
    }
    /// What one entry says, taken apart: the signature, the letters, the columns of a table.
    pub(crate) fn forms_of(&self, a: &'static Area, e: &'static Entry) -> Result<Vec<Form>, String> {
        let mut out = vec![];
        let form = |name, prefix, params, gives, usage: String, does, phrases: Vec<String>| Form { area: a.name, name, entry: e, prefix, params, gives, usage, constant: false, valid: OnceLock::new(), does, phrases: phrases.into_iter().map(|p| ("en", p)).collect(), reviewed: false, off: "" };
        if let Body::Facts(_) | Body::Packed(_) | Body::Pack(_) = e.body {
            let k = self.kind(e.sig)?;
            let (one, many) = e.usage.split_once('|').ok_or("the usage of a table is one and many: \"a planet|planets\"")?;
            let bare = one.split_once(' ').map_or(one, |x| x.1);
            let (list, any) = (self.kind("List")?, self.kind("Entity")?);
            let cols = self.kinds[k].facts.as_ref().map(|f| f.columns.clone()).unwrap_or_default();
            let of = Expr::str(e.sig);
            out.push(form("EntityList", vec![of.clone()], vec![], list, format!("all {many} in the table"), Does::Rows(k), vec![format!("(list of|all|names of) {many}")]));
            for (c, (name, unit, words)) in cols.into_iter().enumerate() {
                let gives = self.column(unit)?;
                let to = &self.kinds[gives];
                if !(to.facts.is_some() || matches!(to.name, "Number" | "Integer" | "Text" | "Quantity")) || to.name == "Quantity" && unit::unit(unit).is_none() {
                    return Err(format!("{name}: {unit} is not a unit, Number, Integer, Text or a table"));
                }
                let w = words.replace(',', "|");
                let first = words.split(',').next().unwrap_or(name);
                let x = Param { name: "x", kind: k, default: None, option: false };
                out.push(form(name, vec![], vec![x], gives, format!("{first} of {one}"), Does::Column(k, c), vec![format!("({w}) of {{x}}"), format!("{{x}} ({w})")]));
                if ["Number", "Quantity", "Integer"].contains(&self.kinds[gives].name) {
                    let at = vec![of.clone(), Expr::str(name)];
                    for (f, more, said, say) in [("EntityMax", true, "largest|greatest|highest|biggest|most", "the most"), ("EntityMin", false, "smallest|least|lowest|fewest", "the least")] {
                        out.push(form(f, at.clone(), vec![], any, format!("the {bare} with {say} {first}"), Does::Top(k, c, more), vec![format!("{bare} with ({said}) ({w})"), format!("which {bare} has ({said}) ({w})")]));
                    }
                    for (f, more, said, say) in [("EntityAbove", true, "above|over|greater than|more than|larger than", "above"), ("EntityBelow", false, "below|under|less than|smaller than", "below")] {
                        out.push(form(f, at.clone(), vec![Param { name: "q", kind: gives, default: None, option: false }], list, format!("the {many} whose {first} is {say} a value"), Does::Where(k, c, more), vec![format!("{many} with [a] ({w}) ({said}) {{q}}")]));
                    }
                }
            }
            return Ok(out);
        }
        if let Body::Kind(_) | Body::Rule(..) = e.body {
            return Ok(out);
        }
        let read = |s: &str| quod_expr::parse(s).map_err(|m| format!("{s}: {}", m.msg));
        if let Body::System(letters, _) = e.body {
            let v = letters.iter().map(|(n, w, k)| Ok((*n, *w, self.kind(k)?))).collect::<Result<Vec<_>, String>>()?;
            let (laws, any) = (self.laws(e, None, v)?, self.kind("Any")?);
            out.push(form(e.sig, vec![], vec![], any, e.usage.into(), Does::System(laws), e.ask.iter().map(|p| p.to_string()).collect()));
            return Ok(out);
        }
        let s = signature(e.sig)?;
        let mut params = vec![];
        for (n, k, d, option) in s.params {
            params.push(Param { name: n, kind: self.kind(k)?, default: if d.is_empty() { None } else { Some(fractions(read(d)?)) }, option });
        }
        let does = match e.body {
            Body::Planned => Does::Planned,
            Body::Known => Does::Known,
            Body::Code(b, f) => Does::Code(b, f),
            Body::Search(f, Claim::Nothing) => Does::Search(f, None),
            Body::Search(f, Claim::Whole(c)) => Does::Search(f, Some((Late::new(c), true))),
            Body::Search(f, Claim::Holds(c)) => Does::Search(f, Some((Late::new(c), false))),
            Body::Means(s) => Does::Means(Late::new(s)),
            Body::Relation(_) => {
                // The result is a letter as well, with the name of the function and the words of its first phrase
                let named = |p: &Param| e.letters.iter().find(|l| l.0 == p.name).map_or(self.kinds[p.kind].def.words, |l| l.1);
                let mut v: Vec<_> = params.iter().map(|p| (p.name, named(p), p.kind)).collect();
                v.push((s.name, e.ask.first().copied().unwrap_or(s.name), self.kind(s.gives)?));
                Does::Relation(self.laws(e, Some(s.name), v)?)
            }
            Body::Kind(_) | Body::Facts(_) | Body::Packed(_) | Body::Pack(_) | Body::System(..) | Body::Rule(..) => return Ok(out),
        };
        if !e.binds.is_empty() && !params.iter().any(|p| p.name == e.binds) {
            return Err(format!("binds: there is no parameter {}", e.binds));
        }
        let gives = self.kind(s.gives)?;
        out.push(Form { constant: s.constant, ..form(s.name, vec![], params, gives, e.usage.into(), does, e.ask.iter().map(|p| p.to_string()).collect()) });
        Ok(out)
    }
    /// Does `e` belong to the kind? A row of a table belongs to its own table only.
    pub fn fit(&self, e: &Expr, k: usize) -> Fit {
        let d = &self.kinds[k];
        let formed = |e: &Expr| d.def.formed.is_none_or(|f| f(e)) && d.def.boxes.is_none_or(|f| f(e).is_some());
        let yes = match (&d.facts, d.def.is) {
            _ if d.name == "Layout" => self.boxes(e).is_some(),
            _ if d.name == "Picture" => self.picture(e),
            (Some(_), _) => e.args_of("Entity").and_then(|a| a.first()?.as_str()) == Some(d.name),
            (_, Some(is)) => is(e) && (d.def.unit.is_empty() || unit::of(e).map(|u| u.dim) == unit::unit(d.def.unit).map(|u| u.dim)) && formed(e),
            _ => e.head_name() == Some(d.name) && formed(e),
        };
        let value = || e.is_number() || e.as_str().is_some() || e.is_list() || e.is_sym("True") || e.is_sym("False") || e.head_name().is_some_and(|h| matches!(h, "Rule" | "List" | "Quantity") || self.kind(h).is_ok_and(|k| self.has_flag(k, flag::HEAD)));
        if yes { Fit::Yes } else if value() { Fit::No } else { Fit::Open }
    }
    /// How a layout is built, if it is one.
    pub fn boxes(&self, e: &Expr) -> Option<quod_area::layout::Boxes> {
        // The rows of a Dataset look as a table of them does
        if let Some([rows]) = e.args_of("Dataset").filter(|a| a[0].args_of("List").is_some_and(|l| !l.is_empty())) {
            return self.boxes(&Expr::call("TableForm", vec![rows.clone()]));
        }
        self.kinds[self.kind(e.head_name()?).ok()?].def.boxes?(e)
    }
    /// Is it a call that the library for pictures draws? A plain Plot is a function of the kernel, and one with options is not.
    pub fn picture(&self, e: &Expr) -> bool {
        e.head_name().is_some_and(|h| h == "Plot" || self.kind(h).is_ok_and(|k| self.kinds[k].def.picture))
    }
    /// What is wrong with a call that has the name of a kind and is no value of it.
    pub fn wrong(&self, e: &Expr) -> Option<String> {
        self.misused(e).or_else(|| self.kinds[self.kind(e.head_name()?).ok()?].def.why?(e))
    }
    /// A picture or a layout that somebody calculates with. The kernel refuses sums, products and powers of layouts itself;
    /// rules for every head would cost time at each start.
    pub fn misused(&self, e: &Expr) -> Option<String> {
        const WORK: &[&str] = &["Plus", "Times", "Power", "Dot", "Cross", "Det", "Inverse", "Tr", "Transpose", "MatrixPower", "Eigenvalues", "Eigenvectors", "LinearSolve"];
        let mut found = None;
        e.visit(&mut |t| {
            if t.head_name().is_some_and(|h| WORK.contains(&h)) {
                found = t.args().iter().find_map(|a| if self.picture(a) { Some(format!("{}[...] is a picture, and nothing can be calculated with it", a.head_name()?)) } else { self.boxes(a).and(a.head_name()).map(quod_kernel::arranges) });
            }
            found.is_none()
        });
        found
    }
    /// Is it a number that never has a unit, such as an efficiency? A size may be 3 or 3 m, so it is not.
    pub fn pure(&self, k: usize) -> bool {
        self.kinds[k].def.unit.is_empty() && self.fit(&unit::quantity(Expr::from(1), "m"), k) != Fit::Yes
    }
    /// The kind a value belongs to: the first that has something to show. Nothing if it is one that has nothing to say about it.
    ///
    /// Some kinds look through a table for an answer, so nobody is asked who cannot have it. A text is not offered to kinds that
    /// have nothing to say, and there are many of them.
    pub fn kind_of(&self, e: &Expr) -> Option<&KindRow> {
        const SPEAKS: usize = flag::CARDS | flag::FACTS | flag::SHORT;
        let shape = Table::shape(e);
        let fits = |k: &usize| self.fit(e, *k) == Fit::Yes;
        let mut silent = vec![];
        for k in self.index.row(Part::Order).iter().filter(|k| self.may(e, shape, *k)) {
            if !self.has_flag(k, SPEAKS) {
                silent.push(k);
            } else if fits(&k) {
                // One before it that says nothing goes first all the same
                let found = Some(k).filter(|_| e.as_str().is_some() || !silent.iter().any(fits));
                debug_assert_eq!(found, self.slowly(e), "{e} is of a kind that the samples do not show");
                return found.map(|k| &self.kinds[k]);
            }
        }
        debug_assert_eq!(None, self.slowly(e), "{e} is of a kind that the samples do not show");
        None
    }
    /// The same by asking all of them, to see that the index leaves nobody out.
    fn slowly(&self, e: &Expr) -> Option<usize> {
        const SPEAKS: usize = flag::CARDS | flag::FACTS | flag::SHORT;
        let speaks = |k: &usize| self.has_flag(*k, SPEAKS);
        self.index.row(Part::Order).iter().filter(|k| e.as_str().is_none() || speaks(k)).find(|k| self.fit(e, *k) == Fit::Yes).filter(speaks)
    }
    /// The members of a list. If one of them has no short decimal, 2/3, none is written as one: 0.5, 0.6, 2/3 is hard to compare.
    /// The rows of a matrix are compared as well.
    pub fn members(&self, l: &Expr) -> Vec<String> {
        fn broken(l: &Expr) -> bool {
            l.args().iter().any(|x| x.is_list() && broken(x) || x.as_rat().is_some_and(|r| !r.is_int() && decimal(&r).is_none()))
        }
        self.row(l, broken(l))
    }
    fn row(&self, l: &Expr, broken: bool) -> Vec<String> {
        l.args().iter().map(|x| {
            if broken && x.is_list() && x.len() < 40 && self.kind_of(x).is_none_or(|k| k.def.short.is_none()) { return format!("{{{}}}", self.row(x, true).join(", ")) }
            plain(x).map(String::from).or(x.as_rat().filter(|_| broken).map(|r| r.to_string())).unwrap_or_else(|| self.say(x))
        }).collect()
    }
    /// How to put it in one line.
    pub fn say(&self, e: &Expr) -> String {
        if let Some(d) = e.as_rat().and_then(|r| decimal(&r)) {
            return d;
        }
        // "16.7%" is ready to be read. To ask every kind whether it is one of theirs would fetch the tables of food and words
        if let Some(t) = e.as_str().filter(|t| t.starts_with(|c: char| c.is_ascii_digit()) && !t.contains(char::is_alphabetic)) {
            return t.into();
        }
        if let (Some(a @ [f, .., given]), Some(form)) = (e.args_of("SolveFor"), e.args_of("SolveFor").and_then(|a| self.form(a[0].as_str()?))) {
            let (Does::Relation(l) | Does::System(l)) = &form.does else { return f.to_string() };
            let word = |e: &Expr| e.as_str().map_or(String::new(), |n| l.find(n).map_or(n.into(), |k| l.letters[k].key.clone()));
            let known: Vec<String> = given.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| format!("{} {}", word(&r[0]), self.say(&r[1]))).collect();
            let thing = if matches!(form.does, Does::System(_)) { form.entry.usage } else { form.entry.ask.first().map_or(form.name, |a| a.split('|').next().unwrap_or(a)) };
            return format!("{} of {thing}, where {}", if a.len() == 3 { word(&a[1]) } else { "everything".into() }, known.join(", "));
        }
        if let Some([k, v]) = e.args_of("Rule").filter(|r| r[0].as_str().is_some()) {
            return format!("{} = {}", k.as_str().unwrap_or(""), self.say(v));
        }
        // One of several answers that are lists of words each
        if let Some([v, by]) = e.args_of("Row").filter(|r| r.len() == 2 && r[0].is_list()) {
            return format!("{{{}}}", v.args().iter().map(|x| x.as_str().map_or_else(|| self.say(x), String::from)).collect::<Vec<_>>().join(by.as_str().unwrap_or(", ")));
        }
        // A kind that bears the name of the value says it, where a wider one has no words of its own.
        let own = || self.kind(e.head_name()?).ok().filter(|k| self.fit(e, *k) == Fit::Yes).and_then(|k| self.kinds[k].def.short);
        match self.kind_of(e).and_then(|k| k.def.short).or_else(own) {
            Some(f) => f(e),
            None => match (e.args_of("Quantity"), e.args_of("Entity")) {
                (Some([v, u]), _) => {
                    let long = v.as_rat().filter(|r| v.as_int().is_none() && decimal(r).is_none());
                    // 16/3 min is 5 min 20 s to everybody
                    if let Some((small, r)) = match u.as_str() { Some("min") => Some("s"), Some("h") => Some("min"), _ => None }.zip(long.as_ref()) {
                        let all = r * &quod_num::Rat::from(60);
                        if let Some(n) = all.to_i64().filter(|n| *n > 0) {
                            return if n < 60 { format!("{n} {small}") } else { format!("{} {} {} {small}", n / 60, u.as_str().unwrap_or(""), n % 60) };
                        }
                    }
                    let number = v.as_int().and_then(|n| power(&n.to_string())).or(long.map(|r| format!("about {}", short(r.to_f64())))).unwrap_or_else(|| self.say(v));
                    // An amount of money has its sign in front, and two places if it goes up in them
                    if let (Some(sign), Some(r)) = (match u.as_str() { Some("$" | "USD") => Some("$"), Some("EUR") => Some("€"), Some("GBP") => Some("£"), _ => None }, v.as_rat()) {
                        let (minus, r) = if r.is_neg() { ("-", -r) } else { ("", r) };
                        return match (&r * &quod_num::Rat::from(100)).to_i64() {
                            Some(c) => format!("{minus}{sign}{}.{:02}", c / 100, c % 100),
                            None => format!("{minus}{sign}{}", decimal(&r).unwrap_or_else(|| format!("{:.2}", r.to_f64()))),
                        };
                    }
                    // 70°, and with its unit in letters behind a formula
                    let degrees = matches!(u.as_str(), Some("deg" | "°")) && (v.as_rat().is_some() || v.as_real().is_some());
                    let unit = match u.as_str().unwrap_or("") { "degC" => "°C", "degF" => "°F", u => u };
                    if degrees { format!("{number}°") } else { format!("{number} {unit}") }
                }
                (_, Some([_, n])) => n.as_str().unwrap_or("").into(),
                _ if e.is_list() && e.len() < 40 => format!("{{{}}}", self.members(e).join(", ")),
                _ => { let (s, cut) = e.text(400); if cut { s + " ..." } else { s } }
            },
        }
    }
    pub fn form(&self, name: &str) -> Option<&Form> {
        self.named(name).next().map(|k| self.at(k))
    }
    /// The form that takes these arguments, and the arguments with defaults and options in their places.
    pub fn choose<'t>(&'t self, name: &str, args: &[Expr]) -> Chosen<'t> {
        let mut open = false;
        let mut wrong = None;
        for f in self.named(name).map(|k| self.at(k)) {
            let Some(all) = f.given(args) else { continue };
            let fits: Vec<Fit> = all.iter().zip(&f.params).map(|(a, p)| self.fit(a, p.kind)).collect();
            if let Some(k) = fits.iter().position(|f| *f == Fit::No) {
                wrong.get_or_insert((f, k, all[k].clone()));
            } else if fits.contains(&Fit::Open) && !matches!(f.does, Does::Means(_)) {
                // Definitions may be asked about letters; everything else waits until it is known what the argument is.
                open = true;
            } else {
                return Chosen::Form(f, all);
            }
        }
        match wrong {
            Some((f, k, a)) if !open => Chosen::Wrong(f, k, a),
            _ => Chosen::Open,
        }
    }
    /// Is it a kind of number or quantity whose values can be compared with a figure?
    pub fn describe(&self, k: usize) -> String {
        let u = self.kinds[k].entry.usage;
        let u = u.split('|').next().unwrap_or(u);
        if self.kinds[k].def.unit.is_empty() { u.into() } else { format!("{} {u}", if u.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" }) }
    }
}
pub enum Chosen<'t> {
    Form(&'t Form, Vec<Expr>),
    Wrong(&'t Form, usize, Expr),
    Open,
}
impl Form {
    /// Where a function has a value; formulas keep this with their letters.
    pub fn valid(&self) -> &[(Expr, String)] {
        if matches!(self.does, Does::Relation(_) | Does::System(_) | Does::Column(..) | Does::Rows(_) | Does::Top(..) | Does::Where(..)) {
            return &[];
        }
        // One that cannot be read holds nowhere: the call is refused with its text
        self.valid.get_or_init(|| conditions(self.entry).unwrap_or_else(|m| vec![(Expr::sym("False"), m)]))
    }
    /// What a phrase can have a gap for, with its kind: the parameters, or all letters of a formula.
    pub fn holes(&self) -> Vec<(&'static str, usize)> {
        match &self.does {
            Does::Relation(l) | Does::System(l) => l.letters.iter().map(|x| (x.name, x.kind)).collect(),
            _ => self.params.iter().map(|p| (p.name, p.kind)).collect(),
        }
    }
    pub fn names(&self) -> Vec<&'static str> {
        self.holes().into_iter().map(|h| h.0).collect()
    }
    /// Why an entry that waits for its reader does not answer.
    pub fn waits(&self) -> String {
        format!("A mistake here could hurt somebody, so this stays off until {} has read it: {}", self.off, self.usage)
    }
    /// So many of the phrases are no questions: the first of a formula has the words for the thing itself.
    pub fn named(&self) -> usize {
        (matches!(self.does, Does::Relation(_) | Does::System(_)) && !self.entry.ask.is_empty()) as usize
    }
    /// The arguments in the places of the parameters, if there are as many as the form takes.
    pub fn given(&self, args: &[Expr]) -> Option<Vec<Expr>> {
        let args = args.get(self.prefix.len()..).filter(|_| args[..self.prefix.len()] == self.prefix[..])?;
        let is_option = |a: &Expr| a.args_of("Rule").and_then(|r| { let n = r[0].as_str().or_else(|| r[0].as_sym().map(|s| s.name()))?; self.params.iter().position(|p| p.option && p.name == n) });
        let (mut plain, mut out) = (args.iter().filter(|a| is_option(a).is_none()), vec![]);
        for (k, p) in self.params.iter().enumerate() {
            let set = args.iter().filter(|a| is_option(a) == Some(k)).filter_map(|a| a.args().get(1)).next();
            let a = if p.option { set } else { plain.next() };
            out.push(a.or(p.default.as_ref())?.clone());
        }
        plain.next().is_none().then_some(out)
    }
    pub fn call(&self, args: Vec<Expr>) -> Expr {
        if self.constant {
            return Expr::sym(self.name);
        }
        let args = args.into_iter().zip(&self.params).filter(|(a, p)| !p.option || p.default.as_ref() != Some(a));
        let args = args.map(|(a, p)| if p.option { Expr::call("Rule", vec![Expr::sym(p.name), a]) } else { a });
        Expr::call(self.name, self.prefix.iter().cloned().chain(args).collect())
    }
    /// The signature as people read it.
    pub fn shown(&self) -> String {
        if self.prefix.is_empty() && !matches!(self.does, Does::Column(..)) { self.entry.sig.into() } else { format!("{}[{}]", self.name, self.prefix.iter().map(|p| p.to_string()).chain(self.params.iter().map(|p| p.name.to_string())).collect::<Vec<_>>().join(", ")) }
    }
}
impl Facts {
    fn new(text: Text) -> Result<Facts, String> {
        let s = quod_data::head(match &text { Text::Plain(t) => t, Text::Packed(p) => p.head })?.0;
        let sources = s.sources.iter().map(|o| {
            let name = if s.edition.is_empty() { o.name.to_string() } else { format!("{}, edition {} of the table", o.name, s.edition) };
            let mut x = Source::new(name, "");
            (x.licence, x.retrieved) = (o.licence.into(), o.retrieved.into());
            Arc::new(x)
        }).collect();
        Ok(Facts { columns: s.columns, sources, from: s.from, text, rows: OnceLock::new() })
    }
    pub fn rows(&self) -> &Rows {
        self.rows.get_or_init(|| self.read().unwrap_or_else(|m| Rows { fault: Some(m), ..Default::default() }))
    }
    fn read(&self) -> Result<Rows, String> {
        let (mut s, rows) = match self.text { Text::Plain(t) => quod_data::head(t)?, Text::Packed(p) => (quod_data::head(p.head)?.0, unpacked(&p)?) };
        quod_data::rows(&mut s, rows)?;
        let mut names = HashMap::<String, Vec<usize>>::new();
        for (k, r) in s.rows.iter().enumerate() {
            for n in quod_data::names(r) {
                let v = names.entry(n).or_default();
                if !v.contains(&k) {
                    v.push(k);
                }
            }
        }
        Ok(Rows { rows: s.rows, names, times: s.times, fault: None })
    }
    pub fn is_packed(&self) -> bool {
        matches!(self.text, Text::Packed(_))
    }
    /// The rows with this name, written as `fold` writes it. A packed table that has none is not unpacked for that.
    pub fn named(&self, name: &str) -> &[usize] {
        match self.text {
            Text::Packed(p) if self.rows.get().is_none() && !p.may_have(name) => &[],
            _ => self.rows().names.get(name).map_or(&[], |v| v),
        }
    }
}
/// The rows of a packed table as text. A program has few of them and keeps them while it runs, however often it is set up.
fn unpacked(p: &quod_data::Packed<'static>) -> Result<&'static str, String> {
    static ALL: std::sync::Mutex<Vec<(usize, &'static str)>> = std::sync::Mutex::new(vec![]);
    let mut all = ALL.lock().unwrap_or_else(|e| e.into_inner());
    let at = p.head.as_ptr() as usize;
    if let Some(t) = all.iter().find(|t| t.0 == at) {
        return Ok(t.1);
    }
    let t: &'static str = String::leak(p.rows()?);
    all.push((at, t));
    Ok(t)
}
/// What an entry asks of its arguments, and the same as a person writes it.
pub(crate) fn conditions(e: &Entry) -> Result<Vec<(Expr, String)>, String> {
    e.valid.iter().map(|v| quod_expr::parse(v).map(|p| (unit::plain(&p), v.replace("Quantity[", "").replace(", \"", " ").replace("\"]", ""))).map_err(|m| format!("{v}: {}", m.msg))).collect()
}
/// 330103000000000000000000 as 3.30103*10^23, if that is all of it.
fn power(n: &str) -> Option<String> {
    let (sign, n) = n.strip_prefix('-').map_or(("", n), |n| ("-", n));
    let digits = n.trim_end_matches('0');
    if n.len() < 13 || digits.is_empty() || n.len() - digits.len() < 7 {
        return None;
    }
    let rest = if digits.len() > 1 { format!(".{}", &digits[1..]) } else { String::new() };
    Some(format!("{sign}{}{rest}*10^{}", &digits[..1], n.len() - 1))
}
/// A text that nobody takes for something else needs no quotes in a list.
pub fn plain(e: &Expr) -> Option<&str> {
    e.as_str().filter(|t| t.starts_with(char::is_alphabetic) && t.chars().all(|c| c.is_alphanumeric() || " '-.".contains(c)))
}
/// Six digits.
fn short(x: f64) -> String {
    // The energy of a photon in joules is not 0
    if x != 0.0 && x.abs() < 1e-6 {
        let t = format!("{x:.5e}");
        let (m, p) = t.split_once('e').unwrap_or((&t, "0"));
        return format!("{} × 10^{p}", if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.') } else { m });
    }
    let places = 5 - (x.abs().log10().floor() as i32).clamp(-9, 5);
    let s = format!("{x:.*}", places as usize);
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').into() } else { s }
}
/// 54289/10000 as 5.4289
fn decimal(r: &quod_num::Rat) -> Option<String> {
    let (n, mut d, mut k) = (r.num().to_i64()?, r.den().to_i64().filter(|d| *d > 1)?, 0u32);
    let mut f = 1i64;
    while d % 10 == 0 { d /= 10; k += 1; }
    while d % 2 == 0 && k < 15 { d /= 2; f = f.checked_mul(5)?; k += 1; }
    while d % 5 == 0 && k < 15 { d /= 5; f = f.checked_mul(2)?; k += 1; }
    let m = n.checked_mul(f).filter(|_| d == 1)?;
    let p = 10i64.checked_pow(k)?;
    Some(format!("{}{}.{:0w$}", if m < 0 { "-" } else { "" }, (m / p).abs(), (m % p).abs(), w = k as usize))
}
