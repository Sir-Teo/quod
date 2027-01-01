"""Checks what our own tests say is right in the field "chance" (figures, dates, money, units, graphs), without Quod.

Every line of TRUTHS is a question of a stored test and how to work it out here with SciPy, NumPy, NetworkX or plain Python. The
stored answer must hold what comes out, to the digits it is written with. `a || b` in a test are two accepted ways to say it: one
has to hold it, and an alternative that does not is named, for it may be another convention or a mistake.

    <python with the judges' libraries> stored_chance.py
"""
import datetime, math, re, sys
from fractions import Fraction as F
from pathlib import Path
import mpmath, networkx as nx, numpy as np
from scipy import integrate, optimize, stats as st
from zoneinfo import ZoneInfo

TESTS = Path(__file__).resolve().parents[1]
D = datetime.date
DAY = datetime.timedelta(1)
C = math.comb
said = lambda x: f'{x.day} {x:%B %Y}'  # noqa: E731
def loan(p, i, n, k=12):
    i = F(str(i)) / 100 / k
    return float(p * i / (1 - (1 + i) ** -n))
def grow(p, i, n, k=1):
    return float(p * (1 + F(str(i)) / 100 / k) ** (n * k))
def work(a, n):
    while n:
        a += DAY
        n -= a.weekday() < 5
    return a
def workdays(a, b):
    return sum((a + i * DAY).weekday() < 5 for i in range((b - a).days + 1))
