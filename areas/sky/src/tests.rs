//! The series and the events against tables that others have made.
use crate::events::*;
use crate::series::*;
use crate::time::*;

/// `2027-02-06` and `16:00:48` as a Julian date.
fn jd(day: &str, time: &str) -> f64 {
    let v: Vec<i64> = day.split('-').map(|x| x.parse().unwrap()).collect();
    let t: Vec<f64> = time.split(':').map(|x| x.parse().unwrap()).collect();
    midnight(v[0], v[1], v[2]) + (t[0] * 3600.0 + t[1] * 60.0 + t.get(2).unwrap_or(&0.0)) / 86400.0
}
/// Minutes between a moment and one that is given to the minute.
fn off(a: f64, b: f64) -> f64 {
    (a - b) * 1440.0
}

/// tests/eclipses.tsv: all eclipses from 1901 to 2100 by NASA, their times in the even time of the ephemeris.
#[test]
fn every_eclipse_of_two_centuries() {
    let rows: Vec<Vec<&str>> = include_str!("../tests/eclipses.tsv").lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect()).collect();
    let (mut worst, mut other) = (0.0f64, vec![]);
    for sun in [true, false] {
        let mine = eclipses(sun, midnight(1901, 1, 1), midnight(2101, 1, 1));
        let theirs: Vec<_> = rows.iter().filter(|r| (r[0] == "S") == sun).collect();
        for e in mine.iter().filter(|e| !theirs.iter().any(|r| (e.at - jd(r[1], r[2])).abs() < 0.1)) {
            other.push(format!("{:?} at {:?} is not in the catalogue", e.kind, civil(e.at, 1)));
        }
        for r in theirs {
            let Some(e) = mine.iter().find(|e| (e.at - jd(r[1], r[2])).abs() < 0.1) else { other.push(format!("{r:?} is not found")); continue };
            let s = (e.at - jd(r[1], r[2])) * 86400.0;
            worst = worst.max(s.abs());
            let kind = match e.kind { Kind::Partial => "P", Kind::Annular => "A", Kind::Total => "T", Kind::Hybrid => "H", Kind::Penumbral => "N" };
            if kind != r[3] { other.push(format!("{} {} is {kind} here and {} there", r[0], r[1], r[3])) }
            if !sun {
                let n = |k: usize| r[k].parse::<f64>().unwrap();
                if (e.deep[0] - n(5)).abs() > 0.01 || (e.deep[1] - n(4)).abs() > 0.01 { other.push(format!("{r:?} {:?}", e.deep)) }
            }
        }
    }
    println!("at most {worst:.0} s off");
    assert!(worst < 60.0);
    assert!(other.is_empty(), "{other:#?}");
}

