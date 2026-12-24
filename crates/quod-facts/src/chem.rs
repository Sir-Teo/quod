//! Formulas, molar masses, balanced equations and amounts.
//!
//! Atom counting is exact arithmetic. Masses are ranges: IUPAC states each standard
//! atomic weight as an interval, or a value with a margin, that normal samples are
//! expected to stay inside "with great certitude" (Possolo et al., Pure Appl. Chem.
//! 2018), so adding the ends gives a range for the compound.
//!
//! The formulas themselves and the balancing are in the area of chemistry.

pub use area_solutions::balance::{balance, find_arrow, split_coefficient, split_side, Balance, Coefficients};
pub use area_solutions::formula::{is_element_name, named, parse_formula, resolve, symbol, tidy, Formula, DEUTERIUM, DIATOMIC, TRITIUM};
use crate::data::{constants, elements};
use crate::value::{decimal, plain, Form, Value};
use quod_num::{Int, Rat};

/// Mass of one mole, in g/mol, with the range that normal samples stay inside.
#[derive(Clone, Debug)]
pub struct MolarMass {
    pub value: Value,
    /// per element: symbol, count, atomic weight, contribution
    pub parts: Vec<(&'static str, Rat, Value, Value)>,
}

/// Atomic weight as a range, with the conventional value in the middle.
pub(crate) fn atomic_weight(z: u8) -> Result<Value, String> {
    let c = |n: &str| constants().iter().find(|c| c.names[0] == n).map(|c| c.value()).ok_or("missing constant");
    if z == DEUTERIUM || z == TRITIUM {
        // nucleus plus electron; the binding energy, 1.5e-8 u, goes into the range
        let n = c(if z == DEUTERIUM { "deuteron mass in u" } else { "triton mass in u" })?.add(&c("electron mass in u")?);
        let b = decimal("2e-8").unwrap().0;
        return Ok(Value { lo: &n.lo - &b, hi: n.hi, mid: n.mid, unit: String::new() });
    }
    let e = elements().get(z as usize - 1).ok_or("no such element")?;
    if e.weight.is_empty() {
        return Err(format!(
            "{} ({}) has no standard atomic weight: it is radioactive and has no normal mixture of isotopes. Its isotope {}-{} has mass number {}.",
            e.name, e.symbol, e.name, e.mass_number, e.mass_number
        ));
    }
    let (mut v, form) = Value::printed(e.weight, "").ok_or("unreadable weight")?;
    if form == Form::Interval {
        v.mid = Value::printed(e.abridged, "").ok_or("unreadable weight")?.0.mid;
    }
    Ok(v)
}

pub fn molar_mass(f: &Formula) -> Result<MolarMass, String> {
    let zero = Value::exact(Rat::zero(), "g/mol");
    let mut total = zero.clone();
    let mut parts = Vec::new();
    for (&z, n) in &f.atoms {
        let w = atomic_weight(z)?;
        let c = w.scale(n, "g/mol");
        total = total.add(&c);
        parts.push((symbol(z), n.clone(), w, c));
    }
    if f.charge != 0 {
        let me = constants().iter().find(|c| c.names[0] == "electron mass in u").ok_or("missing constant")?.value();
        total = total.add(&me.scale(&Rat::from(-f.charge), "g/mol"));
    }
    // since 2019 one mole of atomic mass units is a gram only to within 2 parts in 10^9
    let mu = constants().iter().find(|c| c.names[0] == "molar mass constant").ok_or("missing constant")?.value().scale(&Rat::from(1000), "");
    let mid = total.mid.clone();
    let mut value = total.mul(&mu, "g/mol");
    value.mid = mid;
    Ok(MolarMass { value, parts })
}

// ---------------------------------------------------------------- amounts

/// An amount as typed: grams or moles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Gram,
    Mole,
}

/// What a reaction makes from given amounts.
#[derive(Clone, Debug)]
pub struct Yield {
    /// the substance that runs out first (index into left)
    pub limiting: usize,
    /// moles and grams of every substance, left side used and right side made
    pub moles: Vec<Value>,
    pub grams: Vec<Value>,
    /// grams left over on the left side for the substances whose amount was given
    pub left_over: Vec<Option<Value>>,
}

/// Amounts for a unique balance; `given[i]` is the amount of left substance i, None for "enough".
pub fn stoichiometry(b: &Balance, given: &[Option<(Rat, Unit)>]) -> Result<Yield, String> {
    if !b.is_unique() {
        return Err("This equation balances in more than one way, so the amounts are not settled by it.".into());
    }
    let c = &b.independent[0];
    let all: Vec<&Formula> = b.left.iter().chain(&b.right).collect();
    let mass: Vec<Value> = all.iter().map(|f| molar_mass(f).map(|m| m.value)).collect::<Result<_, _>>()?;
    let mut have: Vec<Option<Value>> = Vec::new();
    for (i, g) in given.iter().enumerate().take(b.left.len()) {
        have.push(match g {
            None => None,
            Some((x, _)) if *x <= Rat::zero() => return Err("Amounts must be greater than zero.".into()),
            Some((x, Unit::Mole)) => Some(Value::exact(x.clone(), "mol")),
            Some((x, Unit::Gram)) => Value::exact(x.clone(), "g").div(&mass[i], "mol"),
        });
    }
    // runs of the reaction each amount allows
    let runs: Vec<(usize, Value)> = have.iter().enumerate().filter_map(|(i, h)| Some((i, h.as_ref()?.scale(&Rat::new(Int::from(1i64), c[i].clone()), "mol")))).collect();
    let (limiting, run) = runs.iter().min_by(|a, b| a.1.mid.cmp(&b.1.mid)).ok_or("Give the amount of at least one starting substance.")?.clone();
    if let Some((j, _)) = runs.iter().find(|(j, r)| *j != limiting && r.overlaps(&run) && !(r.is_exact() && run.is_exact())) {
        return Err(format!("{} and {} run out so nearly together that the atomic weights don't settle which is first.", all[limiting].text, all[*j].text));
    }
    let moles: Vec<Value> = c.iter().map(|k| run.scale(&Rat::from(k.clone()), "mol")).collect();
    // dividing by one molar mass and multiplying by another: the ranges are independent only for
    // different substances, so the limiting substance keeps the amount that was typed
    let grams = moles
        .iter()
        .enumerate()
        .map(|(i, m)| match &given.get(i) {
            Some(Some((x, Unit::Gram))) if i == limiting => Value::exact(x.clone(), "g"),
            _ => m.mul(&mass[i], "g"),
        })
        .collect::<Vec<_>>();
    let left_over = have
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let h = h.as_ref()?;
            if i == limiting {
                return Some(Value::exact(Rat::zero(), "g"));
            }
            let start = match &given[i] {
                Some((x, Unit::Gram)) => Value::exact(x.clone(), "g"),
                _ => h.mul(&mass[i], "g"),
            };
            Some(start.add(&grams[i].scale(&Rat::from(-1), "g")))
        })
        .collect();
    Ok(Yield { limiting, moles, grams, left_over })
}

/// "2 C, 6 H"
pub(crate) fn count_text(f: &Formula) -> String {
    f.atoms.iter().map(|(z, n)| format!("{} {}", plain(n, 12), symbol(*z))).collect::<Vec<_>>().join(", ")
}
