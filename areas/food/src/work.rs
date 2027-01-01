//! What is in a meal, which food has most of it, and how much of a food gives an amount of it.
use crate::data::{figure, figure_name, find, group, members, stem, Food, FIGURES, GROUPS, NET, SALT};
use crate::meal::{self, count, plain, round, unknown, weight, words, Bad, Item};
use quod_area::draw::Picture;
use quod_area::{unit, Cx, No, Out, Say, R};
use quod_expr::{Expr, Source};
use std::sync::Arc;

/// Reference amounts of the American label for a day, 21 CFR 101.9(c)(8)(iv) and (c)(9), by the number of the figure.
const DAILY: &[(usize, f64)] = &[(2, 78.0), (6, 20.0), (9, 300.0), (3, 275.0), (11, 2300.0), (4, 28.0), (1, 50.0), (21, 900.0), (22, 90.0), (12, 1300.0), (13, 18.0), (23, 20.0), (24, 15.0), (25, 120.0), (26, 1.2), (27, 1.3), (28, 16.0), (30, 1.7), (31, 400.0), (32, 2.4), (29, 5.0),
    (15, 1250.0), (14, 420.0), (17, 11.0), (20, 55.0), (18, 0.9), (19, 2.3), (16, 4700.0)];
/// Reference amounts for one person at one sitting, 21 CFR 101.12(b): words, grams dry or raw, grams ready to eat.
const SITTING: &[(&str, f64, f64)] = &[("rice barley couscous bulgur quinoa millet grain", 45.0, 140.0), ("pasta spaghetti noodle macaroni penne", 55.0, 140.0), ("oat oatmeal porridge", 40.0, 0.0), ("potato sweet-potato", 110.0, 110.0), ("bean lentil chickpea", 35.0, 90.0), ("fish salmon shrimp prawn cod tuna", 110.0, 85.0),
    ("vegetable broccoli carrot spinach cauliflower pea", 85.0, 85.0), ("fruit apple banana strawberry grape melon", 140.0, 140.0), ("soup", 0.0, 245.0), ("bread roll", 0.0, 50.0), ("cheese", 0.0, 30.0), ("yogurt yoghurt", 0.0, 170.0), ("nut almond peanut walnut", 30.0, 30.0), ("salad", 0.0, 100.0)];

