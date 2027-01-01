//! Questions about coins, dice, cards, bags, birthdays, the lottery and medical tests, each put into one experiment.
use crate::exact::*;
use crate::read::*;
use crate::trial::exactly as note;
use quod_area::tables::{Column, Table};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

fn call(f: &str, a: Vec<Expr>) -> Expr {
    Expr::call(f, a)
}
fn n(e: &Expr) -> i64 {
    e.as_i64().unwrap_or(0)
}
fn chance(trial: Expr, event: Expr) -> R {
    Ok(Out::Eval(call("ChanceOf", vec![trial, event])))
}
/// Sides and number of a set of dice, or of one die.
fn set(e: &Expr) -> (i64, i64) {
    match e.args_of("DiceSet") { Some([k, d]) => (n(k), n(d)), _ => (1, 6) }
}
/// `DiceTries[{6}, dice]`: each die is a try that succeeds with these faces.
pub fn dice_tries(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].args_of("AllFaces").is_some() { return cx.refuse(No::Unsupported, "Ask about one number at a time"); }
    let (k, d) = set(&a[1]);
    let v = which(&a[0], d);
    let Some(times) = k.checked_mul(n(&a[2])).filter(|t| *t <= 1_000_000_000) else { return cx.refuse(No::Unsupported, "At most a billion dice can be asked about") };
    if d > 1000 { return cx.refuse(No::Unsupported, "A die with more than 1000 sides is too much"); }
    cx.spend(1)?;
    if let Some(x) = a[0].args_of("Faces").and_then(|f| f.iter().find(|x| n(x) > d)) {
        cx.note(say!("A die with {d} sides has no {x}", d, x = x.clone()));
    }
    Ok(Out::Done(call("Tries", vec![Expr::from(times), Expr::rat(Rat::frac(v.len() as i64, d))])))
}
pub fn face_chance(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, d) = set(&a[1]);
    let v = which(&a[0], d.min(1000));
    if v.len() < 12 && !v.is_empty() {
        cx.note(say!("{k} of the {d} sides count: {all}", k = v.len(), d, all = v.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")));
    }
    chance(call("DiceTries", vec![a[0].clone(), a[1].clone(), a[3].clone()]), a[2].clone())
}
/// `CardDraw[ace, 2]`: that kind of card against all others of the pack.
pub fn card_draw(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([name, k]) = a[0].args_of("CardsOf") else { return Ok(Out::Same) };
    if n(k) == 0 { return cx.refuse(No::Unsupported, "Ask about one kind of card at a time"); }
    if n(&a[1]) > 52 { return cx.refuse(No::Input, "A pack has 52 cards"); }
    cx.spend(1)?;
    Ok(Out::Done(call("BagDraw", vec![list(vec![Expr::call("Rule", vec![name.clone(), k.clone()]), rule("other cards", Expr::from(52 - n(k)))]), a[1].clone(), a[2].clone()])))
}
pub fn card_event(_: &mut Cx, a: &[Expr]) -> R {
    let Some([name, _]) = a[0].args_of("CardsOf") else { return Ok(Out::Same) };
    Ok(Out::Done(list(vec![Expr::call("Rule", vec![name.clone(), a[1].clone()])])))
}
pub fn card_chance(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([name, k]) = a[0].args_of("CardsOf") else { return Ok(Out::Same) };
    cx.note(say!("A pack has 52 cards without jokers, and {k} of them count here: {name}", k = k.clone(), name = name.as_str().unwrap_or("").to_string()));
    if n(&a[2]) == 52 && !a[3].is_sym("True") { return cx.refuse(No::Input, "52 cards are the whole pack, with all four of every rank. Say how many are drawn, as in 2 aces in 5 cards"); }
    // "2 aces" without a number of cards are drawn in as many cards
    let most = match span(&a[1]) { Some((x, y)) => y.unwrap_or(x).max(1), None => return if n(&a[2]) > 0 { card_go(a, n(&a[2])) } else { cx.refuse(No::Input, "Say how many cards are drawn, as in all hearts in 5 cards") } };
    let draw = if n(&a[2]) > 0 { n(&a[2]) } else { most };
    cx.note(if a[3].is_sym("True") { "Each card is put back before the next" } else { "The cards are not put back" });
    card_go(a, draw)
}
fn card_go(a: &[Expr], draw: i64) -> R {
    chance(call("CardDraw", vec![a[0].clone(), Expr::from(draw), a[3].clone()]), call("CardEvent", vec![a[0].clone(), a[1].clone()]))
}
/// How many are drawn if nobody says so: as many as the event speaks of.
fn drawn_for(event: &Expr, colours: usize) -> Option<i64> {
    if event.as_str() == Some("different") { return Some(colours as i64) }
    let v: Vec<&[Expr]> = event.args().iter().filter_map(|r| r.args_of("Rule")).collect();
    match &v[..] {
        [] => None,
        [r] => match span(&r[1]) { Some((a, Some(b))) if a == b && a > 0 => Some(a), Some((1, None)) => Some(1), _ => None },
        v => v.iter().map(|r| match span(&r[1]) { Some((a, b)) if b == Some(a) || a == 1 && b.is_none() => Some(a), _ => None }).sum(),
    }
}
/// `BagTries["2 red", {"red" -> 5, "blue" -> 3}, 0]`: the draw that a question means.
pub fn bag_draw(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = Some(n(&a[1])).filter(|k| *k > 0).or_else(|| drawn_for(&a[2], a[0].len())) else { return cx.refuse(No::Input, "Say how many are drawn, as in: 5 red and 3 blue marbles, draw 2, chance of both red") };
    let have: i64 = a[0].args().iter().filter_map(|r| r.args_of("Rule")).map(|r| n(&r[1])).sum();
    let back = a[3].is_sym("True");
    if !back && k > have { return cx.refuse(No::Input, say!("There are only {have} to draw", have)); }
    cx.spend(1)?;
    Ok(Out::Done(call("BagDraw", vec![a[0].clone(), Expr::from(k), a[3].clone()])))
}
pub fn bag_chance(cx: &mut Cx, a: &[Expr]) -> R {
    let draw = cx.value(&call("BagTries", a.to_vec()))?;
    let k = draw.args().get(1).map_or(0, n);
    cx.note(if a[3].is_sym("True") { say!("{k} are drawn, and each is put back before the next", k = k as usize) } else if k == 1 { "One is drawn".into() } else { say!("{k} are drawn, and nothing is put back", k = k as usize) });
    chance(draw, a[2].clone())
}
/// The chance that the third one is red is that of the first: nothing is known about those before it.
pub fn bag_place(cx: &mut Cx, a: &[Expr]) -> R {
    let (name, place, draw) = (a[2].as_str().unwrap_or(""), n(&a[1]), n(&a[3]));
    let v: Vec<(&str, i64)> = a[0].args().iter().filter_map(|r| r.args_of("Rule")).filter_map(|r| Some((r[0].as_str()?, n(&r[1])))).collect();
    let all: i64 = v.iter().map(|x| x.1).sum();
    let Some(x) = v.iter().find(|x| x.0 == name) else { return cx.refuse(No::Input, say!("There is nothing {name} in the bag, which has {all}", name = name.to_string(), all = v.iter().map(|x| x.0).collect::<Vec<_>>().join(", "))) };
    if all == 0 || place > all || draw > all || draw > 0 && place > draw { return cx.refuse(No::Input, "So many are not drawn") }
    placed(cx, &Rat::frac(x.1, all))
}
fn placed(cx: &mut Cx, p: &Rat) -> R {
    cx.spend(1)?;
    cx.note("It is the same for every place in the row, with or without putting back, as long as nobody says what the others are");
    note(cx, p);
    Ok(Out::Done(Expr::rat(p.clone())))
}
pub fn card_place(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([_, k]) = a[1].args_of("CardsOf") else { return Ok(Out::Same) };
    if n(&a[0]) > 52 || n(k) == 0 { return cx.refuse(No::Input, "Ask about one kind of card and one of the 52 places") }
    placed(cx, &Rat::frac(n(k), 52))
}
/// "It was heads 5 times. And now?"
pub fn next_flip(cx: &mut Cx, a: &[Expr]) -> R {
    let k = n(&a[0]);
    cx.spend(1)?;
    cx.note(say!("A fair coin has no memory: what came {k} times before changes nothing", k = Expr::from(k)));
    cx.note(say!("Before the first flip, {k} the same in a row and one more had the chance {p}. Now {k} of them have happened already", k = Expr::from(k), p = percent(0.5f64.powf(k as f64 + 1.0))));
    if k > 6 { cx.note("So long a row is rare, so ask yourself whether the coin is fair at all") }
    Ok(Out::Done(Expr::rat(Rat::frac(1, 2))))
}
pub fn two_children(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1)?;
    let some = a[0].as_str() == Some("at least one");
    cx.step("ListThem", s("two children in the order of birth"), s(if some { "BB, BG, GB are left, and one of them is BB" } else { "BB, BG are left, and one of them is BB" }));
    cx.note("A boy and a girl are taken as equally likely, and the two children as independent");
    cx.note(if some { "This holds if all that is known is that not both are of the other sex. If one certain child was seen, say the older one, the chance is 1/2: how one came to know it matters" } else { "One certain child is known, so only the other one is open. If all that is known were “at least one of the two”, the chance would be 1/3" });
    Ok(Out::Done(Expr::rat(Rat::frac(1, if some { 3 } else { 2 }))))
}
pub fn roulette(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(k), wheel) = (bet_wins(&a[0]), n(&a[1])) else { return Ok(Out::Same) };
    cx.spend(1)?;
    cx.note(if wheel == 37 { "A European wheel has 37 numbers with one zero. An American one has 38 with two, which makes every bet worse" } else { "An American wheel has 38 numbers with two zeros" });
    Ok(Out::Done(Expr::rat(Rat::frac(k, wheel))))
}
/// "Odds of 3 to 1" without a word more is said in two ways.
pub fn odds_meaning(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (n(&a[0].args()[0]), n(&a[0].args()[1]));
    cx.spend(1)?;
    let share = |k: i64| s(&{ let r = Rat::frac(k, x + y); format!("{r} = {}", percent(r.to_f64())) });
    cx.note("Bookmakers give odds against: 3 to 1 is a win of 3 for a stake of 1, which is fair for a chance of 1 in 4. They pay a little less than is fair, so the real chance is smaller");
    Ok(Out::Done(list(vec![rule("against, as bookmakers say it", share(y)), rule("in favour", share(x))])))
}
pub fn odds_payout(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, y), Some((v, u))) = ((n(&a[0].args()[0]), n(&a[0].args()[1])), money(&a[1])) else { return Ok(Out::Same) };
    cx.spend(1)?;
    let win = &v * &Rat::frac(x, y);
    let coin = |r: Rat| if u.is_empty() { Expr::rat(r) } else { quod_area::unit::quantity(Expr::rat(r), &u) };
    cx.note(say!("If the bet wins, {x} are won for every {y}, and the stake comes back. If not, the stake is lost", x = Expr::from(x), y = Expr::from(y)));
    cx.note(say!("Such odds would be fair for a chance of {p}. The real one is mostly smaller", p = percent(y as f64 / (x + y) as f64)));
    Ok(Out::Done(list(vec![rule("won", coin(win.clone())), rule("paid out with the stake", coin(&win + &v))])))
}
/// How many people it takes until two of them share a birthday with this chance.
pub fn people(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, days) = (a[0].as_rat().map_or(a[0].as_real().unwrap_or(0.5), |r| r.to_f64()), n(&a[1]) as u64);
    if p >= 1.0 { return Ok(Out::Done(Expr::from(days as i64 + 1))); }
    if days > 10_000_000_000 { return cx.refuse(No::Unsupported, "So many days cannot be counted through here"); }
    cx.spend(10 * ((days as f64).sqrt() * (2.0 - 2.0 * (1.0 - p).ln()).sqrt()) as u64)?;
    // Person by person; for a million days it takes a few thousand
    let (mut k, mut apart) = (1, 1.0);
    while 1.0 - apart < p && k <= days {
        apart *= 1.0 - k as f64 / days as f64;
        k += 1;
    }
    let at = |k: u64| percent(1.0 - all_different_near(k, days));
    cx.note(say!("{k} people have a chance of {p}, and one less has {q}", k = k as usize, p = at(k), q = at(k.saturating_sub(1).max(1))));
    Ok(Out::Done(Expr::from(k as i64)))
}
fn table(cx: &Cx, c: Vec<Column>) -> R {
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
fn texts(v: Vec<String>) -> Expr {
    list(v.iter().map(|t| s(t)).collect())
}
pub fn one_in(p: &Rat) -> String {
    if p.is_zero() { return "never".into() }
    let x = p.recip();
    if x.is_int() { format!("1 in {}", grouped(x.num())) } else { let f = x.to_f64(); if f < 100.0 { format!("1 in {}", format!("{f:.2}").trim_end_matches('0').trim_end_matches('.')) } else { format!("1 in {}", quod_area::tables::grouped(f.round() as usize)) } }
}
fn grouped(n: &Int) -> String {
    let t = n.to_string();
    t.char_indices().map(|(k, c)| if k > 0 && (t.len() - k) % 3 == 0 { format!(",{c}") } else { c.to_string() }).collect()
}
/// The chance to have `hits` right with one ticket, k numbers out of n; with a second drum both have to be right.
fn ticket(cx: &Cx, a: &[Expr]) -> R<(u64, u64)> {
    let (k, all) = (n(&a[0].args()[0]) as u64, n(&a[0].args()[1]) as u64);
    if k >= all || all > 10_000 || a[0].args().get(2).zip(a[0].args().get(3)).is_some_and(|(e, m)| n(e) >= n(m)) { return cx.refuse(No::Input, "Fewer numbers are drawn than there are, and there are at most 10,000"); }
    Ok((k, all))
}
pub fn lottery(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, all) = ticket(cx, a)?;
    let h = a[1].as_i64().map_or(k, |h| h as u64);
    if h > k { return cx.refuse(No::Input, say!("Only {k} numbers are drawn", k = k as usize)); }
    cx.spend(100 * k)?;
    let good = &choose(k, h) * &choose(all - k, k - h);
    let mut ways = choose(all, k);
    cx.step("CountTickets", s(&format!("C({all}, {k})")), Expr::int(ways.clone()));
    if h < k { cx.step("CountGood", s(&format!("C({k}, {h}) C({}, {})", all - k, k - h)), Expr::int(good.clone())); }
    if let [_, _, e, m] = a[0].args() {
        let (e, m) = (n(e), n(m));
        let extra = choose(m as u64, e as u64);
        cx.step("ExtraNumbers", s(&format!("C({m}, {e}), and all of these have to be right as well")), Expr::int(extra.clone()));
        ways = &ways * &extra;
        if h < k {
            let alone = Rat::new(good.clone(), choose(all, k));
            cx.note(say!("Read as {h} right in the first drum and all of the second. Without a look at the second drum it is {p}, {one}", h = h as usize, p = percent(alone.to_f64()), one = one_in(&alone)));
        }
    }
    let p = Rat::new(good, ways);
    match a[0].args() {
        [_, _, e, m] => cx.note(say!("For one ticket with {k} numbers out of {n}, and {e} out of {m} in the second drum: {one}", k = k as usize, n = all as usize, e = e.clone(), m = m.clone(), one = one_in(&p))),
        _ => cx.note(say!("For one ticket with {k} numbers out of {n}: {one}", k = k as usize, n = all as usize, one = one_in(&p))),
    }
    cx.note("It is the same for every row of numbers, also for 1, 2, 3, 4, 5, 6");
    Ok(Out::Done(Expr::rat(p)))
}
pub fn lottery_table(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, all) = ticket(cx, a)?;
    if k > 50 { return cx.refuse(No::Unsupported, "At most 50 numbers are drawn here"); }
    // Without a second drum there is one way to have none of it right
    let (e, m) = match a[0].args() { [_, _, e, m] => (n(e) as u64, n(m) as u64), _ => (0, 0) };
    if e > 10 { return cx.refuse(No::Unsupported, "At most 10 numbers are drawn from the second drum here"); }
    cx.spend(100 * k * k * (e + 1))?;
    let ways = &choose(all, k) * &choose(m, e);
    let rows: Vec<(u64, u64)> = (0..=k).rev().flat_map(|h| (0..=e).rev().map(move |x| (h, x))).collect();
    let v: Vec<Int> = rows.iter().map(|(h, x)| &(&choose(k, *h) * &choose(all - k, k - h)) * &(&choose(e, *x) * &choose(m - e, e - x))).collect();
    let mut c = vec![Column::of(cx, "right", &list(rows.iter().map(|r| Expr::from(r.0 as i64)).collect()))?];
    if e > 0 { c.push(Column::of(cx, "right in the second drum", &list(rows.iter().map(|r| Expr::from(r.1 as i64)).collect()))?); }
    c.extend([
        Column::of(cx, "tickets", &list(v.iter().map(|x| Expr::int(x.clone())).collect()))?,
        Column::of(cx, "chance", &texts(v.iter().map(|x| percent(Rat::new(x.clone(), ways.clone()).to_f64())).collect()))?,
        Column::of(cx, "about", &texts(v.iter().map(|x| one_in(&Rat::new(x.clone(), ways.clone()))).collect()))?,
    ]);
    table(cx, c)
}
/// "A sum of 7", and what else might be meant by "a 6 with two dice".
pub fn roll(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].args_of("AllFaces").is_some() { return cx.refuse(No::Unsupported, "Ask about one number at a time"); }
    let (k, d) = set(&a[1]);
    let v = which(&a[0], (k * d).min(1000));
    if k == 1 { return Ok(Out::Eval(call("FaceChance", vec![a[0].clone(), a[1].clone()]))); }
    let span = match (span(&a[0]), a[0].args_of("Faces")) { (Some(_), _) => a[0].clone(), (_, Some([x])) => list(vec![x.clone(), x.clone()]), _ => return cx.refuse(No::Input, "With several dice say whether the sum is meant, as in: sum of 7 with two dice, or each die, as in: at least one 6 with two dice") };
    if v.first().is_some_and(|x| *x <= d) && a[0].args_of("Faces").is_some() {
        let p = 1.0 - (1.0 - 1.0 / d as f64).powi(k as i32);
        cx.note(say!("Read as the sum of the dice. The chance that at least one die shows {x} is {p}", x = v[0] as usize, p = percent(p)));
    } else { cx.note("Read as the sum of the dice"); }
    chance(call("DiceSum", vec![a[1].clone()]), span)
}
pub fn sums_table(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, d) = set(&a[0]);
    if k * d > 400 { return cx.refuse(No::Unsupported, "This table would have too many rows"); }
    cx.spend((k * k * d * 10) as u64)?;
    let (v, all) = (sums(k as u64, d as u64), Int::from(d).pow(k as u64));
    let c = vec![
        Column::of(cx, "sum", &list((k..=k * d).map(Expr::from).collect()))?,
        Column::of(cx, "ways", &list(v.iter().map(|x| Expr::int(x.clone())).collect()))?,
        Column::of(cx, "chance", &texts(v.iter().map(|x| percent(Rat::new(x.clone(), all.clone()).to_f64())).collect()))?,
    ];
    cx.note(say!("There are {all} equally likely throws, with the mean {mean}", all = Expr::int(all), mean = Expr::rat(Rat::new(Int::from(k * (d + 1)), Int::from(2i64)))));
    table(cx, c)
}
/// The mean of a throw.
pub fn dice_mean(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, d) = set(&a[0]);
    cx.spend(1)?;
    let var = Rat::frac(k * (d * d - 1), 12);
    cx.step("OneDie", s(&format!("(1 + {d}) / 2")), Expr::rat(Rat::frac(d + 1, 2)));
    if k > 1 { cx.step("Multiply", s(&format!("{k} x {}", Rat::frac(d + 1, 2))), Expr::rat(Rat::frac(k * (d + 1), 2))); }
    let sd = format!("{:.3}", var.to_f64().sqrt());
    cx.note(say!("This is the mean over many throws. The standard deviation is {sd}", sd));
    Ok(Out::Done(Expr::rat(Rat::frac(k * (d + 1), 2))))
}
pub fn poker(cx: &mut Cx, a: &[Expr]) -> R {
    let name = a[0].as_str().unwrap_or("");
    let Some(k) = hands(name) else { return Ok(Out::Same) };
    cx.step("CountHands", s("C(52, 5) hands of five cards"), Expr::from(2_598_960));
    cx.step("CountGood", s(&format!("hands with {name} and nothing better")), Expr::from(k));
    cx.note("Five cards from a pack of 52, and a hand counts only as the best that it is");
    let p = Rat::frac(k, 2_598_960);
    note(cx, &p);
    Ok(Out::Done(Expr::rat(p)))
}
pub fn poker_count(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[0].as_str().and_then(hands) else { return Ok(Out::Same) };
    cx.spend(1)?;
    cx.note(say!("Of all 2,598,960 hands of five cards, that is {pct}", pct = percent(k as f64 / 2_598_960.0)));
    Ok(Out::Done(Expr::from(k)))
}
pub fn poker_table(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(100)?;
    let p = |k: i64| Rat::frac(k, 2_598_960);
    let c = vec![
        Column::of(cx, "hand", &texts(HANDS.iter().map(|h| h.0.to_string()).collect()))?,
        Column::of(cx, "how many", &list(HANDS.iter().map(|h| Expr::from(h.2)).collect()))?,
        Column::of(cx, "chance", &texts(HANDS.iter().map(|h| percent(p(h.2).to_f64())).collect()))?,
        Column::of(cx, "about", &texts(HANDS.iter().map(|h| one_in(&p(h.2))).collect()))?,
    ];
    cx.note("Five cards from a pack of 52. Each hand counts only as the best that it is, and together they are 2,598,960");
    table(cx, c)
}

