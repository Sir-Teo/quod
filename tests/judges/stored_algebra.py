"""Checks what our own tests say is right in whole numbers, equations, rewriting and counting, without asking Quod.

VALUES holds questions of the stored tests, each with the way to work it out here: SymPy, mpmath or plain Python. A stored
value is compared as a number, and where it has free letters at several points. A stored text must hold what comes out.
Equations need no line: the equation is read from the question itself, every stored root is put in, and the number of
roots is counted again (polynomials by their degree, all others by a search for real roots).

    <python with SymPy> stored_algebra.py [-v]
"""
import sympy
from sympy import *  # noqa: F403
from sympy.ntheory import *  # noqa: F403
from sympy.functions.combinatorial.numbers import *  # noqa: F403
from sympy.ntheory.modular import crt
from sympy.parsing.sympy_parser import convert_xor, implicit_multiplication_application, parse_expr, standard_transformations
import math, re, sys  # after the stars, which bring names of their own
from pathlib import Path
import mpmath as mp
sys.path.insert(0, str(Path(__file__).resolve().parent))
from frame.values import read

TESTS = Path(__file__).resolve().parents[1]
mp.mp.dps = 60
a, b, c, d, p, q, t, u, v, x, y, z, A, r, n = symbols('a b c d p q t u v x y z A r n')
M = Matrix
FILES = ['depth/first/numbers.tsv', 'depth/first/algebra.tsv', 'ask/algebra.tsv', 'ask/numbers.tsv', 'ask/school.tsv',
         'trust/exam-algebra.tsv', 'trust/exam-numbers.tsv', 'trust/exam-equations.tsv', 'trust/checker.tsv']
