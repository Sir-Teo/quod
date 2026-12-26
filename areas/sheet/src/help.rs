//! What every function does, how it is written, and an example with its result, which a test works out again. Behind it, what
//! people want to do and the formula for it.

pub struct Help {
    pub name: &'static str,
    /// `[x]` may be left out, and `…` means as many as one likes.
    pub args: &'static str,
    pub is: &'static str,
    pub example: &'static str,
    pub gives: &'static str,
}
impl Help {
    pub fn takes(&self) -> (usize, usize) {
        let v: Vec<&str> = self.args.split(", ").filter(|a| !a.is_empty()).collect();
        let least = v.iter().filter(|a| !a.starts_with('[') && **a != "\u{2026}").count();
        (least, if v.last() == Some(&"\u{2026}") { 255 } else { v.len() })
    }
}
/// Newer names of the same thing.
const SAME: &[(&str, &str)] = &[("STDEV.S", "STDEV"), ("STDEV.P", "STDEVP"), ("VAR.S", "VAR"), ("VAR.P", "VARP"), ("RANK.EQ", "RANK"), ("MODE.SNGL", "MODE"), ("PERCENTILE.INC", "PERCENTILE"), ("QUARTILE.INC", "QUARTILE"), ("FORECAST.LINEAR", "FORECAST")];
pub fn find(name: &str) -> Option<&'static Help> {
    let name = SAME.iter().find(|s| s.0 == name).map_or(name, |s| s.1);
    ALL.iter().find(|h| h.name == name)
}
macro_rules! table { ($($n:literal $a:literal $i:literal $e:literal $g:literal)*) => { &[$(Help { name: $n, args: $a, is: $i, example: $e, gives: $g }),*] } }
pub const ALL: &[Help] = table![
    "SUM" "number, …" "adds numbers; texts in a range are passed over" "=SUM(A1:A3) with A1:A3 = 3, 7, 9" "19"
    "AVERAGE" "number, …" "the mean of the numbers; empty cells do not count" "=AVERAGE(A1:A3) with A1:A3 = 3, 7, 8" "6"
    "MIN" "number, …" "the smallest number" "=MIN(A1:A3) with A1:A3 = 3, 7, 9" "3"
    "MAX" "number, …" "the largest number" "=MAX(A1:A3) with A1:A3 = 3, 7, 9" "9"
    "COUNT" "value, …" "how many of them are numbers" "=COUNT(A1:A4) with A1:A4 = 3, tea, 9, 2" "3"
    "COUNTA" "value, …" "how many cells are not empty" "=COUNTA(A1:A4) with A1:A4 = 3, tea, 9, 2" "4"
    "COUNTBLANK" "range" "how many cells are empty" "=COUNTBLANK(A1:A5) with A1:A3 = 3, tea, 9" "2"
    "PRODUCT" "number, …" "multiplies numbers" "=PRODUCT(A1:A3) with A1:A3 = 2, 3, 4" "24"
    "SUMPRODUCT" "range, …" "multiplies row by row and adds the products" "=SUMPRODUCT(A1:A3, B1:B3) with A1:A3 = 2, 3, 1; B1:B3 = 10, 5, 4" "39"
    "SUMSQ" "number, …" "adds the squares" "=SUMSQ(3, 4)" "25"
    "SUMIF" "range, condition, [sum range]" "adds the numbers whose cell fits a condition" "=SUMIF(A1:A5, \">5\") with A1:A5 = 3, 7, 9, 2, 6" "22"
    "SUMIFS" "sum range, range, condition, …" "adds the numbers for which several conditions hold" "=SUMIFS(C1:C3, A1:A3, \"tea\", B1:B3, \">1\") with A1:A3 = tea, tea, milk; B1:B3 = 1, 2, 3; C1:C3 = 10, 20, 30" "20"
    "COUNTIF" "range, condition" "how many cells fit a condition" "=COUNTIF(A1:A5, \">5\") with A1:A5 = 3, 7, 9, 2, 6" "3"
    "COUNTIFS" "range, condition, …" "how many rows fit several conditions" "=COUNTIFS(A1:A4, \">2\", A1:A4, \"<9\") with A1:A4 = 3, 7, 9, 2" "2"
    "AVERAGEIF" "range, condition, [mean range]" "the mean of the numbers whose cell fits a condition" "=AVERAGEIF(A1:A4, \">5\") with A1:A4 = 3, 7, 9, 2" "8"
    "AVERAGEIFS" "mean range, range, condition, …" "the mean of the numbers for which several conditions hold" "=AVERAGEIFS(B1:B3, A1:A3, \"tea\") with A1:A3 = tea, tea, milk; B1:B3 = 4, 6, 9" "5"
    "MINIFS" "range, range, condition, …" "the smallest number for which the conditions hold" "=MINIFS(B1:B3, A1:A3, \"tea\") with A1:A3 = tea, tea, milk; B1:B3 = 4, 6, 1" "4"
    "MAXIFS" "range, range, condition, …" "the largest number for which the conditions hold" "=MAXIFS(B1:B3, A1:A3, \"tea\") with A1:A3 = tea, tea, milk; B1:B3 = 4, 6, 9" "6"
    "SUBTOTAL" "number of the function, range, …" "a sum (9), mean (1) or count (2) that passes over other subtotals" "=SUBTOTAL(9, A1:A3) with A1:A3 = 3, 7, 9" "19"
    "IF" "condition, then, [else]" "one value if a condition holds and another if not" "=IF(A1>=50, \"passed\", \"failed\") with A1 = 72" "passed"
    "IFS" "condition, value, …" "the value of the first condition that holds" "=IFS(A1>=90, \"A\", A1>=70, \"B\", TRUE, \"C\") with A1 = 72" "B"
    "IFERROR" "value, instead" "something else where a formula ends in an error" "=IFERROR(A1/B1, \"-\") with A1 = 5; B1 = 0" "-"
    "IFNA" "value, instead" "something else where nothing is found" "=IFNA(VLOOKUP(\"x\", A1:B2, 2, FALSE), \"none\") with A1:A2 = a, b" "none"
    "AND" "condition, …" "true if all conditions hold" "=AND(A1>1, A1<5) with A1 = 3" "TRUE"
    "OR" "condition, …" "true if one condition holds" "=OR(A1<1, A1>5) with A1 = 3" "FALSE"
    "XOR" "condition, …" "true if an odd number of conditions hold" "=XOR(TRUE, FALSE)" "TRUE"
    "NOT" "condition" "turns true and false round" "=NOT(A1>1) with A1 = 3" "FALSE"
    "SWITCH" "value, case, result, …" "the result that belongs to a value" "=SWITCH(A1, 1, \"low\", 2, \"high\", \"other\") with A1 = 2" "high"
    "CHOOSE" "number, value, …" "the value with this number" "=CHOOSE(2, \"red\", \"green\", \"blue\")" "green"
    "TRUE" "" "the value true" "=TRUE()" "TRUE"
    "FALSE" "" "the value false" "=FALSE()" "FALSE"
    "VLOOKUP" "value, table, column number, [near]" "looks for a value in the first column of a table and gives the cell of another column in that row; FALSE as the last argument asks for exactly this value" "=VLOOKUP(\"tea\", A1:B3, 2, FALSE) with A1:A3 = milk, tea, salt; B1:B3 = 1.2, 3.5, 0.9" "3.5"
    "HLOOKUP" "value, table, row number, [near]" "looks for a value in the first row of a table and gives the cell of another row in that column" "=HLOOKUP(\"b\", A1:C2, 2, FALSE) with A1:C1 = a, b, c; A2:C2 = 5, 6, 7" "6"
    "XLOOKUP" "value, range, results, [if not found], [near]" "looks for a value in one range and gives the cell at the same place of another" "=XLOOKUP(\"tea\", A1:A3, B1:B3, \"none\") with A1:A3 = milk, tea, salt; B1:B3 = 1.2, 3.5, 0.9" "3.5"
    "LOOKUP" "value, range, [results]" "the last value that is not larger, in a sorted range" "=LOOKUP(72, A1:A3, B1:B3) with A1:A3 = 0, 50, 90; B1:B3 = C, B, A" "B"
    "INDEX" "range, row, [column]" "the cell in this row and column of a range" "=INDEX(A1:B2, 2, 1) with A1:B1 = 5, 6; A2:B2 = 7, 8" "7"
    "MATCH" "value, range, [near]" "the place of a value in a range; 0 as the last argument asks for exactly this value" "=MATCH(\"salt\", A1:A3, 0) with A1:A3 = milk, tea, salt" "3"
    "ROW" "[cell]" "the number of the row" "=ROW(B7)" "7"
    "COLUMN" "[cell]" "the number of the column" "=COLUMN(C1)" "3"
    "ROWS" "range" "how many rows a range has" "=ROWS(A1:B9)" "9"
    "COLUMNS" "range" "how many columns a range has" "=COLUMNS(A1:D9)" "4"
    "ADDRESS" "row, column" "the name of a cell" "=ADDRESS(3, 2)" "$B$3"
    "ROUND" "number, [places]" "rounds to so many places; a negative number of places rounds to tens and hundreds" "=ROUND(2.675, 2)" "2.68"
    "ROUNDUP" "number, [places]" "rounds away from 0" "=ROUNDUP(3.21, 1)" "3.3"
    "ROUNDDOWN" "number, [places]" "rounds towards 0" "=ROUNDDOWN(3.29, 1)" "3.2"
    "MROUND" "number, multiple" "the nearest multiple" "=MROUND(17, 5)" "15"
    "CEILING" "number, [multiple]" "the next multiple above" "=CEILING(17, 5)" "20"
    "CEILING.MATH" "number, [multiple]" "the next multiple above, also for negative numbers" "=CEILING.MATH(-5.5, 2)" "-4"
    "FLOOR.MATH" "number, [multiple]" "the next multiple below, also for negative numbers" "=FLOOR.MATH(-5.5, 2)" "-6"
    "FLOOR" "number, [multiple]" "the next multiple below" "=FLOOR(17, 5)" "15"
    "INT" "number" "the next whole number below" "=INT(-2.5)" "-3"
    "TRUNC" "number, [places]" "cuts the places off" "=TRUNC(-2.57, 1)" "-2.5"
    "EVEN" "number" "the next even number away from 0" "=EVEN(3)" "4"
    "ODD" "number" "the next odd number away from 0" "=ODD(4)" "5"
    "MOD" "number, divisor" "what is left over; it has the sign of the divisor" "=MOD(-7, 3)" "2"
    "QUOTIENT" "number, divisor" "how often it goes in" "=QUOTIENT(17, 5)" "3"
    "ABS" "number" "the number without its sign" "=ABS(-4)" "4"
    "SIGN" "number" "1, 0 or -1" "=SIGN(-4)" "-1"
    "SQRT" "number" "the square root" "=SQRT(2.25)" "1.5"
    "POWER" "number, power" "a power, the same as ^" "=POWER(2, 10)" "1024"
    "EXP" "number" "e to this power" "=ROUND(EXP(1), 6)" "2.718282"
    "LN" "number" "the natural logarithm" "=ROUND(LN(10), 6)" "2.302585"
    "LOG" "number, [base]" "the logarithm, to base 10 if none is given" "=LOG(8, 2)" "3"
    "LOG10" "number" "the logarithm to base 10" "=LOG10(1000)" "3"
    "PI" "" "the number pi" "=ROUND(PI(), 6)" "3.141593"
    "SIN" "angle" "the sine; the angle is in radians" "=ROUND(SIN(RADIANS(30)), 6)" "0.5"
    "COS" "angle" "the cosine; the angle is in radians" "=ROUND(COS(RADIANS(60)), 6)" "0.5"
    "TAN" "angle" "the tangent; the angle is in radians" "=ROUND(TAN(RADIANS(45)), 6)" "1"
    "ASIN" "number" "the angle with this sine, in radians" "=ROUND(DEGREES(ASIN(0.5)), 6)" "30"
    "ACOS" "number" "the angle with this cosine, in radians" "=ROUND(DEGREES(ACOS(0.5)), 6)" "60"
    "ATAN" "number" "the angle with this tangent, in radians" "=ROUND(DEGREES(ATAN(1)), 6)" "45"
    "ATAN2" "x, y" "the angle of a point, in radians; x comes first" "=ROUND(DEGREES(ATAN2(0, 1)), 6)" "90"
    "RADIANS" "degrees" "degrees as radians" "=ROUND(RADIANS(180), 6)" "3.141593"
    "DEGREES" "radians" "radians as degrees" "=ROUND(DEGREES(PI()), 6)" "180"
    "GCD" "number, …" "the greatest common divisor" "=GCD(12, 18)" "6"
    "LCM" "number, …" "the least common multiple" "=LCM(4, 6)" "12"
    "FACT" "number" "1 · 2 · 3 … up to the number" "=FACT(5)" "120"
    "COMBIN" "number, chosen" "in how many ways some can be chosen, in any order" "=COMBIN(49, 6)" "13983816"
    "PERMUT" "number, chosen" "in how many ways some can be chosen in order" "=PERMUT(5, 2)" "20"
    "MEDIAN" "number, …" "the number in the middle" "=MEDIAN(A1:A4) with A1:A4 = 3, 7, 9, 2" "5"
    "MODE" "number, …" "the most frequent number" "=MODE(A1:A4) with A1:A4 = 3, 7, 7, 2" "7"
    "LARGE" "range, place" "the second, third … largest number" "=LARGE(A1:A4, 2) with A1:A4 = 3, 7, 9, 2" "7"
    "SMALL" "range, place" "the second, third … smallest number" "=SMALL(A1:A4, 2) with A1:A4 = 3, 7, 9, 2" "3"
    "RANK" "number, range, [order]" "the place of a number, counted from the largest" "=RANK(7, A1:A4) with A1:A4 = 3, 7, 9, 2" "2"
    "PERCENTILE" "range, share" "the value below which a share of the numbers lies" "=PERCENTILE(A1:A5, 0.9) with A1:A5 = 1, 2, 3, 4, 5" "4.6"
    "QUARTILE" "range, number" "the first, second or third quartile" "=QUARTILE(A1:A5, 1) with A1:A5 = 1, 2, 3, 4, 5" "2"
    "STDEV" "number, …" "the standard deviation of a sample, divided by n - 1" "=STDEV(A1:A3) with A1:A3 = 2, 4, 6" "2"
    "STDEVP" "number, …" "the standard deviation of all, divided by n" "=STDEVP(A1:A8) with A1:A8 = 2, 4, 4, 4, 5, 5, 7, 9" "2"
    "VAR" "number, …" "the variance of a sample, divided by n - 1" "=VAR(A1:A3) with A1:A3 = 2, 4, 6" "4"
    "VARP" "number, …" "the variance of all, divided by n" "=VARP(A1:A8) with A1:A8 = 2, 4, 4, 4, 5, 5, 7, 9" "4"
    "DEVSQ" "number, …" "the squares of the distances from the mean, added" "=DEVSQ(A1:A3) with A1:A3 = 2, 4, 6" "8"
    "AVEDEV" "number, …" "the mean distance from the mean" "=AVEDEV(A1:A4) with A1:A4 = 1, 3, 5, 7" "2"
    "GEOMEAN" "number, …" "the geometric mean" "=ROUND(GEOMEAN(A1:A2), 6) with A1:A2 = 2, 8" "4"
    "HARMEAN" "number, …" "the harmonic mean" "=HARMEAN(A1:A2) with A1:A2 = 40, 60" "48"
    "CORREL" "range, range" "how well two columns lie on a line, from -1 to 1" "=CORREL(A1:A3, B1:B3) with A1:A3 = 1, 2, 3; B1:B3 = 6, 4, 2" "-1"
    "SLOPE" "y range, x range" "the slope of the best line" "=SLOPE(B1:B3, A1:A3) with A1:A3 = 1, 2, 3; B1:B3 = 2, 3, 5" "1.5"
    "INTERCEPT" "y range, x range" "where the best line meets the y axis" "=ROUND(INTERCEPT(B1:B3, A1:A3), 6) with A1:A3 = 1, 2, 3; B1:B3 = 2, 3, 5" "0.333333"
    "RSQ" "y range, x range" "the share that the best line explains" "=ROUND(RSQ(B1:B3, A1:A3), 6) with A1:A3 = 1, 2, 3; B1:B3 = 2, 3, 5" "0.964286"
    "FORECAST" "x, y range, x range" "the value of the best line at x" "=ROUND(FORECAST(4, B1:B3, A1:A3), 6) with A1:A3 = 1, 2, 3; B1:B3 = 2, 3, 5" "6.333333"
    "LEN" "text" "how many signs a text has" "=LEN(\"sheet\")" "5"
    "LEFT" "text, [number]" "the first signs of a text" "=LEFT(\"AB-123\", 2)" "AB"
    "RIGHT" "text, [number]" "the last signs of a text" "=RIGHT(\"AB-123\", 3)" "123"
    "MID" "text, first, number" "signs out of the middle of a text" "=MID(\"AB-123\", 4, 2)" "12"
    "UPPER" "text" "in capital letters" "=UPPER(\"tea\")" "TEA"
    "LOWER" "text" "in small letters" "=LOWER(\"TEA\")" "tea"
    "PROPER" "text" "every word with a capital letter" "=PROPER(\"ada lovelace\")" "Ada Lovelace"
    "TRIM" "text" "without spaces at the ends and without double ones" "=TRIM(\"  a   b \")" "a b"
    "CONCAT" "text, …" "joins texts, also of a range" "=CONCAT(A1:A3) with A1:A3 = a, b, c" "abc"
    "CONCATENATE" "text, …" "joins texts, the same as &" "=CONCATENATE(A1, \" \", B1) with A1 = Ada; B1 = Lovelace" "Ada Lovelace"
    "TEXTJOIN" "between, skip empty, text, …" "joins texts with a sign between them" "=TEXTJOIN(\", \", TRUE, A1:A3) with A1:A3 = a, b, c" "a, b, c"
    "SUBSTITUTE" "text, old, new, [which one]" "puts a new text in the place of an old one" "=SUBSTITUTE(\"1-2-3\", \"-\", \"/\")" "1/2/3"
    "REPLACE" "text, first, number, new" "puts a new text at a place" "=REPLACE(\"AB-123\", 1, 2, \"XY\")" "XY-123"
    "FIND" "text, in, [from]" "where a text stands in another; capital letters count" "=FIND(\"-\", \"AB-123\")" "3"
    "SEARCH" "text, in, [from]" "where a text stands in another; capital letters do not count, and * and ? stand for any signs" "=SEARCH(\"b\", \"AB-123\")" "2"
    "REPT" "text, number" "a text so many times" "=REPT(\"ab\", 3)" "ababab"
    "EXACT" "text, text" "whether two texts are the same, capital letters too" "=EXACT(\"Tea\", \"tea\")" "FALSE"
    "VALUE" "text" "a text as the number that it shows" "=VALUE(\"1,250.5\")" "1250.5"
    "TEXT" "value, pattern" "a number or a date as a text in a pattern" "=TEXT(1234.5, \"#,##0.00\")" "1,234.50"
    "CHAR" "number" "the sign with this number" "=CHAR(65)" "A"
    "CODE" "text" "the number of the first sign" "=CODE(\"A\")" "65"
    "DATE" "year, month, day" "a date from its parts" "=DATE(2026, 2, 1)" "2026-02-01"
    "DATEVALUE" "text" "a text as the number of a day" "=DATEVALUE(\"2000-01-01\")" "36526"
    "YEAR" "date" "the year of a date" "=YEAR(A1) with A1 = 2026-12-25" "2026"
    "MONTH" "date" "the month of a date, from 1 to 12" "=MONTH(A1) with A1 = 2026-12-25" "12"
    "DAY" "date" "the day of a date, from 1 to 31" "=DAY(A1) with A1 = 2026-12-25" "25"
    "WEEKDAY" "date, [way of counting]" "the day of the week, 1 for Sunday; with 2 as the way of counting, 1 is Monday" "=WEEKDAY(A1, 2) with A1 = 2026-12-25" "5"
    "WEEKNUM" "date, [first day]" "the number of the week, when the week with 1 January is the first; the week begins with Sunday (1) or Monday (2)" "=WEEKNUM(A1, 2) with A1 = 2026-12-25" "52"
    "HOUR" "time" "the hours of a time" "=HOUR(A1) with A1 = 17:45" "17"
    "MINUTE" "time" "the minutes of a time" "=MINUTE(A1) with A1 = 17:45" "45"
    "SECOND" "time" "the seconds of a time" "=SECOND(A1) with A1 = 17:45:20" "20"
    "TIME" "hours, minutes, seconds" "a time from its parts" "=TIME(8, 30, 0)" "8:30"
    "ISOWEEKNUM" "date" "the number of the week, as calendars in Europe have it" "=ISOWEEKNUM(A1) with A1 = 2027-01-01" "53"
    "EDATE" "date, months" "the same day so many months later" "=EDATE(A1, 1) with A1 = 2026-01-31" "2026-02-28"
    "EOMONTH" "date, months" "the last day of a month" "=EOMONTH(A1, 0) with A1 = 2028-02-10" "2028-02-29"
    "DAYS" "last day, first day" "how many days lie between two dates" "=DAYS(B1, A1) with A1 = 2026-01-01; B1 = 2026-12-25" "358"
    "DATEDIF" "first day, last day, unit" "full years (Y), months (M) or days (D) between two dates" "=DATEDIF(A1, B1, \"Y\") with A1 = 1990-05-17; B1 = 2026-05-16" "35"
    "NETWORKDAYS" "first day, last day, [holidays]" "how many days from Monday to Friday, with both ends" "=NETWORKDAYS(A1, B1) with A1 = 2026-12-21; B1 = 2026-12-31" "9"
    "WORKDAY" "date, days, [holidays]" "the date so many working days later" "=WORKDAY(A1, 5) with A1 = 2026-12-25" "2027-01-01"
    "PMT" "rate, number, loan, [left at the end], [at the start]" "the payment that pays off a loan; the rate is for one payment, so a year has to be divided by 12" "=ROUND(PMT(5%/12, 360, -200000), 2)" "1073.64"
    "PV" "rate, number, payment, [at the end], [at the start]" "what a row of payments is worth today" "=ROUND(PV(5%/12, 360, -1073.64), 0)" "199999"
    "FV" "rate, number, payment, [now], [at the start]" "what savings grow to" "=ROUND(FV(5%, 10, -100), 2)" "1257.79"
    "NPER" "rate, payment, loan, [left at the end], [at the start]" "how many payments it takes" "=ROUND(NPER(1%, -100, 1000), 2)" "10.59"
    "RATE" "number, payment, loan, [left at the end], [at the start]" "the rate for one payment" "=ROUND(RATE(12, -88.85, 1000), 4)" "1%"
    "IPMT" "rate, which payment, number, loan, [left at the end], [at the start]" "the interest in one payment" "=ROUND(IPMT(5%/12, 1, 360, -200000), 2)" "833.33"
    "PPMT" "rate, which payment, number, loan, [left at the end], [at the start]" "what one payment pays back" "=ROUND(PPMT(5%/12, 1, 360, -200000), 2)" "240.31"
    "SLN" "cost, rest, years" "how much something loses each year, by equal parts" "=SLN(10000, 1000, 9)" "1000"
    "EFFECT" "rate, times a year" "the rate for a year that comes of a named rate paid in parts" "=ROUND(EFFECT(5%, 12), 6)" "5.1162%"
    "NOMINAL" "rate, times a year" "the named rate that gives this rate for a year" "=ROUND(NOMINAL(5%, 12), 6)" "4.8889%"
    "NPV" "rate, value, …" "what later payments are worth today; the first one comes after one year" "=ROUND(NPV(10%, 110, 121), 2)" "200"
    "IRR" "range, [guess]" "the rate at which money that goes out and comes back is worth 0 today" "=ROUND(IRR(A1:A2), 6) with A1:A2 = -100, 110" "10%"
    "ISBLANK" "value" "whether a cell is empty" "=ISBLANK(A1) with B1 = 3" "TRUE"
    "ISNUMBER" "value" "whether it is a number" "=ISNUMBER(A1) with A1 = tea" "FALSE"
    "ISTEXT" "value" "whether it is a text" "=ISTEXT(A1) with A1 = tea" "TRUE"
    "ISLOGICAL" "value" "whether it is true or false" "=ISLOGICAL(3)" "FALSE"
    "ISERROR" "value" "whether it is an error" "=ISERROR(1/0)" "TRUE"
    "ISNA" "value" "whether nothing was found" "=ISNA(MATCH(5, A1:A2, 0)) with A1:A2 = 3, 4" "TRUE"
    "ISEVEN" "number" "whether a number is even" "=ISEVEN(7)" "FALSE"
    "ISODD" "number" "whether a number is odd" "=ISODD(7)" "TRUE"
    "N" "value" "a value as a number: true is 1, and a text is 0" "=N(TRUE)" "1"
    "NA" "" "the error for a missing value" "=IFNA(NA(), \"gap\")" "gap"
];

