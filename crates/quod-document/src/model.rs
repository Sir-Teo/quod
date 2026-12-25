//! What a notebook is: an ordered list of cells, some with saved outputs.
use crate::json::Json;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    /// Every result always matches the code above and below it, in any order.
    #[default]
    Reactive,
    /// Cells run when asked, in the order asked, as in Mathematica.
    Sequential,
}
impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Reactive => "reactive",
            Mode::Sequential => "sequential",
        }
    }
    pub fn from_name(s: &str) -> Option<Mode> {
        [Mode::Reactive, Mode::Sequential].into_iter().find(|m| m.name() == s)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    /// Level 1 (title) to 6.
    Heading(u8),
    /// Wolfram-style code.
    Code,
    /// A question in plain words or school notation.
    Ask,
    /// A named input the reader can move: `a = 3 from 0 to 10 step 0.5`.
    Slider,
    /// A kind this version does not know. It is kept untouched.
    Other(String),
}
impl Kind {
    pub fn name(&self) -> &str {
        match self {
            Kind::Text => "text",
            Kind::Heading(_) => "heading",
            Kind::Code => "code",
            Kind::Ask => "ask",
            Kind::Slider => "slider",
            Kind::Other(s) => s,
        }
    }
    pub fn from_name(s: &str, level: u8) -> Kind {
        match s {
            "text" => Kind::Text,
            "heading" => Kind::Heading(level.clamp(1, 6)),
            "code" => Kind::Code,
            "ask" => Kind::Ask,
            "slider" => Kind::Slider,
            _ => Kind::Other(word(s)),
        }
    }
    /// Does running this cell mean anything?
    pub fn runs(&self) -> bool {
        matches!(self, Kind::Code | Kind::Ask | Kind::Slider)
    }
}

/// Samples of curves over a range; None where a function has no real value.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Graph {
    pub x: String,
    pub from: f64,
    pub to: f64,
    pub curves: Vec<(String, Vec<Option<f64>>)>,
}

