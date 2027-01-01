from common import *; from fractions import Fraction as Q; from math import *; import itertools as I, numpy as np, sympy as sp, re, collections
import pint; u=pint.UnitRegistry(); from scipy import constants as C
T=F('science')
T('easy','S','A stone falls from rest without air resistance. How fast is it after 3 seconds and how far has it fallen? Use g = 9.81 m/s^2.','29.43 m/s and 44.145 m','v = g t and s = g t^2/2; area under the speed line','relative 0.5 %'); near(9.81*3,29.43); near(29.43*3/2,44.145)
v=u.Quantity(65,'mile/hour').to('m/s').m; near(v,65*1609.344/3600)
T('easy','L','UnitConvert[Quantity[65, "Miles"/"Hours"], "Meters"/"Seconds"]',f'{v:.4f} m/s','pint; 65*1609.344/3600','exact form 18161/625 m/s'); assert Q(65*1609344,3600000)==Q(18161,625)
v=3*40.078+2*(30.973762+4*15.999); near(v,310.174,1e-4)
T('easy','S','What is the molar mass of calcium phosphate, Ca3(PO4)2?',f'{v:.2f} g/mol','atomic masses 40.078, 30.974, 15.999 added up','absolute 0.05')
c=dict(K=(2,0,2,0,0,0),Mn=(2,0,0,2,0,0),O=(8,0,0,0,8,0),H=(0,16,0,0,16,0),Cl=(0,16,2,4,0,10)); assert all(a[0]+a[1]==sum(a[2:]) for a in c.values())
Nn=sp.Matrix([[1,0,-1,0,0,0],[1,0,0,-1,0,0],[4,0,0,0,-1,0],[0,1,0,0,-2,0],[0,1,-1,-2,0,-2]]).nullspace(); assert len(Nn)==1 and list(Nn[0]/Nn[0][0]*2)==[2,16,2,2,8,5]
T('hard','S','Balance the reaction KMnO4 + HCl -> KCl + MnCl2 + H2O + Cl2.','2 KMnO4 + 16 HCl -> 2 KCl + 2 MnCl2 + 8 H2O + 5 Cl2','null space of the element matrix in sympy; atoms counted on both sides','a common multiple is not fully correct')
Ka=1.8e-5;h=(-Ka+sqrt(Ka*Ka+4*Ka*.05))/2; near(h*h/(.05-h),Ka)
T('middle','S','What is the pH of a 0.050 mol/L acetic acid solution with Ka = 1.8 x 10^-5 at 25 degrees Celsius?',f'{-log10(h):.3f}','quadratic for the hydrogen ion, put back','absolute 0.01')
v=C.h*C.c/(2.5*C.e)*1e9; near(v,1239.841984/2.5,1e-8)
T('middle','S','Which wavelength does light have whose photons carry 2.5 eV of energy?',f'{v:.2f} nm','h c/E with CODATA constants in scipy; 1239.84/2.5','relative 0.1 %')
T('easy','L','UnitConvert[Quantity[5, "Kilograms"], "Meters"]','REFUSE: a mass cannot be converted to a length','pint raises a dimensionality error','a message about incompatible units; no number')
try: u.Quantity(5,'kg').to('m'); assert 0
except pint.DimensionalityError: pass
t=lambda R:2*pi*sqrt(((R+700)*1e3)**3/3.986004e14)/60; v=t(6371)
T('hard','S','How long does a satellite need for one circular orbit 700 km above the Earth\'s surface?',f'{v:.1f} minutes',f'Kepler with GM = 3.986004e14 and mean radius 6371 km; with the equatorial radius 6378 km {t(6378):.1f}','98.4 to 99.0 minutes'); w=sqrt(3.986004e14/7071e3); near(2*pi*7071e3/w/60,v)
a=radians(35);g=9.81;t0=(20*sin(a)+sqrt((20*sin(a))**2+2*g*12))/g; near(12+20*sin(a)*t0-g*t0*t0/2+1,1)
T('hard','S','I throw a ball from a 12 m high ledge at 20 m/s, 35 degrees above the horizontal. Without air resistance, how long does it fly and how far from the foot of the ledge does it land on the flat ground below? Use g = 9.81 m/s^2.',f'{t0:.3f} s and {20*cos(a)*t0:.2f} m','quadratic for the flight time, put back','relative 0.5 %')
mw,cw,mc,cc,mi,L=.25,4186,.15,385,.03,334000; tf=((mw*cw+mc*cc)*30-mi*L)/(mw*cw+mc*cc+mi*cw); near((mw*cw+mc*cc)*(30-tf),mi*L+mi*cw*tf); assert tf>0
T('hard','S','30 g of ice at 0 degrees Celsius is put into 250 g of water in a 150 g copper cup, both at 30 degrees. Nothing is lost to the surroundings. What is the final temperature? Use 4186 J/(kg K) for water, 385 J/(kg K) for copper and 334 kJ/kg for melting.',f'{tf:.2f} degrees Celsius','heat balance by hand, both sides put back; all the ice melts since the result is above 0','absolute 0.05')
T=F('shapes')
s=18; assert isqrt(s*9*8*1)==36
T('easy','S','A triangle has sides of 9, 10 and 17 cm. What is its area?','36 cm^2','Heron: sqrt(18*9*8*1); coordinates with height 8 on the side 9','unit cm^2'); assert sqrt(10**2-8**2)==6 and hypot(6+9,8)==17
T('easy','L','Volume[Cone[{{0, 0, 0}, {0, 0, 9}}, 4]]','48 Pi','(1/3) Pi 16*9; disc sum','150.796'); near(sum(pi*(4*(1-(k+.5)/5000))**2*9/5000 for k in range(5000)),48*pi,1e-6)
assert 6**2+10**2+15**2==19**2
T('easy','S','How long is the longest straight stick that fits inside a box measuring 6 by 10 by 15 inches, ignoring its thickness?','19 inches','space diagonal: 36+100+225 = 361')
P=[(0,0),(6,0),(6,5),(3,2),(0,7)]; sh=lambda P:abs(sum(a[0]*b[1]-a[1]*b[0] for a,b in zip(P,P[1:]+P[:1])))/Q(2); v=sh(P)
assert v==Q(3,2)*(7+2)+Q(3,2)*(2+5)
T('middle','L','Area[Polygon[{{0, 0}, {6, 0}, {6, 5}, {3, 2}, {0, 7}}]]',v,'shoelace formula; two trapezia of width 3','24.0')
q=sp.symbols('q'); near(sum(hypot(cos(b)**3-cos(a)**3,sin(b)**3-sin(a)**3) for a,b in((k*pi/2/20000,(k+1)*pi/2/20000) for k in range(20000))),1.5,1e-6)
T('middle','L','ArcLength[{Cos[t]^3, Sin[t]^3}, {t, 0, Pi/2}]','3/2','speed is 3 sin t cos t by hand; polygon of 20000 sides','1.5')
a,b=sp.symbols('a b'); S=sp.solve([(1-a)**2+(2-b)**2-(5-a)**2-(4-b)**2,(1-a)**2+(2-b)**2-(3-a)**2-(-2-b)**2],[a,b]); R2=(1-S[a])**2+(2-S[b])**2; assert all((x-S[a])**2+(y-S[b])**2==R2 for x,y in((1,2),(5,4),(3,-2))); assert (S[a],S[b],R2)==(4,1,10)
T('middle','S','Find the centre and the radius of the circle through the points (1, 2), (5, 4) and (3, -2).','centre (4, 1), radius Sqrt[10]','perpendicular bisectors in sympy; all three distances squared are 10','3.16228')
T('middle','L','Area[SSSTriangle[3, 4, 9]]','REFUSE: no such triangle exists, since 3 + 4 < 9','triangle inequality; Heron gives a negative radicand','an imaginary number or 0 is wrong'); assert 8*5*4*(8-9)<0
p1,d1,p2,d2=map(sp.Matrix,([1,0,2],[1,2,-1],[3,-1,0],[2,0,1])); n=d1.cross(d2); D=abs((p2-p1).dot(n))/n.norm(); s,t=sp.symbols('s t'); W=(p1+s*d1-p2-t*d2); w=W.dot(W); so=sp.solve([w.diff(s),w.diff(t)],[s,t]); assert sp.simplify(w.subs(so)-D**2)==0
T('hard','S','How far apart are the line through (1, 0, 2) with direction (1, 2, -1) and the line through (3, -1, 0) with direction (2, 0, 1)?',f'{sp.nsimplify(D)}'.replace('sqrt(','Sqrt[').replace(')',']'),'cross product formula; squared distance minimised in sympy',f'{float(D):.6f}; any equal form')
r1,r2,d=5,3,6; A=r1**2*acos((d*d+r1*r1-r2*r2)/(2*d*r1))+r2**2*acos((d*d+r2*r2-r1*r1)/(2*d*r2))-.5*sqrt((-d+r1+r2)*(d+r1-r2)*(d-r1+r2)*(d+r1+r2)); N=4000; X,Y=np.meshgrid(3+(np.arange(N)+.5)/N*2+0,(np.arange(N)+.5)/N*3); near(2*float(((X**2+Y**2<25)&((X-6)**2+Y**2<9)).mean())*6,A,1e-3)
T('hard','S','Two circles with radii 5 cm and 3 cm have their centres 6 cm apart. What area do they have in common?',f'{A:.4f} cm^2','two circular segments; grid of 16 million points','relative 1e-4')
v=4*pi/3*(8-3*sqrt(3)); near(sum(4*pi*r*sqrt(4-r*r)/20000 for r in((k+.5)/20000 for k in range(20000))),v,1e-6)
T('hard','L','Volume[ImplicitRegion[x^2 + y^2 + z^2 <= 4 && x^2 + y^2 <= 1, {x, y, z}]]','(4 Pi/3)(8 - 3 Sqrt[3])','cylindrical shells by hand; midpoint sum',f'{v:.5f}')
T=F('texts')
assert 'photosynthesis'[2:7]=='otosy'
T('easy','L','StringTake["photosynthesis", {3, 7}]','"otosy"','python slice; letters counted by hand')
s='The quick otter quietly ate eight oysters'; v=sum(c in 'aeiou' for c in s.lower()); assert v==len(re.findall('[aeiou]',s,re.I))
T('easy','S',f'How many vowels (a, e, i, o, u) are in the sentence "{s}"?',v,'python count; regular expression')
T('easy','L','StringReplace[ToUpperCase["banana bread"], "AN" -> "-"]','"B--A BREAD"','python; by hand'); assert 'BANANA BREAD'.replace('AN','-')=='B--A BREAD'
s='Order A17, B203 and C9 shipped on D-4'; assert re.findall(r'[A-Z]\d+',s)==['A17','B203','C9']
T('middle','L',f'StringCases["{s}", RegularExpression["[A-Z]\\\\d+"]]','{"A17", "B203", "C9"}','python re; by hand','D-4 must not appear')
def lev(a,b):
    d=list(range(len(b)+1))
    for i,x in enumerate(a,1):
        p,d[0]=d[0],i
        for j,y in enumerate(b,1): p,d[j]=d[j],min(d[j]+1,d[j-1]+1,p+(x!=y))
    return d[-1]
