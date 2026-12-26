//! What is worked out around a match: tables, tournaments, averages, points of a decathlon, the next time in a race.
use crate::common::{note, plain, rule, text};
use quod_area::{say, unit, Cx, No, Out, Say, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

fn whole(cx: &mut Cx, e: &Expr, least: i64, what: &str) -> R<i64> {
    match e.as_i64() {
        Some(n) if (least..=1_000_000).contains(&n) => Ok(n),
        _ => cx.refuse(No::Input, Say::raw(format!("{what}: a whole number from {least} to a million is needed"))),
    }
}
/// What was typed: 12.4 is twelve and four tenths, however it is stored.
fn number(e: &Expr) -> Option<Rat> {
    e.as_rat().or_else(|| Rat::parse(&e.as_real()?.to_string()))
}
fn rounded(r: &Rat, k: u32) -> Expr {
    let t = Int::from(10i64.pow(k));
    Expr::rat(Rat::new((&(r * &Rat::from(t.clone())) + &Rat::frac(1, 2)).floor(), t))
}
pub fn share(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, l, d) = (whole(cx, &a[0], 0, "Wins")?, whole(cx, &a[1], 0, "Losses")?, whole(cx, &a[2], 0, "Draws")?);
    let n = w + l + d;
    if n == 0 { return cx.refuse(No::Undefined, "Without a game there is no share of wins") }
    if d > 0 { note(cx, "A draw counts as half a win, as in American football; some leagues leave draws out or count them as no win") }
    let p = Rat::frac(2 * w + d, 2 * n);
    note(cx, format!("{w} of {n} games"));
    Ok(Out::Done(unit::quantity(rounded(&(&p * &Rat::from(100)), 1), "%")))
}
pub fn points(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, d, l) = (whole(cx, &a[0], 0, "Wins")?, whole(cx, &a[1], 0, "Draws")?, whole(cx, &a[2], 0, "Losses")?);
    note(cx, format!("{w} times 3 and {d} times 1{}. Until the 1980s and 1990s a win gave 2 points in most countries: {} points", if l > 0 { ", nothing for a loss" } else { "" }, 2 * w + d));
    Ok(Out::Done(Expr::from(3 * w + d)))
}
pub fn robin(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 2, "Teams")?;
    let k = whole(cx, &a[1], 1, "Times")?;
    let rounds = (if n % 2 == 0 { n - 1 } else { n }) * k;
    note(cx, format!("{n} teams, everybody against everybody {}: {n} times {} divided by 2{}. That takes {rounds} rounds{}", match k { 1 => "once".into(), 2 => "twice".into(), k => format!("{k} times") }, n - 1, if k > 1 { format!(", times {k}") } else { String::new() }, if n % 2 == 1 { ", and in each round one team rests" } else { "" }));
    Ok(Out::Done(Expr::int(&(&Int::from(n) * &Int::from(n - 1)) * &Int::from(k)).as_rat().map_or(Expr::null(), |r| Expr::rat(&r * &Rat::frac(1, 2)))))
}
pub fn knockout(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 2, "Teams")?;
    let rounds = 64 - (n - 1).leading_zeros() as i64;
    let byes = (1i64 << rounds) - n;
    note(cx, "Everybody but the winner loses one game; a game for the third place would be one more");
    let mut v = vec![rule("games", Expr::from(n - 1)), rule("rounds", Expr::from(rounds))];
    if byes > 0 { v.push(rule("teams that rest in the first round", Expr::from(byes))) }
    Ok(Out::Done(Expr::list(v)))
}
pub fn hits(cx: &mut Cx, a: &[Expr]) -> R {
    let (h, n) = (whole(cx, &a[0], 0, "Hits")?, whole(cx, &a[1], 1, "At bats")?);
    if h > n { return cx.refuse(No::Input, "There cannot be more hits than times at bat") }
    note(cx, "Hits divided by times at bat, said without the point: .300 is three hundred. Walks are no times at bat");
    Ok(Out::Done(rounded(&Rat::frac(h, n), 3)))
}
pub fn batting(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, n) = (whole(cx, &a[0], 0, "Runs")?, whole(cx, &a[1], 0, "Times out")?);
    if n == 0 { return cx.refuse(No::Undefined, "Somebody who was never out has no batting average in cricket") }
    note(cx, "Runs divided by the times that the batter was out; innings that ended not out add runs and no time out");
    Ok(Out::Done(rounded(&Rat::frac(r, n), 2)))
}
/// Innings that ended not out are no time out.
pub fn innings(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (whole(cx, &a[1], 1, "Innings")?, whole(cx, &a[2], 0, "Not out")?);
    if k > n { return cx.refuse(No::Input, "There are more innings not out than there are innings") }
    if k == 0 { note(cx, "Every innings is counted as one that ended out") }
    batting(cx, &[a[0].clone(), Expr::from(n - k)])
}
pub fn strike(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, n) = (whole(cx, &a[0], 0, "Runs")?, whole(cx, &a[1], 1, "Balls")?);
    note(cx, "Runs from 100 balls");
    Ok(Out::Done(rounded(&Rat::frac(100 * r, n), 2)))
}
/// `4.3` overs are 4 overs and 3 balls; `6.1` innings are 6 and a third.
fn parted(cx: &mut Cx, e: &Expr, of: i64, what: &str) -> R<Rat> {
    let r = number(e).unwrap_or(Rat::zero());
    let k = &(&r - &Rat::from(r.floor())) * &Rat::from(10);
    if r.is_neg() || r.is_zero() || !k.is_int() || k >= Rat::from(of) { return cx.refuse(No::Input, Say::raw(format!("{what} are written with the parts after the point, from .0 to .{}", of - 1))) }
    Ok(&Rat::from(r.floor()) + &(&k * &Rat::frac(1, of)))
}
pub fn economy(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, o) = (whole(cx, &a[0], 0, "Runs")?, parted(cx, &a[1], 6, "Overs")?);
    note(cx, "Runs for each over; 4.3 overs are 4 overs and 3 balls of 6");
    Ok(Out::Done(rounded(&(&Rat::from(r) * &o.recip()), 2)))
}
pub fn earned(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, o) = (whole(cx, &a[0], 0, "Earned runs")?, parted(cx, &a[1], 3, "Innings")?);
    note(cx, "Earned runs for nine innings; 6.1 innings are 6 and a third");
    Ok(Out::Done(rounded(&(&Rat::from(9 * r) * &o.recip()), 2)))
}
pub fn passer(cx: &mut Cx, a: &[Expr]) -> R {
    let att = whole(cx, &a[1], 1, "Passes thrown")?;
    let (c, y, t, i) = (whole(cx, &a[0], 0, "Passes caught")?, a[2].as_i64().unwrap_or(0), whole(cx, &a[3], 0, "Touchdowns")?, whole(cx, &a[4], 0, "Interceptions")?);
    if c > att || t > c || i > att - c { return cx.refuse(No::Input, "These numbers do not fit together: caught, touchdowns and interceptions are parts of the passes thrown") }
    let per = |x: i64| Rat::frac(x, att);
    let limit = |r: Rat| if r.is_neg() { Rat::zero() } else { r.min(Rat::frac(2375, 1000)) };
    let v = [&(&per(c) - &Rat::frac(3, 10)) * &Rat::from(5), &(&per(y) - &Rat::from(3)) * &Rat::frac(1, 4), &per(t) * &Rat::from(20), &Rat::frac(2375, 1000) - &(&per(i) * &Rat::from(25))].map(limit);
    let s = v.iter().fold(Rat::zero(), |s, x| &s + x);
    note(cx, "The passer rating of the NFL, from 0 to 158.3; that of colleges has another formula");
    Ok(Out::Done(rounded(&(&s * &Rat::frac(50, 3)), 1)))
}
pub fn handicap(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a.iter().map(number).collect::<Option<Vec<Rat>>>();
    let Some([h, slope, rating, par]) = v.as_deref() else { return cx.refuse(No::Input, "Numbers are needed, such as an index of 12.4 and a slope of 130") };
    let (h, slope) = (h.clone(), slope.clone());
    if slope < Rat::from(55) || slope > Rat::from(155) || h > Rat::from(54) { return cx.refuse(No::Input, "A slope lies between 55 and 155, and a handicap index is 54 at most") }
    if rating.is_zero() != par.is_zero() { return cx.refuse(No::Input, "Course rating and par go together") }
    if par.is_zero() { note(cx, "Without the course rating and par, which the World Handicap System adds as rating minus par") }
    let more = rating - par;
    note(cx, "Index times slope divided by 113, plus course rating minus par, rounded to a whole number");
    Ok(Out::Done(Expr::int((&(&(&(&h * &slope) * &Rat::frac(1, 113)) + &more) + &Rat::frac(1, 2)).floor())))
}

