//! Permutations: how people write them, products, orders, and the least number of swaps.
use crate::kit::*;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Int;

/// Where each place goes; places are counted from 0 here and from 1 everywhere people see them. Of two different lengths the
/// shorter one leaves the other places alone.
pub type Perm = Vec<u32>;
/// Places above this are refused: a permutation is kept as a list of all of them.
pub const PLACES: i64 = 5000;

pub fn one(n: usize) -> Perm {
    (0..n as u32).collect()
}
fn at(p: &Perm, k: u32) -> u32 {
    p.get(k as usize).copied().unwrap_or(k)
}
/// First `a`, then `b`.
pub fn then(a: &Perm, b: &Perm) -> Perm {
    (0..a.len().max(b.len()) as u32).map(|k| at(b, at(a, k))).collect()
}
pub fn inverse(a: &Perm) -> Perm {
    let mut r = one(a.len());
    a.iter().enumerate().for_each(|(k, x)| r[*x as usize] = k as u32);
    r
}
/// Cycles of two and more, each from its smallest place on, in the order of these.
pub fn cycles(p: &Perm) -> Vec<Vec<u32>> {
    let (mut seen, mut all) = (vec![false; p.len()], vec![]);
    for k in 0..p.len() {
        let (mut c, mut x) = (vec![], k);
        while !seen[x] {
            seen[x] = true;
            c.push(x as u32);
            x = p[x] as usize;
        }
        if c.len() > 1 { all.push(c) }
    }
    all
}
pub fn power(p: &Perm, n: i64) -> Perm {
    let mut r = one(p.len());
    for c in cycles(p) {
        let l = c.len() as i64;
        for (k, x) in c.iter().enumerate() { r[*x as usize] = c[(k as i64 + n.rem_euclid(l)).rem_euclid(l) as usize] }
    }
    r
}
pub fn order(p: &Perm) -> Int {
    cycles(p).iter().fold(Int::ONE, |n, c| n.lcm(&Int::from(c.len() as i64)))
}
/// Can it be made of an even number of swaps?
pub fn even(p: &Perm) -> bool {
    cycles(p).iter().map(|c| c.len() - 1).sum::<usize>() % 2 == 0
}
pub fn shown(p: &Perm) -> String {
    text_of(&cycles(p))
}
fn text_of(c: &[Vec<u32>]) -> String {
    if c.is_empty() { return "()".into() }
    c.iter().map(|c| format!("({})", c.iter().map(|x| (x + 1).to_string()).collect::<Vec<_>>().join(" "))).collect()
}
pub fn expr(p: &Perm) -> Expr {
    cycle_call("Cycles", &cycles(p))
}
fn cycle_call(h: &str, c: &[Vec<u32>]) -> Expr {
    call(h, vec![list(c.iter().map(|c| ints(&c.iter().map(|x| *x as i64 + 1).collect::<Vec<_>>())).collect())])
}

// ----- reading -----

