//! Products of the epsilon and delta signs, summed over every index that comes twice.
use crate::{algebra::sign, tool::*};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// One factor: is it an epsilon, and its indices
type Factor = (bool, Vec<char>);
const NAMES: &[(&str, bool)] = &[("epsilon", true), ("ε", true), ("ϵ", true), ("eps", true), ("delta", false), ("δ", false)];

/// epsilon_ijk epsilon_imn, ε_ijk ε_ijk, delta_ii
fn factors(t: &str) -> Option<Vec<Factor>> {
    let t = t.replace("\\varepsilon", "ε").replace('\\', "").replace(['*', '·', '^'], " ");
    let (mut rest, mut v) = (t.trim(), vec![]);
    while !rest.is_empty() {
        let (name, e) = NAMES.iter().find(|n| rest.starts_with(n.0))?;
        let r = rest[name.len()..].trim_start();
        // A name in Latin letters needs a sign between it and its indices
        let r = match r.strip_prefix('_') { Some(r) => r, None if name.len() == 2 => r, None => return None };
        let (k, r) = match r.strip_prefix('{') { Some(r) => r.split_once('}')?, None => r.split_at(r.find(|c: char| !c.is_ascii_lowercase()).unwrap_or(r.len())) };
        let k: Vec<char> = k.chars().filter(|c| !matches!(c, ' ' | ',')).collect();
        if !k.iter().all(|c| c.is_ascii_lowercase()) || if *e { !(2..=5).contains(&k.len()) } else { k.len() != 2 } { return None }
        v.push((*e, k));
        rest = r.trim_start();
    }
    (1..=6).contains(&v.len()).then_some(v)
}
fn written(v: &[Factor]) -> String {
    v.iter().map(|(e, k)| format!("{}_{}", if *e { 'ε' } else { 'δ' }, k.iter().collect::<String>())).collect::<Vec<_>>().join(" ")
}
pub fn read(t: &str) -> Option<Expr> {
    factors(t).map(|v| Expr::str(written(&v)))
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| factors(t).is_some())
}
pub fn sum(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(mut v) = a[0].as_str().and_then(factors) else { return cx.refuse(No::Input, "Write the product as in epsilon_ijk epsilon_imn or delta_ii") };
    let whole = written(&v);
    let count = |v: &[Factor], c: char| v.iter().flat_map(|f| &f.1).filter(|x| **x == c).count();
    let mut letters: Vec<char> = v.iter().flat_map(|f| f.1.clone()).collect();
    letters.sort_unstable();
    letters.dedup();
    if letters.iter().any(|c| count(&v, *c) > 2) { return cx.refuse(No::Input, "An index stands once or twice in a product: once if it is free, twice if it is summed over. Give the sums letters of their own") }
    let long: Vec<usize> = v.iter().filter(|f| f.0).map(|f| f.1.len()).collect();
    let n = *long.first().unwrap_or(&(a[1].as_i64().unwrap_or(3) as usize));
    if long.iter().any(|l| *l != n) { return cx.refuse(No::Undefined, "Epsilons with different numbers of indices belong to spaces of different dimensions") }
    let twice: Vec<String> = letters.iter().filter(|c| count(&v, **c) == 2).map(|c| c.to_string()).collect();
    let mut k = 1i64;
    // A delta puts one index in the place of another; delta_ii counts the dimensions
    while let Some(p) = v.iter().position(|(e, i)| !e && (i[0] == i[1] || i.iter().any(|c| count(&v, *c) == 2))) {
        let i = v.remove(p).1;
        if i[0] == i[1] { k *= n as i64; continue }
        let (old, new) = if count(&v, i[0]) == 1 { (i[0], i[1]) } else { (i[1], i[0]) };
        for c in v.iter_mut().flat_map(|f| f.1.iter_mut()) { if *c == old { *c = new } }
    }
    let (eps, deltas): (Vec<Factor>, Vec<Factor>) = v.into_iter().partition(|f| f.0);
    if eps.iter().any(|f| (0..n).any(|i| f.1[..i].contains(&f.1[i]))) { k = 0 }
    let mut terms: Vec<(i64, Vec<Factor>)> = vec![(1, vec![])];
    match &eps[..] {
        _ if k == 0 => {}
        [] => {}
        [e] => terms[0].1.push(e.clone()),
        [p, q] => {
            let shared: Vec<char> = p.1.iter().copied().filter(|c| q.1.contains(c)).collect();
            // The shared indices to the front, in the same order in both
            let front = |f: &[char]| -> (i64, Vec<char>) { let own: Vec<char> = f.iter().copied().filter(|c| !shared.contains(c)).collect(); let to: Vec<usize> = shared.iter().chain(&own).filter_map(|c| f.iter().position(|x| x == c)).collect(); (sign(&to), own) };
            let ((s, x), (t, y)) = (front(&p.1), front(&q.1));
            k *= s * t * (1..=shared.len() as i64).product::<i64>();
            if x.len() > 3 { return cx.refuse(No::Unsupported, "Written out, this has more terms than anybody would read") }
            terms = orders(x.len()).into_iter().map(|o| (sign(&o), x.iter().zip(&o).map(|(c, i)| (false, vec![*c, y[*i]])).collect())).collect();
            terms.sort_by_key(|t| -t.0);
        }
        _ => return cx.refuse(No::Unsupported, "This is worked out for up to two epsilons and any deltas between them"),
    }
    let mut out = String::new();
    for (s, t) in &terms {
        let all: Vec<Factor> = deltas.iter().chain(t).cloned().collect();
        let c = s * k;
        out += match (out.is_empty(), c < 0) { (true, false) => "", (true, true) => "-", (false, false) => " + ", (false, true) => " - " };
        out += &if all.is_empty() { c.abs().to_string() } else if c.abs() == 1 { written(&all) } else { format!("{} {}", c.abs(), written(&all)) };
    }
    let free = k != 0 && terms.iter().any(|t| !t.1.is_empty() || !deltas.is_empty());
    if k == 0 { out = "0".into() }
    if n == 4 && eps.len() + long.len() > 2 { cx.note("With the metric of ordinary space. In space-time, with one minus sign in the metric, two epsilons give the opposite sign") }
    let over = if twice.is_empty() { String::new() } else { format!(", summed over {} from 1 to {n}", twice.join(", ")) };
    findings("IndexSum", a, format!("{whole} = {out}{over}"), vec![if free { ("Written out", s(out)) } else { ("Value", Expr::from(terms[0].0 * k)) }, ("Dimensions", Expr::from(n as i64))])
}
fn orders(n: usize) -> Vec<Vec<usize>> {
    (0..n).fold(vec![vec![]], |v, _| v.iter().flat_map(|o: &Vec<usize>| (0..n).filter(|i| !o.contains(i)).map(|i| o.iter().copied().chain([i]).collect()).collect::<Vec<_>>()).collect())
}
/// How many numbers settle the Riemann tensor when all its symmetries are used
pub fn components(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_i64().unwrap_or(4);
    let (r, c) = (n * n * (n * n - 1) / 12, if n > 1 { n * (n + 1) / 2 } else { 0 });
    let ricci = if n > 2 { c } else { r };
    cx.note(say!("The formula is n^2 (n^2 - 1)/12. Without the symmetries there would be n^4 = {a}", a = Expr::from(n * n * n * n)));
    findings("RiemannComponents", a, format!("In {n} dimension{} the Riemann tensor has {r} independent component{}", if n == 1 { "" } else { "s" }, if r == 1 { "" } else { "s" }), vec![("Riemann tensor", Expr::from(r)), ("Of them settled by the Ricci tensor", Expr::from(ricci)), ("Left for the Weyl tensor", Expr::from(r - ricci))])
}
/// The stresses on the three planes on which nothing shears
pub fn stresses(cx: &mut Cx, a: &[Expr]) -> R {
    let rows: Vec<Vec<Expr>> = part(&a[0]).iter().map(part).collect();
    let n = rows.len();
    if !(2..=3).contains(&n) || rows.iter().any(|r| r.len() != n) || (0..n).any(|i| (0..i).any(|j| rows[i][j] != rows[j][i])) { return cx.refuse(No::Input, "A stress tensor is a symmetric matrix with two or three rows, such as {{10, 5}, {5, 20}}") }
    rough(cx, &a[0]);
    let v = part(&ask(cx, "Eigenvalues[mm]", &[("mm", &a[0])])?);
    let mut near = vec![];
    for e in v { match value(cx, &e) { Some(x) => near.push((x, e)), None => return cx.refuse(No::Unsupported, "This is worked out for numbers, and there are letters in it") } }
    if n == 2 { near.push((0.0, Expr::from(0))); cx.note("With two rows this is a plate: nothing pulls at right angles to it, so the third principal stress is 0, and it counts for the largest shear stress and for the stress of von Mises") }
    near.sort_by(|a, b| b.0.total_cmp(&a.0));
    let e: Vec<Expr> = near.into_iter().map(|p| p.1).collect();
    if e.len() != 3 { return cx.refuse(No::Unsupported, "The principal stresses could not be found") }
    let with = [("aa", &e[0]), ("bb", &e[1]), ("cc", &e[2])];
    let shear = ask(cx, "Simplify[(aa - cc)/2]", &with)?;
    let mises = ask(cx, "Simplify[Sqrt[((aa - bb)^2 + (bb - cc)^2 + (cc - aa)^2)/2]]", &with)?;
    let t: Vec<String> = e.iter().map(|x| short(cx, x)).collect();
    findings("PrincipalStresses", a, format!("The principal stresses are {}, {} and {}, in the unit of the numbers given; a positive one pulls", t[0], t[1], t[2]), vec![("Principal stresses", Expr::list(e.clone())), ("Largest shear stress", shear), ("Von Mises stress", mises)])
}
