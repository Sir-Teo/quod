//! Files that exist only in the memory of the program: what a person gave to a page, and what tests work with. Whoever lends
//! a session this shelf has allowed it everything on it and nothing beside it.
use quod_expr::{Got, Named, Wish};
use quod_kernel::Outside;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard};

#[derive(Default)]
pub struct Shelf {
    files: Mutex<BTreeMap<String, Vec<u8>>>,
    /// May a calculation put something on it? What a person gave is otherwise only read.
    pub open: bool,
    /// The time that a result names, in seconds since 1970; 0 is none.
    pub now: AtomicI64,
    /// Seconds since some moment, for `Timing`, where the program around it has a clock.
    pub clock: Option<fn() -> f64>,
    /// What somebody can do who wants a file that is not here.
    pub how: &'static str,
}
impl Shelf {
    pub fn of(files: &[(&str, &[u8])]) -> Shelf {
        Shelf { files: Mutex::new(files.iter().map(|(n, b)| (n.to_string(), b.to_vec())).collect()), ..Shelf::default() }
    }
    /// What the gate lends to every example, so that authors can write some that read and write: `example.txt` with two lines,
    /// `example.csv` with two columns, and room for more.
    pub fn example() -> Shelf {
        Shelf { open: true, now: AtomicI64::new(1_798_718_400), ..Shelf::of(&[("example.txt", b"one\ntwo\n"), ("example.csv", b"a,b\n1,2\n3,4\n")]) }
    }
    /// An empty one, with what somebody can do who wants a file that is not here.
    pub fn new(how: &'static str) -> Shelf {
        Shelf { how, ..Shelf::default() }
    }
    pub fn put(&self, name: &str, bytes: Vec<u8>) {
        self.all().insert(name.into(), bytes);
    }
    pub fn take(&self, name: &str) {
        self.all().remove(name);
    }
    fn missing(&self, path: &str) -> String {
        format!("There is no file {path}{}{}", if self.how.is_empty() { "" } else { " here. " }, self.how)
    }
    fn all(&self) -> MutexGuard<'_, BTreeMap<String, Vec<u8>>> {
        self.files.lock().unwrap_or_else(|p| p.into_inner())
    }
}
/// `a/./b` as `a/b`. A path that goes up or begins at the root names nothing here.
fn plain(path: &str) -> Option<String> {
    let v: Vec<&str> = path.split('/').filter(|p| !p.is_empty() && *p != ".").collect();
    (!path.starts_with('/') && !path.contains(['\\', '\0']) && !v.contains(&"..")).then(|| v.join("/"))
}
impl Outside for Shelf {
    fn read(&self, name: &str) -> Result<String, String> {
        match self.reach(&Wish::Read(name))? { Got::Bytes(b) => String::from_utf8(b).map_err(|_| format!("{name} is not text")), _ => Err(format!("{name} is not text")) }
    }
    fn seconds(&self) -> Option<f64> {
        self.clock.map(|f| f())
    }
    fn now(&self) -> Option<i64> {
        Some(self.now.load(Ordering::Relaxed)).filter(|t| *t != 0)
    }
    fn reach(&self, w: &Wish) -> Result<Got, String> {
        let Some(path) = plain(w.name()).filter(|_| !matches!(w, Wish::Fetch(_))) else { return Err(w.refused("which is not among the files given to it")) };
        if w.changes() && !self.open {
            return Err(w.refused("and it may only read here"));
        }
        let mut all = self.all();
        let below = format!("{path}/");
        let inside = |n: &str| if path.is_empty() { Some(n.to_string()) } else { n.strip_prefix(&below).map(String::from) };
        match w {
            Wish::Read(_) => all.get(&path).cloned().map(Got::Bytes).ok_or_else(|| self.missing(&path)),
            Wish::Write(..) if all.contains_key(&path) => Err(w.taken()),
            Wish::Write(_, b) | Wish::Replace(_, b) => {
                all.insert(path, b.to_vec());
                Ok(Got::Done)
            }
            Wish::Append(_, b) => {
                all.entry(path).or_default().extend(*b);
                Ok(Got::Done)
            }
            Wish::Remove(_) => all.remove(&path).map(|_| Got::Done).ok_or_else(|| self.missing(&path)),
            Wish::List(_) => {
                let mut v: Vec<Named> = all.iter().filter_map(|(n, b)| inside(n).map(|n| match n.split_once('/') { Some((f, _)) => Named { name: f.into(), folder: true, size: 0 }, None => Named { name: n, folder: false, size: b.len() as u64 } })).collect();
                v.dedup();
                if v.is_empty() && !path.is_empty() { Err(format!("There is no folder {path}")) } else { Ok(Got::Names(v)) }
            }
            // Folders are part of the names of the files in them
            _ => Ok(Got::Done),
        }
    }
}