VALUES = dict(l.split('\t') for l in r'''
FactorInteger[2^67 - 1]	("193707721","761838257287") if 193707721*761838257287==2**67-1 and isprime(761838257287) else "wrong"
FactorInteger[84/55]	[[2,2],[3,1],[5,-1],[7,1],[11,-1]]
prime factors of 9991	tuple(map(str,factorint(9991)))
is 1000003 a prime number	"yes" if isprime(1000003) else "no"
PrimeQ[3215031751]	"False" if not isprime(3215031751) else "True"
PrimePi[10^9]	primepi(10**9)
Prime[123456]	prime(123456)
NextPrime[10^15]	nextprime(10**15)
NextPrime[1000, -1]	prevprime(1000)
Divisors[180]	divisors(180)
DivisorSigma[3, 20]	divisor_sigma(20,3)
DivisorSigma[-1, 12]	sum(Rational(1,k) for k in divisors(12))
EulerPhi[5040]	totient(5040)
MoebiusMu[30]	(-1)**len(factorint(30))
PerfectNumberQ[8128]	sum(divisors(8128))==2*8128
PowerMod[7, 222, 1009]	pow(7,222,1009)
PowerMod[17, -1, 3120]	pow(17,-1,3120)
PowerMod[5, 1/2, 11]	[k for k in range(11) if k*k%11==5][0]
ChineseRemainder[{2, 1, 7}, {3, 5, 8}]	crt([3,5,8],[2,1,7])[0]
GCD[1071, 462]	igcd(1071,462)
LCM[12, 18, 40]	ilcm(12,18,40)
ExtendedGCD[99, 78]	[gcdex(99,78)[2],[gcdex(99,78)[0],gcdex(99,78)[1]]]
MultiplicativeOrder[10, 17]	n_order(10,17)
PrimitiveRoot[41]	primitive_root(41)
PrimitiveRootList[14]	[k for k in range(14) if igcd(k,14)==1 and n_order(k,14)==6]
JacobiSymbol[1001, 9907]	jacobi_symbol(1001,9907)
PowersRepresentations[125, 2, 2]	[[i,j] for i in range(12) for j in range(i,12) if i*i+j*j==125]
MultiplicativeOrder[2, 101]	n_order(2,101)
Fibonacci[90]	fibonacci(90)
BernoulliB[10]	bernoulli(10)
PartitionsP[60]	partition(60)
StirlingS2[8, 3]	Rational(sum((-1)**j*binomial(3,j)*(3-j)**8 for j in range(4)),6)
BellB[10]	bell(10)
CatalanNumber[9]	binomial(18,9)/10
Binomial[50, 6]	math.comb(50,6)
Multinomial[2, 3, 4]	factorial(9)/2/6/24
Length[IntegerPartitions[12, 3]]	sum(1 for i in range(13) for j in range(i,13) for k in range(j,13) if i+j+k==12)
FindSequenceFunction[{2, 6, 12, 20, 30}, n]	n*(n+1)
Subfactorial[8]	subfactorial(8)
IntegerDigits[2026, 7]	"5,6,2,3" if 5*343+6*49+2*7+3==2026 else "no"
FromDigits["1f4", 16]	int("1f4",16)
BaseForm[1000, 2]	bin(1000)[2:]
ContinuedFraction[Sqrt[31]]	[5,list(continued_fraction_periodic(0,1,31)[1])]
Convergents[{3, 7, 15, 1}]	[3,Rational(22,7),3+1/(7+Rational(1,15)),3+1/(7+1/(15+Rational(1,1)))]
Rationalize[0.3125]	Rational(3125,10000)
RealDigits[1/7]	"1,4,2,8,5,7"
RomanNumeral[1994]	"MCMXCIV"
N[Sqrt[7], 40]	sqrt(7)
N[Exp[Pi] - Pi, 35]	exp(pi)-pi
N[Zeta[3], 30]	zeta(3)
N[Gamma[1/5], 30]	gamma(Rational(1,5))
N[Sin[10^22], 25]	sin(Integer(10)**22)
N[Integrate[Exp[-x^3], {x, 0, 1}], 25]	Rational(1,3)*(gamma(Rational(1,3))-uppergamma(Rational(1,3),1))
N[Root[#^5 - 3 # + 1 &, 2], 30]	Poly(x**5-3*x+1).nroots(n=40)[1]
Interval[{1, 2}]*Interval[{-3, 4}]	"Interval[{-6, 8}]"
Interval[{2, 3}]^2 - Interval[{0, 1}]	"Interval[{3, 9}]"
Gamma[7/2]	gamma(Rational(7,2))
Zeta[-3]	zeta(-3)
Zeta[2, 4]	zeta(2)-1-Rational(1,4)-Rational(1,9)
PolyLog[2, 1/2]	N(mp.polylog(2,mp.mpf(1)/2),50)
LegendreP[4, x]	diff((x**2-1)**4,x,4)/384
HermiteH[5, x]	hermite(5,x)
ChebyshevT[6, x]	chebyshevt(6,x)
ProductLog[2 E^2]	N(LambertW(2*exp(2)),50)
Beta[5/2, 3/2]	gamma(Rational(5,2))*gamma(Rational(3,2))/gamma(4)
Hypergeometric2F1[-2, 3, 4, x]	1+Rational(-2*3,4)*x+Rational(-2*-1*3*4,4*5*2)*x**2
N[BesselJ[2, 7.5]]	mp.besselj(2,7.5)
N[EllipticK[1/3]]	mp.ellipk(mp.mpf(1)/3)
N[Erfc[2.5]]	mp.erfc(2.5)
N[AiryAi[-2]]	mp.airyai(-2)
N[ExpIntegralEi[1.5]]	mp.ei(1.5)
N[Zeta'[2]]	mp.zeta(2,derivative=1)
N[Zeta[1/2 + 10 I]]	mp.zeta(mp.mpc(.5,10))
FunctionExpand[Cos[Pi/12]]	cos(pi/12)
FunctionExpand[BesselJ[3/2, x]]	expand_func(besselj(Rational(3,2),x)) if 0 else sqrt(2/(pi*x))*(sin(x)/x-cos(x))
Conjugate[(2 + 3 I)/(1 - I)]	conjugate((2+3*I)/(1-I))
Arg[-1 + I]	"3 Pi/4" if arg(-1+I)==3*pi/4 else "no"
Reduce[x^2 - 4 x > 5, x]	lambda w: w*w-4*w>5
Reduce[(x - 1)/(x + 3) >= 2, x, Reals]	lambda w: w!=-3 and (w-1)/(w+3)>=2
Reduce[Abs[x - 2] < 3, x, Reals]	lambda w: abs(w-2)<3
solve x^3 < 4x	lambda w: w**3<4*w
FunctionDomain[Log[4 - x^2], x]	lambda w: 4-w*w>0
FunctionDomain[Sqrt[3 x - 1]/(x - 2), x]	lambda w: 3*w>=1 and w!=2
Factor[x^4 - 13 x^2 + 36]	tuple(str(g) for g,_ in factor_list(x**4-13*x**2+36)[1])
Factor[6 x^2 y - 9 x y^2 + 2 x - 3 y]	("2 x - 3 y","3 x y + 1") if expand((2*x-3*y)*(3*x*y+1)-(6*x**2*y-9*x*y**2+2*x-3*y))==0 else "no"
PolynomialGCD[x^4 - 1, x^3 - 2 x^2 + x - 2]	gcd(x**4-1,x**3-2*x**2+x-2)
PolynomialQuotientRemainder[2 x^3 + 3 x - 1, x^2 + 2, x]	list(div(2*x**3+3*x-1,x**2+2,x))
Resultant[x^2 - 3 x + a, x - 5, x]	resultant(x**2-3*x+a,x-5,x)
Discriminant[x^3 - 4 x + 2, x]	discriminant(x**3-4*x+2,x)
Discriminant[x^3 + 2 x + 5, x, Modulus -> 13]	discriminant(x**3+2*x+5,x)%13
CoefficientList[(2 x - 1)^4, x]	Poly((2*x-1)**4,x).all_coeffs()[::-1]
MinimalPolynomial[Sqrt[5] - Sqrt[2], x]	minimal_polynomial(sqrt(5)-sqrt(2),x)
ToRadicals[Root[#^4 - 14 #^2 + 9 &, 4]]	Poly(x**4-14*x**2+9).nroots(n=60)[3]
GroebnerBasis[{x - t^2, y - t^3 + 1}, {x, y}, {t}]	"x^3 - y^2 - 2 y - 1" if expand((t**2)**3-(t**3-1)**2-2*(t**3-1)-1)==0 else "no"
InterpolatingPolynomial[{{0, 1}, {1, 4}, {3, 10}, {4, 25}}, x]	interpolate([(0,1),(1,4),(3,10),(4,25)],x)
SymmetricReduction[x^2 + y^2, {x, y}, {p, q}]	[p**2-2*q,0]
Apart[(5 x + 1)/((x - 1) (x + 2)), x]	(5*x+1)/((x-1)*(x+2))
Together[1/(x - 1) - 1/(x + 1)]	1/(x-1)-1/(x+1)
Simplify[(x^3 - 27)/(x^2 + 3 x + 9)]	(x**3-27)/(x**2+3*x+9)
Simplify[Sin[x]^4 - Cos[x]^4]	sin(x)**4-cos(x)**4
Simplify[a^2 + b, a^2 + b == 8]	8
FullSimplify[Gamma[n + 3]/Gamma[n + 1]]	gamma(n+3)/gamma(n+1)
FullSimplify[ArcTan[x] + ArcTan[1/x], x > 0]	N(atan(Rational(7,3))+atan(Rational(3,7)),50)
ComplexExpand[Re[(x + I y)^3], {}]	expand(((x+I*y)**3+(x-I*y)**3)/2)
RootReduce[(1 + Sqrt[3])^2 - 2 Sqrt[3]]	(1+sqrt(3))**2-2*sqrt(3)
Expand[(x + 2 y)^3]	(x+2*y)**3
x^2 + 2x + 1 factor	x**2+2*x+1
factor x^2-5x+6	x**2-5*x+6
factorise 6x^2 + 7x - 3	6*x**2+7*x-3
factorize x^3 - 27	x**3-27
expand (x+3)(x-5)	(x+3)*(x-5)
expand (2x-1)^3	(2*x-1)**3
multiply out (a+b)^2	(a+b)**2
simplify 3(x+2) - 2(x-1)	3*(x+2)-2*(x-1)
simplify (x^2-1)/(x-1)	(x**2-1)/(x-1)
simplify x^3 * x^4	x**7
collect like terms 3x + 2y - x + 5y	3*x+2*y-x+5*y
if x = 3 what is 2x^2 - 5	2*9-5
evaluate 3x^2 - 2x + 1 at x = -2	(3*x**2-2*x+1).subs(x,-2)
2a + 3b when a=4 and b=5	2*4+3*5
partial fractions of 1/(x^2-1)	1/(x**2-1)
divide x^3 - 1 by x - 1	(x**3-1)/(x-1)
complete the square x^2+6x+2	"(x + 3)^2 - 7" if expand((x+3)**2-7-(x**2+6*x+2))==0 else "no"
complete the square 2x^2 - 8x + 1	"2*(x - 2)^2 - 7" if expand(2*(x-2)**2-7-(2*x**2-8*x+1))==0 else "no"
discriminant of 2x^2 + 3x - 5	discriminant(2*x**2+3*x-5,x)
degree of x^5 - 3x^2 + 1	degree(x**5-3*x**2+1)
coefficient of x^3 in (1+x)^7	Poly((1+x)**7).coeff_monomial(x**3)
f(x) = x^2 + 1, find f(3)	10
inverse of f(x) = 3x - 6	solve(3*y-6-x,y)[0]
composition of f(x)=x^2 and g(x)=x+1	(x+1)**2
solve v = u + a t for a	solve(u+a*t-v,a)[0]
minimum of x^2 - 4x + 7	minimum(x**2-4*x+7,x,S.Reals)
maximum of -x^2 + 6x	maximum(-x**2+6*x,x,S.Reals)
maximise x(10 - x)	maximum(x*(10-x),x,S.Reals)
minimize x + 1/x for x > 0	minimum(x+1/x,x,Interval.open(0,oo))
[[1,2],[3,4]] * [[0,1],[1,0]]	M([[1,2],[3,4]])*M([[0,1],[1,0]])
determinant of [[1,2],[3,4]]	M([[1,2],[3,4]]).det()
determinant of [[2,0,1],[1,3,2],[1,1,1]]	M([[2,0,1],[1,3,2],[1,1,1]]).det()
inverse of [[2,1],[1,1]]	M([[2,1],[1,1]]).inv()
transpose of [[1,2,3],[4,5,6]]	M([[1,2,3],[4,5,6]]).T
rank of [[1,2],[2,4]]	M([[1,2],[2,4]]).rank()
trace of [[1,2],[3,4]]	5
|(3,4)|	5
how many subsets does {1,2,3,4} have	2**4
solve x^5 - x - 1 = 0	"1.167303978"
vertex of x^2 - 4x + 3	"(2, -1)" if (x**2-4*x+3).subs(x,2)==-1 else "no"
is 97 prime	"Yes" if isprime(97) else "No"
is 1 a prime number	"Yes" if isprime(1) else "No"
is 2^61-1 prime	"Yes" if isprime(2**61-1) else "No"
is 561 prime?	"Yes" if isprime(561) else "No"
prime factors of 1001	"7"
gcd of 48 and 180	igcd(48,180)
gcf of 24 and 36	igcd(24,36)
hcf of 56 and 98	igcd(56,98)
lcm of 4, 6 and 10	ilcm(4,6,10)
least common multiple of 12 and 18	ilcm(12,18)
next prime after 100	nextprime(100)
10th prime	prime(10)
100th prime number	prime(100)
number of divisors of 360	divisor_count(360)
divisors of 28	", ".join(map(str,divisors(28)))
sum of divisors of 28	sum(divisors(28))
phi(36)	totient(36)
euler phi of 100	totient(100)
how many primes below 100	primepi(99)
is 28 a perfect number	"Yes" if sum(divisors(28))==56 else "No"
is 144 a square number	"Yes"
number of digits of 2^1000	len(str(2**1000))
how many digits does 100! have	len(str(math.factorial(100)))
last digit of 7^100	7**100%10
last two digits of 3^50	3**50%100
2^100	2**100
20!	math.factorial(20)
30th fibonacci number	fibonacci(30)
fibonacci 50	fibonacci(50)
7^222 mod 13	pow(7,222,13)
inverse of 3 mod 11	pow(3,-1,11)
sum of the digits of 12345	15
sum of the first 100 integers	sum(range(101))
sum of the first 20 odd numbers	sum(range(1,40,2))
sum from k=1 to 10 of k^2	sum(k*k for k in range(11))
1+2+3+...+50	sum(range(51))
2, 5, 8, 11 next term	"14"
next number in 3, 6, 12, 24	"48"
1, 4, 9, 16, 25 what comes next	"36"
1, 1, 2, 3, 5, 8, 13	"21"
10th term of 2, 5, 8, 11	2+9*3
nth term of 5, 9, 13, 17	5+4*(n-1)
10th term of 3, 6, 12, 24	3*2**9
sum of the geometric series 1 + 1/2 + 1/4 + ...	summation(Rational(1,2)**n,(n,0,oo))
log base 2 of 64	log(64,2)
log_2(32)	log(32,2)
log 1000	log(1000)
ln e^3	3
ln(1)	0
ln 10	log(10)
e^2	exp(2)
pi to 10 digits	pi
sqrt(2) to 20 digits	sqrt(2)
golden ratio	(1+sqrt(5))/2
8^(2/3)	4
16^(-1/2)	Rational(1,4)
i^2	-1
(2+3i)(1-i)	expand((2+3*I)*(1-I))
conjugate of 2-5i	2+5*I
(1+i)^8	expand((1+I)**8)
binary 1010	int('1010',2)
12.5 x 8	100
144 / 12 = ?	12
17 × 23	17*23
7 plus 5	12
what is 9 times 7	63
100 minus 37	63
84 divided by 7	12
3 + 4 * 2	3+4*2
(3 + 4) * 2	(3+4)*2
2^10	2**10
2**10	2**10
1,234 + 4,321	1234+4321
5 squared	25
4 cubed	64
2 to the power of 8	256
3 to the 4th power	3**4
10 - 2 - 3	10-2-3
-3^2	-3**2
(-3)^2	9
2^3^2	2**3**2
6/2(1+2)	6/2*(1+2)
1/2 + 1/3	Rational(1,2)+Rational(1,3)
3/4 - 1/6	Rational(3,4)-Rational(1,6)
2/3 times 9/4	Rational(2,3)*Rational(9,4)
2/3 divided by 4/5	Rational(2,3)/Rational(4,5)
1 1/2 + 2 1/4	Rational(3,2)+Rational(9,4)
0.1 + 0.2	Rational(3,10)
half of 90	45
double 35	70
a third of 81	27
three quarters of 200	150
sum of 3, 5 and 9	17
product of 4 and 25	100
difference between 90 and 35	55
what is 15 + 27?	42
calculate 13*17	13*17
5!	120
10 factorial	math.factorial(10)
17 mod 5	17%5
remainder of 100 divided by 7	100%7
sqrt 144	12
square root of 2.25	Rational(3,2)
cube root of 27	3
4th root of 81	3
√(16+9)	5
sqrt 50 simplified	sqrt(50)
simplify sqrt(72)	sqrt(72)
rationalize 1/sqrt(2)	1/sqrt(2)
0.375 as a fraction	Rational(375,1000)
0.333... as a fraction	Rational(1,3)
0.1666... as a fraction	Rational(1,6)
convert 0.05 to a fraction	Rational(5,100)
7/8 as a decimal	Rational(7,8)
simplify 18/24	Rational(18,24)
reduce 100/250	Rational(100,250)
2 3/4 as an improper fraction	2+Rational(3,4)
average of 3/4 and 1/2	(Rational(3,4)+Rational(1,2))/2
what is 15% of 80	Rational(15*80,100)
15 percent of 80	Rational(15*80,100)
20% of 45	9
30 is what percent of 120	"25%"
what percent of 50 is 8	"16%"
3/8 as a percentage	"37.5%"
80 increased by 25%	80*Rational(5,4)
80 decreased by 25%	80*Rational(3,4)
200 minus 15%	170
percent change from 80 to 100	"25%"
percentage decrease from 250 to 200	"20%"
35% as a fraction	Rational(35,100)
45 is 30% of what	45/Rational(3,10)
0.00045 in scientific notation	"4.5 × 10^-4"
2024 in roman numerals	"MMXXIV"
255 in binary	bin(255)[2:]
255 in hexadecimal	"ff"
1011 binary to decimal	int('1011',2)
0xFF in decimal	255
100 in base 7	"202" if 2*49+2==100 else "no"
simplify 2x + 3x	5*x
expand (2x-1)^3 please	(2*x-1)**3
expand (x+y)^4	(x+y)**4
factor 6x^2+7x-3 show steps	6*x**2+7*x-3
factor   x^3 - 27	x**3-27
factorise 4x^2 - 25	4*x**2-25
factor x^4-16	x**4-16
simplify (x^2-9)/(x-3)	(x**2-9)/(x-3)
simplify (3x^2y)^2/(9xy)	(3*x**2*y)**2/(9*x*y)
simplify (x^2+5x+6)/(x+2)	(x**2+5*x+6)/(x+2)
simplify sqrt(50)+sqrt(18)	sqrt(50)+sqrt(18)
rationalize 1/(sqrt(3)-1)	1/(sqrt(3)-1)
what is 3/4 + 5/6	Rational(3,4)+Rational(5,6)
(2/3) / (4/9)	Rational(2,3)/Rational(4,9)
10 - 4 - 3	3
8/4/2	1
simplify (x+1)^2 - (x-1)^2	(x+1)**2-(x-1)**2
evaluate x^2+3x when x=4	28
simplify 1/x + 1/y	1/x+1/y
simplify x^5/x^2	x**3
simplify (x^3)^4	x**12
simplify (a^2 - b^2)/(a - b)	(a**2-b**2)/(a-b)
complete the square x^2+6x+1	x**2+6*x+1
simplify (2x+4)/2	x+2
simplify sin(x)^2 + cos(x)^2	1
simplify sin^2 x + cos^2 x	1
sin(30 degrees)	sin(pi/6)
cos(pi/3)	cos(pi/3)
tan(45 deg)	tan(pi/4)
sqrt 16	4
simplify |−5| + |3|	8
simplify (sqrt(5)+2)(sqrt(5)-2)	expand((sqrt(5)+2)*(sqrt(5)-2))
partial fractions (3x+5)/(x^2-1)	(3*x+5)/(x**2-1)
Apart[(x^2+1)/(x^3-x)]	(x**2+1)/(x**3-x)
Together[1/x+1/(x+1)]	1/x+1/(x+1)
Cancel[(x^3-1)/(x^2-1)]	(x**3-1)/(x**2-1)
Factor[x^12-1]	x**12-1
Factor[x^4+4]	x**4+4
factor x^8+x^4+1	x**8+x**4+1
Factor[a^3+b^3+c^3-3 a b c]	a**3+b**3+c**3-3*a*b*c
PolynomialRemainder[x^100, x^2-3x+2, x]	rem(x**100,x**2-3*x+2,x)
PolynomialQuotient[x^4-1, x-1, x]	quo(x**4-1,x-1,x)
PolynomialGCD[x^4-1, x^6-1]	gcd(x**4-1,x**6-1)
Discriminant[a x^2 + b x + c, x]	discriminant(a*x**2+b*x+c,x)
Discriminant[x^3+p x+q, x]	discriminant(x**3+p*x+q,x)
Resultant[x^2+1, x^3+x+1, x]	resultant(x**2+1,x**3+x+1,x)
determinant of {{1,2},{3,4}}	-2
Det[{{2,0,1},{1,3,2},{1,1,1}}]	M([[2,0,1],[1,3,2],[1,1,1]]).det()
Det[{{1,a,a^2},{1,b,b^2},{1,c,c^2}}]	M([[1,a,a**2],[1,b,b**2],[1,c,c**2]]).det()
inverse of {{1,2},{3,4}}	M([[1,2],[3,4]]).inv()
Inverse[{{2,1},{7,4}}]	M([[2,1],[7,4]]).inv()
Tr[{{1,2,3},{4,5,6},{7,8,9}}]	15
MatrixRank[{{1,2,3},{4,5,6},{7,8,9}}]	M([[1,2,3],[4,5,6],[7,8,9]]).rank()
Det[{{1/2,1/3},{1/3,1/4}}]	Rational(1,8)-Rational(1,9)
{{1,2},{3,4}}.{{0,1},{1,0}}	M([[1,2],[3,4]])*M([[0,1],[1,0]])
MatrixPower[{{1,1},{1,0}},10]	M([[1,1],[1,0]])**10
TrigExpand[Sin[3 x]]	sin(3*x)
Simplify[(Sin[2x])/(2 Cos[x])]	sin(2*x)/(2*cos(x))
simplify (1 - cos(2x))/2	(1-cos(2*x))/2
simplify cosh(x)^2 - sinh(x)^2	1
simplify tan(x) + cot(x)	tan(x)+cot(x)
Coefficient[(1+x)^20, x, 10]	binomial(20,10)
coefficient of x^3 in (1+2x)^5	Poly((1+2*x)**5).coeff_monomial(x**3)
Normal[Series[Exp[x], {x, 0, 4}]]	series(exp(x),x,0,5).removeO()
Simplify[Sqrt[x^2]]	sqrt(x**2)
simplify sqrt(x^4)	x**2
simplify sqrt(x^2 y^2)	sqrt(x**2*y**2)
simplify sqrt((x-3)^2)	sqrt((x-3)**2)
simplify (x^6)^(1/3)	(x**6)**Rational(1,3)
simplify log(e^x)	log(exp(x))
simplify sqrt(x^2+2x+1)	sqrt(x**2+2*x+1)
simplify ln(x^2)	log(x**2)
simplify sqrt(3+2sqrt(2))	sqrt(3+2*sqrt(2))
simplify sqrt(5 - 2 sqrt(6))	sqrt(5-2*sqrt(6))
CubeRoot[2+Sqrt[5]]+CubeRoot[2-Sqrt[5]]	N(cbrt(2+sqrt(5))-cbrt(sqrt(5)-2),50)
simplify cos(pi/5)	cos(pi/5)
cos(2pi/7)+cos(4pi/7)+cos(6pi/7)	N(cos(2*pi/7)+cos(4*pi/7)+cos(6*pi/7),50)
Sin[10 Degree] Sin[50 Degree] Sin[70 Degree]	N(sin(pi/18)*sin(5*pi/18)*sin(7*pi/18),50)
4 ArcTan[1/5] - ArcTan[1/239]	N(4*atan(Rational(1,5))-atan(Rational(1,239)),50)
arctan(1)+arctan(2)+arctan(3)	N(atan(1)+atan(2)+atan(3),50)
Simplify[ArcTan[x]+ArcTan[1/x]]	atan(x)+atan(1/x)
simplify arcsin(sin(10))	N(mp.asin(mp.sin(10)),50)
arccos(cos(5))	N(mp.acos(mp.cos(5)),50)
sin(arccos(x))	sin(acos(x))
15% of 240	36
what is 20 percent of 85	17
17 * 23	391
1/3 + 1/6	Rational(1,2)
lcm of 12, 18 and 30	ilcm(12,18,30)
square root of 144	12
cube root of -27	-3
20! / 18!	20*19
10 choose 3	binomial(10,3)
5^-2	Rational(1,25)
is 97 a prime number?	"True"
is 1 prime	"False"
100th prime	prime(100)
average of 3, 5, 10	6
median of 7, 1, 3, 9	5
log base 10 of 1000	3
log base 2 of 1024	10
ln(e^5)	5
2.5 * 10^3	2500
3.2e-4 * 1e4	Rational(32,10)
sqrt(2) to 50 digits	sqrt(2)
(5+3)*2^2-10/5	30
100 - 25% of 80	80
0.75 as a fraction	Rational(3,4)
1 + 2 + 3 + ... + 100	5050
GCD[2^100-1, 2^60-1]	igcd(2**100-1,2**60-1)
PowerMod[3, 1000, 1009]	pow(3,1000,1009)
PowerMod[7, -1, 26]	pow(7,-1,26)
EulerPhi[1000]	totient(1000)
DivisorSigma[0, 720]	divisor_count(720)
DivisorSigma[1, 28]	56
Fibonacci[100]	fibonacci(100)
Binomial[100, 50]	binomial(100,50)
Prime[1000]	prime(1000)
NextPrime[10^9]	nextprime(10**9)
PrimeQ[2^61-1]	str(isprime(2**61-1))
PrimeQ[2^67-1]	str(isprime(2**67-1))
FactorInteger[2^67-1][[1,1]]	min(factorint(2**67-1))
PrimeQ[2^127-1]	str(isprime(2**127-1))
Mod[2^100, 10^9+7]	2**100%(10**9+7)
Total[IntegerDigits[2^100]]	sum(map(int,str(2**100)))
N[Pi, 50]	pi
N[E^Pi - Pi, 20]	exp(pi)-pi
i^i	exp(-pi/2)
(1+i)^10	expand((1+I)**10)
Abs[3+4I]	5
e^(i pi) + 1	0
Arg[-1-I]	arg(-1-I)
Mean[{2, 4, 4, 4, 5, 5, 7, 9}]	5
Variance[{1, 2, 3, 4}]	Rational(5,3)
StandardDeviation[{2, 4, 6}]	2
HarmonicNumber[10]	harmonic(10)
Gamma[1/2]	sqrt(pi)
Zeta[2]	zeta(2)
ContinuedFraction[415/93][[1]]	continued_fraction(Rational(415,93))[0]
100! / 98!	9900
100!	math.factorial(100)
2^200	2**200
PrimeQ[561]	str(isprime(561))
PrimeQ[341550071728321]	str(isprime(341550071728321))
PrimeQ[318665857834031151167461]	str(isprime(318665857834031151167461))
PrimeQ[10^18+9]	str(isprime(10**18+9))
PrimeQ[2^32+1]	str(isprime(2**32+1))
Mod[-7, 3]	-7%3
Mod[7, -3]	7%-3
Quotient[-7, 2]	-7//2
Floor[-2.5]	-3
Round[2.5]	round(2.5)
sqrt(-4)	2*I
sqrt(-2)*sqrt(-3)	sqrt(-2)*sqrt(-3)
Log[-1]	log(-1)
Log[-E^2]	log(-exp(2))
(-8)^(1/3)	N((-8)**Rational(1,3),50)
CubeRoot[-8]	-2
(-1)^(2/3)	N(exp(2*I*pi/3),50)
ArcSin[2]	N(mp.asin(2),50)
Log[Exp[5 I]]	N(mp.log(mp.exp(5j)),50)
e^(pi sqrt(163)) == 262537412640768744	str(bool(mp.exp(mp.pi*mp.sqrt(163))==262537412640768744))
N[262537412640768744 - E^(Pi Sqrt[163]), 15]	N(262537412640768744-exp(pi*sqrt(163)),50)
Pi == 22/7	"False"
E^Pi > Pi^E	str(bool(mp.exp(mp.pi)>mp.pi**mp.e))
2^100 > 10^30	str(2**100>10**30)
99^100 > 100^99	str(99**100>100**99)
3987^12 + 4365^12 == 4472^12	str(3987**12+4365**12==4472**12)
N[Sin[10^22], 20]	sin(Integer(10)**22)
N[Sqrt[10^40+1] - 10^20, 20]	sqrt(Integer(10)**40+1)-10**20
N[1-Cos[10^-10], 10]	1-cos(Rational(1,10**10))
N[Tan[11], 20]	tan(11)
10^-400 * 10^400	1
123456789 * 987654321	123456789*987654321
123456789123456789 - 123456789123456788	1
last digit of 7^222	7**222%10
Sum[1/k, {k, 1, 100}] > 5	str(bool(harmonic(100)>5))
ArcSin[Sin[3]]	N(mp.asin(mp.sin(3)),50)
Cos[2Pi/7]+Cos[4Pi/7]+Cos[6Pi/7]	-Rational(1,2)
Minimize[x^2+y^2-x,{x,y}]	"{-1/4, {x -> 1/2, y -> 0}}"
Log[E^(5 I)]	N(mp.log(mp.exp(5j)),50)
E^(I Pi/3)	exp(I*pi/3)
D[Haversine[x],x]	diff((1-cos(x))/2,x)
D[Coth[x],x]	diff(coth(x),x)
D[Erfc[x],x]	diff(erfc(x),x)
D[ArcCot[x],x]	diff(atan(1/x),x)
D[ArcCosh[x],x]	diff(log(x+sqrt(x-1)*sqrt(x+1)),x)
D[Sech[x],x]	diff(1/cosh(x),x)
derivative of x^3 sin(x)	diff(x**3*sin(x),x)
derivative of ln(x^2+1)	diff(log(x**2+1),x)
derivative of x^x	diff(x**x,x)
D[Sin[x],{x,2}]	diff(sin(x),x,2)
D[ArcSin[x],x]	diff(asin(x),x)
D[Sqrt[x^2+1],x]	diff(sqrt(x**2+1),x)
integrate x e^x	integrate(x*exp(x),x)
integrate 1/(1+x^2)	atan(x)
integrate x^2 from 0 to 1	Rational(1,3)
expand (x+1)^3	(x+1)**3
factor x^2-1	x**2-1
simplify sin(x)^2+cos(x)^2	1
Simplify[Cosh[x]^2-Sinh[x]^2]	1
Sqrt[8] == 2 Sqrt[2]	"True"
Sqrt[2]+Sqrt[3] == Sqrt[5]	"False"
sum of k^2 from k = 1 to n	n*(n+1)*(2*n+1)/6 if all(6*sum(k*k for k in range(m+1))==m*(m+1)*(2*m+1) for m in range(9)) else 0
Sum[k n,{k,1,n}]	n*n*(n+1)/2
Sum[1/(k(k+1)),{k,1,n}]	1-1/(n+1)
Binomial[50,25]	binomial(50,25)
GCD[84,36]	12
Mod[-7,3]	2
FactorInteger[2^64+1]	"{{274177, 1}, {67280421310721, 1}}" if 274177*67280421310721==2**64+1 and isprime(67280421310721) else "no"
Inverse[{{1,2},{3,4}}]	M([[1,2],[3,4]]).inv()
Det[{{a,b},{c,d}}]	a*d-b*c
Det[{{1,2,3},{4,5,6},{7,8,10}}]	M([[1,2,3],[4,5,6],[7,8,10]]).det()
Eigenvalues[{{2,1},{1,2}}]	[3,1]
N[Pi, 20]	pi
solve a x + b = c for x	(c-b)/a
solve v = u + a t for t	(v-u)/a
solve x^2 - 10000000000x + 1 = 0	[k for k in (5*10**9+sqrt(25*10**18-1),5*10**9-sqrt(25*10**18-1)) if expand(k**2-10**10*k+1)==0]
Solve[Cos[2 x] == Sin[x] && 0 <= x < 2 Pi, x]	[pi*k/6 for k in range(12) if cos(pi*k/3)==sin(pi*k/6)]
Solve[2 Sin[x]^2 == 1 && 0 < x < Pi, x]	[pi*k/4 for k in range(1,4) if 2*sin(pi*k/4)**2==1]
Solve[x^2 == a^2 + 2 a b + b^2, x]	[a+b,-a-b]
Solve[x^2 + 1 == 0, x, Reals]	"{}"
Solve[{4 x - 3 y == 11, 2 x + 5 y == -1}, {x, y}]	list(linsolve([4*x-3*y-11,2*x+5*y+1],x,y))
Solve[{x + y == 5, x y == 4}, {x, y}]	solve([x+y-5,x*y-4],[x,y])
Solve[{x + y + z == 6, x - y + 2 z == 5, 3 x + y - z == 2}, {x, y, z}]	list(linsolve([x+y+z-6,x-y+2*z-5,3*x+y-z-2],x,y,z))
Solve[{x^2 + y^2 == 13, x + y == 5}, {x, y}]	solve([x**2+y**2-13,x+y-5],[x,y])
Solve[{a x + b y == 1, x - y == 0}, {x, y}]	[[1/(a+b),1/(a+b)]]
NSolve[{x^3 + y == 3, x + y^2 == 3}, {x, y}, Reals]	[[w,3-w**3] for w in Poly(x-3+(3-x**3)**2).nroots(n=40) if w.is_real]
Solve[4 x + 7 y == 61 && x > 0 && y > 0, {x, y}, Integers]	[[i,j] for i in range(1,20) for j in range(1,20) if 4*i+7*j==61]
Solve[x^2 - y^2 == 45 && x > 0 && y > 0, {x, y}, Integers]	[[i,j] for i in range(1,50) for j in range(1,50) if i*i-j*j==45]
Reduce[10 x + 15 y == 7, {x, y}, Integers]	"False" if 7%5 else "no"
Solve[x^2 == 2, x, Modulus -> 7]	[k for k in range(7) if k*k%7==2]
FindInstance[x + y == 11 && x y == 24, {x, y}, Integers]	[[3,8]]
Reduce[Exp[x] > 5, x, Reals]	lambda w: exp(w)>5
Reduce[Cos[x] > 1/2 && -Pi < x < Pi, x, Reals]	lambda w: -pi<w<pi and cos(w)>Rational(1,2)
FunctionRange[x/(1 + x^2), x, y]	"-1/2 <= y <= 1/2" if sorted((x/(1+x*x)).subs(x,w) for w in solve(diff(x/(1+x*x),x)))==[-Rational(1,2),Rational(1,2)] else "no"
Eliminate[{x == 2 t + 1, y == t^2 - 3}, t]	"-11 - 2 x + x^2 - 4 y" if expand(-11-2*(2*t+1)+(2*t+1)**2-4*(t**2-3))==0 else "no"
Refine[Sqrt[x^2 y^4], x < 0 && y > 0]	-x*y**2 if all(sqrt(Integer(i)**2*j**4)==-i*j**2 for i in (-3,-1) for j in (1,2)) else 0
PowerExpand[Sqrt[x^2 y^6]]	x*y**3
TrigExpand[Sin[x + y]]	"Cos[y] Sin[x] + Cos[x] Sin[y]" if expand_trig(sin(x+y))==sin(x)*cos(y)+cos(x)*sin(y) else "no"
Minimize[x^2 - 6 x + 2 y^2, {x, y}]	"{-9, {x -> 3, y -> 0}}" if expand((x-3)**2-9+2*y**2-(x**2-6*x+2*y**2))==0 else "no"
Maximize[{x y, 2 x + y == 12}, {x, y}]	"{18, {x -> 3, y -> 6}}" if maximum(x*(12-2*x),x,S.Reals)==18 else "no"
Minimize[x Log[x], x]	"{-1/E, {x -> 1/E}}" if solve(log(x)+1,x)==[exp(-1)] else "no"
Maximize[{5 x + 4 y, 6 x + 4 y <= 24 && x + 2 y <= 6 && x >= 0 && y >= 0}, {x, y}]	"{21, {x -> 3, y -> 3/2}}" if max(5*i+4*j for i,j in ((0,0),(4,0),(0,3),(3,Rational(3,2))))==21 else "no"
Minimize[{5 x + 3 y, 4 x + 3 y >= 19 && x >= 0 && y >= 0}, {x, y}, Integers]	"{20, {x -> 1, y -> 5}}" if min((5*i+3*j,i,j) for i in range(20) for j in range(20) if 4*i+3*j>=19)==(20,1,5) else "no"
Minimize[x^2 + a x + 1, x]	"1 - a^2/4" if expand((x+a/2)**2+1-a**2/4-(x**2+a*x+1))==0 else "no"
solve 2x + 3 > 7	"x > 2"
solve x^2 >= 4	"x <= -2 or x >= 2"
-2x < 6	"x > -3"
solve (x-1)/(x+2) > 0	"x < -2 or x > 1"
|x - 1| <= 2	"-1 <= x <= 3"
domain of sqrt(x-1)	"x >= 1"
range of x^2 + 1	"y >= 1"
asymptotes of (2x+1)/(x-3)	"x = 3"
axis of symmetry of x^2 + 6x + 1	"x = -3"
period of sin 2x	"Pi"
round 3.14159 to 2 decimals	"3.14"
round 2.71828 to 3 decimal places	"2.718"
round 1234 to the nearest hundred	"1200"
round 4567 to 2 significant figures	"4600"
round 0.004567 to 2 significant figures	"0.0046"
round pi to 4 decimal places	str(round(math.pi,4))
17/5 as a mixed number	"3 2/5"
MCMXCIV as a number	"1994"
60 mph to m/s	f"{1609.344*60/3600:.4f}"
72 km/h to m/s	"20 m/s"
12 in to cm	"30.48"
1 nmi to m	"1852"
1 MW to mW	"1000000000 mW"
is 355/113 equal to pi	"False"
sin(10^30)	sin(Integer(10)**30)
solve 2x + 1 > 5	"x > 2"
'''.strip().split('\n') if '\t' in l)

