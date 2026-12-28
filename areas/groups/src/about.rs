//! What people ask about a group: how large it is, what is in it, whether it is the same as another one.
use crate::chain::Chain;
use crate::draw;
use crate::finite::{self, maps, members, orders, same, size, Finite, Set, Wanted, SUBGROUPS, TABLE};
use crate::kit::*;
use crate::named::{self, build, formula, meaning, said};
use crate::perm::{self, Perm};
use quod_area::tables::{Column, Table};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{prime, Int};

fn size_of(cx: &mut Cx, g: &Expr) -> R<Int> {
    if let Some(n) = formula(g) { return Ok(n) }
    let b = build(cx, g)?;
    Ok(Chain::new(cx, b.places, &[], &b.gens)?.order())
}
pub fn open(cx: &mut Cx, g: &Expr, most: usize) -> R<Finite> {
    if formula(g).is_some_and(|n| n > Int::from(most as i64)) {
        return cx.refuse(No::Unsupported, say!("{g} has {n} elements, and this is done here for up to {most}", g = said(g), n = Expr::int(formula(g).unwrap_or(Int::ONE)), most));
    }
    let b = build(cx, g)?;
    Finite::new(cx, &b, most)
}
fn grown(n: Int) -> Expr {
    Expr::int(n)
}
pub fn column(cx: &mut Cx, name: &str, v: Vec<Expr>) -> R<Column> {
    Column::of(cx, name, &list(v))
}
pub fn grid(cx: &mut Cx, c: Vec<Column>) -> R {
    done(Table::new(c).expr(cx)?)
}

