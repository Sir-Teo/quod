//! The notebook behind a page: one function that takes a command and returns an answer,
//! both JSON. web/notebook.js talks to it through three C functions (feature "host"). The
//! page never decides anything about the document; it draws what this module says.
use crate::code::{self, Range};
use crate::json::Json;
use crate::model::*;
use crate::session::{Action, Edit, Reply, Session};
use crate::{builtins, export, format, import, pack, typeset};
use quod_expr::Expr;
use std::collections::HashMap;

pub struct Host {
    s: Session,
    /// What the page already has, by cell.
    sent: HashMap<String, String>,
}
impl Default for Host {
    fn default() -> Host {
        Host::new()
    }
}
#[cfg(feature = "engine")]
const READER: crate::analyse::Reader = crate::engine::reader;
#[cfg(not(feature = "engine"))]
const READER: crate::analyse::Reader = crate::session::plain_reader;

type R = Result<Json, String>;
fn strings(j: &Json) -> Vec<&str> {
    j.arr().iter().filter_map(|x| x.str()).collect()
}

impl Host {
    pub fn new() -> Host {
        Host { s: Session::new(Notebook::default(), READER), sent: HashMap::new() }
    }
    pub fn session(&mut self) -> &mut Session {
        &mut self.s
    }
    /// Run one command. Mistakes come back as {"error": "..."}.
    pub fn call(&mut self, req: &str) -> String {
        match Json::parse(req).and_then(|j| self.run(&j)) {
            Ok(j) => j.to_string(),
            Err(m) => Json::obj(vec![("error", Json::s(m))]).to_string(),
        }
    }
    fn run(&mut self, j: &Json) -> R {
        let ok = || Ok(Json::obj(vec![]));
        match j.text("do") {
            "open" => {
                let r = import::import(j.text("name"), j.text("text"))?;
                self.s = Session::new(r.notebook, READER);
                self.sent.clear();
                let mut st = self.state()?;
                if let Json::Obj(v) = &mut st {
                    v.push(("notes".into(), Json::list(r.notes)));
                    v.push(("source".into(), Json::s(format!("{:?}", r.source))));
                }
                Ok(st)
            }
            "state" => {
                if j.get("full").is_true() {
                    self.sent.clear();
                }
                self.state()
            }
            "edit" => {
                let mut made = vec![];
                let e = self.read_edit(j.get("edit"), &mut made)?;
                self.s.edit(e)?;
                let mut st = self.state()?;
                if let Json::Obj(v) = &mut st {
                    v.push(("made".into(), Json::list(made)));
                }
                Ok(st)
            }
            "seal" => {
                self.s.seal();
                ok()
            }
            "undo" => {
                self.s.undo();
                self.state()
            }
            "redo" => {
                self.s.redo();
                self.state()
            }
            "slide" => {
                let id = j.text("id").to_string();
                let k = self.s.notebook().find(&id).ok_or("There is no such cell")?;
                let c = self.s.controls(k).into_iter().find(|c| c.name == j.text("name")).ok_or("There is no such input")?;
                let text = c.source(j.text("value"));
                code::slider(&text)?;
                self.s.edit(if self.s.notebook().cells[k].kind == Kind::Slider {
                    Edit::Source { id, text }
                } else {
                    Edit::Attr { id, name: format!("at-{}", c.name), value: Some(j.text("value").into()) }
                })?;
                self.state()
            }
            "run" => {
                self.s.request(&strings(j.get("ids")), j.get("follow").is_true());
                self.state()
            }
            "runall" => {
                self.s.request_all();
                self.state()
            }
            "next" => Ok(match self.s.next_action() {
                Some(Action::Ask { cell, text }) => Json::obj(vec![("ask", Json::s(text)), ("cell", Json::s(cell))]),
                Some(Action::Reset) => Json::obj(vec![("reset", Json::Bool(true))]),
                None => Json::obj(vec![("done", Json::Bool(true))]),
            }),
            "reply" => {
                let r = if j.get("answer").is_null() { Reply::default() } else { Reply::from_json(j.get("answer").clone()) };
                self.s.reply(r);
                ok()
            }
            "lost" => {
                self.s.lost(j.get("reason").str());
                self.state()
            }
            "restart" => {
                self.s.restart();
                self.state()
            }
            "export" => self.export(j.text("format")),
            "pack" => {
                let p = j.get("parts");
                let p = pack::Parts { shell: p.text("shell"), style: p.text("style"), app: p.text("app"), core: p.text("core"), engine: p.text("engine") };
                Ok(Json::obj(vec![("text", Json::s(pack::single_file(self.s.notebook(), &p)?)), ("name", Json::s(self.file_name("html")))]))
            }
            "look" => Ok(look(j.text("kind"), j.text("text"))),
            "boxes" => {
                let v = code::statements(j.text("text")).map_err(|e| e.msg)?;
                match &v[..] {
                    [] => Ok(Json::obj(vec![("row", Json::Arr(vec![]))])),
                    [s] => Ok(Json::obj(vec![("row", Json::Arr(row(&s.expr, 0)))])),
                    _ => Err("Only a single line can be shown as a formula".into()),
                }
            }
            "complete" => Ok(Json::Arr(builtins::complete(j.text("prefix")).iter().take(8).map(|b| Json::list([b.0, b.1, b.2])).collect())),
            "builtins" => Ok(Json::Arr(builtins::BUILTINS.iter().map(|b| Json::list([b.0, b.1, b.2])).collect())),
            w => Err(format!("Unknown command “{w}”")),
        }
    }
    fn file_name(&self, ext: &str) -> String {
        let n: String = self.s.notebook().name().chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { ' ' }).collect();
        let n: Vec<&str> = n.split_whitespace().collect();
        let n: String = n.join(" ").chars().take(60).collect();
        format!("{}.{ext}", if n.is_empty() { "Untitled" } else { &n })
    }
    fn export(&mut self, f: &str) -> R {
        let shown = if matches!(f, "ipynb" | "wl") { self.s.report_in_order() } else { self.s.report() };
        let n = self.s.notebook();
        let (ext, mime, text) = match f {
            "quod" => ("quod", "text/plain", format::write(n, format::Outputs::Keep)),
            "source" => ("quod", "text/plain", format::write(n, format::Outputs::Omit)),
            "md" => ("md", "text/markdown", export::to_markdown(&shown)),
            "tex" => ("tex", "application/x-tex", export::to_latex(&shown)),
            "ipynb" => ("ipynb", "application/x-ipynb+json", export::to_ipynb(&shown)),
            "html" => ("html", "text/html", export::to_html(&shown)),
            "wl" => ("wl", "text/plain", export::to_wl(&shown)),
            _ => return Err(format!("Unknown format “{f}”")),
        };
        Ok(Json::obj(vec![("name", Json::s(self.file_name(ext))), ("mime", Json::s(mime)), ("text", Json::s(text))]))
    }
    fn read_edit(&self, e: &Json, made: &mut Vec<String>) -> Result<Edit, String> {
        let n = self.s.notebook();
        let id = e.text("id").to_string();
        let kind = || Kind::from_name(e.text("kind"), e.get("level").num().unwrap_or(1.0) as u8);
        let at = |k: &str| e.get(k).num().map_or(usize::MAX, |v| v.max(0.0) as usize);
        Ok(match e.text("op") {
            "insert" => {
                // Several inserts in one step each need their own id
                let mut t = Notebook { cells: n.cells.iter().map(|c| Cell::new(c.id.clone(), Kind::Text, "")).collect(), ..Notebook::default() };
                t.cells.extend(made.iter().map(|m| Cell::new(m.clone(), Kind::Text, "")));
                let id = t.fresh_id(&kind());
                made.push(id.clone());
                Edit::Insert { at: at("at"), cell: Cell::new(id, kind(), e.text("text")) }
            }
            "remove" => Edit::Many(strings(e.get("ids")).into_iter().map(|i| Edit::Remove { id: i.into() }).collect()),
            "move" => Edit::Move { id, to: at("to") },
            "source" => Edit::Source { id, text: e.text("text").into() },
            "kind" => Edit::Kind { id, kind: kind() },
            "attr" => Edit::Attr { id, name: e.text("name").into(), value: e.get("value").str().map(String::from) },
            "title" => Edit::Title(e.text("text").into()),
            "mode" => Edit::Mode(Mode::from_name(e.text("mode")).ok_or("Unknown mode")?),
            "many" => Edit::Many(e.get("list").arr().iter().map(|x| self.read_edit(x, made)).collect::<Result<_, _>>()?),
            w => return Err(format!("Unknown edit “{w}”")),
        })
    }
    /// The whole notebook as the page draws it; cells the page already has are left out.
    fn state(&mut self) -> R {
        let n = self.s.notebook().cells.len();
        let g = self.s.graph();
        let mut cells = vec![];
        for k in 0..n {
            let status = self.s.status(k);
            let problem = self.s.problem(k);
            let controls = self.s.controls(k);
            let sets: Vec<&str> = self.s.analysis(k).sets().into_iter().collect();
            let nb = self.s.notebook();
            let c = &nb.cells[k];
            let live = self.s.answers(&c.id);
            let answers = c.outputs.iter().enumerate().map(|(i, o)| {
                let mut a = live.and_then(|l| l.get(i)?.clone()).unwrap_or_else(|| o.to_json());
                if let Json::Obj(v) = &mut a {
                    // A saved answer says so
                    v.push(("live".into(), Json::Bool(live.is_some())));
                }
                a
            });
            let controls = controls.iter().map(|c| {
                let mut v = vec![("name", Json::s(&c.name)), ("value", Json::s(&c.value))];
                match &c.range {
                    Range::Between { from, to, step } => v.extend([("from", Json::s(from)), ("to", Json::s(to)), ("step", Json::s(step))]),
                    Range::Choice(l) => v.push(("choices", Json::list(l))),
                }
                Json::obj(v)
            });
            let mut v = vec![
                ("id", Json::s(&c.id)),
                ("kind", Json::s(c.kind.name())),
                ("level", if let Kind::Heading(l) = c.kind { Json::n(l as usize) } else { Json::Null }),
                ("source", Json::s(&c.source)),
                ("attrs", Json::Obj(c.attrs.iter().map(|(k, v)| (k.clone(), Json::s(v))).collect())),
                ("status", Json::s(status.name())),
                ("label", c.label.map_or(Json::Null, |n| Json::n(n as usize))),
                ("answers", Json::Arr(answers.collect())),
                ("controls", Json::Arr(controls.collect())),
                ("sets", Json::list(sets)),
                ("needs", Json::list(g.deps[k].iter().map(|d| nb.cells[*d].id.as_str()))),
            ];
            if let Some((m, p)) = problem {
                v.push(("problem", Json::obj(vec![("text", Json::s(m)), ("at", p.map_or(Json::Null, Json::n))])));
            }
            match &c.kind {
                Kind::Heading(_) => v.push(("html", Json::s(typeset::inline(&c.source)))),
                Kind::Text | Kind::Other(_) => v.push(("html", Json::s(typeset::prose(&c.source)))),
                _ => {}
            }
            let j = Json::obj(v);
            let t = j.to_string();
            let h = hash(&[&t]);
            if self.sent.get(&c.id) != Some(&h) {
                self.sent.insert(c.id.clone(), h);
                cells.push(j);
            }
        }
        let (undo, redo) = self.s.can_undo();
        let nb = self.s.notebook();
        // The page forgets cells that are gone, so one that comes back is sent again
        self.sent.retain(|id, _| nb.find(id).is_some());
        Ok(Json::obj(vec![
            ("title", Json::s(&nb.title)),
            ("name", Json::s(nb.name())),
            ("mode", Json::s(nb.mode.name())),
            ("meta", Json::Obj(nb.meta.iter().map(|(k, v)| (k.clone(), Json::s(v))).collect())),
            ("order", Json::list(nb.cells.iter().map(|c| &c.id))),
            ("cells", Json::Arr(cells)),
            ("busy", Json::Bool(self.s.is_busy())),
            ("undo", Json::Bool(undo)),
            ("redo", Json::Bool(redo)),
        ]))
    }
}
/// How the text being typed is read: typeset mathematics, or where it goes wrong.
fn look(kind: &str, text: &str) -> Json {
    let fail = |m: &str, p: Option<usize>| Json::obj(vec![("wrong", Json::s(m)), ("at", p.map_or(Json::Null, Json::n))]);
    match kind {
        "code" => match code::statements(text) {
            Ok(v) => {
                let ml = |e: &Expr| (e.leaves() < 400 && !e.is_atom()).then(|| quod_expr::to_mathml(e));
                let show = |s: &code::Statement| -> Json {
                    let e = &s.expr;
                    // Definitions read best with their own sign between two formulas
                    if let (Some(h @ ("Set" | "SetDelayed")), [l, r]) = (e.head_name(), e.args()) {
                        let side = |e: &Expr| quod_expr::to_mathml(&plain_names(e));
                        if e.leaves() < 400 {
                            return Json::list([side(l), if h == "Set" { "=".into() } else { "≔".into() }, side(r)]);
                        }
                    }
                    ml(e).map_or(Json::Null, |m| Json::list([m]))
                };
                Json::obj(vec![("reads", Json::Arr(v.iter().take(6).map(show).filter(|x| !x.is_null()).collect()))])
            }
            Err(e) => fail(&e.msg, Some(e.pos)),
        },
        "slider" => code::slider(text).map_or_else(|m| fail(&m, None), |_| Json::obj(vec![])),
        #[cfg(feature = "engine")]
        "ask" => Json::parse(&quod_engine::answer::preview(text)).unwrap_or(Json::Null),
        _ => Json::obj(vec![]),
    }
}
/// x_ and x_Integer as x, for display.
fn plain_names(e: &Expr) -> Expr {
    if let Some([n, _]) = e.args_of("Pattern") {
        return n.clone();
    }
    match e.node() {
        quod_expr::Node::Fn(h, a) => Expr::apply(plain_names(h), a.iter().map(plain_names).collect()),
        _ => e.clone(),
    }
}

