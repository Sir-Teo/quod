//! Statements that rest on laws of nature. A law stands in the proof file as a supposition with its name, so the answer is
//! "follows from", never "proved". The laws stand in `laws.txt`.
use crate::logic::*;
use crate::sentence;
use crate::statement::*;
use crate::term::*;
use crate::ways::Prover;
use crate::write::{questions, Book, Example, Fact, Writer};
use crate::{accept, refute, with_conditions, with_numbers, File, Judged, Outcome};
use quod_expr::Expr;
use quod_num::Rat;
use std::sync::{Arc, OnceLock};

#[derive(Clone, Debug)]
pub struct Law {
    pub name: String,
    /// The name in the lines `.rests(...)`, and the letters in their order there
    pub short: String,
    pub letters: Vec<String>,
    pub called: Vec<String>,
    pub says: String,
    pub holds: String,
    pub kind: String,
    pub source: String,
    pub read_by: String,
    pub revision: u32,
}
/// Something that an answer rests on
#[derive(Clone, Debug)]
pub struct Given {
    /// law, definition, model, you said, condition
    pub kind: String,
    pub name: String,
    pub says: String,
    /// Where it holds, where it comes from, who has read our wording. Empty for what you said yourself
    pub more: String,
}
pub fn book() -> &'static [Law] {
    static BOOK: OnceLock<Vec<Law>> = OnceLock::new();
    BOOK.get_or_init(|| {
        let mut out: Vec<Law> = vec![];
        for l in include_str!("laws.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let (field, text) = (l[..10].trim(), l[10..].trim().to_string());
            if field == "law" { out.push(Law { name: text, short: String::new(), letters: vec![], called: vec![], says: String::new(), holds: String::new(), kind: String::new(), source: String::new(), read_by: String::new(), revision: 0 }); continue }
            let law = out.last_mut().expect("a law first");
            match field {
                "short" => law.short = text,
                "letters" => law.letters = text.split(' ').map(String::from).collect(),
                "called" => law.called = text.split(", ").map(String::from).collect(),
                "says" => law.says = text,
                "holds" => law.holds = text,
                "kind" => law.kind = text,
                "source" => law.source = text,
                "read by" => law.read_by = text,
                "revision" => law.revision = text.parse().expect("a number"),
                f => panic!("the book of laws has no field {f}"),
            }
        }
        out
    })
}
fn law(name: &str) -> &'static Law { book().iter().find(|l| l.name == name).unwrap_or_else(|| panic!("there is no law {name}")) }
pub fn short(n: &str) -> Option<&'static Law> { book().iter().find(|l| l.short == n) }
impl Law {
    pub fn claim(&self) -> Claim {
        let (a, b) = self.says.split_once(" = ").expect("an equation");
        let e = |t: &str| quod_expr::parse_math(t).expect("a formula");
        Claim::Rel(Rel::Eq, e(a), e(b))
    }
    pub fn given(&self) -> Given { Given { kind: self.kind.clone(), name: self.name.clone(), says: say_claim(&self.claim()), more: format!("Holds for: {}. Source: {}. Our wording was read by: {}.", self.holds, self.source, self.read_by) } }
}
fn say_claim(c: &Claim) -> String { c.say() }
fn you(says: &str) -> Given { Given { kind: "you said".into(), name: says.into(), says: String::new(), more: String::new() } }

/// What is supposed, and what is to follow from it
pub struct Problem {
    pub units: Vec<(&'static str, &'static str)>,
    pub given: Vec<(Term, Given)>,
    pub goal: Term,
    /// Numbers for which all of it holds
    pub values: Vec<(String, Term)>,
    /// Steps on the way, for long calculations
    pub hints: Vec<Term>,
}
const UNITS: [(&str, &str); 3] = [("kg", "unit: the kilogram"), ("metre", "unit: the metre"), ("sec", "unit: the second")];

