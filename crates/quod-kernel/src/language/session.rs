//! What a session has beside its definitions: random numbers, the lists that `Sow` fills, messages that were switched
//! off, contexts, and what the program around the kernel lends it.
use crate::prov::{guard, Basis, Prov};
use super::eval::fits;
use crate::registry::{attr::*, f, Function, Out, Resume};
use crate::{Cx, Kernel, Kind, Stop};
use quod_expr::{sym, Expr, Got, Source, Sym, Wish};
use quod_num::work;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, Weak};

type R = Result<Out, Stop>;

/// What the program around the kernel lends it. Everything is refused unless a program allows it, so a kernel by itself
/// reads no file, sees no clock and gives the same answers every time.
pub trait Outside: Send + Sync {
    /// Seconds since some moment, for `Timing` and `TimeConstrained`.
    fn seconds(&self) -> Option<f64> {
        None
    }
    /// The text of a file, or of the package with this context: `"Fruit`"`.
    fn read(&self, _name: &str) -> Result<String, String> {
        Err("Files cannot be read here".into())
    }
    /// A number that nobody can foresee, where random numbers begin.
    fn seed(&self) -> Option<u64> {
        None
    }
    /// Seconds since 1970 began in UTC, for the time at which something was read.
    fn now(&self) -> Option<i64> {
        None
    }
    /// Everything else that comes in or goes out. Whoever grants a wish looks at the place first: it has to be below a folder
    /// that is open, also after every link and `..` was followed. No more than `Wish::MOST` bytes come in. The sentence is
    /// for a person and names the wish.
    fn reach(&self, w: &Wish) -> Result<Got, String> {
        Err(w.refused(""))
    }
    /// A variable of the system, if there is one of this name.
    fn variable(&self, _name: &str) -> Result<Option<String>, String> {
        Err("The variables of the system are closed to a calculation here".into())
    }
    /// What the person in front of the program answers to this.
    fn ask(&self, _prompt: &str) -> Result<String, String> {
        Err("Nobody can be asked for a value in the middle of a calculation here. Give it a name before, as in n = 3".into())
    }
}

