#!/usr/bin/env python3
"""Fits the short series of areas/sky/src/series.txt to the planetary ephemeris DE440 of NASA/JPL.

    python fit.py de440s.bsp series.txt

de440s.bsp: https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/. Needs numpy, jplephem and pyerfa (precession and
nutation of the IAU). Nothing is copied from a published theory: the arguments are the mean longitudes, whose rates are
fitted as well, and terms are taken one after the other, always the one that explains most of what is left.
"""
import sys
import erfa
import numpy as np
from jplephem.spk import SPK

AU, DAY, TAU, SEC = 149597870.7, 86400.0, 2 * np.pi, np.pi / 648000
kernel = SPK.open(sys.argv[1])
rng = np.random.default_rng(1)


def pos(a, b, jd):
    return kernel[a, b].compute(jd)


def ecliptic(v, jd):
    """From the axes of the ephemeris to the mean ecliptic and equinox of the date: longitude, latitude, distance."""
    pb = erfa.pmat06(2451545.0, jd - 2451545.0)
    x, y, z = np.einsum("nij,jn->in", pb, v)
    e = erfa.obl06(2451545.0, jd - 2451545.0)
    y, z = y * np.cos(e) + z * np.sin(e), z * np.cos(e) - y * np.sin(e)
    r = np.sqrt(x * x + y * y + z * z)
    return np.arctan2(y, x), np.arcsin(z / r), r


NAMES = ["Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune"]


def helio(k, jd):
    s = pos(0, 10, jd)
    p = pos(0, k + 1, jd)
    # For the Earth this is the balance point of Earth and Moon, whose orbit is smooth
    return ecliptic((p - s) / AU, jd)


def moon(jd):
    return ecliptic(pos(3, 301, jd) - pos(3, 399, jd), jd)


def times(n):
    return np.sort(2451545.0 + 36525 * rng.uniform(-1.006, 1.006, n))


def centuries(jd):
    return (jd - 2451545.0) / 36525


def greedy(T, y, args, cands, want, most, fixed=2, powers=()):
    """y as a polynomial and terms T^p (a cos + b sin) of combinations of the arguments, until the error is `want`."""
    ang = lambda c: sum(n * a for n, a in zip(c, args))
    cols = [T**p for p in range(fixed + 1)]
    names = [("t", p) for p in range(fixed + 1)]
    pool = [(c, 0) for c in cands]
    C = np.array([np.cos(ang(c)) for c, _ in pool]).astype(np.float32)
    S = np.array([np.sin(ang(c)) for c, _ in pool]).astype(np.float32)
    tp = {p: (T**p).astype(np.float32) for p in range(4)}
    allowed = {(i, 0) for i in range(len(pool))}
    terms = []
    # The columns made square to each other one by one, so that each step only adds two
    Q = np.zeros((len(y), len(cols) + 2 * most))
    k, res = 0, y.copy()

    def add(c):
        nonlocal k, res
        for _ in range(2):
            c = c - Q[:, :k] @ (Q[:, :k].T @ c)
        Q[:, k] = c / np.linalg.norm(c)
        res = res - Q[:, k] * (Q[:, k] @ res)
        k += 1

    for c in cols:
        add(c)
    while True:
        if res.std() < want or len(terms) >= most:
            A = np.stack(cols, 1)
            sol = np.linalg.lstsq(A, y, rcond=None)[0]
            return names, sol, (y - A @ sol).std()
        r = res.astype(np.float32)
        best = (0, None)
        for p in sorted({p for _, p in allowed}):
            idx = np.array([i for i, q in allowed if q == p])
            w = r * tp[p]
            n = (tp[p] ** 2).sum() / 2
            g = ((C[idx] @ w) ** 2 + (S[idx] @ w) ** 2) / n
            j = int(np.argmax(g))
            if g[j] > best[0]:
                best = (g[j], (int(idx[j]), p))
        i, p = best[1]
        allowed.discard((i, p))
        if p < 3:
            allowed.add((i, p + 1))
        c = pool[i][0]
        a = ang(c)
        cols += [T**p * np.cos(a), T**p * np.sin(a)]
        add(cols[-2])
        add(cols[-1])
        names += [("c", c, p), ("s", c, p)]
        terms.append((c, p))


