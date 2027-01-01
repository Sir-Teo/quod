//! In how many ways: seats, teams, codes, change, paths, sharing. Then partitions, Young tableaux and rules for rows of numbers.
//!
//! Typical questions: how many ways can 5 people sit in a row if 2 must sit together | committee of 2 men and 3 women from 5 men
//! and 6 women | how many ways to make change for a dollar | how many 3 digit numbers with different digits | partitions of 10
//! into distinct parts | recurrence of 1, 3, 13, 63
//! Truth: the tests write out all small cases and count them; larger values from SymPy and from published tables
//! Traps: whether the order counts and whether something may come again is said, or both numbers are given; a sentence with a
//! word that was not understood is not answered; a rule found from the first numbers is a guess and is called so
//! Later: species, matroids, generating functions as objects, designs
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Exact, Entry};
mod money;
mod parts;
mod paths;
mod read;
mod rule;
#[cfg(test)]
mod tests;
mod ways;
mod wishes;

const ALL: &str = "all small cases are written out and counted in the tests of this area";
const SYMPY: &str = "SymPy 1.14, functions.combinatorial; all small cases are written out and counted in the tests of this area";
const HOOK: &str = "Wikipedia, Hook length formula (Frame, Robinson and Thrall, 1953), read on 27 December 2026; all shapes of up to eight boxes are filled in the tests of this area";

