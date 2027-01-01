//! Pictures and units.
use quod_engine::units;
use quod_expr::{sym, Expr};
use quod_kernel::{attr::*, Basis, Cx, Function, Kind, Out, Span, Stop};
use quod_num::Rat;

type R = Result<Out, Stop>;

/// How many points of a curve are worked out.
const SAMPLES: usize = 801;
/// A picture: one line for each stretch on which the function has real values.
fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let named = |f: &Expr| matches!(f.head_name(), Some("Legended" | "Tooltip"));
    if a.len() > 2 || a.first().is_some_and(|f| named(f) || f.args_if(sym::LIST).is_some_and(|v| v.iter().any(named))) {
        return Ok(Out::Same);
    }
    let Some([x, lo, hi]) = a[1].args_if(sym::LIST).filter(|v| v[0].as_sym().is_some()) else { return cx.refuse(Kind::Input, "Write plots as Plot[f, {x, a, b}]") };
    let number = |cx: &mut Cx, e: &Expr| -> Result<f64, Stop> {
        let e = cx.value(e)?;
        match quod_engine::numeric::real(&e).filter(|v| v.is_finite()) {
            Some(v) => Ok(v),
            None => cx.refuse(Kind::Input, "The plot range must be real numbers"),
        }
    };
    let (lo, hi) = (number(cx, lo)?, number(cx, hi)?);
    if lo >= hi {
        return cx.refuse(Kind::Input, "The plot range must go from a smaller number to a larger one");
    }
    let y = Expr::sym("\u{1}x");
    let body = crate::calculus::renamed(cx, &a[0], x, &y);
    let window = [Expr::fn2(sym::GREATER_EQUAL, y.clone(), Expr::real(lo)), Expr::fn2(sym::LESS_EQUAL, y.clone(), Expr::real(hi))];
    let f = match cx.at_once(&body, &y, &window, Span::Interval) {
        Ok(Ok(f)) => f,
        Ok(Err(why)) => return cx.refuse(Kind::Unsupported, why.replace('\u{1}', "")),
        // fib[x] with a letter goes down for ever, and fib[3] has a value
        Err(Stop::Refuse(r)) if r.kind == Kind::Budget => return one_by_one(cx, &body, &y, lo, hi, Stop::Refuse(r)),
        Err(e) => return Err(e),
    };
    let fs = curves(&f);
    // The size of the answer of a circuit, Abs[1/(1 + I w)], is real, though the way to it is not
    if f.contains_sym(sym::I) || f.any(&mut |t| t.args_if(sym::COMPLEX).is_some()) {
        let ps: Option<Vec<_>> = fs.iter().map(|f| crate::numeric::points(f, std::slice::from_ref(&y))).collect();
        let Err(why) = cx.refuse::<()>(Kind::Undefined, "There are no real values to plot in that range") else { return Ok(Out::Same) };
        return match ps.filter(|ps| (0..5).any(|k| ps.iter().any(|p| p(&[lo + (hi - lo) * (k as f64 + 0.37) / 5.0]).is_finite()))) {
            Some(ps) => {
                cx.spend(SAMPLES as u64 * 8 * f.size())?;
                drawn(cx, lo, hi, fs.len(), |_, t| Ok(Some(ps.iter().map(|p| p(&[t])).collect())))
            }
            None => one_by_one(cx, &Expr::list(fs), &y, lo, hi, why),
        };
    }
    let p = match cx.compile(&fs, std::slice::from_ref(&y)) {
        Ok(p) => Some(p),
        // Values with cases are asked for one by one.
        Err(_) if quod_engine::cases::has(&f, &y) => None,
        // No formula, but maybe a value at each point: what NDSolve gives, or a function for numbers only
        Err(e) => {
            let Err(why) = cx.refuse::<()>(Kind::Unsupported, format!("{} has no value that could be drawn", e.subst_raw(&y, x).text(60).0)) else { return Ok(Out::Same) };
            return one_by_one(cx, &Expr::list(fs), &y, lo, hi, why);
        }
    };
    cx.spend(SAMPLES as u64 * 4 * p.as_ref().map_or(f.size() * 8, |p| p.len() as u64))?;
    drawn(cx, lo, hi, fs.len(), |_, t| Ok(p.as_ref().map_or_else(|| Some(fs.iter().map(|f| quod_engine::numeric::at(f, &y, t).unwrap_or(f64::NAN)).collect()), |p| p.run(&[t]))))
}
/// The curves of a plot. `x[t] /. {{x -> f}, {x -> g}}` has them in lists of lists.
fn curves(f: &Expr) -> Vec<Expr> {
    f.args_if(sym::LIST).map_or_else(|| vec![f.clone()], |v| v.iter().flat_map(curves).collect())
}
/// A function that has no formula, asked for its value at one point after the other.
fn one_by_one(cx: &mut Cx, body: &Expr, y: &Expr, lo: f64, hi: f64, why: Stop) -> R {
    let n = body.args_if(sym::LIST).map_or(1, <[Expr]>::len);
    let at = |cx: &mut Cx, t: f64| -> Result<Option<Vec<f64>>, Stop> {
        let v = cx.quietly(&Expr::call("N", vec![body.subst_raw(y, &Expr::real(t))]), 3_000_000)?;
        let real = |e: &Expr| quod_engine::numeric::real(e).unwrap_or(f64::NAN);
        Ok(v.map(|v| v.args_if(sym::LIST).map_or_else(|| vec![real(&v)], |l| l.iter().map(real).collect())).filter(|v: &Vec<f64>| v.len() == n))
    };
    // Where not one of a few points has a value, 801 of them would only take long
    for k in 0..5 {
        if at(cx, lo + (hi - lo) * (k as f64 + 0.37) / 5.0)?.is_some_and(|v| v.iter().any(|v| v.is_finite())) {
            return drawn(cx, lo, hi, n, at);
        }
    }
    Err(why)
}
/// The curves through the values at evenly spaced points.
fn drawn(cx: &mut Cx, lo: f64, hi: f64, n: usize, at: impl Fn(&mut Cx, f64) -> Result<Option<Vec<f64>>, Stop>) -> R {
    let mut lines: Vec<Vec<Vec<Expr>>> = vec![vec![vec![]]; n];
    let mut seen = 0;
    for k in 0..SAMPLES {
        let t = lo + (hi - lo) * k as f64 / (SAMPLES - 1) as f64;
        let v = at(cx, t)?;
        for (j, l) in lines.iter_mut().enumerate() {
            match v.as_ref().map(|v| v[j]).filter(|v| v.is_finite()) {
                Some(v) => {
                    seen += 1;
                    l.last_mut().unwrap().push(Expr::reals(vec![t, v]));
                }
                None => if !l.last().unwrap().is_empty() { l.push(vec![]) },
            }
        }
    }
    if seen == 0 {
        return cx.refuse(Kind::Undefined, "There are no real values to plot in that range");
    }
    cx.machine();
    cx.note(format!("Sampled at {SAMPLES} points in machine precision; features narrower than the spacing can be missed."));
    let line = |l: Vec<Vec<Expr>>| Expr::call("Line", vec![Expr::list(l.into_iter().filter(|s| s.len() > 1).map(Expr::list).collect())]);
    // Inside a table or a frame it is still a graph: with axes, wider than high, and curves that can be told apart
    let line = |(k, l): (usize, Vec<Vec<Expr>>)| if n > 1 { Expr::list(vec![Expr::sym(["Blue", "Orange", "Cyan", "Pink", "Green", "Purple", "Red"][k % 7]), line(l)]) } else { line(l) };
    let opt = |k: &str, v: Expr| Expr::call("Rule", vec![Expr::sym(k), v]);
    Ok(Out::Done(Expr::call("Graphics", vec![Expr::list(lines.into_iter().enumerate().map(line).collect()), opt("Axes", Expr::sym("True")), opt("AspectRatio", Expr::rat(Rat::frac(3, 5)))])))
}
fn quantity(v: &Rat, unit: &str) -> Expr {
    Expr::call("Quantity", vec![Expr::rat(v.clone()), Expr::str(unit)])
}
fn unit<'a>(e: &'a Expr) -> Option<&'a str> {
    e.as_str().or_else(|| e.as_sym().map(|s| s.name()))
}
/// `Quantity["5 km + 3 m"]` works out what is written.
fn measure(cx: &mut Cx, a: &[Expr]) -> R {
    if let [v, u] = a {
        return Ok(crate::spelling::unit_of(u).map_or(Out::Same, |u| Out::Eval(Expr::call("Quantity", vec![v.clone(), Expr::str(&u)]))));
    }
    let [text] = a else { return Ok(Out::Same) };
    let Some(t) = text.as_str() else { return Ok(Out::Same) };
    match units::calculate(t) {
        Some(Ok(c)) => {
            c.notes.iter().for_each(|n| cx.note(n.clone()));
            Ok(Out::Done(quantity(&c.value, &c.unit)))
        }
        Some(Err(m)) => cx.refuse(Kind::Input, m),
        None => cx.refuse(Kind::Input, "This is not a number with a unit, such as \"5 km\""),
    }
}
fn convert(cx: &mut Cx, a: &[Expr]) -> R {
    // The base units of a quantity alone are found by the area mechanics
    if a.len() < 2 {
        return Ok(Out::Same);
    }
    if let Some(u) = crate::spelling::unit_of(&a[1]) {
        return Ok(Out::Eval(Expr::call("UnitConvert", vec![a[0].clone(), Expr::str(&u)])));
    }
    if a[0].is_list() {
        return Ok(Out::Eval(Expr::list(a[0].args().iter().map(|q| Expr::call("UnitConvert", vec![q.clone(), a[1].clone()])).collect())));
    }
    let (Some([value, from]), Some(to)) = (a[0].args_of("Quantity"), unit(&a[1])) else { return Ok(Out::Same) };
    let Some(from) = unit(from) else { return Ok(Out::Same) };
    let Some(v) = value.as_rat() else {
        // What is no fraction, a decimal or 3 x, is multiplied: both ends of a step of one unit are known exactly
        let at = |k: i64| units::convert(&Rat::from(k), from, to);
        let Some(first) = at(400) else { return cx.refuse(Kind::Input, "I don't know one of those units") };
        let (Ok(p), Some(Ok(q))) = (first, at(401)) else { return cx.refuse(Kind::Input, "These two units do not measure the same") };
        let step = &q.value - &p.value;
        let start = &p.value - &(&step * &Rat::from(400));
        if value.as_real().is_some() {
            cx.machine();
        }
        let v = Expr::fn2(sym::PLUS, Expr::fn2(sym::TIMES, value.clone(), Expr::rat(step)), Expr::rat(start));
        return Ok(Out::Eval(Expr::call("Quantity", vec![v, Expr::str(&p.to)])));
    };
    match units::convert(&v, from, to) {
        None => cx.refuse(Kind::Input, "I don't know one of those units"),
        Some(Err(m)) => cx.refuse(Kind::Input, m),
        Some(Ok(c)) => {
            if !c.offset {
                cx.note(format!("To go from {} to {}, multiply by exactly {}.", c.from, c.to, c.factor));
            }
            c.notes.iter().for_each(|n| cx.note(n.clone()));
            Ok(Out::Done(quantity(&c.value, &c.to)))
        }
    }
}
fn physical(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = unit(&a[0]) else { return Ok(Out::Same) };
    let Some((v, u, name)) = units::constant(n) else { return cx.refuse(Kind::Input, "I don't know that constant") };
    cx.note(format!("{name}, fixed by the SI definition or by convention."));
    Ok(Out::Done(quantity(&v, u)))
}
/// Where a city lies, for areas that ask what the sky or the clock looks like there.
fn city(cx: &mut Cx, a: &[Expr]) -> R {
    let name = a[0].as_str().unwrap_or("");
    let number = |t: &str| Rat::parse(t).map_or_else(Expr::null, Expr::rat);
    match quod_facts::position(name) {
        Ok(Some(p)) => {
            let mut s = quod_expr::Source::new("GeoNames", format!("position of {}, to a hundredth of a degree", p.name));
            s.licence = "CC BY 4.0".into();
            cx.source(std::sync::Arc::new(s));
            if !p.others.is_empty() {
                cx.note(format!("This is {}. For another one, write it with its country or state: {}", p.name, p.others.join("; ")));
            }
            Ok(Out::Done(Expr::list(vec![Expr::str(p.name), Expr::str(p.country), number(p.lat), number(p.lon), Expr::str(p.zone)])))
        }
        Ok(None) => cx.refuse(Kind::Input, format!("The town {name} is not in the table here, which has places of 15,000 people or more and some smaller ones. Take a larger one near it")),
        Err(m) => cx.refuse(Kind::Input, m),
    }
}
/// What a map wants to know about a country. An empty list says that there is no country of this name.
fn country_position(cx: &mut Cx, a: &[Expr]) -> R {
    let c = match quod_facts::country(a[0].as_str().unwrap_or("")) {
        Ok(Some(c)) if !c.is_group() => c,
        Ok(_) => return Ok(Out::Done(Expr::list(vec![]))),
        Err(m) => return cx.refuse(Kind::Input, m),
    };
    let town = quod_facts::position(&format!("{}, {}", c.capital, c.names[0])).ok().flatten();
    let number = |t: Option<&str>| t.and_then(Rat::parse).map_or_else(Expr::null, Expr::rat);
    let mut s = quod_expr::Source::new("GeoNames", "countries, their capitals and neighbours");
    s.licence = "CC BY 4.0".into();
    cx.source(std::sync::Arc::new(s));
    Ok(Out::Done(Expr::list(vec![Expr::str(c.names[0]), Expr::str(c.iso2), Expr::str(c.continent), Expr::str(c.capital), number(town.as_ref().map(|t| t.lat)), number(town.as_ref().map(|t| t.lon)), Expr::list(c.neighbours.iter().map(|n| Expr::str(*n)).collect())])))
}
/// The towns around a place, for areas that deal with maps.
fn towns_near(cx: &mut Cx, a: &[Expr]) -> R {
    let n: Vec<f64> = a.iter().filter_map(|x| x.as_real().or_else(|| x.as_rat().map(|r| r.to_f64()))).collect();
    let [lat, lon, km, people] = n[..] else { return Ok(Out::Same) };
    let v = quod_facts::towns_near(lat, lon, km, people.max(0.0) as u64);
    let mut s = quod_expr::Source::new("GeoNames", "position of towns, to a hundredth of a degree, and their people");
    s.licence = "CC BY 4.0".into();
    cx.source(std::sync::Arc::new(s));
    let number = |t: &str| Rat::parse(t).map_or_else(Expr::null, Expr::rat);
    Ok(Out::Done(Expr::list(v.into_iter().map(|(p, n, _)| Expr::list(vec![Expr::str(p.name), Expr::str(p.country), number(p.lat), number(p.lon), Expr::from(n as i64)])).collect())))
}
/// One figure of all states, or of one country year by year: for areas that compare them.
fn country_table(cx: &mut Cx, a: &[Expr]) -> R {
    let key = a[0].as_str().unwrap_or("");
    let rows: Option<Vec<Expr>> = match a.get(1) {
        None => quod_facts::states(key).map(|v| v.into_iter().map(|(n, part, x, y)| Expr::list(vec![Expr::str(n), Expr::str(part), Expr::rat(x), Expr::from(i64::from(y))])).collect()),
        Some(c) => quod_facts::years(key, c.as_str().unwrap_or("")).map(|v| v.into_iter().map(|(y, x)| Expr::list(vec![Expr::from(i64::from(y)), Expr::rat(x)])).collect()),
    };
    let Some(rows) = rows else { return cx.refuse(Kind::Unsupported, "There are no figures of this kind for this country") };
    let mut s = if key == "area" { quod_expr::Source::new("GeoNames and Wikidata", "areas of countries") } else { quod_expr::Source::new("World Bank, World Development Indicators", format!("{key} of countries")) };
    s.licence = "CC BY 4.0".into();
    cx.source(std::sync::Arc::new(s));
    Ok(Out::Done(Expr::list(rows)))
}
pub const FUNCTIONS: &[Function] = &[
    Function::new("Plot", "Plot[f, {x, a, b}] draws the graph; with options behind that, PlotStyle -> Red, it stays as it is and is drawn as a whole").args(2, 64).attrs(HOLD_ALL | GENERIC).binds(|a| crate::calculus::bound(a).iter().map(|_| Expr::sym("\u{1}x")).collect()).run(Basis::Machine, plot),
    Function::new("Graphics", "a picture"),
    Function::new("Line", "a line through points"),
    // Shapes with a place, which pictures draw and regions measure. A call of one of them is a value
    Function::new("Rectangle", "Rectangle[{0, 0}, {4, 3}] is a rectangle by two opposite corners"),
    Function::new("Cuboid", "Cuboid[{0, 0, 0}, {1, 2, 3}] is a box by two opposite corners"),
    Function::new("Cylinder", "Cylinder[{{0, 0, 0}, {0, 0, 4}}, 3] is a cylinder by the two ends of its axis and its radius"),
    Function::new("Cone", "Cone[{{0, 0, 0}, {0, 0, 4}}, 3] is a cone by the middle of its base, its tip and its radius"),
    Function::new("Tetrahedron", "Tetrahedron[{p1, p2, p3, p4}] is a pyramid by its four corners"),
    Function::new("Quantity", "Quantity[5, \"km\"] is a number with a unit; Quantity[\"5 km + 3 m\"] works out what is written").attrs(FORM).args(1, 2).run(Basis::Exact, measure).examples(&[("Quantity[5,\"Kilonewtons\"/\"Meters\"]", "Quantity[5,\"kN/m\"]"), ("Quantity[\"2 km + 500 m\"]", "Quantity[5/2,\"km\"]")]),
    Function::new("UnitConvert", "UnitConvert[quantity, unit] is the same in another unit: UnitConvert[Quantity[1, \"m/s\"], \"km/h\"]").args(1, 2).run(Basis::Exact, convert).examples(&[("UnitConvert[Quantity[1.5,\"Meters\"/\"Seconds\"],\"KilometersPerHour\"]", "Quantity[5.4,\"km/h\"]"), ("UnitConvert[Quantity[1,\"mi\"],\"km\"]", "Quantity[201168/125000,\"km\"]")]),
    Function::new("CityPosition", "CityPosition[\"Berlin\"] is {name with country, country, latitude, longitude, zone of time} of a town, in degrees").args(1, 1).run(Basis::Exact, city).examples(&[("CityPosition[\"Berlin\"]", "{\"Berlin, Germany\", \"Germany\", 1313/25, 1341/100, \"Europe/Berlin\"}")]),
    Function::new("CountryPosition", "CountryPosition[\"France\"] is {name, two letters, continent, capital, its latitude and longitude, the letters of the neighbours} of a country, and {} if there is none of this name").args(1, 1).run(Basis::Sourced, country_position).examples(&[("CountryPosition[\"holland\"][[1]]", "\"Netherlands\""), ("CountryPosition[\"Paris\"]", "{}")]),
    Function::new("TownsNear", "TownsNear[latitude, longitude, kilometres, people] is {name with country, country, latitude, longitude, people} of the towns of at least this size around a place, nearest first").args(4, 4).run(Basis::Sourced, towns_near).examples(&[("TownsNear[52.5, 13.4, 10, 1000000][[1, 1]]", "\"Berlin, Germany\"")]),
    Function::new("CountryTable", "CountryTable[\"population\"] is {name, continent, number, year} of every state and of the world; CountryTable[\"inflation\", \"Japan\"] is {year, number} of one country").args(1, 2).run(Basis::Sourced, country_table).examples(&[("Length[CountryTable[\"area\"]] > 190", "True"), ("CountryTable[\"inflation\", \"United States\"][[1]]", "{1960,3/2}")]),
    Function::new("PhysicalConstant", "PhysicalConstant[\"speed of light\"]").args(1, 1).run(Basis::Exact, physical),
];
