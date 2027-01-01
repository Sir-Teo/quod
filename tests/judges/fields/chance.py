"""Chance and counting: distributions with their far tails, statistics, tests, regression, counting, graphs, units, dates, percentages and interest."""
import datetime, math, re
from fractions import Fraction as F
from frame import *
from frame.values import Call, Num, Sym, Unreadable

# ---- writing numbers and reading answers

def m(v):
    """A fraction for mpmath."""
    v = F(v)
    return f'(mpf({v.numerator})/{v.denominator})'

def p(v):
    """A fraction for R, Octave and machine Python."""
    v = F(v)
    return f'({v.numerator}/{v.denominator})'

def e(v):
    """A fraction for Python, exact."""
    v = F(v)
    return f'Fraction({v.numerator},{v.denominator})'

def d(v):
    """A fraction as a decimal that is equal to it."""
    v = F(v)
    for places in range(13):
        if v * 10 ** places == int(v * 10 ** places):
            s = f'{abs(int(v * 10 ** places)):0{places + 1}d}'
            return ('-' if v < 0 else '') + (s if not places else s[:-places] + '.' + s[-places:])
    raise ValueError(f'{v} is no short decimal')

def dot(v):
    """A machine number for Quod, or the fraction if no short decimal equals it."""
    try:
        s = d(v)
    except ValueError:
        return q(v)
    return s if '.' in s else s + '.'

def q(v):
    return str(F(v))

def braces(v, write=q):
    return '{' + ', '.join(braces(x, write) if isinstance(x, (list, tuple)) else write(x) for x in v) + '}'

def words(v, write=d):
    return ', '.join(write(x) for x in v)

def rvec(v):
    return 'c(' + ','.join(p(x) for x in v) + ')'

def pvec(v, write=p):
    return '[' + ','.join(write(x) for x in v) + ']'

def rules(v, out=None):
    """All rules with a text on the left anywhere in an answer, by that text. The first one counts."""
    out = {} if out is None else out
    if isinstance(v, Call):
        if v.head == 'Rule' and isinstance(v.args[0], str):
            out.setdefault(v.args[0], v.args[1])
        for a in v.args:
            rules(a, out)
    elif isinstance(v, list):
        for a in v:
            rules(a, out)
    return out

def at(*keys):
    """Picks entries out of a report such as TestResult[..]."""
    def pick(v):
        r = rules(v)
        for k in keys:
            if k not in r:
                raise Unreadable(f'no "{k}" in the answer, there are: {", ".join(r)}')
        return r[keys[0]] if len(keys) == 1 else [r[k] for k in keys]
    return pick

def amount(v):
    """The number of Quantity[number, "unit"]."""
    return v.args[0] if isinstance(v, Call) and v.head in ('Quantity', 'Around') else v

def percent(v):
    """6.17 % as 0.0617."""
    if isinstance(v, Call) and v.head == 'Quantity' and v.args[1] == '%':
        n = v.args[0]
        return Num(n.re / 100, 0, n.ere / 100, 0, n.dec, n.ulp / 100) if isinstance(n, Num) else Call('Times', (n, Num(F(1, 100))))
    return v

MONTHS = 'January February March April May June July August September October November December'.split()

def day(v):
    """A day as 2027-03-01, however Quod writes it."""
    if isinstance(v, Call) and v.head == 'DateObject':
        return '-'.join(f'{int(n.re):02d}' for n in v.args[0][:3]).zfill(10)
    t = re.search(r'(\d+) (' + '|'.join(MONTHS) + r') (\d+)', str(v))
    if not t:
        raise Unreadable(f'no day in {v}')
    return f'{int(t[3]):04d}-{MONTHS.index(t[2]) + 1:02d}-{int(t[1]):02d}'

def spoken(t):
    return f'{t.day} {MONTHS[t.month - 1].lower()} {t.year}'

def dated(t):
    return f'DateObject[{{{t.year}, {t.month}, {t.day}}}]'

def plain(v):
    """The regularized functions, which the evaluation does not know, by those it knows."""
    if isinstance(v, Call):
        a = tuple(plain(t) for t in v.args)
        if v.head in ('BetaRegularized', 'GammaRegularized'):
            f = v.head.replace('Regularized', '')
            return Call('Times', (Call(f, a), Call('Power', (Call(f, a[1:] if f == 'Beta' else a[:1]), Num(-1)))))
        return Call(v.head, a)
    return [plain(t) for t in v] if isinstance(v, list) else v

def some(v):
    """Machine numbers end at 1e-308: a zero of R or NumPy is no answer where the truth is not zero."""
    if isinstance(v, Num) and v.dec and not v.re:
        raise Unreadable('too small for machine numbers')
    return v

def written(v):
    """A decimal as 7.496859794e-07 with ten digits, also if it is read as a text such as 7.49 × 10^-7."""
    if isinstance(v, str):
        t = re.fullmatch(r'([\d.]+) × 10\^(-?\d+)', v)
        if not t:
            return v
        v = F(t[1]) * F(10) ** int(t[2])
    else:
        v = v.re
    k = math.floor(math.log10(v))
    n = round(v / F(10) ** (k - 9))
    return f'{n}e{k - 9}' if n < 10 ** 10 else f'{n // 10}e{k - 8}'

def shown(v, j, unit):
    """Rounded in the answer to this unit, and right as far as it goes."""
    return abs(v.re - j.re) <= unit / 2 + F(1, 10 ** 30)

def rows(v):
    """{a -> 1, b -> 2} as a list of pairs."""
    return [[t.args[0], t.args[1]] if isinstance(t, Call) and t.head == 'Rule' else t for t in v]

def values(v):
    return [t.args[1] if isinstance(t, Call) and t.head == 'Rule' else t for t in v]

def frac(r, low, high, parts=(1, 2, 4, 5, 10)):
    k = r.choice(parts)
    return F(r.randint(low * k, high * k), k)

# ---- distributions. Each has its law for mpmath (below, above, density) and for R (the ending of pnorm, qnorm, dnorm).

MP = '''
mp.mp.dps = 50
reg = lambda a, b, x: mp.betainc(a, b, 0, x, regularized=True)
up = lambda a, x: mp.gammainc(a, x, mp.inf, regularized=True)
low = lambda a, x: mp.gammainc(a, 0, x, regularized=True)
half = mpf(1) / 2
def ordinary(v, t):
    w = reg(v / 2, half, v / (v + t * t)) / 2
    return w if t > 0 else 1 - w
def solve(above, q, a, b):
    """Where above(x) = q, for a law that falls."""
    f = lambda t: above(t) - q
    while f(b) > 0:
        a, b = b, 2 * b + 1
    for _ in range(220):
        c = (a + b) / 2
        a, b = (c, b) if f(c) > 0 else (a, c)
    return (a + b) / 2
'''

def laws(r):
    """name, parameters for Quod, R name and arguments, above(x), density(x), (low, high) of the support, a point near the middle, a width."""
    a, b, s = frac(r, -50, 50), frac(r, 1, 30), frac(r, 1, 20)
    k, j = r.randint(1, 30), r.randint(1, 40)
    sh = frac(r, 1, 12, (1, 2, 4))
    M, N = m, (lambda *v: ','.join(p(t) for t in v))
    inf = math.inf
    return [
        ('NormalDistribution', [a, s], ('norm', N(a, s)), f'(lambda x: mp.erfc((x-{M(a)})/{M(s)}/mp.sqrt(2))/2)', f'(lambda x: mp.npdf(x,{M(a)},{M(s)}))', (-inf, inf), a, s),
        ('StudentTDistribution', [k], ('t', N(k)), f'(lambda x: ordinary(mpf({k}),x))', f'(lambda x: mp.gamma(mpf({k + 1})/2)/mp.sqrt({k}*mp.pi)/mp.gamma(mpf({k})/2)*(1+x*x/{k})**(-mpf({k + 1})/2))', (-inf, inf), F(0), F(1)),
        ('ChiSquareDistribution', [k], ('chisq', N(k)), f'(lambda x: up(mpf({k})/2,x/2))', f'(lambda x: x**(mpf({k})/2-1)*mp.exp(-x/2)/2**(mpf({k})/2)/mp.gamma(mpf({k})/2))', (0, inf), F(k), F(k)),
        ('GammaDistribution', [sh, b], ('gamma', f'{p(sh)},scale={p(b)}'), f'(lambda x: up({M(sh)},x/{M(b)}))', f'(lambda x: x**({M(sh)}-1)*mp.exp(-x/{M(b)})/{M(b)}**{M(sh)}/mp.gamma({M(sh)}))', (0, inf), sh * b, sh * b),
        ('BetaDistribution', [sh, F(j, 2)], ('beta', N(sh, F(j, 2))), f'(lambda x: reg({M(F(j, 2))},{M(sh)},1-x))', f'(lambda x: x**({M(sh)}-1)*(1-x)**({M(F(j, 2))}-1)/mp.beta({M(sh)},{M(F(j, 2))}))', (0, 1), sh / (sh + F(j, 2)), F(1, 20)),
        ('FRatioDistribution', [k, j], ('f', N(k, j)), f'(lambda x: reg(mpf({j})/2,mpf({k})/2,{j}/({k}*x+{j})))', f'(lambda x: (mpf({k})/{j})**(mpf({k})/2)*x**(mpf({k})/2-1)*(1+{k}*x/{j})**(-mpf({k + j})/2)/mp.beta(mpf({k})/2,mpf({j})/2))', (0, inf), F(1), F(1)),
        ('ExponentialDistribution', [b / 7], ('exp', N(b / 7)), f'(lambda x: mp.exp(-{M(b / 7)}*x))', f'(lambda x: {M(b / 7)}*mp.exp(-{M(b / 7)}*x))', (0, inf), 7 / b, 7 / b),
        ('WeibullDistribution', [sh, b], ('weibull', N(sh, b)), f'(lambda x: mp.exp(-(x/{M(b)})**{M(sh)}))', f'(lambda x: {M(sh)}/{M(b)}*(x/{M(b)})**({M(sh)}-1)*mp.exp(-(x/{M(b)})**{M(sh)}))', (0, inf), b, b / 2),
        ('LogNormalDistribution', [a / 20, sh / 4], ('lnorm', N(a / 20, sh / 4)), f'(lambda x: mp.erfc((mp.log(x)-{M(a / 20)})/{M(sh / 4)}/mp.sqrt(2))/2)', f'(lambda x: mp.npdf(mp.log(x),{M(a / 20)},{M(sh / 4)})/x)', (0, inf), F(1), F(1)),
        ('CauchyDistribution', [a, s], ('cauchy', N(a, s)), f'(lambda x: mp.atan2({M(s)},x-{M(a)})/mp.pi)', f'(lambda x: {M(s)}/mp.pi/({M(s)}**2+(x-{M(a)})**2))', (-inf, inf), a, s),
        ('LogisticDistribution', [a, s], ('logis', N(a, s)), f'(lambda x: 1/(1+mp.exp((x-{M(a)})/{M(s)})))', f'(lambda x: mp.sech((x-{M(a)})/2/{M(s)})**2/4/{M(s)})', (-inf, inf), a, s),
        ('LaplaceDistribution', [a, s], None, f'(lambda x: mp.exp(-(x-{M(a)})/{M(s)})/2 if x > {M(a)} else 1-mp.exp((x-{M(a)})/{M(s)})/2)', f'(lambda x: mp.exp(-abs(x-{M(a)})/{M(s)})/2/{M(s)})', (-inf, inf), a, s),
        ('ParetoDistribution', [b, sh], None, f'(lambda x: ({M(b)}/x)**{M(sh)})', f'(lambda x: {M(sh)}*{M(b)}**{M(sh)}/x**({M(sh)}+1))', (b, inf), 2 * b, b),
        ('RayleighDistribution', [s], ('weibull', f'2,{p(s)}*sqrt(2)'), f'(lambda x: mp.exp(-x*x/2/{M(s)}**2))', f'(lambda x: x/{M(s)}**2*mp.exp(-x*x/2/{M(s)}**2))', (0, inf), s, s),
        ('UniformDistribution', [[a, a + b]], ('unif', N(a, a + b)), f'(lambda x: ({M(a + b)}-x)/{M(b)})', f'(lambda x: 1/{M(b)})', (a, a + b), a + b / 2, b / 8),
    ]

