//! Statements: connectives beside `And`, `Or` and `Not`, and tables of all cases.
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr};

pub(super) const FUNCTIONS: &[Function] = &[
    f("Xor", "Xor[a, b, ...] is true if an odd number of them is").attrs(FLAT | ORDERLESS | ONE_IDENTITY).run(Exact, |cx, a| {
        statements(cx, a)?;
        let rest: Vec<Expr> = a.iter().filter(|x| truth(x).is_none()).cloned().collect();
        let odd = a.iter().filter(|x| x.is(sym::TRUE)).count() % 2 == 1;
        if rest.len() == a.len() && a.len() > 1 {
            return Ok(Out::Same);
        }
        let r = match rest.len() {
            0 => return Ok(Out::Done(Expr::bool(odd))),
            1 => rest[0].clone(),
            _ => Expr::call("Xor", rest),
        };
        Ok(Out::Eval(if odd { Expr::fn1(sym::NOT, r) } else { r }))
    }).examples(&[("Xor[True,False,True]", "False"), ("Xor[p,True]", "!p")]),
    f("Nand", "Nand[a, b] is !(a && b)").attrs(HOLD_ALL).run(Exact, |_, a| Ok(Out::Eval(Expr::fn1(sym::NOT, Expr::of(sym::AND, a.to_vec()))))).examples(&[("Nand[True,False]", "True")]),
    f("Nor", "Nor[a, b] is !(a || b)").attrs(HOLD_ALL).run(Exact, |_, a| Ok(Out::Eval(Expr::fn1(sym::NOT, Expr::of(sym::OR, a.to_vec()))))).examples(&[("Nor[False,False]", "True")]),
    f("Implies", "Implies[a, b] is false only if a is true and b is not").args(2, 2).run(Exact, |cx, a| {
        statements(cx, a)?;
        Ok(match (truth(&a[0]), truth(&a[1])) {
            (Some(true), _) => Out::Done(a[1].clone()),
            (Some(false), _) | (_, Some(true)) => Out::Done(Expr::bool(true)),
            (_, Some(false)) => Out::Eval(Expr::fn1(sym::NOT, a[0].clone())),
            _ if a[0] == a[1] => Out::Done(Expr::bool(true)),
            _ => Out::Same,
        })
    }).examples(&[("Implies[False,p]", "True"), ("Implies[p,False]", "!p")]),
    f("Equivalent", "Equivalent[a, b, ...] is true if all of them are, or none is").attrs(ORDERLESS).run(Exact, |cx, a| {
        statements(cx, a)?;
        let mut rest: Vec<Expr> = a.iter().filter(|x| truth(x).is_none()).cloned().collect();
        rest.dedup();
        Ok(match (a.iter().any(|x| x.is(sym::TRUE)), a.iter().any(|x| x.is(sym::FALSE))) {
            (true, true) => Out::Done(Expr::bool(false)),
            (true, _) => Out::Eval(Expr::of(sym::AND, rest)),
            (_, true) => Out::Eval(Expr::fn1(sym::NOT, Expr::of(sym::OR, rest))),
            _ if rest.len() < 2 => Out::Done(Expr::bool(true)),
            _ if rest.len() < a.len() => Out::Done(Expr::call("Equivalent", rest)),
            _ => Out::Same,
        })
    }).examples(&[("Equivalent[True,p]", "p"), ("Equivalent[True,False]", "False")]),
    f("BooleanTable", "BooleanTable[s, {a, b}] lists the value of the statement s for all cases, beginning with all true").args(1, 2).run(Exact, |cx, a| {
        let Some((v, n)) = cases(cx, a)? else { return Ok(Out::Same) };
        let list = a[0].args_if(sym::LIST).is_some();
        let _room = cx.reserve((16 * v.len() as u64) << n)?;
        let at = |t: &[u64], k: usize| Expr::bool(t[k / 64] >> (k % 64) & 1 == 1);
        let mut rows = vec![];
        for k in 0..1usize << n {
            if k % 256 == 0 {
                cx.spend(256.min(1 << n) * (4 + 8 * v.len() as u64))?;
            }
            rows.push(if list { Expr::list(v.iter().map(|t| at(t, k)).collect()) } else { at(&v[0], k) });
        }
        cx.spend(8 * rows.len() as u64)?;
        Ok(Out::Done(Expr::list(rows)))
    }).examples(&[("BooleanTable[a&&b,{a,b}]", "{True,False,False,False}"), ("BooleanTable[Implies[p,q]]", "{True,False,True,True}")]),
    f("BooleanVariables", "the names in a statement").args(1, 1).run(Exact, |cx, a| Ok(Out::Done(Expr::list(Formula::of(cx, &a[0], None)?.1)))).examples(&[("BooleanVariables[p&&(q||!p)]", "{p,q}")]),
    f("TautologyQ", "is the statement true in every case?").args(1, 2).run(Exact, |cx, a| Ok(match cases(cx, a)? {
        Some((v, n)) => Out::Done(Expr::bool(v.iter().all(|t| t.iter().all(|w| *w == full(n))))),
        None => Out::Same,
    })).examples(&[("TautologyQ[p||!p]", "True"), ("TautologyQ[Implies[p,q]]", "False")]),
    f("SatisfiableQ", "is the statement true in at least one case?").args(1, 2).run(Exact, |cx, a| Ok(match cases(cx, a)? {
        Some((v, _)) => Out::Done(Expr::bool(v.iter().all(|t| t.iter().any(|w| *w != 0)))),
        None => Out::Same,
    })).examples(&[("SatisfiableQ[p&&!p]", "False"), ("SatisfiableQ[p&&!q]", "True")]),
];

