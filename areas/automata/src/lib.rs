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
const KNUTH: &str = "every order of up to six things is sorted in the tests of this area";
const MACHINES: &str = "patterns are compared with a second program on all short words in the tests of this area";
const WALKS: &str = "all walks of up to ten steps are written out in the tests of this area";

pub const AREA: Area = Area::new("automata", "Rules at work, step by step", &[
    Entry::kind("LifePattern", "a pattern of living cells: its name, rows such as .O./..O/OOO, the run-length form, or a table of 0 and 1", life::is).read(life::read).names(life::names).samples(&[("glider", "\"glider\""), (".O./..O/OOO", "\".O./..O/OOO\""), ("bo$2bo$3o!", "\"bo$2bo$3o!\"")]),
    Entry::kind("LifeRule", "with how many neighbours a cell is born and lives on: B3/S23", life::is_law).read(life::read_law).samples(&[("B3/S23", "\"B3/S23\""), ("highlife", "\"B36/S23\"")]),
    Entry::kind("AntTurns", "how the ant turns on each colour: RL, or more letters for more colours", ant::is_turns).read(ant::read_turns).samples(&[("RL", "\"RL\""), ("RLR", "\"RLR\"")]),
    Entry::kind("TuringProgram", "a Turing machine: its name, 1RB1LB_1LA1RH, or rules such as A 0 -> 1 R B; B 0 -> 1 L A", turing::is).read(turing::read).names(turing::names).samples(&[("busy beaver 3", "\"busy beaver 3\""), ("1RB1LB_1LA1RH", "\"1RB1LB_1LA1RH\"")]),
    Entry::kind("GrowingWord", "an L-system: its name, or start; rules; angle as in F; F -> F+F-F-F+F; 90", grow::is).read(grow::read).names(grow::names).samples(&[("fractal plant", "\"fractal plant\""), ("F; F -> F+F-F-F+F; 90", "\"F; F -> F+F-F-F+F; 90\"")]),
    Entry::kind("SortItems", "2 to 40 numbers, or as many words", sorting::is_things).read(sorting::read_things).samples(&[("5 2 9 1", "{5, 2, 9, 1}"), ("5, 2, 9 and 1", "{5, 2, 9, 1}"), ("pear, fig, apple", "{\"pear\", \"fig\", \"apple\"}")]),
    Entry::kind("SortMethod", "bubble sort, insertion sort, selection sort, quicksort, merge sort or heap sort", sorting::is_method).read(sorting::read_method).names(sorting::names).samples(&[("quicksort", "\"quicksort\""), ("bubble sort", "\"bubble sort\"")]),
    Entry::kind("SearchMethod", "binary search or linear search", sorting::is_search).read(sorting::read_search).samples(&[("binary search", "\"binary search\""), ("linear search", "\"linear search\"")]),
    Entry::kind("SearchedThing", "a number or a word", |e| e.as_rat().is_some() || e.as_str().is_some_and(|t| !t.is_empty())).read(|t| { let t = t.trim(); quod_num::Rat::parse(t).map(quod_expr::Expr::rat).or_else(|| (!t.is_empty() && t.chars().all(char::is_alphabetic)).then(|| quod_expr::Expr::str(t))) }).samples(&[("7", "7"), ("fig", "\"fig\"")]),
    Entry::kind("StateArrows", "which state follows which: a -> b, b -> c, with signs a -x-> b", states::is).read(states::read).only("->|→").samples(&[("a -> b, b -> c", "{\"a\" -> \"b\", \"b\" -> \"c\"}"), ("off -push-> on, on -push-> off", "{{\"off\", \"push\", \"on\"}, {\"on\", \"push\", \"off\"}}")]),
    Entry::kind("StateName", "the name of a state", |e| e.as_int().is_some() || e.as_str().is_some_and(|t| !t.is_empty())).read(|t| Some(t.trim().trim_start_matches("state ").trim_start_matches("the state ")).filter(|t| !t.is_empty() && t.split(' ').count() < 3 && t.chars().all(|c| c.is_alphanumeric() || " _'".contains(c))).map(quod_expr::Expr::str)).samples(&[("c", "\"c\""), ("state 3", "\"3\"")]),
    Entry::kind("SignPattern", "a pattern for words (a regular expression): (ab)*, a+b?, (0|1)*1", states::is_pattern).read(states::read_pattern).samples(&[("(ab)*", "\"(ab)*\""), ("a|b", "\"a|b\"")]),
    Entry::kind("SignWord", "a word made of the signs of a pattern; quotes are for the empty one", |e| e.as_str().is_some() || e.as_int().is_some()).read(|t| Some(t.trim().trim_matches('"')).filter(|t| !t.contains(' ')).map(quod_expr::Expr::str)).samples(&[("abab", "\"abab\""), ("\"\"", "\"\"")]),

    // ---------- the Game of Life ----------
    Entry::run("GameOfLife[pattern: LifePattern = \"gosper glider gun\", rule: LifeRule = \"B3/S23\"] -> Any", "Conway's Game of Life as a film: a pattern of cells that live, die and are born by one simple rule", Exact, life::play).cite(LIFE)
        .cards(&[("What becomes of it", "LifeFacts[pattern, rule]")])
        .ask(&["[(show me|show|play|simulate|run|start)] [(the|a)] (conway's|conways|) game of life [(simulation|simulator|animation)]", "[(show me|show|play|simulate|run)] [(the|a)] (conway's|conways|) game of life [(with|for)] [(the|a)] {pattern}", "[(show|play|simulate|run)] [(the|a)] {pattern} (in|in the|in conway's|in conways) game of life", "[(show|play|simulate|run)] {pattern} (with|under) [the] [rule] {rule}", "[(show|play|simulate)] [the] (glider gun|gosper gun|gosper glider gun) -> pattern = \"gosper glider gun\""])
        .examples(&[("game of life glider", "Manipulate[LifeAt[\"glider\", t, \"B3/S23\", {-1, -1, 30, 30}], {{t, 0, \"generation\"}, 0, 100, 1}]"), ("conway's game of life", "GameOfLife[]"), ("GameOfLife[{{0, 0}, {0, 0}}]", "GameOfLife[{{0, 0}, {0, 0}}]")]),
    Entry::run("LifeAt[pattern: LifePattern, generation: Integer, rule: LifeRule = \"B3/S23\", part: Any = Automatic] -> Drawing", "one generation of a pattern as a picture; part is {left, top, width, height}", Exact, life::at).cite(LIFE)
        .ask(&["{pattern} after {generation} generations"])
        .examples(&[("Head[LifeAt[\"glider\", 4]]", "Drawing"), ("LifeAt[\"diehard\", 130][[2, -1]]", "\"say\" -> \"Generation 130: 0 living cells\""), ("LifeAt[\"glider\", 20000]", "refused from 0 to 10000")]),
    Entry::run("LifePopulation[pattern: LifePattern, generation: Integer, rule: LifeRule = \"B3/S23\"] -> Integer", "how many cells live after so many generations", Exact, life::population).cite(LIFE)
        .ask(&["how many [living] cells (does|has) [(the|a)] {pattern} [have] after {generation} generations", "(population|number of cells|living cells) of [(the|a)] {pattern} after {generation} generations"])
        .examples(&[("how many cells does the r-pentomino have after 1103 generations", "116"), ("population of the pulsar after 30 generations", "48"), ("LifePopulation[\"diehard\", 130]", "0")]),
    Entry::run("LifeFacts[pattern: LifePattern, rule: LifeRule = \"B3/S23\"] -> List", "what becomes of a pattern: a still life, an oscillator, a spaceship, or it dies out", Exact, life::facts).cite(LIFE)
        .ask(&["what (happens to|becomes of) [(the|a)] {pattern} [in [the] game of life]", "[what is the] period of [(the|a)] {pattern} [in [the] game of life]"])
        .examples(&[("period of the pulsar", "{\"kind\" -> \"an oscillator\", \"cells\" -> 48, \"period\" -> 3}"), ("what happens to the glider in the game of life", "{\"kind\" -> \"a spaceship\", \"cells\" -> 5, \"period\" -> 4, \"cells to the side in one period\" -> 1, \"cells up or down in one period\" -> 1}"), ("LifeFacts[\"diehard\"]", "{\"kind\" -> \"it dies out\", \"cells\" -> 7, \"gone after generation\" -> 130}"), ("LifeFacts[\"block\"]", "{\"kind\" -> \"a still life\", \"cells\" -> 4, \"period\" -> 1}")]),
    Entry::run("LifePatterns[] -> Tabular", "the patterns that are known by name", Sourced, life::list).cite(LIFE).ask(&["[(list of|list|show)] (game of life patterns|patterns of the game of life|patterns in the game of life)"]).examples(&[("First[LifePatterns[][[1, 1, 2]]]", "\"glider\"")]),
    Entry::run("RandomCells[side: Integer = 30, run: Integer = 1] -> List", "a square of cells of which every one lives with the same chance, to begin a Game of Life with", Exact, life::soup).cite("each cell by a fair coin: definition")
        .cards(&[("What it grows into", "GameOfLife[#]")]).ask(&["random (game of life|life pattern|start for the game of life)", "[conway's] game of life with a random start"])
        .examples(&[("Length[RandomCells[8]]", "8"), ("RandomCells[8] == RandomCells[8]", "True"), ("RandomCells[100]", "refused from 2 to 60")]),

    // ---------- rows of cells ----------
    Entry::run("ElementaryRule[rule: Integer, steps: Integer = 60, run: Integer | None = None] -> Drawing", "one of the 256 elementary cellular automata: every row of cells follows from the one above it", Exact, rows::picture).cite(WOLFRAM)
        .cards(&[("Its eight cases", "ElementaryRuleTable[rule]")])
        .ask(&["[(show|draw|plot|picture of)] [(wolfram|wolfram's|wolframs)] (rule|elementary rule) {rule} [cellular automaton]", "[(show|draw|plot)] [(wolfram|elementary)] (rule|cellular automaton|cellular automaton rule|elementary cellular automaton) {rule} [with] [for] {steps} (steps|rows|generations)", "[(show|draw|plot)] [elementary] cellular automaton [rule] {rule}", "[(show|draw|plot)] rule {rule} with a random (start|first row|start row|beginning) -> run = 1"])
        .examples(&[("rule 30", "ElementaryRule[30]"), ("show rule 110 for 100 steps", "ElementaryRule[110, 100]"), ("ElementaryRule[90, 3][[2, -1]]", "\"say\" -> \"Rule 90, 3 steps from above to below. 4 of 7 cells are dark in the last row\""), ("ElementaryRule[256]", "refused from 0 to 255")]),
    Entry::run("ElementaryRuleTable[rule: Integer] -> Drawing", "the eight cases of an elementary rule: what becomes of the middle one of three cells", Exact, rows::table).cite(WOLFRAM)
        .ask(&["[(show|draw)] (rule table|table|cases|rules) (of|for) (rule|elementary rule|cellular automaton) {rule}"])
        .examples(&[("ElementaryRuleTable[30][[2, -1]]", "\"say\" -> \"Rule 30: what becomes of the middle one of three cells, from 111 down to 000: 00011110\"")]),
    Entry::run("CellularAutomaton[rule: Integer, cells: List, steps: Integer] -> List", "the rows of an elementary rule as numbers, with the ends of the row joined", Exact, rows::list).cite(WOLFRAM)
        .examples(&[("CellularAutomaton[30, {0, 0, 0, 1, 0, 0, 0}, 3]", "{{0, 0, 0, 1, 0, 0, 0}, {0, 0, 1, 1, 1, 0, 0}, {0, 1, 1, 0, 0, 1, 0}, {1, 1, 0, 1, 1, 1, 1}}"), ("CellularAutomaton[30, {0, 2}, 1]", "refused each 0 or 1")]),
    Entry::run("RuleColumn[rule: Integer, count: Integer = 20] -> List", "the cells right below the one with which an elementary rule began", Exact, rows::middle).cite(WOLFRAM)
        .ask(&["(middle column|center column|centre column|central column) of rule {rule}"])
        .examples(&[("middle column of rule 30", "{1, 1, 0, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 1, 0, 1, 1, 0, 0, 1}")]).laws(&["RuleColumn[90, 8] === {1, 0, 0, 0, 0, 0, 0, 0}"]),
    Entry::run("LangtonAnt[turns: AntTurns = \"RL\"] -> Any", "Langton's ant as a film: it turns by the colour of its square and changes that colour, and after a long disorder builds a road", Exact, ant::play).cite(ANT)
        .ask(&["[(show me|show|play|simulate|run)] (langton's ant|langtons ant|langton ant)", "[(show|play|simulate|run)] (langton's ant|langtons ant|langton ant) [with] [turns] {turns}"])
        .examples(&[("langton's ant", "Manipulate[LangtonAntAt[t, \"RL\"], {{t, 200, \"steps\"}, 0, 12000, 20}]"), ("langton's ant RLR", "LangtonAnt[\"RLR\"]")]),
    Entry::run("LangtonAntAt[steps: Integer, turns: AntTurns = \"RL\"] -> Drawing", "the squares that Langton's ant has coloured after so many steps", Exact, ant::at).cite(ANT)
        .ask(&["(langton's ant|langtons ant|langton ant) after {steps} steps"])
        .examples(&[("langton's ant after 11000 steps", "LangtonAntAt[11000]"), ("LangtonAntAt[1][[2, -1]]", "\"say\" -> \"After 1 steps 1 squares are dark, and the ant stands 1 squares to the right and 0 up of where it began\""), ("LangtonAntAt[10^9]", "refused from 0 to 50000")]),
    Entry::run("LangtonAntCount[steps: Integer, turns: AntTurns = \"RL\"] -> Integer", "how many squares are dark after so many steps of Langton's ant", Exact, ant::dark).cite(ANT)
        .ask(&["how many (dark|black) squares after {steps} steps of (langton's ant|langtons ant|langton ant)"])
        .examples(&[("LangtonAntCount[4]", "4"), ("LangtonAntCount[5]", "3")]),

    // ---------- Turing machines ----------
    Entry::run("TuringMachine[machine: TuringProgram = \"binary increment\", tape: Any = Automatic] -> Any", "a Turing machine as a film: the tape, the head and the rule that comes next", Exact, turing::play).cite(BEAVER)
        .cards(&[("Where it ends", "TuringResult[machine, tape]"), ("Its rules", "TuringTable[machine]"), ("All steps in one picture", "TuringHistory[machine, tape]")])
        .ask(&["[(show me|show|play|simulate|run)] [(a|the)] turing machine [simulator]", "[(show me|show|play|simulate|run)] [(a|the)] turing machine [(for|with|rules)] {machine}", "[(show me|show|play|simulate|run)] [(a|the)] {machine} turing machine", "[(show|play|simulate|run)] [the] [turing machine] {machine} on [the tape] {tape}"])
        .examples(&[("turing machine for binary increment", "Manipulate[TuringAt[\"binary increment\", \"1011\", t], {{t, 0, \"step\"}, 0, 8, 1}]"), ("show the turing machine busy beaver 3", "TuringMachine[\"busy beaver 3\"]"), ("TuringMachine[\"binary increment\", \"abc\"]", "refused reads the sign a")]),
    Entry::run("TuringAt[machine: TuringProgram, tape: Any, step: Integer] -> Drawing", "tape, head and state of a Turing machine after so many steps", Exact, turing::at).cite(BEAVER)
        .examples(&[("TuringAt[\"busy beaver 2\", \"\", 6][[2, -1]]", "\"say\" -> \"Step 6, state H: no rule for 1: it stops here. On the tape stands 1111\"")]),
    Entry::run("TuringResult[machine: TuringProgram, tape: Any = Automatic] -> List", "a Turing machine run to its end: how many steps it took and what stands on the tape", Exact, turing::result).cite(BEAVER)
        .ask(&["(result|output|end) of [the] turing machine {machine} [on] [the tape] {tape}", "how many steps does [the] [turing machine] {machine} (take|make|need)"])
        .examples(&[("how many steps does busy beaver 4 take", "{\"steps\" -> 107, \"signs that are not empty\" -> 13, \"tape\" -> \"10111111111111\"}"), ("TuringResult[\"binary increment\", \"111\"]", "{\"steps\" -> 8, \"signs that are not empty\" -> 4, \"tape\" -> \"1000\"}"), ("TuringResult[\"A 0 -> 0 R A\"]", "refused had not stopped")]),
    Entry::run("TuringHistory[machine: TuringProgram, tape: Any = Automatic, steps: Integer = 200] -> Drawing", "the tape after every step, one row below the other", Exact, turing::history).cite(BEAVER)
        .examples(&[("TuringHistory[\"busy beaver 3\"][[2, -1]]", "\"say\" -> \"The tape after each of 14 steps, from above to below. A dark cell has a sign on it\"")]),
    Entry::run("TuringTable[machine: TuringProgram] -> Tabular", "the rules of a Turing machine as a table", Exact, turing::table).cite(BEAVER)
        .ask(&["(rules|table|rule table|state table) (of|for) [the] [turing machine] {machine}"])
        .examples(&[("Length[TuringTable[\"busy beaver 3\"][[1, 1, 2]]]", "6")]),
    Entry::run("BusyBeaver[states: Integer] -> List", "how many ones, and how many steps, a Turing machine with so many states can make at most before it stops", Sourced, turing::beaver).cite(BEAVER)
        .cards(&[("A machine that does it", "TuringMachine[StringJoin[\"busy beaver \", ToString[states]]]")])
        .ask(&["[(what is|value of)] [the] busy beaver [(number|function|record)] [(of|for|with)] {states} [states]", "{states} state busy beaver", "bb({states})"])
        .examples(&[("busy beaver 4", "{\"most ones\" -> 13, \"most steps\" -> 107}"), ("5 state busy beaver", "{\"most ones\" -> 4098, \"most steps\" -> 47176870}"), ("BusyBeaver[7]", "refused Nobody knows")]),

    // ---------- L-systems ----------
    Entry::run("LSystem[system: GrowingWord = \"fractal plant\"] -> Any", "an L-system as a film: every letter of a word is replaced at once, again and again, and the word is drawn", Exact, grow::play).cite(GROW)
        .cards(&[("The words", "LSystemWords[system, 3]")])
        .ask(&["[(show me|show|draw|plot)] [(a|an|the)] (l-system|l system|lindenmayer system)", "[(show me|show|draw|plot)] [(a|an|the)] (l-system|l system|lindenmayer system) [(for|of)] [(a|the)] {system}", "[(show me|show|draw|plot)] [(a|the)] {system} [as] [(a|an)] (l-system|l system|lindenmayer system)", "[(show me|show|draw|grow)] [a] fractal (plant|weed) -> system = \"fractal plant\"", "[(show me|show|draw)] [a] (fractal tree|fractal binary tree) -> system = \"binary tree\""])
        .examples(&[("l-system for the dragon curve", "Manipulate[LSystemPicture[\"dragon curve\", n], {{n, 0, \"times replaced\"}, 0, 12, 1}]"), ("fractal plant", "LSystem[]"), ("LSystem[\"algae\"]", "{\"A\", \"AB\", \"ABA\", \"ABAAB\", \"ABAABABA\", \"ABAABABAABAAB\", \"ABAABABAABAABABAABABA\", \"ABAABABAABAABABAABABAABAABABAABAAB\", \"ABAABABAABAABABAABABAABAABABAABAABABAABABAABAABABAABABA\"}")]),
    Entry::run("LSystemPicture[system: GrowingWord, times: Integer] -> Drawing", "the drawing of an L-system after so many replacements", Exact, grow::picture).cite(GROW)
        .examples(&[("LSystemPicture[\"koch curve\", 3][[2, -1]]", "\"say\" -> \"The drawing after 3 times, made of 125 lines\""), ("LSystemPicture[\"koch curve\", 12]", "refused too many")]),
    Entry::run("LSystemWord[system: GrowingWord, times: Integer] -> Text", "the word of an L-system after so many replacements", Exact, grow::text).cite(GROW)
        .ask(&["{system} (l-system|l system) after {times} (steps|generations|iterations|replacements)"])
        .examples(&[("LSystemWord[\"algae\", 5]", "\"ABAABABAABAAB\""), ("LSystemWord[\"F; F -> F+F-F-F+F; 90\", 1]", "\"F+F-F-F+F\"")]),
    Entry::run("LSystemWords[system: GrowingWord, times: Integer = 5] -> List", "the words of an L-system one after the other", Exact, grow::words).cite(GROW)
        .ask(&["(words|strings) of [the] (l-system|l system) {system}"])
        .examples(&[("LSystemWords[\"binary tree\", 2]", "{\"0\", \"1[0]0\", \"11[1[0]0]1[0]0\"}")]),
    Entry::run("LSystemLength[system: GrowingWord, times: Integer] -> Integer", "how many signs the word of an L-system has, without writing it down", Exact, grow::length).cite(GROW)
        .examples(&[("LSystemLength[\"algae\", 10]", "144"), ("LSystemLength[\"algae\", 100]", "927372692193078999176")]).laws(&["LSystemLength[\"algae\", Min[Abs[n], 200]] == Fibonacci[Min[Abs[n], 200] + 2]"]),

    // ---------- sorting, searching, the sieve ----------
    Entry::run("SortBySteps[list: SortItems, method: SortMethod] -> List", "a list sorted by one of the well-known methods, with every move, and how many comparisons it took", Exact, sorting::sort).cite(KNUTH)
        .cards(&[("Step by step", "SortingFilm[list, method]"), ("The other methods", "CompareSorting[list]")])
        .ask(&["[(show|do|run|explain|demonstrate|simulate|visualize|visualise)] {method} [(on|of|for|with)] {list}", "sort {list} (with|by|using) [a] {method}", "{method} (example|step by step|animation|visualization|visualisation|demo) -> list = {5, 2, 8, 1, 9, 3}", "(how does|show me|show|explain|visualize|visualise) {method} [work] -> list = {5, 2, 8, 1, 9, 3}"])
        .examples(&[("sort 5 2 9 1 with quicksort", "{1, 2, 5, 9}"), ("bubble sort 5, 2, 9, 1", "{1, 2, 5, 9}"), ("show quicksort on 5 2 8 1", "{1, 2, 5, 8}"), ("merge sort pear, fig, apple", "{\"apple\", \"fig\", \"pear\"}")]),
    Entry::run("SortingFilm[list: SortItems, method: SortMethod] -> Any", "every comparison and every move of a sorting method as a film", Exact, sorting::play).cite(KNUTH)
        .examples(&[("SortingFilm[{3, 1, 2}, \"bubble sort\"]", "Manipulate[SortingAt[{3, 1, 2}, \"bubble sort\", k], {{k, 0, \"step\"}, 0, 6, 1}]")]),
    Entry::run("SortingAt[list: SortItems, method: SortMethod, step: Integer] -> Drawing", "the bars of a sorting method after so many steps", Exact, sorting::at).cite(KNUTH)
        .examples(&[("SortingAt[{3, 1, 2}, \"bubble sort\", 1][[2, -1]]", "\"say\" -> \"Step 1. Compare 3 and 1: 3 is larger. The row: 3, 1, 2\""), ("SortingAt[{3, 1, 2}, \"bubble sort\", 99]", "refused from 0 to 6")]),
    Entry::run("CompareSorting[list: SortItems] -> Tabular", "how many comparisons and moves each sorting method needs for a list", Exact, sorting::compare).cite(KNUTH)
        .ask(&["compare [the] (sorting algorithms|sorting methods|sort algorithms) [(on|for|with)] {list}", "(compare sorting algorithms|compare sorting methods) -> list = {5, 2, 8, 1, 9, 3, 7, 4, 6, 10}"])
        .examples(&[("CompareSorting[{4, 3, 2, 1}][[1, 2, 2]]", "{6, 6, 6, 6, 4, 8}")]),
    Entry::run("SearchBySteps[list: SortItems, wanted: SearchedThing, method: SearchMethod = \"binary search\"] -> List", "where something stands in a list, found by halving or one after the other, with every look", Exact, sorting::find).cite(KNUTH)
        .cards(&[("Step by step", "SearchFilm[list, wanted, method]")])
        .ask(&["[(show|do|run|explain|simulate|visualize|visualise)] {method} for {wanted} in {list}", "[(show|do|run|explain)] {method} in {list} for {wanted}", "find {wanted} in {list} (with|by|using) [a] {method}"])
        .examples(&[("binary search for 7 in 1, 3, 5, 7, 9, 11", "{\"place\" -> 4, \"looks\" -> 3}"), ("linear search for 5 in 9, 5, 1", "{\"place\" -> 2, \"looks\" -> 2}"), ("SearchBySteps[{1, 3, 5}, 4]", "{\"place\" -> \"not in the list\", \"looks\" -> 2}")]),
    Entry::run("SearchFilm[list: SortItems, wanted: SearchedThing, method: SearchMethod = \"binary search\"] -> Any", "a search as a film", Exact, sorting::search_film).cite(KNUTH)
        .examples(&[("SearchFilm[{1, 3, 5}, 5]", "Manipulate[SearchAt[{1, 3, 5}, 5, \"binary search\", k], {{k, 0, \"look\"}, 0, 2, 1}]")]),
    Entry::run("SearchAt[list: SortItems, wanted: SearchedThing, method: SearchMethod, look: Integer] -> Drawing", "a search after so many looks; what is out is crossed", Exact, sorting::search_at).cite(KNUTH)
        .examples(&[("SearchAt[{1, 3, 5}, 5, \"binary search\", 1][[2, -1]]", "\"say\" -> \"Look 1: 3 is smaller than 5: only the right part is left\"")]),
    Entry::run("SieveFilm[last: Integer = 100] -> Any", "the sieve of Eratosthenes as a film: one prime after the other crosses out its multiples", Exact, sorting::sieve_film).cite("Euclid's definition of a prime; compared with PrimeQ in the tests of this area")
        .ask(&["[(show me|show|play|run)] [the] (sieve of eratosthenes|eratosthenes sieve|prime sieve) [(up to|to|for)] {last}", "[(show me|show|play|run)] [the] (sieve of eratosthenes|eratosthenes sieve|prime sieve)"])
        .examples(&[("sieve of eratosthenes up to 50", "Manipulate[SieveAt[50, k], {{k, 0, \"round\"}, 0, 4, 1}]"), ("SieveFilm[1000]", "refused from 4 to 200")]),
    Entry::run("SieveAt[last: Integer, round: Integer] -> Drawing", "the sieve of Eratosthenes after so many primes", Exact, sorting::sieve_at).cite("Euclid's definition of a prime; compared with PrimeQ in the tests of this area")
        .examples(&[("SieveAt[30, 3][[2, -1]]", "\"say\" -> \"Round 3: Multiples of 5 from 25 on are crossed out. What is left is prime. Not crossed out: 10 numbers\"")]),

    // ---------- random walks ----------
    Entry::run("RandomWalk[steps: Integer = 200, dimensions: Integer = 2, run: Integer = 1] -> Any", "a random walk as a film: every step goes to a side that chance picks", Exact, walk::play).cite(WALKS)
        .cards(&[("How far one gets", "WalkDistance[steps, dimensions]")])
        .ask(&["[(show me|show|play|simulate|draw|plot)] [a] random walk", "[(show me|show|play|simulate|draw|plot)] [a] random walk [(with|of|for)] {steps} steps", "[(show me|show|play|simulate|draw|plot)] [a] (1d|one dimensional|one-dimensional) random walk -> dimensions = 1", "[(show me|show|play|simulate|draw|plot)] [a] (1d|one dimensional|one-dimensional) random walk [(with|of|for)] {steps} steps -> dimensions = 1", "[(show me|show|play|simulate|draw|plot)] [a] (2d|two dimensional|two-dimensional) random walk [(with|of|for)] {steps} steps", "[(show me|show|play|simulate)] [a] (drunkard's walk|drunkards walk|2d random walk|two dimensional random walk)"])
        .examples(&[("random walk with 100 steps", "Manipulate[RandomWalkAt[t, 100, 2, run], {{t, 0, \"steps\"}, 0, 100, 1}, {{run, 1, \"run\"}, 1, 100, 1}]"), ("RandomWalk[10, 3]", "refused from 1 to 2")]),
    Entry::run("RandomWalkAt[so_far: Integer, steps: Integer, dimensions: Integer = 2, run: Integer = 1] -> Drawing", "the first steps of a random walk", Exact, walk::at).cite(WALKS)
        .examples(&[("Head[RandomWalkAt[5, 10]]", "Drawing"), ("RandomWalkAt[0, 10, 1][[2, -1]]", "\"say\" -> \"After 0 steps the walk is at 0. It began at 0\"")]),
    Entry::run("WalkDistance[steps: Integer, dimensions: Integer = 1] -> List", "how far from its beginning a random walk is on average after so many steps", Exact, walk::far).cite(WALKS)
        .ask(&["(expected|average|mean) distance (of|in|for) [a] random walk [(after|with|of)] {steps} steps", "how far does [a] random walk (get|go) (in|after) {steps} steps", "(expected|average) distance after {steps} steps of [a] random walk"])
        .examples(&[("average distance of a random walk after 4 steps", "{\"mean distance\" -> 3/2, \"root of the mean square distance\" -> 2}"), ("WalkDistance[100, 2]", "{\"root of the mean square distance\" -> 10}")]),
    Entry::run("WalkReturnChance[steps: Integer, dimensions: Integer = 1] -> Number", "the chance that a random walk is back where it began after exactly so many steps", Exact, walk::back).cite(WALKS)
        .ask(&["(probability|chance) that [a] random walk (returns|is back|is back at the start|is back at the origin|returns to the start|returns to the origin) after {steps} steps"])
        .examples(&[("probability that a random walk is back after 4 steps", "3/8"), ("WalkReturnChance[4, 2]", "9/64"), ("WalkReturnChance[5]", "0")]),
    Entry::run("WalkPlaceChance[steps: Integer, place: Integer] -> Number", "the chance that a random walk on a line stands at a place after so many steps", Exact, walk::chance).cite(WALKS)
        .ask(&["(probability|chance) that [a] random walk is at {place} after {steps} steps"])
        .examples(&[("probability that a random walk is at 2 after 4 steps", "1/4"), ("WalkPlaceChance[4, 1]", "0")]),

    // ---------- state machines ----------
    Entry::run("CanReach[machine: StateArrows, start: StateName, goal: StateName] -> Truth", "can one state be reached from another? A shortest way is shown, or a set of states that no arrow leaves", Exact, states::can).cite(MACHINES)
        .cards(&[("The machine", "StatePicture[machine, start]")])
        .ask(&["can [state] {goal} be reached from [state] {start} (in|if|with|given|when) {machine}", "is [state] {goal} reachable from [state] {start} (in|if|with|given|when) {machine}", "can [state] {start} reach [state] {goal} (in|if|with|given|when) {machine}"])
        .examples(&[("can c be reached from a in a -> b, b -> c", "True"), ("is a reachable from c if a -> b, b -> c", "False"), ("CanReach[{\"a\" -> \"b\"}, \"a\", \"z\"]", "refused no state z")]),
    Entry::run("ReachableStates[machine: StateArrows, start: StateName] -> List", "every state that can be reached from one, nearest first", Exact, states::all).cite(MACHINES)
        .ask(&["(which states can be reached|what can be reached|reachable states|states reachable) from {start} (in|if|with|given) {machine}"])
        .examples(&[("which states can be reached from b in a -> b, b -> c, c -> b, d -> a", "{\"b\", \"c\"}")]),
    Entry::run("StatePicture[machine: StateArrows, start: StateName | None = None] -> Drawing", "a state machine as circles and arrows, with everything filled that can be reached from one state", Exact, states::drawn).cite(MACHINES)
        .ask(&["[(draw|show|picture of)] [(a|the)] (state machine|state diagram|state transition diagram|automaton) [(with|of|for)] {machine}"])
        .examples(&[("state machine off -push-> on, on -push-> off", "StatePicture[{{\"off\", \"push\", \"on\"}, {\"on\", \"push\", \"off\"}}]"), ("StatePicture[{\"a\" -> \"b\"}, \"a\"][[2, -1]]", "\"say\" -> \"From a these states can be reached: a, b\"")]),
    Entry::run("StateFacts[machine: StateArrows] -> List", "how many states and arrows a machine has, and which states have no way out", Exact, states::facts).cite(MACHINES)
        .examples(&[("StateFacts[{\"a\" -> \"b\", \"b\" -> \"c\"}]", "{\"states\" -> 3, \"arrows\" -> 2, \"states without a way out\" -> {\"c\"}}")]),
    Entry::run("SmallestMachine[pattern: SignPattern] -> Drawing", "the smallest state machine that accepts just the words of a pattern", Exact, states::machine).cite(MACHINES)
        .cards(&[("As a table", "SmallestMachineTable[pattern]"), ("How many states", "SmallestMachineSize[pattern]")])
        .ask(&["[(draw|show|find)] [the] (smallest machine|smallest automaton|minimal dfa|minimal automaton|smallest dfa|minimal machine|minimal finite automaton|dfa|finite automaton) (for|of) [the] [(regex|regular expression|pattern)] {pattern}", "(regex|regular expression) {pattern} (to|as) [a] (dfa|automaton|state machine|finite automaton)"])
        .examples(&[("smallest machine for (ab)*", "SmallestMachine[\"(ab)*\"]"), ("SmallestMachine[\"(ab)*\"][[2, -1]]", "\"say\" -> \"The smallest machine for (ab)* has 2 states. It begins in 0 and ends in 0\""), ("SmallestMachine[\"(ab\"]", "SmallestMachine[\"(ab\"]")]),
    Entry::run("SmallestMachineSize[pattern: SignPattern] -> Integer", "how many states the smallest machine for a pattern has, with an arrow for every sign in every state", Exact, states::size).cite(MACHINES)
        .ask(&["how many states does the (smallest machine|minimal dfa|smallest automaton|minimal automaton|smallest dfa) for {pattern} have"])
        .examples(&[("how many states does the minimal dfa for (ab)* have", "3"), ("SmallestMachineSize[\"(a|b)*abb\"]", "4")]),
    Entry::run("SmallestMachineTable[pattern: SignPattern] -> Tabular", "the smallest machine for a pattern as a table of states and signs", Exact, states::table).cite(MACHINES)
        .examples(&[("SmallestMachineTable[\"a*\"][[1, 1, 2]]", "{0}")]),
    Entry::run("MachineFits[pattern: SignPattern, word: SignWord] -> Truth", "does a word fit a pattern? Read sign by sign by its smallest machine", Exact, states::fits).cite(MACHINES)
        .cards(&[("Step by step", "MachineFilm[pattern, word]")])
        .ask(&["does [the] machine for {pattern} accept {word}", "does [the] (automaton|dfa) for {pattern} accept {word}", "is {word} accepted by [the] (machine|automaton|dfa) for {pattern}"])
        .examples(&[("does the machine for (ab)* accept abab", "True"), ("MachineFits[\"(ab)*\", \"aba\"]", "False")]),
    Entry::run("MachineFilm[pattern: SignPattern, word: SignWord] -> Any", "a machine reading a word sign by sign, as a film", Exact, states::play).cite(MACHINES)
        .examples(&[("MachineFilm[\"(ab)*\", \"ab\"]", "Manipulate[MachineAt[\"(ab)*\", \"ab\", k], {{k, 0, \"signs read\"}, 0, 2, 1}]")]),
    Entry::run("MachineAt[pattern: SignPattern, word: SignWord, read: Integer] -> Drawing", "the state of a machine after it has read some signs", Exact, states::at).cite(MACHINES)
        .examples(&[("MachineAt[\"(ab)*\", \"ab\", 2][[2, -1]]", "\"say\" -> \"After 2 signs: state 0, the word is over, and it fits\"")]),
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
