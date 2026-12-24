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
    if a.len() > 2 {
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
    let f = match cx.at_once(&crate::calculus::renamed(cx, &a[0], x, &y), &y, &[Expr::fn2(sym::GREATER_EQUAL, y.clone(), Expr::real(lo)), Expr::fn2(sym::LESS_EQUAL, y.clone(), Expr::real(hi))], Span::Interval)? {
        Ok(f) => f,
        Err(why) => return cx.refuse(Kind::Unsupported, why.replace('\u{1}', "")),
    };
    let fs = f.args_if(sym::LIST).map_or(vec![f.clone()], |v| v.to_vec());
    let p = match cx.compile(&fs, std::slice::from_ref(&y)) {
        Ok(p) => Some(p),
        // Values with cases are asked for one by one.
        Err(_) if quod_engine::cases::has(&f, &y) => None,
        Err(e) => return cx.refuse(Kind::Unsupported, format!("{} has no value that could be drawn", e.subst_raw(&y, x).text(60).0)),
    };
    cx.spend(SAMPLES as u64 * 4 * p.as_ref().map_or(f.size() * 8, |p| p.len() as u64))?;
    let mut lines: Vec<Vec<Vec<Expr>>> = vec![vec![vec![]]; fs.len()];
    let mut seen = 0;
    for k in 0..SAMPLES {
        let t = lo + (hi - lo) * k as f64 / (SAMPLES - 1) as f64;
        let v = p.as_ref().map_or_else(|| Some(fs.iter().map(|f| quod_engine::numeric::at(f, &y, t).unwrap_or(f64::NAN)).collect()), |p| p.run(&[t]));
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
    let line = |(k, l): (usize, Vec<Vec<Expr>>)| if fs.len() > 1 { Expr::list(vec![Expr::sym(["Blue", "Orange", "Cyan", "Pink", "Green", "Purple", "Red"][k % 7]), line(l)]) } else { line(l) };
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
    let (Some([v, from]), Some(to)) = (a[0].args_of("Quantity"), unit(&a[1])) else { return Ok(Out::Same) };
    let (Some(v), Some(from)) = (v.as_rat(), unit(from)) else { return Ok(Out::Same) };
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
    Function::new("Print", "Print[e] shows e").attrs(GENERIC).run(Basis::Exact, |cx, a| {
        cx.print(a.iter().map(quod_engine::eval::text).collect::<String>());
        Ok(Out::Done(Expr::null()))
    }).examples(&[("Print[1]", "Null")]),
    Function::new("Plot", "Plot[f, {x, a, b}] draws the graph; with options behind that, PlotStyle -> Red, it stays as it is and is drawn as a whole").args(2, 64).attrs(HOLD_ALL | GENERIC).binds(|a| crate::calculus::bound(a).iter().map(|_| Expr::sym("\u{1}x")).collect()).run(Basis::Machine, plot),
    Function::new("Graphics", "a picture"),
    Function::new("Line", "a line through points"),
    Function::new("Quantity", "Quantity[5, \"km\"] is a number with a unit; Quantity[\"5 km + 3 m\"] works out what is written").attrs(FORM).args(1, 2).run(Basis::Exact, measure).examples(&[("Quantity[\"2 km + 500 m\"]", "Quantity[5/2,\"km\"]")]),
    Function::new("UnitConvert", "UnitConvert[quantity, unit]").args(2, 2).run(Basis::Exact, convert).examples(&[("UnitConvert[Quantity[1,\"mi\"],\"km\"]", "Quantity[201168/125000,\"km\"]")]),
    Function::new("CityPosition", "CityPosition[\"Berlin\"] is {name with country, country, latitude, longitude, zone of time} of a town, in degrees").args(1, 1).run(Basis::Exact, city).examples(&[("CityPosition[\"Berlin\"]", "{\"Berlin, Germany\", \"Germany\", 1313/25, 1341/100, \"Europe/Berlin\"}")]),
    Function::new("CountryTable", "CountryTable[\"population\"] is {name, continent, number, year} of every state and of the world; CountryTable[\"inflation\", \"Japan\"] is {year, number} of one country").args(1, 2).run(Basis::Sourced, country_table).examples(&[("Length[CountryTable[\"area\"]] > 190", "True"), ("CountryTable[\"inflation\", \"United States\"][[1]]", "{1960,3/2}")]),
    Function::new("PhysicalConstant", "PhysicalConstant[\"speed of light\"]").args(1, 1).run(Basis::Exact, physical),
];
