//! Numbers for formulas without names, from enclosures: every digit given out is certain. Precision is raised until it is.
use super::number::{log10, round_to, C, MACHINE, N};
use crate::{Cx, Kind, Registry, Stop};
use quod_code::Program;
use quod_expr::{flag, sym, Expr, Node};
use quod_num::work::with_prec;
use quod_num::{ComplexBall, Int, Rat, RealBall};

/// A formula without names, ready to be enclosed. Decimals in it stand for all numbers they may be.
pub(crate) struct Constant {
    prog: Program,
    at: Vec<(Rat, u32)>,
    roots: Vec<Expr>,
}
impl Constant {
    pub fn new(cx: &Cx, e: &Expr) -> Option<Constant> {
        Constant::with(cx.table(), e)
    }
    /// With the numeric functions of a table: those of the packages count as well.
    pub fn with(table: Option<&Registry>, e: &Expr) -> Option<Constant> {
        if e.flags() & (flag::INFINITE | flag::OBJ | flag::LOCAL) != 0 || e.is_list() {
            return None;
        }
        let mut decs: Vec<Expr> = vec![];
        if e.flags() & flag::INEXACT != 0 {
            e.visit(&mut |t| {
                if matches!(t.node(), Node::Dec(..)) && !decs.contains(t) {
                    decs.push(t.clone());
                }
                t.flags() & flag::INEXACT != 0
            });
        }
        // Roots that are known by their number are found once for a precision
        let mut roots: Vec<Expr> = vec![];
        if e.bloom() != 0 {
            e.visit(&mut |t| {
                if t.head_name() == Some("Root") && super::roots::is_root(t) && !roots.contains(t) {
                    roots.push(t.clone());
                }
                t.bloom() != 0
            });
        }
        let names: Vec<Expr> = decs.iter().chain(&roots).cloned().collect();
        let prog = quod_code::compile(std::slice::from_ref(e), &names, &|h, n| table.map_or_else(|| super::numeric(h, n), |t| t.numeric(h, n))).ok()?;
        let at = decs.iter().map(|d| if let Node::Dec(r, k) = d.node() { (r.clone(), *k) } else { unreachable!() }).collect();
        Some(Constant { prog, at, roots })
    }
    /// With `bits` of working precision. `None` where it has no value, or none is found.
    pub fn enclose(&self, bits: usize) -> Option<ComplexBall> {
        let roots: Vec<ComplexBall> = self.roots.iter().map(|r| super::roots::value(r, bits)).collect::<Option<_>>()?;
        with_prec(bits as u32, || {
            let at: Vec<ComplexBall> = self.at.iter().map(|(r, d)| {
                let e = r.abs() / Rat::from(Int::from(10).pow(*d as u64));
                RealBall::interval(&(r - &e), &(r + &e)).into()
            }).chain(roots).collect();
            self.prog.run(&at)?.pop().filter(|b| b.is_finite())
        })
    }
}
/// Precisions that are tried. Whoever needs more has a number that is 0, or as good as.
const BITS: [usize; 5] = [80, 160, 400, 1000, 2500];

