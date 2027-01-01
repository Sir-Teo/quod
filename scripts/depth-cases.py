"""Questions of calculus, matrices and numerics with numbers from sympy, scipy and mpmath, for
crates/quod-bridge/tests/depth.tsv. Nothing of Quod is asked here.

    python scripts/depth-cases.py > crates/quod-bridge/tests/depth.tsv
"""
import mpmath as mp
import numpy as np
import scipy.linalg as la
from scipy.integrate import solve_ivp

mp.mp.dps = 30


def line(question, want, near=1e-9):
    def text(v):
        if isinstance(v, (list, tuple, np.ndarray)):
            return "{" + ",".join(text(x) for x in v) + "}"
        if isinstance(v, str):
            return v
        v = mp.chop(mp.mpmathify(v), 1e-25)
        if isinstance(v, mp.mpc):
            return f"({mp.nstr(v.real, 17, min_fixed=-30, max_fixed=30)})+({mp.nstr(v.imag, 17, min_fixed=-30, max_fixed=30)})I"
        return mp.nstr(v, 17, min_fixed=-30, max_fixed=30)
    print(question, text(want), near, sep="\t")


def part(title):
    print("# " + title)


print("# Made by scripts/depth-cases.py")


# ---------- systems of differential equations ----------
part("Systems, against a Runge-Kutta solution")


def flow(question, f, y0, t1, breaks=()):
    y, t = np.array(y0, float), 0.0
    for s in [*breaks, t1]:
        y = solve_ivp(f, (t + 1e-15, s - 1e-15), y, rtol=1e-12, atol=1e-13, method="DOP853").y[:, -1]
        t = s
    line(question, list(y), 2e-8)


def linear(m, y0, t1, force=None):
    m = np.array(m, float)
    n = len(m)
    names = "xyzwuv"[:n]
    eqs = []
    for i in range(n):
        right = "+".join(f"({int(m[i][j])}) {names[j]}[t]" for j in range(n))
        eqs.append(f"{names[i]}'[t]=={right}" + (f"+{force[i][0]}" if force else ""))
    eqs += [f"{names[i]}[0]=={y0[i]}" for i in range(n)]
    fs = ",".join(f"{c}[t]" for c in names)
    f = lambda t, y: m @ y + (np.array([g[1](t) for g in force]) if force else 0)
    flow(f"({{{fs}}}/.First[DSolve[{{{','.join(eqs)}}},{{{fs}}},t]])/.t->{t1}", f, y0, float(mp.mpf(eval(t1))))


linear([[1, 2], [3, 2]], [1, 0], "1/2")
linear([[2, 1], [0, 2]], [1, 1], "1/3")
linear([[0, 1, 0], [0, 0, 1], [-1, -1, -1]], [1, 0, 2], "3/2")
linear([[1, 2, 1], [0, 1, 0], [0, 0, 2]], [0, 1, 1], "1/2")
linear([[2, 1, 0], [0, 2, 1], [0, 0, 2]], [1, 2, 3], "1/2")
linear([[0, -1, 0, 0], [1, 0, 0, 0], [0, 0, 0, -2], [0, 0, 2, 0]], [1, 0, 1, 1], "1/2")
linear([[3, 1, -1], [1, 2, -1], [3, 3, -1]], [1, 0, 1], "1/2")
linear([[0, -1], [1, 0]], [1, 0], "2", [("Cos[t]", np.cos), ("0", lambda t: 0)])
linear([[1, 1], [0, 1]], [0, 0], "1", [("t", lambda t: t), ("Exp[t]", np.exp)])
flow("({x[t],x'[t],y[t],y'[t]}/.First[DSolve[{x''[t]==-2x[t]+y[t],y''[t]==x[t]-2y[t],x[0]==1,y[0]==0,x'[0]==0,y'[0]==1},{x,y},t]])/.t->5/4",
     lambda t, y: [y[1], -2 * y[0] + y[2], y[3], y[0] - 2 * y[2]], [1, 0, 0, 1], 1.25)

part("Steps and blows, against a Runge-Kutta solution from break to break")
step = lambda a: (lambda t: 1.0 if t > a else 0.0)


def struck(eq, start, y0, f, t1, a, kick=0):
    y = np.array(y0, float)
    y = solve_ivp(lambda t, y: f(t, y, 0), (0, a), y, rtol=1e-12, atol=1e-13, method="DOP853").y[:, -1]
    y[-1] += kick
    y = solve_ivp(lambda t, y: f(t, y, 1), (a, t1), y, rtol=1e-12, atol=1e-13, method="DOP853").y[:, -1]
    line(f"(y[x]/.First[DSolve[{{{eq},{start}}},y[x],x]])/.x->{t1}", y[0], 2e-8)


struck("y''[x]+4y[x]==DiracDelta[x-1]", "y[0]==0,y'[0]==0", [0, 0], lambda t, y, s: [y[1], -4 * y[0]], 3, 1, 1)
struck("y''[x]+2y'[x]+5y[x]==3DiracDelta[x-2]", "y[0]==0,y'[0]==1", [0, 1], lambda t, y, s: [y[1], -2 * y[1] - 5 * y[0]], 3, 2, 3)
struck("y'[x]+3y[x]==UnitStep[x-1]", "y[0]==2", [2], lambda t, y, s: [-3 * y[0] + s], 2, 1)
struck("y''[x]+y[x]==x UnitStep[x-2]", "y[0]==1,y'[0]==0", [1, 0], lambda t, y, s: [y[1], -y[0] + s * t], 4, 2)
struck("y''[x]-y[x]==Exp[-x]UnitStep[x-1]", "y[0]==0,y'[0]==0", [0, 0], lambda t, y, s: [y[1], y[0] + s * np.exp(-t)], 2, 1)

part("Partial derivatives: the equation and the start, at a place")


def pde(eqs, back, x, t, want):
    line(f"(u[x,t]/.First[DSolve[{{{eqs}}},u[x,t],{{x,t}}]])/.{{x->{x},t->{t}}}", want, 1e-10)


h = mp.mpf
pde("D[u[x,t],t]+3D[u[x,t],x]==0,u[x,0]==Exp[-x^2]", 0, "1/2", "1/3", mp.exp(-h(0.25)))
pde("D[u[x,t],t]+2D[u[x,t],x]==-u[x,t],u[x,0]==Sin[x]", 0, "1/2", "1/4", mp.exp(h(-0.25)) * mp.sin(0))
pde("D[u[x,t],t]+x D[u[x,t],x]==0,u[x,0]==Sin[x]", 0, "1/2", "1/4", mp.sin(mp.exp(h(-0.25)) / 2))
pde("D[u[x,t],t]-x D[u[x,t],x]==u[x,t],u[x,0]==x^2", 0, "1/2", "1/4", mp.exp(h(0.25)) * (mp.exp(h(0.25)) / 2) ** 2)
pde("D[u[x,t],t,t]==4D[u[x,t],x,x],u[x,0]==Sin[x],Derivative[0,1][u][x,0]==Cos[x]", 0, "1/2", "1/4",
    mp.sin(h(0.5)) * mp.cos(h(0.5)) + mp.cos(h(0.5)) * mp.sin(h(0.5)) / 2)
