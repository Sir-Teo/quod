//! All areas and all doors in one program.
#![forbid(unsafe_code)]
pub mod answers;
#[cfg(not(target_family = "wasm"))]
pub mod depth;
pub mod docs;
pub mod door;
pub mod everyday;
pub mod frozen;
mod inner;
pub mod lock;
pub mod names;
pub mod proofs;
mod reply;
pub mod report;
pub mod size;
mod versus;
use quod_area::Area;
use quod_areas::each;
pub use quod_areas::{DUE, REVIEWED};

pub use reply::{json, reply, Told};

/// All areas.
pub const AREAS: &[&Area] = if cfg!(target_family = "wasm") { LATER } else { quod_areas::AREAS };
/// The same, with a function for each entry.
pub const LATER: &[&Area] = include!(concat!(env!("OUT_DIR"), "/later.rs"));
pub const SETTLED: &str = include_str!("../settled.tsv");
/// Areas, or single names, whose questions the older readers still answer better, with the reason. The author who changes that takes the line out.
pub const OLDER: &str = include_str!("../older.tsv");
/// What the areas have, worked out by build.rs. Empty if one of them does not fit.
const INDEX: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/index"));
/// The functions of the program.
pub fn functions() -> std::sync::Arc<quod_kernel::Registry> {
    shared().registry.clone()
}
/// What this program lends the areas: the drawing of charts and graphs, and the checker of proofs.
struct Here;
impl quod_host::World for Here {
    fn svg(&self, e: &quod_expr::Expr) -> Result<String, String> {
        quod_ask::svg(&shared().kernel(), e)
    }
    fn certify(&self, e: &quod_expr::Expr) -> Result<quod_expr::Expr, String> {
        quod_prove::certify::answer(e)
    }
}
/// What a call gives, as text: a string without its quotes. The session is left as it was.
pub fn value(k: &quod_kernel::Kernel, call: &str) -> Option<String> {
    let v = k.fork().answer(&quod_expr::parse(call).ok()?, quod_host::page::limits(100_000_000)).value().ok()?.clone();
    Some(v.as_str().map_or_else(|| v.to_string(), str::to_string))
}
/// The system that whoever asks in words shares. It holds no definitions, so it is made once.
pub fn shared() -> &'static quod_host::System {
    static SYSTEM: std::sync::LazyLock<quod_host::System> = std::sync::LazyLock::new(system);
    &SYSTEM
}
/// The same for the author's own checks: what waits for a reader from the field answers here as if it had been read.
pub fn trial() -> quod_host::System {
    let off = AREAS.iter().flat_map(|a| a.all().filter(|e| !(a.expert.is_empty() && e.expert.is_empty())).map(|e| format!("{}\t{}\ttrial\n", a.name, e.signature())));
    quod_host::System::new(AREAS, SETTLED, &std::iter::once(REVIEWED.to_string()).chain(off).collect::<String>(), std::sync::Arc::new(Here)).expect("the numbers and units work without any area")
}
pub fn system() -> quod_host::System {
    let world = || std::sync::Arc::new(Here);
    static OPEN: std::sync::LazyLock<Option<quod_host::index::Index>> = std::sync::LazyLock::new(|| quod_host::index::Index::open(INDEX));
    let ready = OPEN.and_then(|x| quod_host::System::ready(AREAS, x, SETTLED, world()).ok());
    // Without an index the areas are read now, and the one that does not fit is left out
    ready.unwrap_or_else(|| quod_host::System::new(AREAS, SETTLED, REVIEWED, world()).expect("the numbers and units work without any area"))
}