/// The sign of a real number, if it is found to be different from 0.
pub(crate) fn sign(c: &Constant) -> Option<i32> {
    BITS.iter().take_while(|_| quod_num::work::left() > 0).find_map(|b| {
        let z = c.enclose(*b)?;
        if z.is_real() { z.re.sign().filter(|s| *s != 0) } else { None }
    })
}
/// Is it certain that the number is not 0, whether it is real or not?
pub(crate) fn nonzero(c: &Constant) -> bool {
    BITS.iter().take_while(|_| quod_num::work::left() > 0).any(|b| c.enclose(*b).is_some_and(|z| !z.contains_zero()))
}
/// Is there no name in the formula but those of constants and of functions that are built in?
pub(crate) fn nameless(e: &Expr) -> bool {
    e.bloom() == 0 || e.leaves() <= 1000 && match e.node() {
        Node::Fn(..) if e.head_name() == Some("Root") => super::roots::is_root(e),
        Node::Fn(h, a) => (h.bloom() == 0 || super::numeric(h, a.len()).is_some()) && a.iter().all(nameless),
        Node::Sym(s) => quod_expr::is_constant_sym(*s),
        _ => false,
    }
}
/// Is `e` a number that is 0 though that cannot be seen from the way it is written, as `Sqrt[3 + 2 Sqrt[2]] - 1 - Sqrt[2]`
/// is? Whoever divides by such a number, or takes it for a pivot, gets a wrong answer.
pub(crate) fn vanishes(cx: &Cx, e: &Expr) -> bool {
    if e.flags() & flag::INEXACT != 0 || e.leaves() > 200 || C::of(e).is_some() || !nameless(e) {
        return false;
    }
    let Some(c) = Constant::new(cx, e) else { return false };
    [80, 400].iter().all(|b| c.enclose(*b).is_some_and(|z| z.contains_zero())) && quod_check::zero(e).is_some_and(|p| p.conditions().is_empty())
}
/// Is it certainly real, or certainly not?
pub(crate) fn real(c: &Constant) -> Option<bool> {
    let z = c.enclose(BITS[0])?;
    if z.is_real() { Some(true) } else if z.im.contains_zero() { None } else { Some(false) }
}
/// Both parts as machine numbers: an error if they are too large for those, or too close to 0.
fn floats(z: &ComplexBall, last: bool) -> Result<Option<C>, ()> {
    let top = z.abs_up();
    let part = |b: &RealBall| -> Result<Option<f64>, ()> {
        if b.is_zero() {
            return Ok(Some(0.0));
        }
        let Some((lo, hi)) = b.bounds() else { return Ok(None) };
        if b.contains_zero() {
            // Beside the other part it is nothing: a complex machine number is as exact as its larger part.
            return Ok((last && !z.contains_zero() && b.abs_up().log2() < top.log2() - 100.0).then_some(0.0));
        }
        let (x, y) = (lo.to_f64(), hi.to_f64());
        if x.is_infinite() || y.is_infinite() || x.abs().max(y.abs()) < f64::MIN_POSITIVE {
            return Err(());
        }
        Ok((x == y).then_some(x))
    };
    let (Some(a), Some(b)) = (part(&z.re)?, part(&z.im)?) else { return Ok(None) };
    if b == 0.0 { Ok(Some(C::real(N::Real(a)))) } else { Ok(Some(C { re: N::Real(a), im: N::Real(b) })) }
}
/// The one machine number that all numbers in `b` are rounded to, if it is not 0 and not too large.
pub(crate) fn rounded(b: &RealBall) -> Option<f64> {
    if b.contains_zero() {
        return None;
    }
    let (lo, hi) = b.bounds()?;
    let (x, y) = (lo.to_f64(), hi.to_f64());
    (x == y && x.is_finite() && x.abs() >= f64::MIN_POSITIVE).then_some(x)
}
/// The machine number nearest to the value, or what is too large for one, or too close to 0, with as many digits. `None`: it is not found, or
/// cannot be told from 0.
pub(crate) fn machine(cx: &mut Cx, c: &Constant) -> Result<Option<C>, Stop> {
    for b in BITS {
        cx.spend(1)?;
        let Some(z) = c.enclose(b) else { continue };
        match floats(&z, b >= 400) {
            Ok(None) => {}
            Ok(v) => return Ok(v),
            Err(()) => return decimals(cx, c, MACHINE),
        }
    }
    cx.spend(1)?;
    Ok(None)
}
/// Digits of a part of a number that are certain, given that the whole has the size `10^top`.
pub(crate) fn decimal(b: &RealBall, want: Option<u32>, top: f64, last: bool) -> Option<N> {
    if b.is_zero() {
        return Some(N::int(0));
    }
    let (lo, hi) = b.bounds()?;
    if b.contains_zero() {
        let far = top - want.unwrap_or(20) as f64 - 30.0;
        return (last && (b.abs_up().log2() * std::f64::consts::LOG10_2) < far).then_some(N::int(0));
    }
    let mid = b.mid_rat()?;
    let rad = &(&hi - &lo) / &Rat::from(2);
    let sure = if rad.is_zero() { f64::INFINITY } else { log10(&mid.abs()) - log10(&rad) };
    match want {
        Some(d) => (sure >= d as f64 + 13.0).then(|| N::Dec(round_to(&mid, d + 12), d)),
        None => (sure >= 1.0).then(|| {
            let d = sure.min(quod_expr::MOST_DIGITS as f64) as u32;
            N::Dec(round_to(&mid, d + 12), d)
        }),
    }
}
/// The value to `d` digits, all of them right up to one unit in the last.
pub(crate) fn decimals(cx: &mut Cx, c: &Constant, d: u32) -> Result<Option<C>, Stop> {
    let mut bits = (d as f64 * 3.33) as usize + 64;
    for k in 0..6 {
        cx.spend(bits as u64)?;
        if let Some(z) = c.enclose(bits) {
            let top = z.abs_up().log2() * std::f64::consts::LOG10_2;
            let whole = !z.contains_zero();
            if let (Some(re), Some(im)) = (decimal(&z.re, Some(d), top, whole && k > 1), decimal(&z.im, Some(d), top, whole && k > 1)) {
                return Ok(Some(C { re, im }));
            }
        }
        cx.spend(1)?;
        bits += bits.max(100);
    }
    Ok(None)
}
/// The value of a formula in which there is a number of limited precision: as many digits as that leaves.
pub(crate) fn inexact(cx: &mut Cx, e: &Expr) -> Result<Option<C>, Stop> {
    if e.flags() & flag::INEXACT == 0 {
        return Ok(None);
    }
    let Some(c) = Constant::new(cx, e) else { return Ok(None) };
    if e.any(&mut |t| t.as_real().is_some()) {
        let v = machine(cx, &c)?;
        if v.is_some() {
            cx.machine();
        }
        return Ok(v);
    }
    let d = c.at.iter().map(|x| x.1).max().unwrap_or(16);
    let bits = (d as f64 * 3.33) as usize + 80;
    let Some(z) = c.enclose(bits).or_else(|| c.enclose(2 * bits)) else { return Ok(None) };
    let top = z.abs_up().log2() * std::f64::consts::LOG10_2;
    if z.contains_zero() {
        return if z.is_zero() { Ok(Some(C::int(0))) } else { cx.refuse(Kind::Undefined, "None of the digits here are certain. Start with more digits, as in N[expr, 50]") };
    }
    Ok(match (decimal(&z.re, None, top, true), decimal(&z.im, None, top, true)) {
        (Some(re), Some(im)) => Some(C { re, im }),
        _ => None,
    })
}
/// Is there anything in the formula but numbers and functions of them?
pub(crate) fn is_constant(cx: &Cx, e: &Expr) -> bool {
    e.as_rat().is_some() || !matches!(e.node(), Node::Sym(s) if !quod_expr::is_constant_sym(*s)) && Constant::new(cx, e).is_some()
}