pub fn order(cx: &mut Cx, a: &[Expr]) -> R {
    let g = &a[0];
    let n = size_of(cx, g)?;
    meaning(cx, g);
    let name = said(g);
    match g.head_name() {
        Some("SymmetricGroup") => cx.note(say!("{name}: all orders of {k} things, so {k}! elements", name, k = g.args()[0].clone())),
        Some("AlternatingGroup") => cx.note(say!("{name}: the half of all orders of {k} things that is made of an even number of swaps", name, k = g.args()[0].clone())),
        Some("UnitGroup") => cx.note(say!("{name}: the numbers below {k} that share no factor with it, with multiplication", name, k = g.args()[0].clone())),
        Some("AbelianGroup" | "DirectProductGroup") => cx.note("The sizes of the factors are multiplied"),
        Some("LinearGroup") => cx.note(match g.args()[0].as_str() { Some("GL") => "All matrices with an inverse: the rows are chosen one after the other, none a combination of those before", Some("SL") => "The matrices with determinant 1", _ => "The matrices with determinant 1, where those that differ by a factor count as one" }),
        Some("SporadicGroup") => {
            let k = named::SPORADIC.iter().filter(|s| s.2.len() > n.to_string().len() || s.2.len() == n.to_string().len() && s.2 > n.to_string().as_str()).count();
            cx.note(say!("One of the 26 sporadic simple groups, {rank}", rank = match k { 0 => "the largest of them".to_string(), 25 => "the smallest of them".to_string(), 1 => "only one of them is larger".to_string(), k => format!("{k} of them are larger") }));
        }
        Some("PermutationGroup") => {
            let b = build(cx, g)?;
            let s: Vec<String> = Chain::new(cx, b.places, &[], &b.gens)?.sizes().iter().map(|(_, n)| n.to_string()).filter(|n| n != "1").collect();
            if s.len() > 1 && s.len() < 30 { cx.note(say!("Counted by a chain of stabilisers: {s}, the places to which one number after the other can go while those before it stay", s = s.join(" · "))) }
        }
        Some("RubikGroup") => cx.note("Counted by a chain of stabilisers from the six turns of the faces. Pictures on the middle pieces are not looked at"),
        _ => {}
    }
    if n > Int::from(1000) {
        cx.spend(200_000)?;
        let (f, whole) = prime::factor(&n);
        if whole && f.len() > 1 { cx.note(say!("In primes: {f}", f = f.iter().map(|(p, e)| if *e == 1 { p.to_string() } else { format!("{p}^{e}") }).collect::<Vec<_>>().join(" · "))) }
    }
    done(grown(n))
}
pub fn elements(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let b = build(cx, &a[0])?;
    if formula(&a[0]).is_some_and(|n| n > Int::from(5040)) { return cx.refuse(No::Unsupported, say!("{g} has {n} elements. A list is made for up to 5040", g = said(&a[0]), n = grown(formula(&a[0]).unwrap_or(Int::ONE)))) }
    let all = finite::elements(cx, &b, 5040)?;
    let v = all.iter().map(|p| match b.label { named::Label::Cycles => perm::expr(p), _ => { let t = b.label.write(p); t.parse::<i64>().map_or_else(|_| text(t), int) } }).collect();
    done(list(v))
}
pub fn makers(cx: &mut Cx, a: &[Expr]) -> R {
    let b = build(cx, &a[0])?;
    done(list(b.gens.iter().map(perm::expr).collect()))
}
/// Elements that alone make the whole, as 1, 5, 7 and 11 do in Z12.
pub fn generators(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], TABLE)?;
    let v: Vec<Expr> = (0..g.n).filter(|x| g.order[*x] == g.n).map(|x| label(&g, x)).collect();
    if v.is_empty() {
        let m: Vec<String> = g.makers(&(0..g.n).collect::<Vec<_>>()).iter().map(|x| g.names[*x].clone()).collect();
        return cx.refuse(No::Undefined, say!("No single element makes all of {g}: it is not cyclic. Together {m} do", g = said(&a[0]), m = joined(&m)));
    }
    cx.note(say!("Each of these alone makes all {n} elements", n = g.n));
    if a[0].head_name() == Some("CyclicGroup") { cx.note(say!("With addition modulo {n}. With multiplication they are called primitive roots", n = g.n)) }
    done(list(v))
}
fn label(g: &Finite, x: usize) -> Expr {
    g.names[x].parse::<i64>().map_or_else(|_| match perm::read(&g.names[x]) { Some(e) if g.names[x].starts_with('(') && !g.names[x].contains(',') => e, _ => text(g.names[x].clone()) }, int)
}
pub fn belongs(cx: &mut Cx, a: &[Expr]) -> R {
    let (b, p) = (build(cx, &a[0])?, perm::of(cx, &a[1])?);
    if !matches!(b.label, named::Label::Cycles) { return cx.refuse(No::Input, say!("The elements of {g} are not written as permutations here", g = said(&a[0]))) }
    let c = Chain::new(cx, b.places, &[], &b.gens)?;
    truth(c.has(&p))
}
/// The places that can be reached from each other.
pub fn orbits(cx: &mut Cx, a: &[Expr]) -> R {
    let b = build(cx, &a[0])?;
    cx.spend((b.places * b.gens.len()) as u64 * 4)?;
    let mut seen = vec![false; b.places];
    let mut out = vec![];
    for s in 0..b.places {
        if seen[s] { continue }
        let (mut o, mut k) = (vec![s], 0);
        seen[s] = true;
        while k < o.len() {
            for g in &b.gens { let y = g[o[k]] as usize; if !seen[y] { seen[y] = true; o.push(y) } }
            k += 1;
        }
        o.sort_unstable();
        out.push(ints(&o.iter().map(|x| *x as i64 + 1).collect::<Vec<_>>()));
    }
    done(list(out))
}
pub fn stabiliser(cx: &mut Cx, a: &[Expr]) -> R {
    let b = build(cx, &a[0])?;
    let points = if a[1].is_list() { (0..a[1].len()).filter_map(|k| a[1].at(k)).collect() } else { vec![a[1].clone()] };
    let Some(v) = points.iter().map(|p| p.as_i64().filter(|p| (1..=b.places as i64).contains(p)).map(|p| p as usize - 1)).collect::<Option<Vec<_>>>() else {
        return cx.refuse(No::Input, say!("Name one or more of the places 1 to {n}", n = b.places));
    };
    let c = Chain::new(cx, b.places, &v, &b.gens)?;
    let mut gens: Vec<Perm> = c.below(v.len());
    gens.sort();
    done(call("PermutationGroup", vec![list(gens.iter().map(perm::expr).collect())]))
}
pub fn abelian(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let b = build(cx, &a[0])?;
    cx.spend((b.gens.len() * b.gens.len() * b.places) as u64 * 4)?;
    for x in &b.gens { for y in &b.gens {
        if perm::then(x, y) != perm::then(y, x) {
            let w = |p: &Perm| b.label.write(p);
            cx.note(say!("{x} and {y} give {p} in this order and {q} in the other", x = w(x), y = w(y), p = w(&perm::then(x, y)), q = w(&perm::then(y, x))));
            return truth(false);
        }
    } }
    cx.note("What makes the group can be exchanged in every product, and so can everything made of it");
    truth(true)
}
pub fn cyclic(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], TABLE)?;
    match (0..g.n).find(|x| g.order[*x] == g.n) {
        Some(x) => cx.note(say!("{x} alone makes all {n} elements", x = g.names[x].clone(), n = g.n)),
        None => cx.note(say!("No element has order {n}; the largest order is {m}", n = g.n, m = g.order.iter().max().copied().unwrap_or(1))),
    }
    truth(g.cyclic())
}
pub fn simple(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    match (a[0].head_name(), a[0].args().first().and_then(Expr::as_i64)) {
        (Some("SporadicGroup"), _) => { cx.note("The sporadic groups are simple groups that belong to no family"); return truth(true) }
        (Some("AlternatingGroup"), Some(n)) if n > 6 => { cx.note("From 5 things on every alternating group is simple"); return truth(true) }
        (Some("SymmetricGroup"), Some(n)) if n > 6 => { cx.note(say!("The even permutations A{n} are a normal subgroup", n)); return truth(false) }
        _ => {}
    }
    let g = open(cx, &a[0], TABLE)?;
    cx.spend((g.n * g.n * 20) as u64)?;
    if g.n == 1 { cx.note("A group with one element is not called simple"); return truth(false) }
    let h = g.simple();
    match &h { None => cx.note("Every normal subgroup is the whole group or one element alone"), Some(h) => cx.note(say!("It has a normal subgroup with {n} elements", n = h.len())) }
    truth(h.is_none())
}
pub fn solvable(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    if let (Some("AlternatingGroup" | "SymmetricGroup"), Some(5..)) = (a[0].head_name(), a[0].args().first().and_then(Expr::as_i64)) {
        cx.note("The commutators of A5 make A5 again, and it is a part of this group. This is why there is no formula with roots for all equations of degree 5");
        return truth(false);
    }
    let g = open(cx, &a[0], 400)?;
    cx.spend((g.n * g.n * 60) as u64)?;
    let v = g.derived();
    cx.note(say!("The commutator subgroups, one of the other, have {v} elements", v = joined(&v.iter().map(|n| n.to_string()).collect::<Vec<_>>())));
    truth(v.last() == Some(&1))
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let n = size_of(cx, &a[0])?;
    meaning(cx, &a[0]);
    let e = said(&a[0]);
    if n > Int::from(TABLE as i64) {
        if a[0].head_name() == Some("SporadicGroup") { return findings("GroupFacts", a, format!("{e} has {n} elements. It is simple and not commutative"), vec![("Elements", grown(n)), ("Simple", Expr::bool(true)), ("Commutative", Expr::bool(false))]) }
        let b = build(cx, &a[0])?;
        let commutes = b.gens.iter().all(|x| b.gens.iter().all(|y| perm::then(x, y) == perm::then(y, x)));
        return findings("GroupFacts", a, format!("{e} has {n} elements and is {}commutative", if commutes { "" } else { "not " }), vec![("Elements", grown(n)), ("Commutative", Expr::bool(commutes))]);
    }
    let g = open(cx, &a[0], TABLE)?;
    cx.spend((g.n * g.n * 30) as u64)?;
    let (classes, centre) = (g.classes().len(), g.centre());
    let kind = if g.cyclic() { "cyclic" } else if g.abelian() { "commutative, but not cyclic" } else { "not commutative" };
    let mut rest = vec![("Elements", int(g.n as i64)), ("Commutative", Expr::bool(g.abelian())), ("Cyclic", Expr::bool(g.cyclic()))];
    if g.n <= SUBGROUPS {
        if let Some(name) = finite::name(cx, &g)?.filter(|n| *n != e) { rest.push(("The same as", text(name))) }
        if g.n <= 100 { let s = g.subgroups(cx)?; rest.push(("Subgroups", int(s.len() as i64))) }
    }
    rest.extend([("Conjugacy classes", int(classes as i64)), ("Commute with all", text(short_list(&g, &centre))), ("Orders of the elements", text(orders(&g).iter().map(|(o, n)| format!("{n} of order {o}")).collect::<Vec<_>>().join(", ")))]);
    findings("GroupFacts", a, format!("{} has {} and is {kind}", capital(&e), many(g.n as i64, "element")), rest)
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
fn short_list(g: &Finite, v: &[usize]) -> String {
    let t: Vec<String> = v.iter().take(12).map(|x| g.names[*x].clone()).collect();
    if v.len() == g.n { "all elements".into() } else if v.len() > 12 { format!("{} and {} more", t.join(", "), v.len() - 12) } else { t.join(", ") }
}
pub fn centre(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], TABLE)?;
    cx.spend((g.n * g.n * 2) as u64)?;
    let c = g.centre();
    if c.len() == g.n { cx.note("Every element commutes with every other") } else if c.len() == 1 { cx.note("Only the element that changes nothing commutes with all others") }
    done(list(c.iter().map(|x| label(&g, *x)).collect()))
}
pub fn classes(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], TABLE)?;
    cx.spend((g.n * g.n * 6) as u64)?;
    let mut c = g.classes();
    c.sort_by_key(|c| (g.order[c[0]], c.len(), c[0]));
    let sizes = if c.len() <= 20 { c.iter().map(|c| c.len().to_string()).collect::<Vec<_>>().join(" + ") + " = " } else { String::new() };
    cx.note(say!("{n}; their sizes add up to {sizes}{all}, which is called the class equation", n = many(c.len() as i64, "class"), sizes = sizes, all = g.n));
    let t = vec![
        column(cx, "one of them", c.iter().map(|c| text(g.names[c[0]].clone())).collect())?,
        column(cx, "how many", c.iter().map(|c| int(c.len() as i64)).collect())?,
        column(cx, "order", c.iter().map(|c| int(g.order[c[0]] as i64)).collect())?,
        column(cx, "all", c.iter().map(|c| text(short_list(&g, c))).collect())?,
    ];
    grid(cx, t)
}
/// Partitions of n: the classes of all permutations of n things.
pub fn class_count(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    if let (Some("SymmetricGroup"), Some(n @ 1..=400)) = (a[0].head_name(), a[0].args().first().and_then(Expr::as_i64)) {
        cx.spend((n * n * 4) as u64)?;
        let mut p = vec![Int::ZERO; n as usize + 1];
        p[0] = Int::ONE;
        for k in 1..=n as usize { for i in k..=n as usize { p[i] = &p[i] + &p[i - k] } }
        cx.note(say!("As many as there are ways to write {n} as a sum without looking at the order: the lengths of the cycles", n));
        return done(grown(p[n as usize].clone()));
    }
    let g = open(cx, &a[0], TABLE)?;
    cx.spend((g.n * g.n * 6) as u64)?;
    done(int(g.classes().len() as i64))
}
pub fn element_orders(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], TABLE)?;
    let o = orders(&g);
    let show = |k: usize| short_list(&g, &(0..g.n).filter(|x| g.order[*x] == k).collect::<Vec<_>>());
    let t = vec![column(cx, "order", o.iter().map(|o| int(o.0 as i64)).collect())?, column(cx, "how many", o.iter().map(|o| int(o.1 as i64)).collect())?, column(cx, "elements", o.iter().map(|o| text(show(o.0))).collect())?];
    grid(cx, t)
}
/// An element as people name it in this group: a number in Z12, (1 2) in S4, r in D4.
fn element(cx: &mut Cx, g: &Finite, group: &Expr, e: &Expr) -> R<usize> {
    let t = match e.as_i64() {
        // -1 in Z12, 27 in Z12
        Some(k) if group.head_name() == Some("CyclicGroup") => k.rem_euclid(g.n as i64).to_string(),
        Some(k) => k.to_string(),
        None => e.as_str().map_or_else(|| perm::plain(e).map_or_else(|| e.to_string(), |p| perm::shown(&p)), String::from),
    };
    let flat = |t: &str| t.replace([' ', '^'], "").replace('²', "2").replace('³', "3");
    // The one that changes nothing is number 0 and may be called e everywhere
    match g.names.iter().position(|n| *n == t).or_else(|| g.names.iter().position(|n| flat(n) == flat(&t))).or((t == "e").then_some(0)) {
        Some(k) => Ok(k),
        None => {
            let all = format!("{}{}", g.names.iter().take(12).cloned().collect::<Vec<_>>().join(", "), if g.n > 12 { format!(" and {} more", g.n - 12) } else { String::new() });
            cx.refuse(No::Input, say!("{t} is no element of {g}. Its elements are {all}", t, g = said(group), all))
        }
    }
}
/// 3, (1 2 3), r^2, sr, i, -j, a^2x
pub fn is_name(e: &Expr) -> bool {
    e.as_i64().is_some() || perm::is_cycles(e) || e.as_str().is_some_and(|t| (1..=60).contains(&t.chars().count()))
}
pub fn read_name(t: &str) -> Option<Expr> {
    let t = t.trim();
    if let Ok(n) = t.parse::<i64>() { return Some(int(n)) }
    if t.starts_with('(') && !t.contains(',') { return perm::read(t).filter(perm::is_cycles) }
    (t.len() < 8 && t.chars().all(|c| "ersaxijk0123456789^-²³".contains(c)) && t.contains(|c: char| c.is_alphabetic())).then(|| text(t))
}
/// {e, (1 2)}, {0, 4, 8}
pub fn read_names(t: &str) -> Option<Expr> {
    let (mut v, mut depth) = (vec![String::new()], 0);
    for c in t.trim().strip_prefix('{')?.strip_suffix('}')?.chars() {
        match c { '(' => depth += 1, ')' => depth -= 1, _ => {} }
        if c == ',' && depth == 0 { v.push(String::new()) } else if let Some(l) = v.last_mut() { l.push(c) }
    }
    Some(list(v.iter().map(|p| read_name(p)).collect::<Option<_>>()?)).filter(are_names)
}
pub fn are_names(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && (0..e.len()).all(|k| e.at(k).is_some_and(|x| is_name(&x)))
}
/// "in Z7" can also mean the numbers modulo 7 with multiplication
fn by_product(g: &Finite, x: usize) -> Option<(usize, usize)> {
    let n = g.n;
    let mut y = x;
    (1..n).find_map(|k| if y == 1 { Some((k, 0)) } else { y = y * x % n; None }).map(|k| (k.0, (1..n).find(|y| x * y % n == 1).unwrap_or(1)))
}
pub fn element_order(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[1]);
    let g = open(cx, &a[1], TABLE)?;
    let x = element(cx, &g, &a[1], &a[0])?;
    match a[1].head_name() {
        Some("CyclicGroup") => { cx.note(say!("The elements of {g} are the numbers 0 to {m} with addition: so many times {x} is 0 modulo {n}", g = said(&a[1]), m = g.n - 1, x = g.names[x].clone(), n = g.n));
            if let Some((k, _)) = by_product(&g, x).filter(|_| x > 1) { cx.note(say!("With multiplication the order would be {k}: {x}^{k} is 1 modulo {n}", k, x = g.names[x].clone(), n = g.n)) }
        }
        Some("UnitGroup") => cx.note(say!("With multiplication: the first power of {x} that is 1", x = g.names[x].clone())),
        _ => {}
    }
    done(int(g.order[x] as i64))
}
pub fn element_inverse(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[1]);
    let g = open(cx, &a[1], TABLE)?;
    let x = element(cx, &g, &a[1], &a[0])?;
    if a[1].head_name() == Some("CyclicGroup") {
        cx.note("With addition: the two add up to 0");
        if let Some((_, y)) = by_product(&g, x) { cx.note(say!("With multiplication it would be {y}, because {x} · {y} is 1 modulo {n}", y, x = g.names[x].clone(), n = g.n)) } else if x > 0 { cx.note(say!("With multiplication {x} has none, because it shares a divisor with {n}", x = g.names[x].clone(), n = g.n)) }
    }
    done(label(&g, g.inv[x]))
}

