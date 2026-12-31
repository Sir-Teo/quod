"""Limits, slopes, integrals, series, sums, differential equations, transforms."""
import sympy as sp
from sympy import Rational as Q, sqrt, pi, sin, cos, tan, log, exp, atan, oo, symbols, gamma, factorial, binomial, E
from make import *

x, y, z, a, b, n, k, s, u, h = symbols('x y z a b n k s t h')
N = symbols('n', integer=True, positive=True)


def limit(q, f, v, to, d='+-', truth=None, big=None):
    """By SymPy, and where a truth is given instead, by numbers near the place as well."""
    if truth is None:
        truth = sp.limit(f, v, to, d) if to not in (oo, -oo) else sp.limit(f, v, to)
    if big:
        got = big(10**6)
        assert abs(got - mp.mpf(sp.N(truth, 30))) < 1e-4 if truth not in (oo, -oo) else abs(got) > 1e6, (q, got, truth)
    exact(q, truth, 'mpmath' if big else 'sympy')


topic('limits')
limit('Limit[(1 - Cos[3 x])/x^2, x -> 0]', (1 - cos(3*x))/x**2, x, 0)
limit('Limit[(Sqrt[x + 9] - 3)/x, x -> 0]', (sqrt(x + 9) - 3)/x, x, 0)
limit('Limit[(1 + 2/x)^(3 x), x -> Infinity]', (1 + 2/x)**(3*x), x, oo)
limit('Limit[x^2 Exp[-x], x -> Infinity]', x**2*exp(-x), x, oo)
limit('Limit[1/(x - 2), x -> 2, Direction -> "FromBelow"]', 1/(x - 2), x, 2, '-')
limit('Limit[x^x, x -> 0, Direction -> "FromAbove"]', x**x, x, 0, '+')
limit('limit of (3x^2 - x)/(5x^2 + 7) as x goes to infinity', (3*x**2 - x)/(5*x**2 + 7), x, oo)
limit('Limit[(Tan[x] - x)/x^3, x -> 0]', (tan(x) - x)/x**3, x, 0)
limit('Limit[n!/3^n, n -> Infinity]', None, n, oo, truth=oo, big=lambda m: mp.exp(min(mp.loggamma(m + 1) - m*mp.log(3), 100)))
limit('Limit[5^n/n!, n -> Infinity]', None, n, oo, truth=sp.S(0), big=lambda m: mp.exp(m*mp.log(5) - mp.loggamma(m + 1)))
limit('Limit[(n!)^(1/n)/n, n -> Infinity]', None, n, oo, truth=1/E, big=lambda m: mp.exp(mp.loggamma(m + 1)/m)/m)
limit('Limit[Binomial[n, 3]/n^3, n -> Infinity]', None, n, oo, truth=Q(1, 6), big=lambda m: mp.mpf(m)*(m - 1)*(m - 2)/6/mp.mpf(m)**3)
limit('Limit[Binomial[2 n, n]/4^n Sqrt[n], n -> Infinity]', None, n, oo, truth=1/sqrt(pi), big=lambda m: mp.exp(mp.loggamma(2*m + 1) - 2*mp.loggamma(m + 1) - m*mp.log(4))*mp.sqrt(m))
limit('Limit[Gamma[x + 2]/(x^2 Gamma[x]), x -> Infinity]', None, x, oo, truth=sp.S(1), big=lambda m: mp.mpf(m)*(m + 1)/mp.mpf(m)**2)
limit('Limit[HarmonicNumber[n] - Log[n], n -> Infinity]', None, n, oo, truth=sp.EulerGamma, big=lambda m: mp.harmonic(m) - mp.log(m))
says('Limit[Sin[1/x], x -> 0]', 'does not exist || Indeterminate || no limit || -1 & 1')
says('Limit[x y/(x^2 + 2 y^2), {x, y} -> {0, 0}]', 'does not exist || Indeterminate || no limit')
exact('Limit[x^2 y/(x^2 + y^2), {x, y} -> {0, 0}]', 0, 'hand')
topic('slopes')
for q, f, v in [('D[x^2 Log[x], x]', x**2*log(x), (x,)), ('D[Sin[x]/(1 + Cos[x]), x]', sin(x)/(1 + cos(x)), (x,)), ('D[Exp[-x^2] Cos[3 x], {x, 2}]', exp(-x**2)*cos(3*x), (x, 2)), ('D[x^3 y^2 + Sin[x y], x, y]', x**3*y**2 + sin(x*y), (x, y)), ('D[x^x, x]', x**x, (x,)), ('derivative of arctan(2x)', atan(2*x), (x,))]:
    exact(q, sp.diff(f, *v))