/// xoshiro256**, by Blackman and Vigna, started with splitmix64 as they advise.
#[derive(Clone)]
pub(crate) struct Dice {
    at: [u64; 4],
    /// Where a session begins, and how many of its inputs have used random numbers since.
    from: u64,
    inputs: u64,
    /// `SeedRandom[seed]` gives the numbers of the present input again.
    pub seed: u64,
    pub used: bool,
}
fn split(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let z = (*x ^ (*x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}
impl Dice {
    /// Seeds are shown to people, so they are kept short.
    pub const MOST: u64 = 1_000_000_000_000;
    pub fn new(seed: u64) -> Dice {
        let mut s = seed;
        Dice { at: std::array::from_fn(|_| split(&mut s)), from: seed, inputs: 0, seed, used: false }
    }
    /// Another input begins. Its numbers get a seed of their own, so that it can be repeated without what came before.
    pub fn next_input(&mut self) {
        if self.used {
            let (from, n) = (self.from, self.inputs + 1);
            let mut s = from ^ n.wrapping_mul(0xd134_2543_de82_ef95);
            *self = Dice { from, inputs: n, ..Dice::new(split(&mut s) % Dice::MOST) };
        }
    }
    pub fn next(&mut self) -> u64 {
        self.used = true;
        let s = &mut self.at;
        let r = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        r
    }
    /// From 0 to `n - 1`, all equally often.
    pub fn below(&mut self, n: u64) -> u64 {
        // The numbers that would come once too often are thrown again.
        let bad = n.wrapping_neg() % n;
        loop {
            let m = self.next() as u128 * n as u128;
            if m as u64 >= bad {
                return (m >> 64) as u64;
            }
        }
    }
    /// From 0 to 1 without 1.
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 * 0.5f64.powi(53)
    }
}

/// What was sown: the tag and the value.
struct Sown {
    /// The patterns of a `Reap` that collects only what has certain tags.
    wants: Option<Vec<Expr>>,
    got: Mutex<Vec<(Expr, Expr)>>,
}
pub(crate) struct Session {
    pub outside: Arc<dyn Outside>,
    pub dice: Dice,
    /// One for each `Reap` in progress. The `Reap` holds the list itself, so it goes when that is left in any way.
    sown: Vec<Weak<Sown>>,
    off: HashSet<String>,
    /// The present context, and those that are searched after it, but for `System`` and `Global``.
    context: String,
    path: Vec<String>,
    /// What to go back to at the next `End` or `EndPackage`, and whether a package was begun.
    before: Vec<(String, Vec<String>, bool)>,
    packages: Vec<String>,
    /// Where files are looked for, as seen from the folder where the program was started, and what `ResetDirectory` goes back to.
    pub folder: String,
    pub folders: Vec<String>,
    /// The names in contexts that were read so far, in full.
    names: HashSet<String>,
    forks: AtomicU64,
    /// What `Once` worked out.
    pub once: HashMap<Expr, Expr>,
    /// `On[Assert]` was used.
    pub asserts: bool,
    /// The tests of the file that `TestReport` reads.
    pub tests: Option<Vec<Expr>>,
    /// `Quit[]` was used, with this number for the system.
    pub over: Option<i32>,
    /// Results are drafts: see [`Kernel::draft`]. It is never switched off again.
    pub draft: bool,
    /// How many seconds `Pause` has waited.
    pub waited: f64,
}
const GLOBAL: &str = "Global`";
struct Nothing;
impl Outside for Nothing {}
impl Default for Session {
    fn default() -> Session {
        Session { outside: Arc::new(Nothing), dice: Dice::new(0), sown: vec![], off: HashSet::new(), context: GLOBAL.into(), path: vec![], before: vec![], packages: vec![], folder: String::new(), folders: vec![], names: HashSet::new(), forks: AtomicU64::new(0), once: HashMap::new(), asserts: false, tests: None, over: None, draft: false, waited: 0.0 }
    }
}
impl Session {
    /// For a kernel that starts from the same definitions. Its random numbers are others.
    pub fn fork(&self) -> Session {
        let mut s = self.dice.seed ^ (self.forks.fetch_add(1, Relaxed) + 1).rotate_left(32);
        let seed = split(&mut s) % Dice::MOST;
        let (context, path, packages, names) = (self.context.clone(), self.path.clone(), self.packages.clone(), self.names.clone());
        Session { outside: self.outside.clone(), dice: Dice::new(seed), sown: vec![], off: self.off.clone(), context, path, before: self.before.clone(), packages, folder: self.folder.clone(), folders: self.folders.clone(), names, forks: AtomicU64::new(0), once: self.once.clone(), asserts: self.asserts, tests: None, over: None, draft: self.draft, waited: 0.0 }
    }
}
impl Kernel {
    /// What was lent, for another kernel that works on the same question.
    pub fn outside(&self) -> Arc<dyn Outside> {
        self.cx.session.outside.clone()
    }
    /// Let the session use what the program around it can do: see [`Outside`].
    pub fn lend_outside(&mut self, o: Arc<dyn Outside>) {
        if let Some(s) = o.seed() {
            self.cx.session.dice = Dice::new(s % Dice::MOST);
        }
        self.cx.session.outside = o;
    }
    /// A kernel for a quick look while something is being dragged, as [`Kernel::fork`] makes one. Functions that ask do less
    /// work, and whatever they give is a draft: it has no grade, says so, and is not saved. There is no way back from here to
    /// a full kernel, so no draft can get into a result.
    pub fn draft(&self) -> Kernel {
        let mut k = self.fork();
        k.cx.session.draft = true;
        k
    }
    /// `e` with every name in its context. Names of `System`` and `Global`` have none written before them.
    pub(crate) fn in_context(&mut self, e: &Expr) -> Expr {
        let s = &self.cx.session;
        let plain = s.context == GLOBAL && s.path.is_empty();
        if plain && !e.any(&mut |t| t.as_sym().is_some_and(|s| s.serial() == 0 && s.name().contains('`'))) {
            return e.clone();
        }
        let (reg, defs, s) = (&self.reg, &self.defs, &mut self.cx.session);
        work::spend(8 * e.size());
        e.rebuild_with(&|_| None, &mut |t| {
            let Some(x) = t.as_sym().filter(|x| x.serial() == 0) else { return t };
            let n = x.name();
            if let Some(n) = n.strip_prefix("System`").or(n.strip_prefix(GLOBAL)) {
                return Expr::sym(n);
            }
            if n.contains('`') {
                let n = if n.starts_with('`') { s.context.clone() + &n[1..] } else { n.to_string() };
                let r = Expr::sym(&n);
                s.names.insert(n);
                return r;
            }
            if reg.get(x).is_some() || quod_expr::is_constant_sym(x) || n.is_empty() || n.starts_with('\u{1}') {
                return t;
            }
            let there = |c: &String| if c == GLOBAL { defs.get(x).is_some().then(|| n.to_string()) } else { Some(c.clone() + n).filter(|n| s.names.contains(n)) };
            if let Some(n) = there(&s.context).or_else(|| s.path.iter().find_map(there)) {
                return Expr::sym(&n);
            }
            if s.context == GLOBAL {
                return t;
            }
            let n = s.context.clone() + n;
            let r = Expr::sym(&n);
            s.names.insert(n);
            r
        })
    }
    /// `e` as it is shown: a name that is found without its context is written without it.
    pub fn brief(&self, e: &Expr) -> Expr {
        let s = &self.cx.session;
        if s.context == GLOBAL && s.path.is_empty() {
            return e.clone();
        }
        e.rebuild_with(&|_| None, &mut |t| {
            let Some(x) = t.as_sym().filter(|x| x.serial() == 0) else { return t };
            let Some(at) = x.name().rfind('`') else { return t };
            let (c, n) = x.name().split_at(at + 1);
            let short = Sym::new(n);
            // The first context that has the name counts, as in `in_context`.
            let has = |d: &String| if d == GLOBAL { self.defs.get(short).is_some() } else { s.names.contains(&(d.clone() + n)) };
            let first = std::iter::once(&s.context).chain(&s.path).find(|d| has(d));
            if first.is_some_and(|d| d == c) && self.reg.get(short).is_none() && !quod_expr::is_constant_sym(short) { Expr::from(short) } else { t }
        })
    }
    pub(super) fn session(&mut self) -> &mut Session {
        &mut self.cx.session
    }
    /// Give a name of the table a value that says how things are, such as `$InputFileName`.
    pub fn tell(&mut self, name: &str, v: Expr) {
        let s = Sym::new(name);
        self.defs.touch(s);
        self.defs.edit(s).own = Some((v, Prov::NONE));
    }
    /// `Quit[]` was used, with this number for the system.
    pub fn over(&self) -> Option<i32> {
        self.cx.session.over
    }
}

pub(super) const FUNCTIONS: &[Function] = &[
    f("Sow", "Sow[e] puts e into the list that the nearest Reap collects, and gives e; Sow[e, tag] into the one for that tag").attrs(ACTS | GENERIC).args(1, 2).parts(|cx, a| {
        let tags = a.get(1).map_or(vec![Expr::symbol(sym::NONE)], |t| t.expr().args_if(sym::LIST).map_or(vec![t.expr().clone()], |v| v.to_vec()));
        let _ = cx.kernel()?;
        let s = &mut cx.st_mut().session;
        s.sown.retain(|w| w.strong_count() > 0);
        let all: Vec<Arc<Sown>> = s.sown.iter().rev().filter_map(Weak::upgrade).collect();
        let v = guard(a[0].expr().clone(), a[0].prov().clone());
        for t in tags {
            // The nearest one that wants this tag.
            for r in &all {
                let mut wanted = r.wants.is_none();
                for p in r.wants.iter().flatten() {
                    wanted = wanted || t == *p || cx.value(&Expr::fn2(sym::MATCHQ, t.clone(), p.clone()))?.is(sym::TRUE);
                }
                if wanted {
                    r.got.lock().unwrap().push((t, v.clone()));
                    break;
                }
            }
        }
        cx.owes(a[0].prov());
        Ok(Out::Done(a[0].expr().clone()))
    }).examples(&[("Sow[2]", "2")]),
    f("Reap", "Reap[e] gives the value of e and the lists of what was sown on the way").attrs(HOLD_FIRST).args(1, 3).run(Basis::Exact, |cx, a| {
        let _ = cx.kernel()?;
        let wants = a.get(1).map(|p| p.args_if(sym::LIST).map_or(vec![p.clone()], |v| v.to_vec()));
        let l = Arc::new(Sown { wants, got: Mutex::default() });
        cx.st_mut().session.sown.push(Arc::downgrade(&l));
        Ok(Out::Then(a[0].clone(), Box::new(Reaped(l, a[1..].to_vec()))))
    }).examples(&[("Reap[Sow[1];Sow[2];x]", "{x,{{1,2}}}"), ("Reap[Do[Sow[n,EvenQ[n]],{n,3}]][[2]]", "{{1,3},{2}}")]),
    f("Print", "Print[a, b] shows a and b in one line").attrs(GENERIC).run(Basis::Exact, |cx, a| {
        let mut line = String::new();
        for x in a {
            line += &crate::data::strings::written(cx, x, false)?;
        }
        cx.print(line);
        Ok(Out::Done(Expr::null()))
    }).examples(&[("Print[1]", "Null")]),
    f("Echo", "Echo[e] shows e and gives it; Echo[e, label] with a word in front").attrs(GENERIC).args(1, 3).run(Basis::Exact, |cx, a| {
        if let Some(f) = a.get(2) {
            return Ok(Out::Then(Expr::apply(f.clone(), vec![a[0].clone()]), Box::new(Echoed(a[0].clone(), a[1].clone()))));
        }
        echo(cx, &a[0], a.get(1));
        Ok(Out::Done(a[0].clone()))
    }).examples(&[("Echo[1]", "1")]),
    f("Off", "Off[f::name] does not show this message any more").attrs(HOLD_ALL).args(1, usize::MAX).run(Basis::Exact, |cx, a| switch(cx, a, true)),
    f("On", "On[f::name] shows this message again").attrs(HOLD_ALL).args(1, usize::MAX).run(Basis::Exact, |cx, a| switch(cx, a, false)),
    f("$Failed", "stands for a value that could not be had"),
    f("$Aborted", "stands for a computation that was stopped"),
    f("$Context", "the context in which new names are made"),
    f("$ContextPath", "the contexts in which names are looked up"),
    f("$Packages", "the contexts of the packages that were read"),
    f("Failure", "Failure[tag, details] describes what went wrong; f[\"Message\"] is the text").on_head(about),
    f("Success", "Success[tag, details] describes what went well").on_head(about),
    f("FailureQ", "is it $Failed, $Aborted or a Failure?").args(1, 1).run(Basis::Exact, |cx, a| {
        if cx.is_open(&a[0]) {
            return Ok(Out::Same);
        }
        Ok(Out::Done(Expr::bool(["$Failed", "$Aborted"].iter().any(|n| a[0].is_sym(n)) || a[0].args_of("Failure").is_some())))
    }).examples(&[("FailureQ[$Failed]", "True"), ("FailureQ[2]", "False")]),
    f("Inactive", "Inactive[f][x] is f[x], but is not worked out"),
    f("Inactivate", "Inactivate[e] puts Inactive around the functions in e; Inactivate[e, f] around f").attrs(HOLD_FIRST).args(1, 2).run(Basis::Exact, |cx, a| {
        cx.spend(4 * a[0].size())?;
        let of = |h: &Expr| match a.get(1) {
            Some(p) => h == p || p.args_if(sym::ALTERNATIVES).is_some_and(|v| v.contains(h)),
            None => h.as_sym().is_some_and(|s| s != sym::LIST && cx.is_built_in(s)),
        };
        Ok(Out::Eval(a[0].rebuild_with(&|t| t.is_atom().then(|| t.clone()), &mut |t| if of(t.head()) { Expr::apply(Expr::call("Inactive", vec![t.head().clone()]), t.args().to_vec()) } else { t })))
    }).examples(&[("Inactivate[1+2]", "Inactive[Plus][1,2]")]),
    f("Activate", "Activate[e] works out what Inactive held back").args(1, 2).run(Basis::Exact, |cx, a| {
        cx.spend(4 * a[0].size())?;
        let of = |h: &Expr| a.get(1).is_none_or(|p| h == p || p.args_if(sym::ALTERNATIVES).is_some_and(|v| v.contains(h)));
        let r = a[0].rebuild_with(&|_| None, &mut |t| match t.args_of("Inactive") {
            Some([h]) if of(h) => h.clone(),
            _ => t,
        });
        Ok(if r == a[0] { Out::Done(r) } else { Out::Eval(r) })
    }).examples(&[("Activate[Inactive[Plus][1,2]]", "3")]),
    f("Timing", "Timing[e] gives the seconds of work that e took, without those that Pause waited, and its value").attrs(HOLD_ALL).args(1, 1).run(Basis::Exact, |cx, a| timed(cx, a, true)),
    f("AbsoluteTiming", "AbsoluteTiming[e] gives the seconds that e took by the clock, and its value").attrs(HOLD_ALL).args(1, 1).run(Basis::Exact, |cx, a| timed(cx, a, false)),
    f("RepeatedTiming", "RepeatedTiming[e] gives the shortest time of a few runs of e, and its value").attrs(HOLD_ALL).args(1, 1).run(Basis::Exact, |cx, a| {
        let mut best = (f64::INFINITY, Expr::null());
        for _ in 0..5 {
            let t = clock(cx)?;
            let v = cx.value(&a[0])?;
            best = (best.0.min(clock(cx)? - t), v);
        }
        cx.machine();
        Ok(Out::Done(Expr::list(vec![Expr::real(best.0), best.1])))
    }),
    f("TimeConstrained", "TimeConstrained[e, t, other] is the value of e, or other if that takes more than t seconds").attrs(HOLD_ALL).args(2, 3).run(Basis::Exact, |cx, a| {
        let t = cx.value(&a[1])?;
        let Some(t) = seconds(&t) else { return cx.refuse(Kind::Input, "TimeConstrained needs a number of seconds") };
        let _ = clock(cx)?;
        let (o, start) = (cx.st_mut().session.outside.clone(), clock(cx)?);
        within(cx, a, work::Limits { late: Some(Arc::new(move || o.seconds().is_none_or(|now| now - start > t))), ..Default::default() })
    }),
    f("MemoryConstrained", "MemoryConstrained[e, b, other] is the value of e, or other if that takes more than b bytes").attrs(HOLD_ALL).args(2, 3).run(Basis::Exact, |cx, a| {
        let b = cx.value(&a[1])?;
        let Some(b) = seconds(&b) else { return cx.refuse(Kind::Input, "MemoryConstrained needs a number of bytes") };
        within(cx, a, work::Limits { bytes: Some(b.min(1e18) as u64), ..Default::default() })
    }).examples(&[("MemoryConstrained[2+3,10^6]", "5")]),
    f("Compile", "Compile[{x, {n, _Integer}}, e] is a function that works with machine numbers").attrs(HOLD_ALL).args(2, 2).run(Basis::Exact, |cx, a| {
        let vars = a[0].args_if(sym::LIST).unwrap_or(std::slice::from_ref(&a[0]));
        let fine = |v: &Expr| v.as_sym().is_some_and(|s| !cx.is_built_in(s)) || v.args_if(sym::LIST).is_some_and(|v| matches!(v.len(), 2 | 3) && v[0].as_sym().is_some_and(|s| !cx.is_built_in(s)) && kind(&v[1]).is_some());
        if let Some(v) = vars.iter().find(|v| !fine(v)) {
            return cx.refuse(Kind::Input, format!("Write the variables as in Compile[{{x, {{n, _Integer}}}}, ...]; {} does not belong there", v.text(60).0));
        }
        Ok(Out::Done(Expr::call("CompiledFunction", vec![Expr::list(vars.to_vec()), a[1].clone()])))
    }).examples(&[("Compile[{x},x^2+1][2]", "5.")]),
    f("CompiledFunction", "what Compile gives").attrs(HOLD_ALL).on_head(compiled),
    f("Begin", "Begin[\"ctx`\"] makes new names in this context, until End[]").args(1, 1).run(Basis::Exact, |cx, a| {
        let c = context(cx, &a[0], true)?;
        let s = cx.kernel()?.session();
        s.before.push((s.context.clone(), s.path.clone(), false));
        let c = if let Some(rest) = c.strip_prefix('`') { s.context.clone() + rest } else { c };
        s.context = c.clone();
        Ok(shown(cx, Expr::str(c)))
    }),
    f("End", "End[] goes back to the context before Begin").args(0, 0).run(Basis::Exact, |cx, _| back(cx, false)),
    f("BeginPackage", "BeginPackage[\"name`\"] begins a package, until EndPackage[]").args(1, 2).run(Basis::Exact, |cx, a| {
        let c = context(cx, &a[0], false)?;
        let needs = a.get(1).map_or(vec![], |n| n.args_if(sym::LIST).map_or(vec![n.clone()], |v| v.to_vec()));
        let mut path = vec![c.clone()];
        for n in &needs {
            path.push(context(cx, n, false)?);
        }
        let s = cx.kernel()?.session();
        s.before.push((s.context.clone(), s.path.clone(), true));
        (s.context, s.path) = (c.clone(), path);
        if !s.packages.contains(&c) {
            s.packages.push(c);
        }
        let all = needs.into_iter().map(|n| Expr::call("Needs", vec![n])).collect();
        let c = Expr::str(cx.kernel()?.session().context.clone());
        Ok(match shown(cx, c.clone()) {
            _ if a.len() == 2 => Out::Eval(Expr::of(sym::COMPOUND, [all, vec![c]].concat())),
            o => o,
        })
    }),
    f("EndPackage", "EndPackage[] ends a package and makes its names known").args(0, 0).run(Basis::Exact, |cx, _| back(cx, true)),
    f("Context", "Context[] is the present context, and Context[x] the one of the name x").attrs(HOLD_FIRST).args(0, 1).run(Basis::Exact, |cx, a| {
        let Some(x) = a.first() else { return Ok(Out::Done(Expr::str(cx.kernel()?.session().context.clone()))) };
        let Some(s) = x.as_sym().or_else(|| x.as_str().map(Sym::new)) else { return cx.refuse(Kind::Input, format!("{} is not a name", x.text(60).0)) };
        Ok(Out::Done(Expr::str(match s.name().rfind('`') {
            Some(k) => &s.name()[..=k],
            None if cx.is_built_in(s) => "System`",
            None => GLOBAL,
        })))
    }).examples(&[("Context[Sin]", "\"System`\"")]),
    f("Get", "Get[\"file\"] reads a file and works it out, and gives the last value").args(1, 1).run(Basis::Exact, |cx, a| {
        let Some(n) = a[0].as_str().map(str::to_string) else { return cx.refuse(Kind::Input, "Get needs the name of a file, as a text") };
        read(cx, &n)
    }),
    f("Needs", "Needs[\"name`\"] reads a package if that has not been done").args(1, 2).run(Basis::Exact, |cx, a| {
        let c = context(cx, &a[0], false)?;
        if cx.kernel()?.session().packages.contains(&c) {
            let s = cx.kernel()?.session();
            if s.context != c && !s.path.contains(&c) {
                s.path.insert(0, c);
            }
            return Ok(shown(cx, Expr::null()));
        }
        let file = a.get(1).and_then(|f| f.as_str()).unwrap_or(&c).to_string();
        Ok(match read(cx, &file)? {
            Out::Then(e, r) => Out::Then(e, Box::new(Loaded(c, r))),
            o => o,
        })
    }),
    f("Names", "Names[\"Bin*\"] lists the names that begin with Bin").args(0, 1).run(Basis::Exact, |cx, a| {
        let p = pattern(cx, "Names", a)?;
        let v = cx.kernel()?.known_names(p)?;
        Ok(Out::Done(Expr::list(v.into_iter().map(Expr::str).collect())))
    }).examples(&[("Names[\"StringC*\"]", "{\"StringCases\",\"StringContainsQ\",\"StringCount\"}")]),
    f("Contexts", "Contexts[] lists the contexts that have names; Contexts[\"a*\"] those that fit").args(0, 1).run(Basis::Exact, |cx, a| {
        let p = pattern(cx, "Contexts", a)?;
        let s = cx.kernel()?.session();
        let mut v: Vec<String> = s.names.iter().filter_map(|n| Some(n[..=n.rfind('`')?].to_string())).chain(["System`".into(), GLOBAL.into()]).collect();
        cx.spend(8 * v.len() as u64)?;
        v.retain(|c| fits(p, c));
        v.sort_unstable();
        v.dedup();
        Ok(Out::Done(Expr::list(v.into_iter().map(Expr::str).collect())))
    }).examples(&[("Contexts[]", "{\"Global`\",\"System`\"}")]),
    f("Information", "Information[f] or ?f says what f is").attrs(HOLD_ALL).args(1, 2).run(Basis::Exact, |cx, a| {
        let name = a[0].as_str().map(str::to_string).or_else(|| a[0].as_sym().map(|s| s.name().to_string()));
        let Some(name) = name else { return cx.refuse(Kind::Input, format!("{} is not a name", a[0].text(60).0)) };
        let v = cx.kernel()?.known_names(&name)?;
        if name.contains(['*', '@']) && v.len() != 1 {
            return Ok(Out::Done(Expr::list(v.into_iter().map(Expr::str).collect())));
        }
        let Some(name) = v.first() else { return Ok(Out::Done(Expr::call("Missing", vec![Expr::str("UnknownSymbol"), Expr::str(name)]))) };
        let text = cx.kernel()?.told_about(Sym::new(name));
        Ok(Out::Done(Expr::str(text)))
    }).examples(&[("Information[Pi]", "\"Pi is a constant\"")]),
];

/// Which names are asked for: all of them if nothing is said.
fn pattern<'a>(cx: &Cx, h: &str, a: &'a [Expr]) -> Result<&'a str, Stop> {
    match a.first().map(|p| p.as_str()) {
        None => Ok("*"),
        Some(Some(p)) => Ok(p),
        Some(None) => cx.refuse(Kind::Input, format!("{h} needs a text such as \"Bin*\"")),
    }
}
/// `f["Message"]` of a `Failure`.
fn about(cx: &mut Cx, h: &Expr, a: &[Expr]) -> R {
    let ([tag, of], [k]) = (h.args(), a) else { return Ok(Out::Same) };
    let (Some(of), Some(name)) = (of.as_assoc(), k.as_str()) else { return Ok(Out::Same) };
    let get = |k: &str| of.get(&Expr::str(k)).cloned();
    Ok(match (get(name), name) {
        (Some(v), _) => Out::Eval(v),
        (_, "Tag") => Out::Done(tag.clone()),
        (_, "Message") => {
            let text = get("MessageTemplate").unwrap_or_else(|| Expr::str("Something went wrong"));
            let with = get("MessageParameters").map_or(vec![], |p| p.args_if(sym::LIST).map_or(vec![p.clone()], |v| v.to_vec()));
            let e = Expr::call("StringForm", [vec![text], with].concat());
            Out::Done(Expr::str(crate::data::strings::written(cx, &e, false)?))
        }
        _ => Out::Eval(Expr::call("Missing", vec![Expr::str("KeyAbsent"), k.clone()])),
    })
}
struct Reaped(Arc<Sown>, Vec<Expr>);
impl Resume for Reaped {
    fn resume(self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let of = cx.came();
        cx.st_mut().session.sown.retain(|w| !std::ptr::eq(w.as_ptr(), Arc::as_ptr(&self.0)));
        let got = std::mem::take(&mut *self.0.got.lock().unwrap());
        cx.spend(16 * got.len() as u64)?;
        let mut lists: Vec<(Expr, Vec<Expr>)> = vec![];
        let mut at = std::collections::HashMap::new();
        for (t, x) in got {
            let k = *at.entry(t.clone()).or_insert_with(|| {
                lists.push((t, vec![]));
                lists.len() - 1
            });
            lists[k].1.push(x);
        }
        let one = |cx: &mut Cx, p: &Expr| -> Result<Vec<Expr>, Stop> {
            let mut out = vec![];
            for (t, x) in &lists {
                let fits = t == p || cx.value(&Expr::fn2(sym::MATCHQ, t.clone(), p.clone()))?.is(sym::TRUE);
                if fits {
                    let l = Expr::list(x.clone());
                    out.push(self.1.get(1).map_or(l.clone(), |f| Expr::apply(f.clone(), vec![t.clone(), l])));
                }
            }
            Ok(out)
        };
        let sown = match self.1.first() {
            None => lists.into_iter().map(|l| Expr::list(l.1)).collect(),
            Some(p) => match p.args_if(sym::LIST) {
                Some(ps) => ps.iter().map(|p| one(cx, p).map(Expr::list)).collect::<Result<_, _>>()?,
                None => one(cx, p)?,
            },
        };
        Ok(Out::Eval(Expr::list(vec![guard(v, of), Expr::list(sown)])))
    }
    fn looks(&self) -> bool {
        false
    }
}
fn echo(cx: &mut Cx, e: &Expr, label: Option<&Expr>) {
    let l = label.map_or(String::new(), |l| l.as_str().map_or_else(|| l.to_string(), str::to_string) + " ");
    cx.note(format!(">> {l}{}", e.text(4000).0));
}
struct Echoed(Expr, Expr);
impl Resume for Echoed {
    fn resume(self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        echo(cx, &v, Some(&self.1));
        Ok(Out::Done(self.0))
    }
}
/// What the messages say that all functions share: `f::argx` where `f` has no text of its own for it.
pub(super) fn general(name: &str) -> Option<Expr> {
    Some(Expr::str(match name {
        "argx" => "`1` needs 1 argument, and `2` were given",
        "argr" => "`1` needs `2` arguments, and 1 was given",
        "argrx" => "`1` needs `3` arguments, and `2` were given",
        "argt" => "`1` needs `3` or `4` arguments, and `2` were given",
        "argct" => "`1` can't be used with `2` arguments",
        "optx" => "`1` is not an option of `2`",
        "nonopt" => "options were expected instead of `1` after argument `2` in `3`",
        "list" => "a list was expected as argument `1` of `2`",
        "string" => "a text was expected as argument `1` of `2`",
        "sym" => "a name was expected as argument `2` of `1`",
        "intp" => "a positive whole number was expected as argument `1` of `2`",
        "intnn" => "a whole number that is not negative was expected as argument `1` of `2`",
        "partw" => "`2` has no part `1`",
        "notfound" => "`1` was not found",
        _ => return None,
    }))
}
/// The name of a message in full.
pub(crate) fn message_name(e: &Expr) -> String {
    e.args().iter().map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_string)).collect::<Vec<_>>().join("::")
}
fn switch(cx: &mut Cx, a: &[Expr], off: bool) -> R {
    for m in a.iter().flat_map(|m| m.args_if(sym::LIST).unwrap_or(std::slice::from_ref(m))) {
        if m.is_sym("Assert") {
            cx.kernel()?.session().asserts = !off;
            continue;
        }
        if m.args_if(sym::MESSAGE_NAME).is_none() {
            return cx.refuse(Kind::Input, "A message has a name such as f::bad");
        }
        let (n, s) = (message_name(m), cx.kernel()?.session());
        if off { s.off.insert(n); } else { s.off.remove(&n); }
    }
    Ok(Out::Done(Expr::null()))
}
impl Cx<'_> {
    /// Ask for something outside of the kernel. What comes in is named in the result, with the time and a hash of the content,
    /// and the result is as good as this source. Only functions that are marked `ACTS` may do so. A draft leaves nothing
    /// behind, because it runs many times while something is dragged.
    pub fn reach(&mut self, w: &Wish) -> Result<Got, Stop> {
        let o = self.kernel()?.session().outside.clone();
        if self.drafts() && w.changes() {
            return self.refuse(Kind::Unsupported, w.refused("and a draft leaves nothing behind"));
        }
        self.spend(1000 + w.bytes().len() as u64 / 8)?;
        let at = self.located(w.name())?;
        let w = &w.at(&at);
        let got = match o.reach(w) {
            Ok(g) => g,
            Err(m) => return self.refuse(Kind::Unsupported, m),
        };
        let claim = match &got {
            Got::Bytes(b) if b.len() as u64 > Wish::MOST => return self.refuse(Kind::Budget, format!("{} is too long", w.name())),
            Got::Bytes(b) => {
                self.spend(10 * b.len() as u64)?;
                format!("{} bytes, SHA-256 {}", b.len(), quod_num::sha::sha256(b).iter().map(|b| format!("{b:02x}")).collect::<String>())
            }
            Got::Names(v) => format!("{} files and folders in it", v.len()),
            _ => return Ok(got),
        };
        let name = if w.name().is_empty() { "the folder of the program" } else { w.name() };
        let mut s = Source::new(name, claim);
        s.retrieved = o.now().map_or(String::new(), utc);
        self.source(Arc::new(s));
        Ok(got)
    }
}
/// `2026-12-24 15:30:05 UTC`, by the algorithm of Howard Hinnant for days since 1970.
fn utc(t: i64) -> String {
    let (day, s) = (t.div_euclid(86400) + 719_468, t.rem_euclid(86400));
    let (era, d) = (day.div_euclid(146_097), day.rem_euclid(146_097));
    let y = (d - d / 1460 + d / 36524 - d / 146_096) / 365;
    let n = d - (365 * y + y / 4 - y / 100);
    let m = (5 * n + 2) / 153;
    let (day, month) = (n - (153 * m + 2) / 5 + 1, if m < 10 { m + 3 } else { m - 9 });
    format!("{:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC", era * 400 + y + (month < 3) as i64, s / 3600, s / 60 % 60, s % 60)
}
/// Was this message switched off?
pub(super) fn is_off(cx: &mut Cx, name: &Expr) -> bool {
    !cx.st_mut().session.off.is_empty() && cx.st_mut().session.off.contains(&message_name(name))
}
pub(super) fn clock(cx: &mut Cx) -> Result<f64, Stop> {
    match cx.st_mut().session.outside.seconds() {
        Some(t) => Ok(t),
        None => cx.refuse(Kind::Unsupported, "There is no clock here"),
    }
}
pub(super) fn seconds(e: &Expr) -> Option<f64> {
    if e.is(sym::INFINITY) { Some(f64::INFINITY) } else { e.as_real().or_else(|| e.as_rat().map(|r| r.to_f64())).filter(|t| *t >= 0.0) }
}
fn timed(cx: &mut Cx, a: &[Expr], work: bool) -> R {
    let t = clock(cx)?;
    let waited = work.then_some(cx.st_mut().session.waited);
    Ok(Out::Then(a[0].clone(), Box::new(Timed(t, waited))))
}
/// When it began, and for `Timing` how long had been waited by then.
struct Timed(f64, Option<f64>);
impl Resume for Timed {
    fn resume(self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let t = clock(cx)? - self.0;
        let t = self.1.map_or(t, |w| (t - (cx.st_mut().session.waited - w)).max(0.0));
        let p = cx.came();
        cx.owes(&Prov::list(vec![Prov::basis_of(Basis::Machine), p]));
        Ok(Out::Done(Expr::list(vec![Expr::real(t), v])))
    }
    fn looks(&self) -> bool {
        false
    }
}
/// The value of `a[0]` within these limits, or that of `a[2]`. How far a computation comes depends on the machine.
fn within(cx: &mut Cx, a: &[Expr], lim: work::Limits) -> R {
    let ran = work::within(lim, || cx.value(&a[0]));
    cx.spend(0)?;
    if ran.why.is_none() {
        return Ok(Out::Done(ran.value?));
    }
    cx.st_mut().failed = None;
    cx.rests_on(Basis::Sampled);
    Ok(Out::Eval(a.get(2).cloned().unwrap_or_else(|| Expr::sym("$Aborted"))))
}
/// What a variable of `Compile` may be: a machine number, a whole number, or True and False.
fn kind(t: &Expr) -> Option<&'static str> {
    if t.is(sym::TRUE) || t.is(sym::FALSE) || t.as_str() == Some("Boolean") {
        return Some("Boolean");
    }
    ["Real", "Integer", "Complex"].into_iter().find(|n| t.args_if(sym::BLANK).is_some_and(|v| v.first().is_some_and(|h| h.is_sym(n))))
}
fn compiled(cx: &mut Cx, h: &Expr, a: &[Expr]) -> R {
    let [vars, body] = h.args() else { return Ok(Out::Same) };
    if vars.len() != a.len() {
        return cx.refuse(Kind::Input, format!("This compiled function takes {} arguments, not {}", vars.len(), a.len()));
    }
    let (mut names, mut values) = (vec![], vec![]);
    for (v, x) in vars.args().iter().zip(a) {
        let (name, kind) = v.args_if(sym::LIST).map_or((v, "Real"), |p| (&p[0], kind(&p[1]).unwrap_or("Real")));
        if cx.is_open(x) {
            return Ok(Out::Same);
        }
        let given = if x.is_list() || kind == "Complex" { cx.value(&Expr::fn1(sym::N, x.clone()))? } else { x.clone() };
        let value = match kind {
            _ if x.is_list() && kind == "Real" => Some(given),
            "Real" => cx.value(&Expr::fn1(sym::N, given))?.as_real().map(Expr::real),
            "Integer" => given.as_i64().map(Expr::from),
            "Boolean" => (given.is(sym::TRUE) || given.is(sym::FALSE)).then_some(given),
            _ => Some(given),
        };
        let Some(value) = value else { return cx.refuse(Kind::Input, format!("{} is not a value for the variable {name} of this compiled function", x.text(60).0)) };
        names.push(name.clone());
        values.push(value);
    }
    cx.machine();
    let numbers: Option<Vec<f64>> = values.iter().map(|v| v.as_real()).collect();
    if let (Some(x), Ok(p)) = (numbers, cx.compile(std::slice::from_ref(body), &names)) {
        cx.spend(4 * p.len() as u64)?;
        if let Some(y) = p.run(&x).and_then(|v| v.first().copied()).filter(|y| y.is_finite()) {
            return Ok(Out::Done(Expr::real(y)));
        }
    }
    let f = Expr::fn2(sym::FUNCTION, Expr::list(names), body.clone());
    Ok(Out::Eval(Expr::apply(f, values)))
}

