//! Statements at the door: "prove that ...", "is it true that ...", "if ... then ...", and an equality that is a rule or a
//! common mistake. `quod-prove` answers them. An equation to be solved stays one, with a link to the other reading.
use quod_ask::{Answer, Asked, Body, Brain, Card, Credit, Grade, Link, Page, Piece, Problem, Reading, Row, Step, Taken};
use quod_expr::Expr;
use quod_host::System;
use quod_num::Rat;
use quod_graphics::scene::esc;
use quod_prove::{laws::Given, sheet::{Mark, Sheet}, statement::*, File, Judged, Outcome, Read};

/// The answers of the older readers that settle a claim, and are no solution of an equation
fn verdict(p: &Page) -> bool {
    p.answer.as_ref().is_some_and(|a| a.lines.first().is_some_and(|l| ["Yes", "No", "True", "False", "true", "false"].iter().any(|w| l.text.strip_prefix(w).is_some_and(|r| !r.starts_with(char::is_alphanumeric)))))
}
/// The page about a statement. `old` is how a text would be answered without this. None if it is no statement, or an equation
/// that people want solved.
pub fn ask(s: &System, text: &str, brain: &mut dyn Brain, old: &mut dyn FnMut(&str, &mut dyn Brain) -> Asked) -> Option<Asked> {
    let t = text.trim();
    if t.len() > 600 || t.contains('\n') { return None }
    if let Some(p) = triangle(t) { return Some(Asked::done(p)) }
    if let Some(a) = plane(s, t, brain, old) { return Some(a) }
    if let Some(p) = figure(t, brain, old).or_else(|| denser(t)).or_else(|| quantities(t, brain, old)) { return Some(Asked::done(p)) }
    let low = t.to_lowercase();
    // Words that ask about a statement and nothing else
    let words = ["prove", "proof", "show that", "is it true", "verify", "can you prove", "does it hold", "true or false"].iter().any(|w| low.starts_with(w));
    // Over sets such as {1, 2, 3} every value can be tried, also where "for every" and "there is" are mixed: the area logic does that
    if [" in {", "∈{", "∈ {"].iter().any(|w| low.contains(w)) && ["for all ", "for every ", "for each ", "for some ", "there is ", "there exists ", "is there ", "∀", "∃"].iter().any(|w| low.contains(w)) {
        let o = old(t, brain);
        if o.page.answer.is_some() { return Some(o) }
    }
    let Some(read) = quod_prove::read(t) else {
        // "If I start with 50 mg, what remains" asks for something and claims nothing
        if !words && [" what ", " how ", " which ", " when ", " where "].iter().any(|w| low.contains(w)) { return None }
        // The older readers get it first. What they say about a statement that they cannot read helps nobody
        if !words && !["for all ", "for every ", "for any ", "for each ", "for nonzero ", "for positive ", "for negative ", "every ", "if ", "by newton", "there is ", "there are ", "there exists ", "it is not true", "neither ", "exactly one ", "at least one ", "unless ", "why has ", "why does "].iter().any(|w| low.starts_with(w)) && ![" for all ", " for every ", " divides ", " implies ", " only if ", " if and only if ", " iff ", " unless "].iter().any(|w| low.contains(w)) { return None }
        let o = old(t, brain);
        // An area that has read it and refuses knows better than we do why
        if o.page.answer.is_some() || o.page.problem.is_none() || !o.page.reading.text.is_empty() { return Some(o) }
        let message = "This statement was not understood, so nothing is said about it. Statements are read that speak of numbers and letters with =, <, >, \"even\", \"divisible by 6\", \"prime\", \"if ... then\", \"and\", \"or\" and \"for every\"";
        return Some(Asked::done(Page { reading: Reading { area: "Proofs", text: t.into(), ..Reading::default() }, problem: Some(Problem { message: message.into(), word: None, nearest: o.page.problem.map_or(vec![], |p| p.nearest) }), ..Page::of(t) }));
    };
    match read {
        Read::Done(j) => {
            if let Outcome::Unread(w) = &j.outcome {
                // "what is x if 4x = 36" and "sum of 1/k for k = 1 to infinity" have an if or a for, and are no statements
                let formulas = sides(t);
                if w.len() > 1 && w.chars().all(|c| c.is_ascii_uppercase()) { return Some(Asked::done(unread(t, w))) }
                if let (false, Some(_)) = (words, formulas.as_ref().filter(|(a, b)| letters(a).is_empty() && letters(b).is_empty())) { return right(t, brain, old) }
                if !words && (t.contains('[') || !formulas.as_ref().is_some_and(|(a, b)| rule(a, b))) { return None }
                let mut o = old(t, brain);
                // "verify that y = sin(x) is a solution of y'' + y = 0" has a reader of its own. A list of solutions is no answer to "prove"
                if verdict(&o.page) || o.page.answer.as_ref().is_some_and(|a| !a.title.starts_with("Solution")) || o.page.answer.is_none() && !o.page.reading.text.is_empty() { return Some(o) }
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
            // Sums of numbers have an older reader that says more about them, but it takes decimals for rounded and calls 1/3 = 0.3333333333333333 true
            let (numbers, decimals) = (st.letters.is_empty() && matches!(st.claim, Claim::Rel(..)), t.contains('.') && !st.has(DOTS));
            // 0^0 = 1 is neither true nor false
            let valueless = numbers && quod_prove::valueless(&st);
            if numbers && !words && !decimals && !valueless || !asked && !numbers && !plain(&st) { return None }
            // "n is even" and "x is an integer" suppose something about a letter
            if let Claim::Rest { of: e, .. } | Claim::Whole(e) | Claim::Prime(e) = &st.claim {
                if e.as_sym().is_some_and(|x| t.starts_with(&format!("{x} is "))) { return None }
            }
            // "x is 2" and "x^2 = 4 for x > 0" say something about an x that is to be found
            let looked_for = !words && !["is ", "if ", "for all ", "for every ", "for any ", "for each "].iter().any(|w| low.starts_with(w) || w.starts_with("for ") && low.contains(&format!(" {w}"))) && st.letters.len() == 1 && !st.has(DOTS) && matches!(st.claim, Claim::Rel(Rel::Eq, ..));
            let j = quod_prove::settle(st, asked);
            if looked_for && matches!(j.outcome, Outcome::False(..) | Outcome::CannotTell(_)) { return None }
            // `3 sin(x) + 4 cos(x) <= 5` holds always, and there is nothing to solve. Where it does not, it may be one to solve, if the solver can
            let bound = !asked && j.statement.as_ref().is_some_and(|s| matches!(s.claim, Claim::Rel(Rel::Le | Rel::Lt | Rel::Ge | Rel::Gt, ..)) && quod_prove::angled(s)) && match j.outcome {
                Outcome::Follows(..) => true,
                Outcome::False(..) | Outcome::Fails(_) => old(t, brain).page.answer.is_none_or(|a| a.lines.iter().any(|l| l.text.contains("outside what can be solved"))),
                _ => false,
            };
            if !asked && !numbers && !bound {
                // An equation that does not always hold is one to solve or to draw, and a = b = 3 gives values, unless it looks like a rule that somebody has wrong
                let claimed = j.statement.as_ref().is_some_and(|s| match &s.claim { Claim::Rel(r, a, b) => s.has(DOTS) || mistake(a) || mistake(b) || *r != Rel::Eq && rule(a, b), Claim::And(..) | Claim::Or(..) => false, _ => true });
                match j.outcome { Outcome::Proved(_) | Outcome::TrueIf(..) => {} Outcome::False(..) | Outcome::Apart(_) if claimed => {} _ => return None }
            }
            // sin(x)^2 + cos(x)^2 = 1 is one of the suppositions itself, and that it follows from itself helps nobody
            if matches!(&j.outcome, Outcome::Follows(_, f) if f.said.ifs.iter().any(|(p, _)| *p == f.said.then)) {
                let o = old(t, brain);
                if verdict(&o.page) { return Some(o) }
            }
            if matches!(j.outcome, Outcome::CannotTell(_)) {
                if numbers && !words && !valueless { return right(t, brain, old) }
                let o = old(t, brain);
                if verdict(&o.page) { return Some(o) }
            }
            Some(Asked::done(page(s, t, j)))
        }
    }
}
/// sqrt(2) = 1.41421356 and pi = 22/7 speak of numbers alone: they are right or not, and nothing is to be solved or set
fn right(t: &str, brain: &mut dyn Brain, old: &mut dyn FnMut(&str, &mut dyn Brain) -> Asked) -> Option<Asked> {
    let mut o = old(&format!("is it true that {t}"), brain);
    if !verdict(&o.page) { return None }
    o.page.query = t.into();
    Some(o)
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
/// A statement, and below it lines that are to prove it. None if the text is something else
pub fn sheet(text: &str) -> Option<Page> {
    let (first, rest) = text.trim_start().split_once('\n')?;
    let first = first.trim();
    let named = ["prove that ", "prove: ", "prove ", "show that ", "show: ", "to prove: ", "to show: ", "claim: ", "statement: ", "theorem: "].iter().find_map(|w| first.get(..w.len()).filter(|p| p.eq_ignore_ascii_case(w)).map(|_| &first[w.len()..]));
    let marked = rest.trim_start().get(..5).is_some_and(|w| w.eq_ignore_ascii_case("proof"));
    // "if n is odd then n^2 is odd" above other lines is a claim. An equation above others begins a calculation
    let claims = ["if ", "for all ", "for every ", "for any ", "for each ", "there is ", "there are ", "there exists "].iter().any(|w| first.get(..w.len()).is_some_and(|p| p.eq_ignore_ascii_case(w)));
    if named.is_none() && !marked && !(claims && quod_prove::read(first).is_some()) { return None }
    let r = quod_prove::sheet::sheet(rest, named.unwrap_or(first).trim());
    let mut p = Page { reading: Reading { area: "Proofs", text: r.reading.clone(), ..Reading::default() }, ..Page::of(text) };
    if let Some(m) = &r.stop {
        p.problem = Some(Problem { message: m.clone(), word: None, nearest: vec![] });
        return Some(p);
    }
    let proof = r.file.as_ref().filter(|_| r.complete).and_then(|f| quod_check::Proof::file(&f.text).filter(|p| p.1 == f.said));
    let answer = |title: &str, lines: Vec<Piece>, grade: Grade, reason: &str| Some(Answer { title: title.into(), lines, value: None, decimal: None, unit: None, grade, reason: reason.into(), conditions: vec![] });
    let bad = |m| r.lines.iter().filter(|l| l.mark == m).map(|l| l.number.to_string()).collect::<Vec<_>>();
    p.answer = match &proof {
        Some((proof, _)) => {
            let big: Vec<String> = r.lines.iter().filter(|l| l.mark == Mark::Follows && !l.how.is_empty()).map(|l| l.number.to_string()).collect();
            // A notebook shows the lines and not the title
            let mut lines: Vec<Piece> = vec!["The proof is complete".into()];
            // A step may be as large as somebody likes, but it is said
            if !big.is_empty() { lines.push((if big.len() > 1 { format!("Large steps in lines {}: they follow, but the reasons are not written there", big.join(", ")) } else { format!("A large step in line {}: it follows, but the reason is not written there", big[0]) }).into()); }
            answer("Nothing is open", lines, Grade::proved(proof), if r.own { "A separate checker accepted the proof file below. It was made from these lines" } else { "Every line follows. The proof file below is the machine's own, because these lines could not be put into one; a separate checker accepted it" })
        }
        None if r.lines.is_empty() => answer("To prove", vec!["Write the first line of the proof below the statement".into()], Grade::NO_CLAIM, ""),
        None => answer("Not complete yet", r.open.iter().map(|o| Piece::from(o.clone())).collect(), Grade::NO_CLAIM, ""),
    };
    let missing: Vec<String> = [(Mark::Wrong, "does not follow", "do not follow"), (Mark::Open, "is not settled", "are not settled"), (Mark::Unread, "was not read", "were not read")].into_iter().filter_map(|(m, one, many)| { let v = bad(m); (!v.is_empty()).then(|| format!("Line{} {} {}", plural(&v), v.join(", "), if v.len() > 1 { many } else { one })) }).collect();
    if let (Some(a), false) = (&mut p.answer, missing.is_empty()) { a.lines.insert(0, missing.join(". ").into()); }
    let forms = if r.lines.is_empty() { r.statement.as_ref().map_or(vec![], quod_prove::sheet::forms) } else { vec![] };
    p.cards.push(Card::new("sheet", if r.lines.is_empty() { "Ways to begin" } else { "Line by line" }, Body::Working { json: report(&r, text, &forms), text: plain_lines(&r, &forms) }));
    if let (Some(f), Some(_)) = (&r.file, proof) { p.cards.push(taken(f)); }
    Some(p)
}
fn plural(v: &[String]) -> &'static str { if v.len() > 1 { "s" } else { "" } }
/// The kind of a line for the page, and its words
fn mark(m: Mark) -> (&'static str, &'static str) {
    match m {
        // These two say themselves from what they come
        Mark::Given => ("given", ""),
        Mark::Follows => ("follows", ""),
        Mark::Wrong => ("breaks", "Does not follow"),
        Mark::Open => ("cannot-tell", "Can't tell"),
        Mark::Unread => ("unread", "Not read"),
        Mark::Part => ("part", ""),
        Mark::Word => ("word", ""),
    }
}
fn report(r: &Sheet, text: &str, forms: &[(&str, String)]) -> String {
    let list = |v: Vec<String>| v.join(",");
    let text = text.trim_end();
    let lines = r.lines.iter().map(|l| {
        let (kind, word) = mark(l.mark);
        format!("{{\"number\":{},\"source\":{},\"status\":\"{kind}\",\"word\":\"{word}\",\"depth\":{},\"read\":{},\"why\":{},\"how\":[{}]}}", l.number, esc(&l.source), l.depth, esc(&l.read), esc(&l.why), list(l.how.iter().map(|h| esc(h)).collect()))
    });
    // A sheet begins without the mark behind the statement that keeps it open
    let begin = text.lines().next().unwrap_or("");
    let forms = forms.iter().map(|(name, t)| format!("{{\"text\":{},\"query\":{}}}", esc(name), esc(&format!("{begin}\n{t}"))));
    let hint = if r.complete { "null".into() } else { esc(&format!("{text}\nhint")) };
    format!("{{\"proof\":true,\"lines\":[{}],\"hints\":[{}],\"hint\":{hint},\"forms\":[{}]}}", list(lines.collect()), list(r.hints.iter().map(|h| esc(h)).collect()), list(forms.collect()))
}
fn plain_lines(r: &Sheet, forms: &[(&str, String)]) -> String {
    let mut o = String::new();
    for l in &r.lines {
        let words: Vec<&str> = [mark(l.mark).1, &l.why].into_iter().filter(|w| !w.is_empty()).collect();
        o += &format!("{:>3}  {}{}\n", l.number, "  ".repeat(l.depth), l.source);
        if !l.read.is_empty() && l.mark != Mark::Unread { o += &format!("     {}read as {}\n", "  ".repeat(l.depth), l.read); }
        if !words.is_empty() { o += &format!("     {}{}\n", "  ".repeat(l.depth), words.join(". ")); }
    }
    for (name, t) in forms { o += &format!("{name}\n"); t.lines().for_each(|l| o += &format!("     {l}\n")); }
    for h in &r.hints { o += &format!("Hint: {h}\n"); }
    o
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
/// (a + b)^2, 1/(a + b), sqrt(a + b) and sin(a + b) are what people take apart wrongly. x y = x + y has nothing like it, and is a curve
fn mistake(e: &Expr) -> bool {
    e.any(&mut |t| matches!(t.head_name(), Some("Power" | "Sqrt" | "Sin" | "Cos" | "Tan")) && t.args()[0].head_name() == Some("Plus") && t.args()[0].variables().len() > 1)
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
        Some(s) => format!("If {}, then {}", conditions(&s.given[s.added..]), s.claim.say()).into(),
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
    if t.contains("C(") && st.is_some() && !j.reading.contains("C(") { p.cards.push(Card::new("placed", "How it was written", Body::Notes(vec!["C(n, k) is written out here, as C(n, 2) = n (n - 1)/2 and C(n, 3) = n (n - 1) (n - 2)/6. That this is how many choices there are is not in the file".into()]))); }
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
                _ if said.condition == Some(false) && st.is_some_and(quod_prove::hollow) => answer("Proved, but it says nothing", vec![line(st, &j.reading), "No numbers fit these conditions, and from what never holds everything follows".into()], grade, "A separate checker accepted the proof file below", vec![]),
                _ => answer("Proved", vec![line(st, &j.reading)], grade, "A separate checker accepted the proof file below", vec![]),
            };
            if said.condition == Some(false) && !st.is_some_and(|s| ANGLES.iter().any(|a| s.has(a))) && p.answer.as_ref().is_some_and(|a| a.lines.len() < 2) {
                // n! in a limit has no statement of its own, and the reading holds it
                let factorial = st.map_or(j.reading.contains('!'), |s| s.has(FACTORIAL));
                let note = if factorial { "In the file n! is any function F with F(0) = 1 and F(k + 1) = (k + 1) F(k), where k is a natural number. The factorial is such a function. The file supposes this, and the checker says so" }
                    else if j.reading.starts_with("for every sequence with ") { "The file supposes that there is such a sequence. There is one, because the rule gives every next term from those before it" }
                    else if st.is_some_and(|s| s.given.is_empty() && s.has(DOTS)) { "In the file the sum is any function S that begins with the first term and gets the next one added at every step. The sum with dots is such a function. The file supposes this, and the checker says so" }
                    else { "No numbers were found that fit the conditions. If there are none, this says nothing" };
                p.cards.push(Card::new("notes", "Notes", Body::Notes(vec![note.into()])));
            }
            if !f.notes.is_empty() { p.cards.push(Card::new("steps", "Why", Body::Steps(f.notes.iter().map(Step::words).collect()))); }
            p.cards.push(taken(f));
        }
        Outcome::Shown(v, f) => {
            let at = v.iter().map(|(x, r)| format!("{x} = {r}")).collect::<Vec<_>>().join(" and ");
            let line = if v.is_empty() { capital(&j.reading) } else { format!("For example {at}") };
            p.answer = answer("True", vec![line.into()], Grade::EXACT, if v.is_empty() { "Worked out exactly" } else { "Worked out exactly for these numbers. One example is enough" }, vec![]);
            // The grade comes from the file here too
            if let Some((proof, _)) = f.as_ref().and_then(|f| quod_check::Proof::file(&f.text).filter(|p| p.1 == f.said)) {
                if let Some(a) = &mut p.answer { a.grade = Grade::proved(&proof); a.reason = "One example is enough. A separate checker accepted the proof file below".into(); }
                p.cards.extend(f.as_ref().map(taken));
            }
        }
        Outcome::Refuted(says, f) => {
            let Some((proof, _)) = quod_check::Proof::file(&f.text).filter(|p| p.1 == f.said) else {
                p.problem = Some(Problem { message: "The checker refused the proof, so there is no answer".into(), word: None, nearest: vec![] });
                return p;
            };
            p.answer = answer("False", vec![format!("The opposite is proved: {says}").into()], Grade::proved(&proof), "A separate checker accepted the proof file of the opposite", vec![]);
            if !f.notes.is_empty() { p.cards.push(Card::new("steps", "Why", Body::Steps(f.notes.iter().map(Step::words).collect()))); }
            p.cards.push(taken(f));
        }
        Outcome::False(v, sides) => {
            let at = v.iter().map(|(x, r)| format!("{x} = {r}")).collect::<Vec<_>>().join(" and ");
            let mut lines: Vec<Piece> = vec![];
            let fits = if st.is_some_and(|s| !s.given.is_empty()) { ", which fits the condition," } else { "" };
            // Of `A and B` the part that fails
            let part = st.and_then(|s| quod_prove::broken(&s.claim, v)).map_or(String::new(), |c| format!(" in {}", c.say()));
            lines.push(match (sides, st.map(|s| &s.claim)) {
                (Some((l, r)), _) if l == r => if v.is_empty() { format!("Both sides{part} are {l}") } else { format!("For {at}{fits} both sides{part} are {l}") },
                (Some((l, r)), _) if v.is_empty() => format!("The left side{part} is {l} and the right side is {r}"),
                (Some((l, r)), _) => format!("For {at}{fits} the left side{part} is {l} and the right side is {r}"),
                (None, Some(c)) if v.is_empty() => format!("It does not hold{}", why(c, v)),
                (None, Some(c)) => format!("For {at}{fits} it does not hold{}", why(c, v)),
                _ => format!("For {at}{fits} it does not hold"),
            }.into());
            p.answer = answer("False", lines, Grade::EXACT, if v.is_empty() { "Worked out exactly" } else { "Worked out exactly for these numbers. One case where it fails is enough" }, vec![]);
            if st.is_some_and(|s| s.letters.iter().any(|l| l.sort == Sort::Natural && v.get(&l.name).is_some_and(Rat::is_zero))) { p.cards.push(Card::new("notes", "Notes", Body::Notes(vec!["0 counts as a natural number here. If you begin with 1, say \"positive integer\"".into()]))); }
            if let Some(Claim::Rel(Rel::Eq, a, b)) = st.filter(|s| s.given.is_empty() && !s.has(DOTS)).map(|s| &s.claim) {
                let d = Expr::call("Expand", vec![Expr::call("Subtract", vec![a.clone(), b.clone()])]);
                if let Some(d) = s.kernel().answer(&d, quod_host::page::limits(5_000_000)).value().ok().filter(|d| d.leaves() < 40 && !d.variables().is_empty()) {
                    p.cards.push(Card::new("difference", "How far apart they are", Body::Rows(vec![Row { label: "Left side minus right side".into(), value: d.into(), grade: Grade::EXACT, query: None }])));
                }
            }
        }
        Outcome::Fails(how) => p.answer = answer("False", vec![how.as_str().into()], Grade::EXACT, "Worked out exactly. One case where it fails is enough", vec![]),
        Outcome::Apart(how) => p.answer = answer("False", vec![how.as_str().into()], Grade::CHECKED, "Worked out with rounded values. The two sides are much further apart than the rounding can explain", vec![]),
        Outcome::DoesNotFollow { given, values, says } => {
            p.answer = answer("Does not follow", vec![format!("For {values}: {says}").into()], Grade::EXACT, "These numbers fit everything named below, and the statement is wrong for them", vec![]);
            rests_on(&mut p, given);
        }
        Outcome::Tried(yes, why) => p.answer = answer(if *yes { "True" } else { "False" }, vec![if *yes { line(st, &j.reading) } else { why.as_str().into() }], Grade::EXACT, if *yes { why } else { "Worked out exactly: every number that comes into question was tried" }, vec![]),
        Outcome::Said(why) => p.problem = Some(Problem { message: why.clone(), word: None, nearest: vec![] }),
        Outcome::CannotTell(why) => p.problem = Some(Problem { message: if st.is_some_and(quod_prove::valueless) { why.clone() } else { format!("I can't tell. {why}") }, word: None, nearest: vec![] }),
        Outcome::Unread(w) => return unread(t, w),
        Outcome::AskedBack(a, b) => {
            p.reading.text = t.into();
            p.problem = Some(Problem { message: "This can be read in two ways. Which one do you mean?".into(), word: None, nearest: [a, b].map(|q| Link::new(q.clone(), format!("is it true that {q}"))).into() });
        }
    }
    p
}
/// A sentence begins with a capital, and a formula with its own letter
fn sentence(t: &str) -> String { if t.split(' ').next().is_some_and(|w| w.len() > 1 && w.chars().all(char::is_alphabetic)) { capital(t) } else { t.into() } }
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
/// An answer of an area whose formula has a line `.rests(...)`: the laws that it follows from, and the file that shows it
pub fn resting(entry: &quod_area::Entry, p: &mut Page) {
    use quod_area::Body as Form;
    let Some(line) = entry.rests.filter(|_| p.answer.is_some()) else { return };
    let (name, formulas) = match entry.body { Form::Relation(f) => (Some(entry.sig.split('[').next().unwrap_or("")), vec![f]), Form::System(_, v) => (None, v.to_vec()), _ => return };
    let Ok(r) = quod_prove::rests::rests(name, &formulas, line()) else { return };
    let says: Vec<String> = r.says.iter().map(Claim::say).collect();
    rests_on(p, &r.given);
    let mut notes = vec![format!("The formula {} follows from the laws named here. The file shows this for sizes with their units, whatever they are; the numbers of this question are not in it", says.join(" and "))];
    if !r.constants.is_empty() { notes.push(format!("Taken here: {}", r.constants.join(", "))); }
    p.cards.push(Card::new("why", "How the formula follows", Body::Notes(notes)));
    p.cards.push(taken(&r.file));
}
/// The laws and figures behind an answer. Nobody may take our wording of a law for the law
fn rests_on(p: &mut Page, given: &[Given]) {
    let rows = given.iter().filter(|g| !g.name.ends_with("is a real number")).map(|g| Row { label: format!("{} ({})", if g.kind == "condition" && g.more.is_empty() { g.name.clone() } else { capital(&g.name) }, g.kind), value: if g.says.is_empty() { "supposed".into() } else { Piece::from(g.says.clone()) }, grade: Grade::NO_CLAIM, query: None });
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
    else { files[0].about += ". A file for Lean would have over a million signs. LeanFile in a notebook writes it for a certificate"; }
    Card::new("proof", "Check it yourself", Body::Files { said: f.said.to_string(), files })
}