/// `N[e]` and `N[e, d]`: every part that is a number becomes one with `d` digits, or a machine number.
pub(crate) fn numbers(cx: &mut Cx, e: &Expr, d: Option<u32>) -> Result<Expr, Stop> {
    let whole = e;
    // How a part is written, and how its parts are, without native recursion.
    let mut done: std::collections::HashMap<Expr, Expr> = Default::default();
    let mut todo = vec![(e.clone(), false)];
    while let Some((e, ready)) = todo.pop() {
        if done.contains_key(&e) {
            continue;
        }
        cx.spend(8)?;
        if ready {
            let held = cx.n_holds(&e);
            let a = e.args().iter().enumerate().map(|(i, x)| done.get(x).filter(|_| !held(i)).unwrap_or(x).clone()).collect();
            done.insert(e.clone(), e.with_args(a));
            continue;
        }
        if let Some(v) = number(cx, &e, d)? {
            done.insert(e, v);
            continue;
        }
        // `N[f[x_]] := ...`, for a call of `f` inside of something else.
        if e != *whole && cx.has_number_rule(&e) {
            let v = cx.value(&Expr::of(sym::N, [vec![e.clone()], d.map(|d| Expr::from(d as i64)).into_iter().collect()].concat()))?;
            done.insert(e, v);
            continue;
        }
        // Names stay, and so does what is not evaluated.
        if e.is_atom() || matches!(e.head_sym(), Some(sym::HOLD | sym::HOLD_FORM | sym::HOLD_COMPLETE | sym::FUNCTION)) {
            continue;
        }
        todo.push((e.clone(), true));
        match e.args_if(sym::POWER) {
            // x^2 is a product, not x^2.
            Some([b, n]) if n.as_int().is_some() => todo.push((b.clone(), false)),
            _ => {
                let held = cx.n_holds(&e);
                todo.extend(e.args().iter().enumerate().filter(|(i, _)| !held(*i)).map(|(_, x)| (x.clone(), false)));
            }
        }
        if let Some([_, n]) = e.args_if(sym::POWER).filter(|a| a[1].as_int().is_some()) {
            done.insert(n.clone(), n.clone());
        }
    }
    Ok(done.remove(e).unwrap_or_else(|| e.clone()))
}
/// `None` if it has names in it.
fn number(cx: &mut Cx, e: &Expr, d: Option<u32>) -> Result<Option<Expr>, Stop> {
    match (N::of(e), d) {
        (Some(N::Real(_)), _) => return Ok(Some(e.clone())),
        (Some(N::Dec(_, k)), Some(d)) if k <= d => return Ok(Some(e.clone())),
        (Some(N::Dec(r, _)), Some(d)) => return Ok(Some(Expr::dec(round_to(&r, d + 12), d))),
        (Some(N::Exact(r)), _) if r.is_zero() => return Ok(Some(if d.is_none() { Expr::real(0.0) } else { e.clone() })),
        (Some(N::Exact(r)), Some(d)) => return Ok(Some(Expr::dec(if r.den().bits() < 200 { r } else { round_to(&r, d + 12) }, d))),
        (Some(n), None) => {
            cx.machine();
            let x = n.float(cx)?;
            return Ok(Some(if x.is_finite() { Expr::real(x) } else { n.wide().expr() }));
        }
        _ => {}
    }
    if e.is_atom() && !e.as_sym().is_some_and(quod_expr::is_constant_sym) {
        return Ok(None);
    }
    let Some(c) = Constant::new(cx, e) else { return Ok(None) };
    if e.flags() & flag::INEXACT != 0 {
        return Ok(inexact(cx, e)?.map(|c| c.expr()));
    }
    let v = match d {
        None => {
            cx.machine();
            machine(cx, &c)?
        }
        Some(d) => decimals(cx, &c, d)?,
    };
    match v {
        Some(v) => Ok(Some(v.expr())),
        None if quod_check::zero(e).is_some() => Ok(Some(if d.is_none() { Expr::real(0.0) } else { Expr::from(0) })),
        // No value there, such as 1/0 or Log[0]: the evaluator says so.
        None if c.enclose(400).is_none() => Ok(None),
        None => cx.refuse(Kind::Undefined, format!("{} could not be told from 0", e.text(60).0)),
    }
}
