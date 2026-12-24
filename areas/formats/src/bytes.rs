//! Bytes as a value, `ByteArray["SGVsbG8="]`, and the texts that stand for bytes: base64, base32, base16, and what a web
//! address may hold. Compressed data in the wrappings of zlib and gzip.
use quod_area::{flate, say, Cx, No, Out, Say, R};
use quod_expr::{Data, Expr};

// ---------- base64 and its relatives ----------
pub const BASES: &[(&str, &[u8], u32)] = &[
    ("Base64", b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/", 6),
    ("Base64URL", b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_", 6),
    ("Base32", b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567", 5),
    ("Base16", b"0123456789abcdef", 4),
];
pub fn base_named(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim()).replace(' ', "");
    let n = match t.as_str() { "hex" | "hexadecimal" => "base16", t => t };
    BASES.iter().find(|b| b.0.eq_ignore_ascii_case(n)).map(|b| Expr::str(b.0))
}
/// So many signs make a whole number of bytes: 4 of base64, 8 of base32, 2 of base16.
fn group(bits: u32) -> usize {
    match bits { 6 => 4, 5 => 8, _ => 2 }
}
pub fn encode(b: &[u8], base: &str) -> String {
    let (name, signs, bits) = BASES.iter().find(|x| x.0 == base).unwrap_or(&BASES[0]);
    let mut s = String::with_capacity(b.len() * 8 / *bits as usize + 8);
    let (mut acc, mut n) = (0u32, 0);
    for x in b {
        acc = acc << 8 | *x as u32;
        n += 8;
        while n >= *bits {
            n -= bits;
            s.push(signs[(acc >> n) as usize & ((1 << bits) - 1)] as char);
        }
        acc &= (1 << n) - 1;
    }
    if n > 0 {
        s.push(signs[(acc << (bits - n)) as usize] as char);
    }
    while *name != "Base64URL" && s.len() % group(*bits) != 0 {
        s.push('=');
    }
    s
}
/// Line ends are left out. Anything else that is no sign of this base is a mistake.
pub fn decode(t: &str, base: &str) -> Result<Vec<u8>, Say> {
    let (_, signs, bits) = BASES.iter().find(|x| x.0 == base).unwrap_or(&BASES[0]);
    let mut value = [255u8; 256];
    for (k, c) in signs.iter().enumerate() {
        value[*c as usize] = k as u8;
        // Base32 and base16 do not care about large and small letters
        if *bits < 6 {
            value[c.to_ascii_uppercase() as usize] = k as u8;
            value[c.to_ascii_lowercase() as usize] = k as u8;
        }
    }
    let t: Vec<u8> = t.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let end = t.len() - t.iter().rev().take_while(|b| **b == b'=').count();
    let mut v = Vec::with_capacity(end * *bits as usize / 8);
    let (mut acc, mut n) = (0u32, 0);
    for (k, c) in t[..end].iter().enumerate() {
        let x = value[*c as usize];
        if x == 255 {
            let sign = String::from_utf8_lossy(&t[k..(k + 4).min(end)]).chars().next().unwrap_or('?').to_string();
            return Err(say!("This is no {base}: the sign {sign} does not occur in it", base = base.to_lowercase(), sign));
        }
        acc = acc << bits | x as u32;
        n += bits;
        if n >= 8 {
            n -= 8;
            v.push((acc >> n) as u8);
        }
        acc &= (1 << n) - 1;
    }
    // Signs that are left over make no byte, and what they hold beyond the last byte has to be nothing
    let g = group(*bits);
    let left = end % g;
    if n >= *bits || acc != 0 || t.len() > end && t.len() % g != 0 || left == 1 && *bits > 4 {
        return Err(say!("This {base} is not complete, or a sign in it is wrong", base = base.to_lowercase()));
    }
    Ok(v)
}

// ---------- the value ----------
pub fn made(b: &[u8]) -> Expr {
    Expr::call("ByteArray", vec![Expr::str(encode(b, "Base64"))])
}
pub fn is_bytes(e: &Expr) -> bool {
    matches!(e.args(), [t] if t.as_str().is_some_and(|t| t.len() % 4 == 0 && t.trim_end_matches('=').bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/'))))
}
pub fn short(e: &Expr) -> String {
    let t = e.args().first().and_then(Expr::as_str).unwrap_or("");
    let n = t.len() / 4 * 3 - t.bytes().rev().take_while(|b| *b == b'=').count().min(t.len());
    if n > 40 { format!("{} bytes", quod_area::tables::grouped(n)) } else { e.to_string() }
}
/// The bytes of a `ByteArray`, a list of numbers up to 255 or a text.
pub fn of(cx: &Cx, e: &Expr) -> R<Vec<u8>> {
    if let Some(t) = e.args_of("ByteArray").and_then(|a| a.first()).and_then(Expr::as_str) {
        cx.spend(4 * t.len() as u64)?;
        let _room = cx.room(2 * t.len() as u64)?;
        return decode(t, "Base64").or_else(|m| cx.refuse(No::Input, m));
    }
    if let Some(t) = e.as_str() {
        return Ok(t.as_bytes().to_vec());
    }
    cx.spend(10 * e.len() as u64)?;
    if let Some(Data::U8(v)) = e.as_packed().filter(|p| p.shape().len() == 1).map(|p| p.data()) {
        return Ok(v.clone());
    }
    let all = if e.is_list() { (0..e.len()).map(|k| e.at(k)?.as_i64().and_then(|n| u8::try_from(n).ok())).collect::<Option<Vec<u8>>>() } else { None };
    match all { Some(v) => Ok(v), None => cx.refuse(No::Input, "Bytes are whole numbers from 0 to 255") }
}
pub fn array(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(if is_bytes(&Expr::call("ByteArray", a.to_vec())) { Out::Same } else if let Some(t) = a[0].as_str() {
        Out::Done(made(&decode(t, "Base64").or_else(|m| cx.refuse(No::Input, m))?))
    } else { Out::Done(made(&of(cx, &a[0])?)) })
}
pub fn normal(cx: &mut Cx, a: &[Expr]) -> R {
    let b = of(cx, &a[0])?;
    let _room = cx.room(8 * b.len() as u64)?;
    Ok(Out::Done(Expr::ints(b.into_iter().map(i64::from).collect())))
}
pub fn length(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::from(of(cx, &a[0])?.len() as i64)))
}

// ---------- texts ----------
/// The text that bytes stand for: UTF-8, or UTF-16 if it says so at its beginning, or else the old code of Windows.
pub fn text(cx: &mut Cx, b: &[u8]) -> R<String> {
    cx.spend(2 * b.len() as u64)?;
    let _room = cx.room(2 * b.len() as u64)?;
    let wide = |f: fn([u8; 2]) -> u16| char::decode_utf16(b[2..].chunks_exact(2).map(|c| f([c[0], c[1]]))).collect::<Result<String, _>>().ok();
    let wide = match b { [0xff, 0xfe, ..] => wide(u16::from_le_bytes), [0xfe, 0xff, ..] => wide(u16::from_be_bytes), _ => None };
    if let Some(t) = wide {
        return Ok(t);
    }
    match std::str::from_utf8(b) {
        Ok(t) => Ok(t.strip_prefix('\u{feff}').unwrap_or(t).to_string()),
        Err(_) if b.contains(&0) => cx.refuse(No::Input, "These bytes are no text"),
        Err(_) => {
            cx.note(say!("This text is not in UTF-8. Its signs are read as those of Windows-1252"));
            Ok(b.iter().map(|b| if (0x80..0xa0).contains(b) { WINDOWS[*b as usize - 0x80] } else { *b as char }).collect())
        }
    }
}
/// 80 to 9f of Windows-1252, after the table of the WHATWG; what it leaves open are control signs.
const WINDOWS: [char; 32] = ['€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ'];
pub const CODES: &[&str] = &["UTF-8", "UTF-16LE", "UTF-16BE", "ISO8859-1", "ASCII"];
pub fn from_text(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, code) = (a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""));
    cx.spend(10 * t.len() as u64)?;
    let small = |most: u32| t.chars().map(|c| u8::try_from(c as u32).ok().filter(|b| (*b as u32) <= most)).collect::<Option<Vec<u8>>>();
    let b = match code {
        "UTF-8" | "UTF8" => Some(t.as_bytes().to_vec()),
        "UTF-16LE" => Some(t.encode_utf16().flat_map(u16::to_le_bytes).collect()),
        "UTF-16BE" => Some(t.encode_utf16().flat_map(u16::to_be_bytes).collect()),
        "ISO8859-1" => small(255),
        "ASCII" => small(127),
        _ => return cx.refuse(No::Input, say!("The code {code} is not known here. These are: {all}", code, all = CODES.join(", "))),
    };
    match b { Some(b) => Ok(Out::Done(made(&b))), None => cx.refuse(No::Undefined, say!("This text has signs that {code} does not have", code)) }
}
pub fn to_text(cx: &mut Cx, a: &[Expr]) -> R {
    let (b, code) = (of(cx, &a[0])?, a[1].as_str().unwrap_or(""));
    cx.spend(10 * b.len() as u64)?;
    let wide = |f: fn([u8; 2]) -> u16| if b.len() % 2 == 1 { None } else { char::decode_utf16(b.chunks_exact(2).map(|c| f([c[0], c[1]]))).collect::<Result<String, _>>().ok() };
    let t = match code {
        "UTF-8" | "UTF8" => String::from_utf8(b).ok(),
        "UTF-16LE" => wide(u16::from_le_bytes),
        "UTF-16BE" => wide(u16::from_be_bytes),
        "ISO8859-1" => Some(b.iter().map(|b| *b as char).collect()),
        "ASCII" => b.is_ascii().then(|| b.iter().map(|b| *b as char).collect()),
        _ => return cx.refuse(No::Input, say!("The code {code} is not known here. These are: {all}", code, all = CODES.join(", "))),
    };
    match t { Some(t) => Ok(Out::Done(Expr::str(t))), None => cx.refuse(No::Undefined, say!("These bytes are no text in {code}", code)) }
}
fn base<'a>(cx: &Cx, e: &'a Expr) -> R<&'a str> {
    let n = e.as_str().unwrap_or("");
    if BASES.iter().any(|b| b.0 == n) { Ok(n) } else { cx.refuse(No::Input, say!("The code {n} is not known here. These are: {all}", n, all = BASES.iter().map(|b| b.0).collect::<Vec<_>>().join(", "))) }
}
/// `BaseEncode[bytes or text, "Base64"]`
pub fn base_encode(cx: &mut Cx, a: &[Expr]) -> R {
    let (b, n) = (of(cx, &a[0])?, base(cx, &a[1])?);
    cx.spend(10 * b.len() as u64)?;
    // "what is aGk= in base64" may want the other way
    if let Some(t) = a[0].as_str().filter(|t| t.ends_with('=')).and_then(|t| decode(t, n).ok()).and_then(|b| String::from_utf8(b).ok()).filter(|t| !t.chars().any(char::is_control)) {
        cx.note(say!("This text is {base} already, and stands for “{t}”. To read it, ask: base64 decode {x}", base = n.to_lowercase(), t = crate::guess::shown(&t), x = a[0].as_str().unwrap_or("").to_string()));
    }
    Ok(Out::Done(Expr::str(encode(&b, n))))
}
pub fn base_decode(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, n) = (a[0].as_str().unwrap_or(""), base(cx, &a[1])?);
    cx.spend(10 * t.len() as u64)?;
    match decode(t, n) { Ok(b) => Ok(Out::Done(made(&b))), Err(m) => cx.refuse(No::Input, m) }
}
/// The text behind a code, as people ask for it.
pub fn decoded(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, n) = (a[0].as_str().unwrap_or(""), base(cx, &a[1])?);
    cx.spend(10 * t.len() as u64)?;
    let b = decode(t, n).or_else(|m| cx.refuse(No::Input, m))?;
    match String::from_utf8(b) {
        Ok(t) if !t.chars().any(|c| c.is_control() && !c.is_whitespace()) => Ok(Out::Done(Expr::str(t))),
        Ok(t) => { cx.note(say!("These bytes are no plain text, so they are given as bytes")); Ok(Out::Done(made(t.as_bytes()))) }
        Err(e) => { cx.note(say!("These bytes are no plain text, so they are given as bytes")); Ok(Out::Done(made(e.as_bytes()))) }
    }
}
pub fn url_encode(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    cx.spend(10 * t.len() as u64)?;
    Ok(Out::Done(Expr::str(t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>())))
}
pub fn url_decode(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("").as_bytes();
    cx.spend(10 * t.len() as u64)?;
    let (mut v, mut i) = (Vec::with_capacity(t.len()), 0);
    while i < t.len() {
        let hex = t.get(i + 1..i + 3).filter(|h| t[i] == b'%' && h.iter().all(u8::is_ascii_hexdigit)).and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        if t[i] == b'%' && hex.is_none() {
            return cx.refuse(No::Input, "Behind % stand two hexadecimal digits, and this text has a % without them");
        }
        v.push(hex.unwrap_or(t[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    if t.contains(&b'+') {
        cx.note(say!("A + stays a +. Behind the question mark of an address it can stand for a space"));
    }
    match String::from_utf8(v) { Ok(t) => Ok(Out::Done(Expr::str(t))), Err(_) => cx.refuse(No::Undefined, "The bytes in this text are no UTF-8") }
}

// ---------- compressed data ----------
pub fn crc32(b: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let (mut t, mut k) = ([0u32; 256], 0);
        while k < 256 {
            let (mut c, mut j) = (k as u32, 0);
            while j < 8 {
                c = if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
                j += 1;
            }
            t[k] = c;
            k += 1;
        }
        t
    };
    !b.iter().fold(!0u32, |c, x| TABLE[((c ^ *x as u32) & 255) as usize] ^ (c >> 8))
}
pub fn adler32(b: &[u8]) -> u32 {
    let (mut x, mut y) = (1u32, 0u32);
    for c in b.chunks(5000) {
        for v in c {
            x += *v as u32;
            y += x;
        }
        (x, y) = (x % 65521, y % 65521);
    }
    y << 16 | x
}
/// The most that compressed data may become here: a small file can hold gigabytes of nothing.
pub const MOST: usize = 64 << 20;
/// `known`: how large it says it will be. The work is paid before it is done, for the largest that it can become.
pub fn unpack(cx: &Cx, b: &[u8], known: Option<usize>) -> R<Vec<u8>> {
    // No byte gives more than 1032
    let most = known.unwrap_or(MOST).min(MOST).min(b.len().saturating_mul(1032));
    let mut size = known.map_or(most.min(8 * b.len() + 1000), |_| most);
    loop {
        cx.spend(4 * (size + b.len()) as u64)?;
        let _room = cx.room(size as u64)?;
        match flate::inflate(b, size) {
            Ok(v) => return Ok(v),
            // Larger than was tried, and it may be: once more
            Err(_) if size < most => size = most.min(size.saturating_mul(8)),
            Err(m) if known.is_none() && size == MOST && m.contains("larger") => return cx.refuse(No::Unsupported, say!("This becomes larger than {n} megabytes when it is unpacked, and is not read further", n = MOST >> 20)),
            Err(_) => return cx.refuse(No::Input, "The compressed data is damaged"),
        }
    }
}
pub fn zlib(b: &[u8]) -> Vec<u8> {
    [&[0x78, 0x9c], &flate::deflate(b)[..], &adler32(b).to_be_bytes()].concat()
}
pub fn unzlib(cx: &Cx, b: &[u8], known: Option<usize>) -> R<Vec<u8>> {
    let ok = b.len() > 6 && b[0] & 15 == 8 && (b[0] as u32 * 256 + b[1] as u32) % 31 == 0 && b[1] & 32 == 0;
    if !ok {
        return cx.refuse(No::Input, "This is no data that was compressed with zlib");
    }
    let v = unpack(cx, &b[2..b.len() - 4], known)?;
    if adler32(&v).to_be_bytes() != b[b.len() - 4..] { cx.refuse(No::Input, "The compressed data is damaged: its sum of check is wrong") } else { Ok(v) }
}
pub fn gzip(b: &[u8]) -> Vec<u8> {
    [&[0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255], &flate::deflate(b)[..], &crc32(b).to_le_bytes(), &(b.len() as u32).to_le_bytes()].concat()
}
pub fn gunzip(cx: &Cx, b: &[u8]) -> R<Vec<u8>> {
    let bad = |cx: &Cx| cx.refuse(No::Input, "The compressed data is damaged");
    if b.len() < 18 || b[..3] != [0x1f, 0x8b, 8] || b[3] & 0xe0 != 0 {
        return cx.refuse(No::Input, "This is no data that was compressed with gzip");
    }
    let mut i = 10;
    if b[3] & 4 != 0 {
        i += 2 + u16::from_le_bytes([b[10], b[11]]) as usize;
    }
    for flag in [8, 16] {
        if b[3] & flag != 0 {
            match b.get(i..).and_then(|r| r.iter().position(|c| *c == 0)) { Some(k) => i += k + 1, None => return bad(cx) }
        }
    }
    i += if b[3] & 2 != 0 { 2 } else { 0 };
    let Some(body) = b.get(i..b.len() - 8) else { return bad(cx) };
    let word = |k: usize| u32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
    let v = unpack(cx, body, None)?;
    if crc32(&v) != word(b.len() - 8) || v.len() as u32 != word(b.len() - 4) { cx.refuse(No::Input, "The compressed data is damaged: its sum of check is wrong") } else { Ok(v) }
}
/// Any value as a short text for letters and web pages.
pub fn compress(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20 * a[0].size())?;
    let t = a[0].to_string();
    cx.spend(200 * t.len() as u64)?;
    Ok(Out::Done(Expr::str(format!("1:{}", encode(&zlib(t.as_bytes()), "Base64")))))
}
pub fn uncompress(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = a[0].as_str().and_then(|t| t.strip_prefix("1:")) else { return cx.refuse(No::Input, "Uncompress needs a text that Compress has made. It begins with 1:") };
    cx.spend(10 * t.len() as u64)?;
    let b = decode(t, "Base64").or_else(|m| cx.refuse(No::Input, m))?;
    let v = unzlib(cx, &b, None)?;
    if v.starts_with(b"!bo") {
        return cx.refuse(No::Unsupported, "This was compressed by another program, in a form of its own that cannot be read here");
    }
    cx.spend(100 * v.len() as u64)?;
    match std::str::from_utf8(&v).ok().and_then(|t| quod_expr::parse(t).ok()) { Some(e) => Ok(Out::Eval(e)), None => cx.refuse(No::Input, "What is compressed here is no value") }
}
