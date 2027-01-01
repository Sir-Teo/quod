//! Running a notebook.
//!
//! In the reactive mode a cell's result is a function of the notebook, never of the order in
//! which buttons were pressed. Every cell carries a stamp: a fingerprint of its text and of
//! the stamps of the cells it needs. A result is up to date exactly when it was computed
//! under the current stamp, so an edit re-runs what it affects and nothing else, undoing an
//! edit brings the old results back at once, and a saved file knows which of its results
//! still hold. Two cells that set the same name, or that need each other, have no such
//! meaning; they are refused with an explanation.
//!
//! In the sequential mode cells run when asked, as in Mathematica, and results that have
//! been overtaken by later changes are marked.
//!
//! The session never calls the engine itself. It hands out one request at a time
//! (`next_action`) and takes the answer back (`reply`), which suits an engine in another thread;
//! `run_with` is the same loop for an engine at hand.
use crate::analyse::{analyse, asks, side_of, Analysis, Names, Reader};
use crate::code::{self, as_ref, Control, Ref, Statement};
use crate::guard::{self, Variable};
use crate::json::Json;
use crate::model::*;
use quod_expr::Expr;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::rc::Rc;

/// An engine that remembers definitions between requests.
pub trait Evaluator {
    fn ask(&mut self, text: &str) -> Reply;
    /// Forget every definition.
    fn reset(&mut self);
}
#[derive(Clone, Debug, Default)]
pub struct Reply {
    pub output: Output,
    /// The engine's full answer, kept for display and never saved.
    pub raw: Option<Json>,
}
impl From<Output> for Reply {
    fn from(output: Output) -> Reply {
        Reply { output, raw: None }
    }
}
impl Reply {
    pub fn from_json(j: Json) -> Reply {
        Reply { output: Output::from_json(&j), raw: Some(j) }
    }
    /// A definition claims nothing, so it carries no grade.
    fn no_claim(&mut self) {
        self.output.grade.clear();
        self.output.reason.clear();
        self.patch("grade", Json::s("none"));
        self.patch("reason", Json::s(""));
    }
    fn patch(&mut self, k: &str, x: Json) {
        if let Some(Json::Obj(v)) = &mut self.raw {
            v.iter_mut().filter(|f| f.0 == k).for_each(|f| f.1 = x.clone());
        }
    }
}
/// What the host should do next.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Send this text to the engine and pass the answer to `reply`.
    Ask { cell: String, text: String },
    /// Reset the engine, then call `reply` with an empty reply.
    Reset,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Not a cell that runs, or an empty one.
    Idle,
    /// Has never run.
    New,
    Queued,
    Running,
    /// The result matches the notebook.
    Fresh,
    /// Something the result depends on has changed since.
    Stale,
    /// Read from a file; not run in this session (sequential mode only).
    Saved,
    /// Could not run: a mistake in the cell, or a cell it needs has one.
    Failed,
}
impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::Idle => "idle",
            Status::New => "new",
            Status::Queued => "queued",
            Status::Running => "running",
            Status::Fresh => "fresh",
            Status::Stale => "stale",
            Status::Saved => "saved",
            Status::Failed => "failed",
        }
    }
}

/// How the cells of a reactive notebook hang together. Cells are given by position.
#[derive(Clone, Debug, Default)]
pub struct Graph {
    /// The cells each cell needs, in document order.
    pub deps: Vec<Vec<usize>>,
    /// An order in which every cell comes after what it needs; ties in document order.
    pub order: Vec<usize>,
    /// Why a cell cannot run, if it cannot.
    pub problems: Vec<Option<String>>,
    stamps: Vec<Option<String>>,
    /// Cells whose results may differ from run to run.
    volatile: Vec<bool>,
}
impl Graph {
    /// Everything that needs cell k, directly or through others.
    pub fn affected(&self, k: usize) -> Vec<usize> {
        let mut hit = vec![false; self.deps.len()];
        hit[k] = true;
        for &j in &self.order {
            hit[j] |= self.deps[j].iter().any(|d| hit[*d]);
        }
        (0..hit.len()).filter(|j| hit[*j] && *j != k).collect()
    }
}

/// One change to a notebook. Applying it gives the change that takes it back.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    Insert { at: usize, cell: Cell },
    Remove { id: String },
    Move { id: String, to: usize },
    Source { id: String, text: String },
    Kind { id: String, kind: Kind },
    Attr { id: String, name: String, value: Option<String> },
    Title(String),
    Mode(Mode),
    /// A line in the head of the file, or none with this name.
    Meta { name: String, value: Option<String> },
    Many(Vec<Edit>),
}
impl Edit {
    pub fn apply(self, n: &mut Notebook) -> Result<Edit, String> {
        let find = |n: &Notebook, id: &str| n.find(id).ok_or_else(|| format!("There is no cell {id}"));
        Ok(match self {
            Edit::Insert { at, cell } => {
                if n.find(&cell.id).is_some() {
                    return Err(format!("There is already a cell {}", cell.id));
                }
                let id = cell.id.clone();
                n.cells.insert(at.min(n.cells.len()), cell);
                Edit::Remove { id }
            }
            Edit::Remove { id } => {
                let at = find(n, &id)?;
                Edit::Insert { at, cell: n.cells.remove(at) }
            }
            Edit::Move { id, to } => {
                let at = find(n, &id)?;
                let c = n.cells.remove(at);
                n.cells.insert(to.min(n.cells.len()), c);
                Edit::Move { id, to: at }
            }
            Edit::Source { id, text } => {
                let at = find(n, &id)?;
                let old = std::mem::replace(&mut n.cells[at].source, tidy(&text));
                Edit::Source { id, text: old }
            }
            Edit::Kind { id, kind } => {
                let at = find(n, &id)?;
                let old = std::mem::replace(&mut n.cells[at].kind, kind);
                Edit::Kind { id, kind: old }
            }
            Edit::Attr { id, name, value } => {
                let at = find(n, &id)?;
                let old = n.cells[at].attr(&name).map(String::from);
                n.cells[at].set_attr(&name, value.as_deref());
                Edit::Attr { id, name, value: old }
            }
            Edit::Title(t) => Edit::Title(std::mem::replace(&mut n.title, tidy(&t))),
            Edit::Meta { name, value } => {
                let at = n.meta.iter().position(|m| m.0 == name);
                let old = at.map(|k| n.meta.remove(k).1);
                n.meta.extend(value.map(|v| (name.clone(), tidy(&v))));
                Edit::Meta { name, value: old }
            }
            Edit::Mode(m) => Edit::Mode(std::mem::replace(&mut n.mode, m)),
            Edit::Many(v) => {
                let mut back = vec![];
                for e in v {
                    match e.apply(n) {
                        Ok(b) => back.push(b),
                        Err(m) => {
                            // All or nothing
                            back.into_iter().rev().for_each(|b| {
                                let _ = b.apply(n);
                            });
                            return Err(m);
                        }
                    }
                }
                back.reverse();
                Edit::Many(back)
            }
        })
    }
    /// Successive changes of the same thing are undone together.
    fn target(&self) -> Option<(&str, &str)> {
        match self {
            Edit::Source { id, .. } => Some((id, "")),
            Edit::Attr { id, name, .. } => Some((id, name)),
            _ => None,
        }
    }
}

/// How a result can be used by a later cell.
#[derive(Clone, Debug, PartialEq)]
enum Value {
    /// Exact, and short enough to be written into the request.
    Text(String),
    /// Kept in the engine under a name, because its text would lose digits.
    Stored(String),
    Nothing,
}
enum Pending {
    Quiet,
    /// The right side of `name = expr`, asked on its own so that it is checked on its own.
    Right(Statement),
    Assign(Statement, Reply),
    Plain(Statement),
    Words,
    Store(String, String),
    /// Has this variable a value that would get in the way?
    Probe(Variable),
    /// A statement that must run once only was sent as `TEMP = statement;`.
    Wrapped(Statement),
    /// ... and this asks for TEMP.
    Unwrap(Statement, Reply),
}
const TEMP: &str = "Quod$";
struct Run {
    id: String,
    silent: bool,
    queue: VecDeque<Statement>,
    words: Option<String>,
    /// Variables of the next statement that are still to be looked at, and the statement.
    probes: VecDeque<Variable>,
    probed: bool,
    /// Assignments to repeat after the next statement.
    restore: Vec<String>,
    outputs: Vec<Output>,
    raw: Vec<Option<Json>>,
    /// Results of the statements so far.
    values: Vec<Value>,
    /// A failed Store: nothing can refer to this result.
    pending: Option<Pending>,
    failed: bool,
    sets: bool,
    /// What the cell said and needed when it started; it may be edited while it runs.
    stamp: Option<String>,
    analysis: Rc<Analysis>,
    /// It was asked for once more in the meantime.
    again: bool,
}
#[derive(Clone)]
struct Kept {
    outputs: Vec<Output>,
    raw: Vec<Option<Json>>,
}

