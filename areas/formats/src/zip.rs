//! ZIP archives: files with their names in one, as APPNOTE.TXT of PKWARE describes them. No archive in parts, no passwords.
use crate::bytes::{self, unpack};
use quod_area::flate::crc32;
use quod_area::{flate, say, Cx, No, R};
use quod_area::tables::{Column, Table};
use quod_area::Out;
use quod_expr::Expr;

pub struct Entry {
    pub name: String,
    method: u16,
    crc: u32,
    pub size: usize,
    packed: usize,
    at: usize,
    secret: bool,
}
pub struct Zip<'a> {
    b: &'a [u8],
    pub entries: Vec<Entry>,
}
fn half(b: &[u8], k: usize) -> usize {
    b.get(k..k + 2).map_or(0, |x| u16::from_le_bytes([x[0], x[1]]) as usize)
}
fn word(b: &[u8], k: usize) -> usize {
    b.get(k..k + 4).map_or(0, |x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize)
}
impl<'a> Zip<'a> {
    pub fn open(cx: &Cx, b: &'a [u8]) -> R<Zip<'a>> {
        let bad = |cx: &Cx| cx.refuse(No::Input, "This is no ZIP archive, or it is damaged");
        // The list of contents is at the end, behind it at most a remark
        let from = b.len().saturating_sub(65_557);
        let Some(end) = b[from..].windows(4).rposition(|w| w == b"PK\x05\x06").map(|k| k + from).filter(|k| k + 22 <= b.len()) else { return bad(cx) };
        let (n, mut at) = (half(b, end + 10), word(b, end + 16));
        if n == 0xffff || at == 0xffff_ffff {
            return cx.refuse(No::Unsupported, "Archives as large as this one cannot be read here");
        }
        cx.spend(200 * n as u64)?;
        let mut entries = vec![];
        for _ in 0..n {
            if b.get(at..at + 4) != Some(b"PK\x01\x02") || at + 46 > b.len() {
                return bad(cx);
            }
            let (name, extra, note) = (half(b, at + 28), half(b, at + 30), half(b, at + 32));
            let Some(raw) = b.get(at + 46..at + 46 + name) else { return bad(cx) };
            entries.push(Entry { name: String::from_utf8_lossy(raw).into_owned(), method: half(b, at + 10) as u16, crc: word(b, at + 16) as u32, packed: word(b, at + 20), size: word(b, at + 24), at: word(b, at + 42), secret: half(b, at + 8) & 1 == 1 });
            at += 46 + name + extra + note;
        }
        Ok(Zip { b, entries })
    }
    /// The content of one file, `None` if there is none of this name.
    pub fn read(&self, cx: &Cx, name: &str) -> R<Option<Vec<u8>>> {
        let Some(e) = self.entries.iter().find(|e| e.name == name) else { return Ok(None) };
        let bad = |cx: &Cx| cx.refuse(No::Input, say!("The file {name} in the archive is damaged", name = crate::guess::shown(&e.name)));
        if e.secret {
            return cx.refuse(No::Unsupported, "This archive is locked with a password, and cannot be read here");
        }
        if self.b.get(e.at..e.at + 4) != Some(b"PK\x03\x04") {
            return bad(cx);
        }
        let from = e.at + 30 + half(self.b, e.at + 26) + half(self.b, e.at + 28);
        let Some(raw) = self.b.get(from..from + e.packed) else { return bad(cx) };
        if e.size > bytes::MOST {
            return cx.refuse(No::Unsupported, say!("The file {name} in the archive is larger than {n} megabytes, and is not read", name = crate::guess::shown(&e.name), n = bytes::MOST >> 20));
        }
        let v = match e.method {
            0 => raw.to_vec(),
            8 => unpack(cx, raw, Some(e.size))?,
            _ => return cx.refuse(No::Unsupported, "This archive is packed in a way that cannot be read here"),
        };
        cx.spend(2 * v.len() as u64)?;
        if v.len() != e.size || crc32(&v) != e.crc { bad(cx) } else { Ok(Some(v)) }
    }
}
/// An archive with these files. The times in it are the first that the format knows, so that the same files give the same bytes.
pub fn make(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut out, mut list): (Vec<u8>, Vec<u8>) = (vec![], vec![]);
    for (name, b) in files {
        let packed = flate::deflate(b);
        let (method, body) = if packed.len() < b.len() { (8u16, &packed) } else { (0, b) };
        let mut head = vec![20, 0, 0, 8];
        head.extend(method.to_le_bytes());
        head.extend([0, 0, 0x21, 0]);
        head.extend(crc32(b).to_le_bytes());
        head.extend((body.len() as u32).to_le_bytes());
        head.extend((b.len() as u32).to_le_bytes());
        head.extend((name.len() as u16).to_le_bytes());
        head.extend([0, 0]);
        list.extend(b"PK\x01\x02\x14\x00");
        list.extend(&head);
        list.extend([0; 10]);
        list.extend((out.len() as u32).to_le_bytes());
        list.extend(name.as_bytes());
        out.extend(b"PK\x03\x04");
        out.extend(&head);
        out.extend(name.as_bytes());
        out.extend(body);
    }
    let (at, n) = (out.len() as u32, files.len() as u16);
    out.extend(&list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend(n.to_le_bytes());
    out.extend(n.to_le_bytes());
    out.extend((list.len() as u32).to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend([0, 0]);
    out
}
/// What is in an archive, or the bytes of one file in it.
pub fn listed(cx: &mut Cx, b: &[u8], part: &str) -> R {
    let z = Zip::open(cx, b)?;
    if !part.is_empty() && part != "Tabular" {
        return match z.read(cx, part)? { Some(v) => Ok(Out::Done(bytes::made(&v))), None => cx.refuse(No::Input, say!("There is no file {part} in this archive", part)) };
    }
    let columns = vec![Column::of(cx, "file", &Expr::list(z.entries.iter().map(|e| Expr::str(&*e.name)).collect()))?, Column::of(cx, "bytes", &Expr::ints(z.entries.iter().map(|e| e.size as i64).collect()))?];
    Ok(Out::Done(Table::new(columns).expr(cx)?))
}
/// `{"a.txt" -> "text", "b.bin" -> ByteArray[...]}`
pub fn written(cx: &mut Cx, e: &Expr) -> R<Vec<u8>> {
    let mut v: Vec<(String, Vec<u8>)> = vec![];
    for r in if e.is_list() { e.args() } else { &[] } {
        match r.args_of("Rule") {
            Some([n, b]) if n.as_str().is_some_and(|n| !n.is_empty() && n.len() < 60_000 && !v.iter().any(|x| x.0 == n)) => v.push((n.as_str().unwrap_or("").into(), bytes::of(cx, b)?)),
            _ => return cx.refuse(No::Input, "An archive is made of names with contents, {\"a.txt\" -> \"some text\"}, each name once"),
        }
    }
    if v.is_empty() || v.len() > 60_000 {
        return cx.refuse(No::Input, "An archive is made of names with contents, {\"a.txt\" -> \"some text\"}, each name once");
    }
    cx.spend(200 * v.iter().map(|x| x.1.len() as u64).sum::<u64>())?;
    Ok(make(&v))
}
