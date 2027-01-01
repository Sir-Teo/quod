"""Analysis: derivatives, integrals, limits, series, sums and products, differential equations,
special functions and constants to many digits, branch cuts, transforms.

Truths come from three directions where that is possible: PARI, mpmath or SymPy, and the rigorous
balls of FLINT. An indefinite integral is compared with a numerical integral of its integrand, and a
solution of a differential equation is put back into the equation."""
from fractions import Fraction as Q
from math import factorial
from frame import *
from frame.drivers import gp as gp_
from frame.values import Call, Num, Sym

# ---------------------------------------------------------------- small tools

def rat(r, top=9, low=4, zero=False):
    while True:
        v = Q(r.randint(-top, top), r.randint(1, low))
        if v or zero:
            return v

def gp(code, **more):
    """PARI takes no steps in brackets, so `(a=1;b=2;a+b)` becomes the body of a function."""
    if code.startswith('(') and ';' in code:
        return gp_('JF()', setup='JF()=' + code[1:-1], **more)
    return gp_(code, **more)

def p(v):
    """A rational number, safe inside any formula."""
    v = Q(v)
    return f'({v})' if v < 0 or v.denominator > 1 else str(v)

def g(f):
    return to(f, 'gp')

def at_series(f, n):
    """A formula for PARI with the power series X = x + O(x^n) in place of x."""
    return f'X=x+O(x^{n});', to(subs(read(f), {'x': 'X'}), 'gp')

def m(f):
    return to(f, 'maxima')

def s(f):
    return to(f, 'sympy')

def mpf(f):
    """A formula in x (or t) as mpmath calls."""
    return f'lambdify([x], {s(f)}, "mpmath")'

def area(f, a, b, digits=25, timeout=40, var='x'):
    """The integral over [a, b], with break points in `a` if it is a list, by mpmath. Halved steps tell whether it can be trusted."""
    ends = a if isinstance(a, list) else [a, b]
    ends = ', '.join(s(str(e)) if not isinstance(e, str) else s(e) for e in ends)
    setup = f'F = lambdify([{var}], {s(f)}, "mpmath")\nP = [mp.mpf(str(sympify(e).evalf(110)).replace("oo", "inf")) for e in [{ends}]]\nmp.mp.dps = 50\nA = mp.quad(F, P, maxdegree=9)\nmp.mp.dps = 70\nB = mp.quad(F, P, maxdegree=10)'
    return sympy(f'B if abs(A - B) <= mp.mpf(10)**(-{digits}) * max(1, abs(B)) else None', setup=setup, digits=digits, timeout=timeout)

def garea(f, points, digits=18, var='x'):
    """The same by PARI: adds the pieces between the points."""
    parts = ' + '.join(f'intnum({var}={a},{b},{g(f)})' for a, b in zip(points, points[1:]))
    return gp(parts, digits=digits, timeout=40)

def anti(f, where, digits=25):
    """An antiderivative at some points, by two programs that only integrate numbers."""
    w = ','.join(map(str, where))
    setup = f'F = lambdify([x], {s(f)}, "mpmath")\nW = [mp.mpf(Fraction(e).numerator)/Fraction(e).denominator for e in {[str(e) for e in where]}]\nmp.mp.dps = 40'
    return [gp(f'(W=[{w}];vector(#W,i,intnum(x=W[1],W[i],{g(f)})))', digits=digits, timeout=40),
            sympy(f'[mp.quad(F, [W[0], e]) if e != W[0] else mp.mpf(0) for e in W]', setup=setup, digits=digits, timeout=40)]

def diverges(ask, tag, truth=('Infinity',), **more):
    """Something that has no finite value. To refuse is right here; any number is wrong. Infinity is right where `truth` names it."""
    ok = set(truth) | {'Indeterminate', 'ComplexInfinity'}
    return Case(ask, constant('no finite value'), 'check', tag, check=lambda q, j: (isinstance(q, Sym) and q.name in ok or isinstance(q, Call) and q.head == 'Interval', f'a value for something that has none'), **more)

def delta(v):
    """KroneckerDelta, which the evaluation does not know, as a case distinction."""
    if isinstance(v, Call):
        if v.head == 'KroneckerDelta':
            return Call('If', (Call('Equal', (v.args[0], v.args[1] if len(v.args) > 1 else Num(0))), Num(1), Num(0)))
        return Call(v.head, [delta(e) for e in v.args])
    return v

# ---------------------------------------------------------------- random formulas

INNER = ['x', '{a}*x', 'x^2', 'x + {b}', '{a}*x + {b}', 'Sqrt[x]', '1/x', 'x^2 + {b}']
OUTER = ['Sin[{}]', 'Cos[{}]', 'Exp[{}]', 'Log[{}]', 'ArcTan[{}]', 'Tanh[{}]', 'Sinh[{}]', 'Cosh[{}]', 'Sqrt[{}]', '({})^{n}', 'Tan[{}]', '1/({})', 'ArcSinh[{}]', 'Sec[{}]', 'Exp[-({})]', '({})^(1/3)', 'Erf[{}]']

def formula(r, depth=2):
    f = r.choice(INNER).format(a=r.randint(1, 5), b=r.randint(1, 7))
    for _ in range(depth):
        k = r.randint(0, 5)
        if k < 4:
            f = r.choice(OUTER).replace('{}', f).replace('{n}', str(r.choice([2, 3, 5, -2])))
        else:
            h = r.choice(OUTER).replace('{}', r.choice(INNER).format(a=r.randint(1, 5), b=r.randint(1, 7))).replace('{n}', str(r.randint(2, 4)))
            f = r.choice(['({})*({})', '({})/({})', '({}) + ({})', '({}) - ({})']).format(f, h)
    return f

# ---------------------------------------------------------------- derivatives

def derivatives(r):
    f = formula(r, r.randint(1, 3))
    yield Case(f'D[{f}, x]', [maxima(f'diff({m(f)},x)'), sympy(f'diff({s(f)},x)')], 'function', 'derivative', vars={'x': (0, 2)})

    f, n = formula(r, r.randint(1, 2)), r.randint(2, 5)
    yield Case(f'D[{f}, {{x, {n}}}]', [maxima(f'diff({m(f)},x,{n})'), sympy(f'diff({s(f)},x,{n})')], 'function', 'derivative, higher', vars={'x': (0, 2)}, timeout=60, abs=1e-60)

    f = r.choice(['x^({a}*x)', '(x^2 + 1)^Sin[x]', 'Log[x]^x', 'x^(x^{b})', '(Sin[x] + 2)^(1/x)', 'x^Log[x]', '{a}^(x^2)', 'Log[{c}, x]', 'x^(1/{c})', 'ArcTan[x, {a}]', 'Abs[x - 1]*x^2', 'Sign[x - 2]*x^{b}', 'Sqrt[x + Sqrt[x + Sqrt[x]]]', 'ArcSin[x/4]^{c}', 'ArcCos[1/(x + 2)]', 'ArcCosh[x + {c}]', 'ArcTanh[x/4]', 'Coth[x]', 'Csch[x]^2', 'ArcCot[x]', 'ArcSec[x + {c}]', 'ArcCsc[x + {c}]']).format(a=r.randint(2, 5), b=r.randint(2, 3), c=r.randint(2, 6))
    at = ['1/3', '7/5', '11/5', '14/5']
    py = s(f) if 'ArcCot' not in f and 'ArcSec' not in f and 'ArcCsc' not in f and 'ArcTan[x,' not in f else {'ArcCot': 'atan(1/x)', 'ArcSec': f'acos(1/({f[7:-1]}))', 'ArcCsc': f'asin(1/({f[7:-1]}))', 'ArcTan': f'atan2({f.split(",")[-1][:-1]}, x)'}[f[:6]]
    yield Case(f'D[{f}, x]', sympy('[mp.diff(F, mp.mpf(e)) for e in P]', setup=f'F = lambdify([x], {py}, "mpmath")\nmp.mp.dps = 60\nP = [mp.mpf(1)/3, mp.mpf(7)/5, mp.mpf(11)/5, mp.mpf(14)/5]', digits=20), 'function', 'derivative, awkward', points=at)

    f, a = formula(r, 2), Q(r.randint(1, 8), r.randint(2, 5))
    yield Case(f'D[{f}, x] /. x -> {a}', [maxima(f'ev(diff({m(f)},x),x={a})'), gp(f'derivnum(x={a},{g(f)})', digits=35) if 'Erf' not in f else sympy(f'diff({s(f)},x).subs(x,Rational({a.numerator},{a.denominator}))')], 'number', 'derivative at a point')

    a, b, c = (r.randint(1, 5) for _ in range(3))
    f = r.choice([f'x^{a}*y^{b} + Sin[{c}*x*y]', f'Exp[{a}*x - {b}*y]*x^{c}', f'Log[x^2 + {a}*y^2]', f'x^y', f'ArcTan[y/x]', f'y^{a}/(x + {b}*y)', f'Sqrt[x^2 + y^2 + {a}]'])
    i, j = r.randint(1, 3), r.randint(1, 2)
    yield Case(f'D[{f}, {{x, {i}}}, {{y, {j}}}]', [maxima(f'diff({m(f)},x,{i},y,{j})'), sympy(f'diff({s(f)},x,{i},y,{j})')], 'function', 'derivative, mixed', vars={'x': (0, 3), 'y': (0, 3)})

    f = f.replace('ArcTan[y/x]', 'ArcTan[y]*x')
    what = r.choice(['Grad', 'Laplacian', 'D'])
    if what == 'Laplacian':
        yield Case(f'Laplacian[{f}, {{x, y}}]', [maxima(f'diff({m(f)},x,2)+diff({m(f)},y,2)'), sympy(f'diff({s(f)},x,2)+diff({s(f)},y,2)')], 'function', 'vector calculus', vars={'x': (0, 3), 'y': (0, 3)})
    else:
        yield Case(f'Grad[{f}, {{x, y}}]' if what == 'Grad' else f'D[{f}, {{{{x, y}}}}]', [maxima(f'[diff({m(f)},x),diff({m(f)},y)]'), sympy(f'[diff({s(f)},x),diff({s(f)},y)]')], 'function', 'vector calculus', vars={'x': (0, 3), 'y': (0, 3)})
    u, v, w = f'x^{a}*y*z', f'Sin[{b}*x*z]', f'y^{c}*Exp[z]'
    if r.random() < .5:
        yield Case(f'Curl[{{{u}, {v}, {w}}}, {{x, y, z}}]', sympy(f'[diff({s(w)},y)-diff({s(v)},z), diff({s(u)},z)-diff({s(w)},x), diff({s(v)},x)-diff({s(u)},y)]'), 'function', 'vector calculus', vars={k: (0, 2) for k in 'xyz'})
    else:
        yield Case(f'Div[{{{u}, {v}, {w}}}, {{x, y, z}}]', sympy(f'diff({s(u)},x)+diff({s(v)},y)+diff({s(w)},z)'), 'function', 'vector calculus', vars={k: (0, 2) for k in 'xyz'})

    a, k = r.randint(1, 4), r.randint(0, 3)
    f, q = r.choice([(f'BesselJ[{k}, {a}*x]', f'mp.besselj({k},{a}*u)'), (f'BesselK[{k}, x^2]', f'mp.besselk({k},u**2)'), (f'Gamma[{a}*x]', f'mp.gamma({a}*u)'), (f'Log[Gamma[x]]', 'mp.loggamma(u)'), (f'PolyGamma[{k}, x]', f'mp.psi({k},u)'), (f'Erfc[{a}*x]', f'mp.erfc({a}*u)'), (f'Erfi[x/{a}]', f'mp.erfi(u/{a})'),
        (f'ExpIntegralEi[{a}*x]', f'mp.ei({a}*u)'), (f'SinIntegral[x^{a}]', f'mp.si(u**{a})'), (f'CosIntegral[{a}*x]', f'mp.ci({a}*u)'), (f'LogIntegral[x + 1]', 'mp.li(u+1)'), (f'FresnelS[{a}*x]', f'mp.fresnels({a}*u)'), (f'EllipticK[x/4]', 'mp.ellipk(u/4)'), ('EllipticE[x/4]', 'mp.ellipe(u/4)'),
        (f'PolyLog[{k}, x/4]', f'mp.polylog({k},u/4)'), ('ProductLog[x]', 'mp.lambertw(u)'), (f'(x^{a})!', f'mp.gamma(u**{a}+1)'), ('Beta[x, 2]', 'mp.beta(u,2)'), ('BesselY[1/2, x]', 'mp.bessely(0.5,u)'), ('BesselI[x, 2]', 'mp.besseli(u,2)'), ('Gamma[3, x]', 'mp.gammainc(3,u)'), ('HarmonicNumber[x]', 'mp.harmonic(u)'), ('ProductLog[-1, -x/9]', 'mp.lambertw(-u/9,-1)'), ('Zeta[x + 1]', 'mp.zeta(u+1)'), ('Binomial[x, 2]', 'u*(u-1)/2'), ('ExpIntegralE[2, x]', 'mp.expint(2,u)'), ('Hypergeometric2F1[1/2, 1, 3, x/4]', 'mp.hyp2f1(0.5,1,3,u/4)')])
    yield Case(f'D[{f}, x]', sympy('[mp.diff(F, e) for e in P]', setup=f'F = lambda u: {q}\nmp.mp.dps = 60\nP = [mp.mpf(1)/3, mp.mpf(7)/5, mp.mpf(11)/5]', digits=18), 'function', 'derivative of a special function', points=['1/3', '7/5', '11/5'])

    a, b = r.randint(2, 9), r.randint(2, 6)
    f, q = r.choice([(f'x^{b} ln(x)', f'x^{b}*Log[x]'), (f'sin({a}x)/x', f'Sin[{a}*x]/x'), (f'e^(-{a}x) cos({b}x)', f'Exp[-{a}*x]*Cos[{b}*x]'), (f'sqrt(x^2+{a})', f'Sqrt[x^2+{a}]'), (f'ln(ln(x+{b}))', f'Log[Log[x+{b}]]'), (f'(x^2+{a})/(x-{b + 3})', f'(x^2+{a})/(x-{b + 3})'), (f'{a}^x', f'{a}^x'), (f'arctan(x/{a})', f'ArcTan[x/{a}]'), (f'cos^2({a}x)', f'Cos[{a}*x]^2'), (f'x^{b} e^x sin x', f'x^{b}*Exp[x]*Sin[x]')])
    n, words = r.choice([(1, 'derivative of {}'), (1, 'differentiate {}'), (1, 'd/dx {}'), (2, 'second derivative of {}'), (3, 'third derivative of {} with respect to x'), (1, 'what is the derivative of {} with respect to x?'), (1, 'slope of {} at x = 2')])
    if 'slope' in words:
        yield Case(words.format(f), [sympy(f'diff({s(q)},x).subs(x,2)'), maxima(f'ev(diff({m(q)},x),x=2)')], 'number', 'derivative in words', page=True)
    else:
        yield Case(words.format(f), [maxima(f'diff({m(q)},x,{n})'), sympy(f'diff({s(q)},x,{n})')], 'function', 'derivative in words', page=True, vars={'x': (0, 2)})

# ---------------------------------------------------------------- integrals

