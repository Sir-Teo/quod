//! Games in a table: two players choose at the same time. Equilibria are found exactly, by trying every pair of choices that the
//! players could mix, and each one is held against its definition before it is shown.
use crate::small::done;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

type M = Vec<Vec<Rat>>;
/// What the first and the second player get. A table of plain numbers is what the second one pays to the first.
fn payoffs(e: &Expr) -> Option<(M, M, bool)> {
    let rows = e.args();
    let n = rows.first()?.len();
    if !e.is_list() || rows.len() > 6 || n > 6 || n == 0 || rows.iter().any(|r| !r.is_list() || r.len() != n) { return None }
    let plain: Option<M> = rows.iter().map(|r| r.args().iter().map(Expr::as_rat).collect()).collect();
    if let Some(a) = plain { let b = a.iter().map(|r| r.iter().map(|x| -x).collect()).collect(); return Some((a, b, true)) }
    let part = |k: usize| -> Option<M> { rows.iter().map(|r| r.args().iter().map(|p| if p.is_list() && p.len() == 2 { p.args()[k].as_rat() } else { None }).collect()).collect() };
    Some((part(0)?, part(1)?, false))
}
pub fn is(e: &Expr) -> bool {
    payoffs(e).is_some()
}
pub fn is_plain(e: &Expr) -> bool {
    payoffs(e).is_some_and(|x| x.2)
}
/// "3,3 0,5; 5,0 1,1" and "(3,3),(0,5);(5,0),(1,1)": rows with ; or a new line between them; "1 -1; -1 1" is a table of plain numbers.
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t.starts_with('{') { return crate::small::table(t).filter(is) }
    if !t.contains(';') { return None }
    let number = |w: &str| Rat::parse(w.trim()).map(Expr::rat);
    let rows: Option<Vec<Expr>> = t.split(';').map(|r| {
        let r = r.trim().trim_matches(['[', ']']).replace("),(", ") (").replace("), (", ") (").replace(['(', ')'], "");
        r.split_whitespace().map(|c| match c.split_once(',') { Some((a, b)) if !b.is_empty() => Some(Expr::list(vec![number(a)?, number(b)?])), _ => number(c.trim_end_matches(',')) }).collect::<Option<Vec<_>>>().map(Expr::list)
    }).collect();
    rows.map(Expr::list).filter(is)
}
/// The one solution of a square system, if there is exactly one.
fn solve(mut m: M) -> Option<Vec<Rat>> {
    let n = m.len();
    for k in 0..n {
        let p = (k..n).find(|r| !m[*r][k].is_zero())?;
        m.swap(k, p);
        let d = m[k][k].clone();
        m[k].iter_mut().for_each(|x| *x = &*x / &d);
        for r in 0..n { if r != k && !m[r][k].is_zero() { let f = m[r][k].clone(); let row = m[k].clone(); m[r].iter_mut().zip(&row).for_each(|(x, y)| *x = &*x - &(&f * y)) } }
    }
    Some(m.into_iter().map(|r| r[n].clone()).collect())
}
/// A mix of the choices `own` that makes all of `other` equally good for the one who faces it. `gain(i, j)`: what they get.
fn mix(own: &[usize], other: &[usize], n: usize, gain: &dyn Fn(usize, usize) -> Rat) -> Option<Vec<Rat>> {
    let k = own.len();
    let mut m: M = other.iter().map(|j| own.iter().map(|i| gain(*i, *j)).chain([Rat::from(-1), Rat::zero()]).collect()).collect();
    m.push((0..k).map(|_| Rat::one()).chain([Rat::zero(), Rat::one()]).collect());
    let s = solve(m)?;
    if s[..k].iter().any(|x| x.is_neg() || x.is_zero()) { return None }
    let mut v = vec![Rat::zero(); n];
    for (i, x) in own.iter().zip(&s) { v[*i] = x.clone() }
    Some(v)
}
fn sum(v: impl Iterator<Item = Rat>) -> Rat {
    v.fold(Rat::zero(), |s, x| &s + &x)
}
type Pair = (Vec<Rat>, Vec<Rat>);
fn equilibria(a: &M, b: &M) -> Vec<Pair> {
    let (m, n) = (a.len(), a[0].len());
    let sets = |n: usize, k: u32| (1usize..1 << n).filter(move |s| s.count_ones() == k).map(move |s| (0..n).filter(|i| s & (1 << i) != 0).collect::<Vec<_>>()).collect::<Vec<_>>();
    let mut v: Vec<Pair> = vec![];
    for k in 1..=m.min(n) as u32 {
        for r in sets(m, k) {
            for c in sets(n, k) {
                let (Some(x), Some(y)) = (mix(&r, &c, m, &|i, j| b[i][j].clone()), mix(&c, &r, n, &|j, i| a[i][j].clone())) else { continue };
                if best(a, b, &x, &y) && !v.contains(&(x.clone(), y.clone())) { v.push((x, y)) }
            }
        }
    }
    v
}
/// Nobody gains by choosing something else: the definition itself.
fn best(a: &M, b: &M, x: &[Rat], y: &[Rat]) -> bool {
    let row = |i: usize| sum(a[i].iter().zip(y).map(|(p, q)| p * q));
    let column = |j: usize| sum(b.iter().zip(x).map(|(r, q)| &r[j] * q));
    let (u, w) = (value(a, x, y), value(b, x, y));
    (0..x.len()).all(|i| row(i) <= u) && (0..y.len()).all(|j| column(j) <= w)
}
fn value(a: &M, x: &[Rat], y: &[Rat]) -> Rat {
    sum(a.iter().zip(x).map(|(r, p)| p * &sum(r.iter().zip(y).map(|(u, q)| u * q))))
}
fn rule(t: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(t), v])
}
fn list(v: &[Rat]) -> Expr {
    Expr::list(v.iter().cloned().map(Expr::rat).collect())
}
fn table(cx: &mut Cx, e: &Expr) -> R<(M, M, bool)> {
    let Some(t) = payoffs(e) else { return cx.refuse(No::Input, "Give a table with a row for each choice of the first player and pairs in it, as in {{{3, 3}, {0, 5}}, {{5, 0}, {1, 1}}}, with up to 6 choices each") };
    let (m, n) = (t.0.len() as u32, t.0[0].len() as u32);
    cx.spend((1u64 << (m + n)) * 3_000)?;
    Ok(t)
}
pub fn nash(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q, _) = table(cx, &a[0])?;
    let v = equilibria(&p, &q);
    if v.is_empty() { cx.incomplete(); return cx.refuse(No::Unsupported, "There is always an equilibrium, but in this table choices are equally good in a way that is not worked out here") }
    // With two answers that are equally good there can be a whole stretch of equilibria
    let ties = v.iter().any(|(x, y)| {
        let used = |z: &[Rat]| z.iter().filter(|k| !k.is_zero()).count();
        let u = value(&p, x, y);
        let w = value(&q, x, y);
        (0..p.len()).filter(|i| sum(p[*i].iter().zip(y).map(|(a, b)| a * b)) == u).count() > used(x) || (0..y.len()).filter(|j| sum(q.iter().zip(x).map(|(r, b)| &r[*j] * b)) == w).count() > used(y)
    });
    if ties { cx.incomplete(); cx.note("Some choices are equally good here, so there can be more equilibria than these") } else { cx.note("These are all of them") }
    cx.note("In an equilibrium nobody gains by choosing something else alone. The numbers say how often each choice is made: first the rows, then the columns");
    done(Expr::list(v.iter().map(|(x, y)| Expr::list(vec![rule("first", list(x)), rule("second", list(y)), rule("they get", list(&[value(&p, x, y), value(&q, x, y)]))])).collect()))
}
pub fn game_value(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q, _) = table(cx, &a[0])?;
    let Some((x, y)) = equilibria(&p, &q).into_iter().next() else { return cx.refuse(No::Unsupported, "In this table choices are equally good in a way that is not worked out here") };
    cx.note(say!("What the first player gets on average if both play well, and the second one pays. The first one mixes the rows as {x}, the second one the columns as {y}", x = list(&x), y = list(&y)));
    done(Expr::rat(value(&p, &x, &y)))
}
/// A choice that is better than another one whatever the other player does.
pub fn dominant(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q, _) = table(cx, &a[0])?;
    let (m, n) = (p.len(), p[0].len());
    let row = (0..m).find(|i| (0..m).all(|k| k == *i || (0..n).all(|j| p[*i][j] > p[k][j])));
    let column = (0..n).find(|j| (0..n).all(|k| k == *j || (0..m).all(|i| q[i][*j] > q[i][k])));
    cx.note("A choice is dominant if it is better than every other one, whatever the other player does");
    let t = |x: Option<usize>, w: &str| Expr::str(x.map_or("none".into(), |k| format!("{w} {}", k + 1)));
    done(Expr::list(vec![rule("first", t(row, "row")), rule("second", t(column, "column"))]))
}

