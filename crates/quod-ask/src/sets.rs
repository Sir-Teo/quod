//! What is in a finite set, its subsets and pairs. Unions, statements and their tables are in the area `logic`.
use crate::found::*;
use crate::page::*;
use crate::words::*;
use quod_expr::Expr;

const AREA: &str = "sets and logic";
/// {1, 2, 3}: elements as written, without repeats
fn set(t: &str) -> Option<Vec<String>> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("sets ").trim_start_matches("set ").trim();
    let t = t.split_once('=').map_or(t, |p| p.1.trim());
    if matches!(t, "{}" | "∅" | "empty set") {
        return Some(vec![]);
    }
    let inner = t.strip_prefix('{')?.strip_suffix('}')?;
    // {1..5}
    if let Some((a, b)) = inner.split_once("...").or(inner.split_once("..")) {
        let (a, b) = (whole(a.trim_end_matches([',', ' ']).rsplit(',').next()?)?, whole(b.trim_start_matches([',', ' ']))?);
        return (a <= b && b - a < 1000).then(|| (a..=b).map(|n| n.to_string()).collect());
    }
    let mut out: Vec<String> = vec![];
    for p in quod_engine::natural::split_top(inner, false) {
        let p = constant(&p).map_or(p, |e| neat(&e).to_string());
        if !out.contains(&p) {
            out.push(p);
        }
    }
    Some(out)
}
fn write(v: &[String]) -> String {
    if v.is_empty() { "{} (the empty set)".into() } else { format!("{{{}}}", v.join(", ")) }
}
fn tidy(mut v: Vec<String>) -> Vec<String> {
    // Numbers in order, other things as they came
    if v.iter().all(|t| quod_num::Rat::parse(t).is_some()) {
        v.sort_by_key(|t| quod_num::Rat::parse(t));
    }
    v
}
fn answer(read: String, title: &str, v: Vec<String>) -> Found {
    let v = tidy(v);
    let mut p = Found::new(AREA, read).answer(title, vec![write(&v).into()], Grade::EXACT, "Every element was looked at");
    p.answer.as_mut().unwrap().value = v.iter().map(|t| quod_expr::parse(t).ok()).collect::<Option<Vec<_>>>().map(Expr::list);
    p.rows("properties", "Also", vec![Row::new("Number of elements", v.len().to_string(), Grade::EXACT)])
}
fn sets(t: &str) -> Option<Found> {
    if !t.contains(['{', '∅']) {
        return None;
    }
    let two = |c: &[&str]| Some((set(c[0])?, set(c[1])?));
    if let Some(f) = try_fit(t, &["is * a (proper) subset of *", "is * in *", "is * an element of *"], |c| {
        let b = set(c[1])?;
        let (yes, what) = if has_word(t, &["subset"]) {
            let a = set(c[0])?;
            let miss: Vec<String> = a.iter().filter(|x| !b.contains(x)).cloned().collect();
            let proper = has_word(t, &["proper"]);
            (miss.is_empty() && (!proper || a.len() < b.len()), if miss.is_empty() { if proper && a.len() == b.len() { "the two sets are equal".to_string() } else { "every element of the first is in the second".into() } } else { format!("{} is not in the second set", miss[0]) })
        } else {
            let x = constant(c[0]).map_or(c[0].to_string(), |e| neat(&e).to_string());
            (b.contains(&x), if b.contains(&x) { format!("{x} is in the set") } else { format!("{x} is not in the set") })
        };
        Some(Found::new(AREA, t).answer("Sets", vec![format!("{}: {what}", if yes { "Yes" } else { "No" }).into()], Grade::EXACT, "Every element was looked at"))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) power set of *", "(list) (all) (the) subsets of *", "how many subsets does * have", "(the) number of subsets of *", "how many subsets (are) (there) (of|in) *", "(what|find) (is) (the) cardinality|size of *", "how many elements (are) (in) *"], |c| {
        let a = tidy(set(c[0])?);
        if has_word(t, &["cardinality", "size", "elements"]) {
            return Some(Found::new(AREA, format!("number of elements of {}", write(&a))).answer("Number of elements", vec![a.len().to_string().into()], Grade::EXACT, "Repeated elements count once").value(&Expr::from(a.len() as i64)));
        }
        let n = quod_num::Int::from(2u64).pow(a.len() as u64);
        if has_word(t, &["many", "number"]) {
            return Some(Found::exact(AREA, format!("number of subsets of {}", write(&a)), "Number of subsets", &Expr::int(n), "Each element is in or out, so the count doubles with every element"));
        }
        if a.len() > 8 {
            return None;
        }
        let mut all: Vec<Vec<String>> = (0..1usize << a.len()).map(|m| a.iter().enumerate().filter(|(k, _)| m >> k & 1 == 1).map(|x| x.1.clone()).collect()).collect();
        all.sort_by_key(|s| s.len());
        let line = all.iter().map(|s| format!("{{{}}}", s.join(", "))).collect::<Vec<_>>().join(", ");
        Some(Found::new(AREA, format!("subsets of {}", write(&a))).answer("Subsets", vec![format!("{{{line}}}").into()], Grade::EXACT, "Every choice of elements is listed").rows("properties", "Also", vec![Row::new("Number of subsets", n.to_string(), Grade::EXACT)]))
    }) {
        return Some(f);
    }
    try_fit(t, &["(what|find) (is) (the) cartesian|cross product of (sets) * and *", "(what|find) (is) (the) complement of * in|relative-to *"], |c| {
        let (a, b) = two(c)?;
        if has_word(t, &["complement"]) {
            return Some(answer(format!("complement of {} in {}", write(&a), write(&b)), "Complement", b.into_iter().filter(|x| !a.contains(x)).collect()));
        }
        if a.len() * b.len() > 400 {
            return None;
        }
        Some(answer(format!("pairs from {} and {}", write(&a), write(&b)), "Cartesian product", a.iter().flat_map(|x| b.iter().map(move |y| format!("({x}, {y})"))).collect()))
    })
}

pub fn read(t: &str) -> Reply {
    sets(t).map(Ok)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t) {
            Some(Ok(f)) => f.answer.unwrap().lines[0].text.clone(),
            Some(Err(m)) => format!("! {m}"),
            None => "-".into(),
        }
    }
    #[test]
    fn subsets_and_elements() {
        for (q, a) in [
            ("power set of {1,2}", "{{}, {1}, {2}, {1, 2}}"),
            ("how many subsets does {a,b,c} have", "8"),
            ("is {1,2} a subset of {1,2,3}", "Yes: every element of the first is in the second"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
}
