//! Rules at work, step by step: the Game of Life, rows of cells, Langton's ant, Turing machines, L-systems, sorting and
//! searching, the sieve, random walks, state machines.
//!
//! Typical questions: game of life glider | rule 30 | show quicksort on 5 2 8 1 | smallest machine for (ab)* | can d be reached
//! from a in a -> b, b -> c, d -> a | busy beaver 4 | random walk with 200 steps
//! Truth: published figures of Wikipedia for patterns and machines; naive second programs in the tests, over all small cases
//! Traps: `sort 5, 2, 9` alone is the area lists; fractal curves by name are the area curves, their words and rules are here;
//! what a rule did for some steps says nothing about for ever, except where the same state came again
//! Later: cells that are drawn by hand, machines with several tapes, stack machines, sorting networks
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::{Exact, Sourced}, Entry};
mod ant;
mod grow;
mod life;
mod rows;
mod sand;
mod sorting;
mod states;
#[cfg(test)]
mod tests;
mod tool;
mod turing;
mod walk;

const LIFE: &str = "Wikipedia, Conway's Game of Life, read on 27 December 2026: rules and what is known of the patterns";
const WOLFRAM: &str = "Wikipedia, Elementary cellular automaton, read on 27 December 2026: how the rules are numbered";
const ANT: &str = "Wikipedia, Langton's ant, read on 27 December 2026";
const BEAVER: &str = "Wikipedia, Busy beaver, read on 27 December 2026: tables of the machines and their records";
const GROW: &str = "Wikipedia, L-system, read on 27 December 2026: rules of the examples";
const HALTING: &str = "Wikipedia, Halting problem, read on 28 December 2026";
const REGULAR: &str = "Wikipedia, Regular language and Pumping lemma for regular languages, read on 28 December 2026: four languages that are not regular";
const TRIED: &str = "every order of up to six things is sorted in the tests of this area";
const MACHINES: &str = "patterns are compared with a second program on all short words in the tests of this area";
const WALKS: &str = "all walks of up to ten steps are written out in the tests of this area";

