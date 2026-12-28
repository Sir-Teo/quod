#!/usr/bin/env python3
"""Questions for the packages that rest on quod-sums, quod-reals and quod-numeric, with the answers of mpmath, or of direct
summation and integration, which share nothing with the methods that are tested.

    python scripts/mpmath-cases.py > crates/quod-bridge/tests/packages.tsv

Each line: question, answer as numbers, how near it has to be."""
import cmath
import random

import mpmath as m

m.mp.dps = 30
R = random.Random(6)
out = []


def w(v):
    if isinstance(v, (list, tuple)):
        return "{" + ",".join(map(w, v)) + "}"
    v = m.mpmathify(v)
    if isinstance(v, m.mpc):
        return w(v.real) + "+(" + w(v.imag) + ") I"
    return m.nstr(v, 20, min_fixed=-m.inf, max_fixed=m.inf)


def case(q, v, near=1e-9):
    out.append(f"{q}\t{w(v)}\t{near:g}")


def number(s):
    p, _, q = s.partition("/")
    return m.mpf(p) / int(q or 1)


# Integrals to infinity with parameters: worked out in letters, and compared for numbers.
inf = m.inf
family = [
    ("Exp[-a x]", lambda x, a, b: m.exp(-a * x)),
    ("x^3 Exp[-a x]", lambda x, a, b: x**3 * m.exp(-a * x)),
    ("Exp[-a x] Sin[b x]", lambda x, a, b: m.exp(-a * x) * m.sin(b * x)),
    ("Exp[-a x] Cos[b x]", lambda x, a, b: m.exp(-a * x) * m.cos(b * x)),
    ("x Exp[-a x] Cos[b x]", lambda x, a, b: x * m.exp(-a * x) * m.cos(b * x)),
    ("Exp[-a x^2]", lambda x, a, b: m.exp(-a * x * x)),
    ("x^2 Exp[-a x^2]", lambda x, a, b: x**2 * m.exp(-a * x * x)),
    ("1/(x^2+a^2)", lambda x, a, b: 1 / (x * x + a * a)),
    ("1/(x^2+a^2)^2", lambda x, a, b: 1 / (x * x + a * a) ** 2),
    ("Exp[-a x]-Exp[-b x]", lambda x, a, b: m.exp(-a * x) - m.exp(-b * x)),
]
for t, f in family:
    for a, b in [("2", "3"), ("1/3", "5/2")]:
        x, y = number(a), number(b)
        case(f"Assuming[a>0&&b>0,Integrate[{t},{{x,0,Infinity}}]]/.{{a->{a},b->{b}}}", m.quad(lambda s: f(s, x, y), [0, 1, 3, 10, 30, 100, 300, inf]))
for t, f in [("Exp[-a x^2+b x]", lambda x, a, b: m.exp(-a * x * x + b * x)), ("Exp[-a x^2] Cos[b x]", lambda x, a, b: m.exp(-a * x * x) * m.cos(b * x)), ("x Exp[-a (x-b)^2]", lambda x, a, b: x * m.exp(-a * (x - b) ** 2))]:
    case(f"Assuming[a>0,Integrate[{t},{{x,-Infinity,Infinity}}]]/.{{a->2,b->3}}", m.quad(lambda s: f(s, 2, 3), [-inf, -10, -3, 0, 1, 3, 10, inf]))
# The normal distribution with letters, as people derive its moments.
for t, f in [("Exp[-(x-b)^2/(2 a^2)]/(a Sqrt[2 Pi])", lambda x: m.mpf(1)), ("Exp[c x] Exp[-(x-b)^2/(2 a^2)]/(a Sqrt[2 Pi])", lambda x: m.exp(-2 * x / 3)), ("x^3 Exp[c x-(x-b)^2/(2 a^2)]/(a Sqrt[2 Pi])", lambda x: x**3 * m.exp(-2 * x / 3))]:
    g = lambda x: f(x) * m.exp(-(x - m.mpf(1) / 2) ** 2 / (2 * m.mpf(9) / 4)) / (m.mpf(3) / 2 * m.sqrt(2 * m.pi))
    case(f"Integrate[{t},{{x,-Infinity,Infinity}},Assumptions->a>0]/.{{a->3/2,b->1/2,c->-2/3}}", m.quad(g, [-inf, -10, -3, 0, 1, 3, 10, inf]))
