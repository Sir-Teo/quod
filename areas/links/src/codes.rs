//! Codes that find errors and repair them: parity, Hamming, check sums, cyclic codes, Reed and Solomon, convolution, and
//! sparse parity checks. Bits are written in the order in which they are sent, the first one in front.
use crate::level::{fig, findings, grid, num, row, rule, s};
use quod_area::{draw::Picture, fold, say, Cx, No, Out, R};
use quod_expr::Expr;

type Bits = Vec<u8>;
fn shown(b: &[u8]) -> String {
    b.iter().map(|b| if *b == 1 { '1' } else { '0' }).collect()
}
fn bits(t: &str) -> Option<Bits> {
    let t: String = t.chars().filter(|c| !matches!(c, ' ' | '_' | ',')).collect();
    let t = t.strip_prefix("0b").unwrap_or(&t);
    if t.is_empty() || t.len() > 4096 { None } else { t.bytes().map(|b| match b { b'0' => Some(0), b'1' => Some(1), _ => None }).collect() }
}
pub fn read_bits(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let t = ["the bits ", "bits ", "the word ", "word ", "the message ", "message ", "data ", "the data ", "received ", "the "].iter().find_map(|w| low.strip_prefix(w)).unwrap_or(&low);
    bits(t.trim_matches('"')).map(|b| s(shown(&b)))
}
pub fn is_bits(e: &Expr) -> bool {
    e.as_str().and_then(bits).is_some()
}
fn word(cx: &Cx, e: &Expr) -> R<Bits> {
    match e.as_str().and_then(bits) { Some(b) => Ok(b), None => cx.refuse(No::Input, "This needs bits, such as \"1011\"") }
}
fn odd(b: impl IntoIterator<Item = u8>) -> u8 {
    b.into_iter().fold(0, |s, b| s ^ b)
}
fn list(v: &[usize]) -> String {
    v.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")
}

// ---------- parity ----------
pub fn parity(cx: &mut Cx, a: &[Expr]) -> R {
    let b = word(cx, &a[0])?;
    let ones = b.iter().filter(|b| **b == 1).count();
    let even = odd(b.iter().copied());
    let p = match a[1].as_str() { Some("even") => even, Some("odd") => even ^ 1, _ => return cx.refuse(No::Input, "Parity is \"even\" or \"odd\"") };
    let kind = a[1].as_str().unwrap_or("even");
    findings("ParityBit", a, format!("The bit for {kind} parity is {p}: {} has {ones} ones", shown(&b)), vec![rule("Parity bit", Expr::from(p as i64)), row("With the bit behind it", format!("{}{p}", shown(&b))), row(&format!("For {} parity", if kind == "even" { "odd" } else { "even" }), (p ^ 1).to_string()), row("What it finds", "one wrong bit, or any odd number of them, but not where")])
}

