//! Constructions worked out: the same steps over three kinds of numbers. Machine numbers draw the picture, fractions try a
//! statement on exact positions, and expressions give exact answers with roots.
use quod_area::{say, Cx, No, Say, Stop, R};
use quod_expr::Expr;
use quod_num::Rat;

pub enum Bad {
    /// This position has no such thing: two parallel lines that should meet
    None(Say),
    /// A root that is no fraction
    Root,
    Stop(Stop),
}
impl From<Stop> for Bad {
    fn from(s: Stop) -> Bad {
        Bad::Stop(s)
    }
}
pub type G<T> = Result<T, Bad>;
pub fn none<T>(s: impl Into<Say>) -> G<T> {
    Err(Bad::None(s.into()))
}
pub trait Field {
    type N: Clone;
    fn of(&mut self, e: &Expr) -> G<Self::N>;
    fn frac(&mut self, a: i64, b: i64) -> Self::N;
    fn add(&mut self, a: &Self::N, b: &Self::N) -> G<Self::N>;
    fn sub(&mut self, a: &Self::N, b: &Self::N) -> G<Self::N>;
    fn mul(&mut self, a: &Self::N, b: &Self::N) -> G<Self::N>;
    /// `b` is not 0
    fn div(&mut self, a: &Self::N, b: &Self::N) -> G<Self::N>;
    fn root(&mut self, a: &Self::N) -> G<Self::N>;
    fn sign(&mut self, a: &Self::N) -> G<i32>;
    /// Cosine and sine of an angle in degrees
    fn turn(&mut self, degrees: &Self::N) -> G<[Self::N; 2]>;
}

