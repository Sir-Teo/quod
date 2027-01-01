//! Acids and bases in water at 25 °C. One equation for everything: the charges of all ions add up to nothing.
//!
//! For each acid the mean charge of its forms follows from [H+] and its constants; the ions of strong bases and salts add a
//! fixed charge. The sum falls steadily as the pH rises, so there is one pH, and halving finds it. No approximation is made
//! besides concentrations for activities.
use crate::formula::{lookup, parse_formula, Formula};
use crate::names::ions;
use crate::read::{formula, plain, said_solution};
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::unit::quantity;
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::{Expr, Source};
use std::sync::Arc;

/// Of water, from the same table as the rest.
const PKW: f64 = 13.997;
const STRONG: f64 = -7.0;
pub struct Acid {
    /// the ways it is written, the first one is shown
    forms: &'static [&'static str],
    name: &'static str,
    /// with all its hydrogen: 0, or 1 for NH4+
    charge: i64,
    pk: &'static [f64],
}
const fn acid(forms: &'static [&'static str], name: &'static str, charge: i64, pk: &'static [f64]) -> Acid {
    Acid { forms, name, charge, pk }
}
/// Stepwise constants at 25 °C and no other ions. USGS, PHREEQC version 3, database minteq.v4.dat (Id 11091, 2016-04-21,
/// after MINTEQA2 version 4 of the US EPA and the NIST critical tables); for HClO, HNO2 and H2SO3 its database llnl.dat (thermo.com.V8.R6.230,
/// Lawrence Livermore National Laboratory). Public property of the US government, retrieved 2026-12-24 from
/// github.com/usgs-coupled/phreeqc3. The strong ones are stronger than can be measured in water; -7 stands for that.
pub const ACIDS: &[Acid] = &[
    acid(&["HCl"], "hydrochloric acid", 0, &[STRONG]), acid(&["HBr"], "hydrobromic acid", 0, &[STRONG]), acid(&["HI"], "hydroiodic acid", 0, &[STRONG]), acid(&["HNO3"], "nitric acid", 0, &[STRONG]), acid(&["HClO4"], "perchloric acid", 0, &[STRONG]),
    acid(&["H2SO4"], "sulfuric acid", 0, &[STRONG, 1.99]), acid(&["H3PO4"], "phosphoric acid", 0, &[2.148, 7.198, 12.375]), acid(&["H2CO3"], "carbonic acid", 0, &[6.352, 10.329]), acid(&["HF"], "hydrofluoric acid", 0, &[3.17]), acid(&["HCN"], "hydrocyanic acid", 0, &[9.21]), acid(&["H2S"], "hydrogen sulfide", 0, &[7.02]),
    acid(&["H3BO3", "B(OH)3"], "boric acid", 0, &[9.236]), acid(&["HClO", "HOCl"], "hypochlorous acid", 0, &[7.569]), acid(&["HNO2"], "nitrous acid", 0, &[3.221]), acid(&["H2SO3"], "sulfurous acid", 0, &[2.008, 7.205]),
    acid(&["CH3COOH", "C2H4O2", "HC2H3O2"], "acetic acid", 0, &[4.757]), acid(&["HCOOH", "CH2O2"], "formic acid", 0, &[3.745]), acid(&["C3H6O2", "C2H5COOH", "CH3CH2COOH"], "propionic acid", 0, &[4.874]), acid(&["C4H8O2", "C3H7COOH"], "butyric acid", 0, &[4.819]),
    acid(&["C7H6O2", "C6H5COOH"], "benzoic acid", 0, &[4.202]), acid(&["C7H6O3"], "salicylic acid", 0, &[3.1, 13.7]), acid(&["C6H8O7", "H3C6H5O7"], "citric acid", 0, &[3.128, 4.761, 6.396]), acid(&["C4H6O6"], "tartaric acid", 0, &[3.036, 4.366]),
    acid(&["NH4^+"], "ammonium", 1, &[9.244]), acid(&["CH3NH3^+"], "methylammonium", 1, &[10.64]), acid(&["(CH3)2NH2^+"], "dimethylammonium", 1, &[10.774]), acid(&["(CH3)3NH^+"], "trimethylammonium", 1, &[9.8]),
];
/// The base that is left when the last hydrogen is gone.
const BASES: &[(&str, &str)] = &[("NH3", "NH4^+"), ("NH4OH", "NH4^+"), ("CH3NH2", "CH3NH3^+"), ("(CH3)2NH", "(CH3)2NH2^+"), ("(CH3)3N", "(CH3)3NH^+")];
/// The bases that dissolve badly: how much of them does, from log K of M(OH)2 + 2 H+ = M2+ + 2 H2O in the same table.
const SCARCE: &[(&str, f64)] = &[("Mg(OH)2", 16.844), ("Ca(OH)2", 22.804)];

