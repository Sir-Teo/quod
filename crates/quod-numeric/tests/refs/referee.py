"""Independent referee: random questions, every rigorous claim checked with mpmath/SciPy.
usage: python referee.py <referee binary> [seed] [size]"""
import math
import random
import subprocess
import sys

import mpmath as m
import numpy as np
from mpmath import mp, mpf

exe, seed, size = sys.argv[1], int(sys.argv[2] if len(sys.argv) > 2 else 1), int(sys.argv[3] if len(sys.argv) > 3 else 60)
R = random.Random(seed)
mp.dps = 40
bad = []
stats = {}


def ask(lines):
    r = subprocess.run([exe], input="\n".join(lines) + "\n", capture_output=True, text=True, timeout=100)
    out = r.stdout.splitlines()
    if len(out) != len(lines):
        print("CRASH after", len(out), lines[len(out)], r.stderr[-500:])
        sys.exit(1)
    return [tuple(x.split(" | ", 1)) for x in out]


def note(k, ok, what=""):
    s = stats.setdefault(k, [0, 0])
    s[0] += 1
    if not ok:
        s[1] += 1
        bad.append(f"{k}: {what}")


def iv(s):
    if s == "empty":
        return None
    a, b, c = s.split(",")
    return mpf(float(a)), mpf(float(b)), c == "1"


UN = [("Sin", m.sin), ("Cos", m.cos), ("Exp", m.exp), ("Log", m.log), ("Sqrt", m.sqrt), ("ArcTan", m.atan), ("Tanh", m.tanh), ("Tan", m.tan),
      ("Sinh", m.sinh), ("Cosh", m.cosh), ("ArcSin", m.asin), ("ArcSinh", m.asinh), ("Erf", m.erf), ("Abs", abs), ("ArcCosh", m.acosh), ("ArcTanh", m.atanh), ("ArcCos", m.acos)]


def real(f):
    """The crate works over the reals: undefined as soon as any step leaves them."""

    def g(*a):
        v = f(*a)
        if isinstance(v, m.mpc):
            raise ValueError("complex")
        return v

    return g


UN = [(n, real(f)) for n, f in UN]
power = real(lambda b, e: b ** e)


def rnd(d, vs, smooth=False):
    """(text, function of a tuple of mpf)"""
    if d == 0 or R.random() < 0.12:
        if R.random() < 0.75:
            i = R.randrange(len(vs))
            return vs[i], lambda x, i=i: x[i]
        a, b = R.randint(-6, 6), R.randint(1, 5)
        return f"({a}/{b})", lambda x, a=a, b=b: mpf(a) / b
    k = R.random()
    if k < 0.36:
        n, f = R.choice([u for u in UN if not (smooth and u[0] in ("Abs",))])
        t, g = rnd(d - 1, vs, smooth)
        return f"{n}[{t}]", lambda x: f(g(x))
    s, f = rnd(d - 1, vs, smooth)
    if k < 0.46:
        n = R.choice([2, 3, 4, -1, -2, 5])
        return f"({s})^({n})", lambda x: f(x) ** n
    if k < 0.51:
        n = R.choice([1, 3, 5, -1])
        return f"({s})^({n}/3)", lambda x: power(f(x), mpf(n) / 3)
    t, g = rnd(d - 1, vs, smooth)
    if k < 0.68:
        return f"({s} + {t})", lambda x: f(x) + g(x)
    if k < 0.78:
        return f"({s} - {t})", lambda x: f(x) - g(x)
    if k < 0.92:
        return f"({s}) ({t})", lambda x: f(x) * g(x)
    return f"({s})/({t})", lambda x: f(x) / g(x)


def val(f, x):
    """Real value or None where undefined (complex intermediate values count as undefined)."""
    try:
        v = f(x)
        if isinstance(v, m.mpc):
            return None
        return v if m.isfinite(v) else None
    except (ZeroDivisionError, ValueError, OverflowError, TypeError):
        return None


# 1. Enclosures of values, slopes and second derivatives
qs, fs = [], []
for _ in range(size * 6):
    t, f = rnd(R.randint(1, 4), ["x", "y"])
    c = [R.uniform(-3, 3) for _ in range(2)]
    w = [R.choice([0, 1e-6, 0.1, 1]) * R.random() for _ in range(2)]
    qs.append(f"iv|{t}|x;y|{c[0]} {c[0] + w[0]} {c[1]} {c[1] + w[1]}")
    fs.append((t, f, c, w))
