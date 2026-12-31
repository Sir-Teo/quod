"""Whole numbers, exact numbers, digits, special functions."""
import math
from fractions import Fraction as F
import sympy as sp
import sympy.ntheory as nt
from sympy import Rational as Q, sqrt, pi, log, gamma
from sympy.ntheory.continued_fraction import continued_fraction_periodic
from make import *

topic('primes and factors')
says('FactorInteger[2^67 - 1]', '{{193707721, 1}, {761838257287, 1}} || 193707721 & 761838257287', 'sympy'); assert 193707721*761838257287 == 2**67 - 1
t('FactorInteger[84/55]', 'exact {{2, 2}, {3, 1}, {5, -1}, {7, 1}, {11, -1}}', 'hand')
says('prime factors of 9991', '97 & 103'); assert 97*103 == 9991
says('is 1000003 a prime number', 'yes || true || is prime || is a prime', 'sympy'); assert nt.isprime(1000003)
says('PrimeQ[3215031751]', 'False || no || not prime', 'sympy'); assert not nt.isprime(3215031751)
exact('PrimePi[10^9]', 50847534, 'law')
exact('Prime[123456]', int(sp.prime(123456)))
exact('NextPrime[10^15]', int(nt.nextprime(10**15)))
exact('NextPrime[1000, -1]', int(nt.prevprime(1000)))
exact('Divisors[180]', nt.divisors(180))
exact('DivisorSigma[3, 20]', int(sp.functions.combinatorial.numbers.divisor_sigma(20, 3)))
exact('DivisorSigma[-1, 12]', Q(7, 3), 'hand'); assert sum(F(1, d) for d in nt.divisors(12)) == F(7, 3)
exact('EulerPhi[5040]', int(sp.totient(5040)))
exact('MoebiusMu[30]', -1, 'hand')
exact('PerfectNumberQ[8128]', 'True', 'sympy'); assert sum(nt.divisors(8128)) == 2*8128
topic('remainders and equations in whole numbers')
exact('PowerMod[7, 222, 1009]', pow(7, 222, 1009), 'python')
exact('PowerMod[17, -1, 3120]', pow(17, -1, 3120), 'python')
t('PowerMod[5, 1/2, 11]', 'exact 4 || 7', 'python'); assert [i for i in range(11) if i*i % 11 == 5] == [4, 7]
v = [i for i in range(3*5*8) if i % 3 == 2 and i % 5 == 1 and i % 8 == 7]
exact('ChineseRemainder[{2, 1, 7}, {3, 5, 8}]', v[0], 'python')
exact('GCD[1071, 462]', math.gcd(1071, 462), 'python')
exact('LCM[12, 18, 40]', math.lcm(12, 18, 40), 'python')
t('ExtendedGCD[99, 78]', 'exact {3, {-11, 14}}', 'python'); assert -11*99 + 14*78 == 3
exact('MultiplicativeOrder[10, 17]', int(nt.n_order(10, 17)))
exact('PrimitiveRoot[41]', int(nt.primitive_root(41)))
exact('PrimitiveRootList[14]', [g for g in range(14) if math.gcd(g, 14) == 1 and nt.n_order(g, 14) == 6])
exact('JacobiSymbol[1001, 9907]', int(sp.jacobi_symbol(1001, 9907)))
exact('PowersRepresentations[125, 2, 2]', [[i, j] for i in range(12) for j in range(i, 12) if i*i + j*j == 125], 'python')
exact('MultiplicativeOrder[2, 101]', int(nt.n_order(2, 101)))
topic('counting and sequences')
exact('Fibonacci[90]', int(sp.fibonacci(90)))
exact('BernoulliB[10]', sp.bernoulli(10))
exact('PartitionsP[60]', int(sp.functions.combinatorial.numbers.partition(60)))
exact('StirlingS2[8, 3]', int(sp.functions.combinatorial.numbers.stirling(8, 3)))
exact('BellB[10]', int(sp.bell(10)))
exact('CatalanNumber[9]', int(sp.catalan(9)))
exact('Binomial[50, 6]', math.comb(50, 6), 'python')
exact('Multinomial[2, 3, 4]', math.factorial(9)//(2*6*24), 'python')
exact('Length[IntegerPartitions[12, 3]]', sum(1 for a in range(13) for b in range(a + 1) for c in range(b + 1) if a + b + c == 12), 'python')
exact('FindSequenceFunction[{2, 6, 12, 20, 30}, n]', 'n (n + 1)', 'hand')
exact('Subfactorial[8]', int(sp.subfactorial(8)))
topic('ways to write a number')
says('IntegerDigits[2026, 7]', ', '.join(map(str, sp.ntheory.digits(2026, 7)[1:])), 'sympy')
exact('FromDigits["1f4", 16]', 0x1f4, 'python')
says('BaseForm[1000, 2]', bin(1000)[2:], 'python')
exact('ContinuedFraction[Sqrt[31]]', '{5, {1, 1, 3, 5, 3, 1, 1, 10}}', 'sympy'); assert list(continued_fraction_periodic(0, 1, 31)) == [5, [1, 1, 3, 5, 3, 1, 1, 10]]
exact('Convergents[{3, 7, 15, 1}]', '{3, 22/7, 333/106, 355/113}', 'hand')
exact('Rationalize[0.3125]', Q(5, 16), 'hand')
says('RealDigits[1/7]', '{{{1, 4, 2, 8, 5, 7}}, 0} || {1, 4, 2, 8, 5, 7}', 'hand')
says('RomanNumeral[1994]', 'MCMXCIV', 'hand')
says('IntegerName[1204]', 'one thousand two hundred four || one thousand two hundred and four || one thousand, two hundred four || one thousand, two hundred and four', 'hand')
topic('digits')
digits('N[Sqrt[7], 40]', sqrt(7), 40)
digits('N[Exp[Pi] - Pi, 35]', sp.exp(pi) - pi, 35)
digits('N[Zeta[3], 30]', sp.zeta(3), 30)
digits('N[Gamma[1/5], 30]', gamma(Q(1, 5)), 30)
digits('N[Sin[10^22], 25]', lambda: mp.sin(mp.mpf(10)**22), 25)
digits('N[Integrate[Exp[-x^3], {x, 0, 1}], 25]', lambda: mp.quad(lambda v: mp.exp(-v**3), [0, 1]), 25)
digits('N[Root[#^5 - 3 # + 1 &, 2], 30]', lambda: mp.findroot(lambda v: v**5 - 3*v + 1, 0.33), 30)
assert [round(float(i), 3) for i in sp.Poly(sp.Symbol('x')**5 - 3*sp.Symbol('x') + 1).nroots() if i.is_real] == [-1.389, 0.335, 1.215]
says('Precision[N[Pi, 30]]', '30')
says('0.1 + 0.2 == 0.3', 'True || yes || true || 1/10 + 1/5 = 3/10', 'law')
exact('Interval[{1, 2}]*Interval[{-3, 4}]', 'Interval[{-6, 8}]', 'hand')
exact('Interval[{2, 3}]^2 - Interval[{0, 1}]', 'Interval[{3, 9}]', 'hand')
topic('special functions')
exact('Gamma[7/2]', gamma(Q(7, 2)))
exact('Zeta[-3]', sp.zeta(-3))
exact('Zeta[2, 4]', pi**2/6 - Q(49, 36)); assert abs(mp.zeta(2, 4) - (mp.pi**2/6 - mp.mpf(49)/36)) < 1e-30
exact('PolyLog[2, 1/2]', pi**2/12 - log(2)**2/2); assert abs(mp.polylog(2, .5) - (mp.pi**2/12 - mp.log(2)**2/2)) < 1e-30
exact('FunctionExpand[BesselJ[3/2, x]]', 'Sqrt[2/(Pi x)] (Sin[x]/x - Cos[x])', 'law'); assert abs(mp.besselj(1.5, 2) - mp.sqrt(1/mp.pi)*(mp.sin(2)/2 - mp.cos(2))) < 1e-30
exact('Hypergeometric2F1[1, 2, 3, x] // FunctionExpand', '-2 (x + Log[1 - x])/x^2', 'mpmath'); assert abs(mp.hyp2f1(1, 2, 3, .3) + 2*(mp.mpf(.3) + mp.log(1 - mp.mpf(.3)))/mp.mpf(.3)**2) < 1e-30
exact('LegendreP[4, x]', sp.legendre(4, sp.Symbol('x')))
exact('HermiteH[5, x]', sp.hermite(5, sp.Symbol('x')))
exact('ChebyshevT[6, x]', sp.chebyshevt(6, sp.Symbol('x')))
exact('ProductLog[2 E^2]', 2, 'hand')
exact('Beta[5/2, 3/2]', pi/16)
exact('Hypergeometric2F1[-2, 3, 4, x]', 1 - Q(3, 2)*sp.Symbol('x') + Q(3, 5)*sp.Symbol('x')**2, 'hand'); assert abs(mp.hyp2f1(-2, 3, 4, .7) - (1 - 1.05 + .6*.49)) < 1e-12
for q, v in [('N[BesselJ[2, 7.5]]', mp.besselj(2, 7.5)), ('N[EllipticK[1/3]]', mp.ellipk(mp.mpf(1)/3)), ('N[Erfc[2.5]]', mp.erfc(2.5)), ('N[AiryAi[-2]]', mp.airyai(-2)), ('N[ExpIntegralEi[1.5]]', mp.ei(1.5)), ('N[Zeta[1/2 + 10 I]]', mp.zeta(mp.mpc(.5, 10)))]:
    close(q, v)
close("N[Zeta'[2]]", mp.zeta(2, derivative=1))
exact('Simplify[x^2 DiracDelta[x]]', 0, 'law')
exact('FunctionExpand[Cos[Pi/12]]', (sqrt(6) + sqrt(2))/4)
exact('Conjugate[(2 + 3 I)/(1 - I)]', '-1/2 - 5 I/2', 'hand'); assert abs(((2 + 3j)/(1 - 1j)).conjugate() - (-.5 - 2.5j)) < 1e-15
says('Arg[-1 + I]', '3 Pi/4 || (3 Pi)/4')