// ---------- Hamming ----------
/// "hamming(7,4)", "(15,11) hamming code", "hamming 8 4": the length and how much of it is data
pub fn read_hamming(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    if t == "secded" { return Some(Expr::list(vec![Expr::from(8i64), Expr::from(4i64)])) }
    let r = t.replacen("hamming", "", 1);
    if r == t { return None }
    let r = r.replace("code", "").replace(['(', ')', ',', '/', '-', '_'], " ");
    let v: Vec<i64> = r.split_whitespace().map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let e = Expr::list(v.into_iter().map(Expr::from).collect());
    is_hamming(&e).then_some(e)
}
/// "hamming(7,4) 1011", "hamming 7,4 of 1011", and nothing else
pub fn hamming_alone(t: &str) -> Option<Expr> {
    let (name, b) = t.trim().rsplit_once([' ', ':'])?;
    Some(Expr::call("HammingEncode", vec![read_bits(b)?, read_hamming(name.trim_end().trim_end_matches(" of").trim_end_matches(" for"))?]))
}
/// How many check bits stand among `n`, and whether one more counts them all.
fn shape(e: &Expr) -> Option<(usize, usize, bool)> {
    let [n, k] = e.args() else { return None };
    let (n, k) = (usize::try_from(n.as_i64()?).ok()?, usize::try_from(k.as_i64()?).ok()?);
    let r = n.checked_sub(k)?;
    if k == 0 || n > 1100 || r < 2 || r > 12 { return None }
    // Just enough checks for every place, or one more for the overall parity. The last check has to count more than itself:
    // (8,4) is (7,4) with one bit more
    let enough = |n: usize, r: usize| 1 << r > n && 1 << (r - 1) < n;
    if enough(n, r) { Some((n, k, false)) } else if r > 2 && enough(n - 1, r - 1) { Some((n, k, true)) } else { None }
}
pub fn is_hamming(e: &Expr) -> bool {
    e.is_list() && shape(e).is_some()
}
pub fn said_hamming(e: &Expr) -> String {
    shape(e).map_or_else(|| e.to_string(), |(n, k, _)| format!("Hamming({n},{k})"))
}
/// The code for this many bits of data: the shortest.
fn fitting(k: usize) -> (usize, usize, bool) {
    let r = (2..).find(|r| (1usize << r) > k + r).unwrap_or(2);
    (k + r, k, false)
}
fn code(cx: &Cx, a: &[Expr], long: usize, whole: bool) -> R<(usize, usize, bool)> {
    let c = match a.get(1) {
        Some(e) => shape(e),
        None if whole => (1..=long).find_map(|k| Some(fitting(k)).filter(|c| c.0 == long)),
        None => Some(fitting(long)),
    };
    let Some(c) = c else { return cx.refuse(No::Input, if whole { "No Hamming code has this length. Name the code, such as Hamming(7,4)" } else { "This is no Hamming code. Usual ones are (7,4), (8,4), (15,11), (31,26) and (12,8)" }) };
    let wanted = if whole { c.0 } else { c.1 };
    if long == 0 || long % wanted != 0 { return cx.refuse(No::Input, say!("Hamming({n},{k}) {does} {wanted} bits at a time, and these are {long}", n = c.0, k = c.1, does = if whole { "repairs" } else { "takes" }, wanted, long)) }
    Ok(c)
}
/// Places 1, 2, 4, 8 hold the checks; the data fill the others in their order.
fn hamming(d: &[u8], (n, _, more): (usize, usize, bool)) -> Bits {
    let m = n - more as usize;
    let mut d = d.iter();
    let mut w: Bits = (1..=m).map(|k| if k.is_power_of_two() { 0 } else { d.next().copied().unwrap_or(0) }).collect();
    for p in (0..).map(|k| 1usize << k).take_while(|p| *p <= m) { w[p - 1] = odd((1..=m).filter(|k| k & p != 0).map(|k| w[k - 1])) }
    if more { w.push(odd(w.iter().copied())) }
    w
}
fn covers(p: usize, m: usize) -> Vec<usize> {
    (1..=m).filter(|k| k & p != 0).collect()
}
const ORDER: &str = "The first bit is place 1. The checks stand at the places 1, 2, 4, 8 and so on, the data between them in their order, with even parity. Some books put the data first and the checks behind them, or count from the right: the same code in another order";
pub fn encode(cx: &mut Cx, a: &[Expr]) -> R {
    let d = word(cx, &a[0])?;
    let c = code(cx, a, d.len(), false)?;
    let m = c.0 - c.2 as usize;
    let out: Vec<Bits> = d.chunks(c.1).map(|d| hamming(d, c)).collect();
    let sent = out.iter().map(|w| shown(w)).collect::<Vec<_>>().join(" ");
    cx.note(ORDER);
    let mut more = vec![row("Sent", sent.clone())];
    if let [w] = &out[..] {
        for p in (0..).map(|k| 1usize << k).take_while(|p| *p <= m) {
            let over: Vec<usize> = covers(p, m).into_iter().filter(|k| *k != p).collect();
            more.push(row(&format!("Check at place {p}"), format!("{}, so that the places {p}, {} have an even number of ones", w[p - 1], list(&over))));
        }
        if c.2 { more.push(row(&format!("Last place, {}", c.0), format!("{}, so that the whole word has an even number of ones", w[m]))) }
        let checks: Bits = (0..).map(|k| 1usize << k).take_while(|p| *p <= m).map(|p| w[p - 1]).chain(w[m..].iter().copied()).collect();
        more.push(row("With the data first", format!("{} {}", shown(&d), shown(&checks))));
    } else {
        cx.note(say!("The data are cut into {k} pieces of {n} bits", k = out.len(), n = c.1));
    }
    more.push(row("Repairs", if c.2 { "one wrong bit in each word, and finds two" } else { "one wrong bit in each word" }));
    findings("HammingEncode", a, format!("{} becomes {sent} with Hamming({},{})", shown(&d), c.0, c.1), more)
}
struct Repair { word: Bits, at: Option<usize>, lost: bool, failed: Vec<usize> }
fn repair(w: &[u8], (n, _, more): (usize, usize, bool)) -> Repair {
    let m = n - more as usize;
    let failed: Vec<usize> = (0..).map(|k| 1usize << k).take_while(|p| *p <= m).filter(|p| odd(covers(*p, m).into_iter().map(|k| w[k - 1])) == 1).collect();
    let at: usize = failed.iter().sum();
    let whole = more && odd(w.iter().copied()) == 1;
    let mut r = Repair { word: w.to_vec(), at: None, lost: false, failed };
    // Two wrong bits leave the whole word even while some checks fail
    if at > m || more && at > 0 && !whole { r.lost = true } else if at > 0 { r.at = Some(at) } else if whole { r.at = Some(n) }
    if let Some(at) = r.at { r.word[at - 1] ^= 1 }
    r
}
fn data(w: &[u8], (n, _, more): (usize, usize, bool)) -> Bits {
    (1..=n - more as usize).filter(|k| !k.is_power_of_two()).map(|k| w[k - 1]).collect()
}
pub fn decode(cx: &mut Cx, a: &[Expr]) -> R {
    let w = word(cx, &a[0])?;
    let c = code(cx, a, w.len(), true)?;
    let all: Vec<Repair> = w.chunks(c.0).map(|w| repair(w, c)).collect();
    cx.note(ORDER);
    if !c.2 { cx.note("The code tells one wrong bit from none. Two wrong bits look like one at another place, and are then repaired wrongly") }
    if all.iter().any(|r| r.lost) { return findings("HammingDecode", a, "At least two bits are wrong, which this code finds and cannot repair".into(), vec![rule("Repaired", Expr::bool(false)), row("Checks that fail", all.iter().map(|r| list(&r.failed)).collect::<Vec<_>>().join("; "))]) }
    let d: String = all.iter().map(|r| shown(&data(&r.word, c))).collect::<Vec<_>>().join(" ");
    let fixed: String = all.iter().map(|r| shown(&r.word)).collect::<Vec<_>>().join(" ");
    let wrong: Vec<usize> = all.iter().enumerate().filter_map(|(k, r)| Some(k * c.0 + r.at?)).collect();
    let mut more = vec![row("Data", d.clone()), row("Repaired word", fixed), row("Code", format!("Hamming({},{})", c.0, c.1)), row("Wrong place", if wrong.is_empty() { "none".into() } else { list(&wrong) })];
    if let [r] = &all[..] {
        let m = c.0 - c.2 as usize;
        for p in (0..).map(|k| 1usize << k).take_while(|p| *p <= m) { more.push(row(&format!("Places {}", list(&covers(p, m))), if r.failed.contains(&p) { "an odd number of ones: fails" } else { "an even number of ones" })) }
        if !r.failed.is_empty() { more.push(row("The failing checks add up to", format!("{} = {}", r.failed.iter().map(usize::to_string).collect::<Vec<_>>().join(" + "), r.failed.iter().sum::<usize>()))) }
    }
    findings("HammingDecode", a, match &wrong[..] { [] => format!("No error is found, and the data are {d}"), [k] => format!("The bit at place {k} is wrong. Repaired, the data are {d}"), v => format!("The bits at the places {} are wrong. Repaired, the data are {d}", list(v)) }, more)
}
pub fn hamming_table(cx: &mut Cx, a: &[Expr]) -> R {
    let d = word(cx, &a[0])?;
    let c = code(cx, a, d.len(), false)?;
    if d.len() != c.1 || c.0 > 32 { return cx.refuse(No::Unsupported, "The table shows one word of up to 32 places") }
    let (w, m) = (hamming(&d, c), c.0 - c.2 as usize);
    let mut rows = vec![["place".to_string()].into_iter().chain((1..=c.0).map(|k| k.to_string())).collect::<Vec<_>>()];
    let mut n = 0;
    rows.push(["holds".to_string()].into_iter().chain((1..=c.0).map(|k| if k > m { "all".into() } else if k.is_power_of_two() { format!("p{k}") } else { n += 1; format!("d{n}") })).collect());
    rows.push(["bit".to_string()].into_iter().chain(w.iter().map(u8::to_string)).collect());
    for p in (0..).map(|k| 1usize << k).take_while(|p| *p <= m) { rows.push([format!("p{p} counts")].into_iter().chain((1..=c.0).map(|k| if k <= m && k & p != 0 { w[k - 1].to_string() } else { "\u{b7}".into() })).collect()) }
    cx.note("Each line of checks has an even number of ones. Its places are those whose number, written in binary, has a 1 where the number of the check has one");
    grid(rows)
}