exact('D[Integrate[Exp[-t^2], {t, 0, x^2}], x]', 2*x*exp(-x**4))
t('D[f[g[x]], x]', "says f'[g[x]] g'[x] || g'[x] f'[g[x]] || Derivative[1][f][g[x]] Derivative[1][g][x]", 'law')
says('Dt[x y^2 == 6]', 'Dt[x] & Dt[y] & y^2 & 2 x y')
exact('ImplicitD[x^2 + x y + y^2 == 7, y, x]', -(2*x + y)/(x + 2*y))
exact('ImplicitD[x^2 + y^2 == 25, y, {x, 2}]', '-(x^2 + y^2)/y^3 || -25/y^3', 'hand')
exact('Grad[x^2 y + z^3, {x, y, z}]', [2*x*y, x**2, 3*z**2])
exact('Div[{x y, y z, z x}, {x, y, z}]', x + y + z)
exact('Curl[{y z, x^2, z x}, {x, y, z}]', [0, y - z, 2*x - z])
exact('Laplacian[x^3 y + y^4, {x, y}]', 6*x*y + 12*y**2)
exact('DifferenceQuotient[x^2 - 4 x, {x, h}]', 2*x + h - 4)
exact('D[Abs[x], x] /. x -> -7', -1)
topic('antiderivatives')
for q, f in [('Integrate[x^2 Sin[x], x]', x**2*sin(x)), ('Integrate[1/(x^2 + 6 x + 13), x]', 1/(x**2 + 6*x + 13)), ('Integrate[(3 x + 2)/(x^2 (x + 1)), x]', (3*x + 2)/(x**2*(x + 1))),
             ('Integrate[Sqrt[4 - x^2], x]', sqrt(4 - x**2)), ('Integrate[Exp[2 x] Cos[3 x], x]', exp(2*x)*cos(3*x)), ('Integrate[1/(1 + Exp[x]), x]', 1/(1 + exp(x))),
             ('Integrate[Log[x]^2, x]', log(x)**2), ('Integrate[Sin[x]^3 Cos[x]^2, x]', sin(x)**3*cos(x)**2), ('Integrate[x ArcTan[x], x]', x*atan(x)), ('Integrate[1/(x^4 + 1), x]', 1/(x**4 + 1)), ('integrate x*sqrt(x+1) dx', x*sqrt(x + 1)), ('Integrate[1/(2 + Cos[x]), x]', 1/(2 + cos(x)))]:
    slope(q, f)
says('Integrate[Exp[-x^2], x]', 'Erf[x] || erf(x)')
says('integral of exp(x^2) in elementary functions', 'no elementary || not elementary || cannot be written || Erfi || no antiderivative')
topic('integrals between bounds')
for q, f, lo, hi in [('Integrate[x^3 - 2 x, {x, 1, 3}]', x**3 - 2*x, 1, 3), ('Integrate[1/(1 + x^2), {x, -Infinity, Infinity}]', 1/(1 + x**2), -oo, oo), ('Integrate[x^2 Exp[-3 x], {x, 0, Infinity}]', x**2*exp(-3*x), 0, oo), ('Integrate[Exp[-2 x^2], {x, -Infinity, Infinity}]', exp(-2*x**2), -oo, oo), ('Integrate[Abs[x - 1], {x, 0, 4}]', sp.Abs(x - 1), 0, 4), ('Integrate[Sin[x]^2, {x, 0, Pi}]', sin(x)**2, 0, pi)]:
    v = sp.integrate(f, (x, lo, hi)); num = sp.lambdify(x, f, 'mpmath'); assert abs(mp.quad(num, {oo: [-30, 0, 30], pi: [0, mp.pi]}.get(hi, [lo, 1, hi]) if lo != 0 or hi != oo else [0, 1, 40]) - mp.mpf(sp.N(v, 30))) < 0.07, q
    exact(q, v)
