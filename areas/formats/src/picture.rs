//! Files with pictures: PNG (W3C PNG Specification, second edition) and BMP. They become an `Image`, made of points.
use crate::bytes::unzlib;
use quod_area::{flate::crc32, pixels::{self, Pixels, MOST}, say, Cx, No, Out, R};
use quod_expr::Expr;

struct Picture {
    wide: usize,
    high: usize,
    channels: usize,
    bits: usize,
    /// Rows from above, one byte for each channel; of 16 bits the upper half. Empty if only the size was wanted.
    data: Vec<u8>,
}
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
    let (mut at, mut packed, mut colours, mut clear, mut ended) = (33, vec![], vec![], None, false);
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
            // How solid each colour of the palette is, or the one colour that means nothing
            b"tRNS" => clear = Some(body.to_vec()),
            b"IEND" => ended = true,
            // A small first letter says that the picture can be read without this piece
            [c, ..] if c.is_ascii_uppercase() => return damaged(cx, "PNG"),
            _ => {}
        }
        at += 12 + n;
    }
    if !full {
        p.channels = if kind == 3 { 3 } else { inner };
        cx.spend(b.len() as u64)?;
        if !b.windows(8).any(|w| w == b"\0\0\0\0IEND") {
            cx.note("The end of this PNG is missing: it is not complete, and this is the size that it was meant to have");
        }
        return Ok(p);
    }
    // In seven passes every pass is a small picture of points with equal distances: first column and row, steps
    const PASSES: [(usize, usize, usize, usize); 7] = [(0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2)];
    let passes = if laced == 1 { &PASSES[..] } else { &[(0, 0, 1, 1)] };
    let part = |s: &(usize, usize, usize, usize)| (wide.saturating_sub(s.0).div_ceil(s.2), high.saturating_sub(s.1).div_ceil(s.3));
    let row = |w: usize| (w * inner * depth).div_ceil(8);
    let size = passes.iter().map(part).filter(|p| p.0 > 0).map(|(w, h)| (row(w) + 1) * h).sum();
    let raw = unzlib(cx, &packed, Some(size))?;
    if !ended || raw.len() != size {
        return damaged(cx, "PNG");
    }
    let colour = if matches!(kind, 3 | 4) { 3 } else { inner };
    p.channels = if kind == 4 || clear.is_some() { 4 } else { colour };
    cx.spend(20 * size as u64)?;
    let _room = cx.room((wide * high * p.channels) as u64)?;
    p.data = vec![0; wide * high * p.channels];
    let step = (inner * depth).div_ceil(8);
    let mut rest = &raw[..];
    for (s, (w, h)) in passes.iter().map(|s| (s, part(s))).filter(|p| p.1.0 > 0) {
        let row = row(w);
        let (mut last, mut now) = (vec![0u8; row], vec![0u8; row]);
        for y in 0..h {
            let (l, more) = rest.split_at(row + 1);
            rest = more;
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
            for x in 0..w {
                let to = ((s.1 + y * s.3) * wide + s.0 + x * s.2) * p.channels;
                let to = &mut p.data[to..to + p.channels];
                let value = |j: usize| -> u16 {
                    let k = x * inner + j;
                    match depth { 16 => (now[2 * k] as u16) << 8 | now[2 * k + 1] as u16, 8 => now[k] as u16, d => (now[k * d / 8] >> (8 - d - k * d % 8)) as u16 & ((1 << d) - 1) }
                };
                let byte = |v: u16| match depth { 16 => (v >> 8) as u8, 8 => v as u8, d => v as u8 * (255 / ((1u16 << d) - 1) as u8) };
                if kind == 3 {
                    let v = value(0) as usize;
                    let Some(c) = colours.get(3 * v..3 * v + 3) else { return damaged(cx, "PNG") };
                    to[..3].copy_from_slice(c);
                    if let Some(t) = &clear { to[3] = t.get(v).copied().unwrap_or(255) }
                    continue;
                }
                let grey = inner < 3;
                for (j, t) in to.iter_mut().enumerate().take(colour) { *t = byte(value(if grey { 0 } else { j })) }
                if let Some(t) = &clear {
                    let none = (0..inner).all(|j| t.get(2 * j..2 * j + 2).is_some_and(|b| u16::from_be_bytes([b[0], b[1]]) == value(j)));
                    if grey { to[..3].fill(byte(value(0))) }
                    to[3] = if none { 0 } else { 255 };
                } else if kind == 4 {
                    to[3] = byte(value(1));
                }
            }
            std::mem::swap(&mut last, &mut now);
        }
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
    if !matches!(part, "" | "Data" | "ImageSize" | "Summary") {
        return cx.refuse(No::Unsupported, say!("There is no part {part} of {f} here. There are Data, ImageSize and Summary", part, f));
    }
    let full = matches!(part, "" | "Data");
    let p = if f == "PNG" { png(cx, b, full)? } else { bmp(cx, b)? };
    let n = |n: usize| Expr::from(n as i64);
    Ok(Out::Done(match part {
        "" => {
            if p.bits == 16 { cx.note("This file has 16 bits for each colour. The picture here keeps the upper 8, as a screen shows them") }
            Pixels::new(p.wide, p.high, p.channels, p.data).expr()
        }
        "Data" => Pixels::new(p.wide, p.high, p.channels, p.data).expr().args()[0].clone(),
        "ImageSize" => Expr::ints(vec![p.wide as i64, p.high as i64]),
        _ => {
            let rule = |k: &str, v: Expr| Expr::call("Rule", vec![Expr::str(k), v]);
            Expr::list(vec![rule("format", Expr::str(f)), rule("width", n(p.wide)), rule("height", n(p.high)), rule("colours", Expr::str(["grey", "grey and transparency", "red, green, blue", "red, green, blue and transparency"][p.channels - 1])), rule("bits for each", n(p.bits))])
        }
    }))
}
/// An `Image`, or numbers that can become one.
pub fn write(cx: &mut Cx, f: &str, e: &Expr) -> R<Vec<u8>> {
    let v = if pixels::is(e) { e.clone() } else { cx.value(&Expr::call("Image", vec![e.clone()]))? };
    let Some(p) = Pixels::of(&v) else { return cx.refuse(No::Input, "A picture is made of equal rows of numbers from 0 to 255 or from 0 to 1, or of points with three such numbers. A chart or a drawing becomes an SVG file; on the page of a graph the button Save image makes a PNG of it") };
    cx.spend(300 * p.data.len() as u64)?;
    let _room = cx.room(2 * p.data.len() as u64)?;
    if f == "PNG" { return Ok(p.png()) }
    if p.channels == 4 {
        return cx.refuse(No::Input, "A BMP file has no transparency here. Take PNG, or three numbers for each point");
    }
    let row = (p.wide * 3).div_ceil(4) * 4;
    let mut b = b"BM".to_vec();
    for n in [54 + row * p.high, 0, 54, 40, p.wide, p.high, 1 | 24 << 16, 0, row * p.high, 2835, 2835, 0, 0] {
        b.extend((n as u32).to_le_bytes());
    }
    for l in p.data.chunks_exact(p.wide * p.channels).rev() {
        let from = b.len();
        l.chunks_exact(p.channels).for_each(|c| b.extend(if p.channels == 1 { [c[0]; 3] } else { [c[2], c[1], c[0]] }));
        b.resize(from + row, 0);
    }
    Ok(b)
}