// ---------- how strong a code is ----------
/// Length, data and distance of a code by its name.
fn strength(e: &Expr) -> Option<(String, usize, usize, usize)> {
    let [name, n, k, d] = e.args() else { return None };
    let v: Vec<usize> = [n, k, d].iter().map(|x| x.as_i64().and_then(|x| usize::try_from(x).ok())).collect::<Option<_>>()?;
    let name = name.as_str()?;
    (v[1] > 0 && v[1] <= v[0] && v[2] > 0 && v[2] <= v[0] - v[1] + 1 && v[0] <= 1 << 20).then(|| (name.into(), v[0], v[1], v[2]))
}
pub fn read_code(t: &str) -> Option<Expr> {
    let whole = fold(t.trim());
    let t = whole.replace("reed-solomon", "rs").replace("reed solomon", "rs");
    let t = t.trim_start_matches("the ").trim_start_matches("a ").trim_end_matches(" code").replace(" code", "");
    let v: Vec<i64> = t.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let name: String = t.chars().filter(|c| c.is_alphabetic()).collect();
    let make = |name: &str, n: i64, k: i64, d: i64| Some(Expr::list(vec![s(name), n.into(), k.into(), d.into()])).filter(is_code);
    match (name.as_str(), &v[..]) {
        ("hamming", [n, k]) => { let (_, _, more) = shape(&Expr::list(vec![(*n).into(), (*k).into()]))?; make("Hamming", *n, *k, if more { 4 } else { 3 }) }
        ("rs", [n, k]) if n > k => make("Reed-Solomon", *n, *k, n - k + 1),
        ("golay", [23, 12] | []) => make("Golay", 23, 12, 7),
        ("golay", [24, 12]) => make("Golay", 24, 12, 8),
        ("repetition", [n]) | ("timesrepetition", [n]) | ("repetition", [n, 1]) => make("Repetition", *n, 1, *n),
        ("parity", [n, k]) if *n == k + 1 => make("Parity", *n, *k, 2),
        ("" | "linear" | "block" | "linearblock", [n, k, d]) if whole.contains("code") || whole.contains('(') => make("", *n, *k, *d),
        _ => None,
    }
}
/// "Hamming(7,4)" and nothing else. Three numbers alone are a sum, and no code.
pub fn code_alone(t: &str) -> Option<Expr> {
    let low = fold(t);
    let named = low.contains("rs(") || low.contains("secded") || low.contains("golay") && low.contains("code") || ["hamming", "reed"].iter().any(|w| low.contains(w)) && low.contains(|c: char| c.is_ascii_digit());
    named.then(|| read_code(t))?.map(|c| Expr::call("CodeStrength", vec![c]))
}
pub fn is_code(e: &Expr) -> bool {
    e.is_list() && strength(e).is_some()
}
pub fn said_code(e: &Expr) -> String {
    strength(e).map_or_else(|| e.to_string(), |(name, n, k, d)| if name.is_empty() { format!("({n},{k}) with distance {d}") } else { format!("{name}({n},{k})") })
}
fn known(cx: &Cx, e: &Expr) -> R<(String, usize, usize, usize)> {
    match strength(e) { Some(c) => Ok(c), None => cx.refuse(No::Input, "This is no code: it needs a length n, k bits of data with k up to n, and a distance of at most n - k + 1") }
}
pub fn ability(cx: &mut Cx, a: &[Expr]) -> R {
    let (name, n, k, d) = known(cx, &a[0])?;
    let unit = if name == "Reed-Solomon" { "symbols" } else { "bits" };
    let t = (d - 1) / 2;
    if unit == "symbols" { cx.note("A symbol is often a byte. All wrong bits inside one symbol count as one error, so bursts of errors do little harm") }
    findings("CodeStrength", a, format!("{} repairs up to {t} wrong {} in each word of {n}, or finds up to {}", said_code(&a[0]), if t == 1 { unit.trim_end_matches('s') } else { unit }, d - 1), vec![rule("Repairs", Expr::from(t as i64)), rule("Finds, if nothing is repaired", Expr::from(d as i64 - 1)), rule("Fills in, if the places are known", Expr::from(d as i64 - 1)), rule("Smallest distance of two words", Expr::from(d as i64)), row("Rate", format!("{k}/{n} = {}", fig(k as f64 / n as f64))), row("Added", format!("{} {unit}, {} % of the data", n - k, fig(100.0 * (n - k) as f64 / k as f64)))])
}
/// The chance that a word has more errors than its code repairs.
pub fn word_error(cx: &mut Cx, a: &[Expr]) -> R {
    let ((_, n, _, d), p) = (known(cx, &a[0])?, num(cx, &a[1])?);
    if !(0.0..=1.0).contains(&p) { return cx.refuse(No::Input, "A rate of errors lies from 0 to 1") }
    let t = (d - 1) / 2;
    cx.spend(200 * n as u64)?;
    let one = |k: usize| if p == 0.0 || p == 1.0 { ((k == 0) == (p == 0.0) && (p == 0.0 || k == n)) as u8 as f64 } else { (quod_area::tails::ln_choose(n as f64, k as f64) + k as f64 * p.ln() + (n - k) as f64 * (-p).ln_1p()).exp() };
    // Added from the small end, so that a rare failure keeps its digits
    let q: f64 = (t + 1..=n).rev().map(one).sum();
    let bare = -(n as f64 * (-p).ln_1p()).exp_m1();
    let small = |x: f64| if x > 0.0 && x < 0.001 { quod_expr::powers(&format!("{x:.3e}").replacen('e', "*^", 1)) } else { fig(x) };
    cx.note("Each place goes wrong by itself, with the same chance. Errors in bursts need the places mixed up first (interleaving)");
    findings("WordErrorRate", a, format!("A word is lost with the chance {}. Without the code one of its {n} places would be wrong with the chance {}", small(q), small(bare)), vec![row("Words that cannot be repaired", small(q)), row("Words with an error on the way", small(bare)), rule("Errors that are repaired", Expr::from(t as i64))])
}
pub fn distance(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<&str> = a[0].args().iter().filter_map(Expr::as_str).collect();
    if v.len() < 2 || v.len() != a[0].len() || v.iter().any(|w| w.is_empty() || w.chars().count() != v[0].chars().count()) { return cx.refuse(No::Input, "This needs at least two words of the same length, such as {\"000\", \"111\"}") }
    cx.spend((v.len() * v.len() * v[0].len()) as u64)?;
    let mut best = (usize::MAX, "", "");
    for (k, x) in v.iter().enumerate() { for y in &v[k + 1..] { let d = x.chars().zip(y.chars()).filter(|(a, b)| a != b).count(); if d < best.0 { best = (d, x, y) } } }
    let d = best.0;
    findings("CodeDistance", a, format!("The smallest distance is {d}, between {} and {}", best.1, best.2), vec![rule("Distance", Expr::from(d as i64)), rule("Errors that can be repaired", Expr::from((d.max(1) as i64 - 1) / 2)), rule("Errors that are found", Expr::from(d.max(1) as i64 - 1))])
}

