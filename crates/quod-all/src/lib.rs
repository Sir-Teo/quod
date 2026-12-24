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
/// knows them: everywhere else `2.30 +- 0.05` is a sum. A sentence that the reader of the language does not know goes to the
/// readers of the page, so that the two never say different things about what can be answered.
pub fn reply(k: &mut quod_kernel::Kernel, src: &str) -> Result<quod_bridge::reply::Reply, String> {
    let mut r = match quod_area::unit::sum::read(src) {
        Some(e) => quod_bridge::reply::expression(k, &e)?,
        None => match quod_bridge::reply::reply(k, src) {
            Err(m) if !quod_bridge::reply::reads(src) => return page(k, src).map_err(|said| said.unwrap_or(m)),
            r => r?,
        },
    };
    if r.words.is_none() {
        r.words = r.value.as_ref().and_then(measured);
    }
    Ok(r)
}
/// The headline of the page for a question in words. Where the page has none either, the reason if it has a particular one.
fn page(k: &mut quod_kernel::Kernel, src: &str) -> Result<quod_bridge::reply::Reply, Option<String>> {
    let page = door::open(shared(), src, &quod_ask::Context::default(), k).0.page;
    let said = page.problem.map(|p| p.message).filter(|m| !m.starts_with("This was not understood") && !m.starts_with("The word"));
    let a = page.answer.filter(|a| !a.lines.is_empty()).ok_or(said)?;
    let mut r = quod_bridge::reply::Reply::new(&a.title, &quod_expr::Expr::null(), a.grade.kernel());
    r.words = Some(a.lines.iter().map(|l| &l.text[..]).collect::<Vec<_>>().join("; "));
    r.reason = a.reason;
    r.notes.push(format!("Read as {}", page.reading.text));
    r.notes.extend(page.reading.conventions);
    for c in a.conditions {
        match c.math {
            Some(e) => r.conditions.push(e),
            None => r.notes.push(format!("This holds when {}", c.text)),
        }
    }
    for c in page.cards {
        match c.body {
            quod_ask::Body::Notes(n) => r.notes.extend(n),
            quod_ask::Body::Sources(s) => r.sources.extend(s.into_iter().map(|s| [s.source, s.valid, s.url].iter().filter(|t| !t.is_empty()).cloned().collect::<Vec<_>>().join(", "))),
            _ => {}
        }
    }
    r.sources.dedup();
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
/// The system that whoever asks in words shares. It holds no definitions, so it is made once.
pub fn shared() -> &'static quod_host::System {
    static SYSTEM: std::sync::LazyLock<quod_host::System> = std::sync::LazyLock::new(system);
    &SYSTEM
}
pub fn system() -> quod_host::System {
    quod_host::System::new(AREAS, SETTLED, REVIEWED, std::sync::Arc::new(quod_host::Nowhere)).expect("the numbers and units work without any area")
}
