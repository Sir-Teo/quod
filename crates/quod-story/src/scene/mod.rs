//! Stories of one kind, each with a small grammar of its own in `data/scenes`: two who meet, a tank that runs dry, a number that is
//! looked for. The great grammar comes first; these read what it leaves. Every word of the story has to fit a rule of the same
//! scene, every number that was told has to have its part in the answer, and all ways to read it have to give the same.
mod find;
mod table;
use crate::judge::{text, Found};
use crate::lex::{int, sentences, Kind, Sentence, Token};
use crate::solve::{solve, Poly, Used, Whole};
use crate::words::{book, dim, Dims, Unit};
use crate::world::{Ask, Form, From, Span, Val, World};
use crate::{say, Line, Reading};
use find::{dims_of, Env, Finder, Got, Topic};
use quod_num::Rat;
use std::collections::BTreeMap;
use table::{names, needs, sheets, Act, Expr, Rule, Scene, Sheet};

const MOST: usize = 48;
#[derive(Clone, Debug, Default, PartialEq)]
struct State {
    w: World,
    vals: BTreeMap<String, Vec<Val>>,
    topics: Vec<Topic>,
    /// Equations that were needed to work out a power or a rounded number
    used: Used,
    roles: BTreeMap<String, String>,
    /// Every number that was told, by its place, with the equations it went into: one of them has to carry the answer
    told: BTreeMap<String, (String, Used)>,
    clause: usize,
}
/// The rule does not fit: something is told twice, or not told at all
struct Off;
type Res<T> = Result<T, Off>;

