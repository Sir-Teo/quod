//! Opening a picture, its size and its numbers, and everything that moves points without mixing their colours: cutting,
//! turning by a right angle, mirroring, putting pictures together. Resizing and turning by other angles are here too.
use crate::{pic, read, work::colour};
use quod_area::{draw::num, pixels::{Pixels, MOST}, say, Cx, No, Out, R};
use quod_expr::{Data, Expr};

pub fn done(p: Pixels) -> R {
    Ok(Out::Done(p.expr()))
}
/// Work for a picture of this size, and room for so many bytes at each of its points.
pub fn asked(cx: &Cx, wide: usize, high: usize, bytes: usize) -> R<quod_area::Room> {
    let n = (wide as u64).saturating_mul(high as u64);
    if n > MOST as u64 / 3 { return cx.refuse(No::Unsupported, say!("A picture of {w} by {h} points is larger than what is made here: 22 million points with colours", w = wide, h = high)) }
    cx.spend(9 * n)?;
    cx.room(n * bytes as u64)
}
pub fn open(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    if t == read::EXAMPLE { return Ok(Out::Eval(Expr::call("ExampleImage", vec![]))) }
    let import = |n: &str| Ok(Out::Eval(Expr::call("Import", vec![Expr::str(n)])));
    if t != read::THIS && t.contains(['/', '\\']) { return import(t) }
    let all: Vec<String> = cx.list("")?.into_iter().filter(|x| !x.folder && read::ending(&x.name)).map(|x| x.name).collect();
    if t != read::THIS {
        // The page turns photo.jpg into photo.jpg.png, because the browser can read it and this program cannot
        let made = format!("{t}.png");
        return import(if !all.iter().any(|n| n == t) && all.contains(&made) { &made } else { t });
    }
    match &all[..] {
        [] => cx.refuse(No::Input, "There is no picture here yet. Drop one on this page, paste it, or choose it with Open a file: it stays on this device. At the terminal give the name of a file, such as photo.png. To try it out, say: the example picture"),
        [one] => import(one),
        _ => cx.refuse(No::Input, say!("There are {n} pictures here, so say which one by its name: {names}", n = all.len(), names = all.iter().take(8).cloned().collect::<Vec<_>>().join(", "))),
    }
}
/// A picture that is made here, so that everybody can try things out: sky with a sun, hills, a house and a ball.
pub fn example(cx: &mut Cx, _: &[Expr]) -> R {
    let (w, h) = (320usize, 200usize);
    cx.spend(2_000_000)?;
    let mut data = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as i64, y as i64);
            let disc = |a: i64, b: i64, r: i64| (u - a).pow(2) + (v - b).pow(2) <= r * r;
            // Two hills as parabolas, in whole numbers, so that every machine makes the same picture
            let hill = 120 + (u - 90).pow(2) / 220;
            let far = 105 + (u - 250).pow(2) / 160;
            data.extend(if disc(262, 160, 22) { [214, 48, 40] }
                else if (120..=190).contains(&u) && (110..=165).contains(&v) {
                    if (145..=163).contains(&u) && v >= 132 { [92, 58, 32] } else if (128..=138).contains(&u) && (120..=130).contains(&v) || (172..=182).contains(&u) && (120..=130).contains(&v) { [250, 240, 150] } else { [232, 220, 200] }
                }
                else if (75..110).contains(&v) && (u - 155).abs() * 35 <= (v - 75) * 42 { [150, 60, 45] }
                else if v >= hill { [(60 + v / 5) as u8, 140, 60] }
                else if v >= far { [110, 160, (100 + v / 6) as u8] }
                else if disc(50, 42, 20) { [255, 214, 60] }
                else { [(110 + v / 2) as u8, (170 + v / 3) as u8, 235] });
        }
    }
    done(Pixels::new(w, h, 3, data))
}
// ---------- size and numbers ----------
fn ratio(mut a: usize, mut b: usize) -> String {
    let (x, y) = (a, b);
    while b > 0 { (a, b) = (b, a % b) }
    let (p, q) = (x / a, y / a);
    if p.max(q) <= 30 { format!("{p}:{q}") } else if x >= y { format!("about {:.2}:1", x as f64 / y as f64) } else { format!("about 1:{:.2}", y as f64 / x as f64) }
}
pub fn dimensions(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let mega = (p.wide * p.high) as f64 / 1e6;
    if mega >= 0.1 { cx.note(say!("{w} points wide and {h} high, which are {m} megapixels", w = p.wide, h = p.high, m = format!("{}", (mega * 100.0).round() / 100.0))) } else { cx.note(say!("{w} points wide and {h} high", w = p.wide, h = p.high)) }
    Ok(Out::Done(Expr::ints(vec![p.wide as i64, p.high as i64])))
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let rule = |k: &str, v: Expr| Expr::call("Rule", vec![Expr::str(k), v]);
    let n = |n: usize| Expr::from(n as i64);
    Ok(Out::Done(Expr::list(vec![
        rule("points wide", n(p.wide)), rule("points high", n(p.high)), rule("points", n(p.wide * p.high)), rule("shape", Expr::str(ratio(p.wide, p.high))),
        rule("numbers for each point", Expr::str(match p.channels { 1 => "1, a grey", 3 => "3, red, green and blue", _ => "4, red, green, blue and how solid" })), rule("bytes without compression", n(p.data.len())),
    ])))
}
pub fn channels(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::from(pic(cx, &a[0])?.channels as i64)))
}
/// Rows of numbers from 0 to 1 as fractions, or the bytes as they are.
pub const NUMBERS: &[&str] = &["Real", "Real64", "Real32", "Byte", "Bit"];
pub fn data(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let mut size = vec![p.high, p.wide];
    if p.channels > 1 { size.push(p.channels) }
    let _room = asked(cx, p.wide, p.high, 8 * p.channels)?;
    let kind = a[1].as_str().unwrap_or("");
    if kind == "Byte" {
        if Pixels::fine(&a[0]).is_some() { cx.note("The numbers of this picture lie between bytes and are rounded to the nearest one") }
        let e = Pixels::new(p.wide, p.high, p.channels, p.data.into_owned()).expr();
        return Ok(Out::Done(e.args()[0].clone()));
    }
    let v: Vec<f64> = match Pixels::fine(&a[0]) { Some(v) => v.to_vec(), None => p.data.iter().map(|x| *x as f64 / 255.0).collect() };
    if kind != "Bit" { return Ok(Out::Done(Expr::packed(size, Data::F64(v)))) }
    if v.iter().any(|x| *x != 0.0 && *x != 1.0) { return cx.refuse(No::Input, "\"Bit\" is for pictures with only 0 and 1, black and white. Binarize[picture] makes such a one") }
    Ok(Out::Done(Expr::packed(size, Data::I64(v.iter().map(|x| *x as i64).collect()))))
}
/// Counted from the left and from the top, beginning with 1.
fn inside(cx: &Cx, p: &Pixels, e: &Expr) -> R<(usize, usize)> {
    let v = |k: usize| e.at(k).and_then(|x| x.as_i64()).unwrap_or(0);
    let (x, y) = (v(0), v(1));
    if x < 1 || y < 1 || x > p.wide as i64 || y > p.high as i64 { return cx.refuse(No::Input, say!("There is no point {x}, {y} in this picture. It is {w} wide and {h} high, and its first point is 1, 1 at the top left", x, y, w = p.wide, h = p.high)) }
    Ok((x as usize - 1, y as usize - 1))
}
pub fn point(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let (x, y) = inside(cx, &p, &a[1])?;
    let c = p.at(x, y);
    if c.len() == 4 && c[3] < 255 { cx.note(say!("This point is only {s} % solid", s = (c[3] as f64 / 2.55).round())) }
    cx.note("Counted from the left and from the top, the first point is 1, 1");
    Ok(Out::Done(colour(if c.len() == 1 { [c[0]; 3] } else { [c[0], c[1], c[2]] })))
}
// ---------- cutting and putting together ----------
fn cut(p: &Pixels, x: usize, y: usize, w: usize, h: usize) -> Pixels<'static> {
    let c = p.channels;
    let data = (y..y + h).flat_map(|v| p.data[(v * p.wide + x) * c..(v * p.wide + x + w) * c].iter().copied()).collect();
    Pixels::new(w, h, c, data)
}
pub fn crop(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let v = |k: usize| a[1].at(k).and_then(|x| x.as_i64()).unwrap_or(0) as usize;
    let (w, h) = (v(0), v(1));
    if w > p.wide || h > p.high { return cx.refuse(No::Input, say!("This picture is only {a} by {b} points, so {w} by {h} cannot be cut out of it", a = p.wide, b = p.high, w, h)) }
    cx.note("Cut out of the middle");
    done(cut(&p, (p.wide - w) / 2, (p.high - h) / 2, w, h))
}
pub fn square(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let n = p.wide.min(p.high);
    Ok(Out::Eval(Expr::call("ImageCrop", vec![a[0].clone(), Expr::ints(vec![n as i64, n as i64])])))
}
pub fn take(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let ((x, y), (u, v)) = (inside(cx, &p, &a[1].at(0).unwrap_or(Expr::from(0)))?, inside(cx, &p, &a[1].at(1).unwrap_or(Expr::from(0)))?);
    let (x, u, y, v) = (x.min(u), x.max(u), y.min(v), y.max(v));
    cx.note("Both corners belong to the part. They are counted from the left and from the top");
    done(cut(&p, x, y, u - x + 1, v - y + 1))
}
pub fn pad(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, n) = (pic(cx, &a[0])?, a[1].as_i64().filter(|n| (0..=10_000).contains(n)));
    let Some(n) = n else { return cx.refuse(No::Input, "A border has from 0 to 10 000 points") };
    let (n, c) = (n as usize, crate::work::rgb(cx, &a[2])?);
    let p = if p.channels == 1 && (c[0] != c[1] || c[1] != c[2]) { p.coloured() } else { p };
    let (w, h, k) = (p.wide + 2 * n, p.high + 2 * n, p.channels);
    let _room = asked(cx, w, h, k)?;
    let edge = &[c[0], c[1], c[2], 255][..k];
    let mut out = edge.repeat(w * h);
    for y in 0..p.high {
        let to = ((y + n) * w + n) * k;
        out[to..to + p.wide * k].copy_from_slice(&p.data[y * p.wide * k..(y + 1) * p.wide * k]);
    }
    done(Pixels::new(w, h, k, out))
}
/// All with the same number of channels as the one that has most.
fn alike<'a>(v: Vec<Pixels<'a>>) -> (usize, Vec<Pixels<'a>>) {
    let c = v.iter().map(|p| p.channels).max().unwrap_or(1);
    (c, v.into_iter().map(|p| match (p.channels, c) { (1, 3) => p.coloured(), (1 | 3, 4) => p.solid(), _ => p }).collect())
}
pub fn assemble(cx: &mut Cx, a: &[Expr]) -> R {
    let one = a[0].args()[0].is_list();
    let rows: Vec<&[Expr]> = if one { a[0].args().iter().map(|r| r.args()).collect() } else { vec![a[0].args()] };
    let flat = rows.iter().flat_map(|r| r.iter()).map(|e| pic(cx, e)).collect::<R<Vec<_>>>()?;
    let (c, flat) = alike(flat);
    let mut k = 0;
    let (mut w, mut h) = (None, 0);
    for r in &rows {
        let r = &flat[k..k + r.len()];
        k += r.len();
        let wide: usize = r.iter().map(|p| p.wide).sum();
        if r.iter().any(|p| p.high != r[0].high) { return cx.refuse(No::Input, "Pictures beside each other need the same height. ImageResize gives it to them") }
        if w.is_some_and(|w| w != wide) { return cx.refuse(No::Input, "Every row of pictures has to be equally wide") }
        (w, h) = (Some(wide), h + r[0].high);
    }
    let w = w.unwrap_or(0);
    let _room = asked(cx, w, h, c)?;
    let (mut out, mut k) = (Vec::with_capacity(w * h * c), 0);
    for r in &rows {
        let r = &flat[k..k + r.len()];
        k += r.len();
        for y in 0..r[0].high { r.iter().for_each(|p| out.extend_from_slice(&p.data[y * p.wide * c..(y + 1) * p.wide * c])) }
    }
    done(Pixels::new(w, h, c, out))
}
pub fn partition(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, n) = (pic(cx, &a[0])?, a[1].as_i64().unwrap_or(0));
    if n < 1 || n as usize > p.wide.min(p.high) { return cx.refuse(No::Input, say!("The tiles have at least 1 point and at most {m}, the shorter side", m = p.wide.min(p.high))) }
    let n = n as usize;
    if (p.wide / n) * (p.high / n) > 10_000 { return cx.refuse(No::Unsupported, "These are more than 10 000 tiles. Take larger ones") }
    if p.wide % n + p.high % n > 0 { cx.note("What does not fill a tile at the right and at the bottom is left out") }
    Ok(Out::Done(Expr::list((0..p.high / n).map(|y| Expr::list((0..p.wide / n).map(|x| cut(&p, x * n, y * n, n, n).expr()).collect())).collect())))
}
/// Puts a smaller picture on a larger one, its top left corner at a point.
pub fn compose(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, mut v) = alike(vec![pic(cx, &a[0])?, pic(cx, &a[1])?]);
    let (top, p) = (v.remove(1), v.remove(0));
    let (x0, y0) = inside(cx, &p, &a[2])?;
    if x0 + top.wide > p.wide || y0 + top.high > p.high { cx.note("What stands over the edge is cut off") }
    let (w, h, c) = (p.wide, p.high, p.channels);
    let mut out = p.data.into_owned();
    for y in 0..top.high.min(h - y0) {
        for x in 0..top.wide.min(w - x0) {
            let (s, k) = (top.at(x, y), ((y + y0) * w + x + x0) * c);
            if c == 4 {
                // One over the other, as every program for pictures does it
                let (u, d) = (s[3] as f64 / 255.0, out[k + 3] as f64 / 255.0);
                let all = u + d * (1.0 - u);
                for j in 0..3 { out[k + j] = if all == 0.0 { 0 } else { ((s[j] as f64 * u + out[k + j] as f64 * d * (1.0 - u)) / all).round() as u8 } }
                out[k + 3] = (all * 255.0).round() as u8;
            } else { out[k..k + c].copy_from_slice(s) }
        }
    }
    done(Pixels::new(w, h, c, out))
}
// ---------- turning ----------
pub fn reflect(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let (w, h, c) = (p.wide, p.high, p.channels);
    let side = a[1].as_str() == Some("left to right");
    cx.note(if side { "Left and right change places, as in a mirror" } else { "Top and bottom change places, as in water" });
    let out = if side { p.data.chunks_exact(w * c).flat_map(|r| r.chunks_exact(c).rev().flatten().copied()).collect() } else { p.data.chunks_exact(w * c).rev().flatten().copied().collect() };
    done(Pixels::new(w, h, c, out))
}
pub fn transpose(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let out = (0..p.wide).flat_map(|x| (0..p.high).map(move |y| (x, y))).flat_map(|(x, y)| p.at(x, y).iter().copied()).collect();
    done(Pixels::new(p.high, p.wide, p.channels, out))
}
fn quarter(p: &Pixels, times: i64) -> Pixels<'static> {
    let (w, h, c) = (p.wide, p.high, p.channels);
    let (nw, nh) = if times % 2 == 0 { (w, h) } else { (h, w) };
    let mut out = Vec::with_capacity(p.data.len());
    for y in 0..nh {
        for x in 0..nw {
            out.extend_from_slice(match times { 0 => p.at(x, y), 1 => p.at(w - 1 - y, x), 2 => p.at(w - 1 - x, h - 1 - y), _ => p.at(y, h - 1 - x) });
        }
    }
    Pixels::new(nw, nh, c, out)
}
pub fn rotate(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let d = read::degrees(&a[1]).unwrap_or(0.0).rem_euclid(360.0);
    if d % 90.0 == 0.0 { return done(quarter(&p, (d / 90.0) as i64)) }
    let (s, c) = d.to_radians().sin_cos();
    let (w, h, k) = (p.wide as f64, p.high as f64, p.channels);
    let (nw, nh) = ((w * c.abs() + h * s.abs() - 1e-9).ceil(), (w * s.abs() + h * c.abs() - 1e-9).ceil());
    cx.spend(60 * (nw * nh) as u64)?;
    let _room = asked(cx, nw as usize, nh as usize, k)?;
    cx.note(if k == 4 { "The corners that become free let everything through" } else { "The corners that become free are white. Between points the four nearest are mixed" });
    let mut out = Vec::with_capacity(nw as usize * nh as usize * k);
    let edge = [255, 255, 255, 0];
    for y in 0..nh as usize {
        for x in 0..nw as usize {
            let (u, v) = (x as f64 + 0.5 - nw / 2.0, y as f64 + 0.5 - nh / 2.0);
            let (sx, sy) = (u * c - v * s + w / 2.0 - 0.5, u * s + v * c + h / 2.0 - 0.5);
            let (fx, fy) = (sx.floor(), sy.floor());
            let (tx, ty) = (sx - fx, sy - fy);
            for j in 0..k {
                let at = |i: f64, l: f64| if i < 0.0 || l < 0.0 || i >= w || l >= h { edge[j] as f64 } else { p.at(i as usize, l as usize)[j] as f64 };
                let z = (at(fx, fy) * (1.0 - tx) + at(fx + 1.0, fy) * tx) * (1.0 - ty) + (at(fx, fy + 1.0) * (1.0 - tx) + at(fx + 1.0, fy + 1.0) * tx) * ty;
                out.push((z + 0.5) as u8);
            }
        }
    }
    done(Pixels::new(nw as usize, nh as usize, k, out))
}
// ---------- resizing ----------
/// For every new place the first old one that counts and the weights of those from there on. Smaller pictures take the mean
/// over what falls together, larger ones a straight line between two points.
fn weights(from: usize, to: usize) -> Vec<(usize, Vec<f64>)> {
    let scale = from as f64 / to as f64;
    let reach = scale.max(1.0);
    (0..to).map(|k| {
        let mid = (k as f64 + 0.5) * scale;
        let (lo, hi) = (((mid - reach + 0.5).floor().max(0.0)) as usize, ((mid + reach + 0.5).floor() as usize).min(from));
        let mut w: Vec<f64> = (lo..hi).map(|j| (1.0 - (j as f64 + 0.5 - mid).abs() / reach).max(0.0)).collect();
        let sum: f64 = w.iter().sum();
        w.iter_mut().for_each(|x| *x /= sum);
        (lo, w)
    }).collect()
}
pub fn resize(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let (w, h, c) = (p.wide, p.high, p.channels);
    let part = |k: usize| a[1].at(k).and_then(|x| x.as_i64()).map(|n| n as f64);
    let ratio = h as f64 / w as f64;
    let (nw, nh) = if a[1].is_list() {
        match (part(0), part(1)) { (Some(x), Some(y)) => (x, y), (Some(x), None) => (x, x * ratio), (None, Some(y)) => (y / ratio, y), _ => (1.0, 1.0) }
    } else {
        // 1/2 and 2 are shares; nobody wants a picture 80 times as wide, but one of 80 points
        let s = num(&a[1]).unwrap_or(1.0);
        if s > 10.0 && a[1].as_i64().is_some() { cx.note(say!("{n} is taken as the new width in points", n = s as i64)); (s, s * ratio) } else { (w as f64 * s, h as f64 * s) }
    };
    let (nw, nh) = (nw.round().max(1.0), nh.round().max(1.0));
    if nw * nh * c as f64 > MOST as f64 { return cx.refuse(No::Unsupported, say!("A picture of {w} by {h} points is larger than what is made here: 22 million points with colours", w = nw as i64, h = nh as i64)) }
    let (nw, nh) = (nw as usize, nh as usize);
    if part(0).is_some() && part(1).is_some() && (nw as f64 * ratio - nh as f64).abs() > 1.0 { cx.note(say!("The picture is stretched: with its own shape it would be {w} by {h}", w = nw, h = (nw as f64 * ratio).round())) }
    if nw > w { cx.note("A larger picture shows no more than the small one did: the new points lie between the old ones") }
    if a[2].as_str() == Some("Nearest") {
        let _room = asked(cx, nw, nh, c)?;
        let out = (0..nh).flat_map(|y| (0..nw).map(move |x| (x, y))).flat_map(|(x, y)| p.at((2 * x + 1) * w / (2 * nw), (2 * y + 1) * h / (2 * nh)).iter().copied()).collect();
        return done(Pixels::new(nw, nh, c, out));
    }
    let (across, down) = (weights(w, nw), weights(h, nh));
    let taps = |v: &[(usize, Vec<f64>)]| v.iter().map(|x| x.1.len() as u64).sum::<u64>();
    cx.spend((taps(&across) * h as u64 + taps(&down) * nw as u64) * c as u64 / 2)?;
    let _room = cx.room((4 * nw * h * c + nw * nh * c) as u64)?;
    let mut mid = vec![0f32; nw * h * c];
    for (r, to) in p.data.chunks_exact(w * c).zip(mid.chunks_exact_mut(nw * c)) {
        for ((lo, ws), to) in across.iter().zip(to.chunks_exact_mut(c)) {
            for (j, t) in to.iter_mut().enumerate() { *t = ws.iter().enumerate().map(|(k, w)| w * r[(lo + k) * c + j] as f64).sum::<f64>() as f32 }
        }
    }
    let mut out = Vec::with_capacity(nw * nh * c);
    let mut row = vec![0f64; nw * c];
    for (lo, ws) in &down {
        row.fill(0.0);
        for (k, w) in ws.iter().enumerate() {
            let from = &mid[(lo + k) * nw * c..(lo + k + 1) * nw * c];
            row.iter_mut().zip(from).for_each(|(t, x)| *t += w * *x as f64);
        }
        out.extend(row.iter().map(|x| (x + 0.5).clamp(0.0, 255.0) as u8));
    }
    done(Pixels::new(nw, nh, c, out))
}