/// Groups of words that a wish has to have, with | between those that mean the same; `!` in front: none of these. Then what it
/// does, and a formula whose 5 can become the number of the question.
pub struct Wish {
    pub words: &'static str,
    pub does: &'static str,
    pub example: &'static str,
    pub gives: &'static str,
}
macro_rules! wishes { ($($w:literal $d:literal $e:literal $g:literal)*) => { &[$(Wish { words: $w, does: $d, example: $e, gives: $g }),*] } }
pub const WISHES: &[Wish] = wishes![
    "count greater|more|above|over|larger|bigger|exceeding" "count the cells above a number" "=COUNTIF(A1:A5, \">5\") with A1:A5 = 3, 7, 9, 2, 6" "3"
    "count less|smaller|below|under|fewer" "count the cells below a number" "=COUNTIF(A1:A5, \"<5\") with A1:A5 = 3, 7, 9, 2, 6" "2"
    "count positive|positives" "count the cells above 0" "=COUNTIF(A1:A5, \">0\") with A1:A5 = 3, -7, 9, 0, -6" "2"
    "count negative|negatives" "count the cells below 0" "=COUNTIF(A1:A5, \"<0\") with A1:A5 = 3, -7, 9, 0, -6" "2"
    "count between" "count the cells between two numbers" "=COUNTIFS(A1:A5, \">=3\", A1:A5, \"<=7\") with A1:A5 = 3, 7, 9, 2, 6" "3"
    "count text|word|containing|contain|contains|equal|equals|specific" "count the cells with a certain text in them" "=COUNTIF(A1:A4, \"*tea*\") with A1:A4 = green tea, milk, tea, salt" "2"
    "count empty|blank !not,non" "count empty cells" "=COUNTBLANK(A1:A5) with A1:A3 = 3, tea, 9" "2"
    "count not|non|nonempty|filled empty|blank|cells|filled|nonempty" "count the cells that are not empty" "=COUNTA(A1:A5) with A1:A3 = 3, tea, 9" "3"
    "count different|unique|distinct" "count different values" "=SUMPRODUCT(1/COUNTIF(A1:A4, A1:A4)) with A1:A4 = tea, milk, tea, salt" "3"
    "sum|add|total positive|positives" "add only the numbers above 0" "=SUMIF(A1:A5, \">0\") with A1:A5 = 3, -7, 9, 0, -6" "12"
    "sum|add|total negative|negatives" "add only the numbers below 0" "=SUMIF(A1:A5, \"<0\") with A1:A5 = 3, -7, 9, 0, -6" "-13"
    "sum|add|total greater|more|above|over|larger|bigger|exceeding" "add the numbers above a number" "=SUMIF(A1:A5, \">5\") with A1:A5 = 3, 7, 9, 2, 6" "22"
    "sum|add|total less|smaller|below|under" "add the numbers below a number" "=SUMIF(A1:A5, \"<5\") with A1:A5 = 3, 7, 9, 2, 6" "5"
    "sum|add|total if|condition|category|matching|where|criteria" "add the numbers of the rows that fit" "=SUMIF(A1:A4, \"tea\", B1:B4) with A1:A4 = tea, milk, tea, salt; B1:B4 = 3, 1, 4, 2" "7"
    "sum|add|total column|cells|range|numbers !if,greater,less" "add a column" "=SUM(A1:A3) with A1:A3 = 3, 7, 9" "19"
    "running|cumulative total|sum" "a running total; copy the formula down" "=SUM(A$1:A2) with A1:A3 = 3, 7, 9" "10"
    "average|mean !if,weighted,without,ignoring" "the mean of a range" "=AVERAGE(A1:A3) with A1:A3 = 3, 7, 8" "6"
    "average|mean if|where|condition" "the mean of the rows that fit" "=AVERAGEIF(A1:A3, \"tea\", B1:B3) with A1:A3 = tea, tea, milk; B1:B3 = 4, 6, 9" "5"
    "average|mean without|ignoring|ignore|excluding|except zero|zeros|0" "the mean without the zeros" "=AVERAGEIF(A1:A4, \"<>0\") with A1:A4 = 0, 4, 6, 0" "5"
    "weighted average|mean" "a weighted mean, with the weights in the second column" "=SUMPRODUCT(A1:A2, B1:B2)/SUM(B1:B2) with A1:A2 = 80, 90; B1:B2 = 1, 3" "87.5"
    "percentage|percent|% !change,increase,decrease,growth,difference,tax,vat,off,discount,more,less,add,subtract,reduce,raise" "what share one number is of another; show it as percent" "=A1/B1 with A1 = 30; B1 = 120" "0.25"
    "percentage|percent|% change|increase|decrease|growth|difference" "the change from the first to the second; show it as percent" "=(B1-A1)/A1 with A1 = 80; B1 = 100" "0.25"
    "add|increase|raise percent|percentage|%|tax|vat" "a number with so many percent more" "=A1*(1+5%) with A1 = 200" "210"
    "subtract|discount|reduce|off percent|percentage|%|discount" "a number with so many percent off" "=A1*(1-5%) with A1 = 200" "190"
    "round nearest|decimals|places|cents|number|up|down !up,down" "round to two places" "=ROUND(A1, 2) with A1 = 2.675" "2.68"
    "round up" "round up to a whole number" "=ROUNDUP(A1, 0) with A1 = 2.1" "3"
    "round down" "round down to a whole number" "=ROUNDDOWN(A1, 0) with A1 = 2.9" "2"
    "age birth|birthday|birthdate|age|date" "full years between two dates" "=DATEDIF(A1, B1, \"Y\") with A1 = 1990-05-17; B1 = 2026-05-16" "35"
    "hours|hour|time|overtime|timesheet worked|work|between|difference|total|start|decimal !days" "the hours between two times as a number; without *24 they are shown as 8:30" "=(B1-A1)*24 with A1 = 8:30; B1 = 17:00" "8.5"
    "days between !working,business,work" "days between two dates" "=B1-A1 with A1 = 2026-01-01; B1 = 2026-12-25" "358"
    "working|work|business days|day" "working days between two dates, with both ends" "=NETWORKDAYS(A1, B1) with A1 = 2026-12-21; B1 = 2026-12-31" "9"
    "months between" "full months between two dates" "=DATEDIF(A1, B1, \"M\") with A1 = 2026-01-15; B1 = 2026-12-25" "11"
    "add months" "the same day some months later" "=EDATE(A1, 5) with A1 = 2026-01-31" "2026-06-30"
    "last|end month" "the last day of the month" "=EOMONTH(A1, 0) with A1 = 2028-02-10" "2028-02-29"
    "weekday|day week|weekday|name" "the name of the day of the week" "=TEXT(A1, \"dddd\") with A1 = 2026-12-25" "Friday"
    "combine|join|merge|concatenate|put cells|text|names|name|columns|together|two" "join two cells with a space between them" "=A1&\" \"&B1 with A1 = Ada; B1 = Lovelace" "Ada Lovelace"
    "concatenate|concat|join|merge" "join two cells with a space between them" "=A1&\" \"&B1 with A1 = Ada; B1 = Lovelace" "Ada Lovelace"
    "index match" "find a value and take the cell beside it, also to the left" "=INDEX(A1:A3, MATCH(\"tea\", B1:B3, 0)) with A1:A3 = 1.2, 3.5, 0.9; B1:B3 = milk, tea, salt" "3.5"
    "first name|word" "the first word of a cell" "=LEFT(A1, FIND(\" \", A1)-1) with A1 = Ada Lovelace" "Ada"
    "last word" "the last word of a cell" "=TRIM(RIGHT(SUBSTITUTE(A1, \" \", REPT(\" \", 99)), 99)) with A1 = Ada King Lovelace" "Lovelace"
    "last|second|family name" "what stands behind the first space, so a second first name comes with it" "=MID(A1, FIND(\" \", A1)+1, 99) with A1 = Ada Lovelace" "Lovelace"
    "remove|delete|trim|extra spaces|space|blanks" "take away spaces that are too many" "=TRIM(A1) with A1 = a   b" "a b"
    "replace|substitute|change text|character|word|letter|commas" "put one text in the place of another" "=SUBSTITUTE(A1, \"-\", \"/\") with A1 = 1-2-3" "1/2/3"
    "convert|change|turn text number|numbers" "make a number of a text" "=VALUE(A1) with A1 = '1250" "1250"
    "look|lookup|find|search|vlookup value|table|price|column|another|row !largest,smallest,duplicates,duplicate" "find a value and take the cell beside it" "=VLOOKUP(\"tea\", A1:B3, 2, FALSE) with A1:A3 = milk, tea, salt; B1:B3 = 1.2, 3.5, 0.9" "3.5"
    "largest|highest|biggest|maximum|max !second,third,name" "the largest number" "=MAX(A1:A4) with A1:A4 = 3, 7, 9, 2" "9"
    "smallest|lowest|minimum|min !second,third,name" "the smallest number" "=MIN(A1:A4) with A1:A4 = 3, 7, 9, 2" "2"
    "second largest|highest|biggest" "the second largest number" "=LARGE(A1:A4, 2) with A1:A4 = 3, 7, 9, 2" "7"
    "rank|ranking" "the place of a number in a column" "=RANK(A1, A$1:A$4) with A1:A4 = 7, 3, 9, 2" "2"
    "duplicates|duplicate|repeated|twice" "whether a value comes more than once; copy the formula down" "=COUNTIF(A$1:A$4, A1)>1 with A1:A4 = tea, milk, tea, salt" "TRUE"
    "if|test greater|more|above|over|then|else|yes|condition !sum,add,total,count,average,mean" "one text or another, as a condition holds" "=IF(A1>5, \"yes\", \"no\") with A1 = 7" "yes"
    "grade|grades|letter grade|grades|score|marks" "a grade from points" "=IFS(A1>=90, \"A\", A1>=70, \"B\", TRUE, \"C\") with A1 = 72" "B"
    "hide|ignore|avoid|handle|error|errors|#div/0! error|errors|division|zero|#div/0!" "show something else in place of an error" "=IFERROR(A1/B1, \"\") with A1 = 5; B1 = 2" "2.5"
    "loan|mortgage|monthly|payment payment|repayment|loan" "the monthly payment of a loan of 200000 at 5 % over 30 years" "=ROUND(PMT(5%/12, 30*12, -200000), 2)" "1073.64"
    "compound interest" "1000 after 10 years at 5 %" "=ROUND(1000*(1+5%)^10, 2)" "1628.89"
    "standard deviation|error|dev" "the standard deviation of a sample" "=STDEV(A1:A3) with A1:A3 = 2, 4, 6" "2"
    "square root" "the square root" "=SQRT(A1) with A1 = 2.25" "1.5"
    "power|squared|square|cube|exponent !root" "a power" "=A1^2 with A1 = 3" "9"
    "multiply|times|product" "multiply two cells" "=A1*B1 with A1 = 3; B1 = 4" "12"
    "divide|division !error,zero" "divide one cell by another" "=A1/B1 with A1 = 3; B1 = 4" "0.75"
    "subtract|minus !percent,percentage,%,discount" "take one cell from another" "=A1-B1 with A1 = 9; B1 = 4" "5"
];
/// The wish that fits best: all of its groups have to be there, and of two that fit the one with more groups is meant.
pub fn wish(t: &str) -> Option<&'static Wish> {
    let low = t.to_lowercase();
    let w: Vec<&str> = low.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).collect();
    // A cell with "to count" has "count"; plural and singular are the same
    let has = |x: &str| w.iter().any(|w| *w == x || w.strip_suffix('s') == Some(x) || w.strip_suffix("ing").is_some_and(|w| w == x || x.strip_suffix('e') == Some(w)));
    let fits = |s: &Wish| {
        let mut g: Vec<&str> = s.words.split(' ').collect();
        if let Some(no) = g.last().and_then(|l| l.strip_prefix('!')) { if no.split(',').any(has) { return None } g.pop(); }
        g.iter().all(|g| g.split('|').any(has)).then_some(g.len())
    };
    let v: Vec<(usize, &Wish)> = WISHES.iter().filter_map(|s| Some((fits(s)?, s))).collect();
    let most = v.iter().map(|x| x.0).max()?;
    v.iter().find(|x| x.0 == most).map(|x| x.1)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::given;
    #[test]
    fn every_example_gives_what_it_says() {
        let mut wrong = vec![];
        for (n, e, g) in ALL.iter().map(|h| (h.name, h.example, h.gives)).chain(WISHES.iter().map(|w| (w.does, w.example, w.gives))) {
            let got = given::ask(e).map_or("nothing".into(), |v| v.shown());
            if got != g || !(n.contains(' ') || e.contains(&format!("{n}("))) { wrong.push(format!("{e}: {got}, not {g}")) }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
    #[test]
    fn a_wish_finds_its_formula() {
        for (q, f) in [("count cells greater than 5", "COUNTIF(A1:A5, \">5"), ("sum a column", "SUM("), ("sum only the positive cells in A1:A10", "SUMIF(A1:A5, \">0"), ("count negative numbers", "COUNTIF(A1:A5, \"<0"), ("sum if another column says tea", "SUMIF("), ("calculate age from date of birth", "DATEDIF"), ("combine two cells", "&"), ("percentage change", "(B1-A1)/A1"), ("round up", "ROUNDUP"), ("calculate percentage", "=A1/B1"), ("add 5% tax", "(1+5%)"), ("count unique values", "SUMPRODUCT"), ("find the second largest number", "LARGE"), ("weighted average", "SUMPRODUCT(A1:A2"), ("days between two dates", "B1-A1"), ("remove extra spaces", "TRIM"), ("count not empty cells", "COUNTA"), ("count blank cells", "COUNTBLANK"), ("get the first name", "LEFT"), ("average without zeros", "\"<>0\""), ("working days between two dates", "NETWORKDAYS")] {
            assert!(wish(q).is_some_and(|w| w.example.contains(f)), "{q}: {:?}", wish(q).map(|w| w.example));
        }
        assert!(wish("bake a cake").is_none());
    }
}
