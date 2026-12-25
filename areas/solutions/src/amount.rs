//! How much reacts, how much comes out, what is left over.
use crate::balance::{balance, find_arrow, split_side, Balance};
use crate::formula::{parse_formula, symbol, Formula};
use crate::names::{self, ions};
use crate::read::{formula, plain};
use crate::tool::*;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// Reactions of the school book, by what goes in. Those of acids with bases and the burning of fuels are made below.
const KNOWN: &[&str] = &[
    "H2 + O2 -> H2O", "N2 + H2 -> NH3", "H2 + Cl2 -> HCl", "C + O2 -> CO2", "CO + O2 -> CO2", "S + O2 -> SO2", "SO2 + O2 -> SO3", "Mg + O2 -> MgO", "Fe + O2 -> Fe2O3", "Al + O2 -> Al2O3", "Cu + O2 -> CuO", "Ca + O2 -> CaO", "Na + O2 -> Na2O2", "Zn + O2 -> ZnO", "P4 + O2 -> P4O10",
    "Na + Cl2 -> NaCl", "K + Cl2 -> KCl", "Mg + Cl2 -> MgCl2", "Fe + Cl2 -> FeCl3", "Al + Cl2 -> AlCl3", "Fe + S -> FeS", "Na + H2O -> NaOH + H2", "K + H2O -> KOH + H2", "Ca + H2O -> Ca(OH)2 + H2", "CaO + H2O -> Ca(OH)2", "CO2 + H2O -> H2CO3", "SO3 + H2O -> H2SO4", "NH3 + HCl -> NH4Cl",
    "Zn + HCl -> ZnCl2 + H2", "Mg + HCl -> MgCl2 + H2", "Fe + HCl -> FeCl2 + H2", "Al + HCl -> AlCl3 + H2", "Ca + HCl -> CaCl2 + H2", "Zn + H2SO4 -> ZnSO4 + H2", "Mg + H2SO4 -> MgSO4 + H2", "Zn + CuSO4 -> ZnSO4 + Cu", "Fe + CuSO4 -> FeSO4 + Cu", "Cu + AgNO3 -> Cu(NO3)2 + Ag",
    "AgNO3 + NaCl -> AgCl + NaNO3", "BaCl2 + Na2SO4 -> BaSO4 + NaCl", "BaCl2 + H2SO4 -> BaSO4 + HCl", "Pb(NO3)2 + KI -> PbI2 + KNO3", "CaCl2 + Na2CO3 -> CaCO3 + NaCl", "Ca(OH)2 + CO2 -> CaCO3 + H2O", "CuSO4 + NaOH -> Cu(OH)2 + Na2SO4", "Fe2O3 + CO -> Fe + CO2", "Fe2O3 + C -> Fe + CO2", "CuO + H2 -> Cu + H2O",
    "CaCO3 -> CaO + CO2", "NaHCO3 -> Na2CO3 + H2O + CO2", "H2O2 -> H2O + O2", "H2O -> H2 + O2", "NaCl -> Na + Cl2", "HgO -> Hg + O2", "CO2 + H2O -> C6H12O6 + O2", "C6H12O6 -> C2H5OH + CO2", "Li + O2 -> Li2O", "CH4 + Cl2 -> CH3Cl + HCl", "Mg + N2 -> Mg3N2", "Li + N2 -> Li3N",
];
/// An equation with its whole numbers.
#[derive(Clone)]
pub struct Reaction {
    pub left: Vec<(Formula, f64)>,
    pub right: Vec<(Formula, f64)>,
    pub text: String,
}
fn made(b: &Balance) -> Option<Reaction> {
    let c = b.independent.first().filter(|_| b.is_unique())?;
    let side = |f: &[Formula], c: &[quod_num::Int]| f.iter().cloned().zip(c.iter().map(|c| c.to_f64())).filter(|x| x.1 > 0.0).collect::<Vec<_>>();
    Some(Reaction { left: side(&b.left, c), right: side(&b.right, &c[b.left.len()..]), text: b.write(c) })
}
fn same(a: &Formula, b: &Formula) -> bool {
    a.atoms == b.atoms && a.charge == b.charge
}
/// Oxygen for every carbon and hydrogen, and sulfur to its dioxide.
fn burning(f: &Formula) -> Option<Reaction> {
    let only = f.charge == 0 && f.atoms.keys().all(|z| matches!(symbol(*z), "C" | "H" | "O" | "S"));
    let fuel = f.atoms.contains_key(&6) && (f.atoms.contains_key(&1) || f.text == "CO" || f.text == "C") || matches!(f.text.as_str(), "H2" | "H2S" | "S8" | "S");
    if !only || !fuel || f.text == "H2CO3" { return None; }
    let mut out = vec![];
    if f.atoms.contains_key(&6) { out.push("CO2"); }
    if f.atoms.contains_key(&1) { out.push("H2O"); }
    if f.atoms.contains_key(&16) { out.push("SO2"); }
    made(&balance(&format!("{} + O2 -> {}", f.text, out.join(" + "))).ok()?)
}
/// An acid that gives all its hydrogen, and the ion that is left.
const ACIDS: &[(&str, &str)] = &[("HCl", "Cl"), ("HBr", "Br"), ("HI", "I"), ("HF", "F"), ("HNO3", "NO3"), ("H2SO4", "SO4"), ("H3PO4", "PO4"), ("CH3COOH", "CH3COO"), ("HClO4", "ClO4"), ("HCOOH", "HCOO"), ("H2C2O4", "C2O4"), ("C6H8O7", "C6H5O7")];
fn neutral(a: &Formula, b: &Formula) -> Option<Reaction> {
    let (acid, base) = [(a, b), (b, a)].into_iter().find_map(|(x, y)| Some((ACIDS.iter().find(|s| parse_formula(s.0).is_ok_and(|f| same(&f, x)))?, y)))?;
    let i = ions(base)?;
    let gas = match i.minus.1 { "OH" | "O" => "", "CO3" | "HCO3" => " + CO2", _ => return None };
    let q = if acid.1 == "C6H5O7" { 3 } else { names::ANIONS.iter().find(|x| x.1 == acid.1)?.2 };
    let g = (1..=q.min(i.charge)).rev().find(|g| q % g == 0 && i.charge % g == 0).unwrap_or(1);
    let sub = |s: &str, n: i64| if n == 1 { s.to_string() } else if s.chars().filter(|c| c.is_ascii_uppercase()).count() > 1 { format!("({s}){n}") } else { format!("{s}{n}") };
    let (m, x) = (sub(i.plus, q / g), sub(acid.1, i.charge / g));
    let salt = if acid.1.ends_with("COO") { format!("{x}{m}") } else { format!("{m}{x}") };
    made(&balance(&format!("{} + {} -> {salt} + H2O{gas}", acid.0, base.text)).ok()?)
}
/// Everything known that has these on the left and, if one is asked for, this one anywhere.
fn candidates(left: &[Formula], wanted: Option<&Formula>) -> Vec<Reaction> {
    let mut v: Vec<Reaction> = vec![];
    let mut push = |r: Option<Reaction>| if let Some(r) = r.filter(|r| !v.iter().any(|x| x.text == r.text)) { v.push(r); };
    let oxygen = |f: &Formula| f.text == "O2";
    match left {
        [a, b] => {
            push(neutral(a, b));
            if oxygen(b) { push(burning(a)); }
            if oxygen(a) { push(burning(b)); }
        }
        [a] => {
            if wanted.is_none_or(|w| matches!(w.text.as_str(), "O2" | "CO2" | "H2O")) { push(burning(a)); }
            if let Some(w) = wanted { push(neutral(a, w)); }
        }
        _ => {}
    }
    for k in KNOWN {
        let Some(r) = balance(k).ok().and_then(|b| made(&b)) else { continue };
        let is_left = |f: &Formula| r.left.iter().any(|x| same(&x.0, f));
        let fits = left.iter().all(is_left) && if left.len() > 1 || wanted.is_none() { left.len() == r.left.len() } else { true };
        if fits && wanted.is_none_or(|w| r.left.iter().chain(&r.right).any(|x| same(&x.0, w))) { push(Some(r)); }
    }
    v
}
fn listed(v: &[Reaction]) -> String {
    v.iter().map(|r| r.text.clone()).collect::<Vec<_>>().join(" or ")
}
const TYPE: &str = "Write the reaction with an arrow, for example: 10 g H2 and 50 g O2 in H2 + O2 -> H2O";
/// The reaction that is meant: written, or the usual one of what was given.
pub fn reaction(cx: &mut Cx, t: &str, left: &[Formula], wanted: Option<&Formula>) -> R<Reaction> {
    if find_arrow(t).is_some() {
        // names in an equation as formulas
        let (k, n) = find_arrow(t).unwrap_or((0, 0));
        let side = |s: &str| split_side(s).iter().map(|p| { let p = crate::balance::split_coefficient(p).1; names::compound(p.trim()).map_or(p.clone(), |f| f.text) }).collect::<Vec<_>>().join(" + ");
        let b = match balance(&format!("{} -> {}", side(&t[..k]), side(&t[n..]))) { Ok(b) => b, Err(why) => return cx.refuse(No::Input, say!("{why}", why)) };
        return match made(&b) {
            Some(r) => Ok(r),
            None => cx.refuse(No::Undefined, "This equation can be balanced in more than one way, so the amounts do not follow from it. Write each reaction on its own"),
        };
    }
    let mut left = left.to_vec();
    let mut burn = false;
    if let Some(f) = t.strip_prefix("burning ") {
        burn = true;
        left = vec![match parse_formula(f) { Ok(f) => f, Err(_) => return cx.refuse(No::Input, TYPE) }];
    } else if t != "usual" {
        left = split_side(t).iter().filter_map(|p| parse_formula(p.trim()).ok()).collect();
    }
    let mut v = if burn { left.push(parse_formula("O2").unwrap_or_else(|_| left[0].clone())); candidates(&left, None) } else { candidates(&left, wanted) };
    // made from what is on the right: hydrogen for 100 g of water
    if v.is_empty() && !burn {
        if let (Some(w), [p]) = (wanted, &left[..]) {
            v = KNOWN.iter().filter_map(|k| balance(k).ok().and_then(|b| made(&b))).filter(|r| r.right.iter().any(|x| same(&x.0, p)) && r.left.iter().any(|x| same(&x.0, w))).collect();
        }
    }
    let ratio = |r: &Reaction| -> Option<f64> {
        let of = |f: &Formula| r.left.iter().chain(&r.right).find(|x| same(&x.0, f)).map(|x| x.1);
        Some(of(wanted?)? / of(left.first()?)?)
    };
    // Water comes out of very many reactions: taken alone, it is split
    if v.len() > 1 && matches!(&left[..], [f] if f.text == "H2O") {
        let alone: Vec<Reaction> = v.iter().filter(|r| r.left.iter().all(|x| left.iter().any(|f| same(f, &x.0)))).cloned().collect();
        if !alone.is_empty() { v = alone; }
    }
    match v.len() {
        0 => cx.refuse(No::Unsupported, say!("The usual reaction of {what} is not in this table. {how}", what = left.iter().map(|f| f.text.clone()).collect::<Vec<_>>().join(" and "), how = TYPE)),
        1 => Ok(v.remove(0)),
        _ if wanted.is_some() && v.iter().all(|r| ratio(r) == ratio(&v[0])) => Ok(v.remove(0)),
        _ => cx.refuse(No::Input, say!("More than one reaction is meant: {all}. Write the one with its arrow", all = listed(&v))),
    }
}
struct Given {
    f: Formula,
    /// `None`: more than enough.
    moles: Option<f64>,
    mass: f64,
    unit: String,
}
fn given(cx: &mut Cx, e: &Expr) -> R<Vec<Given>> {
    e.args().iter().map(|a| {
        let a = a.args();
        let f = formula(cx, &a[1])?;
        let mass = molar(cx, &f)?;
        let moles = if a[0].as_str().is_some() { None } else if is(&a[0], "mol") { Some(size(cx, &a[0], "mol")?.to_f64()) } else { Some(size(cx, &a[0], "g")?.to_f64() / mass) };
        Ok(Given { f, moles, mass, unit: unit_of(&a[0]).into() })
    }).collect()
}
/// How often the reaction can run, in moles, and what stops it.
fn runs(cx: &mut Cx, r: &Reaction, g: &[Given]) -> R<(f64, usize)> {
    let mut best: Option<(f64, usize)> = None;
    for (k, x) in g.iter().enumerate() {
        let Some(c) = r.left.iter().chain(&r.right).find(|y| same(&y.0, &x.f)) else {
            return cx.refuse(No::Input, say!("{f} does not take part in {r}", f = x.f.text.clone(), r = r.text.clone()));
        };
        let Some(n) = x.moles else { continue };
        let n = n / c.1;
        if best.is_none_or(|b| n < b.0) { best = Some((n, k)); }
    }
    match best { Some(b) => Ok(b), None => cx.refuse(No::Input, "At least one amount has to be a number") }
}
fn usual(cx: &mut Cx, r: &Reaction, t: &str) {
    if find_arrow(t).is_none() {
        cx.note(say!("The reaction was taken to be {r}. Write another one with an arrow", r = r.text.clone()));
    }
    cx.note("As if everything reacted to the end. A real reaction gives less");
}
/// What comes out, what is left over, and which one runs out first.
pub fn amounts(cx: &mut Cx, a: &[Expr]) -> R {
    let g = given(cx, &a[0])?;
    let left: Vec<Formula> = g.iter().map(|x| x.f.clone()).collect();
    let r = reaction(cx, text(&a[1]), &left, None)?;
    let (n, k) = runs(cx, &r, &g)?;
    let unit = &g[k].unit;
    let mut out = vec![rule("reaction", Expr::str(r.text.clone()))];
    if g.len() > 1 { out.push(rule("runs out first", Expr::str(g[k].f.text.clone()))); }
    let taken: Vec<&(Formula, f64)> = r.left.iter().filter(|x| !g.iter().any(|y| same(&y.f, &x.0))).collect();
    for x in taken {
        out.push(rule(format!("{} needed", x.0.text), grams(n * x.1 * molar(cx, &x.0)?, unit)));
    }
    for x in r.right.iter().filter(|x| !g.iter().any(|y| same(&y.f, &x.0))) {
        let m = n * x.1 * molar(cx, &x.0)?;
        out.push(rule(format!("{} formed", x.0.text), grams(m, unit)));
    }
    for x in &g {
        let c = r.left.iter().find(|y| same(&y.0, &x.f)).map_or(0.0, |y| y.1);
        cx.step("ToMoles", Expr::str(x.f.text.clone()), quant(x.moles.unwrap_or(0.0), "mol"));
        if let Some(m) = x.moles.filter(|m| c > 0.0 && (m - n * c) / m > 1e-9) {
            out.push(rule(format!("{} left over", x.f.text), grams((m - n * c) * x.mass, unit)));
        }
    }
    usual(cx, &r, text(&a[1]));
    done(list(out))
}
pub fn limiting(cx: &mut Cx, a: &[Expr]) -> R {
    let g = given(cx, &a[0])?;
    if g.len() < 2 {
        return cx.refuse(No::Input, "Something can only run out first when two or more things react. Write both amounts, such as 10 g H2 and 50 g O2");
    }
    let left: Vec<Formula> = g.iter().map(|x| x.f.clone()).collect();
    let r = reaction(cx, text(&a[1]), &left, None)?;
    let (n, k) = runs(cx, &r, &g)?;
    let all: Vec<String> = g.iter().filter_map(|x| { let c = r.left.iter().find(|y| same(&y.0, &x.f))?.1; Some(format!("{} is enough for {} mol of the reaction", x.f.text, plain(&figures(x.moles? / c, 3)))) }).collect();
    cx.note(say!("{all}", all = all.join("; ")));
    if g.iter().filter(|x| x.moles.is_some_and(|m| r.left.iter().find(|y| same(&y.0, &x.f)).is_some_and(|c| (m / c.1 - n).abs() <= 1e-9 * n))).count() > 1 {
        cx.note("Both run out together");
    }
    usual(cx, &r, text(&a[1]));
    done(Expr::str(g[k].f.text.clone()))
}
/// How much of one thing goes with a given amount of another, on either side.
pub fn amount_of(cx: &mut Cx, a: &[Expr]) -> R {
    let w = formula(cx, &a[0])?;
    let g = given(cx, &a[1])?;
    let left: Vec<Formula> = g.iter().map(|x| x.f.clone()).collect();
    let r = reaction(cx, text(&a[2]), &left, Some(&w))?;
    let (n, k) = runs(cx, &r, &g)?;
    let Some(c) = r.left.iter().chain(&r.right).find(|x| same(&x.0, &w)) else {
        return cx.refuse(No::Input, say!("{w} does not take part in {r}", w = w.text, r = r.text));
    };
    let moles = n * c.1;
    let m = molar(cx, &w)?;
    cx.step("ToMoles", Expr::str(g[k].f.text.clone()), quant(g[k].moles.unwrap_or(0.0), "mol"));
    cx.step("MoleRatio", Expr::str(r.text.clone()), quant(moles, "mol"));
    cx.note(say!("That is {n} mol of {w}", n = plain(&figures(moles, 4)), w = w.text));
    if g.len() > 1 { cx.note(say!("{f} runs out first", f = g[k].f.text.clone())); }
    usual(cx, &r, text(&a[2]));
    let unit = g[k].unit.as_str();
    done(if text(&a[3]) == "moles" { quant(moles, "mol") } else { grams(moles * m, if unit == "mol" || unit == "mmol" { "g" } else { unit }) })
}
pub fn yielded(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (size(cx, &a[0], "g")?.to_f64(), size(cx, &a[1], "g")?.to_f64());
    if x > y { cx.note("More than the calculation allows: the product is not pure or not dry, or one of the two numbers is wrong"); }
    done(quant(100.0 * x / y, "%"))
}
/// The equation that belongs to some reactants, and what it is called.
pub fn products(cx: &mut Cx, a: &[Expr]) -> R {
    let t = text(&a[0]);
    let r = reaction(cx, t, &[], None)?;
    let v: Vec<Formula> = r.left.iter().map(|x| x.0.clone()).collect();
    let has = |s: &str| v.iter().any(|f| f.text == s) || r.right.iter().any(|x| x.0.text == s);
    if has("CO2") && has("H2O") && !has("O2") && v.len() == 2 { cx.note("The gas that foams is carbon dioxide"); }
    for x in &r.right {
        if let Some(n) = names::usual(&x.0).first() { cx.note(say!("{f} is {n}", f = x.0.text.clone(), n = n.to_string())); }
    }
    done(Expr::str(r.text))
}
/// Whole numbers of atoms from masses or shares of mass.
pub fn empirical(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v: Vec<(String, f64)> = vec![];
    let mut sum = 0.0;
    for p in a[0].args() {
        let f = formula(cx, &p.args()[0])?;
        let x = f64_of(&p.args()[1]).unwrap_or(0.0);
        sum += x;
        v.push((f.text.clone(), x / molar(cx, &f)?));
    }
    let least = v.iter().map(|x| x.1).fold(f64::INFINITY, f64::min);
    let near = |k: usize| v.iter().map(|x| { let y = x.1 / least * k as f64; (y - y.round()).abs() / k as f64 }).fold(0.0, f64::max);
    let Some(k) = (1..9usize).find(|k| near(*k) < 0.03) else {
        return cx.refuse(No::Undefined, "These shares do not give whole numbers of atoms. Look at the figures again: together they should make 100 %");
    };
    if (sum - 100.0).abs() > 1.5 { cx.note("The numbers do not add up to 100, so they were taken as masses or parts of the whole"); }
    // carbon, hydrogen, then by the alphabet (Hill), when there is carbon; else as typed
    if v.iter().any(|x| x.0 == "C") { v.sort_by_key(|x| (match x.0.as_str() { "C" => 0, "H" => 1, _ => 2 }, x.0.clone())); }
    let write = |m: i64| v.iter().map(|x| { let n = (x.1 / least * k as f64).round() as i64 * m; if n == 1 { x.0.clone() } else { format!("{}{n}", x.0) } }).collect::<String>();
    let simple = write(1);
    let Some(whole) = size_in(&a[1], "g/mol").map(|r| r.to_f64()) else {
        cx.note("The simplest formula. The molecule may hold it several times: give the molar mass to know");
        return done(Expr::str(simple));
    };
    let one = match parse_formula(&simple) { Ok(f) => molar(cx, &f)?, Err(_) => return cx.refuse(No::Input, "This is no formula") };
    let m = (whole / one).round();
    if m < 1.0 || (whole / one - m).abs() > 0.05 * m {
        return cx.refuse(No::Undefined, say!("The simplest formula {f} weighs {one} g/mol, and {whole} is no whole multiple of it", f = simple, one = plain(&figures(one, 4)), whole = plain(&figures(whole, 4))));
    }
    cx.note(say!("The simplest formula {f} weighs {one} g/mol, and the molecule holds it {m} times", f = simple, one = plain(&figures(one, 4)), m = m as i64));
    done(Expr::str(write(m as i64)))
}
/// Pairs of cleaners that make a poisonous gas. CDC: never mix household cleaners.
/// One thing from the cupboard that people think of mixing with bleach.
pub fn read_cleaner(t: &str) -> Option<Expr> {
    const KNOWN: &[&str] = &["ammonia", "vinegar", "white vinegar", "alcohol", "rubbing alcohol", "isopropyl alcohol", "ethanol", "acetone", "nail polish remover", "hydrogen peroxide", "peroxide", "acid", "hydrochloric acid", "muriatic acid", "citric acid", "lemon juice", "descaler", "limescale remover", "rust remover", "toilet cleaner", "toilet bowl cleaner", "drain cleaner", "glass cleaner", "window cleaner", "windex", "urine", "baking soda", "detergent", "laundry detergent", "dish soap", "washing up liquid", "soap", "oven cleaner"];
    let t = t.trim().to_lowercase();
    KNOWN.contains(&t.as_str()).then(|| Expr::str(t))
}
pub fn mixing(cx: &mut Cx, a: &[Expr]) -> R {
    let t = text(&a[0]).to_lowercase();
    let has = |v: &[&str]| v.iter().any(|w| t.contains(w));
    let bleach = has(&["bleach", "chlorine", "hypochlorite", "naclo"]);
    let mut s = quod_expr::Source::new("US Centers for Disease Control and Prevention, Cleaning and Disinfecting with Bleach, and the chemical fact sheets on chlorine and ammonia", "Never mix household bleach with any other cleaners or disinfectants");
    s.licence = "US government work, public domain".into();
    s.retrieved = "2026-12-24".into();
    let why = if bleach && has(&["ammonia", "nh3", "windex", "urine"]) {
        "Never mix them. Bleach and ammonia give off chloramine, a poisonous gas that harms the lungs"
    } else if bleach && has(&["alcohol", "ethanol", "spirit", "acetone", "nail polish"]) {
        "Never mix them. Bleach and alcohol or acetone make chloroform and other poisonous substances"
    } else if bleach && has(&["peroxide"]) {
        "Never mix them. Bleach and hydrogen peroxide react at once and give off so much oxygen that it sprays or bursts the bottle"
    } else if bleach && has(&["drain"]) {
        "Never mix them. Some drain cleaners are acids, and with bleach these give off chlorine, a poisonous gas; others are strong lyes that get hot and spray"
    } else if bleach && has(&["vinegar", "acid", "descaler", "toilet", "lemon", "rust remover", "limescale", "lime remover", "hcl"]) {
        "Never mix them. Bleach and an acid give off chlorine, a poisonous gas that harms the lungs"
    } else if bleach && has(&["water"]) && !has(&["cleaner", "soap", "detergent"]) {
        cx.source(std::sync::Arc::new(s));
        cx.note("Never with vinegar, ammonia or any other cleaner, and with open windows");
        return done(Expr::str("Water is the one thing that bleach is mixed with, to make it thinner. Take as much as the label of the bottle says"));
    } else if bleach {
        "Do not mix them. Bleach with any other cleaner can release vapours that are dangerous to breathe"
    } else if has(&["peroxide"]) && has(&["vinegar", "acid"]) {
        return cx.refuse(No::Unsupported, "Do not put them into one bottle: vinegar and hydrogen peroxide make peracetic acid, which burns the skin, the eyes and the lungs");
    } else {
        return cx.refuse(No::Unsupported, "Whether two things may be mixed is not worked out here, only the warning about bleach. Do not mix household cleaners; the labels say what they must not meet");
    };
    cx.source(std::sync::Arc::new(s));
    cx.note("If it has happened: leave the room at once, get fresh air, and call the poison centre or the emergency number if breathing is hard");
    done(Expr::str(why))
}
pub fn read_mixed(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t);
    let cleaners = ["bleach", "ammonia", "windex", "cleaner", "cleaners", "drain cleaner", "toilet cleaner", "descaler", "chlorine", "hypochlorite", "peroxide"];
    let two = [" and ", " with ", " or ", " + ", " to "].iter().any(|w| t.contains(w));
    (two && t.len() < 80 && cleaners.iter().any(|c| t.split([' ', ',']).any(|w| w == *c))).then(|| Expr::str(t.trim()))
}

