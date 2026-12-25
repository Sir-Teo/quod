//! Lengths, angles, products and sums of vectors, and what they span.
use crate::{read::*, tool::*};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

fn same(cx: &mut Cx, a: &Expr, b: &Expr) -> R<()> {
    if a.len() == b.len() { return Ok(()) }
    cx.refuse(No::Input, say!("The two vectors have different numbers of parts, {n} and {m}. If a part is missing, write 0 for it", n = a.len(), m = b.len()))
}
fn products(a: &Expr, b: &Expr) -> Expr {
    s(part(a).iter().zip(part(b)).map(|(x, y)| format!("({x})*({y})")).collect::<Vec<_>>().join(" + "))
}
fn dot(cx: &mut Cx, a: &Expr, b: &Expr) -> R<Expr> {
    ask(cx, "Simplify[aa.bb]", &[("aa", a), ("bb", b)])
}
pub fn size(cx: &mut Cx, a: &Expr) -> R<Expr> {
    ask(cx, "Simplify[Sqrt[aa.aa]]", &[("aa", a)])
}
fn real(cx: &mut Cx, a: &Expr) -> R<()> {
    // For complex parts the first vector is conjugated, and there are two customs
    if a.any(&mut |t| t.is_sym("I") || t.head_name() == Some("Complex")) || a.args().iter().any(|t| t.to_string().contains('I') && value(cx, t).is_none() && t.variables().is_empty()) { return cx.refuse(No::Unsupported, "This is for vectors with real parts. Dot and Norm also take complex numbers") }
    rough(cx, a);
    Ok(())
}
pub fn length(cx: &mut Cx, a: &[Expr]) -> R {
    real(cx, &a[0])?;
    let r = size(cx, &a[0])?;
    cx.step("SquaresStep", s(format!("sqrt({})", part(&a[0]).iter().map(|x| format!("({x})^2")).collect::<Vec<_>>().join(" + "))), r.clone());
    done(r)
}
const NOWHERE: &str = "The zero vector has no direction";
pub fn along(cx: &mut Cx, a: &[Expr]) -> R {
    real(cx, &a[0])?;
    let l = size(cx, &a[0])?;
    if zero(&l) { return cx.refuse(No::Undefined, NOWHERE) }
    let v = ask(cx, "Simplify[aa/ll]", &[("aa", &a[0]), ("ll", &l)])?;
    cx.step("LengthStep", a[0].clone(), l);
    cx.step("OverLengthStep", a[0].clone(), v.clone());
    done(v)
}
pub fn scalar(cx: &mut Cx, a: &[Expr]) -> R {
    same(cx, &a[0], &a[1])?;
    real(cx, &a[0])?;
    real(cx, &a[1])?;
    let r = dot(cx, &a[0], &a[1])?;
    cx.step("PairsStep", products(&a[0], &a[1]), r.clone());
    if zero(&r) { cx.note("It is 0, so the two vectors are perpendicular") }
    done(r)
}
pub fn cross(cx: &mut Cx, a: &[Expr]) -> R {
    same(cx, &a[0], &a[1])?;
    if a[0].len() != 3 { return cx.refuse(No::Input, "The cross product needs vectors with three parts, so write (1, 0, 0) for i. For two parts there is the area that they span, SpannedArea") }
    real(cx, &a[0])?;
    real(cx, &a[1])?;
    let v = ask(cx, "Simplify[Cross[aa, bb]]", &[("aa", &a[0]), ("bb", &a[1])])?;
    let (p, q, r) = (part(&a[0]), part(&a[1]), part(&v));
    if r.len() == 3 { for (n, (j, k)) in [(1, 2), (2, 0), (0, 1)].into_iter().enumerate() { cx.step("CrossStep", s(format!("({})*({}) - ({})*({})", p[j], q[k], p[k], q[j])), r[n].clone()); } }
    if r.iter().all(zero) { cx.note("It is the zero vector, so the two vectors are parallel") } else { cx.note("It is perpendicular to both. In the other order it points the other way") }
    done(v)
}
/// The angle in radians, exactly.
fn between(cx: &mut Cx, a: &Expr, b: &Expr) -> R<Expr> {
    same(cx, a, b)?;
    real(cx, a)?;
    real(cx, b)?;
    let (l, m) = (size(cx, a)?, size(cx, b)?);
    if zero(&l) || zero(&m) { return cx.refuse(No::Undefined, "The zero vector has no direction, so there is no angle") }
    let d = dot(cx, a, b)?;
    let c = ask(cx, "Simplify[dd/(ll mm)]", &[("dd", &d), ("ll", &l), ("mm", &m)])?;
    // Machine numbers may end a little above 1
    let c = match c.as_real() { Some(x) if x.abs() > 1.0 => Expr::real(x.signum()), _ => c };
    cx.step("PairsStep", products(a, b), d);
    cx.step("LengthStep", a.clone(), l);
    cx.step("LengthStep", b.clone(), m);
    let v = ask(cx, "Simplify[ArcCos[cc]]", &[("cc", &c)])?;
    cx.step("CosineStep", c, v.clone());
    Ok(v)
}
pub fn angle(cx: &mut Cx, a: &[Expr]) -> R {
    let v = between(cx, &a[0], &a[1])?;
    done(v)
}
pub fn angle_degrees(cx: &mut Cx, a: &[Expr]) -> R {
    let v = between(cx, &a[0], &a[1])?;
    match degrees(cx, &v)? {
        Some(d) => { cx.note(say!("In radians: {v}", v = v)); if d.as_i64() == Some(90) { cx.note("They are perpendicular") } done(unit(d)) }
        None => { cx.note("In radians"); done(v) }
    }
}
pub fn projection(cx: &mut Cx, a: &[Expr]) -> R {
    same(cx, &a[0], &a[1])?;
    real(cx, &a[0])?;
    real(cx, &a[1])?;
    let b = dot(cx, &a[1], &a[1])?;
    if zero(&b) { return cx.refuse(No::Undefined, "Nothing can be projected onto the zero vector") }
    let d = dot(cx, &a[0], &a[1])?;
    let k = ask(cx, "Simplify[dd/bb]", &[("dd", &d), ("bb", &b)])?;
    let v = ask(cx, "Simplify[kk vv]", &[("kk", &k), ("vv", &a[1])])?;
    cx.step("PairsStep", products(&a[0], &a[1]), d);
    cx.step("PairsStep", products(&a[1], &a[1]), b);
    cx.step("ShadowStep", k, v.clone());
    done(v)
}
pub fn component(cx: &mut Cx, a: &[Expr]) -> R {
    same(cx, &a[0], &a[1])?;
    real(cx, &a[0])?;
    real(cx, &a[1])?;
    let l = size(cx, &a[1])?;
    if zero(&l) { return cx.refuse(No::Undefined, "Nothing can be projected onto the zero vector") }
    let d = dot(cx, &a[0], &a[1])?;
    let v = ask(cx, "Simplify[dd/ll]", &[("dd", &d), ("ll", &l)])?;
    cx.step("PairsStep", products(&a[0], &a[1]), d);
    cx.step("LengthStep", a[1].clone(), l);
    cx.note("It is negative if the angle between the two is more than 90 degrees");
    done(v)
}
pub fn sum(cx: &mut Cx, a: &[Expr]) -> R {
    rough(cx, &a[0]);
    let v = ask(cx, "Simplify[Total[vv]]", &[("vv", &a[0])])?;
    for k in 0..v.len().min(6) { cx.step("AddStep", s(part(&a[0]).iter().filter_map(|r| r.at(k)).map(|x| format!("({x})")).collect::<Vec<_>>().join(" + ")), v.at(k).unwrap_or_else(|| Expr::from(0))); }
    if v.args().iter().all(|x| value(cx, x).is_some()) && !v.args().iter().all(zero) {
        let l = size(cx, &v)?;
        let t = short(cx, &l);
        cx.note(say!("Its length is {l}, about {t}", l, t));
    }
    done(v)
}
pub fn difference(cx: &mut Cx, a: &[Expr]) -> R {
    same(cx, &a[0], &a[1])?;
    rough(cx, &a[0]);
    rough(cx, &a[1]);
    let v = ask(cx, "Simplify[aa - bb]", &[("aa", &a[0]), ("bb", &a[1])])?;
    done(v)
}
/// Where a vector points: in the plane from the x-axis counterclockwise, in space the angle with each axis.
pub fn direction(cx: &mut Cx, a: &[Expr]) -> R {
    let v = &a[0];
    real(cx, v)?;
    let l = size(cx, v)?;
    if zero(&l) { return cx.refuse(No::Undefined, NOWHERE) }
    let p = part(v);
    if p.iter().any(|x| value(cx, x).is_none()) { return cx.refuse(No::Input, "This needs numbers, because the direction depends on their signs") }
    match p.len() {
        2 => {
            let r = ask(cx, "Simplify[ArcTan[xx, yy]]", &[("xx", &p[0]), ("yy", &p[1])])?;
            let r = if value(cx, &r).is_some_and(|x| x < 0.0) { ask(cx, "Simplify[rr + 2 Pi]", &[("rr", &r)])? } else { r };
            cx.note("Counted from the x-axis, counterclockwise, from 0 to 360 degrees. A compass counts from the north and clockwise");
            let Some(d) = degrees(cx, &r)? else { return done(r) };
            done(unit(d))
        }
        3 => {
            let mut o = vec![];
            for (x, n) in p.iter().zip(["with the x-axis", "with the y-axis", "with the z-axis"]) {
                let r = ask(cx, "Simplify[ArcCos[Simplify[xx/ll]]]", &[("xx", x), ("ll", &l)])?;
                let Some(d) = degrees(cx, &r)? else { return done(r) };
                o.push(rule(n, unit(d)));
            }
            cx.note("The squares of the cosines of these three angles add up to 1");
            done(Expr::list(o))
        }
        _ => cx.refuse(No::Unsupported, "Directions are given here for two and three parts"),
    }
}
pub fn from_length(cx: &mut Cx, a: &[Expr]) -> R {
    if value(cx, &a[0]).is_some_and(|x| x < 0.0) { return cx.refuse(No::Input, "A length is not below 0") }
    rough(cx, &a[0]);
    // 43.3 N, because Sqrt[3]*25 N says nothing about a force
    let (l, u) = match a[0].args_of("Quantity") { Some([l, u]) => (l.clone(), Some(u.clone())), _ => (a[0].clone(), None) };
    let v = ask(cx, "Simplify[{ll Cos[tt], ll Sin[tt]}]", &[("ll", &l), ("tt", &a[1])])?;
    let v = match u {
        Some(u) => { let p = part(&v); cx.rests_on(quod_area::Basis::Machine); Expr::list(p.iter().map(|x| Expr::call("Quantity", vec![if x.as_rat().is_some() { x.clone() } else { value(cx, x).map_or(x.clone(), Expr::real) }, u.clone()])).collect()) }
        None => v,
    };
    cx.note("The angle is counted from the x-axis, counterclockwise");
    done(v)
}
// ---------- several vectors ----------
fn rank(cx: &mut Cx, m: &Expr) -> R<usize> {
    if m.any(&mut |t| t.as_real().is_some()) { cx.note("Some parts are decimals. They were taken as exactly what is written"); }
    let r = ask(cx, "MatrixRank[Rationalize[mm, 0]]", &[("mm", m)])?;
    match r.as_i64() { Some(n) => Ok(n as usize), None => cx.refuse(No::Unsupported, "The rank of these vectors could not be found") }
}
fn letters(cx: &mut Cx, m: &Expr) -> R<()> {
    if m.variables().is_empty() { return Ok(()) }
    cx.refuse(No::Unsupported, "This needs numbers: with letters the answer depends on what they stand for")
}
pub fn independent(cx: &mut Cx, a: &[Expr]) -> R {
    letters(cx, &a[0])?;
    let (n, r) = (a[0].len(), rank(cx, &a[0])?);
    cx.step("RankStep", a[0].clone(), Expr::from(r as i64));
    if r == n { cx.note("Only with all factors 0 do they add up to the zero vector"); return done(Expr::bool(true)) }
    // One way to add them up to nothing
    let z = ask(cx, "First[NullSpace[Transpose[Rationalize[mm, 0]]]]", &[("mm", &a[0])])?;
    let z = part(&z);
    let t: Vec<String> = z.iter().zip(part(&a[0])).filter(|(c, _)| !zero(c)).map(|(c, v)| if c.is_int(1) { said_vector(&v) } else { format!("({c})*{}", said_vector(&v)) }).collect();
    if t.len() <= 6 { cx.note(say!("They depend on each other: {sum} = 0", sum = t.join(" + "))) }
    done(Expr::bool(false))
}
pub fn dimension(cx: &mut Cx, a: &[Expr]) -> R {
    letters(cx, &a[0])?;
    let r = rank(cx, &a[0])?;
    done(Expr::from(r as i64))
}
/// The first ones that do not depend on those before them.
pub fn basis(cx: &mut Cx, a: &[Expr]) -> R {
    letters(cx, &a[0])?;
    let (mut b, mut r) = (vec![], 0);
    for v in part(&a[0]) {
        b.push(v);
        let n = rank(cx, &Expr::list(b.clone()))?;
        if n == r { b.pop(); } else { r = n }
        if r == a[0].at(0).map_or(0, |v| v.len()) { break }
    }
    if b.is_empty() { return cx.refuse(No::Undefined, "These are all the zero vector, so they span only the origin") }
    cx.note(say!("Taken from the given vectors in their order. There are many bases, and all have {r} vectors", r));
    done(Expr::list(b))
}
pub fn combine(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, w) = (&a[0], &a[1]);
    letters(cx, v)?;
    letters(cx, w)?;
    if w.at(0).is_none_or(|r| r.len() != v.len()) { return cx.refuse(No::Input, "All vectors need the same number of parts") }
    let (r, n) = (rank(cx, w)?, w.len());
    let all = Expr::list(part(w).into_iter().chain([v.clone()]).collect());
    if rank(cx, &all)? > r { return cx.refuse(No::Undefined, "This vector is no combination of the others: it does not lie in what they span") }
    let c = ask(cx, "LinearSolve[Transpose[Rationalize[ww, 0]], Rationalize[vv, 0]]", &[("ww", w), ("vv", v)])?;
    let back = ask(cx, "cc.Rationalize[ww, 0] - Rationalize[vv, 0]", &[("cc", &c), ("ww", w), ("vv", v)])?;
    if !part(&back).iter().all(zero) || c.len() != n { return cx.refuse(No::Unsupported, "The factors could not be found") }
    if r < n { cx.note("There are many ways, because these vectors depend on each other. This is one of them") }
    cx.step("CombineStep", s(part(&c).iter().zip(part(w)).map(|(c, v)| format!("({c})*{}", said_vector(&v))).collect::<Vec<_>>().join(" + ")), v.clone());
    done(c)
}
pub fn gram_schmidt(cx: &mut Cx, a: &[Expr]) -> R {
    letters(cx, &a[0])?;
    real(cx, &a[0])?;
    if a[0].len() > 8 { return cx.refuse(No::Unsupported, "At most 8 vectors here. Orthogonalize takes more") }
    if rank(cx, &a[0])? < a[0].len() { return cx.refuse(No::Undefined, "These vectors depend on each other, so one of them would become the zero vector. Leave it out") }
    let (mut u, mut e): (Vec<Expr>, Vec<Expr>) = (vec![], vec![]);
    for v in part(&a[0]) {
        let mut w = v.clone();
        for q in &u { w = ask(cx, "Simplify[ww - (vv.qq)/(qq.qq) qq]", &[("ww", &w), ("vv", &v), ("qq", q)])?; }
        cx.step("TakeAwayStep", v, w.clone());
        let n = ask(cx, "Simplify[ww/Sqrt[ww.ww]]", &[("ww", &w)])?;
        cx.step("OverLengthStep", w.clone(), n.clone());
        u.push(w);
        e.push(n);
    }
    cx.note("In another order of the vectors the result is another one");
    done(Expr::list(vec![rule("perpendicular", Expr::list(u)), rule("and of length 1", Expr::list(e))]))
}
pub fn triple(cx: &mut Cx, a: &[Expr]) -> R {
    a[..3].iter().for_each(|v| rough(cx, v));
    let c = ask(cx, "Simplify[Cross[bb, cc]]", &[("bb", &a[1]), ("cc", &a[2])])?;
    let r = ask(cx, "Simplify[aa.cc]", &[("aa", &a[0]), ("cc", &c)])?;
    cx.step("CrossFirstStep", s(format!("{} x {}", said_vector(&a[1]), said_vector(&a[2]))), c.clone());
    cx.step("PairsStep", products(&a[0], &c), r.clone());
    if zero(&r) { cx.note("It is 0, so the three vectors lie in one plane") } else { cx.note("Its size is the volume of the box that the three span, and its sign says whether they stand like thumb, first and middle finger of the right hand") }
    done(r)
}
pub fn volume(cx: &mut Cx, a: &[Expr]) -> R {
    let v = ask(cx, "Simplify[Abs[Det[{aa, bb, cc}]]]", &[("aa", &a[0]), ("bb", &a[1]), ("cc", &a[2])])?;
    a[..3].iter().for_each(|v| rough(cx, v));
    done(v)
}
/// The area of the parallelogram, in the plane and in space.
pub fn spanned(cx: &mut Cx, a: &Expr, b: &Expr) -> R<Expr> {
    same(cx, a, b)?;
    real(cx, a)?;
    real(cx, b)?;
    let q = ask(cx, "Simplify[(aa.aa) (bb.bb) - (aa.bb)^2]", &[("aa", a), ("bb", b)])?;
    let v = ask(cx, "Simplify[Sqrt[qq]]", &[("qq", &q)])?;
    cx.step("GramStep", q, v.clone());
    Ok(v)
}
pub fn area(cx: &mut Cx, a: &[Expr]) -> R {
    let v = spanned(cx, &a[0], &a[1])?;
    done(v)
}
pub fn triangle(cx: &mut Cx, a: &[Expr]) -> R {
    same(cx, &a[0], &a[1])?;
    same(cx, &a[0], &a[2])?;
    let u = ask(cx, "bb - aa", &[("aa", &a[0]), ("bb", &a[1])])?;
    let v = ask(cx, "bb - aa", &[("aa", &a[0]), ("bb", &a[2])])?;
    let r = spanned(cx, &u, &v)?;
    if zero(&r) { cx.note("The three points lie on one line") }
    let r = ask(cx, "Simplify[rr/2]", &[("rr", &r)])?;
    done(r)
}
/// Both in one answer, because "magnitude and direction" asks for both.
pub fn length_direction(cx: &mut Cx, a: &[Expr]) -> R {
    let l = size(cx, &a[0])?;
    let quod_area::Out::Done(d) = direction(cx, a)? else { return cx.refuse(No::Unsupported, "The direction could not be found") };
    let d = if d.is_list() { part(&d) } else { vec![rule("direction", d)] };
    done(Expr::list([rule("length", l)].into_iter().chain(d).collect()))
}
pub fn coplanar(cx: &mut Cx, a: &[Expr]) -> R {
    letters(cx, &a[0])?;
    if a[0].at(0).is_none_or(|v| v.len() != 3) { return cx.refuse(No::Input, "This is a question about vectors with three parts") }
    let r = rank(cx, &a[0])?;
    cx.step("RankStep", a[0].clone(), Expr::from(r as i64));
    done(Expr::bool(r < 3))
}