// ---------- a test that says yes ----------
fn rat(e: &Expr) -> Rat {
    e.as_rat().or_else(|| Rat::from_f64(e.as_real()?)).unwrap_or_else(Rat::zero)
}
/// The chance to have it if the test says yes: `TestMeaning[1/100, 99/100, 99/100]`.
pub fn bayes(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, hit, clear] = [0, 1, 2].map(|k| rat(&a[k]));
    let one = Rat::one();
    let (ill, well) = (&p * &hit, &(&one - &p) * &(&one - &clear));
    let yes = &ill + &well;
    if yes.is_zero() { return cx.refuse(No::Undefined, "This test never says yes"); }
    let r = &ill / &yes;
    let per = |x: &Rat| { let x = (x * &Rat::from(1000)).to_f64(); let t = format!("{x:.1}"); t.trim_end_matches(".0").to_string() };
    cx.step("OfThousand", s("of 1,000 people have it"), s(&per(&p)));
    cx.step("TestYesIll", s("of these the test finds"), s(&per(&ill)));
    cx.step("TestYesWell", s("of the others it says yes to"), s(&per(&well)));
    cx.step("ShareOfYes", s(&format!("{} / ({} + {})", per(&ill), per(&ill), per(&well))), Expr::rat(r.clone()));
    cx.note(say!("Of 1,000 people the test says yes to {all}, and {ill} of them have it", all = per(&yes), ill = per(&ill)));
    let no = &(&p * &(&one - &hit)) + &(&(&one - &p) * &clear);
    if !no.is_zero() { cx.note(say!("Whoever gets a no still has it with a chance of {q}", q = percent((&(&p * &(&one - &hit)) / &no).to_f64()))); }
    cx.note("This holds for somebody who is like everybody else in the group. Signs of the illness make it more likely");
    Ok(Out::Done(Expr::rat(r)))
}
pub fn test_table(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, hit, clear] = [0, 1, 2].map(|k| rat(&a[k]));
    let (one, all) = (Rat::one(), Rat::from(1000));
    let q = &one - &p;
    let v = [&p * &hit, &p * &(&one - &hit), &q * &(&one - &clear), &q * &clear].map(|x| (&x * &all).to_f64());
    cx.spend(100)?;
    let row = |x: [f64; 3]| Expr::reals(x.to_vec());
    let c = vec![
        Column::of(cx, "of 1,000 people", &texts(["have it", "do not have it", "together"].map(String::from).to_vec()))?,
        Column::of(cx, "test says yes", &row([v[0], v[2], v[0] + v[2]]))?,
        Column::of(cx, "test says no", &row([v[1], v[3], v[1] + v[3]]))?,
        Column::of(cx, "all", &row([v[0] + v[1], v[2] + v[3], 1000.0]))?,
    ];
    table(cx, c)
}