for q, (st, a), (t, f, c, w) in zip(qs, ask(qs), fs):
    if st != "ok":
        note("enclosure", "imaginary" in a or "Gamma" in a or "real" in a, q + a)
        continue
    v, g, h = [[iv(z) for z in p.split()] for p in a.split(" | ")]
    for _ in range(4):
        x = [mpf(ci) + mpf(R.choice([0, 1, R.random()])) * (mpf(ci + wi) - mpf(ci)) for ci, wi in zip(c, w)]
        y = val(f, x)
        if y is None:
            continue
        note("value", v[0] is not None and v[0][0] <= y <= v[0][1], f"{q} at {x} -> {y} not in {v[0]}")
        if v[0] is None or not v[0][2]:
            continue
        for i in range(2):
            try:
                d = m.diff(lambda s: f([s if j == i else x[j] for j in range(2)]), x[i])
                d2 = m.diff(lambda s: f([s if j == i else x[j] for j in range(2)]), x[i], 2)
            except Exception:
                continue
            if isinstance(d, m.mpc) or isinstance(d2, m.mpc) or abs(d) > 1e15:
                continue
            tol = 1e-12 * (1 + abs(d))
            if g[i] is not None and g[i][2] and "Abs" not in t:
                note("slope", g[i][0] - tol <= d <= g[i][1] + tol, f"{q} d{i} at {x} -> {d} not in {g[i]}")
                k = h[3 * i]
                tol = 1e-6 * (1 + abs(d2))
                if k is not None and k[2]:
                    note("curvature", k[0] - tol <= d2 <= k[1] + tol, f"{q} dd{i} at {x} -> {d2} not in {k}")

# 1b. Every function at every magnitude and both signs, on points and on narrow or wide ranges
qs, fs = [], []
for _ in range(size * 20):
    n, f = R.choice([u for u in UN if u[0] != "Abs"])
    x = R.choice([-1, 1]) * R.uniform(1, 2) * 2.0 ** R.choice([R.randint(-1022, 1000), R.randint(-30, 60), R.randint(-3, 3)])
    y = x + abs(x) * R.choice([0, 0, 1e-15, 1e-9, 0.01, 1]) * R.random()
    qs.append(f"iv|{n}[t]|t;u|{x!r} {y!r} 0 0")
    fs.append((n, f, x, y))
with m.workprec(1500):
    for q, (st, a), (n, f, x, y) in zip(qs, ask(qs), fs):
        v, g, _ = [[iv(z) for z in p.split()] for p in a.split(" | ")]
        if v[0] is not None and v[0][2] and x == y and v[0][1] < 1e300 and abs(v[0][0]) > 1e-290 and n not in ("Erf",):
            note("function tight", v[0][1] - v[0][0] <= abs(v[0][0]) * 1e-14, f"{q} {v[0]}")
        for t in [mpf(x), mpf(y), mpf(x) + (mpf(y) - mpf(x)) * mpf(R.random())]:
            if n in ("Exp", "Sinh", "Cosh") and abs(t) > 1e5:
                continue
            try:
                w = f(t)
            except (ValueError, ZeroDivisionError):
                continue
            if m.isfinite(w):
                note("function", v[0] is not None and v[0][0] <= w <= v[0][1], f"{q} at {t}: {m.nstr(w, 25)} not in {v[0]}")

# 2. Integrals
qs, fs = [], []
while len(qs) < size:
    t, f = rnd(R.randint(1, 3), ["x"])
    if "x" not in t:
        continue
    a = round(R.uniform(-2, 2), 2)
    qs.append(f"int|{t}|{a}|{a + 1.5}")
    fs.append((f, a))
for q, (st, r), (f, a) in zip(qs, ask(qs), fs):
    if st != "ok":
        note("integral refused", True)
        continue
    v, e, b = r.split()
    lo, hi = mpf(a), mpf(a + 1.5)
    if any(val(f, [lo + (hi - lo) * k / 97]) is None for k in range(1, 97)):
        note("integral of undefined", b == "none", q + " gave bounds " + r)
        note("integral of undefined", False, q + " gave " + r)
        continue
    try:
        with m.workdps(20):
            t, er = m.quad(lambda x: f([x]), m.linspace(lo, hi, 12), error=True)
            t2, er2 = m.quad(lambda x: f([x]), m.linspace(lo, hi, 29), error=True)
            er = max(er, er2, abs(t - t2))
    except Exception:
        continue
    if isinstance(t, m.mpc) or er > 1e-9:
        continue
    if b != "none":
        i = iv(b)
        note("integral proved", i[0] - 10 * er - 1e-17 <= t <= i[1] + 10 * er + 1e-17, f"{q}: {t} not in {i} ({er})")
    else:
        note("integral estimated", abs(t - float(v)) <= 100 * float(e) + 10 * er + 1e-12, f"{q}: {t} vs {v} +- {e}")

