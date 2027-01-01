"""The reference numbers of quod-special against the rigorous balls of FLINT (needs python-flint)."""
import pathlib
import flint, collections
from fractions import Fraction as Q
from flint import acb, arb, fmpq
import sys

flint.ctx.prec=6000
def num(s):
    def one(t): a=Q(t); return arb(fmpq(a.numerator,a.denominator))
    p=s.split(','); return acb(one(p[0]), one(p[1])) if len(p)>1 else acb(one(p[0]))
pi=acb.pi()
def eta(s): return s.dirichlet_eta() if hasattr(s,'dirichlet_eta') else (1-acb(2)**(1-s))*s.zeta()
R=lambda z:z.rgamma()
def lowreg(a,z): return 1-z.gamma_upper(a)*R(a)
F={'AiryAi':lambda z:z.airy_ai(),'AiryAiPrime':lambda z:z.airy_ai(derivative=1),'AiryBi':lambda z:z.airy_bi(),'AiryBiPrime':lambda z:z.airy_bi(derivative=1),
'ArithmeticGeometricMean':lambda a,b:a.agm(b),'BesselI':lambda n,z:z.bessel_i(n),'BesselJ':lambda n,z:z.bessel_j(n),'BesselK':lambda n,z:z.bessel_k(n),'BesselY':lambda n,z:z.bessel_y(n),
'Beta':lambda *a:a[0].gamma()*a[1].gamma()*R(a[0]+a[1]) if len(a)==2 else a[0].beta_lower(a[1],a[2]),
'BetaRegularized':lambda z,a,b:z.beta_lower(a,b,regularized=True),
'CosIntegral':lambda z:z.ci(),'CoshIntegral':lambda z:z.chi(),'SinIntegral':lambda z:z.si(),'SinhIntegral':lambda z:z.shi(),
'DirichletBeta':lambda s:acb(4)**(-s)*(s.zeta(acb(fmpq(1,4)))-s.zeta(acb(fmpq(3,4)))),'DirichletEta':eta,
'EllipticE':lambda m:m.elliptic_e(),'EllipticK':lambda m:m.elliptic_k(),'Erf':lambda z:z.erf(),'Erfc':lambda z:z.erfc(),'Erfi':lambda z:z.erfi(),
'ExpIntegralE':lambda n,z:z.expint(n),'ExpIntegralEi':lambda z:z.ei(),'Factorial':lambda z:(z+1).gamma(),'FresnelC':lambda z:z.fresnel_c(),'FresnelS':lambda z:z.fresnel_s(),
'Gamma':lambda *a:a[0].gamma() if len(a)==1 else a[1].gamma_upper(a[0]) if len(a)==2 else a[1].gamma_upper(a[0])-a[2].gamma_upper(a[0]),
'GammaRegularized':lambda a,z:z.gamma_upper(a,regularized=1),'HarmonicNumber':lambda z:(z+1).digamma()+arb.const_euler(),'HurwitzZeta':lambda s,a:s.zeta(a),
'Hypergeometric0F1':lambda b,z:z.hypgeom_0f1(b),'Hypergeometric1F1':lambda a,b,z:z.hypgeom_1f1(a,b),'Hypergeometric2F1':lambda a,b,c,z:z.hypgeom_2f1(a,b,c),
'LogGamma':lambda z:z.lgamma(),'LogIntegral':lambda z:z.li(),'PolyGamma':lambda *a:a[0].digamma() if len(a)==1 else a[1].polygamma(a[0]),'PolyLog':lambda s,z:z.polylog(s),
'ProductLog':lambda *a:a[0].lambertw() if len(a)==1 else a[1].lambertw(int(a[0].real.unique_fmpz())),'Zeta':lambda *a:a[0].zeta(*a[1:])}
def theta(n,z,q):
    tau=q.log()/(pi*acb(0,1)); return acb.modular_theta(z/pi,tau)[int(n.real.unique_fmpz())-1]
F['EllipticTheta']=theta
c=collections.Counter(); bad=[]; un=collections.Counter()
for l in open(str(pathlib.Path(__file__).resolve().parents[2])+'/crates/quod-special/tests/refs.txt'):
    f=l.rstrip('\n').split('|'); d=int(f[1]); a=f[2:-2]
    for prec in (1200,3000,8000,20000):
        flint.ctx.prec=prec; pi=acb.pi()
        try: v=F[f[0]](*map(num,a))
        except Exception as e: un[f[0],type(e).__name__+str(e)[:60]]+=1; continue
        ok=True; known=True
        w=num(f[-2]),num(f[-1])
        size=max(abs(Q(f[-2])),abs(Q(f[-1])),Q(1,10**900))
        tol=size*Q(1,10**(d-1)) if d<=30 else size*Q(1,10**(d-3))
        for got,want in ((v.real,w[0].real),(v.imag,w[1].real)):
            e=abs(got-want); t=arb(fmpq(tol.numerator,tol.denominator))
            if e<t: pass
            elif e>t: ok=False
            else: known=False
        if known: break
    if not ok: bad.append((l[:200],str(v)[:160]))
    c['bad' if not ok else 'right' if known else 'undecided']+=1
    if ok and not known: un[f[0],'undecided']+=1
print(c); print(un); 
for b in bad[:40]: print(b)
print(len(bad))
