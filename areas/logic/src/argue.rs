//! Arguments in sentences: "all cats are mammals", "Socrates is a man", "if it rains, the match is cancelled".
//!
//! Sentences with all, no and some are decided by the kinds of things there can be: with n terms there are 2^n kinds, "all" and
//! "no" rule some out, "some" and a name ask for one thing. Sentences with if, or and and go to the table of a statement.
use crate::laws;
use crate::stmt::{not, on, rows, S};
use crate::work::{done, findings, items, text};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

// ---------- words ----------
/// Forms of verbs and nouns that no ending tells.
const ODD: &str = "went go,gone go,ate eat,eaten eat,got get,won win,lost lose,ran run,came come,knew know,known know,took take,taken take,felt feel,slept sleep,broke break,broken break,left leave,bought buy,made make,saw see,seen see,kept keep,forgot forget,forgotten forget,found find,paid pay,met meet,fell fall,fallen fall,drank drink,drove drive,wrote write,written write,read read,told tell,thought think,taught teach,sang sing,swam swim,flew fly,froze freeze,frozen freeze,stole steal,stolen steal,has have,had have,men man,women woman,people person,children child,mice mouse,geese goose,feet foot,teeth tooth,sheep sheep,fish fish,is be,are be,was be,were be,am be,been be,cannot can";
/// One form for "rains", "rained" and "raining", and for "wolf" and "wolves".
fn stem(w: &str, verb: bool) -> String {
    let w = w.trim_matches(['"', '“', '”', ',', '\'']);
    if let Some(r) = ODD.split(',').filter_map(|p| p.split_once(' ')).find(|p| p.0 == w) { return r.1.into() }
    let long = |e: &str| w.strip_suffix(e).filter(|r| r.len() > 2 && r.contains(['a', 'e', 'i', 'o', 'u', 'y']));
    let r = if verb { long("ied").map(|r| format!("{r}y")).or_else(|| long("ing").or_else(|| long("ed")).map(String::from)) } else { None };
    let mut r = r.or_else(|| long("ies").map(|r| format!("{r}y"))).unwrap_or_else(|| w.strip_suffix('s').filter(|r| r.len() > 1 && !r.ends_with(['s', 'u', 'i'])).unwrap_or(w).to_string());
    // boxes and box, horses and horse, stopped and stop, wolves and wolf, studies and study
    for e in ['e', 'y'] { if r.len() > 3 { if let Some(s) = r.strip_suffix(e) { r = s.into() } } }
    let mut c = r.chars().rev();
    if let (Some(a), Some(b)) = (c.next(), c.next()) { if a == b && r.len() > 3 && a.is_alphabetic() { r.pop(); } }
    if r.len() > 3 && r.ends_with('v') { r.pop(); r.push('f') }
    r
}
fn cut<'a>(t: &'a str, by: &[&str]) -> Option<&'a str> {
    by.iter().find_map(|w| t.strip_prefix(w))
}
fn plain(t: &str) -> String {
    t.trim().trim_matches(['.', '?', '!', ',', ':', ';', '"', ' ']).replace('’', "'").replace("n't ", " not ").replace("can not ", "cannot ").replace("ca not ", "cannot ").replace("wo not ", "will not ")
}

