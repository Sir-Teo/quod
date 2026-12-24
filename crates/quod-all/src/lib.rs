//! All areas and all doors in one program.
#![forbid(unsafe_code)]
include!(concat!(env!("OUT_DIR"), "/areas.rs"));
pub mod door;
pub mod frozen;
pub mod lock;

pub const SETTLED: &str = include_str!("../settled.tsv");
/// Areas, or single names, whose questions the older readers still answer better, with the reason. The author who changes that takes the line out.
pub const OLDER: &str = include_str!("../older.tsv");
/// A question to a session, for the notebook and the command line. Numbers with an error are read here, because an area
/// knows them: everywhere else `2.30 +- 0.05` is a sum.
pub fn reply(k: &mut quod_kernel::Kernel, src: &str) -> Result<quod_bridge::reply::Reply, String> {
    let mut r = match quod_area::unit::sum::read(src) {
        Some(e) => quod_bridge::reply::expression(k, &e)?,
        None => quod_bridge::reply::reply(k, src)?,
    };
    if r.words.is_none() {
        r.words = r.value.as_ref().and_then(measured);
    }
    Ok(r)
}
/// `9.43 ± 0.31 m` and `10 cm`.
fn measured(v: &quod_expr::Expr) -> Option<String> {
    match v.args_of("Quantity") {
        Some([v, u]) => Some(format!("{} {}", measured(v).or_else(|| v.is_number().then(|| v.to_string()))?, u.as_str()?)),
        _ => Some(v).filter(|v| quod_area::unit::is_around(v)).map(quod_area::unit::math::around_text),
    }
}
/// The functions of the program without the reader of questions. An area that does not fit is left out by `system`.
pub fn functions() -> std::sync::Arc<quod_kernel::Registry> {
    quod_host::System::functions(AREAS, REVIEWED, std::sync::Arc::new(quod_host::Nowhere)).unwrap_or_else(|_| system().registry)
}
pub fn system() -> quod_host::System {
    quod_host::System::new(AREAS, SETTLED, REVIEWED, std::sync::Arc::new(quod_host::Nowhere)).expect("the numbers and units work without any area")
}
