//! A proof that a person writes, line by line. Every line is judged by itself: numbers are looked for that fit everything
//! above and not this line, and only then a proof that it follows from what stands above. A line that is wrong or open is not
//! used further down. When the end is reached, the lines are put together to one proof file for the whole statement.
use crate::refute::search;
use crate::sentence::{self, symbols};
use crate::statement::*;
use crate::{attempt, by_ideas, prove, with_conditions, File};
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{convert::{from_poly, to_poly, Gens}, Poly};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    /// Stands in the statement, or is what this part begins with
    Given,
    Follows,
    /// There are numbers that fit all above and not this
    Wrong,
    /// Neither a proof nor such numbers
    Open,
    Unread,
    /// The name of a part, and what is supposed in it
    Part,
    /// A line that says nothing, such as `qed`
    Word,
}
#[derive(Clone, Debug)]
pub struct Line {
    pub number: usize,
    pub source: String,
    pub mark: Mark,
    /// What was understood, if that is not what stands there
    pub read: String,
    /// From what it follows, or the numbers against it
    pub why: String,
    /// The step is large: the ideas that the machine needed for it
    pub how: Vec<String>,
    /// How many parts are open around it
    pub depth: usize,
}
#[derive(Clone, Debug)]
pub struct Sheet {
    pub reading: String,
    pub statement: Option<Statement>,
    /// Why there is nothing to prove here: it was not read, or it is false
    pub stop: Option<String>,
    pub lines: Vec<Line>,
    /// What is still to be done, one sentence each
    pub open: Vec<String>,
    pub complete: bool,
    pub file: Option<File>,
    /// The file was made from these lines, and is not a proof that the machine found by itself
    pub own: bool,
    /// The next steps of the machine's own proof from here, as many as were asked for
    pub hints: Vec<String>,
}

