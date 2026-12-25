//! A question beside a pasted table. The table is read first, and the words of the question are then held against its columns and
//! values. Every word has to mean something: a question that is understood in part is not answered.
use crate::base::*;
use crate::words::{split, Reader, STATISTICS};
use quod_area::tables::Table;
use quod_area::{fold, say, Cx, No, Out, Say, R};
use quod_expr::Expr;

/// What is said about the text itself, so that nothing has to be guessed when it is read.
const SAID: &[(&str, &str, &str)] = &[
    ("decimal comma", "Decimal", "\",\""), ("comma is decimal", "Decimal", "\",\""), ("decimal point", "Decimal", "\".\""), ("thousands comma", "Decimal", "\".\""),
    ("day first", "DayFirst", "True"), ("days first", "DayFirst", "True"), ("dd/mm/yyyy", "DayFirst", "True"), ("month first", "DayFirst", "False"), ("months first", "DayFirst", "False"), ("mm/dd/yyyy", "DayFirst", "False"),
    ("no header", "Header", "False"), ("no headers", "Header", "False"), ("no heading", "Header", "False"), ("no headings", "Header", "False"), ("without header", "Header", "False"), ("without headings", "Header", "False"), ("with header", "Header", "True"), ("with headings", "Header", "True"),
];
const FORMATS: &[&str] = &["json", "csv", "tsv", "markdown", "html", "xml", "latex", "tex", "xlsx", "excel"];
const POLITE: &[&str] = &["please", "can you", "could you", "would you", "i want", "i need", "i would like", "to know", "to see", "tell", "show", "give", "find", "get", "calculate", "compute", "work out", "determine", "me", "us", "create", "make", "draw", "display", "what is", "what are", "what was", "what were", "whats", "what's", "the", "a", "an", "just", "also", "now"];
const BEHIND: &[&str] = &["please", "of this table", "of the table", "in this table", "in the table", "from this table", "from the table", "of these data", "in the data", "in this data", "of the data", "in total", "altogether", "overall", "are there", "is there", "there are", "do we have", "do i have", "?", "!", ".", ":", ";"];
const WHOLE: &[&str] = &["this table", "the table", "table", "this", "it", "these", "the data", "this data", "these data", "data", "everything", "all"];

