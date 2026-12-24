//! What a computation may ask of the computer it runs on, and what comes back. Whoever starts the program decides what is
//! granted; the default is nothing. Nobody else in the program opens a file or a connection.

/// One wish. A path is written with `/` on every system and means a place below the folders that are open to the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Wish<'a> {
    Read(&'a str),
    /// The whole file, in place of what was there.
    Write(&'a str, &'a [u8]),
    /// What is in this folder.
    List(&'a str),
    Remove(&'a str),
    /// Make this folder.
    Folder(&'a str),
    /// What this address on the network gives.
    Fetch(&'a str),
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Got {
    Bytes(Vec<u8>),
    Names(Vec<Named>),
    Done,
}
/// Something in a folder.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Named {
    pub name: String,
    pub folder: bool,
    pub size: u64,
}
impl Wish<'_> {
    /// No more bytes than this come in at once.
    pub const MOST: u64 = 1 << 28;
    /// The file, folder or address that it is about.
    pub fn name(&self) -> &str {
        match self { Wish::Read(n) | Wish::Write(n, _) | Wish::List(n) | Wish::Remove(n) | Wish::Folder(n) | Wish::Fetch(n) => n }
    }
    /// Does it leave something changed behind?
    pub fn changes(&self) -> bool {
        matches!(self, Wish::Write(..) | Wish::Remove(_) | Wish::Folder(_))
    }
    /// The sentence for a person when it is not granted.
    pub fn refused(&self, why: &str) -> String {
        format!("This calculation wants to {self}, {}", if why.is_empty() { "and nothing here has given it leave to do so" } else { why })
    }
}
impl std::fmt::Display for Wish<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let n = self.name();
        match self {
            Wish::Read(_) => write!(f, "read the file {n}"),
            Wish::Write(..) => write!(f, "write the file {n}"),
            Wish::List(_) if n.is_empty() => write!(f, "look into the present folder"),
            Wish::List(_) => write!(f, "look into the folder {n}"),
            Wish::Remove(_) => write!(f, "delete {n}"),
            Wish::Folder(_) => write!(f, "make the folder {n}"),
            Wish::Fetch(_) => write!(f, "load {n} from the network"),
        }
    }
}
