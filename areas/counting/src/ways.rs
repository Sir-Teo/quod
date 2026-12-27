//! In how many ways: orders, choices, codes, sharing. Everything is counted with whole numbers of any size. What a question
//! leaves open, whether the order counts and whether something may be taken twice, is said, or both numbers are given.
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Int;

pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn text(t: String) -> Expr {
    Expr::str(t)
}
pub fn rule(k: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(k), v])
}
pub fn int(n: i64) -> Int {
    Int::from(n)
}
/// The whole number in this place, from `lo` to `hi`.
pub fn whole(cx: &mut Cx, e: &Expr, lo: i64, hi: i64, what: &'static str) -> R<i64> {
    match e.as_i64() {
        Some(n) if (lo..=hi).contains(&n) => Ok(n),
        _ => cx.refuse(No::Input, say!("{what}: a whole number from {lo} to {hi} is needed here", what, lo, hi)),
    }
}
pub fn wholes(e: &Expr) -> Option<Vec<i64>> {
    if !e.is_list() { return None }
    (0..e.len()).map(|k| e.at(k)?.as_i64()).collect()
}
/// "a, b and c"
pub fn joined(v: &[String]) -> String {
    match v { [] => String::new(), [a] => a.clone(), [a @ .., b] => format!("{} and {b}", a.join(", ")) }
}
pub fn numbers(v: &[i64]) -> String {
    joined(&v.iter().map(i64::to_string).collect::<Vec<_>>())
}
pub fn read_sizes(t: &str) -> Option<Expr> {
    let t = t.replace(" and ", ",");
    let v: Vec<i64> = t.split(',').map(str::trim).filter(|w| !w.is_empty()).map(|w| crate::read::number(w)).collect::<Option<_>>()?;
    (v.len() > 1).then(|| Expr::ints(v))
}
pub fn said_sizes(e: &Expr) -> String {
    numbers(&wholes(e).unwrap_or_default())
}
/// n (n - 1) ... with k factors: 0 if there are not enough.
pub fn falling(n: i64, k: i64) -> Int {
    (0..k).fold(Int::ONE, |p, j| if j > n { Int::ZERO } else { &p * &int(n - j) })
}
pub fn choose(n: i64, k: i64) -> Int {
    if k < 0 || k > n { return Int::ZERO }
    (0..k.min(n - k)).fold(Int::ONE, |p, j| &(&p * &int(n - j)) / &int(j + 1))
}
pub fn factorial(n: i64) -> Int {
    Int::factorial(n.max(0) as u64)
}
/// In how many ways n different things make k heaps, none of them empty.
pub fn stirling(n: i64, k: i64) -> Int {
    let mut row = vec![Int::ONE];
    for _ in 0..n {
        row = (0..=row.len().min(k as usize)).map(|j| {
            let stay = row.get(j).map_or(Int::ZERO, |x| x * &int(j as i64));
            if j == 0 { stay } else { &stay + &row[j - 1] }
        }).collect();
    }
    row.get(k as usize).cloned().unwrap_or(Int::ZERO)
}
/// The number with a note how large it is, once it is longer than anybody reads.
pub fn told(cx: &mut Cx, n: Int) -> R {
    let digits = n.to_string();
    if digits.len() > 15 {
        cx.note(say!("That is about {a}.{b} times 10 to the power of {e}, a number with {d} digits", a = &digits[..1], b = &digits[1..3], e = digits.len() - 1, d = digits.len()));
    }
    done(Expr::int(n))
}
/// "8 x 7 x 6", or with dots where nobody would read them all.
fn product(n: i64, k: i64) -> String {
    let x = |j: i64| (n - j).to_string();
    if k == 0 { "1".into() } else if k < 8 { (0..k).map(x).collect::<Vec<_>>().join(" × ") } else { format!("{} × {} × {} × ... × {}", x(0), x(1), x(2), x(k - 1)) }
}
const MOST: i64 = 5000;
const MANY: &str = "How many things there are";
const TAKEN: &str = "How many are taken";

