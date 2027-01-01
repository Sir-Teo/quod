//! What a quantity is measured in, what a unit measures, and the formulas of this area by the names of what they give.
use quod_area::{fold, say, unit, Body, Cx, Entry, No, Out, R};
use quod_expr::Expr;

/// Names, the unit of the SI, its name, and the letter that most books use. SI brochure, 9th edition, tables 2, 4, 5 and 6.
const QUANTITIES: &[(&str, &str, &str, &str)] = &[
    ("length|distance", "m", "metre", "l"),
    ("mass", "kg", "kilogram", "m"),
    ("time|duration", "s", "second", "t"),
    ("electric current|current", "A", "ampere", "I"),
    ("temperature|thermodynamic temperature", "K", "kelvin", "T"),
    ("amount of substance", "mol", "mole", "n"),
    ("luminous intensity", "cd", "candela", "I"),
    ("area|surface area", "m^2", "square metre", "A"),
    ("volume", "m^3", "cubic metre", "V"),
    ("speed|velocity", "m/s", "metre per second", "v"),
    ("acceleration", "m/s^2", "metre per second squared", "a"),
    ("force", "N", "newton", "F"),
    ("energy|work|heat|kinetic energy|potential energy", "J", "joule", "E"),
    ("power", "W", "watt", "P"),
    ("pressure|mechanical stress|stress", "Pa", "pascal", "p"),
    ("frequency", "Hz", "hertz", "f"),
    ("density|mass density", "kg/m^3", "kilogram per cubic metre", "rho"),
    ("momentum|impulse", "kg*m/s", "kilogram metre per second", "p"),
    ("torque|moment of force", "N*m", "newton metre", "M"),
    ("angle", "rad", "radian", "alpha"),
    ("angular speed|angular velocity", "rad/s", "radian per second", "omega"),
    ("angular momentum", "kg*m^2/s", "kilogram square metre per second", "L"),
    ("moment of inertia", "kg*m^2", "kilogram square metre", "J"),
    ("spring constant|stiffness", "N/m", "newton per metre", "k"),
    ("viscosity|dynamic viscosity", "Pa*s", "pascal second", "eta"),
    ("kinematic viscosity", "m^2/s", "square metre per second", "nu"),
    ("volume flow|flow rate", "m^3/s", "cubic metre per second", "Q"),
    ("electric charge|charge", "C", "coulomb", "Q"),
    ("voltage|electric potential difference", "V", "volt", "U"),
    ("electric resistance|electrical resistance|resistance", "ohm", "ohm", "R"),
    ("conductance|electric conductance", "S", "siemens", "G"),
    ("capacitance", "F", "farad", "C"),
    ("inductance", "H", "henry", "L"),
    ("magnetic flux", "Wb", "weber", "Phi"),
    ("magnetic flux density", "T", "tesla", "B"),
    ("electric field strength", "V/m", "volt per metre", "E"),
    ("luminous flux", "lm", "lumen", "Phi"),
    ("illuminance", "lx", "lux", "E"),
    ("absorbed dose", "Gy", "gray", "D"),
    ("heat capacity|entropy", "J/K", "joule per kelvin", "C"),
    ("specific heat capacity|specific heat", "J/(kg*K)", "joule per kilogram and kelvin", "c"),
    ("thermal conductivity", "W/(m*K)", "watt per metre and kelvin", "lambda"),
];
fn call(h: &str, v: Vec<Expr>) -> Expr {
    Expr::call(h, v)
}
fn rule(a: Expr, b: Expr) -> Expr {
    call("Rule", vec![a, b])
}
/// Without the article and the spaces at the ends, in small letters.
fn plain(t: &str) -> String {
    let t = fold(t);
    let t = t.trim();
    ["the ", "a ", "an "].iter().find_map(|a| t.strip_prefix(a)).unwrap_or(t).trim().to_string()
}
fn row(name: &str) -> Option<&'static (&'static str, &'static str, &'static str, &'static str)> {
    QUANTITIES.iter().find(|q| q.0.split('|').any(|n| n == name))
}
pub fn is_named(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| row(t).is_some())
}
pub fn read_named(t: &str) -> Option<Expr> {
    let t = plain(t);
    row(&t).map(|_| Expr::str(t))
}
pub fn unit_of(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((_, u, name, letter)) = a[0].as_str().and_then(row) else { return cx.refuse(No::Input, "No quantity of this name is known here") };
    cx.note(say!("It is the {name}. Books often write the quantity as {letter}", name = *name, letter = *letter));
    let base = base_of(u);
    if base.as_deref().is_some_and(|b| b != *u) {
        cx.note(say!("1 {u} = 1 {b}", u = *u, b = base.unwrap_or_default()));
    }
    Ok(Out::Done(Expr::str(*u)))
}
const BASE: [(&str, &str); 8] = [("kg", "mass"), ("m", "length"), ("s", "time"), ("A", "electric current"), ("K", "temperature"), ("mol", "amount of substance"), ("cd", "luminous intensity"), ("rad", "angle")];
/// The base units with their powers; `None` for money, bits and broken powers.
fn powers(u: &str) -> Option<Vec<(&'static str, &'static str, i64)>> {
    let u = unit::unit(u).filter(|u| u.root == 1 && u.coin.is_none())?;
    let v: Vec<_> = BASE.iter().map(|(b, n)| (*b, *n, (u.dim[unit::made(b).iter().position(|x| *x != 0).unwrap_or(0)] / unit::WHOLE) as i64)).filter(|x| x.2 != 0).collect();
    let mut d = unit::NONE;
    for (b, _, p) in &v {
        unit::made(b).iter().enumerate().for_each(|(k, x)| d[k] += x * *p as i32);
    }
    (d == u.dim && !v.is_empty()).then_some(v)
}
/// `kg*m/s^2`
fn base_of(u: &str) -> Option<String> {
    let v = powers(u)?;
    let part = |up: bool| v.iter().filter(|x| (x.2 > 0) == up).map(|x| if x.2.abs() == 1 { x.0.to_string() } else { format!("{}^{}", x.0, x.2.abs()) }).collect::<Vec<_>>();
    let (a, b) = (part(true), part(false));
    let top = if a.is_empty() { "1".into() } else { a.join("*") };
    Some(match b.len() { 0 => top, 1 => format!("{top}/{}", b[0]), _ => format!("{top}/({})", b.join("*")) })
}
/// The name of a unit, such as `N`, `newton` or `kg m^2/s^3`.
pub fn is_unit(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| powers(t).is_some())
}
pub fn read_unit(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = ["a ", "an ", "one ", "the unit ", "unit "].iter().find_map(|a| t.strip_prefix(a)).unwrap_or(t);
    [t.to_string(), t.replace(' ', "*")].into_iter().find(|t| powers(t).is_some()).map(Expr::str)
}
fn known(cx: &mut Cx, a: &Expr) -> R<Vec<(&'static str, &'static str, i64)>> {
    let v = a.as_str().and_then(powers);
    if let Some(v) = v { Ok(v) } else { cx.refuse(No::Input, say!("{u} is no unit that can be written in metres, kilograms, seconds and the other base units", u = a)) }
}
pub fn dimensions(cx: &mut Cx, a: &[Expr]) -> R {
    let v = known(cx, &a[0])?;
    Ok(Out::Done(Expr::list(v.into_iter().map(|(_, n, p)| rule(Expr::str(n), Expr::from(p))).collect())))
}
pub fn in_base(cx: &mut Cx, a: &[Expr]) -> R {
    known(cx, &a[0])?;
    let u = a[0].as_str().unwrap_or("");
    let Some(v) = unit::unit(u) else { return cx.refuse(No::Input, "This unit is not known here") };
    if !v.zero.is_zero() {
        return cx.refuse(No::Input, "This is a place on a scale and no amount: convert a temperature instead, such as 20 degC in K");
    }
    let v = cx.value(&v.base(Expr::from(1)))?;
    Ok(Out::Done(call("Quantity", vec![v, Expr::str(base_of(u).unwrap_or_default())])))
}
pub fn measures(cx: &mut Cx, a: &[Expr]) -> R {
    known(cx, &a[0])?;
    let Some(u) = a[0].as_str().and_then(unit::unit) else { return cx.refuse(No::Input, "This unit is not known here") };
    let v: Vec<_> = QUANTITIES.iter().filter(|q| unit::unit(q.1).is_some_and(|w| w.dim == u.dim)).map(|q| q.0.split('|').next().unwrap_or("")).collect();
    if v.is_empty() {
        return cx.refuse(No::Unsupported, "No quantity with this unit has a name here");
    }
    if v.len() > 1 {
        cx.note("These share their unit, and the unit alone does not say which one is meant");
    }
    Ok(Out::Done(Expr::str(v.join(" or "))))
}
/// `kg m^2/s^3` is the watt. A unit of another size, such as km/h, has no other name here.
pub fn called(cx: &mut Cx, a: &[Expr]) -> R {
    known(cx, &a[0])?;
    let Some(u) = a[0].as_str().and_then(unit::unit) else { return cx.refuse(No::Input, "This unit is not known here") };
    let v: Vec<_> = QUANTITIES.iter().filter(|q| unit::unit(q.1).is_some_and(|w| w.dim == u.dim && w.factor == u.factor)).map(|q| format!("{} ({}), the unit of {}", q.2, q.1, q.0.split('|').next().unwrap_or(""))).collect();
    if v.is_empty() {
        return cx.refuse(No::Unsupported, "No unit of this size has a name here");
    }
    Ok(Out::Done(Expr::str(v.join(" or "))))
}
pub fn is_quantity(_: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::bool(unit::is(&a[0]))))
}
pub fn own_unit(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].args_of("Quantity") {
        Some([_, u]) => Ok(Out::Done(u.clone())),
        _ => cx.refuse(No::Input, "This is no quantity with a unit, such as 3 m/s"),
    }
}