pub fn is_text(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| !t.trim().is_empty())
}
/// Only what the table has, so that "iron in steel" and "2 yards" go on to others.
pub fn read_meal(t: &str) -> Option<Expr> {
    // "m of 3 m" has units and letters and no food
    if !t.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().count() > 2) { return None }
    matches!(meal::read(t), Ok(_) | Err(Bad::Amount(_))).then(|| Expr::str(t.trim()))
}
/// After the word calories any thing that may be eaten.
pub fn read_eaten(t: &str) -> Option<Expr> {
    let w = words(t);
    // "20 g protein, 30 g carbs and 10 g fat" has a function of its own
    if t.split([',', ' ']).filter(|x| ["protein", "carbs", "carbohydrates", "fat"].contains(x)).count() > 1 { return None }
    let other = ["burn", "burned", "burnt", "need", "day", "daily", "per", "joule", "joules", "j", "kj", "kwh", "wh", "btu", "week", "month", "lose", "running", "walking", "swimming", "it", "that", "this", "how", "much", "many", "is", "for", "vs", "versus", "or", "than", "i", "we", "at", "mass", "magnitude", "car", "photon", "photons"];
    if ["in", "of", "from"].contains(&w.first().map_or("", |x| x)) { return None }
    if w.iter().any(|x| other.contains(&x.as_str())) || w.len() > 60 { return None }
    // "500 calories" are no food, and need no look into the list
    if count(&w).is_some_and(|(_, k)| w[k..].is_empty() || matches!(&w[k..], [x] if ["calories", "calorie", "kcal", "cal"].contains(&x.as_str()))) { return None }
    match meal::read(t) {
        Ok(_) | Err(Bad::Amount(_)) => Some(Expr::str(t.trim())),
        Err(Bad::Food(f)) if f.chars().any(|c| c.is_alphabetic()) => Some(Expr::str(t.trim())),
        _ => None,
    }
}
/// Food that is named alone: "banana", "2 eggs", "100 g rice". Words that mean something else more often are left to others.
pub fn read_item(t: &str) -> Option<Expr> {
    let other = ["orange", "water", "salt", "date", "lime", "mint", "sage", "rose", "sole", "perch", "pike", "turkey", "port", "pepper", "roll", "wrap", "bass", "spot", "alcohol", "violet", "bar"];
    let w = words(t);
    // Today's date is no fruit
    if w.is_empty() || w[0].starts_with("today") || other.contains(&stem(&w.join(" ")).as_str()) { return None }
    let v = meal::read(t).ok()?;
    (v.len() > 1 || find(t).is_some() || v.iter().all(|i| !i.open)).then(|| Expr::call("FoodItem", vec![Expr::str(t.trim())]))
}
/// "protein 150 g chicken", "banana potassium": two names side by side, without a word that a phrase could hold on to.
pub fn read_figure(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches('?');
    if find(t).is_some() { return None }
    let cuts: Vec<usize> = t.match_indices(' ').map(|x| x.0).collect();
    let pair = |n: &str, m: &str| Some(Expr::call("FoodFigure", vec![read_nutrient(n)?, meal::read(m).ok().map(|_| Expr::str(m.trim()))?]));
    cuts.iter().find_map(|&k| pair(&t[..k], &t[k..]).or_else(|| pair(&t[k..], &t[..k])))
}
pub fn is_figure(e: &Expr) -> bool {
    let one = |e: &Expr| e.args().first()?.args_of("Rule")?.first()?.as_str()?.split_once(" in ").and_then(|p| figure(p.0));
    e.args_of("FoodFigure").is_some() || e.is_list() && e.args().len() == 1 && one(e).is_some()
}
pub fn said_figure(e: &Expr) -> String {
    match e.args_of("FoodFigure") {
        Some([n, m]) => format!("{} in {}", n.as_str().unwrap_or(""), typed(m)),
        _ => e.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| format!("{} = {}", r[0].as_str().unwrap_or(""), r[1])).collect(),
    }
}
pub fn food_figure(cx: &mut Cx, a: &[Expr]) -> R {
    let v = items(cx, &a[1])?;
    let name = format!("{} in {}", a[0].as_str().unwrap_or(""), v.iter().map(|i| format!("{} g {}", plain(i.grams), i.food.name())).collect::<Vec<_>>().join(", "));
    match nutrient(cx, a)? {
        Out::Done(x) => Ok(Out::Done(rules(vec![(name, x)]))),
        other => Ok(other),
    }
}
/// The food by the name in the table and its weight. This is what a bare "2 eggs" is answered with, above its figures.
pub fn item(cx: &mut Cx, a: &[Expr]) -> R {
    let v = items(cx, &a[0])?;
    told(cx, &v);
    Ok(Out::Done(Expr::call("FoodItem", vec![Expr::str(v.iter().map(|i| format!("{} ({} g)", i.food.name(), plain(i.grams))).collect::<Vec<_>>().join(", "))])))
}
fn typed(e: &Expr) -> &str {
    // {"protein in 150 g chicken breast" -> 46.5 g} speaks of 150 g chicken breast
    let told = || { let t = e.args().first()?.args_of("Rule")?.first()?.as_str()?; Some(t.split_once(" in ").map_or(t, |p| p.1)) };
    if e.is_list() { return told().unwrap_or("") }
    e.args_of("FoodItem").and_then(|a| a.first()).unwrap_or(e).as_str().unwrap_or("")
}
pub fn is_item(e: &Expr) -> bool {
    matches!(e.args_of("FoodItem"), Some([t]) if is_text(t))
}
pub fn said_item(e: &Expr) -> String {
    typed(e).into()
}
pub fn is_meal(e: &Expr) -> bool {
    is_text(e) || is_item(e) || is_figure(e) || crate::kitchen::is_weighed(e)
}
pub fn read_nutrient(t: &str) -> Option<Expr> {
    figure(t).map(|n| Expr::str(figure_name(n)))
}
pub fn is_nutrient(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| figure(t).is_some())
}
pub fn read_group(t: &str) -> Option<Expr> {
    group(t).map(|g| Expr::str(GROUPS[g].0.split(',').next().unwrap_or("")))
}
pub fn is_group(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| group(t).is_some())
}
/// "banana and apple", "rice, pasta or potatoes": two or more foods, each with or without an amount.
pub fn read_foods(t: &str) -> Option<Expr> {
    let t = format!(" {} ", t.trim());
    let mut v: Vec<String> = vec![t];
    for cut in [",", " vs. ", " vs ", " versus ", " or ", " and ", " to ", " with "] {
        v = v.iter().flat_map(|p| {
            let whole = meal::read(p).is_ok_and(|m| m.len() == 1);
            if whole { vec![p.clone()] } else { p.split(cut).map(|x| format!(" {} ", x.trim())).collect() }
        }).collect();
    }
    let v: Vec<&str> = v.iter().map(|x| x.trim()).filter(|x| !x.is_empty()).collect();
    ((2..=12).contains(&v.len()) && v.iter().all(|x| meal::read(x).is_ok_and(|m| m.len() == 1))).then(|| Expr::list(v.into_iter().map(Expr::str).collect()))
}
pub fn is_foods(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.args().iter().all(is_text)
}
/// "30 g protein", "500 calories": the figure and how much of it.
fn goal(t: &str) -> Option<(usize, f64)> {
    let w = words(t);
    let (n, used) = count(&w)?;
    let mut rest = &w[used..];
    let mut size = 1.0;
    let mut grams = false;
    if rest.len() > 1 {
        if let Some(g) = weight(&stem(&rest[0])).or((rest[0] == "ug" || rest[0] == "mcg").then_some(1e-6)) {
            size = g;
            grams = true;
            rest = &rest[1..];
        }
    }
    if rest.first().is_some_and(|x| x == "of") { rest = &rest[1..] }
    let k = figure(&rest.join(" "))?;
    let per = match FIGURES[k].0 { "g" => 1.0, "mg" => 1e-3, "ug" => 1e-6, _ => 0.0 };
    match (grams, per > 0.0) {
        (true, true) => Some((k, n * size / per)),
        (false, false) => Some((k, n)),
        _ => None,
    }
}
pub fn read_goal(t: &str) -> Option<Expr> {
    goal(t).map(|_| Expr::str(t.trim()))
}
pub fn is_goal(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| goal(t).is_some())
}

