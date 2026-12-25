//! The outlines behind the maps, out of the pack that `tools/shapes.py` makes.
use crate::geodesic::P;
use quod_area::{pack, Pack};
use std::sync::OnceLock;

static SHAPES: Pack = pack!("shapes.txt");
/// Longitude first here, as in the pack.
pub type Line = Vec<P>;
pub struct Country {
    pub code: &'static str,
    pub name: &'static str,
    pub part: &'static str,
    /// Where its name stands.
    pub label: P,
    pub rings: Vec<Ring>,
}
pub struct Ring {
    pub hole: bool,
    pub line: Line,
}
pub struct Disputed {
    pub name: &'static str,
    pub note: &'static str,
    pub rings: Vec<Line>,
}
pub struct Water {
    pub name: &'static str,
    pub rank: u8,
    pub lines: Vec<Line>,
}
pub struct Town {
    pub name: &'static str,
    pub code: &'static str,
    pub rank: u8,
    pub capital: bool,
    pub at: P,
}
#[derive(Default)]
pub struct Shapes {
    pub countries: Vec<Country>,
    pub disputed: Vec<Disputed>,
    pub lakes: Vec<Water>,
    pub rivers: Vec<Water>,
    pub towns: Vec<Town>,
    /// Coasts, and borders with the numbers of both countries.
    pub coasts: Vec<Line>,
    pub borders: Vec<(Line, [usize; 2])>,
}
fn path(t: &str) -> Line {
    let (mut out, mut at, mut k) = (vec![], [0i32; 2], 0);
    let (mut v, mut shift) = (0i32, 0);
    for b in t.bytes() {
        let b = i32::from(b) - 63;
        v |= (b & 31) << shift;
        shift += 5;
        if b < 32 {
            at[k] += if v & 1 == 1 { !(v >> 1) } else { v >> 1 };
            if k == 1 { out.push(at.map(|x| f64::from(x) / 100.0)) }
            (k, v, shift) = (1 - k, 0, 0);
        }
    }
    out
}
pub fn all() -> &'static Shapes {
    static ALL: OnceLock<Shapes> = OnceLock::new();
    ALL.get_or_init(|| {
        let (mut s, mut arcs, mut used): (Shapes, Vec<Line>, Vec<Vec<usize>>) = (Shapes::default(), vec![vec![]], vec![]);
        for l in SHAPES.text().lines() {
            let f: Vec<&'static str> = l.split('\t').collect();
            let first = |k: usize| f.get(k).and_then(|t| path(t).first().copied()).unwrap_or([0.0; 2]);
            match f[0] {
                "A" => arcs.push(path(f[1])),
                "C" => {
                    used.resize(arcs.len(), vec![]);
                    let n = s.countries.len();
                    let rings = f[6].split(';').map(|r| {
                        let mut line: Line = vec![];
                        for a in r.trim_start_matches('h').split(' ').filter_map(|a| a.parse::<i32>().ok()) {
                            let k = a.unsigned_abs() as usize;
                            used[k].push(n);
                            let p = arcs[k].iter().copied();
                            if a < 0 { line.extend(p.rev().skip(usize::from(!line.is_empty()))) } else { line.extend(p.skip(usize::from(!line.is_empty()))) }
                        }
                        Ring { hole: r.starts_with('h'), line }
                    }).collect();
                    s.countries.push(Country { code: f[1], name: f[2], part: f[4], label: first(5), rings });
                }
                "D" => s.disputed.push(Disputed { name: f[1], note: f[3], rings: f[4..].iter().map(|t| path(t)).collect() }),
                "L" | "R" => { let w = Water { name: f[1], rank: f[2].parse().unwrap_or(9), lines: f[3..].iter().map(|t| path(t)).collect() }; if f[0] == "L" { s.lakes.push(w) } else { s.rivers.push(w) } }
                "T" => s.towns.push(Town { name: f[1], code: f[2], rank: f[3].trim_end_matches('c').parse().unwrap_or(9), capital: f[3].ends_with('c'), at: first(4) }),
                _ => {}
            }
        }
        for (a, u) in arcs.into_iter().zip(used) {
            match u[..] { [_] => s.coasts.push(a), [p, q] if p != q => s.borders.push((a, [p, q])), _ => {} }
        }
        s
    })
}
/// Is the place inside? By the number of crossings along its parallel.
fn inside(l: &Line, p: P) -> bool {
    let mut odd = false;
    for k in 0..l.len() {
        let (a, b) = (l[k], l[(k + 1) % l.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] { odd = !odd }
    }
    odd
}
/// The country of a place `[latitude, longitude]`, and a dispute about it.
pub fn country_at(p: P) -> (Option<&'static Country>, Option<&'static Disputed>) {
    let q = [p[1], p[0]];
    let within = |c: &&Country| c.rings.iter().filter(|r| inside(&r.line, q)).count() % 2 == 1;
    (all().countries.iter().find(within), all().disputed.iter().find(|d| d.rings.iter().any(|r| inside(r, q))))
}
