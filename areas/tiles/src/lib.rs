//! Pictures for the first school years that can be pulled: number line, fractions, frames of ten, blocks, rows and columns, a
//! scale for equations, tiles for algebra, a clock, coins, and the written methods step by step.
//!
//! Typical questions: 3/4 as a bar | 3 + 5 on a number line | 27 + 35 with blocks | long division 845 : 6 | half past four on a
//! clock | balance scale x + 3 = 7 | area model 23 x 47 | ten frame 8 | 67 cents in coins | array 3 x 4
//! Truth: the tests go through all small cases and count what is drawn; the written methods against plain arithmetic; forms of
//! long division from Wikipedia, coins from 31 U.S. Code 5112, the European Central Bank and the Bank of England
//! Traps: 2/4 is another picture than 1/2; a clock with hands does not know noon; countries write a division in different ways;
//! colour alone must say nothing; a place that is pulled has to be large enough for a finger
//! Later: thermometer and ruler, symmetry with a mirror line, sorting in rings, pictures for ratios
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Exact, Entry};
mod count;
mod kit;
mod line;
mod parts;
mod sense;
#[cfg(test)]
mod tests;
mod written;

const OWN: &str = "every small case is counted in the tests of this area";
const DIVISION: &str = "forms from Wikipedia, Long division, read on 26 December 2026; the digits against plain division";

