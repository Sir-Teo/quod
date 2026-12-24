//! Pictures as rows of numbers: PNG (RFC 2083) and BMP. What a picture looks like is not the business of this file; it
//! gives its size and its numbers, and makes a file from numbers.
use crate::bytes::{crc32, unzlib, zlib};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::{Data, Expr};

struct Picture {
    wide: usize,
    high: usize,
    channels: usize,
    bits: usize,
    /// Rows from above, one byte for each channel; of 16 bits the upper half.
    data: Vec<u8>,
}
/// So many places for numbers and no more.
const MOST: usize = 64 << 20;
fn big(b: &[u8], k: usize) -> usize {
    b.get(k..k + 4).map_or(0, |x| u32::from_be_bytes([x[0], x[1], x[2], x[3]]) as usize)
}
fn small(b: &[u8], k: usize) -> i64 {
    b.get(k..k + 4).map_or(0, |x| i32::from_le_bytes([x[0], x[1], x[2], x[3]]) as i64)
}
fn damaged<T>(cx: &Cx, f: &str) -> R<T> {
    cx.refuse(No::Input, say!("This {f} is damaged or not complete", f))
}
/// `full`: with the numbers, or only the size.
fn png(cx: &mut Cx, b: &[u8], full: bool) -> R<Picture> {
    if b.len() < 45 || b[..8] != *b"\x89PNG\r\n\x1a\n" || b[12..16] != *b"IHDR" || big(b, 8) != 13 || crc32(&b[12..29]) as usize != big(b, 29) {
        return damaged(cx, "PNG");
    }
    let (wide, high, depth, kind, laced) = (big(b, 16), big(b, 20), b[24] as usize, b[25], b[28]);
    let inner = match (kind, depth) { (0, 1 | 2 | 4 | 8 | 16) | (3, 1 | 2 | 4 | 8) => 1, (2, 8 | 16) => 3, (4, 8 | 16) => 2, (6, 8 | 16) => 4, _ => return damaged(cx, "PNG") };
    if wide == 0 || high == 0 || b[26] != 0 || b[27] != 0 || laced > 1 {
        return damaged(cx, "PNG");
    }
    // In 64 bits, because in a browser the product of two sizes does not fit into a usize
    if full && (wide as u64).saturating_mul(high as u64).saturating_mul(4 * (depth as u64).div_ceil(8)) > 2 * MOST as u64 {
        return cx.refuse(No::Unsupported, "This picture is too large to be read here");
    }
    let mut p = Picture { wide, high, channels: inner, bits: depth, data: vec![] };
    let (mut at, mut packed, mut colours, mut ended) = (33, vec![], vec![], false);
    while full && at + 12 <= b.len() && !ended {
        let (n, name) = (big(b, at), &b[at + 4..at + 8]);
        let Some(body) = b[at + 8..].get(..n).filter(|_| b.len() - at - 12 >= n) else { return damaged(cx, "PNG") };
        cx.spend(2 * n as u64)?;
        if crc32(&b[at + 4..at + 8 + n]) as usize != big(b, at + 8 + n) {
            return damaged(cx, "PNG");
        }
        match name {
            b"IDAT" => packed.extend_from_slice(body),
            b"PLTE" => colours = body.to_vec(),
            b"IEND" => ended = true,
            // A small first letter says that the picture can be read without this piece
            [c, ..] if c.is_ascii_uppercase() => return damaged(cx, "PNG"),
            _ => {}
        }
        at += 12 + n;
    }
    if kind == 3 {
        p.channels = 3;
    }
    if !full {
        cx.spend(b.len() as u64)?;
        if !b.windows(8).any(|w| w == b"\0\0\0\0IEND") {
            cx.note("The end of this PNG is missing: it is not complete, and this is the size that it was meant to have");
        }
        return Ok(p);
    }
    if laced == 1 {
        return cx.refuse(No::Unsupported, "This PNG is stored in seven passes, which cannot be read here yet");
    }
    let row = (wide * inner * depth).div_ceil(8);
    let size = (row + 1) * high;
    let raw = unzlib(cx, &packed, Some(size))?;
    if !ended || raw.len() != size {
        return damaged(cx, "PNG");
    }
    cx.spend(20 * size as u64)?;
    let _room = cx.room((wide * high * p.channels) as u64)?;
    let step = (inner * depth).div_ceil(8);
    let (mut last, mut now) = (vec![0u8; row], vec![0u8; row]);
    for l in raw.chunks_exact(row + 1) {
        for k in 0..row {
            let (a, up) = (if k >= step { now[k - step] } else { 0 }, last[k]);
            let c = if k >= step { last[k - step] } else { 0 };
            let guess = match l[0] {
                0 => 0,
                1 => a,
                2 => up,
                3 => ((a as u16 + up as u16) / 2) as u8,
                4 => {
                    let p = a as i32 + up as i32 - c as i32;
                    let (x, y, z) = ((p - a as i32).abs(), (p - up as i32).abs(), (p - c as i32).abs());
                    if x <= y && x <= z { a } else if y <= z { up } else { c }
                }
                _ => return damaged(cx, "PNG"),
            };
            now[k] = l[k + 1].wrapping_add(guess);
        }
        for k in 0..wide * inner {
            let v = match depth { 16 => now[2 * k], 8 => now[k], d => now[k * d / 8] >> (8 - d - k * d % 8) & ((1 << d) - 1) };
            if kind == 3 {
                let Some(c) = colours.get(3 * v as usize..3 * v as usize + 3) else { return damaged(cx, "PNG") };
                p.data.extend(c);
            } else {
                p.data.push(if depth < 8 { v * (255 / ((1u16 << depth) - 1) as u8) } else { v });
            }
        }
        std::mem::swap(&mut last, &mut now);
    }
    Ok(p)
}
fn bmp(cx: &Cx, b: &[u8]) -> R<Picture> {
    let (from, head, wide, high, bits) = (small(b, 10), small(b, 14), small(b, 18), small(b, 22), small(b, 28) & 0xffff);
    if b.len() < 54 || &b[..2] != b"BM" || head < 40 || wide <= 0 || high == 0 {
        return damaged(cx, "BMP");
    }
    if !matches!(bits, 24 | 32) || !matches!(small(b, 30), 0 | 3) || small(b, 30) == 3 && bits != 32 {
        return cx.refuse(No::Unsupported, "Of BMP files only those with 24 or 32 bits for each point can be read here");
    }
    let (w, h, step) = (wide as usize, high.unsigned_abs() as usize, bits as usize / 8);
    if (w as u64).saturating_mul(h as u64) > MOST as u64 / 4 {
        return cx.refuse(No::Unsupported, "This picture is too large to be read here");
    }
    let row = (w * step).div_ceil(4) * 4;
    let Some(body) = usize::try_from(from).ok().and_then(|f| b.get(f..)?.get(..row * h)) else { return damaged(cx, "BMP") };
    cx.spend(20 * body.len() as u64)?;
    let mut data = Vec::with_capacity(w * h * 3);
    for k in 0..h {
        // The lowest row comes first, unless the height is negative
        let l = &body[if high > 0 { h - 1 - k } else { k } * row..];
        (0..w).for_each(|x| data.extend([l[x * step + 2], l[x * step + 1], l[x * step]]));
    }
    Ok(Picture { wide: w, high: h, channels: 3, bits: 8, data })
}
pub fn read(cx: &mut Cx, f: &str, b: &[u8], part: &str) -> R {
    if !matches!(part, "" | "Data" | "ImageSize") {
        return cx.refuse(No::Unsupported, say!("There is no part {part} of {f} here. There are Data and ImageSize", part, f));
    }
    let p = if f == "PNG" { png(cx, b, part == "Data")? } else { bmp(cx, b)? };
    let n = |n: usize| Expr::from(n as i64);
    Ok(Out::Done(match part {
        "Data" => {
            let shape = if p.channels == 1 { vec![p.high as i64, p.wide as i64] } else { vec![p.high as i64, p.wide as i64, p.channels as i64] };
            Expr::call("NumericArray", vec![Expr::bytes(p.data), Expr::str("U8"), Expr::ints(shape)])
        }
        "ImageSize" => Expr::ints(vec![p.wide as i64, p.high as i64]),
        _ => {
            let rule = |k: &str, v: Expr| Expr::call("Rule", vec![Expr::str(k), v]);
            Expr::list(vec![rule("format", Expr::str(f)), rule("width", n(p.wide)), rule("height", n(p.high)), rule("colours", Expr::str(["grey", "grey and transparency", "red, green, blue", "red, green, blue and transparency"][p.channels - 1])), rule("bits for each", n(p.bits))])
        }
    }))
}
/// Rows of grey values, or of points with three or four values: whole numbers up to 255, or fractions from 0 to 1.
pub fn write(cx: &mut Cx, f: &str, e: &Expr) -> R<Vec<u8>> {
    let want = "A picture is made of equal rows of numbers from 0 to 255 or from 0 to 1, or of points with three such numbers. A chart or a drawing becomes an SVG file; on the page of a graph the button Save image makes a PNG of it";
    let e = if e.is_list() { cx.value(&Expr::call("NumericArray", vec![e.clone()]))? } else { e.clone() };
    let Some([v, _, s]) = e.args_of("NumericArray") else { return cx.refuse(No::Input, want) };
    let shape: Vec<usize> = (0..s.len()).filter_map(|k| s.at(k)?.as_i64()).filter_map(|n| usize::try_from(n).ok()).collect();
    let (high, wide, channels) = match shape[..] { [h, w] => (h, w, 1), [h, w, c @ (3 | 4)] => (h, w, c), _ => return cx.refuse(No::Input, want) };
    if high * wide == 0 || high * wide * channels > MOST {
        return cx.refuse(No::Input, want);
    }
    cx.spend(300 * (high * wide * channels) as u64)?;
    let _room = cx.room(2 * (high * wide * channels) as u64)?;
    let data: Vec<u8> = match v.as_packed().map(|p| p.data()) {
        Some(Data::U8(v)) => v.clone(),
        _ => {
            let v: Vec<f64> = (0..v.len()).map(|k| v.at(k).and_then(|x| x.as_real().or_else(|| x.as_i64().map(|n| n as f64))).unwrap_or(f64::NAN)).collect();
            let top = v.iter().copied().fold(0.0, f64::max);
            if !v.iter().all(|x| (0.0..=255.0).contains(x)) || top > 1.0 && v.iter().any(|x| x.fract() != 0.0) {
                return cx.refuse(No::Input, want);
            }
            let by = if top > 1.0 { 1.0 } else { 255.0 };
            cx.note(if top > 1.0 { say!("The numbers go from 0, black, to 255, white") } else { say!("The numbers go from 0, black, to 1, white") });
            v.iter().map(|x| (x * by).round() as u8).collect()
        }
    };
    if f == "BMP" {
        if channels == 4 {
            return cx.refuse(No::Input, "A BMP file has no transparency here. Take PNG, or three numbers for each point");
        }
        let row = (wide * 3).div_ceil(4) * 4;
        let mut b = b"BM".to_vec();
        for n in [54 + row * high, 0, 54, 40, wide, high, 1 | 24 << 16, 0, row * high, 2835, 2835, 0, 0] {
            b.extend((n as u32).to_le_bytes());
        }
        for l in data.chunks_exact(wide * channels).rev() {
            let from = b.len();
            l.chunks_exact(channels).for_each(|p| b.extend(if channels == 1 { [p[0]; 3] } else { [p[2], p[1], p[0]] }));
            b.resize(from + row, 0);
        }
        return Ok(b);
    }
    let raw: Vec<u8> = data.chunks_exact(wide * channels).flat_map(|l| std::iter::once(0).chain(l.iter().copied())).collect();
    let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut piece = |name: &[u8], body: &[u8]| {
        b.extend((body.len() as u32).to_be_bytes());
        let from = b.len();
        b.extend(name);
        b.extend(body);
        let c = crc32(&b[from..]);
        b.extend(c.to_be_bytes());
    };
    piece(b"IHDR", &[&(wide as u32).to_be_bytes()[..], &(high as u32).to_be_bytes(), &[8, match channels { 1 => 0, 3 => 2, _ => 6 }, 0, 0, 0]].concat());
    piece(b"IDAT", &zlib(&raw));
    piece(b"IEND", &[]);
    Ok(b)
}
