//! The number that every real number is below, e^x and ln y, roots of every kind: each made from the axiom that the real numbers have
//! no gaps, and each with the few properties that the proof files use.
//!
//! e^x is the least number that no (1 + x r)^n with n r = 1 and 1 + x r > 0 exceeds. What a file supposes of it is GROWS, and one
//! lemma (`expoOnly`) says that no other function has these properties.
use super::*;

/// `there is n` and its inverse r, with y = (1 + x r)^n
fn member(x: &Term, y: &Term) -> Term {
    let (n, r) = (name("qa"), name("qb"));
    let b = plus(&number(1), &times(x, &r));
    some("qa", &some("qb", &and(&nat(&n), &and(&eq(&times(&n, &r), &number(1)), &and(&pos(&b), &eq(y, &power(&b, &n)))))))
}
/// s is the least number that nothing with the property p exceeds
fn least(p: &dyn Fn(&Term) -> Term, s: &Term) -> Term {
    let (u, b) = (name("xd"), name("rc"));
    let below = |t: &Term| all("xd", &imp(&p(&u), &le(&u, t)));
    and(&real(s), &and(&below(s), &all("rc", &imp(&real(&b), &imp(&below(&b), &le(s, &b))))))
}
fn le_of(w: &mut Writer, f: &Fact) -> Done { let [s, t] = f.says.of("<=").ok_or(())?; let (s, t) = (s.clone(), t.clone()); Ok(w.lemma("leUse", &[&s, &t], &[f])) }
fn to_le(w: &mut Writer, s: &Term, t: &Term, f: &Fact) -> Fact { let f = w.recast("0<=", f, &minus(t, s)); w.lemma("leMake", &[s, t], &[&f]) }

pub fn growth(m: &mut Maker) {
    // `the` in a lemma of its own: written out, one property would stand inside the other with the same letters
    m.lemma("chosen", "(all Pa (all ub (=> (some ua (Pa ua)) (= ub (the ua (Pa ua))) (Pa ub))))", |w, g| {
        let (p, x) = (name("Pa"), name("uc"));
        let the = call("the", &[&fun("ua", &p.apply(&name("ua")))]);
        let f = open(w, &g[0], "uc", &p.apply(&the), |w, _| {
            let c = w.rule_ax("choice num", "(all Pa (all xa (=> (Pa xa) (Pa (the ua (Pa ua))))))");
            let c = w.rule_sp(&c, &[&p, &x]);
            let h = w.rule_as(&p.apply(&x));
            Ok(w.rule_mp(&c, &[&h]))
        })?;
        let e = w.turned(&g[1]);
        Ok(w.rule_rw("ua", &p.apply(&name("ua")), &e, &f))
    });
    let [x, y, n, k] = ["xa", "xb", "na", "ma"].map(name);
    let one = number(1);
    // ---------- powers ----------
    m.lemma("powGrow", "(all xa (all na (=> (<= 0 xa) (Nat na) (<= 0 (- (- (^ xa na) 1) (* na (- xa 1)))))))", |w, g| {
        let f = |t: &Term| minus(&minus(&power(&x, t), &one), &times(t, &minus(&x, &one)));
        let z0 = w.lemma("nnZero", &[], &[]);
        let z0 = w.recast("0<=", &z0, &f(&number(0)));
        let u = name("ua");
        induct(w, &fun("ua", &nn(&f(&u))), &n, &g[1], &z0, |w, nk, i| {
            // The step: x f(k) + k (x - 1)^2 + 0 is f(k + 1)
            let k = name("ka");
            let (a, rx) = (w.lemma("nnMul", &[&x, &f(&k)], &[&g[0], i]), w.lemma("nnReal", &[&x], &[&g[0]]));
            let d = minus(&x, &one);
            let rd = by(w, &[&rx], &real(&d))?;
            let (s, nk2) = (w.lemma("nnSquare", &[&d], &[&rd]), w.lemma("natNn", &[&k], &[nk]));
            let b = w.lemma("nnMul", &[&k, &times(&d, &d)], &[&nk2, &s]);
            let c = w.lemma("nnAdd", &[&times(&x, &f(&k)), &times(&k, &times(&d, &d))], &[&a, &b]);
            let next = plus(&k, &one);
            let e = w.lemma("powNext", &[&x, &k], &[nk]);
            let at = |p: &Term| nn(&minus(&minus(p, &one), &times(&next, &d)));
            let c = w.recast("0<=", &c, &minus(&minus(&times(&x, &power(&x, &k)), &one), &times(&next, &d)));
            let e = w.turned(&e);
            Ok(w.rule_rw("ua", &at(&u), &e, &c))
        })
    });
    m.lemma("nnPow", "(all xa (all na (=> (<= 0 xa) (Nat na) (<= 0 (^ xa na)))))", |w, g| {
        let u = name("ua");
        let o = w.rule_li(&1.into());
        let o = w.lemma("posNn", &[&one], &[&o]);
        let o = w.recast("0<=", &o, &power(&x, &number(0)));
        induct(w, &fun("ua", &nn(&power(&x, &u))), &n, &g[1], &o, |w, nk, i| {
            let k = name("ka");
            let f = w.lemma("nnMul", &[&x, &power(&x, &k)], &[&g[0], i]);
            let e = w.lemma("powNext", &[&x, &k], &[nk]);
            let e = w.turned(&e);
            Ok(w.rule_rw("ua", &nn(&u), &e, &f))
        })
    });
    m.lemma("mulPow", "(all xa (all xb (all na (=> (Nat na) (= (^ (* xa xb) na) (* (^ xa na) (^ xb na)))))))", |w, g| {
        let same = |t: &Term| eq(&power(&times(&x, &y), t), &times(&power(&x, t), &power(&y, t)));
        let z0 = w.rule_ri(&power(&times(&x, &y), &number(0)), &times(&power(&x, &number(0)), &power(&y, &number(0))));
        induct(w, &fun("ua", &same(&name("ua"))), &n, &g[0], &z0, |w, nk, i| {
            let k = name("ka");
            let v = [times(&x, &y), x.clone(), y.clone()].map(|b| w.lemma("powNext", &[&b, &k], &[nk]));
            by(w, &[&v[0], &v[1], &v[2], i], &same(&plus(&k, &one)))
        })
    });
    m.lemma("powMul", "(all xa (all na (all ma (=> (Nat na) (Nat ma) (= (^ xa (* na ma)) (^ (^ xa na) ma))))))", |w, g| {
        let b = power(&x, &n);
        let same = |t: &Term| eq(&power(&x, &times(&n, t)), &power(&b, t));
        let u = name("ua");
        let z0 = { let e = w.rule_ri(&number(0), &times(&n, &number(0))); let f = w.rule_ri(&power(&x, &number(0)), &power(&b, &number(0))); w.rule_rw("ua", &eq(&power(&x, &u), &power(&b, &number(0))), &e, &f) };
        induct(w, &fun("ua", &same(&u)), &k, &g[1], &z0, |w, nk, i| {
            let k = name("ka");
            let t = times(&n, &k);
            let nt = w.lemma("natMul", &[&n, &k], &[&g[0], nk]);
            let (e, f) = (w.lemma("powAdd", &[&x, &t, &n], &[&nt, &g[0]]), w.lemma("powNext", &[&b, &k], &[nk]));
            let next = plus(&k, &one);
            let s = w.rule_ri(&plus(&t, &n), &times(&n, &next));
            let e = w.rule_rw("ua", &eq(&power(&x, &u), &times(&power(&x, &t), &b)), &s, &e);
            by(w, &[&e, &f, i], &same(&next))
        })
    });
    m.lemma("powUp", "(all xa (all xb (all na (=> (<= 0 xa) (<= 0 (- xb xa)) (Nat na) (<= 0 (- (^ xb na) (^ xa na)))))))", |w, g| {
        let d = |t: &Term| minus(&power(&y, t), &power(&x, t));
        let u = name("ua");
        let z0 = w.lemma("nnZero", &[], &[]);
        let z0 = w.recast("0<=", &z0, &d(&number(0)));
        let ny = w.lemma("nnAdd", &[&x, &minus(&y, &x)], &[&g[0], &g[1]]);
        let ny = w.recast("0<=", &ny, &y);
        induct(w, &fun("ua", &nn(&d(&u))), &n, &g[2], &z0, |w, nk, i| {
            // y (y^k - x^k) + (y - x) x^k
            let k = name("ka");
            let a = w.lemma("nnMul", &[&y, &d(&k)], &[&ny, i]);
            let p = w.lemma("nnPow", &[&x, &k], &[&g[0], nk]);
            let b = w.lemma("nnMul", &[&minus(&y, &x), &power(&x, &k)], &[&g[1], &p]);
            let c = w.lemma("nnAdd", &[&times(&y, &d(&k)), &times(&minus(&y, &x), &power(&x, &k))], &[&a, &b]);
            let c = w.recast("0<=", &c, &minus(&times(&y, &power(&y, &k)), &times(&x, &power(&x, &k))));
            let (e, f) = (w.lemma("powNext", &[&y, &k], &[nk]), w.lemma("powNext", &[&x, &k], &[nk]));
            let (e, f) = (w.turned(&e), w.turned(&f));
            let c = w.rule_rw("ua", &nn(&minus(&u, &times(&x, &power(&x, &k)))), &e, &c);
            Ok(w.rule_rw("ua", &nn(&minus(&power(&y, &plus(&k, &one)), &u)), &f, &c))
        })
    });
    m.lemma("squareOver", "(all xa (=> (Real xa) (Pos (+ (+ (* xa xa) 1) xa))))", |w, g| by(w, &[&g[0]], &pos(&plus(&plus(&times(&x, &x), &one), &x))));
    // ---------- no real number is above all natural ones ----------
    m.lemma("archimedes", "(all xa (=> (Real xa) (some ub (& (Nat ub) (Pos (- ub xa))))))", |w, g| {
        let goal = some("ub", &and(&nat(&name("ub")), &pos(&minus(&name("ub"), &x))));
        let (u, s) = (name("xd"), name("sa"));
        let f = w.suppose::<()>(&not(&goal), |w, no| {
            let no_ = name("False");
            let below = |t: &Term| all("xd", &imp(&nat(&u), &le(&u, t)));
            let under = inside(w, &below(&x), &mut vec![], |w, h, _| {
                let ru = w.lemma("natReal", &[&u], &[&h[0]]);
                let d = minus(&x, &u);
                let rd = by(w, &[&ru, &g[0]], &real(&d))?;
                let f = w.suppose::<()>(&pos(&neg(&d)), |w, p| { let p = w.recast("Pos", p, &minus(&u, &x)); let f = made(w, &goal, &u, &[&h[0], &p])?; Ok(w.clash(&f, no, &no_)) })?;
                let f = w.lemma("nnContrary", &[&d], &[&rd, &f]);
                Ok(w.lemma("leMake", &[&u, &x], &[&f]))
            })?;
            let one_ = { let z = w.lemma("natZero", &[], &[]); w.there_is("xd", &nat(&u), &number(0), &z) };
            let reals = inside(w, &all("xd", &imp(&nat(&u), &real(&u))), &mut vec![], |w, h, _| Ok(w.lemma("natReal", &[&u], &[&h[0]])))?;
            let f = sup(w, &|t| nat(t), &one_, &reals, &x, &g[0], &under)?;
            open(w, &f, "sa", &no_, |w, h| {
                let t = minus(&s, &one);
                let less = inside(w, &below(&t), &mut vec![], |w, v, _| {
                    let nu = w.lemma("natNext", &[&u], &[&v[0]]);
                    let f = w.rule_sp(&h[1], &[&plus(&u, &one)]);
                    let f = w.rule_mp(&f, &[&nu]);
                    let f = le_of(w, &f)?;
                    Ok(to_le(w, &u, &t, &f))
                })?;
                let rt = by(w, &[&h[0]], &real(&t))?;
                let f = w.rule_sp(&h[2], &[&t]);
                let f = w.rule_mp(&f, &[&rt, &less]);
                let f = le_of(w, &f)?;
                let f = w.recast("0<=", &f, &number(-1));
                let p = w.rule_li(&1.into());
                let p = w.recast("Pos", &p, &neg(&number(-1)));
                Ok(w.lemma("nnClash", &[&number(-1)], &[&f, &p]))
            })
        })?;
        Ok(w.lemma("contrary", &[&goal], &[&f]))
    });
    exponentials(m);
    roots(m);
    // ---------- a prime that divides a product, for whole numbers ----------
    let div_ = |p: &str, a: &str| format!("(some ud (& (whole ud) (= {a} (* {p} ud))))");
    m.lemma("primeWhole", &format!("(all na (all ma (all mb (=> (prime na) (whole ma) (whole mb) {} (| {} {})))))", div_("na", "(* ma mb)"), div_("na", "ma"), div_("na", "mb")), |w, g| {
        let (a, b) = (name("ma"), name("mb"));
        let goal = or(&div(&n, &a), &div(&n, &b));
        let ca = w.lemma("wholeCases", &[&a], &[&g[1]]);
        let cb = w.lemma("wholeCases", &[&b], &[&g[2]]);
        // For s and t, which are a or -a and b or -b
        let there = |w: &mut Writer, s: (&Term, i64, &Fact), t: (&Term, i64, &Fact)| -> Done { open(w, &g[3], "qc", &goal, |w, h| {
            let c = name("qc");
            let (ts, tt) = (if s.1 < 0 { neg(s.0) } else { s.0.clone() }, if t.1 < 0 { neg(t.0) } else { t.0.clone() });
            let v = if s.1 * t.1 < 0 { neg(&c) } else { c.clone() };
            let e = by(w, &[&h[1]], &eq(&times(&ts, &tt), &times(&n, &v)))?;
            // v is natural, or n v = s t is 0 and one of them is 0 = n * 0
            let wv = by(w, &[&h[0]], &whole(&v))?;
            let pn = { let f = w.lemma("primeAbove", &[&n], &[&g[0]]); let o = w.rule_li(&1.into()); let f = w.lemma("posAdd", &[&minus(&n, &one), &one], &[&f, &o]); w.recast("Pos", &f, &n) };
            let nv = { let p = w.lemma("natMul", &[&ts, &tt], &[s.2, t.2]); let p = w.lemma("natNn", &[&times(&ts, &tt)], &[&p]); let p = w.rule_rw("ua", &nn(&name("ua")), &e, &p); w.lemma("nnDivide", &[&n, &v], &[&pn, &p]) };
            let nv = w.lemma("wholeNat", &[&v], &[&wv, &nv]);
            let f = made(w, &multiple(&n, &times(&ts, &tt)), &v, &[&nv, &e])?;
            let f = w.lemma("primeSplit", &[&n, &ts, &tt], &[&g[0], s.2, t.2, &f]);
            let side = |w: &mut Writer, h: &Fact, x: (&Term, i64)| open(w, h, "rb", &div(&n, x.0), |w, h| { let c = name("rb"); let v = if x.1 < 0 { neg(&c) } else { c.clone() }; let wc = w.lemma("natWhole", &[&c], &[&h[0]]); made(w, &div(&n, x.0), &v, &[&wc, &h[1]]) });
            w.cases(&f, &goal, |w, h| { let f = side(w, h, (s.0, s.1))?; Ok(w.left(&f, &div(&n, &b))) }, |w, h| { let f = side(w, h, (t.0, t.1))?; Ok(w.right(&div(&n, &a), &f)) })
        }) };
        w.cases(&ca, &goal, |w, h| w.cases(&cb, &goal, |w, j| there(w, (&a, 1, h), (&b, 1, j)), |w, j| there(w, (&a, 1, h), (&b, -1, j))), |w, h| w.cases(&cb, &goal, |w, j| there(w, (&a, -1, h), (&b, 1, j)), |w, j| there(w, (&a, -1, h), (&b, -1, j))))
    });
}
/// The least number that is not exceeded: `some sa (...)`, from one member, that all are real, and a number b that is not exceeded
fn sup(w: &mut Writer, p: &dyn Fn(&Term) -> Term, one: &Fact, are_real: &Fact, b: &Term, rb: &Fact, under: &Fact) -> Done {
    let (u, s) = (name("xd"), name("sa"));
    let f = ax(w, "complete");
    let f = w.rule_sp(&f, &[&fun("xd", &p(&u))]);
    let there = { let body = and(&real(&name("rc")), &all("xd", &imp(&p(&u), &le(&u, &name("rc"))))); let h = w.both(rb, under); w.there_is("rc", &body, b, &h) };
    let f = w.rule_mp(&f, &[one, are_real, &there]);
    if f.says.same(&some("sa", &least(p, &s))) { Ok(f) } else { eprintln!("{}\n{}", f.says, some("sa", &least(p, &s))); Err(()) }
}
/// What a file supposes of e^x
pub fn grows(f: &Term) -> Term {
    let (x, y) = (name("xa"), name("xb"));
    let above = all("xa", &imp(&real(&x), &and(&real(&f.apply(&x)), &le(&plus(&number(1), &x), &f.apply(&x)))));
    let sums = all("xa", &all("xb", &imp(&real(&x), &imp(&real(&y), &eq(&f.apply(&plus(&x, &y)), &times(&f.apply(&x), &f.apply(&y)))))));
    and(&above, &sums)
}
/// And of ln
pub fn undoes(f: &Term, l: &Term) -> Term { let x = name("xa"); all("xa", &imp(&pos(&x), &and(&real(&l.apply(&x)), &eq(&f.apply(&l.apply(&x)), &x)))) }