// ---------- cyclic codes ----------
/// "1011", or "x^3 + x + 1"
pub fn read_generator(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let t = ["the ", "generator ", "polynomial ", "generator polynomial ", "divisor ", "g(x) = ", "g(x)="].iter().fold(low.as_str(), |t, w| t.strip_prefix(w).unwrap_or(t));
    if let Some(b) = bits(t) { return Some(s(shown(&b))).filter(is_generator) }
    let mut v = vec![0u8; 65];
    let t = t.replace(' ', "").replace('\u{b2}', "^2").replace('\u{b3}', "^3").replace("**", "^");
    for w in t.split('+') {
        let k = match w { "1" => 0, "x" => 1, w => w.strip_prefix("x^")?.parse::<usize>().ok().filter(|k| *k < 65)? };
        v[k] ^= 1;
    }
    let top = v.iter().rposition(|b| *b == 1)?;
    v.truncate(top + 1);
    v.reverse();
    Some(s(shown(&v))).filter(is_generator)
}
pub fn is_generator(e: &Expr) -> bool {
    e.as_str().and_then(bits).is_some_and(|b| (2..=65).contains(&b.len()) && b[0] == 1 && b[b.len() - 1] == 1)
}
/// Long division without carries: each line is what is left before the divisor is taken away once more.
fn divide(w: &[u8], g: &[u8]) -> (Bits, Vec<(usize, Bits)>) {
    let (mut r, mut lines) = (w.to_vec(), vec![]);
    for k in 0..(w.len() + 1).saturating_sub(g.len()) {
        if r[k] == 1 {
            lines.push((k, r.clone()));
            for (j, b) in g.iter().enumerate() { r[k + j] ^= b }
        }
    }
    let cut = r.len().saturating_sub(g.len() - 1);
    (r.split_off(cut), lines)
}
fn generator(cx: &Cx, e: &Expr) -> R<Bits> {
    match e.as_str().and_then(bits).filter(|_| is_generator(e)) { Some(g) => Ok(g), None => cx.refuse(No::Input, "The divisor is 2 to 65 bits that begin and end with 1, such as \"1011\" for x^3 + x + 1") }
}
fn polynomial(g: &[u8]) -> String {
    let n = g.len() - 1;
    g.iter().enumerate().filter(|b| *b.1 == 1).map(|(k, _)| match n - k { 0 => "1".into(), 1 => "x".into(), p => format!("x^{p}") }).collect::<Vec<_>>().join(" + ")
}
pub fn cyclic(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, g) = (word(cx, &a[0])?, generator(cx, &a[1])?);
    cx.spend((w.len() * g.len()) as u64)?;
    let mut long = w.clone();
    long.resize(w.len() + g.len() - 1, 0);
    let r = shown(&divide(&long, &g).0);
    cx.note("The plain division of the bits as they stand, first bit first. Named check sums such as CRC-16 of a file also begin with a value of their own and may turn the bits around: CrcOf works those out");
    findings("CrcRemainder", a, format!("The check bits are {r}, and {}{r} is sent", shown(&w)), vec![row("Check bits", r.clone()), row("Sent", format!("{}{r}", shown(&w))), row("Divided by", format!("{} = {}", shown(&g), polynomial(&g)))])
}
pub fn cyclic_check(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, g) = (word(cx, &a[0])?, generator(cx, &a[1])?);
    if w.len() < g.len() { return cx.refuse(No::Input, "The word is shorter than the divisor: it needs the data with its check bits behind them") }
    cx.spend((w.len() * g.len()) as u64)?;
    let r = divide(&w, &g).0;
    let fine = r.iter().all(|b| *b == 0);
    findings("CrcCheck", a, if fine { "The remainder is 0, so no error is found".into() } else { format!("The remainder is {} and not 0, so at least one bit is wrong", shown(&r)) }, vec![rule("Fits", Expr::bool(fine)), row("Remainder", shown(&r)), row("Divided by", format!("{} = {}", shown(&g), polynomial(&g)))])
}
pub fn cyclic_working(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, g) = (word(cx, &a[0])?, generator(cx, &a[1])?);
    if w.len() > 40 { return cx.refuse(No::Unsupported, "The division is written out for up to 40 bits") }
    let n = g.len() - 1;
    let mut long = w.clone();
    long.resize(w.len() + n, 0);
    let (r, lines) = divide(&long, &g);
    let mut rows = vec![];
    // Figures of the same width, so that the divisor stands below the bits it is taken from
    let gap = |k: usize| "\u{2007}".repeat(k);
    for (k, line) in &lines { rows.push(vec![format!("{}{}", gap(*k), shown(&line[*k..])), if *k == lines[0].0 { "the bits and as many noughts as there are check bits".into() } else { "what is left".to_string() }]); rows.push(vec![format!("{}{}{}", gap(*k), shown(&g), gap(long.len() - k - g.len())), "the divisor below the first 1".into()]) }
    rows.push(vec![format!("{}{}", gap(w.len()), shown(&r)), "the remainder: the check bits".into()]);
    grid(rows)
}
/// Name, how it is typed, width, polynomial, the value it begins with, whether the bits are turned around, and what is
/// turned at the end.
struct Crc { name: &'static str, typed: &'static str, width: u32, poly: u64, start: u64, turned: bool, end: u64, from: &'static str }
const CRCS: [Crc; 7] = [
    Crc { name: "CRC-8", typed: "crc-8|crc8|crc 8", width: 8, poly: 0x07, start: 0, turned: false, end: 0, from: "RFC 9639 (FLAC), section 9.1.8" },
    Crc { name: "CRC-16/MODBUS", typed: "crc-16/modbus|modbus|modbus crc|crc-16 modbus|crc16 modbus|crc-16-modbus", width: 16, poly: 0x8005, start: 0xffff, turned: true, end: 0, from: "Modbus" },
    Crc { name: "CRC-16/X.25", typed: "crc-16/x.25|x.25|x25|crc-16 x.25|crc16 x25|ppp|hdlc|fcs-16|crc-16/x-25", width: 16, poly: 0x1021, start: 0xffff, turned: true, end: 0xffff, from: "RFC 1662 (PPP, HDLC)" },
    Crc { name: "CRC-16/CCITT, from FFFF", typed: "crc-16/ccitt-false|ccitt-false|ccitt|crc-ccitt|crc-16-ccitt|crc-16 ccitt|crc16 ccitt|crc ccitt", width: 16, poly: 0x1021, start: 0xffff, turned: false, end: 0, from: "Python, binascii.crc_hqx with the start FFFF" },
    Crc { name: "CRC-16/XMODEM", typed: "crc-16/xmodem|xmodem|crc-16 xmodem|crc16 xmodem|binhex", width: 16, poly: 0x1021, start: 0, turned: false, end: 0, from: "Python, binascii.crc_hqx with the start 0" },
    Crc { name: "CRC-32", typed: "crc-32|crc32|crc 32", width: 32, poly: 0x04c1_1db7, start: 0xffff_ffff, turned: true, end: 0xffff_ffff, from: "RFC 1662; zip and PNG" },
    Crc { name: "CRC-32C", typed: "crc-32c|crc32c|castagnoli", width: 32, poly: 0x1edc_6f41, start: 0xffff_ffff, turned: true, end: 0xffff_ffff, from: "RFC 3720 (iSCSI)" },
];
pub fn read_crc(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    if matches!(t.as_str(), "crc16" | "crc-16" | "crc 16") { return Some(s("CRC-16")) }
    CRCS.iter().find(|c| c.name != "CRC-32" && c.typed.split('|').any(|w| w == t)).map(|c| s(c.name))
}
pub fn is_crc(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t == "CRC-16" || CRCS.iter().any(|c| c.name == t))
}
/// "crc16 of hello", and nothing else
pub fn crc_alone(t: &str) -> Option<Expr> {
    let (name, data) = [" of ", " for ", ": "].iter().find_map(|w| t.split_once(w))?;
    Some(Expr::call("CrcOf", vec![read_crc(name)?, read_octets(data)?]))
}
impl Crc {
    fn of(&self, v: &[u8]) -> u64 {
        let (top, all) = (1u64 << (self.width - 1), (1u64 << self.width) - 1);
        let mut r = self.start;
        for b in v {
            let b = if self.turned { b.reverse_bits() } else { *b };
            r ^= (b as u64) << (self.width - 8);
            for _ in 0..8 { r = if r & top != 0 { r << 1 ^ self.poly } else { r << 1 } & all }
        }
        if self.turned { r = r.reverse_bits() >> (64 - self.width) }
        r ^ self.end
    }
}
/// "01 04 02 FF FF" and "0x0104" are bytes, and anything else a text.
fn octets(t: &str) -> (Vec<u8>, bool) {
    let hex = |t: &str| t.len() % 2 == 0 && !t.is_empty() && t.bytes().all(|b| b.is_ascii_hexdigit());
    let join = |t: &str| t.as_bytes().chunks(2).filter_map(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok()).collect::<Vec<u8>>();
    if let Some(h) = t.strip_prefix("0x").filter(|h| hex(h)) { return (join(h), true) }
    let w: Vec<&str> = t.split([' ', ',']).filter(|w| !w.is_empty()).map(|w| w.strip_prefix("0x").unwrap_or(w)).collect();
    if w.len() > 1 && w.iter().all(|w| (w.len() == 2 || w.len() == 4) && hex(w)) { return (join(&w.concat()), true) }
    (t.as_bytes().to_vec(), false)
}
pub fn read_octets(t: &str) -> Option<Expr> {
    let t = t.trim();
    let plain = t.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or(t);
    (!plain.is_empty() && plain.len() <= 100_000).then(|| s(plain))
}
pub fn read_hex(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches('"');
    octets(t).1.then(|| s(t))
}
pub fn is_hex(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| octets(t).1)
}
fn told(cx: &mut Cx, v: &[u8], hex: bool) {
    cx.note(if hex { say!("Read as {n} bytes in hexadecimal", n = v.len()) } else { say!("Read as a text of {n} bytes (UTF-8). For bytes write them with spaces, such as 01 04 02 FF", n = v.len()) });
}
pub fn named_crc(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(name), Some(t)) = (a[0].as_str().filter(|_| is_crc(&a[0])), a[1].as_str()) else { return cx.refuse(No::Input, "Known are CRC-8, CRC-16 in four forms (MODBUS, X.25, CCITT, XMODEM), CRC-32 and CRC-32C, of a text or of bytes") };
    let (v, hex) = octets(t);
    cx.spend(20 * v.len() as u64)?;
    told(cx, &v, hex);
    let write = |c: &Crc| { let r = c.of(&v); format!("{r:0w$X}", w = c.width as usize / 4) };
    if name == "CRC-16" {
        cx.note("There is no single CRC-16: several differ in the polynomial, in the value they begin with and in the order of the bits. Take the one that your device names");
        let all: Vec<&Crc> = CRCS.iter().filter(|c| c.width == 16).collect();
        return findings("CrcOf", a, format!("CRC-16 has several forms: {}", all.iter().map(|c| format!("{} gives {}", c.name.trim_start_matches("CRC-16/"), write(c))).collect::<Vec<_>>().join("; ")), all.iter().map(|c| row(c.name, write(c))).collect());
    }
    let Some(c) = CRCS.iter().find(|c| c.name == name) else { return cx.refuse(No::Input, "This check sum is not known here") };
    let r = c.of(&v);
    let mut more = vec![row("Check sum", write(c)), row("As a number", r.to_string()), row("Polynomial", format!("{:0w$X}{}", c.poly, if c.turned { ", bits of each byte turned around" } else { "" }, w = c.width as usize / 4)), row("Begins with", format!("{:0w$X}", c.start, w = c.width as usize / 4)), row("Defined in", c.from)];
    if c.width == 8 { cx.note("Several check sums are called CRC-8. This one has the polynomial x^8 + x^2 + x + 1 and begins with 0; some sensors use another polynomial") }
    if name == "CRC-16/MODBUS" { more.insert(1, row("Sent as", format!("{:02X} {:02X}, the low byte first", r & 255, r >> 8))) }
    findings("CrcOf", a, format!("{} is {}", c.name, write(c)), more)
}
fn internet(v: &[u8]) -> u16 {
    let mut n: u64 = v.chunks(2).map(|p| (p[0] as u64) << 8 | p.get(1).copied().unwrap_or(0) as u64).sum();
    while n >> 16 != 0 { n = (n & 0xffff) + (n >> 16) }
    !(n as u16)
}
/// The simple sums that devices use, side by side.
pub fn sums(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = a[0].as_str().filter(|t| !t.is_empty()) else { return cx.refuse(No::Input, "This needs some bytes, such as \"01 04 02 FF\", or a text") };
    let (v, hex) = octets(t);
    told(cx, &v, hex);
    let sum = v.iter().fold(0u8, |s, b| s.wrapping_add(*b));
    findings("ByteChecksums", a, format!("The sum of all bytes is {sum:02X}, their exclusive or {:02X}, and the check sum of the internet protocols {:04X}", odd(v.iter().copied()), internet(&v)), vec![row("Sum of the bytes, last 8 bits", format!("{sum:02X}")), row("The byte that makes the sum 0", format!("{:02X}", sum.wrapping_neg())), row("Exclusive or of the bytes", format!("{:02X}", odd(v.iter().copied()))), row("Internet check sum", format!("{:04X}", internet(&v)))])
}