def integrals(r):
    a, b, c, n = r.randint(1, 6), r.randint(1, 6), r.randint(1, 9), r.randint(1, 4)
    where = ['1/4', '1/2', '1', '3/2', '2']
    def indefinite(f, tag, where=where):
        return Case(f'Integrate[{f}, x]', anti(f, where), 'upto-constant', tag, points=where, abs=0, timeout=60)

    f = r.choice([f'({rat(r)}*x^{n} + {c})/((x + {a})^2*(x^2 + {b}))', f'x^{n}/(x^2 + {a}*x + {a * a})', f'1/(x^{n + 2} + {a})', f'1/((x + {a})*(x + {b + 6})*(x + {c + 12}))', f'x/(x^4 + {a}*x^2 + {b})', f'1/(x^2 + {a})^{n}', f'(x^5 + {c})/(x^2 + 1)', f'1/(x*(x^{n} + {a}))', f'(x + {b})^{n + 6}', f'1/(x^4 + {a * a})', f'1/(x^3 + x + {c})'])
    yield indefinite(f, 'integral, rational')
    f = r.choice([f'x^{n}*Exp[-{a}*x]', f'x^{n}*Sin[{a}*x]', f'Exp[{a}*x]*Cos[{b}*x]', f'x^{n}*Log[x]^{r.randint(1, 3)}', f'Log[x + {a}]/x^2', f'ArcTan[{a}*x]', f'x*ArcTan[x]', f'x^{n}*ArcSin[x/3]', f'Exp[Sqrt[x]]', f'Log[x^2 + {a}]', f'x^2*Exp[x]*Sin[x]', f'Sin[Log[x]]', f'x*Cosh[{a}*x]', f'Exp[x]/(Exp[x] + {a})', f'1/(Exp[x] + {b})', f'1/(x*(Log[x]^2 + {a}))', f'{a}^x*x', f'x^{n}*Exp[-x^2]'])
    yield indefinite(f, 'integral, elementary')
    f = r.choice([f'Sin[{a}*x]^{n + 1}', f'Cos[x]^{n}*Sin[x]^{r.randint(1, 4)}', f'Tan[x/3]^{n + 1}', f'1/({a + 1} + Cos[x])', f'1/({a + b} + {a}*Sin[x])', f'Sin[{a}*x]*Cos[{b}*x]', f'1/Cos[x/3]^{n}', f'Sin[x]/(1 + Cos[x]^2)', f'1/(1 + Sin[x]^2)', f'x*Sin[x]^2', f'Cos[x]/Sqrt[1 + Sin[x]]', f'Tanh[{a}*x]^2', f'1/Cosh[x]^{n}', f'1/(Sin[x] + Cos[x] + 2)'])
    yield indefinite(f, 'integral, trigonometric')
    f = r.choice([f'Sqrt[x^2 + {a}]', f'1/Sqrt[x^2 + {a}*x + {c}]', f'x^{n}/Sqrt[{a + 4} - x^2]', f'x^{n}*Sqrt[x + {a}]', f'1/(x*Sqrt[x^2 + {a}])', f'1/(1 + Sqrt[x])', f'Sqrt[x]/(1 + x^(1/3))', f'Sqrt[(x + {a})/(x + {a + b})]', f'x^{n}*(x^2 + {a})^(3/2)', f'1/(x^2*Sqrt[{a + 4} - x^2])', f'(x + {a})^(2/3)*x', f'1/(x^(1/2) + x^(1/4))'])
    yield indefinite(f, 'integral, roots')
    f = r.choice([f'Exp[-{a}*x^2]', f'Sin[x]/x', f'Cos[{a}*x]/x', f'Exp[x]/x', f'1/Log[x + 2]', f'Sin[{a}*x^2]', f'Log[1 + x]/x', f'Exp[-x]/x^2', f'x^2*Exp[-{a}*x^2]', f'Erf[{a}*x]', f'x*Log[x]/(1 + x)', f'Log[x]/(x + {a})', f'Exp[x^2]', f'1/Sqrt[1 + x^4]', f'x/(Exp[x] - 1)', f'ArcTan[x]/x', f'BesselJ[1, x]', f'x*BesselJ[0, x]'])
    yield indefinite(f, 'integral, needs a special function')
    f = r.choice([f'Abs[x - {1}]', f'Max[x, x^2]', f'Floor[2*x]', f'Sign[x - 1]*x', f'If[x < 1, x, {a}]', f'Abs[x^2 - 1]*x', f'Min[1, x^2]', f'Sqrt[(x - 1)^2]'])
    fpy = f'Piecewise((x, x < 1), ({a}, True))' if f.startswith('If') else s(f)
    yield Case(f'Integrate[{f}, x]', sympy('[sum(mp.quad(F, [B[i], B[i + 1]]) for i in range(j)) for j in range(len(B))]', setup=f'F = lambdify([x], {fpy}, "mpmath")\nmp.mp.dps = 30\nB = [mp.mpf(i)/4 for i in range(-4, 8)]', digits=12), 'upto-constant', 'integral with corners', points=[str(Q(i, 4)) for i in range(-4, 8)])

    # A letter in the integrand: compared at values of it.
    f, rng = r.choice([(f'Exp[k*x]', None), (f'x^k', None), (f'1/(x^2 + k^2)', None), (f'Cos[k*x]*Exp[-x]', None), (f'x*Sin[k*x]', None), (f'1/(x + k)^2', None), (f'(k*x + 1)^3', None), (f'Log[k*x]', None)])
    kk = Q(r.randint(1, 9), 2)
    num = f.replace('k', p(kk))
    yield Case(f'Integrate[{f}, x] /. k -> {kk}', anti(num, where), 'upto-constant', 'integral with a letter', points=where)

    # ---- definite
    lo, hi = sorted([rat(r, zero=True), rat(r, zero=True)])
    hi += lo == hi
    f = r.choice([f'x^{n}*Exp[{rat(r, 3)}*x]', f'1/(x^2 + {a})', f'(x^3 - {a}*x + {b})/(x^2 + {c})', f'x^2*Sin[{a}*x]', f'Cos[x]^{n + 1}', f'1/(1 + Exp[x])', f'Exp[x]*Sin[{b}*x]', f'1/(x^4 + {a}*x^2 + {b * b})', f'ArcTan[x]', f'x*Cosh[x]', f'Sqrt[x^2 + {a}]', f'Exp[-x^2]*x^{n}'])
    yield Case(f'Integrate[{f}, {{x, {lo}, {hi}}}]', [garea(f, [p(lo), p(hi)]), area(f, lo, hi)], 'number', 'definite integral', timeout=60, abs=1e-30)
    w = r.choice([2, 4, 6, 1, 3])
    f = r.choice([f'1/({a + b} + {a}*Cos[x])', f'1/({a + b} + {a}*Sin[x])', f'1/({a} + {b}*Sin[x]^2)', f'Cos[{n}*x]/({a + 1} + Cos[x])', f'Sin[x]^{n}*Cos[x]^2', f'1/({a + 1} + Cos[x])^2', f'x/(2 + Cos[x])', f'Sqrt[1 - Cos[x]]', f'Abs[Sin[x]]', f'Sin[{a}*x]*Sin[{b}*x]', f'Log[{a + 1} + Cos[x]]', f'Sin[x]^2/(5 + 4*Cos[x])'])
    pts = [f'{i}*Pi/2' for i in range(w + 1)]
    yield Case(f'Integrate[{f}, {{x, 0, {w}*Pi/2}}]', [garea(f, pts), area(f, pts, None)], 'number', 'over whole periods', timeout=60, abs=1e-30)
    f, gpt, ends = r.choice([(f'Exp[-{a}*x^2]*Cos[{b}*x]', None, '0'), (f'x^{n}*Exp[-{a}*x]', None, '0'), (f'Exp[-{a}*x]*Sin[{b}*x]', None, '0'), (f'1/(x^2 + {a})^{n}', None, '-Infinity'), (f'1/(x^2 + {a}*x + {a * a})', None, '-Infinity'), (f'x^2/(x^4 + {a})', None, '0'), (f'Exp[-{a}*x^2 + {b}*x]', None, '-Infinity'), (f'1/(x^3 + {a})', None, '0'), (f'1/Cosh[{a}*x]', None, '-Infinity'), (f'x/(Exp[{a}*x] - 1)', None, '0'), (f'x^3/(Exp[x] + 1)', None, '0'), (f'Log[x]*Exp[-{a}*x]', None, '0'), (f'Exp[-x]*x^({a}/2)', None, '0'), (f'Log[1 + {a}/x^2]', None, '0'), (f'(Exp[-{a}*x] - Exp[-{a + b}*x])/x', None, '0'), (f'1/(x^4 + x^2 + 1)', None, '0'), (f'Erfc[{a}*x]', None, '0'), (f'x^{n}*Exp[-{a}*x^2]', None, '-Infinity')])
    br = [ends, '0', '1', '4', 'Infinity'] if ends != '0' else ['0', '1', '4', 'Infinity']
    yield Case(f'Integrate[{f}, {{x, {ends}, Infinity}}]', area(f, br, None, digits=15), 'number', 'improper integral', timeout=60, abs=1e-30)
    f, brk, tail = r.choice([(f'Sin[{a}*x]/x', None, f'Pi/2'), (f'Cos[{a}*x]/(x^2 + {b})', None, f'Pi*Exp[-{a}*Sqrt[{b}]]/(2*Sqrt[{b}])'), (f'x*Sin[{a}*x]/(x^2 + {b})', None, f'Pi*Exp[-{a}*Sqrt[{b}]]/2'), (f'Sin[{a}*x]^2/x^2', None, f'Pi*{a}/2'), (f'Cos[x^2]', None, 'Sqrt[Pi/8]'), (f'(1 - Cos[{a}*x])/x^2', None, f'Pi*{a}/2'), (f'(Cos[{a}*x] - Cos[{a + b}*x])/x', None, f'Log[{a + b}/{a}]'), (f'Sin[{a}*x]/Sqrt[x]', None, f'Sqrt[Pi/(2*{a})]'), (f'Sin[x]^3/x^3', None, '3*Pi/8'), (f'Sin[{a}*x]*Cos[{a + b}*x]/x', None, '0')])
    yield Case(f'Integrate[{f}, {{x, 0, Infinity}}]', [constant(read(tail)), sympy(f'mp.quadosc(lambdify([x], {s(f)}, "mpmath"), [0, mp.inf], omega={a if "x^2]" not in f else 1})', setup='mp.mp.dps = 20', digits=8, timeout=40)] if 'x^2]' not in f and '(1 -' not in f else constant(read(tail)), 'number', 'improper, oscillating', timeout=60, abs=1e-7 if tail == '0' else 0)
    f, br = r.choice([(f'Log[x]^{n}', ['0', '1']), (f'x^{n}*Log[x]', ['0', '1']), (f'1/Sqrt[x*(1 - x)]', ['0', '1/2', '1']), (f'x^(-{a}/{a + b})', ['0', '1']), (f'1/Sqrt[{a * a} - x^2]', ['0', f'{a}']), (f'Log[x]/(1 + x)', ['0', '1']), (f'Log[1 - x]/x', ['0', '1/2', '1']), (f'Log[Sin[x]]', ['0', 'Pi/2']), (f'Sqrt[x]*Log[x]', ['0', '1']), (f'(1 - x)^(1/{a + 1})*x^{n}', ['0', '1']), (f'1/(Sqrt[x]*(x + {a}))', ['0', '1', f'{b + 1}']), (f'Log[x]^2/(1 + x^2)', ['0', '1']), (f'x^x', ['0', '1']), (f'ArcSin[x]', ['-1', '0', '1']), (f'Log[x]*Log[1 - x]', ['0', '1/2', '1'])])
    yield Case(f'Integrate[{f}, {{x, {br[0]}, {br[-1]}}}]', area(f, br, None, digits=15) if 'x^(-' not in f else constant(Q(a + b, b)), 'number', 'singular at an end', timeout=60)
    f, lo, hi, truth = r.choice([(f'1/x^{a}', '-1', '1', ['Infinity'] if a % 2 == 0 else []), (f'1/(x - {a})', '0', f'{a + b}', []), (f'1/(x - {a})^2', '0', f'{a + b}', ['Infinity']), (f'Tan[x]', '0', 'Pi', []), (f'1/x', '1', 'Infinity', ['Infinity']), (f'1/Sqrt[x]', f'{a}', 'Infinity', ['Infinity']), (f'Exp[x]', '0', 'Infinity', ['Infinity']), (f'Sin[{a}*x]', '0', 'Infinity', []), (f'x/(x^2 + {a})', '0', 'Infinity', ['Infinity']), (f'1/(x^2 - {a * a})', '0', f'{a + b}', []), (f'x^3', '-Infinity', 'Infinity', []), (f'1/Cos[x]^2', '0', 'Pi', ['Infinity']), (f'1/(1 - x)^{n}', '0', '1', ['Infinity']), (f'1/(x*Log[x])', '2', 'Infinity', ['Infinity']), (f'1/(x^3 - {a})', '0', f'{a + 1}', []), (f'1/(x^2 - {a}*x)', '1/2', f'{a + b}', []), (f'x/(x^2 + {a})', '-Infinity', 'Infinity', []), (f'Log[x]/(x - {a})^2', '1', f'{a + b}' if a > 1 else '3', ['Infinity'] if a > 1 else ['Infinity'])])
    yield diverges(f'Integrate[{f}, {{x, {lo}, {hi}}}]', 'divergent integral', truth)
    f, pts = r.choice([(f'Abs[x^2 - {a}]', [-3, f'-Sqrt[{a}]', f'Sqrt[{a}]', 4]), (f'Abs[x - {a}] + Abs[x + {b}]', [-8, -b, a, 8]), (f'Floor[x]*x', [0, 1, 2, 3, Q(7, 2)]), (f'Max[x^2, {a * a}]', [-7, -a, a, 7]), (f'Min[Sin[x], 1/2]', [0, 'Pi/6', '5*Pi/6', 'Pi']), (f'Sign[x]*Exp[x]', [-2, 0, 1]), (f'If[x > {a}, x^2, 1]', [0, a, a + 2]), (f'Abs[Cos[x] - 1/2]', [0, 'Pi/3', 'Pi']), (f'Mod[x, 2]', [0, 2, 4, 5]), (f'Ceiling[x/2]', [0, 2, 4, 5]), (f'UnitStep[x - {a}]*x', [0, a, 9]), (f'Sqrt[x^2 - 2*x + 1]', [-1, 1, 3]), (f'Abs[x]^3', [-2, 0, 2]), (f'Max[x, x^2, x^3]', [-2, 0, 1, 2])])
    fpy = {'If': f'Piecewise((x**2, x > {a}), (1, True))', 'UnitStep': f'x*Heaviside(x-{a},1)', 'Ceiling': 'ceiling(x/2)'}.get(f.split('[')[0]) or s(f)
    ends = ', '.join(s(str(e)) for e in pts)
    yield Case(f'Integrate[{f}, {{x, {pts[0]}, {pts[-1]}}}]', sympy('mp.quad(F, P)', setup=f'F = lambdify([x], {fpy}, "mpmath")\nmp.mp.dps = 30\nP = [mp.mpf(str(N(e, 40))) for e in [{ends}]]', digits=12), 'number', 'definite, with corners')
    k = r.randint(0, 4)
    f, x1, yy = [(f'x^{n}*y + {a}', f'{b}', ('0', 'x')), (f'x*Exp[-y]', '1', ('0', 'x^2')), (f'Sin[x + y]', 'Pi/2', ('0', 'Pi/2')), (f'x*y^{n}', '1', ('x', '2*x + 1')), (f'1/(1 + x + y)', f'{a}', ('0', '1'))][k]
    if r.random() < .7:
        yield Case(f'Integrate[{f}, {{x, 0, {x1}}}, {{y, {yy[0]}, {yy[1]}}}]', [maxima(f'integrate(ratsimp(integrate({m(f)},y,{m(yy[0])},{m(yy[1])})),x,0,{m(x1)})'), gp(f'intnum(x=0,{g(x1)},intnum(y={g(yy[0])},{g(yy[1])},{g(f)}))', digits=25)], 'number', 'double integral', timeout=60)
    else:
        yield Case(f'NIntegrate[{f}, {{x, 0, {x1}}}, {{y, {yy[0]}, {yy[1]}}}]', gp(f'intnum(x=0,{g(x1)},intnum(y={g(yy[0])},{g(yy[1])},{g(f)}))', digits=25), 'number', 'double integral', timeout=60, rel=1e-8)
    A = Q(r.randint(1, 9), 2)
    f, ask, t = r.choice([(f'Exp[-k*x]', '{x, 0, 1}', [0, 1]), (f'x^k', '{x, 0, 1}', [0, 1]), (f'x^2*Exp[-k*x]', '{x, 0, Infinity}', [0, 1, 'Infinity']), (f'1/(x^2 + k^2)', '{x, 0, Infinity}', [0, 1, 'Infinity']), (f'Exp[-k*x^2]', '{x, -Infinity, Infinity}', ['-Infinity', 0, 'Infinity']), (f'Abs[x - k]', '{x, 0, 1}', [0, A, 1] if A < 1 else [0, 1]), (f'Cos[k*x]', '{x, 0, Pi}', [0, 'Pi']), (f'1/(x + k)', '{x, 0, 2}', [0, 2]), (f'Sqrt[k^2 - x^2]', '{x, 0, k}', [0, A]), (f'1/(k + Cos[x])', '{x, 0, Pi}', [0, 'Pi']), (f'x^(k - 1)*Exp[-x]', '{x, 0, Infinity}', [0, 1, 'Infinity']), (f'Max[x, k]', '{x, 0, 3}', sorted({Q(0), min(A, Q(3)), Q(3)})), (f'Log[x + k]', '{x, 0, 1}', [0, 1])])
    if 'k + Cos' in f and A <= 1:
        A += 2
    yield Case(f'Integrate[{f}, {ask}] /. k -> {A}', area(f.replace('k', p(A)), t, None, digits=12), 'number', 'definite with a letter', timeout=60, abs=1e-30)

    # ---- numerical
    f, lo, hi, pts = r.choice([(f'Exp[-{a}*x^2]', 0, b, None), (f'Sin[{a}*x^2]', 0, 2, None), (f'1/(1 + {a}*x^4)', 0, b, None), (f'Exp[Sin[{a}*x]]', 0, 3, None), (f'Sqrt[1 + x^{n + 2}]', 0, b, None), (f'Log[1 + x^2]*Cos[x]', 0, b, None), (f'x^x', 1, 3, None), (f'Cos[{a}*Sin[x] - {b}*x]', 0, 3, None), (f'ArcTan[x]/(1 + x)', 0, a, None), (f'Exp[-x]*Log[x + {b}]', 0, a, None), (f'1/Gamma[x + 1]', 0, 3, None), (f'x^{n}/(Exp[x] - 1/2)', 0, 2, None)])
    yield Case(f'NIntegrate[{f}, {{x, {lo}, {hi}}}]', [garea(f, [lo, hi]), area(f, lo, hi)], 'number', 'NIntegrate, smooth')
    K = r.choice([30, 100, 300])
    f, pts = r.choice([(f'Sin[{K}*x]*Exp[-x]', [0] + [Q(i, 20) for i in range(1, 21)]), (f'Exp[-{K * K}*(x - 1/3)^2]', [0, '1/3-1/20', '1/3', '1/3+1/20', 1]), (f'1/(1 + {K * K}*(x - 2/7)^2)', [0, '1/4', '2/7', '1/3', 1]), (f'1/Sqrt[x]', [0, 1]), (f'Log[x]*Cos[x]', [0, 1]), (f'x^(-{a}/{a + 2})', [0, 1]), (f'Sqrt[Abs[x - 1/3]]', [0, '1/3', 1]), (f'Exp[-x]*x^{n}', [0, 2, 'Infinity']), (f'1/(1 + x^{n + 1})', [0, 1, 'Infinity']), (f'Exp[-x^2]*Cos[{a}*x]', ['-Infinity', 0, 'Infinity']), (f'x^{n + 20}', [0, 1]), (f'10^{r.choice([12, -12])}*Exp[x]', [0, 1]), (f'Abs[Sin[{a}*x]]', [0] + [f'{i}*Pi/{a}' for i in range(1, a + 1)]), (f'1/(Sqrt[x]*(1 + x))', [0, 1, 'Infinity']), (f'Sin[1/x]', [Q(1, 10), Q(3, 20), Q(1, 5), Q(3, 10), Q(1, 2), 1])])
    yield Case(f'NIntegrate[{f}, {{x, {pts[0]}, {pts[-1]}}}]', area(f, pts, None, digits=18), 'number', 'NIntegrate, nasty', rel=1e-9, timeout=60)

    words, f, lo, hi = r.choice([('integrate {} from {} to {}', f'x^{n} e^(-x)', 0, a), ('integral of {} from {} to {}', f'sin({a}x)^2', 0, 'pi'), ('area under {} between {} and {}', f'x^2 + {a}', 0, b), ('integral of {} dx from {} to {}', f'1/(x^2+{a})', 0, b), ('what is the integral of {} from {} to {}?', f'ln(x)', 1, a + 1), ('integral from {1} to {2} of {0}', f'x sqrt(x^2+{a})', 0, 2), ('area between {} and the x-axis from {} to {}', f'x^3 - {a}x', -2, 3)])
    q = {'x^': f'x^{n}*Exp[-x]' if 'e^' in f else f'x^2+{a}', 'si': f'Sin[{a}*x]^2', '1/': f'1/(x^2+{a})', 'ln': 'Log[x]', 'x ': f'x*Sqrt[x^2+{a}]'}[f[:2]] if ' - ' not in f else f'Abs[x^3-{a}*x]'
    pts = [lo, 'Pi' if hi == 'pi' else hi] if ' - ' not in f else [-2] + sorted([e for e in (f'-Sqrt[{a}]', '0', f'Sqrt[{a}]') if e == '0' or a < 4 or (e[0] == 'S' and a < 9)], key=lambda e: {'-': 0, '0': 1, 'S': 2}[e[0]]) + [3]
    yield Case(words.format(f, lo, hi), area(q, pts, None, digits=12), 'number', 'integral in words', page=True, timeout=60)

