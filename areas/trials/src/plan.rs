//! Plans of experiments: which settings to try in which run, in an order made by chance, so that nothing that changes in the
//! course of the day can pass for an effect. The same seed always gives the same order.
use crate::read::*;
use quod_area::forms::figure;
use quod_area::tables::{Column, Table};
use quod_area::{say, Basis, Cx, No, Out, Random, R};
use quod_expr::Expr;

fn shuffle<T>(v: &mut [T], r: &mut Random) {
    for k in (1..v.len()).rev() { v.swap(k, r.below(k as u64 + 1) as usize) }
}
/// Puts the runs into the order of the seed; 0 keeps the order in which the plan is written down.
fn order<T>(cx: &mut Cx, v: &mut [T], seed: &Expr, name: &str) -> R<()> {
    let Some(k) = seed.as_i64().and_then(|k| u64::try_from(k).ok()) else { return cx.refuse(No::Input, "The seed is a whole number from 0 on. 0 keeps the runs in the order of the plan") };
    if k == 0 { cx.note("The runs stand in the order of the plan. Do them in an order made by chance, or something that changes in the course of the day looks like an effect"); return Ok(()) }
    shuffle(v, &mut Random::new(k, name));
    cx.note(say!("Do the runs in this order. It was made by chance with the seed {k}, and the same seed gives it again", k = k as i64));
    Ok(())
}
fn table(cx: &mut Cx, names: &[String], rows: Vec<Vec<Expr>>) -> R {
    let run = Expr::ints((1..=rows.len() as i64).collect());
    let mut c = vec![Column::of(cx, "run", &run)?];
    for (k, n) in names.iter().enumerate() { let v = Expr::list(rows.iter().map(|r| r[k].clone()).collect()); c.push(Column::of(cx, n, &v)?) }
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
fn factors_of(cx: &mut Cx, e: &Expr) -> R<Vec<(String, Vec<Expr>)>> {
    match settings(e) { Some(f) => Ok(f), None => cx.refuse(No::Input, "Say the factors as {2, 2, 3}, how many settings each has, or with names as in {\"heat\" -> {20, 30}, \"time\" -> {5, 10, 15}}") }
}
/// Every combination, the first factor changing fastest, as F. Yates wrote them.
pub fn factorial(cx: &mut Cx, a: &[Expr]) -> R {
    let f = factors_of(cx, &a[0])?;
    let Some(again) = whole(&a[1]).filter(|n| (1..=50).contains(n)) else { return cx.refuse(No::Input, "Every combination is done 1 to 50 times") };
    let runs = f.iter().try_fold(again, |n, x| n.checked_mul(x.1.len())).filter(|n| *n <= 1024);
    let Some(runs) = runs else { return cx.refuse(No::Unsupported, "This would take more than 1,024 runs. FractionalPlan needs far fewer of them for factors with two settings") };
    cx.spend((runs * f.len() * 80) as u64)?;
    let once = runs / again;
    let mut rows: Vec<Vec<Expr>> = (0..runs).map(|k| { let mut k = k % once; f.iter().map(|x| { let v = x.1[k % x.1.len()].clone(); k /= x.1.len(); v }).collect() }).collect();
    cx.note(say!("{all} combinations{again}, so {runs} runs. Each factor can be judged by all of them", all = once, again = if again > 1 { format!(", each {again} times") } else { String::new() }, runs));
    if again == 1 { cx.note("Every combination is done only once. How much the results scatter by themselves shows only if some runs are done again") }
    order(cx, &mut rows, &a[2], "factorial plan")?;
    table(cx, &f.into_iter().map(|x| x.0).collect::<Vec<_>>(), rows)
}

// ---------- with fewer runs ----------
/// The columns of more factors than the runs allow for are products of others. `gens[j]` says of which of the first `p`.
struct Fraction {
    p: usize,
    gens: Vec<u32>,
    /// The shortest product of factors that is always the same.
    resolution: u32,
}
/// Searches for products so that the shortest word is as long as can be.
fn fraction(cx: &mut Cx, k: usize, p: usize) -> R<Fraction> {
    if k == p { return Ok(Fraction { p, gens: vec![], resolution: 0 }) }
    // Long products first: with them the words get long
    let mut all: Vec<u32> = (1u32..1 << p).filter(|w| w.count_ones() > 1).collect();
    all.sort_by_key(|w| (std::cmp::Reverse(w.count_ones()), *w));
    struct Search<'a> { all: &'a [u32], p: usize, need: usize, least: u32, left: u64 }
    impl Search<'_> {
        /// `words` are all products of the words so far, the empty one among them.
        fn go(&mut self, from: usize, gens: &mut Vec<u32>, words: &[u32]) -> bool {
            if gens.len() == self.need { return true }
            for i in from..self.all.len() {
                if self.left < words.len() as u64 { return false }
                self.left -= words.len() as u64;
                let w = self.all[i] | 1 << (self.p + gens.len());
                if words.iter().any(|x| (x ^ w).count_ones() < self.least) { continue }
                let next: Vec<u32> = words.iter().copied().chain(words.iter().map(|x| x ^ w)).collect();
                gens.push(self.all[i]);
                if self.go(i + 1, gens, &next) { return true }
                gens.pop();
            }
            false
        }
    }
    // Longer words than p + 1 are impossible, and from 3 on there is always a plan, because k is less than 2^p
    for least in (3..=p as u32 + 1).rev() {
        // More than half as many factors as runs cannot do without a word of three
        if least > 3 && k > 1 << (p - 1) { continue }
        cx.spend(200_000)?;
        let mut s = Search { all: &all, p, need: k - p, least, left: 4_000_000 };
        let mut gens = vec![];
        if s.go(0, &mut gens, &[0]) { return Ok(Fraction { p, gens, resolution: least }) }
    }
    cx.refuse(No::Unsupported, "No plan was found for so many factors in so few runs")
}
const ROMAN: [&str; 12] = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI"];
fn letter(k: usize) -> String {
    // I is left out, because it stands for the product that is always 1
    ((b'A' + k as u8 + (k >= 8) as u8) as char).to_string()
}
pub fn fractional(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = whole(&a[0]).filter(|k| (3..=15).contains(k)) else { return cx.refuse(No::Input, "This is for 3 to 15 factors with two settings each") };
    let runs = match whole(&a[1]) { Some(0) => (k + 1).next_power_of_two().max(4), Some(n) if n.is_power_of_two() && (4..=64).contains(&n) && n > k => n, _ => return cx.refuse(No::Input, say!("The number of runs is a power of two, more than the {k} factors and at most 64: 4, 8, 16, 32 or 64", k)) };
    let p = runs.trailing_zeros() as usize;
    if p > k { return cx.refuse(No::Input, say!("All combinations of {k} factors are only {all} runs. FactorialPlan makes that plan", k, all = 1usize << k)) }
    let f = fraction(cx, k, p)?;
    let sign = |r: usize, w: u32| if (0..p).filter(|j| w >> j & 1 == 1 && r >> j & 1 == 0).count() % 2 == 0 { 1i64 } else { -1 };
    let mut rows: Vec<Vec<Expr>> = (0..runs).map(|r| (0..p).map(|j| sign(r, 1 << j)).chain(f.gens.iter().map(|w| sign(r, *w))).map(Expr::from).collect()).collect();
    let names: Vec<String> = (0..k).map(letter).collect();
    if k == p { cx.note("These are all combinations") } else {
        let words = f.gens.iter().enumerate().map(|(j, w)| format!("{} = {}", letter(f.p + j), (0..p).filter(|j| w >> j & 1 == 1).map(letter).collect::<String>())).collect::<Vec<_>>().join(", ");
        cx.note(say!("{runs} runs instead of {all}. The price: {words}, so some effects cannot be told apart. The resolution is {r}", runs, all = 1usize << k, words, r = ROMAN[f.resolution as usize]));
        cx.note(match f.resolution { 3 => "Resolution III: the effect of a factor is mixed up with that of two others together. Good for finding the few factors that matter, if two together do nothing special", 4 => "Resolution IV: the factors are mixed up only with three others together, but pairs of factors with other pairs", _ => "Resolution V or more: neither single factors nor pairs of them are mixed up with each other" });
    }
    order(cx, &mut rows, &a[2], "fractional plan")?;
    table(cx, &names, rows)
}
/// The same by its short name: 2^(5-1) is 5 factors in 16 runs.
pub fn by_name(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(k), Some(n)) = (a[0].at(0), a[0].at(1)) else { return cx.refuse(No::Input, "This takes {5, 16}, the number of factors and of runs") };
    fractional(cx, &[k, n, a[1].clone()])
}
/// Settings for a curved relation: corners with a star (G. Box and K. Wilson), or middles of edges (G. Box and D. Behnken).
pub fn curved(cx: &mut Cx, a: &[Expr]) -> R {
    let behnken = a[1].as_str() == Some("box-behnken");
    let Some(k) = whole(&a[0]).filter(|k| if behnken { (3..=5).contains(k) } else { (2..=6).contains(k) }) else { return cx.refuse(No::Input, if behnken { "This plan of Box and Behnken is for 3 to 5 factors" } else { "This plan is for 2 to 6 factors" }) };
    let sign = |b: bool| real(if b { 1.0 } else { -1.0 });
    let zero = || vec![Expr::from(0); k];
    let mut rows = vec![];
    let centre: usize = if behnken { if k == 5 { 6 } else { 3 } } else { 5 };
    if behnken {
        for i in 0..k { for j in i + 1..k { for c in 0..4 { let mut r = zero(); r[i] = sign(c & 1 == 1); r[j] = sign(c & 2 == 2); rows.push(r) } } }
        cx.note("Two factors at a time go to their ends while the others stay in the middle: three settings each, and never all at their ends together");
    } else {
        // From 5 factors on half of the corners are enough
        let p = if k >= 5 { k - 1 } else { k };
        for c in 0..1usize << p { let mut r: Vec<Expr> = (0..p).map(|j| sign(c >> j & 1 == 1)).collect(); if p < k { r.push(sign((p - c.count_ones() as usize).is_multiple_of(2))) } rows.push(r) }
        let far = 2f64.powf(p as f64 / 4.0);
        for j in 0..k { for x in [-far, far] { let mut r = zero(); r[j] = real((x * 1e9).round() / 1e9); rows.push(r) } }
        cx.note(say!("The corners at -1 and 1, and a star with {far} on every axis, so that the precision depends only on the distance from the middle", far = figure(far)));
    }
    rows.extend((0..centre).map(|_| zero()));
    cx.note(say!("0 is the middle setting of a factor, and it is done {centre} times in all factors, which shows how much the results scatter by themselves", centre));
    cx.rests_on(Basis::Machine);
    order(cx, &mut rows, &a[2], "curved plan")?;
    table(cx, &(0..k).map(letter).collect::<Vec<_>>(), rows)
}

