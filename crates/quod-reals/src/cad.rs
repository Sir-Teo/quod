//! Cylindrical algebraic decomposition (Collins 1975) with Lazard's projection and lifting
//! (Lazard 1994; proved by McCallum, Parusinski & Paunescu 2019), a reduced projection for an
//! equational constraint (McCallum 1999; Nair, Davenport & Sankaran 2020), partial lifting
//! with early truth evaluation (Collins & Hong 1991), and solution formulas read off the cells.
use crate::budget::{spend, unsupported, Res};
use crate::ex;
use crate::formula::{poly_expr, Rel, F, Q};
use crate::mpoly::{self, deg};
use crate::nf::{self, El, Field, KPoly, KRoot};
use crate::ralg::RealAlg;
use crate::univ::sample_between;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::Poly;
use std::rc::Rc;

/// A quantified statement in prenex form. Variables 0..consts.len() are closed algebraic
/// numbers with known values, the next ones up to `free` are free, and the rest are bound by
/// `quants` in order; the matrix is quantifier-free.
#[derive(Clone, Debug)]
pub struct Problem {
    pub n: usize,
    pub consts: Vec<RealAlg>,
    pub free: usize,
    pub quants: Vec<Q>,
    pub matrix: F,
    pub names: Vec<Expr>,
}
impl Problem {
    /// Names of the variables proper (without the closed numbers).
    pub fn vars(&self) -> &[Expr] {
        &self.names[self.consts.len()..]
    }
    /// Number of free variables.
    pub fn nfree(&self) -> usize {
        self.free - self.consts.len()
    }
}
/// A sample point: exact values, and the same coordinates in one number field. The last
/// coordinate joins the field only when something is built over the point.
#[derive(Clone)]
struct Point {
    field: Rc<Field>,
    coords: Vec<El>,
    /// Values of the variables proper.
    reals: Vec<RealAlg>,
    last: Option<(Rc<KPoly>, KRoot)>,
}
impl Point {
    fn open(&mut self) -> Res<()> {
        if let Some((h, r)) = self.last.take() {
            let (l, th, be) = nf::extend(&self.field, &h, &r)?;
            self.coords = self.coords.iter().map(|e| map_el(&l, e, &th)).collect();
            self.coords.push(be);
            self.field = l;
        }
        Ok(())
    }
}
/// One cell of the free variables with its truth value.
#[derive(Clone)]
pub struct Leaf {
    /// A sample point of the cell (the first `vals.len()` free variables; the truth does not
    /// depend on the others).
    pub vals: Vec<RealAlg>,
    pub truth: bool,
    /// For each of these coordinates, whether its cell is a single point (a section).
    pub sections: Vec<bool>,
}
pub struct Outcome {
    /// Exact condition on the free variables (True/False when there are none).
    pub formula: Expr,
    /// Every free cell, for the certificate.
    pub leaves: Vec<Leaf>,
    /// For a closed statement: values of the first bound variables that decided it (a witness
    /// for a true Exists, a counterexample for a false ForAll).
    pub witness: Option<Vec<RealAlg>>,
    pub cells: usize,
    /// Polynomials in the first variable alone (when no closed numbers occur) that cut its line.
    pub first: Vec<Poly>,
    /// Closed forms in the formula with their exact values.
    pub known: Vec<(Expr, RealAlg)>,
}

/// A cell of one variable over a point below; each end is an expression in the lower variables.
#[derive(Clone, Debug)]
enum Desc {
    Section(Expr),
    Sector(Option<Expr>, Option<Expr>),
}
struct Node {
    desc: Desc,
    truth: Option<bool>,
    children: Vec<Node>,
    vals: Vec<RealAlg>,
}
/// The cylinder over a point: the polynomials there, and the values where they vanish.
struct Stack {
    gs: Vec<KPoly>,
    /// Polynomials that vanish identically over the base point.
    null: Vec<bool>,
    vals: Vec<RealAlg>,
    /// The polynomials vanishing at each value, with the index of the root (counted with
    /// multiplicity).
    at: Vec<Vec<(usize, usize, KRoot)>>,
    /// The equational constraint in force here.
    ec: Option<Vec<usize>>,
}