# ---------------------------------------------------------------- limits

def limits(r):
    a, b, c, n = r.randint(1, 7), r.randint(1, 7), r.randint(1, 7), r.randint(2, 5)
    def both(f, to_, tag, side=None, extra=(), **more):
        mx = {'Infinity': 'inf', '-Infinity': 'minf'}.get(str(to_), str(to_))
        sy = {'Infinity': 'oo', '-Infinity': '-oo'}.get(str(to_), f'Rational("{to_}")' if '/' in str(to_) else str(to_))
        d = f', Direction -> "From{"Above" if side == "+" else "Below"}"' if side else ''
        return Case(f'Limit[{f}, x -> {to_}{d}]', [maxima(f'limit({m(f)},x,{mx}{"," + {"+": "plus", "-": "minus"}[side] if side else ""})'), sympy(f'limit({s(f)},x,{sy}{"," + repr(side) if side else ""})'), *extra], 'number', tag, **more)
    u, v = r.choice([(f'Sin[{a}*x] - {a}*x', f'x^3'), (f'Exp[{a}*x] - 1 - {a}*x', f'x^2'), (f'Cos[{a}*x] - Cos[{b + 7}*x]', f'x*Sin[x]'), (f'Log[1 + {a}*x] - {a}*x', f'1 - Cos[x]'), (f'Tan[x] - Sin[x]', f'x^3'), (f'Sqrt[1 + {a}*x] - Sqrt[1 + {b + 7}*x]', f'Sin[x]'), (f'ArcSin[{a}*x] - ArcTan[{a}*x]', f'x^3'), (f'Exp[x^2] - Cos[x]', f'x^2'), (f'x*Cos[x] - Sin[x]', f'x^2*Tan[x]'), (f'(1 + x)^(1/{n}) - 1 - x/{n}', f'x^2'), (f'Sinh[{a}*x] - Sin[{a}*x]', f'x^3'), (f'Exp[x] - Exp[Sin[x]]', f'x^3'), (f'Sin[Tan[x]] - Tan[Sin[x]]', f'x^7')])
    yield both(f'({u})/({v})', '0', 'limit 0/0', extra=[gp(f'(X=x+O(x^20);polcoef({at_series(u, 20)[1]}/{at_series(v, 20)[1]},0,x))')])
    f = r.choice([f'({a}*x^{n} + {b}*x)/({c}*x^{n} - 1)', f'Sqrt[x^2 + {a}*x] - x', f'x*(Sqrt[x^2 + {a}] - x)', f'({a}*x^2 + 1)/({b}*x + {c})', f'(x + {a})/(x^2 + {b})', f'Sqrt[{a * a}*x^2 + {b}*x] - {a}*x', f'(x^3 + {a}*x^2)^(1/3) - x', f'({a}^x + {b}^x)^(1/x)', f'x*ArcTan[{a}/x]', f'Log[x]^{n}/x^(1/{c})', f'x^{n}*Exp[-x/{a}]', f'x*(Log[x + {a}] - Log[x])', f'x*(Pi/2 - ArcTan[{a}*x])', f'Floor[{a}*x]/x', f'(3^x - 2^x)/(3^x + {a}*2^x)'])
    yield both(f, r.choice(['Infinity', 'Infinity', '-Infinity'] if not any(k in f for k in ('Log', '^x', 'Exp', '(1/3)', 'Floor')) else ['Infinity']), 'limit at infinity')
    f, at = r.choice([(f'(1 + {a}/x)^({b}*x)', 'Infinity'), (f'((x + {a})/(x + {b}))^x', 'Infinity'), (f'(1 - {a}/x^2)^(x^2)', 'Infinity'), (f'(1 - {a}/x^2)^x', 'Infinity'), (f'x^(1/x)', 'Infinity'), (f'(Cos[x/{a}])^(1/x^2)', '0'), (f'(1 + Sin[{a}*x])^(1/x)', '0'), (f'(Exp[x] + {a}*x)^(1/x)', '0'), (f'(1 + 1/x)^(x^2)*Exp[-x]', 'Infinity'), (f'Log[x]^(1/x)', 'Infinity')])
    yield both(f, at, 'limit 1^oo')
    f, at, side = r.choice([(f'1/(x - {a})', f'{a}', '+'), (f'1/(x - {a})', f'{a}', '-'), (f'Abs[x - {a}]/(x - {a})', f'{a}', '-'), (f'x^{n}*Log[x]', '0', '+'), (f'x^x', '0', '+'), (f'Exp[-1/x]/x^{n}', '0', '+'), (f'Exp[1/x]', '0', '-'), (f'1/(1 + {a}^(1/x))', '0', '+'), (f'1/(1 + {a + 1}^(1/x))', '0', '-'), (f'Floor[x]', f'{a}', '-'), (f'Ceiling[{b}*x]', f'{a}', '+'), (f'Tan[x]*Cos[x/2]^2', f'1', '-'), (f'ArcTan[1/x]', '0', '-'), (f'Sqrt[x]*Sin[1/x]', '0', '+'), (f'Log[x]/x', '0', '+'), (f'(x^2 - {a * a})/Abs[x - {a}]', f'{a}', '-'), (f'Mod[x, 1]', f'{a}', '-')])
    yield both(f, at, 'limit from one side', side)
    f, at = r.choice([(f'Abs[x]/x', '0'), (f'Exp[1/x]', '0'), (f'Sin[{a}/x]', '0'), (f'1/(x - {a})', f'{a}'), (f'Sin[{a}*x]', 'Infinity'), (f'Floor[x]', f'{a}'), (f'x*Sin[x]', 'Infinity'), (f'ArcTan[1/(x - {a})]', f'{a}'), (f'Cos[x]^2', 'Infinity'), (f'Sign[x]*(x + {a})', '0'), (f'1/(1 + 2^(1/x))', '0'), (f'Mod[x, {a}]', 'Infinity'), (f'(-1)^Floor[x]', 'Infinity'), (f'Tan[x]', 'Infinity')])
    yield diverges(f'Limit[{f}, x -> {at}]', 'limit that does not exist', ())
    k = r.randint(0, 2)
    if k == 0:
        yield diverges(f'Limit[{r.choice([f"Exp[-{a}*I*x]", f"Exp[{a}*I*x] + {b}", f"{b} + Exp[-I*x]", f"Exp[I*x/{a + 1}]"])}, x -> Infinity]', 'limit of a wave in complex form', ())
    elif k == 1:
        f, truth = r.choice([(f'Exp[(-{a} + {b}*I)*x]', '0'), (f'Exp[-{a}*I*x]/x', '0'), (f'(1 + {a}*I/x)^x', f'Exp[{a}*I]'), (f'(x + {a}*I)/({b}*x - I)', f'1/{b}'), (f'(I/{a + 1})^x', '0'), (f'x*(Exp[{a}*I/x] - 1)', f'{a}*I')])
        yield Case(f'Limit[{f}, x -> Infinity]', constant(read(truth)), 'number', 'limit with the imaginary unit')
    else:
        yield diverges(f'Limit[{r.choice([f"Exp[-k*x]/x^{n}", f"Exp[-k*x]/x", f"x*Exp[-k*x]", f"Exp[-k*x]/(x + {b})"])}, x -> Infinity] /. k -> -{a}', 'limit with a letter outside its range', ('Infinity',))
    f = r.choice([f'Exp[x + Exp[-x]] - Exp[x]', f'Exp[x]*(Exp[1/x - Exp[-x]] - Exp[1/x])', f'Log[Log[x*Exp[x*Exp[x]] + 1]]/x', f'Log[Exp[x] + {a}]/x', f'x^{n}/Exp[Sqrt[x]]', f'Exp[Sqrt[Log[x]]]/x^(1/{a})', f'x - Log[Cosh[x]]', f'Log[x]^Log[x]/x^{n}', f'(Log[x + {a}] - Log[x])*x^(3/2)', f'Exp[Log[Log[x]]]/Log[x]', f'Log[x + Exp[x]]/Log[x^{n} + Exp[{a}*x]]', f'Exp[-x]*Exp[x + 1/x]', f'(x + Exp[x])^(1/x)', f'Sqrt[x + Sqrt[x]] - Sqrt[x]'])
    yield both(f, 'Infinity', 'limit of nested growth')
    f, truth = r.choice([(f'n!/n^n', '0'), (f'(n!)^(1/n)/n', 'Exp[-1]'), (f'{a}^n/n!', '0'), (f'n*Sin[{a}/n]', f'{a}'), (f'n^(1/n)', '1'), (f'(1 + {a}/n)^n', f'Exp[{a}]'), (f'Sqrt[n + {a}] - Sqrt[n]', '0'), (f'HarmonicNumber[n] - Log[n]', 'EulerGamma'), (f'Binomial[2*n, n]*Sqrt[n]/4^n', '1/Sqrt[Pi]'), (f'n!*Exp[n]/(n^n*Sqrt[n])', 'Sqrt[2*Pi]'), (f'Gamma[n + {a}]/(Gamma[n]*n^{a})', '1'), (f'(-1)^n/n', '0'), (f'(2^n + {a + 2}^n)^(1/n)', f'{a + 2}'), (f'Zeta[n]', '1'), (f'n*(Log[n + {a}] - Log[n])', f'{a}'), (f'Erf[n]*{a}', f'{a}')])
    yield Case(f'Limit[{f}, n -> Infinity]', constant(read(truth)), 'number', 'limit of a sequence')
    q, f, at = r.choice([(f'sin({a}x)/x', f'Sin[{a}*x]/x', '0'), (f'(x^2-{a * a})/(x-{a})', f'(x^2-{a * a})/(x-{a})', f'{a}'), (f'(1+{a}/x)^x', f'(1+{a}/x)^x', 'infinity'), (f'ln(x)/x', 'Log[x]/x', 'infinity'), (f'(e^({a}x)-1)/x', f'(Exp[{a}*x]-1)/x', '0'), (f'({a}x+1)/({b}x-2)', f'({a}*x+1)/({b}*x-2)', 'infinity')])
    w = r.choice(['limit of {} as x approaches {}', 'lim {} as x -> {}', 'limit {} as x goes to {}', 'what is the limit of {} as x tends to {}'])
    yield Case(w.format(q, at), [maxima(f'limit({m(f)},x,{at.replace("infinity", "inf")})'), sympy(f'limit({s(f)},x,{at.replace("infinity", "oo")})')], 'number', 'limit in words', page=True)

# ---------------------------------------------------------------- series

