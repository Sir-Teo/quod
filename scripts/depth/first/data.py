"""Tables of numbers: summaries, fits, groups, values over time."""
import statistics as stt
from fractions import Fraction as F
import sympy as sp
from sympy import Rational as Q
from make import *

L = lambda v: '{' + ', '.join(L(i) if isinstance(i, (list, tuple)) else str(i) for i in v) + '}'
sig = lambda v, n=5: mp.nstr(mp.mpf(v), n)
mean = lambda v: mp.fsum(mp.mpf(str(i)) for i in v)/len(v)
topic('one list of numbers')
D = [23, 7, 31, 14, 18, 7, 26, 40]
exact(f'Mean[{L(D)}]', Q(sum(D), 8)); exact(f'Median[{L(D)}]', Q(41, 2), 'python'); assert stt.median(D) == 20.5
exact(f'Variance[{L(D)}]', Q(*F(stt.variance([F(i) for i in D])).as_integer_ratio()), 'python')
close(f'StandardDeviation[N[{L(D)}]]', mp.sqrt(mp.mpf(F(stt.variance([F(i) for i in D])).numerator)/F(stt.variance([F(i) for i in D])).denominator))
exact(f'Commonest[{L(D)}]', [7], 'python')
exact('WeightedData[{70, 80, 95}, {1, 2, 5}] // Mean', Q(705, 8), 'python')
exact(f'TrimmedMean[{L(D)}, 1/8]', Q(119, 6), 'hand'); assert F(sum(sorted(D)[1:-1]), 6) == F(119, 6)
exact('GeometricMean[{4, 6, 9}]', 6, 'hand'); exact('HarmonicMean[{2, 3, 6}]', 3, 'hand')
exact('Rescale[{5, 10, 25}]', [0, Q(1, 4), 1], 'hand')
exact('Standardize[{1, 2, 3}]', [-1, 0, 1], 'hand')
exact('BinCounts[{1, 3, 4, 4, 7, 9}, {0, 10, 5}]', [4, 2], 'python')
says('skewness of 2, 3, 3, 4, 10', sig(mean([(i - 4.4)**3 for i in (2, 3, 3, 4, 10)])/mean([(i - 4.4)**2 for i in (2, 3, 3, 4, 10)])**1.5, 4), 'mpmath')
says('average of 72 and 90 weighted 1 and 5', '87')
says('grades 2 (weight 3), 4 (weight 1), weighted average', '2.5 || 5/2')
says('90th percentile of 1 to 100', '90 || 90.1 || 90.5 || 90.9')
topic('two lists')
X, Y = [1, 2, 3, 5, 8], [2.1, 3.9, 6.2, 9.8, 16.3]
mx, my = mean(X), mean(Y); sxx = mp.fsum((x - mx)**2 for x in X); sxy = mp.fsum((x - mx)*(mp.mpf(str(y)) - my) for x, y in zip(X, Y)); syy = mp.fsum((mp.mpf(str(y)) - my)**2 for y in Y)
b1, b0 = sxy/sxx, my - sxy/sxx*mx
pts = L(zip(X, Y))
close(f'Correlation[{L(X)}, {L(Y)}]', sxy/mp.sqrt(sxx*syy))
close(f'Covariance[{L(X)}, {L(Y)}]', sxy/4)
topic('fits')
x = sp.Symbol('x')
t(f'Fit[{pts}, {{1, x}}, x]', f'close {code(b0)} + {code(b1)} x', 'mpmath')
says(f'line of best fit for (1, 2.1), (2, 3.9), (3, 6.2), (5, 9.8), (8, 16.3)', sig(b1, 4) + ' & 0.0338 || ' + sig(b1, 4) + ' & -0.0338', 'mpmath'); assert sig(b0, 3) == '-0.0338'
close(f'LinearModelFit[{pts}, x, x]["RSquared"]', sxy**2/sxx/syy)
close(f'LinearModelFit[{pts}, x, x]["BestFitParameters"]', [b0, b1])
close(f'LinearModelFit[{pts}, x, x][4]', b0 + 4*b1)
A = sp.Matrix([[1, 1, 2], [1, 2, 1], [1, 3, 5], [1, 4, 2], [1, 5, 4]]); yv = sp.Matrix([5, 6, 13, 9, 15]); par = (A.T*A).LUsolve(A.T*yv)
close('LinearModelFit[{{1, 2, 5}, {2, 1, 6}, {3, 5, 13}, {4, 2, 9}, {5, 4, 15}}, {u, v}, {u, v}]["BestFitParameters"]', list(par), 'sympy')
P2 = [(0, 1.1), (1, 1.9), (2, 5.2), (3, 9.8), (4, 17.3)]
V = sp.Matrix([[1, i, i*i] for i, _ in P2]); q2 = (V.T*V).LUsolve(V.T*sp.Matrix([sp.Rational(str(j)) for _, j in P2]))
t(f'Fit[{L(P2)}, {{1, x, x^2}}, x]', 'close ' + ' + '.join(f'({code(mp.mpf(sp.N(c, 20)))}) x^{i}' for i, c in enumerate(q2)), 'sympy')
E3 = [(0, 5.2), (1, 3.1), (2, 1.9), (3, 1.2), (4, .7)]
f = lambda a, b: [mp.fsum((mp.mpf(str(j)) - a*mp.exp(-b*i))*mp.exp(-b*i) for i, j in E3), mp.fsum((mp.mpf(str(j)) - a*mp.exp(-b*i))*i*mp.exp(-b*i) for i, j in E3)]
ab = mp.findroot(f, (5, .5))
t(f'FindFit[{L(E3)}, a Exp[-b x], {{a, b}}, x]', f'close {{a -> {code(ab[0])}, b -> {code(ab[1])}}}', 'mpmath')
t(f'NonlinearModelFit[{L(E3)}, a Exp[-b x], {{a, b}}, x]["BestFitParameters"]', f'close {{a -> {code(ab[0])}, b -> {code(ab[1])}}}', 'mpmath')
g = lambda a: mp.findroot(lambda b: f(a, b)[1], .4)
t(f'FindFit[{L(E3)}, {{a Exp[-b x], a <= 5}}, {{a, b}}, x]', f'close(1e-5) {{a -> 5, b -> {code(g(mp.mpf(5)))}}}', 'mpmath'); assert ab[0] > 5
S3 = [(-2, 0), (-1, 0), (0, 1), (1, 0), (2, 1), (3, 1)]
lg = mp.findroot(lambda a, b: [mp.fsum(j - 1/(1 + mp.exp(-a - b*i)) for i, j in S3), mp.fsum(i*(j - 1/(1 + mp.exp(-a - b*i))) for i, j in S3)], (0, 1))
close(f'LogitModelFit[{L(S3)}, x, x][0]', 1/(1 + mp.exp(-lg[0])), tol='1e-5')
C3 = [(0, 2), (1, 3), (2, 7), (3, 11)]
ps = mp.findroot(lambda a, b: [mp.fsum(j - mp.exp(a + b*i) for i, j in C3), mp.fsum(i*(j - mp.exp(a + b*i)) for i, j in C3)], (.7, .5))
close(f'GeneralizedLinearModelFit[{L(C3)}, x, x, ExponentialFamily -> "Poisson"]["BestFitParameters"]', list(ps), tol='1e-5')
topic('tables')
t('PivotTable[Tabular[{{"n", 1, 4}, {"n", 2, 6}, {"m", 1, 5}, {"n", 1, 3}}, {"k", "q", "v"}], "k", "q", "v" -> Total]', 'says 7 & 6 & 5')
t('KeyValueMap[List, GroupBy[{{"r", 2}, {"s", 5}, {"r", 9}}, First -> Last, Mean]]', 'value {{"r", 11/2}, {"s", 5}}')
t('JoinAcross[{<|"i" -> 1, "a" -> 3|>, <|"i" -> 2, "a" -> 4|>}, {<|"i" -> 2, "b" -> 8|>}, "i"]', 'value {<|"i" -> 2, "a" -> 4, "b" -> 8|>}')
t('DeleteMissing[{3, Missing[], 5}]', 'value {3, 5}')
t('SortBy[{<|"n" -> "u", "v" -> 5|>, <|"n" -> "w", "v" -> 2|>}, #v &][[1, "n"]]', 'value "w"')
says('sql: select shop, sum(sold) from (values (\'A\', 5), (\'B\', 3), (\'A\', 4)) as t(shop, sold) group by shop', 'A & 9 & B & 3')
topic('groups and neighbours')
t('Sort[Map[Sort, FindClusters[{1, 2, 3, 20, 21, 22, 60}, 3]]]', 'value {{60}, {1, 2, 3}, {20, 21, 22}} || {{1, 2, 3}, {20, 21, 22}, {60}}')
exact('Nearest[{3, 8, 15, 22}, 10]', [8], 'hand')
t('Nearest[{2 -> "p", 6 -> "q", 9 -> "r"}, 7]', 'value {"q"}')
t('Nearest[{"salt", "malt", "gold"}, "halt"]', 'value {"salt", "malt"}')
t('Classify[{1 -> "low", 2 -> "low", 8 -> "high", 9 -> "high"}, 7.5, Method -> "NearestNeighbors"]', 'value "high"')
exact('EuclideanDistance[{1, 2}, {4, 6}]', 5, 'hand')
says('PrincipalComponents[{{1., 1.}, {2., 2.}, {3., 3.}}]', '1.41421 & 0', 'hand')
topic('values over time')
exact('MovingAverage[{3, 8, 4, 6, 2}, 3]', [5, 6, 4], 'hand')
exact('MovingAverage[{3, 8, 4, 6}, {1, 1, 2}]', [Q(19, 4), 6], 'hand')
exact('ExponentialMovingAverage[{4, 8, 6}, 1/2]', [4, 6, 6], 'hand')
exact('TimeSeries[{{0, 2}, {2, 6}, {4, 5}}][1]', 4, 'hand')
W = [5, 8, 6, 9, 7]
exact(f'CorrelationFunction[{L(W)}, 1]', Q(sum((W[i] - 7)*(W[i + 1] - 7) for i in range(4)), sum((i - 7)**2 for i in W)), 'python')
says('anomalies in 10, 11, 9, 10, 48, 12', '48')
exact('Accumulate[{2, 5, 1}]/Range[3]', [2, Q(7, 2), Q(8, 3)], 'hand')
says('average growth per year from 120 to 180 in 6 years', '6.99 % || 6.991 || 0.0699', 'python'); assert abs(1.5**(1/6) - 1.0699) < 1e-4
says('index with base 2020 = 100 of 50 in 2020 and 65 in 2024', '130')