// ---------- formulas ----------

fn names(e: &'static Entry) -> impl Iterator<Item = &'static str> {
    e.ask.first().into_iter().flat_map(|a| a.split('|'))
}
fn formulas() -> impl Iterator<Item = &'static Entry> {
    crate::AREA.entries.iter().filter(|e| matches!(e.body, Body::Relation(_) | Body::System(..)))
}
/// The entry that a name belongs to: `kinetic energy`, `pendulum`, `braking distance`, `period of a pendulum`. What the
/// formula gives comes first, then a letter of a system whose words say enough: `time` alone could be anything.
fn found(name: &str) -> Option<&'static Entry> {
    // "KineticEnergy"
    let joined = (!name.contains(' ') && name.chars().skip(1).any(char::is_uppercase)).then(|| spaced(name));
    let name = joined.as_deref().unwrap_or(name);
    let of = |e: &&'static Entry, thing: &str| names(e).any(|n| n == thing);
    let letter = |e: &&'static Entry, w: &str| matches!(e.body, Body::System(l, _) if l.iter().any(|l| l.1.split('|').any(|n| n == w)));
    let person = folded(name);
    if let Some(e) = ALSO.iter().find(|a| a.0 == person).and_then(|a| formulas().find(|e| e.sig.split('[').next() == Some(a.1))) {
        return Some(e);
    }
    let whole = formulas().find(|e| of(e, name)).or_else(|| formulas().find(|e| name.contains(' ') && letter(e, name)));
    whole.or_else(|| {
        let (what, thing) = name.split_once(" of ")?;
        let thing = plain(thing);
        formulas().find(|e| of(e, &thing) && letter(e, what))
    })
}
/// Laws from outside mechanics that books call by the name of a person: what they say, and what their letters mean.
const LAWS: &[(&str, &str, &str)] = &[
    ("ohms law", "U == R I1", "U voltage, R resistance, I1 current"), ("ideal gas law|ideal gas equation", "p V == n R T", "p pressure, V volume, n amount of substance, R gas constant, T temperature in kelvins"),
    ("boyles law", "p1 V1 == p2 V2", "p1 first pressure, V1 first volume, p2 second pressure, V2 second volume"), ("charless law|charles law", "V1/T1 == V2/T2", "V1 first volume, T1 first temperature in kelvins, V2 second volume, T2 second temperature in kelvins"),
    ("gay lussacs law", "p1/T1 == p2/T2", "p1 first pressure, T1 first temperature in kelvins, p2 second pressure, T2 second temperature in kelvins"), ("coulombs law", "F == k q1 q2/r^2", "F force, k the Coulomb constant, q1 first charge, q2 second charge, r distance"),
    ("snells law|law of refraction", "n1 Sin[t1] == n2 Sin[t2]", "n1 first refractive index, t1 angle of the ray that comes in, n2 second refractive index, t2 angle of the ray that goes on"), ("joules law|joules first law", "P == I1^2 R", "P power, I1 current, R resistance"),
    ("stefan boltzmann law", "P == s A T^4", "P power that is radiated, s Stefan-Boltzmann constant, A surface, T temperature in kelvins"), ("wiens law|wiens displacement law", "l == b/T", "l wavelength of the greatest brightness, b Wien's constant, T temperature in kelvins"),
    ("beer lambert law|beers law", "A == e c l", "A absorbance, e molar absorptivity, c concentration, l length of the path"), ("faradays law", "U == -n DPhi/Dt", "U voltage, n number of turns, DPhi change of the magnetic flux, Dt time for it"),
    ("mass energy equivalence|einsteins formula", "E1 == m c^2", "E1 energy, m mass, c speed of light"),
    ("braggs law|bragg condition", "n l == 2 d Sin[t]", "n order of the reflection, l wavelength, d distance of the planes, t angle between ray and plane"),
    ("lens|thin lens|lens equation|thin lens equation|mirror|mirror equation", "1/f == 1/u + 1/v", "f focal length, u distance of the object, v distance of the image (below 0 for a virtual one)"),
    ("lens power|power of a lens", "P == 1/f", "P power in diopters, f focal length in metres"), ("lensmakers equation|lens makers equation", "1/f == (n - 1) (1/r1 - 1/r2)", "f focal length, n refractive index, r1 first radius, r2 second radius"),
    ("bernoullis law|bernoulli equation|bernoullis equation|bernoullis principle", "p1 + r v1^2/2 + r g h1 == p2 + r v2^2/2 + r g h2", "p1 first pressure, p2 second pressure, v1 first speed, v2 second speed, h1 first height, h2 second height, r density, g standard gravity"),
    ("poiseuilles law|hagen poiseuille law|hagen poiseuille equation", "Q == Pi r^4 Dp/(8 m l)", "Q volume that flows in a unit of time, r radius of the pipe, Dp difference of the pressures, m viscosity, l length of the pipe"),
    ("stokes law|stokes drag", "F == 6 Pi m r v", "F force on a small sphere, m viscosity, r radius, v speed"), ("torricellis law|torricellis theorem", "v == Sqrt[2 g h]", "v speed of the liquid that flows out, g standard gravity, h height of the liquid above the hole"),
    ("archimedes principle|archimedes law", "F == r V g", "F buoyancy, r density of the liquid, V volume under the surface, g standard gravity"), ("lorentz force|magnetic force", "F == q v B Sin[t]", "F force of the magnetic field, q charge, v speed, B magnetic flux density, t angle between speed and field"),
    ("photon energy|energy of a photon|planck einstein relation|planck relation", "E1 == h f", "E1 energy, h Planck constant, f frequency"), ("photoelectric effect|photoelectric equation", "K1 == h f - W", "K1 greatest kinetic energy of an electron, h Planck constant, f frequency of the light, W work function"),
    ("de broglie wavelength|de broglie equation|de broglie relation", "l == h/(m v)", "l wavelength, h Planck constant, m mass, v speed"), ("uncertainty principle|heisenbergs uncertainty principle|heisenberg uncertainty principle", "Dx Dp >= h/(4 Pi)", "Dx uncertainty of the place, Dp uncertainty of the momentum, h Planck constant"),
    ("rydberg equation|rydberg formula", "1/l == R (1/n1^2 - 1/n2^2)", "l wavelength, R Rydberg constant, n1 lower level, n2 upper level"), ("schwarzschild radius", "r == 2 G m/c^2", "r radius, G constant of gravitation, m mass, c speed of light"),
    ("hubbles law|hubble lemaitre law", "v == H d", "v speed at which a galaxy recedes, H Hubble constant, d distance"), ("inverse square law", "J == P/(4 Pi r^2)", "J intensity, P power of the source, r distance"), ("maluss law|malus law", "J1 == J0 Cos[t]^2", "J1 intensity behind the filter, J0 intensity before it, t angle between light and filter"),
    ("doppler effect|doppler shift|doppler equation", "f1 == f (c + v1)/(c - v2)", "f1 frequency that is heard, f frequency that is sent, c speed of sound, v1 speed of the listener towards the source, v2 speed of the source towards the listener"),
    ("radioactive decay|law of radioactive decay", "N1 == N0 2^(-t/h)", "N1 amount that is left, N0 amount at the start, t time, h half-life"), ("arrhenius equation|arrhenius law", "k == A Exp[-Q/(R T)]", "k rate constant, A frequency factor, Q activation energy, R gas constant, T temperature in kelvins"),
    ("henderson hasselbalch equation", "pH == pKa + Log[10, c1/c2]", "pH pH of the buffer, pKa pKa of the acid, c1 concentration of the base, c2 concentration of the acid"), ("gibbs free energy|gibbs energy|gibbs equation", "DG == DH - T DS", "DG change of the free energy, DH change of the enthalpy, DS change of the entropy, T temperature in kelvins"),
    ("capacitance", "C1 == q/U", "C1 capacitance, q charge, U voltage"), ("resistance in parallel|resistors in parallel|parallel resistance", "1/R == 1/R1 + 1/R2", "R resistance of both together, R1 first resistance, R2 second resistance"), ("resistance in series|resistors in series|series resistance", "R == R1 + R2", "R resistance of both together, R1 first resistance, R2 second resistance"),
    ("bmi|body mass index", "B == m/h^2", "B body mass index, m mass in kilograms, h height in metres"),
];
/// These laws of mechanics have the name of a person too.
const ALSO: &[(&str, &str)] = &[("newtons second law", "NewtonForce"), ("hookes law", "SpringForce"), ("newtons law of gravitation", "GravityForce"), ("newtons law of universal gravitation", "GravityForce"), ("keplers third law", "OrbitPeriod")];
fn folded(t: &str) -> String {
    quod_area::fold(t).replace(['\'', '\u{2019}'], "").replace('-', " ")
}
fn law(t: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    let joined = if t.contains(' ') { folded(t) } else { folded(&spaced(t)) };
    LAWS.iter().find(|l| l.0.split('|').any(|n| n == joined))
}
pub fn is_formula(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| found(t).is_some() || law(t).is_some())
}
pub fn read_formula(t: &str) -> Option<Expr> {
    let t = plain(t);
    // Hooke's law
    ["", " law", " equation", " principle"].iter().map(|w| format!("{t}{w}")).find(|t| law(t).is_some()).map(Expr::str).or_else(|| [format!("{t} law"), t].into_iter().find(|t| found(t).is_some()).map(Expr::str))
}
/// `MassDensity` as `mass density`
fn spaced(kind: &str) -> String {
    match kind {
        "Surface" => "area".into(),
        "MassDensity" => "density".into(),
        k => k.chars().enumerate().flat_map(|(i, c)| (i > 0 && c.is_uppercase()).then_some(' ').into_iter().chain(c.to_lowercase())).collect(),
    }
}
/// Constants of nature as the letters that books have for them.
const CONSTANTS: [(&str, &str, &str); 3] = [(g!(), "g", "standard gravity"), (big_g!(), "G", "constant of gravitation"), (light!(), "c", "speed of light")];
pub fn formula(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5000)?;
    let name = a[0].as_str().unwrap_or("");
    let joined = (!name.contains(' ') && name.chars().skip(1).any(char::is_uppercase)).then(|| spaced(name));
    let name = joined.as_deref().unwrap_or(name);
    if let (None, Some((_, f, letters))) = (found(name), law(name)) {
        let mut lines = vec![quod_expr::parse(f).unwrap_or_else(|_| Expr::str(*f))];
        lines.extend(letters.split(", ").filter_map(|l| l.split_once(' ')).map(|(l, w)| rule(Expr::str(l), Expr::str(w))));
        return Ok(Out::Done(cx.value(&Expr::list(lines))?));
    }
    let Some(e) = found(name) else { return cx.refuse(No::Unsupported, say!("No formula for {name} is known here", name)) };
    let read = |t: &str| quod_expr::parse(t).unwrap_or_else(|_| Expr::str(t));
    let (mut lines, mut words): (Vec<Expr>, Vec<Expr>) = (vec![], vec![]);
    match e.body {
        Body::Relation(f) => {
            lines.push(rule(Expr::str(names(e).next().unwrap_or(name)), read(f)));
            // The letters and kinds stand between the brackets of the signature
            let inside = e.sig.split_once('[').and_then(|s| s.1.rsplit_once("] ->")).map_or("", |s| s.0);
            for l in inside.split(", ").filter_map(|p| p.split_once(':')) {
                let own = e.letters.iter().find(|w| w.0 == l.0).and_then(|w| w.1.split('|').next());
                words.push(rule(Expr::str(l.0), Expr::str(own.map_or_else(|| spaced(l.1.split('=').next().unwrap_or("").trim()), String::from))));
            }
        }
        Body::System(letters, equations) => {
            // What was asked for comes first
            let wanted = |w: &str| letters.iter().find(|l| l.1.split('|').any(|n| n == w)).map(|l| format!("{} ==", l.0));
            let wanted = wanted(name).or_else(|| wanted(name.split_once(" of ")?.0)).unwrap_or_default();
            let (first, rest): (Vec<&str>, Vec<&str>) = equations.iter().partition(|q| !wanted.is_empty() && q.starts_with(&wanted));
            lines.extend(first.into_iter().chain(rest).map(read));
            words.extend(letters.iter().map(|l| rule(Expr::str(l.0), Expr::str(l.1.split('|').next().unwrap_or("")))));
        }
        _ => {}
    }
    for (text, letter, what) in CONSTANTS {
        let q = read(text);
        if lines.iter().any(|l| l.any(&mut |t| *t == q)) {
            lines = lines.iter().map(|l| l.rebuild_with(&|t| (*t == q).then(|| Expr::sym(letter)), &mut |t| t)).collect();
            words.push(rule(Expr::str(letter), Expr::str(what)));
        }
    }
    if !e.taken.is_empty() {
        cx.note(e.taken);
    }
    lines.extend(words);
    let v = cx.value(&Expr::list(lines))?;
    Ok(Out::Done(v))
}
pub fn lookup(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5000)?;
    let words = plain(a[0].as_str().unwrap_or(""));
    let mut v: Vec<&str> = formulas().flat_map(names).filter(|n| words.split(' ').all(|w| n.split(' ').any(|m| m == w))).collect();
    v.sort_unstable();
    v.dedup();
    if v.is_empty() {
        return cx.refuse(No::Unsupported, say!("No formula with {words} in its name is known here", words));
    }
    Ok(Out::Done(Expr::list(v.into_iter().map(Expr::str).collect())))
}