/// A thousand people as dots, the ill ones first.
pub fn test_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, hit, clear] = [0, 1, 2].map(|k| rat(&a[k]).to_f64());
    cx.spend(20_000)?;
    let found = (1000.0 * p * hit).round() as usize;
    let ill = ((1000.0 * p).round() as usize).max(found);
    let alarms = (1000.0 * (1.0 - p) * (1.0 - clear)).round() as usize;
    let mut d = quod_area::draw::Picture::new([-0.5, 50.0], [-20.5, 7.6]);
    for k in 0..1000 {
        let c = if k < found { "bad" } else if k < ill { "series2" } else if k < ill + alarms { "series1" } else { "faint" };
        d = d.disc([(k % 50) as f64 + 0.25, -(k as f64 / 50.0).floor()], 0.36, c);
    }
    for (j, (c, t)) in [("bad", format!("{found} have it, and the test says yes")), ("series2", format!("{} have it, and the test says no", ill - found)), ("series1", format!("{alarms} do not have it, and the test says yes")), ("faint", format!("{} do not have it, and the test says no", 1000usize.saturating_sub(ill + alarms)))].into_iter().enumerate() {
        let at = [0.25, 6.6 - 1.8 * j as f64];
        d = d.disc(at, 0.36, c).text([at[0] + 0.9, at[1]], t, "ink", 1);
    }
    Ok(Out::Done(d.say(say!("1,000 people as dots, rounded to whole ones: the test says yes to {n}, and {ill} of these have it", n = found + alarms, ill = found)).done()))
}
/// The chance of a shared birthday for 1 to 80 people, with the one asked about.
pub fn birthday_curve(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, days) = (n(&a[0]) as u64, n(&a[1]) as u64);
    let most = k.saturating_add(k / 2).max((2.6 * (days as f64).sqrt()) as u64).max(4);
    if most > 5000 { return cx.refuse(No::Unsupported, "So many people cannot be drawn"); }
    cx.spend(most * most)?;
    let at = |k: u64| [k as f64, 1.0 - all_different_near(k, days)];
    let (m, p) = (most as f64, at(k));
    let mut d = quod_area::draw::Picture::new([-0.09 * m, 1.03 * m], [-0.13, 1.1]).option("stretch", Expr::bool(true));
    for (y, t) in [(0.0, "0%"), (0.5, "50%"), (1.0, "100%")] { d = d.line([[0.0, y], [m, y]], "faint", 1.0).text([-0.01 * m, y], t, "dim", -1); }
    let every = (most / 6).max(1);
    for x in (every..=most).step_by(every as usize) { d = d.text([x as f64, -0.08], x.to_string(), "dim", 0); }
    d = d.line((1..=most).map(at), "series1", 2.0).line([[p[0], 0.0], p], "dim", 1.0).disc(p, 0.012 * m, "series1").text([p[0] + 0.02 * m, (p[1] - 0.06).max(0.05)], format!("{k} people: {}", percent(p[1])), "ink", 1);
    Ok(Out::Done(d.say(say!("The chance that two people share a birthday against the number of people. With {k} it is {p}", k = k as usize, p = percent(p[1]))).done()))
}