pub const AREA: Area = Area::new("counting", "In how many ways", &[
    // ---------- what people type ----------
    Entry::kind("WaysQuestion", "a question that begins with how many ways, or that asks how many teams, codes or handshakes there are", read::is_sentence).read(read::sentence)
        .only(read::SIGNS)
        .samples(&[("how many ways can 5 people sit in a row", "ArrangementCount[5]")]),
    Entry::kind("LetterRow", "a word whose letters are put in another order", ways::is_letters).read(ways::word).samples(&[("BANANA", "\"BANANA\""), ("level", "\"level\"")]),
    Entry::kind("GroupPicks", "how many are taken of how many, for each group: {{2, 5}, {3, 6}}", ways::is_pairs).read(ways::read_pairs).said(ways::said_pairs).samples(&[("2 out of 5 and 3 out of 6", "{{2, 5}, {3, 6}}"), ("4 out of 10", "{{4, 10}}")]),
    Entry::kind("CodePlaces", "how many places of a code have how many signs each: {{3, 26}, {3, 10}}", ways::is_pairs).read(ways::read_pairs).said(ways::said_places).samples(&[("3 places of 26 signs and 3 places of 10 signs", "{{3, 26}, {3, 10}}"), ("4 places of 10 signs", "{{4, 10}}")]),
    Entry::kind("GroupSizes", "a list of whole numbers: 3, 4 and 2", |e| ways::wholes(e).is_some_and(|v| !v.is_empty() && v.iter().all(|n| *n >= 0))).read(ways::read_sizes).said(ways::said_sizes).samples(&[("3, 4 and 2", "{3, 4, 2}"), ("5, 5", "{5, 5}")]),
    Entry::kind("FewPeople", "from how many to how many: {1, 3}", |e| ways::wholes(e).is_some_and(|v| v.len() == 2 && 0 <= v[0] && v[0] <= v[1])).read(|t| { let (a, b) = t.split_once(" to ")?; Some(quod_expr::Expr::ints(vec![read::number(a)?, read::number(b)?])) }).said(|e| { let v = ways::wholes(e).unwrap_or_default(); format!("{} to {}", v[0], v[1]) }).samples(&[("1 to 3", "{1, 3}"), ("0 to 2", "{0, 2}")]),
    Entry::kind("DigitSet", "the digits that may be used, {1, 2, 3}, or All", |e| e.is_sym("All") || ways::wholes(e).is_some_and(|v| !v.is_empty())).read(ways::read_sizes).said(ways::said_sizes).samples(&[("1, 2 and 3", "{1, 2, 3}"), ("0 and 1", "{0, 1}")]),
    Entry::kind("MayRepeat", "True, False, or Automatic if the question does not say it", ways::is_repeat).read(|t| match t { "with repetition" => Some(quod_expr::Expr::bool(true)), "without repetition" => Some(quod_expr::Expr::bool(false)), _ => None }).said(|e| if e.is_sym("False") { "without repetition" } else { "with repetition" }.into()).samples(&[("with repetition", "True"), ("without repetition", "False")]),
    Entry::kind("RestTest", "what is left when a number is divided: {2, 0} for even, {2, 1} for odd, or None", ways::is_rest).read(ways::read_rest).said(ways::said_rest).samples(&[("even", "{2, 0}"), ("odd", "{2, 1}"), ("divisible by 5", "{5, 0}")]),
    Entry::kind("EverybodyGets", "True if nobody may go away with nothing, else False", |e| e.is_sym("True") || e.is_sym("False")).read(|t| (t == "nobody without one").then(|| quod_expr::Expr::bool(true))).said(|_| "nobody without one".into()).samples(&[("nobody without one", "True")]),
    Entry::kind("CoinSet", "coins or stamps: quarters, dimes and nickels; 1, 2 and 5; or USD, EUR, GBP for all of them", money::is_coins).read(money::read_coins).said(money::said_coins).samples(&[("quarters, dimes and nickels", "{25, 10, 5}"), ("1, 2 and 5", "{1, 2, 5}")]),
    Entry::kind("PartWish", "what the parts have to be: distinct, odd, 3 parts, at most 3 parts", parts::is_wish).read(parts::read_wish).said(parts::said_wish).samples(&[("distinct parts", "\"distinct\""), ("odd parts", "\"odd\""), ("3 parts", "\"exactly\" -> 3"), ("at most 3 parts", "\"at most\" -> 3")]),
    Entry::kind("YoungShape", "rows that do not grow: 4, 2, 1", parts::is_shape).read(parts::read_shape).said(parts::said_shape).samples(&[("4, 2, 1", "{4, 2, 1}"), ("3 + 3 + 1", "{3, 3, 1}")]),
    Entry::kind("FewThings", "two to twelve different things: a, b, c", parts::is_things).read(parts::things).samples(&[("a, b and c", "{\"a\", \"b\", \"c\"}"), ("1, 2, 3, 4", "{1, 2, 3, 4}")]),
    Entry::kind("ClosedCrossings", "points of a grid: {{2, 1}, {3, 0}}", paths::is_points).samples(&[("", "{{2, 1}}"), ("", "{}")]),
    Entry::kind("StepSizes", "how many stairs a step may take: {1, 2}", paths::is_steps).read(ways::read_sizes).said(ways::said_sizes).samples(&[("1, 2", "{1, 2}"), ("1, 2 and 3", "{1, 2, 3}")]),
    Entry::kind("BeforeRules", "what has to come before what: {\"a\" -> \"b\"}", paths::is_before).read(paths::read_before).said(paths::said_before).samples(&[("a before b", "{\"a\" -> \"b\"}"), ("a before b, c before d", "{\"a\" -> \"b\", \"c\" -> \"d\"}")]),
    Entry::kind("AllAlike", "True if the things cannot be told apart, else False", |e| e.is_sym("True") || e.is_sym("False")).samples(&[("", "True"), ("", "False")]),
    Entry::kind("SomeDivisor", "divisors of which one is enough: 3 or 5", rule::is_divisors).read(|t| rule::read_divisors(t).filter(|_| !t.contains(" and "))).samples(&[("3 or 5", "{3, 5}")]),
    Entry::kind("EachDivisor", "divisors that all have to fit: 6 and 8", rule::is_divisors).read(|t| rule::read_divisors(t).filter(|_| t.contains(" and ") && !t.contains(" or "))).samples(&[("6 and 8", "{6, 8}"), ("2, 3 and 7", "{2, 3, 7}")]),
    Entry::kind("DivisorList", "one to twelve divisors: 3 or 5", rule::is_divisors).read(rule::read_divisors).samples(&[("3 or 5", "{3, 5}"), ("2, 3 and 7", "{2, 3, 7}")]),
    Entry::kind("DivisorTest", "\"any\", \"all\" or \"none\" of the divisors", rule::is_how).samples(&[("", "\"any\""), ("", "\"none\"")]),
    Entry::kind("RowOfNumbers", "the first three to sixty numbers of a row: 1, 3, 7, 15, 31", rule::is_terms).read(rule::read_terms).samples(&[("1, 3, 7, 15, 31, 63", "{1, 3, 7, 15, 31, 63}"), ("1, 3, 13, 63", "{1, 3, 13, 63}")]),
    Entry::kind("RowRule", "a rule for a row of numbers: a(n) = 2 a(n-1) + 1", rule::is_rule).read(rule::read_rule).said(rule::said_rule).samples(&[("a(n) = 2 a(n-1) + 1", "a[n] == 2 a[n - 1] + 1")]),

    // ---------- orders ----------
    Entry::run("ArrangementCount[n: Integer] -> Integer", "in how many orders different things or people can stand in a row", Exact, ways::all_orders).cite(SYMPY)
        .ask(&["(number of|how many) (arrangements|orders|orderings) of {n} (different|distinct|) (things|people|books|objects|items|cards|songs)", "in how many (orders|ways) can {n} (runners|horses|cars) finish", "how many ways can {n} people sit in a row"])
        .examples(&[("how many ways can 5 people sit in a row", "120"), ("how many ways to arrange 6 books on a shelf", "720"), ("in how many ways can 3 boys and 2 girls stand in a line", "120"), ("ArrangementCount[52]", "80658175170943878571660636856403766975289505440883277824000000000000"), ("ArrangementCount[-1]", "refused from 0 to 5000")]),
    Entry::run("OrderedChoices[n: Integer, k: Integer] -> Integer", "in how many ways some of several can be chosen if the order counts, as for posts, medals or seats", Exact, ways::some_orders).cite(SYMPY)
        .ask(&["ordered choices of {k} (from|out of) {n}", "(number of|how many) permutations of {k} (from|out of) {n}", "permutations of {n} (things|objects|items|people) taken {k} at a time"])
        .examples(&[("how many ways to choose a president, vice president and secretary from 10 people", "720"), ("how many ways can gold, silver and bronze be given to 8 runners", "336"), ("how many ways can 5 people sit on 8 chairs", "6720"), ("OrderedChoices[3, 5]", "0")]),
    Entry::run("RoundTableSeatings[n: Integer] -> Integer", "in how many ways people can sit around a round table, where only the neighbours count", Exact, ways::round_table).cite(ALL)
        .ask(&["(seatings|arrangements|circular arrangements|circular permutations) of {n} (people|persons|things|objects) (around a table|around a round table|in a circle)", "circular permutations of {n} [(objects|things|people)]"])
        .examples(&[("how many ways can 5 people sit around a round table", "24"), ("circular permutations of 6 objects", "120"), ("RoundTableSeatings[0]", "refused from 1 to 5000")]),
    Entry::run("WordArrangements[word: LetterRow] -> Integer", "in how many orders the letters of a word can stand; letters that are alike are not told apart", Exact, ways::letter_orders).cite(SYMPY)
        .ask(&["(number of|how many|) (arrangements|permutations|different arrangements|distinct arrangements|distinguishable permutations) of [the] (word|letters of|letters in|letters of the word|letters in the word) {word} [are there]", "how many (anagrams|arrangements|permutations|different anagrams) does [the word] {word} have", "how many ways to (arrange|rearrange|order) the letters (of|in) [the word] {word}"])
        .examples(&[("permutations of MISSISSIPPI", "34650"), ("arrangements of the word BANANA", "60"), ("how many ways can the letters of LEVEL be arranged", "30"), ("how many anagrams does banana have", "60")]),
    Entry::run("AlikeArrangements[sizes: GroupSizes] -> List", "in how many orders things of several colours can stand, if those of one colour are alike and if they are not", Exact, ways::alike_orders).cite(ALL)
        .ask(&["(arrangements|orders) of {sizes} things of one colour each"])
        .examples(&[("in how many ways can 3 red and 2 blue balls be arranged in a row", "{\"those of one colour are alike\" -> 10, \"all can be told apart\" -> 120}"), ("AlikeArrangements[{1, 4, 4, 2}]", "{\"those of one colour are alike\" -> 34650, \"all can be told apart\" -> 39916800}"), ("AlikeArrangements[{0}]", "refused things here")]),
    Entry::run("TogetherArrangements[n: Integer, k: Integer] -> Integer", "in how many orders some of the people in a row stand side by side", Exact, ways::together).cite(ALL)
        .ask(&["arrangements of {n} (people|things|books) with {k} (together|side by side|next to each other)"])
        .examples(&[("how many ways can 5 people sit in a row if 2 of them must sit together", "48"), ("4 boys and 3 girls sit in a row, how many ways if the girls sit together", "720"), ("TogetherArrangements[4, 5]", "refused from 1 to 4")]).laws(&["TogetherArrangements[Min[Max[n, 2], 100], 2] + ApartArrangements[Min[Max[n, 2], 100], 2] == ArrangementCount[Min[Max[n, 2], 100]]"]),
    Entry::run("ApartArrangements[n: Integer, k: Integer] -> Integer", "in how many orders no two of some people stand side by side", Exact, ways::apart).cite(ALL)
        .ask(&["arrangements of {n} (people|things|books) with no two of {k} (together|side by side|next to each other)"])
        .examples(&[("how many ways can 5 people sit in a row if 2 of them refuse to sit together", "72"), ("How many ways can 6 children stand in a line if Anna and Ben must not stand next to each other?", "480"), ("how many ways can 4 boys and 3 girls sit in a row if no two girls sit next to each other", "1440"), ("ApartArrangements[3, 3]", "0")]),
    Entry::run("NotTogetherArrangements[n: Integer, k: Integer] -> Any", "in how many orders some of the people do not stand together, in both senses of these words", Exact, ways::not_together).cite(ALL)
        .ask(&["arrangements of {n} (people|things|books) with {k} not together"])
        .examples(&[("how many ways can 4 boys and 3 girls sit in a row if the girls must not sit together", "{\"no two of them side by side\" -> 1440, \"not all of them in one block\" -> 4320}"), ("NotTogetherArrangements[5, 2]", "72")]),
    Entry::run("BlockArrangements[groups: GroupSizes] -> Integer", "in how many orders several groups stand in a row if every group stays together", Exact, ways::blocks).cite(ALL)
        .ask(&["arrangements of groups of {groups} (people|things|books) with each group together"])
        .examples(&[("how many ways to arrange 3 maths books and 2 physics books if books of the same subject stay together", "24"), ("BlockArrangements[{3, 4, 2}]", "1728"), ("in how many ways can 4 couples sit in a row with each couple together", "384"), ("BlockArrangements[{0}]", "refused list of their sizes")]),
    Entry::run("AlternatingArrangements[m: Integer, n: Integer] -> Integer", "in how many orders two groups stand in a row by turns", Exact, ways::alternating).cite(ALL)
        .ask(&["alternating arrangements of {m} and {n} (people|things)"])
        .examples(&[("how many ways can 3 boys and 3 girls sit in a row alternately", "72"), ("AlternatingArrangements[3, 2]", "12"), ("AlternatingArrangements[5, 2]", "0")]),
    Entry::run("NobodyGetsOwn[n: Integer] -> Integer", "in how many ways gifts, hats or letters can be mixed up so that nobody gets the own one (derangements)", Exact, ways::nobodys_own).cite(SYMPY)
        .ask(&["(derangements|number of derangements|how many derangements) of {n} [(things|people|objects|letters|items|elements)]", "subfactorial (of|) {n}"])
        .examples(&[("derangements of 4", "9"), ("how many ways can 5 people draw names so that nobody gets their own", "44"), ("how many ways to put 6 letters into the wrong envelopes", "265"), ("NobodyGetsOwn[1]", "0")]).laws(&["NobodyGetsOwn[Min[Abs[n], 200]] == Subfactorial[Min[Abs[n], 200]]"]),

    // ---------- with a wish ----------
    Entry::kind("LetterPlace", "a wish for letters: {\"first\", \"P\"}, {\"last\", \"P\"}, {\"together\", \"vowels\"}, {\"apart\", \"A\"} or {\"apart\", \"alike\"}", wishes::is_wish).samples(&[("", "{\"first\", \"P\"}"), ("", "{\"apart\", \"alike\"}")]),
    Entry::run("LetterWish[word: LetterRow, wish: LetterPlace] -> Integer", "in how many orders the letters of a word can stand if some stand first, last, together or apart", Exact, wishes::letter_wish).cite(ALL)
        .examples(&[("how many ways can you arrange the letters in BANANA so that no two As are next to each other", "12"), ("how many 5 letter arrangements of the word APPLE start with P", "24"), ("how many ways can the letters of BANANA be arranged if the vowels stay together", "12"), ("how many ways can you arrange the letters of MISSISSIPPI so that no two identical letters are adjacent", "2016"), ("arrangements of TENNESSEE with all the E's together", "180"), ("LetterWish[\"APPLE\", {\"first\", \"Z\"}]", "refused no Z")]).laws(&["LetterWish[StringJoin[word, \"a\"], {\"first\", \"A\"}] == LetterWish[StringJoin[word, \"a\"], {\"last\", \"A\"}]"]),
    Entry::run("CodesWithSome[places: Integer, signs: Integer, wanted: Integer] -> Integer", "how many codes have at least one sign of a sort: a digit among letters and digits", Exact, wishes::codes_with).cite(ALL)
        .examples(&[("how many passwords of 8 characters with letters and digits at least one digit", "2612282842880"), ("how many 4 digit pins contain a 7", "3439"), ("CodesWithSome[2, 3, 3]", "9"), ("CodesWithSome[2, 3, 4]", "refused from 1 to 3")]),
    Entry::run("NumbersWithDigit[digits: Integer, digit: Integer] -> Integer", "how many whole numbers with so many digits have a certain digit in them", Exact, wishes::numbers_with).cite(ALL)
        .examples(&[("how many 3 digit numbers contain the digit 7", "252"), ("NumbersWithDigit[2, 0]", "9"), ("NumbersWithDigit[1, 0]", "1"), ("NumbersWithDigit[3, 10]", "refused from 0 to 9")]),
    Entry::run("RoundTogether[n: Integer, k: Integer] -> Integer", "in how many ways people sit around a round table if some of them sit side by side", Exact, wishes::round_together).cite(ALL)
        .examples(&[("how many ways can 5 people sit around a round table if 2 must sit together", "12"), ("RoundTogether[5, 5]", "24"), ("RoundTogether[5, 6]", "refused from 1 to 5")]),
    Entry::run("RoundApart[n: Integer, k: Integer] -> Integer", "in how many ways people sit around a round table if no two of some of them are neighbours", Exact, wishes::round_apart).cite(ALL)
        .examples(&[("how many ways can 7 people sit around a round table if two refuse to sit next to each other", "480"), ("RoundApart[4, 3]", "0")]).laws(&["RoundApart[Min[Max[n, 3], 50], 2] + RoundTogether[Min[Max[n, 3], 50], 2] == RoundTableSeatings[Min[Max[n, 3], 50]]"]),
    Entry::run("ChoicesWithMust[n: Integer, k: Integer, must: Integer = 1] -> Integer", "in how many ways some of several can be chosen if certain ones have to be among them", Exact, wishes::with_must).cite(ALL)
        .examples(&[("how many ways to choose 3 people from 10 if John must be included", "36"), ("ChoicesWithMust[5, 2, 2]", "1"), ("ChoicesWithMust[5, 1, 2]", "0")]),
    Entry::run("ChoicesWithLeader[n: Integer, k: Integer] -> Integer", "in how many ways a group can be chosen in which one leads", Exact, wishes::with_leader).cite(ALL)
        .examples(&[("how many ways to choose a committee of 3 with a chairman from 10 people", "360"), ("ChoicesWithLeader[3, 3]", "3"), ("ChoicesWithLeader[2, 3]", "0")]),
    Entry::run("ChoicesNotBoth[n: Integer, k: Integer] -> Integer", "in how many ways some of several can be chosen if two of them will not be together", Exact, wishes::not_both).cite(ALL)
        .examples(&[("how many ways to choose 3 people from 10 if two of them refuse to work together", "112"), ("ChoicesNotBoth[2, 2]", "0"), ("ChoicesNotBoth[1, 1]", "refused from 2")]),
    Entry::means("MatchCount[teams: Integer, times: Integer = 1] -> Integer", "how many matches there are if every team plays every other one", "RoundRobinGames[teams, times]").cite("RoundRobinGames of the area for sport")
        .ask(&["matches of {teams} teams that meet {times} times"])
        .examples(&[("how many games if 10 teams all play each other twice", "90"), ("MatchCount[6]", "15")]),

    // ---------- choices ----------
    Entry::run("ChoiceCount[n: Integer, k: Integer] -> Integer", "in how many ways some of several can be chosen if the order does not matter, as for teams or lottery numbers", Exact, ways::choices).cite(SYMPY)
        .ask(&["(number of|how many|) combinations of {k} (from|out of|of) {n}", "(number of|how many|) combinations of {n} [(things|objects|items|people)] taken {k} at a time", "how many (teams|groups|committees) of {k} (from|out of|can be made from) {n} [(people|players|students)]"])
        .examples(&[("how many ways to choose 3 people from 10", "120"), ("how many teams of 5 can be formed from 12 players", "792"), ("combinations of 6 from 49", "13983816"), ("how many pizzas with 3 toppings can you make from 10 toppings", "120"), ("ChoiceCount[3, 5]", "0")]).laws(&["ChoiceCount[Min[Abs[n], 100], 2] == HandshakeCount[Min[Abs[n], 100]]"]),
    Entry::run("ChoicesWithRepeats[n: Integer, k: Integer] -> Integer", "in how many ways some can be chosen if the same one may be taken again and the order does not matter", Exact, ways::with_repeats).cite(SYMPY)
        .ask(&["choices of {k} from {n} with repetition", "(number of|how many|) combinations with (repetition|replacement|repeats) of {k} (from|out of|of) {n}"])
        .examples(&[("how many ways to choose 3 donuts from 5 kinds with repetition allowed", "35"), ("ChoicesWithRepeats[10, 3]", "220"), ("ChoicesWithRepeats[0, 3]", "refused from 1")]),
    Entry::run("ScoopChoices[n: Integer, k: Integer] -> List", "choices such as scoops of ice cream, once with all different and once with the same one again", Exact, ways::scoops).cite(SYMPY)
        .ask(&["choices of {k} scoops from {n} (flavours|flavors)"])
        .examples(&[("how many ways to choose 3 scoops from 10 flavours", "{\"all different\" -> 120, \"the same one may be taken again\" -> 220}"), ("3 scoops of ice cream from 5 flavours", "{\"all different\" -> 10, \"the same one may be taken again\" -> 35}"), ("ScoopChoices[2, 3]", "{\"all different\" -> 0, \"the same one may be taken again\" -> 4}")]),
    Entry::run("SubsetCount[n: Integer] -> Integer", "how many subsets a set has, the empty one and the whole one counted", Exact, ways::subsets).cite(ALL)
        .ask(&["(how many|number of) subsets [(does|has|of)] [(a|the)] [set] (with|of) {n} [(elements|things|members)] [have]"])
        .examples(&[("how many subsets does a set with 5 elements have", "32"), ("SubsetCount[0]", "1")]),
    Entry::run("GroupChoices[groups: GroupPicks] -> Integer", "in how many ways so many can be chosen from each of several groups", Exact, ways::from_groups).cite(SYMPY)
        .ask(&["choices of {groups} from each group"])
        .examples(&[("committee of 2 men and 3 women from 5 men and 6 women", "200"), ("how many ways to choose 2 red and 1 blue marbles from 4 red and 5 blue marbles", "30"), ("GroupChoices[{{2, 5}}]", "10"), ("GroupChoices[{{3, 2}}]", "0")]),
    Entry::run("ConditionedChoices[size: Integer, first: Integer, second: Integer, wanted: FewPeople] -> Integer", "in how many ways a group can be chosen from two groups if so many have to come from the first one", Exact, ways::with_condition).cite(SYMPY)
        .ask(&["choices of {size} from {first} and {second}, with {wanted} from the first group"])
        .examples(&[("how many committees of 4 from 5 men and 6 women with at least 2 women", "265"), ("how many ways to choose 3 people from 4 boys and 5 girls with at least one girl", "80"), ("how many 5 card hands have exactly 2 aces", "103776"), ("ConditionedChoices[3, 4, 5, {0, 0}]", "10")]),
    Entry::run("OneOfEach[sorts: GroupSizes] -> Integer", "how many outfits or meals there are if one of each sort is taken", Exact, ways::one_of_each).cite("the rule of the product: definition")
        .ask(&["choices of one from each of {sorts}"])
        .examples(&[("3 shirts, 4 pants and 2 hats how many outfits", "24"), ("how many meals from a menu with 3 starters, 5 mains and 2 desserts", "30"), ("OneOfEach[{3, 4}]", "12")]),
    Entry::run("EqualTeams[people: Integer, teams: Integer] -> Integer", "in how many ways people can be split into teams of the same size without names", Exact, ways::equal_teams).cite(ALL)
        .ask(&["(number of|how many) ways to split {people} people into {teams} equal (teams|groups)", "(split|divide) {people} (people|players|students|children|kids) into {teams} equal (teams|groups) how many ways", "how many ways (are there|) to (split|divide) {people} (people|players|students|children|kids) into {teams} equal (teams|groups)"])
        .examples(&[("how many ways to split 10 people into 2 teams", "126"), ("how many ways to divide 12 people into groups of 4", "5775"), ("how many ways to put 8 players into pairs", "105"), ("8 people split into 2 teams of 4", "35"), ("EqualTeams[10, 3]", "refused of the same size")]),
    Entry::run("TeamSplits[sizes: GroupSizes] -> Integer", "in how many ways people can be split into teams of given sizes", Exact, ways::teams).cite(ALL)
        .ask(&["ways to split people into teams of {sizes}"])
        .examples(&[("how many ways to split 7 people into teams of 3 and 4", "35"), ("TeamSplits[{2, 2, 3}]", "105"), ("TeamSplits[{5}]", "refused at least two teams")]),

    // ---------- codes and numbers ----------
    Entry::run("CodeCount[places: CodePlaces, repeat: MayRepeat = True] -> Integer", "how many codes, PINs or number plates there are with so many places of each sort", Exact, ways::codes).cite("the rule of the product: definition")
        .ask(&["number of codes with {places}", "number of codes {repeat} with {places}"])
        .examples(&[("how many 4 digit pins are there", "10000"), ("how many license plates with 3 letters and 3 digits", "17576000"), ("license plate 3 letters 3 digits", "17576000"), ("how many codes with 8 lowercase letters", "208827064576"), ("how many 3 letter codes without repetition", "15600"), ("CodeCount[{{2, 26}, {2, 10}}, False]", "58500")]),
    Entry::kind("CountedDigit", "one of the digits 0 to 9, several of them as they are said: 7s, sevens", |e| e.as_i64().is_some_and(|d| (0..10).contains(&d))).read(wishes::read_digit).samples(&[("7s", "7"), ("nines", "9"), ("the digit 3", "3")]),
    Entry::run("DigitOccurrences[digit: CountedDigit, last: Integer, first: Integer = 1] -> Integer", "how often a digit is written if all whole numbers from one to another are written down", Exact, wishes::digit_written).cite(ALL)
        .ask(&["how many {digit} (are|are there|appear|occur) (in|among) (the numbers|all numbers|the integers|the whole numbers|numbers) from {first} to {last}", "how many {digit} (are there|are|appear|do you write|are written) (from|between) {first} (to|and) {last}", "(how many times|how often) (does|is|do you write|will) {digit} (appear|occur|written|used|) [(in|when writing|if you write)] [(the|all|all the)] [(numbers|integers|whole numbers)] (from|between) {first} (to|and) {last}"])
        .examples(&[("how many 7s are in the numbers from 1 to 100", "20"), ("how many times does the digit 1 appear in the numbers from 1 to 999", "300"), ("DigitOccurrences[0, 100]", "11"), ("DigitOccurrences[9, 1000, 500]", "200"), ("DigitOccurrences[5, 3, 7]", "refused smaller one")]),
    Entry::run("DigitNumbers[digits: Integer, from: DigitSet = All, repeat: MayRepeat = Automatic, test: RestTest = None] -> Any", "how many whole numbers have so many digits, made of some digits, with or without one of them coming again", Exact, ways::numbers_of_digits).cite(ALL)
        .ask(&["how many {digits} digit numbers are there", "{digits} digit numbers {repeat}", "{digits} digit numbers of the digits {from}", "{digits} digit numbers of the digits {from} {repeat}", "{digits} digit numbers that are {test}", "{digits} digit numbers {repeat} that are {test}", "{digits} digit numbers of the digits {from} {repeat} that are {test}", "{digits} digit numbers of the digits {from} that are {test}"])
        .examples(&[("how many 3 digit numbers with different digits", "648"), ("how many 4 digit numbers are there", "9000"), ("how many 3 digit numbers can be formed from the digits 1, 2, 3, 4, 5 without repetition", "60"), ("how many 3 digit numbers can be made with the digits 1, 2, 3", "{\"digits may be used again\" -> 27, \"every digit at most once\" -> 6}"), ("how many even 3 digit numbers with different digits", "328"), ("DigitNumbers[2, {1, 1}]", "refused stands twice")]),

    // ---------- pairs, sharing, being sure ----------
    Entry::run("HandshakeCount[people: Integer] -> Integer", "how many handshakes there are if everybody shakes hands with everybody else", Exact, ways::handshakes).cite(ALL)
        .ask(&["handshakes (for|between|among|with|of) {people} [(people|persons|guests)]", "handshake problem (for|with) {people} [people]"])
        .examples(&[("10 people shake hands with each other, how many handshakes", "45"), ("how many handshakes if 6 people all shake hands", "15"), ("8 friends clink glasses, how many clinks", "28"), ("HandshakeCount[1]", "0")]),
    Entry::run("HandshakePeople[handshakes: Integer] -> Integer", "how many people there were if everybody shook hands with everybody else", Exact, ways::handshake_people).cite(ALL)
        .ask(&["how many people make {handshakes} handshakes"])
        .examples(&[("28 handshakes at a party, how many people were there", "8"), ("HandshakePeople[66]", "12"), ("HandshakePeople[20]", "refused is not possible")]),
    Entry::run("ShareAlike[things: Integer, people: Integer, least: Integer = 0] -> Integer", "in how many ways things that are all alike can be shared, where only how many everybody gets counts", Exact, ways::share_alike).cite(ALL)
        .ask(&["ways to share {things} identical things among {people} people [with at least {least} each]"])
        .examples(&[("how many ways to give 10 identical candies to 3 children", "66"), ("how many ways to put 10 identical balls into 3 boxes with at least one each", "36"), ("ShareAlike[10, 3, 2]", "15"), ("ShareAlike[2, 3, 1]", "0")]),
    Entry::run("ShareDifferent[things: Integer, people: Integer, everybody: EverybodyGets = False] -> Integer", "in how many ways different things can be given to people, also so that everybody gets something", Exact, ways::share_different).cite(ALL)
        .ask(&["ways to give {things} different things to {people} people", "ways to give {things} different things to {people} people and {everybody}"])
        .examples(&[("how many ways to give 5 different gifts to 3 children", "243"), ("ShareDifferent[5, 3, True]", "150"), ("ShareDifferent[2, 3, True]", "0")]),
    Entry::run("SameBoxes[things: Integer, boxes: Integer, alike: AllAlike = False, filled: EverybodyGets = False] -> Integer", "in how many ways things, all alike or all different, can be put into boxes that nobody can tell apart", Exact, ways::same_boxes).cite(ALL)
        .examples(&[("how many ways to put 5 distinct balls into 3 identical boxes", "41"), ("how many ways to put 8 identical balls into 4 identical boxes", "15"), ("SameBoxes[5, 3, False, True]", "25"), ("SameBoxes[8, 4, True, True]", "5")]),
    Entry::run("ShareWays[things: Integer, people: Integer, everybody: EverybodyGets = False] -> List", "sharing out things if nobody said whether they are alike: both numbers", Exact, ways::share_either).cite(ALL)
        .ask(&["ways to share {things} things among {people} people", "ways to share {things} things among {people} people and {everybody}"])
        .examples(&[("how many ways to give 10 candies to 3 children", "{\"the things are all alike\" -> 66, \"the things are all different\" -> 59049}"), ("ShareWays[4, 2, True]", "{\"the things are all alike\" -> 3, \"the things are all different\" -> 14}")]),
    Entry::run("DrawsToBeSure[colours: Integer, wanted: Integer = 2] -> Integer", "how many socks or balls have to be drawn in the dark until so many of one colour are certain", Exact, ways::to_be_sure).cite(ALL)
        .ask(&["draws to be sure of {wanted} of one of {colours} (colours|colors)"])
        .examples(&[("how many socks of 4 colours do I need to be sure of a pair", "5"), ("how many people do you need so that two share a birthday month", "13"), ("DrawsToBeSure[3, 4]", "10"), ("DrawsToBeSure[1, 1]", "1")]),
    Entry::run("DivisibleCount[last: Integer, by: SomeDivisor, how: DivisorTest = \"any\", but: List = {}, first: Integer = 1] -> Integer", "how many whole numbers up to a limit are divisible by one of several numbers, by all or by none", Exact, rule::divisible_count).cite(ALL)
        .ask(&["how many [(whole|natural|)] [(numbers|integers)] (up to|from 1 to|between 1 and|below or equal to) {last} [(are|is)] divisible by {by}", "numbers (up to|from 1 to) {last} [that are] divisible by {by}"])
        .examples(&[("how many numbers up to 100 are divisible by 3 or 5", "47"), ("DivisibleCount[100, {3}, \"any\", {5}]", "27"), ("DivisibleCount[100, {7}, \"any\", {}, 50]", "7")]),

    Entry::means("DivisibleByNone[last: Integer, by: DivisorList] -> Integer", "how many whole numbers up to a limit are divisible by none of some numbers", "DivisibleCount[last, by, \"none\"]").cite(ALL)
        .ask(&["how many [(whole|natural)] [(numbers|integers)] (up to|from 1 to|between 1 and) {last} [(are|is)] (not divisible by|divisible by neither|neither divisible by|not divisible by either|divisible by none of) {by}"])
        .examples(&[("how many numbers from 1 to 100 are divisible by neither 3 nor 5", "53")]),
    Entry::means("DivisibleByAll[last: Integer, by: EachDivisor] -> Integer", "how many whole numbers up to a limit are divisible by several numbers at once", "DivisibleCount[last, by, \"all\"]").cite(ALL)
        .ask(&["how many [(whole|natural)] [(numbers|integers)] (up to|from 1 to|between 1 and) {last} [(are|is)] divisible by [(both|all of)] {by}"])
        .examples(&[("how many numbers up to 1000 are divisible by both 4 and 6", "83"), ("how many numbers from 1 to 100 are divisible by 6 and 8", "4")]),

    // ---------- money ----------
    Entry::run("ChangeWays[amount: Integer, coins: CoinSet] -> Integer", "in how many ways an amount can be made of coins; which coin is laid down first does not matter", Exact, money::ways).cite(ALL)
        .ask(&["ways to (make|pay|change) {amount} (with|using|from) {coins}"])
        .cards(&[("All of them", "ChangeTable[amount, coins]")])
        .examples(&[("how many ways to make change for a dollar", "292"), ("how many ways to make 50 cents with quarters, dimes and nickels", "10"), ("how many ways to make 2 pounds", "73682"), ("how many ways to make 25 cents", "13"), ("how many ways to make change for a quarter", "12"), ("how many ways to make 10 with 1, 2 and 5", "10"), ("ChangeWays[3, {2}]", "0")]),
    Entry::run("ChangeTable[amount: Integer, coins: CoinSet] -> Tabular", "all ways to make an amount of coins, one in each row", Exact, money::table).cite(ALL)
        .ask(&["table of ways to (make|pay|change) {amount} (with|using|from) {coins}"])
        .examples(&[("ChangeTable[10, {5, 1}]", "Tabular[{\"of 5\" -> {2, 1, 0}, \"of 1\" -> {0, 5, 10}}]"), ("ChangeTable[100, \"EUR\"]", "refused too many"), ("ChangeTable[3, {2}]", "refused no way")]),
    Entry::run("FrobeniusSolve[numbers: GroupSizes, sum: Integer] -> List", "all ways to write a sum with given numbers: how many of each", Exact, money::solve).cite(ALL)
        .ask(&["ways to write {sum} with [the numbers] {numbers}"])
        .examples(&[("FrobeniusSolve[{6, 9, 20}, 38]", "{{0, 2, 1}, {3, 0, 1}}"), ("FrobeniusSolve[{0}, 5]", "refused above 0")]),

    // ---------- paths ----------
    Entry::run("GridPaths[right: Integer, up: Integer, closed: ClosedCrossings = {}] -> Integer", "how many shortest ways lead through a grid, also past closed points", Exact, paths::grid_paths).cite(ALL)
        .cards(&[("Every crossing", "GridPathsPicture[right, up, closed]")])
        .ask(&["(number of|how many) lattice paths [(with|of)] {right} [steps] right and {up} [steps] up"])
        .examples(&[("how many paths from (0,0) to (4,3)", "35"), ("how many paths from (0,0) to (4,4) avoiding (2,2)", "34"), ("GridPaths[20, 20]", "137846528820"), ("GridPaths[2, 2, {{5, 5}}]", "refused not in this grid")]),
    Entry::run("GridWays[across: Integer, up: Integer] -> List", "shortest ways over a board of squares, along the lines and from square to square", Exact, paths::grid_either).cite(ALL)
        .ask(&["shortest ways through a {across} by {up} (grid|board)"])
        .cards(&[("Along the lines", "GridPathsPicture[across, up]")])
        .examples(&[("how many paths in a 5 by 3 grid", "{\"along the lines, around the squares\" -> 56, \"from square to square\" -> 15}"), ("GridWays[1, 1]", "{\"along the lines, around the squares\" -> 2, \"from square to square\" -> 1}")]),
    Entry::run("GridPathsThrough[right: Integer, up: Integer, point: GroupSizes] -> Integer", "how many shortest ways through a grid go by one point", Exact, paths::grid_through).cite(ALL)
        .ask(&["lattice paths with {right} right and {up} up through {point}"])
        .examples(&[("how many paths from (0,0) to (4,4) through (2,2)", "36"), ("GridPathsThrough[4, 3, {5, 1}]", "refused lie in the grid")]),
    Entry::run("GridPathsPicture[right: Integer, up: Integer, closed: ClosedCrossings = {}] -> Drawing", "a grid with the number of ways to every crossing; the far corner can be pulled", Exact, paths::grid_picture).cite(ALL)
        .examples(&[("Head[GridPathsPicture[4, 3]]", "Drawing"), ("GridPathsPicture[1, 1][[1, 6]]", "{\"text\", {0.08, 0.22}, \"1\", \"ink\", 1}"), ("GridPathsPicture[1, 1][[1, 9]]", "{\"text\", {1.08, 1.22}, \"2\", \"ink\", 1}"), ("GridPathsPicture[2, 1][[1, -1]]", "{\"text\", {2.08, 1.22}, \"3\", \"ink\", 1}"), ("GridPathsPicture[2, 1][[2, -1, 2, 2]]", "{\"w\" -> 2, \"h\" -> 1, \"n\" -> 3}"), ("GridPathsPicture[30, 3]", "refused from 1 to 12")]),
    Entry::run("DiagonalPaths[n: Integer] -> Integer", "how many ways through a square grid never cross the diagonal (Catalan numbers)", Exact, paths::below_diagonal).cite(ALL)
        .ask(&["(how many|number of) (paths|dyck paths) in (a|an) {n} by {n} grid (stay below|do not cross|that do not cross|that stay below) the diagonal", "(how many|number of) dyck paths of (order|semilength) {n}"])
        .examples(&[("how many dyck paths of order 4", "14"), ("DiagonalPaths[3]", "5")]).laws(&["DiagonalPaths[Min[Abs[n], 100]] == CatalanNumber[Min[Abs[n], 100]]"]),
    Entry::run("StairWays[stairs: Integer, steps: StepSizes = {1, 2}] -> Integer", "in how many ways a staircase can be climbed with steps of different sizes", Exact, paths::stairs).cite(ALL)
        .ask(&["ways to climb {stairs} stairs with steps of {steps}"])
        .examples(&[("how many ways to climb 10 stairs taking 1 or 2 steps", "89"), ("StairWays[4, {1, 2, 3}]", "7"), ("StairWays[3, {2}]", "0")]),
    Entry::run("DominoTilings[rows: Integer, columns: Integer] -> Integer", "in how many ways dominoes can cover a board", Exact, paths::dominoes).cite("Wikipedia, Domino tiling, read on 27 December 2026: the formula of Kasteleyn (1961), with which the tests of this area compare")
        .ask(&["domino tilings of a {rows} by {columns} board"])
        .examples(&[("how many ways to tile a 2 by 10 board with dominoes", "89"), ("DominoTilings[8, 8]", "12988816"), ("DominoTilings[3, 3]", "0"), ("DominoTilings[20, 20]", "refused at most 14")]),
    Entry::run("TaskOrders[tasks: FewThings, before: BeforeRules] -> Integer", "in how many orders tasks can be done if some have to come before others", Exact, paths::task_orders).cite(ALL)
        .ask(&["orders of the tasks {tasks} with {before}"])
        .examples(&[("in how many orders can a, b, c, d be done if a is before b and c before d", "6"), ("TaskOrders[{1, 2, 3}, {1 -> 2, 2 -> 1}]", "0"), ("TaskOrders[{1, 2}, {1 -> 5}]", "refused not among the tasks")]),

    // ---------- partitions, tableaux, brackets ----------
    Entry::run("PartitionsWhere[n: Integer, wish: PartWish = \"any\"] -> List", "a whole number as a sum in all ways, with a wish for the parts: all different, odd, or how many", Exact, parts::partition_list).cite(SYMPY)
        .cards(&[("How many", "PartitionsWhereCount[n, wish]")])
        .ask(&["(all|list the|) partitions of {n} (into|with|in) {wish}"])
        .examples(&[("partitions of 10 into distinct parts", "{{10}, {9, 1}, {8, 2}, {7, 3}, {7, 2, 1}, {6, 4}, {6, 3, 1}, {5, 4, 1}, {5, 3, 2}, {4, 3, 2, 1}}"), ("partitions of 6 into 3 parts", "{{4, 1, 1}, {3, 2, 1}, {2, 2, 2}}"), ("PartitionsWhere[5, \"odd\"]", "{{5}, {3, 1, 1}, {1, 1, 1, 1, 1}}"), ("PartitionsWhere[100]", "refused too many")]).laws(&["Length[PartitionsWhere[Min[Abs[n], 12], wish]] == PartitionsWhereCount[Min[Abs[n], 12], wish]"]),
    Entry::run("PartitionsWhereCount[n: Integer, wish: PartWish = \"any\"] -> Integer", "in how many ways a whole number is a sum, with a wish for the parts", Exact, parts::partition_count).cite(SYMPY)
        .ask(&["(how many|number of) partitions [(of|does)] {n} [(have|has)] (into|with|in) {wish}"])
        .examples(&[("how many partitions of 100 into distinct parts", "444793"), ("number of partitions of 10 into at most 3 parts", "14"), ("PartitionsWhereCount[100]", "190569292"), ("PartitionsWhereCount[10, \"largest\" -> 4]", "23")]).laws(&["PartitionsWhereCount[Min[Abs[n], 200], \"odd\"] == PartitionsWhereCount[Min[Abs[n], 200], \"distinct\"]"]),
    Entry::run("WaysAsSum[n: Integer] -> List", "in how many ways a number is a sum of whole numbers, with and without the order", Exact, parts::sums).cite(SYMPY)
        .ask(&["how many ways (to|can you|are there to) write {n} as a sum [(of positive integers|of whole numbers|of natural numbers|of positive whole numbers)]", "how many ways can {n} be written as a sum [(of positive integers|of whole numbers|of natural numbers)]"])
        .examples(&[("how many ways to write 5 as a sum", "{\"the order does not matter\" -> 7, \"the order matters\" -> 16}"), ("WaysAsSum[0]", "refused from 1 to 2000")]),
    Entry::run("CompositionList[n: Integer] -> List", "a whole number as a sum in all ways where the order counts", Exact, parts::compositions).cite(ALL)
        .ask(&["(all|) compositions of {n}"])
        .examples(&[("compositions of 3", "{{3}, {2, 1}, {1, 2}, {1, 1, 1}}"), ("CompositionList[30]", "refused too many")]),
    Entry::run("SetPartitions[things: FewThings] -> List", "all ways to put a few things into heaps", Exact, parts::heaps).cite(ALL)
        .ask(&["(all ways to|ways to|show all ways to) (split|divide|put) {things} into (groups|heaps|any groups)", "(set partitions|all set partitions|partitions of the set) (of|) {things}"])
        .examples(&[("all ways to split a, b, c into groups", "{{{\"a\", \"b\", \"c\"}}, {{\"a\", \"b\"}, {\"c\"}}, {{\"a\", \"c\"}, {\"b\"}}, {{\"a\"}, {\"b\", \"c\"}}, {{\"a\"}, {\"b\"}, {\"c\"}}}"), ("Length[SetPartitions[{1, 2, 3, 4, 5}]]", "52")]),
    Entry::run("BracketWays[pairs: Integer] -> List", "all ways to write so many pairs of brackets that fit", Exact, parts::brackets).cite(ALL)
        .ask(&["(all|) (ways to write|ways to place|ways to arrange|valid|balanced|correct) {pairs} pairs of (brackets|parentheses)", "(balanced|valid|correct) (brackets|parentheses) with {pairs} pairs", "generate (parentheses|brackets) for {pairs} [pairs]"])
        .examples(&[("all ways to write 3 pairs of brackets", "{\"((()))\", \"(()())\", \"(())()\", \"()(())\", \"()()()\"}"), ("BracketWays[20]", "refused too many")]),
    Entry::known("CatalanNumber[n: Integer] -> Integer", "how many ways there are to write n pairs of brackets, to cut a polygon into triangles, or to go under a diagonal").cite(ALL)
        .ask(&["catalan number [(of|for)] {n}", "(how many|number of) ways to cut a polygon into {n} triangles"])
        .examples(&[("catalan number 5", "42"), ("CatalanNumber[0]", "1")]),
    Entry::means("FirstCatalanNumbers[count: Integer = 10] -> List", "the first Catalan numbers: 1, 1, 2, 5, 14", "Table[CatalanNumber[k], {k, 0, count - 1}]").valid(&["count >= 1", "count <= 1000"]).cite(ALL)
        .ask(&["[(list of|the|first)] catalan numbers", "[the] first {count} catalan numbers"])
        .examples(&[("catalan numbers", "{1, 1, 2, 5, 14, 42, 132, 429, 1430, 4862}"), ("first 4 catalan numbers", "{1, 1, 2, 5}"), ("FirstCatalanNumbers[0]", "refused")]),
    Entry::run("YoungTableauCount[shape: YoungShape] -> Integer", "in how many ways the numbers 1, 2, 3 ... fill the boxes of a shape so that rows and columns grow", Exact, parts::tableau_count).cite(HOOK)
        .cards(&[("Hook lengths", "HookLengthPicture[shape]"), ("All of them", "YoungTableaux[shape]")])
        .ask(&["(number of|how many|) (young tableaux|standard young tableaux|standard tableaux|tableaux) (of|with) [the] (shape|form) {shape}"])
        .examples(&[("young tableaux of shape 4, 2, 1", "35"), ("YoungTableauCount[{3, 3, 3}]", "42"), ("YoungTableauCount[{1, 2}]", "refused do not grow")]),
    Entry::run("YoungTableaux[shape: YoungShape] -> List", "all these fillings, row by row", Exact, parts::tableaux).cite(HOOK)
        .ask(&["(list|show) all (young tableaux|standard young tableaux|standard tableaux) of shape {shape}"])
        .examples(&[("list all young tableaux of shape 2, 2", "{{{1, 2}, {3, 4}}, {{1, 3}, {2, 4}}}"), ("Length[YoungTableaux[{3, 2, 1}]]", "16"), ("YoungTableaux[{6, 6, 6}]", "refused too many")]),
    Entry::run("SemistandardCount[shape: YoungShape, largest: Integer] -> Integer", "in how many ways numbers up to a limit fill a shape if they may come again to the right but not downwards", Exact, parts::semistandard).cite(ALL)
        .ask(&["(number of|how many) semistandard [young] tableaux of shape {shape} (with|up to|and) [(entries up to|numbers up to)] {largest}"])
        .examples(&[("how many semistandard tableaux of shape 2, 1 with numbers up to 3", "8"), ("SemistandardCount[{1, 1, 1}, 2]", "0")]),
    Entry::run("HookLengths[shape: YoungShape] -> List", "for every box of a shape how many boxes lie to its right and below it, itself counted", Exact, parts::hook_lengths).cite(HOOK)
        .ask(&["hook lengths (of|for) [(the shape|shape|the partition)] {shape}"])
        .examples(&[("hook lengths of 4, 2, 1", "{{6, 4, 2, 1}, {3, 1}, {1}}")]),
    Entry::run("HookLengthPicture[shape: YoungShape] -> Drawing", "the boxes of a shape with their hook lengths", Exact, parts::hook_picture).cite(HOOK)
        .examples(&[("Head[HookLengthPicture[{4, 2, 1}]]", "Drawing"), ("HookLengthPicture[{1, 1}][[1, -1]]", "{\"text\", {0.5, -1.5}, \"1\", \"ink\", 0}"), ("HookLengthPicture[{2, 1}][[1, 2]]", "{\"text\", {0.5, -0.5}, \"3\", \"ink\", 0}"), ("HookLengthPicture[{2, 1}][[2, -1, 2, 2]]", "{\"v\" -> \"2 and 1\", \"h\" -> \"3 and 1; 1\"}"), ("HookLengthPicture[{40}]", "refused at most 30")]),
    Entry::run("FerrersPicture[shape: YoungShape] -> Drawing", "a partition as rows of dots; read down the columns it is the conjugate one", Exact, parts::dots).cite(ALL)
        .cards(&[("Read down the columns", "ConjugatePartition[shape]")])
        .ask(&["[(draw|show)] [(the|a)] (ferrers diagram|ferrers graph|young diagram|young's diagram) (of|for) [the partition] {shape}"])
        .examples(&[("ferrers diagram of 5, 3, 1", "FerrersPicture[{5, 3, 1}]"), ("FerrersPicture[{1, 1}][[1, -1, 2]]", "{0.5, -1.5}"), ("FerrersPicture[{40}]", "refused at most 30")]),
    Entry::run("ConjugatePartition[shape: YoungShape] -> List", "a partition with rows and columns of its dots exchanged", Exact, parts::conjugate).cite(ALL)
        .ask(&["(conjugate partition|conjugate|conjugate of the partition|transpose of the partition) (of|) {shape}"])
        .examples(&[("conjugate partition of 5, 3, 1", "{3, 2, 2, 1, 1}")]).laws(&["ConjugatePartition[ConjugatePartition[shape]] == shape"]),

    // ---------- rules for rows of numbers ----------
    Entry::run("GuessRecurrence[numbers: RowOfNumbers, first: Integer = 0] -> Any", "a rule by which each number follows from those before it, guessed from the first ones", Exact, rule::find).cite("the numbers themselves: at least two that were not needed to find the rule have to agree with it")
        .cards(&[("The next numbers would be", "NextByRecurrence[numbers, 3]")])
        .ask(&["(recurrence|recurrence relation|recursion|recursive formula|recursive rule|recursive definition) (of|for|from) {numbers}", "(find|guess|what is) [(the|a)] (recurrence|recurrence relation|recursion|recursive formula|recursive rule) (of|for|from) {numbers}"])
        .examples(&[("recurrence of 1, 3, 7, 15, 31, 63", "a[n] == 1 + 2 a[n - 1]"), ("GuessRecurrence[{1, 3, 13, 63}][[1]]", "n a[n]"), ("GuessRecurrence[{1, 2, 6, 24, 120, 720, 5040}]", "a[n] == (1 + n) a[n - 1]"), ("recurrence of 1, 8, 3, 2, 9", "refused No simple rule")]),
    Entry::run("NextByRecurrence[numbers: RowOfNumbers, count: Integer = 3] -> List", "how a row of numbers goes on by the rule that was guessed", Exact, rule::next).cite("the numbers themselves: at least two that were not needed to find the rule have to agree with it")
        .examples(&[("NextByRecurrence[{1, 3, 7, 15, 31, 63}]", "{127, 255, 511}"), ("NextByRecurrence[{1, 3, 13, 63}, 2]", "{321, 1683}"), ("NextByRecurrence[{1, 8, 3, 2, 9}]", "refused No simple rule")]),
    Entry::run("RecurrenceHolds[formula: Formula, rule: RowRule] -> Truth", "does a formula follow a rule for every n? It is put in and proved, or a number shows that it does not", Exact, rule::holds).proof(&[("", "If[#, RecurrenceProof[formula, rule]]")]).cite("the formula is put into the rule")
        .ask(&["(does|do) [a(n) =] {formula} (satisfy|satisfies|fulfil|fulfill|solve) [the (recurrence|rule|recursion)] {rule}", "(prove|show|check|verify) that [a(n) =] {formula} (satisfies|solves|fulfils) [the (recurrence|rule|recursion)] {rule}"])
        .examples(&[("does 2^n - 1 satisfy a(n) = 2 a(n-1) + 1", "True"), ("does n^2 satisfy a(n) = 2 a(n-1)", "False"), ("RecurrenceHolds[n^2, a[n] == 2 a[n - 1] - a[n - 2] + 2]", "True"), ("RecurrenceHolds[n!, a[n] == n a[n - 1]]", "True")]),
    Entry::run("RecurrenceProof[formula: Formula, rule: RowRule] -> Any", "a proof file that a formula follows a rule for every n", Exact, rule::proof).cite("the formula is put into the rule; the identity is proved by the area proofs")
        .ask(&["(proof|certificate|proof file) that [a(n) =] {formula} (satisfies|solves|fulfils) [the (recurrence|rule|recursion)] {rule}"])
        .examples(&[("StringTake[Last[RecurrenceProof[n^2, a[n] == 2 a[n - 1] - a[n - 2] + 2]], 12]", "\"quod proof 1\""), ("RecurrenceProof[n^2, a[n] == 2 a[n - 1]]", "refused false"), ("StringTake[Last[RecurrenceProof[2^n - 1, a[n] == 2 a[n - 1] + 1]], 12]", "\"quod proof 1\""), ("RecurrenceProof[2^n, a[n] == 2 a[n - 1] + 1]", "refused false")]),

    // ---------- steps ----------
    Entry::rule("EveryPlaceInTurn", "fill the places one after the other, with one choice fewer each time", "places", "count").hint("How many can stand in the first place, and how many are left for the second?"),
    Entry::rule("OrderIgnored", "divide by the orders of what was chosen, because they all count once", "ordered", "count").hint("How often was the same choice counted, each time in another order?"),
    Entry::rule("FixOne", "let one person sit down anywhere, and order the others", "others", "count").hint("Turning the table changes nothing. What if the first one just sits down?"),
    Entry::rule("AlikeOnes", "divide by the orders of what looks alike", "orders", "count").hint("What happens if two equal letters change places?"),
    Entry::rule("OneBlock", "those who stay together count as one", "blocks", "count").hint("Tie them together. How many things are in the row then?"),
    Entry::rule("InsideTheBlock", "the orders inside of the block", "inside", "count").hint("They are tied together, but they can still change places."),
    Entry::rule("OthersFirst", "put the others in a row first", "others", "count").hint("Begin with those who do not mind."),
    Entry::rule("IntoTheGaps", "put each of them into a gap of its own", "gaps", "count").hint("How many gaps are there between the others and at the ends?"),
    Entry::rule("MultiplyChoices", "multiply, because every choice goes with every other", "choices", "product").hint("For each of the first choices, how many second ones are there?"),
    Entry::rule("NextFromTwo", "the number for n from the two before it", "before", "count").hint("Whom does the first person's gift go to, and does that one give back?"),
    Entry::rule("EachGroup", "choose from each group by itself", "group", "count").hint("Forget the other group for a moment."),
    Entry::rule("EachCase", "one case that is allowed", "case_", "count").hint("Which numbers from the first group are allowed?"),
    Entry::rule("AddCases", "add the cases, because no two of them happen together", "cases", "count").hint("Either this or that: plus or times?"),
    Entry::rule("NoNames", "divide by the orders of the teams, because they have no names", "named", "count").hint("If team 1 and team 2 change their names, is anything different?"),
    Entry::rule("EveryPairOnce", "each meets all the others, and every pair was counted twice", "pairs", "count").hint("When A shakes hands with B, for whom does it count?"),
    Entry::rule("GiveFirst", "give everybody the least first, and share the rest", "things", "rest").hint("What everybody gets in any case needs no choice."),
    Entry::rule("Dividers", "lay the things in a row and put dividers between them", "row", "count").hint("How many dividers cut a row into three parts?"),
    Entry::rule("HeapsFirst", "make the heaps first", "heaps", "count").hint("Which things stay together?"),
    Entry::rule("WorstLuck", "with the worst luck there is one too few of every colour", "unlucky", "count").hint("How long can it go wrong?"),
    Entry::rule("OneMore", "one more, whatever its colour", "count", "sure").hint("Which colour could the next one have?"),
    Entry::rule("CountEach", "count for each divisor and add", "each", "count").hint("Every third number is divisible by 3. How many are that?"),
    Entry::rule("TakeTwice", "take away once what was counted twice", "both", "count").hint("Was 15 counted once or twice?"),
    Entry::rule("TheOthers", "all without these", "all", "count").hint("How many are left?"),
    Entry::rule("OneMoreCoin", "allow one more sort of coin", "coins", "count").hint("Begin with the smallest coin alone."),
    Entry::rule("ChooseTheSteps", "choose which of the steps go to the right", "steps", "count").hint("Every way has the same number of steps. What tells two ways apart?"),
    Entry::rule("EachPart", "the ways up to the point, and those behind it", "part_", "count").hint("Cut the way in two at the point."),
    Entry::rule("OnePartOf", "of these only a part stays on its side", "all", "count").hint("Mirror the ways that cross the diagonal."),
    Entry::rule("LastStep", "look at the last step: from where can one get to the top?", "before", "count").hint("On which stair did you stand just before the top?"),
    Entry::rule("HookFormula", "the hook formula", "hooks", "count").hint("Write into every box how many boxes its hook has."),
    Entry::rule("PutFormulaIn", "put the formula into the rule", "rule", "both").hint("Write the formula wherever a(n) and a(n-1) stand."),

    // ---------- not there yet ----------
    Entry::planned("HasseDiagram[order: Words] -> Drawing", "A picture of an order in which some things come before others is not there yet. How many orders fit can be asked: in how many orders can a, b, c be done if a is before b").ask(&["hasse diagram (of|for) {order}"]),
    Entry::planned("BlockDesign[points: Integer, size: Integer, times: Integer] -> List", "Block designs are not there yet. A plan in which every team plays every other one is: round robin schedule for 6 teams").ask(&["block design [(with|of|for)] {points}, {size}, {times}", "steiner system {times}, {size}, {points}"]),
    Entry::planned("MatroidRank[sets: List] -> Integer", "Matroids are not there yet. The rank of a matrix is: rank of {{1, 2}, {2, 4}}"),
    Entry::planned("CountingSeries[what: Words] -> Any", "Generating functions as things to count with are not there yet. A coefficient can be asked for: ways to make 10 with 1, 2 and 5 is that of x^10 in 1/((1 - x)(1 - x^2)(1 - x^5))"),
]);
