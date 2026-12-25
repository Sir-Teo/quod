//! Multiplying out, section 7: the rule `ri`.
use crate::number::{fraction, Natural, Whole};
use crate::term::Term;
use crate::{refuse_if, Meter, Reason, Res};
use std::collections::{btree_map::Entry, BTreeMap, HashMap};
use std::rc::Rc;

/// Atoms by their number, in order, each with its exponent (never 0)
type Product = Vec<(u32, u32)>;

/// Terms with whole coefficients (never 0) over one denominator, which has no common factor with all of them.
/// So every polynomial is written in one way
#[derive(PartialEq)]
struct Poly {
    terms: BTreeMap<Product, Whole>,
    under: Natural,
}

impl Poly {
    fn single(product: Product, coefficient: Whole, under: Natural) -> Poly {
        let terms = if coefficient.size.is_zero() { BTreeMap::new() } else { BTreeMap::from([(product, coefficient)]) };
        Poly { terms, under }
    }

    /// n(P) of the text
    fn count(&self) -> u64 { self.terms.len() as u64 }
    /// w(P)
    fn width(&self) -> u64 { self.terms.keys().map(Vec::len).max().unwrap_or(0) as u64 }
    /// b(P)
    fn bits(&self) -> u64 { self.terms.values().map(|c| c.size.bits()).fold(self.under.bits(), u64::max) }

    fn put(terms: &mut BTreeMap<Product, Whole>, product: Product, c: Whole) {
        match terms.entry(product) {
            Entry::Vacant(place) => _ = place.insert(c),
            Entry::Occupied(mut old) => {
                *old.get_mut() = old.get().add(&c);
                if old.get().size.is_zero() { old.remove(); }
            }
        }
    }

    /// In lowest terms, and within the limits
    fn finished(terms: BTreeMap<Product, Whole>, under: Natural, m: &mut Meter) -> Res<Poly> {
        let mut common = under.clone();
        for c in terms.values() {
            if common.is_one() { break; }
            // Euclid takes about as many steps as the smaller number has binary digits
            m.own(common.bits().min(c.size.bits()) * (common.bits() / 32 + 1))?;
            common = common.common(&c.size);
        }
        let mut poly = Poly { terms, under };
        if !common.is_one() {
            poly.under = poly.under.exactly(&common);
            for c in poly.terms.values_mut() { c.size = c.size.exactly(&common); }
        }
        let large = poly.bits() > 70_000 || poly.terms.keys().flatten().any(|(_, e)| *e > 1_000_000);
        refuse_if(large, Reason::Limit, "Multiplying out leads to too large a number or exponent")?;
        Ok(poly)
    }

    /// What one pair of terms costs
    fn price(&self, other: &Poly) -> u64 { 1 + self.width() + other.width() + self.bits() * other.bits() / 4096 }

    fn add(&self, other: &Poly, m: &mut Meter) -> Res<Poly> {
        m.units((self.count() + other.count()) * self.price(other))?;
        let mut terms = BTreeMap::new();
        for (from, by) in [(self, &other.under), (other, &self.under)] {
            for (product, c) in &from.terms {
                Poly::put(&mut terms, product.clone(), Whole::new(c.negative, c.size.mul(by)));
            }
        }
        Poly::finished(terms, self.under.mul(&other.under), m)
    }

    fn mul(&self, other: &Poly, m: &mut Meter) -> Res<Poly> {
        m.units((self.count() * other.count()).saturating_mul(self.price(other)))?;
        let mut terms = BTreeMap::new();
        for (a, c) in &self.terms {
            for (b, d) in &other.terms {
                let mut product = [&a[..], &b[..]].concat();
                product.sort_unstable();
                // The same atom twice becomes one with the sum of the exponents
                product.dedup_by(|next, kept| next.0 == kept.0 && { kept.1 += next.1; true });
                Poly::put(&mut terms, product, c.mul(d));
            }
        }
        Poly::finished(terms, self.under.mul(&other.under), m)
    }
}

/// What was multiplied out in this step. An expression that stands there twice is paid for once
#[derive(Default)]
struct Known {
    done: HashMap<Term, Rc<Poly>>,
    atoms: u32,
}

impl Known {
    fn poly(&mut self, e: &Term, m: &mut Meter) -> Res<Rc<Poly>> {
        if let Some(p) = self.done.get(e) { return Ok(p.clone()); }
        let p = match e.head() {
            Some((word @ ("+" | "*"), ab)) if ab.len() == 2 => {
                let (a, b) = (self.poly(ab[0], m)?, self.poly(ab[1], m)?);
                if word == "+" { a.add(&b, m)? } else { a.mul(&b, m)? }
            }
            Some(("^", ab)) if ab.len() == 2 && exponent(ab[1]).is_some() => {
                let a = self.poly(ab[0], m)?;
                let mut power = Poly::single(Vec::new(), Whole::new(false, Natural::from(1)), Natural::from(1));
                for _ in 0..exponent(ab[1]).unwrap_or(0) { power = power.mul(&a, m)?; }
                power
            }
            _ => match e.as_number().and_then(fraction) {
                Some((up, down)) => Poly::single(Vec::new(), up, down),
                None => {
                    self.atoms += 1;
                    Poly::single(vec![(self.atoms, 1)], Whole::new(false, Natural::from(1)), Natural::from(1))
                }
            },
        };
        let p = Rc::new(p);
        self.done.insert(e.clone(), p.clone());
        Ok(p)
    }
}

/// A written whole number from 0 to 1000
fn exponent(e: &Term) -> Option<u32> { e.as_natural().filter(|s| s.len() <= 4)?.parse().ok().filter(|n| *n <= 1000) }

/// Are the two numbers the same polynomial?
pub(crate) fn equal(s: &Term, t: &Term, m: &mut Meter) -> Res<bool> {
    let mut known = Known::default();
    Ok(known.poly(s, m)? == known.poly(t, m)?)
}