/// An atom's polynomial, its constant sign, and its factors (level, index, multiplicity).
type AtomInfo = (Poly, i32, Vec<(usize, usize, u32)>);
struct Cad {
    p: Problem,
    levels: Vec<Vec<Poly>>,
    atoms: Vec<AtomInfo>,
    ec: Option<Vec<usize>>,
    cells: usize,
    known: Vec<(Expr, RealAlg)>,
}
/// Stands for a boundary that no formula describes.
const NO_FORMULA: &str = "\u{1}boundary";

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
/// `Err((i, j))` when two of them share a factor after all.
fn project(a: &[Poly], v: usize, ec: Option<&[usize]>) -> Res<Result<Vec<Poly>, (usize, usize)>> {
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
            let r = mpoly::resultant(&a[i], &a[j], v)?;
            if r.is_zero() {
                return Ok(Err((i, j)));
            }
            out.push(r);
        }
    }
    let mut fs = vec![];
    for p in out {
        for (f, _) in mpoly::factor(&p)?.1 {
            if !fs.contains(&f) {
                fs.push(f);
            }
        }
    }
    Ok(Ok(fs))
}
/// Factoring leaves large polynomials unsplit; when two of one level turn out to share a
/// factor, split both by it so that the set is pairwise coprime again.
fn split_common(level: &mut Vec<Poly>, l: usize, atoms: &mut [AtomInfo], i: usize, j: usize) {
    let g = mpoly::norm(&level[i].gcd(&level[j]));
    let rest = |f: &Poly| Some(mpoly::norm(&f.div_exact(&g).expect("a common divisor"))).filter(|q| q.as_constant().is_none());
    let (hi, hj) = (rest(&level[i]), rest(&level[j]));
    let keep_j = hj.is_some();
    let extra = hi.map(|h| match hj.clone() {
        Some(_) => (level.len(), h),
        None => (j, h),
    });
    level[i] = g.clone();
    if let Some(h) = hj {
        level[j] = h;
    }
    if let Some((k, h)) = &extra {
        if *k == level.len() {
            level.push(h.clone());
        } else {
            level[*k] = h.clone();
        }
    }
    for (_, _, idx) in atoms.iter_mut() {
        *idx = idx
            .iter()
            .flat_map(|&(m, x, e)| {
                if (m, x) == (l, i) {
                    [Some((l, i, e)), extra.as_ref().map(|(k, _)| (l, *k, e))]
                } else if (m, x) == (l, j) {
                    [Some((l, i, e)), keep_j.then_some((l, j, e))]
                } else {
                    [Some((m, x, e)), None]
                }
            })
            .flatten()
            .collect();
    }
}