impl Problem {
    /// The file, and what of the suppositions it needs
    pub fn follows(mut self, about: &str) -> Option<(Vec<Given>, File)> {
        let used = self.attempt(about, true)?.1;
        // A law that was not needed is not named. Conditions stay: the meaning may need them
        let mut k = 0;
        self.given.retain(|g| { k += 1; used[k - 1] || g.1.kind == "condition" });
        let (f, _) = self.attempt(about, false)?;
        Some((self.given.into_iter().map(|g| g.1).collect(), f?))
    }
    fn attempt(&self, about: &str, only_look: bool) -> Option<(Option<File>, Vec<bool>)> {
        let mut letters: Vec<Arc<str>> = self.units.iter().map(|u| u.0.into()).collect();
        for t in self.given.iter().map(|g| &g.0).chain([&self.goal]) { for n in t.letters() { if !letters.contains(&n) { letters.push(n); } } }
        let mut w = Writer::new(Book::shared(), letters.iter().map(|n| (n.clone(), "num".to_string())).collect())?;
        let units: Vec<Term> = self.units.iter().map(|u| pos(&name(u.0))).collect();
        let label = |g: &Given| { let t = if g.kind == "you said" { format!("you said: {}", g.name) } else { format!("{}: {}", g.kind, g.name) }; t.replace('≤', "<=").replace('≠', "!=").replace('²', "^2").replace('"', "'") };
        let all: Vec<(Term, String)> = units.iter().cloned().zip(self.units.iter().map(|u| u.1.to_string())).chain(self.given.iter().map(|g| (g.0.clone(), label(&g.1)))).collect();
        let mut notes = vec![];
        let facts: Vec<Fact> = all.iter().map(|(t, l)| w.labelled(t, l)).collect();
        let mut hints: Vec<Fact> = vec![];
        for (k, h) in self.hints.iter().chain([&self.goal]).enumerate() {
            // What speaks of nothing but the letters of this step and of the one before is tried first: with twenty facts at once the search is long
            let mut near = h.letters();
            if k > 0 { near.extend(self.hints[k - 1].letters()); }
            let close = |f: &&Fact| f.says.letters().iter().all(|x| near.contains(x));
            let mut found = None;
            for all in [false, true] {
                let mut p = Prover::new(&mut w);
                facts.iter().chain(&hints).filter(|f| all || close(f)).for_each(|f| p.know(f));
                found = p.solve(h);
                notes.append(&mut p.notes);
                if found.is_some() { break }
            }
            hints.push(found?);
        }
        let c = hints.pop()?;
        if only_look { let used = w.rests_on(&c, &facts[units.len()..]); return Some((None, used)) }
        // Everything is named in the result, also the units that only the meaning needs
        let c = facts.iter().rev().fold(c, |c, f| w.rule_im(&f.says, &c));
        let e = c.says.clone();
        let c = w.rule_mp(&c, &facts.iter().collect::<Vec<_>>());
        let means = match questions(&e).0 { Some(q) => Some(with_numbers(&mut w, &q, &mut |w, q| Prover::new(w).solve(q))?), None => None };
        let mut p = Prover::new(&mut w);
        facts[..units.len()].iter().for_each(|f| p.know(f));
        let values: Vec<(Arc<str>, Term)> = self.values.iter().filter(|v| all.iter().any(|a| a.0.has(&name(&v.0)))).map(|(x, t)| (x.as_str().into(), t.clone())).collect();
        let holds: Vec<Fact> = self.given.iter().map(|(t, _)| p.solve(&values.iter().fold(t.clone(), |t, (x, v)| t.put(x, v)))).collect::<Option<_>>()?;
        let example: Example = (holds, values);
        let f = accept(&w, about, &all, &letters, &c, means.as_ref(), None, Some(&example), notes)?;
        Some((Some(f), vec![]))
    }
}

// ---------- the sentences ----------
/// A size with its unit, as a number of base units and as a term; or a letter
struct Size { said: String, value: Option<Rat>, term: Term }
fn size(t: &str, want: &str) -> Option<Size> {
    let t = t.trim();
    if t.len() == 1 && t.starts_with(|c: char| c.is_ascii_alphabetic()) { return Some(Size { said: t.into(), value: None, term: name(t) }) }
    let k = t.find(|c: char| !(c.is_ascii_digit() || c == '.'))?;
    let n = quod_expr::parse_math(&t[..k]).ok()?.as_rat()?;
    let (kind, by) = match t[k..].trim() { "kg" => ("kg", Rat::one()), "g" => ("kg", Rat::frac(1, 1000)), "t" => ("kg", 1000.into()), "m/s" => ("m/s", Rat::one()), "km/h" => ("m/s", Rat::frac(5, 18)), "s" => ("s", Rat::one()), "m" => ("m", Rat::one()), "km" => ("m", 1000.into()), "J" => ("J", Rat::one()), "kJ" => ("J", 1000.into()), _ => return None };
    let v = &n * &by;
    Some(Size { said: t.into(), term: with_unit(&v, want), value: Some(v) }).filter(|_| kind == want)
}
fn with_unit(v: &Rat, unit: &str) -> Term {
    let (kg, m, s) = (name("kg"), name("metre"), name("sec"));
    let n = number(v.clone());
    match unit { "kg" => times(&n, &kg), "m" => times(&n, &m), "s" => times(&n, &s), "m/s" => times(&times(&n, &m), &inv(&s)), "m/s^2" => times(&times(&n, &m), &power(&inv(&s), &number(2))), "N" => times(&times(&times(&n, &kg), &m), &power(&inv(&s), &number(2))), _ => times(&times(&times(&n, &kg), &power(&m, &number(2))), &power(&inv(&s), &number(2))) }
}
/// The equation of a law as a term, with fractions of numbers as numbers
fn law_term(l: &Law) -> Option<Term> { as_term(&l.claim()) }
pub fn as_term(c: &Claim) -> Option<Term> {
    let mut letters: Vec<Letter> = vec![];
    for e in c.formulas() { for x in sentence::symbols(e) { if !letters.iter().any(|l| l.name == x) { letters.push(Letter { name: x, sort: Sort::Real }); } } }
    let t = Statement { there: false, letters, given: vec![], added: 0, claim: c.clone() }.lower(true)?.claim;
    Some([2, 3, 4].iter().fold(t, |t, k| t.swap(&inv(&number(*k)), &number(Rat::frac(1, *k)))))
}
/// The laws a sentence names, and what they are said to give
fn named(t: &str) -> Option<Result<(Vec<&'static Law>, String), String>> {
    let low = t.to_ascii_lowercase();
    let (head, rest) = low.starts_with("by ").then(|| t[3..].split_once(": "))??;
    let mut laws: Vec<&Law> = vec![];
    for p in head.split(" and ").flat_map(|p| p.split(", ")) {
        let p = p.trim().trim_start_matches("the ").to_ascii_lowercase().replace('’', "'");
        match book().iter().find(|l| l.name.to_ascii_lowercase() == p || l.called.iter().any(|c| c.trim_start_matches("the ") == p)) { Some(l) => laws.push(l), None => return Some(Err(p)) }
    }
    Some(Ok((laws, rest.trim().to_string())))
}

