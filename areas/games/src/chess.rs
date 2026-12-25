//! Chess: positions, legal moves, check and mate, the names of openings. No move is recommended: that would take a search for
//! good moves, which is not here.
use crate::small::{board, done, field, named, KNIGHT};
use quod_area::draw::Picture;
use quod_area::{fold, pack, say, Cx, No, Pack, R};
use quod_expr::{Expr, Source};
use std::sync::Arc;

/// Pieces as letters, capitals for White, 0 for an empty field; a1 is 0, b1 is 1.
#[derive(Clone, PartialEq, Debug)]
struct Position {
    at: [u8; 64],
    white: bool,
    /// Castling that is still allowed: K, Q, k, q.
    castle: [bool; 4],
    /// The field behind a pawn that has just gone two steps.
    passed: Option<usize>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
struct Move {
    from: usize,
    to: usize,
    /// What a pawn becomes, a small letter, or 0.
    into: u8,
}
const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const LINES: [(i64, i64); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
fn step(k: usize, d: (i64, i64)) -> Option<usize> {
    let (x, y) = ((k % 8) as i64 + d.0, (k / 8) as i64 + d.1);
    ((0..8).contains(&x) && (0..8).contains(&y)).then_some((y * 8 + x) as usize)
}
fn name(k: usize) -> String {
    named(((k % 8) as i64, (k / 8) as i64))
}
impl Position {
    /// Forsyth-Edwards notation. What stands behind the position itself may be missing.
    fn fen(t: &str) -> Option<Position> {
        let w: Vec<&str> = t.split_whitespace().collect();
        let mut at = [0; 64];
        let rows: Vec<&str> = w.first()?.split('/').collect();
        if rows.len() != 8 || w.len() > 6 { return None }
        for (r, row) in rows.iter().enumerate() {
            let mut c = 0;
            for b in row.bytes() {
                if (b'1'..=b'8').contains(&b) { c += usize::from(b - b'0') } else if b"pnbrqkPNBRQK".contains(&b) && c < 8 { at[(7 - r) * 8 + c] = b; c += 1 } else { return None }
            }
            if c != 8 { return None }
        }
        let white = match w.get(1) { None | Some(&"w") => true, Some(&"b") => false, _ => return None };
        let rights = w.get(2).copied().unwrap_or("-");
        if !rights.bytes().all(|b| b"KQkq-".contains(&b)) { return None }
        // Whoever castles has king and rook at home
        let home = |k: usize, r: usize, a: u8, b: u8| at[k] == a && at[r] == b;
        let castle = [rights.contains('K') && home(4, 7, b'K', b'R'), rights.contains('Q') && home(4, 0, b'K', b'R'), rights.contains('k') && home(60, 63, b'k', b'r'), rights.contains('q') && home(60, 56, b'k', b'r')];
        let passed = match w.get(3) { None | Some(&"-") => None, Some(t) => { let (x, y) = field(t)?; let k = (y * 8 + x) as usize; if y != if white { 5 } else { 2 } || at[k] != 0 { return None } Some(k) } };
        let p = Position { at, white, castle, passed };
        let kings = |k: u8| at.iter().filter(|x| **x == k).count() == 1;
        let pawns = at[..8].iter().chain(&at[56..]).any(|x| matches!(x, b'p' | b'P'));
        // Whoever has just moved cannot have left the king in check
        (kings(b'K') && kings(b'k') && !pawns && !p.attacked(p.king(!white), white)).then_some(p)
    }
    fn king(&self, white: bool) -> usize {
        self.at.iter().position(|x| *x == if white { b'K' } else { b'k' }).unwrap_or(0)
    }
    /// Could this side take on that field?
    fn attacked(&self, k: usize, white: bool) -> bool {
        let own = |p: u8| if white { p.to_ascii_uppercase() } else { p };
        let at = |d: (i64, i64)| step(k, d).map_or(0, |f| self.at[f]);
        let back = if white { -1 } else { 1 };
        if [(-1, back), (1, back)].into_iter().any(|d| at(d) == own(b'p')) || KNIGHT.into_iter().any(|d| at(d) == own(b'n')) || LINES.into_iter().any(|d| at(d) == own(b'k')) { return true }
        LINES.iter().enumerate().any(|(n, d)| {
            let mut f = step(k, *d);
            while let Some(x) = f { if self.at[x] != 0 { return self.at[x] == own(b'q') || self.at[x] == own(if n < 4 { b'r' } else { b'b' }) } f = step(x, *d) }
            false
        })
    }
    fn moves(&self) -> Vec<Move> {
        let mut v = vec![];
        for from in 0..64 { if self.at[from] != 0 && self.at[from].is_ascii_uppercase() == self.white { self.of(from, &mut v) } }
        v.retain(|m| { let q = self.after(*m); !q.attacked(q.king(self.white), !self.white) });
        v
    }
    /// The moves of one piece, without asking whether the own king is safe then.
    fn of(&self, from: usize, v: &mut Vec<Move>) {
        let foe = |k: usize| self.at[k] != 0 && self.at[k].is_ascii_uppercase() != self.white;
        let mut put = |to: usize, into: u8| v.push(Move { from, to, into });
        let p = self.at[from].to_ascii_lowercase();
        match p {
            b'p' => {
                let up = if self.white { 1 } else { -1 };
                let mut go = |to: usize| if to / 8 == 0 || to / 8 == 7 { b"qrbn".iter().for_each(|x| put(to, *x)) } else { put(to, 0) };
                if let Some(a) = step(from, (0, up)).filter(|k| self.at[*k] == 0) {
                    go(a);
                    if from / 8 == if self.white { 1 } else { 6 } { if let Some(b) = step(a, (0, up)).filter(|k| self.at[*k] == 0) { go(b) } }
                }
                for s in [-1, 1] { if let Some(a) = step(from, (s, up)).filter(|k| foe(*k) || self.passed == Some(*k)) { go(a) } }
            }
            b'n' => KNIGHT.iter().filter_map(|d| step(from, *d)).filter(|k| self.at[*k] == 0 || foe(*k)).for_each(|k| put(k, 0)),
            b'k' => {
                LINES.iter().filter_map(|d| step(from, *d)).filter(|k| self.at[*k] == 0 || foe(*k)).for_each(|k| put(k, 0));
                let (h, r) = if self.white { (4, 0) } else { (60, 2) };
                let free = |a: &[usize]| a.iter().all(|k| self.at[*k] == 0);
                let safe = |a: &[usize]| a.iter().all(|k| !self.attacked(*k, !self.white));
                if from == h && self.castle[r] && free(&[h + 1, h + 2]) && safe(&[h, h + 1, h + 2]) { put(h + 2, 0) }
                if from == h && self.castle[r + 1] && free(&[h - 1, h - 2, h - 3]) && safe(&[h, h - 1, h - 2]) { put(h - 2, 0) }
            }
            _ => {
                let lines = match p { b'r' => &LINES[..4], b'b' => &LINES[4..], _ => &LINES[..] };
                for d in lines { let mut f = step(from, *d); while let Some(k) = f { if self.at[k] == 0 || foe(k) { put(k, 0) } if self.at[k] != 0 { break } f = step(k, *d) } }
            }
        }
    }
    fn after(&self, m: Move) -> Position {
        let mut q = self.clone();
        let p = std::mem::take(&mut q.at[m.from]);
        let small = p.to_ascii_lowercase();
        if small == b'p' && self.passed == Some(m.to) { q.at[m.from / 8 * 8 + m.to % 8] = 0 }
        q.at[m.to] = if m.into == 0 { p } else if self.white { m.into.to_ascii_uppercase() } else { m.into };
        if small == b'k' && m.from.abs_diff(m.to) == 2 { let (a, b) = if m.to > m.from { (m.to + 1, m.to - 1) } else { (m.to - 2, m.to + 1) }; q.at[b] = std::mem::take(&mut q.at[a]) }
        for (k, corner) in [(0, 7), (1, 0), (2, 63), (3, 56)] { if [m.from, m.to].iter().any(|f| *f == corner || *f == [4, 60][k / 2]) { q.castle[k] = false } }
        q.passed = (small == b'p' && m.from.abs_diff(m.to) == 16).then(|| (m.from + m.to) / 2);
        q.white = !self.white;
        q
    }
    fn in_check(&self) -> bool {
        self.attacked(self.king(self.white), !self.white)
    }
    /// As it is written down: Nf3, exd5, O-O, e8=Q+, Qxf7#.
    fn written(&self, m: Move, all: &[Move]) -> String {
        let p = self.at[m.from].to_ascii_uppercase();
        let takes = if self.at[m.to] != 0 || p == b'P' && m.from % 8 != m.to % 8 { "x" } else { "" };
        let mut t = if p == b'K' && m.from.abs_diff(m.to) == 2 { if m.to > m.from { "O-O".into() } else { "O-O-O".into() } } else if p == b'P' {
            let from = name(m.from);
            format!("{}{takes}{}{}", if takes.is_empty() { "" } else { &from[..1] }, name(m.to), if m.into == 0 { String::new() } else { format!("={}", m.into.to_ascii_uppercase() as char) })
        } else {
            let same: Vec<&Move> = all.iter().filter(|o| o.to == m.to && o.from != m.from && self.at[o.from] == self.at[m.from]).collect();
            let n = name(m.from);
            let which = if same.is_empty() { "" } else if same.iter().all(|o| o.from % 8 != m.from % 8) { &n[..1] } else if same.iter().all(|o| o.from / 8 != m.from / 8) { &n[1..] } else { &n[..] };
            format!("{}{which}{takes}{}", p as char, name(m.to))
        };
        let q = self.after(m);
        if q.in_check() { t.push(if q.moves().is_empty() { '#' } else { '+' }) }
        t
    }
    /// A move as people write it, or the word that is wrong.
    fn read(&self, w: &str) -> Option<Move> {
        let bare = |t: &str| t.trim_end_matches(['+', '#', '!', '?']).replace(['x', '=', ':'], "").replace('0', "O");
        let all = self.moves();
        let want = bare(w);
        let long = |m: &&Move| { let t = format!("{}{}{}", name(m.from), name(m.to), if m.into == 0 { String::new() } else { (m.into as char).to_string() }); t == want.to_lowercase().replace('-', "") };
        // "Nge2" and "N1e2" say more than is needed, and that is allowed
        let more = |m: &&Move| { let (p, n) = (self.at[m.from].to_ascii_uppercase() as char, name(m.from)); p != 'P' && [&n[..1], &n[1..], &n[..]].iter().any(|s| format!("{p}{s}{}", name(m.to)) == want) };
        all.iter().find(|m| bare(&self.written(**m, &all)) == want).or_else(|| all.iter().find(long)).or_else(|| all.iter().find(more)).copied()
    }
    fn text(&self) -> String {
        let row = |r: usize| { let mut t = String::new(); let mut gap = 0; for c in 0..8 { let p = self.at[r * 8 + c]; if p == 0 { gap += 1 } else { if gap > 0 { t += &gap.to_string() } gap = 0; t.push(p as char) } } if gap > 0 { t += &gap.to_string() } t };
        let rights: String = "KQkq".chars().zip(self.castle).filter(|x| x.1).map(|x| x.0).collect();
        // A field to take in passing is only named if a pawn stands ready for it
        let passed = self.passed.filter(|k| self.moves().iter().any(|m| m.to == *k && self.at[m.from].eq_ignore_ascii_case(&b'p')));
        format!("{} {} {} {}", (0..8).rev().map(row).collect::<Vec<_>>().join("/"), if self.white { "w" } else { "b" }, if rights.is_empty() { "-" } else { &rights }, passed.map_or("-".into(), name))
    }
}
fn start() -> Position {
    Position::fen(START).unwrap_or(Position { at: [0; 64], white: true, castle: [false; 4], passed: None })
}
/// The words of "1. e4 e5 2. Nf3" that are moves.
fn words(t: &str) -> Vec<&str> {
    t.split(|c: char| c.is_whitespace() || c == ',').map(|w| w.rsplit_once('.').map_or(w, |x| x.1)).filter(|w| !w.is_empty() && !w.bytes().all(|b| b.is_ascii_digit()) && !matches!(*w, "1-0" | "0-1" | "1/2-1/2" | "*")).collect()
}
fn like_a_move(w: &str) -> bool {
    let b = w.trim_end_matches(['+', '#', '!', '?']);
    let castles = matches!(b, "O-O" | "O-O-O" | "0-0" | "0-0-0");
    let core = b.trim_start_matches(['K', 'Q', 'R', 'B', 'N']);
    let core = core.split('=').next().unwrap_or("");
    castles || (2..=5).contains(&core.len()) && core.bytes().all(|b| matches!(b, b'a'..=b'h' | b'1'..=b'8' | b'x' | b'-')) && field(&core[core.len() - 2..]).is_some()
}
/// Plays the moves from the beginning; the second is the first word that is no legal move.
fn played(t: &str) -> Result<Position, String> {
    words(t).into_iter().try_fold(start(), |p, w| p.read(w).map(|m| p.after(m)).ok_or_else(|| w.to_string()))
}
pub fn is_position(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t == "start" || Position::fen(t).is_some() || is_line(t))
}
/// Moves in a row, legal or not: what is wrong is said when it is asked for.
fn is_line(t: &str) -> bool {
    let w = words(t);
    !w.is_empty() && w.len() <= 600 && w.iter().all(|w| like_a_move(w))
}
pub fn read_position(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches('"').trim_end_matches('?');
    let low = t.to_lowercase();
    let low = low.trim_end_matches(" in chess").trim_end_matches(" of chess");
    if matches!(low, "the starting position" | "starting position" | "the start" | "start" | "start position" | "the beginning" | "initial position" | "beginning") { return Some(Expr::str("start")) }
    let t = t.strip_prefix("after ").or(t.strip_prefix("fen ")).unwrap_or(t);
    // "e4" alone is a field and also a first move; "e2 to e4" is nothing here
    (Position::fen(t).is_some() || is_line(t)).then(|| Expr::str(t))
}
/// Moves that stand alone as a question: with a number in front, or several of them with a piece among them.
pub fn read_game(t: &str) -> Option<Expr> {
    let numbered = t.trim_start().starts_with("1.") && t.trim_start()[2..].trim_start().starts_with(|c: char| c.is_ascii_alphabetic());
    let fen = t.matches('/').count() == 7 && Position::fen(t.trim()).is_some();
    let line = is_line(t) && (numbered || words(t).len() > 2 && t.contains(['N', 'B', 'Q', 'O']));
    (fen || line).then(|| Expr::str(t.trim()))
}
fn of(cx: &mut Cx, e: &Expr) -> R<Position> {
    let t = e.as_str().unwrap_or("");
    if t == "start" { return Ok(start()) }
    if let Some(p) = Position::fen(t) { return Ok(p) }
    cx.spend(20_000 * words(t).len() as u64)?;
    match played(t) { Ok(p) => Ok(p), Err(w) => cx.refuse(No::Input, say!("{w} is no legal move at its place. Write moves as in 1. e4 e5 2. Nf3, or give the position in the notation FEN", w)) }
}
fn side(white: bool) -> &'static str {
    if white { "White" } else { "Black" }
}
pub fn status(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    let (n, check) = (p.moves().len(), p.in_check());
    let bare = p.at.iter().filter(|x| !matches!(x, 0 | b'k' | b'K')).count();
    let light = p.at.iter().all(|x| matches!(x, 0 | b'k' | b'K' | b'n' | b'N' | b'b' | b'B'));
    let t = match (n, check) { (0, true) => format!("checkmate, {} has won", side(!p.white)), (0, false) => "stalemate, a draw".into(), _ if light && bare < 2 => "a draw, because no mate is possible any more".into(), (_, true) => format!("{} is to move and in check", side(p.white)), _ => format!("{} is to move", side(p.white)) };
    if n > 0 { cx.note(say!("There are {n} legal moves", n)) }
    done(Expr::str(t))
}
pub fn legal(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    let all = p.moves();
    if all.is_empty() { cx.note(if p.in_check() { "It is checkmate" } else { "It is stalemate" }) } else { cx.note(say!("{n} legal moves of {s}. Which of them is good is not said here: Quod has no search for the best move", n = all.len(), s = side(p.white))) }
    let mut v: Vec<String> = all.iter().map(|m| p.written(*m, &all)).collect();
    v.sort();
    done(Expr::list(v.into_iter().map(Expr::str).collect()))
}
pub fn notation(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    done(Expr::str(p.text()))
}
/// How many ways the game can go on for so many half moves.
pub fn perft(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    let Some(d) = a[1].as_i64().filter(|d| (0..=4).contains(d)) else { return cx.refuse(No::Input, "Take a number of half moves from 0 to 4. After that there are too many to count here") };
    fn go(cx: &mut Cx, p: &Position, d: i64) -> R<i64> {
        if d == 0 { return Ok(1) }
        let v = p.moves();
        cx.spend(300 * v.len() as u64 + 300)?;
        if d == 1 { return Ok(v.len() as i64) }
        v.into_iter().try_fold(0, |s, m| Ok(s + go(cx, &p.after(m), d - 1)?))
    }
    cx.note("Counted by playing every legal move. A half move is a move of one side");
    let n = go(cx, &p, d)?;
    done(Expr::from(n))
}
/// Different positions after so many half moves. A right to take in passing counts only where a pawn can use it.
pub fn positions(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[1])?;
    let Some(d) = a[0].as_i64().filter(|d| (0..=3).contains(d)) else { return cx.refuse(No::Input, "Take a number of half moves from 0 to 3. After that there are too many to compare here") };
    let mut now = vec![p];
    for _ in 0..d {
        let mut seen = std::collections::BTreeSet::new();
        let mut next = vec![];
        for p in &now {
            let v = p.moves();
            cx.spend(1500 * v.len() as u64 + 300)?;
            for m in v { let q = p.after(m); if seen.insert(q.text()) { next.push(q) } }
        }
        now = next;
    }
    cx.note("A half move, or ply, is a move of one side. Positions that come up in several ways count once");
    done(Expr::from(now.len() as i64))
}
fn mates(p: &Position, m: Move) -> bool {
    let q = p.after(m);
    q.in_check() && q.moves().is_empty()
}
/// The first moves after which nothing helps any more.
pub fn mate_in(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    let Some(n) = a[1].as_i64().filter(|n| (1..=2).contains(n)) else { return cx.refuse(No::Input, "Mates in 1 or 2 moves are looked for here") };
    let all = p.moves();
    if all.is_empty() { return cx.refuse(No::Undefined, "The game is over in this position") }
    let mut v = vec![];
    for m in &all {
        cx.spend(10_000)?;
        let mut good = mates(&p, *m);
        // A mate in 2: whatever the other side answers, a mate in 1 follows
        if !good && n == 2 {
            let q = p.after(*m);
            let back = q.moves();
            good = !back.is_empty();
            for r in back {
                cx.spend(300_000)?;
                let s = q.after(r);
                if !s.moves().into_iter().any(|m| mates(&s, m)) { good = false; break }
            }
        }
        if good { v.push(p.written(*m, &all)) }
    }
    v.sort();
    let s = side(p.white);
    if v.is_empty() { cx.note(say!("{s} is to move and has no mate in {n}", s, n)) } else { cx.note(say!("{s} is to move. Every legal move and every answer was tried", s)) }
    done(Expr::list(v.into_iter().map(Expr::str).collect()))
}
/// A piece with its middle in the field at `at`. Black is filled, White has an outline and a light inside.
pub fn piece(mut p: Picture, k: u8, white: bool, at: [f64; 2]) -> Picture {
    // Half of the outline from the foot upwards, in hundredths of a field; the other half is its mirror
    let half: &[(f64, f64)] = match k {
        b'p' => &[(24., 14.), (24., 22.), (12., 30.), (8., 50.), (13., 55.), (13., 66.), (0., 74.)],
        b'r' => &[(28., 14.), (28., 24.), (18., 30.), (18., 62.), (27., 66.), (27., 84.), (17., 84.), (17., 76.), (7., 76.), (7., 84.), (0., 84.)],
        b'b' => &[(28., 14.), (28., 22.), (12., 28.), (10., 40.), (20., 52.), (17., 66.), (4., 80.), (4., 88.), (0., 90.)],
        b'q' => &[(28., 14.), (28., 24.), (22., 32.), (24., 42.), (38., 78.), (20., 58.), (16., 86.), (6., 60.), (0., 90.)],
        b'k' => &[(28., 14.), (28., 24.), (22., 30.), (34., 52.), (28., 66.), (10., 64.), (4., 60.), (4., 74.), (12., 74.), (12., 82.), (4., 82.), (4., 92.), (0., 92.)],
        _ => &[],
    };
    let mut v: Vec<[f64; 2]> = half.iter().map(|(x, y)| [50. - x, *y]).chain(half.iter().rev().map(|(x, y)| [50. + x, *y])).collect();
    if k == b'n' { v = vec![[24., 14.], [24., 22.], [34., 30.], [44., 50.], [30., 44.], [20., 48.], [18., 56.], [34., 76.], [38., 88.], [46., 80.], [62., 74.], [72., 56.], [74., 34.], [78., 22.], [78., 14.]] }
    v.iter_mut().for_each(|q| *q = [at[0] + q[0] / 100., at[1] + q[1] / 100.]);
    let close = v.iter().copied().chain(v.first().copied()).collect::<Vec<_>>();
    p = p.area(v, if white { "ground" } else { "ink" });
    if white { p = p.line(close, "ink", 1.3) }
    p
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let p = of(cx, &a[0])?;
    let mut b = board(8);
    for k in 0..64 { if p.at[k] != 0 { b = piece(b, p.at[k].to_ascii_lowercase(), p.at[k].is_ascii_uppercase(), [(k % 8) as f64, (k / 8) as f64]) } }
    cx.note(say!("{s} is to move. White begins below", s = side(p.white)));
    done(b.say(say!("A chessboard, from the upper row down: {t}", t = p.text())).done())
}