// ---------- orders ----------
pub fn all_orders(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, MOST, MANY)?;
    cx.spend(n as u64 * 50)?;
    let v = factorial(n);
    cx.step("EveryPlaceInTurn", text(format!("{n}! = {}", product(n, n))), Expr::int(v.clone()));
    cx.note("The things can be told apart, and every order counts as one way");
    told(cx, v)
}
pub fn some_orders(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (whole(cx, &a[0], 0, 1_000_000, MANY)?, whole(cx, &a[1], 0, MOST, TAKEN)?);
    cx.spend(k as u64 * 50)?;
    let v = falling(n, k);
    cx.step("EveryPlaceInTurn", text(product(n, k.min(n + 1))), Expr::int(v.clone()));
    if k > n { cx.note(say!("There are only {n}, so {k} different ones cannot be taken", n, k)) } else if k > 1 { cx.note(say!("The order counts, and nothing is taken twice. If the order does not matter there are {c}", c = Expr::int(choose(n, k)))) }
    told(cx, v)
}
pub fn round_table(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, MOST, "How many people there are")?;
    cx.spend(n as u64 * 50)?;
    let v = factorial(n - 1);
    cx.step("FixOne", text(format!("({n} - 1)! = {}", product(n - 1, n - 1))), Expr::int(v.clone()));
    if n > 1 { cx.note(say!("Whoever turns the whole round gets the same way. If the seats are numbered, so that turning matters, there are {n}! = {all}", n, all = Expr::int(factorial(n)))) }
    if n > 2 { cx.note(say!("As beads on a ring that can be turned over, where the mirror image is the same too, there are {h}", h = Expr::int(&v / &int(2)))) }
    told(cx, v)
}
/// The letters with how often each is there, in the order in which they come.
fn letters(t: &str) -> Vec<(char, i64)> {
    let mut v: Vec<(char, i64)> = vec![];
    for c in t.chars().flat_map(char::to_uppercase) { match v.iter_mut().find(|p| p.0 == c) { Some(p) => p.1 += 1, None => v.push((c, 1)) } }
    v
}
pub fn is_letters(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| (1..=200).contains(&t.chars().count()) && t.chars().all(char::is_alphanumeric) && t.contains(char::is_alphabetic))
}
pub fn word(t: &str) -> Option<Expr> {
    Some(Expr::str(t.trim().trim_matches('"'))).filter(is_letters)
}
pub fn letter_orders(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let v = letters(t);
    let n: i64 = v.iter().map(|p| p.1).sum();
    let twice: Vec<&(char, i64)> = v.iter().filter(|p| p.1 > 1).collect();
    let r = v.iter().fold(factorial(n), |r, p| &r / &factorial(p.1));
    cx.step("EveryPlaceInTurn", text(format!("{n}!")), Expr::int(factorial(n)));
    if !twice.is_empty() {
        cx.step("AlikeOnes", text(format!("{n}! / ({})", twice.iter().map(|p| format!("{}!", p.1)).collect::<Vec<_>>().join(" × "))), Expr::int(r.clone()));
        cx.note(say!("Alike are {l}. Swapping them changes nothing", l = joined(&twice.iter().map(|p| format!("{} times {}", p.1, p.0)).collect::<Vec<_>>())));
    }
    cx.note("Every order of the letters counts, also those that are no words");
    told(cx, r)
}
/// "3 red and 2 blue balls": alike in school books, although nobody said it.
pub fn alike_orders(cx: &mut Cx, a: &[Expr]) -> R {
    let v = wholes(&a[0]).unwrap_or_default();
    let n: i64 = v.iter().sum();
    if !(1..=MOST).contains(&n) { return cx.refuse(No::Input, say!("There are from 1 to {m} things here", m = MOST)) }
    cx.spend(n as u64 * 100)?;
    let r = v.iter().fold(factorial(n), |r, p| &r / &factorial(*p));
    cx.step("AlikeOnes", text(format!("{n}! / ({})", v.iter().map(|p| format!("{p}!")).collect::<Vec<_>>().join(" × "))), Expr::int(r.clone()));
    cx.note("The question does not say whether things of one colour can be told apart. School books mean that they are alike");
    done(Expr::list(vec![rule("those of one colour are alike", Expr::int(r)), rule("all can be told apart", Expr::int(factorial(n)))]))
}
/// `k` of `n` stand side by side, in any order among themselves.
pub fn together(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, MOST, MANY)?;
    let k = whole(cx, &a[1], 1, n, "How many stand together")?;
    cx.spend(n as u64 * 100)?;
    let (outer, inner) = (factorial(n - k + 1), factorial(k));
    let v = &outer * &inner;
    cx.step("OneBlock", text(format!("{}!", n - k + 1)), Expr::int(outer));
    cx.step("InsideTheBlock", text(format!("{k}!")), Expr::int(inner));
    cx.step("MultiplyChoices", text(format!("{}! × {k}!", n - k + 1)), Expr::int(v.clone()));
    let all = factorial(n);
    if k > 1 { cx.note(say!("Without this wish there are {n}! = {all}, so in {rest} of them they are not all side by side", n, all = Expr::int(all.clone()), rest = Expr::int(&all - &v))) }
    told(cx, v)
}
/// No two of the `k` stand side by side.
pub fn apart(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, MOST, MANY)?;
    let k = whole(cx, &a[1], 1, n, "How many stand apart")?;
    cx.spend(n as u64 * 100)?;
    let (others, gaps) = (factorial(n - k), falling(n - k + 1, k));
    let v = &others * &gaps;
    cx.step("OthersFirst", text(format!("{}!", n - k)), Expr::int(others));
    cx.step("IntoTheGaps", text(format!("{} gaps for {k}: {}", n - k + 1, product(n - k + 1, k.min(n - k + 2)))), Expr::int(gaps));
    cx.step("MultiplyChoices", text("both together".into()), Expr::int(v.clone()));
    if v.is_zero() { cx.note(say!("Beside the {m} others there are only {g} gaps, too few for {k}", m = n - k, g = n - k + 1, k)) }
    if k > 2 { cx.note("No two of them may be neighbours, which is more than that they are not all in one block") }
    told(cx, v)
}
/// "They must not sit together" can mean two things as soon as there are three of them.
pub fn not_together(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, MOST, MANY)?;
    let k = whole(cx, &a[1], 2, n, "How many do not want to be together")?;
    cx.spend(n as u64 * 100)?;
    let two = &factorial(n - k) * &falling(n - k + 1, k);
    let block = &factorial(n) - &(&factorial(n - k + 1) * &factorial(k));
    if two == block { return told(cx, two) }
    cx.note(say!("Not together can mean that no two of the {k} are neighbours, or only that the {k} are not all in one block. Both numbers are given", k));
    done(Expr::list(vec![rule("no two of them side by side", Expr::int(two)), rule("not all of them in one block", Expr::int(block))]))
}
/// Several groups in a row, each of them in one block.
pub fn blocks(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = wholes(&a[0]).filter(|v| !v.is_empty() && v.iter().all(|n| *n > 0) && v.iter().sum::<i64>() <= MOST) else { return cx.refuse(No::Input, "Groups are written as a list of their sizes, {3, 2}") };
    let g = v.len() as i64;
    let r = v.iter().fold(factorial(g), |r, n| &r * &factorial(*n));
    cx.step("OneBlock", text(format!("{g}!")), Expr::int(factorial(g)));
    cx.step("InsideTheBlock", text(v.iter().map(|n| format!("{n}!")).collect::<Vec<_>>().join(" × ")), Expr::int(&r / &factorial(g)));
    cx.step("MultiplyChoices", text("both together".into()), Expr::int(r.clone()));
    told(cx, r)
}
/// Two groups in a row by turns.
pub fn alternating(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, n) = (whole(cx, &a[0], 0, MOST, "How many are in the first group")?, whole(cx, &a[1], 0, MOST, "How many are in the second group")?);
    cx.spend((m + n) as u64 * 50)?;
    if (m - n).abs() > 1 {
        cx.note("By turns is possible only if one group has at most one more than the other");
        return done(Expr::from(0));
    }
    let two = if m == n && m > 0 { 2 } else { 1 };
    let v = &(&factorial(m) * &factorial(n)) * &int(two);
    cx.step("MultiplyChoices", text(format!("{}{m}! × {n}!", if two == 2 { "2 × " } else { "" })), Expr::int(v.clone()));
    cx.note(if two == 2 { "Either group can begin, which makes twice as many" } else { "The larger group has to begin and end" });
    told(cx, v)
}
/// Orders in which nothing stays in its place. The two nearest numbers before give the next one.
pub fn moved(n: i64) -> Int {
    let (mut a, mut b) = (Int::ONE, Int::ZERO);
    for k in 1..n.max(1) { let c = &(&a + &b) * &int(k); a = b; b = c }
    if n == 0 { a } else { b }
}
pub fn nobodys_own(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, MOST, "How many there are")?;
    cx.spend(n as u64 * 100)?;
    let v = moved(n);
    if n > 1 {
        cx.step("NextFromTwo", text(format!("({n} - 1) × ({} + {})", Expr::int(moved(n - 1)), Expr::int(moved(n - 2)))), Expr::int(v.clone()));
        let share = &(&v * &int(1000)) / &factorial(n);
        cx.note(say!("Of all {n}! = {all} orders that is {p} %. For many people the share comes close to 1/e, 36.8 %", n, all = Expr::int(factorial(n)), p = format!("{}.{}", &share / &int(10), &share % &int(10))));
    }
    told(cx, v)
}