# 3. All roots in a range, against a fine sign scan
qs, fs = [], []
while len(qs) < size:
    t, f = rnd(R.randint(2, 3), ["x"], True)
    if "x" not in t:
        continue
    qs.append(f"roots|{t}|x|-3.1 3.3")
    fs.append(f)
for q, (st, r), f in zip(qs, ask(qs), fs):
    if st != "ok":
        note("roots refused", True)
        continue
    c, rs, un = [p.strip() for p in r.split(" | ")] if r.count(" | ") == 2 else (r + " ").split(" | ")
    boxes = [iv(z.strip()) for z in rs.split(";") if z.strip()]
    und = [iv(z.strip()) for z in un.split(";") if z.strip()]
    for b in boxes:
        a, d = val(f, [b[0]]), val(f, [b[1]])
        note("root", a is not None and d is not None and (a * d <= 0), f"{q}: no sign change over {b}: {a} {d}")
    prev = None
    for k in range(641):
        x = mpf("-3.1") + mpf("6.4") * k / 640
        y = val(f, [x])
        if prev is not None and y is not None and prev[1] * y < 0:
            hit = [b for b in boxes + und if b[1] >= prev[0] and b[0] <= x]
            note("no root missed", bool(hit), f"{q}: sign change in [{prev[0]}, {x}] not covered")
        prev = (x, y) if y is not None else None

# 4. Global minima, against dense sampling
qs, fs = [], []
while len(qs) < size // 2:
    t, f = rnd(R.randint(2, 3), ["x", "y"])
    qs.append(f"min|{t}|x;y|-2 1.7 -1.1 2")
    fs.append(f)
for q, (st, r), f in zip(qs, ask(qs), fs):
    if st != "ok":
        note("minimum refused", True)
        continue
    b = iv(r.split()[1])
    low = min((v for v in (val(f, [-2 + (mpf(1.7) + 2) * i / 23, mpf(-1.1) + (2 - mpf(-1.1)) * j / 23]) for i in range(24) for j in range(24)) if v is not None), default=None)
    note("minimum", low is None or low >= b[0], f"{q}: sampled {low} below {b}")
    x = [mpf(float(z)) for z in r.split("[")[1].strip("]").split(",")]
    y = val(f, x)
    note("minimiser", y is not None and y <= b[1], f"{q}: f({x}) = {y} above {b}")

