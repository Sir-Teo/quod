//! Reads SMILES (Weininger 1988): chains, branches, rings, charges, atoms in brackets, aromatic atoms in small letters. Small
//! letters are turned into single and double bonds at once, so that hydrogen is counted from valences alone.

pub struct Atom {
    pub symbol: &'static str,
    pub charge: i64,
    /// Hydrogen that the text leaves out, or says in brackets.
    pub h: i64,
    aromatic: bool,
    bracket: bool,
}
pub struct Mol {
    pub atoms: Vec<Atom>,
    /// Two places and 1, 2 or 3.
    pub bonds: Vec<(usize, usize, u8)>,
    /// The text says which side is in front, or which side of a double bond something is on.
    pub stereo: bool,
}
/// Symbols with the names that the area of the elements has.
pub const ELEMENTS: &[(&str, &str)] = &[
    ("H", "hydrogen"), ("Li", "lithium"), ("B", "boron"), ("C", "carbon"), ("N", "nitrogen"), ("O", "oxygen"), ("F", "fluorine"), ("Na", "sodium"), ("Mg", "magnesium"), ("Al", "aluminium"), ("Si", "silicon"),
    ("P", "phosphorus"), ("S", "sulfur"), ("Cl", "chlorine"), ("K", "potassium"), ("Ca", "calcium"), ("Fe", "iron"), ("Cu", "copper"), ("Zn", "zinc"), ("As", "arsenic"), ("Se", "selenium"), ("Br", "bromine"), ("Ag", "silver"), ("Sn", "tin"), ("I", "iodine"), ("Pt", "platinum"), ("Hg", "mercury"),
];
fn element(s: &str) -> Option<&'static str> {
    ELEMENTS.iter().find(|e| e.0 == s).map(|e| e.0)
}
fn valences(s: &str) -> &'static [i64] {
    match s { "B" => &[3], "C" => &[4], "N" | "P" => &[3, 5], "O" => &[2], "S" => &[2, 4, 6], _ => &[1] }
}
/// The molecule; `None` if the text is no SMILES, or one with something that is not read, such as an isotope.
pub fn read(s: &str) -> Option<Mol> {
    let c: Vec<char> = s.chars().collect();
    if c.is_empty() || c.len() > 400 { return None }
    let mut m = Mol { atoms: vec![], bonds: vec![], stereo: false };
    // Orders are 0 where nothing is written: single, or aromatic between two small letters
    let (mut last, mut back, mut order): (Option<usize>, Vec<usize>, u8) = (None, vec![], 0);
    let mut rings: Vec<Option<(usize, u8)>> = vec![None; 100];
    let mut k = 0;
    while k < c.len() {
        let mut atom = None;
        match c[k] {
            '(' => back.push(last?),
            ')' => last = Some(back.pop()?),
            '-' => order = 1,
            '=' => order = 2,
            '#' => order = 3,
            ':' => order = 0,
            '/' | '\\' => { m.stereo = true; order = 1 }
            '.' => { if order != 0 || !back.is_empty() { return None } last = None }
            d if d.is_ascii_digit() || d == '%' => {
                let n = if d == '%' { k += 2; c.get(k - 1)?.to_digit(10)? * 10 + c.get(k)?.to_digit(10)? } else { d.to_digit(10)? } as usize;
                let here = last?;
                match rings[n].take() {
                    Some((o, w)) => {
                        if o == here || m.bonds.iter().any(|b| (b.0, b.1) == (o, here) || (b.1, b.0) == (o, here)) || w != 0 && order != 0 && w != order { return None }
                        m.bonds.push((o, here, w.max(order)));
                    }
                    None => rings[n] = Some((here, order)),
                }
                order = 0;
            }
            '[' => {
                let end = k + c[k..].iter().position(|x| *x == ']')?;
                let (a, stereo) = bracket(&c[k + 1..end])?;
                m.stereo |= stereo;
                atom = Some(a);
                k = end;
            }
            x => {
                let two: String = c[k..].iter().take(2).collect();
                let (symbol, aromatic) = if two == "Cl" || two == "Br" { k += 1; (element(&two)?, false) } else {
                    let up = x.to_ascii_uppercase().to_string();
                    let fits = if x.is_ascii_lowercase() { "bcnops".contains(x) } else { "BCNOPSFI".contains(x) };
                    (element(&up).filter(|_| fits)?, x.is_ascii_lowercase())
                };
                atom = Some(Atom { symbol, charge: 0, h: 0, aromatic, bracket: false });
            }
        }
        if let Some(a) = atom {
            m.atoms.push(a);
            let n = m.atoms.len() - 1;
            if let Some(l) = last { m.bonds.push((l, n, order)) }
            (last, order) = (Some(n), 0);
        }
        k += 1;
    }
    if !back.is_empty() || order != 0 || rings.iter().any(Option::is_some) || m.atoms.is_empty() || m.atoms.len() > 200 { return None }
    settle(&mut m)?;
    Some(m)
}
/// `[nH]`, `[C@@H]`, `[NH4+]`, `[O-]`
fn bracket(c: &[char]) -> Option<(Atom, bool)> {
    let two: String = c.iter().take(2).collect();
    let (symbol, mut k, aromatic) = match element(&two).filter(|t| t.len() == 2) {
        Some(e) => (e, 2, false),
        None if two == "se" => ("Se", 2, true),
        None => { let x = *c.first()?; (element(&x.to_ascii_uppercase().to_string()).filter(|_| x.is_ascii_uppercase() || "bcnops".contains(x))?, 1, x.is_ascii_lowercase()) }
    };
    let (mut stereo, mut h, mut charge) = (false, 0, 0);
    while c.get(k) == Some(&'@') { stereo = true; k += 1 }
    let number = |k: &mut usize| { let mut n = None; while let Some(d) = c.get(*k).and_then(|d| d.to_digit(10)) { n = Some(n.unwrap_or(0) * 10 + d as i64); *k += 1; if n > Some(20) { break } } n };
    if c.get(k) == Some(&'H') { k += 1; h = number(&mut k).unwrap_or(1) }
    if let Some(sign) = c.get(k).and_then(|x| match x { '+' => Some(1), '-' => Some(-1), _ => None }) {
        let mark = c[k];
        k += 1;
        let mut n = 1;
        while c.get(k) == Some(&mark) { n += 1; k += 1 }
        charge = sign * number(&mut k).unwrap_or(n);
    }
    (k == c.len()).then_some((Atom { symbol, charge, h, aromatic, bracket: true }, stereo))
}
/// Double bonds for the small letters, and then the hydrogen.
fn settle(m: &mut Mol) -> Option<()> {
    let n = m.atoms.len();
    let soft: Vec<bool> = m.bonds.iter().map(|b| b.2 == 0 && m.atoms[b.0].aromatic && m.atoms[b.1].aromatic).collect();
    m.bonds.iter_mut().for_each(|b| b.2 = b.2.max(1));
    let (mut count, mut more) = (vec![0i64; n], vec![0i64; n]);
    for b in &m.bonds {
        for a in [b.0, b.1] { count[a] += 1; more[a] += b.2 as i64 - 1 }
    }
    // Who gives one electron to the ring needs a double bond in it; who gives two or none has none
    let mut open: Vec<bool> = (0..n).map(|k| {
        let a = &m.atoms[k];
        a.aromatic && more[k] == 0 && match (a.symbol, a.charge) {
            ("C", 0) => true,
            ("N" | "P", 0) => count[k] + a.h == 2,
            ("N" | "P", 1) => count[k] + a.h == 3,
            ("O" | "S", 1) => true,
            _ => false,
        }
    }).collect();
    let near: Vec<Vec<(usize, usize)>> = (0..n).map(|k| m.bonds.iter().enumerate().filter(|(i, b)| soft[*i] && (b.0 == k || b.1 == k)).map(|(i, b)| (i, b.0 + b.1 - k)).collect()).collect();
    let (mut taken, mut budget) = (vec![], 200_000);
    if !pair(&near, &mut open, &mut taken, &mut budget) { return None }
    for i in taken { m.bonds[i].2 = 2 }
    let mut sum = vec![0i64; n];
    for b in &m.bonds { sum[b.0] += b.2 as i64; sum[b.1] += b.2 as i64 }
    for (k, a) in m.atoms.iter_mut().enumerate() {
        if !a.bracket { a.h = valences(a.symbol).iter().find(|v| **v >= sum[k])? - sum[k] }
    }
    Some(())
}
/// A partner for every open atom, the one with the fewest choices first.
fn pair(near: &[Vec<(usize, usize)>], open: &mut Vec<bool>, taken: &mut Vec<usize>, budget: &mut i64) -> bool {
    *budget -= 1;
    if *budget < 0 { return false }
    let Some(k) = (0..open.len()).filter(|k| open[*k]).min_by_key(|k| near[*k].iter().filter(|x| open[x.1]).count()) else { return true };
    for &(bond, other) in &near[k] {
        if !open[other] { continue }
        (open[k], open[other]) = (false, false);
        taken.push(bond);
        if pair(near, open, taken, budget) { return true }
        taken.pop();
        (open[k], open[other]) = (true, true);
    }
    false
}
