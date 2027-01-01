//! Pictures made of points: `Image[NumericArray[numbers, "U8", {rows, columns, 3}]]`, rows from above, each number from 0 to
//! 255. Without a third size every point has one number, a grey; three are red, green and blue; with a fourth, how solid the
//! point is. A picture made from numbers between 0 and 1 that no byte can hold, such as 1/4, keeps them: its type is "F64".
//! `Pixels` rounds them to bytes, `fine` has them as they are. Whoever makes or takes such a picture uses this form; drawing one and writing it as PNG are here once for all.
use crate::{draw::Picture, flate, say, Cx, No, Out, R};
use quod_expr::{Data, Expr};
use std::borrow::Cow;

pub struct Pixels<'a> {
    pub wide: usize,
    pub high: usize,
    /// 1, 3 or 4.
    pub channels: usize,
    pub data: Cow<'a, [u8]>,
}
/// Of one picture so many numbers at most.
pub const MOST: usize = 64 << 20;
/// A picture on a page has so many points at most; a larger one is shown smaller.
const SHOWN: usize = 1_000_000;

impl<'a> Pixels<'a> {
    pub fn new(wide: usize, high: usize, channels: usize, data: Vec<u8>) -> Pixels<'static> {
        debug_assert_eq!(wide * high * channels, data.len());
        Pixels { wide, high, channels, data: data.into() }
    }
    pub fn of(e: &'a Expr) -> Option<Pixels<'a>> {
        let [a] = e.args_of("Image")? else { return None };
        let [v, t, s] = a.args_of("NumericArray")? else { return None };
        let size = |k: usize| s.at(k)?.as_i64().and_then(|n| usize::try_from(n).ok()).filter(|n| *n > 0);
        let (high, wide) = (size(0)?, size(1)?);
        let channels = match s.len() { 2 => 1, 3 => size(2).filter(|c| matches!(c, 3 | 4))?, _ => return None };
        let data: Cow<[u8]> = match v.as_packed()?.data() {
            Data::U8(v) => Cow::Borrowed(v),
            // As it is typed
            Data::I64(v) => v.iter().map(|x| u8::try_from(*x).ok()).collect::<Option<Vec<u8>>>()?.into(),
            Data::F64(v) if t.as_str() == Some("F64") && v.iter().all(|x| (0.0..=1.0).contains(x)) => v.iter().map(|x| (x * 255.0).round() as u8).collect::<Vec<u8>>().into(),
            _ => return None,
        };
        (matches!(t.as_str(), Some("U8" | "F64")) && wide.checked_mul(high)?.checked_mul(channels)? == data.len()).then_some(Pixels { wide, high, channels, data })
    }
    /// The numbers from 0 to 1 of a picture that keeps more than bytes.
    pub fn fine(e: &'a Expr) -> Option<&'a [f64]> {
        Pixels::of(e)?;
        match e.args()[0].args()[0].as_packed()?.data() { Data::F64(v) => Some(v), _ => None }
    }
    /// A picture of numbers from 0 to 1. Those that bytes can hold are kept as bytes.
    pub fn from_shares(wide: usize, high: usize, channels: usize, v: Vec<f64>) -> Expr {
        debug_assert_eq!(wide * high * channels, v.len());
        if v.iter().all(|x| (x * 255.0 - (x * 255.0).round()).abs() < 1e-9) { return Pixels::new(wide, high, channels, v.iter().map(|x| (x * 255.0).round() as u8).collect()).expr() }
        let mut size = vec![high as i64, wide as i64];
        if channels > 1 { size.push(channels as i64) }
        let v = v.into_iter().map(|x| x.clamp(0.0, 1.0)).collect();
        Expr::call("Image", vec![Expr::call("NumericArray", vec![Expr::packed(vec![wide * high * channels], Data::F64(v)), Expr::str("F64"), Expr::ints(size)])])
    }
    pub fn expr(self) -> Expr {
        let mut size = vec![self.high as i64, self.wide as i64];
        if self.channels > 1 { size.push(self.channels as i64) }
        Expr::call("Image", vec![Expr::call("NumericArray", vec![Expr::bytes(self.data.into_owned()), Expr::str("U8"), Expr::ints(size)])])
    }
    /// The same picture with red, green and blue for every point.
    pub fn coloured(self) -> Pixels<'a> {
        if self.channels > 1 { self } else { Pixels::new(self.wide, self.high, 3, self.data.iter().flat_map(|g| [*g; 3]).collect()) }
    }
    /// And with a fourth number that says how solid it is.
    pub fn solid(self) -> Pixels<'a> {
        let p = self.coloured();
        if p.channels == 4 { p } else { Pixels::new(p.wide, p.high, 4, p.data.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect()) }
    }
    pub fn at(&self, x: usize, y: usize) -> &[u8] {
        let k = (y * self.wide + x) * self.channels;
        &self.data[k..k + self.channels]
    }
    /// As a file. In each row the points are written as differences to the left or to the row above, whichever is smaller.
    pub fn png(&self) -> Vec<u8> {
        let (c, row) = (self.channels, self.wide * self.channels);
        let mut raw = Vec::with_capacity((row + 1) * self.high);
        let mut last = vec![0u8; row];
        let mut tries = [vec![0u8; row], vec![0u8; row], vec![0u8; row]];
        for l in self.data.chunks_exact(row) {
            for k in 0..row {
                tries[0][k] = l[k];
                tries[1][k] = l[k].wrapping_sub(if k >= c { l[k - c] } else { 0 });
                tries[2][k] = l[k].wrapping_sub(last[k]);
            }
            let small = |t: &Vec<u8>| t.iter().map(|x| (*x as i8).unsigned_abs() as u64).sum::<u64>();
            let best = (0..3).min_by_key(|k| small(&tries[*k])).unwrap_or(0);
            raw.push(best as u8);
            raw.extend_from_slice(&tries[best]);
            last.copy_from_slice(l);
        }
        let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
        let kind = match c { 1 => 0, 3 => 2, _ => 6 };
        let head = [&(self.wide as u32).to_be_bytes()[..], &(self.high as u32).to_be_bytes(), &[8, kind, 0, 0, 0]].concat();
        for (name, body) in [(b"IHDR", head), (b"IDAT", flate::zlib(&raw)), (b"IEND", vec![])] {
            b.extend((body.len() as u32).to_be_bytes());
            let from = b.len();
            b.extend(name);
            b.extend(body);
            b.extend(flate::crc32(&b[from..]).to_be_bytes());
        }
        b
    }
    /// Every `n`-th part of the width and the height, each new point the mean of those that it stands for.
    pub fn smaller(&self, n: usize) -> Pixels<'static> {
        let (w, h, c) = (self.wide.div_ceil(n), self.high.div_ceil(n), self.channels);
        let mut data = Vec::with_capacity(w * h * c);
        for y in 0..h {
            for x in 0..w {
                let mut sum = [0u32; 4];
                let mut many = 0;
                for v in y * n..((y + 1) * n).min(self.high) {
                    for u in x * n..((x + 1) * n).min(self.wide) {
                        self.at(u, v).iter().zip(&mut sum).for_each(|(p, s)| *s += *p as u32);
                        many += 1;
                    }
                }
                data.extend(sum[..c].iter().map(|s| ((s + many / 2) / many) as u8));
            }
        }
        Pixels::new(w, h, c, data)
    }
}
pub fn is(e: &Expr) -> bool {
    Pixels::of(e).is_some()
}
pub fn short(e: &Expr) -> String {
    Pixels::of(e).map_or(String::new(), |p| format!("a picture of {} by {} points", p.wide, p.high))
}
/// The picture for a page, with its file inside. `None` for everything that is no picture.
pub fn drawing(e: &Expr) -> Option<Expr> {
    let p = Pixels::of(e)?;
    let n = (1..).find(|n| p.wide.div_ceil(*n).saturating_mul(p.high.div_ceil(*n)) <= SHOWN)?;
    let file = if n > 1 { p.smaller(n).png() } else { p.png() };
    let (w, h) = (p.wide as f64, p.high as f64);
    // A high and narrow one does not take the whole page
    let side = (h - w).max(0.0) / 2.0;
    let shape = Expr::list(vec![Expr::str("image"), Expr::list([[0.0, 0.0], [w, h]].map(|p| Expr::list(p.map(Expr::real).to_vec())).to_vec()), Expr::str(crate::pixels::base64(&file))]);
    let d = Picture::new([-side, w + side], [0.0, h]);
    let d = if n > 1 { d.say(say!("A picture of {w} by {h} points, shown at 1/{n} of its size", w = p.wide, h = p.high, n)) } else { d.say(say!("A picture of {w} by {h} points", w = p.wide, h = p.high)) };
    Some(d.with(shape).done())
}
pub fn base64(b: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let v = c.iter().fold(0u32, |v, x| v << 8 | *x as u32) << (8 * (3 - c.len()));
        (0..4).for_each(|k| out.push(if k <= c.len() { SIGNS[(v >> (18 - 6 * k) & 63) as usize] as char } else { '=' }));
    }
    out
}
/// `Image[data]`: rows of numbers, from 0 to 255 or from 0 to 1, or of points with three or four such numbers; an array of them.
/// `Image[data, "Byte"]` and `Image[data, "Real"]` say which of the two.
pub fn make(cx: &mut Cx, a: &[Expr]) -> R {
    const WANT: &str = "A picture is made of equal rows of numbers from 0 to 255 or from 0 to 1, or of points with three such numbers, red, green and blue";
    let kind = match a.get(1) {
        None => None,
        Some(e) if e.is_sym("Automatic") => None,
        Some(e) => match e.as_str() { Some("Byte") => Some(1.0), Some("Real" | "Real32" | "Real64" | "Bit") => Some(255.0), _ => return cx.refuse(No::Input, "The numbers of a picture are \"Byte\", from 0 to 255, or \"Real\", from 0 to 1, or \"Bit\", 0 and 1") },
    };
    let e = Expr::call("Image", a[..1].to_vec());
    let bytes = a[0].args_of("NumericArray").and_then(|n| n.first()?.as_packed()).is_some_and(|p| matches!(p.data(), Data::U8(_)));
    if bytes && kind.is_none_or(|k| k == 1.0) && is(&e) { return Ok(if a.len() == 1 { Out::Same } else { Out::Done(e) }) }
    if Pixels::of(&a[0]).is_some() { return Ok(Out::Done(a[0].clone())) }
    let e = if a[0].is_list() { cx.value(&Expr::call("NumericArray", vec![a[0].clone()]))? } else { a[0].clone() };
    let Some([v, _, s]) = e.args_of("NumericArray") else { return cx.refuse(No::Input, WANT) };
    let size: Vec<usize> = (0..s.len()).filter_map(|k| s.at(k)?.as_i64()).filter_map(|n| usize::try_from(n).ok()).collect();
    let (high, wide, channels) = match size[..] { [h, w] => (h, w, 1), [h, w, c @ (1 | 3 | 4)] => (h, w, c), _ => return cx.refuse(No::Input, WANT) };
    if v.is_empty() || v.len() > MOST { return cx.refuse(No::Input, WANT) }
    cx.spend(30 * v.len() as u64)?;
    let _room = cx.room(17 * v.len() as u64)?;
    let v: Vec<f64> = match v.as_packed().map(|p| p.data()) {
        Some(Data::F64(v)) => v.clone(),
        Some(Data::F32(v)) => v.iter().map(|x| *x as f64).collect(),
        Some(Data::I64(v)) => v.iter().map(|x| *x as f64).collect(),
        Some(Data::U8(v)) => v.iter().map(|x| *x as f64).collect(),
        _ => return cx.refuse(No::Input, WANT),
    };
    let top = v.iter().copied().fold(0.0, f64::max);
    let by = kind.unwrap_or(if top > 1.0 { 1.0 } else { 255.0 });
    if !v.iter().all(|x| (0.0..=255.0 / by).contains(x)) || by == 1.0 && v.iter().any(|x| x.fract() != 0.0) { return cx.refuse(No::Input, WANT) }
    if kind.is_none() { cx.note(if top > 1.0 { say!("The numbers go from 0, black, to 255, white") } else { say!("The numbers go from 0, black, to 1, white") }) }
    Ok(Out::Done(if by == 1.0 { Pixels::new(wide, high, channels, v.iter().map(|x| *x as u8).collect()).expr() } else { Pixels::from_shares(wide, high, channels, v) }))
}
