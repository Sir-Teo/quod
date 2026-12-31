//! A table that somebody pastes: when a text is one, and how it is read. What is asked in the line above or below it belongs to the
//! area `tables`.
use crate::csv::{self, Between};
use crate::guess::{self, Told};
use crate::json;
use quod_area::{fold, say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

// ---------- is it a table? ----------
pub fn looks_json(t: &str) -> bool {
    let t = t.trim_start();
    let named = |t: &str| t.trim_start().strip_prefix('{').is_some_and(|t| t.trim_start().strip_prefix('"').and_then(|t| Some(t.split_once('"')?.1)).is_some_and(|t| t.trim_start().starts_with(':')));
    named(t) || t.strip_prefix('[').is_some_and(named)
}
/// Prose has commas as well. `None` if these lines are no table.
pub fn looks_table(t: &str) -> Option<Between> {
    let sep = csv::between(t)?;
    let t = csv::beginning(t);
    let rows: Vec<_> = csv::rows(t, sep).ok()?.into_iter().filter(|r| r.iter().any(|c| !c.trim().is_empty())).collect();
    let number = |c: &str| c.trim().starts_with(|c: char| c.is_ascii_digit() || "+-$€£.(".contains(c)) && c.contains(|c: char| c.is_ascii_digit());
    let first = rows.first().filter(|_| rows.len() > 1)?;
    // Cells with formulas belong to the area `sheet`
    if rows.iter().flatten().any(|c| c.trim_start().starts_with('=')) {
        return None;
    }
    // x = 1, y = 2 is work, and so are (1, 2) and [1, 2]
    if sep != Between::Sign('\t') && (first.iter().any(|c| c.contains('=')) || t.trim_start().starts_with(['(', '[', '{'])) {
        return None;
    }
    let typed = (0..first.len()).any(|k| rows[1..].iter().all(|r| r.get(k).is_none_or(|c| number(c) || c.trim().is_empty())) && rows[1..].iter().any(|r| r.get(k).is_some_and(|c| number(c))));
    let ok = match sep {
        Between::Sign('\t' | '|') => true,
        Between::Sign(s) => {
            // 1,234 under 5,678 are two numbers and not two columns, and so are 1.234,5 and 6.789,1
            let point = |c: &str| c.contains('.') && c.split('.').enumerate().all(|(k, g)| g.bytes().all(|b| b.is_ascii_digit()) && if k == 0 { (1..4).contains(&g.len()) } else { g.len() == 3 });
            let grouped = s == ',' && rows.iter().all(|r| r.len() == 2 && point(&r[0]) && !r[1].is_empty() && r[1].bytes().all(|b| b.is_ascii_digit())) || s == ',' && rows.iter().all(|r| r.iter().enumerate().all(|(k, c)| c.bytes().all(|b| b.is_ascii_digit()) && if k == 0 { (1..4).contains(&c.len()) } else { c.len() == 3 }));
            !grouped && (typed || !t.contains(&format!("{s} ")) || first.len() > 2 && rows.len() > 2)
        }
        _ => typed,
    };
    ok.then_some(sep)
}
/// The call that a pasted text stands for: a table, JSON, or a question with a table under or above it.
pub fn pasted(t: &str) -> Option<Expr> {
    // A call whose text goes over several lines, as in `StringLength["a,b <new line> 1,2"]`, is no table
    let call = t.trim();
    if call.len() < 1 << 20 && call.ends_with(']') && call.starts_with(|c: char| c.is_ascii_uppercase()) && call.split(|c: char| !c.is_ascii_alphanumeric()).next().is_some_and(|n| call[n.len()..].starts_with('[')) && quod_expr::parse(call).is_ok() {
        return None;
    }
    let table = |t: &str| looks_json(t) || looks_table(t).is_some();
    let read = |t: &str| {
        // JSON that is no table stays what it is
        let other = looks_json(t) && t.len() < 1 << 20 && json::Reader::new(t).whole().is_ok_and(|j| !json::is_table(&j));
        if other { Expr::call("ImportString", vec![Expr::str(t), Expr::str("JSON")]) } else { Expr::call("SemanticImportString", vec![Expr::str(t)]) }
    };
    if t.trim_start().starts_with('<') {
        return (t.len() < 1 << 20 && crate::xml::tree(t).is_ok()).then(|| Expr::call("ImportString", vec![Expr::str(t), Expr::str("XML")]));
    }
    // "mean of height (cm)" names the column as it stands above the values, and its unit is no word of the question
    let bare = |q: &str, t: &str| t.trim_start().lines().next().unwrap_or("").split([',', ';', '\t', '|']).map(str::trim).filter(|n| n.ends_with(')')).fold(q.to_string(), |q, n| q.replace(n, n.split('(').next().unwrap_or(n).trim()));
    let asked = |q: &str, t: &str| { let q = &worded(q, t); Expr::call(if models(q) { "ModelQuestion" } else { "TabularQuestion" }, vec![Expr::str(bare(q, t).trim()), Expr::str(t)]) };
    let (first, rest) = t.trim_start_matches(['\n', '\r']).split_once('\n').unwrap_or((t, ""));
    let (before, last) = t.trim_end().rsplit_once('\n').unwrap_or(("", t));
    // "pivot: region,product,sales": the question and the names of the columns on one line
    if let Some((q, names)) = first.split_once(": ").filter(|(q, n)| q.split(' ').count() < 6 && !q.contains([',', ';', '\t']) && n.contains([',', ';', '\t']) && BEGINS.contains(&fold(q).split(' ').next().unwrap_or(""))) {
        let t = format!("{names}\n{rest}");
        if table(&t) {
            return Some(asked(q, &t));
        }
    }
    if asks(first, rest) && (table(rest) || column(rest)) {
        return Some(asked(first, rest));
    }
    if (asks(last, before) || about(last, before)) && table(before) || asks(last, before) && column(before) {
        return Some(asked(last, before));
    }
    if let Some((t, q)) = glued(t).filter(|(t, _)| table(t)) {
        return Some(asked(q, t));
    }
    if table(t) {
        return Some(read(t));
    }
    // A line above that means nothing here is said to be so, and not left out. A title has an empty line under it
    let plain = |l: &str| l.contains(char::is_alphabetic) && !l.contains(['\t', '=', '|']) && l.len() < 200;
    if !rest.trim().is_empty() && plain(first) && table(rest) {
        return Some(if rest.starts_with(['\n', '\r']) && !looks_json(rest) { read(t) } else { asked(first, rest) });
    }
    None
}
/// Words that a question about a table begins with. What it asks, and about which columns, is for the area of tables to find out.
const BEGINS: &[&str] = &[
    "average", "mean", "median", "sum", "total", "count", "number", "minimum", "min", "maximum", "max", "smallest", "lowest", "least", "largest", "highest", "biggest", "standard", "variance", "range", "most", "percentage", "percent", "share",
    "how", "what", "whats", "what's", "which", "who", "where", "when", "is", "are", "does", "do", "show", "list", "find", "give", "get", "make", "draw", "plot", "chart", "bar", "pie", "line", "scatter", "histogram", "please", "can", "could", "calculate", "compute", "tell", "i",
    "sort", "sorted", "order", "ordered", "rank", "top", "bottom", "first", "last", "rows", "row", "only", "keep", "filter", "select", "remove", "delete", "drop", "add", "rename", "group", "pivot", "join", "merge", "combine", "clean", "check", "summary", "summarize", "summarise", "statistics", "stats", "describe",
    "convert", "turn", "to", "as", "csv", "tsv", "json", "excel", "decimal", "comma", "thousands", "day", "days", "month", "months", "dd/mm/yyyy", "mm/dd/yyyy", "no", "without", "with", "missing", "unique", "distinct", "different", "duplicates", "duplicate", "outliers", "correlation", "transpose",
    "growth", "change", "changes", "weighted", "running", "cumulative", "fit", "regression", "difference", "trend", "cheapest", "dearest", "predict", "oldest", "youngest", "longest", "shortest", "mode",
    "survival", "kaplan-meier", "kaplan", "cox", "hazard", "logistic", "linear", "multiple", "poisson", "odds", "anova", "tukey", "log-rank", "logrank", "effect", "influence", "analysis", "two-way", "model", "interaction", "probability", "chance", "will",
];
/// Questions about a table in the words that its reader has. They need the names of the columns, and what stands in them.
fn worded(q: &str, t: &str) -> String {
    let low = fold(q).trim_end_matches(['?', '.', ' ']).to_string();
    let mut lines = t.trim_start().lines().map(|l| l.split([',', ';', '\t', '|']).map(str::trim).collect::<Vec<_>>());
    let names: Vec<String> = lines.next().unwrap_or_default().iter().map(|n| fold(n)).collect();
    let rows: Vec<Vec<&str>> = lines.filter(|r| r.len() == names.len()).collect();
    let col = |n: &str| names.iter().position(|x| x == n.trim().trim_start_matches("the "));
    let numbers = |k: usize| !rows.is_empty() && rows.iter().all(|r| r[k].parse::<f64>().is_ok());
    let between = |t: &str, a: &str, b: &str| t.split_once(a).and_then(|(x, r)| r.split_once(b).map(|(y, z)| (x.trim().to_string(), y.trim().to_string(), z.trim().to_string())));
    // "who has the largest price"
    if ["who ", "which "].iter().any(|w| low.starts_with(w)) && low.contains(" has ") && names.iter().any(|n| low.ends_with(n)) {
        return low.replace(" largest ", " highest ").replace(" biggest ", " highest ").replace(" greatest ", " highest ").replace(" smallest ", " lowest ");
    }
    // "difference in price between Oslo and Rome": the mean of each of them
    if let Some((f, a, b)) = between(&low, " between ", " and ") {
        let y = ["difference in ", "the difference in ", "what is the difference in ", "difference of "].iter().find_map(|p| f.strip_prefix(p)).and_then(col).filter(|k| numbers(*k));
        let of = (0..names.len()).find(|k| [&a, &b].iter().all(|v| rows.iter().any(|r| fold(r[*k]) == **v)));
        if let (Some(y), Some(k)) = (y, of) { return format!("average {} by {}", names[y], names[k]) }
    }
    // "what would 85 cost", where one other column has numbers
    for (verb, words) in [("cost", ["price", "cost", "costs"]), ("weigh", ["weight", "mass", "kg"])] {
        let n = ["what would ", "what will ", "what does ", "how much would ", "how much does "].iter().find_map(|p| low.strip_prefix(p)?.strip_suffix(verb)).map(str::trim).filter(|n| n.parse::<f64>().is_ok());
        if let (Some(n), Some(y)) = (n, words.iter().find_map(|w| col(w))) {
            let others: Vec<usize> = (0..names.len()).filter(|k| *k != y && numbers(*k)).collect();
            if let [x] = others[..] { return format!("predict {} for {} {n}", names[y], names[x]) }
        }
    }
    // "price against size", "slope of price on size": how the one goes along with the other
    let line = between(&format!("{low}#"), " against ", "#").or_else(|| between(&format!("{low}#"), " vs ", "#")).or_else(|| between(&format!("{}#", low.strip_prefix("slope of ")?), " on ", "#"));
    if let Some((y, x)) = line.and_then(|(y, x, _)| Some((col(&y)?, col(&x)?))).filter(|(y, x)| numbers(*y) && numbers(*x)) {
        return format!("how much does {} rise per {}", names[y], names[x]);
    }
    q.to_string()
}
/// Does the question ask what goes along with what? Then it is for the area of models, which hands it on if it is not.
fn models(q: &str) -> bool {
    const WORDS: &[&str] = &["model", "interaction", "depend", "depends", "effect", "influence", "influences", "affect", "affects", "explain", "explains", "predict", "predicts", "regression", "anova", "tukey", "logistic", "odds", "poisson", "survival", "kaplan-meier", "kaplan", "cox", "hazard", "log-rank", "logrank", "controlling", "adjusted", "matter", "matters", "impact", "drives", "would", "probability", "chance", "often", "likely", "cause", "causes", "depending", "dependent", "differ", "differs", "expect", "expected", "help", "helps", "~"];
    let q = fold(q);
    // No question that the area of tables knows begins like this
    if ["does ", "do ", "will "].iter().any(|w| q.starts_with(w)) { return true }
    [" go up with ", " goes up with ", " go down with ", " goes down with ", " goes up by ", " rise per ", " rises per ", " increase per ", " change per ", "slope of ", "relative risk", "risk ratio", "log rank", "log-rank", "p value", "p-value"].iter().any(|w| q.contains(w)) || q.split([' ', ',', ':', '?']).any(|w| WORDS.contains(&w))
}
/// Is this line a question about the table `t` beside it, and not a row of it? A row has as many values as the others.
fn asks(l: &str, t: &str) -> bool {
    let low = fold(l);
    let first = low.trim_start().split([' ', ':', ',']).next().unwrap_or("");
    let row = || csv::between(t).is_some_and(|s| {
        let long = |t: &str| csv::rows(t, s).ok().and_then(|r| Some(r.first()?.len()));
        long(l.trim()) == long(t.trim_start_matches(['\n', '\r'])) && !["by", "of", "per", "above", "below", "with", "is", "are", "to", "than"].iter().any(|w| low.split(' ').any(|x| x == *w))
    });
    BEGINS.contains(&first) && !l.contains('\t') && !row()
}
/// "visits per month" under a table begins with the name of a column, and has none of the signs between the values.
fn about(l: &str, t: &str) -> bool {
    let low = fold(l);
    ([" per ", " by ", " of ", " than ", " ~ ", " depend", " against ", " vs ", " versus "].iter().any(|w| low.contains(w)) || [" range", " average", " mean", " median", " total", " sum", " mode"].iter().any(|w| low.ends_with(w)))
        && !l.contains([',', ';', '|', '\t']) && csv::between(t).is_some_and(|s| matches!(s, Between::Sign(_)))
}
/// One name with nothing but numbers under it.
fn column(t: &str) -> bool {
    let v: Vec<&str> = t.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let number = |l: &str| l.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '.')) && l.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'-' | b'.'));
    v.len() > 2 && v[0].starts_with(char::is_alphabetic) && !v[0].contains('=') && v[1..].iter().all(|l| number(l))
}
/// "Bob,9 average score": the question stands behind the last row, without a new line. Where the number ends, and a word follows
/// with which a question begins.
fn glued(t: &str) -> Option<(&str, &str)> {
    let t = t.trim_end();
    let from = t.rfind('\n')? + 1;
    let last = t[from..].rfind([',', ';', '\t', '|'])? + from + 1;
    let cell = t[last..].trim_start();
    let end = cell.find(' ').filter(|k| cell[..*k].ends_with(|c: char| c.is_ascii_digit()))?;
    let q = cell[end..].trim();
    (q.contains(' ') && BEGINS.contains(&fold(q).split(' ').next()?)).then(|| (&t[..t.len() - cell.len() + end], q))
}
pub fn lines(e: &Expr) -> usize {
    e.as_str().unwrap_or("").trim().lines().count()
}
pub fn text_said(e: &Expr) -> String {
    match lines(e) { 0 | 1 => guess::shown(e.as_str().unwrap_or("").trim()), n => format!("the text of {n} lines") }
}

