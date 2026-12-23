//! Bad input gets a sentence, never a panic or a hang; what is written out is well formed.
use quod_expr::parse;
use quod_graphics::*;
use std::time::Instant;

fn go(s: &str) -> Result<Scene, String> {
    draw(&parse(s).unwrap_or_else(|e| panic!("{s}: {}", e.msg)), &Request { detail: 24, ..Request::default() })
}

/// A strict JSON reader that only says where it stopped.
fn json(b: &[u8]) -> Result<(), usize> {
    fn ws(b: &[u8], i: &mut usize) { while *i < b.len() && b" \n\t\r".contains(&b[*i]) { *i += 1 } }
    fn string(b: &[u8], i: &mut usize) -> Result<(), usize> {
        if b.get(*i) != Some(&b'"') { return Err(*i) }
        *i += 1;
        loop {
            match b.get(*i) {
                Some(b'"') => { *i += 1; return Ok(()) }
                Some(b'\\') => { if !b"\"\\/bfnrtu".contains(b.get(*i + 1).ok_or(*i)?) { return Err(*i) } *i += 2 }
                Some(c) if *c >= 32 => *i += 1,
                _ => return Err(*i),
            }
        }
    }
    fn value(b: &[u8], i: &mut usize) -> Result<(), usize> {
        ws(b, i);
        match b.get(*i).ok_or(*i)? {
            b'"' => string(b, i)?,
            c @ (b'{' | b'[') => {
                let (obj, end) = (*c == b'{', if *c == b'{' { b'}' } else { b']' });
                *i += 1;
                ws(b, i);
                if b.get(*i) == Some(&end) { *i += 1; return Ok(()) }
                loop {
                    if obj { ws(b, i); string(b, i)?; ws(b, i); if b.get(*i) != Some(&b':') { return Err(*i) } *i += 1 }
                    value(b, i)?;
                    ws(b, i);
                    match b.get(*i) { Some(b',') => *i += 1, Some(c) if *c == end => { *i += 1; break } _ => return Err(*i) }
                }
            }
            b't' | b'f' | b'n' => { let w = [&b"true"[..], b"false", b"null"].into_iter().find(|w| b[*i..].starts_with(w)).ok_or(*i)?; *i += w.len() }
            _ => { let s = *i; while *i < b.len() && b"+-0123456789.eE".contains(&b[*i]) { *i += 1 } std::str::from_utf8(&b[s..*i]).unwrap().parse::<f64>().ok().filter(|x| x.is_finite()).ok_or(s)?; }
        }
        Ok(())
    }
    let mut i = 0;
    value(b, &mut i)?;
    ws(b, &mut i);
    if i == b.len() { Ok(()) } else { Err(i) }
}
/// Every tag that opens also closes, in order.
fn xml(s: &str) -> Result<(), String> {
    let mut open: Vec<&str> = vec![];
    let mut rest = s;
    while let Some(i) = rest.find('<') {
        let end = rest[i..].find('>').ok_or("unclosed tag")? + i;
        let t = &rest[i + 1..end];
        if t.contains('<') || t.matches('"').count() % 2 == 1 { return Err(format!("bad tag <{t}>")) }
        if let Some(n) = t.strip_prefix('/') { if open.pop() != Some(n) { return Err(format!("unexpected </{n}>")) } }
        else if !t.ends_with('/') { open.push(t.split_whitespace().next().unwrap()) }
        rest = &rest[end + 1..];
    }
    if open.is_empty() { Ok(()) } else { Err(format!("{open:?} left open")) }
}

