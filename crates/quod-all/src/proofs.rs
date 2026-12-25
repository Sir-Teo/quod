//! Statements at the door: "prove that ...", "is it true that ...", "if ... then ...", and an equality that is a rule or a
//! common mistake. `quod-prove` answers them. An equation to be solved stays one, with a link to the other reading.
use quod_ask::{Answer, Asked, Body, Brain, Card, Credit, Grade, Link, Page, Piece, Problem, Reading, Row, Step, Taken};
use quod_expr::Expr;
use quod_host::System;
use quod_num::Rat;
use quod_prove::{laws::Given, statement::*, File, Judged, Outcome, Read};

/// The answers of the older readers that settle a claim, and are no solution of an equation
fn verdict(p: &Page) -> bool {
    p.answer.as_ref().is_some_and(|a| a.lines.first().is_some_and(|l| ["Yes", "No", "True", "False", "true", "false"].iter().any(|w| l.text.strip_prefix(w).is_some_and(|r| !r.starts_with(char::is_alphanumeric)))))
}
/// The page about a statement. `old` is how a text would be answered without this. None if it is no statement, or an equation
/// that people want solved.
pub fn ask(s: &System, text: &str, brain: &mut dyn Brain, old: &mut dyn FnMut(&str, &mut dyn Brain) -> Asked) -> Option<Asked> {
    let t = text.trim();
    if t.len() > 600 || t.contains('\n') { return None }
    if let Some(p) = figure(t, brain, old).or_else(|| denser(t)) { return Some(Asked::done(p)) }
    let low = t.to_lowercase();
    // Words that ask about a statement and nothing else
    let words = ["prove", "proof", "show that", "is it true", "verify", "can you prove", "does it hold", "true or false"].iter().any(|w| low.starts_with(w));
    match quod_prove::read(t)? {
        Read::Done(j) => {
            if let Outcome::Unread(w) = &j.outcome {
                // "what is x if 4x = 36" and "sum of 1/k for k = 1 to infinity" have an if or a for, and are no statements
                let formulas = sides(t);
                if w.len() > 1 && w.chars().all(|c| c.is_ascii_uppercase()) { return Some(Asked::done(unread(t, w))) }
                if !words && (t.contains('[') || !formulas.as_ref().is_some_and(|(a, b)| rule(a, b))) { return None }
                let mut o = old(t, brain);
                // "verify that y = sin(x) is a solution of y'' + y = 0" has a reader of its own. A list of solutions is no answer to "prove"
                if verdict(&o.page) || o.page.answer.as_ref().is_some_and(|a| !a.title.starts_with("Solution")) { return Some(o) }
                // The claim itself is what the older readers know under the words around it
                if let Some((a, b)) = formulas {
                    let c = old(&format!("is {a} = {b} right"), brain);
                    if verdict(&c.page) { o = c; o.page.query = t.into(); return Some(o) }
                }
                return Some(Asked::done(unread(t, w)));
            }
            // 1/2x = x/2 is a rule in one of its two readings, so it matters which one is meant. 1/2x = 5 is solved
            if let (Outcome::AskedBack(a, b), false) = (&j.outcome, words) {
                let rule = |t: &String| matches!(quod_prove::judge(t).map(|j| j.outcome), Some(Outcome::Proved(_) | Outcome::TrueIf(..)));
                if !rule(a) && !rule(b) { return None }
            }
            Some(Asked::done(page(s, t, j)))
        }
        Read::Open(st, asked) => {
            // Whether 97 is prime is settled by a test that has no proof file
            if let (true, Claim::Prime(n)) = (st.letters.is_empty() && st.given.is_empty(), &st.claim) { return Some(old(&format!("is {n} prime"), brain)) }
            // Sums of numbers have an older reader that says more about them
            if st.letters.is_empty() && !words && matches!(st.claim, Claim::Rel(..)) || !asked && !plain(&st) { return None }
            // "n is even" and "x is an integer" suppose something about a letter
            if let Claim::Rest { of: e, .. } | Claim::Whole(e) | Claim::Prime(e) = &st.claim {
                if e.as_sym().is_some_and(|x| t.starts_with(&format!("{x} is "))) { return None }
            }
            // "x is 2" and "x^2 = 4 for x > 0" say something about an x that is to be found
            let looked_for = !words && !["is ", "if "].iter().any(|w| low.starts_with(w)) && st.letters.len() == 1 && !st.has(DOTS) && matches!(st.claim, Claim::Rel(Rel::Eq, ..));
            let j = quod_prove::settle(st, asked);
            if looked_for && matches!(j.outcome, Outcome::False(..) | Outcome::CannotTell(_)) { return None }
            if !asked {
                // An equation that does not always hold is one to solve or to draw, and a = b = 3 gives values, unless it looks like a rule that somebody has wrong
                let claimed = j.statement.as_ref().is_some_and(|s| match &s.claim { Claim::Rel(r, a, b) => s.has(DOTS) || mistake(a) || mistake(b) || *r != Rel::Eq && rule(a, b), Claim::And(..) | Claim::Or(..) => false, _ => true });
                match j.outcome { Outcome::Proved(_) | Outcome::TrueIf(..) => {} Outcome::False(..) if claimed => {} _ => return None }
            }
            if matches!(j.outcome, Outcome::CannotTell(_)) {
                let o = old(t, brain);
                if verdict(&o.page) { return Some(o) }
            }
            Some(Asked::done(page(s, t, j)))
        }
    }
}
/// The question that asks whether an equation holds always, for the page that solves it
pub fn other(text: &str) -> Option<Link> {
    let t = text.trim();
    if t.len() > 200 || !t.contains('=') { return None }
    match quod_prove::read(t)? {
        Read::Open(st, false) if !st.letters.is_empty() && matches!(&st.claim, Claim::Rel(Rel::Eq, a, b) if a.as_sym().is_none() && b.as_sym().is_none()) => Some(Link::new("a claim about all numbers", format!("is it true that {t}"))),
        _ => None,
    }
}
fn letters(e: &Expr) -> Vec<String> {
    let mut v: Vec<String> = e.variables().iter().map(|x| x.to_string()).collect();
    v.sort();
    v
}
fn sides(t: &str) -> Option<(Expr, Expr)> {
    let t = ["prove that ", "show that ", "is it true that ", "prove ", "verify that ", "is "].iter().find_map(|w| t.get(..w.len()).filter(|p| p.eq_ignore_ascii_case(w)).map(|_| &t[w.len()..])).unwrap_or(t);
    let (a, b) = t.trim_end_matches(['?', '.', ' ']).split_once('=')?;
    Some((quod_expr::parse_math(a.trim_end_matches('=')).ok()?, quod_expr::parse_math(b.trim_start_matches('=')).ok()?))
}
/// Do both sides speak of the same letters, and neither is a letter or number alone? y = 2 x and x^2 + y^2 = 25 are curves
fn rule(a: &Expr, b: &Expr) -> bool { !a.is_atom() && !b.is_atom() && letters(a) == letters(b) && letters(a).len() > 1 }
/// Is this worth a try as a rule although nobody said that it is a claim?
fn plain(s: &Statement) -> bool {
    if !s.given.is_empty() { return true }
    match &s.claim {
        Claim::Rel(Rel::Eq, a, b) => s.has(DOTS) || !a.is_atom() && !b.is_atom() && letters(a) == letters(b),
        Claim::Rel(_, a, b) => a.as_sym().is_none() && b.as_sym().is_none(),
        _ => true,
    }
}
/// (a + b)^2, 1/(a + b) and sqrt(a + b) are what people take apart wrongly. x y = x + y has nothing like it, and is a curve
fn mistake(e: &Expr) -> bool {
    e.any(&mut |t| matches!(t.head_name(), Some("Power" | "Sqrt")) && t.args()[0].head_name() == Some("Plus") && t.args()[0].variables().len() > 1)
}
fn unread(t: &str, w: &str) -> Page {
    let known = ["sin", "cos", "tan", "log", "exp", "abs", "ln"].contains(&w);
    let message = if known { format!("Quod can't prove statements with {w} yet, and found nothing that settles this one") } else { format!("The word \"{w}\" was not understood in this statement") };
    let solve = sides(t).and_then(|(a, b)| { let x = letters(&a).into_iter().chain(letters(&b)).next()?; Some(Link::new(format!("Solve it for {x}"), format!("solve {} for {x}", bare(t)))) }).filter(|_| known);
    Page { reading: Reading { area: "Proofs", text: t.into(), ..Reading::default() }, problem: Some(Problem { message, word: Some(w.into()), nearest: solve.into_iter().collect() }), ..Page::of(t) }
}
fn line(s: Option<&Statement>, reading: &str) -> Piece {
    match s {
        Some(s) if s.given.len() == s.added => match s.claim.formula() { Some(e) => Piece { text: s.claim.say(), math: Some(e) }, None => s.claim.say().into() },
        Some(s) => format!("If {}, then {}", s.given[s.added..].iter().map(Claim::say).collect::<Vec<_>>().join(" and "), s.claim.say()).into(),
        None => reading.to_string().into(),
    }
}
fn formula(c: &Claim) -> Piece { Piece { text: c.say(), math: c.formula() } }
fn page(s: &System, t: &str, j: Judged) -> Page {
    let mut p = Page { reading: Reading { area: "Proofs", text: j.reading.clone(), ..Reading::default() }, ..Page::of(t) };
    let st = j.statement.as_ref();
    // Whoever typed only an equation may want it solved
    if let (false, Some(Claim::Rel(r, ..)), Some(x)) = (j.asked, st.filter(|s| !s.has(DOTS)).map(|s| &s.claim), st.and_then(|s| s.letters.first())) {
        p.reading.others.push(Link::new(format!("an {} for {}", if *r == Rel::Eq { "equation" } else { "inequality" }, x.name), format!("solve {t} for {}", x.name)));
    }
    let answer = |title: &str, lines: Vec<Piece>, grade: Grade, reason: &str, conditions: Vec<Piece>| Some(Answer { title: title.into(), lines, value: None, decimal: None, unit: None, grade, reason: reason.into(), conditions });
    match &j.outcome {
        Outcome::Proved(f) | Outcome::TrueIf(_, f) | Outcome::Follows(_, f) => {
            // The grade comes from the file that is offered, checked here once more
            let Some((proof, said)) = quod_check::Proof::file(&f.text).filter(|p| p.1 == f.said) else {
                p.problem = Some(Problem { message: "The checker refused the proof, so there is no answer".into(), word: None, nearest: vec![] });
                return p;
            };
            let grade = Grade::proved(&proof);
            p.answer = match &j.outcome {
                Outcome::TrueIf(c, _) => answer("True, where both sides have a value", vec![line(st, &j.reading)], grade, "A separate checker accepted the proof file below, with this condition", c.iter().map(formula).collect()),
                Outcome::Follows(given, _) => {
                    let r = answer("Follows", vec![line(st, &capital(&j.reading))], grade, "It follows from what is named below, and is only as right as that. A separate checker accepted the steps", vec![]);
                    rests_on(&mut p, given);
                    r
                }
                _ => answer("Proved", vec![line(st, &j.reading)], grade, "A separate checker accepted the proof file below", vec![]),
            };
            if said.condition == Some(false) { p.cards.push(Card::new("notes", "Notes", Body::Notes(vec!["No numbers were found that fit the conditions. If there are none, this says nothing".into()]))); }
            if !f.notes.is_empty() { p.cards.push(Card::new("steps", "Why", Body::Steps(f.notes.iter().map(Step::words).collect()))); }
            p.cards.push(taken(f));
        }
        Outcome::False(v, sides) => {
            let at = v.iter().map(|(x, r)| format!("{x} = {r}")).collect::<Vec<_>>().join(" and ");
            let mut lines: Vec<Piece> = vec![];
            let fits = if st.is_some_and(|s| !s.given.is_empty()) { ", which fits the condition," } else { "" };
            lines.push(match (sides, st.map(|s| &s.claim)) {
                (Some((l, r)), _) if v.is_empty() => format!("The left side is {l} and the right side is {r}"),
                (Some((l, r)), _) => format!("For {at}{fits} the left side is {l} and the right side is {r}"),
                (None, Some(c)) if v.is_empty() => format!("It does not hold{}", why(c, v)),
                (None, Some(c)) => format!("For {at}{fits} it does not hold{}", why(c, v)),
                _ => format!("For {at}{fits} it does not hold"),
            }.into());
            p.answer = answer("False", lines, Grade::EXACT, if v.is_empty() { "Worked out exactly" } else { "Worked out exactly for these numbers. One case where it fails is enough" }, vec![]);
            if let Some(Claim::Rel(Rel::Eq, a, b)) = st.filter(|s| s.given.is_empty()).map(|s| &s.claim) {
                let d = Expr::call("Expand", vec![Expr::call("Subtract", vec![a.clone(), b.clone()])]);
                if let Some(d) = s.kernel().answer(&d, quod_host::page::limits(5_000_000)).value().ok().filter(|d| d.leaves() < 40 && !d.variables().is_empty()) {
                    p.cards.push(Card::new("difference", "How far apart they are", Body::Rows(vec![Row { label: "Left side minus right side".into(), value: d.into(), grade: Grade::EXACT, query: None }])));
                }
            }
        }
        Outcome::DoesNotFollow { given, values, left, right } => {
            p.answer = answer("Does not follow", vec![format!("For {values}: it is {left}, and not {right}").into()], Grade::EXACT, "These numbers fit everything named below, and the statement is wrong for them", vec![]);
            rests_on(&mut p, given);
        }
        Outcome::CannotTell(why) => p.problem = Some(Problem { message: format!("I can't tell. {why}"), word: None, nearest: vec![] }),
        Outcome::Unread(w) => return unread(t, w),
        Outcome::AskedBack(a, b) => {
            p.reading.text = t.into();
            p.problem = Some(Problem { message: "This can be read in two ways. Which one do you mean?".into(), word: None, nearest: [a, b].map(|q| Link::new(q.clone(), format!("is it true that {q}"))).into() });
        }
    }
    p
}
fn capital(t: &str) -> String { let mut c = t.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }
/// 1681 = 41 * 41 is no prime
fn why(c: &Claim, v: &Values) -> String {
    let at = |e: &Expr| value(e, v);
    match c {
        Claim::Prime(e) => at(e).and_then(|r| { let n = r.to_i64()?; let p = (2..).take_while(|p| p * p <= n).find(|p| n % p == 0)?; Some(format!(": {n} = {p} * {}", n / p)) }).unwrap_or_default(),
        Claim::Rest { of, by, .. } => at(of).map_or(String::new(), |r| format!(": {r} leaves the remainder {} when divided by {by}", r.num().div_floor(&(*by).into()).1)),
        Claim::Whole(e) => at(e).map_or(String::new(), |r| format!(": this gives {r}")),
        Claim::NoRoot(n) => (0..=*n).take_while(|r| r.saturating_mul(*r) <= *n).find(|r| r * r == *n).map_or(String::new(), |r| format!(": √{n} = {r}")),
        _ => String::new(),
    }
}
/// The laws and figures behind an answer. Nobody may take our wording of a law for the law
fn rests_on(p: &mut Page, given: &[Given]) {
    let rows = given.iter().filter(|g| !g.name.ends_with("is a real number")).map(|g| Row { label: format!("{} ({})", capital(&g.name), g.kind), value: if g.says.is_empty() { "supposed".into() } else { Piece::from(g.says.clone()) }, grade: Grade::NO_CLAIM, query: None });
    p.cards.push(Card::new("rests", "It rests on", Body::Rows(rows.collect())));
    let mut notes: Vec<String> = vec![];
    if given.iter().any(|g| g.more.contains("nobody yet")) { notes.push("No person has compared our wording of these laws with their sources yet".into()); }
    for g in given { let n = format!("{}. {}", capital(&g.name), g.more.replace(" Our wording was read by: nobody yet.", "")); if !g.more.is_empty() && !notes.contains(&n) { notes.push(n); } }
    if !notes.is_empty() { p.cards.push(Card::new("notes", "Notes", Body::Notes(notes))); }
}
fn taken(f: &File) -> Card {
    let mut files = vec![Taken { name: "statement.proof", about: format!("the proof in {} step{}, for a small program that checks it", f.steps, if f.steps == 1 { "" } else { "s" }), text: f.text.clone() }];
    // Lean files of long proofs are very long, and Lean takes minutes for them
    if let Some(t) = quod_prove::lean::lean(&f.text).filter(|t| t.len() < 1_000_000) { files.push(Taken { name: "statement.lean", about: "the same for Lean 4, a proof checker of other people".into(), text: t }); }
    Card::new("proof", "Check it yourself", Body::Files { said: f.said.to_string(), files })
}