fn truth(e: &Expr) -> Option<bool> {
    if e.is(sym::TRUE) { Some(true) } else { e.is(sym::FALSE).then_some(false) }
}
fn statements(cx: &Cx, a: &[Expr]) -> Result<(), Stop> {
    match a.iter().find(|x| x.is_number() || x.as_str().is_some() || x.is_list()) {
        Some(x) => cx.refuse(Kind::Input, format!("{} is neither true nor false", x.text(60).0)),
        None => Ok(()),
    }
}
#[derive(Clone, Copy)]
enum Op {
    Var(usize),
    Is(bool),
    /// With the number of parts that it takes.
    And(usize),
    Or(usize),
    Xor(usize),
    Same(usize),
    Not,
    Implies,
    If,
}
/// A statement as a program: 64 cases are worked out at once, one in each bit.
struct Formula(Vec<Op>);
impl Formula {
    /// With its names, or in terms of those given.
    fn of(cx: &Cx, e: &Expr, names: Option<&[Expr]>) -> Result<(Formula, Vec<Expr>), Stop> {
        let mut vars: Vec<Expr> = names.map_or(vec![], |v| v.to_vec());
        let mut ops = vec![];
        // Every part twice: first its parts are looked at, then what is done with them.
        let mut todo = vec![(e.clone(), false)];
        while let Some((e, done)) = todo.pop() {
            cx.spend(8)?;
            if let Some(t) = truth(&e) {
                ops.push(Op::Is(t));
                continue;
            }
            if let Some(k) = vars.iter().position(|v| *v == e) {
                ops.push(Op::Var(k));
                continue;
            }
            let n = e.len();
            let op = match e.head_name() {
                Some("And") => Op::And(n),
                Some("Or") => Op::Or(n),
                Some("Xor") => Op::Xor(n),
                Some("Equivalent") => Op::Same(n),
                Some("Not") if n == 1 => Op::Not,
                Some("Implies") if n == 2 => Op::Implies,
                Some("If") if n == 3 => Op::If,
                Some("List") => Op::And(n),
                // `x > 0` and `x < 0` have something to do with each other, so they are not two free statements.
                _ if names.is_none() && e.as_sym().or(e.head_sym().filter(|_| !e.is_atom())).is_some_and(|s| !cx.is_built_in(s)) => {
                    ops.push(Op::Var(vars.len()));
                    vars.push(e);
                    continue;
                }
                _ => return cx.refuse(Kind::Input, format!("{} is no name that is true or false, nor made of such names", e.text(60).0)),
            };
            if done {
                ops.push(op);
            } else {
                todo.push((e.clone(), true));
                todo.extend(e.args().iter().rev().map(|x| (x.clone(), false)));
            }
        }
        Ok((Formula(ops), vars))
    }
    fn run(&self, vars: &[u64], stack: &mut Vec<u64>) -> u64 {
        for o in &self.0 {
            let v = match *o {
                Op::Var(k) => vars[k],
                Op::Is(b) => if b { !0 } else { 0 },
                Op::And(n) => take(stack, n).fold(!0, |x, y| x & y),
                Op::Or(n) => take(stack, n).fold(0, |x, y| x | y),
                Op::Xor(n) => take(stack, n).fold(0, |x, y| x ^ y),
                Op::Same(n) => {
                    let (all, one) = take(stack, n).fold((!0, 0), |(p, q), y| (p & y, q | y));
                    all | !one
                }
                Op::Not => !stack.pop().unwrap(),
                Op::Implies => {
                    let q = stack.pop().unwrap();
                    !stack.pop().unwrap() | q
                }
                Op::If => {
                    let (n, y, c) = (stack.pop().unwrap(), stack.pop().unwrap(), stack.pop().unwrap());
                    c & y | !c & n
                }
            };
            stack.push(v);
        }
        stack.pop().unwrap()
    }
}
fn take(stack: &mut Vec<u64>, n: usize) -> impl Iterator<Item = u64> + '_ {
    let at = stack.len() - n;
    stack.drain(at..)
}
/// The bits that are used in a word for `n` names.
fn full(n: usize) -> u64 {
    if n >= 6 { !0 } else { (1u64 << (1 << n)) - 1 }
}
/// The values of the statements in `a[0]` for all cases of the names, as rows of bits. `None`: it may still become something else.
fn cases(cx: &mut Cx, a: &[Expr]) -> Result<Option<(Vec<Vec<u64>>, usize)>, Stop> {
    if a.get(1).is_some_and(|v| cx.is_open(v)) {
        return Ok(None);
    }
    let (_, names) = Formula::of(cx, &a[0], a.get(1).map(|v| v.args_if(sym::LIST).unwrap_or(std::slice::from_ref(v))))?;
    let n = names.len();
    if n > 40 {
        return cx.refuse(Kind::Budget, format!("There are too many cases for {n} names"));
    }
    let parts = a[0].args_if(sym::LIST).unwrap_or(std::slice::from_ref(&a[0]));
    let mut out = vec![];
    for p in parts {
        let f = Formula::of(cx, p, Some(&names))?.0;
        let size = 1u64 << n.saturating_sub(6);
        let _room = cx.reserve(8 * size)?;
        let (mut row, mut stack) = (Vec::with_capacity(size as usize), vec![]);
        for w in 0..size {
            if w % 256 == 0 {
                cx.spend(2 * f.0.len() as u64 * 256.min(size - w))?;
            }
            // Case number k gives name j the value True where bit n - 1 - j of k is 0.
            const LOW: [u64; 6] = [0x5555_5555_5555_5555, 0x3333_3333_3333_3333, 0x0f0f_0f0f_0f0f_0f0f, 0x00ff_00ff_00ff_00ff, 0x0000_ffff_0000_ffff, 0x0000_0000_ffff_ffff];
            let vars: Vec<u64> = (0..n).map(|j| match n - 1 - j {
                b if b < 6 => LOW[b],
                b => if w >> (b - 6) & 1 == 0 { !0 } else { 0 },
            }).collect();
            row.push(f.run(&vars, &mut stack) & full(n));
        }
        out.push(row);
    }
    Ok(Some((out, n)))
}
