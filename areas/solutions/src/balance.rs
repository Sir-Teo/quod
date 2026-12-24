//! Balanced equations.
//!
//! The atom and charge counts form a linear system. Its solutions with no negative coefficient form a cone, and the cone's
//! edges (found with the double description method, Motzkin et al. 1953) are the independent reactions. One edge: the
//! balance is unique. More: any mixture works, and all are reported.
use crate::formula::{decimal, elements, resolve, symbol, tidy, Formula};
use quod_num::{Int, Rat};

/// One set of whole-number coefficients, left side then right side.
pub type Coefficients = Vec<Int>;

#[derive(Clone, Debug)]
pub struct Balance {
    pub left: Vec<Formula>,
    pub right: Vec<Formula>,
    /// The basic balances: every balance is a mixture of these with no negative share. One: it is
    /// the only one, up to multiples. There can be more of them than `dimension()`.
    pub independent: Vec<Coefficients>,
    /// Coefficients typed with the equation: None if there were none, otherwise whether they balance.
    pub given: Option<bool>,
    /// How names and doubtful formulas were read.
    pub notes: Vec<String>,
}

impl Balance {
    pub fn is_unique(&self) -> bool {
        self.independent.len() == 1
    }

    /// How many of the basic balances are linearly independent: the size of the null space.
    pub fn dimension(&self) -> usize {
        let mut m: Vec<Vec<Rat>> = self.independent.iter().map(|r| r.iter().map(|x| Rat::from(x.clone())).collect()).collect();
        let mut rank = 0;
        for c in 0..self.left.len() + self.right.len() {
            let Some(p) = (rank..m.len()).find(|&i| !m[i][c].is_zero()) else { continue };
            m.swap(rank, p);
            let row = m[rank].clone();
            for r in m.iter_mut().skip(rank + 1).filter(|r| !r[c].is_zero()) {
                let k = &r[c] / &row[c];
                for (x, y) in r.iter_mut().zip(&row) {
                    *x = &*x - &(&k * y);
                }
            }
            rank += 1;
        }
        rank
    }

    /// The unique balance, or for several one that uses every substance.
    pub fn coefficients(&self) -> Coefficients {
        let n = self.left.len() + self.right.len();
        let sum = (0..n).map(|i| self.independent.iter().fold(Int::from(0i64), |a, r| &a + &r[i])).collect();
        primitive(sum)
    }

    /// "C3H8 + 5 O2 -> 3 CO2 + 4 H2O"; substances with coefficient 0 are left out.
    pub fn write(&self, c: &[Int]) -> String {
        let side = |f: &[Formula], c: &[Int]| {
            f.iter().zip(c).filter(|(_, n)| !n.is_zero()).map(|(f, n)| if n.is_one() { f.text.clone() } else { format!("{n} {}", f.text) }).collect::<Vec<_>>().join(" + ")
        };
        format!("{} -> {}", side(&self.left, c), side(&self.right, &c[self.left.len()..]))
    }

    /// Recounts: (symbol or "charge", left total, right total).
    pub fn recount(&self, c: &[Int]) -> Vec<(String, Rat, Rat)> {
        let total = |f: &[Formula], c: &[Int], z: Option<u8>| {
            f.iter().zip(c).fold(Rat::zero(), |a, (f, n)| {
                let k = match z {
                    Some(z) => f.atoms.get(&z).cloned().unwrap_or_else(Rat::zero),
                    None => Rat::from(f.charge),
                };
                &a + &(&k * &Rat::from(n.clone()))
            })
        };
        let k = self.left.len();
        let row = |name: String, z| (name, total(&self.left, &c[..k], z), total(&self.right, &c[k..], z));
        let mut out: Vec<_> = self.kinds().into_iter().map(|z| row(symbol(z).into(), Some(z))).collect();
        if self.left.iter().chain(&self.right).any(|f| f.charge != 0) {
            out.push(row("charge".into(), None));
        }
        out
    }

    fn kinds(&self) -> Vec<u8> {
        let mut z: Vec<u8> = self.left.iter().chain(&self.right).flat_map(|f| f.atoms.keys().copied()).collect();
        z.sort_unstable();
        z.dedup();
        z
    }
}

fn primitive(v: Vec<Int>) -> Vec<Int> {
    let g = v.iter().fold(Int::from(0i64), |a, b| a.gcd(b));
    if g.is_zero() || g.is_one() { v } else { v.iter().map(|x| x / &g).collect() }
}