/// The parts of a member of the set for x: n natural, n r = 1, 1 + x r > 0, y = (1 + x r)^n; and that r is above 0
struct Part { f: [Fact; 4], pr: Fact }
fn opened(w: &mut Writer, h: &Fact, names: [&str; 2], goal: &Term, then: impl FnOnce(&mut Writer, Part) -> Done) -> Done {
    open(w, h, names[0], goal, |w, h| open(w, &h[0], names[1], goal, |w, v| {
        let (n, r) = (name(names[0]), name(names[1]));
        let pr = reciprocal(w, &n, &r, &v[0], &v[1])?;
        then(w, Part { f: [v[0].clone(), v[1].clone(), v[2].clone(), v[3].clone()], pr })
    }))
}
/// r is above 0 where n r = 1 and n is natural
fn reciprocal(w: &mut Writer, n: &Term, r: &Term, nn_: &Fact, e: &Fact) -> Done {
    let zn = w.deny::<()>(&zero(n), |w, z| { let f = by(w, &[z, e], &eq(&number(1), &number(0)))?; let o = w.lemma("oneNotZero", &[], &[]); Ok(w.clash(&f, &o, &name("False"))) })?;
    let l = w.lemma("natNn", &[n], &[nn_]);
    let c = w.lemma("nnCases", &[n], &[&l]);
    let goal = pos(n);
    let pn = w.cases::<()>(&c, &goal, |_, h| Ok(h.clone()), |w, h| Ok(w.clash(h, &zn, &goal)))?;
    let o = w.rule_li(&1.into());
    let e = w.turned(e);
    let f = w.rule_rw("ua", &pos(&name("ua")), &e, &o);
    Ok(w.lemma("posDivide", &[n, r], &[&pn, &f]))
}

