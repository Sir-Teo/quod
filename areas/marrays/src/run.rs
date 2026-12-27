//! Running a program: names, places, calls and the way through it. What stops, stops with the number of its line.
use crate::draw::Figure;
use crate::library as lib;
use crate::syntax::{Fun, Line, Program, E, S};
use crate::value::*;
use quod_area::Random;
use quod_area::Cx;
use quod_expr::Expr;
use std::collections::HashMap;
use std::rc::Rc;

pub type Names = HashMap<String, V>;
/// What a program shows, in its order.
pub enum Shown {
    Text(String),
    Chart(Expr),
}
enum Flow {
    On,
    Break,
    Continue,
    Return,
}
/// Where a value goes: into a place, into a cell, under a name.
enum Step {
    Part(Vec<At>),
    Inside(Vec<At>),
    Field(String),
}
/// One call of a function has its own names.
#[derive(Default)]
struct Frame {
    names: Names,
    given: usize,
    wanted: usize,
}
pub struct Run<'a, 'b> {
    pub cx: &'a mut Cx<'b>,
    funs: HashMap<String, Rc<Fun>>,
    pub shown: Vec<Shown>,
    pub fig: Figure,
    pub long: bool,
    pub notes: Vec<&'static str>,
    pub random: Option<Random>,
    frames: Vec<Frame>,
    line: usize,
    /// The sizes that `end` means, innermost last: the array, which place, of how many.
    ends: Vec<(Vec<usize>, usize, usize)>,
    /// The host has said no: no `try` may catch that.
    pub host: Option<quod_area::Stop>,
    size: usize,
}
const DEEP: usize = 200;
const TEXT: usize = 200_000;

fn uses_end(e: &E) -> bool {
    match e {
        E::End => true,
        E::Range(a, b, c) => uses_end(a) || b.as_ref().is_some_and(|b| uses_end(b)) || uses_end(c),
        E::Bin(_, a, b) | E::Named(a, b) => uses_end(a) || uses_end(b),
        E::Un(_, a) | E::Turn(a) | E::Field(a, _) => uses_end(a),
        E::Call(a, v) | E::Inside(a, v) => uses_end(a) || v.iter().any(uses_end),
        E::Matrix(r) | E::Cells(r) => r.iter().flatten().any(uses_end),
        _ => false,
    }
}
fn names_in(e: &E, out: &mut Vec<String>) {
    match e {
        E::Name(n) => out.push(n.clone()),
        E::Range(a, b, c) => { names_in(a, out); if let Some(b) = b { names_in(b, out) } names_in(c, out) }
        E::Bin(_, a, b) | E::Named(a, b) => { names_in(a, out); names_in(b, out) }
        E::Un(_, a) | E::Turn(a) | E::Field(a, _) => names_in(a, out),
        E::Call(a, v) | E::Inside(a, v) => { names_in(a, out); v.iter().for_each(|e| names_in(e, out)) }
        E::Matrix(r) | E::Cells(r) => r.iter().flatten().for_each(|e| names_in(e, out)),
        E::Lambda(p, b) => { let mut v = vec![]; names_in(b, &mut v); out.extend(v.into_iter().filter(|n| !p.contains(n))) }
        _ => {}
    }
}

