#!/usr/bin/env python3
"""Cases for the kernel with the answers of SymPy, mpmath and Python's own statistics module.

    python scripts/sympy-cases.py > crates/quod-kernel/tests/semantics/sympy.tsv

Numbered in the order in which they come, so that an old case keeps its name when new ones follow."""
import random
import statistics
from fractions import Fraction

import mpmath
import sympy as sp
from sympy.functions.combinatorial.numbers import stirling
from sympy.ntheory.continued_fraction import continued_fraction
from sympy.ntheory.modular import crt

R = random.Random(6)
x, a, b = sp.symbols("x a b")
out = []


def w(e):
    """An answer in the Wolfram Language."""
    if isinstance(e, (list, tuple)):
        return "{" + ",".join(map(w, e)) + "}"
    if isinstance(e, bool):
        return str(e)
    if isinstance(e, Fraction):
        return w(sp.Rational(e.numerator, e.denominator))
    return sp.mathematica_code(sp.sympify(e))


def case(q, v):
    out.append((q, v if isinstance(v, str) else w(v)))


for n in [0, 1, 2, 3, 4, 7, 12, 20, 34, 50]:
    case(f"BernoulliB[{n}]", sp.Rational(-1, 2) if n == 1 else sp.bernoulli(n))
    case(f"EulerE[{n}]", sp.euler(n))
    case(f"BellB[{n}]", sp.bell(n))
    case(f"CatalanNumber[{n}]", sp.catalan(n))
    case(f"HarmonicNumber[{n}]", sp.harmonic(n))
    case(f"HarmonicNumber[{n},3]", sp.harmonic(n, 3))
    case(f"PartitionsP[{n}]", sp.partition(n))
    case(f"LucasL[{n}]", sp.lucas(n))
    case(f"Subfactorial[{n}]", sp.subfactorial(n))
for n in range(7):
    case(f"BernoulliB[{n},x]", sp.expand(sp.bernoulli(n, x)))
    case(f"EulerE[{n},x]", sp.expand(sp.euler(n, x)))
    case(f"BellB[{n},x]", sp.expand(sp.bell(n, x)))
    case(f"LegendreP[{n},x]", sp.expand(sp.legendre(n, x)))
    case(f"ChebyshevT[{n},x]", sp.expand(sp.chebyshevt(n, x)))
    case(f"ChebyshevU[{n},x]", sp.expand(sp.chebyshevu(n, x)))
    case(f"HermiteH[{n},x]", sp.expand(sp.hermite(n, x)))
    case(f"LaguerreL[{n},x]", sp.expand(sp.laguerre(n, x)))
for n in range(5):
    case(f"Expand[LaguerreL[{n},a,x]]", sp.expand(sp.expand_func(sp.assoc_laguerre(n, a, x))))
    case(f"Expand[GegenbauerC[{n},a,x]]", sp.expand(sp.expand_func(sp.gegenbauer(n, a, x))) if n else 1)
    case(f"JacobiP[{n},1/2,2,x]", sp.expand(sp.jacobi(n, sp.Rational(1, 2), 2, x)))
    case(f"JacobiP[{n},-1/3,1,2/5]", sp.jacobi(n, sp.Rational(-1, 3), 1, sp.Rational(2, 5)))
for _ in range(30):
    n = R.randint(0, 25)
    k = R.randint(0, n)
    case(f"StirlingS1[{n},{k}]", stirling(n, k, kind=1, signed=True))
    case(f"StirlingS2[{n},{k}]", stirling(n, k))
for _ in range(25):
    p, q = R.randint(-400, 400), R.randint(1, 90)
    case(f"ContinuedFraction[{p}/{q}]", continued_fraction(sp.Rational(p, q)))
    case(f"FromContinuedFraction[ContinuedFraction[{p}/{q}]]", sp.Rational(p, q))
for d in [2, 3, 7, 13, 19, 31, 61, 94, 139]:
    case(f"ContinuedFraction[Sqrt[{d}]]", continued_fraction(sp.sqrt(d)))
for p, q, d in [(1, 2, 5), (3, 7, 11), (-2, 3, 6), (5, 4, 17), (0, 5, 8)]:
    e = (p + sp.sqrt(d)) / q
    case(f"ContinuedFraction[({p}+Sqrt[{d}])/{q}]", continued_fraction(e))
    case(f"FromContinuedFraction[ContinuedFraction[({p}+Sqrt[{d}])/{q}]]", sp.expand(e))
mpmath.mp.dps = 60
for name, v in [("Pi", mpmath.pi), ("E", mpmath.e), ("EulerGamma", mpmath.euler), ("Log[2]", mpmath.log(2)), ("Sin[1]", mpmath.sin(1))]:
    r, t = +v, []
    for _ in range(12):
        t.append(int(mpmath.floor(r)))
        r = 1 / (r - t[-1])
    case(f"ContinuedFraction[{name},12]", t)
    s = mpmath.nstr(+v, 45, strip_zeros=False).replace(".", "").lstrip("0")
    case(f"RealDigits[{name},10,30]", "{" + w([int(c) for c in s[:30]]) + "," + ("1" if v >= 1 else "0") + "}")
