//! What a calculation at the terminal may read and write. Files below the present folder can be read, others only with
//! `--allow-read`. Nothing is written, renamed or deleted anywhere without `--allow-write`: whoever tries out a line that
//! somebody sent should lose nothing by it. The network is closed.
use quod_expr::{Got, Named, Wish};
use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};

#[derive(Default)]
pub struct Rights {
    /// Folders and files, with every link in them followed.
    read: Vec<PathBuf>,
    write: Vec<PathBuf>,
    /// Where names are looked for: the present folder, and that of the script.
    pub look: Vec<PathBuf>,
}
impl Rights {
    /// `script`: its folder is open for reading, because its packages lie there.
    pub fn new(script: Option<PathBuf>, read: &[String], write: &[String]) -> Result<Rights, String> {
        let real = |p: &Path| std::fs::canonicalize(p).map_err(|e| format!("{} cannot be opened to calculations: {e}", p.display()));
        let here = PathBuf::from(".");
        let script = script.map(|p| if p.as_os_str().is_empty() { here.clone() } else { p });
        let look: Vec<PathBuf> = [Some(here), script].into_iter().flatten().collect();
        let more = |v: &[String]| v.iter().map(|p| real(Path::new(p))).collect::<Result<Vec<_>, _>>();
        // Of a present folder that is gone nothing is open
        let mut r = Rights { read: look.iter().filter_map(|p| real(p).ok()).collect(), write: vec![], look };
        r.read.extend(more(read)?);
        r.write.extend(more(write)?);
        Ok(r)
    }
    /// The place itself after every link and `..`, if it is open. A file that is to be made need not be there, but its folder.
    fn place(&self, w: &Wish, path: &Path) -> Result<PathBuf, String> {
        let real = match std::fs::canonicalize(path) {
            Ok(p) => p,
            Err(e) if e.kind() == ErrorKind::NotFound && w.changes() && !matches!(w, Wish::Remove(_)) => {
                // A link that leads nowhere would be followed when the file is made
                let link = std::fs::symlink_metadata(path).is_ok();
                let folder = path.parent().map(|p| if p.as_os_str().is_empty() { Path::new(".") } else { p }).filter(|_| !link).and_then(|p| std::fs::canonicalize(p).ok());
                match (folder, path.components().next_back()) {
                    (Some(f), Some(Component::Normal(n))) => f.join(n),
                    _ => return Err(format!("There is no folder for {}", path.display())),
                }
            }
            Err(e) => return Err(said(w, &e)),
        };
        let open = if w.changes() { &self.write } else { &self.read };
        // The folder that is open is not to be removed itself
        let inside = |f: &PathBuf| real.starts_with(f) && !(matches!(w, Wish::Remove(_)) && real == *f && real.is_dir());
        if open.iter().any(inside) { Ok(real) } else { Err(w.refused(if w.changes() { "which lies outside of the folders that it may write to. --allow-write <folder> opens another" } else { "which lies outside of the folder you are in. --allow-read <folder> allows it" })) }
    }
    pub fn reach(&self, w: &Wish) -> Result<Got, String> {
        // Before anything else, so that nobody learns by trying to write which files there are
        if w.changes() && self.write.is_empty() {
            return Err(w.refused("and it changes no file without your leave. Start Quod with --allow-write <folder> to give it, or with --allow-write . for the folder you are in"));
        }
        if let Wish::Fetch(_) = w {
            return Err(w.refused("and it has no access to the network"));
        }
        let name = Path::new(if w.name().is_empty() { "." } else { w.name() });
        // Beside the script only what is to be read, and only if the present folder has nothing of that name
        let path = if name.is_absolute() || w.changes() { name.to_path_buf() } else { self.look.iter().map(|f| f.join(name)).find(|p| p.exists()).unwrap_or(name.to_path_buf()) };
        let at = self.place(w, &path)?;
        let done = |r: std::io::Result<()>| r.map(|_| Got::Done).map_err(|e| said(w, &e));
        match w {
            Wish::Read(_) => {
                // Opening a pipe would wait for ever
                if !at.is_file() {
                    return Err(format!("{} is no file", w.name()));
                }
                let mut b = vec![];
                File::open(&at).map_err(|e| said(w, &e))?.take(Wish::MOST + 1).read_to_end(&mut b).map_err(|e| said(w, &e))?;
                Ok(Got::Bytes(b))
            }
            // The system itself sees to it that nothing is there, also if it has come in the meantime
            Wish::Write(_, b) => match File::options().write(true).create_new(true).open(&at) {
                Err(e) if e.kind() == ErrorKind::AlreadyExists => Err(w.taken()),
                f => done(f.and_then(|mut f| f.write_all(b))),
            },
            Wish::Replace(_, b) => done(std::fs::write(&at, b)),
            Wish::Append(_, b) => done(File::options().append(true).create(true).open(&at).and_then(|mut f| f.write_all(b))),
            Wish::Remove(_) => done(if at.is_dir() { std::fs::remove_dir(&at) } else { std::fs::remove_file(&at) }),
            Wish::Folder(_) => done(if at.is_dir() { Ok(()) } else { std::fs::create_dir(&at) }),
            Wish::List(_) => {
                let one = |e: std::io::Result<std::fs::DirEntry>| e.and_then(|e| Ok(Named { name: e.file_name().to_string_lossy().into(), folder: e.file_type()?.is_dir(), size: e.metadata()?.len() }));
                let mut v = std::fs::read_dir(&at).and_then(|d| d.map(one).collect::<Result<Vec<_>, _>>()).map_err(|e| said(w, &e))?;
                v.sort();
                Ok(Got::Names(v))
            }
            _ => Err(w.refused("")),
        }
    }
}
fn said(w: &Wish, e: &std::io::Error) -> String {
    let n = w.name();
    match e.kind() {
        ErrorKind::NotFound => format!("There is no file or folder {n}"),
        ErrorKind::PermissionDenied => format!("The system does not let this program {w}"),
        _ => format!("This program could not {w}: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nothing_is_written_elsewhere() {
        let top = std::env::temp_dir().join(format!("quod-write-{}", std::process::id()));
        let (own, other) = (top.join("own"), top.join("other"));
        std::fs::create_dir_all(&own).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        let text = |p: &Path| p.to_str().unwrap().to_string();
        let r = Rights::new(None, &[], &[text(&own)]).unwrap();
        let put = |p: PathBuf| r.reach(&Wish::Write(&text(&p), b"1"));
        assert!(put(own.join("a")).is_ok(), "a new file");
        // An old one stays as it is until somebody says that it may go
        let a = text(&own.join("a"));
        assert!(r.reach(&Wish::Write(&a, b"2")).unwrap_err().contains("already") && std::fs::read(&a).unwrap() == b"1");
        assert!(r.reach(&Wish::Append(&a, b"2")).is_ok() && std::fs::read(&a).unwrap() == b"12");
        assert!(r.reach(&Wish::Replace(&a, b"3")).is_ok() && std::fs::read(&a).unwrap() == b"3");
        assert!(r.reach(&Wish::Folder(&text(&own.join("f")))).is_ok() && put(own.join("f/b")).is_ok());
        for p in [other.join("a"), own.join("../other/a"), own.join("f/../../other/a"), top.join("a")] {
            assert!(put(p.clone()).unwrap_err().contains("--allow-write"), "{}", p.display());
        }
        #[cfg(unix)]
        {
            // A link that leads out, to a folder, a file, and a file that is not there yet
            std::fs::write(other.join("b"), "2").unwrap();
            for (to, name) in [(other.clone(), "out"), (other.join("b"), "file"), (other.join("new"), "none")] {
                std::os::unix::fs::symlink(to, own.join(name)).unwrap();
            }
            for p in ["out/a", "file", "none"] {
                assert!(put(own.join(p)).is_err(), "{p}");
            }
            assert!(std::fs::read(other.join("b")).unwrap() == b"2" && !other.join("new").exists());
        }
        assert!(r.reach(&Wish::Remove(&text(&own))).is_err() && r.reach(&Wish::Remove(&text(&other))).is_err());
        assert!(r.reach(&Wish::Remove(&text(&own.join("a")))).is_ok() && !own.join("a").exists());
        // Leave to write is no leave to read
        assert!(r.reach(&Wish::Read(&text(&own.join("f/b")))).unwrap_err().contains("--allow-read"));
        assert!(r.reach(&Wish::Fetch("https://example.org")).unwrap_err().contains("no access to the network"));
        std::fs::remove_dir_all(&top).unwrap();
    }
    /// Without leave nothing is changed, also not in the present folder and beside a script, and the sentence says how to give it.
    #[test]
    fn nothing_is_changed_without_leave() {
        let top = std::env::temp_dir().join(format!("quod-leave-{}", std::process::id()));
        std::fs::create_dir_all(&top).unwrap();
        std::fs::write(top.join("a"), "1").unwrap();
        let a = top.join("a").to_str().unwrap().to_string();
        let r = Rights::new(Some(top.clone()), std::slice::from_ref(&a), &[]).unwrap();
        for w in [Wish::Write("quod-new", b"2"), Wish::Write(&a, b"2"), Wish::Replace(&a, b"2"), Wish::Append(&a, b"2"), Wish::Remove(&a), Wish::Folder("quod-new")] {
            let m = r.reach(&w).unwrap_err();
            assert!(m.contains("without your leave") && m.contains("--allow-write"), "{m}");
        }
        assert!(std::fs::read(&a).unwrap() == b"1" && !Path::new("quod-new").exists() && matches!(r.reach(&Wish::Read(&a)), Ok(Got::Bytes(_))));
        std::fs::remove_dir_all(&top).unwrap();
    }
}