/// n R T / p. What stands at room temperature as a liquid or a solid is no gas there.
pub fn gas(cx: &mut Cx, a: &[Expr]) -> R {
    let n = if is(&a[0], "mol") { size(cx, &a[0], "mol")?.to_f64() } else {
        let g = given(cx, &list(vec![a[0].clone()]))?;
        let f = &g[0].f;
        const GASES: [&str; 24] = ["H2", "He", "N2", "O2", "O3", "F2", "Cl2", "Ne", "Ar", "Kr", "Xe", "Rn", "CO2", "CO", "CH4", "C2H6", "C2H4", "C2H2", "C3H8", "NH3", "NO", "N2O", "SO2", "HCl"];
        if !GASES.contains(&f.text.as_str()) { return cx.refuse(No::Undefined, say!("{f} is no gas at these conditions, or not one that is listed here", f = f.text)); }
        cx.note("Taken as an ideal gas. Real ones differ by about one per cent, and by more when they are near to becoming liquid");
        g[0].moles.unwrap_or(1.0)
    };
    let (t, p, said) = match text(&a[1]) {
        "1 atm" => (273.15, 101_325.0, "0 °C and 1 atm (101.325 kPa), the older meaning of STP, which many school books still use"),
        "25" => (298.15, 101_325.0, "25 °C and 1 atm (101.325 kPa)"),
        _ => (273.15, 100_000.0, "0 °C and 1 bar (100 kPa), the meaning of STP since 1982. With the older 1 atm it is 1.3 % less: 22.41 L for each mole"),
    };
    cx.note(say!("At {said}", said));
    done(quant(1000.0 * n * 8.314_462_618 * t / p, "L"))
}
