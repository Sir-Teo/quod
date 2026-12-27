//! Sorting and searching, step by step. Every method runs on the places of the things only, and writes down what it does.
use crate::tool::{done, film, named, rule, whole};
use quod_area::draw::Picture;
use quod_area::tables::{Column, Table};
use quod_area::{fold, say, Cx, No, R};
use quod_expr::Expr;

/// One moment: the order of the things, the places that are looked at, whether they were moved, and in words what happens.
#[derive(Clone, Debug)]
pub struct Moment { pub v: Vec<usize>, look: Vec<usize>, moved: bool, fixed: Vec<bool>, say: String }
/// Records what a method does. The things are known by their rank, so equal ones have the same.
pub struct Log<'a> { pub v: Vec<usize>, names: &'a [String], fixed: Vec<bool>, pub film: Vec<Moment>, pub looks: usize, pub moves: usize }
impl<'a> Log<'a> {
    pub fn new(v: Vec<usize>, names: &'a [String]) -> Log<'a> {
        let mut l = Log { fixed: vec![false; v.len()], v, names, film: vec![], looks: 0, moves: 0 };
        l.told(vec![], false, "This is how they stand at the beginning".into());
        l
    }
    fn n(&self, k: usize) -> &str {
        &self.names[self.v[k]]
    }
    fn told(&mut self, look: Vec<usize>, moved: bool, say: String) {
        self.film.push(Moment { v: self.v.clone(), look, moved, fixed: self.fixed.clone(), say });
    }
    /// Is the thing in place i larger than the one in place j?
    fn larger(&mut self, i: usize, j: usize) -> bool {
        self.looks += 1;
        let r = self.v[i] > self.v[j];
        self.told(vec![i, j], false, format!("Compare {} and {}: {}", self.n(i), self.n(j), if r { format!("{} is larger", self.n(i)) } else if self.v[i] == self.v[j] { "they are equal".into() } else { format!("{} is smaller", self.n(i)) }));
        r
    }
    fn swap(&mut self, i: usize, j: usize) {
        if i == j { return }
        self.moves += 1;
        self.v.swap(i, j);
        self.told(vec![i, j], true, format!("Swap {} and {}", self.n(j), self.n(i)));
    }
    fn fix(&mut self, k: usize) {
        self.fixed[k] = true;
    }
    fn end(&mut self) {
        self.fixed.fill(true);
        self.told(vec![], false, format!("Sorted, after {} comparisons and {} moves", self.looks, self.moves));
    }
}
type Method = (&'static str, &'static str, fn(&mut Log));
pub const METHODS: [Method; 6] = [
    ("bubble sort|bubble|bubblesort", "Neighbours in the wrong order are swapped, from left to right, until a pass needs no swap", |l| {
        for end in (1..l.v.len()).rev() {
            let mut any = false;
            for k in 0..end { if l.larger(k, k + 1) { l.swap(k, k + 1); any = true } }
            l.fix(end);
            if !any { break }
        }
    }),
    ("insertion sort|insertion|insertionsort", "One after the other is taken and moved to the left until it is in its place, as with cards in a hand", |l| {
        for k in 1..l.v.len() { let mut j = k; while j > 0 && l.larger(j - 1, j) { l.swap(j - 1, j); j -= 1 } }
    }),
    ("selection sort|selection|selectionsort", "The smallest of the rest is looked for and put to the front", |l| {
        for k in 0..l.v.len().saturating_sub(1) {
            let mut least = k;
            for j in k + 1..l.v.len() { if l.larger(least, j) { least = j } }
            l.swap(k, least);
            l.fix(k);
        }
    }),
    ("quicksort|quick sort|quick", "The last one of a part is the pivot: all smaller ones go to its left, and then both sides are sorted in the same way", |l| {
        // The parts that are left, the next one last
        let mut parts = vec![(0, l.v.len())];
        while let Some((a, b)) = parts.pop() {
            if b - a < 2 { if b > a { l.fix(a) } continue }
            let mut place = a;
            for j in a..b - 1 { if l.larger(b - 1, j) { l.swap(place, j); place += 1 } }
            l.swap(place, b - 1);
            l.fix(place);
            parts.extend([(place + 1, b), (a, place)]);
        }
    }),
    ("merge sort|merge|mergesort", "Halves are sorted by themselves and then merged: the smaller one of the two in front is taken each time", |l| {
        fn part(l: &mut Log, a: usize, b: usize) {
            if b - a < 2 { return }
            let m = (a + b) / 2;
            part(l, a, m);
            part(l, m, b);
            let (mut i, mut j, mut out) = (a, m, vec![]);
            while i < m || j < b { if j == b || i < m && !l.larger(i, j) { out.push(l.v[i]); i += 1 } else { out.push(l.v[j]); j += 1 } }
            if l.v[a..b] != out[..] {
                l.moves += b - a;
                l.v[a..b].copy_from_slice(&out);
                let row = (a..b).map(|k| l.n(k).to_string()).collect::<Vec<_>>().join(", ");
                l.told((a..b).collect(), true, format!("Merged: {row}"));
            }
        }
        let n = l.v.len();
        part(l, 0, n);
    }),
    ("heap sort|heap|heapsort", "The things are put into a heap, where nobody is smaller than the two below. Its top is the largest: it goes to the end, and the heap is repaired", |l| {
        fn sink(l: &mut Log, mut k: usize, n: usize) {
            while 2 * k + 1 < n {
                let mut c = 2 * k + 1;
                if c + 1 < n && l.larger(c + 1, c) { c += 1 }
                if !l.larger(c, k) { return }
                l.swap(k, c);
                k = c;
            }
        }
        let n = l.v.len();
        for k in (0..n / 2).rev() { sink(l, k, n) }
        for end in (1..n).rev() { l.swap(0, end); l.fix(end); sink(l, 0, end) }
    }),
];
fn name(m: &Method) -> &'static str {
    m.0
}
pub fn names(f: &mut dyn FnMut(&str)) {
    METHODS.iter().flat_map(|m| m.0.split('|')).for_each(f);
}
pub fn read_method(t: &str) -> Option<Expr> {
    named(&METHODS, name, t).map(|m| Expr::str(m.1))
}
pub fn is_method(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| named(&METHODS, name, t).is_some())
}
/// Numbers, or words that go by the alphabet, 2 to 40 of them: as many as fit into a picture.
pub fn is_things(e: &Expr) -> bool {
    e.is_list() && (2..=40).contains(&e.len()) && ((0..e.len()).all(|k| e.at(k).is_some_and(|x| x.as_rat().is_some())) || (0..e.len()).all(|k| e.at(k).is_some_and(|x| x.as_str().is_some_and(|t| !t.is_empty() && t.len() < 40))))
}
pub fn read_things(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches(['{', '}', '[', ']']).replace(" and ", ",").replace(',', " ");
    let w: Vec<&str> = t.split_whitespace().collect();
    if w.iter().all(|w| w.chars().all(char::is_alphabetic)) { return Some(Expr::list(w.iter().map(|w| Expr::str(*w)).collect())).filter(is_things) }
    w.iter().map(|w| quod_num::Rat::parse(w).map(Expr::rat)).collect::<Option<Vec<_>>>().map(Expr::list).filter(is_things)
}
/// "show quicksort on 5 2 8 1", "5, 2, 8 bubble sort step by step".
pub fn question(t: &str) -> Option<Expr> {
    let t = fold(t.trim().trim_end_matches(['?', '.', '!']));
    let mut t = t.trim().trim_end_matches("step by step").trim_end().trim_end_matches("with steps").trim_end();
    for w in ["please ", "show me ", "show ", "how does ", "do ", "run ", "explain ", "demonstrate ", "simulate ", "visualize ", "visualise ", "animate ", "a ", "the ", "steps of ", "use ", "perform ", "apply "] { t = t.strip_prefix(w).unwrap_or(t) }
    METHODS.iter().flat_map(|m| m.0.split('|').map(|n| (m.0.split('|').next().unwrap_or(""), n))).find_map(|(name, n)| {
        let list = match t.strip_prefix(n) {
            Some(r) => { let r = r.strip_prefix(' ')?.trim_start(); ["on the list ", "on the numbers ", "the list ", "the numbers ", "on ", "of ", "for ", "with ", "to "].iter().find_map(|w| r.strip_prefix(w)).unwrap_or(r) }
            None => t.strip_suffix(n)?.strip_suffix(' ')?,
        };
        // Words without commas may be a part of the sentence
        if !list.contains(',') && !list.contains(|c: char| c.is_ascii_digit()) { return None }
        Some(Expr::call("SortBySteps", vec![read_things(list)?, Expr::str(name)]))
    })
}
/// Ranks, and what each rank is called.
fn ranks(cx: &Cx, e: &Expr) -> R<(Vec<usize>, Vec<String>, Vec<Expr>)> {
    if !is_things(e) { return cx.refuse(No::Input, "What is sorted here are 2 to 40 numbers, or as many words") }
    let v: Vec<Expr> = (0..e.len()).filter_map(|k| e.at(k)).collect();
    let less = |a: &Expr, b: &Expr| match (a.as_rat(), b.as_rat()) { (Some(a), Some(b)) => a.cmp(&b), _ => { let t = |e: &Expr| fold(e.as_str().unwrap_or("")); t(a).cmp(&t(b)) } };
    let mut s = v.clone();
    s.sort_by(less);
    s.dedup_by(|a, b| less(a, b).is_eq());
    let r = v.iter().map(|x| s.iter().position(|y| less(x, y).is_eq()).unwrap_or(0)).collect();
    Ok((r, s.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), String::from)).collect(), s))
}
fn method(cx: &Cx, e: &Expr) -> R<&'static Method> {
    match e.as_str().and_then(|t| named(&METHODS, name, t)) { Some((m, _)) => Ok(m), None => cx.refuse(No::Input, "The methods here are bubble sort, insertion sort, selection sort, quicksort, merge sort and heap sort") }
}
fn ran<'a>(cx: &Cx, m: &Method, v: Vec<usize>, names: &'a [String]) -> R<Log<'a>> {
    cx.spend(200_000)?;
    let mut l = Log::new(v, names);
    (m.2)(&mut l);
    l.end();
    Ok(l)
}
/// The sorted list, and every move as a step.
pub fn sort(cx: &mut Cx, a: &[Expr]) -> R {
    let ((v, names, things), m) = (ranks(cx, &a[0])?, method(cx, &a[1])?);
    let l = ran(cx, m, v, &names)?;
    if cx.explains() {
        for f in l.film.iter().filter(|f| f.moved) { cx.step("MoveInPlace", Expr::str(f.say.clone()), Expr::list(f.v.iter().map(|k| things[*k].clone()).collect())) }
    }
    cx.note(m.1);
    cx.note(say!("It took {looks} comparisons and {moves} {what}", looks = l.looks, moves = l.moves, what = if m.0.starts_with("merge") { "places written anew" } else { "swaps" }));
    done(Expr::list(l.v.iter().map(|k| things[*k].clone()).collect()))
}
pub fn play(cx: &mut Cx, a: &[Expr]) -> R {
    let ((v, names, _), m) = (ranks(cx, &a[0])?, method(cx, &a[1])?);
    let l = ran(cx, m, v, &names)?;
    cx.note(m.1);
    film(cx, Expr::call("SortingAt", vec![a[0].clone(), a[1].clone(), Expr::sym("k")]), "k", "step", (0, l.film.len() as i64 - 1), vec![])
}
/// The bars after so many steps. What is looked at is marked by a colour and by arrows under the bars, what is in its place by a line.
pub fn at(cx: &mut Cx, a: &[Expr]) -> R {
    let ((v, names, things), m) = (ranks(cx, &a[0])?, method(cx, &a[1])?);
    let l = ran(cx, m, v, &names)?;
    let k = whole(cx, &a[2], 0, l.film.len() as i64 - 1, "The step")? as usize;
    let f = &l.film[k];
    let n = f.v.len() as f64;
    // Bars as high as their numbers if these are not too far apart, and otherwise as high as their rank
    let size: Option<Vec<f64>> = things.iter().map(|x| x.as_rat().map(|r| r.to_f64())).collect();
    let high: Vec<f64> = match size { Some(s) if s[0] > 0.0 && s[s.len() - 1] < 60.0 * s[0] => s.iter().map(|x| x / s[s.len() - 1]).collect(), _ => (0..things.len()).map(|k| (k + 1) as f64 / things.len() as f64).collect() };
    let tall = 0.5 * n.max(6.0);
    let mut p = Picture::new([-0.2, n + 0.2], [-0.32 * tall, 1.12 * tall]);
    for (k, r) in f.v.iter().enumerate() {
        let (x, h) = (k as f64, high[*r] * tall);
        let on = f.look.contains(&k);
        let colour = if on { if f.moved { "series2" } else { "series1" } } else if f.fixed[k] { "series3" } else { "faint" };
        let c = [[x + 0.08, 0.0], [x + 0.92, 0.0], [x + 0.92, h], [x + 0.08, h]];
        p = p.area(c, colour).line([c[0], c[1], c[2], c[3], c[0]], if on { "ink" } else { "dim" }, if on { 1.8 } else { 0.8 });
        if n <= 24.0 { p = p.text([x + 0.5, h + 0.05 * tall], names[*r].clone(), "ink", 0) }
        if on { let d = 0.07 * tall; p = p.area([[x + 0.5, -0.02 * tall], [x + 0.5 - d.min(0.4), -0.02 * tall - d], [x + 0.5 + d.min(0.4), -0.02 * tall - d]], "ink") } else if f.fixed[k] { p = p.line([[x + 0.08, -0.03 * tall], [x + 0.92, -0.03 * tall]], "ink", 2.0) }
    }
    let row = f.v.iter().map(|r| names[*r].as_str()).collect::<Vec<_>>().join(", ");
    done(p.text([n / 2.0, -0.22 * tall], f.say.clone(), "ink", 0).say(say!("Step {k}. {what}. The row: {row}", k, what = f.say.clone(), row)).done())
}
/// The same list with every method.
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, names, _) = ranks(cx, &a[0])?;
    let mut rows = vec![];
    for m in &METHODS { let l = ran(cx, m, v.clone(), &names)?; rows.push((m.0.split('|').next().unwrap_or(""), l.looks as i64, l.moves as i64)) }
    cx.note("For merge sort the moves are places that are written anew, for the others swaps. For a few things the simple methods do well; for many, quicksort, merge sort and heap sort need far fewer comparisons");
    let t = Table::new(vec![Column::of(cx, "method", &Expr::list(rows.iter().map(|r| Expr::str(r.0)).collect()))?, Column::of(cx, "comparisons", &Expr::ints(rows.iter().map(|r| r.1).collect::<Vec<_>>()))?, Column::of(cx, "moves", &Expr::ints(rows.iter().map(|r| r.2).collect::<Vec<_>>()))?]);
    let e = t.expr(cx)?;
    done(e)
}

