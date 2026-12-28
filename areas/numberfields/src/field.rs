//! Quadratic fields Q(sqrt(d)): discriminant, units, classes counted by forms, how primes split, and the Gaussian integers.
use crate::tool::*;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::{prime, Int, Rat};

/// The n of a + b Sqrt[n], as the kernel writes such numbers: Sqrt[2], I, 3 I 5^(1/2), 1/2 + 1/2 5^(1/2).
fn radicand(e: &Expr) -> Option<Int> {
    // Q(sqrt(4)) arrives as 2: it is let in, so that the answer can say what is wrong with it
    if let Some(r) = e.as_rat() { let n = r.num() * r.den(); return (!n.is_neg()).then(|| &n * &n) }
    if e.is_sym("I") { return Some(i(-1)) }
    if let Some([_, b]) = e.args_of("Complex") { return b.as_rat().filter(|b| !b.is_zero()).map(|_| i(-1)) }
    if let Some([n]) = e.args_of("Sqrt") { return n.as_rat().map(|r| r.num() * r.den()) }
    if let Some([n, k]) = e.args_of("Power") { return k.as_rat().filter(|k| k.den() == &i(2)).and(n.as_rat()).map(|r| r.num() * r.den()) }
    if let Some(v) = e.args_of("Times") {
        let mut n = Int::ONE;
        for x in v { if x.as_rat().is_none() { n = &n * &radicand(x)? } }
        return Some(n);
    }
    match e.args_of("Plus") { Some([a, b]) if a.as_rat().is_some() => radicand(b), _ => None }
}
pub fn is_field(e: &Expr) -> bool {
    radicand(e).is_some()
}
pub fn said(e: &Expr) -> String {
    match radicand(e) { Some(n) if root(&n).is_some() => "Q".into(), Some(n) if n == i(-1) => "Q(i)".into(), Some(n) => format!("Q(√{})", if n.is_neg() { format!("({n})") } else { n.to_string() }), None => e.to_string() }
}
/// Q(sqrt(d)) with d free of squares.
struct Field { d: Int, disc: Int }
fn open(cx: &mut Cx, e: &Expr) -> R<Field> {
    let n = radicand(e).unwrap_or(Int::ZERO);
    if root(&n).is_some() { return cx.refuse(No::Undefined, "This root is a whole number or a fraction itself, so the field is Q, all fractions, and no quadratic field. Its class number is 1, and its units are 1 and -1") }
    let (d, f) = squarefree(cx, &n)?;
    if !f.is_one() { cx.note(say!("The root of {n} is {f} times that of {d}, so this is the field of {d}", n = Expr::int(n), f = Expr::int(f), d = Expr::int(d.clone()))) }
    let disc = if rem(&d, &i(4)).is_one() { d.clone() } else { &d * &i(4) };
    Ok(Field { d, disc })
}
fn sqrt(d: &Int) -> Expr {
    if *d == i(-1) { Expr::sym("I") } else { Expr::call("Sqrt", vec![Expr::int(d.clone())]) }
}
/// (a + b Sqrt[d])/h
fn number(cx: &mut Cx, a: &Int, b: &Int, d: &Int, h: i64) -> R<Expr> {
    ask(cx, "(aa + bb rr)/hh", &[("aa", &Expr::int(a.clone())), ("bb", &Expr::int(b.clone())), ("rr", &sqrt(d)), ("hh", &Expr::from(h))])
}
pub fn text(a: &Int, b: &Int, d: &Int, h: i64) -> String {
    let r = if *d == i(-1) { "i".to_string() } else { format!("√{}", if d.is_neg() { format!("({d})") } else { d.to_string() }) };
    let t = if a.is_zero() { terms(&[(b.clone(), r.as_str())]) } else { terms(&[(a.clone(), ""), (b.clone(), r.as_str())]) };
    if h == 1 { t } else { format!("({t})/{h}") }
}