const GOOD: &[&str] = &[
    "Plot[Sin[x]/x, {x, -9, 9}]", "Plot[{x, x^2}, {x, -1, 1}, PlotLegends -> {\"<a> & \\\"b\\\"\", \"c\"}, PlotLabel -> \"1 < 2\"]", "Plot[Tan[1/x], {x, -1, 1}]", "Plot[{x, x^2}, {x, 0, 1}, Filling -> {1 -> {2}}]",
    "LogPlot[{Exp[x], x^2 + 1}, {x, 0, 10}]", "LogLogPlot[x^3/(1 + x), {x, 1/100, 100}]", "LogLinearPlot[Sin[x], {x, 1, 100}]", "ParametricPlot[{Sin[3 t], Cos[5 t]}, {t, 0, 2 Pi}]", "PolarPlot[1 + Cos[t], {t, 0, 2 Pi}]",
    "ContourPlot[Sin[x] + Cos[y], {x, -5, 5}, {y, -5, 5}]", "ContourPlot[y^2 == x^3 + x^2]", "DensityPlot[1/(x^2 + y^2), {x, -1, 1}, {y, -1, 1}]", "RegionPlot[{x^2 + y^2 < 1, x > y}, {x, -2, 2}, {y, -2, 2}]",
    "VectorPlot[{1/x, y}, {x, -1, 1}, {y, -1, 1}]", "StreamPlot[{y, -Sin[x]}, {x, -6, 6}, {y, -4, 4}]", "ListPlot[{1, 2, Pi, Sqrt[2]}]", "ListLinePlot[{{1, 4, 9}, {2, 3, 5}}]", "ListPlot[{{1, 2}, {3, 4}}, Joined -> True]", "ListLogPlot[{1, 10, 100}]",
    "BarChart[{{3, 5}, {4, 2}}, ChartLabels -> {\"A\", \"B\"}]", "BarChart[{1, -2}, BarOrigin -> Left]", "Histogram[{1, 2, 2, 3, 5}, 3]", "BoxWhiskerChart[{{1, 2, 3, 4, 50}, {2, 3, 4}}]",
    "Plot3D[Sin[x y], {x, -2, 2}, {y, -2, 2}]", "Plot3D[{x, y}, {x, 0, 1}, {y, 0, 1}]", "ParametricPlot3D[{Cos[t], Sin[t], t}, {t, 0, 9}]", "ParametricPlot3D[{u, v, u v}, {u, 0, 1}, {v, 0, 1}]", "ContourPlot3D[x^2 + y^2 + z^2 == 1, {x, -2, 2}, {y, -2, 2}, {z, -2, 2}]",
    "RevolutionPlot3D[x^2, {x, 0, 1}]", "SphericalPlot3D[1, {t, 0, Pi}, {p, 0, 2 Pi}]", "ListPointPlot3D[{{0, 0, 0}, {1, 2, 3}}]", "Graphics[{Red, Circle[{0, 0}, 1], Text[\"a<b\", {0, 0}], Arrow[{{0, 0}, {1, 1}}]}]", "Graphics3D[{Sphere[{0, 0, 0}, 1], Cuboid[{1, 1, 1}, {2, 2, 2}]}]",
    "Show[Plot[x, {x, 0, 1}], ListPlot[{{0, 1}}]]", "Manipulate[Plot[a x, {x, 0, 1}], {a, 0, 5}, {b, {1, 2}}]",
];
#[test]
fn every_picture_writes_good_json_and_svg() {
    for s in GOOD {
        let d = go(s).unwrap_or_else(|e| panic!("{s}: {e}"));
        let j = d.json();
        assert!(json(j.as_bytes()).is_ok(), "{s}: bad JSON near {:?}", &j[json(j.as_bytes()).unwrap_err().saturating_sub(30)..].chars().take(60).collect::<String>());
        for theme in [Theme::Light, Theme::Dark, Theme::Auto] {
            let v = d.svg(&Options { width: 360.0, height: 260.0, theme, ..Options::default() });
            xml(&v).unwrap_or_else(|e| panic!("{s}: {e}"));
            // numbers only: the base64 of a picture may spell anything
            let plain: String = v.split("base64,").enumerate().map(|(i, p)| if i == 0 { p } else { &p[p.find('"').unwrap()..] }).collect();
            assert!(!plain.contains("NaN") && !plain.contains("inf"), "{s}");
        }
        assert!(!d.status.reason.is_empty() && !d.status.reason.ends_with('.'));
        d.table();
    }
}
#[test]
fn bad_input_gets_a_reason() {
    for s in [
        "Plot[]", "Plot[x, {x, 1, 1}]", "Plot[x, {x, 2, 1}]", "Plot[x y, {x, 0, 1}]", "Plot[foo[x], {x, 0, 1}]", "Plot[Sin[x, 2], {x, 0, 1}]", "Plot[Sqrt[-1 - x^2], {x, 0, 1}]", "Plot[x, {x, 0, Infinity}]", "Plot[x, {x, 0, 1}, Foo -> 1]",
        "Plot[{}, {x, 0, 1}]", "Plot[x, {x, 10^20, 10^20 + 1}]", "Plot[x, {3, 0, 1}]", "LogLogPlot[x, {x, -2, -1}]", "ParametricPlot[t, {t, 0, 1}]", "ParametricPlot[{t, t, t, t}, {t, 0, 1}]", "ContourPlot[x == x]", "ContourPlot[x^2 + y^2 == -1]", "RegionPlot[x == y, {x, 0, 1}, {y, 0, 1}]",
        "RegionPlot[x > 5 && x < 3, {x, 0, 9}, {y, 0, 9}]", "VectorPlot[x, {x, 0, 1}, {y, 0, 1}]", "VectorPlot[{0, 0}, {x, 0, 1}, {y, 0, 1}]", "StreamPlot[{0, 0}, {x, 0, 1}, {y, 0, 1}]", "ListPlot[{}]", "ListPlot[{1, \"a\"}]", "ListPlot[5]", "BarChart[{}]", "Histogram[{}]", "Histogram[{1, 2}, 0]", "BoxWhiskerChart[{}]",
        "Plot3D[x, {x, 0, 1}]", "Plot3D[Log[-1 - x^2], {x, 0, 1}, {y, 0, 1}]", "ContourPlot3D[x^2 + y^2 + z^2 == -1, {x, -1, 1}, {y, -1, 1}, {z, -1, 1}]", "Graphics[Foo[1]]", "Graphics[{}]", "Show[]", "Show[Plot[x, {x, 0, 1}], Plot3D[x, {x, 0, 1}, {y, 0, 1}]]", "Manipulate[x]", "Manipulate[Plot[x, {x, 0, 1}], {a}]", "Solve[x == 1, x]", "x + 1",
    ] {
        let e = match go(s) { Err(e) => e, Ok(_) => panic!("{s} was drawn") };
        assert!(e.len() > 12 && e.chars().next().unwrap().is_uppercase() || e.contains(' '), "{s}: {e}");
    }
}
#[test]
fn hostile_formulas_come_back_in_time() {
    for s in [
        "Plot[Sin[10^9 x], {x, 0, 1}]", "Plot[Tan[1/x] Floor[1/x], {x, -1, 1}]", "Plot[Mod[10^6 x, 1], {x, 0, 1}]", "Plot[Sin[Exp[x]], {x, 0, 40}]", "Plot[Gamma[Gamma[x]], {x, -4, 4}]", "Plot[x^x^x, {x, -3, 3}]",
        "ContourPlot[Sin[100 x y] == Cos[70 x], {x, -5, 5}, {y, -5, 5}]", "ContourPlot[Floor[x y] == 0]", "RegionPlot[Sin[50 x y] > 0, {x, -5, 5}, {y, -5, 5}]", "Plot3D[Tan[x y], {x, -9, 9}, {y, -9, 9}]", "ContourPlot3D[Sin[9 x y z] == 0, {x, -3, 3}, {y, -3, 3}, {z, -3, 3}]",
        "StreamPlot[{1/x, 10^9 y}, {x, -1, 1}, {y, -1, 1}]", "ParametricPlot[{Tan[99 t], Sin[1/t]}, {t, 0, 9}]", "ContourPlot[Sin[1000 x] + Cos[999 y], {x, -9, 9}, {y, -9, 9}]",
    ] {
        let t = Instant::now();
        if let Ok(d) = go(s) { assert!(json(d.json().as_bytes()).is_ok(), "{s}"); }
        // generous, for a slow shared machine and an unoptimised build
        assert!(t.elapsed().as_secs_f64() < 12.0, "{s} took {:?}", t.elapsed());
    }
}
#[test]
fn random_formulas_never_panic() {
    let mut x = 0x2545_f491_4f6c_dd1du64;
    let mut pick = |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % n as u64) as usize };
    fn grow(d: usize, v: &[&str], pick: &mut dyn FnMut(usize) -> usize) -> String {
        if d == 0 || pick(5) == 0 { return match pick(6) { 0 => "0".into(), 1 => "2".into(), 2 => "(-1/3)".into(), 3 => "Pi".into(), _ => v[pick(v.len())].to_string() } }
        let mut g = |d| grow(d, v, &mut *pick);
        let (a, b) = (g(d - 1), g(d - 1));
        match pick(22) {
            0 | 1 => format!("({a} + {b})"), 2 | 3 => format!("({a} * {b})"), 4 => format!("({a} / {b})"), 5 => format!("({a})^({b})"), 6 => format!("({a})^2"), 7 => format!("({a} - {b})"),
            8 => format!("If[{a} < {b}, {a}, 1]"), 9 => format!("Max[{a}, {b}]"), 10 => format!("Mod[{a}, {b}]"),
            n => format!("{}[{a}]", ["Sin", "Cos", "Tan", "Exp", "Log", "Sqrt", "Abs", "Floor", "Gamma", "ArcSin", "Erf"][n - 11]),
        }
    }
    let mut drawn = 0;
    for i in 0..60 {
        let s = match i % 4 {
            0 | 1 => format!("Plot[{}, {{x, -3, 3}}]", grow(4, &["x"], &mut pick)),
            2 => format!("Plot[{}, x]", grow(3, &["x"], &mut pick)),
            _ => format!("ContourPlot[{} == {}, {{x, -2, 2}}, {{y, -2, 2}}]", grow(3, &["x", "y"], &mut pick), grow(2, &["x", "y"], &mut pick)),
        };
        if let Ok(d) = go(&s) {
            assert!(json(d.json().as_bytes()).is_ok(), "{s}");
            xml(&d.svg(&Options::default())).unwrap_or_else(|e| panic!("{s}: {e}"));
            drawn += 1;
        }
    }
    assert!(drawn > 20, "{drawn}");
}
#[test]
fn views_parameters_and_controls() {
    let e = parse("Manipulate[Plot[a Sin[b x], {x, 0, 10}], {a, 1, 3}, {{b, 2, \"speed\"}, {1, 2, 5}}]").unwrap();
    let s = draw(&e, &Request { x: Some((2.0, 3.0)), y: Some((-1.0, 4.0)), params: vec![("a".into(), 2.0), ("b".into(), 2.0)], ..Request::default() }).unwrap();
    let View::Flat(f) = &s.view else { panic!() };
    assert_eq!([f.x.lo, f.x.hi, f.y.lo, f.y.hi], [2.0, 3.0, -1.0, 4.0]);
    assert_eq!(s.controls.len(), 2);
    // b is the third choice, 5: 2 Sin[5 x] peaks at 2 near x = Pi/10 + 4 Pi/5 = 2.827
    let m = f.features.iter().find(|f| f.kind == Kind::Max).unwrap();
    assert!((m.x - 2.827_433_388_230_813_8).abs() < 1e-9 && (m.y - 2.0).abs() < 1e-9, "{m:?}");
    let v = overview(&parse("x^2 - 2").unwrap(), &quod_expr::Expr::sym("x"), &Request::default()).unwrap();
    assert_eq!(v.len(), 2);
}
#[test]
fn outside_functions_are_estimates() {
    // the third Bessel function of an integer is far from here; a stand-in does for the test
    fn f(a: &[f64]) -> f64 { a[0].sin() }
    let ext = vec![Ext { name: "Wave", arity: 1, f, iv: None }];
    let s = draw(&parse("Plot[Wave[x], {x, 1, 4}]").unwrap(), &Request { ext, ..Request::default() }).unwrap();
    assert_eq!(s.status.grade, Grade::Estimate);
    let View::Flat(f) = &s.view else { panic!() };
    assert!(f.features.iter().any(|f| f.kind == Kind::Root && (f.x - std::f64::consts::PI).abs() < 1e-9 && f.grade == Grade::Estimate));
}