pde("D[u[x,t],t,t]==D[u[x,t],x,x],u[x,0]==Exp[-x^2],Derivative[0,1][u][x,0]==x", 0, "1/2", "1/4",
    (mp.exp(-h(9) / 16) + mp.exp(-h(1) / 16)) / 2 + h(1) / 8)
pde("D[u[x,t],t]==D[u[x,t],x,x],u[x,0]==Sin[x]+3Sin[2x],u[0,t]==0,u[Pi,t]==0", 0, "1/2", "1/4",
    mp.exp(h(-0.25)) * mp.sin(h(0.5)) + 3 * mp.exp(-1) * mp.sin(1))
pde("D[u[x,t],t]==2D[u[x,t],x,x]+u[x,t],u[x,0]==Cos[x]^2", 0, "1/2", "1/4",
    mp.exp(h(0.25)) / 2 + mp.exp(h(0.25) - 2) * mp.cos(1) / 2)

# ---------- functions of matrices ----------
part("Functions of matrices, against mpmath and scipy")


def matrix(m):
    return "{" + ",".join("{" + ",".join(str(x) for x in r) + "}" for r in m) + "}"


def grid(m):
    return [list(r) for r in np.array(m, dtype=complex).real] if np.max(np.abs(np.array(m, dtype=complex).imag)) < 1e-12 else [[mp.mpc(x) for x in r] for r in m]


ms = [[[0, 1], [-1, 0]], [[2, 1], [0, 2]], [[1, 2], [3, 4]], [[1, 2, 1], [0, 1, 0], [0, 0, 2]], [[2, 1, 0], [0, 2, 1], [0, 0, 2]],
      [[0, 1, 0], [0, 0, 1], [1, 0, 0]], [[3, 1, -1], [1, 2, -1], [3, 3, -1]], [[0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1], [-1, 0, -2, 0]]]
for m in ms:
    line(f"MatrixExp[{matrix(m)}]", grid(la.expm(np.array(m, float))), 1e-10)
for m in ms[1:4]:
    line(f"MatrixPower[{matrix(m)},k]/.k->6", grid(np.linalg.matrix_power(np.array(m, dtype=object), 6)), 1e-10)
for m, p in [([[4, 1], [0, 4]], "1/2"), ([[2, 1], [1, 3]], "1/2"), ([[5, 1, 0], [1, 5, 0], [0, 0, 2]], "1/3"), ([[2, 1], [1, 3]], "-3/2")]:
    line(f"MatrixPower[{matrix(m)},{p}]", grid(la.fractional_matrix_power(np.array(m, float), eval(p))), 1e-10)
for m in [[[2, 1], [0, 2]], [[5, 4], [4, 5]], [[1, 1, 0], [0, 1, 1], [0, 0, 1]], [[0, 1], [-1, 0]]]:
    line(f"MatrixLog[{matrix(m)}]", grid(la.logm(np.array(m, float))), 1e-10)
for m in ms[:5]:
    line(f"MatrixFunction[Sin,{matrix(m)}]", grid(la.sinm(np.array(m, float))), 1e-10)

# ---------- definite integrals ----------
part("Integrals by families, against mpmath's quadrature")
inf = mp.inf


def quad(body, f, *span, near=1e-10):
    ends = ["Infinity" if s == inf else "-Infinity" if s == -inf else "Pi" if s == mp.pi else "Pi/2" if s == mp.pi / 2 else "Pi/4" if s == mp.pi / 4 else str(s) for s in (span[0], span[-1])]
    line(f"Integrate[{body},{{x,{ends[0]},{ends[1]}}}]", mp.quad(f, span), near)