// ----- subgroups -----

/// What the elements of a subgroup make it from.
fn made_by(g: &Finite, s: &Set) -> String {
    let m = g.makers(&members(s));
    if m.is_empty() { g.names[0].clone() } else { m.iter().map(|x| g.names[*x].clone()).collect::<Vec<_>>().join(", ") }
}
fn named_as(cx: &mut Cx, g: &Finite, s: &Set) -> R<String> {
    let h = g.part(&members(s));
    Ok(if h.n == 1 { "one element".into() } else { finite::name(cx, &h)?.unwrap_or_else(|| format!("{} elements", h.n)) })
}
pub fn subgroups(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], SUBGROUPS)?;
    let all = g.subgroups(cx)?;
    let c = g.subgroup_classes(cx, &all)?;
    let normal = c.iter().filter(|c| c.len() == 1).count();
    if c.len() == all.len() { cx.note(say!("{n}, all of them normal", n = many(all.len() as i64, "subgroup"))) } else { cx.note(say!("{n} in {c} rows; those of one row differ only by a renaming from inside the group. {m} are normal, those that stand alone in their row", n = many(all.len() as i64, "subgroup"), c = c.len(), m = normal)) }
    if c.len() > 300 { return cx.refuse(No::Unsupported, say!("It has {n} subgroups in {c} rows, too many for a table", n = all.len(), c = c.len())) }
    let mut names = vec![];
    for c in &c { names.push(text(named_as(cx, &g, &c[0])?)) }
    let t = vec![
        column(cx, "elements", c.iter().map(|c| int(size(&c[0]) as i64)).collect())?,
        column(cx, "subgroup", names)?,
        column(cx, "how many", c.iter().map(|c| int(c.len() as i64)).collect())?,
        column(cx, "normal", c.iter().map(|c| text(if c.len() == 1 { "yes" } else { "no" })).collect())?,
        column(cx, "made by", c.iter().map(|c| text(made_by(&g, &c[0]))).collect())?,
        column(cx, "elements of the first", c.iter().map(|c| text(short_list(&g, &members(&c[0])))).collect())?,
    ];
    grid(cx, t)
}
pub fn subgroup_count(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    if let (Some("CyclicGroup"), Some(n)) = (a[0].head_name(), a[0].args()[0].as_i64()) {
        let d: Vec<String> = (1..=n).filter(|d| n % d == 0).map(|d| d.to_string()).collect();
        cx.note(say!("One for each divisor of {n}: {d}", n, d = joined(&d)));
        return done(int(d.len() as i64));
    }
    let g = open(cx, &a[0], SUBGROUPS)?;
    let all = g.subgroups(cx)?;
    let c = g.subgroup_classes(cx, &all)?;
    cx.note(say!("With the group itself and the one of one element; {m} of them are normal", m = c.iter().filter(|c| c.len() == 1).count()));
    done(int(all.len() as i64))
}
pub fn normal_count(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], SUBGROUPS)?;
    let all = g.subgroups(cx)?;
    let c = g.subgroup_classes(cx, &all)?;
    cx.note(say!("With the group itself and the one of one element; there are {n} subgroups in all", n = all.len()));
    done(int(c.iter().filter(|c| c.len() == 1).count() as i64))
}
pub fn normal(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], SUBGROUPS)?;
    let all = g.subgroups(cx)?;
    let c: Vec<Set> = g.subgroup_classes(cx, &all)?.into_iter().filter(|c| c.len() == 1).map(|c| c[0]).collect();
    cx.note(say!("{n}, with the whole group and the one of one element", n = many(c.len() as i64, "normal subgroup")));
    let (mut names, mut rest) = (vec![], vec![]);
    for s in &c {
        names.push(text(named_as(cx, &g, s)?));
        let q = g.over(&members(s));
        rest.push(text(if q.n == 1 { "one element".into() } else { finite::name(cx, &q)?.unwrap_or_else(|| format!("{} elements", q.n)) }));
    }
    let t = vec![column(cx, "elements", c.iter().map(|s| int(size(s) as i64)).collect())?, column(cx, "subgroup", names)?, column(cx, "group modulo it", rest)?, column(cx, "made by", c.iter().map(|s| text(made_by(&g, s))).collect())?];
    grid(cx, t)
}
/// Subgroups with p^k elements, the highest power of p that divides the order.
pub fn sylow(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], SUBGROUPS)?;
    let Some(p) = a[1].as_i64().filter(|p| (2..=240).contains(p) && (2..*p).all(|q| p % q != 0)) else { return cx.refuse(No::Input, "Name a prime, such as 2 or 3") };
    let (mut k, p) = (1, p as usize);
    while g.n % (k * p) == 0 { k *= p }
    if k == 1 { return cx.refuse(No::Undefined, say!("{p} does not divide the {n} elements of {g}", p, n = g.n, g = said(&a[0]))) }
    let all: Vec<Set> = g.subgroups(cx)?.into_iter().filter(|s| size(s) == k).collect();
    let name = named_as(cx, &g, &all[0])?;
    let fits: Vec<String> = (1..=g.n / k).filter(|d| (g.n / k) % d == 0 && d % p == 1).map(|d| d.to_string()).collect();
    let rest = vec![("How many", int(all.len() as i64)), ("Elements of each", int(k as i64)), ("Each the same as", text(name.clone())), ("One of them", text(short_list(&g, &members(&all[0])))), ("Possible numbers", text(format!("{}, because they divide {} and leave 1 when divided by {p}", joined(&fits), g.n / k)))];
    findings("SylowSubgroups", a, if all.len() == 1 { format!("There is one Sylow {p}-subgroup, with {k} elements, so it is normal") } else { format!("There are {} Sylow {p}-subgroups with {k} elements each", all.len()) }, rest)
}
pub fn lattice(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], SUBGROUPS)?;
    let all = g.subgroups(cx)?;
    let mut rows = g.subgroup_classes(cx, &all)?;
    // Each alone as long as they fit on the picture, else one mark for those that differ by a renaming
    let alone = all.len() <= 16;
    if alone { rows = all.iter().map(|s| vec![*s]).collect() }
    if rows.len() > 60 { return cx.refuse(No::Unsupported, say!("It has {n} subgroups, too many for a picture", n = all.len())) }
    cx.spend((rows.len() * all.len() * 20) as u64)?;
    let below = |x: &Set, y: &Set| x != y && x.iter().zip(y).all(|(a, b)| a & !b == 0);
    let reach: Vec<Vec<bool>> = rows.iter().map(|x| rows.iter().map(|y| y.iter().any(|y| below(&x[0], y))).collect()).collect();
    let n = rows.len();
    let edges: Vec<(usize, usize)> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).filter(|(i, j)| reach[*i][*j] && !(0..n).any(|k| reach[*i][k] && reach[k][*j])).collect();
    let mut marks = vec![];
    for r in &rows {
        let name = named_as(cx, &g, &r[0])?;
        marks.push((size(&r[0]), if size(&r[0]) == 1 { "1".into() } else if size(&r[0]) == g.n && !name.contains("elements") { said(&a[0]).chars().take(14).collect() } else if r.len() > 1 { format!("{name} ({})", r.len()) } else { name.replace(" elements", "") }, format!("{name}: {}", short_list(&g, &members(&r[0])))));
    }
    if !alone { cx.note("A number in brackets says how many subgroups differ only by a renaming from inside the group; they share one mark") }
    done(draw::lattice(&marks, &edges, &format!("The subgroups of {}, {} in all", said(&a[0]), all.len())))
}
/// The subgroup made by the elements that are named.
fn under(cx: &mut Cx, g: &Finite, group: &Expr, h: &Expr) -> R<Vec<usize>> {
    let mut v = vec![];
    for k in 0..h.len() { let Some(e) = h.at(k) else { continue }; v.push(element(cx, g, group, &e)?) }
    let mut m = g.made(&v);
    m.sort_unstable();
    if v.len() > 1 { let mut w = v.clone(); w.sort_unstable(); w.dedup(); if w != m && w.contains(&0) { cx.note(say!("{v} is no subgroup by itself; the subgroup that it makes is taken: {m}", v = short_list(g, &w), m = short_list(g, &m))) } }
    Ok(m)
}
pub fn cosets(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], TABLE)?;
    let h = under(cx, &g, &a[0], &a[1])?;
    cx.spend((g.n * h.len()) as u64 * 4)?;
    let sides = |right: bool| { let mut seen = vec![false; g.n]; let mut out: Vec<Vec<usize>> = vec![]; for x in 0..g.n { if seen[x] { continue } let mut c: Vec<usize> = h.iter().map(|y| if right { g.times(*y, x) } else { g.times(x, *y) }).collect(); c.sort_unstable(); c.iter().for_each(|x| seen[*x] = true); out.push(c) } out };
    let (left, right) = (sides(false), sides(true));
    let show = |v: &[Vec<usize>]| v.iter().map(|c| format!("{{{}}}", c.iter().map(|x| g.names[*x].clone()).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("  ");
    if g.n > 120 { return cx.refuse(No::Unsupported, say!("There are {n} cosets with {m} elements each; they are listed for groups with up to 120 elements", n = left.len(), m = h.len())) }
    let normal = left == right;
    let mut rest = vec![("How many", int(left.len() as i64)), (if normal { "Cosets" } else { "Left cosets x H" }, text(show(&left)))];
    if !normal { rest.push(("Right cosets H x", text(show(&right)))) }
    rest.push(("Normal", Expr::bool(normal)));
    if !normal { cx.note("A product is read from the left: x y does x first") }
    findings("GroupCosets", a, format!("There are {} cosets with {} each; left and right ones are {}", left.len(), many(h.len() as i64, "element"), if normal { "the same, so the subgroup is normal" } else { "different, so the subgroup is not normal" }), rest)
}
pub fn quotient(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], TABLE)?;
    let h = under(cx, &g, &a[0], &a[1])?;
    cx.spend((g.n * g.n * 4) as u64)?;
    if (0..g.n).any(|x| h.iter().any(|y| h.binary_search(&g.moved(*y, x)).is_err())) { return cx.refuse(No::Undefined, "This subgroup is not normal, so its cosets cannot be multiplied") }
    let q = g.over(&h);
    match finite::name(cx, &q)? {
        Some(n) => { cx.note(say!("{n} elements, one for each coset of the {m} elements", n = q.n, m = h.len())); done(text(n)) }
        None => cx.refuse(No::Unsupported, say!("The quotient has {n} elements, and there is no short name for it here", n = q.n)),
    }
}