// ---------- the PNG writer, checked by an independent reader ----------
struct In<'a> { d: &'a [u8], at: usize }
impl In<'_> {
    fn bit(&mut self) -> u32 { let b = self.d[self.at >> 3] >> (self.at & 7) & 1; self.at += 1; b as u32 }
    fn bits(&mut self, n: u32) -> u32 { (0..n).fold(0, |v, i| v | self.bit() << i) }
    /// Decode one symbol by counting codes of each length (as in Mark Adler's puff).
    fn sym(&mut self, len: &[u8]) -> usize {
        let (mut code, mut first) = (0i64, 0i64);
        for l in 1..16u8 {
            code |= self.bit() as i64;
            let n = len.iter().filter(|x| **x == l).count() as i64;
            if code - first < n { return len.iter().enumerate().filter(|x| *x.1 == l).nth((code - first) as usize).unwrap().0 }
            first = (first + n) << 1;
            code <<= 1;
        }
        panic!("no such code")
    }
}
fn inflate(z: &[u8]) -> Vec<u8> {
    const L: [usize; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
    const LX: [u32; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
    const D: [usize; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
    let mut i = In { d: &z[2..], at: 0 };
    let mut out: Vec<u8> = vec![];
    loop {
        let last = i.bit() == 1;
        assert_eq!(i.bits(2), 2);
        let (nl, nd, nc) = (i.bits(5) as usize + 257, i.bits(5) as usize + 1, i.bits(4) as usize + 4);
        let mut lc = [0u8; 19];
        for k in [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15].into_iter().take(nc) { lc[k] = i.bits(3) as u8 }
        let mut len = vec![];
        while len.len() < nl + nd {
            match i.sym(&lc) { 17 => { let n = 3 + i.bits(3); len.extend((0..n).map(|_| 0)) } 18 => { let n = 11 + i.bits(7); len.extend((0..n).map(|_| 0)) } 16 => panic!("unused"), s => len.push(s as u8) }
        }
        let (ll, ld) = len.split_at(nl);
        loop {
            match i.sym(ll) {
                256 => break,
                s if s < 256 => out.push(s as u8),
                s => { let n = L[s - 257] + i.bits(LX[s - 257]) as usize; let c = i.sym(ld); let d = D[c] + i.bits((c as u32 / 2).saturating_sub(1)) as usize; for _ in 0..n { out.push(out[out.len() - d]) } }
            }
        }
        if last { break }
    }
    let (a, b) = out.iter().fold((1u32, 0u32), |(a, b), x| { let a = (a + *x as u32) % 65521; (a, (b + a) % 65521) });
    assert_eq!(z[z.len() - 4..], (b << 16 | a).to_be_bytes());
    out
}
#[test]
fn png_round_trip() {
    let mut x = 1u32;
    let mut noise = || { x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (x >> 24) as u8 };
    for d in [vec![], vec![7], vec![0; 5000], (0..40_000).map(|i| (i / 97) as u8).collect::<Vec<_>>(), (0..90_000).map(|_| noise()).collect()] { assert_eq!(inflate(&png::deflate(&d)), d) }
    // a picture with every filter's favourite pattern
    let (w, h) = (37, 29);
    let px: Vec<[u8; 4]> = (0..w * h).map(|i| { let (a, b) = (i % w, i / w); [(a * 7) as u8, (b * 9) as u8, (a * b) as u8, if b > 20 { noise() } else { 255 }] }).collect();
    let p = png::rgba(w, h, &px);
    let at = p.windows(4).position(|w| w == b"IDAT").unwrap();
    let n = u32::from_be_bytes(p[at - 4..at].try_into().unwrap()) as usize;
    let raw = inflate(&p[at + 4..at + 4 + n]);
    let mut prev = vec![0u8; w * 4];
    let mut got = vec![];
    for r in raw.chunks(w * 4 + 1) {
        let mut row = r[1..].to_vec();
        for i in 0..row.len() {
            let (a, b, c) = (if i < 4 { 0 } else { row[i - 4] } as i32, prev[i] as i32, if i < 4 { 0 } else { prev[i - 4] } as i32);
            let q = match r[0] { 0 => 0, 1 => a, 2 => b, 4 => { let p = a + b - c; [a, b, c].into_iter().min_by_key(|v| (p - v).abs()).unwrap() } f => panic!("filter {f}") };
            row[i] = row[i].wrapping_add(q as u8);
        }
        got.extend(row.chunks(4).map(|c| [c[0], c[1], c[2], c[3]]));
        prev = row;
    }
    assert_eq!(got, px);
}
