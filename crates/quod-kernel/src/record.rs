//! The one kind of result every screen shows: command line, notebook, answer page, link.
use crate::language::eval::Kernel;
use crate::prov::{Basis, Cond, Prov, Val, Why};
use crate::registry::{attr, Imp};
use crate::Refusal;
use quod_check::Proof;
use quod_expr::{flag, sym, wire, Expr, Source, Sym};
use quod_num::work;
use std::sync::Arc;

/// Worked out from the parts of the record; there is no way to set it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Grade {
    /// The independent checker accepted a claim about exactly this value, or about each element of this list, and the
    /// rest is definitions and exact arithmetic.
    Proved,
    /// Follows by definitions and exact arithmetic, perhaps from claims the checker accepted (`Record::evidence`), but
    /// none of them is about this value itself.
    Exact,
    /// Certain by rigorous bounds or by a certificate checked again, though not by the independent checker.
    Certified,
    /// Follows exactly from figures that a named source states.
    Sourced,
    /// Machine numbers, or agreement at sample points.
    Checked,
    /// A method gave this and nothing has confirmed it.
    Unverified,
    /// Not an answer: a refusal, or the question unchanged.
    NoClaim,
}
/// One line of an explanation: `to` follows from `from`, for the reason `rule`, with the lines that show why under it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Step {
    /// The name of a sentence, `power-rule`. Screens have the sentences in every language; `with` fills their gaps.
    pub rule: &'static str,
    pub with: Vec<Expr>,
    pub from: Expr,
    pub to: Expr,
    pub inner: Vec<Step>,
}
impl Step {
    pub fn new(rule: &'static str, from: Expr, to: Expr) -> Step {
        Step { rule, with: vec![], from, to, inner: vec![] }
    }
    /// An expression for the next gap in the sentence.
    pub fn with(mut self, e: Expr) -> Step {
        self.with.push(e);
        self
    }
}
/// Each condition once, also if two steps needed it for different reasons, and none that another one says already.
fn shown(p: &Prov, v: &Expr) -> Vec<Cond> {
    let mut seen = std::collections::HashSet::new();
    let p = p.whole();
    let there = p.calls_in(v);
    let open = |c: &Cond| c.call.as_ref().is_some_and(|f| there.contains(f));
    let needed = |w| matches!(w, Why::Rewrite | Why::Formula | Why::Assumed);
    let plain = |c: &Cond| nonzero(&c.pred).into_iter().map(|e| Cond::new(e, c.why)).collect::<Vec<_>>();
    let all: Vec<Cond> = p.conds().iter().filter(|c| c.why != Why::Number && !open(c)).flat_map(|c| plain(c)).filter(|c| seen.insert((c.pred.clone(), needed(c.why)))).collect();
    // `a != 0` beside `a > 0`.
    let said = |c: &Cond| c.pred.args_if(sym::UNEQUAL).is_some_and(|v| v.len() == 2 && [sym::GREATER, sym::LESS].iter().any(|op| seen.contains(&(Expr::of(*op, v.to_vec()), true))));
    all.iter().filter(|c| !said(c)).cloned().collect()
}
/// `-2 a Sqrt[b] != 0` says that `a != 0` and `b != 0`. Other conditions stay as they are.
fn nonzero(c: &Expr) -> Vec<Expr> {
    let Some([u, z]) = c.args_if(sym::UNEQUAL).filter(|v| v.len() == 2 && v[1].is_int(0)) else { return vec![c.clone()] };
    let (mut open, mut out) = (vec![u.clone()], vec![]);
    while let Some(u) = open.pop() {
        match (u.head_sym(), u.args()) {
            (Some(sym::TIMES), v) => open.extend(v.iter().rev().cloned()),
            (Some(sym::SQRT), [b]) => open.push(b.clone()),
            (Some(sym::POWER), [b, k]) if k.as_rat().is_some_and(|k| !k.is_zero()) => open.push(b.clone()),
            _ if u.as_rat().is_some_and(|u| !u.is_zero()) => {}
            _ => out.push(Expr::fn2(sym::UNEQUAL, u, z.clone())),
        }
    }
    out
}
/// `Record::show` cuts values that are longer than this many bytes, and says so.
const SHOWN: usize = 1 << 18;
#[derive(Clone, Debug)]
#[must_use]
pub struct Record {
    reading: Expr,
    value: Result<Expr, Refusal>,
    prov: Prov,
    notes: Vec<String>,
    printed: Vec<String>,
    because: Option<(Sym, Grade, String)>,
    lost: Option<Why>,
    steps: Vec<Step>,
    /// Functions of the table that occur in the question, with their revisions.
    made_with: Vec<(&'static str, u32)>,
    units: u64,
    /// The checker accepted a claim about this very value.
    proved: bool,
    /// Part of the question is still there.
    open: bool,
    seed: Option<u64>,
    draft: bool,
}
impl Record {
    /// The question as it was understood.
    pub fn reading(&self) -> &Expr {
        &self.reading
    }
    pub fn value(&self) -> Result<&Expr, &Refusal> {
        self.value.as_ref()
    }
    /// What the value needs. A call that stands for itself because a test could not be decided needs nothing: evaluated
    /// later, it is decided then.
    pub fn conditions(&self) -> Vec<Cond> {
        self.value.as_ref().map_or(vec![], |v| shown(&self.prov, v))
    }
    /// What element `k` of a list needs.
    pub fn conditions_of(&self, k: usize) -> Vec<Cond> {
        self.value.as_ref().ok().and_then(|v| v.at(k)).map_or(vec![], |v| shown(&self.prov.part(k), &v))
    }
    pub fn sources(&self) -> Vec<Arc<Source>> {
        let mut v = self.prov.whole().sources().to_vec();
        if let Ok(e) = &self.value {
            e.visit(&mut |t| {
                if let Some(l) = t.leaf_dyn() {
                    for s in l.sources() {
                        if !v.contains(s) {
                            v.push(s.clone());
                        }
                    }
                }
                t.flags() & flag::OBJ != 0
            });
        }
        v
    }
    /// Claims accepted by the checker that the value rests on.
    pub fn evidence(&self) -> Vec<Proof> {
        self.prov.whole().proofs().cloned().collect()
    }
    pub fn notes(&self) -> &[String] {
        &self.notes
    }
    /// How the answer was tested, if the test was about the whole of it and gave it this grade.
    pub fn because(&self) -> Option<&str> {
        let (h, g, why) = self.because.as_ref()?;
        (self.reading.head_sym() == Some(*h) && *g == self.grade()).then_some(why)
    }
    /// If the value is `Indeterminate` because a condition does not hold, why that condition was there. Only where a rewrite
    /// needed it is there no value; an assumption says nothing about the other cases.
    pub fn lost(&self) -> Option<Why> {
        self.lost.filter(|_| self.value.as_ref().is_ok_and(|v| v.is(sym::INDETERMINATE)))
    }
    /// The lines that `Print` wrote.
    pub fn printed(&self) -> &[String] {
        &self.printed
    }
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }
    pub fn units(&self) -> u64 {
        self.units
    }
    /// Where its random numbers began, if it used any. A note says how to get the same ones again.
    pub fn seed(&self) -> Option<u64> {
        self.seed
    }
    /// A quick look while something is dragged, and not the result: see [`Kernel::draft`].
    pub fn is_draft(&self) -> bool {
        self.draft
    }
    pub fn complete(&self) -> bool {
        !self.prov.whole().is_partial()
    }
    /// The checker was asked about the whole question afterwards, as it was typed, and accepted this claim. How the value was
    /// found no longer matters then, what it needs and where its figures come from does.
    pub fn settle(&mut self, p: Proof, why: impl Into<String>) {
        let Ok(v) = &self.value else { return };
        if p.is_trivial() || v.flags() & flag::INEXACT != 0 {
            return;
        }
        self.prov = self.prov.vouched().and(&Prov::proof(Arc::new(p), v.clone()));
        self.proved = true;
        self.because = self.reading.head_sym().map(|h| (h, self.grade(), why.into()));
    }
    pub fn grade(&self) -> Grade {
        let Ok(v) = &self.value else { return Grade::NoClaim };
        if self.open || self.draft {
            return Grade::NoClaim;
        }
        let basis = if self.sources().is_empty() { self.prov.whole().basis() } else { self.prov.whole().basis().min(Basis::Sourced) };
        match basis {
            Basis::Nothing => Grade::NoClaim,
            Basis::Unchecked => Grade::Unverified,
            Basis::Machine | Basis::Sampled => Grade::Checked,
            Basis::Sourced => Grade::Sourced,
            Basis::Certified => Grade::Certified,
            _ if v.flags() & flag::INEXACT != 0 => Grade::Checked,
            Basis::Exact if self.proved => Grade::Proved,
            Basis::Exact | Basis::Taught => Grade::Exact,
        }
    }
    pub fn show(&self) -> String {
        let mut s = match &self.value {
            Err(r) => return r.text.clone(),
            Ok(v) if self.draft => return format!("{}\n  note  this is a draft", v.text(SHOWN).0),
            Ok(v) => {
                let (t, cut) = v.text(SHOWN);
                if cut { format!("{t}\n  note  this is only the beginning of the result") } else { t }
            }
        };
        let all = self.conditions();
        let c = |w: &[Why]| -> Vec<String> { all.iter().filter(|c| w.contains(&c.why)).map(|c| c.pred.text(SHOWN).0).collect() };
        for (label, v) in [("valid when", c(&[Why::Rewrite, Why::Formula, Why::Assumed])), ("taking", c(&[Why::Default, Why::Undecided]))] {
            if !v.is_empty() {
                s += &format!("\n  {label}  {}", v.join(",  "));
            }
        }
        if !self.complete() {
            s += "\n  there may be more solutions";
        }
        let src = self.sources();
        if !src.is_empty() {
            s += &format!("\n  sources  {}", src.iter().map(|s| s.to_string()).collect::<Vec<_>>().join("; "));
        }
        self.notes.iter().for_each(|n| s += &format!("\n  note  {n}"));
        self.printed.iter().for_each(|n| s += &format!("\n  printed  {n}"));
        s
    }
    /// Stable bytes for a notebook cell or a link: an ordinary expression in the wire format.
    pub fn save(&self) -> Vec<u8> {
        let text = |s: &str| Expr::str(s);
        let value = match &self.value {
            Ok(_) if self.draft => Expr::call("Refused", vec![text("Unsupported"), text("This was a draft, and drafts are not kept")]),
            Ok(v) => v.clone(),
            Err(r) => Expr::call("Refused", vec![text(&format!("{:?}", r.kind)), text(&r.text)]),
        };
        let conds = self.conditions().iter().map(|c| Expr::list(vec![c.pred.clone(), text(&format!("{:?}", c.why))])).collect();
        let field = |k: &str, v: Expr| Expr::call("Rule", vec![Expr::str(k), v]);
        wire::encode(&Expr::call(
            "QuodResult",
            vec![
                field("reading", self.reading.clone()),
                field("value", value),
                field("conditions", Expr::list(conds)),
                field("complete", Expr::bool(self.complete())),
                field("said", text(&format!("{:?}", self.grade()))),
                field("claims", Expr::list(self.evidence().iter().map(|p| Expr::call("HoldComplete", vec![p.claim().clone()])).collect())),
                field("sources", Expr::list(self.sources().iter().map(|s| text(&s.to_string())).collect())),
                field("made with", Expr::list(self.made_with.iter().map(|(n, r)| Expr::list(vec![text(n), Expr::from(*r as i64)])).collect())),
            ],
        ))
    }
}
/// A result read from a file. It says what was claimed then, never that it is so: a file is not evidence, so this type
/// has no grade. Evaluate `reading` again for a `Record`. Fields that this version does not know are kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved(Expr);
impl Saved {
    /// `k` is the kernel that will evaluate what is in it. The variables of a `Module` that a result still mentions had
    /// numbers in the session that wrote it; they get new ones here, so that they are nobody else's.
    pub fn load(b: &[u8], k: &Kernel) -> Result<Saved, String> {
        let e = wire::decode(b).map_err(|e| e.to_string())?;
        if !e.head().is_sym("QuodResult") {
            return Err("This is not a saved result".into());
        }
        Ok(Saved(k.adopt(&e).ok_or("This session has used up its local variables")?))
    }
    pub fn get(&self, field: &str) -> Option<&Expr> {
        self.0.args().iter().find(|r| r.args().first().and_then(|k| k.as_str()) == Some(field))?.args().get(1)
    }
    pub fn reading(&self) -> Option<&Expr> {
        self.get("reading")
    }
    /// Did a function used here get a new revision, or disappear?
    pub fn stale(&self, k: &Kernel) -> bool {
        self.get("made with").is_none_or(|v| {
            v.args().iter().any(|p| match p.args() {
                [n, r] => n.as_str().and_then(|n| k.reg.get(quod_expr::Sym::new(n))).map(|f| f.revision as i64) != r.as_i64(),
                _ => true,
            })
        })
    }
}
impl Kernel {
    /// Evaluate an input within limits and say everything about the result.
    pub fn answer(&mut self, e: &Expr, lim: work::Limits) -> Record {
        let _ = (self.take_notes(), std::mem::take(&mut self.cx.printed), self.cx.because.take(), self.cx.lost.take());
        self.cx.session.dice.next_input();
        self.tell("$Line", Expr::from(self.history.len() as i64 + 1));
        let ran = work::within(lim, || {
            let e = self.in_context(e);
            self.eval(&e)
        });
        let (value, prov) = match (ran.value, ran.why) {
            // A value computed while the budget ran out may rest on half a computation.
            (Ok(_), Some((why, text))) => (Err(Refusal::stopped(why, text)), Prov::NONE),
            (Ok(v), None) => {
                let r = (Ok(v.expr().clone()), v.prov().clone());
                self.history.push(v);
                self.inputs.push(e.clone());
                r
            }
            (Err(r), _) => (Err(r), Prov::NONE),
        };
        let (mut notes, printed) = (self.take_notes(), std::mem::take(&mut self.cx.printed));
        let prov = if prov.is_none() { prov } else { prov.without(&|c| self.about_nobody(c)) };
        let seed = Some(self.cx.session.dice.seed).filter(|_| self.cx.session.dice.used && value.is_ok());
        if let Some(n) = seed {
            notes.push(format!("The random numbers follow from the seed {n}: after SeedRandom[{n}] the same question gives the same answer"));
        }
        let steps = self.cx.steps.as_mut().map(std::mem::take).unwrap_or_default();
        let (mut proved, mut open) = (false, false);
        if let Ok(v) = &value {
            // A name of the claim that has a value now stands for something else.
            let plain = |e: &Expr| !e.any(&mut |t| t.as_sym().is_some_and(|s| self.defs.get(s).is_some_and(|d| d.has_value(s) || d.has_rules())));
            proved = prov.whole().proves(v, &|p| plain(p.claim()));
            open = self.unanswered(e, v);
            let more = self.strangers(e, v, &notes);
            notes.extend(more);
        }
        let mut made_with = vec![];
        e.visit(&mut |t| {
            if let Some(f) = t.as_sym().or(t.head_sym()).and_then(|s| self.reg.get(s)) {
                if !made_with.contains(&(f.name, f.revision)) {
                    made_with.push((f.name, f.revision));
                }
            }
            true
        });
        Record { reading: e.clone(), value, prov, notes, printed, because: self.cx.because.take(), lost: self.cx.lost.take(), steps, made_with, units: ran.units, proved, open, seed, draft: self.cx.session.draft }
    }
    /// Is this a condition on something that no value can be given to? A rule that was tried on a pattern asks whether
    /// `x_ > 3`, and a search through all parts of a list whether its head is positive.
    fn about_nobody(&self, c: &Expr) -> bool {
        const TAKE_PATTERNS: [&str; 18] = [
            "MatchQ", "FreeQ", "MemberQ", "Cases", "Count", "Position", "FirstCase", "FirstPosition", "DeleteCases", "Switch", "Replace", "ReplaceAll", "ReplaceRepeated",
            "ReplaceList", "StringMatchQ", "StringContainsQ", "StringFreeQ", "Function",
        ];
        const OF_NUMBERS: [&str; 9] = ["Less", "Greater", "LessEqual", "GreaterEqual", "Positive", "Negative", "NonNegative", "NonPositive", "Element"];
        let mut found = false;
        c.visit(&mut |t| {
            let Some(h) = t.head_sym().map(|h| h.name()) else { return true };
            // The name of a function, and not the value that it may have: `List`, but no domain and no constant.
            let function = |x: &Expr| x.as_sym().and_then(|s| self.reg.get(s)).is_some_and(|f| !f.is_inert() || x.is(sym::LIST));
            let of = if h == "Element" { t.len().min(1) } else { t.len() };
            found |= t.flags() & flag::PATTERN != 0 && ["Pattern", "Blank", "BlankSequence", "BlankNullSequence"].contains(&h)
                || OF_NUMBERS.contains(&h) && t.args().iter().take(of).any(function);
            !found && !TAKE_PATTERNS.contains(&h)
        });
        found
    }
    /// Is part of the question still there: a search that found nothing, or a function that had nothing to say?
    fn unanswered(&self, question: &Expr, v: &Expr) -> bool {
        // What is asked for, without what is done before.
        let mut q = question;
        while let (Some(sym::ASSUMING | sym::COMPOUND | sym::MODULE | sym::WITH | sym::BLOCK | sym::SET), [.., last]) | (Some(sym::CATCH | sym::EVALUATE), [last]) = (q.head_sym(), q.args()) {
            q = last;
        }
        let half = |e: &Expr| matches!(e.args_if(sym::POWER), Some([_, x]) if *x == Expr::frac(1, 2));
        let same = q.head_sym().filter(|s| v.head_sym() == Some(*s)).is_some_and(|s| match self.reg.get(s) {
            None => true,
            // Sums, products and powers are values, and may have become simpler. So may the angle of a sine.
            Some(f) => crate::cx::is_branch(s) || s != sym::POWER && f.attrs & attr::CANONICAL == 0 && matches!(f.imp, Imp::Run(..) | Imp::Parts(_) | Imp::Body(_)) && (f.attrs & attr::NUMERIC == 0 || v.leaves() >= q.leaves()),
        });
        same || !v.is_atom() && q == v || q.head_sym() == Some(sym::SQRT) && half(v)
            || v.any(&mut |t| t.head_sym().is_some_and(|s| self.reg.searches(s)))
            || self.undecimal(q, v)
    }
    /// Is there a function of numbers left where a decimal should be, as in `Binomial[0.5, 0.25]`, or what `N` was asked
    /// about, such as the name of a number that is not known here? Then no digit was worked out, and none is certain.
    fn undecimal(&self, q: &Expr, v: &Expr) -> bool {
        let decimals = q.head_sym() == Some(sym::N);
        if !decimals && v.flags() & flag::INEXACT == 0 {
            return false;
        }
        if decimals && v.as_sym().is_some_and(|s| !quod_expr::is_constant_sym(s)) && q.args().first() == Some(v) {
            return true;
        }
        let mut left = false;
        v.visit(&mut |t| {
            let Some(s) = t.head_sym() else { return !left };
            left |= !matches!(s, sym::PLUS | sym::TIMES | sym::POWER) && t.len() > 0 && (decimals || t.args().iter().any(|a| a.flags() & flag::INEXACT != 0))
                && self.reg.get(s).is_some_and(|f| f.attrs & attr::NUMERIC != 0) && t.args().iter().all(crate::arithmetic::digits::nameless);
            !left && !matches!(s, sym::HOLD | sym::HOLD_FORM | sym::HOLD_COMPLETE | sym::FUNCTION)
        });
        left
    }
    /// Collect the lines of explanations from now on, or stop doing so.
    pub fn explain(&mut self, on: bool) {
        self.cx.steps = on.then(Vec::new);
    }
    /// An expression from outside the session, with fresh numbers for the variables of `Module` in it.
    fn adopt(&self, e: &Expr) -> Option<Expr> {
        if e.flags() & flag::TEMP == 0 {
            return Some(e.clone());
        }
        let mut new = std::collections::HashMap::new();
        let mut enough = true;
        e.visit(&mut |t| {
            if let Some(s) = t.as_sym().filter(|s| s.serial() != 0) {
                new.entry(s).or_insert_with(|| self.serials().take(1).map(|k| s.temporary(k)).unwrap_or_else(|| {
                    enough = false;
                    s
                }));
            }
            t.flags() & flag::TEMP != 0
        });
        enough.then(|| e.rebuild_with(&|t| if t.flags() & flag::TEMP == 0 { Some(t.clone()) } else { t.as_sym().and_then(|s| new.get(&s)).map(|s| Expr::symbol(*s)) }, &mut |t| t))
    }
    pub fn input(&mut self, src: &str) -> Result<Record, String> {
        let e = quod_expr::parse(src).map_err(|e| e.msg)?;
        // `t$1` is how a variable of a `Module` is printed. Typed, it would be another symbol that looks the same.
        let mut bad = None;
        e.visit(&mut |t| {
            if let Some((_, k)) = t.as_sym().and_then(|s| s.name().rsplit_once('$')) {
                bad = bad.take().or((!k.is_empty() && k.bytes().all(|c| c.is_ascii_digit())).then(|| t.to_string()));
            }
            bad.is_none()
        });
        if let Some(s) = bad {
            return Err(format!("{s} is the name of a local variable of an earlier computation and cannot be typed. Use its value instead"));
        }
        Ok(self.answer(&e, work::Limits { units: Some(3_000_000_000), bytes: Some(1 << 30), ..Default::default() }))
    }
    /// An earlier result, conditions included.
    pub fn out(&self, k: usize) -> Option<&Val> {
        self.history.get(k)
    }
}