def series(r):
    a, b, n = r.randint(1, 5), r.randint(1, 5), r.randint(3, 8)
    f = r.choice([f'Exp[Sin[{a}*x]]', f'Log[1 + Sin[x]]', f'Tan[x]/(1 - {a}*x)', f'Sqrt[1 + {a}*x + x^2]', f'1/(1 - x - x^2)', f'Cos[x]^{a}', f'Exp[x]*Log[1 + {b}*x]', f'(1 + x)^(-{a}/{b + 1})', f'ArcTan[x]*Exp[-x]', f'1/Cosh[x]', f'ArcSin[{a}*x]', f'Log[Cos[x]]', f'(1 + x)^x', f'Exp[-x^2]/(1 + x)', f'Erf[x]', f'Sin[x]/x', f'x/(Exp[x] - 1)'])
    set_, e = at_series(f, 20) if f != 'Erf[x]' else ('', '(2/sqrt(Pi)*intformal(exp(-x^2+O(x^20))))')
    yield Case(f'Normal[Series[{f}, {{x, 0, {n}}}]]', [gp(f'({set_}truncate({e}+O(x^{n + 1})))'), sympy(f'series({s(f)},x,0,{n + 1}).removeO()')], 'function', 'series at 0', timeout=60)
    f, at, k = r.choice([(f'Log[x]', f'{a}', n), (f'Sqrt[x]', f'{a * a}', n), (f'1/x^2', f'{a}', n), (f'Sin[x]', 'Pi/2', n), (f'Exp[{b}*x]', f'{a}', 4), (f'x^{b}', f'{a}', 6), (f'Gamma[x]', '1', 2), (f'ArcTan[x]', '1', 4), (f'1/(1 + x^2)', f'{a}', 4), (f'Tan[x]', 'Pi/4', 4)])
    yield Case(f'Normal[Series[{f}, {{x, {at}, {k}}}]]', sympy(f'[mp.polyval(C[::-1], e - A) for e in P]', setup=f'mp.mp.dps = 60\nA = mp.mpf(str(N({s(at)}, 70)))\nC = mp.taylor(lambdify([x], {s(f)}, "mpmath"), A, {k})\nP = [mp.mpf(1)/2, mp.mpf(2), mp.mpf(3)]', digits=15), 'function', 'series elsewhere', points=['1/2', '2', '3'])
    f = r.choice([f'1/Sin[{a}*x]', f'Exp[x]/x^{b}', f'1/(Exp[{a}*x] - 1)', f'Cos[x]/Sin[x]^2', f'1/(x^2*(1 + {a}*x))', f'1/(1 - Cos[x])', f'1/(Exp[x] - 1 - x)', f'Gamma[x]', f'1/(x - Sin[x])', f'1/Log[1 + x]'])
    k = r.randint(1, 3)
    if f == 'Gamma[x]':
        ours = sympy(f'[sum(c*e**(i-1) for i, c in enumerate(mp.taylor(lambda u: mp.gamma(1+u), 0, {k + 1}))) for e in (mp.mpf(1)/2, mp.mpf(1), mp.mpf(2))]', setup='mp.mp.dps = 60', digits=20)
        yield Case(f'Normal[Series[{f}, {{x, 0, {k}}}]]', ours, 'function', 'series with a pole', points=['1/2', '1', '2'])
    else:
        set_, e = at_series(f, 25)
        yield Case(f'Normal[Series[{f}, {{x, 0, {k}}}]]', [gp(f'({set_}S={e}+O(x^{k + 1});v=valuation(S,x);truncate(S*x^(-v))*x^v)'), sympy(f'series({s(f)},x,0,{k + 1}).removeO()')], 'function', 'series with a pole', timeout=60)
    N_ = r.randint(10, 60)
    f = r.choice([f'1/(1 - x - x^2)', f'1/(1 - {a}*x)^{b}', f'Exp[{a}*x]', f'1/((1 - x)*(1 - x^2)*(1 - x^5))', f'Sqrt[1 - 4*x]', f'Log[1/(1 - x)]', f'(1 + x)^{N_ + 3}', f'x/(Exp[x] - 1)', f'Tan[x]'])
    N_ = min(N_, 25) if 'Exp[x] -' in f or 'Tan' in f else N_
    set_, e = at_series(f, N_ + 5)
    yield Case(f'SeriesCoefficient[{f}, {{x, 0, {N_}}}]', gp(f'({set_}polcoef({e},{N_},x))'), 'number', 'one coefficient', timeout=60)
    # Every term below the order of the remainder O[x^(k + 1)] is expected, also those with a broken exponent.
    f, k, terms = r.choice([(f'Sqrt[x]*Exp[x]', 3, 'x^(1/2)*(1 + x + x^2/2 + x^3/6)'), (f'Sin[Sqrt[x]]', 2, 'x^(1/2) - x^(3/2)/6 + x^(5/2)/120'), (f'Log[x + x^2]', 2, 'Log[x] + x - x^2/2'), (f'x^x', 2, '1 + x*Log[x] + x^2*Log[x]^2/2'), (f'Sqrt[x + x^2]', 2, 'x^(1/2)*(1 + x/2 - x^2/8)'), (f'ArcCos[1 - x]', 2, 'Sqrt[2]*x^(1/2) + Sqrt[2]*x^(3/2)/12 + 3*Sqrt[2]*x^(5/2)/160'), (f'Log[Sin[x]]', 4, 'Log[x] - x^2/6 - x^4/180'), (f'x^(1/3)/(1 - x)', 2, 'x^(1/3) + x^(4/3) + x^(7/3)')])
    yield Case(f'Normal[Series[{f}, {{x, 0, {k}}}]]', constant(read(terms)), 'function', 'series with roots and logarithms', vars={'x': (0, 1)})
    f, k, terms = r.choice([(f'1/(x + {a})', 3, f'1/x - {a}/x^2 + {a * a}/x^3'), (f'Sqrt[x^2 + {a}]', 3, f'x + {a}/(2*x) - {a * a}/(8*x^3)'), (f'Exp[1/x]', 4, '1 + 1/x + 1/(2*x^2) + 1/(6*x^3) + 1/(24*x^4)'), (f'ArcTan[x]', 3, 'Pi/2 - 1/x + 1/(3*x^3)'), (f'x^2/(x - {a})', 2, f'x + {a} + {a ** 2}/x + {a ** 3}/x^2'), (f'Log[x + {a}]', 2, f'Log[x] + {a}/x - {a * a}/(2*x^2)'), (f'Coth[x]', 2, '1')])
    yield Case(f'Normal[Series[{f}, {{x, Infinity, {k}}}]]', constant(read(terms)), 'function', 'series at infinity', vars={'x': (1, 9)}, abs=0)
    q, f, n = r.choice([(f'e^({a}x)', f'Exp[{a}*x]', 4), ('cos x', 'Cos[x]', 6), (f'ln(1+{a}x)', f'Log[1+{a}*x]', 3), ('1/(1-x)', '1/(1-x)', 5), ('tan x', 'Tan[x]', 5)])
    yield Case(r.choice(['taylor series of {} at x = 0 up to order {}', 'maclaurin series of {} to order {}', 'taylor polynomial of {} of degree {} at 0']).format(q, n), sympy(f'series({s(f)},x,0,{n + 1}).removeO()'), 'function', 'series in words', page=True)

# ---------------------------------------------------------------- sums and products

def sums(r):
    a, b, c, n = r.randint(1, 6), r.randint(1, 6), r.randint(2, 7), r.randint(1, 4)
    f = r.choice([f'k^{n}*{c}^k', f'(k + {a})^{n}', f'1/(k*(k + {a}))', f'k*k!', f'k^{n}*(-1)^k', f'Binomial[k, {n}]', f'1/((2*k - 1)*(2*k + 1))', f'({a}*k + {b})/{c}^k', f'1/(k*(k + 1)*(k + 2))', f'k/(k + 1)!', f'Sin[k]', f'Cos[2*k]', f'k*Binomial[{c + 3}, k]', f'(k^2 + k + 1)/(k^2 + k)', f'Log[1 + 1/k]', f'k^2*2^k*(-1)^k', f'1/k', f'1/k^2', f'Fibonacci[k]', f'Floor[k/2]'])
    gf = to(f.replace('Fibonacci[k]', 'FIB'), 'gp').replace('FIB', 'fibonacci(k)')
    w = [1, 2, 3, 5, 8, 13]
    yield Case(f'Sum[{f}, {{k, 1, n}}]', gp(f'(W={w};vector(#W,i,sum(k=1,W[i],{gf})))'), 'function', 'sum to n', points=[{'n': e} for e in w], vars={'n': (1, 9)})
    f = r.choice([f'Binomial[n, k]*{a}^k', f'Binomial[n, k]^2', f'k*Binomial[n, k]', f'(-1)^k*Binomial[n, k]', f'Binomial[n, k]/(k + 1)', f'k^2*Binomial[n, k]', f'(-1)^k*Binomial[n, k]/(k + {a})', f'Binomial[n, k]*Binomial[{c}, k]', f'(n - k)*{c}^k', f'(n + k)^{n}', f'Binomial[n + k, k]', f'(-1)^k*Binomial[2*n, k]', f'k*(n - k)'])
    w = [0, 1, 2, 3, 6, 9] if '2*n' not in f else [1, 2, 3, 6, 9]  # there Quod says n >= 1
    yield Case(f'Sum[{f}, {{k, 0, n}}]', gp(f'(W={w};vector(#W,i,(n->sum(k=0,n,{g(f)}))(W[i])))'), 'function', 'sum with binomials', prepare=delta, points=[{'n': e} for e in w], vars={'n': (1, 9)})
    lo, hi = r.randint(-5, 6), r.randint(7, 60)
    f = r.choice([f'k^{n + 2}', f'1/(k^2 + {a})', f'(-1)^k*k^2', f'{c}^k', f'Mod[k^2, {c}]', f'Abs[k - 3]', f'Floor[k/{c}]', f'GCD[k, {c * 6}]', f'Binomial[60, Abs[k]]', f'1/(k + 7)'])
    yield Case(f'Sum[{f}, {{k, {lo}, {hi}}}]', gp(f'sum(k={lo},{hi},{g(f)})'), 'number', 'sum of numbers', exact=True)
    step = r.choice([2, 3, -1])
    yield Case(f'Sum[{f}, {{k, {lo}, {hi}, {step}}}]', gp(f'(S=0;forstep(k={lo},{hi},{step},S+={g(f)});S)'), 'number', 'sum with a step', exact=True)
    f, how = r.choice([(f'1/k^{n + 1}', 'sumnum'), (f'1/(k*(k + {a}))', 'sumnum'), (f'1/(k^2 + {a * a})', 'sumnum'), (f'1/(k^2 + {a})', 'sumnum'), (f'k^{n}/{c}^k', 'suminf'), (f'1/(k*{c}^k)', 'suminf'), (f'{a}^k/k!', 'suminf'), (f'k^{n}/k!', 'suminf'), (f'(-1)^k/k^{n}', 'sumalt'), (f'(-1)^k/(2*k + 1)', 'sumalt'), (f'(-1)^k/(k + {a})', 'sumalt'), (f'1/(k^2*(k + 1)^2)', 'sumnum'), (f'1/((3*k - 1)*(3*k + 2))', 'sumnum'), (f'1/(k^4 + {a})', 'sumnum'), (f'1/(2*k - 1)^2', 'sumnum'), (f'1/Binomial[2*k, k]', 'suminf'), (f'k!^2/(2*k)!', 'suminf'), (f'1/((2*k)!)', 'suminf'), (f'Log[1 + 1/(k*(k + 2))]', 'sumnum'), (f'(-1)^k*Log[k]/k', 'sumalt'), (f'1/(k^3 + {a}*k)', 'sumnum'), (f'(k + 1)/(k^2*(k + 2)^2)', 'sumnum'), (f'(-1)^k/(k^2 + {a})', 'sumalt'), (f'Sin[k]/{c}^k', 'suminf'), (f'1/(4*k^2 - 1)', 'sumnum'), (f'HarmonicNumber[k]/k^2', None), (f'HarmonicNumber[k]/2^k', None)])
    if how:
        yield Case(f'Sum[{f}, {{k, 1, Infinity}}]', [gp(f'{how}(k=1,{g(f)})', digits=25, timeout=40)], 'number', 'infinite sum', timeout=60)
    else:
        yield Case(f'Sum[{f}, {{k, 1, Infinity}}]', constant(read('2*Zeta[3]' if 'k^2' in f else '2*Log[2]')), 'number', 'infinite sum', timeout=60)
    f = r.choice([f'x^k', f'k^{n}*x^k', f'x^k/k!', f'x^k/(k + {a})', f'x^(2*k)/(2*k)!', f'(-1)^k*x^(2*k + 1)/(2*k + 1)', f'Binomial[k + {n}, k]*x^k', f'Binomial[2*k, k]*(x/4)^k', f'k*x^k/(k + 1)', f'x^k/({c}^k)', f'(-1)^k*x^k/(k!)^2', f'x^k*Cos[k]', f'x^k/((k + 1)*(k + 2))'])
    yield Case(f'Sum[{f}, {{k, 0, Infinity}}]', gp(f'(W=[1/3,1/2,-2/5];vector(#W,i,(x->suminf(k=0,{g(f)}))(W[i])))', digits=35), 'function', 'power series summed', points=['1/3', '1/2', '-2/5'], timeout=60)
    f, truth = r.choice([(f'1/(k + {a})', ['Infinity']), (f'(-1)^k', []), (f'k^{n}', ['Infinity']), (f'{c}^k/k^{n}', ['Infinity']), (f'1/Sqrt[k]', ['Infinity']), (f'(-1)^k*k', []), (f'k!/{c}^k', ['Infinity']), (f'Sin[k]', []), (f'1/(k*Log[k + 1])', ['Infinity']), (f'(k + 1)/(k + 2)', ['Infinity']), (f'Log[1 + 1/k]', ['Infinity']), (f'(-1)^k*(k + 1)/k', []), (f'Sin[1/k]', ['Infinity']), (f'(1 + 1/k)^k', ['Infinity'])])
    yield diverges(f'Sum[{f}, {{k, 1, Infinity}}]', 'divergent sum', truth)
    f, how = r.choice([(f'1/k^{n + 1}', 'sumnum'), (f'(-1)^k/Sqrt[k]', 'sumalt'), (f'(-1)^k/k', 'sumalt'), (f'1/(k^{2} + {a})', 'sumnum'), (f'Exp[-k/{a}]', 'suminf'), (f'1/(k^(3/2))', None), (f'k^3/2^k', 'suminf'), (f'Log[k]/k^2', None), (f'1/(k*(k + 1/2))', 'sumnum'), (f'Sin[k]/2^k', 'suminf'), (f'1/k!', 'suminf')])
    yield Case(f'NSum[{f}, {{k, 1, Infinity}}]', gp(f'{how}(k=1,{g(f)})', digits=20) if how else sympy('mp.zeta(1.5)' if 'Log' not in f else '-mp.zeta(2, derivative=1)', digits=30), 'number', 'NSum', timeout=60)
    f = r.choice([f'(k + {a})', f'k/(k + {a})', f'(1 - 1/(k + 1)^2)', f'{c}^k', f'(2*k - 1)', f'k^2', f'(1 + 1/k)', f'(k^2 + 1)', f'(2*k)/(2*k - 1)', f'({a}*k + {b})', f'(-k)'])
    w = [1, 2, 3, 5, 8]
    yield Case(f'Product[{f}, {{k, 1, n}}]', gp(f'(W={w};vector(#W,i,prod(k=1,W[i],{g(f)})))'), 'function', 'product to n', points=[{'n': e} for e in w], vars={'n': (1, 9)})
    f, truth = r.choice([(f'1 - 1/k^2', '1/2'), (f'1 + 1/k^2', 'Sinh[Pi]/(2*Pi)'), (f'1 - 1/k^3', None), (f'1 + 1/(k^2 - 1)', '2'), (f'1 - 1/2^k', None), (f'(k^3 - 1)/(k^3 + 1)', '2/3'), (f'1 - 1/(4*k^2)', 'Sin[Pi/2]/(Pi/2)/(3/4)'), (f'{c}^(1/2^k)', f'Sqrt[{c}]'), (f'Cos[{a}/2^k]', f'Sin[{a}]/({a})/Cos[{a}/2]'), (f'1 - 1/k', '0'), (f'1 - {c}/(k + {c - 1})^2', None)])
    how = [constant(read(truth), digits=30)] if truth else [sympy(f'mp.nprod(lambdify([k], {s(f)}, "mpmath"), [2, mp.inf])', setup='mp.mp.dps = 25', digits=12, timeout=40)]
    yield Case(f'Product[{f}, {{k, 2, Infinity}}]', how, 'number', 'infinite product', timeout=60)
    q, e = r.choice([(f'sum of k^{n} from k = 1 to {hi}', f'sum(k=1,{hi},k^{n})'), (f'sum of 1/k^2 from k=1 to infinity', 'zeta(2)'), (f'sum of the first {hi} natural numbers', f'{hi}*({hi}+1)/2'), (f'sum of 1/2^k for k from 0 to infinity', '2'), (f'sum of (2k-1) for k = 1 to {hi}', f'{hi}^2'), (f'product of (1+1/k) for k from 1 to {hi}', f'{hi}+1'), (f'{a} + {a * c} + {a * c * c} + ... 10 terms', f'{a}*({c}^10-1)/({c}-1)'), (f'sum of the squares of the first {hi} integers', f'sum(k=1,{hi},k^2)'), (f'sum of 1/(k(k+1)) from k=1 to infinity', '1')])
    yield Case(q, gp(e), 'number', 'sum in words', page=True)

# ---------------------------------------------------------------- differential equations

def solves(equation, order, conditions=(), names=('y',), var='x', at=('1/3', '4/5', '7/5')):
    """SymPy puts each of Quod's solutions into the equation: the remainder has to vanish at 40 digits, the conditions have to hold,
    and a general solution needs as many free constants as the order says."""
    def ask(v):
        sols = v if isinstance(v, list) else None
        if not sols:
            raise Unreadable('no solutions')
        tests, free = [], []
        for one in sols:
            rules = {}
            for rule in one if isinstance(one, list) else [one]:
                left = rule.args[0]
                name = left.head if isinstance(left, Call) else left.name
                e = subs(rule.args[1], {f'C[{i}]': f'c{i}' for i in range(1, 6)})
                rules[name] = to(e, 'sympy')
            if set(names) - set(rules):
                return constant(False)
            lines = [f'{n}S = sympify({rules[n]})' for n in names]
            tests.append(lines)
        setup = ['c1, c2, c3, c4, c5 = symbols("c1:6")', 'good = []', 'most = 0', f'free = {not order}', 'val = {c1: Rational(3,7), c2: Rational(5,4), c3: Rational(2,3), c4: Rational(1,5), c5: 1}']
        for lines in tests:
            setup += lines
            setup += ['FF = lambda e, w: abs(N(e.subs(val).subs(%s, w), 50, maxn=400))' % var]
            for eq in equation:
                left, right = eq
                setup += [f'L, H = sympify({left}), sympify({right})', f'good += [bool(FF(L - H, Rational(w)) < (1 + FF(L, Rational(w))) * Float("1e-35")) for w in {list(at)}]']
            for e, want in conditions:
                setup += [f'good.append(bool(abs(N(sympify({e}).subs(val) - ({want}), 50)) < 1e-35))']
            setup += [f'most = max(most, len(({" + ".join(f"sympify({n}S)" for n in names)}).free_symbols & set(val)) if {len(names)} == 1 else len(set().union(*[sympify(e).free_symbols for e in [{", ".join(n + "S" for n in names)}]]) & set(val)))']
            if order:  # the constants have to be independent: c1*exp(x) + c2*exp(x) is no general solution
                rows = [f'diff(sympify({names[0]}S),{var},{i})' for i in range(order)] if len(names) == 1 else [f'sympify({n}S)' for n in names]
                setup += [f'rows = [{", ".join(rows)}]', 'cs = sorted(set().union(*[e.free_symbols for e in rows]) & set(val), key=str)',
                          f'free = free or bool(len(cs) == len(rows) and abs(N(Matrix([[e.diff(c).subs(val).subs({var}, Rational("{at[0]}")) for c in cs] for e in rows]).det(), 30)) > Float("1e-25"))']
        return sympy(f'good + [most == {order}, bool(free)]', setup='\n'.join(setup), timeout=60)
    return ask

