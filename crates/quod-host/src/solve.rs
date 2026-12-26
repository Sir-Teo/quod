//! Formulas and systems of formulas: whatever is given, everything that follows from it.
//!
//! An equation in which one letter is left is turned round for that letter, which is quick and says which root it took.
//! Where that is no single step, or where two or three letters are left in as many equations, the Solve of the kernel is
//! asked. Each of its answers is followed to the end: one that contradicts another equation, or a length below 0, is
//! dropped. If several are left (two triangles with the same two sides and angle) they are all named, and none is chosen.
use crate::link::{granted, inside_note};
use crate::table::{conditions, put, Fit, Form, Table};
use quod_area::{unit, Basis as By, Body, Entry};
use quod_expr::Expr;
use quod_kernel::{Cx, Kind, Step, Stop};
use std::sync::OnceLock;

pub struct Letter {
    pub name: &'static str,
    pub words: Vec<&'static str>,
    pub kind: usize,
    /// That of its kind.
    pub unit: &'static str,
    /// How it is called in answers: `radius`, or `side a` where three of them have the same word.
    pub key: String,
}
pub struct Laws {
    pub letters: Vec<Letter>,
    entry: &'static Entry,
    /// For a formula with a result, the name of that: `KineticEnergy == m v^2/2`.
    name: Option<&'static str>,
    law: OnceLock<Law>,
}
#[derive(Default)]
pub struct Law {
    pub equations: Vec<(Expr, Expr)>,
    /// The equations and statements as they were written, with the units of their constants.
    pub raw: Vec<Expr>,
    /// Where they hold, with the text for people.
    pub valid: Vec<(Expr, String)>,
    /// Do they hold for numbers without units? Only where nothing but lengths and angles occurs.
    pub bare: bool,
    /// Why there are no equations.
    pub fault: Option<String>,
}
impl Laws {
    pub fn new(entry: &'static Entry, name: Option<&'static str>, letters: Vec<Letter>) -> Laws {
        Laws { letters, entry, name, law: OnceLock::new() }
    }
    pub fn find(&self, n: &str) -> Option<usize> {
        self.letters.iter().position(|l| l.name == n || l.key == n)
    }
    /// The equations, read when they are first needed.
    pub fn law(&self) -> &Law {
        self.law.get_or_init(|| self.read().unwrap_or_else(|m| Law { fault: Some(m), ..Default::default() }))
    }
    fn read(&self) -> Result<Law, String> {
        let read = |s: &str| quod_expr::parse(s).map_err(|m| format!("{s}: {}", m.msg));
        let texts = match self.entry.body { Body::Relation(f) => vec![f], Body::System(_, v) => v.to_vec(), _ => vec![] };
        let mut raw = texts.into_iter().map(read).collect::<Result<Vec<_>, _>>()?;
        let equations = raw.iter().map(|q| match (self.name, q.args_of("Equal")) {
            (Some(n), _) => Ok((Expr::sym(n), unit::plain(q))),
            (_, Some([a, b])) => Ok((unit::plain(a), unit::plain(b))),
            _ => Err(format!("{q} is not an equation a == b")),
        }).collect::<Result<Vec<_>, _>>()?;
        let valid = conditions(self.entry)?;
        let known = |x: &Expr| !x.any(&mut |t| t.as_sym().is_some_and(|s| s.name().starts_with(char::is_lowercase) && !self.letters.iter().any(|l| l.name == s.name())));
        if let Some((a, b)) = equations.iter().find(|q| !known(&q.0) || !known(&q.1)) {
            return Err(format!("{a} == {b} has a letter that is not in the list"));
        }
        if let Some(x) = valid.iter().find(|v| !known(&v.0)) {
            return Err(format!("{} has a letter that is not in the list", x.0));
        }
        raw.extend(self.entry.valid.iter().filter_map(|v| quod_expr::parse(v).ok()));
        // Numbers without units are allowed where nothing but lengths and angles occurs
        let flat = |l: &Letter| unit::unit(l.unit).is_some_and(|u| unit::si(u.dim)[1..].iter().all(|d| *d == 0));
        let own = |x: &Expr| x.any(&mut |t| t.head_name() == Some("Quantity") && unit::of(t).is_none_or(|u| unit::si(u.dim) != unit::NONE));
        let bare = self.letters.iter().all(flat) && !raw.iter().any(own);
        Ok(Law { equations, raw, valid, bare, fault: None })
    }
}
type R<T> = Result<T, Stop>;