L, S, C, X = mp.log, mp.sin, mp.cos, mp.exp
q2 = mp.pi / 2
quad("Log[Cos[x]]", lambda x: L(C(x)), 0, q2)
quad("Log[Sin[x]]^2", lambda x: L(S(x)) ** 2, 0, q2)
quad("Log[Sin[x]] Log[Cos[x]]", lambda x: L(S(x)) * L(C(x)), 0, q2)
quad("Log[2 Sin[x]]", lambda x: L(2 * S(x)), 0, mp.pi)
quad("Log[Tan[x]]^2", lambda x: L(mp.tan(x)) ** 2, 0, mp.pi / 4, q2)
quad("Sqrt[Tan[x]]", lambda x: mp.sqrt(mp.tan(x)), 0, mp.pi / 4, q2, near=1e-9)
quad("Sin[x]^(3/2) Cos[x]^(1/2)", lambda x: S(x) ** 1.5 * C(x) ** 0.5, 0, q2)
quad("Log[x]/(1+x^2)", lambda x: L(x) / (1 + x * x), 0, 1)
quad("Log[x]^2/(1+x^2)", lambda x: L(x) ** 2 / (1 + x * x), 0, 1, inf)
quad("Log[x]/(1+x)", lambda x: L(x) / (1 + x), 0, 1)
quad("Log[x]^2/(1-x)", lambda x: L(x) ** 2 / (1 - x), 0, 1)
quad("Log[x]/(1+x+x^2)", lambda x: L(x) / (1 + x + x * x), 0, 1)
quad("Log[x]^3/(1+x)", lambda x: L(x) ** 3 / (1 + x), 0, 1)
quad("Log[x]/(1-x^2)", lambda x: L(x) / (1 - x * x), 0, 1)
quad("Log[x]/(1+x)^2", lambda x: L(x) / (1 + x) ** 2, 0, 1)
quad("Log[1-x]/x", lambda x: L(1 - x) / x, 0, 1)
quad("Log[1+x]/x", lambda x: L(1 + x) / x, 0, 1)
quad("Log[1+x^2]/x", lambda x: L(1 + x * x) / x, 0, 1)
quad("Log[x] Log[1-x]", lambda x: L(x) * L(1 - x), 0, 1)
quad("Log[x] Log[1+x]", lambda x: L(x) * L(1 + x), 0, 1)
quad("x Log[1+x+x^2]/x^2", lambda x: L(1 + x + x * x) / x, 0, 1)
quad("Log[x]/Sqrt[1-x^2]", lambda x: L(x) / mp.sqrt(1 - x * x), 0, 1)
quad("Log[1/x]^(1/2) Sqrt[x]" if False else "Sqrt[x] Log[x]^2", lambda x: mp.sqrt(x) * L(x) ** 2, 0, 1)
quad("Sqrt[x]/(1+x)", lambda x: mp.sqrt(x) / (1 + x), 0, 1)
quad("x^(1/3)(1-x)^(1/2)", lambda x: x ** (h(1) / 3) * mp.sqrt(1 - x), 0, 1)
quad("1/Sqrt[1-x^4]", lambda x: 1 / mp.sqrt(1 - x**4), 0, 1, near=1e-9)
quad("x/(Exp[x]-1)", lambda x: x / mp.expm1(x), 0, 5, inf)
quad("x^3/(Exp[x]-1)", lambda x: x**3 / mp.expm1(x), 0, 5, inf)
quad("x^2/(Exp[2x]+1)", lambda x: x**2 / (X(2 * x) + 1), 0, 5, inf)
quad("x/Sinh[x]", lambda x: x / mp.sinh(x), 0, 5, inf)
quad("x/Cosh[x]", lambda x: x / mp.cosh(x), 0, 5, inf)
quad("x^2/Sinh[x]^2", lambda x: (x / mp.sinh(x)) ** 2, 0, 5, inf)
quad("x^2 Exp[x]/(Exp[x]-1)^2", lambda x: x**2 * X(x) / mp.expm1(x) ** 2, 0, 5, inf)
quad("Sqrt[x]/(Exp[x]-1)", lambda x: mp.sqrt(x) / mp.expm1(x), 0, 1, 5, inf, near=1e-9)
quad("Sqrt[x]/(Exp[x]+1)", lambda x: mp.sqrt(x) / (X(x) + 1), 0, 1, 5, inf, near=1e-9)
quad("x Exp[-x]/(1-Exp[-3x])", lambda x: x * X(-x) / -mp.expm1(-3 * x), 0, 5, inf)
quad("x/(Exp[x]+Exp[-x]-1)", lambda x: x / (X(x) + X(-x) - 1), 0, 5, inf)
quad("1/(1+x^5)", lambda x: 1 / (1 + x**5), 0, 1, inf)
quad("x^2/(1+x^7)", lambda x: x * x / (1 + x**7), 0, 1, inf)
quad("1/(2+3x^4)^2", lambda x: 1 / (2 + 3 * x**4) ** 2, 0, 1, inf)
quad("1/(1+x^3)^(3/2)", lambda x: 1 / (1 + x**3) ** 1.5, 0, 1, inf)
quad("Log[x]/(1+x^3)", lambda x: L(x) / (1 + x**3), 0, 1, inf)
quad("Log[x]/(4+x^2)", lambda x: L(x) / (4 + x**2), 0, 1, inf)
quad("Log[x]^2/(1+x+x^2)", lambda x: L(x) ** 2 / (1 + x + x * x), 0, 1, inf)
quad("Log[1+x^2]/(1+x^2)", lambda x: L(1 + x * x) / (1 + x * x), 0, 1, inf)
quad("Log[1+x]/(1+x^2)", lambda x: L(1 + x) / (1 + x * x), 0, 1)
quad("Log[1+Tan[x]]", lambda x: L(1 + mp.tan(x)), 0, mp.pi / 4)
quad("x Sin[x]/(1+Cos[x]^2)", lambda x: x * S(x) / (1 + C(x) ** 2), 0, mp.pi)
quad("Sqrt[Sin[x]]/(Sqrt[Sin[x]]+Sqrt[Cos[x]])", lambda x: mp.sqrt(S(x)) / (mp.sqrt(S(x)) + mp.sqrt(C(x))), 0, q2)
quad("Sin[x]^3/(Sin[x]^3+Cos[x]^3)", lambda x: S(x) ** 3 / (S(x) ** 3 + C(x) ** 3), 0, q2)
quad("1/((1+x^2)(1+x^5))", lambda x: 1 / (1 + x * x) / (1 + x**5), 0, 1, inf)
quad("Cos[x]^2/(1+Exp[x])" if False else "x^2/(1+x^4)", lambda x: x * x / (1 + x**4), 0, 1, inf)
quad("1/(1+x^6)", lambda x: 1 / (1 + x**6), -inf, 0, inf)
quad("x^2/Cosh[x]^2", lambda x: (x / mp.cosh(x)) ** 2, -inf, 0, inf)
quad("Sin[x]^6", lambda x: S(x) ** 6, 0, q2)
quad("ArcTan[x]/x", lambda x: mp.atan(x) / x, 0, 1)
quad("ArcSin[x]/x", lambda x: mp.asin(x) / x, 0, 1)
quad("ArcTan[x]^2", lambda x: mp.atan(x) ** 2, 0, 1)
quad("x^2 Log[x]^3", lambda x: x * x * L(x) ** 3, 0, 1)
quad("x Log[Sin[x]]", lambda x: x * L(S(x)), 0, mp.pi)
quad("(x/Sin[x])^2", lambda x: (x / S(x)) ** 2, 0, q2)
quad("x/Tan[x]", lambda x: x / mp.tan(x), 0, q2)
quad("x/Sin[x]", lambda x: x / S(x), 0, q2)
for a, b in [("2", "3"), ("1/2", "5")]:
    A, B = h(eval(a)), h(eval(b))
    at = f"/.{{a->{a},b->{b}}}"
    line("Assuming[a>0,Integrate[x^3/(Exp[a x]-1),{x,0,Infinity}]]" + at, mp.pi**4 / 15 / A**4)
    line("Assuming[a>0&&b>0,Integrate[1/(a+b x^4),{x,0,Infinity}]]" + at, mp.quad(lambda x: 1 / (A + B * x**4), [0, 1, inf]))
    line("Assuming[a>0,Integrate[Log[x]/(a^2+x^2),{x,0,Infinity}]]" + at, mp.pi * L(A) / 2 / A)
    line("Assuming[a>0,Integrate[Sin[x]^a,{x,0,Pi/2}]]" + at, mp.quad(lambda x: S(x) ** A, [0, q2]))
    line("Assuming[a>0&&b>0,Integrate[x^(a-1)(1-x)^(b-1),{x,0,1}]]" + at, mp.beta(A, B))

part("Principal values, against the sum of what is left and right of each pole")


def pv(body, f, a, b, poles, near=1e-9):
    cuts = [a, *poles, b]
    room = min(q - p for p, q in zip(cuts, cuts[1:])) / 2 if b != inf else mp.mpf(1) / 2
    with mp.workdps(60):  # next to a pole all leading digits cancel
        total = mp.quad(lambda t: sum(f(c + t) + f(c - t) for c in poles), [mp.mpf(10) ** -25, room])
    for i in range(len(cuts) - 1):
        p, q = cuts[i] + (room if i else 0), cuts[i + 1] - (room if i + 2 < len(cuts) else 0)
        if q > p:
            total += mp.quad(f, [p, q] if q != inf else [p, p + 5, inf])
    line(f"Integrate[{body},{{x,{a},{'Infinity' if b == inf else b}}},PrincipalValue->True]", mp.chop(total, 1e-12), near)


pv("1/x", lambda x: 1 / x, -1, 2, [0])
pv("1/(x^2-1)", lambda x: 1 / (x * x - 1), 0, 3, [1])
pv("x^2/(x-1)", lambda x: x * x / (x - 1), 0, 4, [1])
pv("1/(x^3-x)", lambda x: 1 / (x**3 - x), -2, 5, [-1, 0, 1])
pv("1/(x^2-4)", lambda x: 1 / (x * x - 4), 0, inf, [2])

part("Regions: exact values, and a quadrature")


def over(body, region, xs, want, near=1e-10):
    line(f"Integrate[{body},Element[{{{xs}}},{region}]]", want, near)
    line(f"NIntegrate[{body},Element[{{{xs}}},{region}]]", want, 1e-7)


def double(f, a, b, lo, hi):
    return mp.quad(lambda x: mp.quad(lambda y: f(x, y), [lo(x), hi(x)]), [a, b])