fn slope(cx: &mut Cx, s: &Rat) -> R<()> {
    if *s < Rat::from(55) || *s > Rat::from(155) { return cx.refuse(No::Input, "A slope lies between 55 and 155") }
    Ok(())
}
pub fn differential(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a.iter().map(number).collect::<Option<Vec<Rat>>>();
    let Some([score, rating, s]) = v.as_deref() else { return cx.refuse(No::Input, "Numbers are needed, such as a score of 95, a course rating of 73.5 and a slope of 130") };
    slope(cx, s)?;
    if score.is_neg() || rating < &Rat::from(20) || score < &Rat::from(18) { return cx.refuse(No::Input, "A round has at least 18 strokes; the course rating is the score that a very good player is expected to have, about 72") }
    note(cx, "113 divided by the slope, times the score minus the course rating. A handicap index is no single round: it is the mean of the best 8 of the last 20 of these numbers");
    note(cx, "Very bad holes are cut first (net double bogey), and on days with odd weather the system adds a correction");
    Ok(Out::Done(rounded(&(&(&(score - rating) * &Rat::from(113)) * &s.recip()), 1)))
}
/// The change of a rating: K times what was won minus what was expected.
pub fn elo(cx: &mut Cx, a: &[Expr]) -> R {
    let v = [&a[0], &a[1], &a[3]].map(|e| number(e).map_or(0.0, |r| r.to_f64()));
    let got = match text(&a[2]) { "win" => 1.0, "draw" => 0.5, "loss" => 0.0, _ => return cx.refuse(No::Input, "The game ends with a win, a draw or a loss") };
    let [own, other, k] = v;
    if !(1.0..=5000.0).contains(&own) || !(1.0..=5000.0).contains(&other) || !(1.0..=200.0).contains(&k) { return cx.refuse(No::Input, "Ratings lie between 1 and 5000 here, and the factor K between 1 and 200") }
    let hope = 1.0 / (1.0 + 10f64.powf((other - own) / 400.0));
    note(cx, format!("K = {k}, times the result {got} minus {hope:.2}, which was expected. The other one's rating changes by as much the other way if K is the same"));
    note(cx, "K is 40 for new players, 20 for most and 10 above 2400 in FIDE, and often 32 elsewhere. FIDE takes the expected result from a table of two decimals");
    let c = (k * (got - hope) * 10.0).round() / 10.0;
    Ok(Out::Done(Expr::real(if c == 0.0 { 0.0 } else { c })))
}
pub fn hockey(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, l, o) = (whole(cx, &a[0], 0, "Wins")?, whole(cx, &a[1], 0, "Losses")?, whole(cx, &a[2], 0, "Losses in overtime")?);
    note(cx, format!("{w} times 2 and {o} times 1, nothing for {l} losses in regular time. That is the NHL; many leagues in Europe give 3 points for a win in regular time"));
    Ok(Out::Done(Expr::from(2 * w + o)))
}

