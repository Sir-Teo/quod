//! Curvature from a metric: Christoffel symbols, the tensors of Riemann, Ricci and Einstein, invariants and geodesics.
//!
//! Conventions: C^a_bc = g^ad (d_b g_dc + d_c g_db - d_d g_bc)/2,
//! R^a_bcd = d_c C^a_db - d_d C^a_cb + C^a_ce C^e_db - C^a_de C^e_cb, R_bd = R^a_bad. A sphere has positive curvature.
use crate::tool::*;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// The matrix and the coordinates of a metric
fn open(e: &Expr) -> Option<(Vec<Vec<Expr>>, Vec<Expr>)> {
    let [m, x] = e.args_of("Metric")? else { return None };
    Some((part(m).iter().map(part).collect(), part(x)))
}
pub fn is(e: &Expr) -> bool {
    let plain = |e: &Expr| !e.any(&mut |t| t.as_str().is_some() || t.is_list() || matches!(t.head_name(), Some("Equal" | "Rule" | "Quantity")));
    open(e).is_some_and(|(g, x)| (2..=5).contains(&x.len()) && g.len() == x.len() && g.iter().all(|r| r.len() == x.len() && r.iter().all(plain)) && x.iter().enumerate().all(|(k, v)| v.as_sym().is_some_and(|s| !quod_expr::is_constant_sym(s)) && !x[..k].contains(v))
        && (0..x.len()).all(|i| (0..i).all(|j| g[i][j] == g[j][i])))
}
/// θ for theta
pub fn greek(e: &Expr) -> String {
    let t = e.to_string();
    let mut out = String::new();
    let mut word = String::new();
    for c in t.chars().chain(['\n']) {
        if c.is_alphanumeric() { word.push(c); continue }
        out += match word.as_str() { "theta" => "θ", "phi" => "φ", "chi" => "χ", "psi" => "ψ", "rho" => "ρ", "tau" => "τ", "eta" => "η", "Lambda" => "Λ", w => w };
        word.clear();
        if c != '\n' { out.push(c) }
    }
    out
}
pub fn said(e: &Expr) -> String {
    let Some((g, x)) = open(e) else { return e.to_string() };
    let mut out = String::new();
    for i in 0..x.len() { for j in i..x.len() {
        if zero(&g[i][j]) { continue }
        let c = if i == j { g[i][j].clone() } else { put("2 gg", &[("gg", &g[i][j])]) };
        let d = |x: &Expr| format!("d{}", greek(x));
        let d = if i == j { format!("{}^2", d(&x[i])) } else { format!("{} {}", d(&x[i]), d(&x[j])) };
        let t = greek(&c);
        let (minus, t) = match t.strip_prefix('-') { Some(r) if c.args_of("Plus").is_none() => (true, r.to_string()), _ => (false, t) };
        let t = if t == "1" { d } else if c.args_of("Plus").is_some() { format!("({t}) {d}") } else { format!("{t} {d}") };
        out += &match (out.is_empty(), minus) { (true, false) => t, (true, true) => format!("-{t}"), (false, false) => format!(" + {t}"), (false, true) => format!(" - {t}") };
    } }
    format!("ds^2 = {out}")
}
/// A metric with what is worked out from it
struct Space { g: Vec<Vec<Expr>>, up: Vec<Vec<Expr>>, x: Vec<Expr>, c: Vec<Vec<Vec<Expr>>> }
type Four = Vec<Vec<Vec<Vec<Expr>>>>;
const MOST: u64 = 60_000;
/// Simplified, and refused where the formulas grow beyond what anybody could read
fn neat(cx: &mut Cx, e: Expr) -> R<Expr> {
    if e.size() > MOST { return cx.refuse(No::Unsupported, "The formulas for this metric grow too long. Fewer letters, or numbers in the place of some, may help") }
    if e.is_atom() { return Ok(e) }
    let v = ask(cx, "Simplify[ff]", &[("ff", &e)])?;
    if v.any(&mut |t| matches!(t.head_name(), Some("Undefined" | "ConditionalExpression")) || ["Indeterminate", "ComplexInfinity"].iter().any(|n| t.is_sym(n))) { return cx.refuse(No::Undefined, "This metric cannot be differentiated or turned round everywhere in its coordinates") }
    rough(cx, &v);
    Ok(v)
}
// Most entries of these tables are 0, and what is 0 need not be handed on
fn plus(mut v: Vec<Expr>) -> Expr {
    v.retain(|x| !zero(x));
    match v.len() { 0 => Expr::from(0), 1 => v.into_iter().next().unwrap_or_else(Expr::null), _ => Expr::call("Plus", v) }
}
fn times(v: &[&Expr]) -> Expr {
    if v.iter().any(|x| zero(x)) { return Expr::from(0) }
    Expr::call("Times", v.iter().map(|x| (*x).clone()).collect())
}
fn minus(e: &Expr) -> Expr {
    times(&[&Expr::from(-1), e])
}
fn list3(v: &[Vec<Vec<Expr>>]) -> Expr {
    Expr::list(v.iter().map(|m| list2(m)).collect())
}
fn list2(m: &[Vec<Expr>]) -> Expr {
    Expr::list(m.iter().map(|r| Expr::list(r.clone())).collect())
}
/// The inverse of a symmetric matrix: a diagonal one place by place, any other one by the kernel
fn turned(cx: &mut Cx, g: &[Vec<Expr>]) -> R<Vec<Vec<Expr>>> {
    let n = g.len();
    if (0..n).all(|i| (0..n).all(|j| i == j || zero(&g[i][j]))) {
        if (0..n).any(|i| zero(&g[i][i])) { return cx.refuse(No::Undefined, "A metric needs a matrix with an inverse, and the determinant of this one is 0") }
        return (0..n).map(|i| (0..n).map(|j| if i == j { neat(cx, put("1/gg", &[("gg", &g[i][i])])) } else { Ok(Expr::from(0)) }).collect()).collect();
    }
    let det = ask(cx, "Simplify[Det[mm]]", &[("mm", &list2(g))])?;
    if zero(&det) { return cx.refuse(No::Undefined, "A metric needs a matrix with an inverse, and the determinant of this one is 0") }
    let v = ask(cx, "Simplify[Inverse[mm]]", &[("mm", &list2(g))])?;
    let v: Vec<Vec<Expr>> = part(&v).iter().map(part).collect();
    if v.len() == n && v.iter().all(|r| r.len() == n) { Ok(v) } else { cx.refuse(No::Unsupported, "The inverse of this metric could not be worked out") }
}
fn space(cx: &mut Cx, e: &Expr) -> R<Space> {
    let Some((g, x)) = open(e) else { return cx.refuse(No::Input, "A metric is given by its matrix and its coordinates: Metric[{{1, 0}, {0, r^2}}, {r, theta}]") };
    for r in &g { for v in r { rough(cx, v) } }
    let n = x.len();
    let up = turned(cx, &g)?;
    let zeros = || vec![vec![vec![Expr::from(0); n]; n]; n];
    let mut dg = zeros();
    for i in 0..n { for j in 0..=i { for k in 0..n { let v = slope(cx, &g[i][j], &x[k])?; dg[i][j][k] = v.clone(); dg[j][i][k] = v } } }
    let mut c = zeros();
    for (a, up) in up.iter().enumerate() { for i in 0..n { for j in 0..=i {
        let mut t = vec![];
        for e in 0..n {
            if zero(&up[e]) { continue }
            let s = plus(vec![dg[e][j][i].clone(), dg[e][i][j].clone(), minus(&dg[i][j][e])]);
            t.push(times(&[&Expr::frac(1, 2), &up[e], &s]));
        }
        let v = neat(cx, plus(t))?;
        c[a][i][j] = v.clone();
        c[a][j][i] = v;
    } } }
    Ok(Space { g, up, x, c })
}
impl Space {
    fn n(&self) -> usize {
        self.x.len()
    }
    /// R^a_bcd
    fn riemann(&self, cx: &mut Cx) -> R<Four> {
        let n = self.n();
        let mut r = vec![vec![vec![vec![Expr::from(0); n]; n]; n]; n];
        for a in 0..n { for b in 0..n { for p in 0..n { for q in 0..p {
            let mut t = vec![slope(cx, &self.c[a][q][b], &self.x[p])?, minus(&slope(cx, &self.c[a][p][b], &self.x[q])?)];
            for e in 0..n {
                t.push(times(&[&self.c[a][p][e], &self.c[e][q][b]]));
                t.push(times(&[&Expr::from(-1), &self.c[a][q][e], &self.c[e][p][b]]));
            }
            let v = neat(cx, plus(t))?;
            r[a][b][q][p] = neat(cx, minus(&v))?;
            r[a][b][p][q] = v;
        } } } }
        Ok(r)
    }
    fn ricci(&self, cx: &mut Cx, r: &Four) -> R<Vec<Vec<Expr>>> {
        let n = self.n();
        let mut out = vec![vec![Expr::from(0); n]; n];
        for b in 0..n { for q in 0..=b { let v = neat(cx, plus((0..n).map(|a| r[a][b][a][q].clone()).collect()))?; out[b][q] = v.clone(); out[q][b] = v } }
        Ok(out)
    }
    fn scalar(&self, cx: &mut Cx, r: &[Vec<Expr>]) -> R<Expr> {
        let n = self.n();
        neat(cx, plus((0..n).flat_map(|i| (0..n).map(move |j| (i, j))).filter(|(i, j)| !zero(&self.up[*i][*j])).map(|(i, j)| times(&[&self.up[i][j], &r[i][j]])).collect()))
    }
    /// R_abcd
    fn lowered(&self, cx: &mut Cx, r: &Four) -> R<Four> {
        let n = self.n();
        let mut out = vec![vec![vec![vec![Expr::from(0); n]; n]; n]; n];
        for (a, out) in out.iter_mut().enumerate() { for b in 0..n { for p in 0..n { for q in 0..n { out[b][p][q] = neat(cx, plus((0..n).filter(|e| !zero(&self.g[a][*e])).map(|e| times(&[&self.g[a][e], &r[e][b][p][q]])).collect()))? } } } }
        Ok(out)
    }
    /// The entries that are not 0, each with its name; `once` leaves out what a symmetry gives
    fn named(&self, name: &str, up: usize, v: Vec<(Vec<usize>, &Expr)>) -> Vec<(String, Expr)> {
        let letter = |k: &usize| greek(&self.x[*k]);
        v.into_iter().filter(|(_, e)| !zero(e)).map(|(k, e)| {
            let (u, l): (String, String) = (k[..up].iter().map(letter).collect(), k[up..].iter().map(letter).collect());
            (format!("{name}{}{}", if u.is_empty() { u } else { format!("^{u}") }, if l.is_empty() { l } else { format!("_{l}") }), e.clone())
        }).collect()
    }
}
const INDEX: &str = "The first index is the upper one. The signs are those by which a sphere has positive curvature";
/// Named entries as the rows of a result: all of them if they are few
fn table(call: &str, a: &[Expr], none: String, some: String, v: Vec<(String, Expr)>) -> R {
    if v.is_empty() { return findings(call, a, none, vec![]) }
    let n = v.len();
    let v: Vec<(String, Expr)> = v.into_iter().take(60).map(|(k, e)| (k, s(greek(&e)))).collect();
    let says = if n > 60 { format!("{some}. These are the first 60 of {n}") } else { some };
    findings(call, a, says, v.iter().map(|(k, e)| (k.as_str(), e.clone())).collect())
}