// ---------- units that go together ----------

pub fn compatible(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(u) = a[0].as_str().and_then(unit::unit) else { return cx.refuse(No::Input, "This unit is not known here") };
    let name = |t: &'static (&str, &str, &str, &str, &str)| t.0.split(' ').find(|t| !t.is_empty()).or(t.1.split(' ').next()).unwrap_or("");
    let v: Vec<&str> = unit::table::UNITS.iter().map(name).filter(|n| Some(*n) != a[0].as_str() && unit::unit(n).is_some_and(|w| w.dim == u.dim && w.coin.is_none())).collect();
    if v.is_empty() {
        return cx.refuse(No::Unsupported, say!("No other unit for the same as {u} has a name here", u = a[0].as_str().unwrap_or("")));
    }
    cx.note("Units of the metric system can have a prefix besides, such as kilo or milli");
    Ok(Out::Done(Expr::list(v.into_iter().map(Expr::str).collect())))
}
/// The powers for which a product has no unit left: the null space of the table of dimensions.
pub fn combinations(cx: &mut Cx, a: &[Expr]) -> R {
    let dim = |e: &Expr| match e.as_str() { Some(t) => row(&plain(t)).and_then(|q| unit::unit(q.1)).map(|u| u.dim), None => unit::of(e).map(|u| u.dim) };
    let l = a[0].args();
    let Some(dims) = l.iter().map(dim).collect::<Option<Vec<_>>>().filter(|v| (2..=12).contains(&v.len())) else {
        return cx.refuse(No::Input, "Give 2 to 12 quantities, by their names or with their units, such as {\"length\", \"speed\", \"kinematic viscosity\"}");
    };
    let rows: Vec<Expr> = (0..10).map(|k| dims.iter().map(|d| Expr::frac(d[k] as i64, unit::WHOLE as i64)).collect::<Vec<_>>()).filter(|r| r.iter().any(|x| x.as_i64() != Some(0))).map(Expr::list).collect();
    if rows.is_empty() {
        return cx.refuse(No::Input, "None of these has a unit");
    }
    let space = cx.value(&call("NullSpace", vec![Expr::list(rows)]))?;
    let mut out = vec![];
    for k in 0..space.len() {
        let Some(v) = space.at(k).and_then(|v| (0..v.len()).map(|j| v.at(j)?.as_rat()).collect::<Option<Vec<_>>>()) else { continue };
        // Whole numbers, the first of them above 0
        let mut by = v.iter().fold(quod_num::Rat::from(1), |m, r| if (r * &m).is_int() { m } else { &m * &quod_num::Rat::from((r * &m).den().clone()) });
        if v.iter().find(|r| !r.is_zero()).is_some_and(|r| r.to_f64() < 0.0) {
            by = &by * &quod_num::Rat::from(-1);
        }
        out.push(Expr::list(l.iter().zip(&v).filter(|(_, r)| !r.is_zero()).map(|(q, r)| rule(q.clone(), Expr::rat(r * &by))).collect()));
    }
    if out.is_empty() {
        return cx.refuse(No::Undefined, "No product of powers of these is without a unit");
    }
    cx.note("Each line is one product, by the powers of its factors. Any products of them have no unit either");
    Ok(Out::Done(Expr::list(out)))
}

