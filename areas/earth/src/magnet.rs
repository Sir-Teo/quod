//! The World Magnetic Model: a sum of spherical harmonics to degree 12, as its technical report describes it.
use quod_area::{pack, Pack};

static MODEL: Pack = pack!("wmm.txt");
/// North, east and down in nT at a latitude, longitude, height above the ellipsoid in km, and year such as 2026.5.
pub fn field(lat: f64, lon: f64, h: f64, year: f64) -> [f64; 3] {
    const N: usize = 13;
    let (mut g, mut k) = ([[0.0; N]; N], [[0.0; N]; N]);
    for l in MODEL.text().lines().filter(|l| !l.starts_with('#')) {
        let v: Vec<f64> = l.split(' ').filter_map(|x| x.parse().ok()).collect();
        if let [n, m, a, b, da, db] = v[..] {
            let (n, m, t) = (n as usize, m as usize, year - 2025.0);
            if n < N && m < N { (g[n][m], k[n][m]) = (a + t * da, b + t * db) }
        }
    }
    // Close to a pole the east would be divided by 0
    let b = lat.clamp(-89.99999, 89.99999).to_radians();
    let (a, e2) = (6378.137, 0.006_694_379_990_141_317);
    let c = a / (1.0 - e2 * b.sin().powi(2)).sqrt();
    let (p, z) = ((c + h) * b.cos(), (c * (1.0 - e2) + h) * b.sin());
    let r = p.hypot(z);
    // The angle from the pole, on the sphere
    let (s, x) = (p / r, z / r);
    // Legendre functions with Schmidt's factors, and their slopes along the angle
    let (mut f, mut d) = ([[0.0; N]; N], [[0.0; N]; N]);
    f[0][0] = 1.0;
    for n in 1..N {
        for m in 0..=n {
            let (nf, mf) = (n as f64, m as f64);
            if n == m {
                let q = if n == 1 { 1.0 } else { ((2.0 * nf - 1.0) / (2.0 * nf)).sqrt() };
                f[n][n] = q * s * f[n - 1][n - 1];
                d[n][n] = q * (s * d[n - 1][n - 1] + x * f[n - 1][n - 1]);
            } else {
                let q = (nf * nf - mf * mf).sqrt();
                let (l, u) = ((2.0 * nf - 1.0) / q, if n > m + 1 { ((nf - 1.0).powi(2) - mf * mf).sqrt() / q } else { 0.0 });
                let (f2, d2) = if n > 1 { (f[n - 2][m], d[n - 2][m]) } else { (0.0, 0.0) };
                f[n][m] = l * x * f[n - 1][m] - u * f2;
                d[n][m] = l * (x * d[n - 1][m] - s * f[n - 1][m]) - u * d2;
            }
        }
    }
    let o = lon.to_radians();
    let (mut north, mut east, mut down) = (0.0, 0.0, 0.0);
    for n in 1..N {
        let q = (6371.2 / r).powi(n as i32 + 2);
        for m in 0..=n {
            let (si, co) = (m as f64 * o).sin_cos();
            let v = g[n][m] * co + k[n][m] * si;
            north += q * v * d[n][m];
            east += q * m as f64 * (g[n][m] * si - k[n][m] * co) * f[n][m] / s;
            down -= q * (n as f64 + 1.0) * v * f[n][m];
        }
    }
    // From the sphere back to the ellipsoid
    let (si, co) = (x.asin() - b).sin_cos();
    [north * co - down * si, east, north * si + down * co]
}
#[cfg(test)]
mod tests {
    /// Year, height, latitude, longitude, and north, east, down: lines of WMM2025_TestValues.txt.
    const PUBLISHED: [[f64; 7]; 8] = [
        [2025.0, 28.0, 89.0, -121.0, -255.388723, -1482.460628, 56194.288771], [2025.0, 65.0, 43.0, 93.0, 24299.852822, 210.517066, 50037.923998], [2025.0, 51.0, -33.0, 109.0, 21737.778822, -2090.274098, -52710.003920],
        [2025.5, 8.0, -66.0, 17.0, 15201.438652, -9925.501123, -30881.123197], [2026.0, 33.0, -3.0, -147.0, 30514.086409, 5221.840663, -1146.978999], [2026.0, 83.0, 86.0, -46.0, 2582.099403, -1527.839829, 54279.308437],
        [2026.5, 12.0, -79.0, 115.0, -9613.650418, -8785.714482, -58104.306533], [2027.0, 67.0, 72.0, -115.0, 4883.287833, 1192.857435, 55689.615237],
    ];
    #[test]
    fn as_published() {
        for [year, h, lat, lon, x, y, z] in PUBLISHED {
            for (a, b) in super::field(lat, lon, h, year).into_iter().zip([x, y, z]) { assert!((a - b).abs() < 1e-3, "{lat} {lon}: {a} for {b}") }
        }
    }
}
