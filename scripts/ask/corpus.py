"""Writes tests/ask/*.tsv: questions as people type them, with answers worked out here and not by Quod.

Run it with SymPy 1.14 and mpmath:  python scripts/ask/corpus.py
Every truth is computed by SymPy or mpmath in this file, or is a plain fact written down by hand. The rules are explained
in crates/quod-ask/tests/corpus.rs."""
import datetime as dt
import os
import statistics as st
from fractions import Fraction as F

import mpmath as mp
import sympy as sp
from sympy import (E, I, Rational as Q, Sum, acos, asin, atan, binomial, cos, diff, exp, factor, factorial, gcd,
                   integrate, limit, log, oo, pi, simplify, sin, sqrt, tan)

mp.mp.dps = 30
x, y, z, t, k, n, a, b, c, h, r = sp.symbols('x y z t k n a b c h r')
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'tests', 'ask')
files, seen = {}, {}
here = None


def begin(name, title):
    global here
    here = files.setdefault(name, [f'# {title}', '# Written by scripts/ask/corpus.py. Change it there.'])


def part(title):
    here.append(f'# --- {title}')


def ask(q, rule, truth=''):
    q = q.replace('\n', '\\n')
    assert q not in seen, q
    seen[q] = 1
    here.append(f'{q}\t{rule}\t{truth}')


def code(e):
    return sp.mathematica_code(sp.nsimplify(e) if isinstance(e, (int, F)) else sp.sympify(e)).replace('\n', '')


def V(q, e, soft=''):
    ask(q, soft + 'value', code(e))


def R(q, roots, soft=''):
    ask(q, soft + 'roots', '{' + ', '.join(code(r) for r in roots) + '}')


def S(q, var, eq, soft=''):
    """The real solutions of eq = 0, by SymPy."""
    s = sp.solveset(eq, var, sp.S.Reals)
    assert isinstance(s, sp.FiniteSet) or s is sp.S.EmptySet, (q, s)
    R(q, sorted(s, key=float), soft)


def N(q, v, unit='', soft=''):
    """A number that the page may round: it has to be right in every digit it shows."""
    ask(q, soft + 'near', f'{mp.nstr(mp.mpf(sp.N(v, 25)) if isinstance(v, sp.Basic) else mp.mpf(v.numerator) / v.denominator if isinstance(v, (F, int)) else mp.mpf(v), 20, min_fixed=-60, max_fixed=30)} {unit}'.strip())


def T(q, t, soft=''):
    ask(q, soft + 'text', t)


def H(q, t, soft=''):
    ask(q, soft + 'has', t)


def no(q):
    ask(q, 'declines')


begin('school', 'School arithmetic, fractions, percentages and rounding.')
part('arithmetic as it is typed')
V('12.5 x 8', 100)
V('144 / 12 = ?', 12)
V('17 × 23', 17 * 23)
V('7 plus 5', 12)
V('what is 9 times 7', 63)
V('100 minus 37', 63)
V('84 divided by 7', 12)
V('3 + 4 * 2', 11)
V('(3 + 4) * 2', 14)
V('2^10', 1024)
V('2**10', 1024)
V('1,234 + 4,321', 5555)
V('5 squared', 25)
V('4 cubed', 64)
V('2 to the power of 8', 256)
V('3 to the 4th power', 81)
V('10 - 2 - 3', 5)
V('-3^2', -9)
V('(-3)^2', 9)
V('2^3^2', 512)
V('6/2(1+2)', 9)
V('1/2 + 1/3', Q(5, 6))
V('3/4 - 1/6', Q(7, 12))
V('2/3 times 9/4', Q(3, 2))
V('2/3 divided by 4/5', Q(5, 6))
V('1 1/2 + 2 1/4', Q(15, 4))
V('0.1 + 0.2', Q(3, 10))
V('half of 90', 45)
V('double 35', 70)
V('a third of 81', 27)
V('three quarters of 200', 150)
V('sum of 3, 5 and 9', 17)
V('product of 4 and 25', 100)
V('difference between 90 and 35', 55)
V('what is 15 + 27?', 42)
V('calculate 13*17', 221)
V('5!', 120)
V('10 factorial', factorial(10))
V('|−7|', 7)
V('absolute value of -12', 12)
V('17 mod 5', 2)
V('remainder of 100 divided by 7', 100 % 7)
V('sqrt 144', 12)
V('square root of 2.25', Q(3, 2))
V('cube root of 27', 3)
V('4th root of 81', 3)
V('√(16+9)', 5)
V('sqrt 50 simplified', 5 * sqrt(2))
V('simplify sqrt(72)', 6 * sqrt(2))
V('rationalize 1/sqrt(2)', sqrt(2) / 2)
H('table of 7', '7, 14, 21')
part('fractions, decimals, rounding')
V('0.375 as a fraction', Q(3, 8))
V('0.333... as a fraction', Q(1, 3))
V('0.1666... as a fraction', Q(1, 6))
V('convert 0.05 to a fraction', Q(1, 20))
N('7/8 as a decimal', Q(7, 8))
V('simplify 18/24', Q(3, 4))
V('reduce 100/250', Q(2, 5))
T('17/5 as a mixed number', '3 2/5')
V('2 3/4 as an improper fraction', Q(11, 4))
T('round 3.14159 to 2 decimals', '3.14')
T('round 2.71828 to 3 decimal places', '2.718')
T('round 1234 to the nearest hundred', '1200')
T('round 4567 to 2 significant figures', '4600')
T('round 0.004567 to 2 significant figures', '0.0046')
T('round pi to 4 decimal places', '3.1416')
T('round 2.5 to the nearest whole number', '3')
T('which is bigger 3/4 or 5/7', '3/4 > 5/7 || 3/4')
V('average of 3/4 and 1/2', Q(5, 8))
part('percentages and ratios')
V('what is 15% of 80', 12)
V('15 percent of 80', 12)
V('20% of 45', 9)
H('30 is what percent of 120', '25%')
H('what percent of 50 is 8', '16%')
H('3/8 as a percentage', '37.5%')
H('0.62 as a percent', '62%')
V('80 increased by 25%', 100)
V('80 decreased by 25%', 60)
V('200 minus 15%', 170)
H('percent change from 80 to 100', '25%')
H('percentage decrease from 250 to 200', '20%')
H('simplify the ratio 18:24', '3:4 || 3 : 4')
H('divide 60 in the ratio 2:3', '24')
V('35% as a fraction', Q(7, 20))
V('45 is 30% of what', 150)
part('large, small and written numbers')
H('3.2e5 in scientific notation', '3.2 × 10^5')
H('0.00045 in scientific notation', '4.5 × 10^-4')
H('123 in words', 'one hundred twenty-three || one hundred and twenty-three')
H('2024 in roman numerals', 'MMXXIV')
H('MCMXCIV as a number', '1994')
V('XIV + VI', 20, '?')
T('255 in binary', '11111111')
T('255 in hexadecimal', 'FF')
V('1011 binary to decimal', 11)
V('0xFF in decimal', 255)
T('100 in base 7', '202')
V('two hundred and five', 205, '?')

begin('numbers', 'Number theory and exact large numbers.')
part('primes and factors')
H('is 97 prime', 'Yes')
H('is 91 prime', 'No')
H('is 1 a prime number', 'No')
H('is 2^61-1 prime', 'Yes')
H('is 561 prime?', 'No')
H('factor 360', '2^3')
H('prime factorization of 2024', '2^3')
H('prime factors of 1001', '7')
V('gcd of 48 and 180', gcd(48, 180))
V('gcf of 24 and 36', 12)
V('hcf of 56 and 98', 14)
V('lcm of 4, 6 and 10', 60)
V('least common multiple of 12 and 18', 36)
V('next prime after 100', sp.nextprime(100))
V('10th prime', sp.prime(10))
V('100th prime number', sp.prime(100))
V('number of divisors of 360', sp.divisor_count(360))
H('divisors of 28', '1, 2, 4, 7, 14, 28')
V('sum of divisors of 28', sp.divisor_sigma(28))
V('phi(36)', sp.totient(36), '?')
V('euler phi of 100', sp.totient(100), '?')
V('how many primes below 100', sp.primepi(100))
H('is 28 a perfect number', 'Yes')
H('is 144 a square number', 'Yes')
H('is 7 even or odd', 'odd')
part('large numbers')
V('number of digits of 2^1000', len(str(2**1000)))
V('how many digits does 100! have', len(str(sp.factorial(100))))
V('last digit of 7^100', pow(7, 100, 10))
V('last two digits of 3^50', pow(3, 50, 100))
V('2^100', 2**100)
V('20!', factorial(20))
V('30th fibonacci number', sp.fibonacci(30))
V('fibonacci 50', sp.fibonacci(50))
V('7^222 mod 13', pow(7, 222, 13))
V('inverse of 3 mod 11', pow(3, -1, 11))
V('sum of the digits of 12345', 15)
V('sum of the first 100 integers', 5050)
V('sum of the first 20 odd numbers', 400)
V('sum from k=1 to 10 of k^2', 385)
V('1+2+3+...+50', 1275, '?')
part('sequences')
H('2, 5, 8, 11 next term', '14')
H('next number in 3, 6, 12, 24', '48')
H('1, 4, 9, 16, 25 what comes next', '36')
H('1, 1, 2, 3, 5, 8, 13', '21')
V('10th term of 2, 5, 8, 11', 2 + 9 * 3)
V('nth term of 5, 9, 13, 17', 4 * n + 1)
V('10th term of 3, 6, 12, 24', 3 * 2**9)
V('sum of the geometric series 1 + 1/2 + 1/4 + ...', 2)
part('powers, roots and logarithms')
V('log base 2 of 64', 6)
V('log_2(32)', 5)
V('log 1000', log(1000))
V('ln e^3', 3)
V('ln(1)', 0)
N('ln 10', log(10))
N('e^2', exp(2))
N('pi to 10 digits', pi)
N('sqrt(2) to 20 digits', sqrt(2))
N('golden ratio', (1 + sqrt(5)) / 2)
V('8^(2/3)', 4)
V('16^(-1/2)', Q(1, 4))
V('i^2', -1)
V('(2+3i)(1-i)', sp.expand((2 + 3 * I) * (1 - I)))
V('|3+4i|', 5)
V('conjugate of 2-5i', 2 + 5 * I, '?')
V('(1+i)^8', 16)
T('x-3', 'x - 3')
V('binary 1010', 10)

begin('algebra', 'Algebra: rewriting, equations, inequalities, systems, functions.')
part('rewriting')
V('x^2 + 2x + 1 factor', (x + 1)**2)
V('factor x^2-5x+6', (x - 2) * (x - 3))
V('factorise 6x^2 + 7x - 3', factor(6 * x**2 + 7 * x - 3))
V('factorize x^3 - 27', factor(x**3 - 27))
V('expand (x+3)(x-5)', sp.expand((x + 3) * (x - 5)))
V('expand (2x-1)^3', sp.expand((2 * x - 1)**3))
V('multiply out (a+b)^2', a**2 + 2 * a * b + b**2, '?')
V('simplify 3(x+2) - 2(x-1)', x + 8)
V('simplify (x^2-1)/(x-1)', x + 1)
V('simplify x^3 * x^4', x**7)
V('collect like terms 3x + 2y - x + 5y', 2 * x + 7 * y, '?')
V('if x = 3 what is 2x^2 - 5', 13)
V('evaluate 3x^2 - 2x + 1 at x = -2', 17)
V('2a + 3b when a=4 and b=5', 23)
V('partial fractions of 1/(x^2-1)', 1 / (x**2 - 1))
V('divide x^3 - 1 by x - 1', x**2 + x + 1, '?')
T('complete the square x^2+6x+2', '(x + 3)^2 - 7')
T('complete the square 2x^2 - 8x + 1', '2*(x - 2)^2 - 7')
V('discriminant of 2x^2 + 3x - 5', 49)
V('degree of x^5 - 3x^2 + 1', 5)
V('coefficient of x^3 in (1+x)^7', 35)
V('f(x) = x^2 + 1, find f(3)', 10)
V('inverse of f(x) = 3x - 6', (x + 6) / 3)
V('composition of f(x)=x^2 and g(x)=x+1', (x + 1)**2, '?')
part('equations')
R('solve 2x+3=7 step by step', [2])
R('solve for x: 5x - 7 = 3x + 9', [8])
R('3(x-2)=2x+5', [11])
R('x/4 = 9', [36])
R('x^2 = 49', [-7, 7])
S('solve x^2 - 5x + 6 = 0', x, x**2 - 5 * x + 6)
S('x^2+4x+1=0', x, x**2 + 4 * x + 1)
S('solve 2x^2 = 3x + 2', x, 2 * x**2 - 3 * x - 2)
S('solve x^3 - 6x^2 + 11x - 6 = 0', x, x**3 - 6 * x**2 + 11 * x - 6)
S('solve x^4 - 5x^2 + 4 = 0', x, x**4 - 5 * x**2 + 4)
R('solve x^2 + 1 = 0', [I, -I])
R('solve |x-3| = 5', [-2, 8])
R('solve sqrt(x+1) = 3', [8])
R('solve 1/x = 4', [Q(1, 4)])
R('solve 2^x = 32', [5])
R('solve 3^x = 20', [log(20) / log(3)])
R('solve log(x) = 2', [E**2], '?')
R('solve ln x = 1', [E])
R('solve (x+1)/(x-2) = 4', [3])
R('find x if 7x = 91', [13])
R('what is x if x + 12 = 30', [18])
R('0.5x + 1.5 = 4', [5])
R('solve 4(x+1) = 4x + 9', [], '?')
R('roots of x^2 - 2', [sqrt(2), -sqrt(2)])
R('zeros of x^2 - 9', [3, -3])
H('solve x^5 - x - 1 = 0', mp.nstr(mp.findroot(lambda u: u**5 - u - 1, 1.2), 10))
H('solve x + y = 10, x - y = 2', 'x = 6')
H('solve 2x + 3y = 12 and x - y = 1', 'x = 3')
H('solve the system 3x + y = 5; x + 2y = 5', 'y = 2')
H('x + y + z = 6, x - y = 0, z = 2', 'x = 2')
V('solve v = u + a t for a', (sp.Symbol('v') - sp.Symbol('u')) / t)
H('solve A = pi r^2 for r', 'Sqrt')
part('inequalities and extremes')
T('solve 2x + 3 > 7', 'x > 2')
T('x^2 < 9', '-3 < x < 3 || x > -3 and x < 3')
T('solve x^2 >= 4', 'x <= -2 or x >= 2')
T('-2x < 6', 'x > -3')
T('solve (x-1)/(x+2) > 0', 'x < -2 or x > 1')
H('|x - 1| <= 2', '-1 <= x <= 3')
V('minimum of x^2 - 4x + 7', 3)
V('maximum of -x^2 + 6x', 9)
V('maximise x(10 - x)', 25)
V('minimize x + 1/x for x > 0', 2)
V('minimum of x^2 + y^2 subject to x + y = 1', Q(1, 2))
part('functions')
H('domain of sqrt(x-1)', 'x >= 1')
H('domain of 1/(x-2)', 'x != 2')
H('domain of ln x', 'x > 0')
H('range of x^2 + 1', 'y >= 1')
H('vertex of x^2 - 4x + 3', '(2, -1)')
H('asymptotes of (2x+1)/(x-3)', 'x = 3')
H('is x^3 odd or even', 'odd')
H('is x^2 + x even', 'neither || No')
H('period of sin 2x', 'Pi')
H('axis of symmetry of x^2 + 6x + 1', 'x = -3')
part('matrices and vectors')
V('[[1,2],[3,4]] * [[0,1],[1,0]]', sp.Matrix([[2, 1], [4, 3]]))
V('determinant of [[1,2],[3,4]]', -2)
V('determinant of [[2,0,1],[1,3,2],[1,1,1]]', sp.Matrix([[2, 0, 1], [1, 3, 2], [1, 1, 1]]).det())
V('inverse of [[2,1],[1,1]]', sp.Matrix([[2, 1], [1, 1]]).inv())
V('transpose of [[1,2,3],[4,5,6]]', sp.Matrix([[1, 4], [2, 5], [3, 6]]))
H('eigenvalues of [[2,1],[1,2]]', '3')
V('rank of [[1,2],[2,4]]', 1)
V('trace of [[1,2],[3,4]]', 5)
part('sets')
H('is {1,2} a subset of {1,2,3}', 'Yes')
V('how many subsets does {1,2,3,4} have', 16)