impl State {
    fn key(name: &str, of: &Option<String>, env: &Env) -> Res<String> {
        let Some(i) = of else { return Ok(name.into()) };
        if let Some(i) = i.strip_prefix('^') {
            let Some((_, Got::K(k))) = env.iter().find(|x| x.0 == i) else { return Err(Off) };
            return book().fact(k, "pair").map(|k| format!("{name}[{k}]")).ok_or(Off);
        }
        match env.iter().find(|x| x.0 == *i) { Some((_, Got::K(k))) => Ok(format!("{name}[{k}]")), Some(_) => Err(Off), None => Ok(format!("{name}[{i}]")) }
    }
    /// Is this told, or for `g` any of the `g[..]`?
    fn has(&self, key: &str) -> bool {
        self.vals.contains_key(key) || !key.contains('[') && self.vals.keys().any(|k| k.strip_prefix(key).is_some_and(|r| r.starts_with('[')))
    }
    fn call(s: &Scene, key: &str) -> String {
        let (n, of) = key.split_once('[').unwrap_or((key, ""));
        let n = s.names.get(n).map_or(n.replace('_', " "), |n| n.split(" : ").next().unwrap_or(n).to_string());
        let of = match of.trim_end_matches(']') { "i" => "me", "we" => "us", x => x };
        let k = book().sense(of, "name").map_or(of.to_string(), |_| { let mut c = of.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) });
        match (n.contains('_') || n.contains('*'), of.is_empty()) { (true, _) => n.replace('*', &k), (_, true) => n, _ => format!("{n} of {k}") }
    }
    /// What a quantity measures that may be looked for before it is told: `name a = the age of * : n`
    fn hidden(&self, s: &Scene, name: &str) -> Option<Dims> {
        let (_, k) = s.names.get(name)?.rsplit_once(" : ")?;
        // What the story measures: euros, or a plain number
        if k.trim() == "any" { return Some(self.w.units.iter().find(|u| u.dims != dim("time") && u.dims != dim("year")).map_or(Dims::new(), |u| u.dims.clone())) }
        Some(dims_of(k.trim()).unwrap_or_else(|| panic!("no kind: {k}")))
    }
    fn make(&mut self, s: &Scene, key: &str, dims: &Dims) -> Val {
        let base = key.split('[').next().unwrap_or(key);
        let k = self.vals.get(key).map_or(0, Vec::len);
        let name = State::call(s, key);
        let v = self.w.var(&if k == 0 { name } else { format!("{name} ({})", k + 1) }, dims, s.whole.iter().any(|w| w == base));
        if s.signed.as_ref().is_some_and(|v| v.is_empty() || v.iter().any(|x| x == base)) || *dims == dim("temp") || *dims == dim("clock") { if let Some(x) = self.w.vars.last_mut() { x.signed = true } }
        self.vals.entry(key.into()).or_default().push(v.clone());
        v
    }
    fn equal(&mut self, a: &Val, b: &Val, from: From) -> Res<()> {
        // A bare 0 can measure anything
        let b = if b.p.0.is_empty() { &Val { p: Poly::default(), dims: a.dims.clone() } } else { b };
        if self.w.equal(a, b, from) { Ok(()) } else { Err(Off) }
    }
    /// The number behind a quantity that is settled already
    fn fixed(&mut self, v: &Val) -> Res<Rat> {
        if let Some(r) = v.p.constant() { return Ok(r) }
        let eqs: Vec<Poly> = self.w.eqs.iter().map(|e| e.p.clone()).collect();
        let (r, u) = solve(&eqs, &self.w.wholes).ok().and_then(|s| s.value(&v.p)).ok_or(Off)?;
        self.used |= u;
        Ok(r)
    }
    fn add(a: &Val, b: &Val, k: i64) -> Res<Val> {
        let (c, t) = (dim("clock"), dim("time"));
        let (a2, b2) = if a.p.0.is_empty() { (Val { p: Poly::default(), dims: b.dims.clone() }, b.clone()) } else if b.p.0.is_empty() { (a.clone(), Val { p: Poly::default(), dims: a.dims.clone() }) } else { (a.clone(), b.clone()) };
        if a2.dims == c && b2.dims == t { return Val { dims: t, ..a2 }.add(&b2, k).map(|v| Val { dims: c, ..v }).ok_or(Off) }
        let v = a2.add(&b2, k).ok_or(Off)?;
        Ok(if v.dims == c && k < 0 { Val { dims: t, ..v } } else { v })
    }
    /// The numbers behind these names of a clause, each by its place
    fn places(&self, v: &[String], env: &Env, at: &str, out: &mut Vec<(String, String)>) {
        for (n, g) in env.iter().filter(|x| v.iter().any(|n| *n == x.0)) {
            match g {
                Got::Q(x) => out.push((format!("{at}/{n}"), x.p.constant().map_or(String::new(), |r| say::amount(&r, &x.dims, None, &self.w.money)))),
                Got::Sum(x) => { let all: Vec<String> = x.1.iter().map(|x| x.0.clone()).collect(); self.places(&all, &x.1, &format!("{at}/{n}"), out) }
                _ => {}
            }
        }
    }
    /// The value of a sum in this world
    fn eval(&mut self, s: &Scene, e: &Expr, env: &Env) -> Res<Val> {
        Ok(match e {
            Expr::Num(r) => Val::num(r.clone()),
            Expr::Name(n, None) if env.iter().any(|x| x.0 == *n) => match &env.iter().find(|x| x.0 == *n).unwrap().1 {
                Got::Q(v) => v.clone(),
                Got::Sum(x) => { let x = x.clone(); self.acts(s, &x.0, &x.1)?; self.eval(s, &x.0.out[0], &x.1)? }
                // "each further hour": one of this unit
                Got::Units(u) if u.len() == 1 => Val::of(u[0].size.clone(), u[0].dims.clone()),
                _ => return Err(Off),
            },
            Expr::Name(n, of) => {
                let k = State::key(n, of, env)?;
                match self.vals.get(&k).and_then(|v| v.last()) { Some(v) => v.clone(), None => match (self.hidden(s, n), book().unit(&n.replace('_', " ")), book().unit(n)) { (Some(d), ..) => self.make(s, &k, &d), (None, [u, ..], _) | (None, _, [u, ..]) if of.is_none() && n.len() > 3 => Val::of(u.size.clone(), u.dims.clone()), _ => return Err(Off) } }
            }
            Expr::Bin(c, a, b) => {
                let (a, b) = (self.eval(s, a, env)?, self.eval(s, b, env)?);
                match c {
                    '+' => State::add(&a, &b, 1)?,
                    '-' => State::add(&a, &b, -1)?,
                    '*' => a.mul(&b),
                    _ => {
                        let r = self.fixed(&b)?;
                        if r.is_zero() { return Err(Off) }
                        Val { p: Poly::default().add(&a.p, &r.recip()), dims: crate::words::join(&a.dims, &b.dims, -1) }
                    }
                }
            }
            Expr::Call(f, x) => return self.func(s, f, x, env),
        })
    }
    fn func(&mut self, s: &Scene, f: &str, x: &[Expr], env: &Env) -> Res<Val> {
        // What was so at first
        if let ("old", Expr::Name(n, of)) = (f, &x[0]) { return self.vals.get(&State::key(n, of, env)?).and_then(|v| v.first()).cloned().ok_or(Off) }
        // All that have this: `sum(price)`; the only one that has it: `only(price)`; how many there are: `count(price)`
        if let ("sum" | "only" | "count", Expr::Name(n, None)) = (f, &x[0]) {
            let v: Vec<Val> = self.vals.iter().filter(|(k, _)| k.starts_with(&format!("{n}["))).filter_map(|(_, v)| v.last().cloned()).collect();
            return match f { "count" => Ok(Val::num(int(v.len() as i64))), "only" => if let [v] = v.as_slice() { Ok(v.clone()) } else { Err(Off) }, _ => { let (a, b) = v.split_first().ok_or(Off)?; b.iter().try_fold(a.clone(), |a, b| State::add(&a, b, 1)) } };
        }
        // All of these that are flowers, where nothing else was told: `among(n, F)`
        if let ("among", Expr::Name(n, None), Expr::Name(k, None)) = (f, &x[0], x.get(1).unwrap_or(&x[0])) {
            let Some((_, Got::K(k))) = env.iter().find(|y| y.0 == *k) else { return Err(Off) };
            let mut v = self.vals.iter().filter_map(|(x, v)| Some((x.strip_prefix(&format!("{n}["))?.strip_suffix(']')?, v.last()?.clone())));
            return v.try_fold(Val::num(int(0)), |a, (x, b)| if kin(x, k) { State::add(&a, &b, 1) } else { Err(Off) });
        }
        if f == "or" { let mut y = self.clone(); if let Ok(v) = y.eval(s, &x[0], env) { *self = y; return Ok(v) } return self.eval(s, &x[1], env) }
        let v: Vec<Val> = x.iter().map(|x| self.eval(s, x, env)).collect::<Res<_>>()?;
        let same = |a: &Val, b: &Val| if a.dims == b.dims { Ok(()) } else { Err(Off) };
        Ok(match (f, v.as_slice()) {
            ("pow", [a, n]) => {
                let (a, n) = (self.fixed(a)?, self.fixed(n)?);
                if !v[0].dims.is_empty() || !v[1].dims.is_empty() || !n.is_int() || n.is_neg() || n > int(400) { return Err(Off) }
                let mut r = int(1);
                for _ in 0..n.to_i64().ok_or(Off)? { r = &r * &a; if r.num().to_string().len() > 2000 { return Err(Off) } }
                Val::num(r)
            }
            ("down" | "up", [a]) => {
                let r = self.fixed(a)?;
                let k = Rat::from(r.floor());
                Val { p: Poly::num(if f == "up" && k != r { &k + &int(1) } else { k }), dims: a.dims.clone() }
            }
            ("root", [a]) => {
                let r = self.fixed(a)?;
                let (n, d) = (r.num().root(2), r.den().root(2));
                let q = Rat::new(n, d);
                if r.is_neg() || &q * &q != r || a.dims.values().any(|k| k % 2 != 0) { return Err(Off) }
                Val { p: Poly::num(q), dims: a.dims.iter().map(|(k, e)| (k.clone(), e / 2)).collect() }
            }
            ("max" | "min", [a, b]) => { same(a, b)?; let (x, y) = (self.fixed(a)?, self.fixed(b)?); if (x > y) == (f == "max") { a.clone() } else { b.clone() } }
            ("abs", [a]) => { let x = self.fixed(a)?; if x.is_neg() { a.times(&int(-1)) } else { a.clone() } }
            ("lcm", [a, b]) => {
                same(a, b)?;
                let (x, y) = (self.fixed(a)?.to_i64().ok_or(Off)?, self.fixed(b)?.to_i64().ok_or(Off)?);
                if x < 1 || y < 1 || x > 100_000 || y > 100_000 { return Err(Off) }
                let (mut p, mut q) = (x, y);
                while q > 0 { (p, q) = (q, p % q) }
                Val::of(int(x / p * y), a.dims.clone())
            }
            // From one time of day to the next one
            ("gap", [a, b]) => { let d = State::add(b, a, -1)?; if d.dims != dim("time") { return Err(Off) } if self.fixed(&d)?.is_neg() { State::add(&d, &Val::of(int(1440), dim("time")), 1)? } else { d } }
            // The same amount as a plain number of these units
            ("in", [a, u]) => { same(a, u)?; let r = self.fixed(u)?; if r.is_zero() { return Err(Off) } Val { p: Poly::default().add(&a.p, &r.recip()), dims: Dims::new() } }
            _ => panic!("no such function: {f} with {}", v.len()),
        })
    }
    fn acts(&mut self, s: &Scene, r: &Rule, env: &Env) -> Res<()> {
        let from = self.w.eqs.len();
        for a in &r.acts {
            let start = self.w.eqs.len();
            // What only a word that is left out here would say
            let mut v = vec![];
            match a { Act::Set(_, _, _, e) => needs(e, &mut v), Act::Same(a, b) | Act::Test(_, a, b) => { needs(a, &mut v); needs(b, &mut v) } Act::New(_, Some(i)) | Act::Known(_, Some(i)) => v.push(i.clone()), _ => {} }
            if v.iter().any(|n| r.slots.contains(n) && !env.iter().any(|x| x.0 == *n)) { continue }
            self.act(s, a, env, from)?;
            let mut v = vec![];
            match a {
                Act::Set(n, _, _, e) => { v.push(n.clone()); names(e, &mut v) }
                Act::Same(a, b) => { names(a, &mut v); names(b, &mut v) }
                // A number that had to stand a test did its part: without it there would be no answer
                Act::Test(_, a, b) => {
                    names(a, &mut v); names(b, &mut v);
                    let mut at = vec![];
                    self.places(&v, env, &self.clause.to_string(), &mut at);
                    for (k, _) in at { self.told.remove(&k); }
                    continue
                }
                _ => continue,
            }
            let mask = (start..self.w.eqs.len()).fold(0, |m: Used, i| m | 1 << i);
            let mut at = vec![(self.clause.to_string(), String::new())];
            self.places(&v, env, &self.clause.to_string(), &mut at);
            for (k, text) in at { let x = self.told.entry(k).or_insert((text, 0)); x.1 |= mask }
        }
        Ok(())
    }
    fn act(&mut self, s: &Scene, a: &Act, env: &Env, from: usize) -> Res<()> {
        match a {
            // Somebody the sentence leaves out is no other one
            Act::Role(_, of) if of.starts_with(|c: char| c.is_uppercase()) && !env.iter().any(|x| x.0 == *of) => {}
            Act::Role(n, of) => { let k = State::key("", &Some(of.clone()), env)?; if *self.roles.entry(n.clone()).or_insert(k.clone()) != k { return Err(Off) } }
            Act::Moved(n, of) => if self.vals.get(&State::key(n, of, env)?).is_none_or(|v| v.len() < 2) { return Err(Off) },
            Act::Still(n, of) => if self.vals.get(&State::key(n, of, env)?).is_none_or(|v| v.len() != 1) { return Err(Off) },
            Act::Mark(n) => { let n = n.strip_suffix("_too").map_or((n.as_str(), ""), |n| (n, "loose")); self.roles.insert(format!("mark {}", n.0), n.1.into()); }
            Act::Without(n) => if self.roles.contains_key(&format!("mark {n}")) { return Err(Off) },
            Act::Marked(n) => match self.roles.get_mut(&format!("mark {n}")) { Some(x) => *x = "seen".into(), None => return Err(Off) },
            Act::Aside => { self.roles.insert(format!("aside {}", self.clause), String::new()); for e in &mut self.w.eqs[from..] { e.from = From::Rule } }
            Act::Set(n, of, up, e) => {
                // "t = 3", where t is a phrase of the sentence
                if !up && of.is_none() && env.iter().any(|x| x.0 == *n) { let (a, b) = (self.eval(s, &Expr::Name(n.clone(), None), env)?, self.eval(s, e, env)?); return self.equal(&a, &b, From::Said(self.w.now)) }
                let key = State::key(n, of, env)?;
                if *up && !self.vals.contains_key(&key) { if let Some(d) = self.hidden(s, n) { self.make(s, &key, &d); } }
                let old = self.vals.get(&key).and_then(|v| v.last()).cloned();
                // What was there before is not known: it is looked for
                if *up && old.is_none() && self.clone().eval(s, e, env).is_err() { let d = self.guess(s, e, env)?; self.make(s, &key, &d); }
                let v = self.eval(s, e, env)?;
                let told = From::Said(self.w.now);
                match old { Some(x) if !up => self.equal(&x, &v, told)?, _ => { let x = self.make(s, &key, &v.dims); self.equal(&x, &v, told)? } }
            }
            Act::Same(a, b) => { let (a, b) = (self.eval(s, a, env)?, self.eval(s, b, env)?); self.equal(&a, &b, From::Said(self.w.now))? }
            Act::Test(op, a, b) => {
                let (a, b) = (self.eval(s, a, env)?, self.eval(s, b, env)?);
                if a.dims != b.dims && !b.p.0.is_empty() { return Err(Off) }
                let (a, b) = (self.fixed(&a)?, self.fixed(&b)?);
                if !match op.as_str() { "<" => a < b, "<=" => a <= b, ">" => a > b, ">=" => a >= b, "=" => a == b, "!=" => a != b, _ => panic!("{op}") } { return Err(Off) }
            }
            Act::New(n, of) => if self.has(&State::key(n, of, env)?) { return Err(Off) },
            Act::Known(n, of) => if !self.has(&State::key(n, of, env)?) { return Err(Off) },
            Act::By(own, a) => {
                let last = "last subject";
                let who = if a == "last" { self.roles.get(last).cloned() } else { match env.iter().find(|x| x.0 == *a) { Some((_, Got::K(k))) => Some(k.clone()), _ => return Ok(()) } };
                let holder = self.roles.get("holder").map(|h| h.trim_matches(['[', ']']).to_string());
                match (&who, &holder) {
                    (Some(w), Some(h)) => if w != h && (*own || find::person(h) || !book().known_noun(h.rsplit(' ').next().unwrap_or(h))) { return Err(Off) },
                    (Some(_), None) => if *own { return Err(Off) },
                    (None, _) => {}
                }
                if let Some(w) = who { self.roles.insert(last.into(), w); }
            }
            Act::Some(n) | Act::All(n) => {
                let Some((_, Got::K(k))) = env.iter().find(|x| x.0 == *n) else { return Ok(()) };
                let good = self.roles.get("good").ok_or(Off)?.trim_matches(['[', ']']);
                let fits = if matches!(a, Act::Some(_)) { kin(k, good) } else { kin(good, k) };
                if !fits && !(find::person(good) && find::person(k)) { return Err(Off) }
            }
            Act::Then(at, n) => {
                let w = env.iter().find_map(|x| match &x.1 { Got::K(k) if x.0 == *n => Some(k.clone()), _ => None }).unwrap_or_default();
                if *at { if self.roles.get("last time") != Some(&w) { return Err(Off) } } else { self.roles.insert("last time".into(), w); }
            }
            Act::Never(n, v) => if let Some((_, Got::K(k))) = env.iter().find(|x| x.0 == *n) { if k.split(' ').any(|x| v.iter().any(|w| w == x)) { return Err(Off) } },
            Act::Only(n, v) => if let Some((_, Got::K(k))) = env.iter().find(|x| x.0 == *n) { if !v.contains(k) { return Err(Off) } },
            Act::Sex(sex, a) => match env.iter().find(|x| x.0 == *a) { Some((_, Got::K(k))) if find::sex(k) == *sex => {} _ => return Err(Off) },
            Act::Kin(a, b) => { let (a, b) = (State::key("", &Some(a.clone()), env)?, State::key("", &Some(b.clone()), env)?); if !kin(a.trim_matches(['[', ']']), b.trim_matches(['[', ']'])) { return Err(Off) } }
            Act::Differ(a, b) => if State::key("", &Some(a.clone()), env)? == State::key("", &Some(b.clone()), env)? { return Err(Off) },
            Act::Assume(t) => if !self.w.known.contains(t) { self.w.known.push(t.clone()) },
        }
        Ok(())
    }
    /// What an unknown amount measures, seen from the amount that is added to it or from the rule: `hidden(money)`
    fn guess(&mut self, _: &Scene, e: &Expr, env: &Env) -> Res<Dims> {
        fn find(e: &Expr, env: &Env) -> Option<Dims> {
            match e {
                Expr::Name(n, None) => match &env.iter().find(|x| x.0 == *n)?.1 { Got::Q(v) if !v.dims.is_empty() => Some(v.dims.clone()), _ => None },
                Expr::Bin('+' | '-', a, b) => find(a, env).or_else(|| find(b, env)),
                _ => None,
            }
        }
        if let Some(d) = find(e, env) { return Ok(d) }
        self.w.units.iter().find(|u| u.dims != dim("time") && u.dims != dim("year")).map(|u| u.dims.clone()).or(Some(Dims::new())).ok_or(Off)
    }
}
/// Roses are flowers, red balls are balls
fn kin(one: &str, all: &str) -> bool {
    one == all || one.ends_with(&format!(" {all}")) || !all.contains(' ') && book().is_a(one.rsplit(' ').next().unwrap_or(one), all)
}
const BETWEEN: [&[&str]; 14] = [&[",", "and", "then"], &["and", "then"], &[",", "and"], &[",", "but"], &[",", "then"], &[","], &["and"], &["but"], &["then"], &[";"], &[",", "so"], &["while"], &[",", "while"], &["so"]];
/// A bare number in a story with one of these can be an amount of money
const PRICED: &str = "cost costs price prices pay pays paid earn earns worth wage salary rent bill fee entry change tax interest ticket tickets coin coins value cheaper income budget spend spends discount loan pay-rise raise profit loss";
struct Told<'a> { scene: &'a Scene, units: &'a [Unit], priced: bool }
impl Told<'_> {
    fn finder<'b>(&'b self, t: &'b [Token], st: &'b State) -> Finder<'b> { Finder { t, scene: self.scene, topics: &st.topics, units: self.units, priced: self.priced, left: std::cell::Cell::new(200000) } }
    /// One more clause, by every rule that fits
    fn one(&self, t: &[Token], i: usize, st: &State, rules: &[Rule], ask: bool) -> Vec<(usize, State)> {
        let mut out = vec![];
        let f = self.finder(t, st);
        for r in rules {
            if !r.must.iter().all(|v| t[i..].iter().any(|t| v.contains(&t.w))) { continue }
            for (k, env) in f.row(&r.nodes, i, &vec![]) {
                if !self.ends(t, k) { continue }
                let mut x = st.clone();
                let from = x.w.eqs.len();
                x.clause += 1;
                // Every number of the clause has to come up in what is known; those of the question stand in it already
                if !ask { let (all, mut v) = (env.iter().map(|x| x.0.clone()).collect::<Vec<_>>(), vec![]); x.places(&all, &env, &x.clause.to_string(), &mut v); for (k, t) in v { x.told.insert(k, (t, 0)); } }
                if x.acts(self.scene, r, &env).is_err() { continue }
                if ask && self.question(&mut x, r, &env).is_err() { continue }
                for (_, g) in &env { if let Got::K(k) = g {
                    // A name keeps what is known of it: "she" is still Kim when the sentence says "she"
                    let old = x.topics.iter().position(|t| t.key == *k).map(|i| x.topics.remove(i));
                    let new = f.topic(k);
                    x.topics.push(old.map_or(new.clone(), |o| Topic { many: o.many || new.many, ..o }))
                } }
                let n = x.w.now;
                let mask = (from..x.w.eqs.len()).fold(0, |m: Used, i| m | 1 << i);
                if ask { x.w.read.push((n, "what is asked".into())) } else {
                    let s = say::steps(&x.w, mask);
                    x.w.read.push((n, if s.is_empty() { "nothing that can be counted".into() } else { s.join("; ") }))
                }
                out.push((k, x));
            }
        }
        out
    }
    fn ends(&self, t: &[Token], k: usize) -> bool {
        k >= t.len() || BETWEEN.iter().any(|b| t[k..].iter().map(|x| x.w.as_str()).take(b.len()).eq(b.iter().copied()))
    }
    fn question(&self, x: &mut State, r: &Rule, env: &Env) -> Res<()> {
        for e in &r.out {
            let v = x.eval(self.scene, e, env)?;
            // Euros times litres for a kilo: nobody asks for that
            if v.dims.len() > 1 && v.dims != dims_of("speed").unwrap_or_default() { return Err(Off) }
            // A story of cents alone is answered in cents
            let small: Vec<&Unit> = self.units.iter().filter(|u| u.dims == dim("money")).collect();
            let small = match small.as_slice() { [u] if v.dims == u.dims && u.size < int(1) => Some((*u).clone()), _ => None };
            let mut a = Ask { val: v, unit: small, form: Form::Number, noun: String::new() };
            match r.form.as_str() {
                "" => {}
                "percent" => { if !a.val.dims.is_empty() { return Err(Off) } a.form = Form::Percent }
                // A number of things that the question does not name
                "whole" => { if !a.val.dims.is_empty() { return Err(Off) } x.roles.insert("mark whole".into(), String::new()); }
                "clock" => { if a.val.dims != dim("clock") { return Err(Off) } a.form = Form::Clock }
                n => match env.iter().find(|y| y.0 == *n).map(|y| &y.1) {
                    Some(Got::Units(u)) => a.unit = Some(u.iter().find(|u| u.dims == a.val.dims).ok_or(Off)?.clone()),
                    Some(Got::K(k)) => if a.val.dims.is_empty() { a.noun = k.clone() },
                    None if n.starts_with(|c: char| c.is_uppercase()) => if a.val.dims.is_empty() { x.roles.insert("mark whole".into(), String::new()); },
                    _ => { if !a.val.dims.is_empty() { return Err(Off) } a.noun = n.replace('_', " ") }
                },
            }
            x.w.asks.push(a);
        }
        Ok(())
    }
    /// How far the rules get into a sentence that none of them reads, for whoever writes them
    fn nearly(&self, s: &Sentence, st: &State) -> String {
        let f = self.finder(&s.toks, st);
        let far = |r: &Rule| (1..=r.nodes.len()).rev().find_map(|n| f.row(&r.nodes[..n], 0, &vec![]).into_iter().map(|x| x.0).max()).unwrap_or(0);
        let r = self.scene.say.iter().chain(if s.asks { self.scene.ask.as_slice() } else { &[] }).map(|r| (far(r), &r.line)).max_by_key(|x| x.0);
        r.filter(|r| r.0 > 0).map_or(String::new(), |(k, l)| format!(", but to \"{}\" with {l}", s.toks[k - 1].raw))
    }
    /// All ways through a sentence. A question can have a condition before it or behind it
    fn sentence(&self, s: &Sentence, st: &State) -> Vec<State> {
        let mut out: Vec<State> = vec![];
        let t = &s.toks;
        let mut open: Vec<(usize, State, bool)> = vec![(0, st.clone(), false)];
        while let Some((i, st, asked)) = open.pop() {
            if out.len() + open.len() > 4 * MOST { return vec![] }
            let mut next: Vec<(usize, State, bool)> = vec![];
            let i = if s.asks && t.get(i).is_some_and(|x| x.w == "if") { i + 1 } else { i };
            next.extend(self.one(t, i, &st, &self.scene.say, false).into_iter().map(|(k, x)| (k, x, asked)));
            if s.asks && !asked { next.extend(self.one(t, i, &st, &self.scene.ask, true).into_iter().map(|(k, x)| (k, x, true))) }
            for (k, x, asked) in next {
                if k >= t.len() { if asked == s.asks && !out.contains(&x) { out.push(x) } continue }
                // Only a condition can follow the question
                if asked { if t[k].w == "if" || t[k].w == "," && t.get(k + 1).is_some_and(|x| x.w == "if") { open.push((k + if t[k].w == "," { 2 } else { 1 }, x, asked)) } continue }
                for b in BETWEEN { if t[k..].iter().map(|x| x.w.as_str()).take(b.len()).eq(b.iter().copied()) && k + b.len() < t.len() { open.push((k + b.len(), x.clone(), asked)) } }
            }
        }
        out
    }
}
/// Fixed, or why not
fn judge(s: &Scene, st: &State) -> Result<Found, String> {
    let w = &st.w;
    let eqs: Vec<Poly> = w.eqs.iter().map(|e| e.p.clone()).collect();
    let none: &[Whole] = &[];
    let solved = solve(&eqs, none).map_err(|_| "the numbers contradict each other".to_string())?;
    for (i, (v, _)) in &solved.known {
        let x = &w.vars[*i];
        if v.is_neg() && !x.signed || x.whole && !v.is_int() { return Err(format!("{} would be {}", x.name, say::number(v))) }
    }
    let mut used = st.used;
    let mut f = Found { text: vec![], values: vec![], steps: vec![], assumed: w.known.clone(), loose: vec![] };
    if w.asks.is_empty() { return Err("nothing is asked".into()) }
    for a in &w.asks {
        let (r, u) = solved.value(&a.val.p).ok_or("the story does not say enough for this")?;
        used |= u;
        if (!a.noun.is_empty() || st.roles.contains_key("mark whole")) && !r.is_int() || r.is_neg() && s.signed.as_ref().is_none_or(|v| !v.is_empty()) && a.val.dims != dim("temp") && a.form != Form::Clock { return Err(format!("the answer would be {}", say::number(&r))) }
        f.text.push(text(w, a, &r).ok_or("this is no time of day")?);
        f.values.push(r);
    }
    // "The second is half price": what was said without a number has its part in the answer too
    if let Some((k, _)) = st.roles.iter().find(|(k, v)| k.starts_with("mark ") && k.as_str() != "mark whole" && v.is_empty()) { return Err(format!("this was told and has no part in the answer: {}", &k[5..])) }
    for (k, (text, mask)) in &st.told {
        if mask & used != 0 || st.roles.contains_key(&format!("aside {}", k.split('/').next().unwrap_or(k))) { continue }
        let n = say::steps(w, *mask).join("");
        let free = w.eqs.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).all(|(_, e)| e.p.vars().iter().any(|v| s.loose.iter().any(|l| w.vars[*v].name.starts_with(&State::call(s, l)))));
        if *mask != 0 && free { if !f.loose.contains(&n) { f.loose.push(n) } continue }
        return Err(format!("this was told and has no part in the answer: {}", if text.is_empty() { say::steps(w, *mask).join("") } else { text.clone() }));
    }
    f.steps = say::steps(w, used);
    Ok(f)
}
/// Every scene that can read the whole story, with what comes out
fn all(text: &str, free: &dyn Fn(&Sheet) -> bool, mut ends: Option<&mut Vec<String>>) -> Vec<(&'static str, State, Result<Found, String>)> {
    let mut story = sentences(text);
    // "A model at 1:18" speaks of no time of day
    let scale = story.iter().flat_map(|s| &s.toks).any(|t| ["model", "scale", "map", "ratio"].contains(&t.w.as_str()));
    if scale { for t in story.iter_mut().flat_map(|s| &mut s.toks) { if let (Kind::Time(..), Some((a, b))) = (&t.k, t.raw.split_once(':')) { if let (Ok(a), Ok(b)) = (a.parse::<i64>(), b.parse::<i64>()) { t.k = Kind::Ratio(vec![int(a), int(b)]) } } } }
    // "-4 degrees"
    for t in story.iter_mut().flat_map(|s| &mut s.toks) { if t.k == Kind::Word { if let Some(n) = t.raw.strip_prefix(['-', '−']).and_then(|n| n.parse::<i64>().ok()) { t.k = Kind::Num(int(-n)) } } }
    // "2:3" as the patterns write it: 2 : 3
    for s in &mut story { s.toks = s.toks.iter().flat_map(|t| match &t.k {
        Kind::Ratio(v) => v.iter().enumerate().flat_map(|(i, r)| {
            let n = Token { w: say::number(r), raw: say::number(r), k: Kind::Num(r.clone()), cap: false, first: t.first && i == 0 };
            let dots = Token { w: ":".into(), raw: ":".into(), k: Kind::Mark, cap: false, first: false };
            if i == 0 { vec![n] } else { vec![dots, n] }
        }).collect(),
        _ => vec![t.clone()],
    }).collect() }
    let mut out = vec![];
    if story.iter().rev().skip(1).any(|s| s.asks) || !story.last().is_some_and(|s| s.asks) || story.iter().map(|s| s.toks.len()).sum::<usize>() > 120 { return out }
    let toks = || story.iter().flat_map(|s| &s.toks);
    let mut units: Vec<Unit> = vec![];
    let v: Vec<&Token> = toks().collect();
    for (i, t) in v.iter().enumerate() { if t.k == Kind::Word { for u in book().unit(&t.w) {
        // "pounds" of money and of weight: both, and then a bare number has none of them
        if (i > 0 && (v[i - 1].num().is_some() || ["a", "an", "per"].contains(&v[i - 1].w.as_str())) || ["how"].contains(&v[i.saturating_sub(2)].w.as_str())) && !units.contains(u) { units.push(u.clone()) }
    } } }
    // Seven euros and three dollars: nobody says what one is worth in the other
    if units.iter().filter(|u| u.dims == dim("money") && u.size >= int(1)).count() > 1 { return out }
    let clocks = toks().any(|t| matches!(t.k, Kind::Time(_, false)));
    // Lengths in cm: the area in square cm
    let mut shown = units.clone();
    if let [u] = units.iter().filter(|u| u.dims == dim("len")).collect::<Vec<_>>().as_slice() { shown.extend(book().unit(&format!("square_{}", u.name)).iter().cloned()) }
    let base = World { units: shown, money: units.iter().find(|u| u.dims == dim("money") && u.size >= int(1)).map_or(String::new(), |u| u.name.clone()), ..World::default() };
    let priced = toks().any(|t| PRICED.split(' ').any(|p| p == t.w));
    for sheet in sheets() {
        if !free(sheet) || !sheet.about.iter().all(|v| v.iter().any(|a| toks().any(|t| t.w == *a))) { continue }
        let s = sheet.scene();
        let told = Told { scene: s, units: &units, priced };
        let mut first = State { w: base.clone(), ..State::default() };
        if clocks { first.w.spans.push(Span { noun: String::new(), start: None, end: None, dur: None, sure: false, at: vec![int(0)], plan: false }) }
        let mut now = vec![first];
        for (i, x) in story.iter().enumerate() {
            let before = if ends.is_some() { now.clone() } else { vec![] };
            now = now.into_iter().flat_map(|mut st| { st.w.now = i; told.sentence(x, &st) }).collect();
            if now.len() > MOST { now.clear() }
            if now.is_empty() { if let Some(ends) = ends.as_mut() { ends.push(format!("{}: no way through {}{}", s.name, x.text, before.first().map_or(String::new(), |b| told.nearly(x, b)))) } break }
        }
        for st in now { let r = judge(s, &st); out.push((sheet.name, st, r)) }
    }
    out
}
/// `why` the great grammar did not answer: a doubt about the story itself stays, but for the scenes that settle it
pub fn read(text: &str, why: &str, unread: bool) -> Option<Reading> {
    let free = |s: &Sheet| (unread || !s.unread || s.settles.iter().any(|x| why.contains(x))) && (!crate::limits::doubt(why) || s.settles.iter().any(|x| why.contains(x)));
    if !sheets().iter().any(free) { return None }
    let all = all(text, &free, None);
    // The one that names the things that were counted comes first
    let (name, st, found) = all.iter().filter_map(|(n, s, r)| Some((*n, s, r.as_ref().ok()?))).max_by_key(|x| x.2.text.iter().map(String::len).sum::<usize>())?;
    let kind = |st: &State| st.w.asks.iter().map(|a| (a.val.dims.clone(), a.form.clone())).collect::<Vec<_>>();
    // Another way to read it that ends elsewhere, or in the same scene nowhere
    let scene = sheets().iter().find(|s| s.name == name)?.scene();
    // One that leaves a number over but ends at the same amount is no other way to read it
    let same = |s: &State| { let mut s = s.clone(); s.told.clear(); judge(scene, &s).is_ok_and(|f| f.values == found.values) };
    if all.iter().any(|(n, s, r)| match r { Ok(f) => f.values != found.values || f.text != found.text && kind(s) != kind(st), Err(_) => *n == name && !same(s) }) { return None }
    let lines = sentences(text).iter().enumerate().map(|(i, s)| Line { sentence: s.text.clone(), read: st.w.read.iter().filter(|r| r.0 == i).map(|r| r.1.clone()).collect() }).collect();
    Some(Reading { lines, found: Some(found.clone()) })
}
pub fn trace(text: &str) -> Vec<String> {
    let mut ends = vec![];
    let v = all(text, &|_| true, Some(&mut ends));
    v.into_iter().map(|(n, st, r)| format!("{n}: {:?} | {:?}", r.map(|f| f.text), st.w.read)).chain(ends).collect()
}