def rate(T, lon, start, harmonics=8):
    """Constant and rate of a mean longitude: what is left when the terms of the orbit itself are taken off."""
    lon = lon.copy()
    turns = np.round((start[0] + start[1] * T - lon) / TAU)
    y = lon + turns * TAU
    a, b = start
    for _ in range(12):
        lam = a + b * T
        cols = [np.ones_like(T), T, T * T]
        for k in range(1, harmonics + 1):
            for p in (0, 1):
                cols += [T**p * np.cos(k * lam), T**p * np.sin(k * lam)]
        s = np.linalg.lstsq(np.stack(cols, 1), y, rcond=None)[0]
        a, b = s[0], s[1]
    return a, b


def combos(n, which, most, size):
    """Whole numbers for the arguments `which` of n, each at most `most[k]`, all together at most `size`."""
    out = [()]
    for k in range(n):
        m = most[which.index(k)] if k in which else 0
        out = [o + (j,) for o in out for j in range(-m, m + 1) if sum(map(abs, o)) + abs(j) <= size]
    return [o for o in out if any(o) and next(x for x in o if x) > 0]


def write(f, body, what, names, sol, unit, digits):
    k = 0
    while k < len(names):
        n = names[k]
        if n[0] == "t":
            f.append(f"{body} {what} t{n[1]} {sol[k] / unit:.{digits + 2}f}")
            k += 1
        else:
            amp, ph = np.hypot(sol[k], sol[k + 1]), np.arctan2(-sol[k + 1], sol[k])
            f.append(f"{body} {what} {n[2]} {','.join(map(str, n[1]))} {amp / unit:.{digits}f} {ph % TAU:.4f}")
            k += 2