/// Solids of which so little dissolves that a strength of them means nothing: the salts of the heavier metals of group 2 with
/// these ions, and two acids.
fn barely(f: &Formula) -> Option<&'static str> {
    match f.text.as_str() { "C7H6O2" | "C6H5COOH" => return Some("about 3 g"), "C7H6O3" => return Some("about 2 g"), _ => {} }
    let i = ions(f)?;
    let ion = ["CO3", "PO4", "HPO4", "SO3", "F"].iter().any(|m| i.minus.1.split('^').next() == Some(m)) || i.minus.1.starts_with("SO4") && i.plus != "Mg";
    (["Mg", "Ca", "Sr", "Ba"].contains(&i.plus) && ion).then_some("very little")
}
fn same(a: &str, f: &Formula) -> bool {
    parse_formula(a).is_ok_and(|g| g.atoms == f.atoms && g.charge == f.charge)
}
pub fn find(f: &Formula) -> Option<&'static Acid> {
    ACIDS.iter().find(|a| a.forms.iter().any(|x| same(x, f)))
}
/// What a mole of something brings into the water: acids with their amount, and a fixed charge.
#[derive(Default, Clone)]
struct Water {
    acids: Vec<(&'static Acid, f64)>,
    fixed: f64,
}
impl Water {
    /// All charges at this pH, for each litre.
    fn balance(&self, ph: f64) -> f64 {
        let h = 10f64.powf(-ph);
        self.fixed + h - 10f64.powf(ph - PKW) + self.acids.iter().map(|(a, c)| c * mean(a, h)).sum::<f64>()
    }
    fn ph(&self) -> f64 {
        let (mut lo, mut hi) = (-3.0f64, 18.0f64);
        for _ in 0..80 {
            let m = (lo + hi) / 2.0;
            if self.balance(m) > 0.0 { lo = m } else { hi = m }
        }
        (lo + hi) / 2.0
    }
    fn add(&mut self, w: &Water, k: f64) {
        self.acids.extend(w.acids.iter().map(|(a, c)| (*a, c * k)));
        self.fixed += w.fixed * k;
    }
}
fn mean(a: &Acid, h: f64) -> f64 {
    let (mut term, mut sum, mut weighed) = (1.0, 1.0, a.charge as f64);
    for (k, p) in a.pk.iter().enumerate() {
        term *= 10f64.powf(-p) / h;
        sum += term;
        weighed += term * (a.charge - k as i64 - 1) as f64;
    }
    weighed / sum
}
/// Every negative ion with the acid that it comes from, and how much hydrogen it has kept.
fn of_ion(i: &str, q: i64) -> Option<&'static Acid> {
    let f = parse_formula(i).ok()?;
    ACIDS.iter().filter(|a| a.charge == 0).find(|a| {
        let Some(mut m) = parse_formula(a.forms[0]).ok() else { return false };
        // HCO3-: two hydrogens and two charges, less one of each
        let h = m.atoms.entry(1).or_insert_with(|| int(0));
        *h = &*h - &int(q);
        if h.is_zero() { m.atoms.remove(&1); }
        q as usize <= a.pk.len() && m.atoms == f.atoms
    })
}
/// Metals whose ions leave the water as it is.
const QUIET: [&str; 9] = ["Li", "Na", "K", "Rb", "Cs", "Mg", "Ca", "Sr", "Ba"];
fn dissolve(cx: &mut Cx, f: &Formula) -> R<Water> {
    if f.text == "H2O" {
        return Ok(Water::default());
    }
    if let Some(a) = find(f) {
        return Ok(Water { acids: vec![(a, 1.0)], fixed: if a.charge == 1 { -1.0 } else { 0.0 } });
    }
    if let Some(a) = BASES.iter().find(|b| same(b.0, f)).and_then(|b| parse_formula(b.1).ok()).and_then(|f| find(&f)) {
        // What takes up hydrogen is BH+, and the water pays for it with OH-
        return Ok(Water { acids: vec![(a, 1.0)], fixed: 0.0 });
    }
    if f.charge != 0 {
        return cx.refuse(No::Input, "An ion does not come alone: name the salt, such as sodium acetate for acetate");
    }
    let salt = parse_formula(f.text.split('·').next().unwrap_or("")).ok();
    // the salts of organic acids, whose ions the names do not know
    let own = salt.as_ref().and_then(|s| {
        ACIDS.iter().filter(|a| a.forms[0].contains('C') && a.charge == 0).find_map(|a| (1..=a.pk.len() as i64).find_map(|k| ["Na", "K"].iter().find_map(|m| {
            let mut x = parse_formula(a.forms[0]).ok()?.atoms;
            let h = x.get(&1)? - &int(k);
            if h.is_zero() { x.remove(&1); } else { x.insert(1, h); }
            x.insert(lookup(m)?, int(k));
            (x == s.atoms).then_some(Water { acids: vec![(a, 1.0)], fixed: k as f64 })
        })))
    });
    if let Some(w) = own {
        return Ok(w);
    }
    let Some(i) = salt.as_ref().and_then(ions) else {
        return cx.refuse(No::Unsupported, say!("No acid constant for {f} is in this table, so its pH is not worked out", f = f.text.clone()));
    };
    let mut w = Water::default();
    if i.plus == "NH4" {
        if let Some(a) = ACIDS.iter().find(|a| a.name == "ammonium") { w.acids.push((a, i.count as f64)); }
        // the charge of NH4+ is counted with the acid
    } else if QUIET.contains(&i.plus) {
        w.fixed += (i.count * i.charge) as f64;
    } else {
        return cx.refuse(No::Unsupported, say!("The metal ion of {f} makes water acidic itself, and its constants are not in this table", f = f.text.clone()));
    }
    let n = i.minuses as f64;
    match i.minus.1 {
        // Na+ alone: the charge that is missing is OH-
        "OH" | "O" => {}
        m => match of_ion(m, i.minus.2) {
            Some(a) => w.acids.push((a, n)),
            None => return cx.refuse(No::Unsupported, say!("No acid constant for the {ion} ion is in this table", ion = i.minus.0)),
        },
    }
    Ok(w)
}
fn sources(cx: &mut Cx, w: &Water) {
    let v: Vec<String> = w.acids.iter().filter(|a| a.0.pk.iter().any(|p| *p != STRONG)).map(|a| format!("{} pKa {}", a.0.name, constants(a.0))).collect();
    if !v.is_empty() {
        let mut s = Source::new("US Geological Survey, PHREEQC version 3, databases minteq.v4.dat and llnl.dat", v.join("; "));
        s.licence = "public property, US government".into();
        s.retrieved = "2026-12-24".into();
        cx.source(Arc::new(s));
    }
}
fn constants(a: &Acid) -> String {
    a.pk.iter().map(|p| if *p == STRONG { "strong".to_string() } else { p.to_string() }).collect::<Vec<_>>().join(", ")
}
const ACTIVITY: &str = "For 25 °C, with concentrations in place of activities. Above about 0.1 mol/L a pH meter shows something a little different";
/// The water of some solutions after they are poured together, in moles for each litre.
fn mixed(cx: &mut Cx, e: &Expr) -> R<Water> {
    let mut all = Water::default();
    let volumes = e.args().iter().map(|s| if s.args().len() == 3 { Ok(size(cx, &s.args()[0], "L")?.to_f64()) } else { Ok(1.0) }).collect::<R<Vec<f64>>>()?;
    let poured = e.args()[0].args().len() == 3;
    let total: f64 = if poured { volumes.iter().sum() } else { 1.0 };
    for (s, v) in e.args().iter().zip(volumes) {
        let a = s.args();
        let f = formula(cx, &a[a.len() - 1])?;
        let mut c = strength_in(cx, &a[a.len() - 2], &f)?;
        if c > 20.0 {
            return cx.refuse(No::Input, "More than 20 mol in a litre is no solution in water");
        }
        if let Some(much) = barely(&f).filter(|_| c > 0.01) {
            return cx.refuse(No::Undefined, say!("{f} hardly dissolves in water, {much} in a litre at room temperature, so there is no solution of this strength and no pH of it", f = f.text.clone(), much));
        }
        if let Some((_, k)) = SCARCE.iter().find(|x| x.0 == f.text) {
            let most = (10f64.powf(k - 2.0 * PKW) / 4.0).cbrt();
            if c > most && e.args().len() == 1 {
                cx.note(say!("Only about {s} mol of {f} dissolve in a litre at 25 °C. The answer is for this saturated solution, not for {c} mol/L", s = plain(&figures(most, 2)), f = f.text.clone(), c = plain(&figures(c, 3))));
                c = most;
            }
        }
        let w = dissolve(cx, &f)?;
        all.add(&w, c * v / total);
    }
    if poured && e.args().len() > 1 { cx.note("The volumes are taken to add up"); }
    sources(cx, &all);
    Ok(all)
}
fn two(x: f64) -> Expr {
    Expr::rat(places(x + 0.0, 2))
}
fn judged(ph: f64) -> &'static str {
    if ph < PKW / 2.0 - 0.05 { "acidic" } else if ph > PKW / 2.0 + 0.05 { "basic" } else { "neutral" }
}
pub fn ph(cx: &mut Cx, a: &[Expr]) -> R {
    let w = mixed(cx, &a[0])?;
    let x = w.ph();
    let strong = w.acids.iter().all(|a| a.0.pk == [STRONG]);
    let what = a[0].args().iter().map(said_solution).collect::<Vec<_>>().join(" and ");
    if let [(acid, c)] = &w.acids[..] {
        if acid.charge == 0 && w.fixed == 0.0 {
            let part = (acid.charge as f64 - mean(acid, 10f64.powf(-x))) * 100.0;
            if strong { cx.note(say!("{n} is a strong acid: all of it gives its hydrogen away", n = capital(acid.name))); } else if acid.pk.len() == 1 { cx.note(say!("{n} is a weak acid: {p} % of it has given its hydrogen away, {c} mol/L in all", n = capital(acid.name), p = plain(&figures(part, 2)), c = plain(&figures(*c, 3)))); } else { cx.note(say!("{n} gives its hydrogen in {k} steps, and all of them are counted", n = capital(acid.name), k = acid.pk.len())); }
        }
    }
    if x < 0.0 { cx.note("A pH below 0 is possible: more than 1 mol/L of H+. The meter shows still less here"); }
    cx.note(say!("{what} is {kind}. {how}", what, kind = judged(x), how = ACTIVITY));
    cx.step("ChargeBalance", Expr::str(what.clone()), two(x));
    done(two(x))
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}
/// The same solution after water was poured to it.
pub fn ph_watered(cx: &mut Cx, a: &[Expr]) -> R {
    let s = a[0].args();
    if s.len() != 3 {
        return cx.refuse(No::Input, "Say how much of the solution there is, such as 10 ml of 0.1 M HCl");
    }
    let f = formula(cx, &s[2])?;
    let (v, w) = (size(cx, &s[0], "L")?.to_f64(), size(cx, &a[1], "L")?.to_f64());
    let c = strength_in(cx, &s[1], &f)? * v / (v + w);
    cx.note(say!("The water makes it {c} mol/L. The volumes are taken to add up", c = plain(&figures(c, 3))));
    ph(cx, &[list(vec![list(vec![conc(c), s[2].clone()])])])
}
/// Two solutions of which only the pH is known. That is enough only where no weak acid or base holds anything back.
pub fn ph_of_two(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, p, w, q) = (size(cx, &a[0], "L")?.to_f64(), f64_of(&a[1]).unwrap_or(7.0), size(cx, &a[2], "L")?.to_f64(), f64_of(&a[3]).unwrap_or(7.0));
    if (p - 7.0) * (q - 7.0) < 0.0 {
        return cx.refuse(No::Unsupported, "Where an acid meets a base the pH alone does not say what comes out: that depends on how much acid and base stands behind it. Say what is in them, such as 100 ml of 0.001 M HCl and 100 ml of 0.001 M NaOH");
    }
    let net = |p: f64| 10f64.powf(-p) - 10f64.powf(p - PKW);
    let d = (v * net(p) + w * net(q)) / (v + w);
    let x = -(((d * d + 4.0 * 10f64.powf(-PKW)).sqrt() + d) / 2.0).log10();
    cx.note("Only for strong acids or strong bases in water. Weak ones and buffers hold more back than their pH shows, and then it comes out differently. The average of the two pH values is never right");
    done(two(x))
}
// ---------- pH, pOH, ions ----------
pub fn ph_from_ions(cx: &mut Cx, a: &[Expr]) -> R {
    let c = size(cx, &a[0], "mol/L")?.to_f64();
    if c > 20.0 { return cx.refuse(No::Input, "More than 20 mol of ions in a litre is no solution in water"); }
    let x = -c.log10();
    cx.note(say!("The pH is minus the logarithm of the concentration of H+ in mol/L: {kind}", kind = judged(x)));
    done(two(x))
}
pub fn ph_from_hydroxide(cx: &mut Cx, a: &[Expr]) -> R {
    let c = size(cx, &a[0], "mol/L")?.to_f64();
    if c > 20.0 { return cx.refuse(No::Input, "More than 20 mol of ions in a litre is no solution in water"); }
    cx.note("pH and pOH add up to 14.00 at 25 °C");
    done(two(PKW + c.log10()))
}
fn conc(x: f64) -> Expr {
    quantity(Expr::rat(figures(x, 3)), "mol/L")
}
pub fn ions_at(cx: &mut Cx, a: &[Expr]) -> R {
    let x = f64_of(&a[0]).unwrap_or(7.0);
    cx.note("At 25 °C, where the two concentrations multiply to 1.0×10^-14");
    done(list(vec![rule("H+", conc(10f64.powf(-x))), rule("OH-", conc(10f64.powf(x - PKW))), rule("pOH", two(PKW - x)), rule("the water is", Expr::str(judged(x)))]))
}
pub fn other(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("pH and pOH add up to 14.00 at 25 °C");
    done(two(PKW - f64_of(&a[0]).unwrap_or(7.0)))
}
pub fn kind_of(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("Below 7 acidic, 7 neutral, above 7 basic, at 25 °C. One step of pH is ten times the acid");
    done(Expr::str(judged(f64_of(&a[0]).unwrap_or(7.0))))
}
pub fn times(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (f64_of(&a[0]).unwrap_or(7.0), f64_of(&a[1]).unwrap_or(7.0));
    cx.note(say!("One step of pH is ten times the H+. The one with pH {p} has more", p = plain(&figures(x.min(y).max(1e-9), 4))));
    done(Expr::rat(figures(10f64.powf((x - y).abs()), 3)))
}

