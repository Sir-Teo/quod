//! Statements at the door: the forty of the plan on the page, equations that stay equations, and the same answers in a notebook.
use quod_all::door;
use quod_ask::{Body, Context, Page};
use quod_kernel::Kernel;
use std::time::{Duration, Instant};

fn cx() -> Context { Context::of_locale("en-GB", Some((2026, 12, 31))) }
fn page(t: &str) -> Page {
    let s = quod_all::shared();
    let mut k = s.kernel();
    door::open(s, t, &cx(), &mut k).0.finish(&mut k)
}
fn title(p: &Page) -> String { p.answer.as_ref().map_or(String::new(), |a| a.title.clone()) }
fn files(p: &Page) -> Option<(&str, Vec<&quod_ask::Taken>)> { p.cards.iter().find_map(|c| match &c.body { Body::Files { said, files } => Some((said.as_str(), files.iter().collect())), _ => None }) }

#[test]
fn the_forty_of_the_plan_on_the_page() {
    let part = include_str!("../../../tests/proofs.tsv").split("\n## ").find(|p| p.starts_with("the 40")).unwrap();
    let mut wrong = vec![];
    for l in part.lines().skip(1).filter(|l| !l.is_empty()) {
        let f: Vec<&str> = l.split('\t').collect();
        let start = Instant::now();
        let p = page(f[1]);
        let time = start.elapsed();
        let message = p.problem.as_ref().map_or("", |p| p.message.as_str());
        let grade = p.answer.as_ref().map_or("", |a| a.grade.name());
        let good = match f[0] {
            "proved" => title(&p) == "Proved" && grade == "proved" && files(&p).is_some_and(|(said, v)| said.starts_with("PROVED") && v.len() == 2),
            "true if" => title(&p).starts_with("True, where") && grade == "proved" && !p.answer.as_ref().unwrap().conditions.is_empty() && files(&p).is_some(),
            "follows" => title(&p) == "Follows" && grade == "follows" && files(&p).is_some_and(|(said, _)| said.starts_with("IF")) && p.cards.iter().any(|c| c.id == "rests"),
            // Sines are known by rounded values
            "false" => title(&p) == "False" && grade == if f[1].contains("sin") { "checked" } else { "exact" },
            "does not follow" => title(&p) == "Does not follow" && grade == "exact" && p.cards.iter().any(|c| c.id == "rests"),
            "cannot tell" => message.starts_with("I can't tell"),
            "not read" => message.contains("can't prove statements with sin yet"),
            "asked back" => p.problem.as_ref().is_some_and(|p| p.nearest.len() == 2),
            "a source says" => title(&p) == "A source says" && grade == "sourced" && p.cards.iter().any(|c| c.id == "sources"),
            w => panic!("{w}"),
        };
        // The numbers of the plan: a=3, b=4: 5 and 7
        let text = p.text().replace(['≠', ' '], "");
        let numbers = f.get(2).filter(|_| ["false", "does not follow", "cannot tell"].contains(&f[0])).map_or(vec![], |t| t.split(|c: char| !(c.is_ascii_digit() || c == ',' || c == '-')).map(|t| t.trim_matches(',')).filter(|t| !t.is_empty()).collect());
        let lacks: Vec<_> = numbers.into_iter().filter(|n| !text.contains(n)).collect();
        if !good || !lacks.is_empty() || time > Duration::from_secs(if cfg!(debug_assertions) { 60 } else { 2 }) { wrong.push(format!("{} {time:?} lacks {lacks:?}\n{}", f[1], p.text())); }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}
#[test]
fn equations_stay_equations() {
    for (t, line) in [("x^2 = 5x", "x = 0"), ("x is 2", ""), ("2x + 3 = 11", "x = 4"), ("x^2 = 4 for x > 0", ""), ("what is x if 4x = 36", "x = 9"), ("1/2x = 5", "x = 10"), ("a = b = 3", ""), ("1 < x < 3", "x < 3"), ("x > 2 and x < 5", "")] {
        let p = page(t);
        assert!(!["Proved", "False"].contains(&title(&p).as_str()) && p.text().contains(line), "{t}\n{}", p.text());
    }
    // The other reading is one click away
    let link = |t: &str| page(t).reading.others.iter().map(|l| l.query.clone()).collect::<Vec<_>>();
    assert!(link("x^2 = 5x").contains(&"is it true that x^2 = 5x".to_string()));
    assert!(link("(a+b)^2 = a^2 + b^2").contains(&"solve (a+b)^2 = a^2 + b^2 for a".to_string()));
    assert_eq!(title(&page("is it true that x^2 = 5x")), "False");
    for t in ["(a+b)^2 = a^2 + b^2", "x^2+1 > 0", "a^2 + b^2 > 2 a b", "1/x + 1/y = (x+y)/(x y)"] {
        let q = link(t);
        assert!(page(&q[0]).answer.is_some_and(|a| !["Proved", "False"].contains(&a.title.as_str())), "{q:?}");
    }
    // Curves are drawn, and a law with a letter alone on one side is a formula
    for t in ["x^2 + y^2 = 25", "y = 2x + 1", "x y = x + y", "x^2+y^2 = 2 x y", "F = m a"] { assert!(!["Proved", "False"].contains(&title(&page(t)).as_str()), "{t}"); }
}
#[test]
fn what_the_older_readers_know_is_kept() {
    for (t, begins) in [("prove that sin(x)^2 + cos(x)^2 = 1", "Yes"), ("is 2+2 = 5", "No")] {
        let p = page(t);
        assert!(p.answer.as_ref().is_some_and(|a| a.lines[0].text.starts_with(begins)), "{t}\n{}", p.text());
    }
    // A proof that sin x = x is not the list of all x for which it is so
    assert!(!title(&page("prove that sin(x) = x")).starts_with("Solution"));
}
/// The files that the page offers are what the checker has read, and the grade comes from them
#[test]
fn the_files_are_the_ones_that_were_checked() {
    for t in ["(a+b)^2 = a^2 + 2 a b + b^2", "sqrt(2) is irrational", "work to bring 2 kg from rest to 3 m/s is 9 J", "Germany has more people per km^2 than France"] {
        let p = page(t);
        let (said, files) = files(&p).expect(t);
        let (proof, again) = quod_check::Proof::file(&files[0].text).expect("the checker accepts it");
        assert_eq!(again.to_string(), said);
        assert_eq!(quod_ask::Grade::proved(&proof), p.answer.as_ref().unwrap().grade);
        assert!(files[1].text.contains("theorem shown") && !files[1].text.contains("sorry"));
        assert!(p.json().contains("\"kind\":\"files\""));
    }
    let l = page("work to bring 2 kg from rest to 3 m/s is 9 J").text();
    assert!(l.contains("Newton's second law") && l.contains("No person has compared our wording"), "{l}");
}
#[test]
fn figures_come_from_sources() {
    let p = page("the population of France is 1000");
    assert_eq!(title(&p), "A source says");
    // France has fewer people on a square kilometre by all sources, which is no proof of the opposite question but numbers against it
    assert_eq!(title(&page("France has more people per km^2 than Germany")), "Does not follow");
    // Two sources for the land of France are 18 % apart
    let p = page("France has more people per km^2 than Spain");
    assert_eq!(title(&p), "Follows", "{}", p.text());
}
#[test]
fn a_notebook_says_the_same() {
    let ask = |t: &str| { let mut k: Kernel = quod_all::shared().kernel(); quod_all::reply(&mut k, t, &cx()) };
    let r = ask("prove that (a+b)^2 = a^2 + 2 a b + b^2").unwrap_or_else(|m| panic!("{m}"));
    assert_eq!((r.reply.title.as_str(), r.reply.grade), ("Proved", quod_kernel::Grade::Proved));
    assert!(r.cards.iter().any(|c| matches!(c.body, Body::Files { .. })));
    for (t, title) in [("is it true that (a+b)^2 = a^2 + b^2", "False"), ("a^2 + b^2 >= 2 a b", "Proved"), ("if x^2 = 5x then x = 5", "False"), ("(a+b)^2 = a^2 + b^2", "False"), ("work to bring 2 kg from rest to 3 m/s is 9 J", "Follows")] {
        let r = ask(t).unwrap_or_else(|m| panic!("{t}: {m}"));
        assert_eq!(r.reply.title, title, "{t}: {:?}", r.reply.words);
        // What rests on a law has no mark of the kernel, which knows no word for it
        if title == "Follows" { assert_eq!(r.reply.grade, quod_kernel::Grade::NoClaim); }
    }
    assert!(ask("every even number above 2 is a sum of two primes").is_err_and(|m| m.starts_with("I can't tell")));
}
/// Without words such as "is it true", a letter with a property is something that is supposed
#[test]
fn letters_and_numbers_alone() {
    for t in ["n is even", "n is prime", "x is an integer"] { assert!(page(t).answer.is_none(), "{t}"); }
    assert!(page("prove that P = NP").problem.is_some_and(|p| p.message.contains("NP")));
    assert!(!["Proved", "False"].contains(&title(&page("AB = BA")).as_str()));
    for (t, begins) in [("3 is prime", "Yes"), ("prove that sqrt(4) is irrational", "It does not hold: √4 = 2"), ("prove that 97 is prime", "Yes"), ("is it true that 91 is prime", "No, 91 = 7 * 13"), ("12 is divisible by 5", "It does not hold: 12 leaves the remainder 2"), ("6 is even", "6 is even")] {
        let p = page(t);
        assert!(p.answer.as_ref().is_some_and(|a| a.lines[0].text.starts_with(begins)), "{t}\n{}", p.text());
    }
}
/// A session may have given a letter a value: then it is no letter of a rule any more
#[test]
fn a_letter_with_a_value() {
    let mut k: Kernel = quod_all::shared().kernel();
    let mut title = |t: &str| quod_all::reply(&mut k, t, &cx()).map_or(String::new(), |r| r.reply.title);
    assert_eq!(title("(a+b)^2 = a^2 + b^2"), "False");
    title("Set[a, 0]");
    assert_ne!(title("(a+b)^2 = a^2 + b^2"), "False");
}
/// A page may be right and still mislead
#[test]
fn the_page_says_what_it_means() {
    for (t, says) in [
        ("0.1 + 0.2 = 0.30000000000000004", "False"),
        ("1/3 = 0.33333333333333333333333333", "False"),
        ("sqrt(2) = 1.4142135623730951", "No, "),
        ("if x > 2 and x < 1 then x = 7", "Proved, but it says nothing"),
        ("if x = 0 then 1/x = 5", "one side has no value"),
        ("for all real x: x^2 > 0", "both sides are 0"),
        ("n > 0 for every natural number n", "0 counts as a natural number here"),
        ("by Newton's second law: if F > 0 then a > 0 and v > 0", "in v > 0 the left side is 0"),
        ("there is a real number x with x^2 = -1", "The opposite is proved: for every real number x: x^2 ≠ -1"),
        ("there is a whole number n with n^2 = 49", "For example n = "),
        ("x^2 = 4 if and only if x = 2", "For x = -2 it does not hold"),
        ("there are infinitely many primes", "for every natural number n there is a prime above n"),
        ("why has 2 kg at 3 m/s an energy of 9 J", "Put the numbers in: 2 · 3^2/2 = 9"),
        ("2^x != 3 for every real x", "only if its exponent is a natural number"),
    ] {
        let text = page(t).text();
        assert!(text.contains(says), "{t}\n{text}");
    }
    let mut k: Kernel = quod_all::shared().kernel();
    for (t, title) in [("every number is a whole number", "False"), ("if x > 2 and x < 1 then x = 7", "Proved, but it says nothing"), ("0.1 + 0.2 = 0.30000000000000004", "False")] {
        assert_eq!(quod_all::reply(&mut k, t, &cx()).unwrap_or_else(|m| panic!("{t}: {m}")).reply.title, title, "{t}");
    }
}
/// A formula of an area with a line `.rests(...)` follows from the laws in it, the file shows it, and a wrong formula has no way
#[test]
fn formulas_follow_from_the_laws_they_name() {
    use quod_area::Body as Form;
    let t = &quod_all::shared().reader.table;
    let (mut seen, mut wrong, mut before) = (0, vec![], "");
    for f in t.forms() {
        let e = f.entry;
        let Some(line) = e.rests.filter(|_| std::mem::replace(&mut before, e.sig) != e.sig) else { continue };
        let (name, formulas) = match e.body { Form::Relation(f) => (e.sig.split('[').next(), vec![f]), Form::System(_, v) => (None, v.to_vec()), _ => { wrong.push(format!("{}: only a relation or a system rests on laws", e.sig)); continue } };
        seen += 1;
        match quod_prove::rests::rests(name, &formulas, line()) {
            // Said to rest on laws, so never proved
            Ok(r) => assert!(!r.file.said.ifs.is_empty() && !r.given.is_empty() && r.file.said.to_string().starts_with("IF"), "{}", e.sig),
            Err(m) => wrong.push(format!("{}: {m}", e.sig)),
        }
    }
    assert!(wrong.is_empty() && seen > 50, "{seen} formulas\n{}", wrong.join("\n"));
    for (name, formula, line, says) in [
        ("KineticEnergy", "m v^2", "W: Work[W, F, s]; Newton2[F, m, a]; Speeding[v, 0, a, t]; Way[s, 0, v, t]", "does not follow"),
        ("LiftingEnergy", "m h", "W: Work[W, F, h]; Weight[F, m, g]", "does not follow"),
        ("WorkDone", "f s", "W: Work[W, f, s]; Weight[f, m, g]", "not needed"),
    ] {
        let e = quod_prove::rests::rests(Some(name), &[formula], line).err().unwrap_or_default();
        assert!(e.contains(says), "{name}: {e}");
    }
}
#[test]
fn an_answer_of_mechanics_names_its_laws() {
    let p = page("kinetic energy of 2 kg at 3 m/s");
    assert!(p.cards.iter().any(|c| c.id == "rests") && files(&p).is_some_and(|(said, _)| said.starts_with("IF")), "{}", p.text());
    assert!(p.text().contains("Newton's second law") && p.text().contains("No person has compared our wording"), "{}", p.text());
    // The laws make no answer more than it was
    assert_ne!(p.answer.unwrap().grade.name(), "proved");
}
/// `1 h = 3600 s` was once False, for h = 1 and s = 1
#[test]
fn an_hour_is_no_letter() {
    for (t, says) in [
        ("is it true that 1 h = 3600 s", "True"), ("1 h = 360 s", "False"), ("is it true that 1 N = 1 kg m/s^2", "True"), ("is it true that 1 J = 1 N m", "True"), ("is 3 m = 300 cm", "True"),
        ("1 g > 1 kg", "False"), ("20 C = 68 F", "True"), ("1 inch = 2.5 cm", "False"), ("is it true that 5 m > 3 m", "True"),
        ("is it true that 3*m = 3*s", "False"), ("3 m = 6", "Solutions"), ("2 a = 4 b", "Solutions"), ("is it true that 3 m + 2 m = 5 m", "Proved"),
    ] {
        assert_eq!(title(&page(t)), says, "{t}\n{}", page(t).text());
    }
    for t in ["3 m = 3 s", "0^0 = 1", "1/0 = 1/0", "is it true that 0 * (1/0) = 0"] { let p = page(t); assert!(p.answer.is_none() && p.text().to_lowercase().contains("neither true nor false"), "{t}\n{}", p.text()); }
}
#[test]
fn a_proof_line_by_line() {
    let report = |p: &Page| p.cards.iter().find_map(|c| match &c.body { Body::Working { json, .. } => Some(json.clone()), _ => None }).expect("a report");
    let whole = "Prove: if n is odd then n^2 is odd\nn = 2k + 1\nn^2 = 4k^2 + 4k + 1\n= 2(2k^2 + 2k) + 1\nso n^2 is odd";
    let p = page(whole);
    assert_eq!((title(&p).as_str(), p.answer.as_ref().unwrap().grade.name()), ("Nothing is open", "proved"), "{}", p.text());
    assert!(p.answer.as_ref().unwrap().lines[0].text == "The proof is complete");
    assert!(files(&p).is_some_and(|(said, v)| said.starts_with("PROVED") && v.len() == 2));
    // Part of a proof is a claim of nobody, and no praise is given
    for t in ["Prove: if n is odd then n^2 is odd\n", "Prove: if n is odd then n^2 is odd\nn = 2k + 1", "if n is odd then n^2 is odd\nproof:\nn = 2k + 1\nn^2 = 4k^2 + 1\nn^2 is odd"] {
        let p = page(t);
        assert!(p.answer.as_ref().is_some_and(|a| a.grade.name() == "none") && files(&p).is_none(), "{t}\n{}", p.text());
    }
    assert!(report(&page("Prove: if n is odd then n^2 is odd\nn = 2k + 1\nn^2 = 4k^2 + 1")).contains("\"status\":\"breaks\",\"word\":\"Does not follow\""));
    // A hint is one step, and only for whoever asks at the end
    let hints = |t: &str| report(&page(t)).split("\"hints\":[").nth(1).unwrap().split(']').next().unwrap().matches("\",\"").count() + usize::from(!report(&page(t)).contains("\"hints\":[]"));
    let t = "Prove: n^3 - n is divisible by 6 for every whole number n\n";
    assert_eq!([hints(t), hints(&format!("{t}hint")), hints(&format!("{t}hint\nhint")), hints(&format!("{t}hint\nn^3 - n = n(n^2 - 1)"))], [0, 1, 2, 0]);
    // What is false is not there to be proved, and letters keep out of the way of values
    assert!(page("Prove: if x^2 = 4 then x = 2\nx = 2").problem.is_some_and(|p| p.message.contains("x = -2")));
    let mut k = quod_all::shared().kernel();
    quod_all::reply(&mut k, "n = 4", &cx()).unwrap();
    assert_eq!(quod_all::reply(&mut k, whole, &cx()).unwrap().reply.title, "Nothing is open");
    // A calculation in lines stays one
    assert!(!page("2x + 3 = 11\n2x = 8\nx = 4").text().contains("The proof"));
}
/// Sine rests on its addition formulas, and a false rule about it is refused with rounded values, which is no proof
#[test]
fn sine_and_cosine() {
    let p = page("prove that sin(2x) = 2 sin(x) cos(x)");
    assert!(title(&p) == "Follows" && p.answer.as_ref().is_some_and(|a| a.grade.name() == "follows") && files(&p).is_some_and(|f| f.0.starts_with("IF")), "{}", p.text());
    for t in ["is it true that sin(x + y) = sin(x) + sin(y)", "prove that sin(2x) = 2 sin(x)", "cos(a + b) = cos(a) + cos(b)"] {
        let p = page(t);
        assert!(title(&p) == "False" && p.answer.as_ref().is_some_and(|a| a.grade.name() == "checked") && files(&p).is_none(), "{}", p.text());
    }
}
#[test]
fn other_words_for_statements() {
    for (t, want) in [("twice the speed means twice the energy", "Does not follow"), ("twice the speed means four times the energy", "Follows"), ("if x is not negative then x + 1 > 0", "Proved"), ("no square is negative", "Proved"), ("every square is positive", "False"),
        ("there are infinitely many even primes", "False"), ("2 is the only even prime", "Proved"), ("the medians of a triangle meet in one point", "Proved"), ("the diagonals of a parallelogram bisect each other", "Proved"), ("median of 3, 4, 9", "Median")] { assert_eq!(title(&page(t)), want, "{t}"); }
}
/// The certificates of the area, the angles of a triangle and sets: what the page says, and that its file is there
#[test]
fn certificates_triangles_and_sets() {
    for (t, says) in [("certificate for 1009 is prime", "1009 is prime"), ("prime factorization of 360 with proof", "360 = 2^3 * 3^2 * 5"), ("gcd of 1071 and 462 with proof", "21 is the greatest common divisor"),
        ("write x^2 + 2x + 5 as a sum of squares", "(x + 1)^2 + 4"), ("derivative of x^3 with proof", "3*x^2"), ("certificate for the antiderivative of x^2", "x^3/3"), ("limit of (x^2 - 4)/(x - 2) at 2 with proof", "approaches 2 is 4"),
        ("sum of k^2 with proof", "n*(n + 1)*(2*n + 1)/6"), ("sum of 2^k with proof", "2*(2^n - 1)"), ("certificate that x^3 - y^3 is in the ideal of {x - y}", "(x - y)"),
        ("solve x + y = 3 and x - y = 1 with proof", "(x = 2 and y = 1)"), ("prove that x = 2 and x = -2 are the only solutions of x^2 = 4", "(x = 2 or x = -2)"),
        ("prove that not (p and q) is equivalent to not p or not q", "if and only if (not p or not q)"),
        ("A ∩ (B ∪ C) = (A ∩ B) ∪ (A ∩ C)", "for all sets A, B and C"), ("if A is a subset of B then A union B = B", "A ∪ B = B")] {
        let p = page(t);
        assert!(title(&p) == "Proved" && p.answer.as_ref().is_some_and(|a| a.grade.name() == "proved") && p.text().contains(says), "{t}\n{}", p.text());
        assert!(files(&p).is_some_and(|(said, v)| said.starts_with("PROVED") && (v.len() == 2 || v[0].about.contains("LeanFile"))), "{t}");
    }
    // The angles themselves are not in the file, so the page does not say "proved"
    for (t, right) in [("the angles of a triangle add up to 180 degrees", true), ("prove that the sum of the angles of a triangle is 180°", true), ("the angles of a triangle add up to 190 degrees", false)] {
        let p = page(t);
        assert!(title(&p) == if right { "True" } else { "False" } && p.answer.as_ref().is_some_and(|a| a.grade.name() == "exact") && files(&p).is_some(), "{t}\n{}", p.text());
    }
    for t in ["A ∪ B = A ∩ B", "if A ⊆ B then B ⊆ A"] { let p = page(t); assert!(title(&p) == "False" && p.text().contains("{1}"), "{t}\n{}", p.text()); }
    // Nobody gets a certificate by writing one, nor for what is wrong
    for t in ["Certificate[\"1 = 2\", {}, \"quod proof 1\"]", "prove that 91 is prime", "PrimeCertificate[561]", "prove that x = 2 is the only solution of x^2 = 4", "prove that x = 1 is the only solution of (x^2 - 1)/(x - 1) = 2", "proof that p or q is a tautology", "write x^2 - 3 as a sum of squares"] { let p = page(t); assert!(title(&p) != "Proved" && files(&p).is_none(), "{t}\n{}", p.text()); }
}
/// What an area answers and a certificate shows is graded by the file, and a "no" keeps its answer without one
#[test]
fn answers_of_areas_with_their_files() {
    for (t, grade, n) in [
        ("is p or not p a tautology", "proved", 1), ("is p and q a tautology", "checked", 0), ("is p and not p a contradiction", "proved", 1), ("are p -> q and not q -> not p logically equivalent", "proved", 1),
        ("is x^2 - 1 in the ideal generated by x - 1", "proved", 1), ("is x in the ideal generated by x^2", "checked", 0),
        ("velocity if s=t^3-2t", "proved", 1), ("acceleration if s=t^3-2t", "proved", 2), ("acceleration if v=3t^2", "proved", 1),
        ("does 2^n - 1 satisfy a(n) = 2 a(n-1) + 1", "proved", 1), ("does 2^n satisfy a(n) = 2 a(n-1) + 1", "checked", 0), ("does 2^n + 3^n satisfy a(n) = 5 a(n-1) - 6 a(n-2)", "proved", 1),
        // Of these the file shows a part, and the page says which
        ("s = 5t^2, find the velocity when t = 3", "checked", 1), ("pell equation x^2 - 7y^2 = 1", "checked", 1), ("pell equation x^2 - 7y^2 = 3", "proved", 1),
    ] {
        let p = page(t);
        let a = p.answer.as_ref().unwrap_or_else(|| panic!("{t}: no answer"));
        assert_eq!((a.grade.name(), p.cards.iter().filter(|c| matches!(c.body, Body::Files { .. })).count()), (grade, n), "{t}");
        assert_eq!(p.cards.iter().any(|c| c.id == "shown"), n > 0, "{t}");
    }
}
/// `3 sin(x) + 4 cos(x) <= 5` has nothing to solve, and C(n, 2) stands in the file as a product
#[test]
fn bounds_and_choices() {
    for (t, title_) in [("3 sin(x) + 4 cos(x) <= 5", "Follows"), ("sin(x) < 1", "False"), ("prove that C(n,2) = n(n-1)/2", "Proved"), ("|z + w| <= |z| + |w| for complex numbers z and w", "Proved"), ("log_b(x^2) = 2 log_b(x) for b > 1 and x > 0", "Proved")] { assert_eq!(title(&page(t)), title_, "{t}"); }
    assert!(page("prove that C(n,2) = n(n-1)/2").cards.iter().any(|c| c.id == "placed"));
}