// ---------- forms a x^2 + b x y + c y^2 ----------
type Form = (i64, i64, i64);
const MOST: i64 = 60_000_000;
fn small(cx: &mut Cx, d: &Int) -> R<i64> {
    match d.to_i64().filter(|d| d.abs() <= MOST) {
        Some(d) => { cx.spend(d.unsigned_abs() / 2 + 1000)?; Ok(d) }
        None => cx.refuse(No::Unsupported, say!("The classes are counted one by one here, which is done up to a discriminant of {most}; this one is {d}", most = Expr::from(MOST), d = Expr::int(d.clone()))),
    }
}
fn floor_root(n: i64) -> i64 {
    i(n).root(2).to_i64().unwrap_or(0)
}
/// All reduced forms with discriminant d: for d < 0 one for each class, |b| <= a <= c.
fn below(d: i64) -> Vec<Form> {
    let (n, mut v) = (-d, vec![]);
    let mut b = n % 2;
    while 3 * b * b <= n {
        let m = (b * b + n) / 4;
        let mut a = b.max(1);
        while a * a <= m {
            if m % a == 0 && gcd(gcd(a, b), m / a) == 1 {
                v.push((a, b, m / a));
                if b > 0 && a != b && a * a != m { v.push((a, -b, m / a)) }
            }
            a += 1;
        }
        b += 2;
    }
    v.sort_unstable_by_key(|f| (f.0, f.1.abs(), -f.1));
    v
}
/// For d > 0: 0 < b < sqrt d and sqrt d - b < 2|a| < sqrt d + b. Several of them make a class.
fn above(d: i64) -> Vec<Form> {
    let (r, mut v) = (floor_root(d), vec![]);
    let mut b = if d % 2 == 0 { 2 } else { 1 };
    while b <= r {
        let m = (d - b * b) / 4;
        let mut a = (r - b) / 2 + 1;
        while 2 * a <= r + b {
            if m % a == 0 && gcd(gcd(a, b), m / a) == 1 { v.push((a, b, -(m / a))); v.push((-a, b, m / a)) }
            a += 1;
        }
        b += 2;
    }
    v
}
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}
/// The neighbour of an indefinite form, which lies in the same class.
fn next(d: i64, (_, b, c): Form) -> Form {
    let (r, m) = (floor_root(d), 2 * c.abs());
    // The b' = -b modulo 2c that lies highest below the root, or nearest to 0 where c is large
    let b2 = if c.abs() > r { let t = (-b).rem_euclid(m); if t > c.abs() { t - m } else { t } } else { r - (r + b).rem_euclid(m) };
    (c, b2, ((b2 as i128 * b2 as i128 - d as i128) / (4 * c as i128)) as i64)
}
fn reduced(d: i64, f: Form) -> Form {
    let (mut a, mut b, mut c) = f;
    if d > 0 {
        let r = floor_root(d);
        let mut f = (a, b, c);
        while !(f.1 > 0 && f.1 <= r && r - f.1 < 2 * f.0.abs() && 2 * f.0.abs() <= r + f.1) { f = next(d, f) }
        return f;
    }
    loop {
        let t = (b + a - 1).div_euclid(2 * a);
        c = (a as i128 * t as i128 * t as i128 - b as i128 * t as i128 + c as i128) as i64;
        b -= 2 * a * t;
        if a > c { (a, b, c) = (c, -b, a) } else { return if a == c && b < 0 { (a, -b, c) } else { (a, b, c) } }
    }
}
/// Which class each reduced form lies in, and one form of each. Class 0 is that of the forms with the value 1.
struct Classes { d: i64, forms: Vec<Form>, of: std::collections::HashMap<Form, usize>, one: Vec<Form> }
fn classes(d: i64) -> Classes {
    let forms = if d < 0 { below(d) } else { above(d) };
    let mut of = std::collections::HashMap::new();
    let mut one = vec![];
    let first = reduced(d, (1, d.rem_euclid(2), (d.rem_euclid(2) - d) / 4));
    for f in [first].iter().chain(&forms) {
        if of.contains_key(f) { continue }
        let (k, mut g) = (one.len(), *f);
        one.push(*f);
        if d < 0 { of.insert(g, k); continue }
        // In the field a and -a are the same ideal, whatever the sign of the norm: both rings of neighbours are one class
        for start in [g, (-g.0, g.1, -g.2)] {
            g = start;
            while of.insert(g, k).is_none() { g = next(d, g) }
        }
    }
    Classes { d, forms, of, one }
}
impl Classes {
    /// Dirichlet's composition
    fn times(&self, x: usize, y: usize) -> usize {
        // -a and a stand for the same ideal
        let ((a1, b1, _), (a2, b2, _)) = (self.one[x], self.one[y]);
        let (a1, a2) = (a1.abs(), a2.abs());
        let (g, u, v) = i(a1).xgcd(&i(a2));
        let (g, z, w) = g.xgcd(&i((b1 + b2) / 2));
        let (u, v) = (&u * &z, &v * &z);
        let a3 = (&i(a1) * &i(a2)).divrem(&(&g * &g)).0;
        let b = &(&(&(&u * &i(a1)) * &i(b2)) + &(&(&v * &i(a2)) * &i(b1))) + &(&w * &(&(&i(b1) * &i(b2)) + &i(self.d)).divrem(&i(2)).0);
        let b3 = rem(&b.divrem(&g).0, &(&a3 * &i(2)).abs());
        let c3 = (&(&b3 * &b3) - &i(self.d)).divrem(&(&a3 * &i(4))).0;
        match (a3.to_i64(), b3.to_i64(), c3.to_i64()) { (Some(a), Some(b), Some(c)) => self.of[&reduced(self.d, (a, b, c))], _ => 0 }
    }
    fn count(&self) -> usize {
        self.one.len()
    }
    /// n1, n2, ... each a multiple of the next, so that the group is Z/n1 x Z/n2 x ...
    fn shape(&self) -> Vec<u64> {
        let order: Vec<u64> = (0..self.count()).map(|x| { let (mut y, mut n) = (x, 1); while y != 0 { y = self.times(y, x); n += 1 } n }).collect();
        shape(&order)
    }
}
/// The invariant factors of an abelian group from the orders of all its elements.
pub fn shape(order: &[u64]) -> Vec<u64> {
    let mut out: Vec<u64> = vec![];
    for (p, e) in prime::factor(&i(order.len() as i64)).0 {
        let (p, mut before, mut parts) = (p.to_u64().unwrap_or(2), 0, vec![0u32; e as usize]);
        for k in 1..=e {
            // The elements whose order divides p^k are p to the sum of min(k, e_i)
            let n = order.iter().filter(|o| p.pow(k).is_multiple_of(**o)).count() as u64;
            let sum = n.ilog(p);
            for x in parts.iter_mut().take((sum - before) as usize) { *x += 1 }
            before = sum;
        }
        for (k, x) in parts.into_iter().filter(|x| *x > 0).enumerate() { if out.len() <= k { out.push(1) } out[k] *= p.pow(x) }
    }
    out
}
pub fn group(v: &[u64]) -> String {
    match v { [] => "only the neutral element".into(), [n] => format!("cyclic of order {n}"), v => v.iter().map(|n| format!("Z/{n}")).collect::<Vec<_>>().join(" × ") }
}

