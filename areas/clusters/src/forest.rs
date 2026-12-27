//! Decision trees that ask one question after the other, forests of them, and a part of the rows kept aside to test them.
use crate::base::*;
use crate::kmeans::mean;
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::tables::{Column, Table};
use quod_area::{draw::num, say, Basis, Cx, No, Out, Random, R};
use quod_expr::Expr;

enum Values { Numbers(Vec<f64>), Names(Vec<usize>, Vec<String>) }
struct Field { name: String, v: Values }
struct Set { fields: Vec<Field>, goal: Field, n: usize }
#[derive(Clone)]
enum Node {
    /// What is said here, of how many rows, and how many of them it is right for; for numbers their standard deviation.
    End { says: Expr, n: usize, right: f64 },
    /// "At most this?" for a number, "is it this?" for a name.
    Two { column: String, at: Expr, n: usize, next: Vec<Node> },
    Each { column: String, names: Vec<String>, n: usize, next: Vec<Node> },
}
pub struct Way { depth: usize, least: usize, entropy: bool, many: bool }

fn word(e: &Expr) -> String {
    e.as_str().map_or_else(|| if e.is_sym("True") { "yes".into() } else if e.is_sym("False") { "no".into() } else { num(e).map_or_else(|| e.to_string(), figure) }, String::from)
}
fn names(v: Vec<String>) -> Values {
    let mut all = v.clone();
    all.sort();
    all.dedup();
    Values::Names(v.iter().map(|x| all.binary_search(x).unwrap_or(0)).collect(), all)
}
/// The columns of a table as a tree sees them. Rows with a gap are left out, and so are columns that could tell nothing.
fn set(cx: &mut Cx, e: &Expr, goal: &Expr, numbers: bool) -> R<Set> {
    let Some(t) = Table::of(e) else { return cx.refuse(No::Input, "This needs a table with named columns") };
    let name = goal.as_str().unwrap_or("");
    t.need(cx, name)?;
    cx.spend(effort(&[40, t.rows, t.columns.len()]))?;
    let rows: Vec<usize> = (0..t.rows).filter(|r| t.columns.iter().all(|c| !c.missing(*r))).collect();
    if rows.len() < t.rows { cx.note(say!("{n} of {all} rows have a gap and were left out", n = t.rows - rows.len(), all = t.rows)) }
    if rows.len() < 4 { return cx.refuse(No::Input, "Fewer than four rows without a gap are too few to learn from") }
    let mut fields = vec![];
    let mut own = None;
    for c in &t.columns {
        let v = match c.numbers() {
            Some(x) => Values::Numbers(rows.iter().map(|r| x[*r]).collect()),
            None => names(rows.iter().map(|r| c.at(*r).map_or(String::new(), |x| word(&x))).collect()),
        };
        if c.name == name { own = Some(Field { name: c.name.clone(), v }); continue }
        match &v {
            Values::Names(_, all) if all.len() == rows.len() && rows.len() > 5 => { cx.note(say!("The column {c} is different in every row, like a name or a number of a customer. It can tell nothing about new rows and was not used", c = c.name)); continue }
            Values::Names(..) if numbers => { cx.note(say!("Nearest neighbours use numbers only, so the column {c} was left out", c = c.name)); continue }
            _ => fields.push(Field { name: c.name.clone(), v }),
        }
    }
    let Some(own) = own else { return cx.refuse(No::Input, "This column is not there") };
    if fields.is_empty() { return cx.refuse(No::Input, "Beside the column that is to be told there is none that could tell it") }
    let one = match &own.v { Values::Names(_, all) => all.len() < 2, Values::Numbers(x) => x.iter().all(|y| *y == x[0]) };
    if one { return cx.refuse(No::Undefined, say!("{c} is the same in every row, so there is nothing to learn", c = name)) }
    if let Values::Numbers(x) = &own.v {
        if x.iter().all(|x| *x == 0.0 || *x == 1.0) { cx.note(say!("{c} is a number, 0 or 1, so the tree gives means: 0.75 says that three of four rows had a 1", c = name)) }
    }
    Ok(Set { fields, goal: own, n: rows.len() })
}
/// How mixed some rows are: Gini, entropy in bits, or for numbers the mean of the squares around their mean.
fn mixed(goal: &Values, rows: &[usize], entropy: bool) -> f64 {
    let n = rows.len() as f64;
    match goal {
        Values::Numbers(y) => { let m = rows.iter().map(|r| y[*r]).sum::<f64>() / n; rows.iter().map(|r| (y[*r] - m).powi(2)).sum::<f64>() / n }
        Values::Names(y, all) => {
            let mut c = vec![0usize; all.len()];
            rows.iter().for_each(|r| c[y[*r]] += 1);
            impurity(&c, entropy)
        }
    }
}
pub fn impurity(counts: &[usize], entropy: bool) -> f64 {
    let n = counts.iter().map(|c| *c as f64).sum::<f64>().max(1.0);
    let p = counts.iter().filter(|c| **c > 0).map(|c| *c as f64 / n);
    if entropy { -p.map(|p| p * p.log2()).sum::<f64>() + 0.0 } else { 1.0 - p.map(|p| p * p).sum::<f64>() }
}
/// The running figures of a side, so that a cut between two rows is tried in one step.
struct Side<'a> { goal: &'a Values, c: Vec<usize>, n: f64, sum: f64, square: f64, entropy: bool }
impl Side<'_> {
    fn new(goal: &Values, entropy: bool) -> Side<'_> {
        Side { goal, c: vec![0; if let Values::Names(_, a) = goal { a.len() } else { 0 }], n: 0.0, sum: 0.0, square: 0.0, entropy }
    }
    fn put(&mut self, r: usize, off: f64, way: f64) {
        self.n += way;
        match self.goal {
            Values::Names(y, _) => if way > 0.0 { self.c[y[r]] += 1 } else { self.c[y[r]] -= 1 },
            Values::Numbers(y) => { let x = y[r] - off; self.sum += way * x; self.square += way * x * x; }
        }
    }
    /// The size of the side times how mixed it is.
    fn cost(&self) -> f64 {
        if self.n < 1.0 { return 0.0 }
        match self.goal { Values::Names(..) => self.n * impurity(&self.c, self.entropy), Values::Numbers(_) => (self.square - self.sum * self.sum / self.n).max(0.0) }
    }
}
enum Cut { At(f64), Is(usize), Each }
struct Learner<'a> { s: &'a Set, w: &'a Way, chance: Option<(usize, Random)>, tie: bool, gain: Vec<f64> }
impl Learner<'_> {
    fn end(&self, rows: &[usize]) -> Node {
        let n = rows.len();
        match &self.s.goal.v {
            Values::Numbers(y) => { let m = mean(&rows.iter().map(|r| y[*r]).collect::<Vec<_>>()); Node::End { says: real(m), n, right: (rows.iter().map(|r| (y[*r] - m).powi(2)).sum::<f64>() / n as f64).sqrt() } }
            Values::Names(y, all) => {
                let mut c = vec![0usize; all.len()];
                rows.iter().for_each(|r| c[y[*r]] += 1);
                let k = (0..c.len()).fold(0, |b, k| if c[k] > c[b] { k } else { b });
                Node::End { says: s(all[k].clone()), n, right: c[k] as f64 }
            }
        }
    }
    /// The question that leaves the least mixture behind; of equally good ones the first column.
    fn best(&mut self, rows: &[usize], used: &[usize]) -> Option<(usize, Cut, f64)> {
        let (goal, n, whole) = (&self.s.goal.v, rows.len() as f64, mixed(&self.s.goal.v, rows, self.w.entropy));
        let off = if let Values::Numbers(y) = goal { mean(&rows.iter().map(|r| y[*r]).collect::<Vec<_>>()) } else { 0.0 };
        let mut open: Vec<usize> = (0..self.s.fields.len()).filter(|f| !used.contains(f)).collect();
        if let Some((m, r)) = &mut self.chance {
            for k in 0..open.len() { let j = k + r.below((open.len() - k) as u64) as usize; open.swap(k, j); }
            open.truncate(*m);
            open.sort_unstable();
        }
        let mut best: Option<(usize, Cut, f64)> = None;
        let (least, eps) = (self.w.least, 1e-10 * whole.max(1e-300));
        let mut tie = false;
        let mut offer = |f: usize, c: Cut, cost: f64| {
            let gain = whole - cost / n;
            let so_far = best.as_ref().map_or(0.0, |b| b.2);
            if gain > so_far + eps { best = Some((f, c, gain)); tie = false } else if best.as_ref().is_some_and(|b| b.0 != f) && gain > so_far - eps { tie = true }
        };
        for f in open {
            match &self.s.fields[f].v {
                Values::Numbers(x) => {
                    let mut order = rows.to_vec();
                    order.sort_by(|a, b| x[*a].total_cmp(&x[*b]).then(a.cmp(b)));
                    let (mut left, mut right) = (Side::new(goal, self.w.entropy), Side::new(goal, self.w.entropy));
                    order.iter().for_each(|r| right.put(*r, off, 1.0));
                    for k in 0..order.len() - 1 {
                        left.put(order[k], off, 1.0);
                        right.put(order[k], off, -1.0);
                        let (a, b) = (x[order[k]], x[order[k + 1]]);
                        if a < b && k + 1 >= least && order.len() - k > least { offer(f, Cut::At(a + (b - a) / 2.0), left.cost() + right.cost()) }
                    }
                }
                Values::Names(x, all) => {
                    let mut side: Vec<Vec<usize>> = vec![vec![]; all.len()];
                    rows.iter().for_each(|r| side[x[*r]].push(*r));
                    let there: Vec<usize> = (0..all.len()).filter(|k| !side[*k].is_empty()).collect();
                    if there.len() < 2 { continue }
                    if self.w.many {
                        if there.iter().all(|k| side[*k].len() >= least) { offer(f, Cut::Each, there.iter().map(|k| side[*k].len() as f64 * mixed(goal, &side[*k], self.w.entropy)).sum()) }
                        continue;
                    }
                    for k in there {
                        let (is, not) = (&side[k], rows.iter().copied().filter(|r| x[*r] != k).collect::<Vec<_>>());
                        if is.len() >= least && not.len() >= least { offer(f, Cut::Is(k), is.len() as f64 * mixed(goal, is, self.w.entropy) + not.len() as f64 * mixed(goal, &not, self.w.entropy)) }
                    }
                }
            }
        }
        self.tie |= tie;
        best
    }
    fn grow(&mut self, rows: &[usize], depth: usize, used: &[usize]) -> Node {
        if depth == 0 || rows.len() < 2 { return self.end(rows) }
        let Some((f, cut, gain)) = self.best(rows, used) else { return self.end(rows) };
        self.gain[f] += gain * rows.len() as f64;
        let s = self.s;
        let (column, n) = (s.fields[f].name.clone(), rows.len());
        let part = |yes: &dyn Fn(usize) -> bool| rows.iter().copied().partition::<Vec<usize>, _>(|r| yes(*r));
        match (&s.fields[f].v, cut) {
            (Values::Numbers(x), Cut::At(c)) => { let (a, b) = part(&|r| x[r] <= c); Node::Two { column, at: real(c), n, next: vec![self.grow(&a, depth - 1, used), self.grow(&b, depth - 1, used)] } }
            (Values::Names(x, all), Cut::Is(k)) => { let (a, b) = part(&|r| x[r] == k); Node::Two { column, at: crate::base::s(all[k].clone()), n, next: vec![self.grow(&a, depth - 1, used), self.grow(&b, depth - 1, used)] } }
            (Values::Names(x, all), _) => {
                let used: Vec<usize> = used.iter().copied().chain([f]).collect();
                let there: Vec<usize> = (0..all.len()).filter(|k| rows.iter().any(|r| x[*r] == *k)).collect();
                let next = there.iter().map(|k| { let v = part(&|r| x[r] == *k).0; self.grow(&v, depth - 1, &used) }).collect();
                Node::Each { column, names: there.iter().map(|k| all[*k].clone()).collect(), n, next }
            }
            _ => self.end(rows),
        }
    }
}
fn learn(set: &Set, w: &Way, rows: &[usize], chance: Option<(usize, Random)>) -> (Node, bool, Vec<f64>) {
    let mut l = Learner { s: set, w, chance, tie: false, gain: vec![0.0; set.fields.len()] };
    let t = l.grow(rows, w.depth, &[]);
    (t, l.tie, l.gain)
}