// ---------- what can be asked ----------
pub fn christoffel(cx: &mut Cx, a: &[Expr]) -> R {
    let m = space(cx, &a[0])?;
    cx.note("The entry [[a, b, c]] is C^a_bc with the upper index first; it is the same for b and c changed");
    done(list3(&m.c))
}
pub fn christoffel_table(cx: &mut Cx, a: &[Expr]) -> R {
    let m = space(cx, &a[0])?;
    let n = m.n();
    let v = (0..n).flat_map(|a| (0..n).flat_map(move |b| (b..n).map(move |c| (a, b, c)))).map(|(a, b, c)| (vec![a, b, c], &m.c[a][b][c])).collect();
    let v = m.named("Γ", 1, v);
    table("ChristoffelTable", a, format!("All Christoffel symbols of {} are 0", said(&a[0])), format!("The Christoffel symbols of {} that are not 0. The upper index is {}, and the two lower ones may change places", said(&a[0]), "the one behind ^"), v)
}
pub fn riemann(cx: &mut Cx, a: &[Expr]) -> R {
    let m = space(cx, &a[0])?;
    let r = m.riemann(cx)?;
    cx.note("The entry [[a, b, c, d]] is R^a_bcd = d_c Γ^a_db - d_d Γ^a_cb + Γ^a_ce Γ^e_db - Γ^a_de Γ^e_cb");
    cx.note(INDEX);
    done(Expr::list(r.iter().map(|x| list3(x)).collect()))
}
pub fn riemann_table(cx: &mut Cx, a: &[Expr]) -> R {
    let m = space(cx, &a[0])?;
    let n = m.n();
    let r = m.riemann(cx)?;
    let v = (0..n).flat_map(|a| (0..n).flat_map(move |b| (0..n).flat_map(move |c| (c + 1..n).map(move |d| (a, b, c, d))))).map(|(a, b, c, d)| (vec![a, b, c, d], &r[a][b][c][d])).collect();
    let v = m.named("R", 1, v);
    cx.note("R^a_bcd = d_c Γ^a_db - d_d Γ^a_cb + Γ^a_ce Γ^e_db - Γ^a_de Γ^e_cb");
    table("RiemannTable", a, format!("The Riemann tensor of {} is 0: this space is flat", said(&a[0])), format!("The entries of the Riemann tensor of {} that are not 0; changing the last two indices changes the sign", said(&a[0])), v)
}
pub fn ricci(cx: &mut Cx, a: &[Expr]) -> R {
    let m = space(cx, &a[0])?;
    let r = m.riemann(cx)?;
    let r = m.ricci(cx, &r)?;
    cx.note("Both indices are lower ones, R_bd = R^a_bad. A sphere has positive curvature");
    done(list2(&r))
}
pub fn ricci_table(cx: &mut Cx, a: &[Expr]) -> R {
    let m = space(cx, &a[0])?;
    let n = m.n();
    let r = m.riemann(cx)?;
    let r = m.ricci(cx, &r)?;
    let v = m.named("R", 0, (0..n).flat_map(|b| (b..n).map(move |c| (b, c))).map(|(b, c)| (vec![b, c], &r[b][c])).collect());
    cx.note("Both indices are lower ones, R_bd = R^a_bad. A sphere has positive curvature");
    table("RicciTable", a, format!("The Ricci tensor of {} is 0{}", said(&a[0]), if n == 4 { ": this is a vacuum of general relativity" } else { "" }), format!("The entries of the Ricci tensor of {} that are not 0", said(&a[0])), v)
}
pub fn scalar(cx: &mut Cx, a: &[Expr]) -> R {
    let m = space(cx, &a[0])?;
    let r = m.riemann(cx)?;
    let r = m.ricci(cx, &r)?;
    let v = m.scalar(cx, &r)?;
    cx.note(if m.n() == 2 { "The sum g^bd R_bd. For a surface it is twice the curvature of Gauss" } else { "The sum g^bd R_bd, with the sign that is positive for a sphere" });
    done(v)
}
fn einstein_of(cx: &mut Cx, e: &Expr) -> R<(Space, Vec<Vec<Expr>>)> {
    let m = space(cx, e)?;
    let r = m.riemann(cx)?;
    let r = m.ricci(cx, &r)?;
    let k = m.scalar(cx, &r)?;
    let n = m.n();
    let mut g = r;
    for (i, row) in g.iter_mut().enumerate() { for (j, v) in row.iter_mut().enumerate().take(n) { *v = neat(cx, plus(vec![v.clone(), times(&[&Expr::frac(-1, 2), &k, &m.g[i][j]])]))? } }
    Ok((m, g))
}
pub fn einstein(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, g) = einstein_of(cx, &a[0])?;
    cx.note("G_bd = R_bd - R g_bd/2, both indices lower ones");
    done(list2(&g))
}
pub fn einstein_table(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, g) = einstein_of(cx, &a[0])?;
    let n = m.n();
    let v = m.named("G", 0, (0..n).flat_map(|b| (b..n).map(move |c| (b, c))).map(|(b, c)| (vec![b, c], &g[b][c])).collect());
    cx.note("G_bd = R_bd - R g_bd/2, both indices lower ones");
    table("EinsteinTable", a, format!("The Einstein tensor of {} is 0{}", said(&a[0]), if n == 4 { ": this is a vacuum of general relativity" } else { "" }), format!("The entries of the Einstein tensor of {} that are not 0", said(&a[0])), v)
}
pub fn kretschmann(cx: &mut Cx, a: &[Expr]) -> R {
    let m = space(cx, &a[0])?;
    let r = m.riemann(cx)?;
    let n = m.n();
    let low = m.lowered(cx, &r)?;
    // R_abcd R^abcd with R^abcd = g^bf g^cg g^dh R^a_fgh, one index at a time
    let mut up = r;
    for place in 1..4 {
        let old = up.clone();
        for a in 0..n { for b in 0..n { for c in 0..n { for d in 0..n {
            let k = [a, b, c, d];
            let t = (0..n).filter(|e| !zero(&m.up[k[place]][*e])).map(|e| { let mut j = k; j[place] = e; times(&[&m.up[k[place]][e], &old[j[0]][j[1]][j[2]][j[3]]]) }).collect();
            up[a][b][c][d] = neat(cx, plus(t))?;
        } } } }
    }
    let mut t = vec![];
    for a in 0..n { for b in 0..n { for c in 0..n { for d in 0..n { if !zero(&low[a][b][c][d]) { t.push(times(&[&low[a][b][c][d], &up[a][b][c][d]])) } } } } }
    cx.note("The sum of R_abcd R^abcd over all indices. It is the same in all coordinates, so where it grows without bound the space itself ends, and not only its coordinates");
    let v = neat(cx, plus(t))?;
    done(v)
}
pub fn invertible(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((g, _)) = open(&a[0]) else { return cx.refuse(No::Input, "A metric is given by its matrix and its coordinates") };
    let det = neat(cx, Expr::call("Det", vec![list2(&g)]))?;
    let mut rest = vec![("Determinant", det.clone())];
    if zero(&det) { rest.push(("Invertible", Expr::bool(false))); return findings("MetricInverse", a, format!("No: the determinant of the matrix of {} is 0, so it is no metric in the full sense. There are directions in which a step has no length and is at right angles to everything", said(&a[0])), rest) }
    let up = turned(cx, &g)?;
    rest.push(("Invertible", Expr::bool(true)));
    rest.push(("Inverse", list2(&up)));
    let where_ = if det.variables().is_empty() { "" } else { " Where the determinant is 0 the coordinates break down" };
    findings("MetricInverse", a, format!("Yes: the determinant of the matrix of {} is {}.{where_}", said(&a[0]), greek(&det)).trim_end_matches('.').to_string(), rest)
}
pub fn flat(cx: &mut Cx, a: &[Expr]) -> R {
    let m = space(cx, &a[0])?;
    let r = m.riemann(cx)?;
    let n = m.n();
    let some = (0..n).flat_map(|a| (0..n).flat_map(move |b| (0..n).flat_map(move |c| (c + 1..n).map(move |d| (a, b, c, d))))).find(|(a, b, c, d)| !zero(&r[*a][*b][*c][*d]));
    let says = match some {
        None => format!("Yes, {} is flat: its Riemann tensor is 0, so other coordinates make it a plane or a straight space, at least piece by piece", said(&a[0])),
        Some((i, j, k, l)) => {
            let (name, e) = m.named("R", 1, vec![(vec![i, j, k, l], &r[i][j][k][l])]).remove(0);
            // A formula that is 0 can look as if it were not: a number settles it
            if !differs(cx, &e, &m.x)? { return cx.refuse(No::Unsupported, say!("Whether {e} is 0 everywhere could not be settled", e = greek(&e))) }
            format!("No, {} is curved: {name} is {}, and not 0", said(&a[0]), greek(&e))
        }
    };
    findings("FlatMetricQ", a, says, vec![("Flat", Expr::bool(some.is_none()))])
}
/// Is this formula clearly not 0 somewhere? Tried with fractions in the place of its letters.
fn differs(cx: &mut Cx, e: &Expr, _: &[Expr]) -> R<bool> {
    let v = e.variables();
    if v.is_empty() { return Ok(value(cx, e).is_some_and(|x| x.abs() > 1e-9)) }
    for t in 0..6i64 {
        let mut f = e.clone();
        for (k, x) in v.iter().enumerate() { f = f.subst_raw(x, &Expr::frac(7 + 4 * k as i64 + 3 * t, 5 + t)) }
        if value(cx, &f).is_some_and(|x| x.abs() > 1e-9) { return Ok(true) }
    }
    Ok(false)
}
pub fn geodesics(cx: &mut Cx, a: &[Expr]) -> R {
    let m = space(cx, &a[0])?;
    let n = m.n();
    let letter = |k: usize| greek(&m.x[k]);
    let mut rows = vec![];
    for a in 0..n {
        let mut line = format!("{}''", letter(a));
        for b in 0..n { for c in b..n {
            if zero(&m.c[a][b][c]) { continue }
            let f = neat(cx, if b == c { m.c[a][b][c].clone() } else { times(&[&Expr::from(2), &m.c[a][b][c]]) })?;
            let t = greek(&f);
            let (sign, t) = match t.strip_prefix('-') { Some(r) if f.args_of("Plus").is_none() => ("-", r.to_string()), _ => ("+", t) };
            let t = if f.args_of("Plus").is_some() { format!("({t})") } else { t };
            let v = if b == c { format!("{}'^2", letter(b)) } else { format!("{}' {}'", letter(b), letter(c)) };
            line += &if t == "1" { format!(" {sign} {v}") } else { format!(" {sign} {t} {v}") };
        } }
        rows.push((format!("For {}", letter(a)), s(format!("{line} = 0"))));
    }
    findings("GeodesicEquations", a, format!("The straightest lines of {}. A dash is a derivative by the length along the line, or by another even measure of it", said(&a[0])), rows.iter().map(|(k, e)| (k.as_str(), e.clone())).collect())
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let m = space(cx, &a[0])?;
    let n = m.n();
    let r = m.riemann(cx)?;
    let c = m.ricci(cx, &r)?;
    let k = m.scalar(cx, &c)?;
    let flat = r.iter().flatten().flatten().flatten().all(zero);
    let empty = c.iter().flatten().all(zero);
    let says = if flat { format!("{}: this space is flat", said(&a[0])) } else if n == 2 { format!("{}: this surface has the curvature {}", said(&a[0]), greek(&neat(cx, times(&[&Expr::frac(1, 2), &k]))?)) } else if empty { format!("{}: this space is curved, and its Ricci tensor is 0, as in a vacuum", said(&a[0])) } else { format!("{}: this space is curved", said(&a[0])) };
    let many = m.c.iter().enumerate().flat_map(|(_, m)| m.iter().enumerate().flat_map(|(i, r)| r[i..].iter())).filter(|e| !zero(e)).count();
    findings("MetricFacts", a, says, vec![("Coordinates", s(m.x.iter().map(greek).collect::<Vec<_>>().join(", "))), ("Scalar curvature", k), ("Christoffel symbols that are not 0", Expr::from(many as i64)), ("Flat", Expr::bool(flat)), ("Ricci tensor is 0", Expr::bool(empty))])
}
/// The covariant derivative of R^a_bcd summed over three turns of its last places: 0 for every metric. For the laws of this area.
pub fn bianchi(cx: &mut Cx, a: &[Expr]) -> R {
    let m = space(cx, &a[0])?;
    let r = m.riemann(cx)?;
    let n = m.n();
    let nabla = |cx: &mut Cx, e: usize, k: [usize; 4]| -> R<Expr> {
        let [a, b, c, q] = k;
        let mut t = vec![slope(cx, &r[a][b][c][q], &m.x[e])?];
        for f in 0..n {
            t.push(times(&[&m.c[a][e][f], &r[f][b][c][q]]));
            t.push(times(&[&Expr::from(-1), &m.c[f][e][b], &r[a][f][c][q]]));
            t.push(times(&[&Expr::from(-1), &m.c[f][e][c], &r[a][b][f][q]]));
            t.push(times(&[&Expr::from(-1), &m.c[f][e][q], &r[a][b][c][f]]));
        }
        Ok(plus(t))
    };
    for a in 0..n { for b in 0..n { for c in 0..n { for q in 0..c { for e in 0..q {
        let sum = plus(vec![nabla(cx, e, [a, b, c, q])?, nabla(cx, c, [a, b, q, e])?, nabla(cx, q, [a, b, e, c])?]);
        if !zero(&neat(cx, sum)?) { return done(Expr::bool(false)) }
    } } } } }
    done(Expr::bool(true))
}
/// For whoever follows a line: the coordinates and the symbols
pub fn christoffels(cx: &mut Cx, e: &Expr) -> R<(Vec<Expr>, Vec<Vec<Vec<Expr>>>)> {
    let m = space(cx, e)?;
    Ok((m.x, m.c))
}