// ---------- the table ----------
fn option(e: &Expr) -> Option<bool> {
    if e.is_sym("True") { Some(true) } else if e.is_sym("False") { Some(false) } else { None }
}
/// `SemanticImportString[text, Header, Decimal, DayFirst]`
pub fn semantic(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let t = t.strip_prefix('\u{feff}').unwrap_or(t);
    let decimal = match a[2].as_str() { Some(",") => Some(','), Some(".") => Some('.'), _ if a[2].is_sym("Automatic") => None, _ => return cx.refuse(No::Input, "The decimal sign is \",\" or \".\"") };
    let told = Told { header: option(&a[1]), decimal, day_first: option(&a[3]) };
    cx.rests_on(Basis::Machine);
    if t.trim_start().starts_with(['{', '[']) && looks_json(t) {
        let j = json::read(cx, t)?;
        return match json::table(cx, &j, told.header)? {
            Some(t) => Ok(Out::Done(t.expr(cx)?)),
            None => cx.refuse(No::Input, "This JSON is no table. A table is a list of objects with the same names and plain values, or an object with lists that are equally long"),
        };
    }
    // A title with an empty line under it
    let t = match t.trim_start().split_once('\n') {
        Some((title, rest)) if rest.trim_start_matches([' ', '\r']).starts_with('\n') && !title.contains('\t') && csv::between(t).is_none() && csv::between(rest.trim_start()).is_some() => {
            cx.note(say!("The first line is taken as a title: {t}", t = guess::shown(title.trim())));
            rest.trim_start_matches(['\n', '\r'])
        }
        _ => t,
    };
    // Lines such as 1,5 are one column, if the comma is a decimal sign and no other sign parts the values
    let sep = csv::between(t).map(|s| if s == Between::Sign(',') && decimal == Some(',') && !t.contains('"') { Between::Sign('\t') } else { s }).or(column(t).then_some(Between::Sign('\t')));
    let Some(sep) = sep else {
        // A quote that is never closed is why nothing fits
        if let Err(m) = csv::rows(t, Between::Sign(',')) {
            return cx.refuse(No::Input, m);
        }
        return cx.refuse(No::Input, "This text is no table: its lines are not made of equally many values with tabs, commas, semicolons or upright lines between them");
    };
    cx.spend(10 * t.len() as u64)?;
    let cells = t.bytes().filter(|b| matches!(b, b'\n' | b'\t' | b',' | b';' | b'|' | b' ')).count() as u64;
    let _room = cx.room(40 * cells)?;
    let rows = match csv::rows(t, sep) { Ok(r) => r, Err(m) => return cx.refuse(No::Input, m) };
    let pairs = decimal.is_none() && sep == Between::Sign(',') && rows.iter().all(|r| r.len() == 2 && r.iter().all(|c| !c.is_empty() && c.bytes().all(|b| b.is_ascii_digit())));
    let t = guess::table(cx, rows, sep, told)?;
    if pairs {
        cx.note(say!("Each line is read as two numbers. If 1,5 is one number here, write “decimal comma” above the lines"));
    }
    Ok(Out::Done(t.expr(cx)?))
}