// ---------- units ----------
/// The smallest unit (g + b Sqrt[D])/2 above 1 and its norm, by the continued fraction of (s + Sqrt[D])/2.
fn unit(cx: &mut Cx, disc: &Int) -> R<(Int, Int, i64)> {
    let (r, two) = (disc.root(2), i(2));
    let (mut p, mut q) = (rem(disc, &two), two.clone());
    let p0 = p.clone();
    let (mut a0, mut a1, mut b0, mut b1) = (Int::ZERO, Int::ONE, Int::ONE, Int::ZERO);
    for k in 1..400_000i64 {
        cx.spend(20 + a1.bits() as u64 / 16)?;
        let t = (&p + &r).div_floor(&q).0;
        let (a, b) = (&(&t * &a1) + &a0, &(&t * &b1) + &b0);
        (a0, a1, b0, b1) = (a1, a, b1, b);
        p = &(&t * &q) - &p;
        q = (disc - &(&p * &p)).divrem(&q).0;
        if q == two { return Ok((&(&two * &a1) - &(&p0 * &b1), b1, if k % 2 == 0 { 1 } else { -1 })) }
    }
    cx.refuse(No::Unsupported, "The smallest unit of this field has too many digits to be worked out here")
}
/// It as an expression and as a text, with the root of d instead of that of the discriminant
fn unit_of(cx: &mut Cx, f: &Field) -> R<(Expr, String, i64)> {
    let (g, b, norm) = unit(cx, &f.disc)?;
    // Sqrt[4 d] = 2 Sqrt[d], and halves can go
    let (g, b, h) = if f.disc == f.d { if g.is_even() { (g.divrem(&i(2)).0, b.divrem(&i(2)).0, 1) } else { (g, b, 2) } } else { (g.divrem(&i(2)).0, b, 1) };
    Ok((number(cx, &g, &b, &f.d, h)?, text(&g, &b, &f.d, h), norm))
}
fn roots_of_unity(d: &Int) -> i64 {
    match d.to_i64() { Some(-1) => 4, Some(-3) => 6, _ => 2 }
}

