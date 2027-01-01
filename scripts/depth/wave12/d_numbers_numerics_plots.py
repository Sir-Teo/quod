from common import *; from fractions import Fraction as Q; from math import *; import numpy as np, sympy as sp, mpmath as mp
from builtins import pow
T=F('numbers')
assert sp.factorint(97020)=={2:2,3:2,5:1,7:2,11:1}
T('easy','L','FactorInteger[97020]','{{2, 2}, {3, 2}, {5, 1}, {7, 2}, {11, 1}}','sympy; 4*9*5*49*11 multiplied back','2^2 3^2 5 7^2 11'); assert 4*9*5*49*11==97020
T('easy','L','{GCD[252, 198], LCM[252, 198]}','{18, 2772}','math.gcd; 252*198/18'); assert gcd(252,198)==18 and lcm(252,198)==252*198//18==2772
T('easy','S','Write 2027 in binary and in hexadecimal.','11111101011 and 7EB','python; 1024+512+256+128+64+32+8+2+1','0x7EB, 2^^11111101011, 16^^7eb'); assert f'{2027:b} {2027:X}'=='11111101011 7EB' and 1024+512+256+128+64+32+8+2+1==2027
v=pow(7,222,1000); assert v==7**222%1000==7**2%1000*pow(7,220,1000)%1000
T('middle','L','PowerMod[7, 222, 1000]',v,'modular power; the full integer')
v=sp.divisor_sigma(720); assert v==sum(d for d in range(1,721) if 720%d==0)
T('middle','L','DivisorSigma[1, 720]',v,'sympy; divisors added up')
v=next(n for n in range(1,400) if (n%5,n%7,n%11)==(2,3,4)); from sympy.ntheory.modular import crt; assert crt([5,7,11],[2,3,4])[0]==v
T('middle','L','ChineseRemainder[{2, 3, 4}, {5, 7, 11}]',v,'search; Chinese remainder theorem in sympy')
d=sp.N(sp.Rational(5,13)); assert Q(5,13)==Q(384615,999999) and sp.n_order(10,13)==6
T('middle','S','Which digit stands in the 2027th place after the decimal point of 5/13?',str(int(10**2027*5//13%10)),'period 384615 of length 6 and 2027 = 6*337 + 5; exact integer division'); assert '384615'[(2027-1)%6]==str(10**2027*5//13%10)
v=sum(1 for _ in sp.primerange(900001,10**6+1)); assert str(v)==gp('print(primepi(10^6)-primepi(9*10^5))')
T('hard','L','PrimePi[10^6] - PrimePi[9*10^5]',v,'sympy sieve; pari')
y=1
while isqrt(53*y*y+1)**2!=53*y*y+1: y+=1
x=isqrt(53*y*y+1); cf=sp.continued_fraction_periodic(0,1,53); assert x*x-53*y*y==1 and (x,y)==(66249,9100)
T('hard','S','Find the smallest positive whole numbers x and y with x^2 - 53 y^2 = 1.','x = 66249, y = 9100','all y up to 9100 tried; 182^2 - 53*25^2 = -1 squared'); assert 182**2-53*25**2==-1 and (182**2+53*625,2*182*25)==(x,y)
n=factorial(2027);c=0
while n%12==0: n//=12;c+=1
leg=lambda p:sum(2027//p**k for k in range(1,12)); assert c==min(leg(2)//2,leg(3))
T('hard','L','IntegerExponent[2027!, 12]',c,'repeated division of the full factorial; Legendre formula for 2 and 3')
T=F('numerics'); mp.mp.dps=40
v=mp.nstr(mp.pi**mp.e,20); g=gp('default(realprecision,40);print(Pi^exp(1))'); assert g.startswith(v[:19])
T('easy','L','N[Pi^E, 20]',v,'mpmath and pari','last digit may differ by 1')
v=mp.nstr(mp.cbrt(100),9); i=int(mp.cbrt(mp.mpf(100)*10**24)); assert i**3<=100*10**24<(i+1)**3 and str(i).startswith('464158883')
T('easy','S','Give the cube root of 100 to eight decimal places.','4.64158883','mpmath; integer cube root of 10^26'); assert v=='4.64158883',v
v=np.roots([1,0,1,-7]); v=float(v[abs(v.imag)<1e-9][0].real); near(v**3+v,7)
T('easy','L','NSolve[x^3 + x - 7 == 0, x, Reals]',f'{{{{x -> {v:.6f}}}}}','numpy roots; put back; the derivative is positive, so there is one real root','absolute 1e-5; only the real root')
v=mp.findroot(lambda x:mp.cos(x)-x/2,1); b=(0,2)
for _ in range(60): m=(b[0]+b[1])/2; b=(m,b[1]) if cos(m)>m/2 else (b[0],m)
near(b[0],float(v))
T('middle','L','FindRoot[Cos[x] == x/2, {x, 1}]',f'{{x -> {float(v):.6f}}}','mpmath; bisection','absolute 1e-5')
v=mp.quad(lambda x:mp.exp(-x*x)*mp.cos(3*x),[0,1,2]); h=2/2000; s=sum((1 if k in(0,2000) else 4 if k%2 else 2)*exp(-(k*h)**2)*cos(3*k*h) for k in range(2001))*h/3; near(s,float(v))
T('middle','L','NIntegrate[Exp[-x^2] Cos[3x], {x, 0, 2}]',f'{float(v):.7f}','mpmath; Simpson with 2000 steps','relative 1e-5')
x=Q(2);o=[]
for _ in range(3): x=x-(x**3-3*x-1)/(3*x*x-3); o.append(x)
T('middle','S','Apply Newton\'s method to x^3 - 3x - 1 = 0, starting at x = 2. Give the first three iterates to ten decimals.',', '.join(f'{float(z):.10f}' for z in o),f'exact fractions, first iterate {o[0]}; limit 2 cos(20 deg) = {2*cos(pi/9):.10f}','last decimal may differ by 1'); near(float(o[2]),2*cos(pi/9),1e-8)
v=Q(1,2)/3*(1+4*Q(2,3)+2*Q(1,2)+4*Q(2,5)+Q(1,3)); assert v==Q(11,10)
T('middle','S','Approximate the integral of 1/x from 1 to 3 with Simpson\'s rule and four subintervals. How far is the result from the exact value?',f'1.1; the exact value is ln 3 = 1.098612, error {1.1-log(3):.6f}','fractions by hand: (1/6)(1 + 8/3 + 1 + 8/5 + 1/3)','error within 1e-6; either sign convention')
from scipy.integrate import solve_ivp
a=solve_ivp(lambda t,y:t-y*y,(0,2),[1],rtol=1e-11,atol=1e-12,method='DOP853').y[0,-1]; y=1.;h=1e-3
f=lambda t,y:t-y*y
for k in range(2000): t=k*h;k1=f(t,y);k2=f(t+h/2,y+h/2*k1);k3=f(t+h/2,y+h/2*k2);k4=f(t+h,y+h*k3);y+=h/6*(k1+2*k2+2*k3+k4)
near(a,y)
T('hard','L',"NDSolveValue[{y'[t] == t - y[t]^2, y[0] == 1}, y[2], {t, 0, 2}]",f'{a:.6f}','scipy DOP853; own Runge-Kutta with 2000 steps','relative 1e-5')
def em(N):
    f=lambda x:1/(x*mp.log(x)**2); return mp.fsum(f(mp.mpf(n)) for n in range(2,N))+1/mp.log(N)+f(mp.mpf(N))/2-mp.diff(f,N)/12+mp.diff(f,N,3)/720
v=em(200); assert abs(v-em(400))<1e-12
T('hard','L','NSum[1/(n Log[n]^2), {n, 2, Infinity}]',f'{float(v):.8f}','Euler-Maclaurin with two different cut-offs agree to 12 digits; the plain partial sum to 10^6 is still short by about 0.07','relative 1e-4')
mp.mp.dps=50; e=mp.mpf('1e-9'); v=(1-mp.cos(e))/e**2; near(float(v),.5); assert (1-cos(1e-9))/1e-18==0
T('hard','S','Work out (1 - cos x)/x^2 at x = 0.000000001 to six correct digits.','0.500000','mpmath with 50 digits; 1/2 - x^2/24 by hand; ordinary floating point gives a false 0','0 is wrong')
T=F('plots'); V='; what must be visible was computed: '
x=sp.symbols('x',real=True)
assert sp.solve(sp.diff(x**3-3*x))==[-1,1]
T('easy','L','Plot[x^3 - 3x, {x, -3, 3}]','one smooth curve through the origin; peak at (-1, 2), dip at (1, -2); crosses the x-axis at -1.73, 0 and 1.73; rises from lower left (-18) to upper right (18)','derivative zeros and roots in sympy','the two turning points must be recognisable')
w=mp.findroot(lambda u:2**u-u*u,-.77); near(float(w),-0.7666646959)
T('easy','S','Draw y = 2^x and y = x^2 together for x from -2 to 5.','two curves that can be told apart (legend or labels), crossing three times: at x = -0.767, at (2, 4) and at (4, 16)','root search in mpmath; 2^2 = 2^2 and 2^4 = 4^2','all three crossings inside the picture')
T('easy','S','Make a bar chart of our sales: Monday 12, Tuesday 19, Wednesday 7, Thursday 15, Friday 23.','five bars in weekday order with the weekday names, axis starting at 0, heights 12, 19, 7, 15, 23; Friday tallest, Wednesday shortest','order of the values by hand','bars may be horizontal')
n=0; N=2400; t=(np.arange(N)+.37)/N*2*np.pi; X,Y=np.sin(3*t),np.sin(2*t); X2,Y2=np.roll(X,-1),np.roll(Y,-1)
def cr(ax,ay,bx,by): return ax*by-ay*bx
pts=set()
for i in range(N):
    j=np.arange(i+2,N if i else N-1); d1x,d1y=X2[i]-X[i],Y2[i]-Y[i]
    s=cr(d1x,d1y,X[j]-X[i],Y[j]-Y[i])*cr(d1x,d1y,X2[j]-X[i],Y2[j]-Y[i])<0; dx,dy=X2[j]-X[j],Y2[j]-Y[j]
    s&=cr(dx,dy,X[i]-X[j],Y[i]-Y[j])*cr(dx,dy,X2[i]-X[j],Y2[i]-Y[j])<0
    for _ in j[s]: pts.add((round(X[i],1)+0.,round(Y[i],1)+0.)); n+=1
assert n==7==2*3*2-3-2,(n,pts)
T('hard','L','ParametricPlot[{Sin[3t], Sin[2t]}, {t, 0, 2 Pi}]','a closed Lissajous curve inside the square from -1 to 1, symmetric to both axes, crossing itself at 7 points, one of them the origin','self-crossings counted on a 2400-sided polygon; formula 2ab - a - b','7 crossings; equal scales on both axes')
r=lambda a:1+2*cos(a)
T('middle','L','PolarPlot[1 + 2 Cos[t], {t, 0, 2 Pi}]','a limacon, symmetric to the x-axis, opening to the right: outer loop reaches x = 3, a small inner loop runs from the origin to (1, 0), the y-axis is crossed at 1 and -1','r(0) = 3, r(Pi) = -1 gives the point (1, 0), r(Pi/2) = 1, zeros at 2Pi/3 and 4Pi/3','the inner loop must be visible; equal scales'); near(r(pi),-1); near(r(2*pi/3)+1,1); near(r(pi/2),1)
g=1/(x**2-4); assert sp.solve(sp.diff(g,x))==[0] and g.subs(x,0)==-sp.Rational(1,4) and sp.limit(g,x,2,'+')==sp.oo and sp.limit(g,x,2,'-')==-sp.oo
T('middle','L','Plot[1/(x^2 - 4), {x, -5, 5}]','three separate branches with vertical asymptotes at x = -2 and x = 2; the middle branch lies below the axis with its highest point (0, -1/4); the outer branches are positive and fall towards 0','limits and derivative in sympy','no near-vertical line that looks like part of the curve; the vertical range must be cut sensibly')
d=[3,7,8,12,13,14,18,21,22,22,26,35]; h=np.histogram(d,[0,10,20,30,40])[0].tolist(); assert h==[sum(lo<=z<lo+10 for z in d) for lo in(0,10,20,30)]
T('middle','S','Show a histogram of the waiting times 3, 7, 8, 12, 13, 14, 18, 21, 22, 22, 26, 35 minutes with classes 10 minutes wide starting at 0.','four touching bars over 0-10, 10-20, 20-30, 30-40 with heights '+', '.join(map(str,h)),'numpy histogram; counted by hand','class borders readable; frequencies or clearly labelled shares')
T('hard','L','ContourPlot[x^3 + y^3 == 3 x y, {x, -3, 3}, {y, -3, 3}]','the folium of Descartes: a loop in the first quadrant from the origin to its tip (3/2, 3/2), crossing itself at the origin, with two arms in the second and fourth quadrants that approach the line x + y = -1','tip and origin put into the equation; asymptote by the parametrisation 3t/(1+t^3), t -> -1','loop and both arms in one picture, symmetric to y = x'); assert 2*Q(3,2)**3==3*Q(3,2)**2
q=sp.symbols('q'); assert sp.limit(sp.simplify((3*q+3*q*q)/(1+q**3)),q,-1)==-1
assert 1/2*2**2-cos(0)==-cos(pi)
T('hard','L','StreamPlot[{y, -Sin[x]}, {x, -7, 7}, {y, -3, 3}]','phase portrait of the pendulum: closed loops around (0, 0), (-2Pi, 0) and (2Pi, 0), saddle points at (-Pi, 0) and (Pi, 0), wavy streams passing over to the right for large y and to the left for large -y; the loops reach up to |y| = 2','linearisation by hand: centre where cos x = 1, saddle where cos x = -1; energy y^2/2 - cos x = 1 on the separatrix gives y = 2','direction arrows needed; clockwise around the origin')
T('hard','S','Plot y = sqrt(x - 5) + sqrt(2 - x) for real x.','REFUSE: nothing to draw, because no real x satisfies both x >= 5 and x <= 2','interval intersection is empty in sympy','an empty frame only with this explanation'); assert sp.Interval(5,sp.oo).intersect(sp.Interval(-sp.oo,2))==sp.EmptySet