/// A certificate of the area proofs: what it says, why, and its file, which is checked here once more. One
/// that somebody typed could say something else than its file does, so it has to come from a function of the area
pub fn certificate(area: &str, by: &str, v: &Expr, p: &mut Page) {
    if area != "proofs" || !by.strip_suffix("Certificate").is_some_and(|b| !b.is_empty()) { return }
    let (Some("Certificate"), [says, notes, text]) = (v.head_name(), v.args()) else { return };
    let (Some(says), Some(text)) = (says.as_str(), text.as_str()) else { return };
    let Some((proof, said)) = quod_check::Proof::file(text) else { return };
    let f = File { text: text.into(), steps: said.steps, said, notes: notes.args().iter().filter_map(|n| n.as_str().map(String::from)).collect() };
    if let Some(a) = p.answer.as_mut() {
        a.title = "Proved".into();
        // What has to hold stands in the sentence and in the file
        a.lines = vec![Piece::from(sentence(says))];
        a.conditions = vec![];
        a.value = None;
        a.decimal = None;
        a.grade = Grade::proved(&proof);
        a.reason = "A separate checker accepted the proof file below".into();
    }
    if !f.notes.is_empty() { p.cards.push(Card::new("steps", "Why", Body::Steps(f.notes.iter().map(Step::words).collect()))); }
    p.cards.push(taken(&f));
}

