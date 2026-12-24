//! What a calculation at the terminal may read and write. Files below the present folder are open, as they are to any program
//! somebody starts there; others only with `--allow-read` and `--allow-write`. The network is closed.
use quod_expr::{Got, Named, Wish};
use std::io::{ErrorKind, Read};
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
        let mut r = Rights { read: look.iter().filter_map(|p| real(p).ok()).collect(), write: real(&look[0]).into_iter().collect(), look };
        r.read.extend(more(read)?);
        r.write.extend(more(write)?);
        Ok(r)
    }
    /// The place itself after every link and `..`, if it is open. A file that is to be made need not be there, but its folder.
    fn place(&self, w: &Wish, path: &Path) -> Result<PathBuf, String> {
        let real = match std::fs::canonicalize(path) {
            Ok(p) => p,
            Err(e) if e.kind() == ErrorKind::NotFound && matches!(w, Wish::Write(..) | Wish::Folder(_)) => {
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
        if open.iter().any(inside) { Ok(real) } else { Err(w.refused(&format!("which lies outside of the folder you are in. {} allows it", if w.changes() { "--allow-write <folder>" } else { "--allow-read <folder>" }))) }
    }
    pub fn reach(&self, w: &Wish) -> Result<Got, String> {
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
                std::fs::File::open(&at).map_err(|e| said(w, &e))?.take(Wish::MOST + 1).read_to_end(&mut b).map_err(|e| said(w, &e))?;
                Ok(Got::Bytes(b))
            }
            Wish::Write(_, b) => done(std::fs::write(&at, b)),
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
        assert!(put(own.join("a")).is_ok() && r.reach(&Wish::Folder(&text(&own.join("f")))).is_ok() && put(own.join("f/b")).is_ok());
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
}
