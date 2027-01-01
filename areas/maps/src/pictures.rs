//! Which map answers which question.
use crate::geodesic::{along, between, P};
use crate::map::*;
use crate::place::*;
use crate::shapes::{all, country_at};
use crate::things::{find, find_as, own_name, thing, Sort};
use quod_area::{draw::num, say, Cx, No, Say, R};
use quod_expr::Expr;

const EARTH: &str = "Borders as Natural Earth has them: they show who administers a place, which is not always who has a right to it";
fn drawn(cx: &mut Cx, notes: Vec<String>) {
    source(cx, "Natural Earth", "outlines, borders, rivers and towns, 1:50 million, edition 5.2", "public domain");
    cx.note(EARTH);
    // A map of the world has some twenty of them, and a list of all would hide the answer
    if notes.len() > 6 { cx.note(say!("Hatched are {n} areas that more than one country claims. The map of a country names those in it", n = notes.len() as i64)) } else if !notes.is_empty() { cx.note(Say::raw(format!("Hatched, because more than one country claims it: {}", notes.join("; ")))) }
}
/// Name, middle, and kilometres from the left to the right and from below to above.
const PARTS: [(&str, P, P); 7] = [
    ("Africa", [1.0, 17.5], [8200.0, 8300.0]), ("Antarctica", [-90.0, 0.0], [6200.0, 5600.0]), ("Asia", [28.0, 88.0], [10800.0, 9600.0]), ("Europe", [53.0, 17.0], [5000.0, 4700.0]),
    ("North America", [43.0, -92.0], [9400.0, 8800.0]), ("South America", [-22.0, -60.0], [6200.0, 7900.0]), ("Oceania", [-19.0, 150.0], [8800.0, 6600.0]),
];
/// "kenya", "europe", "the world"; also a town, a river, a mountain. What it is, is found out when the map is drawn.
pub fn read_region(t: &str) -> Option<Expr> {
    let low = plain(t);
    if low.contains(|c: char| c.is_ascii_digit()) || matches!(low.as_str(), "world" | "earth" | "globe") { return if low.contains(char::is_alphabetic) && !low.contains(|c: char| c.is_ascii_digit()) { Some(Expr::str("the world")) } else { read_place(t) } }
    crate::things::read_part(t).or_else(|| read_place(t))
}
pub fn map(cx: &mut Cx, a: &[Expr]) -> R {
    let name = at(&a[0]).as_str().unwrap_or("");
    if let Some(p) = crate::things::part(name) { return if p == "the world" { world(cx) } else { part(cx, p) } }
    if find(name).is_none() {
        if let Some(l) = land(cx, name)? { return country(cx, &l) }
    }
    spot(cx, a)
}
fn world(cx: &mut Cx) -> R {
    let c = colours();
    let mut m = Map::world();
    let notes = m.land(&|k, _| c.get(&k).copied().unwrap_or("ground"), 0);
    for (n, p) in [("Africa", [8.0, 20.0]), ("Asia", [48.0, 88.0]), ("Europe", [53.0, 22.0]), ("North America", [47.0, -100.0]), ("South America", [-10.0, -58.0]), ("Australia", [-25.0, 134.0]), ("Antarctica", [-81.0, 40.0])] { m.name(p, n, "ink", false); }
    drawn(cx, notes);
    cx.note("Every country is as large here as it is compared with the others, by the projection Equal Earth");
    done(m.done("The world with its countries"))
}
fn part(cx: &mut Cx, name: &str) -> R {
    let Some((_, at, wide)) = PARTS.iter().find(|p| p.0 == name) else { return cx.refuse(No::Input, "There is no map of this part of the world here") };
    let c = colours();
    let mut m = Map::framed(View::Around(*at), [0.0, 0.0], wide[0], wide[1]);
    let notes = m.land(&|k, l| if l.part == name { c.get(&k).copied().unwrap_or("ground") } else { "faint" }, 0);
    let mut v: Vec<_> = all().countries.iter().filter(|c| c.part == name).collect();
    // The large ones get their names first
    v.sort_by(|a, b| extent(b).total_cmp(&extent(a)));
    for l in v { m.country(l, "ink"); }
    drawn(cx, notes);
    cx.note("Names stand where there is room for them; ask for the map of a country to see more");
    done(m.done(say!("Map of {name} with its countries", name)))
}
fn extent(c: &crate::shapes::Country) -> f64 {
    body(c).0.iter().map(|l| { let [a, b, c, d] = ends(l.iter()); (b - a) * (d - c) }).sum()
}
fn country(cx: &mut Cx, l: &Land) -> R {
    let Some((k, c)) = all().countries.iter().enumerate().find(|(_, c)| c.code == l.code) else { return cx.refuse(No::Unsupported, say!("There is no outline of {name} here", name = l.name)) };
    let (pieces, less) = body(c);
    let view = View::Around(middle(&pieces));
    let places: Vec<P> = pieces.iter().flat_map(|l| l.iter().copied()).collect();
    let mut m = Map::new(view, &places, 1.16);
    let notes = m.land(&|j, _| if j == k { "tint3" } else { "ground" }, 6);
    let mut towns: Vec<_> = all().towns.iter().filter(|t| t.code == l.code).collect();
    towns.sort_by_key(|t| (!t.capital, t.rank));
    for t in towns.iter().take(9) { m.town([t.at[1], t.at[0]], t.name, if t.capital { 4.0 } else { 2.5 }, "ink", t.capital); }
    for o in all().countries.iter().filter(|o| o.code != l.code) { m.country(o, "dim"); }
    drawn(cx, notes);
    if less { cx.note(say!("Parts of {name} that lie far away are left out", name = crate::lands::the(&l.name))) }
    done(m.done(say!("Map of {name} with its capital {capital}, larger towns and the countries around it", name = l.name, capital = l.capital)))
}
/// Where a place lies: the lands around it.
pub fn river(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].as_str().and_then(|t| find_as(&[Sort::River], t)) { Some(k) => spot(cx, &[Expr::str(own_name(k))]), None => cx.refuse(No::Input, say!("There is no river {e} in the table here", e = a[0])) }
}
pub fn spot(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(t) = a[0].as_str().and_then(find).map(thing).filter(|t| t.sort == Sort::River) {
        let s = course(t);
        if s.is_empty() { return cx.refuse(No::Unsupported, say!("The course of {name} is not on the map here", name = t.the())) }
        let mut m = Map::new(View::Around(middle(&s)), &s.iter().flat_map(|l| l.iter().copied()).collect::<Vec<_>>(), 1.3);
        let notes = around(&mut m, 2);
        m.river(&s);
        drawn(cx, notes);
        return done(m.done(say!("The course of {name}", name = t.the())));
    }
    let p = place(cx, &a[0])?;
    // As much around it as the thing itself is large, and so much that its lands can be recognised
    let wide = p.thing.map(thing).and_then(|t| t.size(crate::things::Figure::Area)).map_or(0.0, |a| 3.0 * a.sqrt());
    let w = wide.clamp(1800.0, 11000.0);
    let mut m = Map::framed(View::Around(p.at), [0.0, 0.0], w, w * 0.8);
    let notes = around(&mut m, 4);
    m.town(p.at, &short(&p), 5.0, "bad", true);
    names(&mut m);
    drawn(cx, notes);
    done(m.done(say!("A map with {name} in the middle", name = p.name)))
}
fn around(m: &mut Map, rivers: u8) -> Vec<String> {
    let c = colours();
    m.land(&|k, _| c.get(&k).copied().unwrap_or("ground"), rivers)
}
fn names(m: &mut Map) {
    let mut v: Vec<_> = all().countries.iter().filter(|c| m.sees([c.label[1], c.label[0]])).collect();
    v.sort_by(|a, b| extent(b).total_cmp(&extent(a)));
    for c in v { m.country(c, "dim"); }
}
pub fn route(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (place(cx, &a[0])?, place(cx, &a[1])?);
    let w = between(p.at, q.at);
    if w.metres < 1000.0 { return cx.refuse(No::Input, "Both places are the same here, so there is no way to draw") }
    let mut way: Vec<P> = along(p.at, q.at, 128).into_iter().map(|p| [p[1], p[0]]).collect();
    // A line along the meridian of 180° is taken for the seam of the map and left out, so the way runs a kilometre beside it, all on
    // the side of the place that lies there
    let side = if [&p, &q].iter().any(|p| p.at[1] <= -179.989) { -179.989 } else { 179.989 };
    for x in way.iter_mut().filter(|x| x[0].abs() > 179.989) { x[0] = side }
    let far = w.metres > 1.1e7;
    let mut m = if far { Map::world() } else { let c = way[way.len() / 2]; Map::new(View::Around([c[1], c[0]]), &way, 1.35) };
    let notes = around(&mut m, if w.metres < 1.5e6 { 5 } else { 0 });
    m.line(&way, "bad", 2.2);
    for p in [&p, &q] { m.town(p.at, &short(p), 4.0, "ink", true) }
    if !far { names(&mut m) }
    drawn(cx, notes);
    cx.note("The line is the shortest way over the ground. On most maps it looks bent, because the Earth is round");
    done(m.done(say!("The shortest way from {a} to {b}, {d} long", a = p.name, b = q.name, d = km(w.metres, false))))
}
pub fn is_marks(e: &Expr) -> bool {
    e.is_list() && (1..=60).contains(&e.args().len()) && e.args().iter().all(|p| is_place(marked(p).1))
}
/// "Paris", or `"9.5, 1960" -> {-38.1, -73.4}`.
fn marked(e: &Expr) -> (Option<&str>, &Expr) {
    match e.args_of("Rule") { Some([n, p]) => (n.as_str(), p), _ => (None, e) }
}
pub fn read_marks(t: &str) -> Option<Expr> {
    let t = t.replace(" and ", ",");
    let v: Option<Vec<Expr>> = t.split(',').map(str::trim).filter(|w| !w.is_empty()).map(read_place).collect();
    v.filter(|v| v.len() > 1).map(Expr::list).filter(is_marks)
}
/// Several places on one map; a river as its line.
pub fn marks(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut v, mut lines, mut missing) = (vec![], vec![], vec![]);
    for e in a[0].args() {
        let (label, e) = marked(e);
        if let Some(t) = e.as_str().and_then(find).map(thing).filter(|t| t.sort == Sort::River) {
            let c = course(t);
            if c.is_empty() { missing.push(t.name) } else { lines.push((t.name, c)) }
            continue;
        }
        let p = place(cx, e)?;
        v.push((label.map_or_else(|| short(&p), str::to_string), p.at));
    }
    let near: Vec<P> = v.iter().map(|p| [p.1[1], p.1[0]]).chain(lines.iter().flat_map(|(_, c)| c.iter().flat_map(|l| l.iter().copied()))).collect();
    if near.is_empty() { return cx.refuse(No::Unsupported, "None of these is on the map here") }
    let c = middle(&[&near]);
    let far = near.iter().any(|p| between(c, [p[1], p[0]]).metres > 4.5e6);
    let mut m = if far { Map::world() } else { Map::new(View::Around(c), &near, 1.5) };
    let notes = around(&mut m, 0);
    for (_, c) in &lines { m.river(c); }
    for (n, c) in &lines { let l = c.iter().max_by_key(|l| l.len()); if let Some(p) = l.and_then(|l| l.get(l.len() / 2)) { m.name([p[1], p[0]], n, "ink", true); } }
    for (n, p) in &v { m.town(*p, n, 3.5, "bad", true) }
    if !far { names(&mut m) }
    drawn(cx, notes);
    if !missing.is_empty() { cx.note(Say::raw(format!("Not drawn, because the course is not on the map here: {}", missing.join(", ")))) }
    cx.note("Where there is no room for a name, there is only the dot");
    done(m.done("A map with these places"))
}
pub fn feature_map(cx: &mut Cx, a: &[Expr]) -> R {
    let list = cx.value(&a[0])?;
    let names = list.args().iter().filter_map(|r| r.args_of("Rule").map(|r| r[0].clone()));
    // The river with its longest feeder is drawn as both
    marks(cx, &[Expr::list(names.flat_map(|n| n.as_str().map(|t| t.split('-').map(Expr::str).collect::<Vec<_>>()).filter(|v| v.len() > 1 && v.iter().all(|x| x.as_str().is_some_and(|t| find(t).is_some()))).unwrap_or_else(|| vec![n.clone()])).collect())])
}
fn short(p: &Place) -> String {
    if p.exact { String::new() } else { p.name.split(',').next().unwrap_or("").trim_start_matches("the ").to_string() }
}
/// On its way a river can have other names on the map.
const ELSEWHERE: [(&str, &[&str]); 12] = [("Nile", &["White Nile", "Mountain Nile", "Albert Nile", "Victoria Nile"]), ("Congo", &["Lualaba"]), ("Rhine", &["Waal", "Nederrijn", "Lek"]), ("Euphrates", &["Firat", "Al Furat"]), ("Tigris", &["Dicle"]), ("Yellow River", &["Huang"]), ("Irtysh", &["Ertis"]), ("Yangtze", &["Tongtian", "Tuotuo"]), ("Brahmaputra", &["Dihang", "Damqogkanbab"]), ("Dnieper", &["Dnepre"]), ("Salween", &["Nu"]), ("Lower Tunguska", &["Nizhnyaya Tunguska"])];
/// The course of a river in all its parts; empty, where the map does not have it. Two rivers with one name, as the Colorado in the United States and that in Argentina, differ by the part of the world.
fn course(t: &crate::things::Thing) -> Vec<&'static crate::shapes::Line> {
    let mut called: Vec<String> = t.called().map(plain).collect();
    called.extend(ELSEWHERE.iter().filter(|e| e.0 == t.name).flat_map(|e| e.1.iter().map(|n| plain(n))));
    called.extend(t.name.strip_suffix(" River").map(plain));
    // Russia lies in both, and its rivers go on into Asia
    let part = |p: &str| t.parts.contains(p) || ["Europe", "Asia"].contains(&p) && (t.parts.contains("Europe") || t.parts.contains("Asia"));
    let own = |l: &&crate::shapes::Line| t.parts.is_empty() || [1, 2, 3].iter().filter_map(|k| l.get(l.len() * k / 4)).any(|p| country_at([p[1], p[0]]).0.is_none_or(|c| part(c.part)));
    all().rivers.iter().filter(|w| called.contains(&plain(w.name))).flat_map(|w| &w.lines).filter(own).collect()
}
/// The country of a place in degrees.
pub fn land_at(cx: &mut Cx, a: &[Expr]) -> R {
    let p = place(cx, &a[0])?;
    let (c, d) = country_at(p.at);
    source(cx, "Natural Earth", "outlines of countries, 1:50 million, edition 5.2", "public domain");
    if let Some(d) = d { cx.note(Say::raw(format!("It lies in {}, {}", d.name, d.note))) }
    match c {
        Some(c) => { cx.note("By an outline that is a few kilometres rough: close to a border or a coast it can be wrong"); done(Expr::str(c.name)) }
        None => done(Expr::str("no country: the sea, or an island too small for the map here")),
    }
}

