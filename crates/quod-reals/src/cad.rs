//! Cylindrical algebraic decomposition (Collins 1975) with Lazard's projection (Lazard 1994;
//! proved by McCallum, Parusinski & Paunescu 2019), a reduced projection for an equational
//! constraint (McCallum 1999; Nair, Davenport & Sankaran 2020), partial lifting with early
//! truth evaluation (Collins & Hong 1991), and solution formulas read off the cells.
use crate::budget::{spend, unsupported, Res};
use crate::ex;
use crate::formula::{poly_expr, Rel, F, Q};
use crate::mpoly::{self, deg};
use crate::nf::{self, El, Field, KPoly};
use crate::ralg::RealAlg;
use crate::univ::sample_between;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::Poly;
use std::rc::Rc;

/// A quantified statement in prenex form: variables 0..free are free, the rest are bound
/// by `quants` in order, and the matrix is quantifier-free.
#[derive(Clone, Debug)]
pub struct Problem {
    pub n: usize,
    pub free: usize,
    pub quants: Vec<Q>,
    pub matrix: F,
    pub names: Vec<Expr>,
}
/// A sample point with exact coordinates.
#[derive(Clone)]
pub struct Point {
    pub field: Rc<Field>,
    pub coords: Vec<El>,
}
impl Point {
    pub fn reals(&self) -> Res<Vec<RealAlg>> {
        self.coords.iter().map(|c| self.field.real(c)).collect()
    }
}
/// One cell of the free variables with its truth value.
#[derive(Clone)]
pub struct Leaf {
    pub point: Point,
    pub truth: bool,
    /// Number of free coordinates fixed; deeper free variables are unconstrained here.
    pub depth: usize,
    /// For each fixed coordinate, whether its cell is a single point (a section).
    pub sections: Vec<bool>,
}
pub struct Outcome {
    /// Exact condition on the free variables (True/False when there are none).
    pub formula: Expr,
    /// Every free cell, for the certificate.
    pub leaves: Vec<Leaf>,
    /// For a closed statement: the point that decided it (a witness for a true Exists,
    /// a counterexample for a false ForAll).
    pub witness: Option<Point>,
    pub cells: usize,
    pub projection: Vec<Vec<Poly>>,
}

#[derive(Clone, Debug)]
struct Bound {
    expr: Expr,
}
#[derive(Clone, Debug)]
enum Desc {
    Section(Bound),
    Sector(Option<Bound>, Option<Bound>),
}
struct Node {
    desc: Desc,
    truth: Option<bool>,
    children: Vec<Node>,
    point: Point,
}
struct Child {
    desc: Desc,
    point: Option<Point>,
    pending: Option<(KPoly, nf::KRoot)>,
    signs: Vec<i32>,
    dim: usize,
}

struct Cad {
    p: Problem,
    levels: Vec<Vec<Poly>>,
    /// For each matrix atom polynomial: constant sign and factors (level, index, multiplicity).
    atoms: Vec<(Poly, i32, Vec<(usize, usize, u32)>)>,
    ec: Option<Vec<usize>>,
    cells: usize,
}

fn insert(levels: &mut [Vec<Poly>], f: Poly) -> Option<(usize, usize)> {
    let l = mpoly::level(&f)?;
    match levels[l].iter().position(|g| *g == f) {
        Some(i) => Some((l, i)),
        None => {
            levels[l].push(f);
            Some((l, levels[l].len() - 1))
        }
    }
}
/// Lazard's projection of a set of irreducible polynomials of level v.
fn project(a: &[Poly], v: usize, ec: Option<&[usize]>) -> Res<Vec<Poly>> {
    let mut out = vec![];
    let all: Vec<usize> = (0..a.len()).collect();
    let pick: &[usize] = ec.unwrap_or(&all);
    for &i in pick {
        let f = &a[i];
        out.push(f.lc(v));
        out.push(mpoly::tcoeff(f, v));
        if deg(f, v) >= 2 {
            out.push(mpoly::discriminant(f, v)?);
        }
    }
    for (x, &i) in pick.iter().enumerate() {
        let others: Vec<usize> = if ec.is_some() { all.iter().copied().filter(|j| !pick.contains(j) || pick[x + 1..].contains(j)).collect() } else { all[i + 1..].to_vec() };
        for j in others {
            if j == i {
                continue;
            }
            out.push(mpoly::resultant(&a[i], &a[j], v)?);
        }
    }
    let mut fs = vec![];
    for p in out {
        if p.is_zero() {
            return unsupported("Internal error: two projection polynomials share a factor.");
        }
        for f in mpoly::factors(&p)? {
            if !fs.contains(&f) {
                fs.push(f);
            }
        }
    }
    Ok(fs)
}

