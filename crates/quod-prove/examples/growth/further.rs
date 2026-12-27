//! Powers of -1, how fast 2^n grows, and which primes divide a power: what limits and logarithms need.
use super::*;
use quod_num::Rat;

pub fn further(m: &mut Maker) {
    let [x, n, k, p] = ["xa", "na", "ka", "nb"].map(name);
    let (one, two, u) = (number(1), number(2), name("ua"));
    // ---------- (-1)^n ----------
    m.lemma("powSign", "(all na (=> (Nat na) (| (= (^ -1 na) 1) (= (^ -1 na) -1))))", |w, g| {
        let (s, b) = (|t: &Term| power(&number(-1), t), number(-1));
        let goal = |t: &Term| or(&eq(&s(t), &one), &eq(&s(t), &b));
        let z = w.rule_ri(&s(&number(0)), &one);
        let z = w.left(&z, &eq(&s(&number(0)), &b));
        induct(w, &fun("ua", &goal(&u)), &n, &g[0], &z, |w, nk, i| {
            let next = plus(&k, &one);
            let e = w.lemma("powNext", &[&b, &k], &[nk]);
            w.cases(i, &goal(&next), |w, h| { let f = by(w, &[&e, h], &eq(&s(&next), &b))?; Ok(w.right(&eq(&s(&next), &one), &f)) }, |w, h| { let f = by(w, &[&e, h], &eq(&s(&next), &one))?; Ok(w.left(&f, &eq(&s(&next), &b))) })
        })
    });
    m.lemma("onePow", "(all na (=> (Nat na) (= (^ 1 na) 1)))", |w, g| {
        let z = w.rule_ri(&power(&one, &number(0)), &one);
        induct(w, &fun("ua", &eq(&power(&one, &u), &one)), &n, &g[0], &z, |w, nk, i| { let e = w.lemma("powNext", &[&one, &k], &[nk]); by(w, &[&e, i], &eq(&power(&one, &plus(&k, &one)), &one)) })
    });
    m.lemma("signEven", "(all na (=> (Nat na) (= (^ -1 (* 2 na)) 1)))", |w, g| {
        let b = number(-1);
        let n2 = by(w, &[], &nat(&two))?;
        let e = w.lemma("powMul", &[&b, &two, &n], &[&n2, &g[0]]);
        let s = w.rule_ri(&power(&b, &two), &one);
        let e = w.rule_rw("ua", &eq(&power(&b, &times(&two, &n)), &power(&u, &n)), &s, &e);
        let o = w.lemma("onePow", &[&n], &[&g[0]]);
        Ok(w.rule_rw("ua", &eq(&power(&b, &times(&two, &n)), &u), &o, &e))
    });
    m.lemma("signOdd", "(all na (=> (Nat na) (= (^ -1 (+ (* 2 na) 1)) -1)))", |w, g| {
        let b = number(-1);
        let t = times(&two, &n);
        let nt = by(w, &[&g[0]], &nat(&t))?;
        let (e, f) = (w.lemma("powNext", &[&b, &t], &[&nt]), w.lemma("signEven", &[&n], &[&g[0]]));
        by(w, &[&e, &f], &eq(&power(&b, &plus(&t, &one)), &b))
    });
    // ---------- 2^n is above every power of n in the end ----------
    let falling = |t: &Term, by: i64| (1..by).fold(t.clone(), |p, j| times(&p, &minus(t, &number(j))));
    for (lemma, by_, before) in [("fallTwo", 2, None), ("fallThree", 3, Some("fallTwo"))] {
        let goal = nn(&falling(&n, by_));
        m.lemma(lemma, &format!("(all na (=> (Nat na) {goal}))"), |w, g| {
            // 0, or one more than k, and then it is k + 1 times the same for k
            let c = w.lemma("natCases", &[&n], &[&g[0]]);
            w.cases(&c, &goal, |w, z| { let f = by(w, &[z], &zero(&falling(&n, by_)))?; Ok(w.lemma("zeroNn", &[&falling(&n, by_)], &[&f])) }, |w, h| open(w, h, "ka", &goal, |w, h| {
                let (nk, e) = (h[0].clone(), h[1].clone());
                let nk1 = w.lemma("natNext", &[&k], &[&nk]);
                let low = w.lemma("natNn", &[&plus(&k, &one)], &[&nk1]);
                let less = match before { Some(l) => w.lemma(l, &[&k], &[&nk]), None => w.lemma("natNn", &[&k], &[&nk]) };
                let f = w.lemma("nnMul", &[&plus(&k, &one), &less.says.split().1[1].clone()], &[&low, &less]);
                let f = w.recast("0<=", &f, &falling(&plus(&k, &one), by_));
                let e = w.turned(&e);
                Ok(w.rule_rw("ua", &nn(&falling(&u, by_)), &e, &f))
            }))
        });
    }
    for (lemma, below, fall, part) in [("powTwo", "(+ (* 1/2 na na) (* 1/2 na) 1)", "fallTwo", Rat::frac(1, 2)), ("powThree", "(+ (* 1/6 na na na) (* 5/6 na) 1)", "fallThree", Rat::frac(1, 6))] {
        let q = |t: &Term| read(below).swap(&n, t);
        m.lemma(lemma, &format!("(all xa (all na (=> (<= 0 (- xa 2)) (Nat na) (<= 0 (- (^ xa na) {below})))))"), |w, g| {
            let d = |t: &Term| minus(&power(&x, t), &q(t));
            let z = w.lemma("nnZero", &[], &[]);
            let z = w.recast("0<=", &z, &d(&number(0)));
            let n2 = by(w, &[], &nn(&two))?;
            let nx = w.lemma("nnAdd", &[&minus(&x, &two), &two], &[&g[0], &n2]);
            let nx = w.recast("0<=", &nx, &x);
            induct(w, &fun("ua", &nn(&d(&u))), &n, &g[1], &z, |w, nk, i| {
                // x x^k - q(k + 1) is (x - 2) x^k + 2 (x^k - q(k)) + (2 q(k) - q(k + 1)), and the last part is k (k - 1)/2 or k (k - 1)(k - 2)/6
                let next = plus(&k, &one);
                let pk = w.lemma("nnPow", &[&x, &k], &[&nx, nk]);
                let first = times(&minus(&x, &two), &power(&x, &k));
                let a = w.lemma("nnMul", &[&minus(&x, &two), &power(&x, &k)], &[&g[0], &pk]);
                let b = w.lemma("nnAdd", &[&d(&k), &d(&k)], &[i, i]);
                let (l, r) = (w.lemma(fall, &[&k], &[nk]), w.rule_li(&part));
                let (c, r) = (l.says.split().1[1].clone(), w.lemma("posNn", &[&number(part.clone())], &[&r]));
                let c_ = w.lemma("nnMul", &[&number(part.clone()), &c], &[&r, &l]);
                let ab = w.lemma("nnAdd", &[&first, &plus(&d(&k), &d(&k))], &[&a, &b]);
                let all = w.lemma("nnAdd", &[&plus(&first, &plus(&d(&k), &d(&k))), &times(&number(part.clone()), &c)], &[&ab, &c_]);
                let all = w.recast("0<=", &all, &minus(&times(&x, &power(&x, &k)), &q(&next)));
                let e = w.lemma("powNext", &[&x, &k], &[nk]);
                let e = w.turned(&e);
                Ok(w.rule_rw("ua", &nn(&minus(&u, &q(&next))), &e, &all))
            })
        });
    }
    // ---------- a place below s and below 1 ----------
    m.lemma("placeNear", "(all xa (=> (Pos xa) (some ub (& (Pos ub) (& (Pos (- xa ub)) (Pos (- 1 ub)))))))", |w, g| {
        let goal = some("ub", &and(&pos(&name("ub")), &and(&pos(&minus(&x, &name("ub"))), &pos(&minus(&one, &name("ub"))))));
        made(w, &goal, &times(&x, &inv(&plus(&one, &x))), &[&g[0]])
    });
    m.lemma("aboveOne", "(all xa (=> (Pos xa) (Pos (- 1 xa)) (Pos (- (inv xa) 1))))", |w, g| by(w, &[&g[0], &g[1]], &pos(&minus(&inv(&x), &one))));
    // ---------- a prime that divides a power divides its base ----------
    let shared = |t: &Term| some("ub", &and(&nat(&name("ub")), &eq(t, &times(&name("nb"), &name("ub")))));
    m.lemma("primePower", &format!("(all nb (all xa (all na (=> (prime nb) (Nat xa) (Nat na) {} {}))))", shared(&power(&x, &n)), shared(&x)), |w, g| {
        let goal = |t: &Term| imp(&shared(&power(&x, t)), &shared(&x));
        let z = w.suppose::<()>(&shared(&power(&x, &number(0))), |w, h| {
            // 1 = p u, where p is above 1
            let no = name("False");
            let f = open(w, h, "ka", &no, |w, h| {
                let above = w.lemma("primeAbove", &[&p], &[&g[0]]);
                let unit = w.rule_ri(&power(&x, &number(0)), &one);
                let e = w.rule_rw("ua", &eq(&u, &times(&p, &k)), &unit, &h[1]);
                let c = w.lemma("natCases", &[&k], &[&h[0]]);
                w.cases(&c, &no, |w, z| by(w, &[z, &e], &no), |w, h| open(w, h, "kb", &no, |w, h| {
                    let low = w.lemma("natNn", &[&name("kb")], &[&h[0]]);
                    by(w, &[&low, &h[1], &e, &above], &no)
                }))
            })?;
            Ok(w.anything(&f, &shared(&x)))
        })?;
        let f = induct(w, &fun("ua", &goal(&u)), &n, &g[2], &z, |w, nk, i| {
            let next = plus(&k, &one);
            w.suppose::<()>(&shared(&power(&x, &next)), |w, h| {
                let e = w.lemma("powNext", &[&x, &k], &[nk]);
                let h = w.rule_rw("ua", &shared(&u), &e, h);
                let nxk = w.lemma("natPow", &[&x, &k], &[&g[1], nk]);
                let c = w.lemma("primeSplit", &[&p, &x, &power(&x, &k)], &[&g[0], &g[1], &nxk, &h]);
                w.cases(&c, &shared(&x), |_, h| Ok(h.clone()), |w, h| Ok(w.rule_mp(i, &[h])))
            })
        })?;
        Ok(w.rule_mp(&f, &[&g[3]]))
    });
}