// ---------- Reed and Solomon ----------
/// The bytes as numbers of a field: 2 is a generator, and x^8 is x^4 + x^3 + x^2 + 1 (0x11D), as in QR codes.
struct Field { exp: Vec<u8>, log: Vec<usize> }
impl Field {
    fn new() -> Field {
        let (mut exp, mut log, mut x) = (vec![0u8; 510], vec![0usize; 256], 1u32);
        for k in 0..255 {
            exp[k] = x as u8;
            exp[k + 255] = x as u8;
            log[x as usize] = k;
            x <<= 1;
            if x > 255 { x ^= 0x11d }
        }
        Field { exp, log }
    }
    fn mul(&self, a: u8, b: u8) -> u8 {
        if a == 0 || b == 0 { 0 } else { self.exp[self.log[a as usize] + self.log[b as usize]] }
    }
    fn div(&self, a: u8, b: u8) -> u8 {
        if a == 0 { 0 } else { self.exp[self.log[a as usize] + 255 - self.log[b as usize]] }
    }
    fn at(&self, p: &[u8], x: u8) -> u8 {
        p.iter().fold(0, |s, c| self.mul(s, x) ^ c)
    }
    fn product(&self, a: &[u8], b: &[u8]) -> Vec<u8> {
        let mut r = vec![0; a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() { for (j, y) in b.iter().enumerate() { r[i + j] ^= self.mul(*x, *y) } }
        r
    }
    /// (x - 1)(x - 2)(x - 4)... with as many factors as there are check bytes
    fn generator(&self, n: usize) -> Vec<u8> {
        (0..n).fold(vec![1], |g, k| self.product(&g, &[1, self.exp[k]]))
    }
}
const FIELD: &str = "Bytes are numbers of the field with 256 elements, with the polynomial 11D and the zeros 1, 2, 4, 8 and so on, as in QR codes. Other systems use another polynomial or begin with another zero, and then the check bytes differ";
fn hexes(v: &[u8]) -> String {
    v.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}
fn checks(cx: &Cx, e: &Expr, long: usize) -> R<usize> {
    match e.as_i64().and_then(|n| usize::try_from(n).ok()).filter(|n| (1..255).contains(n)) {
        Some(n) if long + n <= 255 && long > 0 => Ok(n),
        Some(_) => cx.refuse(No::Input, "Data and check bytes have to be 255 at most together. Longer data are cut into pieces"),
        None => cx.refuse(No::Input, "This needs between 1 and 254 check bytes. Two of them repair one wrong byte"),
    }
}
pub fn rs_encode(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, hex) = octets(a[0].as_str().unwrap_or(""));
    let n = checks(cx, &a[1], v.len())?;
    cx.spend(40 * (v.len() * n) as u64)?;
    let f = Field::new();
    let g = f.generator(n);
    let mut r = v.clone();
    r.resize(v.len() + n, 0);
    for k in 0..v.len() { let c = r[k]; for (j, x) in g.iter().enumerate().skip(1) { r[k + j] ^= f.mul(*x, c) } }
    let tail = hexes(&r[v.len()..]);
    told(cx, &v, hex);
    cx.note(FIELD);
    findings("ReedSolomonEncode", a, format!("The check bytes are {tail}. {}", match n / 2 { 0 => "One alone finds a wrong byte and repairs none".into(), 1 => "They repair one wrong byte".into(), t => format!("They repair up to {t} wrong bytes") }), vec![row("Check bytes", tail.clone()), row("Sent", format!("{} {tail}", hexes(&v))), row("Generator polynomial", hexes(&g)), rule("Repairs", Expr::from(n as i64 / 2))])
}
pub fn rs_decode(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(mut v) = a[0].as_str().map(octets).filter(|o| o.1).map(|o| o.0) else { return cx.refuse(No::Input, "This needs the received bytes in hexadecimal, the check bytes behind the data, such as 48 65 6C") };
    let n = match a[1].as_i64() { Some(k) if k > 0 && (k as usize) < v.len() => checks(cx, &a[1], v.len() - k as usize)?, _ => return cx.refuse(No::Input, "How many of these bytes are check bytes? Fewer than there are bytes, and at least 1") };
    cx.spend(200 * (v.len() * n) as u64)?;
    let f = Field::new();
    let look = |v: &[u8]| (0..n).map(|k| f.at(v, f.exp[k])).collect::<Vec<u8>>();
    let syndromes = look(&v);
    cx.note(FIELD);
    let long = v.len();
    if syndromes.iter().all(|x| *x == 0) { return findings("ReedSolomonDecode", a, format!("No error is found, and the data are {}", hexes(&v[..long - n])), vec![row("Data", hexes(&v[..long - n])), row("As a text", plain(&v[..long - n])), row("Syndromes", hexes(&syndromes))]) }
    // Berlekamp and Massey: the shortest rule that makes the syndromes from each other, lowest power first
    let (mut c, mut b, mut l, mut m, mut last) = (vec![1u8], vec![1u8], 0usize, 1usize, 1u8);
    for k in 0..n {
        let d = (1..=l).fold(syndromes[k], |d, i| d ^ f.mul(c.get(i).copied().unwrap_or(0), syndromes[k - i]));
        if d == 0 { m += 1; continue }
        let old = c.clone();
        let q = f.div(d, last);
        if c.len() < b.len() + m { c.resize(b.len() + m, 0) }
        for (i, x) in b.iter().enumerate() { c[i + m] ^= f.mul(q, *x) }
        if 2 * l <= k { l = k + 1 - l; b = old; last = d; m = 1 } else { m += 1 }
    }
    let lost = || findings("ReedSolomonDecode", a, format!("More bytes are wrong than the {} that {n} check bytes repair", n / 2), vec![rule("Repaired", Expr::bool(false)), row("Syndromes", hexes(&syndromes))]);
    let zero = |p: &[u8], x: u8| p.iter().rev().fold(0, |s, c| f.mul(s, x) ^ c);
    let places: Vec<usize> = (0..long).filter(|k| zero(&c, f.exp[(255 - (long - 1 - k) % 255) % 255]) == 0).collect();
    if 2 * l > n || places.len() != l { return lost() }
    // Forney: the size of each error, from the syndromes times the rule
    let mut omega = f.product(&syndromes, &c);
    omega.truncate(n);
    let mut sizes = vec![];
    for k in &places {
        let (x, back) = (f.exp[(long - 1 - k) % 255], f.exp[(255 - (long - 1 - k) % 255) % 255]);
        let slope = c.iter().enumerate().filter(|(i, _)| i % 2 == 1).fold(0, |s, (i, q)| s ^ f.mul(*q, f.exp[(f.log[back as usize] * (i - 1)) % 255]));
        if slope == 0 { return lost() }
        let e = f.mul(x, f.div(zero(&omega, back), slope));
        sizes.push(e);
        v[*k] ^= e;
    }
    if look(&v).iter().any(|x| *x != 0) { return lost() }
    let at: Vec<usize> = places.iter().map(|k| k + 1).collect();
    findings("ReedSolomonDecode", a, format!("{} wrong {} repaired, at {} {}", at.len(), if at.len() == 1 { "byte is" } else { "bytes are" }, if at.len() == 1 { "place" } else { "the places" }, list(&at)), vec![row("Data", hexes(&v[..long - n])), row("As a text", plain(&v[..long - n])), row("Wrong places", list(&at)), row("Turned by", hexes(&sizes)), row("Syndromes", hexes(&syndromes)), row("Locator, lowest power first", hexes(&c[..=l]))])
}
fn plain(v: &[u8]) -> String {
    std::str::from_utf8(v).ok().filter(|t| !t.chars().any(char::is_control)).map_or("no readable text".into(), String::from)
}

