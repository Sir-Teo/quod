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
    if cx.decide(&call("Greater", vec![unit::middle(&time), Expr::from(0)])) != Some(true) {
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

// ---------- on other worlds ----------

/// Names, mass in units of 10^24 kg, mean radius in km and gravity at the surface in m/s^2. Planets by NASA/JPL (gravity at
/// the equator, without the turning); Moon, Sun and Pluto by the NASA Planetary Fact Sheet, December 2026.
const WORLDS: &[(&str, &str, &str, &str)] = &[
    ("moon|earth's moon", "0.07346", "1737.4", "1.62"), ("mercury", "0.330103", "2439.4", "3.70"), ("venus", "4.86731", "6051.8", "8.87"), ("earth", "5.97217", "6371.0084", "9.80665"), ("mars", "0.641691", "3389.5", "3.71"),
    ("jupiter", "1898.125", "69911", "24.79"), ("saturn", "568.317", "58232", "10.44"), ("uranus", "86.8099", "25362", "8.87"), ("neptune", "102.4092", "24622", "11.15"), ("pluto", "0.01303", "1188", "0.62"), ("sun", "1988400", "695700", "274"),
];
fn world(t: &str) -> Option<&'static (&'static str, &'static str, &'static str, &'static str)> {
    let t = fold(t);
    let t = t.trim();
    let t = t.strip_prefix("the ").or(t.strip_prefix("planet ")).unwrap_or(t);
    WORLDS.iter().find(|w| w.0.split('|').any(|n| n == t))
}
pub fn is_world(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| world(t).is_some())
}
pub fn read_world(t: &str) -> Option<Expr> {
    world(t).and_then(|w| w.0.split('|').next()).map(Expr::str)
}
fn number(t: &str) -> Expr {
    unit::exact(t).unwrap_or(Expr::from(0))
}
/// Its gravity, and a sentence that says how good it is.
fn gravity(cx: &mut Cx, e: &Expr) -> R<Expr> {
    let Some(w) = e.as_str().and_then(world) else { return cx.refuse(No::Input, "This is one of the Sun, the Moon, the eight planets and Pluto") };
    let name = w.0.split('|').next().unwrap_or("");
    cx.note(match name {
        "earth" => "Standard gravity, 9.80665 m/s\u{b2}".into(),
        "sun" | "jupiter" | "saturn" | "uranus" | "neptune" => say!("There is no ground on this body: it is meant where its gas is seen, and the gravity there is {g} m/s\u{b2}", g = w.3),
        _ => say!("The gravity there is {g} m/s\u{b2}", g = w.3),
    });
    Ok(number(w.3))
}
/// Gravity on other worlds is known to three digits, and so is what follows from it.
fn three(cx: &mut Cx, v: Expr) -> R<Expr> {
    let v = cx.value(&v)?;
    let x = cx.value(&call("N", vec![v.clone()]))?.as_real().filter(|x| x.is_finite() && *x > 0.0);
    let Some(x) = x else { return Ok(v) };
    let digits = 2 - x.log10().floor() as i32;
    let n = (x * 10f64.powi(digits)).round() as i64;
    cx.value(&call("Times", vec![Expr::from(n), call("Power", vec![Expr::from(10), Expr::from(-digits as i64)])]))
}
fn rule(name: &str, v: Expr) -> Expr {
    call("Rule", vec![Expr::str(name), v])
}
pub fn weight_on(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((m, _)) = unit::base(&a[0]) else { return cx.refuse(No::Input, "This needs a mass, such as 70 kg") };
    let g = gravity(cx, &a[1])?;
    cx.note("The mass is the same everywhere. What changes is the weight, and with it what a bathroom scale shows");
    let n = call("Times", vec![m, g]);
    let shown = three(cx, call("Times", vec![n.clone(), Expr::frac(100_000, 980_665)]))?;
    let n = three(cx, n)?;
    Ok(Out::Done(Expr::list(vec![rule("weight", quantity(n, "N")), rule("a scale from the Earth shows", quantity(shown, "kg"))])))
}
pub fn escape(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(w) = a[0].as_str().and_then(world) else { return cx.refuse(No::Input, "This is one of the Sun, the Moon, the eight planets and Pluto") };
    cx.note("From the surface at the mean radius, straight up and without air. The constant of gravitation is 6.67430e-11 m\u{b3}/(kg s\u{b2})");
    // sqrt(2 G M / r) in km/s: 10^24 kg, km and 10^-11 leave 10^4 m^2/s^2 and with it 10^-2 (km/s)^2 besides
    let square = call("Times", vec![Expr::frac(2 * 667_430, 100_000), number(w.1), call("Power", vec![number(w.2), Expr::from(-1)]), Expr::from(10_000)]);
    let v = three(cx, call("Sqrt", vec![square]))?;
    Ok(Out::Done(quantity(v, "km/s")))
}
pub fn fall_on(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((h, _)) = unit::base(&a[0]).filter(|(h, _)| cx.decide(&call("GreaterEqual", vec![h.clone(), Expr::from(0)])) == Some(true)) else { return cx.refuse(No::Input, "This needs a height that is not below 0") };
    if cx.decide(&call("LessEqual", vec![h.clone(), Expr::from(10_000)])) != Some(true) {
        return cx.refuse(No::Unsupported, "From more than 10 km the gravity of a small body is not the same all the way down");
    }
    let g = gravity(cx, &a[1])?;
    cx.note("From rest and without the resistance of air, which counts on every body that has some");
    let t = three(cx, call("Sqrt", vec![over(call("Times", vec![Expr::from(2), h.clone()]), g.clone())]))?;
    let v = three(cx, call("Sqrt", vec![call("Times", vec![Expr::from(2), h, g])]))?;
    Ok(Out::Done(Expr::list(vec![rule("time", quantity(t, "s")), rule("impact speed", quantity(v, "m/s"))])))
}