/// Byte ranges of the reaction arrow, if the text has exactly one.
pub fn find_arrow(s: &str) -> Option<(usize, usize)> {
    let mut hits = Vec::new();
    let mut i = 0;
    const ARROWS: [&str; 17] = ["<==>", "<-->", "<=>", "<->", "-->", "==>", "->", "=>", "⟶", "→", "⇌", "↔", "⇄", "==", "=", " yields ", " produces "];
    while i < s.len() {
        if !s.is_char_boundary(i) {
            i += 1;
            continue;
        }
        match ARROWS.iter().find(|a| s[i..].starts_with(**a)) {
            Some(a) => {
                hits.push((i, i + a.len()));
                i += a.len();
            }
            None => i += 1,
        }
    }
    if hits.len() == 1 { Some(hits[0]) } else { None }
}

/// Splits a side on the plus signs that join substances, not the ones that are charges.
pub fn split_side(s: &str) -> Vec<String> {
    let c: Vec<char> = s.chars().collect();
    let mut out = vec![String::new()];
    for (i, &ch) in c.iter().enumerate() {
        let joins = ch == '+' && {
            let before = i.checked_sub(1).map(|j| c[j]);
            let next = c.get(i + 1).copied();
            let beyond = c[i + 1..].iter().find(|x| !x.is_whitespace()).copied();
            let raised = out.last().unwrap().rsplit('^').next().is_some_and(|t| out.last().unwrap().contains('^') && t.chars().all(|x| x.is_ascii_digit()));
            if raised || before.is_none() {
                false
            } else if before.is_some_and(char::is_whitespace) {
                true
            } else if next.is_some_and(char::is_whitespace) || next.is_none() {
                // "H+ + OH-": the next sign joins. "H2+ O2": this one does.
                !matches!(beyond, None | Some('+'))
            } else {
                !matches!(next, Some('+' | ')' | '(' | '-')) && !next.is_some_and(|n| n.is_ascii_digit() && !c[i + 1..].iter().any(|x| x.is_alphabetic()))
            }
        };
        if joins {
            out.push(String::new());
        } else {
            out.last_mut().unwrap().push(ch);
        }
    }
    out.iter().map(|s| s.trim().to_string()).collect()
}

/// "2 H2O(l)" to (2, "H2O")
pub fn split_coefficient(s: &str) -> (Option<Rat>, String) {
    let mut t = s.trim().to_string();
    for st in ["(s)", "(l)", "(g)", "(aq)", "(cr)", "(sol)"] {
        if let Some(r) = t.strip_suffix(st) {
            t = r.trim().to_string();
            break;
        }
    }
    t = t.trim_end_matches(['↑', '↓']).trim().to_string();
    let body = t.trim_start_matches(|c: char| c.is_ascii_digit() || "./".contains(c));
    let k = &t[..t.len() - body.len()];
    let n = match k.split_once('/') {
        Some((a, b)) if a.len() < 10 && b.len() < 10 => Rat::parse(k).filter(|_| !a.is_empty() && !b.is_empty()),
        _ => decimal(k).filter(|_| k.len() < 12),
    };
    match n {
        Some(n) if !n.is_zero() && !body.trim().is_empty() => (Some(n), body.trim().trim_start_matches(['*', '·']).trim().to_string()),
        _ => (None, t),
    }
}

/// Work allowance for the double description step. Real equations use a few hundred units.
const BUDGET: usize = 2_000_000;

