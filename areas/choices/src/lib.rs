//! The best of many: the largest or the least value under conditions, what to pack, buy, cut and make, who does what and when,
//! and the shape, the price and the order that cost least.
//!
//! Typical questions: maximise 3x + 5y with x <= 4, 2y <= 12, 3x + 2y <= 18 | cheapest way to buy 23 eggs: 6 for 2.10, 10 for
//! 3.20 | who works when: anna mon tue, ben tue wed | when can everyone meet: anna 9-12, ben 10-15 | largest area with 100 m of
//! fence | critical path: a 3, b 2 after a | round robin for 6 teams
//! Truth: every best answer passes a second, small check in `certify` that does not know how it was found; examples from
//! textbooks, and counts of all cases in Python
//! Traps: "best found" is not "best": where a search was stopped it says so and names what could still be better; conditions
//! that contradict each other are named; a value without end; an edge that does not belong to it; whole numbers or not
//! Later: squares and cones as goals, large models, timetables with wishes
#![forbid(unsafe_code)]
use quod_area::{Area, Basis, Basis::Exact, Cx, Entry, No, Out, R};
use quod_expr::Expr;
mod certify;
mod pick;
mod plan;
mod read;
mod shape;
mod time;

const BOOK: &str = "F. S. Hillier and G. J. Lieberman, Introduction to Operations Research, the example of the Wyndor Glass Co.";
const DUAL: &str = "G. B. Dantzig, Linear Programming and Extensions, 1963: the theorem of duality";
const COUNTED: &str = "all cases were counted in Python";
const ALGEBRA: &str = "worked out by completing the square, and again with SymPy";

/// The largest or the least value: in fractions if everything is linear, else by the kernel.
fn best(cx: &mut Cx, a: &[Expr], max: bool) -> R {
    // "maximise P = 3 x + 5 y": the name in front says nothing about it
    let f = match a[0].args_of("Equal") { Some([n, f]) if n.as_sym().is_some() && !f.variables().contains(n) => f, _ => &a[0] };
    let c = &a[1];
    let vars = plan::letters(f, c);
    if vars.is_empty() {
        return cx.refuse(No::Input, "There is no letter in it that could be chosen");
    }
    let Some(all) = plan::single(c) else { return cx.refuse(No::Input, "A condition compares two sides: x + y <= 4, or says that x is a whole number") };
    if let Some(p) = plan::Plan::of(f, c, vars.clone(), max) {
        return plan::answer(cx, &p);
    }
    if all.iter().any(|e| e.args_of("Element").is_some()) {
        return cx.refuse(No::Unsupported, "With whole numbers only sums of letters with numbers in front are understood here yet, such as 3 x + 5 y");
    }
    let goal = Expr::list([vec![f.clone()], all].concat());
    let v = cx.value(&Expr::call(if max { "Maximize" } else { "Minimize" }, vec![goal, Expr::list(vars.clone())]))?;
    let Some([m, at]) = v.args_of("List") else { return cx.refuse(No::Unsupported, "No method here finds the best value of this and shows that it is the best") };
    if m.any(&mut |e| e.is_sym("Infinity") || e.is_sym("DirectedInfinity")) {
        return cx.refuse(No::Undefined, if at.is_empty() { "Either nothing keeps all the conditions, or the value goes on without end" } else { "There is no best value: it goes on without end while all conditions hold" });
    }
    let place = |x: &Expr| at.args_of("List").and_then(|l| l.iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0] == *x).map(|r| r[1].clone()));
    let mut out = vec![read::rule(if max { "maximum" } else { "minimum" }, m.clone())];
    out.extend(vars.iter().filter_map(|x| Some(read::rule(x.to_string(), place(x)?))));
    cx.note("The whole plane or space was cut into parts on which nothing changes its sign, and none of them has a better value");
    Ok(Out::Done(Expr::list(out)))
}
/// `LinearOptimization` finds the least value and gives the place.
fn linear(cx: &mut Cx, a: &[Expr]) -> R {
    let vars: Vec<Expr> = a[2].args_of("List").map_or(vec![a[2].clone()], |l| l.to_vec());
    let bare = |v: &Expr| v.args_of("Element").map_or(v.clone(), |e| e[0].clone());
    let whole = vars.iter().filter(|v| v.args_of("Element").is_some()).cloned();
    let c = Expr::list(a[1].args_of("List").map_or(vec![a[1].clone()], |l| l.to_vec()).into_iter().chain(whole).collect());
    let names: Vec<Expr> = vars.iter().map(bare).collect();
    let Some(p) = plan::Plan::of(&a[0], &c, names.clone(), false) else { return cx.refuse(No::Input, "The goal and the conditions have to be sums of the letters with numbers in front, and every letter has to be named") };
    let Out::Done(v) = plan::answer(cx, &p)? else { return cx.refuse(No::Unsupported, "No best value was found") };
    let at = |x: &Expr| v.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() == Some(&x.to_string())).map(|r| Expr::call("Rule", vec![x.clone(), r[1].clone()]));
    Ok(Out::Done(Expr::list(names.iter().filter_map(at).collect())))
}
fn wanted(t: &str) -> Option<Expr> {
    let t = t.trim();
    let n = t.strip_suffix('%').or_else(|| t.strip_suffix("percent"))?;
    quod_area::unit::exact(n.trim())
}
/// `20 by 30 cm`, `20 x 30`
fn sheet(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace(" by ", " x ").replace('×', " x ");
    let (a, b) = t.split_once(" x ").or_else(|| t.split_once('x'))?;
    let b = quod_area::unit::read(b.trim()).filter(|e| e.args_of("Quantity").is_some()).or_else(|| quod_area::unit::exact(b.trim()))?;
    let a = quod_area::unit::read(a.trim()).filter(|e| e.args_of("Quantity").is_some()).or_else(|| { let n = quod_area::unit::exact(a.trim())?; Some(b.args_of("Quantity").map_or(n.clone(), |q| Expr::call("Quantity", vec![n, q[1].clone()]))) })?;
    Some(Expr::list(vec![a, b])).filter(is_sheet)
}
fn is_sheet(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| v.len() == 2 && v.iter().all(|x| read::price(x).is_some_and(|n| !n.0.is_neg() && !n.0.is_zero())))
}
fn teams(t: &str) -> Option<Expr> {
    let v: Vec<&str> = t.split([',', ';']).flat_map(|p| p.split(" and ")).map(str::trim).filter(|p| !p.is_empty()).collect();
    (v.len() > 1 && v.iter().all(|n| n.len() < 30 && n.contains(char::is_alphabetic) && n.split(' ').count() < 4)).then(|| Expr::list(v.into_iter().map(Expr::str).collect()))
}
fn is_teams(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| v.len() > 1 && v.iter().all(|n| n.as_str().is_some()))
}

macro_rules! max { () => { "[(solve|linear program|solve the linear program|solve the linear programming problem|linear programming|lp)] [:] (maximise|maximize|maximum of|maximum value of|max|largest value of|greatest value of|highest value of|biggest value of|what is the maximum of|find the maximum of|what is the largest value of) [(cost|the cost|costs|total cost|profit|the profit|revenue|the revenue|income)] [(of|=|:)]" } }
macro_rules! min { () => { "[(solve|linear program|solve the linear program|solve the linear programming problem|linear programming|lp)] [:] (minimise|minimize|minimum of|minimum value of|min|least value of|smallest value of|lowest value of|what is the minimum of|find the minimum of|what is the smallest value of|what is the least value of) [(cost|the cost|costs|total cost|profit|the profit|revenue|the revenue|income)] [(of|=|:)]" } }
macro_rules! under { () => { "[,] (with|where|if|when|subject to|such that|so that|under|given|given that|under the conditions|with the conditions|under the constraints|constraints|s.t.|st) [:]" } }