def equations(r):
    a, b, c, n = r.randint(1, 5), r.randint(1, 5), r.randint(1, 5), r.randint(1, 3)
    D = lambda k: f'diff(yS,x,{k})' if k else 'yS'  # noqa: E731
    Y = lambda k: 'y' + "'" * k + '[x]'  # noqa: E731
    # Constant coefficients, made from their roots: simple, repeated, complex, zero.
    kind = r.choice(['two', 'double', 'complex', 'zero', 'triple', 'four', 'mixed', 'big'])
    roots = {'two': [a, -b], 'double': [-a, -a], 'zero': [0, a], 'triple': [-1, -1, -1], 'mixed': [0, 0, a], 'big': [100, -100]}.get(kind)
    if roots is None:
        co = [a * a + b * b, -2 * a, 1] if kind == 'complex' else [b * b * b * b, 0, 2 * b * b, 0, 1]
    else:
        co = [1]
        for w in roots:
            co = [(co[i - 1] if i else 0) - w * (co[i] if i < len(co) else 0) for i in range(len(co) + 1)]
    k = len(co) - 1
    lhs = ' + '.join(f'({e})*{Y(i)}' for i, e in enumerate(co) if e)
    lsy = ' + '.join(f'({e})*{D(i)}' for i, e in enumerate(co) if e)
    yield Case(f'DSolve[{lhs} == 0, y[x], x]', solves([(lsy, '0')], k), 'holds', 'linear equation, no right side')
    f = r.choice([f'Exp[{a}*x]', f'Sin[{b}*x]', f'x^{n}', f'x*Exp[-{a}*x]', f'Cos[x] + x', f'1/Cos[x]', f'Exp[x]*Sin[x]', f'{c}', f'Tan[x]', f'Exp[-x]/x', f'Log[x]', f'Cosh[x]'])
    if k <= 3 and kind != 'big':
        yield Case(f'DSolve[{lhs} == {f}, y[x], x]', solves([(lsy, s(f))], k), 'holds', 'linear equation with a right side', timeout=60)
        st = r.randint(-3, 3), r.randint(-3, 3), r.randint(-3, 3)
        cond = ', '.join(f'y{chr(39) * i}[0] == {st[i]}' for i in range(k))
        ff = f if not any(q in f for q in ('/x', 'Log')) else 'x'
        yield Case(f'DSolve[{{{lhs} == {ff}, {cond}}}, y[x], x]', solves([(lsy, s(ff))], 0, [(f'({D(i)}).subs(x,0)', st[i]) for i in range(k)]), 'holds', 'starting values', timeout=60)
    eq, sy, k = r.choice([(f"y'[x] + {a}*y[x] == x^{n}", (f'{D(1)}+{a}*yS', f'x**{n}'), 1), (f"x*y'[x] + {a}*y[x] == x^2", (f'x*{D(1)}+{a}*yS', 'x**2'), 1), (f"y'[x] + y[x]/x == Sin[x]", (f'{D(1)}+yS/x', 'sin(x)'), 1), (f"y'[x] == Cos[x]*y[x] + Cos[x]", (D(1), 'cos(x)*yS+cos(x)'), 1), (f"y'[x] + 2*x*y[x] == {a}*x", (f'{D(1)}+2*x*yS', f'{a}*x'), 1), (f"(x^2 + 1)*y'[x] + x*y[x] == 1", (f'(x**2+1)*{D(1)}+x*yS', '1'), 1), (f"y'[x] - y[x]*Tan[x] == 1", (f'{D(1)}-yS*tan(x)', '1'), 1), (f"y'[x] == 2*x*y[x] + 1", (D(1), '2*x*yS+1'), 1)])
    yield Case(f'DSolve[{eq}, y[x], x]', solves([sy], 1), 'holds', 'first order, linear', timeout=60)
    eq, sy = r.choice([(f"y'[x] == {a}*x*y[x]^2", (D(1), f'{a}*x*yS**2')), (f"y'[x] == y[x]*(1 - y[x])", (D(1), 'yS*(1-yS)')), (f"y'[x] == Exp[-y[x]]*x", (D(1), 'exp(-yS)*x')), (f"y'[x] == (1 + y[x]^2)/{a}", (D(1), f'(1+yS**2)/{a}')), (f"y'[x] == x/y[x]", (D(1), 'x/yS')), (f"y'[x] + y[x] == y[x]^2", (f'{D(1)}+yS', 'yS**2')), (f"y'[x] == y[x]/x + (y[x]/x)^2", (D(1), 'yS/x+(yS/x)**2')), (f"y'[x] == Sqrt[y[x]]", (D(1), 'sqrt(yS)')), (f"y'[x] == (x + y[x])^2", (D(1), '(x+yS)**2')), (f"y'[x]^2 == {a * a}", (f'({D(1)})**2', f'{a * a}')), (f"y'[x] == {a}*y[x]*(1 - y[x]/{b + 5})", (D(1), f'{a}*yS*(1-yS/{b + 5})')), (f"y'[x] == x^2*y[x] + y[x]", (D(1), 'x**2*yS+yS')), (f"x*y'[x] == y[x]*Log[y[x]]", (f'x*{D(1)}', 'yS*log(yS)'))])
    yield Case(f'DSolve[{eq}, y[x], x]', solves([sy], 1), 'holds', 'first order, not linear', timeout=60)
    y0 = r.randint(1, 4)
    yield Case(f'DSolve[{{{eq}, y[1] == {y0}}}, y[x], x]', solves([sy], 0, [('yS.subs(x,1)', y0)], at=('9/10', '1', '11/10')), 'holds', 'first order, not linear, start', timeout=60)
    eq, sy, k = r.choice([(f"x^2*y''[x] + {a}*x*y'[x] + {b}*y[x] == 0", (f'x**2*{D(2)}+{a}*x*{D(1)}+{b}*yS', '0'), 2), (f"x^2*y''[x] - {a}*y[x] == 0", (f'x**2*{D(2)}-{a}*yS', '0'), 2), (f"y''[x] == {a}*y'[x]^2", (D(2), f'{a}*({D(1)})**2'), 2), (f"y''[x] + y'[x]/x == 0", (f'{D(2)}+{D(1)}/x', '0'), 2), (f"y''[x] - x*y[x] == 0", (f'{D(2)}-x*yS', '0'), 2), (f"x^2*y''[x] + x*y'[x] + (x^2 - {n * n})*y[x] == 0", (f'x**2*{D(2)}+x*{D(1)}+(x**2-{n * n})*yS', '0'), 2), (f"y''[x] == {a}*x", (D(2), f'{a}*x'), 2), (f"y'''[x] == Sin[x]", (D(3), 'sin(x)'), 3)])
    yield Case(f'DSolve[{eq}, y[x], x]', solves([sy], k), 'holds', 'second order, other', timeout=60)
    A = [[r.randint(-3, 3) for _ in range(2)] for _ in range(2)]
    u, v = r.randint(-3, 3), r.randint(-3, 3)
    eqs = f"x'[t] == {A[0][0]}*x[t] + {A[0][1]}*y[t], y'[t] == {A[1][0]}*x[t] + {A[1][1]}*y[t]"
    chk = [('diff(xS,t)', f'{A[0][0]}*xS+({A[0][1]})*yS'), ('diff(yS,t)', f'{A[1][0]}*xS+({A[1][1]})*yS')]
    if r.random() < .5:
        yield Case(f'DSolve[{{{eqs}}}, {{x[t], y[t]}}, t]', solves(chk, 2, names=('x', 'y'), var='t'), 'holds', 'system')
    else:
        yield Case(f'DSolve[{{{eqs}, x[0] == {u}, y[0] == {v}}}, {{x[t], y[t]}}, t]', solves(chk, 0, [('sympify(xS).subs(t,0)', u), ('sympify(yS).subs(t,0)', v)], names=('x', 'y'), var='t'), 'holds', 'system')
    f, py, y0, end = r.choice([(f"-{a}*y[x] + Sin[x]", f'-{a}*q+mp.sin(u)', 1, 2), (f"x - y[x]^2", 'u-q**2', 1, 2), (f"y[x]*(1 - y[x]/{a + 1})", f'q*(1-q/{a + 1})', Q(1, 2), 4), (f"Cos[x*y[x]]", 'mp.cos(u*q)', 1, 2), (f"-50*(y[x] - Cos[x])", '-50*(q-mp.cos(u))', 0, 1), (f"Exp[-x]*y[x]", 'mp.exp(-u)*q', 1, 3), (f"y[x]", 'q', 1, 10), (f"1 + y[x]^2", '1+q**2', 0, 1)])
    yield Case(f"NDSolveValue[{{y'[x] == {f}, y[0] == {y0}}}, y[{end}], {{x, 0, {end}}}]", sympy('F(mp.mpf(%d))[0]' % end, setup=f'mp.mp.dps = 25\nF = mp.odefun(lambda u, qq: [(lambda q: {py})(qq[0])], 0, [mp.mpf({Q(y0).numerator})/{Q(y0).denominator}])', digits=15, timeout=60), 'number', 'NDSolve', rel=1e-7, timeout=60)
    f, py = r.choice([(f"-Sin[y[x]]", '-mp.sin(q)'), (f"-{a}*y[x] - y'[x]/5", f'-{a}*q-w/5'), (f"(1 - y[x]^2)*y'[x] - y[x]", '(1-q**2)*w-q'), (f"-y[x]^3 + Cos[x]", '-q**3+mp.cos(u)'), (f"x*y[x]", 'u*q')])
    yield Case(f"NDSolveValue[{{y''[x] == {f}, y[0] == 1, y'[0] == 0}}, y[3], {{x, 0, 3}}]", sympy('F(mp.mpf(3))[0]', setup=f'mp.mp.dps = 25\nF = mp.odefun(lambda u, qq: [qq[1], (lambda q, w: {py})(*qq)], 0, [mp.mpf(1), mp.mpf(0)])', digits=15, timeout=60), 'number', 'NDSolve, second order', rel=1e-7, abs=1e-8, timeout=60)
    eq, rec, init = r.choice([(f"a[n + 1] == {c}*a[n] + {b}", f'{c}*A[k]+{b}', [a]), (f"a[n + 2] == a[n + 1] + a[n]", 'A[k]+A[k-1]', [0, 1]), (f"a[n + 2] == {2 * a}*a[n + 1] - {a * a}*a[n]", f'{2 * a}*A[k]-{a * a}*A[k-1]', [1, b]), (f"a[n + 1] == a[n] + n", 'A[k]+(k-1)', [a]), (f"a[n + 1] == (n + 1)*a[n]", 'k*A[k]', [a]), (f"a[n + 2] == -a[n]", '-A[k-1]', [1, b]), (f"a[n + 2] == a[n + 1] + {a * (a + 1)}*a[n] + 1", f'A[k]+{a * (a + 1)}*A[k-1]+1', [0, 1]), (f"a[n + 1] == {c}*a[n] + {c}^n", f'{c}*A[k]+{c}^(k-1)', [1])])
    start = ', '.join(f'a[{i}] == {e}' for i, e in enumerate(init))
    yield Case(f'RSolve[{{{eq}, {start}}}, a[n], n]', gp(f'(A=vector(12);{";".join(f"A[{i + 1}]={e}" for i, e in enumerate(init))};for(k={len(init)},11,A[k+1]={rec});[A[1],A[2],A[3],A[6],A[11]])'), 'function', 'recurrence', prepare=only, points=[{'n': e} for e in (0, 1, 2, 5, 10)], vars={'n': (0, 9)})
    q, sy, k, cond = r.choice([(f"y' = {a}y", [(D(1), f'{a}*yS')], 1, []), (f"y'' + {a * a}y = 0", [(f'{D(2)}+{a * a}*yS', '0')], 2, []), (f"solve y' = {a}x y, y(0) = {b}", [(D(1), f'{a}*x*yS')], 0, [('yS.subs(x,0)', b)]), (f"y'' - {a + b}y' + {a * b}y = 0", [(f'{D(2)}-{a + b}*{D(1)}+{a * b}*yS', '0')], 2, []), (f"solve the differential equation dy/dx + y = x", [(f'{D(1)}+yS', 'x')], 1, []), (f"y'' + {2 * a}y' + {a * a}y = 0, y(0) = 1, y'(0) = {b}", [(f'{D(2)}+{2 * a}*{D(1)}+{a * a}*yS', '0')], 0, [('yS.subs(x,0)', 1), ('diff(yS,x).subs(x,0)', b)])])
    yield Case(q, solves(sy, k, cond), 'holds', 'differential equation in words', page=True)

# ---------------------------------------------------------------- special functions

def flint(call, *args):
    """A call of python-flint; the arguments are rational or (real, imaginary), exact in the balls."""
    def one(v):
        re, im = v if isinstance(v, tuple) else (v, 0)
        re, im = Q(re), Q(im)
        return f'acb(q({re.numerator},{re.denominator}),q({im.numerator},{im.denominator}))'
    return python(call.format(*map(one, args)), setup='acb = flint.acb\nq = flint.fmpq', digits=60)

def mpm(call, *args):
    def one(v):
        re, im = v if isinstance(v, tuple) else (v, 0)
        re, im = Q(re), Q(im)
        x_ = f'(mp.mpf({re.numerator})/{re.denominator})'
        return f'mp.mpc({x_},mp.mpf({im.numerator})/{im.denominator})' if im else x_
    return sympy(call.format(*map(one, args)), digits=55, timeout=30)

def pari(call, *args):
    def one(v):
        re, im = v if isinstance(v, tuple) else (v, 0)
        return f'({Q(re)}+({Q(im)})*I)' if im else f'({Q(re)})'
    return gp(call.format(*map(one, args)), timeout=30)

def text_of(v):
    re, im = v if isinstance(v, tuple) else (v, 0)
    return f'{Q(re)} + ({Q(im)})*I' if im else str(Q(re))

def points_of(r, how):
    """A point of a region: small, ordinary, large, negative, complex."""
    k = r.choice(how)
    if k == 'small':
        return Q(r.choice([1, -1]) * r.randint(1, 9), 10 ** r.choice([3, 8, 20]))
    if k == 'tiny+':
        return Q(r.randint(1, 9), 10 ** r.choice([3, 8, 20]))
    if k == 'mid':
        return Q(r.randint(1, 90), r.randint(2, 11))
    if k == 'neg':
        return -Q(r.randint(1, 60) * 7 + 1, 7)
    if k == 'big':
        return Q(r.randint(30, 400))
    if k == 'huge':
        return Q(r.randint(1, 9) * 10 ** r.choice([4, 6]))
    if k == 'unit':
        return Q(r.randint(1, 30), 31)
    if k == '-unit':
        return -Q(r.randint(1, 30), 31)
    if k == 'cut':
        return 1 + Q(r.randint(1, 40), 7)
    if k == '-cut':
        return -1 - Q(r.randint(1, 40), 7)
    if k == 'near1':
        return 1 + Q(r.choice([-1, 1]), 10 ** r.choice([3, 9]))
    if k == 'int':
        return Q(r.randint(0, 12))
    if k == 'complex':
        return Q(r.randint(-30, 30), r.randint(2, 7)), Q(r.choice([-1, 1]) * r.randint(1, 30), r.randint(2, 7))

