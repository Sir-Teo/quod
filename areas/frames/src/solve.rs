//! Bars in a plane, worked out twice: from the forces, as the ones in balance that store the least energy, and from the
//! movements of the joints, with the stiffness of every bar. The two share nothing but the drawing of the system, and an
//! answer is given only if they agree.
//!
//! In a bar from a to b, x runs along it and N pulls. M is positive where the right side of the way from a to b is
//! stretched, which is the lower side of a bar that goes to the right.

/// Force and moment along a bar are those at x = 0 and what the load `q` along its length adds.
#[derive(Clone, Debug)]
pub struct Bar {
    pub a: usize,
    pub b: usize,
    /// E A and E I; a bar that only pulls and pushes has hinges at both ends
    pub ea: f64,
    pub ei: f64,
    pub hinge: [bool; 2],
    /// Load for each metre of the bar, to the right and upwards
    pub q: [f64; 2],
}
#[derive(Clone, Debug, Default)]
pub struct Sys {
    pub p: Vec<[f64; 2]>,
    pub bars: Vec<Bar>,
    /// What a joint cannot do: go right, go up, turn
    pub fix: Vec<[bool; 3]>,
    /// Force to the right, force upwards, moment against the clock
    pub f: Vec<[f64; 3]>,
}
/// For each bar: N, shear force and moment at its beginning; for each joint how it moves and what the support gives.
#[derive(Clone, Debug)]
pub struct Solved {
    pub ends: Vec<[f64; 3]>,
    pub moves: Vec<[f64; 3]>,
    pub holds: Vec<[f64; 3]>,
}
pub enum Fault { Moves(Vec<[f64; 3]>), Apart }