pub struct Session {
    nb: Notebook,
    words: Reader,
    info: HashMap<String, (String, Rc<Analysis>)>,
    graph: Option<Rc<Graph>>,
    raw: HashMap<String, Vec<Option<Json>>>,
    values: HashMap<String, Value>,
    cache: HashMap<String, Kept>,
    cache_order: VecDeque<String>,
    /// The stamp under which each cell's definitions were given to the engine.
    loaded: HashMap<String, String>,
    /// Names the engine holds, with the cells that put them there.
    owners: BTreeMap<&'static str, Vec<String>>,
    /// Function clauses the engine holds: (name, clause) and the pattern names it was given.
    clauses: BTreeMap<(&'static str, String), Vec<&'static str>>,
    /// Has the engine been told of names that lost their cell, for this graph?
    swept: bool,
    want: Vec<String>,
    force: HashSet<String>,
    quiet: VecDeque<Action>,
    run: Option<Run>,
    asked: Option<Action>,
    counter: u32,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
    /// Cells whose last run was cut short.
    stopped: HashSet<String>,
    // The sequential mode
    log: Vec<String>,
    history: Vec<(u32, Value)>,
    writers: HashMap<&'static str, Written>,
    later: HashMap<&'static str, Names>,
    /// What the names a cell read had for a meaning when it ran; "" is none.
    seen: HashMap<String, Vec<(&'static str, String)>>,
    clock: u64,
}
/// Who gave a name its meaning last, and a fingerprint of that meaning. Two fingerprints are the same only if the definitions are:
/// so a cell holds again when a name has lost a meaning that it got in the meantime, or has its old one back.
struct Written {
    cell: String,
    /// What the cell did, whatever the name meant before.
    did: String,
    means: String,
}
const CACHE: usize = 400;
const UNDO: usize = 500;

/// Read plain-English cells as school notation only, for use without the engine.
pub fn plain_reader(t: &str) -> Option<Expr> {
    quod_expr::parse(t).or_else(|_| quod_expr::parse_math(t)).ok()
}
/// Can this printed result be written into a request without changing its value? Decimals
/// are rounded when printed, so they never can.
fn portable(t: &str) -> bool {
    t.len() < 4000 && !t.contains('.') && quod_expr::parse(t).is_ok_and(|e| e.to_string() == t)
}

impl Session {
    pub fn new(nb: Notebook, words: Reader) -> Session {
        let counter = nb.cells.iter().filter_map(|c| c.label).max().unwrap_or(0);
        Session {
            nb, words, counter, info: HashMap::new(), graph: None, raw: HashMap::new(), values: HashMap::new(), cache: HashMap::new(), cache_order: VecDeque::new(),
            loaded: HashMap::new(), owners: BTreeMap::new(), clauses: BTreeMap::new(), swept: false, want: vec![], force: HashSet::new(), quiet: VecDeque::new(), run: None, asked: None, undo: vec![], redo: vec![],
            stopped: HashSet::new(), log: vec![], history: vec![], writers: HashMap::new(), later: HashMap::new(), seen: HashMap::new(), clock: 0,
        }
    }
    pub fn notebook(&self) -> &Notebook {
        &self.nb
    }
    /// The engine's full answers for a cell, one per output.
    pub fn answers(&self, id: &str) -> Option<&[Option<Json>]> {
        self.raw.get(id).map(|v| &v[..])
    }

    /// Cells that are waiting to run.
    pub fn waiting(&self) -> &[String] {
        &self.want
    }
    /// The notebook for readers who can't re-run it. A result that was only read from a
    /// file, or that later edits have overtaken, says so in place of its grade.
    pub fn report(&mut self) -> Notebook {
        let mut n = self.nb.clone();
        for (k, c) in n.cells.iter_mut().enumerate() {
            let old = self.status(k) == Status::Stale;
            let live = self.raw.contains_key(&c.id);
            for o in c.outputs.iter_mut().filter(|o| o.error.is_none()) {
                if old {
                    (o.grade, o.reason) = (String::new(), "This result is from before the last change, so it may no longer hold".into());
                } else if !live && !o.grade.is_empty() {
                    o.reason = format!("Read from the file, which calls it {}; not checked again", std::mem::take(&mut o.grade));
                }
            }
        }
        n
    }
    /// The report with every cell after what it needs, for programs that run from top to bottom.
    pub fn report_in_order(&mut self) -> Notebook {
        let mut n = self.report();
        let g = self.graph();
        let mut left: Vec<Option<Cell>> = std::mem::take(&mut n.cells).into_iter().map(Some).collect();
        let mut seen = vec![false; left.len()];
        for k in 0..left.len() {
            let mut st = vec![k];
            while let Some(&t) = st.last() {
                match g.deps[t].iter().find(|d| !seen[**d] && left[**d].is_some()) {
                    Some(&d) => {
                        seen[d] = true;
                        st.push(d);
                    }
                    None => {
                        n.cells.extend(left[t].take());
                        st.pop();
                    }
                }
            }
        }
        n
    }

    // ---------- editing ----------
    pub fn edit(&mut self, e: Edit) -> Result<(), String> {
        let joins = e.target().is_some() && self.redo.is_empty() && self.undo.last().and_then(|u| u.target()) == e.target();
        let back = e.apply(&mut self.nb)?;
        // The next new cell may get the name of one that is gone, and would run in its place without being asked to
        self.want.retain(|id| self.nb.find(id).is_some());
        self.force.retain(|id| self.nb.find(id).is_some());
        self.redo.clear();
        if !joins {
            self.undo.push(back);
            if self.undo.len() > UNDO {
                self.undo.remove(0);
            }
        }
        self.graph = None;
        Ok(())
    }
    /// End a run of small changes, so that the next one is undone separately.
    pub fn seal(&mut self) {
        if self.undo.last().is_some_and(|u| u.target().is_some()) {
            let u = self.undo.pop().unwrap();
            self.undo.push(Edit::Many(vec![u]));
        }
    }
    pub fn undo(&mut self) -> bool {
        Self::step(&mut self.nb, &mut self.undo, &mut self.redo, &mut self.graph)
    }
    pub fn redo(&mut self) -> bool {
        Self::step(&mut self.nb, &mut self.redo, &mut self.undo, &mut self.graph)
    }
    fn step(nb: &mut Notebook, from: &mut Vec<Edit>, to: &mut Vec<Edit>, g: &mut Option<Rc<Graph>>) -> bool {
        let Some(e) = from.pop() else { return false };
        *g = None;
        match e.apply(nb) {
            Ok(b) => {
                to.push(b);
                true
            }
            Err(_) => false,
        }
    }
    pub fn can_undo(&self) -> (bool, bool) {
        (!self.undo.is_empty(), !self.redo.is_empty())
    }

    // ---------- analysis ----------
    pub fn analysis(&mut self, k: usize) -> Rc<Analysis> {
        let c = &self.nb.cells[k];
        let mut key = vec![c.kind.name(), &c.source];
        key.extend(c.attrs.iter().filter(|a| a.0.starts_with("at-")).flat_map(|a| [a.0.as_str(), a.1.as_str()]));
        let h = hash(&key);
        if let Some((k, a)) = self.info.get(&c.id) {
            if *k == h {
                return a.clone();
            }
        }
        let a = Rc::new(analyse(c, self.words));
        self.info.insert(c.id.clone(), (h, a.clone()));
        a
    }
    /// How a message refers to a cell.
    pub fn who(&self, k: usize) -> String {
        let c = &self.nb.cells[k];
        match c.label {
            Some(n) => format!("In[{n}]"),
            None => {
                let l = c.source.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim();
                let s: String = l.chars().take(28).collect();
                format!("the cell “{s}{}”", if s.len() < l.len() { "…" } else { "" })
            }
        }
    }
    pub fn graph(&mut self) -> Rc<Graph> {
        if let Some(g) = &self.graph {
            return g.clone();
        }
        let g = Rc::new(self.build());
        self.swept = false;
        self.graph = Some(g.clone());
        g
    }
    fn build(&mut self) -> Graph {
        let n = self.nb.cells.len();
        let info: Vec<Rc<Analysis>> = (0..n).map(|k| self.analysis(k)).collect();
        let mut problems: Vec<Option<String>> = info.iter().map(|a| a.error.as_ref().map(|e| e.msg.clone())).collect();
        let seq = self.nb.mode == Mode::Sequential;
        // Who sets what: (cell, clause, a change made by calling this function)
        let mut setters: BTreeMap<&'static str, Vec<(usize, Option<&str>, Option<&'static str>)>> = BTreeMap::new();
        for (k, a) in info.iter().enumerate() {
            for d in &a.defs {
                setters.entry(d.name).or_default().push((k, d.clause.as_deref(), None));
                for c in d.changes.iter().filter(|c| **c != d.name) {
                    setters.entry(c).or_default().push((k, None, None));
                }
            }
        }
        if !seq {
            // Here a name means what its one cell says, in whatever order the cells run, and nothing is left for Clear to do
            for (k, a) in info.iter().enumerate() {
                for n in cleared(&a.statements) {
                    let Some(v) = setters.get_mut(n).filter(|v| v.iter().any(|x| x.0 != k)) else { continue };
                    v.retain(|x| x.0 != k);
                    if let Some(j) = v.iter().map(|x| x.0).find(|j| !cleared(&info[*j].statements).contains(n)) {
                        problems[k].get_or_insert(format!("{n} has the meaning that {} gives it, for every cell of this notebook. To clear {n}, take that cell out; to work in the order of running, switch the notebook to Mathematica order.", self.who(j)));
                    }
                }
            }
        }
        let mut about: BTreeMap<&str, Vec<&'static str>> = BTreeMap::new();
        for &n in setters.keys() {
            if let Some(f) = side_of(n) {
                about.entry(f).or_default().push(n);
            }
        }
        // Names a cell needs: what it reads now, and what the functions it uses read in turn.
        let mut deps: Vec<Vec<usize>> = vec![];
        let mut calls: Vec<(usize, &'static str, &'static str)> = vec![];
        for (k, a) in info.iter().enumerate() {
            let mut need: BTreeSet<&'static str> = a.reads.clone();
            for d in &a.defs {
                // A function that stores its own values must be renewed when what it reads changes.
                if !d.changes.is_empty() {
                    need.extend(d.later.iter().filter(|n| **n != d.name));
                }
                // Functions defined here and used here
                if a.statements.len() > 1 {
                    need.extend(&d.later);
                    need.extend(about.get(d.name).into_iter().flatten());
                }
            }
            let mut todo: Vec<&'static str> = need.iter().copied().collect();
            let mut on = BTreeSet::new();
            while let Some(s) = todo.pop() {
                // The options and messages of f belong to f
                todo.extend(about.get(s).into_iter().flatten().filter(|n| need.insert(n)));
                for &(j, _, _) in setters.get(s).into_iter().flatten().filter(|x| x.0 != k) {
                    on.insert(j);
                    for d in info[j].defs.iter().filter(|d| d.name == s) {
                        calls.extend(d.changes.iter().filter(|c| **c != s).map(|c| (k, s, *c)));
                        for r in &d.later {
                            if need.insert(r) {
                                todo.push(r);
                            }
                        }
                    }
                }
            }
            if !seq {
                for r in &a.refs {
                    match self.referent(k, *r, &info) {
                        Some(j) => {
                            on.insert(j);
                        }
                        None => {
                            problems[k].get_or_insert_with(|| match r {
                                Ref::Back(_) => "There is no earlier result for % to stand for".into(),
                                Ref::Label(n) => format!("There is no Out[{n}] in this notebook"),
                            });
                        }
                    }
                }
            }
            deps.push(on.into_iter().collect());
        }
        if seq {
            let runs = |k: &usize| self.nb.cells[*k].kind.runs();
            return Graph { deps, order: (0..n).filter(runs).collect(), problems, stamps: vec![None; n], volatile: vec![false; n] };
        }
        for (k, f, c) in calls {
            let v = setters.entry(c).or_default();
            if !v.iter().any(|x| x.0 == k) {
                v.push((k, None, Some(f)));
            }
        }
        const WAY_OUT: &str = "Rename one, put both in one cell, or switch the notebook to Mathematica order.";
        const NO_NAME: &str = "Put both in one cell, or switch the notebook to Mathematica order.";
        for (name, v) in &setters {
            let cells: BTreeSet<usize> = v.iter().map(|x| x.0).collect();
            if cells.len() < 2 {
                continue;
            }
            let mut clauses: Vec<&str> = v.iter().filter_map(|x| x.1).collect();
            clauses.sort();
            let distinct = clauses.windows(2).all(|w| w[0] != w[1]);
            if distinct && clauses.len() == v.len() {
                continue; // f[0] = 1 here and f[n_] := ... there
            }
            for &k in &cells {
                let other = cells.iter().find(|j| **j != k).unwrap();
                let via = |k: usize| v.iter().find(|x| x.0 == k).and_then(|x| x.2);
                let how = match (via(k), via(*other)) {
                    (Some(f), _) => format!("Using {f} here changes {name}, which is set in {}", self.who(*other)),
                    (_, Some(f)) => format!("{name} is set here and changed by using {f} in {}", self.who(*other)),
                    _ => format!("{name} is set here and also in {}", self.who(*other)),
                };
                problems[k].get_or_insert(format!("{how}, so results would depend on the order of running. {}", if name.starts_with('$') || side_of(name).is_some() { NO_NAME } else { WAY_OUT }));
            }
        }
        // Order the cells; what is left over lies on a cycle or behind one.
        let mut left: Vec<usize> = deps.iter().map(|d| d.len()).collect();
        let mut ready: BTreeSet<usize> = (0..n).filter(|k| left[*k] == 0).collect();
        let mut order = vec![];
        let mut users: Vec<Vec<usize>> = vec![vec![]; n];
        deps.iter().enumerate().for_each(|(j, d)| d.iter().for_each(|k| users[*k].push(j)));
        while let Some(k) = ready.pop_first() {
            order.push(k);
            for &j in &users[k] {
                left[j] -= 1;
                if left[j] == 0 {
                    ready.insert(j);
                }
            }
        }
        let rest: Vec<usize> = (0..n).filter(|k| left[*k] > 0).collect();
        for &k in &rest {
            // Follow unfinished needs until a cell repeats
            let mut path = vec![k];
            loop {
                let next = *deps[*path.last().unwrap()].iter().find(|d| left[**d] > 0).unwrap();
                if let Some(p) = path.iter().position(|q| *q == next) {
                    if p == 0 {
                        let names: Vec<String> = path[1..].iter().chain([&k]).map(|j| self.who(*j)).collect();
                        problems[k].get_or_insert(format!("These cells wait for each other: this one needs {}. Break the circle by moving a definition into the cell that uses it.", names.join(", which needs ")));
                    }
                    break;
                }
                path.push(next);
            }
        }
        order.extend(rest);
        let mut stamps: Vec<Option<String>> = vec![None; n];
        let mut volatile = vec![false; n];
        for &k in &order {
            let c = &self.nb.cells[k];
            volatile[k] = info[k].volatile || deps[k].iter().any(|d| volatile[*d]);
            if problems[k].is_some() || !c.kind.runs() {
                continue;
            }
            let Some(mut ds) = deps[k].iter().map(|d| stamps[*d].clone()).collect::<Option<Vec<String>>>() else { continue };
            ds.sort();
            let mut key = vec![c.kind.name(), &c.source];
            key.extend(c.attrs.iter().filter(|a| a.0.starts_with("at-")).flat_map(|a| [a.0.as_str(), a.1.as_str()]));
            key.extend(ds.iter().map(|s| s.as_str()));
            if volatile[k] {
                key.push(c.attr("roll").unwrap_or("0"));
            }
            stamps[k] = Some(hash(&key));
        }
        Graph { deps, order, problems, stamps, volatile }
    }
    /// The cell a reference points to, in document order.
    fn referent(&self, k: usize, r: Ref, info: &[Rc<Analysis>]) -> Option<usize> {
        match r {
            Ref::Label(n) => self.nb.cells.iter().position(|c| c.label == Some(n)).filter(|j| *j != k),
            Ref::Back(n) => (0..k).rev().filter(|j| self.gives(*j, &info[*j])).nth(n.checked_sub(1)?),
        }
    }
    /// Does this cell end in a result that % can stand for?
    fn gives(&self, k: usize, a: &Analysis) -> bool {
        match self.nb.cells[k].kind {
            _ if asks(&self.nb.cells[k]) => !self.nb.cells[k].source.trim().is_empty(),
            Kind::Code => a.error.is_some() || a.statements.last().is_some_and(|s| !matches!(s.expr.head_name(), Some("SetDelayed" | "Clear" | "ClearAll"))),
            _ => false,
        }
    }

    // ---------- status ----------
    fn is_failed(&self, k: usize) -> bool {
        self.nb.cells[k].outputs.iter().any(|o| o.error.is_some())
    }
    fn is_fresh(&self, g: &Graph, k: usize) -> bool {
        let c = &self.nb.cells[k];
        !self.stopped.contains(&c.id) && c.stamp.is_some() && c.stamp == g.stamps[k]
    }
    pub fn status(&mut self, k: usize) -> Status {
        let g = self.graph();
        let a = self.analysis(k);
        let c = &self.nb.cells[k];
        if !c.kind.runs() || c.source.trim().is_empty() {
            return Status::Idle;
        }
        if self.run.as_ref().is_some_and(|r| r.id == c.id && !r.silent) {
            return Status::Running;
        }
        if self.want.contains(&c.id) {
            return Status::Queued;
        }
        if a.error.is_some() || g.problems[k].is_some() || self.stopped.contains(&c.id) {
            return Status::Failed;
        }
        if c.stamp.is_none() {
            if c.outputs.is_empty() {
                return Status::New;
            }
            if self.nb.mode == Mode::Sequential && !self.is_failed(k) {
                return Status::Saved; // from another program
            }
            // Refused earlier: is the reason still there?
            let still = g.deps[k].iter().any(|d| g.problems[*d].is_some() || self.is_failed(*d));
            return if still { Status::Failed } else { Status::Stale };
        }
        let ok = if self.nb.mode == Mode::Reactive {
            self.is_fresh(&g, k)
        } else {
            if c.stamp.as_deref() != Some(&seq_stamp(c)) {
                return Status::Stale;
            }
            let Some(seen) = self.seen.get(&c.id) else { return Status::Saved };
            seen.iter().all(|(n, v)| self.writers.get(n).map_or(v.is_empty(), |w| w.means == *v || w.cell == c.id))
        };
        match (ok, self.is_failed(k)) {
            (false, _) => Status::Stale,
            (_, true) => Status::Failed,
            _ => Status::Fresh,
        }
    }
    /// What is wrong with a cell before it even runs, with a position in its text if known.
    pub fn problem(&mut self, k: usize) -> Option<(String, Option<usize>)> {
        let g = self.graph();
        let m = g.problems[k].clone()?;
        Some((m, self.analysis(k).error.as_ref().map(|e| e.pos)))
    }
    pub fn controls(&mut self, k: usize) -> Vec<Control> {
        self.analysis(k).controls.clone()
    }

    // ---------- running ----------
    /// Ask for cells to run. In the reactive mode, `follow` also runs what depends on them and
    /// whatever an earlier edit has put out of date.
    pub fn request(&mut self, ids: &[&str], follow: bool) {
        let g = self.graph();
        let mut ks: BTreeSet<usize> = ids.iter().filter_map(|i| self.nb.find(i)).collect();
        for k in ks.clone() {
            let id = &self.nb.cells[k].id;
            self.force.insert(id.clone());
            self.stopped.remove(id);
            if follow && self.nb.mode == Mode::Reactive {
                ks.extend(g.affected(k));
            }
        }
        if follow && self.nb.mode == Mode::Reactive {
            ks.extend((0..self.nb.cells.len()).filter(|k| {
                let c = &self.nb.cells[*k];
                !self.is_fresh(&g, *k) && !self.stopped.contains(&c.id) && (c.stamp.is_some() || !c.outputs.is_empty())
            }));
        }
        self.enqueue(&g, ks);
    }
    /// Run everything that is not up to date. In the sequential mode this starts from an
    /// empty engine and runs the whole notebook from top to bottom.
    pub fn request_all(&mut self) {
        let g = self.graph();
        if self.nb.mode == Mode::Sequential {
            self.restart();
            self.counter = 0;
            self.nb.cells.iter_mut().for_each(|c| c.label = None);
            self.quiet.push_back(Action::Reset);
        }
        self.stopped.clear();
        self.enqueue(&g, (0..self.nb.cells.len()).collect());
    }
    fn enqueue(&mut self, g: &Graph, ks: BTreeSet<usize>) {
        for &k in g.order.iter().filter(|k| ks.contains(k)) {
            let id = &self.nb.cells[k].id;
            if self.nb.cells[k].kind.runs() && !self.want.contains(id) {
                self.want.push(id.clone());
            }
            if let Some(r) = self.run.as_mut().filter(|r| r.id == *id) {
                r.again = true;
            }
        }
    }
    pub fn is_busy(&self) -> bool {
        self.run.is_some() || !self.want.is_empty() || !self.quiet.is_empty()
    }
    /// Forget what the engine knew: it was stopped, or has just been started. Pass a reason
    /// if this cut a running cell short. Definitions are given again when they are needed.
    pub fn lost(&mut self, reason: Option<&str>) {
        self.asked = None;
        if let Some(r) = self.run.take() {
            if let Some(k) = self.nb.find(&r.id).filter(|_| reason.is_some()) {
                self.nb.cells[k].forget();
                self.nb.cells[k].outputs = vec![Output::error(reason.unwrap_or(""))];
                self.raw.remove(&r.id);
                self.stopped.insert(r.id);
            }
        }
        if reason.is_some() {
            self.want.clear();
            self.force.clear();
        }
        self.loaded.clear();
        self.owners.clear();
        self.quiet.clear();
        if self.nb.mode == Mode::Reactive {
            self.clauses.clear();
        }
        if self.nb.mode == Mode::Sequential {
            self.quiet.extend(self.log.iter().map(|t| Action::Ask { cell: String::new(), text: t.clone() }));
        }
    }
    /// Start over with an empty engine: every definition has to be made again.
    pub fn restart(&mut self) {
        self.lost(None);
        self.quiet.clear();
        self.want.clear();
        self.force.clear();
        self.log.clear();
        self.clauses.clear();
        self.history.clear();
        self.writers.clear();
        self.later.clear();
        self.seen.clear();
        self.values.clear();
    }
    /// The next thing to ask of the engine; None when all requested work is done. Calling it
    /// again before `reply` gives the same request.
    pub fn next_action(&mut self) -> Option<Action> {
        if let Some(a) = &self.asked {
            return Some(a.clone());
        }
        loop {
            if self.run.is_none() || matches!(&self.run, Some(r) if r.pending.is_none()) {
                if let Some(a) = self.quiet.pop_front() {
                    if let Some(r) = &mut self.run {
                        r.pending = Some(Pending::Quiet);
                    }
                    self.asked = Some(a);
                    return self.asked.clone();
                }
            }
            if self.run.is_some() {
                if let Some(text) = self.advance() {
                    self.asked = Some(Action::Ask { cell: self.run.as_ref().unwrap().id.clone(), text });
                    return self.asked.clone();
                }
                self.finish();
                continue;
            }
            if !self.choose() && self.quiet.is_empty() {
                return None;
            }
        }
    }
    pub fn reply(&mut self, mut r: Reply) {
        let Some(asked) = self.asked.take() else { return };
        let Some(run) = &mut self.run else { return };
        let Some(p) = run.pending.take() else { return };
        // The engine says Done, or repeats what was printed, when there is no value
        let words = r.output.words.as_deref().unwrap_or("");
        if r.output.result.is_none() && (words == "Done" || words == r.output.printed.join("\n")) {
            r.output.words = None;
            r.patch("words", Json::Null);
        }
        if let (Action::Ask { text, .. }, Mode::Sequential, None) = (asked, self.nb.mode, &r.output.error) {
            if run.sets && !matches!(p, Pending::Quiet) || matches!(p, Pending::Store(..)) {
                self.log.push(text);
            }
        }
        match p {
            Pending::Quiet => {}
            Pending::Right(st) => {
                if r.output.error.is_some() || run.silent && r.output.result.is_none() {
                    run.take(&st, r);
                } else {
                    run.pending = Some(Pending::Assign(st, r));
                }
            }
            Pending::Assign(st, mut right) => {
                if right.output.result == Some(st.expr.args()[1].to_string()) {
                    right.no_claim(); // g = 981/100 states a value and computes nothing
                }
                if r.output.result.is_some() && r.output.result == right.output.result {
                    run.take(&st, right);
                } else {
                    // The answer to the right side was not its plain value; assign directly.
                    run.queue.push_front(Statement { expr: Expr::call("CompoundExpression", vec![st.expr]), show: st.show });
                }
            }
            Pending::Plain(st) => {
                if let Some([l, v]) = st.expr.args_of("Set") {
                    if l.as_sym().is_some() && (v.is_atom() || r.output.result.as_deref() == Some(&v.to_string())) {
                        r.no_claim();
                    }
                }
                run.take(&st, r);
            }
            Pending::Words => {
                let st = Statement { expr: Expr::sym("Null"), show: true };
                run.take(&st, r);
            }
            Pending::Probe(v) => {
                let own = run.analysis.sets().contains(v.name);
                match r.output.result.or(r.output.error) {
                    Some(t) if t != v.name => {
                        let run = self.run.as_mut().unwrap();
                        if v.local && self.nb.mode == Mode::Reactive && !own {
                            self.clear(vec![v.name]);
                        } else if v.local && plain_number(&self.info, v.name) {
                            run.restore.push(format!("Set[{},{}]", v.name, t));
                            self.quiet.push_back(Action::Ask { cell: String::new(), text: format!("Clear[{}]", v.name) });
                        } else {
                            let t: String = if t.chars().count() > 40 { "a longer value".into() } else { t };
                            let what = if v.of.starts_with("Replace") { format!("there is no {} left to replace", v.name) } else { format!("it can't also be the variable of {}", v.of) };
                            let way = if self.nb.mode == Mode::Sequential { format!(", or run Clear[{}] first", v.name) } else { String::new() };
                            run.fail(format!("{} stands for {t} here, so {what}. Use another letter for one of them{way}", v.name));
                        }
                    }
                    _ => {}
                }
            }
            Pending::Wrapped(st) => {
                if r.output.error.is_some() {
                    run.take(&st, r);
                } else {
                    run.pending = Some(Pending::Unwrap(st, r));
                }
            }
            Pending::Unwrap(st, first) => {
                r.output.printed = first.output.printed;
                r.patch("printed", Json::list(&r.output.printed.clone()));
                run.take(&st, r);
            }
            Pending::Store(name, text) => {
                let v = if r.output.error.is_none() && r.output.result.as_deref() == Some(&text) { Value::Stored(name) } else { Value::Nothing };
                if let Some(l) = run.values.last_mut() {
                    *l = v;
                }
            }
        }
    }
    /// The next request of the running cell.
    fn advance(&mut self) -> Option<String> {
        let seq = self.nb.mode == Mode::Sequential;
        let mut run = self.run.take()?;
        let text = 'a: loop {
            // Values that a plot had to put aside come back as soon as it is done
            let back = |run: &mut Run| {
                let t = run.restore.pop();
                run.pending = t.as_ref().map(|_| Pending::Quiet);
                t
            };
            if run.failed {
                if let Some(t) = back(&mut run) {
                    break Some(t);
                }
                break 'a None;
            }
            // The last result cannot be written out exactly, so the engine keeps it.
            if matches!(run.values.last(), Some(Value::Text(t)) if !portable(t)) {
                let Some(Value::Text(t)) = run.values.last().cloned() else { break 'a None };
                let name = if seq { format!("Out${}x{}", self.counter + 1, run.values.len()) } else { format!("Out${}x{}", hash(&[&run.id]), run.values.len()) };
                let s = format!("Set[{name},Out[]]");
                run.pending = Some(Pending::Store(name, t));
                break 'a Some(s);
            }
            if let Some(Pending::Assign(st, right)) = &run.pending {
                // Out[] is not always the answer: extras such as factors go there as well
                let v = right.output.result.as_deref().filter(|t| portable(t)).and_then(|t| quod_expr::parse(t).ok());
                break 'a Some(format!("Set[{},{}]", code::full(&st.expr.args()[0]), v.map_or("Out[]".into(), |v| code::full(&v))));
            }
            if let Some(Pending::Unwrap(..)) = &run.pending {
                break 'a Some(TEMP.into());
            }
            if !run.probed {
                if let Some(t) = back(&mut run) {
                    break Some(t);
                }
            }
            if let Some(v) = run.probes.pop_front() {
                let t = format!("Identity[{}]", v.name);
                run.pending = Some(Pending::Probe(v));
                break 'a Some(t);
            }
            if let Some(w) = run.words.take() {
                break 'a match self.fill_words(&run, &w) {
                    Ok(t) => {
                        let e = (self.words)(&t);
                        if !std::mem::replace(&mut run.probed, true) {
                            run.probes = e.as_ref().map_or(vec![], |e| self.variables(e)).into();
                            if !run.probes.is_empty() {
                                run.words = Some(w);
                                continue;
                            }
                        }
                        run.probed = false;
                        if let Some(e) = e.filter(|e| guard::repeats(e, &self.changers())) {
                            run.queue.push_back(Statement { expr: e, show: true });
                            continue;
                        }
                        run.pending = Some(Pending::Words);
                        Some(t)
                    }
                    Err(m) => {
                        run.fail(m);
                        None
                    }
                };
            }
            let Some(st) = run.queue.pop_front() else { break 'a None };
            match self.fill(&run, &st.expr) {
                Ok(e) => {
                    if !std::mem::replace(&mut run.probed, true) {
                        run.probes = self.variables(&e).into();
                        if !run.probes.is_empty() {
                            run.queue.push_front(st);
                            continue;
                        }
                    }
                    run.probed = false;
                    let e = match self.settled_clause(&e) {
                        Ok(e) => e,
                        Err(m) => {
                            run.fail(m);
                            continue;
                        }
                    };
                    // A lone statement wrapped by `reply` must be sent as it is
                    if let Some([x]) = e.args_of("CompoundExpression") {
                        run.pending = Some(Pending::Plain(Statement { expr: x.clone(), show: st.show }));
                        break 'a Some(code::as_code(x));
                    }
                    if guard::repeats(&e, &self.changers()) {
                        let t = format!("CompoundExpression[Set[{TEMP},{}],Null]", code::full(&e));
                        run.pending = Some(Pending::Wrapped(st));
                        break 'a Some(t);
                    }
                    let e = if st.show && !run.silent && !seq { self.known(&run.id, &e) } else { e };
                    let right = match e.args_of("Set") {
                        Some([l, v]) if st.show && !run.silent && l.as_sym().is_some() && worth_checking(v) => Some(code::as_code(v)),
                        _ => None,
                    };
                    let whole = code::as_code(&e);
                    let st = Statement { expr: e, show: st.show };
                    break match right {
                        Some(t) => {
                            run.pending = Some(Pending::Right(st));
                            Some(t)
                        }
                        None => {
                            run.pending = Some(Pending::Plain(st));
                            Some(whole)
                        }
                    };
                }
                Err(m) => {
                    run.fail(m);
                    break None;
                }
            }
        };
        self.run = Some(run);
        text
    }
    /// Functions that set names when they are used.
    fn changers(&self) -> Names {
        self.info.values().flat_map(|i| &i.1.defs).filter(|d| !d.changes.is_empty()).map(|d| d.name).collect()
    }
    /// Variables in e, and in the definitions it uses, that some cell gives a value.
    fn variables(&self, e: &Expr) -> Vec<Variable> {
        if e.head_name() == Some("SetDelayed") {
            return vec![]; // matters when it is used
        }
        let set = |n: &str| self.writers.contains_key(n) || self.info.values().any(|i| i.1.defs.iter().any(|d| d.name == n || d.changes.contains(n)));
        let mut v = guard::variables(e);
        let mut todo: Vec<&'static str> = vec![];
        e.any(&mut |t| {
            todo.extend(t.as_sym().map(|s| s.name()));
            false
        });
        let mut seen = Names::new();
        while let Some(n) = todo.pop() {
            if seen.insert(n) {
                for d in self.info.values().flat_map(|i| &i.1.defs).filter(|d| d.name == n) {
                    todo.extend(&d.later);
                    v.extend(d.vars.iter().cloned());
                }
            }
        }
        v.retain(|v| set(v.name));
        v.sort_by_key(|v| (v.name, v.local, v.of));
        v.dedup();
        v
    }
    /// A definition written as the engine must see it to replace the one it stands for:
    /// `f[y_] := y^2` takes the place of `f[x_] := x`.
    fn settled_clause(&mut self, e: &Expr) -> Result<Expr, String> {
        if let Some(names) = e.args_of("Clear").or(e.args_of("ClearAll")) {
            self.clauses.retain(|c, _| !names.iter().any(|n| n.is_sym(c.0)));
        }
        let Some([l, _]) = e.args_of("SetDelayed").or(e.args_of("Set")) else { return Ok(e.clone()) };
        let (c, names) = guard::clause(l);
        let mut f = l.clone();
        while let quod_expr::Node::Fn(h, _) = f.clone().node() {
            f = h.clone();
        }
        let Some(f) = f.as_sym().map(|s| s.name()).filter(|_| !names.is_empty()) else { return Ok(e.clone()) };
        match self.clauses.get(&(f, c.clone())) {
            Some(old) if *old != names => guard::rename(e, &names, old).ok_or_else(|| format!("{f} was defined earlier with {} in place of {}, and here {} means something else. Use the same letters, or run Clear[{f}] first", old.join(", "), names.join(", "), old.join(", "))),
            _ => {
                self.clauses.insert((f, c), names);
                Ok(e.clone())
            }
        }
    }
    fn lookup(&self, run: &Run, r: Ref) -> Result<Value, String> {
        let v = match r {
            Ref::Back(n) if n <= run.values.len() => Some(run.values[run.values.len() - n].clone()),
            _ if self.nb.mode == Mode::Sequential => match r {
                Ref::Back(n) => (self.history.len() + run.values.len()).checked_sub(n).and_then(|k| self.history.get(k)).map(|h| h.1.clone()),
                Ref::Label(n) => self.history.iter().rev().find(|h| h.0 == n).map(|h| h.1.clone()),
            },
            _ => {
                let k = self.nb.find(&run.id).ok_or("This cell is gone")?;
                let info: Vec<Rc<Analysis>> = self.nb.cells.iter().map(|c| self.info.get(&c.id).map(|x| x.1.clone()).unwrap_or_default()).collect();
                let r = if let Ref::Back(n) = r { Ref::Back(n - run.values.len()) } else { r };
                self.referent(k, r, &info).map(|j| self.value(j))
            }
        };
        match v {
            Some(Value::Nothing) => Err("The result that % stands for is not a value that can be computed with".into()),
            Some(v) => Ok(v),
            None => Err(match r {
                Ref::Back(_) => "There is no earlier result for % to stand for".into(),
                Ref::Label(n) => format!("There is no Out[{n}] yet"),
            }),
        }
    }
    /// The value of a finished cell. A single result read from a file serves too.
    fn value(&self, k: usize) -> Value {
        let c = &self.nb.cells[k];
        if let Some(v) = self.values.get(&c.id) {
            return v.clone();
        }
        let single = asks(c) || self.info.get(&c.id).is_some_and(|i| i.1.statements.len() == 1 && i.1.statements[0].show);
        match &c.outputs[..] {
            [Output { result: Some(t), .. }] if single && portable(t) => Value::Text(t.clone()),
            _ => Value::Nothing,
        }
    }
    fn fill(&self, run: &Run, e: &Expr) -> Result<Expr, String> {
        if let Some(r) = as_ref(e) {
            return match self.lookup(run, r)? {
                Value::Text(t) => quod_expr::parse(&t).map_err(|e| e.msg),
                Value::Stored(n) => Ok(Expr::sym(&n)),
                Value::Nothing => Err("Nothing to refer to".into()),
            };
        }
        if e.is_atom() {
            return Ok(e.clone());
        }
        let quod_expr::Node::Fn(h, a) = e.node() else { return Ok(e.clone()) };
        Ok(Expr::apply(self.fill(run, h)?, a.iter().map(|x| self.fill(run, x)).collect::<Result<_, _>>()?))
    }
    /// Write exact values of other cells into a computation. The engine can check an answer
    /// about 9.81/2, but not one about names that programs may have changed.
    fn known(&self, id: &str, e: &Expr) -> Expr {
        // The right side of an assignment is what gets computed; the left stays a name
        if let Some([l, r]) = e.args_of("Set") {
            return if l.as_sym().is_some() && worth_checking(r) { Expr::call("Set", vec![l.clone(), self.known(id, r)]) } else { e.clone() };
        }
        let (Some(k), Some(g)) = (self.nb.find(id), &self.graph) else { return e.clone() };
        if !worth_checking(e) || e.any(&mut |t| t.head_name().is_some_and(|h| SCOPED.contains(&h) || h.starts_with("Hold"))) {
            return e.clone();
        }
        let mut o = e.clone();
        for &d in &g.deps[k] {
            for (n, v) in self.constants(d) {
                if v.leaves() < 60 && !named(e, &n) {
                    o = o.subst_raw(&n, &v);
                }
            }
        }
        o
    }
    /// Names that a cell sets to an exact value, once.
    fn constants(&self, k: usize) -> Vec<(Expr, Expr)> {
        let Some((_, a)) = self.info.get(&self.nb.cells[k].id) else { return vec![] };
        if let (Kind::Slider, [c]) = (&self.nb.cells[k].kind, &a.controls[..]) {
            return c.exact().ok().map(|v| (Expr::sym(&c.name), v)).into_iter().collect();
        }
        if a.defs.iter().any(|d| !d.changes.is_empty()) || !a.controls.is_empty() {
            return vec![];
        }
        let sets: Vec<(&Expr, &Expr)> = a.statements.iter().filter_map(|s| s.expr.args_of("Set")).filter(|s| s[0].as_sym().is_some()).map(|s| (&s[0], &s[1])).collect();
        let once = sets.iter().filter(|s| a.defs.iter().filter(|d| s.0.as_sym().is_some_and(|n| n.name() == d.name)).count() == 1);
        once.filter_map(|(l, r)| {
            let v = match self.value(k) {
                _ if r.as_rat().is_some() => (*r).clone(),
                Value::Text(t) if a.statements.len() == 1 => quod_expr::parse(&t).ok()?,
                _ => return None,
            };
            Some(((*l).clone(), v))
        })
        .collect()
    }
    fn fill_words(&self, run: &Run, src: &str) -> Result<String, String> {
        let m = code::mark(src, true);
        let (mut o, mut at) = (String::new(), 0);
        for (rng, r) in code::refs_in(&m) {
            o.push_str(&m[at..rng.start]);
            match self.lookup(run, r)? {
                Value::Text(t) => o.push_str(&format!("({t})")),
                Value::Stored(n) => o.push_str(&n),
                Value::Nothing => {}
            }
            at = rng.end;
        }
        Ok(o + &m[at..])
    }
    /// Can cell d's result be used right now?
    fn ready(&mut self, g: &Graph, d: usize) -> bool {
        if !self.is_fresh(g, d) {
            return false;
        }
        let holds = !self.analysis(d).defs.is_empty() || !matches!(self.value(d), Value::Text(_));
        let c = &self.nb.cells[d];
        // A result that only stands in the file is worked out again before anything uses it
        let holds = holds || !self.raw.contains_key(&c.id);
        !holds || self.loaded.get(&c.id) == c.stamp.as_ref()
    }
    /// Pick the next cell and start it. False: nothing is left to do.
    fn choose(&mut self) -> bool {
        if self.nb.mode == Mode::Sequential {
            while !self.want.is_empty() {
                let id = self.want.remove(0);
                self.force.remove(&id);
                if let Some(k) = self.nb.find(&id) {
                    let g = self.graph();
                    if let Some(m) = &g.problems[k] {
                        self.refuse(k, m.clone());
                        continue;
                    }
                    if self.begin(k, false) {
                        return true;
                    }
                }
            }
            return false;
        }
        if !self.want.is_empty() && !std::mem::replace(&mut self.swept, true) {
            self.sweep();
        }
        while let Some(id) = self.want.first().cloned() {
            let Some(t) = self.nb.find(&id) else {
                self.want.remove(0);
                continue;
            };
            let g = self.graph();
            let forced = self.force.contains(&id);
            if let Some(m) = &g.problems[t] {
                self.refuse(t, m.clone());
                self.settle(&id);
                continue;
            }
            if self.is_fresh(&g, t) && !forced {
                self.settle(&id);
                continue;
            }
            if self.recall(&g, t) {
                self.settle(&id);
                continue;
            }
            // Walk down to the first unmet need
            let mut at = t;
            let mut blocked = None;
            'down: loop {
                for &d in &g.deps[at] {
                    if g.problems[d].is_some() || self.is_fresh(&g, d) && self.is_failed(d) || self.stopped.contains(&self.nb.cells[d].id) {
                        blocked = Some(d);
                        break 'down;
                    }
                    if !self.ready(&g, d) {
                        at = d;
                        continue 'down;
                    }
                }
                break;
            }
            if let Some(d) = blocked {
                self.refuse(t, format!("Not run, because it needs {}, which has a problem", self.who(d)));
                self.settle(&id);
                continue;
            }
            let here = self.nb.cells[at].id.clone();
            let silent = self.is_fresh(&g, at) && !self.force.contains(&here) && self.raw.contains_key(&here);
            if !silent && self.recall(&g, at) {
                if at == t {
                    self.settle(&id);
                }
                continue;
            }
            if self.begin(at, silent) {
                return true;
            }
        }
        false
    }
    /// Bring back a result seen before under the same stamp: an edit was undone, or a slider
    /// moved back.
    fn recall(&mut self, g: &Graph, k: usize) -> bool {
        let c = &mut self.nb.cells[k];
        if self.force.contains(&c.id) {
            return false;
        }
        let Some(kept) = g.stamps[k].as_ref().and_then(|s| self.cache.get(s)).cloned() else { return false };
        (c.outputs, c.stamp) = (kept.outputs, g.stamps[k].clone());
        self.raw.insert(c.id.clone(), kept.raw);
        self.values.remove(&c.id);
        self.stopped.remove(&c.id);
        self.loaded.remove(&c.id);
        true
    }
    fn settle(&mut self, id: &str) {
        self.want.retain(|w| w != id);
        self.force.remove(id);
    }
    /// Clear names from the engine whose cell has gone or no longer sets them.
    fn sweep(&mut self) {
        let mut gone = vec![];
        for (n, ids) in self.owners.clone() {
            if ids.iter().any(|i| self.nb.find(i).is_none_or(|k| self.graph().problems[k].is_some() || !self.analysis(k).sets().contains(n))) {
                gone.push(n);
            }
        }
        self.clear(gone);
    }
    fn clear(&mut self, names: Vec<&'static str>) {
        if names.is_empty() {
            return;
        }
        self.clauses.retain(|c, _| !names.contains(&c.0));
        for n in &names {
            for id in self.owners.remove(n).unwrap_or_default() {
                self.loaded.remove(&id);
            }
        }
        let (sides, own): (Vec<&str>, Vec<&str>) = names.into_iter().partition(|n| side_of(n).is_some());
        let mut text: Vec<String> = sides.iter().map(|n| if n.contains("::") { format!("{n}=.") } else { format!("{n}={{}}") }).collect();
        if !own.is_empty() {
            text.push(format!("Clear[{}]", own.join(",")));
        }
        self.quiet.push_back(Action::Ask { cell: String::new(), text: text.join(";") });
    }
    fn refuse(&mut self, k: usize, m: String) {
        let c = &mut self.nb.cells[k];
        c.forget();
        c.outputs = vec![Output::error(m)];
        self.raw.remove(&c.id);
        self.values.remove(&c.id);
    }
    /// Start a cell. False: it had nothing to run.
    fn begin(&mut self, k: usize, mut silent: bool) -> bool {
        let a = self.analysis(k);
        if self.graph().volatile[k] {
            // Running it again gives new values, so what depends on it must follow.
            silent = false;
            let c = &mut self.nb.cells[k];
            let n = c.attr("roll").and_then(|r| r.parse::<u64>().ok()).unwrap_or(0).wrapping_add(1);
            c.set_attr("roll", Some(&n.to_string()));
            self.graph = None;
        }
        let id = self.nb.cells[k].id.clone();
        if self.nb.mode == Mode::Reactive {
            // Clauses are given in the order of the page: of two that match, the first counts.
            let later = |i: &String| self.nb.find(i).is_some_and(|j| j > k);
            let mine: Vec<&'static str> = self.owners.iter().filter(|o| o.1.contains(&id) || a.sets().contains(o.0) && o.1.iter().any(later)).map(|o| *o.0).collect();
            self.clear(mine);
            for n in a.sets() {
                self.owners.entry(n).or_default().push(id.clone());
            }
        }
        let c = &self.nb.cells[k];
        let mut queue: VecDeque<Statement> = a.statements.iter().cloned().collect();
        if c.kind == Kind::Slider {
            if let Some(Ok(v)) = a.controls.first().map(|s| s.exact()) {
                queue.push_back(Statement { expr: Expr::call("Set", vec![Expr::sym(&a.controls[0].name), v]), show: false });
            }
        }
        let words = (asks(c) && !c.source.trim().is_empty()).then(|| c.source.clone());
        if queue.is_empty() && words.is_none() {
            let g = self.graph();
            let c = &mut self.nb.cells[k];
            c.forget();
            c.stamp = g.stamps[k].clone();
            self.settle(&id);
            return false;
        }
        if self.nb.mode == Mode::Sequential {
            // Remember what this run is about to read
            let mut todo: Vec<&'static str> = a.reads.iter().copied().collect();
            let mut names: BTreeSet<&'static str> = a.reads.clone();
            while let Some(n) = todo.pop() {
                for r in self.later.get(n).into_iter().flatten() {
                    if names.insert(r) {
                        todo.push(r);
                    }
                }
            }
            let seen = names.into_iter().map(|n| (n, self.means(n))).collect();
            self.seen.insert(id.clone(), seen);
        }
        let stamp = if self.nb.mode == Mode::Sequential { Some(seq_stamp(&self.nb.cells[k])) } else { self.graph().stamps[k].clone() };
        let sets = !a.defs.is_empty() || a.volatile;
        self.run = Some(Run { id, silent, queue, words, probes: VecDeque::new(), probed: false, restore: vec![], outputs: vec![], raw: vec![], values: vec![], pending: None, failed: false, sets, stamp, analysis: a, again: false });
        true
    }
    fn finish(&mut self) {
        let Some(run) = self.run.take() else { return };
        let Some(k) = self.nb.find(&run.id) else { return };
        let g = self.graph();
        let a = run.analysis.clone();
        let seq = self.nb.mode == Mode::Sequential;
        let value = if run.failed { Value::Nothing } else { run.values.last().cloned().unwrap_or(Value::Nothing) };
        self.values.insert(run.id.clone(), value.clone());
        let stamp = run.stamp.clone();
        if seq {
            self.note(&run, stamp.as_deref().unwrap_or(""));
        }
        let c = &mut self.nb.cells[k];
        if !run.failed {
            if let Some(s) = &stamp {
                self.loaded.insert(run.id.clone(), s.clone());
            }
        }
        if run.silent && !run.failed {
            return;
        }
        if c.kind != Kind::Slider && (seq || c.label.is_none()) {
            self.counter += 1;
            c.label = Some(self.counter);
            // Out[n] may refer to it from now on
            if self.info.values().any(|i| i.1.refs.iter().any(|r| matches!(r, Ref::Label(_)))) {
                self.graph = None;
            }
        }
        if seq && self.gives(k, &a) {
            self.history.push((self.counter, value));
        }
        let c = &mut self.nb.cells[k];
        c.outputs = run.outputs;
        c.stamp = stamp;
        if let (Some(s), false, false) = (&c.stamp, seq, g.volatile[k]) {
            if self.cache.insert(s.clone(), Kept { outputs: c.outputs.clone(), raw: run.raw.clone() }).is_none() {
                self.cache_order.push_back(s.clone());
                if self.cache_order.len() > CACHE {
                    let old = self.cache_order.pop_front().unwrap();
                    self.cache.remove(&old);
                }
            }
        }
        self.raw.insert(run.id.clone(), run.raw);
        self.stopped.remove(&run.id);
        self.force.remove(&run.id);
        let outdated = run.again && self.graph().stamps[k] != self.nb.cells[k].stamp;
        if !seq && !outdated {
            self.settle(&run.id);
        }
    }
    /// What a name means now, in the order of running.
    fn means(&self, n: &str) -> String {
        self.writers.get(n).map_or(String::new(), |w| w.means.clone())
    }
    /// Remember what a run has done to the names, in the order of running. The same text with the same values, read by a cell that
    /// saw the same meanings, gives the same definitions again; what cannot be told apart that way counts as new.
    fn note(&mut self, run: &Run, stamp: &str) {
        let a = &run.analysis;
        self.clock += 1;
        let now = self.clock.to_string();
        let unsure = run.failed || a.volatile || a.statements.len() != run.values.len() || a.statements.iter().zip(&run.values).any(|(s, v)| !matches!(v, Value::Text(_)) && !matches!(s.expr.head_name(), Some("SetDelayed" | "Clear" | "ClearAll" | "Unset" | "Remove")));
        let mut key = vec![stamp];
        key.extend(unsure.then_some(now.as_str()));
        key.extend(self.seen.get(&run.id).into_iter().flatten().flat_map(|(n, m)| [*n, m.as_str()]));
        key.extend(run.values.iter().filter_map(|v| if let Value::Text(t) = v { Some(t.as_str()) } else { None }));
        let did = hash(&key);
        let gone = cleared(&a.statements);
        for d in &a.defs {
            for n in d.changes.iter().copied().chain([d.name]) {
                if gone.contains(n) && !run.failed {
                    self.writers.remove(n);
                    self.later.remove(n);
                    continue;
                }
                // The same once more, on top of itself
                if self.writers.get(n).is_some_and(|w| w.cell == run.id && w.did == did) {
                    continue;
                }
                // `f[0] = 1` adds to what f was; a cell may also clear it first and then say something
                let means = hash(&[&did, if d.clause.is_some() || n != d.name { &now } else { "" }]);
                self.writers.insert(n, Written { cell: run.id.clone(), did: did.clone(), means });
            }
            if !gone.contains(d.name) {
                self.later.insert(d.name, d.later.clone());
            }
        }
    }
    /// Run all requested work with an engine at hand. `go_on` is asked between requests;
    /// when it says no, the current cell is marked as stopped. Returns false in that case.
    pub fn run_with(&mut self, en: &mut impl Evaluator, mut go_on: impl FnMut() -> bool) -> bool {
        while let Some(a) = self.next_action() {
            if !go_on() {
                en.reset();
                self.lost(Some("Stopped."));
                return false;
            }
            match a {
                Action::Ask { text, .. } => {
                    let r = en.ask(&text);
                    self.reply(r);
                }
                Action::Reset => {
                    en.reset();
                    self.reply(Reply::default());
                }
            }
        }
        true
    }
}
/// The names that have no meaning any more when these statements are through.
fn cleared(v: &[Statement]) -> Names {
    let mut gone = Names::new();
    for s in v {
        if matches!(s.expr.head_name(), Some("Clear" | "ClearAll" | "Unset" | "Remove")) {
            gone.extend(s.expr.args().iter().filter_map(|x| x.as_sym()).map(|x| x.name()));
        } else if !gone.is_empty() {
            s.expr.any(&mut |t| {
                t.as_sym().map(|x| gone.remove(x.name()));
                false
            });
        }
    }
    gone
}
fn seq_stamp(c: &Cell) -> String {
    let mut key = vec![c.kind.name(), &c.source];
    key.extend(c.attrs.iter().filter(|a| a.0.starts_with("at-")).flat_map(|a| [a.0.as_str(), a.1.as_str()]));
    hash(&key)
}
/// Is this name only ever set to plain numbers, at the top of a cell?
fn plain_number(info: &HashMap<String, (String, Rc<Analysis>)>, name: &str) -> bool {
    info.values().all(|(_, a)| {
        let n = a.defs.iter().filter(|d| d.name == name || d.changes.contains(name)).count();
        let numbers = a.statements.iter().filter_map(|s| s.expr.args_of("Set")).filter(|s| s[0].is_sym(name) && s[1].as_rat().is_some()).count();
        n == numbers + a.controls.iter().filter(|c| c.name == name && a.statements.is_empty()).count()
    })
}
const SCOPED: &[&str] = &["Function", "Module", "Block", "With", "Pattern", "Rule", "RuleDelayed", "Plot", "Manipulate", "Clear", "Unevaluated", "Slot", "CompoundExpression", "Condition"];
/// Does the expression use this name as a name, as in {x, 0, 1} or D[f, x]?
fn named(e: &Expr, n: &Expr) -> bool {
    const PLAIN: &[&str] = &["Plus", "Times", "Power", "Equal", "Less", "Greater", "LessEqual", "GreaterEqual", "Max", "Min", "GCD", "LCM", "Mod", "Binomial", "N", "Log"];
    e.any(&mut |t| match t.head_name() {
        Some("List") => t.args().len() > 1 && t.args()[0] == *n,
        Some(h) if !PLAIN.contains(&h) => t.args().iter().skip(1).any(|a| a == n),
        None if !t.is_atom() => true,
        _ => false,
    })
}
/// Is the right side of an assignment a computation whose answer deserves its own check?
/// Equations and pictures are answered differently from what they evaluate to.
fn worth_checking(e: &Expr) -> bool {
    const NO: &[&str] = &["Equal", "Unequal", "Less", "Greater", "LessEqual", "GreaterEqual", "Plot", "Function", "FunctionDomain", "Rule", "RuleDelayed", "Set", "List"];
    const CHANGES: &[&str] = &["Set", "SetDelayed", "AddTo", "SubtractFrom", "TimesBy", "DivideBy", "ApplyTo", "Increment", "Decrement", "PreIncrement", "PreDecrement", "Clear", "AppendTo", "PrependTo", "Print", "Throw", "Return"];
    !e.is_atom() && !e.head_name().is_some_and(|h| NO.contains(&h)) && !e.any(&mut |t| t.head_name().is_some_and(|h| CHANGES.contains(&h) || h.starts_with("Random")))
}
impl Run {
    fn fail(&mut self, m: String) {
        self.failed = true;
        self.outputs.push(Output::error(m));
        self.raw.push(None);
    }
    /// File away the answer to one statement.
    fn take(&mut self, st: &Statement, r: Reply) {
        self.failed |= r.output.error.is_some();
        self.values.push(r.output.result.clone().map_or(Value::Nothing, Value::Text));
        if st.show || self.failed {
            if !r.output.is_empty() {
                self.outputs.push(r.output);
                self.raw.push(r.raw);
            }
        } else if !r.output.printed.is_empty() {
            self.outputs.push(Output { printed: r.output.printed, ..Output::default() });
            self.raw.push(None);
        }
    }
}