impl<'a, 'b> Run<'a, 'b> {
    pub fn new(cx: &'a mut Cx<'b>, funs: Vec<Fun>, given: Names) -> Run<'a, 'b> {
        Run { cx, funs: funs.into_iter().map(|f| (f.name.clone(), Rc::new(f))).collect(), shown: vec![], fig: Figure::default(), long: false, notes: vec![], random: None, frames: vec![Frame { names: given, ..Frame::default() }], line: 1, ends: vec![], host: None, size: 0 }
    }
    /// The names at the end, or the line and what stopped it.
    pub fn all(&mut self, p: &Program) -> Result<Names, (usize, String)> {
        let r = self.block(&p.main);
        if let Err(s) = r { return Err((self.line, s)) }
        self.flush();
        Ok(std::mem::take(&mut self.frames[0].names))
    }
    pub fn names(&mut self) -> &mut Names { let n = self.frames.len() - 1; &mut self.frames[n].names }
    fn frame(&self) -> &Frame { &self.frames[self.frames.len() - 1] }
    pub fn given(&self) -> (usize, usize) { (self.frame().given, self.frame().wanted) }
    pub fn has(&self, n: &str) -> bool { self.frame().names.contains_key(n) }
    pub fn knows(&self, n: &str) -> bool { self.funs.contains_key(n) || lib::is(n) }
    pub fn spend(&mut self, n: usize) -> W<()> {
        match self.cx.spend(1 + n as u64 / 8) { Ok(()) => Ok(()), Err(s) => { self.host = Some(s); no("") } }
    }
    pub fn note(&mut self, s: &'static str) { if !self.notes.contains(&s) { self.notes.push(s) } }
    pub fn dice(&mut self) -> W<&mut Random> {
        if self.random.is_none() {
            match self.cx.random("marrays") { Ok(r) => self.random = Some(r), Err(s) => { self.host = Some(s); return no("") } }
            self.note("The random numbers are those of Quod. Another program draws others");
        }
        self.random.as_mut().ok_or_else(String::new)
    }
    pub fn say(&mut self, t: &str) -> W<()> {
        self.size += t.len();
        if self.size > TEXT { return no("More than 200,000 letters have been printed. Put a semicolon behind the lines whose values nobody needs") }
        if let Some(Shown::Text(s)) = self.shown.last_mut() { s.push_str(t) } else { self.shown.push(Shown::Text(t.into())) }
        Ok(())
    }
    /// The charts that are being drawn are done.
    pub fn flush(&mut self) { let f = std::mem::take(&mut self.fig); self.shown.extend(f.charts().into_iter().map(Shown::Chart)) }

    // ---------- the way through ----------

    fn block(&mut self, v: &[Line]) -> W<Flow> {
        for l in v {
            self.line = l.at;
            self.spend(8)?;
            match self.step(&l.what)? { Flow::On => {} f => return Ok(f) }
        }
        Ok(Flow::On)
    }
    fn show(&mut self, n: &str, v: &V) -> W<()> { let t = crate::text::named(n, v, self.long); self.say(&t) }
    fn step(&mut self, s: &S) -> W<Flow> {
        match s {
            S::Expr(e, show) => {
                let v = self.many(e, 0)?;
                let is_name = matches!(e, E::Name(n) if self.has(n));
                if let Some(v) = v.into_iter().next() {
                    if *show { let n = if let (E::Name(n), true) = (e, is_name) { n.clone() } else { "ans".into() }; self.show(&n, &v)? }
                    if !is_name { self.names().insert("ans".into(), v); }
                }
            }
            S::Set(to, e, show) => {
                // a(k) = [] takes away
                if let ([Some(t @ E::Call(..))], E::Matrix(r)) = (&to[..], e) { if r.is_empty() { self.assign(t, None)?; if *show { self.show_target(t)? } return Ok(Flow::On) } }
                let v = if to.len() == 1 { vec![self.eval(e)?] } else { self.many(e, to.len())? };
                if v.len() < to.iter().rposition(Option::is_some).map_or(0, |k| k + 1) { return no(format!("{} values are wanted here, and only {} come", to.len(), v.len())) }
                for (t, v) in to.iter().zip(v) { if let Some(t) = t { self.assign(t, Some(v))?; if *show { self.show_target(t)? } } }
            }
            S::Command(n, w) => { let a: Vec<V> = w.iter().map(|w| V::text(w)).collect(); lib::call(self, n, a, 0)?; }
            S::If(arms, other) => {
                for (c, b) in arms { if self.eval(c)?.holds()? { return self.block(b) } }
                return self.block(other);
            }
            S::For(n, e, b) => {
                let E::Name(n) = n else { return no("A loop needs a name") };
                // A range is not kept, so a loop to a million costs no memory
                if let E::Range(a, s, z) = e {
                    let (a, s, z) = (self.eval(a)?.scalar()?, match s { Some(s) => self.eval(s)?.scalar()?, None => 1.0 }, self.eval(z)?.scalar()?);
                    let m = steps(a, s, z)?;
                    for k in 0..m { if let Some(f) = self.turn(n, V::num(stop(a, s, z, k, m)), b)? { return Ok(f) } }
                    return Ok(Flow::On);
                }
                let v = self.eval(e)?;
                let d = v.dims();
                let (r, c) = (d[0], count(&d[1..]));
                if r == 0 { return Ok(Flow::On) }
                for k in 0..c {
                    let x = lib::part(&v, &[At::All, At::These(vec![k], vec![1, 1])])?;
                    if let Some(f) = self.turn(n, x, b)? { return Ok(f) }
                }
            }
            S::While(c, b) => while { self.spend(8)?; self.eval(c)?.holds()? } { match self.block(b)? { Flow::Break => break, Flow::Return => return Ok(Flow::Return), _ => {} } },
            S::Until(b, c) => loop {
                match self.block(b)? { Flow::Break => break, Flow::Return => return Ok(Flow::Return), _ => {} }
                self.spend(8)?;
                if self.eval(c)?.holds()? { break }
            },
            S::Switch(x, arms, other) => {
                let x = self.eval(x)?;
                for (c, b) in arms {
                    let c = self.eval(c)?;
                    let hit = |c: &V| if x.is_text() || c.is_text() { same(&x, c) && x.is_text() == c.is_text() } else { matches!((x.scalar(), c.scalar()), (Ok(a), Ok(b)) if a == b) };
                    if if let V::Cell(_, v) = &c { v.iter().any(hit) } else { hit(&c) } { return self.block(b) }
                }
                return self.block(other);
            }
            S::Try(a, n, b) => {
                let (deep, ends) = (self.frames.len(), self.ends.len());
                match self.block(a) {
                    Err(s) if self.host.is_none() => {
                        self.frames.truncate(deep);
                        self.ends.truncate(ends);
                        if let Some(n) = n { self.names().insert(n.clone(), V::Struct(vec![("message".into(), V::text(&s)), ("identifier".into(), V::text(""))])); }
                        return self.block(b);
                    }
                    r => return r,
                }
            }
            S::Break => return Ok(Flow::Break),
            S::Continue => return Ok(Flow::Continue),
            S::Return => return Ok(Flow::Return),
        }
        Ok(Flow::On)
    }
    /// One turn of a loop; what comes back ends it.
    fn turn(&mut self, n: &str, x: V, b: &[Line]) -> W<Option<Flow>> {
        self.names().insert(n.into(), x);
        self.spend(8)?;
        Ok(match self.block(b)? { Flow::Break => Some(Flow::On), Flow::Return => Some(Flow::Return), _ => None })
    }
    fn show_target(&mut self, t: &E) -> W<()> {
        let mut t = t;
        while let E::Call(a, _) | E::Inside(a, _) | E::Field(a, _) | E::Named(a, _) = t { t = a }
        let E::Name(n) = t else { return Ok(()) };
        let Some(v) = self.frame().names.get(n).cloned() else { return Ok(()) };
        self.show(n, &v)
    }

    // ---------- giving a value ----------

    fn assign(&mut self, t: &E, v: Option<V>) -> W<()> {
        let mut path: Vec<&E> = vec![t];
        while let E::Call(a, _) | E::Inside(a, _) | E::Field(a, _) | E::Named(a, _) = path[path.len() - 1] { path.push(a) }
        let Some(E::Name(n)) = path.pop() else { return no("Only a name or a part of it can get a value") };
        let mut steps = vec![];
        for e in path.iter().rev() {
            steps.push(match e {
                E::Field(_, n) => Step::Field(n.clone()),
                E::Named(_, n) => Step::Field(self.eval(n)?.string()?),
                E::Call(b, a) | E::Inside(b, a) => {
                    // Only `end` has to know how large the thing is now
                    let d = if a.iter().any(uses_end) { if let E::Name(n) = &**b { self.frame().names.get(n).map_or(vec![0, 0], V::dims) } else { self.eval(b).map_or(vec![0, 0], |v| v.dims()) } } else { vec![0, 0] };
                    let at = self.at(a, &d)?;
                    if matches!(e, E::Call(..)) { Step::Part(at) } else { Step::Inside(at) }
                }
                _ => return no("Only a name or a part of it can get a value"),
            });
        }
        if let Some(v) = &v { self.spend(v.weight())? }
        let fresh = !self.has(n);
        if fresh && v.is_none() { return no(format!("{n} has no value yet")) }
        // A letter that is written over has not to be looked at
        let mut x = self.names().remove(n).unwrap_or_else(|| V::Arr(Arr::new(Class::Double, vec![0, 0], vec![])));
        let r = set(&mut x, &steps, v);
        if !(fresh && r.is_err()) { self.names().insert(n.clone(), x); }
        r
    }
    fn at(&mut self, a: &[E], d: &[usize]) -> W<Vec<At>> {
        let mut v = vec![];
        for (k, e) in a.iter().enumerate() {
            if matches!(e, E::All) { v.push(At::All); continue }
            self.ends.push((d.to_vec(), k, a.len()));
            let r = self.many(e, 1);
            self.ends.pop();
            for x in r? { v.push(if x.is_text() && x.string().is_ok_and(|s| s == ":") { At::All } else { At::of(&x)? }) }
        }
        Ok(v)
    }

    // ---------- values ----------

    pub fn eval(&mut self, e: &E) -> W<V> {
        match self.many(e, 1)?.into_iter().next() { Some(v) => Ok(v), None => no("This gives no value") }
    }
    fn args(&mut self, a: &[E]) -> W<Vec<V>> {
        let mut v = vec![];
        for e in a { if matches!(e, E::All) { v.push(V::text(":")) } else { v.extend(self.many(e, 1)?) } }
        Ok(v)
    }
    /// All values of an expression: `c{:}` has many, a call as many as are wanted.
    fn many(&mut self, e: &E, want: usize) -> W<Vec<V>> {
        self.spend(1)?;
        Ok(vec![match e {
            E::Num(x) => V::num(*x),
            E::Text(t, two) => { let mut a = Arr::text(t); a.two = *two; V::Arr(a) }
            E::All => V::text(":"),
            E::End => {
                let Some((d, k, n)) = self.ends.last() else { return no("end stands here for nothing") };
                V::num(folded(d, *n)[*k] as f64)
            }
            E::Name(n) => {
                if let Some(v) = self.frame().names.get(n) { let v = v.clone(); self.spend(v.weight())?; return Ok(vec![v]) }
                return self.call(n, vec![], want);
            }
            E::Range(a, s, b) => {
                let (x, y) = (self.eval(a)?, self.eval(b)?);
                let s = match s { Some(s) => Some(self.eval(s)?), None => None };
                let class = [Some(&x), s.as_ref(), Some(&y)].into_iter().flatten().try_fold(Class::Double, |c, v| Ok::<_, String>(match (c, v.arr()?.class) { (_, k @ Class::Int(..)) => k, (c, _) => c }))?;
                let s = match s { Some(s) => s.scalar()?, None => 1.0 };
                let (x, y) = (x.scalar()?, y.scalar()?);
                let n = steps(x, s, y)?;
                self.spend(n)?;
                V::Arr(Arr::new(class, vec![1, n], (0..n).map(|k| stop(x, s, y, k, n)).collect()))
            }
            E::Bin(o, a, b) if matches!(*o, "&&" | "||") => {
                let x = self.eval(a)?.holds()?;
                V::truth(if *o == "&&" { x && self.eval(b)?.holds()? } else { x || self.eval(b)?.holds()? })
            }
            E::Bin(o, a, b) => { let (x, y) = (self.eval(a)?, self.eval(b)?); lib::binary(self, o, &x, &y)? }
            E::Un(o, a) => {
                let x = self.eval(a)?;
                let a = x.arr()?;
                self.spend(a.v.len())?;
                V::Arr(match *o {
                    "-" => { let c = if matches!(a.class, Class::Char | Class::Logical) { Class::Double } else { a.class }; let mut r = a.map(|x| c.keep(-x)); r.class = c; r.two = false; r }
                    "+" => { let mut r = a.clone(); if matches!(a.class, Class::Char | Class::Logical) { r.class = Class::Double } r }
                    _ => { if a.v.iter().any(|x| x.is_nan()) { return no("NaN is neither true nor false") } let mut r = a.map(|x| (x == 0.0) as u8 as f64); r.class = Class::Logical; r.two = false; r }
                })
            }
            E::Turn(a) => {
                let x = self.eval(a)?;
                if x.dims().len() > 2 { return no("Only a matrix can be turned with '") }
                match x { V::Arr(a) => V::Arr(a.turned()), V::Cell(d, v) => { let i = Arr::new(Class::Double, d.clone(), (0..v.len()).map(|k| k as f64).collect()).turned(); V::Cell(i.dims, i.v.iter().map(|k| v[*k as usize].clone()).collect()) } o => o }
            }
            E::Matrix(rows) => self.matrix(rows)?,
            E::Cells(rows) => {
                let mut all: Vec<(usize, Vec<V>)> = vec![];
                for r in rows {
                    let mut row = vec![];
                    for e in r { row.extend(self.many(e, 1)?) }
                    if let Some(f) = all.first() { if f.0 != row.len() { return no("The rows in the braces are not equally long") } }
                    all.push((row.len(), row));
                }
                let (r, c) = (all.len(), all.first().map_or(0, |a| a.0));
                if c == 0 { V::Cell(vec![0, 0], vec![]) } else { V::Cell(vec![r, c], (0..r * c).map(|k| all[k % r].1[k / r].clone()).collect()) }
            }
            E::Lambda(p, b) => {
                let mut n = vec![];
                names_in(b, &mut n);
                n.sort();
                n.dedup();
                let kept = n.into_iter().filter(|n| !p.contains(n)).filter_map(|n| { let v = self.frame().names.get(&n)?.clone(); Some((n, v)) }).collect();
                V::Fun(Rc::new(Func::Made(p.clone(), (**b).clone(), kept)))
            }
            E::Handle(n) => { if !self.knows(n) { return self.unknown(n) } V::Fun(Rc::new(Func::Named(n.clone()))) }
            E::Call(f, a) => {
                if let E::Name(n) = &**f {
                    if !self.has(n) { let a = self.args(a)?; return self.call(n, a, want) }
                    let d = self.frame().names[n].dims();
                    if let V::Fun(f) = &self.frame().names[n] { let f = f.clone(); let a = self.args(a)?; return self.apply(&f, a, want) }
                    let at = self.at(a, &d)?;
                    let (r, w) = { let x = &self.frame().names[n]; let r = if at.is_empty() { x.clone() } else { lib::part(x, &at).map_err(|s| format!("{n}: {s}"))? }; let w = r.weight(); (r, w) };
                    self.spend(w)?;
                    return Ok(vec![r]);
                }
                let x = self.eval(f)?;
                if let V::Fun(f) = &x { let a = self.args(a)?; return self.apply(f, a, want) }
                let at = self.at(a, &x.dims())?;
                if at.is_empty() { x } else { lib::part(&x, &at)? }
            }
            E::Inside(c, a) => {
                let x = self.eval(c)?;
                let V::Cell(d, v) = &x else { return no(format!("Braces take something out of a cell, and this is a {}", x.class())) };
                let at = self.at(a, d)?;
                let (p, _) = places(d, &at)?;
                return Ok(p.into_iter().map(|i| v[i].clone()).collect());
            }
            E::Field(s, n) => { let x = self.eval(s)?; field(&x, n)? }
            E::Named(s, n) => { let x = self.eval(s)?; let n = self.eval(n)?.string()?; field(&x, &n)? }
        }])
    }
    fn matrix(&mut self, rows: &[Vec<E>]) -> W<V> {
        let mut out: Vec<V> = vec![];
        for r in rows {
            let mut row = vec![];
            for e in r { row.extend(self.many(e, 1)?) }
            out.push(lib::beside(1, row)?);
        }
        let n = out.iter().map(V::weight).sum();
        self.spend(n)?;
        if n > crate::MOST { return no(crate::BIG) }
        // Rows of letters have to be equally long
        if out.len() > 1 && out.iter().all(V::is_text) && out.iter().any(|v| v.dims()[1] != out[0].dims()[1]) { return no("Texts below each other have to be equally long. Put them into a cell: {'one'; 'three'}") }
        lib::beside(0, out)
    }

    // ---------- calls ----------

    fn unknown<X>(&self, n: &str) -> W<X> {
        no(if let Some(why) = lib::missing(n) { format!("The function {n} is not here yet: {why}") } else { format!("{n} is no name that has a value, and no function that is here yet") })
    }
    pub fn call(&mut self, n: &str, a: Vec<V>, want: usize) -> W<Vec<V>> {
        if let Some(f) = self.funs.get(n).cloned() { return self.own(&f, a, want) }
        if !lib::is(n) { return self.unknown(n) }
        self.spend(a.iter().map(V::weight).sum::<usize>())?;
        let r = lib::call(self, n, a, want).map_err(|s| if s.is_empty() || matches!(n, "error" | "assert") { s } else { format!("{n}: {s}") })?;
        self.spend(r.iter().map(V::weight).sum::<usize>())?;
        Ok(r)
    }
    fn own(&mut self, f: &Fun, a: Vec<V>, want: usize) -> W<Vec<V>> {
        let rest = f.takes.last().is_some_and(|n| n == "varargin");
        if a.len() > f.takes.len() && !rest { return no(format!("{} takes {} values, and {} are given", f.name, f.takes.len(), a.len())) }
        if self.frames.len() > DEEP { return no(format!("{} calls itself more than {DEEP} times inside one another", f.name)) }
        let mut names = Names::new();
        let given = a.len();
        let mut a = a.into_iter();
        for n in &f.takes { if n == "varargin" && rest { let v: Vec<V> = a.by_ref().collect(); names.insert(n.clone(), V::Cell(vec![!v.is_empty() as usize, v.len()], v)); } else if let Some(v) = a.next() { names.insert(n.clone(), v); } }
        self.frames.push(Frame { names, given, wanted: want });
        let line = self.line;
        // `end` means nothing of the caller inside
        let ends = std::mem::take(&mut self.ends);
        self.block(&f.body)?;
        self.ends = ends;
        self.line = line;
        let mut names = self.frames.pop().map(|f| f.names).unwrap_or_default();
        let mut out = vec![];
        for (k, g) in f.gives.iter().enumerate() {
            if k >= want.max(1) { break }
            if g == "varargout" { if let Some(V::Cell(_, v)) = names.remove(g) { out.extend(v) } break }
            match names.remove(g) { Some(v) => out.push(v), None if k < want => return no(format!("{} ends without a value for {g}", f.name)), None => break }
        }
        Ok(out)
    }
    pub fn apply(&mut self, f: &Func, a: Vec<V>, want: usize) -> W<Vec<V>> {
        match f {
            Func::Named(n) => self.call(n, a, want),
            Func::Made(p, b, kept) => {
                let rest = p.last().is_some_and(|n| n == "varargin");
                if a.len() > p.len() && !rest { return no(format!("The function takes {} values, and {} are given", p.len(), a.len())) }
                if self.frames.len() > DEEP { return no(format!("Functions call each other more than {DEEP} times")) }
                let mut names: Names = kept.iter().cloned().collect();
                let given = a.len();
                let mut a = a.into_iter();
                for n in p { if n == "varargin" { let v: Vec<V> = a.by_ref().collect(); names.insert(n.clone(), V::Cell(vec![1, v.len()], v)); } else if let Some(v) = a.next() { names.insert(n.clone(), v); } }
                self.frames.push(Frame { names, given, wanted: want });
                let ends = std::mem::take(&mut self.ends);
                let r = self.many(b, want);
                self.ends = ends;
                if r.is_ok() || self.host.is_some() { self.frames.pop(); }
                r
            }
        }
    }
    /// A function given by its handle or its name.
    pub fn use_fun(&mut self, f: &V, a: Vec<V>, want: usize) -> W<Vec<V>> {
        match f { V::Fun(f) => { let f = f.clone(); self.apply(&f, a, want) } o => { let n = o.string().map_err(|_| "A function is needed here, such as @sin or @(x) x + 1".to_string())?; self.call(&n, a, want) } }
    }
    /// With one number in and one number out.
    pub fn number(&mut self, f: &V, x: f64) -> W<f64> {
        match self.use_fun(f, vec![V::num(x)], 1)?.first() { Some(v) => v.scalar(), None => no("The function gives no value") }
    }
}
/// How many steps from a to b; a hair beyond the end counts as the end.
fn steps(a: f64, s: f64, b: f64) -> W<usize> {
    if a.is_nan() || s.is_nan() || b.is_nan() { return no("A range cannot have NaN in it") }
    if s == 0.0 || (b - a) * s < 0.0 { return Ok(0) }
    let n = ((b - a) / s * (1.0 + 2.0 * f64::EPSILON) + 1e-10).floor() + 1.0;
    if n > crate::MOST as f64 { return no(crate::BIG) }
    Ok(n as usize)
}
/// Place k of the n in a range. The last one is the end itself, and not 0.30000000000000004 in 0:0.1:0.3.
fn stop(a: f64, s: f64, b: f64, k: usize, n: usize) -> f64 {
    let x = a + k as f64 * s;
    if k + 1 == n && (x - b).abs() < 1e-9 * s.abs() { b } else { x }
}
fn field(s: &V, n: &str) -> W<V> {
    let V::Struct(v) = s else { return no(format!("A point takes something out of a structure, and this is a {}", s.class())) };
    match v.iter().find(|f| f.0 == n) { Some(f) => Ok(f.1.clone()), None => no(format!("There is no {n} in it. There is {}", v.iter().map(|f| &f.0[..]).collect::<Vec<_>>().join(", "))) }
}
fn nothing(v: &V) -> bool { matches!(v, V::Arr(a) if a.v.is_empty()) }
fn set(t: &mut V, steps: &[Step], val: Option<V>) -> W<()> {
    let Some((step, rest)) = steps.split_first() else { if let Some(v) = val { *t = v } return Ok(()) };
    match step {
        Step::Field(n) => {
            if nothing(t) { *t = V::Struct(vec![]) }
            let V::Struct(v) = t else { return no(format!("A point gives a value to a part of a structure, and this is a {}", t.class())) };
            let k = match v.iter().position(|f| f.0 == *n) { Some(k) => k, None => { v.push((n.clone(), V::Arr(Arr::new(Class::Double, vec![0, 0], vec![])))); v.len() - 1 } };
            set(&mut v[k].1, rest, val)
        }
        Step::Part(at) if !rest.is_empty() || matches!(t, V::Struct(_)) || matches!(val, Some(V::Struct(_))) => {
            let one = at.iter().all(|a| matches!(a, At::These(p, _) if p[..] == [0]));
            if one && (nothing(t) || matches!(t, V::Struct(_))) { return set(t, rest, val) }
            no("Lists of structures are not here yet, only single ones. Put them into a cell: c{2}.name = 'Ann'")
        }
        Step::Part(at) => {
            let Some(v) = val else { return match t { V::Arr(a) => cut(&mut a.dims, &mut a.v, at), V::Cell(d, v) => cut(d, v, at), o => no(format!("Nothing can be taken out of a {}", o.class())) } };
            if let V::Cell(nd, nv) = &v {
                if nothing(t) { *t = V::Cell(vec![0, 0], vec![]) }
                let V::Cell(d, c) = t else { return no("A cell does not fit into an array of numbers") };
                return put(d, c, at, nd, nv, &V::Arr(Arr::new(Class::Double, vec![0, 0], vec![])));
            }
            if let V::Cell(d, c) = t { return put(d, c, at, &[1, 1], &[v], &V::Arr(Arr::new(Class::Double, vec![0, 0], vec![]))) }
            let V::Arr(a) = t else { return no(format!("A part of a {} cannot get a value like this", t.class())) };
            let v = v.arr()?.clone();
            if a.v.is_empty() && a.class == Class::Double { a.class = v.class }
            if matches!(v.class, Class::Int(..)) && matches!(a.class, Class::Double | Class::Single | Class::Char) || matches!((a.class, v.class), (Class::Int(..), Class::Int(..)) if a.class != v.class) { return no(format!("A value of the class {} goes into an array of the class {}. Convert one of them first", v.class.name(), a.class.name())) }
            if a.class == Class::Logical && v.class != Class::Logical { if v.v.iter().any(|x| x.is_nan()) { return no("NaN is neither true nor false") } let w = v.map(|x| (x != 0.0) as u8 as f64); return put(&mut a.dims, &mut a.v, at, &w.dims, &w.v, &0.0) }
            let v = v.with(a.class);
            put(&mut a.dims, &mut a.v, at, &v.dims, &v.v, &0.0)
        }
        Step::Inside(at) => {
            if nothing(t) { *t = V::Cell(vec![0, 0], vec![]) }
            let V::Cell(d, c) = t else { return no(format!("Braces put something into a cell, and this is a {}", t.class())) };
            let empty = V::Arr(Arr::new(Class::Double, vec![0, 0], vec![]));
            let old = if rest.is_empty() { None } else { places(d, at).ok().and_then(|(p, _)| if let [i] = p[..] { Some(std::mem::replace(&mut c[i], empty.clone())) } else { None }) };
            let mut x = old.unwrap_or_else(|| empty.clone());
            // c{2} = [] puts an empty array there
            set(&mut x, rest, Some(val.unwrap_or_else(|| empty.clone())))?;
            put(d, c, at, &[1, 1], &[x], &empty)
        }
    }
}
