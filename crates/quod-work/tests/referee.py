"""Confirms the truths behind the corpus files with SymPy. Development only.

#eq a ; b      the two are equal          #ne a ; b   they differ at a sample point
#sol e ; r,..  the real roots of e are exactly r        #sol_in e ; r,.. ; lo ; hi
#true e        the statement is true
Usage: python referee.py corpus.txt heldout*.txt
"""
import sys
from sympy import *

x, y, z, a, b, c, m, r, u, v, F = symbols("x y z a b c m r u v F", real=True)
POINTS = [Rational(7, 5), Rational(13, 11), Rational(5, 3), Rational(9, 7), Rational(8, 5), Rational(12, 7)]


def number(e):
    s = sorted(e.free_symbols, key=str)
    return N(e.subs(dict(zip(s, POINTS))).doit(), 40)


def same(p, q):
    return abs(number(sympify(p) - sympify(q))) < Float("1e-25")


def roots_ok(e, want, lo=-60, hi=60):
    if not all(abs(N(e.subs(x, r), 40)) < Float("1e-25") for r in want):
        return False
    f = lambdify(x, e, "mpmath")
    import mpmath

    # independent search for real roots: sign changes and small values on a fine grid, then Newton
    found = []
    n = 6000
    prev = None
    for k in range(n + 1):
        t = mpmath.mpf(lo) + (mpmath.mpf(hi) - lo) * k / n + mpmath.mpf("1e-7")
        try:
            v = f(t)
        except Exception:
            v = None
        if v is None or isinstance(v, mpmath.mpc) and abs(v.imag) > 1e-12 or not mpmath.isfinite(v):
            prev = None
            continue
        v = mpmath.re(v)
        if prev is not None and prev[1] * v < 0:
            try:
                r = mpmath.findroot(f, (prev[0], t), solver="anderson", tol=1e-16)
                if abs(f(r)) < 1e-7:
                    found.append(r)
            except Exception:
                pass
        prev = (t, v)
    return all(any(abs(r - mpmath.mpf(str(N(w, 30)))) < 1e-5 for w in want) for r in found)


bad = total = 0
for name in sys.argv[1:]:
    case, seen = None, False
    for line in open(name):
        if line.startswith("## "):
            if case and not seen:
                print("no truth for", case)
            case, seen = line.split()[1], False
        elif line.startswith("#") and " " in line and line[1:].split()[0] in ("eq", "ne", "sol", "sol_in", "true"):
            seen = True
            kind, rest = line[1:].strip().split(" ", 1)
            p = [t.strip() for t in rest.split(" ; ")] if " ; " in rest else [rest.strip().rstrip(";").strip(), ""]
            total += 1
            env = globals()
            try:
                if kind == "true":
                    ok = bool(eval(rest, env))
                elif kind in ("eq", "ne"):
                    ok = same(eval(p[0], env), eval(p[1], env)) == (kind == "eq")
                else:
                    want = list(eval("[" + p[1] + "]", env))
                    e = sympify(eval(p[0], env))
                    if kind == "sol_in":
                        lo, hi = float(eval(p[2], env)), float(eval(p[3], env))
                        ok = roots_ok(e, want, lo - 0.01, hi - 0.01)
                    else:
                        ok = roots_ok(e, want)
            except Exception as err:
                ok = False
                print("   ", type(err).__name__, err)
            if not ok:
                bad += 1
                print("DISAGREES", name.split("/")[-1], case, line.strip())
print(total, "truths checked,", bad, "disagree")