pub fn num(x: f64) -> Expr {
    unit::exact(&format!("{x}")).unwrap_or_else(|| Expr::real(x))
}
/// Energy in whole kilocalories, the rest with three digits: the table is not better than that.
fn shown(n: usize, x: f64) -> Expr {
    let u = FIGURES[n].0;
    let x = if u.starts_with('k') && x >= 10.0 { x.round() } else { round(x, 3) };
    unit::quantity(num(x), u)
}
fn rules(v: Vec<(String, Expr)>) -> Expr {
    Expr::list(v.into_iter().map(|(a, b)| Expr::call("Rule", vec![Expr::str(a), b])).collect())
}
fn cite<'f>(cx: &mut Cx, foods: impl Iterator<Item = &'f Food>) {
    let v: Vec<String> = foods.take(6).map(|f| format!("{} (food {})", f.usda, f.id)).collect();
    let edition = if v.iter().all(|x| x.starts_with("Flour, ") || x.starts_with("Oat milk")) && !v.is_empty() { "Foundation Foods, October 2026" } else { "SR Legacy, April 2018" };
    let mut s = Source::new(format!("U.S. Department of Agriculture, FoodData Central, {edition}"), v.join("; "));
    s.licence = "public domain, CC0 1.0".into();
    s.retrieved = "2026-12-24".into();
    cx.source(Arc::new(s));
}
pub fn items(cx: &mut Cx, e: &Expr) -> R<Vec<Item>> {
    match meal::read(typed(e)) {
        Ok(v) => Ok(v),
        Err(Bad::Food(f)) => cx.refuse(No::Unsupported, Say::raw(unknown(&f))),
        Err(Bad::Amount(s)) => cx.refuse(No::Input, Say::raw(s)),
        Err(Bad::Not) => cx.refuse(No::Input, "Name foods with their amounts, as in 2 eggs and 50 g of bread"),
    }
}
/// Which foods were taken and how they were weighed. The person has to be able to see a wrong choice.
fn told(cx: &mut Cx, v: &[Item]) {
    for i in v.iter().take(8) {
        cx.note(Say::raw(format!("{}: {} ({})", i.food.name(), i.how, i.food.usda)));
    }
    for i in v.iter().take(3) {
        let n = i.food.name();
        if ["raw", "cooked", "dry", "boiled", "canned", "roast", "fried"].iter().any(|s| n.contains(s)) && v.len() > 1 { continue }
        let bare = n.replace("raw ", "").replace("cooked ", "").replace("dry ", "").replace("boiled ", "");
        let other: Vec<&str> = ["raw", "cooked", "dry", "boiled"].iter().filter_map(|s| find(&format!("{s} {bare}"))).filter(|f| f.id != i.food.id).map(|f| f.name()).collect();
        if let Some(o) = other.first() {
            cx.note(Say::raw(format!("\u{201c}{o}\u{201d} is another entry of the table: its figures differ")));
        }
    }
    cite(cx, v.iter().map(|i| i.food));
}
/// The sum over a meal, and the foods without a figure.
fn total(v: &[Item], n: usize) -> (Option<f64>, Vec<&'static str>) {
    let mut sum = None;
    let mut gaps = vec![];
    for i in v {
        match i.food.per_100(n) {
            Some(x) => sum = Some(sum.unwrap_or(0.0) + x * i.grams / 100.0),
            None => gaps.push(i.food.name()),
        }
    }
    (sum, gaps)
}
fn amount(cx: &mut Cx, v: &[Item], n: usize) -> R {
    told(cx, v);
    let (sum, gaps) = total(v, n);
    let Some(x) = sum else { return cx.refuse(No::Unsupported, Say::raw(format!("The table has no figure for {} in {}", figure_name(n), gaps.join(", ")))) };
    if !gaps.is_empty() { cx.note(Say::raw(format!("There is no figure for {}, so the sum is too small by that", gaps.join(", ")))) }
    match n {
        SALT => cx.note("Salt is 2.5 times the sodium, as on labels in Europe"),
        NET => cx.note("Carbohydrates without the fibre"),
        21 => cx.note("In retinol activity equivalents, RAE: 12 of the beta-carotene in food count as 1"),
        31 => cx.note("In dietary folate equivalents, DFE: folic acid that was added counts 1.7 times"),
        _ => {}
    }
    Ok(Out::Done(shown(n, x)))
}

