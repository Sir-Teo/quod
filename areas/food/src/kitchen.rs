//! Cups to grams for one food, and recipes for more or fewer people.
use crate::meal::{self, count, density, piece, plain, round, volume, weight, words, CUP};
use crate::data::{find, stem};
use crate::work::{items, num};
use quod_area::{unit, Cx, No, Out, Say, R};
use quod_expr::{Expr, Source};
use quod_num::Rat;
use std::sync::Arc;

/// Units a food can be asked in: words, the unit of the answer ("" for pieces, which are counted).
const INTO: &[(&str, &str)] = &[("g gram gramme", "g"), ("kg kilo kilogram", "kg"), ("oz ounce", "oz"), ("lb pound", "lb"), ("ml milliliter millilitre", "mL"), ("l liter litre", "L"), ("cup", "cup"), ("tbsp tablespoon", "tbsp"), ("tsp teaspoon", "tsp"), ("floz", "floz"),
    ("stick", ""), ("slice", ""), ("clove", ""), ("piece", ""), ("packet", ""), ("can", ""), ("head", ""), ("stalk", ""), ("leaf", ""), ("ear", ""), ("pat", "")];
fn into(t: &str) -> Option<(&'static str, String)> {
    let w: Vec<String> = words(t).into_iter().filter(|w| !["us", "american", "the", "a", "in"].contains(&w.as_str())).collect();
    let [w] = &w[..] else { return None };
    let s = stem(w);
    INTO.iter().find(|x| meal::word_is(x.0, &s)).map(|x| (x.1, s))
}
pub fn read_into(t: &str) -> Option<Expr> {
    into(t).map(|(u, s)| Expr::str(if u.is_empty() { s } else { u.into() }))
}
pub fn is_into(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| into(t).is_some())
}
pub fn convert(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((u, word)) = a[1].as_str().and_then(into) else { return cx.refuse(No::Input, "Name a kitchen measure: g, oz, ml, cup, tbsp, tsp") };
    let mut v = items(cx, &a[0])?;
    // Rice is measured before it is cooked, unless somebody says so
    if let ([i], Some(t)) = (&v[..], a[0].as_str()) {
        if let Some(plain) = i.food.name().strip_prefix("cooked ").filter(|_| !["cooked", "boiled", "steamed"].iter().any(|w| t.to_lowercase().contains(w))) {
            let dry = |how: &str| words(t).iter().map(|w| if stem(w) == plain { format!("{how} {w}") } else { w.clone() }).collect::<Vec<_>>().join(" ");
            if let Some(d) = ["raw", "dry"].iter().filter(|h| find(&format!("{h} {plain}")).is_some()).find_map(|h| meal::read(&dry(h)).ok()) {
                v = d;
                cx.note(Say::raw(format!("Taken as it is before cooking; say \u{201c}cooked {plain}\u{201d} for the other")));
            }
        }
    }
    let [i] = &v[..] else { return cx.refuse(No::Input, "Name one food") };
    if i.open && i.how.starts_with("100 g") { return cx.refuse(No::Input, Say::raw(format!("How much {}? Say it as in 1 cup of {}", i.food.name(), i.food.name()))) }
    cx.note(Say::raw(format!("{}: {} ({})", i.food.name(), i.how, i.food.usda)));
    let mut s = Source::new("U.S. Department of Agriculture, FoodData Central, SR Legacy, April 2018", format!("{} (food {})", i.food.usda, i.food.id));
    s.licence = "public domain, CC0 1.0".into();
    s.retrieved = "2026-12-24".into();
    cx.source(Arc::new(s));
    let each = if let Some(g) = weight(&u.to_ascii_lowercase()) {
        g
    } else if u.is_empty() {
        match piece(i.food, &word) {
            Some((l, g)) => { cx.note(Say::raw(format!("One {l} has {} g", plain(g)))); g }
            None => return cx.refuse(No::Unsupported, Say::raw(format!("The table has no weight of one {word} of {}", i.food.name()))),
        }
    } else {
        let Some((d, l)) = density(i.food, &[]) else { return cx.refuse(No::Unsupported, Say::raw(format!("The table has no weight of a cup or a spoon of {}", i.food.name()))) };
        let ml = volume(&u.to_ascii_lowercase()).map_or(CUP / 8.0, |x| x.0);
        if ["cup", "tbsp", "tsp", "floz"].contains(&u) { cx.note(Say::raw(format!("American measures: a cup of 236.6 ml ({l}) has {} g; a metric cup of 250 ml has {} g", plain(round(d * CUP, 3)), plain(round(d * 250.0, 3))))) }
        // A spoon that was weighed itself is better than a sixteenth of a cup.
        piece(i.food, u).map_or(d * ml, |p| p.1)
    };
    if ["cup", "tbsp", "tsp"].iter().any(|m| i.how.contains(m)) { cx.note("Spooned, packed or sifted, a cup can differ by a tenth or more") }
    // From spoons to cups the food does not matter: 2 tablespoons are 6 teaspoons, whatever each of them weighs
    let poured = a[0].as_str().and_then(|t| {
        let w = words(t);
        let (n, used) = count(&w)?;
        Some(n * volume(&stem(w.get(used)?))?.0 / volume(&u.to_ascii_lowercase())?.0)
    });
    // 1 kg is 1000 g exactly. What went through the table of weights has no more digits than that: 1000 l of water are 1000000 g and
    // not 1000895 g
    let exact = weight(&u.to_ascii_lowercase()).is_some() && a[0].as_str().is_some_and(|t| { let w = words(t); count(&w).and_then(|c| weight(&stem(w.get(c.1)?))).is_some() });
    let x = poured.unwrap_or(i.grams / each);
    let x = num(if poured.is_some() || exact || x < 1000.0 { round(x, 3) } else { let p = 10f64.powi(x.log10().floor() as i32 - 2); (x / p).round() * p });
    Ok(Out::Done(if u.is_empty() { x } else { unit::quantity(x, u) }))
}

