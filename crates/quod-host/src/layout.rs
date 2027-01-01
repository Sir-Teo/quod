//! The one drawing of layouts: a tree of [`Boxes`] becomes markup for the page and the notebook, and lines of text for the
//! terminal. Text from people is escaped here and nowhere else. The markup has classes and no style of its own, because the
//! page allows none; web/cards.css says what they look like in both colours.
use crate::draw::escaped;
use crate::table::Table;
use quod_area::layout::{Boxes, Grid, Look, Side};
use quod_area::{tables, unit};
use quod_expr::Expr;

/// What a door does with a value that arranges nothing: a formula, a picture, a chart.
pub struct Door<'a> {
    pub table: &'a Table,
    pub html: &'a dyn Fn(&Expr) -> Shown,
    /// One or more lines.
    pub text: &'a dyn Fn(&Expr) -> String,
}
pub enum Shown {
    /// Written by the program itself: MathML, or SVG.
    Markup(String),
    Words(String),
}
/// Nobody reads a grid of a thousand rows; whoever wants them has the value.
const ROWS: usize = 200;
/// Layouts inside of layouts. The value is deeper than anything a person writes, and drawing it must not run out of room.
const DEEP: usize = 40;

/// The first rows of a table as people read them, the unit beside the name of the column, and a dash for a gap.
pub fn first(t: &tables::Table, n: usize, say: &dyn Fn(&Expr) -> String) -> (Vec<String>, Vec<Vec<String>>) {
    let head = t.columns.iter().map(|c| if c.unit.is_empty() { c.name.clone() } else { format!("{} ({})", c.name, c.unit) }).collect();
    // "980." is how the language writes a machine number, and a table is read by people
    let plain = |t: String| t.strip_suffix('.').map(String::from).unwrap_or(t);
    // All sixteen digits of something that was worked out are in the value; nobody reads them in a table
    let short = |v: Expr| match v.as_real() { Some(x) if x.to_string().bytes().filter(u8::is_ascii_digit).count() > 12 && (1e-6..1e9).contains(&x.abs()) => { let n = (5 - x.abs().log10().floor() as i32).max(0) as usize; Expr::real(format!("{x:.n$}").parse().unwrap_or(x)) } _ => v };
    let cell = |c: &tables::Column, k: usize| match c.values.at(k).filter(|_| !c.missing(k)).map(short) { Some(v) => v.as_str().map_or_else(|| plain(say(&v)), String::from), None => "–".into() };
    (head, (0..t.rows.min(n)).map(|k| t.columns.iter().map(|c| cell(c, k)).collect()).collect())
}
/// `The first 20 of 1,000,000 rows, 3 values are missing`
pub fn counted(t: &tables::Table, n: usize) -> String {
    let gaps: usize = t.columns.iter().map(|c| c.gaps.len()).sum();
    let missing = match gaps { 0 => String::new(), 1 => ", 1 value is missing".into(), n => format!(", {} values are missing", tables::grouped(n)) };
    let rows = if t.rows == 1 { "row" } else { "rows" };
    if t.rows > n { format!("The first {n} of {} rows{missing}", tables::grouped(t.rows)) } else { format!("{} {rows}{missing}", tables::grouped(t.rows)) }
}
impl Door<'_> {
    /// A value inside a layout: another layout, a table, words, or nothing that is known here.
    fn inner(&self, e: &Expr) -> Option<Boxes> {
        if let Some(t) = e.as_str() {
            return Some(Boxes::Text(t.into()));
        }
        if let Some(t) = tables::Table::of(e) {
            let (head, rows) = first(&t, 20, &|e| self.table.say(e));
            let text = |r: Vec<String>| r.into_iter().map(Boxes::Text).collect();
            let sides = t.columns.iter().map(|c| if c.kind == "number" { Side::Right } else { Side::Left }).collect();
            let more = (t.rows > 20).then(|| Boxes::Look(Look { colour: "dim", size: -1, ..Look::default() }, Box::new(Boxes::Text(counted(&t, 20)))));
            let grid = Boxes::Grid(Grid { rows: [head].into_iter().chain(rows).map(text).collect(), sides, head: true, ..Grid::default() });
            return Some(Boxes::Column([grid].into_iter().chain(more).collect(), Side::Left));
        }
        self.table.boxes(e)
    }
    fn side(&self, g: &Grid, k: usize, b: &Boxes) -> Side {
        let number = |e: &Expr| e.is_number() || unit::is(e);
        match g.sides.get(k).or(g.sides.last()).copied().unwrap_or_default() {
            Side::ByKind if matches!(b, Boxes::Of(e) if number(e)) => Side::Right,
            Side::ByKind => Side::Left,
            s => s,
        }
    }

    // ---------- markup ----------
    pub fn html(&self, b: &Boxes) -> String {
        format!("<div class=\"qb\">{}</div>", self.markup(b, 0))
    }
    fn markup(&self, b: &Boxes, deep: usize) -> String {
        if deep > DEEP {
            return "…".into();
        }
        let one = |b: &Boxes| self.markup(b, deep + 1);
        let all = |v: &[Boxes]| v.iter().map(|b| format!("<div>{}</div>", one(b))).collect::<String>();
        match b {
            Boxes::Of(e) => match self.inner(e) { Some(b) => self.markup(&b, deep + 1), None => match (self.html)(e) { Shown::Markup(m) => m, Shown::Words(t) => words(&t) } },
            Boxes::Text(t) => words(t),
            Boxes::Row(v) => format!("<div class=\"qb-row\">{}</div>", all(v)),
            Boxes::Column(v, s) => format!("<div class=\"qb-column {}\">{}</div>", class(*s), all(v)),
            Boxes::Grid(g) => {
                // A first line that is all in bold letters names the columns, and a reader that speaks says so
                let bold = g.rows.len() > 1 && g.rows[0].iter().all(|b| matches!(b, Boxes::Look(l, _) if l.bold) || matches!(b, Boxes::Text(t) if t.is_empty()));
                let row = |(n, r): (usize, &Vec<Boxes>)| {
                    let cell = |(k, b): (usize, &Boxes)| {
                        let (tag, scope) = if g.head && n == 0 { ("th", " scope=\"col\"") } else if g.stub && k == 0 { ("th", " scope=\"row\"") } else if bold && n == 0 { ("td", " role=\"columnheader\"") } else { ("td", "") };
                        // A sentence may have several lines, a figure has one
                        let text = match b { Boxes::Text(t) => Some(&t[..]), Boxes::Of(e) => e.as_str(), _ => None };
                        let long = if text.is_some_and(|t| t.len() > 40) { " qb-long" } else { "" };
                        format!("<{tag}{scope} class=\"{}{long}\">{}</{tag}>", class(self.side(g, k, b)), one(b))
                    };
                    format!("<tr>{}</tr>", r.iter().enumerate().map(cell).collect::<String>())
                };
                let rows: String = g.rows.iter().take(ROWS).enumerate().map(row).collect();
                format!("<table class=\"qb-grid{}{}\"><tbody>{rows}</tbody></table>{}", if g.lines { " qb-lines" } else { "" }, if g.gaps == [2; 2] { String::new() } else { format!(" qb-x{} qb-y{}", g.gaps[0], g.gaps[1]) }, if g.rows.len() > ROWS { format!("<div class=\"qb-dim\">{}</div>", more(g)) } else { String::new() })
            }
            Boxes::Look(l, b) => {
                let colour = quod_area::layout::colour(l.colour).map(|c| format!("qb-{c}")).unwrap_or_default();
                let size = if l.size == 0 { String::new() } else { format!("qb-size{}", l.size.clamp(-2, 4)) };
                let set = [("qb-bold", l.bold), ("qb-italic", l.italic), ("qb-mono", l.mono), ("qb-under", l.under), ("qb-marked", l.marked), (&colour, !colour.is_empty()), (&size, !size.is_empty())];
                format!("<div class=\"{}\">{}</div>", set.iter().filter(|c| c.1).map(|c| c.0).collect::<Vec<_>>().join(" "), one(b))
            }
            Boxes::Frame(title, b) => format!("<div class=\"qb-frame\">{}{}</div>", title.as_ref().map_or(String::new(), |t| format!("<div class=\"qb-title\">{}</div>", one(t))), one(b)),
            Boxes::Above(a, b) => format!("<div class=\"qb-row qb-above\"><div>{}</div><div class=\"qb-size-1\">{}</div></div>", one(a), one(b)),
            Boxes::Below(a, b) => format!("<div class=\"qb-row qb-below\"><div>{}</div><div class=\"qb-size-1\">{}</div></div>", one(a), one(b)),
            Boxes::Fence(l, b, r) => format!("<div class=\"qb-fence\">{}<div>{}</div>{}</div>", fence(*l), one(b), fence(*r)),
            // It can be reached with the keyboard and with a finger, which the title of the browser cannot
            Boxes::Hint(b, t) => { let t = escaped(&self.text(t)); format!("<div class=\"qb-hint\" tabindex=\"0\" data-hint=\"{t}\" aria-description=\"{t}\">{}</div>", one(b)) }
            Boxes::Input(n, l, v) => format!("<div class=\"qb-input\" data-input=\"{}\">{} = {}</div>", escaped(n), escaped(l), escaped(v)),
            Boxes::Press(k, b) => format!("<button type=\"button\" class=\"qb-press\"{}>{}</button>", k.map_or(" disabled".into(), |k| format!(" data-press=\"{k}\"")), one(b).replace("<div", "<span").replace("</div>", "</span>")),
            // One is open at a time where they share a name, and the browser knows the keys for them
            Boxes::Folds(v, at) => {
                let name = if v.len() > 1 { format!(" name=\"{}\"", quod_area::document::model::hash(&[&format!("{v:?}")])) } else { String::new() };
                v.iter().enumerate().map(|(k, (t, b))| format!("<details class=\"qb-fold\"{name}{}><summary>{}</summary>{}</details>", if *at == Some(k) { " open" } else { "" }, one(t), one(b))).collect()
            }
            Boxes::Link(b, a) => if quod_area::layout::address(a) { format!("<a href=\"{}\" rel=\"noopener noreferrer\">{}</a>", escaped(a), one(b)) } else { one(b) },
            Boxes::Bar(x) => format!("<progress value=\"{x:.4}\" max=\"1\" aria-label=\"{0} %\"></progress> {0} %", (x * 1000.0).round() / 10.0),
        }
    }

    // ---------- text ----------
    pub fn text(&self, b: &Boxes) -> String {
        self.lines(b, 0).iter().map(|l| l.trim_end()).collect::<Vec<_>>().join("\n")
    }
    fn lines(&self, b: &Boxes, deep: usize) -> Vec<String> {
        if deep > DEEP {
            return vec!["…".into()];
        }
        let one = |b: &Boxes| self.lines(b, deep + 1);
        // A control character could move the cursor of the terminal
        let split = |t: &str| if t.is_empty() { vec![String::new()] } else { t.lines().map(|l| l.chars().map(|c| if c.is_control() { ' ' } else { c }).collect()).collect() };
        match b {
            Boxes::Of(e) => match self.inner(e) { Some(b) => self.lines(&b, deep + 1), None => split(&(self.text)(e)) },
            Boxes::Text(t) => split(t),
            Boxes::Row(v) => beside(v.iter().map(one).collect(), 1),
            Boxes::Column(v, s) => {
                let all: Vec<String> = v.iter().flat_map(one).collect();
                let w = wide(&all);
                all.iter().map(|l| pad(l, w, *s)).collect()
            }
            Boxes::Grid(g) => {
                let cells: Vec<Vec<Vec<String>>> = g.rows.iter().take(ROWS).map(|r| r.iter().map(one).collect()).collect();
                let n = cells.iter().map(Vec::len).max().unwrap_or(0);
                let w: Vec<usize> = (0..n).map(|k| cells.iter().filter_map(|r| r.get(k)).map(|c| wide(c)).max().unwrap_or(0)).collect();
                let rule = |l: char, m: char, r: char| format!("{l}{}{r}", w.iter().map(|w| "─".repeat(w + 2)).collect::<Vec<_>>().join(&m.to_string()));
                let between = " ".repeat([0, 1, 2, 4, 8][g.gaps[0].min(4) as usize]);
                let mut out = vec![];
                for (i, r) in cells.iter().enumerate() {
                    if g.lines {
                        out.push(if i == 0 { rule('┌', '┬', '┐') } else { rule('├', '┼', '┤') });
                    }
                    for y in 0..r.iter().map(Vec::len).max().unwrap_or(1) {
                        let cell = |k: usize| pad(r.get(k).and_then(|c| c.get(y)).map_or("", |s| s), w[k], g.rows[i].get(k).map_or(Side::Left, |b| self.side(g, k, b)));
                        let v: Vec<String> = (0..n).map(cell).collect();
                        out.push(if g.lines { format!("│ {} │", v.join(" │ ")) } else { v.join(&between) });
                    }
                    out.extend((i + 1 < cells.len() && !g.lines).then_some(String::new()).into_iter().flat_map(|l| vec![l; g.gaps[1].saturating_sub(2) as usize]));
                    if g.head && !g.lines && i == 0 {
                        out.push(w.iter().map(|w| "─".repeat(*w)).collect::<Vec<_>>().join(&between));
                    }
                }
                if g.lines && n > 0 {
                    out.push(rule('└', '┴', '┘'));
                }
                if g.rows.len() > ROWS {
                    out.push(more(g));
                }
                out
            }
            // A terminal may have no colours, and what is said must not hang on them
            Boxes::Look(_, b) => one(b),
            Boxes::Frame(title, b) => {
                let (inner, t) = (one(b), title.as_ref().map_or(String::new(), |t| format!(" {} ", one(t).join(" "))));
                let w = wide(&inner).max(t.chars().count());
                let top = format!("┌─{t}{}┐", "─".repeat(w + 1 - t.chars().count()));
                [top].into_iter().chain(inner.iter().map(|l| format!("│ {} │", pad(l, w, Side::Left)))).chain([format!("└{}┘", "─".repeat(w + 2))]).collect()
            }
            Boxes::Above(a, b) => signed(one(a), '^', one(b)),
            Boxes::Below(a, b) => signed(one(a), '_', one(b)),
            Boxes::Hint(b, t) => beside(vec![one(b), vec![format!("({})", one(t).join(" "))]], 1),
            Boxes::Input(_, l, v) => vec![format!("{l} = {v}")],
            Boxes::Press(_, b) => vec![format!("[ {} ]", one(b).join(" "))],
            Boxes::Folds(v, _) => v.iter().flat_map(|(t, b)| one(t).into_iter().map(|t| format!("▸ {t}")).chain(one(b).into_iter().map(|l| format!("    {l}")))).collect(),
            Boxes::Link(b, a) => { let t = one(b); if t.join(" ") == *a { t } else { beside(vec![t, vec![format!("({a})")]], 1) } }
            Boxes::Bar(x) => { let n = (x * 20.0).round() as usize; vec![format!("[{}{}] {} %", "█".repeat(n.min(20)), "░".repeat(20 - n.min(20)), (x * 1000.0).round() / 10.0)] }
            Boxes::Fence(l, b, r) => {
                let v = one(b);
                let w = wide(&v);
                v.iter().map(|x| format!("{l}{}{r}", pad(x, w, Side::Left)).trim_matches(' ').to_string()).collect()
            }
        }
    }
}
fn words(t: &str) -> String {
    t.lines().map(|l| escaped(&l.replace('\t', " "))).collect::<Vec<_>>().join("<br>")
}
fn more(g: &Grid) -> String {
    format!("and {} more rows", tables::grouped(g.rows.len() - ROWS))
}
fn class(s: Side) -> &'static str {
    match s { Side::Middle => "qb-middle", Side::Right => "qb-right", _ => "qb-left" }
}
/// A bracket as a line that is stretched to the height of what it holds.
fn fence(c: char) -> String {
    let path = match c {
        '(' => "M8 1Q2 10 2 50T8 99",
        ')' => "M2 1Q8 10 8 50T2 99",
        '[' => "M8 1H3V99H8",
        ']' => "M2 1H7V99H2",
        '{' => "M8 1Q5 1 5 8V42Q5 50 2 50Q5 50 5 58V92Q5 99 8 99",
        '}' => "M2 1Q5 1 5 8V42Q5 50 8 50Q5 50 5 58V92Q5 99 2 99",
        '|' => "M5 1V99",
        _ => return String::new(),
    };
    format!("<svg viewBox=\"0 0 10 100\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><path d=\"{path}\" vector-effect=\"non-scaling-stroke\"/></svg>")
}
fn wide(v: &[String]) -> usize {
    v.iter().map(|l| l.chars().count()).max().unwrap_or(0)
}
fn pad(t: &str, w: usize, s: Side) -> String {
    let free = w.saturating_sub(t.chars().count());
    let left = match s { Side::Right => free, Side::Middle => free / 2, _ => 0 };
    format!("{}{t}{}", " ".repeat(left), " ".repeat(free - left))
}
/// Blocks of lines next to each other, the shorter ones in the middle of the tallest.
fn beside(v: Vec<Vec<String>>, gap: usize) -> Vec<String> {
    let high = v.iter().map(Vec::len).max().unwrap_or(0);
    let line = |y: usize| v.iter().map(|b| pad(y.checked_sub((high - b.len()) / 2).and_then(|y| b.get(y)).map_or("", |l| l), wide(b), Side::Left)).collect::<Vec<_>>().join(&" ".repeat(gap));
    (0..high).map(line).collect()
}
/// x^2, or x_(n + 1) where the small part is more than one word. It is for reading only.
fn signed(a: Vec<String>, sign: char, b: Vec<String>) -> Vec<String> {
    let t = b.join(" ");
    let small = if t.chars().all(char::is_alphanumeric) { t } else { format!("({t})") };
    beside(vec![a, vec![format!("{sign}{small}")]], 0)
}