for q, f, lo, hi, v in [('Integrate[Log[Cos[x]], {x, 0, Pi/2}]', lambda v: mp.log(mp.cos(v)), 0, mp.pi/2, -pi*log(2)/2), ('Integrate[x/(Exp[x] - 1), {x, 0, Infinity}]', lambda v: v/mp.expm1(v) if v else mp.mpf(1), 0, mp.inf, pi**2/6),
                        ('Integrate[Sin[x]/x, {x, 0, Infinity}]', None, 0, 0, pi/2), ('Integrate[Log[x]/(1 + x^2), {x, 0, 1}]', lambda v: mp.log(v)/(1 + v*v), 0, 1, -sp.Catalan), ('Integrate[1/(1 + x^5), {x, 0, Infinity}]', lambda v: 1/(1 + v**5), 0, mp.inf, pi/5/sin(pi/5)), ('Integrate[Cos[x]/(x^2 + 4), {x, -Infinity, Infinity}]', None, 0, 0, pi/2*exp(-2))]:
    if f:
        assert abs(mp.quad(f, [lo, 1, 5, 30, hi] if hi == mp.inf else [lo, hi]) - mp.mpf(sp.N(v, 25))) < 1e-9, q
    exact(q, v, 'mpmath' if f else 'sympy')
assert abs(mp.quadosc(lambda v: mp.sinc(v), [0, mp.inf], omega=1) - mp.pi/2) < 1e-15 and abs(2*mp.quadosc(lambda v: mp.cos(v)/(v*v + 4), [0, mp.inf], omega=1) - mp.pi/2*mp.exp(-2)) < 1e-12
says('Integrate[1/x^2, {x, -1, 1}]', 'diverges || Infinity || does not converge || infinite')
says('Integrate[1/x, {x, -1, 2}, PrincipalValue -> True]', 'Log[2] || ln(2) || log(2)')
exact('Integrate[x^2 y, {x, 0, 2}, {y, 0, x}]', sp.integrate(x**2*y, (y, 0, x), (x, 0, 2)))
exact('Integrate[x^2 + y^2, Element[{x, y}, Disk[{0, 0}, 2]]]', 8*pi); assert sp.integrate(x**3*2*pi, (x, 0, 2)) == 8*pi
exact('Integrate[Exp[-a x], {x, 0, Infinity}, Assumptions -> a > 0]', 1/a)
exact('area between y = x^2 and y = 2x + 3', sp.integrate(2*x + 3 - x**2, (x, -1, 3)))
exact('volume when y = sqrt(x) from 0 to 4 is rotated about the x axis', 8*pi)
exact('ArcLength[{3 Cos[t], 3 Sin[t]}, {t, 0, Pi/2}]', 3*pi/2)
topic('series')
for q, f, at, order in [('Series[Exp[x] Sin[x], {x, 0, 5}]', exp(x)*sin(x), 0, 5), ('Series[Log[1 + x]/x, {x, 0, 3}]', log(1 + x)/x, 0, 3), ('Series[1/Sin[x], {x, 0, 3}]', 1/sin(x), 0, 3), ('Series[Sqrt[x], {x, 4, 2}]', sqrt(x), 4, 2)]:
    v = sp.series(f, x, at, order + 1).removeO()
    exact('Normal[' + q + ']', v)