pub const AREA: Area = Area::new("tiles", "Pictures for school", &[
    // ---------- what people type ----------
    Entry::kind("LineNumbers", "numbers for a line: 3, 1/2, -2", line::is_numbers).read(line::read_numbers).said(line::said_numbers).samples(&[("3/4", "{3/4}"), ("3, 5 and 7", "{3, 5, 7}"), ("-2", "{-2}")]),
    Entry::kind("LineEnd", "where a line ends: a whole number, or Automatic", |e| e.is_sym("Automatic") || e.as_i64().is_some()).read(|t| t.trim().replace('−', "-").parse::<i64>().ok().map(quod_expr::Expr::from)).samples(&[("10", "10"), ("-5", "-5")]),
    Entry::kind("LineJumps", "a sum for a number line: 3 + 5, 9 - 4, 4 x 3", line::is_jumps).read(line::read_jumps).said(|e| kit::whole(e).map_or(e.to_string(), line::jump_text)).samples(&[("3 + 5", "{3, 5, 1}"), ("9 - 4", "{9, -4, 1}"), ("4 x 3", "{0, 3, 4}")]),
    Entry::kind("PartFraction", "a fraction as it is written: 3/4, two thirds, 1 1/2", parts::is_fraction).read(parts::fraction).said(parts::said).samples(&[("3/4", "{3, 4}"), ("two thirds", "{2, 3}"), ("1 1/2", "{3, 2}")]),
    Entry::kind("PartFractions", "two to five fractions: 2/3 and 3/5", parts::are_fractions).read(parts::fractions).said(parts::said_all).samples(&[("2/3 and 3/5", "{{2, 3}, {3, 5}}")]),
    Entry::kind("CounterNumbers", "a number of counters, or two: 8, 8 + 5", count::is_counters).read(count::counters).samples(&[("8", "{8}"), ("8 + 5", "{8, 5}")]),
    Entry::kind("SignedCounters", "two whole numbers to add, one below 0: 3 + -5, 3 - 5", count::is_signed).read(count::signed).said(count::said_signed).samples(&[("3 + -5", "{3, -5}"), ("-4 + 2", "{-4, 2}"), ("3 - 5", "{3, -5}")]),
    Entry::kind("FractionSum", "two or three fractions to add: 1/2 + 1/4", parts::are_fractions).read(parts::plus).said(parts::said_plus).samples(&[("1/2 + 1/4", "{{1, 2}, {1, 4}}")]),
    Entry::kind("BondPart", "one part of a number, from 0 on, or Automatic", |e| e.is_sym("Automatic") || e.as_i64().is_some_and(|n| n >= 0)).read(|t| t.trim().parse::<i64>().ok().filter(|n| *n >= 0).map(quod_expr::Expr::from)).samples(&[("3", "3"), ("5", "5")]),
    Entry::kind("SmallCount", "a whole number: 7", |e| e.as_i64().is_some_and(|n| n >= 0)).read(|t| t.trim().parse::<i64>().ok().filter(|n| *n >= 0).map(quod_expr::Expr::from)).samples(&[("7", "7"), ("12", "12")]),
    Entry::kind("BalanceEquation", "an equation with x and whole numbers: x + 3 = 7, 2x + 1 = x + 5", sense::is_balance).read(sense::balance).said(sense::said_balance).samples(&[("x + 3 = 7", "{1, 3, 0, 7}"), ("2x + 1 = x + 5", "{2, 1, 1, 5}")]),
    Entry::kind("TilePolynomial", "x^2 + 5x + 6, or (x + 2)(x + 3)", sense::is_tiles).read(sense::tiles).said(sense::said_tiles).samples(&[("x^2 + 5x + 6", "{1, 5, 6}"), ("(x + 2)(x + 3)", "{1, 5, 6}")]),
    Entry::kind("TileForm", "\"Rows\" or \"Rectangle\"", |e| matches!(e.as_str(), Some("Rows" | "Rectangle"))).samples(&[("\"Rows\"", "\"Rows\"")]),
    Entry::kind("ClockMinutes", "a time: 3:30, half past four, 7 o'clock", sense::is_time).read(sense::time).said(|e| e.as_i64().map_or(String::new(), sense::spoken)).samples(&[("half past four", "270"), ("3:30", "210"), ("7 o'clock", "420")]),
    Entry::kind("CoinSum", "an amount: 67 cents, $1.35, 83p, 2.40 euros", count::is_money).read(count::money).said(count::said_money).samples(&[("67 cents", "{67/100, \"USD\"}"), ("83p", "{83/100, \"GBP\"}"), ("2.40 euros", "{12/5, \"EUR\"}")]),
    Entry::kind("ColumnSum", "numbers to add: 457 + 268", written::is_sum).read(written::sum).said(written::said_sum).samples(&[("457 + 268", "{457, 268}"), ("4.75 + 2.9", "{19/4, 29/10}")]),
    Entry::kind("DivisionForm", "how a country writes it: English, German, French or Mexican", written::is_form).read(written::form).samples(&[("german", "\"German\""), ("france", "\"French\"")]),
    Entry::kind("TakeAwayForm", "\"American\" or \"Austrian\"", |e| matches!(e.as_str(), Some("American" | "Austrian"))).samples(&[("\"Austrian\"", "\"Austrian\"")]),

    // ---------- number line ----------
    Entry::run("NumberLine[at: LineNumbers, From -> LineEnd = Automatic, To -> LineEnd = Automatic, Parts -> Any = Automatic] -> Drawing", "numbers on a line; every point can be pulled", Exact, line::show).cite(OWN)
        .ask(&["[(show|draw|put|mark|place|plot|where is)] {at} on (a|the) (number line|numberline)", "[(show|draw|make)] [a] (number line|numberline) (with|showing|of|for|marking) {at}", "(number line|numberline) {at}", "[(show|draw|put|mark|place)] {at} on (a|the) (number line|numberline) from {From} to {To}"])
        .examples(&[("3/4 on a number line", "NumberLine[{3/4}]"), ("put 3, 5 and 7 on a number line", "NumberLine[{3, 5, 7}]"), ("-2 on a number line from -5 to 5", "NumberLine[{-2}, From -> -5, To -> 5]"), ("NumberLine[{12}, From -> 0, To -> 10]", "refused not on this part")]),
    Entry::run("EmptyNumberLine[lowest: Integer, highest: Integer] -> Drawing", "a number line from one number to another, to write on", Exact, line::empty).cite(OWN).ask(&["[(show|draw|make|print)] [(an|a)] [(empty|blank)] (number line|numberline) (from|between) {lowest} (to|and) {highest}"])
        .examples(&[("number line from 0 to 10", "EmptyNumberLine[0, 10]"), ("EmptyNumberLine[5, 5]", "refused from a smaller")]),
    Entry::run("NumberLineJumps[jumps: LineJumps, From -> LineEnd = Automatic, To -> LineEnd = Automatic] -> Drawing", "plus, minus and times as jumps on a number line; the end of the jump can be pulled", Exact, line::jumps).cite(OWN)
        .ask(&["[(show|draw)] {jumps} (on|with|using) (a|the) (number line|numberline)", "(number line|numberline) [(for|showing|of)] {jumps}"])
        .examples(&[("3 + 5 on a number line", "NumberLineJumps[{3, 5, 1}]"), ("number line -3 + 7", "NumberLineJumps[{-3, 7, 1}]"), ("show 9 - 4 on a number line", "NumberLineJumps[{9, -4, 1}]"), ("4 x 3 on a number line", "NumberLineJumps[{0, 3, 4}]")]),

    // ---------- fractions ----------
    Entry::run("FractionBar[fraction: PartFraction] -> Drawing", "a fraction as coloured parts of a bar; pull the end of the colour", Exact, parts::show_bar).cite(OWN)
        .cards(&[("As a circle", "FractionCircle[fraction]"), ("What is as much", "EqualFractions[fraction]")])
        .ask(&["[(show|draw|shade|colour|color)] {fraction} (as|on|of|with|in|using) (a|the) (bar|fraction bar|bar model|strip|rectangle|chocolate bar|tape diagram)", "(fraction bar|bar model|fraction strip) (for|of|showing) {fraction}", "(draw|picture of|visualize|visualise) [the] fraction {fraction}", "[(show|draw)] [the] [fraction] {fraction} (as a picture|in a picture|with a picture)"])
        .examples(&[("3/4 as a bar", "FractionBar[{3, 4}]"), ("show two thirds as a bar", "FractionBar[{2, 3}]"), ("draw the fraction 5/8", "FractionBar[{5, 8}]"), ("3/2 as a bar", "FractionBar[{3, 2}]"), ("show 5/3 as a picture", "FractionBar[{5, 3}]")]),
    Entry::run("FractionCircle[fraction: PartFraction] -> Drawing", "a fraction as coloured slices of a circle; pull the edge of the colour", Exact, parts::show_circle).cite(OWN)
        .cards(&[("As a bar", "FractionBar[fraction]")])
        .ask(&["[(show|draw|shade|colour|color)] {fraction} (as|on|of|with|in|using) (a|the) (circle|pie|pizza|cake|fraction circle|pie chart)", "(fraction circle|pizza|pie) (for|of|showing) {fraction}"])
        .examples(&[("3/4 as a circle", "FractionCircle[{3, 4}]"), ("draw 3/4 of a circle", "FractionCircle[{3, 4}]"), ("5/8 of a pizza", "FractionCircle[{5, 8}]")]),
    Entry::run("FractionBars[fractions: PartFractions] -> Drawing", "fractions below each other on bars of the same length, with the signs <, = and >", Exact, parts::compare).cite(OWN)
        .ask(&["(which is|what is) (bigger|larger|greater|smaller|more|less) [,] {fractions} [(,|?|.)] show (it|me|this) with (bars|fraction bars|bar models|strips|fraction strips|a picture|pictures)", "(compare|show) {fractions} (with|as|on|using) (bars|fraction bars|bar models|strips|fraction strips|pictures|a picture)", "(fraction bars|bar models|fraction strips) [(for|of|comparing|showing)] {fractions}"])
        .examples(&[("compare 2/3 and 3/5 with bars", "FractionBars[{{2, 3}, {3, 5}}]"), ("fraction bars for 1/2, 2/4 and 3/6", "FractionBars[{{1, 2}, {2, 4}, {3, 6}}]"), ("which is bigger, 5/8 or 2/3? Show it with bars", "FractionBars[{{5, 8}, {2, 3}}]"), ("fraction bars 1/2 1/3", "FractionBars[{{1, 2}, {1, 3}}]")]),
    Entry::run("FractionsAdded[fractions: FractionSum] -> Drawing", "fractions added on bars: all are cut into parts of one size and laid side by side", Exact, parts::show_added).cite(OWN)
        .ask(&["[(show|draw|add)] {fractions} (with|as|on|using|in) (bars|fraction bars|bar models|a bar model|strips|fraction strips|pictures|a picture)", "(fraction bars|bar models|fraction strips) (for|of|showing) {fractions}"])
        .examples(&[("show 1/2 + 1/4 with fraction bars", "FractionsAdded[{{1, 2}, {1, 4}}]"), ("FractionsAdded[{{1, 23}, {1, 24}}]", "refused up to 60 equal parts")]),
    Entry::run("FractionWall[rows: SmallCount = 12, Find -> Any = None] -> Drawing", "rows cut into halves, thirds, quarters and so on, one below the other", Exact, parts::show_wall).cite(OWN)
        .ask(&["[(show|draw|make|a|the)] (fraction wall|fractions wall|wall of fractions|fraction strips chart)", "(fraction wall|wall of fractions) (up to|to|with) {rows} [(rows|parts)]"])
        .examples(&[("fraction wall", "FractionWall[]"), ("fraction wall with 8 rows", "FractionWall[8]"), ("FractionWall[20]", "refused 2 to 12 rows")]),
    Entry::run("EqualFractions[fraction: PartFraction] -> Drawing", "all fractions of the wall that are as much as this one", Exact, parts::equal).cite(OWN)
        .ask(&["[(show|find|which)] (fractions equal to|fractions are the same as|fractions are equal to|fractions the same as|fractions equivalent to|equivalent fractions of|equivalent fractions for) {fraction} (on|with|in|using) (a|the) (fraction wall|wall|picture|bars)", "[(show|find|mark|draw)] {fraction} (on|in) (a|the) (fraction wall|wall of fractions)"])
        .examples(&[("fractions equal to 1/2 on a fraction wall", "EqualFractions[{1, 2}]"), ("show 1/2 on a fraction wall", "EqualFractions[{1, 2}]"), ("EqualFractions[{5, 4}]", "refused up to 1")]),

    // ---------- counting ----------
    Entry::run("TenFrame[counters: CounterNumbers] -> Drawing", "counters in frames of ten, or two numbers added in them", Exact, count::ten_frame).cite(OWN)
        .ask(&["[(show|draw|make)] [a] (ten frame|ten-frame|tens frame|10 frame|ten frames) [(for|of|with|showing)] {counters}", "[(show|draw)] {counters} (on|in|with|as|using) (a|the|) (ten frame|ten-frame|tens frame|10 frame|ten frames)"])
        .examples(&[("ten frame 8", "TenFrame[{8}]"), ("show 8 + 5 on a ten frame", "TenFrame[{8, 5}]")]),
    Entry::run("NumberBlocks[n: SmallCount] -> Drawing", "a number as blocks for hundreds, tens and ones (Dienes blocks)", Exact, count::show_blocks).cite(OWN)
        .ask(&["[(show|draw|make)] {n} (with|in|as|using) (hundreds tens and ones|hundreds, tens and ones|tens and ones|blocks|base ten blocks|base 10 blocks|place value blocks|dienes blocks|dienes|tens and ones blocks|number blocks)", "(base ten blocks|base 10 blocks|place value blocks|dienes blocks) [(for|of|showing)] {n}"])
        .examples(&[("345 with blocks", "NumberBlocks[345]"), ("base ten blocks for 47", "NumberBlocks[47]"), ("NumberBlocks[1200]", "refused from 0 to 999")]),
    Entry::run("BlocksSum[a: SmallCount, b: SmallCount, Step -> Integer = 9] -> Drawing", "adding with blocks: put together, and ten ones changed into a ten", Exact, count::show_sum).cite(OWN)
        .cards(&[("Written below each other", "ColumnSum[{a, b}]")])
        .ask(&["[(show|add|draw|how do i do|how to do)] {a} (+|plus|and) {b} (with|in|using) (blocks|base ten blocks|base 10 blocks|place value blocks|dienes blocks|tens and ones)"])
        .examples(&[("27 + 35 with blocks", "BlocksSum[27, 35]"), ("275 + 148 with blocks", "BlocksSum[275, 148]"), ("BlocksSum[720, 500]", "refused go up to 999")]),
    Entry::run("BlocksDifference[a: SmallCount, b: SmallCount, Step -> Integer = 9] -> Drawing", "taking away with blocks: a ten is changed into ten ones where it is needed, and a hundred into ten tens", Exact, count::show_less).cite(OWN)
        .cards(&[("Written below each other", "ColumnDifference[a, b]")])
        .ask(&["[(show|draw|how do i do|how to do)] {a} (-|minus|take away) {b} (with|in|using) (blocks|base ten blocks|base 10 blocks|place value blocks|dienes blocks|tens and ones)"])
        .examples(&[("52 - 27 with blocks", "BlocksDifference[52, 27]"), ("how do I do 300 - 167 with base ten blocks?", "BlocksDifference[300, 167]"), ("BlocksDifference[3, 5]", "refused cannot be taken away"), ("BlocksDifference[1002, 3]", "refused from 0 to 999")]),
    Entry::run("ArrayPicture[rows: SmallCount, columns: SmallCount] -> Drawing", "a product as rows of dots; pull the corner", Exact, count::show_array).cite(OWN)
        .cards(&[("As an area", "AreaModel[rows, columns]")])
        .ask(&["[(show|draw|make)] [an] array [(of|for)] {rows} (x|by|times|*|×) {columns}", "[(show|draw)] {rows} (x|by|times|*|×) {columns} (as|with|in|using) (an|a|) (array|dots|dot array|array of dots|rows of dots)", "(dots|counters) in {rows} rows of {columns}", "{rows} rows of {columns} (dots|counters|as an array|as a picture)", "[(show|draw|make)] {rows} (groups|equal groups) of {columns}", "[(show|draw)] {rows} (x|by|times|*|×) {columns} (as|with|in|using) (an area of squares|a grid of squares|squares|equal groups|groups|a picture)"])
        .examples(&[("array 3 x 4", "ArrayPicture[3, 4]"), ("5 times 6 as an array", "ArrayPicture[5, 6]"), ("show 4 groups of 3", "ArrayPicture[4, 3]"), ("draw 6 x 7 as an area of squares", "ArrayPicture[6, 7]"), ("ArrayPicture[3, 40]", "refused 1 to 20")]),
    Entry::run("SignedCounterSum[numbers: SignedCounters] -> Drawing", "adding numbers above and below 0 with counters worth 1 and -1: a pair of both is 0", Exact, count::show_charges).cite(OWN)
        .ask(&["[(show|draw)] {numbers} (with|in|using|as) (counters|integer chips|integer counters|chips|two colour counters|two color counters|zero pairs)", "(counters|integer chips|integer counters|zero pairs) [(for|of|showing)] {numbers}"])
        .examples(&[("counters 3 + -5", "SignedCounterSum[{3, -5}]"), ("3 - 5 with integer chips", "SignedCounterSum[{3, -5}]")]),
    Entry::run("CountersShared[n: SmallCount, group: SmallCount] -> Drawing", "a division as counters in equal groups, with what is left over", Exact, count::show_shared).cite(OWN)
        .cards(&[("Written out", "WrittenDivision[n, group]")])
        .ask(&["[(show|draw)] {n} (:|/|÷|by|divided by) {group} (with|as|in|using) (counters|dots|equal groups|groups|a picture)", "[(show|draw|put)] {n} (counters|dots) in groups of {group}"])
        .examples(&[("show 47 divided by 5 with counters", "CountersShared[47, 5]"), ("CountersShared[7, 0]", "refused divided by 0"), ("CountersShared[500, 5]", "refused Up to 120")]),
    Entry::run("PlaceValueChart[number: Number] -> Grid", "every digit of a number under the name of its place", Exact, count::chart).cite("the digits of the number")
        .ask(&["(place value chart|place value table|place-value chart) [(of|for|showing)] {number}", "[(show|put|write)] {number} (in|on|as) (a|the) (place value chart|place value table|place-value chart)"])
        .examples(&[("place value chart of 4072", "Grid[{{Style[\"Thousands\", Bold], Style[\"Hundreds\", Bold], Style[\"Tens\", Bold], Style[\"Ones\", Bold]}, {4, 0, 7, 2}}, Frame -> All, Alignment -> Center]"), ("PlaceValueChart[5/100]", "Grid[{{Style[\"Ones\", Bold], Style[\"Tenths\", Bold], Style[\"Hundredths\", Bold]}, {0, 0, 5}}, Frame -> All, Alignment -> Center]"), ("PlaceValueChart[1/3]", "refused three places")]),
    Entry::run("TallyMarks[n: SmallCount] -> Drawing", "a number as tally marks in bundles of five", Exact, count::show_tallies).cite(OWN).ask(&["(tally marks|tally) (for|of) {n}", "[(show|draw)] {n} (as|in|with) (tally marks|tallies)"])
        .examples(&[("tally marks for 17", "TallyMarks[17]"), ("TallyMarks[1000]", "refused 0 to 200")]),
    Entry::run("NumberBond[whole: SmallCount, Part -> BondPart = Automatic] -> Drawing", "a number and two parts that make it, with all such pairs", Exact, count::show_bond).cite(OWN).ask(&["(number bond|number bonds|part part whole|part part whole model|part whole model|part-whole model) (of|for|to) {whole}", "(number bond|part part whole|part part whole model|part whole model|part-whole model) (of|for|to) {whole} (with|with the part|with a part of|and one part|with one part) {Part}", "(number bond|number bonds) [for] {whole} = {Part} + [(?|x|_|what)]"])
        .examples(&[("number bonds of 10", "NumberBond[10]"), ("number bond 10 = 7 + ?", "NumberBond[10, Part -> 7]"), ("part part whole for 12 with 5", "NumberBond[12, Part -> 5]"), ("NumberBond[10, Part -> 12]", "refused from 0 to 10")]),
    Entry::run("HundredSquare[k: SmallCount = 1] -> Drawing", "the numbers from 1 to 100 in ten rows, with the multiples of a number marked", Exact, count::show_square).cite(OWN).ask(&["[(show|draw|a|the)] (hundred square|hundreds square|hundred chart|hundreds chart|100 square|100 chart)", "(hundred square|hundreds square|hundred chart|hundreds chart|100 square|100 chart) (with|showing|for) [the] multiples of {k}", "multiples of {k} (on|in) (a|the) (hundred square|hundreds square|hundred chart|hundreds chart|100 square|100 chart)"])
        .examples(&[("hundred square", "HundredSquare[]"), ("multiples of 7 on a hundred chart", "HundredSquare[7]"), ("HundredSquare[0]", "refused multiples of a number")]),
    Entry::run("CoinPicture[amount: Number, currency: Words] -> Drawing", "an amount in as few coins and notes as possible, for dollars, euros and pounds", Exact, count::show_coins).cite("31 U.S. Code 5112(a); U.S. Currency Education Program; European Central Bank; Bank of England; Wikipedia, Coins of the pound sterling; read on 26 and 27 December 2026")
        .examples(&[("Part[CoinPicture[3/100, \"USD\"], 1, {4, 8, 12, 13}]", "{{\"text\", {10., 12.4}, \"1¢\", \"ink\", 0}, {\"text\", {25.5, 12.4}, \"1¢\", \"ink\", 0}, {\"text\", {41., 12.4}, \"1¢\", \"ink\", 0}, {\"text\", {50., 1.5}, \"3¢\", \"ink\", 0}}"), ("CoinPicture[1.005, \"EUR\"]", "refused whole hundredths"), ("CoinPicture[3, \"JPY\"]", "refused USD, EUR and GBP")]),
    Entry::run("ShowCoins[amount: CoinSum] -> Drawing", "an amount as people write it, in coins and notes", Exact, count::typed_coins).cite(OWN).ask(&["[(show|draw|picture of|picture)] {amount} (in|as|with|using) (coins|coins and notes|coins and bills|notes and coins)", "(draw|picture of) [the] coins (for|of) {amount}", "(what|which) coins (make|add up to|give|are|for|do i need for) {amount}", "how (to|do i|can i|can you) (make|pay) {amount} (in|with|using) coins", "(make|pay|give) {amount} (with|using|in) (the fewest|as few|the smallest number of|the least|the fewest possible) coins [as possible]"])
        .examples(&[("67 cents in coins", "ShowCoins[{67/100, \"USD\"}]"), ("make 85 cents with the fewest coins", "ShowCoins[{17/20, \"USD\"}]"), ("draw the coins for 83p", "ShowCoins[{83/100, \"GBP\"}]")]),

    // ---------- equations, algebra, clock ----------
    Entry::run("BalanceScale[equation: BalanceEquation, Step -> Integer = 0, Guess -> Any = None] -> Drawing", "an equation on a scale: take the same away on both sides, or try a number for x and see which side is heavier", Exact, sense::show_scale).cite(OWN)
        .ask(&["[(show|draw|solve|put)] {equation} (on|with|as|using) (a|the) (balance|balance scale|scale|scales|pan balance|balance model)", "solve {equation} (with|using) algebra tiles", "(balance scale|balance|scale|pan balance|balance model) [(for|with|showing)] {equation}"])
        .examples(&[("balance scale x + 3 = 7", "BalanceScale[{1, 3, 0, 7}]"), ("solve 2x + 1 = x + 5 with a balance", "BalanceScale[{2, 1, 1, 5}]"), ("BalanceScale[{2, 0, 0, 3}]", "refused would be 3/2"), ("BalanceScale[{1, 2, 1, 3}]", "refused no x")]),
    Entry::run("AlgebraTiles[polynomial: TilePolynomial, Arrange -> TileForm = \"Rows\"] -> Drawing", "a polynomial as squares x², bars x and small squares 1; as a rectangle they show its factors", Exact, sense::show_tiles).cite(OWN)
        .cards(&[("As a rectangle", "TileRectangle[polynomial]")])
        .ask(&["(algebra tiles|algebra tile) [(for|of|showing)] {polynomial}", "[(show|draw|model|represent)] {polynomial} (with|as|in|using) algebra tiles"])
        .examples(&[("algebra tiles for x^2 + 5x + 6", "AlgebraTiles[{1, 5, 6}]"), ("AlgebraTiles[{1, 1, 1}, Arrange -> \"Rectangle\"]", "refused make no rectangle")]),
    Entry::means("TileRectangle[polynomial: TilePolynomial] -> Drawing", "tiles laid as a rectangle, whose sides are the factors", "AlgebraTiles[polynomial, Arrange -> \"Rectangle\"]").cite(OWN)
        .ask(&["(factor|factorise|factorize|multiply|expand) {polynomial} (with|using) algebra tiles", "algebra tiles rectangle (for|of) {polynomial}", "[make] [a] rectangle (of|with|from) [algebra] tiles (for|of) {polynomial}"])
        .examples(&[("factor x^2 + 5x + 6 with algebra tiles", "TileRectangle[{1, 5, 6}]"), ("TileRectangle[{1, 1, 1}]", "refused make no rectangle")]),
    Entry::run("SquareOfTiles[polynomial: TilePolynomial] -> Drawing", "completing the square with tiles: half of the bars on each side of x², and the corner filled with small squares", Exact, sense::show_square).cite(OWN)
        .ask(&["(complete the square|completing the square) [(of|for|on)] {polynomial} (with|using) algebra tiles", "(complete the square|completing the square) (with|using) algebra tiles (of|for|on) {polynomial}"])
        .examples(&[("complete the square of x^2 + 6x with algebra tiles", "SquareOfTiles[{1, 6, 0}]"), ("SquareOfTiles[{1, 5, 0}]", "refused an even b")]),
    Entry::run("TeachingClock[time: ClockMinutes] -> Drawing", "a clock whose hands can be turned, with the time in figures and in words", Exact, sense::show_clock).cite(OWN)
        .ask(&["{time} on (an|a|the) (analog|analogue|teaching|) clock", "(show|draw) {time} on (an|a|the) (analog|analogue|teaching|) clock", "(draw|show) (a|the) clock (at|showing|for|with|that shows) {time}", "(clock|teaching clock|clock with hands|clock face|analog clock|analogue clock) (showing|at|for|that shows) {time}", "what does {time} look like on (an|a|the) (analog|analogue|) clock"])
        .examples(&[("half past four on a clock", "TeachingClock[270]"), ("clock showing 3:30", "TeachingClock[210]"), ("quarter to nine on a clock", "TeachingClock[525]")]),

    // ---------- written methods ----------
    Entry::run("ColumnSum[numbers: ColumnSum, Step -> Integer = 99] -> Drawing", "numbers added below each other, column by column, with what is carried", Exact, written::show_add).cite("the carried digit stands above, as in the United States: Wikipedia, Carry (arithmetic), read on 27 December 2026")
        .ask(&["(long addition|written addition|vertical addition|column method addition) [(of|for)] {numbers}", "[(show|add)] {numbers} (as|in|with) (long addition|columns|a column|written addition)", "[(show|add)] {numbers} as column addition", "{numbers} (written addition|column addition|below each other)"])
        .examples(&[("457 + 268 in columns", "ColumnSum[{457, 268}]"), ("3,4 + 1,75 written addition", "ColumnSum[{17/5, 7/4}]"), ("1,234 + 567 written addition", "ColumnSum[{1234, 567}]"), ("4.75 + 2.9 in columns", "ColumnSum[{19/4, 29/10}]"), ("ColumnSum[{1/3, 2}]", "refused")]),
    Entry::run("ColumnDifference[a: Number, b: Number, Step -> Integer = 99, Form -> TakeAwayForm = \"American\"] -> Drawing", "one number taken away from another below each other, with what is changed", Exact, written::show_less).cite("Wikipedia, Subtraction, read on 27 December 2026")
        .ask(&["(column subtraction|long subtraction|written subtraction|vertical subtraction|column method subtraction) [(of|for)] {a} (-|minus) {b}", "[show] {a} (-|minus) {b} (as|in|with|by|using) (column subtraction|long subtraction|columns|the column method|a column|written subtraction|borrowing|regrouping)"])
        .examples(&[("column subtraction 503 - 278", "ColumnDifference[503, 278]"), ("52 - 27 with borrowing", "ColumnDifference[52, 27]"), ("ColumnDifference[3, 5]", "refused the smaller one")]),
    Entry::run("LongMultiplication[a: SmallCount, b: SmallCount, Step -> Integer = 99] -> Drawing", "two numbers multiplied below each other, one row for each digit", Exact, written::show_times).cite("Wikipedia, Multiplication algorithm, read on 27 December 2026")
        .cards(&[("As an area", "AreaModel[a, b]")])
        .ask(&["(written multiplication|vertical multiplication) [(of|for)] {a} (x|by|times|*|×) {b}", "(long multiplication|column multiplication) [(of|for)] {a} (x|by|times|*|×) {b} (in columns|as a picture|digit by digit|on paper)", "[(show|do)] {a} (x|by|times|*|×) {b} (as|in) (long multiplication|column multiplication|columns|a column|written multiplication)"])
        .examples(&[("23 x 47 as long multiplication", "LongMultiplication[23, 47]"), ("LongMultiplication[23, 12345]", "refused below 10000")]),
    Entry::run("WrittenDivision[a: SmallCount, b: SmallCount] -> Text", "how often a number goes into another and what is left over, with the written work", Exact, written::divided).cite("plain division of whole numbers, tried against a times the result plus what is left over")
        .cards(&[("Picture", "LongDivisionSteps[a, b]"), ("The German form", "LongDivisionAs[\"German\", a, b]"), ("The French form", "LongDivisionAs[\"French\", a, b]")])
        .ask(&["(long division|written division|long division steps|long division of) [(of|for)] {a} (:|/|÷|by|divided by) {b} [(step by step|with steps|with all steps)]", "[(do|work out|show)] [how to] divide {a} by {b} (the long way|on paper|by hand)", "[(show|do)] {a} (:|/|÷|by|divided by) {b} (as|in|with|by|using) (long division|written division)", "divide {a} by {b} (with|using|by|as|in) (long division|written division)"])
        .examples(&[("long division 845 : 6", "\"140, remainder 5\""), ("WrittenDivision[784, 7]", "\"112\""), ("WrittenDivision[5, 0]", "refused divided by 0")]),
    Entry::run("LongDivisionSteps[a: SmallCount, b: SmallCount, Step -> Integer = 99, Form -> DivisionForm = \"English\", Places -> Integer = 0] -> Drawing", "long division step by step, as different countries write it; Places goes on behind the point", Exact, written::show_division).cite(DIVISION)
        .cards(&[("The German form", "LongDivisionAs[\"German\", a, b]"), ("The French form", "LongDivisionAs[\"French\", a, b]")])
        .examples(&[("LongDivisionSteps[845, 6]", "LongDivisionSteps[845, 6, Form -> \"English\", Places -> 0]"), ("Head[LongDivisionSteps[845, 6]]", "Drawing"), ("LongDivisionSteps[5, 0]", "refused divided by 0")]),
    Entry::means("LongDivisionAs[form: DivisionForm, a: SmallCount, b: SmallCount] -> Drawing", "long division as people write it in one country", "LongDivisionSteps[a, b, Form -> form]").cite(DIVISION)
        .ask(&["{form} (long division|written division|division) [of] {a} (:|/|÷|by|divided by) {b}", "(long division|written division) [of] {a} (:|/|÷|by|divided by) {b} (in the|the|as in|in|in the style of) {form} [(form|way|style)]", "how (do|would) {form} (write|do|work out) [the] [(division|long division)] {a} (:|/|÷|divided by) {b}", "how is {a} (:|/|÷|divided by) {b} written in {form}"])
        .examples(&[("german long division of 845 : 6", "LongDivisionAs[\"German\", 845, 6]"), ("long division 845 : 6 in the french form", "LongDivisionAs[\"French\", 845, 6]")]),
    Entry::run("ShortDivision[a: SmallCount, b: SmallCount, Step -> Integer = 99] -> Drawing", "division by a small number in one line, with what is left over small in front of the next digit (bus stop method)", Exact, written::show_short).cite("Wikipedia, Long division, read on 26 December 2026, for when it is used; the digits against plain division")
        .cards(&[("As long division", "LongDivisionSteps[a, b]")])
        .ask(&["(short division|bus stop method|bus stop division|bus stop) [(of|for)] {a} (:|/|÷|by|divided by) {b} [(step by step|with steps)]", "[(show|do|work out)] {a} (:|/|÷|by|divided by) {b} (as|in|with|by|using) [the] (short division|bus stop method|bus stop)", "divide {a} by {b} (with|using|by|as|in) [the] (short division|bus stop method|bus stop)"])
        .examples(&[("short division 845 : 6", "ShortDivision[845, 6]"), ("96 / 4 with the bus stop method", "ShortDivision[96, 4]"), ("ShortDivision[845, 23]", "refused by 1 to 12"), ("ShortDivision[5, 0]", "refused divided by 0")]),
    Entry::run("WrittenPicture[sum: Text] -> Drawing", "the picture of a written sum or product: \"345 + 678\", \"34 x 27\"", Exact, written::typed).cite("Wikipedia, Carry (arithmetic) and Multiplication algorithm, read on 27 December 2026")
        .examples(&[("Part[WrittenPicture[\"34 x 27\"], 1, {3, 4, 5, 6, 15, 16, 17}]", "{{\"text\", {57.5, 34.}, \"4\", \"ink\", 0}, {\"text\", {52.5, 34.}, \"3\", \"ink\", 0}, {\"text\", {57.5, 28.}, \"7\", \"ink\", 0}, {\"text\", {52.5, 28.}, \"2\", \"ink\", 0}, {\"text\", {57.5, 10.}, \"8\", \"series1\", 0}, {\"text\", {52.5, 10.}, \"1\", \"series1\", 0}, {\"text\", {47.5, 10.}, \"9\", \"series1\", 0}}"), ("WrittenPicture[\"345 : 678\"]", "refused 345 + 678")]),
    Entry::run("AreaModel[a: SmallCount, b: SmallCount] -> Drawing", "a product as an area cut into hundreds, tens and ones (box method, grid method)", Exact, written::show_area).cite("Wikipedia, Multiplication algorithm, Grid method, read on 27 December 2026")
        .ask(&["(area model|box method|grid method|area model multiplication|box multiplication) [(for|of)] {a} (x|by|times|*|×) {b}", "[(show|do)] {a} (x|by|times|*|×) {b} (with|as|in|by|using) (the|an|a|) (area model|box method|grid method|rectangle)"])
        .examples(&[("area model 23 x 47", "AreaModel[23, 47]"), ("23 times 47 with the box method", "AreaModel[23, 47]"), ("AreaModel[0, 5]", "refused from 1 to 9999")]),

    Entry::planned("SymmetryPicture[shape: Words] -> Drawing", "a shape with its mirror lines, which can be folded"),
    Entry::planned("RatioBars[ratio: List] -> Drawing", "bars that show a ratio such as 2 : 3 with a total"),
]);