begin('calculus', 'Derivatives, integrals, limits, series and differential equations.')
part('derivatives')
def D(q, e, soft=''): V(q, diff(e, x), soft)
D('derivative of x^3', x**3)
D('derivative of x^2 sin x', x**2 * sin(x))
D('d/dx ln(x^2+1)', log(x**2 + 1))
D('differentiate e^(2x)', exp(2 * x))
D('derivative of 1/x', 1 / x)
D('derivative of sqrt(x)', sqrt(x))
D('derivative of tan x', tan(x))
D('derivative of x^x', x**x)
D('derivative of (x^2+1)/(x-1)', (x**2 + 1) / (x - 1))
D('derivative of arctan(x)', atan(x))
D('derivative of sin(x)^2', sin(x)**2)
D('derivative of sin^2 x', sin(x)**2)
D('what is the derivative of 5x^4 - 2x', 5 * x**4 - 2 * x)
D('derivitive of cos x', cos(x))
V('derivative of x^2 at 3', 6)
V('derivative of sin x at 0', 1)
V('slope of x^3 at x = 2', 12, '?')
V('second derivative of x^4', 12 * x**2)
V('third derivative of sin x', -cos(x))
V("f(x) = x^3, f'(x)", 3 * x**2, '?')
V("f'(2) for f(x) = x^3 - x", 11, '?')
V('partial derivative of x^2 y with respect to x', 2 * x * y)
V('partial derivative of x^2 y^3 with respect to y', 3 * x**2 * y**2)
T('gradient of x^2 + y^2', '{2*x, 2*y}')
H('tangent line to x^2 at x = 1', '2*x - 1')
H('tangent to y = x^3 at x = 2', '12*x - 16')
H('normal to y = x^2 at x = 1', '-x/2 + 3/2 || (3 - x)/2 || 3/2 - x/2')
H('critical points of x^3 - 3x', '(1, -2)')
H('inflection points of x^3 - 3x^2', '(1, -2)')
part('integrals')
V('integral of x^2', x**3 / 3)
V('integrate x^2 dx', x**3 / 3)
V('integrate cos x', sin(x))
V('integral of 1/x', log(x), '?')
V('antiderivative of e^(3x)', exp(3 * x) / 3)
V('integrate x e^x', (x - 1) * exp(x))
V('integral of x sin x', sin(x) - x * cos(x))
V('integral of ln x', x * log(x) - x)
V('∫ 2x dx', x**2)
V('integral of 1/(1+x^2)', atan(x))
V('integrate sec(x)^2', tan(x))
V('integral of sin(x)^2', x / 2 - sin(2 * x) / 4)
V('integral of x^2 from 0 to 3', 9)
V('integrate sin x from 0 to pi', 2)
V('integral from 0 to 1 of x^3', Q(1, 4))
V('integral of e^(-x) from 0 to infinity', 1)
V('integral of 1/x^2 from 1 to infinity', 1)
V('integral of e^(-x^2) from -infinity to infinity', sqrt(pi))
V('integral of 1/x from 1 to e', 1)
V('integral of sqrt(1-x^2) from -1 to 1', pi / 2)
V('integrate x^2 y from x = 0 to 2', Q(8, 3) * y, '?')
N('integral of sin(x^2) from 0 to 1', mp.quad(lambda u: mp.sin(u**2), [0, 1]))
N('integral of e^(-x^2) from 0 to 1', sqrt(pi) * sp.erf(1) / 2)
V('integral of sin(x)/x from 0 to infinity', pi / 2)
no('integral of 1/x from -1 to 1')
no('integrate 1/x^2 from -1 to 1')
V('area between y=x and y=x^2', Q(1, 6))
V('area under x^2 from 0 to 2', Q(8, 3))
V('area between x^2 and 2x', Q(4, 3))
V('volume of revolution of y = x from 0 to 1 about the x axis', pi / 3)
V('arc length of y = x^(3/2) from 0 to 4', integrate(sqrt(1 + 9 * x / 4), (x, 0, 4)))
V('average value of x^2 from 0 to 3', 3)
part('limits')
V('limit of sin x / x as x goes to 0', 1)
V('lim x->0 (1-cos x)/x^2', Q(1, 2))
V('limit of (1+1/n)^n as n -> infinity', E)
V('limit of (x^2-4)/(x-2) as x approaches 2', 4)
V('limit of 1/x as x goes to infinity', 0)
V('limit of (3x^2+1)/(2x^2-5) as x -> infinity', Q(3, 2))
V('limit as x approaches 0 of tan(x)/x', 1)
V('limit of x ln x as x -> 0+', 0, '?')
no('limit of sin(1/x) as x -> 0')
no('limit of |x|/x as x -> 0')
part('sums and series')
V('sum of 1/k^2 from k=1 to infinity', pi**2 / 6)
V('sum of 1/2^k for k from 0 to infinity', 2)
V('sum of 1/k! from k=0 to infinity', E)
V('sum of k from 1 to n', n * (n + 1) / 2)
V('sum of k^2 from k=1 to n', n * (n + 1) * (2 * n + 1) / 6)
V('sum of k^3 for k = 1 to 10', 3025)
V('sum of (-1)^(k+1)/k from k=1 to infinity', log(2))
H('does the harmonic series converge', 'iverge', '?')
H('does the sum of 1/n^2 converge', 'onverge', '?')
H('sum of 1/n from n=1 to infinity', 'diverges')
V('product of k from 1 to 6', 720, '?')
H('taylor series of e^x', 'x^2/2')
H('taylor series of sin x at 0 to order 5', 'x^5/120')
H('maclaurin series of cos x', 'x^2/2')
part('differential equations and transforms')
H("y' = y", 'E^x')
H('solve dy/dx = 2x', 'x^2')
H("y'' + y = 0", 'Sin[x]')
H("solve y' = y, y(0) = 3", '3*E^x')
H("y'' - 3y' + 2y = 0", 'E^(2*x)')
H("solve y' + 2y = 0 with y(0)=5", '5')
V('laplace transform of t^2', 2 / sp.Symbol('s')**3)
V('laplace transform of e^(-3t)', 1 / (sp.Symbol('s') + 3))
V('inverse laplace transform of 1/(s^2+1)', sin(t))
H('solve the recurrence a(n) = 2a(n-1), a(0) = 1', '2^n')
H('fourier series of x', 'Sin')
part('shape of a curve, several integrals, power series')
H('where is x^3 - 3x increasing', 'Increasing: x < -1 or x > 1')
H('on which intervals is x^2 decreasing', 'Decreasing: x < 0')
H('intervals of increase of ln x', 'Increasing: x > 0')
H('concavity of x^3', 'Curves downward (concave): x < 0')
V('double integral of x*y over x from 0 to 1 and y from 0 to 2', integrate(x * y, (x, 0, 1), (y, 0, 2)))
V('double integral of x + y for x from 0 to 1 and y from 0 to x', integrate(x + y, (y, 0, x), (x, 0, 1)))
V('triple integral of x y z over x from 0 to 1, y from 0 to 2, z from 0 to 3', integrate(x * y * z, (x, 0, 1), (y, 0, 2), (z, 0, 3)))
V('curvature of x^2 at 1', (diff(x**2, x, 2) / (1 + diff(x**2, x)**2)**Q(3, 2)).subs(x, 1))
V('surface area of revolution of y = x from 0 to 1', 2 * pi * integrate(x * sqrt(2), (x, 0, 1)))
V('volume of revolution of x^2 from 0 to 1 around the x-axis', pi * integrate(x**4, (x, 0, 1)))
V('volume of revolution of sqrt(x) from 0 to 4', pi * integrate(x, (x, 0, 4)))
V('radius of convergence of x^n/2^n', limit(2**(n + 1) / 2**n, n, oo))
V('radius of convergence of (2n)!/(n!)^2 x^n', Q(1, 4))
H('interval of convergence of x^n/n', 'converges for -1 <= x < 1')
V('maximum of sin x + cos x', sqrt(2))
V('minimum of 3 sin(2x) - 4 cos(2x) + 1', sp.Integer(-4))
V('d/dx of x^2 + 1', diff(x**2 + 1, x))


# The area of figures answers these. crates/quod-all asks them all; the older readers know them no more.
begin('figures', 'Shapes, triangles and solids; vectors.')
part('flat shapes')
V('area of a circle with radius 5', 25 * pi)
V('circumference of a circle with radius 3', 6 * pi)
V('area of a circle with diameter 10', 25 * pi)
V('radius of a circle with area 49 pi', 7)
V('area of a triangle with base 6 and height 4', 12)
V('area of a rectangle 5 by 8', 40)
V('perimeter of a rectangle 5 by 8', 26)
V('area of a square with side 7', 49)
V('diagonal of a square with side 4', 4 * sqrt(2))
V('area of a trapezoid with bases 3 and 5 and height 4', 16)
V('area of a parallelogram with base 6 and height 3', 18)
V('area of a rhombus with diagonals 6 and 8', 24)
V('area of an ellipse with semi-axes 3 and 2', 6 * pi)
V('area of a regular hexagon with side 2', 6 * sqrt(3))
H('sum of interior angles of a hexagon', '720')
H('interior angle of a regular octagon', '135')
V('area of a sector with radius 6 and angle 60 degrees', 6 * pi)
V('arc length of radius 10 and angle 90 degrees', 5 * pi)
part('vectors')
V('dot product of (1,2,3) and (4,5,6)', 32)
T('cross product of (1,0,0) and (0,1,0)', '{0, 0, 1}')
V('length of the vector (3,4,12)', 13)
H('angle between (1,0) and (1,1)', '45°')
H('cross product (1,0,0) x (0,1,0)', '{0, 0, 1}')
T('project (3,4) onto (1,1)', '{3.5, 3.5}')
V('directional derivative of x^2 y at (1,2) in direction (3,4)', Q(4 * 3 + 1 * 4, 5))
V('directional derivative of sin(x) y at (0,1) toward (1,1)', 1 / sqrt(2))
part('triangles')
V('hypotenuse of a right triangle with legs 3 and 4', 5)
H('right triangle with legs 5 and 12', '13')
H('triangle with sides 3, 4, 5', '90')
V('area of a triangle with sides 3, 4, 5', 6)
V('area of a triangle with sides 5, 6, 7', 6 * sqrt(6))
V('missing leg of a right triangle with hypotenuse 13 and leg 5', 12)
V('height of an equilateral triangle with side 2', sqrt(3), '?')
V('area of an equilateral triangle with side 4', 4 * sqrt(3))
H('is 6, 8, 10 a right triangle', 'Yes', '?')
no('triangle with sides 1, 2, 10')
part('solids')
V('volume of a sphere with radius 3', 36 * pi)
V('surface area of a sphere with radius 2', 16 * pi)
V('volume of a cube with side 5', 125)
V('surface area of a cube with side 3', 54)
V('volume of a cylinder with radius 2 and height 5', 20 * pi)
V('volume of a cone with radius 3 and height 4', 12 * pi)
V('volume of a box 2 by 3 by 4', 24)
V('surface area of a box 2 by 3 by 4', 52)
V('volume of a pyramid with base 6 by 6 and height 5', 60, '?')
part('as people typed them')
V('circle area 50 find radius', sqrt(Q(50) / pi))
V('a right angled triangle has sides 5 and 12 what is the hypotenuse', 13)
H('right triangle hypotenuse 10 one side 6 find the other side', '8')
N('triangle with sides 7, 8, 9 find the angles', sp.deg(acos(Q(8**2 + 9**2 - 7**2, 2 * 8 * 9))), '°')
H('ladder 5m long is 3m from the wall how high does it reach', '4 m')
for q, w in [('perimiter of a square with side 3', 'perimeter'), ('volum of a cube with side 2', 'volume'), ('hypotenus of 6 and 8', 'hypotenuse'), ('circumfrence of a circle with radius 1', 'circumference')]:
    ask(q, 'corrects', w)

part('the clock, lists and formulas, which only areas answer as well')
H('when it is 3pm in london what time is it in new york', '10:00 am')
H('surface of a sphere', '4*Pi*r^2')
H('diagonal of a square', 'Sqrt[2]*a')
no('elastic collision 2 kg and 3 kg')
no('12a in base 10 to decimal')
no('9 in base 2 to decimal')
H('longest word in fig, apple, melon', '{apple, melon}')
H('3 cups of flour in grams', '375 g')
H('how many calories in an apple', '95 kcal')
H('what is 13:00 in 12 hour time', '1:00 pm')
H('write 9:05 pm in 24 hour format', '21:05')
H('when is the next friday the 13th', '13 August 2027')
H('how many friday the 13ths are there in 2026', '13 November 2026')
H('days until ramadan', f'{(dt.date(2027, 2, 8) - dt.date(2026, 12, 23)).days} days')
H('days until hanukkah', f'{(dt.date(2027, 12, 25) - dt.date(2026, 12, 23)).days} days')
H('days until diwali', f'{(dt.date(2027, 10, 29) - dt.date(2026, 12, 23)).days} days')
T('100th digit of pi', str(sp.N(sp.pi, 130))[2:][99])
T('1010 in decimal', '10')
H('which is cheaper $3 for 4 or $5 for 7', '7 for $5')
H('which is cheaper 6 eggs for 1.50 or 10 eggs for 2.30', '10 eggs for 2.30')
H('500 g for £2 or 1.2 kg for £4.50 better value', '1.2 kg for £4.50')
H('is 6 for 3 or 10 for 4.5 which is cheaper', '10 for 4.50')
H('how many almonds is 30 g', '25')
H('1920x1080 image with 24 bit colour, how many bytes', '6220800 B')
T('2/3 2dp', '0.67')
H('2 kw in w', '2000 W')
H('base64 of Hello, World!', 'SGVsbG8sIFdvcmxkIQ==')
no('what does 100 dollars in 1950 mean')
no('100 in 1950')
no('exchange rate in 2010')
H('how much does a cup of honey weigh', '339 g')
H('2 tablespoons of sugar in teaspoons', '6 tsp')
H('weight of 70 kg on mars', '260 N')
H('weight on the moon of a 60 kg person', '97.2 N')
H('if i weigh 70 kg on earth what do i weigh on mars', '26.5 kg')
T('what is the 50th digit after the decimal point of pi', '0')
H('calories in a banana', '105 kcal')
H('how much protein is in an egg', '6.28 g')
N('ideal gas volume of 2 mol at 25 C and 1 atm', 2 * mp.mpf('8.31446261815324') * mp.mpf('298.15') / 101325 * 1000, 'L')
H('energy needed to heat 2 kg of water from 20 C to 80 C', '502 kJ')
H('heat needed to raise 2 kg of water by 60 C', '502 kJ')


part('repaired: words that say how a cipher and a day are named')
H('caesar cipher hello shift 3', 'khoor')
H('longest day of the year 2027 in Oslo', '21 June 2027')
part('unions and statements, which the area logic answers')
H('{1,2,3} union {3,4}', '{1, 2, 3, 4}')
H('{1,2,3} intersect {2,3,5}', '{2, 3}')
H('{1,2,3} minus {2}', '{1, 3}')
H('is p or not p a tautology', 'Yes')
H('A = {1,2,3}, B = {2,3,4}, A intersect B', '{2, 3}')
H('not (p and q)', 'true in some cases and false in others')
H('is x^2 - 1 factorable', '(x - 1)*(x + 1)')

begin('geometry', 'Coordinates and angles.')
part('lines, circles and conics')
V('slope of the line through (1,2) and (3,8)', 3)
T('equation of the line through (1,2) and (3,8)', 'y = 3*x - 1')
V('distance between (1,2) and (4,6)', 5)
V('distance from (0,0) to (5,12)', 13)
H('midpoint of (2,3) and (8,7)', '(5, 5)')
V('distance from the point (3,4) to the line x + y = 1', 3 * sqrt(2))
H('line with slope 2 through (1,3)', '2*x + 1')
H('intersection of y = 2x + 1 and y = -x + 4', '(1, 3)')
H('are y = 2x + 1 and y = 2x - 3 parallel', 'Yes || parallel', '?')
H('circle with center (1,2) and radius 3', '9')
H('x^2 + y^2 - 4x + 6y - 12 = 0', 'ircle')
H('x^2/9 + y^2/4 = 1', 'llipse')
H('focus of y^2 = 8x', '(2, 0)')
H('foci of x^2/25 + y^2/9 = 1', '(4, 0)')
part('angles')
V('sin 30 degrees', Q(1, 2))
V('cos(pi/3)', Q(1, 2))
V('tan 45°', 1)
V('sin(pi)', 0)
V('arcsin(1/2)', pi / 6)
V('sin 60 degrees', sqrt(3) / 2)
V('90 degrees in radians', pi / 2)
H('pi/6 radians in degrees', '30')
V('sin^2(x) + cos^2(x)', 1, '?')