fn exponentials(m: &mut Maker) {
    let [x, y, n, k, r, q] = ["xa", "xb", "na", "ma", "ra", "rb"].map(name);
    let one = number(1);
    let base = |x: &Term, r: &Term| plus(&number(1), &times(x, r));
    // (1 + x r)^n does not get smaller when n is taken m times and r is divided by m
    m.lemma("growStep", "(all xa (all na (all ra (all ma (all rb (=> (Real xa) (Nat na) (= (* na ra) 1) (Pos (+ 1 (* xa ra))) (Nat ma) (= (* ma rb) 1) (& (Pos (+ 1 (* xa (* ra rb)))) (<= 0 (- (^ (+ 1 (* xa (* ra rb))) (* na ma)) (^ (+ 1 (* xa ra)) na))))))))))", |w, g| {
        let [_, nn_, _, p, nm, em] = g else { return Err(()) };
        let pq = reciprocal(w, &k, &q, nm, em)?;
        let (b, c) = (base(&x, &r), base(&x, &times(&r, &q)));
        // c = q ((m - 1) + b), and m is at least 1
        let l1 = { let l = w.lemma("natNn", &[&k], &[nm]); let c = w.lemma("nnCases", &[&k], &[&l]); let pk = w.cases::<()>(&c, &pos(&k), |_, h| Ok(h.clone()), |w, h| { let f = by(w, &[h, em], &eq(&one, &number(0)))?; let o = w.lemma("oneNotZero", &[], &[]); Ok(w.clash(&f, &o, &pos(&k))) })?; w.lemma("natGap", &[&k], &[nm, &pk]) };
        let s = w.lemma("posNnAdd", &[&b, &minus(&k, &one)], &[p, &l1]);
        let s = w.lemma("posMul", &[&q, &plus(&b, &minus(&k, &one))], &[&pq, &s]);
        let e = by(w, &[em], &eq(&times(&q, &plus(&b, &minus(&k, &one))), &c))?;
        let pc = w.rule_rw("ua", &pos(&name("ua")), &e, &s);
        // c^m >= 1 + m (c - 1) = b
        let nc = w.lemma("posNn", &[&c], &[&pc]);
        let f = w.lemma("powGrow", &[&c, &k], &[&nc, nm]);
        let e = by(w, &[em], &eq(&minus(&minus(&power(&c, &k), &one), &times(&k, &minus(&c, &one))), &minus(&power(&c, &k), &b)))?;
        let f = w.rule_rw("ua", &nn(&name("ua")), &e, &f);
        let nb = w.lemma("posNn", &[&b], &[p]);
        let f = w.lemma("powUp", &[&b, &power(&c, &k), &n], &[&nb, &f, nn_]);
        let e = w.lemma("powMul", &[&c, &k, &n], &[nm, nn_]);
        let e = w.turned(&e);
        let f = w.rule_rw("ua", &nn(&minus(&name("ua"), &power(&b, &n))), &e, &f);
        let s = w.rule_ri(&times(&k, &n), &times(&n, &k));
        let f = w.rule_rw("ua", &nn(&minus(&power(&c, &name("ua")), &power(&b, &n))), &s, &f);
        Ok(w.both(&pc, &f))
    });
    // Members for x and y whose product is not above 0: a member for x + y is at least as large as their product
    let (u, v, t) = (name("ea"), name("sb"), name("ta"));
    let (mu, mv) = (member(&x, &u), member(&y, &v));
    let more = |s: &Term| some("ta", &and(&member(s, &t), &nn(&minus(&t, &times(&u, &v)))));
    m.lemma("growPair", &format!("(all xa (all xb (all ea (all sb (=> (Real xa) (Real xb) (<= 0 (- (* xa xb))) {mu} {mv} {})))))", more(&plus(&x, &y))), |w, g| {
        let goal = more(&plus(&x, &y));
        opened(w, &g[3], ["na", "ra"], &goal, |w, a| opened(w, &g[4], ["ma", "rb"], &goal, |w, b| {
            let (s, t) = (times(&r, &q), times(&n, &k));
            let first = w.lemma("growStep", &[&x, &n, &r, &k, &q], &[&g[0], &a.f[0], &a.f[1], &a.f[2], &b.f[0], &b.f[1]]);
            let second = w.lemma("growStep", &[&y, &k, &q, &n, &r], &[&g[1], &b.f[0], &b.f[1], &b.f[2], &a.f[0], &a.f[1]]);
            let (p1, l1) = w.halves(&first).ok_or(())?;
            let (_, l2) = w.halves(&second).ok_or(())?;
            // The second one with the same exponent and the same reciprocal
            let e = w.rule_ri(&times(&k, &n), &t);
            let bv = power(&base(&y, &q), &k);
            let l2 = w.rule_rw("ua", &nn(&minus(&power(&base(&y, &times(&q, &r)), &name("ua")), &bv)), &e, &l2);
            let e = w.rule_ri(&times(&q, &r), &s);
            let l2 = w.rule_rw("ua", &nn(&minus(&power(&base(&y, &name("ua")), &t), &bv)), &e, &l2);
            let (_, p2) = { let (p, _) = w.halves(&second).ok_or(())?; let p = w.rule_rw("ua", &pos(&base(&y, &name("ua"))), &e, &p); (0, p) };
            let (cx, cy, cs) = (base(&x, &s), base(&y, &s), base(&plus(&x, &y), &s));
            let nt = w.lemma("natMul", &[&n, &k], &[&a.f[0], &b.f[0]]);
            let est = by(w, &[&a.f[1], &b.f[1]], &eq(&times(&t, &s), &one))?;
            // cs = cx cy + (- x y) s s
            let ps = w.lemma("posMul", &[&r, &q], &[&a.pr, &b.pr]);
            let pp = w.lemma("posMul", &[&cx, &cy], &[&p1, &p2]);
            let ss = w.lemma("posMul", &[&s, &s], &[&ps, &ps]);
            let ss = w.lemma("posNn", &[&times(&s, &s)], &[&ss]);
            let d = w.lemma("nnMul", &[&neg(&times(&x, &y)), &times(&s, &s)], &[&g[2], &ss]);
            let pc = w.lemma("posNnAdd", &[&times(&cx, &cy), &times(&neg(&times(&x, &y)), &times(&s, &s))], &[&pp, &d]);
            let pc = w.recast("Pos", &pc, &cs);
            let d = w.recast("0<=", &d, &minus(&cs, &times(&cx, &cy)));
            let npp = w.lemma("posNn", &[&times(&cx, &cy)], &[&pp]);
            let up = w.lemma("powUp", &[&times(&cx, &cy), &cs, &t], &[&npp, &d, &nt]);
            let e = w.lemma("mulPow", &[&cx, &cy, &t], &[&nt]);
            let up = w.rule_rw("ua", &nn(&minus(&power(&cs, &t), &name("ua"))), &e, &up);
            // u v <= cx^t cy^t
            let (ax_, ay) = (power(&cx, &t), power(&cy, &t));
            let bu = power(&base(&x, &r), &n);
            let nn1 = { let f = w.lemma("posNn", &[&cy], &[&p2]); w.lemma("nnPow", &[&cy, &t], &[&f, &nt]) };
            let nn2 = { let f = w.lemma("posNn", &[&base(&x, &r)], &[&a.f[2]]); w.lemma("nnPow", &[&base(&x, &r), &n], &[&f, &a.f[0]]) };
            let f1 = w.lemma("nnMul", &[&minus(&ax_, &bu), &ay], &[&l1, &nn1]);
            let f2 = w.lemma("nnMul", &[&bu, &minus(&ay, &bv)], &[&nn2, &l2]);
            let f = w.lemma("nnAdd", &[&times(&minus(&ax_, &bu), &ay), &times(&bu, &minus(&ay, &bv))], &[&f1, &f2]);
            let f = w.lemma("nnAdd", &[&plus(&times(&minus(&ax_, &bu), &ay), &times(&bu, &minus(&ay, &bv))), &minus(&power(&cs, &t), &times(&ax_, &ay))], &[&f, &up]);
            let e = by(w, &[&a.f[3], &b.f[3]], &eq(&plus(&plus(&times(&minus(&ax_, &bu), &ay), &times(&bu, &minus(&ay, &bv))), &minus(&power(&cs, &t), &times(&ax_, &ay))), &minus(&power(&cs, &t), &times(&u, &v))))?;
            let f = w.rule_rw("ua", &nn(&name("ua")), &e, &f);
            let top = power(&cs, &t);
            let own = belongs(w, &plus(&x, &y), &top, &t, &s, &nt, &est, &pc)?;
            let b = w.both(&own, &f);
            let (tn, body) = goal.binds("some").ok_or(())?;
            Ok(w.there_is(&tn, &body, &top, &b))
        }))
    });
    m.lemma("growOne", &format!("(all ea (=> {} (= ea 1)))", member(&number(0), &u)), |w, g| {
        let goal = eq(&u, &one);
        opened(w, &g[0], ["na", "ra"], &goal, |w, a| {
            let e = w.rule_ri(&base(&number(0), &r), &one);
            let f = w.rule_rw("ua", &eq(&u, &power(&name("ua"), &n)), &e, &a.f[3]);
            let z0 = w.rule_ri(&power(&one, &number(0)), &one);
            let h = induct(w, &fun("ua", &eq(&power(&one, &name("ua")), &one)), &n, &a.f[0], &z0, |w, nk, i| { let e = w.lemma("powNext", &[&one, &name("ka")], &[nk]); by(w, &[&e, i], &eq(&power(&one, &plus(&name("ka"), &one)), &one)) })?;
            by(w, &[&f, &h], &goal)
        })
    });
    // There is a member above 0, with n as large as one likes
    m.lemma("growSome", &format!("(all xa (=> (Real xa) (some ea (& (Pos ea) {}))))", member(&x, &u)), |w, g| {
        let goal = some("ea", &and(&pos(&u), &member(&x, &u)));
        let rm = by(w, &[&g[0]], &real(&neg(&x)))?;
        let f = w.lemma("archimedes", &[&neg(&x)], &[&rm]);
        open(w, &f, "ma", &goal, |w, h| {
            let t = plus(&k, &one);
            let nt = w.lemma("natNext", &[&k], &[&h[0]]);
            let (l, o) = (w.lemma("natNn", &[&k], &[&h[0]]), w.rule_li(&1.into()));
            let pt = { let f = w.lemma("posNnAdd", &[&one, &k], &[&o, &l]); w.recast("Pos", &f, &t) };
            let s = inv(&t);
            let (ps, zt) = (w.lemma("posInv", &[&t], &[&pt]), w.lemma("posNotZero", &[&t], &[&pt]));
            let e = w.lemma("inverse", &[&t], &[&zt]);
            let b = base(&x, &s);
            let f = { let f = w.lemma("posAdd", &[&minus(&k, &neg(&x)), &one], &[&h[1], &o]); w.lemma("posMul", &[&plus(&minus(&k, &neg(&x)), &one), &s], &[&f, &ps]) };
            let q = by(w, &[&e], &eq(&times(&plus(&minus(&k, &neg(&x)), &one), &s), &b))?;
            let pb = w.rule_rw("ua", &pos(&name("ua")), &q, &f);
            let top = power(&b, &t);
            let own = belongs(w, &x, &top, &t, &s, &nt, &e, &pb)?;
            let p = w.lemma("posPow", &[&b, &t], &[&pb, &nt]);
            let f = w.both(&p, &own);
            let (tn, body) = goal.binds("some").ok_or(())?;
            Ok(w.there_is(&tn, &body, &top, &f))
        })
    });
    m.lemma("growReal", &format!("(all xa (all ea (=> {} (Pos ea))))", member(&x, &u)), |w, g| {
        let goal = pos(&u);
        opened(w, &g[0], ["na", "ra"], &goal, |w, a| { let p = w.lemma("posPow", &[&base(&x, &r), &n], &[&a.f[2], &a.f[0]]); let e = w.turned(&a.f[3]); Ok(w.rule_rw("ua", &goal.swap(&u, &name("ua")), &e, &p)) })
    });
    // y z <= 1 for members y of x and z of -x
    m.lemma("growBack", &format!("(all xa (all ea (all sb (=> (Real xa) {} {} (<= 0 (- 1 (* ea sb)))))))", member(&x, &u), member(&neg(&x), &v)), |w, g| {
        let goal = nn(&minus(&one, &times(&u, &v)));
        let mx = neg(&x);
        let rm = by(w, &[&g[0]], &real(&mx))?;
        let s = { let f = w.lemma("nnSquare", &[&x], &[&g[0]]); w.recast("0<=", &f, &neg(&times(&x, &mx))) };
        let f = w.lemma("growPair", &[&x, &mx, &u, &v], &[&g[0], &rm, &s, &g[1], &g[2]]);
        open(w, &f, "ta", &goal, |w, h| {
            // `open` takes the ands apart, and a member is no `and`
            let e = w.rule_ri(&plus(&x, &mx), &number(0));
            let f = w.rule_rw("ub", &member(&name("ub"), &t), &e, &h[0]);
            let f = w.lemma("growOne", &[&t], &[&f]);
            Ok(w.rule_rw("ua", &nn(&minus(&name("ua"), &times(&u, &v))), &f, &h[1]))
        })
    });
    let s = name("sa");
    let of = |x: &Term| { let x = x.clone(); move |y: &Term| member(&x, y) };
    let meaning = format!("(fun xa (the sa {}))", least(&of(&x), &s));
    m.line("");
    m.line(&format!("def expo {meaning}"));
    let expo = name("expo");
    m.lemma("expoIs", &format!("(all xa (=> (Real xa) {}))", least(&of(&x), &expo.apply(&x))), |w, g| {
        let f = w.lemma("growSome", &[&x], &[&g[0]]);
        let there = some("sa", &least(&of(&x), &s));
        let mx = neg(&x);
        let rm = by(w, &[&g[0]], &real(&mx))?;
        let there = open(w, &f, "ea", &there, |w, h| {
            let f = w.lemma("growSome", &[&mx], &[&rm]);
            open(w, &f, "sb", &there, |w, j| {
                // All members are at most 1/z
                let zv = w.lemma("posNotZero", &[&v], &[&j[0]]);
                let (iv, pv) = (w.lemma("inverse", &[&v], &[&zv]), w.lemma("posInv", &[&v], &[&j[0]]));
                let d = name("xd");
                let under = inside(w, &all("xd", &imp(&member(&x, &d), &le(&d, &inv(&v)))), &mut vec![], |w, h, _| {
                    let f = w.lemma("growBack", &[&x, &d, &v], &[&g[0], &h[0], &j[1]]);
                    let pv = w.lemma("posNn", &[&inv(&v)], &[&pv]);
                    let f = w.lemma("nnMul", &[&minus(&one, &times(&d, &v)), &inv(&v)], &[&f, &pv]);
                    let e = by(w, &[&iv], &eq(&times(&minus(&one, &times(&d, &v)), &inv(&v)), &minus(&inv(&v), &d)))?;
                    let f = w.rule_rw("ua", &nn(&name("ua")), &e, &f);
                    Ok(w.lemma("leMake", &[&d, &inv(&v)], &[&f]))
                })?;
                let some_ = w.there_is("xd", &member(&x, &d), &u, &h[1]);
                let reals = inside(w, &all("xd", &imp(&member(&x, &d), &real(&d))), &mut vec![], |w, h, _| { let p = w.lemma("growReal", &[&x, &d], &[&h[0]]); Ok(w.lemma("posReal", &[&d], &[&p])) })?;
                let rb = w.lemma("posReal", &[&inv(&v)], &[&pv]);
                sup(w, &of(&x), &some_, &reals, &inv(&v), &rb, &under)
            })
        })?;
        chosen(w, "expo", &meaning, &x, &there, "sa")
    });
    m.lemma("expoOver", &format!("(all xa (all ea (=> (Real xa) {} (<= 0 (- (expo xa) ea)))))", member(&x, &u)), |w, g| {
        let f = w.lemma("expoIs", &[&x], &[&g[0]]);
        let v = parts(w, &f);
        let f = w.rule_sp(&v[1], &[&u]);
        let f = w.rule_mp(&f, &[&g[1]]);
        le_of(w, &f)
    });
    m.lemma("expoUnder", &format!("(all xa (all xb (=> (Real xa) (Real xb) (all xd (=> {} (<= 0 (- xb xd)))) (<= 0 (- xb (expo xa))))))", member(&x, &name("xd"))), |w, g| {
        let f = w.lemma("expoIs", &[&x], &[&g[0]]);
        let v = parts(w, &f);
        let d = name("xd");
        let all_ = inside(w, &all("xd", &imp(&member(&x, &d), &le(&d, &y))), &mut vec![], |w, h, _| { let f = w.rule_sp(&g[2], &[&d]); let f = w.rule_mp(&f, &[&h[0]]); Ok(w.lemma("leMake", &[&d, &y], &[&f])) })?;
        let f = w.rule_sp(&v[2], &[&y]);
        let f = w.rule_mp(&f, &[&g[1], &all_]);
        le_of(w, &f)
    });
    m.lemma("expoReal", "(all xa (=> (Real xa) (& (Real (expo xa)) (Pos (expo xa)))))", |w, g| {
        let f = w.lemma("expoIs", &[&x], &[&g[0]]);
        let r_ = parts(w, &f)[0].clone();
        let ex = expo.apply(&x);
        let f = w.lemma("growSome", &[&x], &[&g[0]]);
        let p = open(w, &f, "ea", &pos(&ex), |w, h| { let l = w.lemma("expoOver", &[&x, &u], &[&g[0], &h[1]]); let f = w.lemma("posNnAdd", &[&u, &minus(&ex, &u)], &[&h[0], &l]); Ok(w.recast("Pos", &f, &ex)) })?;
        Ok(w.both(&r_, &p))
    });
    // For x and y whose product is not above 0
    m.lemma("expoPair", "(all xa (all xb (=> (Real xa) (Real xb) (<= 0 (- (* xa xb))) (<= 0 (- (expo (+ xa xb)) (* (expo xa) (expo xb)))))))", |w, g| {
        let s = plus(&x, &y);
        let rs = w.lemma("realAdd", &[&x, &y], &[&g[0], &g[1]]);
        let [a, b, c] = [&x, &y, &s].map(|t| expo.apply(t));
        let sure = |w: &mut Writer, t: &Term, r: &Fact| { let f = w.lemma("expoReal", &[t], &[r]); w.halves(&f).ok_or(()) };
        let ((_, pa), (rc, _)) = (sure(w, &x, &g[0])?, sure(w, &s, &rs)?);
        let d = name("xd");
        // t is at most c / z, if t z <= c
        let over = |w: &mut Writer, z: &Term, pz: &Fact, t: &Term, f: &Fact| -> Done {
            let (iz, zz) = (w.lemma("posInv", &[z], &[pz]), w.lemma("posNotZero", &[z], &[pz]));
            let e = w.lemma("inverse", &[z], &[&zz]);
            let iz = w.lemma("posNn", &[&inv(z)], &[&iz]);
            let f = w.lemma("nnMul", &[&minus(&c, &times(t, z)), &inv(z)], &[f, &iz]);
            let e = by(w, &[&e], &eq(&times(&minus(&c, &times(t, z)), &inv(z)), &minus(&times(&c, &inv(z)), t)))?;
            Ok(w.rule_rw("ua", &nn(&name("ua")), &e, &f))
        };
        // and t z <= c, if t is at most c / z
        let back = |w: &mut Writer, z: &Term, pz: &Fact, t: &Term, f: &Fact| -> Done {
            let zz = w.lemma("posNotZero", &[z], &[pz]);
            let e = w.lemma("inverse", &[z], &[&zz]);
            let nz = w.lemma("posNn", &[z], &[pz]);
            let f = w.lemma("nnMul", &[&minus(&times(&c, &inv(z)), t), z], &[f, &nz]);
            let e = by(w, &[&e], &eq(&times(&minus(&times(&c, &inv(z)), t), z), &minus(&c, &times(t, z))))?;
            Ok(w.rule_rw("ua", &nn(&name("ua")), &e, &f))
        };
        let quotient_real = |w: &mut Writer, z: &Term, pz: &Fact| -> Done { let i = w.lemma("posInv", &[z], &[pz]); let i = w.lemma("posReal", &[&inv(z)], &[&i]); Ok(w.lemma("realMul", &[&c, &inv(z)], &[&rc, &i])) };
        // E(x) v <= c for each member v of y
        let first = inside(w, &all("sb", &imp(&member(&y, &v), &nn(&minus(&c, &times(&a, &v))))), &mut vec![], |w, h, _| {
            let pv = w.lemma("growReal", &[&y, &v], &[&h[0]]);
            let each = inside(w, &all("xd", &imp(&member(&x, &d), &nn(&minus(&times(&c, &inv(&v)), &d)))), &mut vec![], |w, j, goal| {
                let f = w.lemma("growPair", &[&x, &y, &d, &v], &[&g[0], &g[1], &g[2], &j[0], &h[0]]);
                open(w, &f, "ta", goal, |w, l| {
                    let o = w.lemma("expoOver", &[&s, &t], &[&rs, &l[0]]);
                    let f = w.lemma("nnAdd", &[&minus(&c, &t), &minus(&t, &times(&d, &v))], &[&o, &l[1]]);
                    let f = w.recast("0<=", &f, &minus(&c, &times(&d, &v)));
                    over(w, &v, &pv, &d, &f)
                })
            })?;
            let rq = quotient_real(w, &v, &pv)?;
            let f = w.lemma("expoUnder", &[&x, &times(&c, &inv(&v))], &[&g[0], &rq, &each]);
            back(w, &v, &pv, &a, &f)
        })?;
        let each = inside(w, &all("xd", &imp(&member(&y, &d), &nn(&minus(&times(&c, &inv(&a)), &d)))), &mut vec![], |w, h, _| {
            let f = w.rule_sp(&first, &[&d]);
            let f = w.rule_mp(&f, &[&h[0]]);
            let f = w.recast("0<=", &f, &minus(&c, &times(&d, &a)));
            over(w, &a, &pa, &d, &f)
        })?;
        let rq = quotient_real(w, &a, &pa)?;
        let f = w.lemma("expoUnder", &[&y, &times(&c, &inv(&a))], &[&g[1], &rq, &each]);
        let f = back(w, &a, &pa, &b, &f)?;
        Ok(w.recast("0<=", &f, &minus(&c, &times(&a, &b))))
    });
    m.lemma("expoZero", "(= (expo 0) 1)", |w, _| {
        let z0 = w.lemma("realZero", &[], &[]);
        let e0 = expo.apply(&number(0));
        let d = name("xd");
        let ro = w.number_real(&1.into());
        let each = inside(w, &all("xd", &imp(&member(&number(0), &d), &nn(&minus(&one, &d)))), &mut vec![], |w, h, _| { let e = w.lemma("growOne", &[&d], &[&h[0]]); let z = w.lemma("nnZero", &[], &[]); let z = w.recast("0<=", &z, &minus(&one, &one)); let e = w.turned(&e); Ok(w.rule_rw("ua", &nn(&minus(&one, &name("ua"))), &e, &z)) })?;
        let up = w.lemma("expoUnder", &[&number(0), &one], &[&z0, &ro, &each]);
        let f = w.lemma("growSome", &[&number(0)], &[&z0]);
        let low = open(w, &f, "ea", &nn(&minus(&e0, &one)), |w, h| { let f = w.lemma("expoOver", &[&number(0), &u], &[&z0, &h[1]]); let e = w.lemma("growOne", &[&u], &[&h[1]]); Ok(w.rule_rw("ua", &nn(&minus(&e0, &name("ua"))), &e, &f)) })?;
        let up = w.recast("0<=", &up, &neg(&minus(&e0, &one)));
        let f = w.lemma("nnBoth", &[&minus(&e0, &one)], &[&low, &up]);
        Ok(w.lemma("zeroSub", &[&e0, &one], &[&f]))
    });
    m.lemma("expoBack", "(all xa (=> (Real xa) (= (* (expo xa) (expo (- xa))) 1)))", |w, g| {
        let mx = neg(&x);
        let rm = by(w, &[&g[0]], &real(&mx))?;
        let (a, b) = (expo.apply(&x), expo.apply(&mx));
        let sure = |w: &mut Writer, t: &Term, r: &Fact| { let f = w.lemma("expoReal", &[t], &[r]); w.halves(&f).ok_or(()) };
        let ((ra, pa), (rb, _)) = (sure(w, &x, &g[0])?, sure(w, &mx, &rm)?);
        let xx = times(&x, &x);
        let sq = w.lemma("nnSquare", &[&x], &[&g[0]]);
        let s = w.recast("0<=", &sq, &neg(&times(&x, &mx)));
        let up = w.lemma("expoPair", &[&x, &mx], &[&g[0], &rm, &s]);
        let e = w.rule_ri(&plus(&x, &mx), &number(0));
        let up = w.rule_rw("ua", &nn(&minus(&expo.apply(&name("ua")), &times(&a, &b))), &e, &up);
        let e = w.lemma("expoZero", &[], &[]);
        let up = w.rule_rw("ua", &nn(&minus(&name("ua"), &times(&a, &b))), &e, &up);
        // And it is not below 1, for d = 1 - a b would be above x x / n for a large n
        let d = minus(&one, &times(&a, &b));
        let rab = w.lemma("realMul", &[&a, &b], &[&ra, &rb]);
        let rd = by(w, &[&rab], &real(&times(&minus(&times(&a, &b), &one), &one)))?;
        let rd = w.recast("Real", &rd, &minus(&times(&a, &b), &one));
        let low = w.suppose::<()>(&pos(&neg(&minus(&times(&a, &b), &one))), |w, h| {
            let pd = w.recast("Pos", h, &d);
            let (zd, pi) = (w.lemma("posNotZero", &[&d], &[&pd]), w.lemma("posInv", &[&d], &[&pd]));
            let id = w.lemma("inverse", &[&d], &[&zd]);
            // n > x x + 1 + x x / d
            let far = plus(&plus(&xx, &one), &times(&xx, &inv(&d)));
            let npi = w.lemma("posNn", &[&inv(&d)], &[&pi]);
            let part = w.lemma("nnMul", &[&xx, &inv(&d)], &[&sq, &npi]);
            let ri = w.lemma("nnReal", &[&times(&xx, &inv(&d))], &[&part]);
            let rxx = w.lemma("nnReal", &[&xx], &[&sq]);
            let ro = w.number_real(&1.into());
            let r1 = w.lemma("realAdd", &[&xx, &one], &[&rxx, &ro]);
            let rf = w.lemma("realAdd", &[&plus(&xx, &one), &times(&xx, &inv(&d))], &[&r1, &ri]);
            let f = w.lemma("archimedes", &[&far], &[&rf]);
            let no = name("False");
            open(w, &f, "na", &no, |w, h| {
                let s = inv(&n);
                // n is above x x + 1, and n d above x x
                let g1 = { let f = w.lemma("posNnAdd", &[&minus(&n, &far), &times(&xx, &inv(&d))], &[&h[1], &part]); w.recast("Pos", &f, &minus(&n, &plus(&xx, &one))) };
                let o = w.rule_li(&1.into());
                let xx1 = { let f = w.lemma("posNnAdd", &[&one, &xx], &[&o, &sq]); w.recast("Pos", &f, &plus(&xx, &one)) };
                let pn = { let f = w.lemma("posAdd", &[&minus(&n, &plus(&xx, &one)), &plus(&xx, &one)], &[&g1, &xx1]); w.recast("Pos", &f, &n) };
                let g2 = { let n1 = w.lemma("posNn", &[&plus(&xx, &one)], &[&xx1]); let f = w.lemma("posNnAdd", &[&minus(&n, &far), &plus(&xx, &one)], &[&h[1], &n1]); let f = w.lemma("posMul", &[&plus(&minus(&n, &far), &plus(&xx, &one)), &d], &[&f, &pd]); let e = by(w, &[&id], &eq(&times(&plus(&minus(&n, &far), &plus(&xx, &one)), &d), &minus(&times(&n, &d), &xx)))?; w.rule_rw("ua", &pos(&name("ua")), &e, &f) };
                let (zn, ps) = (w.lemma("posNotZero", &[&n], &[&pn]), w.lemma("posInv", &[&n], &[&pn]));
                let e = w.lemma("inverse", &[&n], &[&zn]);
                // 1 + x/n and 1 - x/n are above 0, because (x x + 1) + x and (x x + 1) - x are
                let side = |w: &mut Writer, t: &Term, rt: &Fact| -> Done {
                    let p = w.lemma("squareOver", &[t], &[rt]);
                    let e2 = w.rule_ri(&times(t, t), &xx);
                    let p = w.rule_rw("ua", &pos(&plus(&plus(&name("ua"), &one), t)), &e2, &p);
                    let f = w.lemma("posAdd", &[&minus(&n, &plus(&xx, &one)), &plus(&plus(&xx, &one), t)], &[&g1, &p]);
                    let f = w.lemma("posMul", &[&plus(&minus(&n, &plus(&xx, &one)), &plus(&plus(&xx, &one), t)), &s], &[&f, &ps]);
                    let e = by(w, &[&e], &eq(&times(&plus(&minus(&n, &plus(&xx, &one)), &plus(&plus(&xx, &one), t)), &s), &base(t, &s)))?;
                    Ok(w.rule_rw("ua", &pos(&name("ua")), &e, &f))
                };
                let (p1, p2) = (side(w, &x, &g[0])?, side(w, &mx, &rm)?);
                let (b1, b2) = (base(&x, &s), base(&mx, &s));
                let (t1, t2) = (power(&b1, &n), power(&b2, &n));
                let m1 = belongs(w, &x, &t1, &n, &s, &h[0], &e, &p1)?;
                let m2 = belongs(w, &mx, &t2, &n, &s, &h[0], &e, &p2)?;
                let (l1, l2) = (w.lemma("expoOver", &[&x, &t1], &[&g[0], &m1]), w.lemma("expoOver", &[&mx, &t2], &[&rm, &m2]));
                // a b >= t1 t2 = (b1 b2)^n >= 1 + n (b1 b2 - 1) = 1 - x x / n
                let nt2 = { let f = w.lemma("posPow", &[&b2, &n], &[&p2, &h[0]]); w.lemma("posNn", &[&t2], &[&f]) };
                let na_ = w.lemma("posNn", &[&a], &[&pa]);
                let f1 = w.lemma("nnMul", &[&minus(&a, &t1), &t2], &[&l1, &nt2]);
                let f2 = w.lemma("nnMul", &[&a, &minus(&b, &t2)], &[&na_, &l2]);
                let f = w.lemma("nnAdd", &[&times(&minus(&a, &t1), &t2), &times(&a, &minus(&b, &t2))], &[&f1, &f2]);
                let f = w.recast("0<=", &f, &minus(&times(&a, &b), &times(&t1, &t2)));
                let e3 = w.lemma("mulPow", &[&b1, &b2, &n], &[&h[0]]);
                let e3 = w.turned(&e3);
                let f = w.rule_rw("ua", &nn(&minus(&times(&a, &b), &name("ua"))), &e3, &f);
                let c = times(&b1, &b2);
                let nc = { let f = w.lemma("posMul", &[&b1, &b2], &[&p1, &p2]); w.lemma("posNn", &[&c], &[&f]) };
                let low = w.lemma("powGrow", &[&c, &n], &[&nc, &h[0]]);
                let f = w.lemma("nnAdd", &[&minus(&times(&a, &b), &power(&c, &n)), &minus(&minus(&power(&c, &n), &one), &times(&n, &minus(&c, &one)))], &[&f, &low]);
                // This sum is x x / n - d, and n times it is not below 0
                let npn = w.lemma("posNn", &[&n], &[&pn]);
                let sum = plus(&minus(&times(&a, &b), &power(&c, &n)), &minus(&minus(&power(&c, &n), &one), &times(&n, &minus(&c, &one))));
                let f = w.lemma("nnMul", &[&n, &sum], &[&npn, &f]);
                let e4 = by(w, &[&e], &eq(&times(&n, &sum), &neg(&minus(&times(&n, &d), &xx))))?;
                let f = w.rule_rw("ua", &nn(&name("ua")), &e4, &f);
                let q = w.recast("Pos", &g2, &neg(&neg(&minus(&times(&n, &d), &xx))));
                Ok(w.lemma("nnClash", &[&neg(&minus(&times(&n, &d), &xx))], &[&f, &q]))
            })
        })?;
        let low = w.lemma("nnContrary", &[&minus(&times(&a, &b), &one)], &[&rd, &low]);
        let up = w.recast("0<=", &up, &neg(&minus(&times(&a, &b), &one)));
        let f = w.lemma("nnBoth", &[&minus(&times(&a, &b), &one)], &[&low, &up]);
        Ok(w.lemma("zeroSub", &[&times(&a, &b), &one], &[&f]))
    });
    // Both signs of the product: from `expoPair` for x and y and for -x and -y, multiplied with what is above 0
    m.lemma("expoApart", "(all xa (all xb (=> (Real xa) (Real xb) (<= 0 (- (* xa xb))) (= (expo (+ xa xb)) (* (expo xa) (expo xb))))))", |w, g| {
        let s = plus(&x, &y);
        let rs = w.lemma("realAdd", &[&x, &y], &[&g[0], &g[1]]);
        let mut v = vec![];
        for (t, r) in [(&x, &g[0]), (&y, &g[1]), (&s, &rs)] {
            let f = w.lemma("expoReal", &[t], &[r]);
            let (_, p) = w.halves(&f).ok_or(())?;
            v.push((expo.apply(t), expo.apply(&neg(t)), p, w.lemma("expoBack", &[t], &[r])));
        }
        let up = w.lemma("expoPair", &[&x, &y], &[&g[0], &g[1], &g[2]]);
        let (rx, ry) = (by(w, &[&g[0]], &real(&neg(&x)))?, by(w, &[&g[1]], &real(&neg(&y)))?);
        let h = w.recast("0<=", &g[2], &neg(&times(&neg(&x), &neg(&y))));
        let low = w.lemma("expoPair", &[&neg(&x), &neg(&y)], &[&rx, &ry, &h]);
        let e = w.rule_ri(&plus(&neg(&x), &neg(&y)), &neg(&s));
        let low = w.rule_rw("ua", &nn(&minus(&expo.apply(&name("ua")), &times(&v[0].1, &v[1].1))), &e, &low);
        let [(a, a2, pa, ea), (b, b2, pb, eb), (c, c2, pc, ec)] = &v[..] else { return Err(()) };
        let all_ = times(&times(a, b), c);
        let p = { let f = w.lemma("posMul", &[a, b], &[pa, pb]); let f = w.lemma("posMul", &[&times(a, b), c], &[&f, pc]); w.lemma("posNn", &[&all_], &[&f]) };
        let low = w.lemma("nnMul", &[&all_, &minus(c2, &times(a2, b2))], &[&p, &low]);
        let d = minus(c, &times(a, b));
        let e = by(w, &[ea, eb, ec], &eq(&times(&all_, &minus(c2, &times(a2, b2))), &neg(&d)))?;
        let low = w.rule_rw("ua", &nn(&name("ua")), &e, &low);
        let f = w.lemma("nnBoth", &[&d], &[&up, &low]);
        Ok(w.lemma("zeroSub", &[c, &times(a, b)], &[&f]))
    });
    m.lemma("expoThere", &grows(&expo).to_string(), |w, _| {
        let whole_ = grows(&expo);
        let [above, sums] = whole_.of("&").ok_or(())?;
        let (above, sums) = (above.clone(), sums.clone());
        let f = inside(w, &above, &mut vec![], |w, g, _| {
            let f = w.lemma("expoReal", &[&x], &[&g[0]]);
            let (r_, p) = w.halves(&f).ok_or(())?;
            let (ex, t) = (expo.apply(&x), plus(&one, &x));
            let rt = by(w, &[&g[0]], &real(&t))?;
            let goal = nn(&minus(&ex, &t));
            let c = w.lemma("signs", &[&t], &[&rt]);
            let l = w.cases(&c, &goal, |w, h| {
                let c = w.lemma("nnCases", &[&t], &[h]);
                w.cases(&c, &goal, |w, h| {
                    // 1 + x is the member for n = 1
                    let o = by(w, &[], &nat(&one))?;
                    let e = w.rule_ri(&times(&one, &one), &one);
                    let b = base(&x, &one);
                    let p = w.recast("Pos", h, &b);
                    let f = belongs(w, &x, &power(&b, &one), &one, &one, &o, &e, &p)?;
                    let f = w.lemma("expoOver", &[&x, &power(&b, &one)], &[&g[0], &f]);
                    Ok(w.recast("0<=", &f, &minus(&ex, &t)))
                }, |w, h| { let f = w.lemma("posNn", &[&ex], &[&p]); let f = w.recast("0<=", &f, &minus(&ex, &number(0))); let h = w.turned(h); Ok(w.rule_rw("ua", &nn(&minus(&ex, &name("ua"))), &h, &f)) })
            }, |w, h| { let f = w.lemma("posAdd", &[&ex, &neg(&t)], &[&p, h]); let f = w.lemma("posNn", &[&plus(&ex, &neg(&t))], &[&f]); Ok(w.recast("0<=", &f, &minus(&ex, &t))) })?;
            let l = w.lemma("leMake", &[&t, &ex], &[&l]);
            Ok(w.both(&r_, &l))
        })?;
        let s = inside(w, &sums, &mut vec![], |w, g, goal| {
            let p = times(&x, &y);
            let rp = w.lemma("realMul", &[&x, &y], &[&g[0], &g[1]]);
            let c = w.lemma("signs", &[&p], &[&rp]);
            w.cases(&c, goal, |w, h| {
                // x y >= 0: then (x + y) and -y have a product that is not above 0, and their sum is x
                let (s, my) = (plus(&x, &y), neg(&y));
                let (rs, ry) = (w.lemma("realAdd", &[&x, &y], &[&g[0], &g[1]]), by(w, &[&g[1]], &real(&my))?);
                let q = w.lemma("nnSquare", &[&y], &[&g[1]]);
                let f = w.lemma("nnAdd", &[&p, &times(&y, &y)], &[h, &q]);
                let f = w.recast("0<=", &f, &neg(&times(&s, &my)));
                let f = w.lemma("expoApart", &[&s, &my], &[&rs, &ry, &f]);
                let e = w.rule_ri(&plus(&s, &my), &x);
                let f = w.rule_rw("ua", &eq(&expo.apply(&name("ua")), &times(&expo.apply(&s), &expo.apply(&my))), &e, &f);
                let b = w.lemma("expoBack", &[&y], &[&g[1]]);
                by(w, &[&f, &b], goal)
            }, |w, h| { let h = w.lemma("posNn", &[&neg(&p)], &[h]); Ok(w.lemma("expoApart", &[&x, &y], &[&g[0], &g[1], &h])) })
        })?;
        Ok(w.both(&f, &s))
    });

    // ---------- what follows from the properties alone, for any function that has them ----------
    let (f, l) = (name("Fa"), name("Fb"));
    let has = grows(&f);
    let sum_at = |w: &mut Writer, h: &Fact, s: &Term, t: &Term, rs: &Fact, rt: &Fact| -> Done { let (_, a) = w.halves(h).ok_or(())?; let a = w.rule_sp(&a, &[s, t]); Ok(w.rule_mp(&a, &[rs, rt])) };
    // Real f(t), and 0 <= f(t) - (1 + t)
    let at = |w: &mut Writer, h: &Fact, t: &Term, rt: &Fact| -> Result<(Fact, Fact), ()> { let (a, _) = w.halves(h).ok_or(())?; let a = w.rule_sp(&a, &[t]); let a = w.rule_mp(&a, &[rt]); let (r, a) = w.halves(&a).ok_or(())?; Ok((r, le_of(w, &a)?)) };
    m.lemma("expZero", &format!("(all Fa (=> {has} (= (Fa 0) 1)))"), |w, g| {
        let o = number(0);
        let z0 = w.lemma("realZero", &[], &[]);
        let (_, a) = at(w, &g[0], &o, &z0)?;
        let e = sum_at(w, &g[0], &o, &o, &z0, &z0)?;
        let s = w.rule_ri(&plus(&o, &o), &o);
        let v = f.apply(&o);
        let e = w.rule_rw("ua", &eq(&f.apply(&name("ua")), &times(&v, &v)), &s, &e);
        // v = v v and v is at least 1, so v (v - 1) = 0 and v is not 0
        let p1 = w.rule_li(&1.into());
        let p = w.lemma("posNnAdd", &[&one, &minus(&v, &plus(&one, &o))], &[&p1, &a]);
        let p = w.recast("Pos", &p, &v);
        let nz = w.lemma("posNotZero", &[&v], &[&p]);
        let d = minus(&v, &one);
        let e = by(w, &[&e], &zero(&times(&v, &d)))?;
        let e = w.lemma("cancel", &[&v, &d], &[&nz, &e]);
        Ok(w.lemma("zeroSub", &[&v, &one], &[&e]))
    });
    m.lemma("expNeg", &format!("(all Fa (all xa (=> {has} (Real xa) (= (* (Fa xa) (Fa (- xa))) 1))))"), |w, g| {
        let rm = by(w, &[&g[1]], &real(&neg(&x)))?;
        let e = sum_at(w, &g[0], &x, &neg(&x), &g[1], &rm)?;
        let s = w.rule_ri(&plus(&x, &neg(&x)), &number(0));
        let e = w.rule_rw("ua", &eq(&f.apply(&name("ua")), &times(&f.apply(&x), &f.apply(&neg(&x)))), &s, &e);
        let z = w.lemma("expZero", &[&f], &[&g[0]]);
        by(w, &[&e, &z], &eq(&times(&f.apply(&x), &f.apply(&neg(&x))), &one))
    });
    m.lemma("expPos", &format!("(all Fa (all xa (=> {has} (Real xa) (Pos (Fa xa)))))"), |w, g| {
        let h = times(&number(quod_num::Rat::frac(1, 2)), &x);
        let rh = by(w, &[&g[1]], &real(&h))?;
        let (r_, _) = at(w, &g[0], &h, &rh)?;
        let e = sum_at(w, &g[0], &h, &h, &rh, &rh)?;
        let s = w.rule_ri(&plus(&h, &h), &x);
        let v = f.apply(&h);
        let e = w.rule_rw("ua", &eq(&f.apply(&name("ua")), &times(&v, &v)), &s, &e);
        let b = w.lemma("expNeg", &[&f, &h], &[&g[0], &rh]);
        let zv = w.deny::<()>(&zero(&v), |w, z| { let f = by(w, &[z, &b], &eq(&one, &number(0)))?; let o = w.lemma("oneNotZero", &[], &[]); Ok(w.clash(&f, &o, &name("False"))) })?;
        let p = w.lemma("posSquare", &[&v], &[&r_, &zv]);
        let e = w.turned(&e);
        Ok(w.rule_rw("ua", &pos(&name("ua")), &e, &p))
    });
    m.lemma("expUp", &format!("(all Fa (all xa (all xb (=> {has} (Real xa) (Real xb) (Pos (- xb xa)) (Pos (- (Fa xb) (Fa xa)))))))"), |w, g| {
        let d = minus(&y, &x);
        let rd = w.lemma("posReal", &[&d], &[&g[3]]);
        let (_, a) = at(w, &g[0], &d, &rd)?;
        let p = w.lemma("expPos", &[&f, &x], &[&g[0], &g[1]]);
        let q = w.lemma("posNnAdd", &[&d, &minus(&f.apply(&d), &plus(&one, &d))], &[&g[3], &a]);
        let q = w.recast("Pos", &q, &minus(&f.apply(&d), &one));
        let q = w.lemma("posMul", &[&f.apply(&x), &minus(&f.apply(&d), &one)], &[&p, &q]);
        let e = sum_at(w, &g[0], &x, &d, &g[1], &rd)?;
        let s = w.rule_ri(&plus(&x, &d), &y);
        let e = w.rule_rw("ua", &eq(&f.apply(&name("ua")), &times(&f.apply(&x), &f.apply(&d))), &s, &e);
        let e = by(w, &[&e], &eq(&times(&f.apply(&x), &minus(&f.apply(&d), &one)), &minus(&f.apply(&y), &f.apply(&x))))?;
        Ok(w.rule_rw("ua", &pos(&name("ua")), &e, &q))
    });
    m.lemma("expSame", &format!("(all Fa (all xa (all xb (=> {has} (Real xa) (Real xb) (= (Fa xa) (Fa xb)) (= xa xb)))))"), |w, g| {
        let d = minus(&y, &x);
        let rd = by(w, &[&g[1], &g[2]], &real(&d))?;
        let goal = eq(&x, &y);
        let c = w.lemma("realUse", &[&d], &[&rd]);
        let v = minus(&f.apply(&y), &f.apply(&x));
        let zv = by(w, &[&g[3]], &zero(&v))?;
        w.cases(&c, &goal, |w, h| by(w, &[h], &goal), |w, h| w.cases(h, &goal, |w, h| {
            let p = w.lemma("expUp", &[&f, &x, &y], &[&g[0], &g[1], &g[2], h]);
            let q = w.lemma("posNotZero", &[&v], &[&p]);
            Ok(w.clash(&zv, &q, &goal))
        }, |w, h| {
            let h = w.recast("Pos", h, &minus(&x, &y));
            let p = w.lemma("expUp", &[&f, &y, &x], &[&g[0], &g[2], &g[1], &h]);
            let p = w.recast("Pos", &p, &neg(&v));
            let q = w.lemma("negNotZero", &[&v], &[&p]);
            Ok(w.clash(&zv, &q, &goal))
        }))
    });
    m.lemma("expDown", &format!("(all Fa (all xa (all xb (=> {has} (Real xa) (Real xb) (Pos (- (Fa xb) (Fa xa))) (Pos (- xb xa))))))"), |w, g| {
        let d = minus(&y, &x);
        let rd = by(w, &[&g[1], &g[2]], &real(&d))?;
        let v = minus(&f.apply(&y), &f.apply(&x));
        let no = w.suppose::<()>(&nn(&neg(&d)), |w, h| {
            let c = w.lemma("nnCases", &[&neg(&d)], &[h]);
            let no = name("False");
            w.cases(&c, &no, |w, h| {
                let h = w.recast("Pos", h, &minus(&x, &y));
                let p = w.lemma("expUp", &[&f, &y, &x], &[&g[0], &g[2], &g[1], &h]);
                let p = w.recast("Pos", &p, &neg(&v));
                Ok(w.lemma("posClash", &[&v], &[&g[3], &p]))
            }, |w, h| {
                let e = by(w, &[h], &eq(&y, &x))?;
                let p = w.rule_rw("ua", &pos(&minus(&f.apply(&name("ua")), &f.apply(&x))), &e, &g[3]);
                let p = w.recast("Pos", &p, &number(0));
                let z = w.lemma("posZero", &[], &[]);
                Ok(w.clash(&p, &z, &no))
            })
        })?;
        Ok(w.lemma("posContrary", &[&d], &[&rd, &no]))
    });
    m.lemma("expTimes", &format!("(all Fa (all xa (all na (=> {has} (Real xa) (Nat na) (= (Fa (* na xa)) (^ (Fa xa) na))))))"), |w, g| {
        let same = |t: &Term| eq(&f.apply(&times(t, &x)), &power(&f.apply(&x), t));
        let z0 = { let z = w.lemma("expZero", &[&f], &[&g[0]]); let s = w.rule_ri(&number(0), &times(&number(0), &x)); let z = w.rule_rw("ua", &eq(&f.apply(&name("ua")), &one), &s, &z); by(w, &[&z], &same(&number(0)))? };
        induct(w, &fun("ua", &same(&name("ua"))), &n, &g[2], &z0, |w, nk, i| {
            let k = name("ka");
            let rk = w.lemma("natReal", &[&k], &[nk]);
            let t = times(&k, &x);
            let rt = w.lemma("realMul", &[&k, &x], &[&rk, &g[1]]);
            let e = sum_at(w, &g[0], &t, &x, &rt, &g[1])?;
            let next = plus(&k, &one);
            let s = w.rule_ri(&plus(&t, &x), &times(&next, &x));
            let e = w.rule_rw("ua", &eq(&f.apply(&name("ua")), &times(&f.apply(&t), &f.apply(&x))), &s, &e);
            let p = w.lemma("powNext", &[&f.apply(&x), &k], &[nk]);
            by(w, &[&e, &p, i], &same(&next))
        })
    });
    // Every number above 0 is a value: the least number s that no x with f(x) <= y exceeds
    m.lemma("expReach", &format!("(all Fa (all xb (=> {has} (Pos xb) (some sa (& (Real sa) (= (Fa sa) xb))))))"), |w, g| {
        let goal = some("sa", &and(&real(&s), &eq(&f.apply(&s), &y)));
        let d = name("xd");
        let set = |t: &Term| and(&real(t), &le(&f.apply(t), &y));
        let (zy, py) = (w.lemma("posNotZero", &[&y], &[&g[1]]), w.lemma("posInv", &[&y], &[&g[1]]));
        let iy = w.lemma("inverse", &[&y], &[&zy]);
        let ry = w.lemma("posReal", &[&y], &[&g[1]]);
        // t = 1 - 1/y belongs to it: f(-t) >= 1 - t = 1/y, and f(t) f(-t) = 1
        let t = minus(&one, &inv(&y));
        let riy = w.lemma("posReal", &[&inv(&y)], &[&py]);
        let rt = by(w, &[&riy], &real(&t))?;
        let rmt = by(w, &[&rt], &real(&neg(&t)))?;
        let first = {
            let (_, a) = at(w, &g[0], &neg(&t), &rmt)?;
            let pt = w.lemma("expPos", &[&f, &t], &[&g[0], &rt]);
            let b = w.lemma("expNeg", &[&f, &t], &[&g[0], &rt]);
            let nt = w.lemma("posMul", &[&f.apply(&t), &y], &[&pt, &g[1]]);
            let nt = w.lemma("posNn", &[&times(&f.apply(&t), &y)], &[&nt]);
            let r = minus(&f.apply(&neg(&t)), &plus(&one, &neg(&t)));
            let a = w.lemma("nnMul", &[&times(&f.apply(&t), &y), &r], &[&nt, &a]);
            let e = by(w, &[&b, &iy], &eq(&times(&times(&f.apply(&t), &y), &r), &minus(&y, &f.apply(&t))))?;
            let a = w.rule_rw("ua", &nn(&name("ua")), &e, &a);
            let a = w.lemma("leMake", &[&f.apply(&t), &y], &[&a]);
            let a = w.both(&rt, &a);
            w.there_is("xd", &set(&d), &t, &a)
        };
        let reals = inside(w, &all("xd", &imp(&set(&d), &real(&d))), &mut vec![], |w, h, _| Ok(w.halves(&h[0]).ok_or(())?.0))?;
        let under = inside(w, &all("xd", &imp(&set(&d), &le(&d, &y))), &mut vec![], |w, h, _| {
            let (rd, l) = w.halves(&h[0]).ok_or(())?;
            let l = le_of(w, &l)?;
            let (_, a) = at(w, &g[0], &d, &rd)?;
            let o = w.rule_li(&1.into());
            let o = w.lemma("posNn", &[&one], &[&o]);
            let f1 = w.lemma("nnAdd", &[&minus(&y, &f.apply(&d)), &minus(&f.apply(&d), &plus(&one, &d))], &[&l, &a]);
            let f1 = w.lemma("nnAdd", &[&plus(&minus(&y, &f.apply(&d)), &minus(&f.apply(&d), &plus(&one, &d))), &one], &[&f1, &o]);
            Ok(to_le(w, &d, &y, &f1))
        })?;
        let there = sup(w, &set, &first, &reals, &y, &ry, &under)?;
        open(w, &there, "sa", &goal, |w, h| {
            let [rs, over, least_] = h else { return Err(()) };
            let v = f.apply(&s);
            let (rv, _) = at(w, &g[0], &s, rs)?;
            let ps = w.lemma("expPos", &[&f, &s], &[&g[0], rs]);
            let r_ = by(w, &[&rv, &ry], &real(&minus(&v, &y)))?;
            // The gap c = 1 - (smaller)/(larger), and f(-c) >= 1 - c
            let step = |w: &mut Writer, small: &Term, large: &Term, pl: &Fact, h: &Fact, rl: [&Fact; 2]| -> Result<(Term, Fact, Fact, Fact, Fact), ()> {
                let (zl, il) = (w.lemma("posNotZero", &[large], &[pl]), w.lemma("posInv", &[large], &[pl]));
                let e = w.lemma("inverse", &[large], &[&zl]);
                let c = minus(&one, &times(small, &inv(large)));
                let ril = w.lemma("posReal", &[&inv(large)], &[&il]);
                let rc = by(w, &[rl[0], &ril], &real(&c))?;
                let p = w.lemma("posMul", &[&minus(large, small), &inv(large)], &[h, &il]);
                let q = by(w, &[&e], &eq(&times(&minus(large, small), &inv(large)), &c))?;
                let pc = w.rule_rw("ua", &pos(&name("ua")), &q, &p);
                let rm = by(w, &[&rc], &real(&neg(&c)))?;
                let (_, a) = at(w, &g[0], &neg(&c), &rm)?;
                Ok((c, rc, pc, a, e))
            };
            let e = { let c = w.lemma("realUse", &[&minus(&v, &y)], &[&r_]); w.cases(&c, &eq(&v, &y), |w, h| by(w, &[h], &eq(&v, &y)), |w, h| w.cases(h, &eq(&v, &y), |w, h| {
                // f(s) > y: s - c is not exceeded either
                let (c, rc, pc, a, e) = step(w, &y, &v, &ps, h, [&ry, &rv])?;
                let t = minus(&s, &c);
                let rt = by(w, &[rs, &rc], &real(&t))?;
                let rm = by(w, &[&rc], &real(&neg(&c)))?;
                let sum = sum_at(w, &g[0], &s, &neg(&c), rs, &rm)?;
                // f(s - c) - y = f(s) (f(-c) - (1 - c))
                let nv = w.lemma("posNn", &[&v], &[&ps]);
                let r = minus(&f.apply(&neg(&c)), &plus(&one, &neg(&c)));
                let l1 = w.lemma("nnMul", &[&v, &r], &[&nv, &a]);
                let q = by(w, &[&sum, &e], &eq(&times(&v, &r), &minus(&f.apply(&t), &y)))?;
                let l1 = w.rule_rw("ua", &nn(&name("ua")), &q, &l1);
                let all_ = inside(w, &all("xd", &imp(&set(&d), &le(&d, &t))), &mut vec![], |w, h, _| {
                    let (rd, l) = w.halves(&h[0]).ok_or(())?;
                    let l = le_of(w, &l)?;
                    let df = minus(&t, &d);
                    let rdf = by(w, &[&rd, &rt], &real(&df))?;
                    let no = w.suppose::<()>(&pos(&neg(&df)), |w, h| {
                        let h = w.recast("Pos", h, &minus(&d, &t));
                        let up = w.lemma("expUp", &[&f, &t, &d], &[&g[0], &rt, &rd, &h]);
                        let sum = w.lemma("nnAdd", &[&minus(&f.apply(&t), &y), &minus(&y, &f.apply(&d))], &[&l1, &l]);
                        let sum = w.recast("0<=", &sum, &neg(&minus(&f.apply(&d), &f.apply(&t))));
                        let up = w.recast("Pos", &up, &neg(&neg(&minus(&f.apply(&d), &f.apply(&t)))));
                        Ok(w.lemma("nnClash", &[&neg(&minus(&f.apply(&d), &f.apply(&t)))], &[&sum, &up]))
                    })?;
                    let f1 = w.lemma("nnContrary", &[&df], &[&rdf, &no]);
                    Ok(w.lemma("leMake", &[&d, &t], &[&f1]))
                })?;
                let f1 = w.rule_sp(least_, &[&t]);
                let f1 = w.rule_mp(&f1, &[&rt, &all_]);
                let f1 = le_of(w, &f1)?;
                let f1 = w.recast("0<=", &f1, &neg(&c));
                let pc = w.recast("Pos", &pc, &neg(&neg(&c)));
                let z = w.lemma("nnClash", &[&neg(&c)], &[&f1, &pc]);
                Ok(w.anything(&z, &eq(&v, &y)))
            }, |w, h| {
                // f(s) < y: s + c belongs to it
                let h = w.recast("Pos", h, &minus(&y, &v));
                let (c, rc, pc, a, e) = step(w, &v, &y, &g[1], &h, [&rv, &ry])?;
                let t = plus(&s, &c);
                let rt = by(w, &[rs, &rc], &real(&t))?;
                let sum = sum_at(w, &g[0], &s, &c, rs, &rc)?;
                let b = w.lemma("expNeg", &[&f, &c], &[&g[0], &rc]);
                // y f(c) (f(-c) - (1 - c)) = y - f(s) f(c)
                let pfc = w.lemma("expPos", &[&f, &c], &[&g[0], &rc]);
                let p = w.lemma("posMul", &[&y, &f.apply(&c)], &[&g[1], &pfc]);
                let p = w.lemma("posNn", &[&times(&y, &f.apply(&c))], &[&p]);
                let r = minus(&f.apply(&neg(&c)), &plus(&one, &neg(&c)));
                let l1 = w.lemma("nnMul", &[&times(&y, &f.apply(&c)), &r], &[&p, &a]);
                let q = by(w, &[&sum, &e, &b], &eq(&times(&times(&y, &f.apply(&c)), &r), &minus(&y, &f.apply(&t))))?;
                let l1 = w.rule_rw("ua", &nn(&name("ua")), &q, &l1);
                let l1 = w.lemma("leMake", &[&f.apply(&t), &y], &[&l1]);
                let own = w.both(&rt, &l1);
                let f1 = w.rule_sp(over, &[&t]);
                let f1 = w.rule_mp(&f1, &[&own]);
                let f1 = le_of(w, &f1)?;
                let f1 = w.recast("0<=", &f1, &neg(&c));
                let pc = w.recast("Pos", &pc, &neg(&neg(&c)));
                let z = w.lemma("nnClash", &[&neg(&c)], &[&f1, &pc]);
                Ok(w.anything(&z, &eq(&v, &y)))
            }))? };
            let b = w.both(rs, &e);
            let (tn, body) = goal.binds("some").ok_or(())?;
            Ok(w.there_is(&tn, &body, &s, &b))
        })
    });
    // There is only one such function: f(x) g(-x) <= 1/(1 - x x/n) for every large n, so it is at most 1, and the other way round
    m.lemma("expoOnly", &format!("(all Fa (all Fb (all xa (=> {has} {} (Real xa) (= (Fa xa) (Fb xa))))))", grows(&l)), |w, g| {
        let half = |w: &mut Writer, f: &Term, l: &Term, hf: &Fact, hl: &Fact| -> Done {
            // l(x) f(-x) <= 1
            let (mx, p) = (neg(&x), times(&l.apply(&x), &f.apply(&neg(&x))));
            let rm = by(w, &[&g[2]], &real(&mx))?;
            let (pa, pb) = (w.lemma("expPos", &[l, &x], &[hl, &g[2]]), w.lemma("expPos", &[f, &mx], &[hf, &rm]));
            let pp = w.lemma("posMul", &[&l.apply(&x), &f.apply(&mx)], &[&pa, &pb]);
            let rp = w.lemma("posReal", &[&p], &[&pp]);
            let d = minus(&p, &one);
            let rd = by(w, &[&rp], &real(&neg(&d)))?;
            let xx = times(&x, &x);
            let sq = w.lemma("nnSquare", &[&x], &[&g[2]]);
            let no = w.suppose::<()>(&pos(&neg(&neg(&d))), |w, h| {
                let pd = w.recast("Pos", h, &d);
                let (zd, pi) = (w.lemma("posNotZero", &[&d], &[&pd]), w.lemma("posInv", &[&d], &[&pd]));
                let id = w.lemma("inverse", &[&d], &[&zd]);
                // n > x x + 1 + p x x / d
                let more = times(&times(&p, &xx), &inv(&d));
                let far = plus(&plus(&xx, &one), &more);
                let nm = { let a = w.lemma("posNn", &[&p], &[&pp]); let a = w.lemma("nnMul", &[&p, &xx], &[&a, &sq]); let b = w.lemma("posNn", &[&inv(&d)], &[&pi]); w.lemma("nnMul", &[&times(&p, &xx), &inv(&d)], &[&a, &b]) };
                let (r1, r2, ro) = (w.lemma("nnReal", &[&xx], &[&sq]), w.lemma("nnReal", &[&more], &[&nm]), w.number_real(&1.into()));
                let r1 = w.lemma("realAdd", &[&xx, &one], &[&r1, &ro]);
                let rf = w.lemma("realAdd", &[&plus(&xx, &one), &more], &[&r1, &r2]);
                let far_ = w.lemma("archimedes", &[&far], &[&rf]);
                let no = name("False");
                open(w, &far_, "ma", &no, |w, h| {
                    let o = w.rule_li(&1.into());
                    let xx1 = { let f = w.lemma("posNnAdd", &[&one, &xx], &[&o, &sq]); w.recast("Pos", &f, &plus(&xx, &one)) };
                    let g1 = { let f = w.lemma("posNnAdd", &[&minus(&k, &far), &more], &[&h[1], &nm]); w.recast("Pos", &f, &minus(&k, &plus(&xx, &one))) };
                    let pk = { let f = w.lemma("posAdd", &[&minus(&k, &plus(&xx, &one)), &plus(&xx, &one)], &[&g1, &xx1]); w.recast("Pos", &f, &k) };
                    // n d > p x x
                    let g2 = { let n1 = w.lemma("posNn", &[&plus(&xx, &one)], &[&xx1]); let f = w.lemma("posNnAdd", &[&minus(&k, &far), &plus(&xx, &one)], &[&h[1], &n1]); let f = w.lemma("posMul", &[&plus(&minus(&k, &far), &plus(&xx, &one)), &d], &[&f, &pd]); let e = by(w, &[&id], &eq(&times(&plus(&minus(&k, &far), &plus(&xx, &one)), &d), &minus(&times(&k, &d), &times(&p, &xx))))?; w.rule_rw("ua", &pos(&name("ua")), &e, &f) };
                    let (zk, pi) = (w.lemma("posNotZero", &[&k], &[&pk]), w.lemma("posInv", &[&k], &[&pk]));
                    let ik = w.lemma("inverse", &[&k], &[&zk]);
                    // h = x / n: l(h) <= 1/(1 - h) and f(-h) <= 1/(1 + h), so q (1 - h h) <= 1 for q = l(h) f(-h), and q^n = p
                    let t = times(&x, &inv(&k));
                    let rik = w.lemma("posReal", &[&inv(&k)], &[&pi]);
                    let rt = w.lemma("realMul", &[&x, &inv(&k)], &[&g[2], &rik]);
                    let rmt = by(w, &[&rt], &real(&neg(&t)))?;
                    let (lt_, fm) = (l.apply(&t), f.apply(&neg(&t)));
                    let (p1, p2) = (w.lemma("expPos", &[l, &t], &[hl, &rt]), w.lemma("expPos", &[f, &neg(&t)], &[hf, &rmt]));
                    let q = times(&lt_, &fm);
                    let pq = w.lemma("posMul", &[&lt_, &fm], &[&p1, &p2]);
                    let side = |w: &mut Writer, s: &Term, rs: &Fact| -> Done {
                        // 1 + s/n is above 0 for s = x and s = -x
                        let p = w.lemma("squareOver", &[s], &[rs]);
                        let e2 = w.rule_ri(&times(s, s), &xx);
                        let p = w.rule_rw("ua", &pos(&plus(&plus(&name("ua"), &one), s)), &e2, &p);
                        let f = w.lemma("posAdd", &[&minus(&k, &plus(&xx, &one)), &plus(&plus(&xx, &one), s)], &[&g1, &p]);
                        let f = w.lemma("posMul", &[&plus(&minus(&k, &plus(&xx, &one)), &plus(&plus(&xx, &one), s)), &inv(&k)], &[&f, &pi]);
                        let e = by(w, &[&ik], &eq(&times(&plus(&minus(&k, &plus(&xx, &one)), &plus(&plus(&xx, &one), s)), &inv(&k)), &plus(&one, &times(s, &inv(&k)))))?;
                        Ok(w.rule_rw("ua", &pos(&name("ua")), &e, &f))
                    };
                    let (up, um) = (side(w, &x, &g[2])?, side(w, &mx, &rm)?);
                    let um = w.recast("Pos", &um, &plus(&one, &neg(&t)));
                    // 1 - l(h) (1 - h) >= 0, from l(h) l(-h) = 1 and l(-h) >= 1 - h
                    let under = |w: &mut Writer, f: &Term, hf: &Fact, s: &Term, rs: &Fact, ps: &Fact, back: &Term| -> Done {
                        let rb = by(w, &[rs], &real(&neg(s)))?;
                        let (_, a) = at(w, hf, &neg(s), &rb)?;
                        let e = w.lemma("expNeg", &[f, s], &[hf, rs]);
                        let np = w.lemma("posNn", &[&f.apply(s)], &[ps]);
                        let r = minus(&f.apply(&neg(s)), &plus(&one, &neg(s)));
                        let a = w.lemma("nnMul", &[&f.apply(s), &r], &[&np, &a]);
                        let e = by(w, &[&e], &eq(&times(&f.apply(s), &r), &minus(&one, &times(&f.apply(s), back))))?;
                        Ok(w.rule_rw("ua", &nn(&name("ua")), &e, &a))
                    };
                    let (cm, cp) = (plus(&one, &neg(&t)), plus(&one, &t));
                    let (u1, u2) = (under(w, l, hl, &t, &rt, &p1, &cm)?, under(w, f, hf, &neg(&t), &rmt, &p2, &cp)?);
                    // 1 - q c = (1 - l cm) + l cm (1 - f cp) with c = cm cp
                    let c = times(&cm, &cp);
                    let lc = { let f = w.lemma("posMul", &[&lt_, &cm], &[&p1, &um]); w.lemma("posNn", &[&times(&lt_, &cm)], &[&f]) };
                    let f2 = w.lemma("nnMul", &[&times(&lt_, &cm), &minus(&one, &times(&fm, &cp))], &[&lc, &u2]);
                    let f1 = w.lemma("nnAdd", &[&minus(&one, &times(&lt_, &cm)), &times(&times(&lt_, &cm), &minus(&one, &times(&fm, &cp)))], &[&u1, &f2]);
                    let f1 = w.recast("0<=", &f1, &minus(&one, &times(&q, &c)));
                    // so (q c)^n <= 1, and p c^n <= 1, and c^n >= 1 - x x / n
                    let pc = w.lemma("posMul", &[&cm, &cp], &[&um, &up]);
                    let pqc = { let f = w.lemma("posMul", &[&q, &c], &[&pq, &pc]); w.lemma("posNn", &[&times(&q, &c)], &[&f]) };
                    let f1 = w.lemma("powUp", &[&times(&q, &c), &one, &k], &[&pqc, &f1, &h[0]]);
                    let ones = { let z0 = w.rule_ri(&power(&one, &number(0)), &one); induct(w, &fun("ua", &eq(&power(&one, &name("ua")), &one)), &k, &h[0], &z0, |w, nk, i| { let e = w.lemma("powNext", &[&one, &name("ka")], &[nk]); by(w, &[&e, i], &eq(&power(&one, &plus(&name("ka"), &one)), &one)) })? };
                    let m1 = w.lemma("mulPow", &[&q, &c, &k], &[&h[0]]);
                    let m2 = w.lemma("mulPow", &[&lt_, &fm, &k], &[&h[0]]);
                    let to = |w: &mut Writer, f: &Term, hf: &Fact, s: &Term, rs: &Fact, whole_: &Term| -> Done { let e = w.lemma("expTimes", &[f, s, &k], &[hf, rs, &h[0]]); let s_ = by(w, &[&ik], &eq(&times(&k, s), whole_))?; Ok(w.rule_rw("ua", &eq(&f.apply(&name("ua")), &power(&f.apply(s), &k)), &s_, &e)) };
                    let (e1, e2) = (to(w, l, hl, &t, &rt, &x)?, to(w, f, hf, &neg(&t), &rmt, &mx)?);
                    let e = by(w, &[&ones, &m1, &m2, &e1, &e2], &eq(&minus(&power(&one, &k), &power(&times(&q, &c), &k)), &minus(&one, &times(&p, &power(&c, &k)))))?;
                    let f1 = w.rule_rw("ua", &nn(&name("ua")), &e, &f1);
                    let nc = w.lemma("posNn", &[&c], &[&pc]);
                    let low = w.lemma("powGrow", &[&c, &k], &[&nc, &h[0]]);
                    let np = w.lemma("posNn", &[&p], &[&pp]);
                    let low = w.lemma("nnMul", &[&p, &minus(&minus(&power(&c, &k), &one), &times(&k, &minus(&c, &one)))], &[&np, &low]);
                    let both_ = plus(&minus(&one, &times(&p, &power(&c, &k))), &times(&p, &minus(&minus(&power(&c, &k), &one), &times(&k, &minus(&c, &one)))));
                    let f1 = w.lemma("nnAdd", &[&minus(&one, &times(&p, &power(&c, &k))), &times(&p, &minus(&minus(&power(&c, &k), &one), &times(&k, &minus(&c, &one))))], &[&f1, &low]);
                    let npk = w.lemma("posNn", &[&k], &[&pk]);
                    let f1 = w.lemma("nnMul", &[&k, &both_], &[&npk, &f1]);
                    let end = minus(&times(&k, &d), &times(&p, &xx));
                    let e = by(w, &[&ik], &eq(&times(&k, &both_), &neg(&end)))?;
                    let f1 = w.rule_rw("ua", &nn(&name("ua")), &e, &f1);
                    let q = w.recast("Pos", &g2, &neg(&neg(&end)));
                    Ok(w.lemma("nnClash", &[&neg(&end)], &[&f1, &q]))
                })
            })?;
            let f1 = w.lemma("nnContrary", &[&neg(&d)], &[&rd, &no]);
            // times f(x): f(x) - l(x) >= 0
            let e = w.lemma("expNeg", &[f, &x], &[hf, &g[2]]);
            let pf = w.lemma("expPos", &[f, &x], &[hf, &g[2]]);
            let pf = w.lemma("posNn", &[&f.apply(&x)], &[&pf]);
            let f1 = w.lemma("nnMul", &[&f.apply(&x), &neg(&d)], &[&pf, &f1]);
            let e = by(w, &[&e], &eq(&times(&f.apply(&x), &neg(&d)), &minus(&f.apply(&x), &l.apply(&x))))?;
            Ok(w.rule_rw("ua", &nn(&name("ua")), &e, &f1))
        };
        let (a, b) = (half(w, &f, &l, &g[0], &g[1])?, half(w, &l, &f, &g[1], &g[0])?);
        let d = minus(&f.apply(&x), &l.apply(&x));
        let b = w.recast("0<=", &b, &neg(&d));
        let z = w.lemma("nnBoth", &[&d], &[&a, &b]);
        Ok(w.lemma("zeroSub", &[&f.apply(&x), &l.apply(&x)], &[&z]))
    });
    // ---------- ln ----------
    let meaning = "(fun xb (the sa (& (Real sa) (= (expo sa) xb))))";
    m.line("");
    m.line(&format!("def loga {meaning}"));
    let loga = name("loga");
    m.lemma("logaThere", &undoes(&expo, &loga).to_string(), |w, g| {
        let e = w.lemma("expoThere", &[], &[]);
        let there = w.lemma("expReach", &[&expo, &x], &[&e, &g[0]]);
        chosen(w, "loga", meaning, &x, &there, "sa")
    });
    let both_ = format!("{has} {}", undoes(&f, &l));
    let at_log = |w: &mut Writer, h: &Fact, t: &Term, pt: &Fact| -> Result<(Fact, Fact), ()> { let a = w.rule_sp(h, &[t]); let a = w.rule_mp(&a, &[pt]); w.halves(&a).ok_or(()) };
    m.lemma("logSame", &format!("(all Fa (all Fb (all xa (all xb (=> {both_} (Pos xa) (Pos xb) (= (Fb xa) (Fb xb)) (= xa xb))))))"), |w, g| {
        let ((_, a), (_, b)) = (at_log(w, &g[1], &x, &g[2])?, at_log(w, &g[1], &y, &g[3])?);
        let a = w.rule_rw("ua", &eq(&f.apply(&name("ua")), &x), &g[4], &a);
        by(w, &[&a, &b], &eq(&x, &y))
    });
    m.lemma("logExp", &format!("(all Fa (all Fb (all xa (=> {both_} (Real xa) (= (Fb (Fa xa)) xa)))))"), |w, g| {
        let p = w.lemma("expPos", &[&f, &x], &[&g[0], &g[2]]);
        let (r_, e) = at_log(w, &g[1], &f.apply(&x), &p)?;
        Ok(w.lemma("expSame", &[&f, &l.apply(&f.apply(&x)), &x], &[&g[0], &r_, &g[2], &e]))
    });
    m.lemma("logMul", &format!("(all Fa (all Fb (all xa (all xb (=> {both_} (Pos xa) (Pos xb) (= (Fb (* xa xb)) (+ (Fb xa) (Fb xb))))))))"), |w, g| {
        let p = w.lemma("posMul", &[&x, &y], &[&g[2], &g[3]]);
        let ((r1, a), (r2, b), (r3, c)) = (at_log(w, &g[1], &x, &g[2])?, at_log(w, &g[1], &y, &g[3])?, at_log(w, &g[1], &times(&x, &y), &p)?);
        let (s, t) = (l.apply(&times(&x, &y)), plus(&l.apply(&x), &l.apply(&y)));
        let sum = sum_at(w, &g[0], &l.apply(&x), &l.apply(&y), &r1, &r2)?;
        let rt = w.lemma("realAdd", &[&l.apply(&x), &l.apply(&y)], &[&r1, &r2]);
        let e = by(w, &[&a, &b, &c, &sum], &eq(&f.apply(&s), &f.apply(&t)))?;
        Ok(w.lemma("expSame", &[&f, &s, &t], &[&g[0], &r3, &rt, &e]))
    });
    m.lemma("logOne", &format!("(all Fa (all Fb (=> {both_} (= (Fb 1) 0))))"), |w, g| {
        let p = w.rule_li(&1.into());
        let (r_, a) = at_log(w, &g[1], &one, &p)?;
        let (z, z0) = (w.lemma("expZero", &[&f], &[&g[0]]), w.lemma("realZero", &[], &[]));
        let e = by(w, &[&a, &z], &eq(&f.apply(&l.apply(&one)), &f.apply(&number(0))))?;
        Ok(w.lemma("expSame", &[&f, &l.apply(&one), &number(0)], &[&g[0], &r_, &z0, &e]))
    });
    m.lemma("logInv", &format!("(all Fa (all Fb (all xa (=> {both_} (Pos xa) (= (Fb (inv xa)) (- (Fb xa)))))))"), |w, g| {
        let (i, z) = (w.lemma("posInv", &[&x], &[&g[2]]), w.lemma("posNotZero", &[&x], &[&g[2]]));
        let e = w.lemma("inverse", &[&x], &[&z]);
        let a = w.lemma("logMul", &[&f, &l, &x, &inv(&x)], &[&g[0], &g[1], &g[2], &i]);
        let a = w.rule_rw("ua", &eq(&l.apply(&name("ua")), &plus(&l.apply(&x), &l.apply(&inv(&x)))), &e, &a);
        let o = w.lemma("logOne", &[&f, &l], &[&g[0], &g[1]]);
        by(w, &[&a, &o], &eq(&l.apply(&inv(&x)), &neg(&l.apply(&x))))
    });
    m.lemma("logPow", &format!("(all Fa (all Fb (all xa (all na (=> {both_} (Pos xa) (Nat na) (= (Fb (^ xa na)) (* na (Fb xa))))))))"), |w, g| {
        let (r_, a) = at_log(w, &g[1], &x, &g[2])?;
        let rn = w.lemma("natReal", &[&n], &[&g[3]]);
        let e = w.lemma("expTimes", &[&f, &l.apply(&x), &n], &[&g[0], &r_, &g[3]]);
        let e = w.rule_rw("ua", &eq(&f.apply(&times(&n, &l.apply(&x))), &power(&name("ua"), &n)), &a, &e);
        let t = times(&n, &l.apply(&x));
        let rt = w.lemma("realMul", &[&n, &l.apply(&x)], &[&rn, &r_]);
        let b = w.lemma("logExp", &[&f, &l, &t], &[&g[0], &g[1], &rt]);
        Ok(w.rule_rw("ua", &eq(&l.apply(&name("ua")), &t), &e, &b))
    });
    m.lemma("logUp", &format!("(all Fa (all Fb (all xa (all xb (=> {both_} (Pos xa) (Pos xb) (Pos (- xb xa)) (Pos (- (Fb xb) (Fb xa))))))))"), |w, g| {
        let ((r1, a), (r2, b)) = (at_log(w, &g[1], &x, &g[2])?, at_log(w, &g[1], &y, &g[3])?);
        let (a, b) = (w.turned(&a), w.turned(&b));
        let p = w.rule_rw("ua", &pos(&minus(&name("ua"), &x)), &b, &g[4]);
        let p = w.rule_rw("ua", &pos(&minus(&f.apply(&l.apply(&y)), &name("ua"))), &a, &p);
        Ok(w.lemma("expDown", &[&f, &l.apply(&x), &l.apply(&y)], &[&g[0], &r1, &r2, &p]))
    });
    m.lemma("logDown", &format!("(all Fa (all Fb (all xa (all xb (=> {both_} (Pos xa) (Pos xb) (Pos (- (Fb xb) (Fb xa))) (Pos (- xb xa)))))))"), |w, g| {
        let ((r1, a), (r2, b)) = (at_log(w, &g[1], &x, &g[2])?, at_log(w, &g[1], &y, &g[3])?);
        let p = w.lemma("expUp", &[&f, &l.apply(&x), &l.apply(&y)], &[&g[0], &r1, &r2, &g[4]]);
        let p = w.rule_rw("ua", &pos(&minus(&name("ua"), &f.apply(&l.apply(&x)))), &b, &p);
        Ok(w.rule_rw("ua", &pos(&minus(&y, &name("ua"))), &a, &p))
    });
}
/// y belongs to the numbers for x, with this n and its inverse r
#[allow(clippy::too_many_arguments)]
fn belongs(w: &mut Writer, x: &Term, y: &Term, n: &Term, r: &Term, nn_: &Fact, e: &Fact, p: &Fact) -> Done {
    let f = w.rule_rf(y);
    let f = w.both(p, &f);
    let f = w.both(e, &f);
    let f = w.both(nn_, &f);
    let whole_ = member(x, y);
    let (qa, inner) = whole_.binds("some").ok_or(())?;
    let inner = inner.put(&qa, n);
    let (qb, body) = inner.binds("some").ok_or(())?;
    let f = w.there_is(&qb, &body, r, &f);
    let (qa, inner) = whole_.binds("some").ok_or(())?;
    Ok(w.there_is(&qa, &inner, n, &f))
}
/// WORD x has the property, where WORD is defined as `fun x (the s ...)` and there is such an s
fn chosen(w: &mut Writer, word: &str, meaning: &str, x: &Term, there: &Fact, s: &str) -> Done {
    let (_, body) = there.says.binds("some").ok_or(())?;
    let d = w.rule_df(word, "", meaning);
    let v = name(word).apply(x);
    let r = w.rule_rf(&v);
    let e = w.rule_rw("Fa", &eq(&v, &name("Fa").apply(x)), &d, &r);
    Ok(w.lemma("chosen", &[&fun(s, &body), &v], &[there, &e]))
}
fn roots(m: &mut Maker) {
    let [y, n] = ["xb", "na"].map(name);
    m.lemma("rootThere", "(all xb (all na (=> (<= 0 xb) (Nat na) (Pos na) (some sa (& (<= 0 sa) (= (^ sa na) xb))))))", |w, g| {
        let s = name("sa");
        let goal = some("sa", &and(&nn(&s), &eq(&power(&s, &n), &y)));
        let expo = name("expo");
        let c = w.lemma("nnCases", &[&y], &[&g[0]]);
        w.cases(&c, &goal, |w, h| {
            let e = w.lemma("expoThere", &[], &[]);
            let f = w.lemma("expReach", &[&expo, &y], &[&e, h]);
            open(w, &f, "ta", &goal, |w, v| {
                let t = times(&name("ta"), &inv(&n));
                let (zn, pi) = (w.lemma("posNotZero", &[&n], &[&g[2]]), w.lemma("posInv", &[&n], &[&g[2]]));
                let (i, ri) = (w.lemma("inverse", &[&n], &[&zn]), w.lemma("posReal", &[&inv(&n)], &[&pi]));
                let rt = w.lemma("realMul", &[&name("ta"), &inv(&n)], &[&v[0], &ri]);
                let p = w.lemma("expPos", &[&expo, &t], &[&e, &rt]);
                let p = w.lemma("posNn", &[&expo.apply(&t)], &[&p]);
                let f = w.lemma("expTimes", &[&expo, &t, &n], &[&e, &rt, &g[1]]);
                let q = by(w, &[&i], &eq(&times(&n, &t), &name("ta")))?;
                let f = w.rule_rw("ua", &eq(&expo.apply(&name("ua")), &power(&expo.apply(&t), &n)), &q, &f);
                let f = by(w, &[&f, &v[1]], &eq(&power(&expo.apply(&t), &n), &y))?;
                made(w, &goal, &expo.apply(&t), &[&p, &f])
            })
        }, |w, h| {
            // 0^n = 0, because n = k + 1
            let c = w.lemma("natCases", &[&n], &[&g[1]]);
            let z = w.lemma("nnZero", &[], &[]);
            let zn = w.lemma("posNotZero", &[&n], &[&g[2]]);
            w.cases(&c, &goal, |w, k| Ok(w.clash(k, &zn, &goal)), |w, k| open(w, k, "ub", &goal, |w, k| {
                let e = w.lemma("powNext", &[&number(0), &name("ub")], &[&k[0]]);
                let b = w.turned(&k[1]);
                let e = w.rule_rw("ua", &eq(&power(&number(0), &name("ua")), &times(&number(0), &power(&number(0), &name("ub")))), &b, &e);
                let f = by(w, &[&e, h], &eq(&power(&number(0), &n), &y))?;
                made(w, &goal, &number(0), &[&z, &f])
            }))
        })
    });
}
