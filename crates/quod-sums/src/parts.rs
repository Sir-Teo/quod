//! Antidifferences by summation by parts: hypergeometric terms times a harmonic number, and
//! polynomials times c^k times a Fibonacci or Lucas number. Also products of sines and
//! cosines written as sums.
use crate::hyper::{gosper, slopes, Term, K};
use crate::prove::absorb;
use crate::rf::{con, shift, Ctx, RF};
use crate::util::{self, add, call, mul, n as int, sub};
use quod_expr::Expr;
use quod_poly::Poly;

fn factors(f: &Expr) -> Vec<Expr> {
    f.args_of("Times").map_or(vec![f.clone()], |v| v.to_vec())
}
/// F with F(k+1) - F(k) = f(k) for f = p(k) HarmonicNumber[k + c]. With P the antidifference
/// of p, F = P H - S where S steps by P(k+1)/(k+1+c). Also gives the shift c.
pub fn harmonic(f: &Expr, k: &Expr, rest: &dyn Fn(&Expr) -> Option<Expr>) -> Option<(Expr, i64)> {
    let fs = factors(f);
    let i = fs.iter().position(|x| x.args_of("HarmonicNumber").is_some_and(|a| a.len() == 1 && a[0].contains(k)))?;
    let h = &fs[i];
    let c = sub(&h.args()[0], k).as_i64()?;
    let p = util::product(fs.iter().enumerate().filter(|x| x.0 != i).map(|x| x.1.clone()).collect());
    let mut ctx = Ctx::new(&[&util::sym("$n"), k]);
    let t = Term::read(&mut ctx, &p).ok()?;
    let y = gosper(&t.ratio(K)?, K, ctx.vars.len())?;
    let big = absorb(&t.times(&y).reduced());
    let step = big.shift(K, 1).times(&RF::new(Poly::one(), Poly::var(K).add(&con(1 + c))));
    let s = if step.is_zero() { int(0) } else { rest(&step.reduced().expr(&ctx))? };
    Some((sub(&mul(&big.expr(&ctx), h), &s), c))
}
/// F for p(k) c^k u(k) with u = Fibonacci[a k + b] or LucasL[a k + b] and rational c:
/// F = c^k (A(k) u(k) + B(k) u(k+1)), found one degree at a time. u(k+2) = L_a u(k+1) - (-1)^a u(k).
pub fn fibonacci(f: &Expr, k: &Expr) -> Option<Expr> {
    let fs = factors(f);
    let i = fs.iter().position(|x| matches!(x.head_name(), Some("Fibonacci" | "LucasL")) && x.contains(k))?;
    let u = &fs[i];
    let mut ctx = Ctx::new(&[&util::sym("$n"), k]);
    let x = ctx.read(&u.args()[0], &[k])?;
    let (_, a, b) = slopes(x.poly()?)?;
    let b = ctx.poly_expr(&b);
    let a = Some(a).filter(|a| (1..=12).contains(a))?;
    let p = util::product(fs.iter().enumerate().filter(|x| x.0 != i).map(|x| x.1.clone()).collect());
    let t = Term::read(&mut ctx, &p).ok()?;
    if !t.gam.is_empty() {
        return None;
    }
    // c^k with a rational c; what is left of the powers is constant
    let base = Term { pows: t.pows.clone(), ..Term::one() };
    let c = base.ratio(K)?.rf();
    let c = RF::from(c.constant()?);
    let p = t.rat.rf().poly()?.clone();
    if p.degree(K) > 20 {
        return None;
    }
    let l = (0..a).fold((2i64, 1i64), |(x, y), _| (y, x + y)).0;
    let q = if a % 2 == 0 { 1 } else { -1 };
    let (cp, cq) = (c.mul(&l.into()), c.mul(&q.into()));
    // -A - c q B' = p and c A' + (c l B' - B) = r, primes shifting by one
    let det = RF::from(1).sub(&cp).add(&c.mul(&cq));
    let (mut p, mut r) = (RF::from(p), RF::from(0));
    let (mut big_a, mut big_b) = (RF::from(0), RF::from(0));
    let deg = |x: &RF| if x.is_zero() { -1 } else { x.n.degree(K) as i64 };
    let up = |x: &RF| RF::new(shift(&x.n, K, 1), x.d.clone());
    for _ in 0..64 {
        let m = deg(&p).max(deg(&r));
        if m < 0 {
            break;
        }
        let top = |x: &RF| if deg(x) == m { RF::new(x.n.lc(K), x.d.clone()) } else { RF::from(0) };
        let (s, t) = (top(&p), top(&r));
        // [-1, -c q; c, c l - 1] (A, B) = (s, t)
        let x = cp.sub(&1.into()).mul(&s).add(&cq.mul(&t)).div(&det)?;
        let y = c.mul(&s).add(&t).neg().div(&det)?;
        let w = RF::from(Poly::var_pow(K, m as u32));
        let (da, db) = (x.mul(&w), y.mul(&w));
        p = p.add(&da).add(&cq.mul(&up(&db)));
        r = r.sub(&c.mul(&up(&da))).sub(&cp.mul(&up(&db))).add(&db);
        big_a = big_a.add(&da);
        big_b = big_b.add(&db);
    }
    if !p.is_zero() || !r.is_zero() {
        return None;
    }
    let geo = base.expr(&ctx);
    let at = |s: i64| Expr::call(u.head_name().unwrap(), vec![util::sum(vec![mul(&int(a), k), b.clone(), int(s * a)])]);
    Some(util::sum(vec![util::product(vec![geo.clone(), ctx.expr(&big_a), at(0)]), util::product(vec![geo, ctx.expr(&big_b), at(1)])]))
}
/// Products and powers of sines and cosines of k as sums of single ones.
pub fn linear_trig(f: &Expr, k: &Expr) -> Option<Expr> {
    let wave = |x: &Expr| matches!(x.head_name(), Some("Sin" | "Cos")) && x.contains(k);
    let half = Expr::frac(1, 2);
    let mut out = vec![];
    let e = util::expand(f);
    let mut changed = false;
    for t in e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec()) {
        let (mut w, mut c) = (vec![], vec![]);
        for x in factors(&t) {
            match x.args_of("Power") {
                Some([b, m]) if wave(b) && m.as_i64().is_some_and(|m| (2..=10).contains(&m)) => w.extend((0..m.as_i64().unwrap()).map(|_| b.clone())),
                _ if wave(&x) => w.push(x),
                _ => c.push(x),
            }
        }
        // sum of (coefficient, wave)
        let mut acc: Vec<(Expr, Expr)> = vec![(util::product(c), int(1))];
        changed |= w.len() > 1;
        for x in w {
            let mut next = vec![];
            for (c, y) in &acc {
                if y.is_int(1) {
                    next.push((c.clone(), x.clone()));
                    continue;
                }
                let (a, b) = (&y.args()[0], &x.args()[0]);
                let (p, m) = (util::expand(&add(a, b)), util::expand(&sub(a, b)));
                let h = mul(c, &half);
                let (s, u, v) = match (y.head_name()?, x.head_name()?) {
                    ("Sin", "Sin") => (-1, call("Cos", &[&p]), call("Cos", &[&m])),
                    ("Cos", "Cos") => (1, call("Cos", &[&p]), call("Cos", &[&m])),
                    ("Sin", _) => (1, call("Sin", &[&p]), call("Sin", &[&m])),
                    _ => (1, call("Sin", &[&p]), util::neg(&call("Sin", &[&m]))),
                };
                for (e, s) in [(u, s), (v, 1)] {
                    let (r, e) = util::coeff(&e);
                    if !r.is_zero() {
                        next.push((util::product(vec![h.clone(), int(s), Expr::rat(r)]), e));
                    }
                }
            }
            acc = next;
        }
        out.extend(acc.iter().map(|(c, y)| mul(c, y)));
    }
    changed.then(|| util::sum(out))
}
