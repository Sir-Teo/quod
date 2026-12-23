"""Writes mod.rs: reference values computed outside Quod with mpmath (60 digits).
Referee only: python make.py > mod.rs"""
import math
import random
from fractions import Fraction
from mpmath import mp, mpf, matrix, svd_r, eigsy, eig, expm, quad, inf, pi
import mpmath as m

mp.dps = 60
random.seed(5)
f = lambda v: repr(float(v))
arr = lambda v: "[" + ", ".join(v) + "]"
print("//! Made by make.py with mpmath; do not edit.\n#![allow(clippy::all, dead_code)]")


def below(v):
    d = float(v)
    return d if mpf(d) <= v else math.nextafter(d, -math.inf)


n = 8
A = [[random.randint(-9, 9) for _ in range(n)] for _ in range(n)]
S = [[A[i][j] + A[j][i] for j in range(n)] for i in range(n)]
print("pub const A: [[f64; 8]; 8] =", arr(arr(f(x) for x in r) for r in A), ";")
print("pub const S: [[f64; 8]; 8] =", arr(arr(f(x) for x in r) for r in S), ";")
M, MS = matrix(A), matrix(S)
inv = M ** -1
flat = lambda X: arr(f(below(X[i, j])) for i in range(X.rows) for j in range(X.cols))
print("/// Largest float not above the true value, here and in every table below.")
print("pub const A_INV: [f64; 64] =", flat(inv), ";")
print("pub const A_DET: f64 =", f(m.nint(m.det(M))), ";")
print("pub const A_EXPM: [f64; 64] =", flat(expm(M / 4, method="taylor")), "; // exp(A/4)")
print("pub const S_EIG: [f64; 8] =", arr(f(below(x)) for x in sorted(eigsy(MS, eigvals_only=True))), ";")
print("pub const A_SV: [f64; 8] =", arr(f(below(x)) for x in sorted(svd_r(M, compute_uv=False), reverse=True)), ";")
ev = sorted(eig(M, left=False, right=False), key=lambda z: (-abs(z), -z.real, -z.imag))
print("pub const A_EIG: [(f64, f64); 8] =", arr(f"({f(z.real)}, {f(z.imag if abs(z.imag) > 1e-40 else 0)})" for z in ev), ";")
H = matrix(10, 10)
for i in range(10):
    for j in range(10):
        H[i, j] = mpf(float(Fraction(1, i + j + 1)))
print("pub const HILBERT10_EIG: [f64; 10] =", arr(f(below(x)) for x in sorted(eigsy(H, eigvals_only=True))), "; // of the matrix of rounded entries")

fn = dict(exp=m.exp, ln=m.log, sin=m.sin, cos=m.cos, tan=m.tan, asin=m.asin, acos=m.acos, atan=m.atan, sinh=m.sinh, cosh=m.cosh,
          tanh=m.tanh, asinh=m.asinh, acosh=m.acosh, atanh=m.atanh, erf=m.erf, gamma=m.gamma)
pts = dict(exp=[1e-9, 0.3, -7.7, 700.1, -740.0], ln=[1e-310, 0.1, 0.999999, 1.0000001, 7.0, 1e300], sin=[1e-7, 3.141592653589793, 22.0, 1e5, 1e22, 1.7e308],
           cos=[1.5707963267948966, 0.5, 1e6, 6381956970095103.0 * 2.0 ** 797], tan=[1.5707963267948966, 0.7, 11.0], asin=[1e-5, 0.5, 0.9999999999, -0.8], acos=[0.999999, 0.1, -0.99999],
           atan=[1e-6, 0.4, 1.0, 3.0, 1e10], sinh=[1e-6, 0.49, 0.51, -20.0], cosh=[0.01, 3.0, 300.0], tanh=[1e-6, 0.49, 0.51, 19.0], asinh=[1e-6, 0.3, 5.0, -1e200],
           acosh=[1.0000001, 2.0, 1e170], atanh=[1e-6, 0.16, 0.18, 0.9999999], erf=[1e-6, 0.5, 2.0, 5.5], gamma=[1e-3, 0.5, 1.46, 4.2, 30.7, 170.9])
print("/// (function, x, largest float not above the value)")
rows = []
mp.dps = 400
for k, v in pts.items():
    rows += [f'("{k}", {f(x)}, {f(below(fn[k](mpf(x))))})' for x in v]
mp.dps = 60
print(f"pub const POINTS: [(&str, f64, f64); {len(rows)}] =", arr(rows), ";")

Q = [("Exp[-x^2]", 0, 1), ("Sin[x]/(1+x)", 0, 10), ("Sqrt[1-x^2]", 0, 1), ("1/(1+25 x^2)", -1, 1), ("Log[1+x] x", 0, 3), ("Exp[Sin[8 x]]", 0, 3), ("ArcTan[x]/(1+x^3)", 0, 2), ("Cosh[x] Cos[x]", -1, 2), ("Erf[x]^2", 0, 3), ("ArcSin[x/2]", 0, 1), ("Tanh[10 x] x", 0, 1), ("x^(7/2)", 0, 2)]
py = [lambda x: m.exp(-x ** 2), lambda x: m.sin(x) / (1 + x), lambda x: m.sqrt(1 - x ** 2), lambda x: 1 / (1 + 25 * x ** 2), lambda x: m.log(1 + x) * x, lambda x: m.exp(m.sin(8 * x)), lambda x: m.atan(x) / (1 + x ** 3), lambda x: m.cosh(x) * m.cos(x), lambda x: m.erf(x) ** 2, lambda x: m.asin(x / 2), lambda x: m.tanh(10 * x) * x, lambda x: x ** mpf(3.5)]
rows = []
for (s, a, b), g in zip(Q, py):
    v = quad(g, [a + mpf(b - a) * k / 16 for k in range(17)])
    if s == "Sqrt[1-x^2]":
        v = pi / 4
    rows.append(f'("{s}", {f(a)}, {f(b)}, {f(below(v))})')
print(f"pub const INTEGRALS: [(&str, f64, f64, f64); {len(rows)}] =", arr(rows), ";")


def taylor_ode(coef, y, t, t1, h, K=40):
    while t < t1:
        s = min(h, t1 - t)
        c = coef(y, K)
        y = [m.polyval(list(reversed(ci)), s) for ci in c]
        t += s
    return y


def lorenz(y, K):
    x, u, z = [y[0]], [y[1]], [y[2]]
    be = mpf(8) / 3
    for k in range(K):
        xz = m.fsum(x[j] * z[k - j] for j in range(k + 1))
        xy = m.fsum(x[j] * u[k - j] for j in range(k + 1))
        a, b, c = 10 * (u[k] - x[k]), 28 * x[k] - xz - u[k], xy - be * z[k]
        x.append(a / (k + 1)); u.append(b / (k + 1)); z.append(c / (k + 1))
    return x, u, z


rows = []
y, t = [mpf(1)] * 3, mpf(0)
for T in (1, 5, 10, 20):
    y, t = taylor_ode(lorenz, y, t, mpf(T), mpf(1) / 32), mpf(T)
    rows.append(f"({f(T)}, {arr(f(below(v)) for v in y)})")
print("/// Lorenz system (10, 28, 8/3) from (1, 1, 1)")
print(f"pub const LORENZ: [(f64, [f64; 3]); {len(rows)}] =", arr(rows), ";")
