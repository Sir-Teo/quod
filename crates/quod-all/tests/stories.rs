//! Word problems as the web page answers them. `tests/stories.tsv` has each with its answer, worked out by scripts/ask/corpus.py.
use quod_all::door::open;
use quod_ask::{Body, Context};

#[test]
fn word_problems() {
    let s = quod_all::system();
    let (mut wrong, mut n) = (vec![], 0);
    for l in include_str!("../../../tests/stories.tsv").lines().filter(|l| !l.starts_with('#')) {
        let v: Vec<&str> = l.split('\t').collect();
        let [q, truth, unit] = v[..] else { panic!("{l}") };
        n += 1;
        let p = open(&s, q, &Context::default(), &mut s.kernel()).0.page;
        let mut said: Vec<String> = p.answer.iter().flat_map(|a| a.lines.iter().map(|l| l.text.clone()).chain(a.decimal.clone())).collect();
        said.extend(p.cards.iter().filter(|_| p.answer.is_some()).filter_map(|c| if let Body::Rows(r) = &c.body { Some(r.iter().map(|r| r.value.text.clone())) } else { None }).flatten());
        let numbers = |t: &str| t.replace(',', "").split(|c: char| !c.is_ascii_digit() && c != '.').filter_map(|x| x.trim_matches('.').parse::<f64>().ok()).collect::<Vec<_>>();
        let good = match truth.parse::<f64>() {
            // Six digits are enough for whoever asks, and more than chance gives
            Ok(x) => said.iter().any(|t| numbers(t).iter().any(|y| (x - y).abs() <= 5e-6 * x.abs())) && (unit.is_empty() || said.iter().any(|t| t.contains(unit) || t.contains(unit.trim_end_matches('s')))),
            Err(_) => p.answer.is_none() && p.problem.is_some(),
        };
        if !good { wrong.push(format!("{q}\n    wants {truth} {unit}, says {said:?} {:?}", p.problem.map(|p| p.message))) }
    }
    assert!(wrong.is_empty() && n > 40, "{} of {n}:\n{}", wrong.len(), wrong.join("\n"));
}
#[test]
fn dbg() { println!("{:#?}", quod_ask::others("purple 30/400 vs 42/410")); }
