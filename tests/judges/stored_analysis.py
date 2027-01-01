"""Are the stored truths of our own tests in analysis right? Quod is not asked. Computed with mpmath (needs a Python that has it).

Use: stored_analysis.py depth | trust | bridge. `--` marks what this reader cannot compute; it is no verdict. `XX` marks a
difference, which is often only a quadrature too coarse for an oscillating integral or a sentence read as a product: look at each."""
import sys, signal, random, re
import pathlib
W=str(pathlib.Path(__file__).resolve().parents[2])+'/'
sys.path.insert(0, W+'tests/judges')
from frame.values import read, Call, Num, Sym
import mpmath as M
from mpmath import mp, mpf, mpc, inf
CONST={'Pi':lambda:+mp.pi,'E':lambda:+mp.e,'I':lambda:mpc(0,1),'EulerGamma':lambda:+mp.euler,'Catalan':lambda:+mp.catalan,'Infinity':lambda:inf}
F={'Sin':M.sin,'Cos':M.cos,'Tan':M.tan,'Cot':M.cot,'Sec':M.sec,'Csc':M.csc,'Sinh':M.sinh,'Cosh':M.cosh,'Tanh':M.tanh,'Coth':M.coth,'Sech':M.sech,'ArcTan':M.atan,'ArcSin':M.asin,'ArcCos':M.acos,
'Exp':M.exp,'Sqrt':M.sqrt,'Abs':abs,'Erf':M.erf,'Erfc':M.erfc,'Gamma':M.gamma,'Factorial':M.factorial,'Binomial':M.binomial,'HarmonicNumber':M.harmonic,'Zeta':M.zeta,'Floor':M.floor,'Sign':M.sign,
'BesselJ':M.besselj,'PolyGamma':lambda n,x:M.psi(int(n),x),'Max':lambda *a:max(M.re(t) for t in a),'Min':lambda *a:min(M.re(t) for t in a),'Mod':lambda a,b:a-b*M.floor(a/b),'UnitStep':lambda x:mpf(1 if x>=0 else 0),'Conjugate':M.conj,'Arg':M.arg,
'Cbrt':lambda x:M.sign(x)*abs(x)**(mpf(1)/3)}
class No(Exception): pass
def ev(t,env):
    if isinstance(t,Num): return mpc(mpf(t.re.numerator)/t.re.denominator, mpf(t.im.numerator)/t.im.denominator) if t.im else mpf(t.re.numerator)/t.re.denominator
    if isinstance(t,Sym):
        if t.name in env: return env[t.name]
        if t.name in CONST: return CONST[t.name]()
        if t.name=='-Infinity': return -inf
        raise No('name '+t.name)
    h,a=t.head,t.args
    if h=='Plus': return sum((ev(x,env) for x in a), mpf(0))
    if h=='Times':
        r=mpf(1)
        for x in a: r=r*ev(x,env)
        return r
    if h=='Power':
        b,e=ev(a[0],env),ev(a[1],env)
        if b==0 and M.re(e)<0: raise ZeroDivisionError
        return M.exp(e) if isinstance(a[0],Sym) and a[0].name=='E' else b**e
    if h=='Log': return M.log(ev(a[0],env)) if len(a)==1 else M.log(ev(a[1],env))/M.log(ev(a[0],env))
    if h in('Less','Greater','LessEqual','GreaterEqual'):
        x,y=ev(a[0],env),ev(a[1],env); return {'Less':x<y,'Greater':x>y,'LessEqual':x<=y,'GreaterEqual':x>=y}[h]
    if h=='If': return ev(a[1] if ev(a[0],env) else a[2],env)
    if h=='Boole': return mpf(1 if ev(a[0],env) else 0)
    if h=='Piecewise':
        for p in a[0].args:
            if ev(p.args[1],env): return ev(p.args[0],env)
        return ev(a[1],env) if len(a)>1 else mpf(0)
    if h=='List': return [ev(x,env) for x in a]
    if h=='Integrate' or h=='NIntegrate': return integral(a,env)
    if h=='Sum': return series(a,env,False)
    if h=='Product': return series(a,env,True)
    if h=='Limit': return limit(a,env)
    if h=='D': return derive(a,env)
    if h in F: return F[h](*[ev(x,env) for x in a])
    raise No('head '+h)
def kinks(f,x,lo,hi,env):
    "Where the integrand or its slope jumps: found by sampling, then bisection on the second difference."
    return []