// ---------- the formula editor ----------
/// An expression as nested boxes: a list of text and {t: kind, k: [rows]}. The page turns
/// what the reader builds back into input text.
fn row(e: &Expr, min: u32) -> Vec<Json> {
    let t = |s: &str| Json::s(s);
    let bx = |k: &str, rows: Vec<Vec<Json>>| Json::obj(vec![("t", Json::s(k)), ("k", Json::Arr(rows.into_iter().map(Json::Arr).collect()))]);
    let wrap = |p: u32, v: Vec<Json>| -> Vec<Json> {
        if p >= min {
            return v;
        }
        let mut o = vec![t("(")];
        o.extend(v);
        o.push(t(")"));
        o
    };
    let sep = |a: &[Expr], s: &str, p: u32| -> Vec<Json> {
        let mut o = vec![];
        for (k, x) in a.iter().enumerate() {
            if k > 0 {
                o.push(t(s));
            }
            o.extend(row(x, p));
        }
        o
    };
    let a = e.args();
    let spec = |s: &Expr| -> Option<Vec<Vec<Json>>> {
        match s.args_of("List") {
            Some([x, lo, hi]) => Some(vec![row(x, 0), row(lo, 0), row(hi, 0)]),
            _ => None,
        }
    };
    match (e.head_name().unwrap_or(""), a) {
        ("Plus", [_, _, ..]) => {
            let mut o = vec![];
            for (k, x) in a.iter().enumerate() {
                let neg = x.as_rat().is_some_and(|r| r.is_neg()) || x.args_of("Times").is_some_and(|f| f[0].as_rat().is_some_and(|r| r.is_neg()));
                if k > 0 && !neg {
                    o.push(t(" + "));
                }
                if k > 0 && neg {
                    // -b as a minus sign and b
                    o.push(t(" - "));
                    let y = match x.args_of("Times") {
                        Some(f) => {
                            let c = Expr::rat(-f[0].as_rat().unwrap());
                            let mut g = f[1..].to_vec();
                            if !c.is_int(1) || g.is_empty() {
                                g.insert(0, c);
                            }
                            if g.len() == 1 { g.pop().unwrap() } else { Expr::call("Times", g) }
                        }
                        None => Expr::rat(-x.as_rat().unwrap()),
                    };
                    o.extend(row(&y, 311));
                } else {
                    o.extend(row(x, 311));
                }
            }
            wrap(310, o)
        }
        ("Times", [_, _, ..]) => {
            let (mut n, mut d) = (vec![], vec![]);
            for x in a {
                match x.args_of("Power") {
                    Some([b, p]) if p.as_i64().is_some_and(|p| p < 0) => {
                        let p = -p.as_i64().unwrap();
                        d.push(if p == 1 { b.clone() } else { Expr::call("Power", vec![b.clone(), Expr::from(p)]) });
                    }
                    _ => n.push(x.clone()),
                }
            }
            let minus = n.len() > 1 && n[0].is_int(-1);
            if minus {
                n.remove(0);
            }
            let prod = |mut v: Vec<Expr>| -> Vec<Json> {
                if v.len() > 1 && v[0].is_int(1) {
                    v.remove(0);
                }
                match v.len() {
                    0 => vec![t("1")],
                    1 => row(&v[0], 0),
                    _ => {
                        let mut o = vec![];
                        for (k, x) in v.iter().enumerate() {
                            if k > 0 {
                                // Two numbers side by side need a visible sign
                                o.push(t(if x.is_number() { "*" } else { " " }));
                            }
                            o.extend(row(x, 401));
                        }
                        o
                    }
                }
            };
            let mut o = if minus { vec![t("-")] } else { vec![] };
            let whole = d.is_empty();
            if whole && n.len() == 1 {
                o.extend(row(&n[0], 401)); // -(a + b)
            } else if whole {
                o.extend(prod(n));
            } else {
                o.push(bx("frac", vec![prod(n), prod(d)]));
            }
            wrap(if minus { 310 } else if whole { 400 } else { 1000 }, o)
        }
        ("Power", [b, p]) => {
            if let Some(q) = p.as_i64().filter(|q| *q < 0) {
                return vec![bx("frac", vec![vec![t("1")], row(&if q == -1 { b.clone() } else { Expr::call("Power", vec![b.clone(), Expr::from(-q)]) }, 0)])];
            }
            let mut o = row(b, 591);
            if b.head_name() == Some("Power") {
                o.insert(0, t("("));
                o.push(t(")"));
            }
            o.push(bx("sup", vec![row(p, 0)]));
            o
        }
        ("Sqrt", [x]) => vec![bx("sqrt", vec![row(x, 0)])],
        ("Integrate", [f, s]) => match spec(s) {
            Some(v) => vec![bx("dint", vec![row(f, 0), v[0].clone(), v[1].clone(), v[2].clone()])],
            None => vec![bx("int", vec![row(f, 0), row(s, 0)])],
        },
        (h @ ("Sum" | "Product"), [f, s]) if spec(s).is_some() => {
            let v = spec(s).unwrap();
            vec![bx(if h == "Sum" { "sum" } else { "prod" }, vec![row(f, 0), v[0].clone(), v[1].clone(), v[2].clone()])]
        }
        ("List", v) if v.len() > 1 && v.iter().all(|r| r.args_of("List").is_some_and(|x| !x.is_empty() && x.len() == v[0].args().len())) => {
            let w = v[0].args().len();
            vec![Json::obj(vec![("t", Json::s("mat")), ("w", Json::n(w)), ("k", Json::Arr(v.iter().flat_map(|r| r.args()).map(|x| Json::Arr(row(x, 0))).collect()))])]
        }
        ("List", v) => {
            let mut o = vec![t("{")];
            o.extend(sep(v, ", ", 0));
            o.push(t("}"));
            o
        }
        ("Equal", v @ [_, _, ..]) => wrap(290, sep(v, " == ", 291)),
        ("Less", v @ [_, _, ..]) => wrap(290, sep(v, " < ", 291)),
        ("Greater", v @ [_, _, ..]) => wrap(290, sep(v, " > ", 291)),
        ("LessEqual", v @ [_, _, ..]) => wrap(290, sep(v, " ≤ ", 291)),
        ("GreaterEqual", v @ [_, _, ..]) => wrap(290, sep(v, " ≥ ", 291)),
        ("Rule", [l, r]) => wrap(120, sep(&[l.clone(), r.clone()], " → ", 121)),
        ("Set", [l, r]) => wrap(40, sep(&[l.clone(), r.clone()], " = ", 41)),
        ("SetDelayed", [l, r]) => wrap(40, sep(&[l.clone(), r.clone()], " := ", 41)),
        (h, v) if !h.is_empty() && !v.is_empty() && h.chars().all(|c| c.is_alphanumeric()) && !matches!(h, "Pattern" | "Blank" | "Slot" | "SlotSequence" | "Function" | "Optional" | "CompoundExpression" | "Condition" | "Out" | "Part" | "Factorial" | "Map" | "Apply" | "ReplaceAll" | "And" | "Or" | "Not" | "Dot" | "Alternatives" | "PatternTest" | "RuleDelayed" | "Increment" | "Decrement" | "StringJoin" | "SameQ" | "UnsameQ" | "Unequal" | "ReplaceRepeated" | "MapApply" | "AddTo" | "SubtractFrom" | "TimesBy" | "DivideBy" | "BlankSequence" | "BlankNullSequence") => {
            let mut o = vec![t(h), t("[")];
            o.extend(sep(v, ", ", 0));
            o.push(t("]"));
            o
        }
        _ if e.is_atom() => vec![t(&match e.as_sym().map(|s| s.name()) {
            Some("Pi") => "π".into(),
            Some("Infinity") => "∞".into(),
            _ => code::full(e).replace('ꝑ', "%"),
        })],
        _ => {
            let s = e.to_string().replace('ꝑ', "%");
            if min > 0 && !matches!(e.head_name(), Some("Pattern" | "Slot")) { vec![t(&format!("({s})"))] } else { vec![t(&s)] }
        }
    }
}

