//! Cuts a finished WebAssembly module in two: the core, which a page loads before it can answer, and the rest, which it
//! fetches afterwards or when a function in it is first called.
//!
//!     quod-split all.wasm hot.txt core.wasm rest.wasm [table...]
//!     quod-split all.wasm whole.wasm                   only takes out the names
//!
//! No source changes. `hot.txt` names the functions that everyday questions run (`scripts/hot.js` finds them out); they and
//! nothing else make the core. A function of the rest that the core can call gets a place in the table of the module, and in
//! the core a small body that asks the host for the rest if it is not there yet and then calls through that place. The rest,
//! when it arrives, writes its real functions into the places. Both share one memory and one stack, so nothing is copied and
//! nothing is translated, and an answer cannot depend on where a function lies. A name that is missing from the list, because
//! a function is new or was renamed, costs time and never a wrong answer. Halves of two different modules do not fit
//! together: the core gives the rest its flag under a name with a number made from the whole, and without that name the
//! browser refuses to join them.
//!
//! A table is a file that lies in the memory of the module as it is, from an `include_str!`. It goes with the rest if no
//! function of the core and no other data name a place in it; the core has nothing but zeros there. Otherwise it stays, and
//! that is said: a function that reads a table should do only that, and not be inlined.
#![forbid(unsafe_code)]
use std::collections::{BTreeMap, BTreeSet};