/// One result, in the form that is saved. Mathematics is kept as input text, so a saved
/// file is readable and can be typeset again without storing any markup.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Output {
    pub result: Option<String>,
    /// A result best read as words.
    pub words: Option<String>,
    pub decimal: Option<String>,
    pub error: Option<String>,
    /// The engine's own claim: proved, checked, unverified, ... Empty when nothing was claimed.
    pub grade: String,
    pub reason: String,
    pub conditions: Vec<String>,
    pub notes: Vec<String>,
    pub printed: Vec<String>,
    /// Where values that nobody computed come from.
    pub sources: Vec<String>,
    pub graph: Option<Graph>,
    /// What stands below the answer, as plain text: the title in the first line, then the working or the table. A picture is
    /// the sentence that describes it, and is drawn again when the cell runs.
    pub cards: Vec<String>,
    /// The engine's own record of the answer. Only the engine can read it, and it says whether a function used for the
    /// answer has changed since. Files from before there were records have none.
    pub record: Option<String>,
}
impl Output {
    pub fn error(m: impl Into<String>) -> Output {
        Output { error: Some(m.into()), ..Output::default() }
    }
    pub fn value(t: impl Into<String>) -> Output {
        Output { result: Some(t.into()), ..Output::default() }
    }
    pub fn is_empty(&self) -> bool {
        *self == Output::default()
    }
    /// What is written under a result: the notes, and where its data comes from.
    pub fn remarks(&self) -> Vec<String> {
        self.notes.iter().cloned().chain(self.sources.iter().map(|s| format!("Source: {s}"))).collect()
    }
    /// Read the engine's JSON answer. Fields added by later engines are ignored here;
    /// the browser still gets the full answer.
    pub fn from_json(j: &Json) -> Output {
        let line = |t: &str| tidy(t.trim_end());
        let some = |t: &str| (!t.is_empty()).then(|| line(t));
        if !j.get("ok").is_true() {
            return Output::error(some(j.text("error")).unwrap_or("The engine gave no answer".into()));
        }
        let texts = |k: &str| -> Vec<String> { j.get(k).arr().iter().filter_map(|x| x.str().or(x.get("text").str())).map(line).collect() };
        let p = j.get("plot");
        let graph = (!p.is_null()).then(|| Graph {
            x: p.text("x").into(),
            from: p.get("from").num().unwrap_or(0.0),
            to: p.get("to").num().unwrap_or(1.0),
            curves: p.get("curves").arr().iter().map(|c| (line(c.text("label")), thin(c.get("y").arr()))).collect(),
        });
        let grade = match j.text("grade") {
            "none" => "",
            g => g,
        };
        Output {
            result: some(j.get("result").text("text")),
            words: some(j.text("words")),
            decimal: some(j.get("decimal").text("text")),
            error: None,
            grade: grade.into(),
            reason: line(j.text("reason")),
            conditions: texts("conditions"),
            notes: texts("notes"),
            printed: texts("printed"),
            sources: texts("sources"),
            graph: graph.filter(|g| !g.curves.is_empty()),
            cards: j.get("cards").arr().iter().map(|c| tidy(&short(&format!("{}\n{}", c.text("title"), c.text("text").trim_end())))).collect(),
            record: some(j.text("record")),
        }
    }
    /// The same shape as the engine's answer, for results read back from a file.
    pub fn to_json(&self) -> Json {
        if let Some(e) = &self.error {
            return Json::obj(vec![("ok", Json::Bool(false)), ("error", Json::s(e))]);
        }
        let math = |t: &String| crate::typeset::expr(t);
        let opt = |t: &Option<String>| t.as_ref().map_or(Json::Null, math);
        let graph = self.graph.as_ref().map_or(Json::Null, |g| {
            let cs = g.curves.iter().map(|(l, y)| {
                let y = y.iter().map(|v| v.map_or(Json::Null, |v| Json::Num(v.to_string()))).collect();
                Json::obj(vec![("label", Json::s(l)), ("mathml", math(l).get("mathml").clone()), ("y", Json::Arr(y))])
            });
            Json::obj(vec![("x", Json::s(&g.x)), ("from", Json::Num(g.from.to_string())), ("to", Json::Num(g.to.to_string())), ("curves", Json::Arr(cs.collect()))])
        });
        Json::obj(vec![
            ("ok", Json::Bool(true)),
            ("title", Json::s("")),
            ("result", opt(&self.result)),
            ("words", self.words.as_ref().map_or(Json::Null, Json::s)),
            ("grade", Json::s(if self.grade.is_empty() { "none" } else { &self.grade })),
            ("reason", Json::s(&self.reason)),
            ("decimal", opt(&self.decimal)),
            ("conditions", Json::Arr(self.conditions.iter().map(math).collect())),
            ("notes", Json::list(&self.notes)),
            ("steps", Json::Arr(vec![])),
            ("related", Json::Arr(vec![])),
            ("printed", Json::list(&self.printed)),
            ("sources", Json::list(&self.sources)),
            ("record", self.record.as_ref().map_or(Json::Null, Json::s)),
            ("reading", Json::Null),
            ("plot", graph),
            ("cards", Json::Arr(self.cards.iter().map(|c| { let (t, b) = c.split_once('\n').unwrap_or((c, "")); Json::obj(vec![("title", Json::s(t)), ("text", Json::s(b))]) }).collect())),
        ])
    }
}
/// A long table is cut in the file, where nobody reads it to the end.
fn short(t: &str) -> String {
    match t.char_indices().nth(8000) {
        Some((k, _)) => format!("{}\n…", &t[..k]),
        None => t.into(),
    }
}
/// Keep at most about 200 samples of 4 digits: enough to redraw a small graph.
fn thin(y: &[Json]) -> Vec<Option<f64>> {
    let step = (y.len() / 200).max(1);
    y.iter().step_by(step).map(|v| v.num().filter(|v| v.is_finite()).and_then(|v| format!("{v:.3e}").parse().ok())).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    /// Never changes while the cell lives, whatever happens around it.
    pub id: String,
    pub kind: Kind,
    pub source: String,
    /// Anything else to remember, such as `closed=yes`. Unknown names are kept.
    pub attrs: Vec<(String, String)>,
    pub outputs: Vec<Output>,
    /// The number in In[n] and Out[n].
    pub label: Option<u32>,
    /// A fingerprint of everything the outputs were computed from.
    pub stamp: Option<String>,
}
impl Cell {
    pub fn new(id: impl Into<String>, kind: Kind, source: impl Into<String>) -> Cell {
        Cell { id: word(&id.into()), kind, source: tidy(&source.into()), attrs: vec![], outputs: vec![], label: None, stamp: None }
    }
    pub fn attr(&self, k: &str) -> Option<&str> {
        self.attrs.iter().find(|a| a.0 == k).map(|a| a.1.as_str())
    }
    /// Set an attribute, or remove it with None.
    pub fn set_attr(&mut self, k: &str, v: Option<&str>) {
        let k = word(k);
        match (self.attrs.iter().position(|a| a.0 == k), v) {
            (Some(p), Some(v)) => self.attrs[p].1 = tidy(v),
            (Some(p), None) => {
                self.attrs.remove(p);
            }
            (None, Some(v)) => self.attrs.push((k, tidy(v))),
            _ => {}
        }
    }
    pub fn forget(&mut self) {
        self.outputs.clear();
        self.stamp = None;
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Notebook {
    pub title: String,
    pub mode: Mode,
    /// Further header lines, in order. Unknown names are kept.
    pub meta: Vec<(String, String)>,
    pub cells: Vec<Cell>,
}
impl Notebook {
    pub fn new(title: &str) -> Notebook {
        Notebook { title: title.into(), ..Notebook::default() }
    }
    /// Add a cell with a fresh id at the end.
    pub fn push(&mut self, kind: Kind, source: impl Into<String>) -> &mut Cell {
        let id = self.fresh_id(&kind);
        self.cells.push(Cell::new(id, kind, source));
        self.cells.last_mut().unwrap()
    }
    pub fn find(&self, id: &str) -> Option<usize> {
        self.cells.iter().position(|c| c.id == id)
    }
    /// An unused id: the kind's first letter and one more than the largest number in use.
    pub fn fresh_id(&self, kind: &Kind) -> String {
        let p = kind.name().chars().next().filter(|c| c.is_ascii_alphabetic()).unwrap_or('x').to_ascii_lowercase();
        let top = self.cells.iter().filter_map(|c| c.id.strip_prefix(p)?.parse::<u32>().ok()).max().unwrap_or(0);
        (top.saturating_add(1)..).map(|n| format!("{p}{n}")).find(|i| self.find(i).is_none()).unwrap_or_default()
    }
    /// The title, or the first heading, or "Untitled".
    pub fn name(&self) -> String {
        if !self.title.is_empty() {
            return self.title.clone();
        }
        let h = self.cells.iter().find(|c| matches!(c.kind, Kind::Heading(_)) && !c.source.is_empty());
        h.map_or("Untitled".into(), |c| c.source.lines().next().unwrap_or("").trim().to_string())
    }
    /// Is it shown as a page without code? `code: hidden` stands in the head of the file.
    pub fn bare(&self) -> bool {
        self.meta.iter().any(|m| m.0 == "code" && m.1 == "hidden")
    }
    pub fn without_outputs(&self) -> Notebook {
        let mut n = self.clone();
        n.cells.iter_mut().for_each(Cell::forget);
        n
    }
}

/// Line ends are always \n; other control characters are dropped.
pub fn tidy(s: &str) -> String {
    if !s.contains(|c: char| c.is_control() && c != '\n' && c != '\t') {
        return s.into();
    }
    s.replace("\r\n", "\n").replace('\r', "\n").chars().filter(|c| !c.is_control() || *c == '\n' || *c == '\t').collect()
}
/// Force a string into the characters allowed for ids and names.
pub fn word(s: &str) -> String {
    let t: String = s.trim().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).collect();
    if t.is_empty() || t.starts_with('-') { format!("x{t}") } else { t }
}
/// FNV-1a, 64 bits. A fingerprint, not a security feature.
pub fn hash(parts: &[&str]) -> String {
    let mut h = 0xcbf29ce484222325u64;
    for p in parts {
        for b in p.bytes().chain([0xff]) {
            h = (h ^ b as u64).wrapping_mul(0x100000001b3);
        }
    }
    format!("{h:016x}")
}