/// The C interface. Text is UTF-8; a result is a little-endian u32 length and that many
/// bytes, valid until the next call. The same convention as quod-wasm.
#[cfg(feature = "host")]
mod wire {
    use super::Host;
    use std::cell::RefCell;
    thread_local! {
        static HOST: RefCell<Host> = RefCell::new(Host::new());
        static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
        static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }
    /// Reserve n bytes for the next input and return where to write them.
    #[no_mangle]
    pub extern "C" fn nb_input(n: usize) -> *mut u8 {
        INPUT.with(|b| {
            let mut b = b.borrow_mut();
            b.clear();
            b.resize(n, 0);
            b.as_mut_ptr()
        })
    }
    fn send(t: String) -> *const u8 {
        OUTPUT.with(|b| {
            let mut b = b.borrow_mut();
            b.clear();
            b.extend_from_slice(&(t.len() as u32).to_le_bytes());
            b.extend_from_slice(t.as_bytes());
            b.as_ptr()
        })
    }
    /// Run the JSON command in the input.
    #[no_mangle]
    pub extern "C" fn nb_call() -> *const u8 {
        let t = INPUT.with(|b| String::from_utf8_lossy(&b.borrow()).into_owned());
        send(HOST.with(|h| h.borrow_mut().call(&t)))
    }
    /// Compress the bytes in the input for a single-file page.
    #[no_mangle]
    pub extern "C" fn nb_squeeze() -> *const u8 {
        send(INPUT.with(|b| crate::pack::squeeze(&b.borrow())))
    }
}
