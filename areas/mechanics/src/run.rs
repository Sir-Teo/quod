//! What no single formula says: a sum over a list, a body that stays where it is, and the shapes of bodies.
use quod_area::{fold, say, unit, Cx, No, Out, R};
use quod_expr::Expr;

fn call(h: &str, v: Vec<Expr>) -> Expr {
    Expr::call(h, v)
}
fn quantity(v: Expr, unit: &str) -> Expr {
    call("Quantity", vec![v, Expr::str(unit)])
}
fn over(a: Expr, b: Expr) -> Expr {
    call("Times", vec![a, call("Power", vec![b, Expr::from(-1)])])
}
/// `g (Sin[alpha] - mu Cos[alpha])`, or 0 where friction holds the body.
pub fn incline(cx: &mut Cx, a: &[Expr]) -> R {
    let (alpha, mu) = (&a[0], &a[1]);
    if cx.decide(&call("GreaterEqual", vec![mu.clone(), Expr::from(0)])) != Some(true) {
        return cx.refuse(No::Input, "A friction coefficient is a number that is not below 0");
    }
    let Some((alpha, _)) = unit::base(alpha) else { return cx.refuse(No::Input, "The slope needs an angle, such as 30 deg") };
    let flat = cx.decide(&call("GreaterEqual", vec![alpha.clone(), Expr::from(0)])) == Some(true);
    if !flat || cx.decide(&call("LessEqual", vec![alpha.clone(), over(Expr::sym("Pi"), Expr::from(2))])) != Some(true) {
        return cx.refuse(No::Input, "The slope has to be from 0 to 90 degrees");
    }
    let pull = cx.value(&call("Plus", vec![call("Sin", vec![alpha.clone()]), call("Times", vec![Expr::from(-1), mu.clone(), call("Cos", vec![alpha])])]))?;
    if cx.decide(&call("LessEqual", vec![pull.clone(), Expr::from(0)])) == Some(true) {
        cx.note("Friction holds the body if it rests. If it moves already, it gets slower and stops");
        return Ok(Out::Done(quantity(Expr::from(0), "m/s^2")));
    }
    let v = cx.value(&call("Times", vec![Expr::frac(980665, 100000), pull]))?;
    Ok(Out::Done(quantity(v, "m/s^2")))
}
/// In m/s, km/h or mph, whichever belongs to the unit of the way.
pub fn speed(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some((way, _)), Some((time, _)), Some(u)) = (unit::base(&a[0]), unit::base(&a[1]), unit::of(&a[0])) else { return cx.refuse(No::Input, "This needs a way and a time, such as 100 km and 2 h") };
    if cx.decide(&call("Greater", vec![time.clone(), Expr::from(0)])) != Some(true) {
        return cx.refuse(No::Input, "The time has to be above 0");
    }
    let is = |name: &str| unit::unit(name).is_some_and(|w| w.factor == u.factor && u.pi == 0);
    let to = if is("km") { "km/h" } else if is("mi") { "mph" } else { "m/s" };
    let v = cx.value(&call("ConvertTo", vec![quantity(over(way, time), "m/s"), Expr::str(to)]))?;
    Ok(Out::Done(v))
}
/// The numbers of the springs in N/m, each above 0.
fn springs(cx: &mut Cx, l: &Expr) -> R<Vec<Expr>> {
    cx.spend(100 * l.len() as u64)?;
    let mut v = vec![];
    for q in l.args() {
        match unit::base(q).filter(|b| Some(b.1) == unit::unit("N/m").map(|u| u.dim)) {
            Some((x, _)) if cx.decide(&call("Greater", vec![x.clone(), Expr::from(0)])) == Some(true) => v.push(x),
            Some(_) => return cx.refuse(No::Input, say!("The stiffness of a spring is above 0, and this is {q}", q)),
            None => return cx.refuse(No::Input, say!("The stiffness of a spring is in newtons per metre, such as 300 N/m, and this is {q}", q)),
        }
    }
    if v.is_empty() { cx.refuse(No::Input, "Give at least one spring") } else { Ok(v) }
}
pub fn parallel(cx: &mut Cx, a: &[Expr]) -> R {
    let v = springs(cx, &a[0])?;
    let v = cx.value(&call("Plus", v))?;
    Ok(Out::Done(quantity(v, "N/m")))
}
pub fn series(cx: &mut Cx, a: &[Expr]) -> R {
    let v = springs(cx, &a[0])?;
    let one = || Expr::from(1);
    let v = cx.value(&over(one(), call("Plus", v.into_iter().map(|k| over(one(), k)).collect())))?;
    Ok(Out::Done(quantity(v, "N/m")))
}
pub fn centre(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, x) = (a[0].args(), a[1].args());
    cx.spend(100 * m.len() as u64)?;
    if m.len() != x.len() || m.is_empty() {
        return cx.refuse(No::Input, say!("There have to be as many places as masses, and these are {n} masses and {k} places", n = m.len(), k = x.len()));
    }
    let base = |q: &Expr, u: &str| unit::base(q).filter(|b| Some(b.1) == unit::unit(u).map(|u| u.dim)).map(|b| b.0);
    let (Some(kg), Some(at)) = (m.iter().map(|q| base(q, "kg")).collect::<Option<Vec<_>>>(), x.iter().map(|q| base(q, "m")).collect::<Option<Vec<_>>>()) else {
        return cx.refuse(No::Input, "This needs a list of masses and a list of places on a line, such as {1 kg, 3 kg} and {0 m, 4 m}");
    };
    if !kg.iter().all(|m| cx.decide(&call("Greater", vec![m.clone(), Expr::from(0)])) == Some(true)) {
        return cx.refuse(No::Input, "Every mass has to be above 0");
    }
    let moments = kg.iter().zip(at).map(|(m, x)| call("Times", vec![m.clone(), x])).collect();
    let v = cx.value(&over(call("Plus", moments), call("Plus", kg)))?;
    Ok(Out::Done(quantity(v, "m")))
}
/// Names of a body, the factor before `m r^2`, and the axis.
const BODIES: &[(&[&str], (i64, i64), &str)] = &[
    (&["ball", "solid ball", "sphere", "solid sphere"], (2, 5), "A solid ball, about an axis through its middle"),
    (&["hollow ball", "hollow sphere", "spherical shell", "thin spherical shell"], (2, 3), "A thin hollow ball, about an axis through its middle"),
    (&["disc", "disk", "solid disc", "solid disk", "cylinder", "solid cylinder", "wheel"], (1, 2), "A solid disc or cylinder, about its own axis"),
    (&["ring", "hoop", "thin ring", "hollow cylinder", "tube", "pipe"], (1, 1), "A thin ring or tube, about its own axis"),
    (&["rod", "thin rod", "stick", "bar", "rod about its center", "rod about its centre"], (1, 12), "A thin rod of this length, about its middle and at a right angle to it"),
    (&["rod at one end", "rod about its end", "rod about one end"], (1, 3), "A thin rod of this length, about one end and at a right angle to it"),
];
pub fn inertia(cx: &mut Cx, a: &[Expr]) -> R {
    let name = fold(a[0].as_str().unwrap_or(""));
    let Some((_, (p, q), how)) = BODIES.iter().find(|b| b.0.contains(&name.trim())) else {
        return cx.refuse(No::Input, say!("The moment of inertia of a {name} is not known here. These are: ball, hollow ball, disc, ring, rod, rod at one end", name));
    };
    cx.note(*how);
    let (Some((m, _)), Some((r, _))) = (unit::base(&a[1]), unit::base(&a[2])) else { return cx.refuse(No::Input, "This needs a mass and a length") };
    if ![&m, &r].iter().all(|x| cx.decide(&call("GreaterEqual", vec![(*x).clone(), Expr::from(0)])) == Some(true)) {
        return cx.refuse(No::Input, "Neither a mass nor a length can be below 0");
    }
    let v = cx.value(&call("Times", vec![Expr::frac(*p, *q), m, call("Power", vec![r, Expr::from(2)])]))?;
    Ok(Out::Done(quantity(v, "kg*m^2")))
}
