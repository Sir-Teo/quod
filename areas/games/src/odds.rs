//! Chances at dice games and casinos, rated players, and games that have been solved: worked out by trying every case.
use crate::small::{done, KNIGHT, LINES};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;
use std::collections::BTreeSet;

// ---------- dice ----------

/// {4, 6, 3, "high"}: four dice with six faces, of which the three highest count.
pub fn is_kept(e: &Expr) -> bool {
    matches!(e.args(), [n, f, k, w] if e.is_list() && n.as_i64().is_some_and(|n| (2..=10).contains(&n) && k.as_i64().is_some_and(|k| (1..=n).contains(&k))) && f.as_i64().is_some_and(|f| (2..=100).contains(&f)) && matches!(w.as_str(), Some("high" | "low")))
}
/// `4d6 drop lowest`, `4d6 keep highest 3`, `2d20 with advantage`, `4d6dl1`
pub fn read_kept(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let (n, rest) = t.split_once('d')?;
    let cut = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (n, f): (i64, i64) = (n.trim().parse().ok()?, rest[..cut].parse().ok()?);
    let w = rest[cut..].trim().replace("the ", "");
    let w = w.strip_suffix(" dice").or(w.strip_suffix(" die")).unwrap_or(&w).trim_start_matches("with ");
    let digits = w.trim_start_matches(|c: char| !c.is_ascii_digit());
    let k = digits.trim().split(' ').next().and_then(|k| k.parse::<i64>().ok());
    let words = w.replace(|c: char| c.is_ascii_digit(), " ").split_whitespace().collect::<Vec<_>>().join(" ");
    let (keep, which) = match &*words {
        "drop lowest" | "dropping lowest" | "dl" | "drop low" => (n - k.unwrap_or(1), "high"),
        "drop highest" | "dropping highest" | "dh" => (n - k.unwrap_or(1), "low"),
        "keep highest" | "keeping highest" | "kh" | "keep best" | "best" => (k.unwrap_or(1), "high"),
        "keep lowest" | "kl" => (k.unwrap_or(1), "low"),
        "advantage" if n == 2 && k.is_none() => (1, "high"),
        "disadvantage" if n == 2 && k.is_none() => (1, "low"),
        _ => return None,
    };
    Some(Expr::list(vec![n.into(), f.into(), keep.into(), Expr::str(which)])).filter(is_kept)
}
pub fn said_kept(e: &Expr) -> String {
    match e.args() { [n, f, k, _] if n == k => format!("{n}d{f}"), [n, f, k, w] => format!("{n}d{f}, the {}est {k} count", w.as_str().unwrap_or("")), _ => e.to_string() }
}
/// How often each sum comes, for all throws. Face after face from the one that counts most, with how many dice show it.
fn sums(cx: &mut Cx, e: &Expr) -> R<Vec<Rat>> {
    let v: Vec<i64> = e.args().iter().filter_map(Expr::as_i64).collect();
    let [n, f, keep] = v[..] else { return cx.refuse(No::Input, "This needs dice as in 4d6 drop lowest") };
    let high = e.args()[3].as_str() == Some("high");
    let (n, keep) = (n as usize, keep as usize);
    let most = keep * f as usize + 1;
    cx.spend((f as u64) * (n * n * most) as u64)?;
    // ways[dice used][sum]
    let mut ways = vec![vec![Rat::zero(); most]; n + 1];
    ways[0][0] = Rat::from(1);
    for j in 1..=f {
        let face = if high { f + 1 - j } else { j } as usize;
        for used in (0..n).rev() {
            for s in 0..most {
                if ways[used][s].is_zero() { continue }
                let mut c = Rat::from(1);
                for m in 1..=n - used {
                    c = &(&c * &Rat::from((n - used - m + 1) as i64)) / &Rat::from(m as i64);
                    let t = s + face * m.min(keep.saturating_sub(used));
                    let add = &ways[used][s] * &c;
                    ways[used + m][t] = &ways[used + m][t] + &add;
                }
            }
        }
    }
    let all = (0..n).fold(Rat::from(1), |a, _| &a * &Rat::from(f));
    Ok(ways.swap_remove(n).iter().map(|w| w / &all).collect())
}
pub fn kept_mean(cx: &mut Cx, a: &[Expr]) -> R {
    let p = sums(cx, &a[0])?;
    let mean = p.iter().enumerate().fold(Rat::zero(), |s, (k, p)| &s + &(p * &Rat::from(k as i64)));
    let best = (0..p.len()).max_by(|a, b| p[*a].cmp(&p[*b]).then(b.cmp(a))).unwrap_or(0);
    cx.note(say!("The sum that comes most often is {best}, with a chance of {c}", best, c = Expr::rat(p[best].clone())));
    done(Expr::rat(mean))
}
pub fn kept_chance(cx: &mut Cx, a: &[Expr]) -> R {
    let p = sums(cx, &a[0])?;
    done(Expr::rat(a[1].as_i64().and_then(|k| p.get(usize::try_from(k).ok()?).cloned()).unwrap_or(Rat::zero())))
}
/// Five equal dice, if those that show the most frequent face are kept each time. By how many are equal already.
pub fn yahtzee(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(rolls) = a[0].as_i64().filter(|n| (1..=20).contains(n)) else { return cx.refuse(No::Input, "Take a number of rolls from 1 to 20") };
    cx.spend(rolls as u64 * 100_000)?;
    let mut p = [0, 1, 0, 0, 0, 0].map(Rat::from);
    for _ in 0..rolls {
        let mut q = [0; 6].map(Rat::from);
        for have in 1..=5usize {
            if p[have].is_zero() { continue }
            // One die kept is as good as none
            let free = 5 - have;
            let all = 6i64.pow(free as u32);
            for t in 0..all {
                let mut n = [0; 6];
                n[0] = have;
                let mut t = t;
                for _ in 0..free { n[(t % 6) as usize] += 1; t /= 6 }
                let best = n.into_iter().max().unwrap_or(0);
                q[best] = &q[best] + &(&p[have] / &Rat::from(all));
            }
        }
        p = q;
    }
    cx.note("After each roll the dice that show the most frequent face are kept and the others are rolled again. That is the best way if nothing but a Yahtzee counts");
    done(Expr::rat(p[5].clone()))
}
/// The pass line: 7 and 11 win at once, 2, 3 and 12 lose, and any other sum has to come again before a 7.
fn pass() -> Rat {
    let ways = |s: i64| 6 - (s - 7).abs();
    [4, 5, 6, 8, 9, 10].iter().fold(Rat::frac(ways(7) + ways(11), 36), |a, s| &a + &Rat::frac(ways(*s) * ways(*s), 36 * (ways(*s) + 6)))
}
pub fn craps(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("The pass line: 7 or 11 on the first roll wins, 2, 3 or 12 loses. Any other sum has to come once more before a 7");
    done(Expr::rat(pass()))
}