def steps(r):
    """Laws of whole numbers: name, parameters, R name and arguments, the chance of k as Python code with fractions or mpmath, the lowest k, a middle, a width, exact."""
    n, pr, lam = r.choice([1, 5, 12, 40, 100]), F(r.randint(1, 19), 20), frac(r, 1, 30, (1, 2, 5))
    a, w = r.randint(-9, 9), r.randint(1, 30)
    return [
        ('BinomialDistribution', [n, pr], ('binom', f'{n},{p(pr)}'), f'(lambda k: math.comb({n},k)*{e(pr)}**k*{e(1 - pr)}**({n}-k) if 0<=k<={n} else 0)', 0, int(n * pr), max(1, int(math.sqrt(n * pr * (1 - pr)))), True),
        ('PoissonDistribution', [lam], ('pois', p(lam)), f'(lambda k: mp.exp(-{m(lam)})*{m(lam)}**k/mp.factorial(k) if k>=0 else mpf(0))', 0, int(lam), 1 + int(math.sqrt(lam)), False),
        ('GeometricDistribution', [pr], ('geom', p(pr)), f'(lambda k: {e(pr)}*{e(1 - pr)}**k if k>=0 else 0)', 0, int(1 / pr), int(1 / pr), True),
        ('NegativeBinomialDistribution', [w, pr], ('nbinom', f'{w},{p(pr)}'), f'(lambda k: math.comb(k+{w}-1,k)*{e(pr)}**{w}*{e(1 - pr)}**k if k>=0 else 0)', 0, int(w * (1 - pr) / pr), 1 + int(math.sqrt(w * (1 - pr)) / pr), True),
        ('DiscreteUniformDistribution', [[a, a + w]], None, f'(lambda k: Fraction(1,{w + 1}) if {a}<=k<={a + w} else 0)', a, a + w // 2, 1 + w // 4, True),
        ('BernoulliDistribution', [pr], ('binom', f'1,{p(pr)}'), f'(lambda k: {{0:{e(1 - pr)},1:{e(pr)}}}.get(k,0))', 0, 0, 1, True),
    ]

def named(name, parameters, write=q):
    return f'{name}[{", ".join(braces(v, write) if isinstance(v, list) else write(v) for v in parameters)}]'

def distributions(r):
    for name, par, in_r, above, density, (lo, hi), mid, wide in laws(r):
        law, tag = named(name, par), name.replace('Distribution', '')
        for where in ('body', 'far', 'outside'):
            x = mid + wide * frac(r, -2, 2, (2, 4, 10)) if where == 'body' else mid + wide * frac(r, 8, 30, (1, 2)) * r.choice((-1, 1) if lo == -math.inf else (1,))
            if where == 'outside':
                if lo == -math.inf:
                    continue
                x = r.choice([F(lo), F(lo) - 1, *([F(hi), F(hi) + 1] if hi != math.inf else [])])
            elif x <= lo or x >= hi:
                x = mid
            if name == 'WeibullDistribution' and where == 'far':
                x = par[1] * F(r.randint(11, 25), 10) if par[0] > 3 else x
            x = F(round(x * 1000), 1000) if 0 < hi - lo <= 1 or wide < F(1, 4) else F(round(x * 20), 20)
            if where != 'outside' and not lo < x < hi:
                x = F(mid)
            cut = lambda f, before, after: constant(before) if x <= lo else constant(after) if x >= hi else f  # noqa: E731
            rr = lambda g, more='': [cut(R(f'{g}{in_r[0]}({p(x)},{in_r[1]}{more})', post=some), 0 if g == 'd' or not more else 1, 0 if g == 'd' or more else 1)] if in_r else []  # noqa: E731
            over, under = cut(sympy(f'{above}({m(x)})', MP, digits=40), 1, 0), cut(sympy(f'1-{above}({m(x)})', MP.replace('dps = 50', 'dps = 450'), digits=40, timeout=60), 0, 1)
            write = r.choice((q, dot))
            asked = named(name, par, write) if r.random() < .5 else law
            yield Case(f'SurvivalFunction[{asked}, {write(x)}]', [over, *rr('p', ',lower.tail=FALSE')], 'number', f'above, {where}', prepare=plain, abs=F(1, 10 ** 16) if where == 'outside' else 0)
            yield Case(f'N[CDF[{law}, {q(x)}], 20]', [under, *rr('p')], 'digits', f'below, {where}', digits=20)
            if where != 'outside':
                yield Case(f'PDF[{law}, {q(x)}]', [sympy(f'{density}({m(x)})', MP, digits=40), *rr('d')], 'number', f'density, {where}', prepare=plain)
            elif x not in (lo, hi):
                yield Case(f'PDF[{law}, {q(x)}]', constant(0), 'number', 'density, outside')
        pr = r.choice([F(1, 2), F(1, 10), F(95, 100), F(999, 1000), F(1, 1000), F(1, 10 ** 9), F(r.randint(1, 99), 100)])
        back = {'StudentTDistribution': '-mpf(10)**7', 'NormalDistribution': '-mpf(10)**5', 'CauchyDistribution': '-mpf(10)**13', 'LogisticDistribution': '-mpf(10)**6', 'LaplaceDistribution': '-mpf(10)**6'}.get(name, m(lo) if lo != -math.inf else '0')
        yield Case(f'N[Quantile[{law}, {q(pr)}], 20]', [sympy(f'solve({above},{m(1 - pr)},{back if name != "LogNormalDistribution" else "mpf(10)**-40"},{m(hi) if hi != math.inf else m(mid + wide)})', MP, digits=30, timeout=60),
                   *([R(f'q{in_r[0]}({p(pr)},{in_r[1]})', digits=8)] if in_r else [])], 'number', 'quantile', rel=1e-9, abs=1e-20)
        try:
            spread = {'StudentT': lambda k: k > 2, 'FRatio': lambda k, j: j > 4, 'Cauchy': lambda *_: False, 'Pareto': lambda b, s: s > 2}.get(tag, lambda *_: True)(*par)
        except TypeError:
            spread = True
        sp = {'Normal': 'norm({0},{1})', 'StudentT': 't({0})', 'ChiSquare': 'chi2({0})', 'Gamma': 'gamma({0},scale={1})', 'Beta': 'beta({0},{1})', 'FRatio': 'f({0},{1})', 'Exponential': 'expon(scale=1/{0})', 'Weibull': 'weibull_min({0},scale={1})',
              'LogNormal': 'lognorm({1},scale=np.exp({0}))', 'Cauchy': 'cauchy({0},{1})', 'Logistic': 'logistic({0},{1})', 'Laplace': 'laplace({0},{1})', 'Pareto': 'pareto({1},scale={0})', 'Rayleigh': 'rayleigh(scale={0})', 'Uniform': 'uniform({0},{1}-{0})'}[tag].format(*(p(v) for v in (par[0] if tag == 'Uniform' else par)))
        for what in ('Mean', 'Variance', 'N, Median', 'StandardDeviation'):
            call = {'Mean': 'mean()', 'Variance': 'var()', 'N, Median': 'median()', 'StandardDeviation': 'std()'}[what]
            if what == 'N, Median' or spread:
                yield Case(f'{what}[{law}]'.replace('N, Median', 'N[Median') + (']' if what == 'N, Median' else ''), python(f'float(scipy.stats.{sp}.{call})', digits=8), 'number', what.lower() + ' of a law', abs=1e-12)
        if not spread:
            yield Case(f'Variance[{law}]', constant(Sym('Infinity')), 'number', 'variance that is not there')

def whole(r):
    EX = 'import math\nmp.mp.dps = 150'
    for name, par, in_r, mass, lo, mid, wide, exact in steps(r):
        law = named(name, par)
        for where in ('body', 'far', 'between', 'outside'):
            k = {'body': max(lo, mid + r.randint(-wide, wide)), 'far': mid + r.randint(5, 12) * wide, 'between': max(lo, mid + r.randint(-wide, wide)), 'outside': lo - r.randint(1, 3)}[where]
            x = k + F(1, 2) if where == 'between' else F(k)
            rr = lambda g, more='': [R(f'{g}{in_r[0]}({p(x)},{in_r[1]}{more})', digits=9, post=some)] if in_r else []  # noqa: E731
            judge = (lambda c, **o: sympy(c, EX, digits=30)) if not exact else (lambda c, **o: sympy(c, EX))
            total = f'sum(({mass}(i) for i in range({lo},{math.floor(x)}+1)),0)'
            yield Case(f'CDF[{law}, {q(x)}]', [judge(total), *rr('p')], 'number', f'below, whole, {where}', prepare=plain)
            yield Case(f'SurvivalFunction[{law}, {q(x)}]', [judge(f'1-{total}'), *rr('p', ',lower.tail=FALSE')], 'number', f'above, whole, {where}', prepare=plain)
            yield Case(f'N[SurvivalFunction[{law}, {q(x)}]]', [judge(f'1-{total}'), *rr('p', ',lower.tail=FALSE')], 'number', f'above, whole, {where}, machine', prepare=plain)
            if where != 'between':
                yield Case(f'PDF[{law}, {q(x)}]', [judge(f'{mass}({k})'), *rr('d')], 'number', f'density, whole, {where}')
            else:
                yield Case(f'PDF[{law}, {q(x)}]', constant(0), 'number', 'density, whole, between')
        pr = r.choice([F(1, 2), F(r.randint(1, 99), 100), F(1, 1000), F(999999, 1000000)])
        find = f'next(i for i in range({lo},100000) if acc({mass}(i)) >= {e(pr)})' if exact else f'next(i for i in range({lo},100000) if acc({mass}(i)) >= {m(pr)})'
        yield Case(f'Quantile[{law}, {q(pr)}]', [sympy(find, EX + '\ntotal = [0]\ndef acc(v):\n    total[0] += v\n    return total[0]'), *([R(f'q{in_r[0]}({p(pr)},{in_r[1]})')] if in_r else [])], 'number', 'quantile, whole')
        for what, pick in (('Mean', 0), ('Variance', 1)):
            n = par[0] if name == 'BinomialDistribution' else 1
            pq = par[-1] if not isinstance(par[0], list) else None
            known = {'BinomialDistribution': lambda: (n * pq, n * pq * (1 - pq)), 'BernoulliDistribution': lambda: (pq, pq * (1 - pq)), 'PoissonDistribution': lambda: (pq, pq), 'GeometricDistribution': lambda: ((1 - pq) / pq, (1 - pq) / pq ** 2),
                     'NegativeBinomialDistribution': lambda: (par[0] * (1 - pq) / pq, par[0] * (1 - pq) / pq ** 2), 'DiscreteUniformDistribution': lambda: (F(sum(par[0]), 2), F((par[0][1] - par[0][0] + 1) ** 2 - 1, 12))}[name]()[pick]
            yield Case(f'{what}[{law}]', constant(known), 'number', what.lower() + ' of a law, whole', exact=True)

def events(r):
    """Chances asked as events, and in sentences."""
    a, s, c, t = r.randint(-20, 120), r.randint(1, 25), r.randint(0, 4), r.randint(1, 4)
    lo, hi = a - c * s, a + t * s
    both = [sympy(f'(mp.erf({m(F(hi - a, s))}/mp.sqrt(2))-mp.erf({m(F(lo - a, s))}/mp.sqrt(2)))/2'), R(f'pnorm({hi},{a},{s})-pnorm({lo},{a},{s})')]
    yield Case(f'Probability[{lo} < x < {hi}, Distributed[x, NormalDistribution[{a}, {s}]]]', both, 'number', 'event, normal')
    yield Case(f'P({lo} < X < {hi}) for a normal with mean {a} and sd {s}', both, 'number', 'event, normal, words', page=True)
    yield Case(f'normal distribution mean {a} sd {s} above {hi}', [sympy(f'mp.erfc({m(F(hi - a, s))}/mp.sqrt(2))/2'), R(f'pnorm({hi},{a},{s},lower=F)')], 'number', 'event, normal, words', page=True)
    k = r.randint(4, 12)
    yield Case(f'chance of {k} sigma above the mean', [sympy(f'mp.erfc({k}/mp.sqrt(2))/2'), R(f'pnorm({k},lower=F)')], 'number', 'sigma, words', page=True)
    pc = F(r.randint(1, 999), 10)
    yield Case(f'{d(pc)}th percentile of a normal distribution with mean {a} and sd {s}', [R(f'qnorm({p(pc / 100)},{a},{s})'), sympy(f'{a}+{s}*mp.sqrt(2)*mp.erfinv(2*{m(pc / 100)}-1)')], 'number', 'percentile, words', page=True, abs=1e-9)
    n, k, pr = r.randint(3, 60), r.randint(0, 20), F(r.randint(1, 99), 100)
    k = min(k, n)
    terms = lambda w: python(f'sum(math.comb({n},i)*{e(pr)}**i*{e(1 - pr)}**({n}-i) for i in {w})', 'import math')  # noqa: E731
    yield Case(f'probability of exactly {k} successes in {n} trials with p = {d(pr)}', [terms(f'[{k}]'), R(f'dbinom({k},{n},{p(pr)})')], 'number', 'binomial, words', page=True)
    yield Case(f'binomial probability of at least {k} in {n} trials with p = {d(pr)}', [terms(f'range({k},{n + 1})'), R(f'pbinom({k}-1,{n},{p(pr)},lower=F)')], 'number', 'binomial, words', page=True)
    yield Case(f'binomial probability of at most {k} in {n} trials with p = {d(pr)}', [terms(f'range({k + 1})'), R(f'pbinom({k},{n},{p(pr)})')], 'number', 'binomial, words', page=True)
    yield Case(f'binomial probability of fewer than {k} in {n} trials with p = {d(pr)}', [terms(f'range({k})'), R(f'pbinom({k}-1,{n},{p(pr)})')], 'number', 'binomial, words', page=True)
    yield Case(f'binomial probability of more than {k} in {n} trials with p = {d(pr)}', [terms(f'range({k + 1},{n + 1})'), R(f'pbinom({k},{n},{p(pr)},lower=F)')], 'number', 'binomial, words', page=True)
    lam, k = frac(r, 1, 20, (1, 2, 10)), r.randint(0, 25)
    yield Case(f'poisson probability of {k} with mean {d(lam)}', [sympy(f'mp.exp(-{m(lam)})*{m(lam)}**{k}/mp.factorial({k})'), R(f'dpois({k},{p(lam)})')], 'number', 'poisson, words', page=True)
    yield Case(f'poisson with mean {d(lam)}, probability of at least {k}', [sympy(f'1-mp.exp(-{m(lam)})*sum(({m(lam)}**i/mp.factorial(i) for i in range({k})),0)'), R(f'ppois({k}-1,{p(lam)},lower=F)')], 'number', 'poisson, words', page=True)
    yield Case(f'Probability[x^2 > {k}, Distributed[x, NormalDistribution[0, {t}]]]', [sympy(f'mp.erfc(mp.sqrt({k})/{t}/mp.sqrt(2))'), R(f'pchisq({k}/{t}^2,1,lower=F)')], 'number', 'event, square')
    yield Case(f'Probability[x > {k}, Distributed[x, PoissonDistribution[{q(lam)}]]]', [sympy(f'1-mp.exp(-{m(lam)})*sum(({m(lam)}**i/mp.factorial(i) for i in range({k + 1})),0)'), R(f'ppois({k},{p(lam)},lower=F)')], 'number', 'event, poisson')
    yield Case(f'Probability[x >= {k}, Distributed[x, PoissonDistribution[{q(lam)}]]]', [sympy(f'1-mp.exp(-{m(lam)})*sum(({m(lam)}**i/mp.factorial(i) for i in range({k})),0)'), R(f'ppois({k}-1,{p(lam)},lower=F)')], 'number', 'event, poisson')
    yield Case(f'Expectation[x^3, Distributed[x, NormalDistribution[{a}, {s}]]]', [constant(a ** 3 + 3 * a * s * s)], 'number', 'expectation', exact=True)
    yield Case(f'Expectation[x^2, Distributed[x, BinomialDistribution[{n}, {q(pr)}]]]', [constant(n * pr * (1 - pr) + (n * pr) ** 2)], 'number', 'expectation', exact=True)
    yield Case(f'Expectation[Exp[x/{10 * s}], Distributed[x, NormalDistribution[{a}, {s}]]]', [sympy(f'mp.exp(mpf({a})/{10 * s}+mpf(1)/200)')], 'number', 'expectation')
    t, df = F(r.randint(1, 900), 100), r.randint(1, 60)
    yield Case(f'p value for t = {d(t)} with {df} degrees of freedom', [sympy(f'mp.betainc(mpf({df})/2,mpf(1)/2,0,{df}/({df}+{m(t)}**2),regularized=True)', post=written), R(f'2*pt({p(t)},{df},lower=F)', post=written)], 'text', 'p value, words', page=True, prepare=written)
    t = max(t, F(math.ceil(F(df, 3)), 2))
    yield Case(f'p value for chi square = {d(t * 4)} with {df} degrees of freedom', [sympy(f'mp.gammainc(mpf({df})/2,{m(t * 2)},mp.inf,regularized=True)', post=written), R(f'pchisq({p(t * 4)},{df},lower=F)', post=written)], 'text', 'p value, words', page=True, prepare=written)
    yield Case(f'p value for z = {d(t)}', [sympy(f'mp.erfc({m(t)}/mp.sqrt(2))', post=written), R(f'2*pnorm({p(t)},lower=F)', post=written)], 'text', 'p value, words', page=True, prepare=written)
    lv, d2 = r.choice([F(1, 20), F(1, 100), F(1, 10), F(1, 1000)]), r.randint(1, 50)
    yield Case(f'CriticalF[{df}, {d2}, {q(lv)}]', [R(f'qf({p(lv)},{df},{d2},lower=F)'), python(f'scipy.stats.f.isf({p(lv)},{df},{d2})')], 'number', 'critical value', rel=1e-9)
    yield Case(f'CriticalChiSquare[{df}, {q(lv)}]', [R(f'qchisq({p(lv)},{df},lower=F)'), python(f'scipy.stats.chi2.isf({p(lv)},{df})')], 'number', 'critical value', rel=1e-9)
    yield Case(f'critical value of t for {df} degrees of freedom at {d(lv * 100)}%', [R(f'qt(c({p(lv)}/2,{p(lv)}),{df},lower=F)'), python(f'scipy.stats.t.isf([{p(lv)}/2,{p(lv)}],{df})')], 'list', 'critical value, words', page=True, prepare=at('two-sided', 'one-sided'), rel=1e-9)

def luck(r):
    """Dice, coins, cards, bags, birthdays, lotteries: counted by brute force, and by R."""
    n, faces = r.randint(1, 5), r.choice([4, 6, 6, 8, 10, 20])
    s = r.randint(n, n * faces)
    ways = f'''
w = [1]
for _ in range({n}):
    w = [sum(w[j] for j in range(max(0, i - {faces}), min(i, len(w)))) for i in range(len(w) + {faces})]'''
    yield Case(f'SumChance[{{{s}, Infinity}}, DiceSet[{n}, {faces}]]', [python(f'Fraction(sum(w[{s}:]), {faces}**{n})', ways)], 'number', 'dice', exact=True)
    yield Case(f'probability that the sum of {n} dice is {s % (5 * n + 1) + n}', [python(f'Fraction(w[{s % (5 * n + 1) + n}], 6**{n})', ways.replace(str(faces) + '),', '6),').replace(f'+ {faces})', '+ 6)'))], 'number', 'dice, words', page=True) if n > 1 else \
        Case(f'probability of rolling a {s % 6 + 1}', constant(F(1, 6)), 'number', 'dice, words', page=True)
    n, k = r.randint(2, 12), r.randint(0, 5)
    k = min(k, n)
    yield Case(f'probability of {k} sixes in {n} rolls', [constant(F(math.comb(n, k) * 5 ** (n - k), 6 ** n)), R(f'dbinom({k},{n},1/6)')], 'number', 'dice, sixes', page=True)
    yield Case(f'chance of at least {max(k, 1)} heads in {n} coin tosses', [constant(F(sum(math.comb(n, i) for i in range(max(k, 1), n + 1)), 2 ** n)), R(f'pbinom({max(k, 1)}-1,{n},.5,lower=F)')], 'number', 'coins, words', page=True)
    hand, k = r.randint(2, 10), r.randint(0, 4)
    k = min(k, hand)
    yield Case(f'CardChance[CardsOf["ace", 4], {{{k}, {k}}}, {hand}, False]', [constant(F(math.comb(4, k) * math.comb(48, hand - k), math.comb(52, hand))), R(f'dhyper({k},4,48,{hand})')], 'number', 'cards')
    yield Case(f'probability of {k or 1} aces in {hand} cards', [constant(F(math.comb(4, k or 1) * math.comb(48, hand - (k or 1)), math.comb(52, hand))), R(f'dhyper({k or 1},4,48,{hand})')], 'number', 'cards, words', page=True)
    a, b, n = r.randint(1, 9), r.randint(1, 9), r.randint(1, 5)
    n = min(n, a + b)
    k = r.randint(0, n)
    yield Case(f'an urn contains {a} white and {b} black balls, draw {n}, probability of exactly {k} white', [constant(F(math.comb(a, k) * math.comb(b, n - k), math.comb(a + b, n))), R(f'dhyper({k},{a},{b},{n})')], 'number', 'urn, words', page=True)
    yield Case(f'bag with {a} red and {b} blue marbles, draw {n} with replacement, probability all red', [constant(F(a, a + b) ** n), R(f'({a}/{a + b})^{n}')], 'number', 'urn, words', page=True)
    n = r.choice([2, 5, 23, 40, 57, 100, 366, r.randint(2, 80)])
    yield Case(f'SharedBirthday[{n}, 365]', [python(f'1-Fraction(math.perm(365,{n}),365**{n})', 'import math'), R(f'pbirthday({n})')], 'number', 'birthdays')
    pr = F(r.randint(1, 99), 100)
    yield Case(f'PeopleForBirthday[{q(pr)}, 365]', [python(f'next(n for n in range(1,400) if 1-Fraction(math.perm(365,n),365**n) >= {e(pr)})', 'import math'), R(f'qbirthday({p(pr)})')], 'number', 'birthdays')
    yield Case(f'RollsNeeded[Faces[6], {q(pr)}]', [python(f'next(n for n in range(0,1000) if 1-Fraction(5,6)**n >= {e(pr)})')], 'number', 'tries')
    small = F(r.randint(1, 50), 1000)
    yield Case(f'how many tries for a {d(pr * 100)}% chance with probability {d(small * 100)}%', [python(f'next(n for n in range(0,100000) if 1-{e(1 - small)}**n >= {e(pr)})'), R(f'ceiling(log(1-{p(pr)})/log(1-{p(small)}))')], 'number', 'tries, words', page=True)
    k, n = r.randint(3, 7), r.randint(20, 60)
    hit = r.randint(0, k)
    yield Case(f'chance of {hit} right in lotto {k} from {n}', [constant(F(math.comb(k, hit) * math.comb(n - k, k - hit), math.comb(n, k))), R(f'dhyper({hit},{k},{n - k},{k})')], 'number', 'lottery, words', page=True)
    ill, sens, spec = F(r.randint(1, 200), 1000), F(r.randint(50, 100), 100), F(r.randint(50, 99), 100)
    yield Case(f'sensitivity {d(sens * 100)}%, specificity {d(spec * 100)}%, prevalence {d(ill * 100)}%', [constant(ill * sens / (ill * sens + (1 - ill) * (1 - spec)))], 'number', 'medical test, words', page=True)
    hands = {'royal flush': 4, 'straight flush': 36, 'four of a kind': 624, 'full house': 3744, 'flush': 5108, 'straight': 10200, 'three of a kind': 54912, 'two pair': 123552, 'one pair': 1098240, 'high card': 1302540}
    h = r.choice(list(hands))
    yield Case(f'probability of a {h} in poker', constant(F(hands[h], 2598960)), 'number', 'poker, words', page=True)

# ---- data

def data(r):
    n = r.randint(3, 14)
    kind = r.choice(['plain', 'plain', 'ties', 'huge', 'tiny', 'shifted', 'negative'])
    v = {'plain': lambda: F(r.randint(1, 400), r.choice([1, 2, 10])), 'ties': lambda: F(r.randint(1, 4)), 'huge': lambda: F(r.randint(1, 999) * 10 ** r.randint(6, 12)), 'tiny': lambda: F(r.randint(1, 999), 10 ** r.randint(6, 9)),
         'shifted': lambda: F(10 ** 9 + r.randint(1, 30)), 'negative': lambda: F(r.randint(-500, 500), 10)}[kind]
    v = [v() for _ in range(n)]
    if len(set(v)) == 1:
        v[0] += 1
    Q, X, P = braces(v), rvec(v), pvec(v)
    E = f'v = [{",".join(e(x) for x in v)}]\nn = len(v)\nm = sum(v)/n\nc = lambda k: sum((x-m)**k for x in v)/n'
    sy = lambda c: sympy(c, E.replace('Fraction(', 'Rational('))  # noqa: E731
    W = ', '.join(d(x) for x in v) if kind != 'tiny' else None
    cases = {
        'Mean': ([python('m', E), R(f'mean({X})')], 'mean'), 'Median': ([python('sorted(v)[n//2] if n%2 else (sorted(v)[n//2-1]+sorted(v)[n//2])/2', E), R(f'median({X})')], 'median'),
        'Variance': ([python('c(2)*n/(n-1)', E), R(f'var({X})', digits=7 if kind == 'shifted' else 10)], 'variance'), 'StandardDeviation': ([sy('sqrt(c(2)*n/(n-1))'), R(f'sd({X})', digits=7 if kind == 'shifted' else 10)], 'standard deviation'),
        'Skewness': ([sy('c(3)/c(2)**Rational(3,2)'), python(f'scipy.stats.skew({P})', digits=6)], 'skewness'), 'Kurtosis': ([python('c(4)/c(2)**2', E), python(f'scipy.stats.kurtosis({P},fisher=False)', digits=6)], None),
        'MeanDeviation': ([python('sum(abs(x-m) for x in v)/n', E)], 'mean absolute deviation'), 'MedianDeviation': ([R(f'mad({X},constant=1)', digits=6 if kind == 'shifted' else 10), python(f'scipy.stats.median_abs_deviation({P})', digits=6 if kind == 'shifted' else 10)], None),
        'RootMeanSquare': ([sy('sqrt(sum(x*x for x in v)/n)'), R(f'sqrt(mean({X}^2))')], 'root mean square'), 'InterquartileRange': ([], None),
    }
    def room(f, v):
        """Machine numbers near 10^9 hold a mean to about 10^-7 only, and what is measured from the mean is no better than that."""
        slip = float(max(map(abs, v))) * 2.3e-16
        wide = float(max(v) - min(v)) or 1
        return {'MeanDeviation': slip, 'Skewness': 1e-14 + 8 * slip / wide, 'Kurtosis': 8 * slip / wide}.get(f, 0)
    for f, (judges, word) in cases.items():
        if judges:
            yield Case(f'{f}[{Q}]', judges, 'number', f'data, {f}')
            if kind in ('plain', 'huge', 'shifted', 'negative') and f != 'MedianDeviation':
                yield Case(f'{f}[{braces(v, dot)}]', judges, 'number', f'data, {f}, machine', rel=1e-9, abs=room(f, v))
        if word and W and r.random() < .5:
            yield Case(f'{word} of {W}', judges, 'number', 'data, words', page=True)
    if W:
        yield Case(f'population standard deviation of {W}', [sy('sqrt(c(2))'), python(f'np.std({P})', digits=7)], 'number', 'data, words', page=True, reading=None)
        yield Case(f'population variance of {W}', [python('c(2)', E), python(f'np.var({P})', digits=7)], 'number', 'data, words', page=True)
        w = [r.randint(0, 6) for _ in v]
        w[0] += 1
        yield Case(f'weighted average of {W} with weights {words(w)}', [python(f'sum(a*b for a,b in zip(v,{w}))/Fraction(sum({w}))', E), R(f'weighted.mean({X},c({",".join(map(str, w))}))')], 'number', 'data, words', page=True)
        yield Case(f'coefficient of variation of {W}', [sy('sqrt(c(2)*n/(n-1))/m'), R(f'sd({X})/mean({X})', digits=7)], 'number', 'data, words', page=True) if sum(v) > 0 else Case(f'sum of {W}', [python('sum(v)', E)], 'number', 'data, words', page=True)
    if min(v) > 0:
        yield Case(f'GeometricMean[{Q}]', [sympy(f'mp.exp(sum(mp.log(mpf(x.p)/x.q) for x in v)/n)', E.replace('Fraction(', 'Rational(')), python(f'scipy.stats.gmean({P})')], 'number', 'data, GeometricMean')
        yield Case(f'HarmonicMean[{Q}]', [python('n/sum(1/x for x in v)', E), python(f'scipy.stats.hmean({P})')], 'number', 'data, HarmonicMean')
    pr = F(r.randint(0, 20), 20)
    for plan, t in (('', 1), (', {{0, 0}, {1, 0}}', 1), (', {{0, 0}, {0, 1}}', 4), (', {{1/2, 0}, {0, 1}}', 5), (', {{0, 1}, {0, 1}}', 6), (', {{1, -1}, {0, 1}}', 7), (', {{1/3, 1/3}, {0, 1}}', 8), (', {{3/8, 1/4}, {0, 1}}', 9)):
        yield Case(f'Quantile[{Q}, {q(pr)}{plan}]', [R(f'unname(quantile({X},{p(pr)},type={t}))')] + ([python(f'np.quantile({P},{p(pr)},method="{ {1: "inverted_cdf", 4: "interpolated_inverted_cdf", 5: "hazen", 6: "weibull", 7: "linear", 8: "median_unbiased", 9: "normal_unbiased"}[t] }")')]), 'number', 'data, Quantile')
    yield Case(f'Quartiles[{Q}]', [R(f'unname(quantile({X},c(.25,.5,.75),type=5))'), python(f'np.quantile({P},[.25,.5,.75],method="hazen")')], 'list', 'data, Quartiles')
    yield Case(f'InterquartileRange[{Q}]', [R(f'IQR({X},type=5)', digits=6 if kind == 'shifted' else 10)], 'number', 'data, InterquartileRange')
    if W:
        pc = r.randint(0, 100)
        yield Case(f'{pc}th percentile of {W}', [python(f'np.percentile({P},{pc})'), R(f'unname(quantile({X},{pc}/100,type=7))')], 'number', 'data, percentile, words', page=True)
    k = r.randint(1, 5)
    yield Case(f'CentralMoment[{Q}, {k}]', [python(f'c({k})', E)], 'number', 'data, moments')
    yield Case(f'Moment[{Q}, {k}]', [python(f'sum(x**{k} for x in v)/n', E)], 'number', 'data, moments')
    yield Case(f'Standardize[{Q}]', [sy('[(x-m)/sqrt(c(2)*n/(n-1)) for x in v]'), R(f'as.vector(scale({X}))', digits=6)], 'list', 'data, Standardize', abs=1e-12)
    yield Case(f'Rescale[{Q}]', [python('[(x-min(v))/(max(v)-min(v)) for x in v]', E)], 'list', 'data, Rescale')
    yield Case(f'Commonest[{Q}]', [python('[x for x in dict.fromkeys(v) if v.count(x)==max(v.count(y) for y in v)]', E)], 'set', 'data, Commonest')
    yield Case(f'Entropy[{Q}]', [sympy('-sum(mpf(v.count(x))/n*mp.log(mpf(v.count(x))/n) for x in set(v))', E.replace('Fraction(', 'Rational(')), python(f'scipy.stats.entropy([v.count(x) for x in set(v)])', E)], 'number', 'data, Entropy', abs=1e-30)
    yield Case(f'TrimmedMean[{Q}, 1/5]', [R(f'mean({X},trim=.2)'), python(f'scipy.stats.trim_mean({P},0.2)')], 'number', 'data, TrimmedMean')
    w = r.randint(1, n)
    yield Case(f'MovingAverage[{Q}, {w}]', [python(f'[sum(v[i:i+{w}])/{w} for i in range(n-{w}+1)]', E)], 'list', 'data, MovingAverage')
    yield Case(f'Accumulate[{Q}]', [R(f'cumsum({X})')], 'list', 'data, Accumulate')
    lo, st = math.floor(min(v)), r.randint(1, 4)
    if kind in ('plain', 'ties', 'negative'):
        hi = lo + st * r.randint(2, 6)
        yield Case(f'BinCounts[{Q}, {{{lo}, {hi}, {st}}}]', [python(f'[sum(1 for x in v if {lo}+{st}*i<=x<{lo}+{st}*(i+1)) for i in range({(hi - lo) // st})]', E)], 'list', 'data, BinCounts')

def pairs(r):
    """Two columns: correlation and the line of least squares."""
    n = r.randint(3, 10)
    x = [F(t) for t in r.sample(range(-20, 40), n)] if r.random() < .8 else [F(r.randint(1, 4)) for _ in range(n - 1)] + [F(9)]
    a, b = r.randint(-9, 9), r.randint(-50, 50)
    y = [a * t + b + frac(r, -9, 9) for t in x]
    if len(set(y)) < 2:
        y[0] += 1
    X, Y, pts, PQ, WP = rvec(x), rvec(y), [[s, t] for s, t in zip(x, y)], pvec(x), ', '.join(f'({d(s)}, {d(t)})' for s, t in zip(x, y))
    S = f'x<-{X};y<-{Y}'
    E = f'x,y=[{",".join(e(t) for t in x)}],[{",".join(e(t) for t in y)}]\nn=len(x);mx=sum(x)/n;my=sum(y)/n\nsxy=sum((a-mx)*(b-my) for a,b in zip(x,y));sxx=sum((a-mx)**2 for a in x);syy=sum((b-my)**2 for b in y)'
    sq = lambda c: sympy(c, E.replace('Fraction(', 'Rational('))  # noqa: E731
    fit = f'LinearModelFit[{braces(pts)}, x, x]'
    yield Case(f'Covariance[{braces(x)}, {braces(y)}]', [python('sxy/(n-1)', E), R('cov(x,y)', S)], 'number', 'pairs, Covariance', abs=1e-13)
    yield Case(f'Correlation[{braces(x)}, {braces(y)}]', [sq('sxy/sqrt(sxx*syy)'), R('cor(x,y)', S)], 'number', 'pairs, Correlation', abs=1e-13)
    yield Case(f'correlation of {WP}', [sq('sxy/sqrt(sxx*syy)'), R('cor(x,y)', S)], 'number', 'pairs, words', page=True, abs=1e-13)
    yield Case(f'r squared of {WP}', [python('sxy**2/sxx/syy', E), R('cor(x,y)^2', S)], 'number', 'pairs, words', page=True, abs=1e-13)
    slope = [python('[sxy/sxx, my-sxy/sxx*mx]', E), R('unname(rev(coef(lm(y~x))))', S, digits=8)]
    yield Case(f'line of best fit for {WP}', slope, 'list', 'line, words', page=True, prepare=lambda v: [amount(t) for t in at('a', 'b')(v)], abs=1e-11)
    yield Case(f'Fit[{braces(pts)}, {{1, x}}, x]', [python('[my-sxy/sxx*mx + sxy/sxx*t for t in (0,1,-7)]', E)], 'function', 'line, Fit', points=['0', '1', '-7'], abs=1e-10)
    yield Case(f'{fit}["BestFitParameters"]', [python('[my-sxy/sxx*mx, sxy/sxx]', E), R('unname(coef(lm(y~x)))', S, digits=8)], 'list', 'line, parameters', abs=1e-11)
    sm = f'm = statsmodels().OLS(np.array({pvec(y)}), statsmodels().add_constant(np.array({PQ}))).fit()'
    for key, rc, py in (('RSquared', 'summary(lm(y~x))$r.squared', 'm.rsquared'), ('AdjustedRSquared', 'summary(lm(y~x))$adj.r.squared', 'm.rsquared_adj'), ('ParameterErrors', 'unname(summary(lm(y~x))$coefficients[,2])', 'm.bse'), ('ParameterTStatistics', 'unname(summary(lm(y~x))$coefficients[,3])', 'm.tvalues'),
                        ('ParameterPValues', 'unname(summary(lm(y~x))$coefficients[,4])', 'm.pvalues'), ('EstimatedVariance', 'summary(lm(y~x))$sigma^2', 'm.scale'), ('FitResiduals', 'unname(residuals(lm(y~x)))', 'm.resid'), ('ParameterConfidenceIntervals', 'unname(confint(lm(y~x)))', 'm.conf_int()'),
                        ('AIC', 'AIC(lm(y~x))', None), ('BIC', 'BIC(lm(y~x))', None), ('PredictedResponse', 'unname(fitted(lm(y~x)))', 'm.fittedvalues')):
        if n > 3:
            yield Case(f'{fit}["{key}"]', [R(rc, S, digits=7)] + ([python(py, sm, digits=7)] if py else []), 'list' if key.startswith(('Param', 'Fit', 'Pred')) else 'number', f'line, {key}', abs=1e-9 if key != 'ParameterPValues' else 1e-30, rel=1e-8)
    if n > 3:
        yield Case(f'SlopeError[{braces(pts)}]', [R('summary(lm(y~x))$coefficients[2,2]', S, digits=7)], 'number', 'line, SlopeError', prepare=lambda v: v.args[1] if isinstance(v, Call) and v.head == 'Around' else v, abs=1e-11)
        yield Case(f'SlopeInterval[{braces(pts)}]', [R('unname(confint(lm(y~x))[2,])', S, digits=7)], 'list', 'line, SlopeInterval', abs=1e-9)
    k = r.randint(2, 3)
    if n > k + 1 and len(set(x)) > k:
        poly = f'X=sympy.Matrix(n,{k + 1},lambda i,j:x[i]**j)\nc=(X.T*X).LUsolve(X.T*sympy.Matrix(y))'
        yield Case(f'Fit[{braces(pts)}, {{{", ".join(["1", "x", "x^2", "x^3"][:k + 1])}}}, x]', [sympy(f'[sum(c[j]*t**j for j in range({k + 1})) for t in (0,1,Rational(5,2))]', E.replace('Fraction(', 'Rational(').replace('\n', '\n', 1) + '\n' + poly)], 'function', 'curve, Fit', points=['0', '1', '5/2'], abs=1e-8, rel=1e-8)
    weights = [r.randint(1, 5) for _ in x]
    yield Case(f'weighted linear fit of {WP} with weights {", ".join(map(str, weights))}', [R(f'unname(rev(coef(lm(y~x,weights=c({",".join(map(str, weights))})))))', S, digits=8)], 'list', 'line with weights, words', page=True, prepare=lambda v: [amount(t) for t in at('a', 'b')(v)], abs=1e-11)

# ---- tests of hypotheses

def groups(r, k, low=3, high=8, ties=False):
    shift = [r.randint(0, 6) for _ in range(k)]
    return [[F(r.randint(1, 9) + s) if ties else F(r.randint(10, 99) + 10 * s, 10) for _ in range(r.randint(low, high))] for s in shift]

def spread(g):
    for v in g:
        if len(set(v)) == 1:
            v[0] += 1
    return g

def tests(r):
    a, b = spread(groups(r, 2, 3, 9))
    mu = F(r.randint(20, 90), 10)
    A, B, PA, PB, QA, QB = rvec(a), rvec(b), pvec(a), pvec(b), braces(a), braces(b)
    def both(ask, rcode, pcode, tag, only='', **o):
        """The figure of the test and its p. `rcode` is an htest in R, `pcode` a list [statistic, p] in Python."""
        
        for i, (key, rk) in enumerate((('Statistic', 'unname(t$statistic)'), ('P', 't$p.value'))):
            if only not in ('', key):
                continue
            j = ([R(rk, f't<-{rcode}', digits=8)] if rcode else []) + ([python(f'list({pcode})[{i}]', digits=8)] if pcode else [])
            yield Case(f'TestValue[{ask}, "{key}"]', j, 'number', f'{tag}, {key}', rel=1e-8, **{'abs': 1e-13 if key == 'Statistic' else 0, **o})
    side = r.choice(['two-sided', 'less', 'greater'])
    alt, sp = f'alternative="{side.replace("-", ".")}"', f'alternative="{side}"'
    yield from both(f'TTest[{{{QA}, {QB}}}, "{side}"]', f't.test({A},{B},{alt})', f'scipy.stats.ttest_ind({PA},{PB},equal_var=False,{sp})', 't test, Welch')
    yield from both(f'TTest[{QA}, {q(mu)}, "{side}"]', f't.test({A},mu={p(mu)},{alt})', f'scipy.stats.ttest_1samp({PA},{p(mu)},{sp})', 't test, one list')
    yield from both(f'PooledTTest[{{{QA}, {QB}}}, "{side}"]', f't.test({A},{B},var.equal=TRUE,{alt})', f'scipy.stats.ttest_ind({PA},{PB},{sp})', 't test, pooled')
    n = min(len(a), len(b))
    c, c2 = a[:n], b[:n]
    if len({s - t for s, t in zip(c, c2)}) > 1:
        yield from both(f'PairedTTest[{{{braces(c)}, {braces(c2)}}}, "{side}"]', f't.test({rvec(c)},{rvec(c2)},paired=TRUE,{alt})', f'scipy.stats.ttest_rel({pvec(c)},{pvec(c2)},{sp})', 't test, pairs')
    yield from both(f'VarianceTest[{{{QA}, {QB}}}, "{side}"]', f'var.test({A},{B},{alt})', None, 'F test')
    g = spread(groups(r, r.randint(3, 5), 2, 7))
    G, GP = 'list(' + ','.join(rvec(v) for v in g) + ')', ','.join(pvec(v) for v in g)
    stack = f'g<-{G};v<-unlist(g);f<-factor(rep(seq_along(g),lengths(g)))'
    for key, rk, i in (('Statistic', 'unname(t$statistic)', 0), ('P', 't$p.value', 1)):
        yield Case(f'TestValue[AnovaTest[{braces(g)}], "{key}"]', [R(rk, stack + ';t<-oneway.test(v~f,var.equal=TRUE)', digits=8), python(f'list(scipy.stats.f_oneway({GP}))[{i}]', digits=8)], 'number', f'anova, {key}', rel=1e-8)
        yield Case(f'TestValue[WelchAnovaTest[{braces(g)}], "{key}"]', [R(rk, stack + ';t<-oneway.test(v~f)', digits=8)], 'number', f'anova by Welch, {key}', rel=1e-8)
        ways = math.factorial(sum(map(len, g))) // math.prod(math.factorial(len(v)) for v in g)
        flat = [x for v in g for x in v]
        if i and ways <= 250_000:  # Quod counts these completely and says so; R and SciPy take the chi-square curve always
            yield Case(f'TestValue[KruskalWallisTest[{braces(g)}], "P"]', constant(counted([sum(2 * (w < v) + (w == v) for w in flat) + 1 for v in flat], [len(v) for v in g])), 'number', 'Kruskal-Wallis, P, counted', rel=1e-9)
            continue
        yield Case(f'TestValue[KruskalWallisTest[{braces(g)}], "{key}"]', [R(rk, stack + ';t<-kruskal.test(v,f)', digits=8), python(f'list(scipy.stats.kruskal({GP}))[{i}]', digits=8)], 'number', f'Kruskal-Wallis, {key}', rel=1e-8)
        yield Case(f'TestValue[LeveneTest[{braces(g)}], "{key}"]', [python(f'list(scipy.stats.levene({GP},center="median"))[{i}]', digits=8), R(('anova(lm(abs(v-ave(v,f,FUN=median))~f))$"F value"[1]', 'anova(lm(abs(v-ave(v,f,FUN=median))~f))$"Pr(>F)"[1]')[i], stack, digits=8)], 'number', f'Levene, {key}', rel=1e-8, abs=1e-12)
    gt = groups(r, 3, 4, 7, ties=True)
    if len({x for v in gt for x in v}) > 1:
        yield Case(f'TestValue[KruskalWallisTest[{braces(gt)}], "Statistic"]', [R(f'unname(kruskal.test(list({",".join(rvec(v) for v in gt)}))$statistic)'), python(f'scipy.stats.kruskal({",".join(pvec(v) for v in gt)})[0]')], 'number', 'Kruskal-Wallis, ties', rel=1e-8)
    n = r.randint(4, 8)
    fr = [[F(r.randint(1, 60)) for _ in range(n)] for _ in range(r.randint(3, 4))]
    yield from both(f'FriedmanTest[{braces(fr)}]', f'friedman.test(cbind({",".join(rvec(v) for v in fr)}))', f'scipy.stats.friedmanchisquare({",".join(pvec(v) for v in fr)})', 'Friedman', only='Statistic') if all(len({v[i] for v in fr}) == len(fr) for i in range(n)) else ()
    if all(len({v[i] for v in fr}) == len(fr) for i in range(n)) and math.factorial(len(fr)) ** (n - 1) > 250_000:
        yield Case(f'TestValue[FriedmanTest[{braces(fr)}], "P"]', R(f'friedman.test(cbind({",".join(rvec(v) for v in fr)}))$p.value'), 'number', 'Friedman, P', rel=1e-9)
    elif all(len({v[i] for v in fr}) == len(fr) for i in range(n)):
        yield Case(f'TestValue[FriedmanTest[{braces(fr)}], "P"]', python('Fraction(sum(c for s, c in all_.items() if far(s) >= far(seen)), sum(all_.values()))', f'''import itertools
d = {[[int(t) for t in v] for v in fr]}
k, n = len(d), len(d[0])
seen = [sum(sum(d[j][i] <= d[h][i] for j in range(k)) for i in range(n)) for h in range(k)]
far = lambda s: sum((2 * v - n * (k + 1)) ** 2 for v in s)
all_ = {{(0,) * k: 1}}
for _ in range(n):
    new = {{}}
    for s, c in all_.items():
        for t in itertools.permutations(range(1, k + 1)):
            key = tuple(a + b for a, b in zip(s, t))
            new[key] = new.get(key, 0) + c
    all_ = new'''), 'number', 'Friedman, P, counted', rel=1e-9)
    counts = [r.randint(5, 60) for _ in range(r.randint(3, 8))]
    yield from both(f'ChiSquareFitTest[{braces(counts)}]', f'chisq.test({rvec(counts)})', f'scipy.stats.chisquare({pvec(counts)})', 'chi square, equal shares')
    share = [r.randint(1, 9) for _ in counts]
    yield from both(f'ChiSquareFitTest[{braces(counts)}, {braces(share)}]', f'chisq.test({rvec(counts)},p={rvec(share)},rescale.p=TRUE)', None, 'chi square, given shares')
    t = [[r.randint(5, 40) for _ in range(r.choice([2, 3]))]]
    t += [[r.randint(5, 40) for _ in t[0]] for _ in range(r.randint(1, 3))]
    M = f'rbind({",".join(rvec(v) for v in t)})'
    yield from both(f'IndependenceTest[{braces(t)}]', f'chisq.test({M},correct=FALSE)', f'scipy.stats.chi2_contingency({t},correction=False)[:2]', 'chi square, table')
    f = [[r.randint(0, 12) for _ in range(2)] for _ in range(2)]
    f[0][0] += 1
    f[1][1] += 1
    yield Case(f'TestValue[FisherExactTest[{braces(f)}, "{side}"], "P"]', [R(f'fisher.test(rbind({rvec(f[0])},{rvec(f[1])}),{alt})$p.value'), python(f'scipy.stats.fisher_exact({f},{sp})[1]')], 'number', 'Fisher', rel=1e-9)
    x, y = r.randint(0, 30), r.randint(1, 30)
    yield Case(f'TestValue[McNemarTest[{{{{{r.randint(1, 50)}, {x}}}, {{{y}, {r.randint(1, 50)}}}}}], "P"]', [R(f'binom.test({x},{x + y})$p.value'), python(f'scipy.stats.binomtest({x},{x + y}).pvalue')], 'number', 'McNemar', rel=1e-9)
    n = r.choice([10, 20, 50, 200, 1000])
    k, pr = r.randint(0, n), F(r.randint(1, 19), 20)
    yield Case(f'TestValue[BinomialTest[{{{k}, {n}}}, {q(pr)}, "{side}"], "P"]', [R(f'binom.test({k},{n},{p(pr)},{alt})$p.value', digits=8), python(f'scipy.stats.binomtest({k},{n},{p(pr)},{sp}).pvalue', digits=8)], 'number', 'binomial test', rel=1e-9, abs=1e-14)
    n1, n2 = r.randint(50, 5000), r.randint(50, 5000)
    k1, k2 = r.randint(1, n1 // 5 + 1), r.randint(1, n2 // 5 + 1)
    if min(k1 + k2, n1 + n2 - k1 - k2) * min(n1, n2) >= 5 * (n1 + n2):
        yield from both(f'TwoSharesTest[{{{k1}, {n1}}}, {{{k2}, {n2}}}]', None, f'(lambda s: (({k1}/{n1}-{k2}/{n2})/s, 2*scipy.stats.norm.sf(abs({k1}/{n1}-{k2}/{n2})/s)))(np.sqrt(({k1}+{k2})/({n1}+{n2})*(1-({k1}+{k2})/({n1}+{n2}))*(1/{n1}+1/{n2})))', 'two shares')
        yield Case(f'TestValue[TwoSharesTest[{{{k1}, {n1}}}, {{{k2}, {n2}}}], "P"]', [R(f'prop.test(c({k1},{k2}),c({n1},{n2}),correct=FALSE)$p.value', digits=8)], 'number', 'two shares, R', rel=1e-8, abs=1e-15)
    else:  # the normal curve is no good for so few: Quod counts after Fisher then, and says so
        yield Case(f'TestValue[TwoSharesTest[{{{k1}, {n1}}}, {{{k2}, {n2}}}], "P"]', [R(f'fisher.test(rbind(c({k1},{n1 - k1}),c({k2},{n2 - k2})))$p.value', digits=8), python(f'scipy.stats.fisher_exact([[{k1},{n1 - k1}],[{k2},{n2 - k2}]])[1]', digits=8)], 'number', 'two shares, few', rel=1e-8)
    yield Case(f'TestValue[TwoCountsTest[{k1}, {k2}], "P"]', [R(f'binom.test({k1},{k1 + k2})$p.value', digits=8)], 'number', 'two counts', rel=1e-8)
    a2, b2 = [F(v, 10) for v in r.sample(range(10, 90), r.randint(3, 8))], [F(v, 10) + F(1, 20) for v in r.sample(range(20, 120), r.randint(3, 8))]
    yield Case(f'TestValue[MannWhitneyTest[{{{braces(a2)}, {braces(b2)}}}, "{side}"], "P"]', [R(f'wilcox.test({rvec(a2)},{rvec(b2)},exact=TRUE,{alt})$p.value'), python(f'scipy.stats.mannwhitneyu({pvec(a2)},{pvec(b2)},method="exact",{sp}).pvalue')], 'number', 'Mann-Whitney', rel=1e-9)
    t1, t2 = [[F(r.randint(1, 6) + s) for _ in range(r.randint(3, 6))] for s in (0, 2)]
    deal = f'''import itertools
a, b = {[int(v) for v in t1]}, {[int(v) for v in t2]}
every = a + b
rank = [sum(w < v for w in every) + (sum(w == v for w in every) + 1) / 2 for v in every]
mid = len(a) * (len(every) + 1) / 2
seen = abs(sum(rank[:len(a)]) - mid)
all_ = [abs(sum(c) - mid) for c in itertools.combinations(rank, len(a))]'''
    yield Case(f'TestValue[MannWhitneyTest[{{{braces(t1)}, {braces(t2)}}}], "P"]', [python('Fraction(sum(v >= seen - 1e-9 for v in all_), len(all_))', deal)], 'number', 'Mann-Whitney, ties', rel=1e-9)
    mean = deal.replace('rank = [sum(w < v for w in every) + (sum(w == v for w in every) + 1) / 2 for v in every]', 'rank = every').replace('mid = len(a) * (len(every) + 1) / 2', 'mid = len(a) * sum(every) / len(every)')
    yield Case(f'TestValue[PermutationTest[{{{braces(t1)}, {braces(t2)}}}], "P"]', [python('Fraction(sum(v >= seen - 1e-9 for v in all_), len(all_))', mean)], 'number', 'permutation test', rel=1e-9)
    diff = [F(r.choice([-1, 1, 1]) * v, 10) for v in r.sample(range(1, 60), r.randint(4, 10))]
    yield Case(f'TestValue[SignedRankTest[{{{braces(diff)}, {braces([0] * len(diff))}}}, "{side}"], "P"]', [R(f'wilcox.test({rvec(diff)},exact=TRUE,{alt})$p.value'), python(f'scipy.stats.wilcoxon({pvec(diff)},method="exact",{sp}).pvalue')], 'number', 'signed ranks', rel=1e-9)
    x = [F(v) for v in r.sample(range(100), r.randint(4, 9))]
    y = [F(v) for v in r.sample(range(100), len(x))]
    xy = f'{{{braces(x)}, {braces(y)}}}'
    for key, i, rk in (('Estimate', 0, 'unname(t$estimate)'), ('P', 1, 't$p.value')):
        yield Case(f'TestValue[CorrelationTest[{xy}], "{key}"]', [R(rk, f't<-cor.test({rvec(x)},{rvec(y)})', digits=8), python(f'scipy.stats.pearsonr({pvec(x)},{pvec(y)})[{i}]', digits=8)], 'number', f'correlation test, {key}', rel=1e-8, abs=1e-14)
        yield Case(f'TestValue[SpearmanRankTest[{xy}], "{key}"]', [R(rk, f't<-cor.test({rvec(x)},{rvec(y)},method="spearman",exact=TRUE)', digits=8)] + ([python('scipy.stats.spearmanr(%s,%s)[0]' % (pvec(x), pvec(y)))] if not i else []), 'number', f'Spearman, {key}', rel=1e-8, abs=1e-14)
        yield Case(f'TestValue[KendallTauTest[{xy}], "{key}"]', [R(rk, f't<-cor.test({rvec(x)},{rvec(y)},method="kendall",exact=TRUE)', digits=8), python(f'scipy.stats.kendalltau({pvec(x)},{pvec(y)},method="exact")[{i}]')], 'number', f'Kendall, {key}', rel=1e-8, abs=1e-14)
    s = [F(r.randint(1, 200), 10) ** r.choice([1, 1, 2]) for _ in range(r.choice([3, 4, 5, 8, 11, 12, 20, 40]))]
    if len(set(s)) > 2:
        yield from both(f'ShapiroWilkTest[{braces(s)}]', f'shapiro.test({rvec(s)})', f'scipy.stats.shapiro({pvec(s)})', 'Shapiro-Wilk')
    yield from both(f'KolmogorovSmirnovTest[{{{braces(a2)}, {braces(b2)}}}]', f'ks.test({rvec(a2)},{rvec(b2)},exact=TRUE)', f'scipy.stats.ks_2samp({pvec(a2)},{pvec(b2)},method="exact")', 'Kolmogorov-Smirnov')
    eff, n, lv = F(r.randint(1, 15), 10), r.randint(3, 120), r.choice([F(1, 20), F(1, 100)])
    yield Case(f'PowerOfTest[{q(eff)}, {n}, {q(lv)}]', [R(f'power.t.test(n={n},delta={p(eff)},sd=1,sig.level={p(lv)},strict=TRUE)$power', digits=7)], 'number', 'power', rel=1e-8)
    yield Case(f'SampleSizeForMeans[{q(eff)}, 4/5, {q(lv)}]', [R(f'ceiling(power.t.test(power=.8,delta={p(eff)},sd=1,sig.level={p(lv)},strict=TRUE,tol=1e-9)$n)')], 'number', 'sample size', prepare=at('in each of two groups'))
    pv = [F(r.randint(1, 200), 1000) for _ in range(r.randint(2, 7))]
    yield Case(f'bonferroni {words(pv)}', [R(f'p.adjust({rvec(pv)},"bonferroni")')], 'list', 'many p values, words', page=True, prepare=lambda v: next(c[3] for c in v.args[0] if c[0] == 'Bonferroni'), rel=1e-9)
    for name, rc in (('welch t test', f't.test({A},{B})$p.value'), ('t test with equal variances', f't.test({A},{B},var.equal=TRUE)$p.value'), ('mann whitney', None)):
        if rc:
            yield Case(f'{name} {words(a)} and {words(b)}', R(rc, digits=8), 'number', 'tests, words', page=True, prepare=at('P'), rel=1e-8)
    yield Case(f'95% confidence interval for the mean of {words(a)}', lambda v: R(f'as.vector(t.test({A})$conf.int)', digits=8, post=lambda j: v if interval(v, j) is True else show(j)), 'text', 'interval, words', page=True)

def interval(v, j):
    """"5.38044 to 6.35289": every digit that stands there is right."""
    got = re.findall(r'-?\d+(?:\.\d+)?', str(v) if isinstance(v, str) else show(v))
    if len(got) != 2:
        return False, f'no two numbers in {v}'
    for g, w in zip(got, j):
        unit = F(1, 10 ** len(g.partition('.')[2]))
        if abs(F(g) - w.re) > unit * F(501, 1000):
            return False, f'{g} is not {float(w.re)}'
    return True

# ---- counting

def counting(r):
    n, k = r.randint(0, 60), r.randint(0, 20)
    yield Case(f'Binomial[{n}, {k}]', [python(f'math.comb({n},{k})', 'import math'), gp(f'binomial({n},{k})')], 'number', 'count, Binomial', exact=True)
    yield Case(f'Binomial[{-n - 1}, {k}]', [gp(f'binomial({-n - 1},{k})')], 'number', 'count, Binomial below zero', exact=True)
    yield Case(f'StirlingS1[{n}, {k}]', [gp(f'stirling({n},{k},1)'), python(f'flint.fmpz.stirling_s1({n},{k})')], 'number', 'count, StirlingS1', exact=True)
    yield Case(f'StirlingS2[{n}, {k}]', [gp(f'stirling({n},{k},2)'), python(f'flint.fmpz.stirling_s2({n},{k})')], 'number', 'count, StirlingS2', exact=True)
    yield Case(f'BellB[{n}]', [gp(f'sum(k=0,{n},stirling({n},k,2))'), python(f'flint.fmpz.bell_number({n})')], 'number', 'count, BellB', exact=True)
    yield Case(f'PartitionsP[{n * k}]', [gp(f'numbpart({n * k})'), sympy(f'sympy.functions.combinatorial.numbers.partition({n * k})')], 'number', 'count, PartitionsP', exact=True)
    yield Case(f'PartitionsQ[{n}]', [gp(f'polcoeff(prod(j=1,{n},1+x^j,1+O(x^{n + 1})),{n})'), sympy(f'sympy.Poly(sympy.prod([1+x**j for j in range(1,{n}+1)]) if {n} else sympy.Integer(1),x).coeff_monomial(x**{n})', timeout=40)], 'number', 'count, PartitionsQ', exact=True)
    yield Case(f'Subfactorial[{n}]', [python(f'sum((-1)**i*math.factorial({n})//math.factorial(i) for i in range({n}+1))', 'import math')], 'number', 'count, Subfactorial', exact=True)
    yield Case(f'CatalanNumber[{n}]', [python(f'math.comb(2*{n},{n})//({n}+1)', 'import math')], 'number', 'count, CatalanNumber', exact=True)
    parts = [r.randint(0, 12) for _ in range(r.randint(2, 5))]
    yield Case(f'Multinomial[{", ".join(map(str, parts))}]', [python(f'math.factorial({sum(parts)})//math.prod(map(math.factorial,{parts}))', 'import math')], 'number', 'count, Multinomial', exact=True)
    n, k = r.randint(2, 20), r.randint(1, 8)
    k = min(n, k)
    w = lambda ask, truth, *more: Case(ask, [constant(truth), *more], 'number', 'count, words', page=True, exact=True)  # noqa: E731
    yield w(f'how many ways to choose {k} people from {n}', math.comb(n, k), gp(f'binomial({n},{k})'))
    yield w(f'how many ways can {k} people sit on {n} chairs', math.perm(n, k))
    yield w(f'how many ways can {n} people sit around a round table', math.factorial(n - 1))
    yield w(f'derangements of {n}', round(math.factorial(n) / math.e) if n < 15 else sum((-1) ** i * math.factorial(n) // math.factorial(i) for i in range(n + 1)))
    word = r.choice(['MISSISSIPPI', 'BANANA', 'TENNESSEE', 'STATISTICS', 'AARDVARK', 'NOON', 'BOOKKEEPER', 'ONION', 'PEPPER', 'COMMITTEE', 'ZZZ', 'LEVEL'])
    many = math.factorial(len(word))
    for c in set(word):
        many //= math.factorial(word.count(c))
    yield w(f'arrangements of the word {word}', many)
    yield w(f'how many ways to choose {k} donuts from {n} kinds with repetition allowed', math.comb(n + k - 1, k))
    yield w(f'how many ways can {n} people sit in a row if 2 of them must sit together', 2 * math.factorial(n - 1))
    yield w(f'how many ways can {n + 1} people sit in a row if 2 of them refuse to sit together', math.factorial(n + 1) - 2 * math.factorial(n))
    b, g = r.randint(1, 9), r.randint(1, 9)
    yield w(f'how many ways can {b} boys and {g} girls sit in a row if no two girls sit next to each other', math.factorial(b) * math.perm(b + 1, g))
    k2 = r.randint(2, 6)
    lo = r.randint(1, k2)
    yield w(f'how many committees of {k2} from {b} men and {g} women with at least {lo} women', sum(math.comb(g, i) * math.comb(b, k2 - i) for i in range(lo, k2 + 1)))
    dg = r.randint(2, 6)
    yield w(f'how many {dg} digit numbers with different digits', 9 * math.perm(9, dg - 1))
    yield w(f'how many even {dg} digit numbers with different digits', sum(1 for v in range(10 ** (dg - 1), 10 ** dg, 2) if len(set(str(v))) == dg) if dg < 6 else 68880)
    t = r.randint(1, 9)
    yield w(f'how many {dg} digit numbers contain the digit {t}', 9 * 10 ** (dg - 1) - 8 * 9 ** (dg - 1))
    top, a, b = r.randint(10, 3000), r.randint(2, 15), r.randint(2, 15)
    yield w(f'how many numbers up to {top} are divisible by {a} or {b}', sum(1 for v in range(1, top + 1) if not v % a or not v % b))
    yield w(f'how many numbers up to {top} are divisible by both {a} and {b}', top // math.lcm(a, b))
    yield w(f'how many numbers from 1 to {top} are divisible by neither {a} nor {b}', sum(1 for v in range(1, top + 1) if v % a and v % b))
    coins = sorted(r.sample([1, 2, 3, 5, 7, 10, 20, 25, 50], r.randint(2, 5)))
    total = r.randint(5, 200)
    ways = [1] + [0] * total
    for c in coins:
        for v in range(c, total + 1):
            ways[v] += ways[v - c]
    yield Case(f'ChangeWays[{total}, {braces(coins)}]', [constant(ways[total]), gp(f'polcoeff(1/({"*".join(f"(1-x^{c})" for c in coins)})+O(x^{total + 1}),{total})')], 'number', 'count, ChangeWays', exact=True)
    x, y = r.randint(1, 9), r.randint(1, 9)
    yield w(f'how many paths from (0,0) to ({x},{y})', math.comb(x + y, x))
    bx, by = r.randint(0, x), r.randint(0, y)
    if (bx, by) not in ((0, 0), (x, y)):
        yield w(f'how many paths from (0,0) to ({x},{y}) avoiding ({bx},{by})', math.comb(x + y, x) - math.comb(bx + by, bx) * math.comb(x + y - bx - by, x - bx))
    st = r.randint(1, 40)
    yield w(f'how many ways to climb {st} stairs taking 1 or 2 steps', fib(st + 1))
    yield w(f'how many ways to tile a 2 by {st} board with dominoes', fib(st + 1))
    s, per = r.choice([(2, 3), (2, 5), (3, 2), (3, 4), (4, 3), (2, 1), (5, 2)])
    yield w(f'how many ways to split {s * per} people into {s} teams', math.factorial(s * per) // math.factorial(per) ** s // math.factorial(s))
    c, k3 = r.randint(0, 25), r.randint(2, 6)
    yield w(f'how many ways to give {c} identical candies to {k3} children', math.comb(c + k3 - 1, k3 - 1))
    yield w(f'how many ways to put {c} identical balls into {k3} boxes with at least one each', math.comb(c - 1, k3 - 1) if c else 0)
    yield w(f'number of partitions of {c + 1} into at most {k3} parts', atmost(c + 1, k3))
    hs = r.randint(2, 200)
    yield w(f'{hs * (hs - 1) // 2} handshakes at a party, how many people were there', hs)

def fib(n):
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a

def atmost(n, k):
    w = [1] + [0] * n
    for c in range(1, k + 1):
        for v in range(c, n + 1):
            w[v] += w[v - c]
    return w[n]

# ---- graphs

def graphs(r):
    n = r.randint(2, 8)
    pairs_ = [(a, b) for a in range(1, n + 1) for b in range(a + 1, n + 1)]
    chosen = sorted(r.sample(pairs_, r.randint(1, len(pairs_))))
    seen = sorted({v for t in chosen for v in t})
    w = {t: r.randint(1, 20) for t in chosen}
    G, W = f'Graph[{braces(chosen)}]', f'Graph[{braces([[*t, w[t]] for t in chosen])}]'
    NX = f'g=nx.Graph();g.add_weighted_edges_from({[(*t, w[t]) for t in chosen]})'
    DENSE = f'import scipy.sparse.csgraph as cs\nm=np.zeros(({n + 1},{n + 1}))\nfor a,b,c in {[(*t, w[t]) for t in chosen]}: m[a,b]=m[b,a]=c'
    plain = ', '.join(f'{a}-{b}' for a, b in chosen)
    heavy = ', '.join(f'{"ABCDEFGH"[a - 1]}-{"ABCDEFGH"[b - 1]} {w[a, b]}' for a, b in chosen)
    whole_ = len(seen) > 1 and connected(chosen)
    for key, code, kind in (('ConnectedQ', 'nx.is_connected(g)', 'bool'), ('BipartiteGraphQ', 'nx.is_bipartite(g)', 'bool'), ('PlanarGraphQ', 'nx.check_planarity(g)[0]', 'bool'), ('TreeGraphQ', 'nx.is_tree(g)', 'bool'), ('EulerianGraphQ', 'nx.is_eulerian(g)', 'bool'),
                            ('OneLineQ', 'nx.has_eulerian_path(g)', 'bool'), ('CutVertices', 'sorted(nx.articulation_points(g))', 'set'), ('ComponentCount', 'nx.number_connected_components(g)', 'number')):
        yield Case(f'{key}[{G}]', python(code, NX), kind, f'graph, {key}')
    yield Case(f'BridgeEdges[{G}]', python('[sorted(t) for t in nx.bridges(g)]', NX), 'set', 'graph, BridgeEdges')
    yield Case(f'ConnectedComponents[{G}]', python('sorted(sorted(c) for c in nx.connected_components(g))', NX), 'check', 'graph, ConnectedComponents', check=lambda v, j: sorted(sorted(int(t.re) for t in c) for c in v) == [[int(t.re) for t in c] for c in j])
    brute = f'''import itertools
vs = {seen}
es = {chosen}
def fits(k):
    def go(i, c):
        if i == len(vs): return True
        return any(go(i + 1, {{**c, vs[i]: h}}) for h in range(min(k, i + 1)) if all(c.get(a if b == vs[i] else b) != h for a, b in es if vs[i] in (a, b)))
    return go(0, {{}})'''
    yield Case(f'ChromaticNumber[{G}]', python('next(k for k in range(1, 20) if fits(k))', brute), 'number', 'graph, ChromaticNumber')
    if len(chosen) > 1:
        yield Case(f'how many colours do I need for {plain}', python('next(k for k in range(1, 20) if fits(k))', brute), 'number', 'graph, words', page=True)
    # Counted from the ways to split the corners into groups without a line inside: few colours alone would only give zeros
    split = f"""bad={{frozenset(e) for e in {chosen}}}
ways=[0]*{len(seen) + 1}
def go(rest,groups):
    if not rest:
        ways[len(groups)]+=1
        return
    for w in range(len(groups)):
        if all(frozenset((rest[0],b)) not in bad for b in groups[w]):
            go(rest[1:],[*groups[:w],[*groups[w],rest[0]],*groups[w+1:]])
    go(rest[1:],[*groups,[rest[0]]])
go({list(seen)},[])"""
    yield Case(f'ChromaticPolynomial[{G}, x]', python('[sum(w*math.perm(k,i) for i,w in enumerate(ways)) for k in (1,2,3,4,6,7,9,12)]', 'import math\n' + split), 'function', 'graph, ChromaticPolynomial', points=['1', '2', '3', '4', '6', '7', '9', '12'])
    yield Case(f'FindClique[{G}]', python('[max(map(len,nx.find_cliques(g))), [sorted(t) for t in g.edges]]', NX), 'check', 'graph, FindClique', check=lambda v, j: len(v) == int(j[0].re) and all(sorted((int(a.re), int(b.re))) in [[int(x.re) for x in t] for t in j[1]] for i, a in enumerate(v) for b in v[:i]))
    yield Case(f'FindVertexCover[{G}]', python(f'min(len(c) for k in range({n}+1) for c in itertools.combinations({seen},k) if all(a in c or b in c for a,b in {chosen}))', 'import itertools'), 'check', 'graph, FindVertexCover', check=lambda v, j: len(v) == int(j.re) and all(a in [int(t.re) for t in v] or b in [int(t.re) for t in v] for a, b in chosen))
    lap = f'm=matrix({n},{n});' + ''.join(f'm[{a},{b}]-=1;m[{b},{a}]-=1;m[{a},{a}]+=1;m[{b},{b}]+=1;' for a, b in chosen)
    if seen == list(range(1, n + 1)):
        yield Case(f'SpanningTreeCount[{G}]', [gp(f'({lap}matdet(matrix({n - 1},{n - 1},i,j,m[i,j])))'), python('round(nx.number_of_spanning_trees(g))', NX)], 'number', 'graph, SpanningTreeCount')
    yield Case(f'HamiltonianGraphQ[{G}]', python(f'len(vs) > 2 and any(all(tuple(sorted(t)) in es for t in zip(c, c[1:] + c[:1])) for c in itertools.permutations(vs) if c[0] == vs[0])', brute), 'bool', 'graph, HamiltonianGraphQ')
    yield Case(f'HamiltonianCycleCount[{G}]', python(f'sum(all(tuple(sorted(t)) in es for t in zip(c, c[1:] + c[:1])) for c in itertools.permutations(vs) if c[0] == vs[0])//2 if len(vs) > 2 else 0', brute), 'number', 'graph, HamiltonianCycleCount')
    yield Case(f'BetweennessCentrality[{G}]', python('[v for _,v in sorted(nx.betweenness_centrality(g,normalized=False).items())]', NX), 'list', 'graph, BetweennessCentrality', prepare=lambda v: [b for _, b in sorted(((int(t.args[0].re), t.args[1]) for t in v), key=lambda t: t[0])], rel=1e-9, abs=1e-12)
    yield Case(f'DegreeSequence[{G}]', python('sorted((k for _,k in g.degree()),reverse=True)', NX), 'list', 'graph, DegreeSequence')
    if whole_:
        yield Case(f'GraphDiameter[{G}]', python('nx.diameter(g)', NX), 'number', 'graph, GraphDiameter')
        tree = [python('sum(d["weight"] for *_,d in nx.minimum_spanning_edges(g))', NX), python('cs.minimum_spanning_tree(m).sum()', DENSE)]
        yield Case(f'FindSpanningTree[{W}]', tree, 'number', 'graph, FindSpanningTree', prepare=lambda v: Num(sum(t[2].re for t in v.args[1])))
        if len(chosen) > 1:
            yield Case(f'length of the minimum spanning tree of {heavy}', tree, 'number', 'graph, words', page=True)
    a, b = r.choice(seen), r.choice(seen)
    far = [python(f'nx.dijkstra_path_length(g,{a},{b})', NX), python(f'cs.dijkstra(m)[{a},{b}]', DENSE)] if reach(chosen, a, b) else [constant(Sym('Infinity'))]
    yield Case(f'GraphDistance[{W}, {a}, {b}]', far, 'number', 'graph, GraphDistance')
    if whole_:
        yield Case(f'FindShortestPath[{W}, {a}, {b}]', far, 'check', 'graph, FindShortestPath', check=lambda v, j, w=w: along([int(t.re) for t in v], w) == j.re and bool(v) and (int(v[0].re), int(v[-1].re)) == (a, b))
        if a != b and len(chosen) > 1:
            na, nb = 'ABCDEFGH'[a - 1], 'ABCDEFGH'[b - 1]
            yield Case(f'shortest path from {na} to {nb} with {heavy}', far, 'check', 'graph, words', page=True, check=lambda v, j, w=w: along(['ABCDEFGH'.index(getattr(t, 'name', t)) + 1 for t in v], w) == j.re)
    # one-way streets
    arrows = [(a, b) if r.random() < .6 else (b, a) for a, b in chosen]
    if n > 2:
        arrows += [(b, a) for a, b in r.sample(arrows, r.randint(0, len(arrows) // 2))]
    cap = {t: r.randint(1, 15) for t in arrows}
    D = f'Graph[{{{", ".join(f"{{{a} -> {b}, {c}}}" for (a, b), c in cap.items())}}}]'
    U = f'Graph[{{{", ".join(f"{a} -> {b}" for a, b in cap)}}}]'
    DX = f'g=nx.DiGraph()\nfor a,b,c in {[(*t, c) for t, c in cap.items()]}: g.add_edge(a,b,weight=c,capacity=c)'
    if a != b:
        flow = [python(f'nx.maximum_flow_value(g,{a},{b})', DX), python(f'maximum_flow(csr_matrix(m),{a},{b}).flow_value', f'from scipy.sparse import csr_matrix\nfrom scipy.sparse.csgraph import maximum_flow\nm=np.zeros(({n + 1},{n + 1}),dtype=np.int32)\nfor a,b,c in {[(*t, c) for t, c in cap.items()]}: m[a,b]=c')]
        yield Case(f'FindMaximumFlow[{D}, {a}, {b}]', flow, 'number', 'graph, FindMaximumFlow')
        say = ', '.join(f'{"stuvwxyz"[i - 1]}->{"stuvwxyz"[j - 1]} {c}' for (i, j), c in cap.items())
        if len(cap) > 1:
            yield Case(f'maximum flow from {"stuvwxyz"[a - 1]} to {"stuvwxyz"[b - 1]} in {say}', flow, 'number', 'graph, words', page=True)
    yield Case(f'GraphDistances[{D}, {a}]', python(f'[[v, nx.dijkstra_path_length(g,{a},v)] for v in sorted(nx.descendants(g,{a})|{{{a}}})]', DX), 'set', 'graph, GraphDistances', prepare=lambda v: [t for t in rows(v) if not isinstance(t[1], Sym)])
    yield Case(f'PageRankCentrality[{U}, 17/20]', python('[v for _,v in sorted(nx.pagerank(g,alpha=.85,tol=1e-14,max_iter=1000,weight=None).items())]', DX, digits=8), 'list', 'graph, PageRankCentrality', prepare=lambda v: [b for _, b in sorted(((int(t.args[0].re), t.args[1]) for t in v), key=lambda t: t[0])], rel=1e-7)
    yield Case(f'ConnectedComponents[{U}]', python('sorted(sorted(c) for c in nx.strongly_connected_components(g))', DX), 'check', 'graph, strong components', check=lambda v, j: sorted(sorted(int(t.re) for t in c) for c in v) == [[int(t.re) for t in c] for c in j])
    yield Case(f'TopologicalSort[{U}]', python('nx.is_directed_acyclic_graph(g)', DX), 'check', 'graph, TopologicalSort', check=lambda v, j: in_order([int(t.re) for t in v], cap))
    k = r.randint(4, 6)
    full = {(a, b): r.randint(5, 60) for a in range(1, k + 1) for b in range(a + 1, k + 1)}
    yield Case(f'FindShortestTour[Graph[{braces([[*t, c] for t, c in full.items()])}]]', python(f'min(sum(l[a][b] for a,b in zip((1,)+c,c+(1,))) for c in itertools.permutations(range(2,{k + 1})))', f'import itertools\ng=nx.Graph();g.add_weighted_edges_from({[(*t, c) for t, c in full.items()]})\nl=dict(nx.all_pairs_dijkstra_path_length(g))'), 'check', 'graph, FindShortestTour', check=lambda v, j: round_trip(v, full, k) == j.re)
    deg = [r.randint(0, 6) for _ in range(r.randint(3, 8))]
    yield Case(f'GraphicalSequenceQ[{braces(deg)}]', python(f'nx.is_graphical({deg})', ''), 'bool', 'graph, GraphicalSequenceQ')

def counted(ranks, sizes):
    """How likely the H of Kruskal and Wallis is at least as large as seen, over every way to deal the ranks (twice the rank, as whole numbers)."""
    end = {((0,) * len(sizes), (0,) * len(sizes)): 1}
    for v in ranks:
        new = {}
        for (n, t), c in end.items():
            for i in range(len(sizes)):
                if n[i] < sizes[i]:
                    key = n[:i] + (n[i] + 1,) + n[i + 1:], t[:i] + (t[i] + v,) + t[i + 1:]
                    new[key] = new.get(key, 0) + c
        end = new
    at, seen = 0, []
    for k in sizes:
        seen.append(sum(ranks[at:at + k]))
        at += k
    h = lambda t: sum(F(a * a, k) for a, k in zip(t, sizes))  # noqa: E731
    return F(sum(c for (_, t), c in end.items() if h(t) >= h(seen)), sum(end.values()))

def near_to(edges, a):
    found = {a}
    while True:
        more = {v for t in edges if found & set(t) for v in t} - found
        if not more:
            return found
        found |= more

def reach(edges, a, b):
    return b in near_to(edges, a)

def connected(edges):
    return near_to(edges, edges[0][0]) == {v for t in edges for v in t}

def in_order(v, arrows):
    return sorted(v) == sorted({t for a in arrows for t in a}) and all(v.index(x) < v.index(y) for x, y in arrows)

def along(path, w):
    """How long a path is; None if it uses an edge that is not there."""
    try:
        return sum(w.get((a, b), w.get((b, a))) for a, b in zip(path, path[1:]))
    except TypeError:
        return None

def round_trip(v, w, k):
    """The length of a round trip {length, {1, .., 1}} through k places; None if it is not what it says."""
    way = [int(t.re) for t in v[1]]
    return v[0].re if way[0] == way[-1] and set(way) == set(range(1, k + 1)) and along(way, w) == v[0].re else None

# ---- units: how Quod says it, how GNU units says it, how Pint says it

UNITS = [
    [('m', 'm', 'meter'), ('km', 'km', 'kilometer'), ('miles', 'mile', 'mile'), ('feet', 'ft', 'foot'), ('inches', 'inch', 'inch'), ('yards', 'yard', 'yard'), ('nautical miles', 'nauticalmile', 'nautical_mile'), ('light years', 'lightyear', 'light_year'), ('angstroms', 'angstrom', 'angstrom'), ('furlongs', 'furlong', 'furlong'), ('fathoms', 'fathom', 'fathom'), ('parsecs', 'parsec', 'parsec'), ('au', 'au', 'astronomical_unit'), ('nm', 'nm', 'nanometer'), ('mils', 'mil', 'mil')],
    [('kg', 'kg', 'kilogram'), ('g', 'g', 'gram'), ('pounds', 'lb', 'pound'), ('ounces', 'oz', 'ounce'), ('stone', 'stone', 'stone'), ('grains', 'grain', 'grain'), ('carats', 'carat', 'carat'), ('tonnes', 'tonne', 'metric_ton'), ('short tons', 'shortton', 'short_ton'), ('long tons', 'longton', 'long_ton'), ('troy ounces', 'troyounce', 'troy_ounce'), ('slugs', 'slug', 'slug'), ('mg', 'mg', 'milligram')],
    [('liters', 'liter', 'liter'), ('ml', 'ml', 'milliliter'), ('gallons', 'gallon', 'gallon'), ('uk gallons', 'brgallon', 'imperial_gallon'), ('cups', 'cup', 'cup'), ('pints', 'pint', 'pint'), ('quarts', 'quart', 'quart'), ('tablespoons', 'tablespoon', 'tablespoon'), ('teaspoons', 'teaspoon', 'teaspoon'), ('fluid ounces', 'floz', 'fluid_ounce'), ('cubic feet', 'ft^3', 'foot**3'), ('cubic inches', 'in^3', 'inch**3'), ('m^3', 'm^3', 'meter**3'), ('barrels of oil', 'oilbarrel', 'oil_barrel')],
    [('m^2', 'm^2', 'meter**2'), ('acres', 'acre', 'foot**2*43560'), ('hectares', 'hectare', 'hectare'), ('square feet', 'ft^2', 'foot**2'), ('square miles', 'mile^2', 'mile**2'), ('square inches', 'in^2', 'inch**2'), ('square yards', 'yard^2', 'yard**2'), ('km^2', 'km^2', 'kilometer**2')],
    [('km/h', 'km/hr', 'kilometer/hour'), ('m/s', 'm/s', 'meter/second'), ('mph', 'mile/hr', 'mile/hour'), ('knots', 'knot', 'knot'), ('ft/s', 'ft/s', 'foot/second')],
    [('J', 'J', 'joule'), ('kWh', 'kWh', 'kilowatt_hour'), ('kcal', 'kcal', 'kilocalorie'), ('eV', 'eV', 'electron_volt'), ('ergs', 'erg', 'erg'), ('foot pounds', 'ft lbf', 'foot_pound'), ('MJ', 'MJ', 'megajoule'), ('BTU', '(2.326*453.59237 J)', '')],
    [('Pa', 'Pa', 'pascal'), ('bar', 'bar', 'bar'), ('atm', 'atm', 'standard_atmosphere'), ('psi', 'psi', 'psi'), ('mmHg', 'mmHg', 'mmHg'), ('torr', 'torr', 'torr'), ('kPa', 'kPa', 'kilopascal'), ('mbar', 'mbar', 'millibar')],
    [('W', 'W', 'watt'), ('kW', 'kW', 'kilowatt'), ('hp', 'hp', 'horsepower'), ('metric horsepower', 'metrichorsepower', 'metric_horsepower')],
    [('seconds', 's', 'second'), ('minutes', 'min', 'minute'), ('hours', 'hr', 'hour'), ('days', 'day', 'day'), ('weeks', 'week', 'week'), ('ms', 'ms', 'millisecond'), ('fortnights', 'fortnight', 'fortnight')],
    [('degrees', 'deg', 'degree'), ('radians', 'radian', 'radian'), ('arcminutes', 'arcmin', 'arcminute'), ('arcseconds', 'arcsec', 'arcsecond'), ('gradians', 'grade', 'grade')],
    [('N', 'N', 'newton'), ('lbf', 'lbf', 'pound_force'), ('dyn', 'dyne', 'dyne'), ('kN', 'kN', 'kilonewton'), ('kgf', 'kgf', 'kilogram_force')],
    [('bytes', 'byte', 'byte'), ('bits', 'bit', 'bit'), ('KB', 'kilobyte', 'kilobyte'), ('MB', 'megabyte', 'megabyte'), ('GB', 'gigabyte', 'gigabyte'), ('GiB', 'gibibyte', 'gibibyte'), ('MiB', 'mebibyte', 'mebibyte'), ('TB', 'terabyte', 'terabyte')],
]

UK = {'gallons': ('brgallon', 'imperial_gallon'), 'quarts': ('brquart', 'imperial_quart'), 'pints': ('brpint', 'imperial_pint'), 'fluid ounces': ('brfloz', 'imperial_fluid_ounce')}

def measures(r):
    for family in UNITS:
        (qa, ua, pa), (qb, ub, pb) = r.sample(family, 2)
        if 'uk gallons' in (qa, qb):  # beside a British measure the others with two sizes are British as well, and Quod says so
            (ua, pa), (ub, pb) = (UK.get(n, (u, t)) for n, u, t in ((qa, ua, pa), (qb, ub, pb)))
        v = r.choice([F(r.randint(1, 500)), F(r.randint(1, 9999), 100), F(r.randint(1, 99), 10 ** 6), F(r.randint(1, 99) * 10 ** 8)])
        judges = [python(f'pint.UnitRegistry().Quantity({p(v)},"{pa}").to("{pb}").magnitude', digits=9)] if pa and pb else []  # the BTU of both programs is rounded to 1055.056 J, so it is written out
        judges.append(units(f'{d(v)} {ua} -> {ub}', digits=9))
        yield Case(f'{d(v)} {qa} in {qb}', judges, 'number', 'units, words', page=True, prepare=amount)
        if family is not UNITS[9]:
            yield Case(f'UnitConvert[Quantity[{q(v)}, "{qa}"], "{qb}"]', judges, 'number', 'units, UnitConvert', prepare=amount)
    t, scales = F(r.randint(-4000, 9000), 10), {'C': ('tempC', lambda k: k - F(27315, 100), lambda c: c + F(27315, 100)), 'F': ('tempF', lambda k: k * F(9, 5) - F(45967, 100), lambda f: (f + F(45967, 100)) * F(5, 9)), 'K': ('tempK', lambda k: k, lambda k: k)}
    a, b = r.sample(list(scales), 2)
    k = scales[a][2](t)
    name = {'C': 'celsius', 'F': 'fahrenheit', 'K': 'kelvin'}
    if k >= 0:
        yield Case(f'{d(t)} {name[a]} in {name[b]}', [constant(scales[b][1](k)), units(f'{scales[a][0]}({d(t)}) -> {scales[b][0]}', digits=9)], 'number', 'temperature, words', page=True, prepare=amount, abs=1e-10)
    a, b = F(r.randint(1, 99)), F(r.randint(1, 99))
    yield Case(f'{a} ft {b % 12} in in cm', [constant((a * 12 + b % 12) * F(254, 100))], 'number', 'units, two parts', page=True, prepare=amount)
    yield Case(f'{a} mpg in l/100km', [constant(F(3785411784, 10 ** 9) * 100 / (a * F(1609344, 10 ** 6))), units(f'1|{a} gallon/mile -> liter/(100 km)', digits=9)], 'number', 'units, fuel', page=True, prepare=amount)
    yield Case(f'how many seconds in {a} weeks', [constant(a * 604800)], 'number', 'units, how many', page=True, prepare=amount)
    yield Case(f'{a} km/h times {b} minutes in m', [constant(a * b * F(1000, 60))], 'number', 'units, product', page=True, prepare=amount)

# ---- days

DAYS = 'Monday Tuesday Wednesday Thursday Friday Saturday Sunday'.split()

def dates(r):
    D = datetime.date
    a, b = (D.fromordinal(r.randint(D(1600, 1, 1).toordinal(), D(2400, 12, 31).toordinal())) for _ in range(2))
    leap = D(r.choice([1600, 1904, 2000, 2024, 2096, 2400]), 2, 29)
    a = r.choice([a, a, leap, D(r.randint(1700, 2300), 12, 31), D(r.randint(1700, 2300), 1, 1)])
    A, B = f'as.Date("{a.isoformat()}")', f'as.Date("{b.isoformat()}")'
    yield Case(f'what day of the week is {spoken(a)}', [constant(DAYS[a.weekday()]), R(f'c("Monday","Tuesday","Wednesday","Thursday","Friday","Saturday","Sunday")[as.integer(format({A},"%u"))]')], 'text', 'date, weekday', page=True, prepare=str_)
    yield Case(f'DayName[{dated(a)}]', constant(DAYS[a.weekday()]), 'text', 'date, DayName', prepare=str_)
    yield Case(f'days between {spoken(a)} and {spoken(b)}', [constant(abs((b - a).days)), R(f'abs(as.integer({B}-{A}))')], 'number', 'date, days between', page=True, prepare=amount)
    yield Case(f'DateDifference[{dated(a)}, {dated(b)}]', constant((b - a).days), 'number', 'date, DateDifference', prepare=amount)
    n = r.choice([r.randint(-1000, 1000), r.randint(-60000, 60000)])
    yield Case(f'DatePlus[{dated(a)}, {n}]', [constant((a + datetime.timedelta(n)).isoformat()), R(f'format({A}+({n}))')], 'text', 'date, DatePlus', prepare=day)
    yield Case(f'{abs(n)} days {"after" if n >= 0 else "before"} {spoken(a)}', constant((a + datetime.timedelta(n)).isoformat()), 'text', 'date, words', page=True, prepare=day)
    w = r.randint(1, 300)
    yield Case(f'{w} weeks after {spoken(a)}', constant((a + datetime.timedelta(7 * w)).isoformat()), 'text', 'date, words', page=True, prepare=day)
    mo = r.randint(1, 30)
    yield Case(f'{mo} months after {spoken(a)}', [python(f'str((datetime.date({a.year},{a.month},{a.day})+relativedelta(months={mo})).isoformat())', 'import datetime\nfrom dateutil.relativedelta import relativedelta')], 'text', 'date, months', page=True, prepare=day)
    yield Case(f'{mo} years after {spoken(a)}', [python(f'str((datetime.date({a.year},{a.month},{a.day})+relativedelta(years={mo})).isoformat())', 'import datetime\nfrom dateutil.relativedelta import relativedelta')], 'text', 'date, years', page=True, prepare=day)
    yield Case(f'IsoWeek[{dated(a)}]', [constant(a.isocalendar()[1]), R(f'as.integer(format({A},"%V"))')], 'number', 'date, week')
    yield Case(f'day number of {spoken(a)}', [constant(a.timetuple().tm_yday), R(f'as.integer(format({A},"%j"))')], 'number', 'date, day of the year', page=True)
    yield Case(f'WeeksInYear[{a.year}]', constant(D(a.year, 12, 28).isocalendar()[1]), 'number', 'date, WeeksInYear', prepare=at('numbered weeks (ISO 8601)'))
    yield Case(f'LeapYearQ[{a.year // 100 * 100}]', constant(a.year // 100 % 4 == 0), 'bool', 'date, leap')
    y = r.randint(1583, 2499)
    yield Case(f'when is easter {y}', [python(f'str(easter({y}).isoformat())', 'from dateutil.easter import easter')], 'text', 'date, Easter', page=True, prepare=day)
    yield Case(f'OrthodoxEaster[{y}]', [python(f'str(easter({y},2).isoformat())', 'from dateutil.easter import easter')], 'text', 'date, Easter of the east', prepare=day)
    wd, mth, nth = r.randrange(7), r.randint(1, 12), r.randint(1, 4)
    first = D(y, mth, 1)
    yield Case(f'{["first", "second", "third", "fourth"][nth - 1]} {DAYS[wd].lower()} of {MONTHS[mth - 1].lower()} {y}', constant((first + datetime.timedelta((wd - first.weekday()) % 7 + 7 * nth - 7)).isoformat()), 'text', 'date, nth weekday', page=True, prepare=day)
    last = (D(y + mth // 12, mth % 12 + 1, 1) - datetime.timedelta(1))
    yield Case(f'last {DAYS[wd].lower()} in {MONTHS[mth - 1].lower()} {y}', constant((last - datetime.timedelta((last.weekday() - wd) % 7)).isoformat()), 'text', 'date, last weekday', page=True, prepare=day)
    c = a + datetime.timedelta(r.randint(0, 800))
    yield Case(f'WorkingDays[{dated(a)}, {dated(c)}]', [constant(sum(1 for i in range((c - a).days + 1) if (a + datetime.timedelta(i)).weekday() < 5)), python(f'np.busday_count("{a.isoformat()}","{(c + datetime.timedelta(1)).isoformat()}")')], 'number', 'date, WorkingDays')
    k = r.randint(1, 300)
    yield Case(f'{k} working days after {spoken(a)}', python(f'str(np.busday_offset(np.busday_offset("{a.isoformat()}",0,roll="backward"),{k}))'), 'text', 'date, working days after', page=True, prepare=day)
    h, mi = r.randint(0, 23), r.randint(0, 59)
    yield Case(f'UnixTime[DateObject[{{{a.year}, {a.month}, {a.day}, {h}, {mi}, 0}}]]', [constant(int(datetime.datetime(a.year, a.month, a.day, h, mi, tzinfo=datetime.timezone.utc).timestamp())), R(f'as.numeric(as.POSIXct("{a.isoformat()} {h:02d}:{mi:02d}:00",tz="UTC"))')], 'number', 'date, UnixTime')
    yield Case(f'JulianDate[{dated(a)}]', constant(a.toordinal() + F(17214245, 10)), 'number', 'date, JulianDate', prepare=amount)
    yield Case(f'{spoken(a)} in the hebrew calendar', constant(hebrew(a)), 'text', 'date, Hebrew', page=True, prepare=loose)
    yield Case(f'{spoken(a)} in the islamic calendar', constant(islamic(a)), 'text', 'date, Islamic', page=True, prepare=loose)
    j = julian(a)
    yield Case(f'{spoken(a)} in the julian calendar', constant(f'{j[2]} {MONTHS[j[1] - 1]} {j[0]}'), 'text', 'date, Julian', page=True, prepare=loose)
    yield Case(f'{spoken(a)} in the coptic calendar', constant(coptic(a)), 'text', 'date, Coptic', page=True, prepare=loose)
    born = D(r.randint(1900, 2020), r.randint(1, 12), r.randint(1, 28))
    on = D.fromordinal(r.randint(born.toordinal(), D(2120, 1, 1).toordinal()))
    yield Case(f'AgeOn[{dated(born)}, {dated(on)}]', constant(on.year - born.year - ((on.month, on.day) < (born.month, born.day))), 'number', 'date, AgeOn', prepare=lambda v: rules(v).get('years', amount(v)) if rules(v) else amount(v))
    s, t = r.randrange(1440), r.randrange(1440)
    clock = lambda v: f'{v // 60}:{v % 60:02d}'  # noqa: E731
    yield Case(f'hours between {clock(min(s, t))} and {clock(max(s, t))}', constant(F(abs(s - t), 60)), 'number', 'clock, between', page=True, prepare=hours)
    yield Case(f'angle between the hands of a clock at {clock(s % 720 + 60 if s % 720 + 60 < 780 else s % 720)}', constant(hands(s % 720 + 60 if s % 720 + 60 < 780 else s % 720)), 'number', 'clock, hands', page=True, prepare=lambda v: amount(rules(v).get('between the hands', v)) if rules(v) else amount(v))

def hands(t):
    w = abs(F(t % 720, 2) - 6 * (t % 60)) % 360
    return min(w, 360 - w)

def hours(v):
    """Quantity[8.5, "h"], or hours and minutes in a list."""
    if isinstance(v, Call) and v.head == 'Quantity':
        by = {'h': 1, 'hours': 1, 'min': F(1, 60), 'minutes': F(1, 60), 's': F(1, 3600)}.get(v.args[1])
        if by is None:
            raise Unreadable(f'no time in {show(v)}')
        return Num(v.args[0].re * by, 0, v.args[0].ere * by, 0, v.args[0].dec)
    return v

def str_(v):
    return v if isinstance(v, str) else getattr(v, 'name', show(v))

def loose(v):
    """A day of another calendar without marks that are written in several ways."""
    if isinstance(v, Call) and v.head == 'DateObject':
        y, mo, dd = (int(t.re) for t in v.args[0][:3])
        return f'{dd} {MONTHS[mo - 1]} {y}'
    return str_(v)

def hebrew(t):
    """By the reckoning with the mean new moon: 29 days 12 hours 793 parts, and the four postponements."""
    def start(y):
        months = (235 * y - 234) // 19
        parts = 12084 + 13753 * months
        n = months * 29 + parts // 25920
        return n + (3 * (n + 1) % 7 < 3)
    def new_year(y):
        a, b, c = start(y - 1), start(y), start(y + 1)
        return b + (2 if c - b == 356 else 1 if b - a == 382 else 0) - 1373427
    o = t.toordinal()
    y = t.year + 3761
    while new_year(y) > o:
        y -= 1
    length = new_year(y + 1) - new_year(y)
    leap = (7 * y + 1) % 19 < 7
    names = ['Tishri', 'Heshvan', 'Kislev', 'Tevet', 'Shevat', *(['Adar I', 'Adar II'] if leap else ['Adar']), 'Nisan', 'Iyar', 'Sivan', 'Tammuz', 'Av', 'Elul']
    days = [30, 30 if length % 10 == 5 else 29, 29 if length % 10 == 3 else 30, 29, 30, *([30, 29] if leap else [29]), 30, 29, 30, 29, 30, 29]
    left = o - new_year(y)
    for name, k in zip(names, days):
        if left < k:
            return f'{left + 1} {name} {y}'
        left -= k

def islamic(t):
    """The reckoned calendar: eleven leap years in thirty, from 16 July 622 of the Julian calendar."""
    left = t.toordinal() - 227015
    y = (30 * left + 10646) // 10631
    left -= (y - 1) * 354 + (3 + 11 * y) // 30
    names = ['Muharram', 'Safar', 'Rabi al-Awwal', 'Rabi al-Thani', 'Jumada al-Awwal', 'Jumada al-Thani', 'Rajab', 'Shaban', 'Ramadan', 'Shawwal', 'Dhu al-Qadah', 'Dhu al-Hijjah']
    for i, name in enumerate(names):
        k = 29 + (i % 2 == 0)
        if left < k or i == 11:
            return f'{left + 1} {name} {y} AH'
        left -= k

def coptic(t):
    """Twelve months of 30 days and a short one, from 29 August 284 of the Julian calendar."""
    n = t.toordinal() - 103605
    y = (4 * n + 1463) // 1461
    n -= 365 * (y - 1) + y // 4
    return f'{n % 30 + 1} {["Thout", "Paopi", "Hathor", "Koiak", "Tobi", "Meshir", "Paremhat", "Parmouti", "Pashons", "Paoni", "Epip", "Mesori", "Nesi"][n // 30]} {y}'

def julian(t):
    """By the days since 1 March of the year -1 before the leap day comes."""
    c = t.toordinal() + 1721425 + 32082
    y = (4 * c + 3) // 1461
    c -= 1461 * y // 4
    k = (5 * c + 2) // 153
    return y - 4800 + k // 10, k + 3 - 12 * (k // 10), c - (153 * k + 2) // 5 + 1

# ---- percentages and money

def money(r):
    a, b, pc, p2 = F(r.randint(1, 90000), 100), F(r.randint(1, 90000), 100), F(r.randint(1, 2500), r.choice([10, 100])), F(r.randint(1, 99))
    w = lambda ask, truth, tag='percent, words', **o: Case(ask, constant(truth), 'number', tag, page=True, prepare=percent, **o)  # noqa: E731
    yield w(f'{d(pc)}% of {d(a)}', a * pc / 100)
    yield w(f'increase {d(a)} by {d(pc)}%', a * (1 + pc / 100))
    yield w(f'decrease {d(a)} by {p2}%', a * (1 - p2 / 100))
    yield w(f'{d(a)} + {d(pc)}%', a * (1 + pc / 100))
    yield w(f'{d(a)} is {d(pc)}% of what', a / pc * 100)
    yield w(f'{d(a)} is what percent of {d(b)}', a / b)
    yield w(f'percent change from {d(a)} to {d(b)}', (b - a) / a)
    yield w(f'{d(a)} increased by {p2}% and then decreased by {p2}%', a * (1 - (p2 / 100) ** 2))
    yield w(f'{p2}% off {d(a)} and then another 10% off', a * (1 - p2 / 100) * F(9, 10))
    yield Case(f'net price from {d(a)} gross with {p2}% vat', constant(a / (1 + p2 / 100)), 'check', 'percent, tax', page=True, prepare=at('without tax'), check=lambda v, j: shown(v, j, F(1, 100)))
    yield w(f'what was the price before a {p2}% discount if it is now {d(a)}', a / (1 - p2 / 100))
    yield Case(f'{p2}% tip on {d(a)}', constant(a * p2 / 100), 'number', 'percent, tip', page=True)
    P, rate, n, per = F(r.randint(1, 500) * 100), F(r.randint(1, 180), 10), r.randint(1, 30), r.choice([('yearly', 1), ('monthly', 12), ('quarterly', 4), ('daily', 365), ('semiannually', 2), ('weekly', 52)])
    i = rate / 100
    grow = [python(f'{P}*(1+{e(i)}/{per[1]})**({n}*{per[1]})'), R(f'{P}*(1+{p(i)}/{per[1]})^({n}*{per[1]})', digits=9)]
    yield Case(f'{P} at {d(rate)}% for {n} years, compounded {per[0]}', grow, 'number', 'interest, compound', page=True)
    yield Case(f'{P} at {d(rate)}% for {n} years, compounded {per[0]}', grow, 'check', 'interest, compound, cents', page=True, part='decimal' if (P * (1 + i / per[1]) ** (n * per[1]) * 100).denominator > 1 else 'value', check=lambda v, j: abs(v.re - j.re) <= F(1, 200))
    yield Case(f'{P} at {d(rate)}% for {n} years, compounded continuously', sympy(f'{P}*mp.exp({m(i)}*{n})'), 'number', 'interest, continuous', page=True)
    yield w(f'simple interest on {P} at {d(rate)}% for {n} years', P * i * n, 'interest, simple')
    yield w(f'simple interest on {P} at {d(rate)}% for {n} months', P * i * n / 12, 'interest, simple')
    pay = [python(f'(lambda i, n: {P}*i/(1-(1+i)**-n))({e(i / 12)},{12 * n})'), R(f'{P}*{p(i / 12)}/(1-(1+{p(i / 12)})^(-{12 * n}))', digits=8)]
    yield Case(f'monthly payment on a {P} loan at {d(rate)}% for {n} years', pay, 'number', 'loan, payment', page=True)
    yield Case(f'effective rate of {d(rate)}% compounded {per[0]}', python(f'(1+{e(i)}/{per[1]})**{per[1]}-1'), 'check', 'interest, effective rate', page=True, prepare=percent, check=lambda v, j: shown(v, j, F(1, 10 ** 6)))
    yield Case(f'present value of {P} in {n} years at {d(rate)}%', python(f'{P}/(1+{e(i)})**{n}'), 'number', 'interest, present value', page=True)
    yield Case(f'how long to double money at {d(rate)}%', sympy(f'mp.log(2)/mp.log(1+{m(i)})'), 'number', 'interest, doubling', page=True, prepare=amount)
    yield Case(f'compound annual growth rate from {d(a)} to {d(b)} in {n} years', sympy(f'({m(b)}/{m(a)})**(mpf(1)/{n})-1'), 'number', 'interest, growth rate', page=True, prepare=percent)
    flow = [-r.randint(500, 2000), *(r.randint(50, 900) for _ in range(r.randint(2, 7)))]
    yield Case(f'net present value of {", ".join(map(str, flow))} at {d(rate)}%', python(f'sum(c/(1+{e(i)})**k for k,c in enumerate({flow}))'), 'number', 'cash, NPV', page=True)
    yield Case(f'internal rate of return of {", ".join(map(str, flow))}', [sympy(f'mp.findroot(lambda t: sum(c/(1+t)**k for k,c in enumerate({flow})),(mpf(-999)/1000,mpf(50)),solver="anderson",tol=1e-60,maxsteps=500)', digits=20), R(f'uniroot(function(t) sum(c({",".join(map(str, flow))})/(1+t)^(0:{len(flow) - 1})),c(-.9,50),tol=1e-14)$root', digits=9)], 'number', 'cash, IRR', page=True, prepare=percent, rel=1e-9, abs=1e-11)
    cost, sell = F(r.randint(1, 90)), F(r.randint(91, 200))
    yield Case(f'buy at {cost} sell at {sell} margin and markup', constant([(sell - cost) / sell, (sell - cost) / cost]), 'check', 'cash, margin', page=True, check=lambda v, j: len(v) == 2 and all(shown(a, b, F(1, 10 ** 4)) for a, b in zip(v, j)), prepare=lambda v: [percent(t) for t in at('margin', 'markup')(v)])

# ---- belief, reliability, control charts, more of tests and lines

def more(r):
    n, k, a, b = r.randint(1, 200), 0, r.randint(1, 5), r.randint(1, 5)
    k = r.choice([0, n, r.randint(0, n)])
    lo = F(r.randint(1, 19), 20)
    yield Case(f'BeliefValue[ShareBelief[{{{k}, {n}}}, {{{a}, {b}}}], "95% interval"]', [R(f'qbeta(c(.025,.975),{a + k},{b + n - k})'), python(f'scipy.stats.beta.ppf([.025,.975],{a + k},{b + n - k})')], 'list', 'belief, interval', rel=1e-9)
    yield Case(f'ShareSure[{{{k}, {n}}}, {{{q(lo)}, 1}}, {{{a}, {b}}}]', [sympy(f'mp.betainc({b + n - k},{a + k},0,1-{m(lo)},regularized=True)'), R(f'pbeta({p(lo)},{a + k},{b + n - k},lower=F)', post=some)], 'number', 'belief, above')
    yield Case(f'NextShare[{{{k}, {n}}}, {{{a}, {b}}}]', constant(F(a + k, a + b + n)), 'number', 'belief, next', exact=True)
    t, j = r.randint(1, 8), r.randint(0, 8)
    j = min(t, j)
    yield Case(f'NextTries[{{{k}, {n}}}, {{{j}, Infinity}}, {t}, {{{a}, {b}}}]', python(f'sum(math.comb({t},i)*Fraction(f({a + k}+i)*f({b + n - k}+{t}-i)*f({a + b + n}),f({a + b + n + t})*f({a + k})*f({b + n - k})) for i in range({j},{t}+1))', 'import math\nf=lambda v: math.factorial(v-1)'), 'number', 'belief, next tries', exact=True)
    n2 = r.randint(1, 200)
    k2 = r.randint(0, n2)
    yield Case(f'probability that B beats A: {k} of {n} vs {k2} of {n2}', [python(f'scipy.integrate.quad(lambda t: scipy.stats.beta.pdf(t,{k2 + 1},{n2 - k2 + 1})*scipy.stats.beta.cdf(t,{k + 1},{n - k + 1}),0,1,points=[{(k2 + 1) / (n2 + 2)},{(k + 1) / (n + 2)}],limit=500,epsabs=1e-13,epsrel=1e-12)[0]', digits=7)], 'number', 'belief, which is better', page=True, prepare=at('B is better'), rel=1e-7, abs=1e-12)
    pr, f = F(r.randint(1, 99), 100), F(r.randint(1, 400), 4)
    yield Case(f'BayesOdds[{q(pr)}, {q(f)}]', constant(pr * f / (pr * f + 1 - pr)), 'number', 'belief, odds', exact=True)
    m0, s0, m1, s1 = r.randint(50, 150), r.randint(1, 30), r.randint(50, 150), r.randint(1, 30)
    mid = F(m0 * s1 ** 2 + m1 * s0 ** 2, s0 ** 2 + s1 ** 2)
    yield Case(f'prior {m0} ± {s0}, measured {m1} ± {s1}', [R(f'c({p(mid)},1/sqrt(1/{s0}^2+1/{s1}^2),qnorm(.025,{p(mid)},1/sqrt(1/{s0}^2+1/{s1}^2)))')], 'list', 'belief, two values', page=True, prepare=lambda v: [*at('average', 'standard deviation')(v), at('95% interval')(v)[0]], rel=1e-9)
    counts = [r.randint(0, 20) for _ in range(r.randint(1, 5))]
    yield Case(f'BeliefValue[CountBelief[{braces(counts)}, {{{a}, {b}}}], "95% interval"]', [R(f'qgamma(c(.025,.975),{a + sum(counts)},{b + len(counts)})')], 'list', 'belief, counts', rel=1e-9) if len(counts) > 1 else Case(f'BayesOdds[1/2, {a}]', constant(F(a, a + 1)), 'number', 'belief, odds')
    seen, top = r.randint(3, 8), r.randint(10, 300)
    yield Case(f'german tank problem {seen} seen, largest {top}', python(f'next(n for n in itertools.count({top}) if 1-Fraction(math.comb({top}-1,{seen}-1),math.comb(n,{seen}-1)) >= Fraction(95,100))', 'import itertools,math'), 'number', 'belief, largest number', page=True, prepare=at('95% of the chance up to'))
    need, parts, good = r.randint(1, 5), r.randint(5, 9), F(r.randint(50, 99), 100)
    yield Case(f'SpareReliability[{need}, {parts}, {q(good)}]', [python(f'sum(math.comb({parts},i)*{e(good)}**i*{e(1 - good)}**({parts}-i) for i in range({need},{parts}+1))', 'import math'), R(f'pbinom({need}-1,{parts},{p(good)},lower=F)')], 'number', 'reliability, spare parts', exact=True)
    sh, sc, t = frac(r, 1, 5, (2, 4)), r.randint(100, 9000), r.randint(10, 9000)
    yield Case(f'WeibullSurvival[{t}, {q(sh)}, {sc}]', [sympy(f'mp.exp(-(mpf({t})/{sc})**{m(sh)})'), R(f'pweibull({t},{p(sh)},{sc},lower=F)', post=some)], 'number', 'reliability, Weibull')
    yield Case(f'WeibullLife[{q(sh)}, {sc}, {q(pr)}]', [R(f'qweibull({p(pr)},{p(sh)},{sc})'), sympy(f'{sc}*(-mp.log(1-{m(pr)}))**(1/{m(sh)})')], 'number', 'reliability, life')
    lot, bad, many, ok = r.randint(50, 900), r.randint(1, 20), r.randint(5, 50), r.randint(0, 3)
    yield Case(f'AcceptanceChance[{many}, {ok}, {q(F(bad, 100))}, 0]', [constant(sum(math.comb(many, i) * F(bad, 100) ** i * F(100 - bad, 100) ** (many - i) for i in range(ok + 1))), R(f'pbinom({ok},{many},{p(F(bad, 100))})')], 'number', 'lots, acceptance')
    yield Case(f'AcceptanceChance[{many}, {ok}, {q(F(bad, 50))}, 100]', [constant(F(sum(math.comb(2 * bad, i) * math.comb(100 - 2 * bad, many - i) for i in range(ok + 1)), math.comb(100, many))), R(f'phyper({ok},{2 * bad},{100 - 2 * bad},{many})')], 'number', 'lots, acceptance')
    worst = math.ceil(F(lot * bad, 100))
    yield Case(f'how many parts should i check from a batch of {lot} with {bad}% defective and 95% confidence', python(f'next(k for k in range(1,{lot}+1) if Fraction(math.comb({lot - worst},k),math.comb({lot},k)) <= Fraction(5,100))', 'import math'), 'number', 'lots, sample', page=True, prepare=at('sample'))
    yield Case(f'i checked {many} pieces and found no defect', [R(f'1-.05^(1/{many})'), R(f'binom.test(0,{many},conf.level=.9)$conf.int[2]')], 'number', 'lots, no fault', page=True, prepare=at('at most'), rel=1e-9)
    mu, sd, l, h = r.randint(10, 20), F(r.randint(1, 30), 10), r.randint(1, 9), r.randint(21, 30)
    yield Case(f'cpk with mean {mu}, sd {d(sd)} and limits {l} and {h}', [R(f'c(({h}-{l})/6/{p(sd)},min({h}-{mu},{mu}-{l})/3/{p(sd)},pnorm({l},{mu},{p(sd)})+pnorm({h},{mu},{p(sd)},lower=F))')], 'list', 'process, capability', page=True, prepare=at('Cp', 'Cpk', 'share outside'), rel=1e-9, abs=1e-25)
    g = r.randint(2, 10)
    yield Case(f'control limits for an x-bar chart with mean 50, mean range 4 and samples of {g}', [R(f'50+c(-1,1)*3*4/integrate(function(t) 1-pnorm(t)^{g}-pnorm(t,lower=F)^{g},-Inf,Inf,rel.tol=1e-12)$value/sqrt({g})', digits=8), R(f'50+c(-1,1)*3*4/integrate(function(q) ptukey(q,{g},Inf,lower=F),0,30,rel.tol=1e-10)$value/sqrt({g})', digits=6)], 'list', 'process, limits', page=True, prepare=at('lower limit', 'upper limit'), rel=1e-8)
    c = r.randint(1, 5000)
    yield Case(f'my process has {c} defects per 1000000 units, what sigma level is that', R(f'qnorm({c}/1e6,lower=F)'), 'number', 'process, sigma level', page=True, prepare=at('without it'), rel=1e-9)
    # tests from figures, and smaller tests
    m0, m1, s0, s1, n1, n2 = r.randint(50, 60), r.randint(50, 60), r.randint(1, 9), r.randint(1, 9), r.randint(3, 60), r.randint(3, 60)
    if m0 != m1:
        yield Case(f'TestValue[TTestSummary[{{{m0}, {s0}, {n1}}}, {{{m1}, {s1}, {n2}}}], "P"]', python(f'scipy.stats.ttest_ind_from_stats({m0},{s0},{n1},{m1},{s1},{n2},equal_var=False).pvalue', digits=8), 'number', 't test from figures', rel=1e-8)
    yield Case(f'TestValue[ZTest[{m0}, {m1}, {s0}, {n1}], "P"]', [sympy(f'mp.erfc(abs(mpf({m0}-{m1}))*mp.sqrt({n1})/{s0}/mp.sqrt(2))'), R(f'2*pnorm(-abs({m0}-{m1})*sqrt({n1})/{s0})')], 'number', 'z test')
    c, n = F(r.randint(-99, 99), 100), r.randint(4, 100)
    yield Case(f'TestValue[CorrelationTest[{q(c)}, {n}], "P"]', [R(f'2*pt(-abs({p(c)})*sqrt({n - 2}/(1-{p(c)}^2)),{n - 2})'), sympy(f'mp.betainc(mpf({n - 2})/2,mpf(1)/2,0,1-{m(c)}**2,regularized=True)')], 'number', 'correlation test from r')
    row = [r.randint(0, 1) for _ in range(r.randint(4, 14))]
    if len(set(row)) == 2:
        n1, n2 = row.count(0), row.count(1)
        runs = f"import itertools\nruns=lambda v: 1+sum(a!=b for a,b in zip(v,v[1:]))\nn={len(row)}\nall_=[runs([1 if i in c else 0 for i in range(n)]) for c in itertools.combinations(range(n),{n2})]\nseen=runs({row})"
        yield Case(f'TestValue[RunsTest[{braces(row)}], "P"]', python('min(1,Fraction(2*min(sum(v>=seen for v in all_),sum(v<=seen for v in all_)),len(all_)))', runs), 'number', 'runs test', rel=1e-9)
    v = [F(r.randint(1, 99)) for _ in range(r.randint(3, 15))]
    if len(set(v)) > 2:
        yield Case(f'TestValue[GrubbsTest[{braces(v)}], "P"]', R('G<-max(abs(x-mean(x)))/sd(x);t<-sqrt(G^2*n*(n-2)/((n-1)^2-n*G^2));min(1,2*n*pt(t,n-2,lower=F))', f'x<-{rvec(v)};n<-length(x)', digits=7), 'number', 'outlier test', rel=1e-7)
    up, down = r.randint(0, 20), r.randint(1, 20)
    yield Case(f'TestValue[SignTest[{{{braces([2] * up + [0] * down)}, {braces([1] * (up + down))}}}], "P"]', R(f'binom.test({up},{up + down})$p.value'), 'number', 'sign test', rel=1e-9)
    n, k, pr = r.randint(5, 300), 0, F(r.randint(1, 19), 20)
    k = r.choice([0, n, r.randint(0, n)])
    yield Case(f'TestValue[BinomialTest[{{{k}, {n}}}, {q(pr)}], "Interval"]', [R(f'as.vector(binom.test({k},{n})$conf.int)'), python(f'list(scipy.stats.binomtest({k},{n}).proportion_ci(method="exact"))')], 'list', 'binomial test, interval', rel=1e-9, abs=1e-15)
    p1, p2 = r.sample(range(1, 60), 2)
    yield Case(f'SampleSizeForShares[{q(F(p1, 100))}, {q(F(p2, 100))}, 4/5, 1/20]', R(f'ceiling(power.prop.test(p1={p1}/100,p2={p2}/100,power=.8,tol=1e-10)$n)'), 'number', 'sample size, shares', prepare=at('in each of two groups'))
    x = sorted(r.sample(range(-20, 20), r.randint(3, 7)))
    y = [r.randint(-9, 9) for _ in x]
    at_ = F(r.randint(x[0] * 4 + 1, x[-1] * 4 - 1), 4)
    pts = braces([list(t) for t in zip(x, y)])
    yield Case(f'SplineAt[{pts}, {q(at_)}]', [python(f'float(scipy.interpolate.CubicSpline({x},{y},bc_type="natural")({p(at_)}))'), R(f'splinefun({rvec(x)},{rvec(y)},method="natural")({p(at_)})')], 'number', 'between points, spline', abs=1e-11)
    yield Case(f'InterpolateAt[{pts}, {q(at_)}]', [python(f'float(np.interp({p(at_)},{x},{y}))'), R(f'approx({rvec(x)},{rvec(y)},{p(at_)})$y')], 'number', 'between points, line', abs=1e-12)
    wp = ', '.join(f'({s}, {t})' for s, t in zip(x, y))
    yield Case(f'robust line {wp}', python(f'(lambda t: [t.slope, t.intercept])(scipy.stats.theilslopes({y},{x},method="separate"))'), 'list', 'line, robust', page=True, prepare=at('slope', 'intercept'), abs=1e-11)
    new = r.randint(-30, 30)
    if len(x) > 3 and len(set(y)) > 1:
        yield Case(f'predict y at x = {new} from {wp}', R(f'as.vector(predict(lm(y~x),data.frame(x={new}),interval="prediction"))', f'x<-{rvec(x)};y<-{rvec(y)}', digits=7), 'list', 'line, prediction', page=True, prepare=lambda v: [at('y')(v), *at('95% range of a new point')(v)], rel=1e-8, abs=1e-9)
    grow = [(t, F(round(1000 * math.exp(-t * r.uniform(.2, .25)) * r.uniform(.95, 1.05)), 10)) for t in range(r.randint(4, 8))]
    gp_ = ','.join(f'({t},{d(v)})' for t, v in grow)
    yield Case(f'fit y = a exp(-k t) to {gp_}', python(f'scipy.optimize.least_squares(lambda c: c[0]*np.exp(-c[1]*np.array({[t for t, _ in grow]}))-np.array({pvec([v for _, v in grow])}),[100,.2],xtol=1e-15,ftol=1e-15,gtol=1e-15).x', digits=6), 'list', 'curve, exponential', page=True, prepare=lambda v: [amount(t) for t in at('a', 'k')(v)], rel=1e-6)
    y, mth, wd = r.randint(1600, 2400), r.randint(1, 12), r.randrange(7)
    yield Case(f'how many {DAYS[wd].lower()}s are in {MONTHS[mth - 1].lower()} {y}', python(f'sum(datetime.date({y},{mth},i).weekday()=={wd} for i in range(1,calendar.monthrange({y},{mth})[1]+1))', 'import datetime,calendar'), 'number', 'date, how many of a weekday', page=True)
    yield Case(f'how many days in {MONTHS[mth - 1].lower()} {y}', python(f'calendar.monthrange({y},{mth})[1]', 'import calendar'), 'number', 'date, days in a month', page=True)

def refused(r):
    """Questions without an answer. Quod is to say so, or to give the same as the judges."""
    yield Case('Variance[{7}]', constant(Sym('Indeterminate')), 'number', 'no answer')
    yield Case('CDF[NormalDistribution[0, -1], 1/2]', constant(Sym('Indeterminate')), 'number', 'no answer')
    yield Case('PDF[BinomialDistribution[10, 3/2], 4]', constant(Sym('Indeterminate')), 'number', 'no answer')
    yield Case('Quantile[NormalDistribution[0, 1], 2]', constant(Sym('Indeterminate')), 'number', 'no answer')
    yield Case('Quantile[NormalDistribution[0, 1], 1]', constant(Sym('Infinity')), 'number', 'no answer')
    yield Case('Mean[CauchyDistribution[0, 1]]', constant(Sym('Indeterminate')), 'number', 'no answer')
    yield Case(f'what day of the week is 29 february {r.choice([1900, 2023, 2100])}', constant('none'), 'text', 'no answer', page=True)
    yield Case(f'days between 31 april {r.randint(1900, 2100)} and 1 june 2030', constant('none'), 'text', 'no answer', page=True)
    yield Case('correlation of (1,2), (1,5), (1,9)', constant(Sym('Indeterminate')), 'number', 'no answer', page=True)
    yield Case('line of best fit for (1,2), (1,5), (1,9)', constant(Sym('Indeterminate')), 'number', 'no answer', page=True)
    yield Case('internal rate of return of 100, 200, 300', constant(Sym('Indeterminate')), 'number', 'no answer', page=True)
    yield Case('5 kg in meters', constant(Sym('Indeterminate')), 'number', 'no answer', page=True)
    yield Case('-300 celsius in kelvin', constant(Sym('Indeterminate')), 'number', 'no answer', page=True)
    yield Case('probability of 7 sixes in 5 rolls', constant(0), 'number', 'no answer', page=True)
    yield Case('probability of 5 aces in 5 cards', constant(0), 'number', 'no answer', page=True)
    yield Case('percent change from 0 to 5', constant(Sym('Indeterminate')), 'number', 'no answer', page=True)
    yield Case('CDF[PoissonDistribution[0], 0]', constant(1), 'number', 'no answer')
    yield Case('Skewness[NormalDistribution[0, 1]]', constant(0), 'number', 'no answer')
    yield Case('LinearModelFit[{{1, 2, 5}, {2, 1, 6}, {3, 5, 13}, {4, 2, 9}, {5, 4, 15}}, {u, w}, {u, w}]["BestFitParameters"]', R('unname(coef(lm(z~u+w)))', 'u<-1:5;w<-c(2,1,5,2,4);z<-c(5,6,13,9,15)'), 'list', 'no answer')
    yield Case('how many colours do I need for 2-4', constant(2), 'number', 'no answer', page=True)
    yield Case('day 200 of 2027', constant('2027-07-19'), 'text', 'no answer', page=True, prepare=day)
    yield Case('effective rate of 13.3% compounded monthly', python('(1+Fraction(133,12000))**12-1'), 'check', 'no answer', page=True, prepare=percent, check=lambda v, j: shown(v, j, F(1, 10 ** 6)))
    yield Case('TestValue[TTest[{5, 5, 5}, 5], "P"]', constant(Sym('Indeterminate')), 'number', 'no answer')

PARTS = (distributions, whole, events, luck, data, pairs, tests, counting, graphs, measures, dates, money, more)

def cases(r, count):
    yield from refused(r)
    for _ in range(count):
        for part in PARTS:
            yield from part(r)