# Distributions: the chance up to a point, the average and the variance are integrals of the density as it is defined.
laws = [
    ("LogNormalDistribution[1/2,3/4]", lambda x: m.exp(-(m.log(x) - 0.5) ** 2 / (2 * 0.5625)) / (x * 0.75 * m.sqrt(2 * m.pi)), 0, 2),
    ("WeibullDistribution[3/2,2]", lambda x: 0.75 * m.sqrt(x / 2) * m.exp(-((x / 2) ** 1.5)), 0, 3),
    ("FRatioDistribution[3,8]", lambda x: m.mpf(3) ** 1.5 * m.mpf(8) ** 4 * m.sqrt(x) / (8 + 3 * x) ** 5.5 / m.beta(1.5, 4), 0, 2),
    ("LaplaceDistribution[1,2]", lambda x: m.exp(-abs(x - 1) / 2) / 4, -inf, 0),
    ("LogisticDistribution[1,1/2]", lambda x: 2 * m.exp(-2 * (x - 1)) / (1 + m.exp(-2 * (x - 1))) ** 2, -inf, 2),
    ("RayleighDistribution[2]", lambda x: x / 4 * m.exp(-x * x / 8), 0, 3),
    ("ParetoDistribution[2,5]", lambda x: 5 * m.mpf(2) ** 5 / x**6, 2, 3),
]
for t, f, lo, x in laws:
    whole = [lo, -20, -5, 1, 3, 10, 40, 200, inf] if lo == -inf else [lo, lo + m.mpf(1) / 100, lo + 1, lo + 3, 10, 40, 200, 2000, inf]
    mean = m.quad(lambda s: s * f(s), whole)
    case(f"{{CDF[{t},{x}],Mean[{t}],Variance[{t}]}}", (m.quad(f, [p for p in whole if p < x] + [x]), mean, m.quad(lambda s: (s - mean) ** 2 * f(s), whole)))
    case(f"Quantile[{t},CDF[{t},{x}.]]", x)
case("CDF[CauchyDistribution[1,2],4]", m.quad(lambda s: 1 / (2 * m.pi * (1 + ((s - 1) / 2) ** 2)), [-inf, -10, 1, 4]))
chance = [m.binomial(k + 3, 3) * m.mpf(1) / 81 * (m.mpf(2) / 3) ** k for k in range(400)]
case("{CDF[NegativeBinomialDistribution[4,1/3],6],Mean[NegativeBinomialDistribution[4,1/3]],Variance[NegativeBinomialDistribution[4,1/3]]}", (sum(chance[:7]), sum(k * p for k, p in enumerate(chance)), sum((k - 8) ** 2 * p for k, p in enumerate(chance))))
# Transforms at a point, from their definition.
for t, f in [("t^2 Exp[-t]", lambda t: t**2 * m.exp(-t)), ("Sin[2t]", None), ("Cosh[t/2]", None), ("t Cos[t]", None), ("1+t+t^3", lambda t: 1 + t + t**3), ("Exp[-2t]Sin[3t]", lambda t: m.exp(-2 * t) * m.sin(3 * t))]:
    g = f or {"Sin[2t]": lambda t: m.sin(2 * t), "Cosh[t/2]": lambda t: m.cosh(t / 2), "t Cos[t]": lambda t: t * m.cos(t)}[t]
    case(f"LaplaceTransform[{t},t,s]/.s->3/2", m.quad(lambda x: g(x) * m.exp(-1.5 * x), list(range(0, 60, 2)) + [inf]))
for t, f in [("1/(s^2+4)", lambda s: 1 / (s * s + 4)), ("(s+1)/(s^2+2s+5)", lambda s: (s + 1) / (s * s + 2 * s + 5)), ("1/(s-1)^3", lambda s: 1 / (s - 1) ** 3), ("1/(s(s+1)(s+2))", lambda s: 1 / (s * (s + 1) * (s + 2)))]:
    case(f"InverseLaplaceTransform[{t},s,t]/.t->5/4", m.invertlaplace(f, 1.25, method="talbot"))
for t, f in [("Exp[-t^2]", lambda t: m.exp(-t * t)), ("Exp[-Abs[t]]", lambda t: m.exp(-abs(t))), ("t Exp[-t^2/2]", lambda t: t * m.exp(-t * t / 2)), ("1/(1+t^2)", None)]:
    w0 = m.mpf(3) / 2
    v = m.sqrt(m.pi / 2) * m.exp(-w0) if f is None else m.quad(lambda t: f(t) * m.expj(w0 * t), [-inf, -20, -10, -4, 0, 4, 10, 20, inf]) / m.sqrt(2 * m.pi)
    case(f"FourierTransform[{t},t,w]/.w->3/2", v)
