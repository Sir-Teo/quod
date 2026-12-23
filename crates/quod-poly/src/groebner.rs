//! Buchberger's algorithm in lexicographic order, with the product criterion.
use crate::{mono_div, Mono, Poly};
use quod_num::work;

fn lcm(a: &Mono, b: &Mono) -> Mono {
    (0..a.len().max(b.len())).map(|i| *a.get(i).unwrap_or(&0).max(b.get(i).unwrap_or(&0))).collect()
}
fn reduce(f: &Poly, g: &[Poly], budget: &mut usize) -> Option<Poly> {
    let (mut f, mut r) = (f.clone(), Poly::zero());
    'outer: while let Some((m, c)) = f.lead().map(|(m, c)| (m.clone(), c.clone())) {
        *budget = budget.checked_sub(1)?;
        for p in g {
            let (pm, pc) = p.lead().unwrap();
            if let Some(q) = mono_div(&m, pm) {
                let k = &c / pc;
                // Products and reduced sums of fractions as long as the leading ones.
                let words = (k.num().bits() + k.den().bits() + c.num().bits() + c.den().bits()) as u64 / 64 + 1;
                if !work::spend((f.len() + p.len()) as u64 * (20 + words * words)) {
                    return None;
                }
                f = f.sub(&p.mul_term(&q, &k));
                continue 'outer;
            }
        }
        let t = Poly::term(m, c);
        f = f.sub(&t);
        r = r.add(&t);
    }
    Some(r)
}
/// Reduced lexicographic Gröbner basis (variable 0 largest), or None past the work limit.
pub fn groebner(fs: &[Poly], limit: usize) -> Option<Vec<Poly>> {
    let mut budget = limit * 50;
    let mut g: Vec<Poly> = fs.iter().filter(|p| !p.is_zero()).map(|p| p.primitive().1).collect();
    let mut pairs: Vec<(usize, usize)> = (0..g.len()).flat_map(|i| (0..i).map(move |j| (j, i))).collect();
    let mut steps = 0;
    while !pairs.is_empty() {
        steps += 1;
        if steps > limit || !work::spend(pairs.len() as u64) {
            return None;
        }
        // Smallest lcm first keeps intermediate polynomials small.
        let k = (0..pairs.len())
            .min_by_key(|&k| lcm(g[pairs[k].0].lead().unwrap().0, g[pairs[k].1].lead().unwrap().0).iter().sum::<u32>())?;
        let (i, j) = pairs.swap_remove(k);
        let ((mi, ci), (mj, cj)) = (g[i].lead()?, g[j].lead()?);
        let l = lcm(mi, mj);
        if (0..l.len()).all(|t| *mi.get(t).unwrap_or(&0) == 0 || *mj.get(t).unwrap_or(&0) == 0) {
            continue;
        }
        let s = g[i]
            .mul_term(&mono_div(&l, mi)?, &ci.recip())
            .sub(&g[j].mul_term(&mono_div(&l, mj)?, &cj.recip()));
        let r = reduce(&s, &g, &mut budget)?;
        if !r.is_zero() {
            let r = r.primitive().1;
            if r.as_constant().is_some() {
                return Some(vec![Poly::one()]);
            }
            pairs.extend((0..g.len()).map(|t| (t, g.len())));
            g.push(r);
        }
    }
    // Minimize, then inter-reduce.
    let mut i = 0;
    while i < g.len() {
        let m = g[i].lead()?.0.clone();
        if (0..g.len()).any(|j| j != i && mono_div(&m, g[j].lead().unwrap().0).is_some()) {
            g.remove(i);
        } else {
            i += 1;
        }
    }
    for i in 0..g.len() {
        let others: Vec<Poly> = g.iter().enumerate().filter(|(j, _)| *j != i).map(|x| x.1.clone()).collect();
        g[i] = reduce(&g[i], &others, &mut budget)?.primitive().1;
    }
    g.sort_by(|a, b| b.lead().unwrap().0.cmp(a.lead().unwrap().0));
    Some(g)
}