pub fn judge(text: &str) -> Option<Judged> {
    let t = text.trim().trim_end_matches(['.', '?', ' ']);
    let t = ["prove that ", "show that ", "is it true that "].iter().find_map(|w| t.get(..w.len()).filter(|p| p.eq_ignore_ascii_case(w)).map(|_| &t[w.len()..])).unwrap_or(t);
    let (laws, rest) = match named(t) {
        Some(Err(w)) => return Some(Judged { reading: String::new(), statement: None, asked: true, outcome: Outcome::Unread(w) }),
        Some(Ok(x)) => x,
        None => (vec![], t.to_string()),
    };
    let low = rest.to_ascii_lowercase();
    let mut j = match work(&rest).or_else(|| falling(&low)).or_else(|| stopping(&low)).or_else(|| twice(&low)) { Some(j) => j, None if laws.is_empty() => return None, None => formula(&laws, &rest).or_else(|| crate::known::judge(&rest))? };
    // "By friction: ..." must not stand above something that has nothing to do with friction
    if let Outcome::Follows(given, _) | Outcome::DoesNotFollow { given, .. } = &j.outcome {
        for l in laws.iter().filter(|l| given.iter().all(|g| g.name != l.name)) { j.reading += &format!(". Not needed for it: {}", l.name); }
    }
    Some(j)
}
fn judged(reading: String, outcome: Outcome) -> Option<Judged> { Some(Judged { reading, statement: None, asked: true, outcome }) }
fn is_not(is: String, said: String) -> String { format!("it is {is}, and not {said}") }
const FOUR: [&str; 4] = ["Newton's second law", "speed after a steady acceleration from rest", "way of a steady acceleration from rest", "work is force times way"];

