//! All areas and all doors in one program.
#![forbid(unsafe_code)]
include!(concat!(env!("OUT_DIR"), "/areas.rs"));
pub mod door;
pub mod frozen;
pub mod lock;

pub const SETTLED: &str = include_str!("../settled.tsv");
/// Areas, or single names, whose questions the older readers still answer better, with the reason. The author who changes that takes the line out.
pub const OLDER: &str = include_str!("../older.tsv");
pub fn system() -> quod_host::System {
    quod_host::System::new(AREAS, SETTLED, REVIEWED, std::sync::Arc::new(quod_host::Nowhere)).expect("the numbers and units work without any area")
}