pub const AREA: Area = Area::new("automata", "Rules at work, step by step", &[
    Entry::kind("LifePattern", "a pattern of living cells: its name, rows such as .O./..O/OOO, the run-length form, or a table of 0 and 1", life::is).read(life::read).names(life::names).only("/|!|in a row|row of|line of|in a line").samples(&[("glider", "\"glider\""), (".O./..O/OOO", "\".O./..O/OOO\""), ("bo$2bo$3o!", "\"bo$2bo$3o!\""), ("10 cells in a row", "\"OOOOOOOOOO\"")]),
    Entry::kind("LifeRule", "with how many neighbours a cell is born and lives on: B3/S23", life::is_law).read(life::read_law).samples(&[("B3/S23", "\"B3/S23\""), ("highlife", "\"B36/S23\"")]),
    Entry::kind("AntTurns", "how the ant turns on each colour: RL, or more letters for more colours", ant::is_turns).read(ant::read_turns).samples(&[("RL", "\"RL\""), ("RLR", "\"RLR\"")]),
    Entry::kind("TuringProgram", "a Turing machine: its name, 1RB1LB_1LA1RH, or rules such as A 0 -> 1 R B; B 0 -> 1 L A", turing::is).read(turing::read).names(turing::names).only("->|_|---").samples(&[("busy beaver 3", "\"busy beaver 3\""), ("1RB1LB_1LA1RH", "\"1RB1LB_1LA1RH\"")]),
    Entry::kind("TuringTape", "what stands on the tape at the beginning, or Automatic", |e| e.is_sym("Automatic") || e.as_str().is_some() || e.as_int().is_some()).read(|t| Some(t.trim().trim_matches('"')).filter(|t| !t.contains(' ') && t.len() < 1000).map(quod_expr::Expr::str)).samples(&[("1011", "\"1011\""), ("11+1", "\"11+1\"")]),
    Entry::kind("GrowingWord", "an L-system: its name, or start; rules; angle as in F; F -> F+F-F-F+F; 90", grow::is).read(grow::read).names(grow::names).only(";").samples(&[("fractal plant", "\"fractal plant\""), ("F; F -> F+F-F-F+F; 90", "\"F; F -> F+F-F-F+F; 90\"")]),
    Entry::kind("SortItems", "2 to 40 numbers, or as many words", sorting::is_things).read(sorting::read_things).samples(&[("5 2 9 1", "{5, 2, 9, 1}"), ("5, 2, 9 and 1", "{5, 2, 9, 1}"), ("pear, fig, apple", "{\"pear\", \"fig\", \"apple\"}")]),
    Entry::kind("SortMethod", "bubble sort, insertion sort, selection sort, quicksort, merge sort or heap sort", sorting::is_method).read(sorting::read_method).names(sorting::names).samples(&[("quicksort", "\"quicksort\""), ("bubble sort", "\"bubble sort\"")]),
    Entry::kind("SortingQuestion", "a sorting method and what it is to sort: bubble sort 5, 2, 9, 1", |e| e.head_name() == Some("SortBySteps")).read(sorting::question).only("bubble|insertion|selection|quicksort|quick sort|merge|heap")
        .samples(&[("bubble sort 5, 2, 9, 1", "SortBySteps[{5, 2, 9, 1}, \"bubble sort\"]"), ("show quicksort on 5 2 8 1", "SortBySteps[{5, 2, 8, 1}, \"quicksort\"]")]),
    Entry::kind("SearchMethod", "binary search or linear search", sorting::is_search).read(sorting::read_search).samples(&[("binary search", "\"binary search\""), ("linear search", "\"linear search\"")]),
    Entry::kind("SearchedThing", "a number or a word", |e| e.as_rat().is_some() || e.as_str().is_some_and(|t| !t.is_empty())).read(|t| { let t = t.trim(); quod_num::Rat::parse(t).map(quod_expr::Expr::rat).or_else(|| (!t.is_empty() && t.chars().all(char::is_alphabetic)).then(|| quod_expr::Expr::str(t))) }).samples(&[("7", "7"), ("fig", "\"fig\"")]),
    Entry::kind("StateArrows", "which state follows which: a -> b, b -> c, with signs a -x-> b", states::is).read(states::read).said(states::said).only("->|→").samples(&[("a -> b, b -> c", "{\"a\" -> \"b\", \"b\" -> \"c\"}"), ("off -push-> on, on -push-> off", "{{\"off\", \"push\", \"on\"}, {\"on\", \"push\", \"off\"}}")]),
    Entry::kind("MachineState", "the name of a state", |e| e.as_int().is_some() || e.as_str().is_some_and(|t| !t.is_empty())).read(|t| Some(t.trim().trim_start_matches("state ").trim_start_matches("the state ")).filter(|t| !t.is_empty() && t.split(' ').count() < 3 && t.chars().all(|c| c.is_alphanumeric() || " _'".contains(c))).map(quod_expr::Expr::str)).samples(&[("c", "\"c\""), ("state 3", "\"3\"")]),
    Entry::kind("SignPattern", "a pattern for words (a regular expression): (ab)*, a+b?, (0|1)*1", states::is_pattern).read(states::read_pattern).samples(&[("(ab)*", "\"(ab)*\""), ("a|b", "\"a|b\"")]),
    Entry::kind("SignWord", "a word made of the signs of a pattern; quotes are for the empty one", |e| e.as_str().is_some() || e.as_int().is_some()).read(|t| Some(t.trim().trim_matches('"')).filter(|t| !t.contains(' ')).map(quod_expr::Expr::str)).samples(&[("abab", "\"abab\""), ("\"\"", "\"\"")]),

    // ---------- the Game of Life ----------
    Entry::run("GameOfLife[pattern: LifePattern = \"gosper glider gun\", rule: LifeRule = \"B3/S23\"] -> Any", "Conway's Game of Life as a film: a pattern of cells that live, die and are born by one simple rule", Exact, life::play).cite(LIFE)
        .cards(&[("What becomes of it", "LifeFacts[pattern, rule]")])
        .ask(&["[(show me|show|play|simulate|run|start)] [(the|a)] (conway's|conways|) game of life [(simulation|simulator|animation)]", "[(show me|show|play|simulate|run)] [(the|a)] (conway's|conways|) game of life [(with|for)] [(the|a)] {pattern}", "[(show|play|simulate|run)] [(the|a)] {pattern} (in|in the|in conway's|in conways) game of life", "[(show|play|simulate|run)] game of life [with] {pattern} [and] (rule|with rule|under rule) {rule}", "[(show|play|simulate|run)] {pattern} game of life"])
        .examples(&[("game of life glider", "Manipulate[LifeAt[\"glider\", t, \"B3/S23\", {-1, -1, 30, 30}], {{t, 0, \"generation\"}, 0, 100, 1}]"), ("conway's game of life", "GameOfLife[]"), ("GameOfLife[{{0, 0}, {0, 0}}]", "refused needs a pattern of living cells")]),
    Entry::means("GliderGun[] -> Any", "a pattern that sends out a new glider every 30 generations", "GameOfLife[\"gosper glider gun\"]").cite(LIFE).ask(&["[(show|play|simulate|run)] [(the|a)] (gosper glider gun|gosper's glider gun|glider gun|gosper gun)"]).examples(&[("gosper glider gun", "GameOfLife[\"gosper glider gun\"]")]),
    Entry::run("LifeAt[pattern: LifePattern, generation: Integer, rule: LifeRule = \"B3/S23\", part: Any = Automatic] -> Drawing", "one generation of a pattern as a picture; part is {left, top, width, height}", Exact, life::at).cite(LIFE)
        .ask(&["[(show|draw)] [(the|a)] {pattern} [in] [the] [game of life] after {generation} generations"])
        .examples(&[("Head[LifeAt[\"glider\", 4]]", "Drawing"), ("LifeAt[\"block\", 0][[1, 15]]", "{\"area\", {{2.06, 3.06}, {2.94, 3.06}, {2.94, 3.94}, {2.06, 3.94}}, \"ink\"}"), ("LifeAt[\"diehard\", 130][[2, -1, 2, 2]]", "{\"t\" -> 130, \"n\" -> 0}"), ("LifeAt[\"glider\", 20000]", "refused from 0 to 10000")]),
    Entry::run("LifePopulation[pattern: LifePattern, generation: Integer = 0, rule: LifeRule = \"B3/S23\"] -> Integer", "how many cells live after so many generations", Exact, life::population).cite(LIFE)
        .ask(&["how many [(living|live)] cells (does|has) [(the|a)] {pattern} [have] after {generation} generations", "[(the|a)] {pattern} [game of life] after {generation} generations population", "how many [(living|live)] cells (does|has) [(the|a)] {pattern} [have]", "how many cells (are alive|live|are living) after {generation} generations (of|from|with) [(the|a)] {pattern}", "(population|number of cells|living cells) of [(the|a)] {pattern} after {generation} generations"])
        .examples(&[("how many cells does the r-pentomino have after 1103 generations", "116"), ("population of the pulsar after 30 generations", "48"), ("acorn game of life after 200 generations population", "169"), ("how many live cells does the lightweight spaceship have", "9"), ("LifePopulation[\"diehard\", 130]", "0"), ("how many cells are alive after 100 generations of the r-pentomino", "121")]),
    Entry::run("LifeFacts[pattern: LifePattern, rule: LifeRule = \"B3/S23\"] -> List", "what becomes of a pattern: a still life, an oscillator, a spaceship, or it dies out", Exact, life::facts).cite(LIFE)
        .ask(&["what (happens to|becomes of) [(the|a)] {pattern} [in [the] game of life]", "[what is the] period of [(the|a)] {pattern} [in [the] game of life]", "{pattern} period", "what does [(the|a)] {pattern} do [(in|in the)] [(conway's|conways)] [game of life]", "is [(the|a)] {pattern} (periodic|a still life|an oscillator|a spaceship|a gun) [and with which period]", "game of life with {pattern} what happens"])
        .examples(&[("period of the pulsar", "{\"kind\" -> \"an oscillator\", \"cells\" -> 48, \"period\" -> 3}"), ("what happens to the glider in the game of life", "{\"kind\" -> \"a spaceship\", \"cells\" -> 5, \"period\" -> 4, \"cells to the side in one period\" -> 1, \"cells up or down in one period\" -> 1}"), ("LifeFacts[\"diehard\"]", "{\"kind\" -> \"it dies out\", \"cells\" -> 7, \"gone after generation\" -> 130}"), ("LifeFacts[\"block\"]", "{\"kind\" -> \"a still life\", \"cells\" -> 4, \"period\" -> 1}"), ("gosper glider gun period", "{\"kind\" -> \"a gun: it stays and sends out others\", \"cells\" -> 36, \"period\" -> 30, \"more cells in each period\" -> 5}"), ("what happens to 10 cells in a row", "{\"kind\" -> \"it changes for a while and then repeats itself\", \"cells\" -> 10, \"repeats from generation\" -> 2, \"period\" -> 15}"), ("is the blinker periodic", "{\"kind\" -> \"an oscillator\", \"cells\" -> 3, \"period\" -> 2}")]),
    Entry::run("LifeCanCompute[] -> Truth", "can the Game of Life work out everything that a computer can?", Exact, life::computes).cite("Wikipedia, Conway's Game of Life, read on 28 December 2026")
        .ask(&["is [the] [conway's] game of life (turing complete|turing-complete|a computer|universal)", "can [the] [conway's] game of life (compute|simulate a computer|compute everything|simulate a turing machine)"]).examples(&[("is the game of life turing complete", "True")]),
    Entry::run("EveryLifePatternDies[] -> Truth", "does every pattern of the Game of Life die out?", Exact, life::all_die).cite(LIFE).ask(&["(does|do|will) (every pattern|all patterns|everything) [in] [the] [game of life] (die|dies|die out|dies out) [in the game of life]"]).examples(&[("does every pattern in the game of life die out", "False")]),
    Entry::run("LifePatterns[] -> Tabular", "the patterns that are known by name", Sourced, life::list).cite(LIFE).ask(&["[(list of|list|show)] (game of life patterns|patterns of the game of life|patterns in the game of life)"]).examples(&[("LifePatterns[]", "Tabular[{\"name\" -> {\"glider\", \"blinker\", \"block\", \"beehive\", \"loaf\", \"boat\", \"tub\", \"toad\", \"beacon\", \"pulsar\", \"pentadecathlon\", \"lightweight spaceship\", \"middleweight spaceship\", \"heavyweight spaceship\", \"r pentomino\", \"diehard\", \"acorn\", \"gosper glider gun\"}, \"cells\" -> {5, 3, 4, 6, 7, 5, 4, 6, 8, 48, 12, 9, 11, 13, 5, 7, 7, 36}}]")]),
    Entry::run("RandomCells[side: Integer = 30, run: Integer = 1] -> List", "a square of cells of which every one lives with the same chance, to begin a Game of Life with", Exact, life::soup).cite("each cell by a fair coin: definition")
        .cards(&[("What it grows into", "GameOfLife[#]")]).ask(&["random (game of life|life pattern|start for the game of life)", "[conway's] game of life with a random start"])
        .examples(&[("Length[RandomCells[8]]", "8"), ("RandomCells[8] == RandomCells[8]", "True"), ("RandomCells[2]", "{{0, 1}, {0, 0}}"), ("RandomCells[3]", "{{0, 1, 0}, {0, 0, 0}, {0, 1, 0}}"), ("RandomCells[100]", "refused from 2 to 60")]),

    // ---------- rows of cells ----------
    Entry::run("ElementaryRule[rule: Integer, steps: Integer = 60, run: Any = None] -> Drawing", "one of the 256 elementary cellular automata: every row of cells follows from the one above it", Exact, rows::picture).cite(WOLFRAM)
        .cards(&[("Its eight cases", "ElementaryRuleTable[rule]")])
        .ask(&["[(show|draw|plot|picture of)] [(wolfram|wolfram's|wolframs)] (rule|elementary rule) {rule} [cellular automaton]", "[(show|draw|plot)] [(wolfram|elementary)] (rule|cellular automaton|cellular automaton rule|elementary cellular automaton) {rule} [with] [for] {steps} (steps|rows|generations)", "[(show|draw|plot)] [(wolfram|wolfram's|wolframs)] [elementary] cellular automaton [rule] {rule}"])
        .examples(&[("rule 30", "ElementaryRule[30]"), ("show rule 110 for 100 steps", "ElementaryRule[110, 100]"), ("ElementaryRule[90, 3][[2, -1, 2, 2]]", "{\"n\" -> 90, \"steps\" -> 3, \"dark\" -> 4, \"w\" -> 7}"), ("ElementaryRule[256]", "refused from 0 to 255")]),
    Entry::run("RuleRowCount[rule: Integer, row: Integer] -> Integer", "how many cells are dark in a row of an elementary rule that began with one dark cell", Exact, rows::dark).cite(WOLFRAM)
        .ask(&["how many (black|dark|living) cells (are|are there) in row {row} of rule {rule}", "how many (black|dark|living) cells does rule {rule} have (after|in) [row] {row} [(steps|rows|generations)]", "row {row} of rule {rule}"])
        .examples(&[("how many black cells are in row 50 of rule 90", "8"), ("how many black cells does rule 30 have after 20 steps", "21"), ("RuleRowCount[110, 10]", "6"), ("RuleRowCount[30, 0]", "1"), ("RuleRowCount[1, 1]", "refused Endlessly many")]),
    Entry::run("ElementaryRuleCount[] -> Integer", "how many elementary cellular automata there are", Exact, rows::count).cite(WOLFRAM)
        .ask(&["how many [different] elementary (cellular automata|rules|cellular automaton rules) (are there|exist)", "number of elementary cellular automata"])
        .examples(&[("how many elementary cellular automata are there", "256")]),
    Entry::means("SierpinskiRule[] -> Drawing", "the triangle of Sierpinski out of rows of cells", "ElementaryRule[90]").cite(WOLFRAM).ask(&["rule 90 (sierpinski|sierpinski triangle|triangle)"]).examples(&[("rule 90 sierpinski", "ElementaryRule[90]")]),
    Entry::means("TrafficRule[] -> Drawing", "cars on a road out of rows of cells", "ElementaryRule[184, 60, 1]").cite(WOLFRAM).ask(&["rule 184 (traffic|traffic flow|traffic model|cars)"]).examples(&[("rule 184 traffic", "ElementaryRule[184, 60, 1]")]),
    Entry::means("RandomRowRule[rule: Integer, steps: Integer = 60] -> Drawing", "an elementary rule that begins with a random row", "ElementaryRule[rule, steps, 1]").cite(WOLFRAM)
        .ask(&["[(show|draw|plot)] rule {rule} with a random (start|first row|start row|beginning)"])
        .examples(&[("rule 184 with a random start", "RandomRowRule[184]")]),
    Entry::run("ElementaryRuleTable[rule: Integer] -> Drawing", "the eight cases of an elementary rule: what becomes of the middle one of three cells", Exact, rows::table).cite(WOLFRAM)
        .ask(&["[(show|draw)] (rule table|table|cases|rules) (of|for) (rule|elementary rule|cellular automaton) {rule}"])
        .examples(&[("ElementaryRuleTable[30][[1, 8]]", "{\"text\", {1.5, -1.}, \"0\", \"ink\", 0}"), ("ElementaryRuleTable[30][[2, -1, 2, 2]]", "{\"n\" -> 30, \"b\" -> \"00011110\"}")]),
    Entry::run("CellularAutomaton[rule: Integer, cells: List, steps: Integer] -> List", "the rows of an elementary rule as numbers, with the ends of the row joined", Exact, rows::list).cite(WOLFRAM)
        .examples(&[("CellularAutomaton[30, {0, 0, 0, 1, 0, 0, 0}, 3]", "{{0, 0, 0, 1, 0, 0, 0}, {0, 0, 1, 1, 1, 0, 0}, {0, 1, 1, 0, 0, 1, 0}, {1, 1, 0, 1, 1, 1, 1}}"), ("CellularAutomaton[30, {{1}, 0}, 2]", "{{0, 0, 1, 0, 0}, {0, 1, 1, 1, 0}, {1, 1, 0, 0, 1}}"), ("CellularAutomaton[30, {0, 2}, 1]", "refused each 0 or 1")]),
    Entry::run("RuleColumn[rule: Integer, count: Integer = 20] -> List", "the cells right below the one with which an elementary rule began", Exact, rows::middle).cite(WOLFRAM)
        .ask(&["(middle column|center column|centre column|central column) of rule {rule}"])
        .examples(&[("middle column of rule 30", "{1, 1, 0, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 1, 0, 1, 1, 0, 0, 1}")]).laws(&["RuleColumn[90, 8] === {1, 0, 0, 0, 0, 0, 0, 0}"]),
    Entry::run("LangtonAnt[turns: AntTurns = \"RL\"] -> Any", "Langton's ant as a film: it turns by the colour of its square and changes that colour, and after a long disorder builds a road", Exact, ant::play).cite(ANT)
        .ask(&["[(show me|show|play|simulate|run)] (langton's ant|langtons ant|langton ant)", "[(show|play|simulate|run)] (langton's ant|langtons ant|langton ant) [with] [turns] {turns}"])
        .examples(&[("langton's ant", "Manipulate[LangtonAntAt[t, \"RL\"], {{t, 200, \"steps\"}, 0, 12000, 20}]"), ("langton's ant RLR", "LangtonAnt[\"RLR\"]")]),
    Entry::run("LangtonAntAt[steps: Integer, turns: AntTurns = \"RL\"] -> Drawing", "the squares that Langton's ant has coloured after so many steps", Exact, ant::at).cite(ANT)
        .ask(&["(langton's ant|langtons ant|langton ant) [(after|for|with)] {steps} steps", "(show|draw|simulate|run) (langton's ant|langtons ant|langton ant) (after|for|with) {steps} steps"])
        .examples(&[("langton's ant after 11000 steps", "LangtonAntAt[11000]"), ("LangtonAntAt[1][[2, -1, 2, 2]]", "{\"t\" -> 1, \"n\" -> 1, \"place\" -> \"1 to the right\"}"), ("LangtonAntAt[10^9]", "refused from 0 to 50000")]),
    Entry::run("LangtonAntCount[steps: Integer, turns: AntTurns = \"RL\"] -> Integer", "how many squares are dark after so many steps of Langton's ant", Exact, ant::dark).cite(ANT)
        .ask(&["how many (dark|black) (squares|cells) [are there] after {steps} steps of (langton's ant|langtons ant|langton ant)", "how many (dark|black) (squares|cells) does (langton's ant|langtons ant|langton ant) (leave|make|have) after {steps} steps"])
        .examples(&[("LangtonAntCount[4]", "4"), ("LangtonAntCount[5]", "3"), ("how many black cells after 1000 steps of langtons ant", "118")]),
    Entry::run("AntHighway[] -> Text", "whether the ant always builds its highway in the end", Exact, ant::highway).cite("Wikipedia, Langton's ant, read on 28 December 2026")
        .ask(&["(will|does) langton's ant (ever|always) (build|make|reach|end in) (a|the|its) highway", "[why does] langton's ant [(build|builds)] [(a|the)] highway"]).examples(&[("StringContainsQ[AntHighway[], \"104 steps\"]", "True"), ("will langton's ant ever build a highway", "AntHighway[]")]),
    Entry::run("LangtonAntPlace[steps: Integer, turns: AntTurns = \"RL\"] -> List", "where Langton's ant stands after so many steps", Exact, ant::place).cite(ANT)
        .ask(&["where is (langton's ant|langtons ant|langton ant) after {steps} steps"])
        .examples(&[("where is langton's ant after 100 steps", "{\"to the right\" -> 0, \"up\" -> 2}"), ("LangtonAntPlace[0]", "{\"to the right\" -> 0, \"up\" -> 0}")]),
    Entry::run("Sandpile[grains: Integer = 1000] -> Drawing", "what becomes of so many grains of sand on one square, if every square with four or more gives one to each neighbour", Exact, sand::picture).cite("Wikipedia, Abelian sandpile model, read on 28 December 2026: the rule by which it falls")
        .ask(&["[(show|draw)] [(a|the|abelian)] (sandpile|sand pile|abelian sandpile) [model]", "[(show|draw)] [(a|the|abelian)] (sandpile|sand pile|abelian sandpile) [(with|of|for)] {grains} [grains] [(on one cell|on one square|in the middle)]"])
        .examples(&[("Sandpile[4][[1, 2, 2]]", "{{0.34, 1.34}, {0.66, 1.34}, {0.66, 1.66}, {0.34, 1.66}}"), ("Sandpile[100][[2, -1, 2, 2]]", "{\"n\" -> 100, \"w\" -> 9, \"a\" -> 8, \"b\" -> 16, \"c\" -> 20}"), ("Sandpile[10^6]", "refused from 1 to 20000")]),

    // ---------- Turing machines ----------
    Entry::run("TuringMachine[machine: TuringProgram = \"binary increment\", tape: TuringTape = Automatic] -> Any", "a Turing machine as a film: the tape, the head and the rule that comes next", Exact, turing::play).cite(BEAVER)
        .cards(&[("Where it ends", "TuringResult[machine, tape]"), ("Its rules", "TuringTable[machine]"), ("All steps in one picture", "TuringHistory[machine, tape]")])
        .ask(&["[(show me|show|play|simulate|run)] [(a|the)] turing machine [simulator]", "[(show me|show|play|simulate|run)] [(a|the)] turing machine [(for|with|rules)] {machine}", "[(show me|show|play|simulate|run)] [(a|the)] {machine} turing machine", "[(show|play|simulate|run)] [the] [turing machine] {machine} on [the tape] {tape}"])
        .examples(&[("turing machine for binary increment", "Manipulate[TuringAt[\"binary increment\", \"1011\", t], {{t, 0, \"step\"}, 0, 8, 1}]"), ("show the turing machine busy beaver 3", "TuringMachine[\"busy beaver 3\"]"), ("TuringMachine[\"binary increment\", \"abc\"]", "refused reads the sign a")]),
    Entry::run("TuringAt[machine: TuringProgram, tape: TuringTape, step: Integer] -> Drawing", "tape, head and state of a Turing machine after so many steps", Exact, turing::at).cite(BEAVER)
        .examples(&[("TuringAt[\"busy beaver 2\", \"\", 6][[1, 2]]", "{\"text\", {0.5, 0.24}, \"0\", \"dim\", 0}"), ("TuringAt[\"busy beaver 2\", \"\", 6][[1, 8]]", "{\"text\", {3.5, 0.24}, \"1\", \"ink\", 0}"), ("TuringAt[\"busy beaver 2\", \"\", 6][[2, -1, 2, 2]]", "{\"t\" -> 6, \"s\" -> \"H\", \"rule\" -> \"no rule for 1: it stops here\", \"w\" -> \"1111\"}")]),
    Entry::run("TuringResult[machine: TuringProgram, tape: TuringTape = Automatic] -> List", "a Turing machine run to its end: how many steps it took and what stands on the tape", Exact, turing::result).cite(BEAVER)
        .ask(&["(result|output|end) of [the] turing machine {machine} [on] [the tape] {tape}", "how many steps does [the] [turing machine] {machine} (take|make|need)"])
        .examples(&[("how many steps does busy beaver 4 take", "{\"steps\" -> 107, \"signs that are not empty\" -> 13, \"tape\" -> \"10111111111111\"}"), ("TuringResult[\"binary increment\", \"111\"]", "{\"steps\" -> 8, \"signs that are not empty\" -> 4, \"tape\" -> \"1000\"}"), ("TuringResult[\"A 0 -> 0 R A\"]", "refused had not stopped"), ("TuringResult[\"A 0 -> 1 L B; A 1 -> 1 L B; B 0 -> 1 R A; B 1 -> 1 R A\"]", "refused it never will")]),
    Entry::means("EndlessMachine[] -> Any", "a Turing machine that never stops: it writes one sign after the other", "TuringMachine[\"A 0 -> 1 R A\"]").cite("it has a rule for the only case that comes, so it always goes on")
        .ask(&["[(show|show me|give me)] [a] turing machine that (never halts|never stops|does not halt|does not stop|runs forever|runs for ever)"]).examples(&[("turing machine that never halts", "TuringMachine[\"A 0 -> 1 R A\"]")]),
    Entry::run("AllMachinesStop[] -> Truth", "does every Turing machine stop some day?", Exact, turing::all_stop).cite(HALTING)
        .ask(&["(will|does|do) (every turing machine|all turing machines|a turing machine always|every program|all programs) (stop|halt|terminate|finish)", "is the halting problem (decidable|solvable)", "[what is] [the] halting problem"])
        .examples(&[("will every turing machine stop", "False"), ("is the halting problem decidable", "False")]),
    Entry::run("TuringMachineCount[states: Integer, signs: Integer = 2] -> Integer", "how many tables of rules there are for Turing machines with so many states and signs", Exact, turing::count).cite(BEAVER)
        .ask(&["how many turing machines (with|have) {states} states [are there]", "how many turing machines (with|have) {states} states and {signs} (symbols|signs|colors|colours) [are there]"])
        .examples(&[("how many turing machines with 2 states and 2 symbols are there", "20736"), ("TuringMachineCount[1]", "64"), ("TuringMachineCount[0]", "refused from 1 to 100")]),
    Entry::run("TuringHistory[machine: TuringProgram, tape: TuringTape = Automatic, steps: Integer = 200] -> Drawing", "the tape after every step, one row below the other", Exact, turing::history).cite(BEAVER)
        .examples(&[("TuringHistory[\"busy beaver 2\"][[1, 1, 2]]", "{{0., 0.}, {6., 7.}}"), ("TuringHistory[\"busy beaver 3\"][[2, -1, 2, 2]]", "{\"n\" -> 14}")]),
    Entry::run("TuringTable[machine: TuringProgram] -> Tabular", "the rules of a Turing machine as a table", Exact, turing::table).cite(BEAVER)
        .ask(&["(rules|table|rule table|state table) (of|for) [the] [turing machine] {machine}"])
        .examples(&[("TuringTable[\"busy beaver 1\"]", "Tabular[{\"in state\" -> {\"A\"}, \"reads\" -> {\"0\"}, \"writes\" -> {\"1\"}, \"goes\" -> {\"right\"}, \"next state\" -> {\"H\"}}]")]),
    Entry::run("BusyBeaver[states: Integer] -> List", "how many ones, and how many steps, a Turing machine with so many states can make at most before it stops", Sourced, turing::beaver).cite(BEAVER).read_off()
        .cards(&[("A machine that does it", "TuringMachine[StringJoin[\"busy beaver \", ToString[states]]]")])
        .ask(&["[(what is|value of)] [the] busy beaver [(number|function|record)] [(of|for|with)] {states} [states]", "{states} state busy beaver"])
        .examples(&[("busy beaver 4", "{\"most ones\" -> 13, \"most steps\" -> 107}"), ("5 state busy beaver", "{\"most ones\" -> 4098, \"most steps\" -> 47176870}"), ("BusyBeaver[7]", "refused Nobody knows")]),

    // ---------- L-systems ----------
    Entry::run("LSystem[system: GrowingWord = \"fractal plant\"] -> Any", "an L-system as a film: every letter of a word is replaced at once, again and again, and the word is drawn", Exact, grow::play).cite(GROW)
        .cards(&[("The words", "LSystemWords[system, 3]")])
        .ask(&["[(show me|show|draw|plot)] [(a|an|the)] (l-system|l system|lindenmayer system)", "[(show me|show|draw|plot)] [(a|an|the)] (l-system|l system|lindenmayer system) [(for|of)] [(a|the)] {system}", "[(show me|show|draw|plot)] [(a|the)] {system} [as] [(a|an)] (l-system|l system|lindenmayer system)"])
        .examples(&[("l-system for the dragon curve", "Manipulate[LSystemPicture[\"dragon curve\", n], {{n, 6, \"times replaced\"}, 0, 12, 1}]"), ("LSystem[\"algae\"]", "{\"A\", \"AB\", \"ABA\", \"ABAAB\", \"ABAABABA\", \"ABAABABAABAAB\", \"ABAABABAABAABABAABABA\", \"ABAABABAABAABABAABABAABAABABAABAAB\", \"ABAABABAABAABABAABABAABAABABAABAABABAABABAABAABABAABABA\"}")]),
    Entry::means("FractalPlant[] -> Any", "a plant that grows by an L-system", "LSystem[\"fractal plant\"]").cite(GROW).ask(&["[(show me|show|draw|grow)] [a] fractal (plant|weed)"]).examples(&[("fractal plant", "LSystem[\"fractal plant\"]")]),
    Entry::means("FractalTree[] -> Any", "a tree that branches in two again and again, by an L-system", "LSystem[\"binary tree\"]").cite(GROW).ask(&["[(show me|show|draw|grow)] [a] (fractal tree|fractal binary tree|binary fractal tree)"]).examples(&[("draw a fractal tree", "LSystem[\"binary tree\"]")]),
    Entry::run("LSystemPicture[system: GrowingWord, times: Integer] -> Drawing", "the drawing of an L-system after so many replacements", Exact, grow::picture).cite(GROW)
        .examples(&[("LSystemPicture[\"quadratic koch curve\", 1][[1, 1, 2]]", "{{0., 0.}, {1., 0.}, {1., 1.}, {2., 1.}, {2., 0.}, {3., 0.}}"), ("LSystemPicture[\"koch curve\", 4][[2, -1, 2, 2]]", "{\"n\" -> 4, \"k\" -> 256}"), ("LSystemPicture[\"koch snowflake\", 4][[2, -1, 2, 2]]", "{\"n\" -> 4, \"k\" -> 768}"), ("LSystemPicture[\"quadratic koch curve\", 3][[2, -1, 2, 2]]", "{\"n\" -> 3, \"k\" -> 125}"), ("LSystemPicture[\"quadratic koch curve\", 12]", "refused too many")]),
    Entry::run("LSystemWord[system: GrowingWord, times: Integer] -> Text", "the word of an L-system after so many replacements", Exact, grow::text).cite(GROW)
        .ask(&["{system} (l-system|l system) after {times} (steps|generations|iterations|replacements)"])
        .examples(&[("LSystemWord[\"algae\", 5]", "\"ABAABABAABAAB\""), ("LSystemWord[\"F; F -> F+F-F-F+F; 90\", 1]", "\"F+F-F-F+F\"")]),
    Entry::run("LSystemWords[system: GrowingWord, times: Integer = 5] -> List", "the words of an L-system one after the other", Exact, grow::words).cite(GROW)
        .ask(&["(words|strings) of [the] (l-system|l system) {system}"])
        .examples(&[("LSystemWords[\"binary tree\", 2]", "{\"0\", \"1[0]0\", \"11[1[0]0]1[0]0\"}")]),
    Entry::run("LSystemLength[system: GrowingWord, times: Integer] -> Integer", "how many signs the word of an L-system has, without writing it down", Exact, grow::length).cite(GROW)
        .examples(&[("LSystemLength[\"algae\", 10]", "144"), ("LSystemLength[\"algae\", 100]", "927372692193078999176")]).laws(&["LSystemLength[\"algae\", Min[Abs[times], 200]] == Fibonacci[Min[Abs[times], 200] + 2]"]),

    // ---------- sorting, searching, the sieve ----------
    Entry::run("SortBySteps[list: SortItems, method: SortMethod] -> List", "a list sorted by one of the well-known methods, with every move, and how many comparisons it took", Exact, sorting::sort).cite(TRIED)
        .cards(&[("Step by step", "SortingFilm[list, method]"), ("The other methods", "CompareSorting[list]")])
        .ask(&["sort {list} (with|by|using) [a] {method}", "sorting {list} (with|by|using) [a] {method}"])
        .examples(&[("sort 5 2 9 1 with quicksort", "{1, 2, 5, 9}"), ("bubble sort 5, 2, 9, 1", "{1, 2, 5, 9}"), ("show quicksort on 5 2 8 1", "{1, 2, 5, 8}"), ("merge sort pear, fig, apple", "{\"apple\", \"fig\", \"pear\"}")]),
    Entry::means("SortingExample[method: SortMethod] -> List", "one of the sorting methods at work on six numbers", "SortBySteps[{5, 2, 8, 1, 9, 3}, method]").cite(TRIED)
        .cards(&[("Step by step", "SortingFilm[{5, 2, 8, 1, 9, 3}, method]")])
        .ask(&["{method} (example|step by step|animation|visualization|visualisation|demo|algorithm|explained)", "(how does|show me|show|explain|visualize|visualise|animate) {method} [work]"])
        .examples(&[("how does bubble sort work", "{1, 2, 3, 5, 8, 9}")]),
    Entry::run("SortingFilm[list: SortItems, method: SortMethod] -> Any", "every comparison and every move of a sorting method as a film", Exact, sorting::play).cite(TRIED)
        .examples(&[("SortingFilm[{3, 1, 2}, \"bubble sort\"]", "Manipulate[SortingAt[{3, 1, 2}, \"bubble sort\", k], {{k, 0, \"step\"}, 0, 6, 1}]")]),
    Entry::run("SortingAt[list: SortItems, method: SortMethod, step: Integer] -> Drawing", "the bars of a sorting method after so many steps", Exact, sorting::at).cite(TRIED)
        .examples(&[("SortingAt[{2, 1}, \"bubble sort\", 1][[1, 3]]", "{\"text\", {0.5, 3.15}, \"2\", \"ink\", 0}"), ("SortingAt[{3, 1, 2}, \"bubble sort\", 1][[2, -1, 2, 2]]", "{\"k\" -> 1, \"what\" -> \"Compare 3 and 1: 3 is larger\", \"row\" -> \"3, 1, 2\"}"), ("SortingAt[{3, 1, 2}, \"bubble sort\", 99]", "refused from 0 to 6")]),
    Entry::run("CompareSorting[list: SortItems = {5, 2, 8, 1, 9, 3, 7, 4, 6, 10}] -> Tabular", "how many comparisons and moves each sorting method needs for a list", Exact, sorting::compare).cite(TRIED)
        .ask(&["compare [the] (sorting algorithms|sorting methods|sort algorithms) [(on|for|with)] {list}", "compare (sorting algorithms|sorting methods|sort algorithms)"])
        .examples(&[("CompareSorting[{4, 3, 2, 1}]", "Tabular[{\"method\" -> {\"bubble sort\", \"insertion sort\", \"selection sort\", \"quicksort\", \"merge sort\", \"heap sort\"}, \"comparisons\" -> {6, 6, 6, 6, 4, 6}, \"moves\" -> {6, 6, 2, 2, 8, 4}}]")]),
    Entry::means("CompareTwoSorts[first: SortMethod, second: SortMethod, list: SortItems = {5, 2, 8, 1, 9, 3, 7, 4, 6, 10}] -> Tabular", "two sorting methods beside the others: how many comparisons and moves each needs", "CompareSorting[list]").cite(TRIED)
        .ask(&["compare {first} (and|with|to) {second} (on|for|with) {list}", "compare {first} (and|with|to) {second}", "{first} (vs|versus) {second}", "is {first} faster than {second}"])
        .examples(&[("compare bubble sort and quicksort on 4, 3, 2, 1", "CompareSorting[{4, 3, 2, 1}]")]),
    Entry::run("SearchBySteps[list: SortItems, wanted: SearchedThing, method: SearchMethod = \"binary search\"] -> List", "where something stands in a list, found by halving or one after the other, with every look", Exact, sorting::find).cite(TRIED)
        .cards(&[("Step by step", "SearchFilm[list, wanted, method]")])
        .ask(&["[(show|do|run|explain|simulate|visualize|visualise)] {method} for {wanted} in {list}", "[(show|do|run|explain)] {method} in {list} for {wanted}", "binary search for {wanted} (in|among) {list}", "{wanted} in {list} (using|with|by) binary search"])
        .examples(&[("binary search for 7 in 1, 3, 5, 7, 9, 11", "{\"place\" -> 4, \"looks\" -> 3}"), ("linear search for 5 in 9, 5, 1", "{\"place\" -> 2, \"looks\" -> 2}"), ("SearchBySteps[{1, 3, 5}, 4]", "{\"place\" -> \"not in the list\", \"looks\" -> 2}")]),
    Entry::means("SearchExample[method: SearchMethod] -> List", "halving, or looking at one after the other, on eight numbers", "SearchBySteps[{2, 3, 5, 7, 11, 13, 17, 19}, 13, method]").cite(TRIED)
        .cards(&[("Step by step", "SearchFilm[{2, 3, 5, 7, 11, 13, 17, 19}, 13, method]")])
        .ask(&["{method} (example|step by step|animation|visualization|visualisation|demo|algorithm|explained)", "(how does|show me|show|explain|visualize|visualise|animate) {method} [work]"])
        .examples(&[("how does binary search work", "{\"place\" -> 6, \"looks\" -> 2}")]),
    Entry::run("SearchFilm[list: SortItems, wanted: SearchedThing, method: SearchMethod = \"binary search\"] -> Any", "a search as a film", Exact, sorting::search_film).cite(TRIED)
        .examples(&[("SearchFilm[{1, 3, 5}, 5]", "Manipulate[SearchAt[{1, 3, 5}, 5, \"binary search\", k], {{k, 0, \"look\"}, 0, 2, 1}]")]),
    Entry::run("SearchAt[list: SortItems, wanted: SearchedThing, method: SearchMethod, look: Integer] -> Drawing", "a search after so many looks; what is out is crossed", Exact, sorting::search_at).cite(TRIED)
        .examples(&[("SearchAt[{1, 3}, 3, \"binary search\", 1][[1, 3]]", "{\"text\", {0.5, 0.5}, \"1\", \"ink\", 0}"), ("SearchAt[{1, 3, 5}, 5, \"binary search\", 1][[2, -1, 2, 2]]", "{\"k\" -> 1, \"said\" -> \"3 is smaller than 5: only the right part is left\"}")]),
    Entry::run("SieveFilm[last: Integer = 100] -> Any", "the sieve of Eratosthenes as a film: one prime after the other crosses out its multiples", Exact, sorting::sieve_film).cite("Euclid's definition of a prime; compared with PrimeQ in the tests of this area")
        .ask(&["[(show me|show|play|run)] [the] (sieve of eratosthenes|eratosthenes sieve|prime sieve) [(up to|to|for)] {last}", "[(show me|show|play|run)] [the] (sieve of eratosthenes|eratosthenes sieve|prime sieve)"])
        .examples(&[("sieve of eratosthenes up to 50", "Manipulate[SieveAt[50, k], {{k, 0, \"round\"}, 0, 4, 1}]"), ("SieveFilm[1000]", "refused from 4 to 200")]),
    Entry::run("SieveAt[last: Integer, round: Integer] -> Drawing", "the sieve of Eratosthenes after so many primes", Exact, sorting::sieve_at).cite("Euclid's definition of a prime; compared with PrimeQ in the tests of this area")
        .examples(&[("SieveAt[4, 1][[1, 1]]", "{\"text\", {0.5, 0.5}, \"1\", \"dim\", 0}"), ("SieveAt[4, 1][[1, 3]]", "{\"text\", {1.5, 0.5}, \"2\", \"ink\", 0}"), ("SieveAt[30, 3][[2, -1, 2, 2]]", "{\"k\" -> 3, \"said\" -> \"Multiples of 5 from 25 on are crossed out. What is left is prime\", \"n\" -> 10}")]),

    // ---------- random walks ----------
    Entry::run("RandomWalk[steps: Integer = 200, dimensions: Integer = 2, run: Integer = 1] -> Any", "a random walk as a film: every step goes to a side that chance picks", Exact, walk::play).cite(WALKS)
        .cards(&[("How far one gets", "WalkDistance[steps, dimensions]")])
        .ask(&["[(show me|show|play|simulate|draw|plot)] [a] random walk", "[(show me|show|play|simulate|draw|plot)] [a] random walk [(with|of|for)] {steps} steps", "[(show me|show|play|simulate|draw|plot)] [a] (2d|two dimensional|two-dimensional) random walk [(with|of|for)] {steps} steps", "[(show me|show|play|simulate)] [a] (drunkard's walk|drunkards walk|2d random walk|two dimensional random walk)"])
        .examples(&[("random walk with 100 steps", "Manipulate[RandomWalkAt[t, 100, 2, run], {{t, 0, \"steps\"}, 0, 100, 1}, {{run, 1, \"run\"}, 1, 100, 1}]"), ("RandomWalk[10, 3]", "refused from 1 to 2")]),
    Entry::means("LineWalk[steps: Integer = 200] -> Any", "a random walk up and down a line, drawn over the steps", "RandomWalk[steps, 1]").cite(WALKS)
        .ask(&["[(show me|show|play|simulate|draw|plot)] [a] (1d|one dimensional|one-dimensional|1 dimensional) random walk", "[(show me|show|play|simulate|draw|plot)] [a] (1d|one dimensional|one-dimensional|1 dimensional) random walk [(with|of|for)] {steps} steps", "[(show me|show|play|simulate|draw|plot)] [a] random walk (1d|in one dimension|on a line) [(with|of|for)] {steps} steps"])
        .examples(&[("1d random walk with 50 steps", "RandomWalk[50, 1]")]),
    Entry::run("RandomWalkAt[so_far: Integer, steps: Integer, dimensions: Integer = 2, run: Integer = 1] -> Drawing", "the first steps of a random walk", Exact, walk::at).cite(WALKS)
        .examples(&[("Head[RandomWalkAt[5, 10]]", "Drawing"), ("RandomWalkAt[2, 2, 1][[1, 1, 2]]", "{{0., 0.}, {1., -1.}, {2., 0.}}"), ("RandomWalkAt[0, 10, 1][[2, -1, 2, 2]]", "{\"t\" -> 0, \"y\" -> 0}")]),
    Entry::run("WalkDistance[steps: Integer, dimensions: Integer = 1] -> List", "how far from its beginning a random walk is on average after so many steps", Exact, walk::far).cite(WALKS)
        .ask(&["(expected|average|mean) distance (of|in|for) [a] random walk [(after|with|of)] {steps} steps", "how far does [a] random walk (get|go) (in|after) {steps} steps", "(expected|average) distance after {steps} steps of [a] random walk"])
        .examples(&[("average distance of a random walk after 4 steps", "{\"mean distance\" -> 3/2, \"root of the mean square distance\" -> 2}"), ("WalkDistance[100, 2]", "{\"root of the mean square distance\" -> 10}")]),
    Entry::run("WalkReturnChance[steps: Integer, dimensions: Integer = 1] -> Number", "the chance that a random walk is back where it began after exactly so many steps", Exact, walk::back).cite(WALKS)
        .ask(&["(random|drunkard's|drunkards) walk (probability|chance) (to be|of being) back at the (start|origin) after {steps} steps", "(probability|chance) that [a] random walk (returns|is back|is back at the start|is back at the origin|returns to the start|returns to the origin) after {steps} steps"])
        .examples(&[("probability that a random walk is back after 4 steps", "3/8"), ("drunkard's walk probability to be back at the start after 10 steps", "63/256"), ("WalkReturnChance[4, 2]", "9/64"), ("WalkReturnChance[5]", "0")]),
    Entry::run("WalkPlaceChance[steps: Integer, place: Integer] -> Number", "the chance that a random walk on a line stands at a place after so many steps", Exact, walk::chance).cite(WALKS)
        .ask(&["(probability|chance) that [a] random walk is at {place} after {steps} steps"])
        .examples(&[("probability that a random walk is at 2 after 4 steps", "1/4"), ("WalkPlaceChance[4, 1]", "0")]),

    // ---------- state machines ----------
    Entry::run("CanReach[machine: StateArrows, start: MachineState, goal: MachineState] -> Truth", "can one state be reached from another? A shortest way is shown, or a set of states that no arrow leaves", Exact, states::can).cite(MACHINES)
        .cards(&[("The machine", "StatePicture[machine, start]")])
        .ask(&["can [state] {goal} be reached from [state] {start} (in|if|with|given|when) {machine}", "is [state] {goal} reachable from [state] {start} (in|if|with|given|when) {machine}", "can [state] {start} reach [state] {goal} (in|if|with|given|when) {machine}"])
        .examples(&[("can c be reached from a in a -> b, b -> c", "True"), ("is a reachable from c if a -> b, b -> c", "False"), ("CanReach[{\"a\" -> \"b\"}, \"a\", \"z\"]", "refused no state z")]),
    Entry::run("ReachableStates[machine: StateArrows, start: MachineState] -> List", "every state that can be reached from one, nearest first", Exact, states::all).cite(MACHINES)
        .ask(&["(which states can be reached|what can be reached|reachable states|states reachable) from {start} (in|if|with|given) {machine}"])
        .examples(&[("which states can be reached from b in a -> b, b -> c, c -> b, d -> a", "{\"b\", \"c\"}")]),
    Entry::run("StatePicture[machine: StateArrows, start: Any = None] -> Drawing", "a state machine as circles and arrows, with everything filled that can be reached from one state", Exact, states::drawn).cite(MACHINES)
        .ask(&["[(draw|show|picture of)] [(a|the)] (state machine|state diagram|state transition diagram|automaton) [(with|of|for)] {machine}"])
        .examples(&[("state machine off -push-> on, on -push-> off", "StatePicture[{{\"off\", \"push\", \"on\"}, {\"on\", \"push\", \"off\"}}]"), ("StatePicture[{\"a\" -> \"b\"}, \"a\"][[2, -1, 2, 2]]", "{\"from\" -> \"a\", \"all\" -> \"a, b\"}")]),
    Entry::run("StateFacts[machine: StateArrows] -> List", "how many states and arrows a machine has, and which states have no way out", Exact, states::facts).cite(MACHINES)
        .examples(&[("StateFacts[{\"a\" -> \"b\", \"b\" -> \"c\"}]", "{\"states\" -> 3, \"arrows\" -> 2, \"states without a way out\" -> {\"c\"}}")]),
    Entry::run("SmallestMachine[pattern: SignPattern] -> Drawing", "the smallest state machine that accepts just the words of a pattern", Exact, states::machine).cite(MACHINES)
        .cards(&[("As a table", "SmallestMachineTable[pattern]"), ("How many states, with an arrow for every sign", "SmallestMachineSize[pattern]")])
        .ask(&["[(draw|show|find|give me|construct|build|design)] [(the|a)] (smallest machine|smallest automaton|minimal dfa|minimal automaton|smallest dfa|minimal machine|minimal finite automaton|dfa|nfa|deterministic finite automaton|finite automaton|state machine) (for|of|that accepts|which accepts|accepting|that recognizes|recognizing) [the] [(regex|regular expression|pattern|language of)] {pattern}", "[convert] [the] (regex|regular expression) {pattern} (to|as|into) [(a|an)] [minimal] (dfa|automaton|state machine|finite automaton)", "(minimise|minimize) [the] (dfa|automaton|machine) (for|of) {pattern}", "(dfa|minimal dfa|finite automaton) {pattern}"])
        .examples(&[("smallest machine for (ab)*", "SmallestMachine[\"(ab)*\"]"), ("SmallestMachine[\"(ab)*\"][[2, -1, 2, 2]]", "{\"t\" -> \"(ab)*\", \"n\" -> 2, \"ends\" -> \"0\"}"), ("SmallestMachine[\"(ab\"]", "refused needs a pattern for words"), ("dfa strings ending in 01", "SmallestMachine[\"(0|1)*01\"]"), ("minimise the dfa for binary numbers divisible by 3", "SmallestMachine[\"binary multiples of 3\"]"), ("dfa for strings not containing 11", "SmallestMachine[\"not (0|1)*11(0|1)*\"]"), ("dfa for strings with an even number of 1s", "SmallestMachine[\"(0|10*1)*\"]"), ("convert the regex (a|b)*abb to a dfa", "SmallestMachine[\"(a|b)*abb\"]")]),
    Entry::run("SmallestMachineSize[pattern: SignPattern] -> Integer", "how many states the smallest machine for a pattern has, with an arrow for every sign in every state", Exact, states::size).cite(MACHINES)
        .ask(&["how many states does the (smallest machine|minimal dfa|smallest automaton|minimal automaton|smallest dfa) for {pattern} have"])
        .examples(&[("how many states does the minimal dfa for (ab)* have", "3"), ("SmallestMachineSize[\"(a|b)*abb\"]", "4"), ("SmallestMachineSize[\"binary multiples of 4\"]", "3"), ("SmallestMachineSize[\"binary multiples of 6\"]", "4"), ("SmallestMachineSize[\"not (0|1)*11(0|1)*\"]", "3")]),
    Entry::run("SmallestMachineTable[pattern: SignPattern] -> Tabular", "the smallest machine for a pattern as a table of states and signs", Exact, states::table).cite(MACHINES)
        .examples(&[("SmallestMachineTable[\"ab\"]", "Tabular[{\"state\" -> {\"0\", \"1\", \"2\", \"lost\"}, \"reads a\" -> {\"1\", \"lost\", \"lost\", \"lost\"}, \"reads b\" -> {\"lost\", \"2\", \"lost\", \"lost\"}, \"word may end here\" -> {\"no\", \"no\", \"yes\", \"no\"}}]")]),
    Entry::run("MachineFits[pattern: SignPattern, word: SignWord] -> Truth", "does a word fit a pattern? Read sign by sign by its smallest machine", Exact, states::fits).cite(MACHINES)
        .cards(&[("Step by step", "MachineFilm[pattern, word]")])
        .ask(&["does [the] machine for {pattern} accept {word}", "does [the] (regex|regular expression) {pattern} (match|accept|fit) {word}", "does [the] (automaton|dfa) for {pattern} accept {word}", "is {word} accepted by [the] (machine|automaton|dfa) for {pattern}", "is {word} (accepted|matched) by [the] (regex|regular expression|pattern) {pattern}", "does {word} match [the] (regex|regular expression|pattern) {pattern}", "does {pattern} (match|accept) {word}", "does this string match the regex {pattern} : {word}"])
        .examples(&[("does the machine for (ab)* accept abab", "True"), ("does (a|b)*abb match aabb", "True"), ("MachineFits[\"(ab)*\", \"aba\"]", "False"), ("is abba accepted by the regular expression (ab)*", "False"), ("MachineFits[\"binary multiples of 3\", \"1001\"]", "True")]),
    Entry::kind("SignLanguage", "a language: a^n b^n, palindromes, balanced brackets, or a pattern such as (ab)*", states::is_language).read(states::read_language).names(states::languages).only("(|*|+|\tn|anbn|ing|ible|with").samples(&[("a^n b^n", "\"a^n b^n\""), ("palindromes", "\"palindromes\"")]),
    Entry::run("IsRegularLanguage[language: SignLanguage] -> Truth", "is there a machine with states alone that tells the words of a language from all others?", Exact, states::regular).cite(REGULAR)
        .ask(&["is [the] (set|language) of [all] {language} [a] (regular|regular language)", "is [the] [language] {language} [a] (regular|regular language)", "are {language} [a] (regular|regular language)"])
        .examples(&[("is the language a^n b^n regular", "False"), ("is the set of palindromes a regular language", "False"), ("IsRegularLanguage[\"(ab)*\"]", "True")]),
    Entry::run("MachineFilm[pattern: SignPattern, word: SignWord] -> Any", "a machine reading a word sign by sign, as a film", Exact, states::play).cite(MACHINES)
        .examples(&[("MachineFilm[\"(ab)*\", \"ab\"]", "Manipulate[MachineAt[\"(ab)*\", \"ab\", k], {{k, 0, \"signs read\"}, 0, 2, 1}]")]),
    Entry::run("MachineAt[pattern: SignPattern, word: SignWord, read: Integer] -> Drawing", "the state of a machine after it has read some signs", Exact, states::at).cite(MACHINES)
        .examples(&[("MachineAt[\"a\", \"a\", 1][[1, 3]]", "{\"text\", {0., 0.5034}, \"a\", \"ink\", 0}"), ("MachineAt[\"(ab)*\", \"ab\", 2][[2, -1, 2, 2]]", "{\"k\" -> 2, \"s\" -> \"0\", \"more\" -> \"the word is over, and it fits\"}")]),
    Entry::run("SameWords[pattern: SignPattern, other: SignPattern] -> Truth", "do two patterns fit the same words? If not, a shortest word that tells them apart is named", Exact, states::same).cite(MACHINES)
        .ask(&["(do|are) [the] (regexes|regular expressions|patterns) {pattern} and {other} (match the same words|match the same strings|equivalent|fit the same words)", "is [the] (regex|regular expression|pattern) {pattern} (equivalent to|the same as) {other}"])
        .examples(&[("is the regex (a|b)* equivalent to (a*b*)*", "True"), ("SameWords[\"a*\", \"a+\"]", "False")]),

    // ---------- steps ----------
    Entry::rule("MoveInPlace", "what the method does next", "before", "after").hint("Which two are compared next, and are they in the right order?"),
    Entry::rule("LookAt", "look at one place", "look", "finding").hint("Which part can still have it?"),
    Entry::rule("FollowArrow", "follow an arrow", "state", "next").hint("Which arrows lead out of this state?"),
    Entry::rule("ReadSign", "read the next sign", "state", "next").hint("Which arrow has this sign?"),

    // ---------- not there yet ----------
    Entry::planned("LifeEditor[] -> Any", "Cells that are drawn by hand are not there yet. A pattern can be typed as rows: game of life .O./..O/OOO").ask(&["draw my own game of life pattern", "game of life editor"]),
    Entry::planned("SortingNetwork[wires: Integer] -> Drawing", "Sorting networks are not there yet. The six usual methods are there step by step: quicksort 5 2 9 1").ask(&["sorting network (for|with|of) {wires} [(wires|inputs)]"]),
    Entry::planned("StackMachine[rules: Words] -> Any", "Machines with a stack are not there yet. State machines and Turing machines are: turing machine for palindromes").ask(&["(pushdown automaton|stack machine) [(for|of)] {rules}"]),
    Entry::planned("ProgramStates[program: Words] -> Any", "Whether a program with variables can get into a state is not decided here yet. For states with arrows it is: can c be reached from a in a -> b, b -> c"),
]);