// ---------- convolution ----------
/// Generators in octal, {7, 5}: each gives one bit out for each bit in, from the last few bits.
fn taps(cx: &Cx, e: &Expr) -> R<(Vec<u32>, usize)> {
    let v = e.args().iter().map(|x| x.as_i64().filter(|x| *x > 0).and_then(|x| u32::from_str_radix(&x.to_string(), 8).ok()).filter(|x| *x < 1 << 9)).collect::<Option<Vec<u32>>>().filter(|v| e.is_list() && (2..=4).contains(&v.len()));
    let Some(v) = v else { return cx.refuse(No::Input, "The generators are two to four numbers in octal, such as {7, 5} or {171, 133}, for up to 9 bits") };
    let k = v.iter().map(|x| 32 - x.leading_zeros()).max().unwrap_or(1) as usize;
    if k < 2 { cx.refuse(No::Input, "A generator that sees only one bit repeats it, and is no convolution") } else { Ok((v, k)) }
}
/// "(7,5)", "7,5", "{171, 133}", "octal 7 5"
pub fn read_taps(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace("octal", " ").replace(['(', ')', '{', '}', '[', ']', ','], " ").replace(" and ", " ");
    let v: Vec<i64> = t.split_whitespace().map(|x| x.parse().ok()).collect::<Option<_>>()?;
    Some(Expr::list(v.into_iter().map(Expr::from).collect())).filter(are_taps)
}
pub fn are_taps(e: &Expr) -> bool {
    e.is_list() && (2..=4).contains(&e.len()) && e.args().iter().all(|x| x.as_i64().is_some_and(|x| (1..=777).contains(&x) && x.to_string().bytes().all(|b| b < b'8')))
}
pub fn said_taps(e: &Expr) -> String {
    format!("({}) in octal", e.args().iter().map(Expr::to_string).collect::<Vec<_>>().join(","))
}
/// The bits out, when `b` comes in with these bits before it, the newest on the left.
fn out(state: u32, b: u8, taps: &[u32], k: usize) -> (u32, Bits) {
    let all = (b as u32) << (k - 1) | state;
    (all >> 1, taps.iter().map(|g| ((all & g).count_ones() & 1) as u8).collect())
}
pub fn convolve(cx: &mut Cx, a: &[Expr]) -> R {
    let d = word(cx, &a[0])?;
    let (g, k) = taps(cx, &a[1])?;
    cx.spend(20 * (d.len() + k) as u64)?;
    let (mut state, mut sent) = (0, vec![]);
    for b in d.iter().copied().chain(std::iter::repeat_n(0, k - 1)) { let (next, o) = out(state, b, &g, k); state = next; sent.push(shown(&o)) }
    cx.note(say!("The encoder begins with noughts, and {n} noughts behind the data bring it back there. The first generator gives the first bit of each group, and its highest bit belongs to the newest bit of the data", n = k - 1));
    let sent = sent.join(" ");
    findings("ConvolutionalEncode", a, format!("{} becomes {sent}", shown(&d)), vec![row("Sent", sent.clone()), row("Generators", g.iter().map(|g| format!("{g:0k$b}")).collect::<Vec<_>>().join(", ")), row("Rate", format!("1/{}, and {} bits more at the end", g.len(), g.len() * (k - 1))), rule("Bits that each output sees", Expr::from(k as i64))])
}
/// For every step and state the fewest wrong bits on a way there, and where it came from.
type Trellis = Vec<Vec<Option<(usize, u32)>>>;
fn trellis(w: &[u8], g: &[u32], k: usize) -> Trellis {
    let states = 1usize << (k - 1);
    let mut t: Trellis = vec![vec![None; states]];
    t[0][0] = Some((0, 0));
    for got in w.chunks(g.len()) {
        let mut next: Vec<Option<(usize, u32)>> = vec![None; states];
        for (st, x) in t[t.len() - 1].iter().enumerate() {
            let Some((cost, _)) = x else { continue };
            for b in [0, 1] {
                let (to, o) = out(st as u32, b, g, k);
                let c = cost + o.iter().zip(got).filter(|(a, b)| a != b).count();
                if next[to as usize].is_none_or(|x| c < x.0) { next[to as usize] = Some((c, st as u32)) }
            }
        }
        t.push(next);
    }
    t
}
fn way(t: &Trellis) -> Option<(usize, Vec<u32>)> {
    let end = t.last()?.first()?.as_ref()?.0;
    let mut at = vec![0u32];
    for step in t[1..].iter().rev() { at.push(step[*at.last()? as usize]?.1) }
    at.reverse();
    Some((end, at))
}
fn received(cx: &mut Cx, a: &[Expr]) -> R<(Bits, Vec<u32>, usize, Trellis, usize, Vec<u32>)> {
    let w = word(cx, &a[0])?;
    let (g, k) = taps(cx, &a[1])?;
    if w.len() % g.len() != 0 || w.len() / g.len() < k { return cx.refuse(No::Input, say!("These generators send {n} bits for each bit and end with {m} noughts, so the received word needs a multiple of {n} bits, {least} at least", n = g.len(), m = k - 1, least = g.len() * k)) }
    cx.spend((w.len() << k) as u64 * 40)?;
    let t = trellis(&w, &g, k);
    let Some((cost, at)) = way(&t) else { return cx.refuse(No::Undefined, "No way through ends with noughts") };
    Ok((w, g, k, t, cost, at))
}
pub fn viterbi(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, g, k, _, cost, at) = received(cx, a)?;
    let got: Bits = at[1..].iter().map(|s| (s >> (k - 2) & 1) as u8).collect();
    let again: Bits = at.windows(2).zip(&got).flat_map(|(s, b)| out(s[0], *b, &g, k).1).collect();
    let wrong: Vec<usize> = w.iter().zip(&again).enumerate().filter(|(_, (a, b))| a != b).map(|(k, _)| k + 1).collect();
    let d = shown(&got[..got.len() - (k - 1)]);
    cx.note(say!("Viterbi: of all words that could have been sent, one with the fewest differences. The word is taken to end with the {n} noughts of the encoder. With more errors than the code bears, the nearest word is a wrong one", n = k - 1));
    findings("ViterbiDecode", a, if cost == 0 { format!("No error is found, and the data are {d}") } else { format!("The data are {d}, with {cost} wrong {} in the word", if cost == 1 { "bit" } else { "bits" }) }, vec![row("Data", d.clone()), rule("Wrong bits", Expr::from(cost as i64)), row("Wrong places", if wrong.is_empty() { "none".into() } else { list(&wrong) }), row("Sent, most likely", again.chunks(g.len()).map(shown).collect::<Vec<_>>().join(" "))])
}
pub fn trellis_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, g, k, t, cost, at) = received(cx, a)?;
    if k > 4 || t.len() > 17 { return cx.refuse(No::Unsupported, "The picture has room for 8 states and 16 steps") }
    let states = 1usize << (k - 1);
    let y = |s: usize| -(s as f64);
    let n = t.len() - 1;
    let mut p = Picture::new([-0.9, n as f64 + 0.4], [y(states - 1) - 0.6, 0.7]).option("stretch", Expr::bool(true));
    for s in 0..states { p = p.text([-0.2, y(s)], format!("{s:0w$b}", w = k - 1), "dim", -1) }
    for (x, step) in t[..n].iter().enumerate() {
        for (s, _) in step.iter().enumerate().filter(|v| v.1.is_some()) {
            for b in [0, 1] { let to = out(s as u32, b, &g, k).0 as usize; p = p.line([[x as f64, y(s)], [x as f64 + 1.0, y(to)]], "tint1", 1.5) }
        }
    }
    p = p.line(at.iter().enumerate().map(|(x, s)| [x as f64, y(*s as usize)]).collect::<Vec<_>>(), "series1", 3.5);
    for (x, step) in t.iter().enumerate() { for (s, v) in step.iter().enumerate() { if let Some((c, _)) = v { p = p.disc([x as f64, y(s)], 0.05, if at[x] as usize == s { "series1" } else { "dim" }).text([x as f64, y(s) + 0.22], c.to_string(), "ink", 0) } } }
    Ok(Out::Done(p.say(say!("The states of the encoder from step to step, with the last bits as their names. The number at each point is the fewest wrong bits on a way there. The thick way has {cost} and wins", cost)).done()))
}