/// The numbers of the lists in `Cycles[{{1, 2}, {3, 4}}]`, from 0 on; nothing if a number stands twice in one cycle.
fn lists(e: &Expr) -> Option<Vec<Vec<u32>>> {
    let l = e.args().first().filter(|l| e.args().len() == 1 && l.is_list())?;
    (0..l.len()).map(|k| {
        let c = l.at(k).filter(Expr::is_list)?;
        let v = (0..c.len()).map(|k| c.at(k)?.as_i64().filter(|x| (1..=PLACES).contains(x)).map(|x| x as u32 - 1)).collect::<Option<Vec<u32>>>()?;
        distinct(&v).then_some(v)
    }).collect()
}
fn distinct(v: &[u32]) -> bool {
    let mut w = v.to_vec();
    w.sort_unstable();
    w.windows(2).all(|p| p[0] != p[1])
}
fn of_cycle(c: &[u32]) -> Perm {
    let mut p = one(c.iter().max().map_or(0, |m| *m as usize + 1));
    for (k, x) in c.iter().enumerate() { p[*x as usize] = c[(k + 1) % c.len()] }
    p
}
fn product(c: &[Vec<u32>]) -> Perm {
    c.iter().fold(vec![], |p, c| then(&p, &of_cycle(c)))
}
fn apart(c: &[Vec<u32>]) -> bool {
    distinct(&c.concat())
}
/// `Cycles[...]` whose cycles share no number, as it is kept.
pub fn is_cycles(e: &Expr) -> bool {
    e.head_name() == Some("Cycles") && lists(e).is_some_and(|c| apart(&c) && *e == expr(&product(&c)))
}
pub fn is_product(e: &Expr) -> bool {
    e.head_name() == Some("CycleProduct") && lists(e).is_some_and(|c| c.len() > 1)
}
/// The images of 1, 2, ..., n in a row.
fn row(e: &Expr) -> Option<Perm> {
    if !e.is_list() || e.is_empty() || e.len() as i64 > PLACES { return None }
    let v = (0..e.len()).map(|k| e.at(k)?.as_i64().filter(|x| (1..=e.len() as i64).contains(x)).map(|x| x as u32 - 1)).collect::<Option<Vec<u32>>>()?;
    distinct(&v).then_some(v)
}
pub fn is(e: &Expr) -> bool {
    is_cycles(e) || is_product(e) || row(e).is_some()
}
/// As a permutation, for a value of the kind `Permutation`.
pub fn plain(e: &Expr) -> Option<Perm> {
    if e.is_list() { row(e) } else { is(e).then(|| lists(e)).flatten().map(|c| product(&c)) }
}
/// The same, with a sentence where it matters from which side a product is read.
pub fn of(cx: &mut Cx, e: &Expr) -> R<Perm> {
    cx.spend(e.len() as u64 * 4 + 200)?;
    let Some(p) = plain(e) else { return cx.refuse(No::Input, "This is no permutation: write (1 3 2)(4 5), or the numbers 1 to n in their new order") };
    if is_product(e) {
        let mut c = lists(e).unwrap_or_default();
        let whole = text_of(&c);
        c.reverse();
        let back = product(&c);
        if then(&p, &inverse(&back)) == one(p.len()) {
            cx.note(say!("It does not matter here from which side {whole} is read", whole));
        } else {
            cx.note(say!("{whole} is read from the left: {first} acts first. Read from the right, as many textbooks do, it is {back}", whole, first = text_of(&c[c.len() - 1..]), back = shown(&back)));
        }
    }
    Ok(p)
}
pub fn said(e: &Expr) -> String {
    if e.is_list() { return e.to_string().trim_matches(['{', '}']).replace(", ", " ") }
    lists(e).map_or_else(|| e.to_string(), |c| text_of(&c))
}
/// (1 3 2)(4 5), (1,3,2)(4,5), (132)(45), 3 1 2, [3, 1, 2], "identity"
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t.starts_with('(') {
        let c = cycles_of(t)?;
        return Some(if apart(&c) { expr(&product(&c)) } else { cycle_call("CycleProduct", &c) });
    }
    if matches!(t, "identity" | "the identity") { return Some(expr(&vec![])) }
    // 1 2; 3 4 has rows: a matrix, and no new order of four numbers
    if t.contains(';') { return None }
    let bare = t.strip_prefix(['[', '{']).and_then(|t| t.strip_suffix([']', '}'])).unwrap_or(t);
    let e = ints(&bare.split([',', ' ']).filter(|w| !w.is_empty()).map(|w| w.parse().ok()).collect::<Option<Vec<i64>>>()?);
    (e.len() > 1 && row(&e).is_some()).then_some(e)
}
fn cycles_of(t: &str) -> Option<Vec<Vec<u32>>> {
    let t = t.replace(")*(", ")(").replace(") * (", ")(").replace(")∘(", ")(").replace(") ∘ (", ")(");
    if t != "()" && !t.contains(|c: char| c.is_ascii_digit()) { return None }
    let mut all = vec![];
    for part in t.split_inclusive(')') {
        if part.trim().is_empty() { continue }
        let inside = part.trim().strip_prefix('(')?.strip_suffix(')')?;
        let words: Vec<&str> = inside.split([',', ' ']).filter(|w| !w.is_empty()).collect();
        // (132) has no comma: a number alone in its brackets moves nothing, so its digits are meant
        let v: Vec<i64> = match words[..] {
            [w] if w.len() > 1 => w.chars().map(|c| c.to_digit(10).map(i64::from)).collect::<Option<_>>()?,
            _ => words.iter().map(|w| w.parse().ok()).collect::<Option<_>>()?,
        };
        if v.iter().any(|x| !(1..=PLACES).contains(x)) { return None }
        let c: Vec<u32> = v.iter().map(|x| *x as u32 - 1).collect();
        if !distinct(&c) { return None }
        all.push(c);
    }
    (!all.is_empty()).then_some(all)
}

// ----- what is asked -----

