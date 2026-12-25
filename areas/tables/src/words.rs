//! The words of a question about a table: how it is cut into words, which words stand for a comparison or a statistic, and how
//! a column, a value or a condition is found among them. Names and values come from the table itself.
use crate::base::*;
use quod_area::tables::{Column, Table};
use quod_area::unit::{self, quantity};
use quod_area::{fold, say, Say};
use quod_expr::Expr;

#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    /// Folded, for comparing.
    pub w: String,
    pub raw: String,
    pub quoted: bool,
}
pub fn split(q: &str) -> Vec<Word> {
    let c: Vec<char> = q.chars().map(|c| match c { '“' | '”' => '"', '’' => '\'', c => c }).collect();
    let mut v: Vec<Word> = vec![];
    let mut open = false;
    let mut k = 0;
    while k < c.len() {
        let (x, near) = (c[k], |j: usize| c.get(j).copied().unwrap_or(' '));
        if x == '"' {
            if let Some(n) = c[k + 1..].iter().position(|c| *c == '"') {
                let raw: String = c[k + 1..k + 1 + n].iter().collect();
                v.push(Word { w: fold(&raw), raw, quoted: true });
                (k, open) = (k + n + 2, false);
                continue;
            }
        }
        let digit = |c: char| c.is_ascii_digit();
        // 1,000 is one number, and "Rome, Oslo" are two names
        let inner = open && (x == ',' && digit(near(k - 1)) && (1..4).all(|j| digit(near(k + j))) && !digit(near(k + 4)) || x == '.' && !near(k + 1).is_whitespace() || x == ':' && digit(near(k + 1)));
        let sign = ",;?!<>=≤≥≠()*+^".contains(x) || ".:".contains(x);
        if x.is_whitespace() {
            open = false;
        } else if sign && !inner {
            open = false;
            let two = v.last_mut().filter(|w| !w.quoted && matches!((&w.w[..], x), ("<" | ">" | "=" | "!", '=') | ("<", '>')) && !near(k.max(1) - 1).is_whitespace());
            match two { Some(w) => { w.w.push(x); w.raw.push(x) } None => v.push(Word { w: x.into(), raw: x.into(), quoted: false }) }
        } else {
            if !open {
                v.push(Word { w: String::new(), raw: String::new(), quoted: false });
            }
            if let Some(w) = v.last_mut() { w.raw.push(x) }
            open = true;
        }
        k += 1;
    }
    for w in &mut v {
        if !w.quoted {
            w.w = match &w.w[..] { "" => fold(&w.raw), "≥" => ">=".into(), "≤" => "<=".into(), "≠" | "<>" => "!=".into(), "==" => "=".into(), x => x.into() };
        }
    }
    v
}

/// Usual turns of speech in the order in which the rest reads them: "Eva's salary" is the salary of Eva, "nurses only" are
/// only nurses, "monthly units" are units per month, and "more than 80 in English" is English more than 80.
pub fn usual(t: &Table, mut w: Vec<Word>) -> Vec<Word> {
    let new = |x: &str| Word { w: x.into(), raw: x.into(), quoted: false };
    let is = |w: &[Word], k: usize, x: &str| w.get(k).is_some_and(|w| !w.quoted && w.w == x);
    if is(&w, 0, "add") && is(&w, 1, "up") {
        w.splice(..2, [new("sum"), new("of")]);
    }
    // "group by city and average pay" is average pay by city
    if is(&w, 0, "group") && is(&w, 1, "by") {
        if let Some(k) = (3..w.len()).find(|k| (is(&w, *k, "and") || is(&w, *k, ",")) && STATISTICS.iter().any(|x| is(&w, k + 1, x.0))) {
            let by: Vec<Word> = w.drain(..=k).collect();
            w.push(new("by"));
            w.extend(by[2..k].iter().cloned());
        }
    }
    if w.len() > 1 && is(&w, w.len() - 1, "only") {
        w.rotate_right(1);
    }
    for (said, unit) in [("monthly", "month"), ("yearly", "year"), ("annual", "year"), ("daily", "day")] {
        if let Some(k) = (0..w.len()).find(|k| is(&w, *k, said) && !is(&w, k + 1, "=") && named(t, said).is_none()) {
            w.remove(k);
            w.extend([new("per"), new(unit)]);
        }
    }
    if let Some(k) = w.iter().position(|w| !w.quoted && w.raw.ends_with("'s") && !["what's", "who's", "where's", "that's", "let's", "it's", "there's", "how's"].contains(&&w.raw.to_lowercase()[..])) {
        let name = w.remove(k).raw;
        w.extend([new("of"), split(&name[..name.len() - 2]).pop().unwrap_or(new(""))]);
    }
    for k in (2..w.len()).rev() {
        if !is(&w, k, "in") || !w[k - 1].raw.starts_with(|c: char| c.is_ascii_digit()) { continue }
        let mut r = Reader { t, w: w[..k - 1].to_vec(), k: 0, notes: vec![] };
        let from = (0..k - 1).find(|j| { r.k = *j; r.one(COMPARE).is_some() && r.end() }).filter(|j| *j == 0 || named(t, &w[j - 1].w).is_none());
        r = Reader { t, w: w[k + 1..].to_vec(), k: 0, notes: vec![] };
        if let (Some(from), Some(_)) = (from, r.column().filter(|c| t.columns[*c].kind == "number")) {
            let to = k + 1 + r.k;
            w.remove(k);
            w[from..to - 1].rotate_left(k - from);
        }
    }
    w
}

