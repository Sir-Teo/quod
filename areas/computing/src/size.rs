//! Bytes, pixels, sound and disks.
use crate::{list, number, rule};
use quod_area::unit::quantity;
use quod_area::{Cx, No, Out, R, say};
use quod_expr::Expr;
use quod_num::Rat;

/// Names of screens and films, with their pixels.
const SCREENS: &[(&str, i64, i64)] = &[("vga", 640, 480), ("480p", 854, 480), ("svga", 800, 600), ("xga", 1024, 768), ("720p", 1280, 720), ("hd ready", 1280, 720), ("1080p", 1920, 1080), ("full hd", 1920, 1080), ("fhd", 1920, 1080), ("1440p", 2560, 1440), ("qhd", 2560, 1440), ("wqhd", 2560, 1440), ("2160p", 3840, 2160), ("4k uhd", 3840, 2160), ("uhd", 3840, 2160), ("ultra hd", 3840, 2160), ("4k", 3840, 2160), ("5k", 5120, 2880), ("4320p", 7680, 4320), ("8k", 7680, 4320), ("dci 4k", 4096, 2160), ("cinema 4k", 4096, 2160)];
pub fn screen(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    if let Some(s) = SCREENS.iter().find(|s| s.0 == low) {
        return Some(list(vec![Expr::from(s.1), Expr::from(s.2)]));
    }
    let low = low.trim_end_matches("pixels").trim_end_matches("px").trim();
    let (a, b) = low.split_once(['x', '×', '*']).or_else(|| low.split_once(" by "))?;
    let side = |t: &str| t.trim().trim_end_matches("px").trim().parse::<i64>().ok().filter(|n| (1..=1_000_000).contains(n));
    Some(list(vec![Expr::from(side(a)?), Expr::from(side(b)?)]))
}
pub fn is_screen(e: &Expr) -> bool {
    e.is_list() && e.args().len() == 2 && e.args().iter().all(|n| n.as_i64().is_some_and(|n| (1..=1_000_000).contains(&n)))
}
pub fn said_screen(e: &Expr) -> String {
    format!("{} × {} pixels", e.args()[0], e.args()[1])
}
fn sides(e: &Expr) -> (i64, i64) {
    (e.args()[0].as_i64().unwrap_or(1), e.args()[1].as_i64().unwrap_or(1))
}
pub fn screen_facts(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, h) = sides(&a[0]);
    let bits = a[1].as_i64().filter(|n| (1..=64).contains(n)).ok_or(()).or_else(|()| cx.refuse(No::Input, "A pixel has from 1 to 64 bits"))?;
    let mb = Rat::frac(w * h * bits, 8_000_000);
    cx.note(say!("One picture that is not compressed, with {bits} bits for each pixel. A JPEG of a photograph takes about a tenth of that", bits));
    if (w, h) == (3840, 2160) {
        cx.note("4K at home is 3840 × 2160; in the cinema it is 4096 × 2160");
    }
    Ok(Out::Done(list(vec![rule("pixels", Expr::str(&format!("{w} × {h}"))), rule("together", Expr::from(w * h)), rule("one picture", quantity(Expr::rat(mb), "MB"))])))
}
pub fn density(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, h) = sides(&a[0]);
    let d = number(cx, &a[1], "in")?;
    if d <= Rat::zero() {
        return cx.refuse(No::Input, "The diagonal has to be above 0");
    }
    let ppi = ((w * w + h * h) as f64).sqrt() / d.to_f64();
    let two = |x: f64, k: f64| Expr::rat(Rat::frac((x * k).round() as i64, k as i64));
    if !(0.01..1e7).contains(&ppi) {
        return cx.refuse(No::Input, "No screen has so many or so few pixels to the inch");
    }
    cx.note("Counted along the diagonal, for square pixels");
    Ok(Out::Done(list(vec![rule("pixels per inch", two(ppi, 100.0)), rule("distance of two pixels", quantity(two(25.4 / ppi, 10000.0), "mm"))])))
}
/// `1 TB` on the box is `931.3 GiB` on the screen of Windows, which calls them GB.
pub fn shown(cx: &mut Cx, a: &[Expr]) -> R {
    let b = number(cx, &a[0], "B")?;
    if b <= Rat::zero() {
        return cx.refuse(No::Input, "The size has to be above 0");
    }
    let x = b.to_f64();
    let k = ((x.log2() / 10.0 + 1e-12).floor() as i64).clamp(0, 6);
    let n = &b * &Rat::from(1024).pow(-k);
    let unit = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"][k as usize];
    let near = Rat::from(((&(&n * &Rat::from(100)) + &Rat::frac(1, 2)).floor()).clone());
    let old = ["B", "KB", "MB", "GB", "TB", "PB", "EB"][k as usize];
    cx.note(say!("The maker counts in thousands, and Windows in steps of 1024 and calls the result {old} although it is {unit}: no byte is lost by that. The system itself takes some room as well", old, unit));
    let mut v = vec![rule("bytes", Expr::rat(b)), rule("shown as", Expr::str(&format!("{} {old}", (near.to_f64()) / 100.0))), rule("which is", quantity(Expr::rat(&near * &Rat::frac(1, 100)), unit))];
    if let Some(seen) = a.get(1) {
        // Somebody who writes 931 gb has read it on the screen, in the unit that the system calls so
        let s = number(cx, seen, &old.replace('K', "k"))?.to_f64();
        let full = near.to_f64() / 100.0;
        let whole = (s / full - 1.0).abs() < 0.02;
        if !whole && s < full { cx.note("Counting does not explain so much. The rest can be another partition, a hidden one of the maker, room that no partition uses, or files, if the number is the free space") }
        v.push(rule(&format!("{s} {old}"), Expr::str(if whole { "is what a whole one shows" } else if s < full { "is less than a whole one shows" } else if (s * Rat::from(1000).pow(k).to_f64() / x - 1.0).abs() < 0.02 { "is the size in thousands, as the maker, Macs and most Linux systems count" } else { "is more than it has" })));
    }
    Ok(Out::Done(list(v)))
}
pub fn raid_name(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    let n = low.strip_prefix("raid").unwrap_or(&low).trim_start_matches(['-', ' ']);
    matches!(n, "0" | "1" | "5" | "6" | "10").then(|| Expr::from(n.parse::<i64>().unwrap_or(0)))
}
pub fn is_raid(e: &Expr) -> bool {
    matches!(e.as_i64(), Some(0 | 1 | 5 | 6 | 10))
}
pub fn raid(cx: &mut Cx, a: &[Expr]) -> R {
    let (level, n) = (a[0].as_i64().unwrap_or(0), a[1].as_i64().unwrap_or(0));
    let size = number(cx, &a[2], "TB")?;
    let (least, room, may) = match level { 0 => (2, n, 0), 1 => (2, 1, n - 1), 5 => (3, n - 1, 1), 6 => (4, n - 2, 2), _ => (4, n / 2, 1) };
    if n < least || n > 1000 || size <= Rat::zero() {
        return cx.refuse(No::Input, say!("RAID {level} needs at least {least} disks with a size above 0", level, least));
    }
    if level == 10 && n % 2 == 1 {
        return cx.refuse(No::Input, "RAID 10 needs an even number of disks");
    }
    cx.note(match level { 0 => "One broken disk loses everything", 10 => "Any one disk may fail, and more if they are not in the same pair. This is no backup", _ => "This is no backup: it does not help against deleting, fire or theft" });
    let tb = |k: i64| quantity(Expr::rat(&size * &Rat::from(k)), "TB");
    Ok(Out::Done(list(vec![rule("room", tb(room)), rule("of", tb(n)), rule("disks that may fail", Expr::from(may))])))
}
/// How many halvings find one place among n: the bits of n.
pub fn search(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_int().filter(|n| n.signum() > 0) else { return cx.refuse(No::Input, "There has to be at least one thing to search in") };
    cx.note("At most so many looks, in a list that is sorted. Looking at one after the other takes up to as many looks as there are things");
    Ok(Out::Done(Expr::from(n.bits() as i64)))
}