/// Factors (at the top level) whose product must vanish wherever the matrix holds.
fn equational(f: &F, top: usize, atoms: &[AtomInfo]) -> Option<Vec<usize>> {
    match f {
        F::A(q, Rel::Eq) if mpoly::level(q) == Some(top) => {
            let (_, _, idx) = atoms.iter().find(|(a, _, _)| a == q)?;
            // a factor of lower level could vanish instead
            let mut e: Vec<usize> = idx.iter().map(|(l, i, _)| (*l == top).then_some(*i)).collect::<Option<_>>()?;
            e.sort();
            e.dedup();
            Some(e)
        }
        F::And(v) => v.iter().filter_map(|g| equational(g, top, atoms)).min_by_key(|e| e.len()),
        F::Or(v) => {
            let mut out: Vec<usize> = vec![];
            for g in v {
                for i in equational(g, top, atoms)? {
                    if !out.contains(&i) {
                        out.push(i);
                    }
                }
            }
            Some(out)
        }
        _ => None,
    }
}
const RETRY: &str = "retry without the equational constraint";
pub fn solve(p: &Problem) -> Res<Outcome> {
    match solve_with(p, true) {
        Err(e) if e.reason == RETRY => solve_with(p, false),
        r => r,
    }
}
fn solve_with(p: &Problem, use_ec: bool) -> Res<Outcome> {
    let (n, c) = (p.n, p.consts.len());
    if n == c {
        let t = p.matrix.eval3(&mut |q| q.as_constant().map(|c| c.num().signum())).unwrap_or(false);
        return Ok(Outcome { formula: Expr::bool(t), leaves: vec![], witness: None, cells: 1, first: vec![], known: vec![] });
    }
    let mut levels: Vec<Vec<Poly>> = vec![vec![]; n];
    let mut atoms: Vec<AtomInfo> = vec![];
    let mut aps = vec![];
    p.matrix.atoms(&mut aps);
    for a in aps {
        if atoms.iter().any(|(q, _, _)| q == a) {
            continue;
        }
        let (sign, fs) = mpoly::factor(a)?;
        let mut idx = vec![];
        for (f, m) in fs {
            if let Some((l, i)) = insert(&mut levels, f) {
                idx.push((l, i, m));
            }
        }
        atoms.push((a.clone(), sign, idx));
    }
    let pick_ec = |levels: &[Vec<Poly>], atoms: &[AtomInfo]| if use_ec { equational(&p.matrix, n - 1, atoms).filter(|e| levels[n - 1].len() > e.len()) } else { None };
    let mut ec = pick_ec(&levels, &atoms);
    for v in (c + 1..n).rev() {
        spend(levels[v].len() as u64 * 64)?;
        let new = loop {
            let e = if v == n - 1 { ec.as_deref() } else { None };
            match project(&levels[v], v, e)? {
                Ok(new) => break new,
                Err((i, j)) => split_common(&mut levels[v], v, &mut atoms, i, j),
            }
            ec = pick_ec(&levels, &atoms);
        };
        for f in new {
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
    let (field, coords) = nf::field_of(&p.consts)?;
    // signs of the factors that involve only the closed numbers
    let mut signs: Vec<Vec<i32>> = (0..c).map(|l| levels[l].iter().map(|f| field.sign(&nf::subst_all(&field, f, &coords))).collect()).collect();
    let base = Point { field, coords, reals: vec![], last: None };
    let known = p.names[..c].iter().cloned().zip(p.consts.iter().cloned()).collect();
    let mut cad = Cad { p: p.clone(), levels, atoms, ec, cells: 0, known };
    let mut leaves = vec![];
    let mut witness = None;
    let formula = if p.nfree() == 0 {
        let (t, w) = cad.quantified(&base, c, &mut signs, 0)?;
        witness = w;
        Expr::bool(t)
    } else {
        let nodes = cad.free_stack(&base, c, &mut signs, 0)?;
        collect(&nodes, &mut leaves, &mut vec![]);
        let cx = Ctx { names: p.vars().to_vec(), known: cad.known.clone() };
        cx.check_cells(&nodes)?;
        let f = cx.build(&nodes, true, true, &[])?;
        let f = if cx.verify_formula(&f, &leaves).is_ok() { f } else { cx.build(&nodes, false, true, &[])? };
        if f.contains(&Expr::sym(NO_FORMULA)) {
            return unsupported("The pieces of the solution are known, but one of their boundaries has no formula of the kinds handled here.");
        }
        if let Err(e) = cx.verify_formula(&f, &leaves) {
            return unsupported(format!("Internal error: the solution formula failed its own check ({e}: {f})."));
        }
        f
    };
    let first = if c == 0 { std::mem::take(&mut cad.levels[0]) } else { vec![] };
    Ok(Outcome { formula, leaves, witness, cells: cad.cells, first, known: cad.known })
}
fn collect(nodes: &[Node], out: &mut Vec<Leaf>, path: &mut Vec<bool>) {
    for n in nodes {
        path.push(matches!(n.desc, Desc::Section(_)));
        if n.children.is_empty() {
            out.push(Leaf { vals: n.vals.clone(), truth: n.truth.unwrap_or(false), sections: path.clone() });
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
        let mut unknown = false;
        for &(l, i, m) in idx {
            match signs.get(l).and_then(|v| v.get(i)) {
                Some(0) => return Some(0),
                Some(1) => {}
                Some(-1) => s *= if m % 2 == 1 { -1 } else { 1 },
                _ => unknown = true,
            }
        }
        (!unknown).then_some(s)
    }
    fn truth(&self, signs: &[Vec<i32>]) -> Option<bool> {
        self.p.matrix.eval3(&mut |a| match a.as_constant() {
            Some(c) => Some(c.num().signum()),
            None => self.sign_of(a, signs),
        })
    }
    /// The cylinder over a point of level j; `dim` is the dimension of the point's cell.
    fn lift(&mut self, base: &Point, j: usize, dim: usize) -> Res<Stack> {
        let k = &base.field;
        let polys = &self.levels[j];
        let mut gs: Vec<KPoly> = vec![];
        for f in polys {
            spend(f.len() as u64 * (k.deg() * k.deg()) as u64 * 4)?;
            gs.push(nf::subst(k, f, &base.coords, j));
        }
        let null: Vec<bool> = gs.iter().map(|g| g.is_empty()).collect();
        let mut ec = if j == self.p.n - 1 { self.ec.clone() } else { None };
        if ec.as_ref().is_some_and(|e| e.iter().any(|&i| null[i])) {
            if dim > 0 {
                return unsupported(RETRY);
            }
            ec = None;
        }
        let mut roots: Vec<(usize, KRoot)> = vec![];
        for (i, g) in gs.iter().enumerate() {
            if ec.as_ref().is_some_and(|e| !e.contains(&i)) {
                continue;
            }
            let lz;
            let g = if null[i] {
                if dim == 0 {
                    continue;
                }
                lz = nf::lazard_subst(k, &polys[i], &base.coords, j)?;
                &lz
            } else {
                g
            };
            if g.len() > 1 {
                roots.extend(nf::kp_roots(k, g)?.into_iter().map(|r| (i, r)));
            }
        }
        roots.sort_by(|a, b| a.1.val.cmp(&b.1.val));
        let mut counts = vec![0usize; polys.len()];
        let (mut vals, mut at): (Vec<RealAlg>, Vec<Vec<(usize, usize, KRoot)>>) = (vec![], vec![]);
        for (i, r) in roots {
            if vals.last() != Some(&r.val) {
                vals.push(r.val.clone());
                at.push(vec![]);
            }
            let mult = r.mult as usize;
            at.last_mut().unwrap().push((i, counts[i] + 1, r));
            counts[i] += mult;
        }
        self.cells += 2 * vals.len() + 1;
        spend(64 + vals.len() as u64 * 64)?;
        Ok(Stack { gs, null, vals, at, ec })
    }
    /// The s-th cell of a stack (even: the sector below value s/2; odd: a section), with the
    /// sign of every polynomial there (2 where it does not matter).
    fn cell(&self, base: &Point, st: &Stack, s: usize) -> Res<(Vec<i32>, Point)> {
        let k = &base.field;
        spend(st.gs.len() as u64 * 8)?;
        let mut p = base.clone();
        if s % 2 == 0 {
            let g = s / 2;
            let r = sample_between(if g > 0 { st.vals.get(g - 1) } else { None }, st.vals.get(g));
            let signs = st.gs.iter().enumerate().map(|(i, g)| if st.ec.as_ref().is_some_and(|e| !e.contains(&i)) { 2 } else { k.sign(&nf::kp_eval(k, g, &r)) }).collect();
            p.coords.push(k.c(r.clone()));
            p.reals.push(RealAlg::rat(r));
            return Ok((signs, p));
        }
        let here = &st.at[s / 2];
        // work with a root of a polynomial that is itself there (not of Lazard's evaluation)
        let mut root = here[0].2.clone();
        let hg = root.h.clone();
        let mut signs = vec![0; st.gs.len()];
        for (i, g) in st.gs.iter().enumerate() {
            if !st.null[i] && !here.iter().any(|(m, _, _)| *m == i) {
                signs[i] = nf::kp_sign_at(k, g, &hg, &mut root)?;
            }
        }
        p.reals.push(root.val.clone());
        match root.val.as_rat() {
            Some(r) => p.coords.push(k.c(r.clone())),
            None => p.last = Some((hg, root)),
        }
        Ok((signs, p))
    }
    /// An expression for the g-th value of the stack in terms of the variables below.
    fn bound(&mut self, base: &Point, st: &Stack, g: usize, j: usize, dim: usize) -> Expr {
        let v = &st.vals[g];
        let at = st.at[g].iter().filter(|(i, _, _)| !st.null[*i]).min_by_key(|(i, _, _)| (deg(&self.levels[j][*i], j), self.levels[j][*i].len()));
        let general = at.map(|(i, k, _)| bound_expr(&self.levels[j][*i], *k, &base.field, &base.coords, &self.p.names, j));
        if dim > 0 {
            return general.unwrap_or_else(|| Expr::sym(NO_FORMULA));
        }
        // over a single point the value itself is a number: show it unless its closed form is
        // longer than the general formula
        let first = base.reals.is_empty();
        let closed = if first { Some(crate::radical::to_expr(v)) } else if v.degree() <= 8 { crate::radical::closed_form(v).map(|c| c.0) } else { None };
        match (closed, general) {
            (Some(e), g) if first || v.degree() <= 2 || g.as_ref().is_none_or(|g| e.leaves() <= g.leaves()) => {
                if v.as_rat().is_none() && !self.known.iter().any(|(x, _)| *x == e) {
                    self.known.push((e.clone(), v.clone()));
                }
                e
            }
            (_, Some(g)) => g,
            _ => Expr::sym(NO_FORMULA),
        }
    }
    fn quantified(&mut self, base: &Point, j: usize, signs: &mut Vec<Vec<i32>>, dim: usize) -> Res<(bool, Option<Vec<RealAlg>>)> {
        if let Some(t) = self.truth(signs) {
            return Ok((t, Some(base.reals.clone())));
        }
        if j == self.p.n {
            return unsupported("Internal error: a cell's truth value is undetermined.");
        }
        let q = self.p.quants[j - self.p.free];
        let mut base = base.clone();
        base.open()?;
        let st = self.lift(&base, j, dim)?;
        let n = 2 * st.vals.len() + 1;
        // try sectors first: their samples are rational and cheap
        for i in (0..n).step_by(2).chain((1..n).step_by(2)) {
            let (s, pt) = self.cell(&base, &st, i)?;
            signs.push(s);
            let res = self.quantified(&pt, j + 1, signs, dim + (i % 2 == 0) as usize)?;
            signs.pop();
            if (q == Q::Ex) == res.0 {
                return Ok((res.0, Some(res.1.unwrap_or(pt.reals))));
            }
        }
        Ok((q == Q::All, None))
    }
    fn free_stack(&mut self, base: &Point, j: usize, signs: &mut Vec<Vec<i32>>, dim: usize) -> Res<Vec<Node>> {
        let mut base = base.clone();
        base.open()?;
        let st = self.lift(&base, j, dim)?;
        let ends: Vec<Expr> = (0..st.vals.len()).map(|g| self.bound(&base, &st, g, j, dim)).collect();
        let mut out = vec![];
        for i in 0..2 * st.vals.len() + 1 {
            let (s, pt) = self.cell(&base, &st, i)?;
            let d = dim + (i % 2 == 0) as usize;
            signs.push(s);
            let (mut truth, mut children) = (self.truth(signs), vec![]);
            if truth.is_none() {
                if j + 1 == self.p.free {
                    truth = Some(self.quantified(&pt, j + 1, signs, d)?.0);
                } else {
                    children = self.free_stack(&pt, j + 1, signs, d)?;
                }
            }
            signs.pop();
            let desc = if i % 2 == 1 { Desc::Section(ends[i / 2].clone()) } else { Desc::Sector((i > 0).then(|| ends[i / 2 - 1].clone()), ends.get(i / 2).cloned()) };
            out.push(Node { desc, truth, children, vals: pt.reals });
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
/// when f has degree 1 or 2 or two terms there, otherwise as a Root object.
fn bound_expr(f: &Poly, k: usize, field: &Field, coords: &[El], names: &[Expr], j: usize) -> Expr {
    let mut cs = f.coeffs(j);
    let lead = |c: &Poly| field.sign(&nf::subst_all(field, c, coords));
    // the degree at this point (leading coefficients may vanish here)
    while cs.len() > 1 && lead(cs.last().unwrap()) == 0 {
        cs.pop();
    }
    let d = cs.len() - 1;
    let mut up = lead(&cs[d]) > 0;
    // write the denominator with a positive leading coefficient
    if cs[d].lead().is_some_and(|(_, c)| c.is_neg()) {
        cs = cs.iter().map(|c| c.neg()).collect();
        up = !up;
    }
    let e = |p: &Poly| poly_expr(p, names);
    let ratio = |n: &Poly, d: &Poly| -> Expr {
        match d.as_constant() {
            Some(c) => e(&n.scale(&c.recip())),
            None => {
                let g = n.gcd(d);
                let (n, d) = (n.div_exact(&g).unwrap(), d.div_exact(&g).unwrap());
                let c = d.primitive().0;
                ex::div(&e(&n.scale(&c.recip())), &e(&d.scale(&c.recip())))
            }
        }
    };
    if d == 1 {
        return ratio(&cs[0].neg(), &cs[1]);
    }
    if cs[1..d].iter().all(|c| c.is_zero()) {
        // a y^d + c == 0
        let r = |n: &Poly, m: &Poly| -> Expr {
            let u = ratio(n, m);
            if d % 2 == 0 {
                if d == 2 {
                    if let Some(p) = cs[d].as_constant().map(|c| n.scale(&c.abs().recip())) {
                        let (o, i) = square_split(&p.content());
                        return ex::mul(vec![ex::num(o), ex::sqrt(&e(&p.scale(&(&i / &p.content()))))]);
                    }
                    return ex::sqrt(&u);
                }
                ex::pow(&u, ex::num(Rat::frac(1, d as i64)))
            } else if d == 3 {
                ex::call("CubeRoot", vec![u])
            } else {
                ex::call("Surd", vec![u, ex::int(d as i64)])
            }
        };
        let v = r(&cs[0].neg(), &cs[d]);
        return if d % 2 == 0 && k == 1 { ex::neg(&v) } else { v };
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
        let (b2, a2, out2) = (b.scale(&g.recip()), a.scale(&(&Rat::from(2) / &g)), &out / &g);
        let sq = ex::mul(vec![ex::num(out2), ex::sqrt(&e(&dprim.scale(&inside)))]);
        let minus = (k == 1) == up;
        let num = ex::add(vec![e(&b2.neg()), if minus { ex::neg(&sq) } else { sq }]);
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

/// The condition on one variable for a run of consecutive cells.
fn range(x: &Expr, first: &Desc, last: &Desc) -> Expr {
    if let (Desc::Section(a), true) = (first, std::ptr::eq(first, last)) {
        return ex::call("Equal", vec![x.clone(), a.clone()]);
    }
    let lo = match first {
        Desc::Section(b) => Some((b.clone(), true)),
        Desc::Sector(l, _) => l.clone().map(|b| (b, false)),
    };
    let hi = match last {
        Desc::Section(b) => Some((b.clone(), true)),
        Desc::Sector(_, h) => h.clone().map(|b| (b, false)),
    };
    let lt = |c: bool| if c { "LessEqual" } else { "Less" };
    match (lo, hi) {
        (None, None) => Expr::bool(true),
        (Some((a, c)), None) => ex::call(if c { "GreaterEqual" } else { "Greater" }, vec![x.clone(), a]),
        (None, Some((b, c))) => ex::call(lt(c), vec![x.clone(), b]),
        (Some((a, ca)), Some((b, cb))) if ca == cb => ex::call(lt(ca), vec![a, x.clone(), b]),
        (Some((a, ca)), Some((b, cb))) => ex::and(vec![ex::call(lt(ca), vec![a, x.clone()]), ex::call(lt(cb), vec![x.clone(), b])]),
    }
}
/// A coordinate of a cell: a section as a function of the earlier ones, or else the sign it
/// keeps on the cell (0 when that is not fixed).
type Coord = (Expr, Result<Expr, i32>);
/// What is needed to evaluate solution formulas at sample points.
struct Ctx {
    names: Vec<Expr>,
    known: Vec<(Expr, RealAlg)>,
}
impl Ctx {
    fn env(&self, vals: &[RealAlg]) -> Vec<(Expr, RealAlg)> {
        self.known.iter().cloned().chain(self.names.iter().cloned().zip(vals.iter().cloned())).collect()
    }
    /// Every sample point must lie in its cell: on its section, or strictly between its ends.
    fn check_cells(&self, nodes: &[Node]) -> Res<()> {
        let gap = Expr::sym(NO_FORMULA);
        for n in nodes {
            let env = self.env(&n.vals);
            let x = n.vals.last().unwrap();
            let is = |b: &Expr, ok: &dyn Fn(&RealAlg) -> bool| -> Res<bool> { Ok(*b == gap || crate::verify::eval_num(b, &env)?.is_some_and(|v| ok(&v))) };
            let ok = match &n.desc {
                Desc::Section(b) => is(b, &|v| v == x)?,
                Desc::Sector(lo, hi) => lo.as_ref().map_or(Ok(true), |b| is(b, &|v| v < x))? && hi.as_ref().map_or(Ok(true), |b| is(b, &|v| x < v))?,
            };
            if !ok {
                return unsupported(format!("Internal error: a sample point {:?} is outside its cell.", n.vals));
            }
            self.check_cells(&n.children)?;
        }
        Ok(())
    }
    /// Solution formula for a stack: runs of cells with the same description of what is above
    /// them. With `merge`, a cell joins a neighbour whose description also fits it.
    /// `point` says the cells below these are single points; `subs` gives the coordinates below
    /// that are sections, as functions of the others.
    fn build(&self, nodes: &[Node], merge: bool, point: bool, subs: &[Coord]) -> Res<Expr> {
        let Some(first) = nodes.first() else { return Ok(Expr::bool(false)) };
        let x = &self.names[first.vals.len() - 1];
        let path = subs;
        let mut subs: Vec<Expr> = vec![];
        for n in nodes {
            subs.push(match n.truth {
                Some(t) => Expr::bool(t),
                None => {
                    let (point, below) = Self::below(x, n, point, path);
                    self.build(&n.children, merge, point, &below)?
                }
            });
        }
        if merge {
            // let each cell take over its left neighbour's description where that fits it too,
            // then its right neighbour's
            let n = nodes.len();
            for (i, k) in (1..n).map(|i| (i, i - 1)).chain((0..n.saturating_sub(1)).rev().map(|i| (i, i + 1))) {
                let plain = |e: &Expr| e.is_sym("True") || e.is_sym("False");
                if subs[i] != subs[k] && !plain(&subs[k]) && !subs[i].is_sym("False") && self.fits(&subs[k], &nodes[i], point, path)? {
                    subs[i] = subs[k].clone();
                }
            }
        }
        // runs of equal descriptions; single points left out of a run are written x != point
        let mut runs: Vec<(usize, usize, Vec<usize>)> = vec![];
        for i in 0..nodes.len() {
            if subs[i].is_sym("False") {
                continue;
            }
            match runs.iter_mut().rev().find(|r| subs[r.0] == subs[i]) {
                Some(r) if r.1 + 1 == i => r.1 = i,
                Some(r) if r.1 + 2 == i && i % 2 == 0 && r.1 % 2 == 0 => {
                    r.2.push(i - 1);
                    r.1 = i;
                }
                _ => runs.push((i, i, vec![])),
            }
        }
        let mut pieces = vec![];
        for (i, j, holes) in runs {
            // plain intervals read better than an interval with holes, unless it is the line
            if subs[i].is_sym("True") && !holes.is_empty() && !(i == 0 && j == nodes.len() - 1) {
                let mut a = i;
                for h in holes.into_iter().chain([j + 1]) {
                    pieces.push((a, range(x, &nodes[a].desc, &nodes[h - 1].desc)));
                    a = h + 1;
                }
                continue;
            }
            let mut parts = vec![range(x, &nodes[i].desc, &nodes[j].desc)];
            for h in holes {
                if let Desc::Section(b) = &nodes[h].desc {
                    parts.push(ex::call("Unequal", vec![x.clone(), b.clone()]));
                }
            }
            parts.push(subs[i].clone());
            pieces.push((i, ex::and(parts)));
        }
        pieces.sort_by_key(|p| p.0);
        Ok(ex::or(pieces.into_iter().map(|p| p.1).collect()))
    }
    /// Does the description s also fit the cells over this node? Every end it names must be a
    /// cut of the stack there (so its truth cannot change inside a cell), and it must have the
    /// right truth at every sample point. An end equal to a cut at the sample point is the same
    /// cut throughout only when it is written the same way, or when the cell is a single point.
    fn fits(&self, s: &Expr, node: &Node, point: bool, subs: &[Coord]) -> Res<bool> {
        let env = self.env(&node.vals);
        if node.children.is_empty() {
            return Ok(self.partial(s, &env)? == node.truth);
        }
        let (point, subs) = Self::below(&self.names[node.vals.len() - 1], node, point, subs);
        let subs = &subs[..];
        let x = &self.names[node.vals.len()];
        let cuts: Vec<(&RealAlg, &Expr)> = node.children.iter().filter_map(|c| if let Desc::Section(e) = &c.desc { Some((c.vals.last().unwrap(), e)) } else { None }).collect();
        if !self.ends_ok(s, x, &env, &cuts, point, subs)? {
            return Ok(false);
        }
        for c in &node.children {
            if !self.fits(s, c, point, subs)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    /// Whether the cells over n are points, and its coordinates, from those below n: a section
    /// as a function of the others, or the sign of a sector coordinate when it is fixed.
    fn below(x: &Expr, n: &Node, point: bool, subs: &[Coord]) -> (bool, Vec<Coord>) {
        let mut subs = subs.to_vec();
        match &n.desc {
            Desc::Section(e) => {
                subs.push((x.clone(), Ok(e.clone())));
                (point, subs)
            }
            Desc::Sector(lo, hi) => {
                let at = |b: &Option<Expr>| b.as_ref().and_then(|b| b.as_rat());
                let sign = match (at(lo), at(hi)) {
                    (Some(a), _) if !a.is_neg() => 1,
                    (_, Some(b)) if !b.is_neg() && !b.is_zero() => 0,
                    (_, Some(_)) => -1,
                    _ => 0,
                };
                subs.push((x.clone(), Err(sign)));
                (false, subs)
            }
        }
    }
    /// b is the same function as the cut e on the cell: equal as rational functions once the
    /// section coordinates are written out, and defined on the whole cell (each denominator a
    /// product of coordinates whose sign is fixed there).
    fn same_cut(b: &Expr, e: &Expr, subs: &[Coord]) -> bool {
        let out = |mut t: Expr| {
            for (v, f) in subs.iter().rev() {
                if let Ok(f) = f {
                    t = t.subst_raw(v, f);
                }
            }
            t
        };
        let (b, e) = (out(b.clone()), out(e.clone()));
        let Ok((dens, names)) = crate::formula::denominators(&b) else { return false };
        let fixed = |v: &Expr| subs.iter().any(|(n, s)| n == v && matches!(s, Err(1) | Err(-1)));
        let defined = dens.iter().all(|d| d.len() == 1 && d.terms().all(|(m, _)| m.iter().enumerate().all(|(i, &k)| k == 0 || fixed(&names[i]))));
        defined && crate::formula::zero_identity(&ex::sub(&b, &e)).unwrap_or(false)
    }
    fn ends_ok(&self, s: &Expr, x: &Expr, env: &[(Expr, RealAlg)], cuts: &[(&RealAlg, &Expr)], point: bool, subs: &[Coord]) -> Res<bool> {
        match s.head_name() {
            Some("And") => {
                for t in s.args() {
                    if self.partial(t, env)? == Some(false) {
                        return Ok(true);
                    }
                }
                s.args().iter().try_fold(true, |ok, t| Ok(ok && self.ends_ok(t, x, env, cuts, point, subs)?))
            }
            Some("Or") => s.args().iter().try_fold(true, |ok, t| Ok(ok && self.ends_ok(t, x, env, cuts, point, subs)?)),
            _ if s.args().contains(x) => {
                for b in s.args().iter().filter(|b| *b != x) {
                    match crate::verify::eval_num(b, env) {
                        Ok(Some(v)) if cuts.iter().any(|(c, e)| **c == v && (point || *e == b || Self::same_cut(b, e, subs))) => {}
                        Err(r) if r.kind == crate::budget::Kind::Budget => return Err(r),
                        _ => return Ok(false),
                    }
                }
                Ok(true)
            }
            _ => Ok(true),
        }
    }
    /// Truth of a solution formula where only the first variables have values; None when it
    /// depends on the others (or is undefined).
    fn partial(&self, s: &Expr, env: &[(Expr, RealAlg)]) -> Res<Option<bool>> {
        let and = match s.head_name() {
            Some("And") => true,
            Some("Or") => false,
            _ => {
                let open = |v: &Expr| self.names.contains(v) && !env.iter().any(|(n, _)| n == v);
                if s.any(&mut |t| open(t)) {
                    return Ok(None);
                }
                return match crate::verify::eval_bool(s, env) {
                    Err(r) if r.kind == crate::budget::Kind::Budget => Err(r),
                    r => Ok(r.unwrap_or(None)),
                };
            }
        };
        let mut all = true;
        for t in s.args() {
            match self.partial(t, env)? {
                Some(b) if b != and => return Ok(Some(b)),
                None => all = false,
                _ => {}
            }
        }
        Ok(all.then_some(and))
    }
    /// Check a solution formula against the truth of every cell.
    fn verify_formula(&self, f: &Expr, leaves: &[Leaf]) -> Result<(), String> {
        for l in leaves {
            let got = self.partial(f, &self.env(&l.vals)).map_err(|e| e.reason)?;
            if got != Some(l.truth) {
                return Err(format!("at {:?} it gives {got:?} but the cell is {}", l.vals, l.truth));
            }
        }
        Ok(())
    }
}