// ---------- as the language has them ----------
/// `{GeoPath[{a, b, ...}], ...}`, or one of them alone
fn paths(e: &Expr) -> Vec<Expr> {
    if e.is_list() { e.args().to_vec() } else { vec![e.clone()] }
}
pub fn are_ways(e: &Expr) -> bool {
    let v = paths(e);
    !v.is_empty() && v.len() <= 20 && v.iter().all(|p| matches!(p.args_of("GeoPath"), Some([l]) if l.is_list() && (2..=40).contains(&l.len()) && (0..l.len()).all(|k| l.at(k).is_some_and(|x| is_place(&x)))))
}
pub fn ways(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut stops, mut lines, mut long) = (vec![], vec![], 0.0);
    for p in paths(&a[0]) {
        let l = &p.args()[0];
        let v = (0..l.len()).filter_map(|k| l.at(k)).map(|e| place(cx, &e)).collect::<R<Vec<_>>>()?;
        for w in v.windows(2) {
            let d = between(w[0].at, w[1].at).metres;
            if d < 1000.0 { return cx.refuse(No::Input, "Two places that follow each other are the same here, so there is no way to draw") }
            long += d;
            // The seam of the map is no part of a way: see `route`
            let side = if [&w[0], &w[1]].iter().any(|p| p.at[1] <= -179.989) { -179.989 } else { 179.989 };
            lines.push(along(w[0].at, w[1].at, 96).into_iter().map(|p| [if p[1].abs() > 179.989 { side } else { p[1] }, p[0]]).collect::<Vec<P>>());
        }
        stops.extend(v);
    }
    let all: Vec<P> = lines.iter().flatten().copied().collect();
    let c = middle(&[&all]);
    let far = all.iter().any(|p| between(c, [p[1], p[0]]).metres > 4.5e6);
    let mut m = if far { Map::world() } else { Map::new(View::Around(c), &all, 1.35) };
    let notes = around(&mut m, 0);
    for l in &lines { m.line(l, "bad", 2.2) }
    for p in &stops { m.town(p.at, &short(p), 4.0, "ink", true) }
    if !far { names(&mut m) }
    drawn(cx, notes);
    cx.note("Each line is the shortest way over the ground. On most maps it looks bent, because the Earth is round");
    done(m.done(say!("The shortest way from each place to the next, {d} altogether", d = km(long, false))))
}
pub fn are_values(e: &Expr) -> bool {
    e.is_list() && (1..=300).contains(&e.len()) && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str().or_else(|| r[0].args_of("Entity")?.get(1)?.as_str()).is_some() && num(&r[1]).is_some()))
}
/// The steps of a picture with so many numbers: as many countries in each, because a few large ones would leave all others alike.
fn steps(v: &[f64]) -> Vec<f64> {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    let mut ends: Vec<f64> = (1..=4).map(|k| v[((v.len() * k).div_ceil(4)).max(1) - 1]).collect();
    ends.dedup();
    ends
}
/// Countries in four steps from weak to strong, in the frame of a part of the world or around themselves.
fn shade(cx: &mut Cx, v: &[(usize, f64)], frame: &str, title: quod_area::Say) -> R {
    const SHADES: [&str; 4] = ["shade1", "shade2", "shade3", "shade4"];
    let f = |x: f64| if x >= 1e4 && x < 1e15 { quod_area::tables::grouped(x.round() as usize) } else { quod_area::forms::figure(x) };
    let ends = steps(&v.iter().map(|x| x.1).collect::<Vec<_>>());
    let level = |x: f64| ends.iter().position(|e| x <= *e).unwrap_or(ends.len() - 1) + 4 - ends.len();
    let paint = |k: usize| v.iter().find(|x| x.0 == k).map_or("ground", |x| SHADES[level(x.1)]);
    cx.spend(v.len() as u64 * 100_000)?;
    let framed = frame == "the world" || PARTS.iter().any(|p| p.0 == frame);
    let near: Vec<P> = v.iter().filter(|_| !framed).flat_map(|x| body(&all().countries[x.0]).0.into_iter().flat_map(|l| l.iter().copied())).collect();
    let c = if framed { [0.0, 0.0] } else { middle(&[&near]) };
    let mut m = match PARTS.iter().find(|p| p.0 == frame) {
        Some((_, at, wide)) => Map::framed(View::Around(*at), [0.0, 0.0], wide[0], wide[1]),
        None if frame == "the world" || near.iter().any(|p| between(c, [p[1], p[0]]).metres > 4.5e6) => Map::world(),
        None => Map::new(View::Around(c), &near, 1.25),
    };
    let notes = m.land(&|k, _| paint(k), 0);
    if frame != "the world" {
        let mut order: Vec<(f64, usize)> = v.iter().map(|x| (extent(&all().countries[x.0]), x.0)).collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, k) in &order { m.country(&all().countries[*k], "ink"); }
    }
    drawn(cx, notes);
    let low = v.iter().map(|x| x.1).fold(f64::INFINITY, f64::min);
    if ends.len() > 1 { cx.note(say!("The stronger the colour, the larger the number. The smallest number is {low}, and the steps end at {ends}. Each step has about as many countries", low = f(low), ends = ends.iter().map(|x| f(*x)).collect::<Vec<_>>().join("; "))) }
    done(m.done(title))
}
pub fn values(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v: Vec<(usize, f64)> = vec![];
    for r in a[0].args() {
        let r = r.args();
        let name = r[0].as_str().or_else(|| r[0].args_of("Entity")?.get(1)?.as_str()).unwrap_or("");
        let code = match land(cx, name)? { Some(l) => l.code, None => return cx.refuse(No::Input, say!("{name} is not in the table of countries here", name)) };
        let Some(k) = all().countries.iter().position(|c| c.code == code) else { return cx.refuse(No::Unsupported, say!("There is no outline of {name} here", name)) };
        v.push((k, num(&r[1]).unwrap_or(0.0)));
    }
    shade(cx, &v, "", say!("A map with each country in a stronger colour, the larger its number"))
}
/// What countries can be compared by: the word, its name in the table, and how the picture says it.
const FIGURES: &[(&str, &str, &str)] = &[
    ("population", "population", "population"), ("people", "population", "population"), ("number of people", "population", "population"), ("inhabitants", "population", "population"), ("gdp", "gdp", "GDP in US$"),
    ("gdp per capita", "gdppc", "GDP per capita in US$"), ("gdp per person", "gdppc", "GDP per capita in US$"), ("life expectancy", "life", "life expectancy in years"), ("fertility", "fertility", "children per woman"), ("fertility rate", "fertility", "children per woman"),
    ("birth rate", "birth", "births per 1000 people"), ("death rate", "death", "deaths per 1000 people"), ("child mortality", "childmort", "deaths before the age of five per 1000 births"), ("literacy", "literacy", "adults who can read and write in %"), ("literacy rate", "literacy", "adults who can read and write in %"),
    ("unemployment", "unemployment", "unemployment in %"), ("unemployment rate", "unemployment", "unemployment in %"), ("inflation", "inflation", "inflation in %"), ("inequality", "gini", "Gini index"), ("gini", "gini", "Gini index"), ("gini index", "gini", "Gini index"),
    ("internet users", "internet", "internet users in %"), ("internet use", "internet", "internet users in %"), ("co2 emissions", "co2", "tonnes of CO2 per person"), ("co2 emissions per person", "co2", "tonnes of CO2 per person"), ("co2 per person", "co2", "tonnes of CO2 per person"),
    ("population density", "popdensity", "people per km²"), ("density", "popdensity", "people per km²"), ("land area", "landarea", "land area in km²"), ("area", "landarea", "land area in km²"), ("size", "landarea", "land area in km²"),
];
pub fn read_measure(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = t.strip_prefix("the ").unwrap_or(&t);
    FIGURES.iter().find(|f| f.0 == t).map(|f| Expr::str(f.1))
}
pub fn is_measure(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| FIGURES.iter().any(|f| f.1 == t || f.0 == t))
}
pub fn by_figure(cx: &mut Cx, a: &[Expr]) -> R {
    let want = a[1].as_str().unwrap_or("");
    let Some(&(_, key, says)) = FIGURES.iter().find(|f| f.1 == want).or_else(|| FIGURES.iter().find(|f| f.0 == want)) else { return cx.refuse(No::Input, "Name a figure of countries, such as population or life expectancy") };
    let Some(part) = crate::things::part(at(&a[0]).as_str().unwrap_or("")) else { return cx.refuse(No::Input, "This compares the countries of a part of the world: Europe, Africa, the world") };
    let t = cx.value(&Expr::call("CountryTable", vec![Expr::str(key)]))?;
    let (mut v, mut small, mut years) = (vec![], 0, [i64::MAX, 0]);
    for r in t.args() {
        let [n, c, x, y] = r.args() else { continue };
        let (n, c) = (n.as_str().unwrap_or(""), c.as_str().unwrap_or(""));
        if c.is_empty() || part != "the world" && c != part { continue }
        let Some(x) = num(x) else { continue };
        // Most countries have the same name in both tables; the others are looked up, which takes longer
        let here = match all().countries.iter().position(|c| c.name == n) { Some(k) => Some(k), None => land(cx, n)?.and_then(|l| all().countries.iter().position(|c| c.code == l.code)) };
        match here { Some(k) => v.push((k, x)), None => { small += 1; continue } }
        if let Some(y) = y.as_i64().filter(|y| *y > 0) { years = [years[0].min(y), years[1].max(y)] }
    }
    if v.is_empty() { return cx.refuse(No::Unsupported, "There is no country with a figure here") }
    if years[1] > 0 { cx.note(if years[0] == years[1] { say!("The figures are of {y}", y = Expr::from(years[1])) } else { say!("Each country has its latest year, between {a} and {b}", a = Expr::from(years[0]), b = Expr::from(years[1])) }) }
    if small > 0 { cx.note(say!("Too small for an outline here: {small} countries", small = Expr::from(small as i64))) }
    shade(cx, &v, part, say!("{part} by {says}", part, says))
}