/// A context as it is written: names with a mark after each.
fn context(cx: &Cx, e: &Expr, relative: bool) -> Result<String, Stop> {
    let fine = |c: &str| {
        let c = if relative { c.strip_prefix('`').unwrap_or(c) } else { c };
        c.strip_suffix('`').is_some_and(|c| c.split('`').all(|n| n.starts_with(|c: char| c.is_alphabetic() || c == '$') && n.chars().all(|c| c.is_alphanumeric() || c == '$')))
    };
    match e.as_str().filter(|c| fine(c)) {
        Some(c) => Ok(c.to_string()),
        None => cx.refuse(Kind::Input, format!("A context is written as \"name`\", and {} is none", e.text(60).0)),
    }
}
/// The contexts changed: `$Context` and `$ContextPath` say so.
fn shown(cx: &mut Cx, v: Expr) -> Out {
    if let Ok(k) = cx.kernel() {
        let s = k.session();
        let both = |v: &[String]| v.iter().map(String::as_str).chain(["System`", GLOBAL]).map(Expr::str).collect();
        let (c, p, all) = (s.context.clone(), both(&s.path), both(&s.packages));
        k.tell("$Context", Expr::str(c));
        k.tell("$ContextPath", Expr::list(p));
        k.tell("$Packages", Expr::list(all));
    }
    Out::Done(v)
}
fn back(cx: &mut Cx, package: bool) -> R {
    let s = cx.kernel()?.session();
    if s.before.last().is_none_or(|b| b.2 != package) {
        return cx.refuse(Kind::Input, if package { "EndPackage[] ends what BeginPackage began, and nothing was begun" } else { "End[] ends what Begin began, and nothing was begun" });
    }
    let (context, path, _) = s.before.pop().unwrap();
    let left = std::mem::replace(&mut s.context, context);
    s.path = path;
    if package && !s.path.contains(&left) {
        s.path.insert(0, left);
        return Ok(shown(cx, Expr::null()));
    }
    Ok(shown(cx, Expr::str(left)))
}
/// Longest file that is read.
const FILE: usize = 1 << 24;
fn read(cx: &mut Cx, name: &str) -> R {
    // A package is found by its context, wherever one stands
    let at = if name.ends_with('`') { name.to_string() } else { cx.located(name)? };
    let text = match cx.st_mut().session.outside.read(&at) {
        Ok(t) if t.len() <= FILE => t,
        Ok(_) => return cx.refuse(Kind::Budget, format!("{name} is too long")),
        Err(m) => return cx.refuse(Kind::Unsupported, m),
    };
    cx.spend(16 * text.len() as u64)?;
    let mut todo = match quod_expr::parse_all(&text) {
        Ok(v) => v,
        Err(e) => return cx.refuse(Kind::Input, format!("{name}: {}", e.msg)),
    };
    todo.reverse();
    let before = cx.value(&Expr::sym("$InputFileName"))?;
    let k = cx.kernel()?;
    k.tell("$InputFileName", Expr::str(name));
    let s = k.session();
    let r = Box::new(Reading { todo, contexts: (s.context.clone(), s.before.len()), before });
    r.resume(cx, Expr::null())
}
/// A file whose first expressions have been worked out.
struct Reading {
    todo: Vec<Expr>,
    contexts: (String, usize),
    /// The file that is read around this one.
    before: Expr,
}
impl Resume for Reading {
    fn resume(mut self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let Some(e) = self.todo.pop() else {
            // A file leaves the present context as it was.
            let s = cx.kernel()?.session();
            s.before.truncate(self.contexts.1);
            s.context = self.contexts.0;
            cx.kernel()?.tell("$InputFileName", self.before);
            return Ok(shown(cx, v));
        };
        // Names are looked up when their turn comes: what was read before may have changed the context.
        let e = cx.kernel()?.in_context(&e);
        Ok(Out::Then(e, self))
    }
    fn looks(&self) -> bool {
        false
    }
}
/// `Needs`, while the file of the package is read.
struct Loaded(String, Box<dyn Resume>);
impl Resume for Loaded {
    fn resume(self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let c = self.0;
        Ok(match self.1.resume(cx, v)? {
            Out::Then(e, r) => Out::Then(e, Box::new(Loaded(c, r))),
            _ if !cx.kernel()?.session().packages.contains(&c) => return cx.refuse(Kind::Input, format!("The file for {c} was read, and there is no such package in it")),
            _ => Out::Done(Expr::null()),
        })
    }
    fn looks(&self) -> bool {
        false
    }
}
