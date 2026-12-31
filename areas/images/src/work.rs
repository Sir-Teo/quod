//! Everything that changes the numbers of a picture: light and colours, blur and edges, thresholds, shapes on a ground.
//!
//! All of it calculates with the numbers as they are kept, the curve of sRGB included, as most programs for pictures do.
use crate::{pic, shape::{asked, done}};
use quod_area::{draw::{num, Picture}, pixels::Pixels, say, Cx, No, Out, R};
use quod_expr::{Data, Expr};

pub fn colour(c: [u8; 3]) -> Expr {
    Expr::call("RGBColor", vec![Expr::str(format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]))])
}
/// `area-colours` knows every way to write one.
pub fn rgb(cx: &mut Cx, e: &Expr) -> R<[u8; 3]> {
    let v = cx.value(&Expr::call("ScreenColorHex", vec![e.clone()]))?;
    let hex = v.as_str().and_then(|t| u32::from_str_radix(t.strip_prefix('#')?, 16).ok());
    match hex { Some(n) => Ok([(n >> 16) as u8, (n >> 8) as u8, n as u8]), None => cx.refuse(No::Input, "This is no colour") }
}
/// ITU-R BT.601 in whole numbers, as Pillow and others count.
fn luma(c: &[u8]) -> u8 {
    if c.len() == 1 { c[0] } else { ((19595 * c[0] as u32 + 38470 * c[1] as u32 + 7471 * c[2] as u32 + 0x8000) >> 16) as u8 }
}
pub fn light(p: &Pixels) -> Vec<u8> {
    p.data.chunks_exact(p.channels).map(luma).collect()
}
fn byte(x: f64) -> u8 {
    (x + 0.5).clamp(0.0, 255.0) as u8
}
/// Changes red, green and blue, and leaves alone how solid a point is.
fn each(cx: &mut Cx, e: &Expr, f: impl Fn(&[u8], &mut Vec<u8>)) -> R {
    let p = pic(cx, e)?;
    let _room = asked(cx, p.wide, p.high, p.channels)?;
    let mut out = Vec::with_capacity(p.data.len());
    for c in p.data.chunks_exact(p.channels) {
        f(&c[..p.channels.min(3)], &mut out);
        out.extend(&c[p.channels.min(3)..]);
    }
    done(Pixels::new(p.wide, p.high, p.channels, out))
}
/// The same through a table, for whatever treats every number alone.
fn curve(cx: &mut Cx, e: &Expr, f: impl Fn(f64) -> f64) -> R {
    if let Some(v) = Pixels::fine(e) {
        let p = pic(cx, e)?;
        let _room = asked(cx, p.wide, p.high, 8 * p.channels)?;
        let out = v.iter().enumerate().map(|(k, x)| if k % p.channels == 3 { *x } else { f(*x).clamp(0.0, 1.0) }).collect();
        return Ok(Out::Done(Pixels::from_shares(p.wide, p.high, p.channels, out)));
    }
    let t: Vec<u8> = (0..256).map(|x| byte(255.0 * f(x as f64 / 255.0))).collect();
    each(cx, e, |c, out| out.extend(c.iter().map(|x| t[*x as usize])))
}
// ---------- light and colour ----------
pub fn grey(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let _room = asked(cx, p.wide, p.high, 3)?;
    cx.note("Grey is 0.299 red + 0.587 green + 0.114 blue, because green looks brighter than blue");
    if p.channels == 4 { return done(Pixels::new(p.wide, p.high, 4, p.data.chunks_exact(4).flat_map(|c| { let g = luma(&c[..3]); [g, g, g, c[3]] }).collect())) }
    done(Pixels::new(p.wide, p.high, 1, light(&p)))
}
pub fn negative(cx: &mut Cx, a: &[Expr]) -> R {
    curve(cx, &a[0], |x| 1.0 - x)
}
pub fn sepia(cx: &mut Cx, a: &[Expr]) -> R {
    // The matrix of the filter "sepia" in the W3C's Filter Effects Module
    const M: [[f64; 3]; 3] = [[0.393, 0.769, 0.189], [0.349, 0.686, 0.168], [0.272, 0.534, 0.131]];
    let p = pic(cx, &a[0])?.coloured().expr();
    each(cx, &p, |c, out| out.extend(M.map(|m| byte((0..3).map(|k| m[k] * c[k] as f64).sum()))))
}
pub fn brighten(cx: &mut Cx, a: &[Expr]) -> R {
    let by = num(&a[1]).unwrap_or(0.0);
    cx.note(say!("Every number is taken times {f}, and what comes above white stays white", f = ((1.0 + by) * 1000.0).round() / 1000.0));
    curve(cx, &a[0], |x| x * (1.0 + by))
}
pub fn darken(cx: &mut Cx, a: &[Expr]) -> R {
    brighten(cx, &[a[0].clone(), Expr::real(-num(&a[1]).unwrap_or(0.0))])
}
pub fn contrast(cx: &mut Cx, a: &[Expr]) -> R {
    let by = num(&a[1]).unwrap_or(0.0);
    cx.note(say!("Every number moves away from the middle grey, {f} times as far", f = ((1.0 + by) * 1000.0).round() / 1000.0));
    curve(cx, &a[0], |x| 0.5 + (x - 0.5) * (1.0 + by))
}
pub fn gamma(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(g) = num(&a[1]).filter(|g| (0.01..=100.0).contains(g)) else { return cx.refuse(No::Input, "The exponent is above 0: below 1 dark parts become brighter, above 1 darker") };
    curve(cx, &a[0], |x| x.powf(g))
}
pub fn saturate(cx: &mut Cx, a: &[Expr]) -> R {
    let by = 1.0 + num(&a[1]).unwrap_or(0.0);
    each(cx, &a[0], |c, out| { let g = luma(c) as f64; out.extend(c.iter().map(|x| byte(g + (*x as f64 - g) * by))) })
}
/// The darkest becomes black and the brightest white.
pub fn stretch(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let c = p.channels.min(3);
    cx.spend(p.data.len() as u64)?;
    if let Some(v) = Pixels::fine(&a[0]) {
        let (lo, hi) = v.chunks_exact(p.channels).flat_map(|d| &d[..c]).fold((1.0f64, 0.0f64), |(lo, hi), x| (lo.min(*x), hi.max(*x)));
        if lo >= hi || (lo, hi) == (0.0, 1.0) { cx.note("This picture uses the whole range from black to white already, or it has one colour only: nothing changes"); return Ok(Out::Done(a[0].clone())) }
        cx.note(say!("The numbers from {lo} to {hi} now go from 0 to 1", lo, hi));
        return curve(cx, &a[0], |x| (x - lo) / (hi - lo));
    }
    let (lo, hi) = p.data.chunks_exact(p.channels).flat_map(|d| &d[..c]).fold((255u8, 0u8), |(lo, hi), x| (lo.min(*x), hi.max(*x)));
    if lo >= hi || (lo, hi) == (0, 255) { cx.note("This picture uses the whole range from black to white already, or it has one colour only: nothing changes"); return done(p) }
    cx.note(say!("The numbers from {lo} to {hi} now go from 0 to 255", lo = lo as i64, hi = hi as i64));
    let (lo, hi) = (lo as f64, hi as f64);
    curve(cx, &a[0], |x| ((x * 255.0).round() - lo) / (hi - lo))
}
pub fn separate(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let _room = asked(cx, p.wide, p.high, p.channels)?;
    Ok(Out::Done(Expr::list((0..p.channels).map(|k| Pixels::new(p.wide, p.high, 1, p.data.iter().skip(k).step_by(p.channels).copied().collect()).expr()).collect())))
}
pub fn combine(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].args().iter().map(|e| pic(cx, e)).collect::<R<Vec<_>>>()?;
    let fits = matches!(v.len(), 3 | 4) && v.iter().all(|p| p.channels == 1 && (p.wide, p.high) == (v[0].wide, v[0].high));
    if !fits { return cx.refuse(No::Input, "Three grey pictures of the same size become one with colours: how much red, green and blue there is. A fourth says how solid it is") }
    let n = v[0].wide * v[0].high;
    let _room = asked(cx, v[0].wide, v[0].high, v.len())?;
    done(Pixels::new(v[0].wide, v[0].high, v.len(), (0..n).flat_map(|k| v.iter().map(move |p| p.data[k])).collect()))
}
pub fn alpha(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let _room = asked(cx, p.wide, p.high, 1)?;
    if p.channels < 4 { cx.note("This picture is solid everywhere") }
    let out = p.data.chunks_exact(p.channels).map(|c| if c.len() == 4 { c[3] } else { 255 }).collect();
    done(Pixels::new(p.wide, p.high, 1, out))
}
pub fn flat(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, g) = (pic(cx, &a[0])?, rgb(cx, &a[1])?);
    if p.channels < 4 { cx.note("This picture is solid everywhere, so nothing changes"); return done(p) }
    let _room = asked(cx, p.wide, p.high, 3)?;
    let out = p.data.chunks_exact(4).flat_map(|c| [0, 1, 2].map(|j| byte((c[j] as f64 * c[3] as f64 + g[j] as f64 * (255 - c[3]) as f64) / 255.0))).collect();
    done(Pixels::new(p.wide, p.high, 3, out))
}
// ---------- two pictures ----------
fn both(cx: &mut Cx, a: &[Expr], f: impl Fn(f64, f64) -> f64) -> R {
    let (p, q) = (pic(cx, &a[0])?, pic(cx, &a[1])?);
    if (p.wide, p.high) != (q.wide, q.high) { return cx.refuse(No::Input, say!("The two pictures need the same size. These have {a} by {b} and {c} by {d} points", a = p.wide, b = p.high, c = q.wide, d = q.high)) }
    let (p, q) = if p.channels == q.channels { (p, q) } else if p.channels.max(q.channels) == 4 { (p.solid(), q.solid()) } else { (p.coloured(), q.coloured()) };
    let _room = asked(cx, p.wide, p.high, 9 * p.channels)?;
    let c = p.channels;
    if Pixels::fine(&a[0]).is_some() || Pixels::fine(&a[1]).is_some() {
        // In bytes, but not rounded to them
        let wide = |e: &Expr| -> Vec<f64> {
            let v: Vec<f64> = match Pixels::fine(e) { Some(v) => v.iter().map(|x| x * 255.0).collect(), None => Pixels::of(e).map_or(vec![], |p| p.data.iter().map(|x| *x as f64).collect()) };
            let of = v.len() / (p.wide * p.high);
            if of == c { return v }
            v.chunks_exact(of).flat_map(|d| { let mut o = if of == 1 { vec![d[0]; 3] } else { d.to_vec() }; o.resize(c, 255.0); o }).collect()
        };
        let out = wide(&a[0]).iter().zip(wide(&a[1])).enumerate().map(|(k, (x, y))| (if c == 4 && k % 4 == 3 { x.max(y) } else { f(*x, y) } / 255.0).clamp(0.0, 1.0)).collect();
        return Ok(Out::Done(Pixels::from_shares(p.wide, p.high, c, out)));
    }
    let out = p.data.iter().zip(q.data.iter()).enumerate().map(|(k, (x, y))| if c == 4 && k % 4 == 3 { *x.max(y) } else { byte(f(*x as f64, *y as f64)) }).collect();
    done(Pixels::new(p.wide, p.high, c, out))
}
pub fn add(cx: &mut Cx, a: &[Expr]) -> R { both(cx, a, |x, y| x + y) }
pub fn subtract(cx: &mut Cx, a: &[Expr]) -> R { both(cx, a, |x, y| x - y) }
pub fn multiply(cx: &mut Cx, a: &[Expr]) -> R { both(cx, a, |x, y| x * y / 255.0) }
pub fn difference(cx: &mut Cx, a: &[Expr]) -> R { both(cx, a, |x, y| (x - y).abs()) }
pub fn blend(cx: &mut Cx, a: &[Expr]) -> R { let t = num(&a[2]).unwrap_or(0.5); both(cx, a, |x, y| x + (y - x) * t) }