// ---------- what can be asked ----------
pub fn discriminant(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    cx.note(say!("It is d if d leaves 1 when it is divided by 4, and otherwise 4 d; here d is {d}", d = Expr::int(f.d)));
    done(Expr::int(f.disc))
}
pub fn basis(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    let half = f.d == f.disc;
    let w = number(cx, &i(half as i64), &Int::ONE, &f.d, if half { 2 } else { 1 })?;
    cx.note("Every whole number of the field is a sum of whole multiples of these two");
    done(Expr::list(vec![Expr::from(1), w]))
}
pub fn class_number(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    let d = small(cx, &f.disc)?;
    let c = classes(d);
    cx.note(if d < 0 { say!("One reduced form a x^2 + b x y + c y^2 with b^2 - 4 a c = {d} stands for each class, and all were counted; no hypothesis is needed", d = Expr::from(d)) }
        else { say!("The {n} reduced forms with b^2 - 4 a c = {d} were sorted into their classes; no hypothesis is needed", n = Expr::from(c.forms.len() as i64), d = Expr::from(d)) });
    done(Expr::from(c.count() as i64))
}
pub fn class_group(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    let d = small(cx, &f.disc)?;
    let c = classes(d);
    let h = c.count();
    if h > 3000 { return cx.refuse(No::Unsupported, say!("The class number is {h}; how the classes multiply is worked out for up to 3,000 of them", h = Expr::from(h as i64))) }
    cx.spend((h * h) as u64 * 60)?;
    let v = c.shape();
    let says = if h == 1 { format!("The class group of {} has one element, so whole numbers there can be taken apart into primes in only one way", said(&a[0])) } else { format!("The class group of {} has {h} elements: {}", said(&a[0]), group(&v)) };
    let mut rest = vec![("Class number", Expr::from(h as i64)), ("Cyclic parts", Expr::ints(v.iter().map(|n| *n as i64).collect()))];
    if h <= 24 { rest.push(("One form for each class", s(c.one.iter().map(|(a, b, c)| format!("({a}, {b}, {c})")).collect::<Vec<_>>().join(", ")))) }
    findings("ClassGroup", a, says, rest)
}
/// Forms of any discriminant, also one that belongs to no field
pub fn reduced_forms(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_int().cloned().unwrap_or(Int::ZERO);
    if n.is_zero() || !matches!(rem(&n, &i(4)).to_i64(), Some(0 | 1)) { return cx.refuse(No::Undefined, "A discriminant b^2 - 4 a c leaves 0 or 1 when it is divided by 4, and is not 0") }
    if root(&n).is_some() { return cx.refuse(No::Unsupported, "A form with a square for its discriminant is a product of two lines; such forms are not listed here") }
    let d = small(cx, &n)?;
    let v = if d < 0 { below(d) } else { above(d) };
    if v.len() > 20_000 { return cx.refuse(No::Unsupported, say!("There are {n} of them, too many for a list", n = Expr::from(v.len() as i64))) }
    cx.note(if d < 0 { "{a, b, c} stands for a x^2 + b x y + c y^2 with |b| <= a <= c, only positive ones and only those without a common factor: one for each class" } else { "{a, b, c} stands for a x^2 + b x y + c y^2. Several reduced forms can lie in one class if the discriminant is positive" });
    done(Expr::list(v.into_iter().map(|(a, b, c)| Expr::ints(vec![a, b, c])).collect()))
}
pub fn signature(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    cx.note("How many ways there are to see the field inside the real numbers, and how many pairs of ways inside the complex ones");
    done(Expr::ints(if f.d.is_neg() { vec![0, 1] } else { vec![2, 0] }))
}
pub fn units(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    if f.d.is_neg() {
        cx.note(say!("There is none: the only units of this field are the {n} roots of 1 in it", n = Expr::from(roots_of_unity(&f.d))));
        return done(Expr::list(vec![]));
    }
    let (u, _, norm) = unit_of(cx, &f)?;
    cx.note(say!("Its norm is {norm}, and every unit is a power of it, with a sign", norm = Expr::from(norm)));
    done(Expr::list(vec![u]))
}
pub fn regulator(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    if f.d.is_neg() { cx.note("By agreement it is 1 where no unit has infinitely many powers"); return done(Expr::from(1)) }
    let (u, ..) = unit_of(cx, &f)?;
    cx.note("The natural logarithm of the smallest unit above 1");
    done(Expr::call("Log", vec![u]))
}
pub fn unity(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    let n = roots_of_unity(&f.d);
    let v = match n { 4 => "{1, -1, I, -I}", 6 => "{1, -1, (1 + I Sqrt[3])/2, (-1 + I Sqrt[3])/2, (1 - I Sqrt[3])/2, (-1 - I Sqrt[3])/2}", _ => "{1, -1}" };
    ask(cx, v, &[]).and_then(done)
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[0])?;
    let half = f.d == f.disc;
    let mut rest = vec![
        ("Discriminant", Expr::int(f.disc.clone())),
        ("Whole numbers in it", s(format!("m + n {} with m and n whole", if half { text(&Int::ONE, &Int::ONE, &f.d, 2) } else { text(&Int::ZERO, &Int::ONE, &f.d, 1) }))),
    ];
    let mut says = format!("The numbers a + b {} with fractions a and b", text(&Int::ZERO, &Int::ONE, &f.d, 1));
    if f.d.is_neg() { rest.push(("Units", s(match roots_of_unity(&f.d) { 4 => "1, -1, i and -i", 6 => "the 6 sixth roots of 1", _ => "1 and -1" }))) }
    else { let (_, t, norm) = unit_of(cx, &f)?; if t.len() < 200 { rest.push(("Smallest unit above 1", s(t))) } rest.push(("Its norm", Expr::from(norm))) }
    if f.disc.to_i64().is_some_and(|d| d.abs() <= MOST) {
        let d = small(cx, &f.disc)?;
        let h = classes(d).count();
        rest.push(("Class number", Expr::from(h as i64)));
        says += &if h == 1 { ". Its whole numbers can be taken apart into primes in only one way".to_string() } else { format!(". Its class number is {h}, so some whole numbers in it can be taken apart in more than one way") };
    }
    let r = primes(cx, &f.disc)?;
    rest.push(("Primes that ramify", s(listed(&r.iter().map(|p| p.0.to_string()).collect::<Vec<_>>()))));
    findings("QuadraticFieldFacts", a, says, rest)
}
/// 1 if p splits, 0 if it is a square of an ideal, -1 if it stays prime.
fn kronecker(disc: &Int, p: &Int) -> i64 {
    let r = rem(disc, p);
    if r.is_zero() { return 0 }
    if *p == i(2) { return if rem(disc, &i(8)).is_one() { 1 } else { -1 } }
    if r.modpow(&(p - &Int::ONE).shr(1), p).is_one() { 1 } else { -1 }
}
/// A whole number of the field with this norm: (x, y, h) for (x + y Sqrt[d])/h. Searched up to y = most.
fn of_norm(cx: &mut Cx, f: &Field, n: &Int, most: i64) -> R<Option<(Int, Int, i64)>> {
    let h = if f.d == f.disc { 2 } else { 1 };
    let m = n * &i(h * h);
    for y in 0..=most {
        cx.spend(8)?;
        let sq = &m + &(&f.d * &i(y * y));
        if sq.is_neg() && f.d.is_neg() { return Ok(None) }
        if let Some(x) = root(&sq) {
            let y = i(y);
            return Ok(Some(if h == 2 && x.is_even() && y.is_even() { (x.shr(1), y.shr(1), 1) } else { (x, y, h) }));
        }
    }
    Ok(None)
}
pub fn split(cx: &mut Cx, a: &[Expr]) -> R {
    let f = open(cx, &a[1])?;
    let p = a[0].as_int().cloned().unwrap_or(Int::ZERO);
    let name = said(&a[1]);
    if prime::is_prime(&p) != Some(true) { return cx.refuse(No::Input, say!("{p} is no prime number, so ask about each of its primes", p = Expr::int(p))) }
    let kind = kronecker(&f.disc, &p);
    let word = match kind { 1 => "splits", 0 => "ramifies", _ => "stays prime" };
    let mut says = match kind { 1 => format!("{p} splits in {name}: it is the product of two different prime ideals"), 0 => format!("{p} ramifies in {name}: it is the square of a prime ideal"), _ => format!("{p} stays prime in {name}") };
    let mut rest = vec![("Behaviour", s(word)), ("Discriminant", Expr::int(f.disc.clone()))];
    if kind >= 0 {
        // The ideals are made by one number exactly if some whole number has the norm p or -p
        let most = if f.d.is_neg() { i64::MAX } else { 200_000 };
        let mut found = of_norm(cx, &f, &p, most)?.map(|x| (x, 1));
        if found.is_none() && !f.d.is_neg() { found = of_norm(cx, &f, &-&p, most)?.map(|x| (x, -1)) }
        match found {
            Some(((x, y, h), sign)) => {
                // Text (x + y r)(x - y r) = p or -p
                let (u, v) = (text(&x, &y, &f.d, h), text(&x, &-&y, &f.d, h));
                let wrap = |t: String| if t.contains('/') || !t.contains(' ') { t } else { format!("({t})") };
                let own = if x.is_zero() { let w = text(&Int::ZERO, &Int::ONE, &f.d, 1); format!("{p} = {}{w} · {w}", if f.d.is_neg() { "-" } else { "" }) } else { format!("{p} = {}{} {}", if sign == 1 { "" } else { "-" }, wrap(u), wrap(v)) };
                says += &format!(". With numbers, {own}");
            }
            None if f.d.is_neg() => says += ". No single number makes these ideals: none has the norm of this prime",
            None => {}
        }
    }
    rest.push(("Remainder of the discriminant", Expr::int(rem(&f.disc, &p))));
    findings("PrimeSplitting", a, says, rest)
}