/// An answer of an area with a line `.proof(...)`: the files that show it, or a part of it. The functions of the area proofs refuse
/// what they cannot show, and then the answer stays as it was
pub fn shown(s: &System, lines: Vec<(&str, Expr)>, p: &mut Page) {
    if lines.is_empty() || p.answer.is_none() { return }
    let mut k = s.kernel();
    for (says, call) in lines {
        let r = k.answer(&call, quod_host::page::limits(100_000_000));
        let Ok(v) = r.value() else { continue };
        let all: Option<Vec<(&str, File, quod_check::Proof)>> = if v.is_list() { v.args() } else { std::slice::from_ref(v) }.iter().map(|c| {
            let [what, notes, text] = c.args_of("Certificate")? else { return None };
            let (proof, said) = quod_check::Proof::file(text.as_str()?)?;
            Some((what.as_str()?, File { text: text.as_str()?.into(), steps: said.steps, said, notes: notes.args().iter().filter_map(|n| n.as_str().map(String::from)).collect() }, proof))
        }).collect();
        let Some(all) = all.filter(|a| !a.is_empty()) else { continue };
        if let (Some(a), true) = (p.answer.as_mut(), says.is_empty()) {
            a.grade = Grade::proved(&all[0].2);
            a.reason = format!("A separate checker accepted the proof file{} below", plural_files(all.len()));
        }
        let mut about: Vec<String> = all.iter().map(|x| sentence(x.0)).collect();
        if !says.is_empty() { about.push(says.into()); }
        p.cards.push(Card::new("shown", "What is proved", Body::Notes(about)));
        for (_, f, _) in &all {
            if !f.notes.is_empty() { p.cards.push(Card::new("steps", "Why", Body::Steps(f.notes.iter().map(Step::words).collect()))); }
            p.cards.push(taken(f));
        }
        return;
    }
}
fn plural_files(n: usize) -> &'static str { if n == 1 { "" } else { "s" } }