over("x^2+y^2", "Disk[{0,0},2]", "x,y", 8 * mp.pi)
over("x^2 y^2", "Disk[{1,0},1]", "x,y", mp.quad(lambda r: mp.quad(lambda t: (1 + r * C(t)) ** 2 * (r * S(t)) ** 2 * r, [0, 2 * mp.pi]), [0, 1]))
over("x y", "Triangle[{{0,0},{2,0},{1,3}}]", "x,y", double(lambda x, y: x * y, 0, 1, lambda x: 0, lambda x: 3 * x) + double(lambda x, y: x * y, 1, 2, lambda x: 0, lambda x: 6 - 3 * x))
over("x+y^2", "Polygon[{{0,0},{4,0},{4,3},{2,1},{0,3}}]", "x,y", double(lambda x, y: x + y * y, 0, 2, lambda x: 0, lambda x: 3 - x) + double(lambda x, y: x + y * y, 2, 4, lambda x: 0, lambda x: x - 1))
over("x^2+y^2+z^2", "Ball[{0,0,0},1]", "x,y,z", 4 * mp.pi / 5)
over("z^2", "Sphere[{0,0,0},2]", "x,y,z", 4 * mp.pi * 16 / 3)
over("x y z", "Cuboid[{0,0,0},{1,2,3}]", "x,y,z", h(1) / 2 * 2 * h(9) / 2)
over("z", "Cone[{{0,0,0},{0,0,3}},2]", "x,y,z", mp.quad(lambda z: z * mp.pi * (2 * (1 - z / 3)) ** 2, [0, 3]))
over("x^2", "Cylinder[{{0,0,0},{0,0,2}},1]", "x,y,z", mp.pi / 2)
over("x", "ImplicitRegion[x^2<y<x,{x,y}]", "x,y", double(lambda x, y: x, 0, 1, lambda x: x * x, lambda x: x))
over("1", "RegionDifference[Disk[{0,0},2],Disk[{0,0},1]]", "x,y", 3 * mp.pi)
over("x+y", "Circle[{1,2},3]", "x,y", 18 * mp.pi)
over("x y", "Line[{{0,0},{3,4}}]", "x,y", h(20))
over("x", "Tetrahedron[{{0,0,0},{1,0,0},{0,2,0},{0,0,3}}]", "x,y,z", h(1) / 4)

part("Quadrature in several variables, with many digits, and of functions of the table")
quad2 = lambda f, a, b, c, d: mp.quad(f, [a, b], [c, d])
line("NIntegrate[Cos[x y],{x,0,1},{y,0,2}]", quad2(lambda x, y: C(x * y), 0, 1, 0, 2))
line("NIntegrate[Exp[-x^2-y^2],{x,-Infinity,Infinity},{y,-Infinity,Infinity}]", mp.pi)
line("NIntegrate[Sqrt[x+y],{x,0,1},{y,0,x}]", double(lambda x, y: mp.sqrt(x + y), 0, 1, lambda x: 0, lambda x: x), 1e-8)
line("NIntegrate[1/(1+x+y+z),{x,0,1},{y,0,1},{z,0,1}]", mp.quad(lambda x, y: L((2 + x + y) / (1 + x + y)), [0, 1], [0, 1]))
line("NIntegrate[BesselJ[1,x],{x,0,30}]", 1 - mp.besselj(0, 30))
line("NIntegrate[BesselJ[0,x]^2,{x,0,5}]", mp.quad(lambda x: mp.besselj(0, x) ** 2, [0, 2, 5]))
mp.mp.dps = 50
for q, v in [("NIntegrate[Exp[-x^2],{x,0,1},WorkingPrecision->30]", mp.sqrt(mp.pi) / 2 * mp.erf(1)),
             ("NIntegrate[Exp[Sin[x]],{x,0,2},WorkingPrecision->30]", mp.quad(lambda x: X(S(x)), [0, 1, 2])),
             ("NIntegrate[Log[x]/(1+x^3),{x,0,1},WorkingPrecision->25]", mp.quad(lambda x: L(x) / (1 + x**3), [0, 1])),
             ("NIntegrate[Exp[-x]/(1+x^4),{x,0,Infinity},WorkingPrecision->25]", mp.quad(lambda x: X(-x) / (1 + x**4), [0, 2, 10, inf])),
             ("x/.FindRoot[x^3==2,{x,1},WorkingPrecision->30]", mp.cbrt(2)),
             ("x/.FindRoot[Cos[x]==x,{x,1},WorkingPrecision->40]", mp.findroot(lambda x: C(x) - x, 1))]:
    line(f"10^20 (({q})-Rationalize[{mp.nstr(v, 12)},0])", (v - h(mp.nstr(v, 12))) * h(10) ** 20, 1e-3)
mp.mp.dps = 30
part("Zeros and slow sums")
line("t/.FindRoot[Zeta[1/2+I t],{t,21}]", mp.zetazero(2).imag)
line("x/.FindRoot[x^2+2x+5,{x,I}]", mp.mpc(-1, 2))
line("x/.FindRoot[x^3+x+1,{x,1+I}]", mp.findroot(lambda x: x**3 + x + 1, 1 + 1j))
line("x/.FindRoot[Exp[x]==x,{x,I}]", mp.findroot(lambda x: X(x) - x, mp.mpc(0.3, 1.3)))
line("x/.FindRoot[ArcTan[x]==1,{x,1,0,3}]", mp.tan(1))
line("x/.FindRoot[Tan[x]==x,{x,4.4,4,4.6}]", mp.findroot(lambda x: mp.tan(x) - x, 4.49))
line("x/.FindRoot[BesselJ[0,x],{x,2,2.5}]", mp.besseljzero(0, 1))
line("NSum[1/(n^2+Sqrt[n]),{n,1,Infinity}]", mp.nsum(lambda n: 1 / (n * n + mp.sqrt(n)), [1, inf], method="e"))
line("NSum[(-1)^n/Sqrt[n+1],{n,0,Infinity}]", mp.nsum(lambda n: (-1) ** n / mp.sqrt(n + 1), [0, inf]))
line("NSum[Log[n]/n^(3/2),{n,1,Infinity}]", -mp.zeta(1.5, derivative=1))
line("NSum[1/(n Log[n]^2),{n,2,Infinity}]", h("2.10974280123689197447925719754"), 1e-6)
line("NSum[(-1)^n Log[n]/n,{n,1,Infinity}]", mp.nsum(lambda n: (-1) ** n * L(n) / n, [1, inf]))
part("Differential equations with other conditions, against scipy and closed forms")
from scipy.integrate import solve_bvp  # noqa: E402
from scipy.interpolate import BSpline  # noqa: E402
from scipy.optimize import minimize  # noqa: E402


def edges(f, bc, a, b, at, guess=(0.0, 0.0)):
    xs = np.linspace(a, b, 41)
    s = solve_bvp(f, bc, xs, np.outer(guess, np.ones(41)), tol=1e-10, max_nodes=200000)
    assert s.success
    return s.sol(at)[0]