exact('Normal[Series[BesselJ[1, x], {x, 0, 5}]]', x/2 - x**3/16 + x**5/384); assert abs(mp.besselj(1, .1) - (mp.mpf('.1')/2 - mp.mpf('.001')/16 + mp.mpf('1e-5')/384)) < 1e-10
exact('Normal[Series[1/(1 - x y), {x, 0, 2}, {y, 0, 2}]]', 1 + x*y + x**2*y**2, 'hand')
exact('SeriesCoefficient[Cos[x]^2, {x, 0, 6}]', sp.series(cos(x)**2, x, 0, 7).coeff(x, 6))
says('SeriesCoefficient[1/(1 - 3 x), {x, 0, n}]', '3^n', 'law')
topic('sums and products')
for q, v, num in [('Sum[1/(k (k + 3)), {k, 1, Infinity}]', Q(11, 18), lambda: mp.nsum(lambda i: 1/(i*(i + 3)), [1, mp.inf])), ('Sum[k^2/3^k, {k, 1, Infinity}]', Q(3, 2), lambda: mp.nsum(lambda i: i**2/mp.mpf(3)**i, [1, mp.inf])), ('Sum[1/k^4, {k, 1, Infinity}]', pi**4/90, lambda: mp.zeta(4)), ('Sum[(-1)^(k + 1)/k, {k, 1, Infinity}]', log(2), lambda: mp.log(2)), ('Sum[1/k!, {k, 0, Infinity}]', E, lambda: mp.e), ('Sum[Zeta[2 k] - 1, {k, 1, Infinity}]', Q(3, 4), lambda: mp.nsum(lambda i: mp.zeta(2*i) - 1, [1, mp.inf])), ('Product[1 - 1/k^2, {k, 2, Infinity}]', Q(1, 2), lambda: mp.nprod(lambda i: 1 - 1/i**2, [2, mp.inf])), ('Product[1 + 1/(k^2 + k), {k, 1, Infinity}]', sp.cosh(pi*sqrt(3)/2)/pi, lambda: mp.nprod(lambda i: 1 + 1/(i*i + i), [1, mp.inf]))]:
    assert abs(num() - mp.re(mp.mpmathify(sp.N(v, 30)))) < 1e-12, (q, num(), sp.N(v))
    exact(q, v, 'mpmath')
exact('Sum[k^3, {k, 1, n}]', n**2*(n + 1)**2/4)
exact('Sum[k Binomial[n, k], {k, 0, n}]', n*2**(n - 1))
exact('Sum[Cos[k x], {k, 1, 3}]', cos(x) + cos(2*x) + cos(3*x))
says('SumConvergence[1/(k Log[k]), k]', 'False || diverges')
holds('SumConvergence[(x - 1)^n/n^2, n]', '0 <= x <= 2')
t('Sum[(-1)^k (k + 1), {k, 0, Infinity}, Regularization -> "Abel"]', 'exact 1/4', 'hand')
topic('differential and difference equations')


def ode(q, f, eq, init=()):
    """f is put back into the equation here."""
    assert all(abs(sp.N(eq(f).subs(x, Q(p, 7)))) < 1e-12 for p in (3, 5, 9)), q
    assert all(sp.simplify(sp.diff(f, x, d).subs(x, at) - v) == 0 for d, at, v in init), q
    t(q, f'roots {{{{y[x] -> {code(f)}}}}}', 'sympy')