// ---------- sparse parity checks ----------
fn table(e: &Expr) -> Option<Vec<Bits>> {
    let v = e.args().iter().map(|r| r.args().iter().map(|x| x.as_i64().filter(|x| (0..2).contains(x)).map(|x| x as u8)).collect::<Option<Bits>>()).collect::<Option<Vec<_>>>()?;
    (e.is_list() && !v.is_empty() && v.len() <= 200 && !v[0].is_empty() && v[0].len() <= 400 && v.iter().all(|r| r.len() == v[0].len())).then_some(v)
}
pub fn is_matrix(e: &Expr) -> bool {
    table(e).is_some()
}
/// {{1, 1, 0}, {0, 1, 1}}, [[1,1,0],[0,1,1]] or {{110}, {011}}
pub fn read_matrix(t: &str) -> Option<Expr> {
    if !t.contains("{{") && !t.contains("[[") { return None }
    let t: String = t.chars().filter(|c| !matches!(c, ' ' | ',')).map(|c| match c { '[' => '{', ']' => '}', c => c }).collect();
    let rows = t.strip_prefix("{{")?.strip_suffix("}}")?.split("}{").map(|r| Some(Expr::list(bits(r)?.into_iter().map(|b| Expr::from(b as i64)).collect()))).collect::<Option<Vec<_>>>()?;
    Some(Expr::list(rows)).filter(is_matrix)
}
fn matrix(cx: &Cx, e: &Expr) -> R<Vec<Bits>> {
    match table(e) { Some(v) => Ok(v), None => cx.refuse(No::Input, "The checks are rows of 0 and 1, all of the same length: {{1, 1, 1, 1, 0, 0}, {0, 0, 1, 1, 0, 1}, {1, 0, 0, 1, 1, 0}}") }
}
fn failing(h: &[Bits], w: &[u8]) -> Vec<usize> {
    h.iter().enumerate().filter(|(_, r)| odd(r.iter().zip(w).map(|(a, b)| a & b)) == 1).map(|(k, _)| k + 1).collect()
}
fn both(cx: &Cx, a: &[Expr]) -> R<(Bits, Vec<Bits>)> {
    let (w, h) = (word(cx, &a[0])?, matrix(cx, &a[1])?);
    if h[0].len() == w.len() { Ok((w, h)) } else { cx.refuse(No::Input, say!("The checks are for words of {n} bits, and this one has {m}", n = h[0].len(), m = w.len())) }
}
pub fn sparse_check(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, h) = both(cx, a)?;
    let f = failing(&h, &w);
    let s: Bits = (1..=h.len()).map(|k| f.contains(&k) as u8).collect();
    findings("ParityCheckTest", a, if f.is_empty() { format!("{} fulfils all {} checks, so it is a word of the code", shown(&w), h.len()) } else { format!("{} fails {} of {} checks", shown(&w), f.len(), h.len()) }, vec![rule("Word of the code", Expr::bool(f.is_empty())), row("Syndrome", shown(&s)), row("Checks that fail", if f.is_empty() { "none".into() } else { list(&f) })])
}
/// Gallager's simple way: turn the bit that most of the failing checks complain about, and look again.
pub fn flip(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut w, h) = both(cx, a)?;
    cx.spend((60 * w.len() * h.len()) as u64)?;
    let (first, mut steps) = (w.clone(), vec![]);
    for _ in 0..50 {
        let f = failing(&h, &w);
        if f.is_empty() {
            let at: Vec<usize> = first.iter().zip(&w).enumerate().filter(|(_, (a, b))| a != b).map(|(k, _)| k + 1).collect();
            if at.is_empty() { return findings("BitFlipDecode", a, "No error is found: all checks are fulfilled".into(), vec![row("Word", shown(&w))]) }
            cx.note("Turning bits one by one ends in a word of the code, and nothing says that it is the one that was sent. Real decoders weigh how sure each bit is and do much better");
            return findings("BitFlipDecode", a, format!("{} is the word of the code that it ends in, with {} turned", shown(&w), if at.len() == 1 { format!("bit {}", at[0]) } else { format!("the bits {}", list(&at)) }), [row("Word", shown(&w)), row("Turned places", list(&at))].into_iter().chain(steps.iter().enumerate().map(|(k, t): (usize, &String)| row(&format!("Step {}", k + 1), t.clone()))).collect());
        }
        let count = |k: usize| f.iter().filter(|c| h[**c - 1][k] == 1).count();
        // Each complaint weighs against the checks that the bit fulfils
        let score = |k: usize| 2 * count(k) as i64 - h.iter().filter(|r| r[k] == 1).count() as i64;
        let Some(k) = (0..w.len()).rev().max_by_key(|k| score(*k)) else { break };
        let ties = (0..w.len()).filter(|j| score(*j) == score(k)).count();
        steps.push(format!("the checks {} fail; bit {} is in {} of them{}, so it is turned", list(&f), k + 1, count(k), if ties > 1 { ", as others are" } else { "" }));
        w[k] ^= 1;
    }
    findings("BitFlipDecode", a, "Turning bits one by one did not end in a word of the code".into(), vec![rule("Repaired", Expr::bool(false)), row("Checks that fail at first", list(&failing(&h, &first)))])
}
pub fn tanner(cx: &mut Cx, a: &[Expr]) -> R {
    let h = matrix(cx, &a[0])?;
    let (m, n) = (h.len(), h[0].len());
    if m > 16 || n > 24 { return cx.refuse(No::Unsupported, "The picture has room for 24 bits and 16 checks") }
    cx.spend(2000)?;
    let (x, y) = (|k: usize| k as f64 + 0.5, |k: usize| (k as f64 + 0.5) * n as f64 / m as f64);
    let tall = (n as f64 * 0.45).max(2.0);
    let mut p = Picture::new([-0.4, n as f64 + 0.4], [-0.9, tall + 0.9]);
    for (r, row) in h.iter().enumerate() { for (c, _) in row.iter().enumerate().filter(|b| *b.1 == 1) { p = p.line([[x(c), tall], [y(r), 0.0]], "series1", 1.5) } }
    for c in 0..n { p = p.disc([x(c), tall], 0.16, "series1").text([x(c), tall + 0.5], (c + 1).to_string(), "ink", 0) }
    for r in 0..m { let (cx, d) = (y(r), 0.17); p = p.area([[cx - d, -d], [cx + d, -d], [cx + d, d], [cx - d, d]], "series2").text([cx, -0.6], (r + 1).to_string(), "ink", 0) }
    Ok(Out::Done(p.say(say!("The {n} bits above and the {m} checks below; a line says that the check counts the bit. Few lines make a sparse code, which is what LDPC means", n, m)).done()))
}