/// `almonds`: a food of which one piece was weighed, and nothing that is filled into a cup or cut.
pub fn read_piece(t: &str) -> Option<Expr> {
    let w = words(t);
    let plain = !w.is_empty() && count(&w).is_none() && w.iter().all(|w| w != "of" && weight(&stem(w)).is_none() && volume(&stem(w)).is_none()) && into(t).is_none();
    let one = if plain { meal::read(&format!("1 {t}")).ok()? } else { return None };
    matches!(&one[..], [i] if !i.open).then(|| Expr::str(t.trim()))
}
pub fn is_piece(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read_piece(t).is_some())
}
pub fn pieces(cx: &mut Cx, a: &[Expr]) -> R {
    let v = items(cx, &Expr::str(&format!("1 {}", a[0].as_str().unwrap_or(""))))?;
    let grams = || Some(a[1].args().first()?.as_rat()?.to_f64() * unit::of(&a[1])?.factor.to_f64() * 1000.0);
    let ([i], Some(g)) = (&v[..], grams().filter(|g| *g > 0.0)) else { return cx.refuse(No::Input, "Name one food and a weight above 0") };
    cx.note(Say::raw(format!("{}: {} ({})", i.food.name(), i.how, i.food.usda)));
    let mut s = Source::new("U.S. Department of Agriculture, FoodData Central, SR Legacy, April 2018", format!("{} (food {})", i.food.usda, i.food.id));
    s.licence = "public domain, CC0 1.0".into();
    s.retrieved = "2026-12-24".into();
    cx.source(Arc::new(s));
    Ok(Out::Done(num(round(g / i.grams, 2))))
}

