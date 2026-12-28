//! Questions that fit no wording word for word: "minimum spanning tree a-b 4, b-c 8" without its "of", "wind chill at -5 with
//! 30 km/h wind", "how much power to lift 100 kg 2 m in 4 s". They are read only when nobody understood the text as it stands.
//!
//! What carries the meaning has to be there on both sides: every word of the wording that is not one of [`FILL`] stands in
//! the text, and every word of the text is such a word, a value for a place of the wording, or one of [`FILL`]. A word that
//! is not known, or that changes the meaning ("not", "below", "without", "per"), is therefore never skipped. Values that
//! could change places keep the order of the wording or its own prepositions; otherwise nothing is read.
use crate::read::{asked, glances, some, Reader, Reading, Text, AFTER, ASKS, LINKS, SMALL, THINGS};
use crate::table::Form;
use quod_area::unit;
use quod_expr::Expr;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};

/// Words that carry a sentence and say nothing about what is asked.
const FILL: &str = "a an the some of for in with at on to from by into onto as and , = is are was were be been being am do does did done can could would will shall should may might must has have had having got get gets getting \
i me my mine we us our you your he his she her they them their it its this that these those there here want need needs like know tell show give find calculate compute determine work out figure see please help let say go goes \
what whats what's which how so ok okay then just exactly actually really roughly about approximately approx if given suppose i'm im i'd i've it's that's use using";
/// These too, inside of a question. At its beginning they ask for something.
const INSIDE: &[&str] = &["when", "where", "while"];
/// Before a value these say which one it is.
const STRONG: &[&str] = &["by", "to", "into", "from"];
const WEAK: &[&str] = &["of", "for", "in", "with", "at", "on", "as"];
/// A question that begins with one of these is answered by yes or no.
const TRUTH: &[&str] = &["is", "are", "was", "were", "does", "do", "did", "can", "could", "will", "would", "has", "have", "should"];
/// Words that say the same here. Whether the thing fits is decided by the kinds and by all the other words.
const SAME: &[&str] = &[
    "weigh weight mass heavy", "high height tall", "far distance", "long length duration time", "old age", "fast speed velocity quickly", "cost price", "probability chance odds likelihood", "average mean", "biggest largest greatest", "maximum max highest",
    "smallest least", "minimum min lowest", "colour color", "hex hexadecimal", "needed required necessary", "amount quantity", "salary wage pay", "phone telephone", "centre center", "tyre tire", "temperature temp", "movie film", "photo picture image", "boiling boil boils", "melting melt melts", "freezing freeze freezes",
    "born birthday birth", "died death die", "people persons person", "tooth teeth", "foot feet", "vertex vertices", "matrix matrices", "revolutions rpm", "falling fall falls dropped drop", "strength force", "decimals decimal", "metre meter", "litre liter", "km kilometres kilometers", "electricity power energy", "draw plot graph", "need required",
];
/// Never read over, also where another wording has them.
const HARD: &[&str] = &["not", "no", "without", "than", "below", "above", "under", "over", "before", "after", "between", "or", "biased", "unfair", "loaded", "largest", "smallest", "most", "least", "first", "last"];
/// These turn a question round or take something out of it: no value holds one, and a question without it is another question.
const TURNS: &[&str] = &["not", "no", "never", "without", "except", "excluding", "avoiding", "besides", "only", "neither", "nor", "non", "minus", "plus", "times", "per", "twice", "double", "half", "triple", "percent", "opposite", "inverse", "increase", "decrease", "net", "gross"];
/// So many places are tried in one text.
const MOST: u32 = 60_000;