# name, mpmath, flint, PARI, regions
ONE = [
    ('Gamma', 'mp.gamma({0})', '{0}.gamma()', 'gamma({0})', 'tiny+ mid neg big huge complex'),
    ('LogGamma', 'mp.loggamma({0})', '{0}.lgamma()', None, 'tiny+ mid neg big huge complex'),
    ('PolyGamma', 'mp.psi(0,{0})', '{0}.digamma()', 'psi({0})', 'tiny+ mid neg big complex'),
    ('Factorial', 'mp.factorial({0})', '({0}+1).gamma()', 'gamma(1+{0})', 'mid neg big'),
    ('HarmonicNumber', 'mp.harmonic({0})', '({0}+1).digamma()+acb.pi()*0+(-(acb(1).digamma()))', 'psi(1+{0})+Euler', 'mid neg big'),
    ('Erf', 'mp.erf({0})', '{0}.erf()', None, 'small mid neg complex'),
    ('Erfc', 'mp.erfc({0})', '{0}.erfc()', 'erfc({0})', 'small mid neg big complex'),
    ('Erfi', 'mp.erfi({0})', '{0}.erfi()', None, 'small mid neg complex'),
    ('InverseErf', 'mp.erfinv({0})', None, None, 'unit -unit small'),
    ('DawsonF', 'mp.sqrt(mp.pi)/2*mp.exp(-{0}**2)*mp.erfi({0})', '({0}*{0}*(-1)).exp()*{0}.erfi()*acb.pi().sqrt()/2', None, 'small mid neg'),
    ('ExpIntegralEi', 'mp.ei({0})', '{0}.ei()', None, 'tiny+ mid neg big complex'),
    ('SinIntegral', 'mp.si({0})', '{0}.si()', None, 'small mid neg big huge complex'),
    ('CosIntegral', 'mp.ci({0})', '{0}.ci()', None, 'tiny+ mid neg big complex'),
    ('SinhIntegral', 'mp.shi({0})', '{0}.shi()', None, 'small mid neg'),
    ('CoshIntegral', 'mp.chi({0})', '{0}.chi()', None, 'tiny+ mid neg'),
    ('LogIntegral', 'mp.li({0})', '{0}.li()', None, 'tiny+ mid near1 big huge complex'),
    ('FresnelS', 'mp.fresnels({0})', '{0}.fresnel_s()', None, 'small mid neg big complex'),
    ('FresnelC', 'mp.fresnelc({0})', '{0}.fresnel_c()', None, 'small mid neg big complex'),
    ('AiryAi', 'mp.airyai({0})', '{0}.airy_ai()', 'airy({0})[1]', 'small mid neg big complex'),
    ('AiryBi', 'mp.airybi({0})', '{0}.airy_bi()', 'airy({0})[2]', 'small mid neg complex'),
    ('AiryAiPrime', 'mp.airyai({0},derivative=1)', '{0}.airy_ai(derivative=1)', None, 'small mid neg'),
    ('AiryBiPrime', 'mp.airybi({0},derivative=1)', '{0}.airy_bi(derivative=1)', None, 'small mid neg'),
    ('Zeta', 'mp.zeta({0})', '{0}.zeta()', 'zeta({0})', 'mid neg big near1 complex unit'),
    ('DirichletEta', 'mp.altzeta({0})', '{0}.dirichlet_eta()', None, 'mid neg unit'),
    ('ProductLog', 'mp.lambertw({0})', '{0}.lambertw()', None, 'small mid neg big huge complex'),
    ('EllipticK', 'mp.ellipk({0})', '{0}.elliptic_k()', None, 'unit -cut -unit cut near1 complex small'),
    ('EllipticE', 'mp.ellipe({0})', '{0}.elliptic_e()', None, 'unit -cut -unit cut near1 complex small'),
]
TWO = [
    ('BesselJ', 'mp.besselj({0},{1})', '{1}.bessel_j({0})', 'besselj({0},{1})', 'int mid', 'small mid big complex huge'),
    ('BesselY', 'mp.bessely({0},{1})', '{1}.bessel_y({0})', 'bessely({0},{1})', 'int mid', 'tiny+ mid big complex'),
    ('BesselI', 'mp.besseli({0},{1})', '{1}.bessel_i({0})', 'besseli({0},{1})', 'int mid', 'small mid big complex'),
    ('BesselK', 'mp.besselk({0},{1})', '{1}.bessel_k({0})', 'besselk({0},{1})', 'int mid', 'tiny+ mid big complex'),
    ('PolyLog', 'mp.polylog({0},{1})', '{1}.polylog({0})', None, 'int', 'small unit -unit -cut cut'),
    ('PolyGamma', 'mp.psi(int({0}),{1})', '{1}.polygamma({0})', None, 'int', 'mid neg big'),
    ('Gamma', 'mp.gammainc({0},{1})', '{1}.gamma_upper({0})', None, 'int mid neg', 'tiny+ mid big'),
    ('Zeta', 'mp.zeta({0},{1})', '{0}.zeta({1})', 'zetahurwitz({0},{1})', 'mid', 'mid unit'),
    ('ExpIntegralE', 'mp.expint({0},{1})', '{1}.expint({0})', None, 'int mid', 'tiny+ mid'),
    ('ProductLog', 'mp.lambertw({1},int({0}))', '{1}.lambertw(%d)', None, 'branch', 'small mid neg complex'),
    ('Beta', 'mp.beta({0},{1})', '{0}.gamma()*{1}.gamma()*({0}+{1}).rgamma()', None, 'mid', 'mid big'),
    ('Hypergeometric0F1', 'mp.hyp0f1({0},{1})', '{1}.hypgeom_0f1({0})', None, 'mid', 'mid neg small'),
    ('Binomial', 'mp.binomial({0},{1})', None, None, 'mid', 'mid'),
    ('Pochhammer', 'mp.rf({0},{1})', '({0}+{1}).gamma()*{0}.rgamma()', None, 'mid', 'mid'),
    ('ArithmeticGeometricMean', 'mp.agm({0},{1})', '{0}.agm({1})', 'agm({0},{1})', 'mid', 'mid'),
]
CUTS = [
    ('Log', 'neg', '{0}.log()', 'mp.log({0})'), ('Sqrt', 'neg', '{0}.sqrt()', 'mp.sqrt({0})'), ('ArcSin', 'cut -cut', None, None), ('ArcCos', 'cut -cut', None, None),
    ('ArcTanh', 'cut -cut', None, None), ('ArcCosh', '-cut unit -unit', None, 'mp.acosh({0})'), ('ArcSech', 'cut neg', None, None), ('ArcCoth', 'unit -unit', None, None), ('ArcSec', 'unit -unit', None, None), ('ArcCsc', 'unit -unit', None, None), ('ArcCsch', 'complex', None, None),
    ('ArcTan', 'complex imaginary', None, None), ('ArcSinh', 'complex imaginary', None, None), ('ArcCot', 'complex neg', None, None)]
# The definitions of the inverse functions by logarithms, which fix the values on the cuts.
BY_LOGS = {'ArcSin': '-1j*mp.log(1j*{0}+mp.sqrt(1-{0}**2))', 'ArcCos': 'mp.pi/2+1j*mp.log(1j*{0}+mp.sqrt(1-{0}**2))', 'ArcTan': '0.5j*(mp.log(1-1j*{0})-mp.log(1+1j*{0}))', 'ArcSinh': 'mp.log({0}+mp.sqrt(1+{0}**2))', 'ArcCosh': 'mp.log({0}+mp.sqrt({0}-1)*mp.sqrt({0}+1))', 'ArcTanh': '(mp.log(1+{0})-mp.log(1-{0}))/2',
           'ArcSech': 'mp.log(1/{0}+mp.sqrt(1/{0}-1)*mp.sqrt(1/{0}+1))', 'ArcCoth': '(mp.log(1+1/{0})-mp.log(1-1/{0}))/2', 'ArcSec': 'mp.pi/2+1j*mp.log(1j/{0}+mp.sqrt(1-1/{0}**2))', 'ArcCsc': '-1j*mp.log(1j/{0}+mp.sqrt(1-1/{0}**2))', 'ArcCsch': 'mp.log(1/{0}+mp.sqrt(1+1/{0}**2))', 'ArcCot': '0.5j*(mp.log(1-1j/{0})-mp.log(1+1j/{0}))'}

def decided(v):
    """N that gives the question back is no answer, even if the evaluation here would turn it into a number."""
    if isinstance(v, (Call, Sym)):
        raise Unreadable('N left ' + show(v)[:60] + ' without a number')
    return v

def special(r):
    D = r.choice([20, 30, 50])
    for _ in range(4):
        name, mpc_, fl, pa, where = r.choice(ONE)
        v = points_of(r, where.split())
        if name == 'ProductLog' and isinstance(v, Q) and v < 0 and r.random() < .5:
            v = Q(-3678794411714423, 10 ** 16) + Q(r.choice([-1, 1]), 10 ** r.choice([3, 9, 15]))
        if name in ('Gamma', 'Factorial', 'LogGamma') and v == Q(900 * 10 ** 4):
            v = Q(1000)
        yield Case(f'N[{name}[{text_of(v)}], {D}]', [mpm(mpc_, v)] + ([flint(fl, v)] if fl else []) + ([pari(pa, v)] if pa and abs(Q(v[0] if isinstance(v, tuple) else v)) < 1000 else []), 'digits', f'digits of {name}', prepare=decided, digits=D, timeout=40)
    for _ in range(3):
        name, mpc_, fl, pa, w1, w2 = r.choice(TWO)
        u = points_of(r, w1.split()) if w1 != 'branch' else Q(r.randint(-2, 2))
        v = points_of(r, w2.split())
        if name == 'ProductLog':
            fl = fl % int(u) if '%d' in fl else fl
        if name == 'Zeta':
            u += 1 if u > 0 else 0
        yield Case(f'N[{name}[{text_of(u)}, {text_of(v)}], {D}]', [mpm(mpc_, u, v)] + ([flint(fl, u, v)] if fl else []) + ([pari(pa, u, v)] if pa and abs(Q(v[0] if isinstance(v, tuple) else v)) < 300 else []), 'digits', f'digits of {name}', prepare=decided, digits=D, timeout=40)
    a, b, c, z = (points_of(r, ['mid']) / 3 for _ in range(4))
    z = points_of(r, ['unit', '-unit', '-cut', 'cut', 'small', 'near1'])
    yield Case(f'N[Hypergeometric2F1[{a}, {b}, {c}, {z}], {D}]', [mpm('mp.hyp2f1({0},{1},{2},{3})', a, b, c, z), flint('{3}.hypgeom_2f1({0},{1},{2})', a, b, c, z)], 'digits', 'digits of 2F1', digits=D, timeout=40)
    z = points_of(r, ['mid', 'neg', 'small', 'big'])
    yield Case(f'N[Hypergeometric1F1[{a}, {b}, {z}], {D}]', [mpm('mp.hyp1f1({0},{1},{2})', a, b, z), flint('{2}.hypgeom_1f1({0},{1})', a, b, z)], 'digits', 'digits of 1F1', digits=D, timeout=40)

    # On the cuts, and close to them.
    name, where, fl, mpc_ = r.choice(CUTS)
    k = r.choice(where.split())
    v = (Q(0), r.choice([-1, 1]) * (1 + Q(r.randint(1, 20), 7))) if k == 'imaginary' else points_of(r, [k])
    if isinstance(v, Q) and r.random() < .3:
        v = (v, Q(r.choice([-1, 1]), 10 ** r.choice([5, 15, 25])))
    yield Case(f'N[{name}[{text_of(v)}], {D}]', [mpm(BY_LOGS[name] if name in BY_LOGS else mpc_, v)] + ([flint(fl, v)] if fl else []), 'digits', 'on and near branch cuts', digits=D)
    u, v = r.choice([(-Q(r.randint(1, 9)), Q(r.randint(1, 9), r.randint(2, 7))), ((Q(r.randint(-5, 5)), Q(r.randint(1, 5))), (Q(r.randint(-3, 3)), Q(r.randint(-5, 5), 2))), (-Q(r.randint(1, 9), 7), -Q(r.randint(1, 9), 5))])
    yield Case(f'N[({text_of(u)})^({text_of(v)}), {D}]', [mpm('mp.power({0},{1})', u, v), flint('{0}.pow({1})', u, v), pari('{0}^{1}', u, v)], 'digits', 'complex powers', digits=D)

    # Elementary functions of extreme arguments, and sums that cancel.
    E = r.choice([10, 22, 50, 100])
    f = r.choice([f'Sin[10^{E}]', f'Cos[2^{3 * E}]', f'Tan[10^{E} + 1/3]', f'Exp[-{E * 10}]', f'Exp[10^5/{E}]', f'Log[1 + 10^-{E}]', f'1 - Cos[10^-{E}]', f'Exp[10^-{E}] - 1 - 10^-{E}', f'Sqrt[10^{E} + 1] - Sqrt[10^{E}]', f'ArcTan[10^{E}] - Pi/2', f'Sin[Pi + 10^-{E}]', f'Log[Log[10^{E}]]', f'(1 + 10^-{E})^(10^{E})', f'Exp[Pi*Sqrt[163]] - 262537412640768744', f'Sin[355] - (355 - 113*Pi)', f'ArcSin[1 - 10^-{E}]', f'Tanh[{E}] - 1', f'Cosh[{E * 3}] - Sinh[{E * 3}]', f'Sin[1/7]^2 + Cos[1/7]^2 - 1 + 10^-{E}', f'Log[2^{E} + 1] - {E}*Log[2]', f'ArcTan[1/5]*4 - ArcTan[1/239] - Pi/4 + 1/10^{E}', f'Gamma[1/2]^2 - Pi + 10^-{E}', f'10^{E}*(Exp[1/10^{E}] - 1)'])
    yield Case(f'N[{f}, {D}]', [sympy(f'mp.mpf(0)+(F())', setup=f'mp.mp.dps = 400\nF = lambda: {mp_text(f)}'), gp(f'(localprec(420);{g(f)})')], 'digits', 'extreme arguments and cancellation', digits=D)
    # Machine numbers.
    name, mpc_, fl, pa, where = r.choice([e for e in ONE if e[0] not in ('InverseErf',)])
    v = points_of(r, [k for k in where.split() if k in ('mid', 'neg', 'unit', '-cut', 'small', 'tiny+', 'big')])
    d = f'{float(v):.10g}'
    w = Q(d)
    if 'e' not in d:
        d = d if '.' in d else d + '.0'
        yield Case(f'{name}[{d}]', [mpm(mpc_, w)] + ([flint(fl, w)] if fl else []), 'number', 'machine numbers in special functions', rel=1e-11)
    # Constants.
    K, (name, sy, gpn, fl) = r.choice([40, 100, 200]), r.choice([('Pi', 'mp.pi', 'Pi', None), ('E', 'mp.e', 'exp(1)', None), ('EulerGamma', 'mp.euler', 'Euler', None), ('Catalan', 'mp.catalan', 'Catalan', None), ('GoldenRatio', 'mp.phi', '(1+sqrt(5))/2', None), ('Glaisher', 'mp.glaisher', 'exp(1/12-zeta\'(-1))', None), ('Khinchin', 'mp.khinchin', None, None), ('Zeta[3]', 'mp.zeta(3)', 'zeta(3)', None), ('Log[2]', 'mp.ln2', 'log(2)', None), ('Gamma[1/4]', 'mp.gamma(0.25)', 'gamma(1/4)', None), ('Exp[Pi]', 'mp.exp(mp.pi)', 'exp(Pi)', None), ('2^(1/12)', 'mp.mpf(2)**(mp.mpf(1)/12)', '2^(1/12)', None), ('Sqrt[2]', 'mp.sqrt(2)', 'sqrt(2)', None), ('Degree', 'mp.degree', 'Pi/180', None), ('ProductLog[1]', 'mp.lambertw(1)', 'lambertw(1)', None)])
    yield Case(f'N[{name}, {K}]', [sympy(f'+({sy})', setup='mp.mp.dps = 240', digits=230)] + ([gp(f'(localprec(250);{gpn})', digits=90 if K < 90 else 95)] if gpn and K < 90 and "'" not in gpn else []), 'digits', 'constants', prepare=decided, digits=K, timeout=40)
    # Values that have a closed form.
    n = r.randint(1, 12)
    f, e = r.choice([(f'Zeta[{2 * n}]', f'zeta({2 * n})'), (f'Zeta[{1 - 2 * n}]', f'zeta({1 - 2 * n})'), (f'Zeta[{-2 * n}]', '0'), (f'Gamma[{2 * n + 1}/2]', f'gamma({2 * n + 1}/2)'), (f'Gamma[{1 - 2 * n}/2]', f'gamma({1 - 2 * n}/2)'), (f'PolyGamma[1, 1/2]', 'Pi^2/2'), (f'PolyGamma[0, {n}]', f'psi({n})'), (f'PolyGamma[1, {n}]', f'psi\'({n})'), (f'PolyLog[2, 1/2]', 'polylog(2,1/2)'), (f'PolyLog[2, -1]', '-Pi^2/12'), (f'BesselJ[1/2, {n}]', f'besselj(1/2,{n})'), (f'BesselJ[3/2, {n}]', f'besselj(3/2,{n})'), (f'BesselK[1/2, {n}]', f'besselk(1/2,{n})'), (f'Factorial2[{n}]', f'if({n}%2,prod(k=1,({n}+1)/2,2*k-1),2^({n}/2)*({n}/2)!)'), (f'PolyGamma[0, 1/4]', 'psi(1/4)'), (f'Gamma[{n}, 1]', f'incgam({n},1)'), (f'HarmonicNumber[{n}, 2]', f'sum(k=1,{n},1/k^2)'), (f'ArcTan[{n}] + ArcTan[1/{n}]', 'Pi/2'), (f'BernoulliB[{2 * n}]', f'bernfrac({2 * n})'), (f'EulerE[{2 * n}]', f'eulerfrac({2 * n})'), (f'Beta[{n}, 5/2]', f'gamma({n})*gamma(5/2)/gamma({n}+5/2)'), (f'Sin[{n}*Pi/12]', f'sin({n}*Pi/12)'), (f'Tan[{n}*Pi/8 + Pi/16]', f'tan({n}*Pi/8+Pi/16)'), (f'Cos[{n}*Pi/5]', f'cos({n}*Pi/5)'), (f'ProductLog[{n}*Exp[{n}]]', f'{n}'), (f'EllipticK[1/2]', 'gamma(1/4)^2/(4*sqrt(Pi))'), (f'Erf[0] + Erfc[0]', '1'), (f'Zeta[2, {n}]', f'zetahurwitz(2,{n})'), (f'DirichletEta[{n}]', f'if({n}==1,log(2),(1-2^(1-{n}))*zeta({n}))')])
    yield Case(f, gp(e), 'number', 'special values', exact=True, abs=0)
    n, x_ = r.randint(0, 30), Q(r.randint(-12, 12), 7)
    name, e = r.choice([('LegendreP', f'subst(pollegendre({n}),x,{x_})'), ('ChebyshevT', f'subst(polchebyshev({n},1),x,{x_})'), ('ChebyshevU', f'subst(polchebyshev({n},2),x,{x_})'), ('HermiteH', f'subst(polhermite({n}),x,{x_})'), ('LaguerreL', f'subst(pollaguerre({n}),x,{x_})')])
    yield Case(f'{name}[{n}, {x_}]', gp(e), 'number', 'orthogonal polynomials', exact=True)