// ---------- decathlon and heptathlon ----------

/// Event, whether it is of the decathlon of men, whether less is better, and A, B and C of the formula A times the
/// difference to B to the power C. Runs in seconds, jumps in centimetres, throws in metres.
const TABLE: &[(&str, bool, char, f64, f64, f64)] = &[
    ("100 m", true, 'r', 25.4347, 18.0, 1.81), ("long jump", true, 'j', 0.14354, 220.0, 1.4), ("shot put", true, 't', 51.39, 1.5, 1.05), ("high jump", true, 'j', 0.8465, 75.0, 1.42), ("400 m", true, 'r', 1.53775, 82.0, 1.81), ("110 m hurdles", true, 'r', 5.74352, 28.5, 1.92), ("discus", true, 't', 12.91, 4.0, 1.1), ("pole vault", true, 'j', 0.2797, 100.0, 1.35), ("javelin", true, 't', 10.14, 7.0, 1.08), ("1500 m", true, 'r', 0.03768, 480.0, 1.85),
    ("100 m hurdles", false, 'r', 9.23076, 26.7, 1.835), ("high jump", false, 'j', 1.84523, 75.0, 1.348), ("shot put", false, 't', 56.0211, 1.5, 1.05), ("200 m", false, 'r', 4.99087, 42.5, 1.81), ("long jump", false, 'j', 0.188807, 210.0, 1.41), ("javelin", false, 't', 15.9803, 3.8, 1.04), ("800 m", false, 'r', 0.11193, 254.0, 1.88),
];
pub fn read_event(t: &str) -> Option<Expr> {
    let t = plain(t).replace(" metres", " m").replace(" meters", " m").replace(" throw", "");
    let t = if t.ends_with('m') && !t.contains(' ') { format!("{} m", t.trim_end_matches('m')) } else { t };
    TABLE.iter().find(|e| e.0 == t || e.0 == t.replace("m hurdles", " m hurdles")).map(|e| Expr::str(e.0))
}
pub fn is_event(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| TABLE.iter().any(|x| x.0 == t))
}
/// `10.5`, `10.5 s`, `4:32.1`, `7.45 m`: seconds or metres as a number.
pub fn read_mark(t: &str) -> Option<Expr> {
    let t = plain_mark(t);
    let v = t.split(':').try_fold(Rat::zero(), |s, p| Some(&(&s * &Rat::from(60)) + &Rat::parse(p).filter(|r| !r.is_neg())?))?;
    (t.matches(':').count() < 3 && !v.is_zero()).then(|| Expr::rat(v))
}
fn plain_mark(t: &str) -> String {
    let t = t.trim().to_lowercase();
    [" seconds", " sec", " s", "s", " metres", " meters", " m", "m"].iter().find_map(|e| t.strip_suffix(e)).unwrap_or(&t).trim().into()
}
pub fn is_mark(e: &Expr) -> bool {
    number(e).is_some_and(|r| !r.is_neg() && !r.is_zero())
}
pub fn combined(cx: &mut Cx, a: &[Expr]) -> R {
    let ev = text(&a[0]);
    let x = number(&a[1]).map_or(0.0, |r| r.to_f64());
    let men = text(&a[2]) != "heptathlon";
    let Some((_, _, kind, k, b, c)) = TABLE.iter().find(|e| e.0 == ev && e.1 == men) else { return cx.refuse(No::Input, Say::raw(format!("{ev} is no part of the {}", if men { "decathlon of men" } else { "heptathlon of women" }))) };
    let d = match kind { 'r' => b - x, 'j' => 100.0 * x - b, _ => x - b };
    if d > 0.0 && x > match kind { 'r' => 1e9, 'j' => 10.0, _ => 150.0 } { return cx.refuse(No::Input, "Nobody has come so far; jumps and throws are given in metres here") }
    if *kind == 'r' && x < b * 0.3 { return cx.refuse(No::Input, "Nobody runs that fast; times are given in seconds, or as minutes:seconds") }
    note(cx, format!("{} of {}: {k} times {} to the power {c}, and only the whole points count", if men { "Decathlon" } else { "Heptathlon" }, if men { "men" } else { "women" }, match kind { 'r' => format!("({b} minus the seconds)"), 'j' => format!("(the centimetres minus {b})"), _ => format!("(the metres minus {b})") }));
    if *kind == 'r' { note(cx, "For times that were measured electronically") }
    Ok(Out::Done(Expr::from(if d <= 0.0 { 0 } else { (k * d.powf(*c)).floor() as i64 })))
}

