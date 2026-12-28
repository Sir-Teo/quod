//! What a machine checks about every area, from the table alone. Two tests per program are enough: `check` for faults, and
//! `teeth` for entries whose tests would not notice a wrong answer.
use crate::index::flag;
use crate::link::{self, Tamper};
use crate::page::limits;
use crate::read::{wording, Reader};
use crate::solve::Laws;
use crate::table::{put, Does, Fit, Form, Table};
use crate::System;
use quod_area::{unit, Area, Basis, Entry};
use quod_expr::{wire, Expr};
use quod_kernel::{Grade, Kind as No, Record, Registry};
use quod_num::Busy;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

#[derive(Default, Debug)]
pub struct Report {
    pub faults: Vec<String>,
    pub checks: usize,
    /// Questions with several equally good readings, for a person to look at.
    pub open: Vec<String>,
    /// Entries that claim to be exact and that nobody but the author has read: they are graded as "checked" until then.
    pub unread: Vec<String>,
    /// For a person to look at: letters of formulas that cannot be asked for, because they stand in two places or have two
    /// answers, and entries that refuse most ordinary calls.
    pub gaps: Vec<String>,
}
/// Values that no author thinks of.
const ODD: &[&str] = &["0", "-1", "1/2", "10^30", "10^400", "0.5", "Infinity", "Indeterminate", "zz", "zz + 1", "{}", "{{}}", "{1, {2}}", "\"\"", "\"gr\u{fc}n (\"", "True", "ff[zz]", "2 + 3 I", "9223372036854775807", "Quantity[1, \"nonsense\"]", "Quantity[1]", "Entity[\"No\", \"no\"]", "Entity[1]"];
struct Gate<'a> {
    s: &'a System,
    registry: Arc<Registry>,
    report: Report,
    /// Functions of the kernel that refuse most ordinary calls, said in one line.
    few: Vec<String>,
}
/// A session with a few files in memory, so that what reads and writes can be tried as well.
fn shelved(r: &Arc<Registry>) -> quod_kernel::Kernel {
    let mut k = crate::session(r);
    k.lend_outside(Arc::new(crate::shelf::Shelf::example()));
    k
}
/// What `f` gives for each of them, in their order, worked out on all cores: whoever is ready takes the next one. Calculations
/// need a deep stack.
pub fn each<T: Sync, R: Send>(all: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![]));
    let work = || loop {
        let k = next.fetch_add(1, Relaxed);
        let Some(x) = all.get(k) else { break };
        let r = f(x);
        out.lock().expect("nobody panics here").push((k, r));
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(all.len());
    std::thread::scope(|t| (0..threads).for_each(|_| _ = std::thread::Builder::new().stack_size(1 << 28).spawn_scoped(t, work).expect("a thread")));
    let mut v = out.into_inner().expect("nobody panics here");
    v.sort_by_key(|r| r.0);
    v.into_iter().map(|r| r.1).collect()
}
/// `only`: the name of an area, or nothing for all of them.
pub fn check(s: &System, only: &str) -> Report {
    area(s, only, true)
}
/// The areas of these names, on all cores, the largest first so that nobody waits for it in the end. What is wrong with the
/// table and not with one of them stands in a last report without a name.
pub fn check_all(s: &System, areas: &[&str]) -> Vec<(String, Report)> {
    let mut v = by_size(s, areas, |n| area(s, n, false));
    if let Some(b) = s.reader.table.check().and_then(|_| s.reader.check()).err() {
        v.push((String::new(), Report { faults: vec![format!("{}: {}", b.area, b.text)], checks: 1, ..Report::default() }));
    }
    v
}
/// `teeth` for the areas of these names, on all cores.
pub fn teeth_all(s: &System, areas: &[&str]) -> Vec<(String, (Vec<String>, usize))> {
    by_size(s, areas, |n| teeth(s, n))
}
fn by_size<R: Send>(s: &System, areas: &[&str], f: impl Fn(&str) -> R + Sync) -> Vec<(String, R)> {
    let t = &s.reader.table;
    let mut order: Vec<usize> = (0..areas.len()).collect();
    order.sort_by_key(|k| std::cmp::Reverse(t.of_area(areas[*k]).map(|k| t.at(k).entry.examples.len() + 1).sum::<usize>()));
    let mut v: Vec<_> = order.iter().copied().zip(each(&order, |k| f(areas[*k]))).collect();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|(k, r)| (areas[k].to_string(), r)).collect()
}
fn area(s: &System, only: &str, table: bool) -> Report {
    let mut g = Gate { s, registry: s.registry.clone(), report: Report::default(), few: vec![] };
    for (area, why) in s.left_out.iter().filter(|l| only.is_empty() || l.0 == only) {
        g.check(false, || format!("{area} is left out of the program: {why}"));
    }
    let t = &s.reader.table;
    if let Some(b) = Some(()).filter(|_| table).and_then(|_| t.check().and_then(|_| s.reader.check()).err()).filter(|b| only.is_empty() || b.area == only) {
        g.check(false, || format!("{}: {}", b.area, b.text));
    }
    for (k, row) in t.kinds.iter().enumerate().filter(|(_, r)| only.is_empty() || r.area == only) {
        g.values(t, k, row.area);
    }
    for a in t.areas.iter().filter(|a| only.is_empty() || a.name == only) {
        t.of_area(a.name).for_each(|k| g.form(t, t.at(k)));
        a.all().for_each(|e| g.examples(t, a, e));
        let used = crate::rules::at_work(s, a.name);
        for e in a.all().filter(|e| matches!(e.body, quod_area::Body::Rule(..))) {
            g.check(used.iter().any(|u| u.1.contains(&e.sig)), || format!("{}: the working of no example names the rule {}: give it one, .examples(&[(\"a call\", \"its value\")]), or take it out", a.name, e.sig));
        }
        // All at once: there may be fifty of them
        if !g.few.is_empty() {
            g.report.gaps.push(format!("{}: the kernel answers few ordinary calls, so narrower kinds would try more of {}", a.name, std::mem::take(&mut g.few).join(", ")));
        }
        let there = |f: &&Form| f.area == a.name && f.off.is_empty() && !f.constant && matches!(f.does, Does::Planned) && g.registry.get(quod_expr::Sym::new(f.name)).is_some_and(|k| k.usage() != f.entry.usage);
        let v: Vec<&str> = t.forms().filter(there).map(|f| f.name).collect();
        if !v.is_empty() {
            g.report.gaps.push(format!("{}: the kernel has {} by now: write known, with an example", a.name, v.join(", ")));
        }
    }
    g.report
}
/// The phrases alone, each with the samples that `check` puts into it: does each still come back to its entry? It is what other
/// areas can change, and takes a small part of the time.
pub fn wordings(s: &System, only: &str) -> Report {
    let t = &s.reader.table;
    let mut g = Gate { s, registry: s.registry.clone(), report: Report::default(), few: vec![] };
    for f in t.of_area(only).map(|k| t.at(k)).filter(|f| f.off.is_empty() && !matches!(f.does, Does::Planned)) {
        if matches!(f.does, Does::Relation(_) | Does::System(_)) {
            g.worded(t, f);
            continue;
        }
        let sets: Vec<_> = f.params.iter().map(|p| g.samples(t, p.kind)).collect();
        if !sets.iter().any(Vec::is_empty) {
            (0..rounds(&sets)).for_each(|r| g.phrases(t, f, &picked(&sets, r)));
        }
    }
    g.report
}
type Samples = Vec<(String, Expr)>;
/// Each sample at each place at least once, and different ones together.
fn rounds(sets: &[Samples]) -> usize {
    sets.iter().map(Vec::len).max().unwrap_or(1).min(12)
}
fn picked(sets: &[Samples], round: usize) -> Vec<&(String, Expr)> {
    sets.iter().enumerate().map(|(k, s)| &s[(round * (2 * k + 1) + k) % s.len()]).collect()
}
/// Wrong answers on purpose: every entry in turn gives something else, and the examples and laws of its area are run. What
/// nobody notices is returned, with the number of entries and mistakes that were tried.
pub fn teeth(s: &System, only: &str) -> (Vec<String>, usize) {
    let t = s.reader.table.clone();
    let (mut out, mut tried) = (vec![], 0);
    for (k, f) in t.forms().enumerate().filter(|(_, f)| f.area == only && matches!(f.does, Does::Code(..) | Does::Search(..) | Does::Means(_) | Does::Relation(_) | Does::System(_))) {
        let mut planted = false;
        for (what, wrong) in WRONG {
            let changed = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let c = changed.clone();
            let how = Arc::new(move |args: &[Expr], v: &Expr| {
                let w = wrong(args, v);
                c.fetch_or(w != *v, Relaxed);
                w
            });
            let Ok(registry) = link::registry(&t, s.world.clone(), Some(Arc::new(Tamper { form: k, how }))) else { continue };
            let mut g = Gate { s, registry, report: Report::default(), few: vec![] };
            g.examples(&t, t.areas.iter().find(|a| a.name == only).expect("an area"), f.entry);
            g.laws(&t, f);
            if changed.load(Relaxed) {
                tried += 1;
                planted = true;
                if g.report.faults.is_empty() {
                    out.push(format!("{}, {}: nobody notices {what}", f.area, f.name));
                }
            }
        }
        if !planted {
            out.push(format!("{}, {}: no wrong answer could be planted, so nothing is known about its tests. Give an example that shows the result itself", f.area, f.name));
        }
    }
    (out, tried)
}
/// The value with its parts in sight, also if it is kept in a compact form.
fn open(v: &Expr) -> Expr {
    if v.is_atom() && v.leaf_dyn().is_none() { v.clone() } else { quod_expr::parse(&v.to_string()).unwrap_or(v.clone()) }
}
const SUMS: &[&str] = &["Plus", "Times", "Power", "Sqrt"];
/// All machine numbers a thousandth larger, if there are any.
fn more(v: &Expr) -> Expr {
    let e = open(v);
    if e.any(&mut |t| t.as_real().is_some()) { e.rebuild_with(&|t| t.as_real().map(|x| Expr::real(x * 1.001)), &mut |t| t) } else { v.clone() }
}
/// A call with its first number changed, or without its last argument.
fn spoiled(v: &Expr) -> Expr {
    let e = open(v);
    if e.is_atom() || e.is_empty() || e.head_name().is_none_or(|h| h == "Quantity" || h == "List" || SUMS.contains(&h)) {
        return v.clone();
    }
    let first = std::cell::Cell::new(true);
    let w = e.rebuild_with(&|t| t.as_rat().filter(|_| first.replace(false)).map(|r| Expr::rat(&r + &quod_num::Rat::from(1))), &mut |t| t);
    if first.get() { Expr::apply(e.head().clone(), e.args()[..e.len() - 1].to_vec()) } else { w }
}
type Wrong = fn(&[Expr], &Expr) -> Expr;
const WRONG: &[(&str, Wrong)] = &[
    ("one more", |_, v| match (v.as_rat(), v.args_of("Quantity")) {
        (Some(r), _) => Expr::rat(&r + &quod_num::Rat::from(1)),
        (_, Some([x, u])) => Expr::call("Quantity", vec![x.as_rat().map_or_else(|| Expr::call("Plus", vec![Expr::from(1), x.clone()]), |x| Expr::rat(&x + &quod_num::Rat::from(1))), u.clone()]),
        _ if v.head_name().is_some_and(|h| SUMS.contains(&h)) => Expr::call("Plus", vec![Expr::from(1), v.clone()]),
        _ => v.clone(),
    }),
    ("a thousandth more", |_, v| more(v)),
    ("a value with one part changed", |_, v| spoiled(v)),
    ("the opposite", |_, v| if v.is_sym("True") { Expr::bool(false) } else if v.is_sym("False") { Expr::bool(true) } else { v.clone() }),
    ("another word of the language", |_, v| if v.as_sym().is_some() && !v.is_sym("True") && !v.is_sym("False") { Expr::sym("Missing") } else { v.clone() }),
    ("another text", |_, v| v.as_str().map_or(v.clone(), |s| Expr::str(format!("{s}!")))),
    ("a list without its last element", |_, v| if v.is_list() && !v.is_empty() { Expr::list(v.args()[..v.len() - 1].to_vec()) } else { v.clone() }),
    ("a list the wrong way round", |_, v| if v.is_list() { Expr::list(v.args().iter().rev().cloned().collect()) } else { v.clone() }),
    // Right wherever the arguments are simple
    ("a mistake that only large arguments show", |a, v| if a.iter().map(Expr::leaves).sum::<usize>() > 8 && v.as_rat().is_some() { v.as_rat().map_or(v.clone(), |v| Expr::rat(&v + &quod_num::Rat::from(1))) } else { v.clone() }),
];
fn say(r: &Record) -> String {
    r.show().replace('\n', " ")
}
impl Gate<'_> {
    fn check(&mut self, ok: bool, m: impl FnOnce() -> String) {
        self.report.checks += 1;
        if !ok {
            self.report.faults.push(m());
        }
    }
    fn answer(&self, e: &Expr) -> Record {
        shelved(&self.registry).answer(e, limits(100_000_000))
    }
    /// The same without a mistake planted in it, for what an author says the answer is.
    fn right(&self, e: &Expr) -> Record {
        shelved(&self.s.registry).answer(e, limits(100_000_000))
    }
    /// Values of a kind, as typed and in the language.
    fn samples(&self, t: &Table, k: usize) -> Vec<(String, Expr)> {
        let row = &t.kinds[k];
        let of_table = row.facts.iter().map(|f| &f.rows().rows).flat_map(|v| v.iter().step_by((v.len() / 3).max(1))).map(|r| (r[0].to_string(), Expr::call("Entity", vec![Expr::str(row.name), Expr::str(r[0])])));
        let mut v: Vec<_> = row.def.samples.iter().filter_map(|s| Some((s.0.to_string(), quod_expr::parse(s.1).ok()?))).chain(of_table).collect();
        for (j, q) in t.kinds.iter().enumerate() {
            if j != k && t.is(j, k) {
                v.extend(q.def.samples.first().and_then(|s| Some((s.0.to_string(), quod_expr::parse(s.1).ok()?))));
            }
        }
        v
    }
    /// A value of the kind is recognised, and is the same after printing and typing it again, and after saving and opening.
    fn values(&mut self, t: &Table, k: usize, area: &str) {
        let kind = &t.kinds[k];
        for (typed, e) in self.samples(t, k) {
            let at = |m: &str| format!("{area}, {}: {typed} {m}", kind.name);
            let r = self.answer(&e);
            let Ok(v) = r.value() else {
                self.check(false, || at(&format!("has no value: {}", say(&r))));
                continue;
            };
            // A question that is read as a whole is a call, and its answer need not be one
            let whole = kind.entry.cards.is_empty() && t.has_flag(k, flag::ALONE) && t.fit(&e, k) == Fit::Yes;
            self.check(whole || t.fit(v, k) == Fit::Yes, || at("is not recognised as one"));
            let again = quod_expr::parse(&v.to_string()).ok().map(|e| self.answer(&e));
            self.check(again.as_ref().is_some_and(|a| a.value() == Ok(v)), || at("is something else when it is printed and typed again"));
            let file = wire::decode(&wire::encode(v)).ok();
            self.check(file.as_ref().is_some_and(|w| w == v && self.answer(w).value() == Ok(v)), || at("is something else after saving"));
            if let Some(read) = kind.def.read {
                let got = read(&typed).map(|e| self.answer(&e));
                self.check(got.is_some_and(|g| g.value() == Ok(v)), || at("is read as something else"));
                self.check(t.index.may(k, &typed), || at("has none of the signs and names of its kind"));
            }
            for (other, how) in kind.def.becomes {
                let r = quod_expr::parse(how).ok().map(|h| self.answer(&crate::table::slot(&h, v)));
                let ok = r.as_ref().and_then(|r| r.value().ok()).is_some_and(|v| t.kind(other).is_ok_and(|k| t.fit(v, k) == Fit::Yes));
                self.check(ok, || at(&format!("does not become a {other}")));
            }
        }
        for (title, card) in kind.entry.cards {
            let shown = self.samples(t, k).iter().any(|(_, v)| quod_expr::parse(card).is_ok_and(|c| self.answer(&crate::table::slot(&c, v)).value().is_ok()));
            self.check(shown, || format!("{area}, {}: the card \"{title}\" shows nothing", kind.name));
        }
    }
    fn examples(&mut self, t: &Table, a: &Area, e: &'static Entry) {
        for (q, want) in e.examples {
            let over = self.s.reader.overlooked(q);
            self.check(over.is_empty(), || format!("{}: \"{q}\" has none of the signs and names of {}", a.name, over.join(" and ")));
            // A call or a list with calls, and not a = [1 2; 3 4], which is a program that people paste
            let got = if q.split_once('[').is_some_and(|(before, _)| !before.trim_end().ends_with('=')) {
                self.answer(&quod_expr::parse(q).unwrap_or(Expr::null()))
            } else {
                let r = self.s.reader.read(q).readings;
                let within = |x: &crate::read::Reading| x.form.is_none() || t.forms().any(|f| std::ptr::eq(f.entry, e) && x.expr.any(&mut |t| t.head_name() == Some(f.name)));
                let mine = r.iter().find(|x| x.form.is_some_and(|k| std::ptr::eq(t.at(k).entry, e))).or_else(|| r.iter().find(|x| within(x)));
                self.check(mine.is_some(), || format!("{}: \"{q}\" is read as {}", a.name, r.first().map_or("nothing".into(), |r| r.expr.to_string())));
                if r.len() > 1 && !self.report.open.contains(&q.to_string()) {
                    self.report.open.push(q.to_string());
                }
                let Some(m) = mine else { continue };
                self.answer(&m.expr)
            };
            let right = match got.value() {
                Err(r) => want.strip_prefix("refused").is_some_and(|w| r.text.contains(w.trim())),
                Ok(v) => quod_expr::parse(want).is_ok_and(|w| self.right(&w).value().is_ok_and(|w| same(v, w))),
            };
            self.check(right, || format!("{}: {q} gives {} and not {want}", a.name, say(&got)));
        }
    }
    fn form(&mut self, t: &Table, f: &Form) {
        let at = |m: &str| format!("{}, {}: {m}", f.area, f.name);
        if !f.off.is_empty() {
            self.report.unread.push(at(&format!("off until {} has read it", f.off)));
            return;
        }
        if let Does::Planned = f.does {
            return;
        }
        let table = matches!(f.does, Does::Column(..) | Does::Rows(_) | Does::Top(..) | Does::Where(..));
        self.check(table || !f.entry.examples.is_empty(), || at("no example"));
        let exact = matches!(f.does, Does::Code(Basis::Exact, _));
        if exact {
            self.check(!f.entry.laws.is_empty() || !f.entry.cite.is_empty(), || at("claims to be exact without a law that can be tested or a place to read it up"));
        }
        if !f.reviewed && !table && !matches!(f.does, Does::Code(Basis::Machine | Basis::Sampled | Basis::Unchecked, _)) {
            self.report.unread.push(at("no other person has read it as it is now"));
        }
        if let Does::Search(_, Some((c, whole))) = &f.does {
            let c = c.get();
            let speaks = c.contains(&Expr::sym("value")) && f.params.iter().filter(|p| p.default.is_none()).all(|p| c.contains(&Expr::sym(p.name)));
            self.check(speaks, || at("the claim has to speak about value and about every argument"));
            if *whole {
                self.alone(t, f, c);
            }
        }
        if let Does::Relation(l) | Does::System(l) = &f.does {
            if f.entry.cite.is_empty() {
                self.report.gaps.push(at("does not say where the formula stands: write cite"));
            }
            let dim = |k: usize| unit::unit(t.kinds[k].def.unit).map(|u| unit::si(u.dim));
            for q in &l.law().raw {
                let of = |n: &str| l.letters.iter().find(|x| x.name == n).and_then(|x| dim(x.kind));
                // A relation is written without its left side
                let d = match (q.args(), &f.does) { ([a, b], Does::System(_)) => [dims(a, &of), dims(b, &of)], ([a, b], _) if q.head_name().is_some_and(|h| h.starts_with("Less") || h.starts_with("Greater") || h == "Equal") => [dims(a, &of), dims(b, &of)], _ => [dims(q, &of), dim(f.gives)] };
                self.check(d[0].is_some() && d[0] == d[1], || at("the units of the formula do not agree on both sides"));
            }
        }
        let written: Vec<&Expr> = match &f.does { Does::Means(e) => vec![e.get()], Does::Relation(l) | Does::System(l) => l.law().raw.iter().collect(), _ => vec![] };
        if written.iter().any(|e| e.any(&mut |t| t.as_real().is_some())) {
            self.report.gaps.push(at("a decimal in the formula is a machine number, so no answer is exact: write it as a fraction"));
        }
        if let Does::System(l) = &f.does {
            return self.system(t, f, l);
        }
        let sets: Vec<Vec<(String, Expr)>> = f.params.iter().map(|p| self.samples(t, p.kind)).collect();
        if let Some(k) = sets.iter().position(Vec::is_empty) {
            return self.check(false, || at(&format!("the kind {} has no samples", t.kinds[f.params[k].kind].name)));
        }
        if let Does::Relation(l) = &f.does {
            self.round(t, f, l, sets.iter().map(|s| s[0].1.clone()).collect());
        }
        let rounds = rounds(&sets);
        let mut answered = 0;
        for r in 0..rounds {
            let pick = picked(&sets, r);
            let args: Vec<Expr> = pick.iter().map(|p| p.1.clone()).collect();
            let call = f.call(args.clone());
            answered += self.call(t, f, &call) as usize;
            let rival = t.named(f.name).map(|k| t.at(k)).find(|g| !std::ptr::eq(*g, f) && g.prefix == f.prefix && g.params.len() == f.params.len() && !f.params.iter().any(|p| p.option) && g.params.iter().zip(&args).all(|(p, a)| t.fit(a, p.kind) == Fit::Yes));
            self.check(rival.is_none(), || at(&format!("{} would also take {}", rival.map_or("", |g| g.area), t.say(&call))));
            if !matches!(f.does, Does::Relation(_)) {
                self.phrases(t, f, &pick);
            }
        }
        if matches!(f.does, Does::Relation(_)) {
            self.worded(t, f);
        }
        if 2 * answered < rounds && !table && t.kind(f.name).is_err() {
            if let Does::Known = f.does { self.few.push(format!("{} {answered} of {rounds}", f.name)) } else { self.report.gaps.push(at(&format!("answers {answered} of {rounds} ordinary calls"))) }
        }
        self.later(t, f, &sets);
        self.idle(f, &sets);
        self.laws(t, f);
        if !table && !f.params.is_empty() && !matches!(f.does, Does::Known) {
            self.odd(t, f, &sets);
        }
    }
    fn laws(&mut self, t: &Table, f: &Form) {
        let sets: Vec<Vec<(String, Expr)>> = f.params.iter().map(|p| self.samples(t, p.kind)).collect();
        let names: Vec<&str> = f.params.iter().map(|p| p.name).collect();
        for l in f.entry.laws {
            let Ok(law) = quod_expr::parse(l) else {
                self.check(false, || format!("{}, {}: the law {l} cannot be read", f.area, f.name));
                continue;
            };
            let (mut held, rounds) = (0, sets.iter().map(Vec::len).product::<usize>().min(24));
            for r in 0..rounds {
                let mut c = r;
                let args: Vec<Expr> = sets.iter().map(|s| { let k = c % s.len(); c = c / s.len() + r; origin(&s[k].1, k) }).collect();
                // Outside the domain there is nothing to compare.
                if !self.answer(&f.call(args.clone())).value().is_ok_and(|v| !v.is_sym("Indeterminate") && !left(t, f, v)) {
                    continue;
                }
                let got = self.answer(&put(&law, &names, &args));
                // With letters in it a law may stay open. That is no support, and no fault.
                let letters = args.iter().any(|a| !a.variables().is_empty());
                if letters && got.value().is_ok_and(|v| !v.is_sym("True") && !v.is_sym("False")) {
                    continue;
                }
                held += 1;
                let sides = |l: &Expr| l.args_of("Equal").filter(|a| a.len() == 2 && l.any(&mut |t| t.head_name() == Some("Around"))).map(|a| (self.answer(&a[0]), self.answer(&a[1])));
                let ok = got.value().is_ok_and(|v| v.is_sym("True")) || sides(&put(&law, &names, &args)).is_some_and(|(a, b)| a.value().ok().zip(b.value().ok()).is_some_and(|(a, b)| same(a, b)));
                self.check(ok, || format!("{}, {}: {} gives {}", f.area, f.name, put(&law, &names, &args), say(&got)));
            }
            self.check(held > 0, || format!("{}, {}: the law {l} was never tried", f.area, f.name));
        }
    }
    /// Kernels do not panic, stay within what they are allowed, and refuse with a sentence.
    fn bare(&mut self, t: &Table, f: &Form, call: &Expr) -> Option<Record> {
        let at = |m: String| format!("{}, {}: {} {m}", f.area, f.name, t.say(call));
        let start = Busy::start();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.answer(call)));
        let took = start.took();
        let Ok(r) = r else {
            self.check(false, || at("panics".into()));
            return None;
        };
        self.check(took.as_millis() < 1500, || at(format!("takes {took:?} and spends only {}", r.units())));
        if let Err(e) = r.value() {
            let ok = matches!(e.kind, No::Undefined | No::Unsupported | No::Input | No::Budget) && e.text.len() > 10 && !gap(&e.text) && !e.text.contains("::") && !e.text.contains("fault of the program") && !e.text.contains("without a reason");
            self.check(ok, || at(format!("refuses with {}", e.text)));
        }
        Some(r)
    }
    /// Of the promised kind, the same twice; a letter in place of an argument leaves the call alone. Is there a value?
    fn call(&mut self, t: &Table, f: &Form, call: &Expr) -> bool {
        let at = |m: String| format!("{}, {}: {} {m}", f.area, f.name, t.say(call));
        let Some(first) = self.bare(t, f, call) else { return false };
        let r = &first;
        let left = r.value().map_or(matches!(f.does, Does::Known), |v| left(t, f, v));
        if let Some(v) = r.value().ok().filter(|_| !left) {
            self.check(v.is_sym("Indeterminate") || t.fit(v, f.gives) == Fit::Yes, || at(format!("gives {}, which is not of the kind {}", t.say(v), t.kinds[f.gives].name)));
            self.check(!quod_area::draw::is(v) || quod_area::draw::setting(v, "say").is_some(), || at("draws a picture without a sentence for somebody who cannot see it".into()));
            self.check(!matches!(f.does, Does::Column(..) | Does::Top(..) | Does::Where(..)) || r.grade() == Grade::Sourced, || at("has lost its source".into()));
            self.check(r.grade() != Grade::Sourced || !r.sources().is_empty(), || at("says that it was looked up, and not where".into()));
        }
        // The second time with its working. Rules of areas begin with a capital, unlike those of the kernel, and are entries
        let mut k = shelved(&self.registry);
        k.explain(true);
        let again = k.answer(call, limits(100_000_000));
        fn unknown<'s>(t: &Table, v: &'s [quod_kernel::Step]) -> Option<&'s str> {
            v.iter().find_map(|s| if !s.rule.starts_with(char::is_uppercase) || t.rule(s.rule).is_some() { unknown(t, &s.inner) } else { Some(s.rule) })
        }
        if matches!(f.does, Does::Code(..)) {
            let bad = unknown(t, again.steps());
            self.check(bad.is_none(), || at(format!("names the rule {}, which is no entry", bad.unwrap_or(""))));
        }
        self.check(r.value().map_err(|e| &e.text) == again.value().map_err(|e| &e.text) && r.grade() == again.grade(), || at("differs the second time".into()));
        if !left && !f.params.is_empty() && !matches!(f.does, Does::Means(_)) {
            let mut a = call.args().to_vec();
            a[f.prefix.len()] = Expr::sym("zz");
            let r = self.answer(&Expr::call(f.name, a));
            self.check(t.fit(&Expr::sym("zz"), f.params[0].kind) == Fit::Yes || r.value().is_ok(), || at("cannot stand with a letter in it".into()));
        }
        first.value().is_ok_and(|v| *v != *call)
    }
    /// A claim that settles the answer is not true of other values.
    fn alone(&mut self, t: &Table, f: &Form, c: &Expr) {
        let sets: Vec<_> = f.params.iter().map(|p| self.samples(t, p.kind)).collect();
        let names: Vec<_> = f.params.iter().map(|p| p.name).collect();
        for r in 0..sets.iter().map(Vec::len).max().unwrap_or(0) {
            let args: Vec<Expr> = sets.iter().map(|s| s[r % s.len()].1.clone()).map(|e| self.answer(&e).value().cloned().unwrap_or(e)).collect();
            let Ok(v) = self.answer(&f.call(args.clone())).value().cloned() else { continue };
            let mut near = vec![Expr::from(0), Expr::from(1), Expr::call("Times", vec![Expr::from(-1), v.clone()]), Expr::list(vec![])];
            if v.is_list() && !v.is_empty() {
                near.push(Expr::list(v.args()[..v.len() - 1].to_vec()));
            }
            let holds = |x: &Expr| crate::claims::prove(&put(&put(c, &names, &args), &["value"], std::slice::from_ref(x))).is_some();
            let bad = near.iter().filter_map(|x| self.answer(x).value().ok().cloned()).find(|x| *x != v && holds(x));
            let call = f.call(args.clone());
            self.check(bad.is_none(), || format!("{}, {}: the claim is just as true of {} as of {} for {}. Write Claim::Holds", f.area, f.name, bad.map_or(String::new(), |x| t.say(&x)), t.say(&v), t.say(&call)));
        }
    }
    /// The same amount, to nine digits if one is a machine number.
    fn close(&self, a: &Expr, b: &Expr) -> bool {
        let (Some(x), Some(y)) = (unit::base(a), unit::base(b)) else { return false };
        let n = |e: &Expr| self.answer(&Expr::call("N", vec![e.clone()])).value().ok().and_then(quod_area::draw::num);
        x.1 == y.1 && n(&x.0).zip(n(&y.0)).is_some_and(|(x, y)| (x - y).abs() <= 1e-9 * x.abs().max(y.abs()))
    }
    fn turned(&self, f: &Form, want: Option<&str>, given: &[(&str, Expr)]) -> Record {
        let rules = given.iter().map(|(n, x)| Expr::call("Rule", vec![Expr::str(*n), x.clone()])).collect();
        self.answer(&Expr::call("SolveFor", [Expr::str(f.name)].into_iter().chain(want.map(Expr::str)).chain([Expr::list(rules)]).collect()))
    }
    /// Asked for one letter it gives back the value it was computed from, or says that it cannot.
    fn back(&mut self, t: &Table, f: &Form, want: &str, value: &Expr, given: &[(&str, Expr)]) -> bool {
        let back = self.turned(f, Some(want), given);
        let from = given.iter().map(|g| g.0).collect::<Vec<_>>().join(" and ");
        match back.value() {
            Err(e) if e.kind == No::Unsupported => {
                self.report.gaps.push(format!("{}, {}: no answer for {want} from {from}", f.area, f.name));
                false
            }
            v => {
                let ok = v.is_ok_and(|v| self.close(v, value));
                self.check(ok, || format!("{}, {}: asked for {want} from {from} it gives {} and not {}", f.area, f.name, say(&back), t.say(value)));
                true
            }
        }
    }
    fn round(&mut self, t: &Table, f: &Form, l: &Laws, mut all: Vec<Expr>) {
        let r = self.answer(&f.call(all.clone()));
        let Ok(v) = r.value() else { return };
        all.push(v.clone());
        for k in 0..all.len() - 1 {
            let given: Vec<_> = (0..all.len()).filter(|j| *j != k).map(|j| (l.letters[j].name, all[j].clone())).collect();
            self.back(t, f, l.letters[k].name, &all[k], &given);
        }
    }
    /// The case of a system is worked out fully, all equations hold for it, and other letters lead back to it.
    fn system(&mut self, t: &Table, f: &Form, l: &Laws) {
        let at = |m: String| format!("{}, {}: {m}", f.area, f.name);
        let case: Vec<(&str, Expr)> = f.entry.case.iter().filter_map(|(n, v)| Some((*n, quod_expr::parse(v).ok()?))).collect();
        if case.is_empty() || case.len() != f.entry.case.len() || case.iter().any(|c| l.find(c.0).is_none()) {
            return self.check(false, || at("needs a case: letters with values that settle all the others".into()));
        }
        let r = self.turned(f, None, &case);
        let found: Vec<(usize, Expr)> = r.value().map_or(vec![], |v| v.args().iter().filter_map(|x| Some((l.find(x.args().first()?.as_str()?)?, x.args().get(1)?.clone()))).collect());
        let mut all: Vec<Option<Expr>> = vec![None; l.letters.len()];
        case.iter().filter_map(|(n, v)| Some((l.find(n)?, v.clone()))).chain(found).for_each(|(k, v)| all[k] = Some(v));
        if let Some(k) = all.iter().position(Option::is_none) {
            return self.check(false, || at(format!("its case does not settle {}: {}", l.letters[k].key, say(&r))));
        }
        let all: Vec<Expr> = all.into_iter().flatten().collect();
        let names: Vec<&str> = l.letters.iter().map(|x| x.name).collect();
        let base: Vec<Expr> = all.iter().filter_map(|v| Some(unit::base(v)?.0)).collect();
        for (a, b) in &l.law().equations {
            let ok = base.len() == all.len() && self.close(&put(a, &names, &base), &put(b, &names, &base));
            self.check(ok, || at(format!("{a} == {b} is wrong for its own case")));
        }
        // Choices of as many letters as the case has
        let (n, m) = (names.len(), case.len());
        let sets: Vec<u32> = (0u32..1 << n.min(20)).filter(|s| s.count_ones() as usize == m).take(60).collect();
        let (mut ways, before) = (0, self.report.gaps.len());
        for s in sets {
            let given: Vec<_> = (0..n).filter(|k| s >> k & 1 == 1).map(|k| (names[k], all[k].clone())).collect();
            if given.iter().all(|g| case.iter().any(|c| l.find(c.0) == l.find(g.0))) {
                continue;
            }
            for k in (0..n).filter(|k| s >> k & 1 == 0) {
                ways += self.back(t, f, names[k], &all[k], &given) as usize;
            }
        }
        let missing = self.report.gaps.split_off(before);
        if let Some(one) = missing.first() {
            self.report.gaps.push(format!("{one}, and {} more of {} ways", missing.len() - 1, ways + missing.len()));
        }
        self.check(ways > 0 || n == m + 1, || at("nothing but its case can be worked out".into()));
        self.worded(t, f);
        for o in ODD.iter().filter_map(|o| quod_expr::parse(o).ok()) {
            for n in &names {
                self.bare(t, f, &Expr::call("SolveFor", vec![Expr::str(f.name), Expr::list(vec![Expr::call("Rule", vec![Expr::str(*n), o.clone()])])]));
            }
        }
    }
    /// A letter first and the number later comes to the same as the number at once, or a condition says where it does not.
    fn later(&mut self, t: &Table, f: &Form, sets: &[Vec<(String, Expr)>]) {
        if matches!(f.does, Does::Known | Does::Relation(_)) {
            return;
        }
        for k in (0..f.params.len()).filter(|k| matches!(t.kinds[f.params[*k].kind].name, "Any" | "Formula") && f.params[*k].name != f.entry.binds) {
            let with = |x: &Expr| f.call(sets.iter().enumerate().map(|(j, s)| if j == k { x.clone() } else { s[0].1.clone() }).collect());
            for n in ["-3", "0", "1/2", "2"].iter().filter_map(|n| quod_expr::parse(n).ok()) {
                let z = Expr::sym("zz");
                let (now, late) = (self.answer(&with(&n)), self.answer(&Expr::call("ReplaceAll", vec![with(&z), Expr::call("Rule", vec![z.clone(), n.clone()])])));
                if let (Ok(a), Ok(b)) = (now.value(), late.value()) {
                    self.check(same(a, b) || b.is_sym("Indeterminate") || b.contains(&z), || format!("{}, {}: {} is {}, but with a letter first and {} put in later it is {}", f.area, f.name, t.say(&with(&n)), t.say(a), t.say(&n), t.say(b)));
                }
            }
        }
    }
    /// An option, or an argument with a default, that makes no difference to any example or sample is perhaps ignored. A
    /// refusal is a difference too.
    fn idle(&mut self, f: &Form, sets: &[Vec<(String, Expr)>]) {
        if !matches!(f.does, Does::Code(..) | Does::Search(..) | Does::Means(_)) {
            return;
        }
        let mut calls: Vec<Vec<Expr>> = vec![];
        for (q, _) in f.entry.examples {
            let e = if q.contains('[') { quod_expr::parse(q).ok() } else { self.s.reader.read(q).readings.into_iter().next().map(|r| r.expr) };
            e.iter().for_each(|e| e.visit(&mut |x| { calls.extend((x.head_name() == Some(f.name)).then(|| f.given(x.args())).flatten()); true }));
        }
        let n = sets.iter().map(Vec::len).max().unwrap_or(0).min(8);
        calls.extend((0..n).map(|r| sets.iter().map(|s| s[r % s.len()].1.clone()).collect()));
        for (k, p) in f.params.iter().enumerate().filter(|(_, p)| p.default.is_some()) {
            let mut tried = false;
            let used = calls.iter().any(|a| {
                let with = |x: &Expr| { let mut a = a.clone(); a[k] = x.clone(); let r = self.answer(&f.call(a)); r.value().cloned().map_err(|e| e.text.clone()) };
                let usual = p.default.as_ref().map(with);
                sets[k].iter().filter(|x| Some(&x.1) != p.default.as_ref()).any(|x| { tried = true; Some(with(&x.1)) != usual })
            });
            if !used {
                let m = if tried { "changes nothing in any example or sample, so it may be ignored" } else { "was never tried, because its kind has no sample but the default" };
                self.report.gaps.push(format!("{}, {}: {} {m}", f.area, f.name, p.name));
            }
        }
    }
    /// One senseless argument at a time.
    fn odd(&mut self, t: &Table, f: &Form, sets: &[Vec<(String, Expr)>]) {
        for k in 0..f.params.len() {
            for o in ODD.iter().filter_map(|o| quod_expr::parse(o).ok()) {
                let args = sets.iter().enumerate().map(|(j, s)| if j == k { o.clone() } else { s[0].1.clone() }).collect();
                self.bare(t, f, &f.call(args));
            }
        }
    }
    /// The phrases of a formula, with a sample for each of its letters.
    fn worded(&mut self, t: &Table, f: &Form) {
        let sets: Vec<_> = f.holes().iter().map(|h| self.samples(t, h.1)).collect();
        for r in 0..2 {
            if let Some(pick) = sets.iter().map(|s| s.get(r % s.len().max(1))).collect::<Option<Vec<_>>>() {
                self.phrases(t, f, &pick);
            }
        }
    }
    /// What an author wrote as a phrase has to come back to this entry, whatever other areas say.
    fn phrases(&mut self, t: &Table, f: &Form, pick: &[&(String, Expr)]) {
        for (_, p) in f.phrases.iter().skip(f.named()) {
            let s = wording(p, &f.names(), &|k| pick[k].0.clone());
            let r = self.s.reader.read(&s).readings;
            let mine = |x: &crate::read::Reading| x.form.is_some_and(|k| std::ptr::eq(t.at(k), f));
            self.check(r.iter().any(mine), || format!("{}, {}: \"{s}\" is read as {}", f.area, f.name, r.first().map_or("nothing".into(), |r| r.expr.to_string())));
            if r.len() > 1 && !self.report.open.contains(&s) {
                self.report.open.push(s);
            }
        }
    }
}
/// The kernel leaves some calls as they are, which is no answer and not the author's doing. `Sqrt[2]` is one.
fn left(t: &Table, f: &Form, v: &Expr) -> bool {
    matches!(f.does, Does::Known) && v.head_name() == Some(f.name) && t.fit(v, f.gives) != Fit::Yes
}
/// Machine numbers agree to nine digits, everything else exactly; also inside quantities and lists.
fn same(a: &Expr, b: &Expr) -> bool {
    // Of measurements, the value and the error. Where the error comes from has a name of its own in every session.
    if let (Some([v, s, ..]), Some([w, t, ..])) = (a.args_of("Around"), b.args_of("Around")) {
        let n = |e: &Expr| quod_area::draw::num(e).unwrap_or(f64::NAN);
        let size = n(v).abs().max(n(w).abs()) + n(s).abs().max(n(t).abs());
        return (n(v) - n(w)).abs() <= 1e-9 * size && (n(s) - n(t)).abs() <= 1e-9 * size || size == 0.0;
    }
    match (a.as_real(), b.as_real().or(b.as_rat().map(|r| r.to_f64()))) {
        (Some(x), Some(y)) => (x - y).abs() <= 1e-9 * x.abs().max(y.abs()),
        _ => a == b || !a.is_atom() && a.head() == b.head() && a.len() == b.len() && a.args().iter().zip(b.args()).all(|(a, b)| same(a, b)),
    }
}
/// A sentence with a gap that nobody filled: `{name}`.
fn gap(t: &str) -> bool {
    t.split('{').skip(1).any(|p| p.split_once('}').is_some_and(|(n, _)| n.len() > 1 && n.bytes().all(|b| b.is_ascii_lowercase())))
}
/// A measurement that a law mentions twice is one measurement: it gets a name.
fn origin(e: &Expr, k: usize) -> Expr {
    e.rebuild_with(&|_| None, &mut |t| match t.args_of("Around") {
        Some([v, s]) => Expr::call("Around", vec![v.clone(), s.clone(), Expr::str(format!("sample {k}"))]),
        _ => t,
    })
}
/// The dimension of a formula; `None` if it adds different things.
pub(crate) fn dims(e: &Expr, of: &dyn Fn(&str) -> Option<unit::Dim>) -> Option<unit::Dim> {
    if e.is_number() {
        return Some(unit::NONE);
    }
    if let Some(s) = e.as_sym() {
        return if quod_expr::is_constant_sym(s) { Some(unit::NONE) } else { of(s.name()) };
    }
    let a = e.args();
    match e.head_name()? {
        "Quantity" => unit::of(e).map(|u| unit::si(u.dim)),
        "Plus" => {
            let d = dims(&a[0], of)?;
            a.iter().all(|x| dims(x, of) == Some(d)).then_some(d)
        }
        "Times" => a.iter().try_fold(unit::NONE, |mut s, x| {
            let d = dims(x, of)?;
            (0..s.len()).for_each(|k| s[k] += d[k]);
            Some(s)
        }),
        "Power" => {
            let d = dims(&a[0], of)?;
            // Growth has a letter in the exponent: (1 + p)^n
            if d == unit::NONE {
                return (dims(&a[1], of)? == unit::NONE).then_some(d);
            }
            let n = a[1].as_rat()?;
            let (p, q) = (n.num().to_i64()? as i32, n.den().to_i64()? as i32);
            d.iter().all(|x| x * p % q == 0).then(|| d.map(|x| x * p / q))
        }
        "Sqrt" => dims(&Expr::call("Power", vec![a[0].clone(), Expr::frac(1, 2)]), of),
        "Sin" | "Cos" | "Tan" | "ArcSin" | "ArcCos" | "ArcTan" | "Sinh" | "Cosh" | "Tanh" | "Exp" | "Log" => (dims(&a[0], of)? == unit::NONE).then_some(unit::NONE),
        _ => None,
    }
}
/// The questions of all areas with the call each is read as, to see from one build to the next what has changed.
pub fn readings(r: &Reader) -> HashMap<&'static str, Vec<String>> {
    r.table.areas.iter().flat_map(|a| a.all()).flat_map(|e| e.examples).filter(|e| !e.0.contains('[')).map(|e| (e.0, r.read(e.0).readings.iter().map(|x| x.expr.to_string()).collect())).collect()
}