// ---------- one piece on an empty board ----------

pub fn is_piece(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| kind(t).is_some())
}
fn kind(t: &str) -> Option<(u8, &'static str)> {
    [(b'n', "knight"), (b'b', "bishop"), (b'r', "rook"), (b'q', "queen"), (b'k', "king")].into_iter().find(|x| x.1 == t)
}
pub fn read_piece(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = match t.as_str() { "castle" => "rook", "horse" => "knight", t => t }.trim_start_matches("a ").trim_start_matches("the ");
    kind(t).map(|k| Expr::str(k.1))
}
fn reached(e: &Expr, from: &Expr) -> (u8, usize, Vec<usize>) {
    let k = e.as_str().and_then(kind).map_or(b'k', |k| k.0);
    let f = from.as_str().and_then(field).map_or(0, |(x, y)| (y * 8 + x) as usize);
    let mut p = Position { at: [0; 64], white: true, castle: [false; 4], passed: None };
    p.at[f] = k.to_ascii_uppercase();
    let mut v = vec![];
    p.of(f, &mut v);
    (k, f, v.into_iter().map(|m| m.to).collect())
}
pub fn reach(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, _, mut v) = reached(&a[0], &a[1]);
    v.sort_unstable();
    cx.note(say!("{n} fields, on an empty board", n = v.len()));
    done(Expr::list(v.into_iter().map(|k| Expr::str(name(k))).collect()))
}
pub fn reach_picture(_: &mut Cx, a: &[Expr]) -> R {
    let (k, f, v) = reached(&a[0], &a[1]);
    let mut b = piece(board(8), k, false, [(f % 8) as f64, (f / 8) as f64]);
    for q in &v { b = b.disc([(q % 8) as f64 + 0.5, (q / 8) as f64 + 0.5], 0.16, "good") }
    done(b.say(say!("A {p} on {f} and the fields that it can go to: {v}", p = a[0].as_str().unwrap_or(""), f = name(f), v = v.iter().map(|k| name(*k)).collect::<Vec<_>>().join(", "))).done())
}