// ---------- again and again ----------
pub fn needed(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (rat(&a[0]), rat(&a[1]));
    if p.is_zero() || q >= Rat::one() && p < Rat::one() {
        return cx.refuse(No::Undefined, "No number of tries makes it certain");
    }
    let k = if p.is_one() { 1.0 } else { ((-q.to_f64()).ln_1p() / (-p.to_f64()).ln_1p()).ceil().max(1.0) };
    if k > 9e15 { return cx.refuse(No::Unsupported, "This takes more tries than can be counted here"); }
    // The logarithm may miss a whole number by a hair, so both neighbours are looked at
    let at = |k: f64| -(k * (-p.to_f64()).ln_1p()).exp_m1();
    let (k, want) = (if k > 1.0 && at(k - 1.0) >= q.to_f64() * (1.0 - 1e-13) { k - 1.0 } else { k }, percent(q.to_f64()));
    cx.step("NeverAtAll", s(&format!("(1 - {p})^n is at most 1 - {q}")), s(&format!("n = {k}")));
    cx.note(say!("After {k} tries it has happened at least once with a chance of {at}. {want} was asked for", k = Expr::from(k as i64), at = percent(at(k)), want));
    cx.note(say!("On average it takes {m} tries. Earlier failures do not make the next try any better", m = { let x = p.recip().to_f64(); let t = format!("{x:.1}"); t.trim_end_matches(".0").to_string() }));
    cx.supposes("independent", vec![])?;
    Ok(Out::Done(Expr::from(k as i64)))
}
pub fn rolls_needed(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].args_of("AllFaces").is_some() { return cx.refuse(No::Unsupported, "Ask about one number at a time"); }
    cx.spend(1)?;
    Ok(Out::Eval(call("TriesNeeded", vec![Expr::rat(Rat::frac(which(&a[0], 6).len() as i64, 6)), a[1].clone()])))
}
/// "1/4 as odds": 1 to 3.
pub fn odds(cx: &mut Cx, a: &[Expr]) -> R {
    let p = rat(&a[0]);
    let q = &Rat::one() - &p;
    cx.spend(1)?;
    if p.is_zero() || q.is_zero() { return cx.refuse(No::Undefined, "What never or always happens has no odds"); }
    let r = &p / &q;
    cx.note("Odds compare how often it happens with how often it does not");
    Ok(Out::Done(list(vec![rule("odds for", s(&format!("{} to {}", r.num(), r.den()))), rule("odds against", s(&format!("{} to {}", r.den(), r.num()))), rule("fair decimal odds", Expr::rat(p.recip()))])))
}
/// `{10 -> 1/6, 0 -> 5/6}`: the mean of what is won.
pub fn expected(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = vec![];
    for r in a[0].args() {
        let Some([x, p]) = r.args_of("Rule") else { return Ok(Out::Same) };
        v.push((rat(x), rat(p)));
    }
    let all = v.iter().fold(Rat::zero(), |a, b| &a + &b.1);
    if all > Rat::one() { return cx.refuse(No::Input, say!("The chances add up to {all}, which is more than 1", all = Expr::rat(all))); }
    let m = v.iter().fold(Rat::zero(), |a, b| &a + &(&b.0 * &b.1));
    if all < Rat::one() { cx.note(say!("The chances add up to {all}. For the rest nothing is won or lost", all = Expr::rat(all))); }
    let var = &v.iter().fold(Rat::zero(), |a, b| &a + &(&(&b.0 * &b.0) * &b.1)) - &(&m * &m);
    cx.step("AddUp", s(&v.iter().map(|(x, p)| format!("{x} x {p}")).collect::<Vec<_>>().join(" + ")), Expr::rat(m.clone()));
    cx.note(say!("This is the mean over many rounds, and no single round has to give it. The standard deviation of one round is {sd}", sd = { let x = var.to_f64().sqrt(); let t = format!("{x:.3}"); t.trim_end_matches('0').trim_end_matches('.').to_string() }));
    Ok(Out::Done(Expr::rat(m)))
}
/// Without looking: the longest row of draws that still misses, and one more.
pub fn sure_draws(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<(&str, i64)> = a[0].args().iter().filter_map(|r| r.args_of("Rule")).filter_map(|r| Some((r[0].as_str()?, n(&r[1])))).collect();
    let all: i64 = v.iter().map(|x| x.1).sum();
    cx.spend(1)?;
    let most = match a[1].args_of("List") {
        None => {
            let Some(least) = v.iter().min_by_key(|x| x.1).filter(|x| x.1 > 0) else { return cx.refuse(No::Input, "Of one sort there is nothing, so one of each is never drawn") };
            cx.note(say!("At worst everything but the {k} {name} comes first", k = least.1, name = least.0.to_string()));
            all - least.1
        }
        Some([w, k]) if w.as_str() == Some("same") => {
            let k = n(k);
            if v.iter().all(|x| x.1 < k) { return cx.refuse(No::Input, say!("There are never {k} of one sort in it", k = k)) }
            cx.note(say!("At worst {m} of every sort come first, or all there are of it", m = k - 1));
            v.iter().map(|x| x.1.min(k - 1)).sum()
        }
        Some([w, k]) => {
            let name = w.as_str().unwrap_or("").to_string();
            let Some(x) = v.iter().find(|x| x.0 == name) else { return cx.refuse(No::Input, say!("There is nothing {name} in it", name = name)) };
            if x.1 < n(k) { return cx.refuse(No::Input, say!("There are only {have} {name} in it", have = x.1, name = name)) }
            cx.note(say!("At worst all {o} others come first", o = all - x.1));
            all - x.1 + n(k) - 1
        }
        _ => return Ok(Out::Same),
    };
    cx.note("This counts on the worst luck. With more luck fewer are enough");
    Ok(Out::Done(Expr::from(most + 1)))
}
/// The cards of a kind as 52 bits: 13 ranks from ace to two, times hearts, diamonds, spades and clubs.
fn mask(name: &str) -> Option<u64> {
    const RANKS: [&str; 13] = ["ace", "king", "queen", "jack", "ten", "nine", "eight", "seven", "six", "five", "four", "three", "two"];
    let of = |f: &dyn Fn(usize, usize) -> bool| (0..52).filter(|k| f(k % 13, k / 13)).fold(0u64, |m, k| m | 1 << k);
    let suit = |t: &str| ["heart", "diamond", "spade", "club"].iter().position(|s| *s == t || t.strip_suffix('s') == Some(*s));
    if name.contains(" or ") { return name.split(" or ").map(mask).try_fold(0, |a, m| Some(a | m?)) }
    if let Some((r, s)) = name.split_once(" of ") { let (r, s) = (RANKS.iter().position(|x| *x == r)?, suit(s)?); return Some(of(&|a, b| a == r && b == s)) }
    if let Some(s) = suit(name) { return Some(of(&|_, b| b == s)) }
    if let Some(r) = RANKS.iter().position(|x| *x == name) { return Some(of(&|a, _| a == r)) }
    if let Some((c, r)) = name.split_once(' ').filter(|c| matches!(c.0, "red" | "black")) { let red = c == "red"; let all = of(&|_, b| (b < 2) == red); return if r == "card" { Some(all) } else { Some(all & mask(r)?) } }
    matches!(name, "face card" | "picture card" | "court card").then(|| of(&|a, _| (1..4).contains(&a)))
}
pub fn in_order(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = a[0].args().iter().map(|e| mask(e.as_str()?)).collect::<Option<Vec<u64>>>() else { return cx.refuse(No::Unsupported, "One of these is no kind of card that is known here") };
    if v.len() > 8 { return cx.refuse(No::Unsupported, "At most 8 cards in a row can be asked about") }
    let back = a[1].is_sym("True");
    let all: i64 = (0..v.len() as i64).map(|k| if back { 52 } else { 52 - k }).product();
    cx.spend(200_000)?;
    let ways = if back { v.iter().map(|m| m.count_ones() as i64).product() } else { apart(&v) };
    cx.note(say!("Kinds: {k}, of 52 cards", k = a[0].args().iter().zip(&v).map(|(e, m)| format!("{} {}", m.count_ones(), e.as_str().unwrap_or(""))).collect::<Vec<_>>().join(", ")));
    cx.note(if back { "Each card is put back before the next" } else { "The cards are not put back" });
    let p = Rat::frac(ways, all);
    note(cx, &p);
    Ok(Out::Done(Expr::rat(p)))
}
/// In how many ways each place gets a card of its set, no card twice: over all ways to let places share a card,
/// each group of k counted (-1)^(k-1) (k-1)! times.
fn apart(v: &[u64]) -> i64 {
    fn go(v: &[u64], k: usize, groups: &mut Vec<(u64, i64)>) -> i64 {
        if k == v.len() { return groups.iter().map(|(m, n)| m.count_ones() as i64 * (1..*n).map(|j| -j).product::<i64>()).product() }
        let mut s = 0;
        for g in 0..groups.len() { let old = groups[g]; groups[g] = (old.0 & v[k], old.1 + 1); s += go(v, k + 1, groups); groups[g] = old }
        groups.push((v[k], 1));
        s += go(v, k + 1, groups);
        groups.pop();
        s
    }
    go(v, 0, &mut vec![])
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Against trying all rows of up to three cards.
    #[test]
    fn rows_of_cards_by_trying_all() {
        let kinds = ["ace", "heart", "red card", "black king", "face card", "ace of spades", "ten or club", "queen"];
        for a in kinds { for b in kinds { for c in kinds {
            let m = [a, b, c].map(|k| mask(k).expect(k));
            let hit = |m: u64, k: u32| m >> k & 1 == 1;
            let mut n = 0;
            for i in 0..52 { for j in 0..52 { for k in 0..52 { n += (i != j && j != k && i != k && hit(m[0], i) && hit(m[1], j) && hit(m[2], k)) as i64 } } }
            assert_eq!(apart(&m), n, "{a} {b} {c}");
        } } }
    }
}
