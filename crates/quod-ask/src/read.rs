//! The order in which the text is offered to the readers.
//!
//! 1. Several lines are somebody's working, if quod-work can follow them.
//! 2. A word and a colon in front ("maths:", "facts:", "dates:") names the reader.
//! 3. Input in the language goes to the evaluator.
//! 4. `wording::turn` rewrites what would be misread, such as 6x^2/2x, and the page shows it.
//! 5. Texts that mean two things are settled by the list in `school`, one rule each.
//! 6. Phrases of this crate, then everyday questions, then facts, then school notation. All but the last account for
//!    every word of the text; the last refuses words that it does not know. The first one that understands the text
//!    answers. If the evaluator also reads it and gets another number, the page links to that reading.
//! 7. The same with the words in another order or in other words (`others`), then with misspelt words corrected, which the page shows.
//! 8. Otherwise the page says why there is no answer, or names what was not understood, and offers questions that work.
use crate::adapt;
use crate::cards::{self, Task};
use crate::found::*;
use crate::page::*;
use crate::teller::Said;
use crate::words::{self, respell, tidy};
use crate::{calc, claims, everyday, family, fields, graph, laws, lines, matrix, methods, numbers, school, sets, suggest, sums, topics, wording, Brain, Context};
use quod_engine::{natural, numeric};
use quod_expr::Expr;
use std::collections::VecDeque;

/// Longer texts than this are not questions.
const LONGEST: usize = 20_000;
/// Phrases are matched against texts of so many words.
const WORDS: usize = 60;