// ---------- openings ----------

static OPENINGS: Pack = pack!("openings.txt");
fn openings(cx: &mut Cx) -> impl Iterator<Item = (&'static str, &'static str, &'static str)> + Clone {
    let mut s = Source::new("Lichess", "chess openings, names and moves");
    (s.licence, s.retrieved) = ("CC0 1.0".into(), "2026-12-25".into());
    cx.source(Arc::new(s));
    OPENINGS.text().lines().filter_map(|l| { let mut c = l.split('\t'); Some((c.next()?, c.next()?, c.next()?)) })
}
/// Which opening these moves are: the longest line of the list that they begin with, or that reaches the same position.
pub fn opening(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let given = words(t);
    if t == "start" || !is_line(t) || given.is_empty() { return cx.refuse(No::Input, "Give the moves from the beginning, as in 1. e4 c5") }
    of(cx, &a[0])?;
    let (mut p, mut line) = (start(), vec![]);
    for w in given.iter().take(40) { if let Some(m) = p.read(w) { let all = p.moves(); line.push(p.written(m, &all).trim_end_matches(['+', '#']).to_string()); p = p.after(m) } }
    let line = line.join(" ");
    cx.spend(2_000_000)?;
    let plain = |t: &str| words(t).iter().map(|w| w.trim_end_matches(['+', '#'])).collect::<Vec<_>>().join(" ");
    let best = openings(cx).filter(|(_, _, m)| { let m = plain(m); line == m || line.starts_with(&format!("{m} ")) }).max_by_key(|x| words(x.2).len());
    let Some((eco, n, m)) = best else { return cx.refuse(No::Undefined, "These first moves have no name in the list here") };
    let k = words(m).len();
    if k < given.len() { cx.note(say!("By its first moves, {m}. What follows has no name of its own in the list", m)) }
    cx.note(say!("Code {eco} in the Encyclopaedia of Chess Openings", eco));
    done(Expr::str(n))
}
pub fn is_opening(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t.len() > 2 && t.len() < 120 && t.contains(char::is_alphabetic))
}
pub fn read_opening(t: &str) -> Option<Expr> {
    let low = t.trim().trim_matches('"').to_lowercase();
    let low = low.strip_prefix("the ").unwrap_or(&low);
    // Every name of an opening has one of these words, or is one of the few that go without
    let known = ["defense", "defence", "opening", "gambit", "attack", "game", "system", "variation"].iter().any(|w| low.split(' ').any(|x| x == *w)) || ["ruy lopez", "sicilian", "caro-kann", "caro kann", "najdorf", "catalan", "london", "queen's indian", "king's indian", "nimzo-indian", "grunfeld", "grünfeld", "benoni", "dutch", "french", "scandinavian", "pirc", "alekhine", "english"].contains(&low);
    (known && low.split(' ').count() < 9).then(|| Expr::str(low))
}
pub fn opening_moves(cx: &mut Cx, a: &[Expr]) -> R {
    let plain = |t: &str| fold(t).replace("defence", "defense").replace(['\'', '\u{2019}', ':', ','], "").replace('-', " ");
    let want = plain(a[0].as_str().unwrap_or(""));
    let want = match want.as_str() { "spanish opening" | "spanish game" | "spanish" => "ruy lopez".into(), "giuoco piano" => "italian game giuoco piano".into(), "london" => "london system".into(), "catalan" => "catalan opening".into(), _ => want };
    cx.spend(2_000_000)?;
    let all = openings(cx);
    let hit = |f: &dyn Fn(&str) -> bool| all.clone().filter(|x| f(&plain(x.1))).min_by_key(|x| (words(x.2).len(), x.1.len()));
    let has = |n: &str| want.split(' ').all(|w| n.split(' ').any(|x| x == w));
    let Some((eco, n, m)) = hit(&|n| n == want).or_else(|| hit(&|n| n == format!("{want} defense") || n == format!("{want} opening") || n == format!("{want} game"))).or_else(|| hit(&|n| n.starts_with(&want))).or_else(|| hit(&has)) else { return cx.refuse(No::Input, say!("There is no opening of the name {t} in the list here", t = a[0].as_str().unwrap_or(""))) };
    let more = all.clone().filter(|x| x.1.starts_with(n) && x.1 != n).count();
    cx.note(say!("{n}, code {eco}", n, eco));
    if more > 0 { cx.note(say!("{k} variations of it have names of their own", k = more)) }
    done(Expr::str(m))
}