begin('data', 'Statistics and chance.')
part('statistics')
data = [2, 4, 4, 4, 5, 5, 7, 9]
V('mean of 2, 4, 4, 4, 5, 5, 7, 9', 5)
V('average of 10, 20, 30', 20)
V('median of 3, 1, 4, 1, 5', 3)
V('median of 1, 2, 3, 4', Q(5, 2))
V('mode of 1 2 2 3', 2)
V('range of the data 3, 7, 1, 12', 11, '?')
V('population standard deviation of 2, 4, 4, 4, 5, 5, 7, 9', int(st.pstdev(data)))
V('sample variance of 1, 2, 3, 4, 5', Q(5, 2))
N('sample standard deviation of 1, 2, 3, 4, 5', sqrt(Q(5, 2)))
V('sum of 1.5, 2.5 and 4', 8)
V('geometric mean of 4 and 9', 6, '?')
V('harmonic mean of 2 and 6', 3, '?')
V('weighted average of 80 and 90 with weights 1 and 3', Q(175, 2), '?')
V('z-score of 85 with mean 70 and standard deviation 10', Q(3, 2))
N('correlation of (1,2), (2,4), (3,5)', st.correlation([1, 2, 3], [2, 4, 5]))
H('quartiles of 1, 2, 3, 4, 5, 6, 7, 8', '4.5 || 9/2', '?')
H('distribution of the sum of 2 dice', 'mean 7 || a table of 11 rows with sum, ways, chance')
part('counting')
V('how many zeros at the end of 100!', sp.Integer(len(str(factorial(100))) - len(str(factorial(100)).rstrip('0'))))
V('number of trailing zeros in 1000!', sp.Integer(len(str(factorial(1000))) - len(str(factorial(1000)).rstrip('0'))))
V('10 choose 3', binomial(10, 3))
V('5 choose 2', 10)
V('C(52,5)', binomial(52, 5))
V('8P3', 336)
V('permutations of 5', 120, '?')
V('how many ways to arrange MISSISSIPPI', factorial(11) / (factorial(4) * factorial(4) * factorial(2)))
V('how many ways to arrange the letters in LEVEL', 30)
V('how many ways can 5 people sit in a row', 120, '?')
V('how many ways to choose 3 books from 10', 120)
part('probability')
V('probability of rolling two sixes', Q(1, 36))
V('probability of rolling a 7 with two dice', Q(1, 6))
V('probability of getting 3 heads in 5 coin flips', Q(5, 16))
V('probability of at least one six in 4 rolls', 1 - Q(5, 6)**4)
V('chance of drawing an ace from a deck of cards', Q(1, 13))
V('probability of exactly 2 successes in 10 trials with p = 0.3', binomial(10, 2) * Q(3, 10)**2 * Q(7, 10)**8)
N('P(X < 1.96) for a standard normal', mp.ncdf(mp.mpf('1.96')))
N('normal distribution mean 100 sd 15 above 130', 1 - mp.ncdf(2))
N('P(X > 110) for a normal with mean 100 and sd 15', 1 - mp.ncdf(mp.mpf(10) / 15), '', '?')
N('probability that 23 people share a birthday', 1 - sp.Integer(factorial(365) / factorial(342)) / Q(365)**23)
V('expected value of a die roll', Q(7, 2))
N('poisson probability of 3 with mean 2', mp.exp(-2) * 8 / 6, '', '?')
V('bayes prior 0.01 sensitivity 0.9 false positive 0.05', Q(9, 1000) / (Q(9, 1000) + Q(495, 10000)), '?')

begin('money', 'Money.')
def money(q, v, soft=''): N(q, v, '', soft)
money('simple interest on 1000 at 5% for 3 years', 150)
money('compound interest on 1000 at 5% for 10 years', 1000 * F(105, 100)**10)
money('1000 dollars at 7% for 30 years', 1000 * F(107, 100)**30, '?')
i12 = F(6, 1200)
money('monthly payment on a 200000 loan at 6% for 30 years', 200000 * i12 / (1 - 1 / (1 + i12)**360))
money('present value of 10000 in 5 years at 6%', 10000 / F(106, 100)**5)
money('20% tip on 45', 9)
money('15% tip on 60 split 4 ways', F(69, 4), '?')
money('30% off 80', 56)
money('$250 with 8% sales tax', 270)
money('120 including 20% VAT, price without VAT', 100, '?')
H('how long to double money at 7%', '10.2', '?')
money('split 90 between 4 people', F(45, 2), '?')
money('profit margin if cost is 60 and price is 80', 25, '?')
money('markup from 50 to 80', 60, '?')
H('unit price of 3 for 4.50', '1.5', '?')
money('15% of $240', 36)
no('euro to dollar today')
no('price of bitcoin')

begin('dates', 'Dates and times. The day of the test is 23 December 2026.')
def days(q, p, r, soft=''): N(q, abs((dt.date(*r) - dt.date(*p)).days), '', soft)
def week(q, d, soft=''): H(q, dt.date(*d).strftime('%A'), soft)
week('what day of the week was 20 July 1969', (1969, 7, 20))
week('what day is July 4, 2026', (2026, 7, 4))
week('day of the week 2000-01-01', (2000, 1, 1))
week('what day was 9 November 1989', (1989, 11, 9))
days('days between 1 January 2024 and 1 March 2024', (2024, 1, 1), (2024, 3, 1))
days('days between 2026-01-01 and 2026-12-31', (2026, 1, 1), (2026, 12, 31))
days('how many days until 31 December 2026', (2026, 12, 23), (2026, 12, 31))
days('days until christmas', (2026, 12, 23), (2026, 12, 25))
days('days since 1 January 2000', (2000, 1, 1), (2026, 12, 23))
H('30 days after 15 January 2026', '2026-02-14')
H('100 days from today', '2027-04-02')
H('90 days before 1 June 2026', '2026-03-03')
H('is 2024 a leap year', 'Yes')
H('is 1900 a leap year', 'No')
H('is 2000 a leap year', 'Yes')
H('when is easter 2025', '20 April')
H('easter 2027', '28 March')
H('age if born 15 May 1990', '36')
H('how old is someone born on 1 January 2000', '26')
H('what time is 3 hours after 10:30', '13:30 || 1:30')
H('time between 9:15 and 17:45', '8')
H('how many seconds in a day', '86400 || 86,400')
H('how many minutes in a week', '10080 || 10,080')
N('90 minutes in hours', Q(3, 2))
H('2 hours 45 minutes + 1 hour 30 minutes', '4')
H('week number of 4 July 2026', str(dt.date(2026, 7, 4).isocalendar()[1]))
H('how many days in february 2028', '29')
H("what is today's date", '2026-12-23')

begin('units', 'Units and measures.')
N('5 feet 7 inches in cm', Q(67) * Q(254, 100), 'cm')
N('10 miles in km', Q(1609344, 100000), 'km')
N('100 km to miles', 100 / Q(1609344, 1000000), 'mi')
N('6 feet in meters', Q(18288, 10000), 'm')
N('180 cm in feet', 180 / Q(3048, 100))
N('70 kg in pounds', 70 / Q(45359237, 100000000))
N('150 lbs to kg', 150 * Q(45359237, 100000000), 'kg')
N('1 ounce in grams', Q(28349523125, 10**9), 'g')
N('72 F in C', (72 - 32) * Q(5, 9))
N('100 celsius to fahrenheit', 212)
N('0 kelvin in celsius', Q(-27315, 100))
N('350 f to c', (350 - 32) * Q(5, 9))
N('60 mph to km/h', 60 * Q(1609344, 10**6), 'km/h')
N('100 km/h in m/s', Q(100000, 3600), 'm/s')
N('2 liters in gallons', 2 / Q(3785411784, 10**9))
N('1 gallon in litres', Q(3785411784, 10**9))
N('3 cups in ml', 3 * Q(2365882365, 10**7))
N('1 acre in square meters', Q(40468564224, 10**7))
N('5 hectares in m^2', 50000)
N('1 light year in km', sp.Integer(299792458) * 31557600 / 1000, 'km')
N('1 nautical mile in km', Q(1852, 1000), 'km')
N('1 kwh in joules', 3600000)
N('500 calories in kilojoules', 500 * Q(4184, 10**6))
ask('200 calories in joules', 'offers')
N('500 kcal in kj', 2092)
N('1 atm in pascal', 101325)
N('32 psi in bar', 32 * mp.mpf('6894.757293168361') / 100000)
N('100 hp in kw', mp.mpf('74.56998715822702'), '', '?')
N('1 TB in GB', 1000)
N('1 GiB in MB', Q(1024**3, 10**6))
N('30 mpg in l/100km', Q(3785411784, 10**9) / Q(1609344, 10**8) / 30, 'litres')
N('12 inches in feet', 1)
N('5 m + 30 cm', Q(53, 10), 'm', '?')
N('how many feet in a mile', 5280)
N('how many ounces in a pound', 16)
N('how many teaspoons in a tablespoon', 3)
N('speed of 100 m in 9.58 s', Q(100) / Q(958, 100), 'm/s', '?')
N('45 degrees in radians', pi / 4)
no('5 kg in meters')
no('3 seconds to miles')

begin('science', 'Chemistry and physics.')
part('elements and compounds')
H('atomic number of iron', '26')
H('atomic number of gold', '79')
H('symbol for sodium', 'Na')
H('element 6', 'arbon')
H('what element is Pb', 'ead')
N('atomic mass of carbon', mp.mpf('12.011'))
N('atomic weight of oxygen', mp.mpf('15.999'))
N('molar mass of H2O', mp.mpf('15.999') + 2 * mp.mpf('1.008'))
N('molar mass of NaCl', mp.mpf('22.989769') + mp.mpf('35.45'))
N('molar mass of glucose', 6 * mp.mpf('12.011') + 12 * mp.mpf('1.008') + 6 * mp.mpf('15.999'))
N('molar mass of CaCO3', mp.mpf('40.078') + mp.mpf('12.011') + 3 * mp.mpf('15.999'))
H('balance H2 + O2 -> H2O', '2 H2 + O2 -> 2 H2O')
H('balance Fe + O2 -> Fe2O3', '4 Fe + 3 O2 -> 2 Fe2O3')
H('balance CH4 + O2 -> CO2 + H2O', 'CH4 + 2 O2 -> CO2 + 2 H2O')
H('electron configuration of oxygen', '2p4 || 2p^4')
H('formula of sulfuric acid', 'H2SO4')
H('boiling point of water', '100 || 99.97 || 373', '?')
part('constants')
N('speed of light', 299792458)
N('planck constant', mp.mpf('6.62607015e-34'))
N('avogadro number', mp.mpf('6.02214076e23'))
N('boltzmann constant', mp.mpf('1.380649e-23'))
N('elementary charge', mp.mpf('1.602176634e-19'))
N('gas constant', mp.mpf('8.31446261815324'))
H('gravitational constant', '6.6743')
H('mass of an electron', '9.109')
H('acceleration due to gravity', '9.80665 || 9.81 || 9.8')
part('formulas with units')
N('kinetic energy of 2 kg at 3 m/s', 9, 'J')
N('force on 5 kg accelerating at 2 m/s^2', 10, 'N', '?')
N('current through 4 ohm at 12 V', 3, 'A', '?')
N('power of 12 V and 2 A', 24, 'W', '?')
N('wavelength of 100 MHz', Q(299792458, 10**8), 'm')
N('energy of mass 1 kg', sp.Integer(299792458)**2, 'J')
N('free fall for 3 s', Q(980665, 100000) * 9 / 2, 'm', '?')
N('ph of 0.001 M HCl', 3, '', '?')
N('bmi 70 kg 1.75 m', Q(70) / Q(175, 100)**2, '', '?')
N('density of 10 g in 4 cm^3', 2500, 'kg/m^3')

begin('places', 'Countries, cities and the solar system.')
for q, v in [('capital of France', 'Paris'), ('capital of Australia', 'Canberra'), ('what is the capital of Brazil', 'Brasília || Brasilia'),
             ('capital of Canada', 'Ottawa'), ('capital of Kenya', 'Nairobi'), ('Paris is the capital of which country', 'France'),
             ('currency of Japan', 'en'), ('currency of Switzerland', 'ranc'), ('languages of Switzerland', 'Italian'),
             ('neighbours of Portugal', 'Spain'), ('countries bordering Germany', 'Poland'), ('calling code of Italy', '39'),
             ('internet domain of Norway', '.no'), ('continent of Egypt', 'Africa')]:
    H(q, v, '?' if 'which' in q else '')
H('population of Germany', '83,')
H('area of Iceland', '103')
H('distance from Paris to Tokyo', '97')
H('distance between London and New York', '55')
H('how far is berlin from rome', '11', '?')
H('mass of the earth', '5.97')
H('radius of mars', '33')
H('distance from earth to the sun', '1', '?')
H('moons of jupiter', '95 || 97')
ask('is france larger than spain', '?has', 'Yes || France')

begin('plots', 'Questions whose answer is a picture.')
for q in ['plot x^2', 'plot sin x from -pi to pi', 'graph y = 2x + 1', 'plot sin x and cos x', 'draw the graph of 1/x', 'plot x^2 + y^2 = 1',
          'plot x^2 - y^2 in 3d', 'plot r = 1 + cos theta', 'parametric plot (cos t, sin t)', 'polar plot of sin 3t', 'plot |x|', 'plot e^(-x^2)',
          'plot tan x', 'sketch x^3 - 3x', 'plot z = x*y', 'plot x^2 < y', 'vector field (y, -x)', 'plot sin(x)/x from -20 to 20',
          'graph of ln x', 'plot x^2, x^3, x^4', 'contour plot of x^2 + y^2', 'plot floor(x)', 'histogram of 1, 2, 2, 3, 3, 3', 'x^2 - 1', 'solve x^2 = 2',
          'y = 3x - 2']:
    ask(q, 'plot')

begin('phrasing', 'Other ways of saying it: typing mistakes, spelling, unicode, LaTeX, several lines.')
part('homework phrases')
H('is 2+2=5', 'No, 2+2 = 4')
V('greatest of 3/4, 5/7, 0.76', F('0.76'))
V('which is the smallest of 0.3, 1/3, 0.33', F('0.3'))
V('if 3 apples cost 2.40 how much do 5 cost', F('2.40') / 3 * 5)
H('if 5 workers take 6 days how many days do 10 workers take', '3 days')
H('rearrange v = u + at for t', 't = (v - u)/a || t = -(u - v)/a')
part('more from the classroom')
H('perpendicular bisector of (0,0) and (2,4)', 'y = 5/2 - x/2 || y = -x/2 + 5/2 || y = (5 - x)/2')
H('is (1,2), (2,4), (3,6) collinear', 'Yes')
H('are the points (0,0), (1,1), (2,3) collinear', 'No')
H('solve [[1,2],[3,4]] x = [5,6]', 'x1 = -4, x2 = 9/2')
V('10th term of the arithmetic sequence with first term 3 and difference 4', 3 + 9 * 4)
V('sum of the first 8 terms of a geometric sequence with first term 2 and ratio 3', sum(2 * 3**j for j in range(8)))
H('geometric sequence a=2 r=3 first 5 terms', '2, 6, 18, 54, 162')
V('sum of arithmetic series 2 + 5 + 8 + ... + 50', sum(range(2, 51, 3)))
V('sigma n^2 from 1 to 10', sum(j * j for j in range(1, 11)))
H('end behavior of x^3', 'grows without bound')
V('sec 60 degrees', sp.sec(pi / 3))
V('3 significant figures of 0.0045678', F('0.00457'))
part('LaTeX, unicode and clock times')
V(r'\int_0^\pi \sin x \, dx', integrate(sin(x), (x, 0, pi)))
V('√2 × √8', sqrt(2) * sqrt(8))
H('7:45 + 1:30', '9:15')
H('10:15 - 2:30', '7:45')
part('typing mistakes, corrected in sight')
for q, w in [('derivitive of x^3 + 1', 'derivative'), ('integrel of x^5', 'integral'), ('squre root of 16', 'square'), ('facter x^2 - 1', 'factor'),
             ('slove 3x = 12', 'solve'), ('probablity of rolling a 6', 'probability'),
             ('averge of 4 and 8', 'average'), ('simplfy (x^2-4)/(x-2)', 'simplify'),
             ('capitol of Spain', 'capital'),
             ('devide 10 by 4', 'divide'), ('determinent of [[1,2],[3,5]]', 'determinant'), ('logarithim of 100 base 10', 'logarithm')]:
    ask(q, 'corrects', w)