line("NDSolveValue[{y''[x]==-Exp[y[x]],y[0]==0,y[1]==0},y[0.5],{x,0,1}]", edges(lambda x, y: [y[1], -np.exp(y[0])], lambda p, q: [p[0], q[0]], 0, 1, 0.5), 1e-7)
line("NDSolveValue[{y''[x]==y[x]^3-x,y'[0]==0,y[2]==1},y[1],{x,0,2}]", edges(lambda x, y: [y[1], y[0] ** 3 - x], lambda p, q: [p[1], q[0] - 1], 0, 2, 1.0, (1.0, 0.0)), 1e-7)
line("NDSolveValue[{y''[x]+y[x]==0,y[0]+y'[0]==1,y[1]==0},y[0.25],{x,0,1}]", mp.sin(0.75) / (mp.sin(1) - mp.cos(1)), 1e-7)
line("NDSolveValue[{x'[t]==y[t],y'[t]==-x[t],x[0]==0,x[1]==1},x[0.5],{t,0,1}]", mp.sin(0.5) / mp.sin(1), 1e-7)
line("NDSolveValue[{y'[t]==-y[t-1],y[t/;t<=0]==1},y[2],{t,0,2}]", -0.5, 1e-7)
line("NDSolveValue[{y'[t]==-y[t-1],y[t/;t<=0]==1},y[3],{t,0,4}]", mp.mpf(1) - 3 + mp.mpf(4) / 2 - mp.mpf(1) / 6, 1e-7)


def late(f, past, gap, t1, n=4000):  # a delay by steps of Runge and Kutta, with a cubic between the points
    h_, y, s = gap / n, past(0.0), [past(-gap + k * gap / n / 2) for k in range(2 * n + 1)]
    for k in range(int(round(t1 / gap * n))):
        a = s[2 * k:2 * k + 3]
        k1 = f(y, a[0]); k2 = f(y + h_ / 2 * k1, a[1]); k3 = f(y + h_ / 2 * k2, a[1]); k4 = f(y + h_ * k3, a[2])
        new = y + h_ / 6 * (k1 + 2 * k2 + 2 * k3 + k4)
        end = f(new, s[2 * k + 2] if 2 * k + 2 < len(s) else a[2])
        s += [(y + new) / 2 + h_ / 8 * (k1 - end), new]
        y = new
    return y


line("NDSolveValue[{y'[t]==y[t-1](1-y[t]),y[t/;t<=0]==0.5},y[6],{t,0,10}]", late(lambda y, l: l * (1 - y), lambda t: 0.5, 1.0, 6.0), 1e-7)
line("NDSolveValue[{y'[t]==2y[t](1-y[t-1/2]),y[t/;t<=0]==1/10},y[5],{t,0,6}]", late(lambda y, l: 2 * y * (1 - l), lambda t: 0.1, 0.5, 5.0), 1e-7)
line("NDSolveValue[{y''[t]==-10,y[0]==5,y'[0]==0,WhenEvent[y[t]==0,y'[t]->-0.5y'[t]]},y[1.5],{t,0,1.5}]", 1.25, 1e-6)
line("NDSolveValue[{y'[t]==y[t],y[0]==1,WhenEvent[y[t]>2,y[t]->1]},y[1],{t,0,2}]", mp.e / 2, 1e-6)
line("NDSolveValue[{D[u[x,t],t]==D[u[x,t],x,x],u[x,0]==Sin[x],u[0,t]==0,u[Pi,t]==0},u[1,0.5],{x,0,Pi},{t,0,0.5}]", mp.exp(-0.5) * mp.sin(1), 1e-6)
line("NDSolveValue[{D[u[x,t],{t,2}]==4D[u[x,t],{x,2}],u[x,0]==Sin[Pi x],Derivative[0,1][u][x,0]==0,u[0,t]==0,u[1,t]==0},u[0.3,0.7],{x,0,1},{t,0,1}]", mp.cos(mp.pi * mp.mpf("1.4")) * mp.sin(mp.pi * mp.mpf("0.3")), 1e-5)
line("NDSolveValue[{D[u[t,x],t]==D[u[t,x],x,x],u[0,x]==Cos[x],Derivative[0,1][u][t,0]==0,Derivative[0,1][u][t,Pi]==0},u[1,0.5],{t,0,1},{x,0,Pi}]", mp.exp(-1) * mp.cos(0.5), 1e-6)
line("NDSolveValue[{D[u[x,t],t]==D[u[x,t],x,x]-u[x,t]+x,u[x,0]==x,u[0,t]==0,u[2,t]==2},u[1,1],{x,0,2},{t,0,1}]", 1, 1e-6)
line("NDEigenvalues[{-u''[x],DirichletCondition[u[x]==0,True]},u[x],{x,0,2},4]", [(mp.pi * k / 2) ** 2 for k in range(1, 5)], 1e-7)
line("NDEigenvalues[-u''[x]+x^2u[x],u[x],{x,-8,8},4]", [1, 3, 5, 7], 1e-7)
line("NDEigenvalues[{-u''[x]+x u[x],DirichletCondition[u[x]==0,True]},u[x],{x,0,20},3]", [-mp.airyaizero(k) for k in (1, 2, 3)], 1e-6)
part("Curves and best points")
ctrl = np.array([[0, 0], [1, 3], [3, 3], [4, 0], [5, 5.0]])
line("BSplineFunction[{{0,0},{1,3},{3,3},{4,0},{5,5}}][0.3]", list(map(float, BSpline([0, 0, 0, 0, .5, 1, 1, 1, 1], ctrl, 3)(0.3))))
line("BSplineFunction[{{0,0},{1,3},{3,3},{4,0},{5,5}},SplineDegree->2][0.6]", list(map(float, BSpline([0, 0, 0, 1 / 3, 2 / 3, 1, 1, 1], ctrl, 2)(0.6))))
s = minimize(lambda v: np.exp(v[0]) + np.exp(-2 * v[0] + v[1]) + v[1] ** 2, [0.6, 0.4], constraints=[{"type": "ineq", "fun": lambda v: v[0] + v[1] - 1}], tol=1e-14)
line("ConvexOptimization[Exp[x]+Exp[-2x+y]+y^2,{x+y>=1},{x,y},\"PrimalMinimumValue\"]", float(s.fun), 1e-7)
line("{x,y}/.ConvexOptimization[Exp[x]+Exp[y],{x+y==2},{x,y}]", [1, 1], 1e-5)
line("{x,y}/.QuadraticOptimization[x^2+y^2-4x-6y,{x+y<=3},{x,y}]", [1, 2])
line("{x,y}/.SemidefiniteOptimization[x+y,{VectorGreaterEqual[{{{x,2},{2,y}},0},{\"SemidefiniteCone\",2}]},{x,y}]", [2, 2], 1e-6)
part("Equations in a range, minima, short forms")
line("x/.Solve[Sin[x]==x/3&&x>0,x]", [mp.findroot(lambda x: mp.sin(x) - x / 3, 2.3)])
line("x/.Solve[Exp[x]==4x&&0<x<3,x]", [-mp.lambertw(-0.25).real, -mp.lambertw(-0.25, -1).real])
line("x/.Solve[x^5-x-1==0&&x>0,x]", [mp.findroot(lambda x: x**5 - x - 1, 1.2)])
line("x/.Solve[Tan[x]==x&&0<x<12,x]", [mp.findroot(lambda x: mp.sin(x) - x * mp.cos(x), g) for g in (4.49, 7.72, 10.9)])
line("First[Minimize[x Log[x],x]]", -1 / mp.e)
line("First[Minimize[{x^2+y^2,x+2y==5},{x,y}]]", 5)
line("Limit[HarmonicNumber[n]-Log[n],n->Infinity]", mp.euler)
line("SeriesCoefficient[Gamma[x],{x,0,0}]", -mp.euler)
line("SeriesCoefficient[Gamma[z],{z,-3,-1}]", -mp.mpf(1) / 6)
line("SeriesCoefficient[Zeta[s],{s,1,0}]", mp.euler)
line("PathLength[{Cos[t],Sin[t],t},{t,0,2}]", 2 * mp.sqrt(2))
line("PathLength[x^2,{x,0,1}]", mp.quad(lambda x: mp.sqrt(1 + 4 * x * x), [0, 1]))
line("FourierCoefficient[x^2,x,3]", mp.quad(lambda x: x * x * mp.exp(-3j * x), [-mp.pi, 0, mp.pi]) / (2 * mp.pi))
line("FourierSinCoefficient[x,x,4]", mp.quad(lambda x: x * mp.sin(4 * x), [0, mp.pi]) * 2 / mp.pi)
line("MellinTransform[Exp[-x^2],x,s]/.s->3", mp.quad(lambda x: x**2 * mp.exp(-x * x), [0, inf]))
line("Convolve[Exp[-x^2],Exp[-2x^2],x,y]/.y->1/2", mp.quad(lambda x: mp.exp(-x * x - 2 * (mp.mpf(1) / 2 - x) ** 2), [-inf, 0, inf]))
part("Two matrices together, factors, slow tails, whole numbers")
A, B = np.array([[1, 2], [2, 1.0]]), np.array([[2, 0], [0, 1.0]])
line("Eigenvalues[{{{1,2},{2,1}},{{2,0},{0,1}}}]", sorted(map(float, la.eigh(A, B)[0]), reverse=True))
A, B = np.array([[4, 1, 0], [1, 3, 1], [0, 1, 2.0]]), np.array([[2, 1, 0], [1, 2, 0], [0, 0, 3.0]])
line("Sort[Eigenvalues[{N[{{4,1,0},{1,3,1},{0,1,2}}],{{2,1,0},{1,2,0},{0,0,3}}}]]", list(map(float, la.eigh(A, B)[0])))
line("LinearSolve[{{2,1},{1,3}}][{1,2}]", [mp.mpf(1) / 5, mp.mpf(3) / 5])
line("Module[{q,t},{q,t}=SchurDecomposition[{{1.,2,0},{0,1,-3},{2,1,1}}];q.t.Transpose[q]]", [[1, 2, 0], [0, 1, -3], [2, 1, 1]])
line("Module[{p,h},{p,h}=HessenbergDecomposition[{{1.,2,3},{4,5,6},{7,8,10}}];p.h.Transpose[p]]", [[1, 2, 3], [4, 5, 6], [7, 8, 10]])
line("NIntegrate[1/(x Log[x]^2),{x,2,Infinity}]", 1 / mp.log(2))
line("NIntegrate[1/(x Log[x]^(3/2)),{x,3,Infinity}]", 2 / mp.sqrt(mp.log(3)), 1e-8)
line("NMinimize[x^2-3x+y^2-x y,{x,y},Integers][[1]]", min(i * i - 3 * i + j * j - i * j for i in range(-20, 20) for j in range(-20, 20)))
part("Growing terms, waves without end, periodic minima")
third = mp.mpf(1) / 3
line("Limit[(3^n+5^n)^(1/n),n->Infinity]", 5)
line("Limit[(2^n+3^n+7^n)^(1/n),n->Infinity]", 7)
line("Limit[Exp[x](Exp[1/x-Exp[-x]]-Exp[1/x]),x->Infinity]", -1)
line("Limit[x Exp[x^2]Erfc[x],x->Infinity]", 1 / mp.sqrt(mp.pi))
line("Limit[(s-1)Zeta[s],s->1]", 1)
line("Limit[BesselJ[1,x]/x,x->0]", mp.mpf(1) / 2)
line("Integrate[Cos[x^2],{x,0,Infinity}]", mp.sqrt(mp.pi / 8))
line("Integrate[Sin[x^3],{x,0,Infinity}]", mp.gamma(third) * mp.sin(mp.pi / 6) / 3)
line("Integrate[Sin[2x]/Sqrt[x],{x,0,Infinity}]", 2 * mp.quadosc(lambda x: mp.sin(2 * x * x), [0, inf], zeros=lambda n: mp.sqrt(mp.pi * n / 2)))
line("Integrate[x^(-1/3)Cos[x],{x,0,Infinity}]", mp.gamma(2 * third) * mp.cos(mp.pi / 3))
line("FourierCosTransform[Exp[-x],x,w]/.w->2", mp.sqrt(2 / mp.pi) * mp.quad(lambda x: mp.exp(-x) * mp.cos(2 * x), [0, 5, inf]))
line("FourierSinTransform[x Exp[-x],x,w]/.w->2", mp.sqrt(2 / mp.pi) * mp.quad(lambda x: x * mp.exp(-x) * mp.sin(2 * x), [0, 5, inf]))
line("MinValue[Cos[x]+Sin[x],x]", -mp.sqrt(2))
line("MaxValue[2Cos[x]+3Sin[x],x]", mp.sqrt(13))
line("MaxValue[Sin[x]Cos[x]^2,x]", max(mp.sin(mp.findroot(mp.diffun(lambda x: mp.sin(x) * mp.cos(x) ** 2), g)) * mp.cos(mp.findroot(mp.diffun(lambda x: mp.sin(x) * mp.cos(x) ** 2), g)) ** 2 for g in (0.6, 2.5, 4, 5.6)))
line("NMinValue[{(x-1)^2+(y-2)^2,x+y==1},{x,y}]", 2)
line("FindMinValue[x^4-3x,{x,1}]", -mp.mpf(9) / 4 * (mp.mpf(3) / 4) ** third)
part("Sequences that are not linear, step by step")