def mp_text(f):
    """A formula without letters as mpmath calls, every number in it an mpf."""
    import re
    return re.sub(r'(?<![\w.])(\d+)(?![\w.])', r'mp.mpf(\1)', re.sub(r'\b(sin|cos|tan|exp|log|sqrt|atan|asin|tanh|cosh|sinh|pi|gamma)\b', r'mp.\1', s(f))) if 'Gamma' not in f else f'mp.gamma(0.5)**2-mp.pi+mp.mpf(10)**(-{f.split("-")[-1]})'

# ---------------------------------------------------------------- transforms

def transforms(r):
    a, b, c, n = r.randint(1, 5), r.randint(1, 5), r.randint(1, 5), r.randint(1, 4)
    f, low = r.choice([(f't^{n}*Exp[-{a}*t]', 0), (f'Sin[{a}*t]', 0), (f'Cos[{a}*t]*Exp[{b}*t]', b), (f't*Sin[{b}*t]', 0), (f't^({2 * n - 1}/2)', 0), (f'1/Sqrt[t]', 0), (f'Sinh[{a}*t]', a), (f'{a} + {b}*t^{n}', 0), (f'Sin[{a}*t]^2', 0), (f'Exp[-t^2]', 0), (f'Sin[{a}*t]/t', 0), (f'UnitStep[t - {a}]', 0), (f'(Exp[-{a}*t] - Exp[-{a + b}*t])/t', 0), (f'Log[t]', 0), (f't^2*Cos[t]', 0), (f'Erf[t]', 0), (f'BesselJ[0, {a}*t]', 0), (f'UnitStep[t - {b}]*(t - {b})^2', 0), (f'Exp[{a}*(t - 1)]', a)])
    pts = [low + 1, low + 2, Q(2 * low + 5, 2) + 1]
    body = s(f).replace('UnitStep', 'Heaviside') if 'UnitStep' not in f else (f'Heaviside(t-{a})' if '^2' not in f else f'Heaviside(t-{b})*(t-{b})**2')
    brk = '0, 1, ' + ', '.join(map(str, range(2, 40, 2))) if 'UnitStep' not in f else f'0, {a if "^2" not in f else b}, {(a if "^2" not in f else b) + 3}'
    yield Case(f'LaplaceTransform[{f}, t, s]', sympy(f'[mp.quad(lambda u: F(u)*mp.exp(-w*u), [{brk}, mp.inf]) for w in P]', setup=f'mp.mp.dps = 30\nF = lambdify([t], {body}, "mpmath")\nP = [mp.mpf(Fraction(w).numerator)/Fraction(w).denominator for w in {[str(w) for w in pts]}]', digits=12, timeout=40), 'function', 'Laplace transform', points=[{'s': w} for w in pts], vars={'s': (1, 5)})
    f = r.choice([f'1/(s + {a})^{n}', f'(s + {a})/(s^2 + {b})', f'1/(s*(s + {a})*(s + {a + b}))', f's/(s^2 + {a})^2', f'({a}*s + {b})/(s^2 + {2 * c}*s + {c * c + n})', f'1/(s^4 - 1)', f'1/(s^2*(s^2 + {a}))', f's^2/(s^3 + {a})', f'(s^2 + {b})/((s + 1)^2*(s + {a + 1}))', f'1/(s^3 + s^2 + s + {a})', f'1/(s^2 - {a})'])
    yield Case(f'InverseLaplaceTransform[{f}, s, t]', [maxima(f'ilt({m(f)},s,t)'), sympy('[mp.invertlaplace(F, w, method="talbot", degree=60) for w in (mp.mpf(1)/2, mp.mpf(1), mp.mpf(2))]', setup=f'mp.mp.dps = 40\nF = lambda s: {s(f)}', digits=12)], 'function', 'inverse Laplace transform', points=[{'t': w} for w in ('1/2', '1', '2')], vars={'t': (0, 3)})
    f, e = r.choice([(f'Exp[-{a}*s]/s', f'if({{t}}>{a},1,0)'), (f'Exp[-{a}*s]/s^2', f'if({{t}}>{a},{{t}}-{a},0)'), (f'1/Sqrt[s]', '1/sqrt(Pi*{t})'), (f'1/s^(3/2)', '2*sqrt({t}/Pi)'), (f'Log[1 + {a}/s]', f'(1-exp(-{a}*{{t}}))/{{t}}'), (f'ArcTan[{a}/s]', f'sin({a}*{{t}})/{{t}}'), (f'1/Sqrt[s^2 + {a * a}]', f'besselj(0,{a}*{{t}})'), (f'Exp[-Sqrt[s]]', 'exp(-1/(4*{t}))/(2*sqrt(Pi)*{t}^(3/2))'), (f'1/Sqrt[s + {a}]', f'exp(-{a}*{{t}})/sqrt(Pi*{{t}})'), (f'Exp[-{a}*s]/(s + {b})', f'if({{t}}>{a},exp(-{b}*({{t}}-{a})),0)')])
    w = [Q(1, 2), Q(7, 2), Q(13, 2), a - Q(1, 10), a + Q(1, 10)]
    yield Case(f'InverseLaplaceTransform[{f}, s, t]', gp('[' + ','.join(e.replace('{t}', p(v)) for v in w) + ']'), 'function', 'inverse Laplace, not rational', points=[{'t': v} for v in w], vars={'t': (0, 3)})
    f = r.choice([f'Exp[-{a}*t^2]', f'Exp[-{a}*Abs[t]]', f't*Exp[-t^2/{b}]', f'1/(t^2 + {a * a})', f'UnitStep[t]*Exp[-{a}*t]', f'Exp[-Abs[t]]*Cos[{b}*t]', f'Exp[-(t - {b})^2]', f't^2*Exp[-{a}*t^2]', f'1/Cosh[t]', f'UnitStep[t]*t*Exp[-{a}*t]', f'1/(t^2 + {2 * b}*t + {b * b + a * a})'])
    body = s(f) if 'UnitStep' not in f else s(f.replace('UnitStep[t]*', ''))
    osc = '1/(t^2' in f
    if osc:
        A, B = (a, 0) if '*t' not in f else (a, -b)
        judge = gp('[' + ','.join(f'sqrt(Pi/2)*exp(-{A}*abs({w}))/{A}*exp(I*({B})*({w}))' for w in ('1/2', '3/2', '-2')) + ']')
    else:
        judge = sympy(f'[mp.quad(lambda u: F(u)*mp.expj(w*u), [{"0, 2, 8, 30, mp.inf" if "UnitStep" in f else "-mp.inf, -30, -8, -2, 0, 2, 8, 30, mp.inf"}])/mp.sqrt(2*mp.pi) for w in (mp.mpf(1)/2, mp.mpf(3)/2, mp.mpf(-2))]', setup=f'mp.mp.dps = 30\nF = lambdify([t], {body}, "mpmath")', digits=12, timeout=40)
    yield Case(f'FourierTransform[{f}, t, w]', judge, 'function', 'Fourier transform', points=[{'w': w} for w in ('1/2', '3/2', '-2')], vars={'w': (-2, 2)}, abs=1e-15)
    f = r.choice([f'{a}^n', f'n*{b}^n', f'n^2', f'1', f'Cos[{a}*n]', f'n^{n}*(1/2)^n', f'(-1)^n', f'{a}^n/n!', f'UnitStep[n - {b}]', f'Sin[n]*{b}^n', f'Binomial[n, 2]'])
    z0 = [a + b + 3, a + b + 5, a + b + 8]
    fz, n0 = (g(f), 0) if 'UnitStep' not in f else ('1', b)
    yield Case(f'ZTransform[{f}, n, z]', gp(f'(W={z0};vector(#W,i,suminf(n={n0},1.*({fz})*W[i]^(-n))))', digits=30), 'function', 'Z transform', points=[{'z': w} for w in z0], vars={'z': (9, 20)})
    f = r.choice([f'z/(z - {a})', f'z/(z - {a})^2', f'z^2/((z - {a})*(z - {a + b}))', f'z/(z^2 + {a * a})', f'1/(z - {a})', f'z/(z^2 - z - 1)', f'1/z^{b}', f'z^2/(z^2 + z + 1)', f'(z + 1)/(z^2 - {a * a})'])
    yield Case(f'InverseZTransform[{f}, z, n]', gp(f'(S={g(f.replace("z", "(1/u)")) };S=S+O(u^12);vector(10,i,polcoef(S,i-1,u)))'), 'function', 'inverse Z transform', prepare=delta, points=[{'n': w} for w in range(10)], vars={'n': (0, 9)})
    f, at, e = r.choice([(f'1/(x^2 + {a * a})', f'{a}*I', f'1/(2*{a}*I)'), (f'Exp[{a}*x]/x^{n}', '0', f'{a}^({n}-1)/({n}-1)!'), (f'1/Sin[x]', 'Pi', '-1'), (f'x^{n}/(x - {a})^2', f'{a}', f'{n}*{a}^({n}-1)'), (f'1/(x^2*(x + {a}))', '0', f'-1/{a}^2'), (f'Cot[{a}*x]', '0', f'1/{a}'), (f'Gamma[x]', f'-{n}', f'(-1)^{n}/{n}!'), (f'1/(1 - Cos[x])', '0', '0'), (f'Exp[1/x]', '0', '1'), (f'1/(x^4 + 4)', '1 + I', '1/(4*(1+I)^3)'), (f'Zeta[x]', '1', '1'), (f'x^2 + {a}', '0', '0'), (f'Log[1 + x]/x^{n + 1}', '0', f'(-1)^({n}+1)/{n}'), (f'1/(Exp[x] - 1)^2', '0', '-1')])
    yield Case(f'Residue[{f}, {{x, {at}}}]', gp(e), 'number', 'residue')
    K = r.randint(2, 5)
    f, odd = r.choice([('x', 1), ('x^2', 0), ('Abs[x]', 0), ('x^3', 1), ('Sign[x]', 1), (f'Exp[x]', 2), ('x*Sin[x]', 0), (f'x^2 + {a}*x', 2), ('Cos[x/2]', 0), ('UnitStep[x]', 2), ('Sin[x]^3', 1), (f'{a}', 0)])
    body = s(f) if f != 'UnitStep[x]' else 'Heaviside(x,1)'
    yield Case(f'FourierSeries[{f}, x, {K}]', sympy(f'[mp.quad(F, Z)/(2*mp.pi) + sum(mp.quad(lambda u: F(u)*mp.cos(j*(u-w)), Z)/mp.pi for j in range(1,{K}+1)) for w in (mp.mpf(1)/2, mp.mpf(1), mp.mpf(-2))]', setup=f'mp.mp.dps = 25\nF = lambdify([x], {body}, "mpmath")\nZ = [-mp.pi, 0, mp.pi]', digits=12, timeout=40), 'function', 'Fourier series', points=['1/2', '1', '-2'], abs=1e-12)
    f = r.choice([f'laplace transform of {{}}', f'laplace transform of {{}} with respect to t'])
    q, w = r.choice([(f't^{n}', f'{n}!/s^({n}+1)'), (f'e^(-{a}t)', f'1/(s+{a})'), (f'sin({a}t)', f'{a}/(s^2+{a * a})'), (f't e^({a}t)', f'1/(s-{a})^2'), (f'cos({b}t)', f's/(s^2+{b * b})')])
    yield Case(f.format(q), gp('[' + ','.join(w.replace('s', f'{v}') for v in (7, 8, 11)) + ']'), 'function', 'Laplace transform in words', page=True, points=[{'s': v} for v in (7, 8, 11)], vars={'s': (7, 9)})

