//! Making and thinning solutions, and what a dissolved substance does to water.
use crate::formula::parse_formula;
use crate::names::ions;
use crate::read::{formula, plain, share};
use crate::tool::*;
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, R};
use quod_expr::{Expr, Source};
use std::sync::Arc;

fn molarity_expr(c: f64) -> Expr {
    quantity(Expr::rat(figures(c, 4)), "mol/L")
}
const ADDS: &str = "Volumes are taken to add up. For exact work fill up to the mark instead of measuring the water";
/// The stock to take, and the water to add.
pub fn dilution(cx: &mut Cx, a: &[Expr]) -> R {
    let (c1, c2, v2) = (size(cx, &a[0], "mol/L")?.to_f64(), size(cx, &a[1], "mol/L")?.to_f64(), size(cx, &a[2], "L")?.to_f64());
    thin(cx, c1, c2, v2)
}
/// Without a volume: so many parts of water for one part of the stock.
pub fn dilution_parts(cx: &mut Cx, a: &[Expr]) -> R {
    let (c1, c2) = (size(cx, &a[0], "mol/L")?.to_f64(), size(cx, &a[1], "mol/L")?.to_f64());
    if c2 >= c1 {
        return cx.refuse(No::Input, STRONGER);
    }
    cx.note("Measured by volume, for as much as you like. What is dissolved stays the same: c1 V1 = c2 V2");
    cx.note(ADDS);
    if c1 >= 5.0 { cx.note(POUR); }
    done(list(vec![rule("parts of the stock", Expr::from(1)), rule("parts of water", Expr::rat(figures(c1 / c2 - 1.0, 4)))]))
}
/// How much water goes to an amount that is there already.
pub fn dilute_part(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, c1, c2) = (size(cx, &a[0], "L")?.to_f64(), size(cx, &a[1], "mol/L")?.to_f64(), size(cx, &a[2], "mol/L")?.to_f64());
    if c2 >= c1 {
        return cx.refuse(No::Input, STRONGER);
    }
    let all = v * c1 / c2;
    let of = |l: f64| if all < 10.0 { quant(1000.0 * l, "mL") } else { quant(l, "L") };
    cx.note("What is dissolved stays the same: c1 V1 = c2 V2");
    cx.note(ADDS);
    if c1 >= 5.0 { cx.note(POUR); }
    done(list(vec![rule("water to add", of(all - v)), rule("amount then", of(all))]))
}
const STRONGER: &str = "Water makes a solution weaker, never stronger: the second strength has to be the smaller one";
const POUR: &str = "With strong acids pour the acid slowly into the water, never the water into the acid: it gets hot";
pub fn dilute_percent(cx: &mut Cx, a: &[Expr]) -> R {
    let v = size(cx, &a[2], "L")?.to_f64();
    thin(cx, share(&a[0]), share(&a[1]), v)
}
fn thin(cx: &mut Cx, c1: f64, c2: f64, v2: f64) -> R {
    if c2 >= c1 {
        return cx.refuse(No::Input, STRONGER);
    }
    let v1 = c2 * v2 / c1;
    cx.step("DiluteStep", Expr::str("c1 V1 = c2 V2"), litres(v1));
    cx.note("What is dissolved stays the same: c1 V1 = c2 V2");
    cx.note(ADDS);
    if c1 >= 5.0 { cx.note(POUR); }
    done(list(vec![rule("take", litres(v1)), rule("fill up with water to", litres(v2)), rule("water, about", litres(v2 - v1))]))
}
/// The strength after water was added.
pub fn diluted(cx: &mut Cx, a: &[Expr]) -> R {
    let (v1, c1, v2) = (size(cx, &a[0], "L")?.to_f64(), size(cx, &a[1], "mol/L")?.to_f64(), size(cx, &a[2], "L")?.to_f64());
    if v2 < v1 { return cx.refuse(No::Input, "The volume after dilution has to be the larger one"); }
    cx.note("What is dissolved stays the same: c1 V1 = c2 V2");
    done(molarity_expr(c1 * v1 / v2))
}
pub fn watered(cx: &mut Cx, a: &[Expr]) -> R {
    let (v1, c1, w) = (size(cx, &a[0], "L")?.to_f64(), size(cx, &a[1], "mol/L")?.to_f64(), size(cx, &a[2], "L")?.to_f64());
    cx.note(ADDS);
    done(molarity_expr(c1 * v1 / (v1 + w)))
}
pub fn percent_watered(cx: &mut Cx, a: &[Expr]) -> R {
    let (v1, v2) = (size(cx, &a[0], "L")?.to_f64(), size(cx, &a[2], "L")?.to_f64());
    cx.note("The volumes are taken to add up. Alcohol and water shrink a little when they are mixed, by up to 4 % of the volume");
    done(quant(100.0 * share(&a[1]) * v1 / (v1 + v2), "%"))
}
/// Grams for a solution of a given strength.
pub fn mass_for(cx: &mut Cx, a: &[Expr]) -> R {
    let f = formula(cx, &a[0])?;
    let (v, c) = (size(cx, &a[1], "L")?.to_f64(), size(cx, &a[2], "mol/L")?.to_f64());
    let m = molar(cx, &f)?;
    cx.step("ToMoles", Expr::str("n = c V"), quant(c * v, "mol"));
    cx.note(say!("{n} mol, and one mole of {f} weighs {m} g", n = plain(&figures(c * v, 4)), f = f.text.clone(), m = plain(&figures(m, 5))));
    if matches!(f.text.as_str(), "HCl" | "HNO3" | "H2SO4" | "NH3" | "CH3COOH" | "HF" | "HBr") { cx.note("This is the pure substance. What is sold is a solution of it: its label says how strong it is"); }
    done(grams(c * v * m, ""))
}
/// Grams for a solution in per cent: grams in 100 mL.
pub fn mass_percent(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, p) = (&a[1], share(&a[2]));
    if is(v, "g") {
        let g = size(cx, v, "g")?.to_f64();
        cx.note(say!("Per cent of the weight: {w} g of water with it", w = plain(&figures(g * (1.0 - p), 4))));
        return done(grams(g * p, unit_of(v)));
    }
    let l = size(cx, v, "L")?.to_f64();
    cx.note("Read as grams in 100 mL of the finished solution, as on medicines and in school labs. By weight it is almost the same for thin solutions");
    done(grams(l * 1000.0 * p, ""))
}
/// The same per cent as mol/L.
pub fn molar_percent(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, f) = (share(&a[0]), formula(cx, &a[1])?);
    if p > 0.1 && ["HCl", "HNO3", "H2SO4", "NH3", "CH3COOH", "HF", "HBr", "H3PO4", "H2O2"].contains(&f.text.as_str()) {
        return cx.refuse(No::Input, "Bottles of this say per cent by weight, and a litre does not weigh 1 kg. Give the density as well: molarity of 37% hydrochloric acid with density 1.19 g/ml");
    }
    let m = molar(cx, &f)?;
    cx.note(say!("Read as {g} g in a litre of the finished solution, and one mole of {f} weighs {m} g", g = plain(&figures(1000.0 * p, 4)), f = f.text.clone(), m = plain(&figures(m, 5))));
    if p > 0.1 { cx.note("If the per cent count the weight, the density is needed as well"); }
    done(molarity_expr(1000.0 * p / m))
}
pub fn molarity(cx: &mut Cx, a: &[Expr]) -> R {
    let (q, f) = (a[0].args()[0].clone(), formula(cx, &a[0].args()[1])?);
    if q.as_str().is_some() { return cx.refuse(No::Input, "Say how much is dissolved, in grams or in moles"); }
    let v = size(cx, &a[1], "L")?.to_f64();
    let n = if is(&q, "mol") { size(cx, &q, "mol")?.to_f64() } else {
        let m = molar(cx, &f)?;
        let g = size(cx, &q, "g")?.to_f64();
        cx.note(say!("One mole of {f} weighs {m} g, so this is {n} mol", f = f.text.clone(), m = plain(&figures(m, 5)), n = plain(&figures(g / m, 4))));
        if g / v > 1500.0 { return cx.refuse(No::Input, "So much does not go into that volume of water"); }
        g / m
    };
    cx.note("The volume is that of the finished solution, not of the water that was taken");
    done(molarity_expr(n / v))
}
/// How much solution holds a given amount.
pub fn volume_for(cx: &mut Cx, a: &[Expr]) -> R {
    let f = formula(cx, &a[0].args()[1])?;
    let q = &a[0].args()[0];
    if q.as_str().is_some() { return cx.refuse(No::Input, "Say how much is wanted, in grams or in moles"); }
    let n = if is(q, "mol") { size(cx, q, "mol")?.to_f64() } else { let m = molar(cx, &f)?; size(cx, q, "g")?.to_f64() / m };
    let c = size(cx, &a[1], "mol/L")?.to_f64();
    done(litres(n / c))
}
pub fn moles_in(cx: &mut Cx, a: &[Expr]) -> R {
    let s = a[0].args();
    if s.len() != 3 { return cx.refuse(No::Input, "Say how much of the solution, such as 500 ml of 2 M NaCl"); }
    let f = formula(cx, &s[2])?;
    let n = size(cx, &s[0], "L")?.to_f64() * strength_in(cx, &s[1], &f)?;
    let m = molar(cx, &f)?;
    cx.note(say!("Volume times strength. That is {g} g of {f}", g = plain(&figures(n * m, 4)), f = f.text));
    done(if text(&a[1]) == "grams" { grams(n * m, "") } else { quant(n, "mol") })
}
/// Grams of a substance in so much of its solution.
pub fn grams_in(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, g) = (formula(cx, &a[0])?, formula(cx, a[1].args().last().unwrap_or(&a[0]))?);
    if f.text != g.text { return cx.refuse(No::Input, say!("This is a solution of {g} and not of {f}", g = g.text, f = f.text)); }
    moles_in(cx, &[a[1].clone(), Expr::str("grams")])
}
/// mol/kg of water.
pub fn molality(cx: &mut Cx, a: &[Expr]) -> R {
    let b = dissolved(cx, &a[0], &a[1])?.0;
    cx.note("Moles in one kilogram of the solvent, not of the solution");
    done(quant(b, "mol/kg"))
}
fn dissolved(cx: &mut Cx, q: &Expr, water: &Expr) -> R<(f64, crate::formula::Formula)> {
    let f = formula(cx, &q.args()[1])?;
    let q = &q.args()[0];
    if q.as_str().is_some() { return cx.refuse(No::Input, "Say how much is dissolved, in grams or in moles"); }
    let n = if is(q, "mol") { size(cx, q, "mol")?.to_f64() } else { let m = molar(cx, &f)?; size(cx, q, "g")?.to_f64() / m };
    let kg = if is(water, "kg") { size(cx, water, "kg")?.to_f64() } else { size(cx, water, "L")?.to_f64() };
    Ok((n / kg, f))
}
/// From per cent by weight and the density: 37 % HCl of 1.19 g/mL is 12 M.
pub fn strength_of(cx: &mut Cx, a: &[Expr]) -> R {
    let f = formula(cx, &a[1])?;
    let d = size(cx, &a[2], "g/mL")?.to_f64();
    if !(0.5..5.0).contains(&d) { return cx.refuse(No::Input, "The density of a solution in water is near 1 g/mL"); }
    let m = molar(cx, &f)?;
    cx.note(say!("One litre weighs {w} g, and {g} g of it are {f}", w = plain(&figures(1000.0 * d, 4)), g = plain(&figures(1000.0 * d * share(&a[0]), 4)), f = f.text));
    done(molarity_expr(1000.0 * d * share(&a[0]) / m))
}
/// g/L to mol/L and back.
pub fn grams_per_litre(cx: &mut Cx, a: &[Expr]) -> R {
    let f = formula(cx, &a[1])?;
    let m = molar(cx, &f)?;
    if is(&a[0], "mol/L") {
        let c = size(cx, &a[0], "mol/L")?.to_f64();
        return done(quant(c * m, "g/L"));
    }
    let g = size(cx, &a[0], "g/L")?.to_f64();
    done(molarity_expr(g / m))
}
/// How much of a salt dissolves in pure water, from its solubility product: (a s)^a (b s)^b = Ksp.
pub fn from_ksp(cx: &mut Cx, a: &[Expr]) -> R {
    let f = formula(cx, &a[0])?;
    let k = f64_of(&a[1]).unwrap_or(0.0);
    let Some(i) = ions(&f) else { return cx.refuse(No::Input, say!("{f} is no salt of two ions that are known here", f = f.text)) };
    if !(k > 0.0 && k < 1.0) {
        return cx.refuse(No::Input, "A solubility product of a salt that hardly dissolves is a small number above 0, such as 1.8e-10");
    }
    let (p, m) = (i.count as f64, i.minuses as f64);
    let s = (k / (p.powf(p) * m.powf(m))).powf(1.0 / (p + m));
    let w = molar(cx, &f)?;
    cx.note(say!("In pure water {f} gives {p} positive and {m} negative ions, so that Ksp = ({p} s)^{p} ({m} s)^{m}. Ions that react further with water, and other salts in it, change the true figure", f = f.text, p = i.count, m = i.minuses));
    done(list(vec![rule("dissolves", quant(s, "mol/L")), rule("by weight", quant(s * w, "g/L"))]))
}
/// Milligrams in a litre, or in a kilogram.
pub fn ppm(cx: &mut Cx, a: &[Expr]) -> R {
    let g = size(cx, &a[0], "g")?.to_f64();
    let kg = if is(&a[1], "kg") { size(cx, &a[1], "kg")?.to_f64() } else { cx.note("One litre of water weighs one kilogram, near enough"); size(cx, &a[1], "L")?.to_f64() };
    if g / 1000.0 > kg { return cx.refuse(No::Input, "There cannot be more dissolved than there is of the whole"); }
    done(quant(g * 1000.0 / kg, "ppm"))
}