def steps(rule, f, start, first=0, at=(1, 2, 4)):
    a, out = mp.mpf(start[1]), {}
    for n in range(first, max(at) + 1):
        out[n] = a
        a = f(a)
    line(f"RSolveValue[{{a[n+1]=={rule},a[{first}]=={start[0]}}},a[n],n]/.n->{{{','.join(map(str, at))}}}", [out[n] for n in at])


steps("a[n]/(1+a[n])", lambda a: a / (1 + a), ("1", 1))
steps("(2a[n]+1)/(a[n]+2)", lambda a: (2 * a + 1) / (a + 2), ("0", 0))
steps("(a[n]+2)/(a[n]+1)", lambda a: (a + 2) / (a + 1), ("1", 1), 1)
steps("1/(2-a[n])", lambda a: 1 / (2 - a), ("0", 0))
steps("(a[n]-1)/(a[n]+1)", lambda a: (a - 1) / (a + 1), ("3", 3))
steps("2a[n]^2-1", lambda a: 2 * a * a - 1, ("3", 3))
steps("2a[n]^3", lambda a: 2 * a**3, ("3", 3), 1, (1, 2, 3))
steps("a[n]^2+2a[n]", lambda a: a * a + 2 * a, ("1", 1))
steps("2a[n](1-a[n])", lambda a: 2 * a * (1 - a), ("1/3", third))
steps("4a[n](1-a[n])", lambda a: 4 * a * (1 - a), ("1/3", third))
steps("a[n]^2-2", lambda a: a * a - 2, ("5/2", 2.5))
part("Whole numbers in a range, zeros of polynomials, pieces")
line("x/.Solve[Mod[x^2,11]==5&&0<=x<11,x,Integers]", [x for x in range(11) if x * x % 11 == 5])
line("{x,y}/.Solve[x^2+y^3==17&&-3<=x<=3&&-3<=y<=3,{x,y},Integers]", [[x, y] for x in range(-3, 4) for y in range(-3, 4) if x * x + y**3 == 17])
line("x^3+y^3+z^3/.First[FindInstance[x^3+y^3+z^3==36&&0<x<5,{x,y,z},Integers]]", 36)
line("x^2+y^2-z^2/.First[FindInstance[x^2+y^2==z^2&&x>0&&y>0&&z>20,{x,y,z},Integers]]", 0)
real = lambda c, lo=-1e9, hi=1e9: sum(abs(r.imag) < 1e-9 and lo <= r.real <= hi for r in np.roots(c))
line("CountRoots[x^5-3x+1,x]", real([1, 0, 0, 0, -3, 1]))
line("CountRoots[x^6-7x^3+2x-1,{x,0,3}]", real([1, 0, 0, -7, 0, 2, -1], 0, 3))
line("Norm[{{1,2},{3,4}}]", float(la.norm(np.array([[1, 2], [3, 4]]), 2)))
line("LinearSolve[N[Table[1/(i+j-1),{i,8},{j,8}],40],Table[1,{8}]]", list(mp.lu_solve(mp.matrix(8, 8) + mp.matrix([[mp.mpf(1) / (i + j + 1) for j in range(8)] for i in range(8)]), mp.ones(8, 1))))


