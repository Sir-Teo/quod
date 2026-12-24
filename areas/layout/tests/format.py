# The cases of areas/layout/tests/format.tsv, made with Python's decimal: a call of the form, and what it writes
from decimal import Decimal as D, ROUND_HALF_UP, getcontext
import random
getcontext().prec=60
random.seed(7)
def sig(x,n):
    x=D(repr(x)); 
    if x==0: return x
    return x.quantize(D(1).scaleb(x.adjusted()-n+1),rounding=ROUND_HALF_UP)
def plain(x):
    t=format(x,'f')
    if '.' in t: t=t.rstrip('0').rstrip('.')
    return '0' if t=='-0' else t
out=[]
def add(c,t): out.append((c,t))
nums=[3.14159,2.675,0.5,99.95,123456.789,0.00012345,1234.5678,-2.345,9.9999,1.005,0.045,-0.00098765,7.0,250.0,65536.5]+[round(random.uniform(-1e5,1e5),random.randint(0,6)) for _ in range(25)]+[float('%.7g'%(random.uniform(1,10)*10**random.randint(-5,5))) for _ in range(25)]
def lit(x):
    return format(D(repr(x)),'f') if '.' in format(D(repr(x)),'f') else format(D(repr(x)),'f')+'.0'
for x in nums:
    for n in (3,6):
        s=sig(x,n)
        if x!=0 and -5<=s.adjusted()<=5: add(f"NumberForm[{lit(x)}, {n}]",plain(s))
    f=random.choice([0,1,2,3])
    if -5<=D(repr(x)).adjusted()<=5:
        q=D(repr(x)).quantize(D(1).scaleb(-f),rounding=ROUND_HALF_UP)
        t=format(q,'f')
        if q==0: t=t.lstrip('-')
        # nothing but the places: more than enough digits
        if abs(D(repr(x)))>=D('0.00001'): add(f"NumberForm[{lit(x)}, {{16, {f}}}]",t)
    s=sig(x,4); m=s.scaleb(-s.adjusted()); add(f"ScientificForm[{lit(x)}, 4]",plain(m)+" × 10^"+(str(s.adjusted()) if s.adjusted()>=0 else f"({s.adjusted()})"))
    e=s.adjusted()//3*3; m=s.scaleb(-e); add(f"EngineeringForm[{lit(x)}, 4]",plain(m)+" × 10^"+(str(e) if e>=0 else f"({e})"))
    add(f"PercentForm[{lit(x)}, 5]",plain(sig(float(D(repr(x))*100),5))+"%")
    add(f"DecimalForm[{lit(x)}, 4]",plain(sig(x,4)))
for n in (0,7,1234,-98765,10**12,123456789012345678901234567890):
    add(f"NumberForm[{n}, DigitBlock -> 3]",format(n,','))
add("NumberForm[1234567.891, 12, DigitBlock -> {3, Infinity}]".replace("{3, Infinity}","{3, 0}"),"1.234567891 × 10^6")
add("DecimalForm[1234567.891, 12, DigitBlock -> {3, 0}]",format(D("1234567.891"),','))
add("AccountingForm[-1234.5]","(1234.5)"); add("AccountingForm[12.5]","12.5")
add('NumberForm[5.5, {6, 3}, NumberSigns -> {"-", "+"}]','+5.500')
add('NumberForm[3.7, {4, 2}, NumberPoint -> ","]','3,70')
for x in (2.5,-12.345,99.999,0.0,1234.5): add(f"PaddedForm[{lit(x)}, {{6, 2}}]",format(D(repr(x)).quantize(D('0.01'),rounding=ROUND_HALF_UP),'8.2f'))
for x in (5,-12,1234): add(f"PaddedForm[{x}, 6]",format(x,'7d'))
print("# made by a program in Python 3 with decimal, ROUND_HALF_UP; the digits of a machine number are those of repr")
for c,t in dict(out).items(): print(c+"\t"+t)