// ----- the same? -----

/// Which property differs, or a map that turns one into the other.
fn compare(cx: &mut Cx, a: &Expr, b: &Expr) -> R<(bool, String, Option<(Finite, Finite, Vec<usize>)>)> {
    let (x, y) = (said(a), said(b));
    if a == b { return Ok((true, "It is the same group".into(), None)) }
    let (n, m) = (size_of(cx, a)?, size_of(cx, b)?);
    if n != m { return Ok((false, format!("{x} has {n} elements and {y} has {m}"), None)) }
    let (g, h) = (open(cx, a, 720)?, open(cx, b, 720)?);
    let word = |g: &Finite| if g.abelian() { "is commutative" } else { "is not commutative" };
    if g.abelian() != h.abelian() { return Ok((false, format!("{x} {} and {y} {}", word(&g), word(&h)), None)) }
    let (o, p) = (orders(&g), orders(&h));
    if o != p {
        let count = |v: &[(usize, usize)], k: usize| v.iter().find(|x| x.0 == k).map_or(0, |x| x.1);
        let k = o.iter().chain(&p).map(|x| x.0).filter(|k| count(&o, *k) != count(&p, *k)).max().unwrap_or(1);
        let tell = |n: usize| match n { 0 => "no element".to_string(), n => many(n as i64, "element") };
        let bare = |n: usize| if n == 0 { "none".to_string() } else { n.to_string() };
        return Ok((false, format!("{x} has {} of order {k} and {y} has {}", tell(count(&o, k)), bare(count(&p, k))), None));
    }
    cx.spend((g.n * g.n * 20) as u64)?;
    let (c, d) = (g.centre().len(), h.centre().len());
    if c != d { return Ok((false, format!("in {x} {c} elements commute with all others, in {y} {d}"), None)) }
    let (c, d) = (g.classes().len(), h.classes().len());
    if c != d { return Ok((false, format!("{x} has {c} conjugacy classes and {y} has {d}"), None)) }
    Ok(match same(cx, &g, &h)? {
        Some(m) => (true, String::new(), Some((g, h, m))),
        None => (false, "orders of the elements, centre and number of classes agree, but every map of what makes the one was tried and none keeps all products".to_string(), None),
    })
}
pub fn isomorphic(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &call("DirectProductGroup", vec![list(vec![a[0].clone(), a[1].clone()])]));
    let (yes, why, map) = compare(cx, &a[0], &a[1])?;
    let mut rest = vec![("Isomorphic", Expr::bool(yes))];
    let (x, y) = (said(&a[0]), said(&a[1]));
    let says = if let Some((g, h, m)) = &map {
        let gens = g.makers(&(0..g.n).collect::<Vec<_>>());
        let way = joined(&gens.iter().map(|k| format!("{} → {}", g.names[*k], h.names[m[*k]])).collect::<Vec<_>>());
        if g.n <= 24 { rest.push(("Map", text((0..g.n).map(|k| format!("{} → {}", g.names[k], h.names[m[k]])).collect::<Vec<_>>().join(", ")))) }
        format!("Yes: {way} takes {x} to {y} and keeps every product")
    } else if yes { "Yes: it is the same group".into() } else { format!("No: {why}") };
    findings("GroupIsomorphism", a, says, rest)
}
pub fn isomorphic_q(cx: &mut Cx, a: &[Expr]) -> R {
    let (yes, _, _) = compare(cx, &a[0], &a[1])?;
    truth(yes)
}
pub fn automorphisms(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], SUBGROUPS)?;
    let (mut n, most) = (0i64, 200_000);
    maps(cx, &g, &g, Wanted::OneToOne, &mut |_| { n += 1; n <= most })?;
    if n > most { return cx.refuse(No::Unsupported, "It has more than 200000 automorphisms, and they are counted one by one here") }
    cx.note(say!("Maps of {g} to itself that keep all products and lose nothing; each was built and tried", g = said(&a[0])));
    done(int(n))
}
pub fn homomorphisms(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &call("DirectProductGroup", vec![list(vec![a[0].clone(), a[1].clone()])]));
    let (g, h) = (open(cx, &a[0], SUBGROUPS)?, open(cx, &a[1], SUBGROUPS)?);
    let (mut n, most) = (0i64, 200_000);
    maps(cx, &g, &h, Wanted::All, &mut |_| { n += 1; n <= most })?;
    if n > most { return cx.refuse(No::Unsupported, "There are more than 200000 homomorphisms, and they are counted one by one here") }
    cx.note(say!("Maps from {g} to {h} that keep all products, with the one that takes everything to the same place; each was built and tried", g = said(&a[0]), h = said(&a[1])));
    done(int(n))
}
pub fn describe(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], SUBGROUPS)?;
    match finite::name(cx, &g)? {
        Some(n) => { cx.note("Compared element by element with the groups that have this name"); done(text(n)) }
        None => cx.refuse(No::Unsupported, say!("It has {n} elements, and no short name for it was found here", n = g.n)),
    }
}

