//! A line of the language gives on the page what it gives in the notebook, and a picture has the numbers of the kernel.
use quod_all::door;
use quod_ask::{Body, Context, Page};
use quod_graphics::{scene::{Grade, Item}, Scene, View};
use quod_kernel::Kernel;

fn page(q: &str) -> Page {
    let s = quod_all::shared();
    door::open(s, q, &Context::default(), &mut s.kernel()).0.finish(&mut s.kernel())
}
fn told(k: &mut Kernel, q: &str) -> quod_all::Told {
    quod_all::reply(k, q, &Context::default()).unwrap_or_else(|m| panic!("{q}: {m}"))
}
fn drawn(c: Vec<quod_ask::Card>) -> Option<Scene> {
    c.into_iter().find_map(|c| match c.body { Body::Plot(s) => Some(*s), _ => None })
}
/// The headline on the page and in the notebook, as text.
fn both(q: &str) -> [String; 2] {
    let p = page(q);
    let on = p.answer.map_or_else(|| p.problem.map_or("nothing".into(), |p| p.message), |a| a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join("; "));
    [on, quod_expr::powers(&told(&mut quod_all::shared().kernel(), q).reply.shown())]
}
#[test]
fn both_doors_read_one_language() {
    for (q, want) in [
        ("{a, b, c, d, e}[[2 ;; 4]]", "{b, c, d}"),
        ("{2, 3, 5}[[2]]", "3"),
        ("x =!= y", "True"),
        ("x === y", "False"),
        ("!(3 > 5)", "True"),
        ("$Context", "\"Global`\""),
        ("x = 5; ++x", "6"),
        ("x = 5; ValueQ[x]", "True"),
        ("{a, b} = {1, 2}; a + b", "3"),
        ("FourierSeries[t, {t, -Pi, Pi}, 3]", "2*Sin[t] - Sin[2*t] + 2*Sin[3*t]/3"),
        ("StringCases[\"a1\\nb2\", StartOfLine ~~ LetterCharacter]", "{\"a\", \"b\"}"),
        ("StringCases[\"ab\\ncb\", \"b\" ~~ EndOfLine]", "{\"b\", \"b\"}"),
        ("Rationalize[0.25]", "1/4"),
        ("SetPrecision[0.25, Infinity]", "1/4"),
        ("FullForm[a + b^2]", "Plus[a, Power[b, 2]]"),
        ("StandardForm[a + b]", "a + b"),
        ("$RecursionLimit", "Infinity"),
        ("BaseForm[2026, 2]", "11111101010₂"),
        ("BaseForm[255, 16]", "ff₁₆"),
        ("Floor[10^30 Pi]", "3141592653589793238462643383279"),
        ("N[1539077169/10^15]", "1.539077169 × 10^-6"),
        ("Head[{1, 2}]", "List"),
    ] {
        assert_eq!(both(q), [want, want], "{q}");
    }
    // The name of a function is no variable that has a graph
    assert!(drawn(page("Head[{1, 2}]").cards).is_none());
}
#[test]
fn numbers_stand_as_people_write_them() {
    for q in ["1 light year in km", "chance of a royal flush", "horsepower of 100 N*m at 3000 rpm", "lottery 6 from 49"] {
        let (p, t) = (page(q).text(), told(&mut quod_all::shared().kernel(), q).reply);
        assert!(!p.contains("*^") && !t.shown().contains("*^"), "{q}: {p}\n{}", t.shown());
    }
    assert!(both("horsepower of 100 N*m at 3000 rpm").iter().all(|t| t == "≈ 42.12945145 hp"), "{:?}", both("horsepower of 100 N*m at 3000 rpm"));
    // 9.46073047258 is not all of it
    assert!(both("1 light year in km").iter().all(|t| t == "1 light year ≈ 9.46073047258 × 10^12 km"), "{:?}", both("1 light year in km"));
    let ends = |q: &str| (page(q).answer.unwrap().ends(), told(&mut quod_all::shared().kernel(), q).reply.ends);
    assert_eq!(ends("1/4 + 1/2"), (true, true));
    assert_eq!(ends("Sqrt[2]/1000000"), (false, false));
    assert_eq!(ends("1/7"), (false, false));
    let Some(Body::Layout { text, .. }) = page("NumberForm[Pi, 5]").cards.into_iter().next().map(|c| c.body) else { panic!("no layout") };
    assert_eq!(text, "3.1416");
}
#[test]
fn a_refusal_is_no_answer() {
    for q in ["Log[Around[0, 1/10]]", "Around[0, 1]^(1/2)"] {
        let t = told(&mut quod_all::shared().kernel(), q).reply;
        assert_eq!(t.grade, quod_kernel::Grade::NoClaim, "{q}");
        assert!(!page(q).text().contains("[unverified]"), "{q}");
    }
}
#[test]
fn what_can_be_checked_is_checked() {
    for q in ["Eigenvectors[{{2, 1}, {1, 2}}]", "Eigensystem[{{0, 1}, {-1, 0}}]", "Eigenvectors[{{1, 1, 0}, {0, 2, 0}, {0, 0, 1}}]", "DSolve[{x'[t] == y[t], y'[t] == -x[t]}, {x[t], y[t]}, t]", "DSolve[{x'[t] == x[t] + y[t], y'[t] == 4 x[t] + y[t], x[0] == 1, y[0] == 0}, {x[t], y[t]}, t]", "DSolve[{x'[t] == 3 x[t] - y[t], y'[t] == x[t] + y[t]}, {x[t], y[t]}, t]"] {
        let t = told(&mut quod_all::shared().kernel(), q).reply;
        assert_eq!(t.grade, quod_kernel::Grade::Checked, "{q}: {} {}", t.shown(), t.reason);
    }
    // One vector for an eigenvalue that counts twice: nobody showed that there is no other
    assert_ne!(told(&mut quod_all::shared().kernel(), "Eigenvectors[{{1, 1}, {0, 1}}]").reply.grade, quod_kernel::Grade::Checked);
}
#[test]
fn a_definition_does_not_look_for_a_value() {
    let mut k = quod_all::shared().kernel();
    let from = std::time::Instant::now();
    told(&mut k, "fib[n_] := fib[n - 1] + fib[n - 2]");
    assert!(from.elapsed().as_secs_f64() < 2.0, "{:?}", from.elapsed());
    for (q, want) in [("fib[0] = 0", "0"), ("fib[1] = 1", "1"), ("fib[10]", "55")] {
        assert_eq!(told(&mut k, q).reply.shown(), want);
    }
}
#[test]
fn a_picture_has_the_numbers_of_the_kernel() {
    // The page and the notebook draw the same data, worked out exactly
    for (q, data) in [
        ("ArrayPlot[Table[Mod[Binomial[n, k], 2], {n, 0, 63}, {k, 0, 63}]]", "Table[If[BitAnd[k, n - k] == 0 && k <= n, 1, 0], {n, 0, 63}, {k, 0, 63}]"),
        ("ListLinePlot[NestList[4 # (1 - #) &, 1/3, 5]]", "{1/3, 8/9, 32/81, 6272/6561, 7250432/43046721, 1038154236987392/1853020188851841}"),
        ("ListLinePlot[Accumulate[{1, -1, 1}]]", "{1, 0, 1}"),
        ("ListLinePlot[NestWhileList[If[EvenQ[#], #/2, 3 # + 1] &, 6, # != 1 &]]", "{6, 3, 10, 5, 16, 8, 4, 2, 1}"),
        ("ListPlot[Table[Boole[PrimeQ[n]], {n, 1, 7}]]", "{0, 1, 1, 0, 1, 0, 1}"),
        ("ListPlot[Table[GCD[n, 6], {n, 1, 6}]]", "{1, 2, 3, 2, 1, 6}"),
        ("ListPlot[Table[EulerPhi[n], {n, 1, 6}]]", "{1, 1, 2, 2, 4, 2}"),
        ("BarChart[Table[Mod[2^n, 7], {n, 60, 63}]]", "{1, 2, 4, 1}"),
        ("walk = Accumulate[{1, -1, 1}]; ListLinePlot[walk]", "{1, 0, 1}"),
    ] {
        let k = quod_all::shared().kernel();
        let want = k.fork().answer(&quod_expr::parse(data).unwrap(), quod_bridge::reply::limits()).value().unwrap().clone();
        let (a, b) = (drawn(page(q).cards).unwrap_or_else(|| panic!("{q}: no picture on the page")), drawn(told(&mut k.fork(), q).cards).unwrap_or_else(|| panic!("{q}: no picture in the notebook")));
        for (s, door) in [(&a, "page"), (&b, "notebook")] {
            let e = quod_expr::parse(&s.source).unwrap();
            assert_eq!(e.args()[0].to_string(), want.to_string(), "{q} ({door})");
            assert_eq!(s.status.grade, Grade::Exact, "{q} ({door})");
        }
    }
}
/// A function of the session is drawn at both doors, also if there is no formula for it.
#[test]
fn a_picture_knows_the_session() {
    let mut k = quod_all::shared().kernel();
    told(&mut k, "fib[0] = 0; fib[1] = 1; fib[n_] := fib[n] = fib[n - 1] + fib[n - 2]");
    for q in ["DiscretePlot[fib[n], {n, 0, 10}]", "Plot[fib[Floor[x]], {x, 0, 5}]"] {
        assert!(drawn(told(&mut k, q).cards).is_some(), "{q}: no picture in the notebook");
        let p = door::open(quod_all::shared(), q, &Context::default(), &mut k).0.finish(&mut k);
        assert!(drawn(p.cards).is_some(), "{q}: no picture on the page");
    }
}
#[test]
fn a_plotter_alone_says_that_it_rounded() {
    use quod_graphics::{draw, Request};
    let s = |q: &str| draw(&quod_expr::parse(q).unwrap(), &Request::default()).unwrap().status.grade;
    assert_eq!(s("ArrayPlot[Table[Mod[Binomial[n, k], 2], {n, 0, 3}, {k, 0, 3}]]"), Grade::Estimate);
    assert_eq!(s("ListPlot[{1, 2, 3}]"), Grade::Exact);
}
#[test]
fn every_curve_is_drawn_or_named() {
    let curves = |s: &Scene| { let View::Flat(v) = &s.view else { panic!("not flat") }; v.items.iter().filter(|i| matches!(i, Item::Lines { paths, .. } if paths.iter().any(|p| p.len() > 1))).count() };
    for (q, n) in [
        ("Plot[BesselJ[0, x], {x, 0, 20}]", 1),
        ("Plot[{BesselJ[0, x], Sin[x]}, {x, 0, 20}]", 2),
        ("Plot[Sum[Sin[(2 k - 1) x]/(2 k - 1), {k, 1, 5}], {x, -4, 4}]", 1),
        ("Plot[{Exp[x], Normal[Series[Exp[x], {x, 0, 3}]]}, {x, -3, 3}]", 2),
        ("f[x_] := x^2; Plot[f[x], {x, 0, 2}]", 1),
        ("Plot[PrimePi[x], {x, 0, 50}]", 1),
    ] {
        let t = told(&mut quod_all::shared().kernel(), q);
        for s in [drawn(page(q).cards), drawn(t.cards)].into_iter().flatten() {
            assert!(curves(&s) >= n, "{q}: {} curves", curves(&s));
        }
        assert!(drawn(page(q).cards).is_some(), "{q}: no picture");
    }
    // The same curve with the same promise, also behind a definition
    let q = "f[x_] := x^2; Plot[f[x], {x, 0, 2}]";
    let (a, b) = (drawn(page(q).cards).unwrap(), drawn(told(&mut quod_all::shared().kernel(), q).cards).unwrap());
    assert_eq!((a.json(), a.status.grade), (b.json(), Grade::Rigorous));
    let s = drawn(page("DiscretePlot[Mod[Binomial[60, n], 2], {n, 0, 60}]").cards).unwrap();
    let View::Flat(v) = &s.view else { panic!("not flat") };
    let odd: usize = v.items.iter().map(|i| if let Item::Dots { pts, .. } = i { pts.iter().filter(|p| p[1] == 1.0).count() } else { 0 }).sum();
    assert_eq!(odd, 16);
    // What has no value is named
    let p = page("Plot[{Sin[x], gloop[x]}, {x, 0, 1}]");
    assert!(p.problem.as_ref().is_some_and(|m| m.message.contains("gloop")) && !p.cards.iter().any(|c| matches!(c.body, Body::Plot(_))), "{}", p.text());
}
#[test]
fn a_picture_with_options_has_no_headline_of_code() {
    let t = told(&mut quod_all::shared().kernel(), "Plot[Sin[x], {x, -7, 7}, PlotRange -> {-3, 3}]");
    assert!(t.reply.words.is_none() && t.reply.result.is_none() && drawn(t.cards).is_some());
    let t = told(&mut quod_all::shared().kernel(), "Graphics[{Blue, Polygon[{{0, 0}, {1, 0}, {1, 1}}]}]");
    assert!(t.reply.notes.is_empty(), "{:?}", t.reply.notes);
}
/// A sheet that was asked for in words is the last result, and what the page's fields ask beside it changes nothing.
#[test]
fn another_one_like_this() {
    let mut k = quod_all::shared().kernel();
    let mut sheet = |q: &str| {
        let t = quod_all::reply(&mut k, q, &Context::default()).unwrap_or_else(|m| panic!("{q}: {m}"));
        assert_eq!(quod_all::value(&k, "CheckExercise[Exercise[\"fractions\", \"easy\", 1, 1], \"1/9\"]").as_deref(), Some("Right."));
        t.cards.iter().find_map(|c| c.text().split(" comes again with ").nth(1).map(|t| t.trim().to_string())).unwrap_or_else(|| panic!("{q} gives no sheet"))
    };
    assert_eq!(sheet("5 easy fraction exercises"), "ExerciseSheet[\"fractions\", \"easy\", 1, 5]");
    assert_eq!(sheet("another one like this"), "ExerciseSheet[\"fractions\", \"easy\", 2, 5]");
    assert_eq!(sheet("give me a harder one"), "ExerciseSheet[\"fractions\", \"medium\", 2, 5]");
    let none = quod_all::reply(&mut quod_all::shared().kernel(), "another one like this", &Context::default());
    assert!(none.is_err_and(|m| m.contains("no exercise here")));
}
/// The lines of code among the tasks of tests/depth, asked on the page and in the notebook: what is solved here is solved there.
/// A difference is a fault, and the ones that are known stand in the list, with the reason.
#[test]
fn code_is_answered_alike_at_both_doors() {
    use quod_all::depth::{ask, ask_in_notebook, tasks, How};
    const KNOWN: &[(&str, &str)] = &[("Plot[x^3 - 3 x, {x, -2, 2}]", "the notebook draws a plain Plot itself, from the points of the kernel, and has no picture in the reply"),
        ("Plot[x^3 - 3x, {x, -3, 3}]", "the same"), ("Plot[1/(x^2 - 4), {x, -5, 5}]", "the same"),
        ("Molecule[\"caffeine\"]", "the notebook gives the value, and the page what is known of it beside it")];
    let code: Vec<_> = tasks().into_iter().filter(|t| t.input.contains('[') && quod_expr::parse(t.input.rsplit('\n').next().unwrap_or("")).is_ok()).collect();
    assert!(code.len() > 500, "{}", code.len());
    let (page, cell) = (ask(&code), ask_in_notebook(&code));
    let differ: Vec<String> = page.iter().zip(&cell).filter(|(p, c)| (p.how == How::Solved) != (c.how == How::Solved)).map(|(p, c)| format!("{}\n  {:?} on the page: {}\n  {:?} in the notebook: {}", p.task.input, p.how, p.said, c.how, c.said)).collect();
    let new: Vec<&String> = differ.iter().filter(|d| !KNOWN.iter().any(|k| d.starts_with(&format!("{}\n", k.0)))).collect();
    assert!(new.is_empty(), "{} of {} differ\n{}", new.len(), code.len(), new.iter().map(|t| t.as_str()).collect::<Vec<_>>().join("\n"));
    let gone: Vec<&str> = KNOWN.iter().map(|k| k.0).filter(|k| !differ.iter().any(|d| d.starts_with(&format!("{k}\n")))).collect();
    assert!(gone.is_empty(), "these no longer differ, so they leave the list: {gone:?}");
}
/// A call of a name that nobody knows comes back as it is, at both doors, and nothing vouches for it.
#[test]
fn unknown_names_have_no_grade() {
    let (one, two, three) = (["Blor", "Quil", "Fazzle", "Dram", "Snor", "Vexi", "Wobb", "Trill", "Gmorf", "Zint"], ["ify", "Transform", "Solve", "Matrix", "Plotter", "Sum"], ["2", "x^2, x", "{1, 2, 3}", "\"text\"", "x == 2, {x, 0, 1}"]);
    let mut n = 0;
    let mut wrong = vec![];
    for k in 0..one.len() * two.len() * three.len() {
        let (a, b, c) = (one[k % one.len()], two[k / one.len() % two.len()], three[k / one.len() / two.len()]);
        let q = format!("{a}{b}[{c}]");
        n += 1;
        let p = page(&q);
        if let Some(a) = p.answer.filter(|a| ![quod_ask::Grade::NO_CLAIM, quod_ask::Grade::UNVERIFIED].contains(&a.grade)) { wrong.push(format!("{q} on the page: {} [{:?}]", a.lines.iter().map(|l| l.text.as_str()).collect::<String>(), a.grade)) }
        if let Ok(t) = quod_all::reply(&mut quod_all::shared().kernel(), &q, &Context::default()) {
            if !matches!(t.reply.grade, quod_kernel::Grade::NoClaim | quod_kernel::Grade::Unverified) { wrong.push(format!("{q} in the notebook: {} [{:?}]", t.reply.shown(), t.reply.grade)) }
        }
    }
    assert_eq!(n, 300);
    assert!(wrong.is_empty(), "{} of them\n{}", wrong.len(), wrong.join("\n"));
}
#[test]
fn what_a_name_means() {
    for (q, has) in [("?Factor", "product"), ("what does Factor do", "product"), ("how do I use NIntegrate", "integral"), ("what does Accumulate do", "sum")] {
        let [on, cell] = both(q);
        assert_eq!(on, cell, "{q}");
        assert!(on.to_lowercase().contains(has), "{q}: {on}");
        assert!(page(q).cards.iter().any(|c| c.id == "examples"), "{q}");
    }
    // A definition of the session is explained by the session
    let mut k = quod_all::shared().kernel();
    told(&mut k, "Twice[x_] := 2 x");
    assert!(told(&mut k, "?Twice").reply.shown().contains("2*x"));
}
#[test]
fn letters_with_names_and_sets() {
    for (q, want) in [("\\[Alpha] + \\[Alpha]", "2*α"), ("Sin[\\[Pi]/6]", "1/2"), ("arcsin 1/2 in degrees", "30"), ("arcsin(1/2) in degrees", "30"), ("voltage divider 12 V, 10k and 4.7k, output", "about 3.83673 V")] {
        assert_eq!(both(q), [want, want], "{q}");
    }
    assert!(both("A u {} = A").iter().all(|t| t.contains("for every set A: A ∪ ∅ = A")), "{:?}", both("A u {} = A"));
}
/// Money that somebody pays is no current, and no door makes a circuit of it.
#[test]
fn a_bill_is_no_circuit() {
    for q in ["I pay with 50 for 38.25", "I paid 20 for 3 books", "Lena has 12 V-shaped cards", "a ticket costs 12 and I have 4"] {
        let p = page(q);
        let said = p.answer.iter().flat_map(|a| a.lines.iter().map(|l| l.text.clone())).chain([p.reading.text, p.reading.area.to_string()]).collect::<String>();
        let cell = quod_all::reply(&mut quod_all::shared().kernel(), q, &Context::default()).map_or(String::new(), |t| t.reply.shown());
        assert!([said, cell].iter().all(|t| !t.contains("ircuit") && !t.contains("ohm")), "{q}");
    }
}
