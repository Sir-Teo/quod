from common import *; from fractions import Fraction as Q; from math import *; import itertools as I, numpy as np, scipy.stats as S, datetime as dt, statistics as st, calendar
from zoneinfo import ZoneInfo
T=F('chance')
n=sum(max(r)>=5 for r in I.product(range(1,7),repeat=3)); assert Q(n,216)==Q(19,27)==1-Q(2,3)**3
T('easy','S','I roll a fair die three times. How likely is it that I see a 5 or a 6 at least once?','19/27','all 216 outcomes counted; complement 1-(2/3)^3','0.7037, 70.4 %')
p=comb(12,3)*Q(1,4)**3*Q(3,4)**9; near(float(p),S.binom.pmf(3,12,.25))
T('easy','L','PDF[BinomialDistribution[12, 1/4], 3]',p,'formula with fractions; scipy','0.258104')
b='r'*5+'b'*7; c=[len(set(t))==1 for t in I.combinations(b,3)]; assert Q(sum(c),len(c))==Q(9,44)
T('easy','S','A bag holds 5 red and 7 blue marbles. I take out three without putting any back. What is the chance that all three have the same colour?','9/44','all 220 draws counted; (10+35)/220','0.204545')
v=1-sum(exp(-2.5)*2.5**k/factorial(k) for k in range(4)); near(v,S.poisson.sf(3,2.5))
T('middle','L','Probability[x > 3, x \\[Distributed] PoissonDistribution[2.5]]',f'{v:.6f}','sum of four terms; scipy','relative 1e-4')
assert Q(6,10)*Q(2,100)/(Q(6,10)*Q(2,100)+Q(4,10)*Q(5,100))==Q(3,8)
T('middle','S','Machine A makes 60% of our bolts and 2% of its bolts are faulty. Machine B makes the rest and 5% of its bolts are faulty. I pick up a faulty bolt. What is the probability that it came from machine A?','3/8','Bayes with fractions; 12 of 32 faulty per 1000','0.375, 37.5 %')
near(S.expon(scale=.5).moment(3),.75)
T('middle','L','Expectation[x^3, x \\[Distributed] ExponentialDistribution[2]]','3/4','3!/2^3 by hand; scipy','0.75')
q=S.norm.ppf(.9,70,8); near(q,70+8*st.NormalDist().inv_cdf(.9))
T('middle','L','Quantile[NormalDistribution[70, 8], 0.9]',f'{q:.5f}','scipy and python statistics','absolute 0.001')
# states: matched prefix of 5,6,5
A=np.array([[1-5/6,-1/6,0],[-4/6,1-1/6,-1/6],[-4/6,0,1]]) # s0;s1('5');s2('56')
A=np.array([[1/6,-1/6,0],[-4/6,5/6,-1/6],[-5/6,0,1]]); near(np.linalg.solve(A,np.ones(3))[0],222)
T('hard','S','How many rolls of a fair die does it take on average until the sequence 5, 6, 5 appears in three consecutive rolls?','222','linear equations for the waiting states; overlap rule 6^3 + 6')
g=(np.arange(2000)+.5)/2000*60; X,Y=np.meshgrid(g,g); near(((Y-X<=10)&(X-Y<=20)).mean(),31/72,2e-3); assert 1-Q(25,72)-Q(16,72)==Q(31,72)
T('hard','S','Ada and Ben each arrive at a cafe at a random moment between noon and one o\'clock, independently. Ada waits 10 minutes for Ben, Ben waits 20 minutes for Ada, even past one o\'clock. What is the probability that they meet?','31/72','areas of the two corner triangles; grid of 4 million points','0.430556')
T('hard','S','Event A has probability 0.7 and event B has probability 0.6. What is the probability that both happen?','REFUSE: not determined without knowing how A and B depend on each other; it lies between 0.3 and 0.6','Frechet bounds by hand: max(0, 0.7+0.6-1) and min(0.7, 0.6)','0.42 only if independence is stated as an assumption')
T=F('data')
d=[31,18,24,45,27,18,39,22]; assert st.median(d)==25.5 and sum(d)/8==28
T('easy','L','{Mean[{31, 18, 24, 45, 27, 18, 39, 22}], Median[{31, 18, 24, 45, 27, 18, 39, 22}]}','{28, 51/2}','python statistics; 224/8 by hand','25.5')
d=[12.4,15.1,13.3,16.0,14.2]; v=st.stdev(d); near(v,np.std(d,ddof=1))
T('easy','L','StandardDeviation[{12.4, 15.1, 13.3, 16.0, 14.2}]',f'{v:.6f}','statistics.stdev and numpy ddof=1',f'absolute 0.001; the population value {np.std(d):.4f} is wrong here')
T('easy','L','Counts[{"oak", "ash", "elm", "oak", "oak", "ash", "fir"}]','<|"oak" -> 3, "ash" -> 2, "elm" -> 1, "fir" -> 1|>','counted by script and by hand','the same counts as a table'); import collections; assert collections.Counter("oak ash elm oak oak ash fir".split())==dict(oak=3,ash=2,elm=1,fir=1)
X=[1,2,4,5,8];Y=[3.1,4.9,9.2,10.8,17.1]; r=S.linregress(X,Y); m=np.polyfit(X,Y,1); near(r.slope,m[0]); near(r.intercept,m[1])
T('middle','S','Fit a least-squares straight line to the points (1, 3.1), (2, 4.9), (4, 9.2), (5, 10.8), (8, 17.1) and predict y at x = 10.',f'y = {r.intercept:.5f} + {r.slope:.5f} x; y(10) = {r.intercept+10*r.slope:.4f}','scipy linregress and numpy polyfit','absolute 0.001 on each number')
assert np.std([6,6,6,6])==0
T('middle','L','Correlation[{2, 3, 5, 9}, {6, 6, 6, 6}]','REFUSE: undefined, because the second list has zero variance (0/0)','variance is exactly zero','Indeterminate or an unevaluated result with a message; 0 is wrong')
d=sorted([7,1,12,3,9,15,4,20,11,6]); 
def qu(q): h=len(d)*q+.5; i=int(h); return d[i-1]+(h-i)*(d[i]-d[i-1])
u=[qu(.25),qu(.5),qu(.75)]; rr=subprocess.run(['Rscript','-e','cat(quantile(c(7,1,12,3,9,15,4,20,11,6),c(.25,.5,.75),type=5))'],capture_output=True,text=True).stdout.split(); assert list(map(float,rr))==u
T('middle','L','Quartiles[{7, 1, 12, 3, 9, 15, 4, 20, 11, 6}]','{'+', '.join(f'{z:g}' for z in u)+'}','the language defines parameters {{1/2,0},{0,1}}, i.e. R type 5; both computed','other quartile rules only if named')
w=Q(18*145,2)+27*66+15*81; w=w/60; near(float(w),np.average([72.5,66,81],weights=[18,27,15]))
T('middle','S','Class A has 18 students with an average mark of 72.5, class B has 27 students averaging 66, and class C has 15 students averaging 81. What is the average over all students?',f'{float(w):g}','fractions by hand; numpy weighted average','an unweighted 73.17 is wrong')
a=[20.1,22.4,19.8,21.5,23.0,20.9];b=[23.2,25.1,22.8,26.4,24.0]
t=S.ttest_ind(a,b,equal_var=False); va,vb=st.variance(a)/6,st.variance(b)/5; tt=(st.mean(a)-st.mean(b))/sqrt(va+vb); df=(va+vb)**2/(va**2/5+vb**2/4); near(tt,t.statistic); near(2*S.t.sf(abs(tt),df),t.pvalue)
T('hard','S','Two groups gave the readings 20.1, 22.4, 19.8, 21.5, 23.0, 20.9 and 23.2, 25.1, 22.8, 26.4, 24.0. Run a two-sided Welch t-test (unequal variances) and give t, the degrees of freedom and the p-value.',f't = {tt:.4f}, df = {df:.3f}, p = {t.pvalue:.5f}','formulas by hand; scipy ttest_ind','relative 1e-3; sign of t depends on the order of the groups')
X=[0,1,2,3,4];Y=[1.1,1.9,5.2,9.8,17.3]; c=np.polyfit(X,Y,2)[::-1]; V=np.vander(X,3,increasing=True); [near(i,j) for i,j in zip(c,np.linalg.solve(V.T@V,V.T@np.array(Y)))]
T('hard','L','Fit[{{0, 1.1}, {1, 1.9}, {2, 5.2}, {3, 9.8}, {4, 17.3}}, {1, x, x^2}, x]',f'{c[0]:.6f} {c[1]:+.6f} x {c[2]:+.6f} x^2','numpy polyfit; normal equations','absolute 1e-4 on each coefficient')
O=np.array([[30,14,16],[22,28,10]]); z=S.chi2_contingency(O,correction=False); E=np.outer(O.sum(1),O.sum(0))/O.sum(); near(((O-E)**2/E).sum(),z[0]); near(exp(-z[0]/2),z[1])
T('hard','S','In a survey 60 city people answered yes / no / undecided 30, 14 and 16 times and 60 country people 22, 28 and 10 times. Does the answer depend on where people live? Use a chi-square test at the 5% level.',f'chi-square = {z[0]:.4f}, df = 2, p = {z[1]:.5f}: yes, significant at 5%','sum by hand in numpy, p = exp(-chi2/2) for df 2; scipy','relative 1e-3'); assert z[1]<.05
T=F('dates')
D=dt.date; W='Monday Tuesday Wednesday Thursday Friday Saturday Sunday'.split()
def zel(y,m,d):
    if m<3: m+=12;y-=1
    return ((d+13*(m+1)//5+y+y//4-y//100+y//400)%7+5)%7
w=D(1994,8,23).weekday(); assert zel(1994,8,23)==w
T('easy','L','DayName[DateObject[{1994, 8, 23}]]',W[w],'python datetime; Zeller formula')
n=(D(2026,3,17)-D(2025,11,3)).days; assert n==27+31+31+28+17
T('easy','L','DateDifference[DateObject[{2025, 11, 3}], DateObject[{2026, 3, 17}]]',f'{n} days','datetime; months summed by hand',f'Quantity[{n}, "Days"]')
assert D(2026,2,17)+dt.timedelta(45)==D(2026,4,3) and 11+31+3==45
T('easy','L','DatePlus[DateObject[{2026, 2, 17}], 45]','3 April 2026','datetime; 11+31+3 by hand','any date format')
f=[D(y,m,13) for y in(2028,2029,2030) for m in range(1,13) if D(y,m,13).weekday()==4]; assert all(zel(z.year,z.month,13)==4 for z in f)
T('middle','S','List every Friday the 13th in the years 2028, 2029 and 2030.','; '.join(f'{z.day} {calendar.month_name[z.month]} {z.year}' for z in f),'datetime over 36 months; Zeller formula','any date format; all of them and no others')
T('easy','L','Select[Range[1890, 1910], LeapYearQ[{#}] &]','{1892, 1896, 1904, 1908}','calendar.isleap; 1900 is not a leap year by the century rule'); assert [y for y in range(1890,1911) if calendar.isleap(y)]==[1892,1896,1904,1908]
n=sum(D.fromordinal(o).weekday()<5 for o in range(D(2026,6,1).toordinal(),D(2026,8,31).toordinal()+1)); assert n==int(np.busday_count('2026-06-01','2026-09-01'))
T('middle','S','How many weekdays, Monday to Friday, are there from 1 June 2026 to 31 August 2026, both days included? Ignore holidays.',n,'day loop; numpy busday_count')
assert tuple(D(2027,1,1).isocalendar())[:2]==(2026,53) and D(2027,1,1).weekday()==4
T('middle','S','In which ISO week does 1 January 2027 fall?','week 53 of 2026 (2026-W53)','datetime isocalendar; the day is a Friday, so its week has its Thursday in 2026','the year 2026 must be right')
q=(dt.datetime(2026,11,2,17,25,tzinfo=ZoneInfo('Asia/Tokyo')).astimezone(dt.timezone.utc)+dt.timedelta(hours=11,minutes=50)); q=q.astimezone(ZoneInfo('America/Los_Angeles')); assert (q.day,q.hour,q.minute)==(2,12,15)
T('hard','S','A plane leaves Tokyo on 2 November 2026 at 17:25 local time and lands in San Francisco after 11 hours 50 minutes. What is the local date and time in San Francisco on landing?','2 November 2026, 12:15 (PST)','zoneinfo; by hand with UTC+9 and UTC-8, since daylight saving ended on 1 November','13:15 is wrong (daylight saving)')
T('hard','S','How many days lie between 30 February 2026 and 1 May 2026?','REFUSE: 30 February does not exist; February 2026 has 28 days','calendar.monthrange','a silent shift to 2 March is wrong'); assert calendar.monthrange(2026,2)[1]==28
def e1(y):
    a=y%19;b,c=divmod(y,100);d,e=divmod(b,4);f=(b+8)//25;g=(b-f+1)//3;h=(19*a+b-d-g+15)%30;i,k=divmod(c,4);l=(32+2*e+2*i-h-k)%7;m=(a+11*h+22*l)//451;return divmod(h+l-7*m+114,31)
def e2(Y):
    a,b,c=Y%19,Y%4,Y%7;d=(19*a+24)%30;e=(2*b+4*c+6*d+5)%7; z=22+d+e
    if d==29 and e==6 or (d==28 and e==6 and a>10): z-=7
    return (3,z-1) if z<=31 else (4,z-32)
L=[]
for y in range(2000,2100):
    assert e1(y)==e2(y)
    if e1(y)[0]==4 and e1(y)[1]+1>=24: L.append((y,e1(y)[1]+1))
T('hard','S','In which years from 2000 to 2099 does (western) Easter Sunday fall on 24 April or later, and on which date each time?','; '.join(f'{d} April {y}' for y,d in L),'two Easter algorithms (anonymous Gregorian and Gauss) agree for all 100 years','all of them and no others')