// ---------- in one way only? ----------
pub fn is_ring(e: &Expr) -> bool {
    e.args_of("QuadraticRing").is_some_and(|a| a.len() == 1 && is_field(&a[0]))
}
pub fn said_ring(e: &Expr) -> String {
    e.args_of("QuadraticRing").map_or(e.to_string(), |a| said(&a[0]).replacen('Q', "Z", 1).replace('(', "[").replace(')', "]").replace("√[", "√(").replace("]]", ")]"))
}
/// A product p q = (x + w)(x - w) in which p divides neither factor though no number has the norm p, so p cannot be taken
/// apart: smallest first. w is the root of d, or in the full ring of a field with d = 1 modulo 4 half of 1 and it.
fn twice(cx: &mut Cx, d: i64, half: bool) -> R<Option<String>> {
    let r = format!("√({d})");
    for x in 0..200i64 {
        let (n, left) = if half { ((((2 * x + 1) * (2 * x + 1)) - d) / 4, format!("({0} + {r})/2 · ({0} - {r})/2", 2 * x + 1)) } else { (x * x - d, if x == 0 { format!("-{r} · {r}") } else { format!("({x} + {r})({x} - {r})") }) };
        for (p, _) in prime::factor(&i(n)).0 {
            let p = p.to_i64().unwrap_or(1);
            if p == n { continue }
            // Norms are u^2 - d v^2, or (u^2 - d v^2)/4 with u and v both odd or both even
            let h = if half { 4 } else { 1 };
            let mut v = 0;
            let mut some = false;
            while -d * v * v <= h * p { cx.spend(5)?; let u = h * p + d * v * v; if floor_root(u) * floor_root(u) == u { some = true } v += 1 }
            if !some { return Ok(Some(format!("{n} = {p} · {} = {left}", n / p))) }
        }
    }
    Ok(None)
}
pub fn unique(cx: &mut Cx, a: &[Expr]) -> R {
    let ring = a[0].args_of("QuadraticRing").map(|v| v[0].clone());
    let name = if ring.is_some() { said_ring(&a[0]) } else { format!("the ring of whole numbers of {}", said(&a[0])) };
    let f = open(cx, ring.as_ref().unwrap_or(&a[0]))?;
    let n = radicand(ring.as_ref().unwrap_or(&a[0])).unwrap_or(Int::ZERO);
    let whole = f.d == f.disc;
    // Z[Sqrt[-3]] lacks (1 + Sqrt[-3])/2, which solves x^2 - x + 1 = 0: a ring where that happens never has it
    if ring.is_some() && (whole || n != f.d) {
        let example = match n.to_i64().filter(|n| *n < 0 && *n > -1_000_000) { Some(n) => twice(cx, n, false)?, None => None };
        let says = format!("No, {name} has no unique factorization{}. It is not even all of the whole numbers of the field: {} is missing", example.map_or(String::new(), |e| format!(": {e}")), if whole && n == f.d { text(&Int::ONE, &Int::ONE, &f.d, 2) } else { text(&Int::ZERO, &Int::ONE, &f.d, 1) });
        return findings("UniqueFactorizationQ", a, says, vec![("Unique", Expr::bool(false))]);
    }
    let d = small(cx, &f.disc)?;
    let h = classes(d).count();
    let says = if h == 1 { format!("Yes, in {name} every number is a product of primes in only one way, up to order and units: the class number is 1") } else {
        let example = if d < 0 { twice(cx, f.d.to_i64().unwrap_or(-1), whole)? } else { None };
        format!("No, {name} has no unique factorization: the class number is {h}, and not 1{}", example.map_or(String::new(), |e| format!(". For example {e}, and none of the first two factors divides one of the others")))
    };
    findings("UniqueFactorizationQ", a, says, vec![("Unique", Expr::bool(h == 1)), ("Class number", Expr::from(h as i64))])
}
/// All imaginary quadratic fields with class number 1.
pub fn heegner(_: &mut Cx, _: &[Expr]) -> R {
    done(Expr::ints((1..=2000i64).filter(|d| (2..=44).all(|k| d % (k * k) != 0)).filter(|d| below(if d % 4 == 3 { -d } else { -4 * d }).len() == 1).collect()))
}