// ---------- all, no, some ----------
#[derive(Clone, Copy, PartialEq, Debug)]
enum Q { All, No, Some, SomeNot }
/// A sentence about two terms. With `one` the first is a name: "Socrates is a man".
#[derive(Clone, Copy, PartialEq)]
struct Says { q: Q, a: usize, b: usize, one: bool }
#[derive(Default)]
struct Terms { key: Vec<String>, shown: Vec<String>, name: Vec<bool>, verb: Vec<bool>, noun: Vec<bool> }
impl Terms {
    fn key(t: &str) -> String {
        let t = cut(t, &["a ", "an ", "the "]).filter(|r| !r.is_empty()).unwrap_or(t);
        let t = [" things", " thing", " ones"].iter().find_map(|e| t.strip_suffix(e)).unwrap_or(t);
        t.split_whitespace().map(|w| stem(w, false)).collect::<Vec<_>>().join(" ")
    }
    fn find(&self, t: &str, verb: bool) -> Option<usize> {
        let k = Terms::key(t);
        (0..self.key.len()).find(|i| self.key[*i] == k && self.verb[*i] == verb)
    }
    fn put(&mut self, t: &str, name: bool, verb: bool) -> Option<usize> {
        let noun = !verb && (cut(t, &["a ", "an "]).is_some() || t.ends_with('s') || t.len() == 1 || ["men", "people", "children", "mice", "women"].contains(&t));
        if let Some(k) = self.find(t, verb) { if noun && !self.noun[k] { self.noun[k] = true; self.shown[k] = t.into() } return (self.name[k] == name).then_some(k) }
        let shown = cut(t, &["a ", "an "]).unwrap_or(t);
        if shown.is_empty() || shown.split(' ').count() > 6 || self.key.len() == 8 || shown.split(' ').any(|w| matches!(w, "and" | "or" | "if" | "not" | "no" | "all" | "some" | "every" | "only" | "both" | "either")) || shown.contains([',', '=', '{', '<', '>']) { return None }
        self.key.push(Terms::key(t));
        self.shown.push(shown.into());
        self.name.push(name);
        self.verb.push(verb);
        self.noun.push(noun);
        Some(self.key.len() - 1)
    }
    /// "cats are mammals", "birds can fly", "things that are black"
    fn write(&self, s: Says) -> String {
        let (a, b) = (&self.shown[s.a], &self.shown[s.b]);
        let subject = if self.verb[s.a] { format!("things that {a}") } else if self.noun[s.a] || s.one { a.clone() } else { format!("things that are {a}") };
        let no = |v: bool| match (s.q, v) { (Q::SomeNot | Q::No, true) if s.one || s.q == Q::SomeNot => if b.starts_with("can ") { format!("cannot {}", &b[4..]) } else { format!("do not {b}") }, _ => b.clone() };
        let head = match s.q { _ if s.one => "", Q::All => "all ", Q::No => "no ", _ => "some " };
        let mid = if self.verb[s.b] { "" } else { match s.q { Q::All if s.one => "is ", Q::No if s.one => "is not ", Q::SomeNot => "are not ", _ => "are " } };
        let b = if s.one && self.noun[s.b] && !self.verb[s.b] { format!("one of the {b}") } else { no(self.verb[s.b]) };
        big(&format!("{head}{subject} {mid}{b}"))
    }
}
fn big(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
/// Predicates that begin with a verb: "can fly", "have wings"
fn verb(t: &str) -> Option<(String, bool)> {
    for (w, by, yes) in [("cannot ", "can ", false), ("can ", "can ", true), ("do not ", "", false), ("does not ", "", false), ("have ", "have ", true), ("has ", "have ", true), ("must ", "must ", true), ("will not ", "will ", false), ("will ", "will ", true)] {
        if let Some(r) = t.strip_prefix(w) { return Some((format!("{by}{r}"), yes)) }
    }
    None
}
enum Read { Yes(Says), Twice(String) }
fn categorical(t: &str, terms: &mut Terms) -> Option<Read> {
    let t = plain(t);
    let low = t.to_lowercase();
    let low = cut(&low, &["it is true that ", "we know that ", "suppose ", "and ", "assume "]).unwrap_or(&low);
    if low.starts_with("if ") || low.contains(" if ") || low.contains(" or ") { return None }
    let (q, rest) = if let Some(r) = cut(low, &["not all ", "not every "]) { (Some(Q::SomeNot), r) }
        else if let Some(r) = cut(low, &["all of the ", "all the ", "all ", "every ", "each ", "any "]) { (Some(Q::All), r) }
        else if let Some(r) = cut(low, &["none of the ", "no "]) { (Some(Q::No), r) }
        else if let Some(r) = cut(low, &["some of the ", "some ", "at least one ", "there are some ", "a few "]) { (Some(Q::Some), r) }
        else if let Some(r) = cut(low, &["only ", "only the "]) { (None, r) } else { (None, low) };
    let only = low.starts_with("only ");
    let of = |a: &str| a.trim().to_string();
    // The subject ends at the verb
    let be = [" are ", " is ", " was ", " were "].iter().filter_map(|w| rest.find(w).map(|k| (k, w.len()))).min();
    let act = [" cannot ", " can ", " do not ", " does not ", " have ", " has ", " must ", " will "].iter().filter_map(|w| rest.find(w)).min();
    let (a, b, yes, acts) = match (be, act) {
        (Some((k, n)), v) if v.is_none_or(|v| k < v) => { let r = &rest[k + n..]; match r.strip_prefix("not ") { Some(r) => (of(&rest[..k]), of(r), false, false), None => (of(&rest[..k]), of(r), true, false) } }
        (_, Some(v)) => { let (b, yes) = verb(&rest[v + 1..])?; (of(&rest[..v]), b, yes, true) }
        // "some flowers fade quickly": only if flowers were spoken of already
        _ => { let (a, b) = rest.split_once(' ')?; if terms.find(a, false).is_none() || q.is_none() && terms.find(b, true).is_none() { return None } (of(a), of(b), true, true) }
    };
    let b = if acts { b } else { b.trim_start_matches("all ").to_string() };
    let known = terms.find(&a, false);
    let name = q.is_none() && !only && match known { Some(k) => terms.name[k], None => cut(&a, &["a ", "an "]).is_none() && (rest.contains(" is ") || rest.contains(" was ") || rest.contains(" has ") || rest.contains(" does ") || t.starts_with(char::is_uppercase) && !a.ends_with('s')) };
    if name && matches!(a.as_str(), "it" | "he" | "she" | "they" | "this" | "that" | "there" | "i" | "we" | "you") { return None }
    // "All A are not B" is said for "no A is B" and for "not all A are B"
    if q == Some(Q::All) && !yes { return Some(Read::Twice(t)) }
    let q = q.unwrap_or(Q::All);
    let (x, y) = (terms.put(&a, name, false)?, terms.put(&b, false, acts)?);
    if x == y && !name { return None }
    // Written as in the question: Socrates, and A
    for k in [x, y] {
        if let Some(at) = t.to_lowercase().find(&terms.shown[k]).filter(|at| (*at > 0 || name || terms.shown[k].len() == 1) && t.is_char_boundary(*at)) { if let Some(o) = t.get(at..at + terms.shown[k].len()).filter(|o| o.to_lowercase() == terms.shown[k]) { let o = o.to_string(); terms.shown[k] = o } }
    }
    let q = match (q, yes) { (Q::All, false) => Q::No, (Q::Some, false) => Q::SomeNot, (Q::SomeNot, false) => Q::Some, (Q::No, false) => Q::All, (q, _) => q };
    let (a, b) = if only { (y, x) } else { (x, y) };
    Some(Read::Yes(Says { q, a, b, one: name }))
}
/// "is Socrates mortal", "are all cats animals"
fn turned(t: &str, terms: &Terms) -> Option<String> {
    let t = plain(t);
    let low = t.to_lowercase();
    let (v, r) = ["is ", "are ", "does ", "do ", "can "].iter().find_map(|v| low.strip_prefix(v).map(|r| (v.trim(), r)))?;
    let (q, s) = ["all ", "some ", "no ", "every ", "any "].iter().find_map(|q| r.strip_prefix(q).map(|s| (*q, s))).unwrap_or(("", r));
    let w: Vec<&str> = s.split(' ').collect();
    let acts = !matches!(v, "is" | "are");
    let k = (1..w.len()).find(|k| terms.find(&w[..*k].join(" "), false).is_some())?;
    let b = w[k..].join(" ");
    let b = if v == "can" { format!("can {b}") } else { b };
    terms.find(&b, acts)?;
    Some(if acts { format!("{q}{} {b}", w[..k].join(" ")) } else { format!("{q}{} {v} {b}", w[..k].join(" ")) })
}
/// What the sentences allow: for each kind of thing whether it may be there, and for each thing that has to be there its kinds.
struct World { may: Vec<bool>, things: Vec<(Option<usize>, Vec<bool>)>, n: usize }
impl World {
    fn of(given: &[Says], n: usize) -> World {
        let kinds = 1usize << n;
        let has = |k: usize, t: usize| k >> t & 1 == 1;
        let mut w = World { may: vec![true; kinds], things: vec![], n };
        for s in given.iter().filter(|s| !s.one && matches!(s.q, Q::All | Q::No)) {
            for k in 0..kinds { if has(k, s.a) && has(k, s.b) == (s.q == Q::No) { w.may[k] = false } }
        }
        for s in given.iter().filter(|s| s.one || matches!(s.q, Q::Some | Q::SomeNot)) {
            let fits = |k: usize| (s.one || has(k, s.a)) && has(k, s.b) == matches!(s.q, Q::Some | Q::All);
            let at = if s.one { w.things.iter().position(|t| t.0 == Some(s.a)) } else { None }.unwrap_or_else(|| { w.things.push((s.one.then_some(s.a), w.may.clone())); w.things.len() - 1 });
            for k in 0..kinds { w.things[at].1[k] &= fits(k) }
        }
        w
    }
    fn can_be(&self) -> bool {
        self.things.iter().all(|t| t.1.contains(&true))
    }
    /// A world with all that is given and without the conclusion: the kinds in it, with the name of each. `None` if it follows.
    fn against(&self, s: Says) -> Option<Vec<(Option<usize>, usize)>> {
        let has = |k: usize, t: usize| k >> t & 1 == 1;
        let fits = |k: usize| (s.one || has(k, s.a)) && has(k, s.b) == matches!(s.q, Q::Some | Q::All);
        // The kinds with the fewest terms are the plainest
        let mut order: Vec<usize> = (0..1usize << self.n).collect();
        order.sort_by_key(|k| (k.count_ones(), *k));
        let one = |of: &[bool], ok: &dyn Fn(usize) -> bool| order.iter().copied().find(|k| of[*k] && ok(*k));
        let all = |ok: &dyn Fn(Option<usize>, usize) -> bool| self.things.iter().map(|t| one(&t.1, &|k| ok(t.0, k)).map(|k| (t.0, k))).collect::<Option<Vec<_>>>();
        if s.one { return all(&|name, k| name != Some(s.a) || !fits(k)) }
        match s.q {
            Q::Some | Q::SomeNot => all(&|_, k| !fits(k)),
            _ => { let k = one(&self.may, &|k| has(k, s.a) && has(k, s.b) == (s.q == Q::No))?; let mut v = all(&|_, _| true)?; if !v.iter().any(|t| t.1 == k) { v.push((None, k)) } Some(v) }
        }
    }
}
fn opposite(s: Says) -> Says {
    Says { q: match s.q { Q::All => if s.one { Q::No } else { Q::SomeNot }, Q::No => if s.one { Q::All } else { Q::Some }, Q::Some => Q::No, Q::SomeNot => Q::All }, ..s }
}
/// All that two terms can say to each other and that no single sentence says already.
fn follows(given: &[Says], terms: &Terms) -> Vec<Says> {
    let (n, w) = (terms.key.len(), World::of(given, terms.key.len()));
    let alone: Vec<World> = given.iter().map(|s| World::of(&[*s], n)).collect();
    let mut out: Vec<Says> = vec![];
    for a in 0..n { for b in 0..n {
        if a == b || terms.name[b] { continue }
        for q in [Q::All, Q::No, Q::Some, Q::SomeNot] {
            let s = Says { q, a, b, one: terms.name[a] };
            if s.one && !matches!(q, Q::All | Q::No) || matches!(q, Q::No | Q::Some) && !s.one && out.contains(&Says { q, a: b, b: a, one: false }) { continue }
            if w.against(s).is_none() && alone.iter().all(|w| w.against(s).is_some()) { out.push(s) }
        }
    } }
    // "Some" is less than what is known of a thing with a name
    let named = out.iter().any(|s| s.one) || given.iter().any(|s| s.one);
    out.retain(|s| s.one || !named || matches!(s.q, Q::All | Q::No));
    out
}
fn judge(cx: &mut Cx, a: &[Expr], given: &[Says], end: Option<Says>, terms: &Terms) -> R {
    let n = terms.key.len();
    cx.spend((given.len() as u64 + 40) << (n + 4))?;
    let w = World::of(given, n);
    if !w.can_be() {
        return findings("ReasonCheck", a, if end.is_some() { "It is valid, but only because what is given can never all be true" } else { "What is given can never all be true" }.into(), vec![]);
    }
    let Some(s) = end else {
        let v = follows(given, terms);
        let list = |v: &[Says]| v.iter().map(|s| terms.write(*s)).collect::<Vec<_>>().join("; ");
        if !v.is_empty() { return findings("ReasonCheck", a, format!("It follows: {}", list(&v)), vec![]) }
        let any = with_any(given, terms).into_iter().map(|(t, more)| (t, follows(&more, terms).into_iter().filter(|s| given.iter().any(|g| g.a == s.a || g.b == s.a)).collect::<Vec<_>>())).find(|x| !x.1.is_empty());
        return findings("ReasonCheck", a, "Nothing new follows: whatever joins the sentences, there is a case against it".into(), any.map(|(t, v)| (format!("If there are any {}", terms.shown[t]), list(&v))).iter().map(|x| (x.0.as_str(), text(x.1.as_str()))).collect());
    };
    let Some(case) = w.against(s) else { return findings("ReasonCheck", a, "It is valid: whenever everything that is given is true, the conclusion is true as well".into(), vec![("The conclusion", text(terms.write(s)))]) };
    let no = w.against(opposite(s)).is_none();
    let mut says = if no { "It is not valid. What follows is the opposite".to_string() } else { "It is not valid: there is a case in which all that is given is true and the conclusion is false".into() };
    let mut rest: Vec<(String, Expr)> = vec![];
    if no { rest.push(("It follows".into(), text(terms.write(opposite(s))))) }
    if let Some((t, _)) = with_any(given, terms).into_iter().find(|(_, more)| World::of(more, n).against(s).is_none()).filter(|_| !no) {
        says = format!("It is not valid as it stands: “all” does not say that there are any {0}. If there is at least one, it is", terms.shown[t]);
    }
    let kinds: Vec<usize> = (0..n).filter(|t| !terms.name[*t]).collect();
    if case.is_empty() { rest.push(("The case".into(), text(format!("there are no {} at all", terms.shown[s.a])))) }
    for (k, (name, kind)) in case.iter().enumerate() {
        let v = kinds.iter().map(|t| format!("{} {}", terms.shown[*t], if kind >> t & 1 == 1 { "yes" } else { "no" })).collect::<Vec<_>>().join(", ");
        rest.push((name.map_or(if case.len() == 1 { "The case is a thing with".into() } else { format!("Thing {}", k + 1) }, |t| big(&terms.shown[t])), text(v)));
    }
    findings("ReasonCheck", a, says, rest.iter().map(|x| (x.0.as_str(), x.1.clone())).collect())
}
/// The sentences and "there is at least one" of each term in turn.
fn with_any(given: &[Says], terms: &Terms) -> Vec<(usize, Vec<Says>)> {
    (0..terms.key.len()).filter(|t| !terms.name[*t]).map(|t| (t, given.iter().copied().chain([Says { q: Q::Some, a: t, b: t, one: false }]).collect())).collect()
}

// ---------- if, or, and ----------
#[derive(Default)]
struct Atoms { key: Vec<String>, shown: Vec<String> }
impl Atoms {
    fn atom(&mut self, t: &str) -> Option<S> {
        // "(p" and "q) -> r" are signs, and a part of them read as words would be another statement
        if t.contains(|c: char| !c.is_alphanumeric() && !matches!(c, ' ' | ',' | '.' | '\'' | '-')) || !t.split(' ').any(|w| w.chars().filter(|c| c.is_alphabetic()).count() > 1) || t.contains("--") || t.split(' ').any(|w| w.starts_with('-') || w.ends_with('-')) { return None }
        let t = t.trim().trim_matches([',', '.', ' ']);
        let t = cut(t, &["then ", "that ", "both "]).unwrap_or(t);
        let (mut no, mut key) = (false, vec![]);
        for w in t.split_whitespace() {
            match w { "not" => { no = !no; continue } "cannot" => no = !no, "do" | "does" | "did" | "will" | "would" | "a" | "an" | "also" | "indeed" => continue, _ => {} }
            let s = stem(w, true);
            // "is raining" and "rains", "is cancelled" and "will be cancelled"
            if w.ends_with("ing") && key.last().is_some_and(|k| k == "be") { key.pop(); }
            if s == "be" && key.last().is_some_and(|k: &String| k == "be" || k == "have") { key.pop(); }
            key.push(s);
        }
        // "the butler" alone says nothing
        if key.len() < 2 || key.len() == 2 && matches!(key[0].as_str(), "the" | "my" | "his" | "her" | "our") || key.len() > 14 || key.iter().any(|w| matches!(w.as_str(), "if" | "or" | "and" | "but" | "nor" | "neither" | "either" | "unless" | "never" | "nobody" | "nothing" | "who" | "what" | "how" | "or," | "iff" | "implies" | "imply" | "xor" | "nand" | "equal")) { return None }
        let key = key.join(" ");
        let k = self.key.iter().position(|x| *x == key).unwrap_or_else(|| { self.key.push(key); self.shown.push(t.split(' ').filter(|w| *w != "not").collect::<Vec<_>>().join(" ").replace("cannot ", "can ")); self.key.len() - 1 });
        Some(if no { not(S::Var(k)) } else { S::Var(k) })
    }
    fn read(&mut self, t: &str) -> Option<S> {
        let t = t.trim().trim_matches([',', ' ']);
        let two = |s: &mut Self, a: &str, b: &str| Some((s.read(a)?, s.read(b)?));
        let then = |a: S, b: S| S::Then(Box::new(a), Box::new(b));
        if let Some(r) = cut(t, &["it is not true that ", "it is not the case that ", "it is false that "]) { return self.read(r).map(not) }
        if let Some((a, b)) = t.split_once(" if and only if ") { let (a, b) = two(self, a, b)?; return Some(S::Same(vec![a, b])) }
        if let Some(r) = cut(t, &["if ", "when ", "whenever "]) { let (a, b) = [", then ", " then ", ", "].iter().find_map(|w| r.split_once(w))?; let (a, b) = two(self, a, b)?; return Some(then(a, b)) }
        if let Some((a, b)) = cut(t, &["unless "]).and_then(|r| r.split_once(", ")).map(|(b, a)| (a, b)).or_else(|| t.split_once(" unless ")) { let (a, b) = two(self, a, b)?; return Some(then(not(b), a)) }
        if let Some((a, b)) = t.split_once(" only if ") { let (a, b) = two(self, a, b)?; return Some(then(a, b)) }
        if let Some((a, b)) = [" if ", " when ", " whenever "].iter().find_map(|w| t.split_once(w)) { let (a, b) = two(self, a, b)?; return Some(then(b, a)) }
        for (w, or) in [(" or ", true), (" and ", false), (" but ", false)] {
            let Some((a, b)) = t.split_once(w) else { continue };
            let a = cut(a, &["either ", "both "]).unwrap_or(a).trim_end_matches(',');
            let (left, right): (Vec<&str>, Vec<&str>) = (a.split(' ').collect(), b.split(' ').collect());
            // "the butler or the cook did it"
            let n = left.len();
            let shared = (n == 1 || n == 2 && matches!(left[0], "the" | "my" | "his" | "her" | "our")) && right.len() > n;
            let a = if shared { format!("{a} {}", right[n..].join(" ")) } else { a.to_string() };
            // "it is a cat or a dog", "the light is on or off", "it rains or snows"
            let whole = if let (Some(k), true) = (left.iter().rposition(|w| matches!(*w, "a" | "an" | "in" | "at" | "on")), matches!(right[0], "a" | "an" | "in" | "at" | "on") && right.len() < 4) { format!("{} {b}", left[..k].join(" ")) }
                else if right.len() == 1 && n > 1 { format!("{} {b}", left[..(left.len() - 1).max(1)].join(" ")) } else { b.to_string() };
            let (x, y) = two(self, &a, &whole)?;
            return Some(if or { S::Or(vec![x, y]) } else { S::And(vec![x, y]) });
        }
        self.atom(t)
    }
}
fn table(cx: &mut Cx, a: &[Expr], given: &[S], end: &S, atoms: &Atoms) -> R {
    let n = atoms.key.len();
    let named: Vec<String> = (0..n).map(|k| (b'p' + k as u8) as char).map(String::from).collect();
    let uses = |s: &S, k: usize| { let mut v = vec![]; vars(s, &mut v); v.contains(&k) };
    if let Some(k) = (0..n).find(|k| uses(end, *k) && !given.iter().any(|s| uses(s, *k))) { return cx.refuse(No::Input, say!("The conclusion speaks of “{x}”, and what is given does not. If the same is meant, say it in the same words", x = atoms.shown[k])) }
    cx.spend(200 << n)?;
    let (g, c) = (given.iter().map(|s| rows(s, n)).collect::<Vec<_>>(), rows(end, n));
    let all = |k: usize| g.iter().all(|r| r[k]);
    let bad = (0..1usize << n).find(|k| all(*k) && !c[*k]);
    // A sentence that touches no other was perhaps meant to say one of them in other words
    if bad.is_some() { if let Some(k) = (0..n).find(|k| !uses(end, *k) && given.iter().any(|s| matches!(s, S::Var(j) if j == k) || matches!(s, S::Not(x) if **x == S::Var(*k))) && given.iter().filter(|s| uses(s, *k)).count() == 1) {
        return cx.refuse(No::Input, say!("“{x}” stands alone: no other sentence speaks of it in these words. If one of them means the same, say it in the same words", x = atoms.shown[k]));
    } }
    let says = match bad {
        None if !(0..1usize << n).any(all) => "It is valid, but only because what is given can never all be true".to_string(),
        None => "It is valid: whenever everything that is given is true, the conclusion is true as well".into(),
        // "Did the alarm ring?": no, it did not
        Some(_) if (0..1usize << n).any(all) && !(0..1usize << n).any(|k| all(k) && c[k]) => match end { S::Var(k) => format!("It is not valid. What follows is the opposite: it is false that {}", atoms.shown[*k]), _ => "It is not valid. What follows is the opposite".into() },
        Some(k) => { let v: Vec<String> = (0..n).map(|j| format!("“{}” is {}", atoms.shown[j], if on(k, j, n) { "true" } else { "false" })).collect(); format!("It is not valid: if {}, all that is given is true and the conclusion is false", v.join(" and ")) }
    };
    let signs = format!("{} ⊢ {}", given.iter().map(|s| s.text(&named, false)).collect::<Vec<_>>().join(", "), end.text(&named, false));
    let mut rest: Vec<(&str, Expr)> = vec![("In signs", text(signs))];
    if let Some(l) = laws::called(given, end, n) { rest.push(("Known as", text(l))) }
    rest.extend(named.iter().zip(&atoms.shown).map(|(n, t)| (n.as_str(), text(t.as_str()))));
    findings("ReasonCheck", a, says, rest)
}
fn vars(s: &S, out: &mut Vec<usize>) {
    match s {
        S::Is(_) => {}
        S::Var(k) => out.push(*k),
        S::Not(a) => vars(a, out),
        S::And(v) | S::Or(v) | S::Xor(v) | S::Same(v) => v.iter().for_each(|x| vars(x, out)),
        S::Then(a, b) => { vars(a, out); vars(b, out) }
    }
}

// ---------- the question ----------
enum Plan { Kinds(Vec<Says>, Option<Says>, Terms), Cases(Vec<S>, S, Atoms), Unsure(String), Stranger(String) }
fn plan(given: &[String], end: &str) -> Option<Plan> {
    let mut terms = Terms::default();
    let mut says = vec![];
    let mut kinds = true;
    for s in given { match categorical(s, &mut terms) { Some(Read::Yes(s)) => says.push(s), Some(Read::Twice(t)) => return Some(Plan::Unsure(t)), None => { kinds = false; break } } }
    const WORDS: &[&str] = &["all ", "every ", "each ", "no ", "some ", "not all ", "only ", "any ", "none ", "at least one ", "a few ", "there are some "];
    if kinds && given.iter().any(|s| cut(&plain(s).to_lowercase(), WORDS).is_some()) {
        if end.is_empty() { return Some(Plan::Kinds(says, None, terms)) }
        let known = terms.key.len();
        let end = turned(end, &terms).unwrap_or_else(|| end.into());
        return Some(match categorical(&end, &mut terms)? {
            _ if terms.key.len() > known => Plan::Stranger(terms.shown[known].clone()),
            Read::Yes(s) => Plan::Kinds(says, Some(s), terms),
            Read::Twice(t) => Plan::Unsure(t),
        });
    }
    if end.is_empty() { return None }
    let mut atoms = Atoms::default();
    let v = given.iter().map(|s| atoms.read(&plain(s).to_lowercase())).collect::<Option<Vec<S>>>()?;
    if v.iter().all(|s| matches!(s, S::Var(_) | S::Not(_))) { return None }
    let end = plain(end).to_lowercase();
    // "did it rain" is "it rained"
    let end = cut(&end, &["did ", "does ", "do ", "will "]).map(String::from).or_else(|| { let r = cut(&end, &["is ", "are ", "was "])?; let k = atoms.shown.iter().find_map(|a| { let (s, p) = [" is ", " are ", " was "].iter().find_map(|w| a.split_once(w))?; r.strip_prefix(&format!("{s} ")).filter(|r| *r == p).map(|_| a.clone()) })?; Some(k) }).unwrap_or(end);
    let end = atoms.read(&end)?;
    (atoms.key.len() <= 8).then_some(Plan::Cases(v, end, atoms))
}
/// "All cats are mammals. All mammals are animals. Therefore all cats are animals."
pub fn spoken(t: &str) -> Option<Expr> {
    if t.len() > 1200 || !t.is_ascii() && t.contains(['∀', '∃', '→']) || t.contains(['{', '=', '/', '%', '$']) { return None }
    // is the argument "p or q, not p, therefore q" valid
    let quoted = t.replace(['"', '“', '”'], "");
    let t = if quoted.len() < t.len() { quoted.trim_end_matches(['?', ' ']).strip_suffix(" valid").map_or(quoted.clone(), String::from) } else { t.to_string() };
    let mut t = format!(" {} ", t.split_whitespace().collect::<Vec<_>>().join(" ")).replace('’', "'");
    let same = |t: &str| Some(t.to_lowercase()).filter(|l| l.len() == t.len());
    let mut asked = false;
    for w in ["is the following argument valid", "is the following syllogism valid", "is the following valid", "is this argument valid", "is that argument valid", "is that a valid argument", "is the reasoning valid", "is this reasoning valid", "is this syllogism valid", "is the argument valid", "is the conclusion valid", "is that valid", "is this valid", "is it valid", "is this a valid argument", "is this correct", "is that correct", "is this logical", "valid or invalid", "valid or not", "check the argument", "syllogism", "valid?", "given that", "does this follow", "is the conclusion correct"] {
        if let Some(k) = same(&t)?.find(w) { t.replace_range(k..k + w.len(), ". "); asked = true }
    }
    // The question mark may be gone by now: "... are animals. Valid"
    if let Some(k) = same(&t)?.trim_end_matches(['?', ' ', '.']).strip_suffix(". valid").map(str::len) { t.truncate(k + 1); asked = true }
    let low = same(&t)?;
    const END: &[&str] = &["does it follow that ", "does that mean that ", "does this mean that ", "does that mean ", "does this mean ", "can we conclude that ", "can i conclude that ", "can you conclude that ", "is it true that ", "it follows that ", "the conclusion is that ", "conclusion: ", "therefore, ", "therefore ", "hence, ", "hence ", "thus, ", "thus ", "consequently, ", "consequently ", " so, ", " so "];
    const OPEN: &[&str] = &["what follows", "what can we conclude", "what can you conclude", "what can be concluded", "what is the conclusion", "what conclusion", "what do you conclude"];
    let (given, end) = if let Some(k) = OPEN.iter().find_map(|w| low.find(w)) { (&t[..k], "".to_string()) }
        else if let Some((k, w)) = END.iter().find_map(|w| low.rfind(w).map(|k| (k, w))) { (&t[..k], t[k + w.len()..].to_string()) }
        else {
            // The question itself is the conclusion: "Is Socrates mortal?"
            let k = t.trim_end().trim_end_matches(['?', '.', ' ']).rfind(". ")? + 2;
            let q = t[k..].trim();
            if !asked && !["Is ", "Are ", "Do ", "do ", "Does ", "Did ", "Can ", "Will ", "is ", "are ", "does ", "did "].iter().any(|w| q.starts_with(w)) { return None }
            (&t[..k], q.to_string())
        };
    let given: Vec<String> = given.replace("; ", ". ").replace(", and ", ". ").split(['.', ':', '?', '!', '\n']).flat_map(categories).map(|s| s.trim_matches([',', ' ']).to_string()).filter(|s| !s.is_empty()).collect();
    let end = end.trim().trim_matches(['.', '?', '!', ',', ' ', ':']).to_string();
    if given.is_empty() || given.len() > 8 { return None }
    plan(&given, &end)?;
    Some(Expr::call("ReasonCheck", vec![Expr::list(given.iter().map(|s| text(s.as_str())).collect()), text(end)]))
}
/// "All A are B and all B are C", "all cats are mammals, all mammals are animals" are two sentences each.
fn categories(t: &str) -> Vec<&str> {
    let low = t.to_lowercase();
    let cut = low.len() == t.len();
    let mut at = vec![0];
    for w in ["all ", "no ", "some ", "every ", "not all "] { for by in [" and ", ", "] { if cut { at.extend(low.match_indices(&format!("{by}{w}")).map(|(k, _)| k)) } } }
    at.sort();
    at.push(t.len());
    at.windows(2).map(|w| { let s = &t[w[0]..w[1]]; s.strip_prefix(" and ").unwrap_or(s) }).collect()
}
pub fn is(e: &Expr) -> bool {
    e.args_of("ReasonCheck").is_some()
}
pub fn are_sentences(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && items(e).iter().all(|x| x.as_str().is_some_and(|t| !t.trim().is_empty()))
}
pub fn said(e: &Expr) -> String {
    let [g, c] = e.args() else { return e.to_string() };
    let given = items(g).iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(". ");
    match c.as_str() { Some(c) if !c.is_empty() => format!("{given}. Does it follow: {c}"), _ => format!("{given}. What follows?") }
}
pub fn check(cx: &mut Cx, a: &[Expr]) -> R {
    let given: Vec<String> = items(&a[0]).iter().filter_map(|x| x.as_str().map(String::from)).collect();
    match plan(&given, a[1].as_str().unwrap_or("")) {
        Some(Plan::Kinds(g, end, terms)) => judge(cx, a, &g, end, &terms),
        Some(Plan::Cases(g, end, atoms)) => table(cx, a, &g, &end, &atoms),
        Some(Plan::Unsure(t)) => cx.refuse(No::Input, say!("“{t}” is said for two things: that none is, or only that not all are. Write “no ...” or “not all ...”", t)),
        Some(Plan::Stranger(t)) => cx.refuse(No::Input, say!("The conclusion speaks of “{t}”, and what is given does not. If the same is meant, say it in the same words", t)),
        None => cx.refuse(No::Input, "Sentences that can be checked look like these: All cats are mammals. No bird is a cat. Some cats are black. Socrates is a man. If it rains, the match is cancelled. Either it rains or it snows"),
    }
}
/// What was learned at school as "if ..., then ...", with the three sentences made from it.
pub fn family(cx: &mut Cx, a: &[Expr]) -> R {
    let one = |cx: &mut Cx, f: fn(&mut Cx, &[Expr]) -> R| -> R<Expr> { match f(cx, a)? { quod_area::Out::Done(e) if e.as_str().is_none() => Ok(text(crate::read::said(&e))), quod_area::Out::Done(e) => Ok(e), _ => cx.refuse(No::Unsupported, "This could not be turned round") } };
    let v = vec![("Converse", one(cx, crate::work::converse)?), ("Inverse", one(cx, crate::work::inverse)?), ("Contrapositive", one(cx, crate::work::contrapositive)?)];
    findings("RelatedConditionals", a, "The contrapositive says the same as the statement. The converse and the inverse say the same as each other, and need not be true where the statement is".into(), v)
}
/// "you may go out unless it rains", as a statement in letters with what each stands for
fn signs(t: &str) -> Option<(S, Atoms)> {
    if t.len() > 300 || t.contains(['.', '?', '=']) { return None }
    let mut atoms = Atoms::default();
    let s = atoms.read(&plain(t).to_lowercase())?;
    (atoms.key.len() > 1 && atoms.key.len() < 7).then_some((s, atoms))
}
pub fn sentence(t: &str) -> Option<Expr> {
    signs(t).map(|_| text(t.trim()))
}
pub fn is_sentence(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| signs(t).is_some())
}
/// `SentenceTable["you may go out unless it rains"]`
pub fn sentence_table(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((s, atoms)) = a[0].as_str().and_then(signs) else { return cx.refuse(No::Input, "This needs a sentence of two to six parts, joined by if, or, and, unless, only if") };
    let named: Vec<String> = (0..atoms.key.len()).map(|k| ((b'p' + k as u8) as char).to_string()).collect();
    cx.note(say!("{t}, where {w}", t = s.text(&named, false), w = named.iter().zip(&atoms.shown).map(|(n, t)| format!("{n} is “{t}”")).collect::<Vec<_>>().join(", ")));
    Ok(quod_area::Out::Eval(Expr::call("TruthTable", vec![s.expr(&named)])))
}
/// `(T or F) and (F -> T)`: nothing but values
pub fn values(t: &str) -> Option<Expr> {
    crate::stmt::settled(t).map(Expr::bool)
}
pub fn value(_: &mut Cx, a: &[Expr]) -> R {
    done(a[0].clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    /// v valid, n not, o the opposite, x impossible, ? what follows, - not read, ! refused
    fn say(t: &str) -> String {
        let Some(e) = spoken(t) else { return "-".into() };
        let a = e.args().to_vec();
        let given: Vec<String> = items(&a[0]).iter().filter_map(|x| x.as_str().map(String::from)).collect();
        match plan(&given, a[1].as_str().unwrap()).unwrap() {
            Plan::Kinds(g, Some(s), t) => { let w = World::of(&g, t.key.len()); if !w.can_be() { "x" } else if w.against(s).is_none() { "v" } else if w.against(opposite(s)).is_none() { "o" } else { "n" }.into() }
            Plan::Kinds(g, None, t) => follows(&g, &t).iter().map(|s| t.write(*s)).collect::<Vec<_>>().join("; "),
            Plan::Cases(g, c, t) => { let n = t.key.len(); let (g, c) = (g.iter().map(|s| rows(s, n)).collect::<Vec<_>>(), rows(&c, n)); if (0..1usize << n).all(|k| c[k] || !g.iter().all(|r| r[k])) { "v" } else if (0..1usize << n).all(|k| !c[k] || !g.iter().all(|r| r[k])) { "o" } else { "n" }.into() }
            _ => "!".into(),
        }
    }
    #[test]
    fn sentences() {
        for (q, a) in [
            ("All cats are mammals. All mammals are animals. Therefore all cats are animals.", "v"), ("All cats are mammals. All dogs are mammals. Therefore all cats are dogs.", "n"),
            ("Some dogs are brown. Some brown things are cats. So some dogs are cats. Valid?", "n"), ("No fish are mammals. All whales are mammals. Therefore no whale is a fish.", "v"),
            ("All men are mortal. Socrates is a man. Is Socrates mortal?", "v"), ("All men are mortal. Socrates is mortal. Therefore Socrates is a man.", "n"), ("All birds can fly. Tweety is a bird. Therefore Tweety can fly.", "v"), ("No birds can swim. Tweety is a bird. Can Tweety swim?", "o"),
            ("All roses are flowers. Some flowers fade quickly. Therefore some roses fade quickly.", "n"), ("All A are B. No B is C. What follows?", "No A are C"), ("All unicorns are white. All unicorns are horses. So some horses are white.", "n"),
            ("Only members are voters. Anna is a voter. Is Anna a member?", "v"), ("Not all birds are black. All ravens are birds. Therefore some ravens are not black.", "n"), ("Some A are B. No A are B. Therefore all A are C.", "!"), ("All cats are not dogs. Tom is a cat. Is Tom a dog?", "!"),
            ("If it rains, the match is cancelled. The match was cancelled. Therefore it rained.", "n"), ("If it rains, the match is cancelled. The match was not cancelled. Therefore it did not rain.", "v"), ("If I study then I pass. I did not study. So I will not pass.", "n"),
            ("Either the butler or the cook did it. The cook did not do it. So the butler did it.", "v"), ("If the alarm rings, Tom wakes up. Tom did not wake up. Did the alarm ring?", "o"), ("All squares are rectangles. All rectangles have four sides. Do all squares have four sides?", "v"), ("Is the argument \"p or q, not p, therefore q\" valid?", "-"), ("Tom or Anna did it. Tom did it. So Anna did not do it.", "n"), ("The light is on or off. The light is not on. Therefore the light is off.", "v"), ("It rains unless the sun shines. The sun does not shine. Therefore it rains.", "v"), ("You pass only if you study. You study. Therefore you pass.", "n"),
            ("I have 3 apples. So how many are there?", "-"), ("If x = 3, so what is 2x", "-"), ("The bus is late. So we walk.", "-"),
        ] { assert_eq!(say(q), a, "{q}") }
    }
    /// Signs are no words: what `stmt` reads is not read here as something shorter.
    #[test]
    fn no_sentence_in_signs() {
        for t in ["(p and q) -> r", "p and q", "(p or q) and not r", "p -> (q or r)", "not (p and q)", "if p then q", "ab + c'd", "p and (q -> r)", "!p or q", "p iff q and r", "x > 2 and x < 5", "p unless q", "(it rains or p) and q"] { assert!(sentence(t).is_none(), "{t}") }
        for t in ["you may go out unless it rains", "if it rains, the match is cancelled", "Tom or Anna did it"] { assert!(sentence(t).is_some(), "{t}") }
    }
    /// Every form of three sentences over three terms, against all collections of kinds of things.
    #[test]
    fn all_forms_against_all_worlds() {
        let of = |s: Says, w: u32| { let mut v = (0..8usize).filter(|k| w >> k & 1 == 1 && k >> s.a & 1 == 1).map(|k| k >> s.b & 1 == 1); match s.q { Q::All => v.all(|b| b), Q::No => v.all(|b| !b), Q::Some => v.any(|b| b), Q::SomeNot => v.any(|b| !b) } };
        let qs = [Q::All, Q::No, Q::Some, Q::SomeNot];
        let mut valid = 0;
        for p in qs { for q in qs { for r in qs { for fig in 0..4 {
            let s = |q, a, b| Says { q, a, b, one: false };
            // The four figures: S is 0, M is 1, P is 2
            let g = [if fig % 2 == 0 { s(p, 1, 2) } else { s(p, 2, 1) }, if fig < 2 { s(q, 0, 1) } else { s(q, 1, 0) }];
            let c = s(r, 0, 2);
            let truth = (0..256).all(|w| !g.iter().all(|x| of(*x, w)) || of(c, w));
            let world = World::of(&g, 3);
            assert_eq!(world.against(c).is_none(), truth);
            if let Some(v) = world.against(c) { let w = v.iter().fold(0, |w, t| w | 1 << t.1); assert!(g.iter().all(|x| of(*x, w)) && !of(c, w)) }
            valid += truth as u32;
        } } } }
        // Without the claim that there is something in every term 15 of the 256 are left
        assert_eq!(valid, 15);
    }
}