// ---------- bits on a wire ----------
const LINES: [(&str, &str); 7] = [("NRZ", "nrz|nrz-l|nrzl|non return to zero"), ("NRZI", "nrzi|nrz-i"), ("RZ", "rz|return to zero"), ("AMI", "ami|bipolar|alternate mark inversion"), ("Manchester", "manchester|manchester code|manchester coding|ieee 802.3 manchester"), ("Differential Manchester", "differential manchester"), ("MLT-3", "mlt-3|mlt3")];
pub fn read_line(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_end_matches(" encoding").trim_end_matches(" line code").trim_end_matches(" signal").trim_end_matches(" waveform");
    LINES.iter().find(|l| l.1.split('|').any(|w| w == t)).map(|l| s(l.0))
}
pub fn is_line(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| LINES.iter().any(|l| l.0 == t))
}
/// Two halves of each bit, from -1 to 1.
fn levels(b: &[u8], kind: &str) -> Vec<f64> {
    let (mut v, mut now, mut mark, mut turn) = (vec![], -1.0, 1.0, 0usize);
    for b in b {
        let one = *b == 1;
        let pair = match kind {
            "NRZ" => [if one { 1.0 } else { -1.0 }; 2],
            "NRZI" => { if one { now = -now } [now; 2] }
            "RZ" => [if one { 1.0 } else { -1.0 }, 0.0],
            "AMI" => if one { let x = mark; mark = -mark; [x; 2] } else { [0.0; 2] },
            "Manchester" => if one { [-1.0, 1.0] } else { [1.0, -1.0] },
            // A step in the middle of every bit, and one at its beginning for a 0
            "Differential Manchester" => { if !one { now = -now } let x = now; now = -now; [x, -x] }
            _ => { if one { turn += 1 } [[0.0, 1.0, 0.0, -1.0][turn % 4]; 2] }
        };
        v.extend(pair);
    }
    v
}
pub fn line_code(cx: &mut Cx, a: &[Expr]) -> R {
    let b = word(cx, &a[0])?;
    let Some(kind) = a[1].as_str().filter(|_| is_line(&a[1])) else { return cx.refuse(No::Input, "Known are NRZ, NRZI, RZ, AMI, Manchester, Differential Manchester and MLT-3") };
    if b.len() > 32 { return cx.refuse(No::Unsupported, "The picture has room for 32 bits") }
    cx.spend(2000)?;
    let v = levels(&b, kind);
    let n = b.len() as f64;
    let mut p = Picture::new([-0.35, n + 0.1], [-1.5, 2.0]).option("stretch", Expr::bool(true)).line([[0.0, 0.0], [n, 0.0]], "faint", 1.0);
    for k in 0..=b.len() { p = p.line([[k as f64, -1.3], [k as f64, 1.7]], "faint", 0.8) }
    for (k, b) in b.iter().enumerate() { p = p.text([k as f64 + 0.5, 1.5], b.to_string(), "ink", 0) }
    for (y, t) in [(1.0, "+"), (0.0, "0"), (-1.0, "\u{2212}")] { p = p.text([-0.12, y], t, "dim", -1) }
    p = p.line(v.iter().enumerate().flat_map(|(k, y)| [[k as f64 / 2.0, *y], [(k + 1) as f64 / 2.0, *y]]).collect::<Vec<_>>(), "series1", 3.0);
    match kind {
        "Manchester" => cx.note("As in Ethernet (IEEE 802.3): 1 is a step up in the middle of the bit and 0 a step down. G. E. Thomas and some books have it the other way round"),
        "NRZI" => cx.note("A 1 changes the level and a 0 leaves it, beginning low. USB has it the other way round: there a 0 changes it"),
        "Differential Manchester" => cx.note("A step in the middle of every bit; a step at its beginning means 0 and none means 1, beginning low before the first bit"),
        "AMI" => cx.note("A 0 is no voltage, and the ones are positive and negative in turn, the first one positive"),
        _ => {}
    }
    let heard = v.chunks(2).map(|p| p.iter().map(|x| if *x > 0.0 { '+' } else if *x < 0.0 { '-' } else { '0' }).collect::<String>()).collect::<Vec<_>>().join(" ");
    Ok(Out::Done(p.say(say!("{b} as {kind}. The two halves of each bit are {heard}", b = shown(&b), kind, heard)).done()))
}