pub fn solve(p: &Problem) -> Res<Outcome> {
    match solve_with(p, true) {
        Err(e) if e.reason.starts_with("retry") => solve_with(p, false),
        r => r,
    }
}
fn solve_with(p: &Problem, use_ec: bool) -> Res<Outcome> {
    let n = p.n;
    if n == 0 {
        let t = p.matrix.eval3(&mut |q| q.as_constant().map(|c| c.num().signum())).unwrap_or(false);
        return Ok(Outcome { formula: Expr::bool(t), leaves: vec![], witness: None, cells: 1, projection: vec![] });
    }
    let mut levels: Vec<Vec<Poly>> = vec![vec![]; n];
    let mut atoms = vec![];
    let mut aps = vec![];
    p.matrix.atoms(&mut aps);
    for a in aps {
        if atoms.iter().any(|(q, _, _)| q == a) {
            continue;
        }
        let (c, fs) = quod_poly::factor(a);
        let mut idx = vec![];
        let mut sign = if c.is_neg() { -1 } else { 1 };
        for (f, m) in fs {
            let (k, g) = f.primitive();
            if k.is_neg() && m % 2 == 1 {
                sign = -sign;
            }
            if let Some((l, i)) = insert(&mut levels, mpoly::norm(&g)) {
                idx.push((l, i, m));
            }
        }
        atoms.push((a.clone(), sign, idx));
    }
    // equational constraint: an equation in the top variable that the matrix requires
    let mut ec = None;
    if use_ec {
        if let F::And(v) = &p.matrix {
            for f in v {
                if let F::A(q, Rel::Eq) = f {
                    if mpoly::level(q) == Some(n - 1) {
                        let (_, _, idx) = atoms.iter().find(|(a, _, _)| a == q).unwrap();
                        let top: Vec<usize> = idx.iter().filter(|(l, _, _)| *l == n - 1).map(|(_, i, _)| *i).collect();
                        if !top.is_empty() && levels[n - 1].len() > top.len() {
                            ec = Some(top);
                        }
                        break;
                    }
                }
            }
        }
    }
    for v in (1..n).rev() {
        spend(levels[v].len() as u64 * 64)?;
        let a = levels[v].clone();
        let e = if v == n - 1 { ec.as_deref() } else { None };
        for f in project(&a, v, e)? {
            insert(&mut levels, f);
        }
        if levels.iter().map(|l| l.len()).sum::<usize>() > 400 {
            return Err(crate::budget::Refusal {
                kind: crate::budget::Kind::Budget,
                reason: "The decomposition needs too many polynomials to finish within the limits.".into(),
                hint: Some("Statements with fewer variables or lower degrees are much cheaper.".into()),
            });
        }
    }
    set_names(&p.names);
    let mut cad = Cad { p: p.clone(), levels, atoms, ec, cells: 0 };
    let base = Point { field: Field::rationals(), coords: vec![] };
    let mut leaves = vec![];
    let mut witness = None;
    let formula = if p.free == 0 {
        let (t, w) = cad.quantified(&base, 0, &mut vec![], 0)?;
        witness = w;
        Expr::bool(t)
    } else {
        let nodes = cad.free_stack(&base, 0, &mut vec![], 0)?;
        if let Err(e) = check_cells(&nodes) {
            return unsupported(format!("Internal error: {e}."));
        }
        collect(&nodes, &mut leaves, &mut vec![]);
        let f = build(&nodes, true);
        if verify_formula(&f, &leaves, &p.names).is_ok() {
            f
        } else {
            let g = build(&nodes, false);
            if let Err(e) = verify_formula(&g, &leaves, &p.names) {
                return unsupported(format!("Internal error: the solution formula failed its own check ({e}: {g})."));
            }
            g
        }
    };
    Ok(Outcome { formula, leaves, witness, cells: cad.cells, projection: cad.levels })
}
/// Every sample point must lie in its cell: on its section, or strictly between its bounds.
fn check_cells(nodes: &[Node]) -> Result<(), String> {
    let names = VARNAMES.with(|v| v.borrow().clone());
    for n in nodes {
        let r = n.point.reals().map_err(|e| e.reason)?;
        let mut env = known_values();
        env.extend(names.iter().cloned().zip(r.iter().cloned()));
        let x = r.last().cloned().ok_or("empty point")?;
        let val = |b: &Bound| -> Result<RealAlg, String> {
            match crate::verify::eval_num(&b.expr, &env) {
                Ok(Some(v)) => Ok(v),
                Ok(None) => Err(format!("{} is undefined at a sample point", b.expr)),
                Err(e) => Err(e.reason),
            }
        };
        let ok = match &n.desc {
            Desc::Section(b) => val(b)? == x,
            Desc::Sector(lo, hi) => lo.as_ref().map_or(Ok(true), |b| val(b).map(|v| v < x))? && hi.as_ref().map_or(Ok(true), |b| val(b).map(|v| x < v))?,
        };
        if !ok {
            return Err(format!("a sample point {r:?} is outside its cell"));
        }
        check_cells(&n.children)?;
    }
    Ok(())
}
fn collect(nodes: &[Node], out: &mut Vec<Leaf>, path: &mut Vec<bool>) {
    for n in nodes {
        path.push(matches!(n.desc, Desc::Section(_)));
        if n.children.is_empty() {
            out.push(Leaf { point: n.point.clone(), truth: n.truth.unwrap_or(false), depth: path.len(), sections: path.clone() });
        } else {
            collect(&n.children, out, path);
        }
        path.pop();
    }
}