/// 1.5 as a cook writes it: 1 1/2.
fn kitchen(x: f64) -> String {
    if x >= 20.0 { return plain(round(x, 3)) }
    let whole = x.floor();
    for d in [1.0, 2.0, 3.0, 4.0, 8.0] {
        let n = ((x - whole) * d).round();
        if ((x - whole) * d - n).abs() < 1e-6 {
            let (whole, n) = if n == d { (whole + 1.0, 0.0) } else { (whole, n) };
            return match (whole, n) { (w, 0.0) => format!("{w}"), (0.0, n) => format!("{n}/{d}"), (w, n) => format!("{w} {n}/{d}") };
        }
    }
    plain(round(x, 3))
}
fn scaled(cx: &mut Cx, t: &str, by: f64) -> R {
    if !(by > 0.0 && by < 1e5) { return cx.refuse(No::Input, "Both numbers of people have to be above 0") }
    let mut out = vec![];
    let mut free = false;
    let mut parts: Vec<String> = vec![];
    for line in t.split(['\n', ';', ',']) {
        // 2,5 dl and 1,000 g were cut in two by the comma
        let glue = parts.last().is_some_and(|p| p.ends_with(|c: char| c.is_ascii_digit())) && line.starts_with(|c: char| c.is_ascii_digit());
        if glue { parts.last_mut().into_iter().for_each(|p| *p += &format!("{}{line}", if line.chars().take_while(|c| c.is_ascii_digit()).count() == 3 { "" } else { "." })) } else { parts.push(line.into()) }
    }
    let parts: Vec<String> = parts.iter().flat_map(|p| {
        // "salt and pepper" is one line, "2 eggs and 100 g sugar" are two
        let cut: Vec<&str> = p.split(" and ").flat_map(|p| p.split(" with ")).collect();
        if cut.len() > 1 && cut[1..].iter().all(|c| count(&words(c)).is_some()) { cut.into_iter().map(String::from).collect() } else { vec![p.clone()] }
    }).collect();
    for p in parts.iter().map(|p| p.trim().trim_start_matches(['-', '*', '\u{2022}']).trim()).filter(|p| !p.is_empty()) {
        let w = words(p);
        let Some((n, used)) = count(&w).filter(|(n, _)| *n > 0.0) else {
            // "flour 300 g"
            if let Some(k) = (1..w.len()).find(|&k| count(&w[k..]).is_some_and(|(_, u)| k + u == w.len() || k + u + 1 == w.len() && (weight(&stem(&w[w.len() - 1])).is_some() || volume(&stem(&w[w.len() - 1])).is_some()))) {
                let (n, u) = count(&w[k..]).unwrap_or((1.0, 1));
                out.push((w[..k].join(" "), said(n * by, w.get(k + u).map(|x| x.as_str()))));
            } else if p.contains(|c: char| c.is_ascii_digit()) {
                // Its amount stands where nobody looked for it, and must not be passed over
                return cx.refuse(No::Input, Say::raw(format!("What is \u{201c}{p}\u{201d}? Write each ingredient as in 300 g flour")));
            } else {
                free = true;
                out.push((p.to_string(), Expr::str("as you like")));
            }
            continue;
        };
        let rest = &w[used..];
        if rest.is_empty() { return cx.refuse(No::Input, Say::raw(format!("What is \u{201c}{p}\u{201d}? Write each ingredient as in 300 g flour"))) }
        let is_unit = rest.len() > 1 && (weight(&stem(&rest[0])).is_some() || volume(&stem(&rest[0])).is_some());
        let name = rest[usize::from(is_unit)..].iter().skip_while(|x| *x == "of").cloned().collect::<Vec<_>>().join(" ");
        out.push((name, said(n * by, is_unit.then(|| rest[0].as_str()))));
    }
    if out.is_empty() { return cx.refuse(No::Input, "Write the ingredients with commas between them: 300 g flour, 2 eggs") }
    cx.note(Say::raw(format!("Each amount times {}", kitchen(by))));
    if free { cx.note("What has no amount stays as it is") }
    if out.iter().any(|(n, v)| n.contains("egg") && v.as_rat().is_some_and(|r| !r.is_int())) { cx.note("For part of an egg, beat it and take a share: an egg without shell has about 50 g") }
    cx.note("Only the amounts grow with the number of people; time in the oven and size of the pan do not follow this rule");
    Ok(Out::Done(Expr::list(out.into_iter().map(|(a, b)| Expr::call("Rule", vec![Expr::str(a), b])).collect())))
}
/// Weights and litres as quantities, spoons and cups as a cook writes them.
fn said(n: f64, u: Option<&str>) -> Expr {
    match u {
        None => num(round(n, 4)),
        Some(u) => {
            let s = stem(u);
            let name = if weight(&s).is_some() { INTO.iter().find(|x| meal::word_is(x.0, &s)).map_or("mg", |x| x.1) } else { volume(&s).map_or("", |v| v.1) };
            match name {
                "g" | "kg" | "mg" | "oz" | "lb" => unit::quantity(num(round(n, 4)), name),
                "ml" => unit::quantity(num(round(n, 4)), "mL"),
                "l" => unit::quantity(num(round(n, 4)), "L"),
                _ => Expr::str(format!("{} {name}{}", kitchen(n), if n > 1.0 && !name.contains("sp") && !name.contains("oz") && !name.ends_with('l') { "s" } else { "" })),
            }
        }
    }
}
pub fn scale(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(from), Some(to)) = (a[1].as_rat(), a[2].as_rat()) else { return cx.refuse(No::Input, "Say for how many people the recipe is, and for how many you want it") };
    if from.to_f64() <= 0.0 { return cx.refuse(No::Input, "Both numbers of people have to be above 0") }
    scaled(cx, a[0].as_str().unwrap_or(""), to.to_f64() / from.to_f64())
}
pub fn times(cx: &mut Cx, a: &[Expr]) -> R {
    scaled(cx, a[0].as_str().unwrap_or(""), a[1].as_rat().map_or(0.0, |r| r.to_f64()))
}
/// A recipe has an amount somewhere.
pub fn read_recipe(t: &str) -> Option<Expr> {
    let t = t.trim();
    // "a recipe for 4 with 300 g flour": how many eat now changes nothing when everything is doubled
    let t = t.strip_prefix("for ").unwrap_or(t).split_once(" with ").filter(|(n, _)| { let n = words(n.trim_end_matches(" people").trim_end_matches(" persons")); count(&n).is_some_and(|c| c.1 == n.len()) }).map_or(t, |(_, r)| r);
    let t = ["with ", "of "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    // A sentence about a recipe, with its question, is no list of ingredients
    if words(t).iter().any(|w| matches!(&w[..], "how" | "what" | "much" | "many" | "calls" | "needs" | "need" | "requires" | "uses" | "recipe" | "recipes" | "i" | "we" | "do" | "does")) { return None }
    // "for 6 people: 300 g flour" has been cut in the wrong place
    // Nor has "g flour to 6", which has lost its number
    if words(t).first().is_some_and(|w| weight(&stem(w)).is_some()) { return None }
    if ["people", "persons", "servings", "portions", "recipe", "the", "this"].iter().any(|w| t.trim_end_matches(':').starts_with(w)) { return None }
    (t.chars().any(|c| c.is_ascii_digit()) && t.chars().any(char::is_alphabetic) || count(&words(t)).is_some_and(|(_, u)| words(t).len() > u)).then(|| Expr::str(t))
}
pub fn read_factor(t: &str) -> Option<Expr> {
    Some(match t.trim() { "double" | "twice" => Expr::from(2), "triple" => Expr::from(3), "quadruple" => Expr::from(4), "halve" | "half" | "half of" => Expr::frac(1, 2), _ => return None })
}
/// "250 ml milk grams", "cup sugar g": an amount of one food and a measure behind it, and nothing else.
pub fn read_weighed(t: &str) -> Option<Expr> {
    let (food, to) = t.trim().trim_end_matches('?').rsplit_once(' ')?;
    let (unit, _) = into(to).filter(|u| !u.0.is_empty())?;
    let known = |t: &str| meal::read(t).ok().filter(|v| v.len() == 1 && !v[0].open).map(|_| Expr::str(t));
    let first = words(food).first().is_some_and(|w| ["cup", "tbsp", "tablespoon", "tsp", "teaspoon", "stick"].contains(&w.as_str()));
    let food = if first { known(&format!("1 {food}")) } else { food.starts_with(|c: char| c.is_ascii_digit()).then(|| known(food))? }?;
    Some(Expr::call("FoodWeighed", vec![food, Expr::str(unit)]))
}
pub fn is_weighed(e: &Expr) -> bool {
    e.args_of("FoodWeighed").is_some() || matches!(e.args(), [r] if e.is_list() && r.args_of("Rule").and_then(|a| a[0].as_str()).is_some_and(|t| t.starts_with(|c: char| c.is_ascii_digit()) && meal::read(t).is_ok()))
}
pub fn said_weighed(e: &Expr) -> String {
    match e.args_of("FoodWeighed") { Some([f, u, ..]) => format!("{} in {}", f.as_str().unwrap_or(""), u.as_str().unwrap_or("")), _ => e.to_string() }
}
pub fn weighed(cx: &mut Cx, a: &[Expr]) -> R {
    match convert(cx, a)? {
        Out::Done(v) => Ok(Out::Done(Expr::list(vec![Expr::call("Rule", vec![a[0].clone(), v])]))),
        other => Ok(other),
    }
}

// ---------- the oven, the dough, the label ----------

/// Celsius, Fahrenheit and the British marks, which rise by 25 \u{b0}F from mark 1 at 275 \u{b0}F.
pub fn oven(cx: &mut Cx, a: &[Expr]) -> R {
    let read = |e: &Expr| { let u = unit::of(e)?; Some(&(&(&e.args().first()?.as_rat()? * &u.factor) + &u.zero) - &Rat::frac(27315, 100)) };
    let Some(c) = read(&a[0]) else { return cx.refuse(No::Input, "Give the temperature of the oven, as in 180 celsius") };
    let c = c.to_f64();
    if !(30.0..=600.0).contains(&c) { return cx.refuse(No::Input, if c > 600.0 { "No kitchen oven is as hot as that: most stop at 250 to 300 \u{b0}C, or 500 to 550 \u{b0}F" } else { "That is too cold for an oven" }) }
    if c > 300.0 { cx.note("Most kitchen ovens stop at 250 to 300 \u{b0}C, or 500 to 550 \u{b0}F") }
    let f = c * 1.8 + 32.0;
    let mark = ((f - 275.0) / 25.0).round() as i64 + 1;
    let mut out = vec![rule("Celsius", degrees(c, "degC")), rule("Fahrenheit", degrees(f, "degF")), rule("on the dial in Fahrenheit", degrees((f / 25.0).round() * 25.0, "degF"))];
    if (1..=9).contains(&mark) { out.push(rule("gas mark", Expr::from(mark))) }
    if (120.0..=280.0).contains(&c) { out.push(rule("with a fan, Celsius", degrees(((c - 20.0) / 5.0).round() * 5.0, "degC"))) }
    cx.note("With a fan, 20 \u{b0}C less is usual, because the moving air brings the heat faster. If the recipe already means a fan oven, take 20 \u{b0}C more for one without");
    Ok(Out::Done(Expr::list(out)))
}
fn rule(n: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(n), v])
}
fn degrees(x: f64, u: &str) -> Expr {
    unit::quantity(Expr::from(x.round() as i64), u)
}
fn grams(e: &Expr) -> Option<f64> {
    let q = e.args_of("Quantity").filter(|q| q.len() == 2)?;
    Some(q[0].as_rat()?.to_f64() * weight(q[1].as_str()?)?).filter(|g| *g > 0.0)
}
/// Water by weight or by volume: 325 g, 325 ml.
pub fn read_water(t: &str) -> Option<Expr> {
    let w = words(t);
    let (n, used) = count(&w).filter(|(n, _)| *n > 0.0)?;
    let [u] = &w[used..] else { return None };
    let u = stem(u);
    if let Some(g) = weight(&u) { return Some(unit::quantity(num(n * g), "g")) }
    volume(&u).map(|v| unit::quantity(num(n * v.0), "mL"))
}
pub fn is_water(e: &Expr) -> bool {
    water(e).is_some()
}
/// A litre of water weighs a kilogram as near as a kitchen can tell.
fn water(e: &Expr) -> Option<f64> {
    grams(e).or_else(|| { let q = e.args_of("Quantity").filter(|q| q.len() == 2)?; Some(q[0].as_rat()?.to_f64() * volume(&q[1].as_str()?.to_lowercase())?.0) }).filter(|g| *g > 0.0)
}
pub fn hydration(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(flour), Some(water)) = (grams(&a[0]), water(&a[1])) else { return cx.refuse(No::Input, "Give the flour and the water, as in 500 g flour and 325 g water") };
    cx.note("Water for each 100 of flour, by weight. Water in milk, eggs or a sourdough counts too, and is not in this");
    Ok(Out::Done(unit::quantity(num(round(water / flour * 100.0, 3)), "%")))
}
pub fn water_for(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(flour), Some(p)) = (grams(&a[0]), a[1].as_rat()) else { return cx.refuse(No::Input, "Give the flour and the hydration, as in 500 g flour at 70 %") };
    cx.note("By weight, and a millilitre of water weighs a gram");
    Ok(Out::Done(unit::quantity(num(round(flour * p.to_f64(), 3)), "g")))
}
/// Low up to the first, high above the second, in grams for 100 g; drinks have half of it.
const COLOURS: &[(&str, f64, f64)] = &[("fat", 3.0, 17.5), ("saturated fat", 1.5, 5.0), ("sugars", 5.0, 22.5), ("salt", 0.3, 1.5)];
fn colour(cx: &mut Cx, a: &[Expr], half: f64, unit: &str) -> R {
    let n = a[1].as_str().unwrap_or("");
    let (Some(g), Some(&(name, low, high))) = (grams(&a[0]), COLOURS.iter().find(|c| c.0 == n || c.0.trim_end_matches('s') == n)) else {
        return cx.refuse(No::Unsupported, "The British label has limits for fat, saturated fat, sugars and salt");
    };
    // For salt the lower limit is the same in drinks
    let (low, high) = (if name == "salt" { low } else { low * half }, high * half);
    let is = if name == "sugars" { "are" } else { "is" };
    cx.note(Say::raw(format!("On British labels, {name} {is} low up to {} g and high above {} g in 100 {unit}. This is about the food, not about how much of it somebody eats", plain(low), plain(high))));
    Ok(Out::Done(Expr::str(if g <= low { "low, green on the label" } else if g > high { "high, red on the label" } else { "medium, amber on the label" })))
}
pub fn colour_food(cx: &mut Cx, a: &[Expr]) -> R {
    colour(cx, a, 1.0, "g")
}
pub fn colour_drink(cx: &mut Cx, a: &[Expr]) -> R {
    colour(cx, a, 0.5, "ml")
}
/// "30 g fat 50 g carbs 20 g protein" in any order: protein, carbohydrate, fat, alcohol in grams.
fn macro_grams(t: &str) -> Option<[f64; 4]> {
    let w: Vec<String> = words(t).into_iter().filter(|w| !["and", "of", "with"].contains(&w.as_str())).collect();
    let mut sum = [f64::NAN; 4];
    let mut k = 0;
    while k < w.len() {
        let (n, used) = count(&w[k..])?;
        let g = weight(&stem(w.get(k + used)?))?;
        let i = [&["protein", "proteins"][..], &["carb", "carbs", "carbohydrate", "carbohydrates", "sugar"], &["fat", "fats"], &["alcohol"]].iter().position(|x| w.get(k + used + 1).is_some_and(|w| x.contains(&w.as_str())))?;
        if !sum[i].is_nan() || n < 0.0 { return None }
        sum[i] = n * g;
        k += used + 2;
    }
    (sum.iter().filter(|x| !x.is_nan()).count() > 1).then(|| sum.map(|x| if x.is_nan() { 0.0 } else { x }))
}
pub fn read_macros(t: &str) -> Option<Expr> {
    macro_grams(t).map(|_| Expr::str(t.trim()))
}
pub fn is_macros(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| macro_grams(t).is_some())
}
pub fn macros_said(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(g) = a[0].as_str().and_then(macro_grams) else { return cx.refuse(No::Input, "Write weights with their names, as in 30 g fat 50 g carbs 20 g protein") };
    crate::work::macros(cx, &g.map(|x| unit::quantity(num(x), "g")))
}
