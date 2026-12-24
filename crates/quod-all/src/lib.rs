//! All areas and all doors in one program.
#![forbid(unsafe_code)]
include!(concat!(env!("OUT_DIR"), "/areas.rs"));
pub mod door;
pub mod frozen;
pub mod lock;
pub mod names;
mod reply;
pub use reply::{json, reply, Told};

pub const SETTLED: &str = include_str!("../settled.tsv");
/// Areas, or single names, whose questions the older readers still answer better, with the reason. The author who changes that takes the line out.
pub const OLDER: &str = include_str!("../older.tsv");
/// What this program lends the areas: no packs, and the drawing of charts and graphs.
struct Here;
impl quod_host::World for Here {
    fn pack(&self, name: &str) -> Result<std::sync::Arc<[u8]>, String> {
        quod_host::Nowhere.pack(name)
    }
    fn svg(&self, e: &quod_expr::Expr) -> Result<String, String> {
        quod_ask::svg(e)
    }
}
/// The functions of the program without the reader of questions. An area that does not fit is left out by `system`.
pub fn functions() -> std::sync::Arc<quod_kernel::Registry> {
    quod_host::System::functions(AREAS, REVIEWED, std::sync::Arc::new(Here)).unwrap_or_else(|_| system().registry)
}
/// The system that whoever asks in words shares. It holds no definitions, so it is made once.
pub fn shared() -> &'static quod_host::System {
    static SYSTEM: std::sync::LazyLock<quod_host::System> = std::sync::LazyLock::new(system);
    &SYSTEM
}
/// The same for the author's own checks: what waits for a reader from the field answers here as if it had been read.
pub fn trial() -> quod_host::System {
    let off = AREAS.iter().flat_map(|a| a.entries.iter().filter(|e| !(a.expert.is_empty() && e.expert.is_empty())).map(|e| format!("{}\t{}\ttrial\n", a.name, e.signature())));
    quod_host::System::new(AREAS, SETTLED, &std::iter::once(REVIEWED.to_string()).chain(off).collect::<String>(), std::sync::Arc::new(Here)).expect("the numbers and units work without any area")
}
pub fn system() -> quod_host::System {
    quod_host::System::new(AREAS, SETTLED, REVIEWED, std::sync::Arc::new(Here)).expect("the numbers and units work without any area")
}