HEADS = {'Sqrt': 'sqrt', 'Exp': 'exp', 'Log': 'log', 'Sin': 'sin', 'Cos': 'cos', 'Tan': 'tan', 'Sinh': 'sinh', 'Cosh': 'cosh', 'Tanh': 'tanh', 'ArcTan': 'atan', 'ArcSin': 'asin', 'ArcCos': 'acos', 'Abs': 'Abs', 'Pi': 'pi'}

def stored(text):
    """A stored formula as a SymPy expression (or a list of them). Brackets after a name are a call, round ones a product."""
    w = re.sub(r'\d*\.\d+', lambda m: f'Rational("{m[0]}")', text.strip())
    w = re.sub(r'(?<![\w".])(\d+)(?![\w".])', r'Integer(\1)', re.sub(r'(?<![\w".])(\d+)(?=[A-Za-z])', r'\1 ', w))
    w = re.sub(r'(?<!Integer)(?<!Rational)(?<=[\w)\]]) *(?=\()', '*', w)
    w = re.sub(r'(?<=[\w)\]]) *(?=(?:Integer|Rational)\()|(?<=[)\]]) *(?=[A-Za-z])|(?<=\w) +(?=[A-Za-z])', '*', w)
    w = re.sub(r'\b[A-Z][A-Za-z]*\b', lambda m: HEADS.get(m[0], m[0]), w)
    return eval(w.translate(str.maketrans('[]{}', '()[]')).replace('^', '**'))