/// tests/almanac.tsv: pages of the US Naval Observatory, in universal time to the minute.
#[test]
fn the_pages_of_the_almanac() {
    let (mut worst, mut n, mut far) = ([0.0f64; 5], 0, vec![]);
    // How fast the Earth will turn nobody knows: for the end of the century the two foretell clocks a minute apart
    let late = |day: &str| if *day > *"2050" { 1.0 } else { 0.0 };
    for r in include_str!("../tests/almanac.tsv").lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect::<Vec<_>>()) {
        let mut check = |k: usize, mine: f64, theirs: f64, most: f64| {
            let m = off(mine, theirs);
            worst[k] = worst[k].max(m.abs());
            n += 1;
            if m.abs() > most { far.push(format!("{r:?} is {m:.2} min off")) }
        };
        match r[0] {
            "P" => { let t = jd(r[1], r[2]); let k = ["new moon", "first quarter", "full moon", "last quarter"].iter().position(|p| *p == r[3]).unwrap(); check(0, universal(phase(k, even(t - 3.0))), t, 1.0 + late(r[1])) }
            "Y" => {
                let t = jd(r[1], r[2]);
                let y = r[1][..4].parse().unwrap();
                let k = match r[3] { "Equinox" => if r[1][5..7] == *"03" { 0 } else { 2 }, "Solstice" => if r[1][5..7] == *"06" { 1 } else { 3 }, _ => continue };
                check(1, universal(season(k, y)), t, 1.0 + late(r[1]))
            }
            "D" => {
                let s = Spot { lat: r[1].parse().unwrap(), lon: r[2].parse().unwrap() };
                let from = jd(r[3], "0:00");
                for (b, col) in [(Body::Sun, 4), (Body::Moon, 5)] {
                    let sky = passes(b, s, None, from, from + 1.0);
                    let dusk = passes(b, s, Some(-6.0), from, from + 1.0);
                    for x in r[col].split(' ').filter_map(|x| x.split_once('=')).filter(|x| x.1.contains(':')) {
                        let t = jd(r[3], x.1);
                        let near = |v: &[(f64, bool)], up: bool| v.iter().filter(|x| x.1 == up).map(|x| x.0).min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs())).unwrap_or_else(|| panic!("{r:?} has a {} that is not found", x.0));
                        let mine = match x.0 {
                            "Rise" => near(&sky, true),
                            "Set" => near(&sky, false),
                            "Begin_Civil_Twilight" => near(&dusk, true),
                            "End_Civil_Twilight" => near(&dusk, false),
                            "Upper_Transit" => match highest(b, s, from - 0.01, from + 1.01) { Some(x) => x.0, None => continue },
                            _ => continue,
                        };
                        // Where the body crosses the horizon at a flat angle, a minute of time is a little of height
                        let steep = 90.0 - s.lat.abs() > 30.0;
                        check(if b == Body::Sun { 2 } else { 3 }, mine, t, if steep { 1.0 } else { 3.0 });
                    }
                }
            }
            "E" => {
                let s = Spot { lat: r[2].parse().unwrap(), lon: r[3].parse().unwrap() };
                let from = jd(r[1], "0:00");
                let e = eclipses(true, from - 1.0, from + 2.0);
                let Some([a, m, z]) = e.first().and_then(|e| local(e, s)) else { panic!("{r:?} is not found") };
                for x in r[7].split(' ').filter_map(|x| x.split_once('=')) {
                    let mine = match x.0 { "Eclipse_Begins" => a, "Maximum_Eclipse" => m, "Eclipse_Ends" => z, _ => continue };
                    let (d, t) = x.1.split_once('/').unwrap();
                    check(4, mine, jd(&format!("{}-{d}", r[1].rsplit_once('-').unwrap().0), t), 0.5);
                }
                let part = 100.0 * covered(discs(s, m));
                assert!((part - r[5].trim_end_matches('%').parse::<f64>().unwrap()).abs() < 0.3, "{r:?} {part}");
            }
            _ => {}
        }
    }
    println!("{n} times; at most off, in minutes: phases {:.2}, seasons {:.2}, Sun {:.2}, Moon {:.2}, eclipses at a place {:.2}", worst[0], worst[1], worst[2], worst[3], worst[4]);
    assert!(far.is_empty(), "{far:#?}");
}

/// tests/horizons.tsv: the Sun, the Moon and the planets as JPL Horizons has them, seen from the middle of the Earth.
#[test]
fn the_places_of_the_planets() {
    let mut worst = std::collections::BTreeMap::new();
    for r in include_str!("../tests/horizons.tsv").lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect::<Vec<_>>()) {
        let (b, tt) = (crate::place::body(r[2]).unwrap(), jd(r[1], "0:00"));
        let n = |k: usize| r[k].parse::<f64>().unwrap();
        let v = equator(seen(b, tt), tt);
        let off = apart(v, polar(n(3).to_radians(), n(4).to_radians(), 1.0)) / SEC;
        let far = (far(b, tt) / n(5) - 1.0).abs();
        let w = worst.entry(r[2]).or_insert([0.0f64; 2]);
        *w = [w[0].max(off), w[1].max(far)];
        // JPL counts the way of the Earth in the 1.3 seconds of the Moon's light, at most 38 km
        assert!(off < 15.0 && far < if r[2] == "Moon" { 1.2e-4 } else { 3e-5 }, "{r:?} is {off} arc seconds off, and {far} of its distance");
    }
    println!("at most off, in arc seconds and as a part of the distance: {worst:?}");
}