// ---------- everyday things ----------
pub fn read_thing(t: &str) -> Option<Expr> {
    let t = fold(t);
    let t = t.trim().trim_start_matches("a ").trim_start_matches("the ");
    let t = t.trim_end_matches(" water").trim_end_matches(" juice");
    let k = match t { "pure" | "distilled" | "water" | "clean" | "neutral" => "pure water", "vinegar" | "white vinegar" | "household vinegar" | "table vinegar" => "vinegar", "rain" | "normal rain" | "rainwater" => "rain", "lemon" | "blood" | "human blood" | "milk" | "coffee" | "cola" | "coke" | "coca cola" | "soap" | "bleach" | "sea" | "seawater" | "saliva" | "stomach acid" | "tap" | "tea" | "tomato" | "orange" | "apple" | "beer" | "wine" | "urine" | "shampoo" | "egg white" | "baking soda" | "ammonia" | "battery acid" | "toothpaste" | "skin" => t, _ => return None };
    Some(Expr::str(k))
}
pub fn everyday(cx: &mut Cx, a: &[Expr]) -> R {
    match text(&a[0]) {
        "pure water" => { cx.note("At 25 °C. Water that has stood in air takes up carbon dioxide and comes to about 5.6"); done(two(PKW / 2.0)) }
        "rain" => {
            let mut s = Source::new("US Environmental Protection Agency, What is Acid Rain", "Normal rain has a pH of about 5.6");
            s.licence = "US government work, public domain".into();
            s.retrieved = "2026-12-24".into();
            cx.source(Arc::new(s));
            cx.note("Normal rain; it is slightly acidic because carbon dioxide of the air dissolves in it. Acid rain is lower");
            done(two(5.6))
        }
        "vinegar" => {
            let f = parse_formula("CH3COOH").ok();
            let m = match f { Some(f) => molar(cx, &f)?, None => 60.05 };
            let c = 50.0 / m;
            cx.note(say!("Worked out for vinegar with 5 g of acetic acid in 100 ml, which is {c} mol/L. The bottle says how strong yours is", c = plain(&figures(c, 2))));
            let e = list(vec![list(vec![conc(c), Expr::str("CH3COOH")])]);
            let w = mixed(cx, &e)?;
            done(Expr::rat(places(w.ph(), 1)))
        }
        t => cx.refuse(No::Unsupported, say!("The pH of {t} was measured and not calculated, and no free table of it is here yet. It works for a solution that is given with its strength, such as 0.1 M acetic acid", t = t.to_string())),
    }
}
pub fn constant(cx: &mut Cx, a: &[Expr]) -> R {
    let f = formula(cx, &a[0])?;
    let acid = find(&f).or_else(|| BASES.iter().find(|b| same(b.0, &f)).and_then(|b| parse_formula(b.1).ok()).and_then(|f| find(&f)));
    let Some(acid) = acid else {
        return cx.refuse(No::Unsupported, say!("No acid constant of {f} is in this table", f = f.text));
    };
    sources(cx, &Water { acids: vec![(acid, 1.0)], fixed: 0.0 });
    if acid.pk == [STRONG] {
        cx.note("In water it gives all its hydrogen away, so its constant cannot be measured there. Books give different figures below 0");
        return done(Expr::str("strong acid"));
    }
    let base = acid.charge == 1 && f.charge == 0;
    if base { cx.note(say!("{f} is a base. The pKa belongs to {a}, and pKa and pKb add up to 14.00", f = f.text, a = acid.forms[0])); }
    let mut v = vec![];
    for (k, p) in acid.pk.iter().enumerate() {
        let n = if acid.pk.len() == 1 { String::new() } else { (k + 1).to_string() };
        if *p == STRONG { v.push(rule(format!("step {n}"), Expr::str("strong"))); continue; }
        v.push(rule(format!("pKa{n}"), two(*p)));
        v.push(rule(format!("Ka{n}"), Expr::rat(figures(10f64.powf(-p), 2))));
        if base { v.push(rule("pKb", two(PKW - p))); v.push(rule("Kb", Expr::rat(figures(10f64.powf(p - PKW), 2)))); }
    }
    cx.note("At 25 °C, extrapolated to no other ions in the water. Tables differ by a few hundredths");
    done(list(v))
}

