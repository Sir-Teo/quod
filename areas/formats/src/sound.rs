//! Sound in WAV files, without compression: whole numbers of 8 to 32 bits, and machine numbers.
use quod_area::{say, Cx, No, Out, R};
use quod_expr::{Data, Expr};

fn word(b: &[u8], k: usize) -> usize {
    b.get(k..k + 4).map_or(0, |x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize)
}
fn half(b: &[u8], k: usize) -> usize {
    b.get(k..k + 2).map_or(0, |x| u16::from_le_bytes([x[0], x[1]]) as usize)
}
fn rule(k: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(k), v])
}
/// Nothing: what is in the file. `"Data"`: for each channel its samples from -1 to 1. `"SampleRate"`: samples in a second.
pub fn read(cx: &mut Cx, b: &[u8], part: &str) -> R {
    let bad = |cx: &Cx| cx.refuse(No::Input, "This WAV file is damaged or not complete");
    if b.len() < 44 || &b[..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return bad(cx);
    }
    let (mut at, mut form, mut data) = (12, None, None);
    while at + 8 <= b.len() {
        let n = word(b, at + 4);
        let end = (at + 8).saturating_add(n).min(b.len());
        match &b[at..at + 4] {
            b"fmt " if n >= 16 && end - at >= 24 => form = Some(at + 8),
            b"data" => { data = Some((&b[at + 8..end], end - at - 8 < n)); break }
            _ => {}
        }
        at = end + n % 2;
    }
    let (Some(f), Some((data, cut))) = (form, data) else { return bad(cx) };
    let (kind, channels, rate, bits) = (half(b, f), half(b, f + 2), word(b, f + 4), half(b, f + 14));
    // The long form of the head names the kind further behind
    let kind = if kind == 0xfffe { half(b, f + 24) } else { kind };
    if channels == 0 || rate == 0 {
        return bad(cx);
    }
    if !matches!((kind, bits), (1, 8 | 16 | 24 | 32) | (3, 32 | 64)) {
        return cx.refuse(No::Unsupported, "This sound is compressed or has an unusual form, and cannot be read here");
    }
    let step = bits / 8;
    let frames = data.len() / (step * channels);
    if cut {
        cx.note(say!("The file ends too early. What is there is used"));
    }
    match part {
        "" => Ok(Out::Done(Expr::list(vec![rule("format", Expr::str("WAV")), rule("length", Expr::call("Quantity", vec![Expr::real(frames as f64 / rate as f64), Expr::str("s")])), rule("samples in a second", Expr::from(rate as i64)), rule("channels", Expr::from(channels as i64)), rule("bits for each sample", Expr::from(bits as i64))]))),
        "SampleRate" => Ok(Out::Done(Expr::from(rate as i64))),
        "Data" => {
            cx.spend(10 * (frames * channels) as u64)?;
            let _room = cx.room(8 * (frames * channels) as u64)?;
            let one = |x: &[u8]| match (kind, step) {
                (1, 1) => (x[0] as f64 - 128.0) / 128.0,
                (1, 2) => i16::from_le_bytes([x[0], x[1]]) as f64 / 32768.0,
                (1, 3) => (i32::from_le_bytes([0, x[0], x[1], x[2]]) >> 8) as f64 / 8_388_608.0,
                (1, _) => i32::from_le_bytes([x[0], x[1], x[2], x[3]]) as f64 / 2_147_483_648.0,
                (_, 4) => f32::from_le_bytes([x[0], x[1], x[2], x[3]]) as f64,
                _ => f64::from_le_bytes([x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]]),
            };
            let v: Vec<Vec<f64>> = (0..channels).map(|c| (0..frames).map(|k| one(&data[(k * channels + c) * step..])).collect()).collect();
            if v.iter().flatten().any(|x| !x.is_finite()) {
                return bad(cx);
            }
            Ok(Out::Done(Expr::list(v.into_iter().map(Expr::reals).collect())))
        }
        _ => cx.refuse(No::Unsupported, say!("There is no part {part} of WAV here. There are Data and SampleRate", part)),
    }
}
/// `{"SampleRate" -> 44100, "Data" -> {{...}, {...}}}`: 16 bits, one list of numbers from -1 to 1 for each channel.
pub fn write(cx: &mut Cx, e: &Expr) -> R<Vec<u8>> {
    let said = |n: &str| if e.is_list() { e.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() == Some(n)).map(|r| r[1].clone()) } else { None };
    let want = "A sound is written as {\"SampleRate\" -> 44100, \"Data\" -> {{0., 0.5, -0.5}}}, with a list of numbers from -1 to 1 for each channel";
    let (Some(rate), Some(d)) = (said("SampleRate").and_then(|r| r.as_i64()).filter(|r| (1..=1_000_000).contains(r)), said("Data")) else { return cx.refuse(No::Input, want) };
    let row = |v: &Expr| -> Option<Vec<f64>> {
        if let Some(Data::F64(v)) = v.as_packed().filter(|p| p.shape().len() == 1).map(|p| p.data()) { return Some(v.clone()) }
        if v.is_list() { (0..v.len()).map(|k| { let x = v.at(k)?; x.as_real().or_else(|| x.as_rat().map(|r| r.to_f64())) }).collect() } else { None }
    };
    cx.spend(20 * d.as_packed().map_or(d.size(), |p| p.data().len() as u64))?;
    let v = if d.is_list() { (0..d.len()).map(|k| row(&d.at(k)?)).collect::<Option<Vec<_>>>() } else { None };
    let Some(v) = v.filter(|v| (1..=64).contains(&v.len()) && !v[0].is_empty() && v.iter().all(|c| c.len() == v[0].len() && c.iter().all(|x| (-1.0..=1.0).contains(x)))) else { return cx.refuse(No::Input, want) };
    let (n, c) = (v[0].len(), v.len());
    let _room = cx.room(2 * (n * c) as u64)?;
    let mut b = b"RIFF".to_vec();
    b.extend((36 + 2 * (n * c) as u32).to_le_bytes());
    b.extend(b"WAVEfmt \x10\0\0\0\x01\0");
    b.extend((c as u16).to_le_bytes());
    b.extend((rate as u32).to_le_bytes());
    b.extend((rate as u32 * 2 * c as u32).to_le_bytes());
    b.extend((2 * c as u16).to_le_bytes());
    b.extend(b"\x10\0data");
    b.extend((2 * (n * c) as u32).to_le_bytes());
    for k in 0..n {
        // As they are read: 32768 steps, and 1 itself is the last one below
        v.iter().for_each(|c| b.extend(((c[k] * 32768.0).round() as i32).clamp(-32768, 32767).to_le_bytes()[..2].iter()));
    }
    Ok(b)
}
