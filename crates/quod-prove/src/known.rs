//! Sentences that people know by heart, such as "the diagonals of a rectangle are equally long". The table `known.txt` says what
//! each of them means in letters; whether it is right is worked out like that of any other statement. And three forms of sentence
//! for which no table is long enough: how one size changes with another, equations that have a solution or none, and
//! triangles by their sides.
use crate::laws::Given;
use crate::rests::rests;
use crate::sentence::{self, symbols, Reading};
use crate::statement::*;
use crate::{geometry::to_show, laws, Judged, Outcome};
use quod_expr::Expr;
use quod_num::{Int, Rat};
use std::sync::{Arc, OnceLock};

#[derive(Default)]
struct Entry {
    called: Vec<Vec<String>>,
    /// What may stand in a gap, if it is no formula
    gaps: Vec<(String, String)>,
    says: String,
    letters: String,
    proved: Vec<String>,
    laws: Option<String>,
    wrong: Option<(String, String)>,
    notes: Vec<String>,
}
fn book() -> &'static [Entry] {
    static BOOK: OnceLock<Vec<Entry>> = OnceLock::new();
    BOOK.get_or_init(|| {
        include_str!("known.txt").split("\n\n").map(|part| {
            let mut e = Entry::default();
            for l in part.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
                let (field, text) = (l[..10].trim(), l[10..].trim().to_string());
                match field {
                    "called" => ways(&text, &mut e.called),
                    "where" => { let (g, what) = text.split_once(' ').expect("a gap and what it is"); e.gaps.push((g.into(), what.into())); }
                    "says" => e.says = text,
                    "letters" => e.letters = text,
                    "proved" => e.proved.push(text),
                    "laws" => e.laws = Some(text),
                    "wrong" => e.wrong = text.split_once(" ; ").map(|(a, b)| (a.trim().into(), b.trim().into())),
                    "note" => e.notes.push(text),
                    f => panic!("the table of known sentences has no field {f}"),
                }
            }
            e
        }).filter(|e| !e.called.is_empty()).collect()
    })
}
/// `(is|equals) x` is two sentences
fn ways(t: &str, out: &mut Vec<Vec<String>>) {
    let open = t.char_indices().find(|(k, c)| *c == '(' && t[*k..].find(')').is_some_and(|e| t[*k..k + e].contains('|'))).map(|x| x.0);
    let Some(k) = open else { out.push(t.split_whitespace().map(String::from).collect()); return };
    let end = k + t[k..].find(')').expect("it was seen");
    for w in t[k + 1..end].split('|') { ways(&format!("{}{w}{}", &t[..k], &t[end + 1..]), out); }
}
const SMALL: [&str; 8] = ["the", "a", "an", "any", "every", "all", "always", "each"];
type Gaps = Vec<(String, String)>;
/// Does the text fit the words? Small words may stand anywhere, and what stands in the gaps is given back
fn fits(p: &[String], t: &[&str], gaps: &mut Gaps) -> bool {
    let small = |w: &str| SMALL.contains(&&*w.to_ascii_lowercase());
    let Some((w, rest)) = p.split_first() else { return t.iter().all(|w| small(w)) };
    if w.starts_with('{') {
        // The longest first: the last letter of `sqrt(2) a` is no small word
        for n in (1..=t.len()).rev() {
            let is = t[..n].join(" ");
            if gaps.iter().any(|g| g.0 == *w && g.1 != is) { continue }
            gaps.push((w.clone(), is));
            if fits(rest, &t[n..], gaps) { return true }
            gaps.pop();
        }
        return false;
    }
    let Some(first) = t.first() else { return false };
    let same = if w.len() == 1 { first == w } else { first.trim_end_matches(',').eq_ignore_ascii_case(w) };
    same && fits(rest, &t[1..], gaps) || small(first) && fits(p, &t[1..], gaps)
}
/// `sqrt(3)/4 a^2` with a sign for the space: what stands behind it is a factor and does not go below the line
fn joined(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    let mut out = String::new();
    for (k, x) in c.iter().enumerate() {
        if *x != ' ' { out.push(*x); continue }
        let (before, after) = (out.chars().last(), c.get(k + 1));
        if before.is_some_and(|b| b.is_alphanumeric() || b == ')') && after.is_some_and(|a| a.is_alphanumeric() || *a == '(') { out.push('*'); }
    }
    out
}
/// The current is J here: I is the imaginary unit for the reader of formulas
pub(crate) fn current(e: &Expr) -> Expr { e.rebuild(&|_| false, &mut |t| if t.is_sym("I") { Expr::sym("J") } else { t }) }
fn formula(t: &str) -> Option<Expr> {
    let word = |w: &str| { let w = w.trim_start_matches(|c: char| c.is_ascii_digit()); w.len() > 2 && w != "sqrt" || w.len() == 2 && w.chars().all(char::is_alphabetic) && w != "pi" };
    if t.split(|c: char| !c.is_alphanumeric()).any(word) || t.contains(['=', '<', '>', ',']) { return None }
    quod_expr::parse_math(t).ok()
}
/// `twice`, `half`, `four times`: how many times as much
pub(crate) fn times_as_much(t: &str) -> Option<Rat> {
    let t = t.split_whitespace().filter(|w| !SMALL.contains(w)).collect::<Vec<_>>().join(" ").to_ascii_lowercase();
    const NUMBERS: [(&str, i64); 9] = [("two", 2), ("three", 3), ("four", 4), ("five", 5), ("six", 6), ("eight", 8), ("nine", 9), ("ten", 10), ("sixteen", 16)];
    Some(match &*t {
        "twice" | "double" => 2.into(), "triple" | "thrice" => 3.into(), "same" => 1.into(), "half" | "half of" => Rat::frac(1, 2), "third" | "third of" => Rat::frac(1, 3), "quarter" | "quarter of" => Rat::frac(1, 4),
        t => {
            let n = t.strip_suffix(" times")?;
            NUMBERS.iter().find(|x| x.0 == n).map(|x| x.1.into()).or_else(|| quod_expr::parse_math(n).ok()?.as_rat()).filter(|r| *r > Rat::zero() && *r <= Rat::from(1000))?
        }
    })
}
fn judged(reading: String, outcome: Outcome) -> Option<Judged> { Some(Judged { reading, statement: None, asked: true, outcome }) }

