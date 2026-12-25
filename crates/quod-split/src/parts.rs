//! Parts of functions. A function that everyday questions run is seldom run in all its branches: a reader looks at the words,
//! says no, and what it would do with a yes is most of it. So the end of a sequence of instructions that no such question comes to
//! becomes a function of its own, which lies in the rest, and a call stands in its place.
//!
//! Which ones those are is found out by running: [`marked`] writes a mark into a global wherever a sequence begins or goes
//! on after a jump. Behind the first mark of a sequence that is not reached, none is, because there is no other way in: a part
//! is always everything from there to the end of its sequence.
//!
//! The new function gets the locals that the part names and gives back those that it changes. If the part can leave by more
//! than one way, a number says by which.
use super::{name, s, section, u, In, HEAD};
use std::collections::{BTreeMap, BTreeSet};

/// An instruction: its places, its code, its first number, the labels it can jump to, and how many values it takes and gives.
struct Ins {
    at: usize,
    end: usize,
    op: u8,
    n: usize,
    labels: Vec<usize>,
    takes: usize,
    gives: usize,
}
/// Parameters and results, by their types.
type Sig = (Vec<u8>, Vec<u8>);
struct All<'a> {
    sections: Vec<(u8, &'a [u8])>,
    sigs: Vec<Sig>,
    /// The type of each function, with those that come from outside in front.
    types: Vec<usize>,
    imported: usize,
    globals: usize,
    /// Where each body begins and ends in its section.
    bodies: Vec<(usize, usize)>,
}
/// A note of the linker about a place in the code: where, and what comes behind the place.
struct Note {
    at: usize,
    kind: u8,
    rest: Vec<u8>,
}
/// A sequence of instructions while we are in it.
struct Frame {
    op: u8,
    /// How many values its label takes, and how many it leaves at its end.
    takes: usize,
    gives: usize,
    height: usize,
    /// Its first place that nobody comes to.
    cold: Option<usize>,
}
/// What could be taken out of a body: from where to where.
#[derive(Clone)]
struct Part {
    from: usize,
    to: usize,
    /// Can it come to its end, and how many values are there then?
    falls: bool,
    gives: usize,
    /// Is it inside of a loop? Then a local that only it names may still have a value from the last time.
    looped: bool,
    /// How many values the labels around it take, from the inside to the function itself.
    labels: Vec<usize>,
}
/// A body while it is written, with the notes about it.
#[derive(Default)]
struct Out {
    b: Vec<u8>,
    notes: Vec<Note>,
}
impl Out {
    fn op(&mut self, op: u8, n: usize) {
        self.b.push(op);
        u(&mut self.b, n as u64);
    }
    fn number(&mut self, n: usize) {
        self.b.push(0x41);
        s(&mut self.b, n as i64);
    }
    /// These bytes of the section as they are.
    fn copy(&mut self, code: &[u8], notes: &[Note], from: usize, to: usize) {
        let (a, b) = (notes.partition_point(|n| n.at < from), notes.partition_point(|n| n.at < to));
        self.notes.extend(notes[a..b].iter().map(|n| Note { at: n.at - from + self.b.len(), kind: n.kind, rest: n.rest.clone() }));
        self.b.extend(&code[from..to]);
    }
}
impl<'a> All<'a> {
    fn read(b: &'a [u8]) -> All<'a> {
        let mut r = In(b, 8);
        let mut a = All { sections: vec![], sigs: vec![], types: vec![], imported: 0, globals: 0, bodies: vec![] };
        while r.more() {
            let id = r.byte();
            let n = r.n();
            a.sections.push((id, r.take(n)));
        }
        let mut t = In(a.section(1), 0);
        for _ in 0..t.n() {
            t.byte();
            let mut list = || { let n = t.n(); t.take(n).to_vec() };
            a.sigs.push((list(), list()));
        }
        let mut i = In(a.section(2), 0);
        for _ in 0..i.n() {
            let _ = (i.name(), i.name(), i.byte());
            a.types.push(i.n());
        }
        a.imported = a.types.len();
        let mut f = In(a.section(3), 0);
        a.types.extend((0..f.n()).map(|_| f.n()));
        a.globals = In(a.section(6), 0).n();
        let mut c = In(a.section(10), 0);
        a.bodies = (0..c.n()).map(|_| { let n = c.n(); c.take(n); (c.1 - n, c.1) }).collect();
        a
    }
    fn section(&self, id: u8) -> &'a [u8] {
        self.sections.iter().find(|s| s.0 == id).map_or(&[0], |s| s.1)
    }
    fn sig(&self, f: usize) -> &Sig {
        &self.sigs[self.types[f]]
    }
    /// The notes about the code, without those that say nothing about texts and places in the table.
    fn notes(&self) -> Vec<Note> {
        let mut v = vec![];
        for (_, b) in self.sections.iter().filter(|s| s.0 == 0) {
            let mut r = In(b, 0);
            if r.name() == "reloc.CODE" {
                r.n();
                for _ in 0..r.n() {
                    let (kind, at) = (r.byte(), r.n());
                    let from = r.1;
                    r.n();
                    if matches!(kind, 3..=5) {
                        r.s();
                    }
                    if matches!(kind, 1..=5) {
                        v.push(Note { at, kind, rest: b[from..r.1].to_vec() });
                    }
                }
            }
        }
        v
    }
    /// The next instruction. `r` stands in the section of the code.
    fn next(&self, r: &mut In) -> Ins {
        let at = r.1;
        let op = r.byte();
        let mut i = Ins { at, end: 0, op, n: 0, labels: vec![], takes: 0, gives: 0 };
        (i.takes, i.gives) = match op {
            0x02..=0x04 => {
                let t = r.s();
                let g = if t < 0 { (t != -64) as usize } else { self.sigs[t as usize].1.len() };
                assert!(t < 0 || self.sigs[t as usize].0.is_empty(), "a block that takes values is not expected");
                ((op == 4) as usize, g)
            }
            0x0c | 0x0d => {
                i.n = r.n();
                i.labels = vec![i.n];
                ((op == 0x0d) as usize, 0)
            }
            0x0e => {
                i.labels = (0..=r.n()).map(|_| r.n()).collect();
                (1, 0)
            }
            0x10 => {
                i.n = r.n();
                let s = self.sig(i.n);
                (s.0.len(), s.1.len())
            }
            0x11 => {
                i.n = r.n();
                r.n();
                (self.sigs[i.n].0.len() + 1, self.sigs[i.n].1.len())
            }
            0x1a => (1, 0),
            0x1b => (3, 1),
            0x1c => {
                (0..r.n()).for_each(|_| _ = r.byte());
                (3, 1)
            }
            0x20..=0x24 => {
                i.n = r.n();
                match op { 0x20 | 0x23 => (0, 1), 0x22 => (1, 1), _ => (1, 0) }
            }
            0x28..=0x3e => {
                r.n();
                r.n();
                if op < 0x36 { (1, 1) } else { (2, 0) }
            }
            0x3f | 0x40 => {
                r.n();
                ((op == 0x40) as usize, 1)
            }
            0x41 | 0x42 => {
                r.s();
                (0, 1)
            }
            0x43 => { r.take(4); (0, 1) }
            0x44 => { r.take(8); (0, 1) }
            0x45 | 0x50 | 0x67..=0x69 | 0x79..=0x7b | 0x8b..=0x91 | 0x99..=0x9f | 0xa7..=0xc4 => (1, 1),
            0x46..=0xa6 => (2, 1),
            0xfc => match r.n() {
                0..=7 => (1, 1),
                10 => { r.take(2); (3, 0) }
                11 => { r.take(1); (3, 0) }
                k => panic!("instruction fc {k} is not expected"),
            },
            0x00 | 0x01 | 0x05 | 0x0b | 0x0f => (0, 0),
            _ => panic!("instruction {op:x} is not expected"),
        };
        i.end = r.1;
        i
    }
    /// The types of the locals of a body, its parameters first, and where its instructions begin.
    fn locals(&self, k: usize) -> (Vec<u8>, usize) {
        let mut r = In(self.section(10), self.bodies[k].0);
        let mut v = self.sig(self.imported + k).0.clone();
        for _ in 0..r.n() {
            let n = r.n();
            v.extend(std::iter::repeat_n(r.byte(), n));
        }
        (v, r.1)
    }
    /// Goes through a body: every place where a sequence begins or goes on after a jump, and the parts that begin at those of
    /// which `cold` says so.
    fn body(&self, k: usize, cold: &mut dyn FnMut() -> bool) -> (Vec<usize>, Vec<Part>) {
        let first = self.locals(k).1;
        let mut r = In(self.section(10), first);
        let gives = self.sig(self.imported + k).1.len();
        // The function itself is no part: what is never run at all lies in the rest as it is
        cold();
        let (mut starts, mut parts) = (vec![first], vec![]);
        let mut open = vec![Frame { op: 2, takes: gives, gives, height: 0, cold: None }];
        // How many values are waiting, and whether anybody can come here
        let (mut height, mut live) = (0, true);
        while !open.is_empty() {
            let i = self.next(&mut r);
            let mut goes_on = false;
            match i.op {
                2..=4 => {
                    height -= if live { i.takes } else { 0 };
                    open.push(Frame { op: i.op, takes: if i.op == 3 { 0 } else { i.gives }, gives: i.gives, height, cold: None });
                    goes_on = true;
                }
                5 | 0x0b => {
                    let f = &open[open.len() - 1];
                    if let Some(from) = f.cold {
                        parts.push(Part { from, to: i.at, falls: live, gives: f.gives, looped: open.iter().any(|f| f.op == 3), labels: open.iter().rev().map(|f| f.takes).collect() });
                    }
                    (height, live) = (f.height, true);
                    if i.op == 5 {
                        open.last_mut().into_iter().for_each(|f| f.cold = None);
                    } else {
                        height += f.gives;
                        open.pop();
                    }
                    goes_on = true;
                }
                0 | 0x0c | 0x0e | 0x0f => live = false,
                _ if live => {
                    height = height + i.gives - i.takes;
                    goes_on = i.op == 0x0d;
                }
                _ => {}
            }
            if let Some(f) = open.last_mut().filter(|f| goes_on && live && height == f.height) {
                starts.push(i.end);
                if cold() && f.cold.is_none() {
                    f.cold = Some(i.end);
                }
            }
        }
        (starts, parts)
    }
    /// Takes a part out: what stands in its place, the new function, and its type. `locals`: the types of those of the function,
    /// to which the call may add. Nothing if it is no gain, or if it would have to hand on values in a way that hardly occurs.
    fn taken(&self, k: usize, p: &Part, notes: &[Note], locals: &mut Vec<u8>, number: usize) -> Option<(Vec<u8>, Out, Sig)> {
        let code = self.section(10);
        let own = self.sig(self.imported + k);
        let (count, first) = self.locals(k);
        // Which locals are named here, set here, and named elsewhere
        let (mut here, mut set, mut other) = (BTreeSet::new(), BTreeSet::new(), (0..own.0.len()).collect::<BTreeSet<usize>>());
        let (mut exits, mut nest) = (BTreeSet::new(), 0);
        let function = p.labels.len() - 1;
        let mut r = In(code, first);
        while r.1 < self.bodies[k].1 {
            let i = self.next(&mut r);
            let inside = i.at >= p.from && i.at < p.to;
            if let 0x20..=0x22 = i.op {
                if inside { here.insert(i.n); } else { other.insert(i.n); }
                if inside && i.op != 0x20 { set.insert(i.n); }
            }
            if inside {
                match i.op { 2..=4 => nest += 1, 0x0b => nest -= 1, 0x0f => _ = exits.insert(function), _ => {} }
                for l in i.labels.iter().filter(|l| **l >= nest).map(|l| l - nest) {
                    if p.labels[l] > 0 && !(l == function && i.op == 0x0c) {
                        return None;
                    }
                    exits.insert(l);
                }
            }
        }
        // To come to the end of the function is to return
        let returns = p.falls && function == 0;
        let falls = p.falls && !returns;
        if returns {
            exits.insert(function);
        }
        if falls && p.gives > 0 || own.1.len() > 1 {
            return None;
        }
        let exits: Vec<usize> = exits.into_iter().collect();
        let place = |l: usize| exits.iter().position(|x| *x == l).unwrap_or(0);
        let value = own.1.first().copied().filter(|_| exits.contains(&function));
        let ways = exits.len() + falls as usize;
        let kept = |l: &usize| p.looped || other.contains(l);
        let gets: Vec<usize> = here.iter().copied().filter(kept).collect();
        // Whoever returns has no use for them
        let changed: Vec<usize> = if falls || exits.iter().any(|x| *x != function) { set.iter().copied().filter(kept).collect() } else { vec![] };
        let alone: Vec<usize> = here.iter().copied().filter(|l| !kept(l)).collect();
        let mut sig: Sig = (gets.iter().map(|l| count[*l]).collect(), changed.iter().map(|l| count[*l]).chain(value).collect());
        if ways > 1 {
            sig.1.push(0x7f);
        }
        // The new function
        let new: BTreeMap<usize, usize> = gets.iter().chain(&alone).enumerate().map(|(n, l)| (*l, n)).collect();
        let (result, way) = (new.len(), new.len() + value.is_some() as usize);
        let mut o = Out::default();
        header(&mut o.b, alone.iter().map(|l| count[*l]).chain(value).chain((ways > 1).then_some(0x7f)));
        let blocks = exits.len() + (ways > 1) as usize;
        (0..blocks).for_each(|_| o.b.extend([2, 0x40]));
        let leave = |o: &mut Out, nest: usize| {
            if value.is_some() {
                o.op(0x21, result);
            }
            o.op(0x0c, nest + place(function));
        };
        let (mut r, mut nest) = (In(code, p.from), 0);
        while r.1 < p.to {
            let i = self.next(&mut r);
            let label = |l: usize| if l < nest { l } else { nest + place(l - nest) };
            match i.op {
                0x20..=0x22 => o.op(i.op, new[&i.n]),
                0x0f => leave(&mut o, nest),
                0x0c if i.n == nest + function => leave(&mut o, nest),
                0x0c | 0x0d => o.op(i.op, label(i.n)),
                0x0e => {
                    o.op(0x0e, i.labels.len() - 1);
                    i.labels.iter().for_each(|l| u(&mut o.b, label(*l) as u64));
                }
                _ => o.copy(code, notes, i.at, i.end),
            }
            match i.op { 2..=4 => nest += 1, 0x0b => nest -= 1, _ => {} }
        }
        if returns {
            leave(&mut o, 0);
        } else if falls && ways > 1 {
            o.number(exits.len());
            o.op(0x21, way);
            o.op(0x0c, exits.len());
        }
        for k in 0..exits.len() {
            o.b.push(0x0b);
            if ways > 1 {
                o.number(k);
                o.op(0x21, way);
                o.op(0x0c, exits.len() - 1 - k);
            }
        }
        if ways > 1 {
            o.b.push(0x0b);
        }
        changed.iter().for_each(|l| o.op(0x20, new[l]));
        value.iter().for_each(|_| o.op(0x20, result));
        if ways > 1 {
            o.op(0x20, way);
        }
        o.b.push(0x0b);
        // The call in its place
        let mut c = Out::default();
        gets.iter().for_each(|l| c.op(0x20, *l));
        c.op(0x10, number);
        let mut more = |t: u8| { locals.push(t); locals.len() - 1 };
        let (way, result) = ((ways > 1).then(|| more(0x7f)), value.map(&mut more));
        way.iter().chain(&result).for_each(|l| c.op(0x21, *l));
        changed.iter().rev().for_each(|l| c.op(0x21, *l));
        for (k, l) in exits.iter().enumerate() {
            let last = !falls && k + 1 == exits.len();
            if let Some(way) = way.filter(|_| !last) {
                c.op(0x20, way);
                c.number(k);
                c.b.push(0x46);
            }
            match result.filter(|_| *l == function) {
                Some(v) if last => { c.op(0x20, v); c.b.push(0x0f); }
                Some(v) => { c.b.extend([4, 0x40]); c.op(0x20, v); c.b.extend([0x0f, 0x0b]); }
                None => c.op(if last { 0x0c } else { 0x0d }, *l),
            }
        }
        if ways == 0 {
            c.b.push(0);
        }
        // What the core has for it is the call and a small body that fetches the rest
        (p.to - p.from > c.b.len() + 2 * gets.len() + LEAST).then_some((c.b, o, sig))
    }
}
/// A part that is not longer than this is no gain.
const LEAST: usize = 40;
/// The locals of a body, as many as there are of one type at a time.
fn header(o: &mut Vec<u8>, types: impl Iterator<Item = u8>) {
    let v: Vec<u8> = types.collect();
    let groups: Vec<&[u8]> = v.chunk_by(|a, b| a == b).collect();
    u(o, groups.len() as u64);
    groups.iter().for_each(|g| { u(o, g.len() as u64); o.push(g[0]); });
}
/// The module with a mark at every place where a sequence begins or goes on, 32 in each of the globals `c0`, `c1` and so on, and
/// for each function its name and the number of bytes behind each of its marks.
pub fn marked(b: &[u8], names: &[String]) -> (Vec<u8>, String) {
    let a = All::read(b);
    let code = a.section(10);
    let (mut n, mut list, mut bodies) = (0, String::new(), vec![]);
    for (k, (from, to)) in a.bodies.iter().enumerate() {
        let starts = a.body(k, &mut || false).0;
        let mut o = code[*from..starts[0]].to_vec();
        list += &names[a.imported + k];
        for (j, at) in starts.iter().enumerate() {
            let next = starts.get(j + 1).copied().unwrap_or(*to);
            list += &format!(" {}", next - at);
            let g = a.globals + n / 32;
            o.push(0x23); u(&mut o, g as u64);
            o.push(0x41); s(&mut o, (1u32 << (n % 32)) as i32 as i64);
            o.extend([0x72, 0x24]); u(&mut o, g as u64);
            o.extend(&code[*at..next]);
            n += 1;
        }
        list.push('\n');
        bodies.push(o);
    }
    let more = n.div_ceil(32);
    let mut out = HEAD.to_vec();
    for (id, old) in a.sections.iter().filter(|s| s.0 != 0) {
        let (mut r, mut b) = (In(old, 0), vec![]);
        match id {
            6 | 7 => {
                u(&mut b, (r.n() + more) as u64);
                b.extend(&old[r.1..]);
                for g in 0..more {
                    if *id == 6 { b.extend([0x7f, 1, 0x41, 0, 0x0b]); } else { name(&mut b, &format!("c{g}")); b.push(3); u(&mut b, (a.globals + g) as u64); }
                }
            }
            10 => {
                u(&mut b, bodies.len() as u64);
                bodies.iter().for_each(|o| { u(&mut b, o.len() as u64); b.extend(o); });
            }
            _ => b.extend(*old),
        }
        section(&mut out, *id, &b);
    }
    (out, list)
}
/// The module with every part that no mark in `hit` stands in as a function of its own, and the functions that are run.
pub fn apart(b: &[u8], hit: &BTreeSet<usize>) -> (Vec<u8>, BTreeSet<usize>) {
    let mut a = All::read(b);
    let notes = a.notes();
    let mut mark = 0;
    let (mut bodies, mut fresh, mut types, mut run) = (vec![], vec![], vec![], BTreeSet::new());
    for k in 0..a.bodies.len() {
        let (from, to) = a.bodies[k];
        let first = mark;
        let mut parts = a.body(k, &mut || { mark += 1; !hit.contains(&(mark - 1)) }).1;
        if hit.contains(&first) {
            run.insert(a.imported + k);
        }
        let mut o = Out::default();
        if !hit.contains(&first) || parts.is_empty() {
            o.copy(a.section(10), &notes, from, to);
            bodies.push(o);
            continue;
        }
        // The outer ones first: what is inside of one goes with it
        parts.sort_by_key(|p| (p.from, std::cmp::Reverse(p.to)));
        let (mut types_of, mut at) = a.locals(k);
        let mut inner = Out::default();
        for p in parts {
            if p.from < at {
                continue;
            }
            let number = a.types.len() + fresh.len();
            if let Some((call, new, sig)) = a.taken(k, &p, &notes, &mut types_of, number) {
                inner.copy(a.section(10), &notes, at, p.from);
                inner.b.extend(call);
                at = p.to;
                fresh.push(new);
                types.push(a.sigs.iter().position(|s| *s == sig).unwrap_or_else(|| { a.sigs.push(sig); a.sigs.len() - 1 }));
            }
        }
        inner.copy(a.section(10), &notes, at, to);
        header(&mut o.b, types_of[a.sig(a.imported + k).0.len()..].iter().copied());
        let n = o.b.len();
        o.b.extend(inner.b);
        o.notes.extend(inner.notes.into_iter().map(|x| Note { at: x.at + n, ..x }));
        bodies.push(o);
    }
    println!("{} parts of functions lie apart", fresh.len());
    let first = a.types.len();
    let new = fresh.len();
    bodies.append(&mut fresh);
    let mut code = vec![];
    u(&mut code, bodies.len() as u64);
    let mut later = vec![];
    for o in bodies {
        u(&mut code, o.b.len() as u64);
        later.extend(o.notes.into_iter().map(|n| Note { at: n.at + code.len(), ..n }));
        code.extend(o.b);
    }
    let mut out = HEAD.to_vec();
    for (id, old) in &a.sections {
        let (mut r, mut b) = (In(old, 0), vec![]);
        match id {
            1 => {
                u(&mut b, a.sigs.len() as u64);
                for s in &a.sigs {
                    b.push(0x60);
                    for v in [&s.0, &s.1] { u(&mut b, v.len() as u64); b.extend(v); }
                }
            }
            3 => {
                u(&mut b, (r.n() + new) as u64);
                b.extend(&old[r.1..]);
                types.iter().for_each(|t| u(&mut b, *t as u64));
            }
            10 => b.append(&mut code),
            0 => {
                let what = r.name();
                name(&mut b, &what);
                match what.as_str() {
                    "reloc.CODE" => {
                        u(&mut b, r.n() as u64);
                        u(&mut b, later.len() as u64);
                        later.iter().for_each(|n| { b.push(n.kind); u(&mut b, n.at as u64); b.extend(&n.rest); });
                    }
                    "name" => while r.more() {
                        let (sub, n) = (r.byte(), r.n());
                        let mut q = In(r.take(n), 0);
                        let mut c = vec![];
                        if sub == 1 {
                            u(&mut c, (q.n() + new) as u64);
                            c.extend(&q.0[q.1..]);
                            (0..new).for_each(|k| { u(&mut c, (first + k) as u64); name(&mut c, &format!("part {k}")); });
                        } else {
                            c.extend(q.0);
                        }
                        section(&mut b, sub, &c);
                    },
                    _ => b.extend(&old[r.1..]),
                }
            }
            _ => b.extend(*old),
        }
        section(&mut out, *id, &b);
    }
    (out, run)
}
#[cfg(test)]
mod tests {
    use super::*;
    /// `f(x)`: if x is not 0, y = x + 1 a few times and return y. Otherwise y = 5 and x = 6; then return x + y.
    fn module() -> Vec<u8> {
        let mut all = HEAD.to_vec();
        section(&mut all, 1, &[1, 0x60, 1, 0x7f, 1, 0x7f]);
        section(&mut all, 3, &[1, 0]);
        // Rust's modules always have globals, and a list without one stands for them
        section(&mut all, 6, &[0]);
        section(&mut all, 7, &[1, 1, b'f', 0, 0]);
        let step = [0x20, 0, 0x41, 1, 0x6a, 0x21, 1].repeat(12);
        let body = [&[1, 1, 0x7f, 2, 0x40, 0x20, 0, 0x45, 0x0d, 0][..], &step, &[0x20, 1, 0x0f, 0x0b, 0x41, 5, 0x21, 1, 0x41, 6, 0x21, 0, 0x20, 0, 0x20, 1, 0x6a, 0x0b]].concat();
        section(&mut all, 10, &[&[1, body.len() as u8], &body[..]].concat());
        all
    }
    #[test]
    fn what_nobody_comes_to_is_a_function() {
        let all = module();
        let a = All::read(&all);
        // At the beginning, in the block, behind the jump and behind the block
        assert_eq!(a.body(0, &mut || false).0.len(), 4);
        let (marked, list) = marked(&all, &["f".into()]);
        assert_eq!(list, "f 2 5 88 14\n");
        assert_eq!(All::read(&marked).globals, 1);
        let (new, run) = apart(&all, &[0, 1, 3].into());
        let n = All::read(&new);
        assert_eq!((n.bodies.len(), run), (2, [0].into()));
        // It gets x and y, because both are named outside of it as well, and returns y
        assert_eq!(n.sig(1), &(vec![0x7f, 0x7f], vec![0x7f]));
        assert!(n.bodies[0].1 - n.bodies[0].0 < 40);
        // get x, call, keep, return: the places are the same as before
        assert_eq!(n.body(0, &mut || false).0.len(), 4);
        // Everything is come to, or nothing: then no part is taken out
        assert_eq!((All::read(&apart(&all, &[0, 1, 2, 3].into()).0).bodies.len(), apart(&all, &BTreeSet::new()).1.len()), (1, 0));
    }
    /// A part of a loop that leaves it in two ways and changes a local has to say which way it went.
    #[test]
    fn ways_out_have_numbers() {
        let mut all = HEAD.to_vec();
        section(&mut all, 1, &[1, 0x60, 1, 0x7f, 0]);
        section(&mut all, 3, &[1, 0]);
        let step = [0x20, 0, 0x41, 1, 0x6b, 0x21, 0].repeat(12);
        // block loop (x; if step.. (x; br_if out) (x; br_if again) end) end end
        let body = [&[0, 2, 0x40, 3, 0x40, 0x20, 0, 4, 0x40][..], &step, &[0x20, 0, 0x0d, 2, 0x20, 0, 0x0d, 1, 0x0b, 0x0b, 0x0b, 0x0b]].concat();
        section(&mut all, 10, &[&[1, body.len() as u8], &body[..]].concat());
        let starts = All::read(&all).body(0, &mut || false).0.len();
        let n = apart(&all, &(0..starts).filter(|k| *k != 3).collect()).0;
        let n = All::read(&n);
        assert_eq!(n.sig(1), &(vec![0x7f], vec![0x7f, 0x7f]), "x, and x and the way");
        let ops: Vec<u8> = { let mut r = In(n.section(10), n.locals(0).1); std::iter::from_fn(|| (r.1 < n.bodies[0].1).then(|| n.next(&mut r).op)).collect() };
        assert_eq!(ops, [2, 3, 0x20, 4, 0x20, 0x10, 0x21, 0x21, 0x20, 0x41, 0x46, 0x0d, 0x20, 0x41, 0x46, 0x0d, 0x0b, 0x0b, 0x0b, 0x0b]);
    }
}