// ---------- titration ----------
/// Moles of H+ that one mole gives in the end, below 0 for what a base takes.
fn worth(cx: &mut Cx, f: &Formula) -> R<f64> {
    if let Some(a) = find(f) {
        // Hydrogen that sits firmer than this stays even in lye, as the second one of salicylic acid does
        return Ok(a.pk.iter().filter(|p| **p < 13.0).count() as f64);
    }
    let w = dissolve(cx, f)?;
    // a base: the charge that acids must bring
    let own: f64 = w.acids.iter().map(|(a, c)| c * a.pk.iter().filter(|p| **p < 2.0).count() as f64).sum();
    let n = if BASES.iter().any(|b| same(b.0, f)) { 1.0 } else { w.fixed - own };
    if n <= 0.0 { return cx.refuse(No::Input, say!("{f} is neither an acid nor a base that is known here", f = f.text.clone())); }
    Ok(-n)
}
pub fn neutralise(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, s) = (a[0].args(), a[1].args());
    if s.len() != 3 {
        return cx.refuse(No::Input, "Say how much there is of the one that is neutralised, such as 25 ml of 0.1 M HCl");
    }
    let (ft, fs) = (formula(cx, &t[t.len() - 1])?, formula(cx, &s[2])?);
    let (wt, ws) = (worth(cx, &ft)?, worth(cx, &fs)?);
    if wt * ws > 0.0 {
        return cx.refuse(No::Input, say!("{a} and {b} are both {kind}s and do not neutralise each other", a = ft.text, b = fs.text, kind = if wt > 0.0 { "acid" } else { "base" }));
    }
    let (vs, cs, ct) = (size(cx, &s[0], "L")?.to_f64(), strength_in(cx, &s[1], &fs)?, strength_in(cx, &t[t.len() - 2], &ft)?);
    let n = vs * cs * ws.abs();
    let v = n / (ct * wt.abs());
    cx.note(say!("{n} mol of H+ or OH- on each side", n = plain(&figures(n, 4))));
    if wt.abs() > 1.0 || ws.abs() > 1.0 { cx.note(say!("One {a} counts for {x}, one {b} for {y}: every hydrogen of the acid is taken", a = ft.text.clone(), x = wt.abs() as i64, b = fs.text.clone(), y = ws.abs() as i64)); }
    let mut w = Water::default();
    let (a1, a2) = (dissolve(cx, &fs)?, dissolve(cx, &ft)?);
    w.add(&a1, cs * vs / (vs + v));
    w.add(&a2, ct * v / (vs + v));
    sources(cx, &w);
    cx.note(say!("The mixture then has pH {p}, which is 7 only for a strong acid with a strong base", p = plain(&places(w.ph(), 1))));
    done(litres(v))
}
/// The strength of what stood in the flask, from what was needed to neutralise it.
pub fn titrated(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[2].args();
    if t.len() != 3 {
        return cx.refuse(No::Input, "Say how much was needed, such as 20 ml of 0.1 M NaOH");
    }
    let (fs, ft) = (formula(cx, &a[1])?, formula(cx, &t[2])?);
    let (ws, wt) = (worth(cx, &fs)?, worth(cx, &ft)?);
    if ws * wt > 0.0 {
        return cx.refuse(No::Input, "An acid is titrated with a base, and a base with an acid");
    }
    let n = size(cx, &t[0], "L")?.to_f64() * strength_in(cx, &t[1], &ft)? * wt.abs();
    let c = n / ws.abs() / size(cx, &a[0], "L")?.to_f64();
    cx.note(say!("{n} mol of H+ or OH- were needed, and as many were in the flask", n = plain(&figures(n, 4))));
    if wt.abs() > 1.0 || ws.abs() > 1.0 { cx.note(say!("One {a} counts for {x}, one {b} for {y}: every hydrogen of the acid is taken", a = ft.text.clone(), x = wt.abs() as i64, b = fs.text.clone(), y = ws.abs() as i64)); }
    done(quant(c, "mol/L"))
}
pub fn curve(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, t) = (a[0].args(), a[1].args());
    if s.len() != 3 {
        return cx.refuse(No::Input, "Say how much there is in the flask, such as 25 ml of 0.1 M acetic acid");
    }
    let (fs, ft) = (formula(cx, &s[2])?, formula(cx, &t[t.len() - 1])?);
    let (ws, wt) = (worth(cx, &fs)?, worth(cx, &ft)?);
    if ws * wt > 0.0 {
        return cx.refuse(No::Input, "An acid is titrated with a base, and a base with an acid");
    }
    let (vs, cs, ct) = (size(cx, &s[0], "L")?.to_f64(), strength_in(cx, &s[1], &fs)?, strength_in(cx, &t[t.len() - 2], &ft)?);
    let (ds, dt) = (dissolve(cx, &fs)?, dissolve(cx, &ft)?);
    let at = |v: f64| { let mut w = Water::default(); w.add(&ds, cs * vs / (vs + v)); w.add(&dt, ct * v / (vs + v)); w.ph() };
    let whole = vs * cs * ws.abs() / (ct * wt.abs());
    let end = whole * 1.6;
    let steps = ws.abs() as usize;
    // closer together where it goes up steeply
    let n = cx.fine(240);
    let mut amounts: Vec<f64> = (0..=n).map(|k| end * k as f64 / n as f64).collect();
    for k in 1..=steps { for j in 0..14 { let d = whole / steps as f64 * 0.06 * 0.55f64.powi(j); amounts.extend([whole * k as f64 / steps as f64 - d, whole * k as f64 / steps as f64 + d]); } }
    amounts.sort_by(f64::total_cmp);
    let points: Vec<[f64; 2]> = amounts.into_iter().map(|v| [v * 1000.0, at(v)]).collect();
    let mut p = Picture::new([0.0, end * 1000.0], [0.0, 14.0]).option("axes", Expr::sym("True")).option("stretch", Expr::sym("True")).line([[0.0, 7.0], [end * 1000.0, 7.0]], "faint", 1.0).line(points, "series1", 2.5);
    let mut said = vec![];
    for k in 1..=steps {
        let v = whole * k as f64 / steps as f64;
        let y = at(v);
        said.push(format!("after {} mL the pH is {}", plain(&figures(v * 1000.0, 4)), plain(&places(y, 2))));
        p = p.disc([v * 1000.0, y], end * 1000.0 * 0.008, "series2").mark(&format!("e{k}"), say!("{n} mL: pH {y}, the acid has given {k} hydrogen", n = plain(&figures(v * 1000.0, 4)), y = plain(&places(y, 2)), k), None);
    }
    sources(cx, &ds);
    cx.note(say!("Points where everything is used up: {said}", said = said.join("; ")));
    cx.note(ACTIVITY);
    done(numbered(p, [0.0, end * 1000.0], [0.0, 14.0]).say(say!("pH against the millilitres of {t} added to {s}", t = said_solution(&a[1]), s = said_solution(&a[0]))).done())
}