// ---------- games with a name ----------

struct Named {
    names: &'static [&'static str],
    choices: &'static [&'static str],
    table: &'static str,
    story: &'static str,
    end: &'static str,
}
const NAMED: [Named; 7] = [
    Named { names: &["prisoner's dilemma", "prisoners dilemma", "prisoners' dilemma", "prisoner dilemma"], choices: &["cooperate", "defect"], table: "{{{3, 3}, {0, 5}}, {{5, 0}, {1, 1}}}", story: "Two people can stay silent for each other, which is to cooperate, or betray each other, which is to defect. Higher numbers are better", end: "both defect, though both would do better if both cooperated. To defect is better whatever the other one does" },
    Named { names: &["rock paper scissors", "rock, paper, scissors", "rock-paper-scissors"], choices: &["rock", "paper", "scissors"], table: "{{0, -1, 1}, {1, 0, -1}, {-1, 1, 0}}", story: "Rock breaks scissors, scissors cut paper, paper wraps rock", end: "each of the three with chance 1/3, and nobody wins on average" },
    Named { names: &["matching pennies"], choices: &["heads", "tails"], table: "{{1, -1}, {-1, 1}}", story: "Both show a coin. The first one wins if they are the same, the second one if they differ", end: "both show heads half of the time, and nobody wins on average" },
    Named { names: &["game of chicken", "chicken game", "hawk dove", "hawk-dove game", "hawk dove game"], choices: &["swerve", "straight"], table: "{{{0, 0}, {-1, 1}}, {{1, -1}, {-10, -10}}}", story: "Two cars drive towards each other. Whoever swerves loses a little, and if nobody does both lose much", end: "one swerves and the other does not; or each goes straight with chance 1/10" },
    Named { names: &["battle of the sexes", "bach or stravinsky"], choices: &["football", "opera"], table: "{{{2, 1}, {0, 0}}, {{0, 0}, {1, 2}}}", story: "Two want to spend the evening together, but one prefers football and the other the opera", end: "both go to football, or both to the opera; or each goes where they like it best with chance 2/3" },
    Named { names: &["stag hunt", "stag hunt game", "assurance game"], choices: &["stag", "hare"], table: "{{{4, 4}, {0, 3}}, {{3, 0}, {3, 3}}}", story: "Together two hunters get a stag. A hare each of them gets alone", end: "both hunt the stag, or both the hare; or each hunts the stag with chance 3/4" },
    Named { names: &["public goods game", "tragedy of the commons"], choices: &["give", "keep"], table: "{{{2, 2}, {-1, 3}}, {{3, -1}, {0, 0}}}", story: "What is given to all is worth more to all together than it costs the one who gives, but less to that one alone. This is the case of two", end: "both keep what they have, though both would do better if both gave" },
];
fn named(t: &str) -> Option<&'static Named> {
    let t = t.trim().to_lowercase().replace('\u{2019}', "'");
    let t = t.strip_prefix("the ").unwrap_or(&t);
    NAMED.iter().find(|n| n.names.contains(&t))
}
pub fn is_named(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| named(t).is_some())
}
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    NAMED.iter().flat_map(|n| n.names).for_each(|n| f(n))
}
pub fn read_named(t: &str) -> Option<Expr> {
    named(t).map(|n| Expr::str(n.names[0]))
}
pub fn about(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_str().and_then(named) else { return cx.refuse(No::Input, "This game is not in the list here") };
    cx.note(say!("{t}. The numbers are the usual example", t = n.story));
    done(Expr::str(n.end))
}
/// The table of a game with a name, with its choices around it.
pub fn shown(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((n, e)) = a[0].as_str().and_then(named).and_then(|n| Some((n, quod_expr::parse(n.table).ok()?))) else { return cx.refuse(No::Input, "This game is not in the list here") };
    let e = cx.value(&e)?;
    let mut rows = vec![Expr::list([""].iter().chain(n.choices).map(|t| Expr::str(*t)).collect())];
    for (r, c) in e.args().iter().zip(n.choices) { rows.push(Expr::list([Expr::str(*c)].into_iter().chain(r.args().iter().cloned()).collect())) }
    cx.note(if e.args()[0].args()[0].is_list() { "The rows are the choices of the first player, the columns those of the second. In each pair the first number is for the first player" } else { "The rows are the choices of the first player, the columns those of the second. The number is what the first one wins" });
    done(Expr::call("Grid", vec![Expr::list(rows), Expr::call("Rule", vec![Expr::sym("Frame"), Expr::sym("All")])]))
}
pub fn payoff_table(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_str().and_then(named) else { return cx.refuse(No::Input, "This game is not in the list here") };
    let v = cx.value(&quod_expr::parse(n.table).unwrap_or(Expr::null()))?;
    done(v)
}