// ---------- words with a meaning ----------
pub const STATISTICS: &[(&str, &str)] = &[
    ("average", "mean"), ("averages", "mean"), ("avg", "mean"), ("mean", "mean"), ("means", "mean"), ("sum", "sum"), ("sums", "sum"), ("total", "sum"), ("totals", "sum"), ("median", "median"), ("middle value", "median"),
    ("smallest", "smallest"), ("lowest", "smallest"), ("minimum", "smallest"), ("min", "smallest"), ("least", "smallest"), ("earliest", "smallest"), ("largest", "largest"), ("highest", "largest"), ("biggest", "largest"), ("greatest", "largest"), ("maximum", "largest"), ("max", "largest"), ("latest", "largest"), ("most recent", "largest"),
    ("number", "count"), ("count", "count"), ("standard deviation", "standard deviation"), ("deviation", "standard deviation"), ("std", "standard deviation"), ("sd", "standard deviation"), ("stdev", "standard deviation"), ("spread", "range"), ("range", "range"),
    ("first quartile", "first quartile"), ("lower quartile", "first quartile"), ("third quartile", "third quartile"), ("upper quartile", "third quartile"), ("mode", "most frequent"), ("most common", "most frequent"), ("most frequent", "most frequent"), ("commonest", "most frequent"),
    ("percentage", "share"), ("percentages", "share"), ("percent", "share"), ("share", "share"), ("shares", "share"), ("proportion", "share"),
];
/// Words that people use for the rows themselves, if no column has that name.
pub const ROWS: &[&str] = &["rows", "row", "lines", "line", "entries", "entry", "records", "record", "people", "persons", "person", "items", "item", "products", "product", "customers", "customer", "students", "student", "orders", "order", "cases", "case", "ones", "one", "things", "thing", "data", "everyone", "everybody", "everything", "all", "employees", "employee", "users", "user", "members", "member", "cars", "houses", "books", "places", "players", "patients", "children"];
const PEOPLE: &[&str] = &["people", "persons", "everyone", "everybody", "men", "women", "adults"];
const COMPARE: &[(&str, &str)] = &[
    (">=", ">="), ("<=", "<="), ("!=", "!="), (">", ">"), ("<", "<"), ("=", "="), (":", "="),
    ("greater than or equal to", ">="), ("more than or equal to", ">="), ("less than or equal to", "<="), ("smaller than or equal to", "<="), ("no less than", ">="), ("not less than", ">="), ("not below", ">="), ("not under", ">="), ("no more than", "<="), ("not more than", "<="), ("not above", "<="), ("not over", "<="),
    ("greater than", ">"), ("more than", ">"), ("bigger than", ">"), ("larger than", ">"), ("higher than", ">"), ("later than", ">"), ("above", ">"), ("over", ">"), ("exceeding", ">"), ("exceeds", ">"), ("beyond", ">"), ("after", ">"),
    ("less than", "<"), ("smaller than", "<"), ("lower than", "<"), ("fewer than", "<"), ("earlier than", "<"), ("below", "<"), ("under", "<"), ("before", "<"), ("at least", ">="), ("since", ">="), ("from", ">="), ("at most", "<="), ("up to", "<="), ("until", "<="),
    ("not equal to", "!="), ("other than", "!="), ("different from", "!="), ("except", "!="), ("not", "!="), ("isn't", "!="), ("isnt", "!="), ("equal to", "="), ("equals", "="), ("equal", "="), ("exactly", "="),
    ("containing", "contains"), ("contains", "contains"), ("contain", "contains"), ("including", "contains"), ("includes", "contains"), ("include", "contains"),
    ("beginning with", "begins with"), ("begins with", "begins with"), ("begin with", "begins with"), ("starting with", "begins with"), ("starts with", "begins with"), ("start with", "begins with"), ("ending with", "ends with"), ("ending in", "ends with"), ("ends with", "ends with"), ("ends in", "ends with"), ("end with", "ends with"),
];
/// `or more` behind a number makes the end belong to it.
const BEHIND: &[(&str, &str)] = &[("or more", ">="), ("and more", ">="), ("or above", ">="), ("and above", ">="), ("or over", ">="), ("and over", ">="), ("or higher", ">="), ("or older", ">="), ("and older", ">="), ("or later", ">="), ("and later", ">="), ("or less", "<="), ("and less", "<="), ("or below", "<="), ("and below", "<="), ("or under", "<="), ("and under", "<="), ("or lower", "<="), ("or fewer", "<="), ("or younger", "<="), ("and younger", "<="), ("or earlier", "<=")];
const EMPTY: &[&str] = &["missing", "empty", "blank", "unknown", "not known", "not given", "not there", "not present", "not filled"];
const FULL: &[&str] = &["not missing", "not empty", "not blank", "present", "known", "given", "filled", "there"];
/// Adjectives and the columns that they speak about: the most of it, more of it, the columns, and whether that is a large number.
type Adjective = (&'static str, &'static str, &'static [&'static str], bool);
const ADJECTIVES: &[Adjective] = &[
    ("oldest", "older", &["age", "years"], true), ("oldest", "older", &["born", "birthday", "birth", "birthdate", "founded", "built", "year", "date"], false), ("youngest", "younger", &["age", "years"], false), ("youngest", "younger", &["born", "birthday", "birth", "birthdate"], true),
    ("cheapest", "cheaper", &["price", "cost", "costs", "rent", "fee"], false), ("most expensive", "more expensive", &["price", "cost", "costs", "rent", "fee"], true), ("dearest", "dearer", &["price", "cost"], true), ("priciest", "pricier", &["price", "cost"], true), ("least expensive", "less expensive", &["price", "cost", "rent", "fee"], false),
    ("tallest", "taller", &["height", "size"], true), ("shortest", "shorter", &["height", "length", "duration", "distance"], false), ("smallest", "smaller", &["size", "area", "population", "height"], false), ("longest", "longer", &["length", "duration", "distance", "time"], true), ("heaviest", "heavier", &["weight", "mass"], true), ("lightest", "lighter", &["weight", "mass"], false),
    ("fastest", "faster", &["speed", "velocity"], true), ("fastest", "faster", &["time", "duration", "seconds"], false), ("slowest", "slower", &["speed", "velocity"], false), ("slowest", "slower", &["time", "duration", "seconds"], true), ("hottest", "hotter", &["temperature", "temp"], true), ("warmest", "warmer", &["temperature", "temp"], true), ("coldest", "colder", &["temperature", "temp"], false),
    ("richest", "richer", &["income", "salary", "wealth", "gdp"], true), ("biggest", "bigger", &["size", "area", "population", "height"], true), ("largest", "larger", &["size", "area", "population", "height"], true), ("newest", "newer", &["date", "day", "year", "built", "released"], true), ("latest", "later", &["date", "day", "time", "year"], true), ("most recent", "more recent", &["date", "day", "year"], true), ("earliest", "earlier", &["date", "day", "time", "year"], false),
    ("deepest", "deeper", &["depth"], true), ("highest", "higher", &["height", "altitude", "elevation"], true), ("lowest", "lower", &["height", "altitude", "elevation"], false),
];