def pieces(question, f, y0, at, breaks):
    y, t, out = np.array(y0, float), 0.0, []
    for s in sorted({*breaks, *at}):
        y = solve_ivp(f, (t + 1e-15, s - 1e-15), y, rtol=1e-12, atol=1e-13, method="DOP853").y[:, -1]
        t = s
        if s in at:
            out.append(y[0])
    line(f"DSolveValue[{question},y[x],x]/.x->{{{','.join(map(str, at))}}}", out, 1e-8)


pieces("{y'[x]==If[x<1,1,0],y[0]==0}", lambda t, y: [float(t < 1)], [0], [0.5, 2.5], [1])
pieces("{y''[x]+y[x]==Piecewise[{{1,0<=x<1}}],y[0]==0,y'[0]==0}", lambda t, y: [y[1], (t < 1) - y[0]], [0, 0], [0.5, 2.5], [1])
pieces("{y''[x]+3y'[x]+2y[x]==Piecewise[{{x,x<1},{1,x<2}},3],y[0]==0,y'[0]==1}", lambda t, y: [y[1], (t if t < 1 else 1 if t < 2 else 3) - 3 * y[1] - 2 * y[0]], [0, 1], [0.5, 1.5, 3.5], [1, 2])
part("Product logarithms, divided by x, regions by Boole, odd sums of turns")
W = lambda z, k=0: mp.lambertw(z, k).real
line("x/.Solve[x Exp[x]==2,x]", [W(2)])
line("x/.Solve[x Exp[x]==-1/5,x]", [W(-0.2, -1), W(-0.2)])
line("x/.Solve[2^x==4x,x]", [-W(-mp.log(2) / 4) / mp.log(2), 4])
line("x/.Solve[x^x==5,x]", [mp.findroot(lambda x: x * mp.log(x) - mp.log(5), 2)])
line("x/.Solve[(2x+1)Exp[-x]==1/2,x]", [mp.findroot(lambda x: (2 * x + 1) * mp.exp(-x) - 0.5, g) for g in (-0.3, 2.5)])
line("({x,y}/.NSolve[{x^2+y^2==4,Exp[x]+y==1},{x,y},Reals])", [[float(x), float(1 - mp.exp(x))] for x in (mp.findroot(lambda x: x * x + (1 - mp.exp(x)) ** 2 - 4, g) for g in (-1.8, 1))], 1e-8)
line("Integrate[(Exp[-x]-Exp[-3x])/x,{x,0,Infinity}]", mp.log(3))
line("Integrate[Exp[-2x]Sin[3x]/x,{x,0,Infinity}]", mp.atan(1.5))
line("Integrate[(1-Cos[x])Exp[-x]/x,{x,0,Infinity}]", mp.log(2) / 2)
line("Integrate[Boole[x^2+y^2<=1]Exp[-x^2-y^2],{x,-Infinity,Infinity},{y,-Infinity,Infinity}]", mp.pi * (1 - mp.exp(-1)))
line("Integrate[x Boole[y<x^2],{x,0,1},{y,0,1}]", mp.mpf(1) / 4)
line("Sum[(-1)^k/(2k+1)^3,{k,0,Infinity}]", mp.nsum(lambda k: (-1) ** int(k) / (2 * k + 1) ** 3, [0, inf]))
line("Sum[1/(3k+1)^3-1/(3k+2)^3,{k,0,Infinity}]", (mp.zeta(3, third) - mp.zeta(3, 2 * third)) / 27)
part("Close to a point, and with a small number in the equation")
line("Asymptotic[Sin[x]-x,x->0]/.x->2", -mp.mpf(8) / 6)
line("Asymptotic[n!,n->Infinity]/.n->3", mp.sqrt(6 * mp.pi) * (3 / mp.e) ** 3)
line("Asymptotic[Sqrt[x^2+x]-x,x->Infinity]", 0.5)
line("x/.AsymptoticSolve[x^3-x+e==0,x->1,{e,0,3}]/.e->1", [1 - mp.mpf(1) / 2 - mp.mpf(3) / 8 - mp.mpf(1) / 2])
line("x/.AsymptoticSolve[x==e Cos[x],x->0,{e,0,5}]/.e->2", [sum(c * 2**k for k, c in enumerate(mp.taylor(lambda e: mp.findroot(lambda x: x - e * mp.cos(x), 0), 0, 5)))], 1e-7)
part("More of polynomials and matrices, against sympy")
import sympy as sp
x = sp.Symbol("x")
line("Cyclotomic[105,x]/.x->2", int(sp.cyclotomic_poly(105, 2)))
line("Cyclotomic[30,x]/.x->3", int(sp.cyclotomic_poly(30, 3)))
d = sp.decompose(sp.expand((x**2 + 2 * x) ** 3 - 5 * (x**2 + 2 * x) + 7))
line("Length[Decompose[Expand[(x^2+2x)^3-5(x^2+2x)+7],x]]", len(d))
M = sp.Matrix([[2, -1, 3], [0, 4, 1], [5, 2, -2]])
line("Adjugate[{{2,-1,3},{0,4,1},{5,2,-2}}]", [[int(v) for v in M.adjugate().row(i)] for i in range(3)])
line("Permanent[{{2,-1,3},{0,4,1},{5,2,-2}}]", int(M.per()))
line("MatrixMinimalPolynomial[{{2,1,0},{0,2,0},{0,0,2}},x]/.x->5", 9)
A = np.array([[1, 2, 0], [0, 0, 3], [0, 0, 0.0]])
line("DrazinInverse[{{1,2,0},{0,0,3},{0,0,0}}]", [[1, 2, 6], [0, 0, 0], [0, 0, 0]])
line("Subresultants[x^3-2x+1,x^2-1,x]", [0, -1, 1])
line("Module[{u,s,v},{u,s,v}=SingularValueDecomposition[{{1,0,1},{0,1,0}}];u.s.Transpose[v]]", [[1, 0, 1], [0, 1, 0]])
line("SingularValueDecomposition[{{1,2},{3,4}}][[2,1,1]]", float(la.svdvals(np.array([[1, 2], [3, 4]]))[0]))
line("ComplexExpand[Abs[a+I b]^2]/.{a->3,b->4}", 25)
line("NLimit[(Exp[x]-1)/x,x->0]", 1)
line("ND[Exp[Sin[x]],x,1]", mp.diff(lambda x: mp.exp(mp.sin(x)), 1))
part("Series turned around and into one another, quotients, waves under a bell, letters with a sign")
n = sp.Symbol("n")
line("Normal[InverseSeries[Series[Sin[x],{x,0,7}]]]/.x->1", sp.N(sp.series(sp.asin(x), x, 0, 8).removeO().subs(x, 1), 20))
line("Normal[InverseSeries[Series[x Exp[x],{x,0,5}]]]/.x->1", sum(mp.mpf((-k) ** (k - 1)) / mp.factorial(k) for k in range(1, 6)))
line("Normal[ComposeSeries[Series[Exp[x],{x,0,4}],Series[Sin[x],{x,0,4}]]]/.x->2", sp.N(sp.series(sp.exp(sp.sin(x)), x, 0, 5).removeO().subs(x, 2), 20))
c = mp.taylor(lambda t: mp.log(1 + t) , 0, 5)
p, q = mp.pade(c, 3, 2)
line("PadeApproximant[Log[1+x],{x,0,{3,2}}]/.x->2", mp.polyval(p[::-1], 2) / mp.polyval(q[::-1], 2))
line("Integrate[Exp[-3x^2]Cos[2x],{x,-Infinity,Infinity}]", mp.quad(lambda x: mp.exp(-3 * x * x) * mp.cos(2 * x), [-inf, 0, inf]))
line("Integrate[x^2Exp[-x^2+x]Sin[3x+1],{x,-Infinity,Infinity}]", mp.quad(lambda x: x * x * mp.exp(-x * x + x) * mp.sin(3 * x + 1), [-inf, -2, 0, 2, inf]))
line("Limit[Log[x]/x^a,x->Infinity,Assumptions->a>0]", 0)
line("Limit[x^a Exp[-b x],x->Infinity,Assumptions->a>0&&b>0]", 0)
line("Limit[x-Log[Cosh[x]],x->Infinity]", mp.log(2))
line("Limit[Log[3+Exp[2x]]-2x,x->Infinity]", 0)
line("Sum[k!/(2k+1)!!,{k,0,Infinity}]", mp.pi / 2)
part("Waves that are not even, equations of lists, coefficients as arrays")
line("NIntegrate[Sin[1/x],{x,0,1}]", mp.sin(1) - mp.ci(1), 1e-8)
line("NIntegrate[Sin[x^2],{x,0,Infinity}]", mp.sqrt(mp.pi / 8), 1e-7)
line("NIntegrate[Cos[x^3],{x,0,Infinity}]", mp.gamma(third) * mp.cos(mp.pi / 6) / 3, 1e-7)
line("{x,y}/.Solve[{{1,2},{3,4}}.{x,y}=={5,6},{x,y}]", [[-4, 4.5]])
line("{x,y}/.FindRoot[{x^2+y^2==4,x y==1},{x,2},{y,0.5}]", [mp.sqrt(2 + mp.sqrt(3)), mp.sqrt(2 - mp.sqrt(3))])
line("CoefficientArrays[x^2+3x y-y+5,{x,y}]", "{5,{0,-1},{{1,3},{0,0}}}")
line("Limit[x^a Log[x],x->0,Assumptions->a>0]", 0)
part("Regions whose edges say something without words, against a count by planes")
line("Integrate[Boole[x+y+z<1],{x,0,1},{y,0,1},{z,0,1}]", mp.mpf(1) / 6)
line("Integrate[1,Element[{x,y,z},ImplicitRegion[x+y+z<3/2&&0<=x<=1&&0<=y<=1&&0<=z<=1,{x,y,z}]]]", mp.mpf(1) / 2)
line("Integrate[x,Element[{x,y,z},ImplicitRegion[x+2y+3z<2&&0<=x<=1&&0<=y<=1&&0<=z<=1,{x,y,z}]]]", sp.Rational(1, 2) * sp.integrate(sp.Integer(0), x) + sum([sp.integrate(sp.Symbol("x") * sp.integrate((2 - x - 2 * n) / 3, (n, 0, (2 - x) / 2)), (x, 0, 1))]), 1e-9)
line("Integrate[1,Element[{x,y},ImplicitRegion[x^2<y<x+2&&y<3,{x,y}]]]", mp.quad(lambda x: max(0, min(x + 2, 3) - x * x), [-1, 1, mp.sqrt(3)]))
part("Limits of powers whose base is on a known side of 1")
line("Limit[a^x,x->Infinity,Assumptions->0<a<1]", 0)
line("If[Limit[a^x,x->Infinity,Assumptions->a>1]==Infinity,1,0]", 1)
line("If[Limit[(a-1)^x,x->Infinity,Assumptions->a>2]==Infinity,1,0]", 1)
line("If[Limit[a^(2x)/x,x->Infinity,Assumptions->a>1]==Infinity,1,0]", 1)
line("Limit[x^5 a^(-x),x->Infinity,Assumptions->a>1]", 0)
part("Integrals that have a value only for some letters")
line("Integrate[a^x/3^x,{x,0,Infinity},Assumptions->0<a<3]/.a->2", 1 / mp.log(mp.mpf(3) / 2))
line("Integrate[Exp[-a x]Sin[b x]/x,{x,0,Infinity},Assumptions->a>0&&b>0]/.{a->2,b->3}", mp.atan(mp.mpf(3) / 2))
part("Residues with letters")
a, b, z = sp.symbols("a b z")
line("ResidueAt[1/(x^2+a^2)^2,{x,I a}]/.a->2", sp.N(sp.residue(1 / (z ** 2 + 4) ** 2, z, 2 * sp.I)))
line("ResidueAt[x^3/((x-a)^2(x-b)),{x,a}]/.{a->2,b->5}", sp.residue(z ** 3 / ((z - 2) ** 2 * (z - 5)), z, 2))
part("The value of a solution at a place, limits of lists, sums with Fibonacci numbers")
line("y[2]/.First[DSolve[{y'[x]==x y[x],y[0]==1},y[2],x]]", mp.exp(2))
line("y[1]/.First[DSolve[{y''[x]+4y[x]==0,y[0]==1,y'[0]==2},y[1],x]]", mp.cos(2) + mp.sin(2))
line("f[5]/.First[RSolve[{f[n]==2f[n-1]+1,f[0]==1},f[5],n]]", 63)
line("Limit[{x^2,Sin[x]/x},x->0]", [0, 1])
line("Sum[Fibonacci[k]/3^k,{k,0,Infinity}]", sum(mp.fib(k) / mp.mpf(3) ** k for k in range(300)))
line("Sum[LucasL[k]/2^k,{k,0,Infinity}]", sum((mp.fib(k - 1) + mp.fib(k + 1)) / mp.mpf(2) ** k for k in range(400)))