struct In<'a>(&'a [u8], usize);
impl<'a> In<'a> {
    fn byte(&mut self) -> u8 {
        self.1 += 1;
        self.0[self.1 - 1]
    }
    fn u(&mut self) -> u64 {
        let (mut r, mut s) = (0, 0);
        loop {
            let b = self.byte();
            r |= ((b & 127) as u64) << s;
            s += 7;
            if b < 128 {
                return r;
            }
        }
    }
    fn n(&mut self) -> usize {
        self.u() as usize
    }
    /// Signed numbers are only passed over or are small.
    fn s(&mut self) -> i64 {
        let (mut r, mut s) = (0i64, 0);
        loop {
            let b = self.byte();
            r |= ((b & 127) as i64) << s;
            s += 7;
            if b < 128 {
                return if s < 64 && b & 64 != 0 { r | -1 << s } else { r };
            }
        }
    }
    fn take(&mut self, n: usize) -> &'a [u8] {
        self.1 += n;
        &self.0[self.1 - n..self.1]
    }
    fn name(&mut self) -> String {
        let n = self.n();
        String::from_utf8_lossy(self.take(n)).into_owned()
    }
    fn more(&self) -> bool {
        self.1 < self.0.len()
    }
}
fn u(o: &mut Vec<u8>, mut v: u64) {
    while v > 127 {
        o.push(v as u8 | 128);
        v >>= 7;
    }
    o.push(v as u8);
}
fn s(o: &mut Vec<u8>, mut v: i64) {
    loop {
        let b = v as u8 & 127;
        v >>= 7;
        if v == 0 && b & 64 == 0 || v == -1 && b & 64 != 0 {
            return o.push(b);
        }
        o.push(b | 128);
    }
}
fn name(o: &mut Vec<u8>, t: &str) {
    u(o, t.len() as u64);
    o.extend(t.bytes());
}
fn section(o: &mut Vec<u8>, id: u8, body: &[u8]) {
    o.push(id);
    u(o, body.len() as u64);
    o.extend(body);
}
/// Goes through the instructions of a body and calls `f` with each place that names a function (0), a global (1) or perhaps
/// an address (2): where it begins, where it ends, and the number.
fn walk(code: &[u8], f: &mut dyn FnMut(u8, usize, usize, usize)) {
    let mut r = In(code, 0);
    for _ in 0..r.n() {
        r.n();
        r.byte();
    }
    let mut bits = 0;
    while r.more() {
        let op = r.byte();
        let at = r.1;
        match op {
            0x02..=0x04 | 0xd0 => _ = r.s(),
            0x0c | 0x0d | 0x20..=0x22 | 0x25 | 0x26 | 0x3f | 0x40 => _ = r.n(),
            0x0e => (0..=r.n()).for_each(|_| _ = r.n()),
            0x10 | 0x12 | 0xd2 => {
                let n = r.n();
                f(0, at, r.1, n);
            }
            0x23 | 0x24 => {
                let n = r.n();
                f(1, at, r.1, n);
            }
            0x11 | 0x13 => {
                r.n();
                r.n();
            }
            0x28..=0x3e => {
                r.n();
                let n = r.n();
                f(2, at, r.1, n);
            }
            0x1c => (0..r.n()).for_each(|_| _ = r.byte()),
            0x41 => {
                let n = r.s();
                // Before a multiplication, "and", "or" and the like it is a number or some bits, and no address; and what is
                // left after "and" is compared with the same bits
                if matches!(code.get(r.1), Some(0x6c | 0x71..=0x78)) {
                    bits = n;
                } else if n != bits {
                    f(2, at, r.1, n as u32 as usize);
                }
            }
            0x42 => _ = r.s(),
            0x43 => _ = r.take(4),
            0x44 => _ = r.take(8),
            0xfc => match r.n() {
                0..=7 => {}
                10 | 12 | 14 => {
                    r.n();
                    r.n();
                }
                11 | 15..=17 => _ = r.n(),
                k => panic!("instruction fc {k} is not expected"),
            },
            0x00 | 0x01 | 0x05 | 0x0b | 0x0f | 0x1a | 0x1b | 0x45..=0xc4 | 0xd1 => {}
            _ => panic!("instruction {op:x} is not expected"),
        }
    }
}
/// The names in a mangled name (RFC 2603) without the hashes of crates: `_RNvNtCs1a_9quod_expr5parse5parse` is
/// `quod_expr.parse.parse`. So a list of names outlives a new compiler and a new version.
fn path(name: &str) -> String {
    let b = name.as_bytes();
    let (mut v, mut i): (Vec<&str>, usize) = (vec![], if name.starts_with("_R") { 2 } else { return name.into() });
    while i < b.len() {
        match b[i] {
            // A hash or a number, up to its underscore
            b's' | b'B' => i += name[i..].find('_').map_or(b.len(), |n| n + 1),
            b'1'..=b'9' => {
                let digits = b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
                let from = i + digits + (b.get(i + digits) == Some(&b'_')) as usize;
                let to = (from + name[i..i + digits].parse().unwrap_or(0)).min(b.len());
                v.push(&name[from..to]);
                i = to;
            }
            _ => i += 1,
        }
    }
    v.join(".")
}
/// The parts of a module, as they stand in the file.
struct Module<'a> {
    sections: Vec<(u8, &'a [u8])>,
    /// How many arguments each type of function takes.
    params: Vec<usize>,
    /// The type of each function, those of the host first.
    types: Vec<usize>,
    /// Functions of the host.
    imported: usize,
    code: Vec<&'a [u8]>,
    /// What stands in the table of functions.
    table: BTreeMap<usize, usize>,
    names: Vec<String>,
}
impl<'a> Module<'a> {
    fn section(&self, id: u8) -> &'a [u8] {
        self.sections.iter().find(|s| s.0 == id).map_or(&[0], |s| s.1)
    }
    fn read(bytes: &'a [u8]) -> Module<'a> {
        let mut r = In(bytes, 8);
        let mut m = Module { sections: vec![], params: vec![], types: vec![], imported: 0, code: vec![], table: BTreeMap::new(), names: vec![] };
        while r.more() {
            let id = r.byte();
            let n = r.n();
            m.sections.push((id, r.take(n)));
        }
        let mut t = In(m.section(1), 0);
        for _ in 0..t.n() {
            assert_eq!(t.byte(), 0x60);
            let p = t.n();
            t.take(p);
            let n = t.n();
            t.take(n);
            m.params.push(p);
        }
        let mut i = In(m.section(2), 0);
        for _ in 0..i.n() {
            let _ = (i.name(), i.name());
            assert_eq!(i.byte(), 0, "only functions are imported");
            m.types.push(i.n());
        }
        m.imported = m.types.len();
        let mut f = In(m.section(3), 0);
        m.types.extend((0..f.n()).map(|_| f.n()));
        let mut c = In(m.section(10), 0);
        m.code = (0..c.n()).map(|_| { let n = c.n(); c.take(n) }).collect();
        let mut e = In(m.section(9), 0);
        for _ in 0..e.n() {
            assert_eq!((e.n(), e.byte()), (0, 0x41), "one plain table");
            let from = e.s() as usize;
            assert_eq!(e.byte(), 0x0b);
            for k in 0..e.n() {
                m.table.insert(from + k, e.n());
            }
        }
        m.names = vec![String::new(); m.types.len()];
        for (_, b) in m.sections.iter().filter(|s| s.0 == 0) {
            let mut r = In(b, 0);
            if r.name() == "name" {
                while r.more() {
                    let (id, n) = (r.byte(), r.n());
                    let mut q = In(r.take(n), 0);
                    if id == 1 {
                        (0..q.n()).for_each(|_| { let k = q.n(); m.names[k] = q.name(); });
                    }
                }
            }
        }
        m
    }
    fn body(&self, f: usize) -> &'a [u8] {
        self.code[f - self.imported]
    }
    /// The pieces of memory that are not empty at the start: where each begins, and what is in it.
    fn data(&self) -> Vec<(usize, &'a [u8])> {
        let mut d = In(self.section(11), 0);
        (0..d.n()).map(|_| {
            assert_eq!((d.n(), d.byte()), (0, 0x41), "data has a fixed place");
            let at = d.s() as u32 as usize;
            assert_eq!(d.byte(), 0x0b);
            let n = d.n();
            (at, d.take(n))
        }).collect()
    }
    /// Functions (0), globals (1) or addresses (2) that a function names.
    fn uses(&self, f: usize, what: u8) -> BTreeSet<usize> {
        let mut v = BTreeSet::new();
        walk(self.body(f), &mut |w, _, _, n| if w == what { v.insert(n); });
        v
    }
}
/// A body with other numbers for functions and globals.
fn renumbered(old: &[u8], of: impl Fn(u8, usize) -> usize) -> Vec<u8> {
    let (mut new, mut from) = (vec![], 0);
    walk(old, &mut |w, at, to, n| {
        if w > 1 {
            return;
        }
        new.extend(&old[from..at]);
        u(&mut new, of(w, n) as u64);
        from = to;
    });
    new.extend(&old[from..]);
    new
}
fn pieces(o: &mut Vec<u8>, v: &Data) {
    u(o, v.len() as u64);
    for (at, b) in v {
        o.extend([0, 0x41]);
        s(o, *at as u32 as i32 as i64);
        o.push(0x0b);
        u(o, b.len() as u64);
        o.extend(*b);
    }
}
type Data<'a> = Vec<(usize, &'a [u8])>;
/// The data that stays in the core, and the tables that go with the rest.
fn shared<'a>(m: &Module<'a>, core: &[usize], tables: &[(String, Vec<u8>)]) -> (Data<'a>, Data<'a>) {
    let (mut stay, mut go) = (m.data(), Data::new());
    let named: BTreeMap<usize, usize> = core.iter().flat_map(|f| m.uses(*f, 2).into_iter().map(|a| (a, *f))).collect();
    for (file, t) in tables {
        let Some((k, at)) = stay.iter().enumerate().find_map(|(k, d)| find(d.1, t).map(|i| (k, i))) else {
            println!("           {file} is not in the module as it is");
            continue;
        };
        let (start, b) = stay[k];
        let (from, to) = (start + at, start + at + t.len());
        // The place right behind it is the end of a loop over it
        if let Some((_, f)) = named.range(from..=to).next() {
            println!("           {file} stays in the core, because {} reads it", path(&m.names[*f]));
            continue;
        }
        // A text that other data names is named by its first place, and a pointer lies at a place that 4 divides
        let points = stay.iter().any(|(a, b)| b.get(a.wrapping_neg() % 4..).is_some_and(|b| b.chunks_exact(4).any(|w| w == (from as u32).to_le_bytes())));
        if points {
            println!("           {file} stays in the core, because other data points to it");
            continue;
        }
        go.push((from, &b[at..at + t.len()]));
        stay.splice(k..=k, [(start, &b[..at]), (to, &b[at + t.len()..])]);
    }
    stay.retain(|d| !d.1.is_empty());
    (stay, go)
}
fn find(b: &[u8], t: &[u8]) -> Option<usize> {
    let first = t.get(..16)?;
    b.windows(16).enumerate().filter(|w| w.1 == first).map(|w| w.0).find(|i| b[*i..].starts_with(t))
}
const HEAD: &[u8] = b"\0asm\x01\0\0\0";
/// Core and rest; `mark` tells this module from every other.
fn cut(m: &Module, hot: &BTreeSet<&str>, tables: &[(String, Vec<u8>)], mark: &str) -> (Vec<u8>, Vec<u8>) {
    let all = m.types.len();
    let mut exports: Vec<(&[u8], u8, usize)> = vec![];
    let mut x = In(m.section(7), 0);
    for _ in 0..x.n() {
        let at = x.1;
        x.name();
        exports.push((&x.0[at..x.1], x.byte(), x.n()));
    }
    let entry: BTreeSet<usize> = exports.iter().filter(|e| e.1 == 0).map(|e| e.2).collect();
    let stays = |f: usize| f < m.imported || entry.contains(&f) || hot.contains(path(&m.names[f]).as_str());
    let (core, rest): (Vec<usize>, Vec<usize>) = (m.imported..all).partition(|f| stays(*f));
    let cold: BTreeSet<usize> = rest.iter().copied().collect();
    let (stay, go) = shared(m, &core, tables);
    // Functions of the rest that the core can come to, and their places in the table: old ones, and new ones at its end
    let mut place: BTreeMap<usize, usize> = m.table.iter().rev().filter(|s| cold.contains(s.1)).map(|s| (*s.1, *s.0)).collect();
    let end = m.table.last_key_value().map_or(1, |s| s.0 + 1);
    let mut fresh: Vec<usize> = vec![];
    for f in core.iter().flat_map(|f| m.uses(*f, 0)).filter(|f| cold.contains(f)) {
        place.entry(f).or_insert_with(|| { fresh.push(f); end + fresh.len() - 1 });
    }

    // ---------- the rest ----------
    let need: BTreeSet<usize> = rest.iter().flat_map(|f| m.uses(*f, 0)).filter(|f| !cold.contains(f)).collect();
    let globals: BTreeSet<usize> = rest.iter().flat_map(|f| m.uses(*f, 1)).collect();
    let number: BTreeMap<usize, usize> = need.iter().chain(&rest).enumerate().map(|(n, f)| (*f, n)).collect();
    let global: BTreeMap<usize, usize> = globals.iter().enumerate().map(|(n, g)| (*g, n)).collect();
    let mut r = HEAD.to_vec();
    section(&mut r, 1, m.section(1));
    let mut b = vec![];
    u(&mut b, (need.len() + globals.len() + 3) as u64);
    for f in &need { name(&mut b, "core"); name(&mut b, &format!("f{f}")); b.push(0); u(&mut b, m.types[*f] as u64); }
    for g in &globals { name(&mut b, "core"); name(&mut b, &format!("g{g}")); b.extend([3, 0x7f, 1]); }
    name(&mut b, "core"); name(&mut b, mark); b.extend([3, 0x7f, 1]);
    name(&mut b, "core"); name(&mut b, "memory"); b.extend([2, 0, 1]);
    name(&mut b, "core"); name(&mut b, "table"); b.extend([1, 0x70, 0, 1]);
    section(&mut r, 2, &b);
    b.clear();
    u(&mut b, rest.len() as u64);
    rest.iter().for_each(|f| u(&mut b, m.types[*f] as u64));
    section(&mut r, 3, &b);
    b.clear();
    let slots: BTreeMap<usize, usize> = m.table.iter().filter(|s| cold.contains(s.1)).map(|s| (*s.0, *s.1)).chain(fresh.iter().enumerate().map(|(k, f)| (end + k, *f))).collect();
    u(&mut b, slots.len() as u64);
    for (at, f) in &slots { b.extend([0, 0x41]); s(&mut b, *at as i64); b.extend([0x0b, 1]); u(&mut b, number[f] as u64); }
    section(&mut r, 9, &b);
    b.clear();
    u(&mut b, rest.len() as u64);
    for f in &rest {
        let new = renumbered(m.body(*f), |w, n| if w == 0 { number[&n] } else { global[&n] });
        u(&mut b, new.len() as u64);
        b.extend(new);
    }
    section(&mut r, 10, &b);
    b.clear();
    pieces(&mut b, &go);
    section(&mut r, 11, &b);

    // ---------- the core ----------
    // `quod_load` comes after the other functions of the host, and moves those of the module by one
    let load = m.imported;
    let now = |f: usize| f + (f >= load) as usize;
    let mut g = In(m.section(6), 0);
    let (own, inits) = (g.n(), g.1);
    let mut types = m.section(1).to_vec();
    let mut t = In(&types, 0);
    let (count, after) = (t.n(), t.1);
    let mut new = vec![];
    u(&mut new, count as u64 + 1);
    new.extend(&types[after..]);
    new.extend([0x60, 0, 0]);
    types = new;
    let mut o = HEAD.to_vec();
    for (id, old) in &m.sections {
        let mut b = vec![];
        let mut i = In(old, 0);
        match id {
            0 => continue,
            1 => b = types.clone(),
            2 => {
                u(&mut b, i.n() as u64 + 1);
                b.extend(&old[i.1..]);
                name(&mut b, "env"); name(&mut b, "quod_load"); b.push(0); u(&mut b, count as u64);
            }
            4 => {
                assert_eq!((i.n(), i.byte()), (1, 0x70), "one table of functions");
                let limited = i.byte();
                let size = i.n() + fresh.len();
                b.extend([1, 0x70, limited]);
                u(&mut b, size as u64);
                if limited == 1 { u(&mut b, (i.n() + fresh.len()) as u64); }
            }
            6 => {
                // One more: whether the rest is there
                u(&mut b, own as u64 + 1);
                b.extend(&old[inits..]);
                b.extend([0x7f, 1, 0x41, 0, 0x0b]);
            }
            7 => {
                u(&mut b, (exports.len() + need.len() + globals.len() + 2) as u64);
                for (n, kind, k) in &exports { b.extend(*n); b.push(*kind); u(&mut b, if *kind == 0 { now(*k) } else { *k } as u64); }
                for f in &need { name(&mut b, &format!("f{f}")); b.push(0); u(&mut b, now(*f) as u64); }
                for g in &globals { name(&mut b, &format!("g{g}")); b.push(3); u(&mut b, *g as u64); }
                name(&mut b, mark); b.push(3); u(&mut b, own as u64);
                name(&mut b, "table"); b.extend([1, 0]);
            }
            8 => u(&mut b, now(i.n()) as u64),
            9 => {
                let places: Vec<(usize, usize)> = m.table.iter().map(|s| (*s.0, *s.1)).chain(fresh.iter().enumerate().map(|(k, f)| (end + k, *f))).collect();
                let runs: Vec<&[(usize, usize)]> = places.chunk_by(|a, b| a.0 + 1 == b.0).collect();
                u(&mut b, runs.len() as u64);
                for run in runs {
                    b.extend([0, 0x41]); s(&mut b, run[0].0 as i64); b.push(0x0b);
                    u(&mut b, run.len() as u64);
                    run.iter().for_each(|p| u(&mut b, now(p.1) as u64));
                }
            }
            10 => {
                u(&mut b, m.code.len() as u64);
                for f in m.imported..all {
                    let mut one = vec![0];
                    match place.get(&f) {
                        _ if !cold.contains(&f) => one = renumbered(m.body(f), |w, n| if w == 0 { now(n) } else { n }),
                        Some(at) => {
                            // if not there { quod_load(); there = 1 }
                            one.push(0x23); u(&mut one, own as u64); one.extend([0x45, 0x04, 0x40, 0x10]); u(&mut one, load as u64);
                            one.extend([0x41, 1, 0x24]); u(&mut one, own as u64); one.push(0x0b);
                            (0..m.params[m.types[f]]).for_each(|p| { one.push(0x20); u(&mut one, p as u64); });
                            one.push(0x41); s(&mut one, *at as i64); one.push(0x11); u(&mut one, m.types[f] as u64); one.extend([0, 0x0b]);
                        }
                        // Only the rest calls it
                        None => one.extend([0x00, 0x0b]),
                    }
                    u(&mut b, one.len() as u64);
                    b.extend(one);
                }
            }
            11 => pieces(&mut b, &stay),
            12 => u(&mut b, stay.len() as u64),
            _ => b.extend(*old),
        }
        section(&mut o, *id, &b);
    }
    println!("{} functions in the core, {} in the rest, {} of those can be called from the core", core.len(), rest.len(), place.len());
    (o, r)
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (from, whole, cuts) = match &a[..] {
        [from, whole] => (from, Some(whole), None),
        [from, list, core, rest, tables @ ..] => (from, None, Some((list, core, rest, tables))),
        _ => {
            eprintln!("quod-split all.wasm hot.txt core.wasm rest.wasm [table...], or quod-split all.wasm whole.wasm");
            std::process::exit(2);
        }
    };
    let bytes = std::fs::read(from).expect("a module");
    let m = Module::read(&bytes);
    let write = |file: &str, b: &[u8]| {
        std::fs::write(file, b).expect("written");
        println!("{:>10} bytes  {file}", b.len());
    };
    let mut plain = HEAD.to_vec();
    m.sections.iter().filter(|s| s.0 != 0).for_each(|(id, b)| section(&mut plain, *id, b));
    if let Some(whole) = whole {
        write(whole, &plain);
    }
    if let Some((list, core, rest, tables)) = cuts {
        assert!(m.names.iter().any(|n| !n.is_empty()), "to be cut, a module needs the names of its functions");
        let list = std::fs::read_to_string(list).expect("the list of functions");
        let mark = format!("quod-{:016x}", plain.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3)));
        let (c, r) = cut(&m, &list.lines().collect(), &tables.iter().map(|t| (t.clone(), std::fs::read(t).expect("a table"))).collect::<Vec<_>>(), &mark);
        write(core, &c);
        write(rest, &r);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_without_hashes() {
        assert_eq!(path("_RNvNtCs1a_9quod_expr5parse5parse"), "quod_expr.parse.parse");
        assert_eq!(path("_RNvNtCsZZ9_9quod_expr5parse5parse"), "quod_expr.parse.parse");
        assert_eq!(path("memcpy"), "memcpy");
    }
    /// `answer(x) = twice(x)`, and `twice`, `lone` in the rest: the core keeps every number, the rest only its own bodies.
    #[test]
    fn a_small_module() {
        let mut all = HEAD.to_vec();
        section(&mut all, 1, &[1, 0x60, 1, 0x7f, 1, 0x7f]);
        section(&mut all, 2, &[0]);
        section(&mut all, 3, &[3, 0, 0, 0]);
        section(&mut all, 4, &[1, 0x70, 1, 2, 2]);
        section(&mut all, 5, &[1, 0, 1]);
        section(&mut all, 6, &[1, 0x7f, 1, 0x41, 7, 0x0b]);
        section(&mut all, 7, &[2, 6, b'a', b'n', b's', b'w', b'e', b'r', 0, 0, 6, b'm', b'e', b'm', b'o', b'r', b'y', 2, 0]);
        section(&mut all, 9, &[1, 0, 0x41, 1, 0x0b, 1, 2]);
        section(&mut all, 10, &[3, 6, 0, 0x20, 0, 0x10, 1, 0x0b, 7, 0, 0x20, 0, 0x23, 0, 0x6a, 0x0b, 4, 0, 0x20, 0, 0x0b]);
        let m = Module::read(&all);
        assert_eq!((m.types.len(), m.table.get(&1)), (3, Some(&2)));
        let (core, rest) = cut(&m, &BTreeSet::new(), &[], "mark");
        let (c, r) = (Module::read(&core), In(&rest, 8));
        // `quod_load` comes first now, and `twice` has a place behind the one of `lone`
        assert_eq!((c.imported, c.types.len()), (1, 4));
        assert_eq!(c.table, BTreeMap::from([(1, 3), (2, 2)]));
        assert_eq!(c.uses(1, 0), BTreeSet::from([2]));
        assert_eq!(c.uses(2, 0), BTreeSet::from([0]), "asks the host, then calls through the table");
        assert!(r.more() && rest.windows(4).any(|w| w == b"mark"));
    }    /// Two tables behind each other at 1024: `answer` reads the first, and only `lone` the second.
    #[test]
    fn tables_go_with_those_who_read_them() {
        let (a, b) = ([b'a'; 20], [b'b'; 20]);
        let mut all = HEAD.to_vec();
        section(&mut all, 1, &[1, 0x60, 1, 0x7f, 1, 0x7f]);
        section(&mut all, 2, &[0]);
        section(&mut all, 3, &[2, 0, 0]);
        section(&mut all, 7, &[1, 1, b'x', 0, 0]);
        // i32.const 1024 + 4; drop; local.get 0, and local.get 0; i32.load8_u offset=1024 + 24
        section(&mut all, 10, &[2, 8, 0, 0x41, 0x84, 8, 0x1a, 0x20, 0, 0x0b, 8, 0, 0x20, 0, 0x2d, 0, 0x98, 8, 0x0b]);
        let mut d = vec![];
        pieces(&mut d, &vec![(1024, &[&a[..], &[0; 4], &b[..], &[7; 4]].concat()[..])]);
        section(&mut all, 11, &d);
        let m = Module::read(&all);
        assert_eq!(m.uses(1, 2), BTreeSet::from([1048]));
        let both = [("a".to_string(), a.to_vec()), ("b".to_string(), b.to_vec())];
        let (stay, go) = shared(&m, &[0], &both);
        assert_eq!(go, [(1048, &b[..])]);
        assert_eq!(stay, [(1024, &[&a[..], &[0; 4]].concat()[..]), (1068, &[7; 4][..])]);
        assert_eq!(shared(&m, &[0, 1], &both).1, [], "both are read by the core");
    }
}
