//! The 230 space groups, each made from its generators in the notation of S. R. Hall (1981).
use crate::kit::*;
use crate::point::{self, V};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

const TABLE: &str = include_str!("groups.txt");
/// x goes to r x + t / 12.
pub type Move = ([[i64; 3]; 3], [i64; 3]);
const ONE: [[i64; 3]; 3] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
pub struct Row {
    pub number: usize,
    pub name: &'static str,
    schoen: &'static str,
    pub hall: &'static str,
    others: &'static str,
}
pub fn rows() -> impl Iterator<Item = Row> {
    TABLE.lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
        let f: Vec<&'static str> = l.split('\t').collect();
        let [n, name, schoen, hall, others] = f[..] else { return None };
        Some(Row { number: n.parse().ok()?, name, schoen, hall, others })
    })
}

// ---------- generators ----------
type R3 = [[i64; 3]; 3];
pub fn times(a: &R3, b: &R3) -> R3 {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}
pub fn apply(a: &R3, v: &[i64; 3]) -> [i64; 3] {
    [0, 1, 2].map(|i| (0..3).map(|k| a[i][k] * v[k]).sum())
}
/// A turn about z that is moved to the axis x or y by a change of the letters.
fn about(n: usize, axis: char, last: char) -> Option<R3> {
    let z: R3 = match n { 1 => ONE, 2 => [[-1, 0, 0], [0, -1, 0], [0, 0, 1]], 3 => [[0, -1, 0], [1, -1, 0], [0, 0, 1]], 4 => [[0, -1, 0], [1, 0, 0], [0, 0, 1]], 6 => [[1, -1, 0], [1, 0, 0], [0, 0, 1]], _ => return None };
    let (z, axis) = match axis {
        '\'' => ([[0, -1, 0], [-1, 0, 0], [0, 0, -1]], last),
        '"' | '=' => ([[0, 1, 0], [1, 0, 0], [0, 0, -1]], last),
        '*' => return Some([[0, 0, 1], [1, 0, 0], [0, 1, 0]]),
        a => (z, a),
    };
    // x y z becomes y z x, and once more for y
    let next = |m: R3| [0, 1, 2].map(|i| [0, 1, 2].map(|j| m[(i + 2) % 3][(j + 2) % 3]));
    Some(match axis { 'x' => next(z), 'y' => next(next(z)), _ => z })
}
/// The shifts of the lattice and the generators of a Hall symbol.
pub fn hall(s: &str) -> Option<(Vec<[i64; 3]>, Vec<Move>)> {
    let (s, origin) = match s.split_once('(') { Some((a, b)) => { let v: Vec<i64> = b.trim_end_matches(')').split_whitespace().map(|x| x.parse().ok()).collect::<Option<_>>()?; (a.trim(), [*v.first()?, *v.get(1)?, *v.get(2)?]) } None => (s, [0; 3]) };
    let mut w = s.split_whitespace();
    let l = w.next()?;
    let mut gens: Vec<Move> = vec![];
    if l.starts_with('-') { gens.push((ONE.map(|r| r.map(|x| -x)), [0; 3])) }
    let lattice = match l.trim_start_matches('-') { "P" => vec![], "A" => vec![[0, 6, 6]], "B" => vec![[6, 0, 6]], "C" => vec![[6, 6, 0]], "I" => vec![[6, 6, 6]], "R" => vec![[8, 4, 4], [4, 8, 8]], "F" => vec![[0, 6, 6], [6, 0, 6], [6, 6, 0]], _ => return None };
    let (mut last_n, mut last_axis) = (0, 'z');
    for (k, t) in w.enumerate() {
        let mut c = t.chars().peekable();
        let minus = c.next_if_eq(&'-').is_some();
        let n = c.next()?.to_digit(10)? as usize;
        let given = c.next_if(|c| "xyz'\"=*".contains(*c));
        let axis = given.unwrap_or(match (k, n) { (0, _) => 'z', (1, 2) if last_n == 2 || last_n == 4 => 'x', (1, 2) => '\'', (_, 3) => '*', _ => 'z' });
        let m = about(n, axis, last_axis)?;
        let mut v = [0; 3];
        for x in c {
            let d: [i64; 3] = match x { 'a' => [6, 0, 0], 'b' => [0, 6, 0], 'c' => [0, 0, 6], 'n' => [6, 6, 6], 'u' => [3, 0, 0], 'v' => [0, 3, 0], 'w' => [0, 0, 3], 'd' => [3, 3, 3], x => { let s = x.to_digit(10)? as i64 * 12 / n as i64; match axis { 'x' => [s, 0, 0], 'y' => [0, s, 0], _ => [0, 0, s] } } };
            v = [0, 1, 2].map(|i| v[i] + d[i]);
        }
        gens.push((if minus { m.map(|r| r.map(|x| -x)) } else { m }, v));
        last_n = n;
        if "xyz".contains(axis) { last_axis = axis }
    }
    // Seen from another origin
    let moved = gens.into_iter().map(|(m, t)| { let o = apply(&m, &origin); (m, [0, 1, 2].map(|i| (t[i] + origin[i] - o[i]).rem_euclid(12))) }).collect();
    Some((lattice, moved))
}
/// All operations up to whole shifts of the cell, those of the lattice included.
pub fn moves(s: &str) -> Option<Vec<Move>> {
    let (lattice, mut gens) = hall(s)?;
    gens.extend(lattice.into_iter().map(|t| (ONE, t)));
    let mut all: Vec<Move> = vec![(ONE, [0; 3])];
    let mut k = 0;
    while k < all.len() && all.len() <= 200 {
        for g in &gens {
            let t = apply(&all[k].0, &g.1);
            let x = (times(&all[k].0, &g.0), [0, 1, 2].map(|i| (t[i] + all[k].1[i]).rem_euclid(12)));
            if !all.contains(&x) { all.push(x) }
        }
        k += 1;
    }
    Some(all)
}
pub fn system(n: usize) -> &'static str {
    match n { 0..=2 => "triclinic", 3..=15 => "monoclinic", 16..=74 => "orthorhombic", 75..=142 => "tetragonal", 143..=167 => "trigonal", 168..=194 => "hexagonal", _ => "cubic" }
}
pub fn of_system(s: &str) -> usize {
    rows().filter(|r| system(r.number) == s).count()
}
/// Schoenflies' sign of the group that is left when the shifts are taken away, worked out from the operations.
fn point_group(number: usize, all: &[Move]) -> String {
    let h = 0.75f64.sqrt();
    let cell: [V; 3] = if (143..=194).contains(&number) { [[1.0, -0.5, 0.0], [0.0, h, 0.0], [0.0, 0.0, 1.0]] } else { point::ONE };
    let back: [V; 3] = if (143..=194).contains(&number) { [[1.0, 0.5 / h, 0.0], [0.0, 1.0 / h, 0.0], [0.0, 0.0, 1.0]] } else { point::ONE };
    let mut g: Vec<point::M> = vec![];
    let mut seen: Vec<R3> = vec![];
    for m in all { if !seen.contains(&m.0) { seen.push(m.0); g.push(point::mul(&point::mul(&cell, &m.0.map(|r| r.map(|x| x as f64))), &back)) } }
    point::name(&g)
}

