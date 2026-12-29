//! From a clause to its event: when it is, who stands in which slot, and which rule reads it.
mod amount;
mod groups;
mod numbers;
mod places;
mod rules;
mod run;
mod verb;
mod when;
pub use numbers::*;
pub use when::When;
use places::where_told;
use when::a_state;