// ---------- searching ----------
const SEARCHES: [&str; 2] = ["binary search", "linear search"];
pub fn is_search(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SEARCHES.contains(&t))
}
pub fn read_search(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    Some(Expr::str(match t.trim_end_matches(" search") { "binary" => SEARCHES[0], "linear" | "sequential" => SEARCHES[1], _ => return None }))
}
/// What is still possible, the place that is looked at, and in words what comes of it.
struct Look { from: usize, to: usize, at: usize, say: String }
struct Search { v: Vec<usize>, names: Vec<String>, looks: Vec<Look>, found: Option<usize> }
fn search(cx: &mut Cx, a: &[Expr]) -> R<Search> {
    let halves = a[2].as_str() == Some(SEARCHES[0]);
    // The thing is put behind the list, so that it is compared in the same way
    let mut all: Vec<Expr> = (0..a[0].len()).filter_map(|k| a[0].at(k)).collect();
    if !is_things(&a[0]) || all.len() > 39 || a[1].as_rat().is_some() != all[0].as_rat().is_some() { return cx.refuse(No::Input, "What is searched here is a list of 2 to 39 numbers for a number, or of words for a word") }
    all.push(a[1].clone());
    let (mut v, names, _) = ranks(cx, &Expr::list(all))?;
    let x = v.pop().unwrap_or(0);
    if halves && v.windows(2).any(|w| w[0] > w[1]) {
        v.sort_unstable();
        cx.note("Halving only works in a sorted list, so the list was sorted first. The place is the one in the sorted list");
    }
    let (mut from, mut to, mut looks, mut found) = (0, v.len(), vec![], None);
    while from < to && found.is_none() {
        let at = if halves { (from + to - 1) / 2 } else { from };
        let (n, w) = (&names[v[at]], &names[x]);
        let old = (from, to);
        let say = if v[at] == x { found = Some(at); format!("{n} is found in place {}", at + 1) } else if !halves { from += 1; format!("{n} is not {w}, go on") } else if v[at] < x { from = at + 1; format!("{n} is smaller than {w}: only the right part is left") } else { to = at; format!("{n} is larger than {w}: only the left part is left") };
        looks.push(Look { from: old.0, to: old.1, at, say });
    }
    if found.is_none() { looks.push(Look { from, to: from, at: usize::MAX, say: format!("{} is not in the list", names[x]) }) }
    Ok(Search { v, names, looks, found })
}
/// The place, from 1 on, or that it is not there.
pub fn find(cx: &mut Cx, a: &[Expr]) -> R {
    let s = search(cx, a)?;
    for (k, l) in s.looks.iter().enumerate() { cx.step("LookAt", Expr::str(format!("look {}", k + 1)), Expr::str(l.say.clone())) }
    let n = s.looks.len() - usize::from(s.found.is_none());
    done(Expr::list(vec![rule("place", s.found.map_or(Expr::str("not in the list"), |k| Expr::from(k as i64 + 1))), rule("looks", Expr::from(n as i64))]))
}
pub fn search_film(cx: &mut Cx, a: &[Expr]) -> R {
    let n = search(cx, a)?.looks.len();
    film(cx, Expr::call("SearchAt", vec![a[0].clone(), a[1].clone(), a[2].clone(), Expr::sym("k")]), "k", "look", (0, n as i64), vec![])
}
pub fn search_at(cx: &mut Cx, a: &[Expr]) -> R {
    let s = search(cx, a)?;
    let k = whole(cx, &a[3], 0, s.looks.len() as i64, "The look")? as usize;
    let n = s.v.len();
    let l = k.checked_sub(1).map(|k| &s.looks[k]);
    let (from, to) = l.map_or((0, n), |l| (l.from, l.to));
    let mut p = Picture::new([-0.2, n as f64 + 0.2], [-2.0, 1.4]);
    for (j, r) in s.v.iter().enumerate() {
        let x = j as f64;
        let c = [[x, 0.0], [x + 1.0, 0.0], [x + 1.0, 1.0], [x, 1.0]];
        let here = l.is_some_and(|l| l.at == j);
        if here { p = p.area(c, "tint1") }
        p = p.line([c[0], c[1], c[2], c[3], c[0]], if here { "ink" } else { "dim" }, if here { 2.0 } else { 0.8 }).text([x + 0.5, 0.5], s.names[*r].clone(), if (from..to).contains(&j) { "ink" } else { "dim" }, 0);
        // What is out is crossed, not only paler
        if !(from..to).contains(&j) { p = p.line([[x + 0.1, 0.1], [x + 0.9, 0.9]], "dim", 1.0) }
        if here { p = p.area([[x + 0.5, -0.08], [x + 0.25, -0.5], [x + 0.75, -0.5]], "ink") }
    }
    let said = l.map_or_else(|| format!("{n} places are possible"), |l| l.say.clone());
    done(p.text([n as f64 / 2.0, -1.3], said.clone(), "ink", 0).say(say!("Look {k}: {said}", k, said)).done())
}