/// What stands above a line
#[derive(Clone, Debug)]
struct Known {
    claim: Claim,
    from: From,
    /// The suppositions behind it, by their places among the known
    rests: Vec<usize>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum From { Condition, Added, Line(usize), Supposed(usize), Step }
#[derive(Clone, Debug)]
enum Verdict {
    /// From these, by a proof of this statement; the ideas if the step is large
    Follows(Vec<usize>, Statement, Vec<String>),
    /// These numbers fit all that is above, and the claim is wrong for them
    Wrong(Values),
    /// Right only where these hold as well
    Where(Vec<Claim>),
    /// What stands above cannot be so together, and everything would follow
    Clash,
    Open,
}

/// The steps of the whole proof, for the file
#[derive(Clone, Debug)]
pub(crate) enum Act {
    /// A claim, and the closed statement by which it follows
    Have(Statement),
    /// A new letter with its equation. With a statement: its value is whole, or something is divided
    Name { letter: Arc<str>, says: Claim, value: Expr, whole: Option<Statement> },
    Cases { goal: Claim, cover: Statement, cases: Vec<(Claim, Vec<Act>)> },
    Against { goal: Claim, supposed: Claim, acts: Vec<Act> },
    Ways { goal: Claim, ways: Vec<(Claim, Vec<Act>)> },
    /// The statement for each number up to the one where the lines begin, and from one number to the next
    Induct { goal: Claim, letter: Arc<str>, low: i64, first: Vec<Statement>, start: (i64, Vec<Act>), step: (Arc<str>, Vec<Act>) },
}
#[derive(Clone, PartialEq, Debug)]
enum Part { Whole, Case, Against, Way, Start(i64), Step(Arc<str>) }
struct Frame {
    part: Part,
    line: usize,
    supposed: Option<Claim>,
    goal: Claim,
    /// Where this part begins among the known and the letters
    known: usize,
    letters: usize,
    acts: Vec<Act>,
    reached: bool,
    /// The parts that are closed
    done: Vec<Done>,
    /// The letter of an induction, and the least number of which the statement speaks
    ind: Option<(Arc<str>, i64)>,
}
struct Done { part: Part, line: usize, supposed: Option<Claim>, acts: Vec<Act>, known: Vec<Known>, letters: Vec<Letter>, reached: bool, start: usize }

struct Page {
    known: Vec<Known>,
    letters: Vec<Letter>,
    frames: Vec<Frame>,
    lines: Vec<Line>,
    /// The first and last term of the row of equations that is being written, the sign between them, and whether all its steps hold
    row: Option<(Expr, Expr, Rel, bool)>,
    root: Statement,
    /// All letters that the pupil used, for the file
    all: Vec<Arc<str>>,
    /// The line that is being read
    now: usize,
}

fn same_letters(c: &[&Claim]) -> Vec<Arc<str>> {
    let mut out: Vec<Arc<str>> = vec![];
    for x in c.iter().flat_map(|c| c.formulas()).flat_map(symbols) { if !out.contains(&x) { out.push(x); } }
    out
}
/// The first prime that is in k an odd number of times. There is one if the root of k is no whole number
pub(crate) fn odd_prime(k: i64) -> Option<i64> { (2..=k).find(|p| k % p == 0 && { let (mut m, mut e) = (k, 0); while m % p == 0 { m /= p; e += 1; } e % 2 == 1 }) }
fn state(known: &[Known], u: &[usize], letters: &[Letter], claim: &Claim) -> Statement {
    let given: Vec<Claim> = u.iter().map(|k| known[*k].claim.clone()).collect();
    let used = same_letters(&given.iter().chain([claim]).collect::<Vec<_>>());
    Statement { there: false, letters: letters.iter().filter(|l| used.contains(&l.name)).cloned().collect(), given, added: 0, claim: claim.clone() }
}
fn nothing() -> Claim { Claim::Rel(Rel::Eq, 0.into(), 1.into()) }
fn refutable(s: &Statement) -> bool { attempt(&Statement { claim: nothing(), ..s.clone() }, false).is_some() }
/// Does it follow, and has every division in it a value? Whether ideas were needed that are no calculation
fn holds(s: &Statement) -> Option<bool> { by_ideas(s, false).filter(|_| !s.has("Power") && !s.has("Sqrt") || with_conditions(s.clone()).added == 0) }

thread_local! { static SEEN: RefCell<HashMap<String, Verdict>> = RefCell::new(HashMap::new()); }
/// The same line under the same lines gets its verdict again, so a sheet is not worked out anew with every line that is added
fn judged(known: &[Known], letters: &[Letter], claim: &Claim) -> Verdict {
    let key = format!("{letters:?} {:?} {claim:?}", known.iter().map(|k| (&k.claim, &k.rests)).collect::<Vec<_>>());
    if let Some(v) = SEEN.with(|s| s.borrow().get(&key).cloned()) { return v }
    let v = judge(known, letters, claim);
    SEEN.with(|s| { let mut s = s.borrow_mut(); if s.len() > 500 { s.clear(); } s.insert(key, v.clone()); });
    v
}
fn judge(known: &[Known], letters: &[Letter], claim: &Claim) -> Verdict {
    let all: Vec<usize> = (0..known.len()).collect();
    let s = state(known, &all, letters, claim);
    let look = search(&s);
    if let Some(v) = look.found { return Verdict::Wrong(v) }
    if look.fits.is_some() { return follows(known, letters, claim, &all) }
    if !refutable(&s) { return follows(known, letters, claim, &all) }
    // What stands above cannot be so together: that is the way of a proof by contradiction. From that alone everything follows,
    // so a line has to follow from a part that can hold
    if *claim == nothing() { return follows(known, letters, claim, &all) }
    let (mut wrong, mut open) = (None, false);
    for r in all.iter().rev().filter(|k| known[**k].rests == [**k]) {
        let u: Vec<usize> = all.iter().copied().filter(|k| !known[*k].rests.contains(r)).collect();
        let s = state(known, &u, letters, claim);
        let look = search(&s);
        if look.found.is_some() { wrong = wrong.or(look.found); continue }
        if look.fits.is_none() && refutable(&s) { open = true; continue }
        match follows(known, letters, claim, &u) { v @ Verdict::Follows(..) => return v, _ => open = true }
    }
    match wrong { Some(v) if !open => Verdict::Wrong(v), _ => Verdict::Clash }
}
/// From as few of these as possible, the last ones first
fn follows(known: &[Known], letters: &[Letter], claim: &Claim, u: &[usize]) -> Verdict {
    let s = |u: &[usize]| state(known, u, letters, claim);
    let whole = with_conditions(s(u));
    if whole.added > 0 {
        let c = whole.given[..whole.added].to_vec();
        return if attempt(&whole, false).is_some() { Verdict::Where(c) } else { Verdict::Open };
    }
    let mut tries: Vec<Vec<usize>> = vec![vec![]];
    tries.extend(u.iter().rev().take(4).map(|k| vec![*k]));
    if u.len() > 2 { tries.push(u[u.len() - 2..].to_vec()); }
    if u.len() > 1 { tries.push(u.to_vec()); }
    let mut found = None;
    for t in tries { match holds(&s(&t)) { Some(false) => { found = Some((t, false)); break } Some(true) if found.is_none() => found = Some((t, true)), _ => {} } }
    let Some((mut base, big)) = found else { return Verdict::Open };
    for k in base.clone() { let less: Vec<usize> = base.iter().copied().filter(|j| *j != k).collect(); if base.len() > 1 && holds(&s(&less)).is_some_and(|b| b <= big) { base = less; } }
    let s = s(&base);
    let Some(f) = prove(&s, false, search(&s).fits.as_ref()) else { return Verdict::Open };
    Verdict::Follows(base, s, if big { f.notes } else { vec![] })
}

// ---------- the same in other words ----------
/// Sums and powers that end at n + 1 are written with those that end at n
fn unfold(e: &Expr) -> Expr {
    let shift = |n: &Expr| { let mut g = Gens::default(); let p = to_poly(n, &mut g)?; let c = p.terms().find(|t| t.0.iter().all(|e| *e == 0)).map_or(Rat::zero(), |t| t.1.clone()); let c = c.to_i64().filter(|c| c.abs() < 60)?; Some((from_poly(&p.sub(&Poly::constant(c.into())), &g), c, p.as_constant().is_some())) };
    let call = |h: &str, v: Vec<Expr>| Expr::call(h, v);
    e.rebuild(&|_| false, &mut |t| match (t.head_name(), t.args()) {
        (Some(DOTS), [u, r, _]) => {
            let [k, from, to] = r.args() else { return t };
            let (Some((base, c, number)), Some(a)) = (shift(to), from.as_i64()) else { return t };
            let at = |x: Expr| u.subst_raw(k, &x);
            if number { return if c >= a - 1 { call("Plus", (a..=c).map(|j| at(j.into())).chain([0.into()]).collect()) } else { t } }
            let sum = call(DOTS, vec![u.clone(), call("List", vec![k.clone(), from.clone(), base.clone()]), Expr::str("")]);
            if c < 0 { return call(DOTS, vec![u.clone(), r.clone(), Expr::str("")]) }
            call("Plus", std::iter::once(sum).chain((1..=c).map(|j| at(call("Plus", vec![base.clone(), j.into()])))).collect())
        }
        (Some("Power"), [b, n]) if n.as_rat().is_none() => match shift(n) { Some((base, c, false)) if c > 0 => call("Times", vec![call("Power", vec![b.clone(), base]), call("Power", vec![b.clone(), c.into()])]), _ => t },
        _ => t,
    })
}
/// a == b in form: what stands in a sum or product may be in any order
fn form(e: &Expr) -> String {
    let mut v: Vec<String> = e.args().iter().map(form).collect();
    if matches!(e.head_name(), Some("Plus" | "Times")) { v.sort(); }
    // 2^((n + 1) - 1) is 2^n
    if let (Some("Power"), [_, n]) = (e.head_name(), e.args()) { let mut g = Gens::default(); if let Some(p) = to_poly(n, &mut g) { v[1] = from_poly(&p, &g).to_string(); } }
    if v.is_empty() { e.to_string() } else if e.head_name() == Some(DOTS) { unfold(e).to_string() } else { format!("{}({})", e.head_name().unwrap_or(""), v.join(",")) }
}
fn difference(a: &Expr, b: &Expr, g: &mut Gens) -> Option<Poly> { Some(to_poly(&unfold(a), g)?.sub(&to_poly(&unfold(b), g)?)) }
/// Do both say the same, as far as one can see without a proof?
fn alike(a: &Claim, b: &Claim) -> bool { same(a, b, 2) }
/// How free: 0 only in the order of terms, 1 each side may be written in another way, 2 x^2 = 5 x and x^2 - 5 x = 0 are the same
fn same(a: &Claim, b: &Claim, free: u8) -> bool {
    let alike = |a: &Claim, b: &Claim| same(a, b, free);
    match (a, b) {
        (Claim::Rel(r, a, b), Claim::Rel(s, c, d)) => {
            let turned = |r: Rel| match r { Rel::Lt => Rel::Gt, Rel::Gt => Rel::Lt, Rel::Le => Rel::Ge, Rel::Ge => Rel::Le, r => r };
            let (s, c, d) = if r == s { (*s, c, d) } else if *r == turned(*s) { (*r, d, c) } else { return false };
            let sym = matches!(s, Rel::Eq | Rel::Ne);
            let (fa, fb, fc, fd) = (form(a), form(b), form(c), form(d));
            if fa == fc && fb == fd || sym && fa == fd && fb == fc { return true }
            if free == 0 { return false }
            let mut g = Gens::default();
            let (Some(p), Some(q)) = (difference(a, b, &mut g), difference(c, d, &mut g)) else { return false };
            // 0 = 0 says nothing about an identity
            if p.is_zero() || q.is_zero() { return false }
            if free == 1 {
                let mut same = |a: &Expr, b: &Expr| difference(a, b, &mut g).is_some_and(|p| p.is_zero());
                return same(a, c) && same(b, d) || sym && same(a, d) && same(b, c)
            }
            let (Some(x), Some(y)) = (p.terms().next().map(|t| t.1.clone()), q.terms().next().map(|t| t.1.clone())) else { return false };
            let by = &x / &y;
            (sym || by > Rat::zero()) && q.scale(&by) == p
        }
        (Claim::Rest { of: a, by, rest, never }, Claim::Rest { of: b, by: by2, rest: rest2, never: never2 }) => {
            let plain = |by: i64, rest: i64, never: bool| if by == 2 && never { (1 - rest, false) } else { (rest, never) };
            let mut g = Gens::default();
            by == by2 && plain(*by, *rest, *never) == plain(*by2, *rest2, *never2) && (form(a) == form(b) || difference(a, b, &mut g).is_some_and(|p| p.is_zero()))
        }
        (Claim::Or(v), Claim::Or(w)) | (Claim::And(v), Claim::And(w)) => v.len() == w.len() && v.iter().all(|a| w.iter().any(|b| alike(a, b))) && w.iter().all(|a| v.iter().any(|b| alike(a, b))),
        (Claim::Not(a), Claim::Not(b)) => alike(a, b),
        (Claim::Iff(a, b), Claim::Iff(c, d)) => alike(a, c) && alike(b, d) || alike(a, d) && alike(b, c),
        (Claim::Divides(a, b), Claim::Divides(c, d)) => form(a) == form(c) && form(b) == form(d),
        (a, b) => a.say() == b.say(),
    }
}
/// With another formula in the place of a letter; the words of a sum change with it
fn at(c: &Claim, x: &str, by: &Expr) -> Claim {
    let sym = Expr::sym(x);
    let word = { let t = say(by); if by.is_atom() && by.as_rat().is_none_or(|r| !r.is_neg()) { t } else { format!("({t})") } };
    let typed = |t: &str| {
        let (mut out, mut w) = (String::new(), String::new());
        for c in t.chars().chain(['\0']) {
            if c.is_ascii_alphabetic() { w.push(c); continue }
            // 2n - 1 for n = 3 is 2*3 - 1
            if w == x && by.as_rat().is_some() && out.ends_with(|c: char| c.is_ascii_digit()) { out.push('*'); }
            out += if w == x { &word } else { &w };
            w.clear();
            if c != '\0' { out.push(c); }
        }
        out
    };
    let f = |e: &Expr| e.subst_raw(&sym, by).rebuild(&|_| false, &mut |t| match t.args_of(DOTS) { Some([u, r, s]) => Expr::call(DOTS, vec![u.clone(), r.clone(), Expr::str(&s.as_str().map_or(String::new(), typed))]), _ => t });
    map(c, &f)
}
pub(crate) fn map(c: &Claim, f: &dyn Fn(&Expr) -> Expr) -> Claim {
    let all = |v: &[Claim]| v.iter().map(|c| map(c, f)).collect();
    match c {
        Claim::Rel(r, a, b) => Claim::Rel(*r, f(a), f(b)),
        Claim::Rest { of, by, rest, never } => Claim::Rest { of: f(of), by: *by, rest: *rest, never: *never },
        Claim::Whole(e) => Claim::Whole(f(e)),
        Claim::Prime(e) => Claim::Prime(f(e)),
        Claim::TwoPrimes(e) => Claim::TwoPrimes(f(e)),
        Claim::NoRoot(k) => Claim::NoRoot(*k),
        Claim::Divides(a, b) => Claim::Divides(f(a), f(b)),
        Claim::Or(v) => Claim::Or(all(v)),
        Claim::And(v) => Claim::And(all(v)),
        Claim::One(v) => Claim::One(all(v)),
        Claim::Not(c) => Claim::Not(Box::new(map(c, f))),
        Claim::Iff(a, b) => Claim::Iff(Box::new(map(a, f)), Box::new(map(b, f))),
    }
}
/// The sums of a line as sums of the statement: 1 + 2 + ... + (n + 1) is the one that goes to n, one step further
fn aligned(c: &Claim, root: &Statement) -> Claim {
    let mut own: Vec<Expr> = vec![];
    root.all_claims().for_each(|c| c.formulas().iter().for_each(|e| { e.any(&mut |t| { if t.head_name() == Some(DOTS) { own.push(t.clone()); } false }); }));
    if own.is_empty() { return c.clone() }
    let k = Expr::sym("k#");
    map(c, &|e| e.rebuild(&|_| false, &mut |t| {
        let Some([u, r, s]) = t.args_of(DOTS) else { return t };
        let [_, from, to] = r.args() else { return t };
        let Some(from) = from.as_i64() else { return t };
        for o in &own {
            let (v, first) = (&o.args()[0], o.args()[1].args()[1].as_i64().unwrap_or(1));
            // t(k) = v(k + d) for thirty numbers, which are more than such short rules can agree on by chance
            let d = first - from;
            let val = |e: &Expr, n: i64| value(&e.subst_raw(&k, &n.into()), &Values::new());
            if (from..from + 30).all(|n| val(u, n).is_some() && val(u, n) == val(v, n + d)) {
                let to = if d == 0 { to.clone() } else { let mut g = Gens::default(); to_poly(&Expr::call("Plus", vec![to.clone(), d.into()]), &mut g).map_or(to.clone(), |p| plus_last(from_poly(&p, &g))) };
                return Expr::call(DOTS, vec![v.clone(), Expr::call("List", vec![k.clone(), first.into(), to]), s.clone()]);
            }
        }
        t
    }))
}
/// n + 1 and not 1 + n
fn plus_last(e: Expr) -> Expr {
    match e.args_of("Plus") { Some([a, rest @ ..]) if a.as_rat().is_some() => Expr::call("Plus", rest.iter().chain([a]).cloned().collect()), _ => e }
}

// ---------- the words of a line ----------
fn strip<'a>(t: &'a str, ws: &[&str]) -> Option<&'a str> {
    ws.iter().find_map(|w| t.get(..w.len()).filter(|p| p.eq_ignore_ascii_case(w)).map(|_| t[w.len()..].trim_start()))
}
const JOINTS: [&str; 44] = ["then ", "so ", "and ", "also ", "but ", "now ", "thus ", "hence ", "therefore ", "consequently ", "finally ", "next ", "again ", "here ", "that means ", "this means ", "which means ", "this gives ", "this is ", "we get ", "we have ", "we know ", "we see ", "we find ", "it follows ", "that ", "it is ", "in other words ", "that is ", "i.e. ", "by definition ", "as a result ", "of course ", "clearly ", "obviously ", "because of this ", "for this reason ", "first ", "always ", "we obtain ", "one gets ", "you get ", "we can write ", "write "];
/// Words that lead to a claim and say nothing by themselves
fn plainly(t: &str) -> &str {
    let mut t = t.trim();
    loop {
        t = t.trim_start_matches([',', ':']).trim_start();
        // `it is even` keeps its verb
        match strip(t, &JOINTS) { Some(r) if !r.is_empty() && !(t.get(..6).is_some_and(|b| b.eq_ignore_ascii_case("it is ") || b.eq_ignore_ascii_case("that i") || b.eq_ignore_ascii_case("this i")) && sentence::adjective(r)) => t = r, _ => return t }
    }
}
/// `Dividing by 2 we get`: how somebody came to a line. The line is judged without it
fn remark(t: &str) -> Option<(&str, &str)> {
    let first = t.split([' ', ',']).next()?.to_ascii_lowercase();
    let verbs = ["divid", "multipl", "add", "subtract", "squar", "expand", "factor", "simplif", "rearrang", "putting", "put", "insert", "substitut", "by", "take", "taking", "using", "use", "with", "from", "collect"];
    if !verbs.iter().any(|v| if v.len() < 5 { first == *v || first.strip_suffix("ing") == Some(v) } else { first.starts_with(v) }) { return None }
    [" we get ", " we have ", " we obtain ", " gives ", " yields ", ", ", ": "].iter().find_map(|w| t.split_once(w)).filter(|(_, r)| r.contains(['=', '<', '>', '≤', '≥']) || r.contains(" is "))
}
enum Head<'a> {
    Case(&'a str),
    Start(Option<i64>, &'a str),
    Step(Option<String>, &'a str),
    /// By induction on this letter
    Induction(Option<String>),
    Way(bool, &'a str),
    Together(&'a str),
    Suppose(&'a str),
    Opposite,
    Contradiction,
    Say,
    None,
}
/// `n = 1` in front, and what stands behind it
fn begins(t: &str) -> (Option<i64>, &str) {
    let t = strip(t, &["for ", "with ", "at "]).unwrap_or(t);
    let r = t.trim_start_matches(|c: char| c.is_ascii_alphabetic() && c.is_lowercase());
    if t.len() - r.len() != 1 { return (None, t) }
    let Some(r) = r.trim_start().strip_prefix('=') else { return (None, t) };
    let r = r.trim_start();
    let end = r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len());
    match r[..end].parse() { Ok(n) if r[end..].trim_start().is_empty() || r[end..].trim_start().starts_with([':', ',', '.']) => (Some(n), r[end..].trim_start().trim_start_matches([':', ',', '.']).trim()), _ => (None, t) }
}
fn head(t: &str) -> Head<'_> {
    let low = t.to_ascii_lowercase();
    let bare = low.trim_end_matches(['.', '!', ':', ' ']);
    if ["qed", "q.e.d", "done", "proof", "which was to be shown", "which was to be proved", "this was to be shown", "end", "end of the proof", "∎", "□"].contains(&bare) { return Head::Say }
    if bare.trim_start_matches(|c: char| c == ',' || c == ' ').ends_with("contradiction") && bare.split(' ').count() < 7 && !bare.contains("suppose") && !bare.contains("assume") || ["this is impossible", "that is impossible", "this cannot be", "that cannot be", "this can't be", "impossible"].iter().any(|w| bare.ends_with(w)) { return Head::Contradiction }
    if let Some(r) = strip(t, &["case "]) {
        let r = r.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start().trim_start_matches([':', '.', ')', '-']).trim();
        return Head::Case(r);
    }
    if let Some(r) = strip(t, &["first case:", "second case:", "third case:", "last case:", "first case,", "second case,"]) { return Head::Case(r) }
    if let Some(r) = strip(t, &["in both cases", "in all cases", "in each case", "in every case", "so in both cases", "so in all cases", "so in each case", "so in every case", "either way", "in either case"]) { return Head::Together(r) }
    if let Some(r) = strip(t, &["from left to right", "left to right", "=>:", "⇒:", "first direction"]) { return Head::Way(true, r.trim_start_matches([':', '.', ',']).trim()) }
    if let Some(r) = strip(t, &["from right to left", "right to left", "<=:", "⇐:", "second direction"]) { return Head::Way(false, r.trim_start_matches([':', '.', ',']).trim()) }
    if let Some(k) = low.find("by induction").or(low.find("proof by induction")).or(if low.starts_with("induction on") || bare == "induction" { Some(0) } else { None }) {
        if k < 12 { let l = low.split(" on ").nth(1).or(low.split(" over ").nth(1)).map(|r| r.trim_start_matches("the letter ").chars().take_while(|c| c.is_alphabetic()).collect::<String>()).filter(|l| l.len() == 1); return Head::Induction(l) }
    }
    if let Some(r) = strip(t, &["start of the induction", "induction start", "base case", "base step", "basis", "beginning", "base", "start"]) { let (n, r) = begins(r.trim_start_matches([':', '.', ',', ' '])); return Head::Start(n, r) }
    if let Some(r) = strip(t, &["induction step", "inductive step", "step"]) {
        let r = r.trim_start_matches([':', '.', ',', ' ']);
        // `from k to k + 1`, `suppose it holds for k`
        let low = r.to_ascii_lowercase();
        let letter = |t: &str| { let l: String = t.trim().chars().take_while(|c| c.is_alphabetic()).collect(); (l.len() == 1).then_some(l) };
        if let Some((l, rest)) = low.strip_prefix("from ").and_then(|t| { let end = t.find(':').unwrap_or(t.len()); Some((letter(t)?, t[..end].trim_end_matches(['.', ' ']), r.get(r.len() - t.len() + end + 1..).unwrap_or(""))) }).map(|(l, t, rest)| (if t.replace(' ', "") == format!("{l}to{l}+1") { l } else { t.to_string() }, rest)) { return Head::Step(Some(l), rest.trim()) }
        if let Some(l) = supposes(&low) { return Head::Step(l, "") }
        return Head::Step(None, r);
    }
    if ["suppose not", "assume not", "suppose the opposite", "assume the opposite", "suppose it is false", "suppose it is not so", "assume the contrary", "suppose the contrary", "suppose the statement is false", "assume the statement is false", "suppose the opposite is true"].contains(&bare) { return Head::Opposite }
    if let Some(r) = strip(t, &["suppose ", "assume ", "let ", "say ", "we suppose ", "we assume ", "now suppose ", "now assume ", "now let ", "given ", "take ", "choose "]) {
        let r = strip(r, &["for contradiction that ", "for contradiction, that ", "for a contradiction that ", "for the sake of contradiction that ", "for contradiction ", "on the contrary that ", "to the contrary that ", "first that ", "first "]).unwrap_or(r);
        return Head::Suppose(strip(r, &["that "]).unwrap_or(r));
    }
    Head::None
}
/// `suppose it holds for k`, `assume the statement is true for n = k`: the letter
fn supposes(low: &str) -> Option<Option<String>> {
    let r = strip(low, &["suppose ", "assume ", "let "])?;
    let r = strip(r, &["that "]).unwrap_or(r);
    let r = strip(r, &["it ", "this ", "the statement ", "the formula ", "the claim ", "the rule ", "the equation "])?;
    let r = strip(r, &["holds", "is true", "be true", "is right", "hold"])?;
    // What stands behind it has to name one number. `for n + 1` is no letter, and the caller says so
    let l = strip(r, &["for "]).unwrap_or(r).trim_end_matches(['.', ':']);
    let l = ["some ", "a ", "an ", "natural ", "whole ", "number ", "n = "].iter().fold(l, |l, w| l.strip_prefix(w).unwrap_or(l)).trim();
    Some((!l.is_empty()).then(|| l.to_string()))
}
/// `n = 2k + 1 with a whole number k`: the claim, the letter and what kind of number it is
fn kinds(t: &str) -> (String, Vec<(String, Sort)>) {
    let t = sentence::calm(t);
    for w in [", where ", " where ", ", with ", " with ", " for some ", " for a ", " for an ", ", for some "] {
        let Some((a, b)) = t.split_once(w) else { continue };
        let b = b.to_string();
        // `a whole number k`, `k whole`, `k is a whole number`, `whole numbers k and m`
        let words: Vec<&str> = b.split([' ', ',']).filter(|w| !w.is_empty() && !["a", "an", "some", "is", "are", "and", "the"].contains(w)).collect();
        let (names, rest): (Vec<&str>, Vec<&str>) = words.into_iter().partition(|w| w.len() == 1);
        let sort = match rest.join(" ").as_str() { "whole number" | "whole numbers" | "whole" | "integer" | "integers" => Sort::Whole, "natural number" | "natural numbers" | "natural" => Sort::Natural, "real number" | "real numbers" | "real" | "number" => Sort::Real, _ => continue };
        if !names.is_empty() { return (a.into(), names.into_iter().map(|n| (n.into(), sort)).collect()) }
    }
    (t.into(), vec![])
}

fn numbers(v: &Values) -> String { v.iter().map(|(x, r)| format!("{x} = {r}")).collect::<Vec<_>>().join(", ") }
fn list(v: &[String]) -> String { match v { [] => String::new(), [a] => a.clone(), [a @ .., z] => format!("{} and {z}", a.join(", ")) } }

impl Page {
    fn frame(&mut self) -> &mut Frame { self.frames.last_mut().expect("the whole proof") }
    fn say(&mut self, number: usize, source: &str, mark: Mark, read: String, why: String, how: Vec<String>) {
        let depth = self.frames.len() - 1;
        // Several claims on one line: the worst of them is the mark
        if let Some(l) = self.lines.last_mut().filter(|l| l.number == number) {
            let bad = |m: Mark| match m { Mark::Unread => 6, Mark::Wrong => 5, Mark::Open => 4, Mark::Part => 3, Mark::Follows => 2, Mark::Given => 1, _ => 0 };
            // What was right before the wrong one need not be told
            if bad(mark) > 3 { if bad(mark) > bad(l.mark) { (l.why, l.read, l.how, l.mark) = (why, read, how, mark); } return }
            if bad(l.mark) > 3 { return }
            if bad(mark) > bad(l.mark) { l.mark = mark; }
            if !read.is_empty() && l.read != read { if !l.read.is_empty() { l.read += "; "; } l.read += &read; }
            if !why.is_empty() && !l.why.contains(&why) { if !l.why.is_empty() { l.why += ". "; } l.why += &why; }
            l.how.extend(how);
            l.depth = l.depth.min(depth);
            return;
        }
        self.lines.push(Line { number, source: source.trim().into(), mark, read, why, how, depth });
    }
    fn push(&mut self, claim: Claim, from: From, by: &[usize]) {
        let mut rests: Vec<usize> = by.iter().flat_map(|k| self.known[*k].rests.clone()).collect();
        rests.sort();
        rests.dedup();
        if matches!(from, From::Condition | From::Added | From::Supposed(_) | From::Step) { rests = vec![self.known.len()]; }
        self.known.push(Known { claim, from, rests });
    }
    /// From what something follows, in words
    fn sources(&self, u: &[usize]) -> String {
        let (mut lines, mut more): (Vec<usize>, Vec<String>) = (vec![], vec![]);
        for k in u { match self.known[*k].from {
            From::Line(n) | From::Supposed(n) => if !lines.contains(&n) { lines.push(n) },
            From::Condition => { let t = format!("the condition {}", self.known[*k].claim.say()); if !more.contains(&t) { more.push(t) } }
            From::Added => more.push(format!("{}, without which it has no value", self.known[*k].claim.say())),
            From::Step => more.push("what is supposed in this step".into()),
        } }
        lines.sort();
        // `p^2 is even, so p is even`
        if lines.contains(&self.now) { lines.retain(|n| *n != self.now); more.insert(0, "the words before it".into()); }
        let l: Vec<String> = lines.iter().map(|n| n.to_string()).collect();
        if !l.is_empty() { more.insert(0, format!("line{} {}", if l.len() > 1 { "s" } else { "" }, list(&l))); }
        list(&more)
    }
    fn reaches(&mut self, claim: &Claim) {
        let f = self.frames.last().expect("a part");
        if f.reached { return }
        if same(&f.goal, claim, 1) { if f.goal != *claim { self.settle_goal(); } self.close_goal(); return }
        // `A and B`, one after the other
        if let Claim::And(v) = &f.goal {
            let from = f.known;
            if v.iter().all(|c| self.known[from..].iter().any(|k| same(c, &k.claim, 1))) { self.settle_goal(); return }
        }
        let mine: Vec<usize> = (f.known..self.known.len()).filter(|k| matches!(self.known[*k].from, From::Line(_))).collect();
        // Numbers only: 1 = 1 (1 + 1)/2 beside 1 = 1
        if matches!(f.part, Part::Start(_)) && same_letters(&[&f.goal]).is_empty() { self.settle_goal(); return }
        // The left side is this and the right side is that
        if let Claim::Rel(_, a, b) = &f.goal {
            let sides = [form(a), form(b)];
            let has = |s: &str| mine.iter().rev().find(|k| matches!(&self.known[**k].claim, Claim::Rel(_, a, b) if form(a) == s || form(b) == s)).copied();
            if let (Some(x), Some(y)) = (has(&sides[0]), has(&sides[1])) {
                let goal = f.goal.clone();
                if x != y { if let Verdict::Follows(_, s, _) = judged(&[self.known[x].clone(), self.known[y].clone()].map(|k| Known { rests: vec![], ..k }), &self.letters, &goal) { self.frame().acts.push(Act::Have(s)); self.push(goal, From::Line(self.now), &[x, y]); self.frame().reached = true; } }
            }
        }
    }
    fn close_goal(&mut self) { self.frame().reached = true; }
    /// The goal follows at once from what is known
    fn settle_goal(&mut self) {
        let goal = self.frame().goal.clone();
        if let Verdict::Follows(u, s, _) = judged(&self.known, &self.letters, &goal) { self.frame().acts.push(Act::Have(s)); self.push(goal, From::Line(self.now), &u); self.close_goal(); }
    }

    // ---------- one claim ----------
    /// Why numbers speak against a claim
    fn against(&self, c: &Claim, v: &Values) -> String {
        let part = crate::broken(c, v).unwrap_or(c);
        let who = if v.is_empty() { String::new() } else { format!("For {} ", numbers(v)) };
        let more = match part {
            Claim::Rel(_, a, b) => match (value(a, v), value(b, v)) { (Some(x), Some(y)) if x == y => format!("both sides are {x}"), (Some(x), Some(y)) => format!("the left side is {x} and the right side is {y}"), _ => "it is wrong".into() },
            Claim::Rest { of, .. } => value(of, v).map_or("it is wrong".into(), |r| format!("{} is {r}", say(of))),
            _ => "it is wrong".into(),
        };
        let t = who + &more;
        let above = if self.known.is_empty() || v.is_empty() { "" } else { ". These numbers fit everything above that was right" };
        let mut c = t.chars();
        c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect::<String>()) + above
    }
    /// `p^2 = 2 q^2, so p is even` leaves out that p^2 is even
    fn square(&self, c: &Claim) -> Option<Claim> {
        let Claim::Rest { of, by, rest: 0, never: false } = c else { return None };
        let square = Expr::call("Power", vec![of.clone(), 2.into()]);
        let named = self.known.iter().any(|k| matches!(&k.claim, Claim::Rel(Rel::Eq, a, b) if *a == square || *b == square));
        let mid = Claim::Rest { of: square, by: *by, rest: 0, never: false };
        (named && matches!(judged(&self.known, &self.letters, &mid), Verdict::Follows(..))).then_some(mid)
    }
    /// Judges a claim without new letters, and keeps it if it follows
    fn claim(&mut self, n: usize, source: &str, c: &Claim, note: &str) -> bool {
        let read = if *c == nothing() { "contradiction".into() } else { c.say() };
        if let Some(k) = self.known.iter().rposition(|k| same(&k.claim, c, 0)).filter(|k| matches!(self.known[*k].from, From::Condition | From::Step | From::Supposed(_) | From::Added)) {
            let why = match self.known[k].from { From::Condition | From::Added => "This is given in the statement".into(), From::Step => "This is supposed in this step".into(), From::Supposed(m) => format!("This is supposed in line {m}"), _ => String::new() };
            self.say(n, source, Mark::Given, read, why, vec![]);
            // Another form of the same goes into the file as a step of its own
            if self.known[k].claim != *c { if let Verdict::Follows(u, s, _) = judged(&self.known, &self.letters, c) { self.frame().acts.push(Act::Have(s)); self.push(c.clone(), From::Line(n), &u); } }
            self.reaches(c);
            return true;
        }
        match judged(&self.known, &self.letters, c) {
            Verdict::Follows(u, s, how) => {
                let from = self.sources(&u);
                let why = if from.is_empty() { if same_letters(&[c]).is_empty() { "Calculated".into() } else { "Multiplied out, both sides are the same".to_string() } } else { format!("Follows from {from}") };
                let why = if from.is_empty() && !matches!(c, Claim::Rel(Rel::Eq, ..)) { if same_letters(&[c]).is_empty() { "Calculated".into() } else { "Holds for all such numbers".into() } } else { why };
                self.say(n, source, Mark::Follows, read, why + note, how);
                self.frame().acts.push(Act::Have(s));
                self.push(c.clone(), From::Line(n), &u);
                self.reaches(c);
                true
            }
            Verdict::Wrong(v) => {
                // Only the numbers that matter are named
                let why = self.against(c, &v);
                self.say(n, source, Mark::Wrong, read, why, vec![]);
                false
            }
            Verdict::Where(w) => { self.say(n, source, Mark::Open, read, format!("Right only if {}, and nothing above says that", conditions(&w)), vec![]); false }
            Verdict::Clash => { self.say(n, source, Mark::Open, read, "The lines above already contradict each other, and from a contradiction everything would follow. Write \"contradiction\"".into(), vec![]); false }
            Verdict::Open => {
                if let Some(mid) = self.square(c) {
                    // The step in between goes into the file as well
                    let (k, acts) = (self.known.len(), self.frame().acts.len());
                    let Verdict::Follows(u, s, _) = judged(&self.known, &self.letters, &mid) else { unreachable!("it was judged a moment ago") };
                    let from = self.sources(&u);
                    self.frame().acts.push(Act::Have(s));
                    self.push(mid.clone(), From::Line(n), &u);
                    if let Verdict::Follows(v, s, how) = judged(&self.known, &self.letters, c) {
                        self.say(n, source, Mark::Follows, read, format!("Follows from {from}, because {}{note}", mid.say()), how);
                        self.frame().acts.push(Act::Have(s));
                        self.push(c.clone(), From::Line(n), &v);
                        self.reaches(c);
                        return true;
                    }
                    self.known.truncate(k);
                    self.frame().acts.truncate(acts);
                }
                let shut: Vec<String> = self.lines.iter().filter(|l| matches!(l.mark, Mark::Open | Mark::Wrong | Mark::Unread) && l.number != n).map(|l| l.number.to_string()).collect();
                let more = if shut.is_empty() { String::new() } else { format!(". Line{} {} did not hold and {} not used here", if shut.len() > 1 { "s" } else { "" }, list(&shut), if shut.len() > 1 { "are" } else { "is" }) };
                let what = if *c == nothing() { "No two of the lines above contradict each other, as far as I can see" } else { "I found neither a proof from the lines above nor numbers against it. A smaller step may help" };
                self.say(n, source, Mark::Open, read, what.to_string() + &more, vec![]);
                false
            }
        }
    }
    /// An equation with a new letter: n = 2k + 1. The letter gets the value that solves it
    fn name(&mut self, n: usize, source: &str, c: &Claim, x: &str, sort: Option<Sort>, suppose: bool) -> bool {
        let read = c.say();
        let stop = |me: &mut Self, t: String| { me.say(n, source, Mark::Unread, read.clone(), t, vec![]); false };
        let new = format!("{x} is new here. Say what it is with an equation, such as \"let {x} = ...\"");
        let Claim::Rel(Rel::Eq, a, b) = c else { return stop(self, new) };
        let mut g = Gens::default();
        g.index(&Expr::sym(x));
        let Some(p) = difference(a, b, &mut g) else { return stop(self, new) };
        if p.degree(0) != 1 { return stop(self, new) }
        let all = g.all().to_vec();
        // p = by x + rest
        let rest = p.subst(0, &Poly::zero());
        let by = p.sub(&rest);
        let by = by.subst(0, &Poly::one());
        let whole = |me: &Self| all.iter().skip(1).all(|e| e.any(&mut |t| t.as_sym().is_some_and(|s| me.letters.iter().any(|l| *l.name == *s.name()))) && symbols(e).iter().all(|s| me.letters.iter().any(|l| l.name == *s && l.sort != Sort::Real)));
        let (value, says) = if let Some(k) = by.as_constant() {
            let v = rest.scale(&-&k.recip());
            let value = plus_last(from_poly(&v, &g));
            let counts = match sort { Some(s) => s, None if whole(self) => Sort::Whole, None => Sort::Real };
            if counts == Sort::Real { (value, None) } else {
                let den = v.terms().fold(quod_num::Int::from(1), |m, t| m.lcm(t.1.den())).to_i64().unwrap_or(1);
                let c0 = v.terms().find(|t| t.0.iter().all(|e| *e == 0)).map_or(Rat::zero(), |t| t.1.clone());
                let up = v.sub(&Poly::constant(c0.clone())).scale(&den.into());
                let r = (&c0 * &Rat::from(den)).to_i64().unwrap_or(0);
                let is = if den == 1 { None } else { Some(Claim::Rest { of: plus_last(from_poly(&up, &g)), by: den, rest: (-r).rem_euclid(den), never: false }) };
                let is = match (is, sort) { (is, Some(Sort::Natural)) => { let low = Claim::Rel(Rel::Ge, value.clone(), 0.into()); Some(match is { Some(c) => Claim::And(vec![c, low]), None => low }) } (None, _) => Some(Claim::Whole(value.clone())), (is, _) => is };
                (value, is)
            }
        } else {
            if !whole(self) { return stop(self, new) }
            let (d, m) = (from_poly(&by.neg(), &g), from_poly(&rest, &g));
            // c = b k as it was typed, and not -c = -b k
            let (d, m) = if d.args_of("Times").is_some_and(|a| a[0].as_rat().is_some_and(|r| r.is_neg())) || d.as_rat().is_some_and(|r| r.is_neg()) { (from_poly(&by, &g), from_poly(&rest.neg(), &g)) } else { (d, m) };
            (Expr::call("Times", vec![m.clone(), Expr::call("Power", vec![d.clone(), (-1).into()])]), Some(Claim::Divides(d, m)))
        };
        let sort = sort.unwrap_or(if says.is_some() { Sort::Whole } else { Sort::Real });
        let mut u = vec![];
        let mut stmt = None;
        if let Some(is) = &says {
            match judged(&self.known, &self.letters, is) {
                Verdict::Follows(v, s, _) => { u = v; stmt = Some(s); }
                // `Suppose n = 2k + 1` begins a case if nobody knows that yet
                _ if suppose => { self.open(n, source, Part::Case, is.clone()); return self.name(n, source, c, x, Some(sort), false) }
                Verdict::Wrong(v) => {
                    let e = match is { Claim::Divides(d, m) => format!("{} does not divide {}", say(d), say(m)), _ => format!("{x} would be {}", crate::statement::value(&value, &v).map_or("no number".into(), |r| r.to_string())) };
                    self.say(n, source, Mark::Wrong, read, format!("For {} there is no such whole number {x}: {e}. These numbers fit everything above that was right", numbers(&v)), vec![]);
                    return false;
                }
                _ => { self.say(n, source, Mark::Open, read, format!("I can't tell that there is such a whole number {x}"), vec![]); return false }
            }
        }
        let letter: Arc<str> = x.into();
        self.letters.push(Letter { name: letter.clone(), sort });
        if !self.all.contains(&letter) { self.all.push(letter.clone()); }
        // The case that this line begins needs no mention
        let u: Vec<usize> = u.into_iter().filter(|k| self.known[*k].from != From::Supposed(n)).collect();
        let from = self.sources(&u);
        let what = format!("{x} is a new letter for a {} number", match sort { Sort::Real => "real", Sort::Whole => "whole", Sort::Natural => "natural" });
        self.say(n, source, Mark::Follows, read, if from.is_empty() { what } else { format!("Follows from {from}. {what}") }, vec![]);
        self.frame().acts.push(Act::Name { letter, says: c.clone(), value, whole: stmt });
        self.push(c.clone(), From::Line(n), &u);
        self.reaches(c);
        true
    }

    // ---------- parts ----------
    fn open(&mut self, line: usize, source: &str, part: Part, supposed: Claim) {
        let goal = self.frame().goal.clone();
        let t = match &part { Part::Against => "Supposed. What contradicts it is looked for now", Part::Way => "Supposed in this direction", _ => "Supposed in this case" };
        self.frames.push(Frame { part, line, supposed: Some(supposed.clone()), goal, known: self.known.len(), letters: self.letters.len(), acts: vec![], reached: false, done: vec![], ind: None });
        self.push(supposed.clone(), From::Supposed(line), &[]);
        self.say(line, source, Mark::Part, supposed.say(), t.into(), vec![]);
    }
    /// Closes the innermost part, and the part around it if that was the last thing it needed
    fn close(&mut self) {
        if self.frames.len() < 2 { return }
        self.gather();
        let f = self.frames.pop().expect("a part");
        let done = Done { part: f.part, line: f.line, supposed: f.supposed, acts: f.acts, known: self.known.split_off(f.known), letters: self.letters.split_off(f.letters), reached: f.reached, start: f.known };
        self.frame().done.push(done);
        if self.frame().done.last().is_some_and(|d| d.part == Part::Against) { self.gather(); }
        self.row = None;
    }
    /// What the closed parts give together
    fn gather(&mut self) {
        let f = self.frames.last_mut().expect("a part");
        if f.reached || f.done.is_empty() { return }
        let goal = f.goal.clone();
        if let Some(k) = f.done.iter().position(|d| d.part == Part::Against && d.reached) {
            let d = f.done.remove(k);
            f.acts.push(Act::Against { goal: goal.clone(), supposed: d.supposed.expect("what was supposed"), acts: d.acts });
            f.reached = true;
            let all: Vec<usize> = (0..self.known.len()).collect();
            self.push(goal, From::Line(d.line), &all);
            return;
        }
        if f.done.iter().filter(|d| d.part == Part::Way && d.reached).count() > 1 {
            let Claim::Iff(p, _) = &goal else { return };
            let mut ways: Vec<(Claim, Vec<Act>)> = f.done.drain(..).filter(|d| d.part == Part::Way && d.reached).filter_map(|d| Some((d.supposed?, d.acts))).collect();
            ways.sort_by_key(|w| w.0 != **p);
            ways.dedup_by(|a, b| a.0 == b.0);
            if ways.len() == 2 { f.acts.push(Act::Ways { goal: goal.clone(), ways }); f.reached = true; let all: Vec<usize> = (0..self.known.len()).collect(); self.push(goal, From::Line(self.now), &all); }
            return;
        }
        if let Some((x, low)) = f.ind.clone() {
            let start = f.done.iter().position(|d| matches!(d.part, Part::Start(_)) && d.reached);
            let step = f.done.iter().position(|d| matches!(d.part, Part::Step(_)) && d.reached);
            let (Some(a), Some(b)) = (start, step) else { return };
            let (Part::Start(m), Part::Step(k)) = (f.done[a].part.clone(), f.done[b].part.clone()) else { return };
            let (start, step) = (f.done[a].acts.clone(), f.done[b].acts.clone());
            // The numbers below the one with which the lines begin
            let mut first = vec![];
            for j in low..m {
                let c = at(&goal, &x, &j.into());
                let s = Statement { there: false, letters: vec![], given: vec![], added: 0, claim: c };
                if holds(&s).is_none() { return }
                first.push(s);
            }
            f.acts.push(Act::Induct { goal: goal.clone(), letter: x, low, first, start: (m, start), step: (k, step) });
            f.reached = true;
            let all: Vec<usize> = (0..self.known.len()).collect();
            self.push(goal, From::Line(self.now), &all);
            return;
        }
        let cases: Vec<usize> = (0..f.done.len()).filter(|k| f.done[*k].part == Part::Case && f.done[*k].reached).collect();
        if !cases.is_empty() { self.cases(&goal); }
    }
    /// The claims of the cases, one or another of them
    fn cover(&self) -> Option<Claim> {
        let v: Vec<Claim> = self.frames.last()?.done.iter().filter(|d| d.part == Part::Case).filter_map(|d| d.supposed.clone()).collect();
        match v.len() { 0 => None, 1 => v.into_iter().next(), _ => Some(Claim::Or(v)) }
    }
    /// The same claim came out of every case, and there is no other case
    fn cases(&mut self, c: &Claim) -> bool {
        let Some(all) = self.cover() else { return false };
        let Verdict::Follows(u, s, _) = judged(&self.known, &self.letters, &all) else { return false };
        let f = self.frames.last_mut().expect("a part");
        let done: Vec<Done> = { let (a, b) = std::mem::take(&mut f.done).into_iter().partition(|d| d.part == Part::Case); f.done = b; a };
        let goal = f.goal.clone();
        let mut out = vec![];
        for d in &done {
            let mut acts = d.acts.clone();
            if !d.known.iter().any(|k| k.claim == *c) && !(d.reached && goal == *c) {
                let known: Vec<Known> = self.known[..d.start].iter().chain(&d.known).cloned().collect();
                let letters: Vec<Letter> = self.letters.iter().chain(&d.letters).cloned().collect();
                let Verdict::Follows(_, s, _) = judged(&known, &letters, c) else { self.frame().done.extend(done); return false };
                acts.push(Act::Have(s));
            }
            out.push((d.supposed.clone().expect("what was supposed"), acts));
        }
        self.frame().acts.push(Act::Cases { goal: c.clone(), cover: s, cases: out });
        self.push(c.clone(), From::Line(done.last().map_or(0, |d| d.line)), &u);
        self.reaches(c);
        true
    }
    /// Back to the part in which another one of this kind may begin
    fn back_to(&mut self, own: impl Fn(&Part) -> bool) {
        if let Some(k) = self.frames.iter().rposition(|f| own(&f.part)) { while self.frames.len() > k { self.close(); } }
    }

    // ---------- one line ----------
    fn line(&mut self, n: usize, source: &str) {
        let t = source.trim();
        self.now = n;
        // A name of a part may stand before a colon or alone
        match head(t) {
            Head::Say => { self.say(n, source, Mark::Word, String::new(), String::new(), vec![]); return }
            Head::Contradiction => {
                if self.claim(n, source, &nothing(), "") { let f = self.frame(); f.reached |= matches!(f.part, Part::Against); if self.frames.last().is_some_and(|f| f.part == Part::Against) { self.close(); } }
                return;
            }
            Head::Opposite => {
                let not = self.frame().goal.negated();
                if let Claim::NoRoot(k) = self.frame().goal { self.no_root(n, source, k); return }
                self.open(n, source, Part::Against, not);
                return;
            }
            Head::Suppose(r) => { self.suppose(n, source, r); return }
            Head::Case(r) => {
                self.back_to(|p| *p == Part::Case);
                let Some(c) = self.reads(n, source, r) else { return };
                let (c, new, sorts) = c;
                match (&new[..], &c) {
                    ([], _) => self.open(n, source, Part::Case, c),
                    ([x], c) => { let x = x.name.clone(); let s = sorts.iter().find(|s| *s.0 == *x).map(|s| s.1); self.name(n, source, c, &x, s, true); }
                    _ => self.say(n, source, Mark::Unread, c.say(), "A case with two new letters is not read yet".into(), vec![]),
                }
                return;
            }
            Head::Together(r) => {
                self.back_to(|p| *p == Part::Case);
                let r = plainly(r);
                let c = if r.is_empty() { Some(self.frame().goal.clone()) } else { self.reads(n, source, r).map(|c| c.0) };
                let Some(c) = c else { return };
                if let Some(k) = self.known.iter().position(|k| alike(&k.claim, &c)) { let c = self.known[k].claim.clone(); self.say(n, source, Mark::Follows, c.say(), "It came out of every case".into(), vec![]); self.reaches(&c); return }
                if self.cases(&c) { self.say(n, source, Mark::Follows, c.say(), "It follows in every case, and there is no other case".into(), vec![]); return }
                let why = self.uncovered().unwrap_or("It does not follow in every case, as far as I can see".into());
                self.say(n, source, Mark::Open, c.say(), why, vec![]);
                return;
            }
            Head::Way(right, r) => {
                self.back_to(|p| *p == Part::Way);
                let Claim::Iff(p, q) = self.frame().goal.clone() else { self.say(n, source, Mark::Unread, String::new(), "Two directions belong to a statement with \"if and only if\"".into(), vec![]); return };
                let (from, to) = if right { (*p, *q) } else { (*q, *p) };
                self.open(n, source, Part::Way, from);
                self.frame().goal = to;
                if !r.is_empty() { self.line(n, r); }
                return;
            }
            Head::Induction(l) => { if self.induction(n, source, l).is_some() { self.say(n, source, Mark::Part, String::new(), "It needs two parts: a start, and a step from one number to the next".into(), vec![]); } return }
            Head::Start(m, r) => {
                self.back_to(|p| matches!(p, Part::Start(_) | Part::Step(_)));
                let Some((x, low)) = self.induction(n, source, None) else { return };
                let m = m.unwrap_or(low);
                if m < low { self.say(n, source, Mark::Unread, String::new(), format!("The statement begins with {x} = {low}"), vec![]); return }
                // Many begin to count at 1. Whoever begins later leaves numbers out
                if m > low.max(1) { self.say(n, source, Mark::Unread, String::new(), format!("The statement begins with {x} = {low}, and a start at {m} leaves out the numbers below it"), vec![]); return }
                let goal = at(&self.frame().goal, &x, &m.into());
                let says = goal.say() + if m > low { ". For 0 it is tried by itself" } else { "" };
                self.frames.push(Frame { part: Part::Start(m), line: n, supposed: None, goal, known: self.known.len(), letters: self.letters.len(), acts: vec![], reached: false, done: vec![], ind: None });
                self.say(n, source, Mark::Part, String::new(), format!("To show here: {says}"), vec![]);
                if !r.is_empty() { self.line(n, r); }
                return;
            }
            Head::Step(k, r) => {
                self.back_to(|p| matches!(p, Part::Start(_) | Part::Step(_)));
                let Some((x, low)) = self.induction(n, source, None) else { return };
                self.step(n, source, &x, k.as_deref().unwrap_or(&x), low);
                if !r.is_empty() { self.line(n, r); }
                return;
            }
            Head::None => {}
        }
        // `for n = 1` in an induction
        if self.frame().ind.is_some() { if let (Some(_), _) = begins(t) { let t = format!("start: {t}"); self.line_as(n, source, &t); return } }
        self.claims(n, source, t);
    }
    fn line_as(&mut self, n: usize, source: &str, t: &str) {
        let k = self.lines.len();
        self.line(n, t);
        if let Some(l) = self.lines.get_mut(k) { l.source = source.trim().into(); }
    }
    /// Claims in a row, after the words that lead to them
    fn claims(&mut self, n: usize, source: &str, t: &str) {
        let t = plainly(sentence::calm(t));
        if let Some((said, r)) = remark(t) { let k = self.lines.len(); self.claims(n, source, r); if let Some(l) = self.lines.get_mut(k) { if matches!(l.mark, Mark::Follows | Mark::Given) { l.why += &format!(". The words \"{}\" were not checked", said.trim()); } } return }
        for w in ["since ", "because ", "as "] {
            if let Some((a, b)) = strip(t, &[w]).and_then(|r| r.split_once(", ")) { self.claims(n, source, a); self.claims(n, source, b); return }
        }
        for w in [" because ", " since "] { if let Some((a, b)) = t.split_once(w) { self.claims(n, source, b); self.claims(n, source, a); return } }
        if let Some((a, b)) = [", which is ", ", and this is ", ", this is ", ", so it is "].iter().find_map(|w| t.split_once(w)) { self.claims(n, source, a); self.claims(n, source, &format!("this is {b}")); return }
        // `k is even, so n is even` are two claims, one after the other
        if strip(t, &["if "]).is_none() { if let Some((a, b)) = [", and so ", ", so ", ", hence ", ", thus ", ", therefore ", ", then ", " so ", " hence ", " thus ", " therefore "].iter().find_map(|w| t.split_once(w)).filter(|(_, b)| strip(b, &["that "]).is_none()) { self.claims(n, source, a); self.claims(n, source, b); return } }
        // The two sides of what is to be shown
        for (w, k) in [("the left side is ", 0), ("left side is ", 0), ("left side: ", 0), ("left side = ", 0), ("left: ", 0), ("lhs = ", 0), ("lhs: ", 0), ("the right side is ", 1), ("right side is ", 1), ("right side: ", 1), ("right side = ", 1), ("right: ", 1), ("rhs = ", 1), ("rhs: ", 1)] {
            let Some(r) = strip(t, &[w]) else { continue };
            let Claim::Rel(_, a, b) = &self.frame().goal else { break };
            let side = if k == 0 { a.clone() } else { b.clone() };
            if let Some((r, more)) = r.split_once(" and ").filter(|m| m.1.contains("side") || m.1.contains("hs ")) { self.claims(n, source, &format!("{w}{r}")); self.claims(n, source, more); return }
            self.row = Some((side.clone(), side, Rel::Eq, true));
            self.claims(n, source, &format!("= {}", r.trim_start_matches('=')));
            return;
        }
        // `= 2(2k^2 + 2k) + 1` goes on with the row above
        if let Some(sign) = ["<=", ">=", "=", "<", ">", "≤", "≥"].iter().find(|s| t.starts_with(**s)) {
            let Some((first, last, rel, good)) = self.row.clone() else { self.say(n, source, Mark::Unread, String::new(), "Before this sign something has to stand: here, or at the end of the line above".into(), vec![]); return };
            let Some((c, new, _)) = self.reads(n, source, &format!("0 {sign} {}", t[sign.len()..].trim())) else { return };
            if !new.is_empty() { self.say(n, source, Mark::Unread, c.say(), format!("{} is new here", new[0].name), vec![]); return }
            let steps: Vec<(Rel, Expr)> = match c { Claim::Rel(r, _, b) => vec![(r, b)], Claim::And(v) => v.into_iter().filter_map(|c| if let Claim::Rel(r, _, b) = c { Some((r, b)) } else { None }).collect(), _ => return };
            self.run(n, source, first, last, rel, good, steps);
            return;
        }
        // `it is odd` speaks of the end of the row
        if let Some(r) = strip(t, &["it is ", "this is ", "that is ", "this number is "]) {
            let Some((_, last, ..)) = self.row.clone() else { self.say(n, source, Mark::Unread, String::new(), "What is meant by \"it\"? Name the number".into(), vec![]); return };
            let Some((c, _, _)) = self.reads(n, source, &format!("0 is {r}")) else { return };
            let c = map(&c, &|e| if e.is_int(0) { last.clone() } else { e.clone() });
            self.claim(n, source, &c, "");
            return;
        }
        let Some((c, new, sorts)) = self.reads(n, source, t) else { return };
        let typed_row = matches!(&c, Claim::And(v) if v.windows(2).all(|w| matches!(w, [Claim::Rel(_, _, b), Claim::Rel(_, a, _)] if a == b)) && t.matches(['=', '<', '>', '≤', '≥']).count() >= v.len());
        let parts = match c { Claim::And(v) if typed_row || !new.is_empty() || v.iter().all(|c| matches!(c, Claim::Rel(..))) => v, c => vec![c] };
        if typed_row && new.is_empty() {
            let Claim::Rel(r, a, b) = &parts[0] else { return };
            let first = Claim::Rel(*r, a.clone(), b.clone());
            let good = self.claim(n, source, &first, "");
            let steps = parts[1..].iter().filter_map(|c| if let Claim::Rel(r, _, b) = c { Some((*r, b.clone())) } else { None }).collect();
            self.run(n, source, a.clone(), b.clone(), *r, good, steps);
            return;
        }
        for c in parts {
            let own: Vec<&Letter> = new.iter().filter(|l| same_letters(&[&c]).contains(&l.name) && !self.letters.iter().any(|k| k.name == l.name)).collect();
            let good = match own[..] {
                [] => self.claim(n, source, &c, ""),
                [x] => { let (x, s) = (x.name.clone(), sorts.iter().find(|s| *s.0 == *x.name).map(|s| s.1)); self.name(n, source, &c, &x, s, false) }
                _ => { let v: Vec<String> = own.iter().map(|l| l.name.to_string()).collect(); self.say(n, source, Mark::Unread, c.say(), format!("{} are new here. Say first what one of them is", list(&v)), vec![]); false }
            };
            self.row = if let Claim::Rel(r, a, b) = c { Some((a, b, r, good)) } else { None };
        }
    }
    /// The next steps of a row of equations, and what the whole row says
    #[allow(clippy::too_many_arguments)]
    fn run(&mut self, n: usize, source: &str, first: Expr, mut last: Expr, mut rel: Rel, mut good: bool, steps: Vec<(Rel, Expr)>) {
        for (r, b) in steps {
            let step = self.claim(n, source, &Claim::Rel(r, last.clone(), b.clone()), "");
            let both = match (rel, r) { (Rel::Eq, r) | (r, Rel::Eq) => Some(r), (Rel::Lt | Rel::Le, Rel::Lt | Rel::Le) => Some(if rel == Rel::Lt || r == Rel::Lt { Rel::Lt } else { Rel::Le }), (Rel::Gt | Rel::Ge, Rel::Gt | Rel::Ge) => Some(if rel == Rel::Gt || r == Rel::Gt { Rel::Gt } else { Rel::Ge }), _ => None };
            good &= step && both.is_some();
            rel = both.unwrap_or(r);
            let whole = Claim::Rel(rel, first.clone(), b.clone());
            if good && first != last {
                if let Verdict::Follows(u, s, _) = judged(&self.known, &self.letters, &whole) { self.frame().acts.push(Act::Have(s)); self.push(whole.clone(), From::Line(n), &u); self.reaches(&whole); }
            }
            last = b;
        }
        self.row = Some((first, last, rel, good));
    }
    /// The claim of a text with its new letters and the kinds that were named, or a line that says what was not read
    #[allow(clippy::type_complexity)]
    fn reads(&mut self, n: usize, source: &str, t: &str) -> Option<(Claim, Vec<Letter>, Vec<(String, Sort)>)> {
        let (t, sorts) = kinds(t);
        if t.contains(['±', '∓']) || t.replace(' ', "").contains("+-") { self.say(n, source, Mark::Unread, String::new(), "One sign for two cases is not read. Write both, such as \"x = 2 or x = -2\"".into(), vec![]); return None }
        match sentence::line(&t, &self.letters) {
            Ok((c, new)) => {
                let mut c = aligned(&c, &self.root);
                if let Claim::And(v) = &c { if let [one] = &v[..] { c = one.clone(); } }
                Some((c, new, sorts))
            }
            Err(e) => { self.say(n, source, Mark::Unread, String::new(), e, vec![]); None }
        }
    }
    fn suppose(&mut self, n: usize, source: &str, r: &str) {
        let r = sentence::calm(r).replace(" be ", if r.contains(" and ") { " are " } else { " is " });
        // In an induction: `suppose it holds for k`
        if self.frame().ind.is_some() || matches!(self.frames.last(), Some(Frame { part: Part::Start(_), .. })) {
            if let Some(k) = supposes(&format!("suppose {}", r.to_ascii_lowercase())) {
                self.back_to(|p| matches!(p, Part::Start(_) | Part::Step(_)));
                let Some((x, low)) = self.induction(n, source, None) else { return };
                self.step(n, source, &x, k.as_deref().unwrap_or(&x), low);
                return;
            }
        }
        if let Part::Step(_) = self.frame().part { if supposes(&format!("suppose {}", r.to_ascii_lowercase())).is_some() { let c = self.known[self.frames.last().map_or(0, |f| f.known)].claim.clone(); self.claim(n, source, &c, ""); return } }
        if let Claim::NoRoot(k) = self.frame().goal { self.no_root(n, source, k); return }
        // `let n be a whole number`: a kind, and not a claim
        if let Some((who, what)) = r.split_once(" is ").or_else(|| r.split_once(" are ")) {
            if let Some(sort) = sentence::kind(what) {
                let names: Vec<&str> = who.split([',', ' ']).filter(|w| !w.is_empty() && *w != "and").collect();
                let fits = |x: &&str| self.letters.iter().any(|l| *l.name == **x && (l.sort == sort || sort == Sort::Real || sort == Sort::Whole && l.sort == Sort::Natural));
                let good = names.iter().all(fits);
                let why = if good { "This is given in the statement".into() } else { format!("The statement does not say that {} {} {what}", who, if names.len() > 1 { "are" } else { "is" }) };
                self.say(n, source, if good { Mark::Given } else { Mark::Open }, String::new(), why, vec![]);
                return;
            }
        }
        let Some((c, new, sorts)) = self.reads(n, source, &r) else { return };
        if let Some(x) = new.first() {
            // Each new letter by an equation of its own
            let parts = match c { Claim::And(v) => v, c => vec![c] };
            if new.len() > parts.len() { self.say(n, source, Mark::Unread, String::new(), format!("{} is new here. Say what it is with an equation, such as \"let {} = ...\"", x.name, x.name), vec![]); return }
            for c in parts {
                let own = new.iter().find(|l| same_letters(&[&c]).contains(&l.name) && !self.letters.iter().any(|k| k.name == l.name)).map(|l| l.name.clone());
                match own { Some(x) => { let s = sorts.iter().find(|s| *s.0 == *x).map(|s| s.1); self.name(n, source, &c, &x, s, true); } None => { self.claim(n, source, &c, ""); } }
            }
            return;
        }
        if let Claim::And(v) = &c { if v.iter().all(|c| self.known.iter().any(|k| alike(&k.claim, c))) { for c in v { self.claim(n, source, c, ""); } return } }
        if self.known.iter().any(|k| alike(&k.claim, &c)) { self.claim(n, source, &c, ""); return }
        let goal = self.frame().goal.clone();
        if let Claim::Iff(p, q) = &goal {
            for (from, to) in [(p, q), (q, p)] { if alike(from, &c) { self.back_to(|p| *p == Part::Way); self.open(n, source, Part::Way, (**from).clone()); self.frame().goal = (**to).clone(); return } }
        }
        // The opposite of what is to be shown begins a proof by contradiction
        if same(&goal, &c, 1) { self.say(n, source, Mark::Open, c.say(), "This is what is to be shown here, so it can't be supposed".into(), vec![]); return }
        let not = goal.negated();
        let gives = |a: &Claim, b: &Claim| { let k = [Known { claim: a.clone(), from: From::Condition, rests: vec![] }]; matches!(judged(&k, &self.letters, b), Verdict::Follows(..)) };
        if alike(&not, &c) || gives(&not, &c) && gives(&c, &not) { self.open(n, source, Part::Against, c); return }
        if let Verdict::Follows(..) = judged(&self.known, &self.letters, &c) { self.claim(n, source, &c, ""); return }
        // Anything else restricts the statement: a case, and the others stay open
        self.back_to(|p| *p == Part::Case);
        self.open(n, source, Part::Case, c);
    }
    /// √2 = p/q in lowest terms
    fn no_root(&mut self, n: usize, source: &str, k: i64) {
        let taken = ["p", "q"].iter().any(|x| self.letters.iter().any(|l| *l.name == **x));
        let t: String = source.to_lowercase().chars().filter(|c| !c.is_whitespace() && !"()*".contains(*c)).collect();
        let t = ["now", "we", "suppose", "assume", "let", "that", "forcontradiction", ",", "that"].iter().fold(t.trim_end_matches('.'), |t, w| t.strip_prefix(w).unwrap_or(t));
        let equation = t.split([',', ';']).next().and_then(|t| ["with", "where", "inlowest", "and", "for", "as"].iter().fold(Some(t), |t, w| t.and_then(|t| t.split(w).next()))).filter(|t| t.contains('='));
        let named = equation.is_some() || ["opposite", "contrary", "isrational", "isafraction", "isfalse", "notirrational", "notso"].iter().any(|w| t.contains(w));
        if taken || !named { let (_, r) = source.split_once(' ').unwrap_or(("", source)); self.claims(n, source, strip(r, &["that "]).unwrap_or(r)); return }
        // Another equation than p^2 = k q^2 is no opposite of the statement
        let forms = [format!("√{k}=p/q"), format!("sqrt{k}=p/q"), format!("p/q=√{k}"), format!("p/q=sqrt{k}"), format!("p^2={k}q^2"), format!("{k}q^2=p^2"), format!("p/q^2={k}"), format!("p^2/q^2={k}")];
        if equation.is_some_and(|e| !forms.iter().any(|f| f == e)) {
            self.say(n, source, Mark::Unread, String::new(), format!("The opposite of the statement is √{k} = p/q, that is p^2 = {k} q^2"), vec![]);
            return;
        }
        let (p, q, two) = (Expr::sym("p"), Expr::sym("q"), Expr::from(2));
        let square = |x: &Expr| Expr::call("Power", vec![x.clone(), two.clone()]);
        let prime = odd_prime(k);
        let eq = Claim::Rel(Rel::Eq, square(&p), Expr::call("Times", vec![k.into(), square(&q)]));
        for x in ["p", "q"] { self.letters.push(Letter { name: x.into(), sort: Sort::Natural }); if !self.all.iter().any(|a| **a == *x) { self.all.push(x.into()); } }
        self.open(n, source, Part::Against, eq);
        self.frame().letters -= 2;
        self.push(Claim::Rel(Rel::Ne, q.clone(), 0.into()), From::Supposed(n), &[]);
        let mut why = format!("Supposed: √{k} = p/q with natural numbers, q not 0, so p^2 = {k} q^2");
        if let Some(r) = prime {
            let rest = |x: &Expr| Claim::Rest { of: x.clone(), by: r, rest: 0, never: false };
            self.push(Claim::Or(vec![rest(&p).negated(), rest(&q).negated()]), From::Supposed(n), &[]);
            why += &format!(". Every fraction can be reduced, so p and q are not both {}", if r == 2 { "even".into() } else { format!("divisible by {r}") });
        }
        if let Some(l) = self.lines.last_mut() { l.why = why; l.read = String::new(); }
    }
    fn induction(&mut self, n: usize, source: &str, letter: Option<String>) -> Option<(Arc<str>, i64)> {
        if let Some(i) = self.frames.last()?.ind.clone() { return Some(i) }
        let goal = same_letters(&[&self.frames.last()?.goal]);
        let natural: Vec<Arc<str>> = self.letters.iter().filter(|l| l.sort == Sort::Natural && goal.contains(&l.name)).map(|l| l.name.clone()).collect();
        let x = match letter { Some(l) => natural.iter().find(|x| ***x == *l).cloned(), None => natural.first().cloned() };
        let Some(x) = x else { self.say(n, source, Mark::Unread, String::new(), "Induction goes over a natural number, and the statement has no such letter".into(), vec![]); return None };
        // `n >= 5` among the conditions: it begins there. Another condition with n would have to go along
        let (mut low, mut other) = (0, false);
        for k in &self.known {
            if !same_letters(&[&k.claim]).contains(&x) { continue }
            match &k.claim { Claim::Rel(r @ (Rel::Ge | Rel::Gt), a, b) if a.as_sym().is_some_and(|s| *s.name() == *x) && b.as_i64().is_some_and(|b| (0..1000).contains(&b)) => low = low.max(b.as_i64()? + i64::from(*r == Rel::Gt)), _ => other = true }
        }
        if other { self.say(n, source, Mark::Unread, String::new(), format!("Induction with another condition about {x} is not read here yet"), vec![]); return None }
        self.frame().ind = Some((x.clone(), low));
        Some((x, low))
    }
    fn step(&mut self, n: usize, source: &str, x: &Arc<str>, k: &str, low: i64) {
        let f = self.frame();
        // From the number on with which the lines begin
        let m = f.done.iter().find_map(|d| if let Part::Start(m) = d.part { Some(m) } else { None }).unwrap_or(low);
        if !(k.len() == 1 && k.chars().all(|c| c.is_ascii_alphabetic())) { self.say(n, source, Mark::Unread, String::new(), format!("A step goes from one number to the next: from {x} to {x} + 1, or from k to k + 1. Another letter than {x} is fine"), vec![]); return }
        let whole = f.goal.clone();
        let next = Expr::call("Plus", vec![Expr::sym(k), 1.into()]);
        let (here, goal) = (at(&whole, x, &Expr::sym(k)), at(&whole, x, &next));
        let new = *k != **x;
        if new && self.letters.iter().any(|l| *l.name == *k) { self.say(n, source, Mark::Unread, String::new(), format!("{k} stands for something else already"), vec![]); return }
        let known = self.known.len();
        let letters = self.letters.len();
        if new { let k: Arc<str> = k.into(); self.letters.push(Letter { name: k.clone(), sort: Sort::Natural }); if !self.all.contains(&k) { self.all.push(k); } }
        let says = format!("Supposed: {}. To show here: {}", here.say(), goal.say());
        self.frames.push(Frame { part: Part::Step(k.into()), line: n, supposed: Some(here.clone()), goal, known, letters, acts: vec![], reached: false, done: vec![], ind: None });
        self.push(here, From::Step, &[]);
        if m > 0 && (new || low < m) { self.push(Claim::Rel(Rel::Ge, Expr::sym(k), m.into()), From::Step, &[]); }
        self.say(n, source, Mark::Part, String::new(), says, vec![]);
    }

    // ---------- the end ----------
    fn uncovered(&self) -> Option<String> {
        let c = self.cover()?;
        match judged(&self.known, &self.letters, &c) {
            Verdict::Follows(..) => None,
            Verdict::Wrong(v) => Some(format!("Another case is missing: {} is in none of them", numbers(&v))),
            _ => Some("I can't tell that these are all the cases".into()),
        }
    }
    /// What is missing in a part that is not finished
    fn missing(&self, f: &Frame) -> Vec<String> {
        let goal = f.goal.say();
        if f.ind.is_some() {
            let has = |start: bool| f.done.iter().find(|d| if start { matches!(d.part, Part::Start(_)) } else { matches!(d.part, Part::Step(_)) });
            let (x, low) = f.ind.clone().unwrap_or(("n".into(), 0));
            return [(true, "the start"), (false, "the step from one number to the next")].into_iter().filter_map(|(w, name)| match has(w) { None => Some(format!("There is no part yet for {name}{}", if w { format!(", for {x} = {low}") } else { String::new() })), Some(d) if !d.reached => Some(format!("Not finished: {name}, in line {}", d.line)), _ => None }).collect();
        }
        if let Claim::Iff(p, q) = &f.goal {
            return [(p, q, "left to right"), (q, p, "right to left")].iter().filter(|(p, ..)| !f.done.iter().any(|d| d.part == Part::Way && d.reached && d.supposed.as_ref() == Some(p))).map(|(p, q, w)| format!("The direction from {w}: if {}, then {}", p.say(), q.say())).collect();
        }
        let cases: Vec<&Done> = f.done.iter().filter(|d| d.part == Part::Case).collect();
        if !cases.is_empty() {
            let mut out: Vec<String> = cases.iter().filter(|d| !d.reached).map(|d| format!("The case in line {} does not say yet: {goal}", d.line)).collect();
            out.extend(self.uncovered());
            if !out.is_empty() { return out }
        }
        if let Some(d) = f.done.iter().find(|d| d.part == Part::Against) { return vec![format!("The supposition in line {} has not led to a contradiction yet", d.line)] }
        vec![format!("No line that holds says yet: {goal}")]
    }
}

/// Does the reading say more than the line itself? Not if the line is the same but for stars, spaces and words such as `so`
fn tells(source: &str, read: &str) -> bool {
    let bare = |t: &str| t.to_lowercase().replace([' ', '*', '.'], "").replace(">=", "≥").replace("<=", "≤");
    let mut s = bare(source);
    // `= b` goes on with a row, whose last formula stands in the reading
    if s.starts_with(['=', '<', '>', '≤', '≥']) && !read.contains(';') { return !bare(read).ends_with(&s) }
    // a = b; b = c stands there as a = b = c
    let mut parts: Vec<String> = vec![];
    for p in read.split("; ").map(bare) {
        let row = p.find(['=', '<', '>', '≤', '≥']).filter(|k| parts.last().is_some_and(|l| l.ends_with(&p[..*k]) && l.len() > *k));
        match (parts.last_mut(), row) { (Some(l), Some(k)) => l.push_str(&p[k..]), _ => parts.push(p) }
    }
    for part in &parts { match s.find(part) { Some(k) => s.replace_range(k..k + part.len(), " "), None => return true } }
    let words = ["because", "since", "therefore", "thus", "hence", "then", "so", "and", "weget", "wehave", "itfollowsthat", "that", "let", "suppose", "assume", "case1:", "case2:", "case3:", "contradiction", ","];
    !words.iter().fold(s, |s, w| s.replace(w, " ")).trim().is_empty()
}
/// What "x^3 is increasing" says of any two numbers. That it is one to one may be shown by its order, and then this is another claim
fn functions_statement(t: &str) -> Option<Statement> {
    let s = crate::functions::judge(t)?.statement?;
    (!t.contains(" one") && !t.contains("injective") || matches!(s.claim, Claim::Rel(Rel::Eq, ..))).then_some(s)
}
/// Reads and judges a sheet: the statement, and the lines below it. None if the first line is no statement
pub fn sheet(text: &str, statement: &str) -> Sheet {
    let mut out = Sheet { reading: String::new(), statement: None, stop: None, lines: vec![], open: vec![], complete: false, file: None, own: false, hints: vec![] };
    let stop = |mut s: Sheet, t: String| { s.stop = Some(t); s };
    let s = match sentence::read(statement) {
        Some(sentence::Reading::Claim(s, _)) if ANGLES.iter().any(|a| s.has(a)) => return stop(out, "Lines of your own with sine and cosine can't be followed yet, but a proof is looked for if you ask for the statement alone".into()),
        Some(sentence::Reading::Claim(s, _)) => s,
        Some(sentence::Reading::Two(a, b)) => return stop(out, format!("The statement can be read in two ways: \"{a}\" or \"{b}\". Write the one that you mean")),
        // f(x) in "f(x) = x^2 is even" is no product
        Some(sentence::Reading::Unread(w, _)) => match functions_statement(statement) { Some(s) => s, None => return stop(out, format!("The word \"{w}\" was not understood in the statement")) },
        Some(sentence::Reading::Primes(_) | sentence::Reading::By(_)) => return stop(out, "This statement speaks of all primes, and a proof of it can't be followed line by line yet".into()),
        Some(sentence::Reading::Fails(t)) => return stop(out, format!("The statement is wrong: {t}")),
        Some(sentence::Reading::Nested(_)) => return stop(out, "One part of this statement says \"for every\" and another \"there is\". Lines of your own for it can't be followed yet, but a proof of it is looked for if you ask for the statement alone".into()),
        Some(sentence::Reading::Open(t)) => return stop(out, t.into()),
        // "x^3 is increasing" is one about any two numbers a < b
        None => match functions_statement(statement) { Some(s) => s, None => return stop(out, "The first line has to be a statement, such as \"if n is odd then n^2 is odd\"".into()) },
    };
    if crate::valueless(&s) { return stop(out, "This is neither true nor false, because one side has no value".into()) }
    out.reading = s.say(false);
    let wrong = (!s.there).then(|| search(&s).found).flatten();
    let s = if s.there { s } else { with_conditions(s) };
    out.reading = s.say(false);
    out.statement = Some(s.clone());
    if let Some(v) = wrong {
        let who = if v.is_empty() { "It is false".into() } else { format!("The statement is false, so there is no proof of it. Try {}", numbers(&v)) };
        return stop(out, who);
    }
    let mut p = Page { known: vec![], letters: s.letters.clone(), frames: vec![], lines: vec![], row: None, all: s.letters.iter().map(|l| l.name.clone()).collect(), root: s.clone(), now: 0 };
    if !s.there { for (k, g) in s.given.iter().enumerate() { for g in if let Claim::And(v) = g { v.clone() } else { vec![g.clone()] } { p.push(g, if k < s.added { From::Added } else { From::Condition }, &[]); } } }
    p.frames.push(Frame { part: Part::Whole, line: 0, supposed: None, goal: s.claim.clone(), known: p.known.len(), letters: p.letters.len(), acts: vec![], reached: false, done: vec![], ind: None });
    let (mut hints, mut n) = (0, 0);
    let mut example = None;
    for l in text.lines() {
        n += 1;
        let t = l.trim();
        let low = t.to_ascii_lowercase();
        if t.is_empty() || ["proof", "proof:"].contains(&low.as_str()) { continue }
        if ["hint", "hint?", "help", "hint."].contains(&low.as_str()) { hints += 1; continue }
        if t.len() > 400 || n > 200 { p.say(n, t, Mark::Unread, String::new(), "This is too long".into(), vec![]); continue }
        // What was asked for before belongs to the lines above
        hints = 0;
        if s.there { example = there(&s, &mut p, n, t, example); continue }
        p.line(n, t);
    }
    if s.there {
        out.complete = p.frames[0].reached && !p.lines.iter().any(|l| matches!(l.mark, Mark::Wrong | Mark::Open | Mark::Unread));
        if !out.complete { out.open.push(if p.frames[0].reached { "An example is there. Change the other lines or take them away".into() } else if hints > 0 { "Try numbers, and write the one that fits, such as \"n = 7\"".into() } else { "No line names numbers yet for which it holds".into() }); }
        if let Some(v) = example.filter(|_| out.complete) { out.file = crate::shown(&s, &v); out.own = true; }
        out.lines = p.lines;
        return out;
    }
    if hints > 0 { out.hints = p.hints(hints); }
    while p.frames.len() > 1 { p.close(); }
    p.gather();
    out.complete = p.frames[0].reached;
    if !out.complete { out.open = p.missing(&p.frames[0]); for d in p.frames[0].done.iter().filter(|d| !d.reached) { if !out.open.iter().any(|o| o.contains(&format!("line {}", d.line))) && d.part == Part::Way { out.open.push(format!("Not finished: line {}", d.line)); } } }
    // A line that nobody should believe is not left standing in a finished proof
    let bad: Vec<String> = p.lines.iter().filter(|l| matches!(l.mark, Mark::Wrong | Mark::Open | Mark::Unread)).map(|l| l.number.to_string()).collect();
    if out.complete && !bad.is_empty() { out.complete = false; out.open.push(format!("The proof reaches its end without line{} {}. Change {} or take {} away", if bad.len() > 1 { "s" } else { "" }, bad.join(", "), if bad.len() > 1 { "them" } else { "it" }, if bad.len() > 1 { "them" } else { "it" })); }
    if out.complete {
        out.file = crate::compose::file(&s, &p.all, &p.frames[0].acts);
        out.own = out.file.is_some();
        if out.file.is_none() { out.file = prove(&s, false, search(&s).fits.as_ref()); }
        // Without a file nobody has checked that the lines fit together
        if out.file.is_none() { out.complete = false; out.open.push("Every line follows, but no proof file could be made of them, so nothing is called proved here".into()); }
    }
    out.lines = p.lines;
    for l in &mut out.lines { if !tells(&l.source, &l.read) { l.read.clear(); } }
    out
}
/// What a sheet may begin with, the parts named and their lines left for the pupil: a name, and the text
pub fn forms(s: &Statement) -> Vec<(&'static str, String)> {
    let mut v = vec![];
    if s.there { return v }
    if let Claim::Iff(p, q) = &s.claim { return vec![("Two directions", format!("From left to right: {}\n\nFrom right to left: {}\n", p.say(), q.say()))] }
    let used = same_letters(&[&s.claim]);
    let of = |k: Sort| s.letters.iter().find(|l| l.sort == k && used.contains(&l.name)).map(|l| l.name.clone());
    if let Some(n) = of(Sort::Natural) { v.push(("Induction", format!("By induction on {n}\nStart: {n} = {}\n\nStep: from {n} to {n} + 1\n", i32::from(s.has(DOTS))))); }
    // Remainders are cases of whole numbers, signs those of the others
    let whole = of(Sort::Whole).or(of(Sort::Natural));
    // Nobody needs cases for what is given
    let given = |x: &Arc<str>| s.given.iter().any(|c| matches!(c, Claim::Rest { of, .. } if same_letters(&[&Claim::Whole(of.clone())]).contains(x)));
    if let (Some(n), false) = (&whole, s.has(DOTS) || whole.as_ref().is_some_and(given)) { v.push(("Cases", format!("Case 1: {n} is even\n\nCase 2: {n} is odd\n"))); } else if let (None, Some(x), true) = (&whole, of(Sort::Real), s.has("Abs") || s.has("Sqrt")) { v.push(("Cases", format!("Case 1: {x} >= 0\n\nCase 2: {x} < 0\n"))); }
    let opposite = match &s.claim { Claim::NoRoot(k) => Some(format!("p^2 = {k} q^2")), Claim::Or(_) | Claim::And(_) | Claim::One(_) => None, Claim::Rel(Rel::Eq, ..) => None, c => Some(c.negated().say()) };
    if let (Some(c), false) = (opposite, s.has(DOTS)) { v.push(("The opposite", format!("Suppose {c}\n\nThat is a contradiction\n"))); }
    v
}
/// `there is a number with ...`: a line names it
fn there(s: &Statement, p: &mut Page, n: usize, t: &str, before: Option<Values>) -> Option<Values> {
    let t = if let Head::Suppose(r) = head(t) { r } else { plainly(t) };
    let Some((c, _, _)) = p.reads(n, t, t) else { return before };
    let mut v = before.clone().unwrap_or_default();
    for c in if let Claim::And(v) = &c { v.clone() } else { vec![c.clone()] } {
        if let Claim::Rel(Rel::Eq, a, b) = &c { if let (Some(x), Some(r)) = (a.as_sym(), value(b, &Values::new())) { v.insert(x.name().into(), r); } }
    }
    if v.len() == s.letters.len() && before.as_ref() != Some(&v) {
        let sorts = s.letters.iter().all(|l| v.get(&l.name).is_some_and(|r| l.sort == Sort::Real || r.is_int() && (l.sort == Sort::Whole || !r.is_neg())));
        let bad = if sorts { s.all_claims().find(|c| c.holds(&v) != Some(true)) } else { None };
        let good = sorts && bad.is_none();
        let why = if good { "This one fits".into() } else if let Some(c) = bad { p.against(c, &v).replace(". These numbers fit everything above that was right", "") } else { "This is not the kind of number that the statement speaks of".into() };
        p.say(n, t, if good { Mark::Follows } else { Mark::Wrong }, c.say(), why, vec![]);
        p.frames[0].reached |= good;
        return if good { Some(v) } else { before };
    }
    let (mark, why) = match c.holds(&v) { Some(true) => (Mark::Follows, "Calculated"), Some(false) => (Mark::Wrong, "It is wrong for these numbers"), None => (Mark::Open, "This does not name a number yet") };
    p.say(n, t, mark, c.say(), why.into(), vec![]);
    Some(v).filter(|v| !v.is_empty())
}
impl Page {
    /// The first steps of the machine's proof of what is open where the lines end
    fn hints(&self, many: usize) -> Vec<String> {
        let f = self.frames.last().expect("a part");
        if f.reached { return vec!["This part is finished".into()] }
        let mut notes = vec![];
        if f.ind.is_none() && !f.done.iter().any(|d| d.part == Part::Case) {
            if let Claim::NoRoot(k) = f.goal { notes.push(format!("Suppose the opposite: √{k} = p/q, a fraction that is reduced. Write \"Suppose p^2 = {k} q^2\"")); }
            let goal = if f.part == Part::Against { nothing() } else { f.goal.clone() };
            // The proof may use what was written so far
            let all: Vec<usize> = (0..self.known.len()).collect();
            let s = state(&self.known, &all, &self.letters, &goal);
            if let (true, Some(false)) = (notes.is_empty() && !matches!(goal, Claim::Rel(..)), by_ideas(&s, false)) {
                if let Claim::Rest { of, by, rest, never: false } = &goal { notes.push(format!("With the lines above, bring {} into the form {by}·( ... ){}", say(of), if *rest == 0 { String::new() } else { format!(" + {rest}") })); }
                notes.push(format!("From here it is only calculation. Write what is to be shown: {}", f.goal.say()));
            }
            if notes.is_empty() { notes = prove(&s, false, search(&s).fits.as_ref()).map_or(vec![], |f| f.notes); }
            let sums = same_letters(&[&goal]).iter().any(|x| self.letters.iter().any(|l| l.name == *x && l.sort == Sort::Natural));
            if notes.first().is_some_and(|n| n.starts_with("Think of a row of dominoes")) && sums { notes[0] = "Prove it by induction. Write \"By induction\", then a part \"Start: n = 1\" and a part \"Step: from n to n + 1\"".into(); }
            if notes.is_empty() && f.part != Part::Against { notes.push(if attempt(&s, false).is_some() { format!("From here it is only calculation. Write what is to be shown: {}", f.goal.say()) } else { "I have no proof from here either".into() }); }
            if notes.is_empty() { notes.push("Look for two lines that cannot both be right, and write \"contradiction\"".into()); }
        } else { notes.extend(self.missing(f)); if notes.is_empty() { notes.push("Write what came out of the cases".into()); } }
        notes.truncate(many);
        notes
    }
}