/// `Cycles[...]` as it is typed, in the one form in which it is kept.
pub fn normal(cx: &mut Cx, a: &[Expr]) -> R {
    let e = call("Cycles", a.to_vec());
    let Some(c) = lists(&e) else { return cx.refuse(No::Input, "Cycles are lists of whole numbers from 1 on, each number once: Cycles[{{1, 3, 2}, {4, 5}}]") };
    if !apart(&c) { return cx.refuse(No::Input, "Two of these cycles share a number. As a product it is PermutationProduct[Cycles[{{1, 2}}], Cycles[{{2, 3}}]]") }
    cx.spend(1000)?;
    Ok(Out::Done(expr(&product(&c))))
}
pub fn one_after_the_other(cx: &mut Cx, a: &[Expr]) -> R {
    to_cycles(cx, &[call("CycleProduct", a.to_vec())])
}
pub fn to_cycles(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    if cycles(&p).is_empty() { cx.note("Nothing is moved: it is the identity, written ()") }
    Ok(Out::Done(expr(&p)))
}
pub fn to_row(cx: &mut Cx, a: &[Expr]) -> R {
    let mut p = of(cx, &a[0])?;
    if let Some(n) = a[1].as_i64() {
        if n < p.len() as i64 || n > PLACES { return cx.refuse(No::Input, say!("The row has at least {n} places, because the largest number is moved", n = p.len())) }
        while (p.len() as i64) < n { p.push(p.len() as u32) }
    }
    Ok(Out::Done(ints(&p.iter().map(|x| *x as i64 + 1).collect::<Vec<_>>())))
}
pub fn invert(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    Ok(Out::Done(like(&a[0], &inverse(&p))))
}
/// In the form in which it was given.
fn like(e: &Expr, p: &Perm) -> Expr {
    if e.is_list() { ints(&p.iter().map(|x| *x as i64 + 1).collect::<Vec<_>>()) } else { expr(p) }
}
pub fn raise(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    let Some(n) = a[1].as_int().map(|n| n.div_floor(&order(&p)).1).and_then(|n| n.to_i64()) else { return cx.refuse(No::Input, "The power is a whole number") };
    Ok(Out::Done(like(&a[0], &power(&p, n))))
}
pub fn multiply(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (of(cx, &a[0])?, of(cx, &a[1])?);
    let (r, s) = (then(&p, &q), then(&q, &p));
    if r == s { cx.note("The order of the two does not matter here") } else { cx.note(say!("{a} acts first, then {b}. The other way round, as many textbooks read a product, it is {s}", a = shown(&p), b = shown(&q), s = shown(&s))) }
    Ok(Out::Done(expr(&r)))
}
pub fn period(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    let n: Vec<String> = cycles(&p).iter().map(|c| c.len().to_string()).collect();
    match n.len() { 0 => cx.note("It moves nothing"), 1 => cx.note(say!("It is one cycle of {n}: so often it has to be done until all is back", n = n[0].clone())), _ => cx.note(say!("Its cycles have {n} places, and all are back together after the least common multiple", n = joined(&n))) }
    Ok(Out::Done(Expr::int(order(&p))))
}
pub fn parity(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    let n: usize = cycles(&p).iter().map(|c| c.len() - 1).sum();
    cx.note(say!("It is made of {n}, one less for each cycle than it has places, and every other way to make it has as many swaps up to an even number", n = many(n as i64, "swap")));
    Ok(Out::Done(Expr::str(if even(&p) { "even" } else { "odd" })))
}
pub fn sign(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    cx.note(if even(&p) { "It is even: an even number of swaps makes it" } else { "It is odd: an odd number of swaps makes it" });
    Ok(Out::Done(int(if even(&p) { 1 } else { -1 })))
}
/// The items of a list after the permutation: what stood in place k stands in place p(k).
pub fn permute(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[1])?;
    let l: Vec<Expr> = (0..a[0].len()).filter_map(|k| a[0].at(k)).collect();
    if p.len() > l.len() && cycles(&p).iter().flatten().any(|x| *x as usize >= l.len()) { return cx.refuse(No::Input, say!("The permutation moves place {n}, and the list has {m}", n = p.len(), m = many(l.len() as i64, "item"))) }
    let mut r = l.clone();
    for (k, x) in l.into_iter().enumerate() { r[at(&p, k as u32) as usize] = x }
    cx.note("What stood in place 1 stands afterwards in the place where 1 goes");
    Ok(Out::Done(list(r)))
}

// ----- sorting by swaps -----

