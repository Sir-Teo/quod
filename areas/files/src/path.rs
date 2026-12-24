//! Names of files as text. Nothing here looks whether such a file exists. The rules are those of Unix, and of Windows if it
//! is asked for: there both signs part the names, and `C:` begins a path.
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

pub struct Path<'a> {
    /// `/`, `C:\`, `C:`, `\\server\share\` or nothing.
    pub root: String,
    pub parts: Vec<&'a str>,
    pub sign: char,
}
fn windows(cx: &Cx, e: &Expr) -> R<bool> {
    match e.as_str() { Some("Windows") => Ok(true), Some("Unix" | "MacOSX") => Ok(false), _ => cx.refuse(No::Input, "OperatingSystem is \"Unix\", \"MacOSX\" or \"Windows\"") }
}
impl<'a> Path<'a> {
    pub fn of(t: &'a str, windows: bool) -> Path<'a> {
        // `C:\` at the beginning is Windows wherever it is asked
        let windows = windows || t.starts_with(|c: char| c.is_ascii_alphabetic()) && t[1..].starts_with(":\\");
        let part = |c: char| c == '/' || windows && c == '\\';
        let sign = if windows { '\\' } else { '/' };
        let drive = if windows && t.as_bytes().get(1) == Some(&b':') && t.starts_with(|c: char| c.is_ascii_alphabetic()) { 2 } else { 0 };
        let mut root = t[..drive].to_string();
        if t[drive..].starts_with(part) {
            root.push(sign);
        }
        Path { root, parts: t[drive..].split(part).filter(|p| !p.is_empty()).collect(), sign }
    }
    pub fn text(&self) -> String {
        self.root.clone() + &self.parts.join(&self.sign.to_string())
    }
}
fn of<'e>(cx: &Cx, e: &'e Expr, system: &Expr) -> R<Path<'e>> {
    Ok(Path::of(e.as_str().unwrap_or(""), windows(cx, system)?))
}
/// `a.tar.gz` is `a.tar` and `gz`. A name that begins with a point, `.profile`, has no ending, as in Python.
pub fn cut(name: &str) -> (&str, &str) {
    match name.rfind('.') { Some(k) if !name[..k].trim_start_matches('.').is_empty() => (&name[..k], &name[k + 1..]), _ => (name, "") }
}
fn done(t: impl Into<String>) -> R {
    Ok(Out::Done(Expr::str(t)))
}
pub fn join(cx: &mut Cx, a: &[Expr]) -> R {
    let w = windows(cx, &a[1])?;
    let v: Option<Vec<&str>> = a[0].args().iter().map(Expr::as_str).collect();
    let Some(v) = v.filter(|v| !v.is_empty()) else { return cx.refuse(No::Input, "FileNameJoin needs a list of names, {\"photos\", \"summer\", \"a.jpg\"}") };
    cx.spend(20 * v.len() as u64)?;
    // An empty first name is the root, and so is a drive, as FileNameSplit gives them
    let mut p = Path::of(v[0], w);
    if v.len() > 1 && (v[0].is_empty() || p.parts.is_empty() && p.root.ends_with(':')) {
        p.root.push(p.sign);
    }
    for n in &v[1..] {
        let q = Path::of(n, w);
        if !q.root.is_empty() {
            return cx.refuse(No::Input, say!("{n} begins at the root, so it cannot stand below {p}", n = n.to_string(), p = p.text()));
        }
        p.parts.extend(q.parts);
    }
    done(p.text())
}
pub fn split(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0], &a[1])?;
    let first = if p.root.is_empty() { None } else { Some(p.root.trim_end_matches(p.sign).to_string()) };
    Ok(Out::Done(Expr::list(first.into_iter().chain(p.parts.iter().map(|t| t.to_string())).map(Expr::str).collect())))
}
/// The last name of a path.
pub fn last(t: &str, w: bool) -> String {
    Path::of(t, w).parts.last().map_or(String::new(), |t| t.to_string())
}
/// `n` names from the front, or from the end if it is negative.
fn some(cx: &Cx, p: &mut Path, n: i64, keep: bool) -> R<()> {
    let (len, k) = (p.parts.len(), n.unsigned_abs() as usize);
    if k > len {
        return cx.refuse(No::Undefined, say!("The number of names in this path is only {len}", len));
    }
    p.parts = if keep { p.parts[if n >= 0 { 0..k } else { len - k..len }].to_vec() } else if n >= 0 { p.parts[k..].to_vec() } else { p.parts[..len - k].to_vec() };
    // Without its first names a path begins nowhere
    if keep && n < 0 || !keep && n > 0 {
        p.root.clear();
    }
    Ok(())
}
pub fn take(cx: &mut Cx, a: &[Expr]) -> R {
    let mut p = of(cx, &a[0], &a[2])?;
    some(cx, &mut p, a[1].as_i64().unwrap_or(-1), true)?;
    done(p.text())
}
pub fn drop(cx: &mut Cx, a: &[Expr]) -> R {
    let mut p = of(cx, &a[0], &a[2])?;
    some(cx, &mut p, a[1].as_i64().unwrap_or(-1), false)?;
    done(p.text())
}
pub fn base(cx: &mut Cx, a: &[Expr]) -> R {
    let w = windows(cx, &a[1])?;
    done(cut(&last(a[0].as_str().unwrap_or(""), w)).0)
}
pub fn ending(cx: &mut Cx, a: &[Expr]) -> R {
    let w = windows(cx, &a[1])?;
    done(cut(&last(a[0].as_str().unwrap_or(""), w)).1)
}
/// The folder that a file is in, with the sign behind it that says so.
pub fn folder(cx: &mut Cx, a: &[Expr]) -> R {
    let mut p = of(cx, &a[0], &a[2])?;
    let n = a[1].as_i64().unwrap_or(1);
    if n < 1 {
        return cx.refuse(No::Input, "The number of steps upwards is 1 or more");
    }
    p.parts.truncate(p.parts.len().saturating_sub(n as usize));
    let t = p.text();
    done(if p.parts.is_empty() { t } else { t + &p.sign.to_string() })
}
pub fn depth(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0], &a[1])?;
    Ok(Out::Done(Expr::from((p.parts.len() + !p.root.is_empty() as usize) as i64)))
}