// ---------- quantities in other units ----------

fn split(cx: &mut Cx, q: &Expr) -> R<(Expr, String, unit::Unit)> {
    match (q.args(), unit::of(q)) {
        ([v, u], Some(k)) => Ok((v.clone(), u.as_str().unwrap_or("").into(), k)),
        _ => cx.refuse(No::Input, "This is no quantity with a unit that is known here, such as Quantity[3, \"m/s\"]"),
    }
}
/// So much in metres, kilograms, seconds and the other base units; money and data stay what they are.
pub fn to_base(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u, k) = split(cx, &a[0])?;
    let Some(b) = base_of(&u) else { return Ok(Out::Done(a[0].clone())) };
    let v = cx.value(&k.base(v))?;
    Ok(Out::Done(call("Quantity", vec![v, Expr::str(b)])))
}
/// How many factors a unit is written with.
fn length(u: &str) -> usize {
    u.split(['*', '/']).filter(|p| !p.trim_matches(['(', ')', '1', ' ']).is_empty()).count()
}
/// One unit with a name for a product of several: J for W*s.
pub fn simplify(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u, k) = split(cx, &a[0])?;
    if k.dim == unit::NONE {
        return Ok(Out::Eval(k.base(v)));
    }
    if length(&u) < 2 || k.coin.is_some() {
        return Ok(Out::Done(a[0].clone()));
    }
    let named = ["N", "Pa", "J", "W", "V", "ohm", "C", "F", "S", "T", "Wb", "H", "lm", "lx"].into_iter().find(|n| unit::unit(n).is_some_and(|x| x.dim == k.dim));
    let base = base_of(&u).filter(|b| length(b) < length(&u));
    let Some(to) = named.map(String::from).or(base) else { return Ok(Out::Done(a[0].clone())) };
    if to == "J" && u.contains('m') && u.contains('N') {
        cx.note("A torque in newton metres has the same unit, and nobody calls that one joule");
    }
    let Some(w) = unit::unit(&to) else { return Ok(Out::Done(a[0].clone())) };
    let v = cx.value(&w.show(k.base(v)))?;
    Ok(Out::Done(call("Quantity", vec![v, Expr::str(to)])))
}
pub fn dimensions_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, u, _) = split(cx, &a[0])?;
    dimensions(cx, &[Expr::str(u)])
}
/// Do all of these measure the same? Quantities and units in quotes; a plain number has no unit.
pub fn same_kind(cx: &mut Cx, a: &[Expr]) -> R {
    let given: Vec<&Expr> = a.iter().filter(|e| !e.is_sym("None")).collect();
    let mut dims = vec![];
    for e in given {
        let u = match e.as_str() { Some(t) => unit::unit(t), None => unit::of(e) };
        let Some(u) = u else { return cx.refuse(No::Input, say!("{u} is no unit that is known here", u = e)) };
        dims.push((u.dim, u.coin));
    }
    Ok(Out::Done(Expr::bool(dims.windows(2).all(|w| w[0].0 == w[1].0))))
}
/// The units of `MixedUnit[{"h", "min", "s"}]`.
fn mixed_parts(e: &Expr) -> Option<Vec<&str>> {
    let [l] = e.args_of("MixedUnit")? else { return None };
    l.is_list().then(|| l.args().iter().map(Expr::as_str).collect::<Option<Vec<_>>>()).flatten().filter(|v| (2..=6).contains(&v.len()))
}
pub fn is_mixed(e: &Expr) -> bool {
    mixed_parts(e).is_some()
}
/// Whole numbers of all units but the last: 1 h, 23 min, 20 s.
/// `Hours` is h, where a unit has a symbol.
fn short(n: &str) -> &str {
    let low = n.to_lowercase();
    let is = |w: &str| w == low || low.strip_suffix('s') == Some(w);
    if n.len() < 4 { return n }
    unit::table::UNITS.iter().find(|u| !u.0.is_empty() && u.1.split(' ').any(is)).and_then(|u| u.0.split(' ').next()).unwrap_or(n)
}
pub fn mixed(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u, k) = split(cx, &a[0])?;
    let Some(names) = mixed_parts(&a[1]) else { return Ok(Out::Same) };
    let mut units = vec![];
    for n in &names {
        let Some(x) = unit::unit(n).filter(|x| x.zero.is_zero() && x.pi == k.pi) else { return cx.refuse(No::Input, say!("The unit {n} is not known here", n = *n)) };
        if x.dim != k.dim || x.coin != k.coin {
            return cx.refuse(No::Input, say!("{a} and {b} are units of different things", a = u.as_str(), b = *n));
        }
        units.push((x, *n));
    }
    if units.windows(2).any(|w| w[0].0.factor <= w[1].0.factor) {
        return cx.refuse(No::Input, "Write the largest unit first and the smallest one last");
    }
    let v = cx.value(&v)?;
    let Some(r) = v.as_rat().or_else(|| v.as_real().and_then(quod_num::Rat::from_f64)).filter(|_| k.zero.is_zero()) else { return cx.refuse(No::Input, "Only a number can be split into whole units") };
    let mut left = &r * &k.factor;
    let minus = left.is_neg();
    if minus {
        left = -&left;
    }
    let mut out = vec![];
    for (i, (x, n)) in units.iter().enumerate() {
        let all = &left / &x.factor;
        let take = if i + 1 == units.len() { all } else { all.floor().into() };
        left = &left - &(&take * &x.factor);
        let shown = if v.as_real().is_some() && i + 1 == units.len() { Expr::real(take.to_f64()) } else { Expr::rat(take) };
        out.push(call("Quantity", vec![if minus { cx.value(&call("Times", vec![Expr::from(-1), shown]))? } else { shown }, Expr::str(&if n.len() < 4 { n.to_string() } else { n.to_lowercase() })]));
    }
    let said: Vec<String> = out.iter().filter_map(|q| q.args_of("Quantity")).map(|q| format!("{} {}", q[0], short(q[1].as_str().unwrap_or("")))).collect();
    cx.note(say!("In one line: {said}", said = said.join(" ")));
    Ok(Out::Done(Expr::list(out)))
}
/// A product such as `kg m/s^2` in which something can only be a unit.
pub fn read_product(t: &str) -> Option<Expr> {
    let sure = t.split(|c: char| !c.is_alphabetic()).any(|w| matches!(w, "kg" | "mol" | "Pa" | "kPa" | "MPa" | "kJ" | "kW" | "Hz" | "ohm" | "lb" | "ft" | "km"));
    read_unit(t).filter(|u| sure && u.as_str().is_some_and(|u| length(u) > 1))
}
pub fn is_product(e: &Expr) -> bool {
    is_unit(e) && e.as_str().is_some_and(|u| length(u) > 1)
}
pub fn around_list(_: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Eval(call("MeanAround", vec![a[0].clone()])))
}