pub fn open(text: &str, cx: &Context, brain: &mut dyn Brain) -> (Page, VecDeque<Task>) {
    match find(text, cx, brain) {
        Ok(f) => page(text, f),
        Err(m) => (Page { problem: Some(suggest::problem(text, m, cx, brain)), ..Page::of(text) }, VecDeque::new()),
    }
}
/// The page of what was found, and the cards that are still to come.
pub fn page(text: &str, mut f: Found) -> (Page, VecDeque<Task>) {
    let tasks = cards::plan(&mut f);
    if let Some(c) = f.code.take().filter(|c| c.len() < 2000 && known(c)) {
        f.cards.push(Card::new("code", "For the notebook", Body::Code(c)));
    }
    // A decimal that only repeats the result says nothing
    let number = |t: &str| t.trim_start_matches('-').chars().all(|c| c.is_ascii_digit() || c == '.');
    if let Some(a) = f.answer.as_mut().filter(|a| a.lines.first().is_some_and(|l| l.text.ends_with('°') || a.decimal.as_ref().is_some_and(|d| *d == l.text || number(&l.text) && l.text.len() > d.len()))) {
        a.decimal = None;
    }
    let fraction = words::has_word(text, &["fraction", "fractions", "mixed", "rational"]);
    // In the language 1/4 and 0.25 are different numbers, and the answer is the one that was asked for
    if !fraction && !natural::coded(text) && text.as_bytes().windows(3).any(|w| w[0].is_ascii_digit() && w[1] == b'.' && w[2].is_ascii_digit()) {
        in_decimals(&mut f);
    }
    if let Some(e) = f.reading.math.as_ref().filter(|_| f.reading.text.contains("Quantity[")) {
        f.reading.text = f.reading.text.replace(&e.to_string(), &Piece::from(e).text);
    }
    (Page { reading: f.reading, answer: f.answer, cards: f.cards, more: !tasks.is_empty(), ..Page::of(text) }, tasks)
}
/// Whoever types 12.50 * 3 wants 37.5 and not 75/2. The arithmetic was exact, and so is a decimal that ends.
fn in_decimals(f: &mut Found) {
    let short = |e: &Expr| e.as_rat().filter(|r| !r.is_int() && crate::numbers::finite(r)).map(|r| crate::numbers::plain(&r)).filter(|t| t.len() <= 14);
    let number = |t: String| Some(Expr::real(t.parse().ok()?)).filter(|e| e.to_string() == t);
    if let Some(e) = f.reading.math.take() {
        let shown = e.rebuild_with(&|x| short(x).and_then(number), &mut |x| x);
        f.reading.text = f.reading.text.replace(&plain(&e.to_string()), &plain(&shown.to_string()));
        f.reading.math = Some(shown);
    }
    let Some(a) = f.answer.as_mut().filter(|a| a.unit.is_none() && a.lines.len() == 1) else { return };
    let Some(t) = a.value.as_ref().filter(|v| a.lines[0].math.as_ref() == Some(v)).and_then(short) else { return };
    a.decimal = None;
    // The row that said the same as a decimal says the fraction now
    let whole = std::mem::replace(&mut a.lines, vec![Piece { math: number(t.clone()), text: t.clone() }]);
    for r in f.cards.iter_mut().filter_map(|c| if let Body::Rows(v) = &mut c.body { Some(v) } else { None }).flatten().filter(|r| r.value.text == t) {
        (r.label, r.value) = ("Fraction".into(), whole[0].clone());
    }
}
/// Can the evaluator behind the notebook run this? Pictures other than Plot and some transforms exist only here so far.
fn known(code: &str) -> bool {
    let missing = |e: &Expr| e.head_name().is_some_and(|h| h.starts_with(|c: char| c.is_ascii_uppercase()) && h != "List" && !quod_engine::names::known(h));
    quod_expr::parse(code).is_ok_and(|e| !e.any(&mut |t| missing(t)))
}
/// Does this question have an answer with something in it?
pub fn works(q: &str, cx: &Context, brain: &mut dyn Brain) -> bool {
    let mut b = brain.fresh();
    let (r, _) = quod_num::work::limited(400_000_000, || find(q, cx, b.as_mut()));
    r.is_ok_and(|f| f.answer.as_ref().is_some_and(|a| !a.lines.is_empty() && (a.grade.is_badge() || a.grade == Grade::ESTIMATE || a.grade == Grade::NO_CLAIM && a.value.is_some())) || f.cards.iter().any(|c| matches!(c.body, Body::Plot(_))))
}
pub fn find(text: &str, cx: &Context, brain: &mut dyn Brain) -> Result<Found, String> {
    let raw = text.trim();
    if raw.is_empty() {
        return Err("Type a question, a formula or a few lines of your working".into());
    }
    if raw.len() > LONGEST {
        return Err("This text is too long for one question".into());
    }
    if let Some(r) = adapt::working(raw) {
        return r;
    }
    for (names, k) in [(&["maths:", "math:"][..], 0), (&["facts:", "fact:"], 1), (&["dates:", "everyday:"], 2)] {
        if let Some(r) = names.iter().find_map(|n| raw.to_lowercase().starts_with(n).then(|| raw[n.len()..].trim())) {
            let (t, _) = tidy(r);
            return match k {
                0 => adapt::engine(&t, brain),
                1 => adapt::facts(&t).unwrap_or_else(|| Err("There is no such fact here".into())),
                _ => adapt::life(&t, cx).unwrap_or_else(|| Err("This is not an everyday question that can be answered here".into())),
            };
        }
    }
    // A chemical equation has an arrow, as a rule of the language has
    if raw.contains("->") {
        if let Some(Ok(f)) = adapt::facts(raw) {
            return Ok(f);
        }
    }
    let logic = words::has_word(raw, &["truth", "tautology", "contradiction"]);
    // The sign of LaTeX, unless it stands in a text
    let latex = raw.split('"').step_by(2).any(|t| t.contains('\\'));
    if natural::coded(raw) && !logic && !latex && !raw.starts_with("[[") && !raw.contains("([[") {
        // u[n] and the integral sign look like the language, but occur in questions as well
        if let Some(Ok(f)) = fields::lettered(raw, brain).or_else(|| methods::transforms(raw)) {
            return Ok(f);
        }
        return adapt::engine(raw, brain);
    }
    // 0x1F is a number in base 16. How to turn it into another base is a question of its own
    if let Some((u, said)) = natural::prefixed(raw) {
        // In a sum the numbers have their values first: 0x10 + 0x1 in hex is not 0 times 10
        let sum = [" + ", " - ", " * ", " / "].iter().any(|s| raw.contains(s));
        if let Some(f) = numbers::bases(&tidy(if sum { &u } else { raw }).0) {
            return Ok(f);
        }
        return find(&u, cx, brain).map(|f| said.into_iter().fold(f, |f, n| f.as_usual(n)));
    }
    // 0b102 would be 0 times b102
    if let Some(w) = raw.split(|c: char| !c.is_alphanumeric()).find(|w| ["0b", "0B", "0o", "0O", "0x", "0X"].iter().any(|p| w.strip_prefix(p).is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit())))) {
        let (base, digits) = match w.as_bytes()[1] { b'b' | b'B' => (2, "0 and 1"), b'o' | b'O' => (8, "0 to 7"), _ => (16, "0 to 9 and a to f") };
        return Err(format!("{w} begins like a number in base {base}, which has only the digits {digits}"));
    }
    // Before x becomes a times sign
    if let Some(r) = everyday::size_in(raw) {
        return r;
    }
    let (mut t, mut notes) = tidy(raw);
    let mut by = None;
    if let Some(s) = wording::turn(&t) {
        t = s.text;
        notes.extend(s.notes);
        by = s.by;
    }
    notes.extend(wording::assumed(&t));
    let t = school::word_order(&t).unwrap_or(t);
    if let Some(m) = wording::empty(&t) {
        return Err(m);
    }
    let mut first = None;
    match all(&t, cx, brain) {
        Ok(mut f) => {
            f.reading.by.extend(by);
            return Ok(wording::school_rows(notes.into_iter().fold(f, |f, n| f.as_usual(n)), &t));
        }
        Err(m) => first = first.or(m),
    }
    // 0.45... goes on in a way that nobody can see, and no other wording may cut that off
    if t.split("...").any(|p| t.contains("...") && p.trim_end_matches(|c: char| c.is_ascii_digit()).ends_with('.') && p.ends_with(|c: char| c.is_ascii_digit())) {
        return Err(first.unwrap_or_default());
    }
    for q in others(&t) {
        let q = school::word_order(&q).unwrap_or(q);
        if let Ok(f) = all(&q, cx, brain) {
            let mut f = notes.into_iter().fold(f, |f, n| f.as_usual(n));
            f.reading.by.extend(by);
            f.reading.retold(Said::of(&t, &q));
            return Ok(f);
        }
    }
    if let Some((u, fixed)) = respell(&t) {
        let again = std::iter::once(u.clone()).chain(others(&u));
        for q in again {
            if let Ok(mut f) = all(&q, cx, brain) {
                f.reading.corrected = fixed;
                f.reading.by.extend(by);
                f.reading.retold(Said::of(&u, &q));
                return Ok(f);
            }
        }
    }
    Err(wording::decline(&t).or(first).unwrap_or_default())
}
/// Only what the text says as it stands, for one of many wordings of a question.
pub fn alone(text: &str, cx: &Context, brain: &mut dyn Brain) -> Option<Found> {
    let (t, notes) = tidy(text);
    let t = school::word_order(&t).unwrap_or(t);
    all(&t, cx, brain).ok().map(|f| notes.into_iter().fold(f, |f, n| f.as_usual(n)))
}
/// The same question in other words
fn others(t: &str) -> Vec<String> {
    if wording::nothing(t).is_some() {
        return vec![];
    }
    [claims::rephrase(t), wording::rephrase(t), everyday::rephrase(t), school::rephrase(t)].concat()
}
/// A reader with answers of its own, and a sentence that it is the first to read.
pub(crate) struct Asker {
    pub name: &'static str,
    pub specimen: &'static str,
    pub read: fn(&str, &Context, &mut dyn Brain) -> Reply,
}
/// They get the text one after the other. `all` has those that stand in front of them for a reason and behind them.
pub(crate) const ASKERS: &[Asker] = &[
    Asker { name: "claims", specimen: "is 12/18 = 2/3", read: claims::read },
    Asker { name: "wording", specimen: "30 mpg in l/100km", read: |t, _, b| wording::read(t, b) },
    Asker { name: "story", specimen: "Anna has twice as many books as Tim. Together they have 36 books. How many books does Anna have?", read: |t, _, b| crate::story::read(t, b) },
    Asker { name: "graph", specimen: "plot 1/x", read: |t, _, b| graph::read(t, b) },
    Asker { name: "numbers", specimen: "lowest common multiple of 6, 8 and 15", read: |t, _, b| numbers::read(t, b) },
    Asker { name: "sets", specimen: "all subsets of {1,2,3}", read: |t, _, _| sets::read(t) },
    Asker { name: "lines", specimen: "distance between (1,2,3) and (4,6,3)", read: |t, _, _| lines::read(t) },
    Asker { name: "matrix", specimen: "inverse of {{2, 1}, {5, 3}}", read: |t, _, b| matrix::read(t, b) },
    Asker { name: "laws", specimen: "bmi 80 kg 1.80 m", read: |t, _, _| laws::read(t) },
    Asker { name: "sums", specimen: "does the harmonic series converge", read: |t, _, b| sums::read(t, b) },
    Asker { name: "calc", specimen: "(xy)^2 at x=2, y=3", read: |t, _, b| calc::read(t, b) },
    Asker { name: "methods", specimen: "solve x = 2 mod 3, x = 3 mod 5", read: |t, _, b| methods::read(t, b) },
    Asker { name: "fields", specimen: "bernoulli equation y' + y = y^2", read: |t, _, b| fields::read(t, b) },
    Asker { name: "everyday", specimen: "divide 130 euros in the ratio 60:40", read: |t, _, _| everyday::read(t) },
    Asker { name: "topics", specimen: "time to fall 45 m", read: |t, _, _| topics::read(t) },
    Asker { name: "sentences", specimen: "how do i calculate a percentage", read: |t, _, _| crate::sentences::read(t) },
];
/// Every reader in turn. The error is the first reason given by a reader that knew the words, if one did.
fn all(t: &str, cx: &Context, brain: &mut dyn Brain) -> Result<Found, Option<String>> {
    if t.is_empty() {
        return Err(None);
    }
    if let Some(m) = wording::nothing(t) {
        return Err(Some(m));
    }
    let mut why = None;
    let mut take = |r: Reply| match r {
        Some(Ok(f)) => Some(f),
        Some(Err(m)) => {
            why.get_or_insert(m);
            None
        }
        None => None,
    };
    if let Some(f) = take(school::ambiguous(t, cx, brain)).or_else(|| take(family::read(t))) {
        return Ok(f);
    }
    // u(t - 1) is a step here and not u times (t - 1), so nobody else may read it
    if let Some(r) = methods::delayed(t) {
        return r.map_err(Some);
    }
    let polite = natural::courtesy(t).to_string();
    let texts = if polite == t || polite.is_empty() { vec![t.to_string()] } else { vec![t.to_string(), polite] };
    if t.split(' ').count() <= WORDS {
        for t in &texts {
            if let Some(f) = ASKERS.iter().find_map(|a| take((a.read)(t, cx, brain))) {
                return Ok(f);
            }
        }
    }
    // Everyday questions. Dates get an order that cannot be misread first.
    let dated = school::dates(t, cx.day_first);
    let (day, said, links) = dated.unwrap_or((t.to_string(), vec![], vec![]));
    // "60 km / 1.5 h" is arithmetic with units. What the reader of travel questions cannot make of it does not count
    let refused = |r: &Result<Found, String>| r.is_err() && quod_engine::units::calculate(t).is_some_and(|c| c.is_ok());
    if let Some(mut f) = take(adapt::life(&day, cx).filter(|r| !refused(r))) {
        said.into_iter().for_each(|n| f.reading.conventions.push(n));
        if let Some((a, sign, p)) = school::percent_added(t) {
            f.reading.conventions.push(format!("{p}% means {p}% of {a}"));
            f.reading.others.push(Link::new(format!("{a} {sign} {p}/100"), format!("maths: {a} {sign} {p}/100")));
        }
        f.reading.others.extend(links);
        return Ok(second(f, t, brain));
    }
    if let Some(f) = take(adapt::facts(t)) {
        return Ok(f);
    }
    // A reader that knew the words but had to refuse is not overruled by a formula made of the same letters. An equation is
    // a formula all the same: PV = nRT is not a present value.
    if let Some(m) = why.as_ref().filter(|_| !t.contains('=')) {
        return Err(Some(m.clone()));
    }
    if let Some(m) = wording::no_formula(t) {
        return Err(Some(m));
    }
    let r = match school::functions(t) {
        Some(e) => adapt::expression(&e, brain),
        None => adapt::engine(t, brain),
    };
    match r {
        Ok(mut f) => {
            for (n, l) in school::conventions(t) {
                if !n.is_empty() {
                    f.reading.conventions.push(n);
                }
                f.reading.others.push(l);
            }
            Ok(f)
        }
        // The reader that knew the words knows the better reason
        Err(m) => Err(Some(why.unwrap_or(m))),
    }
}
/// The evaluator's opinion on a question that another reader answered: a proof if it agrees, a link if it does not.
fn second(mut f: Found, t: &str, brain: &mut dyn Brain) -> Found {
    if natural::interpret(t).is_err() {
        return f;
    }
    let number = |a: &Answer| a.value.as_ref().filter(|v| school::is_number(v)).cloned();
    let Some(mine) = f.answer.as_ref().and_then(number) else { return f };
    let Ok(g) = adapt::engine(t, brain) else { return f };
    let Some(b) = g.answer.as_ref().filter(|a| a.grade.is_badge()) else { return f };
    let Some(theirs) = number(b) else { return f };
    let near = |a: &Expr, b: &Expr| numeric::real(a).zip(numeric::real(b)).is_some_and(|(a, b)| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()));
    if near(&mine, &theirs) {
        if let (Some(a), "proved") = (&mut f.answer, b.grade.name()) {
            if a.grade == Grade::EXACT {
                (a.grade, a.reason) = (b.grade, b.reason.clone());
            }
        }
        f.code = f.code.or(g.code);
    } else if words::has_word(t, &["p", "z"]) || near(&mine, &quod_engine::arith::div(&theirs, &Expr::from(100i64))) {
        // P(X > 1.96) is a probability and never a product, and 50% is the 1/2 that is already there
    } else {
        let line = b.lines.first().map_or(String::new(), |l| l.text.clone());
        f.reading.others.push(Link::new(format!("{} = {line}", g.reading.text), format!("maths: {t}")));
    }
    f
}