pub fn calories(cx: &mut Cx, a: &[Expr]) -> R {
    // a gram of fat, 20 g protein: the factors of the label
    let w = words(typed(&a[0]));
    if let Some((n, k)) = count(&w).and_then(|(n, u)| Some((n * weight(&stem(w.get(u)?))?, w[u + 1..].iter().filter(|x| *x != "of" && *x != "pure").cloned().collect::<Vec<_>>().join(" ")))) {
        if let Some(f) = figure(&k).and_then(|k| [(1, 4.0), (2, 9.0), (3, 4.0), (34, 7.0)].iter().find(|x| x.0 == k).map(|x| x.1)) {
            cx.note(Say::raw(format!("{} kcal for each gram, the general factor of food labels", plain(f))));
            if f == 9.0 { cx.note("Pure fat; the fat of a body holds water too and gives less") }
            return Ok(Out::Done(shown(0, n * f)));
        }
    }
    let v = items(cx, &a[0])?;
    amount(cx, &v, 0)
}
pub fn nutrient(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_str().and_then(figure) else { return cx.refuse(No::Input, "Name a nutrient, such as protein, fibre, iron or vitamin C") };
    let v = items(cx, &a[1])?;
    amount(cx, &v, n)
}
fn sheet(cx: &mut Cx, e: &Expr, rows: &[usize]) -> R {
    let v = items(cx, e)?;
    told(cx, &v);
    let mut gaps = vec![];
    let mut out = vec![("weight".to_string(), unit::quantity(num(round(v.iter().map(|i| i.grams).sum(), 4)), "g"))];
    for &n in rows {
        match total(&v, n) {
            (Some(x), g) if g.is_empty() => out.push((figure_name(n).into(), shown(n, x))),
            _ => gaps.push(figure_name(n)),
        }
    }
    if !gaps.is_empty() { cx.note(Say::raw(format!("No complete figure: {}", gaps.join(", ")))) }
    Ok(Out::Done(rules(out)))
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    sheet(cx, &a[0], &[0, 1, 2, 6, 3, 5, 4, 10, 9, 11])
}
pub fn vitamins(cx: &mut Cx, a: &[Expr]) -> R {
    sheet(cx, &a[0], &[21, 26, 27, 28, 29, 30, 31, 32, 22, 23, 24, 25])
}
pub fn minerals(cx: &mut Cx, a: &[Expr]) -> R {
    sheet(cx, &a[0], &[12, 13, 14, 15, 16, 11, 17, 18, 19, 20])
}
pub fn parts(cx: &mut Cx, a: &[Expr]) -> R {
    let v = items(cx, &a[0])?;
    if v.len() < 2 { return cx.refuse(No::Input, "One food has no parts; name two or more") }
    cite(cx, v.iter().map(|i| i.food));
    Ok(Out::Done(rules(v.iter().map(|i| (format!("{}, {} g", i.food.name(), plain(i.grams)), i.food.per_100(0).map_or(Expr::str("no figure"), |x| shown(0, x * i.grams / 100.0)))).collect())))
}
pub fn per_serving(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[1].as_rat().map(|r| r.to_f64()).filter(|n| *n >= 1.0) else { return cx.refuse(No::Input, "The number of servings has to be 1 or more") };
    let v = items(cx, &a[0])?;
    told(cx, &v);
    let (Some(x), gaps) = total(&v, 0) else { return cx.refuse(No::Unsupported, "The table has no energy for these foods") };
    if !gaps.is_empty() { return cx.refuse(No::Unsupported, Say::raw(format!("The table has no energy for {}", gaps.join(", ")))) }
    cx.note(Say::raw(format!("The whole has {} kcal", plain(x.round()))));
    Ok(Out::Done(shown(0, x / n)))
}
/// Where the energy comes from, by the general factors.
fn shares(v: &[Item]) -> Option<[f64; 4]> {
    let mut s = [0.0; 4];
    for (k, (n, f)) in [(1, 4.0), (2, 9.0), (3, 4.0), (34, 7.0)].into_iter().enumerate() {
        for i in v {
            s[k] += f * i.grams / 100.0 * if n == 34 { i.food.per_100(n).unwrap_or(0.0) } else { i.food.per_100(n)? };
        }
    }
    let all: f64 = s.iter().sum();
    (all > 0.0).then(|| s.map(|x| 100.0 * x / all))
}
pub fn energy_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let v = items(cx, &a[0])?;
    let Some(s) = shares(&v) else { return cx.refuse(No::Undefined, "There is no energy in this to divide") };
    cite(cx, v.iter().map(|i| i.food));
    cx.note("Shares by 4 kcal for a gram of protein and of carbohydrate, 9 for fat, 7 for alcohol");
    let mut p = Picture::new([0.0, 100.0], [-9.0, 10.0]).option("stretch", Expr::sym("True"));
    let mut x = 0.0;
    let mut said = vec![];
    for (k, name) in ["protein", "fat", "carbohydrates", "alcohol"].into_iter().enumerate().filter(|(k, _)| s[*k] >= 0.5) {
        let (c, w) = (format!("series{}", k + 1), s[k]);
        p = p.area([[x, 0.0], [x + w, 0.0], [x + w, 8.0], [x, 8.0]], &c);
        let at = 25.0 * said.len() as f64;
        p = p.area([[at, -6.6], [at + 2.0, -6.6], [at + 2.0, -3.4], [at, -3.4]], &c).text([at + 3.0, -5.0], format!("{name} {} %", w.round()), "ink", 1);
        said.push(format!("{name} {} %", w.round()));
        x += w;
    }
    Ok(Out::Done(p.say(Say::raw(format!("Energy from {}", said.join(", ")))).done()))
}
pub fn daily(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((n, whole)) = a[0].as_str().and_then(figure).and_then(|n| DAILY.iter().find(|d| d.0 == n)).copied() else {
        return cx.refuse(No::Unsupported, "The American label has no reference amount for this; it has them for fat, fibre, protein, sodium, vitamins and minerals");
    };
    let v = items(cx, &a[1])?;
    told(cx, &v);
    let (Some(x), gaps) = total(&v, n) else { return cx.refuse(No::Unsupported, "The table has no figure for this") };
    if !gaps.is_empty() { cx.note(Say::raw(format!("There is no figure for {}, so the share is too small", gaps.join(", ")))) }
    cx.note(Say::raw(format!("{} {} of {} {}: the reference amount of American food labels for adults, 21 CFR 101.9. It is no advice for a person", plain(round(x, 3)), FIGURES[n].0, plain(whole), FIGURES[n].0)));
    Ok(Out::Done(unit::quantity(num(round(100.0 * x / whole, 2)), "%")))
}

pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = vec![];
    for e in a[0].args() { v.extend(items(cx, e)?) }
    let same = v.iter().any(|i| i.open);
    if same { for i in &mut v { i.grams = 100.0; i.how = "100 g".into() } }
    told(cx, &v);
    let row = |n: usize| (figure_name(n).to_string(), Expr::list(v.iter().map(|i| i.food.per_100(n).map_or(Expr::str("no figure"), |x| shown(n, x * i.grams / 100.0))).collect()));
    let names = (if same { "in 100 g of" } else { "in" }.to_string(), Expr::list(v.iter().map(|i| Expr::str(if same { i.food.name().into() } else { format!("{} g {}", plain(i.grams), i.food.name()) })).collect()));
    Ok(Out::Done(rules([names].into_iter().chain([0, 1, 2, 6, 3, 5, 4, 11, 16, 12, 13, 22].map(row)).collect())))
}
pub fn compare_in(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_str().and_then(figure) else { return cx.refuse(No::Input, "Name a nutrient, such as protein, fibre, iron or vitamin C") };
    let mut v = vec![];
    for e in a[1].args() { v.extend(items(cx, e)?) }
    let same = v.iter().any(|i| i.open);
    if same { for i in &mut v { i.grams = 100.0; i.how = "100 g".into() } }
    told(cx, &v);
    if same { cx.note("Each for 100 g, the one with most first") }
    let mut out: Vec<(&str, Option<f64>)> = v.iter().map(|i| (i.food.name(), i.food.per_100(n).map(|x| x * i.grams / 100.0))).collect();
    out.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    Ok(Out::Done(rules(out.into_iter().map(|(f, x)| (f.into(), x.map_or(Expr::str("no figure"), |x| shown(n, x)))).collect())))
}
fn ranked(cx: &mut Cx, a: &[Expr], up: bool) -> R {
    let (Some(n), Some(g)) = (a[0].as_str().and_then(figure), a[1].as_str().and_then(group)) else { return cx.refuse(No::Input, "Name a nutrient and a group of foods, such as iron and nuts") };
    let all: Vec<&Food> = members(g).collect();
    let mut v: Vec<(&Food, f64)> = all.iter().filter_map(|f| Some((*f, f.per_100(n)?))).collect();
    v.sort_by(|a, b| if up { b.1.total_cmp(&a.1) } else { a.1.total_cmp(&b.1) });
    let gaps = all.len() - v.len();
    cx.note(Say::raw(format!("For 100 g of each; {} {} compared{}", v.len(), GROUPS[g].0.split(',').next().unwrap_or("foods"), if gaps == 0 { String::new() } else { format!(", {gaps} have no figure") })));
    if g == 0 { cx.note("Most foods that are sold dry, powders, spices, oils and drinks are left out; name a group to see them") }
    let none = v.iter().filter(|x| x.1 == 0.0).count();
    if !up && none > 10 { cx.note(Say::raw(format!("{none} of them have none at all"))) }
    v.truncate(10);
    if up && v.iter().any(|x| x.0.group == 8) && ["iron", "zinc", "folate", "vitamin"].iter().any(|w| figure_name(n).starts_with(w)) { cx.note("Breakfast cereals often have iron and vitamins added by the maker") }
    cite(cx, v.iter().map(|x| x.0));
    Ok(Out::Done(rules(v.into_iter().map(|(f, x)| (f.name().into(), shown(n, x))).collect())))
}
pub fn most(cx: &mut Cx, a: &[Expr]) -> R {
    ranked(cx, a, true)
}
pub fn least(cx: &mut Cx, a: &[Expr]) -> R {
    ranked(cx, a, false)
}
pub fn needed(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((n, want)) = a[1].as_str().and_then(goal) else { return cx.refuse(No::Input, "Say how much of what, as in 30 g protein or 500 kcal") };
    let v = items(cx, &a[0])?;
    let [i] = &v[..] else { return cx.refuse(No::Input, "Name one food") };
    let Some(x) = i.food.per_100(n) else { return cx.refuse(No::Unsupported, Say::raw(format!("The table has no figure for {} in {}", figure_name(n), i.food.name()))) };
    if x <= 0.0 { return cx.refuse(No::Undefined, Say::raw(format!("There is no {} in {}", figure_name(n), i.food.name()))) }
    let g = want / x * 100.0;
    cx.note(Say::raw(format!("{}: {} {} of {} in 100 g ({})", i.food.name(), plain(x), FIGURES[n].0, figure_name(n), i.food.usda)));
    cite(cx, [i.food].into_iter());
    let mut out = vec![("weight".to_string(), unit::quantity(num(round(g, 3)), "g"))];
    // "how many eggs": the piece is the answer the person can use
    let one = meal::read(&format!("1 {}", i.food.name())).ok().and_then(|v| v.first().map(|i| i.grams));
    if let Some(p) = one { out.push((format!("pieces of {} g", plain(p)), num(round(g / p, 2)))) }
    Ok(Out::Done(rules(out)))
}
pub fn sitting(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[1].as_i64().filter(|n| (1..=100_000).contains(n));
    let t = words(a[0].as_str().unwrap_or(""));
    let row = SITTING.iter().find(|r| t.iter().any(|w| meal::word_is(r.0, &stem(w))));
    let (Some(n), Some(&(_, raw, ready))) = (n, row) else {
        return cx.refuse(No::Unsupported, "There is a reference amount for rice, pasta, oats, potatoes, beans, fish, vegetables, fruit, soup, bread, cheese, yogurt, nuts and salad");
    };
    let mut out = vec![];
    if raw > 0.0 { out.push(("dry or raw".to_string(), unit::quantity(num(raw * n as f64), "g"))) }
    if ready > 0.0 { out.push(("ready to eat".to_string(), unit::quantity(num(ready * n as f64), "g"))) }
    cx.note("The amount that American labels take for one person at one sitting, 21 CFR 101.12: as a main dish many people take more");
    Ok(Out::Done(rules(out)))
}
pub fn read_served(t: &str) -> Option<Expr> {
    // "4 people I need 300 g of rice. How much rice" is no food
    if t.contains(|c: char| c.is_ascii_digit() || c == '?') || t.contains(". ") { return None }
    // Rice pudding is another dish than rice
    if words(t).iter().any(|w| ["pudding", "salad", "cake", "bake", "soup", "sauce", "casserole", "crisps", "chips", "crackers", "flour", "bread", "pie", "wine", "vinegar", "milk"].contains(&w.as_str())) { return None }
    words(t).iter().any(|w| SITTING.iter().any(|r| meal::word_is(r.0, &stem(w)))).then(|| Expr::str(t.trim()))
}
pub fn macros(cx: &mut Cx, a: &[Expr]) -> R {
    let mut s = 0.0;
    for (e, f) in a.iter().zip([4.0, 4.0, 9.0, 7.0]) {
        let g = e.args_of("Quantity").and_then(|q| Some(q[0].as_rat()?.to_f64() * weight(q[1].as_str()?)?));
        let Some(g) = g.filter(|g| *g >= 0.0) else { return cx.refuse(No::Input, "Give weights, as in 20 g") };
        s += f * g;
    }
    cx.note("4 kcal for a gram of protein or carbohydrate, 9 for fat, 7 for alcohol: the general factors of food labels");
    Ok(Out::Done(shown(0, s)))
}