from functools import lru_cache
@lru_cache(None)
def l2(a,b): return max(len(a),len(b)) if not a or not b else min(l2(a[1:],b)+1,l2(a,b[1:])+1,l2(a[1:],b[1:])+(a[0]!=b[0]))
assert lev('magnet','garnets')==l2('magnet','garnets')
T('middle','L','EditDistance["magnet", "garnets"]',lev('magnet','garnets'),'Levenshtein table and recursion')
s='Meet me at the harbour'; sf=lambda s,k:''.join(chr((ord(c)-(b:=65 if c.isupper() else 97)+k)%26+b) if c.isalpha() else c for c in s); e=sf(s,7); assert sf(e,-7)==s
T('middle','S',f'Somebody shifted every letter of a message forward by 7 places in the alphabet and got "{e}". What was the message?',s,'shift both ways in python')
T('easy','L','StringTake["cat", 5]','REFUSE: the string has only 3 characters, so 5 cannot be taken','length counted','an error message; "cat" without a message is wrong'); assert len('cat')<5
A,B='watermelon','matterhorn'
def subs(s): return {''.join(c) for k in range(len(s)+1) for c in I.combinations(s,k)}
cm=subs(A)&subs(B); M=max(map(len,cm)); bs=[z for z in cm if len(z)==M]
assert len(bs)==1,bs
T('hard','L',f'LongestCommonSequence["{A}", "{B}"]',f'"{bs[0]}"','all subsequences of both words intersected; the longest is unique',f'length {M}; gaps are allowed')
w='PARALLELOGRAM'; c=collections.Counter(w); v=factorial(13)
for k in c.values(): v//=factorial(k)
# no two A adjacent
rest=factorial(10)//(factorial(3)*factorial(2)); nn=rest*comb(11,3); tt='PARALEL'; 
t0=len({p for p in I.permutations('PARAALL') }); 
chk=sum('AA' not in ''.join(p) for p in set(I.permutations('PARAALL'))); assert chk==factorial(4)//2*comb(5,3)
T('hard','S','In how many different orders can the letters of PARALLELOGRAM be arranged if no two A\'s may stand side by side?',nn,'10 other letters arranged, 3 gaps of 11 chosen; same method confirmed by brute force on PARAALL',f'{v} ignores the condition and is wrong')
s='neveroddoreven racecar level up'.replace(' ',''); s='abacabadabbad'
pal={s[i:j] for i in range(len(s)) for j in range(i+2,len(s)+1) if s[i:j]==s[i:j][::-1]}
cen=set()
for q in range(2*len(s)-1):
    i,j=q//2,(q+1)//2
    while i>=0 and j<len(s) and s[i]==s[j]:
        if j>i: cen.add(s[i:j+1])
        i-=1;j+=1
