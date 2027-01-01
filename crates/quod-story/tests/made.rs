//! Stories made from a formula: the numbers and the wording come from a small generator, the answer from the formula and
//! never from the reader. Then one sentence is taken out or told twice: the answer must change or be refused.
use quod_story::{read, Outcome};

/// A kind of story: several wordings with the numbers a, b, c; from where they run; the answer; and the sentences that
/// are no fact but something that happens, so that telling them twice is another story.
struct Made { ways: &'static [&'static str], from: [(i64, i64); 3], is: fn(i64, i64, i64) -> (i64, i64), events: &'static [usize] }

const MADE: &[Made] = &[
    Made { ways: &["WHO has {a} GOODS. PRO eats {b} GOODS. PRO buys {c} more. How many GOODS does PRO have now?", "WHO has {a} GOODS. PRO loses {b} of them. Then PRO finds {c} GOODS. How many GOODS does WHO have now?"],
        from: [(40, 90), (3, 20), (21, 30)], is: |a, b, c| (a - b + c, 1), events: &[1, 2] },
    Made { ways: &["A box holds {b} GOODS. WHO has {a} boxes. PRO takes {c} GOODS out. How many GOODS are left?", "WHO has {a} boxes with {b} GOODS each. PRO eats {c} GOODS. How many GOODS are left?"],
        from: [(3, 9), (11, 19), (2, 9)], is: |a, b, c| (a * b - c, 1), events: &[] },
    Made { ways: &["A CUP costs {a} euros. A book costs {b} euros. What do {c} CUPs and a book cost?", "A CUP costs {a} euros and a book {b} euros. How much do {c} CUPs and one book cost?"],
        from: [(3, 9), (11, 19), (2, 8)], is: |a, b, c| (a * c + b, 1), events: &[] },
    Made { ways: &["A tank holds {a} litres. It loses {b} litres an hour. How much is left after {c} hours?", "A tank with {a} litres loses {b} litres every hour. How much is left after {c} hours?"],
        from: [(200, 300), (3, 9), (5, 12)], is: |a, b, c| (a - b * c, 1), events: &[] },
    Made { ways: &["A taxi costs {a} euros plus {b} euros per km. What do {c} km cost?", "WHO pays {a} euros a month and {b} euros for each film. PRO sees {c} films. What does PRO pay this month?"],
        from: [(7, 15), (2, 6), (3, 9)], is: |a, b, c| (a + b * c, 1), events: &[] },
    Made { ways: &["Of {a}0 pupils {b}0% are girls. {c} girls are ill. How many girls are there today?", "There are {a}0 pupils. {b}0% of them are girls. {c} girls are ill. How many girls are there today?"],
        from: [(4, 9), (3, 6), (1, 6)], is: |a, b, c| (a * b - c, 1), events: &[] },
    Made { ways: &["A cook earns {a} euros an hour and {b} euros bonus. What does he get for {c} hours?", "WHO earns {a} euros an hour and {b} euros bonus. How much does PRO get for {c} hours?"],
        from: [(11, 19), (20, 50), (4, 9)], is: |a, b, c| (a * c + b, 1), events: &[] },
    Made { ways: &["A bridge can carry {a}000 kg. {b} cars of {c}00 kg are on it. How much more can it carry?", "A van can carry {a}000 kg. {b} boxes of {c}00 kg are loaded. How much more can it carry?"],
        from: [(7, 9), (2, 5), (5, 9)], is: |a, b, c| (a * 1000 - b * c * 100, 1), events: &[] },
    Made { ways: &["{a} men need {b} days for a wall. How long do {c} men need?", "{a} workers dig a trench in {b} days. How long do {c} workers need?"],
        from: [(3, 9), (4, 9), (2, 9)], is: |a, b, c| (a * b, c), events: &[] },
    Made { ways: &["A crate has {a} GOODS, of which {b} are bad. WHO throws the bad GOODS away and eats {c} good ones. How many GOODS are left?", "A crate has {a} GOODS. {b} of them are bad. WHO throws the bad GOODS away. PRO eats {c} good ones. How many GOODS are left?"],
        from: [(40, 60), (2, 9), (3, 9)], is: |a, b, c| (a - b - c, 1), events: &[] },
    Made { ways: &["WHO reads {a} pages on Monday, {b} pages more on Tuesday and {c} pages on Wednesday. How many pages in all?", "WHO reads {a} pages on Monday. On Tuesday PRO reads {b} pages more. On Wednesday PRO reads {c} pages. How many pages does PRO read in all?"],
        from: [(20, 40), (3, 9), (11, 19)], is: |a, b, c| (2 * a + b + c, 1), events: &[] },
    Made { ways: &["A bus starts with {a} people. At each stop {b} people get on. How many people are on the bus after {c} stops?", "At each stop {b} people get on a bus. There were {a} people on the bus. How many people are on the bus after {c} stops?"],
        from: [(7, 20), (2, 6), (3, 9)], is: |a, b, c| (a + b * c, 1), events: &[] },
    Made { ways: &["A garden is {a} m long and {b} m narrower. What is its area?"], from: [(20, 30), (2, 9), (1, 1)], is: |a, b, _| (a * (a - b), 1), events: &[] },
    Made { ways: &["Two boxes weigh {a} kg together. One is {b} kg heavier. How much does the lighter one weigh?"], from: [(21, 40), (2, 9), (1, 1)], is: |a, b, _| (a - b, 2), events: &[] },
    Made { ways: &["A train leaves at {a}:00 and arrives 55 minutes later. It stops for {c} minutes on the way. How long does it drive?", "A coach leaves at {a}:00 and arrives at {a}:55. It stops for {c} minutes on the way. How long does it drive?"], from: [(13, 18), (1, 1), (7, 20)], is: |_, _, c| (55 - c, 1), events: &[] },
];
struct Chance(u64);
impl Chance {
    fn below(&mut self, n: usize) -> usize { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((self.0 >> 33) as usize) % n }
}
fn answer(s: &str) -> Option<String> {
    match read(s) { Outcome::Answer(r) => Some(r.found.as_ref().unwrap().text.join(" and ")), _ => None }
}
/// "1 1/3 days", "1,140 pages", "25.50 euros" as a fraction
fn value(s: &str) -> Option<(i64, i64)> {
    let mut v = (0, 1);
    let mut n = 0;
    for w in s.replace(',', "").split(' ') {
        let (a, b) = if let Some((a, b)) = w.split_once('/') { (a.parse::<i64>().ok()?, b.parse::<i64>().ok()?) } else if let Some((a, b)) = w.split_once('.') { let k = 10i64.pow(b.len() as u32); (a.parse::<i64>().ok()? * k + b.parse::<i64>().ok()?, k) } else if let Ok(a) = w.parse() { (a, 1) } else { break };
        v = (v.0 * b + a * v.1, v.1 * b);
        n += 1;
    }
    (n > 0).then_some(v)
}
fn sentences(s: &str) -> Vec<String> {
    let mut v: Vec<String> = s.split_inclusive(['.', '?']).map(|x| x.trim().to_string()).collect();
    v.retain(|x| !x.is_empty());
    v
}
#[test]
fn formulas() {
    let mut r = Chance(20260);
    let (mut n, mut right, mut bad, mut open, mut cut) = (0, 0, vec![], vec![], 0);
    for m in MADE { for way in m.ways { for _ in 0..3 {
        let [a, b, c] = m.from.map(|(x, y)| x + r.below((y - x + 1) as usize) as i64);
        let (who, pro) = [("Ann", "she"), ("Ben", "he"), ("Nora", "she"), ("Paul", "he"), ("Leo", "he"), ("Mia", "she")][r.below(6)];
        let pick = [("apples", "cup"), ("plums", "lamp"), ("nuts", "shirt"), ("cakes", "ball")];
        let (goods, cup) = (pick[r.below(4)].0, pick[r.below(4)].1);
        let made = way.replace("WHO", who).replace("PRO", pro).replace("GOODS", goods).replace("CUP", cup).replace("{a}", &a.to_string()).replace("{b}", &b.to_string()).replace("{c}", &c.to_string());
        // "she" begins a sentence
        let made: String = sentences(&made).iter().map(|s| s[..1].to_uppercase() + &s[1..]).collect::<Vec<_>>().join(" ");
        n += 1;
        let (p, q) = (m.is)(a, b, c);
        let got = answer(&made);
        match got.as_deref().map(value) {
            None => open.push(made.clone()),
            Some(Some((x, y))) if x * q == p * y => right += 1,
            _ => bad.push(format!("{made}\n   {p}/{q}, got {got:?}")),
        }
        let Some(got) = got else { continue };
        let all = sentences(&made);
        for k in 0..all.len() - 1 {
            let mut less = all.clone();
            less.remove(k);
            cut += 1;
            if answer(&less.join(" ")).as_ref() == Some(&got) { bad.push(format!("without a sentence still {got}: {}", less.join(" "))) }
            if m.events.contains(&k) {
                let mut twice = all.clone();
                twice.insert(k, all[k].clone());
                if answer(&twice.join(" ")).as_ref() == Some(&got) { bad.push(format!("told twice still {got}: {}", twice.join(" "))) }
            }
        }
    } } }
    assert!(bad.is_empty(), "{} of {n}:\n{}", bad.len(), bad.join("\n"));
    assert!(n >= 60 && right * 10 >= n * 9 && cut > 80, "{right} of {n} answered, {cut} cut; open:\n{}", open.join("\n"));
}