ode("DSolve[{y'[x] == -2 y[x] + 6, y[0] == 1}, y[x], x]", 3 - 2*exp(-2*x), lambda f: f.diff(x) + 2*f - 6, [(0, 0, 1)])
ode("DSolve[{y''[x] + 4 y[x] == 0, y[0] == 1, y'[0] == 2}, y[x], x]", cos(2*x) + sin(2*x), lambda f: f.diff(x, 2) + 4*f, [(0, 0, 1), (1, 0, 2)])
ode("DSolve[{y'[x] == x y[x], y[0] == 3}, y[x], x]", 3*exp(x**2/2), lambda f: f.diff(x) - x*f, [(0, 0, 3)])
ode("DSolve[{y'[x] == y[x]^2, y[0] == 1/2}, y[x], x]", 1/(2 - x), lambda f: f.diff(x) - f**2, [(0, 0, Q(1, 2))])
ode("DSolve[{y''[x] - y[x] == x, y[0] == 0, y'[0] == 0}, y[x], x]", (exp(x) - exp(-x))/2 - x, lambda f: f.diff(x, 2) - f - x, [(0, 0, 0), (1, 0, 0)])
ode("DSolve[{x^2 y''[x] - 2 y[x] == 0, y[1] == 3, y'[1] == 0}, y[x], x]", x**2 + 2/x, lambda f: x**2*f.diff(x, 2) - 2*f, [(0, 1, 3), (1, 1, 0)])
ode("DSolve[{y'[x] + y[x]/x == x y[x]^2, y[1] == 1/2}, y[x], x]", 1/(x*(3 - x)), lambda f: f.diff(x) + f/x - x*f**2, [(0, 1, Q(1, 2))])
ode("DSolve[{y'[x] == y[x] Tan[x], y[0] == 4}, y[x], x]", 4/cos(x), lambda f: f.diff(x) - f*tan(x), [(0, 0, 4)])
ode("DSolve[{y''[x] == -y[x], y[0] == 0, y[Pi/2] == 3}, y[x], x]", 3*sin(x), lambda f: f.diff(x, 2) + f, [(0, 0, 0), (0, pi/2, 3)])
t("DSolve[{x'[t] == y[t], y'[t] == -x[t], x[0] == 1, y[0] == 0}, {x[t], y[t]}, t]", 'roots {{x[t] -> Cos[t], y[t] -> -Sin[t]}}', 'hand')
says("DSolve[x^2 y''[x] + x y'[x] + (x^2 - 4) y[x] == 0, y[x], x]", 'BesselJ[2, x] & BesselY[2, x]', 'law')
says("DSolve[y''[x] == x y[x], y[x], x]", 'AiryAi[x] & AiryBi[x]', 'law')
t('RSolve[{a[n + 1] == 3 a[n] - 4, a[0] == 5}, a[n], n]', 'roots {{a[n] -> 2 + 3^(n + 1)}}', 'hand')
t('RSolve[{a[n + 2] == a[n + 1] + 6 a[n], a[0] == 2, a[1] == 1}, a[n], n]', 'roots {{a[n] -> 3^n + (-2)^n}}', 'hand')
t('RSolve[{a[n + 1] == b[n], b[n + 1] == a[n], a[0] == 1, b[0] == 1}, {a[n], b[n]}, n]', 'roots {{a[n] -> 1, b[n] -> 1}}', 'hand')
t("DSolve[{D[u[x, t], t] == D[u[x, t], x], u[x, 0] == Sin[x]}, u[x, t], {x, t}]", 'roots {{u[x, t] -> Sin[x + t]}}', 'hand')
topic('transforms')
tt = sp.symbols('t', positive=True); ss = sp.symbols('s', positive=True)
for q, f in [('LaplaceTransform[t^2 Exp[-3 t], t, s]', tt**2*exp(-3*tt)), ('LaplaceTransform[Sin[2 t], t, s]', sin(2*tt))]:
    exact(q, sp.laplace_transform(f, tt, ss, noconds=True))
exact('InverseLaplaceTransform[1/(s^2 + 2 s + 5), s, t]', 'Exp[-t] Sin[2 t]/2', 'hand')
exact('LaplaceTransform[UnitStep[t - 2], t, s]', 'Exp[-2 s]/s', 'hand')
exact('FourierTransform[Exp[-3 Abs[t]], t, w]', '3 Sqrt[2/Pi]/(9 + w^2)', 'hand')
exact('FourierSinCoefficient[x, x, n]', '-2 (-1)^n/n', 'hand')
says('FourierTrigSeries[x, x, 2]', '2 Sin[x] & Sin[2 x]')
exact('ZTransform[3^n, n, z]', z/(z - 3))
exact('MellinTransform[Exp[-2 x], x, s]', 'Gamma[s]/2^s', 'hand')
exact('Convolve[Exp[-x^2], Exp[-x^2], x, y]', 'Sqrt[Pi/2] Exp[-y^2/2]', 'hand'); assert abs(mp.quad(lambda v: mp.exp(-v**2 - (mp.mpf('.7') - v)**2), [-mp.inf, mp.inf]) - mp.sqrt(mp.pi/2)*mp.exp(-mp.mpf('.49')/2)) < 1e-20
exact('GeneratingFunction[n^2, n, x]', x*(1 + x)/(1 - x)**3)
topic('places in the plane, and residues')
exact('Residue[Exp[z]/(z - 1)^2, {z, 1}]', E)
exact('Residue[Gamma[z], {z, -3}]', Q(-1, 6), 'law')
exact('Residue[Exp[2/z], {z, 0}]', 2, 'hand')
exact('FrenetSerretSystem[{Cos[t], Sin[t], t}, t][[1, 1]]', Q(1, 2), 'law')
says('critical points of x^3 - 12x + 1', 'x = -2 & x = 2 || -2 & 2')
says('tangent line to y = x^3 at x = 2', 'y = 12 x - 16')
exact('average value of x^2 on [0, 6]', 12)
says('inflection points of x^4 - 6x^2', 'x = -1 & x = 1 || (-1, -5) & (1, -5) || -1 & 1')