fn call(h: &str, v: Vec<Expr>) -> Expr {
    Expr::call(h, v)
}
/// In which units the answers are: those of the kinds, or powers of the one unit of length that was given.
struct Look {
    length: Option<String>,
    coin: Option<&'static str>,
    bare: bool,
}
impl Look {
    fn of(l: &Laws, cx: &Cx, given: &[(usize, Expr)], t: &Table) -> R<Look> {
        let mut look = Look { length: None, coin: None, bare: false };
        let mut units = false;
        // A friction coefficient has no unit whatever the others have, so it says nothing about them
        for (k, e) in given.iter().filter(|g| !t.pure(l.letters[g.0].kind)) {
            let Some(u) = unit::of(e) else { return cx.refuse(Kind::Input, format!("The unit in {} is not known here", t.say(e))) };
            let angle = unit::unit(t.kinds[l.letters[*k].kind].def.unit).is_some_and(|u| u.dim != unit::NONE && unit::si(u.dim) == unit::NONE);
            let plain = e.args_of("Quantity").is_none();
            if plain && (angle || !l.law().bare) {
                return cx.refuse(Kind::Input, format!("The {} needs a unit, such as {}", l.letters[*k].key, t.kinds[l.letters[*k].kind].def.samples.first().map_or("", |s| s.0)));
            }
            if !angle {
                look.bare |= plain;
                units |= !plain;
            }
            if let Some(c) = u.coin {
                if look.coin.is_some_and(|d| d != c) {
                    return cx.refuse(Kind::Input, "Two currencies need a rate of exchange and its day");
                }
                look.coin = Some(c);
            }
            let text = e.args_of("Quantity").and_then(|a| a[1].as_str()).unwrap_or("");
            let name = text.split(['^', '²', '³']).next().unwrap_or("");
            if look.length.is_none() && u.dim[0] > 0 && u.dim[1..].iter().all(|d| *d == 0) && unit::unit(name).is_some_and(|n| n.dim[0] == unit::WHOLE) && !name.contains(['*', '/', ' ']) {
                look.length = Some(name.into());
            }
            // 50 cm^2 give a side in cm, and so do 500 ml
            if look.length.is_none() && matches!(text, "ml" | "cl" | "l") {
                look.length = Some("cm".into());
            }
        }
        if look.bare && units {
            return cx.refuse(Kind::Input, "Some of these numbers have a unit and others have none. Write it with all of them");
        }
        Ok(look)
    }
    fn show(&self, cx: &mut Cx, t: &Table, l: &Laws, kind: usize, v: &Expr) -> R<Expr> {
        let mut u = t.kinds[kind].def.unit.to_string();
        let Some(k) = unit::unit(&u) else { return Ok(v.clone()) };
        let flat = k.dim[0] > 0 && k.dim[0] % unit::WHOLE == 0 && k.dim[1..].iter().all(|d| *d == 0);
        if self.bare && flat {
            return Ok(v.clone());
        }
        if let (Some(n), true) = (self.length.as_ref().filter(|_| l.law().bare), flat) {
            u = if k.dim[0] == unit::WHOLE { n.clone() } else { format!("{n}^{}", k.dim[0] / unit::WHOLE) };
        } else {
            // Of several that fit the largest in which the number is not below 1, or the last: 0.0000001 F is 100 nF
            let fit: Vec<(&str, f64)> = l.entry.units.iter().filter_map(|n| unit::unit(n).filter(|u| u.dim == k.dim).map(|u| (*n, u.factor.to_f64()))).collect();
            let x = if fit.len() > 1 { number(cx, v)?.map(f64::abs).filter(|x| *x > 0.0) } else { None };
            if let Some(n) = x.map_or(fit.first(), |x| fit.iter().find(|n| n.1 <= x * (1.0 + 1e-12)).or(fit.last())) {
                u = n.0.to_string();
            }
        }
        u = u.replace("XXX", self.coin.unwrap_or("XXX"));
        let Some(k) = unit::unit(&u).filter(|_| !u.is_empty()) else { return Ok(v.clone()) };
        Ok(unit::quantity(cx.value(&k.show(v.clone()))?, &u))
    }
}
/// `want`, or everything that can be found, as pairs of letter and value.
pub fn solve(cx: &mut Cx, t: &Table, f: &Form, l: &Laws, given: Vec<(usize, Expr)>, want: Option<usize>) -> R<Vec<(usize, Expr)>> {
    if let Some(m) = &l.law().fault {
        return cx.refuse(Kind::Unsupported, format!("The formulas of {} cannot be read: {m}", f.name));
    }
    let look = Look::of(l, cx, &given, t)?;
    let names: Vec<&str> = l.letters.iter().map(|x| x.name).collect();
    let mut known: Vec<Option<Expr>> = vec![None; names.len()];
    for (k, e) in &given {
        match (t.fit(e, l.letters[*k].kind), unit::base(e)) {
            (Fit::Yes, Some(b)) => known[*k] = Some(cx.value(&b.0)?),
            (_, Some(b)) if look.bare && !t.pure(l.letters[*k].kind) && e.as_str().is_none() && !e.is_list() && b.1 == unit::NONE => known[*k] = Some(e.clone()),
            _ => return cx.refuse(Kind::Input, format!("{} has to be {}, and is {}", l.letters[*k].key, t.describe(l.letters[*k].kind), t.say(e))),
        }
    }
    for k in 0..known.len() {
        if let Some(v) = known[k].clone() {
            match least(cx, t, l, k, &v)? { Ok(p) => p.map_or(Ok(()), |p| cx.need(p))?, Err(m) => return cx.refuse(Kind::Undefined, m) }
        }
    }
    let start = State { done: vec![false; l.law().equations.len()], known, notes: vec![], steps: vec![], needs: vec![] };
    let run = Run { t, l, names: &names, want };
    let mut ends = match run.follow(cx, start, 0)? { Ok(v) => v, Err((kind, text)) => return cx.refuse(kind, text) };
    // The same answers on two ways are one
    let mut k = 0;
    while k < ends.len() {
        if (0..k).any(|j| run.agree(cx, &ends[j], &ends[k]).unwrap_or(false)) { ends.remove(k); } else { k += 1 }
    }
    let mut known = ends[0].known.clone();
    if ends.len() > 1 {
        let mut open: Vec<(usize, String)> = vec![];
        for k in 0..names.len() {
            let mut all: Vec<Expr> = vec![];
            for v in ends.iter().filter_map(|e| e.known[k].as_ref()) {
                if !all.iter().any(|w| near(cx, w, v)) {
                    all.push(v.clone());
                }
            }
            if all.len() > 1 {
                known[k] = None;
                let mut v = vec![];
                for x in &all {
                    let q = look.show(cx, t, l, l.letters[k].kind, x)?;
                    let (whole, q) = (t.say(&q), cx.value(&call("N", vec![q]))?);
                    let short = q.rebuild_with(&|t| t.as_real().and_then(|x| format!("{x:.5e}").parse().ok()).map(Expr::real), &mut |t| t);
                    v.push(if whole.chars().count() < 16 { whole } else { format!("about {}", t.say(&short)) });
                }
                open.push((k, format!("{} for the {}", v.join(" and "), l.letters[k].key)));
            }
        }
        let first = open.iter().find(|x| want.is_none_or(|w| x.0 == w));
        let rest = want.is_none() && (0..names.len()).any(|k| known[k].is_some() && !given.iter().any(|g| g.0 == k));
        match first {
            Some((_, m)) if rest => cx.note(format!("there is more than one answer: {m}. What depends on it is left out")),
            Some((_, m)) => return cx.refuse(Kind::Unsupported, format!("There is more than one answer: {m}. One more value decides")),
            None => {}
        }
    }
    let end = ends.swap_remove(0);
    end.notes.into_iter().for_each(|n| cx.note(n));
    // Only the steps that lead to what was asked for: from the last one back
    let mut needed = want.map(|k| vec![Expr::sym(names[k])]);
    let mut steps: Vec<Step> = end.steps.into_iter().rev().filter(|s| needed.as_mut().is_none_or(|n| { let on = n.contains(&s.to.args()[0]); if on { n.extend(s.from.variables()) } on })).collect();
    while let Some(mut s) = steps.pop() {
        // The formula as its author wrote it, and the value in the units of the question
        if let Some(j) = l.law().equations.iter().position(|q| s.from.args() == [q.0.clone(), q.1.clone()]) {
            let raw = &l.law().raw[j];
            s.from = if raw.args_of("Equal").is_some() { raw.clone() } else { call("Equal", vec![l.law().equations[j].0.clone(), raw.clone()]) };
        }
        if let Some(k) = names.iter().position(|n| s.to.args()[0].is_sym(n)) {
            s.to = call("Equal", vec![s.to.args()[0].clone(), look.show(cx, t, l, l.letters[k].kind, &s.to.args()[1])?]);
        }
        cx.step(s);
    }
    for p in end.needs {
        cx.need(p)?;
    }
    inside_note(cx, f);
    cx.rests_on(granted(f, By::Exact));
    let mut out = vec![];
    for k in 0..known.len() {
        if want.is_none_or(|w| w == k) && !given.iter().any(|g| g.0 == k && want.is_none()) {
            if let Some(v) = &known[k] {
                out.push((k, look.show(cx, t, l, l.letters[k].kind, v)?));
            }
        }
    }
    if let (Some(w), true) = (want, out.is_empty()) {
        let have: Vec<_> = given.iter().map(|g| l.letters[g.0].key.as_str()).collect();
        return cx.refuse(Kind::Unsupported, format!("The {} cannot be found here from {}", l.letters[w].key, if have.is_empty() { "nothing".into() } else { have.join(" and ") }));
    }
    Ok(out)
}
/// How far one way has come.
#[derive(Clone)]
struct State {
    known: Vec<Option<Expr>>,
    done: Vec<bool>,
    notes: Vec<String>,
    steps: Vec<Step>,
    needs: Vec<Expr>,
}
/// Why the values of one way do not go together.
type Bad = (Kind, String);
struct Run<'a> {
    t: &'a Table,
    l: &'a Laws,
    names: &'a [&'static str],
    want: Option<usize>,
}
/// So many answers of one equation are followed, and so deep.
const WAYS: usize = 6;
const DEEP: usize = 3;
impl Run<'_> {
    fn within(&self, e: &Expr, s: &State) -> Expr {
        let (n, v): (Vec<&str>, Vec<Expr>) = self.names.iter().zip(&s.known).filter_map(|(n, v)| Some((*n, v.clone()?))).unzip();
        put(e, &n, &v)
    }
    /// An equation as its author wrote it, with units: `alpha + beta + gamma = 180 deg`.
    fn said(&self, j: usize) -> String {
        let (a, b) = &self.l.law().equations[j];
        let q = self.l.law().raw.get(j).filter(|q| q.args_of("Equal").is_some()).cloned().unwrap_or_else(|| call("Equal", vec![a.clone(), b.clone()]));
        let q = q.rebuild_with(&|t| t.args_of("Quantity").map(|_| Expr::sym(&self.t.say(t))), &mut |t| t);
        q.to_string().replace(" == ", " = ")
    }
    fn open(&self, j: usize, s: &State) -> Vec<usize> {
        let (a, b) = &self.l.law().equations[j];
        (0..self.names.len()).filter(|k| s.known[*k].is_none() && (a.contains(&Expr::sym(self.names[*k])) || b.contains(&Expr::sym(self.names[*k])))).collect()
    }
    /// `v` for the letter `k`, if there is such a thing.
    fn take(&self, cx: &mut Cx, s: &mut State, k: usize, v: Expr) -> R<Result<(), Bad>> {
        let key = &self.l.letters[k].key;
        if v.any(&mut |t| t.is_sym("Indeterminate")) {
            return Ok(Err((Kind::Undefined, format!("Any {key} fits these values, so they do not settle it"))));
        }
        if !real(cx, &v)? {
            return Ok(Err((Kind::Undefined, format!("No {key} fits these values"))));
        }
        match least(cx, self.t, self.l, k, &v)? { Ok(p) => s.needs.extend(p), Err(m) => return Ok(Err((Kind::Undefined, m))) }
        s.known[k] = Some(v);
        Ok(Ok(()))
    }
    /// All ways to the end that contradict nothing. If there is none, why.
    fn follow(&self, cx: &mut Cx, mut s: State, deep: usize) -> R<Result<Vec<State>, Bad>> {
        loop {
            let mut found = false;
            for (j, (a, b)) in self.l.law().equations.iter().enumerate() {
                if s.done[j] {
                    continue;
                }
                match self.open(j, &s)[..] {
                    [] => {
                        s.done[j] = true;
                        let (x, y) = (self.within(a, &s), self.within(b, &s));
                        if differ(cx, &x, &y)? {
                            return Ok(Err((Kind::Undefined, format!("These values contradict each other: {}", self.said(j)))));
                        }
                    }
                    [k] => {
                        let x = Expr::sym(self.names[k]);
                        let turned = match (a.contains(&x), b.contains(&x)) { (true, false) => isolate(a, &x, b.clone()), (false, true) => isolate(b, &x, a.clone()), _ => None };
                        let Some((v, root)) = turned else { continue };
                        let v = cx.value(&self.within(&v, &s))?;
                        if let Err(m) = self.take(cx, &mut s, k, v.clone())? {
                            return Ok(Err(m));
                        }
                        if root && self.t.kinds[self.l.letters[k].kind].def.least != "0" {
                            s.notes.push(format!("the positive value of {} is taken", self.l.letters[k].key));
                        }
                        if cx.explains() {
                            s.steps.push(Step::new("solve-for", call("Equal", vec![a.clone(), b.clone()]), call("Equal", vec![x, v])));
                        }
                        (s.done[j], found) = (true, true);
                    }
                    _ => {}
                }
            }
            if !found {
                break;
            }
        }
        if deep < DEEP && self.want.is_none_or(|w| s.known[w].is_none()) && s.known.iter().any(Option::is_none) {
            if let Some((sets, js)) = self.asked(cx, &s)? {
                let mut ends: Vec<State> = vec![];
                let mut bad = (Kind::Undefined, "Nothing fits these values".to_string());
                for set in sets {
                    let mut next = s.clone();
                    js.iter().for_each(|j| next.done[*j] = true);
                    let mut ok = Ok(());
                    for (k, v) in set {
                        ok = self.take(cx, &mut next, k, v)?;
                        if ok.is_err() {
                            break;
                        }
                    }
                    match ok { Ok(()) => match self.follow(cx, next, deep + 1)? { Ok(v) => ends.extend(v), Err(m) => bad = m }, Err(m) => bad = m }
                }
                return Ok(if ends.is_empty() { Err(bad) } else { Ok(ends) });
            }
        }
        for (p, text) in &self.l.law().valid {
            if self.names.iter().zip(&s.known).all(|(n, v)| v.is_some() || !p.contains(&Expr::sym(n))) {
                let p = unit::middle(&self.within(p, &s));
                match cx.decide(&p) {
                    Some(true) => {}
                    None if !cx.value(&p)?.is_sym("False") => s.needs.push(p),
                    _ => return Ok(Err((Kind::Undefined, format!("This holds only where {text}")))),
                }
            }
        }
        Ok(Ok(vec![s]))
    }
    /// One, two or three equations with as many open letters, solved by the kernel: every answer as pairs of letter and
    /// value, and which equations they were. `None` if there are none or it does not know.
    #[allow(clippy::type_complexity)]
    fn asked(&self, cx: &mut Cx, s: &State) -> R<Option<(Vec<Vec<(usize, Expr)>>, Vec<usize>)>> {
        let left: Vec<(usize, Vec<usize>)> = (0..s.done.len()).filter(|j| !s.done[*j]).map(|j| (j, self.open(j, s))).take(12).collect();
        for n in 1..=3 {
            for set in (1u32..1 << left.len()).filter(|m| m.count_ones() == n) {
                let js: Vec<usize> = (0..left.len()).filter(|k| set >> k & 1 == 1).collect();
                let mut open: Vec<usize> = js.iter().flat_map(|k| left[*k].1.clone()).collect();
                open.sort();
                open.dedup();
                if open.len() != n as usize {
                    continue;
                }
                let js: Vec<usize> = js.into_iter().map(|k| left[k].0).collect();
                let mut eqs: Vec<Expr> = vec![];
                for j in &js {
                    let (a, b) = &self.l.law().equations[*j];
                    eqs.push(call("Equal", vec![cx.value(&self.within(a, s))?, cx.value(&self.within(b, s))?]));
                }
                // Several equations only with numbers whose zeros are seen at once: Cos[Pi - ArcCos[3/5] - ArcCos[4/5]] is one,
                // and a solver that takes it for something else loses answers. Other unknowns than the letters of this formula
                // are left alone.
                let deep = |t: &Expr| t.as_real().is_some() || !t.is_atom() && !matches!(t.head_name(), Some("Plus" | "Times" | "Power" | "Equal"));
                if n > 1 && eqs.iter().any(|q| q.any(&mut |t| deep(t))) || eqs.iter().flat_map(Expr::variables).any(|v| !self.names.contains(&v.to_string().as_str())) {
                    continue;
                }
                let letters: Vec<Expr> = open.iter().map(|k| Expr::sym(self.names[*k])).collect();
                let q = if n == 1 { call("Solve", vec![eqs[0].clone(), letters[0].clone()]) } else { call("Solve", vec![Expr::list(eqs), Expr::list(letters)]) };
                let Ok(v) = cx.attempt(&q, 20_000_000)? else { continue };
                if let Some(sets) = self.answers(cx, &v, &open)? {
                    return Ok(Some((sets, js)));
                }
            }
        }
        Ok(None)
    }
    /// `{{r -> 2}, {r -> -2}}`, with every angle from 0 to 180 degrees in place of `Pi/6 + 2 Pi C[1]`.
    fn answers(&self, cx: &mut Cx, v: &Expr, open: &[usize]) -> R<Option<Vec<Vec<(usize, Expr)>>>> {
        let mut out = vec![];
        for one in v.is_list().then(|| v.args()).into_iter().flatten() {
            if !one.is_list() || one.len() != open.len() {
                return Ok(None);
            }
            let mut all = vec![vec![]];
            for r in one.args() {
                let Some((k, x)) = r.args_of("Rule").and_then(|a| Some((*open.iter().find(|k| a[0].is_sym(self.names[**k]))?, a.get(1)?.clone()))) else { return Ok(None) };
                let mut vals = vec![x.clone()];
                if x.any(&mut |t| t.head_name() == Some("C")) {
                    let angle = unit::unit(self.t.kinds[self.l.letters[k].kind].def.unit).is_some_and(|u| u.dim == unit::made("rad"));
                    if !angle || one.len() > 1 {
                        return Ok(None);
                    }
                    vals.clear();
                    for turn in -1..=1 {
                        let x = x.rebuild_with(&|t| (t.head_name() == Some("C")).then(|| Expr::from(turn)), &mut |t| t);
                        let x = cx.value(&x)?;
                        if number(cx, &x)?.is_some_and(|x| (0.0..=std::f64::consts::PI).contains(&x)) {
                            vals.push(x);
                        }
                    }
                }
                // Something else than a value, such as Root[..]
                if vals.iter().any(|x| x.any(&mut |t| open.iter().any(|k| t.is_sym(self.names[*k])))) {
                    return Ok(None);
                }
                all = all.iter().flat_map(|a: &Vec<(usize, Expr)>| vals.iter().map(move |v| a.iter().cloned().chain([(k, v.clone())]).collect())).collect();
            }
            out.extend(all);
        }
        // An empty list says that nothing solves it
        Ok((v.is_list() && out.len() <= WAYS).then_some(out))
    }
    /// Are these the same values for everything?
    fn agree(&self, cx: &mut Cx, a: &State, b: &State) -> R<bool> {
        Ok(a.known.iter().zip(&b.known).all(|(x, y)| match (x, y) { (Some(x), Some(y)) => near(cx, x, y), (None, None) => true, _ => false }))
    }
}
fn near(cx: &mut Cx, a: &Expr, b: &Expr) -> bool {
    a == b || !differ(cx, a, b).unwrap_or(true)
}
/// No length below 0, no temperature below 0 K, no third of a tooth. What has to be assumed for that, or why it cannot be.
fn least(cx: &mut Cx, t: &Table, l: &Laws, k: usize, v: &Expr) -> R<Result<Option<Expr>, String>> {
    let d = &t.kinds[l.letters[k].kind].def;
    if t.kinds[l.letters[k].kind].name == "Integer" && match v.as_rat() { Some(r) => !r.is_int(), None => number(cx, v)?.is_some_and(|x| (x - x.round()).abs() > 1e-9 * x.abs().max(1.0)) } {
        return Ok(Err(format!("The {} would be {v}, and it can only be a whole number", l.letters[k].key)));
    }
    let Some(low) = unit::exact(d.least).and_then(|x| Some(unit::unit(d.unit)?.base(x))) else { return Ok(Ok(None)) };
    let p = call("GreaterEqual", vec![unit::middle(v), low]);
    Ok(match cx.decide(&p) {
        Some(true) => Ok(None),
        None if !cx.value(&p)?.is_sym("False") => Ok(Some(p)),
        _ => Err(format!("The {} would be below {} {}, and there is no such thing", l.letters[k].key, d.least, d.unit)),
    })
}
/// The value as a machine number, if it has no letters.
fn number(cx: &mut Cx, v: &Expr) -> R<Option<f64>> {
    let v = &unit::middle(v);
    // As a program, because this only looks whether something is wrong: asking the kernel for N would mark an exact answer
    // as one of machine numbers.
    if let Some(x) = cx.compile(std::slice::from_ref(v), &[]).ok().and_then(|p| p.run::<f64>(&[])) {
        return Ok(x.first().copied());
    }
    let n = cx.value(&call("N", vec![v.clone()]))?;
    Ok(n.as_real().or(n.as_rat().map(|r| r.to_f64())))
}
/// Taking a root can lead to something that is no answer, and so can figures that contradict each other.
fn real(cx: &mut Cx, v: &Expr) -> R<bool> {
    let v = &unit::middle(v);
    let odd = |t: &Expr| ["I", "Indeterminate", "Infinity", "ComplexInfinity"].iter().any(|s| t.is_sym(s));
    if v.any(&mut |t| odd(t)) {
        return Ok(false);
    }
    Ok(!v.variables().is_empty() || number(cx, v)?.is_some_and(f64::is_finite))
}
/// Are the two certainly different numbers?
fn differ(cx: &mut Cx, a: &Expr, b: &Expr) -> R<bool> {
    let (a, b) = (&unit::middle(a), &unit::middle(b));
    let q = cx.value(&call("Equal", vec![a.clone(), b.clone()]))?;
    if q.is_sym("True") || q.is_sym("False") {
        let far = match (number(cx, a)?, number(cx, b)?) { (Some(x), Some(y)) => (x - y).abs() > 1e-9 * x.abs().max(y.abs()), _ => true };
        // Machine numbers that agree to nine digits are the same measurement
        let rough = a.any(&mut |t| t.as_real().is_some()) || b.any(&mut |t| t.as_real().is_some());
        return Ok(q.is_sym("False") && (far || !rough));
    }
    Ok(match (number(cx, a)?, number(cx, b)?) { (Some(x), Some(y)) => (x - y).abs() > 1e-9 * x.abs().max(y.abs()).max(1e-300), _ => false })
}
/// Undo the operations around the one place where `x` stands. The flag says that a positive root was chosen.
pub fn isolate(e: &Expr, x: &Expr, mut to: Expr) -> Option<(Expr, bool)> {
    let (mut e, mut root) = (e.clone(), false);
    while e != *x {
        let a = e.args().to_vec();
        let k = a.iter().position(|t| t.contains(x)).filter(|k| a.iter().skip(k + 1).all(|t| !t.contains(x)))?;
        let rest = || a.iter().enumerate().filter(|(j, _)| *j != k).map(|p| p.1.clone()).collect::<Vec<_>>();
        let pow = |b: Expr, n: Expr| call("Power", vec![b, n]);
        to = match e.head_name()? {
            "Plus" => call("Plus", vec![to, call("Times", vec![Expr::from(-1), call("Plus", rest())])]),
            "Times" => call("Times", vec![to, pow(call("Times", rest()), Expr::from(-1))]),
            "Power" if k == 0 => {
                root |= a[1].as_i64().is_none_or(|n| n % 2 == 0);
                pow(to, pow(a[1].clone(), Expr::from(-1)))
            }
            "Sqrt" => pow(to, Expr::from(2)),
            // Angles are looked for between 0 and 180 degrees, where a cosine has one answer. A sine has two: that is for `asked`.
            "Cos" => call("ArcCos", vec![to]),
            _ => return None,
        };
        e = a[k].clone();
    }
    Some((to, root))
}