// ---------- casinos ----------

const EDGES: &[(&str, &[&str], &str)] = &[
    ("European roulette", &["european roulette", "roulette", "single zero roulette", "french roulette"], "37 fields, and a number pays 35 to 1. All bets lose the same share on average. American wheels have a second zero, which makes it 1/19"),
    ("American roulette", &["american roulette", "double zero roulette"], "38 fields with two zeros, and a number pays 35 to 1. Only the bet on 0, 00, 1, 2 and 3 together is worse, with 3/38"),
    ("craps", &["craps", "craps pass line", "the pass line", "pass line"], "The pass line, which pays 1 to 1"),
];
fn edge_of(t: &str) -> Option<&'static (&'static str, &'static [&'static str], &'static str)> {
    let t = t.trim().to_lowercase();
    EDGES.iter().find(|x| x.0.to_lowercase() == t || x.1.contains(&&*t))
}
pub fn is_casino(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| edge_of(t).is_some())
}
pub fn read_casino(t: &str) -> Option<Expr> {
    edge_of(t).map(|x| Expr::str(x.0))
}
pub fn edge(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(x) = a[0].as_str().and_then(edge_of) else { return cx.refuse(No::Input, "Known here are European roulette, American roulette and craps. At blackjack it depends on the rules of the table and on how one plays") };
    let one = Rat::from(1);
    let v = match x.0 { "craps" => &one - &(&Rat::from(2) * &pass()), n => { let f = if n == "American roulette" { 38 } else { 37 }; &one - &Rat::frac(36, f) } };
    cx.note(x.2);
    cx.note(say!("Of 100 that are staked the house keeps {x} on average", x = Expr::real((&v * &Rat::from(100)).to_f64())));
    done(Expr::rat(v))
}

