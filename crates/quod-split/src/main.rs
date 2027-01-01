//! Cuts a finished WebAssembly module in parts: the core, which a page loads before it can answer, and about two hundred others.
//! Each of these is fetched at the moment when a question first comes to one of its functions.
//!
//!     quod-split all.wasm hot.txt web target/costs.tsv target/heavy.tsv    writes web/core.qz and web/parts/*.part
//!     quod-split all.wasm marked.wasm marks.txt        with a mark at every branch, to see which of them are come to
//!     quod-split all.wasm whole.wasm                   only takes out the names
//!     quod-split squeeze some.wasm some.qz             packs a module smaller than a server does, see [`squeeze`]
//!
//! `hot.txt` says what everyday questions run: after the line `marks` the numbers of the marks that they came to, which fit this
//! very module only; after `often` those that many other questions come to, and after each other word those that a few of them come to,
//! for a part with this name. Without the first line it names functions, and those are taken whole. The branches of a function that nobody came to are functions as well by now,
//! see [`parts`]. What is not in the core lies together with what is likely to be wanted at the same time: first by how many
//! questions come to it, then by the area or the crate it belongs to.
//!
//! A part calls a function of another one through a place in the table of the module. Until that part is there, the place has a
//! small function, a door, which tells the page the number of the place, waits, and calls what stands there then. The page makes
//! the doors itself (web/join.js), from a list that the core carries: that is shorter than they are. It also has the names of
//! the parts. The page fetches the file and joins it: the part writes its functions into their places. All share one memory and one stack, so nothing is copied and nothing is translated, an
//! answer cannot depend on where a function lies, and nothing has to be asked again. What is missing from the lists, because a
//! function is new or was renamed, costs time and never a wrong answer. Parts of two different modules do not fit together: the
//! core gives the others a global under a name with a number made from the whole, and without that name the browser refuses to
//! join them. Every part needs only the core, so they can come in any order.
//!
//! The texts and tables of the program go with the functions that name them, if the linker was told to keep its notes
//! (`--emit-relocs`): what no function of the core names, nor anything that one of these names, is written into the memory
//! together with the part that needs it. What two parts need, both of them bring: it never changes, so it may be written twice.
//! What can change stays in the core. Without the notes all of it is there.
#![forbid(unsafe_code)]
mod parts;
mod squeeze;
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
/// Goes through the instructions of a body and calls `f` with each place that names a function (0) or a global (1), and with
/// each constant (2), distance (3) of an address, type of a call through the table (4) and of a block (5): where it begins, where it ends, and the number.
fn walk(code: &[u8], f: &mut dyn FnMut(u8, usize, usize, usize)) {
    let mut r = In(code, 0);
    for _ in 0..r.n() {
        r.n();
        r.byte();
    }
    while r.more() {
        let op = r.byte();
        let at = r.1;
        match op {
            0x02..=0x04 | 0xd0 => {
                let n = r.s();
                if n >= 0 && op != 0xd0 { f(5, at, r.1, n as usize); }
            }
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
                let n = r.n();
                f(4, at, r.1, n);
                r.n();
            }
            0x28..=0x3e => {
                r.n();
                let at = r.1;
                let n = r.n();
                f(3, at, r.1, n);
            }
            0x1c => (0..r.n()).for_each(|_| _ = r.byte()),
            0x41 => {
                let n = r.s();
                f(2, at, r.1, n as usize);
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
/// `quod_expr.parse.parse`, and the second closure in it `quod_expr.parse.parse.s_`. So a list of names outlives a new compiler and a new version.
fn path(name: &str) -> String {
    let b = name.as_bytes();
    let (mut v, mut i): (Vec<&str>, usize) = (vec![], if name.starts_with("_R") { 2 } else { return name.into() });
    while i < b.len() {
        match b[i] {
            // The number of `body::<25>` is part of the name, for each is a function of its own
            b'K' => {
                let to = name[i..].find('_').map_or(b.len(), |n| i + n);
                v.push(&name[i..to]);
                i = to + 1;
            }
            // The hash of a crate, or the place of a name said before
            b's' | b'B' => {
                let to = name[i..].find('_').map_or(b.len(), |n| i + n + 1);
                // The closures of one function differ by a number alone
                if b[i] == b's' && b[i - 1] != b'C' {
                    v.push(&name[i..to]);
                }
                i = to;
            }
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
    /// The types of functions, as they stand in the file.
    sigs: Vec<&'a [u8]>,
    /// The type of each function, those of the host first.
    types: Vec<usize>,
    /// Functions of the host.
    imported: usize,
    /// The types of the globals.
    globals: Vec<u8>,
    code: Vec<&'a [u8]>,
    /// What stands in the table of functions.
    table: BTreeMap<usize, usize>,
    names: Vec<String>,
    /// What lies in the memory at the start: where, and what.
    data: Vec<(usize, &'a [u8])>,
}
/// What a name of the linker stands for.
enum Thing {
    /// The piece of the memory, and from where to where in it.
    Data(usize, usize, usize),
    Other,
}
/// What the linker noted: what each name stands for, and who names whom.
#[derive(Default)]
struct Notes {
    things: Vec<Thing>,
    /// Which thing is named at this place of the code.
    code: Vec<(usize, usize)>,
    data: Vec<(usize, usize)>,
}
impl<'a> Module<'a> {
    fn section(&self, id: u8) -> &'a [u8] {
        self.sections.iter().find(|s| s.0 == id).map_or(&[0], |s| s.1)
    }
    fn read(bytes: &'a [u8]) -> Module<'a> {
        let mut r = In(bytes, 8);
        let mut m = Module { sections: vec![], sigs: vec![], types: vec![], imported: 0, globals: vec![], code: vec![], table: BTreeMap::new(), names: vec![], data: vec![] };
        while r.more() {
            let id = r.byte();
            let n = r.n();
            m.sections.push((id, r.take(n)));
        }
        let mut t = In(m.section(1), 0);
        for _ in 0..t.n() {
            let from = t.1;
            assert_eq!(t.byte(), 0x60);
            for _ in 0..2 {
                let n = t.n();
                t.take(n);
            }
            m.sigs.push(&t.0[from..t.1]);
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
        let mut g = In(m.section(6), 0);
        for _ in 0..g.n() {
            m.globals.push(g.byte());
            g.byte();
            match g.byte() { 0x41 | 0x42 => _ = g.s(), 0x43 => _ = g.take(4), 0x44 => _ = g.take(8), op => panic!("a global that begins with {op:x}") }
            assert_eq!(g.byte(), 0x0b);
        }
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
        let mut d = In(m.section(11), 0);
        for _ in 0..d.n() {
            assert_eq!((d.n(), d.byte()), (0, 0x41), "data with a fixed place");
            let at = d.s() as usize;
            assert_eq!(d.byte(), 0x0b);
            let n = d.n();
            m.data.push((at, d.take(n)));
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
    fn custom(&self, name: &str) -> Option<In<'a>> {
        self.sections.iter().filter(|s| s.0 == 0).map(|s| In(s.1, 0)).find_map(|mut r| (r.name() == name).then_some(r))
    }
    /// See the conventions of WebAssembly's linkers, <https://github.com/WebAssembly/tool-conventions/blob/main/Linking.md>.
    fn notes(&self) -> Option<Notes> {
        let mut t = Notes::default();
        let mut l = self.custom("linking")?;
        assert_eq!(l.n(), 2, "the version of the notes");
        while l.more() {
            let (id, n) = (l.byte(), l.n());
            let mut r = In(l.take(n), 0);
            for _ in 0..if id == 8 { r.n() } else { 0 } {
                let (kind, flags) = (r.byte(), r.n());
                // A thing that is only named here has no number and no place
                let (away, named) = (flags & 0x10 != 0, flags & 0x40 != 0);
                t.things.push(Thing::Other);
                match kind {
                    1 => {
                        r.name();
                        if !away {
                            let (seg, at) = (r.n(), r.n());
                            // The end of the stack and the like are numbers and lie in no piece
                            let to = at + r.n();
                            if flags & 0x200 == 0 {
                                *t.things.last_mut()? = Thing::Data(seg, at, to);
                            }
                        }
                    }
                    3 => _ = r.n(),
                    _ => {
                        r.n();
                        if !away || named {
                            r.name();
                        }
                    }
                }
            }
        }
        // Each list comes in the order of the places
        for (name, to) in [("reloc.CODE", &mut t.code), ("reloc.DATA", &mut t.data)] {
            let mut r = self.custom(name)?;
            r.n();
            for _ in 0..r.n() {
                let (kind, at, thing) = (r.byte(), r.n(), r.n());
                match kind {
                    3..=5 => {
                        r.s();
                        to.push((at, thing));
                    }
                    1 | 2 => to.push((at, thing)),
                    0 | 6 | 7 | 10 | 13 | 20 => {}
                    k => panic!("a note of the kind {k} is not expected"),
                }
            }
            assert!(to.is_sorted_by_key(|n| n.0));
        }
        Some(t)
    }
    /// What the notes say about a body, or about a piece of the memory from `a` to `b`: the things that are named there.
    fn named<'n>(&self, notes: &'n Notes, f: usize) -> &'n [(usize, usize)] {
        let at = self.body(f).as_ptr() as usize - self.section(10).as_ptr() as usize;
        between(&notes.code, at, at + self.body(f).len())
    }
    fn named_there<'n>(&self, notes: &'n Notes, seg: usize, a: usize, b: usize) -> &'n [(usize, usize)] {
        let at = self.data[seg].1.as_ptr() as usize - self.section(11).as_ptr() as usize;
        between(&notes.data, at + a, at + b)
    }
    /// For each thing in the memory the parts that come to it, by their numbers; `of` says where a function lies.
    fn homes(&self, notes: &Notes, of: &[usize], count: usize) -> Vec<BTreeSet<usize>> {
        let mut by = vec![BTreeSet::new(); notes.things.len()];
        let mut start = vec![vec![]; count];
        (self.imported..of.len()).for_each(|f| start[of[f]].extend(self.named(notes, f).iter().map(|n| n.1)));
        for (p, mut open) in start.into_iter().enumerate() {
            while let Some(t) = open.pop() {
                // What the core has nobody else needs to bring
                if by[t].contains(&0) || !by[t].insert(p) { continue }
                if let Thing::Data(seg, a, b) = notes.things[t] {
                    open.extend(self.named_there(notes, seg, a, b).iter().map(|n| n.1));
                }
            }
        }
        by
    }
    /// For each function the part that it lies in, and the names of the parts. `list` is the number of the list that a function
    /// belongs to, 0 for the core, and `lists` has their names; what is in none of them is divided by area and crate.
    fn group(&self, list: &[usize], lists: &[String]) -> (Vec<usize>, Vec<String>) {
        let mut groups: BTreeMap<(usize, String), Vec<usize>> = BTreeMap::new();
        for f in (self.imported..list.len()).filter(|f| list[*f] > 0) {
            let name = lists.get(list[f]).cloned().unwrap_or_else(|| { let p = path(&self.names[f]); if p.contains("quod_areas.each.") { "entries".into() } else { format!("{}-rare", owner(&p)) } });
            groups.entry((list[f], name)).or_default().push(f);
        }
        let size = |v: &[usize]| v.iter().map(|f| self.body(*f).len()).sum::<usize>();
        let (mut part, mut names) = (vec![0; list.len()], vec!["core".to_string()]);
        for ((_, n), v) in &groups {
            let (each, mut had) = (size(v) / size(v).div_ceil(MOST).max(1) + 1, 0);
            for f in v {
                let name = match had / each { 0 => n.clone(), k => format!("{n}-{}", k + 1) };
                if names.last() != Some(&name) { names.push(name); }
                part[*f] = names.len() - 1;
                had += self.body(*f).len();
            }
        }
        (part, names)
    }
    fn body(&self, f: usize) -> &'a [u8] {
        self.code[f - self.imported]
    }
    /// Functions (0) or globals (1) that a function names.
    fn uses(&self, f: usize, what: u8) -> BTreeSet<usize> {
        let mut v = BTreeSet::new();
        walk(self.body(f), &mut |w, _, _, n| if w == what { v.insert(n); });
        v
    }
}
/// A part has not many more bytes of code than that.
const MOST: usize = 500_000;
/// Those of the notes that are about these places.
fn between(v: &[(usize, usize)], a: usize, b: usize) -> &[(usize, usize)] {
    &v[v.partition_point(|n| n.0 < a)..v.partition_point(|n| n.0 < b)]
}
/// The bytes for which `which` is true, in pieces. So many others in between cost less than a new piece; they become zeros, which
/// only the core may write, as nothing is there before it.
fn pieces(m: &Module, between: usize, which: impl Fn(usize, usize) -> bool) -> Vec<u8> {
    let (mut n, mut b) = (0, vec![]);
    for (seg, (at, bytes)) in m.data.iter().enumerate() {
        let mut k = 0;
        while let Some(a) = (k..bytes.len()).find(|i| which(seg, *i)) {
            let mut end = a;
            while let Some(i) = (end..bytes.len().min(end + 1 + between)).find(|i| which(seg, *i)) {
                end = i + 1;
            }
            n += 1;
            b.extend([0, 0x41]); s(&mut b, (at + a) as i64); b.push(0x0b);
            u(&mut b, (end - a) as u64);
            b.extend((a..end).map(|i| if which(seg, i) { bytes[i] } else { 0 }));
            k = end;
        }
    }
    let mut o = vec![];
    u(&mut o, n);
    o.extend(b);
    o
}
/// Where a body finds a function: under a number, or in the table, and with which type.
enum At {
    Here(usize),
    Table(usize, usize),
}
/// A body with other numbers for functions and globals, and without the room that the linker left in each number.
fn renumbered(old: &[u8], of: impl Fn(usize) -> At, global: impl Fn(usize) -> usize, sig: impl Fn(usize) -> usize) -> Vec<u8> {
    let (mut new, mut from) = (vec![], 0);
    walk(old, &mut |w, at, to, n| {
        new.extend(&old[from..at]);
        match w {
            0 => match of(n) {
                At::Here(n) => u(&mut new, n as u64),
                At::Table(slot, t) => {
                    assert_eq!(new.pop(), Some(0x10), "a plain call");
                    new.push(0x41); s(&mut new, slot as i64);
                    new.push(0x11); u(&mut new, sig(t) as u64); new.push(0);
                }
            },
            1 => u(&mut new, global(n) as u64),
            2 => s(&mut new, n as i64),
            3 => u(&mut new, n as u64),
            4 => u(&mut new, sig(n) as u64),
            _ => s(&mut new, sig(n) as i64),
        }
        from = to;
    });
    new.extend(&old[from..]);
    new
}
/// The numbers of functions, `from` and up, in an order that makes the calls short: the hundred that are named most often
/// come first and need one byte. The others stay side by side with those they resemble, which a compressed file likes.
fn numbers(m: &Module, from: usize, which: &[usize], by: &[usize]) -> Vec<usize> {
    let mut often = vec![0u32; m.types.len()];
    by.iter().for_each(|f| walk(m.body(*f), &mut |w, _, _, n| if w == 0 { often[n] += 1; }));
    let mut top = which.to_vec();
    top.sort_by_key(|f| std::cmp::Reverse(often[*f]));
    top.truncate(TOP.saturating_sub(from));
    let few: BTreeSet<usize> = top.iter().copied().collect();
    top.extend(which.iter().filter(|f| !few.contains(f)));
    top
}
const TOP: usize = 128;
const HEAD: &[u8] = b"\0asm\x01\0\0\0";
/// The types that these functions have and call through the table, those named most often first, as a section; and the new number
/// of each.
fn types(m: &Module, functions: &[usize], more: impl Iterator<Item = usize>) -> (Vec<u8>, BTreeMap<usize, usize>) {
    let mut often = vec![0u32; m.sigs.len()];
    (0..m.imported).chain(functions.iter().copied()).for_each(|f| often[m.types[f]] += 1);
    functions.iter().for_each(|f| walk(m.body(*f), &mut |w, _, _, n| if w > 3 { often[n] += 1; }));
    more.for_each(|t| often[t] += 1);
    let mut v: Vec<usize> = (0..often.len()).filter(|t| often[*t] > 0).collect();
    v.sort_by_key(|t| std::cmp::Reverse(often[*t]));
    let mut b = vec![];
    u(&mut b, v.len() as u64);
    v.iter().for_each(|t| b.extend(m.sigs[*t]));
    (b, v.iter().enumerate().map(|(n, t)| (*t, n)).collect())
}
/// The core, and every other part under its name with a number made from its content. `part` says in which one a function lies, and
/// `mark` tells this module from every other.
fn cut(m: &Module, part: &[usize], names: &[String], mark: &str) -> (Vec<u8>, Vec<(String, Vec<u8>)>) {
    let (all, count) = (m.types.len(), names.len());
    let mut exports: Vec<(&[u8], u8, usize)> = vec![];
    let mut x = In(m.section(7), 0);
    for _ in 0..x.n() {
        let at = x.1;
        x.name();
        exports.push((&x.0[at..x.1], x.byte(), x.n()));
    }
    let entry: BTreeSet<usize> = exports.iter().filter(|e| e.1 == 0).map(|e| e.2).collect();
    let of: Vec<usize> = (0..all).map(|f| if f < m.imported || entry.contains(&f) { 0 } else { part[f] }).collect();
    let parts: Vec<Vec<usize>> = (0..count).map(|p| (m.imported..all).filter(|f| of[*f] == p).collect()).collect();
    let notes = m.notes().unwrap_or_default();
    let homes = m.homes(&notes, &of, count);
    // The last one that wrote here has this byte. What has no name is the core's, and so is what can change
    let mut by: Vec<Vec<u16>> = m.data.iter().map(|d| vec![0; d.1.len()]).collect();
    let fill = |by: &mut Vec<Vec<u16>>, p: u16, which: &dyn Fn(&BTreeSet<usize>) -> bool| for (t, h) in notes.things.iter().zip(&homes) {
        if let Thing::Data(seg, a, b) = t { if which(h) { by[*seg][*a..*b].fill(p); } }
    };
    fill(&mut by, NOBODY, &|_| true);
    fill(&mut by, 0, &|h| h.contains(&0) || h.is_empty());
    by.iter_mut().skip(1).for_each(|b| b.fill(0));
    let core_data = pieces(m, 11, |k, i| by[k][i] == 0);
    // Functions that another part calls are called through the table: in their old places there, or in new ones at its end
    let end = m.table.last_key_value().map_or(1, |s| s.0 + 1);
    let mut place: BTreeMap<usize, usize> = m.table.iter().rev().map(|s| (*s.1, *s.0)).collect();
    let uses: Vec<BTreeSet<usize>> = (0..all).map(|f| if f < m.imported { BTreeSet::new() } else { m.uses(f, 0) }).collect();
    let called = |p: usize, far: bool| -> BTreeSet<usize> { parts[p].iter().flat_map(|f| &uses[*f]).copied().filter(|f| of[*f] != p && (of[*f] != 0) == far).collect() };
    let far: Vec<BTreeSet<usize>> = (0..count).map(|p| called(p, true)).collect();
    let mut fresh: Vec<usize> = vec![];
    for &f in far.iter().flatten().collect::<BTreeSet<_>>() {
        place.entry(f).or_insert_with(|| { fresh.push(f); end + fresh.len() - 1 });
    }
    // What the others need of the core stands at the end of the table, and it is known by its place there: names would be longer
    let need: Vec<BTreeSet<usize>> = (0..count).map(|p| if p > 0 { called(p, false) } else { BTreeSet::new() }).collect();
    let globals: Vec<BTreeSet<usize>> = parts.iter().map(|v| v.iter().flat_map(|f| m.uses(*f, 1)).collect()).collect();
    let shared: BTreeSet<usize> = globals[1..].iter().flatten().copied().collect();
    let order = numbers(m, m.imported, &parts[0], &parts[0]);
    let mut now: Vec<usize> = (0..all).collect();
    order.iter().enumerate().for_each(|(k, f)| now[*f] = m.imported + k);
    let mut gives: Vec<usize> = need.iter().flatten().collect::<BTreeSet<_>>().into_iter().copied().collect();
    gives.sort_by_key(|f| now[*f]);
    let first = end + fresh.len();
    let given: BTreeMap<usize, usize> = gives.iter().enumerate().map(|(k, f)| (*f, k)).collect();
    let slots: Vec<(usize, usize)> = m.table.iter().map(|s| (*s.0, *s.1)).chain(fresh.iter().enumerate().map(|(k, f)| (end + k, *f))).collect();

    // ---------- the others ----------
    let mut out = vec![];
    for p in 1..count {
        let own = numbers(m, need[p].len(), &parts[p], &parts[p]);
        let need = numbers(m, 0, &need[p].iter().copied().collect::<Vec<_>>(), &own);
        let number_of: BTreeMap<usize, usize> = need.iter().chain(&own).enumerate().map(|(n, f)| (*f, n)).collect();
        let global: BTreeMap<usize, usize> = globals[p].iter().enumerate().map(|(n, g)| (*g, n)).collect();
        let mut r = HEAD.to_vec();
        let (sigs, sig) = types(m, &own, need.iter().chain(&far[p]).map(|f| m.types[*f]));
        section(&mut r, 1, &sigs);
        let mut b = vec![];
        u(&mut b, (need.len() + global.len() + 3) as u64);
        for f in &need { name(&mut b, "core"); name(&mut b, &format!("{:x}", given[f])); b.push(0); u(&mut b, sig[&m.types[*f]] as u64); }
        for g in &globals[p] { name(&mut b, "core"); name(&mut b, &format!("+{g}")); b.extend([3, m.globals[*g], 1]); }
        name(&mut b, "core"); name(&mut b, mark); b.extend([3, 0x7f, 0]);
        name(&mut b, "core"); name(&mut b, "memory"); b.extend([2, 0, 1]);
        name(&mut b, "core"); name(&mut b, "table"); b.extend([1, 0x70, 0, 1]);
        section(&mut r, 2, &b);
        b.clear();
        u(&mut b, own.len() as u64);
        own.iter().for_each(|f| u(&mut b, sig[&m.types[*f]] as u64));
        section(&mut r, 3, &b);
        b.clear();
        elements(&mut b, slots.iter().filter(|s| of[s.1] == p).map(|s| (s.0, number_of[&s.1])));
        section(&mut r, 9, &b);
        b.clear();
        u(&mut b, own.len() as u64);
        for f in &own {
            let new = renumbered(m.body(*f), |n| number_of.get(&n).map_or_else(|| At::Table(place[&n], m.types[n]), |k| At::Here(*k)), |g| global[&g], |t| sig[&t]);
            u(&mut b, new.len() as u64);
            b.extend(new);
        }
        section(&mut r, 10, &b);
        // The core has only zeros there. What another part has written already is the same
        fill(&mut by, p as u16, &|h| h.contains(&p) && !h.contains(&0));
        by.iter_mut().skip(1).for_each(|b| b.fill(0));
        section(&mut r, 11, &pieces(m, 0, |k, i| by[k][i] as usize == p));
        out.push((format!("{}-{:016x}", names[p], number(&r)), r));
    }

    // ---------- the core ----------
    let mut g = In(m.section(6), 0);
    let (own, inits) = (g.n(), g.1);
    let (sigs, sig) = types(m, &parts[0], far[0].iter().map(|f| m.types[*f]));
    let mut o = HEAD.to_vec();
    for (id, old) in m.sections.iter().filter(|s| s.0 != 0) {
        let mut b = vec![];
        let mut i = In(old, 0);
        match id {
            1 => b.extend(&sigs),
            2 => {
                u(&mut b, i.n() as u64);
                for f in 0..m.imported {
                    let at = i.1;
                    let _ = (i.name(), i.name(), i.byte());
                    b.extend(&old[at..i.1]);
                    i.n();
                    u(&mut b, sig[&m.types[f]] as u64);
                }
            }
            3 => {
                u(&mut b, order.len() as u64);
                order.iter().for_each(|f| u(&mut b, sig[&m.types[*f]] as u64));
            }
            4 => {
                assert_eq!((i.n(), i.byte()), (1, 0x70), "one table of functions");
                let limited = i.byte();
                b.extend([1, 0x70, limited]);
                (0..=limited).for_each(|_| u(&mut b, ({ let n = i.n(); assert!(n <= end); first } + gives.len()) as u64));
            }
            6 => {
                // One more, which says where that begins in the table what the core gives to the others
                u(&mut b, own as u64 + 1);
                b.extend(&old[inits..]);
                b.extend([0x7f, 0, 0x41]); s(&mut b, first as i64); b.push(0x0b);
            }
            7 => {
                u(&mut b, (exports.len() + shared.len() + 2) as u64);
                for (n, kind, k) in &exports { b.extend(*n); b.push(*kind); u(&mut b, if *kind == 0 { now[*k] } else { *k } as u64); }
                for g in &shared { name(&mut b, &format!("+{g}")); b.push(3); u(&mut b, *g as u64); }
                name(&mut b, mark); b.push(3); u(&mut b, own as u64);
                name(&mut b, "table"); b.extend([1, 0]);
            }
            8 => u(&mut b, now[i.n()] as u64),
            9 => {
                elements(&mut b, slots.iter().filter(|s| of[s.1] == 0).map(|s| (s.0, now[s.1])).chain(gives.iter().enumerate().map(|(k, f)| (first + k, now[*f]))));
            }
            10 => {
                u(&mut b, order.len() as u64);
                for f in &order {
                    let one = renumbered(m.body(*f), |n| if of[n] > 0 { At::Table(place[&n], m.types[n]) } else { At::Here(now[n]) }, |g| g, |t| sig[&t]);
                    u(&mut b, one.len() as u64);
                    b.extend(one);
                }
            }
            11 => b.extend(&core_data),
            _ => b.extend(*old),
        }
        section(&mut o, *id, &b);
    }
    // What web/join.js reads: the names of the parts, a line for each; the types of the functions in them; for runs of places how
    // many there are and the number of the part, 0 if none; and the types of the functions that stand there, one after the other
    let mut b = vec![];
    name(&mut b, "parts");
    name(&mut b, &out.iter().map(|p| format!("{}\n", p.0)).collect::<String>());
    let (mut whose, mut doors) = (vec![0; first], BTreeMap::new());
    for s in slots.iter().filter(|s| of[s.1] > 0) {
        whose[s.0] = of[s.1];
        doors.insert(s.0, m.types[s.1]);
    }
    let kinds: Vec<usize> = doors.values().copied().collect::<BTreeSet<_>>().into_iter().collect();
    u(&mut b, kinds.len() as u64);
    kinds.iter().for_each(|t| b.extend(m.sigs[*t]));
    let runs: Vec<&[usize]> = whose.chunk_by(|a, b| a == b).collect();
    u(&mut b, runs.len() as u64);
    for run in runs { u(&mut b, run.len() as u64); u(&mut b, run[0] as u64); }
    doors.values().for_each(|t| u(&mut b, kinds.partition_point(|k| k < t) as u64));
    section(&mut o, 0, &b);
    let bytes = |which: &dyn Fn(&BTreeSet<usize>) -> bool, times: bool| notes.things.iter().zip(&homes).filter(|t| which(t.1)).map(|(t, h)| if let Thing::Data(_, a, b) = t { (b - a) * if times { h.len() - 1 } else { 1 } } else { 0 }).sum::<usize>() / 1000;
    println!("core: {} functions, {} doors and {} kB of texts and tables; {} parts, which call {} functions of the core and {} of each other; {} kB of tables are in several", order.len(), doors.len(), bytes(&|h| h.contains(&0), false), count - 1, gives.len(), far[1..].iter().flatten().collect::<BTreeSet<_>>().len(), bytes(&|h| h.len() > 1 && !h.contains(&0), true));
    (o, out)
}
const NOBODY: u16 = u16::MAX;
/// Whose a function is: of the area or the crate that its name says first. Rust's own go with whoever has them made for itself.
fn owner(path: &str) -> &str {
    let mut v = path.split('.');
    let own = v.find(|w| w.starts_with("quod_") || w.starts_with("area_")).unwrap_or("rust");
    // The entries of an area are made in the list of areas
    if own == "quod_areas" && v.next() == Some("each") { v.next().unwrap_or(own) } else { own.strip_prefix("area_").unwrap_or(own) }
}
/// The functions of the core under the names that `whose` gives them, and for each thing in the memory which of these names it:
/// its number, or how many names there are for several.
type Belongs = (Vec<(String, Vec<usize>)>, Vec<Option<usize>>, Notes);
fn belongs(m: &Module, hot: &dyn Fn(usize) -> bool, whose: &dyn Fn(&str) -> String) -> Belongs {
    let mut own: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    (m.imported..m.types.len()).filter(|f| hot(*f)).for_each(|f| own.entry(whose(&path(&m.names[f]))).or_default().push(f));
    let own: Vec<(String, Vec<usize>)> = own.into_iter().collect();
    let notes = m.notes().unwrap_or_default();
    let mut of: Vec<Option<usize>> = vec![None; notes.things.len()];
    let from = |id: u8, b: &[u8]| b.as_ptr() as usize - m.section(id).as_ptr() as usize;
    let within = |v: &[(usize, usize)], a: usize, b: usize| v[v.partition_point(|n| n.0 < a)..v.partition_point(|n| n.0 < b)].iter().map(|n| n.1).collect::<Vec<_>>();
    for (k, (_, functions)) in own.iter().enumerate() {
        let mut open: Vec<(usize, usize)> = functions.iter().flat_map(|f| { let at = from(10, m.body(*f)); within(&notes.code, at, at + m.body(*f).len()) }).map(|t| (t, k)).collect();
        while let Some((t, k)) = open.pop() {
            let k = if of[t].is_some_and(|o| o != k) { own.len() } else { k };
            if of[t] == Some(k) { continue }
            of[t] = Some(k);
            if let Thing::Data(seg, a, b) = notes.things[t] {
                let at = from(11, m.data[seg].1);
                open.extend(within(&notes.data, at + a, at + b).into_iter().map(|t| (t, k)));
            }
        }
    }
    (own, of, notes)
}
/// What of the core belongs to whom, a line for each: the owner, the bytes of its functions, and those of texts and tables that
/// only its functions name; then the same as text for `quod-all size`, which knows how small it is when compressed.
fn costs(m: &Module, hot: &dyn Fn(usize) -> bool) -> String {
    let (own, of, notes) = belongs(m, hot, &|p| owner(p).into());
    let mut data = vec![vec![]; own.len() + 1];
    let mut done = BTreeSet::new();
    for (t, k) in of.iter().enumerate().filter_map(|(t, k)| Some((t, (*k)?))) {
        if let Thing::Data(seg, a, b) = notes.things[t] {
            if done.insert((seg, a)) { data[k].extend(&m.data[seg].1[a..b]); }
        }
    }
    let hex = |b: &[u8]| b.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let nobody = ("several".to_string(), vec![]);
    own.iter().chain([&nobody]).zip(data).map(|((n, functions), d)| {
        let code: Vec<u8> = functions.iter().flat_map(|f| renumbered(m.body(*f), At::Here, |g| g, |t| t)).collect();
        format!("{n}\t{}\t{}\t{}\n", code.len(), d.len(), hex(&[code, d].concat()))
    }).collect()
}
/// What is heavy in the core, the heaviest first, nothing compressed: bytes of code, bytes of the texts and tables that nobody
/// else names, and the function. What several functions name has a line of its own with the beginning of its text.
fn heavy(m: &Module, hot: &dyn Fn(usize) -> bool) -> String {
    let (own, of, notes) = belongs(m, hot, &|p| p.into());
    let mut v: Vec<(usize, usize, String)> = own.iter().map(|(n, f)| (f.iter().map(|f| m.body(*f).len()).sum(), 0, n.clone())).collect();
    let mut done = BTreeSet::new();
    for (t, k) in of.iter().enumerate().filter_map(|(t, k)| Some((t, (*k)?))) {
        let Thing::Data(seg, a, b) = notes.things[t] else { continue };
        if !done.insert((seg, a)) { continue }
        if k < own.len() { v[k].1 += b - a; continue }
        let text: String = m.data[seg].1[a..b].iter().take(80).map(|c| if (32..127).contains(c) { *c as char } else { '.' }).collect();
        v.push((0, b - a, format!("several: {text}")));
    }
    v.sort_by_key(|x| std::cmp::Reverse(x.0 + x.1));
    v.iter().map(|(code, data, n)| format!("{code}\t{data}\t{n}\n")).collect()
}
/// Places of the table and the functions in them, those side by side together.
fn elements(o: &mut Vec<u8>, places: impl Iterator<Item = (usize, usize)>) {
    let places: Vec<(usize, usize)> = places.collect();
    let runs: Vec<&[(usize, usize)]> = places.chunk_by(|a, b| a.0 + 1 == b.0).collect();
    u(o, runs.len() as u64);
    for run in runs {
        o.extend([0, 0x41]); s(o, run[0].0 as i64); o.push(0x0b);
        u(o, run.len() as u64);
        run.iter().for_each(|p| u(o, p.1 as u64));
    }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let write = |file: &str, b: &[u8]| {
        std::fs::write(file, b).expect("written");
        println!("{:>10} bytes  {file}", b.len());
    };
    let bytes = a.first().filter(|f| *f != "squeeze").map(|f| std::fs::read(f).expect("a module")).unwrap_or_default();
    match &a[..] {
        [how, file, packed] if how == "squeeze" => write(packed, &squeeze::squeeze(&std::fs::read(file).expect("a module"))),
        [_, whole] => write(whole, &plain(&bytes)),
        [_, marked, list] => {
            let names: Vec<String> = Module::read(&bytes).names.iter().map(|n| path(n)).collect();
            let (m, l) = parts::marked(&bytes, &names);
            write(marked, &m);
            write(list, l.as_bytes());
        }
        [_, list, web, costly, heaviest] => {
            let mark = format!("quod-{:016x}", number(&plain(&bytes)));
            let list = std::fs::read_to_string(list).expect("the list of functions");
            let (mut lists, mut names) = (vec![], vec![]);
            let (all, of) = if list.starts_with("marks\n") {
                for l in list.lines() {
                    match l.parse() {
                        Ok(n) => _ = lists.last_mut().map(|v: &mut BTreeSet<usize>| v.insert(n)),
                        Err(_) => { lists.push(BTreeSet::new()); names.push(l.to_string()); }
                    }
                }
                parts::apart(&bytes, &lists)
            } else {
                let (m, hot) = (Module::read(&bytes), list.lines().collect::<BTreeSet<_>>());
                assert!(m.names.iter().any(|n| !n.is_empty()), "to be cut, a module needs the names of its functions");
                (bytes.clone(), m.names.iter().map(|n| if hot.contains(path(n).as_str()) { 0 } else { 1 }).collect())
            };
            let m = Module::read(&all);
            let (part, names) = m.group(&of, &names);
            let (core, others) = cut(&m, &part, &names, &mark);
            let hot = |f: usize| f >= m.imported && of[f] == 0;
            write(costly, costs(&m, &hot).as_bytes());
            write(heaviest, heavy(&m, &hot).as_bytes());
            let folder = std::path::Path::new(web).join("parts");
            let _ = std::fs::remove_dir_all(&folder);
            std::fs::create_dir_all(&folder).expect("a folder for the parts");
            // The largest first, so that no thread has one for itself at the end
            let mut files: Vec<(std::path::PathBuf, &[u8])> = others.iter().map(|(n, b)| (folder.join(format!("{n}.part")), &b[..])).collect();
            files.push((std::path::Path::new(web).join("core.qz"), &core));
            files.sort_by_key(|f| f.1.len());
            let (files, sum) = (std::sync::Mutex::new(files), std::sync::atomic::AtomicUsize::new(0));
            let next = || files.lock().unwrap().pop();
            std::thread::scope(|s| for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
                s.spawn(|| while let Some((f, b)) = next() {
                    let packed = squeeze::squeeze(b);
                    std::fs::write(&f, &packed).expect("written");
                    if f.extension().is_some_and(|e| e == "part") { sum.fetch_add(packed.len(), std::sync::atomic::Ordering::Relaxed); } else { println!("{:>10} bytes  {}, and {} unpacked", packed.len(), f.display(), b.len()); }
                });
            });
            println!("{:>10} bytes  in {} files of {}", sum.into_inner(), others.len(), folder.display());
        }
        _ => {
            eprintln!("quod-split all.wasm hot.txt web costs.tsv heavy.tsv, or all.wasm marked.wasm marks.txt, or all.wasm whole.wasm, or squeeze some.wasm some.qz");
            std::process::exit(2);
        }
    }
}
/// A number made from the content (FNV-1a).
fn number(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3))
}
/// A module without its names and notes.
fn plain(b: &[u8]) -> Vec<u8> {
    let mut o = HEAD.to_vec();
    Module::read(b).sections.iter().filter(|s| s.0 != 0).for_each(|(id, b)| section(&mut o, *id, b));
    o
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_without_hashes() {
        assert_eq!(path("_RNvNtCs1a_9quod_expr5parse5parse"), "quod_expr.parse.parse");
        assert_eq!(path("_RNvNtCsZZ9_9quod_expr5parse5parse"), "quod_expr.parse.parse");
        assert_eq!(path("memcpy"), "memcpy");
        assert_eq!(path("_RNCNvNtCs1a_9quod_expr5parse5parses0_0B7_"), "quod_expr.parse.parse.s0_");
        assert_eq!(path("_RINvNtCs1a_10quod_areas4each4bodyKj1f_ECs2b_8quod_all"), "quod_areas.each.body.Kj1f.quod_all");
    }
    /// `answer(x) = twice(x)`, and `twice`, `lone` in the rest: each has only its own bodies.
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
        let (core, others) = cut(&m, &[0, 1, 1], &["core".into(), "rest".into()], "mark");
        let (c, r) = (Module::read(&core), In(&others[0].1, 8));
        // `answer` alone, which calls `twice` through a place behind the one of `lone`. Both are empty
        assert_eq!((c.imported, c.types.len(), c.table.len()), (0, 1, 0));
        assert_eq!(c.code[0], [0, 0x20, 0, 0x41, 2, 0x11, 0, 0, 0x0b]);
        let mut list = c.custom("parts").unwrap();
        assert_eq!(list.name(), format!("{}\n", others[0].0));
        // One type; one place that belongs to nobody, and two to the first part; and both are of that type
        assert_eq!(&list.0[list.1..], [1, 0x60, 1, 0x7f, 1, 0x7f, 2, 1, 0, 2, 1, 0, 0]);
        assert_eq!(costs(&m, &|f| f == 0), "rust\t6\t0\t002000100100\nseveral\t0\t0\t\n".replace("100100", "10010b"));
        assert_eq!(heavy(&m, &|f| f == 0), "6\t0\t\n");
        assert!(r.more() && others[0].1.windows(4).any(|w| w == b"mark"));
    }
    /// `main` names "hot" and the pointer in it to "deep"; `lone`, which it does not call, names "cold".
    #[test]
    fn texts_go_with_the_functions_that_name_them() {
        let custom = |all: &mut Vec<u8>, n: &str, body: &[u8]| {
            let mut b = vec![];
            name(&mut b, n);
            b.extend(body);
            section(all, 0, &b);
        };
        // A number as a linker leaves it, with room for any address
        let address = |a: u8| [0x41, a | 0x80, 0x80, 0x80, 0x80, 0];
        let body = |a: u8| [&[9, 0][..], &address(a), &[0x1a, 0x0b]].concat();
        let mut all = HEAD.to_vec();
        section(&mut all, 1, &[1, 0x60, 0, 0]);
        section(&mut all, 3, &[2, 0, 0]);
        section(&mut all, 4, &[1, 0x70, 1, 2, 2]);
        section(&mut all, 5, &[1, 0, 1]);
        section(&mut all, 7, &[1, 4, b'm', b'a', b'i', b'n', 0, 0]);
        section(&mut all, 9, &[1, 0, 0x41, 1, 0x0b, 1, 1]);
        section(&mut all, 10, &[&[2][..], &body(16), &body(19)].concat());
        section(&mut all, 11, &[&[1, 0, 0x41, 16, 0x0b, 11][..], b"hotcolddeep"].concat());
        let thing = |n: &str, at: u8, len: u8| [&[1, 0, n.len() as u8][..], n.as_bytes(), &[0, at, len]].concat();
        let things = [vec![3], thing("h", 0, 3), thing("c", 3, 4), thing("d", 7, 4)].concat();
        custom(&mut all, "linking", &[&[2, 8, things.len() as u8][..], &things].concat());
        custom(&mut all, "reloc.CODE", &[6, 2, 4, 4, 0, 0, 4, 14, 1, 0]);
        custom(&mut all, "reloc.DATA", &[7, 1, 5, 6, 2, 0]);
        let (core, others) = cut(&Module::read(&all), &[0, 1], &["core".into(), "rest".into()], "mark");
        let rest = &others[0].1;
        let has = |m: &[u8], t: &str| m.windows(t.len()).any(|w| w == t.as_bytes());
        // Three or four bytes between two others are not worth a piece of their own: the core has zeros there
        assert_eq!(Module::read(&core).data, [(16, &b"hot\0\0\0\0deep"[..])]);
        assert!(has(rest, "cold") && !has(rest, "hot") && !has(rest, "deep"));
    }
}