for _ in range(15):
    m = R.sample([4, 5, 7, 9, 11, 13, 17], 3)
    r = [R.randint(0, 30) for _ in m]
    case(f"ChineseRemainder[{w(r)},{w(m)}]", int(crt(m, [r % m for r, m in zip(r, m)])[0]))
    p, q = R.randint(1, 10**9), R.randint(1, 10**9)
    case(f"Module[{{r=ExtendedGCD[{p},{q}]}},{{r[[1]],r[[2]].{{{p},{q}}}}}]", [sp.gcd(p, q)] * 2)
for _ in range(25):
    p, q, k = R.randint(-(2**70), 2**70), R.randint(-(2**40), 2**40), R.randint(0, 50)
    case(f"BitAnd[{p},{q}]", p & q)
    case(f"BitOr[{p},{q}]", p | q)
    case(f"BitXor[{p},{q}]", p ^ q)
    case(f"BitShiftLeft[{q},{k}]", q << k)
    case(f"BitNot[{p}]", ~p)
    case(f"BitLength[{abs(p)}]", p.bit_length())
for _ in range(20):
    l = [Fraction(R.randint(-30, 30), R.randint(1, 3)) for _ in range(R.randint(4, 9))]
    m = [Fraction(R.randint(-30, 30)) for _ in l]
    n = len(l)
    f, g = sum(l) / n, sum(m) / n
    c = sum((p - f) * (q - g) for p, q in zip(l, m)) / (n - 1)
    case(f"Covariance[{w(l)},{w(m)}]", c)
    s = sorted(l)
    for p, q in [(1, 4), (1, 2), (2, 3)]:
        case(f"Quantile[{w(l)},{p}/{q}]", s[-(-n * p // q) - 1])
    # Python's "exclusive" quantiles go by a = 0, b = 1, c = 0, d = 1.
    if n >= 4:
        case(f"Quantile[{w(l)},{{1/4,1/2,3/4}},{{{{0,1}},{{0,1}}}}]", statistics.quantiles(l, n=4))
        case(f"Quantile[{w(l)},{{1/4,1/2,3/4}},{{{{1,-1}},{{0,1}}}}]", statistics.quantiles(l, n=4, method="inclusive"))
    case(f"CentralMoment[{w(l)},3]", sum((p - f) ** 3 for p in l) / n)
    case(f"HarmonicMean[{w([abs(p) + 1 for p in l])}]", statistics.harmonic_mean([abs(p) + 1 for p in l]))
for _ in range(15):
    l, k = [R.randint(-9, 9) for _ in range(R.randint(4, 8))], [R.randint(-9, 9) for _ in range(R.randint(1, 4))]
    p = sp.Poly(l[::-1], x) * sp.Poly(k[::-1], x) if any(l) and any(k) else sp.Poly(0, x)
    c = p.all_coeffs()[::-1]
    c += [0] * (len(l) + len(k) - 1 - len(c))
    case(f"ListConvolve[{w(k)},{w(l)},{{1,-1}},0]", c)
    case(f"ListConvolve[{w(k)},{w(l)}]", c[len(k) - 1 : len(l)])
    case(f"ListCorrelate[{w(k[::-1])},{w(l)}]", c[len(k) - 1 : len(l)])
P, Q, S = sp.symbols("p q s")
for _ in range(25):

    def tree(d):
        if d == 0 or R.random() < 0.15:
            v = R.choice([P, Q, S])
            return v, str(v)
        h = R.choice(["And", "Or", "Not", "Xor", "Implies", "Nand", "Nor", "Equivalent"])
        t = [tree(d - 1) for _ in range(1 if h == "Not" else 2)]
        return getattr(sp, h)(*[u[0] for u in t]), f"{h}[{','.join(u[1] for u in t)}]"

    e, t = tree(3)
    v = [bool(sp.sympify(e).subs({P: i, Q: j, S: k})) for i in (True, False) for j in (True, False) for k in (True, False)]
    case(f"BooleanTable[{t},{{p,q,s}}]", "{" + ",".join(map(str, v)) + "}")
    case(f"TautologyQ[{t},{{p,q,s}}]", str(all(v)))
for n in [0, 1, 5, 9, 12]:
    v = sorted(([p for p, m in sorted(p.items(), reverse=True) for _ in range(m)] for p in sp.utilities.iterables.partitions(n)), reverse=True)
    case(f"IntegerPartitions[{n}]", v if n else [[]])
    case(f"IntegerPartitions[{n},{{3}}]", [p for p in v if len(p) == 3])

# Roots and names in statistics: the formula written out.
A, B, C = sp.symbols("a b c", real=True)
for l in [[A, B], [A, B, C], [1, sp.pi], [sp.sqrt(2), sp.pi, 1], [A, 1, 2]]:
    m = sum(l) / sp.Integer(len(l))
    v = sum((x - m) ** 2 for x in l) / (len(l) - 1)
    q = "{" + ",".join(sp.mathematica_code(x) for x in l) + "}"
    case(f"Expand[Variance[{q}]]", sp.mathematica_code(sp.expand(v)))
    case(f"Expand[StandardDeviation[{q}]^2]", sp.mathematica_code(sp.expand(v)))
    u = [sp.Integer(k * k) for k in range(len(l))]
    c = sum((x - m) * (y - sum(u) / len(u)) for x, y in zip(l, u)) / (len(l) - 1)
    case(f"Expand[Covariance[{q},{w(u)}]]", sp.mathematica_code(sp.expand(c)))

print("# Functions with the answers of SymPy, mpmath and Python: scripts/sympy-cases.py")
for k, (q, v) in enumerate(out):
    print(f"sympy{k}\t\t{v}\t{q}")