/// Another form of the same word: car and cars, running and run.
fn forms(w: &str) -> Vec<String> {
    let mut v = vec![w.to_string()];
    let mut add = |x: String| if x.len() > 2 && !v.contains(&x) { v.push(x) };
    if w.len() > 3 && w.chars().all(char::is_alphabetic) {
        if let Some(s) = w.strip_suffix("ies") { add(format!("{s}y")) }
        if let Some(s) = w.strip_suffix("es") { add(s.into()) }
        if let Some(s) = w.strip_suffix('s').filter(|s| !s.ends_with('s')) { add(s.into()) }
        if let Some(s) = w.strip_suffix('y') { add(format!("{s}ies")) }
        if let Some(s) = w.strip_suffix("ed") { [s.to_string(), format!("{s}e")].into_iter().for_each(&mut add) }
        if let Some(s) = w.strip_suffix("ing") { [s.to_string(), format!("{s}e")].into_iter().for_each(&mut add) }
        if !w.ends_with('s') { [format!("{w}s"), format!("{w}es")].into_iter().for_each(&mut add) }
    }
    let same: Vec<String> = SAME.iter().filter(|s| s.split(' ').any(|x| v.iter().any(|w| w == x))).flat_map(|s| s.split(' ')).map(String::from).collect();
    same.into_iter().for_each(|x| if !v.contains(&x) { v.push(x) });
    v
}
fn fill(w: &str) -> bool {
    FILL.split(' ').any(|f| f == w)
}
/// A phrase without its optional parts that only carry the sentence: "[in] [the]" says nothing here.
fn bare(p: &str) -> String {
    let mut s = p.replace(" & ", " ");
    for (open, close) in [('[', ']'), ('(', ')')] {
        let mut from = 0;
        while let Some(a) = s[from..].find(open).map(|k| k + from) {
            let Some(b) = s[a..].find(close).map(|k| k + a) else { break };
            let inner = &s[a + 1..b];
            if !inner.contains(['[', '(', '{']) && (open == '[' || inner.ends_with('|')) && inner.split([' ', '|']).all(|w| w.is_empty() || fill(w)) {
                s.replace_range(a..=b, "");
            } else {
                from = a + 1;
            }
        }
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// One wording: the choices of words of which each has to be there, and the places with the words right before them.
struct Shape {
    /// With its place in the wording.
    lits: Vec<(usize, Vec<Vec<u32>>)>,
    holes: Vec<(usize, usize, Vec<&'static str>)>,
}
struct Try<'a> {
    form: &'a Form,
    shape: Shape,
    /// For each word of the text the numbers that it can stand for.
    /// One of its places takes any words. Then the others have to stand there as the wording has them.
    greedy: bool,
    ids: &'a [Vec<u32>],
    fills: &'a [bool],
    /// The words of all wordings with this meaning: "a 10 k resistor and a 10 uF capacitor" says no more than the values do.
    own: &'a HashSet<u32>,
    left: &'a Cell<u32>,
}
#[derive(Clone)]
struct Found {
    args: Vec<Option<Reading>>,
    /// Where each place of the wording was found, in the order of the text; what is not negative is a word of the wording.
    at: Vec<(usize, usize)>,
    words: u64,
    /// How many words are in the values.
    held: usize,
    unused: Vec<String>,
}
impl Reader {
    /// The readings of a text that only nearly fits. Empty if there is any doubt.
    pub fn nearly(&self, raw: &str) -> Vec<Reading> {
        let mut t = self.text(raw);
        if t.tok.len() < 2 || t.tok.len() > 40 {
            return vec![];
        }
        // "how many litres are ..." and "... in inches": the answer in that unit
        let mut unit_wanted = None;
        let low = |k: usize| t.tok.get(k).map_or("", |w| w.0.as_str());
        let ends = |a: usize, b: usize| Some(&t.raw[t.tok.get(a)?.1..t.tok.get(b - 1)?.2]).filter(|u| unit::unit(u).is_some() && !u.starts_with(|c: char| c.is_ascii_digit()));
        let n = t.tok.len();
        if low(0) == "how" && matches!(low(1), "many" | "much") {
            if let Some((k, u)) = (3..6.min(n)).rev().find_map(|b| Some((b, ends(2, b)?))) {
                unit_wanted = Some((u.to_string(), 0, k));
            }
        } else if let Some((k, u)) = (1..4.min(n)).rev().map(|d| n - d).filter(|a| *a > 1 && low(*a - 1) == "in").find_map(|a| Some((a - 1, ends(a, n)?))) {
            unit_wanted = Some((u.to_string(), k, n));
        }
        let whole = self.near_wordings(&t);
        if !whole.is_empty() {
            return whole;
        }
        if let Some(plain) = self.spoken(&t) {
            let v = self.relation(&self.text(&plain));
            if v.len() == 1 {
                return v;
            }
        }
        let Some((u, a, b)) = unit_wanted else { return vec![] };
        t.tok.drain(a..b);
        t.ids.drain(a..b);
        t.held.borrow_mut().clear();
        let Some(dim) = unit::unit(&u).map(|u| u.dim) else { return vec![] };
        let v = self.near_wordings(&t).into_iter().filter(|r| {
            let k = &self.table.kinds[r.gives];
            k.name == "Quantity" || unit::unit(k.def.unit).is_some_and(|x| !k.def.unit.is_empty() && x.dim == dim)
        });
        v.map(|mut r| { r.expr = Expr::call("ConvertTo", vec![r.expr, Expr::str(&u)]); r }).collect()
    }
    /// The text without one word, and the word, where the rest would be read. It is only offered, never answered: the word may
    /// have changed the meaning. One that surely does is not left out.
    pub fn without(&self, raw: &str) -> Vec<(String, String)> {
        let t = self.text(raw);
        let n = t.tok.len();
        if !(4..=16).contains(&n) {
            return vec![];
        }
        let may = |w: &str| w.len() > 1 && !fill(w) && !HARD.contains(&w) && !TURNS.contains(&w) && !w.contains(|c: char| c.is_ascii_digit()) && unit::unit(w).is_none();
        let cuts = (0..n).filter(|k| may(&t.tok[*k].0)).map(|k| (t.raw[t.tok[k].1..t.tok[k].2].to_string(), format!("{} {}", t.raw[..t.tok[k].1].trim_end(), t.raw[t.tok[k].2..].trim_start()).trim().to_string()));
        // "when did constantinople fall" without the name is no question any more, and "what on july 20" is no English
        let whole = |c: &(String, String)| {
            let w: Vec<String> = c.1.to_lowercase().split_whitespace().map(String::from).collect();
            w.iter().filter(|w| !fill(w) && !INSIDE.contains(&&***w)).count() > 1 && !w.windows(3).any(|p| p[1] == "the" && fill(&p[0]) && fill(&p[2])) && !w.windows(2).any(|p| ASKS.contains(&&*p[0]) && WEAK.contains(&&*p[1]))
        };
        cuts.filter(whole).filter(|c| !c.1.rsplit(' ').next().is_some_and(fill)).filter(|c| !self.read(&c.1).readings.is_empty() || !self.nearly(&c.1).is_empty()).collect()
    }
    /// The text of a formula question without the words that only carry the sentence, and "10 m high" as "height 10 m".
    fn spoken(&self, t: &Text) -> Option<String> {
        if TRUTH.contains(&t.tok.first()?.0.as_str()) || INSIDE.contains(&t.tok[0].0.as_str()) {
            return None;
        }
        let mut out: Vec<&str> = vec![];
        for (k, w) in t.tok.iter().enumerate() {
            let value = |a: usize| unit::read(&t.raw[t.tok[a].1..t.tok[k - 1].2]).is_some();
            if let Some((_, name)) = AFTER.iter().find(|x| x.0 == w.0) {
                if let Some(a) = (k.saturating_sub(3)..k).find(|a| value(*a)).filter(|a| out.len() >= k - a) {
                    let at = out.len() - (k - a);
                    out.insert(at, name);
                    continue;
                }
            }
            if !fill(&w.0) || SMALL.contains(&w.0.as_str()) || LINKS.contains(&w.0.as_str()) || ASKS.contains(&w.0.as_str()) {
                out.push(&t.raw[w.1..w.2]);
            }
        }
        Some(out.join(" "))
    }
    fn near_wordings(&self, t: &Text) -> Vec<Reading> {
        let n = t.tok.len();
        let ids: Vec<Vec<u32>> = t.tok.iter().map(|w| forms(&w.0).iter().filter_map(|f| self.word(f)).collect()).collect();
        // "how much power" names what is asked for; "how much is" and "how many" stay words that have to be accounted for
        let fills: Vec<bool> = (0..n).map(|k| fill(&t.tok[k].0) || t.tok[k].0 == "much" && k > 0 && t.tok[k - 1].0 == "how" && t.tok.get(k + 1).is_some_and(|w| !fill(&w.0)) || k > 0 && INSIDE.contains(&&*t.tok[k].0)).collect();
        // "when" and "where" at the beginning ask for something
        let asks = matches!(t.tok.first().map(|w| w.0.as_str()), Some("when" | "where"));
        let truth = t.tok.first().is_some_and(|w| TRUTH.contains(&w.0.as_str()));
        let inside: Vec<u32> = INSIDE.iter().filter_map(|w| self.word(w)).collect();
        let there: HashSet<u32> = ids.iter().zip(&fills).filter(|x| !x.1 || x.0.iter().any(|w| inside.contains(w))).flat_map(|x| x.0).copied().collect();
        if there.is_empty() {
            return vec![];
        }
        let small: HashSet<u32> = FILL.split(' ').filter_map(|w| self.word(w)).collect();
        let (left, mut done) = (Cell::new(MOST), HashSet::new());
        let mut out: Vec<Reading> = vec![];
        let ix = &self.table.index;
        let texts = ix.texts(crate::index::Part::Words);
        let has = |w: &str| fill(w) || self.word(w).or_else(|| self.word(&quod_area::fold(w))).is_some_and(|k| there.contains(&k));
        for w in there.union(&small) {
            for a in ix.list(crate::index::Part::Asks, *w as usize).iter() {
                if !done.insert(a) || !ix.can(a, |w| there.contains(&(w as u32)) || small.contains(&(w as u32))) {
                    continue;
                }
                let (number, k) = ix.ask(a);
                let form = self.table.at(number);
                if !form.off.is_empty() {
                    continue;
                }
                let (lang, text) = &form.phrases[form.named() + k];
                // Small words alone are no question
                if !glances(text).words.iter().any(|w| self.word(w).is_some_and(|w| there.contains(&w))) {
                    continue;
                }
                let (text, tail) = asked(text);
                if *lang != "en" {
                    continue;
                }
                let begins = text.trim_start_matches(['(', '[']).split([' ', '|', ')', ']']).next().unwrap_or("");
                let kind = self.table.name(form.gives);
                if truth != (kind == "Truth" || TRUTH.contains(&begins)) || asks && begins != t.tok[0].0 {
                    continue;
                }
                let mut own = None;
                for v in some(&bare(text), &has) {
                    let Ok((parts, tail_read)) = self.parts(form, &v, tail, None) else { continue };
                    let shape = Shape::of(&parts, &small, &|w| texts.get(w as usize));
                    if shape.lits.is_empty() || shape.holes.is_empty() && shape.lits.len() < 2 {
                        continue;
                    }
                    let own = own.get_or_insert_with(|| self.vocabulary_of(form, tail));
                    let greedy = shape.holes.iter().any(|h| self.greedy(form.holes()[h.1].1));
                    let run = Try { form, shape, greedy, ids: &ids, fills: &fills, own, left: &left };
                    let mut all = vec![];
                    let first = Found { args: vec![None; form.holes().len()], at: vec![], words: 0, held: 0, unused: vec![] };
                    run.step(self, t, 0, 0, &first, &mut all);
                    out.extend(run.settle(t, all).into_iter().filter_map(|f| self.told(number, f, &tail_read)));
                }
            }
        }
        if left.get() == 0 {
            return vec![];
        }
        let mut seen: HashMap<String, usize> = HashMap::new();
        out.retain(|r| seen.insert(r.expr.to_string(), 0).is_none());
        // A reading that takes more of the words as words of its own has understood more
        let words: Vec<u64> = out.iter().map(|r| r.words).collect();
        out.retain(|r| !words.iter().any(|w| w & r.words == r.words && *w != r.words));
        out.sort_by_cached_key(|r| (std::cmp::Reverse(r.words.count_ones()), r.expr.to_string()));
        if out.len() > 3 { vec![] } else { out }
    }
    fn told(&self, form: usize, f: Found, tail: &crate::read::Tail) -> Option<Reading> {
        self.done(form, &f.args, tail, f.words, "en").map(|mut r| { r.unused.extend(f.unused); r })
    }
    /// The words of the wordings of a form that ask for the same thing, and what its letters are called.
    fn vocabulary_of(&self, form: &Form, tail: &str) -> HashSet<u32> {
        let texts = form.phrases.iter().skip(form.named()).filter(|p| p.0 == "en").map(|p| asked(&p.1)).filter(|p| p.1 == tail).map(|p| p.0);
        let words = texts.flat_map(|t| t.split(['{', '}']).step_by(2)).flat_map(|t| t.split([' ', '(', ')', '|', '[', ']', '&'])).filter(|w| !w.is_empty() && !HARD.contains(w));
        words.filter_map(|w| self.word(w).or_else(|| self.word(&quod_area::fold(w)))).collect()
    }
    /// A kind that takes any words would swallow what was not understood.
    fn greedy(&self, kind: usize) -> bool {
        self.typed(kind, "qzxv wkjh").is_some()
    }
}
impl Shape {
    fn of(parts: &[crate::read::Part], small: &HashSet<u32>, word: &dyn Fn(u32) -> &'static str) -> Shape {
        let (mut lits, mut holes, mut before) = (vec![], vec![], vec![]);
        for (k, p) in parts.iter().enumerate() {
            match p {
                crate::read::Part::Lit(alts) => {
                    before = alts.iter().filter_map(|a| a.last()).map(|w| word(*w)).collect();
                    let v: Vec<Vec<u32>> = alts.iter().map(|a| a.iter().copied().filter(|w| !small.contains(w)).collect()).collect();
                    if v.iter().all(|a: &Vec<u32>| !a.is_empty()) {
                        lits.push((k, v));
                    }
                }
                crate::read::Part::Hole(h) => holes.push((k, *h, std::mem::take(&mut before))),
            }
        }
        Shape { lits, holes }
    }
}
impl Try<'_> {
    /// Every way to account for the words from `i` on. `used`: which words of the wording have been met.
    fn step(&self, r: &Reader, t: &Text, i: usize, used: u64, f: &Found, out: &mut Vec<Found>) {
        if self.left.get() == 0 || out.len() > 40 {
            return;
        }
        self.left.set(self.left.get() - 1);
        let s = &self.shape;
        if i == t.tok.len() {
            if used.count_ones() as usize == s.lits.len() && s.holes.iter().all(|h| f.args[h.1].is_some()) {
                out.push(f.clone());
            }
            return;
        }
        let bit = |j: usize| if j < 64 { 1u64 << j } else { 0 };
        let mut met = false;
        for (k, (at, alts)) in s.lits.iter().enumerate().filter(|x| used & 1 << x.0 == 0) {
            // The words of a name stand side by side: "boiling point"
            for a in alts.iter().filter(|a| i + a.len() <= t.tok.len() && a.iter().enumerate().all(|(d, w)| if self.greedy { t.ids[i + d] == Some(*w) } else { self.ids[i + d].contains(w) })) {
                met = true;
                let mut g = f.clone();
                g.at.push((*at, i));
                g.words |= (0..a.len()).fold(0, |b, d| b | bit(i + d));
                self.step(r, t, i + a.len(), used | 1 << k, &g, out);
            }
        }
        if self.fills[i] || !met && !self.greedy && self.beside(t, i) && self.ids[i].iter().any(|w| self.own.contains(w)) {
            self.step(r, t, i + 1, used, f, out);
        } else if !met && THINGS.contains(&t.tok[i].0.as_str()) && (i > 0 && t.tok[i - 1].0.contains(|c: char| c.is_ascii_digit()) || i > 1 && t.tok[i - 2].0.contains(|c: char| c.is_ascii_digit()) || i > 0 && matches!(&*t.tok[i - 1].0, "a" | "an" | "the" | "my")) {
            let mut g = f.clone();
            g.unused.push(t.tok[i].0.clone());
            self.step(r, t, i + 1, used, &g, out);
        }
        for (at, h, _) in s.holes.iter().filter(|h| f.args[h.1].is_none()) {
            let kind = self.form.holes()[*h].1;
            let greedy = self.greedy && r.greedy(kind);
            let end = (i..t.tok.len().min(i + 24)).find(|k| TURNS[..11].contains(&t.tok[*k].0.as_str())).unwrap_or(t.tok.len().min(i + 24));
            for e in (i + 1..=end).rev() {
                // A value neither begins nor ends with a word that only joins, unless it is all there is
                if e - i > 1 && (self.fills[i] && !matches!(&*t.tok[i].0, "a" | "an" | "the") || self.fills[e - 1]) || e - i == 1 && self.fills[i] || greedy && e - i > 1 {
                    continue;
                }
                // "uses 3 kWh in 50 hours": the 3 are an amount of energy, and no price of 3
                let energy = |k: usize| t.tok.get(k).is_some_and(|w| matches!(w.0.to_lowercase().as_str(), "kwh" | "wh" | "mwh"));
                let priced = |k: usize| matches!(t.tok[k].0.to_lowercase().as_str(), "at" | "for" | "price" | "cost" | "costs" | "with" | "if" | "when" | "per" | "a" | "is");
                if e - i == 1 && energy(e) && i > 0 && !priced(i - 1) && t.tok[i].0.bytes().all(|b| b.is_ascii_digit() || b == b'.') { continue }
                let mut values = r.hole(t, kind, i, e, 1);
                // What stands there is taken for what it is. Any words are no question of their own
                if greedy || values.iter().any(|v| v.form.is_none()) {
                    values.retain(|v| v.form.is_none());
                }
                // "join a, b, c with dashes" is no question about b and c each
                values.retain(|v| !v.expr.any(&mut |e| e.head_name() == Some("Each")));
                for v in values {
                    let mut g = f.clone();
                    g.args[*h] = Some(v);
                    g.at.push((*at, i));
                    g.held += e - i;
                    self.step(r, t, e, used, &g, out);
                }
            }
        }
    }
    /// Does the word `i` stand by a value, as in "a 10 k resistor" and "petrol costs 1.65"?
    fn beside(&self, t: &Text, i: usize) -> bool {
        let digit = |k: usize| t.tok.get(k).is_some_and(|w| w.0.contains(|c: char| c.is_ascii_digit()));
        let next = |k: usize| (k..t.tok.len()).find(|j| !self.fills[*j]).is_some_and(digit);
        let unit = |k: usize| k > 1 && digit(k - 2) && !self.fills[k - 1];
        digit(i.wrapping_sub(1)) || unit(i) || next(i + 1) || t.tok.get(i + 1).is_some_and(|_| !self.fills[i + 1] && next(i + 2))
    }
    /// Has every value the same word of the wording before it as in the wording itself?
    fn led(&self, f: &Found) -> bool {
        let word = |at: usize| self.shape.lits.iter().any(|l| l.0 == at);
        let mut last = None;
        f.at.iter().all(|(at, _)| {
            if word(*at) { last = Some(*at); return true }
            last == self.shape.lits.iter().map(|l| l.0).filter(|l| l < at).max()
        })
    }
    /// Of several ways to give the values their places, the one that the words themselves tell. None, if they do not.
    fn settle(&self, t: &Text, all: Vec<Found>) -> Vec<Found> {
        let place = |k: usize| self.shape.holes.iter().find(|h| h.0 == k);
        // The preposition in front of each value: agrees, says nothing, or says something else
        let prep = |i: usize| i.checked_sub(1).map(|j| t.tok[j].0.as_str()).or(Some("")).map(|w| if matches!(w, "a" | "an" | "the") && i > 1 { t.tok[i - 2].0.as_str() } else { w }).unwrap_or("");
        let kin = |w: &str| if w == "into" { "to" } else { w }.to_string();
        let judge = |f: &Found| {
            let (mut agree, mut missing) = (0, 0);
            for (at, i) in &f.at {
                let Some((_, _, own)) = place(*at) else { continue };
                let p = kin(prep(*i));
                let mine = own.iter().any(|o| kin(o) == p);
                let strong = |w: &str| STRONG.contains(&w);
                if !mine && (strong(&p) && !(own.is_empty() && p != "from") || WEAK.contains(&&*p) && !own.is_empty() && own.iter().all(|o| strong(&kin(o)))) {
                    return None;
                }
                missing += (!mine && !strong(&p) && own.iter().any(|o| strong(o))) as usize;
                agree += (mine && (strong(&p) || WEAK.contains(&&*p))) as usize;
            }
            let order: Vec<usize> = f.at.iter().map(|x| x.0).collect();
            let ordered = order.windows(2).all(|w| w[0] < w[1]);
            (missing < 2 && (ordered || !self.greedy)).then_some((ordered, agree))
        };
        let mut v: Vec<(bool, usize, Found)> = all.into_iter().filter_map(|f| judge(&f).map(|(o, a)| (o, a, f))).collect();
        // Two values of one kind can change places
        let kinds: Vec<usize> = self.shape.holes.iter().map(|h| self.form.holes()[h.1].1).collect();
        let twins = kinds.iter().enumerate().any(|(k, a)| kinds[..k].contains(a));
        let starts = |f: &Found| f.at.iter().filter(|x| place(x.0).is_some()).map(|x| (x.0, x.1)).collect::<Vec<_>>();
        let several = v.iter().any(|x| starts(&x.2).iter().map(|s| s.0).ne(starts(&v[0].2).iter().map(|s| s.0)));
        if twins || several {
            let most = v.iter().map(|x| x.1).max().unwrap_or(0);
            v.retain(|x| x.0 || x.1 == most && most == self.shape.holes.len());
            if v.iter().any(|x| x.0) {
                v.retain(|x| x.0);
            } else {
                // "Profit buying at 60 and selling at 48": each value belongs to the word of the wording that stands before it
                let kept: Vec<bool> = v.iter().map(|x| self.led(&x.2)).collect();
                if kept.contains(&true) {
                    let mut kept = kept.into_iter();
                    v.retain(|_| kept.next() == Some(true));
                }
            }
            // Who is who cannot be told, and a guess would look like an answer
            let args = |f: &Found| f.args.iter().map(|a| a.as_ref().map(|r| r.expr.to_string())).collect::<Vec<_>>();
            if twins && v.iter().any(|x| args(&x.2) != args(&v[0].2) && starts(&x.2).iter().map(|s| s.1).eq(starts(&v[0].2).iter().map(|s| s.1))) {
                return vec![];
            }
        }
        // A shorter value has left something to the words that only join
        let most = v.iter().map(|x| x.2.held).max().unwrap_or(0);
        v.into_iter().map(|x| x.2).filter(|f| f.held == most).collect()
    }
}