/// The head of the question.
#[derive(Debug, Default, PartialEq)]
enum Head {
    /// The rows, with these columns or all
    #[default]
    Rows,
    Figures(Vec<(&'static str, String)>),
    /// The value itself, of the one row that is meant
    Value(String),
    Part,
    /// A function that takes the table and these
    Call(&'static str, Vec<Expr>),
    Cross(&'static str, String),
    Column(String, String),
}
#[derive(Default)]
struct Plan {
    head: Head,
    tests: Vec<Expr>,
    /// year, quarter, month and weekday, taken from a column of dates
    dates: Vec<(String, &'static str)>,
    by: Vec<String>,
    columns: Vec<String>,
    distinct: bool,
    /// A column that is worked out first
    made: Option<(String, String)>,
    sort: Vec<(String, bool)>,
    first: Option<i64>,
    /// So many rows with the most or least of it
    top: Option<(i64, String, bool)>,
    chart: Option<&'static str>,
    against: String,
}
type Read<T> = Result<T, Say>;

const CHARTS: &[(&str, &str)] = &[("bar chart", "bars"), ("bar graph", "bars"), ("bar plot", "bars"), ("column chart", "bars"), ("bars", "bars"), ("line chart", "line"), ("line graph", "line"), ("line plot", "line"), ("scatter chart", "points"), ("scatter plot", "points"), ("scatterplot", "points"), ("dot plot", "points"), ("point chart", "points"), ("pie chart", "pie"), ("pie", "pie"), ("histogram", "histogram"), ("box plot", "box"), ("boxplot", "box"), ("chart", ""), ("graph", ""), ("plot", ""), ("diagram", "")];

impl Reader<'_> {
    /// A statistic, unless the word is the name of a column: "sort by total" after a column total was made.
    fn stat(&mut self) -> Option<&'static str> {
        let from = self.k;
        let w = self.one(STATISTICS)?;
        let k = self.k;
        let said = self.w[from..k].iter().map(|w| &w.w[..]).collect::<Vec<_>>().join(" ");
        if self.t.columns.iter().any(|c| plain(&c.name) == said) {
            let more = self.at("of") || self.column().is_some();
            self.k = if more { k } else { from };
            return Some(w).filter(|_| more);
        }
        Some(w)
    }
    /// "cheapest first": by which column, and does it go down?
    fn first(&mut self) -> Option<(usize, bool)> {
        let from = self.k;
        let a = self.adjective(false);
        if a.is_some() && self.eat("first") { return a.map(|a| (a.0, a.1)) }
        self.k = from;
        None
    }
    fn name(&self, c: usize) -> String {
        self.t.columns[c].name.clone()
    }
    fn many(&mut self) -> Option<i64> {
        const N: [&str; 10] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
        let w = self.see(0);
        let n = w.parse::<i64>().ok().filter(|n| *n > 0).or_else(|| N.iter().position(|x| *x == w).map(|k| k as i64 + 1));
        if n.is_some() { self.k += 1 }
        n
    }
    /// A column, or the part of the only column of dates that these words ask for.
    fn group(&mut self, p: &mut Plan) -> Read<Option<String>> {
        if let Some(c) = self.column() {
            return Ok(Some(self.name(c)));
        }
        let from = self.k;
        self.any(&["the"]);
        let what = self.one(&[("year", "year"), ("years", "year"), ("quarter", "quarter"), ("quarters", "quarter"), ("month", "month"), ("months", "month"), ("weekday", "weekday"), ("weekdays", "weekday"), ("day of the week", "weekday"), ("day of week", "weekday")]);
        let Some(what) = what else { self.k = from; return Ok(None) };
        let days: Vec<&str> = self.t.columns.iter().filter(|c| c.kind == "date").map(|c| c.name.as_str()).collect();
        match days[..] {
            [d] => { p.dates.push((d.into(), what)); Ok(Some(what.into())) }
            [] if self.t.columns.iter().any(|c| c.kind == "text" && twofold(c)) => {
                Err(two_ways(self.t.columns.iter().find(|c| c.kind == "text" && twofold(c)).map_or("", |c| &c.name)))
            }
            [] => Err(say!("The table has no column {name}, and no column of dates from which it could be taken. It has {names}", name = what, names = names(self.t))),
            _ => Err(say!("Several columns hold dates: {names}. Take the {what} of one of them first", names = days.join(", "), what)),
        }
    }
    fn groups(&mut self, p: &mut Plan) -> Read<Vec<String>> {
        let mut v = vec![];
        loop {
            let from = self.k;
            if !v.is_empty() && !self.any(&[", and", ",", "and"]) {
                return Ok(v);
            }
            self.any(&["by", "per", "for each", "each"]);
            match self.group(p)? { Some(g) => v.push(g), None => { self.k = from; return Ok(v) } }
        }
    }
    /// "average price", "mean, median and maximum of age", "total price and average age"
    fn figures(&mut self, p: &mut Plan) -> Read<Option<Vec<(&'static str, String)>>> {
        let mut out = vec![];
        loop {
            let from = self.k;
            if !out.is_empty() && !self.any(&[", and", ",", "and"]) {
                break;
            }
            self.skip(&["the", "a"]);
            let mut what = vec![];
            while let Some(w) = self.stat() {
                what.push(w);
                let k = self.k;
                if !self.any(&[", and", ",", "and"]) || { let j = self.k; let ok = self.stat().is_some(); self.k = j; !ok } { self.k = k; break }
            }
            if what.is_empty() {
                // "average price and age": another column with the same statistic
                if let (Some((w, _)), Some(c)) = (out.last().cloned(), self.column()) {
                    if w != "count" { out.push((w, self.name(c))); continue }
                }
                self.k = from;
                break;
            }
            self.skip(&["value of", "values of", "number of", "of", "the", "in", "for"]);
            if what == ["share"] { self.skip(&["total", "sum of", "all", "the"]); }
            let counts = what == ["count"];
            if counts && self.any(&["different", "distinct", "unique"]) {
                let Some(c) = self.column() else { return Err("Say of which column the different values are counted".into()) };
                out.push(("different", self.name(c)));
                continue;
            }
            if counts && self.any(&["missing", "empty", "blank"]) {
                self.any(&["values", "value", "cells", "entries"]);
                self.any(&["in", "of", "for"]);
                match self.column() { Some(c) => out.push(("missing", self.name(c))), None if out.is_empty() => { p.head = Head::Call("MissingSummary", vec![]); return Ok(None) } None => return Err("Say in which column".into()) }
                continue;
            }
            if counts && self.any(&["duplicates", "duplicate rows", "duplicated rows", "repeated rows"]) {
                p.head = Head::Call("DuplicateRows", vec![]);
                return Ok(None);
            }
            let rows = self.rows_word();
            let c = if rows { None } else { self.column() };
            for w in what {
                match (c, w) {
                    (Some(c), _) => out.push((w, self.name(c))),
                    (None, "count" | "share") => out.push((w, "rows".into())),
                    (None, _) => {
                        // Without a name it is the only column of numbers, or there is a word that means nothing
                        let unnamed = rows || self.end() || ["by", "per", "for", "in", "where", "with", "of"].contains(&self.see(0)) || WHOLE.iter().any(|x| self.eat(x)) || ROWS_OF.contains(&self.see(0));
                        if !unnamed {
                            return Err(say!("The table has no column {w}. It has {names}", w = shown(&self.w[self.k].raw), names = names(self.t)));
                        }
                        out.push((w, String::new()));
                    }
                }
            }
        }
        Ok(Some(out).filter(|v| !v.is_empty()))
    }
    /// "with the highest price", "is the oldest", "costs the most"
    fn extreme(&mut self) -> Option<(String, bool)> {
        let from = self.k;
        self.skip(&["with", "is", "are", "was", "has", "have", "had", "scored", "scores", "earned", "earns", "made", "makes", "got", "gets", "sold", "ran", "won", "that has", "that have", "who has", "who is", "who are", "that is", "which has", "which is", "the"]);
        if let Some((c, large, w)) = self.adjective(false) {
            let name = self.name(c);
            if !fold(w).contains(&fold(&name)) {
                self.notes.push(say!("“{w}” is read as the {side} {name}", w, side = if large { "largest" } else { "smallest" }, name = name.clone()));
            }
            return Some((name, !large));
        }
        let what = self.one(&[("highest", "+"), ("largest", "+"), ("biggest", "+"), ("greatest", "+"), ("maximum", "+"), ("max", "+"), ("most", "+"), ("best", "+"), ("worst", "-"), ("latest", "+"), ("lowest", "-"), ("smallest", "-"), ("least", "-"), ("fewest", "-"), ("minimum", "-"), ("min", "-"), ("earliest", "-")]);
        let best = self.w.get(self.k.wrapping_sub(1)).is_some_and(|w| matches!(&w.w[..], "best" | "worst"));
        if let (Some(w), Some(c)) = (what, { self.any(&["value of"]); self.column() }) {
            if best {
                // The best price is the lowest, and the best time too
                let small = ["price", "cost", "time", "duration", "errors", "rank", "place", "position"].iter().any(|n| called(&self.name(c), &[n]));
                self.notes.push(say!("“Best” is read as the {side} {name}", side = if small { "smallest" } else { "largest" }, name = self.name(c)));
                return Some((self.name(c), (w == "-") != small));
            }
            return Some((self.name(c), w == "-"));
        }
        self.k = from;
        None
    }
    fn sorting(&mut self, p: &mut Plan) -> bool {
        let from = self.k;
        self.any(&["and", ",", "then"]);
        let rank = self.at("rank") || self.at("ranked");
        self.skip(&["sort", "sorted", "order", "ordered", "rank", "ranked", "arrange", "arranged", "in order", "alphabetically", "it", "this", "them", "rows", "the rows", "the table", "table", "the data", "data"]);
        if self.k == from {
            return false;
        }
        if let Some((c, large)) = self.first() {
            p.sort = vec![(self.name(c), large)];
            return true;
        }
        let whole = self.one(&[("descending", "-"), ("ascending", "+"), ("backwards", "-")]);
        self.any(&["by", "on", "according to", "of"]);
        let down = |r: &mut Self| {
            r.any(&[",", "in", "from", "with"]);
            r.any(&["the"]);
            if let Some((_, large)) = r.first() { return Some(if large { "-" } else { "+" }) }
            r.one(&[("descending order", "-"), ("descending", "-"), ("desc", "-"), ("decreasing order", "-"), ("decreasing", "-"), ("largest first", "-"), ("highest first", "-"), ("biggest first", "-"), ("newest first", "-"), ("latest first", "-"), ("most first", "-"), ("high to low", "-"), ("largest to smallest", "-"), ("highest to lowest", "-"), ("newest to oldest", "-"), ("z to a", "-"), ("down", "-"), ("backwards", "-"), ("reverse order", "-"),
                ("ascending order", "+"), ("ascending", "+"), ("asc", "+"), ("increasing order", "+"), ("increasing", "+"), ("smallest first", "+"), ("lowest first", "+"), ("oldest first", "+"), ("earliest first", "+"), ("low to high", "+"), ("smallest to largest", "+"), ("lowest to highest", "+"), ("oldest to newest", "+"), ("a to z", "+"), ("alphabetically", "+"), ("up", "+")])
        };
        let mut v = vec![];
        loop {
            let k = self.k;
            if !v.is_empty() && !self.any(&[", then by", "and then by", "then by", ", and", ",", "and by", "and"]) {
                break;
            }
            let before = self.one(&[("highest", "-"), ("largest", "-"), ("lowest", "+"), ("smallest", "+"), ("descending", "-"), ("ascending", "+")]);
            let what = self.stat();
            self.any(&["of"]);
            let name = match self.column() { Some(c) => self.name(c), None => match what { Some("count") => { self.rows_word(); "rows".into() } _ if what.is_some() => String::new(), _ => { self.k = k; break } } };
            let j = self.k;
            let d = down(self);
            if d.is_none() { self.k = j }
            v.push((what.map_or(name.clone(), |w| if w == "count" { "rows".into() } else { format!("{w} of {name}") }), d.or(before).or(whole).or(Some("-").filter(|_| rank)) == Some("-")));
        }
        if v.is_empty() {
            self.k = from;
            return false;
        }
        p.sort = v;
        true
    }
    /// What may follow the head, in any order. Whatever is left then means nothing.
    fn tail(&mut self, p: &mut Plan) -> Read<()> {
        loop {
            let from = self.k;
            self.skip(BEHIND);
            if self.end() {
                return Ok(());
            }
            if p.by.is_empty() && !matches!(p.head, Head::Cross(..)) && self.any(&["grouped by", "group by", "for each", "for every", "in each", "of each", "in every", "per", "by", "split by", "broken down by", "across", "against", "versus", "vs", "over"]) {
                let sorted = p.sort.is_empty() && self.w.get(self.k.wrapping_sub(2)).is_some_and(|w| w.w == "sort");
                if !sorted {
                    p.by = self.groups(p)?;
                    if !p.by.is_empty() { continue }
                }
                self.k = from;
            }
            if p.sort.is_empty() && self.sorting(p) {
                continue;
            }
            if let Some(e) = self.condition()? {
                p.tests.push(e);
                continue;
            }
            if p.top.is_none() {
                if let Some((c, small)) = self.extreme() {
                    p.top = Some((p.first.take().unwrap_or(1), c, small));
                    continue;
                }
            }
            if p.first.is_none() && p.top.is_none() && self.any(&["only the first", "only the top", "the first", "limit", "top", "first", "limited to"]) {
                if let Some(n) = self.many() {
                    self.rows_word();
                    p.first = Some(n);
                    continue;
                }
            }
            if p.chart.is_none() && self.any(&["as", "in", "with", "and"]) {
                self.any(&["a", "an", "show", "draw", "show as"]);
                self.any(&["a", "an"]);
                if let Some(c) = self.one(CHARTS) {
                    p.chart = Some(c);
                    continue;
                }
            }
            self.k = from;
            self.skip(&["and", ",", "with"]);
            // "who is the oldest" of dates such as 3/4/2010
            if let Some(c) = self.t.columns.iter().find(|c| c.kind == "text" && twofold(c)).filter(|_| self.w.iter().any(|w| ["oldest", "youngest", "earliest", "latest", "newest"].contains(&&w.w[..]))) { return Err(two_ways(&c.name)) }
            return Err(say!("“{w}” is neither a column nor a value of it nor something that can be done here", w = self.w.get(self.k).map_or(String::new(), |w| shown(&w.raw))));
        }
    }
    fn plan(&mut self) -> Read<Plan> {
        let mut p = Plan::default();
        self.skip(POLITE);
        self.head(&mut p)?;
        self.tail(&mut p)?;
        // Nothing that was asked may get lost on the way
        let figures = matches!(p.head, Head::Figures(_));
        if !p.by.is_empty() && !figures && !matches!(p.head, Head::Cross(..)) && p.chart.is_none() && p.top.is_none() {
            return Err(say!("Say what is wanted for each {name}, such as average or total of a column, or how many rows", name = p.by[0].clone()));
        }
        if p.chart.is_some() && p.by.len() > 1 {
            return Err("A chart of a table has one column below. For two of them ask for a pivot, such as pivot of total price by city and year".into());
        }
        let one = matches!(p.head, Head::Value(_) | Head::Part) || figures && p.by.is_empty();
        if one && !matches!(p.head, Head::Value(_)) && p.top.is_some() || one && (!p.sort.is_empty() || p.first.is_some() || p.chart.is_some()) {
            return Err("The answer is one figure, so there is nothing to sort or to choose from. Ask in two steps with “then” between them, such as top 3 by price, then average price".into());
        }
        // A month has several rows, so a chart by month needs one figure for each
        if p.chart.is_some_and(|c| c != "box") && !p.dates.is_empty() && matches!(p.head, Head::Rows) && p.columns.len() == 1 {
            self.notes.push(say!("The values of {name} are added up for each {what}", name = p.columns[0].clone(), what = p.by[0].clone()));
            p.head = Head::Figures(vec![("sum", p.columns.remove(0))]);
        }
        if matches!(p.head, Head::Call(..)) && !p.columns.is_empty() && !p.by.is_empty() {
            return Err("This cannot be done for groups".into());
        }
        Ok(p)
    }
    fn name_or_all(&mut self) -> Vec<Expr> {
        self.any(&["in", "of", "for", "by"]);
        self.skip(&["the"]);
        if WHOLE.iter().any(|w| self.at(w)) && self.column().is_none() { self.any(WHOLE); }
        let v = self.columns();
        if v.is_empty() { vec![] } else { vec![list(v.iter().map(|c| s(&self.t.columns[*c].name)).collect())] }
    }
    fn head(&mut self, p: &mut Plan) -> Read<()> {
        let from = self.k;
        let names = |r: &Self, v: &[usize]| v.iter().map(|c| r.name(*c)).collect::<Vec<_>>();
        // ---------- the whole table ----------
        for (words, f) in [
            (&["summary statistics", "simple statistics", "statistics", "stats", "summary", "summarize", "summarise", "describe", "overview", "averages of all columns", "average of each column", "average of every column", "mean of each column", "averages"][..], "TabularSummary"),
            (&["column names", "names of the columns", "which columns", "what columns", "columns", "column types", "types", "types of the columns", "how was it read", "how were the columns read"][..], "ColumnTypes"),
            (&["transpose", "swap rows and columns", "turn rows into columns", "flip"][..], "TransposeTable"),
            (&["check", "clean", "clean up", "is anything wrong", "is something wrong", "anything wrong", "errors", "mistakes", "problems", "doubtful values", "strange values"][..], "DoubtfulValues"),
            (&["typos", "spelling mistakes", "similar spellings", "misspellings", "similar names", "same names"][..], "SimilarSpellings"),
            (&["duplicates", "duplicate", "duplicated rows", "duplicate rows", "repeated rows", "which rows are duplicates", "which rows are repeated", "are there duplicates", "are there any duplicates", "is there a duplicate", "are there duplicate rows", "are there any duplicate rows", "how many duplicates", "how many duplicate rows", "any duplicates"][..], "DuplicateRows"),
            (&["remove duplicates", "remove duplicate rows", "delete duplicates", "delete duplicate rows", "drop duplicates", "without duplicates", "remove repeated rows", "deduplicate", "dedupe"][..], "DeleteDuplicateRows"),
            (&["remove rows with missing values", "delete rows with missing values", "drop rows with missing values", "remove incomplete rows", "delete incomplete rows", "drop incomplete rows", "remove missing values", "drop missing values", "delete missing values", "remove empty rows", "only complete rows", "complete rows", "rows without missing values"][..], "DropMissingRows"),
            (&["outliers", "find outliers", "unusual values", "extreme values", "are there outliers", "are there any outliers", "which are outliers"][..], "OutlierRows"),
        ] {
            let k = self.k;
            let hit = words.iter().filter(|w| self.at(w)).map(|w| w.split(' ').count()).max();
            // "duplicates" is no order to do anything if there is a column of that name
            if let Some(n) = hit.filter(|_| { let c = self.column(); let own = c.is_some_and(|c| plain(&self.t.columns[c].name) == self.w[k..self.k].iter().map(|w| &w.w[..]).collect::<Vec<_>>().join(" ")); self.k = k; !own }) {
                self.k += n;
                self.any(&["are there", "of", "in"]);
                if !self.any(WHOLE) || f != "TabularSummary" && !self.end() { self.any(WHOLE); }
                let mut a = if matches!(f, "DuplicateRows" | "DeleteDuplicateRows" | "DropMissingRows" | "OutlierRows" | "SimilarSpellings") { self.name_or_all() } else { vec![] };
                if f == "OutlierRows" { a = a.first().and_then(|l| l.args().first().cloned()).into_iter().collect() }
                // A summary of one column has other figures than all of them side by side
                if f == "TabularSummary" { let v = self.columns(); if !v.is_empty() { p.columns = names(self, &v) } }
                p.head = Head::Call(f, a);
                return Ok(());
            }
        }
        // ---------- charts ----------
        self.any(&["plot of", "graph of"]);
        if let Some(c) = self.one(CHARTS) {
            p.chart = Some(c);
            self.skip(&["of", "the", "for", "with"]);
            if self.any(WHOLE) || self.end() {
                return Ok(());
            }
            if let Some(f) = self.figures(p)? {
                p.head = Head::Figures(f);
                return Ok(());
            }
            let v = self.columns();
            if v.is_empty() {
                return Err(say!("Say which column the chart is of. The table has {names}", names = crate::base::names(self.t)));
            }
            p.columns = names(self, &v);
            return Ok(());
        }
        // ---------- columns ----------
        if self.any(&["rename", "rename column", "rename the column", "call"]) {
            if let (Some(c), true) = (self.column(), self.any(&["to", "as", "into"])) {
                let new = self.w[self.k..].iter().map(|w| &w.raw[..]).collect::<Vec<_>>().join(" ");
                if !new.is_empty() {
                    self.k = self.w.len();
                    p.head = Head::Call("RenameColumns", vec![list(vec![Expr::call("Rule", vec![s(&self.name(c)), s(&new)])])]);
                    return Ok(());
                }
            }
            return Err("Write it as rename price to cost".into());
        }
        if self.any(&["replace", "change"]) {
            let old = self.k;
            for (j, c) in self.t.columns.iter().enumerate().filter(|(_, c)| c.kind == "text") {
                self.k = old;
                let to = (self.k..self.w.len()).find(|k| ["with", "by", "to"].contains(&&self.w[*k].w[..])).unwrap_or(self.w.len());
                let word = |a: usize, b: usize| self.w[a..b].iter().map(|w| &w.raw[..]).collect::<Vec<_>>().join(" ");
                if to + 1 < self.w.len() && counted(c).iter().any(|x| x.0 == word(old, to)) {
                    let r = Expr::call("Rule", vec![s(&word(old, to)), s(&word(to + 1, self.w.len()))]);
                    self.k = self.w.len();
                    p.head = Head::Call("ReplaceValues", vec![s(&self.name(j)), list(vec![r])]);
                    return Ok(());
                }
            }
            return Err("No column holds just this text. Write it as replace Pariss with Paris".into());
        }
        let k = self.k;
        if self.any(&["remove", "delete", "drop", "hide"]) {
            if self.any(&["outliers"]) {
                return Err("Numbers far from the others may be right, so nothing is removed for that alone. Ask for the outliers of a column, look at them, and then keep the rows that you want, such as rows with price below 500".into());
            }
            self.skip(&["the", "column", "columns"]);
            let v = self.columns();
            if !v.is_empty() && self.end() {
                p.head = Head::Call("DeleteColumns", vec![list(names(self, &v).iter().map(|n| s(n)).collect())]);
                return Ok(());
            }
            self.k = k + 1;
            self.rows_word();
            if let Some(e) = self.condition()? {
                p.tests.push(list(vec![s("not"), e]));
                return Ok(());
            }
            return Err("Say which columns or which rows are to go, such as remove rows where price is missing".into());
        }
        let k = self.k;
        // total = price * amount, add a column total = price * amount
        self.any(&["add", "insert", "new", "append"]);
        self.skip(&["a", "new", "column", "called", "named"]);
        if let Some(j) = (self.k..self.w.len()).find(|j| self.w[*j].w == "=" || self.k > k && self.w[*j].w == "as").filter(|j| *j > self.k && *j < self.k + 6) {
            let name = self.w[self.k..j].iter().map(|w| &w.raw[..]).collect::<Vec<_>>().join(" ");
            let text = self.w[j + 1..].iter().map(|w| &w.raw[..]).collect::<Vec<_>>().join(" ");
            match crate::sum::read(self.t, &text) {
                Ok(_) if self.k > k || named(self.t, &name).is_none() => { self.k = self.w.len(); p.head = Head::Column(name, text); return Ok(()) }
                Err(m) if self.k > k => return Err(m),
                _ => {}
            }
        } else if self.k > k {
            return Err("Write a new column as total = price * amount".into());
        }
        self.k = k;
        // total of price * amount by city
        if let Some(w) = self.stat() {
            self.any(&["of"]);
            let to = (self.k..self.w.len()).find(|j| ["by", "per", "for"].contains(&&self.w[*j].w[..])).unwrap_or(self.w.len());
            let sum = self.w[self.k..to].iter().map(|w| &w.raw[..]).collect::<Vec<_>>().join(" ");
            if self.w[self.k..to].iter().any(|w| ["*", "+", "/", "times", "-"].contains(&&w.w[..])) && crate::sum::read(self.t, &sum).is_ok() {
                self.k = to;
                p.made = Some((sum.clone(), sum.clone()));
                p.head = Head::Figures(vec![(w, sum)]);
                return Ok(());
            }
        }
        self.k = k;
        // price * amount
        if (k + 1..self.w.len()).any(|j| !self.w[j].quoted && (matches!(&self.w[j].w[..], "*" | "+" | "/" | "^" | "times" | "plus" | "minus" | "divided" | "multiplied"))) {
            let text = self.w[k..].iter().map(|w| &w.raw[..]).collect::<Vec<_>>().join(" ");
            crate::sum::read(self.t, &text)?;
            self.k = self.w.len();
            p.head = Head::Column(text.clone(), text);
            return Ok(());
        }
        // "sum of each row", "average per student" with one column for every subject
        if let Some(w) = self.stat().filter(|w| !matches!(*w, "share" | "count")) {
            self.any(&["of", "for"]);
            let row = self.any(&["each row", "every row", "the rows", "per row", "by row", "across columns", "across the columns", "in each row"]);
            let who = !row && self.any(&["per", "for each", "each", "of each", "by"]) && self.column().is_some_and(|c| {
                let c = &self.t.columns[c];
                c.kind == "text" && counted(c).len() == self.t.rows && self.t.columns.iter().filter(|c| c.kind == "number").count() > 1
            }) || row;
            // The first column holds the names even if it is headed name and the question says student
            let named = !who && { self.k = k; self.stat(); self.any(&["per", "for each", "for every", "of each"]) && self.rows_word() && self.t.columns.iter().filter(|c| c.kind == "number").count() > 1 };
            if (who || named) && self.end() {
                p.head = Head::Call("RowFigures", vec![s(w)]);
                return Ok(());
            }
        }
        self.k = k;
        // ---------- figures about columns ----------
        if self.any(&["correlation between", "correlation of", "correlation", "correlate", "is there a correlation between", "how are"]) {
            let v = self.columns();
            let [a, b] = v[..] else { return Err("A correlation needs two columns, such as correlation of age and income".into()) };
            self.any(&["correlated", "related"]);
            p.head = Head::Call("TabularCorrelation", vec![s(&self.name(a)), s(&self.name(b))]);
            return Ok(());
        }
        if self.any(&["weighted average", "weighted mean", "average", "mean"]) {
            let said = self.k > k + 1;
            self.skip(&["of", "the"]);
            let v = self.columns();
            let by = self.any(&["weighted by", "weighted with", "weighted according to", "by", "with weights", "weights"]).then(|| self.columns()).unwrap_or_default();
            let weighted = by.len() == 1 && self.w.iter().any(|w| w.w == "weighted");
            match (&v[..], &by[..]) {
                ([a], [b]) if said || weighted => { p.head = Head::Call("WeightedAverage", vec![s(&self.name(*a)), s(&self.name(*b))]); return Ok(()) }
                // The only two columns of numbers, one of which has the name of a weight
                ([], []) if said => {
                    let n: Vec<usize> = (0..self.t.columns.len()).filter(|c| self.t.columns[*c].kind == "number").collect();
                    let heavy = |c: &usize| among(&self.name(*c), &["weight", "weights", "credits", "credit", "ects", "amount", "quantity", "count", "number", "hours", "units"]);
                    if let ([a, b], 1) = (&n[..], n.iter().filter(|c| heavy(c)).count()) {
                        let (a, b) = if heavy(b) { (a, b) } else { (b, a) };
                        p.head = Head::Call("WeightedAverage", vec![s(&self.name(*a)), s(&self.name(*b))]);
                        return Ok(());
                    }
                    return Err("Say what is averaged and what the weights are, such as average of grade weighted by credits".into());
                }
                _ if said => return Err("Write it as average of grade weighted by credits".into()),
                _ => self.k = k,
            }
        }
        if self.any(&["fit a line", "line of best fit", "best fit line", "linear regression", "regression line", "regression", "linear fit", "trend line", "trendline"]) {
            self.any(&["of", "for", "to", "through"]);
            let (v, n) = (self.columns(), (0..self.t.columns.len()).filter(|c| self.t.columns[*c].kind == "number").collect::<Vec<_>>());
            let by = self.any(&["against", "by", "over", "on", "versus", "vs"]).then(|| self.columns()).unwrap_or_default();
            let (y, x) = match (&v[..], &by[..], &n[..]) {
                ([y], [x], _) => (*y, *x),
                // Without names the first column lies below, as in every chart
                ([], [], [x, y]) | ([_, _], [], [x, y]) => { self.notes.push(say!("{y} is taken as what depends on {x}", y = self.name(*y), x = self.name(*x))); (*y, *x) }
                _ => return Err("A line needs two columns of numbers, such as regression of pay on age".into()),
            };
            p.head = Head::Call("LineOfBestFit", vec![s(&self.name(y)), s(&self.name(x))]);
            return Ok(());
        }
        // "growth per year", "change of co2 from row to row"
        if self.any(&["growth rate", "growth", "change", "changes", "increase", "percent change", "percentage change"]) {
            self.skip(&["of", "in", "the"]);
            let c = self.column().or_else(|| { let v: Vec<usize> = (0..self.t.columns.len()).filter(|c| self.t.columns[*c].kind == "number" && !among(&self.name(*c), &["year", "id", "month"])).collect(); (v.len() == 1).then(|| v[0]) });
            let sorted = self.any(&["per", "by", "from", "over", "each", "every", "year by year", "month by month"]);
            if sorted { let g = self.column(); if g.is_none() { self.any(&["row to row", "one row to the next", "year to year", "month to month", "year", "month", "row", "day"]); } }
            let Some(c) = c else { return Err("Say of which column, such as growth of sales".into()) };
            p.head = Head::Call("RowChanges", vec![s(&self.name(c))]);
            return Ok(());
        }
        if self.any(&["difference between", "difference of", "gap between"]) {
            let here = self.k;
            let v = if self.any(&["columns", "the columns", "the two columns"]) && self.end() { (0..self.t.columns.len()).filter(|c| self.t.columns[*c].kind == "number").collect() } else { self.k = here; self.columns() };
            if let [a, b] = v[..] {
                let (a, b) = (self.name(a), self.name(b));
                if self.end() && !a.contains('\'') && !b.contains('\'') {
                    self.notes.push(say!("Read as {b} minus {a}. For the other way round write {a} minus {b}", a = a.clone(), b = b.clone()));
                    p.head = Head::Column(format!("{b} - {a}"), format!("{b} - {a}"));
                    return Ok(());
                }
            }
            self.k = here;
            const MOST: &[(&str, &str)] = &[("highest", "+"), ("largest", "+"), ("biggest", "+"), ("maximum", "+"), ("max", "+"), ("lowest", "-"), ("smallest", "-"), ("minimum", "-"), ("min", "-")];
            self.any(&["the"]);
            let a = self.one(MOST);
            self.any(&["and"]);
            self.any(&["the"]);
            if let (Some(a), Some(b)) = (a, self.one(MOST)) {
                self.any(&["value of", "of"]);
                if let Some(c) = self.column().filter(|_| a != b) {
                    p.head = Head::Figures(vec![("range", self.name(c))]);
                    return Ok(());
                }
            }
            return Err("Such a difference is asked for as range of price".into());
        }
        if self.any(&["running total of", "running sum of", "cumulative sum of", "cumulative total of", "running total", "cumulative"]) {
            let only = || { let v: Vec<usize> = (0..self.t.columns.len()).filter(|c| self.t.columns[*c].kind == "number").collect(); (v.len() == 1).then(|| v[0]) };
            let only = only().filter(|_| self.end());
            let Some(c) = only.or_else(|| self.column()) else { return Err("Say of which column, such as running total of sales".into()) };
            p.head = Head::Call("RunningTotal", vec![s(&self.name(c))]);
            return Ok(());
        }
        if self.any(&["pivot table", "pivot", "cross table", "crosstab", "contingency table"]) {
            self.any(&["of", "for", "with"]);
            let (what, of) = match self.figures(p)? { Some(f) if f.len() == 1 => (f[0].0, f[0].1.clone()), Some(_) => return Err("A cross table has one figure in each place".into()), None => ("count", "rows".into()) };
            self.any(&["by", "of", "for", "per", "with"]);
            p.by = self.groups(p)?;
            // Two columns of words and one of numbers leave nothing to choose
            if p.by.is_empty() && self.end() && what == "count" {
                let of = |kind: &str| (0..self.t.columns.len()).filter(|c| self.t.columns[*c].kind == kind).map(|c| self.name(c)).collect::<Vec<_>>();
                if let ([a, b], [n]) = (&of("text")[..], &of("number")[..]) {
                    p.by = vec![a.clone(), b.clone()];
                    p.head = Head::Cross("sum", n.clone());
                    return Ok(());
                }
            }
            if p.by.len() == 1 && self.any(&["against", "and", "by", "versus", "vs", "with", "over"]) { let g = self.groups(p)?; p.by.extend(g) }
            if p.by.len() != 2 {
                return Err("A cross table needs two columns, such as pivot of total price by city and year".into());
            }
            p.head = Head::Cross(what, of);
            return Ok(());
        }
        // ---------- how many ----------
        if self.any(&["how many", "how much is the", "count how many", "what is the number of", "count", "number of"]) {
            self.skip(&["of", "the"]);
            let part = self.any(&["percent", "percent of"]);
            if self.any(&["different", "distinct", "unique"]) {
                let Some(c) = self.column() else { return Err("Say of which column the different values are counted".into()) };
                p.head = Head::Figures(vec![("different", self.name(c))]);
                return Ok(());
            }
            let k = self.k;
            if self.any(&["values are missing", "missing values", "are missing", "missing", "gaps", "values are empty", "empty cells", "blanks", "cells are empty", "values miss"]) {
                self.any(&["are there", "are", "in"]);
                self.any(&["in"]);
                let v = self.columns();
                p.head = if v.is_empty() { self.any(&["each", "every", "per"]); self.any(&["column"]); Head::Call("MissingSummary", vec![]) } else { Head::Figures(names(self, &v).into_iter().map(|n| ("missing", n)).collect()) };
                return Ok(());
            }
            self.k = k;
            p.head = if part { Head::Part } else { Head::Figures(vec![("count", "rows".into())]) };
            if self.rows_word() || self.end() || ["by", "per", "for", "in"].contains(&self.see(0)) {
                self.any(&["are there", "do we have"]);
                self.any(&["are", "is"]);
                return Ok(());
            }
            // "how many are above 30", "how many women", "how many cities"
            self.any(&["are", "is", "have", "were"]);
            if let Some(c) = self.column() {
                self.skip(&["are there", "are"]);
                if self.end() || self.at("in the table") || self.at("in this table") {
                    p.head = Head::Figures(vec![("different", self.name(c))]);
                    self.notes.push(say!("Different values of {name} are counted, and not rows", name = self.name(c)));
                    return Ok(());
                }
                let k = self.k;
                // "how many cities have price above 3" counts rows, "how many age above 30" has the column in the test
                self.any(&["have", "has", "with", "where", "whose", "in", "that"]);
                if self.t.columns[c].kind == "text" && self.k > k { self.k = k; return Ok(()) }
                self.k = k - 1;
                while self.k > from && { let j = self.k; let ok = self.column() == Some(c); let end = self.k; self.k = j; !ok || end != k } { self.k -= 1 }
            }
            return Ok(());
        }
        // "what percent of the total is each", "share of each party": each row or group beside the whole
        let here = self.k;
        self.any(&["what", "which", "the"]);
        if self.any(&["percent", "percentage", "share", "%"]) {
            self.any(&["of total", "of the total", "of the whole", "of all"]);
            let is = self.any(&["is each", "for each", "are they each", "each", "of each", "does each have", "per"]);
            if is {
                let words: Vec<usize> = (0..self.t.columns.len()).filter(|c| self.t.columns[*c].kind == "text").collect();
                let nums: Vec<usize> = (0..self.t.columns.len()).filter(|c| self.t.columns[*c].kind == "number").collect();
                let c = self.column().or(words.first().copied().filter(|_| words.len() == 1));
                if !self.rows_word() { self.any(&["one", "of them", "have", "has"]); }
                if let (Some(c), [n], true) = (c, &nums[..], self.end()) {
                    p.by = vec![self.name(c)];
                    p.head = Head::Figures(vec![("share", self.name(*n))]);
                    return Ok(());
                }
            }
        }
        self.k = here;
        if self.any(&["what percentage of", "what percentage", "which percentage of", "what percent of", "what percent", "what share of", "what fraction of", "percentage of", "share of", "proportion of", "what proportion of", "percent of"]) {
            let k = self.k;
            let rows = self.rows_word();
            self.any(&["is", "are"]);
            if let Some(e) = self.condition()? {
                p.tests.push(e);
                p.head = Head::Part;
                return Ok(());
            }
            self.k = k;
            self.skip(&["the", "total", "sum of", "all"]);
            let of = if rows { self.rows_word(); "rows".into() } else { match self.column() { Some(c) => self.name(c), None => "rows".into() } };
            p.head = Head::Figures(vec![("share", of)]);
            return Ok(());
        }
        // ---------- which rows ----------
        if self.any(&["how much does", "how much do", "how much did"]) {
            if let (Some(e), Some(c)) = (self.condition()?, self.column()) {
                p.tests.push(e);
                p.head = Head::Value(self.name(c));
                return Ok(());
            }
            return Err("Such a question needs a row and a column, such as price of tea".into());
        }
        if let Some((c, large)) = self.first() {
            p.sort = vec![(self.name(c), large)];
            return Ok(());
        }
        if self.any(&["how old is", "how old are"]) {
            let Some(c) = named(self.t, "age") else { return Err("The table has no column age".into()) };
            p.head = Head::Value(self.name(c));
            return Ok(());
        }
        if self.any(&["a random sample of", "random sample of", "sample of", "pick", "choose"]) || self.see(1) == "random" {
            self.any(&["random"]);
            if let Some(n) = self.many() {
                self.any(&["random"]);
                self.rows_word();
                self.any(&["at random", "randomly"]);
                p.head = Head::Call("SampleRows", vec![Expr::from(n)]);
                return Ok(());
            }
        }
        self.k = from;
        if self.any(&["last", "the last", "bottom"]) {
            let n = self.many().unwrap_or(1);
            self.rows_word();
            if self.end() { p.first = Some(-n); return Ok(()) }
            self.k = from;
        }
        // "top 5 by price", "the 3 cheapest", "5 highest prices", "first 10 rows"
        let k = self.k;
        self.skip(&["which", "what", "who", "the", "is", "are"]);
        let low = self.eat("bottom") || self.at("lowest") && self.w.get(self.k + 1).is_some_and(|w| w.raw.bytes().all(|b| b.is_ascii_digit())) && self.eat("lowest");
        let head = low || self.any(&["top", "best", "first", "highest"]);
        if let Some(n) = self.many() {
            if let Some((c, small)) = self.extreme() {
                self.rows_word();
                p.top = Some((n, c, small));
                return Ok(());
            }
            let rows = self.rows_word();
            let j = self.k;
            let c = if rows { None } else { self.column() };
            if (c.is_none() || self.w.get(self.k).is_some_and(|w| w.w != "by") || c.is_some_and(|c| self.t.columns[c].kind != "number")) && self.any(&["by", "with the highest", "with the largest", "with the most", "with most", "with highest"]) {
                // "top 3 cities by total price" puts the cities together first
                let f = self.figures(p)?;
                if let (Some(c), Some(f)) = (c, &f) {
                    p.by = vec![self.name(c)];
                    p.top = Some((n, format!("{} of {}", f[0].0, f[0].1), low));
                    if f[0].0 == "count" { p.top = Some((n, "rows".into(), low)) }
                    p.head = Head::Figures(vec![f[0].clone()]);
                    return Ok(());
                }
                if let Some(y) = self.column() {
                    p.top = Some((n, self.name(y), low));
                    return Ok(());
                }
                return Err(say!("Say by which column. The table has {names}", names = crate::base::names(self.t)));
            }
            if let Some(c) = c.filter(|c| head && self.t.columns[*c].kind == "number") {
                p.by = if self.any(&["by", "per", "in each", "for each", "of each"]) { self.groups(p)? } else { vec![] };
                p.top = Some((n, self.name(c), low));
                return Ok(());
            }
            if head && c.is_none() {
                if low { p.first = Some(-n) } else { p.first = Some(n) }
                return Ok(());
            }
            self.k = j;
        }
        self.k = k;
        // "which city has the highest average price", "which city has the most rows", "who is the oldest"
        let which = self.any(&["which", "what", "in which", "in what", "who"]);
        let j = self.k;
        self.rows_word();
        let c = if self.k == j { self.column() } else { None };
        if which {
            if let Some(c) = c {
                let k = self.k;
                // "which salary is the highest" asks for the figure, "who earns the most" for the row
                if self.t.columns[c].kind == "number" {
                    self.any(&["is", "was"]);
                    if let Some(side) = self.one(&[("the most", "+"), ("most", "+"), ("the least", "-"), ("least", "-")]) {
                        p.top = Some((1, self.name(c), side == "-"));
                        return Ok(());
                    }
                    self.any(&["the"]);
                    if let Some(w) = self.stat().filter(|w| matches!(*w, "largest" | "smallest")) {
                        p.head = Head::Figures(vec![(w, self.name(c))]);
                        return Ok(());
                    }
                    self.k = k;
                }
                self.skip(&["has", "have", "had", "is", "with", "the", "sold", "sells", "made", "got"]);
                if self.any(&["most common", "most frequent", "commonest", "appears most often", "appears most", "comes most often"]) {
                    p.head = Head::Figures(vec![("most frequent", self.name(c))]);
                    return Ok(());
                }
                if let Some(side) = self.one(&[("highest", "+"), ("largest", "+"), ("biggest", "+"), ("greatest", "+"), ("most", "+"), ("lowest", "-"), ("smallest", "-"), ("fewest", "-"), ("least", "-")]) {
                    let what = self.one(STATISTICS);
                    self.any(&["of"]);
                    let rows = self.rows_word();
                    let y = if rows { None } else { self.column() };
                    let many = { let v = counted(&self.t.columns[c]); v.len() < self.t.rows };
                    let f = match (what, y) {
                        (Some(w), Some(y)) => Some((w, self.name(y))),
                        (_, None) if rows => Some(("count", "rows".to_string())),
                        // The most sales are a sum if the city stands in several rows
                        (None, Some(y)) if side == "+" && many && self.w[self.k.saturating_sub(2)].w == "most" => { self.notes.push(say!("The values of {y} are added up for each {c}", y = self.name(y), c = self.name(c))); Some(("sum", self.name(y))) }
                        _ => None,
                    };
                    if let Some(f) = f {
                        p.by = vec![self.name(c)];
                        p.top = Some((1, if f.0 == "count" { "rows".into() } else { format!("{} of {}", f.0, f.1) }, side == "-"));
                        p.head = Head::Figures(vec![f]);
                        return Ok(());
                    }
                }
                self.k = k;
            }
            if let Some((c, small)) = self.extreme() {
                self.any(&["row", "rows", "of all"]);
                p.top = Some((1, c, small));
                return Ok(());
            }
            self.any(&["has", "have", "is", "are", "was", "were"]);
            let here = self.k;
            if self.any(&["missing", "incomplete", "missing values", "empty"]) && self.end() && here == j {
                p.head = Head::Call("MissingSummary", vec![]);
                return Ok(());
            }
            self.k = here;
            if let Some(e) = self.condition()? { p.tests.push(e) } else { self.k = j; }
            if self.k > j { return Ok(()) }
        }
        self.k = k;
        self.skip(&["the"]);
        // "oldest person", "cheapest product"; "highest price" is a figure and not a row
        if let Some((c, small)) = self.extreme().filter(|_| !["by", "per", "for"].contains(&self.see(0)) && self.w.get(self.k.saturating_sub(1)).is_some_and(|w| named(self.t, &w.w).is_none())) {
            let n = self.many().unwrap_or(1);
            if !self.rows_word() { self.column(); }
            p.top = Some((n, c, small));
            return Ok(());
        }
        self.k = k;
        if let Some(f) = self.figures(p)? {
            p.head = Head::Figures(f);
            // "average age of women", "highest price in Rome": what follows is a condition
            return Ok(());
        }
        if !matches!(p.head, Head::Rows) {
            return Ok(());
        }
        if self.any(&["sorted", "sort", "order", "ordered", "rank", "arrange"]) {
            self.k -= 1;
            if self.sorting(p) { return Ok(()) }
            return Err(say!("Say by which column to sort. The table has {names}", names = crate::base::names(self.t)));
        }
        if self.any(&["missing values", "missing", "what is missing", "gaps", "is anything missing", "is something missing", "are values missing", "are there missing values", "are there any missing values"]) {
            let v = self.columns();
            p.head = if v.is_empty() { Head::Call("MissingSummary", vec![]) } else { Head::Figures(names(self, &v).into_iter().map(|n| ("missing", n)).collect()) };
            return Ok(());
        }
        self.any(&["list of", "list", "keep", "filter", "select", "only", "where", "filter by", "keep only"]);
        self.skip(&["only", "all", "the"]);
        let j = self.k;
        if self.any(&["different", "distinct", "unique", "unique values of", "distinct values of", "different values of", "unique values in"]) {
            self.any(&["values of", "values in", "value of"]);
            let v = self.columns();
            if v.is_empty() {
                return Err("Say of which column the different values are wanted".into());
            }
            p.columns = names(self, &v);
            p.distinct = true;
            return Ok(());
        }
        if self.rows_word() {
            self.any(&["that are", "which are", "who are"]);
            return Ok(());
        }
        // "price above 3" is a test, "price of tea" a value, "city and price" are columns
        if let Some(e) = self.condition()? {
            p.tests.push(e);
            return Ok(());
        }
        self.k = j;
        let v = self.columns();
        if v.is_empty() {
            return Ok(());
        }
        // "sales by month", "price per city" does not say which figure
        if v.len() == 1 && self.t.columns[v[0]].kind == "number" && ["by", "per"].contains(&self.see(0)) || self.at("for each") {
            let n = self.name(v[0]);
            self.notes.push(say!("The question does not say which figure of {n} is meant, so the sum and the average are both here", n = n.clone()));
            p.head = Head::Figures(vec![("sum", n.clone()), ("mean", n)]);
            return Ok(());
        }
        if v.len() == 1 && ["of", "for", "in", "from", "when", "where"].contains(&self.see(0)) {
            p.head = Head::Value(self.name(v[0]));
            return Ok(());
        }
        p.columns = names(self, &v);
        Ok(())
    }
}
/// 01/02/2024 in every row: a date for certain, but which one?
fn two_ways(c: &str) -> Say {
    say!("The dates in {c} can be read with the day first or with the month first, and nothing in the table settles it. Put day first or month first behind the question, with a comma before it", c = c.to_string())
}
fn twofold(c: &quod_area::tables::Column) -> bool {
    let date = |t: &str| { let v: Vec<Option<u32>> = t.split(['/', '.', '-']).map(|p| p.trim().parse().ok()).collect(); matches!(v[..], [Some(1..=12), Some(1..=12), Some(y)] if y > 0) };
    !counted(c).is_empty() && counted(c).iter().all(|x| date(&x.0))
}
const ROWS_OF: &[&str] = crate::words::ROWS;

fn told(q: &str) -> (Vec<Expr>, String) {
    let (mut v, mut rest) = (vec![], vec![]);
    for p in q.split(';').flat_map(|p| p.split(", ")).flat_map(|p| p.split(" and ").map(String::from).collect::<Vec<_>>()) {
        let low = fold(&p);
        match SAID.iter().find(|s| s.0 == low.trim().trim_end_matches(['.', ':'])) { Some(s) => v.push(Expr::call("Rule", vec![Expr::sym(s.1), quod_expr::parse(s.2).unwrap_or_default()])), None => rest.push(p) }
    }
    // What was cut for looking is only used if something was found
    if v.is_empty() { (v, q.into()) } else { (v, rest.join(", ")) }
}
/// "to json", "csv to json", "convert this table into markdown", "as a json file"
fn format(w: &[crate::words::Word], t: &Table) -> Option<String> {
    let v: Vec<&str> = w.iter().map(|w| &w.w[..]).filter(|w| !matches!(*w, "please" | "file" | "format" | "it" | "this" | "table" | "the" | "a" | "an" | "data" | "?" | "." | ":")).collect();
    let f = match v[..] {
        [f] | ["to" | "as" | "into" | "in", f] if FORMATS.contains(&f) => f,
        ["convert" | "turn" | "export" | "save" | "change" | "transform" | "write", "to" | "as" | "into" | "in", f] => f,
        [_, "to" | "into" | "as", f] | [_, _, "to" | "into" | "as", f] if FORMATS.contains(&f) => f,
        _ => return None,
    };
    named(t, f).is_none().then(|| f.to_string())
}
/// Two tables under the question, with an empty line between them.
fn two(t: &str) -> Option<(&str, &str)> {
    let t = t.trim();
    let k = t.find("\n\n").or_else(|| t.find("\n\r\n"))?;
    let (a, b) = (t[..k].trim(), t[k..].trim());
    (a.contains('\n') && b.contains('\n') && !b.contains("\n\n")).then_some((a, b))
}
const JOINS: &[&str] = &["join", "merge", "combine", "match", "connect", "link", "append", "stack"];
pub fn pasted(t: &str) -> Option<Expr> {
    let (q, rest) = t.trim_start().split_once('\n')?;
    let first = fold(q);
    let first = first.split(' ').next()?;
    (JOINS.contains(&first) && two(rest).is_some()).then(|| Expr::call("TabularQuestion", vec![s(q.trim()), s(rest)]))
}
fn import(text: &str, told: &[Expr]) -> Expr {
    Expr::call("SemanticImportString", [s(text)].into_iter().chain(told.iter().cloned()).collect())
}
/// "join by id", "merge the tables on city, keep all rows", "append"
fn joined(cx: &mut Cx, q: &str, a: &str, b: &str) -> R {
    let (l, r) = (cx.value(&import(a, &[]))?, cx.value(&import(b, &[]))?);
    let (lt, rt) = (table(cx, &l)?, table(cx, &r)?);
    let mut p = Reader { t: &lt, w: split(q), k: 0, notes: vec![] };
    let under = p.any(&["append", "stack"]);
    p.any(JOINS);
    p.skip(&["these", "the", "two", "both", "tables", "table", "them", "and"]);
    if under && p.end() {
        return Ok(Out::Done(cx.value(&Expr::call("AppendRows", vec![l, r]))?));
    }
    let mut how = "matching";
    let mut on = vec![];
    while !p.end() {
        if p.any(&["by", "on", "using", "with the same", "where", "along"]) {
            on = p.columns().iter().map(|c| lt.columns[*c].name.clone()).collect();
            if let Some(n) = on.iter().find(|n| named(&rt, n).is_none()) {
                return cx.refuse(No::Input, say!("The second table has no column {n}. It has {names}", n = n.clone(), names = names(&rt)));
            }
            if !on.is_empty() { continue }
        }
        if p.any(&["keep all rows", "all rows", "keep all", "outer", "full", "with all rows"]) { how = "all"; continue }
        if p.any(&["left", "keep all of the first", "all rows of the first"]) { how = "all left"; continue }
        if p.any(&[",", "and", ".", "?"]) { continue }
        return cx.refuse(No::Input, say!("“{w}” is not understood. Two tables are joined with a line such as join by id", w = shown(&p.w[p.k].raw)));
    }
    Ok(Out::Done(cx.value(&Expr::call("JoinTables", vec![l, r, list(on.iter().map(|n| s(n)).collect()), s(how)]))?))
}

/// The call as somebody would write it in a notebook, with the table by a name.
fn step(cx: &mut Cx, f: &str, t: &Expr, rest: Vec<Expr>) -> R<Expr> {
    let v = cx.value(&Expr::call(f, [t.clone()].into_iter().chain(rest.iter().cloned()).collect()))?;
    if cx.explains() {
        let many = |n: usize, w: &str| if n == 1 { format!("1 {w}") } else { format!("{n} {w}s") };
        let to = Table::of(&v).map_or(v.clone(), |t| s(&format!("a table with {} and {}", many(t.rows, "row"), many(t.columns.len(), "column"))));
        cx.step("TableStep", Expr::call(f, [Expr::sym("table")].into_iter().chain(rest).collect()), to);
    }
    Ok(v)
}
/// `TabularQuestion["average price by city", text]`
pub fn question(cx: &mut Cx, a: &[Expr]) -> R {
    let (q, text) = (a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""));
    if q.len() > 2000 {
        return cx.refuse(No::Input, "This question is too long");
    }
    if let Some((x, y)) = two(text).filter(|_| JOINS.contains(&fold(q).split(' ').next().unwrap_or(""))) {
        return joined(cx, q, x, y);
    }
    let (told, q) = told(q);
    let call = import(text, &told);
    let mut words = split(&q);
    while words.last().is_some_and(|w| !w.quoted && matches!(&w.w[..], "?" | "." | "!" | ":" | ";" | ",")) {
        words.pop();
    }
    if words.is_empty() {
        return Ok(Out::Eval(call));
    }
    let mut now = cx.value(&call)?;
    let mut t = table(cx, &now)?;
    cx.spend(1000 * (words.len() * (t.columns.len() + 1)) as u64 + 30 * (t.rows * t.columns.len()) as u64)?;
    if let Some(f) = format(&words, &t) {
        return Ok(Out::Eval(Expr::call("ExportString", vec![now, s(&f)])));
    }
    // "rows with age above 30, then sort by name"
    let mut parts: Vec<Vec<crate::words::Word>> = vec![vec![]];
    for (k, w) in words.iter().enumerate() {
        let then = !w.quoted && (w.w == ";" || w.w == "then" && words.get(k + 1).is_none_or(|n| n.w != "by"));
        if then { parts.push(vec![]) } else if let Some(p) = parts.last_mut() { p.push(w.clone()) }
    }
    for mut w in parts {
        while w.last().is_some_and(|w| !w.quoted && matches!(&w.w[..], "," | "and")) { w.pop(); }
        if w.is_empty() { continue }
        let mut r = Reader { t: &t, w: crate::words::usual(&t, w), k: 0, notes: vec![] };
        let p = match r.plan() {
            Ok(p) => p,
            Err(m) => {
                let first = |k: &str| t.columns.iter().find(|c| c.kind == k).map(|c| c.name.clone());
                let (x, y) = (first("text").or(first("date")).unwrap_or("city".into()), first("number").unwrap_or("price".into()));
                cx.note(say!("These can be asked, for example: average {y} by {x}; rows with {y} above 30; sort by {y}; how many are missing; summary; chart of {y} by {x}; to JSON", x, y));
                return if means_nothing(&m) { cx.refuse(No::Input, say!("The line “{q}” does not say what to do with the table: {why}. The columns are {names}", q = shown(&q), why = m.text(&|e: &Expr| e.to_string()), names = names(&t))) } else { cx.refuse(No::Input, m) };
            }
        };
        let notes = r.notes;
        notes.into_iter().for_each(|n| cx.note(n));
        now = run(cx, now, p)?;
        match Table::of(&now) { Some(x) => t = x, None => break }
    }
    Ok(Out::Done(now))
}
fn means_nothing(m: &Say) -> bool {
    m.text(&|e: &Expr| e.to_string()).ends_with("nor something that can be done here")
}
fn run(cx: &mut Cx, mut t: Expr, p: Plan) -> R<Expr> {
    let some = |v: &[String]| list(v.iter().map(|n| s(n)).collect());
    for (c, what) in &p.dates {
        t = step(cx, "AddDatePart", &t, vec![s(c), s(what)])?;
        cx.note(say!("The {what} is taken from {c}", what = what.to_string(), c = c.clone()));
    }
    let test = match p.tests.len() { 0 => None, 1 => Some(p.tests[0].clone()), _ => Some(list([s("and")].into_iter().chain(p.tests.iter().cloned()).collect())) };
    if let Head::Part = p.head {
        return match test { Some(e) => step(cx, "PartOfRows", &t, vec![e]), None => cx.refuse(No::Input, "Say the part of which rows, such as percent of rows with age above 30") };
    }
    if let Some((name, sum)) = &p.made {
        t = step(cx, "AddColumn", &t, vec![s(name), s(sum)])?;
    }
    if let Some(e) = &test {
        t = step(cx, "SelectRows", &t, vec![e.clone()])?;
    }
    // "Red" and "red" stay apart, because nobody knows whether they are the same, but that has to be said
    if let Some(x) = Table::of(&t) {
        for c in p.by.iter().filter_map(|b| x.column(b)).filter(|c| c.kind == "text") {
            let v = counted(c);
            let twins = v.iter().enumerate().find_map(|(k, a)| v[..k].iter().find(|b| fold(&b.0) == fold(&a.0)).map(|b| (b.0.clone(), a.0.clone())));
            if let Some((a, b)) = twins.filter(|_| v.len() < 2000) { cx.note(say!("{a} and {b} count as two different values of {c}. If they are the same, put replace {b} with {a} before the question, and then", a = shown(&a), b = shown(&b), c = c.name)) }
        }
    }
    let first = |e: &Expr| Table::of(e);
    let figures = matches!(p.head, Head::Figures(_)) && !p.by.is_empty();
    match p.head {
        Head::Rows | Head::Part => {}
        Head::Call(f, a) => {
            if f == "TabularSummary" && !p.columns.is_empty() {
                t = step(cx, "SelectColumns", &t, vec![some(&p.columns)])?;
                // Text has another summary
                if first(&t).is_some_and(|t| t.columns.iter().all(|c| c.kind == "text")) {
                    return step(cx, "TextSummary", &t, vec![]);
                }
            }
            t = step(cx, f, &t, a)?;
        }
        Head::Column(name, text) => t = step(cx, "AddColumn", &t, vec![s(&name), s(&text)])?,
        Head::Cross(w, of) => t = step(cx, "PivotTable", &t, vec![s(w), s(&of), s(&p.by[0]), s(&p.by[1])])?,
        Head::Value(c) => {
            if let Some((n, by, small)) = &p.top {
                t = step(cx, "TopRows", &t, vec![s(by), Expr::from(*n), Expr::bool(*small)])?;
            } else if test.is_none() {
                return cx.refuse(No::Input, say!("Say of which row, such as {c} of what stands in another column", c));
            }
            let Some(x) = first(&t) else { return Ok(t) };
            let c = find(cx, &x, &c)?;
            return match x.rows {
                0 => cx.refuse(No::Undefined, "No row fits that"),
                1 => match c.at(0) { Some(v) => Ok(v), None => cx.refuse(No::Undefined, say!("In that row {name} has no value", name = c.name)) },
                n => { cx.note(say!("{n} rows fit that, so all their values are here", n)); Ok(c.list()) }
            };
        }
        Head::Figures(f) if p.by.is_empty() && f.iter().any(|f| f.0 == "share") => return cx.refuse(No::Input, "A share needs groups or a condition, such as share of price by city, or percentage of rows with age above 30"),
        Head::Figures(f) if p.by.is_empty() && f.len() == 1 => t = step(cx, "TabularStatistic", &t, vec![s(f[0].0), s(&f[0].1)])?,
        Head::Figures(f) => t = step(cx, "AggregateRows", &t, vec![list(f.iter().map(|(w, c)| list(vec![s(w), s(c)])).collect()), some(&p.by)])?,
    }
    let Some(x) = first(&t) else { return Ok(t) };
    if !p.columns.is_empty() && p.chart.is_none() && !x.rows.eq(&0) && p.columns.iter().all(|c| x.column(c).is_some()) {
        // What is sorted by, or where the most is, may be a column that is not asked for
        let mut keep = p.columns.clone();
        keep.extend(p.sort.iter().map(|s| s.0.clone()).chain(p.top.iter().map(|t| t.1.clone())).filter(|c| !p.columns.contains(c)));
        t = step(cx, "SelectColumns", &t, vec![some(&keep)])?;
        if p.distinct { t = step(cx, "DeleteDuplicateRows", &t, vec![])?; }
    }
    if !p.sort.is_empty() {
        let x = table(cx, &t)?;
        // After putting together, "price" is "mean of price"
        let by: Vec<Expr> = p.sort.iter().map(|b| s(&b.0)).collect();
        let _ = finds(cx, &x, &list(by.clone()))?;
        t = step(cx, "TabularSort", &t, vec![list(by), Expr::call("Rule", vec![Expr::sym("Descending"), list(p.sort.iter().map(|b| Expr::bool(b.1)).collect())])])?;
    }
    // Months in the order of the calendar, and not as they come in the table
    if let (Some((_, d)), true, true, None) = (p.dates.first(), p.sort.is_empty(), figures, &p.top) {
        if *d != "weekday" { t = step(cx, "TabularSort", &t, vec![list(p.dates.iter().map(|d| s(d.1)).collect())])?; }
    }
    if let Some((n, by, small)) = p.top {
        // The groups of figures are rows already
        let within = if figures { list(vec![]) } else { some(&p.by) };
        t = step(cx, "TopRows", &t, vec![s(&by), Expr::from(n), Expr::bool(small), within])?;
    }
    if let Some(n) = p.first {
        t = step(cx, "TakeRows", &t, vec![Expr::from(n)])?;
    }
    if let Some(kind) = p.chart {
        let y = p.columns.first().cloned().unwrap_or(p.against);
        let x = p.by.first().or(p.columns.get(1)).cloned().unwrap_or_default();
        t = step(cx, "TabularChart", &t, vec![s(&y), s(&x), s(kind)])?;
    }
    Ok(t)
}