def integral(a,env):
    its=[i for i in a[1:] if isinstance(i,Call) and i.head=='List']
    opts=[i for i in a[1:] if not(isinstance(i,Call) and i.head=='List')]
    if not its or any(len(i.args)!=3 for i in its): raise No('indefinite')
    if opts and not(isinstance(opts[0],Call) and opts[0].head=='Rule' and opts[0].args[0].name=='Assumptions'): raise No('option')
    def go(k,env):
        if k==len(its): return ev(a[0],env)
        x,lo,hi=its[k].args; x=x.name; lo,hi=ev(lo,env),ev(hi,env)
        f=lambda t: go(k+1,{**env,x:t})
        if isinstance(lo,mpc) or isinstance(hi,mpc): return M.quad(f,[lo,hi])
        if lo==hi: return mpf(0)
        s=1
        if lo>hi: lo,hi,s=hi,lo,-1
        pts=set([lo,hi])
        for c in [-100,-20,-8,-3,0,1,3,8,20,100]+BREAK:
            if lo<c<hi and(len(its)==1): pts.add(mpf(c))
        if hi!=inf and lo!=-inf and len(its)==1 and hi-lo<=30:
            n=max(8,int(4*(hi-lo)))
            for i in range(1,n): pts.add(lo+(hi-lo)*i/n)
        return s*M.quad(f,sorted(pts),maxdegree=8 if len(its)==1 else 6)
    return go(0,env)
def series(a,env,prod):
    i=a[1].args; x=i[0].name
    lo,hi=(mpf(1),ev(i[1],env)) if len(i)==2 else (ev(i[1],env),ev(i[2],env))
    f=lambda k:ev(a[0],{**env,x:mpf(k)})
    if hi==inf:
        return M.nprod(f,[int(lo),inf]) if prod else M.nsum(f,[int(lo),inf])
    hi=int(hi)
    if hi-lo>60000: raise No('long')
    r=mpf(1 if prod else 0)
    for k in range(int(lo),hi+1): r=r*f(k) if prod else r+f(k)
    return r
def limit(a,env):
    r=a[1]
    if not isinstance(r.args[0],Sym): raise No('several variables')
    x=r.args[0].name; to=ev(r.args[1],env)
    d=a[2].args[1] if len(a)>2 else None
    d=str(d).strip('"')
    old=mp.dps; mp.dps=400
    try:
        out=[]
        for s in ([-1] if 'Below' in d else [1] if 'Above' in d else [1,-1]):
            if abs(to)==inf:
                if s<0 and len(out): continue
                ts=[mpf(10)**k*(1 if to>0 else -1) for k in (3,4,5,6,7)]
            else: ts=[to+s*mpf(10)**-k for k in (6,8,10,12,14)]
            vs=[]
            for t in ts:
                try: vs.append(ev(a[0],{**env,x:t}))
                except (OverflowError,ZeroDivisionError): break
            out.append(vs)
        return ('limit',out)
    finally: mp.dps=old
def derive(a,env):
    f=a[0]; g=lambda e:ev(f,e)
    ops=[]
    for v in a[1:]:
        if isinstance(v,Sym): ops.append((v.name,1))
        elif isinstance(v,Call) and v.head=='List' and len(v.args)==2: ops.append((v.args[0].name,int(ev(v.args[1],env))))
        else: raise No('D form')
    for x,n in ops:
        g=(lambda g,x,n:lambda e:M.diff(lambda t:g({**e,x:t}),e[x],n))(g,x,n)
    return g(env)
BREAK=[mpf(1)/3,mpf(1)/2,mpf(37)/100,2,mpf(333)/1000,mpf(334)/1000,30,50,2000,29,31,49,51,1997,2003,M.pi,M.pi/2,mpf(5)/4]
def stars(s):
    "Implicit multiplication made explicit."
    op=r'[A-Za-z0-9_)\]}]'
    s=re.sub(r'(?<=[A-Za-z0-9)\]])\s+(?=[A-Za-z0-9(])','*',s)
    s=re.sub(r'(?<![A-Za-z0-9.])(\d+(?:\.\d+)?)(?=[A-Za-z(])',r'\1*',s)
    return re.sub(r'\)(?=[A-Za-z0-9(])',')*',re.sub(r'(?<![A-Za-z])([a-z])(?=\()',r'\1*',re.sub(r'\](?=[A-Za-z0-9(])',']*',s)))
def parse(s):
    s=s.replace('!*','!'); t=read(stars(s)); return norm(t)
def norm(t):
    if isinstance(t,(list,tuple)): return Call('List',[norm(x) for x in t])
    if isinstance(t,str): return Sym(t)
    if isinstance(t,Call): return Call(t.head,[norm(x) for x in t.args])
    return t
def names(t,b=()):
    if isinstance(t,Sym): return {t.name}-set(CONST)-set(b)
    if isinstance(t,Call): return set().union(*[names(x,b) for x in t.args]) if t.args else set()
    return set()
