//! Cuts a finished WebAssembly module into a core and parts that are loaded when one of their functions is first called.
//!
//!     quod-split all.wasm out/ sounds=area_sounds graphs=area_graphs
//!
//! No source changes: the functions of an area are reached only through the pointers in its table of functions, so each of
//! them has a place in the table of the module. In the core such a place gets a small function that asks the host for the
//! part and calls through the same place again. The part, when it arrives, writes its real functions into those places.
//! Core and parts share one memory and one stack, so nothing is copied and nothing is translated. What an area keeps in a
//! module called `types` stays in the core: how its values are recognised and read is needed before anything is computed.
//!
//! The web build does not cut yet. The module would have to import `quod_load`, keep its names until it is cut, and
//! `web/worker.js` would need the loader that `try.js` shows. It pays once areas are a large share of the module; today they
//! are a small one.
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
/// Goes through the instructions of a body and calls `f` with each place that names a function (0) or a global (1): where it
/// begins, where it ends, and the number.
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
            0x11 | 0x13 | 0x28..=0x3e => {
                r.n();
                r.n();
            }
            0x1c => (0..r.n()).for_each(|_| _ = r.byte()),
            0x41 | 0x42 => _ = r.s(),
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
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let bytes = std::fs::read(&a[0]).expect("a module");
    let parts: Vec<(&str, Vec<&str>)> = a[2..].iter().map(|p| p.split_once('=').expect("part=crate,crate")).map(|(n, c)| (n, c.split(',').collect())).collect();
    let mut r = In(&bytes, 8);
    let mut sec: Vec<(u8, &[u8])> = vec![];
    while r.more() {
        let id = r.byte();
        let n = r.n();
        sec.push((id, r.take(n)));
    }
    let get = |id: u8| sec.iter().find(|s| s.0 == id).map_or(&[][..], |s| s.1);
    // ---------- what is in the module ----------
    let mut t = In(get(1), 0);
    let params: Vec<usize> = (0..t.n()).map(|_| {
        assert_eq!(t.byte(), 0x60);
        let (p, _) = (t.n(), ());
        t.take(p);
        let n = t.n();
        t.take(n);
        p
    }).collect();
    let mut types: Vec<usize> = vec![];
    let mut load = None;
    let mut i = In(get(2), 0);
    for _ in 0..if i.more() { i.n() } else { 0 } {
        let (_, n) = (i.name(), i.name());
        assert_eq!(i.byte(), 0, "only functions are imported");
        if n == "quod_load" {
            load = Some(types.len());
        }
        types.push(i.n());
    }
    let Some(load) = load else {
        eprintln!("This module cannot be cut: it does not import the function quod_load, by which it would ask for a part.");
        std::process::exit(1);
    };
    let imported = types.len();
    let mut f = In(get(3), 0);
    types.extend((0..f.n()).map(|_| f.n()));
    let mut c = In(get(10), 0);
    let code: Vec<&[u8]> = (0..c.n()).map(|_| { let n = c.n(); c.take(n) }).collect();
    let body = |f: usize| code[f - imported];
    let mut e = In(get(9), 0);
    let mut table: BTreeMap<usize, usize> = BTreeMap::new();
    for _ in 0..e.n() {
        assert_eq!((e.n(), e.byte()), (0, 0x41), "one plain table");
        let from = e.s() as usize;
        assert_eq!(e.byte(), 0x0b);
        for k in 0..e.n() {
            table.insert(from + k, e.n());
        }
    }
    let mut names: Vec<String> = vec![String::new(); types.len()];
    for (_, b) in sec.iter().filter(|s| s.0 == 0) {
        let mut r = In(b, 0);
        if r.name() == "name" {
            while r.more() {
                let (id, n) = (r.byte(), r.n());
                let mut q = In(r.take(n), 0);
                if id == 1 {
                    (0..q.n()).for_each(|_| { let k = q.n(); names[k] = q.name(); });
                }
            }
        }
    }
    let mut exports: Vec<usize> = vec![];
    let mut x = In(get(7), 0);
    let count = x.n();
    for _ in 0..count {
        x.name();
        if (x.byte(), x.n()).0 == 0 {
            let mut y = In(x.0, x.1 - 1);
            while y.1 > 0 && y.0[y.1 - 1] >= 128 { y.1 -= 1; }
            exports.push(y.n());
        }
    }
    // ---------- who stays ----------
    let calls: Vec<Vec<usize>> = (0..types.len()).map(|k| { let mut v = vec![]; if k >= imported { walk(body(k), &mut |w, _, _, n| if w == 0 { v.push(n) }); } v }).collect();
    let of = |f: usize| parts.iter().position(|p| p.1.iter().any(|c| names[f].contains(c)) && !names[f].contains("5types") && !names[f].contains("::types::"));
    let reach = |roots: Vec<usize>| { let mut seen: BTreeSet<usize> = BTreeSet::new(); let mut q = roots; while let Some(f) = q.pop() { if seen.insert(f) { q.extend(&calls[f]); } } seen };
    let core = reach(exports.into_iter().chain(table.values().copied().filter(|f| of(*f).is_none())).chain(0..imported).collect());
    let mut home: BTreeMap<usize, Option<usize>> = BTreeMap::new();
    for k in 0..parts.len() {
        for f in reach(table.values().copied().filter(|f| of(*f) == Some(k)).collect()) {
            if !core.contains(&f) {
                // Used by two parts: it stays in the core.
                home.entry(f).and_modify(|h| *h = None).or_insert(Some(k));
            }
        }
    }
    // What a function of the core calls has to be in the core as well.
    for f in reach(home.iter().filter(|h| h.1.is_none()).map(|h| *h.0).collect()) {
        home.insert(f, None);
    }
    let part = |f: usize| home.get(&f).copied().flatten();
    // ---------- the parts ----------
    let out = std::path::Path::new(&a[1]);
    std::fs::create_dir_all(out).expect("a folder");
    let (mut shared, mut globals) = (BTreeSet::new(), BTreeSet::new());
    for (k, p) in parts.iter().enumerate() {
        let mine: Vec<usize> = home.iter().filter(|h| *h.1 == Some(k)).map(|h| *h.0).collect();
        let (mut need, mut glob) = (BTreeSet::new(), BTreeSet::new());
        for f in &mine {
            walk(body(*f), &mut |w, _, _, n| _ = if w == 1 { glob.insert(n) } else { part(n) != Some(k) && need.insert(n) });
        }
        let number: BTreeMap<usize, usize> = need.iter().chain(&mine).enumerate().map(|(n, f)| (*f, n)).collect();
        let global: BTreeMap<usize, usize> = glob.iter().enumerate().map(|(n, g)| (*g, n)).collect();
        let mut m = b"\0asm\x01\0\0\0".to_vec();
        section(&mut m, 1, get(1));
        let mut b = vec![];
        u(&mut b, (need.len() + glob.len() + 2) as u64);
        for f in &need { name(&mut b, "core"); name(&mut b, &format!("f{f}")); b.push(0); u(&mut b, types[*f] as u64); }
        for g in &glob { name(&mut b, "core"); name(&mut b, &format!("g{g}")); b.extend([3, 0x7f, 1]); }
        name(&mut b, "core"); name(&mut b, "memory"); b.extend([2, 0, 1]);
        name(&mut b, "core"); name(&mut b, "table"); b.extend([1, 0x70, 0, 1]);
        section(&mut m, 2, &b);
        b.clear();
        u(&mut b, mine.len() as u64);
        mine.iter().for_each(|f| u(&mut b, types[*f] as u64));
        section(&mut m, 3, &b);
        b.clear();
        let slots: Vec<(usize, usize)> = table.iter().filter(|s| part(*s.1) == Some(k)).map(|s| (*s.0, *s.1)).collect();
        u(&mut b, slots.len() as u64);
        for (at, f) in &slots { b.extend([0, 0x41]); s(&mut b, *at as i64); b.extend([0x0b, 1]); u(&mut b, number[f] as u64); }
        section(&mut m, 9, &b);
        b.clear();
        u(&mut b, mine.len() as u64);
        for f in &mine {
            let (old, mut new, mut from) = (body(*f), vec![], 0);
            walk(old, &mut |w, at, to, n| { new.extend(&old[from..at]); u(&mut new, if w == 0 { number[&n] } else { global[&n] } as u64); from = to; });
            new.extend(&old[from..]);
            u(&mut b, new.len() as u64);
            b.extend(new);
        }
        section(&mut m, 10, &b);
        println!("{:10} {:9} bytes  {} functions, {} places in the table, {} functions of the core used", p.0, m.len(), mine.len(), slots.len(), need.len());
        std::fs::write(out.join(format!("{}.wasm", p.0)), m).expect("written");
        shared.extend(need);
        globals.extend(glob);
    }
    // ---------- the core ----------
    let place: BTreeMap<usize, usize> = table.iter().rev().map(|s| (*s.1, *s.0)).collect();
    let mut m = b"\0asm\x01\0\0\0".to_vec();
    for (id, b) in &sec {
        match id {
            0 => {}
            7 => {
                let mut b2 = vec![];
                u(&mut b2, (count + shared.len() + globals.len() + 1) as u64);
                let mut r = In(b, 0);
                r.n();
                b2.extend(&b[r.1..]);
                for f in &shared { name(&mut b2, &format!("f{f}")); b2.push(0); u(&mut b2, *f as u64); }
                for g in &globals { name(&mut b2, &format!("g{g}")); b2.push(3); u(&mut b2, *g as u64); }
                name(&mut b2, "table"); b2.extend([1, 0]);
                section(&mut m, 7, &b2);
            }
            10 => {
                let mut b2 = vec![];
                u(&mut b2, code.len() as u64);
                for f in imported..types.len() {
                    let mut one = vec![0];
                    match (part(f), place.get(&f)) {
                        (None, _) => one = body(f).to_vec(),
                        (Some(k), Some(at)) => {
                            one.push(0x41); s(&mut one, k as i64); one.push(0x10); u(&mut one, load as u64);
                            (0..params[types[f]]).for_each(|p| { one.push(0x20); u(&mut one, p as u64); });
                            one.push(0x41); s(&mut one, *at as i64); one.push(0x11); u(&mut one, types[f] as u64); one.extend([0, 0x0b]);
                        }
                        // Only the part calls it.
                        _ => one.extend([0x00, 0x0b]),
                    }
                    u(&mut b2, one.len() as u64);
                    b2.extend(one);
                }
                section(&mut m, 10, &b2);
            }
            _ => section(&mut m, *id, b),
        }
    }
    println!("core       {:9} bytes  of {} without names", m.len(), bytes.len() - sec.iter().filter(|s| s.0 == 0).map(|s| s.1.len() + 6).sum::<usize>());
    std::fs::write(out.join("core.wasm"), m).expect("written");
}