/// `why has 2 kg at 3 m/s an energy of 9 J`: the mass, the speed and the energy
fn energy(t: &str) -> Option<(&str, &str, &str)> {
    let (t, why) = ["why has ", "why does ", "why is "].iter().find_map(|w| t.strip_prefix(w)).map_or((t, false), |r| (r, true));
    let t = ["the kinetic energy of ", "kinetic energy of ", "the energy of "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    let t = ["a body of ", "a body with ", "a mass of ", "a "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    let (m, r) = t.split_once(" at ")?;
    let (v, w) = [" has a kinetic energy of ", " have a kinetic energy of ", " has an energy of ", " have an energy of ", " has the kinetic energy ", " a kinetic energy of ", " an energy of ", " the kinetic energy ", " is ", " "].iter().find_map(|w| r.split_once(w).filter(|(v, _)| size(v, "m/s").is_some()))?;
    // "2 kg at 3 m/s 9 J" is no sentence, and "why is the kinetic energy of 2 kg at 3 m/s 9 J" is one
    (r.contains("energy") || r.contains(" is ") || why).then_some((m, v, w))
}
/// `work to bring 2 kg from rest to 3 m/s is 9 J`, or the energy of motion, which is that work
fn work(t: &str) -> Option<Judged> {
    let (m, v, w, of_body) = match t.trim_start_matches("the ").strip_prefix("work to bring ") {
        Some(r) => { let (m, r) = r.split_once(" from rest to ")?; let (v, w) = r.split_once(" is ")?; (m, v, w, false) }
        None => { let (m, v, w) = energy(t)?; size(w, "J")?; (m, v, w, true) }
    };
    let (m, v) = (size(m, "kg")?, size(v, "m/s")?);
    let reading = if of_body { format!("a body of {} at {} has the energy {w}: as much as the work of a steady force that brought it from rest to this speed", m.said, v.said) } else { format!("a steady force along the way brings {} from rest to {}; its work is {w}", m.said, v.said) };
    let laws: Vec<Given> = FOUR.iter().map(|n| law(n).given()).collect();
    let formula = m.value.is_none() && v.value.is_none();
    // Numbers in which it can be looked at: 2 kg and 3 m/s if nothing was said
    let (mm, vv) = (m.value.clone().unwrap_or(2.into()), v.value.clone().unwrap_or(3.into()));
    let right = &(&mm * &(&vv * &vv)) / &2.into();
    let (goal, claimed) = if formula {
        let e = quod_expr::parse_math(w).ok()?;
        let at = Values::from([(m.said.as_str().into(), mm.clone()), (v.said.as_str().into(), vv.clone())]);
        let t = as_term(&Claim::Rel(Rel::Eq, Expr::sym("W"), e.clone()))?;
        (t, value(&e, &at)?)
    } else { let j = size(w, "J")?; (eq(&name("W"), &j.term), j.value?) };
    let joule = |r: &Rat| format!("{} J", decimal(r));
    if claimed != right {
        // 578.7 kJ for 578.7037 kJ is rounded, not wrong
        let digits = w.split(' ').next().and_then(|n| n.split_once('.')).map_or(0, |n| n.1.len() as u32);
        let half = &Rat::frac(1, 2 * 10i64.pow(digits.min(9))) * &Rat::from(if w.ends_with("kJ") { 1000 } else { 1 });
        if !formula && (&claimed - &right).abs() <= half { return judged(reading, Outcome::CannotTell(format!("The laws give {}. {w} is this number rounded, and not exactly it.", joule(&right)))) }
        return judged(reading, Outcome::DoesNotFollow { given: laws, values: format!("{} = {} kg, {} = {} m/s", if formula { &m.said } else { "m" }, decimal(&mm), if formula { &v.said } else { "v" }, decimal(&vv)), says: is_not(joule(&right), joule(&claimed)) });
    }
    let mut given: Vec<(Term, Given)> = FOUR.iter().zip(laws).map(|(n, g)| Some((law_term(law(n))?, g))).collect::<Option<_>>()?;
    for (x, s) in [("m", &m), ("v", &v)] { if s.value.is_some() { given.push((eq(&name(x), &s.term), you(&s.said))); } }
    // 2 kg in 2 seconds, whatever the numbers are
    let (time, two) = (Rat::from(2), Rat::from(2));
    let a = &vv / &time;
    let s = &(&vv * &time) / &two;
    let f = &mm * &a;
    let mut values: Vec<(String, Term)> = [("m", &mm, "kg"), ("v", &vv, "m/s"), ("t", &time, "s"), ("a", &a, "m/s^2"), ("s", &s, "m"), ("F", &f, "N"), ("W", &right, "J")].iter().map(|(x, r, u)| (x.to_string(), with_unit(r, u))).collect();
    let units = if formula { vec![] } else { UNITS.to_vec() };
    if formula {
        if m.said != "m" || v.said != "v" { return None }
        values = [("m", &mm), ("v", &vv), ("t", &time), ("a", &a), ("s", &s), ("F", &f), ("W", &right)].iter().map(|(x, r)| (x.to_string(), number((*r).clone()))).collect();
    }
    let (given, mut f) = Problem { units, given, goal, values, hints: vec![] }.follows(&reading)?;
    f.notes = vec!["The work is the force times the way: W = F · s.".into(), "The force is the mass times the acceleration: put F = m · a into it. That gives W = m · a · s.".into(), "From rest the way is s = v · t/2 and the speed is v = a · t. Put s in: W = m · a · v · t/2, and a · t is v again. So W = m · v^2/2.".into()];
    if !formula { f.notes.push(format!("Put the numbers in: {} · {}^2/2 = {}, in joules.", decimal(&mm), decimal(&vv), decimal(&right))); }
    judged(reading, Outcome::Follows(given, f))
}
/// Whole numbers and short decimals as people write them
pub fn decimal(r: &Rat) -> String {
    let d = (0..5).map(|k| 10i64.pow(k)).find(|d| (r * &Rat::from(*d)).is_int());
    match d { Some(1) => r.to_string(), None => { let n = (&(r * &10_000.into()) + &Rat::frac(1, 2)).floor(); format!("about {}", decimal(&Rat::new(n, 10_000.into()))) } Some(d) => { let n = (r * &Rat::from(d)).to_string(); let k = d.to_string().len() - 1; let (s, n) = n.strip_prefix('-').map_or(("", n.as_str()), |n| ("-", n)); let n = format!("{n:0>w$}", w = k + 1); format!("{s}{}.{}", &n[..n.len() - k], &n[n.len() - k..]) } }
}
/// `the acceleration of a falling body is g, whatever its mass`
fn falling(t: &str) -> Option<Judged> {
    let r = t.trim_start_matches("the ").strip_prefix("acceleration of a falling body is ")?;
    let e = quod_expr::parse_math(r.split(',').next()?).ok()?;
    let reading = format!("a body falls and nothing but its weight acts on it; its acceleration is {}", crate::statement::say(&e));
    let laws = [law("Newton's second law"), law("weight is mass times g")];
    let given = vec![laws[0].claim(), laws[1].claim(), mass()];
    let labels = laws.iter().map(|l| l.given()).chain([has_mass()]).collect();
    supposed(reading, given, labels, Claim::Rel(Rel::Eq, Expr::sym("a"), e))
}
fn mass() -> Claim { Claim::Rel(Rel::Gt, Expr::sym("m"), 0.into()) }
fn has_mass() -> Given { Given { kind: "condition".into(), name: "the body has a mass".into(), says: "m > 0".into(), more: String::new() } }
/// `v is 3 m/s` and `K = 9 J` as numbers of the units metre, kilogram and second. The letter says which unit can stand there:
/// in `F = 3 m` the m is a mass
fn without_units(t: &str) -> (String, bool) {
    let mut any = false;
    let mut words: Vec<String> = t.split(' ').map(String::from).collect();
    for k in 1..words.len().saturating_sub(2) {
        if !["is", "="].contains(&words[k].as_str()) { continue }
        let (unit, end) = { let u = words[k + 2].as_str(); let c = u.trim_end_matches([',', '.']); (c.to_string(), u[c.len()..].to_string()) };
        let want = match words[k - 1].trim_start_matches('(') { "m" => "kg", "v" | "u" => "m/s", "t" => "s", "s" | "h" => "m", "K" | "W" => "J", _ => continue };
        let known = size(&format!("{} {unit}", words[k + 1]), want);
        let followed = words.get(k + 3).is_none_or(|w| ["and", "then"].contains(&w.as_str())) || !end.is_empty();
        if let Some(v) = known.filter(|_| followed).and_then(|s| s.value) { any = true; words[k] = "=".into(); words[k + 1] = v.to_string(); words[k + 2] = end; }
    }
    (words.join(" ").replace(" ,", ","), any)
}
/// `by Newton's second law: a = F/m`
fn formula(laws: &[&Law], t: &str) -> Option<Judged> {
    // In I = U/R the I is the current; the law calls it J, because I is the imaginary unit for the reader of formulas
    let t = if laws.iter().any(|l| l.letters.iter().any(|x| x == "J")) { t.split(' ').map(|w| if w == "I" { "J" } else { w }).collect::<Vec<_>>().join(" ") } else { t.to_string() };
    let (t, in_si) = without_units(&t);
    let s = match sentence::read(&t) { Some(sentence::Reading::Claim(s, _)) => s, Some(sentence::Reading::Unread(w, _)) => return judged(String::new(), Outcome::Unread(w)), _ => return None };
    if s.letters.iter().any(|l| l.sort != Sort::Real) { return None }
    let mut given: Vec<Claim> = laws.iter().map(|l| l.claim()).chain(s.given.iter().cloned()).collect();
    let mut labels: Vec<Given> = laws.iter().map(|l| l.given()).chain(s.given.iter().map(|g| you(&g.say()))).collect();
    if given.iter().any(|c| c.formulas().iter().any(|e| sentence::symbols(e).iter().any(|x| **x == *"m"))) && !given.contains(&mass()) {
        given.push(mass());
        labels.push(has_mass());
    }
    let when = if s.given.is_empty() { String::new() } else { format!("if {}, then ", conditions(&s.given)) };
    let in_si = if in_si { ". Numbers in metres, kilograms and seconds" } else { "" };
    supposed(format!("from {}: {when}{}{in_si}", laws.iter().map(|l| l.name.as_str()).collect::<Vec<_>>().join(" and "), s.claim.say()), given, labels, s.claim)
}
/// Conditions with names, without units
fn supposed(reading: String, given: Vec<Claim>, mut labels: Vec<Given>, claim: Claim) -> Option<Judged> {
    let mut letters: Vec<Letter> = vec![];
    for c in given.iter().chain([&claim]) { for e in c.formulas() { for x in sentence::symbols(e) { if !letters.iter().any(|l| l.name == x) { letters.push(Letter { name: x, sort: Sort::Real }); } } } }
    let s = Statement { there: false, letters, given, added: 0, claim };
    let mut found = refute::search(&s);
    // Values that were given in numbers fit no list of small numbers; the equations say what goes with them
    if found.found.is_none() && found.fits.is_none() {
        let all = crate::rests::fitting(&s);
        found.found = all.iter().find(|v| s.claim.holds(v) == Some(false)).cloned();
        found.fits = all.into_iter().next();
    }
    if let Some(v) = found.found {
        let says = crate::sides(&s.claim, &v).map_or("it does not hold".to_string(), |(l, r)| format!("{}the left side is {} and the right side is {}", crate::broken(&s.claim, &v).map_or(String::new(), |c| format!("in {} ", c.say())), decimal(&l), decimal(&r)));
        return judged(reading, Outcome::DoesNotFollow { given: labels, values: v.iter().map(|(x, r)| format!("{x} = {}", decimal(r))).collect::<Vec<_>>().join(", "), says });
    }
    let s = with_conditions(s);
    for c in s.given[..s.added].iter().rev() { labels.insert(0, Given { kind: "condition".into(), name: "every division has a value".into(), says: c.say(), more: String::new() }); }
    let values: Vec<(String, Term)> = found.fits?.iter().map(|(x, r)| (x.to_string(), number(r.clone()))).collect();
    let l = s.lower(true)?;
    let real = s.all_claims().any(|c| *c != mass() && matches!(c, Claim::Rel(r, ..) if !matches!(r, Rel::Eq | Rel::Ne)));
    let mut all: Vec<(Term, Given)> = l.given.iter().cloned().zip(labels).collect();
    if real { for x in &s.letters { all.insert(0, (crate::logic::real(&name(&x.name)), Given { kind: "condition".into(), name: format!("{} is a real number", x.name), says: String::new(), more: String::new() })); } }
    let plain = |t: &Term| if *t == lt(&number(0), &name("m")) { pos(&name("m")) } else { [2, 3, 4].iter().fold(t.clone(), |t, k| t.swap(&inv(&number(*k)), &number(Rat::frac(1, *k)))) };
    let all = all.into_iter().map(|(t, g)| (plain(&t), g)).collect();
    let hints = if s.given.contains(&mass()) { vec![not(&zero(&name("m")))] } else { vec![] };
    match (Problem { units: vec![], given: all, goal: plain(&l.claim), values, hints }).follows(&reading) {
        Some((given, f)) => judged(reading, Outcome::Follows(given, f)),
        None => judged(reading, Outcome::CannotTell("I found neither a way from these laws to it nor numbers that fit the laws and contradict it.".into())),
    }
}
/// `stopping from 100 km/h with friction 0.6 to 0.8, reaction 0.8 s to 1.2 s takes between 71.2 m and 99.3 m`
fn stopping(t: &str) -> Option<Judged> {
    let (v, r) = t.strip_prefix("stopping from ")?.split_once(" with friction ")?;
    let (mu, r) = r.split_once(", reaction ").or(r.split_once(" and reaction "))?;
    let (tr, d) = r.split_once(" takes ")?;
    let v = size(v, "m/s")?;
    let vv = v.value.clone()?;
    let pair = |t: &str, f: &dyn Fn(&str) -> Option<Rat>| -> Option<(Rat, Rat)> { match t.split_once(" to ").or(t.strip_prefix("between ").unwrap_or(t).split_once(" and ")) { Some((a, b)) => Some((f(a)?, f(b)?)), None => { let x = f(t)?; Some((x.clone(), x)) } } };
    let plain = |t: &str| quod_expr::parse_math(t).ok()?.as_rat();
    // The unit may stand once: 0.8 to 1.2 s
    let unit = |u: &'static str| move |t: &str| size(t, u).or_else(|| size(&format!("{t} {u}"), u))?.value;
    let (mu, tr, d) = (pair(mu, &plain)?, pair(tr, &unit("s"))?, pair(d, &unit("m"))?);
    let g = (Rat::frac(244, 25), Rat::frac(246, 25));
    if !(mu.0 > Rat::zero() && mu.0 <= mu.1 && tr.0 >= Rat::zero() && tr.0 <= tr.1 && vv > Rat::zero()) { return None }
    let half = &(&vv * &vv) / &2.into();
    let way = |mu: &Rat, g: &Rat, tr: &Rat| &(&vv * tr) + &(&half / &(mu * g));
    let (least, most) = (way(&mu.1, &g.1, &tr.0), way(&mu.0, &g.0, &tr.1));
    let q = |r: &Rat| decimal(r);
    let reading = format!("a car goes at {} on a level road; the driver reacts after {} s to {} s, and then the wheels slide with a friction number of {} to {}; the whole way is between {} m and {} m. All in metres and seconds", v.said, q(&tr.0), q(&tr.1), q(&mu.0), q(&mu.1), q(&d.0), q(&d.1));
    let names = ["sliding friction on a level road", "Newton's second law", "speed after a steady acceleration from rest", "way of a steady acceleration from rest", "steady motion"];
    let laws: Vec<Given> = names.iter().map(|n| law(n).given()).collect();
    if d.0 > least || d.1 < most {
        let low = d.0 > least;
        let (mu, g, tr, x) = if low { (&mu.1, &g.1, &tr.0, &least) } else { (&mu.0, &g.0, &tr.1, &most) };
        let one = |r: &Rat| { let n = (&(r * &10.into()) + &Rat::frac(1, 2)).floor(); decimal(&Rat::new(n, 10.into())) };
        return judged(reading, Outcome::DoesNotFollow { given: laws, values: format!("friction number {}, g = {} m/s², reaction {} s", q(mu), q(g), q(tr)), says: is_not(format!("about {} m", one(x)), format!("{} {} m", if low { "at least" } else { "at most" }, q(if low { &d.0 } else { &d.1 }))) });
    }
    // Letters: r the way of the reaction, s the way of braking, d both
    let (n, l) = (name, |r: &Rat| number(r.clone()));
    let laws_as = [eq(&n("F"), &times(&times(&n("mu"), &n("m")), &n("g"))), eq(&n("F"), &times(&n("m"), &n("a"))), eq(&n("v"), &times(&n("a"), &n("t"))), eq(&n("s"), &times(&times(&number(Rat::frac(1, 2)), &n("v")), &n("t"))), eq(&n("r"), &times(&n("v"), &n("h")))];
    let mut given: Vec<(Term, Given)> = ["v", "mu", "h", "g", "m", "a", "t", "r", "s"].iter().map(|x| (real(&n(x)), Given { kind: "condition".into(), name: format!("{x} is a real number"), says: String::new(), more: String::new() })).collect();
    given.push((not(&zero(&n("m"))), Given { kind: "condition".into(), name: "the car has a mass".into(), says: "m ≠ 0".into(), more: String::new() }));
    given.extend(laws_as.into_iter().zip(laws));
    given.push((eq(&n("v"), &l(&vv)), you(&format!("{}, that is {} m/s", v.said, vv))));
    for (x, r, what) in [("mu", &mu, "friction"), ("h", &tr, "reaction in seconds"), ("g", &g, "")] {
        for (t, r, w) in [(le(&l(&r.0), &n(x)), &r.0, "at least"), (le(&n(x), &l(&r.1)), &r.1, "at most")] {
            given.push((t, if x == "g" { Given { kind: "figure".into(), name: format!("g is {w} {} m/s^2 on the ground", q(r)), says: String::new(), more: "Normal gravity goes from 9.780 at the equator to 9.832 at the poles; these limits are a little wider.".into() } } else { you(&format!("{what} {w} {}", q(r))) }));
        }
    }
    let goal = and(&le(&l(&d.0), &plus(&n("r"), &n("s"))), &le(&plus(&n("r"), &n("s")), &l(&d.1)));
    // a = mu g lies between two numbers, then s does, then the whole way
    let (a0, a1) = (&mu.0 * &g.0, &mu.1 * &g.1);
    let (s0, s1) = (&half / &a1, &half / &a0);
    let hints = vec![eq(&n("a"), &times(&n("mu"), &n("g"))), le(&l(&a0), &n("a")), le(&n("a"), &l(&a1)), eq(&times(&n("a"), &n("s")), &l(&half)), le(&n("s"), &l(&s1)), le(&l(&s0), &n("s"))];
    let (m0, m1, m2) = (mu.0.clone(), tr.0.clone(), g.0.clone());
    let a = &m0 * &m2;
    let time = &vv / &a;
    let values = [("v", vv.clone()), ("mu", m0), ("h", m1.clone()), ("g", m2), ("m", 1000.into()), ("a", a.clone()), ("t", time.clone()), ("s", &(&vv * &time) / &2.into()), ("F", &a * &1000.into()), ("r", &vv * &m1)].into_iter().map(|(x, r)| (x.to_string(), number(r))).collect();
    let (given, f) = Problem { units: vec![], given, goal, values, hints }.follows(&reading)?;
    judged(reading, Outcome::Follows(given, f))
}
/// `twice the speed needs twice the way`, `twice the speed means twice the energy`: of a body, before and after
fn twice(t: &str) -> Option<Judged> {
    let times_of = |w: &str| Some(match w.trim() { "the same" | "" => 1, "twice" | "two times" | "double" => 2, "three times" | "triple" => 3, "four times" => 4, "five times" => 5, "nine times" => 9, w => w.strip_suffix(" times")?.parse().ok()? });
    let (a, b) = [" the speed needs ", " the speed means ", " the speed gives ", " the speed has ", " the speed is ", " the speed takes "].iter().find_map(|w| t.split_once(w))?;
    let (b, moves) = match b.strip_suffix(" the way").or(b.strip_suffix(" way")).or(b.strip_suffix(" the braking distance")) { Some(b) => (b, false), None => ([" the kinetic energy", " the energy of motion", " the energy", " kinetic energy", " energy"].iter().find_map(|w| b.strip_suffix(w))?, true) };
    let (n, k): (i64, i64) = (times_of(a)?, times_of(b)?);
    if !(1..=1000).contains(&n) { return None }
    let reading = if moves { format!("a body at {n} times the speed has {k} times the energy of motion, as much as the work of a steady force that brought it from rest to this speed") } else { format!("braking as hard as before, from {n} times the speed, takes {k} times the way") };
    let names = if moves { &FOUR[..] } else { &FOUR[1..3] };
    if k != n * n {
        let (one, values) = if moves { ("J", format!("a body of 4 kg: 2 J at 1 m/s, and {} J at {n} m/s", 2 * n * n)) } else { ("m", format!("braking with 1 m/s²: 2 m from 2 m/s, and {} m from {} m/s", 2 * n * n, 2 * n)) };
        return judged(reading, Outcome::DoesNotFollow { given: names.iter().map(|n| law(n).given()).collect(), values, says: is_not(format!("{} {one}", 2 * n * n), format!("{} {one}", 2 * k)) });
    }
    let x = |a: &str| name(a);
    // The same body and the same acceleration a, once with the speed v and once with w
    let both = |v: &str, t: &str, s: &str, e: &str| {
        let mut l = vec![eq(&x("F"), &times(&x("m"), &x("a"))), eq(&x(v), &times(&x("a"), &x(t))), eq(&x(s), &times(&times(&number(Rat::frac(1, 2)), &x(v)), &x(t))), eq(&x(e), &times(&x("F"), &x(s)))];
        if !moves { l = l[1..3].to_vec(); }
        l
    };
    let what = if moves { "it is brought to the speed at all" } else { "it brakes at all" };
    let mut given = vec![(not(&zero(&x("a"))), Given { kind: "condition".into(), name: what.into(), says: "a ≠ 0".into(), more: String::new() })];
    // The force is the same both times, so its law stands there once
    given.extend(both("v", "t", "s", "D").into_iter().zip(names.iter().map(|n| law(n).given())));
    given.extend(both("w", "h", "r", "E").into_iter().zip(names.iter().map(|n| law(n).given())).skip(usize::from(moves)));
    given.push((eq(&x("w"), &times(&number(n), &x("v"))), you(&format!("{n} times the speed"))));
    let mut values: Vec<(&str, i64)> = vec![("a", 1), ("v", 2), ("t", 2), ("s", 2), ("w", 2 * n), ("h", 2 * n), ("r", 2 * n * n)];
    if moves { values.extend([("m", 1), ("F", 1), ("D", 2), ("E", 2 * n * n)]); }
    let (to, from) = if moves { ("E", "D") } else { ("r", "s") };
    let hints = if moves { vec![eq(&x("r"), &times(&number(k), &x("s")))] } else { vec![] };
    let (given, f) = Problem { units: vec![], given, goal: eq(&x(to), &times(&number(k), &x(from))), values: values.into_iter().map(|(a, b)| (a.to_string(), number(b))).collect(), hints }.follows(&reading)?;
    judged(reading, Outcome::Follows(given, f))
}
/// People and land of a country by two sources each: the number, and who says so
pub struct Country { pub name: String, pub people: [(Rat, String); 2], pub land: [(Rat, String); 2] }
/// Are there more people on a square kilometre of a than of b? Of the two sources for each figure the least favourable one is taken
pub fn denser(a: &Country, b: &Country) -> Option<Judged> {
    let least = |v: &[(Rat, String); 2]| if v[0].0 <= v[1].0 { v[0].0.clone() } else { v[1].0.clone() };
    let most = |v: &[(Rat, String); 2]| if v[0].0 >= v[1].0 { v[0].0.clone() } else { v[1].0.clone() };
    let ((p, l), (q, m)) = ((least(&a.people), most(&a.land)), (most(&b.people), least(&b.land)));
    if [&p, &l, &q, &m].iter().any(|r| **r <= Rat::zero()) { return None }
    let reading = format!("the people of {} divided by its square kilometres are more than those of {}", a.name, b.name);
    let whole = |r: &Rat| (r + &Rat::frac(1, 2)).floor();
    let says = |v: &[(Rat, String); 2]| format!("{} by {}; {} by {}", v[0].0, v[0].1, v[1].0, v[1].1);
    let figure = |name: String, v: &[(Rat, String); 2]| Given { kind: "figure".into(), name, says: String::new(), more: says(v) };
    let labels = [figure(format!("{} has at least {p} people", a.name), &a.people), figure(format!("{} has at most {l} km^2", a.name), &a.land), figure(format!("{} has at most {q} people", b.name), &b.people), figure(format!("{} has at least {m} km^2", b.name), &b.land)];
    let (x, y) = (&p / &l, &q / &m);
    if x <= y {
        let (high, low) = (&most(&a.people) / &least(&a.land), &least(&b.people) / &most(&b.land));
        let given = labels.into_iter().map(|g| Given { name: g.name.replace(" at least", "").replace(" at most", ""), ..g }).collect();
        return judged(reading, if high <= low {
            Outcome::DoesNotFollow { given, values: "the sources that speak most for it".into(), says: is_not(format!("{} people per km² in {} against {} in {}", whole(&high), a.name, whole(&low), b.name), "more".into()) }
        } else { Outcome::CannotTell(format!("The sources differ by more than the two countries do: {} to {} people per km² in {}, {} to {} in {}.", whole(&x), whole(&high), a.name, whole(&low), whole(&y), b.name)) });
    }
    // A short number between the two
    let c = (0..6).map(|k| Rat::from(10i64.pow(k))).map(|d| &Rat::new((&(&(&x + &y) / &2.into()) * &d).floor(), 1.into()) / &d).find(|c| *c > y && *c < x)?;
    let (n, k) = (name, |r: &Rat| number(r.clone()));
    let bounds = [le(&k(&p), &n("P")), le(&n("A"), &k(&l)), le(&n("Q"), &k(&q)), le(&k(&m), &n("B"))];
    let one = |x: &str, what: &str| (real(&n(x)), Given { kind: "condition".into(), name: format!("{what} is a real number"), says: String::new(), more: String::new() });
    let mut given = vec![one("d", "d"), one("e", "e"), one("P", "P"), one("Q", "Q"), one("B", "B")];
    given.push((pos(&n("A")), Given { kind: "condition".into(), name: format!("{} has land", a.name), says: String::new(), more: String::new() }));
    given.extend(bounds.into_iter().zip(labels));
    for (d, a, p, c) in [("d", "A", "P", a), ("e", "B", "Q", b)] { given.push((eq(&n(p), &times(&n(d), &n(a))), Given { kind: "definition".into(), name: format!("people for each km^2 of {}", c.name), says: format!("{p} = {d}*{a}"), more: String::new() })); }
    let c = k(&c);
    let hints = vec![lt(&times(&c, &n("A")), &n("P")), lt(&times(&c, &n("A")), &times(&n("d"), &n("A"))), lt(&c, &n("d")), pos(&n("B")), lt(&n("Q"), &times(&c, &n("B"))), lt(&times(&n("e"), &n("B")), &times(&c, &n("B"))), lt(&n("e"), &c)];
    let values = [("d", x.clone()), ("e", y.clone()), ("P", p), ("A", l), ("Q", q), ("B", m)].into_iter().map(|(x, r)| (x.to_string(), number(r))).collect();
    let (given, f) = Problem { units: vec![], given, goal: lt(&n("e"), &n("d")), values, hints }.follows(&reading)?;
    judged(format!("{reading}: at least {} against at most {} on a square kilometre", x.floor(), -(-y).floor()), Outcome::Follows(given, f))
}