// ---------- choices ----------
pub fn choices(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (whole(cx, &a[0], 0, 1_000_000, MANY)?, whole(cx, &a[1], 0, 1_000_000, TAKEN)?);
    let m = k.min(n - k).max(0);
    if m > MOST { return cx.refuse(No::Unsupported, "This number has too many digits to be written down here") }
    cx.spend(m as u64 * 100)?;
    let v = choose(n, k);
    if k > n { cx.note(say!("There are only {n}, so {k} different ones cannot be taken", n, k)) } else if k > 0 {
        let p = falling(n, k.min(MOST));
        if k <= 60 {
            cx.step("EveryPlaceInTurn", text(product(n, k)), Expr::int(p.clone()));
            cx.step("OrderIgnored", text(format!("({}) / {k}!", product(n, k))), Expr::int(v.clone()));
        }
        if k > 1 && k <= 60 { cx.note(say!("The order does not matter, and nothing is taken twice. If the order counts there are {p}", p = Expr::int(p))) } else { cx.note("The order does not matter, and nothing is taken twice") }
    }
    told(cx, v)
}
/// The same thing may be taken again, the order does not matter.
pub fn with_repeats(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (whole(cx, &a[0], 1, 1_000_000, "How many sorts there are")?, whole(cx, &a[1], 0, MOST, TAKEN)?);
    cx.spend(k as u64 * 100)?;
    let v = choose(n + k - 1, k);
    cx.step("Dividers", text(format!("C({n} + {k} - 1, {k}) = C({}, {k})", n + k - 1)), Expr::int(v.clone()));
    cx.note(say!("The same one may be taken again, and the order does not matter. With all different there are {c}", c = Expr::int(choose(n, k))));
    told(cx, v)
}
/// Whether the same may be taken again was not said.
pub fn scoops(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (whole(cx, &a[0], 1, 1_000_000, "How many sorts there are")?, whole(cx, &a[1], 0, MOST, TAKEN)?);
    cx.spend(k as u64 * 200)?;
    cx.note("The question does not say whether the same one may be taken again. The order does not matter in either case");
    done(Expr::list(vec![rule("all different", Expr::int(choose(n, k))), rule("the same one may be taken again", Expr::int(choose(n + k - 1, k)))]))
}
pub fn subsets(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 100_000, MANY)?;
    let v = Int::from(2i64).pow(n as u64);
    cx.step("MultiplyChoices", text(format!("in or out for each: 2^{n}")), Expr::int(v.clone()));
    cx.note("The one with nothing in it and the one with everything are counted too");
    told(cx, v)
}
/// `{{2, 5}, {3, 6}}`: 2 of 5 and 3 of 6.
pub fn pairs(e: &Expr) -> Option<Vec<[i64; 2]>> {
    if !e.is_list() || e.is_empty() { return None }
    (0..e.len()).map(|k| wholes(&e.at(k)?).and_then(|p| p.try_into().ok()).filter(|p: &[i64; 2]| p.iter().all(|n| (0..=20_000).contains(n)))).collect()
}
pub fn is_pairs(e: &Expr) -> bool {
    pairs(e).is_some()
}
pub fn said_pairs(e: &Expr) -> String {
    joined(&pairs(e).unwrap_or_default().iter().map(|p| format!("{} out of {}", p[0], p[1])).collect::<Vec<_>>())
}
/// "2 out of 5 and 3 out of 6", "3 places of 26 signs".
pub fn read_pairs(t: &str) -> Option<Expr> {
    t.replace(" and ", ",").split(',').map(|p| {
        let v: Vec<i64> = p.split_whitespace().filter(|w| !matches!(*w, "out" | "of" | "place" | "places" | "signs")).map(crate::read::number).collect::<Option<_>>()?;
        (v.len() == 2).then(|| Expr::ints(v))
    }).collect::<Option<Vec<_>>>().map(Expr::list)
}
pub fn said_places(e: &Expr) -> String {
    joined(&pairs(e).unwrap_or_default().iter().map(|p| format!("{} {} of {} signs", p[0], if p[0] == 1 { "place" } else { "places" }, p[1])).collect::<Vec<_>>())
}
pub fn from_groups(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = pairs(&a[0]) else { return cx.refuse(No::Input, "Write how many are taken of how many for each group: {{2, 5}, {3, 6}}") };
    cx.spend(v.iter().map(|p| p[1] as u64 * 100).sum())?;
    let each: Vec<Int> = v.iter().map(|p| choose(p[1], p[0])).collect();
    let r = each.iter().fold(Int::ONE, |r, x| &r * x);
    for (p, x) in v.iter().zip(&each) { cx.step("EachGroup", text(format!("C({}, {})", p[1], p[0])), Expr::int(x.clone())) }
    cx.step("MultiplyChoices", text(each.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" × ")), Expr::int(r.clone()));
    cx.note("The order inside a group does not matter");
    told(cx, r)
}
/// So many from two groups, with a condition on how many come from the first.
pub fn with_condition(cx: &mut Cx, a: &[Expr]) -> R {
    let size = whole(cx, &a[0], 0, 2000, TAKEN)?;
    let (first, second) = (whole(cx, &a[1], 0, 2000, "How many are in the first group")?, whole(cx, &a[2], 0, 2000, "How many are in the second group")?);
    let Some([lo, hi]) = wholes(&a[3]).and_then(|v| <[i64; 2]>::try_from(v).ok()).filter(|r| 0 <= r[0] && r[0] <= r[1]) else { return cx.refuse(No::Input, "The condition is written as from how many to how many of the first group: {1, 3}") };
    cx.spend(size as u64 * 2000)?;
    let all: Vec<i64> = (lo..=hi.min(size).min(first)).filter(|j| size - j <= second).collect();
    let v = all.iter().fold(Int::ZERO, |s, j| &s + &(&choose(first, *j) * &choose(second, size - j)));
    for j in all.iter().take(12) { cx.step("EachCase", text(format!("{j} of the first group: C({first}, {j}) × C({second}, {})", size - j)), Expr::int(&choose(first, *j) * &choose(second, size - j))) }
    if all.len() > 1 { cx.step("AddCases", text(format!("the {} cases together", all.len())), Expr::int(v.clone())) }
    cx.note(say!("Without the condition there are {all}", all = Expr::int(choose(first + second, size))));
    told(cx, v)
}
/// One of each sort: shirts, trousers, hats.
pub fn one_of_each(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = wholes(&a[0]).filter(|v| !v.is_empty() && v.iter().all(|n| *n >= 0)) else { return cx.refuse(No::Input, "Write how many there are of each sort: {3, 4, 2}") };
    let r = v.iter().fold(Int::ONE, |r, n| &r * &int(*n));
    cx.step("MultiplyChoices", text(v.iter().map(i64::to_string).collect::<Vec<_>>().join(" × ")), Expr::int(r.clone()));
    cx.note("One of each sort is taken");
    told(cx, r)
}
/// People into groups that have no names. `sizes` are those of the groups.
fn split(sizes: &[i64]) -> (Int, Int) {
    let named = sizes.iter().fold(factorial(sizes.iter().sum()), |r, s| &r / &factorial(*s));
    let mut same = std::collections::BTreeMap::new();
    for s in sizes { *same.entry(*s).or_insert(0) += 1 }
    let r = same.values().fold(named.clone(), |r, k| &r / &factorial(*k));
    (r, named)
}
pub fn teams(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = wholes(&a[0]).filter(|v| v.len() > 1 && v.iter().all(|n| *n > 0) && v.iter().sum::<i64>() <= 2000) else { return cx.refuse(No::Input, "Write the sizes of at least two teams, together at most 2000 people: {5, 5}") };
    let n: i64 = v.iter().sum();
    cx.spend(n as u64 * 200)?;
    let (r, named) = split(&v);
    cx.step("AlikeOnes", text(format!("{n}! / ({})", v.iter().map(|s| format!("{s}!")).collect::<Vec<_>>().join(" × "))), Expr::int(named.clone()));
    if r != named {
        cx.step("NoNames", text("teams of the same size can be swapped".into()), Expr::int(r.clone()));
        cx.note(say!("The teams have no names, so it only matters who is with whom. If they are told apart, as home and guests, there are {named}", named = Expr::int(named)));
    }
    told(cx, r)
}
/// So many equal teams, or as many as come out of the size.
pub fn equal_teams(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, g) = (whole(cx, &a[0], 2, 2000, "How many people there are")?, whole(cx, &a[1], 2, 2000, "How many teams there are")?);
    if n % g != 0 {
        return cx.refuse(No::Input, say!("{n} people do not make {g} teams of the same size. Say how large each team is, as in: split 7 people into teams of 3 and 4", n, g));
    }
    cx.note(say!("All teams have the same size, {s}. With teams of any size, each with somebody in it, there are {any}", s = n / g, any = Expr::int(stirling(n.min(400), g))));
    if n > 400 { return cx.refuse(No::Unsupported, "At most 400 people, please") }
    teams(cx, &[Expr::ints(vec![n / g; g as usize])])
}