/// One of these words stands in every sentence of the table. Every question comes by here, and the table is long: whoever asks
/// for none of it does not read it, and in the browser it is no part of the first download.
const KEYS: &str = " range resistors sides length faster divisible hypotenuse diagonals end diagonal n ends side body inelastic resistor then add farthest flag distances its ";
fn speaks(w: &str) -> bool { KEYS.contains(&format!(" {} ", w.trim_end_matches(',').to_ascii_lowercase())) }
pub fn judge(text: &str) -> Option<Judged> {
    // Every question of the program comes by here
    if text.len() > 200 { return None }
    let t = to_show(text);
    let words: Vec<&str> = t.split_whitespace().collect();
    if words.len() < 3 { return None }
    for e in if words.iter().any(|w| speaks(w)) { book() } else { &[] } {
        for p in &e.called {
            let mut gaps = vec![];
            if fits(p, &words, &mut gaps) { if let Some(j) = e.judge(&gaps) { return Some(j) } }
        }
    }
    sides(t).or_else(|| scaled(t)).or_else(|| solutions(t)).or_else(|| triangle(&words))
}
impl Entry {
    fn judge(&self, found: &Gaps) -> Option<Judged> {
        let mut gaps: Gaps = vec![];
        let mut lengths = vec![];
        let mut mine: Vec<Arc<str>> = vec![];
        for (g, t) in found {
            if gaps.iter().any(|x| x.0 == *g) { continue }
            let whole = |t: &str| t.parse::<i64>().ok().filter(|n| (0..10_000).contains(n));
            let t = match (&**g, self.gaps.iter().find(|x| x.0 == *g).map(|x| &*x.1)) {
                (_, Some("0 to 9")) => whole(t).filter(|n| *n < 10)?.to_string(),
                (_, Some("times")) => times_as_much(t)?.to_string(),
                (_, Some(is)) => { if t.replace(' ', "") != is.replace(' ', "") { return None } t.clone() }
                ("{s}" | "{t}", _) => {
                    let e = formula(t)?;
                    if let Some(x) = e.as_sym() { mine.push(x.name().into()); lengths.push(t.clone()); } else if !e.as_rat().is_some_and(|r| r > Rat::zero()) { return None }
                    t.clone()
                }
                // The lines of the laws are read as the language of the program: Sqrt[2 g h]
                ("{x}", _) => { let e = formula(&joined(t))?; if self.laws.is_some() { current(&e).to_string() } else { joined(t) } }
                _ => whole(t).filter(|n| *n > 0)?.to_string(),
            };
            gaps.push((g.clone(), t));
        }
        // What is put in speaks of the letters that are there, and of no others
        if let Some(l) = &self.laws { mine.extend(l.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() == 1).map(Arc::from)); }
        if self.proved[0].contains("a_n") { mine.push("n".into()); }
        if let Some(x) = gaps.iter().find(|g| g.0 == "{x}") { if symbols(&current(&if self.laws.is_some() { quod_expr::parse(&x.1).ok()? } else { formula(&x.1)? })).iter().any(|s| !mine.contains(s) && **s != *"pi") { return None } }
        let put = |t: &str| gaps.iter().fold(t.to_string(), |t, (g, x)| {
            let bare = x.chars().all(char::is_alphanumeric);
            let t = t.replace("{x:n+3}", &format!("({})", x.replace('n', "(n + 3)")));
            t.replace(g, &if bare { x.clone() } else { format!("({x})") })
        });
        let plain = |t: &str| gaps.iter().fold(t.to_string(), |t, (g, x)| t.replace(g, &if g == "{x}" { (if self.laws.is_some() { quod_expr::parse(x).ok() } else { formula(x) }).map_or(x.clone(), |e| say(&e)) } else { x.clone() }));
        let head = format!("{}. With letters: {}", plain(&self.says), plain(&self.letters));
        let notes = self.notes.iter().map(|n| plain(n));
        if let Some(l) = &self.laws { return self.by_laws(l, &head, &put, notes.collect()) }
        let when = if lengths.is_empty() { String::new() } else { format!("if {} then ", lengths.iter().map(|x| format!("{x} > 0")).collect::<Vec<_>>().join(" and ")) };
        let mut j = crate::judge(&format!("{when}{}", put(&self.proved[0])))?;
        if let Outcome::Proved(f) | Outcome::TrueIf(_, f) | Outcome::Refuted(_, f) = &mut j.outcome {
            let first = std::mem::take(&mut f.notes);
            f.notes = [format!("In letters: {}.", plain(&self.letters))].into_iter().chain(notes).chain(first).chain(["The file speaks of the letters only: that they say the same as the sentence is for you to see.".to_string()]).collect();
        } else if matches!(j.outcome, Outcome::Unread(_) | Outcome::AskedBack(..) | Outcome::Said(_)) { return None }
        Some(Judged { reading: format!("{head}: {}", j.reading), asked: true, ..j })
    }
    fn by_laws(&self, line: &str, head: &str, put: &dyn Fn(&str) -> String, mut notes: Vec<String>) -> Option<Judged> {
        let formulas: Vec<String> = self.proved.iter().map(|p| put(p)).collect();
        match rests(None, &formulas.iter().map(String::as_str).collect::<Vec<_>>(), line) {
            Ok(mut r) => {
                let reading = format!("{head}: {}", r.says.iter().map(Claim::say).collect::<Vec<_>>().join(" and "));
                if let Some((values, says)) = &self.wrong { return judged(head.into(), Outcome::DoesNotFollow { given: r.given, values: values.clone(), says: says.clone() }) }
                notes.append(&mut r.file.notes);
                r.file.notes = notes;
                judged(reading, Outcome::Follows(r.given, r.file))
            }
            Err(why) => {
                let (claim, values) = why.split_once(" does not follow: ")?;
                judged(format!("{head}: {claim}"), Outcome::DoesNotFollow { given: given(line), values: values.into(), says: "the two sides differ".into() })
            }
        }
    }
}
/// The laws in a line, for an answer that needs no file
fn given(line: &str) -> Vec<Given> {
    let mut out: Vec<Given> = vec![];
    for l in line.split(';').filter_map(|t| laws::short(t.trim().split_once('[')?.0)) { if out.iter().all(|g| g.name != l.name) { out.push(l.given()); } }
    out
}

