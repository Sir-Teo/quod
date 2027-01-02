//! The notation of other programs: MATLAB, Python, Maple, Desmos, GeoGebra. Read before all others, because these readers would
//! take a comma, a colon or a brace that they do not know for a list, a ratio or a set, and give their answer a grade.
//!
//! A text that is notation from beginning to end becomes a tree ([`tree`]). Then, in this order:
//! 1. names get their values, and places of lists are looked up;
//! 2. calls that `data/notation.tsv` knows are said in Quod's language, by [`Work::expr`];
//! 3. a program with arrays goes to the area that runs these;
//! 4. what is left and has no meaning in school notation is refused, with a form that works and has the numbers of the question.
//!
//! Where nothing of this is in the text, [`notation`] has nothing to say, and the text goes on as it is.
mod spell;
mod tree;
use crate::teller::Said;
use crate::words;
use quod_expr::Expr;
use std::sync::OnceLock;
use tree::{Line, T, THOSE};

/// What became of a text.
#[derive(Clone, Debug, PartialEq)]
pub enum Notation {
    To(Said),
    /// It is clear what this is, and it cannot be answered: why, and a question that can.
    Stop(String, Option<String>),
}
enum No {
    /// Somebody else may know
    Quiet,
    Stop(String, Option<String>),
}
type R<X> = Result<X, No>;
fn stop<X>(why: impl Into<String>, form: Option<String>) -> R<X> { Err(No::Stop(why.into(), form)) }

/// A call in the table: its values and what it is here.
struct Row { args: Vec<T>, to: &'static str, note: Option<&'static str> }
struct Table { rows: Vec<(Vec<&'static str>, Row)> }
fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| Table {
        rows: include_str!("../../data/notation.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(|l| {
            let mut p = l.split('\t');
            let (call, to, note) = (p.next()?, p.next()?, p.next());
            let (names, args) = call.split_once('(')?;
            match &tree::read(&format!("zz({args}"))?.0[..] { [Line::Value(v)] => match &v[..] { [T::Call(_, a)] => Some((names.split('|').collect(), Row { args: a.clone(), to, note })), _ => None }, _ => None }
        }).collect(),
    })
}
fn rows(name: &str) -> impl Iterator<Item = &'static Row> + '_ {
    table().rows.iter().filter(move |r| r.0.contains(&name)).map(|r| &r.1)
}
/// Functions of one value that everybody knows. With a second value they would be read as a list.
const ONE: &str = "sin|cos|tan|sec|csc|cot|asin|acos|arcsin|arccos|arctan|sinh|cosh|tanh|exp|sqrt|abs|ln|factor|expand|simplify|floor|ceil|sign|solve|log10|log2|cbrt|integrate|derivative|factorial";
/// Names with a value of their own in a program.
const GIVEN: &str = "pi|e|eps|Inf|inf|NaN|nan|i|j|true|false|end|ans|now|tic|toc|rand|randn|realmax|realmin|intmax|intmin|True|False|x1";

#[derive(Clone)]
enum Val { Is(T), Does(Vec<String>, T) }
struct Work {
    names: Vec<(String, Val)>,
    /// Something in the text that the other readers do not know has been read
    foreign: bool,
    notes: Vec<String>,
    /// Letters that stand for a part of a formula which is read by itself
    holes: Vec<(String, Expr)>,
    /// Whose customs hold, where the text shows it
    way: Way,
}
/// What a program does in its own way. Nothing of it is taken for granted: another word in the text has to show whose notation it is.
#[derive(Clone, Copy, Default)]
struct Way {
    /// `np.` stands in the text: places from 0, signs between arrays belong to single values
    np: bool,
    /// `:=` of Maple: places from 1
    one: bool,
    /// `matrix([1, 2], [3, 4])` of Maxima: `*` belongs to single values
    each: bool,
    /// A condition of Python, in which `%` is a remainder
    rest: bool,
}
impl Work {
    fn new() -> Work { Work { names: vec![], foreign: false, notes: vec![], holes: vec![], way: Way::default() } }
}
fn is_list(t: &T) -> bool { matches!(t, T::Rows(..)) || matches!(t, T::Group(v) if v.len() == 1 && is_list(&v[0])) || matches!(t, T::Range(..)) }
fn letter(t: &T) -> Option<&str> { if let T::Name(n) = t { Some(n) } else { None } }
/// 3, -3 and (3)
fn number(t: &T) -> Option<String> {
    match t { T::Num(n) => Some(n.clone()), T::Sign(s, a) if s == "-" => Some(format!("-{}", number(a)?)), T::Group(v) if v.len() == 1 => number(&v[0]), _ => None }
}
fn relation(t: &T) -> bool { matches!(t, T::Sign(o, a) if matches!(o.as_str(), "~" | "!") && relation(a)) || matches!(t, T::Two(o, a, b) if matches!(o.as_str(), "&" | "&&" | "|" | "||") && relation(a) && relation(b)) || matches!(t, T::Chain(..)) || matches!(t, T::Call(n, _) if n == "Eq") || matches!(t, T::Group(v) if v.len() == 1 && relation(&v[0])) }
/// The values of a list, a group or a set
fn values(t: &T) -> Option<Vec<T>> {
    match t { T::Rows(r, _) if r.len() == 1 => Some(r[0].clone()), T::Group(v) if v.len() == 1 => values(&v[0]), T::Group(v) | T::Braces(v) => Some(v.clone()), _ => None }
}
fn matrix(t: &T) -> Option<Vec<Vec<T>>> {
    match t {
        T::Rows(r, _) if r.len() > 1 => Some(r.clone()),
        T::Rows(..) | T::Braces(_) => { let v = values(t)?; let m: Option<Vec<Vec<T>>> = v.iter().map(|x| if matches!(x, T::Rows(r, _) if r.len() == 1) || matches!(x, T::Braces(_)) { values(x) } else { None }).collect(); m.filter(|m| !m.is_empty()) }
        T::Group(v) if v.len() == 1 => matrix(&v[0]),
        _ => None,
    }
}
fn braced(r: &[Vec<T>]) -> T { T::Braces(r.iter().map(|r| T::Braces(r.clone())).collect()) }

impl Work {
    /// With the values of the names, and the places of lists looked up.
    fn settle(&mut self, t: &T) -> R<T> { self.settled(t, 0) }
    fn all(&mut self, v: &[T], d: usize) -> R<Vec<T>> { v.iter().map(|x| self.settled(x, d)).collect() }
    fn value(&self, n: &str) -> Option<Val> { self.names.iter().rev().find(|x| x.0 == n).map(|x| x.1.clone()) }
    fn settled(&mut self, t: &T, d: usize) -> R<T> {
        if d > 20 { return Err(No::Quiet) }
        let d = d + 1;
        Ok(match t {
            T::Name(n) => match self.value(n) {
                Some(Val::Is(v)) => { self.foreign |= is_list(&v); if matches!(v, T::Num(_) | T::Name(_) | T::Rows(..) | T::Text(_) | T::Braces(_)) { v } else { T::Group(vec![v]) } }
                Some(Val::Does(a, b)) => T::Makes(a, b.into()),
                None => t.clone(),
            },
            T::Call(n, a) => {
                let a = self.all(a, d)?;
                // A list or matrix of Python is the list in its brackets
                if let (true, [l], None) = (["np.array", "array", "np.asarray", "Matrix", "matrix", "np.matrix", "list"].contains(&n.as_str()), &a[..], self.value(n)) { if matches!(l, T::Rows(..) | T::Range(_, true)) { self.foreign = true; return Ok(l.clone()) } }
                // matrix([1, 2], [3, 4]) of Maxima has a list for each row
                if n == "matrix" && a.len() > 1 && a.iter().all(|t| matches!(t, T::Rows(r, _) if r.len() == 1)) { self.foreign = true; return Ok(T::Rows(a.iter().filter_map(values).collect(), false)) }
                if n == "np.where" && a.len() == 3 && self.value(n).is_none() { if let Some(v) = mask(&a[0]) { self.foreign = true; let at = |t: &T, k: usize| if is_list(t) { values(t).and_then(|v| v.get(k).cloned()) } else { Some(t.clone()) }; return v.iter().enumerate().map(|(k, yes)| at(&a[if *yes { 1 } else { 2 }], k)).collect::<Option<_>>().map(|v| T::Rows(vec![v], false)).ok_or(No::Quiet) } }
                if let (Some(f), None, true) = (n.strip_prefix("np."), self.value(n), rows(n).next().is_none()) {
                    const EACH: &str = "sin cos tan sinh cosh tanh arcsin arccos arctan exp sqrt abs sign floor ceil log10 log2 log";
                    if let ([x], true) = (&a[..], EACH.split(' ').any(|w| w == f)) {
                        self.foreign = true;
                        let f = if f == "log" { "ln" } else { f };
                        let one = |t: &T| T::Call(f.into(), vec![t.clone()]);
                        return Ok(if let Some(m) = matrix(x) { T::Rows(vec![m.iter().map(|r| T::Rows(vec![r.iter().map(one).collect()], false)).collect()], false) } else if let (true, Some(v)) = (is_list(x), values(x)) { T::Rows(vec![v.iter().map(one).collect()], false) } else { one(x) });
                    }
                }
                // np.arange(2, 11, 3) is a list that can be counted out
                if let ("np.arange", Some(v)) = (n.as_str(), a.iter().map(|t| number(t)?.parse::<i64>().ok()).collect::<Option<Vec<_>>>()) {
                    let (from, to, by) = match v[..] { [n] => (0, n, 1), [m, n] => (m, n, 1), [m, n, k] if k != 0 => (m, n, k), _ => return Err(No::Quiet) };
                    let k = ((to - from) as f64 / by as f64).ceil();
                    if k >= 0.0 && k <= 200.0 { self.foreign = true; self.say("arange counts as in Python, where the end is left out"); return Ok(T::Rows(vec![(0..k as i64).map(|i| { let x = from + i * by; if x < 0 { T::Sign("-".into(), T::Num((-x).to_string()).into()) } else { T::Num(x.to_string()) } }).collect()], false)) }
                }
                // range(1, 11) of Python is no spread of two values
                if n == "range" && (1..4).contains(&a.len()) && self.value(n).is_none() && !a.iter().any(|t| t.any(&|t| is_list(t))) {
                    self.foreign = true;
                    self.say(if let [x, y] = &a[..] { format!("range counts as in Python, where the end is left out. The spread of data is asked with \"range of {}, {}\"", x.text(), y.text()) } else { "range counts as in Python, where the end is left out".into() });
                    let (from, to, step) = match &a[..] { [n] => (T::Num("0".into()), n, None), [m, n] => (m.clone(), n, None), [m, n, k] => (m.clone(), n, Some(k.clone())), _ => return Err(No::Quiet) };
                    let by = if step.as_ref().is_some_and(|k| number(k).is_some_and(|k| k.starts_with('-'))) { 1 } else { -1 };
                    let to = match number(to).and_then(|t| t.parse::<i64>().ok()).and_then(|t| t.checked_add(by)) {
                        Some(t) if t < 0 => T::Sign("-".into(), T::Num((-t).to_string()).into()),
                        Some(t) => T::Num(t.to_string()),
                        None => T::Two(if by > 0 { "+" } else { "-" }.into(), to.clone().into(), T::Num("1".into()).into()),
                    };
                    return Ok(T::Range([vec![from], step.into_iter().collect(), vec![to]].concat(), true));
                }
                match self.value(n) {
                    Some(Val::Does(p, b)) if p.len() == a.len() => { self.foreign = true; return self.put(&p, &a, &b, d) }
                    Some(Val::Does(..)) => return Err(No::Quiet),
                    // a(2) is the second value of a list, as MATLAB counts
                    Some(Val::Is(v)) if is_list(&v) => return self.place(n, &v, &a, 1),
                    Some(Val::Is(v)) if a.len() == 1 => T::Two("*".into(), T::Group(vec![v]).into(), T::Group(a).into()),
                    _ => T::Call(n.clone(), a),
                }
            }
            T::Index(f, a) => {
                let a = self.all(a, d)?;
                let f = self.settled(f, d)?;
                match &f {
                    T::Group(v) if matches!(&v[..], [T::Makes(p, _)] if p.len() == a.len()) => { let T::Makes(p, b) = &v[0] else { return Err(No::Quiet) }; self.foreign = true; return self.put(p, &a, b, d) }
                    v if is_list(v) || matrix(v).is_some() => return self.place(&f.text(), v, &a, 0),
                    _ => T::Index(f.into(), a),
                }
            }
            T::Method(a, n, v) => {
                let a = self.settled(a, d)?;
                let mut all = vec![a.clone()];
                all.extend(self.all(v.as_deref().unwrap_or(&[]), d)?);
                self.foreign = true;
                match (n.as_str(), v) {
                    ("T", None) => T::Call("Transpose".into(), all),
                    // a.sum() of NumPy is np.sum(a)
                    (_, Some(_)) => { let own = format!("np.{n}"); T::Call(if self.way.np && rows(&own).next().is_some() { own } else { n.clone() }, all) }
                    _ => return Err(No::Quiet),
                }
            }
            T::Num(_) | T::Text(_) | T::All => t.clone(),
            T::Cut(v) => T::Cut(v.iter().map(|x| x.as_ref().map(|x| self.settled(x, d)).transpose()).collect::<R<_>>()?),
            T::Group(v) => T::Group(self.all(v, d)?),
            T::Braces(v) => T::Braces(self.all(v, d)?),
            // [1:2:9] in square brackets is the range itself
            T::Rows(r, _) if r.len() == 1 && matches!(&r[0][..], [T::Range(v, _)] if !matches!(v[0], T::Text(_))) => self.settled(&r[0][0], d)?,
            T::Rows(r, s) => T::Rows(r.iter().map(|r| self.all(r, d)).collect::<R<_>>()?, *s),
            T::Two(o, a, b) => T::Two(o.clone(), self.settled(a, d)?.into(), self.settled(b, d)?.into()),
            T::Sign(o, a) => T::Sign(o.clone(), self.settled(a, d)?.into()),
            T::Behind(a, o) => T::Behind(self.settled(a, d)?.into(), o.clone()),
            T::Chain(v, o) => T::Chain(self.all(v, d)?, o.clone()),
            T::Range(v, x) => T::Range(self.all(v, d)?, *x),
            T::Where(a, v) => T::Where(self.settled(a, d)?.into(), self.all(v, d)?),
            T::Makes(p, b) => { let old = self.names.len(); p.iter().for_each(|p| self.names.push((p.clone(), Val::Is(T::Name(p.clone()))))); let b = self.settled(b, d); self.names.truncate(old); T::Makes(p.clone(), b?.into()) }
            T::Each(a, n, l) => { let l = self.settled(l, d)?; self.names.push((n.clone(), Val::Is(T::Name(n.clone())))); let a = self.settled(a, d); self.names.pop(); T::Each(a?.into(), n.clone(), l.into()) }
        })
    }
    /// The body of a function with its values.
    fn put(&mut self, p: &[String], a: &[T], b: &T, d: usize) -> R<T> {
        let old = self.names.len();
        // A name that stands for itself ends here: f(x) where x has no value
        p.iter().zip(a).for_each(|(p, a)| self.names.push((p.clone(), Val::Is(a.clone()))));
        let inner: Vec<(String, Val)> = self.names.drain(old..).collect();
        let outer = std::mem::replace(&mut self.names, inner.into_iter().collect());
        let b = self.settled(b, d);
        self.names = outer;
        Ok(T::Group(vec![b?]))
    }
    fn place(&mut self, name: &str, v: &T, a: &[T], first: i64) -> R<T> {
        let first = if first == 0 && self.way.one { 1 } else { first };
        // What counts from 0 is known if the text says np., and if it asks for the place 0
        if first == 0 && (self.way.np || a.len() > 1 && a.iter().any(|t| number(t).is_some_and(|n| n == "0" || n.starts_with('-'))) || a.iter().any(|t| matches!(t, T::Cut(_)))) {
            if let Some(t) = sliced(v, a) { self.foreign = true; self.say("Places are counted from 0 and the end of a slice is left out, as in Python"); return Ok(t) }
        }
        if let (Some(m), [i, j]) = (matrix(v), a) {
            let at = |t: &T, by: usize| number(t).and_then(|n| n.parse::<usize>().ok()).and_then(|k| k.checked_sub(by));
            let cell = |by: usize| m.get(at(i, by)?)?.get(at(j, by)?).cloned();
            if first == 1 { self.foreign = true; return cell(1).ok_or(No::Quiet) }
            if let Some(one) = cell(1) { let q = format!("{}[[{}, {}]]", braced(&m).text(), i.text(), j.text()); return stop(format!("Programs count places in two ways. Counted from 1, as in Maple, this is {}{}. In Quod {q} is {}.", one.text(), cell(0).map_or(String::new(), |z| format!("; counted from 0, as in Python, it is {}", z.text())), one.text()), Some(q)) }
            return Err(No::Quiet);
        }
        let all = values(v).ok_or(No::Quiet)?;
        let [one] = a else { return Err(No::Quiet) };
        // x[1:3] leaves the last one out in Python and has it in R and Julia
        if let (T::Range(r, _), 0) = (one, first) {
            let at = |t: &T| number(t).and_then(|n| n.parse::<usize>().ok());
            if let ([Some(a), Some(b)], 2) = (&r.iter().map(at).collect::<Vec<_>>()[..], r.len()) {
                let list = format!("{{{}}}", all.iter().map(T::text).collect::<Vec<_>>().join(", "));
                if a < b && *b <= all.len() { let q = format!("{list}[[{} ;; {b}]]", a + 1); return stop(format!("Programs cut lists in two ways: counted from 0 and without the last one, as in Python, [{a}:{b}] is {q} in Quod; counted from 1 and with both ends it is {list}[[{} ;; {b}]].", a.max(&1)), Some(q)) }
            }
            return Err(No::Quiet);
        }
        let k: i64 = match letter(one) { Some("end") if first == 1 => all.len() as i64, _ => number(one).and_then(|n| n.parse().ok()).ok_or(No::Quiet)? };
        self.foreign = true;
        let n = all.len() as i64;
        if first == 1 {
            return match usize::try_from(k - 1).ok().and_then(|k| all.get(k)) {
                Some(t) => { self.say(if self.way.one { format!("[{k}] is the value at place {k}, counted from 1 as Maple does") } else { format!("{name}({k}) is the value at place {k} of {name}, counted from 1 as MATLAB does") }); Ok(t.clone()) }
                None => stop(format!("There is no place {k}: {name} has {n} value{}, and the first one is {name}(1).", if n == 1 { "" } else { "s" }), None),
            };
        }
        // a[1] is the second value in Python and the first one in Julia, Maple and PARI
        if k == 0 || k < 0 && -k <= n {
            self.say(format!("Counted from 0, as Python does: [{k}] is the {} value", if k == 0 { "first" } else if k == -1 { "last" } else { "value from the end, and this" }));
            return Ok(all[if k < 0 { n + k } else { 0 } as usize].clone());
        }
        let at = |k: i64| usize::try_from(k).ok().and_then(|k| all.get(k)).map(T::text);
        let list = format!("{{{}}}", all.iter().map(T::text).collect::<Vec<_>>().join(", "));
        match (at(k - 1), at(k)) {
            (Some(a), Some(b)) => stop(format!("Programs count places in two ways. Counted from 0, as in Python, [{k}] is {b}; counted from 1, as in Julia or Maple, it is {a}. In Quod {list}[[{k}]] is {a}."), Some(format!("{list}[[{k}]]"))),
            (Some(a), None) => stop(format!("Counted from 1, [{k}] is {a}; counted from 0, as in Python, there is no such place. In Quod {list}[[{k}]] is {a}."), Some(format!("{list}[[{k}]]"))),
            _ => stop(format!("There is no place {k} in a list of {n} values."), None),
        }
    }
    fn say(&mut self, n: impl Into<String>) { let n = n.into(); if !self.notes.contains(&n) { self.notes.push(n) } }