pub struct Machine;
impl Field for Machine {
    type N = f64;
    fn of(&mut self, e: &Expr) -> G<f64> {
        fn value(e: &Expr) -> Option<f64> {
            if let Some(x) = quod_area::draw::num(e) { return Some(x) }
            let a: Vec<f64> = e.args().iter().map(value).collect::<Option<_>>()?;
            match (e.head_name(), &a[..]) {
                (Some("Plus"), a) => Some(a.iter().sum()),
                (Some("Times"), a) => Some(a.iter().product()),
                (Some("Power"), [a, b]) => Some(a.powf(*b)),
                (Some("Sqrt"), [a]) => Some(a.sqrt()),
                _ if e.is_sym("Pi") => Some(std::f64::consts::PI),
                _ if e.is_sym("E") => Some(std::f64::consts::E),
                _ => None,
            }
        }
        value(e).filter(|x| x.is_finite()).map_or_else(|| none(say!("{e} is no number", e)), Ok)
    }
    fn frac(&mut self, a: i64, b: i64) -> f64 {
        a as f64 / b as f64
    }
    fn add(&mut self, a: &f64, b: &f64) -> G<f64> {
        Ok(a + b)
    }
    fn sub(&mut self, a: &f64, b: &f64) -> G<f64> {
        Ok(a - b)
    }
    fn mul(&mut self, a: &f64, b: &f64) -> G<f64> {
        Ok(a * b)
    }
    fn div(&mut self, a: &f64, b: &f64) -> G<f64> {
        Ok(a / b)
    }
    fn root(&mut self, a: &f64) -> G<f64> {
        Ok(a.max(0.0).sqrt())
    }
    fn sign(&mut self, a: &f64) -> G<i32> {
        Ok(if a.abs() < 1e-10 { 0 } else if *a > 0.0 { 1 } else { -1 })
    }
    fn turn(&mut self, d: &f64) -> G<[f64; 2]> {
        let t = d.to_radians();
        Ok([t.cos(), t.sin()])
    }
}
pub struct Fractions;
impl Field for Fractions {
    type N = Rat;
    fn of(&mut self, e: &Expr) -> G<Rat> {
        e.as_rat().map_or(Err(Bad::Root), Ok)
    }
    fn frac(&mut self, a: i64, b: i64) -> Rat {
        Rat::frac(a, b)
    }
    fn add(&mut self, a: &Rat, b: &Rat) -> G<Rat> {
        Ok(a + b)
    }
    fn sub(&mut self, a: &Rat, b: &Rat) -> G<Rat> {
        Ok(a - b)
    }
    fn mul(&mut self, a: &Rat, b: &Rat) -> G<Rat> {
        Ok(a * b)
    }
    fn div(&mut self, a: &Rat, b: &Rat) -> G<Rat> {
        if b.is_zero() { Err(Bad::Root) } else { Ok(a / b) }
    }
    fn root(&mut self, a: &Rat) -> G<Rat> {
        let one = |n: &quod_num::Int| { let r = n.to_i64().filter(|n| *n >= 0 && *n < 1 << 52)?; let s = (r as f64).sqrt().round() as i64; (s * s == r).then_some(s) };
        match (one(a.num()), one(a.den())) { (Some(p), Some(q)) => Ok(Rat::frac(p, q)), _ => Err(Bad::Root) }
    }
    fn sign(&mut self, a: &Rat) -> G<i32> {
        Ok(if a.is_zero() { 0 } else if a.is_neg() { -1 } else { 1 })
    }
    fn turn(&mut self, d: &Rat) -> G<[Rat; 2]> {
        match d.to_i64().map(|d| d.rem_euclid(360)) {
            Some(0) => Ok([1, 0].map(Rat::from)),
            Some(90) => Ok([0, 1].map(Rat::from)),
            Some(180) => Ok([-1, 0].map(Rat::from)),
            Some(270) => Ok([0, -1].map(Rat::from)),
            _ => Err(Bad::Root),
        }
    }
}
/// Exact values, with roots, by the kernel.
pub struct Exact<'a, 'b>(pub &'a mut Cx<'b>);
impl Exact<'_, '_> {
    fn call(&mut self, head: &str, a: Vec<Expr>) -> G<Expr> {
        Ok(self.0.value(&Expr::call(head, a))?)
    }
}
impl Field for Exact<'_, '_> {
    type N = Expr;
    fn of(&mut self, e: &Expr) -> G<Expr> {
        Ok(e.clone())
    }
    fn frac(&mut self, a: i64, b: i64) -> Expr {
        Expr::frac(a, b)
    }
    fn add(&mut self, a: &Expr, b: &Expr) -> G<Expr> {
        self.call("Expand", vec![Expr::call("Plus", vec![a.clone(), b.clone()])])
    }
    fn sub(&mut self, a: &Expr, b: &Expr) -> G<Expr> {
        self.call("Expand", vec![Expr::call("Plus", vec![a.clone(), Expr::call("Times", vec![Expr::from(-1), b.clone()])])])
    }
    fn mul(&mut self, a: &Expr, b: &Expr) -> G<Expr> {
        self.call("Expand", vec![Expr::call("Times", vec![a.clone(), b.clone()])])
    }
    fn div(&mut self, a: &Expr, b: &Expr) -> G<Expr> {
        let e = Expr::call("Times", vec![a.clone(), Expr::call("Power", vec![b.clone(), Expr::from(-1)])]);
        self.call(if a.as_rat().is_some() && b.as_rat().is_some() { "Together" } else { "Simplify" }, vec![e])
    }
    fn root(&mut self, a: &Expr) -> G<Expr> {
        self.call("Sqrt", vec![a.clone()])
    }
    fn sign(&mut self, a: &Expr) -> G<i32> {
        if let Some(r) = a.as_rat() {
            return Fractions.sign(&r);
        }
        for (h, s) in [("Greater", 1), ("Less", -1), ("Equal", 0)] {
            if self.0.decide(&Expr::call(h, vec![a.clone(), Expr::from(0)])) == Some(true) {
                return Ok(s);
            }
        }
        Ok(self.0.refuse(No::Unsupported, "Two of these places are so close together that it cannot be told whether they are the same")?)
    }
    fn turn(&mut self, d: &Expr) -> G<[Expr; 2]> {
        let t = Expr::call("Times", vec![d.clone(), Expr::sym("Pi"), Expr::frac(1, 180)]);
        Ok([self.call("Cos", vec![t.clone()])?, self.call("Sin", vec![t])?])
    }
}