// ---------- codes and numbers ----------
/// `{{3, 26}, {3, 10}}`: three places with 26 signs each and three with 10.
pub fn codes(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = pairs(&a[0]).filter(|v| v.iter().map(|p| p[0]).sum::<i64>() <= 2000) else { return cx.refuse(No::Input, "Write how many places there are, up to 2000 together, and how many signs each can show: {{3, 26}, {3, 10}}") };
    let again = !a[1].is_sym("False");
    let count = |again: bool| v.iter().fold(Int::ONE, |r, p| &r * &if again { int(p[1]).pow(p[0] as u64) } else { falling(p[1], p[0]) });
    let r = count(again);
    cx.step(if again { "MultiplyChoices" } else { "EveryPlaceInTurn" }, text(v.iter().map(|p| if again { format!("{}^{}", p[1], p[0]) } else { product(p[1], p[0].min(p[1] + 1)) }).collect::<Vec<_>>().join(" × ")), Expr::int(r.clone()));
    cx.note(if again { say!("The order counts, and the same sign may come again. With all different there are {o}", o = Expr::int(count(false))) } else { say!("The order counts, and no sign comes twice. If they may there are {o}", o = Expr::int(count(true))) });
    if !again && v.len() > 1 { cx.note("The parts are counted by themselves: a letter and a digit are never the same sign") }
    told(cx, r)
}
/// Numbers with so many digits made of some digits, with a rest when divided. The digits are put in from the left; what counts
/// is which are used up and the rest so far.
pub fn digit_numbers(set: &[i64], n: usize, again: bool, by: i64, rest: i64) -> Int {
    let mut now: std::collections::HashMap<(u16, i64), Int> = [((0, 0), Int::ONE)].into();
    for k in 0..n {
        let mut next = std::collections::HashMap::new();
        for ((used, r), ways) in &now {
            for d in set {
                if k == 0 && *d == 0 && n > 1 || !again && used >> d & 1 == 1 { continue }
                let key = (if again { 0 } else { used | 1 << d }, (r * 10 + d) % by);
                let e = next.entry(key).or_insert(Int::ZERO);
                *e = &*e + ways;
            }
        }
        now = next;
    }
    now.iter().filter(|(k, _)| k.1 == rest).fold(Int::ZERO, |s, (_, w)| &s + w)
}
pub fn is_repeat(e: &Expr) -> bool {
    e.is_sym("True") || e.is_sym("False") || e.is_sym("Automatic")
}
/// What a number has to be: `{2, 0}` even, `{2, 1}` odd, `{5, 0}` divisible by 5.
pub fn is_rest(e: &Expr) -> bool {
    e.is_sym("None") || wholes(e).is_some_and(|v| matches!(v[..], [m, r] if (1..=1000).contains(&m) && (0..m).contains(&r)))
}
pub fn read_rest(t: &str) -> Option<Expr> {
    match t { "even" => Some(Expr::ints(vec![2, 0])), "odd" => Some(Expr::ints(vec![2, 1])), _ => Some(Expr::ints(vec![crate::read::number(t.strip_prefix("divisible by ")?)?, 0])).filter(is_rest) }
}
pub fn said_rest(e: &Expr) -> String {
    match wholes(e).as_deref() { Some([2, 0]) => "even".into(), Some([2, 1]) => "odd".into(), Some([m, 0]) => format!("divisible by {m}"), Some([m, r]) => format!("{r} more than a multiple of {m}"), _ => "of any sort".into() }
}
pub fn numbers_of_digits(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, 100, "How many digits the number has")?;
    let all: Vec<i64> = (0..10).collect();
    let set = if a[1].is_sym("All") { all.clone() } else {
        match wholes(&a[1]).filter(|v| !v.is_empty() && v.iter().all(|d| (0..10).contains(d))) { Some(v) => v, None => return cx.refuse(No::Input, "The digits are a list of numbers from 0 to 9: {1, 2, 3}") }
    };
    let mut once = set.clone();
    once.sort_unstable();
    once.dedup();
    if once.len() != set.len() { return cx.refuse(No::Input, "A digit stands twice in the list. Here every digit is given once; whether it may be used again is a question of its own") }
    let (by, rest) = wholes(&a[3]).map_or((1, 0), |v| (v[0], v[1]));
    cx.spend(n as u64 * 1024 * by as u64 * 20)?;
    let count = |again: bool| digit_numbers(&set, n as usize, again, by, rest);
    if set.contains(&0) && n > 1 { cx.note("A number does not begin with 0. In a code or a PIN it may") }
    match a[2].is_sym("Automatic") {
        // All ten digits: nobody expects them to be used once only unless it is said
        true if set.len() < 10 => {
            cx.note("The question does not say whether a digit may be used again");
            done(Expr::list(vec![rule("digits may be used again", Expr::int(count(true))), rule("every digit at most once", Expr::int(count(false)))]))
        }
        _ => {
            let again = !a[2].is_sym("False");
            let r = count(again);
            if by == 1 {
                let (first, len) = (set.iter().filter(|d| **d != 0 || n == 1).count() as i64, set.len() as i64);
                let way = if again { format!("{first} × {len}^{}", n - 1) } else { std::iter::once(first).chain((1..n).map(|j| (len - j).max(0))).map(|x| x.to_string()).collect::<Vec<_>>().join(" × ") };
                cx.step("EveryPlaceInTurn", text(way), Expr::int(r.clone()));
            }
            cx.note(say!("{how} there are {o}", how = if again { "With all digits different" } else { "If a digit may be used again" }, o = Expr::int(count(!again))));
            told(cx, r)
        }
    }
}