// ---------- a place in the question ----------
pub struct Reader<'t> {
    pub t: &'t Table,
    pub w: Vec<Word>,
    pub k: usize,
    pub notes: Vec<Say>,
}
type Read<T> = Result<T, Say>;
impl<'t> Reader<'t> {
    pub fn end(&self) -> bool {
        self.k >= self.w.len()
    }
    pub fn see(&self, j: usize) -> &str {
        self.w.get(self.k + j).filter(|w| !w.quoted).map_or("", |w| &w.w)
    }
    /// Is this phrase next? It is not taken.
    pub fn at(&self, p: &str) -> bool {
        p.split(' ').enumerate().all(|(j, x)| self.see(j) == x)
    }
    pub fn eat(&mut self, p: &str) -> bool {
        let ok = self.at(p);
        if ok { self.k += p.split(' ').count() }
        ok
    }
    pub fn any(&mut self, all: &[&str]) -> bool {
        all.iter().any(|p| self.eat(p))
    }
    pub fn skip(&mut self, all: &[&str]) {
        while self.any(all) {}
    }
    /// The longest of the phrases that is next, and what stands beside it.
    pub fn one(&mut self, all: &[(&str, &'static str)]) -> Option<&'static str> {
        let (p, m) = all.iter().filter(|x| self.at(x.0)).max_by_key(|x| x.0.len())?;
        self.k += p.split(' ').count();
        Some(m)
    }
    /// The column that the next words name, the longest name first. "the" before it and "column" behind it say nothing.
    pub fn column(&mut self) -> Option<usize> {
        let from = self.k;
        self.skip(&["the", "its", "their", "column", "each", "every"]);
        for n in (1..=(self.w.len() - self.k).min(6)).rev() {
            if !self.w[self.k + n - 1].w.contains(char::is_alphanumeric) { continue }
            let said = self.w[self.k..self.k + n].iter().map(|w| &w.w[..]).collect::<Vec<_>>().join(" ");
            if let Some(c) = named(self.t, &said) {
                self.k += n;
                self.any(&["column", "columns", "value", "values", "sold"]);
                return Some(c);
            }
        }
        self.k = from;
        None
    }
    pub fn columns(&mut self) -> Vec<usize> {
        let mut v: Vec<usize> = vec![];
        loop {
            let from = self.k;
            if !v.is_empty() && !self.any(&[", and", ",", "and", "then"]) {
                return v;
            }
            self.any(&["by", "per"]);
            match self.column() { Some(c) => if !v.contains(&c) { v.push(c) }, None => { self.k = from; return v } }
        }
    }
    pub fn rows_word(&mut self) -> bool {
        let from = self.k;
        self.skip(&["the", "all", "of"]);
        let ok = ROWS.contains(&self.see(0)) && { let k = self.k; let c = self.column(); self.k = k; c.is_none() };
        if ok { self.k += 1 } else if self.k == from || !ROWS.contains(&self.w[self.k - 1].w.as_str()) { self.k = from; return false }
        true
    }

    // ---------- values ----------
    fn number(&mut self, c: &Column) -> Option<Expr> {
        let w = self.w.get(self.k)?.clone();
        let t = w.raw.as_str();
        let coin = t.chars().next().filter(|c| "$€£".contains(*c));
        let t = coin.map_or(t, |c| &t[c.len_utf8()..]);
        let cut = t.char_indices().find(|(k, c)| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '/') || *c == '-' && *k == 0)).map_or(t.len(), |x| x.0);
        let mut v = unit::typed(&t[..cut])?;
        let mut u = match (&t[cut..], coin) { ("", Some(c)) => c.to_string(), (_, Some(_)) => return None, (r, _) => r.to_string() };
        self.k += 1;
        let times = |u: &str| match u { "k" | "thousand" => 1_000, "million" | "mio" => 1_000_000, "billion" => 1_000_000_000, _ => 1 };
        let mut many = times(&fold(&u));
        if many > 1 { u.clear() } else { many = times(self.see(0)); if many > 1 { self.k += 1 } }
        if many > 1 {
            v = Expr::rat(&exactly(&v)? * &quod_num::Rat::from(many));
        }
        if u.is_empty() {
            let next = self.w.get(self.k).map_or(String::new(), |w| w.raw.clone());
            if !c.unit.is_empty() && !matches!(&next[..], "in" | "a" | "at" | "as") && unit::unit(&next).is_some() && !next.is_empty() {
                u = next;
                self.k += 1;
            } else if ["years", "year", "euros", "euro", "dollars", "points", "pieces", "percent", "hours", "minutes", "days", "people"].contains(&self.see(0)) && named(self.t, self.see(0)).is_none() {
                if c.unit.is_empty() {
                    self.notes.push(say!("{name} has no unit in the table. Its numbers are taken as {u}", name = c.name, u = self.see(0)));
                }
                self.k += 1;
                self.eat("old");
            }
        } else if unit::unit(&u).is_none() {
            self.k -= 1;
            return None;
        }
        Some(quantity(v, &u))
    }
    /// "above average": the average of the same column.
    fn middle(&mut self, c: &Column) -> Option<Expr> {
        let from = self.k;
        self.any(&["the"]);
        let what = self.one(&[("average", "mean"), ("mean", "mean"), ("median", "median")]);
        let mut v: Vec<f64> = c.numbers()?.iter().copied().filter(|x| !x.is_nan()).collect();
        v.sort_by(f64::total_cmp);
        let Some(x) = what.and_then(|w| crate::stat::statistic(w, &v)) else { self.k = from; return None };
        let k = self.k;
        self.any(&["of"]);
        if self.column().is_none_or(|j| self.t.columns[j].name != c.name) { self.k = k; }
        self.notes.push(say!("The {what} of {name} over all rows is {x}", what = what.unwrap_or(""), name = c.name, x = number((x * 1e4).round() / 1e4)));
        Some(quantity(number(x), &c.unit))
    }
    fn date(&mut self) -> Option<Expr> {
        let n = |t: &str| t.parse::<i64>().ok();
        let day = |t: &str| ["st", "nd", "rd", "th"].iter().find_map(|e| t.strip_suffix(e)).unwrap_or(t).parse::<i64>().ok().filter(|d| (1..32).contains(d));
        let year = |t: &str| (t.len() == 4).then(|| n(t)).flatten().filter(|y| *y > 0);
        let from = self.k;
        self.any(&["the"]);
        // A comma may stand before the year: March 5, 2024
        let (a, b) = (self.see(0).to_string(), self.see(1).to_string());
        let comma = (self.see(2) == ",") as usize;
        let c = self.see(2 + comma).to_string();
        let date: Vec<Option<i64>> = a.split('-').map(n).collect();
        let (v, long) = match (&date[..], year(&a), month(&a), day(&a), month(&b), day(&b), year(&c)) {
            ([Some(y), Some(m), Some(d)], ..) if a.len() == 10 => (vec![*y, *m, *d], 1),
            ([Some(y), Some(m)], ..) if a.len() == 7 => (vec![*y, *m], 1),
            (_, Some(y), ..) => (vec![y], 1),
            (_, _, Some(m), _, _, Some(d), Some(y)) => (vec![y, m, d], 3 + comma),
            (_, _, _, Some(d), Some(m), _, Some(y)) => (vec![y, m, d], 3 + comma),
            (_, _, Some(m), ..) if year(&b).is_some() => (vec![year(&b)?, m], 2),
            _ => { self.k = from; return None }
        };
        if v.get(1).is_some_and(|m| !(1..13).contains(m)) || v.get(2).is_some_and(|d| !(1..32).contains(d)) {
            self.k = from;
            return None;
        }
        self.k += long;
        Some(match v[..] { [y] => Expr::from(y), [_, _] => s(&iso(&v)), _ => Expr::call("DateObject", vec![Expr::ints(v)]) })
    }
    /// The longest run of words that is a value of this column.
    fn cell(&mut self, c: &Column) -> Option<Expr> {
        if self.w.get(self.k)?.quoted {
            self.k += 1;
            return Some(s(&self.w[self.k - 1].raw));
        }
        let left = self.w.len() - self.k;
        let all = counted(c);
        for n in (1..=left.min(8)).rev() {
            let said = plain(&self.w[self.k..self.k + n].iter().map(|w| &w.w[..]).collect::<Vec<_>>().join(" "));
            let same = |f: &dyn Fn(&str) -> bool| { let mut v = all.iter().filter(|x| f(&plain(&x.0))); v.next().map(|x| x.0.clone()) };
            // "women" for the value "woman", and "teas" for "tea", if nothing is written just like it
            let one = |x: &str| x == said || n == 1 && said.len() > 3 && (alike(x, &said) || matches!((x, &said[..]), ("woman", "women") | ("man", "men") | ("f" | "female" | "w", "women" | "woman" | "females") | ("m" | "male", "men" | "man" | "males")));
            if let Some(v) = same(&|x| x == said || x.split(' ').collect::<Vec<_>>() == split(&said).iter().map(|w| &w.w[..]).collect::<Vec<_>>()).or_else(|| same(&one)) {
                self.k += n;
                return Some(s(&v));
            }
        }
        None
    }
    /// A value for this column, or what stands there if it is none and `loose` says that it must be one.
    fn value(&mut self, c: &Column, loose: bool) -> Option<Expr> {
        let from = self.k;
        self.skip(&["the", "a", "an"]);
        let v = match c.kind {
            "number" => self.middle(c).or_else(|| self.number(c)),
            "date" => self.date().or_else(|| {
                // February alone is clear if all dates are of one year
                let m = month(self.see(0))?;
                let mut y: Vec<i64> = (0..c.len()).filter_map(|k| parts(&c.at(k)?)?.first().copied()).collect();
                y.sort();
                y.dedup();
                let [y] = y[..] else { return None };
                self.k += 1;
                Some(s(&iso(&[y, m])))
            }),
            "truth" => { let v = match self.see(0) { "true" | "yes" => Some(true), "false" | "no" => Some(false), _ => None }; if v.is_some() { self.k += 1 } v.map(Expr::bool) }
            _ => self.cell(c).or_else(|| {
                let w = self.w.get(self.k).filter(|w| loose && w.raw.chars().all(|c| c.is_alphanumeric() || "-_.'".contains(c)) && !["and", "or", "by", "sorted", "with", "where"].contains(&&w.w[..]))?;
                self.k += 1;
                Some(s(&w.raw))
            }),
        };
        if v.is_none() { self.k = from }
        v
    }

    // ---------- conditions ----------
    /// Which column an adjective speaks about, whether it means a large number, and its words.
    pub fn adjective(&mut self, more: bool) -> Option<(usize, bool, &'static str)> {
        let mut all: Vec<_> = ADJECTIVES.iter().filter(|a| self.at(if more { a.1 } else { a.0 })).collect();
        all.sort_by_key(|a| std::cmp::Reverse(a.0.len()));
        for a in all {
            let c = a.2.iter().find_map(|n| named(self.t, n).filter(|c| matches!(self.t.columns[*c].kind, "number" | "date")));
            if let Some(c) = c {
                let w = if more { a.1 } else { a.0 };
                self.k += w.split(' ').count();
                return Some((c, a.3, w));
            }
        }
        None
    }
    fn is(&mut self) -> bool {
        self.any(&["is", "are", "was", "were", "be", "being", "has", "have", "having", "that is", "which is", "equal to"])
    }
    /// One test. `last` is the column and the comparison of the test before, for "above 30 and below 50" or "Paris or Rome".
    fn atom(&mut self, last: &mut Option<(usize, &'static str)>) -> Read<Option<Expr>> {
        let from = self.k;
        // "of people from Rome", "for rows where"
        if self.any(&["of", "for", "among", "in", "from"]) && !self.rows_word() { self.k = from; }
        self.skip(&["where", "with", "whose", "who", "that", "which", "if", "when", "having", "the", "there", "for which", "a", "an"]);
        self.any(&["is", "are", "was", "were", "has", "have", "a", "an"]);
        self.any(&["live", "lives", "living", "come", "comes", "coming", "work", "works", "working", "stay", "located", "based"]);
        // Any gap at all
        let k = self.k;
        if self.any(&["missing values", "missing value", "a missing value", "gaps", "empty cells", "empty values", "missing data", "incomplete"]) && !self.at("in") && !self.at("for") {
            let v: Vec<Expr> = self.t.columns.iter().filter(|c| !c.gaps.is_empty()).map(|c| list(vec![s(&c.name), s("missing")])).collect();
            if v.is_empty() { return Err("No value is missing in this table".into()) }
            return Ok(Some(if v.len() == 1 { v[0].clone() } else { list([s("or")].into_iter().chain(v).collect()) }));
        }
        self.k = k;
        let no = self.any(&["no", "without", "missing", "empty", "not having", "lacking", "do not have", "don't have", "does not have"]);
        if no {
            self.skip(&["a", "an", "any", "value in", "value for", "values in", "values for", "value of", "the"]);
            // "without Paris"
            let k = self.k;
            let value = { let col = self.column().is_some(); self.k = k; if col { None } else { self.t.columns.iter().enumerate().filter(|(_, c)| c.kind == "text").find_map(|(j, c)| Some((j, self.cell(c)?))) } };
            if let Some((j, v)) = value {
                *last = Some((j, "!="));
                return Ok(Some(list(vec![s(&self.t.columns[j].name), s("!="), v])));
            }
            return match self.column() { Some(c) => { *last = Some((c, "missing")); Ok(Some(list(vec![s(&self.t.columns[c].name), s("missing")]))) } None => { self.k = from; Ok(None) } };
        }
        let negated = self.any(&["not", "except", "except for", "excluding", "other than", "but not", "apart from"]);
        self.any(&["in", "from", "for", "of", "at", "on"]);
        self.any(&["the"]);
        let turn = |e: Expr| if negated { list(vec![s("not"), e]) } else { e };
        // older than 30
        if let Some((c, large, w)) = self.adjective(true) {
            let than = self.eat("than");
            if let Some(v) = self.value(&self.t.columns[c], false) {
                let name = &self.t.columns[c].name;
                self.notes.push(say!("“{w}” is read as {name} {side} the number", w, name = name.clone(), side = if large { "above" } else { "below" }));
                let op = if large { ">" } else { "<" };
                *last = Some((c, op));
                return Ok(Some(turn(list(vec![s(name), s(op), v]))));
            }
            self.k = from;
            if than { return Ok(None) }
        }
        let start = self.k;
        // "after 2024-02-10", "in February 2024": a table with one column of dates needs no name for it
        let days: Vec<usize> = (0..self.t.columns.len()).filter(|c| self.t.columns[*c].kind == "date").collect();
        if let [d] = days[..] {
            let c = &self.t.columns[d];
            let said = self.w.get(start.wrapping_sub(1)).filter(|_| start > from).map_or(String::new(), |w| w.w.clone());
            let op = self.one(COMPARE).filter(|o| matches!(*o, ">" | ">=" | "<" | "<="));
            let ranged = self.any(&["between"]) || said == "from";
            // 2010 alone may be any number, unless a word of time stands before it
            let sure = matches!(self.w.get(self.k.wrapping_sub(1)).map_or("", |w| &w.w), "in" | "after" | "before" | "since" | "until" | "from" | "during") || self.see(0).contains('-') || month(self.see(0)).is_some() || month(self.see(1)).is_some();
            if let Some(v) = if sure || ranged { self.value(c, false) } else { None } {
                let k = self.k;
                let to = if ranged && self.any(&["to", "until", "and", "-"]) { self.value(c, false) } else { None };
                let e = match to {
                    Some(b) => list(vec![s(&c.name), s("between"), list(vec![v, b])]),
                    None => { self.k = k; list(vec![s(&c.name), s(op.unwrap_or(if said == "from" { ">=" } else { "=" })), v]) }
                };
                *last = Some((d, "="));
                return Ok(Some(turn(e)));
            }
            self.k = start;
        }
        let of = self.column();
        let col = match of {
            Some(c) => {
                *last = None;
                c
            }
            // "above 30": the column of the test before, or the only one with numbers
            None => {
                // A value names its column, if only one has it
                let mut found: Option<(usize, Expr, usize)> = None;
                for (j, c) in self.t.columns.iter().enumerate().filter(|(_, c)| c.kind == "text") {
                    self.k = start;
                    if let Some(v) = self.cell(c) {
                        let better = found.as_ref().is_none_or(|f| self.k > f.2);
                        if !better && found.as_ref().is_some_and(|f| self.k == f.2) && last.is_none_or(|l| l.0 != j) {
                            if last.is_some_and(|l| found.as_ref().is_some_and(|f| f.0 == l.0)) { continue }
                            return Err(say!("“{v}” stands in {a} and in {b}. Say which column is meant, such as {a} is {v}", v = word(&v), a = self.t.columns[found.map_or(0, |f| f.0)].name, b = c.name));
                        }
                        found = Some((j, v, self.k));
                    }
                }
                self.k = start;
                if let Some((j, v, to)) = found.filter(|_| !self.w[start].quoted) {
                    self.k = to;
                    let mut v = vec![v];
                    let c = &self.t.columns[j];
                    while let Some(x) = self.next_value(c) { v.push(x) }
                    *last = Some((j, "="));
                    return Ok(Some(turn(list(vec![s(&c.name), s(if v.len() > 1 { "in" } else { "=" }), if v.len() > 1 { list(v) } else { v.remove(0) }]))));
                }
                let op = { let k = self.k; let o = self.one(COMPARE).is_some() || self.at("between"); self.k = k; o };
                let numbers: Vec<usize> = (0..self.t.columns.len()).filter(|k| self.t.columns[*k].kind == "number").collect();
                match (*last, &numbers[..]) {
                    (Some((c, o)), _) if op || matches!(o, "=" | "!=" | ">" | "<" | ">=" | "<=") && self.w.get(start).is_some_and(|w| w.raw.starts_with(|c: char| c.is_ascii_digit())) => c,
                    (None, [c]) if op => *c,
                    // "people over 35"
                    (None, [_, _, ..]) if op && start > 0 && PEOPLE.contains(&&self.w[start - 1].w[..]) && named(self.t, "age").is_some_and(|c| numbers.contains(&c)) => {
                        self.notes.push("No column is named, so the age of the people is taken".into());
                        named(self.t, "age").unwrap_or(0)
                    }
                    (None, [_, _, ..]) if op => return Err(say!("Say which column is meant: {names}", names = numbers.iter().map(|c| self.t.columns[*c].name.as_str()).collect::<Vec<_>>().join(", "))),
                    _ => { self.k = from; return Ok(None) }
                }
            }
        };
        let c = &self.t.columns[col];
        let name = s(&c.name);
        let is = self.is() || self.at("of") && self.w.get(self.k + 1).is_some_and(|w| w.raw.starts_with(|c: char| c.is_ascii_digit())) && self.eat("of");
        self.skip(&["the", "a", "of"]);
        for (all, op) in [(FULL, "present"), (EMPTY, "missing")] {
            if self.any(all) {
                *last = Some((col, op));
                return Ok(Some(turn(list(vec![name, s(op)]))));
            }
        }
        // between 20 and 30, from 20 to 30
        let k = self.k;
        let not = self.eat("not") || negated;
        if self.any(&["between", "from", "in the range"]) {
            if let Some(a) = self.value(c, false).filter(|_| self.any(&["and", "to", "until", "-"])) {
                if let Some(b) = self.value(c, false) {
                    *last = Some((col, "between"));
                    let e = list(vec![name, s("between"), list(vec![a, b])]);
                    self.notes.push("“between” is taken with both ends".into());
                    return Ok(Some(if not { list(vec![s("not"), e]) } else { e }));
                }
            }
        }
        self.k = k;
        // is older than 30, is more than 30
        let word_op = self.one(COMPARE);
        self.any(&["than", "to", "one of", "either", "any of"]);
        let op = match (word_op, *last) {
            (Some(o), _) => o,
            (None, Some((_, o))) if of.is_none() => o,
            _ => "=",
        };
        let sure = word_op.is_some() || is;
        if !sure { self.any(&["in", "one of"]); }
        if matches!(op, "contains" | "begins with" | "ends with") {
            let Some(w) = self.w.get(self.k) else { return Err("Say which letters it should have".into()) };
            self.k += 1;
            *last = Some((col, op));
            return Ok(Some(turn(list(vec![name, s(op), s(&w.raw)]))));
        }
        self.any(&["in"]);
        let Some(v) = self.value(c, sure) else {
            // A column of True and False may stand alone: "rows that are paid"
            if c.kind == "truth" && !sure && of.is_some() {
                *last = Some((col, "="));
                return Ok(Some(turn(list(vec![name, s("="), Expr::bool(true)]))));
            }
            if sure && !self.end() {
                let what = match c.kind { "number" => "a number", "date" => "a date such as 2024-03-05, March 2024 or 2024", "truth" => "yes or no", _ => "a value" };
                return Err(say!("After {name}, {what} is needed, and “{w}” is none", name = c.name, what, w = shown(&self.w[self.k].raw)));
            }
            self.k = from;
            return Ok(None);
        };
        let op = if word_op.is_none() || op == "=" { self.one(BEHIND).unwrap_or(op) } else { op };
        *last = Some((col, op));
        let mut v = vec![v];
        if matches!(op, "=" | "!=") {
            while let Some(x) = self.next_value(c) { v.push(x) }
        }
        Ok(Some(turn(match (op, v.len()) {
            (_, 1) => list(vec![name, s(op), v.remove(0)]),
            ("!=", _) => list(vec![name, s("not in"), list(v)]),
            _ => list(vec![name, s("in"), list(v)]),
        })))
    }
    /// ", Rome" or "or Rome" behind a value of the same column, if it is not the beginning of another test.
    fn next_value(&mut self, c: &Column) -> Option<Expr> {
        let from = self.k;
        let ok = self.any(&[", and", ", or", ",", "or", "and", "nor"]) && { let k = self.k; let other = self.column().is_some(); self.k = k; !other };
        let v = if ok { if c.kind == "text" { self.cell(c) } else { self.value(c, false) } } else { None };
        if v.is_none() { self.k = from }
        v
    }
    /// Tests with "and" and "or" between them; "and" binds more tightly.
    pub fn condition(&mut self) -> Read<Option<Expr>> {
        let mut last = None;
        let Some(first) = self.atom(&mut last)? else { return Ok(None) };
        let mut all = vec![vec![first]];
        loop {
            let from = self.k;
            let or = self.any(&["or", ", or"]);
            let and = !or && self.any(&[", and", ",", "and", "but"]);
            // Two tests can stand beside each other: "women with age above 30"
            let more = { let mut l = last; let r = if or || and || self.at("with") || self.at("where") || self.at("who") || self.at("that") || self.at("whose") || self.at("in") || self.at("from") || self.at("except") || self.at("without") || self.at("excluding") { self.atom(&mut l)? } else { None }; if r.is_some() { last = l } r };
            match more {
                Some(e) if or => all.push(vec![e]),
                Some(e) => if let Some(l) = all.last_mut() { l.push(e) },
                None => { self.k = from; break }
            }
        }
        let join = |w: &str, mut v: Vec<Expr>| if v.len() == 1 { v.remove(0) } else { list([s(w)].into_iter().chain(v).collect()) };
        Ok(Some(join("or", all.into_iter().map(|v| join("and", v)).collect())))
    }
}
