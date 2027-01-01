//! The one place where areas and the kernel meet: every signature of a name stands behind one function of the kernel.
use crate::index::{Call, Part};
use crate::table::{put, Bad, Chosen, Does, Fit, Form, KindRow, Param, Table};
use crate::{claims, solve, World};
use quod_area::{self as area, fold, unit, Host, No};
use quod_expr::{sym, Expr, Got, Source, Wish};
use quod_kernel::{attr, Basis, Body, Cx, Found, Function, Kind, Out, Package, Registry, Said, Step, Stop};
use std::cell::RefCell;
use std::sync::Arc;

/// Changes a result on purpose, so that the gate can see whether anyone notices.
pub struct Tamper {
    /// The place of the entry in the table; all others are left alone.
    pub form: usize,
    pub how: Arc<dyn Fn(&[Expr], &Expr) -> Expr + Send + Sync>,
}

fn basis(b: area::Basis) -> Basis {
    match b {
        area::Basis::Unchecked => Basis::Unchecked,
        area::Basis::Machine => Basis::Machine,
        area::Basis::Sampled => Basis::Sampled,
        area::Basis::Sourced => Basis::Sourced,
        area::Basis::Certified => Basis::Certified,
        // The checker does not know the rules of an area.
        area::Basis::Exact => Basis::Taught,
    }
}
/// What an entry may claim: what no person but its author has read is at most tried at some places.
pub(crate) fn granted(f: &Form, b: area::Basis) -> Basis {
    basis(if f.reviewed { b } else { b.min(area::Basis::Sampled) })
}
/// Names went into the table and nothing was worked out: no formula stands behind it that somebody would have to read. The entry
/// says so itself, or its kinds tell: an amount is a quantity, a broken number, a bare number that has no default, or a text that
/// begins with one (`200 g of banana`).
fn looked_up(t: &Table, f: &Form, args: &[Expr]) -> bool {
    let amount = |p: &Param, a: &Expr| {
        let bare = matches!(t.kinds[p.kind].name, "Integer" | "Number" | "Real") && p.default.is_none();
        p.default.as_ref() != Some(a) && a.any(&mut |e| e.head_name() == Some("Quantity") || e.as_real().is_some() || e.as_rat().is_some() && (bare || e.as_i64().is_none()) || e.as_str().is_some_and(weighed))
    };
    f.entry.looks != Some(false) && (f.entry.looks == Some(true) || f.params.iter().zip(args).all(|(p, a)| !amount(p, a)))
}
fn weighed(s: &str) -> bool {
    s.split_once(' ').is_some_and(|(n, _)| n.trim_end_matches(char::is_alphabetic).parse::<f64>().is_ok())
}
/// A definition that only hands its words on to another function is as good as what that one says.
fn passes_on(e: &Expr) -> bool {
    !e.any(&mut |t| matches!(t.head_name(), Some("Plus" | "Times" | "Power" | "Sqrt" | "Divide" | "Subtract")))
}
/// How the case is taken belongs to the result, not to the page: every door has to say it.
pub(crate) fn inside_note(cx: &mut Cx, f: &Form) {
    if !f.entry.taken.is_empty() {
        cx.note(f.entry.taken);
    }
}
/// The kernel as an area sees it.
struct Of<'a, 'k> {
    cx: &'a mut Cx<'k>,
    /// What the kernel said when it stopped the call.
    stop: RefCell<Option<Stop>>,
    world: &'a dyn World,
    form: &'a Form,
    table: &'a Table,
}
impl Of<'_, '_> {
    fn said(&self, s: &area::Say) -> String {
        s.text(&|e| self.table.say(e))
    }
    fn keep<T>(&self, r: Result<T, Stop>) -> area::R<T> {
        r.map_err(|s| {
            *self.stop.borrow_mut() = Some(s);
            area::Stop::raised()
        })
    }
}
impl Host for Of<'_, '_> {
    fn value(&mut self, e: &Expr) -> area::R<Expr> {
        let r = self.cx.value(e);
        self.keep(r)
    }
    fn decide(&mut self, e: &Expr) -> Option<bool> {
        self.cx.decide(e)
    }
    fn need(&mut self, pred: Expr) -> area::R<()> {
        let r = self.cx.need(pred);
        self.keep(r)
    }
    fn rests_on(&mut self, b: area::Basis) {
        self.cx.rests_on(granted(self.form, b))
    }
    fn source(&mut self, s: Arc<Source>) {
        self.cx.source(s)
    }
    fn note(&mut self, s: area::Say) {
        self.cx.note(self.said(&s))
    }
    fn fresh(&mut self) -> area::R<Expr> {
        let r = self.cx.fresh();
        self.keep(r).map(|k| Expr::str(k.to_string()))
    }
    fn spend(&self, units: u64) -> area::R<()> {
        self.keep(self.cx.spend(units))
    }
    fn room(&self, bytes: u64) -> area::R<quod_num::work::Reserved> {
        self.keep(self.cx.reserve(bytes))
    }
    fn refuse(&self, why: No, s: area::Say) -> area::Stop {
        let kind = match why { No::Input => Kind::Input, No::Unsupported => Kind::Unsupported, No::Undefined => Kind::Undefined };
        *self.stop.borrow_mut() = self.cx.refuse::<()>(kind, self.said(&s)).err();
        area::Stop::raised()
    }
    fn svg(&mut self, e: &Expr) -> area::R<String> {
        self.spend(1_000_000)?;
        match crate::draw::file(e, &|e| self.table.say(e)) {
            Some(t) => Ok(t),
            None => self.world.svg(e).map_err(|m| self.refuse(No::Unsupported, area::Say::raw(m))),
        }
    }
    fn certify(&mut self, e: &Expr) -> area::R<Expr> {
        self.spend(5_000_000)?;
        self.world.certify(e).map_err(|m| self.refuse(No::Undefined, area::Say::raw(m)))
    }
    fn incomplete(&mut self) {
        self.cx.incomplete()
    }
    fn under(&self, v: Expr, conditions: Vec<Expr>) -> Expr {
        self.cx.under(v, conditions)
    }
    fn needs(&mut self, from: &Expr, kept: &[Expr]) -> area::R<()> {
        let r = self.cx.needs(from, kept);
        self.keep(r)
    }
    fn attempt(&mut self, e: &Expr, units: u64) -> area::R<Result<Expr, area::Say>> {
        let r = self.cx.attempt(e, units);
        self.keep(r).map(|r| r.map_err(|m| area::Say::raw(m.text)))
    }
    fn quietly(&mut self, e: &Expr, units: u64) -> area::R<Option<Expr>> {
        let r = self.cx.quietly(e, units);
        self.keep(r)
    }
    fn compile(&self, es: &[Expr], vars: &[Expr]) -> Result<area::Program, Expr> {
        self.cx.compile(es, vars)
    }
    fn explains(&self) -> bool {
        self.cx.explains()
    }
    fn line(&mut self, l: area::Line) {
        self.cx.step(line(l))
    }
    fn rule(&self, name: &str) -> Option<(&'static str, &'static str)> {
        self.table.rule(name).map(|e| (e.usage, e.hint))
    }
    fn solve(&mut self, m: &Expr, units: u64) -> area::R<area::Solved> {
        let r = crate::model::solve(self.cx, self.table, m, units);
        self.keep(r)
    }
    fn seed(&mut self) -> area::R<(u64, u64)> {
        let seed = self.world.seed();
        self.cx.note(format!("The random numbers are those of the seed {seed}"));
        let r = self.cx.fresh();
        self.keep(r).map(|k| (seed, k as u64))
    }
    fn drafts(&self) -> bool {
        self.cx.drafts()
    }
    fn reach(&mut self, w: Wish) -> area::R<Got> {
        // The kernel has to know beforehand which calls do more than give a value
        if !self.form.entry.acts {
            return Err(self.refuse(No::Unsupported, area::Say::raw(w.refused(&format!("and {} is not marked as something that does", self.form.name)))));
        }
        let r = self.cx.reach(&w);
        self.keep(r)
    }
}
/// What falls away and what has to hold are gaps of the sentence: first the ones, then the others.
fn line(l: area::Line) -> Step {
    let mut s = l.drops.into_iter().chain(l.needs).fold(Step::new(l.rule, l.from, l.to), Step::with);
    s.inner = l.inside.into_iter().map(line).collect();
    s
}
struct Choice {
    name: &'static str,
    table: Arc<Table>,
    world: Arc<dyn World>,
    tamper: Option<Arc<Tamper>>,
    searches: bool,
    /// Has one of its forms a variable of its own? Then the arguments arrive as they were typed.
    binding: bool,
    entry: usize,
}
/// Nobody reads five hundred numbers in a sentence.
fn short(s: String) -> String {
    if s.chars().count() > 120 { s.chars().take(100).chain(" ...".chars()).collect() } else { s }
}
type R = Result<Said, Stop>;
fn out(o: Out) -> R {
    Ok(Said::Out(o))
}
impl Body for Choice {
    fn usage(&self) -> &'static str {
        self.table.entry(self.entry).1.usage
    }
    fn searches(&self) -> bool {
        self.searches
    }
    /// `apply` made the proof from the claim of the entry with exactly this value in it.
    fn answers(&self, _: &[Expr], _: &Expr, _: &Expr) -> bool {
        true
    }
    fn binds(&self, args: &[Expr]) -> Vec<Expr> {
        let forms = self.table.named(self.name).map(|k| self.table.at(k));
        forms.filter_map(|f| bound(f, args.get(f.prefix.len()..)?)).flat_map(|x| [away(&x), x]).collect()
    }
    fn call(&self, cx: &mut Cx, args: &[Expr]) -> R {
        let t = &*self.table;
        let mut forms = t.named(self.name).map(|k| t.at(k)).peekable();
        if let Some(f) = forms.peek().copied().filter(|_| forms.all(|f| matches!(f.does, Does::Planned))) {
            return self.apply(cx, f, args, &|e| e);
        }
        // The variable of a search may have a value in this session. Such a call arrives as it was typed; the search gets
        // another name for the variable, and the answer the old one.
        let mut other = None;
        let ready;
        let args = if let Some(x) = self.binds(args).pop() {
            if cx.value(&x)? != x {
                other = Some((away(&x), x));
            }
            ready = args.iter().map(|a| cx.value(&other.as_ref().map_or(a.clone(), |(y, x)| a.subst_raw(x, y)))).collect::<Result<Vec<_>, _>>()?;
            &ready
        } else if self.binding {
            ready = args.iter().map(|a| cx.value(a)).collect::<Result<Vec<_>, _>>()?;
            &ready
        } else {
            args
        };
        let back = |e: Expr| other.as_ref().map_or(e.clone(), |(y, x)| e.subst_raw(y, x));
        // Where today is left out it is the day that the session knows. Kinds look at days and not at the name "Today"
        let clock = |e: &Expr| e.any(&mut |e| matches!(e.args_of("DateObject"), Some([n]) if n.as_str().is_some()));
        let left_out = |a: &Expr, p: &crate::table::Param| p.default.as_ref() == Some(a) && clock(a) && !args.contains(a);
        let dated;
        let args = match t.named(self.name).map(|k| t.at(k)).filter_map(|f| Some((f, f.given(args)?))).find(|(f, all)| all.iter().zip(&f.params).all(|(a, p)| left_out(a, p) || t.fit(a, p.kind) != Fit::No)).filter(|(f, all)| !f.constant && all.iter().zip(&f.params).any(|(a, p)| left_out(a, p))) {
            Some((f, all)) => {
                // Without a clock the call goes on as it stands, and what else is wrong with it is said first
                let all = all.into_iter().zip(&f.params).map(|(a, p)| if p.default.as_ref() == Some(&a) { cx.value(&a) } else { Ok(a) }).collect::<Result<Vec<_>, _>>();
                dated = all.map_or(args.to_vec(), |all| f.call(all).args().to_vec());
                &dated[..]
            }
            None => args,
        };
        match t.choose(self.name, args) {
            Chosen::Form(f, all) => {
                for (p, text) in f.valid() {
                    let p = put(p, &f.params.iter().map(|p| p.name).collect::<Vec<_>>(), &all);
                    match cx.decide(&p) {
                        Some(true) => {}
                        None if !cx.value(&p)?.is_sym("False") => cx.need(back(p))?,
                        _ => return cx.refuse(Kind::Undefined, format!("This is defined only where {text}")),
                    }
                }
                let r = match self.apply(cx, f, &all, &back)? {
                    r if other.is_none() => r,
                    Said::Out(Out::Done(v)) => Said::Out(Out::Done(back(v))),
                    Said::Out(Out::Eval(v)) => Said::Out(Out::Eval(back(v))),
                    // The claim of the checker is about the other name, so it cannot stand in the record. It is still so.
                    Said::Found(Found::Proved(v, _)) => Said::Found(Found::Weak(back(v), granted(f, area::Basis::Certified))),
                    Said::Found(Found::Weak(v, b)) => Said::Found(Found::Weak(back(v), b)),
                    Said::Found(Found::Again(v)) => Said::Found(Found::Again(back(v))),
                    r => r,
                };
                let Some(tamper) = self.tamper.as_ref().filter(|w| std::ptr::eq(t.at(w.form), f)) else { return Ok(r) };
                let v = match r {
                    Said::Out(Out::Done(v)) => v,
                    Said::Out(Out::Eval(v)) | Said::Found(Found::Weak(v, _) | Found::Proved(v, _)) => cx.value(&v)?,
                    // A value of the kind with this name stands for itself
                    Said::Out(Out::Same) if t.kind(self.name).is_ok() => Expr::call(self.name, all.clone()),
                    r => return Ok(r),
                };
                let w = (tamper.how)(&all, &v);
                out(if w.args_of(self.name) == Some(&all[..]) { Out::Same } else { Out::Done(w) })
            }
            Chosen::Wrong(f, k, a) => {
                let kind = &t.kinds[f.params[k].kind];
                // "lowpass" is "low pass" for people as well, and {Sin[1], Sin[2]} are numbers as soon as they are worked out
                let other = match a.as_str() {
                    Some(s) => kind.def.read.and_then(|read| read(s)),
                    None if a.is_list() && a.len() > 0 && a.variables().is_empty() => Some(cx.value(&Expr::fn1(sym::N, a.clone()))?),
                    None => None,
                };
                if let Some(b) = other.filter(|b| *b != a) {
                    let again: Vec<Expr> = args.iter().map(|x| if *x == a { b.clone() } else { x.clone() }).collect();
                    if matches!(t.choose(self.name, &again), Chosen::Form(..)) {
                        return out(Out::Eval(Expr::call(self.name, again)));
                    }
                }
                let such = kind.def.samples.first().map(|s| format!(", such as {}", s.1)).or(kind.facts.as_ref().and_then(|r| Some(format!(", such as Entity[\"{}\", \"{}\"]", kind.name, r.rows().rows.first()?[0])))).unwrap_or_default();
                cx.refuse(Kind::Input, format!("{} needs {}{such}, and got {}", self.name, t.describe(f.params[k].kind), short(t.say(&a))))
            }
            _ => out(Out::Same),
        }
    }
}
/// The variable that a search is about: `x`, or the first of `{x, 0, 1}`.
fn bound(f: &Form, args: &[Expr]) -> Option<Expr> {
    let a = args.get(f.params.iter().position(|p| p.name == f.entry.binds)?)?;
    (if a.is_list() { a.at(0)? } else { a.clone() }).as_sym().map(Expr::symbol)
}
fn away(x: &Expr) -> Expr {
    Expr::sym(&format!("{x}$"))
}
impl Choice {
    fn apply(&self, cx: &mut Cx, f: &Form, args: &[Expr], back: &dyn Fn(Expr) -> Expr) -> R {
        let t = &*self.table;
        if let Does::Column(k, _) | Does::Rows(k) | Does::Top(k, ..) | Does::Where(k, ..) = &f.does {
            if let Some(m) = t.kinds[*k].facts.as_ref().and_then(|f| f.rows().fault.as_ref()) {
                return cx.refuse(Kind::Unsupported, format!("The table of {} cannot be read: {m}", many(t, *k)));
            }
        }
        let names = || f.params.iter().map(|p| p.name).collect::<Vec<_>>();
        match &f.does {
            Does::Known => out(Out::Same),
            Does::Planned if !f.off.is_empty() => cx.refuse(Kind::Unsupported, f.waits()),
            // What will not come says what is there instead
            Does::Planned if f.usage.starts_with("not offered") => cx.refuse(Kind::Unsupported, format!("This is {}", f.usage)),
            Does::Planned => cx.refuse(Kind::Unsupported, format!("This cannot be computed yet: {}", f.usage)),
            Does::System(_) => out(Out::Same),
            Does::Means(e) => {
                inside_note(cx, f);
                cx.rests_on(if passes_on(e.get()) { Basis::Taught } else { granted(f, area::Basis::Exact) });
                out(Out::Eval(put(e.get(), &names(), args)))
            }
            Does::Relation(l) => {
                let v = solve::solve(cx, t, f, l, args.iter().cloned().enumerate().collect(), Some(args.len()))?;
                out(Out::Done(v[0].1.clone()))
            }
            Does::Code(by, run) => {
                let asked = args.to_vec();
                let args = made(t, f, args);
                let r = inside(cx, t, &*self.world, f, |c| run(c, &args))?;
                let o = match r {
                    area::Out::Done(v) => Out::Done(v),
                    area::Out::Eval(v) => Out::Eval(v),
                    _ => return out(Out::Same),
                };
                inside_note(cx, f);
                cx.rests_on(if matches!(by, area::Basis::Sourced) && looked_up(t, f, &asked) { Basis::Sourced } else { granted(f, *by) });
                // Looked up in a table that the entry names, and it said nothing more exact itself
                if matches!(by, area::Basis::Sourced) && !f.entry.cite.is_empty() && !cx.sourced() {
                    cx.source(Arc::new(Source::new(f.entry.cite, f.entry.usage)));
                }
                out(o)
            }
            Does::Search(run, claim) => {
                let args = made(t, f, args);
                let r = inside(cx, t, &*self.world, f, |c| run(c, &args))?;
                let (v, by) = match r {
                    area::Found::Answer(v, by) => (v, by),
                    area::Found::Again(e) => return Ok(Said::Found(Found::Again(e))),
                    _ => return Ok(Said::Found(Found::Nothing)),
                };
                inside_note(cx, f);
                let proof = claim.as_ref().filter(|_| f.reviewed).and_then(|(c, whole)| Some((claims::prove(&put(&put(c.get(), &names(), &args), &["value"], std::slice::from_ref(&v)))?, *whole)));
                match proof {
                    Some((p, true)) => Ok(Said::Found(Found::Proved(v, p))),
                    Some((p, false)) => {
                        cx.note(format!("Proved about this answer: {}. That it is the one asked for rests on the search", back(p.claim().clone())));
                        if v.is_list() {
                            cx.incomplete();
                        }
                        Ok(Said::Found(Found::Weak(v, granted(f, by.min(area::Basis::Sampled)))))
                    }
                    None => Ok(Said::Found(Found::Weak(v, granted(f, by)))),
                }
            }
            Does::Column(k, c) => {
                let Some(facts) = &t.kinds[*k].facts else { return out(Out::Same) };
                let rows = args[0].args().get(1).and_then(Expr::as_str).map_or(vec![], |n| rows(t, *k, n));
                let [row] = &rows[..] else { return cx.refuse(Kind::Undefined, one_of(t, *k, &t.say(&args[0]), &rows)) };
                let (_, unit, words) = facts.columns[*c];
                let (v, first) = (facts.rows().rows[*row][*c + 2], words.split(',').next().unwrap_or(""));
                if v.is_empty() {
                    return cx.refuse(Kind::Undefined, format!("The source has no {first} for {}", facts.rows().rows[*row][0]));
                }
                source(cx, facts, *c, std::iter::once(*row), format!("{first} of {}", facts.rows().rows[*row][0]));
                out(Out::Done(match t.kind(unit) {
                    Ok(j) if t.is_table(j) => entity(t, j, v),
                    Ok(j) if t.kinds[j].name == "Text" => Expr::str(v),
                    j => match unit::exact(v) {
                        Some(v) if j.is_ok() => v,
                        Some(v) => unit::quantity(v, unit),
                        None => return cx.refuse(Kind::Unsupported, format!("The figure for {} cannot be read", facts.rows().rows[*row][0])),
                    },
                }))
            }
            Does::Rows(k) => {
                let Some(facts) = &t.kinds[*k].facts else { return out(Out::Same) };
                source(cx, facts, usize::MAX, std::iter::empty(), format!("the list of {}", many(t, *k)));
                out(Out::Done(Expr::list(facts.rows().rows.iter().map(|r| entity(t, *k, r[0])).collect())))
            }
            Does::Top(k, c, more) => {
                let (facts, v) = column(t, cx, *k, *c)?;
                let best = if *more { v.iter().map(|x| &x.1).max() } else { v.iter().map(|x| &x.1).min() };
                let hit: Vec<Expr> = v.iter().filter(|x| Some(&x.1) == best).map(|x| entity(t, *k, x.0)).collect();
                source(cx, facts, *c, 0..facts.rows().rows.len(), format!("{} of all {}", facts.columns[*c].2.split(',').next().unwrap_or(""), many(t, *k)));
                out(Out::Done(if hit.len() == 1 { hit[0].clone() } else { Expr::list(hit) }))
            }
            Does::Where(k, c, more) => {
                let (facts, v) = column(t, cx, *k, *c)?;
                let unit = facts.columns[*c].1;
                let u = unit::unit(unit).or(unit::unit("")).filter(|u| unit::of(&args[0]).is_some_and(|q| q.dim == u.dim && q.coin == u.coin));
                let Some(q) = u.and_then(|u| Some(u.show(unit::base(&args[0])?.0))).map(|q| cx.value(&q)).transpose()?.and_then(|q| q.as_rat()) else {
                    return cx.refuse(Kind::Input, format!("{} cannot be compared with {}", t.say(&args[0]), if unit.is_empty() { "a number" } else { unit }));
                };
                source(cx, facts, *c, 0..facts.rows().rows.len(), format!("{} of all {}", facts.columns[*c].2.split(',').next().unwrap_or(""), many(t, *k)));
                out(Out::Done(Expr::list(v.iter().filter(|x| if *more { x.1 > q } else { x.1 < q }).map(|x| entity(t, *k, x.0)).collect())))
            }
        }
    }
}
fn many(t: &Table, k: usize) -> &'static str {
    t.kinds[k].entry.usage.split_once('|').map_or("", |x| x.1)
}
/// The rows that are called this: the one with that key, or all with that name.
fn rows(t: &Table, k: usize, n: &str) -> Vec<usize> {
    let Some(f) = &t.kinds[k].facts else { return vec![] };
    let all = f.named(&fold(n));
    match all.iter().find(|r| f.rows().rows[**r][0] == n) { Some(r) => vec![*r], None => all.to_vec() }
}
fn one_of(t: &Table, k: usize, name: &str, v: &[usize]) -> String {
    let all = t.kinds[k].facts.as_ref().map_or(String::new(), |f| v.iter().map(|r| f.rows().rows[*r][0]).collect::<Vec<_>>().join(", "));
    if v.is_empty() { format!("There is no {name} in the table") } else { format!("Several are called {name}: {all}. Write which one is meant") }
}
fn entity(t: &Table, k: usize, name: &str) -> Expr {
    Expr::call("Entity", vec![Expr::str(t.kinds[k].name), Expr::str(name)])
}
/// Where a column has its figures from, and for which times those are true that were used.
fn source(cx: &mut Cx, f: &crate::table::Facts, c: usize, rows: impl Iterator<Item = usize>, claim: String) {
    let mut s = (*f.sources[f.from.get(c).copied().unwrap_or(0)]).clone();
    let times: std::collections::BTreeSet<&str> = rows.filter_map(|r| f.rows().times.get(&(r, c)).copied()).collect();
    s.valid = match (times.first(), times.last()) { (Some(a), Some(b)) if a != b => Some(format!("{a} to {b}")), (a, _) => a.map(|a| a.to_string()) };
    s.claim = claim;
    cx.source(Arc::new(s));
}
type Column<'t> = (&'t crate::table::Facts, Vec<(&'static str, quod_num::Rat)>);
/// Names and figures of the rows that have one; how many have none is said.
fn column<'t>(t: &'t Table, cx: &mut Cx, k: usize, c: usize) -> Result<Column<'t>, Stop> {
    let Some(facts) = &t.kinds[k].facts else { return cx.refuse(Kind::Input, "There is no such table") };
    cx.spend(20 * facts.rows().rows.len() as u64)?;
    let words = facts.columns[c].2;
    // All in the unit of the column
    let all = &facts.rows().rows;
    let v: Vec<_> = all.iter().filter_map(|r| Some((r[0], unit::number(r[c + 2])?))).collect();
    let miss = all.iter().filter(|r| r[c + 2].is_empty()).count();
    if miss + v.len() < all.len() {
        return cx.refuse(Kind::Unsupported, format!("Some figures for {} cannot be read", words.split(',').next().unwrap_or("")));
    }
    if miss > 0 {
        cx.note(format!("The source gives no {} for {miss} of the {} {}", words.split(',').next().unwrap_or(""), facts.rows().rows.len(), many(t, k)));
    }
    if v.is_empty() { cx.refuse(Kind::Undefined, "The source has no such figures") } else { Ok((facts, v)) }
}
/// Run code of an area. Whatever it does with an error, the kernel's own reason comes back.
fn inside<T>(cx: &mut Cx, t: &Table, world: &dyn World, f: &Form, run: impl FnOnce(&mut area::Cx) -> area::R<T>) -> Result<T, Stop> {
    let mut of = Of { cx, stop: RefCell::new(None), world, form: f, table: t };
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&mut area::Cx::new(&mut of))));
    let stop = of.stop.take();
    match r {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(_)) if stop.is_some() => Err(stop.unwrap_or_else(|| unreachable!())),
        Ok(Err(_)) => cx.refuse(Kind::Unsupported, format!("{} gave up without a reason", f.name)),
        Err(_) => cx.refuse(Kind::Unsupported, format!("{} failed inside; this is a fault of the program", f.name)),
    }
}
/// Arguments in the compact form of their kinds.
fn made(t: &Table, f: &Form, args: &[Expr]) -> Vec<Expr> {
    args.iter().zip(&f.params).map(|(a, p)| t.kinds[p.kind].def.make.filter(|_| a.leaf_dyn().is_none()).and_then(|m| m(a)).unwrap_or(a.clone())).collect()
}
/// How the language says that an argument is of this kind, for definitions kept with a value.
fn blank(t: &Table, name: &str, k: usize) -> Result<String, String> {
    match &t.kinds[k] {
        r if r.def.is.is_none() => Ok(format!("{name}_{}", r.name)),
        r if r.name == "Quantity" => Ok(format!("{name}_Quantity")),
        r if r.name == "Quantities" => Ok(format!("{name}:{{__Quantity}}")),
        r if matches!(r.name, "Number" | "Integer") => Ok(format!("{name}_?{}Q", r.name)),
        // Another argument is a value of the area, `Factor[f, Domain["Modulo", 7]]`, and the function itself looks at this one
        _ => Ok(format!("{name}_")),
    }
}
/// What the kernel has to know of every name, for the index. For a name that the kernel has already, `Plus` or `Length`, the
/// definitions are kept with the values: `Quantity /: Plus[a_Quantity, b_Quantity] := PlusOf[a, b]`. Whoever adds numbers pays
/// nothing for it.
pub(crate) fn calls(table: &Table) -> Result<(Vec<(String, Call)>, String), Bad> {
    let own = Registry::known(quod_bridge::PACKAGES);
    let entries: Vec<_> = table.areas.iter().flat_map(|a| a.all()).collect();
    let entry = |e: &'static area::Entry| entries.iter().position(|x| std::ptr::eq(*x, e)).unwrap_or(0);
    let arranges = |k: &KindRow| if k.def.boxes.is_some() { attr::ARRANGES } else { 0 };
    // A kind whose values are calls of its name, with no function of that name to make them
    let heads = table.kinds.iter().filter(|k| k.def.is.is_none() && k.facts.is_none() && !matches!(k.name, "Quantity" | "Entity") && !own.contains_key(k.name) && !table.has(k.name));
    let mut new: Vec<_> = heads.map(|k| (k.name.to_string(), Call { name: None, entry: entry(k.entry), args: (0, 0), revision: 1, attrs: attr::FORM | arranges(k) | if k.def.held { attr::HOLD_ALL } else { 0 }, searches: false, binding: false, maths: false })).collect();
    let mut kept = String::new();
    // All of one area at once, for the person who has thirty of them
    let known = |k: &&Form| matches!(k.does, Does::Known) && !own.contains_key(k.name);
    if let Some(area) = table.forms().find(known).map(|f| f.area) {
        let v: Vec<&str> = table.forms().filter(known).filter(|f| f.area == area).map(|f| f.name).collect();
        return Err(Bad { area, text: format!("{}: the kernel has no function of this name. Write planned until it has", v.join(", ")) });
    }
    for (number, name) in table.names().enumerate() {
        let old = own.contains_key(name);
        // What is planned and has come into the kernel in the meantime is computed there; an option needs no function
        let idle = |f: &Form| matches!(f.does, Does::Known | Does::System(_)) || matches!(f.does, Does::Planned) && (old || f.constant);
        let forms = || table.named(name).map(|k| table.at(k)).filter(|f| !idle(f));
        let Some(first) = forms().next() else { continue };
        let n = |f: &Form| (f.prefix.len() + f.params.iter().filter(|p| p.default.is_none()).count(), f.prefix.len() + f.params.len());
        let args = forms().map(n).fold((usize::MAX, 0), |a, b| (a.0.min(b.0), a.1.max(b.1)));
        let binding = forms().any(|f| !f.entry.binds.is_empty());
        let constant = first.constant;
        let shown = if old || constant { format!("{name}Of") } else { name.to_string() };
        // A call that could not be computed is an unknown value, not a thing with parts: `Length[PrimeFactors[n]]` is not 1.
        // The calls of a kind's own name are values.
        let value = table.kind(name).is_ok_and(|k| table.kinds[k].def.is.is_none() && !table.is_table(k));
        let held = |k: usize| binding || forms().any(|f| f.params.get(k).is_some_and(|p| table.kinds[p.kind].name == "Held"));
        // What cannot be computed yet says so, whatever its arguments are: they are not worked out before
        let hold = match (held(0), binding || (1..args.1).any(held)) { _ if forms().all(|f| matches!(f.does, Does::Planned)) => attr::HOLD_ALL, (true, true) => attr::HOLD_ALL, (true, false) => attr::HOLD_FIRST, (false, true) => attr::HOLD_REST, _ => 0 };
        if constant {
            kept += &format!("{name} := {shown}[];\n");
        } else if old {
            for g in forms() {
                let at = |m: String| Bad { area: g.area, text: format!("{name}: {m}") };
                let v = g.params.iter().map(|p| blank(table, p.name, p.kind)).collect::<Result<Vec<_>, _>>().map_err(at)?;
                let owner = g.params.iter().map(|p| &table.kinds[p.kind]).find(|k| k.def.is.is_none() || matches!(k.name, "Quantity" | "Quantities")).ok_or_else(|| at("one argument has to be a value of an area".into()))?;
                // What is inside a list brings nothing with it, so this one definition is kept with the function
                let with = if owner.name == "Quantities" { String::new() } else { format!("{} /: ", owner.name) };
                let names: Vec<_> = g.params.iter().map(|p| p.name).collect();
                // Max takes the numbers themselves as well as a list of them
                if let ([p], Some(_)) = (&g.params[..], own.get(name).filter(|f| owner.name == "Quantities" && f.arity().1 > 8)) {
                    kept += &format!("Quantity /: {name}[{0}__Quantity] := {shown}[{{{0}}}];\n", p.name);
                }
                kept += &format!("{with}{name}[{}] := {shown}[{}];\n", v.join(", "), names.join(", "));
            }
        }
        let acts = if forms().any(|f| f.entry.acts) { attr::ACTS } else { 0 };
        let call = Call { name: Some(number), entry: entry(first.entry), args, revision: forms().map(|f| f.entry.revision).max().unwrap_or(1), attrs: hold | acts | if value { attr::FORM | table.kind(name).map_or(0, |k| arranges(&table.kinds[k])) } else { attr::STANDS }, searches: forms().any(|f| matches!(f.does, Does::Search(..))), binding, maths: first.entry.maths.is_some() };
        new.push((shown, call));
    }
    new.sort_by(|a, b| a.0.cmp(&b.0));
    for (k, (name, c)) in new.iter().enumerate() {
        let (area, e) = table.entry(c.entry);
        let at = |text: String| Bad { area: area.name, text };
        if own.contains_key(name.as_str()) || k > 0 && new[k - 1].0 == *name {
            return Err(at(format!("{name} is defined twice")));
        }
        if let Some(m) = e.maths.filter(|_| c.maths) {
            Function::new(e.sig, "").derivative(m.slope).domain(m.domain).formulas().map_err(at)?;
        }
    }
    Ok((new, kept))
}
/// The functions of the areas. Each is made when its name occurs.
struct Calls {
    table: Arc<Table>,
    world: Arc<dyn World>,
    tamper: Option<Arc<Tamper>>,
}
impl quod_kernel::Shelf for Calls {
    fn find(&self, name: &str) -> Option<Function> {
        let t = &self.table;
        let shown = t.index.texts(Part::Shown);
        let k = shown.find(name)?;
        let c = t.index.call(k);
        let entry = t.entry(c.entry).1;
        let mut f = Function::new(shown.get(k), if c.name.is_none() { entry.usage } else { "" }).attrs(c.attrs);
        if let Some(n) = c.name {
            let choice = Choice { name: t.index.texts(Part::Names).get(n), table: t.clone(), world: self.world.clone(), tamper: self.tamper.clone(), searches: c.searches, binding: c.binding, entry: c.entry };
            f = f.args(c.args.0, c.args.1).revision(c.revision).body(Box::leak(Box::new(choice)));
            if let Some(m) = entry.maths.filter(|_| c.maths) {
                f = f.derivative(m.slope).domain(m.domain);
                if let Some(n) = m.number {
                    f = f.numeric(n);
                }
            }
        }
        // m["RSquared"] and m[3] ask a model as in Mathematica
        if shown.get(k) == "FittedModel" {
            f = f.on_head(|_, h, a| Ok(if let [k] = a { Out::Eval(Expr::call("ModelValue", vec![h.clone(), k.clone()])) } else { Out::Same }));
        }
        // and a series its value at a time
        if shown.get(k) == "TimeSeries" {
            f = f.on_head(|_, h, a| Ok(if let [k] = a { Out::Eval(Expr::call("SeriesAt", vec![h.clone(), k.clone()])) } else { Out::Same }));
        }
        Some(f)
    }
    fn names(&self) -> Vec<&'static str> {
        self.table.index.texts(Part::Shown).iter().collect()
    }
}
/// The function table for the kernel. No entry is taken apart for it.
pub fn registry(table: &Arc<Table>, world: Arc<dyn World>, tamper: Option<Arc<Tamper>>) -> Result<Arc<Registry>, Bad> {
    let mut new = vec![Function::new("Quantity", "Quantity[v, unit] is a measured or defined amount").attrs(attr::FORM), Function::new("Entity", "Entity[table, name] is a row of a table of facts").body(Box::leak(Box::new(Key(table.clone())))).attrs(attr::FORM)];
    new.push(Function::new("SolveFor", "SolveFor[\"Circle\", \"area\", {\"radius\" -> 5}] is what follows from the formulas behind a name; without the second argument, everything").args(2, 3).attrs(attr::STANDS).body(Box::leak(Box::new(Turned(table.clone(), tamper.clone())))));
    new.push(Function::new("DefaultOptions", "DefaultOptions[f] are the options that f has by itself, with the values they have when nobody gives one").args(1, 2).body(Box::leak(Box::new(Defaults(table.clone())))).examples(&[("DefaultOptions[PulseZones]", "{Resting -> 0}")]));
    let more = Package { name: "areas", version: "0", functions: Vec::leak(new), prelude: table.index.text(Part::Prelude) };
    quod_bridge::shelved(&[more], Box::new(Calls { table: table.clone(), world, tamper })).map_err(|text| Bad { area: "basics", text })
}
/// `DefaultOptions[f]` for a function of an area: what its signature says. `Options[f]` asks here when a program has set none.
struct Defaults(Arc<Table>);
impl Body for Defaults {
    fn call(&self, cx: &mut Cx, a: &[Expr]) -> R {
        let t = &*self.0;
        let Some(f) = a[0].as_sym().map(|s| s.name()) else { return out(Out::Same) };
        let mut all: Vec<(&str, &Expr)> = vec![];
        for p in t.named(f).flat_map(|k| &t.at(k).params).filter(|p| p.option) {
            if let Some(d) = p.default.as_ref().filter(|_| all.iter().all(|o| o.0 != p.name)) { all.push((p.name, d)) }
        }
        if all.is_empty() {
            return cx.refuse(Kind::Unsupported, format!("There is no list of the options of {f} here. \"what does {f} do\" explains it"));
        }
        let asked = |n: &str| a.get(1).is_none_or(|w| w.args_of("List").unwrap_or(std::slice::from_ref(w)).iter().any(|w| w.as_str().or_else(|| w.as_sym().map(|s| s.name())) == Some(n)));
        out(Out::Done(Expr::list(all.into_iter().filter(|o| asked(o.0)).map(|(n, d)| Expr::call("Rule", vec![Expr::sym(n), d.clone()])).collect())))
    }
}
/// `SolveFor["KineticEnergy", "v", {"m" -> Quantity[2, "kg"], "KineticEnergy" -> Quantity[9, "J"]}]`
struct Turned(Arc<Table>, Option<Arc<Tamper>>);
impl Body for Turned {
    fn call(&self, cx: &mut Cx, a: &[Expr]) -> R {
        let t = &*self.0;
        let (Some(name), Some(rules)) = (a[0].as_str(), a.last().filter(|r| r.is_list())) else { return out(Out::Same) };
        let Some((f, l)) = t.form(name).and_then(|f| match &f.does { Does::Relation(l) | Does::System(l) => Some((f, l)), _ => None }) else {
            return cx.refuse(Kind::Input, format!("There is no formula with the name {name}"));
        };
        let none = |n: &str| format!("{n} does not occur in {name}. It has {}", l.letters.iter().map(|l| l.key.clone()).collect::<Vec<_>>().join(", "));
        let want = match a.len() {
            3 => match a[1].as_str() { Some(w) => match l.find(w) { Some(k) => Some(k), None => return cx.refuse(Kind::Input, none(w)) }, None => return out(Out::Same) },
            _ => None,
        };
        let mut given: Vec<(usize, Expr)> = vec![];
        for r in rules.args() {
            let Some([n, v]) = r.args_of("Rule") else { return cx.refuse(Kind::Input, "The last argument is a list such as {\"radius\" -> 5}") };
            let Some(k) = n.as_str().and_then(|n| l.find(n)) else { return cx.refuse(Kind::Input, none(&n.to_string())) };
            if given.iter().any(|g| g.0 == k) {
                return cx.refuse(Kind::Input, format!("{} is given twice", l.letters[k].key));
            }
            given.push((k, v.clone()));
        }
        let named: Vec<usize> = given.iter().map(|g| g.0).collect();
        let v = solve::solve(cx, t, f, l, given, want)?;
        if v.is_empty() {
            let open: Vec<_> = (0..l.letters.len()).filter(|k| !named.contains(k)).map(|k| l.letters[k].key.clone()).collect();
            return cx.refuse(Kind::Input, format!("Nothing follows from this alone. One of these is needed as well: {}", open.join(", ")));
        }
        let v = match want {
            Some(_) => v[0].1.clone(),
            None => Expr::list(v.into_iter().map(|(k, v)| Expr::call("Rule", vec![Expr::str(&*l.letters[k].key), v])).collect()),
        };
        out(Out::Done(match self.1.as_ref().filter(|w| std::ptr::eq(t.at(w.form), f)) { Some(w) => (w.how)(a, &v), None => v }))
    }
}
/// `Entity["City", "sao paulo"]` is `Entity["City", "São Paulo"]`: one thing has one form. A table or key that this program
/// does not have stays as it is, because it may come from the file of another.
struct Key(Arc<Table>);
impl Body for Key {
    fn call(&self, cx: &mut Cx, a: &[Expr]) -> R {
        let t = &*self.0;
        let [kind, name] = a else { return out(Out::Same) };
        let (Some(k), Some(n)) = (kind.as_str().and_then(|k| t.kind(k).ok()).filter(|k| t.is_table(*k)), name.as_str()) else { return out(Out::Same) };
        let v = rows(t, k, n);
        match (&v[..], &t.kinds[k].facts) {
            ([r], Some(f)) if f.rows().rows[*r][0] != n => out(Out::Done(entity(t, k, f.rows().rows[*r][0]))),
            ([_, _, ..], _) => cx.refuse(Kind::Input, one_of(t, k, n, &v)),
            _ => out(Out::Same),
        }
    }
}