assert cen==pal; lo=sorted(pal,key=lambda z:(len(z),z))
T('hard','S',f'List all different palindromes of at least two letters that occur as unbroken pieces of "{s}".',f'{len(lo)}: '+', '.join(lo),'all pieces tested; search outward from every centre','any order; all and no others')
T=F('words')
T('easy','S','I went to bed at 10:45 pm and got up at 6:20 am. How long was I in bed?','7 hours 35 minutes','minutes: 75 + 380 = 455','455 minutes'); assert 75+380==7*60+35
T('easy','S','A pancake recipe for 4 people needs 350 g of flour. How much flour do I need for 7 people?','612.5 g','350/4*7','613 g'); assert Q(350*7,4)==Q('612.5')
T('easy','S','What is a third of half of ninety?','15','90/2/3'); assert 90/2/3==15
T('middle','S','A goods train leaves at 9:12 at a steady 80 km/h. An express leaves the same station at 9:42 on the parallel track at a steady 110 km/h. When does the express catch up, and how far from the station?','at 11:02, 146 2/3 km from the station','head start 40 km, 30 km/h faster, 80 minutes; both distances compared','146.67 km'); assert Q(110*80,60)==Q(80*110,60)==Q(440,3)
v=100/5.8*3.785411784/1.609344; near(v,235.214583/5.8,1e-7)
T('middle','S','My car uses 5.8 litres per 100 km. What is that in miles per US gallon?',f'{v:.2f} mpg','exact mile and gallon; 235.2146/5.8','40.5 to 40.6; imperial gallons (48.7) are wrong')
assert [(3*d,d) for d in range(1,60) if 3*d+12==2*(d+12)]==[(36,12)]
T('middle','S','I am three times as old as my daughter. In 12 years I will be twice as old as she is. How old are we now?','36 and 12','equation by hand; all ages to 60 tried')
v=(1-2*(Q(1,6)+Q(1,9)))*9; assert v==4
T('middle','S','Ana paints the fence alone in 6 hours, Ben alone in 9 hours. They start together, but Ana leaves after 2 hours. How much longer does Ben need?','4 hours','fractions: 5/9 done, 4/9 left at 1/9 per hour')
m=290+Q(0); ang=lambda m:abs((m*Q(11,2)+180)%360-180); k=290*Q(11,2)
cand=[Q(2*(90+180*j),11) for j in range(30)]; nxt=min(c for c in cand if c>290); assert ang(nxt)==90 and ang(290)==155
i=290
while ang(Q(i,1))>90: i+=Q(1,60)
assert abs(i-nxt)<Q(1,60); sec=float((nxt-300)*60)
T('hard','S','What is the smaller angle between the hands of a clock at ten to five, and when after that do the hands first stand at a right angle?',f'155 degrees; at 5:{int(sec//60):02d}:{sec%60:04.1f}','relative speed 5.5 degrees a minute with fractions; second-by-second search','within 1 second; about 5:11')
T('hard','S','How long will it take to fill my pool with the garden hose?','REFUSE: the size of the pool and the flow of the hose are missing','nothing to compute','should ask for volume and flow rate, or give the formula time = volume/flow; no invented number as the answer')
v=Q(12)*(Q(1,2)-Q(3,10))/(1-Q(3,10)); assert (12-v)*Q(3,10)+v==6
T('hard','S','I have 12 litres of a 30% syrup mix. How much of it must I pour away and replace with pure syrup to get 12 litres at 50%?','24/7 litres, about 3.43','equation by hand, put back with fractions','3.4286; 2.4 litres is wrong')