impl Cad {
    fn sign_of(&self, a: &Poly, signs: &[Vec<i32>]) -> Option<i32> {
        let (_, c, idx) = self.atoms.iter().find(|(q, _, _)| q == a)?;
        let mut s = *c;
        for &(l, i, m) in idx {
            let t = *signs.get(l)?.get(i)?;
            if t == 2 {
                return None;
            }
            if m % 2 == 1 || t == 0 {
                s *= t;
            }
        }
        Some(s)
    }
    fn truth(&self, signs: &[Vec<i32>]) -> Option<bool> {
        self.p.matrix.eval3(&mut |a| match a.as_constant() {
            Some(c) => Some(c.num().signum()),
            None => self.sign_of(a, signs),
        })
    }
    /// Cells of the cylinder over a point of level j.
    fn lift(&mut self, base: &Point, j: usize, dim: usize) -> Res<Vec<Child>> {
        let k = &base.field;
        let polys = &self.levels[j];
        let top_ec = if j == self.p.n - 1 { self.ec.clone() } else { None };
        let gs: Vec<KPoly> = polys.iter().map(|f| nf::subst(k, f, &base.coords, j)).collect();
        // roots: (value, poly index, root, multiplicity)
        let mut roots: Vec<(RealAlg, usize, nf::KRoot)> = vec![];
        for (i, g) in gs.iter().enumerate() {
            if g.is_empty() {
                if dim > 0 {
                    if top_ec.as_ref().is_some_and(|e| e.contains(&i)) {
                        return unsupported("retry without the equational constraint");
                    }
                    return unsupported("A polynomial vanishes identically along a curve here; this degenerate case is not handled yet.");
                }
                continue;
            }
            if let Some(e) = &top_ec {
                if dim > 0 && !e.contains(&i) {
                    continue;
                }
            }
            if g.len() == 1 {
                continue;
            }
            for r in nf::kp_roots(k, g)? {
                spend(32)?;
                roots.push((r.val.clone(), i, r));
            }
        }
        roots.sort_by(|a, b| a.0.cmp(&b.0));
        // group equal values
        let mut groups: Vec<Vec<(usize, nf::KRoot)>> = vec![];
        let mut vals: Vec<RealAlg> = vec![];
        for (v, i, r) in roots {
            if vals.last() == Some(&v) {
                groups.last_mut().unwrap().push((i, r));
            } else {
                vals.push(v);
                groups.push(vec![(i, r)]);
            }
        }
        // root index with multiplicity of each (poly, group)
        let mut counts = vec![0usize; polys.len()];
        let mut index: Vec<Vec<(usize, usize)>> = vec![];
        for g in &groups {
            let mut v = vec![];
            for (i, r) in g {
                v.push((*i, counts[*i] + 1));
                counts[*i] += r.mult as usize;
            }
            index.push(v);
        }
        let bound = |me: &Cad, gi: usize| -> Bound {
            if j == 0 {
                let e = crate::radical::to_expr(&vals[gi]);
                KNOWN.with(|kn| {
                    let mut kn = kn.borrow_mut();
                    if !kn.iter().any(|(x, _)| *x == e) {
                        kn.push((e.clone(), vals[gi].clone()));
                    }
                });
                return Bound { expr: e };
            }
            let (i, kk) = index[gi][0];
            Bound { expr: bound_expr(&me.levels[j][i], kk, k, &base.coords, &me.p.names, j) }
        };
        let mut out = vec![];
        let np = polys.len();
        for s in 0..=groups.len() {
            spend(np as u64 * 8)?;
            let lo = if s == 0 { None } else { Some(&vals[s - 1]) };
            let hi = vals.get(s);
            let r = sample_between(lo, hi);
            let signs: Vec<i32> = gs.iter().map(|g| k.sign(&nf::kp_eval(k, g, &r))).collect();
            let mut coords = base.coords.clone();
            coords.push(k.c(r));
            out.push(Child {
                desc: Desc::Sector((s > 0).then(|| bound(self, s - 1)), hi.map(|_| bound(self, s))),
                point: Some(Point { field: k.clone(), coords }),
                pending: None,
                signs,
                dim: dim + 1,
            });
            if s < groups.len() {
                let g = &groups[s];
                let (hi_idx, hr) = (&g[0].0, g[0].1.clone());
                let mut signs = vec![0; np];
                for (i, gp) in gs.iter().enumerate() {
                    if g.iter().any(|(m, _)| *m == i) || gp.is_empty() {
                        continue;
                    }
                    let mut rr = hr.clone();
                    signs[i] = nf::kp_sign_at(k, gp, &gs[*hi_idx], &mut rr)?;
                }
                if top_ec.is_some() && dim > 0 {
                    // signs of the non-constraint polynomials are only needed on its sections
                }
                out.push(Child { desc: Desc::Section(bound(self, s)), point: None, pending: Some((gs[*hi_idx].clone(), hr)), signs, dim });
            }
        }
        if let Some(e) = &top_ec {
            if dim > 0 {
                // off the constraint's sections the statement is false; mark unknown signs
                for c in out.iter_mut() {
                    if matches!(c.desc, Desc::Sector(..)) {
                        for (i, s) in c.signs.iter_mut().enumerate() {
                            if !e.contains(&i) {
                                *s = 2;
                            }
                        }
                    }
                }
            }
        }
        self.cells += out.len();
        Ok(out)
    }
    fn realize(&self, base: &Point, c: &mut Child) -> Res<Point> {
        if let Some(p) = &c.point {
            return Ok(p.clone());
        }
        let (_, r) = c.pending.take().expect("a section has its root");
        let (l, th, be) = nf::extend(&base.field, &r.h.clone(), &r)?;
        let mut coords: Vec<El> = base.coords.iter().map(|e| map_el(&l, e, &th)).collect();
        coords.push(be);
        let p = Point { field: l, coords };
        c.point = Some(p.clone());
        Ok(p)
    }
    fn quantified(&mut self, base: &Point, j: usize, signs: &mut Vec<Vec<i32>>, bdim: usize) -> Res<(bool, Option<Point>)> {
        if let Some(t) = self.truth(signs) {
            return Ok((t, Some(base.clone())));
        }
        if j == self.p.n {
            return unsupported("Internal error: a cell's truth value is undetermined.");
        }
        let q = self.p.quants[j - self.p.free];
        let kids = self.lift(base, j, bdim)?;
        let mut kids = kids;
        // try sectors first: their samples are rational and cheap
        let mut order: Vec<usize> = (0..kids.len()).filter(|i| i % 2 == 0).collect();
        order.extend((0..kids.len()).filter(|i| i % 2 == 1));
        for i in order {
            spend(16)?;
            signs.push(std::mem::take(&mut kids[i].signs));
            let t0 = self.truth(signs);
            let res = match t0 {
                Some(t) => {
                    let pt = self.realize_cheap(base, &mut kids[i]);
                    (t, pt)
                }
                None => {
                    let pt = self.realize(base, &mut kids[i])?;
                    self.quantified(&pt, j + 1, signs, kids[i].dim)?
                }
            };
            signs.pop();
            if (q == Q::Ex) == res.0 {
                return Ok(res);
            }
        }
        Ok((q == Q::All, None))
    }
    fn realize_cheap(&self, base: &Point, c: &mut Child) -> Option<Point> {
        if c.point.is_some() {
            return c.point.clone();
        }
        self.realize(base, c).ok()
    }
    fn free_stack(&mut self, base: &Point, j: usize, signs: &mut Vec<Vec<i32>>, dim: usize) -> Res<Vec<Node>> {
        let kids = self.lift(base, j, dim)?;
        let mut out = vec![];
        for mut c in kids {
            spend(16)?;
            let d = c.dim;
            signs.push(std::mem::take(&mut c.signs));
            let decided = self.truth(signs);
            let pt = self.realize(base, &mut c)?;
            let node = if let Some(t) = decided {
                Node { desc: c.desc, truth: Some(t), children: vec![], point: pt }
            } else if j + 1 == self.p.free {
                let (t, _) = self.quantified(&pt, j + 1, signs, d)?;
                Node { desc: c.desc, truth: Some(t), children: vec![], point: pt }
            } else {
                let ch = self.free_stack(&pt, j + 1, signs, d)?;
                Node { desc: c.desc, truth: None, children: ch, point: pt }
            };
            signs.pop();
            out.push(node);
        }
        Ok(out)
    }
}
/// An element of K = Q(theta) rewritten in L, given theta's image in L.
fn map_el(l: &Field, e: &El, theta: &El) -> El {
    let mut acc: El = vec![];
    for c in e.iter().rev() {
        acc = l.add(&l.mul(&acc, theta), &l.c(c.clone()));
    }
    acc
}
/// The k-th real root (with multiplicity) of f in variable j over the cell, as a closed form
/// when f has degree 1 or 2 there, otherwise as a Root object.
fn bound_expr(f: &Poly, k: usize, field: &Field, coords: &[El], names: &[Expr], j: usize) -> Expr {
    let mut cs = f.coeffs(j);
    // the degree at this point (leading coefficients may vanish here)
    while cs.len() > 1 && field.sign(&eval_coeff(cs.last().unwrap(), field, coords)) == 0 {
        cs.pop();
    }
    let d = cs.len() - 1;
    let lcs = field.sign(&eval_coeff(&cs[d], field, coords));
    let e = |p: &Poly| poly_expr(p, names);
    if d == 1 {
        return ex::div(&ex::neg(&e(&cs[0])), &e(&cs[1]));
    }
    if d == 2 {
        let (a, b, c) = (&cs[2], &cs[1], &cs[0]);
        let disc = b.mul(b).sub(&a.mul(c).scale(&Rat::from(4)));
        let cont = disc.content();
        let dprim = disc.scale(&cont.recip());
        // pull the square part of the content out of the root
        let (out, inside) = square_split(&cont);
        // cancel a common rational factor of -b, the root and 2a
        let g = rat_gcd(&rat_gcd(&b.content(), &out), &(&a.content() * &Rat::from(2)));
        let g = if g.is_zero() { Rat::one() } else { g };
        let (b2, a2, out2) = (b.scale(&g.recip()), a.scale(&(&Rat::from(2) / &g)), &out / &g);
        let sq = ex::mul(vec![ex::num(out2), ex::sqrt(&e(&dprim.scale(&inside)))]);
        let minus = (k == 1) == (lcs > 0);
        let num = ex::add(vec![ex::neg(&e(&b2)), if minus { ex::neg(&sq) } else { sq }]);
        return ex::div(&num, &e(&a2));
    }
    let mut nm = names.to_vec();
    nm[j] = ex::call("Slot", vec![ex::int(1)]);
    ex::call("Root", vec![ex::call("Function", vec![poly_expr(f, &nm)]), ex::int(k as i64)])
}
/// c = out^2 * inside with inside a squarefree integer (for a rational c >= 0, up to small factors).
fn square_split(c: &Rat) -> (Rat, Rat) {
    let small = |n: &quod_num::Int| -> (quod_num::Int, quod_num::Int) {
        let (mut o, mut i, mut m) = (quod_num::Int::from(1), quod_num::Int::from(1), n.clone());
        let mut p = 2u64;
        while p < 1000 && m > quod_num::Int::from(1) {
            let pp = quod_num::Int::from(p * p);
            while (&m % &pp).is_zero() {
                m = &m / &pp;
                o = &o * &quod_num::Int::from(p);
            }
            if (&m % &quod_num::Int::from(p)).is_zero() {
                m = &m / &quod_num::Int::from(p);
                i = &i * &quod_num::Int::from(p);
            }
            p += 1;
        }
        let r = m.root(2);
        if &r * &r == m { (&o * &r, i) } else { (o, &i * &m) }
    };
    let (on, inn) = small(&c.num().abs());
    let (od, ind) = small(c.den());
    // sqrt(n/d) = on/od * sqrt(inn/ind) = on/(od*ind) * sqrt(inn*ind)
    (&Rat::from(on) / &Rat::from(&od * &ind), Rat::from(&inn * &ind))
}
fn rat_gcd(a: &Rat, b: &Rat) -> Rat {
    if a.is_zero() {
        return b.abs();
    }
    if b.is_zero() {
        return a.abs();
    }
    let n = a.num().abs().gcd(&b.num().abs());
    let d = a.den() / &a.den().gcd(b.den()) * b.den();
    &Rat::from(n) / &Rat::from(d)
}
fn eval_coeff(p: &Poly, field: &Field, coords: &[El]) -> El {
    let v = coords.len();
    let g = nf::subst(field, p, coords, v);
    g.first().cloned().unwrap_or_default()
}