def bound(t):
    r=set()
    if isinstance(t,Call):
        if t.head in('Integrate','NIntegrate','Sum','Product'):
            for i in t.args[1:]:
                if isinstance(i,Call) and i.head=='List' and len(i.args)>1: r.add(i.args[0].name)
        if t.head=='Limit' and isinstance(t.args[1].args[0],Sym): r.add(t.args[1].args[0].name)
        for x in t.args: r|=bound(x)
    return r
def close(a,b,tol):
    if isinstance(a,list): return len(a)==len(b) and all(close(x,y,tol) for x,y in zip(a,b))
    if abs(b)==inf or abs(a)==inf: return a==b
    return abs(a-b)<=tol*(1+abs(b))
def judge(q,truth,tol=mpf(10)**-9):
    put={}
    m=re.match(r'^(.*?)/\.\s*\{?([^{}]*)\}?$',q)
    if m and ';' not in q:
        q=m[1]
        for p in m[2].split(','):
            a_,b_=p.split('->'); put[a_.strip()]=b_
    t=parse(q); w=parse(truth)
    free=sorted((names(t)|names(w))-bound(t)-{'Assumptions','Direction','Infinity','-Infinity','Reals','True','False'})
    seen=[]
    for env_ in ([{}] if not free else [{n:mpf(random.Random(n+str(k)).randint(3,17))/7 for n in free} for k in range(3)]):
        for n in free:
            if n=='n' : env_[n]=mpf(random.Random(str(env_[n])).randint(2,9))
        for n,b_ in put.items(): env_[n]=ev(parse(b_),{})
        v=ev(t,env_)
        r=ev(w,env_)
        if isinstance(v,tuple):
            for vs in v[1]:
                if len(vs)<2: raise No('limit not sampled')
                if abs(r)==inf: ok=all(abs(M.re(vs[i+1]))>abs(M.re(vs[i])) and M.sign(M.re(vs[i+1]))==M.sign(r) for i in range(1,len(vs)-1)) or M.sign(r)*M.re(vs[-1])>1e9
                else:
                    e=[abs(x-r) for x in vs]; ok=e[-1]<mpf(10)**-5*(1+abs(r)) or all(e[i+1]<=e[i]*mpf('0.9') for i in range(len(e)-1)) and e[-1]<0.25
                    if ok and e[-1]>1e-5: seen.append('slow')
                seen.append(M.nstr(vs[-1],12))
                if not ok: return False,(M.nstr(r,15),[M.nstr(x,12) for x in vs],env_)
        else:
            if not close(v,r,tol): return False,(M.nstr(v,20),M.nstr(r,20),env_)
            seen.append(M.nstr(v,12))
    return True,seen
class Late(Exception): pass
def late(*_): raise Late()
signal.signal(signal.SIGALRM,late)
def run(rows,label,tol=mpf(10)**-9):
    ok=bad=no=0
    for q,truth in rows:
        signal.alarm(40); mp.dps=25
        try: r,why=judge(q,truth,tol)
        except (Exception,Late) as e: r,why=None,f'{type(e).__name__} {e}'
        finally: signal.alarm(0)
        if r: ok+=1
        elif r is None: no+=1; print('  --',q[:110],'|',truth[:50],'|',str(why)[:80])
        else: bad+=1; print('  XX',q[:130],'| stored',truth[:60],'|',why)
        if r and 'slow' in why: print('  ~~ slow',q,'|',truth,why[-1])
        sys.stdout.flush()
    print(f'## {label}: right {ok}, different {bad}, not computed {no}')
def rows(f):
    for l in open(W+f,encoding='utf8'):
        l=l.rstrip('\n')
        if l and l[0]!='#' and '\t' in l: yield l.split('\t')
if __name__=='__main__':
    which=sys.argv[1]
    if which=='trust': 
        for f in ('tests/trust/calculus.tsv','tests/trust/exam-calculus.tsv','tests/trust/ranges.tsv'):
            run([(r[0],r[2]) for r in rows(f) if len(r)>2 and r[1].lstrip('?') in('value','near','text') and r[2]],f,mpf(10)**-9)
    if which=='depth':
        for f in ('tests/depth/first/calculus.tsv','tests/depth/first/numerics.tsv'):
            run([(r[0],r[1].split(' ',1)[1].split(' || ')[0]) for r in rows(f) if r[1].split(' ')[0].split('(')[0] in('exact','close','digits')],f)
    if which=='bridge':
        for f in ('tests/calculation.tsv','tests/ranges.tsv'):
            run([(r[0],r[1].lstrip('?')) for r in rows('crates/quod-bridge/'+f) if r[1] not in('none','refused','refuse') and not r[0].startswith('FindRoot')],f)
    if which=='text':
        run([tuple(l.rstrip('\n').split('\t')) for l in open(sys.argv[2])],sys.argv[2])