# 5. Matrices
qs, fs = [], []
for _ in range(size // 2):
    n = R.choice([1, 2, 3, 4, 6])
    kind = R.choice(["int", "real", "sym", "near", "scaled"])
    A = [[R.uniform(-2, 2) if kind != "int" else float(R.randint(-3, 3)) for _ in range(n)] for _ in range(n)]
    if kind == "sym":
        A = [[A[min(i, j)][max(i, j)] for j in range(n)] for i in range(n)]
    if kind == "near" and n > 1:
        A[-1] = [x + R.choice([0, 1e-12, 1e-7]) * R.random() for x in A[0]]
    if kind == "scaled":
        A = [[x * 10.0 ** (3 * (i - j)) for j, x in enumerate(r)] for i, r in enumerate(A)]
    qs.append(f"mat|{n}|" + " ".join(repr(x) for r in A for x in r))
    fs.append((n, A))
for q, (st, r), (n, A) in zip(qs, ask(qs), fs):
    M = m.matrix(A)
    de, so, sy, sv, ei, ex = r.split(" | ")
    d = m.det(M)
    if not de.startswith("no"):
        i = iv(de)
        note("determinant", i[0] <= d <= i[1], f"{q}: {d} {i}")
    if not so.startswith("no"):
        x = m.lu_solve(M, m.matrix(list(range(1, n + 1))))
        for i, xk in zip(map(iv, so.split()), x):
            note("solution", i[0] <= xk <= i[1], f"{q}: {xk} {i}")
    elif abs(d) > 1e-3 and "scaled" not in q:
        note("solve refused", max(abs(x) for x in M ** -1) > 1e4, q)
    if not sy.startswith("no"):
        for i, l in zip(map(iv, sy.split()), sorted(m.eigsy(M, eigvals_only=True))):
            note("symmetric eigenvalue", i[0] <= l <= i[1], f"{q}: {l} {i}")
    if not sv.startswith("no"):
        for i, l in zip(map(iv, sv.split()), sorted(m.svd_r(M, compute_uv=False), reverse=True)):
            note("singular value", i[0] - mpf(10) ** -38 <= l <= i[1], f"{q}: {l} {i}")
    if not ei.startswith("no"):
        ev = m.eig(M, left=False, right=False)
        D = [z.split(",") for z in ei.split()]
        for z in D:
            c, rad = m.mpc(float(z[0]), float(z[1])), float(z[2])
            group = [w for w in D if w[3] == z[3]]
            inside = sum(any(abs(e - m.mpc(float(w[0]), float(w[1]))) <= mpf(float(w[2])) + mpf(10) ** -20 for w in group) for e in ev)
            note("eigenvalue disc", inside == len(group), f"{q}: {inside} of {len(group)} in {z}")
            if z[5] == "1":
                note("real eigenvalue", any(abs(e.imag) < 1e-25 and abs(e - c) <= rad * (1 + 1e-10) + 1e-20 for e in ev), q)
    if not ex.startswith("no") and m.norm(M, 1) < 40:
        E = m.expm(M, method="taylor")
        for k, i in enumerate(map(iv, ex.split())):
            note("matrix exponential", i[0] <= E[k // n, k % n] <= i[1], f"{q}: {E[k // n, k % n]} {i}")

# 6. Linear programs
from scipy.optimize import linprog, milp, LinearConstraint, Bounds

qs, fs = [], []
for _ in range(size):
    n, k, whole = R.randint(1, 4), R.randint(1, 5), R.random() < 0.3
    v = "abcd"[:n]
    c = [R.randint(-4, 6) for _ in v]
    A = [[R.randint(-3, 5) for _ in v] for _ in range(k)]
    b = [R.randint(-4, 20) for _ in range(k)]
    lin = lambda r: " + ".join(f"({x}) {y}" for x, y in zip(r, v))
    cond = [f"{lin(r)} <= {x}" for r, x in zip(A, b)] + [f"{y} >= 0" for y in v] + ([f"{y} <= 9" for y in v] if whole else [])
    qs.append(f"lp|{lin(c)}|{';'.join(cond)}|{';'.join(v)}|{';'.join(v) if whole else ''}")
    fs.append((c, A, b, whole))
for q, (st, r), (c, A, b, whole) in zip(qs, ask(qs), fs):
    s = milp([-x for x in c], constraints=LinearConstraint(A, ub=b), integrality=[int(whole)] * len(c), bounds=Bounds(0, 9 if whole else np.inf))
    if s.status == 0:
        note("linear program", st == "ok" and r.startswith("optimal") and abs(float(r.split()[1]) + s.fun) < 1e-6 * (1 + abs(s.fun)), f"{q}: {r} vs {-s.fun}")
    elif s.status in (2, 3):
        note("linear program", r in ("infeasible", "unbounded") if s.status == 2 else r == "unbounded", f"{q}: {r} vs {s.message}")

# 7. Differential equations: polynomial fields, high-precision Taylor reference
qs, fs = [], []
for _ in range(max(4, size // 8)):
    co = [[R.randint(-2, 2) for _ in range(5)] for _ in range(2)]
    y0 = [round(R.uniform(-1, 1), 3) for _ in range(2)]
    e = [f"{a} x + {b} y + ({c}) x y + ({d}) x^2 + ({g}) t".replace("+ -", "- ") for a, b, c, d, g in co]
    e = [f"({a}) x + ({b}) y + ({c}) x y + ({d}) x^2 + ({g}) t" for a, b, c, d, g in co]
    qs.append(f"ode|{';'.join(e)}|t;x;y|{y0[0]} {y0[1]}|0.5 1 2")
    fs.append((co, y0))
for q, (st, r), (co, y0) in zip(qs, ask(qs), fs):
    if st != "ok":
        note("ode refused", True)
        continue
    y, t = [mpf(v) for v in y0], mpf(0)
    for part in r.split(" | "):
        f = part.split()
        T = mpf(float(f[0]))
        while t < T:
            # Steps shrink with the size of the solution: a pole may be about 1/|y| away.
            h = min(mpf(1) / 256, mpf(1) / (32 * (1 + abs(y[0]) + abs(y[1]))), T - t)
            x, z = [y[0]], [y[1]]
            for k in range(20):
                xy = m.fsum(x[j] * z[k - j] for j in range(k + 1))
                xx = m.fsum(x[j] * x[k - j] for j in range(k + 1))
                tt = t if k == 0 else mpf(k == 1)
                n = [(a * x[k] + b * z[k] + c * xy + d * xx + g * tt) / (k + 1) for a, b, c, d, g in co]
                x.append(n[0]); z.append(n[1])
            y = [m.polyval(x[::-1], h), m.polyval(z[::-1], h)]
            t += h
        for v, i in zip(y, map(iv, f[1:])):
            note("ode bounds", i[0] <= v <= i[1], f"{q} t={T}: {v} {i}")

for k, (n, b) in stats.items():
    print(f"{k:26} {n:6} checked {b:4} wrong")
print("\n".join(bad[:25]) or "no false claim found")