    // ---------- into the language ----------
    /// What a settled tree is in Quod's language.
    fn expr(&mut self, t: &T) -> R<Expr> {
        let list = |w: &mut Work, v: &[T]| -> R<Expr> { Ok(Expr::list(v.iter().map(|x| w.expr(x)).collect::<R<_>>()?)) };
        match t {
            T::Group(v) if v.len() == 1 => self.expr(&v[0]),
            T::Rows(r, s) if r.len() == 1 => { self.foreign |= *s && r[0].iter().any(|x| matches!(x, T::Sign(..))); match &r[0][..] { [x @ (T::Each(..) | T::Range(..))] => self.expr(x), v => list(self, v) } }
            T::Rows(r, _) => { self.foreign = true; if r.iter().any(|x| x.len() != r[0].len()) { return stop("The rows of this matrix do not have the same length.", None) } Ok(Expr::list(r.iter().map(|r| list(self, r)).collect::<R<_>>()?)) }
            T::Group(v) | T::Braces(v) => list(self, v),
            T::Text(s) => Ok(Expr::str(s)),
            T::Range(v, _) if matches!(v[0], T::Text(_)) => Err(No::Quiet),
            T::Range(v, _) => {
                self.foreign = true;
                let v: Vec<Expr> = v.iter().map(|x| self.expr(x)).collect::<R<_>>()?;
                Ok(match &v[..] { [a, b] => Expr::call("Range", vec![a.clone(), b.clone()]), [a, s, b] => Expr::call("Range", vec![a.clone(), b.clone(), s.clone()]), _ => return Err(No::Quiet) })
            }
            T::Each(a, n, l) if matches!(n.as_str(), "i" | "j") => { let (k, a) = self.counting(n, a)?; self.expr(&T::Each(a.into(), k, l.clone())) }
            T::Each(a, n, l) => {
                self.foreign = true;
                let over = match &**l {
                    T::Call(h, v) if h == THOSE => {
                        let [x, l, c] = &v[..] else { return Err(No::Quiet) };
                        let l = self.expr(l)?;
                        let old = std::mem::replace(&mut self.way.rest, true);
                        let c = self.expr(c);
                        self.way.rest = old;
                        vec![Expr::call("Select", vec![l, Expr::call("Function", vec![self.expr(x)?, c?])])]
                    }
                    T::Call(f, v) if f == "range" && (v.len() == 1 || v.len() == 2) => { let one = Expr::int(1.into()); let e: Vec<Expr> = v.iter().map(|x| self.expr(x)).collect::<R<_>>()?; let last = words::math(&format!("({}) - 1", v[v.len() - 1].text())).unwrap_or(one); vec![if e.len() == 2 { e[0].clone() } else { Expr::int(0.into()) }, last] }
                    T::Range(v, _) if v.len() == 2 => vec![self.expr(&v[0])?, self.expr(&v[1])?],
                    l => vec![self.expr(l)?],
                };
                Ok(Expr::call("Table", vec![self.expr(a)?, Expr::list([vec![Expr::sym(n)], over].concat())]))
            }
            T::Chain(v, o) => {
                let e: Vec<Expr> = v.iter().map(|x| self.expr(x)).collect::<R<_>>()?;
                let h = |o: &str| match o { "=" | "==" => "Equal", "<" => "Less", ">" => "Greater", "<=" => "LessEqual", ">=" => "GreaterEqual", _ => "Unequal" };
                if o.iter().all(|x| h(x) == h(&o[0])) { return Ok(Expr::call(h(&o[0]), e)) }
                Ok(Expr::call("And", o.iter().zip(e.windows(2)).map(|(o, w)| Expr::call(h(o), w.to_vec())).collect()))
            }
            T::Two(o, a, b) if is_list(a) || is_list(b) || matrix(a).is_some() || matrix(b).is_some() => self.lists(o, a, b),
            T::Two(o, a, b) if matches!(o.as_str(), "&" | "&&" | "|" | "||") => if relation(a) && relation(b) { self.foreign = true; Ok(Expr::call(if o.starts_with('&') { "And" } else { "Or" }, vec![self.expr(a)?, self.expr(b)?])) } else { Err(No::Quiet) },
            T::Sign(o, a) if matches!(o.as_str(), "~" | "!") && relation(a) => { self.foreign = true; Ok(Expr::call("Not", vec![self.expr(a)?])) }
            T::Call(..) | T::Two(..) | T::Sign(..) | T::Behind(..) | T::Num(_) | T::Name(_) => {
                if let T::Call(n, a) = t { if let Some(e) = self.call(n, a)? { return Ok(e) } }
                // A class of remainders, as PARI writes it
                if let T::Two(o, a, n) = t { if let (T::Call(h, v), "^" | "**", Some(k)) = (&**a, o.as_str(), number(n)) { if let ([a, m], "Mod") = (&v[..], h.as_str()) { self.foreign = true; self.say("Mod(a, m) is the remainder class of a modulo m, as in PARI, and its powers are reduced too"); return Ok(Expr::call("PowerMod", vec![self.expr(a)?, self.expr(&T::Num(k))?, self.expr(m)?])) } } }
                if matches!(t, T::Sign(_, a) if is_list(a)) { let T::Sign(s, a) = t else { return Err(No::Quiet) }; return if s == "-" { Ok(Expr::call("Times", vec![Expr::int((-1).into()), self.expr(a)?])) } else { Err(No::Quiet) } }
                // The stroke of MATLAB turns i into -i as well
                if let (T::Behind(a, o), true) = (t, t.any(&|t| matches!(letter(t), Some("i" | "j")))) { if let ("'", T::Rows(r, _)) = (o.as_str(), &**a) { self.foreign = true; self.say("The stroke ' exchanges rows and columns and turns i into -i, as in MATLAB"); let m = Expr::list(r.iter().map(|r| list(self, r)).collect::<R<_>>()?); return Ok(Expr::call("ConjugateTranspose", vec![m])) } }
                if let T::Behind(a, o) = t { if o != "!" && matrix(a).is_some() { self.foreign = true; return Ok(Expr::call("Transpose", vec![self.expr(a)?])) } }
                let at = self.holes.len();
                let text = self.formula(t)?;
                let e = words::math(&text).ok_or(No::Quiet)?;
                let holes: Vec<(String, Expr)> = self.holes.drain(at..).collect();
                Ok(holes.iter().fold(e, |e, (n, v)| e.subst_raw(&Expr::sym(n), v)))
            }
            _ => Err(No::Quiet),
        }
    }
    /// i and j count here and are not the imaginary unit: with a letter that the formula does not have.
    fn counting(&mut self, n: &str, a: &T) -> R<(String, T)> {
        let k = ["k", "m", "q", "u"].into_iter().find(|k| !a.any(&|t| letter(t) == Some(k))).ok_or(No::Quiet)?;
        self.names.push((n.into(), Val::Is(T::Name(k.into()))));
        let a = self.settle(a);
        self.names.pop();
        Ok((k.into(), a?))
    }
    /// Lists that are added, or multiplied value by value. What belongs to matrices is left to the program.
    fn lists(&mut self, o: &str, a: &T, b: &T) -> R<Expr> {
        let size = |t: &T| matrix(t).map(|m| (m.len(), m[0].len())).or_else(|| values(t).filter(|_| is_list(t)).map(|v| (1, v.len())));
        let (m, n) = (size(a), size(b));
        let single = |t: &T| !is_list(t) && matrix(t).is_none();
        // Value by value, as NumPy does between arrays and Maxima between matrices
        let between = (self.way.np || self.way.each) && !single(a) && !single(b) && matches!(o, "*" | "/" | "**" | "^" | "+" | "-" | ".*" | "./" | ".^");
        // Each value to the power, and no product of matrices
        if let (true, "**" | "^", Some(x), true) = (self.way.np, o, matrix(a), single(b)) {
            self.foreign = true;
            return Ok(Expr::list(x.iter().map(|r| Ok(Expr::list(r.iter().map(|x| self.expr(&T::Two("^".into(), T::Group(vec![x.clone()]).into(), T::Group(vec![b.clone()]).into()))).collect::<R<_>>()?))).collect::<R<_>>()?));
        }
        if between {
            if let (Some(x), Some(y)) = (matrix(a).or_else(|| values(a).map(|v| vec![v])), matrix(b).or_else(|| values(b).map(|v| vec![v]))) {
                // One row goes with each row of a matrix, as NumPy has it
                let y = if y.len() == 1 && x.len() > 1 && matrix(b).is_none() { vec![y[0].clone(); x.len()] } else { y };
                if x.len() != y.len() || x.iter().zip(&y).any(|(x, y)| x.len() != y.len()) { return stop(format!("The two do not have the same size: {} and {}.", a.text(), b.text()), None) }
                self.foreign = true;
                let o = o.trim_start_matches('.');
                let m: Vec<Expr> = x.iter().zip(&y).map(|(x, y)| Ok(Expr::list(x.iter().zip(y).map(|(x, y)| self.expr(&T::Two(o.into(), T::Group(vec![x.clone()]).into(), T::Group(vec![y.clone()]).into()))).collect::<R<_>>()?))).collect::<R<_>>()?;
                return Ok(if matrix(a).is_none() && matrix(b).is_none() { m[0].clone() } else { Expr::list(m) });
            }
        }
        // A range has a size that is known only when it has been counted
        let same = m.is_none() || n.is_none() || m == n;
        let single = !is_list(a) && matrix(a).is_none() || !is_list(b) && matrix(b).is_none();
        if !same && matches!(o, "+" | "-" | ".*" | "./") { return stop(format!("The two lists do not have the same size: {} and {}.", a.text(), b.text()), None) }
        // Entry by entry: in Quod's own notation two matrices side by side are their product
        if o.starts_with('.') && o.len() > 1 && (m.is_some_and(|m| m.0 > 1) || n.is_some_and(|n| n.0 > 1)) { return Err(No::Quiet) }
        let (x, y) = (self.expr(a)?, self.expr(b)?);
        let inv = |e: Expr| Expr::call("Power", vec![e, Expr::int((-1).into())]);
        let e = match o {
            "+" => Expr::call("Plus", vec![x, y]),
            "-" => Expr::call("Plus", vec![x, Expr::call("Times", vec![Expr::int((-1).into()), y])]),
            ".*" => Expr::call("Times", vec![x, y]),
            "*" if single => Expr::call("Times", vec![x, y]),
            "./" => Expr::call("Times", vec![x, inv(y)]),
            "/" if !is_list(b) && matrix(b).is_none() => Expr::call("Times", vec![x, inv(y)]),
            ".^" | ".**" => Expr::call("Power", vec![x, y]),
            "**" | "^" if self.way.np && single => Expr::call("Power", vec![x, y]),
            "@" | "." if m.is_none() || n.is_none() || matrix(a).map_or(m.map(|m| m.1), |_| m.map(|m| m.1)) == if matrix(b).is_some() { n.map(|n| n.0) } else { n.map(|n| n.1) } => { self.foreign = true; Expr::call("Dot", vec![x, y]) }
            "*" if matrix(a).is_some() && matrix(b).is_some() && m.map(|m| m.1) == n.map(|n| n.0) => Expr::call("Dot", vec![x, y]),
            "/" if matrix(a).is_some() && matrix(b).is_some() => Expr::call("Dot", vec![x, Expr::call("Inverse", vec![y])]),
            "^" | "**" if matrix(a).is_some() => Expr::call("MatrixPower", vec![x, y]),
            _ => return Err(No::Quiet),
        };
        self.foreign |= !matches!(o, "+" | "-") || !single;
        Ok(e)
    }
    /// A formula as text for the reader of school notation, with a letter for each part that only this file can read.
    fn formula(&mut self, t: &T) -> R<String> {
        let hole = |w: &mut Work, e: Expr| -> R<String> {
            const LETTERS: &str = "\u{10d0}\u{10d1}\u{10d2}\u{10d3}\u{10d4}\u{10d5}\u{10d6}\u{10d7}\u{10d8}\u{10d9}\u{10da}\u{10db}";
            let n: String = LETTERS.chars().nth(w.holes.len()).ok_or(No::Quiet)?.into();
            w.holes.push((n.clone(), e));
            Ok(format!("({n})"))
        };
        Ok(match t {
            T::Num(_) | T::Name(_) => t.text(),
            T::Group(v) if v.len() == 1 => format!("({})", self.formula(&v[0])?),
            T::Sign(o, a) if matches!(o.as_str(), "-" | "+") => format!("{o}{}", self.formula(a)?),
            T::Behind(a, o) if o == "!" => format!("{}!", self.formula(a)?),
            T::Two(o, a, b) => match o.as_str() {
                "//" => { self.foreign = true; let e = self.expr(&T::Two("/".into(), T::Group(vec![(**a).clone()]).into(), T::Group(vec![(**b).clone()]).into()))?; self.say("// divides and rounds down, as in Python"); hole(self, Expr::call("Floor", vec![e]))? }
                "%" if self.way.rest => { let e = Expr::call("Mod", vec![self.expr(a)?, self.expr(b)?]); hole(self, e)? }
                "%" | "." | "@" | "&" | "&&" | "|" | "||" | "\\" | ".\\" => return Err(No::Quiet),
                _ => {
                    if o.starts_with('.') { self.foreign = true; }
                    let (x, y) = (self.formula(a)?, self.formula(b)?);
                    T::Two(o.clone(), T::Name(x).into(), T::Name(y).into()).text()
                }
            },
            T::Call(n, a) => match self.call(n, a)? {
                Some(e) if e.is_list() => return Err(No::Quiet),
                Some(e) => hole(self, e)?,
                None => format!("{n}({})", a.iter().map(|x| self.formula(x)).collect::<R<Vec<_>>>()?.join(", ")),
            },
            _ => return Err(No::Quiet),
        })
    }
    /// A call that the table knows.
    fn call(&mut self, name: &str, a: &[T]) -> R<Option<Expr>> {
        // N(N - 1) is a product, and N(pi) a number
        if name == "N" && !a.first().is_some_and(|t| words::constant(&t.text()).is_some()) { return Ok(None) }
        if name.eq_ignore_ascii_case("round") && a.len() == 2 { return self.round(&a[0], &a[1]).map(Some) }
        let (mut known, mut worded) = (false, false);
        for r in rows(name) {
            known = true;
            let mut got = vec![];
            if r.args.len() != a.len() || !r.args.iter().zip(a).all(|(p, t)| self.fits(p, t, &mut got)) { continue }
            // Inside of a formula the words are no use, and a line further down may have the function
            if r.to.starts_with('~') { worded = true; continue }
            // sum(i^2, i, 1, 10)
            if let Some(n) = got.iter().find_map(|(p, t)| if matches!(p.as_str(), "x" | "y" | "z" | "t" | "s" | "k") { letter(t).filter(|n| matches!(*n, "i" | "j")).map(String::from) } else { None }) {
                let (k, all) = self.counting(&n, &T::Group(got.iter().map(|g| g.1.clone()).collect()))?;
                let T::Group(v) = all else { return Err(No::Quiet) };
                got.iter_mut().zip(v).for_each(|(g, v)| g.1 = if letter(&g.1) == Some(&n) { T::Name(k.clone()) } else { v });
            }
            self.foreign = true;
            r.note.into_iter().for_each(|n| self.say(n));
            return self.fill(r.to, &got).map(Some);
        }
        if worded { return Err(No::Quiet) }
        if known || a.len() > 1 && ONE.split('|').any(|n| n == name) { return self.unfit(name, a) }
        Ok(None)
    }
    /// A name of the table with values that it does not know there.
    fn unfit(&mut self, name: &str, a: &[T]) -> R<Option<Expr>> {
        // With one value, or several numbers, nobody takes the comma for a list
        let many = ["max", "min", "gcd", "lcm", "log", "mod", "rem", "atan2"].contains(&name);
        let data = ["mean", "average", "avg", "median", "mode", "sum", "std", "stdev", "var", "variance", "product", "prod"].contains(&name) && a.iter().all(|t| number(t).is_some());
        let single = |t: &T| !t.any(&|t| is_list(t) || matches!(t, T::Range(..) | T::Makes(..) | T::All | T::Text(_)));
        if (a.len() == 1 || many || data) && a.iter().all(single) { return Ok(None) }
        // A program with arrays knows more forms of it than the table
        if a.iter().any(|t| t.any(&|t| is_list(t) || matches!(t, T::Makes(..) | T::Name(_)) && letter(t) == Some("end"))) { return Err(No::Quiet) }
        let f = a.first().map_or(String::new(), T::text);
        let form = match name {
            "solve" | "nsolve" | "fsolve" => Some(format!("solve {f}{}", if f.contains(['=', '<', '>']) { "" } else { " = 0" })),
            "diff" | "derivative" | "Derivative" => Some(format!("derivative of {f}")),
            "int" | "integrate" | "integral" | "Integral" => Some(format!("integrate {f}")),
            "limit" | "Limit" => Some(format!("limit of {f} as x -> 0")),
            "series" | "taylor" => Some(format!("taylor series of {f}")),
            _ if ONE.split('|').any(|n| n == name) => Some(format!("{name}({f})")),
            _ => None,
        }.filter(|_| !f.is_empty() && f.len() < 200);
        let ways = rows(name).filter(|r| !r.to.starts_with('~')).take(3).map(|r| format!("{name}({})", r.args.iter().map(T::text).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>();
        let said = if ways.is_empty() { format!("{name} takes one value here, and {} stand in its brackets.", a.len()) } else { format!("What stands in the brackets of {name} was not understood. It is read in the forms {}.", ways.join("; ")) };
        stop(match &form { Some(q) => format!("{said} What works is \"{q}\"."), None => said }, form)
    }
    fn round(&mut self, x: &T, n: &T) -> R<Expr> {
        if is_list(x) { return Err(No::Quiet) }
        let n: i64 = number(n).and_then(|n| n.parse().ok()).filter(|n: &i64| n.abs() < 300).ok_or(No::Quiet)?;
        self.foreign = true;
        let x = self.expr(x)?;
        let p = Expr::call("Power", vec![Expr::int(10.into()), Expr::int(n.into())]);
        // Halves go away from zero, as in MATLAB and at school, and not to the even neighbour
        let up = Expr::call("Floor", vec![Expr::call("Plus", vec![Expr::call("Times", vec![Expr::call("Abs", vec![x.clone()]), p.clone()]), Expr::frac(1, 2)])]);
        Ok(Expr::call("Times", vec![Expr::call("Sign", vec![x]), up, Expr::call("Power", vec![p, Expr::int((-1).into())])]))
    }
    /// Does a value fit a place of the pattern? What it is gets its name.
    fn fits(&mut self, p: &T, t: &T, got: &mut Vec<(String, T)>) -> bool {
        let t = match t { T::Group(v) if v.len() == 1 && !matches!(p, T::Group(_)) => &v[0], t => t };
        let scalar = |t: &T| !is_list(t) && !relation(t) && !matches!(t, T::Group(v) if v.len() > 1) && !matches!(t, T::Braces(_) | T::Text(_) | T::Makes(..) | T::All | T::Where(..)) && matrix(t).is_none() && letter(t) != Some("end");
        match p {
            T::Text(a) => matches!(t, T::Text(b) if a.eq_ignore_ascii_case(b)),
            T::Num(a) => number(t).as_ref() == Some(a),
            T::Name(n) if n.len() > 1 => letter(t) == Some(n),
            T::Name(n) => {
                let many = |f: &dyn Fn(&T) -> bool| values(t).is_some_and(|v| !v.is_empty() && v.iter().all(f));
                let ok = match n.as_str() {
                    "f" | "g" | "h" | "a" | "b" | "c" | "d" | "p" | "q" | "r" => scalar(t),
                    "e" => relation(t),
                    "x" | "y" | "z" | "t" | "s" | "k" => letter(t).is_some_and(|n| !matches!(n, "pi" | "oo" | "inf" | "end")),
                    "n" | "m" | "i" => number(t).is_some_and(|n| n.parse::<i64>().is_ok()),
                    "L" => matrix(t).is_none() && (matches!(t, T::Range(..) | T::Each(..)) || (is_list(t) || matches!(t, T::Braces(_))) && many(&scalar)) || matches!(t, T::Two(..)) && t.any(&is_list) && !t.any(&|t| matrix(t).is_some()),
                    "M" => matrix(t).is_some(),
                    "F" => many(&scalar),
                    "G" => many(&relation),
                    "X" => many(&|t| letter(t).is_some()),
                    "P" | "Q" | "R" | "W" | "U" => matches!(t, T::Group(v) if matches!(v.len(), 2 | 3) && v.iter().all(scalar)),
                    "S" => matches!(t, T::Text(_)),
                    "j" => matches!(t, T::Makes(..)),
                    _ => false,
                };
                // The same letter twice is the same thing twice, apart from lists
                // The second list of a call is L2 in the table, and so on
                let free = matches!(n.as_str(), "L" | "M" | "e");
                if !ok || !free && got.iter().any(|g| g.0 == *n && g.1 != *t) { return false }
                let before = got.iter().filter(|g| g.0.trim_end_matches(|c: char| c.is_ascii_digit()) == n).count();
                got.push((if free && before > 0 { format!("{n}{}", before + 1) } else { n.clone() }, t.clone()));
                true
            }
            T::Group(_) | T::Rows(..) if matches!((p, t), (T::Group(_), T::Group(_))) || matches!((p, t), (T::Rows(..), T::Rows(r, _)) if r.len() == 1) => {
                match (values(p), values(t)) { (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(&b).all(|(p, t)| self.fits(p, t, got)), _ => false }
            }
            T::Chain(v, o) => matches!(t, T::Chain(w, q) if w.len() == v.len() && q.iter().all(|q| matches!(q.as_str(), "=" | "==")) && o.len() == q.len()) && { let T::Chain(w, _) = t else { return false }; v.iter().zip(w).all(|(p, t)| self.fits(p, t, got)) },
            T::Range(v, _) => matches!(t, T::Range(w, _) if w.len() == v.len()) && { let T::Range(w, _) = t else { return false }; v.iter().zip(w).all(|(p, t)| self.fits(p, t, got)) },
            T::Makes(a, b) => match t { T::Makes(c, d) if a.len() == c.len() => { got.push((a[0].clone(), T::Name(c[0].clone()))); self.fits(b, d, got) } _ => false },
            _ => false,
        }
    }
    /// The line of the table with its values.
    fn fill(&mut self, to: &str, got: &[(String, T)]) -> R<Expr> {
        let e = quod_expr::parse(to).map_err(|_| No::Quiet)?;
        // Each name of the table gets a name that nobody can type, before the values come: they have letters of their own
        let mut vals: Vec<(String, Expr)> = vec![];
        for (n, t) in got {
            let v = match t { T::Makes(p, b) if n == "j" => { vals.push(("v".into(), Expr::sym(&p[0]))); self.expr(b)? } t => self.expr(t)? };
            vals.push((n.clone(), v));
        }
        if !vals.iter().any(|v| v.0 == "v") {
            let f = vals.iter().find(|v| matches!(v.0.as_str(), "f" | "F" | "e")).map(|v| v.1.clone());
            let v = f.as_ref().and_then(quod_engine::natural::main_var).unwrap_or(Expr::sym("x"));
            if let Some(f) = f { if !vals.iter().any(|v| v.0 == "X") { vals.push(("X".into(), Expr::list(f.variables()))) } }
            vals.push(("v".into(), v));
        }
        let hidden = |n: &str| Expr::sym(&format!("{n}\u{2016}"));
        let e = vals.iter().fold(e, |e, (n, _)| e.subst_raw(&Expr::sym(n), &hidden(n)));
        Ok(vals.iter().fold(e, |e, (n, v)| e.subst_raw(&hidden(n), v)))
    }
    /// A question in words, where the table has one for a call that is the whole question.
    fn in_words(&mut self, t: &T) -> Option<String> {
        let T::Call(name, a) = t else { return None };
        if let Some(q) = control(name, a) { self.foreign = true; return Some(q) }
        for r in rows(name).filter(|r| r.args.len() == a.len() && r.to.starts_with('~')) {
            let mut got = vec![];
            if !r.args.iter().zip(a).all(|(p, t)| self.fits(p, t, &mut got)) { continue }
            let mut q = r.to[1..].trim().to_string();
            let said = |t: &T| match t { T::Rows(r, _) if r.len() == 1 => r[0].iter().map(T::text).collect::<Vec<_>>().join(", "), T::Group(v) if v.len() == 1 => v[0].text(), t => t.text() };
            for (n, t) in &got {
                // A list that has to be worked out first has no place in a sentence
                let plain = |t: &T| !t.any(&|t| matches!(t, T::Range(..) | T::Each(..) | T::Method(..)) || matches!(t, T::Call(n, _) if rows(n).next().is_some()));
                if n.starts_with('L') && !(is_list(t) && values(t).is_some_and(|v| v.len() <= 40 && v.iter().all(|x| number(x).is_some()))) || !plain(t) { return self.listed(&q, t) }
                q = q.replace(&format!("{{{n}}}"), &said(t));
            }
            r.note.into_iter().for_each(|n| self.say(n));
            self.foreign = true;
            return Some(q);
        }
        None
    }
    /// The statistics of a list that is counted out first, as 1:10, in the language.
    fn listed(&mut self, q: &str, t: &T) -> Option<String> {
        let h = match q.trim_end_matches(" of {L}") { "sum" => "Total", "mean" => "Mean", "median" => "Median", "sample standard deviation" => "StandardDeviation", "sample variance" => "Variance", "mode" => "Commonest", _ => return None };
        let e = self.expr(t).ok()?;
        self.foreign = true;
        Some(Expr::call(h, vec![e]).to_string())
    }
}

/// `a > 5` for a list of numbers: what holds for each
fn mask(t: &T) -> Option<Vec<bool>> {
    let T::Chain(v, o) = (match t { T::Group(v) if v.len() == 1 => &v[0], t => t }) else { return None };
    let ([l, r], [o]) = (&v[..], &o[..]) else { return None };
    let num = |t: &T| number(t)?.parse::<f64>().ok();
    let all: Vec<f64> = values(l).filter(|_| is_list(l) && matrix(l).is_none())?.iter().map(num).collect::<Option<_>>()?;
    let n = num(r)?;
    Some(all.iter().map(|a| match o.as_str() { "<" => *a < n, ">" => *a > n, "<=" => *a <= n, ">=" => *a >= n, "!=" | "~=" | "<>" => *a != n, _ => *a == n }).collect())
}
/// The part of a list or matrix that Python takes: `[1]`, `[1:3]`, `[::-1]`, `[:, 1]`, `[a > 5]`.
fn sliced(v: &T, a: &[T]) -> Option<T> {
    /// The places, and whether it is one alone
    fn places(t: &T, n: usize) -> Option<(Vec<usize>, bool)> {
        let n = n as i64;
        let whole = |t: &T| number(t)?.parse::<i64>().ok();
        let end = |k: i64| if k < 0 { (k + n).max(-1) } else { k.min(n) };
        let (from, to, by) = match t {
            T::All => (None, None, 1),
            T::Range(v, false) => match &v[..] { [a, b] => (Some(whole(a)?), Some(whole(b)?), 1), [a, b, s] => (Some(whole(a)?), Some(whole(b)?), whole(s)?), _ => return None },
            T::Cut(v) => { let at = |k: usize| match v.get(k) { Some(Some(t)) => whole(t).map(Some), _ => Some(None) }; (at(0)?, at(1)?, at(2)?.unwrap_or(1)) }
            T::Chain(..) => return mask(t).filter(|m| m.len() as i64 == n).map(|m| (m.iter().enumerate().filter(|x| *x.1).map(|x| x.0).collect(), false)),
            t => { let k = whole(t)?; let k = if k < 0 { k + n } else { k }; return (0..n).contains(&k).then(|| (vec![k as usize], true)) }
        };
        if by == 0 { return None }
        let (mut k, to) = if by > 0 { (from.map_or(0, |k| end(k).max(0)), to.map_or(n, end)) } else { (from.map_or(n - 1, |k| end(k).min(n - 1)), to.map_or(-1, end)) };
        let mut v = vec![];
        while k >= 0 && k < n && (by > 0 && k < to || by < 0 && k > to) { v.push(k as usize); k += by }
        Some((v, false))
    }
    let row = |v: Vec<T>| T::Rows(vec![v], false);
    if let Some(m) = matrix(v) {
        if m.iter().any(|r| r.len() != m[0].len()) { return None }
        let (i, one) = places(a.first()?, m.len())?;
        let (j, single) = match a { [_] => ((0..m[0].len()).collect(), false), [_, j] => places(j, m[0].len())?, _ => return None };
        let cells: Vec<Vec<T>> = i.iter().map(|i| j.iter().map(|j| m[*i][*j].clone()).collect()).collect();
        return match (one, single) { (true, true) => Some(cells[0][0].clone()), (true, false) => Some(row(cells[0].clone())), (false, true) => Some(row(cells.into_iter().flatten().collect())), _ => Some(T::Rows(vec![cells.into_iter().map(row).collect()], false)) };
    }
    let ([t], all) = (a, values(v)?) else { return None };
    let (k, one) = places(t, all.len())?;
    Some(if one { all[k[0]].clone() } else { row(k.iter().map(|k| all[*k].clone()).collect()) })
}

/// `tf([1 3], [1 2 5])` as a fraction in s
fn transfer(t: &T) -> Option<String> {
    let T::Call(n, a) = t else { return None };
    let ([p, q], "tf") = (&a[..], n.as_str()) else { return None };
    let sum = |t: &T| -> Option<String> {
        let v: Vec<String> = match number(t) { Some(n) => vec![n], None => values(t).filter(|_| matches!(t, T::Rows(r, _) if r.len() == 1))?.iter().map(number).collect::<Option<_>>()? };
        let zero = |n: &String| n.parse::<f64>() == Ok(0.0);
        let mut s = String::new();
        for (k, n) in v.iter().enumerate().filter(|(_, n)| !zero(n)) {
            let d = v.len() - 1 - k;
            let (sign, n) = match n.strip_prefix('-') { Some(n) => ("-", n), None => (if s.is_empty() { "" } else { "+" }, n.as_str()) };
            s += &format!("{sign}{}{}", if n == "1" && d > 0 { "" } else { n }, match d { 0 => String::new(), 1 => "s".into(), d => format!("s^{d}") });
        }
        (!s.is_empty()).then_some(s)
    };
    Some(format!("({})/({})", sum(p)?, sum(q)?))
}
/// What the control toolbox of MATLAB asks of one transfer function
fn control(name: &str, a: &[T]) -> Option<String> {
    if let Some(f) = transfer(&T::Call(name.into(), a.to_vec())) { return Some(format!("transfer function {f}")) }
    let [t] = a else { return None };
    let f = transfer(match t { T::Group(v) if v.len() == 1 => &v[0], t => t })?;
    Some(match name { "bode" | "bodeplot" => format!("bode plot of {f}"), "rlocus" => format!("root locus of {f}"), "step" | "stepinfo" | "stepplot" => format!("step response of {f}"), "nyquist" => format!("nyquist plot of {f}"), "pole" | "poles" | "pzmap" => format!("poles of {f}"), "zero" | "zeros" | "tzero" => format!("zeros of {f}"), "margin" | "allmargin" => format!("phase margin of {f}"), "isstable" => format!("is {f} stable"), _ => return None })
}
/// `[V, D] = eig(A)`: the names on the left get their values here.
fn several(l: &Line) -> Option<Vec<String>> {
    let Line::Value(v) = l else { return None };
    let [T::Chain(c, o)] = &v[..] else { return None };
    let ([T::Rows(r, _), T::Call(..)], [eq]) = (&c[..], &o[..]) else { return None };
    (eq == "=" && r.len() == 1).then(|| r[0].iter().filter_map(letter).map(String::from).collect::<Vec<_>>()).filter(|n: &Vec<String>| n.len() == r[0].len())
}
/// Signs of a program with arrays: blanks and semicolons between values, ranges, signs with a point, `'` behind a bracket.
fn arrays(t: &T) -> bool {
    t.any(&|t| match t {
        T::Rows(r, s) => r.len() > 1 || *s,
        T::Two(o, ..) => matches!(o.as_str(), ".*" | "./" | ".^" | "\\" | ".\\"),
        T::Behind(a, o) => o != "!" && !matches!(&**a, T::Name(n) if n.starts_with(|c: char| c.is_lowercase())),
        T::Range(v, dots) => !dots && !matches!(v[0], T::Text(_)),
        T::Makes(..) => false,
        T::All => true,
        T::Name(n) => n == "end",
        _ => false,
    })
}
fn python(t: &T) -> bool { t.any(&|t| matches!(t, T::Each(..) | T::Method(..)) || matches!(t, T::Call(n, _) if n.starts_with("np.") || n == "range") || matches!(t, T::Two(o, ..) if matches!(o.as_str(), "//" | "**"))) }
/// The names in a tree that nobody has given a value.
fn unknown(t: &T, given: &[String], out: &mut Vec<String>) {
    match t {
        T::Name(n) => if !given.contains(n) && !GIVEN.split('|').any(|g| g == n) && !out.contains(n) { out.push(n.clone()) },
        T::Makes(p, b) => unknown(b, &[given, p].concat(), out),
        T::Each(a, n, l) => { unknown(l, given, out); unknown(a, &[given, std::slice::from_ref(n)].concat(), out) }
        t => t.below().into_iter().for_each(|x| unknown(x, given, out)),
    }
}
fn counted(v: &[String]) -> String {
    match v { [a] => a.clone(), [v @ .., l] => format!("{} and {l}", v.join(", ")), [] => String::new() }
}

/// What `CountryData["BurkinaFaso", "CapitalCity"]` asks for, in words. A property that is not in the list is left as it is.
const COUNTRY: &[(&str, &str)] = &[
    ("CapitalCity", "capital of"), ("Capital", "capital of"), ("BorderingCountries", "countries bordering"), ("Population", "population of"), ("Area", "area of"), ("CurrencyName", "currency of"), ("Currency", "currency of"),
    ("Languages", "languages of"), ("GDP", "gdp of"), ("GDPPerCapita", "gdp per capita of"), ("LifeExpectancy", "life expectancy in"), ("CallingCode", "calling code of"), ("Continent", "continent of"), ("HighestPoint", "highest point of"),
    ("UnemploymentFraction", "unemployment rate of"), ("InternetCode", "internet domain of"), ("CoastlineLength", "coastline of"), ("LargestCities", "largest cities of"), ("PopulationDensity", "population density of"), ("InflationRate", "inflation rate in"),
];
fn country(t: &str) -> Option<String> {
    let (name, what) = t.trim().strip_prefix("CountryData[")?.strip_suffix(']')?.split_once(',')?;
    let text = |x: &str| x.trim().strip_prefix('"').and_then(|x| x.strip_suffix('"')).filter(|x| !x.is_empty() && x.chars().all(|c| c.is_alphabetic() || matches!(c, ' ' | '-' | '\''))).map(String::from);
    let (name, what) = (text(name)?, text(what)?);
    let words = COUNTRY.iter().find(|c| c.0 == what)?.1;
    // BurkinaFaso is Burkina Faso
    let mut spaced = String::new();
    for (k, c) in name.chars().enumerate() {
        if k > 0 && c.is_uppercase() && !spaced.ends_with([' ', '-', '\'']) { spaced.push(' ') }
        spaced.push(c);
    }
    Some(format!("{words} {spaced}"))
}
/// `solve {x + y, x - y} = {3, 1}` is one equation for each place of the two lists.
fn places(raw: &str) -> Option<String> {
    let (l, r) = raw.strip_prefix("solve").filter(|r| r.starts_with([' ', ':']))?.trim_start_matches([' ', ':']).split_once('=').filter(|(_, r)| !r.contains('='))?;
    let list = |w: &'_ str| -> Option<Vec<String>> {
        let w = w.trim();
        let inner = [('{', '}'), ('[', ']'), ('(', ')')].iter().find_map(|(a, b)| w.strip_prefix(*a)?.strip_suffix(*b))?;
        let v: Vec<String> = inner.split(',').map(|p| p.trim().to_string()).collect();
        (v.len() > 1 && !inner.contains(['(', ')', '[', ']', '{', '}', ';']) && v.iter().all(|p| !p.is_empty())).then_some(v)
    };
    let (l, r) = (list(l)?, list(r)?);
    (l.len() == r.len() && l.iter().any(|p| p.contains(char::is_alphabetic))).then(|| format!("solve {}", l.iter().zip(&r).map(|(l, r)| format!("{l} = {r}")).collect::<Vec<_>>().join(", ")))
}
/// `a(n) = a(n-1) + a(n-2); a(0) = 0; a(1) = 1` says how each number comes from those before it, as long as n has no value.
fn recurrence(raw: &str) -> bool {
    let lines: Vec<String> = raw.split([';', '\n']).map(|l| l.chars().filter(|c| !c.is_whitespace()).collect()).collect();
    lines.len() > 1 && !raw.contains("for ") && lines.iter().any(|l| {
        let Some((n, r)) = l.split_once(")=").and_then(|(h, r)| Some((h.split_once('(')?, r))) else { return false };
        let (f, n) = n;
        let named = |w: &str| !w.is_empty() && w.chars().all(char::is_alphabetic);
        named(f) && named(n) && ["-", "+"].iter().any(|o| r.contains(&format!("{f}({n}{o}"))) && !lines.iter().any(|l| l.starts_with(&format!("{n}=")))
    })
}
/// What a text in the notation of another program says in Quod, or why that cannot be answered. Nothing for everything else.
pub fn notation(text: &str) -> Option<Notation> { one(text).or_else(|| program(text)) }
/// Several lines of Python or R that nobody here could follow: the readers of sentences and of a pupil's working have nothing to say
/// about them.
fn program(text: &str) -> Option<Notation> {
    let t = text.trim();
    let lines: Vec<&str> = t.split(['\n', ';']).map(str::trim).filter(|l| !l.is_empty()).collect();
    let sets = |l: &str| l.split_once('=').map(|p| p.0).or(l.split_once("<-").map(|p| p.0)).is_some_and(|n| { let n = n.trim(); !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_') });
    let code = ["def ", "lambda ", "np.", ".append(", ".sort()", "%*%", "function("].iter().any(|m| t.contains(m)) || t.contains("<-") && ["c(", "[", ":"].iter().any(|m| t.contains(m));
    (lines.len() > 1 && code && lines.iter().any(|l| sets(l))).then(|| Notation::Stop("This is a program in Python or R, and a step of it could not be followed. Short programs are run in the notation of MATLAB, such as \"a = [1 2 3]; a(1) = 5; sum(a)\".".into(), Some("a = [1 2 3]; a(1) = 5; sum(a)".into())))
}
fn one(text: &str) -> Option<Notation> {
    let raw = text.trim();
    if raw.len() > 2000 || raw.is_empty() { return None }
    if let Some(n) = surface(raw) { return Some(n) }
    if let Some(text) = places(raw) { return Some(Notation::To(Said { text, ..Said::default() }.by("notation", "places"))) }
    if let Some(text) = country(raw) { return Some(Notation::To(Said { text, ..Said::default() }.by("notation", "country"))) }
    // a[1] <- 5 of R sets a value inside a list
    if raw.split([';', '\n']).any(|l| l.split_once("<-").is_some_and(|(n, _)| n.trim_end().ends_with([']', ')']))) { if let Some(n) = program(raw) { return Some(n) } }
    if let Some(t) = spell::usual(raw) { return if t.contains("If[") { None } else { one(&t) }.or_else(|| program(raw)).or_else(|| {
        // The readers behind this one know no colons
        let t = spell::written(raw).unwrap_or(t);
        // A list alone stands in braces here
        let list = t.strip_prefix('[').and_then(|r| r.strip_suffix(']')).filter(|r| !r.contains(['[', ']', ';'])).map(|r| format!("{{{r}}}"));
        Some(Notation::To(Said { text: list.unwrap_or(t), ..Said::default() }.by("notation", "spelling")))
    }) }
    // 2 + 3; asks what 2 + 3 is, although a program would not show it
    if let Some(t) = raw.strip_suffix(';').filter(|t| !t.contains([';', '\n', '=', '[', '"', ':'])) { if let Some(e) = words::math(t).filter(|e| !e.is_atom()) { return one(t).or_else(|| Some(Notation::To(Said { text: shown(&e, &T::Name(t.trim().into())), ..Said::default() }.by("notation", "end")))) } }
    // 1 : 2 : 3 with room around its colons is a ratio, and 1:2:9 counts
    let apart: Vec<&str> = raw.split(" : ").collect();
    if apart.len() > 1 && apart.iter().all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit() || c == b'.')) {
        let form = format!("divide 60 in the ratio {}", apart.join(":"));
        return Some(Notation::Stop(format!("This looks like a ratio, and nothing is asked about it. What works is \"{form}\", or for numbers with a step \"Range[1, 9, 2]\"."), Some(form)));
    }
    // 6 & 3
    if let Some((a, b)) = raw.split_once('&').filter(|(a, b)| [a, b].iter().all(|x| !x.trim().is_empty() && x.trim().bytes().all(|c| c.is_ascii_digit()))) { return Some(Notation::To(Said { text: format!("bitwise and of {} and {}", a.trim(), b.trim()), ..Said::default() }.by("notation", "bits"))) }
    // fzero(@cos, 1)
    if !raw.to_lowercase().contains("matlab") && raw.match_indices('@').any(|(k, _)| raw[k + 1..].starts_with(|c: char| c.is_alphabetic())) && ["fzero(", "integral(", "arrayfun(", "cellfun(", "quad("].iter().any(|f| raw.contains(f)) { return Some(Notation::To(Said { text: format!("matlab code\n{raw}"), notes: vec!["Read as a program in the notation of MATLAB".into()], ..Said::default() }.by("notation", "function"))) }
    // Most questions are sentences, and have none of these
    if !raw.contains(['(', '[', '{', '%', '#', '\\', ':', '&', '|', '\'']) && !raw.contains("//") && !raw.contains("->") && !raw.contains(".*") && !raw.contains("./") && !raw.contains(".^") && !raw.contains("\" +") { return None }
    // L[[2]] is a place in the language, and M := [[1, 2], [3, 4]] a list of rows
    let code = raw.contains("[[") && !raw.contains("([[") && raw.match_indices("[[").any(|(k, _)| raw[..k].trim_end().ends_with(|c: char| c.is_alphanumeric() || matches!(c, ')' | '}' | ']' | '$' | '"'))) || raw.contains(":=") && raw.contains("_") || raw.contains("/.") && !raw.contains("./.") || raw.contains("=>") || raw.contains("<->");
    // N behind // is the language, and a word before a colon is a word: "mean: 3, 4, 5"
    let code = code || raw.split("//").skip(1).any(|r| r.trim_start().starts_with(|c: char| c.is_ascii_uppercase()));
    let code = code || raw.match_indices(": ").any(|(k, _)| { let w = raw[..k].rsplit(|c: char| !c.is_alphabetic()).next().unwrap_or(""); w.chars().count() > 2 && !raw.contains("lambda") && !raw.contains(['{', ';']) && !raw.contains(":=") });
    // x\cdot y is LaTeX, and A\b is not
    let code = code || raw.match_indices('\\').any(|(k, _)| { let w: String = raw[k + 1..].chars().take_while(|c| c.is_ascii_alphabetic()).collect(); w.len() > 1 && "cdot times div pm mp frac dfrac tfrac sqrt sum prod int lim le ge leq geq neq ne sin cos tan cot sec csc ln log exp arcsin arccos arctan sinh cosh tanh left right begin binom infty pi theta alpha beta gamma lambda mu sigma omega phi circ to text mathrm mathbb operatorname overline vec hat bar partial nabla cup cap in".split(' ').any(|x| x == w) });
    // "A = {1,2,3}, B = {2,4}: union", and a list of names with words: "anna: mon, tue; ben: wed"
    let code = code || raw.rsplit_once(": ").is_some_and(|(a, b)| !raw.contains("lambda") && !a.ends_with("range") && b.len() > 2 && b.chars().all(|c| c.is_lowercase() || c == ' '));
    let code = code || raw.contains(": ") && !raw.contains(['(', '[', '{', '=', '\'', '\\']) && !raw.contains("lambda");
    // Derivatives of named functions, Sin'[x]; chances, P(B|A); cells, =SUM(A1:A9); and sets, A \ B = B \ A
    let code = code || raw.contains("'[") || raw.contains('|') && ["P(", "Pr(", "p("].iter().any(|p| raw.contains(p)) || raw.match_indices('=').any(|(k, _)| (k == 0 || raw[..k].ends_with(' ')) && raw[k + 1..].bytes().take_while(u8::is_ascii_uppercase).count() > 1);
    let code = code || raw.contains('\\') && raw.contains('=') && raw.chars().all(|c| c.is_ascii_uppercase() || " \\=()".contains(c)) && raw.split('=').all(|p| p.trim().len() > 1);
    // 3:45 + 1:20 are times, and so is 10:30:15. 1:5 can be a ratio as well
    let time = |w: &str| { let p: Vec<&str> = w.split(':').collect(); matches!(p.len(), 2 | 3) && p.iter().all(|x| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit())) && p[1..].iter().all(|x| x.len() == 2 && x.parse::<u32>().is_ok_and(|n| n < 60)) };
    let words_: Vec<&str> = raw.split_whitespace().collect();
    let two = |w: &str| w.split_once(':').is_some_and(|(a, b)| [a, b].iter().all(|x| !x.is_empty() && x.bytes().all(|c| c.is_ascii_alphanumeric())));
    let code = code || words_.iter().any(|w| time(w)) && words_.iter().all(|w| time(w) || w.len() == 1 || w.bytes().all(|c| c.is_ascii_digit())) || words_.len() == 1 && two(raw);
    let named = ["maths:", "math:", "facts:", "everyday:", "matlab", "octave", "dates:"].iter().any(|n| raw.to_lowercase().starts_with(n)) || raw.to_lowercase().split(|c: char| !c.is_alphabetic()).any(|w| matches!(w, "matlab" | "octave"));
    // Sin[x] is the language
    let call = raw.char_indices().any(|(k, c)| c == '[' && { let w = raw[..k].rsplit(|c: char| !c.is_alphanumeric()).next().unwrap_or(""); w.starts_with(|c: char| c.is_ascii_uppercase()) && w.len() > 1 || matches!(w, "D" | "N") });
    // "solve: {x + y = 3, x - y = 1}" is a word with what it works on, 12:30+1:15 and 10:15-2:30 are times without their room
    let verb: String = raw.chars().take_while(|c| c.is_alphabetic()).collect();
    let code = code || verb.len() > 2 && !verb.starts_with("lambda") && raw[verb.len()..].trim_start().strip_prefix(':').is_some_and(|r| r.trim_start().starts_with('{'));
    let code = code || raw.contains(':') && { let p: Vec<&str> = raw.split(['+', '-', '\u{2212}']).map(str::trim).collect(); p.len() > 1 && p.iter().all(|p| time(p)) };
    if code || named || call || recurrence(raw) { return None }
    if let Some(n) = half(raw) { return Some(n) }
    let (t, comment) = tree::bare(raw);
    let to = |s: Said| Some(Notation::To(s.by("notation", "")));
    let said = |t: String, notes: Vec<String>| to(Said { text: t, notes, ..Said::default() });
    let Some((lines, declared)) = tree::read(&t) else { return in_sentence(&t).and_then(|(t, n)| said(t, n)) };
    let mut w = Work { foreign: declared, ..Work::new() };
    w.way = Way { np: raw.contains("np."), one: raw.contains(":="), each: raw.contains("matrix(["), rest: false };
    if let Some(n) = drawing(&lines) { return Some(n) }
    if let Some(n) = points(&lines).or_else(|| valued(&lines)) { return Some(n) }
    let (last, before) = lines.split_last()?;
    let moves = in_order(before);
    let mut lost = false;
    for l in before {
        match l {
            // The array itself, and not the call that makes it
            Line::Set(n, v) if w.way.np || moves => { let v = match w.settle(v) { Ok(v) => v, Err(_) => { lost |= moves && !w.way.np; v.clone() } }; w.names.push((n.clone(), Val::Is(v))) }
            Line::Function(n, a, b) if moves => match w.settle(&T::Makes(a.clone(), b.clone().into())) { Ok(T::Makes(a, b)) => w.names.push((n.clone(), Val::Does(a, *b))), _ => lost = true },
            Line::Set(n, v) => w.names.push((n.clone(), Val::Is(v.clone()))),
            Line::Function(n, a, b) => w.names.push((n.clone(), Val::Does(a.clone(), b.clone()))),
            // hold on, or a result that nobody asked to see
            Line::Value(_) => {}
        }
    }
    let own = match last { Line::Value(v) => match &v[..] { [T::Call(p, a)] if p == "print" && a.len() == 1 => { w.foreign = true; Some(a[0].clone()) } [one] => Some(one.clone()), _ => None }, Line::Set(_, v) => Some(v.clone()), Line::Function(..) => None };
    let value = matches!(last, Line::Value(_));
    // [Gm, Pm] = margin(tf(4, [1 3 3 1])) asks what margin(...) does
    if let (Some(_), Line::Value(v), true) = (several(last), last, before.is_empty()) { if let T::Chain(c, _) = &v[0] { if let T::Call(n, a) = &c[1] { if let Some(q) = control(n, a) { return said(q, vec![]) } } } }
    // lambda x: x^2 is the function y = x^2
    if let (Some(T::Makes(p, b)), true) = (&own, before.is_empty()) { if let ([x], false) = (&p[..], arrays(b) && b.any(&is_list)) { if let Ok(e) = w.expr(b) { return said(format!("f({x}) = {}", shown(&e, b)), vec![]) } } }
    let out = match &own { Some(t) => w.settle(t).and_then(|t| {
        if let Some(q) = w.in_words(&t) { return Ok(q) }
        // A name of a figure or a picture that the table has in words only
        let e = w.expr(&t)?;
        // The power of one matrix has a reader of its own
        if let Some([m, n]) = e.args_of("MatrixPower") { if m.variables().is_empty() && n.as_int().is_some() { return Ok(format!("{m}^{n}")) } }
        Ok(e.to_string())
    }), None => Err(No::Quiet) };
    let all: Vec<&T> = lines.iter().flat_map(|l| match l { Line::Value(v) => v.iter().collect::<Vec<_>>(), Line::Set(_, v) | Line::Function(_, _, v) => vec![v] }).collect();
    let array = all.iter().any(|t| arrays(t)) && !all.iter().any(|t| python(t));
    let list = before.iter().any(|l| matches!(l, Line::Set(_, v) if is_list(v)));
    let mut free = vec![];
    let names: Vec<String> = lines.iter().flat_map(|l| match l { Line::Set(n, _) | Line::Function(n, ..) => vec![n.clone()], l => several(l).unwrap_or_default() }).collect();
    lines.iter().for_each(|l| match l { Line::Function(_, a, b) => unknown(b, &[&names[..], a].concat(), &mut free), Line::Set(_, v) => unknown(v, &names, &mut free), Line::Value(v) => v.iter().for_each(|t| unknown(t, &names, &mut free)) });
    let py = all.iter().any(|t| python(t) || t.any(&|t| matches!(t, T::Index(..))));
    let steps = (!before.is_empty() || several(last).is_some()) && free.is_empty() && !py && !declared;
    let program = || said(format!("matlab code\n{raw}"), vec!["Read as a program in the notation of MATLAB".into()]);
    // Where a value changes on the way, or a function uses one, a program is run and not read as one formula
    // [A B] puts two arrays side by side
    let joins = !before.is_empty() && raw.contains(';') && all.iter().any(|t| t.any(&|t| matches!(t, T::Rows(r, _) if r.iter().flatten().any(|x| matches!(x, T::Name(n) if before.iter().any(|l| matches!(l, Line::Set(m, v) if m == n && v.any(&is_list))))))));
    if (moves || joins) && !py && !declared && free.is_empty() && (array || raw.contains("@(") || raw.contains(';') && all.iter().any(|t| t.any(&is_list))) { return program() }
    // a[0] = 5 and a.append(7) change a list. Left out, they would make the answer wrong
    let set = |t: &T| letter(t).is_some_and(|n| names.iter().any(|m| m == n));
    let changes = |t: &T| matches!(t, T::Chain(c, o) if o.len() == 1 && o[0] == "=" && matches!(&c[0], T::Index(a, _) if set(a))) || matches!(t, T::Method(a, n, Some(_)) if set(a) && matches!(n.as_str(), "append" | "sort" | "extend" | "insert" | "pop" | "remove" | "reverse" | "clear" | "fill"));
    if before.iter().any(|l| matches!(l, Line::Value(v) if v.iter().any(changes))) { return Some(Notation::Stop("A step of this program changes values inside a list, and that is followed in the notation of MATLAB only, such as \"a = [1 2 3]; a(1) = 5; sum(a)\".".into(), Some("a = [1 2 3]; a(1) = 5; sum(a)".into()))) }
    // [1, 2] * 2 has four values in Python and two in MATLAB
    let plain = |t: &T| matches!(t, T::Rows(r, false) if r.len() == 1) || matches!(t, T::Name(n) if before.iter().any(|l| matches!(l, Line::Set(m, T::Rows(r, false)) if m == n && r.len() == 1)));
    if moves && !w.way.np && !declared && !raw.contains(';') && !raw.contains("<-") && all.iter().any(|t| t.any(&|t| matches!(t, T::Two(o, a, b) if o == "*" && (plain(a) && number(b).is_some() || plain(b) && number(a).is_some()) || o == "+" && plain(a) && matches!(&**b, T::Rows(..)) && plain(b)))) {
        return Some(Notation::Stop("Signs between lists are read in two ways: Python repeats a list with * and joins two with +, MATLAB and Quod calculate with each value. What works is \"{1, 2, 3} * 2\".".into(), Some("{1, 2, 3} * 2".into())));
    }
    if lost { return Some(Notation::Stop("The steps of this program build on each other in a way that could not be followed. In the notation of MATLAB, with a semicolon behind each step, more of them can be.".into(), None)) }
    // Results with names of their own exist only in a program
    let into = |l: &Line| matches!(l, Line::Value(v) if matches!(&v[..], [T::Chain(c, o)] if o.len() == 1 && o[0] == "=" && matches!(&c[0], T::Call(n, _) if names.contains(n))));
    if steps && lines.iter().any(|l| several(l).is_some() || into(l)) { return program() }
    match out {
        Ok(q) if w.foreign && (value || declared) => { if comment { w.say("What stands behind the sign of a comment was left out") } return said(q, w.notes) }
        // x = 7 // 2
        Ok(_) if w.foreign && array && free.is_empty() && lines.len() == 1 && !py && !matches!(last, Line::Set(_, T::Call(n, _)) if n == "roots") => return program(),
        // L = [1, 2, 3] says what L is, and is no equation
        Ok(q) if lines.len() == 1 && matches!(last, Line::Set(_, v) if matches!(v, T::Rows(r, _) if r.len() == 1 && !r[0].is_empty() && r[0].iter().all(|x| number(x).is_some())) || matches!(v, T::Braces(v) if !v.is_empty() && v.iter().all(|x| number(x).is_some()))) => if let Line::Set(n, _) = last { return said(q, vec![format!("{n} is this list. What is to be done with it can stand behind a semicolon, as in \"{}; mean({n})\"", t.trim_end_matches(';'))]) },
        Ok(q) if w.foreign && lines.len() == 1 => if let Line::Set(n, _) = last { return said(if q.contains("Solve[") { q } else { format!("{n} = {q}") }, w.notes) },
        Err(No::Stop(..)) if !py && (array && free.is_empty() || steps) => return program(),
        Err(No::Stop(why, form)) => return Some(Notation::Stop(why, form)),
        Err(No::Quiet) if array || list && value => {
            // x(1:3) without an x
            if free.is_empty() && !all.iter().any(|t| python(t)) { return program() }
            let list = all.iter().any(|t| t.any(&is_list));
            let one = |n: &String| n.starts_with(|c: char| c.is_uppercase());
            if !free.is_empty() && (list || free.iter().any(one) || all.iter().any(|t| t.any(&|t| matches!(t, T::Range(..) | T::All) || matches!(t, T::Two(o, ..) if o.contains('\\')) || letter(t) == Some("end")))) {
                let give = free.iter().take(2).enumerate().map(|(k, n)| format!("{n} = {}", if all.iter().any(|t| t.any(&|t| matches!(t, T::Two(o, _, b) if o == "\\" && letter(b) == Some(n)))) { "[3; 5]" } else if one(n) { ["[2 1; 1 3]", "[1 0; 2 1]"][k] } else { ["[4 7 9]", "[1 2 3]"][k] })).collect::<Vec<_>>().join("; ");
                let form = format!("{give}; {t}");
                return Some(Notation::Stop(format!("This is the notation of MATLAB, and {} {} no value here. Give the values in the same question, as in \"{form}\".", counted(&free), if free.len() == 1 { "has" } else { "have" }), Some(form)));
            }
        }
        _ => {}
    }
    if let Some(n) = all.iter().find_map(|t| strange(t)) { return Some(n) }
    // a := 5; a^2;
    if let (Some(t), false) = (raw.strip_suffix(';').filter(|t| t.contains(":=")), comment) { return said(t.trim_end_matches(';').into(), vec![]) }
    comment.then(|| t.clone()).and_then(|t| said(t, vec!["What stands behind the sign of a comment was left out".into()]))
}
/// `{1, 2; 3, 4}`: rows with braces, which is neither a matrix of MATLAB nor one of Quod.
fn half(t: &str) -> Option<Notation> {
    let (mut open, mut quote) = (vec![], false);
    for (k, c) in t.char_indices() {
        match c {
            '"' => quote = !quote,
            _ if quote => {}
            '{' | '[' | '(' => open.push((c, k, false)),
            '}' | ']' | ')' => {
                let (o, from, rows) = open.pop()?;
                let part = &t[from + 1..k];
                // solve {2x + y = 5; x - y = 1}: conditions and no rows of numbers
                if o == '{' && part.contains(['=', '<', '>', '≤', '≥']) && t[..from].trim_end().ends_with(char::is_alphabetic) { continue }
                if (o, c, rows) == ('{', '}', true) && !part.contains(['{', '\'', ':']) {
                    let m = part.split(';').map(|r| format!("{{{}}}", r.split(',').map(str::trim).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(", ");
                    let form = format!("{}{{{m}}}{}", &t[..from], &t[k + 1..]);
                    return Some(Notation::Stop(format!("A semicolon has no meaning in braces. Each row of a matrix stands in braces of its own, as in \"{form}\", or the whole in square brackets as MATLAB has it."), Some(form)));
                }
            }
            ';' => if let Some(x) = open.last_mut() { x.2 = true },
            _ => {}
        }
    }
    None
}
/// `y = a sin(b x), a = 2, b = 3`: the letters get their values.
fn valued(lines: &[Line]) -> Option<Notation> {
    let [Line::Value(v)] = lines else { return None };
    let pair = |t: &T| if let T::Chain(c, o) = t { if let ([a, b], [eq]) = (&c[..], &o[..]) { if eq == "=" { return Some((letter(a)?.to_string(), b.clone())) } } None } else { None };
    let (y, f) = pair(v.first()?)?;
    let given: Vec<(String, T)> = v[1..].iter().map(pair).collect::<Option<_>>()?;
    if y != "y" || given.is_empty() || !given.iter().all(|(n, t)| n != "x" && n != "y" && number(t).is_some()) { return None }
    let whole = words::math(&f.text())?;
    let has = |n: &str| whole.variables().iter().any(|v| v.is_sym(n));
    if !has("x") || !given.iter().all(|(n, _)| has(n)) { return None }
    let mut w = Work::new();
    let mut e = whole.clone();
    for (n, t) in &given { e = e.subst_raw(&Expr::sym(n), &w.expr(t).ok()?) }
    let notes = vec![format!("With {}", given.iter().map(|(n, t)| format!("{n} = {}", t.text())).collect::<Vec<_>>().join(", "))];
    Some(Notation::To(Said { text: format!("y = {e}"), notes, ..Said::default() }.by("notation", "values")))
}
/// A formula for the page: as it was typed if it can be, or as it was read.
fn shown(e: &Expr, t: &T) -> String { let s = t.text(); if words::math(&s).as_ref() == Some(e) { s } else { e.to_string() } }

/// Do these lines have to be gone through one after the other? A name gets a second value, or a value or a function builds on a name
/// that was set before.
fn in_order(lines: &[Line]) -> bool {
    let mut seen: Vec<&String> = vec![];
    let uses = |t: &T, seen: &[&String], own: &[String]| t.any(&|t| matches!(t, T::Name(n) | T::Call(n, _) if seen.contains(&n) && !own.contains(n)));
    for l in lines {
        match l {
            Line::Set(n, v) => { if seen.contains(&n) || v.any(&|t| matches!(t, T::Name(m) | T::Call(m, _) if m == n)) || uses(v, &seen, &[]) { return true } seen.push(n) }
            Line::Function(f, p, b) => { if seen.contains(&f) || uses(b, &seen, p) { return true } }
            Line::Value(_) => {}
        }
    }
    false
}
/// A word in front of braces says what is to be done with what stands in them: no curve is called "solve".
fn word(f: &T) -> bool { letter(f).is_some_and(|f| f.chars().count() > 1) }

/// What no reader behind this one may see, for each would make a list or a product of it.
fn strange(t: &T) -> Option<Notation> {
    let no = |why: String, form: Option<String>| Some(Notation::Stop(why, form));
    let here = match t {
        T::Two(o, a, b) if matches!(o.as_str(), "\\" | ".\\") => no(format!("In MATLAB \\ solves the equations {} x = {}. In Quod that is LinearSolve, as in \"LinearSolve[{{{{2, 1}}, {{1, 3}}}}, {{3, 5}}]\".", a.text(), b.text()), Some("LinearSolve[{{2, 1}, {1, 3}}, {3, 5}]".into())),
        T::Two(o, a, b) if matches!(o.as_str(), "&" | "|") && letter(a).is_some() && letter(b).is_some() => { let q = format!("truth table of {} {} {}", a.text(), if o == "&" { "and" } else { "or" }, b.text()); no(format!("The sign {o} joins two statements in programs. What works is \"{q}\"."), Some(q)) }
        T::Two(o, a, b) if (o == "+" || o == "*") && [a, b].iter().any(|t| matches!(***t, T::Text(_)) || matches!(&***t, T::Rows(r, _) if r.iter().flatten().any(|x| matches!(x, T::Text(_))))) => { let q = match (&**a, &**b) { (T::Text(a), T::Text(b)) => Some(format!("StringJoin[\"{a}\", \"{b}\"]")), (T::Rows(r, _), T::Text(b)) if r.len() == 1 => Some(format!("Map[StringJoin[#, \"{b}\"] &, {}]", T::Rows(r.clone(), false).text())), _ => None }; no(match &q { Some(q) => format!("Texts are not added here. What works is {q}."), None => "Texts are not added or multiplied here.".into() }, q) }
        // {"a": 1, "b": 2}
        T::Braces(v) | T::Group(v) if !v.is_empty() && v.iter().all(|t| matches!(t, T::Range(r, _) if r.len() == 2 && matches!(r[0], T::Text(_)))) => { let q = format!("<|{}|>", v.iter().map(|t| if let T::Range(r, _) = t { format!("{} -> {}", r[0].text(), r[1].text()) } else { String::new() }).collect::<Vec<_>>().join(", ")); no(format!("A list with names is written with arrows here, as in {q}."), Some(q)) }
        T::Where(f, v) if v.iter().any(relation) && !word(f) => no("The braces behind a formula are its range in Desmos. They are understood with one letter between two numbers, as in \"y = 2x + 1 {0 < x < 3}\".".into(), Some("y = 2x + 1 {0 < x < 3}".into())),
        // ev(x^2 + y, x = 3): letters side by side would be a product
        T::Call(n, a) if n.chars().count() > 1 && a.len() > 1 && !relation(&a[0]) && a[1..].iter().any(|t| matches!(t, T::Chain(v, o) if o.len() == 1 && o[0] == "=" && letter(&v[0]).is_some_and(|n| n.chars().count() > 1))) && rows(n).next().is_none() && n.starts_with(char::is_lowercase) => no(format!("{n} is not known here with the values in its brackets."), None),
        T::Call(n, a) if a.len() > 1 && a.iter().any(|t| matches!(t, T::Range(..))) => no(format!("A range with a colon was not understood in the brackets of {n}."), None),
        _ => None,
    };
    here.or_else(|| t.below().into_iter().find_map(strange))
}

// ---------- ranges in braces, and points ----------

/// `0 < x < 3`, `x > 0`: the letter and its ends.
fn span(v: &[T]) -> Option<(String, Option<T>, Option<T>)> {
    let (mut name, mut lo, mut hi) = (None::<String>, None, None);
    for c in v {
        let T::Chain(a, o) = c else { return None };
        if !o.iter().all(|o| matches!(o.as_str(), "<" | "<=" | ">" | ">=")) || !o.iter().all(|x| x.starts_with(&o[0][..1])) { return None }
        let up = o[0].starts_with('<');
        let (l, n, h) = match &a[..] { [l, n, h] => (Some(l), n, Some(h)), [n, h] if matches!(n, T::Name(_)) => (None, n, Some(h)), [l, n] => (Some(l), n, None), _ => return None };
        let n = letter(n)?;
        if name.as_deref().is_some_and(|m| m != n) { return None }
        name = Some(n.into());
        let (l, h) = if up { (l, h) } else { (h, l) };
        if let Some(l) = l { if lo.is_some() { return None } lo = Some(l.clone()) }
        if let Some(h) = h { if hi.is_some() { return None } hi = Some(h.clone()) }
    }
    Some((name?, lo, hi))
}
fn ten(t: &T, sign: char) -> String { match number(t).and_then(|n| n.parse::<f64>().ok()) { Some(n) => format!("{}", if sign == '+' { n + 10.0 } else { n - 10.0 }), None => format!("{} {sign} 10", t.text()) } }
/// A curve with its range in braces behind it, or a function in pieces.
fn drawing(lines: &[Line]) -> Option<Notation> {
    let [l] = lines else { return None };
    let t = match l { Line::Set(n, v) if n == "y" || n == "r" || n.chars().count() == 1 && matches!(v, T::Braces(_)) => v.clone(), Line::Function(_, a, v) if a.len() == 1 => v.clone(), Line::Value(v) if v.len() == 1 => v[0].clone(), _ => return None };
    let mut w = Work::new();
    let to = |text: String, notes: Vec<String>| Some(Notation::To(Said { text, notes, ..Said::default() }.by("notation", "braces")));
    let no = |why: String, form: Option<String>| Some(Notation::Stop(why, form));
    if let T::Braces(v) = &t {
        // {x < 0: -x, x >= 0: x^2} and {x < 0: -x, x^2}
        let piece = |t: &T| match t { T::Chain(v, o) => match v.split_last()? { (T::Range(r, false), v) if r.len() == 2 => Some((T::Chain([v, &r[..1]].concat(), o.clone()), r[1].clone())), _ => None }, _ => None };
        let first = piece(v.first()?)?;
        let (rest, other): (Vec<&T>, Option<&T>) = match v[1..].split_last() { Some((l, r)) if piece(l).is_none() => (r.iter().collect(), Some(l)), _ => (v[1..].iter().collect(), None) };
        let all: Vec<(T, T)> = std::iter::once(Some(first)).chain(rest.into_iter().map(piece)).collect::<Option<_>>()?;
        let mut pairs = vec![];
        for (c, f) in &all { pairs.push(Expr::list(vec![w.expr(f).ok()?, w.expr(c).ok()?])) }
        // {3 > 2: 5, 7} has no letter: one of the values
        if pairs.iter().all(|p| p.variables().is_empty()) && other.is_none_or(|f| w.expr(f).is_ok_and(|e| e.variables().is_empty())) {
            let other = match other { Some(f) => w.expr(f).ok()?, None => Expr::sym("Indeterminate") };
            return to(Expr::call("Piecewise", vec![Expr::list(pairs), other]).to_string(), vec![]);
        }
        let x = quod_engine::natural::main_var(&pairs[0].args()[1])?;
        // Between the pieces there is nothing, and not zero
        let other = match other { Some(f) => w.expr(f).ok()?, None => Expr::sym("Indeterminate") };
        return to(format!("Plot[{}, {{{x}, -10, 10}}]", Expr::call("Piecewise", vec![Expr::list(pairs), other])), vec!["Each piece holds where its condition does; where none does there is nothing to draw".into()]);
    }
    let (f, v) = match &t {
        T::Where(f, v) if relation(f) => return region(&mut w, f, v),
        T::Where(f, v) => (&**f, v),
        // x^2 + y^2 = 9 {x > 0}: the braces belong to the whole relation
        T::Chain(a, o) => match a.split_last() { Some((T::Where(f, v), a)) => { let c = T::Chain([a, &[(**f).clone()]].concat(), o.clone()); return region(&mut w, &c, v) } _ => return None },
        _ => return None,
    };
    // y = ax^2 + bx + c {a = 1, b = 2, c = 3}: the letters get their values
    if let (Line::Set(n, _), true) = (l, v.iter().all(|t| matches!(t, T::Chain(c, o) if o.len() == 1 && o[0] == "=" && number(&c[1]).is_some()))) { return valued(&[Line::Value([vec![T::Chain(vec![T::Name(n.clone()), f.clone()], vec!["=".into()])], v.clone()].concat())]) }
    let typed = T::Where(f.clone().into(), v.clone()).text();
    // flatten {1, {2, 3}}, solve {x + y = 3, x - y = 1}
    if word(f) { return None }
    if f.any(&|t| matches!(t, T::Where(..))) { return no(format!("Several ranges stand behind one formula in \"{typed}\". Ask for each of them alone."), None) }
    let Some((x, lo, hi)) = span(v) else { return no(format!("The braces in \"{typed}\" are its range in Desmos. Give one letter between two numbers, as in \"y = {} {{0 < x < 3}}\".", f.text()), Some(format!("y = {} {{0 < x < 3}}", f.text()))) };
    if matches!(l, Line::Set(n, _) if n == "r") {
        let (Some(lo), Some(hi)) = (&lo, &hi) else { return no("A curve needs both ends of its range.".into(), None) };
        let e = w.expr(f).ok()?;
        return to(format!("PolarPlot[{e}, {{{x}, {}, {}}}]", w.expr(lo).ok()?, w.expr(hi).ok()?), vec![]);
    }
    if matches!(f, T::Group(p) if p.len() == 2) {
        let (Some(lo), Some(hi)) = (&lo, &hi) else { return no("A curve needs both ends of its range.".into(), None) };
        let e = w.expr(f).ok()?;
        return to(format!("ParametricPlot[{e}, {{{x}, {}, {}}}]", w.expr(lo).ok()?, w.expr(hi).ok()?), vec![]);
    }
    let e = w.expr(f).ok()?;
    let other: Vec<Expr> = e.variables().into_iter().filter(|v| !v.is_sym(&x)).collect();
    if let [a, ..] = &other[..] { return no(format!("The letter {a} has no value. Give it one, as in \"y = {} {{{x} > 0}}\" with a number for {a}.", f.text()), None) }
    let mut notes = vec![];
    let (a, b) = match (&lo, &hi) {
        (Some(a), Some(b)) => (w.expr(a).ok()?.to_string(), w.expr(b).ok()?.to_string()),
        (Some(a), None) => { notes.push(format!("The range goes on without an end; it is drawn for ten units from {x} = {}", a.text())); (w.expr(a).ok()?.to_string(), ten(a, '+')) }
        (None, Some(b)) => { notes.push(format!("The range has no beginning; it is drawn for ten units up to {x} = {}", b.text())); (ten(b, '-'), w.expr(b).ok()?.to_string()) }
        _ => return None,
    };
    to(format!("Plot[{e}, {{{x}, {a}, {b}}}]"), notes)
}
/// A curve or surface in space. With three letters it is no circle whose radius has a letter in it.
fn surface(raw: &str) -> Option<Notation> {
    if raw.len() > 300 || raw.contains('\n') { return None }
    let low = raw.trim_end_matches(['.', '?']).to_lowercase();
    let to = |text: String, notes: Vec<String>| Some(Notation::To(Said { text, notes, ..Said::default() }.by("notation", "space")));
    // plot 3d curve (cos t, sin t, t) for t from 0 to 10
    let curve = ["plot 3d curve ", "plot the 3d curve ", "3d curve ", "plot space curve ", "space curve ", "plot the space curve ", "3d parametric plot of ", "parametric plot 3d of ", "plot curve ", "plot the curve ", "plot "].iter().find_map(|w| low.strip_prefix(w));
    if let Some((f, r)) = curve.and_then(|r| r.split_once(')').filter(|_| r.starts_with('(')).map(|(a, b)| (&a[1..], b)).filter(|(a, _)| a.matches(',').count() == 2 && !a.contains('(')).or_else(|| { let k = r.find(" for ").or_else(|| r.rfind(','))?; let a = r[..k].trim().strip_prefix('(')?.strip_suffix(')')?; Some((a, &r[k..])) })) {
        let w: Vec<&str> = r.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !matches!(*w, "" | "for" | "with" | "from" | "to" | "and" | "=" | "in" | "where")).collect();
        let (mut parts, mut d, mut at) = (vec![], 0, 0);
        for (k, c) in f.char_indices() { match c { '(' => d += 1, ')' => d -= 1, ',' if d == 0 => { parts.push(&f[at..k]); at = k + 1 } _ => {} } }
        parts.push(&f[at..]);
        let (v, a, b) = match &w[..] { [v, a, b] => (v.trim_end_matches('='), *a, *b), _ => return None };
        let e: Vec<Expr> = parts.iter().map(|p| words::math(p.trim())).collect::<Option<_>>()?;
        let (a, b) = (words::constant(a)?, words::constant(b)?);
        if e.len() != 3 || v.len() != 1 || !e.iter().all(|e| e.variables().iter().all(|x| x.is_sym(v))) { return None }
        return to(format!("ParametricPlot3D[{}, {{{v}, {a}, {b}}}]", Expr::list(e)), vec![]);
    }
    let is = |e: &Expr, n: &[&str]| { let v = e.variables(); v.len() == n.len() && n.iter().all(|n| v.iter().any(|v| v.is_sym(n))) };
    let drawn = ["surface plot of ", "surface of ", "plot the surface ", "plot surface ", "plot of the surface ", "plot3d ", "3d surface plot of ", "3d graph of "].iter().find_map(|w| low.strip_prefix(w));
    let t = drawn.or_else(|| ["plot ", "graph ", "draw ", "sketch "].iter().find_map(|w| low.strip_prefix(w))).unwrap_or(&low).trim();
    let wave = |f: &Expr| format!("Plot3D[{f}, {{x, -3, 3}}, {{y, -3, 3}}]");
    let Some((l, r)) = t.split_once('=').filter(|(l, r)| !r.contains('=') && !l.ends_with(['<', '>', '!', ':'])) else {
        // Three words of a surface and a formula in x and y
        return drawn.and_then(|t| words::math(t)).filter(|f| is(f, &["x", "y"])).and_then(|f| to(wave(&f), vec!["Drawn for x and y from -3 to 3".into()]));
    };
    if t.contains(',') || !t.contains('z') { return None }
    let (a, b) = (words::math(l.trim())?, words::math(r.trim())?);
    // Without a word for a picture, letters on both sides make an identity or an equation to be solved
    let plotted = drawn.is_some() || low.trim() != t;
    if !plotted && a.variables().iter().any(|v| b.variables().contains(v)) { return None }
    let powers = |e: &Expr| { let mut n = false; e.visit(&mut |x| { n |= x.head_name().is_some_and(|h| !matches!(h, "Plus" | "Times")) || x.args_of("Times").is_some_and(|v| v.iter().filter(|x| !x.variables().is_empty()).count() > 1); true }); n };
    if a.is_sym("z") && is(&b, &["x", "y"]) && powers(&b) { return to(wave(&b), vec!["Drawn for x and y from -3 to 3".into()]) }
    let whole = Expr::list(vec![a.clone(), b.clone()]);
    if !is(&whole, &["x", "y", "z"]) || !(powers(&a) || powers(&b)) { return None }
    // As far as the surface goes on the axes, and a little further
    let at = |n: &str, x: f64| -> Option<f64> {
        let put = |e: &Expr| ["x", "y", "z"].iter().fold(e.clone(), |e, v| e.subst_raw(&Expr::sym(v), &if *v == n { Expr::rat(quod_num::Rat::frac((x * 10.0).round() as i64, 10)) } else { Expr::int(0.into()) }));
        Some(quod_engine::numeric::real(&put(&a))? - quod_engine::numeric::real(&put(&b))?)
    };
    let mut far = 0.0f64;
    for n in ["x", "y", "z"] { let mut old = at(n, 0.0); for k in 1..=400 { let x = k as f64 / 10.0; let v = at(n, x); if let (Some(a), Some(b)) = (old, v) { if a * b <= 0.0 && a != b { far = far.max(x) } } old = v } }
    let m = if far == 0.0 { 3.0 } else { (far * 1.25).ceil() };
    to(format!("ContourPlot3D[{a} == {b}, {{x, -{m}, {m}}}, {{y, -{m}, {m}}}, {{z, -{m}, {m}}}]"), vec![format!("A surface in space, drawn for x, y and z from -{m} to {m}")])
}
/// `x^2 + y^2 <= 9 {x > 0}`
fn region(w: &mut Work, c: &T, v: &[T]) -> Option<Notation> {
    let e = w.expr(c).ok()?;
    let xy = |e: &Expr| e.variables().iter().all(|v| v.is_sym("x") || v.is_sym("y"));
    let conds: Vec<Expr> = v.iter().map(|c| w.expr(c).ok()).collect::<Option<_>>()?;
    if !xy(&e) || !conds.iter().all(xy) { return None }
    let curve = e.head_name() == Some("Equal");
    let all = Expr::call("And", [vec![e.clone()], conds.clone()].concat());
    let box_ = "{x, -10, 10}, {y, -10, 10}";
    let text = if curve { format!("ContourPlot[{e}, {box_}, RegionFunction -> Function[{{x, y}}, {}]]", if conds.len() == 1 { conds[0].clone() } else { Expr::call("And", conds) }) } else { format!("RegionPlot[{all}, {box_}]") };
    Some(Notation::To(Said { text, notes: vec!["Drawn for x and y from -10 to 10".into()], ..Said::default() }.by("notation", "braces")))
}
/// `A = (1, 2)` and `(1,2), (3,4)`: points, and never an equation with a list on one side.
fn points(lines: &[Line]) -> Option<Notation> {
    let point = |t: &T| -> Option<Vec<String>> { if let T::Group(v) = t { if matches!(v.len(), 2 | 3) { return v.iter().map(|x| words::constant(&x.text()).map(|_| x.text())).collect() } } None };
    let pair = |t: &T| matches!(t, T::Group(v) if v.len() > 1);
    let mut v: Vec<(Option<String>, &T)> = vec![];
    for l in lines {
        match l {
            Line::Set(n, t) if pair(t) => v.push((Some(n.clone()), t)),
            // A = (1,2), B = (3,4) on one line is a chain of values
            Line::Value(a) => for t in a { match t { T::Chain(c, o) if o.len() == 1 && matches!(o[0].as_str(), "=" | "==") && pair(&c[1]) => v.push((Some(letter(&c[0])?.into()), &c[1])), t if pair(t) => v.push((None, t)), _ => return None } },
            _ => return None,
        }
    }
    let (first, named) = (v.first()?, v.iter().any(|p| p.0.is_some()));
    // (1, 2) alone and letters in it are read elsewhere
    if !named && (v.len() < 2 || v.iter().any(|p| point(p.1).is_none())) { return None }
    let Some(p) = v.iter().map(|p| point(p.1)).collect::<Option<Vec<_>>>() else {
        let n = first.0.clone().unwrap_or_default();
        let l: Vec<String> = { let mut o = vec![]; unknown(first.1, &[], &mut o); o };
        return Some(Notation::Stop(format!("{n} = {} names a point, and {} {} no value here. With numbers it can be drawn, as in \"{n} = (1, 2)\".", first.1.text(), counted(&l), if l.len() == 1 { "has" } else { "have" }), Some(format!("{n} = (1, 2)"))));
    };
    let show = p.iter().map(|p| format!("({})", p.join(", "))).collect::<Vec<_>>();
    let notes: Vec<String> = v.iter().zip(&show).filter_map(|(a, s)| Some(format!("{} is the point {s}", a.0.as_ref()?))).collect();
    let text = if p.iter().all(|p| p.len() == 2) { format!("scatter plot of {}", show.join(", ")) } else if p.iter().all(|p| p.len() == 3) { format!("ListPointPlot3D[{{{}}}]", p.iter().map(|p| format!("{{{}}}", p.join(", "))).collect::<Vec<_>>().join(", ")) } else { return Some(Notation::Stop("Some of these points have two places and others three.".into(), None)) };
    Some(Notation::To(Said { text, notes, ..Said::default() }.by("notation", "points")))
}

// ---------- within a sentence ----------

/// A matrix in the notation of MATLAB within a sentence, "inverse of [1 -2; 3 4]", a range, "mean of 1:10", or a curve with
/// its range in braces, "plot y = 2x {0 < x < 3}": the same with what the other readers know.
fn in_sentence(t: &str) -> Option<(String, Vec<String>)> {
    if t.contains('\n') { return None }
    for verb in ["plot ", "graph ", "draw ", "sketch ", "graph of ", "plot of ", "show "] {
        if let Some(r) = t.get(..verb.len()).filter(|h| h.eq_ignore_ascii_case(verb)).map(|_| &t[verb.len()..]) {
            if let Some(Notation::To(s)) = tree::read(r).filter(|_| r.contains('{')).and_then(|(l, _)| drawing(&l)) { return Some((s.text, s.notes)) }
        }
    }
    if let Some((k, e)) = t.find("tf(").and_then(|k| Some((k, t[k..].find(')')? + k + 1))) {
        if let Some(f) = tree::read(&t[k..e]).and_then(|(l, _)| match &l[..] { [Line::Value(v)] if v.len() == 1 => transfer(&v[0]), _ => None }) {
            let head = t[..k].trim_end();
            return Some((format!("{}{f}{}", if head.eq_ignore_ascii_case("bode of") { "bode plot of ".into() } else if head.eq_ignore_ascii_case("nyquist of") { "nyquist plot of ".into() } else { t[..k].to_string() }, &t[e..]), vec![]));
        }
    }
    let low = t.to_lowercase();
    for (w, h) in [("mean of ", "Mean"), ("average of ", "Mean"), ("median of ", "Median"), ("std of ", "StandardDeviation"), ("standard deviation of ", "StandardDeviation"), ("variance of ", "Variance"), ("sum of ", "Total")] {
        let r = low.trim_start_matches("the ").strip_prefix(w).map(|r| r.trim_matches(['[', ']', ' ', '?']));
        let n: Option<Vec<f64>> = r.filter(|r| r.contains(':')).and_then(|r| r.split(':').map(|x| x.trim().parse::<f64>().ok()).collect());
        if let (Some(_), Some(r)) = (n.filter(|n| matches!(n.len(), 2 | 3)), r) {
            let p: Vec<&str> = r.split(':').map(str::trim).collect();
            return Some((format!("{h}[Range[{}]]", if p.len() == 3 { format!("{}, {}, {}", p[0], p[2], p[1]) } else { p.join(", ") }), vec![format!("{r} is the list of numbers from {} to {}", p[0], p[p.len() - 1])]));
        }
    }
    let (mut out, mut rest, mut any) = (String::new(), t, false);
    while let Some(k) = rest.find('[') {
        let free = k == 0 || !rest[..k].ends_with(|c: char| c.is_alphanumeric() || matches!(c, ']' | '['));
        let end = rest[k..].find(']').map(|e| k + e + 1)?;
        let part = &rest[k..end];
        let made = (free && !part[1..].contains('[')).then(|| tree::read(part)).flatten().and_then(|(l, _)| match &l[..] { [Line::Value(v)] => match &v[..] { [m @ T::Rows(r, s)] if r.len() > 1 && r.iter().all(|x| x.len() == r[0].len()) || *s && r[0].iter().any(|x| matches!(x, T::Sign(..))) => Some(if r.len() > 1 { braced(r).text() } else { m.text() }), _ => None }, _ => None });
        any |= made.is_some();
        out += &rest[..k];
        out += made.as_deref().unwrap_or(part);
        rest = &rest[end..];
    }
    any.then(|| (out + rest, vec![]))
}

#[cfg(test)]
mod tests;