// ---------- pairs, sharing, being sure ----------
pub fn handshakes(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 1_000_000_000, "How many people there are")?;
    let v = choose(n, 2);
    cx.step("EveryPairOnce", text(format!("{n} × {} / 2", (n - 1).max(0))), Expr::int(v.clone()));
    cx.note("Everybody meets everybody else exactly once");
    told(cx, v)
}
/// So many handshakes: how many people were there?
pub fn handshake_people(cx: &mut Cx, a: &[Expr]) -> R {
    let h = whole(cx, &a[0], 1, 1_000_000_000_000, "How many handshakes there are")?;
    let mut n = (2.0 * h as f64).sqrt() as i64;
    while n * (n - 1) / 2 < h { n += 1 }
    while (n - 1) * (n - 2) / 2 >= h { n -= 1 }
    if n * (n - 1) / 2 != h {
        return cx.refuse(No::Undefined, say!("If everybody shakes hands with everybody else, {a} people make {x} handshakes and {n} people make {y}. {h} is not possible", a = n - 1, x = (n - 1) * (n - 2) / 2, n, y = n * (n - 1) / 2, h));
    }
    cx.step("EveryPairOnce", text(format!("{n} × {} / 2", n - 1)), Expr::from(h));
    cx.note("Everybody shook hands with everybody else once");
    done(Expr::from(n))
}
/// n things that are all alike, among k people, each of whom gets at least so many.
pub fn share_alike(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (whole(cx, &a[0], 0, 1_000_000, MANY)?, whole(cx, &a[1], 1, MOST, "How many get something")?);
    let least = whole(cx, &a[2], 0, 1_000_000, "How many everybody gets at least")?;
    cx.spend(k as u64 * 100)?;
    let left = n - least * k;
    let f = |left: i64| if left < 0 { Int::ZERO } else { choose(left + k - 1, k - 1) };
    let v = f(left);
    if least > 0 { cx.step("GiveFirst", text(format!("{n} - {k} × {least}")), Expr::from(left)) }
    if left >= 0 { cx.step("Dividers", text(format!("C({left} + {k} - 1, {k} - 1) = C({}, {})", left + k - 1, k - 1)), Expr::int(v.clone())) } else { cx.note("There are not enough for everybody to get so many") }
    cx.note(if least == 0 { say!("The things are all alike, so only how many everybody gets counts. If everybody gets at least one there are {o}", o = Expr::int(f(n - k))) } else { say!("The things are all alike. If somebody may get nothing there are {o}", o = Expr::int(f(n))) });
    told(cx, v)
}
/// n different things among k people. With `True` everybody gets something.
pub fn share_different(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (whole(cx, &a[0], 0, 2000, MANY)?, whole(cx, &a[1], 1, 2000, "How many get something")?);
    let each = a[2].is_sym("True");
    cx.spend((n * k.min(n)) as u64 * 20)?;
    let (free, onto) = (int(k).pow(n as u64), &stirling(n, k) * &factorial(k));
    if each {
        cx.step("HeapsFirst", text(format!("{n} things into {k} heaps, none empty")), Expr::int(stirling(n, k)));
        cx.step("MultiplyChoices", text(format!("each heap to somebody: × {k}!")), Expr::int(onto.clone()));
    } else { cx.step("MultiplyChoices", text(format!("{k} choices for each thing: {k}^{n}")), Expr::int(free.clone())) }
    cx.note(if each { say!("The things are all different. If somebody may get nothing there are {o}", o = Expr::int(free.clone())) } else { say!("The things are all different. If everybody has to get something there are {o}", o = Expr::int(onto.clone())) });
    told(cx, if each { onto } else { free })
}
/// Whether the things are alike was not said.
pub fn share_either(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (whole(cx, &a[0], 0, 2000, MANY)?, whole(cx, &a[1], 1, 2000, "How many get something")?);
    let each = a[2].is_sym("True");
    cx.spend((n * k.min(n)) as u64 * 20)?;
    cx.note(if each { "Everybody gets at least one. The question does not say whether the things are all alike" } else { "Somebody may get nothing. The question does not say whether the things are all alike" });
    let (alike, other) = if each { (if n < k { Int::ZERO } else { choose(n - 1, k - 1) }, &stirling(n, k) * &factorial(k)) } else { (choose(n + k - 1, k - 1), int(k).pow(n as u64)) };
    done(Expr::list(vec![rule("the things are all alike", Expr::int(alike)), rule("the things are all different", Expr::int(other))]))
}
/// How many have to be drawn blindly until so many of one colour are certain.
pub fn to_be_sure(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, k) = (whole(cx, &a[0], 1, 1_000_000, "How many colours there are")?, whole(cx, &a[1], 1, 1_000_000, "How many of one colour are wanted")?);
    cx.step("WorstLuck", text(format!("{c} × ({k} - 1)")), Expr::from(c * (k - 1)));
    cx.step("OneMore", text(format!("{c} × ({k} - 1) + 1")), Expr::from(c * (k - 1) + 1));
    cx.note(say!("With the worst luck the first {m} are {j} of every colour, and the next one completes the set. There have to be enough of each colour", m = c * (k - 1), j = k - 1));
    done(Expr::from(c * (k - 1) + 1))
}
/// Beads on a ring in k colours: what turning makes the same counts once. The counting is by what each turn leaves as it is.
pub fn ring(n: i64, k: i64, flip: bool) -> Int {
    let gcd = |mut a: i64, mut b: i64| { while b > 0 { (a, b) = (b, a % b) } a };
    let turns = (0..n).fold(Int::ZERO, |s, r| &s + &int(k).pow(gcd(n, r).max(1) as u64));
    if !flip { return &turns / &int(n) }
    // The mirrors of an odd ring go through one bead, half of those of an even one through two and the others through none
    let mirrors = if n % 2 == 1 { &int(n) * &int(k).pow((n as u64).div_ceil(2)) } else { &int(n / 2) * &(&int(k).pow(n as u64 / 2) + &int(k).pow(n as u64 / 2 + 1)) };
    &(&turns + &mirrors) / &int(2 * n)
}
pub fn beads(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (whole(cx, &a[0], 1, 1000, "How many beads there are")?, whole(cx, &a[1], 1, 1_000_000, "How many colours there are")?);
    cx.spend((n * n) as u64 * 20)?;
    let flip = a[2].is_sym("True");
    let v = ring(n, k, flip);
    cx.step("WhatStaysTheSame", text(format!("all {k}^{n} rows, joined to rings by {} moves", if flip { 2 * n } else { n })), Expr::int(v.clone()));
    cx.note(if flip { say!("What can be turned or turned over into each other counts once. If it may only be turned there are {o}. Not every colour has to be used", o = Expr::int(ring(n, k, false))) } else { say!("What can be turned into each other counts once. If the ring can be turned over as well there are {o}. Not every colour has to be used", o = Expr::int(ring(n, k, true))) });
    told(cx, v)
}