// ---------- the plane ----------
/// "the angles of a triangle add up to 180 degrees". The file has no angles, but their sines and cosines times the lengths of the
/// sides, which are polynomials in the coordinates. What is left to say about the angles themselves is said in words.
fn triangle(t: &str) -> Option<Page> {
    let low = t.to_lowercase().replace('°', " degrees");
    let t1 = low.trim().trim_end_matches(['.', '?', '!']).trim();
    let bare = ["prove that ", "prove ", "show that ", "proof that ", "is it true that ", "why do ", "do "].iter().find_map(|w| t1.strip_prefix(w)).unwrap_or(t1);
    let bare = bare.strip_prefix("the ").unwrap_or(bare);
    let (sum, bare) = match bare.strip_prefix("sum of the ").or(bare.strip_prefix("sum of ")) { Some(r) => (true, r), None => (false, bare) };
    let who = ["interior angles ", "inner angles ", "three angles ", "angles "].iter().find_map(|w| bare.strip_prefix(w))?;
    let who = ["of a ", "in a ", "of any ", "in any ", "of every ", "in every ", "of each ", "in each "].iter().find_map(|w| who.strip_prefix(w))?.strip_prefix("triangle ")?;
    let n = if sum { ["is always ", "is ", "equals "].iter().find_map(|w| who.strip_prefix(w)) } else { ["always add up to ", "add up to ", "always sum to ", "sum to ", "add to ", "are together ", "make "].iter().find_map(|w| who.strip_prefix(w)) }?;
    let n: Rat = Rat::parse(n.strip_suffix("degrees")?.trim())?;
    let (u, v, w) = (("(c - a)", "(d - b)"), ("(p - a)", "(q - b)"), ("(p - c)", "(q - d)"));
    let dot = |x: (&str, &str), y: (&str, &str)| format!("({}*{} + {}*{})", x.0, y.0, x.1, y.1);
    let cross = |x: (&str, &str), y: (&str, &str)| format!("({}*{} - {}*{})", x.0, y.1, x.1, y.0);
    let (x, y, z, s) = (dot(u, v), format!("(-{})", dot(u, w)), dot(v, w), cross(u, v));
    let says = format!("for all real a, b, c, d, p, q: {} = {s} and {} = {s} and {x}*{y}*{z} - {s}^2*({x} + {y} + {z}) = -({}*{}*{}) and {s}*({x}*{y} + {y}*{z} + {z}*{x}) - {s}^3 = 0", cross(u, w), cross(v, w), dot(u, u), dot(v, v), dot(w, w));
    let j = quod_prove::judge(&says)?;
    let Outcome::Proved(f) = j.outcome else { return None };
    quod_check::Proof::file(&f.text).is_some_and(|p| p.1 == f.said).then_some(())?;
    let right = n == Rat::from(180);
    let mut p = Page { reading: Reading { area: "Proofs", text: format!("the angles of every triangle add up to {n}°"), ..Reading::default() }, ..Page::of(t) };
    p.answer = Some(Answer { title: if right { "True" } else { "False" }.into(), lines: vec![if right { "The angles of every triangle add up to 180°".into() } else { format!("They add up to 180° and not to {n}°").into() }], value: None, decimal: None, unit: None, grade: Grade::EXACT, reason: "A separate checker accepted the equations in the proof file below. The step from them to the angles is made in words and not by the checker".into(), conditions: vec![] });
    p.cards.push(Card::new("steps", "Why", Body::Steps([
        "Take the corners A = (a, b), B = (c, d) and C = (p, q). For the angle at A let x be the scalar product of the arrows to B and C, and s their cross product. Then cos A = x/(AB · AC) and sin A = s/(AB · AC).",
        "In the same way y and z belong to the angles at B and C. The cross product s is the same at all three corners: it is twice the area. That is the first part of the file. If s is below 0, go around the other way.",
        "The rules for the cosine and sine of a sum give cos(A + B + C) = (x y z - s² (x + y + z))/(AB² · AC² · BC²) and sin(A + B + C) = (s (x y + y z + z x) - s³)/(AB² · AC² · BC²).",
        "Multiplied out, the first is -1 and the second is 0. That is the rest of the file.",
        "So A + B + C is 180° or differs from it by whole turns of 360°. Each angle is between 0° and 180°, so the sum is above 0° and below 540°. Only 180° is left.",
    ].map(|t| Step::words(&t.to_string())).into())));
    p.cards.push(taken(&f));
    Some(p)
}
/// Statements about triangles, circles and constructions. Their area writes them with coordinates, and what follows from
/// equations gets a proof; the others keep the answer of the area, which has tried them.
fn plane(s: &System, t: &str, brain: &mut dyn Brain, old: &mut dyn FnMut(&str, &mut dyn Brain) -> Asked) -> Option<Asked> {
    let low = t.to_lowercase();
    if !["angle", "circle", "line", "lateral", "parallelogram", "rhombus", "theorem", "chord", "midpoint", "altitude", "always true", "median", "bisector", "diagonal"].iter().any(|w| low.contains(w)) { return None }
    let mut k = s.kernel();
    let form = |a: &quod_host::page::Page| match a.answers.first()?.reading.expr.head_name() { Some("PlaneStatementQ") => Some("StatementFormula"), Some("AlwaysTrueQ") => Some("ClaimFormula"), _ => None };
    let mut asked = quod_host::page::ask(&s.reader, &mut k, t);
    // "the medians of a triangle meet in one point" says it, and asks for nothing else
    let said = [" meet", " bisect", " are ", " cross", " halve", " cut", " lie", " stand", " intersect", " divides", " is "].iter().any(|w| low.contains(w)) && !low.contains(['=', '?', '(']) && ["the ", "a ", "an ", "every ", "all ", "in ", "any "].iter().any(|w| low.starts_with(w));
    let whole = format!("prove that {t}");
    let t = if form(&asked).is_none() && said { asked = quod_host::page::ask(&s.reader, &mut k, &whole); whole.as_str() } else { t };
    let formula = form(&asked)?;
    let call = &asked.answers.first()?.reading.expr;
    let holds = asked.answers[0].line.record.value().is_ok_and(|v| v.is_sym("True"));
    let mut o = old(t, brain);
    let units = quod_host::page::limits(20_000_000);
    let parts = holds.then(|| k.answer(&Expr::call(formula, call.args().to_vec()), units).value().ok().cloned()).flatten();
    if let Some((f, placed, not)) = parts.as_ref().and_then(|v| equations(v.args())) {
        if let Some((proof, _)) = quod_check::Proof::file(&f.text).filter(|p| p.1 == f.said) {
            if let Some(a) = o.page.answer.as_mut() {
                a.title = "Proved".into();
                a.grade = Grade::proved(&proof);
                a.reason = "A separate checker accepted the proof file below. It speaks of coordinates, and that they say the same as the sentence is not checked by it".into();
                a.conditions = not;
            }
            // That it was tried says less than the proof
            for c in &mut o.page.cards { if let Body::Notes(n) = &mut c.body { n.retain(|n| !n.starts_with("Tried in ")); } }
            o.page.cards.retain(|c| !matches!(&c.body, Body::Notes(n) if n.is_empty()));
            o.page.cards.push(Card::new("placed", "How it was written with numbers", Body::Notes(placed)));
            if !f.notes.is_empty() { o.page.cards.push(Card::new("steps", "Why", Body::Steps(f.notes.iter().map(Step::words).collect()))); }
            o.page.cards.push(taken(&f));
        }
    }
    Some(o)
}
/// The proof of claims that follow from equations, how the points were placed, and what has to be so.
fn equations(v: &[Expr]) -> Option<(File, Vec<String>, Vec<Piece>)> {
    let [claims, given, not, letters, placed] = v else { return None };
    let text = |e: &Expr| e.as_str().map(String::from);
    let claims: Vec<String> = claims.args().iter().map(|c| Some(format!("{} = {}", text(c.args().first()?)?, text(c.args().get(1)?)?))).collect::<Option<_>>()?;
    let given: Vec<String> = given.args().iter().map(|g| Some(format!("{} = 0", text(g)?))).collect::<Option<_>>()?;
    let not: Vec<(String, String)> = not.args().iter().map(|n| Some((format!("{} != 0", text(n.args().first()?)?), text(n.args().get(1)?)?))).collect::<Option<_>>()?;
    let proved = |with: bool| {
        let all: Vec<String> = given.iter().cloned().chain(not.iter().filter(|_| with).map(|n| n.0.clone())).collect();
        let t = if all.is_empty() { claims.join(" and ") } else { format!("if {} then {}", all.join(" and "), claims.join(" and ")) };
        let Some(Read::Open(st, _)) = quod_prove::read(&t) else { return None };
        match quod_prove::settle(st, true).outcome { Outcome::Proved(f) => Some(f), _ => None }
    };
    // Without conditions, and otherwise with those that keep lines from being points or parallel
    let (f, with) = proved(false).map(|f| (f, false)).or_else(|| if not.is_empty() { None } else { proved(true).map(|f| (f, true)) })?;
    let place = |l: &Expr| l.args().iter().filter_map(|r| r.args_of("Rule").and_then(|r| Some(match r[1].args() { [x, y] if r[1].is_list() => format!("{} = ({x}, {y})", r[0].as_str()?), _ => format!("{} = {}", r[0].as_str()?, r[1]) }))).collect::<Vec<_>>().join(", ");
    let mut said = vec![];
    if !placed.args().is_empty() { said.push(format!("In the proof {}. Moving, turning, mirroring and enlarging a drawing change nothing about this, so two different points may be put there", place(placed))) }
    if !letters.args().is_empty() { said.push(format!("The letters of the proof: {}", place(letters))) }
    let mut must: Vec<Piece> = vec![];
    for n in not.iter().filter(|_| with) { if !must.iter().any(|m| m.text == n.1) { must.push(n.1.clone().into()) } }
    Some((f, said, must))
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
/// `1 h = 3600 s` speaks of an hour and not of a letter h. The conversion of units says whether it is right
fn quantities(t: &str, brain: &mut dyn Brain, old: &mut dyn FnMut(&str, &mut dyn Brain) -> Asked) -> Option<Page> {
    let claim = bare(t.strip_prefix("is ").or_else(|| t.strip_prefix("Is ")).filter(|r| !r.starts_with("it ")).unwrap_or(t));
    let at = claim.find(['=', '<', '>', '≤', '≥'])?;
    let (sign, end) = if claim[at..].starts_with('≤') { ("<=", 3) } else if claim[at..].starts_with('≥') { (">=", 3) } else { [("<=", 2), (">=", 2), ("==", 2), ("=", 1), ("<", 1), (">", 1)].into_iter().find(|(w, _)| claim[at..].starts_with(w))? };
    let part = |p: &str| {
        let p = p.trim();
        let (n, unit) = p.split_at(p.find(|c: char| !c.is_ascii_digit() && !['.', ',', '/'].contains(&c))?);
        let unit = unit.trim_start();
        let mut names = unit.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).peekable();
        // One letter is a unit only if everybody writes that unit so
        let known = names.peek().is_some() && names.all(|w| w.chars().count() > 1 || "mshgNJWVAKCFLlt".contains(w));
        let plain = unit.starts_with(char::is_alphabetic) && unit.chars().all(|c| c.is_ascii_alphanumeric() || " /^*µΩ".contains(c));
        (known && plain).then_some((Rat::parse(&n.replace(',', ""))?, unit.to_string(), p.to_string()))
    };
    let ((n, a, left), (m, b, right)) = (part(&claim[..at])?, part(&claim[at + end..])?);
    // 5 m = 3 m may be an equation for m
    if a == b && !t.to_lowercase().starts_with("is ") { return None }
    let made = old(&format!("{n} {a} to {b}"), brain).page;
    let mut p = Page { reading: Reading { area: "Units", text: if a == b { format!("{left} {sign} {right}, where {a} is a unit") } else { format!("{left} {sign} {right}, where {a} and {b} are units") }, ..Reading::default() }, ..Page::of(t) };
    // Letters that look like units can still be meant as letters
    let letters: Vec<Link> = if a == b || a.len() > 1 || b.len() > 1 { vec![] } else { vec![Link::new(format!("a claim about the letters {a} and {b}"), format!("is it true that {n}*{a} {sign} {m}*{b}"))] };
    let Some(answer) = made.answer.filter(|x| x.title == "Unit conversion") else {
        let why = made.problem.filter(|p| p.message.contains(" measures "))?.message;
        p.problem = Some(Problem { message: format!("Neither true nor false: {why}"), word: None, nearest: letters });
        return Some(p);
    };
    let v = answer.value.as_ref()?.as_rat().filter(|_| answer.grade.name() == "exact")?;
    let holds = match sign { "<=" => Rel::Le, ">=" => Rel::Ge, "<" => Rel::Lt, ">" => Rel::Gt, _ => Rel::Eq }.holds(&v, &m);
    p.reading.others = letters;
    p.answer = Some(Answer { title: if holds { "True" } else { "False" }.into(), value: None, decimal: None, unit: None, conditions: vec![], lines: if a == b { vec![format!("Both are in {a}").into()] } else { answer.lines.clone() }, ..answer });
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