/// The condition on one variable for a run of consecutive cells.
fn range(x: &Expr, first: &Desc, last: &Desc) -> Expr {
    let lo = match first {
        Desc::Section(b) => Some((b.expr.clone(), true)),
        Desc::Sector(l, _) => l.as_ref().map(|b| (b.expr.clone(), false)),
    };
    let hi = match last {
        Desc::Section(b) => Some((b.expr.clone(), true)),
        Desc::Sector(_, h) => h.as_ref().map(|b| (b.expr.clone(), false)),
    };
    if let (Desc::Section(a), true) = (first, std::ptr::eq(first, last)) {
        return ex::call("Equal", vec![x.clone(), a.expr.clone()]);
    }
    let lt = |c: bool| if c { "LessEqual" } else { "Less" };
    match (lo, hi) {
        (None, None) => Expr::bool(true),
        (Some((a, c)), None) => ex::call(if c { "GreaterEqual" } else { "Greater" }, vec![x.clone(), a]),
        (None, Some((b, c))) => ex::call(lt(c), vec![x.clone(), b]),
        (Some((a, ca)), Some((b, cb))) if ca == cb => ex::call(lt(ca), vec![a, x.clone(), b]),
        (Some((a, ca)), Some((b, cb))) => ex::and(vec![ex::call(lt(ca), vec![a, x.clone()]), ex::call(lt(cb), vec![x.clone(), b])]),
    }
}
fn sub_formula(n: &Node, merge: bool) -> Expr {
    match n.truth {
        Some(t) => Expr::bool(t),
        None => build(&n.children, merge),
    }
}
/// Solution formula for a stack: runs of cells with the same description of what is above them.
fn build(nodes: &[Node], merge: bool) -> Expr {
    let Some(first) = nodes.first() else { return Expr::bool(false) };
    let x = var_of(first);
    let subs: Vec<Expr> = nodes.iter().map(|n| sub_formula(n, merge)).collect();
    let sec = |i: usize| matches!(nodes[i].desc, Desc::Section(_));
    let mut runs: Vec<(usize, usize, Expr)> = vec![];
    let mut cur: Option<(usize, usize, Expr)> = None;
    for i in 0..nodes.len() {
        let s = &subs[i];
        let close = |cur: &mut Option<(usize, usize, Expr)>, runs: &mut Vec<(usize, usize, Expr)>| {
            if let Some(r) = cur.take() {
                runs.push(r);
            }
        };
        if let Some((_, e, cs)) = cur.as_mut() {
            if s == cs {
                *e = i;
                continue;
            }
            if merge && sec(i) && !s.is_sym("False") && !cs.is_sym("True") && agrees(cs, &nodes[i]) {
                *e = i;
                continue;
            }
        }
        if s.is_sym("False") {
            close(&mut cur, &mut runs);
            continue;
        }
        close(&mut cur, &mut runs);
        if merge && sec(i) && i + 1 < nodes.len() && !subs[i + 1].is_sym("False") && !subs[i + 1].is_sym("True") && subs[i + 1] != *s && agrees(&subs[i + 1], &nodes[i]) {
            cur = Some((i, i, subs[i + 1].clone()));
        } else {
            cur = Some((i, i, s.clone()));
        }
    }
    if let Some(r) = cur {
        runs.push(r);
    }
    // everything except one point: x != r (or x != r || x == r && S)
    if runs.len() >= 2 && runs[0].0 == 0 && runs.last().unwrap().1 == nodes.len() - 1 && runs[0].2.is_sym("True") && runs.last().unwrap().2.is_sym("True") {
        let gap: Vec<&(usize, usize, Expr)> = runs.iter().collect();
        let holes: usize = gap.windows(2).map(|w| w[1].0 - w[0].1 - 1).sum();
        let mids_ok = runs[1..runs.len() - 1].iter().all(|r| r.0 == r.1 && matches!(nodes[r.0].desc, Desc::Section(_)));
        if mids_ok && runs.len() == 2 && holes == 1 {
            if let Desc::Section(b) = &nodes[runs[0].1 + 1].desc {
                return ex::call("Unequal", vec![x.clone(), b.expr.clone()]);
            }
        }
    }
    if runs.len() == 3 && runs[0].0 == 0 && runs[2].1 == nodes.len() - 1 && runs[0].2 == runs[2].2 && runs[1].0 == runs[1].1 && runs[0].1 + 1 == runs[1].0 && runs[1].1 + 1 == runs[2].0 {
        if let Desc::Section(b) = &nodes[runs[1].0].desc {
            return ex::or(vec![
                ex::and(vec![ex::call("Unequal", vec![x.clone(), b.expr.clone()]), runs[0].2.clone()]),
                ex::and(vec![ex::call("Equal", vec![x.clone(), b.expr.clone()]), runs[1].2.clone()]),
            ]);
        }
    }
    let pieces: Vec<Expr> = runs.into_iter().map(|(i, j, s)| ex::and(vec![range(&x, &nodes[i].desc, &nodes[j].desc), s])).collect();
    ex::or(pieces)
}
fn var_of(n: &Node) -> Expr {
    VARNAMES.with(|v| v.borrow()[n.point.coords.len() - 1].clone())
}
thread_local! {
    /// Exact values of closed forms of the first variable's cut points (their trigonometric
    /// forms cannot be evaluated by exact arithmetic).
    static KNOWN: std::cell::RefCell<Vec<(Expr, RealAlg)>> = const { std::cell::RefCell::new(vec![]) };
    static VARNAMES: std::cell::RefCell<Vec<Expr>> = const { std::cell::RefCell::new(vec![]) };
}
/// Does formula s give the right truth at every leaf below a section node?
fn agrees(s: &Expr, n: &Node) -> bool {
    let mut leaves = vec![];
    if n.children.is_empty() || n.children.iter().any(|c| !c.children.is_empty()) {
        return false;
    }
    collect(&n.children, &mut leaves, &mut vec![]);
    let names = VARNAMES.with(|v| v.borrow().clone());
    // every finite bound of s at this point must be one of the section values of the stack
    let Ok(pt) = n.point.reals() else { return false };
    let mut env: Vec<(Expr, RealAlg)> = known_values();
    env.extend(names.iter().cloned().zip(pt.iter().cloned()));
    let mut vals = vec![];
    for c in &n.children {
        if matches!(c.desc, Desc::Section(_)) {
            if let Ok(r) = c.point.reals() {
                if let Some(v) = r.last() {
                    vals.push(v.clone());
                }
            }
        }
    }
    let mut ok = true;
    s.any(&mut |t| {
        if let Some(a) = t.args_of("Less").or(t.args_of("LessEqual")).or(t.args_of("Greater")).or(t.args_of("GreaterEqual")).or(t.args_of("Equal")) {
            for b in a {
                if b.variables().iter().any(|v| *v == names[pt.len()]) {
                    continue;
                }
                match crate::verify::eval_num(b, &env) {
                    Ok(Some(v)) => {
                        if !vals.contains(&v) {
                            ok = false;
                        }
                    }
                    _ => ok = false,
                }
            }
        }
        false
    });
    if !ok {
        return false;
    }
    for l in &leaves {
        let Ok(r) = l.point.reals() else { return false };
        env = known_values();
        env.extend(names.iter().cloned().zip(r.iter().cloned()));
        match crate::verify::eval_bool_mode(s, &env, true) {
            Ok(Some(t)) if t == l.truth => {}
            _ => return false,
        }
    }
    true
}
/// Check a solution formula against the truth of every leaf cell.
pub fn verify_formula(f: &Expr, leaves: &[Leaf], names: &[Expr]) -> Result<(), String> {
    for l in leaves {
        let r = l.point.reals().map_err(|e| e.reason)?;
        let mut env: Vec<(Expr, RealAlg)> = known_values();
        env.extend(names.iter().cloned().zip(r.iter().cloned()));
        // deeper free variables are unconstrained in a decided cell: try a value for them
        for v in names.iter().skip(r.len()) {
            env.push((v.clone(), RealAlg::int(0)));
        }
        match crate::verify::eval_bool_mode(f, &env, true) {
            Ok(Some(t)) if t == l.truth => {}
            Ok(Some(_)) if r.len() < l.depth => {}
            Ok(t) => return Err(format!("At {:?} the formula gives {:?} but the cell is {}", r, t, l.truth)),
            Err(e) => return Err(e.reason),
        }
    }
    Ok(())
}
pub fn set_names(names: &[Expr]) {
    VARNAMES.with(|v| *v.borrow_mut() = names.to_vec());
    KNOWN.with(|k| k.borrow_mut().clear());
}
/// Closed forms of cut points with their exact values, for evaluating solution formulas.
pub fn known_values() -> Vec<(Expr, RealAlg)> {
    KNOWN.with(|k| k.borrow().clone())
}