/// How one size changes with another. The line has the law twice, before and after; W is V after the change
struct Change { out: &'static [&'static str], of: &'static [&'static str], same: &'static [&'static str], letters: &'static str, line: &'static str, goal: [&'static str; 2] }
const ENERGY: &[&str] = &["kinetic energy", "energy of motion", "energy"];
const SPEED: &[&str] = &["speed", "velocity"];
const CHANGES: [Change; 13] = [
    Change { out: ENERGY, of: SPEED, same: &["mass"], letters: "a body of mass m with the speeds V and W, and its energies A and B", line: "Kinetic[A, m, V]; Kinetic[B, m, W]", goal: ["B", "A"] },
    Change { out: ENERGY, of: &["mass"], same: &["speed", "velocity"], letters: "two bodies of the masses V and W with the speed v, and their energies A and B", line: "Kinetic[A, V, v]; Kinetic[B, W, v]", goal: ["B", "A"] },
    Change { out: &["braking distance", "braking way", "stopping distance without reaction"], of: SPEED, same: &["friction", "brakes"], letters: "the speeds V and W, the same braking a, the times p and q, and the ways A and B", line: "Speeding[0, V, -a, p]; Way[A, V, 0, p]; Speeding[0, W, -a, q]; Way[B, W, 0, q]; a > 0", goal: ["B", "A"] },
    Change { out: &["period", "period of pendulum", "period of a pendulum", "swing", "time of swing"], of: &["length", "length of pendulum", "length of the pendulum"], same: &["g", "gravity"], letters: "the lengths V and W, and the times of a swing A and B", line: "Pendulum[A, V, g, pi]; Pendulum[B, W, g, pi]; g > 0", goal: ["B^2", "A^2"] },
    Change { out: &["current"], of: &["voltage"], same: &["resistance"], letters: "the voltages V and W, the resistance R, and the currents A and B", line: "Ohm[V, A, R]; Ohm[W, B, R]; R > 0", goal: ["B", "A"] },
    Change { out: &["current"], of: &["resistance"], same: &["voltage"], letters: "the resistances V and W, the voltage U, and the currents A and B", line: "Ohm[U, A, V]; Ohm[U, B, W]; V > 0", goal: ["B", "A"] },
    Change { out: &["voltage"], of: &["current"], same: &["resistance"], letters: "the currents V and W, the resistance R, and the voltages A and B", line: "Ohm[A, V, R]; Ohm[B, W, R]", goal: ["B", "A"] },
    Change { out: &["power"], of: &["voltage"], same: &["resistance"], letters: "the voltages V and W, the resistance R, the currents J and K, and the powers A and B", line: "Ohm[V, J, R]; Ohm[W, K, R]; Electric[A, V, J]; Electric[B, W, K]; R > 0", goal: ["B", "A"] },
    Change { out: &["power"], of: &["current"], same: &["resistance"], letters: "the currents V and W, the resistance R, the voltages U and u, and the powers A and B", line: "Ohm[U, V, R]; Ohm[u, W, R]; Electric[A, U, V]; Electric[B, u, W]", goal: ["B", "A"] },
    Change { out: &["gravitational force", "gravity", "force of gravity", "attraction"], of: &["distance"], same: &["masses", "mass"], letters: "the distances V and W of the masses m and n, and the forces A and B", line: "Gravity[A, G, m, n, V]; Gravity[B, G, m, n, W]", goal: ["B", "A"] },
    Change { out: &["acceleration"], of: &["force"], same: &["mass"], letters: "the forces V and W on a body of mass m, and the accelerations A and B", line: "Newton2[V, m, A]; Newton2[W, m, B]; m > 0", goal: ["B", "A"] },
    Change { out: &["acceleration"], of: &["mass"], same: &["force"], letters: "the same force F on the masses V and W, and the accelerations A and B", line: "Newton2[F, V, A]; Newton2[F, W, B]; V > 0", goal: ["B", "A"] },
    Change { out: &["pressure"], of: &["area"], same: &["force"], letters: "the same force F on the areas V and W, and the pressures A and B", line: "Pressure[A, F, V]; Pressure[B, F, W]", goal: ["B", "A"] },
];
/// Areas and volumes follow from no law of nature: size, what it depends on, and the formula
const SHAPES: [(&[&str], &[&str], &str); 7] = [
    (&["area of square", "area"], &["side of square", "sides of square", "side length of square"], "V^2"),
    (&["volume of cube", "volume"], &["edge of cube", "side of cube", "edges of cube", "sides of cube"], "V^3"),
    (&["surface of cube", "surface area of cube", "surface"], &["edge of cube", "side of cube", "edges of cube", "sides of cube"], "6*V^2"),
    (&["area of circle", "area"], &["radius of circle", "diameter of circle"], "k*V^2"),
    (&["circumference of circle", "circumference"], &["radius of circle", "diameter of circle"], "k*V"),
    (&["volume of sphere", "volume of ball", "volume"], &["radius of sphere", "radius of ball", "diameter of sphere", "diameter of ball"], "k*V^3"),
    (&["surface of sphere", "surface area of sphere", "surface"], &["radius of sphere", "radius of ball", "diameter of sphere"], "k*V^2"),
];
/// `speed doubles`, `the length is four times as large`, `the speed is halved`: what changes, and how many times as large it is
fn change(t: &str) -> Option<(String, Rat)> {
    let t = t.split_whitespace().filter(|w| !SMALL.contains(w) && *w != "its").collect::<Vec<_>>().join(" ").to_ascii_lowercase();
    for (w, n) in [(" doubles", (2, 1)), (" is doubled", (2, 1)), (" is doubled too", (2, 1)), (" double", (2, 1)), (" are doubled", (2, 1)), (" triples", (3, 1)), (" is tripled", (3, 1)), (" quadruples", (4, 1)), (" is quadrupled", (4, 1)), (" halves", (1, 2)), (" is halved", (1, 2)),
        (" stays same", (1, 1)), (" does not change", (1, 1)), (" remains same", (1, 1)), (" is same", (1, 1)), (" does not depend on it", (1, 1))] {
        if let Some(s) = t.strip_suffix(w) { return Some((s.into(), Rat::frac(n.0, n.1))) }
    }
    let (s, r) = [" is ", " becomes ", " gets ", " grows to ", " are "].iter().find_map(|w| t.split_once(w))?;
    let r = [" as before", " as it was"].iter().find_map(|w| r.strip_suffix(w)).unwrap_or(r);
    let r = r.split_once(" as ").map_or(Some(r), |(n, w)| ["large", "high", "big", "long", "great", "much", "fast", "strong", "small", "as"].contains(&w).then_some(n))?;
    Some((s.into(), times_as_much(r)?))
}
/// `if the speed doubles the kinetic energy is four times as large`, `the braking distance is four times as long at twice the speed`
fn scaled(t: &str) -> Option<Judged> {
    let t = t.trim_end_matches('.').replace(',', "");
    let low = t.to_ascii_lowercase();
    // The condition and what follows, in either order
    let mut pairs: Vec<(String, String)> = vec![];
    if let Some(r) = low.strip_prefix("if ").or(low.strip_prefix("when ")) {
        match r.split_once(" then ") { Some((a, b)) => pairs.push((a.into(), b.into())), None => pairs.extend(r.match_indices(' ').map(|(k, _)| (r[..k].to_string(), r[k + 1..].to_string()))) }
    }
    for w in [" if ", " when "] { if let Some((b, a)) = low.split_once(w) { pairs.push((a.into(), b.into())); } }
    for w in [" at ", " with "] { if let Some((b, a)) = low.split_once(w) { if let Some((n, of)) = amount(a) { pairs.push((format!("{of} is {n} as large"), b.into())); } } }
    for w in [" means ", " gives ", " needs ", " has "] { if let Some((a, b)) = low.split_once(w) { if let (Some((n, of)), Some((k, out))) = (amount(a), amount(b)) { pairs.push((format!("{of} is {n} as large"), format!("{out} is {k} as large"))); } } }
    pairs.iter().find_map(|(a, b)| {
        // `the voltage doubles and the resistance stays the same`
        let mut parts = a.split(" and ").map(change).collect::<Option<Vec<_>>>()?;
        let (of, n) = parts.remove(0);
        if parts.iter().any(|p| !p.1.is_one()) || n.is_one() { return None }
        let same: Vec<String> = parts.into_iter().map(|p| p.0).collect();
        let (out, k) = change(b)?;
        by_law(&out, &of, &same, &n, &k).or_else(|| by_shape(&out, &of, &same, &n, &k))
    })
}
/// `twice the speed`: the number as it was said, and of what
fn amount(t: &str) -> Option<(String, String)> {
    let w: Vec<&str> = t.split_whitespace().collect();
    (1..w.len().min(4)).rev().find_map(|n| { times_as_much(&w[..n].join(" "))?; Some((w[..n].join(" "), w[n..].join(" "))) })
}
/// The name of a size without what it is of: `the speed of the car`
fn named(size: &str, list: &[&str]) -> bool { list.contains(&size) || size.split_once(" of ").is_some_and(|(s, of)| list.contains(&s) && ["body", "car", "ball", "train", "pendulum", "object", "vehicle", "bike", "resistor", "stone"].contains(&of)) }
fn by_law(out: &str, of: &str, same: &[String], n: &Rat, k: &Rat) -> Option<Judged> {
    let c = CHANGES.iter().find(|c| named(out, c.out) && named(of, c.of) && same.iter().all(|s| named(s, c.same)))?;
    let line = format!("{}; W == {n} V: {n} times the {of}", c.line);
    // The law of the pendulum speaks of the square of the time, and times are above 0
    let squares = c.goal[1].ends_with("^2");
    let r = if squares { k * k } else { k.clone() };
    let claim = format!("{} == {r} {}", c.goal[0], c.goal[1]);
    let reading = format!("{n} times the {of} means {k} times the {out}, everything else staying the same. With letters: {}{}", c.letters, if squares { ". Both times are above 0, so their squares can be compared" } else { "" });
    let wrong = |values: String, says: String| judged(reading.clone(), Outcome::DoesNotFollow { given: given(&line), values, says });
    // The square of the time grows like the length. Twice the length asks for the root of 2, and no numbers without a root fit that
    if squares && r != *n { return wrong(format!("{n} times the {of}"), format!("the law makes the square of the time {n} times as large, and {k} times the time would have {r} times the square")) }
    match rests(None, &[&claim], &line) {
        Ok(r) => judged(reading, Outcome::Follows(r.given, r.file)),
        Err(why) => { let (_, values) = why.split_once(" does not follow: ")?; wrong(values.into(), format!("{} is not {r} times {}", c.goal[0], c.goal[1])) }
    }
}
fn by_shape(out: &str, of: &str, same: &[String], n: &Rat, k: &Rat) -> Option<Judged> {
    let whose = |t: &str| t.split_once(" of ").map(|x| x.1.to_string());
    if !same.is_empty() { return None }
    let (_, _, f) = SHAPES.iter().find(|s| s.0.contains(&out) && s.1.contains(&of) && (whose(out).is_none() || whose(out) == whose(of)))?;
    let (small, large) = (f.replace('V', "r"), f.replace('V', &format!("({n}*r)")));
    let also = if f.contains('k') { " and k > 0" } else { "" };
    let mut j = crate::judge(&format!("if r > 0{also} then {large} = {k}*({small})"))?;
    let what = if also.is_empty() { "" } else { ", where k is a number that is the same for all sizes" };
    j.reading = format!("{n} times the {of} means {k} times the {out}. A length r has {}{what}: {}", small.replace('*', " "), j.reading);
    j.asked = true;
    Some(j)
}

/// `x^2 - 2 y^2 = 1 has a solution in whole numbers`. A solution shows that there is one; a remainder often shows that there is none
fn solutions(t: &str) -> Option<Judged> {
    let (e, r) = t.strip_prefix("the equation ").unwrap_or(t).split_once(" has ")?;
    let (yes, r) = if let Some(r) = r.strip_prefix("no ") { (false, r) } else { (true, r.strip_prefix("a ").or(r.strip_prefix("an ")).unwrap_or(r)) };
    let r = r.replace("solutions", "solution").replace("integers", "whole numbers").replace("integer", "whole number").replace("positive natural", "positive whole");
    let kind = r.strip_prefix("solution in ").or(r.strip_suffix(" solution"))?.trim_end_matches('s');
    let e = joined(e.trim());
    let (a, b) = e.split_once('=')?;
    let (a, b) = (formula(a)?, formula(b)?);
    let mut letters = symbols(&a);
    for x in symbols(&b) { if !letters.contains(&x) { letters.push(x); } }
    if letters.is_empty() || letters.len() > 4 { return None }
    let who = list(&letters.iter().map(|x| x.to_string()).collect::<Vec<_>>());
    let many = if letters.len() == 1 { "" } else { "s" };
    let ask = |kind: &str, above: bool| {
        let more = if above { letters.iter().map(|x| format!(" and {x} > 0")).collect() } else { String::new() };
        let said = format!("there {} {}{kind}{many} {who} with {e}{more}", if many.is_empty() { "is" } else { "are" }, match (yes, many) { (false, _) => "no ", (_, "") => "a ", _ => "" });
        let mut j = crate::judge(&said)?;
        // The solutions of x^2 - 61 y^2 = 1 are too large to be found by trying
        if let (Outcome::CannotTell(_), Some(v), Some(s)) = (&j.outcome, pell(&a, &b, &letters), &j.statement) {
            j.outcome = if yes { let f = crate::shown(s, &v); Outcome::Shown(v, f) } else { Outcome::False(v, None) };
        }
        j.asked = true;
        Some(j)
    };
    match kind {
        "whole number" | "real number" | "rational number" => ask(kind, false),
        "positive whole number" => ask("natural number", true),
        // For some people 0 is a natural number. The question goes back if that matters
        "natural number" => {
            let (with, without) = (ask(kind, false)?, ask(kind, true)?);
            let sign = |j: &Judged| match j.outcome { Outcome::Shown(..) | Outcome::Proved(_) => Some(true), Outcome::False(..) | Outcome::Refuted(..) => Some(false), _ => None };
            if sign(&with).is_some() && sign(&with) != sign(&without) { return judged(String::new(), Outcome::AskedBack(with.reading, without.reading)) }
            Some(without)
        }
        _ => None,
    }
}
/// The smallest solution of x^2 - D y^2 = 1 above 0, from the continued fraction of the root of D
fn pell(a: &Expr, b: &Expr, letters: &[Arc<str>]) -> Option<Values> {
    let [x, y] = letters else { return None };
    let at = |p: &Int, q: &Int| -> Values { [(x.clone(), Rat::from(p.clone())), (y.clone(), Rat::from(q.clone()))].into_iter().collect() };
    let f = |p: i64, q: i64| { let v = at(&p.into(), &q.into()); Some(&value(a, &v)? - &value(b, &v)?) };
    // Six values settle a square formula of two letters
    let d = (-&f(0, 1)? - &Rat::from(1)).to_i64().filter(|d| (2..100_000).contains(d))?;
    if [(0, 0), (1, 0), (0, 1), (1, 1), (2, 0), (0, 2), (2, 3), (-1, 1)].iter().any(|(p, q)| f(*p, *q) != Some(Rat::from(p * p - d * q * q - 1))) { return None }
    let root = (1..).take_while(|r| r * r <= d).last()?;
    if root * root == d { return None }
    let (mut m, mut n, mut c) = (0i64, 1i64, root);
    let (mut p, mut q) = ((Int::from(1), Int::from(root)), (Int::from(0), Int::from(1)));
    for _ in 0..2000 {
        if &(&p.1 * &p.1) - &(&Int::from(d) * &(&q.1 * &q.1)) == Int::from(1) { return Some(at(&p.1, &q.1)) }
        m = n * c - m;
        n = (d - m * m) / n;
        c = (root + m) / n;
        let step = Int::from(c);
        p = (p.1.clone(), &(&step * &p.1) + &p.0);
        q = (q.1.clone(), &(&step * &q.1) + &q.0);
    }
    None
}

/// `if a, b, c are the sides of a triangle then a^2 + b^2 + c^2 < 2 (a b + b c + c a)`: three numbers above 0, and none as large as the other two together
fn sides(t: &str) -> Option<Judged> {
    const ARE: [&str; 8] = [" are the sides of a triangle", " are sides of a triangle", " are the side lengths of a triangle", " are side lengths of a triangle", " are the lengths of the sides of a triangle", " are the three sides of a triangle", " are the sides of any triangle", " are the side lengths of any triangle"];
    let (who, k) = ARE.iter().find_map(|w| t.find(w).map(|k| (*w, k)))?;
    let (before, after) = (&t[..k], t[k + who.len()..].trim_start_matches([',', ' ']));
    let (names, claim) = match before.strip_prefix("if ").or(before.strip_prefix("If ")) { Some(n) => (n, after.strip_prefix("then ").unwrap_or(after)), None if after.is_empty() => { let (c, n) = before.rsplit_once(" if ")?; (n, c) } None => return None };
    let names = names.replace(" and ", ",");
    let v: Vec<&str> = names.split(',').map(str::trim).filter(|n| !n.is_empty()).collect();
    let [a, b, c] = v[..] else { return None };
    if v.iter().any(|n| n.len() != 1 || !n.chars().all(|c| c.is_ascii_alphabetic())) || a == b || b == c || a == c { return None }
    let mut j = crate::judge(&format!("if {a} > 0 and {b} > 0 and {c} > 0 and {a} < {b} + {c} and {b} < {a} + {c} and {c} < {a} + {b} then {claim}"))?;
    if matches!(j.outcome, Outcome::Unread(_)) { return None }
    j.asked = true;
    Some(j)
}
/// `a triangle with sides 3, 4 and 5 has a right angle`
fn triangle(words: &[&str]) -> Option<Judged> {
    let t = words.iter().filter(|w| !SMALL.contains(w)).map(|w| w.trim_end_matches(',')).collect::<Vec<_>>().join(" ").to_ascii_lowercase();
    let r = ["triangle with sides ", "triangle with side lengths ", "triangle with sides of length "].iter().find_map(|w| t.strip_prefix(w))?;
    let r = [" has right angle", " is right-angled", " is right triangle", " is right angled", " is right"].iter().find_map(|w| r.strip_suffix(w))?;
    let mut v: Vec<Rat> = r.split(' ').filter(|w| *w != "and").map(|w| quod_expr::parse_math(w).ok()?.as_rat().filter(|r| *r > Rat::zero())).collect::<Option<_>>()?;
    if v.len() != 3 { return None }
    v.sort();
    let [a, b, c] = &v[..] else { return None };
    let sq = |r: &Rat| r * r;
    let reading = format!("a triangle with the sides {a}, {b} and {c} has a right angle");
    if &(a + b) <= c { return judged(reading, Outcome::Fails(format!("There is no such triangle: {a} and {b} together are not longer than {c}"))) }
    let sum = &sq(a) + &sq(b);
    if sum != sq(c) { return judged(reading, Outcome::Fails(format!("A right angle would be opposite the longest side, and then the squares of the others would add up to its square. But {a}^2 + {b}^2 is {sum}, and {c}^2 is {}", sq(c)))) }
    let says = format!("if (a - p)^2 + (b - q)^2 = {} and (c - p)^2 + (d - q)^2 = {} and (a - c)^2 + (b - d)^2 = {} then (a - p)*(c - p) + (b - q)*(d - q) = 0", sq(a), sq(b), sq(c));
    let Reading::Claim(s, _) = sentence::read(&says)? else { return None };
    // One such triangle, so that the file does not speak of nothing
    let one: Values = [("a", a.clone()), ("d", b.clone())].into_iter().chain(["b", "c", "p", "q"].map(|x| (x, Rat::zero()))).map(|(x, r)| (x.into(), r)).collect();
    let mut f = crate::prove(&s, true, Some(&one))?;
    f.notes.insert(0, "The corners are A = (a, b), B = (c, d) and C = (p, q), with the longest side from A to B. The squares of the sides are given, and a right angle at C means that the products of the coordinates of the arrows from C add up to 0.".into());
    judged(format!("{reading}. With letters: the corners (a, b), (c, d) and (p, q): {}", s.say(true)), Outcome::Proved(f))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sign(t: &str) -> Option<bool> {
        match judge(t)?.outcome {
            Outcome::Proved(f) | Outcome::TrueIf(_, f) => { assert!(f.said.condition != Some(false), "{t}"); Some(true) }
            Outcome::Follows(..) | Outcome::Shown(..) => Some(true),
            Outcome::False(..) | Outcome::Refuted(..) | Outcome::DoesNotFollow { .. } | Outcome::Fails(_) => Some(false),
            o => panic!("{t}: {o:?}"),
        }
    }
    /// Every sentence of the table is understood and comes to an end
    #[test]
    fn every_sentence_has_an_answer() {
        for e in book() {
            for p in &e.called { assert!(p.iter().any(|w| speaks(w)), "no word of {p:?} stands in KEYS, so nobody finds it"); }
            // The last field of each entry is there, and a sentence without gaps is judged
            assert!(!e.says.is_empty() && !e.letters.is_empty() && !e.proved.is_empty(), "{:?}", e.called[0]);
            let t = e.called[0].join(" ");
            if !t.contains('{') { assert!(sign(&t).is_some(), "{t}"); }
        }
    }
    #[test]
    fn gaps_are_filled_and_judged() {
        for (t, right) in [
            ("the height of an equilateral triangle with side a is sqrt(3)/2 a", true), ("the height of an equilateral triangle with side a is a/2", false), ("the area of an equilateral triangle with side a is sqrt(3)/4 a^2", true),
            ("the area of an equilateral triangle with side 2 is sqrt(3)", true), ("the area of an equilateral triangle with side a is a^2/2", false), ("the diagonal of a square with side a is sqrt(2) a", true), ("the diagonal of a square with side a is 2 a", false),
            ("a set with n elements has 2^n subsets", true), ("a set with n elements has n^2 subsets", false), ("n people shake hands n(n-1)/2 times", true), ("a polygon with n sides has n(n-3)/2 diagonals", true),
            ("the square of a whole number never ends in 7", true), ("the square of a whole number never ends in 6", false), ("a number is divisible by 6 if it is divisible by 2 and by 3", true), ("a number is divisible by 24 if it is divisible by 4 and by 6", false),
            ("a triangle with sides 3, 4 and 5 has a right angle", true), ("a triangle with sides 4, 5 and 6 has a right angle", false), ("a triangle with sides 1, 2 and 5 has a right angle", false),
            ("x^2 - 2 y^2 = 1 has a solution in natural numbers", true), ("x^2 - 61 y^2 = 1 has a solution in positive whole numbers", true), ("x^2 - 61 y^2 = 1 has no solution in natural numbers", false), ("x^2 + y^2 = 3 has no solution in whole numbers", true), ("x^2 + y^2 = 5 has no solution in whole numbers", false),
            ("if the speed doubles the kinetic energy is four times as large", true), ("if the speed doubles the kinetic energy doubles", false), ("the braking distance is four times as long at twice the speed", true),
            ("the period of a pendulum doubles if its length is four times as large", true), ("the period of a pendulum doubles if its length doubles", false), ("if the voltage doubles and the resistance stays the same then the current doubles", true),
            ("if the distance doubles the gravitational force is a quarter as large", true), ("if the side of a square doubles its area doubles", false), ("if the side of a square doubles its area is four times as large", true),
            ("if the radius of a sphere doubles its volume is eight times as large", true), ("the power in a resistor is U^2/R", true), ("the power in a resistor is U/R", false),
        ] { assert_eq!(sign(t), Some(right), "{t}"); }
        for t in ["the area of an equilateral triangle with side a is b^2", "the voltage doubles", "x^2 = 2 has a solution in", "a set with n elements has many subsets"] { assert!(judge(t).is_none(), "{t}"); }
    }
}