def easter(y):
    g = y % 19
    c = y // 100
    h = (c - c // 4 - (8 * c + 13) // 25 + 19 * g + 15) % 30
    i = h - h // 28 * (1 - 29 // (h + 1) * ((21 - g) // 11))
    k = i - (y + y // 4 + i + 2 - c + c // 4) % 7
    m = 3 + (k + 40) // 44
    return D(y, m, k + 28 - 31 * (m // 4))
def zone(t, a, b):
    return datetime.datetime(*t, tzinfo=ZoneInfo(a)).astimezone(ZoneInfo(b))
def hours(a, b, *t):
    return (datetime.datetime(*t, tzinfo=ZoneInfo(a)).utcoffset() - datetime.datetime(*t, tzinfo=ZoneInfo(b)).utcoffset()).total_seconds() / 3600
def root(f, a, b):
    return optimize.brentq(f, a, b, xtol=1e-15)
def npv(i, v):
    return sum(x / (1 + i) ** k for k, x in enumerate(v))
def call(s, k, t, r, v):
    d = (math.log(s / k) + (r + v * v / 2) * t) / v / math.sqrt(t)
    return s * st.norm.cdf(d) - k * math.exp(-r * t) * st.norm.cdf(d - v * math.sqrt(t))
def words(n, *same):
    return math.factorial(n) // math.prod(map(math.factorial, same))
def coins(n, v):
    w = [1] + [0] * n
    for c in v:
        for i in range(c, n + 1):
            w[i] += w[i - c]
    return w[n]
X, Y = [1, 2, 3, 5, 8], [2.1, 3.9, 6.2, 9.8, 16.3]
L = st.linregress(X, Y)
A8 = [23, 7, 31, 14, 18, 7, 26, 40]
U, V = [5.1, 6.0, 5.6, 6.4, 5.9, 6.2], [4.8, 5.3, 5.0, 5.9, 5.2]
# the minimum of a fit is where its gradient is 0, which holds more digits than looking for the lowest place
E5 = [5.2, 3.1, 1.9, 1.2, .7]
def zero(f, x):
    mpmath.mp.dps = 30
    return [float(v) for v in mpmath.findroot(f, x)]
mexp = mpmath.exp
rest = lambda a, b: [(a * mexp(-b * i) - y, mexp(-b * i), i) for i, y in enumerate(E5)]  # noqa: E731
decay = zero(lambda a, b: [sum(r * q for r, q, i in rest(a, b)), sum(r * q * i for r, q, i in rest(a, b))], (5, .5))
least = float(mpmath.findroot(lambda b: sum(r * q * i for r, q, i in rest(5, b)), .5))
logit = zero(lambda a, b: [sum(k * (1 / (1 + mexp(-a - b * x)) - y) for k, x, y in ((1 if j == 0 else x, x, y) for x, y in zip(range(-2, 4), [0, 0, 1, 0, 1, 1]))) for j in (0, 1)], (0, 1))
pois = zero(lambda a, b: [sum((i if j else 1) * (mexp(a + b * i) - y) for i, y in enumerate([2, 3, 7, 11])) for j in (0, 1)], (.6, .6))
G4 = nx.Graph()
G4.add_weighted_edges_from([(1, 2, 4), (1, 3, 1), (3, 2, 2), (2, 4, 5), (3, 4, 9)])
PI = math.pi
e = math.exp
now = D(2026, 12, 31)   # the day of the depth and everyday tests
then = D(2026, 12, 23)  # the day of tests/ask/dates.tsv
sig = math.sqrt

TRUTHS = {
 'depth/first/chance.tsv': '''
PDF[NormalDistribution[2, 3], 5]	st.norm.pdf(5,2,3)
CDF[NormalDistribution[100, 15], 120]	st.norm.cdf(120,100,15)
PDF[BinomialDistribution[8, 1/4], 3]	F(C(8,3)*3**5,4**8)
CDF[PoissonDistribution[3], 2]	st.poisson.cdf(2,3)
SurvivalFunction[ExponentialDistribution[1/4], 6]	e(-1.5)
CDF[HypergeometricDistribution[4, 6, 15], 1]	F(C(9,4)+6*C(9,3),C(15,4))
PDF[LogNormalDistribution[1/2, 2], 3.]	st.lognorm.pdf(3,2,scale=e(.5))
CDF[WeibullDistribution[2, 5], 4.]	st.weibull_min.cdf(4,2,scale=5)
CDF[CauchyDistribution[0, 1], 2.]	st.cauchy.cdf(2)
PDF[LaplaceDistribution[1, 2], 0.]	st.laplace.pdf(0,1,2)
CDF[LogisticDistribution[0, 2], 3.]	st.logistic.cdf(3,0,2)
CDF[ParetoDistribution[2, 3], 5.]	st.pareto.cdf(5,3,scale=2)
CDF[FRatioDistribution[4, 7], 3.]	st.f.cdf(3,4,7)
PDF[NegativeBinomialDistribution[3, 1/2], 4]	F(C(6,2),2**7)
PDF[MultinomialDistribution[5, {1/2, 1/3, 1/6}], {2, 2, 1}]	F(30,4*9*6)
CDF[TriangularDistribution[{0, 6}, 2], 3]	F(5,8)
Quantile[NormalDistribution[], 0.9]	st.norm.ppf(.9)
Quantile[ChiSquareDistribution[6], 0.95]	st.chi2.ppf(.95,6)
Quantile[StudentTDistribution[9], 0.975]	st.t.ppf(.975,9)
PDF[MultinormalDistribution[{0, 0}, {{2, 0}, {0, 8}}], {0, 0}]	1/(2*PI*4)
Mean[GammaDistribution[3, 5]]	15
Variance[UniformDistribution[{2, 14}]]	12
Skewness[ExponentialDistribution[r]]	st.expon.stats(moments='s')
Kurtosis[NormalDistribution[4, 2]]	3
Moment[PoissonDistribution[2], 3]	round(sum(k**3*st.poisson.pmf(k,2) for k in range(80)),9)
Median[ExponentialDistribution[3]]	math.log(2)/3
HazardFunction[ExponentialDistribution[7], t]	7
Entropy[NormalDistribution[0, 1]]	st.norm.entropy()
Mean[ProbabilityDistribution[3 x^2/8, {x, 0, 2}]]	F(3,2)
CDF[MixtureDistribution[{1, 3}, {NormalDistribution[], NormalDistribution[4, 1]}], 1.]	(st.norm.cdf(1)+3*st.norm.cdf(-3))/4
Mean[TruncatedDistribution[{0, Infinity}, NormalDistribution[]]]	st.halfnorm.mean()
Mean[TransformedDistribution[2 u + 5, Distributed[u, ExponentialDistribution[4]]]]	F(11,2)
Mean[OrderDistribution[{UniformDistribution[{0, 1}], 4}, 4]]	F(4,5)
CDF[EmpiricalDistribution[{2, 4, 4, 9}], 4]	F(3,4)
Mean[CensoredDistribution[{0, 2}, ExponentialDistribution[1]]]	integrate.quad(lambda x: e(-x),0,2)[0]
Probability[x > 2, Distributed[x, ExponentialDistribution[1/2]]]	e(-1)
Probability[a + b == 9, {	F(sum(a+b==9 for a in range(1,7) for b in range(1,7)),36)
Probability[x < y, {	F(1,5)
Probability[Conditioned[k >= 5, k > 3]	F(2,3)
Expectation[x^2, Distributed[x, UniformDistribution[{0, 3}]]]	3
Expectation[x y, {	4
NProbability[x > 2, Distributed[x, NormalDistribution[1, 1]]]	st.norm.sf(1)
probability of exactly 2 sixes in 7 rolls of a die	F(21*5**5,6**7)
probability of at least one ace in a hand of 5 cards	1-F(C(48,5),C(52,5))
4 red and 6 blue balls, two are drawn	F(2,15)
A test finds 95% of the ill	F(95*2,95*2+4*98)
how many people for a 50% chance of a shared birthday	next(n for n in range(2,99) if 1-math.prod(F(365-i,365) for i in range(n))>=F(1,2))
expected number of rolls until a six	6
odds of 3 to 2 as a probability	F(3,5)
TTest[{{5.1, 6.0, 5.6, 6.4, 5.9, 6.2}, {4.8	st.ttest_ind(U,V,equal_var=False).pvalue
TTest[{5.1, 6.0, 5.6, 6.4, 5.9, 6.2}, 5.5]	st.ttest_1samp(U,5.5).pvalue
one-sample t test of	st.ttest_1samp(U,5.5).pvalue
ZTest[{5.1, 6.0, 5.6, 6.4, 5.9, 6.2}, 0.36, 5]	2*st.norm.sf(abs(np.mean(U)-5)*sig(6/.36))
chi-square test of independence for {{18, 7}	st.chi2_contingency([[18,7],[11,14]],correction=False)[1]
fisher exact test for {{18, 7}	st.fisher_exact([[18,7],[11,14]])[1]
AnovaTest[{{3, 5, 4}	st.f_oneway([3,5,4],[6,8,7],[5,4,6]).pvalue
MannWhitneyTest[{{3, 7, 8, 12}	st.mannwhitneyu([3,7,8,12],[9,13,15,20,21],method='exact').pvalue
KolmogorovSmirnovTest[{0.2, 0.5	st.kstest([.2,.5,.9,1.4,2.2,3.1],'expon').statistic
VarianceTest[{5.1, 6.0, 5.6, 6.4, 5.9, 6.2}, 1/4]	(lambda c: 2*min(st.chi2.cdf(c,5),st.chi2.sf(c,5)))(5*np.var(U,ddof=1)*4)
95% confidence interval for the mean of 5.1	*st.t.interval(.95,5,np.mean(U),st.sem(U))
95% confidence interval for a proportion, 40 of 100, wilson	*st.binomtest(40,100).proportion_ci(method='wilson')
EstimatedDistribution[{4, 1, 3, 4}	3
sample size to estimate a proportion within 3%	math.ceil((st.norm.ppf(.975)/.06)**2)
PDF[DiscreteMarkovProcess[	np.linalg.matrix_power(np.array([[.5,.5],[.25,.75]]),3)[0,1]
stationary distribution of the markov chain	F(1,3),F(2,3)
Mean[WienerProcess[2, 3][5]]	10
Variance[WienerProcess[2, 3][5]]	45
Probability[n[2] == 3	st.poisson.pmf(3,3)
average number waiting in an M/M/1 queue	F(9,10)''',
 'depth/first/data.tsv': '''
Mean[{23	F(sum(A8),8)
Median[{23	np.median(A8)
Variance[{23	np.var(A8,ddof=1)
StandardDeviation[N[{23	np.std(A8,ddof=1)
Commonest[{23	7
WeightedData[	F(70+160+475,8)
TrimmedMean[	st.trim_mean(A8,1/8)
GeometricMean[	st.gmean([4,6,9])
HarmonicMean[	st.hmean([2,3,6])
Rescale[	0,F(1,4),1
Standardize[	-1,0,1
BinCounts[	*np.histogram([1,3,4,4,7,9],[0,5,10])[0]
skewness of 2, 3, 3, 4, 10	st.skew([2,3,3,4,10])
average of 72 and 90 weighted 1 and 5	87
grades 2 (weight 3), 4 (weight 1)	F(5,2)
90th percentile of 1 to 100	np.percentile(range(1,101),90,method='inverted_cdf')
Correlation[{1, 2, 3	np.corrcoef(X,Y)[0,1]
Covariance[{1, 2, 3	np.cov(X,Y)[0,1]
Fit[{{1, 2.1}	L.intercept,L.slope
line of best fit for (1, 2.1)	L.slope,abs(L.intercept)
LinearModelFit[{{1, 2.1}, {2, 3.9}, {3, 6.2}, {5, 9.8}, {8, 16.3}}, x, x]["RSquared"]	L.rvalue**2
LinearModelFit[{{1, 2.1}, {2, 3.9}, {3, 6.2}, {5, 9.8}, {8, 16.3}}, x, x]["BestFitParameters"]	L.intercept,L.slope
LinearModelFit[{{1, 2.1}, {2, 3.9}, {3, 6.2}, {5, 9.8}, {8, 16.3}}, x, x][4]	L.intercept+4*L.slope
LinearModelFit[{{1, 2, 5}	*np.linalg.lstsq(np.array([[1,1,2],[1,2,1],[1,3,5],[1,4,2],[1,5,4]]),np.array([5,6,13,9,15]),rcond=None)[0]
Fit[{{0, 1.1}	*(round(v,12) for v in np.polyfit(range(5),[1.1,1.9,5.2,9.8,17.3],2)[::-1])
FindFit[{{0, 5.2}, {1, 3.1}, {2, 1.9}, {3, 1.2}, {4, 0.7}}, a Exp	*decay
NonlinearModelFit[{{0, 5.2}	*decay
FindFit[{{0, 5.2}, {1, 3.1}, {2, 1.9}, {3, 1.2}, {4, 0.7}}, {a Exp	5,least
LogitModelFit[	1/(1+e(-logit[0]))
GeneralizedLinearModelFit[	*pois
PivotTable[	7,6,5
KeyValueMap[List, GroupBy	F(11,2),5
Nearest[{3, 8	8
EuclideanDistance[	5
PrincipalComponents[	sig(2),0
MovingAverage[{3, 8, 4, 6, 2}, 3]	5,6,4
MovingAverage[{3, 8, 4, 6}, {1, 1, 2}]	F(3+8+8,4),6
ExponentialMovingAverage[	4,6,6
TimeSeries[	4
CorrelationFunction[	(lambda v: float(sum(v[1:]*v[:-1])/sum(v*v)))(np.array([5,8,6,9,7.])-7)
anomalies in	48
Accumulate[	2,F(7,2),F(8,3)
average growth per year from 120 to 180 in 6 years	100*(1.5**(1/6)-1)
index with base 2020	130''',
 'depth/first/dates.tsv': '''
DateObject[{2027, 5, 14}]	said(D(2027,5,14))
DateObject["14 May 2027"]	said(D(2027,5,14))
Today	said(now)
Tomorrow	said(now+DAY)
NextDate["Monday"]	said(next(now+i*DAY for i in range(1,8) if (now+i*DAY).weekday()==0))
NextDate[Wednesday]	said(next(now+i*DAY for i in range(1,8) if (now+i*DAY).weekday()==2))
DateString[{2027, 5, 4}, "ISODate"]	str(D(2027,5,4))
DateString[{2027, 5, 4}, {"Day", "/"	f'{D(2027,5,4):%d/%m/%Y}'
DateString[{2027, 5, 4}, {"DayName"	f'{D(2027,5,4):%A}, May 4'
4 may 2027 as iso date	str(D(2027,5,4))
DayName[	f'{D(2030,3,3):%A}'
what day of the week was 23 march 1975	f'{D(1975,3,23):%A}'
DatePlus[{2026, 11, 20}, 45]	said(D(2026,11,20)+45*DAY)
DatePlus[DateObject[{2027, 8, 31}]	said(D(2027,9,30))
DatePlus[{2027, 1, 15}	said(D(2027,1,15)+21*DAY)
DatePlus[Today, 10]	said(now+10*DAY)
5 working days after 21 may 2027	said(work(D(2027,5,21),5))
DateDifference[{2026, 2, 10}	(D(2027,1,4)-D(2026,2,10)).days
DateDifference[DateObject[{2025, 1, 20}]	15,(D(2026,4,25)-D(2026,4,20)).days
days between 9 july 1981	(D(2020,2,2)-D(1981,7,9)).days
hours between 6 april 2027	31.5
DateRange[	*(said(D(2027,m,1)) for m in (2,3,4))
all fridays in march 2027	*(said(D(2027,3,i)) for i in range(1,32) if D(2027,3,i).weekday()==4)
first monday of june 2027	said(next(D(2027,6,i) for i in range(1,8) if D(2027,6,i).weekday()==0))
how many working days has february 2027	workdays(D(2027,2,1),D(2027,2,28))
DayCount[	workdays(D(2027,3,1),D(2027,3,31))
BusinessDayQ[	str(D(2027,5,15).weekday()<5).lower()
LeapYearQ[2100]	'False'
what week of the year is 2 january 2027	D(2027,1,2).isocalendar()[1]
DateValue[	D(2027,6,30).timetuple().tm_yday
how old is someone born on 5 june 1990 today	36
unix time of 1 january 2027	int(datetime.datetime(2027,1,1,tzinfo=datetime.timezone.utc).timestamp())
last day of february 2028	said(D(2028,3,1)-DAY)
10 am on 5 july 2027 in chicago	f"{zone((2027,7,5,10),'America/Chicago','Europe/Paris'):%H:%M}"
time in tokyo when it is 9 am in berlin in july	f"{zone((2027,7,5,9),'Europe/Berlin','Asia/Tokyo'):%H:%M}"
TimeZoneConvert[	f"{zone((2027,7,5,10),'America/Chicago','Europe/Paris'):%H:%M}"
time difference between lima and sydney	hours('Australia/Sydney','America/Lima',2027,6,1)
when does summer time end in germany in 2027	said(max(D(2027,10,i) for i in range(1,32) if D(2027,10,i).weekday()==6))
easter 2029	said(easter(2029))
CalendarConvert[	said(D(2027,5,14)-13*DAY)
roman numerals of the year 2027	'MMXXVII'
julian date of 1 january 2027	D(2027,1,1).toordinal()+1721424.5''',
 'depth/first/graphs.tsv': '''
FindShortestPath[	*nx.dijkstra_path(G4,1,4)
GraphDistance[	nx.dijkstra_path_length(G4,1,4)
First[FindShortestTour[{{0, 0}, {4	4+3+3+2*sig(8)
FindShortestTour[{{0, 0}, {1	10
EulerianGraphQ[CompleteGraph[6]]	str(nx.is_eulerian(nx.complete_graph(6)))
HamiltonianGraphQ[PetersenGraph[]]	'False'
VertexDegree[	*(d for _,d in sorted(nx.Graph([(1,2),(1,3),(1,4),(3,4)]).degree))
GraphDiameter[CycleGraph[9]]	nx.diameter(nx.cycle_graph(9))
BetweennessCentrality[	*map(int,nx.betweenness_centrality(nx.path_graph(4),normalized=False).values())
Normal[AdjacencyMatrix	*nx.to_numpy_array(nx.DiGraph([(1,2),(2,3)])).astype(int).flatten()
PageRankCentrality[	F(1,3),F(1,3),F(1,3)
VertexConnectivity[	nx.node_connectivity(nx.complete_bipartite_graph(3,4))
GlobalClusteringCoefficient[	nx.transitivity(nx.Graph([(1,2),(2,3),(3,1),(3,4)]))
IsomorphicGraphQ[	str(nx.is_isomorphic(nx.complete_bipartite_graph(2,2),nx.cycle_graph(4)))
PlanarGraphQ[	str(nx.check_planarity(nx.complete_bipartite_graph(3,3))[0])
BipartiteGraphQ[	str(nx.is_bipartite(nx.cycle_graph(7)))
length of the minimum spanning tree	nx.minimum_spanning_tree(G4).size('weight')
chromatic number of the petersen graph	3
EdgeCount[NestGraph	14
FindMaximumFlow[	nx.maximum_flow_value(nx.DiGraph([(1,2,{'capacity':3}),(1,3,{'capacity':6}),(2,4,{'capacity':4}),(3,4,{'capacity':2})]),1,4)
best way to assign 2 workers	min(4+9,7+3)''',
 'depth/first/money.tsv': '''
2500 at 3.5% for 8 years, compounded yearly	grow(2500,3.5,8)
2500 at 3.5% for 8 years, compounded monthly	grow(2500,3.5,8,12)
simple interest on 900	90
monthly payment for a loan of 180000	loan(180000,3.6,300)
how much is left of a loan of 180000	(lambda a: a*(1-1.003**-180)/.003)(loan(180000,3.6,300))
interest rate to double money in 9 years	100*(2**(1/9)-1)
how long to turn 1000 into 1500 at 5%	math.log(1.5)/math.log(1.05)
effective rate of 6% compounded monthly	100*(1.005**12-1)
100 a month for 20 years at 4%	100*((1+.04/12)**240-1)/(.04/12)
TimeValue[2500	grow(2500,3.5,8)
TimeValue[1331	1000
TimeValue[Annuity[1000	1000*(1-1.05**-10)/.05
TimeValue[Annuity[200	200*(1.005**72-1)/.005
TimeValue[Cashflow	0
net present value of	npv(.08,[-1000,400,400,400])
internal rate of return	100*root(lambda i: npv(i,[-1000,500,400,300]),0,1)
FinancialBond[	50*(1-1.04**-10)/.04+1000/1.04**10
price of a bond	50*(1-1.04**-10)/.04+1000/1.04**10
FinancialDerivative[	call(50,52,.5,.04,.3)
black scholes call	call(50,52,.5,.04,.3)
average cost of 10 shares	26
bought at 80	15
price per kg	8
25% off 64	43.2
price before 19% tax	200
19% tax on 45	8.55
what was the price before	75
split a bill	86*1.15/4
margin of a thing	37.5
break even	120
hourly wage	42900
what does a 2000	3.2
fuel for 340	340*.065*1.75''',
 'ask/data.tsv': '''
mean of 2	5
average of 10	20
median of 3	3
median of 1	2.5
mode of	2
range of the data	11
population standard deviation	2
sample variance	2.5
sample standard	sig(2.5)
sum of 1.5	8
geometric mean	6
harmonic mean	3
weighted average	87.5
z-score	1.5
correlation of	np.corrcoef([1,2,3],[2,4,5])[0,1]
quartiles of	4.5
how many zeros	sum(100//5**i for i in range(1,5))
number of trailing	sum(1000//5**i for i in range(1,6))
10 choose 3	C(10,3)
5 choose 2	C(5,2)
C(52,5)	C(52,5)
8P3	math.perm(8,3)
permutations of 5	120
how many ways can 5	120
probability of rolling two sixes	F(1,36)
probability of rolling a 7	F(1,6)
probability of getting 3 heads	F(5,16)
probability of at least one six	1-F(5,6)**4
chance of drawing an ace	F(1,13)
probability of exactly 2	45*F(3,10)**2*F(7,10)**8
P(X < 1.96)	st.norm.cdf(1.96)
normal distribution mean	st.norm.sf(2)
P(X > 110)	st.norm.sf(2/3)
probability that 23	1-math.prod(F(365-i,365) for i in range(23))
expected value	F(7,2)
poisson probability	st.poisson.pmf(3,2)
bayes prior	F(9,9+F(99,2))''',
 'ask/dates.tsv': '''
what day of the week was 20 July 1969	f'{D(1969,7,20):%A}'
what day is July 4	f'{D(2026,7,4):%A}'
day of the week 2000	f'{D(2000,1,1):%A}'
what day was 9	f'{D(1989,11,9):%A}'
days between 1 January	(D(2024,3,1)-D(2024,1,1)).days
days between 2026	(D(2026,12,31)-D(2026,1,1)).days
how many days until 31	(D(2026,12,31)-then).days
days until christmas	(D(2026,12,25)-then).days
days since 1 January 2000	(then-D(2000,1,1)).days
30 days after	str(D(2026,1,15)+30*DAY)
100 days from today	str(then+100*DAY)
90 days before	str(D(2026,6,1)-90*DAY)
is 2024	'Yes'
is 1900	'No'
is 2000	'Yes'
when is easter	f'{easter(2025):%d %B}'
easter 2027	f'{easter(2027):%d %B}'
age if born	36
how old is	26
what time is 3	'13:30'
time between 9:15	8
how many seconds	86400
how many minutes	10080
90 minutes	1.5
2 hours 45	4
week number	D(2026,7,4).isocalendar()[1]
how many days in feb	29
what is today	str(then)''',
 'ask/units.tsv': '''
5 feet 7	67*2.54
10 miles in km	16.09344
100 km to	100/1.609344
6 feet	1.8288
180 cm	180/30.48
70 kg	70/.45359237
150 lbs	150*.45359237
1 ounce	453.59237/16
72 F	40/1.8
100 cel	212
0 kelvin	-273.15
350 f	318/1.8
60 mph	60*1.609344
100 km/h	100/3.6
2 liters	2/3.785411784
1 gallon	3.785411784
3 cups	3*3785.411784/16
1 acre	4046.8564224
5 hect	50000
1 light	299792.458*86400*365.25
1 nautical	1.852
1 kwh	3600000
500 cal	2.092
500 kcal	2092
1 atm	101325
32 psi	32*.45359237*9.80665/.0254**2/1e5
100 hp	55000*.3048*.45359237*9.80665/1000
1 TB	1000
1 GiB	2**30/1e6
30 mpg	100/(30*1.609344/3.785411784)
12 inches	1
5 m + 30	5.3
how many feet	5280
how many ounces	16
how many teas	3
speed of	100/9.58
45 deg	PI/4''',
 'ask/money.tsv': '''
simple interest	150
compound interest	grow(1000,5,10)
1000 dollars	grow(1000,7,30)
monthly payment	loan(200000,6,360)
present value	10000/1.06**5
20% tip	9
15% tip	17.25
30% off	56
$250	270
120 including	100
how long to	math.log(2)/math.log(1.07)
split 90	22.5
profit margin	25
markup from	60
unit price	1.5
15% of	36''',
 'ask/everyday.tsv': '''
average of 80 and 95	87.5
7.5% of 1200	90
30 is what percent of 48	62.5
percentage increase from 50 to 65	30
price after 30% discount on 49.90	49.9*.7
what is the average of 4 numbers with sum 50	12.5
60 mph in km/h	60*1.609344
5 ft 11 in cm	71*2.54
6'2" in cm	74*2.54
180 cm in feet and inches	5,180/2.54-60
350 fahrenheit in celsius	318/1.8
what is 100 degrees fahrenheit in celsius	68/1.8
12 stone in kg	168*.45359237
a stone in kg	14*.45359237
5 gallons in liters	5*3.785411784
average speed 42.195 km in 3 h 30 min	42.195/3.5
days until christmas	(D(2027,12,25)-now).days
how many days till new year	1
days until 14 february	(D(2027,2,14)-now).days
days between 1 march and 5 april	35
how many days since 11 september 2001	(now-D(2001,9,11)).days
90 days from today	said(now+90*DAY)
45 days after 31 december 2026	said(now+45*DAY)
100 days ago	said(now-100*DAY)
how many days old am I, born 12 may 1990	(now-D(1990,5,12)).days
working days between 1 march 2027 and 5 april 2027	workdays(D(2027,3,1),D(2027,4,5))
business days in march 2027	workdays(D(2027,3,1),D(2027,3,31))
10 working days from now	said(work(now,10))
weekday of 4 july 1776	f'{D(1776,7,4):%A}'
days left in the year	0
days untill easter	(easter(2027)-now).days
18% tip on 54.20	54.2*.18
18% tip on 54.20 for 3 people	54.2*1.18/3
split a 120 bill 5 ways with 20% tip	28.8
price before 21% VAT if the total is 121	100
add 19% vat to 250	297.5
20% off 45 then another 10% off	32.4
sales tax 8.25% on 40	43.3
mortgage 200,000 at 6% for 30 years	loan(200000,6,360)
monthly payment on 15000 at 4.5% over 5 years	loan(15000,4.5,60)
loan 10000 5% 3 years	loan(10000,5,36)
car loan 25000 at 7% for 60 months	loan(25000,7,60)
mortgage 200000 6% 30 years paying 100 more a month	loan(200000,6,360)+100
1000 at 5% for 10 years	grow(1000,5,10)
save 200 a month for 10 years at 4%	200*((1+.04/12)**120-1)/(.04/12)
how long to double money at 6%	math.log(2)/math.log(1.06)
final exam needed for 80% if I have 75% and it counts 40%	F(80-45,1)/F(2,5)
100 dollars minus 15% plus 8% tax	91.8
compund interest 2000 at 3% for 5 years	grow(2000,3,5)
morgage 150000 at 5% for 25 years	loan(150000,5,300)
mean and median of 3, 5, 8, 9	6.25,6.5
median of 7, 1, 4, 9	5.5
standard deviation 2 4 4 4 5 5 7 9	2
weighted average 80 (30%) and 90 (70%)	87
probability of two sixes in 5 dice	F(1250,7776)
chance of a full house	F(13*12*4*6,C(52,5))
chance of a pair in poker	F(13*6*C(12,3)*64,C(52,5))
probability of drawing 2 aces from a deck	F(1,221)
probability that z < 1.96	st.norm.cdf(1.96)
95th percentile of the normal distribution	st.norm.ppf(.95)
iq 130 percentile	100*st.norm.cdf(2)
chance that two people share a birthday in a class of 30	1-math.prod(F(365-i,365) for i in range(30))
if it rains with 30% chance on each of 3 days	1-.7**3
95th percentile of t with 12 df	st.t.ppf(.95,12)
A bag has 4 red, 5 blue and 3 green marbles	F(5*4,12*11)
if a machine works today it works tomorrow with 90%	F(6,7)
gambler has 3 dollars	30
bond price 5% coupon 10 years at 4%	5*(1-1.04**-10)/.04+100/1.04**10
option value stock 100 strike 100	call(100,100,1,.05,.2)
sharpe ratio	.5
can I live 25 years on 500000 at 4%	500000*.04/(1-1.04**-25)
how much must I save a month to have 100000 in 20 years at 5%	100000*(.05/12)/((1+.05/12)**240-1)
present value of 1000 in 5 years at 6%	1000/1.06**5
npv -1000, 500, 500, 500 at 10%	npv(.1,[-1000,500,500,500])
119 euros including 19% VAT, how much is the VAT	19
price after 20% increase and then 20% decrease of 100	96
carbon dating 60% left	-5730*math.log2(.6)
iodine-131 half life 8.02 days	100*2**(-30/8.02)
how old is a bone with 25%	11460
sample size for a 3% margin	math.ceil((st.norm.ppf(.975)/.06)**2)
is a coin fair with 60 heads in 100 flips	st.binomtest(60,100).pvalue
=PMT(5%/12,360,-200000)	loan(200000,5,360)
how many ways can 5 people sit in a row if 2 of them must sit together	48
how many ways to change a dollar	coins(100,[1,5,10,25,50])
how many ways to make change for 50 cents	coins(50,[1,5,10,25])
how many ways to climb 6 stairs 1, 2 or 3 at a time	(lambda f: f(f,6))(lambda f,n: 1 if n==0 else sum(f(f,n-k) for k in (1,2,3) if k<=n))
how many ways to arrange MISSISSIPPI	words(11,4,4,2)
how many ways to arrange the letters in LEVEL	words(5,2,2)
if sunny to rainy is 10%	F(5,6)
cpk with mean 16	F(4,6)
probability of accepting a lot with 5% defective	st.binom.cdf(1,20,.05)
how many units to test to show 95% reliability	math.ceil(math.log(.1)/math.log(.95))
how many samples to find a 5% defect rate	math.ceil(math.log(.05)/math.log(.95))
coin with 7 heads of 10, uniform prior	*st.beta.ppf([.025,.975],8,4)
how sure is it that A is better than B, 12 of 100	100*integrate.quad(lambda t: st.beta.pdf(t,19,93)*st.beta.cdf(t,13,89),0,1,points=[.1,.2])[0]
probability that B beats A: 200 of 5000	100*integrate.quad(lambda t: st.beta.pdf(t,251,4751)*st.beta.cdf(t,201,4801),0,1,points=[.04,.05])[0]
two positive tests, prevalence 1%	F(81,81+F(99*81,100))
20% of emails are spam	F(10,14)
3 accidents in 5 years, chance of none next year	100*(5/6)**4''',
}

def close(text, x):
    """Does the text hold x, to the digits it is written with?"""
    if isinstance(x, str):
        return ' '.join(x.lower().split()) in text.lower() or x.lstrip('0').lower() in text.lower()
    x = float(x)
    t = text.replace(',', '') if re.search(r'\d,\d{3}\b', text) else text
    for a, b in re.findall(r'(?<![\w.])(-?\d+)/(\d+)', t):
        if abs(int(a) / int(b) - x) < 1e-12 * max(1, abs(x)):
            return True
    for w in re.findall(r'-?\d+(?:\.\d+)?', t):
        n = len(w.split('.')[1]) if '.' in w else 0
        room = (.01 * abs(x) if '~' in text else .51 * 10.0 ** -n if n else 1e-9)
        if abs(float(w) - x) <= max(room, 1e-11 * abs(x)) or '-' in w and abs(abs(float(w)) - x) <= room:
            return True
    return False
def symbols(t):
    """Written terms such as 17 Exp[-3]/2 as their value, where there is no name left in them."""
    u = re.sub(r'(\d|\)|\]) +(?=[A-Z(])', r'\1*', re.sub(r'^exact ', '', t)).replace('^', '**')
    for a, b in (('Exp[', 'e('), ('Sqrt[', 'sig('), ('Log[', 'math.log('), ('Pi', 'PI'), (']', ')')):
        u = u.replace(a, b)
    u = re.sub(r'\b(\d+)\b', r'\1', u)
    try:
        return float(eval(u))
    except Exception:
        return None

def main():
    good = bad = 0
    missing = []
    for name, rows in TRUTHS.items():
        lines = [l.split('\t') for l in (TESTS / name).read_text().splitlines() if l and not l.startswith('#')]
        for row in rows.strip().split('\n'):
            start, code = row.split('\t')
            hits = [l for l in lines if l[0] == start] or [l for l in lines if l[0].startswith(start)] or [l for l in lines if start in l[0]]
            if not hits:
                missing.append((name, start))
                continue
            stored = ' '.join(hits[0][1:3]) if name.startswith('ask/') and 'everyday' not in name else hits[0][1]
            want = eval(f'[{code}]')
            ways = re.split(r' \|\| ', stored)
            worth = symbols(stored) if stored.startswith('exact') else None
            fits = [len(want) == 1 and worth is not None and not isinstance(want[0], str) and abs(worth - float(want[0])) < 1e-9 * max(1, abs(worth)) or all(close(w, x) or not isinstance(x, str) and close(w, float(x) * 100) or not isinstance(x, str) and close(w, float(x) / 100) for x in want) for w in ways]
            if any(fits):
                good += 1
                for w, f in zip(ways, fits):
                    if not f:
                        print(f'  also accepted: {name}: {hits[0][0]!r}: {w!r}, here {[str(x) for x in want]}')
            else:
                bad += 1
                print(f'DIFFERS {name}: {hits[0][0]!r}: stored {stored!r}, here {[str(x) for x in want]}')
    print(f'{good + bad} stored answers checked, {good} hold, {bad} differ, {len(missing)} not found', *missing, sep='\n  ')
    return bad or missing

if __name__ == '__main__':
    sys.exit(bool(main()))