// ---------- the sieve ----------
/// Which prime crossed a number out; 0 for the primes, and for those that are still open.
fn sieve(n: usize, rounds: usize) -> (Vec<usize>, Vec<usize>) {
    let (mut out, mut used) = (vec![0; n + 1], vec![]);
    for p in 2..=n {
        if p * p > n || used.len() == rounds { break }
        if out[p] > 0 { continue }
        used.push(p);
        for m in (p * p..=n).step_by(p) { if out[m] == 0 { out[m] = p } }
    }
    (out, used)
}
pub fn sieve_film(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 4, 200, "The last number")?;
    let used = sieve(n as usize, usize::MAX).1;
    cx.note(say!("One prime after the other crosses out its multiples, beginning with its square. After {p} nothing is left to do, because the square of the next prime is larger than {n}", p = used[used.len() - 1], n));
    film(cx, Expr::call("SieveAt", vec![a[0].clone(), Expr::sym("k")]), "k", "round", (0, used.len() as i64), vec![])
}
pub fn sieve_at(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 4, 200, "The last number")? as usize;
    let all = sieve(n, usize::MAX).1;
    let k = whole(cx, &a[1], 0, all.len() as i64, "The round")? as usize;
    let (out, used) = sieve(n, k);
    let last = used.last().copied();
    let over = k == all.len();
    let rows = n.div_ceil(10);
    let mut p = Picture::new([-0.2, 10.2], [-1.2, rows as f64 + 0.2]);
    for m in 1..=n {
        let (x, y) = (((m - 1) % 10) as f64, (rows - 1 - (m - 1) / 10) as f64);
        let prime = m > 1 && out[m] == 0 && (over || used.contains(&m));
        let new = last.is_some_and(|q| out[m] == q);
        if new { p = p.area([[x + 0.05, y + 0.05], [x + 0.95, y + 0.05], [x + 0.95, y + 0.95], [x + 0.05, y + 0.95]], "tint1") }
        p = p.text([x + 0.5, y + 0.5], m.to_string(), if m == 1 || out[m] > 0 { "dim" } else { "ink" }, 0);
        if out[m] > 0 || m == 1 { p = p.line([[x + 0.2, y + 0.2], [x + 0.8, y + 0.8]], "dim", 1.2) }
        if prime { p = p.circle([x + 0.5, y + 0.5], 0.42, "series1", 1.8) }
    }
    let said = match last { None => "1 is no prime. All others are still open".into(), Some(q) => format!("Multiples of {q} from {} on are crossed out{}", q * q, if over { ". What is left is prime" } else { "" }) };
    done(p.text([5.0, -0.6], said.clone(), "ink", 0).say(say!("Round {k}: {said}. Not crossed out: {n} numbers", k, said, n = (2..=n).filter(|m| out[*m] == 0).count())).done())
}