part('symbols')
V('3 × 4 ÷ 2', 6)
V('x² + 1 at x = 3', 10)
V('5³', 125)
V('√49', 7)
V('½ + ¼', Q(3, 4))
V('2π', 2 * pi)
V('∫ x² dx', x**3 / 3)
R('2x − 6 = 0', [3])
T('3x ≥ 12', 'x >= 4')
part('LaTeX')
V(r'\frac{1}{2} + \frac{1}{3}', Q(5, 6))
V(r'\sqrt{2} \cdot \sqrt{8}', 4)
V(r'\int_0^1 x^2 \, dx', Q(1, 3))
V(r'\frac{d}{dx} x^3', 3 * x**2)
V(r'\lim_{x \to 0} \frac{\sin x}{x}', 1)
V(r'\sum_{k=1}^{10} k', 55)
R(r'$x^2 - 5x + 6 = 0$', [2, 3])
V(r'\left(\frac{2}{3}\right)^2', Q(4, 9))
V(r'\binom{5}{2}', 10)
V(r'\int \cos x \, dx', sin(x))
part('sentences')
V('can you tell me what 6 times 7 is', 42)
V('please calculate 25 * 4', 100)
V('what do you get if you multiply 12 by 12', 144, '?')
V('how much is 45 + 55', 100)
V('I want to know the square root of 81', 9, '?')
R('what values of x satisfy x^2 = 16', [4, -4])
V('find the derivative of x^4 with respect to x', 4 * x**3)
V('what is the integral of 3x^2', x**3)
V("what's 8 squared", 64)
V('how do I factor x^2 - 16', (x - 4) * (x + 4))
V('work out 3/5 of 40', 24)
V('add 5 and 9', 14)
V('subtract 5 from 12', 7)
V('multiply 7 by 8', 56)
V('divide 45 by 9', 5)
V('WHAT IS 5 + 5', 10)
V('  5  +  5  ', 10)
V('greatest common factor of 12 and 18', 6)
H('center of the circle x^2 + y^2 = 4x', '(2, 0)', '?')
H('centre of the circle (x-1)^2 + (y+2)^2 = 9', '(1, -2)', '?')
part('pasted working')
H('2x + 3 = 7\n2x = 4\nx = 2', 'All 2 steps')
H('x^2 - 5x + 6 = 0\n(x - 2)(x - 3) = 0\nx = 2 or x = 3', 'All 2 steps')
ask('2x + 3 = 7\n2x = 10\nx = 5', 'has', 'ine 2')
ask('(x + 1)^2\nx^2 + 1', 'has', 'ine 2')

begin('ambiguous', 'Questions that can mean two things: the likelier one is answered and the other is offered.')
for q, o in [('mercury', None), ('12/3/2024', None), ('log 100', None), ('ln x^2', None), ('sin 30', None), ('2, 4, 6, 8', None), ('50 + 10%', None),
             ('1/2x', None), ('-3^2 + 9', None), ('6/2(1+3)', None), ('2^2^3', None), ('g', None), ('sin^-1 x', None)]:
    ask(q, 'offers', o or '')
V('sin(90 degrees)', 1)
V('log2 8', 3)
V('log10 1000', 3)

begin('refuse', 'What Quod cannot do, and nonsense: no answer, or at least no badge.')
part('nonsense')
for q in ['asdf qwer', 'purple monkey dishwasher', '???', '++', 'x = = 2', '3 + * 4', 'hello', 'the the the', 'sin(', '2 +',
          'who are you', 'write a poem about pi', 'integral of banana', 'derivative of the president']:
    no(q)
part('outside')
for q in ['weather in london', 'stock price of apple', 'who won the world cup in 2022', 'translate hello to french', 'how do I bake a cake', 'news today',
          'best restaurant in rome', 'who is the mayor of lyon', 'lyrics of yesterday', 'movie times']:
    no(q)
part('no such answer')
for q in ['1/0', '0/0', 'log of 0', 'atomic number of unobtainium', 'capital of Atlantis', 'square root of a banana',
          '31 February 2025', 'days until 30 February 2027', 'inverse of [[1,2],[2,4]]', '[[1,2],[3,4]] * [[1,2,3]]', 'probability of rolling a 13 with two dice squared',
          'triangle with angles 90, 90, 10', 'mean of nothing', 'element 200', 'largest prime number', 'last digit of pi', 'distance from Paris to Atlantis',
          'area of a circle with radius -2', 'factor banana', 'is 2^(2^40)+1 prime', 'last digit of 1/3',
          'convert 5 apples to oranges', 'population of Narnia', 'solve the riemann hypothesis']:
    no(q)
part('the word that was not understood')
for q, w in [('derivative of x^2 blorp', 'blorp'), ('integral of x^2 zorgle dx', 'zorgle'), ('volume of a frobnitz with radius 2', 'frobnitz'),
             ('capital of Wakanda', 'Wakanda'), ('population of Narnia in 2020', 'Narnia')]:
    ask(q, 'word', w)

part('one edge is no graph, one digit too large is no number, and "how many letters" is no question about orders')
for q in ['2-methylbutane', '0b102 to decimal', '0b2 in decimal', 'binary 1010 plus 11', 'letters in france', 'mix red and blue']:
    no(q)


