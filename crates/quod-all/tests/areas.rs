//! Two tests for all areas together, and tests of the machinery itself.
use quod_area::{Area, Basis, Claim, Cx, Entry, Found, No, Out, Stop, R};
use quod_expr::{wire, Expr};
use quod_host::{gate, page::Page, Nowhere, System};
use quod_kernel::Grade;
use std::sync::Arc;
mod samples;

const SAMPLES: &[&Area] = &[&samples::coefficients::AREA, &samples::desk::AREA, &samples::factors::AREA, &samples::sound::AREA, &samples::triangles::AREA];
/// As if somebody had read every entry of an area.
fn signed(a: &Area) -> String {
    a.entries.iter().map(|e| format!("{}\t{}\tthis test\t2026\n", a.name, e.signature())).collect()
}
/// The areas of the program and the samples. The samples about triangles, lenses and sounds have names and
/// wordings that figures, waves, sound, regions and curves have as well, and constructions takes its triangles from figures.
fn with_samples() -> Vec<&'static Area> {
    quod_all::AREAS.iter().filter(|a| !matches!(a.name, "figures" | "waves" | "constructions" | "sound" | "regions" | "curves")).chain(SAMPLES).copied().collect()
}
fn read(all: Vec<&'static Area>) -> System {
    System::new(&all, quod_all::SETTLED, &all.iter().filter(|a| a.name != "molecules").map(|a| signed(a)).chain([signed(&quod_area::BASICS)]).collect::<String>(), quod_all::shared().world.clone()).unwrap()
}
/// As if somebody had read all of it.
fn everything() -> System {
    read(with_samples())
}
fn names(s: &System) -> Vec<&'static str> {
    s.reader.table.areas.iter().map(|a| a.name).collect()
}
/// Each calculation has its seconds for itself, whatever else the machine does.
fn clock() {
    quod_num::work::set_clock(quod_num::Busy::seconds);
}
fn sound(s: &System, areas: &[&str], least: usize) {
    clock();
    assert_eq!(s.left_out, vec![]);
    let all = gate::check_all(s, areas);
    // To see from one time to the next that nothing is left out: -- --nocapture
    all.iter().for_each(|(n, r)| println!("{n}\t{}", r.checks));
    // A small area could be left out and the sum would not show it
    let none: Vec<_> = areas.iter().filter(|a| all.iter().find(|(n, _)| n == *a).is_none_or(|(_, r)| r.checks == 0)).collect();
    assert!(none.is_empty(), "nothing was tried in {none:?}");
    assert_eq!(all.iter().flat_map(|a| &a.1.faults).collect::<Vec<_>>(), Vec::<&String>::new());
    let checks: usize = all.iter().map(|a| a.1.checks).sum();
    assert!(checks > least, "{checks}");
}
#[test]
fn every_area_is_sound() {
    assert_eq!(quod_all::system().left_out, vec![]);
    // What waits for a reader from the field refuses, so it is tried as if it had been read
    let s = quod_all::trial();
    assert_eq!(s.left_out, vec![]);
    let there = names(&s);
    assert!(quod_all::AREAS.iter().all(|a| there.contains(&a.name)) && s.reader.table.kinds.iter().all(|k| there.contains(&k.area)), "{there:?}");
    sound(&s, &names(&s), 500_000);
}
/// Only the five: the others were looked at above, and that they stand beside these changes nothing about them.
#[test]
fn the_samples_are_sound() {
    sound(&everything(), &SAMPLES.iter().map(|a| a.name).collect::<Vec<_>>(), 2200);
}
/// Wrong answers are planted in each of these areas, and somebody notices each one. Gives the names of the areas where some
/// could be planted.
fn bites(s: &System, areas: &[&str]) -> Vec<String> {
    clock();
    let all = gate::teeth_all(s, areas);
    all.iter().for_each(|(n, (_, tried))| println!("{n}\t{tried} planted"));
    assert_eq!(all.iter().flat_map(|a| &a.1.0).collect::<Vec<_>>(), Vec::<&String>::new());
    all.into_iter().filter(|a| a.1.1 > 0).map(|a| a.0).collect()
}
/// The areas of the program beside each other, as it is delivered: with the samples, six of them would have to stay out.
#[test]
fn a_wrong_answer_would_be_noticed() {
    let s = read(quod_all::AREAS.to_vec());
    assert_eq!(s.left_out, vec![]);
    let tried = bites(&s, &names(&s));
    // Tables of facts, and what the kernel works out: there is nothing of the area in which a wrong answer could be planted
    let own = |a: &Area| a.all().any(|e| matches!(e.body, quod_area::Body::Code(..) | quod_area::Body::Search(..) | quod_area::Body::Means(_) | quod_area::Body::Relation(_) | quod_area::Body::System(..)));
    let forgotten: Vec<_> = quod_all::AREAS.iter().filter(|a| own(a) && !tried.iter().any(|t| t == a.name)).map(|a| a.name).collect();
    assert_eq!(forgotten, Vec::<&str>::new());
    assert!(tried.len() > 60, "{}", tried.len());
}
#[test]
fn a_wrong_answer_of_a_sample_would_be_noticed() {
    let own: Vec<&str> = SAMPLES.iter().map(|a| a.name).collect();
    assert_eq!(bites(&everything(), &own), own);
}
#[test]
fn no_folder_is_forgotten() {
    let mut there: Vec<_> = std::fs::read_dir("../../areas").unwrap().map(|d| d.unwrap().file_name().into_string().unwrap()).collect();
    let mut known: Vec<_> = quod_all::AREAS.iter().map(|a| a.name.to_string()).collect();
    there.sort();
    known.sort();
    assert_eq!(there, known, "add the line area-<name> to crates/quod-areas/Cargo.toml");
}

