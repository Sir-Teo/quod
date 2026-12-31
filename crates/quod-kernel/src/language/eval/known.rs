//! What can be said about a name: `Names` and `Information`.
use super::symbols::fits;
use super::*;
/// `f[n_] := f[n] = ...` has remembered many values: what was written comes first, then three of those, and how many there are.
fn in_short(v: &Expr) -> (Vec<&Expr>, Option<String>) {
    let (mut own, kept): (Vec<&Expr>, Vec<&Expr>) = v.args().iter().partition(|r| r.args()[0].any(&mut |t| matches!(t.head_name(), Some("Pattern" | "Blank" | "BlankSequence" | "BlankNullSequence"))));
    let few = if own.is_empty() || kept.len() < 7 { kept.len() } else { 3 };
    own.extend(&kept[..few]);
    (own, (few < kept.len()).then(|| format!("(* and {} more values that were remembered *)", kept.len() - few)))
}

impl Kernel {
    /// The names of the table and those with a definition that fit the pattern, in the order of the alphabet.
    pub(crate) fn known_names(&self, pattern: &str) -> R<Vec<String>> {
        let p = pattern.strip_prefix("Global`").or(pattern.strip_prefix("System`")).unwrap_or(pattern);
        if !p.contains(['*', '@']) {
            return Ok(if self.knows(Sym::new(p)) || quod_expr::is_constant_sym(Sym::new(p)) { vec![p.to_string()] } else { vec![] });
        }
        let mut v: Vec<&str> = self.reg.all().map(|f| f.name).chain(quod_expr::CONSTANTS.iter().map(|s| s.name())).chain(self.defs.symbols().into_iter().filter(|s| s.serial() == 0).map(|s| s.name())).collect();
        self.cx.spend((8 + p.len() as u64) * 8 * v.len() as u64)?;
        v.retain(|n| fits(p, n));
        v.sort_unstable();
        v.dedup();
        Ok(v.into_iter().map(str::to_string).collect())
    }
    /// Everything that was said about `s`, as it could be typed.
    pub(crate) fn definitions(&mut self, s: Sym) -> R<String> {
        if self.reg.get(s).is_some() && self.defs.get(s).is_none() {
            return Ok(format!("{s} is built in"));
        }
        let mut t: Vec<String> = vec![];
        let name = Expr::symbol(s);
        let Out::Done(at) = self.attributes(std::slice::from_ref(&name))? else { return Ok(String::new()) };
        if at.len() != 0 {
            t.push(format!("Attributes[{s}] = {at}"));
        }
        if self.attrs(s) & attr::READ_PROTECTED == 0 {
            for what in ["OwnValues", "DownValues", "SubValues", "UpValues", "NValues", "FormatValues", "Messages", "DefaultValues"] {
                let Out::Done(v) = self.values_of(what, std::slice::from_ref(&name))? else { continue };
                let (rules, more) = in_short(&v);
                t.extend(more);
                for r in rules {
                    let (l, r) = (&r.args()[0], &r.args()[1]);
                    t.push(format!("{} := {r}", l.args().first().unwrap_or(l)));
                }
            }
            if let Out::Done(v) = self.options(&[name])? {
                if v.len() != 0 {
                    t.push(format!("Options[{s}] = {v}"));
                }
            }
        }
        Ok(if t.is_empty() { "Null".into() } else { t.join("\n") })
    }
    /// The help text of a function of the table, or the text and the definitions that the user gave a name.
    pub(crate) fn told_about(&mut self, s: Sym) -> String {
        if let Some(f) = self.reg.get(s) {
            let mut t = if f.usage().starts_with(f.name) { f.usage().to_string() } else { format!("{}: {}", f.name, f.usage()) };
            for (q, a) in f.examples {
                t += &format!("\n  {q}  gives  {a}");
            }
            return t;
        }
        if quod_expr::is_constant_sym(s) {
            return format!("{s} is {}", match s {
                sym::TRUE | sym::FALSE => "one of the two answers of a test",
                sym::NULL => "what stands where there is nothing to show",
                sym::INTEGERS | sym::REALS | sym::COMPLEXES => "a set of numbers",
                sym::INFINITY | sym::COMPLEX_INFINITY => "larger than every number",
                sym::INDETERMINATE => "a value that cannot be determined",
                _ => "a constant",
            });
        }
        let usage = self.text_of(&[Expr::symbol(s), Expr::str("usage")]).and_then(|t| t.as_str().map(str::to_string));
        let mut t = usage.unwrap_or_else(|| s.to_string());
        for what in ["OwnValues", "DownValues", "SubValues", "UpValues"] {
            let Ok(Out::Done(v) | Out::Eval(v)) = self.values_of(what, &[Expr::symbol(s)]) else { continue };
            let (rules, more) = in_short(&v);
            for r in rules {
                let (l, r) = (&r.args()[0], &r.args()[1]);
                t += &format!("\n  {} := {}", l.args().first().unwrap_or(l).text(200).0, r.text(400).0);
            }
            more.iter().for_each(|m| t += &format!("\n  {m}"));
        }
        t
    }
    /// Functions that the question names like built-in ones, with a capital letter, and that are still there in the value
    /// because nobody has defined them, or of which a part was taken: a sentence for each. `F` and `Tax` with a definition are the user's own business.
    pub(crate) fn strangers(&self, question: &Expr, v: &Expr, notes: &[String]) -> Vec<String> {
        let mut found: Vec<Sym> = vec![];
        let mut look = |t: &Expr| {
            if let Some(h) = t.head_sym().filter(|h| h.serial() == 0 && !t.is_atom() && found.len() < 3 && !found.contains(h)) {
                let n = h.name();
                if n.len() > 2 && !matches!(n, "Sequence" | "Slot" | "SlotSequence") && n.starts_with(|c: char| c.is_ascii_uppercase()) && !n.contains('`') && !self.knows(h) && !quod_expr::is_constant_sym(h) && question.contains_sym(h) {
                    found.push(h);
                }
            }
        };
        v.visit(&mut |t| {
            look(t);
            // Shapes and colours are known to whoever draws the picture
            !matches!(t.head_name(), Some("Graphics" | "Graphics3D"))
        });
        // A part of such a call, as in `Timng[f[x]][[1]]`, is a part of what was typed and not of a result.
        question.visit(&mut |t| {
            if matches!(t.head_name(), Some("Part" | "First" | "Last" | "Most" | "Rest" | "Take" | "Drop" | "Extract" | "Length")) {
                t.args().first().into_iter().for_each(&mut look);
            }
            !matches!(t.head_name(), Some("Hold" | "HoldForm" | "HoldComplete" | "HoldPattern" | "Unevaluated"))
        });
        // Not what was said when a part was taken.
        found.into_iter().filter(|h| !notes.iter().any(|t| t.starts_with(&format!("{h} is not a function that is known here")))).map(|h| {
            let n = h.name();
            let mut near: Vec<(usize, &str)> = self.reg.all().map(|f| (distance(n, f.name), f.name)).filter(|(d, _)| *d <= match n.len() { 0..=3 => 0, 4..=5 => 1, _ => 2 }).collect();
            near.sort_unstable();
            let hint = near.first().map_or(String::new(), |(_, m)| format!(". Perhaps {m} was meant"));
            format!("{n} is not a function that is known here, so it stands for itself{hint}")
        }).collect()
    }
}
/// How many letters have to be put in, left out or changed, where large and small ones count as the same.
fn distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.to_ascii_lowercase().into_bytes(), b.to_ascii_lowercase().into_bytes());
    if a.len().abs_diff(b.len()) > 2 {
        return usize::MAX;
    }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let d = (corner + (x != y) as usize).min(row[j] + 1).min(row[j + 1] + 1);
            corner = std::mem::replace(&mut row[j + 1], d);
        }
    }
    row[b.len()]
}