for t, f in [("2^n", lambda n: m.mpf(2) ** n), ("n^2", lambda n: n * n), ("n 3^n", lambda n: n * m.mpf(3) ** n), ("1/n!", lambda n: 1 / m.factorial(n)), ("Cos[n]", lambda n: m.cos(n))]:
    case(f"ZTransform[{t},n,z]/.z->7", m.nsum(lambda n: f(n) / m.mpf(7) ** n, [0, inf]))
    case(f"GeneratingFunction[{t},n,x]/.x->1/7", m.nsum(lambda n: f(n) / m.mpf(7) ** n, [0, inf]))
# Recurrences, step by step.
for eq, start, step, at in [
    ("a[n+2]==a[n+1]+a[n],a[0]==0,a[1]==1", [0, 1], lambda n, v: v[-1] + v[-2], 20),
    ("a[n+2]==5a[n+1]-6a[n],a[0]==1,a[1]==4", [1, 4], lambda n, v: 5 * v[-1] - 6 * v[-2], 12),
    ("a[n+1]==3a[n]+n,a[0]==2", [2], lambda n, v: 3 * v[-1] + n - 1, 10),
    ("a[n+1]==(n+1)a[n],a[0]==1", [1], lambda n, v: n * v[-1], 9),
    ("a[n+2]==4a[n+1]-4a[n],a[0]==1,a[1]==0", [1, 0], lambda n, v: 4 * v[-1] - 4 * v[-2], 11),
]:
    v = list(map(m.mpf, start))
    while len(v) <= at:
        v.append(step(len(v), v))
    case(f"RSolveValue[{{{eq}}},a[n],n]/.n->{at}", v[at])
# The least value: calculus done by hand and checked on a grid here.
for f, g, lo, hi in [("x^4-3x^2+x", lambda x: x**4 - 3 * x**2 + x, -2, 2), ("x^2 (x-1)(x-3)", lambda x: x**2 * (x - 1) * (x - 3), -1, 4), ("(x^2-1)^2+x/5", lambda x: (x * x - 1) ** 2 + x / 5, -2, 2)]:
    best = min((g(lo + (hi - lo) * m.mpf(k) / 2000), lo + (hi - lo) * m.mpf(k) / 2000) for k in range(2001))[1]
    x = m.findroot(lambda x: m.diff(g, x), best)
    case(f"MinValue[{f},x]", g(x))
    case(f"{{FindMinimum[{f},{{x,{w(m.nint(best * 10) / 10)}}}][[1]],NMinimize[{f},x][[1]]}}", [g(x), g(x)], 1e-7)
case("MaxValue[{x y,x^2+y^2==1},{x,y}]", 0.5)
case("MinValue[{x+y,x^2+4y^2<=4},{x,y}]", -m.sqrt(5))
case("LinearProgramming[{1,1},{{1,2},{3,1}},{4,6}].{1,1}", m.mpf(14) / 5)
case("First[NMinimize[Sum[(x[i]-i)^2,{i,4}]+x[1]x[2],Table[x[i],{i,4}]]]", 1)
# Numbers from integrals, with a bound on the error.
for t, f, a, b in [("Sin[x^2]", lambda x: m.sin(x * x), 0, 3), ("Exp[-x^2]/(1+x^4)", lambda x: m.exp(-x * x) / (1 + x**4), -1, 2), ("Sqrt[x]Log[1+x]", lambda x: m.sqrt(x) * m.log(1 + x), 0, 1), ("x^x", lambda x: x**x if x else m.mpf(1), "1/10", 1)]:
    lo = m.mpf(1) / 10 if a == "1/10" else a
    case(f"NIntegrate[{t},{{x,{a},{b}}}]", m.quad(f, m.linspace(lo, b, 9)), 1e-8)
case("NIntegrate[Exp[-x]Sqrt[x],{x,0,Infinity}]", m.gamma(1.5), 1e-7)
# Differential equations.
for eq, f, y0, at in [("y'[x]==y[x]^2-x,y[0]==0", lambda x, y: y * y - x, 0, 1), ("y'[x]==Sin[x y[x]]+1,y[0]==1", lambda x, y: m.sin(x * y) + 1, 1, 2)]:
    case(f"y[{at}]/.NDSolve[{{{eq}}},y,{{x,0,{at}}}][[1]]", m.odefun(f, 0, y0)(at), 1e-7)
