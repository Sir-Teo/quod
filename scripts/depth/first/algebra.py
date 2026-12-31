"""Equations, inequalities, polynomials, rewriting."""
import sympy as sp
from sympy import Rational as Q, sqrt, pi, sin, cos, log, symbols
from make import *

x, y, z, a, b, c, n, k, s, u = symbols('x y z a b c n k s u')


def solve(q, e, v=x, dom=sp.S.Complexes, by='sympy'):
    r = sp.solveset(e, v, dom)
    assert isinstance(r, sp.FiniteSet), (q, r)
    roots(q, [{str(v): i} for i in r], by)


topic('equations with one unknown')
solve('Solve[3 x^2 - 7 x + 2 == 0, x]', 3*x**2 - 7*x + 2)
solve('Solve[x^3 - 6 x^2 + 10 x - 4 == 0, x]', x**3 - 6*x**2 + 10*x - 4)
solve('Solve[x^4 + 5 x^2 + 4 == 0, x]', x**4 + 5*x**2 + 4)
solve('solve 5(x - 2) = 2x + 11', 5*(x - 2) - 2*x - 11)
roots('Solve[Sqrt[2 x + 3] == x, x]', [{'x': 3}]); assert sqrt(2*3 + 3) == 3 and sp.solve(x**2 - 2*x - 3) == [-1, 3]
solve('Solve[Abs[2 x - 5] == 9, x, Reals]', sp.Abs(2*x - 5) - 9, dom=sp.S.Reals)
roots('Solve[x Exp[x] == 5, x, Reals]', [{'x': mp.lambertw(5).real}], 'mpmath')
roots('Solve[2^x == 3^(x - 1), x, Reals]', [{'x': log(3)/log(Q(3, 2))}]); assert abs(2**2.7095112913514545 - 3**1.7095112913514545) < 1e-9
solve('Solve[Log[x] + Log[x - 3] == Log[10], x]', x - 5)
assert sp.simplify(log(5) + log(2) - log(10)) == 0
roots('Solve[Cos[2 x] == Sin[x] && 0 <= x < 2 Pi, x]', [{'x': pi/6}, {'x': 5*pi/6}, {'x': 3*pi/2}])
assert all(sp.simplify(cos(2*v) - sin(v)) == 0 for v in (pi/6, 5*pi/6, 3*pi/2))
roots('Solve[2 Sin[x]^2 == 1 && 0 < x < Pi, x]', [{'x': pi/4}, {'x': 3*pi/4}])
solve('Solve[(x + 1)/(x - 2) == 4, x]', x - 3)
roots('Solve[x^2 == a^2 + 2 a b + b^2, x]', [{'x': a + b}, {'x': -a - b}])
roots('Solve[x^3 == 8, x, Reals]', [{'x': 2}])
t('Solve[x^2 + 1 == 0, x, Reals]', 'says {} || no real || no solution || no solutions', 'hand')
close('solve x^5 - x - 2 = 0 for real x', mp.findroot(lambda v: v**5 - v - 2, 1.3))
topic('several equations')
roots('Solve[{4 x - 3 y == 11, 2 x + 5 y == -1}, {x, y}]', [{'x': 2, 'y': -1}]); assert 8 + 3 == 11 and 4 - 5 == -1
roots('Solve[{x + y == 5, x y == 4}, {x, y}]', [{'x': 1, 'y': 4}, {'x': 4, 'y': 1}])
roots('Solve[{x + y + z == 6, x - y + 2 z == 5, 3 x + y - z == 2}, {x, y, z}]', [{'x': sp.linsolve([x+y+z-6, x-y+2*z-5, 3*x+y-z-2], x, y, z).args[0][0], 'y': sp.linsolve([x+y+z-6, x-y+2*z-5, 3*x+y-z-2], x, y, z).args[0][1], 'z': sp.linsolve([x+y+z-6, x-y+2*z-5, 3*x+y-z-2], x, y, z).args[0][2]}])
roots('Solve[{x^2 + y^2 == 13, x + y == 5}, {x, y}]', [{'x': 2, 'y': 3}, {'x': 3, 'y': 2}])
roots('Solve[{a x + b y == 1, x - y == 0}, {x, y}]', [{'x': 1/(a + b), 'y': 1/(a + b)}])
v = [mp.findroot(lambda p, q: [p**3 + q - 3, p + q**2 - 3], g) for g in ((1.2, 1.3), (1.6, -1.1))]
assert all(abs(p[0]**3 + p[1] - 3) < 1e-20 and abs(p[0] + p[1]**2 - 3) < 1e-20 for p in v)
e = sp.Poly(sp.expand((3 - x**3)**2 + x - 3), x); assert len(e.nroots(30)) == 6 and sum(bool(abs(sp.im(i)) < 1e-12) for i in e.nroots(30)) == 2
roots('NSolve[{x^3 + y == 3, x + y^2 == 3}, {x, y}, Reals]', [{'x': p[0], 'y': p[1]} for p in v], 'mpmath')
topic('whole numbers and special domains')
sol = [(i, j) for i in range(1, 40) for j in range(1, 40) if 4*i + 7*j == 61]
roots('Solve[4 x + 7 y == 61 && x > 0 && y > 0, {x, y}, Integers]', [{'x': i, 'y': j} for i, j in sol], 'python')
sol = [(i, j) for i in range(-60, 61) for j in range(-60, 61) if i*i - j*j == 45 and i > 0 and j > 0]
roots('Solve[x^2 - y^2 == 45 && x > 0 && y > 0, {x, y}, Integers]', [{'x': i, 'y': j} for i, j in sol], 'python')
t('Reduce[10 x + 15 y == 7, {x, y}, Integers]', 'says False || no whole || no integer || none', 'hand')
roots('Solve[x^2 == 2, x, Modulus -> 7]', [{'x': 3}, {'x': 4}], 'python'); assert [i for i in range(7) if i*i % 7 == 2] == [3, 4]
t('FindInstance[x + y == 11 && x y == 24, {x, y}, Integers]', 'roots {{x -> 3, y -> 8}} || {{x -> 8, y -> 3}}', 'hand')
topic('inequalities and cases')
holds('Reduce[x^2 - 4 x > 5, x]', 'x < -1 || x > 5')
holds('Reduce[(x - 1)/(x + 3) >= 2, x, Reals]', '-7 <= x < -3')
holds('Reduce[Abs[x - 2] < 3, x, Reals]', '-1 < x < 5')
holds('solve x^3 < 4x', 'x < -2 || 0 < x < 2')
holds('Reduce[Exp[x] > 5, x, Reals]', 'x > Log[5]')
holds('Reduce[Cos[x] > 1/2 && -Pi < x < Pi, x, Reals]', '-Pi/3 < x < Pi/3')
holds('Reduce[Exists[x, x^2 + b x + 9 == 0], Reals]', 'b <= -6 || b >= 6')
holds('Resolve[ForAll[x, x^2 + c x + 1 > 0], Reals]', '-2 < c < 2')
holds('Reduce[y > x^2 && y < x + 2, {x, y}, Reals]', 'y > x^2 && y < x + 2')
holds('FunctionDomain[Log[4 - x^2], x]', '-2 < x < 2')
holds('FunctionDomain[Sqrt[3 x - 1]/(x - 2), x]', 'x >= 1/3 && x != 2')
holds('FunctionRange[x/(1 + x^2), x, y]', '-1/2 <= y <= 1/2')
t('Eliminate[{x == 2 t + 1, y == t^2 - 3}, t]', 'says (x - 1)^2 || x^2 - 2 x - 4 y || x^2 - 2*x - 4*y - 11 || -11 - 2 x + x^2 - 4 y', 'hand')
topic('polynomials')
says('Factor[x^4 - 13 x^2 + 36]', 'x - 2 & x + 2 & x - 3 & x + 3', 'sympy'); assert sp.expand((x - 2)*(x + 2)*(x - 3)*(x + 3)) == x**4 - 13*x**2 + 36
says('Factor[6 x^2 y - 9 x y^2 + 2 x - 3 y]', '2 x - 3 y & 3 x y + 1', 'sympy'); assert sp.expand((2*x - 3*y)*(3*x*y + 1)) == 6*x**2*y - 9*x*y**2 + 2*x - 3*y
exact('PolynomialGCD[x^4 - 1, x^3 - 2 x^2 + x - 2]', x**2 + 1); assert sp.gcd(x**4 - 1, x**3 - 2*x**2 + x - 2) == x**2 + 1
exact('PolynomialQuotientRemainder[2 x^3 + 3 x - 1, x^2 + 2, x]', list(sp.div(2*x**3 + 3*x - 1, x**2 + 2, x)))
exact('Resultant[x^2 - 3 x + a, x - 5, x]', sp.resultant(x**2 - 3*x + a, x - 5, x))
exact('Discriminant[x^3 - 4 x + 2, x]', sp.discriminant(x**3 - 4*x + 2, x))
exact('Discriminant[x^3 + 2 x + 5, x, Modulus -> 13]', sp.discriminant(x**3 + 2*x + 5, x) % 13)
exact('CoefficientList[(2 x - 1)^4, x]', sp.Poly((2*x - 1)**4, x).all_coeffs()[::-1])
exact('MinimalPolynomial[Sqrt[5] - Sqrt[2], x]', sp.minimal_polynomial(sqrt(5) - sqrt(2), x))
exact('ToRadicals[Root[#^4 - 14 #^2 + 9 &, 4]]', sqrt(5) + sqrt(2)); assert sp.expand((sqrt(5) + sqrt(2))**4 - 14*(sqrt(5) + sqrt(2))**2 + 9) == 0
t('GroebnerBasis[{x - t^2, y - t^3 + 1}, {x, y}, {t}]', 'says x^3 - y^2 - 2 y - 1 || y^2 + 2 y + 1 - x^3 || -1 + x^3 - 2 y - y^2 || 1 - x^3 + 2 y + y^2', 'sympy')
assert sp.expand((u**2)**3 - (u**3 - 1)**2 - 2*(u**3 - 1) - 1) == 0
exact('InterpolatingPolynomial[{{0, 1}, {1, 4}, {3, 10}, {4, 25}}, x]', sp.interpolate([(0, 1), (1, 4), (3, 10), (4, 25)], x))
t('SymmetricReduction[x^2 + y^2, {x, y}, {p, q}]', 'exact {p^2 - 2 q, 0}', 'hand')
topic('rewriting')
exact('Apart[(5 x + 1)/((x - 1) (x + 2)), x]', 2/(x - 1) + 3/(x + 2)); assert sp.simplify(2/(x-1) + 3/(x+2) - (5*x+1)/((x-1)*(x+2))) == 0
exact('Together[1/(x - 1) - 1/(x + 1)]', 2/(x**2 - 1))
exact('Simplify[(x^3 - 27)/(x^2 + 3 x + 9)]', x - 3)
exact('Simplify[Sin[x]^4 - Cos[x]^4]', -cos(2*x))
exact('Simplify[a^2 + b, a^2 + b == 8]', 8, 'hand')
exact('FullSimplify[Gamma[n + 3]/Gamma[n + 1]]', (n + 1)*(n + 2))
exact('FullSimplify[ArcTan[x] + ArcTan[1/x], x > 0]', pi/2)
exact('Refine[Sqrt[x^2 y^4], x < 0 && y > 0]', -x*y**2)
exact('PowerExpand[Sqrt[x^2 y^6]]', x*y**3)
says('TrigExpand[Sin[x + y]]', 'Cos[y] Sin[x] + Cos[x] Sin[y] || Sin[x] Cos[y] + Cos[x] Sin[y] || cos(y) sin(x) + cos(x) sin(y)')
says('TrigReduce[Cos[x]^3]', 'Cos[3 x] & Cos[x]'); assert sp.simplify(cos(x)**3 - (3*cos(x) + cos(3*x))/4) == 0
exact('ComplexExpand[Re[(x + I y)^3], {}]', x**3 - 3*x*y**2)
exact('RootReduce[(1 + Sqrt[3])^2 - 2 Sqrt[3]]', 4)
exact('Expand[(x + 2 y)^3]', sp.expand((x + 2*y)**3))
says('Collect[a x^2 + b x + 3 x^2 - 5 x, x]', '(a + 3) x^2 || (3 + a) x^2 || x^2 (a + 3) || x^2 (3 + a)')
says('is (a + b)^3 = a^3 + b^3', 'no || false || 8 & 2', 'hand')
says('expand (3x - 2)(x + 4) with steps', 'steps & 3 x^2 + 10 x - 8')
topic('largest and smallest values, exactly')
best('Minimize[x^2 - 6 x + 2 y^2, {x, y}]', -9, x=3, y=0)
best('Maximize[{x y, 2 x + y == 12}, {x, y}]', 18, x=3, y=6)
best('Minimize[x Log[x], x]', '-1/E', x='1/E')
best('Maximize[{5 x + 4 y, 6 x + 4 y <= 24 && x + 2 y <= 6 && x >= 0 && y >= 0}, {x, y}]', 21, x=3, y='3/2')
m = min(5*i + 3*j for i in range(20) for j in range(20) if 4*i + 3*j >= 19)
w = [(i, j) for i in range(20) for j in range(20) if 4*i + 3*j >= 19 and 5*i + 3*j == m]
assert len(w) == 1
best('Minimize[{5 x + 3 y, 4 x + 3 y >= 19 && x >= 0 && y >= 0}, {x, y}, Integers]', m, 'python', x=w[0][0], y=w[0][1])
t('Minimize[x^2 + a x + 1, x]', 'says 1 - a^2/4 || (4 - a^2)/4', 'hand')