// ---------- a tree as a value ----------
fn put(t: &Node) -> Expr {
    let next = |v: &[Node]| list(v.iter().map(put).collect());
    let n = |n: usize| Expr::from(n as i64);
    match t {
        Node::End { says, n: m, right } => list(vec![s("end"), says.clone(), n(*m), real(*right)]),
        Node::Two { column, at, n: m, next: v } => list(vec![s("two"), s(column.clone()), at.clone(), n(*m), next(v)]),
        Node::Each { column, names, n: m, next: v } => list(vec![s("each"), s(column.clone()), list(names.iter().map(|x| s(x.clone())).collect()), n(*m), next(v)]),
    }
}
fn take(e: &Expr) -> Option<Node> {
    let whole = |e: &Expr| usize::try_from(e.as_i64()?).ok();
    let next = |e: &Expr| e.args().iter().map(take).collect::<Option<Vec<_>>>();
    let a = e.args_of("List")?;
    match (a.first()?.as_str()?, a) {
        ("end", [_, says, n, right]) => Some(Node::End { says: says.clone(), n: whole(n)?, right: num(right)? }),
        ("two", [_, c, at, n, v]) => Some(Node::Two { column: c.as_str()?.into(), at: at.clone(), n: whole(n)?, next: next(v).filter(|v| v.len() == 2)? }),
        ("each", [_, c, names, n, v]) => { let names: Vec<String> = names.args().iter().map(|x| x.as_str().map(String::from)).collect::<Option<_>>()?; Some(Node::Each { column: c.as_str()?.into(), n: whole(n)?, next: next(v).filter(|v| v.len() == names.len())?, names }) }
        _ => None,
    }
}
fn trees(e: &Expr) -> Option<Vec<Node>> {
    part(e, "Trees")?.args().iter().map(take).collect::<Option<Vec<_>>>().filter(|v| !v.is_empty())
}
pub fn is_tree(e: &Expr) -> bool {
    trees(e).is_some()
}
/// "outlook is sunny", "humidity at most 77.5", "humidity above 77.5"
fn answer(column: &str, at: &Expr, yes: bool) -> String {
    match at.as_str() { Some(n) => format!("{column} is {}{n}", if yes { "" } else { "not " }), None => format!("{column} {} {}", if yes { "at most" } else { "above" }, word(at)) }
}
fn ends(t: &Node, so_far: &mut Vec<String>, out: &mut Vec<(Vec<String>, Expr, usize, f64)>) {
    let mut down = |w: String, t: &Node| { so_far.push(w); ends(t, so_far, out); so_far.pop(); };
    match t {
        Node::End { says, n, right } => out.push((so_far.clone(), says.clone(), *n, *right)),
        Node::Two { column, at, next, .. } => for (k, t) in next.iter().enumerate() { down(answer(column, at, k == 0), t) },
        Node::Each { column, names, next, .. } => for (n, t) in names.iter().zip(next) { down(format!("{column} is {n}"), t) },
    }
}
fn right(says: &Expr, n: usize, right: f64) -> String {
    if says.as_str().is_some() { format!("{right} of {n}") } else { format!("mean of {}, ± {}", many(n, "row"), figure(right)) }
}
fn way(cx: &mut Cx, a: &[Expr]) -> R<Way> {
    let [depth, least, by, splits] = a else { return cx.refuse(No::Input, "Something about the tree is missing") };
    let whole = |e: &Expr, most: i64| e.as_i64().filter(|x| (1..=most).contains(x)).map(|x| x as usize);
    let (Some(depth), Some(least)) = (whole(depth, 30), whole(least, 1 << 30)) else { return cx.refuse(No::Input, "Depth is from 1 to 30 questions, and Smallest is the least number of rows at an end, 1 or more") };
    Ok(Way { depth, least, entropy: by.as_str() == Some("Entropy"), many: splits.as_str() == Some("Many") })
}
/// `DecisionTree[table, target, Depth, Smallest, Measure, Splits]`
pub fn tree(cx: &mut Cx, a: &[Expr]) -> R {
    let q = set(cx, &a[0], &a[1], false)?;
    let w = way(cx, &a[2..6])?;
    cx.spend(effort(&[240, q.n, q.fields.len(), w.depth.min(12)]))?;
    let all: Vec<usize> = (0..q.n).collect();
    let (t, tie, _) = learn(&q, &w, &all, None);
    let mut e = vec![];
    ends(&t, &mut vec![], &mut e);
    let numbers = matches!(q.goal.v, Values::Numbers(_));
    let mut rows: Vec<Expr> = e.iter().take(16).map(|(p, says, n, r)| rule(&if p.is_empty() { "always".into() } else { p.join(", ") }, s(format!("{} ({})", word(says), right(says, *n, *r))))).collect();
    if e.len() > 16 { rows.push(rule("more ends", Expr::from(e.len() as i64 - 16))) }
    if !numbers { rows.push(rule("right on the rows it was made from", s(format!("{} of {}", e.iter().map(|e| e.3).sum::<f64>(), q.n)))) }
    cx.note(say!("Each question is the one that leaves the least mixture, by {by}, at most {d} questions deep, and every end has at least {l}. A tree learns its own rows by heart, so how good it is only new rows can tell: HoldOutTest or CrossValidation", by = if numbers { "the squares around the mean" } else if w.entropy { "entropy" } else { "the Gini index" }, d = w.depth, l = many(w.least, "row")));
    if tie { cx.note("Two columns were equally good at some place, and the one that stands first in the table was asked") }
    let first = match &t { Node::End { .. } => "No question helps".to_string(), Node::Two { column, at, .. } => format!("It asks first: {}?", answer(column, at, true)), Node::Each { column, .. } => format!("It asks first for {column}") };
    let says = format!("A tree with {} for {} from {} rows. {first}", many(e.len(), "end"), q.goal.name, q.n);
    Ok(findings("DecisionTree", a, says, rows, vec![rule("Trees", list(vec![put(&t)])), rule("Goal", s(q.goal.name))]))
}
/// `TreeRules[tree]`
pub fn rules(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = trees(&a[0]) else { return cx.refuse(No::Input, "This is no tree") };
    if t.len() > 1 { return cx.refuse(No::Unsupported, "A forest votes with many trees, so it has no single list of rules. DecisionTree has one") }
    let mut e = vec![];
    ends(&t[0], &mut vec![], &mut e);
    let text = |v: Vec<String>| list(v.into_iter().map(s).collect());
    let c = vec![
        Column::of(cx, "if", &text(e.iter().map(|e| if e.0.is_empty() { "always".into() } else { e.0.join(" and ") }).collect()))?,
        Column::of(cx, "then", &list(e.iter().map(|e| e.1.clone()).collect()))?,
        Column::of(cx, "rows", &list(e.iter().map(|e| Expr::from(e.2 as i64)).collect()))?,
        Column::of(cx, if e[0].1.as_str().is_some() { "of these right" } else { "standard deviation" }, &list(e.iter().map(|e| if e.1.as_str().is_some() { Expr::from(e.3 as i64) } else { real(e.3) }).collect()))?,
    ];
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
fn lines(t: &Node, depth: usize, head: String, out: &mut Vec<(usize, String, bool)>) {
    match t {
        Node::End { says, n, right: r } => out.push((depth, format!("{head}{} ({})", word(says), if says.as_str().is_some() { format!("{r} of {n}") } else { many(*n, "row") }), true)),
        Node::Two { column, at, next, .. } => {
            out.push((depth, format!("{head}{}?", answer(column, at, true)), false));
            lines(&next[0], depth + 1, "yes: ".into(), out);
            lines(&next[1], depth + 1, "no: ".into(), out);
        }
        Node::Each { column, names, next, .. } => {
            out.push((depth, format!("{head}{column}?"), false));
            for (n, t) in names.iter().zip(next) { lines(t, depth + 1, format!("{n}: "), out) }
        }
    }
}
/// The tree as an outline: one line for each question and each end, those that follow a step to the right.
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = trees(&a[0]) else { return cx.refuse(No::Input, "This is no tree") };
    if t.len() > 1 { return cx.refuse(No::Unsupported, "A forest has too many trees for a drawing. DecisionTree makes one") }
    let mut l = vec![];
    lines(&t[0], 0, String::new(), &mut l);
    if l.len() > 80 { return cx.refuse(No::Unsupported, "This tree is too large for a drawing. A smaller Depth makes a smaller tree, and TreeRules lists its ends") }
    let (row, step) = (6.0, 6.0);
    let high = row * l.len() as f64;
    let y = |k: usize| high - row * (k as f64 + 0.5);
    let mut p = Picture::new([0.0, 100.0], [0.0, high]);
    for (k, (d, text, end)) in l.iter().enumerate() {
        let x = step * *d as f64 + 3.0;
        if let Some(up) = (0..k).rev().find(|j| l[*j].0 < *d) { p = p.line([[x - step, y(up) - 1.6], [x - step, y(k)], [x - 1.8, y(k)]], "dim", 1.0); }
        p = if *end { p.disc([x, y(k)], 1.3, "series1") } else { p.circle([x, y(k)], 1.3, "series1", 2.0) };
        let room = ((97.0 - x) / 1.85) as usize;
        let text = if text.chars().count() > room { text.chars().take(room.max(4) - 1).chain(['…']).collect() } else { text.clone() };
        p = p.text([x + 3.0, y(k) - 1.2], text, "ink", 1);
    }
    let ends = l.iter().filter(|l| l.2).count();
    Ok(Out::Done(p.say(say!("A tree with {n} ends. A ring is a question, a full point an end. The first question: {q}", n = ends, q = l[0].1.clone())).done()))
}
/// What a tree says of a row that is looked up by the name of a column, and the questions on the way.
fn follow<'t>(t: &'t Node, get: &dyn Fn(&str) -> Result<Expr, String>, path: &mut Vec<String>) -> Result<&'t Node, String> {
    let wrong = |c: &str, what: &str| format!("The column {c} needs {what}");
    match t {
        Node::End { .. } => Ok(t),
        Node::Two { column, at, next, .. } => {
            let v = get(column)?;
            let yes = match (at.as_str(), num(at), num(&v)) { (Some(n), _, _) => word(&v) == n, (_, Some(c), Some(x)) => x <= c, _ => return Err(wrong(column, "a number")) };
            path.push(answer(column, at, yes));
            follow(&next[usize::from(!yes)], get, path)
        }
        Node::Each { column, names, next, .. } => {
            let v = word(&get(column)?);
            let Some(k) = names.iter().position(|n| *n == v) else { return Err(wrong(column, &format!("one of {} here. No row with {v} came to this question", names.join(", ")))) };
            path.push(format!("{column} is {v}"));
            follow(&next[k], get, path)
        }
    }
}
/// The answer of many trees: the most votes, or the mean.
fn vote(v: &[Expr]) -> (Expr, usize) {
    if let Some(x) = v.iter().map(|e| if e.as_str().is_some() { None } else { num(e) }).collect::<Option<Vec<f64>>>() { return (real(mean(&x)), v.len()) }
    let mut names: Vec<String> = v.iter().map(word).collect();
    names.sort();
    let mut best = (String::new(), 0);
    let mut k = 0;
    while k < names.len() { let n = names[k..].iter().take_while(|x| **x == names[k]).count(); if n > best.1 { best = (names[k].clone(), n) } k += n; }
    (s(best.0), best.1)
}
pub fn is_row(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|l| !l.is_empty() && l.iter().all(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str().is_some() && (r[1].as_str().is_some() || num(&r[1]).is_some() || r[1].is_sym("True") || r[1].is_sym("False")))))
}
/// `TreePredict[tree, row]`
pub fn predict(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = trees(&a[0]) else { return cx.refuse(No::Input, "This is no tree") };
    let get = |c: &str| quod_area::forms::said(&a[1], c).cloned().ok_or_else(|| format!("The tree asks for {c}, which this row does not say"));
    let goal = part(&a[0], "Goal").and_then(Expr::as_str).unwrap_or("").to_string();
    let (mut all, mut path) = (vec![], vec![]);
    for t in &t {
        path.clear();
        match follow(t, &get, &mut path) { Ok(Node::End { says, n, right }) => all.push((says.clone(), *n, *right)), Ok(_) => {} Err(e) => return cx.refuse(No::Input, say!("{e}", e)) }
    }
    let (says, votes) = vote(&all.iter().map(|x| x.0.clone()).collect::<Vec<_>>());
    let mut rows = vec![];
    let text = if t.len() == 1 {
        rows.push(rule("because", s(if path.is_empty() { "the tree asks nothing".into() } else { path.join(", ") })));
        rows.push(rule("rows like it", s(right(&says, all[0].1, all[0].2))));
        format!("{goal}: {}", word(&says))
    } else if says.as_str().is_some() {
        rows.push(rule("votes", s(format!("{votes} of {} trees", t.len()))));
        format!("{goal}: {}, by {votes} of {} trees", word(&says), t.len())
    } else { format!("{goal}: {}, the mean of {} trees", word(&says), t.len()) };
    cx.note("This is what rows like it had, and no certainty. It holds only for rows of the kind that the tree was made from");
    Ok(findings("TreePredict", a, text, rows, vec![rule("Class", says)]))
}
fn of_row(q: &Set, r: usize) -> impl Fn(&str) -> Result<Expr, String> + '_ {
    move |c| q.fields.iter().find(|f| f.name == c).map(|f| match &f.v { Values::Numbers(x) => Expr::real(x[r]), Values::Names(x, all) => s(all[x[r]].clone()) }).ok_or_else(String::new)
}
/// A name that a tree has not met at this place gives no answer; the most frequent class or the mean stands in.
fn ask(q: &Set, t: &[Node], r: usize, else_: &Expr) -> Expr {
    let get = of_row(q, r);
    let v: Vec<Expr> = t.iter().filter_map(|t| match follow(t, &get, &mut vec![]) { Ok(Node::End { says, .. }) => Some(says.clone()), _ => None }).collect();
    if v.is_empty() { else_.clone() } else { vote(&v).0 }
}
fn truth(q: &Set, r: usize) -> Expr {
    match &q.goal.v { Values::Numbers(y) => Expr::real(y[r]), Values::Names(y, all) => s(all[y[r]].clone()) }
}
/// Many trees, each from rows drawn with putting back, and at each question only some of the columns (Breiman 2001).
fn plant(cx: &mut Cx, q: &Set, rows: &[usize], many: usize) -> R<Vec<(Node, Vec<bool>, Vec<f64>)>> {
    let d = q.fields.len();
    let some = if matches!(q.goal.v, Values::Numbers(_)) { d.div_ceil(3) } else { (d as f64).sqrt().floor() as usize }.max(1);
    cx.spend(effort(&[many, rows.len(), some, 200]))?;
    let w = Way { depth: 12, least: 1, entropy: false, many: false };
    let mut r = cx.random("forest")?;
    cx.rests_on(Basis::Sampled);
    Ok((0..many).map(|k| {
        let mut seen = vec![false; q.n];
        let mine: Vec<usize> = rows.iter().map(|_| { let x = rows[r.below(rows.len() as u64) as usize]; seen[x] = true; x }).collect();
        let (t, _, gain) = learn(q, &w, &mine, Some((some, Random::new(r.bits(), &format!("tree {k}")))));
        (t, seen, gain)
    }).collect())
}
fn usual(q: &Set, rows: &[usize]) -> Expr {
    vote(&rows.iter().map(|r| truth(q, *r)).collect::<Vec<_>>()).0
}
/// `RandomForest[table, target, Trees]`
pub fn forest(cx: &mut Cx, a: &[Expr]) -> R {
    let q = set(cx, &a[0], &a[1], false)?;
    let n = match a[2].as_i64() { Some(n) if (5..=1000).contains(&n) => n as usize, _ => return cx.refuse(No::Input, "Trees is from 5 to 1000") };
    let all: Vec<usize> = (0..q.n).collect();
    let f = plant(cx, &q, &all, n)?;
    // Every row is asked of the trees that have not seen it
    let mut pairs = vec![];
    for r in 0..q.n {
        let blind: Vec<Node> = f.iter().filter(|t| !t.1[r]).map(|t| t.0.clone()).collect();
        if !blind.is_empty() { pairs.push((truth(&q, r), ask(&q, &blind, r, &usual(&q, &all)))) }
    }
    cx.spend(effort(&[q.n, n, 20]))?;
    let mut rows = score(&q, &pairs, &all);
    let mut gain = vec![0.0; q.fields.len()];
    f.iter().for_each(|t| t.2.iter().enumerate().for_each(|(k, g)| gain[k] += g));
    let sum: f64 = gain.iter().sum();
    let mut order: Vec<usize> = (0..gain.len()).collect();
    order.sort_by(|a, b| gain[*b].total_cmp(&gain[*a]));
    if sum > 0.0 { for k in order.iter().take(10) { rows.1.push(rule(&format!("share of {}", q.fields[*k].name), s(format!("{} %", figure(100.0 * gain[*k] / sum))))) } }
    cx.note("Each row was judged only by the trees that were made without it (out of bag), so this is a fair guess for new rows of the same kind. The shares say how much each column took away from the mixture; columns that say the same share it");
    let says = format!("{n} trees for {} from {} rows. Unseen rows: {}", q.goal.name, q.n, rows.0);
    Ok(findings("RandomForest", a, says, rows.1, vec![rule("Trees", list(f.iter().map(|t| put(&t.0)).collect())), rule("Goal", s(q.goal.name.clone()))]))
}
/// How good predictions are, beside what whoever always says the most frequent class, or the mean, would reach.
fn score(q: &Set, pairs: &[(Expr, Expr)], from: &[usize]) -> (String, Vec<Expr>) {
    let n = pairs.len();
    let usual = usual(q, from);
    if matches!(q.goal.v, Values::Numbers(_)) {
        let off = |f: &dyn Fn(&(Expr, Expr)) -> f64| (pairs.iter().map(|p| f(p).powi(2)).sum::<f64>() / n.max(1) as f64).sqrt();
        let (x, y) = (off(&|p| num(&p.0).unwrap_or(0.0) - num(&p.1).unwrap_or(0.0)), off(&|p| num(&p.0).unwrap_or(0.0) - num(&usual).unwrap_or(0.0)));
        return (format!("off by {} (root of the mean square)", figure(x)), vec![rule("off by", s(figure(x))), rule("whoever always says the mean", s(format!("off by {}", figure(y)))), rule("Error", real(x))]);
    }
    let ok = pairs.iter().filter(|p| p.0 == p.1).count();
    let base = pairs.iter().filter(|p| p.0 == usual).count();
    let mut slips: Vec<(String, usize)> = vec![];
    for (t, g) in pairs.iter().filter(|p| p.0 != p.1) {
        let w = format!("{} taken for {}", word(t), word(g));
        match slips.iter_mut().find(|x| x.0 == w) { Some(x) => x.1 += 1, None => slips.push((w, 1)) }
    }
    slips.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let percent = |k: usize| format!("{k} of {n} ({} %)", figure(100.0 * k as f64 / n.max(1) as f64));
    let mut rows = vec![rule("right", s(percent(ok))), rule(&format!("whoever always says {}", word(&usual)), s(percent(base)))];
    if !slips.is_empty() { rows.push(rule("mistakes", s(slips.iter().take(8).map(|x| format!("{} {}", x.1, x.0)).collect::<Vec<_>>().join(", ")))) }
    rows.push(rule("Accuracy", Expr::frac(ok as i64, n.max(1) as i64)));
    (format!("{} right", percent(ok)), rows)
}
pub const METHODS: &[(&str, &str)] = &[("DecisionTree", "decision tree|tree|decisiontree"), ("RandomForest", "random forest|forest|randomforest"), ("NearestNeighbours", "nearest neighbours|nearest neighbors|k nearest neighbours|k nearest neighbors|k-nearest neighbours|k-nearest neighbors|knn|k-nn|nearest neighbour|nearest neighbor")];
pub fn is_method(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| METHODS.iter().any(|m| m.0 == t))
}
/// What a method says of the rows `test` when it has seen the rows `train`.
fn judge(cx: &mut Cx, q: &Set, method: &str, train: &[usize], test: &[usize]) -> R<Vec<(Expr, Expr)>> {
    let u = usual(q, train);
    let t: Vec<Node> = match method {
        "RandomForest" => plant(cx, q, train, 100)?.into_iter().map(|t| t.0).collect(),
        "DecisionTree" => { cx.spend(effort(&[400, train.len(), q.fields.len()]))?; vec![learn(q, &Way { depth: 4, least: 1, entropy: false, many: false }, train, None).0] }
        _ => {
            // Five neighbours, each column in the scale of the rows that were seen
            let c: Vec<&Vec<f64>> = q.fields.iter().filter_map(|f| if let Values::Numbers(x) = &f.v { Some(x) } else { None }).collect();
            if c.is_empty() { return cx.refuse(No::Input, "Nearest neighbours need columns of numbers") }
            cx.spend(effort(&[train.len(), test.len(), c.len() + 20]))?;
            let by: Vec<f64> = c.iter().map(|x| { let v: Vec<f64> = train.iter().map(|r| x[*r]).collect(); let m = mean(&v); (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() - 1) as f64).sqrt() }).map(|s| if s > 0.0 { s } else { f64::INFINITY }).collect();
            return Ok(test.iter().map(|r| {
                let mut d: Vec<(f64, usize)> = train.iter().map(|o| (c.iter().zip(&by).map(|(x, s)| ((x[*r] - x[*o]) / s).powi(2)).sum(), *o)).collect();
                d.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                (truth(q, *r), vote(&d.iter().take(5).map(|x| truth(q, x.1)).collect::<Vec<_>>()).0)
            }).collect());
        }
    };
    Ok(test.iter().map(|r| (truth(q, *r), ask(q, &t, *r, &u))).collect())
}
fn settings(method: &str) -> &'static str {
    match method { "RandomForest" => "a random forest of 100 trees", "DecisionTree" => "a decision tree with at most 4 questions one after the other, by the Gini index", _ => "the 5 nearest neighbours, every column divided by its standard deviation" }
}
fn mixed_up(cx: &mut Cx, n: usize) -> R<Vec<usize>> {
    let mut r = cx.random("rows kept aside")?;
    let mut v: Vec<usize> = (0..n).collect();
    for k in (1..n).rev() { v.swap(k, r.below(k as u64 + 1) as usize); }
    cx.rests_on(Basis::Sampled);
    Ok(v)
}
/// `HoldOutTest[table, target, method, Share]`
pub fn hold_out(cx: &mut Cx, a: &[Expr]) -> R {
    let method = a[2].as_str().unwrap_or("");
    let q = set(cx, &a[0], &a[1], method == "NearestNeighbours")?;
    let Some(share) = num(&a[3]).filter(|s| *s > 0.0 && *s < 1.0) else { return cx.refuse(No::Input, "The share that is kept aside lies between 0 and 1") };
    let m = ((q.n as f64 * share).round() as usize).clamp(1, q.n - 1);
    if q.n < 10 { return cx.refuse(No::Input, say!("{n} rows are too few to keep some aside", n = q.n)) }
    let v = mixed_up(cx, q.n)?;
    let pairs = judge(cx, &q, method, &v[m..], &v[..m])?;
    let (says, rows) = score(&q, &pairs, &v[m..]);
    cx.note(say!("{m} of {n} rows were chosen by chance and kept aside. The method, {how}, never saw them. Another choice gives another figure; CrossValidation gives every row its turn", m, n = q.n, how = settings(method)));
    Ok(findings("HoldOutTest", a, format!("On {} that were kept aside: {says}", many(m, "row")), rows, vec![]))
}
/// `CrossValidation[table, target, method, Parts]`
pub fn cross(cx: &mut Cx, a: &[Expr]) -> R {
    let method = a[2].as_str().unwrap_or("");
    let q = set(cx, &a[0], &a[1], method == "NearestNeighbours")?;
    let k = match a[3].as_i64() { Some(k) if k > 1 && k <= q.n as i64 && k <= 50 => k as usize, _ => return cx.refuse(No::Input, "The rows are cut into 2 to 50 parts, and not into more than there are rows") };
    if q.n < 10 { return cx.refuse(No::Input, say!("{n} rows are too few for this", n = q.n)) }
    let v = mixed_up(cx, q.n)?;
    let (mut pairs, mut each) = (vec![], vec![]);
    for f in 0..k {
        let (test, train): (Vec<_>, Vec<_>) = v.iter().enumerate().partition(|(i, _)| i % k == f);
        let [test, train] = [test, train].map(|x| x.into_iter().map(|x| *x.1).collect::<Vec<usize>>());
        let p = judge(cx, &q, method, &train, &test)?;
        each.push(p.iter().filter(|p| p.0 == p.1).count() as f64 / p.len() as f64);
        pairs.extend(p);
    }
    let (says, mut rows) = score(&q, &pairs, &v);
    if matches!(q.goal.v, Values::Names(..)) {
        let (lo, hi) = each.iter().fold((1.0f64, 0.0f64), |e, x| (e.0.min(*x), e.1.max(*x)));
        rows.insert(1, rule("from part to part", s(format!("{} % to {} %", figure(100.0 * lo), figure(100.0 * hi)))));
    }
    cx.note(say!("The rows were cut into {k} parts by chance. Each part was judged once by {how} that had seen only the others", k, how = settings(method)));
    Ok(findings("CrossValidation", a, format!("Every row judged unseen: {says}"), rows, vec![]))
}
/// `SplitRows[table, Share]`: the rows to learn from, and those kept aside, both in the order of the table.
pub fn split(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = Table::of(&a[0]) else { return cx.refuse(No::Input, "This needs a table") };
    let Some(share) = num(&a[1]).filter(|s| *s > 0.0 && *s < 1.0) else { return cx.refuse(No::Input, "The share that is kept aside lies between 0 and 1") };
    if t.rows < 2 { return cx.refuse(No::Input, "A table with fewer than two rows cannot be parted") }
    let m = ((t.rows as f64 * share).round() as usize).clamp(1, t.rows - 1);
    cx.spend(effort(&[60, t.rows, t.columns.len()]))?;
    let v = mixed_up(cx, t.rows)?;
    let mut both = vec![];
    for part in [&v[m..], &v[..m]] {
        let mut rows = part.to_vec();
        rows.sort_unstable();
        let mut c = vec![];
        for x in &t.columns { c.push(Column::of(cx, &x.name, &list(rows.iter().map(|r| x.at(*r).unwrap_or_else(|| Expr::call("Missing", vec![]))).collect()))?) }
        both.push(Table::new(c).expr(cx)?);
    }
    cx.note(say!("{n} rows to learn from and {m} kept aside, chosen by chance", n = t.rows - m, m));
    Ok(Out::Done(list(both)))
}