/// 3 1 2, C A B, DCBA: things in a row, each once
pub fn items(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches(['{', '[']).trim_end_matches(['}', ']']);
    let mut v: Vec<&str> = t.split([',', ' ']).filter(|w| !w.is_empty()).collect();
    let letters: Vec<String>;
    if let [w] = v[..] {
        if !(2..=26).contains(&w.chars().count()) || !w.chars().all(char::is_uppercase) && !w.chars().all(|c| c.is_ascii_digit()) { return None }
        letters = w.chars().map(String::from).collect();
        v = letters.iter().map(String::as_str).collect();
    }
    let e = list(if v.iter().all(|w| w.parse::<i64>().is_ok()) { v.iter().map(|w| int(w.parse().unwrap_or(0))).collect() } else {
        if !v.iter().all(|w| w.chars().count() == 1 && w.chars().all(char::is_alphabetic)) { return None }
        v.iter().map(|w| Expr::str(*w)).collect()
    });
    is_items(&e).then_some(e)
}
pub fn is_items(e: &Expr) -> bool {
    let v = things(e);
    e.is_list() && v.len() > 1 && v.len() <= PLACES as usize && (v.iter().all(|x| x.as_rat().is_some()) || v.iter().all(|x| x.as_str().is_some()))
}
fn things(e: &Expr) -> Vec<Expr> {
    (0..e.len()).filter_map(|k| e.at(k)).collect()
}
pub fn said_items(e: &Expr) -> String {
    things(e).iter().map(|x| x.as_str().map_or_else(|| x.to_string(), String::from)).collect::<Vec<_>>().join(" ")
}
/// Where each item goes to stand in the order of the second row, or in rising order.
fn sorting(cx: &mut Cx, from: &Expr, to: &Expr) -> R<(Vec<Expr>, Perm)> {
    let (v, order) = (things(from), things(to));
    cx.spend((v.len() * v.len()) as u64 / 4 + 200)?;
    let mut place: Vec<usize> = (0..v.len()).collect();
    if to.is_list() {
        if order.len() != v.len() || !v.iter().all(|x| order.contains(x)) { return cx.refuse(No::Input, "Both rows need the same things") }
        place.sort_by_key(|k| order.iter().position(|x| *x == v[*k]));
    } else {
        place.sort_by(|a, b| match (v[*a].as_rat(), v[*b].as_rat()) { (Some(x), Some(y)) => x.cmp(&y), _ => v[*a].as_str().cmp(&v[*b].as_str()) });
    }
    if place.windows(2).any(|w| v[w[0]] == v[w[1]]) { return cx.refuse(No::Unsupported, "Two things in the row are the same. Then it is not clear which of them goes where, and the least number of swaps is a hard question; give each its own name") }
    // place[k] is where the item stands that belongs to place k
    let p = inverse(&place.iter().map(|x| *x as u32).collect());
    Ok((v, p))
}
/// Any two things may change places: one swap less than there are places in each cycle.
pub fn swaps(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut v, mut p) = sorting(cx, &a[0], &a[1])?;
    let c = cycles(&p);
    let n: usize = c.iter().map(|c| c.len() - 1).sum();
    if v.len() <= 12 && n > 0 {
        let show = |v: &[Expr]| said_items(&list(v.to_vec()));
        let mut way = vec![show(&v)];
        for k in 0..v.len() {
            while p[k] as usize != k {
                let to = p[k] as usize;
                v.swap(k, to);
                p.swap(k, to);
                way.push(show(&v));
            }
        }
        cx.note(say!("One way: {way}", way = way.join(" → ")));
    }
    cx.note(say!("Any two may change places. The row falls into {c}, and each needs one swap less than it has places", c = many(c.len() as i64, "cycle")));
    Ok(Out::Done(int(n as i64)))
}
/// Only neighbours change places: the pairs that stand the wrong way round.
pub fn neighbours(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, p) = sorting(cx, &a[0], &a[1])?;
    cx.spend((p.len() * p.len()) as u64)?;
    let n: usize = (0..p.len()).map(|i| (0..i).filter(|j| p[*j] > p[i]).count()).sum();
    cx.note("Only neighbours change places, as in bubble sort: each swap puts one pair right, so it is the number of pairs in the wrong order");
    Ok(Out::Done(int(n as i64)))
}
/// The picture of a permutation: from each number an arrow to where it goes, one ring for each cycle.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    let c: Vec<Vec<u32>> = cycles(&p);
    if c.is_empty() { return cx.refuse(No::Input, "This permutation moves nothing, so there is nothing to draw") }
    if c.iter().map(Vec::len).sum::<usize>() > 60 { return cx.refuse(No::Unsupported, "The picture is made for up to 60 numbers that move") }
    Ok(Out::Done(crate::draw::rings(&c.iter().map(|c| c.iter().map(|x| (x + 1).to_string()).collect()).collect::<Vec<_>>(), &shown(&p))))
}