// ---------- a + b i ----------
type G = (Int, Int);
pub fn gaussian(e: &Expr) -> Option<G> {
    let int = |e: &Expr| e.as_int().cloned();
    if let Some(n) = int(e) { return Some((n, Int::ZERO)) }
    if e.is_sym("I") { return Some((Int::ZERO, Int::ONE)) }
    if let Some([a, b]) = e.args_of("Complex") { return Some((int(a)?, int(b)?)) }
    if let Some([a, b]) = e.args_of("Times") { return if b.is_sym("I") { Some((Int::ZERO, int(a)?)) } else { None } }
    let [a, b] = e.args_of("Plus")? else { return None };
    let (a, b) = (gaussian(a)?, gaussian(b)?);
    Some((&a.0 + &b.0, &a.1 + &b.1))
}
pub fn is_gaussian(e: &Expr) -> bool {
    gaussian(e).is_some()
}
fn gexpr(cx: &mut Cx, z: &G) -> R<Expr> {
    number(cx, &z.0, &z.1, &i(-1), 1)
}
pub fn gsaid(e: &Expr) -> String {
    gaussian(e).map_or(e.to_string(), |z| gtext(&z))
}
fn gtext(z: &G) -> String {
    if z.1.is_zero() { z.0.to_string() } else { text(&z.0, &z.1, &i(-1), 1) }
}
fn norm(z: &G) -> Int {
    &(&z.0 * &z.0) + &(&z.1 * &z.1)
}
/// z/w if it is a Gaussian integer
fn over(z: &G, w: &G) -> Option<G> {
    let n = norm(w);
    let (a, r) = (&(&z.0 * &w.0) + &(&z.1 * &w.1)).divrem(&n);
    let (b, t) = (&(&z.1 * &w.0) - &(&z.0 * &w.1)).divrem(&n);
    (r.is_zero() && t.is_zero()).then_some((a, b))
}
/// p = a^2 + b^2 with a > b > 0 for a prime that leaves 1 when divided by 4: a root of -1, then Euclid until half way.
fn two_squares(cx: &mut Cx, p: &Int) -> R<G> {
    let h = (p - &Int::ONE).shr(1);
    let mut k = 2;
    let mut r = loop { cx.spend(5000)?; if !i(k).modpow(&h, p).is_one() { break i(k).modpow(&(p - &Int::ONE).shr(2), p) } k += 1 };
    let mut m = p.clone();
    while &(&r * &r) > p { (m, r) = (r.clone(), m.divrem(&r).1) }
    let b = m.divrem(&r).1;
    Ok((r, b))
}
/// The unit and the primes with positive real part and imaginary part from 0 on
fn gfactor(cx: &mut Cx, z: &G) -> R<(G, Vec<(G, u32)>)> {
    let (mut z, mut out) = (z.clone(), vec![]);
    for (p, _) in primes(cx, &norm(&z))? {
        let v: Vec<G> = if p == i(2) { vec![(Int::ONE, Int::ONE)] } else if rem(&p, &i(4)) == i(3) { vec![(p, Int::ZERO)] } else { let (a, b) = two_squares(cx, &p)?; vec![(a.clone(), b.clone()), (b, a)] };
        for q in v { let mut n = 0; while let Some(w) = over(&z, &q) { z = w; n += 1 } if n > 0 { out.push((q, n)) } }
    }
    Ok((z, out))
}
pub fn gaussian_factors(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(z) = gaussian(&a[0]) else { return cx.refuse(No::Input, "A Gaussian integer is a + b i with whole a and b") };
    if norm(&z).is_zero() { return cx.refuse(No::Undefined, "0 is no product of primes: every number divides it") }
    let (u, v) = gfactor(cx, &z)?;
    let one = |q: &G, n: u32| { let t = gtext(q); let t = if q.1.is_zero() { t } else { format!("({t})") }; if n == 1 { t } else { format!("{t}^{n}") } };
    // (2 + i)(1 + 2i) i^-1 reads better as (2 + i)(2 - i): with b + a i = i (a - b i) the unit can go into the factors
    let (mut w, mut parts) = (u.clone(), vec![]);
    for (k, (q, n)) in v.iter().enumerate() {
        let twin = k > 0 && v[k - 1].0 == (q.1.clone(), q.0.clone());
        if twin && !q.1.is_zero() && !q.0.is_one() | (q.1 != q.0) { let c = (q.1.clone(), -&q.0); for _ in 0..*n { w = (-&w.1, w.0.clone()) } parts.push(one(&c, *n)) } else { parts.push(one(q, *n)) }
    }
    let unit = gtext(&w);
    let product = match (unit.as_str(), parts.is_empty()) { (u, true) => u.to_string(), ("1", _) => parts.join(" "), ("-1", _) => format!("-{}", parts.join(" ")), (u, _) => format!("{u} {}", parts.join(" ")) };
    let says = match v.as_slice() { [] => format!("{} is a unit: it divides 1", gtext(&z)), [(_, 1)] => format!("{} is a prime among the Gaussian integers", gtext(&z)), _ => format!("{} = {product}", gtext(&z)) };
    let mut list = vec![];
    if u != (Int::ONE, Int::ZERO) { list.push(Expr::list(vec![gexpr(cx, &u)?, Expr::from(1)])) }
    for (q, n) in &v { list.push(Expr::list(vec![gexpr(cx, q)?, Expr::from(*n as i64)])) }
    let what = if u == (Int::ONE, Int::ZERO) { "Factors with a positive real part" } else { "A unit, and factors with a positive real part" };
    findings("GaussianFactors", a, says, vec![(what, Expr::list(list)), ("Norm", Expr::int(norm(&z)))])
}
pub fn gaussian_prime(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(z) = gaussian(&a[0]) else { return cx.refuse(No::Input, "A Gaussian integer is a + b i with whole a and b") };
    let (n, t) = (norm(&z), gtext(&z));
    let is = |n: &Int| prime::is_prime(n);
    let axis = z.0.is_zero() || z.1.is_zero();
    let p = &z.0.abs() + &z.1.abs();
    let yes = if axis { is(&p).map(|y| y && rem(&p, &i(4)) == i(3)) } else { is(&n) };
    let Some(yes) = yes else { return cx.refuse(No::Unsupported, "This number is too large to be tested here") };
    let says = match (yes, axis) {
        (true, true) => format!("Yes: {p} is a prime that leaves 3 when it is divided by 4, and such a prime is no sum of two squares"),
        (true, false) => format!("Yes: the norm of {t} is {n}, which is a prime number"),
        _ if n <= Int::ONE => format!("No: {t} is {}", if n.is_zero() { "0" } else { "a unit, as 1 is" }),
        _ => { let (_, v) = gfactor(cx, &z)?; let q = &v[0].0; let w = over(&z, q).unwrap_or((Int::ONE, Int::ZERO)); let wrap = |z: &G| if z.1.is_zero() || z.0.is_zero() { gtext(z) } else { format!("({})", gtext(z)) }; format!("No: {t} = {} · {}", wrap(q), wrap(&w)) }
    };
    findings("GaussianPrimeQ", a, says, vec![("Prime", Expr::bool(yes)), ("Norm", Expr::int(n))])
}
pub fn gaussian_gcd(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(mut x), Some(mut y)) = (gaussian(&a[0]), gaussian(&a[1])) else { return cx.refuse(No::Input, "A Gaussian integer is a + b i with whole a and b") };
    if norm(&x).is_zero() && norm(&y).is_zero() { return cx.refuse(No::Undefined, "Every number divides 0 and 0") }
    // Euclid, with the nearest Gaussian integer for the quotient
    while !norm(&y).is_zero() {
        cx.spend(200)?;
        let n = norm(&y);
        let near = |t: Int| Rat::new(&(&t * &i(2)) + &n, &n * &i(2)).floor();
        let q = (near(&(&x.0 * &y.0) + &(&x.1 * &y.1)), near(&(&x.1 * &y.0) - &(&x.0 * &y.1)));
        let r = (&x.0 - &(&(&q.0 * &y.0) - &(&q.1 * &y.1)), &x.1 - &(&(&q.0 * &y.1) + &(&q.1 * &y.0)));
        (x, y) = (y, r);
    }
    while x.0.signum() <= 0 || x.1.is_neg() { x = (-&x.1, x.0.clone()) }
    cx.note("It is settled up to the factors 1, -1, i and -i; shown is the one with a positive real part and an imaginary part from 0 on");
    gexpr(cx, &x).and_then(done)
}
// ---------- numbers and units in other rings ----------
fn is_gauss(ring: &Expr) -> bool {
    matches!((if is_ring(ring) { said_ring(ring) } else { said(ring) }).as_str(), "Z[i]" | "Q(i)")
}
/// What becomes of a prime number p in Z[sqrt(n)]: it stays prime, it is (x + y w)(x - y w) up to the sign, or it cannot be
/// taken apart though it divides x^2 - n and neither x + w nor x - w
enum Fate { Prime, Apart(Int, Int, bool), Whole(Int) }
fn fate(cx: &mut Cx, p: &Int, n: &Int) -> R<Fate> {
    let odd = *p != i(2);
    let r = rem(n, p);
    if odd && !r.is_zero() && !r.modpow(&(p - &Int::ONE).shr(1), p).is_one() { return Ok(Fate::Prime) }
    // Units have the norm 1 or -1, so a true factor of p has the norm p or -p
    if n.is_neg() {
        let mut y = Int::ZERO;
        loop {
            cx.spend(20)?;
            let sq = p + &(n * &(&y * &y));
            if sq.is_neg() { break }
            if let Some(x) = root(&sq) { return Ok(Fate::Apart(x, y, true)) }
            y = &y + &Int::ONE;
        }
    } else {
        for plus in [true, false] { if let Some((x, y)) = crate::whole::with_norm(cx, n, &if plus { p.clone() } else { -p })? { return Ok(Fate::Apart(x, y, plus)) } }
    }
    let most = p.to_i64().unwrap_or(i64::MAX);
    for x in 1..=most { cx.spend(10)?; if rem(&(&i(x * x) - n), p).is_zero() { return Ok(Fate::Whole(i(x))) } }
    cx.refuse(No::Unsupported, "This prime number is too large to be taken apart here")
}
fn apart(x: &Int, y: &Int, plus: bool, n: &Int) -> String {
    // Without x the product w (-w) reads better as w w
    if x.is_zero() { let w = text(x, y, n, 1); return format!("{}{w} · {w}", if plus { "-" } else { "" }) }
    format!("{}({}) ({})", if plus { "" } else { "-" }, text(x, y, n, 1), text(x, &-y, n, 1))
}
const ROOTS: &str = "Here this is done for ordinary whole numbers such as 5, and for a + b i in Z[i]";
/// The whole number in question and the n of Z[sqrt(n)], where that is the ring
fn plain(cx: &mut Cx, a: &[Expr]) -> R<(Int, Int)> {
    let ring = a[1].args_of("QuadraticRing").map(|v| v[0].clone());
    let f = open(cx, ring.as_ref().unwrap_or(&a[1]))?;
    let Some(z) = a[0].as_int().cloned() else { return cx.refuse(No::Unsupported, ROOTS) };
    if ring.is_none() && f.d == f.disc { return cx.refuse(No::Unsupported, say!("The whole numbers of {q} have halves in them, and there this is not done. How a prime number splits in {q} can be asked", q = said(&a[1]))) }
    Ok((z, ring.and_then(|r| radicand(&r)).unwrap_or(f.d)))
}
pub fn factor_in(cx: &mut Cx, a: &[Expr]) -> R {
    if is_gauss(&a[1]) { return gaussian_factors(cx, &a[..1]) }
    let (z, n) = plain(cx, a)?;
    let ring = Expr::call("QuadraticRing", vec![Expr::call("Sqrt", vec![Expr::int(n.clone())])]);
    let name = said_ring(&ring);
    if z.abs() <= Int::ONE { return cx.refuse(No::Undefined, "0, 1 and -1 are no products of primes") }
    let (mut parts, mut same) = (vec![], true);
    for (p, e) in primes(cx, &z)? {
        let t = match fate(cx, &p, &n)? { Fate::Apart(x, y, plus) => { same = false; let t = apart(&x, &y, plus, &n); if t.starts_with('-') { format!("({t})") } else { t } } _ => p.to_string() };
        parts.push(if e == 1 { t } else { format!("{}^{e}", if t.contains(' ') { format!("[{t}]") } else { t }) });
    }
    let f = open(cx, &Expr::call("Sqrt", vec![Expr::int(n.clone())]))?;
    let one = n == f.d && f.d != f.disc && { let d = small(cx, &f.disc)?; classes(d).count() == 1 };
    let product = if parts.len() == 1 && !z.is_neg() { parts.remove(0).trim_matches(['(', ')']).to_string() } else { parts.join(" · ") };
    let product = if product.contains(") (") && !product.starts_with(['(', '-', '[']) { format!("({product})") } else { product };
    let says = if same && prime::is_prime(&z.abs()) == Some(true) { format!("{z} cannot be taken apart in {name}") } else { format!("{z} = {}{product} in {name}, and none of these factors can be taken apart further", if z.is_neg() { "-" } else { "" }) };
    findings("FactorInRing", a, format!("{says}{}", if one { "" } else { ". There can be other ways as well, because numbers there have no unique factorization" }), vec![("Only one way in this ring", Expr::bool(one)), ("Norm", Expr::int(&z * &z))])
}
pub fn prime_in(cx: &mut Cx, a: &[Expr]) -> R {
    if is_gauss(&a[1]) { return gaussian_prime(cx, &a[..1]) }
    if let (Some(p), false) = (a[0].as_int(), is_ring(&a[1])) { if prime::is_prime(p) == Some(true) { return split(cx, a) } }
    if a[0].as_int().is_none() { return prime_element(cx, a) }
    let (z, n) = plain(cx, a)?;
    let p = z.abs();
    let name = said_ring(&Expr::call("QuadraticRing", vec![Expr::call("Sqrt", vec![Expr::int(n.clone())])]));
    if p <= Int::ONE { return findings("PrimeInRingQ", a, format!("No: {z} is {}", if p.is_zero() { "0" } else { "a unit" }), vec![("Prime", Expr::bool(false))]) }
    let f = primes(cx, &p)?;
    if f.len() > 1 || f[0].1 > 1 { return findings("PrimeInRingQ", a, format!("No: {z} = {} · {}", f[0].0, z.divrem(&f[0].0).0), vec![("Prime", Expr::bool(false))]) }
    let fate = fate(cx, &p, &n)?;
    let says = match &fate {
        Fate::Prime => format!("Yes: {z} stays prime in {name}, because no square leaves the same remainder as {n} when it is divided by {p}"),
        Fate::Apart(x, y, plus) => format!("No: {p} = {} in {name}", apart(x, y, *plus, &n)),
        Fate::Whole(x) => format!("No: {p} divides ({x} + {w}) ({x} - {w}) = {m} and neither of the two factors. Yet it cannot be taken apart in {name}: it is irreducible, but not prime", w = text(&Int::ZERO, &Int::ONE, &n, 1), m = &(x * x) - &n),
    };
    findings("PrimeInRingQ", a, says, vec![("Prime", Expr::bool(matches!(fate, Fate::Prime))), ("Can be taken apart", Expr::bool(matches!(fate, Fate::Apart(..))))])
}
/// z = a + b √n is prime where its norm is one, or where it is a unit times a prime number that stays prime
fn prime_element(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, n) = plain(cx, &[Expr::from(1), a[1].clone()])?;
    let ring = said_ring(&Expr::call("QuadraticRing", vec![Expr::call("Sqrt", vec![Expr::int(n.clone())])]));
    let Some((x, y)) = crate::number::whole_in(&a[0], &n) else { return cx.refuse(No::Input, say!("This is no number of {r}", r = ring)) };
    let (z, size) = (text(&x, &y, &n, 1), &(&x * &x) - &(&n * &(&y * &y)));
    let m = size.abs();
    let tell = |says: String, prime: bool| findings("PrimeInRingQ", a, says, vec![("Prime", Expr::bool(prime)), ("Norm", Expr::int(size.clone()))]);
    if m <= Int::ONE { return tell(format!("No: {z} is {}", if m.is_zero() { "0" } else { "a unit" }), false) }
    let f = primes(cx, &m)?;
    if f.len() == 1 && f[0].1 == 1 { return tell(format!("Yes: {z} is prime in {ring}, because its norm {size} is a prime number or the opposite of one"), true) }
    if let Some((p, _)) = f.iter().find(|f| rem(&x, &f.0).is_zero() && rem(&y, &f.0).is_zero()) {
        let unit = &(p * p) == &m;
        if unit && matches!(fate(cx, p, &n)?, Fate::Prime) { return tell(format!("Yes: {z} is {p} times a unit, and {p} stays prime in {ring}"), true) }
        return tell(if unit { format!("No: {z} is {p} times a unit, and {p} is not prime in {ring}") } else { format!("No: {z} is {p} times a number that is no unit") }, false);
    }
    let parts: Vec<String> = f.iter().map(|(p, e)| if *e == 1 { p.to_string() } else { format!("{p}^{e}") }).collect();
    tell(format!("No: {z} divides {m} = {}, up to its sign the norm, and none of these prime numbers. A prime would divide one of them", parts.join(" · ")), false)
}
/// All units: a few roots of 1, or the powers of one unit with both signs
pub fn units_of(cx: &mut Cx, a: &[Expr]) -> R {
    let ring = a[0].args_of("QuadraticRing").map(|v| v[0].clone());
    let f = open(cx, ring.as_ref().unwrap_or(&a[0]))?;
    let name = if ring.is_some() { said_ring(&a[0]) } else { format!("the whole numbers of {}", said(&a[0])) };
    let n = ring.as_ref().and_then(radicand).unwrap_or(f.d.clone());
    if n.is_neg() {
        // The sixth roots of 1 have halves in them, and the ring of a root has none
        let v = match (n.to_i64(), ring.is_some()) { (Some(-1), _) => "1, -1, i and -i", (Some(-3), false) => "1, -1 and (±1 ± √(-3))/2", _ => "1 and -1" };
        let many = match v.len() { 8 => 2, 15 => 4, _ => 6 };
        return findings("UnitsOfRing", a, format!("The units of {name} are {v}: numbers whose reciprocal lies in it as well"), vec![("How many", Expr::from(many))]);
    }
    let (t, norm) = if ring.is_some() { let (x, y) = crate::whole::unit_above(cx, &n)?; let k = &(&x * &x) - &(&n * &(&y * &y)); (text(&x, &y, &n, 1), if k.is_neg() { -1 } else { 1 }) } else { let (_, t, k) = unit_of(cx, &f)?; (t, k) };
    let long = t.len() > 200;
    let t = if long { "the smallest one above 1, which has too many digits to be shown,".to_string() } else { t };
    findings("UnitsOfRing", a, format!("The units of {name} are 1 and {t} and all its powers, also those with a negative exponent, each with the sign + or -. There are infinitely many"), vec![("Smallest unit above 1", s(if long { "very long" } else { &t })), ("Its norm", Expr::from(norm))])
}