// ---------- races ----------

fn clock(s: f64) -> String {
    let s = s.round() as i64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}
pub fn forecast(cx: &mut Cx, a: &[Expr]) -> R {
    let m = |e: &Expr| Some(&e.args().first()?.as_rat()? * &unit::of(e)?.factor);
    let (Some(from), Some(to)) = (m(&a[0]), m(&a[2])) else { return cx.refuse(No::Input, "Two distances are needed") };
    let (from, to) = (from.to_f64(), to.to_f64());
    let s = match a[1].as_str().and_then(|t| t.split_once(':')) {
        // 1:45 is hours and minutes for a half marathon, and minutes and seconds for a mile
        Some((h, n)) => {
            let n = 60.0 * h.parse::<f64>().unwrap_or(0.0) + n.parse::<f64>().unwrap_or(0.0);
            let hours = n / (from / 1000.0) < 120.0;
            cx.note(say!("{t} is read as {u}", t = &a[1], u = if hours { "hours and minutes" } else { "minutes and seconds" }));
            if hours { 60.0 * n } else { n }
        }
        None => m(&a[1]).map_or(0.0, |r| r.to_f64()),
    };
    if from <= 0.0 || to <= 0.0 || s <= 0.0 { return cx.refuse(No::Input, "Distances and times have to be more than nothing") }
    if from / s > 11.0 { return cx.refuse(No::Input, "That is faster than anybody has run") }
    let t = s * (to / from).powf(1.06);
    note(cx, "The formula of Peter Riegel: the time grows with the distance to the power 1.06. It is an estimate for somebody who has trained for both distances, and best between 3 and 230 minutes");
    if s < 210.0 || t > 13800.0 { note(cx, "This is outside the times for which the formula was made") }
    Ok(Out::Done(Expr::str(clock(t))))
}