if __name__ == "__main__":
    lines = []
    jd = times(5000)
    T = centuries(jd)
    # Rough mean motions from the periods in days; the fit makes them exact
    period = [87.969, 224.701, 365.256, 686.980, 4332.59, 10759.2, 30688.5, 60182.0]
    base = []
    data = []
    for k in range(8):
        L, B, R = helio(k, jd)
        L = np.unwrap(L)
        # Between two times there may be many turns: count them with the period
        b = TAU * 36525 / period[k] + 0.02438
        L0 = helio(k, np.array([2451545.0]))[0][0]
        if k < 4:
            # Get the rate first from close times
            j = np.arange(2451545.0 - 36525, 2451545.0 + 36525, period[k] / 12)
            u = np.unwrap(helio(k, j)[0])
            b = np.polyfit(centuries(j), u, 1)[0]
        else:
            j = np.arange(2451545.0 - 36525, 2451545.0 + 36525, 50.0)
            u = np.unwrap(helio(k, j)[0])
            b, _ = np.polyfit(centuries(j), u, 1)
        u0 = np.polyfit(centuries(j), u, 1)[1]
        a, b = rate(T, helio(k, jd)[0], (u0, b), 8 if k < 5 else (6 if k == 5 else (2 if k == 6 else 1)))
        base.append((a, b))
        print(NAMES[k], "mean longitude", np.degrees(a) % 360, "rate", np.degrees(b))
        data.append((L, B, R))
    args = [a + b * T for a, b in base]
    for k, (a, b) in enumerate(base):
        lines.append(f"arg {NAMES[k]} {a % TAU:.9f} {b:.8f}")
    near = {0: ([0, 1, 2, 4], [8, 5, 4, 2], 11), 1: ([0, 1, 2, 3, 4], [1, 8, 8, 2, 3], 14), 2: ([1, 2, 3, 4, 5], [8, 8, 8, 4, 2], 14), 3: ([1, 2, 3, 4, 5], [3, 8, 9, 5, 2], 14),
            4: ([4, 5, 6], [7, 8, 2], 12), 5: ([4, 5, 6, 7], [7, 9, 4, 2], 12), 6: ([4, 5, 6, 7], [3, 4, 5, 5], 8), 7: ([4, 5, 6, 7], [2, 3, 4, 4], 6)}
    want = {0: 2, 1: 2, 2: .15, 3: 3, 4: 4, 5: 5, 6: 6, 7: 6}
    test = times(4000)
    for k in range(8):
        which, most, size = near[k]
        cands = combos(8, which, most, size)
        a, b = base[k]
        lam = a + b * T
        L, B, R = helio(k, jd)
        dl = (L - lam + np.pi) % TAU - np.pi
        A = TAU * (np.round((dl) / TAU))
        poly = 2 if k < 4 else 3
        w = want[k] * SEC
        cap = 120
        for what, y, u, d, goal in (("L", dl - A, SEC, 2, w), ("B", B, SEC, 2, w * .7), ("R", R, 1e-6, 1, w * R.mean() * .3)):
            names, sol, rms = greedy(T, y, args, cands, goal, cap, poly if what == "L" else poly - 1)
            write(lines, NAMES[k], what, names, sol, u, d)
            print(NAMES[k], what, len(cands), "terms", (len(names)) // 2, "rms", rms / u, flush=True)
    # The Moon: its mean longitude, the longitudes of perigee and node, and those of the planets
    jm = times(9000)
    TM = centuries(jm)
    args = [a + b * TM for a, b in base]
    L, B, R = moon(jm)
    b0 = np.radians(481267.88)
    j = np.arange(2451545.0 - 36525, 2451545.0 + 36525, 2.0)
    u = np.unwrap(moon(j)[0])
    b0, a0 = np.polyfit(centuries(j), u, 1)
    # Perigee and node go round in 8.85 and 18.6 years
    peri, node = [0.0, np.radians(4069.0)], [0.0, np.radians(-1934.1)]
    # Phases from the largest term of distance and latitude, found by a scan of rates
    def best(y, lam, start, span):
        c = (0, None)
        for r in np.linspace(start - span, start + span, 801):
            z = (y * np.exp(-1j * (lam - r * TM))).mean() * 2
            if abs(z) > c[0]:
                c = (abs(z), r, np.angle(z))
        return c
    for _ in range(4):
        lam = a0 + b0 * TM
        _, r1, p1 = best(-(R - R.mean()), lam, peri[1], np.radians(20))
        peri = [-p1, r1]
        _, r2, p2 = best(B, lam, node[1], np.radians(20))
        node = [-p2 - np.pi / 2, r2]
        l, F, D, s = lam - peri[0] - peri[1] * TM, lam - node[0] - node[1] * TM, lam - args[2], args[2]
        cols = [np.ones_like(TM), TM, TM * TM]
        for q in [(1, 0, 0), (2, 0, 0), (1, 0, -2), (0, 0, 2), (0, 2, 0), (3, 0, 0), (0, 0, 4), (1, 0, 2), (1, 0, -4)]:
            x = q[0] * l + q[1] * F + q[2] * D
            for p in (0, 1):
                cols += [TM**p * np.cos(x), TM**p * np.sin(x)]
        cols += [np.cos(s), np.sin(s)]
        dl = (L - lam + np.pi) % TAU - np.pi
        c = np.linalg.lstsq(np.stack(cols, 1), dl, rcond=None)[0]
        a0, b0 = a0 + c[0], b0 + c[1]
    # Combinations of D, Sun, l and F, as whole numbers of these longitudes
    def lunar(d, s, l, f, v=0, m=0, j=0):
        c = [0] * 11
        c[8] = d + l + f; c[2] = -d + s; c[9] = -l; c[10] = -f; c[1] = v; c[3] = m; c[4] = j
        return tuple(c)
    many = set()
    for d in range(-6, 7):
        for s in range(-3, 4):
            for l in range(-5, 6):
                for f in range(-4, 5):
                    if abs(d) + abs(s) + abs(l) + abs(f) <= 9:
                        many.add(lunar(d, s, l, f))
    for d in (-2, 0, 2):
        for l in (-1, 0, 1):
            for f in (-1, 0, 1):
                for s in range(-18, 19):
                    for v, m, j in [(v, 0, 0) for v in range(-18, 19) if v] + [(0, m, 0) for m in range(-3, 4) if m] + [(0, 0, j) for j in range(-3, 4) if j]:
                        if abs(s + v + m + j) <= 3:
                            many.add(lunar(d, s, l, f, v, m, j))
    # The flat Earth pulls with the longitude and the node alone
    flat = {(0,) * 8 + (a, b, c) for a in range(3) for b in range(-2, 3) for c in range(-2, 3)}
    many = [c for c in many | flat if any(c) and next(x for x in c if x) > 0]
    dl = (L - a0 - b0 * TM + np.pi) % TAU - np.pi

    def longitudes(t):
        return [a + b * t for a, b in base] + [a0 + b0 * t] + [a + b * t for a, b in (peri, node)]

    # Fine rates of perigee and node: a wrong rate shows as a term with T beside the largest one
    for _ in range(8):
        margs = longitudes(TM)
        lam, s = margs[8], margs[2]
        l, F, D = lam - margs[9], lam - margs[10], lam - s
        for y, arg, x in ((-(R - R.mean()), peri, l), (B, node, F)):
            # The other large terms are fitted beside it, or they would leak into the rate
            beside = [2 * D, 2 * D - l, 2 * l, 2 * D + l, 2 * D - s, 2 * D - l - s, l - s, D, l + s, 2 * D - 2 * l] if arg is peri else [l + F, l - F, 2 * D - F, 2 * D - l + F, 2 * D - l - F, 2 * D + F, 2 * l + F, 2 * D + l - F, 2 * l - F, 2 * D - s - F]
            A = np.stack([np.cos(x), np.sin(x), TM * np.cos(x), TM * np.sin(x), np.ones_like(x), TM] + [g(z) for z in beside for g in (np.cos, np.sin)], 1)
            c = np.linalg.lstsq(A, y, rcond=None)[0]
            z, zt = c[0] - 1j * c[1], c[2] - 1j * c[3]
            arg[0] -= np.angle(z * np.exp(0 if arg is peri else 0.5j * np.pi))
            arg[1] -= (zt / z).imag
    print("Moon", np.degrees([a0 % TAU, b0, peri[0] % TAU, peri[1], node[0] % TAU, node[1]]), flush=True)
    for n, (a, b) in (("Moon", (a0, b0)), ("Perigee", peri), ("Node", node)):
        lines.append(f"arg {n} {a % TAU:.9f} {b:.8f}")
    margs = longitudes(TM)
    for what, y, u, d, goal in (("L", dl, SEC, 2, .6 * SEC), ("B", B, SEC, 2, .4 * SEC), ("R", R, 1, 2, 1.5)):
        odd = [c for c in many if (-c[10]) % 2 == (1 if what == "B" else 0) or c in flat]
        names, sol, rms = greedy(TM, y, margs, odd, goal, 190, 3 if what == "L" else 1)
        write(lines, "Moon", what, names, sol, u, d)
        print("Moon", what, len(odd), "terms", len(names) // 2, "rms", rms / u, flush=True)
    # Nutation and obliquity
    jn = times(6000)
    TN = centuries(jn)
    psi, eps = erfa.nut06a(2451545.0, jn - 2451545.0)
    nargs = longitudes(TN)
    # The arguments of nutation have the longitude itself in them: add multiples of the node and of the Sun
    more = set()
    for a in range(-2, 5):
        for b in range(-4, 5):
            for c in range(-2, 3):
                for e in range(-1, 2):
                    x = [0] * 11
                    x[8] = a; x[2] = b; x[10] = c; x[9] = e
                    if any(x) and next(q for q in x if q) > 0:
                        more.add(tuple(x))
    for what, y in (("P", psi), ("E", eps + erfa.obl06(2451545.0, jn - 2451545.0))):
        names, sol, rms = greedy(TN, y, nargs, sorted(more), .02 * SEC, 20, 0 if what == "P" else 2)
        if what == "P":
            names, sol = names[1:], sol[1:]
        write(lines, "Turn", what, names, sol, SEC, 3)
        print("nutation", what, "terms", len(names) // 2, "rms", rms / SEC)
    open(sys.argv[2], "w").write("\n".join(lines) + "\n")
    print(len(lines), "lines", sum(map(len, lines)))