// ---------- solved ----------

type Solved = (&'static str, &'static [&'static str], &'static str, &'static str);
const SOLVED: &[Solved] = &[
    ("checkers", &["checkers", "draughts", "english draughts"], "nobody: it is a draw", "On the board of 8 by 8, shown by J. Schaeffer and others in Science 317 (2007) after 18 years of computing"),
    ("connect four", &["connect four", "connect 4", "four in a row"], "the one who begins", "If the first disc goes into the middle column. J. D. Allen and V. Allis, 1988"),
    ("nine men's morris", &["nine men's morris", "nine mens morris", "mill"], "nobody: it is a draw", "R. Gasser, Solving Nine Men's Morris, 1996"),
    ("gomoku", &["gomoku", "five in a row"], "the one who begins", "On 15 by 15 without rules that hold the first player back. V. Allis, 1994"),
    ("hex", &["hex"], "the one who begins", "J. Nash showed in 1949 that there is a way to win, without finding it. For boards up to 10 by 10 it is known"),
    ("chess", &["chess"], "nobody knows", "Chess is not solved, only positions with up to seven pieces are. Between strong programs nearly every game is a draw"),
    ("go", &["go"], "nobody knows", "On the board of 19 by 19 it is not solved. On 5 by 5 the one who begins wins"),
];
fn solved_of(t: &str) -> Option<&'static Solved> {
    let t = t.trim().to_lowercase().replace('\u{2019}', "'");
    SOLVED.iter().find(|x| x.1.contains(&&*t))
}
pub fn is_solved(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| solved_of(t).is_some())
}
pub fn read_solved(t: &str) -> Option<Expr> {
    solved_of(t).map(|x| Expr::str(x.0))
}
pub fn best_play(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(x) = a[0].as_str().and_then(solved_of) else { return cx.refuse(No::Input, "This game is not in the list here") };
    cx.note(x.3);
    done(Expr::str(x.2))
}

// ---------- counted ----------