/// Gauss with the largest pivot of all; `Err` gives a vector of the null space.
pub fn gauss(mut m: Vec<Vec<f64>>, mut r: Vec<f64>) -> Result<Vec<f64>, Vec<f64>> {
    let n = r.len();
    let mut col: Vec<usize> = (0..n).collect();
    let most = m.iter().flatten().fold(0.0f64, |a, x| a.max(x.abs()));
    for k in 0..n {
        let (mut i, mut j, mut p) = (k, k, 0.0);
        for (a, row) in m.iter().enumerate().skip(k) { for (b, x) in row.iter().enumerate().skip(k) { if x.abs() > p { (i, j, p) = (a, b, x.abs()) } } }
        if p <= 1e-11 * most {
            // The first letter that is left is free
            let mut x = vec![0.0; n];
            x[k] = 1.0;
            for a in (0..k).rev() { x[a] = -(a + 1..=k).map(|b| m[a][b] * x[b]).sum::<f64>() / m[a][a] }
            let mut out = vec![0.0; n];
            for (a, c) in col.iter().enumerate() { out[*c] = x[a] }
            return Err(out);
        }
        m.swap(k, i);
        r.swap(k, i);
        if j != k { for row in &mut m { row.swap(k, j) } col.swap(k, j) }
        let (top, below) = m.split_at_mut(k + 1);
        let row = &top[k];
        for (a, low) in below.iter_mut().enumerate() {
            let f = low[k] / row[k];
            if f != 0.0 { for (x, y) in low[k..].iter_mut().zip(&row[k..]) { *x -= f * y } r[k + 1 + a] -= f * r[k] }
        }
    }
    let mut x = vec![0.0; n];
    for a in (0..n).rev() { x[a] = (r[a] - (a + 1..n).map(|b| m[a][b] * x[b]).sum::<f64>()) / m[a][a] }
    let mut out = vec![0.0; n];
    for (a, c) in col.iter().enumerate() { out[*c] = x[a] }
    Ok(out)
}
impl Bar {
    /// Length, and the direction of the bar.
    pub fn way(&self, s: &Sys) -> (f64, f64, f64) {
        let (p, q) = (s.p[self.a], s.p[self.b]);
        let l = (q[0] - p[0]).hypot(q[1] - p[1]);
        (l, (q[0] - p[0]) / l, (q[1] - p[1]) / l)
    }
    /// The load along the bar and across it, to its left.
    fn load(&self, s: &Sys) -> (f64, f64) {
        let (_, c, n) = self.way(s);
        (self.q[0] * c + self.q[1] * n, -self.q[0] * n + self.q[1] * c)
    }
    /// N, V and M at x, from those at the beginning.
    pub fn at(&self, s: &Sys, e: &[f64; 3], x: f64) -> [f64; 3] {
        let (qa, qn) = self.load(s);
        [e[0] - qa * x, e[1] + qn * x, e[2] + e[1] * x + qn * x * x / 2.0]
    }
    /// How far the place x of the bar has moved, to the right and upwards.
    pub fn moved(&self, s: &Sys, v: &Solved, k: usize, x: f64) -> [f64; 2] {
        let (l, c, n) = self.way(s);
        let (u, w, e) = (v.moves[self.a], v.moves[self.b], v.ends[k]);
        let (qa, qn) = self.load(s);
        let along = |u: [f64; 3]| (u[0] * c + u[1] * n, -u[0] * n + u[1] * c);
        let ((ua, un), (wa, wn)) = (along(u), along(w));
        // The straight line between the ends, and how the bar bends away from it: E I y'' = M
        let y = |x: f64| if self.ei == 0.0 { 0.0 } else { (e[2] * x * x / 2.0 + e[1] * x.powi(3) / 6.0 + qn * x.powi(4) / 24.0) / self.ei };
        let t = x / l;
        let across = un + (wn - un) * t + y(x) - y(l) * t;
        let on = ua + (wa - ua) * t + qa * x * (l - x) / (2.0 * self.ea);
        [on * c - across * n, on * n + across * c]
    }
}
impl Sys {
    /// Is a joint turned by anything at all? Where only hinges meet, nobody asks how it turns.
    fn turns(&self) -> Vec<bool> {
        let mut t = vec![false; self.p.len()];
        for b in &self.bars { t[b.a] |= !b.hinge[0]; t[b.b] |= !b.hinge[1] }
        t
    }
    /// The numbers of the ways in which the joints can move.
    fn ways(&self) -> (Vec<[Option<usize>; 3]>, usize) {
        let (turns, mut n) = (self.turns(), 0);
        let w = (0..self.p.len()).map(|j| [0, 1, 2].map(|d| if self.fix[j][d] || d == 2 && !turns[j] { None } else { n += 1; Some(n - 1) })).collect();
        (w, n)
    }
    /// What each unknown of the bars does to the joints: rows `joint, direction`, with what the loads on the bars add.
    /// Unknown are N at the beginning, and the moments at the ends that have no hinge.
    fn balance(&self) -> (Vec<Vec<[f64; 3]>>, Vec<[f64; 3]>, Vec<(usize, usize)>) {
        let mut unknown = vec![];
        for (k, b) in self.bars.iter().enumerate() { unknown.push((k, 0)); for e in [0, 1] { if !b.hinge[e] { unknown.push((k, e + 1)) } } }
        let mut m = vec![vec![[0.0; 3]; unknown.len()]; self.p.len()];
        let mut own = vec![[0.0; 3]; self.p.len()];
        for (u, (k, w)) in unknown.iter().enumerate() {
            let b = &self.bars[*k];
            let (l, c, n) = b.way(self);
            // The force that the bar puts on its first joint is N along it and -V across; at the other end the opposite
            let (along, across, ma, mb) = match w { 0 => (1.0, 0.0, 0.0, 0.0), 1 => (0.0, 1.0 / l, 1.0, 0.0), _ => (0.0, -1.0 / l, 0.0, -1.0) };
            m[b.a][u] = [along * c - across * n, along * n + across * c, ma];
            m[b.b][u] = [-along * c + across * n, -along * n - across * c, mb];
        }
        for b in &self.bars {
            let (l, c, n) = b.way(self);
            let (qa, qn) = b.load(self);
            let (v0, v1) = (-qn * l / 2.0, qn * l / 2.0);
            for (j, along, across) in [(b.a, 0.0, -v0), (b.b, qa * l, v1)] { own[j][0] += along * c - across * n; own[j][1] += along * n + across * c }
        }
        (m, own, unknown)
    }
    /// The forces in balance with the least energy. The multipliers of the conditions are how the joints move.
    fn by_forces(&self) -> Result<(Vec<[f64; 3]>, Vec<[f64; 3]>), Vec<[f64; 3]>> {
        let (ways, n) = self.ways();
        let (m, own, unknown) = self.balance();
        let u = unknown.len();
        let mut a = vec![vec![0.0; u + n]; u + n];
        let mut r = vec![0.0; u + n];
        // Of the size of one, so that the pivots compare like with like
        let scale = self.bars.iter().map(|b| if b.ei > 0.0 { b.ei } else { b.ea }).fold(0.0, f64::max);
        for (i, (k, w)) in unknown.iter().enumerate() {
            let b = &self.bars[*k];
            let l = b.way(self).0;
            let (qa, qn) = b.load(self);
            if *w == 0 { a[i][i] = scale * l / b.ea; r[i] = scale * qa * l * l / (2.0 * b.ea) } else {
                a[i][i] = scale * l / (3.0 * b.ei);
                r[i] = scale * qn * l.powi(3) / (24.0 * b.ei);
                if let Some(j) = unknown.iter().position(|x| *x == (*k, 3 - w)) { a[i][j] = scale * l / (6.0 * b.ei) }
            }
        }
        for (j, w) in ways.iter().enumerate() {
            for d in 0..3 {
                let Some(e) = w[d] else { continue };
                for (i, c) in m[j].iter().enumerate() { a[u + e][i] = c[d]; a[i][u + e] = c[d] }
                r[u + e] = -(self.f[j][d] + own[j][d]);
            }
        }
        // Too few bars: some movement needs no force. It is looked for in the equations of balance alone
        let mut gram = vec![vec![0.0; n]; n];
        for (i, row) in gram.iter_mut().enumerate() { for (j, x) in row.iter_mut().enumerate() { *x = (0..u).map(|k| a[u + i][k] * a[u + j][k]).sum() } }
        let spread = |x: &[f64]| ways.iter().map(|w| w.map(|e| e.map_or(0.0, |e| x[e]))).collect::<Vec<_>>();
        if n > 0 { if let Err(x) = gauss(gram, vec![0.0; n]) { return Err(spread(&x)) } }
        let x = gauss(a, r).map_err(|_| vec![[0.0; 3]; self.p.len()])?;
        let ends = self.bars.iter().enumerate().map(|(k, b)| {
            let l = b.way(self).0;
            let qn = b.load(self).1;
            let of = |w: usize| unknown.iter().position(|y| *y == (k, w)).map_or(0.0, |i| x[i]);
            let (ma, mb) = (of(1), of(2));
            [of(0), (mb - ma) / l - qn * l / 2.0, ma]
        }).collect();
        Ok((ends, spread(&x[u..].iter().map(|x| x / scale).collect::<Vec<_>>())))
    }
    /// The movements of the joints from the stiffness of the bars, and from them the forces.
    fn by_moves(&self) -> Option<Vec<[f64; 3]>> {
        let (ways, n) = self.ways();
        let mut k = vec![vec![0.0; n]; n];
        let mut r = vec![0.0; n];
        for (j, w) in ways.iter().enumerate() { for d in 0..3 { if let Some(e) = w[d] { r[e] = self.f[j][d] } } }
        let own: Vec<_> = self.bars.iter().map(|b| self.stiff(b)).collect();
        for (b, (s, f)) in self.bars.iter().zip(&own) {
            let at: Vec<Option<usize>> = ways[b.a].iter().chain(&ways[b.b]).copied().collect();
            for (i, e) in at.iter().enumerate() { let Some(e) = e else { continue }; r[*e] -= f[i]; for (j, g) in at.iter().enumerate() { if let Some(g) = g { k[*e][*g] += s[i][j] } } }
        }
        let x = if n > 0 { gauss(k, r).ok()? } else { vec![] };
        Some(self.bars.iter().zip(&own).map(|(b, (s, f))| {
            let u: Vec<f64> = ways[b.a].iter().chain(&ways[b.b]).map(|e| e.map_or(0.0, |e| x[e])).collect();
            let p: Vec<f64> = (0..6).map(|i| f[i] + (0..6).map(|j| s[i][j] * u[j]).sum::<f64>()).collect();
            let (_, c, n) = b.way(self);
            // The joint pushes the bar with p at its beginning: N = -p along, V = p across, M = -p turning
            [-(p[0] * c + p[1] * n), -p[0] * n + p[1] * c, -p[2]]
        }).collect())
    }
    /// The stiffness of a bar in the directions of the page, and the forces that hold its ends still under its own load.
    fn stiff(&self, b: &Bar) -> ([[f64; 6]; 6], [f64; 6]) {
        let (l, c, n) = b.way(self);
        let (qa, qn) = b.load(self);
        let (e, i) = (b.ea / l, b.ei / l.powi(3));
        let mut k = [
            [e, 0.0, 0.0, -e, 0.0, 0.0], [0.0, 12.0 * i, 6.0 * i * l, 0.0, -12.0 * i, 6.0 * i * l], [0.0, 6.0 * i * l, 4.0 * i * l * l, 0.0, -6.0 * i * l, 2.0 * i * l * l],
            [-e, 0.0, 0.0, e, 0.0, 0.0], [0.0, -12.0 * i, -6.0 * i * l, 0.0, 12.0 * i, -6.0 * i * l], [0.0, 6.0 * i * l, 2.0 * i * l * l, 0.0, -6.0 * i * l, 4.0 * i * l * l],
        ];
        let mut f = [-qa * l / 2.0, -qn * l / 2.0, -qn * l * l / 12.0, -qa * l / 2.0, -qn * l / 2.0, qn * l * l / 12.0];
        // A hinge gives no moment, so the turning of that end follows from the rest
        for (end, h) in b.hinge.iter().enumerate() {
            let d = 3 * end + 2;
            if !h || k[d][d] == 0.0 { continue }
            let (row, p) = (k[d], f[d]);
            for a in 0..6 { let g = k[a][d] / row[d]; for x in 0..6 { k[a][x] -= g * row[x] } f[a] -= g * p }
            for a in 0..6 { k[d][a] = 0.0; k[a][d] = 0.0 }
            f[d] = 0.0;
        }
        if b.ei == 0.0 { f[2] = 0.0; f[5] = 0.0 }
        let t = |v: [f64; 6]| [v[0] * c - v[1] * n, v[0] * n + v[1] * c, v[2], v[3] * c - v[4] * n, v[3] * n + v[4] * c, v[5]];
        let half: Vec<[f64; 6]> = k.iter().map(|r| t(*r)).collect();
        let mut out = [[0.0; 6]; 6];
        for j in 0..6 { let col = t([0, 1, 2, 3, 4, 5].map(|i| half[i][j])); for i in 0..6 { out[i][j] = col[i] } }
        (out, t(f))
    }
    pub fn solve(&self) -> Result<Solved, Fault> {
        let (ends, moves) = self.by_forces().map_err(Fault::Moves)?;
        let other = self.by_moves().ok_or(Fault::Apart)?;
        let size = self.bars.iter().map(|b| b.way(self).0).fold(0.0, f64::max);
        let most = ends.iter().flat_map(|e| [e[0].abs(), e[1].abs(), e[2].abs() / size]).fold(1e-300, f64::max);
        let apart = ends.iter().zip(&other).flat_map(|(a, b)| [(a[0] - b[0]).abs(), (a[1] - b[1]).abs(), (a[2] - b[2]).abs() / size]).fold(0.0, f64::max) / most;
        if apart > 1e-4 || !apart.is_finite() { return Err(Fault::Apart) }
        // What is missing at a joint is what its support gives
        let mut holds: Vec<[f64; 3]> = self.f.iter().map(|f| f.map(|x| -x)).collect();
        for (b, e) in self.bars.iter().zip(&ends) {
            let (l, c, n) = b.way(self);
            let last = b.at(self, e, l);
            for (j, s, v) in [(b.a, -1.0, *e), (b.b, 1.0, last)] { holds[j][0] += s * (v[0] * c + v[1] * n); holds[j][1] += s * (v[0] * n - v[1] * c); holds[j][2] += s * v[2] }
        }
        Ok(Solved { ends, moves, holds })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A beam held at the left with a load at its end, turned by some angle: w = P L^3/(3 E I).
    #[test]
    fn held_at_one_end() {
        for t in [0.0f64, 0.7, 2.0] {
            let (c, s) = (t.cos(), t.sin());
            let sys = Sys { p: vec![[0.0, 0.0], [2.0 * c, 2.0 * s]], bars: vec![Bar { a: 0, b: 1, ea: 1e8, ei: 5.0, hinge: [false; 2], q: [0.0; 2] }], fix: vec![[true; 3], [false; 3]], f: vec![[0.0; 3], [3.0 * s, -3.0 * c, 0.0]] };
            let Ok(v) = sys.solve() else { panic!("no answer") };
            assert!((v.moves[1][0] * -s + v.moves[1][1] * c + 3.0 * 8.0 / 15.0).abs() < 1e-6, "{v:?}");
            assert!((v.ends[0][2] + 6.0).abs() < 1e-9 && (v.ends[0][1] - 3.0).abs() < 1e-9 && (v.holds[0][2] - 6.0).abs() < 1e-9, "{v:?}");
            let m = sys.bars[0].moved(&sys, &v, 0, 1.0);
            // P x^2 (3 L - x)/(6 E I)
            assert!((-m[0] * s + m[1] * c + 3.0 * 5.0 / 30.0).abs() < 1e-6, "{m:?}");
        }
    }
    /// A square of four bars with hinges falls over.
    #[test]
    fn too_few_bars() {
        let bar = |a, b| Bar { a, b, ea: 1.0, ei: 0.0, hinge: [true; 2], q: [0.0; 2] };
        let sys = Sys { p: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], bars: vec![bar(0, 1), bar(1, 2), bar(2, 3), bar(3, 0)], fix: vec![[true, true, false], [false, true, false], [false; 3], [false; 3]], f: vec![[0.0; 3]; 4] };
        let Err(Fault::Moves(m)) = sys.solve() else { panic!("it should fall") };
        assert!((m[2][0] - m[3][0]).abs() < 1e-9 && m[2][0].abs() > 0.1 && m[2][1].abs() < 1e-9, "{m:?}");
    }
}
