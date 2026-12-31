"""Roots, smallest values, integrals, sums and differential equations as numbers."""
import itertools
import sympy as sp
from make import *

topic('roots')
close('FindRoot[Cos[x] == x^2, {x, 1}]', mp.findroot(lambda v: mp.cos(v) - v*v, .8))
close('FindRoot[x + Log[x] == 4, {x, 3}]', mp.findroot(lambda v: v + mp.log(v) - 4, 3))
close('FindRoot[x Exp[x] == 2000, {x, 4}]', mp.lambertw(2000).real)
p = mp.findroot(lambda u, v: [u*u + v*v - 5, mp.exp(u) - v - 1], (1, 1.9))
t('FindRoot[{x^2 + y^2 == 5, Exp[x] - y == 1}, {{x, 1}, {y, 2}}]', f'roots(1e-6) {{{{x -> {code(p[0])}, y -> {code(p[1])}}}}}', 'mpmath')
close('FindRoot[Zeta[1/2 + I t], {t, 21}]', mp.zetazero(2).imag)
close('FindRoot[x^2 + 2 x + 5, {x, I}]', '-1 + 2 I || -1 - 2 I', 'hand')
refuse('FindRoot[1/(x + 2), {x, 1}]', 'law')
refuse('FindRoot[Exp[-x] , {x, 3}]', 'law')
refuse('FindRoot[Erf[x] - 1, {x, 1}]', 'law')
close('FindRoot[ArcTan[x] == 1, {x, 1, 0, 3}]', mp.tan(1))
digits('FindRoot[x^3 == 2, {x, 1}, WorkingPrecision -> 30][[1, 2]]', lambda: mp.cbrt(2), 30)
X = sp.Symbol('x')
r = sorted([complex(i) for i in sp.Poly(X**5 - 2*X + 3).nroots(20)], key=lambda c: (c.real, c.imag))
t('NSolve[x^5 - 2 x + 3 == 0, x]', 'roots(1e-6) {' + ', '.join(f'{{x -> {mp.nstr(mp.mpf(i.real), 14)} + ({mp.nstr(mp.mpf(i.imag), 14)}) I}}' for i in r) + '}', 'sympy')
topic('smallest and largest values')
f = lambda v: v*v + 8*mp.sin(4*v)
grid = min((f(mp.mpf(i)/200), mp.mpf(i)/200) for i in range(-1000, 1001))[1]
at = mp.findroot(lambda v: 2*v + 32*mp.cos(4*v), grid)
t('NMinimize[x^2 + 8 Sin[4 x], x]', f'close {{{code(f(at))}, {{x -> {code(at)}}}}}', 'mpmath')
at = mp.findroot(lambda v: mp.exp(v) - 2*(2 - v), .5)
t('NMinimize[{Exp[x] + y^2, x + y == 2}, {x, y}]', f'close {{{code(mp.exp(at) + (2 - at)**2)}, {{x -> {code(at)}, y -> {code(2 - at)}}}}}', 'mpmath')
says('NMinimize[{5 a + 8 b, 3 a + 7 b >= 40, a >= 0, b >= 0, Element[a | b, Integers]}, {a, b}]', str(min(5*i + 8*j for i in range(30) for j in range(30) if 3*i + 7*j >= 40)), 'python')
at = mp.findroot(lambda v: mp.diff(lambda w: w*mp.cos(w), v), 3.4)
t('FindMinimum[x Cos[x], {x, 3}]', f'close {{{code(at*mp.cos(at))}, {{x -> {code(at)}}}}}', 'mpmath')
t('FindMaximum[x^2 Exp[-x], {x, 1.5}]', f'close {{{code(4*mp.exp(-2))}, {{x -> 2}}}}', 'mpmath')
t('FindMinimum[{(x - 1)^2 + 2, x >= 3}, {x, 5}]', 'close {6, {x -> 3}}', 'hand')
close('FindArgMin[(x - 2)^4 + x, {x, 1}]', '{' + code(2 - mp.cbrt(mp.mpf(1)/4)) + '}', tol='1e-4')
t('LinearProgramming[{-2, -5}, {{1, 1}, {1, 3}}, {{8, -1}, {15, -1}}]', 'exact {9/2, 7/2}', 'hand'); assert all(-2*4.5 - 5*3.5 <= -2*a - 5*b + 1e-9 for a, b in ((0, 5), (8, 0), (4.5, 3.5), (0, 0)))
t('QuadraticOptimization[x^2 + y^2 - 4 x - 6 y, {x + y <= 3}, {x, y}]', 'close {x -> 1, y -> 2}', 'hand')
t('SemidefiniteOptimization[x + y, {VectorGreaterEqual[{{{x, 2}, {2, y}}, 0}, {"SemidefiniteCone", 2}]}, {x, y}]', 'close(1e-4) {x -> 2, y -> 2}', 'hand')
t('ConvexOptimization[Exp[x] + Exp[y], {x + y == 2}, {x, y}]', 'close(1e-4) {x -> 1, y -> 1}', 'hand')
V, W = (12, 9, 15, 7, 11), (4, 3, 6, 2, 5)
bst = max((sum(a*b for a, b in zip(m, V)), m) for m in itertools.product((0, 1), repeat=5) if sum(a*b for a, b in zip(m, W)) <= 10)
says('knapsack with weights 4, 3, 6, 2, 5, values 12, 9, 15, 7, 11 and capacity 10', str(bst[0]), 'python')
topic('integrals and sums')
# The sum to 4000, the integral after it and the first two corrections of Euler and Maclaurin
h = lambda n: 1/(n*n + mp.sqrt(n))
tail = mp.fsum(h(mp.mpf(n)) for n in range(1, 4000)) + mp.quad(h, [4000, 40000, mp.inf]) + h(mp.mpf(4000))/2 - mp.diff(h, 4000)/12
for q, v in [('NIntegrate[Sin[x^2], {x, 0, 4}]', mp.quad(lambda v: mp.sin(v*v), [0, 1, 2, 3, 4])), ('NIntegrate[Exp[-x] Sqrt[x], {x, 0, Infinity}]', mp.sqrt(mp.pi)/2), ('NIntegrate[Log[x] Sin[x], {x, 0, 1}]', mp.quad(lambda v: mp.log(v)*mp.sin(v), [0, 1])),
             ('NIntegrate[Cos[x y], {x, 0, 1}, {y, 0, 2}]', mp.quad(lambda u: mp.sin(2*u)/u if u else 2, [0, 1])), ('NIntegrate[1/(1 + x^2 + y^2), Element[{x, y}, Disk[]]]', mp.pi*mp.log(2)), ('NIntegrate[BesselJ[1, x], {x, 0, 30}]', 1 - mp.besselj(0, 30)),
             ('NIntegrate[Cos[2000 x] x, {x, 0, 1}]', mp.sin(2000)/2000 + (mp.cos(2000) - 1)/mp.mpf(2000)**2), ('NIntegrate[Sin[x]/x, {x, 0, Infinity}]', mp.pi/2), ('NIntegrate[1/Sqrt[Abs[x - 1/3]], {x, 0, 1}]', 2*mp.sqrt(mp.mpf(1)/3) + 2*mp.sqrt(mp.mpf(2)/3)),
             ('NSum[1/n^(3/2), {n, 1, Infinity}]', mp.zeta(1.5)), ('NSum[1/(n^2 + Sqrt[n]), {n, 1, Infinity}]', tail), ('NProduct[1 + 1/n^3, {n, 1, Infinity}]', mp.cosh(mp.pi*mp.sqrt(3)/2)/mp.pi)]:
    close(q, v)