fn full(b: &[u8; 9]) -> bool {
    !b.contains(&b'.') || LINES.iter().any(|l| b[l[0]] != b'.' && b[l[0]] == b[l[1]] && b[l[0]] == b[l[2]])
}
fn play(b: &mut [u8; 9], who: u8, seen: &mut BTreeSet<[u8; 9]>) -> i64 {
    seen.insert(*b);
    if full(b) { return 1 }
    let mut n = 0;
    for k in 0..9 { if b[k] == b'.' { b[k] = who; n += play(b, if who == b'X' { b'O' } else { b'X' }, seen); b[k] = b'.' } }
    n
}
pub fn crosses_games(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(20_000_000)?;
    cx.note("From the first cross to a win or a full board, counted by playing all of them. The order of the moves counts, and games that are turned or mirrored count apart");
    done(Expr::from(play(&mut [b'.'; 9], b'X', &mut BTreeSet::new())))
}
pub fn crosses_positions(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(20_000_000)?;
    let mut seen = BTreeSet::new();
    play(&mut [b'.'; 9], b'X', &mut seen);
    let turn = |b: &[u8; 9]| -> [u8; 9] { std::array::from_fn(|k| b[(2 - k % 3) * 3 + k / 3]) };
    let mirror = |b: &[u8; 9]| -> [u8; 9] { std::array::from_fn(|k| b[k / 3 * 3 + 2 - k % 3]) };
    let alike: BTreeSet<[u8; 9]> = seen.iter().map(|b| { let mut v = vec![*b]; for _ in 0..3 { v.push(turn(&v[v.len() - 1])) } v.extend(v.clone().iter().map(mirror)); v.into_iter().min().unwrap_or(*b) }).collect();
    cx.note(say!("With the empty board, and only positions that can come up in a game in which X begins. If those that are turned or mirrored count once, {n} are left", n = alike.len()));
    done(Expr::from(seen.len() as i64))
}
/// Can a knight go over all fields once? Yes from 5 by 5 on; the smaller boards have been tried.
pub fn tour_there(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| *n > 0) else { return cx.refuse(No::Input, "The side of a board is a whole number from 1 on") };
    let there = !(2..5).contains(&n);
    if n > 4 {
        cx.note(if n % 2 == 1 { "It cannot end one move away from where it began: the knight changes the colour of its field with every move, and here the number of fields is odd" } else { "There is even a tour that ends one move away from where it began" });
        if n % 2 == 1 { cx.note("It has to begin on a field with the colour of the corners, of which there is one more") }
    } else if n > 1 {
        cx.spend(1_000_000)?;
        let (mut seen, side) = (vec![false; (n * n) as usize], n);
        fn go(p: (i64, i64), left: i64, n: i64, seen: &mut [bool]) -> bool {
            left == 0 || KNIGHT.iter().map(|(a, b)| (p.0 + a, p.1 + b)).filter(|(a, b)| (0..n).contains(a) && (0..n).contains(b)).any(|q| { let k = (q.0 * n + q.1) as usize; if seen[k] { return false } seen[k] = true; let y = go(q, left - 1, n, seen); seen[k] = false; y })
        }
        let found = (0..n * n).any(|k| { seen[k as usize] = true; let y = go((k / n, k % n), n * n - 1, side, &mut seen); seen[k as usize] = false; y });
        if found { return cx.refuse(No::Unsupported, "This board could not be decided") }
        cx.note("Every way was tried");
    }
    done(Expr::bool(there))
}

// ---------- the 15 puzzle ----------

/// 16 numbers row after row, or 9 for the small one; 0 is the gap.
pub fn is_tiles(e: &Expr) -> bool {
    let v: Vec<i64> = e.args().iter().filter_map(Expr::as_i64).collect();
    let mut s = v.clone();
    s.sort_unstable();
    e.is_list() && matches!(e.len(), 9 | 16) && v.len() == e.len() && s.iter().copied().eq(0..e.len() as i64)
}
pub fn read_tiles(t: &str) -> Option<Expr> {
    let v: Option<Vec<i64>> = t.trim().trim_matches(['{', '}', '(', ')', '[', ']']).replace([',', ';', '/', '|', '\n'], " ").split_whitespace().map(|w| if matches!(w, "_" | "x" | "blank" | "empty" | "gap") { Some(0) } else { w.parse().ok() }).collect();
    v.map(Expr::ints).filter(is_tiles)
}
/// Each slide swaps the gap with a tile, and moves it one step: the order is even exactly if the gap is an even way from its place.
pub fn slides(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<usize> = a[0].args().iter().filter_map(Expr::as_i64).map(|x| x as usize).collect();
    let (n, side) = (v.len(), if v.len() == 16 { 4 } else { 3 });
    let want: Vec<usize> = v.iter().map(|x| (x + n - 1) % n).collect();
    let odd = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).filter(|(i, j)| want[*i] > want[*j]).count() % 2;
    let gap = v.iter().position(|x| *x == 0).unwrap_or(0);
    let way = (side - 1 - gap / side + side - 1 - gap % side) % 2;
    cx.note(say!("The goal is taken to be 1 to {m} in order with the gap at the end. Every slide swaps the gap with a tile and moves it by one field, so the order of the tiles and the way of the gap have to be even or odd together. {end}", m = n - 1, end = if odd == way { "Here they are" } else { "Here they are not" }));
    done(Expr::bool(odd == way))
}