// ---------- figures ----------
fn bare(t: &str) -> &str {
    let t = t.trim_end_matches(['?', '.', ' ']);
    let t = ["prove that ", "show that ", "is it true that "].iter().find_map(|w| t.get(..w.len()).filter(|p| p.eq_ignore_ascii_case(w)).map(|_| &t[w.len()..])).unwrap_or(t);
    t.strip_prefix("the ").unwrap_or(t)
}
/// `the population of France is 68 million`: nothing proves a figure. A source says something, and the page says what
fn figure(t: &str, brain: &mut dyn Brain, old: &mut dyn FnMut(&str, &mut dyn Brain) -> Asked) -> Option<Page> {
    let (what, said) = bare(t).rsplit_once(" is ")?;
    if !what.contains(" of ") || what.contains(['=', '<', '>']) { return None }
    let mut words = said.trim_start_matches("about ").split_whitespace();
    let n = Rat::parse(&words.next()?.replace(',', ""))?;
    let by = match words.next() { None => 1, Some("thousand") => 1000, Some("million") => 1_000_000, Some("billion") => 1_000_000_000, _ => return None };
    if words.next().is_some() { return None }
    let mut p = old(what, brain).page;
    let a = p.answer.as_mut().filter(|a| matches!(a.grade.name(), "sourced" | "derived"))?;
    let v = a.value.as_ref()?.as_rat().filter(|v| !v.is_zero())?;
    let n = &n * &Rat::from(by);
    let off = &(&(&v - &n) / &v) * &Rat::from(100);
    a.lines.push(if off.is_zero() { format!("That is {said}, as you said") } else { format!("You said {said}. The source has {:.1} % {}", off.abs().to_f64(), if v > n { "more" } else { "less" }) }.into());
    a.title = "A source says".into();
    a.reason = format!("{}. No proof can show that a figure is right", a.reason.trim_end_matches('.'));
    p.query = t.into();
    Some(p)
}
/// `Germany has more people per km^2 than France`, from two sources for each of the four figures
fn denser(t: &str) -> Option<Page> {
    let (a, b) = [" has more people per km^2 than ", " has more people per km² than ", " has more people per square kilometre than ", " has more people per square kilometer than ", " is more densely populated than "].iter().find_map(|w| bare(t).split_once(w))?;
    let (all, mut credits) = (quod_facts::states("population")?, vec![]);
    let mut one = |n: &str| {
        let c = quod_facts::country(n.trim().trim_start_matches("the ")).ok()??;
        let (own, year) = c.population.split_once('@')?;
        let bank = all.iter().find(|r| r.0 == c.names[0])?;
        let mut say = |id: &str, claim: &str, value: &Rat, valid: String| { let s = quod_facts::sources().iter().find(|s| s.id == id).expect("a source of the table"); credits.push(Credit { claim: format!("{claim} of {}", c.names[0]), value: value.to_string(), valid, source: s.name.into(), licence: s.licence.into(), url: s.url.into(), retrieved: s.retrieved.into() }) };
        let (own, geo, wiki) = (Rat::parse(own)?, Rat::parse(c.areas[0])?, Rat::parse(c.areas[1])?);
        say("wikidata", "population", &own, year.into());
        say("worldbank", "population", &bank.2, bank.3.to_string());
        say("geonames", "area in km²", &geo, String::new());
        say("wikidata", "area in km²", &wiki, String::new());
        Some(quod_prove::laws::Country { name: c.names[0].into(), people: [(own, format!("Wikidata for {year}")), (bank.2.clone(), format!("the World Bank for {}", bank.3))], land: [(geo, "GeoNames".into()), (wiki, "Wikidata".into())] })
    };
    let (a, b) = (one(a)?, one(b)?);
    let mut p = page(crate::shared(), t, quod_prove::laws::denser(&a, &b)?);
    p.cards.push(Card::new("sources", "Sources", Body::Sources(credits)));
    Some(p)
}
