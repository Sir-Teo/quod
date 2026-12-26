//! Science and world facts with receipts.
//!
//! [`ask`] reads plain English. It returns `None` when the text isn't about facts this
//! crate has, so the rest of Quod can try it; an error when it is but can't be answered,
//! with the reason and near misses instead of a guess; or a [`FactAnswer`].
//!
//! Every answer says how it was read, which source each figure came from, under which
//! licence, for which date, and what its range means. [`Status`] says how far to trust it:
//!
//! * exact: a definition, or counted (a balanced equation is counted again);
//! * sourced: read from a named source. Never "proved": a program can't check the world;
//! * derived: arithmetic on sourced figures, done with ranges in exact fractions, so the
//!   result's range is right whenever the sources' ranges are;
//! * estimate: a model or an undated figure is involved.
//!
//! When sources disagree, all are kept and the range covers them. The data and its
//! licences are in `data/` (see `data/DATA-LICENSES.md`); the code is MIT.
#![forbid(unsafe_code)]

mod answer;
mod ask;
mod chem;
mod data;
mod facts;
mod names;
mod pack;
mod towns;
mod unions;
mod value;

pub use answer::{FactAnswer, Receipt, Status, Table};
pub use ask::ask;
pub use chem::{balance, molar_mass, parse_formula, stoichiometry, symbol, Balance, Coefficients, Formula, MolarMass, Unit, Yield, DEUTERIUM, TRITIUM};
pub use data::{sources, City, Constant, Country, Element, Source, Substance};
#[doc(hidden)]
pub use facts::{states, years};
#[doc(hidden)]
pub use names::{city_names, maybe_city, position, towns_near, Position};
pub use pack::packed_size;
pub use value::Value;

/// A constant by full name, another common name, or "mass of the electron" style.
pub fn constant(name: &str) -> Option<&'static Constant> {
    names::constant_index().get(&names::norm(name)).copied()
}

/// An element by name or symbol ("gold", "Au").
pub fn element(name: &str) -> Option<&'static Element> {
    names::element(name, name, true)
}

/// A country or territory by name, other name or three-letter code. An error means the name fits two.
pub fn country(name: &str) -> Result<Option<&'static Country>, String> {
    names::country(name)
}

/// The formula of a common substance ("baking soda" gives "NaHCO3").
pub fn substance(name: &str) -> Option<&'static Substance> {
    chem::named(name)
}

/// All constants, elements, substances, countries, in table order.
pub fn all_constants() -> &'static [Constant] {
    data::constants()
}
pub fn all_elements() -> &'static [Element] {
    data::elements()
}
pub fn all_substances() -> &'static [Substance] {
    data::substances()
}
pub fn all_countries() -> &'static [Country] {
    data::countries()
}
