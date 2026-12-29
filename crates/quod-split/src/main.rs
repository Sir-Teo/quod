//! Cuts a finished WebAssembly module in two: the core, which a page loads before it can answer, and the rest, which it
//! fetches afterwards.
//!
//!     quod-split all.wasm hot.txt core.wasm rest.wasm costs.tsv heavy.tsv
//!     quod-split all.wasm marked.wasm marks.txt        an engine that notes which places it comes to, and what they are
//!     quod-split all.wasm whole.wasm                   only takes out the names
//!
//! No source changes. `hot.txt` says which places everyday questions come to (`scripts/hot.js` finds them out with the marked
//! engine); they and nothing else make the core, also inside of functions (see [`parts`]). Where nobody has found them out, it
//! names functions, and those are taken whole. The core calls a function of the rest through a place in the table of the module.
//! The rest, when it arrives, writes its functions into these places; until then they are empty, and a call through one ends the
//! question with an error, upon which the page asks it again with both halves. Both share one memory and one stack, so nothing
//! is copied and nothing is translated, and an answer cannot depend on where a function lies. A name that is missing from the list, because
//! a function is new or was renamed, costs time and never a wrong answer. Halves of two different modules do not fit
//! together: the core gives the rest a global under a name with a number made from the whole, and without that name the
//! browser refuses to join them.
//!
//! The texts and tables of the program go with the functions that name them, if the linker was told to keep its notes
//! (`--emit-relocs`): what no function of the core names, nor anything that one of these names, is written into the memory
//! together with the rest. Without the notes all of it is in the core. Large tables that few questions need are not in the
//! module at all: they are packs (`quod_area::pack`).
#![forbid(unsafe_code)]
mod parts;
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
        let mut m = Module { sections: vec![], sigs: vec![], types: vec![], imported: 0, code: vec![], table: BTreeMap::new(), names: vec![], data: vec![] };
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
    /// For each piece of the memory which bytes only functions of the rest can come to.
    fn cold(&self, core: &[usize]) -> Vec<Vec<bool>> {
        let mut all: Vec<Vec<bool>> = self.data.iter().map(|d| vec![false; d.1.len()]).collect();
        let Some(notes) = self.notes() else { return all };
        // Where a body or a piece begins, as the notes count: from the beginning of its section
        let from = |id: u8, b: &[u8]| b.as_ptr() as usize - self.section(id).as_ptr() as usize;
        let mut wanted = vec![false; notes.things.len()];
        let mut open: Vec<usize> = vec![];
        for f in core {
            let at = from(10, self.body(*f));
            let (a, b) = (notes.code.partition_point(|n| n.0 < at), notes.code.partition_point(|n| n.0 < at + self.body(*f).len()));
            open.extend(notes.code[a..b].iter().map(|n| n.1));
        }
        while let Some(k) = open.pop() {
            if std::mem::replace(&mut wanted[k], true) {
                continue;
            }
            let Thing::Data(seg, a, b) = notes.things[k] else { continue };
            let at = from(11, self.data[seg].1);
            let (a, b) = (notes.data.partition_point(|n| n.0 < at + a), notes.data.partition_point(|n| n.0 < at + b));
            open.extend(notes.data[a..b].iter().map(|n| n.1));
        }
        // Two names may share bytes, and bytes without a name stay
        for hot in [false, true] {
            for (_, t) in notes.things.iter().enumerate().filter(|t| wanted[t.0] == hot) {
                if let Thing::Data(seg, a, b) = t {
                    all[*seg][*a..*b].fill(!hot);
                }
            }
        }
        all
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
/// Core and rest; `mark` tells this module from every other.
fn cut(m: &Module, hot: &dyn Fn(usize) -> bool, mark: &str) -> (Vec<u8>, Vec<u8>) {
    let all = m.types.len();
    let mut exports: Vec<(&[u8], u8, usize)> = vec![];
    let mut x = In(m.section(7), 0);
    for _ in 0..x.n() {
        let at = x.1;
        x.name();
        exports.push((&x.0[at..x.1], x.byte(), x.n()));
    }
    let entry: BTreeSet<usize> = exports.iter().filter(|e| e.1 == 0).map(|e| e.2).collect();
    let stays = |f: usize| f < m.imported || entry.contains(&f) || hot(f);
    let (core, rest): (Vec<usize>, Vec<usize>) = (m.imported..all).partition(|f| stays(*f));
    let cold: BTreeSet<usize> = rest.iter().copied().collect();
    let late = m.cold(&core);
    // Functions of the rest that the core calls are called through the table: in their old places there, or in new ones at its
    // end. All places of the rest are empty until it comes, and a call through an empty one ends the question
    let mut place: BTreeMap<usize, usize> = m.table.iter().rev().filter(|s| cold.contains(s.1)).map(|s| (*s.1, *s.0)).collect();
    let end = m.table.last_key_value().map_or(1, |s| s.0 + 1);
    let mut fresh: Vec<usize> = vec![];
    let named: BTreeSet<usize> = core.iter().flat_map(|f| m.uses(*f, 0)).filter(|f| cold.contains(f)).collect();
    for &f in &named {
        place.entry(f).or_insert_with(|| { fresh.push(f); end + fresh.len() - 1 });
    }

    // ---------- the rest ----------
    let need: BTreeSet<usize> = rest.iter().flat_map(|f| m.uses(*f, 0)).filter(|f| !cold.contains(f)).collect();
    let globals: BTreeSet<usize> = rest.iter().flat_map(|f| m.uses(*f, 1)).collect();
    let rest = numbers(m, need.len(), &rest, &rest);
    let need = numbers(m, 0, &need.into_iter().collect::<Vec<_>>(), &rest);
    let number: BTreeMap<usize, usize> = need.iter().chain(&rest).enumerate().map(|(n, f)| (*f, n)).collect();
    let global: BTreeMap<usize, usize> = globals.iter().enumerate().map(|(n, g)| (*g, n)).collect();
    // What the core gives stands at the end of the table, and the rest knows it by its place there: names would be longer
    let mut now: Vec<usize> = (0..all).collect();
    let order = numbers(m, m.imported, &core, &core);
    order.iter().enumerate().for_each(|(k, f)| now[*f] = m.imported + k);
    let mut gives = need.clone();
    gives.sort_by_key(|f| now[*f]);
    let first = end + fresh.len();
    let called: BTreeMap<usize, usize> = gives.iter().enumerate().map(|(k, f)| (*f, k)).collect();
    let mut r = HEAD.to_vec();
    let (sigs, sig) = types(m, &rest, need.iter().map(|f| m.types[*f]));
    section(&mut r, 1, &sigs);
    let mut b = vec![];
    u(&mut b, (need.len() + globals.len() + 3) as u64);
    for f in &need { name(&mut b, "core"); name(&mut b, &format!("{:x}", called[f])); b.push(0); u(&mut b, sig[&m.types[*f]] as u64); }
    for g in &globals { name(&mut b, "core"); name(&mut b, &format!("+{g}")); b.extend([3, 0x7f, 1]); }
    name(&mut b, "core"); name(&mut b, mark); b.extend([3, 0x7f, 0]);
    name(&mut b, "core"); name(&mut b, "memory"); b.extend([2, 0, 1]);
    name(&mut b, "core"); name(&mut b, "table"); b.extend([1, 0x70, 0, 1]);
    section(&mut r, 2, &b);
    b.clear();
    u(&mut b, rest.len() as u64);
    rest.iter().for_each(|f| u(&mut b, sig[&m.types[*f]] as u64));
    section(&mut r, 3, &b);
    b.clear();
    let slots: Vec<(usize, usize)> = m.table.iter().map(|s| (*s.0, *s.1)).chain(fresh.iter().enumerate().map(|(k, f)| (end + k, *f))).collect();
    elements(&mut b, slots.iter().filter(|s| cold.contains(&s.1)).map(|s| (s.0, number[&s.1])));
    section(&mut r, 9, &b);
    b.clear();
    u(&mut b, rest.len() as u64);
    for f in &rest {
        let new = renumbered(m.body(*f), |n| At::Here(number[&n]), |g| global[&g], |t| sig[&t]);
        u(&mut b, new.len() as u64);
        b.extend(new);
    }
    section(&mut r, 10, &b);
    // The core has only zeros there, and nothing of it reads or writes them
    section(&mut r, 11, &pieces(m, 0, |k, i| late[k][i]));

    // ---------- the core ----------
    let mut g = In(m.section(6), 0);
    let (own, inits) = (g.n(), g.1);
    let (sigs, sig) = types(m, &core, place.keys().filter(|f| named.contains(f)).map(|f| m.types[*f]));
    let mut o = HEAD.to_vec();
    for (id, old) in &m.sections {
        let mut b = vec![];
        let mut i = In(old, 0);
        match id {
            0 => continue,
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
                // One more, which says where that begins in the table what the core gives
                u(&mut b, own as u64 + 1);
                b.extend(&old[inits..]);
                b.extend([0x7f, 0, 0x41]); s(&mut b, first as i64); b.push(0x0b);
            }
            7 => {
                u(&mut b, (exports.len() + globals.len() + 2) as u64);
                for (n, kind, k) in &exports { b.extend(*n); b.push(*kind); u(&mut b, if *kind == 0 { now[*k] } else { *k } as u64); }
                for g in &globals { name(&mut b, &format!("+{g}")); b.push(3); u(&mut b, *g as u64); }
                name(&mut b, mark); b.push(3); u(&mut b, own as u64);
                name(&mut b, "table"); b.extend([1, 0]);
            }
            8 => u(&mut b, now[i.n()] as u64),
            9 => elements(&mut b, slots.iter().filter(|s| !cold.contains(&s.1)).map(|s| (s.0, now[s.1])).chain(gives.iter().enumerate().map(|(k, f)| (first + k, now[*f])))),
            10 => {
                u(&mut b, order.len() as u64);
                for f in &order {
                    let one = renumbered(m.body(*f), |n| if cold.contains(&n) { At::Table(place[&n], m.types[n]) } else { At::Here(now[n]) }, |g| g, |t| sig[&t]);
                    u(&mut b, one.len() as u64);
                    b.extend(one);
                }
            }
            11 => b = pieces(m, 11, |k, i| !late[k][i]),
            _ => b.extend(*old),
        }
        section(&mut o, *id, &b);
    }
    let bytes = |x: bool| late.iter().flatten().filter(|l| **l == x).count() / 1000;
    println!("{} functions and {} kB of data in the core, {} and {} kB in the rest, {} of those functions are called from the core and {} the other way", core.len(), bytes(false), rest.len(), bytes(true), named.len(), gives.len());
    (o, r)
}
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
    let bytes = a.first().map(|f| std::fs::read(f).expect("a module")).unwrap_or_default();
    match &a[..] {
        [_, whole] => write(whole, &plain(&bytes)),
        [_, marked, list] => {
            let names: Vec<String> = Module::read(&bytes).names.iter().map(|n| path(n)).collect();
            let (m, l) = parts::marked(&bytes, &names);
            write(marked, &m);
            write(list, l.as_bytes());
        }
        [_, list, core, rest, costly, heaviest] => {
            let mark = format!("quod-{:016x}", plain(&bytes).iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3)));
            let list = std::fs::read_to_string(list).expect("the list of functions");
            // Which marks were come to, or without them the names of functions
            let ((c, r), cost, most) = match list.strip_prefix("marks\n") {
                Some(l) => {
                    let (all, run) = parts::apart(&bytes, &l.lines().map(|n| n.parse().expect("the number of a mark")).collect());
                    let (m, hot) = (Module::read(&all), |f: usize| run.contains(&f));
                    (cut(&m, &hot, &mark), costs(&m, &hot), heavy(&m, &hot))
                }
                None => {
                    let (m, hot) = (Module::read(&bytes), list.lines().collect::<BTreeSet<_>>());
                    assert!(m.names.iter().any(|n| !n.is_empty()), "to be cut, a module needs the names of its functions");
                    let hot = |f: usize| hot.contains(path(&m.names[f]).as_str());
                    (cut(&m, &hot, &mark), costs(&m, &hot), heavy(&m, &hot))
                }
            };
            write(core, &c);
            write(rest, &r);
            write(costly, cost.as_bytes());
            write(heaviest, most.as_bytes());
        }
        _ => {
            eprintln!("quod-split all.wasm hot.txt core.wasm rest.wasm costs.tsv heavy.tsv, or all.wasm marked.wasm marks.txt, or all.wasm whole.wasm");
            std::process::exit(2);
        }
    }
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
        let (core, rest) = cut(&m, &|_| false, "mark");
        let (c, r) = (Module::read(&core), In(&rest, 8));
        // `answer` alone, which calls `twice` through a place behind the one of `lone`. Both places are empty
        assert_eq!((c.imported, c.types.len(), c.table.len()), (0, 1, 0));
        assert_eq!(c.code[0], [0, 0x20, 0, 0x41, 2, 0x11, 0, 0, 0x0b]);
        assert_eq!(costs(&m, &|f| f == 0), "rust\t6\t0\t002000100100\nseveral\t0\t0\t\n".replace("100100", "10010b"));
        assert_eq!(heavy(&m, &|f| f == 0), "6\t0\t\n");
        assert!(r.more() && rest.windows(4).any(|w| w == b"mark"));
    }    /// `main` names "hot" and the pointer in it to "deep"; `lone`, which it does not call, names "cold".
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
        let (core, rest) = cut(&Module::read(&all), &|_| false, "mark");
        let has = |m: &[u8], t: &str| m.windows(t.len()).any(|w| w == t.as_bytes());
        // Three or four bytes between two others are not worth a piece of their own: the core has zeros there
        assert_eq!(Module::read(&core).data, [(16, &b"hot\0\0\0\0deep"[..])]);
        assert!(has(&rest, "cold") && !has(&rest, "hot") && !has(&rest, "deep"));
    }
}