// ---------- up and down, and to and fro ----------

/// `v t - g t^2/2`, as long as the body is in the air.
pub fn height_after(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some((v, _)), Some((t, _))) = (unit::base(&a[0]), unit::base(&a[1])) else { return cx.refuse(No::Input, "This needs a speed and a time, such as 10 m/s and 1 s") };
    let g = Expr::frac(980_665, 100_000);
    if cx.decide(&call("GreaterEqual", vec![t.clone(), Expr::from(0)])) != Some(true) || cx.decide(&call("GreaterEqual", vec![v.clone(), Expr::from(0)])) != Some(true) {
        return cx.refuse(No::Input, "Neither the speed nor the time can be below 0");
    }
    let flight = cx.value(&over(call("Times", vec![Expr::from(2), v.clone()]), g.clone()))?;
    if cx.decide(&call("LessEqual", vec![t.clone(), flight.clone()])) != Some(true) {
        let s = cx.value(&call("N", vec![flight]))?.as_real().unwrap_or(0.0);
        return cx.refuse(No::Undefined, say!("It is back on the ground after {s} s", s = format!("{s:.2}")));
    }
    let h = cx.value(&call("Plus", vec![call("Times", vec![v.clone(), t.clone()]), call("Times", vec![Expr::frac(-1, 2), g.clone(), call("Power", vec![t.clone(), Expr::from(2)])])]))?;
    let up = cx.decide(&call("Less", vec![call("Times", vec![g, t]), v])) == Some(true);
    cx.note(if up { "It is still on its way up" } else { "It is not rising any more" });
    Ok(Out::Done(quantity(h, "m")))
}
/// A body on a spring with a force against its motion that grows with the speed.
pub fn damped(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<Expr> = a.iter().filter_map(|q| unit::base(q)).map(|b| b.0).collect();
    let [m, k, d] = &v[..] else { return cx.refuse(No::Input, "This needs a mass, a stiffness and a damping, such as 1 kg, 100 N/m and 2 kg/s") };
    if ![m, k].iter().all(|x| cx.decide(&call("Greater", vec![(*x).clone(), Expr::from(0)])) == Some(true)) || cx.decide(&call("GreaterEqual", vec![d.clone(), Expr::from(0)])) != Some(true) {
        return cx.refuse(No::Input, "Mass and stiffness have to be above 0, and the damping not below 0");
    }
    let times = |v: Vec<&Expr>| call("Times", v.into_iter().cloned().collect());
    let power = |x: Expr, p: Expr| call("Power", vec![x, p]);
    let ratio = cx.value(&over(d.clone(), times(vec![&Expr::from(2), &power(times(vec![m, k]), Expr::frac(1, 2))])))?;
    let slow = cx.value(&over(d.clone(), times(vec![&Expr::from(2), m])))?;
    // The square of the angular speed, below 0 where it creeps
    let square = cx.value(&call("Plus", vec![over(k.clone(), m.clone()), times(vec![&Expr::from(-1), &power(slow.clone(), Expr::from(2))])]))?;
    let below = cx.decide(&call("Greater", vec![square.clone(), Expr::from(0)])) == Some(true);
    let above = cx.decide(&call("Less", vec![square.clone(), Expr::from(0)])) == Some(true);
    let root = |x: Expr| call("Sqrt", vec![x]);
    let mut out = vec![rule("damping ratio", ratio)];
    let half = |rate: Expr| over(call("Log", vec![Expr::from(2)]), rate);
    if below {
        cx.note("It swings, and every swing is smaller than the one before (underdamped)");
        out.push(rule("period", quantity(cx.value(&over(call("Times", vec![Expr::from(2), Expr::sym("Pi")]), root(square)))?, "s")));
        if slow.as_i64() != Some(0) {
            out.push(rule("the swings are half as wide after", quantity(cx.value(&half(slow))?, "s")));
        }
    } else if above {
        cx.note("It creeps back without swinging (overdamped)");
        let rate = call("Plus", vec![slow, call("Times", vec![Expr::from(-1), root(call("Times", vec![Expr::from(-1), square]))])]);
        out.push(rule("at the end the distance halves every", quantity(cx.value(&half(rate))?, "s")));
    } else {
        cx.note("It comes back as fast as it can without swinging (critically damped)");
    }
    Ok(Out::Done(Expr::list(out)))
}
/// `4 Sqrt[l/g] K(sin(a/2)^2)`: a pendulum that swings far takes longer.
pub fn wide_swing(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some((l, _)), Some((angle, _))) = (unit::base(&a[0]), unit::base(&a[1])) else { return cx.refuse(No::Input, "This needs a length and an angle, such as 1 m and 60 deg") };
    let within = |cx: &mut Cx, h: &str, x: &Expr, y: Expr| cx.decide(&call(h, vec![x.clone(), y])) == Some(true);
    if !within(cx, "Greater", &l, Expr::from(0)) || !within(cx, "GreaterEqual", &angle, Expr::from(0)) {
        return cx.refuse(No::Input, "The length has to be above 0, and the amplitude not below 0");
    }
    if !within(cx, "Less", &angle, Expr::sym("Pi")) {
        return cx.refuse(No::Undefined, "At 180 degrees the pendulum stands on its head and need not come back. The amplitude is an angle below that");
    }
    let m = call("Power", vec![call("Sin", vec![call("Times", vec![Expr::frac(1, 2), angle])]), Expr::from(2)]);
    let root = call("Sqrt", vec![call("Times", vec![l, Expr::frac(100_000, 980_665)])]);
    let v = cx.value(&call("N", vec![call("Times", vec![Expr::from(4), root, call("EllipticK", vec![m])])]))?;
    Ok(Out::Done(quantity(v, "s")))
}