// ----- all groups of an order -----

pub fn of_order(cx: &mut Cx, a: &[Expr]) -> R {
    let n = match a[0].as_i64() { Some(n @ 1..=47) if n != 32 => n as usize, Some(n) if n > 0 => return cx.refuse(No::Unsupported, say!("They are built one by one here up to 47 elements, without 32, of which there are too many ways. The abelian ones of order {n} can be asked for", n)), _ => return cx.refuse(No::Input, "A number of elements is a whole number from 1 on") };
    let all = finite::all_of(cx, n)?;
    let mut rows = vec![];
    for g in &all { rows.push((!g.abelian(), finite::name(cx, g)?, g.classes().len(), g.centre().len(), orders(g))) }
    rows.sort_by_key(|r| (r.0, r.1.as_ref().is_none(), std::cmp::Reverse(r.4.last().map(|o| o.0))));
    cx.note(say!("{n} of order {k}: every one was built from the smaller ones and compared with the others", n = many(all.len() as i64, "group"), k = n));
    let t = vec![
        column(cx, "group", rows.iter().map(|r| text(r.1.clone().unwrap_or_else(|| "without a short name here".into()))).collect())?,
        column(cx, "commutative", rows.iter().map(|r| text(if r.0 { "no" } else { "yes" })).collect())?,
        column(cx, "classes", rows.iter().map(|r| int(r.2 as i64)).collect())?,
        column(cx, "centre", rows.iter().map(|r| int(r.3 as i64)).collect())?,
        column(cx, "orders of the elements", rows.iter().map(|r| text(r.4.iter().map(|(o, n)| format!("{n} of order {o}")).collect::<Vec<_>>().join(", "))).collect())?,
    ];
    grid(cx, t)
}
/// Without two equal primes Hölder's formula counts them; p^2 has 2 and p^3 has 5; the small ones are built.
pub fn count_of(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| *n > 0) else { return cx.refuse(No::Input, "A number of elements is a whole number from 1 on") };
    cx.spend(20_000)?;
    let (f, whole) = prime::factor(&Int::from(n));
    let f: Vec<(i64, u32)> = f.iter().filter_map(|(p, e)| Some((p.to_i64()?, *e))).collect();
    if whole && f.iter().all(|p| p.1 == 1) && f.len() < 16 {
        let mut sum = Int::ZERO;
        for m in 0..1u32 << f.len() {
            let (inside, rest): (Vec<_>, Vec<_>) = (0..f.len()).partition(|k| m >> k & 1 == 1);
            sum = &sum + &rest.iter().fold(Int::ONE, |s, q| {
                let c = inside.iter().filter(|p| f[**p].0 % f[*q].0 == 1).count() as u64;
                // (q^c - 1)/(q - 1)
                let q = Int::from(f[*q].0);
                &s * &(&(&q.pow(c) - &Int::ONE) / &(&q - &Int::ONE))
            });
        }
        cx.note("By Hölder's formula for orders in which no prime stands twice");
        return done(Expr::int(sum));
    }
    if let [(p, e @ (2 | 3))] = f[..] {
        cx.note(say!("For a prime p there are always 2 groups of order p^2 and 5 of order p^3, here p = {p}", p));
        return done(int(if e == 2 { 2 } else { 5 }));
    }
    if n > 47 || n == 32 { return cx.refuse(No::Unsupported, say!("This number is not worked out here. The groups are built one by one up to order 47, without 32, and counted by a formula if no prime stands twice in the order; {n} is neither. The abelian ones can be asked for", n)) }
    cx.note("Every one was built from the smaller ones and compared with the others");
    let k = finite::all_of(cx, n as usize)?.len();
    done(int(k as i64))
}
fn partitions(n: u32, most: u32) -> Vec<Vec<u32>> {
    if n == 0 { return vec![vec![]] }
    (1..=n.min(most)).rev().flat_map(|k| partitions(n - k, k).into_iter().map(move |mut p| { p.insert(0, k); p })).collect()
}
pub fn abelian_of(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_int().filter(|n| **n > Int::ZERO).cloned() else { return cx.refuse(No::Input, "A number of elements is a whole number from 1 on") };
    cx.spend(200_000)?;
    let (f, whole) = prime::factor(&n);
    if !whole { return cx.refuse(No::Unsupported, "This number is too large to be taken apart") }
    let ways: Vec<Vec<Vec<u32>>> = f.iter().map(|(_, e)| if *e > 40 { vec![] } else { partitions(*e, *e) }).collect();
    if ways.iter().any(Vec::is_empty) || ways.iter().map(Vec::len).product::<usize>() > 400 { return cx.refuse(No::Unsupported, "There are more than 400 of them, too many for a list") }
    let mut all = vec![vec![]];
    for ((p, _), w) in f.iter().zip(&ways) { all = all.iter().flat_map(|g: &Vec<Vec<Int>>| w.iter().map(|w| { let mut g = g.clone(); g.push(w.iter().map(|e| p.pow(*e as u64)).collect()); g })).collect() }
    let show = |v: &[Int]| if v.is_empty() { "Z1".into() } else { v.iter().map(|n| format!("Z{n}")).collect::<Vec<_>>().join(" × ") };
    // The k-th largest power of every prime together: each factor divides the one before it
    let divisors = |g: &[Vec<Int>]| -> Vec<Int> { let mut v: Vec<Int> = (0..g.iter().map(Vec::len).max().unwrap_or(0)).map(|k| g.iter().fold(Int::ONE, |s, p| p.get(k).map_or(s.clone(), |x| &s * x))).collect(); v.reverse(); v };
    cx.note(say!("{n}: every abelian group with finitely many elements is a product of cyclic ones whose orders are powers of primes, in one way only", n = many(all.len() as i64, "abelian group")));
    let t = vec![column(cx, "by powers of primes", all.iter().map(|g| text(show(&g.concat()))).collect())?, column(cx, "each order divides the next", all.iter().map(|g| text(show(&divisors(g)))).collect())?];
    grid(cx, t)
}
/// Are all groups with n elements commutative? They are where no cube divides n and no prime of n divides p^k - 1 for p^k in n.
pub fn all_abelian(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_int().filter(|n| **n > Int::ZERO).cloned() else { return cx.refuse(No::Input, "A number of elements is a whole number from 1 on") };
    cx.spend(200_000)?;
    let (f, whole) = prime::factor(&n);
    if !whole { return cx.refuse(No::Unsupported, "This number is too large to be taken apart") }
    let why = f.iter().find(|p| p.1 > 2).map(|(p, _)| { let c = p.pow(3); format!("{c} divides {n}, and there are groups with {c} elements that are not commutative") }).or_else(|| f.iter().find_map(|(p, e)| (1..=*e).find_map(|k| {
        let m = p.pow(k.into());
        let q = f.iter().find(|q| (&m - &Int::ONE).divrem(&q.0).1.is_zero())?;
        Some(format!("{} divides {m} - 1, so that a group with {} elements can move the elements of one with {m}", q.0, q.0))
    })));
    findings("EveryGroupAbelianQ", a, match &why { None => format!("Yes, every group with {n} element{} is commutative", if n.is_one() { "" } else { "s" }), Some(w) => format!("No: {w}") }, vec![("All commutative", Expr::bool(why.is_none()))])
}
pub fn abelian_count(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_int().filter(|n| **n > Int::ZERO).cloned() else { return cx.refuse(No::Input, "A number of elements is a whole number from 1 on") };
    cx.spend(200_000)?;
    let (f, whole) = prime::factor(&n);
    if !whole || f.iter().any(|p| p.1 > 60) { return cx.refuse(No::Unsupported, "This number is too large to be taken apart") }
    let mut k = Int::ONE;
    for (_, e) in &f {
        let mut p = vec![0i64; *e as usize + 1];
        p[0] = 1;
        for i in 1..=*e as usize { for j in i..=*e as usize { p[j] += p[j - i] } }
        k = &k * &Int::from(p[*e as usize]);
    }
    cx.note("For each prime as many as there are ways to write its exponent as a sum");
    done(Expr::int(k))
}