f = m.odefun(lambda x, y: [y[1], (1 - y[0] ** 2) * y[1] - y[0]], 0, [2, 0])
case("y[3]/.NDSolve[{y''[x]==(1-y[x]^2) y'[x]-y[x],y[0]==2,y'[0]==0},y,{x,0,3}][[1]]", f(3)[0], 1e-7)
# Matrices.
for n in [2, 3, 4]:
    a = m.matrix(n, n)
    for i in range(n):
        for j in range(n):
            a[i, j] = R.randint(-9, 9) / m.mpf(2)
    q = "{" + ",".join("{" + ",".join(w(a[i, j]) if "." in w(a[i, j]) else w(a[i, j]) + "." for j in range(n)) + "}" for i in range(n)) + "}"
    rows = lambda a: [[a[i, j] for j in range(a.cols)] for i in range(a.rows)]
    case(f"MatrixExp[{q}/4]", rows(m.expm(a / 4)), 1e-8)
    s = m.svd_r(a, compute_uv=False)
    case(f"SingularValueList[{q}]", sorted(s, reverse=True))
    case(f"PseudoInverse[{q}]", rows(a**-1), 1e-7)
    case(f"Total[Eigenvalues[{q}]]", sum(a[i, i] for i in range(n)))
    case(f"Sort[Abs[Eigenvalues[{q}]]]", sorted(abs(e) for e in m.eig(a)[0]))
    for name, back in [("QRDecomposition", "Transpose[r[[1]]].r[[2]]"), ("SingularValueDecomposition", "r[[1]].r[[2]].Transpose[r[[3]]]")]:
        case(f"Module[{{r={name}[{q}]}},{back}]", rows(a))
    b = a.T * a + m.eye(n)
    qb = "{" + ",".join("{" + ",".join(w(b[i, j]) + ("" if "." in w(b[i, j]) else ".") for j in range(n)) + "}" for i in range(n)) + "}"
    case(f"CholeskyDecomposition[{qb}]", rows(m.cholesky(b).T))
xs = [0, 1, 2, 3, 4, 5]
ys = [1, 3, 2, 5, 7, 8]
a = m.matrix([[1, x, x * x] for x in xs])
c, _ = m.qr_solve(a, m.matrix(ys))
case(f"Fit[{w([list(p) for p in zip(xs, ys)])},{{1,x,x^2}},x]/.x->7/2", c[0] + c[1] * 3.5 + c[2] * 12.25)
case(f"LeastSquares[{w([[1, x, x * x] for x in xs])},{w(ys)}]", [c[0], c[1], c[2]])
g = lambda x: 2 * m.exp(-0.7 * x) + 1
case(f"c/.FindFit[{w([[x, g(m.mpf(x))] for x in xs])},a Exp[-b x]+c,{{{{a,1}},{{b,1}},{{c,0}}}},x]", 1, 1e-6)
for v in [[1, 2, 3, 4], [1, 0, -2, 5, 3], [2.5, -1, 4, 0.5, 1, 7]]:
    n = len(v)
    f = [sum(v[r] * m.expj(2 * m.pi * r * s / n) for r in range(n)) / m.sqrt(n) for s in range(n)]
    case(f"Fourier[{w([m.mpf(x) for x in v])}]", f)
    case(f"InverseFourier[Fourier[{w([m.mpf(x) for x in v])}]]", v)
case("Interpolation[{{0,1},{1,3},{2,2},{3,5}}][3/2]", m.polyval(m.matrix(m.lu_solve(m.matrix([[x**k for k in (3, 2, 1, 0)] for x in range(4)]), m.matrix([1, 3, 2, 5]))), 1.5))
case("{x,y}/.FindRoot[{x^2+y^2==4,x y==1},{{x,2},{y,1/2}}]", [(m.sqrt(6) + m.sqrt(2)) / 2, (m.sqrt(6) - m.sqrt(2)) / 2])
case("D[x^2 y+Sin[x y],{{x,y}}]/.{x->1,y->2}", [4 + 2 * m.cos(2), 1 + m.cos(2)])
case("Derivative[1,1][Function[{x,y},x^3 y^2]][2,3]", 72)
print("# Made by scripts/mpmath-cases.py")
print("\n".join(out))