// ---------- freezing, boiling, osmotic pressure ----------

const GAS: f64 = 8.314462618;
const WATER: f64 = 0.018015;
/// Heat of melting at 0 °C and of boiling at 100 °C, J/mol, and the difference of the heat capacities of water and ice. From
/// the functions of water and ice in NASA CEA, thermo.inp (Apache-2.0, retrieved 2026-12-24); Kf and Kb follow from them.
const MELTING: f64 = 6009.0;
const BOILING: f64 = 40650.0;
const SLACK: f64 = 37.9;
const T0: f64 = 273.15;
/// Osmotic coefficient of table salt in water by Pitzer's equation, with the temperature functions of USGS PHREEQC,
/// pitzer.dat (public property, retrieved 2026-12-24). It gives back the measured freezing points within 0.1 K.
fn salt(m: f64, t: f64) -> f64 {
    let r = 298.15f64;
    let at = |p: [f64; 6]| p[0] + p[1] * (1.0 / t - 1.0 / r) + p[2] * (t / r).ln() + p[3] * (t - r) + p[4] * (t * t - r * r) + p[5] * (1.0 / (t * t) - 1.0 / (r * r));
    let b0 = at([7.534e-2, 9598.4, 35.48, -5.8731e-2, 1.798e-5, -5e5]);
    let b1 = at([0.2769, 1.377e4, 46.8, -6.9512e-2, 2e-5, -7.4823e5]);
    let c = at([1.48e-3, -120.5, -0.2081, 0.0, 1.166e-7, 11121.0]);
    let (s, a) = (m.sqrt(), 0.3767 + 0.000592 * (t - T0));
    1.0 - a * s / (1.0 + 1.2 * s) + m * (b0 + b1 * (-2.0 * s).exp()) + m * m * c
}
/// Where ice and the solution are equally stable, in °C.
fn freezing(m: f64, i: f64, osmotic: impl Fn(f64) -> f64) -> f64 {
    let (mut lo, mut hi) = (230.0, T0);
    let f = |t: f64| -MELTING / GAS * (1.0 / t - 1.0 / T0) + SLACK / GAS * (T0 / t - 1.0 - (T0 / t).ln()) + osmotic(t) * i * m * WATER;
    for _ in 0..60 {
        let t = (lo + hi) / 2.0;
        if f(t) > 0.0 { hi = t } else { lo = t }
    }
    hi - T0
}
/// How many pieces one unit falls into.
fn pieces(cx: &mut Cx, f: &crate::formula::Formula) -> R<f64> {
    if let Some(i) = parse_formula(f.text.split('·').next().unwrap_or("")).ok().as_ref().and_then(ions) { return Ok((i.count + i.minuses) as f64); }
    if f.atoms.contains_key(&6) || matches!(f.text.as_str(), "NH3" | "H2O2") { return Ok(1.0); }
    if f.text == "HCl" { return Ok(2.0); }
    cx.refuse(No::Unsupported, say!("Into how many pieces {f} falls in water is not known here", f = f.text.clone()))
}
fn told(cx: &mut Cx, f: &crate::formula::Formula, i: f64, m: f64) {
    cx.note(say!("{b} mol in a kilogram of water, and each {f} gives {i} pieces", b = plain(&figures(m, 4)), f = f.text.clone(), i = i as i64));
}
/// `{share by weight, what}` or an amount in water.
fn how_much(cx: &mut Cx, a: &[Expr]) -> R<(f64, crate::formula::Formula)> {
    if is(&a[0], "%") {
        let f = formula(cx, &a[1])?;
        let p = share(&a[0]);
        if p > 0.6 { return cx.refuse(No::Input, "This is for something dissolved in water, and more than 60 % is hardly that"); }
        let m = molar(cx, &f)?;
        cx.note("Per cent of the weight of the whole solution");
        return Ok((1000.0 * p / (1.0 - p) / m, f));
    }
    dissolved(cx, &a[0], &a[1])
}
pub fn freezes(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, f) = how_much(cx, a)?;
    let i = pieces(cx, &f)?;
    if f.text == "NaCl" {
        if m > 5.2 {
            return cx.refuse(No::Undefined, "Above 23.3 % salt it is not ice that forms first but salt. The lowest freezing point of salt water is -21 °C, at 23.3 %");
        }
        let mut s = Source::new("US Geological Survey, PHREEQC version 3, pitzer.dat", "osmotic coefficients of NaCl in water");
        s.licence = "public property, US government".into();
        s.retrieved = "2026-12-24".into();
        cx.source(Arc::new(s));
        told(cx, &f, i, m);
        cx.note(say!("The simple rule, 1.86 K for each mole of pieces, gives {s} °C. The attraction between the ions is counted here", s = plain(&places(-1.86 * i * m, 1))));
        return done(quantity(Expr::rat(places(freezing(m, i, |t| salt(m, t)), 1)), "°C"));
    }
    told(cx, &f, i, m);
    if m * i > 3.0 { return cx.refuse(No::Unsupported, "For so strong a solution the simple rule is wrong by a degree or more, and only for table salt there are better figures here"); }
    cx.note("The simple rule for thin solutions: 1.86 K for each mole of pieces in a kilogram of water. Real ones differ by some per cent");
    done(quantity(Expr::rat(places(-1.86 * i * m, if m * i < 0.1 { 3 } else { 2 })), "°C"))
}
pub fn boils(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, f) = how_much(cx, a)?;
    let i = pieces(cx, &f)?;
    if m * i > 12.0 { return cx.refuse(No::Unsupported, "The simple rule does not hold for so strong a solution"); }
    told(cx, &f, i, m);
    let kb = GAS * 373.15f64.powi(2) * WATER / BOILING;
    cx.note(say!("The simple rule for thin solutions: {k} K for each mole of pieces in a kilogram of water, at the pressure of the sea level", k = plain(&figures(kb, 3))));
    if f.text == "NaCl" { cx.note("A spoon of salt in the pasta water changes nothing that matters in the kitchen"); }
    done(quantity(Expr::rat(places(100.0 + kb * i * m, 1)), "°C"))
}
pub fn osmotic(cx: &mut Cx, a: &[Expr]) -> R {
    let s = a[0].args();
    let f = formula(cx, &s[s.len() - 1])?;
    let c = strength_in(cx, &s[s.len() - 2], &f)?;
    let i = pieces(cx, &f)?;
    if c * i > 2.0 { return cx.refuse(No::Unsupported, "The simple rule does not hold for so strong a solution"); }
    let t = match a[1].args_of("Quantity") { Some([v, u]) => match (f64_of(v), u.as_str()) { (Some(x), Some("K")) => x, (Some(x), Some("°C" | "degC" | "C" | "celsius")) => x + T0, _ => return cx.refuse(No::Input, "Give the temperature in °C or K") }, _ => T0 + 25.0 };
    if !(T0 - 1.0..=373.2).contains(&t) { return cx.refuse(No::Input, "Water is liquid from 0 to 100 °C"); }
    cx.note(say!("Pieces times R T, for {t} °C and each {f} in {i} pieces. For thin solutions; salts give some per cent less", t = plain(&places(t - T0, 1)), f = f.text, i = i as i64));
    done(quant(i * c * 1000.0 * GAS * t / 1e5, "bar"))
}
