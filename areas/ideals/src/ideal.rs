//! What polynomials make together: membership, intersection, quotient, radical, dimension and common solutions.
use crate::system::{call, items, neat, too_long, System, LIMIT};
use crate::value::{proves, written};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_poly::{groebner::{self, Basis, Order}, Poly};

fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
fn rule(k: &str, v: Expr) -> Expr {
    call("Rule", vec![Expr::str(k), v])
}
fn findings(name: &str, a: &[Expr], says: String, rest: Vec<(&str, Expr)>) -> R {
    let v = [("Says", Expr::str(says))].into_iter().chain(rest).map(|(k, v)| rule(k, v)).collect();
    done(call("Findings", vec![call("Hold", vec![call(name, a.to_vec())]), Expr::list(v)]))
}
/// Letters in the order of the alphabet, as x before y before z, or in the order that is given.
fn open(cx: &Cx, lists: &[&Expr], letters: &Expr) -> R<(System, Vec<Vec<Poly>>)> {
    let mut v: Vec<Expr> = if letters.is_sym("Automatic") { vec![] } else { items(letters) };
    if v.iter().any(|x| x.as_sym().is_none() || x.variables().is_empty()) { return cx.refuse(No::Input, "The letters are a list such as {x, y}") }
    let mut rest: Vec<Expr> = lists.iter().flat_map(|l| l.variables()).filter(|x| !v.contains(x)).collect();
    rest.sort_by_key(|x| x.to_string());
    rest.dedup();
    v.extend(rest);
    let mut s = System::letters(&v);
    let mut out = vec![];
    for l in lists {
        let mut ps = vec![];
        for e in items(l) { ps.push(s.poly(cx, &e)?) }
        out.push(ps);
    }
    if !s.new.is_empty() { return cx.refuse(No::Unsupported, "Here only polynomials can stand, without a division by a letter and without functions") }
    Ok((s, out))
}
fn shown(cx: &mut Cx, s: &System, ps: &[Poly]) -> R<Vec<Expr>> {
    ps.iter().map(|p| s.value(cx, &neat(p))).collect()
}
fn make(cx: &Cx, ps: &[Poly], n: usize, o: Order, factors: bool) -> R<Basis> {
    Basis::new(ps, n, o, LIMIT, factors).map_or_else(|| too_long(cx), Ok)
}
fn some<T>(cx: &Cx, v: Option<T>) -> R<T> {
    v.map_or_else(|| too_long(cx), Ok)
}
pub fn basis(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = open(cx, &[&a[0]], &a[1])?;
    let o = match a[2].as_str() { Some("Lexicographic") => Order::Lex, Some("DegreeLexicographic") => Order::Graded, Some("DegreeReverseLexicographic") => Order::Grevlex, _ => return cx.refuse(No::Input, "The orders are \"Lexicographic\", \"DegreeLexicographic\" and \"DegreeReverseLexicographic\"") };
    let b = make(cx, &p[0], s.vars(), o, false)?;
    if s.vars() > 1 { cx.note(say!("The order of the letters is {v}, and another order gives another basis", v = s.gens.all().iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" before "))) }
    if b.is_all() { cx.note("The basis is 1: the polynomials have no common zero, not even a complex one") }
    let v = shown(cx, &s, &b.polys())?;
    done(Expr::list(v))
}
pub fn reduce(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = open(cx, &[&a[0], &a[1]], &a[2])?;
    if p[1].iter().any(Poly::is_zero) { return cx.refuse(No::Input, "Nothing can be divided by 0") }
    let (q, r) = some(cx, groebner::divided(&p[0][0], &p[1], Order::Lex))?;
    let q = q.iter().map(|q| s.value(cx, q)).collect::<R<Vec<_>>>()?;
    cx.note("Quotients and rest. The rest depends on the order of the divisors, unless they are a Gröbner basis");
    let r = s.value(cx, &r)?;
    done(Expr::list(vec![Expr::list(q), r]))
}
/// The rest alone, with the divisors as they are listed, and beside it the one that hangs on no order of theirs
pub fn rest(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = open(cx, &[&a[0], &a[1]], &Expr::sym("Automatic"))?;
    if p[1].iter().any(Poly::is_zero) { return cx.refuse(No::Input, "Nothing can be divided by 0") }
    let (_, r) = some(cx, groebner::divided(&p[0][0], &p[1], Order::Lex))?;
    let v = s.value(cx, &r)?;
    if p[1].len() > 1 {
        let sure = some(cx, make(cx, &p[1], s.vars(), Order::Lex, false)?.rest(&p[0][0]))?;
        if sure == r { cx.note("Division by a Gröbner basis of these polynomials leaves the same") } else { let t = s.value(cx, &sure)?; cx.note(say!("Divided in the order in which they are listed; another order can leave something else. Division by a Gröbner basis of them always leaves {t}", t)) }
    }
    done(v)
}
/// Over the fractions: is every product that belongs to the ideal there because of one of its factors?
pub fn prime(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = open(cx, &[&a[0]], &Expr::sym("Automatic"))?;
    let b = make(cx, &p[0], s.vars(), Order::Grevlex, false)?;
    let tell = |says: String, prime: bool, most: bool| findings("IdealPrimeQ", a, says, vec![("Prime", Expr::bool(prime)), ("Maximal", Expr::bool(most))]);
    if b.is_all() { return tell("No: this ideal holds 1 and with it every polynomial, and such an ideal is not called prime".into(), false, false) }
    let ps = b.polys();
    if let [f] = &ps[..] {
        let e = s.show(f);
        let v = cx.value(&call("FactorList", vec![e]))?;
        let v: Vec<(Expr, i64)> = items(&v).iter().filter_map(|r| Some((r.at(0)?, r.at(1)?.as_i64()?))).filter(|r| !r.0.variables().is_empty()).collect();
        let e = s.value(cx, f)?;
        if let [(_, 1)] = v[..] {
            let one = s.vars() == 1;
            let more = if one && f.degree(0) > 1 { ". With complex numbers in place of the fractions it would not be prime: there it has a factor for each of its roots" } else { "" };
            return tell(format!("Yes, over the fractions: {e} cannot be written as a product of smaller polynomials{more}"), true, one);
        }
        let t = v.iter().map(|(f, n)| if *n == 1 { format!("({f})") } else { format!("({f})^{n}") }).collect::<Vec<_>>().join("·");
        return tell(format!("No: {t} belongs to it, and none of these factors alone does"), false, false);
    }
    if b.dimension() != Some(0) { return cx.refuse(No::Unsupported, "This is settled here for one polynomial, and for several with finitely many common zeros") }
    let r = some(cx, groebner::radical(&b, 300, LIMIT))?;
    for f in r.polys() { if !some(cx, b.rest(&f))?.is_zero() { let e = s.value(cx, &f)?; return tell(format!("No: a power of {e} belongs to it, and {e} itself does not"), false, false) } }
    let n = some(cx, groebner::parts(&r, 300, LIMIT))?.len();
    if n > 1 { return tell(format!("No: its zeros fall into {n} parts, and a product of polynomials that are 0 on one part each belongs to it without its factors"), false, false) }
    tell("Yes, over the fractions: all its zeros belong together, and dividing by it gives a field".into(), true, true)
}
pub fn member(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = open(cx, &[&a[0], &a[1]], &Expr::sym("Automatic"))?;
    let (f, ps) = (&p[0][0], &p[1]);
    let b = make(cx, ps, s.vars(), Order::Grevlex, true)?;
    let (q, r) = some(cx, b.written(f))?;
    let e = s.value(cx, f)?;
    if r.is_zero() {
        if !proves(f, &q, ps) { return cx.refuse(No::Unsupported, "The factors did not pass the test of multiplying out") }
        let t = written(cx, &s, &q, ps)?;
        let factors = q.iter().map(|q| s.value(cx, q)).collect::<R<Vec<_>>>()?;
        return findings("IdealMembership", a, format!("Yes: {e} = {t}"), vec![("Member", Expr::bool(true)), ("Factors", Expr::list(factors))]);
    }
    let zero = some(cx, groebner::vanishes(ps, f, LIMIT))?;
    let mut rest = vec![("Member", Expr::bool(false)), ("Rest", s.value(cx, &r)?)];
    let mut says = format!("No: divided by a Gröbner basis of these polynomials, {e} leaves the rest {}", s.value(cx, &r)?);
    if zero {
        // The least power that belongs to it
        let mut f_n = f.clone();
        for n in 2..=12 {
            f_n = some(cx, f_n.try_mul(f))?;
            if some(cx, b.rest(&f_n))?.is_zero() { rest.push(("Smallest power", Expr::from(n))); says.push_str(&format!(". But its power {n} belongs to them, so it is 0 wherever all of them are 0")); break }
        }
    }
    findings("IdealMembership", a, says, rest)
}
pub fn member_q(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = open(cx, &[&a[0], &a[1]], &Expr::sym("Automatic"))?;
    let b = make(cx, &p[1], s.vars(), Order::Grevlex, false)?;
    let r = some(cx, b.rest(&p[0][0]))?;
    done(Expr::bool(r.is_zero()))
}
/// Two sets that make the same: each of the one belongs to the other.
pub fn equal(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = open(cx, &[&a[0], &a[1]], &Expr::sym("Automatic"))?;
    for (x, y) in [(0, 1), (1, 0)] {
        let b = make(cx, &p[x], s.vars(), Order::Grevlex, false)?;
        for f in &p[y] { if !some(cx, b.rest(f))?.is_zero() { let f = s.value(cx, f)?; cx.note(say!("{f} belongs only to the {n} set", f, n = if y == 0 { "first" } else { "second" })); return done(Expr::bool(false)) } }
    }
    done(Expr::bool(true))
}
fn two(cx: &mut Cx, a: &[Expr], f: fn(&[Poly], &[Poly], usize) -> Option<Vec<Poly>>, note: &'static str) -> R {
    let (s, p) = open(cx, &[&a[0], &a[1]], &Expr::sym("Automatic"))?;
    let v = some(cx, f(&p[0], &p[1], LIMIT))?;
    cx.note(note);
    let v = shown(cx, &s, &v)?;
    done(Expr::list(v))
}
pub fn intersection(cx: &mut Cx, a: &[Expr]) -> R {
    two(cx, a, groebner::intersection, "What belongs to both. Its zeros are those of the one and those of the other together")
}
pub fn quotient(cx: &mut Cx, a: &[Expr]) -> R {
    two(cx, a, groebner::quotient, "The polynomials whose products with the second ones belong to the first")
}
pub fn saturation(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = open(cx, &[&a[0], &a[1]], &Expr::sym("Automatic"))?;
    let v = some(cx, groebner::saturation(&p[0], &p[1][0], LIMIT))?;
    let f = s.value(cx, &p[1][0])?;
    cx.note(say!("What is left if the zeros with {f} = 0 are taken away", f));
    let v = shown(cx, &s, &v)?;
    done(Expr::list(v))
}
/// For finitely many zeros only.
fn finite(cx: &Cx, s: &System, ps: &[Poly]) -> R<Basis> {
    let b = make(cx, ps, s.vars(), Order::Grevlex, false)?;
    if b.dimension().is_some_and(|d| d > 0) { return cx.refuse(No::Unsupported, "These polynomials have infinitely many common zeros. This is worked out here for finitely many") }
    Ok(b)
}
pub fn radical(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = open(cx, &[&a[0]], &Expr::sym("Automatic"))?;
    let v = if let [f] = &p[0][..] {
        // One polynomial: each factor once
        let e = s.show(f);
        vec![cx.value(&call("Expand", vec![call("Apply", vec![Expr::sym("Times"), call("Map", vec![Expr::sym("First"), call("Rest", vec![call("FactorList", vec![e])])])])]))?]
    } else { let b = finite(cx, &s, &p[0])?; let r = some(cx, groebner::radical(&b, 300, LIMIT))?; shown(cx, &s, &r.polys())? };
    cx.note("All polynomials that are 0 at every common zero");
    done(Expr::list(v))
}
pub fn parts(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = open(cx, &[&a[0]], &Expr::sym("Automatic"))?;
    let b = finite(cx, &s, &p[0])?;
    if b.is_all() { return cx.refuse(No::Undefined, "The polynomials have no common zero, so there are no parts") }
    let r = some(cx, groebner::radical(&b, 300, LIMIT))?;
    let mut v = vec![];
    for q in some(cx, groebner::parts(&r, 300, LIMIT))? { v.push(Expr::list(shown(cx, &s, &q.polys())?)) }
    cx.note("Each part has zeros that belong together over the fractions: a point with rational coordinates stands alone, those with roots come with their partners");
    done(Expr::list(v))
}
pub fn dimension(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = open(cx, &[&a[0]], &a[1])?;
    let b = make(cx, &p[0], s.vars(), Order::Grevlex, false)?;
    match b.dimension() {
        None => { cx.note("There is no common zero, not even a complex one, which is counted as -1"); done(Expr::from(-1)) }
        Some(d) => {
            cx.note(match d { 0 => "Finitely many points", 1 => "The common zeros are a curve, perhaps with single points", 2 => "The common zeros are a surface, perhaps with curves and points", _ => "So many of the letters can be chosen freely" });
            done(Expr::from(d as i64))
        }
    }
}
/// How many common solutions there are, and how many of them are real; if there is none, why.
pub fn solutions(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = open(cx, &[&a[0]], &Expr::sym("Automatic"))?;
    let b = make(cx, &p[0], s.vars(), Order::Grevlex, false)?;
    if b.is_all() {
        let (q, r) = some(cx, make(cx, &p[0], s.vars(), Order::Grevlex, true)?.written(&Poly::one()))?;
        let mut says = "There is no solution, not even a complex one".to_string();
        if r.is_zero() && proves(&Poly::one(), &q, &p[0]) { let t = written(cx, &s, &q, &p[0])?; if t.chars().count() < 200 { says.push_str(&format!(". If each bracket were 0, this would say 1 = 0: 1 = {t}")) } }
        return findings("CommonSolutionCount", a, says, vec![("Complex", Expr::from(0)), ("Real", Expr::from(0))]);
    }
    let vars = s.gens.all().iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
    if let Some(d @ 1..) = b.dimension() { return findings("CommonSolutionCount", a, format!("There are infinitely many solutions for {vars}, if complex numbers count: {} of the letters can be chosen freely", if d == 1 { "one".to_string() } else { d.to_string() }), vec![("Dimension", Expr::from(d as i64))]) }
    let Some((c, r)) = b.points(400) else { return too_long(cx) };
    let times = b.standard(400).map_or(c, |v| v.len());
    let n = |k: usize, w: &str| if k == 1 { format!("1 {w}solution") } else { format!("{k} {w}solutions") };
    let says = if c == r { format!("There {} for {vars}, {}", if r == 1 { "is 1 solution".into() } else { format!("are {r} solutions") }, if r == 1 { "and it is real" } else { "all of them real" }) } else { format!("There {} {} for {vars}. With complex numbers there are {c}", if r < 2 { "is" } else { "are" }, if r == 0 { "no real solution".into() } else { n(r, "real ") }) };
    let mut rest = vec![("Real", Expr::from(r as i64)), ("Complex", Expr::from(c as i64))];
    if times > c { rest.push(("With multiplicity", Expr::from(times as i64))) }
    findings("CommonSolutionCount", a, says, rest)
}
