//! Langton's ant, also with more than two colours: at each colour a letter says whether it turns to the right or to the left.
use crate::tool::{away, done, rule, whole};
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use std::collections::HashMap;

pub fn is_turns(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| (2..=12).contains(&t.len()) && t.chars().all(|c| matches!(c, 'L' | 'R')))
}
pub fn read_turns(t: &str) -> Option<Expr> {
    Some(Expr::str(t.trim())).filter(is_turns)
}
pub struct Ant { pub at: (i32, i32), way: usize, pub floor: HashMap<(i32, i32), u8> }
/// Up, right, down, left; y grows upwards.
const WAYS: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
pub fn walk(turns: &str, steps: i64) -> Ant {
    let turns = turns.as_bytes();
    let mut a = Ant { at: (0, 0), way: 0, floor: HashMap::new() };
    for _ in 0..steps {
        let c = a.floor.entry(a.at).or_insert(0);
        a.way = (a.way + if turns[*c as usize] == b'R' { 1 } else { 3 }) % 4;
        *c = (*c + 1) % turns.len() as u8;
        a.at = (a.at.0 + WAYS[a.way].0, a.at.1 + WAYS[a.way].1);
    }
    a
}
const LONGEST: i64 = 50_000;
pub fn play(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = a[0].as_str() else { return cx.refuse(No::Input, "The turns are letters, such as RL") };
    if t == "RL" {
        cx.note("On a white square the ant turns right, on a dark one left. It changes the colour of the square and goes one ahead");
        cx.note("After about 10,000 steps without any order it begins to build a road that repeats itself every 104 steps");
    } else {
        cx.note(say!("The letters say how it turns on each of the {n} colours, one after the other. Each visit changes a square to the next colour", n = t.len()));
    }
    let dial = |x: Expr| Expr::call("LangtonAntAt", vec![x, a[0].clone()]);
    cx.note("The triangle beside the slider plays it, the arrow keys go 20 steps at a time");
    let knob = Expr::list(vec![Expr::list(vec![Expr::sym("t"), Expr::from(200), Expr::str("steps")]), Expr::from(0), Expr::from(12_000), Expr::from(20)]);
    done(Expr::call("Manipulate", vec![dial(Expr::sym("t")), knob]))
}
/// What the floor looks like after so many steps.
pub fn at(cx: &mut Cx, a: &[Expr]) -> R {
    let t = whole(cx, &a[0], 0, LONGEST, "The number of steps")?;
    let Some(turns) = a[1].as_str().filter(|_| is_turns(&a[1])) else { return cx.refuse(No::Input, "The turns are 2 to 12 letters R and L, such as RL") };
    cx.spend(300_000 + 10 * t as u64)?;
    let ant = walk(turns, t);
    // The picture does not become smaller than 21 squares, so that the first steps can be followed
    let b = ant.floor.keys().chain([&ant.at]).fold([-10, -10, 10, 10], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
    // Always as high as wide, so that nothing below jumps while it plays
    let half = (b[2] - b[0]).max(b[3] - b[1]) as f64 / 2.0 + 0.5;
    let [across, up] = [(b[0] + b[2]) as f64 / 2.0, (b[1] + b[3]) as f64 / 2.0].map(|m| [m - half, m + half]);
    let mut p = Picture::new(across, up);
    let shades = ["ink", "series1", "series2", "series3", "series4", "series5", "series6", "series7", "series8", "dim", "tint1"];
    let mut dark: Vec<(&(i32, i32), &u8)> = ant.floor.iter().filter(|c| *c.1 > 0).collect();
    dark.sort_unstable();
    for ((x, y), c) in &dark {
        let (x, y) = (*x as f64, *y as f64);
        // Later colours are smaller squares too, so that they can be told apart without colour
        let r = 0.48 - 0.03 * (**c as f64 - 1.0);
        p = p.area([[x - r, y - r], [x + r, y - r], [x + r, y + r], [x - r, y + r]], shades[(**c as usize - 1) % shades.len()]);
    }
    let (x, y) = (ant.at.0 as f64, ant.at.1 as f64);
    let (dx, dy) = (WAYS[ant.way].0 as f64, WAYS[ant.way].1 as f64);
    let size = 0.45f64.max((b[2] - b[0]) as f64 / 60.0);
    p = p.area([[x + dx * size, y + dy * size], [x - dx * size - dy * size * 0.8, y - dy * size + dx * size * 0.8], [x - dx * size + dy * size * 0.8, y - dy * size - dx * size * 0.8]], "bad");
    done(p.say(say!("Steps: {t}. Dark squares: {n}. Seen from where it began, the ant stands {place}", t, n = dark.len(), place = away(ant.at.0 as i64, ant.at.1 as i64))).done())
}
/// How many squares are not white after so many steps.
pub fn dark(cx: &mut Cx, a: &[Expr]) -> R {
    let t = whole(cx, &a[0], 0, 1_000_000, "The number of steps")?;
    let Some(turns) = a[1].as_str().filter(|_| is_turns(&a[1])) else { return cx.refuse(No::Input, "The turns are 2 to 12 letters R and L, such as RL") };
    cx.spend(10 * t as u64)?;
    cx.note("Counted on a floor that was all white. The square under the ant counts too");
    done(Expr::from(walk(turns, t).floor.values().filter(|c| **c > 0).count() as i64))
}
/// The road of 104 steps, and what is known of it.
pub fn highway(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(1)?;
    done(Expr::str("On a floor that is all white it does: for about 10,000 steps it seems to wander, and then it builds a straight road for ever, the same 104 steps again and again. From every floor with a few dark squares it runs away without end. That the road comes in the end from each of them was long believed, and is false: in December 2026 a floor with 741 dark squares was found from which it never does. Try: langton's ant after 11000 steps"))
}
/// Where the ant is after so many steps.
pub fn place(cx: &mut Cx, a: &[Expr]) -> R {
    let t = whole(cx, &a[0], 0, 1_000_000, "The number of steps")?;
    let Some(turns) = a[1].as_str().filter(|_| is_turns(&a[1])) else { return cx.refuse(No::Input, "The turns are 2 to 12 letters R and L, such as RL") };
    cx.spend(10 * t as u64)?;
    let ant = walk(turns, t);
    cx.note(say!("Seen from its first square: {place}. It begins facing up and looks {way} now", place = away(ant.at.0 as i64, ant.at.1 as i64), way = ["up", "to the right", "down", "to the left"][ant.way]));
    done(Expr::list(vec![rule("to the right", Expr::from(ant.at.0 as i64)), rule("up", Expr::from(ant.at.1 as i64))]))
}
