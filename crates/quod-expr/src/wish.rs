//! What a computation may ask of the computer it runs on, and what comes back. Whoever starts the program decides what is
//! granted; the default is nothing. Nobody else in the program opens a file or a connection.

/// One wish. A path is written with `/` on every system and means a place below the folders that are open to the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Wish<'a> {
    Read(&'a str),
    /// A new file with these bytes. If there is one of this name already, it stays as it is and the wish is refused.
    Write(&'a str, &'a [u8]),
    /// The whole file, in place of what was there: only where a person has said so.
    Replace(&'a str, &'a [u8]),
    /// These bytes behind what is there; without a file it is a new one.
    Append(&'a str, &'a [u8]),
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
impl<'a> Wish<'a> {
    /// The same wish about another place.
    pub fn at(&self, n: &'a str) -> Wish<'a> {
        match *self {
            Wish::Read(_) => Wish::Read(n),
            Wish::Write(_, b) => Wish::Write(n, b),
            Wish::Replace(_, b) => Wish::Replace(n, b),
            Wish::Append(_, b) => Wish::Append(n, b),
            Wish::List(_) => Wish::List(n),
            Wish::Remove(_) => Wish::Remove(n),
            Wish::Folder(_) => Wish::Folder(n),
            Wish::Fetch(_) => Wish::Fetch(n),
        }
    }
}
impl Wish<'_> {
    /// No more bytes than this come in at once.
    pub const MOST: u64 = 1 << 28;
    /// The file, folder or address that it is about.
    pub fn name(&self) -> &str {
        match self { Wish::Read(n) | Wish::Write(n, _) | Wish::Replace(n, _) | Wish::Append(n, _) | Wish::List(n) | Wish::Remove(n) | Wish::Folder(n) | Wish::Fetch(n) => n }
    }
    /// Does it leave something changed behind?
    pub fn changes(&self) -> bool {
        !matches!(self, Wish::Read(_) | Wish::List(_) | Wish::Fetch(_))
    }
    /// What it brings along.
    pub fn bytes(&self) -> &[u8] {
        match self { Wish::Write(_, b) | Wish::Replace(_, b) | Wish::Append(_, b) => b, _ => &[] }
    }
    /// The sentence for a person where a new file has the name of an old one.
    pub fn taken(&self) -> String {
        format!("There is something with the name {} already, and nothing is written over it unasked. Take another name, or add OverwriteTarget -> True", self.name())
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
            Wish::Replace(..) => write!(f, "write over the file {n}"),
            Wish::Append(..) => write!(f, "add to the file {n}"),
            Wish::List(_) if n.is_empty() => write!(f, "look into the present folder"),
            Wish::List(_) => write!(f, "look into the folder {n}"),
            Wish::Remove(_) => write!(f, "delete {n}"),
            Wish::Folder(_) => write!(f, "make the folder {n}"),
            Wish::Fetch(_) => write!(f, "load {n} from the network"),
        }
    }
}
