//! The diagram of a circuit. The nodes stand in a row on one line, ground is the line below; a part to ground hangs down from
//! its node, a part between two nodes lies on the line between them or on a higher one. A pin that a wire would reach only
//! by a detour gets the name of its node instead, as in the plans of engineers.
use crate::net::{at_rest, open, Net, Part, State};
use crate::work::neat;
use quod_area::draw::{num, Picture};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

type P = [f64; 2];
const DOWN: f64 = -3.4;
const SLOT: f64 = 2.6;
const GAP: f64 = 3.4;
const UP: f64 = 1.9;

/// `470 Ω`, with four digits at most.
pub fn short(e: &Expr) -> String {
    let Some([v, u]) = e.args_of("Quantity") else { return e.to_string() };
    let x = num(v).unwrap_or(0.0);
    let k = 10f64.powi(3 - x.abs().max(1e-12).log10().floor() as i32);
    format!("{} {}", (x * k).round() / k + 0.0, u.as_str().unwrap_or("").replace("ohm", "Ω")).trim_end().to_string()
}
fn label(net: &Net, p: &Part) -> String {
    let name = |k: usize| net.nodes[k].as_str();
    let times = |u: &str| match &p.size.letter { Some(l) if p.size.times.is_one() => l.clone(), Some(l) => format!("{} {l}", p.size.times.to_f64()), None => short(&neat(p.size.times.clone(), u)) };
    let bare = |u: &str| if p.size.letter.is_some() { times("") } else { format!("{} {u}", p.size.times.to_f64()).trim().to_string() };
    match p.kind {
        'S' => if p.size.times.is_zero() { "closed".into() } else { "open".into() },
        'U' => String::new(),
        'Q' => format!("β {}", bare("")),
        'E' => format!("{} V({}, {})", bare(""), name(p.at[2]), name(p.at[3])),
        'G' => format!("{} V({}, {})", bare("S"), name(p.at[2]), name(p.at[3])),
        'F' | 'H' => format!("{} I({})", bare(if p.kind == 'H' { "Ω" } else { "" }), p.by.map_or("", |k| net.parts[k].name.as_str())),
        k => times(crate::net::KINDS.iter().find(|x| x.0 == k).map_or("", |x| x.2)),
    }
}
/// Pen and picture. Every symbol is drawn along a line from `a` to `b`; `turn` brings its own directions into the picture.
struct Pen {
    p: Option<Picture>,
    /// Between two lines of text: letters keep their size while a wide picture is drawn smaller
    line: f64,
}
impl Pen {
    fn put(&mut self, f: impl FnOnce(Picture) -> Picture) {
        self.p = self.p.take().map(f);
    }
    fn wire(&mut self, l: &[P]) {
        let l = l.to_vec();
        self.put(|p| p.line(l, "ink", 1.5));
    }
    fn text(&mut self, at: P, t: &str, colour: &str, side: i64) {
        self.put(|p| p.text(at, t, colour, side));
    }
    fn dot(&mut self, at: P) {
        self.put(|p| p.disc(at, 0.09, "ink"));
    }
    fn ground(&mut self, at: P) {
        for (k, w) in [0.42, 0.26, 0.1].into_iter().enumerate() {
            let y = at[1] - 0.16 * k as f64;
            self.put(|p| p.line([[at[0] - w, y], [at[0] + w, y]], "ink", 2.0));
        }
    }
    /// A part with two ends, and beside it its name and its value.
    fn part(&mut self, net: &Net, part: &Part, state: State, a: P, b: P) {
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        let e = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        // Along the wire from the middle, and across it to the left
        let at = |u: f64, v: f64| [(a[0] + b[0]) / 2.0 + u * e[0] - v * e[1], (a[1] + b[1]) / 2.0 + u * e[1] + v * e[0]];
        let half = match part.kind { 'C' => 0.13, 'D' | 'Z' => 0.33, 'V' | 'I' | 'E' | 'G' | 'F' | 'H' => 0.55, _ => 0.75 };
        self.wire(&[a, at(-half, 0.0)]);
        self.wire(&[at(half, 0.0), b]);
        let ring = |r: f64| (0..=40).map(move |k| { let t = std::f64::consts::TAU * f64::from(k) / 40.0; (r * t.cos(), r * t.sin()) });
        match part.kind {
            'R' => { let l = [(-half, -0.28), (half, -0.28), (half, 0.28), (-half, 0.28), (-half, -0.28)].map(|q| at(q.0, q.1)); self.put(|p| p.line(l, "ink", 2.0)) }
            'C' => for u in [-half, half] { let l = [at(u, -0.45), at(u, 0.45)]; self.put(|p| p.line(l, "ink", 2.5)) },
            'L' => { let l: Vec<P> = (0..=48).map(|k| { let t = f64::from(k) / 48.0; at(-half + 2.0 * half * t, 0.32 * (4.0 * std::f64::consts::PI * t).sin().abs()) }).collect(); self.put(|p| p.line(l, "ink", 2.0)) }
            'D' | 'Z' => {
                let l = [at(-half, 0.36), at(-half, -0.36), at(half, 0.0)];
                self.put(|p| p.area(l, if state == State::Off { "dim" } else { "series2" }));
                let bar = if part.kind == 'Z' { vec![at(half - 0.18, 0.4), at(half, 0.36), at(half, -0.36), at(half + 0.18, -0.4)] } else { vec![at(half, 0.36), at(half, -0.36)] };
                self.put(|p| p.line(bar, "ink", 2.5));
            }
            'S' => { let l = [at(-half, 0.0), if part.size.times.is_zero() { at(half, 0.0) } else { at(half - 0.1, 0.55) }]; self.put(|p| p.line(l, "ink", 2.5)); self.dot(at(-half, 0.0)); self.dot(at(half, 0.0)) }
            k => {
                if matches!(k, 'V' | 'I') { let l: Vec<P> = ring(half).map(|q| at(q.0, q.1)).collect(); self.put(|p| p.line(l, "ink", 2.0)) } else { let l = [(-half, 0.0), (0.0, half), (half, 0.0), (0.0, -half), (-half, 0.0)].map(|q| at(q.0, q.1)); self.put(|p| p.line(l, "ink", 2.0)) }
                if matches!(k, 'V' | 'E' | 'H') {
                    // The plus stands at the first node
                    let (m, n) = (at(-0.27, 0.0), at(0.27, 0.0));
                    self.put(|p| p.line([[m[0] - 0.12, m[1]], [m[0] + 0.12, m[1]]], "ink", 1.5).line([[m[0], m[1] - 0.12], [m[0], m[1] + 0.12]], "ink", 1.5).line(if e[1].abs() > 0.5 { [[n[0] - 0.12, n[1]], [n[0] + 0.12, n[1]]] } else { [[n[0], n[1] - 0.12], [n[0], n[1] + 0.12]] }, "ink", 1.5));
                } else {
                    let l = [at(-0.35, 0.0), at(0.35, 0.0), at(0.1, 0.16), at(0.35, 0.0), at(0.1, -0.16)];
                    self.put(|p| p.line(l, "ink", 1.5));
                }
            }
        }
        let (n, v) = (part.name.as_str(), label(net, part));
        if e[1].abs() > 0.5 {
            let x = a[0] + 0.62;
            let y = (a[1] + b[1]) / 2.0;
            // A part whose value is its own name says it once
            if n == v { self.text([x, y - 0.1], n, "ink", 1) } else { self.text([x, y + 0.5 * self.line - 0.1], n, "ink", 1); self.text([x, y - 0.5 * self.line - 0.1], &v, "dim", 1) }
        } else {
            // On the line of the nodes the names of these stand above
            let y = if a[1] == 0.0 { -0.35 - 0.8 * self.line } else { a[1] + 0.62 };
            self.text([(a[0] + b[0]) / 2.0, y], &if n == v { n.to_string() } else { format!("{n} {v}") }, "ink", 0);
        }
    }
    /// A pin with the name of its node, or with the sign of ground.
    fn pin(&mut self, net: &Net, k: usize, at: P, side: i64) {
        if k == 0 {
            let q = [at[0] + 0.45 * side as f64, at[1]];
            self.wire(&[at, q, [q[0], q[1] - 0.3]]);
            self.ground([q[0], q[1] - 0.3]);
        } else {
            let q = [at[0] + 0.25 * side as f64, at[1]];
            self.wire(&[at, q]);
            self.text([q[0] + 0.12 * side as f64, q[1] - 0.08], &net.nodes[k], "series1", side);
        }
    }
    /// The triangle with its nose at the right; `up` is the input that is drawn above.
    fn amplifier(&mut self, x: f64, y: f64, up: bool, name: &str) -> [P; 3] {
        let l = [[x, y + 1.0], [x + 1.9, y], [x, y - 1.0], [x, y + 1.0]];
        self.put(|p| p.line(l, "ink", 2.0));
        let (plus, minus) = if up { (y + 0.5, y - 0.5) } else { (y - 0.5, y + 0.5) };
        self.put(|p| p.line([[x + 0.14, plus], [x + 0.38, plus]], "ink", 1.5).line([[x + 0.26, plus - 0.12], [x + 0.26, plus + 0.12]], "ink", 1.5).line([[x + 0.14, minus], [x + 0.38, minus]], "ink", 1.5));
        self.text([x + 0.95, y - 0.08], name, "ink", 0);
        [[x, plus], [x, minus], [x + 1.9, y]]
    }
    /// Collector above, emitter below, base at the left; the arrow shows which way the current flows.
    fn transistor(&mut self, net: &Net, p: &Part, x: f64, y: f64) -> [P; 3] {
        let ring: Vec<P> = (0..=40).map(|k| { let t = std::f64::consts::TAU * f64::from(k) / 40.0; [x - 0.12 + 0.62 * t.cos(), y + 0.62 * t.sin()] }).collect();
        self.put(|q| q.line(ring, "dim", 1.0).line([[x - 0.35, y - 0.4], [x - 0.35, y + 0.4]], "ink", 3.0));
        self.wire(&[[x - 0.35, y + 0.15], [x, y + 0.42], [x, y + 0.75]]);
        self.wire(&[[x - 0.35, y - 0.15], [x, y - 0.42], [x, y - 0.75]]);
        let l = if p.pnp { [[x - 0.05, y - 0.22], [x - 0.27, y - 0.21], [x - 0.13, y - 0.4]] } else { [[x - 0.22, y - 0.4], [x, y - 0.42], [x - 0.08, y - 0.21]] };
        self.put(|q| q.area(l, "ink"));
        self.text([x + 0.62, y + 0.5 * self.line - 0.1], &p.name, "ink", 1);
        self.text([x + 0.62, y - 0.5 * self.line - 0.1], &label(net, p), "dim", 1);
        [[x, y + 0.75], [x - 0.35, y], [x, y - 0.75]]
    }
}
/// In which order the nodes stand: that of the shortest wires, with the first source at the left and the outputs of
/// amplifiers behind their inputs.
fn order(net: &Net) -> Vec<usize> {
    let n = net.nodes.len();
    let first = net.parts.iter().find(|p| matches!(p.kind, 'V' | 'I')).and_then(|p| p.at.iter().copied().find(|k| *k > 0)).unwrap_or(1);
    let cost = |v: &[usize]| {
        let mut at = vec![0i64; n];
        v.iter().enumerate().for_each(|(i, k)| at[*k] = i as i64);
        let mut c = 4 * at[first];
        for p in &net.parts {
            match p.kind {
                'U' => c += p.at[..2].iter().filter(|k| **k > 0 && **k != p.at[2]).map(|k| { let d = at[p.at[2]] - at[*k]; if d > 0 { d } else { 6 - d } }).sum::<i64>(),
                'Q' => c += if p.at[1] > 0 && p.at[0] > 0 { let d = at[p.at[0]] - at[p.at[1]]; if d > 0 { d } else { 3 - d } } else { 0 },
                _ => if p.at[0] > 0 && p.at[1] > 0 { c += 2 * (at[p.at[0]] - at[p.at[1]]).abs() - 1 },
            }
        }
        c
    };
    let mut v: Vec<usize> = std::iter::once(first).chain((1..n).filter(|k| *k != first)).collect();
    // Exchange any two as long as that helps; small enough to be done from each beginning
    loop {
        let (now, mut best) = (cost(&v), None);
        for i in 0..v.len() { for j in 0..v.len() { if i != j { let mut w = v.clone(); let x = w.remove(i); w.insert(j, x); let c = cost(&w); if c < best.as_ref().map_or(now, |b: &(i64, Vec<usize>)| b.0) { best = Some((c, w)) } } } }
        match best { Some((_, w)) => v = w, None => return v }
    }
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let net = open(cx, &a[0])?;
    if net.parts.len() > 30 { return cx.refuse(No::Unsupported, "A picture has room for 30 parts") }
    cx.spend(2_000_000)?;
    // With numbers the voltages stand beside the nodes
    let sum = Expr::call("NodeVoltages", vec![a[0].clone()]);
    let flows = if net.letters() || cx.quietly(&sum, 40_000_000)?.is_none_or(|v| !v.is_list()) { None } else { at_rest(cx, &net)?.into_iter().next() };
    let state = |k: usize| flows.as_ref().map_or(State::On, |f| f.0[k]);
    let seq = order(&net);
    let mut place = vec![0; net.nodes.len()];
    seq.iter().enumerate().for_each(|(i, k)| place[*k] = i);
    // What hangs down from each node
    let mut hang: Vec<Vec<usize>> = vec![vec![]; net.nodes.len()];
    let (mut lie, mut loose) = (vec![], vec![]);
    for (k, p) in net.parts.iter().enumerate() {
        match (p.kind, p.at[0], p.at[1]) {
            ('U', ..) => { let left = p.at[..2].iter().filter(|x| **x > 0 && **x != p.at[2]).all(|x| place[*x] < place[p.at[2]]); if left && p.at[2] > 0 { lie.push(k) } else { loose.push(k) } }
            ('Q', c, _) if c > 0 && p.at[2] == 0 => hang[c].push(k),
            ('Q', ..) => loose.push(k),
            (_, 0, b) if b > 0 => hang[b].push(k),
            (_, a, 0) if a > 0 => hang[a].push(k),
            (_, 0, 0) => loose.push(k),
            _ => lie.push(k),
        }
    }
    // Room for a transistor to have its base at its left
    let wide = |k: usize| hang[k].iter().map(|j| if net.parts[*j].kind == 'Q' { SLOT + 0.7 } else { SLOT }).sum::<f64>();
    let ends = |k: usize| -> (usize, usize) {
        let p = &net.parts[k];
        if p.kind == 'U' { (p.at[..2].iter().filter(|x| **x > 0 && **x != p.at[2]).map(|x| place[*x]).max().unwrap_or(0), place[p.at[2]]) } else { let (a, b) = (place[p.at[0]], place[p.at[1]]); (a.min(b), a.max(b)) }
    };
    lie.sort_by_key(|k| { let (a, b) = ends(*k); (b - a, net.parts[*k].kind != 'U', *k) });
    let mut gaps = vec![GAP; seq.len()];
    for k in &lie { let (a, b) = ends(*k); if net.parts[*k].kind == 'U' && b == a + 1 { gaps[a] = if hang[seq[a]].is_empty() { 4.6 } else { 6.0 } } }
    // Left and right end of each node on the line, and its slots
    let (mut left, mut right, mut x) = (vec![0.0; seq.len()], vec![0.0; seq.len()], 0.0);
    let mut slots: Vec<Vec<f64>> = vec![vec![]; seq.len()];
    for (i, k) in seq.iter().enumerate() {
        left[i] = x;
        let mut at = x;
        for (n, j) in hang[*k].iter().enumerate() { if net.parts[*j].kind == 'Q' && (n > 0 || i > 0) { at += 0.7 } slots[i].push(at); at += SLOT; }
        right[i] = slots[i].last().copied().unwrap_or(x);
        // The words beside the last part need their room where nothing lies above them
        x = right[i] + gaps[i].max(if wide(*k) > 0.0 { SLOT } else { 0.0 });
    }
    // Lines above one another: a part takes the lowest that is free between its ends
    let mut rows: Vec<Vec<(usize, usize)>> = vec![];
    let (mut level, mut top) = (vec![0usize; net.parts.len()], vec![0usize; seq.len()]);
    for k in &lie {
        let (a, b) = ends(*k);
        let from = usize::from(b != a + 1);
        let mut r = from;
        while rows.get(r).is_some_and(|v| v.iter().any(|(c, d)| a < *d && *c < b)) { r += 1 }
        while rows.len() <= r { rows.push(vec![]) }
        rows[r].push((a, b));
        level[*k] = r;
        for e in [a, b] { top[e] = top[e].max(r) }
    }
    let high = top.iter().copied().max().unwrap_or(0) as f64 * UP;
    let far = right[seq.len() - 1] + 1.9 + 4.0 * loose.len() as f64;
    let mut pen = Pen { p: Some(Picture::new([-1.4, far], [DOWN - 1.0, high + 1.5])), line: 0.5 * ((far + 1.4) / 11.0).max(1.0) };
    let mut joints: Vec<P> = vec![];
    // The nodes: their piece of the line, and the way up to the highest part
    for i in 0..seq.len() {
        if right[i] > left[i] { pen.wire(&[[left[i], 0.0], [right[i], 0.0]]) }
        joints.extend(slots[i].iter().map(|x| [*x, 0.0]));
    }
    for k in &lie {
        let (p, (a, b), y) = (&net.parts[*k], ends(*k), level[*k] as f64 * UP);
        // From the right end of the left node to the left end of the right one
        let (xa, xb) = (right[a], left[b]);
        if y > 0.0 { for x in [xa, xb] { pen.wire(&[[x, 0.0], [x, y]]) } }
        joints.extend([[xa, y], [xb, y]]);
        if y > 0.0 { joints.extend([[xa, 0.0], [xb, 0.0]]) }
        if p.kind != 'U' {
            let (from, to) = if place[p.at[0]] == a { ([xa, y], [xb, y]) } else { ([xb, y], [xa, y]) };
            pen.part(&net, p, state(*k), from, to);
            continue;
        }
        // The input that comes from the left stands above
        let up = p.at[0] > 0 && place[p.at[0]] == a && p.at[0] != p.at[2];
        let x0 = xb - 3.2;
        let pins = pen.amplifier(x0, y - 0.5, up, &p.name);
        let (above, below, other) = if up { (pins[0], pins[1], p.at[1]) } else { (pins[1], pins[0], p.at[0]) };
        pen.wire(&[[xa, y], above]);
        pen.wire(&[pins[2], [pins[2][0] + 0.35, y - 0.5], [pins[2][0] + 0.35, y], [xb, y]]);
        if other == p.at[2] {
            // Back from the output below the triangle
            pen.wire(&[below, [below[0] - 0.4, below[1]], [below[0] - 0.4, y - 1.9], [pins[2][0] + 0.35, y - 1.9], [pins[2][0] + 0.35, y - 0.5]]);
            pen.dot([pins[2][0] + 0.35, y - 0.5]);
        } else {
            pen.pin(&net, other, below, -1);
        }
    }
    let mut floor: Vec<f64> = vec![];
    for (i, k) in seq.iter().enumerate() {
        for (j, x) in hang[*k].iter().zip(&slots[i]) {
            let p = &net.parts[*j];
            floor.push(*x);
            if p.kind == 'Q' {
                let pins = pen.transistor(&net, p, *x, DOWN / 2.0);
                pen.wire(&[[*x, 0.0], pins[0]]);
                pen.wire(&[pins[2], [*x, DOWN]]);
                let b = p.at[1];
                // A node right before it, with nothing below, is joined by a wire
                if b > 0 && place[b] + 1 == i && hang[b].is_empty() && *x == slots[i][0] { let xb = right[i - 1]; pen.wire(&[[xb, 0.0], [xb, pins[1][1]], pins[1]]); joints.push([xb, 0.0]) } else { pen.pin(&net, b, pins[1], -1) }
            } else if p.at[0] == *k {
                pen.part(&net, p, state(*j), [*x, 0.0], [*x, DOWN]);
            } else {
                pen.part(&net, p, state(*j), [*x, DOWN], [*x, 0.0]);
            }
        }
    }
    if let (Some(a), Some(b)) = (floor.iter().copied().reduce(f64::min), floor.iter().copied().reduce(f64::max)) {
        if b > a { pen.wire(&[[a, DOWN], [b, DOWN]]) }
        floor.iter().filter(|x| **x > a && **x < b).for_each(|x| pen.dot([*x, DOWN]));
        pen.wire(&[[a, DOWN], [a, DOWN - 0.3]]);
        pen.ground([a, DOWN - 0.3]);
    }
    // What stands apart: its pins have the names of their nodes
    for (n, k) in loose.iter().enumerate() {
        let (p, x) = (&net.parts[*k], right[seq.len() - 1] + 3.9 + 4.0 * n as f64);
        match p.kind {
            'U' => { let q = pen.amplifier(x - 0.9, -1.4, true, &p.name); for (j, at) in q.into_iter().enumerate() { pen.pin(&net, p.at[j], at, if j == 2 { 1 } else { -1 }) } }
            'Q' => { let q = pen.transistor(&net, p, x, -1.7); for (j, at) in q.into_iter().enumerate() { let s = if j == 1 { -1 } else { 1 }; pen.pin(&net, p.at[j], at, s) } }
            _ => pen.part(&net, p, state(*k), [x, 0.0], [x, DOWN]),
        }
    }
    // A point where three wires meet has a dot
    let same = |a: &P, b: &P| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9;
    let mut said: Vec<P> = vec![];
    for (i, k) in seq.iter().enumerate() {
        for q in joints.iter().filter(|q| q[0] >= left[i] - 1e-9 && q[0] <= right[i] + 1e-9) {
            if said.iter().any(|s| same(s, q)) { continue }
            said.push(*q);
            // Ways out of this point: left, right, up and down
            let base = q[1] == 0.0;
            let sides = [
                base && q[0] > left[i] + 1e-9 || lie.iter().any(|l| { let (_, b) = ends(*l); b == i && level[*l] as f64 * UP == q[1] && (q[0] - left[i]).abs() < 1e-9 }),
                base && q[0] < right[i] - 1e-9 || lie.iter().any(|l| { let (a, _) = ends(*l); a == i && level[*l] as f64 * UP == q[1] && (q[0] - right[i]).abs() < 1e-9 }),
                lie.iter().any(|l| { let (a, b) = ends(*l); (a == i && (q[0] - right[i]).abs() < 1e-9 || b == i && (q[0] - left[i]).abs() < 1e-9) && level[*l] as f64 * UP > q[1] }),
                q[1] > 0.0 || slots[i].iter().any(|x| (x - q[0]).abs() < 1e-9) || hang.get(seq.get(i + 1).copied().unwrap_or(0)).is_some_and(|h| h.iter().any(|j| net.parts[*j].kind == 'Q' && net.parts[*j].at[1] == *k)) && hang[*k].is_empty(),
            ];
            if sides.iter().filter(|s| **s).count() > 2 { pen.dot(*q) }
        }
        let shown = flows.as_ref().map_or(net.nodes[*k].clone(), |f| format!("{}: {}", net.nodes[*k], short(&neat(f.1.v[*k].clone(), "V"))));
        let busy = top[i] > 0 && lie.iter().any(|l| { let (a, b) = ends(*l); a == i && level[*l] > 0 || b == i && level[*l] > 0 });
        pen.text([left[i] + if busy { 0.14 } else { 0.0 }, 0.03 + 0.5 * pen.line], &shown, "series1", if busy { 1 } else { 0 });
    }
    net.note(cx);
    let names: Vec<String> = net.parts.iter().map(|p| format!("{} {}", p.name, label(&net, p)).trim().to_string()).collect();
    let p = pen.p.unwrap_or_else(|| Picture::new([0.0, 1.0], [0.0, 1.0]));
    Ok(Out::Done(p.say(say!("A circuit of {n}: {names}", n = if net.parts.len() == 1 { "one part".to_string() } else { format!("{} parts", net.parts.len()) }, names = names.join(", "))).done()))
}