pub const AREA: Area = Area::new("choices", "Best choices", &[
    // ---------- kinds ----------
    Entry::kind("PlanConditions", "conditions, one after the other: x + y <= 4, x at least 0, x and y whole numbers", read::is_conditions).read(read::conditions).said(read::conditions_said)
        .samples(&[("x <= 4, y <= 6", "{x <= 4, y <= 6}"), ("x at least 0 and y at most 5", "{x >= 0, y <= 5}")]),
    Entry::kind("ScoreRows", "names with the same number of numbers each: anna 5 3, ben 2 6", read::is_table).read(read::read_table).said(read::table_said).samples(&[("anna 5 3, ben 2 6", "{{\"anna\", {5, 3}}, {\"ben\", {2, 6}}}")]),
    Entry::kind("NamedPairs", "names with two numbers each: tent 3 kg worth 10, stove 2 kg worth 6", read::is_pairs).read(read::read_pairs).said(read::table_said).samples(&[("tent 3 kg worth 10, stove 2 kg worth 6", "{{\"tent\", {Quantity[3, \"kg\"], 10}}, {\"stove\", {Quantity[2, \"kg\"], 6}}}")]),
    Entry::kind("PackRoom", "how much can be carried: 5, 5 kg", |e| read::amount(e).is_some_and(|a| quod_area::unit::unit(a.1).is_some())).read(read::read_room).samples(&[("5", "5"), ("5 kg", "Quantity[5, \"kg\"]")]),
    Entry::kind("NumberRow", "some numbers: 3, 4, 5", read::is_numbers).read(read::read_numbers).samples(&[("3, 4, 5", "{3, 4, 5}")]),
    Entry::kind("PackOffers", "packs with their prices: 6 for 2.10, 10 for 3.20", read::is_packs).read(read::read_packs).said(read::packs_said).samples(&[("6 for 2.10, 10 for 3.20", "{{6, 21/10}, {10, 16/5}}")]),
    Entry::kind("CutPieces", "how many pieces of which length: 3 of 80 cm and 4 of 50 cm", read::is_cuts).read(read::read_cuts).said(read::cuts_said).samples(&[("3 of 80 cm and 4 of 50 cm", "{{3, Quantity[80, \"cm\"]}, {4, Quantity[50, \"cm\"]}}")]),
    Entry::kind("SawWidth", "the width of a saw cut: 3 mm, or 0", |e| e.as_i64() == Some(0) || read::millimetres(e).is_some()).read(|t| quod_area::unit::read(t).filter(|e| read::millimetres(e).is_some())).samples(&[("3 mm", "Quantity[3, \"mm\"]")]),
    Entry::kind("SalePrice", "a price, with or without the sign of its money: 20, $20", |e| plan::number(e).is_some()).read(|t| quod_area::unit::exact(t.trim().trim_start_matches(['$', '\u{20ac}', '\u{a3}']).trim_end_matches(['$', '\u{20ac}', '\u{a3}']).trim())).samples(&[("$20", "20"), ("2.50", "5/2")]),
    Entry::kind("FreeTimes", "who is free from when to when: anna 9-12, ben 10:30-15", read::is_free).read(read::read_free).said(read::free_said).samples(&[("anna 9-12, ben 10-15", "{{\"anna\", {{9, 12}}}, {\"ben\", {{10, 15}}}}")]),
    Entry::kind("WhoCan", "who can work when: anna mon tue, ben tue wed", read::is_can).read(read::read_can).said(read::can_said).samples(&[("anna mon tue, ben tue wed", "{{\"anna\", {\"monday\", \"tuesday\"}}, {\"ben\", {\"tuesday\", \"wednesday\"}}}")]),
    Entry::kind("TaskList", "tasks, how long they take and what they wait for: a 3, b 2 after a", read::is_tasks).read(read::read_tasks).said(read::tasks_said).samples(&[("a 3, b 2 after a", "{{\"a\", 3, {}}, {\"b\", 2, {\"a\"}}}")]),
    Entry::kind("SheetSides", "the two sides of a sheet: 20 by 30 cm", is_sheet).read(sheet).samples(&[("20 by 30 cm", "{Quantity[20, \"cm\"], Quantity[30, \"cm\"]}")]),
    Entry::kind("TeamNames", "two or more names: lions, tigers, bears", is_teams).read(teams).samples(&[("lions, tigers, bears", "{\"lions\", \"tigers\", \"bears\"}")]),
    Entry::kind("WantedPercent", "a share in percent: 20 %", |e| plan::number(e).is_some_and(|r| !r.is_neg() && r <= 100.into())).read(wanted).said(|e| format!("{e} %")).samples(&[("20 %", "20")]),

    // ---------- the best value under conditions ----------
    Entry::run("LargestUnder[f: Formula, conditions: PlanConditions] -> List", "the largest value of a formula while all conditions hold, where it is, and why nothing is larger", Exact, |cx, a| best(cx, a, true)).cite(BOOK)
        .ask(&["maximise {f} with {conditions}", concat!(max!(), " {f} ", under!(), " {conditions}")]).cards(&[("What the conditions allow", "PlanPicture[f, conditions, True]")])
        .examples(&[
            ("maximise 3x + 5y with x <= 4, 2y <= 12, 3x + 2y <= 18", "{\"maximum\" -> 36, \"x\" -> 2, \"y\" -> 6, \"limits that hold it back\" -> {2 y <= 12, 3 x + 2 y <= 18}, \"one more on the right of 2*y <= 12\" -> 3/2, \"one more on the right of 3*x + 2*y <= 18\" -> 1}"),
            ("maximise 5x + 4y with 6x + 4y at most 24, x + 2y at most 6 and x, y >= 0", "{\"maximum\" -> 21, \"x\" -> 3, \"y\" -> 3/2, \"limits that hold it back\" -> {6 x + 4 y <= 24, x + 2 y <= 6}, \"one more on the right of 6*x + 4*y <= 24\" -> 3/4, \"one more on the right of x + 2*y <= 6\" -> 1/2}"),
            ("maximise 5x + 4y subject to 6x + 4y <= 24, x + 2y <= 6, x and y whole numbers", "{\"maximum\" -> 20, \"x\" -> 4, \"y\" -> 0}"),
            ("maximise profit 5x + 4y with x <= 3, y <= 1", "{\"maximum\" -> 19, \"x\" -> 3, \"y\" -> 1, \"limits that hold it back\" -> {x <= 3, y <= 1}, \"one more on the right of x <= 3\" -> 5, \"one more on the right of y <= 1\" -> 4}"),
            ("maximise x y with x + y = 10", "{\"maximum\" -> 25, \"x\" -> 5, \"y\" -> 5}"),
            ("LargestUnder[x + y, {x <= 3, y >= 0}]", "refused grows without end"),
            ("LargestUnder[x, {x <= 2, x >= 5}]", "refused contradict each other"),
            ("LargestUnder[x, {x < 2, x >= 0}]", "refused never reaches it"),
        ]),
    Entry::run("SmallestUnder[f: Formula, conditions: PlanConditions] -> List", "the least value of a formula while all conditions hold, where it is, and why nothing is less", Exact, |cx, a| best(cx, a, false)).cite(DUAL)
        .ask(&["minimise {f} with {conditions}", concat!(min!(), " {f} ", under!(), " {conditions}")]).cards(&[("What the conditions allow", "PlanPicture[f, conditions]")])
        .examples(&[
            ("minimise 2x + 3y with x + y >= 4, x + 3y >= 6, x >= 0, y >= 0", "{\"minimum\" -> 9, \"x\" -> 3, \"y\" -> 1, \"limits that hold it back\" -> {x + y >= 4, x + 3 y >= 6}, \"one more on the right of x + y >= 4\" -> 3/2, \"one more on the right of x + 3*y >= 6\" -> 1/2}"),
            ("minimize cost 2x + 3y with x + y >= 10, x >= 2, y >= 3", "{\"minimum\" -> 23, \"x\" -> 7, \"y\" -> 3, \"limits that hold it back\" -> {x + y >= 10, y >= 3}, \"one more on the right of x + y >= 10\" -> 2, \"one more on the right of y >= 3\" -> 1}"),
            ("minimize x^2 + y^2 subject to x + y = 1", "{\"minimum\" -> 1/2, \"x\" -> 1/2, \"y\" -> 1/2}"),
            ("minimise 3x + 4y with 2x + 5y at least 13, x and y whole numbers and x, y >= 0", "{\"minimum\" -> 12, \"x\" -> 0, \"y\" -> 3}"),
            ("SmallestUnder[x, {x <= 2}]", "refused falls without end"),
        ]),
    Entry::run("LinearOptimization[goal: Any, conditions: Any, letters: Any] -> List", "where a sum of letters is least while all conditions hold; x \u{2208} Integers asks for whole numbers", Exact, linear).cite(DUAL)
        .examples(&[
            ("LinearOptimization[x + 2 y, {x + y >= 3, x <= 2, y >= 0}, {x, y}]", "{x -> 2, y -> 1}"),
            ("LinearOptimization[-5 x - 4 y, {6 x + 4 y <= 24, x + 2 y <= 6, x >= 0, y >= 0}, {Element[x, Integers], Element[y, Integers]}]", "{x -> 4, y -> 0}"),
            ("LinearOptimization[x^2, {x >= 1}, {x}]", "refused sums of the letters"),
        ]),
    Entry::run("ConditionsTogether[conditions: PlanConditions] -> List", "whether conditions can all hold at the same time, with numbers that show it, or the smallest set of them that contradicts itself", Exact, plan::conflicts).cite(DUAL)
        .ask(&["(can|could) {conditions} (all be true|all hold|both be true|both hold|be true together|be true at the same time|hold together|hold at the same time|all be satisfied|go together)", "(which conditions contradict each other|do these conditions contradict each other|are these conditions possible|is there a solution with|contradiction in|conflict in) [:] {conditions}"])
        .examples(&[
            ("can x >= 5, y >= 3 and x + y <= 7 all be true", "{\"possible\" -> \"no\", \"these contradict each other\" -> {x >= 5, y >= 3, x + y <= 7}}"),
            ("are these conditions possible: x >= 1, y >= 2, x + y <= 7", "{\"possible\" -> \"yes\", \"for example x\" -> 5, \"for example y\" -> 2}"),
            ("ConditionsTogether[{x >= 5, x <= 3, y <= 1}]", "{\"possible\" -> \"no\", \"these contradict each other\" -> {x >= 5, x <= 3}}"),
        ]),
    Entry::run("AllowedRegion[conditions: PlanConditions] -> Drawing", "a picture of what conditions on two letters allow", Basis::Machine, shape::region).cite(BOOK)
        .ask(&["(draw|plot|picture of|graph|show|sketch|shade) [the] (feasible region|feasible area|region|allowed region|area) (of|for|with|where|:) {conditions}", "(feasible region|feasible area) (of|for|with|where|:) {conditions}"])
        .examples(&[
            ("feasible region of x + y <= 4, x >= 0, y >= 0", "Drawing[{{\"area\", {{4., 0.}, {0., 4.}, {0., 0.}}, \"tint1\"}, {\"line\", {{4.8, -0.8}, {-0.8, 4.8}}, \"series1\", 1.5, {\"id\" -> \"x + y <= 4\", \"say\" -> Say[\"the edge of {c}\", {\"c\" -> x + y <= 4}]}}, {\"text\", {-0.464, 4.464}, \"x + y <= 4\", \"dim\", 1}, {\"line\", {{0., -0.8}, {0., 5.2}}, \"series1\", 1.5, {\"id\" -> \"x >= 0\", \"say\" -> Say[\"the edge of {c}\", {\"c\" -> x >= 0}]}}, {\"line\", {{5.2, 0.}, {-0.8, 0.}}, \"series1\", 1.5, {\"id\" -> \"y >= 0\", \"say\" -> Say[\"the edge of {c}\", {\"c\" -> y >= 0}]}}, {\"disc\", {0., 4.}, 0.036000000000000004, \"ink\"}, {\"disc\", {4., 0.}, 0.036000000000000004, \"ink\"}, {\"disc\", {0., 0.}, 0.036000000000000004, \"ink\"}}, {\"range\" -> {{-0.8, 5.2}, {-0.8, 5.2}}, \"axes\" -> True, \"stretch\" -> True, \"say\" -> \"What the conditions allow is coloured\"}, {}]"),
            ("AllowedRegion[{x + y >= 4, x + y <= 2}]", "refused Nothing keeps all the conditions"),
        ]),
    Entry::run("PlanPicture[f: Formula, conditions: PlanConditions, largest: Truth = False] -> Drawing", "a picture of what conditions on two letters allow, with the best corner", Basis::Machine, shape::picture).cite(BOOK)
        .ask(&["(draw|plot|picture of|graph) [the] (feasible region|feasible area|region|allowed region) (of|for|with|where|:) {conditions} (for|with the goal) {f}"])
        .examples(&[("PlanPicture[x + y, {x <= 4, x >= 0, y >= 0, y <= 3}, True]", "Drawing[{{\"area\", {{4., 0.}, {4., 3.}, {0., 3.}, {0., 0.}}, \"tint1\"}, {\"line\", {{4., -0.6}, {4., 3.9}}, \"series1\", 1.5, {\"id\" -> \"x <= 4\", \"say\" -> Say[\"the edge of {c}\", {\"c\" -> x <= 4}]}}, {\"text\", {4., 3.63}, \"x <= 4\", \"dim\", -1}, {\"line\", {{0., -0.6}, {0., 3.9}}, \"series1\", 1.5, {\"id\" -> \"x >= 0\", \"say\" -> Say[\"the edge of {c}\", {\"c\" -> x >= 0}]}}, {\"line\", {{5.2, 0.}, {-0.8, 0.}}, \"series1\", 1.5, {\"id\" -> \"y >= 0\", \"say\" -> Say[\"the edge of {c}\", {\"c\" -> y >= 0}]}}, {\"line\", {{5.2, 3.}, {-0.8, 3.}}, \"series1\", 1.5, {\"id\" -> \"y <= 3\", \"say\" -> Say[\"the edge of {c}\", {\"c\" -> y <= 3}]}}, {\"text\", {-0.44, 3.}, \"y <= 3\", \"dim\", 1}, {\"disc\", {4., 0.}, 0.036000000000000004, \"ink\"}, {\"disc\", {4., 3.}, 0.036000000000000004, \"ink\"}, {\"disc\", {0., 0.}, 0.036000000000000004, \"ink\"}, {\"disc\", {0., 3.}, 0.036000000000000004, \"ink\"}, {\"line\", {{5.2, 1.8}, {3.1, 3.9}}, \"series2\", 2.}, {\"disc\", {4., 3.}, 0.07200000000000001, \"series2\"}, {\"text\", {4.12, 3.135}, \"(4, 3): 7\", \"ink\", 1}}, {\"range\" -> {{-0.8, 5.2}, {-0.6000000000000001, 3.9}}, \"axes\" -> True, \"stretch\" -> True, \"say\" -> Say[\"What the conditions allow is coloured. The other line holds all points with the best value, {v}, and touches the area at {x}, {y}\", {\"v\" -> 7, \"x\" -> 4, \"y\" -> 3}]}, {}]"), ("PlanPicture[x + y + z, {x <= 4, z >= 0}]", "refused two letters")]),

    // ---------- what to take, buy, cut ----------
    Entry::run("BestPacking[things: NamedPairs, room: PackRoom] -> List", "which things to take along so that their value is largest and their weight fits; each has a weight and then a value", Exact, pick::pack).cite(COUNTED)
        .ask(&["which (items|things) fit (in|into) {room} [:] {things}", "fit {room} [:] {things}", "(what to pack|what should i pack|what should i take|what to take|what do i take|knapsack|knapsack problem|knapsack with|fill a knapsack|best things to take|best packing) [:] {things} [,] (at most|up to|limit|capacity|max|maximum|maximum weight|weight limit|with at most|room for|with room for|with capacity|and at most|for at most|no more than) {room}", "(what to pack|what should i pack|what should i take|what to take|what do i take|what can i pack) (in|into|for|on|with) [a] [(suitcase|bag|backpack|rucksack|knapsack|car|van|truck|box|flight)] (of|with|for|that holds|that carries|up to|with room for|with a limit of|limit|with) {room} [:] {things}", "(what to pack|what should i pack|what should i take|what to take|what do i take|what can i pack) (in|into|for|with|within|up to) {room} [:] {things}", "(knapsack|knapsack problem|backpack|suitcase|bag) (of|with capacity|capacity|with room for|for|that holds|with a limit of|) {room} [(:|with)] {things}"])
        .examples(&[
            ("what to pack: tent 3 kg worth 10, stove 2 kg worth 6, book 1 kg worth 3, camera 2 kg worth 9, at most 5 kg", "{\"take\" -> \"tent, camera\", \"value\" -> 19, \"weight\" -> Quantity[5, \"kg\"], \"left over\" -> Quantity[0, \"kg\"]}"),
            ("what should i pack into 1 kg: camera 500 g worth 3, boots 700 g worth 4, map 400 g worth 2", "{\"take\" -> \"camera, map\", \"value\" -> 5, \"weight\" -> Quantity[900, \"g\"], \"left over\" -> Quantity[100, \"g\"]}"),
            ("BestPacking[{{\"a\", {Quantity[2, \"kg\"], 1}}}, Quantity[3, \"h\"]]", "refused do not measure the same"),
            ("BestPacking[{{\"A\", {10, 60}}, {\"B\", {20, 100}}, {\"C\", {30, 120}}}, 50]", "{\"take\" -> \"B, C\", \"value\" -> 220, \"weight\" -> 50, \"left over\" -> 0}"),
            ("BestPacking[{{\"A\", {10, 60}}, {\"B\", {20, 100}}}, 5]", "{\"take\" -> \"nothing: it is all too heavy\", \"value\" -> 0, \"weight\" -> 0, \"left over\" -> 5}"),
        ]),
    Entry::run("KnapsackByLists[weights: NumberRow, values: NumberRow, room: PackRoom] -> List", "the same from a list of weights and a list of values", Exact, pick::pack_lists).cite(COUNTED)
        .ask(&["(knapsack|knapsack problem|knapsack with|solve the knapsack problem with|solve the knapsack with) [(with|:)] weights {weights} [,] [and] values {values} [,] [and] (capacity|limit|room|max weight|maximum weight|with capacity) {room}", "(knapsack|knapsack problem|knapsack with|solve the knapsack problem with|solve the knapsack with) [(with|:)] values {values} [,] [and] weights {weights} [,] [and] (capacity|limit|room|max weight|maximum weight|with capacity) {room}"])
        .examples(&[
            ("knapsack with weights 2, 3, 4, 5 and values 3, 4, 5, 6, capacity 5", "{\"take\" -> \"number 1, number 2\", \"value\" -> 7, \"weight\" -> 5, \"left over\" -> 0}"),
            ("KnapsackByLists[{1, 2}, {3}, 5]", "refused Each thing needs both"),
        ]),
    Entry::run("CheapestPacks[number: Integer, packs: PackOffers] -> List", "the cheapest way to buy at least so many pieces in packs of different sizes", Exact, pick::packs).cite(COUNTED)
        .ask(&["(cheapest way to buy|cheapest way to get|cheapest for|how to buy|best way to buy|how do i buy|buy) {number} [(eggs|pieces|bottles|cans|rolls|batteries|tickets|items|bars|screws|sausages|buns|apples|cups|plates|diapers|nappies|bulbs|beers|cookies|muffins|candles)] [(cheapest|most cheaply|cheaply)] [,] [(with|if|when|from|in|out of|where)] [(packs|packs of|they cost|there are|offers|a pack of|packages of|boxes of)] [:] {packs}"])
        .examples(&[
            ("cheapest way to buy 23 eggs: 6 for 2.10, 10 for 3.20", "{\"buy\" -> \"4 \u{d7} pack of 6\", \"cost\" -> 42/5, \"pieces\" -> 24}"),
            ("cheapest way to buy 12 cans with packs of 6 for $5 and 24 for $9", "{\"buy\" -> \"1 \u{d7} pack of 24\", \"cost\" -> Quantity[9, \"$\"], \"pieces\" -> 24}"),
            ("CheapestPacks[0, {{6, 2}}]", "refused from 1"),
        ]),
    Entry::run("CutPlan[pieces: CutPieces, board: Length, SawCut -> SawWidth = 0] -> List", "how to cut pieces out of as few boards as possible", Exact, pick::cuts).cite(COUNTED)
        .ask(&["[(how do i|how can i|how should i|how to)] cut {board} (boards|planks|pipes|bars|lengths) into {pieces}", "(cut|how to cut|how many boards for|how many boards do i need for|how many planks for|how many planks do i need for|cutting plan for|cut list for|boards for|how many boards to cut) {pieces} (from|out of|of|with|from boards of|from planks of|from a board of|out of boards of|from pipes of|from bars of|from lengths of|with boards of|using boards of|if a board is|boards of|if boards are|on boards of) {board} [(boards|planks|long|pipes|bars|lengths|timber|board|each)]",
            "(cut|how to cut|how many boards for|how many boards do i need for|how many planks for|how many planks do i need for|cutting plan for|cut list for|boards for|how many boards to cut) {pieces} (from|out of|of|with|from boards of|from planks of|from a board of|out of boards of|from pipes of|from bars of|from lengths of|with boards of|using boards of|boards of) {board} [(boards|planks|long|pipes|bars|lengths|timber|board|each)] [,] (with|and) a {SawCut} (saw cut|cut|kerf|saw|blade)",
            "how many (boards|planks|bars|pipes) of {board} [do i need] for {pieces}", "how many {board} (boards|planks|bars|pipes) (do i need for|for|do i need to cut|to cut|to get) {pieces}", "how many (boards|planks|bars|pipes) {board} long (do i need for|for|do i need to cut|to cut|to get) {pieces}"])
        .examples(&[
            ("cut 3 pieces of 80 cm and 4 pieces of 50 cm from boards of 2.4 m", "{\"boards\" -> 2, \"board 1\" -> \"80 cm + 80 cm + 80 cm; nothing left\", \"board 2\" -> \"50 cm + 50 cm + 50 cm + 50 cm; 40 cm left\"}"),
            ("cut 3 pieces of 80 cm from boards of 2.4 m with a 3 mm cut", "{\"boards\" -> 2, \"board 1\" -> \"80 cm + 80 cm; 79.4 cm left\", \"board 2\" -> \"80 cm; 159.7 cm left\"}"),
            ("how many boards of 2.4 m do i need for 7 pieces of 80 cm", "{\"boards\" -> 3, \"boards 1 to 2\" -> \"80 cm + 80 cm + 80 cm; nothing left\", \"board 3\" -> \"80 cm; 160 cm left\"}"),
            ("CutPlan[{{1, Quantity[3, \"m\"]}}, Quantity[2, \"m\"]]", "refused longer than the board"),
        ]),
    Entry::run("BinsFor[sizes: NumberRow, box: PackRoom] -> List", "how few boxes of one size hold all things of these sizes", Exact, pick::bins).cite(COUNTED)
        .ask(&["how many (bins|boxes|containers|crates|trucks) (of size|of|with room for|that hold|with capacity|of capacity) {box} (do i need for|are needed for|for|to pack|to hold) [(items of size|items of sizes|things of size|sizes|weights)] [:] {sizes}", "(bins|bin packing) [of] [size] {box} : {sizes}", "(bin packing|pack into bins|bin packing problem) [:] {sizes} (into|with|in) (bins|boxes|bin size|capacity|bins of size|bins of capacity|boxes of) {box}"])
        .examples(&[
            ("how many bins of size 10 do i need for 4, 8, 1, 4, 2, 1", "{\"boxes\" -> 2, \"box 1\" -> \"8, 2\", \"box 2\" -> \"4, 4, 1, 1\"}"),
            ("BinsFor[{6, 6, 6}, 10]", "{\"boxes\" -> 3, \"box 1\" -> \"6\", \"box 2\" -> \"6\", \"box 3\" -> \"6\"}"),
            ("BinsFor[{3, 12}, 10]", "refused larger than a box"),
        ]),
    Entry::run("FairShares[numbers: NumberRow, groups: Integer = 2] -> List", "numbers shared out to groups whose sums are as equal as possible", Exact, pick::share).cite(COUNTED)
        .ask(&["(split|divide|sort) [these] [(weights|numbers|things)] into {groups} (equal|even|fair) (piles|groups|teams|parts) [:] {numbers}", "(split|divide|sort) [these] [(weights|numbers|things)] into two (equal|even|fair) (piles|groups|teams|parts|halves) [:] {numbers}", "(split|divide|share|share out|distribute|partition) {numbers} (into|in|between|among) {groups} (fair|equal|even|balanced) (groups|teams|parts|piles|people|sets|heaps)", "(split|divide|share|share out|distribute|partition) {numbers} (into|in|between|among) {groups} (groups|teams|parts|piles|people|sets|heaps) (as fairly as possible|as evenly as possible|as equally as possible|fairly|evenly|with equal sums|with the same sum|of equal sum|with sums as equal as possible)", "(split|divide|share|share out|partition) {numbers} (fairly|evenly|equally|as fairly as possible|as evenly as possible) [(between|among|into|in)] [(two|two groups|two people|two teams|two halves|half|halves)]", "[(how do i|how can i|how should i)] (split|divide|share|share out) {numbers} (as fairly as possible|as evenly as possible|as equally as possible|fairly|evenly|equally) (between|among|into) {groups} (people|groups|teams|parts|friends|children|kids|piles|halves|boxes)", "(split|divide|share|partition) {numbers} (into two fair groups|into two equal groups|into two groups|into two halves|into two teams|into two fair teams|into two parts|into two piles) [(with equal sums|with the same sum)]"])
        .examples(&[
            ("split 3, 5, 8, 9, 11 into two fair groups", "{\"group 1\" -> \"11 + 5 + 3 = 19\", \"group 2\" -> \"9 + 8 = 17\", \"difference\" -> 2}"),
            ("divide 7, 5, 4, 3, 3, 2 into 3 groups as evenly as possible", "{\"group 1\" -> \"7 + 2 = 9\", \"group 2\" -> \"5 + 3 = 8\", \"group 3\" -> \"4 + 3 = 7\", \"difference\" -> 2}"),
            ("FairShares[{3, 4}, 3]", "refused no more groups than numbers"),
        ]),

    // ---------- who ----------
    Entry::run("AssignJobs[costs: ScoreRows, most: Truth = False] -> List", "one job for each person so that the costs together are least; with True as a second argument the scores together are largest", Exact, pick::assign).cite("H. W. Kuhn, The Hungarian method for the assignment problem, 1955")
        .ask(&["(assign|assignment|assign workers to jobs|assign people to jobs|assign jobs|assignment problem|cheapest assignment|best assignment|who does which job|who should do which job|assign tasks to people|assign tasks|best way to assign people to jobs|best way to assign workers to jobs|cheapest way to assign workers to jobs) [(with costs|with times|by cost|with the costs|costs|times)] [:] {costs}", "[(best way to|cheapest way to|how to)] assign (2|3|4|5|6|7|8) (workers|people|tasks|machines) to (2|3|4|5|6|7|8) (jobs|tasks|people|machines) [with] [the] (cost|costs|times) [:] {costs}"])
        .examples(&[
            ("best way to assign 3 workers to 3 jobs with costs A 9 2 7, B 6 4 3, C 5 8 1", "{\"A\" -> \"job 2, costs 2\", \"B\" -> \"job 1, costs 6\", \"C\" -> \"job 3, costs 1\", \"together, the least possible\" -> 9}"),
            ("who does which job: anna 4 1 3, ben 2 0 5, carl 3 2 2", "{\"anna\" -> \"job 2, costs 1\", \"ben\" -> \"job 1, costs 2\", \"carl\" -> \"job 3, costs 2\", \"together, the least possible\" -> 5}"),
            ("AssignJobs[{{4, 1, 3}, {2, 0, 5}, {3, 2, 2}}, True]", "{\"A\" -> \"job 1, scores 4\", \"B\" -> \"job 3, scores 5\", \"C\" -> \"job 2, scores 2\", \"together, the most possible\" -> 11}"),
            ("AssignJobs[{{4, 1}, {2, 0}, {5, 3}}]", "{\"A\" -> \"job 2, costs 1\", \"B\" -> \"job 1, costs 2\", \"C\" -> \"free\", \"together, the least possible\" -> 3}"),
        ]),
    Entry::run("BestAssignment[scores: ScoreRows] -> List", "one job for each person so that the scores together are largest", Exact, |cx, a| pick::assign(cx, &[a[0].clone(), Expr::bool(true)])).cite(COUNTED)
        .ask(&["(assign|assign tasks|assign jobs|assign people|assign workers) (to maximize|to maximise|with the most|with the largest|for the most) (profit|score|scores|total) [:] {scores}", "(assign|best assignment|assign people|assign players|assign workers|who does what|who does which job|match people to jobs) (with scores|by score|by scores|with ratings|by rating|by preference|by skill|with skills) [:] {scores}"])
        .examples(&[("assign with scores: anna 4 1 3, ben 2 0 5, carl 3 2 2", "{\"anna\" -> \"job 1, scores 4\", \"ben\" -> \"job 3, scores 5\", \"carl\" -> \"job 2, scores 2\", \"together, the most possible\" -> 11}")]),
    Entry::run("WhoWorksWhen[who: WhoCan, each: Integer = 1] -> List", "a rota: who works on which day, so that everybody works only when they can and nobody has more shifts than necessary", Exact, pick::who).cite(COUNTED)
        .ask(&["(who works when|rota|roster|shift plan|shift schedule|make a rota|make a roster|make a shift plan|plan shifts|plan the shifts|work schedule|staff schedule|schedule shifts|duty roster) [(for|with)] [:] {who}", "(who works when|rota|roster|shift plan|shift schedule|make a rota|make a roster|plan shifts|work schedule|staff schedule|schedule shifts) (with|for) {each} (people|persons|workers) (each day|per day|a day|per shift|each shift|a shift) [:] {who}"])
        .examples(&[
            ("who works when: anna mon tue, ben tue wed, carl wed", "{\"monday\" -> \"anna\", \"tuesday\" -> \"ben\", \"wednesday\" -> \"carl\", \"shifts of each\" -> \"anna 1, ben 1, carl 1\"}"),
            ("rota: anna: mon, tue, wed; ben: wed", "{\"monday\" -> \"anna\", \"tuesday\" -> \"anna\", \"wednesday\" -> \"ben\", \"shifts of each\" -> \"anna 2, ben 1\"}"),
            ("rota with 2 people a day: anna mon tue, ben tue, carl mon", "{\"monday\" -> \"anna, carl\", \"tuesday\" -> \"anna, ben\", \"shifts of each\" -> \"anna 2, ben 1, carl 1\"}"),
            ("WhoWorksWhen[{{\"anna\", {\"monday\"}}, {\"ben\", {\"tuesday\"}}}, 2]", "refused There is no such plan"),
        ]),

    // ---------- when ----------
    Entry::run("CommonFreeTime[times: FreeTimes] -> List", "when everybody is free, or else when most of them are", Exact, time::meet).cite("the times were compared by hand")
        .ask(&["(when can everyone meet|when can everybody meet|when can we meet|when can we all meet|when can they meet|when can they all meet|when is everyone free|when is everybody free|when are they all free|when are we all free|common free time|find a meeting time|find a time to meet|meeting time|best time to meet|best meeting time|time that works for everyone|free time in common|overlap of|overlapping hours) [(for|of|with|if)] [:] {times}"])
        .examples(&[
            ("when can everyone meet: anna 9-12, ben 10-15, carl 11-13", "{\"everybody can\" -> \"11:00 to 12:00\", \"longest\" -> \"1:00 h\"}"),
            ("when can we meet: anna 9-12 and 14-17, ben 11 to 3pm", "{\"everybody can\" -> \"11:00 to 12:00, 14:00 to 15:00\", \"longest\" -> \"1:00 h\"}"),
            ("common free time: anna 9-10, ben 9-12, carl 11-13", "{\"everybody can\" -> \"never\", \"9:00 to 10:00\" -> \"all but carl\", \"11:00 to 12:00\" -> \"all but anna\"}"),
        ]),
    Entry::run("MostTalks[times: FreeTimes] -> List", "how many talks one person can hear from beginning to end, and which", Exact, time::talks).cite("J. Kleinberg and E. Tardos, Algorithm Design, 4.1")
        .ask(&["(how many talks can i attend|how many talks can i hear|most talks i can attend|how many films can i see|how many movies can i see|how many meetings can i attend|how many classes can i take|how many events can i attend|how many shows can i see|most films i can see|most events without overlap|interval scheduling) [:] {times}"])
        .examples(&[("how many talks can i attend: 9-11, 10-12, 11-13, 12:30-14", "{\"at most\" -> 2, \"go to\" -> \"9:00 to 11:00, 11:00 to 13:00\"}")]),
    Entry::run("RoomsNeeded[times: FreeTimes] -> List", "how many rooms meetings need so that no two are in the same room at once", Exact, time::rooms).cite("J. Kleinberg and E. Tardos, Algorithm Design, 4.1")
        .ask(&["[how many] (rooms|meeting rooms) (needed|are needed) for [:] [(meetings|classes|talks|games|lessons)] {times}", "(how many rooms do i need for|how many rooms do we need for|how many rooms for|how many meeting rooms for|rooms needed for|how many courts for|how many rooms are needed for|how many rooms do these meetings need) [:] [(meetings|classes|talks|games|lessons)] [(at|from)] [:] {times}"])
        .examples(&[("how many rooms do we need for: 9-11, 10-12, 11-13, 10:30-11:30", "{\"rooms\" -> 3, \"room 1\" -> \"9:00 to 11:00, 11:00 to 13:00\", \"room 2\" -> \"10:00 to 12:00\", \"room 3\" -> \"10:30 to 11:30\"}")]),
    Entry::run("JobOrder[jobs: NamedPairs] -> List", "the order in which to do jobs so that the largest delay is as small as possible; each has its time and then when it is due", Exact, time::order).cite("J. R. Jackson, Scheduling a production line to minimize maximum tardiness, 1955")
        .ask(&["(order these jobs|sort jobs by deadline|in which order|in what order should i do|which order|what should i do first|what to do first|which task first|which job first|order of jobs|order of tasks|can i finish in time|will i finish in time|will i make it|can i make all deadlines|deadlines) [:] {jobs}"])
        .examples(&[
            ("in what order should i do: report 3 h due in 5 h, mail 1 h due in 2 h, call 1 h due in 6 h", "{\"order\" -> \"mail, report, call\", \"all in time\" -> \"yes\", \"mail\" -> \"ready at 1 h, due at 2 h\", \"report\" -> \"ready at 4 h, due at 5 h\", \"call\" -> \"ready at 5 h, due at 6 h\"}"),
            ("in what order should i do: report 3 h due in 1 day, mail 30 min due in 2 h", "{\"order\" -> \"mail, report\", \"all in time\" -> \"yes\", \"mail\" -> \"ready at 1/2 h, due at 2 h\", \"report\" -> \"ready at 7/2 h, due at 24 h\"}"),
            ("JobOrder[{{\"a\", {3, 2}}, {\"b\", {4, 5}}}]", "{\"order\" -> \"a, b\", \"all in time\" -> \"no\", \"a\" -> \"ready at 3, due at 2, 1 late\", \"b\" -> \"ready at 7, due at 5, 2 late\", \"largest delay\" -> 2}"),
        ]),
    Entry::run("CriticalPath[tasks: TaskList] -> List", "how long a project takes, which tasks must not be late, and how long each of the others can wait", Exact, time::project).cite("J. E. Kelley and M. R. Walker, Critical-path planning and scheduling, 1959")
        .ask(&["(critical path|critical path method|cpm|project plan|plan a project|project schedule|how long does the project take|how long will the project take|how long does this project take|project duration|project) (if|with|for|of|in|:|) {tasks}"]).cards(&[("The plan as bars", "ProjectBars[tasks]")])
        .examples(&[
            ("critical path: a 3, b 2 after a, c 4 after a, d 1 after b and c", "{\"takes\" -> 8, \"critical path\" -> \"a \u{2192} c \u{2192} d\", \"a\" -> \"from 0 to 3\", \"b\" -> \"from 3 to 5, can wait 2\", \"c\" -> \"from 3 to 7\", \"d\" -> \"from 7 to 8\"}"),
            ("how long does the project take: dig 2 days, pour 1 day after dig, build 5 days after pour, paint 2 days after build", "{\"takes\" -> Quantity[10, \"days\"], \"critical path\" -> \"dig \u{2192} pour \u{2192} build \u{2192} paint\", \"dig\" -> \"from 0 to 2 days\", \"pour\" -> \"from 2 to 3 days\", \"build\" -> \"from 3 to 8 days\", \"paint\" -> \"from 8 to 10 days\"}"),
            ("critical path of dig 2 days, pour 1 day after dig, dry 1 week after pour", "{\"takes\" -> Quantity[10, \"days\"], \"critical path\" -> \"dig \u{2192} pour \u{2192} dry\", \"dig\" -> \"from 0 to 2 days\", \"pour\" -> \"from 2 to 3 days\", \"dry\" -> \"from 3 to 10 days\"}"),
            ("CriticalPath[{{\"a\", 1, {\"b\"}}, {\"b\", 1, {\"a\"}}}]", "refused wait for each other"),
        ]),
    Entry::run("ProjectBars[tasks: TaskList] -> Drawing", "a project as bars over time, with the critical path in its own colour", Exact, time::bars).cite("H. L. Gantt, Organizing for Work, 1919")
        .ask(&["(gantt chart|gantt|bar chart of the project|gantt diagram) [(of|for|with)] [:] {tasks}"])
        .examples(&[("gantt chart of a 3, b 2 after a, c 4 after a", "Drawing[{{\"line\", {{0., 0.}, {0., 3.}}, \"faint\", 1.}, {\"text\", {0., -0.6}, \"0\", \"dim\", 0}, {\"line\", {{1., 0.}, {1., 3.}}, \"faint\", 1.}, {\"text\", {1., -0.6}, \"1\", \"dim\", 0}, {\"line\", {{2., 0.}, {2., 3.}}, \"faint\", 1.}, {\"text\", {2., -0.6}, \"2\", \"dim\", 0}, {\"line\", {{3., 0.}, {3., 3.}}, \"faint\", 1.}, {\"text\", {3., -0.6}, \"3\", \"dim\", 0}, {\"line\", {{4., 0.}, {4., 3.}}, \"faint\", 1.}, {\"text\", {4., -0.6}, \"4\", \"dim\", 0}, {\"line\", {{5., 0.}, {5., 3.}}, \"faint\", 1.}, {\"text\", {5., -0.6}, \"5\", \"dim\", 0}, {\"line\", {{6., 0.}, {6., 3.}}, \"faint\", 1.}, {\"text\", {6., -0.6}, \"6\", \"dim\", 0}, {\"line\", {{7., 0.}, {7., 3.}}, \"faint\", 1.}, {\"text\", {7., -0.6}, \"7\", \"dim\", 0}, {\"text\", {-0.07, 2.5}, \"a\", \"ink\", -1}, {\"area\", {{0., 2.2}, {3., 2.2}, {3., 2.8}, {0., 2.8}}, \"series2\", {\"id\" -> \"a\", \"say\" -> Say[\"{n}, from {a} to {b}\", {\"n\" -> \"a\", \"a\" -> 0, \"b\" -> 3}]}}, {\"text\", {-0.07, 1.5}, \"b\", \"ink\", -1}, {\"area\", {{3., 1.2}, {5., 1.2}, {5., 1.8}, {3., 1.8}}, \"series1\", {\"id\" -> \"b\", \"say\" -> Say[\"{n}, from {a} to {b}\", {\"n\" -> \"b\", \"a\" -> 3, \"b\" -> 5}]}}, {\"line\", {{5., 1.5}, {7., 1.5}}, \"dim\", 1.}, {\"text\", {-0.07, 0.5}, \"c\", \"ink\", -1}, {\"area\", {{3., 0.2}, {7., 0.2}, {7., 0.8}, {3., 0.8}}, \"series2\", {\"id\" -> \"c\", \"say\" -> Say[\"{n}, from {a} to {b}\", {\"n\" -> \"c\", \"a\" -> 3, \"b\" -> 7}]}}}, {\"range\" -> {{-0.42, 7.28}, {-1., 3.3}}, \"stretch\" -> True, \"say\" -> Say[\"{n} tasks as bars over {end}; those of the critical path have the other colour, and a thin line shows how long a task can wait\", {\"n\" -> 3, \"end\" -> 7}]}, {}]")]),
    Entry::run("TournamentRounds[teams: Integer, twice: Truth = False] -> List", "a schedule in which every team meets every other", Exact, |cx, a| time::rounds(cx, a)).cite("the circle method; every pair was counted in Python")
        .ask(&["(round robin|round robin schedule|round robin plan|round robin draw|round robin fixtures|round robin pairings|round-robin schedule|round-robin plan|pairings|tournament schedule|schedule|match schedule|fixture list|fixtures|league schedule|game plan|tournament plan|make a schedule|make a tournament schedule|tournament|who plays whom) (for|with|of|) {teams} (teams|players|people|clubs)", "how many rounds (for|with|do) {teams} (teams|players|people) [(need|play)] [,] (if everyone plays everyone|if everybody plays everybody|if each plays each other|if every team plays every other|if they all play each other|when everyone plays everyone|round robin)", "schedule for {teams} teams [,] [where] (everyone plays everyone|everybody plays everybody|each plays each|all play all)", "{teams} (team|player) (round robin|tournament schedule|league schedule|tournament plan|round robin schedule)"])
        .examples(&[
            ("round robin schedule for 4 teams", "{\"round 1\" -> \"1 \u{2013} 4, 2 \u{2013} 3\", \"round 2\" -> \"3 \u{2013} 1, 4 \u{2013} 2\", \"round 3\" -> \"1 \u{2013} 2, 3 \u{2013} 4\"}"),
            ("tournament schedule for 3 players", "{\"round 1\" -> \"2 \u{2013} 3; 1 rests\", \"round 2\" -> \"3 \u{2013} 1; 2 rests\", \"round 3\" -> \"1 \u{2013} 2; 3 rests\"}"),
            ("TournamentRounds[1]", "refused from 2 to 40"),
        ]),
    Entry::run("TeamRounds[teams: TeamNames, twice: Truth = False] -> List", "the same for teams with names", Exact, |cx, a| time::rounds(cx, a)).cite("the circle method; every pair was counted in Python")
        .ask(&["make a (tournament|match|league) schedule for {teams}", "(round robin|round robin schedule|round robin for|tournament schedule|match schedule|fixture list|fixtures|league schedule|tournament plan|tournament|who plays whom) (for|with|of|) [:] {teams}"])
        .examples(&[("tournament schedule for lions, tigers and bears", "{\"round 1\" -> \"tigers \u{2013} bears; lions rests\", \"round 2\" -> \"bears \u{2013} lions; tigers rests\", \"round 3\" -> \"lions \u{2013} tigers; bears rests\"}")]),

    // ---------- mixing, making, comparing ----------
    Entry::run("CheapestMix[parts: NamedPairs, share: WantedPercent] -> List", "the cheapest mix with a share that is asked for; each part has its share in percent and then its price", Exact, pick::mix).cite(DUAL)
        .ask(&["(cheapest mix|cheapest blend|cheapest feed|cheapest mixture|cheapest feed mix) [(of|from|with)] [:] {parts} [,] (with|for|to get|to reach|that has|for a mix with|with a share of|to have) {share} [(protein|fat|cocoa|alcohol|sugar|copper|gold|silver|nitrogen|fibre)] [(together|in the mix)]", "(cheapest mix|cheapest blend|cheapest feed|cheapest mixture|cheapest feed mix) with {share} [(protein|fat|cocoa|alcohol|sugar|copper|gold|silver|nitrogen|fibre)] (from|of|out of|:) [:] {parts}"])
        .examples(&[
            ("cheapest mix with 20 % protein from corn 10% at 2, soy 40% at 5, peas 25% at 4", "{\"corn\" -> \"about 66.67 %\", \"soy\" -> \"about 33.33 %\", \"peas\" -> \"0 %\", \"cost for one\" -> 3, \"share in the mix\" -> \"20 %\"}"),
            ("CheapestMix[{{\"a\", {10, 2}}, {\"b\", {40, 5}}}, 50]", "refused No mix reaches"),
        ]),
    Entry::run("BestProducts[products: ScoreRows, supplies: NumberRow, whole: Truth = True] -> List", "how many of each thing to make for the largest profit; each has its profit and then what it takes of each supply", Exact, pick::products).cite(BOOK)
        .ask(&["(how many of each should i make|how many of each to make|what should i produce|what should i make|best production plan|production plan|product mix|best product mix|what to produce|most profit from|how many should i make) [:] {products} [,] (with|have|i have|we have|and i have|available|there are|given|supplies|with supplies of|limits|and we have) {supplies}"])
        .examples(&[
            ("what should i make: chairs profit 20 takes 2 h 3 kg; tables profit 50 takes 5 h 4 kg; i have 40, 36", "{\"maximum\" -> 400, \"chairs\" -> 0, \"tables\" -> 8}"),
            ("BestProducts[{{\"doors\", {3, 1, 0, 3}}, {\"windows\", {5, 0, 2, 2}}}, {4, 12, 18}]", "{\"maximum\" -> 36, \"doors\" -> 2, \"windows\" -> 6}"),
            ("BestProducts[{{\"a\", {3, 1}}, {\"b\", {5, 2}}}, {4, 12}]", "refused They take 1 supplies"),
        ]),
    Entry::run("CompareOptions[options: ScoreRows] -> List", "options in order of the mean of their scores", Exact, pick::score).cite("the means were worked out in Python")
        .ask(&["(decision matrix|decision table|weighted decision|which is better|which option is best|which one is best|compare options|help me decide|help me choose|weighted scores|score options) [:] {options}"])
        .examples(&[
            ("decision matrix: red 7 8 5, blue 9 4 6", "{\"first\" -> \"red\", \"red\" -> 20/3, \"blue\" -> 19/3}"),
        ]),
    Entry::run("CompareWeighted[options: ScoreRows, weights: NumberRow] -> List", "options in order of the mean of their scores with weights", Exact, pick::score).cite("the means were worked out in Python")
        .ask(&["(decision matrix|decision table|weighted decision|which is better|which option is best|which one is best|compare options|help me decide|help me choose|weighted scores|score options) [:] {options} [,] (with weights|weights|weighted|with the weights) {weights}"])
        .examples(&[("decision matrix: red 7 8 5, blue 9 4 6 with weights 3, 1, 2", "{\"first\" -> \"blue\", \"blue\" -> 43/6, \"red\" -> 13/2}")]),

    // ---------- shapes, prices, amounts ----------
    Entry::run("LargestFence[length: Size, pens: Integer = 1, wall: Truth = False] -> List", "the largest rectangle that a fence can go around, also with several pens side by side", Exact, shape::fence).cite(ALGEBRA)
        .ask(&["(largest area|biggest area|maximum area|max area|greatest area|largest rectangle|biggest rectangle|largest rectangular area|largest field|largest garden|largest rectangular garden|largest rectangular field|maximum rectangular area|largest pen|largest enclosure|most area) [i can] [(enclose|enclosed|fence|fence in|make|that can be enclosed|you can enclose|can be enclosed)] (with|by|from|using|with a perimeter of|with perimeter|of perimeter|for|given) {length} [(of|perimeter)] [(fence|fencing|rope|wire|string|perimeter)]", "[a] farmer has {length} of (fence|fencing) [,] [what is] [the] (largest area|biggest area|maximum area|largest rectangle|biggest rectangle|largest field|largest pen) [he can (fence|enclose|make)]", "{length} of (fence|fencing|rope|wire) [,] [(what is|what|find)] [is] [the] (largest area|biggest area|largest rectangle|biggest rectangle|largest garden|biggest garden|largest field|biggest field|largest pen|biggest pen|largest area i can enclose|biggest garden i can make)", "(what dimensions give the largest area|which sides give the largest area|dimensions of the largest rectangle|sides of the largest rectangle) (for|with) [a] [(perimeter|perimeter of)] {length} [of] [(fence|fencing|perimeter)]", "(fence|fencing) of {length} (largest area|maximum area|biggest area|largest rectangle)",
            "(largest area|biggest area|maximum area|max area|largest rectangle|largest rectangular area) with {length} of (fence|fencing) (for|divided into|and|split into|with) {pens} (pens|equal pens|enclosures|parts|equal parts|sections)"])
        .examples(&[
            ("largest area with 100 m of fence", "{\"largest area\" -> Quantity[625, \"m^2\"], \"length\" -> Quantity[25, \"m\"], \"width\" -> Quantity[25, \"m\"]}"),
            ("biggest rectangle with perimeter 40", "{\"largest area\" -> 100, \"length\" -> 10, \"width\" -> 10}"),
            ("LargestFence[Quantity[120, \"m\"], 2]", "{\"largest area\" -> Quantity[600, \"m^2\"], \"length\" -> Quantity[30, \"m\"], \"width\" -> Quantity[20, \"m\"], \"each pen\" -> Quantity[300, \"m^2\"]}"),
        ]),
    Entry::run("LargestAtWall[length: Size] -> List", "the largest rectangle that a fence on three sides can close off along a wall or a river", Exact, |cx, a| shape::fence(cx, &[a[0].clone(), 1.into(), Expr::bool(true)])).cite(ALGEBRA)
        .ask(&["(largest area|biggest area|largest rectangle|biggest rectangle|largest garden|largest pen) (against a wall|along a wall|along a river|by a river|next to a wall|on a river) (with|from|using) {length} [of] [(fence|fencing)]", "[a] farmer has {length} [of] (fence|fencing) and a (river|wall|barn) on one side [,] [what is] [the] (max area|largest area|biggest area|maximum area)", "(largest area|biggest area|maximum area|max area|largest rectangle|biggest rectangle|largest rectangular area|largest field|largest garden|largest pen|most area) [i can] [(enclose|fence|fence in|enclosed)] (with|by|from|using) {length} [of] [(fence|fencing)] [,] (along a river|by a river|next to a river|along a wall|against a wall|next to a wall|along a house|against a house|against a barn|on three sides|with three sides|if one side is a river|if one side is a wall|with one side a river|with one side a wall|beside a river)"])
        .examples(&[("largest area with 200 m of fence along a river", "{\"largest area\" -> Quantity[5000, \"m^2\"], \"along the wall\" -> Quantity[100, \"m\"], \"away from the wall\" -> Quantity[50, \"m\"]}")]),
    Entry::run("LargestProduct[sum: Size, numbers: Integer = 2] -> List", "the largest product of numbers whose sum is known", Exact, shape::product).cite(ALGEBRA)
        .ask(&["(largest product|biggest product|maximum product|greatest product|max product) (of|for|from) (two|two positive|two whole|positive|) numbers (that add up to|with sum|with a sum of|whose sum is|which add to|adding up to|that sum to|that add to) {sum}", "two [positive] numbers (add up to|have sum|with sum|sum to|with a sum of|have a sum of|whose sum is) {sum} [,] [and] (maximise their product|maximize their product|maximise the product|maximize the product|make their product as large as possible|how large can their product be)", "two [positive] numbers (add up to|have sum|with sum|sum to|with a sum of|have a sum of|whose sum is) {sum} [,] [(and|find|what is|with)] [the] (largest product|biggest product|maximum product|greatest product|max product|largest possible product)", "(largest product|biggest product|maximum product) of {numbers} numbers (that add up to|with sum|with a sum of|whose sum is) {sum}"])
        .examples(&[
            ("two numbers with sum 20 and largest product", "{\"largest product\" -> 100, \"each number\" -> 10}"),
            ("LargestProduct[7]", "{\"largest product\" -> 49/4, \"each number\" -> 7/2, \"with whole numbers\" -> 12, \"these are\" -> \"4, 3\"}"),
            ("largest product of 3 numbers with sum 10", "{\"largest product\" -> 1000/27, \"each number\" -> 10/3, \"with whole numbers\" -> 36, \"these are\" -> \"4, 3, 3\"}"),
        ]),
    Entry::run("SmallestSum[product: Number] -> List", "the smallest sum of two numbers above 0 whose product is known", Exact, shape::least_sum).cite(ALGEBRA)
        .ask(&["(smallest sum|least sum|minimum sum|lowest sum|smallest possible sum) of two [positive] numbers (with product|whose product is|with a product of|that multiply to) {product}", "two [positive] numbers (with product|have product|with a product of|whose product is|multiply to) {product} [,] [and] (minimise their sum|minimize their sum|minimise the sum|minimize the sum|how small can their sum be)", "two [positive] numbers (with product|have product|with a product of|whose product is|multiply to) {product} [,] [(and|find|what is|with)] [the] (smallest sum|least sum|minimum sum|smallest possible sum)"])
        .examples(&[("two positive numbers with product 36 and smallest sum", "{\"smallest sum\" -> 12, \"each number\" -> 6}"), ("SmallestSum[2]", "{\"smallest sum\" -> 2 Sqrt[2], \"each number\" -> Sqrt[2]}")]),
    Entry::run("BestCan[volume: Volume, open: Truth = False] -> List", "the can that holds a volume with the least metal", Exact, shape::can).cite(ALGEBRA)
        .ask(&["(dimensions of|size of|radius and height of) [a] (can|tin|cylinder|closed cylinder) (with|of|that holds|for|holding|with a volume of|with volume) {volume} (and minimum surface|and minimum surface area|with minimum surface|with the smallest surface|with the least surface|and the smallest surface|with the least material)", "(minimize|minimise) the (surface|surface area|material) of [a] (can|tin|cylinder) (with|of|that holds) {volume}", "(best can|optimal can|cheapest can) (for|of|with|that holds) {volume}", "(best shape of|best size of|best size for|least material for|least metal for|smallest surface of|smallest surface area of|minimum surface area of|minimum surface of|cheapest|optimal dimensions of|best dimensions of|best dimensions for) [a] (can|tin|cylinder|tin can|closed cylinder) (with|of|that holds|for|holding|with a volume of|with volume) {volume} [(with the least material|with least surface|with minimum surface area)]"])
        .examples(&[("BestCan[Quantity[1000, \"cm^3\"], True]", "{\"radius\" -> Quantity[1707/250, \"cm\"], \"height\" -> Quantity[1707/250, \"cm\"], \"surface\" -> Quantity[2197/5, \"cm^2\"]}"),
            ("best size for a can that holds 330 ml", "{\"radius\" -> Quantity[749/200, \"cm\"], \"height\" -> Quantity[749/100, \"cm\"], \"surface\" -> Quantity[1322/5, \"cm^2\"]}")]),
    Entry::run("BestTray[sheet: SheetSides] -> List", "the largest open box from a sheet with squares cut from its corners", Exact, shape::tray).cite(ALGEBRA)
        .ask(&["(largest box|biggest box|largest open box|maximum volume box|largest tray|box with the largest volume|largest volume box|open box|maximum volume of a box|largest volume of a box|biggest open box) (from|out of|made from|with|of|cut from) [a] {sheet} [(sheet|cardboard|sheet of paper|paper|piece of cardboard|sheet of cardboard|card)] [(by cutting squares from the corners|by cutting corners|by cutting out the corners)]", "(largest box|biggest box|largest open box|maximum volume box|largest tray|box with the largest volume|biggest open box) (from|out of|made from|with|cut from) a sheet of {sheet}"])
        .examples(&[
            ("largest box from a 16 by 30 cm sheet", "{\"cut\" -> Quantity[10/3, \"cm\"], \"volume\" -> Quantity[19600/27, \"cm^3\"], \"bottom\" -> \"9.333333 cm by 23.333333 cm\"}"),
            ("BestTray[{12, 12}]", "{\"cut\" -> 2, \"volume\" -> 128, \"bottom\" -> \"8 by 8\"}"),
        ]),
    Entry::run("BestPrice[demand: Formula, cost: SalePrice = 0] -> List", "the price that brings the most when a formula says how many are sold at it", Exact, shape::price).cite(ALGEBRA)
        .ask(&["(best price|optimal price|which price|what price|which price gives the most profit|what price gives the most profit|which price brings the most profit|price for the most profit|price with the most profit|profit maximising price|revenue maximising price|price for the most revenue) [(if|when|for|with|:)] [the] (demand is|demand|i sell|sales are|number sold is|quantity is) {demand} [(at price p|at a price p|at a price of p)]", "(best price|optimal price|which price|what price|which price gives the most profit|what price gives the most profit|which price brings the most profit|price for the most profit|price with the most profit|profit maximising price) [(if|when|for|with|:)] [the] (demand is|demand|i sell|sales are|number sold is|quantity is) {demand} [,] (and|with|) [a] (cost|costs|cost of|unit cost|each costs|unit cost of|they cost) {cost} [each]"])
        .examples(&[
            ("best price if demand is 100 - 2p", "{\"best price\" -> 25, \"sold\" -> 50, \"revenue\" -> 1250}"),
            ("best price if demand is 100 - 2p and cost 10", "{\"best price\" -> 30, \"sold\" -> 40, \"profit\" -> 800}"),
            ("BestPrice[100 + p]", "refused has to fall"),
        ]),
    Entry::run("BestPriceBySteps[sold: Number, price: SalePrice, fewer: Number, step: SalePrice = 1, cost: SalePrice = 0] -> List", "the best price when so many are sold now and each step up loses some buyers", Exact, shape::price_steps).cite(ALGEBRA)
        .ask(&["[i] (sell|sold) {sold} (at|for) {price} [(each|a piece)] [,] [and] (lose|sell) {fewer} [(fewer|less|customers|buyers|sales)] (for every|for each|per|with every|with each) {step} (more|increase|higher|rise|dollar more|euro more|dollar|euro|extra) [(,|:)] [(what is|what|which)] [is] [the] (best price|optimal price|price brings the most|price is best)", "(best price|optimal price|which price|what price) [(if|when|:)] [i] (sell|sold) {sold} (at|for) {price} [(each|a piece)] [,] [and] (lose|sell) {fewer} [(fewer|less|customers|buyers|sales)] (for every|for each|per|with every|with each) {step} (more|increase|higher|rise|dollar more|euro more|dollar|euro|extra)"])
        .examples(&[
            ("best price if i sell 200 at 10 and lose 10 for every 1 more", "{\"best price\" -> 15, \"sold\" -> 150, \"revenue\" -> 2250}"),
        ]),
    Entry::run("BestOrderSize[yearly: Number, order: Number, keeping: Number] -> List", "how many to order at once so that ordering and keeping cost least together", Exact, shape::lot).cite("F. W. Harris, How many parts to make at once, 1913")
        .ask(&["(economic order quantity|eoq|best order size|optimal order quantity|how many to order at once|how much to order|best lot size|optimal order size) [(for|with|if|:)] [(a|yearly|annual)] (demand|need|use|demand of) {yearly} [(a year|per year)] [,] [and] (order cost|ordering cost|cost per order|an order costs|setup cost|order cost of|order costs) {order} [,] [and] (holding cost|storage cost|carrying cost|keeping cost|holding cost of|storage|keeping one costs|holding costs) {keeping} [(a year|per year|per unit|each)]"])
        .examples(&[("economic order quantity with demand 1000, order cost 50 and holding cost 4", "{\"order each time\" -> 158, \"orders in a year\" -> 63/10, \"cost in a year\" -> 31623/50}")]),

    // ---------- understood, and not there yet ----------
    Entry::planned("QuadraticOptimization[goal: Any, conditions: Any, letters: Any] -> List", "the least value of a sum with squares and products of many letters under linear conditions"),
    Entry::planned("ConicOptimization[goal: Any, conditions: Any, letters: Any] -> List", "the least value of a linear goal over a cone"),
    Entry::planned("SemidefiniteOptimization[goal: Any, conditions: Any, letters: Any] -> List", "the least value of a linear goal over matrices without negative eigenvalues"),
    Entry::planned("SchoolTimetable[classes: Any = {}, teachers: Any = {}, rooms: Any = {}] -> List", "a timetable for classes, teachers and rooms").ask(&["(school timetable|make a school timetable|timetable for a school|class timetable)"]),
]);
