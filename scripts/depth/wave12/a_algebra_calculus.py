from common import *; from sympy import *; import mpmath as mp, numpy as np
x,y,a,k,t=symbols('x y a k t')
T=F('algebra')
e=expand((2*x-3*y)**3); assert e==8*x**3-36*x**2*y+54*x*y**2-27*y**3
T('easy','L','Expand[(2x - 3y)^3]','8x^3 - 36x^2 y + 54x y^2 - 27y^3','sympy expand; binomial coefficients by hand','any order of terms')
s=Rational(17,5); assert solve(3*(x-4)-(7-2*(x+1)),x)==[s] and 3*(s-4)==7-2*(s+1)
T('easy','L','Solve[3 (x - 4) == 7 - 2 (x + 1), x]','{{x -> 17/5}}','sympy solve; put back into both sides','3.4, x = 17/5')
assert expand((2*x-7)*(3*x+5))==6*x**2-11*x-35
T('easy','S','Factor 6x^2 - 11x - 35.','(2x - 7)(3x + 5)','product multiplied out','order of factors, signs moved between both factors')
assert solve(sqrt(2*x+7)-(x-4),x)==[9] and sqrt(2*9+7)==9-4 and sqrt(2*1+7)!=1-4
T('middle','L','Solve[Sqrt[2x + 7] == x - 4, x]','{{x -> 9}}','squared by hand to x^2-10x+9=0, both candidates tested; sympy','x = 9 only; listing x = 1 is wrong')
assert set(solve(discriminant(x**2+(k-3)*x+k,x),k))=={1,9}
for v in(1,9): assert len(solve(x**2+(v-3)*x+v,x))==1
T('middle','S','For which values of k does x^2 + (k - 3)x + k = 0 have exactly one real solution?','k = 1 or k = 9','discriminant zero in sympy; both equations solved back','both values needed')
for v in np.linspace(-6,10,1601):
    v=round(float(v),2)
    if v in(0.8,6.0,-4.0): continue
    assert (abs(3*v-5)>2*v+1 and v>-4)==((-4<v<.8) or v>6)
T('hard','L','Reduce[Abs[3x - 5] > 2x + 1 && x > -4, x, Reals]','-4 < x < 4/5 || x > 6','two cases by hand; tested on a grid of 1600 points','interval notation (-4, 4/5) and (6, oo); ends excluded')
f=(5*x**2-x+4)/((x-1)*(x**2+3)); g=2/(x-1)+(3*x+2)/(x**2+3); assert simplify(f-g)==0 and apart(f)==g
T('middle','S','Split (5x^2 - x + 4)/((x - 1)(x^2 + 3)) into partial fractions.','2/(x - 1) + (3x + 2)/(x^2 + 3)','cover-up by hand; sympy apart','order of terms')
r=resultant(x**3-2*x+a,x**2+a*x-3,x)
g_=gp('print(polresultant(x^3-2*x+a,x^2+a*x-3,x))'); assert expand(sympify(g_.replace('^','**'),locals={'a':a})-r)==0
T('hard','L','Resultant[x^3 - 2x + a, x^2 + a x - 3, x]',str(expand(r)).replace('**','^'),'sympy resultant and pari polresultant agree','any equal form; the sign must be right')
m=minimal_polynomial(sqrt(3)+cbrt(2),x); al=mp.sqrt(3)+mp.cbrt(2); assert abs(lambdify(x,m)(al))<1e-9 and degree(m)==6 and Poly(m).is_irreducible
T('hard','L','MinimalPolynomial[Sqrt[3] + 2^(1/3), x]',str(m).replace('**','^'),'sympy; degree 6, irreducible, root checked numerically','any order of terms; monic')
p=np.roots([1,-4,2,5]); p1=4;p2=16-4;p3=4*p2-2*p1-15;p4=4*p3-2*p2-5*p1; near(sum(p**4).real,p4)
T('hard','S','The equation x^3 - 4x^2 + 2x + 5 = 0 has three roots p, q and r. What is p^4 + q^4 + r^4?',p4,'Newton identities by hand; numpy roots')