// ---------- names ----------
fn bare(t: &str) -> String {
    t.chars().filter(|c| !matches!(c, ' ' | '_' | '{' | '}')).map(|c| match c { '₁' => '1', '₂' => '2', '₃' => '3', '₄' => '4', '₅' => '5', '−' | '–' => '-', c => c }).collect()
}
/// 225, Fm-3m, Fm3m, P2_1/c
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '.']);
    let low = t.to_lowercase();
    let w = ["the space group ", "space group number ", "space group no. ", "space group no ", "space group ", "spacegroup "].iter().find(|w| low.starts_with(**w)).map_or(0, |w| w.len());
    let t = t[w..].strip_suffix(" space group").unwrap_or(&t[w..]);
    if w > 0 { if let Some(n) = t.trim().parse::<i64>().ok().filter(|n| (1..=230).contains(n)) { return Some(int(n)) } }
    let b = bare(t);
    // One or two letters alone could be anything
    // Pm and Cm alone are elements
    if w == 0 && ["Pm", "Cm"].contains(&&b[..]) { return None }
    if b.len() < 2 || b.chars().all(|c| c.is_ascii_digit()) || !b.starts_with(['P', 'A', 'B', 'C', 'I', 'R', 'F']) { return None }
    let hit = |f: &dyn Fn(&str) -> bool| rows().find(|r| f(r.name)).or_else(|| rows().find(|r| r.others.split('|').any(f))).map(|r| int(r.number as i64));
    // Older books leave the bar out: Fm3m
    hit(&|n| bare(n) == b).or_else(|| hit(&|n| b.contains('3') && !b.contains('-') && bare(n).replace("-3", "3") == b && bare(n) != b))
}
pub fn names(f: &mut dyn FnMut(&str)) {
    rows().for_each(|r| { f(r.name); f(&bare(r.name)); f(&bare(r.name).replace("-3", "3")); r.others.split('|').for_each(|o| { f(o); f(&bare(o)) }) })
}
pub fn is(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| (1..=230).contains(&n))
}
/// A full symbol names all three directions, and only gaps keep them apart: P 2₁/n 2₁/m 2₁/a.
fn spaced(t: &str) -> String {
    let mut parts: Vec<String> = vec![];
    for c in t.chars() {
        let glued = parts.last().is_some_and(|p| p.ends_with(['/', '-', '_']) || matches!(c, '/' | '_') || c == ':' || p.contains(':'));
        if glued { parts.last_mut().unwrap().push(c) } else { parts.push(c.into()) }
    }
    let full = parts.iter().filter(|p| p.contains('/')).count() > 1 || parts.iter().any(|p| p == "1");
    pretty(&parts.join(if full { " " } else { "" }))
}
fn pretty(t: &str) -> String {
    let (mut o, mut under) = (String::new(), false);
    for c in t.chars() { match c { '_' => under = true, c if under => { o.push_str(&point::low(c as usize - 48)); under = false } c => o.push(c) } }
    o
}
pub fn said(e: &Expr) -> String {
    e.as_i64().and_then(|n| rows().find(|r| r.number as i64 == n)).map_or_else(|| e.to_string(), |r| format!("space group {}, {}", r.number, pretty(r.name)))
}
fn schoenflies(t: &str) -> String {
    let (a, b) = t.split_once('.').unwrap_or((t, ""));
    let up: String = b.chars().map(|c| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c.to_digit(10).unwrap_or(0) as usize]).collect();
    format!("{}{up}", crate::mol::fine(a))
}
fn get(cx: &Cx, e: &Expr) -> R<(Row, Vec<Move>)> {
    cx.spend(200_000)?;
    let r = e.as_i64().and_then(|n| rows().find(|r| r.number as i64 == n));
    match r.and_then(|r| moves(r.hall).map(|m| (r, m))) { Some(x) => Ok(x), None => cx.refuse(No::Input, "Space groups have the numbers 1 to 230") }
}
/// Is there a point that a whole copy of the point group leaves in place?
fn symmorphic(all: &[Move], points: usize) -> bool {
    let whole = |v: [i64; 3]| { let mut n = 0; for m in all { let w = apply(&m.0, &v); if (0..3).all(|i| (w[i] + 2 * m.1[i] - v[i]).rem_euclid(24) == 0) { n += 1 } } n };
    (0..24).any(|x| (0..24).any(|y| (0..24).any(|z| whole([x, y, z]) >= points)))
}
/// Eleven pairs differ only as left and right screws do.
const PAIRS: [(usize, usize); 11] = [(76, 78), (91, 95), (92, 96), (144, 145), (151, 153), (152, 154), (169, 170), (171, 172), (178, 179), (180, 181), (212, 213)];
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, m) = get(cx, &a[0])?;
    let lattice = m.iter().filter(|m| m.0 == ONE).count();
    let p = point_group(r.number, &m);
    let proper = m.iter().all(|m| det(&m.0) == 1);
    let hm = crate::mol::CRYSTAL.iter().find(|c| c.0 == p).map_or("", |c| c.1);
    let mut v = vec![("Number", int(r.number as i64)), ("Hermann-Mauguin", text(pretty(r.name))), ("Schoenflies", text(schoenflies(r.schoen))), ("Generators after Hall", text(r.hall)), ("Crystal system", text(system(r.number))), ("Lattice points in the cell", int(lattice as i64)), ("Point group", text(format!("{} ({hm})", crate::mol::fine(&p)))), ("Operations in the cell", int(m.len() as i64)),
        ("Has a centre", Expr::bool(m.iter().any(|m| m.0 == ONE.map(|r| r.map(|x| -x))))), ("Without screws and glides", Expr::bool(symmorphic(&m, m.len() / lattice))), ("Chiral crystals possible", Expr::bool(proper))];
    if let Some(o) = PAIRS.iter().find_map(|p| if p.0 == r.number { Some(p.1) } else if p.1 == r.number { Some(p.0) } else { None }) { v.push(("Its mirror image is number", int(o as i64))) }
    if !r.others.is_empty() { v.push(("Names in other settings", text(r.others.split('|').take(12).map(spaced).collect::<Vec<_>>().join(", ")))) }
    cx.note("The operations are made from the generators in the usual setting: axis b for monoclinic groups, the hexagonal cell for R, the origin at a centre where there is one.");
    findings("SpaceGroupFacts", a, format!("Space group {} is {}, {}, with the point group {hm} and {} in the cell", r.number, pretty(r.name), system(r.number), many(m.len(), "operation")), v)
}
fn det(m: &R3) -> i64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0]) + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}
/// −y, x−y, z+1/3
pub fn written(m: &Move) -> String {
    (0..3).map(|i| {
        let mut s = String::new();
        for (c, n) in m.0[i].iter().zip(["x", "y", "z"]) { if *c != 0 { if *c < 0 { s.push('−') } else if !s.is_empty() { s.push('+') } s.push_str(n) } }
        let t = m.1[i];
        if t != 0 { let g = [12, 6, 4, 3, 2, 1].into_iter().find(|g| 12 % g == 0 && t % g == 0).unwrap_or(1); s.push_str(&format!("+{}/{}", t / g, 12 / g)) }
        s
    }).collect::<Vec<_>>().join(", ")
}
pub fn operations(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, m) = get(cx, &a[0])?;
    cx.note(say!("Up to shifts by whole edges of the cell. Made from the generators {h}, in the notation of Hall", h = r.hall));
    let mut m = m;
    // Those of the first lattice point come first
    m.sort_by_key(|m| (m.1.iter().sum::<i64>() > 0 && m.0 == ONE, 0));
    done(list(texts(m.iter().map(written))))
}
pub fn orbit(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, m) = get(cx, &a[0])?;
    let r: Option<Vec<[i64; 2]>> = a[1].args().iter().map(|x| x.as_rat().and_then(|r| Some([r.num().to_i64()?, r.den().to_i64()?])).filter(|r| r[0].abs() < 100_000 && r[1] < 100_000)).collect();
    let Some(p) = r.filter(|r| r.len() == 3) else { return cx.refuse(No::Input, "A place is three fractions of the edges, {0, 1/4, 1/2} for example") };
    // Everything over one denominator
    let gcd = |mut a: i64, mut b: i64| { while b != 0 { (a, b) = (b, a % b) } a.abs().max(1) };
    let d = p.iter().fold(12i64, |d, p| d / gcd(d, p[1]) * p[1]);
    if d > 1_000_000_000_000 { return cx.refuse(No::Input, "These fractions have too large denominators together") }
    let v = [0, 1, 2].map(|k| p[k][0] * (d / p[k][1]));
    let mut all: Vec<[i64; 3]> = vec![];
    for m in &m { let w = apply(&m.0, &v); let w = [0, 1, 2].map(|i| (w[i] + m.1[i] * (d / 12)).rem_euclid(d)); if !all.contains(&w) { all.push(w) } }
    all.sort_unstable();
    let shown = |w: &[i64; 3]| list(w.iter().map(|x| Expr::frac(*x, d)).collect());
    cx.note(say!("{n} operations and {k} places: {s} of them leave each place where it is", n = m.len(), k = all.len(), s = m.len() / all.len()));
    done(list(all.iter().map(shown).collect()))
}
pub fn in_system(cx: &mut Cx, a: &[Expr]) -> R {
    let s = a[0].as_str().unwrap_or("");
    let v: Vec<Row> = rows().filter(|r| system(r.number) == s).collect();
    if v.is_empty() { return cx.refuse(No::Input, "The systems are triclinic, monoclinic, orthorhombic, tetragonal, trigonal, hexagonal and cubic") }
    table(cx, vec![("number", v.iter().map(|r| int(r.number as i64)).collect()), ("Hermann-Mauguin", texts(v.iter().map(|r| pretty(r.name)))), ("Schoenflies", texts(v.iter().map(|r| schoenflies(r.schoen))))])
}
pub fn is_system(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| of_system(t) > 0)
}
pub fn read_system(t: &str) -> Option<Expr> {
    let p = plain(t);
    Some(text(p.strip_suffix(" system").or_else(|| p.strip_suffix(" crystal system")).unwrap_or(&p))).filter(is_system)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_symbol_makes_the_group_that_its_name_promises() {
        let mut proper = 0;
        let mut plain = 0;
        for r in rows() {
            let m = moves(r.hall).unwrap_or_else(|| panic!("{}", r.hall));
            let want = r.schoen.split('.').next().unwrap();
            // Schoenflies' sign says C3i for S6
            assert_eq!(point_group(r.number, &m), want.replace("C3i", "S6"), "{} {}", r.number, r.hall);
            let l = m.iter().filter(|m| m.0 == ONE).count();
            assert_eq!(l, match r.name.as_bytes()[0] { b'P' => 1, b'F' => 4, b'R' => 3, _ => 2 }, "{}", r.name);
            proper += m.iter().all(|m| det(&m.0) == 1) as usize;
            plain += symmorphic(&m, m.len() / l) as usize;
        }
        // https://en.wikipedia.org/wiki/Space_group, read on 28 December 2026: 73 symmorphic, 65 Sohncke
        assert_eq!((rows().count(), plain, proper), (230, 73, 65));
        // https://en.wikipedia.org/wiki/Crystal_system, read on 28 December 2026
        assert_eq!(["triclinic", "monoclinic", "orthorhombic", "tetragonal", "trigonal", "hexagonal", "cubic"].map(of_system), [2, 13, 59, 68, 25, 27, 36]);
    }
}