// ---------- darts and bowling ----------

/// Three darts at most, the last one in a double or the bull.
pub fn checkout(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, "Points left")?;
    let mut all: Vec<(String, i64)> = (1..=20).rev().map(|k| (format!("T{k}"), 3 * k)).collect();
    all.push(("25".into(), 25));
    all.push(("bull".into(), 50));
    all.extend((1..=20).rev().map(|k| (k.to_string(), k)));
    let ends: Vec<(String, i64)> = [20, 16, 18, 12, 10, 8, 19, 17, 14, 15, 13, 11, 9, 7, 6, 5, 4, 3, 2, 1].map(|k| (format!("D{k}"), 2 * k)).into_iter().chain([("bull".into(), 50)]).collect();
    let end = |left: i64| ends.iter().position(|e| e.1 == left);
    let one = |left: i64| all.iter().filter_map(|x| Some((end(left - x.1)?, x))).min_by_key(|x| (x.0, x.1.0.starts_with('T'))).map(|(e, x)| (e, vec![x.0.clone(), ends[e].0.clone()]));
    let way = end(n).map(|e| vec![ends[e].0.clone()]).or_else(|| one(n).map(|x| x.1)).or_else(|| all.iter().filter_map(|x| { let (e, w) = one(n - x.1)?; Some((e, [vec![x.0.clone()], w].concat())) }).min_by_key(|x| x.0).map(|x| x.1));
    let Some(way) = way else { return cx.refuse(No::Undefined, Say::raw(format!("{n} cannot be finished with three darts and a double at the end; the highest finish is 170"))) };
    note(cx, "T is the narrow ring that counts three times, D the outer one that counts twice; players choose other ways too");
    Ok(Out::Done(Expr::str(way.join(", "))))
}
/// `X X 9/ 7 2 -`: the balls of a game of bowling as numbers.
pub fn read_rolls(t: &str) -> Option<Expr> {
    let mut v: Vec<i64> = vec![];
    let t = [("strikes", "X"), ("strike", "X"), ("spare", "/"), ("gutter", "-"), ("miss", "-"), ("10", "X")].iter().fold(t.to_lowercase(), |t, (a, b)| t.replace(a, b));
    for c in t.chars() {
        match c {
            'x' | 'X' => v.push(10),
            '0'..='9' => v.push(c as i64 - 48),
            '-' => v.push(0),
            '/' => v.push(10 - *v.last().filter(|n| **n < 10)?),
            ' ' | ',' | '|' => {}
            _ => return None,
        }
    }
    (v.len() > 2).then(|| Expr::ints(v))
}
pub fn is_rolls(e: &Expr) -> bool {
    e.is_list() && (3..=21).contains(&e.len()) && (0..e.len()).all(|k| e.at(k).and_then(|x| x.as_i64()).is_some_and(|n| (0..=10).contains(&n)))
}
pub fn bowling(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<i64> = (0..a[0].len()).filter_map(|k| a[0].at(k)?.as_i64()).collect();
    let (mut at, mut sum, mut frames) = (0, 0, vec![]);
    for f in 0..10 {
        let x = v.get(at).copied();
        let two = x.zip(v.get(at + 1).copied());
        let more = v.get(at + 2).copied();
        if two.is_some_and(|(a, b)| a < 10 && a + b > 10) { return cx.refuse(No::Input, Say::raw(format!("More than ten pins in frame {}", f + 1))) }
        let n = match (x, two, more) {
            (Some(10), Some((_, b)), Some(c)) => { if f == 9 && b < 10 && b + c > 10 { return cx.refuse(No::Input, "More than ten pins with the last two balls") } at += 1; 10 + b + c }
            (_, Some((a, b)), Some(c)) if a + b == 10 => { at += 2; 10 + c }
            (_, Some((a, b)), _) if a + b < 10 => { at += 2; a + b }
            _ => return cx.refuse(No::Input, Say::raw(format!("The balls end in frame {}, and a game has ten", f + 1))),
        };
        sum += n;
        frames.push(sum.to_string());
        if f == 9 { at += match x { Some(10) => 2, _ if n >= 10 => 1, _ => 0 } }
    }
    if at != v.len() { return cx.refuse(No::Input, "There are more balls than a game has") }
    note(cx, format!("After each frame: {}", frames.join(", ")));
    Ok(Out::Done(Expr::from(sum)))
}