def hard(r):
    """Where formulas for special functions change or lose digits: next to poles and zeros, high orders, large and complex arguments."""
    eps = Q(r.choice([-1, 1]), 10 ** r.choice([4, 12, 30]))
    N_, D = r.randint(2, 40), r.choice([20, 30, 100])
    large = Q(r.randint(50, 3000), r.choice([1, 3, 7]))
    z = Q(r.randint(-200, 200), r.randint(2, 9)), Q(r.randint(-200, 200) or 1, r.randint(2, 9))
    order = Q(r.choice([r.randint(20, 1500), r.randint(20, 300)]), r.choice([1, 1, 2, 3]))
    unit = Q(r.randint(1, 30), 31)
    name, args, mpc_, fl = r.choice([
        ('Gamma', [-N_ + eps], 'mp.gamma({0})', '{0}.gamma()'), ('Gamma', [z], 'mp.gamma({0})', '{0}.gamma()'), ('PolyGamma', [-N_ + eps], 'mp.psi(0,{0})', '{0}.digamma()'), ('LogGamma', [z], 'mp.loggamma({0})', '{0}.lgamma()'), ('LogGamma', [1 + eps], 'mp.loggamma({0})', '{0}.lgamma()'),
        ('Zeta', [1 + eps], 'mp.zeta({0})', '{0}.zeta()'), ('Zeta', [-2 * N_ + eps], 'mp.zeta({0})', '{0}.zeta()'), ('Zeta', [(Q(1, 2), Q(r.randint(1, 900), 7))], 'mp.zeta({0})', '{0}.zeta()'), ('Zeta', [(Q(1, 2), Q(1413472514173469379, 10 ** 17))], 'mp.zeta({0})', '{0}.zeta()'),
        ('BesselJ', [order, large], 'mp.besselj({0},{1})', '{1}.bessel_j({0})'), ('BesselJ', [Q(r.randint(0, 5)), z], 'mp.besselj({0},{1})', '{1}.bessel_j({0})'), ('BesselJ', [Q(0), Q(24048255576957727686, 10 ** 19)], 'mp.besselj({0},{1})', '{1}.bessel_j({0})'), ('BesselJ', [-Q(N_, 3), large / 9], 'mp.besselj({0},{1})', '{1}.bessel_j({0})'), ('BesselJ', [N_ + eps, large / 9], 'mp.besselj({0},{1})', '{1}.bessel_j({0})'),
        ('BesselY', [order / 9, large / 9], 'mp.bessely({0},{1})', '{1}.bessel_y({0})'), ('BesselY', [Q(r.randint(0, 9)), -large / 50], 'mp.bessely({0},{1})', '{1}.bessel_y({0})'), ('BesselK', [Q(r.randint(0, 9)), -large / 50], 'mp.besselk({0},{1})', '{1}.bessel_k({0})'), ('BesselI', [order / 9, large / 3], 'mp.besseli({0},{1})', '{1}.bessel_i({0})'), ('BesselK', [N_ + eps, large / 9], 'mp.besselk({0},{1})', '{1}.bessel_k({0})'),
        ('Erfc', [large / 20], 'mp.erfc({0})', '{0}.erfc()'), ('Erf', [(Q(1, 3), large / 50)], 'mp.erf({0})', '{0}.erf()'), ('Erfc', [(-Q(9, 2), Q(7, 3))], 'mp.erfc({0})', '{0}.erfc()'), ('AiryAi', [-large], 'mp.airyai({0})', '{0}.airy_ai()'), ('AiryAi', [(z[0] / 9, z[1] / 9)], 'mp.airyai({0})', '{0}.airy_ai()'), ('AiryBi', [(z[0] / 9, z[1] / 9)], 'mp.airybi({0})', '{0}.airy_bi()'),
        ('ExpIntegralEi', [z], 'mp.ei({0})', '{0}.ei()'), ('ExpIntegralEi', [Q(37250741078136663446, 10 ** 20)], 'mp.ei({0})', '{0}.ei()'), ('ExpIntegralEi', [-large / 9], 'mp.ei({0})', '{0}.ei()'), ('SinIntegral', [z], 'mp.si({0})', '{0}.si()'), ('CosIntegral', [z], 'mp.ci({0})', '{0}.ci()'), ('LogIntegral', [1 + eps], 'mp.li({0})', '{0}.li()'), ('LogIntegral', [Q(10 ** r.randint(10, 60))], 'mp.li({0})', '{0}.li()'), ('FresnelS', [large], 'mp.fresnels({0})', '{0}.fresnel_s()'), ('FresnelC', [(z[0] / 20, z[1] / 20)], 'mp.fresnelc({0})', '{0}.fresnel_c()'),
        ('PolyLog', [Q(r.randint(-6, 6)), 1 - abs(eps)], 'mp.polylog({0},{1})', '{1}.polylog({0})'), ('PolyLog', [Q(r.randint(2, 5)), z], 'mp.polylog({0},{1})', '{1}.polylog({0})'), ('PolyLog', [Q(r.randint(3, 15), 2), unit], 'mp.polylog({0},{1})', '{1}.polylog({0})'), ('PolyLog', [Q(2), 1 + large], 'mp.polylog({0},{1})', '{1}.polylog({0})'),
        ('EllipticK', [1 - abs(eps)], 'mp.ellipk({0})', '{0}.elliptic_k()'), ('EllipticK', [-large * 10 ** 6], 'mp.ellipk({0})', '{0}.elliptic_k()'), ('EllipticE', [1 + abs(eps)], 'mp.ellipe({0})', '{0}.elliptic_e()'), ('EllipticE', [z], 'mp.ellipe({0})', '{0}.elliptic_e()'),
        ('Hypergeometric2F1', [Q(1, 3), Q(N_, 2), Q(7, 5), 1 - abs(eps)], 'mp.hyp2f1({0},{1},{2},{3})', '{3}.hypgeom_2f1({0},{1},{2})'), ('Hypergeometric2F1', [Q(1, 2), Q(3, 2), Q(2), -large], 'mp.hyp2f1({0},{1},{2},{3})', '{3}.hypgeom_2f1({0},{1},{2})'), ('Hypergeometric2F1', [Q(1, 2), Q(1, 3), Q(5, 6), (Q(1, 2), Q(13, 15))], 'mp.hyp2f1({0},{1},{2},{3})', '{3}.hypgeom_2f1({0},{1},{2})'), ('Hypergeometric2F1', [Q(-N_), Q(3, 2), Q(1, 3), large / 9], 'mp.hyp2f1({0},{1},{2},{3})', '{3}.hypgeom_2f1({0},{1},{2})'),
        ('Hypergeometric1F1', [Q(N_, 3), Q(2, 3), -large / 5], 'mp.hyp1f1({0},{1},{2})', '{2}.hypgeom_1f1({0},{1})'), ('Hypergeometric1F1', [Q(1, 3), Q(5, 2), (z[0] / 5, z[1] / 5)], 'mp.hyp1f1({0},{1},{2})', '{2}.hypgeom_1f1({0},{1})'),
        ('Gamma', [Q(N_), -large / 50], 'mp.gammainc({0},{1})', '{1}.gamma_upper({0})'), ('Gamma', [Q(0), large / 50], 'mp.gammainc({0},{1})', '{1}.gamma_upper({0})'), ('Gamma', [Q(-3), unit], 'mp.gammainc({0},{1})', '{1}.gamma_upper({0})'), ('Gamma', [order, order + 1], 'mp.gammainc({0},{1})', '{1}.gamma_upper({0})'),
        ('ProductLog', [(-Q(36787944117144232159, 10 ** 20), eps)], 'mp.lambertw({0})', '{0}.lambertw()'), ('ProductLog', [Q(10 ** (5 * N_))], 'mp.lambertw({0})', '{0}.lambertw()'), ('ProductLog', [Q(-1), -abs(eps)], 'mp.lambertw({1},-1)', '{1}.lambertw(-1)'), ('ProductLog', [Q(r.choice([-7, 5, 30])), z], 'mp.lambertw({1},int({0}))', None),
        ('PolyGamma', [Q(N_), unit], 'mp.psi(int({0}),{1})', '{1}.polygamma({0})'), ('PolyGamma', [Q(3), -N_ + Q(1, 3)], 'mp.psi(3,{1})', '{1}.polygamma({0})'), ('InverseErf', [1 - abs(eps)], 'mp.erfinv({0})', None), ('Zeta', [Q(N_, 3) + 1, large], 'mp.zeta({0},{1})', '{0}.zeta({1})'), ('Beta', [large, large / 7], 'mp.beta({0},{1})', '{0}.gamma()*{1}.gamma()*({0}+{1}).rgamma()')])
    yield Case(f'N[{name}[{", ".join(map(text_of, args))}], {D}]', ([sympy(mpm(mpc_, *args).code, setup='mp.mp.dps = 150', digits=115 if D == 100 else 55, timeout=40)]) + ([python(flint(fl, *args).code, setup='flint.ctx.prec = 900\nacb = flint.acb\nq = flint.fmpq', digits=150)] if fl else []), 'digits', 'hard places of special functions', prepare=decided, digits=D, timeout=60)

# ---------------------------------------------------------------- applications, and what only looks easy

def right(v):
    """The right side of y == ..."""
    return v.args[1] if isinstance(v, Call) and v.head == 'Equal' else v

def applications(r):
    a, b, c, n = r.randint(1, 5), r.randint(1, 5), r.randint(2, 6), r.randint(2, 4)
    # Numbers written with many functions.
    f = formula(r, 2)
    at = Q(r.randint(1, 20), r.randint(3, 9))
    e = show(subs(read(f), {'x': str(at)}))
    yield Case(f'N[{f} /. x -> {at}, 30]', [gp(f'(x->{g(f)})({at})') if 'Erf' not in f else sympy(f'F(mp.mpf({at.numerator})/{at.denominator})', setup=f'mp.mp.dps = 120\nF = lambdify([x], {s(f)}, "mpmath")'), sympy(f'F(mp.mpf({at.numerator})/{at.denominator})', setup=f'mp.mp.dps = 120\nF = lambdify([x], {s(f)}, "mpmath")')], 'digits', 'a formula to 30 digits', digits=30, timeout=40)
    f, lo, hi = r.choice([(f'Sin[Sin[x]]', 0, a), (f'Exp[-x^3]', 0, a), (f'Cos[x]/(1 + x^3)', 0, b), (f'Exp[x]*Sqrt[1 + x^3]', 0, 1), (f'x^x', 1, 2)])
    yield Case(f'N[Integrate[{f}, {{x, {lo}, {hi}}}]]', [garea(f, [lo, hi]), area(f, lo, hi)], 'number', 'N of an integral')
    # Words.
    f = r.choice([f'x^{n}', f'{a}x^2 + {b}x', f'e^({a}x)', f'sin({a}x)', f'sqrt(x + {a})', f'ln(x + {a})', f'1/(x + {a})'])
    q = f.replace('e^(', 'Exp[').replace('sin(', 'Sin[').replace('sqrt(', 'Sqrt[').replace('ln(', 'Log[')
    q = (q[:-1] + ']' if '[' in q else q).replace(f'{a}x', f'{a}*x').replace(f'{b}x', f'{b}*x')
    F = lambda order, at: f'diff({s(q)},x,{order}).subs(x,{at})'  # noqa: E731
    P = f'F = lambdify([x], {s(q)}, "mpmath")\nG = lambdify([x], diff({s(q)},x), "mpmath")\nmp.mp.dps = 30'
    k = r.randint(0, 7)
    if k == 0:
        yield Case(f'tangent line to {f} at x = {c}', sympy(f'{F(1, c)}*(x-{c}) + ({s(q)}).subs(x,{c})'), 'function', 'applications in words', page=True, prepare=right)
    elif k == 1:
        yield Case(f'average value of {f} on [0, {c}]', sympy(f'mp.quad(F,[0,{c}])/{c}', setup=P, digits=12), 'number', 'applications in words', page=True)
    elif k == 2:
        yield Case(f'arc length of {f} from 0 to {c}', sympy(f'mp.quad(lambda u: mp.sqrt(1+G(u)**2),mp.linspace(0,{c},20))', setup=P, digits=10), 'number', 'applications in words', page=True, rel=1e-8)
    elif k == 3:
        yield Case(f'volume of revolution of {f} from 0 to {c} around the x axis', sympy(f'mp.pi*mp.quad(lambda u: F(u)**2,mp.linspace(0,{c},9))', setup=P, digits=12), 'number', 'applications in words', page=True)
    elif k == 4:
        yield Case(f'curvature of {f} at x = {c}', sympy(f'Abs({F(2, c)})/(1+({F(1, c)})**2)**Rational(3,2)'), 'number', 'applications in words', page=True)
    elif k == 5:
        yield Case(f'volume of {f} rotated about the y-axis from 0 to {c}', sympy(f'2*mp.pi*mp.quad(lambda u: u*F(u),mp.linspace(0,{c},9))', setup=P, digits=12), 'number', 'applications in words', page=True)
    elif k == 6:
        yield Case(f'area between {a}x^2 and {c}x', constant(Q(c ** 3, 6 * a * a)), 'number', 'applications in words', page=True)
    else:
        yield Case(f'gradient of x^{n} y + {a} y^2 at ({b}, {c})', constant([n * b ** (n - 1) * c, b ** n + 2 * a * c]), 'list', 'applications in words', page=True)
    k = r.choice([4, 6, 8, 10])
    rule = r.choice(['trapezoid', 'simpson'])
    yield Case(f'{rule} rule for {f} from 0 to {c} with {k} intervals', sympy(f'sum(w*F(mp.mpf({c})*i/{k}) for i, w in enumerate({[1] + ([2] * (k - 1) if rule == "trapezoid" else [4, 2] * (k // 2 - 1) + [4]) + [1]}))*mp.mpf({c})/{k}/{2 if rule == "trapezoid" else 3}', setup=P, digits=25), 'number', 'rules of integration in words', page=True)
    # A value for which the formula with its letter does not hold: it must be refused or come out as the true value.
    ask, truth = r.choice([(f'Integrate[x^k, {{x, 0, 1}}] /. k -> -{c}', 'Infinity'), (f'Integrate[1/(x - k), {{x, 0, {c}}}] /. k -> 1', None), (f'Sum[x^k, {{k, 0, Infinity}}] /. x -> {c}', 'Infinity'), (f'Integrate[Exp[-k*x], {{x, 0, Infinity}}] /. k -> -{a}', 'Infinity'), (f'Sum[1/k^p, {{k, 1, Infinity}}] /. p -> 1', 'Infinity'), (f'Sum[1/k^p, {{k, 1, Infinity}}] /. p -> -{a}', 'Infinity'), (f'Sum[k*x^k, {{k, 1, Infinity}}] /. x -> -{c}', None), (f'LaplaceTransform[Exp[{c}*t], t, s] /. s -> {c - 1}', 'Infinity'), (f'Integrate[1/(x + k)^2, {{x, 0, {c}}}] /. k -> -1', 'Infinity'), (f'Integrate[1/(k + Cos[x]), {{x, 0, Pi}}] /. k -> 1/{c}', None), (f'Integrate[x^(k - 1)*Exp[-x], {{x, 0, Infinity}}] /. k -> -1/{c}', 'Infinity')])
    yield diverges(ask, 'a letter outside its range', (truth,) if truth else ())
    ask, e = r.choice([(f'Integrate[x^k, x] /. k -> -1', 'log(x)'), (f'Integrate[Sin[k*x]*Sin[{a}*x], x] /. k -> {a}', f'(x-sin(2*{a}*x)/(2*{a}))/2'), (f'Integrate[Exp[k*x], x] /. k -> 0', 'x'), (f'Integrate[x*Cos[k*x], x] /. k -> 0', 'x^2/2'), (f'Integrate[1/(x^2 + k), x] /. k -> -{b + 9}', f'log(abs((x-sqrt({b + 9}))/(x+sqrt({b + 9}))))/(2*sqrt({b + 9}))'), (f'Integrate[1/((x + k)*(x + {a})), x] /. k -> {a}', f'-1/(x+{a})')])
    yield Case(ask, gp(f'vector(4,i,(x->{e})([1/4,1/2,1,2][i]))'), 'upto-constant', 'a letter at a special value', points=['1/4', '1/2', '1', '2'])
    f, e = r.choice([(f'Integrate[Sin[t^2], {{t, x, x^2}}]', 'sin(x^4)*2*x-sin(x^2)'), (f'Integrate[Exp[-x*t^2], {{t, 0, {a}}}]', f'-intnum(t=0,{a},t^2*exp(-x*t^2))'), (f'Integrate[Log[t + x], {{t, 1, {a + 1}}}]', f'log({a + 1}+x)-log(1+x)'), (f'Integrate[Cos[x*t]/t, {{t, 1, x}}]', '(x->-intnum(t=1,x,sin(x*t))+cos(x^2)/x)(x)'), (f'Integrate[t^{n}, {{t, Sin[x], x}}]', f'x^{n}-sin(x)^{n}*cos(x)')])
    yield Case(f'D[{f}, x]', gp(f'[(x->{e})(1/2),(x->{e})(3/2),(x->{e})(2)]', digits=18), 'function', 'derivative of an integral', points=['1/2', '3/2', '2'])
    f, e = r.choice([(f'D[x^{c}, {{x, {c}}}]', f'{c}!'), (f'D[Sin[{a}*x], {{x, {20 + n}}}] /. x -> 0', f'{a}^{20 + n}*sin(({20 + n})*Pi/2)'), (f'D[1/x, {{x, 15}}] /. x -> {a}', f'-15!/{a}^16'), (f'D[Exp[-x^2], {{x, 12}}] /. x -> 0', '12!/6!'), (f'D[ArcTan[x], {{x, {2 * n + 1}}}] /. x -> 0', f'(-1)^{n}*(2*{n})!'), (f'D[x^{c + 9}*Exp[x], {{x, 10}}] /. x -> {a}', f'sum(j=0,10,binomial(10,j)*({c + 9})!/({c + 9}-j)!*{a}^({c + 9}-j))*exp({a})'), (f'D[Log[x], {{x, {c + 6}}}] /. x -> 1/{c}', f'(-1)^({c + 6}-1)*({c + 6}-1)!*{c}^({c + 6})')])
    yield Case(f, gp(e), 'number', 'high derivatives', abs=1e-40)
    f, truth = r.choice([(f'(x^{n} + y^{n})/(x^2 + y^2)', '0' if n > 2 else '1'), (f'x^2*y/(x^2 + y^2)', '0'), (f'Sin[x*y]/(x*y)', '1'), (f'(x^2 + y^2)*Log[x^2 + y^2]', '0')])
    yield Case(f'Limit[{f}, {{x, y}} -> {{0, 0}}]', constant(read(truth)), 'number', 'limit in two variables')
    f = r.choice([f'x*y/(x^2 + {a}*y^2)', f'(x^2 - y^2)/(x^2 + y^2)', f'x^2*y/(x^4 + y^2)', f'(x + {a}*y)/(x - {b}*y)', f'x*y^2/(x^2 + y^4)', f'x^3*y/(x^6 + y^2)'])
    yield diverges(f'Limit[{f}, {{x, y}} -> {{0, 0}}]', 'limit in two variables, none', ())
    # Problems with values at two ends, and solutions that break off.
    w, d = r.choice([(1, 'Pi'), (2, '1'), (a, '2'), (1, 'Pi/2')])
    u, v = r.randint(-2, 2), r.randint(1, 3)
    if w != 1 or d != 'Pi':
        yield Case(f"DSolve[{{y''[x] + {w * w}*y[x] == 0, y[0] == {u}, y[{d}] == {v}}}, y[x], x]", solves([(f'diff(yS,x,2)+{w * w}*yS', '0')], 0, [('sympify(yS).subs(x,0)', u), (f'sympify(yS).subs(x,{s(d)})', v)]), 'holds', 'values at both ends')
    else:
        yield Case(f"DSolve[{{y''[x] + y[x] == 0, y[0] == {u}, y[Pi] == {v}}}, y[x], x]", *((constant('none'), 'check') if u != -v else (solves([('diff(yS,x,2)+yS', '0')], 1, [('sympify(yS).subs(x,0)', u), ('sympify(yS).subs(x,pi)', v)]), 'holds')), 'values at both ends', check=lambda q, j: (q == [], 'there is no solution'))
    yield diverges(f"NDSolveValue[{{y'[x] == y[x]^2, y[0] == {a}}}, y[{a + 1}], {{x, 0, {a + 1}}}]", 'beyond a pole of the solution')
    f = r.choice([f'InverseLaplaceTransform[s^2/(s^2 + {a}), s, t]', f'InverseLaplaceTransform[(s + {a})/(s + {b + 5}), s, t]'])
    yield Case(f, maxima(f'ilt(ratsimp({m(f.split("[")[1].split(",")[0])}-1),s,t)'), 'function', 'inverse Laplace with an impulse', prepare=lambda v: subs(v, {'DiracDelta[t]': '0'}), vars={'t': (0, 3)})

def cases(r, count):
    for _ in range(count):
        for part in (derivatives, integrals, limits, series, sums, equations, special, hard, hard, hard, transforms, applications):
            try:
                yield from part(r)
            except Unreadable as e:  # a judge lacks the function: this round of the part ends here
                raise RuntimeError(f'{part.__name__}: {e}')