// ----- tables -----

pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], 24)?;
    // Cycles do not fit into the cells of a large table: letters, and a list of them below
    let long = g.names.iter().map(|n| n.chars().count()).max().unwrap_or(0) > if g.n > 12 { 3 } else { 9 };
    let names: Vec<String> = if long { (0..g.n).map(|k| if k == 0 { "e".into() } else { ((b'a' + (k - 1 + (k > 4) as usize) as u8) as char).to_string() }).collect() } else { g.names.clone() };
    if long { cx.note(say!("{t}", t = names.iter().zip(&g.names).map(|(a, b)| format!("{a} = {b}")).collect::<Vec<_>>().join(", "))) }
    if !g.abelian() { cx.note("In row a and column b stands a b: a is done first, then b") }
    let t: Vec<Vec<usize>> = (0..g.n).map(|a| (0..g.n).map(|b| g.times(a, b)).collect()).collect();
    done(draw::table(&names, &t))
}
pub fn products(cx: &mut Cx, a: &[Expr]) -> R {
    let g = open(cx, &a[0], 200)?;
    done(list((0..g.n).map(|x| ints(&(0..g.n).map(|y| g.times(x, y) as i64 + 1).collect::<Vec<_>>())).collect()))
}
pub fn cayley_graph(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let b = build(cx, &a[0])?;
    let g = open(cx, &a[0], 60)?;
    let all = finite::elements(cx, &b, 60)?;
    let mut gens: Vec<usize> = b.gens.iter().filter_map(|p| all.iter().position(|q| q == p)).filter(|k| *k > 0).collect();
    if gens.len() > 3 { gens = g.makers(&(0..g.n).collect::<Vec<_>>()) }
    let mut edges = vec![];
    for x in 0..g.n { for s in &gens { edges.push(call("Rule", vec![label_text(&g, x), label_text(&g, g.times(x, *s))])) } }
    cx.note(say!("An arrow goes from each element to its product with {s}", s = joined(&gens.iter().map(|s| g.names[*s].clone()).collect::<Vec<_>>())));
    if edges.is_empty() { return cx.refuse(No::Input, "A group with one element has no arrows") }
    Ok(Out::Eval(call("Graph", vec![list(edges)])))
}
fn label_text(g: &Finite, x: usize) -> Expr {
    g.names[x].parse::<i64>().map_or_else(|_| text(g.names[x].clone()), int)
}
/// The average over the group of the product of a_l for each cycle of length l.
pub fn cycle_index(cx: &mut Cx, a: &[Expr]) -> R {
    let b = build(cx, &a[0])?;
    let all = finite::elements(cx, &b, 50_000)?;
    let x = a[1].as_sym().map(|s| s.name().to_string());
    let Some(x) = x else { return cx.refuse(No::Input, "Name a letter for the cycles, such as a: a2 then stands for a cycle of 2") };
    let mut kinds: Vec<(Vec<usize>, i64)> = vec![];
    for p in &all { let t = kind_of(p); match kinds.iter_mut().find(|k| k.0 == t) { Some(k) => k.1 += 1, None => kinds.push((t, 1)) } }
    let n = all.len() as i64;
    let term = |(t, m): &(Vec<usize>, i64)| call("Times", [Expr::frac(*m, n)].into_iter().chain(t.iter().enumerate().filter(|(_, c)| **c > 0).map(|(l, c)| call("Power", vec![Expr::sym(&format!("{x}{}", l + 1)), int(*c as i64)]))).collect());
    Ok(Out::Eval(call("Plus", kinds.iter().map(term).collect())))
}
/// How many cycles of length 1, 2, ... a permutation has.
pub fn kind_of(p: &Perm) -> Vec<usize> {
    let c = perm::cycles(p);
    let mut t = vec![0; p.len()];
    c.iter().for_each(|c| t[c.len() - 1] += 1);
    if let Some(f) = t.first_mut() { *f = p.len() - c.iter().map(Vec::len).sum::<usize>() }
    t
}
/// Is a square of symbols the table of a group? The first rule that fails is shown.
pub fn check_table(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].len();
    let rows: Vec<Vec<Expr>> = (0..n).filter_map(|k| a[0].at(k)).map(|r| (0..r.len()).filter_map(|k| r.at(k)).collect()).collect();
    if n == 0 || n > 60 || rows.iter().any(|r| r.len() != n) { return cx.refuse(No::Input, "A table of products is a square of up to 60 rows, such as {{1, 2}, {2, 1}}: in row a and column b stands the number of a b") }
    cx.spend((n * n * n * 2) as u64)?;
    let Some(t) = rows.iter().map(|r| r.iter().map(|x| x.as_i64().filter(|x| (1..=n as i64).contains(x)).map(|x| x as usize - 1)).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>() else { return cx.refuse(No::Input, say!("The elements are the numbers 1 to {n}, so that row 2 and column 3 stand for the elements 2 and 3", n)) };
    let no = |says: String, rule: &str| findings("GroupTableCheck", a, says, vec![("Group", Expr::bool(false)), ("Fails", text(rule))]);
    let Some(e) = (0..n).find(|e| (0..n).all(|x| t[*e][x] == x && t[x][*e] == x)) else { return no("No: no element leaves all others as they are".into(), "neutral element") };
    if let Some(x) = (0..n).find(|x| !(0..n).any(|y| t[*x][y] == e && t[y][*x] == e)) { return no(format!("No: {} has no inverse", x + 1), "inverse") }
    for x in 0..n { for y in 0..n { for z in 0..n {
        let (l, r) = (t[t[x][y]][z], t[x][t[y][z]]);
        if l != r { return no(format!("No: brackets matter. ({0} {1}) {2} is {3}, and {0} ({1} {2}) is {4}", x + 1, y + 1, z + 1, l + 1, r + 1), "associative law") }
    } } }
    // Element e first
    let at = |x: usize| if x == e { 0 } else if x < e { x + 1 } else { x };
    let mut mul = vec![0u16; n * n];
    for x in 0..n { for y in 0..n { mul[at(x) * n + at(y)] = at(t[x][y]) as u16 } }
    let g = Finite::of(n, mul, vec![String::new(); n]);
    let name = finite::name(cx, &g)?;
    let mut rest = vec![("Group", Expr::bool(true)), ("Neutral element", int(e as i64 + 1)), ("Commutative", Expr::bool(g.abelian()))];
    if let Some(n) = &name { rest.push(("The same as", text(n.clone()))) }
    findings("GroupTableCheck", a, format!("Yes, it is a group{}", name.map_or(String::new(), |n| format!(", the same as {n}"))), rest)
}
