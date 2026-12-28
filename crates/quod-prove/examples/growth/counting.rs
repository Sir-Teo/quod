//! Roots of any order that are no fractions, things in boxes, the numbers of Pascal's triangle, and a number against its digits.
use super::*;
use super::growth::{grows, undoes};

/// What is supposed of the triangle: its left edge, the empty top row, and that each number is the sum of the two above it
pub const TRIANGLE: [&str; 3] = ["(all ka (=> (Nat ka) (= (Ga ka 0) 1)))", "(all ka (=> (Nat ka) (= (Ga 0 (+ ka 1)) 0)))", "(all ka (all kb (=> (Nat ka) (Nat kb) (= (Ga (+ ka 1) (+ kb 1)) (+ (Ga ka kb) (Ga ka (+ kb 1)))))))"];

pub fn counting(m: &mut Maker) {
    let [x, n, ma, mb, k, j, p] = ["xa", "na", "ma", "mb", "ka", "kb", "nb"].map(name);
    let (one, o, u) = (number(1), number(0), name("uc"));
    let next = |t: &Term| plus(t, &number(1));

    // ---------- a^n = p^e c b^n with 0 < e < n, where p does not divide c, only for b = 0 ----------
    // n is kb + 1 + (kc) and e is kb + 1: qa and qb are natural, e = qa + 1, n = e + qb + 1
    let (qa, qb, c, a, b) = (name("qa"), name("qb"), name("qc"), name("ra"), name("rb"));
    let e = next(&qa);
    let rest = next(&qb);
    let n_ = plus(&e, &rest);
    let square = eq(&power(&a, &n_), &times(&times(&power(&p, &e), &c), &power(&b, &n_)));
    let body = |t: &Term| all("ra", &all("rb", &imp(&nat(&a), &imp(&nat(&b), &imp(&nn(&minus(t, &b)), &imp(&square, &zero(&b)))))));
    m.lemma("rootDown", &format!("(all nb (all qa (all qb (all qc (=> (prime nb) (Nat qa) (Nat qb) (Nat qc) (~ {}) (all na (=> (Nat na) {})))))))", multiple(&p, &c), body(&n)), |w, g| {
        // The letters of the inside were taken off too: g is prime, qa, qb, qc, not p | c, na, ra, rb, rb <= na, the equation
        let near = |w: &mut Writer, t: &Term| by(w, &[&g[1], &g[2]], &nat(t));
        let (ne, nrest, nn1, npn) = (near(w, &e)?, near(w, &rest)?, near(w, &n_)?, w.lemma("primeNat", &[&p], &[&g[0]]));
        let property = fun("uc", &body(&u));
        let z = {
            let f = w.suppose::<()>(&nat(&a), |w, _| w.suppose(&nat(&b), |w, nb| w.suppose(&nn(&minus(&o, &b)), |w, h| w.suppose(&square, |w, _| {
                let f = w.lemma("natNn", &[&b], &[nb]);
                let h = w.recast("0<=", h, &neg(&b));
                Ok(w.lemma("nnBoth", &[&b], &[&f, &h]))
            }))))?;
            let f = w.rule_ge("rb", &f);
            w.rule_ge("ra", &f)
        };
        let all_ = induct(w, &property, &n, &g[5], &z, |w, _, i| {
            let f = w.suppose::<()>(&nat(&a), |w, na| w.suppose(&nat(&b), |w, nb| w.suppose(&nn(&minus(&next(&k), &b)), |w, small| w.suppose(&square, |w, eqn| {
                let goal = zero(&b);
                let (pe, bn, pf) = (power(&p, &e), power(&b, &n_), power(&p, &qb));
                let (nbn, npf) = (w.lemma("natPow", &[&b, &n_], &[nb, &nn1]), w.lemma("natPow", &[&p, &qb], &[&npn, &g[2]]));
                let npqa = w.lemma("natPow", &[&p, &qa], &[&npn, &g[1]]);
                let pe_ = w.lemma("powNext", &[&p, &qa], &[&g[1]]);
                // p divides a^n, and so a
                let t = times(&times(&power(&p, &qa), &c), &bn);
                let nt = by(w, &[&npqa, &g[3], &nbn], &nat(&t))?;
                let f = by(w, &[eqn, &pe_], &eq(&power(&a, &n_), &times(&p, &t)))?;
                let goal_a = multiple(&p, &power(&a, &n_));
                let f = made(w, &goal_a, &t, &[&nt, &f])?;
                let pa = w.lemma("primePower", &[&p, &a, &n_], &[&g[0], na, &nn1, &f]);
                open(w, &pa, "xa", &goal, |w, h| {
                    // a = p x: p^f x^n = c b^n
                    let xn = power(&x, &n_);
                    let nxn = w.lemma("natPow", &[&x, &n_], &[&h[0], &nn1]);
                    let e1 = w.lemma("mulPow", &[&p, &x, &n_], &[&nn1]);
                    let e1 = { let back = w.turned(&h[1]); w.rule_rw("uc", &eq(&power(&u, &n_), &times(&power(&p, &n_), &xn)), &back, &e1) };
                    let split = w.lemma("powAdd", &[&p, &e, &rest], &[&ne, &nrest]);
                    let pr = w.lemma("powNext", &[&p, &qb], &[&g[2]]);
                    let ppos = by(w, &[&g[0]], &pos(&p))?;
                    let pepos = w.lemma("posPow", &[&p, &e], &[&ppos, &ne]);
                    let penz = w.lemma("posNotZero", &[&pe], &[&pepos]);
                    let d = minus(&times(&times(&p, &pf), &xn), &times(&c, &bn));
                    let f = by(w, &[&e1, eqn, &split, &pr], &zero(&times(&pe, &d)))?;
                    let f = w.lemma("cancel", &[&pe, &d], &[&penz, &f]);
                    let mid = w.lemma("zeroSub", &[&times(&times(&p, &pf), &xn), &times(&c, &bn)], &[&f]);
                    // p divides c b^n, so it divides b
                    let t = times(&pf, &xn);
                    let nt = w.lemma("natMul", &[&pf, &xn], &[&npf, &nxn]);
                    let f = by(w, &[&mid], &eq(&times(&c, &bn), &times(&p, &t)))?;
                    let f = made(w, &multiple(&p, &times(&c, &bn)), &t, &[&nt, &f])?;
                    let f = w.lemma("primeSplit", &[&p, &c, &bn], &[&g[0], &g[3], &nbn, &f]);
                    w.cases(&f, &goal, |w, h| Ok(w.clash(h, &g[4], &goal)), |w, h_| {
                        let pb = w.lemma("primePower", &[&p, &b, &n_], &[&g[0], nb, &nn1, h_]);
                        open(w, &pb, "xb", &goal, |w, v| {
                            let y = name("xb");
                            let yn = power(&y, &n_);
                            let e2 = w.lemma("mulPow", &[&p, &y, &n_], &[&nn1]);
                            let e2 = { let back = w.turned(&v[1]); w.rule_rw("uc", &eq(&power(&u, &n_), &times(&power(&p, &n_), &yn)), &back, &e2) };
                            // x^n = p^e c y^n
                            let rnz = { let f = w.lemma("posPow", &[&p, &rest], &[&ppos, &nrest]); w.lemma("posNotZero", &[&power(&p, &rest)], &[&f]) };
                            let right = times(&times(&pe, &c), &yn);
                            let d = minus(&xn, &right);
                            let f = by(w, &[&mid, &e2, &split, &pr], &zero(&times(&power(&p, &rest), &d)))?;
                            let f = w.lemma("cancel", &[&power(&p, &rest), &d], &[&rnz, &f]);
                            let smaller = w.lemma("zeroSub", &[&xn, &right], &[&f]);
                            // y is smaller than b, if b is not 0
                            let low = w.lemma("natNn", &[&y], &[&v[0]]);
                            let c0 = w.lemma("natCases", &[&y], &[&v[0]]);
                            w.cases(&c0, &goal, |w, z| by(w, &[z, &v[1]], &goal), |w, s| open(w, s, "xc", &goal, |w, s| {
                                let nz = w.lemma("natNn", &[&name("xc")], &[&s[0]]);
                                let above = w.lemma("primeAbove", &[&p], &[&g[0]]);
                                let gap = { let (a, b) = (by(w, &[&npn], &whole(&minus(&p, &one)))?, by(w, &[&above], &pos(&minus(&p, &one)))?); w.lemma("wholeStrict", &[&minus(&p, &one)], &[&a, &b]) };
                                // k - y = (k + 1 - b) + (p - 2) y + (y - 1)
                                let py = w.lemma("nnMul", &[&minus(&minus(&p, &one), &one), &y], &[&gap, &low]);
                                let a1 = w.lemma("nnAdd", &[&minus(&next(&k), &b), &times(&minus(&minus(&p, &one), &one), &y)], &[small, &py]);
                                let a2 = w.lemma("nnAdd", &[&plus(&minus(&next(&k), &b), &times(&minus(&minus(&p, &one), &one), &y)), &name("xc")], &[&a1, &nz]);
                                let l = a2.says.split().1[1].clone();
                                let same = by(w, &[&v[1], &s[1]], &eq(&l, &minus(&k, &y)))?;
                                let less = w.rule_rw("uc", &nn(&u), &same, &a2);
                                let f = w.rule_sp(i, &[&x, &y]);
                                let f = w.rule_mp(&f, &[&h[0], &v[0], &less, &smaller]);
                                by(w, &[&f, &v[1]], &goal)
                            }))
                        })
                    })
                })
            }))))?;
            let f = w.rule_ge("rb", &f);
            Ok(w.rule_ge("ra", &f))
        })?;
        let f = w.rule_sp(&all_, &[&a, &b]);
        Ok(w.rule_mp(&f, &[&g[6], &g[7], &g[8], &g[9]]))
    });

    // ---------- two numbers that are not below 0 and have the same power are the same ----------
    let (x, y) = (name("xa"), name("xb"));
    m.lemma("zeroPow", "(all na (=> (Nat na) (Pos na) (= (^ 0 na) 0)))", |w, g| {
        let c = w.lemma("natCases", &[&n], &[&g[0]]);
        let goal = zero(&power(&o, &n));
        w.cases(&c, &goal, |w, h| { let nz = w.lemma("posNotZero", &[&n], &[&g[1]]); Ok(w.clash(h, &nz, &goal)) }, |w, h| open(w, h, "kb", &goal, |w, v| {
            let e = w.lemma("powNext", &[&o, &j], &[&v[0]]);
            let back = w.turned(&v[1]);
            let e = w.rule_rw("uc", &eq(&power(&o, &u), &times(&o, &power(&o, &j))), &back, &e);
            by(w, &[&e], &goal)
        }))
    });
    m.lemma("powSame", "(all xa (all xb (all na (=> (<= 0 xa) (<= 0 xb) (Nat na) (Pos na) (= (^ xa na) (^ xb na)) (= xa xb)))))", |w, g| {
        let goal = eq(&x, &y);
        let o_ = w.lemma("zeroPow", &[&n], &[&g[2], &g[3]]);
        // If one of them is 0 the other one cannot be above 0
        let one = |w: &mut Writer, b: &Term, za: &Fact, pb: &Fact, e: &Fact| {
            let back = w.turned(za);
            let f = w.rule_rw("uc", &zero(&power(&u, &n)), &back, &o_);
            let f = w.rule_rw("uc", &zero(&u), e, &f);
            let p = w.lemma("posPow", &[b, &n], &[pb, &g[2]]);
            let p = w.lemma("posNotZero", &[&power(b, &n)], &[&p]);
            w.clash(&f, &p, &goal)
        };
        let (ca, cb) = (w.lemma("nnCases", &[&x], &[&g[0]]), w.lemma("nnCases", &[&y], &[&g[1]]));
        let turned = w.turned(&g[4]);
        w.cases(&ca, &goal, |w, pa| w.cases(&cb, &goal, |w, pb| {
            // n ln(x) = n ln(y)
            let (expo, loga) = (name("expo"), name("loga"));
            let (e, l) = (w.lemma("expoThere", &[], &[]), w.lemma("logaThere", &[], &[]));
            let (a, b) = (w.lemma("logPow", &[&expo, &loga, &x, &n], &[&e, &l, pa, &g[2]]), w.lemma("logPow", &[&expo, &loga, &y, &n], &[&e, &l, pb, &g[2]]));
            let a = w.rule_rw("uc", &eq(&loga.apply(&u), &times(&n, &loga.apply(&x))), &g[4], &a);
            let d = minus(&loga.apply(&x), &loga.apply(&y));
            let f = by(w, &[&a, &b], &zero(&times(&n, &d)))?;
            let nz = w.lemma("posNotZero", &[&n], &[&g[3]]);
            let f = w.lemma("cancel", &[&n, &d], &[&nz, &f]);
            let f = w.lemma("zeroSub", &[&loga.apply(&x), &loga.apply(&y)], &[&f]);
            Ok(w.lemma("logSame", &[&expo, &loga, &x, &y], &[&e, &l, pa, pb, &f]))
        }, |w, zb| Ok(one(w, &x, zb, pa, &turned))), |w, za| w.cases(&cb, &goal, |w, pb| Ok(one(w, &y, za, pb, &g[4])), |w, zb| { let b = w.turned(zb); let f = w.rule_rw("uc", &eq(&x, &u), &b, za); Ok(f) }))
    });

    // ---------- P = r Q in whole numbers, where r^n = p^e c and 0 < e < n: only for Q = 0 ----------
    let (r, big_p, big_q) = (name("xa"), name("ma"), name("mb"));
    m.lemma("rootWhole", &format!("(all nb (all qa (all qb (all qc (all xd (all na (all xa (=> (prime nb) (Nat qa) (Nat qb) (Nat qc) (~ {}) (= na (+ (+ qa 1) (+ qb 1))) (= xd (+ qa 1)) (<= 0 xa) (= (^ xa na) (* (^ nb xd) qc)) (all ma (all mb (=> (whole ma) (whole mb) (= ma (* xa mb)) (= mb 0)))))))))))))", multiple(&p, &c)), |w, g| {
        let r_ = w.rule_rw("uc", &eq(&power(&r, &u), &times(&power(&p, &name("xd")), &c)), &g[5], &g[8]);
        let r_ = w.rule_rw("uc", &eq(&power(&r, &n_), &times(&power(&p, &u), &c)), &g[6], &r_);
        let nn1 = by(w, &[&g[1], &g[2]], &nat(&n_))?;
        // With natural numbers the lemma above does it
        let natural = |w: &mut Writer, a: &Term, b: &Term, wa: &Fact, nb: &Fact, e: &Fact| -> Done {
            let f = w.lemma("natNn", &[b], &[nb]);
            let f = w.lemma("nnMul", &[&r, b], &[&g[7], &f]);
            let back = w.turned(e);
            let f = w.rule_rw("uc", &nn(&u), &back, &f);
            let na = w.lemma("wholeNat", &[a], &[wa, &f]);
            let m = w.lemma("mulPow", &[&r, b, &n_], &[&nn1]);
            let m = w.rule_rw("uc", &eq(&power(&u, &n_), &times(&power(&r, &n_), &power(b, &n_))), &back, &m);
            let m = w.rule_rw("uc", &eq(&power(a, &n_), &times(&u, &power(b, &n_))), &r_, &m);
            let f = w.lemma("rootDown", &[&p, &qa, &qb, &c], &[&g[0], &g[1], &g[2], &g[3], &g[4]]);
            let f = w.rule_sp(&f, &[b]);
            let f = w.rule_mp(&f, &[nb]);
            let f = w.rule_sp(&f, &[a, b]);
            let z = w.lemma("nnZero", &[], &[]);
            let z = w.recast("0<=", &z, &minus(b, b));
            Ok(w.rule_mp(&f, &[&na, nb, &z, &m]))
        };
        let h = w.lemma("wholeCases", &[&big_q], &[&g[10]]);
        w.cases(&h, &zero(&big_q), |w, h| natural(w, &big_p, &big_q, &g[9], h, &g[11]), |w, h| {
            let wa = w.lemma("wholeNeg", &[&big_p], &[&g[9]]);
            let e = by(w, &[&g[11]], &eq(&neg(&big_p), &times(&r, &neg(&big_q))))?;
            let f = natural(w, &neg(&big_p), &neg(&big_q), &wa, h, &e)?;
            by(w, &[&f], &zero(&big_q))
        })
    });

    // ---------- ln(a) Q = P ln(b) in whole numbers, where a prime divides only one of a and b: only for Q = 0 ----------
    let (f_, l, x_, y_) = (name("Fa"), name("Fb"), name("xa"), name("xb"));
    for (word, of_first) in [("logWhole", true), ("logWholeBase", false)] {
        let (has, not_) = if of_first { (&x_, &y_) } else { (&y_, &x_) };
        let about = format!("{} {}", grows(&f_), undoes(&f_, &l));
        m.lemma(word, &format!("(all Fa (all Fb (all nb (all xa (all xb (=> {about} (prime nb) (Nat xa) (Nat xb) (Pos (- xa 1)) (Pos (- xb 1)) {} (~ {}) (all ma (all mb (=> (whole ma) (whole mb) (= (* (* (Fb xa) (inv (Fb xb))) mb) ma) (= mb 0)))))))))))", multiple(&p, has), multiple(&p, not_)), |w, g| {
            // g: E, L, prime, Nat a, Nat b, a > 1, b > 1, p | one, not p | the other, whole P, whole Q, the equation
            let curves: [&Term; 2] = [&f_, &l];
            let above = |w: &mut Writer, t: &Term, h: &Fact| -> Result<(Fact, Fact), ()> {
                let one_ = w.rule_li(&1.into());
                let n1 = w.lemma("posNn", &[&one], &[&one_]);
                let pt = w.lemma("posNnAdd", &[&minus(t, &one), &one], &[h, &n1]);
                let pt = w.recast("Pos", &pt, t);
                let up = w.lemma("logUp", &[curves[0], curves[1], &one, t], &[&g[0], &g[1], &one_, &pt, h]);
                let z = w.lemma("logOne", &curves, &[&g[0], &g[1]]);
                let less = up.says.split().1[0].clone();
                let same = by(w, &[&z], &eq(&less, &l.apply(t)))?;
                Ok((pt, w.rule_rw("uc", &pos(&u), &same, &up)))
            };
            let ((px, lx), (py, ly)) = (above(w, &x_, &g[5])?, above(w, &y_, &g[6])?);
            let nz = w.lemma("posNotZero", &[&l.apply(&y_)], &[&ly]);
            let i = w.lemma("inverse", &[&l.apply(&y_)], &[&nz]);
            let plain = by(w, &[&g[11], &i], &eq(&times(&l.apply(&x_), &big_q), &times(&big_p, &l.apply(&y_))))?;
            let natural = |w: &mut Writer, a: &Term, b: &Term, wa: &Fact, nb: &Fact, e: &Fact| -> Done {
                let low = w.lemma("natNn", &[b], &[nb]);
                let l0 = w.lemma("posNn", &[&l.apply(&x_)], &[&lx]);
                let low = w.lemma("nnMul", &[&l.apply(&x_), b], &[&l0, &low]);
                let low = w.rule_rw("uc", &nn(&u), e, &low);
                let low = w.recast("0<=", &low, &times(&l.apply(&y_), a));
                let low = w.lemma("nnDivide", &[&l.apply(&y_), a], &[&ly, &low]);
                let na = w.lemma("wholeNat", &[a], &[wa, &low]);
                let (e1, e2) = (w.lemma("logPow", &[&f_, &l, &x_, b], &[&g[0], &g[1], &px, nb]), w.lemma("logPow", &[&f_, &l, &y_, a], &[&g[0], &g[1], &py, &na]));
                let (p1, p2) = (w.lemma("posPow", &[&x_, b], &[&px, nb]), w.lemma("posPow", &[&y_, a], &[&py, &na]));
                let same = by(w, &[&e1, &e2, e], &eq(&l.apply(&power(&x_, b)), &l.apply(&power(&y_, a))))?;
                let same = w.lemma("logSame", &[&f_, &l, &power(&x_, b), &power(&y_, a)], &[&g[0], &g[1], &p1, &p2, &same]);
                let goal = zero(b);
                // The power of the one that p divides, with an exponent above 0
                let divides = |w: &mut Writer, t: &Term, k: &Term, nk: &Fact, nt: &Fact, other: &Term, no: &Term, nother: &Fact, nno: &Fact, same: &Fact, exponent: &Fact| -> Done {
                    // exponent: the exponent is k + 1; same: t^exponent = no^other
                    let pn = w.lemma("powNext", &[t, k], &[nk]);
                    let npw = w.lemma("natPow", &[t, k], &[nt, nk]);
                    let back = w.turned(exponent);
                    let pn = w.rule_rw("uc", &eq(&power(t, &u), &times(t, &power(t, k))), &back, &pn);
                    let there = g[7].clone();
                    let goal_ = multiple(&p, &power(no, other));
                    let f = open(w, &there, "xc", &goal_, |w, v| {
                        let s = times(&name("xc"), &power(t, k));
                        let ns = w.lemma("natMul", &[&name("xc"), &power(t, k)], &[&v[0], &npw]);
                        let e = by(w, &[same, &pn, &v[1]], &eq(&power(no, other), &times(&p, &s)))?;
                        made(w, &goal_, &s, &[&ns, &e])
                    })?;
                    let f = w.lemma("primePower", &[&p, no, other], &[&g[2], nno, nother, &f]);
                    Ok(w.clash(&f, &g[8], &goal))
                };
                if of_first {
                    let h = w.lemma("natCases", &[b], &[nb]);
                    w.cases(&h, &goal, |_, h| Ok(h.clone()), |w, h| open(w, h, "kb", &goal, |w, v| divides(w, &x_, &j, &v[0], &g[3], a, &y_, &na, &g[4], &same, &v[1])))
                } else {
                    let h = w.lemma("natCases", &[a], &[&na]);
                    w.cases(&h, &goal, |w, h| {
                        let z = by(w, &[e, h], &zero(&times(&l.apply(&x_), b)))?;
                        let nz = w.lemma("posNotZero", &[&l.apply(&x_)], &[&lx]);
                        Ok(w.lemma("cancel", &[&l.apply(&x_), b], &[&nz, &z]))
                    }, |w, h| open(w, h, "kb", &goal, |w, v| { let back = w.turned(&same); divides(w, &y_, &j, &v[0], &g[4], b, &x_, nb, &g[3], &back, &v[1]) }))
                }
            };
            let h = w.lemma("wholeCases", &[&big_q], &[&g[10]]);
            w.cases(&h, &zero(&big_q), |w, h| natural(w, &big_p, &big_q, &g[9], h, &plain), |w, h| {
                let wa = w.lemma("wholeNeg", &[&big_p], &[&g[9]]);
                let e = by(w, &[&plain], &eq(&times(&l.apply(&x_), &neg(&big_q)), &times(&neg(&big_p), &l.apply(&y_))))?;
                let f = natural(w, &neg(&big_p), &neg(&big_q), &wa, h, &e)?;
                by(w, &[&f], &zero(&big_q))
            })
        });
    }

    // ---------- things in boxes: n boxes with at most m in each hold at most m n ----------
    let (f, s) = (name("Fa"), name("Fb"));
    let within = |t: &Term| all("kb", &imp(&nat(&j), &imp(&nn(&minus(&j, &one)), &imp(&nn(&minus(t, &j)), &nn(&minus(&ma, &f.apply(&j)))))));
    m.lemma("boxes", &format!("(all Fa (all Fb (all ma (=> (= (Fb 0) 0) (all ka (=> (Nat ka) (= (Fb (+ ka 1)) (+ (Fb ka) (Fa (+ ka 1)))))) (all na (=> (Nat na) {} {}))))))", within(&n), nn(&minus(&times(&ma, &n), &s.apply(&n)))), |w, g| {
        let goal = |t: &Term| imp(&within(t), &nn(&minus(&times(&ma, t), &s.apply(t))));
        let z = w.suppose::<()>(&within(&o), |w, _| { let z = w.lemma("nnZero", &[], &[]); let e = by(w, &[&g[0]], &eq(&o, &minus(&times(&ma, &o), &s.apply(&o))))?; Ok(w.rule_rw("uc", &nn(&u), &e, &z)) })?;
        let all_ = induct(w, &fun("uc", &goal(&u)), &n, &g[2], &z, |w, nk, i| w.suppose(&within(&next(&k)), |w, h| {
            // The first k boxes, and the last one
            let l = w.suppose::<()>(&nat(&j), |w, nj| w.suppose(&nn(&minus(&j, &one)), |w, a| w.suppose(&nn(&minus(&k, &j)), |w, b| {
                let f = w.rule_sp(h, &[&j]);
                let one_ = w.rule_li(&1.into());
                let one_ = w.lemma("posNn", &[&one], &[&one_]);
                let b = w.lemma("nnAdd", &[&minus(&k, &j), &one], &[b, &one_]);
                let b = w.recast("0<=", &b, &minus(&next(&k), &j));
                Ok(w.rule_mp(&f, &[nj, a, &b]))
            })))?;
            let l = w.rule_ge("kb", &l);
            let first = w.rule_mp(i, &[&l]);
            let nk1 = w.lemma("natNext", &[&k], &[nk]);
            let low = w.lemma("natNn", &[&k], &[nk]);
            let low = w.recast("0<=", &low, &minus(&next(&k), &one));
            let z = w.lemma("nnZero", &[], &[]);
            let z = w.recast("0<=", &z, &minus(&next(&k), &next(&k)));
            let last = w.rule_sp(h, &[&next(&k)]);
            let last = w.rule_mp(&last, &[&nk1, &low, &z]);
            let sum = w.lemma("nnAdd", &[&minus(&times(&ma, &k), &s.apply(&k)), &minus(&ma, &f.apply(&next(&k)))], &[&first, &last]);
            let step = w.rule_sp(&g[1], &[&k]);
            let step = w.rule_mp(&step, &[nk]);
            let l = sum.says.split().1[1].clone();
            let same = by(w, &[&step], &eq(&l, &minus(&times(&ma, &next(&k)), &s.apply(&next(&k)))))?;
            Ok(w.rule_rw("uc", &nn(&u), &same, &sum))
        }))?;
        Ok(w.rule_mp(&all_, &[&g[3]]))
    });

    // ---------- the triangle ----------
    let tri = name("Ga");
    let t = |a: &Term, b: &Term| tri.apply(a).apply(b);
    let given = TRIANGLE.join(" ");
    let edge = |w: &mut Writer, g: &[Fact], a: &Term, na: &Fact| { let f = w.rule_sp(&g[0], &[a]); w.rule_mp(&f, &[na]) };
    let top = |w: &mut Writer, g: &[Fact], a: &Term, na: &Fact| { let f = w.rule_sp(&g[1], &[a]); w.rule_mp(&f, &[na]) };
    let pascal = |w: &mut Writer, g: &[Fact], a: &Term, b: &Term, na: &Fact, nb: &Fact| { let f = w.rule_sp(&g[2], &[a, b]); w.rule_mp(&f, &[na, nb]) };
    // (k + 1) C(n, k + 1) = (n - k) C(n, k)
    let along = |a: &Term, b: &Term| eq(&times(&next(b), &t(a, &next(b))), &times(&minus(a, b), &t(a, b)));
    m.lemma("rowStep", &format!("(all Ga (=> {given} (all na (=> (Nat na) (all ma (=> (Nat ma) {}))))))", along(&n, &ma)), |w, g| {
        let row = |a: &Term| all("mb", &imp(&nat(&mb), &along(a, &mb)));
        // 0, or one more than k, whatever is to be shown
        let two = |w: &mut Writer, f: &dyn Fn(&mut Writer, &Fact) -> Done, h: &dyn Fn(&mut Writer, &[Fact]) -> Done, goal: &Term, nm: &Fact| { let c = w.lemma("natCases", &[&mb], &[nm]); w.cases(&c, goal, f, |w, s| open(w, s, "kb", goal, h)) };
        let z = w.suppose::<()>(&nat(&mb), |w, nm| {
            let goal = along(&o, &mb);
            let a = top(w, g, &mb, nm);
            two(w, &|w, e| by(w, &[&a, e], &goal), &|w, v| { let b = top(w, g, &j, &v[0]); let back = w.turned(&v[1]); let b = w.rule_rw("uc", &zero(&t(&o, &u)), &back, &b); by(w, &[&a, &b], &goal) }, &goal, nm)
        })?;
        let z = w.rule_ge("mb", &z);
        let f = induct(w, &fun("uc", &row(&u)), &n, &g[3], &z, |w, nk, i| {
            let f = w.suppose::<()>(&nat(&mb), |w, nm| {
                let goal = along(&next(&k), &mb);
                let here = w.rule_sp(i, &[&mb]);
                let here = w.rule_mp(&here, &[nm]);
                let up = pascal(w, g, &k, &mb, nk, nm);
                let nk1 = w.lemma("natNext", &[&k], &[nk]);
                two(w, &|w, e| {
                    // In the first place both are 1
                    let (a, b) = (edge(w, g, &k, nk), edge(w, g, &next(&k), &nk1));
                    let back = w.turned(e);
                    let (a, b) = (w.rule_rw("uc", &eq(&t(&k, &u), &one), &back, &a), w.rule_rw("uc", &eq(&t(&next(&k), &u), &one), &back, &b));
                    by(w, &[&here, &up, &a, &b, e], &goal)
                }, &|w, v| {
                    let before = w.rule_sp(i, &[&j]);
                    let before = w.rule_mp(&before, &[&v[0]]);
                    let left = pascal(w, g, &k, &j, nk, &v[0]);
                    let back = w.turned(&v[1]);
                    let before = w.rule_rw("uc", &before.says.swap(&next(&j), &u), &back, &before);
                    let left = w.rule_rw("uc", &left.says.swap(&next(&j), &u), &back, &left);
                    by(w, &[&here, &up, &before, &left, &v[1]], &goal)
                }, &goal, nm)
            })?;
            Ok(w.rule_ge("mb", &f))
        })?;
        let f = w.rule_sp(&f, &[&ma]);
        Ok(w.rule_mp(&f, &[&g[4]]))
    });
    // (k + 1) C(n + 1, k + 1) = (n + 1) C(n, k)
    m.lemma("rowUp", &format!("(all Ga (=> {given} (all na (all ma (=> (Nat na) (Nat ma) (= (* (+ ma 1) (Ga (+ na 1) (+ ma 1))) (* (+ na 1) (Ga na ma))))))))"), |w, g| {
        let a = w.lemma("rowStep", &[&tri], &[&g[0], &g[1], &g[2]]);
        let a = w.rule_sp(&a, &[&n]);
        let a = w.rule_mp(&a, &[&g[3]]);
        let a = w.rule_sp(&a, &[&ma]);
        let a = w.rule_mp(&a, &[&g[4]]);
        let b = pascal(w, g, &n, &ma, &g[3], &g[4]);
        by(w, &[&a, &b], &eq(&times(&next(&ma), &t(&next(&n), &next(&ma))), &times(&next(&n), &t(&n, &ma))))
    });
    let known = |w: &mut Writer, g: &[Fact], l: &str, a: &Term, b: &Term, na: &Fact, nb: &Fact| {
        let f = w.lemma(l, &[&tri], &[&g[0], &g[1], &g[2]]);
        if l == "rowStep" { let f = w.rule_sp(&f, &[a]); let f = w.rule_mp(&f, &[na]); let f = w.rule_sp(&f, &[b]); return w.rule_mp(&f, &[nb]) }
        let f = w.rule_sp(&f, &[a, b]);
        w.rule_mp(&f, &[na, nb])
    };
    m.lemma("rowNat", &format!("(all Ga (=> {given} (all na (=> (Nat na) (all ma (=> (Nat ma) (Nat (Ga na ma))))))))"), |w, g| {
        let row = |a: &Term| all("mb", &imp(&nat(&mb), &nat(&t(a, &mb))));
        let two = |w: &mut Writer, a: &Term, na: &Fact, later: &dyn Fn(&mut Writer, &Fact) -> Done| {
            let goal = nat(&t(a, &mb));
            let f = w.suppose::<()>(&nat(&mb), |w, nm| {
                let c = w.lemma("natCases", &[&mb], &[nm]);
                w.cases(&c, &goal, |w, e| {
                    let f = edge(w, g, a, na);
                    let back = w.turned(e);
                    let f = w.rule_rw("uc", &eq(&t(a, &u), &one), &back, &f);
                    let f = w.turned(&f);
                    let o = by(w, &[], &nat(&one))?;
                    Ok(w.rule_rw("uc", &nat(&u), &f, &o))
                }, |w, s| open(w, s, "kb", &goal, |w, v| { let f = later(w, &v[0])?; let back = w.turned(&v[1]); Ok(w.rule_rw("uc", &nat(&t(a, &u)), &back, &f)) }))
            })?;
            Ok(w.rule_ge("mb", &f))
        };
        let nz = w.lemma("natZero", &[], &[]);
        let z = two(w, &o, &nz, &|w, nj| { let f = top(w, g, &j, nj); let f = w.turned(&f); let o = w.lemma("natZero", &[], &[]); Ok(w.rule_rw("uc", &nat(&u), &f, &o)) })?;
        let f = induct(w, &fun("uc", &row(&u)), &n, &g[3], &z, |w, nk, i| {
            let nk1 = w.lemma("natNext", &[&k], &[nk]);
            two(w, &next(&k), &nk1, &|w, nj| {
                let nj1 = w.lemma("natNext", &[&j], &[nj]);
                let (a, b) = (w.rule_sp(i, &[&j]), w.rule_sp(i, &[&next(&j)]));
                let (a, b) = (w.rule_mp(&a, &[nj]), w.rule_mp(&b, &[&nj1]));
                let s = w.lemma("natAdd", &[&t(&k, &j), &t(&k, &next(&j))], &[&a, &b]);
                let e = pascal(w, g, &k, &j, nk, nj);
                let e = w.turned(&e);
                Ok(w.rule_rw("uc", &nat(&u), &e, &s))
            })
        })?;
        let f = w.rule_sp(&f, &[&ma]);
        Ok(w.rule_mp(&f, &[&g[4]]))
    });
    let not_zero = |w: &mut Writer, a: &Term, na: &Fact| -> Fact { let l = w.lemma("natNn", &[a], &[na]); let o = w.rule_li(&1.into()); let f = w.lemma("posNnAdd", &[&number(1), a], &[&o, &l]); let f = w.recast("Pos", &f, &next(a)); w.lemma("posNotZero", &[&next(a)], &[&f]) };
    // x = y from (k + 1) x = (k + 1) y
    let divided = |w: &mut Writer, a: &Term, na: &Fact, x: &Term, y: &Term, from: &[&Fact]| -> Done {
        let nz = not_zero(w, a, na);
        let f = by(w, from, &zero(&times(&next(a), &minus(x, y))))?;
        let f = w.lemma("cancel", &[&next(a), &minus(x, y)], &[&nz, &f]);
        Ok(w.lemma("zeroSub", &[x, y], &[&f]))
    };
    m.lemma("rowEnd", &format!("(all Ga (=> {given} (all na (=> (Nat na) (= (Ga na na) 1)))))"), |w, g| {
        let nz = w.lemma("natZero", &[], &[]);
        let z = edge(w, g, &o, &nz);
        induct(w, &fun("uc", &eq(&t(&u, &u), &one)), &n, &g[3], &z, |w, nk, i| {
            let e = known(w, g, "rowUp", &k, &k, nk, nk);
            divided(w, &k, nk, &t(&next(&k), &next(&k)), &one, &[&e, i])
        })
    });
    m.lemma("rowSame", &format!("(all Ga (=> {given} (all ma (all na (=> (Nat ma) (Nat na) (= (Ga (+ ma na) na) (Ga (+ ma na) ma)))))))"), |w, g| {
        let goal = |b: &Term| eq(&t(&plus(&ma, b), b), &t(&plus(&ma, b), &ma));
        let a = edge(w, g, &ma, &g[3]);
        let b = w.lemma("rowEnd", &[&tri], &[&g[0], &g[1], &g[2]]);
        let b = w.rule_sp(&b, &[&ma]);
        let b = w.rule_mp(&b, &[&g[3]]);
        let b = w.turned(&b);
        let z = w.rule_rw("uc", &eq(&t(&ma, &o), &u), &b, &a);
        let e = w.rule_ri(&ma, &plus(&ma, &o));
        let z = w.rule_rw("uc", &eq(&t(&u, &o), &t(&u, &ma)), &e, &z);
        induct(w, &fun("uc", &goal(&u)), &n, &g[4], &z, |w, nk, i| {
            let s = plus(&ma, &k);
            let ns = w.lemma("natAdd", &[&ma, &k], &[&g[3], nk]);
            // (k + 1) C(s + 1, k + 1) = (s + 1) C(s, k), and (s + 1 - m) C(s + 1, m) = (s + 1) C(s, m)
            let up = known(w, g, "rowUp", &s, &k, &ns, nk);
            let c = w.lemma("natCases", &[&ma], &[&g[3]]);
            let new = next(&s);
            let goal_ = eq(&t(&new, &next(&k)), &t(&new, &ma));
            let f = w.cases(&c, &goal_, |w, e| {
                let ns1 = w.lemma("natNext", &[&s], &[&ns]);
                let l = edge(w, g, &new, &ns1);
                let l0 = edge(w, g, &s, &ns);
                let back = w.turned(e);
                let l = w.rule_rw("uc", &eq(&t(&new, &u), &one), &back, &l);
                let l0 = w.rule_rw("uc", &eq(&t(&s, &u), &one), &back, &l0);
                divided(w, &k, nk, &t(&new, &next(&k)), &t(&new, &ma), &[&up, i, &l, &l0, e])
            }, |w, h| open(w, h, "kb", &goal_, |w, v| {
                let a = known(w, g, "rowUp", &s, &j, &ns, &v[0]);
                let b = known(w, g, "rowStep", &s, &j, &ns, &v[0]);
                let back = w.turned(&v[1]);
                let (a, b) = (w.rule_rw("uc", &a.says.swap(&next(&j), &u), &back, &a), w.rule_rw("uc", &b.says.swap(&next(&j), &u), &back, &b));
                let c = pascal(w, g, &s, &j, &ns, &v[0]);
                let c = w.rule_rw("uc", &c.says.swap(&next(&j), &u), &back, &c);
                divided(w, &k, nk, &t(&new, &next(&k)), &t(&new, &ma), &[&up, i, &a, &b, &c, &v[1]])
            }))?;
            let e = w.rule_ri(&new, &plus(&ma, &next(&k)));
            Ok(w.rule_rw("uc", &eq(&t(&u, &next(&k)), &t(&u, &ma)), &e, &f))
        })
    });
    // C(m + n, n) n! m! = (m + n)!, where Fa is the factorial
    let fac = |t: &Term| f.apply(t);
    m.lemma("rowFactorial", &format!("(all Ga (all Fa (=> {given} (= (Fa 0) 1) (all ka (=> (Nat ka) (= (Fa (+ ka 1)) (* (+ ka 1) (Fa ka))))) (all ma (all na (=> (Nat ma) (Nat na) (= (* (Ga (+ ma na) na) (Fa na) (Fa ma)) (Fa (+ ma na)))))))))"), |w, g| {
        let goal = |b: &Term| eq(&times(&times(&t(&plus(&ma, b), b), &fac(b)), &fac(&ma)), &fac(&plus(&ma, b)));
        let a = edge(w, g, &ma, &g[5]);
        let same = w.rule_ri(&ma, &plus(&ma, &o));
        let z = by(w, &[&a, &g[3]], &eq(&times(&times(&t(&ma, &o), &fac(&o)), &fac(&ma)), &fac(&ma)))?;
        let z = w.rule_rw("uc", &eq(&times(&times(&t(&u, &o), &fac(&o)), &fac(&ma)), &fac(&u)), &same, &z);
        induct(w, &fun("uc", &goal(&u)), &n, &g[6], &z, |w, nk, i| {
            let s = plus(&ma, &k);
            let ns = w.lemma("natAdd", &[&ma, &k], &[&g[5], nk]);
            let up = known(w, g, "rowUp", &s, &k, &ns, nk);
            let step = |w: &mut Writer, a: &Term, na: &Fact| { let f = w.rule_sp(&g[4], &[a]); w.rule_mp(&f, &[na]) };
            let (a, b) = (step(w, &k, nk), step(w, &s, &ns));
            let f = by(w, &[&up, i, &a, &b], &eq(&times(&times(&t(&next(&s), &next(&k)), &fac(&next(&k))), &fac(&ma)), &fac(&next(&s))))?;
            let e = w.rule_ri(&next(&s), &plus(&ma, &next(&k)));
            Ok(w.rule_rw("uc", &eq(&times(&times(&t(&u, &next(&k)), &fac(&next(&k))), &fac(&ma)), &fac(&u)), &e, &f))
        })
    });

    // ---------- a number and its digits: N = 10 N + d and Q = r Q + d, where m divides 10 - r ----------
    let (big, sum) = (name("Fb"), name("Fc"));
    let (ten, r) = (name("qa"), name("qb"));
    let divides = |x: &Term| div(&ma, x);
    m.lemma("digitSum", &format!("(all Fa (all Fb (all Fc (all qa (all qb (all ma (=> (whole qa) (whole qb) (whole ma) {} (all ka (=> (Nat ka) (whole (Fa ka)))) (= (Fb 0) 0) (= (Fc 0) 0) (all ka (=> (Nat ka) (= (Fb (+ ka 1)) (+ (* qa (Fb ka)) (Fa (+ ka 1)))))) (all ka (=> (Nat ka) (= (Fc (+ ka 1)) (+ (* qb (Fc ka)) (Fa (+ ka 1)))))) (all na (=> (Nat na) (& (whole (Fc na)) {}))))))))))", divides(&minus(&ten, &r)), divides(&minus(&big.apply(&n), &sum.apply(&n)))), |w, g| {
        let goal = |t: &Term| and(&whole(&sum.apply(t)), &divides(&minus(&big.apply(t), &sum.apply(t))));
        let wz = by(w, &[], &whole(&o))?;
        let back = w.turned(&g[6]);
        let a = w.rule_rw("uc", &whole(&u), &back, &wz);
        let b = by(w, &[&g[5], &g[6]], &eq(&minus(&big.apply(&o), &sum.apply(&o)), &times(&ma, &o)))?;
        let b = made(w, &divides(&minus(&big.apply(&o), &sum.apply(&o))), &o, &[&wz, &b])?;
        let z = w.both(&a, &b);
        induct(w, &fun("uc", &goal(&u)), &n, &g[9], &z, |w, nk, i| {
            let new = next(&k);
            let goal = goal(&new);
            let (wq, i) = w.halves(i).ok_or(())?;
            let nk1 = w.lemma("natNext", &[&k], &[nk]);
            let wd = w.rule_sp(&g[4], &[&new]);
            let wd = w.rule_mp(&wd, &[&nk1]);
            let at = |w: &mut Writer, f: &Fact| { let f = w.rule_sp(f, &[&k]); w.rule_mp(&f, &[nk]) };
            let (nb, nq) = (at(w, &g[7]), at(w, &g[8]));
            let wn = by(w, &[&g[1], &wq, &wd], &whole(nq.says.of::<2>("=").ok_or(())?[1]))?;
            let back = w.turned(&nq);
            let wn = w.rule_rw("uc", &whole(&u), &back, &wn);
            open(w, &i, "xa", &goal, |w, h| open(w, &g[3], "xb", &goal, |w, v| {
                // 10 N - r Q = 10 (N - Q) + (10 - r) Q
                let t = plus(&times(&ten, &x), &times(&name("xb"), &sum.apply(&k)));
                let wt = by(w, &[&g[0], &h[0], &v[0], &wq], &whole(&t))?;
                let e = by(w, &[&nb, &nq, &h[1], &v[1]], &eq(&minus(&big.apply(&new), &sum.apply(&new)), &times(&ma, &t)))?;
                let f = made(w, &divides(&minus(&big.apply(&new), &sum.apply(&new))), &t, &[&wt, &e])?;
                Ok(w.both(&wn, &f))
            }))
        })
    });
}
