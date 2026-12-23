# Regenerate referee.txt: python3 gen_referee.py > referee.txt (needs sympy and mpmath).
# Referee data from SymPy/mpmath for quod-reals tests. Run with the venv python.
import random, sympy as sp, mpmath as mp
from sympy import mathematica_code as mc
x, y = sp.symbols('x y', real=True)
random.seed(7)
out = []
uni = [
 ("x^2 < 2", x**2 < 2),
 ("x^3 - 3 x + 1 >= 0", x**3 - 3*x + 1 >= 0),
 ("(x - 1)(x - 2)(x - 3) > 0", (x-1)*(x-2)*(x-3) > 0),
 ("x^4 - 10 x^2 + 1 < 0", x**4 - 10*x**2 + 1 < 0),
 ("(x^2 - 1)/(x - 2) >= 0", (x**2-1)/(x-2) >= 0),
 ("1/x > 1", 1/x > 1),
 ("x^5 - 4 x^3 + x - 1 <= 0", x**5 - 4*x**3 + x - 1 <= 0),
 ("(x^2 + 1)/(x^2 - 4) < 1", (x**2+1)/(x**2-4) < 1),
 ("x^6 - 2 > 0", x**6 - 2 > 0),
 ("(2 x - 1)^2 (x + 3) >= 0", (2*x-1)**2*(x+3) >= 0),
 ("x^3 + x^2 - 2 x != 0", sp.Ne(x**3 + x**2 - 2*x, 0)),
 ("x^4 - 5 x^2 + 4 == 0", sp.Eq(x**4 - 5*x**2 + 4, 0)),
 ("7 x^3 - 3 x^2 - 5 x + 2 > 0", 7*x**3 - 3*x**2 - 5*x + 2 > 0),
 ("x^2 + x + 1 < 0", x**2 + x + 1 < 0),
 ("(x - 1/3)^3 < 1/27", (x - sp.Rational(1,3))**3 < sp.Rational(1,27)),
]
for s, rel in uni:
    S = sp.solveset(rel, x, sp.S.Reals)
    pts = set()
    for _ in range(60):
        pts.add(sp.Rational(random.randint(-4000, 4000), random.choice([1, 7, 100, 997])))
    # exact boundary points: every real root of the polynomials involved
    num, den = sp.fraction(sp.together(rel.lhs - rel.rhs))
    for poly in (num, den):
        for r in sp.Poly(poly, x).real_roots() if sp.Poly(poly, x).degree() > 0 else []:
            if sp.degree(sp.minimal_polynomial(r, x)) <= 2:
                pts.add(sp.nsimplify(sp.radsimp(r.evalf(60)) if False else sp.simplify(r)))
    for p in sorted(pts, key=lambda t: float(t)):
        inside = S.contains(p)
        inside = bool(sp.simplify(inside)) if not isinstance(inside, bool) else inside
        out.append(f"U|{s}|{mc(p)}|{int(inside)}")
# minimum values to 30 digits (SymPy finds critical points exactly)
mins = [
 ("x^4 - 3 x^2 + x", x**4 - 3*x**2 + x),
 ("(x^2 + 1)/(x^2 + x + 1)", (x**2+1)/(x**2+x+1)),
 ("x^6 - 5 x^4 + 2 x + 3", x**6 - 5*x**4 + 2*x + 3),
 ("x^2 - 4 x + 1", x**2 - 4*x + 1),
]
for s, f in mins:
    crit = [r for r in sp.Poly(sp.numer(sp.together(sp.diff(f, x))), x).real_roots()]
    m = min(sp.N(f.subs(x, r), 50) for r in crit)
    out.append(f"M|{s}|{sp.N(m, 40)}")
# constrained 2-variable minima from Lagrange systems solved by SymPy
lam = sp.symbols('lam')
cons = [("x + 2 y", "x^2 + y^2 == 1", x + 2*y, x**2 + y**2 - 1),
        ("x y", "x^2 + 4 y^2 == 4", x*y, x**2 + 4*y**2 - 4),
        ("x^2 + y^2", "x y == 2", x**2 + y**2, x*y - 2),
        ("x^2 - y", "x^2 + y^2 == 1", x**2 - y, x**2 + y**2 - 1)]
for s, c, f, g in cons:
    L = [sp.diff(f, v) - lam*sp.diff(g, v) for v in (x, y)] + [g]
    sols = sp.solve(L, [x, y, lam], dict=True)
    vals = [sp.N(f.subs(d), 40) for d in sols if all(sp.im(sp.N(d[v])) == 0 for v in (x, y))]
    out.append(f"N|{s}|{c}|{min(vals)}")
# Pell fundamental solutions
from sympy.solvers.diophantine.diophantine import diop_DN
for D in [2, 3, 5, 7, 13, 29, 61, 109, 991]:
    a, b = diop_DN(D, 1)[0]
    out.append(f"P|{D}|{a}|{b}")
# integer solution counts by brute force
ints = [("x^2 + y^2 == 25", lambda a, b: a*a + b*b == 25),
        ("x^2 + y^2 < 50 && x > y", lambda a, b: a*a + b*b < 50 and a > b),
        ("x^2 + 3 y^2 <= 100 && x + y > 2", lambda a, b: a*a + 3*b*b <= 100 and a + b > 2),
        ("x^3 + y^3 == 9 && x^2 + y^2 < 30", lambda a, b: a**3 + b**3 == 9 and a*a + b*b < 30),
        ("x y == 12 && x + y < 10 && x^2 + y^2 < 200", lambda a, b: a*b == 12 and a + b < 10 and a*a+b*b < 200)]
for s, f in ints:
    c = sum(1 for a in range(-60, 61) for b in range(-60, 61) if f(a, b))
    out.append(f"I|{s}|{c}")
# complex roots to 30 digits
mp.mp.dps = 50
for cs in [[1, 0, 0, 0, 1], [1, 0, 0, 0, -1, 1], [1, 2, 3, 4, 5], [2, 0, -3, 1, 7, 0, 1]]:
    rs = mp.polyroots(cs, maxsteps=200, extraprec=200)
    out.append("C|" + ",".join(map(str, cs)) + "|" + ";".join(f"{mp.nstr(r.real, 30)},{mp.nstr(r.imag, 30)}" for r in rs))
print("\n".join(out))
