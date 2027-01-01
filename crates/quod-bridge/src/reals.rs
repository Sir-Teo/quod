//! Exact statements about real and whole numbers: `quod-reals`, whose answers carry a certificate that it checks itself.
use crate::calculus::{tested, unknown};
use crate::claims;
use crate::sums::{sentence, F};
use quod_expr::{sym, Expr};
use quod_kernel::{attr::{HOLD_ALL, HOLD_FIRST}, Basis, Cx, Found, Function, Kind, Stop};
use quod_num::work;
use quod_reals::answer::{Answer, Status};
use quod_reals::reduce::Domain;

/// At most a third of what the question may still cost, so that other methods have their turn.
fn within(cx: &Cx, f: impl FnOnce() -> Answer) -> Result<Answer, Stop> {
    let r = quod_reals::budget::with_budget(work::left() / 3, f);
    cx.spend(200)?;
    Ok(r)
}
fn give(cx: &mut Cx, r: Answer) -> F {
    let b = match r.status {
        Status::Refused => {
            if !r.reason.is_empty() {
                cx.note(sentence(&r.reason));
            }
            return Ok(Found::Nothing);
        }
        Status::Exact if r.certificate.checked.is_some() => Basis::Certified,
        Status::Enclosure => Basis::Certified,
        Status::Exact => Basis::Unchecked,
        Status::Estimate => Basis::Sampled,
    };
    Ok(Found::Weak(r.result, b))
}
fn list(e: &Expr) -> Vec<Expr> {
    e.args_if(sym::LIST).map_or(vec![e.clone()], |v| v.to_vec())
}
fn variables(cx: &Cx, e: &Expr) -> Result<Vec<Expr>, Stop> {
    let v = list(e);
    v.iter().try_for_each(|x| unknown(cx, x))?;
    Ok(v)
}
fn statement(e: &Expr) -> Expr {
    e.args_if(sym::LIST).map_or(e.clone(), |v| Expr::of(sym::AND, v.to_vec()))
}
/// The value of `e`, where nothing is taken for granted about `xs`, and what it needs of them.
fn about(cx: &mut Cx, e: &Expr, xs: &[Expr]) -> Result<(Expr, Vec<Expr>), Stop> {
    let any = Expr::list(xs.iter().map(|x| Expr::fn2(sym::ELEMENT, x.clone(), Expr::sym("Complexes"))).collect());
    cx.about(&Expr::call("Assuming", vec![any, e.clone()]), xs)
}
fn all(mut v: Vec<Expr>) -> Expr {
    match v.len() {
        0 => Expr::bool(true),
        1 => v.remove(0),
        _ => Expr::of(sym::AND, v),
    }
}
/// What `ForAll` and `Exists` speak about, which an answer does not.
pub fn quantified(a: &[Expr]) -> Vec<Expr> {
    let mut v = vec![];
    a[0].visit(&mut |t| {
        if matches!(t.head_name(), Some("ForAll" | "Exists")) && !t.is_empty() {
            v.extend(list(&t.args()[0]));
        }
        true
    });
    v
}
/// The statement with what stands under `ForAll` and `Exists` worked out, from the inside. Nothing is taken for granted about
/// the names there, or `x^2 + 1 > 0` would become True because names stand for real numbers, and say so.
fn opened(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    let quantifier = |t: &Expr| matches!(t.head_name(), Some("ForAll" | "Exists")) && t.len() > 1;
    if !e.any(&mut |t| quantifier(t)) {
        return Ok(e.clone());
    }
    let mut stop = None;
    let r = e.rebuild_with(&|_| None, &mut |t| {
        if stop.is_some() || !quantifier(&t) {
            return t;
        }
        let xs = list(&t.args()[0]);
        let mut open = || {
            for x in &xs {
                if cx.value(x)? != *x || x.as_sym().is_none() {
                    return cx.refuse(Kind::Input, format!("{} has a value already, or is no name, so a statement cannot speak about all or some of its values", x.text(60).0));
                }
            }
            let each = t.head_name() == Some("ForAll");
            t.args()[1..].iter().map(|p| {
                let (v, mut needs) = about(cx, p, &xs)?;
                if needs.is_empty() {
                    return Ok(v);
                }
                if each {
                    cx.note("It speaks about the numbers for which both sides have a value.");
                    return Ok(Expr::call("Implies", vec![all(needs), v]));
                }
                needs.push(v);
                Ok(all(needs))
            }).collect::<Result<Vec<Expr>, Stop>>()
        };
        match open() {
            Ok(p) => t.with_args([vec![t.args()[0].clone()], p].concat()),
            Err(s) => {
                stop = Some(s);
                t
            }
        }
    });
    stop.map_or(Ok(r), Err)
}
fn domain(cx: &Cx, d: Option<&Expr>) -> Result<Domain, Stop> {
    match d.and_then(|d| d.as_sym()).map(|s| s.name()) {
        None if d.is_none() => Ok(Domain::Reals),
        Some("Reals") => Ok(Domain::Reals),
        Some("Integers") => Ok(Domain::Integers),
        Some("Complexes") => Ok(Domain::Complexes),
        _ => cx.refuse(Kind::Unsupported, format!("{} is no domain that is known here: use Reals, Integers or Complexes", d.unwrap().text(60).0)),
    }
}
/// Is this a question that the older rules for one equation cannot be asked?
pub fn is_statement(a: &[Expr]) -> bool {
    let more = |v: &Expr| a[0].variables().iter().any(|x| !list(v).contains(x));
    a.len() == 3 || a.get(1).is_some_and(more) || a.get(1).is_some_and(|v| v.args_if(sym::LIST).is_some_and(|v| v.len() > 1))
        || a[0].any(&mut |t| matches!(t.head_name(), Some("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "ForAll" | "Exists" | "Or" | "Not" | "Unequal" | "Implies")))
}
pub fn reduce(cx: &mut Cx, a: &[Expr]) -> F {
    let v = if let Some(v) = a.get(1) { variables(cx, v)? } else { a[0].variables() };
    let d = domain(cx, a.get(2))?;
    let e = opened(cx, &a[0])?;
    let r = within(cx, || quod_reals::reduce::reduce_in(&statement(&e), &v, d))?;
    if a.len() < 3 && r.status != Status::Refused && !v.is_empty() {
        cx.note("The names stand for real numbers here.");
    }
    give(cx, r)
}
fn resolve(cx: &mut Cx, a: &[Expr]) -> F {
    if !matches!(domain(cx, a.get(1))?, Domain::Reals) {
        return cx.refuse(Kind::Unsupported, "Resolve works over the real numbers here");
    }
    let e = opened(cx, &a[0])?;
    if tested(&e) {
        return by_example(cx, &e);
    }
    let r = within(cx, || quod_reals::reduce::resolve(&statement(&e)))?;
    give(cx, r)
}
const NO_TESTS: &str = "No method decides this for tests such as PrimeQ and EvenQ, and trying small numbers did not settle it";
/// The first of the numbers 0, 1, -1, 2, ... and, if `x` need not be whole, 1/2 for which `p` is `want`.
fn tried(cx: &mut Cx, p: &Expr, x: &Expr, want: bool, whole: bool) -> Result<Option<Expr>, Stop> {
    if x.as_sym().is_none() || p.variables().iter().any(|v| v != x) {
        return Ok(None);
    }
    let whole_ones = (0..400i64).map(|k| Expr::from(if k % 2 == 1 { k / 2 + 1 } else { -k / 2 }));
    for n in whole_ones.chain((!whole).then(|| Expr::frac(1, 2))) {
        if cx.value(&p.subst_raw(x, &n))?.is(if want { sym::TRUE } else { sym::FALSE }) {
            return Ok(Some(n));
        }
    }
    Ok(None)
}
/// One number settles that something is so for some, or not for all.
fn by_example(cx: &mut Cx, e: &Expr) -> F {
    let some = e.head_name() == Some("Exists");
    if let (true, [x, p @ ..]) = (some || e.head_name() == Some("ForAll"), e.args()) {
        let p = match p {
            [p] => p.clone(),
            [c, p] => Expr::call(if some { "And" } else { "Implies" }, vec![c.clone(), p.clone()]),
            _ => return Ok(Found::Nothing),
        };
        if let Some(n) = tried(cx, &p, x, some, false)? {
            cx.note(format!("It is {} for {x} = {n}.", if some { "true" } else { "false" }));
            return Ok(Found::Weak(Expr::bool(some), Basis::Certified));
        }
    }
    cx.refuse(Kind::Unsupported, NO_TESTS)
}
fn instance(cx: &mut Cx, a: &[Expr]) -> F {
    if matches!(domain(cx, a.get(2))?, Domain::Integers) {
        let r = finding(cx, a);
        if let Ok(Found::Nothing) | Err(Stop::Refuse(_)) = r {
            let (v, e) = (variables(cx, &a[1])?, cx.value(&a[0])?);
            if let w @ Found::Weak(..) = crate::within::points(cx, &e, &v, true)? { return Ok(w); }
        }
        return r;
    }
    finding(cx, a)
}
fn finding(cx: &mut Cx, a: &[Expr]) -> F {
    let v = variables(cx, &a[1])?;
    let (e, mut needs) = about(cx, &a[0], &v)?;
    let e = if needs.is_empty() {
        statement(&e)
    } else {
        needs.push(statement(&e));
        all(needs)
    };
    domain(cx, a.get(2))?;
    if tested(&e) {
        return match &v[..] {
            [x] => match tried(cx, &e, x, true, a.len() > 2)? {
                Some(n) => Ok(Found::Weak(Expr::list(vec![Expr::list(vec![Expr::fn2(sym::RULE, x.clone(), n)])]), Basis::Certified)),
                None => cx.refuse(Kind::Unsupported, NO_TESTS),
            },
            _ => cx.refuse(Kind::Unsupported, NO_TESTS),
        };
    }
    let r = match domain(cx, a.get(2))? {
        Domain::Reals => within(cx, || quod_reals::reduce::find_instance(&e, &v))?,
        Domain::Integers => {
            let r = within(cx, || quod_reals::reduce::reduce_in(&e, &v, Domain::Integers))?;
            match (&r.witness, r.result.is(sym::FALSE)) {
                (Some(w), _) => Answer { result: Expr::list(vec![quod_reals::answer::rules(w)]), ..r },
                (None, true) => Answer { result: Expr::list(vec![]), ..r },
                _ => Answer::refused("No single point was picked out of the solutions."),
            }
        }
        Domain::Complexes => return cx.refuse(Kind::Unsupported, "FindInstance works with real or whole numbers here"),
    };
    // What holds everywhere holds at 0.
    let r = if e.is(sym::TRUE) { Answer { result: Expr::list(vec![Expr::list(v.iter().map(|x| Expr::fn2(sym::RULE, x.clone(), 0.into())).collect())]), ..r } } else { r };
    give(cx, r)
}
#[derive(Clone, Copy)]
enum Want {
    Both,
    Value,
    Point,
}
/// The part that was asked for of `{value, {x -> ...}}`, where the greatest value was looked for as the least one of `-f`.
fn turned(cx: &mut Cx, r: Found, up: bool, want: Want, a: &[Expr]) -> F {
    let Found::Weak(v, b) = r else { return Ok(r) };
    let [m, p] = v.args() else { return Ok(Found::Nothing) };
    let m = if up { cx.value(&Expr::call("Expand", vec![Expr::fn2(sym::TIMES, (-1).into(), m.clone())]))? } else { m.clone() };
    Ok(Found::Weak(match want {
        Want::Both => Expr::list(vec![m, p.clone()]),
        Want::Value => m,
        Want::Point => {
            let p: Vec<Expr> = p.args().iter().filter_map(|r| r.args_if(sym::RULE)).map(|r| r[1].clone()).collect();
            if p.iter().any(|p| p.is(sym::INDETERMINATE)) {
                return cx.refuse(Kind::Undefined, "No number reaches this value");
            }
            if a[1].is_list() { Expr::list(p) } else { p[0].clone() }
        }
    }, b))
}
fn optimum(cx: &mut Cx, a: &[Expr], up: bool, want: Want) -> F {
    let v = variables(cx, &a[1])?;
    let (e, needs) = about(cx, &a[0], &v)?;
    if tested(&e) {
        return cx.refuse(Kind::Unsupported, "No method looks for the least or greatest value under tests such as PrimeQ. Element[x, Integers] says that x is a whole number");
    }
    let (f, cons) = match e.args_if(sym::LIST) {
        Some([f, c @ ..]) => (f.clone(), c.to_vec()),
        Some([]) => return cx.refuse(Kind::Input, "There is nothing to optimize"),
        None => (e.clone(), vec![]),
    };
    // Whole numbers: said by the third argument or by a condition
    let on = |e: &Expr| (e.head_name() == Some("Element") && e.len() == 2 && e.args()[1].is(sym::INTEGERS)).then(|| match e.args()[0].head_name() { Some("Alternatives" | "List") => e.args()[0].args().to_vec(), _ => vec![e.args()[0].clone()] });
    let (ints, cons): (Vec<Expr>, Vec<Expr>) = cons.iter().flat_map(crate::within::parts).partition(|c| on(c).is_some());
    let ints: Vec<Expr> = match domain(cx, a.get(2))? {
        Domain::Integers => v.clone(),
        Domain::Reals => ints.iter().filter_map(on).flatten().collect(),
        Domain::Complexes => return cx.refuse(Kind::Unsupported, "A least value needs numbers that can be compared, so real or whole ones"),
    };
    let way = |e: &Expr| if up { Expr::fn2(sym::TIMES, (-1).into(), e.clone()) } else { e.clone() };
    if !ints.is_empty() {
        let every = v.iter().all(|x| ints.contains(x));
        let r = crate::within::whole(cx, &way(&f), &cons, &v, every, &ints)?;
        return turned(cx, r, up, want, a);
    }
    let whole_cons = cons.clone();
    let cons = all([cons, needs].concat());
    let r = within(cx, || if up { quod_reals::minimize::maximize(&f, &cons, &v) } else { quod_reals::minimize::minimize(&f, &cons, &v) })?;
    if r.status == Status::Refused {
        let mut g = crate::within::least(cx, &way(&f), &whole_cons, &v)?;
        if matches!(g, Found::Nothing) && whole_cons.is_empty() {
            g = crate::within::bowl(cx, &way(&f), &v)?;
        }
        if !matches!(g, Found::Nothing) {
            return turned(cx, g, up, want, a);
        }
    }
    let no = |s: &str| r.extra.iter().any(|(n, v)| n == s && v.is(sym::FALSE));
    if no("attained") || no("feasible") || no("bounded") {
        cx.note(sentence(&r.reason));
    }
    let r = match (want, r.status, r.result.args_if(sym::LIST)) {
        (_, Status::Refused, _) | (Want::Both, ..) => r,
        (Want::Value, _, Some([m, _])) => Answer { result: m.clone(), ..r },
        (Want::Point, _, Some([_, p])) => {
            let at: Option<Vec<Expr>> = v.iter().map(|x| p.args().iter().filter_map(|r| r.args_if(sym::RULE)).find(|r| r[0] == *x).map(|r| r[1].clone())).collect();
            match at {
                Some(p) => Answer { result: if a[1].is_list() { Expr::list(p) } else { p[0].clone() }, ..r },
                None => return cx.refuse(Kind::Undefined, sentence(&r.reason)),
            }
        }
        _ => r,
    };
    give(cx, r)
}
const fn f(name: &'static str, usage: &'static str, lo: usize, hi: usize) -> Function {
    Function::new(name, usage).args(lo, hi)
}
pub const FUNCTIONS: &[Function] = &[
    f("Minimize", "Minimize[f, x] is the least value of f and where it is; Minimize[{f, conditions}, {x, y}] with conditions; as third argument Reals or Integers", 2, 3).attrs(HOLD_FIRST).binds(crate::calculus::unknowns).search(|cx, a| optimum(cx, a, false, Want::Both), claims::never).examples(&[("Minimize[x^2-2x,x]", "{-1,{x->1}}"), ("Minimize[{x+y,x^2+y^2<=1},{x,y}][[1]]", "-Sqrt[2]")]),
    f("Maximize", "Maximize[f, x] is the greatest value of f and where it is; Maximize[{f, conditions}, {x, y}] with conditions; as third argument Reals or Integers", 2, 3).attrs(HOLD_FIRST).binds(crate::calculus::unknowns).search(|cx, a| optimum(cx, a, true, Want::Both), claims::never).examples(&[("Maximize[{x y,x+y==10},{x,y}]", "{25,{x->5,y->5}}")]),
    f("MinValue", "the least value of a function, as in MinValue[f, x]", 2, 3).attrs(HOLD_FIRST).binds(crate::calculus::unknowns).search(|cx, a| optimum(cx, a, false, Want::Value), claims::never).examples(&[("MinValue[x^2-2x,x]", "-1")]),
    f("MaxValue", "the greatest value of a function, as in MaxValue[f, x]", 2, 3).attrs(HOLD_FIRST).binds(crate::calculus::unknowns).search(|cx, a| optimum(cx, a, true, Want::Value), claims::never).examples(&[("MaxValue[4-x^2,x]", "4")]),
    f("ArgMin", "where a function has its least value, as in ArgMin[f, x]", 2, 3).attrs(HOLD_FIRST).binds(crate::calculus::unknowns).search(|cx, a| optimum(cx, a, false, Want::Point), claims::never).examples(&[("ArgMin[x^2-2x,x]", "1")]),
    f("ArgMax", "where a function has its greatest value, as in ArgMax[f, x]", 2, 3).attrs(HOLD_FIRST).binds(crate::calculus::unknowns).search(|cx, a| optimum(cx, a, true, Want::Point), claims::never).examples(&[("ArgMax[4-(x-3)^2,x]", "3")]),
    f("Resolve", "Resolve[statement] gives a condition without ForAll and Exists that says the same about real numbers", 1, 2).binds(quantified).search(resolve, claims::never).examples(&[("Resolve[ForAll[x,x^2+1>0]]", "True")]),
    f("FindInstance", "FindInstance[conditions, {x, y}] gives numbers that satisfy them; as third argument Reals or Integers", 2, 3).attrs(HOLD_FIRST).binds(crate::calculus::unknowns).search(instance, claims::never).examples(&[("FindInstance[x^2==4&&x>0,x]", "{{x->2}}")]),
    f("ForAll", "ForAll[x, p] says that p holds for every x", 2, 3).attrs(HOLD_ALL).examples(&[("Resolve[ForAll[x,x^2>=0]]", "True")]),
    f("Exists", "Exists[x, p] says that p holds for some x", 2, 3).attrs(HOLD_ALL).examples(&[("Resolve[Exists[x,x^2<0]]", "False")]),
];