begin('asked-school', 'Everyday and school questions that two people tried and that were wrong, refused or poorly shown at first.')
part('arithmetic')
V('17 x 23 show working', 17 * 23)
T('845 ÷ 7 with remainder', f'{845 // 7} remainder {845 % 7}')
H('is 91 a prime number', 'No, 91 = 7 * 13')
V('3.2 x 10^5 x 4 x 10^-2', Q(32, 10) * 10**5 * 4 / 100)
H('(-3)^2 and -3^2', '(-3)^2 = 9; -3^2 = -9')
T('split 45 sweets in the ratio 2:3:4', ', '.join(str(45 * k // 9) for k in (2, 3, 4)))
V('what fraction of 60 is 45', Q(45, 60))
V('what is 3/5 of 2/3 of 90', Q(3, 5) * Q(2, 3) * 90)
V('4(3+2', 20)
V('rationalize 1/(sqrt(5) - sqrt(2))', sp.radsimp(1 / (sqrt(5) - sqrt(2))))
part('equations')
S('solve 3x+5=20', x, 3 * x + 5 - 20)
S('x²+4x-7=0 leave in surd form', x, x**2 + 4 * x - 7)
S('slove 5x - 3 = 2x + 9', x, 5 * x - 3 - 2 * x - 9)
S('solve x/4 + 3 = 7', x, x / 4 + 3 - 7)
R('\\frac{x+1}{2} = 5', [9])
R('\\sqrt{x+3} = 5', [22])
R('2^x = 32', [5])
R('solve log10(x) = 3', [1000])
R('(x+2)(x-3=0', [-2, 3])
T('solve simultaneous equations 2x+y=7 and x-y=2', 'x = 3, y = 1')
V('i think of a number, double it and add 5 and get 17. what is the number', 6)
T('3 pens and 2 pencils cost 2.10, 1 pen and 4 pencils cost 1.70. how much is a pen', '0.50')
no('solve x')
part('triangles and angles')
H('two angles of a triangle are 35 and 72 what is the third', '73°')
H('sin x = 0.5 for 0 to 360 degrees', 'x = 30°; x = 150°')
H('tangent to y = x^2 at x = 3', 'y = 6*x - 9')
no('triangle with sides 1, 2 and 10 area')
part('amounts and money')
N('5 foot 7 in cm', Q(67 * 254, 100), 'cm')
H('how many ml in a pint', '473.176473')
V('recipe for 4 people uses 300g of flour how much for 6', 450)
H('what is half of 3/4 cup', '3/8 cup')
H('gas mark 6 in celsius', '200 °C')
H('how long to cook a 5kg turkey', 'about 3 h 10 min')
H('2 and a half tsp in ml', '12.3223')
H('split $126.50 between 4 people', '2 pay $31.63 and 2 pay $31.62')
V('price including 20% vat is 60 what was it before vat', 50)
V('3 for 2 on shampoo at 4.50 each how much for 6', 18)
T('saving £15 a week how long to save £400', f'{-(-400 // 15)} weeks')
H('100 dollars at a rate of 0.92 euros per dollar', '92.00')
H('i bought a bike for 120 and sold it for 150 what is my percentage profit', '25%')
V('a car loses 15% of its value every year. it cost 12000. value after 3 years', 12000 * Q(85, 100)**3)
H('change from £20 if i spend £13.47', '£6.53')
H('how much is 2.5kg of potatoes at £1.20 per kg', '£3.00')
V('my scores are 72, 85, 90. what do i need on the next test to get an average of 85', 4 * 85 - 72 - 85 - 90)
part('time, sport and travel')
H('how many weeks in 200 days', '28 weeks and 4 days')
H('i ran 5km in 27 minutes 30 seconds what is my pace per km', '5:30')
H('marathon in 4 hours what pace per mile', '9:09')
N('usain bolt 100m in 9.58 seconds speed in km/h', Q(360, 1) / Q(958, 100), 'km/h')
H('a team won 18 lost 7 and drew 5. what percentage of games did they win', '60%')
N('how far is a marathon in miles', Q(42195, 1) / Q(1609344, 1000), 'miles')
H('flight leaves 22:15 and takes 7 hours 50 minutes what time does it land', '06:05')
H('map scale 1:50000 how far is 6cm in real life', '3 km')
H('how tall is 1.8m in feet and inches', '5 feet 10.87 inches')
part('science and places')
H('which is bigger spain or germany', 'Spain')
T('how many planets are there', '8')
H('density of 200g with volume 25cm3', '8000 kg/m^3')
T('photosynthesis equation', '6 CO2 + 6 H2O -> C6H12O6 + 6 O2')
H('how many protons neutrons and electrons in sodium', '11 protons; 12 neutrons; 11 electrons || neutrons = 12')
H('compare france and germany', 'France and Germany')
part('is this right')
H('prove that sqrt(2)+sqrt(3)=sqrt(5+2 sqrt(6))', 'Yes')
H('prove that sin^2 x + cos^2 x = 1', 'Yes')
H('is 22/7 equal to pi', 'No: 22/7 > pi')
H('is 3/4 + 1/2 = 4/6 right', 'No, 3/4 + 1/2 = 5/4')
H('i got (x+2)^2 = x^2 + 4 is that right', 'No, (x+2)^2 = x^2 + 4*x + 4')
H('does 12 x 12 = 144', 'Yes')
H('my friend says 1/2 of 1/3 is 1/6 is he right', 'Yes')
H('check my answer: 25% of 80 = 25', 'No, 25% of 80 = 20')
part('cannot be answered')
for q in ['how many jelly beans fit in a jar', 'mean of']:
    no(q)

begin('asked-expert', 'University and engineering questions that two people tried and that were wrong, refused or poorly shown at first.')
part('calculus')
A, B = sp.symbols('a b', positive=True)
V('integrate e^(-a x) sin(b x) dx from 0 to infinity, a>0', b / (a**2 + b**2))
H('∫ x^2 e^(-a x^2) dx from -∞ to ∞', 'Sqrt[Pi]/(2*a^(3/2))')
H('integrate sqrt(a^2 - x^2) dx', 'ArcTan[x/Sqrt[a^2 - x^2]]')
T('derivative of arctan(x/a) with respect to x', 'a/(a^2 + x^2)')
H('taylor expansion of sqrt(x) about x=4 up to third order', '2 + (x - 4)/4 - (x - 4)^2/64 + (x - 4)^3/512')
H('maclaurin series of tan x up to x^7', 'x + x^3/3 + 2*x^5/15 + 17*x^7/315')
V('double integral of x*y over 0<=x<=1, 0<=y<=x', integrate(x * y, (y, 0, x), (x, 0, 1)))
V('integrate x^2 + y^2 over the disk x^2+y^2 <= 4', integrate(r**3, (r, 0, 2)) * 2 * pi)
V('volume of the solid when y = sqrt(x), 0<=x<=4 is rotated about the x-axis', pi * integrate(x, (x, 0, 4)))
H('tangent plane to z = x^2 + y^2 at (1,1)', 'z = 2*(x + y - 1)')
V('implicit derivative dy/dx of x^2 + x y + y^2 = 7', sp.idiff(x**2 + x * y + y**2 - 7, y, x))
V('∫ ln(x)/(1+x^2) dx from 0 to ∞', 0)
V('laplacian of 1/sqrt(x^2+y^2+z^2)', simplify(sum(diff(1 / sqrt(x**2 + y**2 + z**2), v, 2) for v in (x, y, z))))
part('differential equations')
H("logistic equation y' = r y (1 - y/K)", 'y[x] = K')
H("y'' + y = sec x", 'x*Sin[x] + Cos[x]*Log[Cos[x]]')
H("y'' - x y = 0", 'Ai(x) || AiryAi[x] + C[2]*AiryBi[x]')
H("bernoulli equation y' + y = y^2", 'y[x] = 0')
T("solve the system x' = y, y' = -x, x(0)=1, y(0)=0", 'x(t) = Cos[t]; y(t) = -Sin[t] || x[t] = Cos[t], y[t] = -Sin[t]')
H("damped oscillator m x'' + c x' + k x = 0 with m=1, c=2, k=5, x(0)=1, x'(0)=0", '(Cos[t]*Sin[t] + Cos[2*t])*E^(-t)')
T('exact equation (2x y + 3) dx + (x^2 - 1) dy = 0', 'x^2*y + 3*x - y = C || y[x] = C[1]/(x^2 - 1) - 3*x/(x^2 - 1)')
H('heat equation u_t = k u_xx on 0<x<L with u(0,t)=u(L,t)=0', 'b_n sin(n pi x/L) e^(-k (n pi/L)^2 t)')
part('matrices')
H('QR decomposition of {{1,1},{0,1},{1,0}}', 'R = {{Sqrt[2], Sqrt[2]/2}, {0, Sqrt[6]/2}}')
H('singular values of [[3,0],[4,5]]', '3*Sqrt[5]')
H('diagonalize [[1,2],[2,1]]', 'D = {{3, 0}, {0, -1}}')
H('matrix exponential of [[0,1],[-1,0]] times t', '{{Cos[t], Sin[t]}, {-Sin[t], Cos[t]}}')
H('characteristic polynomial of [[1,2,0],[0,3,4],[5,0,6]]', 'lambda^3 - 10 lambda^2 + 27 lambda - 58')
T('[[1,2],[3,4]]^5', '{{1069, 1558}, {2337, 3406}}')
_s = sp.Matrix([[1, 1], [1, Q(10001, 10000)]])
_e = [sp.N(v, 25) for v in (_s.T * _s).eigenvals()]
H('condition number of [[1,1],[1,1.0001]]', str(int(mp.nint(mp.sqrt(max(_e) / min(_e))))))
part('transforms')
T('z transform of a^n u[n]', 'z/(z - a)')
V('convolution of e^(-t) and e^(-2t) for t>0', exp(-t) - exp(-2 * t))
T('laplace transform of the heaviside step u(t-2)', 'E^(-2*s)/s')
part('algebra and numbers')
H('for which k does x^2 + k x + 9 = 0 have two real roots', 'k < -6 or k > 6')
H('prove that x^2 + y^2 >= 2xy', 'True for all real numbers')
H('is sqrt(2)+sqrt(3) a root of x^4 - 10x^2 + 1', 'Yes')
H('convert 3+4i to polar form', '5 e^(i (ArcTan[4/3]))')
H('cube roots of -8', '-2; 1 + Sqrt[3]*I; 1 - Sqrt[3]*I')
T('17^-1 mod 3120', str(pow(17, -1, 3120)))
H('6^-1 mod 9', 'none')
T('solve x ≡ 2 mod 3, x ≡ 3 mod 5, x ≡ 2 mod 7', 'x = 23 mod 105')
T('integer solutions of 12x + 18y = 30', 'x = 1 + 3 t, y = 1 - 2 t for every whole number t, and there are no others')
V('inverse of 17 mod 3120', pow(17, -1, 3120))
part('special functions')
N('first zero of the bessel function J0', mp.besseljzero(0, 1))
V('legendre polynomial P_4(x)', sp.legendre(4, x))
V('hermite polynomial H_3', sp.hermite(3, x))
V('chebyshev polynomial T5(x)', sp.chebyshevt(5, x))
N('elliptic integral K(k) with k = 0.5', mp.ellipk(mp.mpf(1) / 4))
part('numerical methods')
N('solve cos x = x numerically', mp.findroot(lambda v: mp.cos(v) - v, 0.7))
_g = [mp.pi * j / 4 for j in range(5)]
N('trapezoidal rule for sin x from 0 to pi with n = 4', mp.pi / 4 * sum(mp.sin(v) * (1 if 0 < j < 4 else 0.5) for j, v in enumerate(_g)))
N("simpson's rule e^x from 0 to 2 with 4 subintervals", sum(w * mp.exp(mp.mpf(j) / 2) for j, w in enumerate([1, 4, 2, 4, 1])) / 6)
V('interpolating polynomial through (0,1), (1,2), (2,5)', sp.interpolate([(0, 1), (1, 2), (2, 5)], x))
N("euler's method y' = y, y(0)=1, h=0.1, find y(0.5)", Q(11, 10)**5)
H('machine epsilon for double precision', '2.220446049250313 × 10^-16')
T('0.1 + 0.2 in floating point', repr(0.1 + 0.2))
T('time complexity T(n) = 2T(n/2) + n', 'Θ(n log n)')
V('sum(i**2 for i in range(10))', sum(j**2 for j in range(10)))
T("two's complement of -42 in 8 bits", format(-42 & 255, '08b'))
part('probability and statistics')
H('variance of a uniform distribution on [a,b]', '(b - a)^2/12')
H('mean and variance of exponential distribution with rate lambda', 'Mean: 1/lambda; Variance: 1/lambda^2')
V('expected value of the maximum of two dice', Q(sum(max(u, v) for u in range(1, 7) for v in range(1, 7)), 36))
V('expected number of rolls to see all six faces of a die', 6 * sum(Q(1, j) for j in range(1, 7)))
V('gamma distribution shape 2 scale 3 mean', 6)
H('moment generating function of the normal distribution', 'E^(sigma^2*t^2/2 + mu*t)')
V('hypergeometric: 5 cards from 52, exactly 2 aces', binomial(4, 2) * binomial(48, 3) / binomial(52, 5))
T('sum of two independent normals N(1,4) and N(2,9)', 'N(3, 13)')
V('monty hall probability if you switch', Q(2, 3))
no('binomial n = 10 p = 1.4 P(X=3)')
part('physics and engineering')
N('mass 2 kg on a spring with k = 50 N/m, what is the period', 2 * mp.pi * mp.sqrt(mp.mpf(2) / 50), 's')
N('time dilation factor at 0.8c', Q(5, 3))
N('projectile launched at 20 m/s at 45 degrees range', 400 / mp.mpf('9.80665'), 'm')
H('10 kN over 25 mm^2 in MPa', '400 MPa')
H('reynolds number water 2 m/s in a 5 cm pipe', '100000')
N('orbital period at 400 km above earth', 2 * mp.pi * mp.sqrt(mp.mpf(6771000)**3 / mp.mpf('3.986004418e14')), 's')
H('moment of inertia of a solid sphere mass 2 kg radius 10 cm', '0.008 kg')
H('maximum deflection of simply supported beam uniform load w length L', '5*w*L^4/(384*')
H('20 dB as a power ratio', '100')
N('how long to charge a 60 kWh battery at 11 kW', Q(60, 11), 'h')
N('black body peak wavelength at 5778 K', mp.mpf('2.897771955e-3') / 5778 * mp.mpf(10)**9, 'nm')
part('chemistry')
_h = (-mp.mpf('1.8e-5') + mp.sqrt(mp.mpf('1.8e-5')**2 + 4 * mp.mpf('1.8e-5') / 10)) / 2
H('pH of 0.1 M acetic acid', mp.nstr(-mp.log10(_h), 3))
H('grams of water from burning 10 g of hydrogen', '89.3')
N('dilute 12 M HCl to 500 mL of 1 M, how much stock', Q(500, 12), 'mL')
H('boiling point of ethanol', '78 °C')
N('activation energy if rate doubles from 300 K to 310 K', mp.mpf('8.31446261815324') * mp.log(2) / (mp.mpf(1) / 300 - mp.mpf(1) / 310) / 1000, 'kJ/mol')
N('nernst equation E0 = 1.10 V, n = 2, Q = 100 at 25 C', mp.mpf('1.10') - mp.mpf('8.31446261815324') * mp.mpf('298.15') / (2 * mp.mpf('96485.3321233100184')) * mp.log(100), 'V')
part('finance')
N('NPV of -1000, 300, 400, 500 at 8%', Q(sp.floor(100 * (-1000 + Q(300) / Q(27, 25) + Q(400) / Q(27, 25)**2 + Q(500) / Q(27, 25)**3) + Q(1, 2)), 100))
N('IRR of -1000, 300, 400, 500', 100 * mp.findroot(lambda v: -1000 + 300 / (1 + v) + 400 / (1 + v)**2 + 500 / (1 + v)**3, 0.09), '%')
_d = (mp.mpf('0.05') + mp.mpf('0.02')) / mp.mpf('0.2')
N('black scholes call S=100 K=100 r=5% sigma=20% T=1', 100 * mp.ncdf(_d) - 100 * mp.exp(-mp.mpf('0.05')) * mp.ncdf(_d - mp.mpf('0.2')))
N('price of a 10 year bond face 1000 coupon 5% yield 4%', Q(sp.floor(100 * (sum(Q(50) / Q(26, 25)**j for j in range(1, 11)) + 1000 / Q(26, 25)**10) + Q(1, 2)), 100))
N('present value of 1000 per year for 20 years at 6%', sum(1000 / mp.mpf('1.06')**j for j in range(1, 21)))
H('sharpe ratio return 12% risk free 3% volatility 18%', '0.5')
part('pictures')
for q in ['graph r = 1 + cos theta', 'plot 3d z = sin(x) cos(y)', 'plot e^(-0.1x) cos(2x) and its envelope', 'plot x^2 sin(1/x)']:
    ask(q, 'plot')
part('nobody knows, or nobody can tell from this')
for q in ['is the riemann hypothesis true', 'smallest odd perfect number', 'busy beaver of 6', 'closed form of zeta(5)', 'pressure of the gas', 'inverse of sin']:
    no(q)
T('log(0)', 'undefined')
T('arcsin(2) in the reals', 'no real value')


begin('asked-nearby', 'Variations on the questions that failed, written while the causes were fixed.')
part('equations and numbers')
T('x^2 = 4 for x > 0', 'x = 2')
T('negative solution of x^2 - 9 = 0', 'x = -3')
V('what fraction is 45 out of 60', Q(45, 60))
V('0.45 recurring as a fraction', Q(45, 99))
V('recurring decimal 0.1(6) as a fraction', Q(1, 6))
no('0.45... as a fraction')
T('split 60 in the ratio 1:2', '20, 40')
H('i sold a bike for 90 and bought it for 120 what is my percentage loss', '25%')
V('price without 20% vat is 50 what is it with vat', 60)
H('estimate 48 x 21', '1000')
H('estimate 612 / 0.29', '2000')
T('film starts 19:45 and lasts 2h 20', '22:05')
part('steps and transforms')
_s = sp.Symbol('s', positive=True)
_t = sp.Symbol('t', positive=True)
def late(f, a): return sp.simplify(sp.integrate(sp.expand(f * exp(-_s * _t)), (_t, a, sp.oo), conds='none'))
V('laplace transform of u(t-1) t', late(_t, 1))
V('laplace transform of t^2 u(t-2)', late(_t**2, 2))
V('laplace transform of u(t-3)', late(sp.S(1), 3))
no('laplace transform of u(t-1) + t')
V('ZTransform[Cos[n], n, z]', sp.Symbol('z') * (sp.Symbol('z') - cos(1)) / (sp.Symbol('z')**2 - 2 * sp.Symbol('z') * cos(1) + 1))
part('school wording')
N('how many seconds in a leap year', 366 * 86400, 'seconds')
T('slope intercept form of 2x + 3y = 6', 'y = 2 - 2*x/3')
T('standard form of y = 2x/3 - 1/2', '4*x - 6*y = 3')
no('slope intercept form of x = 3')
H('boiling point of water in fahrenheit', '212 °F')
part('several variables')
V('integral of 1/x over 1<=x<=2', log(2))
V('double integral of x^2 over x^2+y^2 <= 4', 4 * pi)
V('double integral of x+y over 0<=x<=1, 0<=y<=2', sp.integrate(x + y, (x, 0, 1), (y, 0, 2)))
T('tangent plane to x^2+y^2+z^2 = 9 at (1,2,2)', '2*x + 4*y + 4*z = 18')
no('tangent plane to x^2+y^2+z^2 = 9 at (1,2,3)')
part('matrices')
H('lu decomposition of [[2,1],[4,5]]', 'U = {{2, 1}, {0, 3}}')
T('cholesky decomposition of [[4,2],[2,2]]', 'L = {{2, 0}, {1, 1}}')
no('cholesky decomposition of [[1,2],[2,1]]')
T('for which k is the matrix [[1,k],[2,4]] singular', 'k = 2')
T('for what values of k is [[1,k],[k,4]] invertible', 'k != -2 and k != 2')
T('for which k is the matrix [[1,k],[2,2k]] invertible', 'no k')
T('exp([[0,1],[0,0]])', '{{1, 1}, {0, 1}}')
T('[[0,1],[0,0]]^2', '{{0, 0}, {0, 0}}')
no('[[1,2,3],[4,5,6]]^2')
part('methods')
H("newton's method for x^2 - 2 starting at 1", '1.41421356')
N("rk4 y' = x + y, y(0)=1, h=0.1, y(0.2)", '1.2428051417', '', '?')
N('trapezoid rule sin(x) 0 to pi n=4', mp.pi / 4 * (mp.sin(mp.pi / 4) * 2 + 1))
no("simpson's rule for 1/x from 1 to 2 with n = 3")
T("two's complement of 11010110", '00101010')
T('polar form of -1', 'e^(i Pi)')
V('hypergeometric: population 20, 5 successes, draw 4, exactly 1 success', sp.binomial(5, 1) * sp.binomial(15, 3) / sp.binomial(20, 4))
V('mean of the beta distribution alpha 2 beta 3', Q(2, 5))
T('sum of independent normals N(0,1) and N(0,1)', 'N(0, 2)')
part('science')
N('how long does it take to fall 20 m', mp.sqrt(40 / mp.mpf('9.80665')), 's')
N('molarity of 5 g NaCl in 250 ml', 20 / mp.mpf('58.44'), 'mol/L', '?')


begin('asked-own', 'Questions of our own set of a hundred that were refused or read wrongly when they were first asked.')
part('school')
V('2/3 of 5/8 as a fraction', Q(5, 12))
A, B = sp.symbols('a b')
V('simplify 12a^3b / 4ab', 3 * A**2)
V('6x^2/2x', 3 * x)
V('(6x^2+4x)/2x', 3 * x + 2)
V('5x + 1/2x', 11 * x / 2)
H('rearrange E = 1/2 m v^2 for v', 'v = Sqrt[2]*Sqrt[m*W]/m')
T('solve V = IR for R', 'R = V/W')
T('a triangle has angles 50 and 60 what is the third angle', '70°')
H('how many 3 letter words can i make from 26 letters', str(26**3))
H('6 letter words from 4 letters', str(4**6))
N('350 f in celsius', Q(350 - 32) * 5 / 9, 'celsius')
T('i get paid £11.44 an hour how much for 35 hours', '£400.40')
T('saving £20 a week how long until i have £500', '25 weeks')
T('i cycled 36 km in 1 hour 30 minutes what was my average speed', '24 km/h')
no('what is the biggest prime')
part('expert')
H('taylor polynomial of cos x of degree 6', '1 - x^2/2 + x^4/24 - x^6/720')
T("x^2 y'' + x y' - y = 0", 'y(x) = C1 x + C2/x || y[x] = C[2]*x + C[1]/x')
T("x^2 y'' - 2y = 0", 'y(x) = C1 x^2 + C2/x || y[x] = C[2]*x^2 + C[1]/x')
H('rank and nullity of [[1,2,3],[2,4,6],[1,0,1]]', 'rank = 2; nullity = 1')
R('complex roots of z^4 + 4 = 0', [1 + I, 1 - I, -1 + I, -1 - I])
V('beta(2, 3)', Q(1, 12))
N('erfc(0.5)', mp.erfc(0.5))
N('erf(1)', mp.erf(1))
V('legendre P_3(x)', sp.legendre(3, x))
H('find a root of x^3 + x - 1 near 0.7', '0.6823278')

begin('asked-second', 'Questions of a second set of our own that were refused or answered wrongly when they were first asked.')
part('school')
V('gradient of y = 3x^2 - x at x = 2', 11)
V('gradient of the curve y = x^2 at x = 3', 6)
T('find x if sin x = 0.5 and x is acute', 'x = 30°')
T('find x given cos x = -0.5 and x is obtuse', 'x = 120°')
T('a laptop costs 800 with 15% discount what do i pay', '680.00')
T('number of primes below 1000', str(sp.primepi(999)))
part('expert')
# The gradient (3x^2 - 3y, 3y^2 - 3x) is zero at (0, 0) and (1, 1)
H('critical points of x^3 - 3x y + y^3', 'local minimum at (1, 1)')
H('critical points of x^3 + y^3 - 3x y', 'saddle point at (0, 0)')
H('critical points of x^2 + y^2', 'local minimum at (0, 0)')
no('critical points of (x - y)^2')
T('is [[1,2],[2,1]] positive definite', 'No, it is indefinite')
T('is [[2,1],[1,2]] positive definite', 'Yes, it is positive definite')
T('is [[1,1],[1,1]] positive semidefinite', 'Yes, it is positive semidefinite')
N('bessel function J_0(1)', mp.besselj(0, 1))
N('J_1(2.5)', mp.besselj(1, 2.5))
H('use bisection to find root of x^2 - 3 between 1 and 2', '1.731934 between 1.731445 and 1.732422')
no('bisection method for 1/x on [-1, 2]')
T('[x**2 for x in range(5)]', '[0, 1, 4, 9, 16]')

part('found at a gate')
T('0.125 as a fraction', '1/8')
T('convert 0.75 to a fraction', '3/4')
T('60 km / 1.5 h', '40 km/h')
T('100 km / 2 h', '50 km/h')
T('10 m / 2 s', '5 m/s')
T('3 kg / 1.5 L', '2 kg/L')
T('5 L / 100 km', '0.05 L/km')
T('60 km in 1.5 h', '40 km/h')
T('100 m in 9.58 s in km/h', '37.5782881002 km/h')
no('10 kg in 2 L')
T('1/2 kg', '0.5 kg')
T('1/4 mile + 1/2 mile', '0.75 mile')
T('1/2 kg * 10 N/kg', '5 N')
T('10 / 2 h', '5 1/h')
T('20 m/s * 5 s', '100 m')
T('15% of 80 kg', '12 kg')
T('1/2 of 3 kg', '1.5 kg')
T('half a mile in m', '804.672 m')
T('6 x / 2 y', '3*x*y')

part('the number stands before its word, one kind of thing among several, money as it is typed')
V('positive test 1% prevalence 90% sensitivity 95% specificity', Q(2, 13))
V('prevalence 1% sensitivity 90% specificity 95%', Q(2, 13))
V('draw 2 aces from 52 cards', binomial(4, 2) / binomial(52, 2))
V('chance of a royal flush', 4 / binomial(52, 5))
T('{2, 3, 5}[[2]]', '3')
T('45 dollars plus 11 dollars', '$56.00')
T('3 times $4.50', '$13.50')
T('$20 minus 7.50', '$12.50')
no('lottery 50 from 49')
no('probability of rolling a 6 with 0 dice')
no('how many grams of vinegar neutralize 5 g baking soda')
no('i dissolve 58.44 g of table salt in 2 liters of water, how strong is it')
no('how much salt is in the sea')
no('how much lead is in gold')
no('3 m + 5 s')
no('5 dollars plus 3 euros')

part('one of several drawn, a committee with conditions, people who are no bill')
V('bag with 5 red and 3 blue marbles, draw 2, chance first is red', Q(5, 8))
V('committee of 3 from 5 men and 4 women with at least one woman', binomial(9, 3) - binomial(5, 3))
V('5 letter passwords from 26 letters without repeating', sp.ff(26, 5))
V('5 letter passwords from 26 letters', 26**5)
no('draw 12 balls from an urn with 4 red 6 white')
no('20% tip for 4 people')
no('how much ice melts if 1 kg ice at 0 c is put in 200 g water at 40 c')
no('where is the river')
N('how many amps is 1500 w at 110 v', Q(1500, 110), 'A')
N('110 v 1500 w amps', Q(1500, 110), 'A')
N('1 tb in gib', Q(10**12, 2**30), 'gib')
N('convert 500 ma to amps', Q(1, 2), 'amps')

begin('electricity', 'Circuits and fields: only the area answers these.')
H('resistors 100, 220 and 330 ohm in parallel', '56.8966 ohm')
H('resonant frequency of L = 10 mH, C = 100 nF', '5*Sqrt[10]/Pi kHz')
T('force on a 2 C charge in a field of 300 N/C', '600 N')
H('RC time constant 10 kohm 47 uF', '470 ms')
H('charge on a 100 uF capacitor at 12 V', '1.2 mC')
H('electric field 1 m from a 1 microcoulomb charge', '8987.55')
H('2 resistors of 100 ohm and 200 ohm in parallel', '66.6667 ohm')
H('5 resistors of 100 ohm in parallel', '20 ohm')
H('resistors 10 20 30 in parallel', '5.45455 ohm')
T('capacitance 10 uF at 12 V stored energy', '720 µJ')

begin('nuclei', 'Isotopes, dating, sound, light, tests, games, curves and signals: only the areas answer these.')
H('tell me a joke', 'square roots')
H('what is the meaning of life', '42')
H('one way anova {1,2,3}, {2,3,4}, {5,6,7}', 'p = ' + mp.nstr(mp.betainc(3, 1, 0, mp.mpf(6) / (6 + 2 * 13), regularized=True), 3))
H('half life of carbon-14', '5700')
H('half life of iodine-131', '8.02')
H('half life of carbon-12', 'stable')
H('iodine-131', '8.0249')
H('half-life 5730 years, 25% left how old', '11460')
N('half-life of 8 days, time until 10% is left', 8 * mp.log(10, 2), 'days')
H('carbon dating 25% left', '11400')
H('how old is a bone with 25% of its carbon 14 left', '11400 yr')
H('speed of sound in air at 20 C', '343.2')
N('speed of sound', mp.sqrt(mp.mpf(7) / 5 * mp.mpf('8.31446261815324') * mp.mpf('293.15') / mp.mpf('0.0289652')), 'm/s')

H('linear regression of (1,2), (2,4), (3,6)', 'y = 2 x')
H('linear regression (1,2),(2,3),(3,5),(4,4)', 'y = 0.8 x + 1.5')
H('line of best fit x: 1,2,3 y: 2,4,6', 'y = 2 x')
N('r squared of (1,2),(2,3),(3,5)', Q(27, 28))
H('linear regression (1,2),(2,3),(3,5) predict y at x = 5', 'y = ' + mp.nstr(mp.mpf(47) / 6, 4))
H('dft of [1,2,3,4]', '10, 2*I - 2, -2, -2 - 2*I')
T('convolution of [1,2,3] and [0,1]', '{0, 1, 2, 3}')
T('dft of [1,0,0,0]', '{1, 1, 1, 1}')

for name, lines in files.items():
    with open(os.path.join(OUT, name + '.tsv'), 'w', encoding='utf-8') as f:
        f.write('\n'.join(lines) + '\n')
print(sum(not l.startswith('#') for v in files.values() for l in v), 'questions in', len(files), 'files')

# ---------- word problems: tests/stories.tsv ----------
stories = ['# Word problems of two and three sentences, and refusals of those where a word would change the answer.', '# Written by scripts/ask/corpus.py. Change it there. A question, what the answer is (or "declines"), and its unit.']


def W(q, v, unit=''):
    """The number of the answer, worked out here in fractions, and its unit where one has to stand there."""
    v = sp.nsimplify(v) if not isinstance(v, F) else Q(v.numerator, v.denominator)
    stories.append(f'{q}\t{mp.nstr(mp.mpf(sp.N(v, 25)), 12)}\t{unit}')


def nw(q):
    stories.append(f'{q}\tdeclines\t')


MILE = F(1609344, 1000000)
W('A cyclist covers 5 km in 25 minutes. How long will 8 miles take her?', 25 * 8 * MILE / 5, 'minutes')
W('5 km in 25 minutes, how long for 8 miles', 25 * 8 * MILE / 5, 'minutes')
W('A candle is 24 cm long and burns 2 cm per hour. How long is it after 30 minutes?', F(24) - 2 * F(1, 2), 'cm')
W('A plant is 15 cm tall and grows 4 mm per day. How tall is it after 3 weeks?', 15 + F(4, 10) * 21, 'cm')
W('A boat costs 5 euros per hour. How much do 5 hours cost?', 25)
W('a boat costs 5 euros per hour, how much for 5 hours', 25)
W('We rent a boat for 12 euros an hour. How much is it for 90 minutes?', 12 * F(3, 2))
W('A printer prints 20 pages per minute. How long does it take for 350 pages?', F(350, 20), 'minute')
W('A tap drips 3 times every 5 seconds. How many drips is that in an hour?', F(3, 5) * 3600)
W('Tom saves 15 euros a month. How long until he can buy a bike for 240 euros?', F(240, 15), 'months')
W('A pack of 6 eggs costs 2.10. How much does one egg cost?', F(210, 600))
W('A pump moves 200 litres per minute. How long does it take to empty a pool of 48000 litres?', F(48000, 200), 'minute')
W('A swimming pool holds 60000 litres. A hose delivers 25 litres per minute. How many hours does it take to fill it?', F(60000, 25 * 60), 'hours')
W('Lisa earns 14 euros an hour. She works 6 hours on Saturday. How much does she earn?', 84)
W('A baby drinks 150 ml of milk 5 times a day. How many litres does it drink in a week?', F(150 * 5 * 7, 1000), 'litres')
W('Every student needs 3 notebooks. How many are needed for 27 students?', 81)
W('A runner does 100 m in 12 seconds. What is that in km/h?', F(100, 12) * F(36, 10), 'km/h')
W('For 4 people I need 300 g of rice. How much rice do I need for 7 people?', F(300 * 7, 4), 'g')
W('A field is 120 m long and 80 m wide. How many hectares is that?', F(120 * 80, 10000), 'hectares')
W('The bathroom floor is 3 m by 2.4 m. One tile is 30 cm by 30 cm. How many tiles do I need?', F(300 * 240, 900))
W('A wall is 6 m long and 2.5 m high. One litre of paint covers 8 m2. How many litres do I need for two coats?', F(30, 8), 'litres')
W('A pool is 8 m long, 4 m wide and 1.5 m deep. How many litres of water does it hold?', 48000, 'litres')
W('Two resistors of 6 ohm and 3 ohm are in parallel. What is the total resistance?', 1 / (F(1, 6) + F(1, 3)), 'ohm')
W('A heater has 2000 W and runs 3 hours a day. How much does it cost in 30 days at 0.30 per kWh?', 2 * 3 * 30 * F(3, 10))
W('A battery has 3000 mAh. The device draws 150 mA. How long does it last?', 20, 'hours')
W('A cinema has 18 rows with 24 seats each. 150 tickets were sold. How many seats are free?', 18 * 24 - 150)
W('There are 25 students in a class. 40% of them have a pet. How many have no pet?', 15)
W('Of 80 passengers 3/5 are women. How many men are there?', 32)
W('Anna is 8 years old and her mother is 34. In how many years will her mother be three times as old as Anna?', sp.solve(34 + x - 3 * (8 + x), x)[0])
W('A tree casts a shadow of 9 m. At the same time a 1.5 m stick casts a shadow of 2 m. How high is the tree?', F(9 * 3, 4), 'm')
W('A bacteria culture doubles every 30 minutes. It starts with 100. How many are there after 4 hours?', 100 * 2**8)
W('I mix 3 litres of 20% juice with 2 litres of 50% juice. What percentage is the mixture?', F(3 * 20 + 2 * 50, 5), '%')
W('A tank is one third full. After adding 200 litres it is half full. How much does the tank hold?', 200 / (F(1, 2) - F(1, 3)), 'litres')
W('A sum of 2000 euros earns 3 percent interest a year. How much is there after 5 years?', round(2000 * F(103, 100)**5, 2))
W('A number is multiplied by 4 and then 7 is added. The result is 39. What is the number?', F(39 - 7, 4))
W('The wheel of a bike has a diameter of 70 cm. How far does it go in 100 turns?', 70 * sp.pi, 'm')
W('A square garden has an area of 144 m2. How long is one side?', 12, 'm')
W('There are 365 days in a year. How many weeks is that?', F(365, 7), 'week')
W('sales jan: 120, feb: 150, mar: 90 average', 120)
W('visitors 2021: 340, 2022: 410 increase in percent', F(7000, 340), '%')
W('petrol 1.79 a litre 38 litres', F(179 * 38, 100))
W('R1=10 R2=20 R3=30 in series', 60, 'ohm')
W('R1 = 100, R2 = 220 in parallel', 1 / (F(1, 100) + F(1, 220)), 'ohm')
W('25 °C - 10 °C', 15, 'K')
W('5 l/min in m3/h', F(3, 10), 'm^3/h')
W('My phone charges 1 percent every 2 minutes. How long until it goes from 20 to 80 percent?', 2 * (80 - 20), 'minutes')
W('A taxi charges 3 euros plus 2 euros per km. What does a 12 km ride cost?', 3 + 2 * 12)
W('A 5 litre bucket is filled in 40 seconds. How many litres flow per minute?', F(5 * 60, 40), 'litre')
W('A worker earns 18 euros per hour and works 38 hours a week. What does he earn in 4 weeks?', 18 * 38 * 4)
W('3 friends share a bill of 84 euros. How much does each of them pay?', F(84, 3))
W('A cube has a volume of 64 cm3. How long is one edge?', 4, 'cm')
W('There are 12 boys and 18 girls in a class. What percent are girls?', F(1800, 30), '%')
W('A book has 360 pages. I read 24 pages a day. After how many days am I done?', F(360, 24), 'days')
W('Sound travels 343 m/s. The thunder comes 4 s after the lightning. How far away is the storm?', 343 * 4, 'm')
W('A 60 W bulb burns 5 hours. How much energy does it use?', F(300, 1000), 'kWh')
W('A battery of 5000 mAh is charged with 2 A. How long does it take?', F(5000, 2000), 'hours')
W('A 12 V battery drives a current of 0.5 A through a lamp. What is its resistance?', 24, 'ohm')
W('On a map 1:50000 two villages are 7 cm apart. How far is that really?', F(7 * 50000, 100000), 'km')
W('In a group of 40 people 25% wear glasses. How many wear glasses?', 10)
W('A shop sells 240 rolls on Monday, 180 on Tuesday and 300 on Wednesday. How many on average?', F(240 + 180 + 300, 3))
W('half of my 28 stickers are gone, how many are left', 14)
W('an ice cream costs 1.40, how many can i buy for 10 euros', 1000 // 140)
W('A bag has 3 red and 7 blue marbles. I take one without looking. What is the chance that it is red?', F(3, 10))
W('a garden 20 m by 15 m has a pond of 4 m by 3 m in it. how much lawn is left', 20 * 15 - 4 * 3, 'm^2')
W('Eggs cost 2.40 for 10. What do 25 eggs cost?', F(240 * 25, 1000))
W('How many tiles of 20 cm by 20 cm do I need for a floor of 4 m by 3 m?', F(400 * 300, 400))
W('300 m / 20 m/s', 15, 's')
W('A snail climbs 20 cm per hour. The wall is 3 m high. When does it reach the top?', 15, 'hour')
W('We drove 450 km with 36 litres. How much does the car use per 100 km?', 8, 'litres')
W('One dollar is worth 0.92 euros. How many euros do I get for 250 dollars?', 230)
W('A roll of wallpaper covers 5 m2. How many rolls do I need for 38 m2?', 8)
W('A population of 5000 grows by 2% per year. How big is it after 10 years?', 5000 * F(102, 100)**10)
W('A triangle has sides of 5, 12 and 13 cm. What is its area?', 30, 'cm^2')
W('the square of 13 minus the square of 12', 13**2 - 12**2)
W('square of 5 minus 3', 5**2 - 3)
W('how much bigger is 5/6 than 3/4', F(5, 6) - F(3, 4))
W('double 17 and add 6', 2 * 17 + 6)
W('two pizzas cost 17 euros, how much are five', F(17 * 5, 2))
W('A roof tile weighs 3.2 kg. How much do 450 tiles weigh?', F(32 * 450, 10), 'kg')
W('A pool is filled by two pipes in 6 and 3 hours. How long do both take together?', 1 / (F(1, 6) + F(1, 3)), 'hours')
W('In a class of 30 there are twice as many girls as boys. How many boys are there?', 10)
W('Ben has 25 euros. He buys 3 books for 6 euros each. How much money does he have left?', 25 - 3 * 6)
W('A candle is 30 cm long. After 2 hours it is 24 cm long. How long does it burn in total?', F(2 * 30, 6), 'hours')
W('The parking garage charges 2.50 for the first hour and 1.50 for each additional hour. What do I pay for 4 hours?', F(5, 2) + 3 * F(3, 2))
W('3.2e5 / 4e-3', F(320000 * 1000, 4))
W('A tank holds 60 litres and is 3/4 full. How many litres are in it?', 45, 'litres')
W('A train is 200 m long and drives 72 km/h. How long does it take to pass a signal?', F(200 * 3600, 72000), 's')
nw('Paul is 1.80 m tall and weighs 76 kg. What does he eat?')
W('twice the sum of 3 and 4', 2 * (3 + 4))
W('10 minus the sum of 3 and 4', 10 - (3 + 4))
W('the square of the sum of 3 and 4', (3 + 4)**2)
W('sqrt of 144 plus 5', 12 + 5)
W('the sum of 3 and 4 times 2', (3 + 4) * 2)
W('A wire of 2.4 m is bent into a square. How long is one side?', F(24, 40), 'm')
W('There are 8 runners in a race. In how many ways can the first three places be taken?', 8 * 7 * 6)
W('Eggs cost 2.40 for 10 in the market. What do 25 eggs cost?', F(24, 100) * 25)
# Everyday stories of all kinds. The answers were worked out by hand before the program was asked
for q, v in [
    ('Mia buys 3 notebooks at 2.40 each and a pen for 1.80. She pays with a 20 euro note. How much change does she get?', '11'),
    ('A jacket costs 80 dollars. It is reduced by 25%, then another 10% off at the till. What do I pay?', '54'),
    ('There are 28 pupils in a class. 3/7 of them are boys. How many girls are there?', '16'),
    ('12 cows and 30 chickens, how many legs', '108'),
    ('A garden is 20 m long and 15 m wide. How much fence do I need to go all around it?', '70'),
    ('If I read 30 pages a day, how long do I need for a book of 420 pages?', '14'),
    ('A candle is 20 cm tall and burns down 1.5 cm an hour. After how many hours is it 5 cm tall?', '10'),
    ('A plane flies 900 km/h. How far does it fly in 2 hours 30 minutes?', '2250'),
    ('A rope of 12 m is cut into pieces of 75 cm. How many pieces do I get?', '16'),
    ('A cyclist rides 18 km in 45 minutes. What is his speed in km/h?', '24'),
    ('I bought 2.5 kg of apples for 6 euros. What does a kilo cost?', '2.4'),
    ('I walk 6000 steps a day and each step is 70 cm. How many km do I walk in a week?', '29.4'),
    ('from 80 to 100 how many percent', '25'),
    ('Sam has 3 times as much money as Lea. Lea has 14 dollars. How much do they have together?', '56'),
    ('Wood costs 18 euros per square metre. How much is the wood for a terrace of 5 m by 4 m?', '360'),
    ('Petrol costs 1.80 a litre and my car needs 7 litres for 100 km. What does a trip of 250 km cost?', '31.5'),
    ('A shirt was 40 dollars and is now 30 dollars. By how many percent was it reduced?', '25'),
    ('A family of 2 adults and 3 kids visits a zoo. Adults pay 15, kids pay half. What does the visit cost?', '52.5'),
    ('I have 5 boxes with 24 cans each and 13 single cans. How many cans do I have?', '133'),
    ('Rice costs 3.20 for 2 kg. What do 5 kg cost?', '8'),
    ('A bus with 32 passengers stops. 9 get off and 14 get on. How many passengers are on the bus now?', '37'),
    ('From 12 litres of milk you get 1.5 kg of cheese. How much milk is needed for 5 kg of cheese?', '40'),
    ('My salary is 3000. A third goes to rent and 20% of the rest to food. How much is left?', '1600'),
    ('Every pupil gets 3 pens. There are 26 pupils and a pack has 10 pens. How many packs are needed?', '8'),
    ('Leo buys 6 pencils for 0.45 each and a ruler for 1.30. How much money is left from 10 euros?', '6'),
    ('On weekdays Ali works 6 hours and on Saturday 4 hours. How many hours does he work a week?', '34'),
    ('In a choir there are 45 singers. There are twice as many women as men. How many men are there?', '15'),
    ('A room is 5 m by 4 m and 2.5 m high. How much wallpaper do I need for the walls?', '45'),
    ('I pour 1.5 litres into 6 equal glasses. How many ml are in each glass?', '250'),
    ('A bicycle costs 476 euros including 19% VAT. What is the price without VAT?', '400'),
    ('Pipe A fills a tank in 4 hours, pipe B in 6 hours, and a drain empties it in 12 hours. How long until it is full if all are open?', '3'),
    ('A bath cools from 40 degrees by 3 degrees every 10 minutes. How warm is it after half an hour?', '31'),
    ('A cheetah runs 30 m per second. How many seconds does it need for 450 m?', '15'),
    ('Zoe has 20 euros and saves 5 euros every week. Max has 50 euros and spends 5 euros every week. When do they have the same amount?', '3'),
    ('Lisa cycles 15 km in 50 minutes. How fast is she?', '18'),
    ('5 apples cost 2 euros. How many apples do I get for 6 euros?', '15'),
    ('A gym costs 25 euros a month plus a joining fee of 40 euros. What do I pay in the first year?', '340'),
    ('My dog eats 400 g of food a day. I bought a 12 kg bag. How many days will it last?', '30'),
    ('There are 28 children in the class. 4 more girls than boys. How many girls are there?', '16'),
    ('A shirt was 40 euros and now costs 30 euros. By how many percent was it reduced?', '25'),
    ('Tom is 3 cm taller than Ben. Ben is 5 cm shorter than Max. Max is 172 cm. How tall is Tom?', '170'),
    ('My phone has 128 GB. The system takes 28 GB and each film needs 4 GB. How many films fit?', '25'),
    ('A farmer has twice as many hens as ducks. Together there are 48 birds. How many hens does he have?', '32'),
    ('A candle is 24 cm long and burns down 3 cm per hour. How long is it after 5 hours?', '9'),
    ('I have 5 euros. An ice cream costs 1.20. How many can I buy?', '4'),
    ('Yesterday it rained 12 mm, today 3 times as much. How much did it rain in both days?', '48'),
    ('A class of 24 goes to the museum. Entry is 4 euros per child and the bus costs 96 euros. What does each child have to pay?', '8'),
    ('The price went up from 80 to 92 euros. What percent increase is that?', '15'),
    ('There are 7 days in a week. How many days are in 9 weeks?', '63'),
    ('Dan had some sweets. He ate 5 and gave away 8. Now he has 12 left. How many did he have?', '25'),
    ('A jacket costs 80 euros after a 20% discount. What was the price before?', '100'),
    ('A runner does 12 laps of 400 m. How many km is that?', '4.8'),
    ('A train travels at 120 km/h. It needs 45 minutes to the next station. How far away is that?', '90'),
    ('A plumber charges 45 euros for coming and 60 euros per hour. He works 2.5 hours. What is the bill?', '195'),
    ('Oliver runs 3 times a week, 6 km each time. How many km does he run in 4 weeks?', '72'),
    ('Noah saves 5 euros every week. How much does he have after half a year?', '130'),
    ('One third of a class of 27 wears glasses. How many pupils do not wear glasses?', '18'),
    ('A truck can carry 3.5 tonnes. How many trips are needed for 40 tonnes of gravel?', '12'),
    ('Emily reads a book of 320 pages in 8 days. How many pages is that per day?', '40'),
    ('A parking garage costs 2 euros for the first hour and 1.50 for every further hour. How much are 5 hours?', '8'),
    ('A tree is 1.8 m high and grows 40 cm a year. In how many years will it be 5 m high?', '8'),
    ('Grandpa is 68. He is 4 times as old as his grandson. How old is the grandson?', '17'),
    ('A runner needs 4 minutes 30 seconds per kilometre. How long does he need for 10 km?', '45'),
    ('An electric scooter drives 20 km/h. How many minutes does it need for 3 km?', '9'),
    ('A number is multiplied by 4 and then 6 is added. The result is 50. What was the number?', '11'),
    ('Sam and Lily shared 35 marbles. Sam got 5 more than Lily. How many did Lily get?', '15'),
    ('Our school has 640 pupils. 5/8 of them come by bus. How many come some other way?', '240'),
    ('Max is twice as heavy as his sister. Together they weigh 96 kg. How heavy is Max?', '64'),
    ('5 kg of potatoes cost 4.50 euros. How much do 12 kg cost?', '10.8'),
    ('Our team won 14 of 20 games and lost the rest. How many did we lose?', '6'),
    ('Jonas earns 11 euros an hour. Last week he earned 209 euros. How many hours did he work?', '19'),
    ('A pool is emptied by two pumps, one needs 6 hours, the other 12 hours. How long do both need together?', '4'),
    ('A phone contract costs 15 euros per month and the phone 120 euros once. What do I pay in 24 months?', '480'),
    ('The temperature rose from -3 to 8 degrees. By how much did it rise?', '11'),
    ('A family with 2 adults and 2 kids pays 34 euros. An adult ticket costs 11 euros. How much is a kids ticket?', '6'),
    ('A hen lays 5 eggs a week. How many eggs do 12 hens lay in 4 weeks?', '240'),
    ('A cook has 4.5 kg of rice and uses 90 g for each guest. For how many guests is it enough?', '50'),
    ('8 chairs cost 360 euros. What do 5 chairs cost?', '225'),
    ('A swimmer does 40 lengths of 25 m in 20 minutes. How fast is he in metres per minute?', '50'),
    ('A group of 14 people wants to cross a river. The boat takes 4 people. How many crossings are needed?', '4'),
    ('A water bill is 48 euros for 3 months. How much is it for a year?', '192'),
    ('Two sisters have 3.20 and 4.60 euros. They buy a present for 6.50. How much is left?', '1.3'),
    ('A field gives 6 tonnes of wheat per hectare. How much wheat grows on 3.5 hectares?', '21'),
    ('A painter needs 3 litres of paint for 20 square metres. How much does he need for 70 square metres?', '10.5'),
    ('There are 9 more boys than girls in a school of 341 pupils. How many girls are there?', '166'),
    ('A CD holds 700 MB. How many CDs do I need for 4 GB?', '6'),
    ('Uncle Joe has chickens and cows, 20 animals with 56 legs. How many cows does he have?', '8'),
    ('Pia wants to read 210 pages in 6 days. She has read 80 pages after 2 days. How many pages a day must she read now?', '32.5'),
    ('There were 120 cookies. The children ate three quarters of them. How many cookies are left?', '30'),
    ('A printer prints 18 pages a minute. How long does it take for 270 pages?', '15'),
    ('In a box are 5 red, 7 blue and 8 green pencils. What percentage are blue?', '35'),
    ('A litre of paint covers 8 square metres. How many litres do I need for a wall of 12 m by 2.5 m?', '3.75'),
    ('A clock loses 3 minutes a day. How many minutes does it lose in two weeks?', '42'),
    ('A bag of rice of 5 kg costs 7.90 euros. How much is 1 kg?', '1.58'),
    ('At a party there are 24 people, and there are twice as many women as men. How many men are there?', '8'),
    ('The water in a barrel is 90 cm high. It sinks by 6 cm each day. How high is it after 8 days?', '42'),
    ('A school trip costs 1260 euros for 42 pupils. Two pupils are ill and do not come. How much does each of the others pay now?', '31.5'),
    ('A fence needs a post every 2.5 m. How many posts are needed for 50 m, with one at each end?', '21'),
    ('A baker needs 45 minutes for 60 rolls. How many rolls does he bake in 3 hours?', '240'),
    ('The class collected 184.50 euros and spent 92.80 on flowers and 35 on a card. How much is left?', '56.7'),
    ('A supermarket sells 4 rolls for 1.80 euros. What do 10 rolls cost?', '4.5'),
    ('A mobile plan costs 9.99 a month plus 5 cents per minute. What do I pay for 120 minutes?', '15.99'),
    ('A gym has 420 members. Every month 15 leave and 22 join. How many members are there after a year?', '504'),
    ('A baker bakes 180 rolls. He sells 3/4 of them in the morning and 30 in the afternoon. How many are left?', '15'),
    ('Ten people order pizza for 87 euros and give a tip of 8 euros. How much does everyone pay?', '9.5'),
    ('A bike costs 480 euros. I pay 120 now and the rest in 6 instalments. How much is each instalment?', '60'),
    ('There are 28 pupils in a class, 4 more girls than boys. How many boys are there?', '12'),
    ('Grandma gives 100 euros to her 4 grandchildren in equal parts. How much does each get?', '25'),
    ('Mr Kim smokes 15 cigarettes a day. A pack of 20 costs 8 euros. What does he spend in 30 days?', '180'),
    ('A train travels 90 km in 45 minutes. What is its speed?', '120'),
    ('Two buses leave the station at the same time. One comes every 12 minutes, the other every 18 minutes. When do they leave together again?', '36'),
    ('A machine fills 1500 bottles in 5 hours. How many hours does it need for 3600 bottles?', '12'),
    ('A cake needs 350 g flour. I have 2 kg. How many cakes can I bake?', '5'),
    ('My brother runs 8 km in 40 minutes. How long does he need for 1 km?', '5'),
    ('In a box are 40 chocolates. 25% are white. How many are not white?', '30'),
    ('Two brothers share 90 euros in the ratio 4 to 5. How much does the older one get?', '50'),
    ('My garden is 12 m long and 8 m wide. I want to put a fence around it. How many metres of fence do I need?', '40'),
    ('Sophie is 9 years old. Her mother is 4 times as old. How old was her mother when Sophie was born?', '27'),
    ('A tank is one third full and holds 180 litres when full. How many litres are missing?', '120'),
    ('Mum buys 1.2 kg of cherries at 6.50 a kilo. How much does she pay?', '7.8'),
    ('I walked 7500 steps, each about 80 cm. How many km is that?', '6'),
    ('From 1200 votes the mayor got 54%. How many votes were that?', '648'),
    ('Kim is 3 cm taller than Lee. Lee is 158 cm tall. How tall is Kim?', '161'),
    ('Paint for 40 m2 costs 32 euros. How much does paint for 100 m2 cost?', '80'),
    ('I have read 135 pages, that is 45% of the book. How many pages does the book have?', '300'),
    ('A pullover costs 39.90 and a cap 14.50. I have 50 euros. How much is missing?', '4.4'),
    ('A 2 litre bottle is filled into glasses of 0.2 litres. How many glasses can be filled?', '10'),
    ('Lena earns 9 euros an hour babysitting. She needs 72 euros for a concert ticket. How many hours must she work?', '8'),
    ('A bag of 20 kg of flour is filled into bags of 750 g. How many full bags are there?', '26'),
    ('The entrance fee is 8 euros for adults and half of that for children. What do 2 adults and 3 children pay?', '28'),
    ("Paul's bike costs 320 euros. He pays 80 euros at once and the rest in 6 equal instalments. How much is each instalment?", '40'),
    ('A lorry loads 18 pallets with 40 boxes each. How many boxes are there on the lorry?', '720'),
    ('A plane has 180 seats. 5/6 of them are taken. How many seats are free?', '30'),
    ('A phone contract costs 15 euros a month and runs for 2 years. What do you pay in all?', '360'),
    ('A pool is 25 m long. Maria swims 30 lengths. How many metres is that?', '750'),
    ('A ship travels 420 km in 14 hours. How many kilometres does it travel in 5 hours?', '150'),
    ('Jan is half as old as his sister. His sister is 18. How old will Jan be in 4 years?', '13'),
    ('A candle is 20 cm high and gets 1.5 cm shorter every hour. How high is it after 6 hours?', '11'),
    ('A square garden has a perimeter of 48 m. How big is its area?', '144'),
    ('Of 48 eggs 4 were broken and 12 have been sold. How many can still be sold?', '32'),
    ('A 250 g pack of butter costs 2.20. What does a kilo cost?', '8.8'),
    ('The water in a pool rises 3 cm per minute. How long until it is 1.5 m deep?', '50'),
    ('A bus has 52 seats and 7/13 of them are taken. How many are free?', '24'),
    ('A shelf is 2.4 m long. Each book is 3 cm thick. How many books fit on it?', '80'),
    ('5 workers build a wall in 12 days. How long would 6 workers take?', '10'),
    ('A radio costs 80 euros plus 20% VAT. What do I have to pay?', '96'),
    ('A glass holds 0.2 litres. How many glasses can I fill from 3 bottles of 0.7 litres?', '10'),
    ('Granny gives her 4 grandchildren 100 euros to share. How much does each of them get?', '25'),
    ('My book has 320 pages. I read 1/4 on Monday and 60 pages on Tuesday. How many pages are left?', '180'),
    ('In a zoo there are 9 lions, that is 3 fewer than tigers. How many tigers are there?', '12'),
    ('Emil gets 3 euros pocket money a week. How much is that in a year?', '156'),
]:
    W(q, F(v))
# What the box weighs has nothing to do with it
W('Oskar has 5 euros more than Anna. Anna has 12 euros. The box weighs 2 kg. How much do they have together?', 12 + 5 + 12, 'euros')
W('A paper is 0.1 mm thick. How high is a pile of 500 sheets?', 50, 'mm')
W('Eva buys a coat for 119 euros with a 20 euro voucher. How much does she pay?', 119 - 20, 'euros')
W('Our dog weighs 18 kg, the cat 4.5 kg. How many times heavier is the dog?', 18 / F(45, 10))
W('A box of 24 bottles costs 14.40 plus 3.60 deposit. What does one bottle cost with deposit?', (F(1440, 100) + F(360, 100)) / 24)
W('A bakery sells 240 rolls before noon and 160 in the afternoon at 0.45 each. How much money does it make?', 400 * F(45, 100))
W('A hall has room for 250 people. 183 have come so far. How many more can get in?', 250 - 183, 'people')
W('A dog eats 350 g a day, a cat 80 g. How much do both eat in 30 days?', (350 + 80) * 30, 'g')
W('Leni gets 12 euros a month and spends 7.50. How much does she save in a year?', (12 - F(75, 10)) * 12, 'euros')
W('Emma has 15 more stickers than Lucas. Lucas has 28 stickers. How many stickers does Emma have?', 28 + 15, 'stickers')
W('Sina swims 40 minutes every day except Sunday. How many hours is that per week?', F(40 * 6, 60), 'hours')
W('Jonas has saved 135 euros. The bike costs 280 euros. How much does he still need?', 280 - 135, 'euros')
W('Anton, Bea and Carl have 90 euros together. Anton has 25 and Bea 40. How much does Carl have?', 90 - 25 - 40, 'euros')
W('A theatre sold 220 tickets at 14 euros and 80 at 9 euros. How much money came in?', 220 * 14 + 80 * 9, 'euros')
nw('A car drives 150 km in 2 hours. How long does it need for 225 km uphill?')
nw('A car drives 150 km in 2 hours with a break of 20 minutes. How long does it need for 225 km?')
nw('3 shirts need 2 hours on the line. How long do 6 shirts need?')
nw('burns 2 cm per hour, how long is it after 30 minutes')
nw('A candle is 4 cm long and burns 2 cm per hour. How long is it after 3 hours?')
nw('The first hour costs 5 euros and each more 2 euros. What do 4 hours cost?')
nw('Lisa earns 14 euros an hour. She works 6 hours a day. How much does she earn?')
nw('A taxi costs 5 euros for the first 3 km and 2 euros per km after that. How much do 8 km cost?')
nw('A value grows 5 percent every year. How long until it goes from 20 to 80 percent?')
nw('A shop buys a lamp for 30 and does not sell it for 45. What is the markup in percent?')
nw('I mix 3 litres of 20% juice with 2 kg of 50% juice. What percentage is the mixture?')
# A sentence more, or a word that nothing is known about
for q in [
    'Tim has 45 marbles. He gives 12 to Lea. How many does Lea have?',
    '6 workers need 10 days to build a wall and take 2 breaks. How long do 4 workers need?',
    'A car drives 150 km in 2 hours. How long would a faster car need for 225 km?',
    'A shop sells a coat for 80 euros unless it is Monday. What do 2 coats cost?',
    'Anna has 5 apples. Ben has 3 pears. How many plums does Carl have?',
    'A pack of 8 batteries costs 6 euros, a pack of 20 costs 12 euros. What does one battery cost in the big pack?',
    'A boat costs 5 euros per hour. How much do 5 litres cost?',
    'A baker makes 240 rolls in 3 hours. How many cakes does he make in 5 hours?',
    'Some of the 20 children are ill. How many are there?',
    'Tom has twice as many cards as Tim. Together they have 48. She is 12 years old. How many does Tom have?',
    'A runner does 12 laps of 400 m. Every second one is free. How many km is that?',
    'Noah saves 5 euros every week. His brother has the same. How much does he have after half a year?',
    'A bus with 32 passengers stops. 9 get off and 14 get on. It was 20 degrees outside. How many passengers are on the bus now?',
    'A tree is 1.8 m high and grows 40 cm a year. Then the price doubled. In how many years will it be 5 m high?',
    'A garden is 20 m long and 15 m wide. On Sunday the shop is closed. How much fence do I need to go all around it?',
]:
    nw(q)
W('8 chairs cost 360 euros. The box weighs 2 kg. What do 5 chairs cost?', F(360, 8) * 5, 'euros')
nw('25 °C + 10 °C')
# What a number belongs to: the price of one, the boxes with all that is in them, whole packs, and only what the question names. The
# truths were worked out by hand before the program was asked
for q, v, unit in [
    ('A gallon of paint covers 350 square feet. How many gallons do I need to buy for 1200 square feet?', 4, 'gallons'),
    ('A litre of paint covers 8 square metres. How many litres do I need to buy for 40 square metres?', F(40, 8), 'litres'),
    ('Pens are sold in packs of 6. A pack costs $4. Tom has $30. How many pens can he buy?', 30 // 4 * 6, 'pens'),
    ('A pack of 6 pens costs $4. Tom has $30. How many packs can he buy?', 30 // 4, 'packs'),
    ('A pack of 6 rolls costs $4. How many rolls can I buy for $30?', 30 // 4 * 6, 'rolls'),
    ('A pack of 4 batteries costs 5 euros. Mia has 22 euros. How many batteries can she buy?', 22 // 5 * 4, 'batteries'),
    ('A jacket costs $80. The price is reduced by 20%. Tom pays with a $100 note. How much change does he get?', 100 - 80 * F(4, 5), ''),
    ('A jacket costs $80. The price is reduced by 20% and then by another 10%. Tom pays with a $100 note. How much change does he get?', 100 - 80 * F(4, 5) * F(9, 10), ''),
    ('A jacket costs $80. The price is reduced by $20. How much do 3 jackets cost now?', 3 * (80 - 20), ''),
    ('A jacket costs $80. The price is reduced by $20 and then by another $10. How much do 2 jackets cost now?', 2 * (80 - 20 - 10), ''),
    ('A cake costs 12 euros. The baker raises the price by 3 euros. How much do 4 cakes cost now?', 4 * (12 + 3), ''),
    ('A hotel room costs 90 euros a night. The price goes down by 10 euros. How much do 3 nights cost?', 3 * (90 - 10), ''),
    ('Petrol costs 1.50 euros a litre and the price falls by 20 cents. How much do 40 litres cost?', 40 * F(13, 10), ''),
    ('A shirt costs $20. Tom buys 3 shirts. The total is reduced by $5. How much does he pay?', 3 * 20 - 5, ''),
    ('A coffee costs $3 and a cake costs $4. The cake is reduced by $1. How much do 2 coffees and 3 cakes cost?', 2 * 3 + 3 * (4 - 1), ''),
    ('A jacket costs $80 and is 25% off. How much do I pay for two of them?', 2 * 80 * F(3, 4), ''),
    ('Tickets cost $8 for adults and $2 less for children. How much do 2 adults and 3 children pay?', 2 * 8 + 3 * (8 - 2), ''),
    ('Coffee costs 3 euros and tea costs 1 euro less. How much do 2 coffees and 2 teas cost?', 2 * 3 + 2 * (3 - 1), ''),
    ('A shirt costs $25. A sweater costs $15 more. How much do 2 shirts and 1 sweater cost?', 2 * 25 + 25 + 15, ''),
    ('Three pizzas are cut into 8 slices each. 5 children eat 4 slices each. How many slices were eaten?', 5 * 4, 'slices'),
    ('Three pizzas are cut into 8 slices each. 5 children eat 4 slices each. How many slices are left?', 3 * 8 - 5 * 4, 'slices'),
    ('Tom has 40 cards. He buys 2 packs with 6 cards each. How many cards did he buy?', 2 * 6, 'cards'),
    ('A farmer has 50 eggs. He sells 3 boxes with 6 eggs each. How many eggs does he sell?', 3 * 6, 'eggs'),
    ('There were 20 plums. Tom ate 3 plums and Ann ate 5 plums. How many plums were eaten?', 3 + 5, 'plums'),
    ('Tom has 20 euros. He spends 5 euros and then 3 euros. How much did he spend?', 5 + 3, ''),
    ('A shop has 5 boxes with 12 pencils each. 2 boxes are sold. How many pencils are left?', (5 - 2) * 12, 'pencils'),
    ('Ann has 6 packs of 10 cards. She gives 2 packs to Ben. How many cards does she have left?', (6 - 2) * 10, 'cards'),
    ('A shop has 10 boxes with 6 eggs each. It sells 3 boxes and 4 eggs. How many eggs are left?', (10 - 3) * 6 - 4, 'eggs'),
    ('A shop has 10 boxes with 6 eggs each. It sells 3 boxes in the morning and 2 in the afternoon. How many eggs are left?', (10 - 3 - 2) * 6, 'eggs'),
    ('I have saved $450, which is 30% of what I need. How much do I still need to save?', 450 / F(3, 10) - 450, ''),
    ('I spent $45, which is 30% of what I had. How much do I have left?', 45 / F(3, 10) - 45, ''),
    ('Ann has 30 stickers. That is 60% of what Ben has. How many stickers does Ben have?', 30 / F(6, 10), 'stickers'),
    ('A train leaves at 60 km/h and one hour later a second train follows at 90 km/h. How long does the second train need to catch up?', F(60, 90 - 60), 'hours'),
    ('A cyclist leaves at 15 km/h. One hour later a second cyclist follows at 20 km/h. How long until the second catches the first?', F(15, 20 - 15), 'hours'),
    ('A TV was $640 and now sells for $544. What percent discount is that?', F(640 - 544, 640) * 100, ''),
    ('One painter needs 6 hours to paint a room and another needs 3 hours. How long do they need together?', 1 / (F(1, 6) + F(1, 3)), 'hours'),
]:
    W(q, v, unit)
# Which price it is, whose boxes went, or what was lost beside the cards is not said, or nobody can do anything with it
for q in [
    'Tom has $100. He buys a jacket for $50 and a shirt for $20. The price is reduced by 10%. How much money does he have left?',
    'Tom has $100. He buys a jacket for $80. The price is reduced by 20%. How much money does he have left?',
    'A jacket costs $80. There is a discount of $20. How much do 3 jackets cost?',
    'A jacket costs $80. Tom has $100 and gets 10% more. He buys the jacket. How much does he have left?',
    'Tom has 5 boxes with 12 cards each. Ann sells 2 boxes. How many cards does Tom have left?',
    'Tom has 40 cards and loses 3 pencils. How many cards does he have left?',
    'Tom has 20 pens. He sells 5 red pens and 3 blue pens. How many red pens did he sell?',
]:
    nw(q)
# Things that are no part of what is asked, and are read as that
W('A shop has 5 boxes with 12 pencils each. 2 cars are sold. How many pencils are left?', 5 * 12, 'pencils')
W('Tom has 5 boxes with 12 cards each. He loses 2 pencils. How many cards does he have left?', 5 * 12, 'cards')
W('Mr Hill sells 12 pies at $5 each. He pays $20 for apples. How much did he pay?', 20, 'dollars')
# Who gives and who gets, what is still needed, and the saving itself. Worked out by hand before the program was asked
for q, v, unit in [
    ('Julia has $50. She spends $18 on a dress and $9 on lunch. Then her aunt gives her $15. How much money does she have now?', 50 - 18 - 9 + 15, 'dollars'),
    ('Julia has $50. She buys a dress for $18. She gives $15 to her aunt. How much money does she have now?', 50 - 18 - 15, 'dollars'),
    ('Julia has $50. She buys a dress for $18. Her aunt gives $15 to her. How much money does she have now?', 50 - 18 + 15, 'dollars'),
    ('Tom has $50. He spends $10. His father lends him $20. How much does he have now?', 50 - 10 + 20, 'dollars'),
    ('Tom has $50. He lends his friend $20. How much does he have now?', 50 - 20, 'dollars'),
    ('Tom has $50. He spends $10. He borrows $20 from his father. How much does he have now?', 50 - 10 + 20, 'dollars'),
    ('Tom has $50. He spends $10. Then he is paid $20 for mowing the lawn. How much does he have now?', 50 - 10 + 20, 'dollars'),
    ('Sophie has $200. Her boss pays her $80. She pays $50 for shoes. How much money does she have?', 200 + 80 - 50, 'dollars'),
    ('We have 300 euros. Our aunt sends us 50 euros. We spend 120 euros. How much do we have left?', 300 + 50 - 120, 'euros'),
    ('My brother has 40 euros. I give him 10 euros. How much does he have now?', 40 + 10, 'euros'),
    ('A club has 200 euros. A sponsor gives the club 50 euros. The club spends 120 euros. How much money does the club have now?', 200 + 50 - 120, 'euros'),
    ('Anna has 20 euros. Tom gives her 5 euros. Then he gives her 3 euros more. How much does Anna have?', 20 + 5 + 3, ''),
    ('Tom has 20 euros. Anna gives him 5 euros. He gives her 2 euros back. How much does Tom have now?', 20 + 5 - 2, ''),
    ('Eva has 60 euros. Three friends give her 10 euros each. How much does she have now?', 60 + 3 * 10, 'euros'),
    ('Eva has 60 euros. She gives 3 friends 10 euros each. How much does she have now?', 60 - 3 * 10, 'euros'),
    ('Max has 25 stamps. Lisa gives Max 6 stamps. How many stamps does Max have now?', 25 + 6, 'stamps'),
    ('Max has 25 stamps. Max gives Lisa 6 stamps. How many stamps does Max have now?', 25 - 6, 'stamps'),
    ('Ben has 12 cards. He takes 5 cards from his brother. How many cards does he have now?', 12 + 5, 'cards'),
    ('Maya gives Tom 10 euros. Tom has 30 euros now. How much did he have before?', 30 - 10, 'euros'),
    ('Max gave 4 cards to his sister and 3 cards to his brother. Now he has 11 cards. How many cards did he have before?', 11 + 4 + 3, 'cards'),
    ('Oscar wants to buy a bike for $150. He has already saved $90. How much does he still need?', 150 - 90, 'dollars'),
    ('Oscar has saved $90. He wants to buy a bike for $150. How much does he still need?', 150 - 90, 'dollars'),
    ('Oscar wants to buy a bike for $150. He has saved $90 and earns $20 more. How much does he still need?', 150 - 90 - 20, 'dollars'),
    ('Emma wants to buy a bike for $150. She has $90. Then she spends $20. How much more does she need?', 150 - (90 - 20), 'dollars'),
    ('Nina is saving for a 240 euro phone. She has saved 150 euros. How much does she still need?', 240 - 150, 'euros'),
    ('The tent costs 120 euros and the lamp costs 20 euros. Kate has 50 euros. How much more does she need?', 120 + 20 - 50, 'euros'),
    ('Mia needs 40 stamps. She has already collected 25. How many does she still need?', 40 - 25, 'stamps'),
    ('Mia wants to read 200 pages. She has read 120 pages. How many pages does she still need to read?', 200 - 120, 'pages'),
    ('Eva needs 12 eggs. She has 7 eggs and drops 2 eggs. How many eggs does she still need?', 12 - (7 - 2), 'eggs'),
    ('Eva needs 2 kg of sugar. She has 350 g. How much sugar does she still need?', 2 - F(350, 1000), 'kg'),
    ('Emma wants to buy a dress for 80 euros. She has 30 euros. She earns 15 euros a week. How many weeks does she need?', 4, 'weeks'),
    ('A book costs 12 dollars. Sara buys 4 books and gets 25% off. How much does she save?', 4 * 12 * F(25, 100), 'dollars'),
    ('A book costs 12 dollars. Sara buys 4 books and gets 25% off. How much is the discount?', 4 * 12 * F(25, 100), 'dollars'),
    ('A book costs 12 dollars. Sara buys 4 books and gets 25% off. How much does she pay?', 4 * 12 * F(75, 100), 'dollars'),
    ('A chair costs 40 euros. It is reduced by 10%. Tim buys 3 chairs. How much does he save?', 3 * 40 * F(10, 100), 'euros'),
    ('A chair costs 40 euros. The price falls by 10%. By how much does the price of 3 chairs fall?', 3 * 40 * F(10, 100), 'euros'),
    ('Lea buys a coat for 80 euros and shoes for 60 euros. She gets 10% off. How much does she save?', (80 + 60) * F(10, 100), 'euros'),
    ('How much do you save if you buy 5 shirts at 20 euros each with 15% off?', 5 * 20 * F(15, 100), ''),
    ('What do I pay for 5 shirts at 20 euros each with 15% off?', 5 * 20 * F(85, 100), ''),
    ('What do 3 chairs at 50 euros each cost?', 3 * 50, ''),
    ('The kids have 45 euros. Their grandmother gives them 15 euros. How much do they have now?', 45 + 15, 'euros'),
    ('The kids have 45 euros. They give their mother 15 euros. How much do they have now?', 45 - 15, 'euros'),
    ('Noah earned $45. He gave $10 to his sister and spent $15. How much does he have left?', 45 - 10 - 15, 'dollars'),
    ("Tim's uncle gives him 90 euros. He gives 30 euros to his sister. How much does he have left?", 90 - 30, 'euros'),
    ('Rosa needs 40 euros. She already has 15 euros. How much is still missing?', 40 - 15, 'euros'),
    ('My brother has 40 euros. My sister has 10 euros. How much does he have now?', 40, 'euros'),
]:
    W(q, v, unit)
# What Lisa had is not said, nor what Emma has, nor whether breakfast is paid once, nor what the bag costs more than
for q in [
    'Max has 25 euros. Max gives Lisa 6 euros. How much does Lisa have now?',
    'Max has 25 stamps. Max gives Lisa 6 stamps. How many stamps does Lisa have now?',
    'Emma wants to buy a bike for $150. Her brother has $90. How much does she still need?',
    'There were 45 euros in the till. A customer pays 15 euros. How much is in the till now?',
    'Rosa found 14 shells. She gave 6 of them to Tim. How many shells does Tim have now?',
    'A hotel room costs $80 a night and breakfast costs $10. How much do 3 nights with breakfast cost?',
    'A pen costs $2, a book costs $5 more and a bag costs $10 more. How much do they cost together?',
    'Tom has 50 euros. He pays his sister some of it. Ann spends 20 euros. How much does Tom have left?',
    # Six in each row or in all, 50 for each or for both
    'We need 45 chairs. There are 6 rows with 6 chairs. How many are missing?',
    'Tom and Maya have 50 euros. Their aunt gives them 20 euros. How much do they have now?',
]:
    nw(q)
with open(os.path.join(OUT, '..', 'stories.tsv'), 'w', encoding='utf-8') as f:
    f.write('\n'.join(stories) + '\n')
print(len(stories) - 2, 'word problems')
