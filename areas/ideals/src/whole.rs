//! Ideals of whole numbers: all sums of multiples of some numbers, which are the multiples of their greatest common divisor.
use quod_area::{Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Int;

fn numbers(e: &Expr) -> Vec<Int> {
    (0..e.len()).filter_map(|k| e.at(k)?.as_int().cloned()).collect()
}
fn findings(name: &str, a: &[Expr], says: String, rest: Vec<(&str, Expr)>) -> R {
    let v = [("Says", Expr::str(says))].into_iter().chain(rest).map(|(k, v)| Expr::call("Rule", vec![Expr::str(k), v])).collect();
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call(name, a.to_vec())]), Expr::list(v)])))
}
pub fn said(e: &Expr) -> String {
    format!("({})", numbers(e).iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "))
}
/// The divisor, and the factors that make it: 2 = -1·4 + 1·6
fn divisor(v: &[Int]) -> (Int, Vec<Int>) {
    let (mut g, mut f) = (Int::ZERO, vec![]);
    for n in v {
        let (d, x, y) = g.xgcd(n);
        for k in &mut f { *k = &*k * &x }
        f.push(y);
        g = d;
    }
    if g.is_neg() { g = -&g; for k in &mut f { *k = -&*k } }
    (g, f)
}
/// 7·4 - 2·6
fn sum(v: &[Int], f: &[Int]) -> String {
    let mut t = String::new();
    for (n, k) in v.iter().zip(f).filter(|p| !p.1.is_zero()) {
        t += match (t.is_empty(), k.is_neg()) { (true, true) => "-", (true, false) => "", (false, true) => " - ", (false, false) => " + " };
        t += &format!("{}·{}", k.abs(), if n.is_neg() { format!("({n})") } else { n.to_string() });
    }
    t
}
pub fn ideal(_: &mut Cx, a: &[Expr]) -> R {
    let v = numbers(&a[0]);
    let (g, f) = divisor(&v);
    if g.is_zero() { return findings("IntegerIdeal", a, "This ideal holds only 0".into(), vec![("Made by", Expr::from(0))]) }
    let one = if v.len() > 1 { format!(", because {g} = {}", sum(&v, &f)) } else { String::new() };
    findings("IntegerIdeal", a, if g.is_one() { format!("{} is all whole numbers{one}", said(&a[0])) } else { format!("{} is ({g}): all multiples of {g}{one}", said(&a[0])) }, vec![("Made by", Expr::int(g.clone())), ("Prime", Expr::bool(quod_num::prime::is_prime(&g) == Some(true)))])
}
pub fn member(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(n), v) = (a[0].as_int().cloned(), numbers(&a[1])) else { return cx.refuse(No::Input, "Ask about a whole number") };
    let (g, f) = divisor(&v);
    let (q, r) = if g.is_zero() { (Int::ZERO, n.clone()) } else { n.divrem(&g) };
    let says = if !r.is_zero() { format!("No: {} holds only {}, and {n} is not among them", said(&a[1]), if g.is_zero() { "0".into() } else { format!("the multiples of {g}") }) } else if n.is_zero() { "Yes: 0 lies in every ideal".into() } else { format!("Yes: {n} = {}", sum(&v, &f.iter().map(|k| k * &q).collect::<Vec<_>>())) };
    findings("IntegerIdealMember", a, says, vec![("Member", Expr::bool(r.is_zero()))])
}
/// What two ideals have in common, and what they make together
pub fn both(_: &mut Cx, a: &[Expr]) -> R {
    let ((g, _), (h, _)) = (divisor(&numbers(&a[0])), divisor(&numbers(&a[1])));
    let (d, _, _) = g.xgcd(&h);
    let m = if d.is_zero() { Int::ZERO } else { (&g * &h).divrem(&d).0.abs() };
    findings("IntegerIdealPair", a, format!("({g}) and ({h}) have the multiples of {m} in common, their least common multiple; together they make ({d}), their greatest common divisor"), vec![("In common", Expr::int(m)), ("Together", Expr::int(d)), ("Product", Expr::int(&g * &h))])
}
/// Two numbers with a known sum and product are the roots of t^2 - s t + p.
pub fn pair(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(s), Some(p)) = (a[0].as_rat(), a[1].as_rat()) else { return cx.refuse(No::Input, "Give the sum and the product as numbers") };
    let quarter = &(&s * &s) * &quod_num::Rat::frac(1, 4);
    let t = Expr::sym("t");
    let eq = Expr::call("Equal", vec![Expr::call("Plus", vec![Expr::call("Power", vec![t.clone(), Expr::from(2)]), Expr::call("Times", vec![Expr::rat(-&s), t.clone()]), Expr::rat(p.clone())]), Expr::from(0)]);
    let v = cx.value(&Expr::call("Solve", vec![eq.clone(), t]))?;
    let v: Vec<Expr> = (0..v.len()).filter_map(|k| v.at(k)?.at(0)?.args_of("Rule").map(|r| r[1].clone())).collect();
    let [x, y] = match &v[..] { [x] => [x.clone(), x.clone()], [x, y] => [x.clone(), y.clone()], _ => return cx.refuse(No::Unsupported, "The two numbers could not be found") };
    let says = if p > quarter { format!("No real numbers do this: with the sum {s} the product is at most {quarter}, for {0} and {0}. With complex numbers they are {x} and {y}", &s * &quod_num::Rat::frac(1, 2)) } else { format!("The numbers are {x} and {y}") };
    findings("NumbersFromSumAndProduct", a, says, vec![("Real", Expr::bool(p <= quarter)), ("The numbers", Expr::list(vec![x, y])), ("Both solve", Expr::str(cx.value(&eq)?.to_string().replace("==", "=")))])
}