/// A new area may add a meaning to a question of another one. Then this fails, the difference is looked at, and
/// `quod-all lock` writes it down.
#[test]
fn questions_are_read_as_they_were() {
    let now = quod_all::lock::readings(&quod_all::system());
    for (area, text) in now {
        let old = std::fs::read_to_string(quod_all::lock::file(area)).unwrap_or_default();
        let gone: Vec<_> = old.lines().filter(|l| !text.lines().any(|x| x == *l)).collect();
        let new: Vec<_> = text.lines().filter(|l| !old.lines().any(|x| x == *l)).collect();
        assert!(gone.is_empty() && new.is_empty(), "{area}: before {gone:#?}, now {new:#?}\nIf that is right, run quod-all lock");
    }
}

fn slow(_: &mut Cx, a: &[Expr]) -> R {
    // Once is enough to be noticed
    static ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
    let wait = a[0] == (-3).into() && ONCE.swap(false, std::sync::atomic::Ordering::Relaxed);
    let t = quod_num::Busy::start();
    while wait && t.took().as_millis() < 1600 {}
    Ok(Out::Done(Expr::from(1)))
}
fn odd(_: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::from(a[0].as_i64().unwrap_or(0).wrapping_add(1))))
}
/// One of every mistake that an author makes.
static BAD: Area = Area::new("bad", "Mistakes", &[
    Entry::measure("BadMass", "kg", "bulk", &[("2 kg", "Quantity[2, \"kg\"]")]),
    Entry::value("BadValue", "a value that nobody can read back").samples(&[("bad value", "BadValue[1]")]).read(|_| Some(Expr::call("BadValue", vec![Expr::from(2)]))),
    Entry::relation("BadUnits[m: BadMass] -> Power", "a formula with wrong units", "m Quantity[5, \"m/s\"]").examples(&[("BadUnits[Quantity[1, \"kg\"]]", "Quantity[5, \"W\"]")]),
    Entry::run("BadSlow[n: Integer] -> Integer", "spends time and does not say so", Basis::Exact, slow).cite("-").examples(&[("1", "1")]),
    Entry::run("BadPanic[n: Integer] -> Integer", "panics", Basis::Exact, |_, a| Ok(Out::Done(a[7].clone()))).cite("-").examples(&[("1", "1")]),
    Entry::run("BadStop[n: Integer] -> Integer", "gives up without a word", Basis::Exact, |_, _| Err(Stop::raised())).cite("-").examples(&[("1", "1")]),
    Entry::run("BadKind[n: Integer] -> Integer", "gives something else than it says", Basis::Exact, |_, _| Ok(Out::Done(Expr::str("text")))).cite("-").examples(&[("1", "1")]),
    Entry::run("BadLaw[n: Integer] -> Integer", "twice the number, it says", Basis::Exact, odd).laws(&["BadLaw[n] == 2 n"]).examples(&[("BadLaw[1]", "2")]),
    Entry::run("BadClaim[n: Integer] -> Integer", "exact without a reason", Basis::Exact, odd).examples(&[("BadClaim[1]", "2")]),
    Entry::run("BadTests[n: Integer] -> Integer", "tested by nothing that would fail", Basis::Exact, odd).laws(&["IntegerQ[BadTests[n]]"]).examples(&[("BadTests[1] > 0", "True")]),
    Entry::search("BadSearch[n: Integer] -> Integer", "a claim that says nothing about the question", |_, _| Ok(Found::Answer(Expr::from(5), Basis::Exact)), Claim::Whole("value == value")).examples(&[("BadSearch[1]", "5")]),
    Entry::search("BadRoot[f: Any, x: Any] -> Any", "a wrong integral", |_, a| Ok(Found::Answer(Expr::call("Times", vec![a[0].clone(), a[1].clone()]), Basis::Exact)), Claim::Whole("D[value, x] == f")).examples(&[("BadRoot[2, 7]", "14")]),
    Entry::search("BadWhole[n: Integer] -> Integer", "a number with the same square", |_, a| Ok(Found::Answer(a[0].clone(), Basis::Exact)), Claim::Whole("value^2 == n^2")).examples(&[("BadWhole[3]", "3")]),
    Entry::search("BadHolds[n: Integer] -> Integer", "a number with the same square", |_, a| Ok(Found::Answer(a[0].clone(), Basis::Exact)), Claim::Holds("value^2 == n^2")).examples(&[("BadHolds[3]", "3")]),
    Entry::run("BadLater[x: Any] -> Any", "wrong when the number comes later", Basis::Exact, |_, a| Ok(Out::Done(if a[0].is_number() { Expr::from(7) } else { a[0].clone() }))).cite("-").examples(&[("BadLater[1]", "7")]),
    Entry::run("BadSource[n: Integer] -> Integer", "looked up somewhere", Basis::Sourced, |_, a| Ok(Out::Done(a[0].clone()))).examples(&[("BadSource[1]", "1")]),
    Entry::run("BadHead[n: Integer] -> List", "its example shows nothing", Basis::Machine, |_, _| Ok(Out::Done(Expr::list(vec![Expr::from(1)])))).examples(&[("Head[BadHead[1]]", "List")]),
    Entry::run("BadOption[n: Integer, Medium -> Number = 1, Twice -> Truth = False] -> Integer", "forgets an option", Basis::Exact, |_, a| Ok(Out::Done(Expr::from(if a[2].is_sym("True") { 2 } else { 1 })))).cite("-").examples(&[("BadOption[1]", "1")]),
    Entry::means("BadNothing[n: Number] -> Number", "exact numbers that stay as they are", "ArcTan[n] + Sinh[n] + Zeta[3] + Gamma[1/3]").examples(&[("BadNothing[2]", "ArcTan[2] + Sinh[2] + Zeta[3] + Gamma[1/3]")]),
    // Meant for something else, and one word longer than the phrase of the graphs
    Entry::run("BadGrab[n: Any] -> Any", "takes what belongs to others", Basis::Exact, |_, a| Ok(Out::Done(a[0].clone()))).cite("-").ask(&["shortest path from 1 to {n}"]).examples(&[("BadGrab[1]", "1")]),
]);
fn read_all() -> String {
    BAD.entries.iter().map(|e| format!("bad\t{}\tsomebody\t2026\n", e.signature())).collect()
}
fn with(more: &[&'static Area], reviewed: &str) -> System {
    let all: Vec<_> = with_samples().into_iter().chain(more.iter().copied()).collect();
    System::new(&all, quod_all::SETTLED, &all.iter().filter(|a| !more.iter().any(|m| m.name == a.name) && a.name != "molecules").map(|a| signed(a)).chain([signed(&quod_area::BASICS), reviewed.into()]).collect::<String>(), quod_all::shared().world.clone()).unwrap()
}
/// The areas of the program as they are delivered, and one that somebody adds, with its lines in settled.tsv.
fn joined(more: &[&'static Area], settled: &str) -> System {
    let s = System::new(&[quod_all::AREAS, more].concat(), &format!("{}\n{settled}", quod_all::SETTLED), quod_all::REVIEWED, quod_all::shared().world.clone()).unwrap();
    assert_eq!(s.left_out, vec![]);
    s
}
/// The written questions that somebody else now answers instead: whatever a question meant before, it means still.
fn taken(old: &System, now: &System) -> Vec<String> {
    let there = gate::readings(&now.reader);
    let mut v: Vec<String> = gate::readings(&old.reader).into_iter().filter(|(q, before)| !before.iter().all(|e| there[q].contains(e))).map(|(q, before)| format!("{q}: before {before:?}, now {:?}", there[q])).collect();
    v.sort();
    v
}
#[test]
fn every_mistake_is_seen() {
    let s = with(&[&BAD], &read_all());
    let r = gate::check(&s, "bad");
    let ignored: Vec<_> = r.gaps.iter().filter(|m| m.contains("may be ignored")).collect();
    assert!(matches!(ignored[..], [m] if m.contains("BadOption: Medium")), "{:#?}", r.gaps);
    let f = r.faults;
    assert!(!f.iter().any(|m| m.contains("BadNothing")), "{f:#?}");
    for (what, name) in [("units of the formula", "BadUnits"), ("spends only", "BadSlow"), ("fault of the program", "BadPanic"), ("without a reason", "BadStop"), ("not of the kind", "BadKind"), ("gives False", "BadLaw"),
        ("claims to be exact", "BadClaim"), ("every argument", "BadSearch"), ("read as something else", "BadValue"),
        ("just as true of", "BadWhole"), ("with a letter first", "BadLater"), ("and not where", "BadSource")] {
        assert!(f.iter().any(|m| m.contains(what) && m.contains(name)), "{what}: {f:#?}");
    }
    assert!(!f.iter().any(|m| m.contains("just as true") && m.contains("BadHolds")));
    let teeth = gate::teeth(&s, "bad").0;
    assert!(["BadTests", "BadHead"].iter().all(|n| teeth.iter().any(|m| m.contains(n))), "{teeth:?}");
}
#[test]
fn a_new_area_cannot_take_a_question() {
    let s = with(&[&BAD], "");
    // Its phrase shares more words with the text. It does not win by that: the page shows both.
    let r = s.reader.read("shortest path from 1 to 4 in 1-2, 2-3, 3-1, 3-4").readings;
    assert!(r.iter().any(|r| r.expr.head_name() == Some("FindShortestPath")), "{r:?}");
    // And whatever the old areas have in their lists is still read as before: the questions that somebody wrote down, and every
    // phrase with the samples of its kinds. What they answer has not changed by that, and is looked at above.
    let (old, s) = (joined(&[], ""), joined(&[&BAD], ""));
    assert_eq!(taken(&old, &s), Vec::<String>::new());
    let all = gate::each(quod_all::AREAS, |a| gate::wordings(&s, a.name));
    assert_eq!(all.iter().flat_map(|r| &r.faults).collect::<Vec<_>>(), Vec::<&String>::new());
    let checks: usize = all.iter().map(|r| r.checks).sum();
    println!("{checks} phrases");
    assert!(checks > 30_000, "{checks}");
}
/// A phrase that no written question contains: the lists of questions do not notice who takes it, and the phrases do.
#[test]
fn a_phrase_that_nobody_wrote_down_is_missed_too() {
    static GRAB: Area = Area::new("grab", "Grab", &[
        Entry::run("GrabNames[] -> List", "takes what belongs to the curves", Basis::Exact, |_, _| Ok(Out::Done(Expr::list(vec![])))).cite("-").ask(&["list of named curves"]).examples(&[("GrabNames[]", "{}")]),
    ]);
    let (old, s) = (joined(&[], ""), joined(&[&GRAB], "named\tgrab\tcurves\tplanted\n"));
    assert_eq!(gate::wordings(&old, "curves").faults, Vec::<String>::new());
    assert_eq!(taken(&old, &s), Vec::<String>::new());
    let found = gate::wordings(&s, "curves").faults;
    assert!(matches!(&found[..], [m] if m.contains("list of named curves") && m.contains("GrabNames")), "{found:?}");
}
/// `quod-all answers` runs for ten minutes. A question over which the program falls is a line in the file, and not its end.
#[test]
fn a_fault_in_one_question_does_not_end_the_file() {
    // It says that it needs a sign, and reads without it. The reader stops at that in a build for trying things out
    static FALLS: Area = Area::new("falls", "Falls", &[
        Entry::kind("Falling", "reads what it says it cannot", |e| e.is_sym("Falling")).read(|t| t.contains("tripwire").then(|| Expr::sym("Falling"))).only("\u{a7}").samples(&[("\u{a7}", "Falling")]),
        Entry::run("FallOver[x: Falling] -> Integer", "nothing", Basis::Exact, |_, _| Ok(Out::Done(Expr::from(1)))).cite("-").ask(&["fall over {x}"]).examples(&[("FallOver[Falling]", "1")]),
    ]);
    let v = quod_all::answers::answers(&joined(&[&FALLS], ""), &["1 + 1".into(), "fall over tripwire".into()]);
    assert!(matches!(&v[..], [a, b] if a.starts_with("1 + 1\t") && !a.contains("a fault") && b.ends_with("\ta fault of the program\ta fault of the program\t\t") == cfg!(debug_assertions) && b.starts_with("fall over tripwire\t")), "{v:#?}");
}
#[test]
fn only_the_checker_proves_and_only_a_reviewed_entry_is_exact() {
    let s = with(&[&BAD], &read_all());
    let g = |s: &System, q: &str| s.kernel().input(q).unwrap().grade();
    assert_eq!(g(&s, "PrimeFactors[360]"), Grade::Proved);
    assert_eq!(g(&s, "BadRoot[Cos[x], x]"), Grade::Unverified);
    assert_eq!(g(&s, "BadLaw[1]"), Grade::Exact);
    // Something was proved, and it does not settle the question
    let k = s.kernel().input("BadHolds[3]").unwrap();
    assert_eq!(k.grade(), Grade::Checked);
    assert!(k.notes()[0].contains("Proved about this answer"));
    assert_eq!(g(&s, "MolecularFormula[Molecule[\"CCO\"]]"), Grade::Checked, "nobody has read it");
    let none = System::new(&with_samples(), "", "", Arc::new(Nowhere)).unwrap();
    assert!(g(&none, "PrimeFactors[360]") != Grade::Proved);
    assert_eq!(g(&none, "VertexCount[Graph[{{1,2}}]]"), Grade::Checked);
}
fn answers(p: &Page) -> Vec<(String, Grade)> {
    p.answers.iter().map(|a| (a.line.record.show(), a.line.record.grade())).collect()
}
#[test]
fn the_doors_agree() {
    let s = everything();
    for q in ["diameter of 1-2, 2-3", "molar mass of caffeine", "speed of a 2 kg ball with kinetic energy 9 J in km/h", "planets with radius above 10000 km", "main pitch of a tone of 300 Hz"] {
        let p = s.ask(q);
        let [a] = &p.answers[..] else { panic!("{q}") };
        let r = s.kernel().input(&a.line.code.to_string()).unwrap();
        assert_eq!((r.value(), r.grade()), (a.line.record.value(), a.line.record.grade()), "{q}");
        assert_eq!((r.notes(), format!("{:?}", r.conditions())), (a.line.record.notes(), format!("{:?}", a.line.record.conditions())), "{q}");
        assert!(r.value().is_ok(), "{q}");
        // Every card is a cell of the notebook as well.
        for c in &a.cards {
            let r = s.kernel().input(&c.code.to_string()).unwrap();
            assert_eq!((r.value(), r.grade()), (c.record.value(), c.record.grade()), "{q}: {}", c.title);
        }
    }
}
#[test]
fn a_page_says_what_it_did() {
    let s = everything();
    let p = s.ask("density of mercury");
    assert_eq!(p.answers.len(), 2, "two things have that name");
    assert!(answers(&p).iter().all(|a| a.1 == Grade::Sourced));
    let t = System::new(&with_samples(), "mercury\tplanets\telements\tmercury alone is the planet\n", "", Arc::new(Nowhere)).unwrap();
    let p = t.ask("density of mercury");
    assert_eq!((p.answers.len(), p.settled.len()), (1, 1));
    // A card inherits what the answer rests on, although its function is exact.
    let p = s.ask("play a tone of 440 Hz for 2 s");
    assert_eq!(p.answers[0].cards.iter().find(|c| c.title == "Length").unwrap().record.grade(), Grade::Checked);
    // A thing of one area where another area wants its own
    assert_eq!(answers(&s.ask("diameter of benzene"))[0].0, "3");
    assert_eq!(s.ask("radius of gold").misfit.unwrap(), "This needs a planet, and \"gold\" is a chemical element.");
    assert_eq!(s.ask("perimeter of a tone of 40 Hz").misfit.unwrap(), "This needs a triangle, and \"a tone of 40 Hz\" is a sound.");
    assert_eq!(s.ask("area of the triangle with sides 3, 4, 5").answers.len(), 1);
    assert_eq!(s.ask("diameter of the crooked cottage").unknown, ["crooked", "cottage"]);
    assert!(s.ask("edge chromatic number of 1-2, 2-3").text(&s.reader).contains("cannot be computed yet"));
    assert_eq!(s.reader.read("density of iron and gold").readings[0].expr.len(), 2);
}
#[test]
fn a_slip_in_a_phrase_stops_the_start() {
    for (phrase, why) in [("of {x}", "a word of its own"), ("size [a|the] {x}", "outside of round brackets"), ("size of {x} [& please]", "not closed"), ("size of {y}", "no parameter y"), ("size", "not mentioned")] {
        let e = Entry::run("Slip[x: Integer] -> Integer", "a slip", Basis::Exact, odd).ask(Vec::leak(vec![phrase]));
        let a = Box::leak(Box::new(Area::new("slip", "", Vec::leak(vec![e]))));
        let m = System::new(&[a], "", "", Arc::new(Nowhere)).unwrap().left_out.first().map_or(String::new(), |l| l.1.clone());
        assert!(m.contains(why), "{phrase}: {m}");
    }
}
#[test]
fn values_outlive_their_area() {
    let s = everything();
    let g = s.kernel().input("Graph[{{b,a},{c,b}}]").unwrap().value().unwrap().clone();
    let file = wire::encode(&g);
    // A build without graphs opens the file, shows it and saves it unchanged.
    let few: Vec<_> = quod_all::AREAS.iter().copied().filter(|a| a.name == "planets").collect();
    let old = System::new(&few, "", "", Arc::new(Nowhere)).unwrap();
    let there = old.kernel().answer(&wire::decode(&file).unwrap(), Default::default()).value().unwrap().clone();
    assert_eq!(there.to_string(), "Graph[{a, b, c}, {{a, b}, {b, c}}]");
    assert_eq!(s.kernel().answer(&wire::decode(&wire::encode(&there)).unwrap(), Default::default()).value().unwrap(), &g);
}
#[test]
fn letters_options_formulas_and_packs() {
    static LICENCE: quod_area::Pack = quod_area::pack!("../../../LICENSE");
    fn read(_: &mut Cx, _: &[Expr]) -> R {
        Ok(Out::Done(Expr::from(LICENCE.bytes().len() as i64)))
    }
    fn same(_: &mut Cx, a: &[Expr]) -> R {
        Ok(Out::Done(Expr::bool(a[0].any(&mut |t| t.head_name() == Some("Power")))))
    }
    static MORE: Area = Area::new("more", "", &[
        Entry::run("PackSize[n: Integer] -> Integer", "bytes", Basis::Sourced, read),
        Entry::run("IsPower[f: Held] -> Truth", "as it was typed", Basis::Exact, same),
        Entry::means("Doubled[f: Formula] -> Formula", "twice", "Expand[2 f]").ask(&["double {f}"]),
    ]);
    let s = with(&[&MORE], "");
    let show = |q: &str| s.kernel().input(q).unwrap().show();
    assert_eq!(show("IsPower[2^3]"), "True");
    assert_eq!(show("PackSize[1]"), include_str!("../../../LICENSE").len().to_string());
    assert_eq!(show("Length[PrimeFactors[k]]"), "Length[PrimeFactors[k]]");
    assert_eq!(answers(&s.ask("double (x+1)^2"))[0].0, show("2+4x+2x^2"));
    assert!(s.ask("double trouble").answers.is_empty());
    assert_eq!(show("Quantity[1,\"km\"] + x + Quantity[500,\"m\"]"), "x + Quantity[3/2, \"km\"]");
    let _ = No::Input;
}
fn show(s: &System, q: &str) -> String {
    let r = s.kernel().input(q).unwrap();
    r.value().map_or_else(|e| e.text.clone(), |v| v.to_string())
}
/// Two tables with the same names, and names that several rows share.
static TOWNS: Area = Area::new("towns", "Towns", &[
    Entry::facts("Town", "a town|towns", "#source\tinvented for this test\tnone\t2026\nkey\tnames\tInhabitants:Integer:population,inhabitants\tTownArea:km^2:area\tLies:Shire:county\nLondon (England)\tlondon\t8799800\t1572\tKent\nLondon (Canada)\tlondon\t422324\t420.35\tEssex\nMercury (Nevada)\tmercury\t\t\tKent\nSão Paulo\tsampa\t11451245\t1.521e3\tEssex\nRome\troma\t2749031\t1285\tKent\n"),
    Entry::facts("Shire", "a county|counties", "#source\tinvented for this test\tnone\t2026\nkey\tnames\tShireArea:km^2:area\nKent\t\t3738\nEssex\t\t3465\n"),
]);
#[test]
fn names_may_be_shared() {
    let s = with(&[&TOWNS], "");
    assert_eq!(s.left_out, vec![]);
    let p = s.ask("population of london");
    assert_eq!(p.answers.len(), 2);
    assert!(p.answers.iter().any(|a| a.label == "London (Canada), a town"));
    assert_eq!(s.ask("mercury").answers.len() + s.ask("mercury").more.len(), 3, "a planet, an element and a town");
    // Lists show every pair
    let p = s.ask("population of london and rome");
    let shown = |p: &Page| { let mut v: Vec<_> = p.answers.iter().map(|a| a.line.record.value().unwrap().to_string()).collect(); v.sort(); v };
    assert_eq!(shown(&p), ["{422324, 2749031}", "{8799800, 2749031}"]);
    assert_eq!(shown(&s.ask("population of sao paulo")), ["11451245"]);
    assert_eq!(show(&s, "Inhabitants[Entity[\"Town\", \"Sao Paulo\"]]"), "11451245");
    assert_eq!(show(&s, "TownArea[Entity[\"Town\", \"sampa\"]]"), "Quantity[1521, \"km^2\"]");
    assert!(show(&s, "Inhabitants[Entity[\"Town\", \"London\"]]").contains("Several are called"));
    assert!(show(&s, "Inhabitants[Entity[\"Town\", \"Mercury (Nevada)\"]]").contains("no population"));
    assert_eq!(show(&s, "ShireArea[Lies[Entity[\"Town\", \"Rome\"]]]"), "Quantity[3738, \"km^2\"]");
}
#[test]
fn a_bad_area_does_not_stop_the_others() {
    for (text, why) in [("7,5", "is not a number"), ("7e12x", "is not a number"), ("n/a", "is not a number")] {
        let rows = String::leak(format!("#source\tx\ty\t2026\nkey\tnames\tSize:m:size\na\t\t{text}\n"));
        let a: &'static Area = Box::leak(Box::new(Area::new("wrong", "", Vec::leak(vec![Entry::facts("Wrong", "a wrong|wrongs", rows)]))));
        let s = System::new(&[quod_all::AREAS, &[a]].concat(), quod_all::SETTLED, quod_all::REVIEWED, Arc::new(Nowhere)).unwrap();
        assert!(s.left_out[0].1.contains(why) && s.left_out[0].1.contains("Size of a"), "{:?}", s.left_out);
        assert_eq!(answers(&s.ask("area of a circle with radius 5"))[0].0, "25*Pi");
        assert!(!gate::check(&s, "wrong").faults.is_empty());
    }
    // The second of two areas with the same name of a kind
    static TWICE: Area = Area::new("twice", "", &[Entry::measure("Mass", "kg", "mass", &[])]);
    assert_eq!(System::new(&[&TWICE], "", "", Arc::new(Nowhere)).unwrap().left_out[0].0, "twice");
}
/// Several sources, figures of different years, and the packed form of the same table.
#[test]
fn figures_say_where_and_when() {
    let rows = "#edition\t7\n#source\tOffice A\tCC0\t2026\n#source\tOffice B\tfree\t2025\tPeople\nkey\tnames\tWidth:km:width\tPeople:Integer:people\nNorth\t\t120\t500@2019\nSouth\t\t80\t700@2024\nWest\t\t10\t\n";
    let plain = Entry::facts("Shire", "a shire|shires", String::leak(rows.to_string()));
    let packed = Entry::packed("Shire", "a shire|shires", Vec::leak(quod_data::pack(rows).unwrap()));
    for e in [plain, packed] {
        let a: &'static Area = Box::leak(Box::new(Area::new("shires", "", Vec::leak(vec![e]))));
        let s = with(&[a], "");
        let of = |q: &str| {
            let r = s.kernel().input(q).unwrap();
            let x = r.sources()[0].clone();
            (r.show().lines().next().unwrap_or("").to_string(), x.name.clone(), x.valid.clone().unwrap_or_default())
        };
        assert_eq!(of("People[Entity[\"Shire\", \"North\"]]"), ("500".into(), "Office B, edition 7 of the table".into(), "2019".into()));
        assert_eq!(of("Width[Entity[\"Shire\", \"North\"]]").1, "Office A, edition 7 of the table");
        let most = of("EntityMax[\"Shire\", \"People\"]");
        assert!(most.0.contains("South") && most.2 == "2019 to 2024", "{most:?}");
    }
}
#[test]
fn quantities_keep_their_meaning() {
    let s = read(quod_all::AREAS.to_vec());
    assert!(show(&s, "KineticEnergy[Quantity[1,\"kg\"], Quantity[1,\"m\"]]").contains("needs a speed"));
    for q in ["LinearMomentum[Quantity[-1,\"kg\"], Quantity[1,\"m/s\"]]", "KineticEnergy[Quantity[1,\"kg\"], Quantity[3*10^8,\"m/s\"]]", "SolveFor[\"Circle\",\"radius\",{\"area\"->Quantity[-1,\"m^2\"]}]"] {
        assert!(s.kernel().input(q).unwrap().value().is_err(), "{q}: {}", show(&s, q));
    }
    // A formula that somebody else has read is exact, forwards and backwards, and letters bring their conditions
    for (q, v) in [("SolveFor[\"Circle\",\"area\",{\"r\"->5}]", "25*Pi"), ("SolveFor[\"KineticEnergy\",\"v\",{\"m\"->Quantity[2,\"kg\"],\"KineticEnergy\"->Quantity[9,\"J\"]}]", "Quantity[3, \"m/s\"]")] {
        let r = s.kernel().input(q).unwrap();
        assert_eq!((r.show().lines().next().unwrap_or(""), r.grade()), (v, Grade::Exact));
    }
    assert!(!s.kernel().input("SolveFor[\"Circle\",\"area\",{\"r\"->x}]").unwrap().conditions().is_empty());
    assert!(show(&s, "SolveFor[\"KineticEnergy\",\"m\",{\"v\"->Quantity[0,\"m/s\"],\"KineticEnergy\"->Quantity[0,\"J\"]}]").contains("do not settle"));
    static SHOP: Area = Area::new("shop", "", &[Entry::relation("Total1[a: Money, b: Money] -> Money", "both together", "a + b").letters(&[("a", "first"), ("b", "second")]).ask(&["both together"])]);
    let m = with(&[&SHOP], "");
    assert_eq!(show(&m, "Total1[Quantity[5,\"EUR\"], Quantity[7,\"EUR\"]]"), "Quantity[12, \"EUR\"]");
    assert!(show(&m, "Total1[Quantity[5,\"EUR\"], Quantity[7,\"USD\"]]").contains("rate of exchange"));
    assert!(show(&s, "Quantity[1,\"nonsense\"] + Quantity[1,\"m\"]").contains("nonsense"));
    assert!(s.ask("circle with radius 5 and diameter 3 cm").answers.iter().all(|a| a.line.record.value().is_err()));
}
#[test]
fn a_handle_moves_the_picture() {
    let s = everything();
    let v = s.kernel().input("TrianglePlot[Triangle[3,4,5]]").unwrap().value().unwrap().clone();
    let svg = quod_host::draw::svg(&v, 400.0, &|e| e.to_string()).unwrap();
    assert!(svg.starts_with("<svg") && svg.contains("data-handle=\"0\""));
    let rules = s.kernel().answer(&quod_host::draw::pulled(&v, 0, [6.0, 2.0]).unwrap(), Default::default()).value().unwrap().clone();
    assert_eq!(rules.to_string(), "{\"#\" -> Triangle[3, 4, 6]}");
    let e = quod_host::draw::redraw(&quod_expr::parse("TrianglePlot[Triangle[3,4,5], Labels -> True]").unwrap(), &rules).unwrap();
    assert_eq!(s.kernel().answer(&e, Default::default()).value().unwrap().to_string(), show(&s, "TrianglePlot[Triangle[3,4,6]]"));
    // Text is text
    let v = s.kernel().input("Drawing[{{\"text\",{0,0},\"<script>\",\"ink\",0}},{\"range\"->{{0,1},{0,1}}}]").unwrap().value().unwrap().clone();
    assert!(quod_host::draw::svg(&v, 100.0, &|e| e.to_string()).unwrap().contains("&lt;script&gt;"));
}
#[test]
fn a_search_has_its_variable_to_itself() {
    fn find(cx: &mut Cx, a: &[Expr]) -> R<Found> {
        let (f, x) = (&a[0], &a[1]);
        // f = c x, and the answer c x^2/2
        let c = cx.value(&Expr::call("ReplaceAll", vec![f.clone(), Expr::call("Rule", vec![x.clone(), Expr::from(1)])]))?;
        Ok(Found::Answer(Expr::call("Times", vec![c, Expr::call("Power", vec![x.clone(), Expr::from(2)]), Expr::frac(1, 2)]), Basis::Unchecked))
    }
    static A: Area = Area::new("own", "", &[Entry::search("Area1[f: Any, x: Variable] -> Any", "a primitive of c x", find, Claim::Whole("D[value, x] == f")).binds("x")]);
    let s = with(&[&A], "own\tArea1[f: Any, x: Variable] -> Any\tsomebody\t2026\n");
    let mut k = s.kernel();
    let r = k.input("Area1[3 x, x]").unwrap();
    assert_eq!((r.show(), r.grade()), ("3*x^2/2".into(), Grade::Proved));
    assert!(k.input("x = 5").unwrap().value().is_ok());
    let r = k.input("Area1[3 x, x]").unwrap();
    assert!(r.grade() != Grade::Proved, "its claim was about another name");
    assert_eq!(r.show(), "75/2", "the answer speaks about x, which is 5 now");
}
/// A point in the plane keeps to its grid and to its range, and says what it is.
#[test]
fn a_point_in_the_plane_is_pulled_on_its_grid() {
    use quod_area::draw::{Picture, Way};
    let x = [Expr::sym("x"), Expr::sym("y")];
    let v = Picture::new([-5.0, 5.0], [-5.0, 5.0]).handle([1.0, 1.0], Way::Plane([[-5.0, 5.0], [-5.0, 5.0]]), &["x", "y"], &[("#", Expr::list(x.to_vec()))]).bare("Point A", Some([1, 2])).done();
    assert!(quod_area::draw::is(&v));
    let svg = quod_host::draw::svg(&v, 400.0, &|e| e.to_string()).unwrap();
    assert!(svg.contains("Point A") && svg.contains("data-step") && svg.contains("bare"), "{svg}");
    let s = everything();
    let to = |at| s.kernel().answer(&quod_host::draw::pulled(&v, 0, at).unwrap(), Default::default()).value().unwrap().to_string();
    assert_eq!(to([2.3, -1.8]), "{\"#\" -> {5/2, -2}}");
    assert_eq!(to([99.0, 0.1]), "{\"#\" -> {5, 0}}");
    // A page hands the picture back as text, and there a half is 1/2, a division
    let again = quod_expr::parse(&v.to_string()).unwrap();
    assert_eq!(s.kernel().answer(&quod_host::draw::pulled(&again, 0, [2.3, -1.8]).unwrap(), Default::default()).value().unwrap().to_string(), "{\"#\" -> {5/2, -2}}");
}
/// The hand of a clock: its number keeps to a grid too, the keys find the next place on the circle, and behind the last one
/// comes the first.
#[test]
fn a_point_on_a_circle_goes_round_in_steps() {
    use quod_area::draw::{Picture, Way};
    let around = |k: f64| [(k / 60.0 * std::f64::consts::TAU).sin(), (k / 60.0 * std::f64::consts::TAU).cos()];
    let circle: Vec<[f64; 2]> = (0..=60).map(|k| if k == 60 { around(0.0) } else { around(k as f64) }).collect();
    let v = Picture::new([-1.0, 1.0], [-1.0, 1.0]).handle(around(55.0), Way::Path(circle, [0.0, 60.0]), &["v"], &[("#", Expr::sym("v"))]).grip("The long hand", Some([5, 1])).done();
    let svg = quod_host::draw::svg(&v, 400.0, &|e| e.to_string()).unwrap();
    assert!(svg.contains("data-next=\"208.00 8.00\"") && svg.contains("data-prev=\"34.79 108.00\"") && !svg.contains("data-step"), "{svg}");
    assert_eq!(quod_host::draw::pulled(&v, 0, around(17.4)).unwrap().args()[0].to_string(), "15");
}
/// What the contract offers beside values: random numbers, what is only supposed, rules in a working, models.
#[test]
fn chance_suppositions_rules_and_models() {
    use quod_area::{Line, Solved};
    fn dice(cx: &mut Cx, _: &[Expr]) -> R {
        cx.rests_on(Basis::Sampled);
        Ok(Out::Done(Expr::from(cx.random("dice")?.below(1 << 40) as i64)))
    }
    fn spread(cx: &mut Cx, a: &[Expr]) -> R {
        cx.supposes("independent", vec![a[0].clone()])?;
        cx.line(Line { drops: vec![Expr::from(1)], inside: vec![Line::new("OwnInner", a[0].clone(), a[0].clone())], ..Line::new("OwnRule", a[0].clone(), Expr::from(2)) });
        cx.step("NoRule", a[0].clone(), Expr::from(2));
        Ok(Out::Done(Expr::from(2)))
    }
    fn both(cx: &mut Cx, a: &[Expr]) -> R {
        Ok(Out::Done(Expr::str(match cx.solve(&a[0], 1_000_000)? { Solved::All(v) => format!("all {}", v.len()), Solved::Free(_, v) => format!("free {v:?}"), Solved::Contradiction(v) => format!("against {v:?}"), _ => "some".into() })))
    }
    static A: Area = Area::new("own", "Own", &[
        Entry::run("OwnDice[] -> Integer", "a number", Basis::Sampled, dice).examples(&[("OwnDice[] < 2^40", "True")]),
        Entry::run("OwnSpread[x: Number] -> Any", "a spread", Basis::Exact, spread).cite("-").ask(&["own spread of {x}"]).examples(&[("OwnSpread[3]", "2")]),
        Entry::run("OwnModel[m: Model] -> Text", "how many", Basis::Exact, both).cite("-").examples(&[("OwnModel[Model[{}, {}, {}]]", "\"all 1\"")]),
        Entry::rule("OwnRule", "because it is so", "a_ + b_", "b + a"),
        Entry::rule("OwnInner", "seen more closely", "a_", "a"),
    ]);
    let s = with(&[&A], "own\tOwnSpread[x: Number] -> Any\tsomebody\t2026\n");
    let two = show(&s, "{OwnDice[], OwnDice[]}");
    let v: Vec<&str> = two.trim_matches(['{', '}']).split(", ").collect();
    assert!(v[0] != v[1] && two == show(&s, "{OwnDice[], OwnDice[]}"), "two throws differ, and a second session has the same two: {two}");
    let asked = s.ask("own spread of 3");
    let page = &asked.answers.first().unwrap_or_else(|| panic!("{:?} {:?}", asked.unknown, asked.misfit)).line.record;
    assert_eq!(page.conditions().iter().map(|c| c.pred.to_string()).collect::<Vec<_>>(), ["Supposed[\"independent\", 3]"]);
    assert_eq!((page.steps()[0].rule, page.steps()[0].inner[0].rule), ("OwnRule", "OwnInner"));
    let f = gate::check(&s, "own").faults;
    assert!(f.iter().all(|m| m.contains("the rule NoRule")) && !f.is_empty(), "{f:?}");
    let free = "Model[{{\"x\", {-Infinity, Infinity}, {}}, {\"y\", {-Infinity, Infinity}, {}}}, {x + y == 3}, {}]";
    assert!(show(&s, &format!("OwnModel[{free}]")).contains("free"));
    assert!(show(&s, &format!("OwnModel[{}]", free.replace("{x + y == 3}", "{x == 3, y == 1, x == y}"))).contains("against"));
    assert!(show(&s, &format!("OwnModel[{}]", free.replace("{x + y == 3}", "{Connect[x, y]}"))).contains("cannot be worked out yet"));
}
#[test]
fn a_review_ends_with_a_change() {
    let dir = std::env::temp_dir().join(format!("quod-review-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let source = |law: &str, code: &str| format!("pub const AREA: Area = Area::new(\"t\", \"T\", &[\n    // a remark\n    Entry::run(\"F[x: Any] -> Any\", \"f\", Basis::Exact, f).laws(&[\"{law}\"]),\n    Entry::means(\"G[x: Any] -> Any\", \"g\", \"x\"),\n]);\nfn f() {{ {code} }}\n");
    let write = |t: String| std::fs::write(dir.join("src/lib.rs"), t).unwrap();
    let state = || review::read(&dir).into_iter().map(|r| r.by.is_some()).collect::<Vec<_>>();
    write(source("F[x] == x", "1"));
    let lines: String = review::read(&dir).iter().map(|r| format!("{}\t{}\tsomebody\t2026-12-23\n", r.sig, r.hash)).collect();
    std::fs::write(dir.join("reviewed.tsv"), lines).unwrap();
    assert_eq!(state(), [true, true]);
    assert!(review::read(&dir).iter().all(|r| r.signed()));
    write(source("F[x] == x", "1").replace("a remark", "another remark"));
    assert_eq!(state(), [true, true]);
    write(source("F[x] == 2 x", "1"));
    assert_eq!(state(), [false, true]);
    write(source("F[x] == x", "2"));
    assert_eq!(state(), [false, true], "changed code sends back what has code");
    // A program that compared an entry with another one has not read it
    write(source("F[x] == x", "1"));
    std::fs::write(dir.join("reviewed.tsv"), review::read(&dir).iter().map(|r| format!("{}\t{}\tprogram: compared\t2026-12-23\n", r.sig, r.hash)).collect::<String>()).unwrap();
    assert!(review::read(&dir).iter().all(|r| r.by.is_some() && !r.signed()));
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn no_person_has_read_the_graphs() {
    // Nine entries carry the mark of a program. The grade and the sentence on the page must not make a person of it.
    let s = quod_all::system();
    let t = s.reader.table.clone();
    assert!(t.of_area("graphs").map(|k| t.at(k)).all(|f| !f.reviewed));
    let mut k = s.kernel();
    assert_eq!(k.input("GraphDiameter[Graph[{{1,2}}]]").unwrap().grade(), Grade::Checked);
    let page = quod_all::door::open(&s, "average degree of 1-2, 2-3", &quod_ask::Context::default(), &mut k).0.finish(&mut k);
    assert!(page.text().contains("no person has read over the formula"), "{}", page.text());
}
#[test]
fn what_can_hurt_waits_for_a_reader_from_the_field() {
    fn half(_: &mut Cx, a: &[Expr]) -> R {
        Ok(Out::Done(a[0].clone()))
    }
    static RISKY: Area = Area::new("risky", "", &[Entry::run("Dose[x: Integer] -> Integer", "how much", Basis::Machine, half).ask(&["dose for {x}"]).examples(&[("Dose[1]", "1")])]).expert("a doctor");
    static HOME: Area = Area::new("home", "", &[
        Entry::run("FuseSize[x: Integer] -> Integer", "the fuse", Basis::Machine, half).expert("an electrician"),
        Entry::run("TileCount[x: Integer] -> Integer", "tiles", Basis::Machine, half),
    ]);
    let s = |read: &str| System::new(&[&RISKY, &HOME], "", read, Arc::new(Nowhere)).unwrap();
    assert!(show(&s(""), "Dose[1]").contains("stays off until a doctor has read it"));
    assert!(show(&s(""), "FuseSize[1]").contains("stays off until an electrician has read it"));
    assert_eq!(show(&s(""), "TileCount[1]"), "1");
    assert_eq!(show(&s("risky\tDose[x: Integer] -> Integer\tDr Example\n"), "Dose[1]"), "1");
}
#[allow(dead_code)]
mod review {
    include!("../../quod-areas/review.rs");
}
/// The list that the browser has gives the same entries and the same readings.
#[test]
fn areas_whose_entries_come_later() {
    for (a, b) in quod_all::AREAS.iter().zip(quod_all::LATER) {
        assert_eq!((a.name, a.count()), (b.name, b.count()));
        assert!((0..a.count()).all(|k| a.entry(k).signature() == b.entry(k).signature() && a.entry(k).examples_of() == b.entry(k).examples_of()), "{}", a.name);
    }
    let [here, later] = [quod_all::AREAS, quod_all::LATER].map(|a| System::new(a, quod_all::SETTLED, quod_all::REVIEWED, Arc::new(Nowhere)).unwrap());
    for q in ["2 cups of flour in grams", "square numbers up to 100", "sunrise in Oslo on 1 May 2027", "{1, 2", "is zero even"] {
        let r = |s: &System| s.reader.read(q).readings.iter().map(|r| r.expr.to_string()).collect::<Vec<_>>();
        assert_eq!(r(&here), r(&later), "{q}");
    }
}
