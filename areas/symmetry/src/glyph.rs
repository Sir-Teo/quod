//! Letters and digits as strokes, in the plain form that is taught at school: which symmetry they have is then read off the
//! drawing, and the drawing is what the page shows.
use std::f64::consts::PI;

pub type P = [f64; 2];
pub type Path = Vec<P>;

/// A piece of an ellipse, from one angle to another in degrees. The steps are even, so that a mirror image has the same ones.
pub fn arc(at: P, r: P, from: f64, to: f64) -> Path {
    let n = ((to - from).abs() / 7.5).round().max(1.0) as usize;
    (0..=n).map(|k| (from + (to - from) * k as f64 / n as f64) * PI / 180.0).map(|w| [at[0] + r[0] * w.cos(), at[1] + r[1] * w.sin()]).collect()
}
fn l(p: &[P]) -> Path {
    p.to_vec()
}
fn turned(v: &[Path], f: impl Fn(P) -> P) -> Vec<Path> {
    v.iter().map(|p| p.iter().map(|p| f(*p)).collect()).collect()
}
/// How wide it is, and its strokes, in a frame that is 6 high.
pub fn glyph(c: char) -> Option<(f64, Vec<Path>)> {
    let bowl = |y: f64| vec![l(&[[0., y + 1.5], [2.4, y + 1.5]]), arc([2.4, y], [1.5, 1.5], 90., -90.), l(&[[2.4, y - 1.5], [0., y - 1.5]])];
    let stem = || l(&[[0., 0.], [0., 6.]]);
    let small = || vec![stem(), arc([1.7, 1.7], [1.7, 1.7], 180., 540.)];
    let six = || vec![arc([1.7, 1.7], [1.7, 1.7], 180., 540.), arc([3.4, 1.7], [3.4, 4.3], 180., 90.)];
    let v = match c {
        'A' => vec![l(&[[0., 0.], [2., 6.], [4., 0.]]), l(&[[2. / 3., 2.], [10. / 3., 2.]])],
        'B' => { let mut v = vec![stem()]; v.extend(bowl(4.5)); v.extend(bowl(1.5).into_iter().skip(1)); v }
        'C' => vec![arc([2., 3.], [2., 3.], 45., 315.)],
        'D' => vec![l(&[[1.5, 6.], [0., 6.], [0., 0.], [1.5, 0.]]), arc([1.5, 3.], [2.5, 3.], 90., -90.)],
        'E' => vec![l(&[[3.6, 6.], [0., 6.], [0., 0.], [3.6, 0.]]), l(&[[0., 3.], [3., 3.]])],
        'F' => vec![l(&[[3.6, 6.], [0., 6.], [0., 0.]]), l(&[[0., 3.], [3., 3.]])],
        'G' => vec![arc([2., 3.], [2., 3.], 45., 360.), l(&[[4., 3.], [2.4, 3.]])],
        'H' => vec![stem(), l(&[[4., 0.], [4., 6.]]), l(&[[0., 3.], [4., 3.]])],
        'I' | '1' => vec![stem()],
        'J' => vec![l(&[[3., 6.], [3., 1.5]]), arc([1.5, 1.5], [1.5, 1.5], 0., -165.)],
        'K' => vec![stem(), l(&[[4., 6.], [0., 3.], [4., 0.]])],
        'L' => vec![l(&[[0., 6.], [0., 0.], [3.6, 0.]])],
        'M' => vec![l(&[[0., 0.], [0., 6.], [2., 2.5], [4., 6.], [4., 0.]])],
        'N' => vec![l(&[[0., 0.], [0., 6.], [4., 0.], [4., 6.]])],
        'O' => vec![arc([2., 3.], [2., 3.], 0., 360.)],
        'P' => { let mut v = vec![stem()]; v.extend(bowl(4.5)); v }
        'Q' => vec![arc([2., 3.], [2., 3.], 0., 360.), l(&[[2.6, 1.6], [4.2, -0.3]])],
        'R' => { let mut v = vec![stem(), l(&[[1.8, 3.], [4., 0.]])]; v.extend(bowl(4.5)); v }
        'S' => vec![arc([2., 4.5], [2., 1.5], 30., 270.), arc([2., 1.5], [2., 1.5], 90., -150.)],
        'T' => vec![l(&[[0., 6.], [4., 6.]]), l(&[[2., 0.], [2., 6.]])],
        'U' => vec![l(&[[0., 6.], [0., 2.]]), arc([2., 2.], [2., 2.], 180., 360.), l(&[[4., 2.], [4., 6.]])],
        'V' => vec![l(&[[0., 6.], [2., 0.], [4., 6.]])],
        'W' => vec![l(&[[0., 6.], [1.2, 0.], [2.5, 4.], [3.8, 0.], [5., 6.]])],
        'X' => vec![l(&[[0., 0.], [4., 6.]]), l(&[[0., 6.], [4., 0.]])],
        'Y' => vec![l(&[[0., 6.], [2., 3.], [4., 6.]]), l(&[[2., 3.], [2., 0.]])],
        'Z' => vec![l(&[[0., 6.], [4., 6.], [0., 0.], [4., 0.]])],
        '0' => vec![arc([1.7, 3.], [1.7, 3.], 0., 360.)],
        '2' => vec![arc([1.8, 4.2], [1.8, 1.8], 165., -30.), l(&[[1.8 + 1.8 * (PI / 6.0).cos(), 3.3], [0., 0.], [3.6, 0.]])],
        '3' => vec![arc([1.8, 4.5], [1.8, 1.5], 150., -90.), arc([1.8, 1.5], [1.8, 1.5], 90., -150.)],
        '4' => vec![l(&[[3., 0.], [3., 6.], [0., 2.], [4., 2.]])],
        '5' => vec![l(&[[3.4, 6.], [0.5, 6.], [0.3, 3.3]]), arc([1.7, 2.], [1.9, 2.], 135., -150.)],
        '6' => six(),
        '7' => vec![l(&[[0., 6.], [3.6, 6.], [1.2, 0.]])],
        '8' => vec![arc([1.7, 4.5], [1.7, 1.5], 0., 360.), arc([1.7, 1.5], [1.7, 1.5], 0., 360.)],
        '9' => turned(&six(), |p| [3.4 - p[0], 6. - p[1]]),
        'b' => small(),
        'd' => turned(&small(), |p| [3.4 - p[0], p[1]]),
        'p' => turned(&small(), |p| [p[0], 3.4 - p[1]]),
        'q' => turned(&small(), |p| [3.4 - p[0], 3.4 - p[1]]),
        'o' => vec![arc([1.7, 1.7], [1.7, 1.7], 0., 360.)],
        ' ' => vec![],
        _ => return None,
    };
    let wide = v.iter().flatten().map(|p| p[0]).fold(0.0, f64::max);
    Some((if c == 'Q' { 4.0 } else if c == ' ' { 1.6 } else { wide }, v))
}
/// Strokes of a whole word, one letter after the other, and how far the next one would begin.
pub fn word(t: &str) -> Option<(Vec<Path>, f64)> {
    let (mut x, mut all) = (0.0, vec![]);
    for c in t.chars() {
        let (w, v) = glyph(c)?;
        all.extend(turned(&v, |p| [p[0] + x, p[1]]));
        x += w + 1.4;
    }
    Some((all, x))
}
