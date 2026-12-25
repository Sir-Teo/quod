//! Where a program stands: the folder its files are looked for in, the lines that were entered before, and what it may ask
//! the system and the person in front of it.
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr, Wish};


pub(super) const FUNCTIONS: &[Function] = &[
    f("In", "In[n] works out the n-th line again, and In[] the last one").args(0, 1).run(Exact, |cx, a| {
        let n = match a { [] => Some(-1), [n] => n.as_i64(), _ => None };
        let Some(n) = n else { return Ok(Out::Same) };
        let k = cx.kernel()?;
        let at = if n < 0 { k.inputs.len() as i64 + n } else { n - 1 };
        match usize::try_from(at).ok().and_then(|at| k.inputs.get(at)).cloned() {
            Some(e) => Ok(Out::Eval(e)),
            None => cx.refuse(Kind::Input, format!("There is no line {n} to work out again")),
        }
    }),
    f("$Line", "the number of the line that is being worked out"),
    f("Directory", "Directory[] is the folder in which files are looked for, as seen from the one where the program was started; that one is \".\"").args(0, 0).run(Exact, |cx, _| Ok(Out::Done(folder(cx)?))),
    f("SetDirectory", "SetDirectory[\"data\"] looks for files in this folder from now on. Only folders below the one where the program was started will do").attrs(ACTS).args(0, 1).run(Exact, |cx, a| {
        let Some(name) = a.first().map_or(Some(""), |a| a.as_str()) else { return cx.refuse(Kind::Input, "SetDirectory needs the name of a folder as a text") };
        let now = cx.kernel()?.session().folder.clone();
        let Some(new) = below(&now, name) else {
            return cx.refuse(Kind::Unsupported, format!("{name} lies outside of the folder in which the program was started, and a calculation stays inside"));
        };
        // Whoever lends the files decides whether this one is open; from there it is seen without the present folder
        let before = std::mem::take(&mut cx.kernel()?.session().folder);
        let there = cx.reach(&Wish::List(&new));
        cx.kernel()?.session().folder = before.clone();
        there?;
        let s = cx.kernel()?.session();
        (s.folder, _) = (new, s.folders.push(before));
        Ok(Out::Done(folder(cx)?))
    }),
    f("ResetDirectory", "ResetDirectory[] goes back to the folder before the last SetDirectory").attrs(ACTS).args(0, 0).run(Exact, |cx, _| {
        let s = cx.kernel()?.session();
        let Some(f) = s.folders.pop() else { return cx.refuse(Kind::Input, "There was no SetDirectory to take back") };
        s.folder = f;
        Ok(Out::Done(folder(cx)?))
    }),
    f("Environment", "Environment[\"HOME\"] is a variable of the system, or $Failed if there is none of this name").attrs(ACTS).args(1, 1).run(Sourced, |cx, a| {
        let Some(n) = a[0].as_str() else { return cx.refuse(Kind::Input, "Environment needs the name of a variable as a text") };
        let o = cx.kernel()?.outside();
        match o.variable(n) {
            Ok(v) => Ok(Out::Done(v.map_or(Expr::sym("$Failed"), |v| Expr::str(&v)))),
            Err(m) => cx.refuse(Kind::Unsupported, m),
        }
    }),
    f("Input", "Input[\"n = \"] asks the person at the terminal for a value").attrs(ACTS).args(0, 2).run(Exact, |cx, a| {
        let t = asked(cx, a)?;
        match quod_expr::parse(&t) {
            Ok(e) => Ok(Out::Eval(e)),
            Err(e) => cx.refuse(Kind::Input, format!("{t}: {}", e.msg)),
        }
    }),
    f("InputString", "InputString[\"name: \"] asks the person at the terminal for a text").attrs(ACTS).args(0, 2).run(Exact, |cx, a| Ok(Out::Done(Expr::str(&asked(cx, a)?)))),
];
fn folder(cx: &mut Cx) -> Result<Expr, Stop> {
    let f = &cx.kernel()?.session().folder;
    Ok(Expr::str(if f.is_empty() { "." } else { f }))
}
fn asked(cx: &mut Cx, a: &[Expr]) -> Result<String, Stop> {
    let prompt = a.first().map_or("? ".into(), |p| p.as_str().map_or_else(|| p.text(200).0, str::to_string));
    let o = cx.kernel()?.outside();
    o.ask(&prompt).or_else(|m| cx.refuse(Kind::Unsupported, m))
}
/// The place `name`, gone to from the folder `from`. `None` if it is not below the first folder of all.
pub(super) fn below(from: &str, name: &str) -> Option<String> {
    if name.starts_with(['/', '~']) || name.contains(['\\', '\0', ':']) {
        return None;
    }
    let mut at: Vec<&str> = from.split('/').filter(|p| !p.is_empty()).collect();
    for p in name.split('/') {
        match p {
            "" | "." => {}
            ".." => drop(at.pop()?),
            p => at.push(p),
        }
    }
    Some(at.join("/"))
}
impl Cx<'_> {
    /// The name of a file as whoever lends the files knows it. One that begins at the root, or is an address, stays.
    pub(super) fn located(&mut self, name: &str) -> Result<String, Stop> {
        let f = &self.kernel()?.session().folder;
        if f.is_empty() || name.starts_with('/') || name.contains(':') {
            return Ok(name.into());
        }
        let f = f.clone();
        below(&f, name).map_or_else(|| self.refuse(Kind::Unsupported, format!("{name} lies outside of the folder in which the program was started")), Ok)
    }
    /// What the definitions of `s` make of the call `e`, not worked out any further.
    pub(super) fn rewritten(&mut self, s: quod_expr::Sym, e: &Expr) -> Result<Option<Expr>, Stop> {
        let k = self.kernel()?;
        if k.is_built(s) {
            return Ok(None);
        }
        let Out::Done(all) = k.values_of("DownValues", &[Expr::symbol(s)])? else { return Ok(None) };
        let held = |e: &Expr| Expr::fn1(sym::HOLD_COMPLETE, e.clone());
        for r in all.args() {
            let [l, body] = r.args() else { continue };
            let to = |b: &Expr| Expr::list(vec![held(b)]);
            let right = match body.args_if(sym::CONDITION) { Some([b, c]) => Expr::fn2(sym::CONDITION, to(b), c.clone()), _ => to(body) };
            let v = self.value(&Expr::call("Replace", vec![held(e), Expr::fn2(sym::RULE_DELAYED, held(l), right)]))?;
            if let Some([b]) = v.args_if(sym::LIST) {
                return Ok(b.args().first().cloned());
            }
        }
        Ok(None)
    }
}