def numbers(e):
    return e if isinstance(e, (list, tuple)) else e.tolist() if isinstance(e, MatrixBase) else None

def same(s, w, digits=None):
    """Two values, leaf by leaf; formulas at six points, two of them complex."""
    ls, lw = numbers(s), numbers(w)
    if ls is not None or lw is not None:
        return ls is not None and lw is not None and len(ls) == len(lw) and all(same(i, j, digits) for i, j in zip(ls, lw))
    if isinstance(w, bool) or w in (true, false):
        return bool(w) == (s in (True, true))
    s, w = sympify(s), sympify(w)
    names = sorted(s.free_symbols | w.free_symbols, key=str)
    for i in range(6 if names else 1):
        at = {k: Rational(137 + 59 * i + 31 * j, 97 + 10 * j) * (-1) ** (i // 2 * (j + 1)) + (I * Rational(3 + j, 7) if i > 3 else 0) for j, k in enumerate(names)}
        g, h = (mp.mpmathify(N(e.subs(at), 60)) for e in (s, w))
        if abs(g - h) > (mp.mpf(10) ** -digits if digits else mp.mpf(10) ** -35) * max(1, abs(h)) and (digits or abs(g - h) > mp.mpf(10) ** -45):
            return False
    return True

def decimals(text):
    """Significant digits a stored decimal is written with."""
    m = re.search(r'\d*\.\d+', text)
    return len(m[0].replace('.', '').lstrip('0')) - 1 if m and '/' not in text else None

FIXED = {'solve |x-3| = 5': 'Abs(x-3)-5', 'solve |2x+1| = -3': 'Abs(2*x+1)+3', 'solve |x| = |x-4|': 'Abs(x)-Abs(x-4)', 'solve |x^2-4| = 3x': 'Abs(x**2-4)-3*x', 'solve |x-1| + |x+2| = 5': 'Abs(x-1)+Abs(x+2)-5',
         'solve |x-1| + |x+2| = 2': 'Abs(x-1)+Abs(x+2)-2', 'solve x*|x| = -4': 'x*Abs(x)+4', 'solve ||x|-2| = 1': 'Abs(Abs(x)-2)-1', 'solve |x| = x^2': 'Abs(x)-x**2', 'solve log base 2 of x = 5': 'log(x)/log(2)-5',
         'solve log_2(x) + log_x(2) = 5/2': 'log(x)/log(2)+log(2)/log(x)-Rational(5,2)', 'solve log10(x) = -2': 'log(x)/log(10)+2', 'roots of x^2 - 2': 'x**2-2', 'zeros of x^2 - 9': 'x**2-9'}

def equation(ask):
    """Left side minus right side of the one equation in x (or t) a question holds, else None."""
    if ask in FIXED:
        return eval(FIXED[ask])
    if m := re.match(r'(?:N?Solve|FindRoot)\[(.*?)==(.*?)(?:,.*)\]$', ask):
        w = [m[1], m[2]]
        if '{' in ask or '&&' in ask or ' a' in ask or 'Modulus' in ask:
            return None
        sides = [stored(s) for s in w]
        return sides[0] - sides[1]
    s = re.sub(r'\b(solve|for x:|step by step|show steps|find x if|what is x if|find x|for t|for real x|over the reals)', '', ask).strip()
    if s.count('=') != 1 or re.search(r'[<>,|\[]| and ', s) or not re.fullmatch(r'[-+*/^().=\w\s]+', s):
        return None
    f = [parse_expr(re.sub(r'(?<![\w.])\d*\.\d+', lambda m: f'({Rational(m[0])})', w).replace('10^-20', '(1/10^20)'), {'x': x, 'e': E, 'ln': log, 't': x, 'log': log, 'pi': pi, 'arcsin': asin, 'arctan': atan}, transformations=standard_transformations + (convert_xor, implicit_multiplication_application), evaluate=True) for w in s.split('=')]
    return f[0] - f[1] if (f[0] - f[1]).free_symbols <= {x} else None

def value_at(f, w):
    try:
        g = f(w)
        return mp.mpc(g)
    except (ZeroDivisionError, ValueError, TypeError, OverflowError):
        return None

def real_roots_of(e):
    """Real roots by changes of sign and by places where the size dips to zero, on a grid fine near 0 and wide outside."""
    f = lambdify(x, e, 'mpmath')
    grid = [mp.mpf(s) * mp.mpf(10) ** (mp.mpf(k) / 60) for s in (-1, 1) for k in range(-360, 660)] + [mp.mpf(k) / 64 + mp.mpf(1) / 1000003 for k in range(-1400, 1400)]
    grid.sort()
    w, out = [value_at(f, g) for g in grid], set()
    def add(g):
        h = value_at(f, g)
        if h is not None and abs(h) < mp.mpf(10) ** -25 and all(abs(g - o) > mp.mpf(10) ** -14 * max(1, abs(g)) for o in out):
            out.add(g)
    for i in range(len(grid) - 1):
        l, m = w[i], w[i + 1]
        if l is None or m is None or abs(l.imag) > 1e-40 or abs(m.imag) > 1e-40:
            continue
        if l.real * m.real <= 0:
            lo, hi = grid[i], grid[i + 1]
            for _ in range(190):
                mid = (lo + hi) / 2
                h = value_at(f, mid)
                if h is None:
                    break
                lo, hi = (mid, hi) if h.real * l.real > 0 else (lo, mid)
            add((lo + hi) / 2)
    for g in [mp.mpf(k) / 12 for k in range(-240, 1200)]:
        add(g)
    return out

def check_roots(ask, text):
    e = equation(ask)
    if e is None:
        return None
    roots = [N(k, 60) for k in stored(re.sub(r'\}, \{', ', ', re.sub(r'x -> ', '', text)).replace('{{', '{').replace('}}', '}'))]
    loose = mp.mpf(10) ** -((decimals(text) or 41) - 1)
    for k in roots:
        w = value_at(lambdify(x, e, 'mpmath'), mp.mpmathify(k))
        size = max(1, abs(mp.mpmathify(k))) ** 3
        if w is None or abs(w) > loose * size:
            return f'{k} is no root: {w}'
    num = together(e).as_numer_denom()[0]
    if e.is_polynomial(x):
        want = {complex(k) for k in roots}
        all_ = [mp.mpmathify(k) for k in Poly(Poly(e, x).as_expr() if Poly(e, x).degree() < 1 else Mul(*[g for g, _ in factor_list(nsimplify(e))[1]]), x).nroots(n=40, maxsteps=900)] if e.has(x) and Poly(e, x).degree() else []
        if 'Reals' in ask or 'reals' in ask:
            all_ = [k for k in all_ if abs(mp.im(k)) < 1e-30]
    else:
        all_ = real_roots_of(e)
        roots = [k for k in roots if abs(im(k)) < 1e-30]
    return True if len(all_) == len(set(roots)) else f'{len(roots)} stored, {len(all_)} found: {[mp.nstr(k, 12) for k in all_]}'

def in_order(rows):
    """Solutions sorted by size, each one as a list."""
    rows = [list(k) if isinstance(k, (list, tuple, Tuple)) else [k] for k in rows]
    return sorted(rows, key=lambda k: [(round(float(re_), 9), round(float(im_), 9)) for re_, im_ in (N(sympify(e).subs({a: 2, b: 5}), 30).as_real_imag() for e in k)])

def check_value(ask, text):
    code = VALUES[ask]
    w = eval(code, globals())
    if isinstance(w, str) or isinstance(w, tuple):
        words = [w] if isinstance(w, str) else list(w)
        flat = re.sub(r'\s+', '', text).lower()
        missing = [k for k in words if re.sub(r'\s+', '', k).lower() not in flat]
        return True if not missing else f'{missing} not in it'
    if callable(w):  # a region: the stored condition at points
        e = read(text.replace('Log[5]', '1.60943791243').replace('Pi/3', '1.0471975512'))
        from fields.algebra import holds_at
        bad = [k for k in [Rational(i, 8) for i in range(-96, 97)] if holds_at(e, Rat(k), 'x') != bool(w(k))]
        return True if not bad else f'not the same at {bad[:4]}'
    ways = re.split(r' \|\| ', text)
    if '->' in text and isinstance(w, (list, tuple)):
        w, ways = in_order(w), [str(s) for s in ways]
        return True if any(same(in_order(stored(re.sub(r'\w+ -> ', '', s))), w, 11 if decimals(s) else None) for s in ways) else f'here {w}'
    return True if any(same(stored(s), w, decimals(s)) for s in ways) else f'here {w}'

def Rat(k):
    from fractions import Fraction
    return Fraction(int(k.p), int(k.q))

def main():
    good, bad, left, used = {}, [], {}, set()
    for name in FILES:
        for l in (TESTS / name).read_text().splitlines():
            if not l or l.startswith('#') or '\t' not in l:
                continue
            f = l.split('\t')
            kind, text = (f[1].split(' ', 1) + [''])[:2] if name.startswith('depth') else (f[1].strip('?'), f[2] if len(f) > 2 else '')
            try:
                r = check_value(f[0], text) if f[0] in VALUES else check_roots(f[0], text) if kind == 'roots' else None
            except Exception as e:  # noqa: BLE001
                r = f'NOT WORKED OUT: {type(e).__name__}: {e}'
            used.add(f[0])
            if r is None:
                left[name] = left.get(name, []) + [f[0]]
            elif r is True:
                good[name] = good.get(name, 0) + 1
            else:
                bad.append(f'DIFFERS {name}: {f[0]!r}: stored {text!r}: {r}')
    print(*bad, sep='\n')
    for name in FILES:
        print(f'{name}: {good.get(name, 0)} hold, {len(left.get(name, []))} not checked')
        if '-v' in sys.argv:
            print('   ', left.get(name))
    lost = [k for k in VALUES if k not in used]
    print(f'{sum(good.values()) + len(bad)} stored answers checked, {sum(good.values())} hold, {len(bad)} differ', *(f'not found: {k}' for k in lost), sep='\n  ')
    return bad or lost

if __name__ == '__main__':
    sys.exit(bool(main()))