pub type P<N> = [N; 2];
#[derive(Clone)]
pub enum Thing<N> {
    Point(P<N>),
    /// Through a point in a direction. With an end the direction leads to it, and only the part between them is drawn.
    Line { at: P<N>, dir: P<N>, ends: bool },
    /// The middle, the square of the radius, and a place on it
    Circle { at: P<N>, square: N, on: P<N> },
    Area(Vec<P<N>>),
    /// A length or an area
    Number(N),
}
pub fn less<F: Field>(f: &mut F, a: &P<F::N>, b: &P<F::N>) -> G<P<F::N>> {
    Ok([f.sub(&a[0], &b[0])?, f.sub(&a[1], &b[1])?])
}
pub fn dot<F: Field>(f: &mut F, a: &P<F::N>, b: &P<F::N>) -> G<F::N> {
    let (x, y) = (f.mul(&a[0], &b[0])?, f.mul(&a[1], &b[1])?);
    f.add(&x, &y)
}
pub fn cross<F: Field>(f: &mut F, a: &P<F::N>, b: &P<F::N>) -> G<F::N> {
    let (x, y) = (f.mul(&a[0], &b[1])?, f.mul(&a[1], &b[0])?);
    f.sub(&x, &y)
}
/// a + t d
fn along<F: Field>(f: &mut F, a: &P<F::N>, t: &F::N, d: &P<F::N>) -> G<P<F::N>> {
    let (x, y) = (f.mul(t, &d[0])?, f.mul(t, &d[1])?);
    Ok([f.add(&a[0], &x)?, f.add(&a[1], &y)?])
}
fn half<F: Field>(f: &mut F, a: &P<F::N>, b: &P<F::N>) -> G<P<F::N>> {
    let (h, d) = (f.frac(1, 2), less(f, b, a)?);
    along(f, a, &h, &d)
}
fn upright<F: Field>(f: &mut F, d: &P<F::N>) -> G<P<F::N>> {
    let z = f.frac(0, 1);
    Ok([f.sub(&z, &d[1])?, d[0].clone()])
}
pub fn meet<F: Field>(f: &mut F, a: &P<F::N>, d: &P<F::N>, b: &P<F::N>, e: &P<F::N>) -> G<P<F::N>> {
    let w = cross(f, d, e)?;
    if f.sign(&w)? == 0 {
        return none("two lines are parallel and do not meet");
    }
    let off = less(f, b, a)?;
    let t = cross(f, &off, e)?;
    let t = f.div(&t, &w)?;
    along(f, a, &t, d)
}
pub fn foot<F: Field>(f: &mut F, p: &P<F::N>, a: &P<F::N>, d: &P<F::N>) -> G<P<F::N>> {
    let (off, n) = (less(f, p, a)?, dot(f, d, d)?);
    let t = dot(f, &off, d)?;
    let t = f.div(&t, &n)?;
    along(f, a, &t, d)
}
/// Where a line meets a circle: the crossing that comes first along the line, or the second.
fn pierce<F: Field>(f: &mut F, a: &P<F::N>, d: &P<F::N>, o: &P<F::N>, square: &F::N, second: bool) -> G<P<F::N>> {
    let off = less(f, a, o)?;
    let (n, b, c) = (dot(f, d, d)?, dot(f, d, &off)?, dot(f, &off, &off)?);
    let c = f.sub(&c, square)?;
    let (b2, nc) = (f.mul(&b, &b)?, f.mul(&n, &c)?);
    let q = f.sub(&b2, &nc)?;
    if f.sign(&q)? < 0 {
        return none("a line passes by a circle and does not meet it");
    }
    let r = f.root(&q)?;
    let z = f.frac(0, 1);
    let b = f.sub(&z, &b)?;
    let t = if second { f.add(&b, &r)? } else { f.sub(&b, &r)? };
    let t = f.div(&t, &n)?;
    along(f, a, &t, d)
}
/// Where two circles meet: to the left of the way from the first middle to the second one, or to the right.
fn cut<F: Field>(f: &mut F, o: &P<F::N>, r: &F::N, p: &P<F::N>, s: &F::N, second: bool) -> G<P<F::N>> {
    let d = less(f, p, o)?;
    let n = dot(f, &d, &d)?;
    if f.sign(&n)? == 0 {
        return none("two circles have the same middle");
    }
    let (k, two) = (f.sub(r, s)?, f.frac(2, 1));
    let (k, nn) = (f.add(&n, &k)?, f.mul(&two, &n)?);
    let t = f.div(&k, &nn)?;
    let (t2, rn) = (f.mul(&t, &t)?, f.div(r, &n)?);
    let q = f.sub(&rn, &t2)?;
    if f.sign(&q)? < 0 {
        return none("two circles do not meet");
    }
    let h = f.root(&q)?;
    let (at, up) = (along(f, o, &t, &d)?, upright(f, &d)?);
    let z = f.frac(0, 1);
    let h = if second { f.sub(&z, &h)? } else { h };
    along(f, &at, &h, &up)
}
pub fn around<F: Field>(f: &mut F, a: &P<F::N>, b: &P<F::N>, c: &P<F::N>) -> G<P<F::N>> {
    let (m, n) = (half(f, a, b)?, half(f, a, c)?);
    let (d, e) = (less(f, b, a)?, less(f, c, a)?);
    let (d, e) = (upright(f, &d)?, upright(f, &e)?);
    meet(f, &m, &d, &n, &e)
}
/// The direction that halves the angle between two directions
pub fn between<F: Field>(f: &mut F, d: &P<F::N>, e: &P<F::N>) -> G<P<F::N>> {
    let (m, n) = (dot(f, d, d)?, dot(f, e, e)?);
    let (m, n) = (f.root(&m)?, f.root(&n)?);
    let z = f.frac(0, 1);
    let one = along(f, &[z.clone(), z], &n, d)?;
    let v = along(f, &one, &m, e)?;
    let l = dot(f, &v, &v)?;
    // A straight angle: the line stands upright on it
    if f.sign(&l)? == 0 { upright(f, d) } else { Ok(v) }
}
/// Everything with its name, in the order of the steps.
pub struct Scene<N> {
    pub all: Vec<(String, Thing<N>)>,
}
impl<N: Clone> Scene<N> {
    pub fn get(&self, n: &str) -> Option<&Thing<N>> {
        self.all.iter().find(|x| x.0 == n).map(|x| &x.1)
    }
    pub fn point(&self, n: &str) -> G<P<N>> {
        match self.get(n) {
            Some(Thing::Point(p)) => Ok(p.clone()),
            Some(_) => none(say!("{n} is used as a point and is none", n)),
            None => none(say!("{n} is used before it is made", n)),
        }
    }
    /// A line by its name, or by two of its points: `l`, `AB`, `A B`
    pub fn line<F: Field<N = N>>(&self, f: &mut F, n: &str) -> G<(P<N>, P<N>)> {
        match self.get(n) {
            Some(Thing::Line { at, dir, .. }) => return Ok((at.clone(), dir.clone())),
            Some(_) => return none(say!("{n} is used as a line and is none", n)),
            None => {}
        }
        let Some((a, b)) = pair(n, &|n| self.get(n).is_some()) else { return none(say!("{n} is used before it is made", n)) };
        let (a, b) = (self.point(&a)?, self.point(&b)?);
        let d = direction(f, &a, &b)?;
        Ok((a, d))
    }
    pub fn circle(&self, n: &str) -> G<(P<N>, N, P<N>)> {
        match self.get(n) {
            Some(Thing::Circle { at, square, on }) => Ok((at.clone(), square.clone(), on.clone())),
            Some(_) => none(say!("{n} is used as a circle and is none", n)),
            None => none(say!("{n} is used before it is made", n)),
        }
    }
}
/// `AB` as two names of points that there are.
pub fn pair(n: &str, has: &dyn Fn(&str) -> bool) -> Option<(String, String)> {
    n.char_indices().skip(1).map(|(k, _)| (n[..k].trim(), n[k..].trim())).find(|(a, b)| has(a) && has(b)).map(|(a, b)| (a.into(), b.into()))
}
fn direction<F: Field>(f: &mut F, a: &P<F::N>, b: &P<F::N>) -> G<P<F::N>> {
    let d = less(f, b, a)?;
    let n = dot(f, &d, &d)?;
    if f.sign(&n)? == 0 { none("two points are the same, so they do not fix a line") } else { Ok(d) }
}
pub fn build<F: Field>(f: &mut F, steps: &[(String, Expr)]) -> G<Scene<F::N>> {
    let mut s = Scene { all: vec![] };
    for (n, e) in steps {
        let t = one(f, &s, e)?;
        s.all.push((n.clone(), t));
    }
    Ok(s)
}
pub fn one<F: Field>(f: &mut F, s: &Scene<F::N>, e: &Expr) -> G<Thing<F::N>> {
    let a = e.args();
    let Some(kind) = a.first().and_then(Expr::as_str) else {
        let [x, y] = a else { return none(say!("{e} is no step", e)) };
        return Ok(Thing::Point([f.of(x)?, f.of(y)?]));
    };
    let name = |k: usize| a.get(k).and_then(Expr::as_str).unwrap_or("");
    let second = a.last().is_some_and(|l| l.as_str() == Some("second"));
    let line = |at, dir| Ok(Thing::Line { at, dir, ends: false });
    match kind {
        "midpoint" => { let (p, q) = (s.point(name(1))?, s.point(name(2))?); Ok(Thing::Point(half(f, &p, &q)?)) }
        "line" | "segment" => { let (p, q) = (s.point(name(1))?, s.point(name(2))?); let d = direction(f, &p, &q)?; Ok(Thing::Line { at: p, dir: d, ends: kind == "segment" }) }
        "circle" => {
            let at = s.point(name(1))?;
            if a.get(2).is_some_and(|r| r.as_str().is_none()) {
                let r = f.of(&a[2])?;
                if f.sign(&r)? < 1 { return none("the radius of a circle has to be above 0") }
                let on = [f.add(&at[0], &r)?, at[1].clone()];
                return Ok(Thing::Circle { square: f.mul(&r, &r)?, at, on });
            }
            let on = s.point(name(2))?;
            // Three names: around the first point, with the distance of the two others
            let (d, on) = if a.len() > 3 { let to = s.point(name(3))?; let d = direction(f, &on, &to)?; let on = [f.add(&at[0], &d[0])?, f.add(&at[1], &d[1])?]; (d, on) } else { (direction(f, &at, &on)?, on) };
            Ok(Thing::Circle { square: dot(f, &d, &d)?, at, on })
        }
        "circumcircle" | "circumcentre" => {
            let (p, q, r) = (s.point(name(1))?, s.point(name(2))?, s.point(name(3))?);
            let m = match around(f, &p, &q, &r) { Err(Bad::None(_)) => return none("three points lie on one line, so no circle goes through them"), m => m? };
            if kind == "circumcentre" { return Ok(Thing::Point(m)) }
            let d = less(f, &p, &m)?;
            Ok(Thing::Circle { square: dot(f, &d, &d)?, at: m, on: p })
        }
        "incircle" | "incentre" => {
            let (p, q, r) = (s.point(name(1))?, s.point(name(2))?, s.point(name(3))?);
            let (pq, pr, qr) = (direction(f, &p, &q)?, direction(f, &p, &r)?, direction(f, &q, &r)?);
            let w = cross(f, &pq, &pr)?;
            if f.sign(&w)? == 0 { return none("three points lie on one line, so they are no triangle") }
            let mut size = vec![];
            for d in [&qr, &pr, &pq] { let n = dot(f, d, d)?; size.push(f.root(&n)?); }
            let all = f.add(&size[0], &size[1])?;
            let all = f.add(&all, &size[2])?;
            let (t, u) = (f.div(&size[1], &all)?, f.div(&size[2], &all)?);
            let m = along(f, &p, &t, &pq)?;
            let m = along(f, &m, &u, &pr)?;
            if kind == "incentre" { return Ok(Thing::Point(m)) }
            let on = foot(f, &m, &p, &pq)?;
            let d = less(f, &on, &m)?;
            Ok(Thing::Circle { square: dot(f, &d, &d)?, at: m, on })
        }
        "centroid" => {
            let (p, q, r) = (s.point(name(1))?, s.point(name(2))?, s.point(name(3))?);
            let (m, t) = (half(f, &q, &r)?, f.frac(2, 3));
            let d = less(f, &m, &p)?;
            Ok(Thing::Point(along(f, &p, &t, &d)?))
        }
        "orthocentre" => {
            let (p, q, r) = (s.point(name(1))?, s.point(name(2))?, s.point(name(3))?);
            let (d, e) = (direction(f, &q, &r)?, direction(f, &p, &r)?);
            let (d, e) = (upright(f, &d)?, upright(f, &e)?);
            match meet(f, &p, &d, &q, &e) { Err(Bad::None(_)) => none("three points lie on one line, so they are no triangle"), h => Ok(Thing::Point(h?)) }
        }
        "bisector" => { let (p, q) = (s.point(name(1))?, s.point(name(2))?); let d = direction(f, &p, &q)?; let m = half(f, &p, &q)?; let u = upright(f, &d)?; line(m, u) }
        "angle bisector" => {
            let (p, q, r) = (s.point(name(1))?, s.point(name(2))?, s.point(name(3))?);
            let (d, e) = (direction(f, &q, &p)?, direction(f, &q, &r)?);
            let m = between(f, &d, &e)?;
            line(q, m)
        }
        "perpendicular" => { let (_, d) = s.line(f, name(1))?; let p = s.point(name(2))?; let u = upright(f, &d)?; line(p, u) }
        "parallel" => { let (_, d) = s.line(f, name(1))?; let p = s.point(name(2))?; line(p, d) }
        "foot" => { let (p, (b, d)) = (s.point(name(1))?, s.line(f, name(2))?); Ok(Thing::Point(foot(f, &p, &b, &d)?)) }
        "mirror" => {
            let p = s.point(name(1))?;
            let m = if let Some(Thing::Point(m)) = s.get(name(2)) { m.clone() } else { let (b, d) = s.line(f, name(2))?; foot(f, &p, &b, &d)? };
            let (d, two) = (less(f, &m, &p)?, f.frac(2, 1));
            Ok(Thing::Point(along(f, &p, &two, &d)?))
        }
        "turn" => {
            let (p, m, w) = (s.point(name(1))?, s.point(name(2))?, f.of(&a[3])?);
            let ([c, i], d) = (f.turn(&w)?, less(f, &p, &m)?);
            let u = upright(f, &d)?;
            let q = along(f, &m, &c, &d)?;
            Ok(Thing::Point(along(f, &q, &i, &u)?))
        }
        "stretch" => { let (p, m, k) = (s.point(name(1))?, s.point(name(2))?, f.of(&a[3])?); let d = less(f, &p, &m)?; Ok(Thing::Point(along(f, &m, &k, &d)?)) }
        "shift" => { let (p, q, r) = (s.point(name(1))?, s.point(name(2))?, s.point(name(3))?); let d = less(f, &r, &q)?; Ok(Thing::Point([f.add(&p[0], &d[0])?, f.add(&p[1], &d[1])?])) }
        // On a line a part of the way from its first point to its second, on a circle an angle in degrees
        "on" => {
            if let Some(Thing::Circle { at, square, on }) = s.get(name(1)).cloned() {
                let (w, d) = (f.of(&a[2])?, less(f, &on, &at)?);
                let _ = square;
                let ([c, i], u) = (f.turn(&w)?, upright(f, &d)?);
                let q = along(f, &at, &c, &d)?;
                return Ok(Thing::Point(along(f, &q, &i, &u)?));
            }
            let ((b, d), t) = (s.line(f, name(1))?, f.of(&a[2])?);
            Ok(Thing::Point(along(f, &b, &t, &d)?))
        }
        "meet" => {
            let round = |n: &str| matches!(s.get(n), Some(Thing::Circle { .. }));
            match (round(name(1)), round(name(2))) {
                (false, false) => { let ((p, d), (q, e)) = (s.line(f, name(1))?, s.line(f, name(2))?); Ok(Thing::Point(meet(f, &p, &d, &q, &e)?)) }
                (true, true) => { let ((o, r, _), (p, q, _)) = (s.circle(name(1))?, s.circle(name(2))?); Ok(Thing::Point(cut(f, &o, &r, &p, &q, second)?)) }
                (c, _) => { let (l, o) = if c { (2, 1) } else { (1, 2) }; let ((p, d), (o, r, _)) = (s.line(f, name(l))?, s.circle(name(o))?); Ok(Thing::Point(pierce(f, &p, &d, &o, &r, second)?)) }
            }
        }
        // The crossing of a line and a circle that is not this point, which lies on both
        "other" => {
            let ((_, d), (o, _, _), p) = (s.line(f, name(1))?, s.circle(name(2))?, s.point(name(3))?);
            let (off, n, two) = (less(f, &o, &p)?, dot(f, &d, &d)?, f.frac(2, 1));
            let t = dot(f, &off, &d)?;
            let t = f.mul(&two, &t)?;
            let t = f.div(&t, &n)?;
            Ok(Thing::Point(along(f, &p, &t, &d)?))
        }
        "tangent" => {
            let ((o, r, _), p) = (s.circle(name(1))?, s.point(name(2))?);
            let d = less(f, &p, &o)?;
            let n = dot(f, &d, &d)?;
            let off = f.sub(&n, &r)?;
            match f.sign(&off)? {
                0 => { let u = upright(f, &d)?; line(p, u) }
                1 => { let m = half(f, &o, &p)?; let h = less(f, &p, &m)?; let q = dot(f, &h, &h)?; let t = cut(f, &o, &r, &m, &q, second)?; let d = less(f, &t, &p)?; Ok(Thing::Line { at: p, dir: d, ends: false }) }
                _ => none("a point lies inside of the circle, and no tangent goes through it"),
            }
        }
        "polygon" => Ok(Thing::Area((1..a.len()).map(|k| s.point(name(k))).collect::<G<_>>()?)),
        "distance" => { let (p, q) = (s.point(name(1))?, s.point(name(2))?); let d = less(f, &p, &q)?; let n = dot(f, &d, &d)?; Ok(Thing::Number(f.root(&n)?)) }
        "area" => {
            let p = (1..a.len()).map(|k| s.point(name(k))).collect::<G<Vec<_>>>()?;
            let mut all = f.frac(0, 1);
            for k in 0..p.len() { let c = cross(f, &p[k], &p[(k + 1) % p.len()])?; all = f.add(&all, &c)?; }
            let way = if f.sign(&all)? < 0 { -1 } else { 1 };
            let h = f.frac(way, 2);
            Ok(Thing::Number(f.mul(&all, &h)?))
        }
        _ => none(say!("There is no step {kind}", kind)),
    }
}
/// For one place in the language: a position without such a thing is refused with its sentence.
pub fn settle<T>(cx: &Cx, r: G<T>) -> R<T> {
    match r {
        Ok(x) => Ok(x),
        Err(Bad::None(s)) => cx.refuse(No::Undefined, say!("In this position {why}", why = s.text(&|e| e.as_str().map_or_else(|| e.to_string(), str::to_string)))),
        Err(Bad::Root) => cx.refuse(No::Unsupported, "This needs a root that is no fraction"),
        Err(Bad::Stop(s)) => Err(s),
    }
}