T=F('calculus')
assert simplify(diff(x**2*exp(-3*x),x)-(2*x-3*x**2)*exp(-3*x))==0
T('easy','L','D[x^2 Exp[-3x], x]','(2x - 3x^2) E^(-3x)','product rule by hand; sympy','any equal form')
assert integrate(x*sin(2*x),(x,0,pi/2))==pi/4; near(float(mp.quad(lambda u:u*mp.sin(2*u),[0,mp.pi/2])),float(pi/4))
T('easy','S','What is the integral of x sin(2x) from 0 to pi/2?','Pi/4','sympy; numerical quadrature','0.785398')
assert limit((1-cos(5*x))/x**2,x,0)==Rational(25,2); near(float((1-mp.cos(5e-3))/mp.mpf(1e-3)**2),12.5,1e-4)
T('easy','L','Limit[(1 - Cos[5x])/x^2, x -> 0]','25/2','sympy; value at x = 0.001','12.5')
s=series(log(1+sin(x)),x,0,5).removeO(); assert expand(s-(x-x**2/2+x**3/6-x**4/12))==0; near(float(mp.log(1+mp.sin(.01))),.01-.01**2/2+.01**3/6-.01**4/12,1e-10)
T('middle','L','Series[Log[1 + Sin[x]], {x, 0, 4}]','x - x^2/2 + x^3/6 - x^4/12 + O[x]^5','sympy series; value at x = 0.01')
f=x**4-4*x**3+10; assert set(solve(diff(f,x,2),x))=={0,2} and f.subs(x,3)==-17 and set(solve(diff(f,x),x))=={0,3}
T('middle','S','Find the inflection points and the minimum of f(x) = x^4 - 4x^3 + 10.','inflection points (0, 10) and (2, -6); minimum -17 at x = 3','derivatives solved in sympy; f\'\' = 12x(x-2) changes sign at both','x = 0 and x = 2 with the minimum (3, -17)'); assert f.subs(x,0)==10 and f.subs(x,2)==-6
assert integrate((4-x**2)-(x**2-2*x),(x,-1,2))==9 and solve(4-x**2-(x**2-2*x),x)==[-1,2]
T('middle','S','How large is the area enclosed between the curves y = x^2 - 2x and y = 4 - x^2?','9','crossings -1 and 2, integral in sympy; also 2*3^3/6')
Y=exp(-2*x)*(2*cos(3*x)+sin(3*x)); assert simplify(diff(Y,x,2)+4*diff(Y,x)+13*Y)==0 and Y.subs(x,0)==2 and diff(Y,x).subs(x,0)==-1
T('middle','L',"DSolve[{y''[x] + 4 y'[x] + 13 y[x] == 0, y[0] == 2, y'[0] == -1}, y[x], x]",'y[x] -> E^(-2x) (2 Cos[3x] + Sin[3x])','solved by hand; equation and both starting values checked in sympy','any equal form')
v=mp.quad(lambda u:mp.log(u)/(u*u+9),[0,1,3,10,100,mp.inf]); near(float(v),float(pi*log(3)/6),1e-8)
T('hard','L','Integrate[Log[x]/(x^2 + 9), {x, 0, Infinity}]','Pi Log[3]/6','substitution x = 9/u by hand; quadrature 0.575232...','0.575232 as a decimal')
c=symbols("c",positive=True); assert limit(log(2-(2-c))-log(2),c,0,"+")==-oo and limit(log(3)-log(c),c,0,"+")==oo
T('hard','S','Calculate the integral of 1/(x - 2) from x = 0 to x = 5.','REFUSE: the integral diverges at x = 2','antiderivative ln|x-2| has infinite one-sided limits at 2 (sympy)','"diverges"; ln(3/2) = 0.405 only if clearly called the Cauchy principal value')
th=np.linspace(0,2*np.pi,400001); r=np.sqrt(12/(1+np.sin(th)*np.cos(th))); near(r.min(),8**.5,1e-8); near(r.max(),24**.5,1e-8)
T('hard','S','Which points of the curve x^2 + x y + y^2 = 12 lie nearest to the origin and which lie farthest, and how far away are they?','nearest (2, 2) and (-2, -2) at 2 Sqrt[2]; farthest (2 Sqrt[3], -2 Sqrt[3]) and (-2 Sqrt[3], 2 Sqrt[3]) at 2 Sqrt[6]','axes y = x and y = -x by hand; polar grid in numpy','2.828 and 4.899; points (3.464, -3.464)')