// ---------- treatments ----------
fn treated(cx: &mut Cx, e: &Expr) -> R<Vec<String>> {
    match named(e) { Some(v) => Ok(v), None => cx.refuse(No::Input, "Say the treatments with their names, such as {\"water\", \"sugar water\"}, or how many there are, from 2 to 26") }
}
/// Which of `n` plants gets what.
pub fn assigned(cx: &mut Cx, a: &[Expr]) -> R {
    let t = treated(cx, &a[1])?;
    let Some(n) = whole(&a[0]).filter(|n| (t.len()..=10_000).contains(n)) else { return cx.refuse(No::Input, say!("There are {k} treatments, so it takes {k} to 10,000 things to give them to", k = t.len())) };
    cx.spend(100 * n as u64)?;
    let mut v: Vec<Expr> = (0..n).map(|k| s(&*t[k % t.len()])).collect();
    if n % t.len() != 0 { cx.note("The groups cannot be equally large: some have one more than others") }
    let Some(seed) = a[2].as_i64().and_then(|k| u64::try_from(k).ok()).filter(|k| *k > 0) else { return cx.refuse(No::Input, "The seed is a whole number from 1 on") };
    shuffle(&mut v, &mut Random::new(seed, "treatments"));
    cx.note(say!("Given by chance with the seed {seed}; the same seed gives the same plan again. Number your plants, people or parts first, before you know what each of them gets", seed = seed as i64));
    let (number, gets) = (Expr::ints((1..=n as i64).collect()), Expr::list(v));
    let c = vec![Column::of(cx, "number", &number)?, Column::of(cx, "gets", &gets)?];
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
/// The same, but equal in every few of them: whoever stops in the middle still has equal groups.
pub fn assigned_in_blocks(cx: &mut Cx, a: &[Expr]) -> R {
    let t = treated(cx, &a[1])?;
    let Some(n) = whole(&a[0]).filter(|n| (t.len()..=10_000).contains(n)) else { return cx.refuse(No::Input, say!("There are {k} treatments, so it takes {k} to 10,000 things to give them to", k = t.len())) };
    let Some(size) = whole(&a[2]).filter(|b| *b >= t.len() && b % t.len() == 0 && *b <= n) else { return cx.refuse(No::Input, say!("Every block holds each treatment equally often, so its size is a multiple of {k}, and at most {n}", k = t.len(), n)) };
    let Some(seed) = a[3].as_i64().and_then(|k| u64::try_from(k).ok()).filter(|k| *k > 0) else { return cx.refuse(No::Input, "The seed is a whole number from 1 on") };
    cx.spend(100 * n as u64)?;
    let mut random = Random::new(seed, "blocks of treatments");
    let mut v = vec![];
    while v.len() < n { let mut b: Vec<Expr> = (0..size).map(|k| s(&*t[k % t.len()])).collect(); shuffle(&mut b, &mut random); v.extend(b) }
    v.truncate(n);
    if n % size != 0 { cx.note("The last block is not full, so there the groups can differ") }
    cx.note(say!("Given by chance inside every block of {size}, with the seed {seed}; the same seed gives the same plan again", size, seed = seed as i64));
    cx.note("Whoever knows the size of the blocks can guess the last of each. So keep it from those who take people in, or change the size now and then");
    let (number, block, gets) = (Expr::ints((1..=n as i64).collect()), Expr::ints((0..n as i64).map(|k| k / size as i64 + 1).collect()), Expr::list(v));
    let c = vec![Column::of(cx, "number", &number)?, Column::of(cx, "block", &block)?, Column::of(cx, "gets", &gets)?];
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
pub fn blocks(cx: &mut Cx, a: &[Expr]) -> R {
    let t = treated(cx, &a[0])?;
    let Some(n) = whole(&a[1]).filter(|n| (2..=500).contains(n)) else { return cx.refuse(No::Input, "There are 2 to 500 blocks") };
    let Some(seed) = a[2].as_i64().and_then(|k| u64::try_from(k).ok()).filter(|k| *k > 0) else { return cx.refuse(No::Input, "The seed is a whole number from 1 on") };
    cx.spend((100 * n * t.len()) as u64)?;
    let mut r = Random::new(seed, "blocks");
    let rows: Vec<Vec<Expr>> = (0..n).map(|_| { let mut v: Vec<Expr> = t.iter().map(|x| s(&**x)).collect(); shuffle(&mut v, &mut r); v }).collect();
    cx.note(say!("Each block, a day, a bed or a machine, has every treatment once, in an order made by chance with the seed {seed}. What differs between the blocks can then be taken out", seed = seed as i64));
    let block = Expr::ints((1..=n as i64).collect());
    let mut c = vec![Column::of(cx, "block", &block)?];
    for k in 0..t.len() { let v = Expr::list(rows.iter().map(|r| r[k].clone()).collect()); c.push(Column::of(cx, &format!("place {}", k + 1), &v)?) }
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
pub fn latin(cx: &mut Cx, a: &[Expr]) -> R {
    let mut t = treated(cx, &a[0])?;
    let n = t.len();
    let Some(seed) = a[1].as_i64().and_then(|k| u64::try_from(k).ok()) else { return cx.refuse(No::Input, "The seed is a whole number from 0 on. 0 gives the square before it is mixed") };
    cx.spend((100 * n * n) as u64)?;
    let (mut rows, mut cols): (Vec<usize>, Vec<usize>) = ((0..n).collect(), (0..n).collect());
    if seed > 0 { let mut r = Random::new(seed, "latin square"); shuffle(&mut rows, &mut r); shuffle(&mut cols, &mut r); shuffle(&mut t, &mut r); }
    cx.note("Every treatment is once in each row and once in each column. So two things that disturb can be taken out at once, such as the day (rows) and the time of day (columns)");
    if seed > 0 { cx.note(say!("Rows, columns and treatments were mixed with the seed {seed}. Not every Latin square can come out of this, but each treatment is as likely at each place", seed = seed as i64)) }
    let row = Expr::ints((1..=n as i64).collect());
    let mut c = vec![Column::of(cx, "row", &row)?];
    for j in 0..n { let v = Expr::list(rows.iter().map(|i| s(&*t[(i + cols[j]) % n])).collect()); c.push(Column::of(cx, &format!("column {}", j + 1), &v)?) }
    Ok(Out::Done(Table::new(c).expr(cx)?))
}

// ---------- is it balanced ----------
/// Counts how often every setting and every pair of settings comes, in any table of runs.
pub fn balance(cx: &mut Cx, a: &[Expr]) -> R {
    let t = Table::of(&a[0]);
    let Some(t) = t.filter(|t| t.columns.len() > 1 || t.columns.iter().any(|c| c.name != "run")) else { return cx.refuse(No::Input, "This checks a plan: a table with a column for every factor and a row for every run") };
    let c: Vec<(&str, Vec<Expr>)> = t.columns.iter().filter(|c| !["run", "block", "row", "number"].contains(&&*c.name)).map(|c| (&*c.name, (0..c.values.len()).filter_map(|k| c.values.at(k)).collect())).collect();
    let n = c.first().map_or(0, |c| c.1.len());
    if n < 2 || c.len() > 40 || n > 2000 { return cx.refuse(No::Input, "This checks plans with 2 to 2,000 runs and up to 40 factors") }
    cx.spend((c.len() * c.len() * n * 60) as u64)?;
    let ids: Vec<(Vec<usize>, usize)> = c.iter().map(|(_, v)| { let mut seen: Vec<&Expr> = vec![]; let i = v.iter().map(|x| seen.iter().position(|y| *y == x).unwrap_or_else(|| { seen.push(x); seen.len() - 1 })).collect(); (i, seen.len()) }).collect();
    let even = |c: &[usize]| c.iter().all(|x| *x == c[0]);
    let once = |j: usize| { let mut m = vec![0; ids[j].1]; ids[j].0.iter().for_each(|i| m[*i] += 1); m };
    let odd: Vec<String> = (0..c.len()).filter(|j| !even(&once(*j))).map(|j| c[j].0.to_string()).collect();
    let mut pairs = vec![];
    for i in 0..c.len() { for j in i + 1..c.len() {
        let mut m = vec![0; ids[i].1 * ids[j].1];
        for k in 0..n { m[ids[i].0[k] * ids[j].1 + ids[j].0[k]] += 1 }
        if !even(&m) { pairs.push(format!("{} with {}", c[i].0, c[j].0)) }
    } }
    let few = |v: &[String]| if v.len() > 6 { format!("{} and {} more", v[..6].join(", "), v.len() - 6) } else { v.join(", ") };
    let says = if odd.is_empty() && pairs.is_empty() { "Balanced: every setting comes equally often, and so does every pair of settings of two factors".to_string() } else if odd.is_empty() { format!("Every setting comes equally often, but not every pair of settings: {}", few(&pairs)) } else { format!("Not balanced: the settings of {} do not come equally often", few(&odd)) };
    let mut rows = vec![rule("Says", s(says)), rule("runs", Expr::from(n as i64)), rule("factors", Expr::from(c.len() as i64)), rule("settings equally often", Expr::bool(odd.is_empty())), rule("pairs equally often", Expr::bool(pairs.is_empty()))];
    if !pairs.is_empty() { rows.push(rule("uneven pairs", s(few(&pairs)))) }
    if c.len() == 1 { rows.truncate(4) }
    Ok(Out::Done(findings("PlanBalance", a, rows)))
}

// ---------- effects ----------
/// F. Yates: the difference between the mean at + and the mean at -, for every factor and every group of them.
fn effects(cx: &mut Cx, e: &Expr) -> R<(usize, Vec<f64>)> {
    let y = floats(cx, e)?;
    let n = y.len();
    if !n.is_power_of_two() || !(4..=1024).contains(&n) { return cx.refuse(No::Input, say!("All combinations of two settings are 4, 8, 16, ... results, and there are {n}. Give one result for each, in the order (-,-), (+,-), (-,+), (+,+)", n)) }
    let mut v = y;
    for _ in 0..n.trailing_zeros() { let (a, b): (Vec<f64>, Vec<f64>) = v.chunks(2).map(|c| (c[0] + c[1], c[1] - c[0])).unzip(); v = a.into_iter().chain(b).collect() }
    v.iter_mut().for_each(|x| *x /= n as f64 / 2.0);
    v[0] /= 2.0;
    Ok((n.trailing_zeros() as usize, v))
}
fn effect_name(k: usize) -> String {
    (0..12).filter(|j| k >> j & 1 == 1).map(letter).collect()
}
pub fn effect_table(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, v) = effects(cx, &a[0])?;
    let mut l: Vec<(usize, f64)> = v.iter().copied().enumerate().skip(1).collect();
    l.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()).then(a.0.cmp(&b.0)));
    let all: f64 = l.iter().map(|x| x.1 * x.1).sum();
    cx.note(say!("The mean of all {n} results is {m}. An effect is how much the mean changes from the low to the high setting. AB is how much the effect of A depends on B", n = v.len(), m = figure(v[0])));
    cx.note(say!("The results are taken in the usual order: {k} factors, the first one changes from run to run, the next one after two runs, and so on", k));
    cx.note("Without repeated runs nobody can say which small effects are chance. The large ones that stand apart from the crowd are worth a second look");
    cx.rests_on(Basis::Machine);
    let names = Expr::list(l.iter().map(|x| s(effect_name(x.0))).collect());
    let c = vec![Column::of(cx, "effect of", &names)?, Column::floats("effect", "", l.iter().map(|x| x.1).collect()), Column::floats("share of all differences", "%", l.iter().map(|x| if all > 0.0 { 100.0 * x.1 * x.1 / all } else { 0.0 }).collect())];
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
pub fn effect_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, v) = effects(cx, &a[0])?;
    let mut l: Vec<(usize, f64)> = v.iter().copied().enumerate().skip(1).collect();
    l.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()).then(a.0.cmp(&b.0)));
    l.truncate(15);
    let top = l[0].1.abs().max(1e-300);
    let n = l.len() as f64;
    let mut p = quod_area::draw::Picture::new([-0.2 * top, 1.18 * top], [0.0, n + 0.2]).option("stretch", Expr::bool(true));
    for (k, (e, x)) in l.iter().enumerate() {
        let y = n - k as f64;
        p = p.area([[0.0, y - 0.8], [x.abs(), y - 0.8], [x.abs(), y - 0.1], [0.0, y - 0.1]], if *x >= 0.0 { "series1" } else { "series2" }).text([-0.02 * top, y - 0.55], effect_name(*e), "ink", -1).text([x.abs() + 0.02 * top, y - 0.55], figure(*x), "dim", 1);
    }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(p.say("The effects by size, the largest on top. The second colour is for those that make the result smaller").done()))
}