assert abs(mp.nprod(lambda n: 1 + 1/n**3, [1, mp.inf]) - mp.cosh(mp.pi*mp.sqrt(3)/2)/mp.pi) < 1e-15
digits('NIntegrate[Exp[-x^2], {x, 0, 1}, WorkingPrecision -> 30]', lambda: mp.sqrt(mp.pi)/2*mp.erf(1), 30)
topic('differential equations as numbers')
mp.mp.dps = 25
close("y[2] /. First[NDSolve[{y'[x] == Sin[x y[x]], y[0] == 1}, y, {x, 0, 2}]]", mp.odefun(lambda x, y: mp.sin(x*y), 0, 1)(2), tol='1e-5')
close("NDSolveValue[{y''[x] + 0.1 y'[x] + Sin[y[x]] == 0, y[0] == 1, y'[0] == 0}, y[3], {x, 0, 3}]", mp.odefun(lambda x, y: [y[1], -mp.mpf('.1')*y[1] - mp.sin(y[0])], 0, [1, 0])(3)[0], tol='1e-5')
close("{x[2], y[2]} /. First[NDSolve[{x'[t] == x[t] (2 - y[t]), y'[t] == y[t] (x[t] - 1), x[0] == 1, y[0] == 1}, {x, y}, {t, 0, 2}]]", list(mp.odefun(lambda s, v: [v[0]*(2 - v[1]), v[1]*(v[0] - 1)], 0, [1, 1])(2)), tol='1e-5')
close("ParametricNDSolveValue[{y'[x] == -k y[x], y[0] == 3}, y[2], {x, 0, 2}, {k}][0.5]", 3*mp.exp(-1), tol='1e-5')
g = lambda s: mp.odefun(lambda x, y: [y[1], -mp.exp(y[0])], 0, [0, s])(1)[0]
s0 = mp.findroot(lambda s: g(s), (.5, .6), tol=1e-15)
close("y[0.5] /. First[NDSolve[{y''[x] == -Exp[y[x]], y[0] == 0, y[1] == 0}, y, {x, 0, 1}]]", mp.odefun(lambda x, y: [y[1], -mp.exp(y[0])], 0, [0, s0])(mp.mpf('.5'))[0], tol='1e-5')
close("y[2] /. First[NDSolve[{y'[t] == -y[t - 1], y[t /; t <= 0] == 1}, y, {t, 0, 2}]]", mp.mpf('-.5'), 'hand', tol='1e-5')
T = mp.sqrt(2*5/mp.mpf(10)); v1 = mp.sqrt(2*10*5)*mp.mpf('.5')
close("y[1.5] /. First[NDSolve[{y''[t] == -10, y[0] == 5, y'[0] == 0, WhenEvent[y[t] == 0, y'[t] -> -0.5 y'[t]]}, y, {t, 0, 1.5}]]", v1*(1.5 - T) - 5*(1.5 - T)**2, 'hand', tol='1e-5')
close("NDSolveValue[{D[u[x, t], t] == D[u[x, t], x, x], u[x, 0] == Sin[x], u[0, t] == 0, u[Pi, t] == 0}, u[1, 0.5], {x, 0, Pi}, {t, 0, 0.5}]", mp.exp(-.5)*mp.sin(1), 'hand', tol='1e-3')
says("NDEigenvalues[{-u''[x], DirichletCondition[u[x] == 0, True]}, u[x], {x, 0, Pi}, 3]", '1.0 & 4.0 & 9.0 || {1, 4, 9}', 'law')
topic('data between points')
close('Interpolation[{{0, 0}, {1, 1}, {2, 8}, {3, 27}}][1.5]', '3.375', 'hand')
close('Interpolation[{{0, 1}, {2, 5}, {4, 3}}, InterpolationOrder -> 1][3]', 4, 'hand')
close('ListInterpolation[{1, 4, 9, 16, 25}][2.5]', 6.25, 'hand')
close('BSplineFunction[{{0, 0}, {1, 3}, {3, 3}, {4, 0}}][0.5]', '{2, 2.25}', 'hand')
t("f = Interpolation[{{0, 0}, {1, 1}, {2, 8}, {3, 27}}]; f'[2.]", 'close 12', 'hand')
mp.mp.dps = 40