/// Balances an equation such as "C3H8 + O2 -> CO2 + H2O", with charges, hydrates or plain names.
pub fn balance(eq: &str) -> Result<Balance, String> {
    if eq.len() > 2000 {
        return Err("The equation is longer than 2000 characters.".into());
    }
    let eq = tidy(eq);
    let (a, b) = find_arrow(&eq).ok_or("Write the equation with one arrow, for example: C3H8 + O2 -> CO2 + H2O")?;
    let mut notes = Vec::new();
    let mut given = Vec::new();
    let mut side = |s: &str, which: &str| -> Result<Vec<Formula>, String> {
        let mut out: Vec<Formula> = Vec::new();
        for p in split_side(s) {
            if p.is_empty() {
                return Err(format!("There is nothing on the {which} side, or a '+' with nothing next to it."));
            }
            let l = p.to_lowercase();
            if matches!(l.as_str(), "energy" | "heat" | "light" | "electricity") || l.ends_with(" kj") || l.ends_with(" kj/mol") {
                notes.push(format!("'{p}' isn't a substance and is left out."));
                continue;
            }
            let (k, f) = split_coefficient(&p);
            let (f, note) = resolve(&f)?;
            if out.iter().any(|g| g.atoms == f.atoms && g.charge == f.charge && g.text == f.text) {
                return Err(format!("{} is written twice on the {which} side.", f.text));
            }
            given.push(k);
            notes.extend(note);
            out.push(f);
        }
        if out.is_empty() {
            return Err(format!("There are no substances on the {which} side."));
        }
        Ok(out)
    };
    let left = side(&eq[..a], "left")?;
    let right = side(&eq[b..], "right")?;
    if let Some(f) = left.iter().find(|f| right.iter().any(|g| g.text == f.text)) {
        return Err(format!("{} is on both sides. Remove it from one side: an unchanged substance can have any coefficient.", f.text));
    }
    let n = left.len() + right.len();
    if n > 40 {
        return Err("The equation has more than 40 substances.".into());
    }
    let mut bal = Balance { left, right, independent: vec![], given: None, notes };

    // One row per element, one for charge; whole numbers after clearing fractions.
    let mut rows: Vec<(String, Vec<Int>)> = Vec::new();
    let mut push = |name: String, v: Vec<Rat>| {
        let l = v.iter().fold(Int::from(1i64), |a, x| a.lcm(x.den()));
        let l = Rat::from(l);
        rows.push((name, v.iter().map(|x| (x * &l).num().clone()).collect()));
    };
    for z in bal.kinds() {
        let v: Vec<Rat> = bal.left.iter().map(|f| (f, 1)).chain(bal.right.iter().map(|f| (f, -1))).map(|(f, s)| &f.atoms.get(&z).cloned().unwrap_or_else(Rat::zero) * &Rat::from(s)).collect();
        let (l, r) = (v.iter().any(|x| *x > Rat::zero()), v.iter().any(|x| *x < Rat::zero()));
        if l != r {
            let e = if z > 118 { symbol(z).to_string() } else { format!("{} ({})", elements()[z as usize - 1].1, symbol(z)) };
            return Err(format!("This can't balance: {e} appears only on the {} side.", if l { "left" } else { "right" }));
        }
        push(symbol(z).into(), v);
    }
    let q: Vec<Rat> = bal.left.iter().map(|f| Rat::from(f.charge)).chain(bal.right.iter().map(|f| Rat::from(-f.charge))).collect();
    if q.iter().any(|x| !x.is_zero()) {
        push("charge".into(), q);
    }

    // Double description: start with all non-negative vectors, impose one row at a time.
    let mut rays: Vec<Vec<Int>> = (0..n).map(|i| (0..n).map(|j| Int::from((i == j) as i64)).collect()).collect();
    let mut work = 0;
    for (_, row) in &rows {
        let dot = |v: &[Int]| v.iter().zip(row).fold(Int::from(0i64), |a, (x, y)| &a + &(x * y));
        let d: Vec<Int> = rays.iter().map(|r| dot(r)).collect();
        let support = |v: &[Int]| v.iter().enumerate().fold(0u64, |a, (i, x)| if x.is_zero() { a } else { a | 1 << i });
        let sup: Vec<u64> = rays.iter().map(|r| support(r)).collect();
        let mut next: Vec<Vec<Int>> = rays.iter().zip(&d).filter(|(_, d)| d.is_zero()).map(|(r, _)| r.clone()).collect();
        for (i, di) in d.iter().enumerate().filter(|(_, d)| d.signum() > 0) {
            for (j, dj) in d.iter().enumerate().filter(|(_, d)| d.signum() < 0) {
                // neighbours only: no third edge lives inside the union of the two
                work += rays.len();
                if work > BUDGET {
                    return Err("This equation has too many possible reactions to list them all.".into());
                }
                let u = sup[i] | sup[j];
                if (0..rays.len()).any(|k| k != i && k != j && sup[k] & !u == 0) {
                    continue;
                }
                let (a, b) = (dj.abs(), di.clone());
                next.push(primitive(rays[i].iter().zip(&rays[j]).map(|(x, y)| &(x * &a) + &(y * &b)).collect()));
            }
        }
        rays = next;
    }
    let used = |i: usize| rays.iter().any(|r| !r[i].is_zero());
    if let Some(i) = (0..n).find(|&i| !used(i)) {
        let f = bal.left.iter().chain(&bal.right).nth(i).unwrap();
        return Err(if rays.is_empty() {
            format!("No set of coefficients balances this: the counts of {} can't all match at once. A substance is probably missing or mistyped.", rows.iter().map(|r| r.0.as_str()).collect::<Vec<_>>().join(", "))
        } else {
            format!("This can't balance with every substance taking part: {} would need the coefficient 0. Without it: {}", f.text, bal.write(&rays[0]))
        });
    }
    // Shorter reactions first.
    rays.sort_by_key(|r| (r.iter().filter(|x| !x.is_zero()).count(), r.iter().fold(Int::from(0i64), |a, x| &a + x)));
    bal.independent = rays;
    if given.iter().any(|g| g.is_some()) {
        let k: Vec<Rat> = given.into_iter().map(|g| g.unwrap_or_else(Rat::one)).collect();
        let l = k.iter().fold(Int::from(1i64), |a, x| a.lcm(x.den()));
        let k: Vec<Int> = k.iter().map(|x| (x * &Rat::from(l.clone())).num().clone()).collect();
        bal.given = Some(bal.recount(&k).iter().all(|(_, a, b)| a == b));
    }
    Ok(bal)
}
