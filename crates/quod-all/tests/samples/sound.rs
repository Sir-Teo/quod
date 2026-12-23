//! Sounds: many machine numbers in one value.
use quod_area::{draw::{num, Picture}, unit, Area, Basis::Machine, Cx, Entry, No, Out, R};
use quod_expr::{Data, Expr};

const RATE: usize = 8000;
pub const AREA: Area = Area::new("sound", "Sound", &[
    Entry::value("Sound", "a sound").short(|e| format!("a sound of {:.2} s", e.args()[0].len() as f64 / rate(e))).samples(&[("a tone of 440 Hz", "Tone[Quantity[440, \"Hz\"]]")])
        .cards(&[("Wave", "SoundPlot[#]"), ("Length", "SoundLength[#]"), ("Loudest frequency", "MainPitch[#]")]),
    Entry::run("Sound[samples: List, rate: Integer] -> Sound", "samples between -1 and 1, and how many there are in a second", Machine, sound).examples(&[("Sound[{0, 1/2}, 2]", "Sound[{0., 0.5}, 2]")]),
    Entry::run("Tone[f: Frequency, t: Time = Quantity[1, \"s\"]] -> Sound", "a pure tone", Machine, tone).ask(&["[play] tone of {f} [for {t}]", "play {f} [for {t}]"]).examples(&[("Tone[Quantity[1, \"kHz\"], Quantity[1/4000, \"s\"]]", "Sound[{0., 0.3535533905932738}, 8000]"), ("SoundLength[Tone[Quantity[440, \"Hz\"]]]", "Quantity[1, \"s\"]"), ("Tone[Quantity[9, \"kHz\"]]", "refused half the sampling rate")]),
    Entry::means("SoundLength[s: Sound] -> Quantity", "how long a sound lasts", "Quantity[Length[Part[s, 1]]/Part[s, 2], \"s\"]").ask(&["length of {s}"]).examples(&[("length of a tone of 440 Hz for 2 s", "Quantity[2, \"s\"]")]),
    Entry::run("MainPitch[s: Sound] -> Quantity", "the strongest frequency, to the nearest hertz below 1000", Machine, pitch).ask(&["(loudest|main) pitch of {s}"]).examples(&[("main pitch of a tone of 300 Hz", "Quantity[300, \"Hz\"]")]),
    Entry::run("SoundPlot[s: Sound] -> Drawing", "the first hundredth of a second as a curve", Machine, plot).ask(&["wave of {s}"]).examples(&[("SoundPlot[Sound[{0., 0.5}, 8000]]", "Drawing[{{\"line\", {{0., 0.}, {0.000125, 0.5}}, \"series1\", 1.5}}, {\"range\" -> {{0., 0.01}, {-1., 1.}}, \"say\" -> \"The first hundredth of a second of the sound as a curve\", \"stretch\" -> True, \"axes\" -> True}, {}]")]),
]);
fn samples(e: &Expr) -> &[f64] {
    match e.args().first().and_then(Expr::as_packed).map(|p| p.data()) {
        Some(Data::F64(v)) => v,
        _ => &[],
    }
}
/// Samples are kept packed, eight bytes each.
fn sound(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(a[0].len() as u64)?;
    let good = a[1].as_i64().is_some_and(|r| r > 0);
    if good && a[0].as_packed().is_some_and(|p| matches!(p.data(), Data::F64(_))) {
        return Ok(Out::Same);
    }
    match (0..a[0].len()).map(|k| num(&a[0].at(k)?)).collect::<Option<Vec<_>>>() {
        Some(v) if good && !v.is_empty() => Ok(Out::Done(Expr::call("Sound", vec![Expr::reals(v), a[1].clone()]))),
        _ => cx.refuse(No::Input, "A sound is a list of numbers and a rate above 0"),
    }
}
fn rate(e: &Expr) -> f64 {
    e.args().get(1).and_then(num).unwrap_or(1.0)
}
fn base(e: &Expr) -> f64 {
    e.args_of("Quantity").and_then(|a| Some(num(&a[0])? * unit::unit(a[1].as_str()?)?.factor.to_f64())).unwrap_or(f64::NAN)
}
fn tone(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, t) = (base(&a[0]), base(&a[1]));
    if !(f > 0.0 && f < RATE as f64 / 2.0) {
        return cx.refuse(No::Unsupported, quod_area::say!("A tone needs a frequency above 0 and below half the sampling rate of {rate} Hz", rate = RATE as i64));
    }
    if !(t > 0.0 && t <= 600.0) {
        return cx.refuse(No::Unsupported, "A tone can last up to ten minutes");
    }
    let n = (t * RATE as f64).round() as usize;
    cx.spend(20 * n as u64)?;
    let v = (0..n).map(|k| 0.5 * (std::f64::consts::TAU * f * k as f64 / RATE as f64).sin()).collect();
    Ok(Out::Done(Expr::call("Sound", vec![Expr::reals(v), Expr::from(RATE as i64)])))
}
fn pitch(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, rate) = (samples(&a[0]), rate(&a[0]));
    let v = &v[..v.len().min(rate as usize)];
    cx.spend(4000 * v.len() as u64)?;
    // The strength at one frequency after the other
    let power = |f: usize| {
        let c = 2.0 * (std::f64::consts::TAU * f as f64 / rate).cos();
        let (p, q) = v.iter().fold((0.0, 0.0), |(p, q), x| (x + c * p - q, p));
        p * p + q * q - c * p * q
    };
    let best = (1..1000.min((rate / 2.0) as usize + 1)).map(|f| (power(f), f)).max_by(|a, b| a.0.total_cmp(&b.0)).map_or(0, |x| x.1);
    Ok(Out::Done(unit::quantity(Expr::from(best as i64), "Hz")))
}
fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, rate) = (samples(&a[0]), rate(&a[0]));
    let n = ((rate / 100.0) as usize).clamp(2, 2000);
    cx.spend(100 * n as u64)?;
    let line = v.iter().take(n).enumerate().map(|(k, y)| [k as f64 / rate, *y]);
    Ok(Out::Done(Picture::new([0.0, 0.01], [-1.0, 1.0]).say("The first hundredth of a second of the sound as a curve").option("stretch", Expr::bool(true)).option("axes", Expr::bool(true)).line(line, "series1", 1.5).done()))
}
