//! What a program sees of a number.
//!
//! `2 + 3 I` is kept as a sum, which is what arithmetic works with. To a program it is one number: it has the head
//! `Complex` and no parts, and in `2 + 3 I + a` it is one of two terms. Whatever looks at heads and parts for a program asks
//! here. Patterns see `Complex[2, 3]` in it, and `Rational[3, 4]` in a fraction.
use crate::arithmetic::number::C;
use quod_expr::{sym, Expr, Node};
use quod_num::work;

/// `I` or `3 I`.
fn imaginary(e: &Expr) -> bool {
    e.is(sym::I) || matches!(e.args_if(sym::TIMES), Some([k, i]) if k.is_number() && i.is(sym::I))
}
/// Is it a complex number written out, and not a real one?
pub(crate) fn complex(e: &Expr) -> bool {
    imaginary(e) || matches!(e.args_if(sym::PLUS), Some([a, b]) if a.is_number() && imaginary(b))
}
pub(crate) fn is_number(e: &Expr) -> bool {
    e.is_number() || complex(e)
}
pub(crate) fn is_atom(e: &Expr) -> bool {
    e.is_atom() || complex(e)
}
pub(crate) fn head(e: &Expr) -> &Expr {
    static COMPLEX: Expr = Expr::symbol(sym::COMPLEX);
    if complex(e) { &COMPLEX } else { e.head() }
}
/// A sum or a product with a complex number in it as one term or factor. `None`: it is `e` as it stands.
pub(crate) fn regrouped(e: &Expr) -> Option<Expr> {
    let h = e.head_sym().filter(|h| matches!(*h, sym::PLUS | sym::TIMES))?;
    let [a, b, rest @ ..] = e.args() else { return None };
    if rest.is_empty() || !a.is_number() || !(if h == sym::PLUS { imaginary(b) } else { b.is(sym::I) }) {
        return None;
    }
    work::spend(e.len() as u64);
    Some(Expr::of(h, std::iter::once(Expr::fn2(h, a.clone(), b.clone())).chain(rest.iter().cloned()).collect()))
}
/// `e` with the parts that a program sees. The parts themselves are left as they are.
pub(crate) fn grouped(e: &Expr) -> Expr {
    regrouped(e).unwrap_or_else(|| e.clone())
}
/// `h[v]`, the way arithmetic writes it if a complex number is among `v`.
pub(crate) fn joined(h: &Expr, v: &[Expr]) -> Expr {
    match v {
        [z, rest @ ..] if z.head() == h && complex(z) => Expr::apply(h.clone(), z.args().iter().chain(rest).cloned().collect()),
        _ => Expr::apply(h.clone(), v.to_vec()),
    }
}
/// The call of `h` that a pattern `h[a_, b_]` can take apart. `None`: `e` is no such thing.
pub(crate) fn call(e: &Expr, h: &Expr) -> Option<Expr> {
    match h.as_sym() {
        Some(sym::COMPLEX) => C::of(e).filter(|_| complex(e)).map(|c| Expr::fn2(sym::COMPLEX, c.re.expr(), c.im.expr())),
        Some(sym::RATIONAL) => match e.node() {
            Node::Rat(r) => Some(Expr::fn2(sym::RATIONAL, r.num().clone().into(), r.den().clone().into())),
            _ => None,
        },
        _ => is_call(e, h).then(|| grouped(e)),
    }
}
/// Can `call` take it apart?
pub(crate) fn is_call(e: &Expr, h: &Expr) -> bool {
    match h.as_sym() {
        Some(sym::COMPLEX) => complex(e),
        Some(sym::RATIONAL) => matches!(e.node(), Node::Rat(_)),
        _ => !is_atom(e) && e.head() == h,
    }
}
/// How many levels there are, 1 for an atom.
pub(crate) fn depth(e: &Expr) -> i64 {
    let (mut most, mut todo) = (1, vec![(e.clone(), 1)]);
    while let Some((e, d)) = todo.pop() {
        most = most.max(d);
        if is_atom(&e) || d + e.depth() as i64 <= most {
            continue;
        }
        if !work::spend(4 + e.len() as u64) {
            break;
        }
        if e.as_packed().is_some() {
            // Only numbers at the bottom.
            most = most.max(d + e.depth() as i64);
            continue;
        }
        match e.as_assoc() {
            Some(a) => todo.extend(a.iter().map(|p| (p.1.clone(), d + 1))),
            None => todo.extend(e.args().iter().map(|x| (x.clone(), d + 1))),
        }
    }
    most
}
/// The lengths that an array of machine numbers says it has: `{2, 3}`.
pub(crate) fn shape(e: &Expr) -> Option<Vec<usize>> {
    let of = |k| e.at(k).and_then(|n| usize::try_from(n.as_i64()?).ok()).filter(|n| *n > 0);
    if e.is_list() && e.len() > 0 { (0..e.len()).map(of).collect() } else { None }
}