// ---------- a buffer with a given pKa ----------

fn part(e: &Expr) -> Option<(f64, &str)> {
    let Some([c, n]) = e.args_of("List") else { return None };
    let u = quod_area::unit::of(c).filter(|u| quod_area::unit::unit("mol/L").is_some_and(|w| w.dim == u.dim))?;
    let v = &c.args()[0].as_rat()? * &u.factor;
    Some((v.to_f64(), n.as_str()?)).filter(|p| p.0 > 0.0)
}
pub fn is_part(e: &Expr) -> bool {
    part(e).is_some()
}
/// `0.1 M acetic acid`, `50 mM acetate`, `0.2 mol/l of sodium acetate`
pub fn read_part(t: &str) -> Option<Expr> {
    let w: Vec<&str> = t.split_whitespace().collect();
    let (n, unit, name) = match &w[..] { [n, u, rest @ ..] if (1..=4).contains(&rest.len()) => (n, u.to_lowercase(), rest.join(" ")), _ => return None };
    let unit = match unit.as_str() { "m" | "mol/l" | "molar" => "mol/L", "mm" | "mmol/l" | "millimolar" => "mmol/L", _ => return None };
    let name = name.trim_start_matches("of ").to_lowercase();
    let plain = name.chars().all(|c| c.is_alphanumeric() || " +-".contains(c)) && !name.split(' ').any(|w| matches!(w, "and" | "with" | "buffer" | "pka"));
    if !plain { return None }
    Some(Expr::list(vec![quod_area::unit::quantity(quod_area::unit::exact(n)?, unit), Expr::str(name)])).filter(is_part)
}
/// Is it the acid of the pair (true) or its base? Nothing if the name does not say.
fn acidic(n: &str) -> Option<bool> {
    let has = |w: &[&str]| w.iter().any(|w| n.contains(w));
    if n.ends_with("acid") || has(&["ammonium", "dihydrogen", "hydrochloride"]) || n.starts_with("nh4") || n == "ha" { return Some(true) }
    (has(&["ammonia", "monohydrogen", "amine", "base"]) || n.ends_with("ate") || n.ends_with("ite") || n.ends_with("oxide") || n.starts_with("nh3") || n == "a-").then_some(false)
}
pub fn buffer(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some((x, n)), Some((y, m)), Some(k)) = (part(&a[0]), part(&a[1]), a[2].as_rat()) else { return cx.refuse(No::Input, "This needs two concentrations and the pKa of the acid") };
    let (acid, base) = match (acidic(n), acidic(m)) {
        (Some(true), Some(false) | None) | (None, Some(false)) => (x, y),
        (Some(false), Some(true) | None) | (None, Some(true)) => (y, x),
        _ => return cx.refuse(No::Input, "The names do not say which of the two is the acid. Write, for example, 0.1 M acetic acid and 0.2 M acetate"),
    };
    let r = base / acid;
    if !(0.01..=100.0).contains(&r) || acid.min(base) < 1.0 {
        return cx.refuse(No::Input, "The formula holds only for a real buffer: both parts at least 1 mmol/L, and neither more than 100 times the other");
    }
    cx.note("By the concentrations as they are given, without the small part that reacts with water and without activities: pH = pKa + log10(base/acid)");
    let Some(v) = quod_num::Rat::from_f64(((k.to_f64() + r.log10()) * 100.0).round()) else { return cx.refuse(No::Undefined, "These values give no pH") };
    Ok(Out::Done(Expr::rat(&v * &quod_num::Rat::frac(1, 100))))
}