// ---------- black and white ----------
/// The threshold after Otsu, 1979: the two sides differ as much as they can.
pub fn otsu(light: &[u8]) -> u8 {
    let mut many = [0u64; 256];
    light.iter().for_each(|x| many[*x as usize] += 1);
    let all: f64 = light.len() as f64;
    let sum: f64 = many.iter().enumerate().map(|(k, n)| k as f64 * *n as f64).sum();
    let (mut n, mut s, mut best, mut at) = (0.0, 0.0, -1.0, 0);
    for (k, m) in many.iter().enumerate() {
        n += *m as f64;
        s += k as f64 * *m as f64;
        if n == 0.0 || n == all { continue }
        let apart = (s / n - (sum - s) / (all - n)).powi(2) * n * (all - n);
        if apart > best * (1.0 + 1e-12) { (best, at) = (apart, k) }
    }
    at as u8
}
pub fn threshold(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let _room = asked(cx, p.wide, p.high, 2)?;
    Ok(Out::Done(Expr::frac(otsu(&light(&p)) as i64, 255)))
}
pub fn binarize(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let _room = asked(cx, p.wide, p.high, 3)?;
    let l = light(&p);
    let t = match num(&a[1]) {
        Some(t) => t * 255.0,
        None => {
            let t = otsu(&l);
            cx.note(say!("Black and white part at {t} of 255, where the two sides differ most", t = t as i64));
            t as f64
        }
    };
    if let (Some(v), Some(t)) = (Pixels::fine(&a[0]), num(&a[1])) {
        let out = v.chunks_exact(p.channels).map(|c| if (if c.len() == 1 { c[0] } else { 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2] }) > t { 255 } else { 0 }).collect();
        return done(Pixels::new(p.wide, p.high, 1, out));
    }
    done(Pixels::new(p.wide, p.high, 1, l.iter().map(|x| if *x as f64 > t { 255 } else { 0 }).collect()))
}
pub fn posterize(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[1].as_i64().filter(|n| (2..=64).contains(n)) else { return cx.refuse(No::Input, "Take from 2 to 64 colours") };
    let p = pic(cx, &a[0])?;
    let _room = asked(cx, p.wide, p.high, p.channels)?;
    let v = main_colours(cx, &p, n as usize)?;
    if v.len() < n as usize { cx.note(say!("This picture has {n} colours only", n = v.len())) }
    let c = p.channels;
    // The same colour comes again and again
    let mut seen = std::collections::HashMap::new();
    cx.spend((p.wide * p.high) as u64 * 20)?;
    let mut out = Vec::with_capacity(p.data.len());
    for d in p.data.chunks_exact(c) {
        let k = if c == 1 { [d[0]; 3] } else { [d[0], d[1], d[2]] };
        let to = *seen.entry(k).or_insert_with(|| v[nearest(&v, k.map(|x| x as f64))].0.map(byte));
        out.extend(&to[..c.min(3)]);
        out.extend(&d[c.min(3)..]);
    }
    done(Pixels::new(p.wide, p.high, c, out))
}
type Tone = ([f64; 3], f64);
fn apart(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum()
}
fn nearest(v: &[Tone], c: [f64; 3]) -> usize {
    (0..v.len()).min_by(|a, b| apart(v[*a].0, c).total_cmp(&apart(v[*b].0, c))).unwrap_or(0)
}
/// Up to `n` colours and how much of the picture is nearest to each: k-means from starting points that lie far apart, always
/// the same ones, so that a picture has one answer.
fn main_colours(cx: &mut Cx, p: &Pixels, n: usize) -> R<Vec<Tone>> {
    // Alike colours count together, 32 steps for each of the three
    let mut bins: std::collections::BTreeMap<[u8; 3], ([f64; 3], f64)> = Default::default();
    cx.spend((p.wide * p.high) as u64 * 20)?;
    for d in p.data.chunks_exact(p.channels) {
        let c = if d.len() < 3 { [d[0]; 3] } else { [d[0], d[1], d[2]] };
        // What cannot be seen is no colour of the picture
        let w = if d.len() == 4 { d[3] as f64 / 255.0 } else { 1.0 };
        let b = bins.entry(c.map(|x| x >> 3)).or_default();
        (0..3).for_each(|k| b.0[k] += w * c[k] as f64);
        b.1 += w;
    }
    let bins: Vec<Tone> = bins.into_values().filter(|b| b.1 > 0.0).map(|b| (b.0.map(|x| x / b.1), b.1)).collect();
    let Some(most) = bins.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else { return Ok(vec![]) };
    let mut v = vec![*most];
    cx.spend((bins.len() * n * n * 40) as u64)?;
    while v.len() < n.min(bins.len()) {
        let far = |b: &Tone| b.1 * apart(b.0, v[nearest(&v, b.0)].0);
        let Some(b) = bins.iter().max_by(|a, b| far(a).total_cmp(&far(b))) else { break };
        if far(b) == 0.0 { break }
        v.push(*b);
    }
    for _ in 0..30 {
        let mut sums = vec![([0.0; 3], 0.0); v.len()];
        for b in &bins {
            let s = &mut sums[nearest(&v, b.0)];
            (0..3).for_each(|k| s.0[k] += b.1 * b.0[k]);
            s.1 += b.1;
        }
        let new: Vec<Tone> = sums.into_iter().filter(|s| s.1 > 0.0).map(|s| (s.0.map(|x| x / s.1), s.1)).collect();
        if new == v { break }
        v = new;
    }
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    Ok(v)
}
pub fn dominant(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[1].as_i64().filter(|n| (1..=32).contains(n)) else { return cx.refuse(No::Input, "Take from 1 to 32 colours") };
    let p = pic(cx, &a[0])?;
    let v = main_colours(cx, &p, n as usize)?;
    if v.is_empty() { return cx.refuse(No::Undefined, "Nothing of this picture can be seen") }
    let all: f64 = v.iter().map(|t| t.1).sum();
    cx.note(say!("The most common first. Of the picture lie nearest to them: {parts}", parts = v.iter().map(|t| format!("{:.0} %", 100.0 * t.1 / all)).collect::<Vec<_>>().join(", ")));
    cx.note("Alike colours are taken together, and each is shown by its mean, so it need not occur exactly like this");
    Ok(Out::Done(Expr::list(v.iter().map(|t| colour(t.0.map(byte))).collect())))
}
pub fn mean(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let _room = asked(cx, p.wide, p.high, p.channels)?;
    let (mut s, mut n) = ([0.0; 3], 0.0);
    for d in p.data.chunks_exact(p.channels) {
        let w = if d.len() == 4 { d[3] as f64 / 255.0 } else { 1.0 };
        (0..3).for_each(|k| s[k] += w * d[k.min(d.len() - 1)] as f64);
        n += w;
    }
    if n == 0.0 { return cx.refuse(No::Undefined, "Nothing of this picture can be seen") }
    cx.note("The mean of the numbers as they are kept. The mean of the light itself is a little brighter");
    Ok(Out::Done(colour(s.map(|x| byte(x / n)))))
}
pub fn histogram(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let _room = asked(cx, p.wide, p.high, p.channels)?;
    let c = p.channels.min(3);
    let mut many = vec![[0u32; 256]; c];
    for d in p.data.chunks_exact(p.channels) { (0..c).for_each(|k| many[k][d[k] as usize] += 1) }
    // Large areas of one colour would press everything else to the ground
    let mut all: Vec<u32> = many.iter().flatten().copied().filter(|n| *n > 0).collect();
    all.sort_unstable();
    let top = (all[(all.len() - 1) * 98 / 100] as f64 * 1.3).min(all[all.len() - 1] as f64).max(1.0);
    let cut = all[all.len() - 1] as f64 > top;
    let mut d = Picture::new([-8.0, 264.0], [-12.0, 104.0]);
    for (k, m) in many.iter().enumerate() {
        let line = m.iter().enumerate().map(|(x, n)| [x as f64, (100.0 * *n as f64 / top).min(100.0)]);
        d = d.line(line, if c == 1 { "ink" } else { ["bad", "good", "series1"][k] }, 1.5);
    }
    d = d.line([[0.0, 0.0], [255.0, 0.0]], "dim", 1.0);
    for x in [0, 64, 128, 192, 255] { d = d.text([x as f64, -9.0], x.to_string(), "dim", 0) }
    if cut { cx.note("The highest columns are cut off, so that the others can be seen") }
    let say = if c == 1 { say!("How many points have each grey, from 0, black, to 255, white") } else { say!("How many points have each amount of red, green and blue, from 0 to 255") };
    cx.note(say.clone());
    Ok(Out::Done(d.say(say).done()))
}
// ---------- filters ----------
/// One channel after the other as numbers, changed and put back. `f` gets the numbers, width and height.
fn channels(cx: &mut Cx, e: &Expr, mut f: impl FnMut(&[f32], usize, usize) -> Vec<f32>) -> R {
    let p = pic(cx, e)?;
    let _room = asked(cx, p.wide, p.high, p.channels + 12)?;
    let (c, mut out) = (p.channels, p.data.to_vec());
    for k in 0..c.min(3) {
        let v: Vec<f32> = p.data.iter().skip(k).step_by(c).map(|x| *x as f32).collect();
        for (j, x) in f(&v, p.wide, p.high).into_iter().enumerate() { out[j * c + k] = (x + 0.5).clamp(0.0, 255.0) as u8 }
    }
    done(Pixels::new(p.wide, p.high, c, out))
}
/// Outside a picture its edge goes on.
fn edge(k: isize, n: usize) -> usize {
    k.clamp(0, n as isize - 1) as usize
}
/// The bell curve up to three times its width, sum 1.
fn bell(sigma: f64) -> Vec<f32> {
    let n = (3.0 * sigma).ceil().max(1.0) as isize;
    let w: Vec<f64> = (-n..=n).map(|k| (-(k * k) as f64 / (2.0 * sigma * sigma)).exp()).collect();
    let s: f64 = w.iter().sum();
    w.iter().map(|x| (x / s) as f32).collect()
}
fn smooth(v: &[f32], w: usize, h: usize, bell: &[f32]) -> Vec<f32> {
    let r = bell.len() / 2;
    let mut mid = vec![0f32; v.len()];
    let mut line = vec![0f32; w + 2 * r];
    for y in 0..h {
        for (k, l) in line.iter_mut().enumerate() { *l = v[y * w + edge(k as isize - r as isize, w)] }
        for (x, m) in mid[y * w..(y + 1) * w].iter_mut().enumerate() { *m = line[x..x + bell.len()].iter().zip(bell).map(|(a, b)| a * b).sum() }
    }
    let mut out = vec![0f32; v.len()];
    for y in 0..h {
        for (k, b) in bell.iter().enumerate() {
            let from = edge(y as isize + k as isize - r as isize, h) * w;
            out[y * w..(y + 1) * w].iter_mut().zip(&mid[from..from + w]).for_each(|(o, m)| *o += b * m);
        }
    }
    out
}
fn sigma(cx: &Cx, e: &Expr) -> R<f64> {
    match num(e) { Some(s) if (0.1..=200.0).contains(&s) => Ok(s), _ => cx.refuse(No::Input, "The width of a blur is from 0.1 to 200 points") }
}
/// What so many multiplications for each number cost: the machine does eight of these small ones at a time.
fn costs(cx: &mut Cx, e: &Expr, taps: usize) -> R<()> {
    let p = pic(cx, e)?;
    let n = (p.wide * p.high) as u64 * (p.channels.min(3) * taps).div_ceil(8) as u64;
    if n > 220_000_000 { return cx.refuse(No::Unsupported, say!("That would take too long for a picture of {w} by {h} points. Make it smaller first, for example with ImageResize[picture, 1/2]", w = p.wide, h = p.high)) }
    cx.spend(n)
}
pub fn blur(cx: &mut Cx, a: &[Expr]) -> R {
    let b = bell(sigma(cx, &a[1])?);
    costs(cx, &a[0], 2 * b.len())?;
    cx.note(say!("Every point becomes the mean of those around it, with a bell curve of standard deviation {s} points", s = a[1].clone()));
    channels(cx, &a[0], |v, w, h| smooth(v, w, h, &b))
}
pub fn sharpen(cx: &mut Cx, a: &[Expr]) -> R {
    let b = bell(sigma(cx, &a[1])?);
    costs(cx, &a[0], 2 * b.len())?;
    cx.note("What the picture has more than a blurred copy of it is added once more");
    channels(cx, &a[0], |v, w, h| smooth(v, w, h, &b).iter().zip(v).map(|(s, x)| 2.0 * x - s).collect())
}
pub fn convolve(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((kw, kh, k)) = crate::read::kernel(&a[1]) else { return cx.refuse(No::Input, "The weights are equal rows of numbers, such as {{0, 1, 0}, {1, -4, 1}, {0, 1, 0}}") };
    if kw % 2 == 0 || kh % 2 == 0 { return cx.refuse(No::Input, "Take an odd number of rows and columns, so that there is a middle") }
    costs(cx, &a[0], k.len() * 2)?;
    let (rx, ry) = (kw as isize / 2, kh as isize / 2);
    channels(cx, &a[0], |v, w, h| (0..h).flat_map(|y| (0..w).map(move |x| (x as isize, y as isize))).map(|(x, y)| {
        let mut s = 0.0;
        // The kernel is turned round, as the definition of a convolution has it
        for j in 0..kh as isize { for i in 0..kw as isize { s += k[(j * kw as isize + i) as usize] * v[edge(y + ry - j, h) * w + edge(x + rx - i, w)] as f64 } }
        s as f32
    }).collect())
}
fn window(cx: &Cx, e: &Expr) -> R<isize> {
    match e.as_i64() { Some(r) if (1..=50).contains(&r) => Ok(r as isize), _ => cx.refuse(No::Input, "The reach is a whole number from 1 to 50 points") }
}
pub fn median(cx: &mut Cx, a: &[Expr]) -> R {
    let r = window(cx, &a[1])?;
    let n = (2 * r + 1) as usize;
    costs(cx, &a[0], 8 * (2 * n + 60))?;
    // For each row a count of all greys in the window, which moves to the right
    channels(cx, &a[0], |v, w, h| {
        let mut out = Vec::with_capacity(v.len());
        for y in 0..h as isize {
            let mut many = [0u32; 256];
            let put = |m: &mut [u32; 256], x: isize, up: bool| for j in -r..=r {
                let g = &mut m[v[edge(y + j, h) * w + edge(x, w)] as usize];
                if up { *g += 1 } else { *g -= 1 }
            };
            (-r..=r).for_each(|x| put(&mut many, x, true));
            for x in 0..w as isize {
                let mut s = 0;
                let half = (n * n / 2) as u32;
                out.push(many.iter().position(|m| { s += m; s > half }).unwrap_or(0) as f32);
                put(&mut many, x - r, false);
                put(&mut many, x + r + 1, true);
            }
        }
        out
    })
}
fn extreme(v: &[f32], w: usize, h: usize, r: isize, large: bool) -> Vec<f32> {
    let pick = |a: f32, b: f32| if large { a.max(b) } else { a.min(b) };
    let mid: Vec<f32> = (0..h).flat_map(|y| (0..w as isize).map(move |x| (x, y))).map(|(x, y)| (-r..=r).map(|k| v[y * w + edge(x + k, w)]).reduce(pick).unwrap_or(0.0)).collect();
    (0..h as isize).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| (-r..=r).map(|k| mid[edge(y + k, h) * w + x]).reduce(pick).unwrap_or(0.0)).collect()
}
fn grown(cx: &mut Cx, a: &[Expr], order: &[bool]) -> R {
    let r = window(cx, &a[1])?;
    costs(cx, &a[0], order.len() * 8 * (4 * r as usize + 2))?;
    channels(cx, &a[0], |v, w, h| order.iter().fold(v.to_vec(), |v, large| extreme(&v, w, h, r, *large)))
}
pub fn dilate(cx: &mut Cx, a: &[Expr]) -> R { grown(cx, a, &[true]) }
pub fn erode(cx: &mut Cx, a: &[Expr]) -> R { grown(cx, a, &[false]) }
pub fn opening(cx: &mut Cx, a: &[Expr]) -> R { grown(cx, a, &[false, true]) }
pub fn closing(cx: &mut Cx, a: &[Expr]) -> R { grown(cx, a, &[true, false]) }
pub fn pixelate(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    let Some(n) = a[1].as_i64().filter(|n| *n >= 1 && *n as usize <= p.wide.max(p.high)) else { return cx.refuse(No::Input, "A block has at least 1 point and at most as many as the picture is wide or high") };
    let _room = asked(cx, p.wide, p.high, 2 * p.channels)?;
    let (n, s) = (n as usize, p.smaller(n as usize));
    cx.note("Whoever knows what it was can often guess it from the blocks. To hide a face or a number, cover it with one colour");
    done(Pixels::new(p.wide, p.high, p.channels, (0..p.high).flat_map(|y| (0..p.wide).map(move |x| (x / n, y / n))).flat_map(|(x, y)| s.at(x, y).iter().copied()).collect()))
}
// ---------- edges ----------
/// How fast the light changes to the right and downwards, after Sobel.
fn slopes(v: &[f32], w: usize, h: usize) -> (Vec<f32>, Vec<f32>) {
    let at = |x: isize, y: isize| v[edge(y, h) * w + edge(x, w)];
    let (mut dx, mut dy) = (Vec::with_capacity(v.len()), Vec::with_capacity(v.len()));
    for y in 0..h as isize {
        for x in 0..w as isize {
            dx.push(at(x + 1, y - 1) + 2.0 * at(x + 1, y) + at(x + 1, y + 1) - at(x - 1, y - 1) - 2.0 * at(x - 1, y) - at(x - 1, y + 1));
            dy.push(at(x - 1, y + 1) + 2.0 * at(x, y + 1) + at(x + 1, y + 1) - at(x - 1, y - 1) - 2.0 * at(x, y - 1) - at(x + 1, y - 1));
        }
    }
    (dx, dy)
}
fn grey_floats(cx: &mut Cx, e: &Expr) -> R<(Vec<f32>, usize, usize)> {
    let p = pic(cx, e)?;
    let _room = asked(cx, p.wide, p.high, 24)?;
    Ok((light(&p).into_iter().map(|x| x as f32).collect(), p.wide, p.high))
}
pub fn gradient(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, w, h) = grey_floats(cx, &a[0])?;
    let (dx, dy) = slopes(&v, w, h);
    let g: Vec<f32> = dx.iter().zip(&dy).map(|(x, y)| x.hypot(*y)).collect();
    let top = g.iter().copied().fold(0.0, f32::max);
    if top == 0.0 { cx.note("This picture has one colour only, so nothing changes in it") } else { cx.note("How fast the light changes at each point, after Sobel; the strongest change is white") }
    done(Pixels::new(w, h, 1, g.iter().map(|x| if top == 0.0 { 0 } else { byte((x / top * 255.0) as f64) }).collect()))
}
/// After Canny, 1986: smooth, slope, keep the ridge of the slope, then every strong place and what hangs on it.
pub fn edges(cx: &mut Cx, a: &[Expr]) -> R {
    let s = sigma(cx, &a[1])?;
    let (v, w, h) = grey_floats(cx, &a[0])?;
    let b = bell(s);
    costs(cx, &a[0], 2 * b.len() + 80)?;
    let (dx, dy) = slopes(&smooth(&v, w, h, &b), w, h);
    let g: Vec<f32> = dx.iter().zip(&dy).map(|(x, y)| x.hypot(*y)).collect();
    let top = g.iter().copied().fold(0.0, f32::max);
    let mut out = vec![0u8; w * h];
    // Below a hundredth of the largest possible slope there is only noise
    if top >= 10.0 {
        let at = |x: isize, y: isize| if x < 0 || y < 0 || x >= w as isize || y >= h as isize { 0.0 } else { g[y as usize * w + x as usize] };
        let mut open = vec![];
        for y in 0..h {
            for x in 0..w {
                let k = y * w + x;
                if g[k] < 0.1 * top { continue }
                let (i, j, m) = (x as isize, y as isize, (dy[k].atan2(dx[k]).to_degrees() + 382.5) % 180.0);
                let (p, q) = match (m / 45.0) as i32 { 0 => (at(i - 1, j), at(i + 1, j)), 1 => (at(i - 1, j - 1), at(i + 1, j + 1)), 2 => (at(i, j - 1), at(i, j + 1)), _ => (at(i + 1, j - 1), at(i - 1, j + 1)) };
                if g[k] >= p && g[k] > q { out[k] = 1; if g[k] >= 0.25 * top { open.push(k) } }
            }
        }
        while let Some(k) = open.pop() {
            if out[k] == 255 { continue }
            out[k] = 255;
            let (x, y) = ((k % w) as isize, (k / w) as isize);
            for (i, j) in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (x + i, y + j))) {
                if i >= 0 && j >= 0 && i < w as isize && j < h as isize && out[j as usize * w + i as usize] == 1 { open.push(j as usize * w + i as usize) }
            }
        }
        out.iter_mut().filter(|x| **x == 1).for_each(|x| *x = 0);
    }
    cx.note("White lines are the places where the light changes fastest, after Canny: slopes from a quarter of the steepest on, and what hangs together with them down to a tenth");
    done(Pixels::new(w, h, 1, out))
}
// ---------- shapes on a ground ----------
struct Shape { size: usize, sum: [f64; 2], lo: [usize; 2], hi: [usize; 2] }
/// Numbers the shapes from the top on, 0 for the ground, which is the side of the threshold that most of the edge has.
fn shapes(cx: &mut Cx, e: &Expr, white: bool) -> R<(Vec<i64>, Vec<Shape>, usize, usize)> {
    let p = pic(cx, e)?;
    let _room = asked(cx, p.wide, p.high, 32)?;
    let (w, h, l) = (p.wide, p.high, light(&p));
    let t = otsu(&l);
    let mut mark: Vec<i64> = l.iter().map(|x| (*x > t) as i64).collect();
    let rim: Vec<i64> = (0..w).flat_map(|x| [x, (h - 1) * w + x]).chain((0..h).flat_map(|y| [y * w, y * w + w - 1])).map(|k| mark[k]).collect();
    let bright = 2 * rim.iter().sum::<i64>() > rim.len() as i64;
    let one = l.iter().all(|x| *x == l[0]);
    // In a picture of black and white alone the white points are the ones that were chosen
    let two = white && l.iter().all(|x| *x == 0 || *x == 255);
    let (bright, one) = (bright && !two, one && !(two && l[0] == 255));
    if two && one { return Ok((vec![0; w * h], vec![], w, h)) }
    if two { mark = l.iter().map(|x| (*x == 255) as i64).collect() }
    mark.iter_mut().for_each(|m| *m = if one || (*m == 1) == bright { 0 } else { -1 });
    let mut all: Vec<Shape> = vec![];
    let mut open = vec![];
    for k in 0..w * h {
        if mark[k] != -1 { continue }
        let n = all.len() as i64 + 1;
        let mut s = Shape { size: 0, sum: [0.0; 2], lo: [w, h], hi: [0, 0] };
        mark[k] = n;
        open.push(k);
        while let Some(k) = open.pop() {
            let at = [k % w, k / w];
            s.size += 1;
            for j in 0..2 { s.sum[j] += at[j] as f64 + 1.0; s.lo[j] = s.lo[j].min(at[j] + 1); s.hi[j] = s.hi[j].max(at[j] + 1) }
            for y in at[1].saturating_sub(1)..=(at[1] + 1).min(h - 1) { for x in at[0].saturating_sub(1)..=(at[0] + 1).min(w - 1) {
                if mark[y * w + x] == -1 { mark[y * w + x] = n; open.push(y * w + x) }
            } }
        }
        all.push(s);
    }
    if one { cx.note("This picture has one colour only") } else if two { cx.note("The white points are the shapes and black is the ground. Points that touch, also at a corner, belong together") } else { cx.note(say!("The ground is what is {side} than {t} of 255, as most of the edge of the picture is. Points that touch, also at a corner, belong together", side = if bright { "brighter" } else { "darker" }, t = t as i64)) }
    Ok((mark, all, w, h))
}
pub fn components(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, _, w, h) = shapes(cx, &a[0], true)?;
    Ok(Out::Done(Expr::packed(vec![h, w], Data::I64(m))))
}
fn at_least(cx: &Cx, e: &Expr) -> R<usize> {
    match e.as_i64() { Some(n) if n > 0 => Ok(n as usize), _ => cx.refuse(No::Input, "The smallest shape that counts has at least 1 point") }
}
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let least = at_least(cx, &a[1])?;
    let (_, v, ..) = shapes(cx, &a[0], false)?;
    let small = v.iter().filter(|s| s.size < 10).count();
    if least == 1 && small > 0 { cx.note(say!("{n} of them have fewer than 10 points and may be specks. ImageObjectCount[picture, 10] leaves them out", n = small)) }
    cx.note("This counts patches that are apart from each other. It does not know what they show, and things that touch count as one");
    Ok(Out::Done(Expr::from(v.iter().filter(|s| s.size >= least).count() as i64)))
}
pub fn objects(cx: &mut Cx, a: &[Expr]) -> R {
    let least = at_least(cx, &a[1])?;
    let (_, v, ..) = shapes(cx, &a[0], false)?;
    let v: Vec<Shape> = v.into_iter().filter(|s| s.size >= least).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, "There is no shape on the ground of this picture") }
    let col = |n: &str, f: &dyn Fn(&Shape) -> Expr| Expr::call("Rule", vec![Expr::str(n), Expr::list(v.iter().map(f).collect())]);
    let tenth = |x: f64| Expr::frac((x * 10.0).round() as i64, 10);
    Ok(Out::Eval(Expr::call("Tabular", vec![Expr::list(vec![
        col("points", &|s| Expr::from(s.size as i64)), col("middle x", &|s| tenth(s.sum[0] / s.size as f64)), col("middle y", &|s| tenth(s.sum[1] / s.size as f64)),
        col("width", &|s| Expr::from((s.hi[0] - s.lo[0] + 1) as i64)), col("height", &|s| Expr::from((s.hi[1] - s.lo[1] + 1) as i64)),
    ])])))
}
