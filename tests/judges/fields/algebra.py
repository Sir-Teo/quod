"""Whole numbers, polynomials, equations, inequalities, rewriting, groups, finite fields and counting.

Every kind of question is a generator of its own below, entered in KINDS. Most of them begin with the awkward
cases in a fixed order that the seed shifts, and go on with cases drawn at random.
"""
import itertools, math
from fractions import Fraction as Q
from frame import *
from frame import gp as frame_gp
from frame.values import Call, Num, Sym, Unreadable, read as _read

KINDS = []

def kind(tag, share=1):
    """A generator of single cases: f(r) gives one Case. `share` of the count that was asked for."""
    def enter(f):
        KINDS.append((tag, f, share))
        return f
    return enter

def cases(r, count):
    import random
    for tag, f, share in KINDS:
        own, seen = random.Random(f'{tag} {r.random()}'), set()
        want = max(1, round(count * share))
        for _ in range(want * 4):
            c = f(own)
            if c is None or c.ask in seen:
                continue
            seen.add(c.ask)
            c.tag = tag
            if c.check:
                c.check = strict(c.check)
            yield c
            if len(seen) >= want:
                break

def strict(check):
    """An answer that is not built as the check expects is no right answer."""
    def tested(v, j):
        try:
            return check(v, j)
        except (ValueError, IndexError, KeyError, TypeError, AttributeError, ArithmeticError, NameError, SyntaxError) as e:
            return False, f'not built as expected: {type(e).__name__}: {e}'
    return tested

# ---- helpers

def gp(code, **more):
    """PARI takes `(a=1; b)` for the beginning of a function with arguments, so the steps go into `if(1, ..)`.
    What an earlier case stored in a name is thrown away first: otherwise a formula with that letter changes."""
    return frame_gp('if(1,' + code[1:] if code.startswith('(') and code.endswith(')') and ';' in code else code, setup=''.join(f'kill({c});' for c in 'abcdefghjklmnopqrstuvwxyzBDFRVW'), **more)

def gp_says(code, **more):
    """One or several tests by PARI, which writes 1 and 0 for true and false."""
    def truth(v):
        return [truth(e) for e in v] if isinstance(v, list) else v.re == 1
    return gp(code, post=truth, **more)

def some(r, nasty, usual, odds=0.4):
    return r.choice(nasty) if r.random() < odds else usual()

def big(r, bits=None):
    return r.getrandbits(bits or r.choice([8, 16, 32, 48, 64, 80])) + 2

PRIMES = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97, 101, 103]

def whole(v):
    if isinstance(v, Num) and v.im == 0 and v.re.denominator == 1 and not v.dec:
        return int(v.re)
    raise Unreadable(f'no whole number: {show(v)}')

def plain(v):
    """A value as nested Python lists of fractions, for the checks in this file."""
    if isinstance(v, list):
        return [plain(e) for e in v]
    if isinstance(v, Num) and v.im == 0 and not v.dec:
        return v.re
    if isinstance(v, bool) or isinstance(v, str):
        return v
    raise Unreadable(f'no exact number: {show(v)}')

def found(label):
    """One line of a page that lists what was found: the value beside the label."""
    def get(v):
        for a in (v.args[1] if isinstance(v, Call) and v.head == 'Findings' else []):
            if isinstance(a, Call) and a.head == 'Rule' and a.args[0] == label:
                return a.args[1]
        raise Unreadable(f'the findings have no "{label}"')
    return get

def poly(cs, x='x'):
    """Coefficients from the constant term on, as a text for everybody."""
    t = [f'({c})*{x}^{i}' if i else f'({c})' for i, c in enumerate(cs) if c]
    return ' + '.join(reversed(t)) or '0'

def times(a, b):
    out = [0] * (len(a) + len(b) - 1)
    for i, u in enumerate(a):
        for j, v in enumerate(b):
            out[i + j] += u * v
    return out

def product(ps):
    out = [1]
    for p in ps:
        out = times(out, p)
    return out

def value_at(cs, x, m=None):
    v = sum(c * x ** i for i, c in enumerate(cs))
    return v % m if m else v

def some_poly(r, d, h=9):
    return [r.randint(-h, h) for _ in range(d)] + [r.choice([1, 1, 1, 2, 3, -1])]

def nasty_factors(r):
    """Polynomials with repeated, close, large or no factors."""
    return r.choice([
        lambda: [[-1, 1]] * r.randint(2, 5), lambda: [some_poly(r, 1)] * 2 + [some_poly(r, 2)],
        lambda: [[-1] + [0] * (r.choice([5, 6, 8, 9, 10, 12, 15, 18, 20, 24, 30]) - 1) + [1]],
        lambda: [[r.choice([1, 4, 64, 324])] + [0] * 3 + [1]], lambda: [[1, 0, -10, 0, 1]], lambda: [[576, 0, -960, 0, 352, 0, -40, 0, 1]],
        lambda: [some_poly(r, 3, 99), some_poly(r, 3, 99)], lambda: [some_poly(r, 2, 10 ** 6), some_poly(r, 2, 10 ** 6)],
        lambda: [[0, 1]] * r.randint(1, 3) + [some_poly(r, 2)], lambda: [[6], some_poly(r, 2)], lambda: [some_poly(r, 5)],
        lambda: [[10 ** 12 + 39, 1], [-(10 ** 12 + 61), 1]], lambda: [[7]], lambda: [[-5, 1]]])()

def factor_list(v):
    """The factors of a product as [[base, exponent], ..], with the plain number in front."""
    front, out = Q(1), []
    def go(e, n):
        nonlocal front
        if isinstance(e, Call) and e.head == 'Times':
            for a in e.args:
                go(a, n)
        elif isinstance(e, Call) and e.head == 'Power' and isinstance(e.args[1], Num) and e.args[1].re.denominator == 1 and not isinstance(e.args[0], Num):
            go(e.args[0], n * int(e.args[1].re))
        elif isinstance(e, Num) and e.im == 0:
            front *= e.re ** n
        else:
            out.append((e, n))
    go(v, 1)
    return front, out

# ---- primes and factors

PSEUDO = [1, 2, 0, 4, 9, 25, 341, 561, 1105, 1729, 2047, 2465, 6601, 8911, 1373653, 25326001, 3215031751, 2152302898747, 3474749660383, 341550071728321,
          3825123056546413051, 318665857834031151167461, 2 ** 61 - 1, 2 ** 67 - 1, 2 ** 89 - 1, 2 ** 127 - 1, 2 ** 64 + 1, 2 ** 32 + 1, 10 ** 18 + 9,
          10 ** 20 + 39, 1000003 ** 2, (2 ** 31 - 1) ** 2, 2 ** 31 - 1, 999999999989, 10 ** 40 + 121, 10 ** 50 + 151]

@kind('factor a number', 2)
def _(r):
    n = some(r, [1, -1, 2, -12, 2 ** 64, 2 ** 67 - 1, 10 ** 30, 97 ** 5, 1000003 * 1000033, 999983 ** 2, 2 ** 64 + 1, 10 ** 18 + 9, 6 ** 40, 2 ** 89 - 1,
                 1000000007 * 998244353, 3 ** 50 + 2, math.factorial(25), (10 ** 9 + 7) * (10 ** 9 + 9) * 4, 2 ** 128 + 1 if r.random() < .1 else 30031],
             lambda: r.choice([1, 1, 1, -1]) * big(r, r.choice([8, 16, 32, 48, 64])))
    return Case(f'FactorInteger[{n}]', [gp(f'(m=factor({n}); if(#m~,vector(#m~,i,m[i,]),[[1,1]]))'),
                python(f'[[-1,1]]*({n}<0)+sorted([int(p),int(e)] for p,e in flint.fmpz(abs({n})).factor()) or [[1,1]]')], 'list', exact=True)

@kind('factor a fraction', .5)
def _(r):
    a, b = r.randint(-999, 9999) or 1, r.randint(2, 9999)
    q = Q(a, b)
    return Case(f'FactorInteger[{a}/{b}]', [gp(f'(m=factor({q}); vector(#m~,i,m[i,]))'),
                sympy(f'sorted([[int(p),int(e)] for p,e in factorrat(Rational({a},{b})).items()])')], 'list', exact=True) if abs(q) != 1 else None

@kind('prime or not')
def _(r):
    n = some(r, PSEUDO, lambda: big(r) | 1, .7)
    return Case(f'PrimeQ[{n}]', [gp(f'isprime({n})'), python(f'bool(flint.fmpz({n}).is_prime())'), gap(f'IsPrimeInt({n})')], 'bool')

@kind('prime or not, words', .5)
def _(r):
    n = some(r, PSEUDO, lambda: big(r) | 1, .6)
    q = r.choice(['is {} prime', 'is {} a prime number?', 'is {} prime or composite'])
    return Case(q.format(n), [gp(f'isprime({n})'), sympy(f'isprime({n})')], 'bool', page=True, prepare=lambda v: {'prime': True, 'composite': False}.get(v, v))

@kind('next and previous prime')
def _(r):
    n, k = some(r, [0, 1, 2, 3, 7, 10 ** 15, 10 ** 20, 2 ** 64, 370261, 20831323, 1693182318746371, 113, 89], lambda: big(r)), r.choice([1, 1, 1, -1, -1, 2, 5, -3])
    if k > 0:
        return Case(f'NextPrime[{n}, {k}]' if k > 1 or r.random() < .3 else f'NextPrime[{n}]',
                    [gp(f'(a={n}; for(i=1,{k},a=nextprime(a+1)); a)'), sympy(f'nextprime({n},{k})')], exact=True)
    if n < 30:
        return None
    return Case(f'NextPrime[{n}, {k}]', [gp(f'(a={n}; for(i=1,{-k},a=precprime(a-1)); a)'), gap(f'Iterated([{n}{",0" * -k}],function(a,b) return PrevPrimeInt(a); end)')], exact=True)

@kind('the nth prime, how many primes')
def _(r):
    n = r.choice([1, 2, 10, 100, 1000, 10000, 123456, r.randint(1, 5000), r.randint(1, 100000)])
    return r.choice([
        lambda: Case(f'Prime[{n}]', [gp(f'prime({n})'), sympy(f'prime({n})')], exact=True),
        lambda: Case(f'PrimePi[{n}]', [gp(f'primepi({n})'), sympy(f'primepi({n})')], exact=True),
        lambda: Case(f'number of primes between {n} and {n + 1000}', [gp(f'#primes([{n},{n + 1000}])'), sympy(f'len(list(primerange({n},{n + 1001})))')], page=True, exact=True),
        lambda: Case(f'PrimePi[{n}/2]', gp(f'primepi({n}/2)'), exact=True)])()

ARITHMETIC = {
    'EulerPhi': ('eulerphi({0})', 'totient({0})', 'Phi({0})'), 'MoebiusMu': ('moebius({0})', 'mobius({0})', 'MoebiusMu({0})'),
    'CarmichaelLambda': ('lcm(znstar({0})[2])', 'reduced_totient({0})', 'Lambda({0})'), 'PrimeOmega': ('bigomega({0})', 'primeomega({0})', None),
    'PrimeNu': ('omega({0})', 'primenu({0})', None), 'LiouvilleLambda': ('(-1)^bigomega({0})', '(-1)**primeomega({0})', None),
    'DivisorSigma[0': ('numdiv({0})', 'divisor_count({0})', 'Tau({0})'), 'DivisorSigma[1': ('sigma({0})', 'divisor_sigma({0})', 'Sigma({0})'),
    'DivisorSigma[3': ('sigma({0},3)', 'divisor_sigma({0},3)', None), 'DivisorSigma[-1': ('sigma({0},-1)', 'Rational(divisor_sigma({0}),{0})', None)}

def a_number(r):
    return some(r, [1, 2, 4, 8, 16, 27, 561, 720720, 2 ** 40, 3 ** 20, 10 ** 15, 999983, 1000003 * 1000033, 30030, 2 * 3 ** 7, 4 * 7 ** 3], lambda: r.choice([r.randint(1, 200), r.randint(1, 10 ** 6), big(r, 40)]))

@kind('functions of divisors', 2)
def _(r):
    f, n = r.choice(list(ARITHMETIC)), a_number(r)
    p, s, g = ARITHMETIC[f]
    return Case(f'{f}, {n}]' if '[' in f else f'{f}[{n}]', [gp(p.format(n)), sympy(s.format(n))] + ([gap(g.format(n))] if g else []), exact=True)

@kind('functions of divisors, words')
def _(r):
    n = a_number(r)
    q, p, s = r.choice([('number of divisors of {}', 'numdiv({})', 'divisor_count({})'), ('sum of the divisors of {}', 'sigma({})', 'divisor_sigma({})'),
                        ('euler phi of {}', 'eulerphi({})', 'totient({})'), ('how many divisors does {} have', 'numdiv({})', 'divisor_count({})'),
                        ('phi({})', 'eulerphi({})', 'totient({})'), ('how many distinct prime factors does {} have', 'omega({})', 'primenu({})'),
                        ('sum of proper divisors of {}', 'sigma({0})-{0}', 'divisor_sigma({0})-{0}'), ('moebius function of {}', 'moebius({})', 'mobius({})')])
    return Case(q.format(n), [gp(p.format(n)), sympy(s.format(n))], page=True, exact=True)

@kind('divisors')
def _(r):
    n = some(r, [1, 2, 97, 720720, 2 ** 20, -12, 10 ** 9], lambda: r.randint(1, 5000))
    return Case(r.choice(['Divisors[{}]', 'Divisors[{}]', 'divisors of {}']).format(n) if n > 0 else f'Divisors[{n}]', [gp(f'divisors({n})'), sympy(f'divisors({abs(n)})')], 'list', page=False, exact=True)

def yes(v):
    """Yes or no, whichever way the page says it."""
    return {True: 'Yes', False: 'No'}[v] if isinstance(v, bool) else v.split(':')[0].split(',')[0].strip() if isinstance(v, str) else 'neither yes nor no: ' + show(v)[:60]

@kind('yes or no about a number')
def _(r):
    n = some(r, [1, 6, 28, 496, 8128, 33550336, 12, 0, 4, 1000003 ** 2, 2 ** 31, 720], lambda: r.randint(2, 3000))
    k = r.choice([1, 2, 3, 15, 30, 77])
    return r.choice([
        lambda: Case(f'SquareFreeQ[{n}]', [gp(f'issquarefree({n})'), python(f'{n}!=0 and all({n}%(d*d) for d in range(2,int({n}**.5)+2))')] if n < 10 ** 10 else gp(f'issquarefree({n})'), 'bool'),
        lambda: Case(f'PerfectNumberQ[{n}]', [gp(f'if({n}>0,sigma({n})==2*{n},0)'), sympy(f'{n}>0 and divisor_sigma({n})==2*{n}')], 'bool'),
        lambda: Case(f'is {n} a perfect number', gp(f'if({n}>0&&sigma(max({n},1))==2*{n},"Yes","No")'), 'text', page=True, prepare=yes),
        lambda: Case(f'is {n} a perfect square', gp(f'if(issquare({n}),"Yes","No")'), 'text', page=True, prepare=yes),
        lambda: Case(f'CompositeQ[{n}]', [gp(f'{n}>3&&!isprime({n})'), sympy(f'{n}>3 and not isprime({n})')], 'bool'),
        lambda: Case(f'CoprimeQ[{n}, {k}]', [gp(f'gcd({n},{k})==1'), python(f'int(np.gcd({n},{k}))==1')] if n < 2 ** 60 else gp(f'gcd({n},{k})==1'), 'bool')])()

# ---- divisibility and remainders

@kind('gcd and lcm')
def _(r):
    a, b, c = (some(r, [0, 1, -6, 2 ** 70, 10 ** 30, 12], lambda: r.choice([1, 1, -1]) * big(r, r.choice([6, 12, 60]))) for _ in range(3))
    g = r.choice([1, 6, 210, 10 ** 12])
    a, b = a * g, b * g
    return r.choice([
        lambda: Case(f'GCD[{a}, {b}]', [gp(f'gcd({a},{b})'), gap(f'Gcd({a},{b})')], exact=True),
        lambda: Case(f'GCD[{a}, {b}, {c}]', [gp(f'gcd([{a},{b},{c}])'), gap(f'Gcd({a},{b},{c})')], exact=True),
        lambda: Case(f'LCM[{a}, {b}]', [gp(f'lcm({a},{b})'), gap(f'Lcm({a},{b})')], exact=True),
        lambda: Case(f'lcm of {abs(a) + 1}, {abs(b) + 1} and {abs(c) + 1}', [gp(f'lcm([{abs(a) + 1},{abs(b) + 1},{abs(c) + 1}])'), gap(f'Lcm({abs(a) + 1},{abs(b) + 1},{abs(c) + 1})')], page=True, exact=True),
        lambda: Case(f'greatest common divisor of {abs(a) + 1} and {abs(b) + 1}', gp(f'gcd({abs(a) + 1},{abs(b) + 1})'), page=True, exact=True),
        lambda: Case(f'GCD[{a % 1000 + 1}/{b % 1000 + 1}, {c % 1000 + 1}/7]', gp(f'gcd({a % 1000 + 1}/{b % 1000 + 1},{c % 1000 + 1}/7)'), exact=True)])()

@kind('gcd with its factors')
def _(r):
    a, b = (some(r, [0, 1, -6, 240, 46, 2 ** 60], lambda: r.choice([1, -1]) * big(r, r.choice([6, 12, 50]))) for _ in range(2))
    def two(f):  # PARI fills up a row that is too short, so the shape is looked at first
        return lambda v: f(v) if isinstance(v, list) and len(v) == 2 and isinstance(v[1], list) and len(v[1]) == 2 else constant(False)
    return Case(f'ExtendedGCD[{a}, {b}]', [two(lambda v: gp(f'({to(v, "gp")})[2]*[{a},{b}]~-gcd({a},{b})')), two(lambda v: gp(f'({to(v, "gp")})[1]-gcd({a},{b})'))], 'holds', exact=True)

@kind('remainders')
def _(r):
    a, m = r.choice([1, -1]) * big(r, r.choice([4, 10, 70])), r.choice([1, -1, 1]) * big(r, r.choice([3, 5, 30]))
    d = r.randint(-9, 9)
    f = lambda m: f'({a}-({m})*floor({a}/({m})))'  # noqa: E731
    return r.choice([
        lambda: Case(f'Mod[{a}, {m}]', [gp(f(m)), python(f'({a})%({m})'), sympy(f'Mod({a},{m})')], exact=True),
        lambda: Case(f'Quotient[{a}, {m}]', [gp(f'floor({a}/({m}))'), python(f'({a})//({m})')], exact=True),
        lambda: Case(f'QuotientRemainder[{a}, {m}]', [python(f'list(divmod({a},{m}))'), gp(f'[floor({a}/({m})),{f(m)}]')], 'list', exact=True),
        lambda: Case(f'Mod[{a}, {m}, {d}]', [python(f'({a}-({d}))%({m})+({d})'), gp(f'({a}-({m})*floor(({a}-({d}))/({m})))')], exact=True),
        lambda: Case(f'Mod[{a}/7, {abs(m)}/3]', [python(f'Fraction({a},7)%Fraction({abs(m)},3)'), sympy(f'Mod(Rational({a},7),Rational({abs(m)},3))')], exact=True),
        lambda: Case(f'{a} mod {abs(m)}', python(f'({a})%({abs(m)})'), exact=True, page=True)])()

@kind('powers and inverses modulo', 2)
def _(r):
    m = some(r, [1, 2, 3, 4, 97, 10 ** 9 + 7, 2 ** 64, 561, 10 ** 20, 12], lambda: big(r, r.choice([5, 10, 40, 90])))
    a, e = r.choice([1, 1, -1]) * big(r, r.choice([4, 20])), some(r, [0, 1, 2, 10 ** 20, 10 ** 100, 2 ** 64], lambda: big(r, r.choice([4, 10, 60])))
    if r.random() < .35 and math.gcd(a, m) == 1:
        k = r.choice([1, 1, 2, 7])
        if r.random() < .5 and m > 1:
            return Case(f'ModularInverse[{a}, {m}]', [python(f'pow({a},-1,{m})'), gp(f'lift(Mod({a},{m})^-1)')], exact=True)
        return Case(f'PowerMod[{a}, {-k}, {m}]', [python(f'pow({a},{-k},{m})'), gp(f'lift(Mod({a},{m})^{-k})')], exact=True)
    q = r.choice(['PowerMod[{}, {}, {}]'] * 3 + ['Mod[({})^({}), {}]' if e < 10 ** 5 else 'PowerMod[{}, {}, {}]'])
    return Case(q.format(a, e, m), [python(f'pow({a},{e},{m})'), gp(f'lift(Mod({a},{m})^{e})')], exact=True)

@kind('remainders in words')
def _(r):
    a, e, m, k = r.randint(2, 99), r.randint(2, 999), r.randint(2, 999), r.randint(1, 5)
    return r.choice([
        lambda: Case(f'{a}^{e} mod {m}', python(f'pow({a},{e},{m})'), page=True, exact=True),
        lambda: Case(f'remainder when {a}^{e} is divided by {m}', python(f'pow({a},{e},{m})'), page=True, exact=True),
        lambda: Case(f'last {k + 1} digits of {a}^{e}', python(f'pow({a},{e},10**{k + 1})'), page=True, exact=True),
        lambda: Case(f'last digit of {a}^{e}', python(f'pow({a},{e},10)'), page=True, exact=True),
        lambda: Case(f'inverse of {a} modulo {m}', python(f'pow({a},-1,{m})'), page=True, exact=True) if math.gcd(a, m) == 1 else None,
        lambda: Case(f'how many trailing zeros in {e}!', gp(f'valuation({e}!,5)'), page=True, exact=True),
        lambda: Case(f'number of digits of {a}^{e}', python(f'len(str({a}**{e}))'), page=True, exact=True)])()

@kind('remainders of several moduli')
def _(r):
    ms = [r.randint(2, 40) for _ in range(r.randint(2, 4))]
    n = r.randint(0, 10 ** 6)
    rs = [n % m for m in ms]
    L = lambda v: '{' + ', '.join(map(str, v)) + '}'  # noqa: E731
    brute = f'next(k for k in range(1,2000000) if all((k-a)%m==0 for a,m in zip({rs},{ms})))%{math.lcm(*ms)}'
    if r.random() < .3:
        q = ', '.join(f'x = {a} mod {m}' for a, m in zip(rs, ms))
        return Case(q, [python(f'n={math.lcm(*ms)}\n{brute}'), gap(f'ChineseRem({ms},{rs})')], page=True, exact=True)
    return Case(f'ChineseRemainder[{L(rs)}, {L(ms)}]', [python(brute), gap(f'ChineseRem({ms},{rs})')], exact=True)

@kind('orders, roots and symbols', 1.5)
def _(r):
    p, a = some(r, [3, 7, 41, 101, 191, 409, 65537, 10 ** 9 + 7, 71], lambda: r.choice(PRIMES[1:])), r.randint(2, 200)
    n = r.choice([p, p, p * p, r.randint(2, 500)])
    odd = r.randrange(3, 10 ** 6, 2)
    return r.choice([
        lambda: Case(f'MultiplicativeOrder[{a}, {n}]', [gp(f'znorder(Mod({a},{n}))'), gap(f'OrderMod({a},{n})')], exact=True) if math.gcd(a, n) == 1 else None,
        lambda: Case(f'order of {a} modulo {n}', gp(f'znorder(Mod({a},{n}))'), exact=True, page=True) if math.gcd(a, n) == 1 else None,
        lambda: Case(f'PrimitiveRoot[{p}]', [sympy(f'primitive_root({p})'), gap(f'PrimitiveRootMod({p})')], exact=True),
        lambda: Case(f'PrimitiveRoot[{2 * p}]', lambda v: gp(f'znorder(Mod({to(v, "gp")},{2 * p}))-eulerphi({2 * p})'), 'holds', exact=True),
        lambda: (lambda b: Case(f'JacobiSymbol[{b}, {odd}]', [gp(f'kronecker({b},{odd})'), sympy(f'jacobi_symbol({b}%{odd},{odd})'), gap(f'Jacobi({b},{odd})')], exact=True))(r.choice([1, -1]) * a)])()

@kind('equations modulo a number', 1.5)
def _(r):
    m = r.choice([2, 4, 5, 7, 8, 9, 11, 12, 16, 24, 30, 36, 49, 60, 97, 101, 105, 120])
    cs = r.choice([lambda: [-r.randint(0, m), 0, 1], lambda: some_poly(r, 2), lambda: some_poly(r, 3), lambda: [-r.randint(0, m), r.randint(1, m)], lambda: [0, -1] + [0] * (r.randint(0, 2)) + [1]])()
    if all(c % m == 0 for c in cs[1:]):
        return None
    if r.random() < .25 and len(cs) == 3 and not cs[1] and cs[2] == 1:
        return Case(f'solve x^2 = {-cs[0]} mod {m}', python(f'[x for x in range({m}) if (x*x-({-cs[0]}))%{m}==0]'), 'set', page=True)
    if r.random() < .3 and len(cs) == 2:
        return Case(f'solve {cs[1]}x = {-cs[0]} mod {m}', python(f'[x for x in range({m}) if ({cs[1]}*x-({-cs[0]}))%{m}==0]'), 'set', page=True)
    return Case(f'Solve[{poly(cs)} == 0, x, Modulus -> {m}]', [python(f'[x for x in range({m}) if sum(c*x**i for i,c in enumerate({cs}))%{m}==0]'),
                gp(f'(v=[]; for(a=0,{m - 1}, if(subst({poly(cs)},x,a)%{m}==0, v=concat(v,a))); v)')], 'set')

@kind('linear algebra modulo a prime')
def _(r):
    p, n = r.choice([2, 3, 5, 7, 11, 26, 101]), r.choice([2, 2, 3])
    m = [[r.randint(-9, 30) for _ in range(n)] for _ in range(n)]
    if r.random() < .3:
        m[1] = [2 * e for e in m[0]]
    t, g = to(value(m), 'quod'), to(value(m), 'gp')
    d = gp(f'matdet({g})%{p}')
    prime = p != 26
    det = m[0][0] * m[1][1] - m[0][1] * m[1][0] if n == 2 else None
    return r.choice([
        lambda: Case(f'Det[{t}, Modulus -> {p}]', [d, python(f'int(flint.fmpz_mat({m}).det())%{p}')], exact=True),
        lambda: Case(f'MatrixRank[{t}, Modulus -> {p}]', [gp(f'matrank({g}*Mod(1,{p}))'), python(f'flint.nmod_mat(flint.fmpz_mat({m}),{p}).rank()')], exact=True) if prime else None,
        lambda: Case(f'Inverse[{t}, Modulus -> {p}]', [gp(f'lift(({g}*Mod(1,{p}))^-1)'), sympy(f'Matrix({m}).inv_mod({p})')], 'list', exact=True) if n == 2 and math.gcd(det, p) == 1 else None,
        lambda: Case(f'LinearSolve[{t}, {{1, 2{", 0" if n == 3 else ""}}}, Modulus -> {p}]', lambda v: gp(f'({g}*({to(v, "gp")})~-[1,2{",0" if n == 3 else ""}]~)%{p}'), 'holds', exact=True) if prime else None])()

# ---- continued fractions, digits, forms of a number

SQRT_PERIOD = '''import math
d, s = {0}, math.isqrt({0})
m, q, a, out = 0, 1, s, []
while s * s != d and a != 2 * s:
    m = a * q - m
    q = (d - m * m) // q
    a = (s + m) // q
    out.append(a)
[s, out] if out else [s]'''

@kind('continued fractions', 1.5)
def _(r):
    a, b = r.choice([1, 1, 1, -1]) * big(r, r.choice([5, 10, 60])), big(r, r.choice([4, 10, 60]))
    d = some(r, [2, 3, 7, 13, 61, 94, 139, 19, 31, 46, 199, 1000, 9, 50], lambda: r.randint(2, 300))
    c, e = r.randint(-5, 5), r.randint(1, 6)
    floors = f'(lambda f: f(f,{a},{b}))(lambda f,a,b: [a//b]+(f(f,b,a%b) if a%b else []))'
    return r.choice([
        lambda: Case(f'ContinuedFraction[{a}/{b}]', [python(floors), gp(f'contfrac({a}/{b})')] if a > 0 else python(floors), 'list', exact=True),
        lambda: Case(f'ContinuedFraction[Sqrt[{d}]]', [sympy(f'continued_fraction_periodic(0,1,{d})'), python(SQRT_PERIOD.format(d))], 'list', exact=True),
        lambda: Case(f'ContinuedFraction[({c} + Sqrt[{d}])/{e}]', sympy(f'continued_fraction_periodic({c},{e},{d})'), 'list', exact=True) if math.isqrt(d) ** 2 != d else None,
        lambda: (lambda w, n: Case(f'ContinuedFraction[{w}, {n}]', gp(f'contfrac({to(w, "gp")})[1..{n}]'), 'list', exact=True))(r.choice(['Pi', 'E', 'Log[2]', 'Sqrt[2]', 'E^2', 'Pi^2', '2^(1/3)', 'EulerGamma', 'Log[3]']), r.randint(3, 24)),
        lambda: (lambda v: Case(f'FromContinuedFraction[{to(value(v), "quod")}]', [gp(f'(m=contfracpnqn({v}); m[1,1]/m[2,1])'), sympy(f'continued_fraction_reduce({v})')], exact=True))([r.randint(-4, 9)] + [r.randint(1, 30) for _ in range(r.randint(1, 8))]),
        lambda: Case(f'Convergents[Sqrt[{d}], {e + 1}]', sympy(f'list(__import__("itertools").islice(continued_fraction_convergents(continued_fraction_iterator(sqrt({d}))),{e + 1}))'), 'list', exact=True) if math.isqrt(d) ** 2 != d else None])()

@kind('digits', 2)
def _(r):
    n, b = some(r, [0, 1, 10 ** 30, 2 ** 100, 999, 1000, 7 ** 20, 101], lambda: big(r)), r.choice([10, 10, 2, 3, 7, 16, 36, 60, 1000])
    ds = f'([{n}//{b}**i%{b} for i in range(400) if {n}//{b}**i][::-1] or [0])'
    base = '' if b == 10 else f', {b}'
    s = r.choice([1, -1])
    return r.choice([
        lambda: Case(f'IntegerDigits[{s * n}{base}]', [python(ds), gp(f'if({n},digits({n},{b}),[0])')], 'list', exact=True),
        lambda: Case(f'FromDigits[IntegerDigits[{n}{base}]{base}]', constant(n), exact=True),
        lambda: Case(f'IntegerLength[{s * n}{base}]', [gp(f'#digits({n},{b})'), python(f'0 if {n}==0 else len({ds})')], exact=True),
        lambda: Case(f'DigitCount[{n}]', [gp(f'(d=digits({n}); vector(10,i,#select(t->t==i%10,d)))'), python(f'[str({n}).count(c) for c in "1234567890"]')] if n else gp('[0,0,0,0,0,0,0,0,0,0]'), 'list', exact=True) if n else None,
        lambda: Case(f'DigitSum[{n}]', [gp(f'sumdigits({n})'), python(f'sum(map(int,str({n})))')], exact=True),
        lambda: Case(f'IntegerReverse[{n}]', [gp(f'fromdigits(Vecrev(digits({n})))'), python(f'int(str({n})[::-1])')], exact=True),
        lambda: Case(f'IntegerExponent[{n * 360}, {b}]', python(f'next(k for k in range(999) if {n * 360}%{b}**(k+1))'), exact=True) if n else None,
        lambda: (lambda m, p: Case(f'IntegerExponent[{m}!, {p}]', [gp(f'valuation({m}!,{p})'), sympy(f'multiplicity({p},factorial({m}))')], exact=True))(r.randint(5, 3000), r.choice([2, 3, 7, 11])),
        lambda: Case(f'sum of the digits of {n}', gp(f'sumdigits({n})'), page=True, exact=True)])()

@kind('other bases in words', .5)
def _(r):
    n = some(r, [0, 1, 255, 256, 65535, 2 ** 40], lambda: r.randint(2, 10 ** 6))
    q, f = r.choice([('{} in binary', 'b'), ('{} in hexadecimal', 'X'), ('{} in octal', 'o'), ('{} to binary', 'b')])
    return Case(q.format(n), python(f'format({n},"{f}")'), 'text', page=True)

@kind('periodic decimals', .5)
def _(r):
    a, b = r.randint(1, 50), r.choice([2, 3, 4, 6, 7, 8, 12, 13, 17, 19, 21, 22, 37, 40, 97, 101, 11, 27])
    q = Q(a, b)
    def same(v, j):
        ds, e = v
        flat = [whole(x) for x in ds if not isinstance(x, list)]
        per = [whole(x) for x in ds[-1]] if ds and isinstance(ds[-1], list) else []
        whole_part = Q(int(''.join(map(str, flat)) or 0), 10 ** len(flat))
        tail = Q(int(''.join(map(str, per))), 10 ** len(per) - 1) / 10 ** len(flat) if per else 0
        return (whole_part + tail) * Q(10) ** whole(e) == q and ((flat or per)[0] != 0)
    return Case(f'RealDigits[{a}/{b}]', constant(q), 'check', check=same)

@kind('rounding and parts')
def _(r):
    q = some(r, [Q(5, 2), Q(7, 2), Q(-5, 2), Q(-1, 2), Q(1, 2), Q(0), Q(-7)], lambda: Q(r.randint(-999, 999), r.randint(1, 9)))
    f, p = r.choice([('Floor', 'math.floor'), ('Ceiling', 'math.ceil'), ('Round', 'round'), ('IntegerPart', 'int'), ('FractionalPart', '(lambda q: q-int(q))')])
    n = 10 ** r.randint(20, 60) + r.randint(0, 10 ** 9)
    k = r.choice([2, 3, 5])
    if r.random() < .4:
        return Case(f'Floor[({n})^(1/{k})]', [gp(f'sqrtnint({n},{k})'), sympy(f'integer_nthroot({n},{k})[0]')], exact=True)
    return Case(f'{f}[{q}]', python(f'import math\n{p}(Fraction({q.numerator},{q.denominator}))'), exact=True)

@kind('exact arithmetic', 1.5)
def _(r):
    a, b, c = big(r), big(r), r.randint(2, 99)
    f = lambda: f'({r.randint(-99, 99)}/{r.randint(1, 99)})'  # noqa: E731
    return r.choice([
        lambda: (lambda t: Case(t, [gp(t), maxima(t)], exact=True))(f'{f()} + {f()}*{f()} - {f()}^{r.randint(2, 9)}'),
        lambda: Case(f'{a}*{b} - {c}^{c}', [gp(f'{a}*{b}-{c}^{c}'), python(f'{a}*{b}-{c}**{c}')], exact=True),
        lambda: Case(f'{c + 20}!/{c}!', [gp(f'{c + 20}!/{c}!'), maxima(f'{c + 20}!/{c}!')], exact=True),
        lambda: (lambda o, p, g: Case(f'{o}[{a}, {b}]', [python(f'{a}{p}{b}'), gp(f'{g}({a},{b})')], exact=True))(*r.choice([('BitAnd', '&', 'bitand'), ('BitOr', '|', 'bitor'), ('BitXor', '^', 'bitxor')])),
        lambda: (lambda d, n: Case(f'({c} + {d} I)^{n}', [gp(f'({c}+{d}*I)^{n}'), sympy(f'expand(({c}+{d}*I)**{n})')], exact=True))(r.randint(1, 9), r.randint(2, 12)),
        lambda: Case(f'Sum[1/k^{c % 3 + 1}, {{k, 1, {c}}}]', [gp(f'sum(k=1,{c},1/k^{c % 3 + 1})'), python(f'sum(Fraction(1,k**{c % 3 + 1}) for k in range(1,{c + 1}))')], exact=True)])()

# ---- equations in whole numbers

def steps_of(v):
    """A solution set of a linear equation over the integers as a function of C[1]: {name: expression}."""
    out = {}
    def go(e):
        if isinstance(e, Call) and e.head == 'And':
            [go(a) for a in e.args]
        elif isinstance(e, Call) and e.head in ('Equal', 'Rule') and isinstance(e.args[0], Sym):
            out[e.args[0].name] = e.args[1]
        elif not (isinstance(e, Call) and e.head == 'Element'):
            raise Unreadable(f'no solution set: {show(e)}')
    go(v)
    return out

def linear(e, k):
    """An expression a + b C[1] at C[1] = k."""
    if isinstance(e, Num):
        return e.re
    if isinstance(e, Call) and e.head == 'C':
        if e.args[0] != Num(1):
            raise ValueError('x and y have to hang on the same whole number')
        return Q(k)
    a = [linear(x, k) for x in e.args]
    return sum(a) if e.head == 'Plus' else math.prod(a)

@kind('a x + b y = c in whole numbers')
def _(r):
    a, b = (r.choice([1, -1, 1]) * r.randint(1, r.choice([9, 99, 10 ** 6])) for _ in range(2))
    c = r.choice([0, 1, math.gcd(a, b) * r.randint(-20, 20), r.randint(-50, 50)])
    g = math.gcd(a, b)
    def same(v, j):
        if c % g:
            return v is False or v == []
        if isinstance(v, list):
            v = Call('And', v[0]) if isinstance(v[0], list) else Call('And', v)
        s = steps_of(v)
        at = [(linear(s['x'], k), linear(s['y'], k)) for k in range(-3, 4)]
        return all(x.denominator == y.denominator == 1 and a * x + b * y == c for x, y in at) and abs(at[1][0] - at[0][0]) == abs(b) // g
    return Case(f'Reduce[{a} x + {b} y == {c}, {{x, y}}, Integers]', constant(c), 'check', check=same)

def box(eq, lo, hi):
    return f'[[x,y] for x in range({lo},{hi}) for y in range({lo},{hi}) if {eq}]'

def pairs(v):
    """x == 3 && y == 4 || ... as {{3, 4}, ..}."""
    if v is False:
        return []
    return [[s['x'], s['y']] for s in map(steps_of, v.args if isinstance(v, Call) and v.head == 'Or' else [v])]

@kind('equations with few whole solutions', 1.5)
def _(r):
    n = some(r, [1, 7, 25, 50, 65, 325, 12, 360], lambda: r.randint(1, 400))
    q, e = r.choice([(f'x^2 + y^2 == {n}', f'x*x+y*y=={n}'), (f'x y == {n}', f'x*y=={n}'), (f'x^2 - y^2 == {n}', f'x*x-y*y=={n}'), (f'x^2 + 2 y^2 == {n}', f'x*x+2*y*y=={n}'),
                     (f'{n % 7 + 2} x + {n % 5 + 2} y == {n}', f'{n % 7 + 2}*x+{n % 5 + 2}*y=={n}'), (f'1/x + 1/y == 1/{n % 20 + 1}', f'({n % 20 + 1})*(x+y)==x*y'),
                     (f'x^3 + y^3 == {n}', f'x**3+y**3=={n}'), (f'x^2 + x y + y^2 == {n}', f'x*x+x*y+y*y=={n}')])
    if r.random() < .35:
        return Case(f'positive integer solutions of {q.replace("==", "=")}', python(box(e, 1, 450)), 'set', page=True, prepare=found_pairs)
    return Case(f'Reduce[{q} && x > 0 && y > 0, {{x, y}}, Integers]', python(box(e, 1, 450)), 'set', prepare=pairs)

def found_pairs(v):
    if isinstance(v, list):
        return v
    for label in ('Solutions', 'All of them', 'All solutions', 'Ways'):
        try:
            got = found(label)(v)
            if isinstance(got, list):
                return got
        except Unreadable:
            pass
    says = found('Says')(v)
    import re
    got = re.findall(r'x = (-?\d+), y = (-?\d+)', says)
    if not got and not re.search(r'\bno\b|\bNo\b|none', says):
        raise Unreadable(says[:200])
    return value([[int(a), int(b)] for a, b in got])

@kind("Pell's equation")
def _(r):
    d = some(r, [2, 3, 5, 13, 61, 109, 181, 277, 94, 991], lambda: r.randint(2, 400))
    if math.isqrt(d) ** 2 == d:
        return None
    small = f'(u=quadunit({d}*4); if(norm(u)<0,u=u^2); [real(u),imag(u)])'
    if r.random() < .5:
        return Case(f'FindInstance[x^2 - {d} y^2 == 1 && x > 1, {{x, y}}, Integers]', lambda v: gp_says(f'(s={to(v[0], "gp").replace("x = ", "").replace("y = ", "")}; [s[1]^2-{d}*s[2]^2==1,s[1]>1])') if v else constant(False), 'holds', prepare=lambda v: [[e.args[1] for e in s] for s in v] if v else v)
    return Case(f'x^2 - {d} y^2 = 1', [gp(small), sympy(f'(lambda s: list(min(((abs(a),abs(b)) for a,b in s), key=lambda p: p[0])))(__import__("sympy.solvers.diophantine.diophantine",fromlist=["x"]).diop_DN({d},1))')], 'list', page=True, prepare=found('Smallest solution'))

@kind('sums of powers and coins')
def _(r):
    n = some(r, [0, 1, 25, 50, 325, 1729, 1105, 5525, 7, 28], lambda: r.randint(1, 3000))
    cs = sorted(r.sample(range(2, 30), r.randint(2, 3)))
    L = to(value(cs), 'quod')
    amount = r.randint(1, 60)
    reach = f's={{0}}\nfor n in range(1,2000):\n    if any(n-c in s for c in {cs}): s.add(n)\nmax([n for n in range(2000) if n not in s] or [-1])'
    combos = f'__import__("itertools").product(*[range({amount}//c+1) for c in {cs}])'
    return r.choice([
        lambda: Case(f'PowersRepresentations[{n}, 2, 2]', python(f'[[a,b] for a in range(80) for b in range(a,80) if a*a+b*b=={n}]'), 'set'),
        lambda: Case(f'PowersRepresentations[{n}, 3, 2]', python(f'[[a,b,c] for a in range(60) for b in range(a,60) for c in range(b,60) if a*a+b*b+c*c=={n}]'), 'set') if n < 1200 else None,
        lambda: Case(f'PowersRepresentations[{n}, 2, 3]', python(f'[[a,b] for a in range(60) for b in range(a,60) if a**3+b**3=={n}]'), 'set'),
        lambda: Case(f'FrobeniusNumber[{L}]', python(reach), exact=True) if math.gcd(*cs) == 1 else None,
        lambda: Case(f'FrobeniusSolve[{L}, {amount}]', python(f'[list(t) for t in {combos} if sum(a*b for a,b in zip(t,{cs}))=={amount}]'), 'set'),
        lambda: Case(f'largest number that cannot be made with {", ".join(map(str, cs[:-1]))} and {cs[-1]}', python(reach), page=True, prepare=found('Largest that cannot be made')) if math.gcd(*cs) == 1 else None,
        lambda: Case(f'write {n} as a sum of two squares', python(f'len([1 for a in range(80) for b in range(a,80) if a*a+b*b=={n}])'), page=True, prepare=lambda v: value(0) if 'no sum' in found('Says')(v) or 'not' in found('Says')(v) else found('Ways')(v)) if n else None])()

# ---- polynomials

@kind('factor a polynomial', 2)
def _(r):
    fs = nasty_factors(r) if r.random() < .6 else [some_poly(r, r.choice([1, 1, 2, 3])) for _ in range(r.randint(2, 4))]
    p = poly(product(fs))
    def tested(v):
        front, fl = factor_list(v)
        names = '[' + ','.join(f'[{to(b, "gp")},{n}]' for b, n in fl) + ']'
        return gp_says(f"(f={names}; p={p}; [({front})*prod(i=1,#f,f[i][1]^f[i][2])-p==0, vecsum(apply(t->t[2],f)+[0])==if(poldegree(p),vecsum(factor(p)[,2]~),0), #f==#Set(apply(t->t[1],f))])".replace('apply(t->t[2],f)+[0]', 'concat(apply(t->t[2],f),[0])'))
    def flinted(v):
        front, fl = factor_list(v)
        ok = '[' + ','.join(f'(lambda x: {to(b, "python")})(flint.fmpq_poly([0,1]))' for b, n in fl) + ']'
        return python(f'x=flint.fmpq_poly([0,1])\nfs=[flint.fmpq_poly(f) if not isinstance(f,flint.fmpq_poly) else f for f in {ok}]\nq=flint.fmpq_poly([Fraction({front.numerator},{front.denominator}).numerator])/Fraction({front.numerator},{front.denominator}).denominator\nfor f,e in zip(fs,{[n for _, n in fl]}): q=q*f**e\n'
                      f'q-(flint.fmpq_poly({product(fs)}))==0 and all(len(f.numer().factor()[1])==1 and f.numer().factor()[1][0][1]==1 for f in fs)')
    return Case(r.choice(['Factor[{}]', 'Factor[{}]', 'Factor[Expand[{}]]']).format(p), [tested, flinted], 'holds')

@kind('factor in several letters')
def _(r):
    c = lambda: r.randint(-5, 5)  # noqa: E731
    fs = [f'({c()}*x + {c() or 1}*y + {c()})' for _ in range(2)] + r.choice([[], ['(x^2 + y^2)'], ['(x*y - z)'], ['(x - y)^2'], [f'(x^2 - {r.randint(2, 7)}*y^2)']])
    p = '*'.join(fs)
    def tested(v):
        front, fl = factor_list(v)
        return sympy(f'(expand({to(v, "sympy")}-({to(_read(p), "sympy")}))==0) and {sum(n for _, n in fl)}==sum(e for _,e in factor_list(expand({to(_read(p), "sympy")}))[1])')
    return Case(f'Factor[Expand[{p}]]', [tested, lambda v: maxima(f'ratsimp({to(v, "maxima")}-({to(_read(p), "maxima")}))')], 'holds')

@kind('factor modulo a prime', 1.5)
def _(r):
    m = r.choice([2, 2, 3, 5, 7, 11, 13, 101, 65537])
    cs = r.choice([lambda: some_poly(r, r.randint(2, 7)), lambda: product([some_poly(r, 1)] * 2 + [some_poly(r, 2)]), lambda: [-1] + [0] * (r.randint(3, 12)) + [1], lambda: [1, 1, 0, 0, 1]])()
    cs = [c % m for c in cs]
    while len(cs) > 1 and not cs[-1]:
        cs.pop()
    if len(cs) < 2:
        return None
    p = poly(cs)
    def tested(v):
        front, fl = factor_list(v)
        names = '[' + ','.join(f'[{to(b, "gp")},{n}]' for b, n in fl) + ']'
        return gp_says(f'(f={names}; o=Mod(1,{m}); [o*({front})*prod(i=1,#f,f[i][1]^f[i][2])-o*({p})==0, vecsum(apply(t->t[2],f))==vecsum(factormod({p},{m})[,2]~)])')
    def counted(v):
        return python(f'sum(e for _,e in flint.nmod_poly({cs},{m}).factor()[1])=={sum(n for _, n in factor_list(v)[1])}')
    if r.random() < .3:
        return Case(f'IrreduciblePolynomialQ[{p}, Modulus -> {m}]', [gp(f'polisirreducible(({p})*Mod(1,{m}))'), python(f'(lambda f: len(f)==1 and f[0][1]==1)(flint.nmod_poly({cs},{m}).factor()[1])')], 'bool')
    if r.random() < .25:
        return Case(f'factor {p} mod {m}', [tested, counted], 'holds', page=True)
    return Case(f'Factor[{p}, Modulus -> {m}]', [tested, counted], 'holds')

@kind('factor with roots added')
def _(r):
    d = r.choice([2, 3, 5, 7, -1, -3, 6])
    cs = r.choice([[1, 0, 0, 0, 1], [-d, 0, 1], [1, 0, -10, 0, 1], [-4, 0, 0, 0, 1], [9, 0, 0, 0, 1], [1, 1, 1], [1, 1, 1, 1, 1], [-d ** 2, 0, 0, 0, 1], [-1, 0, 0, 0, 0, 0, 1], [-2, 0, 0, 1]])
    e = 'I' if d == -1 else f'Sqrt[{d}]'
    def tested(v):
        fl = factor_list(v)[1]
        return sympy(f'(expand({to(v, "sympy")}-({to(_read(poly(cs)), "sympy")}))==0) and {sum(n for _, n in fl)}==sum(e for _,e in factor_list({to(_read(poly(cs)), "sympy")},extension=sqrt({d}))[1])')
    def counted(v):
        fl = factor_list(v)[1]
        return gp_says(f"vecsum(nffactor(nfinit(y^2-({d})),{poly(cs)})[,2]~)=={sum(n for _, n in fl)}")
    return Case(f'Factor[{poly(cs)}, Extension -> {e}]', [tested, counted], 'holds')

@kind('gcd and lcm of polynomials', 1.5)
def _(r):
    g, a, b = some_poly(r, r.choice([0, 1, 2])), some_poly(r, r.choice([0, 1, 3])), some_poly(r, r.choice([1, 2]))
    p, q = product([g, a]), product([g, b])
    A, B = poly(p), poly(q)
    associated = lambda f: [lambda v: gp_says(f'(u=({to(v, "gp")})/({f}({A},{B})); poldegree(u)==0&&denominator(content(u))>0)'), lambda v: sympy(f'degree(Poly({to(v, "sympy")},x))==degree(Poly({"gcd" if f == "gcd" else "lcm"}({to(_read(A), "sympy")},{to(_read(B), "sympy")}),x)) and rem({to(v, "sympy")},{"gcd" if f == "gcd" else "lcm"}({to(_read(A), "sympy")},{to(_read(B), "sympy")}),x)==0')]  # noqa: E731
    if r.random() < .3:
        m = r.choice([2, 3, 5, 7])
        return Case(f'PolynomialGCD[{A}, {B}, Modulus -> {m}]', lambda v: gp_says(f'(o=Mod(1,{m}); g=gcd(o*({A}),o*({B})); u=o*({to(v, "gp")}); [poldegree(u)==poldegree(g), u%g==0])') , 'holds') if p[-1] % m and q[-1] % m else None
    if r.random() < .4:
        return Case(f'PolynomialLCM[{A}, {B}]', associated('lcm'), 'holds')
    return Case(f'PolynomialGCD[{A}, {B}]', associated('gcd'), 'holds')

@kind('resultant and discriminant', 1.5)
def _(r):
    p, q = some_poly(r, r.randint(1, 5)), some_poly(r, r.randint(0, 4))
    A, B = poly(p), poly(q)
    S = lambda t: to(_read(t), 'sympy')  # noqa: E731
    return r.choice([
        lambda: Case(f'Resultant[{A}, {B}, x]', [gp(f"polresultant({A},{B}+0*'x,x)"), python(f'flint.fmpz_poly({p}).resultant(flint.fmpz_poly({q}))')], exact=True),
        lambda: Case(f'Discriminant[{A}, x]', [gp(f'poldisc({A})'), sympy(f'discriminant({S(A)},x)')], exact=True),
        lambda: Case(f'Resultant[x^2 + a*x + {q[0]}, {A}, x]', [gp(f'polresultant(x^2+a*x+({q[0]}),{A},x)'), maxima(f'resultant(x^2+a*x+({q[0]}),{to(_read(A), "maxima")},x)')], 'function', vars={'a': (-3, 3)}),
        lambda: Case(f'Discriminant[x^{len(p)} + b*x + c, x]', gp(f'poldisc(x^{len(p)}+b*x+c,x)'), 'function', vars={'b': (-3, 3), 'c': (-3, 3)})])()

@kind('dividing polynomials')
def _(r):
    p, q = some_poly(r, r.randint(0, 6)), some_poly(r, r.randint(1, 3))
    A, B = poly(p), poly(q)
    return r.choice([
        lambda: Case(f'PolynomialQuotient[{A}, {B}, x]', [gp(f'({A})\\({B})'), maxima(f'quotient({A},{B},x)')], 'function', vars={'x': (-3, 3)}),
        lambda: Case(f'PolynomialRemainder[{A}, {B}, x]', [gp(f'({A})%({B})'), maxima(f'remainder({A},{B},x)')], 'function', vars={'x': (-3, 3)}),
        lambda: Case(f'PolynomialQuotientRemainder[{A}, {B}, x]', gp(f'[({A})\\({B}),({A})%({B})]'), 'function', vars={'x': (-3, 3)}),
        lambda: Case(f'PolynomialMod[{A}, {abs(q[-1]) + 4}]', [gp(f'lift(({A})*Mod(1,{abs(q[-1]) + 4}))')], 'function', vars={'x': (-3, 3)})])()

@kind('coefficients')
def _(r):
    p, n, k = some_poly(r, r.randint(1, 3)), r.randint(2, 12), r.randint(0, 9)
    A = f'({poly(p)})^{n}'
    return r.choice([
        lambda: Case(f'CoefficientList[{A}, x]', [gp(f'Vecrev({A})'), python(f'(flint.fmpz_poly({p})**{n}).coeffs()')], 'list', exact=True),
        lambda: Case(f'Coefficient[{A}, x, {k}]', [gp(f'polcoef({A},{k})'), maxima(f'coeff(expand({A}),x,{k})')], exact=True),
        lambda: Case(f'coefficient of x^{k} in {A}', gp(f'polcoef({A},{k})'), exact=True, page=True) if k else None,
        lambda: Case(f'Exponent[{A}, x]', gp(f'poldegree({A})'), exact=True),
        lambda: Case(f'Expand[({p[0]}*x + {n}*y - 1)^{n % 5 + 2}]', maxima(f'expand(({p[0]}*x+{n}*y-1)^{n % 5 + 2})'), 'function', vars={'x': (-3, 3), 'y': (-3, 3)})])()

@kind('partial fractions', 1.5)
def _(r):
    den = [f'({poly(some_poly(r, 1, 4))})' for _ in range(r.randint(1, 2))] + r.choice([[], ['x'], ['x^2'], ['(x^2 + 1)'], ['(x^2 + x + 1)^2'], ['(x - 1)^3'], [f'(x^2 - {r.choice([2, 3, 4, 9])})']])
    f = f'({poly(some_poly(r, r.randint(0, 5)))})/({"*".join(den)})'
    def tested(v):  # every term has a power of one irreducible polynomial below, and less above it than that
        S = '[' + ','.join(to(t, 'sympy') for t in terms(v)) + ']'
        return sympy(f'(simplify(sum({S})-({to(_read(f), "sympy")}))==0) and all((lambda n,d: degree(d,x)==0 or (len(factor_list(d)[1])==1 and degree(n,x)<degree(factor_list(d)[1][0][0],x)))(*fraction(together(t))) for t in {S})')
    return Case(r.choice(['Apart[{}]', 'Apart[{}]', 'Apart[{}, x]']).format(f), [tested, lambda v: maxima(f'ratsimp({to(v, "maxima")}-partfrac({to(_read(f), "maxima")},x))')], 'holds')

def terms(v):
    return [t for a in v.args for t in terms(a)] if isinstance(v, Call) and v.head == 'Plus' else [v]

@kind('common denominator')
def _(r):
    a, b, c, d = (poly(some_poly(r, r.choice([1, 2]), 5)) for _ in range(4))
    f = f'({a})/({b}) {r.choice("+-")} ({c})/({d})'
    g = f'(({a})*({b}))/(({b})*({d}))'
    w = {'x': (-3, 3)}
    return r.choice([
        lambda: Case(f'Together[{f}]', maxima(f'ratsimp({f})'), 'function', vars=w), lambda: Case(f'Cancel[{g}]', [gp(g)], 'function', vars=w),
        lambda: Case(f'Simplify[{g}]', maxima(f'ratsimp({g})'), 'function', vars=w),
        lambda: Case(f'Numerator[Together[{f}]]/Denominator[Together[{f}]]', gp(f), 'function', vars=w)])()

@kind('minimal polynomials')
def _(r):
    a, b, c = r.randint(2, 11), r.randint(2, 11), r.randint(1, 5)
    q, s = r.choice([(f'Sqrt[{a}] + Sqrt[{b}]', f'sqrt({a})+sqrt({b})'), (f'{a}^(1/3)', f'cbrt({a})'), (f'Sqrt[{a} + {c} Sqrt[{b}]]', f'sqrt({a}+{c}*sqrt({b}))'), (f'{a}/{b}', f'Rational({a},{b})'),
                     (f'{c} + {b} I', f'{c}+{b}*I'), (f'{a}^(1/3) + Sqrt[{b}]', f'cbrt({a})+sqrt({b})'), (f'({c} + Sqrt[{a}])/{b}', f'({c}+sqrt({a}))/{b}'), (f'1/(1 + {a}^(1/3))', f'1/(1+cbrt({a}))')])
    return Case(f'MinimalPolynomial[{q}, x]', sympy(f'minimal_polynomial({s},x)'), 'function', vars={'x': (-3, 3)})

@kind('basis of an ideal')
def _(r):
    a, b = r.randint(1, 5), r.randint(-4, 4)
    F = r.choice([[f'x^2 + y^2 - {a}', f'x - {b}*y'], [f'x*y - {a}', f'x + y - {b}'], [f'x^2 - y', f'x^3 - {a}*x*y + {b}'], [f'x^2 + {a}*y', f'y^2 - {b}*x'], [f'x + y + z - {a}', 'x*y + y*z + x*z', f'x*y*z - {b}'], [f'x^2 - {a}', f'x^3 - {b}']])
    V = ', '.join(n for n in 'xyz' if any(n in f for f in F))
    S = '[' + ','.join(f.replace('^', '**') for f in F) + ']'
    return Case(f'GroebnerBasis[{{{", ".join(F)}}}, {{{V}}}]', lambda v: sympy(f'(lambda V: groebner({to(v, "sympy")},*V,order="lex").exprs==groebner({S},*V,order="lex").exprs)([{V}])'), 'holds')

# ---- equations and systems

@kind('equations with known roots', 2)
def _(r):
    w = some(r, [[0, 0], [1, 1, 1], [-2, 2], [Q(1, 3), Q(1, 3), -1], [0], [10 ** 6, -10 ** 6], [Q(1, 1000), 1000], [1, 2, 3, 4, 5]], lambda: [Q(r.randint(-12, 12), r.choice([1, 1, 2, 3, 7])) for _ in range(r.randint(1, 4))])
    p = '*'.join(f'(x - ({Q(e)}))' for e in w)
    return r.choice([
        lambda: Case(f'Solve[Expand[{p}] == 0, x]', constant(w), 'set', multiplicity=False, exact=True),
        lambda: Case(f'Solve[{p} == 0, x, Reals]', constant(w), 'set', multiplicity=False, exact=True),
        lambda: Case(f'Solve[{p} == 0, x, Integers]', constant([e for e in w if Q(e).denominator == 1]), 'set', multiplicity=False, exact=True),
        lambda: Case(f'solve {p} = 0', constant(w), 'set', multiplicity=False, exact=True, page=True)])()

@kind('roots in closed form', 2)
def _(r):
    cs = r.choice([lambda: some_poly(r, 2), lambda: [r.randint(-20, 20), 0, 0, 1], lambda: [r.randint(1, 20), 0, r.randint(-9, 9), 0, 1], lambda: product([some_poly(r, 2), some_poly(r, 1)]), lambda: product([some_poly(r, 2), some_poly(r, 2)]),
                   lambda: some_poly(r, 3), lambda: [r.choice([1, -1, 2, -2, 16])] + [0] * r.randint(3, 5) + [1], lambda: some_poly(r, 4)])()
    p = poly(cs)
    return Case(f'Solve[{p} == 0, x]', gp(f'(p={p}; concat(apply(f->polroots(f)~,factor(p)[,1]~)))', digits=40), 'set', multiplicity=False, abs=1e-12)

@kind('roots as decimals', 1.5)
def _(r):
    cs = r.choice([lambda: some_poly(r, r.randint(3, 8)), lambda: [-1, -1, 0, 0, 0, 1], lambda: product([[-1, 1]] * 2 + [some_poly(r, 3)]), lambda: product([[-i, 1] for i in range(1, r.randint(6, 11))]),
                   lambda: [1, -10 ** 6, 1], lambda: [1, -10 ** 8, 0, 1], lambda: [Q(1, 10 ** 6), 0, -3, 1], lambda: product([[1000, -1001, 1000], [-1, 1000]])])()
    p = poly(cs)
    if r.random() < .25:
        return Case(f'NSolve[{p} == 0, x, Reals]', gp(f'(p={p}; concat(apply(f->polrootsreal(f)~,factor(p)[,1]~)))', digits=40), 'set', multiplicity=False, rel=1e-9, abs=1e-14)
    return Case(f'NSolve[{p} == 0, x]', gp(f'(p={p}; concat(apply(f->polroots(f)~,factor(p)[,1]~)))', digits=40), 'set', multiplicity=False, rel=1e-9, abs=1e-14)

@kind('digits of roots')
def _(r):
    k, a, b, n = r.randint(2, 5), r.randint(2, 99), r.randint(2, 30), r.choice([10, 20, 30, 50])
    q = r.choice([f'{a}^(1/{k})', f'Sqrt[{a}] - Sqrt[{a + 1}]', f'Sqrt[{a} + Sqrt[{b}]]', f'({a} + Sqrt[{b}])^{k}', f'1/(Sqrt[{a * a + 1}] - {a})', f'Sqrt[10^{a % 20 + 10} + 1] - 10^{(a % 20 + 10) // 2}'])
    return Case(f'N[{q}, {n}]', [gp(to(q, 'gp')), sympy(to(q, 'sympy'))], 'digits', digits=n) if not (n and q.startswith(tuple(f'{s * s}^(1/2)' for s in range(2, 10)))) else None

@kind('digits of polynomial roots')
def _(r):
    cs, n = some_poly(r, r.choice([3, 5, 5, 7])), r.choice([20, 30])
    p = poly(cs)
    return Case(f'N[Solve[{p} == 0, x, Reals], {n}]', gp(f'(p={p}; concat(apply(f->polrootsreal(f)~,factor(p)[,1]~)))', digits=50), 'check',
                check=lambda v, j, n=n: near(v, j, n), prepare=lambda v: v)

def near(v, j, n):
    """As many solutions as there are, and each within 10^(2-n) of its true value."""
    got = sorted(Q(s[0].args[1].re) if isinstance(s[0].args[1], Num) else None for s in v)
    want = sorted(e.re for e in j)
    if len(got) != len(want):
        return False, f'{len(got)} solutions against {len(want)}'
    worst = max((abs(a - b) / max(1, abs(b)) for a, b in zip(got, want)), default=0)
    return worst < Q(1, 10 ** (n - 2)), f'{n} digits were asked for and the error is {float(worst):.1e}'

@kind('equations with roots, bars and fractions', 1.5)
def _(r):
    a, b, c, d = r.randint(1, 5), r.randint(-9, 9), r.randint(-3, 3), r.randint(-6, 6)
    q, lhs = r.choice([
        (f'Sqrt[{a} x + {b}] == {c} x + {d}', 'root'), (f'Abs[{a} x + {b}] == {c} x + {d}', 'bar'), (f'Abs[x - {a}] + Abs[x + {abs(b)}] == {a + abs(b) + abs(d)}', 'bars'),
        (f'({a} x + {b})/(x + {d}) == {c}', 'over'), (f'1/(x - {a}) + 1/(x + {a}) == {c}', 'over2'), (f'(x^2 - {a * a})/(x - {a}) == {d}', 'hole')])
    # z3 knows real numbers with roots of polynomials: the solutions all fit, and there is no other
    body = {'root': f'(exists ((s Real)) (and (>= s 0) (= (* s s) (+ (* {a} x) {b})) (= s (+ (* {c} x) {d}))))', 'bar': f'(= (abs (+ (* {a} x) {b})) (+ (* {c} x) {d}))',
            'bars': f'(= (+ (abs (- x {a})) (abs (+ x {abs(b)}))) {a + abs(b) + abs(d)})', 'over': f'(and (not (= (+ x {d}) 0)) (= (+ (* {a} x) {b}) (* {c} (+ x {d}))))',
            'over2': f'(and (not (= x {a})) (not (= x (- {a}))) (= (* 2 x) (* {c} (- (* x x) {a * a}))))', 'hole': f'(and (not (= x {a})) (= (+ x {a}) {d}))'}[lhs]
    import re
    body = re.sub(r'(?<=[ (])-(\d+)', r'(- \1)', body)
    def smt(v):
        if v is True or not isinstance(v, list):
            raise Unreadable('not a list of solutions')
        if not all(isinstance(e, Num) and not e.dec for e in v):
            raise Unreadable('solutions that are no fractions')
        f = lambda e: f'(/ {e.re.numerator} {e.re.denominator})' if e.re >= 0 else f'(- (/ {-e.re.numerator} {e.re.denominator}))'  # noqa: E731
        other = ' '.join(f'(not (= x {f(e)}))' for e in v)
        return z3(f'(declare-const x Real)(assert (and {body} {other} true))(check-sat)')
    def fits(v):
        src = to(_read(re.sub(r'(?<=\d) x', '*x', q).replace('==', '-(') + ')'), 'sympy')
        return sympy(f'[simplify(({src}).subs(x,s))==0 if ({src}).subs(x,s).is_finite else False for s in {to(v, "sympy")}] or [True]')
    def both(v):
        j = smt(v)
        j.post = lambda t: [not t]
        return j
    def counted(v):
        """Z3 looks for another solution only beside fractions, so PARI counts the solutions where they are roots."""
        p, keep = {'root': (f'({c}*x+{d})^2-({a}*x+{b})', f'{c}*t+{d}>=0'), 'bar': (f'({a}*x+{b}-({c}*x+{d}))*({a}*x+{b}+({c}*x+{d}))', f'{c}*t+{d}>=0'),
                   'over2': (f'{c}*(x^2-{a * a})-2*x', f'abs(abs(t)-{a})>1e-30')}[lhs]
        return gp(f'(p={p}; if(p==0,error("every x"),#select(t->{keep},if(poldegree(p)<1,[],concat(apply(f->polrootsreal(f)~,factor(p)[,1]~)))))-{len(v)})')
    words = r.random() < .3
    return Case('solve ' + q.replace('==', '=').replace('Sqrt[', 'sqrt(').replace('Abs[', 'abs(').replace(']', ')') + ' for real x' if words else f'Solve[{q}, x, Reals]', [both, fits] + [counted] * (lhs in ('root', 'bar', 'over2')), 'holds', page=words, prepare=lambda v: solutions(v) if isinstance(v, list) and v and isinstance(v[0], list) else v)

def exactly(e, at):
    """A formula of sums and products at fractions."""
    if isinstance(e, Num) and not e.im and not e.dec:
        return e.re
    if isinstance(e, Sym):
        return at[e.name]
    if isinstance(e, Call) and e.head in ('Plus', 'Times'):
        a = [exactly(x, at) for x in e.args]
        return sum(a) if e.head == 'Plus' else math.prod(a)
    raise ValueError(f'no sum of products: {show(e)}')

@kind('linear systems', 1.5)
def _(r):
    n = r.choice([2, 2, 3, 4])
    m, b = [[r.randint(-6, 6) for _ in range(n)] for _ in range(n)], [r.randint(-9, 9) for _ in range(n)]
    how = r.random()
    if how < .2:
        m[-1], b[-1] = [3 * e for e in m[0]], 3 * b[0]
    elif how < .35:
        m[-1], b[-1] = [-2 * e for e in m[0]], 5 - 2 * b[0]
    names = 'xyzw'[:n]
    eqs = [' + '.join(f'({c})*{v}' for c, v in zip(row, names)) + f' == {e}' for row, e in zip(m, b)]
    def same(v, j):
        det, got = j[:2]
        det = plain(det)
        if det:
            return isinstance(v, list) and len(v) == 1 and plain([e.args[1] for e in sorted(v[0], key=lambda e: names.index(e.args[0].name))]) == plain(got)
        if got is False or got == []:
            return v == [] or v is False
        if not isinstance(v, list) or len(v) != 1 or len(v[0]) != whole(j[2]):
            return False, 'a family of solutions was expected, with as many names bound as the matrix has rank'
        rules = {e.args[0].name: e.args[1] for e in v[0]}
        for t in (Q(0), Q(1), Q(-7, 3)):
            at = {x: t * (i + 2) + i for i, x in enumerate(names) if x not in rules}
            at |= {x: exactly(e, at) for x, e in rules.items()}
            if any(sum(c * at[x] for c, x in zip(row, names)) != e for row, e in zip(m, b)):
                return False, f'the family does not fit at {at}'
        return True
    A = value(m)
    code = f'(a={to(A, "gp")}; b={to(value(b), "gp")}~; d=matdet(a); if(d,[d,(matsolve(a,b))~],[0,if(#matinverseimage(a,b),[1],[]),matrank(a)]))'
    return Case(f'Solve[{{{", ".join(eqs)}}}, {{{", ".join(names)}}}]', gp(code), 'check', check=same)

@kind('systems with curves', 1.5)
def _(r):
    a, b = r.randint(-6, 6), r.randint(-6, 6)
    s, p = a + b, a * b
    c = r.randint(1, 4)
    q, v = r.choice([
        ([f'x + y == {s}', f'x y == {p}'], [[a, b], [b, a]]), ([f'x^2 + y^2 == {a * a + b * b}', f'x + y == {s}'], [[a, b], [b, a]]),
        ([f'x - y == {a - b}', f'x y == {p}'], [[a, b], [-b, -a]]), ([f'y == x^2 - {s} x + {p}', 'y == 0'], [[a, 0], [b, 0]]),
        ([f'x^2 == {c * c}', f'y == x + {a}'], [[c, c + a], [-c, a - c]]), ([f'x^2 + y^2 == {c * c}', f'x == {c}'], [[c, 0]]),
        ([f'x^2 + y^2 == {2 * c * c}', f'x y == {c * c}'], [[c, c], [-c, -c]]), ([f'x^2 + y^2 == 0', f'x == {c}', 'y == 1'], [])])
    how = r.random()
    if how < .25:
        return Case(f'solve {q[0].replace("==", "=")} and {q[1].replace("==", "=")}', constant(v), 'set', multiplicity=False, page=True, exact=True) if len(q) == 2 else None
    return Case(f'Solve[{{{", ".join(q)}}}, {{x, y}}{", Reals" if how < .5 else ""}]', constant(v), 'set', multiplicity=False, exact=True)

@kind('systems solved with decimals', .7)
def _(r):
    a, b, c = r.randint(1, 9), r.randint(-4, 4), r.randint(1, 3)
    F = [f'x^2 + {c}*y^2 - {a}', r.choice([f'x*y - ({b})', f'y - x^2 + ({b})', f'x^3 - y + ({b})'])]
    # after a turn of the axes no two solutions share their x, so the resultant counts them
    turned = [f'subst({f},x,x+17*y)' for f in F]
    return Case(f'NSolve[{{{F[0]} == 0, {F[1]} == 0}}, {{x, y}}]', gp(f'(R=polresultant({turned[0]},{turned[1]},y); poldegree(R/gcd(R,deriv(R))))'), 'check',
                check=lambda v, j: fits_all(v, F) if len(v) == whole(j) else (False, f'{len(v)} solutions against {show(j)}'))

def fits_all(v, F):
    """Put every solution into the equations."""
    for s in v:
        env = {e.args[0].name: complex(float(e.args[1].re), float(e.args[1].im)) for e in s}
        for f in F:
            if abs(eval(f.replace('^', '**'), {}, env)) > 1e-10 * (1 + max(abs(t) for t in env.values()) ** 3):
                return False, f'{f} is not 0 at {env}'
    return True

@kind('equations with letters')
def _(r):
    a, b = r.randint(1, 9), r.randint(1, 9)
    w = {'a': (1, 3), 'c': (4, 6)}
    if r.random() < .6:
        q, j = r.choice([(f'a x + {b} == {a}', f'({a}-{b})/a'), (f'x/a + {b} == c', f'a*(c-{b})'), (f'(a x + {b})/(x + c) == {a + 20}', f'({a + 20}*c-{b})/(a-{a + 20})')])
        return Case(f'Solve[{q}, x]', gp(j), 'function', vars=w, prepare=lambda v: solutions(v)[0] if len(v) == 1 else v)
    q, j = r.choice([(f'x^2 == a^2 + {2 * b} a + {b * b}', f'[0,-(a+{b})^2]'), ('x^2 - (a + c) x + a c == 0', '[a+c,a*c]'), (f'x^2 + a x - {b} == 0', f'[-a,-{b}]')])
    def sum_and_product(v):
        u = solutions(v)
        return [Call('Plus', u), Call('Times', u)] if len(u) == 2 else v
    return Case(f'Solve[{q}, x]', gp(j), 'function', vars=w, prepare=sum_and_product)

# ---- inequalities and statements

@kind('inequalities', 2.5)
def _(r):
    op = r.choice(['<', '<=', '>', '>='])
    w = some(r, [[0, 0], [1, 1, 2], [-1, 1], [2, 2, 2], [0], [Q(1, 2), 3]], lambda: [Q(r.randint(-5, 5), r.choice([1, 1, 2])) for _ in range(r.randint(1, 4))])
    L = '*'.join(f'(x - ({Q(e)}))' for e in w)
    u, d, e = Q(r.randint(-4, 4)), r.randint(-4, 4), r.randint(1, 5)
    q, marks = r.choice([
        lambda: (f'Expand[{L}] {op} 0', w), lambda: (f'{L} {op} 0', w), lambda: (f'({L})/(x - ({u})) {op} 0', w + [u]), lambda: (f'1/(x - ({u})) {op} {e}', [u, u + Q(1, e)]),
        lambda: (f'Abs[x - ({u})] {op} {d}', [u - d, u + d]), lambda: (f'Abs[2 x - {e}] + Abs[x + {e}] {op} {3 * e}', [-e, Q(e, 2), Q(-e), Q(e), Q(5 * e, 3), Q(-e, 1)]), lambda: (f'x^2 + {e} {op} 0', [0]),
        lambda: (f'(x - ({u}))^2 {op} 0', [u]), lambda: (f'x^2 {op} {e}', [0]), lambda: (f'Sqrt[x - ({u})] {op} {d}', [u, u + d * d]), lambda: (f'{e} x - {d} {op} 7 x + 1', [Q(d + 1, e - 7)]), lambda: (f'x^3 - {e} x {op} 0', [0]),
        lambda: (f'{d} {op[0]} {e} x + 1 {op} {d + e if op[0] == "<" else d - e}', [Q(d - 1, e), Q((d + e if op[0] == '<' else d - e) - 1, e)])])()
    pts = sorted({Q(m) for m in marks} | {Q(m) + s * Q(1, k) for m in marks for s in (1, -1) for k in (1000, 7, 1)} | {Q(r.randint(-60, 60), 7) for _ in range(20)} | {Q(-10 ** 6), Q(10 ** 6)})
    def by_hand(p):  # a point where a side has no real value does not fulfil the inequality
        import re
        t = re.sub(r'(?<=[\d)]) x', '*x', q.replace('Expand[', '(').replace('] ' + op + ' 0', ') ' + op + ' 0') if 'Expand' in q else q)
        t = re.sub(r'(\d+)', r'Q(\1)', t.replace('^2', '**2').replace('^3', '**3')).replace('**Q(2)', '**2').replace('**Q(3)', '**3').replace('Abs[', 'abs(').replace('Sqrt[', 'root(').replace(']', ')')
        class No(Exception):
            pass
        class Root:  # compared with a number without a decimal
            def __init__(s, v):
                if v < 0:
                    raise No
                s.v = v
            def __lt__(s, o): return o > 0 and s.v < o * o
            def __le__(s, o): return o >= 0 and s.v <= o * o
            def __gt__(s, o): return not s <= o
            def __ge__(s, o): return not s < o
        try:
            return bool(eval(t, {'Q': Q, 'root': Root, 'abs': abs, 'x': p}))
        except (ZeroDivisionError, No):
            return False
    truth = [by_hand(p) for p in pts]
    def same(v, j):
        own = ends(v)
        for p, t in zip(pts + own, truth + [by_hand(p) for p in own]):
            got = holds_at(v, p)
            if got != t:
                return False, f'at x = {p} it is {t}, and the answer says {got}'
        return True
    if r.random() < .25 and 'Expand' not in q:
        return Case('solve ' + q.replace('Sqrt[', 'sqrt(').replace('Abs[', 'abs(').replace(']', ')'), constant(0), 'check', check=same, page=True)
    return Case(f'Reduce[{q}, x{r.choice([", Reals", ""])}]', constant(0), 'check', check=same)

def ends(v):
    """Places where a wrong answer shows: every fraction that stands in it, and both sides of every end that is no fraction."""
    out = set()
    def go(e):
        if isinstance(e, list):
            [go(a) for a in e]
        elif isinstance(e, Num) and not e.im:
            out.add(Q(e.re))
        elif isinstance(e, Call):
            if e.head in ('Less', 'LessEqual', 'Greater', 'GreaterEqual', 'Equal', 'Unequal'):
                for a in e.args:
                    try:
                        t = Q(number_at(a, {}, '')) if isinstance(a, Call) else None
                    except (Unreadable, ArithmeticError, ValueError):
                        t = None
                    if t is not None and abs(t) < 10 ** 20:
                        out.update(t + s * Q(1, 10 ** 9) for s in (1, -1))
            [go(a) for a in e.args]
    go(v)
    return sorted(out)

def holds_at(v, p, name='x'):
    """A condition at an exact point, a number for `name` or {name: number, ..}. Irrational ends are compared with 50 digits."""
    if isinstance(v, bool):
        return v
    if isinstance(v, Call) and v.head in ('And', 'Or'):  # the rest is not looked at once it is settled: 1/a after a != 0
        return all(holds_at(e, p, name) for e in v.args) if v.head == 'And' else any(holds_at(e, p, name) for e in v.args)
    if isinstance(v, Call) and v.head == 'Element' and getattr(v.args[1], 'name', '') == 'Integers':
        return Q(p[v.args[0].name] if isinstance(p, dict) else p).denominator == 1
    if isinstance(v, Call) and v.head == 'Not':
        return not holds_at(v.args[0], p, name)
    if isinstance(v, Call) and v.head in ('Less', 'LessEqual', 'Greater', 'GreaterEqual', 'Equal', 'Unequal'):
        from decimal import Decimal, localcontext
        with localcontext() as c:
            c.prec = 50
            a, b = (number_at(e, p, name) for e in v.args)
            d = a - b
            z = abs(d) < Decimal(10) ** -40
            return {'Less': not z and d < 0, 'LessEqual': z or d < 0, 'Greater': not z and d > 0, 'GreaterEqual': z or d > 0, 'Equal': z, 'Unequal': not z}[v.head]
    raise Unreadable(f'no condition: {show(v)}')

def number_at(e, p, name):
    from decimal import Decimal
    f = lambda q: Decimal(q.numerator) / Decimal(q.denominator)  # noqa: E731
    if isinstance(e, Num) and not e.im:
        return f(e.re)
    if isinstance(e, Sym) and (e.name in p if isinstance(p, dict) else e.name == name):
        return f(Q(p[e.name] if isinstance(p, dict) else p))
    if isinstance(e, Sym) and e.name in ('Infinity', '-Infinity'):
        return Decimal(10) ** 30 * (1 if e.name == 'Infinity' else -1)
    if isinstance(e, Call) and e.head == 'Plus':
        return sum((number_at(a, p, name) for a in e.args), Decimal(0))
    if isinstance(e, Call) and e.head == 'Times':
        return math.prod((number_at(a, p, name) for a in e.args), start=Decimal(1))
    if isinstance(e, Call) and e.head in ('Sqrt', 'Abs'):
        v = number_at(e.args[0], p, name)
        return v.sqrt() if e.head == 'Sqrt' else abs(v)
    if isinstance(e, Call) and e.head == 'Power' and isinstance(e.args[1], Num):
        b = number_at(e.args[0], p, name)
        if b > 0 or e.args[1].re.denominator == 1:
            return b ** f(e.args[1].re) if e.args[1].re.denominator != 1 else b ** int(e.args[1].re)
    raise Unreadable(f'no real number: {show(e)}')

@kind('inequalities in whole numbers', .7)
def _(r):
    a, b, c = r.randint(1, 60), r.randint(-9, 9), r.randint(1, 5)
    q, f = r.choice([(f'x^2 < {a}', f'x*x<{a}'), (f'x^2 <= {a} && x > 0', f'x*x<={a} and x>0'), (f'{b} < {c} x <= {b + a}', f'{b}<{c}*x<={b + a}'), (f'Abs[x - ({b})] < {c}', f'abs(x-({b}))<{c}'), (f'0 < {c + 1} x < {c}', '0>1')])
    def got(v):
        if v is False:
            return []
        es = v.args if isinstance(v, Call) and v.head == 'Or' else [v]
        if isinstance(v, Call) and v.head == 'And' and isinstance(v.args[0], Call) and v.args[0].head == 'Element':
            return [value(k) for k in range(-99, 99) if holds_at(v.args[1], k)]
        return [e.args[1] for e in es if isinstance(e, Call) and e.head == 'Equal' or (_ for _ in ()).throw(Unreadable(f'no list of numbers: {show(v)}'))]
    return Case(f'Reduce[{q}, x, Integers]', python(f'[x for x in range(-99,99) if {f}]'), 'set', prepare=got)

@kind('for all, there is', 1.5)
def _(r):
    a, b, c, d = (r.randint(-5, 5) for _ in range(4))
    op = r.choice(['<', '<=', '>', '>='])
    n = lambda v: str(v) if v >= 0 else f'(- {-v})'  # noqa: E731
    P, S = r.choice([(f'{a} x^2 + {b} x + {c}', f'(+ (* {n(a)} x x) (* {n(b)} x) {n(c)})'), (f'x^4 + {a} x^2 + {c}', f'(+ (* x x x x) (* {n(a)} x x) {n(c)})'), (f'x^3 + {b} x + {c}', f'(+ (* x x x) (* {n(b)} x) {n(c)})'),
                     (f'x^2 + {a} x y + y^2 + {d}', f'(+ (* x x) (* {n(a)} x y) (* y y) {n(d)})')])
    some_ = r.random() < .5
    vs = ['x', 'y'] if 'y' in P else ['x']
    Vq = vs[0] if len(vs) == 1 else '{x, y}'
    if some_:
        code = ''.join(f'(declare-const {v} Real)' for v in vs) + f'(assert ({op} {S} {n(b)}))(check-sat)'
        return Case(f'Resolve[Exists[{Vq}, {P} {op} {b}], Reals]', z3(code), 'bool')
    code = ''.join(f'(declare-const {v} Real)' for v in vs) + f'(assert (not ({op} {S} {n(b)})))(check-sat)'
    return Case(f'Resolve[ForAll[{Vq}, {P} {op} {b}], Reals]', z3(code, post=lambda t: not t), 'bool')

@kind('for which letter is there a solution', .7)
def _(r):
    a, c = r.randint(1, 5), r.randint(-9, 9)
    q, f = r.choice([(f'Exists[x, {a} x^2 + b x + {c} == 0]', lambda b: b * b - 4 * a * c >= 0), (f'ForAll[x, {a} x^2 + b x + {c} > 0]', lambda b: b * b - 4 * a * c < 0), (f'Exists[x, b x == {c}]', lambda b: b != 0 or c == 0), (f'Exists[x, x^2 + b < {c}]', lambda b: b < c)])
    pts = [Q(k, 7) for k in range(-140, 141, 3)] + [Q(k) for k in range(-20, 21)]
    return Case(f'Reduce[{q}, Reals]', constant(0), 'check', check=lambda v, j: next(((False, f'at b = {p}') for p in pts + ends(v) if holds_at(v, p, 'b') != f(p)), True))

@kind('conditions with letters', 1.5)
def _(r):
    c, d = r.randint(-4, 4), r.randint(1, 4)
    op = r.choice(['<', '<=', '>', '>='])
    import operator
    o = {'<': operator.lt, '<=': operator.le, '>': operator.gt, '>=': operator.ge}[op]
    q, f = r.choice([(f'a x == {c}', lambda a, x: a * x == c), (f'a x^2 == {d} a x', lambda a, x: a * x * x == d * a * x), ('x^2 == a^2', lambda a, x: x * x == a * a), (f'a x {op} {c}', lambda a, x: o(a * x, c)),
                     (f'(x - a) (x - {c}) {op} 0', lambda a, x: o((x - a) * (x - c), 0)), (f'Abs[x - a] {op} {d}', lambda a, x: o(abs(x - a), d)), (f'a/x {op} {d}', lambda a, x: x != 0 and o(a, d * x) if x > 0 else x != 0 and o(d * x, a)),
                     (f'(x - a)/(x - {c}) {op} 0', lambda a, x: x != c and o((x - a) * (x - c), 0)), (f'a x + {c} == {d} x + a', lambda a, x: a * x + c == d * x + a), (f'x^2 + a {op} 0', lambda a, x: o(x * x + a, 0)),
                     (f'x^2 - 2 a x + a^2 {op} 0', lambda a, x: o((x - a) ** 2, 0)), (f'a x^2 {op} {c}', lambda a, x: o(a * x * x, c)), (f'Max[x, a] {op} {c}', lambda a, x: o(max(x, a), c)), (f'{d} x - a {op} a x', lambda a, x: o(d * x - a, a * x))])
    grid = [Q(k, 2) for k in range(-12, 13)]
    pts = [(a, x) for a in grid for x in grid] + [(a, a * s + t) for a in grid for s in (1, -1) for t in (0, d, -d, Q(1, 1000), Q(-1, 1000))] + [(a, Q(c) / a) for a in grid if a] + [(a, a / d) for a in grid] + [(a, (a - c) / (a - d)) for a in grid if a != d]
    def same(v, j):
        for a, x in pts + [(a, x) for a in ends(v) for x in grid] + [(a, x) for a in grid for x in ends(v)]:
            got = holds_at(v, {'a': a, 'x': x})
            if got != f(a, x):
                return False, f'at a = {a}, x = {x} it is {f(a, x)}, and the answer says {got}'
        return True
    return Case(f'Reduce[{q}, x{r.choice([", Reals", ""])}]', constant(0), 'check', check=same)

@kind('regions of the plane')
def _(r):
    a, b, op, oq = r.randint(1, 5), r.randint(-3, 3), r.choice(['<', '<=']), r.choice(['<', '<=', '>', '>='])
    q = r.choice([f'x^2 + y^2 {op} {a * a} && x + y {oq} {b}', f'y {oq} x^2 && y {op} {a}', f'x*y {oq} {b}', f'Abs[x] + Abs[y] {op} {a}', f'x^2 - y^2 {oq} {b}', f'(x - {b})^2 + y^2 {op} {a * a} || x == {a + 9}', f'x {oq} {b} && y {op} {a} && x == {b} + y', f'y^2 {op} x && x {op} {a}'])
    grid = [Q(k, 2) for k in range(-12, 13)]
    truth = _read(q)
    def same(v, j):
        more = sorted(set(grid) | set(ends(v)))
        for x in more:
            for y in more:
                want, got = holds_at(truth, {'x': x, 'y': y}), holds_at(v, {'x': x, 'y': y})
                if want != got:
                    return False, f'at x = {x}, y = {y} it is {want}, and the answer says {got}'
        return True
    return Case(f'Reduce[{q}, {{x, y}}, Reals]', constant(0), 'check', check=same)

@kind('for all there is')
def _(r):
    a, b = r.randint(-3, 3), r.randint(-3, 3)
    n = lambda v: str(v) if v >= 0 else f'(- {-v})'  # noqa: E731
    op = r.choice(['<', '<=', '>', '>='])
    q, t = r.choice([(f'x + y {op} {a}', f'({op} (+ x y) {n(a)})'), (f'x y {op} {a}', f'({op} (* x y) {n(a)})'), (f'x^2 + y {op} {b}', f'({op} (+ (* x x) y) {n(b)})'), (f'x^2 - y^2 {op} {a}', f'({op} (- (* x x) (* y y)) {n(a)})'),
                     (f'x^2 + {abs(a)} y^2 {op} {b} x', f'({op} (+ (* x x) (* {abs(a)} y y)) (* {n(b)} x))'), (f'(x - {abs(b)}) y {op} {a}', f'({op} (* (- x {abs(b)}) y) {n(a)})')])
    u, v = r.choice([('ForAll', 'Exists'), ('Exists', 'ForAll')])
    return Case(f'Resolve[{u}[x, {v}[y, {q}]], Reals]', z3(f'(assert ({u.lower()} ((x Real)) ({v.lower()} ((y Real)) {t})))(check-sat)'), 'bool')

@kind('all whole solutions', 1.2)
def _(r):
    n, c = some(r, [0, 1, 7, 25, 50, 3], lambda: r.randint(-30, 120)), r.randint(1, 5)
    q, e, known = r.choice([(f'x^2 + y^2 == {n}', f'x*x+y*y=={n}', True), (f'x y == {n}', f'x*y=={n}', n != 0), (f'x^2 + {c} y^2 == {n}', f'x*x+{c}*y*y=={n}', True), (f'x^2 + x y + y^2 == {n}', f'x*x+x*y+y*y=={n}', True),
                            (f'x^2 == y^2 + {n}', f'x*x==y*y+{n}', n != 0), (f'x^2 + y^2 <= {c}', f'x*x+y*y<={c}', True), (f'(x - {c}) (y + 1) == {n}', f'(x-{c})*(y+1)=={n}', n != 0), (f'Abs[x] + Abs[y] == {c}', f'abs(x)+abs(y)=={c}', True)])
    return Case(f'Reduce[{q}, {{x, y}}, Integers]', python(box(e, -130, 131)), 'set', prepare=pairs) if known else None

@kind('one solution or none')
def _(r):
    a, b, c = r.randint(-9, 30), r.randint(1, 6), r.randint(-9, 9)
    whole_, n = r.random() < .5, lambda v: str(v) if v >= 0 else f'(- {-v})'  # noqa: E731
    q, t = r.choice([(f'x^2 + y^2 == {a}', f'(= (+ (* x x) (* y y)) {n(a)})'), (f'x^2 + {b} y^2 < {c}', f'(< (+ (* x x) (* {b} y y)) {n(c)})'), (f'{2 * b} x + {4 * b} y == {a}', f'(= (+ (* {2 * b} x) (* {4 * b} y)) {n(a)})'),
                     (f'x + y == {a} && x y == {c}', f'(and (= (+ x y) {n(a)}) (= (* x y) {n(c)}))'), (f'{b} x > {c} && {b} x < {c + 2}', f'(and (> (* {b} x) {n(c)}) (< (* {b} x) {n(c + 2)}) (= y y))'), (f'x^3 == {a} && y == x', f'(and (= (* x x x) {n(a)}) (= y x))')])
    D, T = ('Integers', 'Int') if whole_ else ('Reals', 'Real')
    names = '{x, y}' if 'y' in q else 'x'
    truth = _read(__import__('re').sub(r'(?<=[\d)a-z]) (?=[a-z(])', '*', q))
    def same(v, j):
        if not v:
            return j is False, 'there is a solution'
        p = {e.args[0].name: e.args[1] for e in v[0]}
        if whole_ and not all(isinstance(e, Num) and e.re.denominator == 1 for e in p.values()):
            return False, 'not whole'
        full = put(truth, p)
        return bool(j) and holds_at(full, 0), 'the instance does not fit'
    smt = ('' if whole_ else '') + f'(declare-const x {T})(declare-const y {T})(assert {t})' + ('(assert (and (< (- 99) x 99) (< (- 99) y 99)))' if whole_ else '') + '(check-sat)'
    return Case(f'FindInstance[{q}, {names}, {D}]', z3(smt), 'check', check=same)

def put(e, p):
    """Values in place of names."""
    if isinstance(e, Sym):
        return p.get(e.name, e)
    return Call(e.head, [put(a, p) for a in e.args]) if isinstance(e, Call) else e

@kind('simplify under a condition', 1.5)
def _(r):
    a, b = r.randint(2, 5), r.randint(1, 5)
    where, lo, hi = r.choice([('x > 0', 0, 4), ('x < 0', -4, 0), (f'x > {b}', b, b + 5), (f'x < {-b}', -b - 5, -b), ('-1 < x < 1', -1, 1), ('Element[x, Reals]', -4, 4)])
    q = r.choice(['Sqrt[x^2]', f'Sqrt[x^{2 * a}]', f'Log[x^{a}]', f'(x^{a})^(1/{a})', 'Abs[x]', f'Abs[x - {b}]', f'Sqrt[(x - {b})^2]', 'Sign[x]', 'ArcTan[x] + ArcTan[1/x]', f'Log[Exp[{a}*x]]', f'Abs[x]^{a}', f'Sqrt[x]*Sqrt[x + {b}]', f'Max[x, {b}]', 'Sqrt[1/x]*Sqrt[x]', 'ArcSin[Sin[x]]',
                  f'Sqrt[x^2 - {2 * b}*x + {b * b}]', f'Log[x] + Log[{b}]', 'x/Abs[x]', f'Log[x^2]/Log[x^{2 * a}]', '(x^2)^(3/2)', f'Sqrt[-x]^2', f'(-x)^(1/3)', 'ArcTan[Tan[x]]', f'Abs[x]*Abs[x + {b}]', f'Sqrt[1 - x^2]/Sqrt[1 - x]'])
    return Case(f'{r.choice(["Simplify", "FullSimplify", "Refine"])}[{q}, {where}]', constant(_read(q)), 'function', vars={'x': (Q(lo), Q(hi))})

@kind('exponents and logarithms', 1.5)
def _(r):
    a, b, c, k = r.randint(2, 7), r.randint(1, 5), r.randint(-4, 4), r.randint(1, 4)
    p, s = r.randint(-5, 9), r.randint(-5, 9)
    logs = [Call('Log', [Num(v)]) for v in {p, s} if v > 0]
    q, v = r.choice([(f'{a}^({b} x + {c}) == {a ** k}', [Q(k - c, b)]), (f'Exp[2 x] - ({p + s}) Exp[x] + ({p * s}) == 0', logs), (f'Log[x] + Log[x + {k}] == Log[{b * (b + k)}]', [b]), (f'Log[x]^2 == {b * b}', [Call('Exp', [Num(b)]), Call('Exp', [Num(-b)])]),
                     (f'Log[{a}, x] == {k}', [a ** k]), (f'{a}^x == {b + 20}', [Call('Times', [Call('Log', [Num(b + 20)]), Call('Power', [Call('Log', [Num(a)]), Num(-1)])])]), (f'Exp[x] == {-k}', []), (f'x Exp[x] == 0', [0]), (f'Exp[x^2] == Exp[{b * b}]', [b, -b]),
                     (f'(x - {k}) Log[x] == 0', sorted({1, k})), (f'Log[x - {k}] == Log[{2 * k} - x]', [Q(3 * k, 2)]), (f'Log[x^2] == {2 * b}', [Call('Exp', [Num(b)]), Call('Times', [Num(-1), Call('Exp', [Num(b)])])]), (f'{a}^(x^2) == {a ** (k * k)}', [k, -k]), (f'4^x - {2 ** k + 2 ** b} 2^x + {2 ** (k + b)} == 0', sorted({k, b}))])
    return Case(f'Solve[{q}, x, Reals]', constant(v), 'set', multiplicity=False, exact=True)

@kind('angles that solve an equation')
def _(r):
    k, (f, w, n) = r.choice([1, 1, 2, 3]), r.choice([('Sin', ('1/2', '-1/2', '0', '1', '-1', 'Sqrt[3]/2', 'Sqrt[2]/2', '2'), 2), ('Cos', ('1/2', '-1/2', '0', '1', '-1', 'Sqrt[3]/2', '-Sqrt[2]/2', '3'), 2), ('Tan', ('1', '-1', '0', 'Sqrt[3]'), 1)])
    c = r.choice(w)
    q = f'{f}[{k}*x] == {c}'
    def same(v, j):
        """Every solution of j (all in one turn) is on the list with whole numbers for C[1], and the list has no other."""
        if not isinstance(v, list):
            return False, 'no list'
        got = set()
        for s in v:
            e = s[0].args[1]
            for m in range(-12, 13):
                t = Q(str(round(float(angle(e, m)), 9)))
                if 0 <= t < Q('6.283185306'):
                    got.add(round(float(t), 6))
        want = {round(float(e.re), 6) for e in j}
        return got == want, f'{sorted(got)} against {sorted(want)}'
    F = {'Sin': 'sin', 'Cos': 'cos', 'Tan': 'tan'}[f]
    grid = f'[mp.pi*i/{12 * k} for i in range({24 * k}) if abs(mp.cos({k}*mp.pi*i/{12 * k}))>1e-9 or "{F}"!="tan"]'
    return Case(f'Solve[{q}, x]', sympy(f'[t for t in {grid} if abs(mp.{F}({k}*t)-mp.mpf(1)*({to(c, "sympy").replace("sqrt", "mp.sqrt").replace("Rational", "mp.fraction")}))<1e-20]'), 'check', check=same)

def angle(e, m):
    """A formula in C[1] and Pi as a machine number."""
    if isinstance(e, Num):
        return float(e.re)
    if isinstance(e, Sym) and e.name == 'Pi':
        return math.pi
    if isinstance(e, Call) and e.head == 'C':
        return m
    if isinstance(e, Call) and e.head in ('Plus', 'Times'):
        a = [angle(x, m) for x in e.args]
        return sum(a) if e.head == 'Plus' else math.prod(a)
    raise Unreadable(f'no angle: {show(e)}')

@kind('systems in three unknowns', .7)
def _(r):
    w = [r.randint(-4, 5) for _ in range(3)]
    a, b, c = w
    perms = [list(p) for p in set(itertools.permutations(w))]
    q, v = r.choice([([f'x + y + z == {a + b + c}', f'x y + y z + z x == {a * b + b * c + a * c}', f'x y z == {a * b * c}'], perms), ([f'x + y == {a + b}', f'x y == {a * b}', f'z == x + {c}'], [[a, b, a + c], [b, a, b + c]]),
                     ([f'x^2 == {a * a}', f'y == x + {b}', f'z == x y'], [[a, a + b, a * (a + b)], [-a, b - a, -a * (b - a)]]), ([f'x y == 0', f'x + y == {a}', f'z == {b}'], [[a, 0, b], [0, a, b]])])
    return Case(f'Solve[{{{", ".join(q)}}}, {{x, y, z}}]', constant(v), 'set', multiplicity=False, exact=True)

# ---- rewriting

@kind('nested roots')
def _(r):
    a, b = sorted(r.sample(range(2, 30), 2))
    c = r.randint(1, 9)
    q = r.choice([f'Sqrt[{a + b} + 2*Sqrt[{a * b}]]', f'Sqrt[{a + b} - 2*Sqrt[{a * b}]]', f'Sqrt[{a * a * b}]', f'1/(Sqrt[{a}] + Sqrt[{b}])', f'Sqrt[{a}]*Sqrt[{b}]/Sqrt[{a * b * c * c}]', f'Sqrt[{a}/{b}]', f'({a ** 3 * b})^(1/3)', f'(Sqrt[{a}] + {c})^3', f'(Sqrt[{b}] + {c})/(Sqrt[{b}] - {c})' if b != c * c else f'Sqrt[{b}]', f'(-{a ** 3})^(1/3)', f'(1 + I*Sqrt[3])^{c}', f'({2 + c} + Sqrt[{(2 + c) ** 2 - 1}])^(1/2)'])
    return Case(f'{r.choice(["Simplify", "FullSimplify", "Simplify"])}[{q}]', [gp(to(q, 'gp')), sympy(to(q, 'sympy'))], exact=True)

@kind('rewriting with letters', 2)
def _(r):
    a, b = r.randint(2, 6), r.randint(1, 5)
    f = r.choice(['Simplify', 'FullSimplify'])
    q = r.choice([f'Sqrt[x^{2 * b}]', f'(x^{a} - 1)/(x - 1)', f'Sin[x]^{a} + Cos[x]^{a}', 'Sin[x]^4 - Cos[x]^4', f'Log[x^{a}]', f'Log[Exp[{a}*x]]', f'(x^{a})^(1/{a})', f'Sqrt[x^2 + {2 * b}*x + {b * b}]', f'ArcTan[Tan[{b}*x]]', 'ArcSin[Sin[x]]',
                  f'Exp[{a}*Log[x]]', 'Cos[2*x] + 2*Sin[x]^2', '(1 + Tan[x]^2)*Cos[x]^2', f'Sin[{a}*x]/Sin[x]', f'x^(1/{a})*x^(1/{b + 1})', f'Abs[x]^{2 * b}', f'Sqrt[x]*Sqrt[x - {b}]', f'Sqrt[x*(x - {b})]', f'Log[x] + Log[x + {b}]', 'Sqrt[1/x]', 'Sign[x]*Abs[x]',
                  'Cosh[x]^2 - Sinh[x]^2', '(Exp[2*x] - 1)/(Exp[x] + 1)', '1/Sqrt[x^2]', f'Floor[x + {b}]', 'ArcTan[x] + ArcTan[1/x]', f'(-x)^(1/{a})', f'(x^{a} - {b}^{a})/(x - {b})', f'Sqrt[x]*Sqrt[1/x]', f'Sqrt[-x]*Sqrt[-{b}]', 'Exp[I*x] + Exp[-I*x]',
                  f'Log[x/{b}] - Log[x]', f'Sqrt[x^2]/x', f'ArcCos[Cos[x]]', f'Log[1/x] + Log[x]', f'(x^2)^(1/{a + 1})', f'Max[x, {b}] + Min[x, {b}]', f'Tan[x]*Cot[x]', f'Sin[x + {a}*Pi]', f'Cos[x]/(1 - Sin[x]) - (1 + Sin[x])/Cos[x]'])
    return Case(f'{f}[{q}]', constant(_read(q)), 'function', vars={'x': (Q(-3), Q(3))} if r.random() < .7 else None)

@kind('values from equations')
def _(r):
    a, b, k = r.randint(-9, 9), r.randint(-9, 9), r.randint(2, 6)
    s, p = a + b, a * b
    return r.choice([
        lambda: Case(f'if x + y = {s} and x y = {p} what is x^{k} + y^{k}', python(f'({a})**{k}+({b})**{k}'), page=True, exact=True),
        lambda: Case(f'x + 1/x = {k + 1}, find x^{k} + 1/x^{k}', sympy(f'(lambda u: expand(u**{k}+(Rational({k + 1})-u)**{k}))(({k + 1}+sqrt({(k + 1) ** 2 - 4}))/2)'), page=True, exact=True),
        lambda: Case(f'Eliminate[{{x == t + {a}, y == t^2 + {b}}}, t]', lambda v: sympy(f'expand(({to(v.args[0], "sympy")}-({to(v.args[1], "sympy")})).subs({{x:t+({a}),y:t**2+({b})}}))'), 'holds')])()

# ---- permutations and groups

def cycles(p):
    """A permutation as a list of images, in cycles."""
    seen, out = set(), []
    for i in range(1, len(p) + 1):
        c = []
        while i not in seen:
            seen.add(i)
            c.append(i)
            i = p[i - 1]
        if len(c) > 1:
            out.append(c)
    return out

def perm(r, n=None):
    p = list(range(1, (n or r.randint(3, 9)) + 1))
    r.shuffle(p)
    return p

W = lambda cs: 'Cycles[{' + ', '.join('{' + ', '.join(map(str, c)) + '}' for c in cs) + '}]'  # noqa: E731
G = lambda cs: ''.join('(' + ','.join(map(str, c)) + ')' for c in cs) or '()'  # noqa: E731
images = lambda n: lambda v: value(moved(v, n))  # noqa: E731

def moved(v, n):
    p = list(range(1, n + 1))
    if not (isinstance(v, Call) and v.head == 'Cycles'):
        raise Unreadable(f'no cycles: {show(v)}')
    for c in plain(v.args[0]):
        for a, b in zip(c, c[1:] + c[:1]):
            p[int(a) - 1] = int(b)
    return p

@kind('permutations', 2)
def _(r):
    n = r.randint(3, 9)
    p, q = perm(r, n), perm(r, n)
    a, b = cycles(p), cycles(q)
    k = r.randint(-5, 9)
    row = ' '.join(map(str, p))
    L = '{' + ', '.join(map(str, p)) + '}'
    return r.choice([
        lambda: Case(f'PermutationProduct[{W(a)}, {W(b)}]', [gap(f'List([1..{n}],i->i^({G(a)}*{G(b)}))'), python(f'[{q}[i-1] for i in {p}]')], 'list', prepare=images(n)),
        lambda: Case(f'InversePermutation[{W(a)}]', gap(f'List([1..{n}],i->i^(({G(a)})^-1))'), 'list', prepare=images(n)),
        lambda: Case(f'PermutationPower[{W(a)}, {k}]', gap(f'List([1..{n}],i->i^(({G(a)})^{k}))'), 'list', prepare=images(n)),
        lambda: Case(f'PermutationOrder[{W(a)}]', [gap(f'Order({G(a)})'), python(f'import math\nmath.lcm(*[1]+{[len(c) for c in a]})')], exact=True),
        lambda: Case(f'PermutationCycles[{L}]', gap(f'List([1..{n}],i->i^({G(a)}))'), 'list', prepare=images(n)),
        lambda: Case(f'Signature[{L}]', [gap(f'SignPerm(PermList({p}))'), sympy(f'LeviCivita(*{p})')], exact=True),
        lambda: Case(f'how many swaps to sort {row}', python(f'{n}-{len(a) + sum(1 for i, e in enumerate(p, 1) if i == e)}'), page=True, exact=True),
        lambda: Case(f'write {G(a).replace(",", " ")}{G(b).replace(",", " ")} as disjoint cycles', gap(f'List([1..{n}],i->i^({G(a)}*{G(b)}))'), 'list', page=True, prepare=images(n)) if a and b else None,
        lambda: Case(f'AdjacentSwaps[{L}]', python(f'sum({p}[i]>{p}[j] for i in range({n}) for j in range(i+1,{n}))'), exact=True),
        lambda: Case(f'Permute[{{{", ".join("abcdefghi"[:n])}}}, {W(a)}]', gap(f'List([1..{n}],i->i^(({G(a)})^-1))'), 'list', prepare=lambda v: value(['abcdefghi'.index(e.name) + 1 for e in v]))])()

@kind('groups made of permutations')
def _(r):
    n = r.randint(3, 8)
    gs = [c for c in (cycles(perm(r, n)) for _ in range(r.randint(1, 3))) if c]
    if r.random() < .4:
        gs = r.choice([[[list(range(1, n + 1))]], [[list(range(1, n + 1))], [[1, 2]]], [[[1, 2], [3, 4]], [[1, 3], [2, 4]]], [[list(range(1, 12))], [[3, 7, 11, 8], [4, 10, 5, 6]]], [[[1, 2, 3]], [[3, 4, 5]]], [[[1, 2, 3, 4, 5, 6, 7]], [[2, 3, 5], [4, 7, 6]]]])
    if not gs:
        return None
    P, g = f'PermutationGroup[{{{", ".join(map(W, gs))}}}]', f'Group({",".join(map(G, gs))})'
    return Case(f'GroupOrder[{P}]', [gap(f'Size({g})'), sympy(f'__import__("sympy.combinatorics",fromlist=["x"]).PermutationGroup(*[__import__("sympy.combinatorics",fromlist=["x"]).Permutation(c,size={max(e for h in gs for c in h for e in c)}) for c in {[[[e - 1 for e in c] for c in h] for h in gs]}]).order()')], exact=True)

GROUPS = [('S3', 'SymmetricGroup(3)'), ('S4', 'SymmetricGroup(4)'), ('A4', 'AlternatingGroup(4)'), ('A5', 'AlternatingGroup(5)'), ('D4', 'DihedralGroup(8)'), ('D5', 'DihedralGroup(10)'), ('D6', 'DihedralGroup(12)'), ('Q8', 'QuaternionGroup(8)'), ('Z12', 'CyclicGroup(12)'),
          ('Z2 x Z4', 'AbelianGroup([2,4])'), ('GL(2,3)', 'GL(2,3)'), ('SL(2,3)', 'SL(2,3)'), ('S5', 'SymmetricGroup(5)'), ('Z2 x Z2 x Z2', 'AbelianGroup([2,2,2])'), ('D7', 'DihedralGroup(14)'), ('GL(2,2)', 'GL(2,2)'), ('SL(2,5)', 'SL(2,5)'), ('S3 x Z2', 'DirectProduct(SymmetricGroup(3),CyclicGroup(2))')]

def commas(t):
    """Commas that stand in no bracket."""
    return sum(c == ',' and t[:i].count('(') == t[:i].count(')') for i, c in enumerate(t))

@kind('groups with a name')
def _(r):
    q, g = r.choice(GROUPS)
    w, h = r.choice(GROUPS)
    return r.choice([
        lambda: Case(f'order of the group {q}', gap(f'Size({g})'), page=True, exact=True),
        lambda: Case(f'describe {q}', gap(f'NrConjugacyClasses({g})'), page=True, prepare=found('Conjugacy classes')),
        lambda: Case(f'describe {q}', gap(f'Sum(ConjugacyClassesSubgroups({g}),Size)'), page=True, prepare=found('Subgroups')),
        lambda: Case(f'describe {q}', gap(f'Size(Centre({g}))'), page=True, prepare=lambda v: found('Elements')(v) if found('Commute with all')(v) == 'all elements' else value(commas(found('Commute with all')(v)) + 1)),
        lambda: Case(f'describe {q}', gap(f'IsAbelian({g})'), 'bool', page=True, prepare=found('Commutative')),
        lambda: Case(f'is {q} isomorphic to {w}', gap(f'IsomorphismGroups({g},{h})<>fail'), 'bool', page=True, prepare=found('Isomorphic'))])()

# ---- finite fields

@kind('finite fields')
def _(r):
    p, d = r.choice([(2, 2), (2, 3), (2, 4), (3, 2), (5, 2), (3, 3), (2, 8)])
    m = r.choice([7, 12, 26, 30, 101])
    n = r.randint(1, 6)
    u = r.randrange(1, m)
    return r.choice([
        lambda: Case(f'is Z_{m} a field', gp(f'isprime({m})'), 'bool', page=True, prepare=lambda v: v if isinstance(v, bool) else found('Field')(v)),
        lambda: Case(f'Length[InvertibleElements[IntegersModulo[{m}]]]', gp(f'eulerphi({m})'), exact=True),
        lambda: Case(f'Length[ZeroDivisors[IntegersModulo[{m}]]]', python(f'sum(1 for a in range(1,{m}) if any(a*b%{m}==0 for b in range(1,{m})))'), exact=True),
        lambda: Case(f'ValueIn[1/{u}, IntegersModulo[{m}]]', python(f'pow({u},-1,{m})'), exact=True) if math.gcd(u, m) == 1 else None,
        lambda: Case(f'ValueIn[{u}^{n + 9}, IntegersModulo[{m}]]', gp(f'lift(Mod({u},{m})^{n + 9})'), exact=True) if math.gcd(u, m) == 1 else None,
        lambda: Case(f'Length[IrreduciblePolynomials[IntegersModulo[{p}], {n}]]', [gp(f'sumdiv({n},d,moebius(d)*{p}^({n}/d))/{n}'), gap(f'Sum(DivisorsInt({n}),d->MoebiusMu(d)*{p}^({n}/d))/{n}')], exact=True)])()

@kind('field elements')
def _(r):
    p, h = r.choice([(2, 'x^2+x+1'), (2, 'x^3+x+1'), (2, 'x^3+x^2+1'), (3, 'x^2+1'), (2, 'x^4+x+1'), (5, 'x^2+2'), (3, 'x^2+x+2'), (2, 'x^8+x^4+x^3+x+1')])
    d = int(h[2])
    a, b = (poly([r.randrange(p) for _ in range(d)]) for _ in range(2))
    if a == '0' or b == '0' or 'x' not in a:
        return None
    q = p ** d
    k = r.randint(2, 40)
    F = lambda t: f'Mod(Mod(1,{p})*({t}),Mod(1,{p})*({h}))'  # noqa: E731
    e, g = r.choice([(f'({a})*({b})', f'{F(a)}*{F(b)}'), (f'({a})^{k}', f'{F(a)}^{k}'), (f'1/({a})', f'{F(a)}^{q - 2}'), (f'({a})/({b})', f'{F(a)}*{F(b)}^{q - 2}')])
    return Case(f'ValueIn[{e}, FiniteField[{p}, {h}]]', lambda v: gp_says(f'{F(to(v, "gp"))}=={g}'), 'holds')

# ---- counting

COUNTING = {  # Quod: PARI, and another way
    'Binomial[{n}, {k}]': ('binomial({n},{k})', 'sympy.binomial({n},{k})'), 'StirlingS2[{n}, {k}]': ('stirling({n},{k},2)', None), 'StirlingS1[{n}, {k}]': ('stirling({n},{k})', None),
    'BellB[{n}]': ('sum(k=0,{n},stirling({n},k,2))', None), 'CatalanNumber[{n}]': ('binomial(2*{n},{n})/({n}+1)', None), 'PartitionsP[{n}]': ('numbpart({n})', None),
    'PartitionsQ[{n}]': ('polcoef(prod(i=1,{n},1+x^i+O(x^({n}+1)))+0*x,{n})', None), 'Subfactorial[{n}]': ('{n}!*sum(k=0,{n},(-1)^k/k!)', None), 'Fibonacci[{n}]': ('fibonacci({n})', None),
    'Fibonacci[-{n}]': ('fibonacci(-{n})', None), 'LucasL[{n}]': ('fibonacci({n}-1)+fibonacci({n}+1)', None), 'LucasL[-{n}]': ('fibonacci(-{n}-1)+fibonacci(-{n}+1)', None), 'BernoulliB[{n}]': ('bernfrac({n})', None),
    'HarmonicNumber[{n}]': ('sum(k=1,{n},1/k)', None), 'HarmonicNumber[{n}, {k}]': ('sum(i=1,{n},1/i^{k})', None), 'Binomial[-{n}, {k}]': ('binomial(-{n},{k})', None), 'Binomial[{n}/2, {k}]': ('binomial({n}/2,{k})', None),
    '{n}!!': ('prod(i=0,({n}-1)\\2,{n}-2*i)', None), 'Multinomial[{n}, {k}, 3]': ('({n}+{k}+3)!/({n}!*{k}!*3!)', None), 'EulerE[{n}]': ('{n}!*polcoef(1/cosh(x+O(x^({n}+2))),{n})', None),
    'Length[IntegerPartitions[{k}]]': ('numbpart({k})', None), 'IntegerPartitions[{k}, {{3}}]//Length': ('#partitions({k},,[3,3])', None), 'Pochhammer[{n}/3, {k}]': ('prod(i=0,{k}-1,{n}/3+i)', None)}
GAPS = {'StirlingS2[{n}, {k}]': 'Stirling2({n},{k})', 'StirlingS1[{n}, {k}]': '(-1)^({n}-{k})*Stirling1({n},{k})', 'BellB[{n}]': 'Bell({n})', 'PartitionsP[{n}]': 'NrPartitions({n})', 'Fibonacci[{n}]': 'Fibonacci({n})', 'BernoulliB[{n}]': 'Bernoulli({n})',
        'LucasL[{n}]': 'Lucas(1,-1,{n})[2]', 'Subfactorial[{n}]': 'NrDerangements([1..{n}])', 'Binomial[{n}, {k}]': 'Binomial({n},{k})', 'Binomial[-{n}, {k}]': 'Binomial(-{n},{k})'}

@kind('numbers that count', 3)
def _(r):
    q = r.choice(list(COUNTING))
    n, k = some(r, [0, 1, 2, 3, 100, 60, 61], lambda: r.randint(0, 150)), r.choice([0, 1, 2, 3, 5, 10, 20, r.randint(0, 40)])
    if 'Partitions[{k}, ' in q:
        k = k or 7  # of 0 there is no partition into 3 parts, and PARI says 1
    if n == 0 and ('-{n}' in q):
        n = n or 3
    t = lambda s: s.replace('{n}', str(n)).replace('{k}', str(k)).replace('{{', '{').replace('}}', '}')  # noqa: E731
    return Case(t(q), [gp(t(COUNTING[q][0]))] + ([gap(t(GAPS[q]))] if q in GAPS and not (q.startswith('Subf') and n > 60) else []), exact=True)

@kind('counting in words', 3)
def _(r):
    n, k, m = r.randint(3, 15), r.randint(2, 6), r.randint(2, 9)
    word = r.choice(['MISSISSIPPI', 'BANANA', 'LEVEL', 'ALGEBRA', 'COMMITTEE', 'NOON', 'CAT', 'BOOKKEEPER', 'STATISTICS'])
    brace = {c: word.count(c) for c in word}
    a, b = r.randint(2, 7), r.randint(2, 7)
    coins = [1, 5, 10, 25]
    F = math.factorial
    return r.choice([
        lambda: Case(f'how many ways to arrange the letters of {word}', gp(f'{len(word)}!/({"*".join(f"{v}!" for v in brace.values())})'), page=True, exact=True),
        lambda: Case(f'how many necklaces with {a} red and {b} blue beads', python(f'len({{min(t[i:]+t[:i] for i in range({a + b})) for t in ("".join("r" if i in c else "b" for i in range({a + b})) for c in __import__("itertools").combinations(range({a + b}),{a}))}})'), page=True, exact=True),
        lambda: Case(f'how many bracelets with {a} red and {b} blue beads', python(f'len({{min(u[i:]+u[:i] for u in (t,t[::-1]) for i in range({a + b})) for t in ("".join("r" if i in c else "b" for i in range({a + b})) for c in __import__("itertools").combinations(range({a + b}),{a}))}})'), page=True, exact=True),
        lambda: Case(f'how many ways can you paint the faces of a cube with {k} colours', gp(f'({k}^6+3*{k}^4+12*{k}^3+8*{k}^2)/24'), page=True, exact=True),
        lambda: Case(f'how many partitions of {n + 10} into distinct parts', gp(f'polcoef(prod(i=1,{n + 10},1+x^i),{n + 10})'), page=True, exact=True),
        lambda: Case(f'number of partitions of {n + 5} into at most {k} parts', gp(f'#partitions({n + 5},,[0,{k}])'), page=True, exact=True),
        lambda: Case(f'number of partitions of {n + 5} into odd parts', gp(f'polcoef(prod(i=1,{n + 5},1+x^i),{n + 5})'), page=True, exact=True),
        lambda: Case(f'how many ways to make change for {n * 5} cents with pennies, nickels, dimes and quarters', gp(f'polcoef(1/((1-x)*(1-x^5)*(1-x^10)*(1-x^25))+O(x^200),{n * 5})'), page=True, exact=True),
        lambda: Case(f'committee of {min(a, 3)} men and {min(b, 3)} women from {n} men and {m + 3} women', gp(f'binomial({n},{min(a, 3)})*binomial({m + 3},{min(b, 3)})'), page=True, exact=True),
        lambda: Case(f'how many ways can {k + 2} people sit around a round table', gp(f'{k + 1}!'), page=True, exact=True),
        lambda: Case(f'how many ways can {k + 3} people sit in a row if 2 of them must sit together', gp(f'2*{k + 2}!'), page=True, exact=True),
        lambda: Case(f'how many ways to give {n} candies to {k} children', gp(f'binomial({n + k - 1},{k - 1})'), page=True, exact=True, prepare=lambda v: v[0].args[1] if isinstance(v, list) else v),
        lambda: Case(f'how many ways to choose {k} books from {n + 6} books', gp(f'binomial({n + 6},{k})'), page=True, exact=True),
        lambda: Case(f'{n + 6} choose {k}', gp(f'binomial({n + 6},{k})'), page=True, exact=True),
        lambda: Case(f'how many paths from (0,0) to ({a},{b})', gp(f'binomial({a + b},{a})'), page=True, exact=True),
        lambda: Case(f'how many {k} digit numbers with different digits', python(f'9*__import__("math").perm(9,{k - 1})'), page=True, exact=True),
        lambda: Case(f'how many handshakes between {n} people', gp(f'binomial({n},2)'), page=True, exact=True),
        lambda: Case(f'YoungTableauCount[{{{a + b}, {b}, 1}}]', python(f'sh=[{a + b},{b},1]\nimport math\nmath.factorial(sum(sh))//math.prod(sh[i]-j+sum(1 for q in sh[i+1:] if q>j) for i in range(3) for j in range(sh[i]))'), exact=True),
        lambda: Case(f'SemistandardCount[{{{max(a, b)}, {min(a, b)}}}, {k}]', python(f'import math\nsh=[{max(a, b)},{min(a, b)}]\nmath.prod({k}+j-i for i in range(2) for j in range(sh[i]))//math.prod(sh[i]-j+sum(1 for q in sh[i+1:] if q>j) for i in range(2) for j in range(sh[i]))'), exact=True),
        lambda: Case(f'number of subsets of a set with {n} elements', gp(f'2^{n}'), page=True, exact=True),
        lambda: Case(f'how many derangements of {k + 2} objects', gap(f'NrDerangements([1..{k + 2}])'), page=True, exact=True)])()

@kind('sentences about one number', 2)
def _(r):
    b, k = r.randint(2, 10), r.randint(1, 6)
    n = r.choice([b ** k, b ** k + r.choice([0, 1, b]), r.randint(1, 400)])
    say = lambda t: f'("Yes" if {t} else "No")'  # noqa: E731
    return r.choice([
        lambda: Case(f'is {n} a power of {b}', python(say(f'any({b}**i=={n} for i in range(40))')), 'text', page=True, prepare=yes),
        lambda: Case(f'is {n} a square', python(say(f'int({n}**.5+.5)**2=={n}')), 'text', page=True, prepare=yes),
        lambda: Case(f'is {n} a cube', python(say(f'round({n}**(1/3))**3=={n}')), 'text', page=True, prepare=yes),
        lambda: Case(f'is {n} a perfect cube', python(say(f'round({n}**(1/3))**3=={n}')), 'text', page=True, prepare=yes),
        lambda: Case(f'is {n} divisible by {b}', python(say(f'{n}%{b}==0')), 'text', page=True, prepare=yes),
        lambda: Case(f'is {b} a factor of {n}', python(say(f'{n}%{b}==0')), 'text', page=True, prepare=yes),
        lambda: Case(f'is {n} a multiple of {b}', python(say(f'{n}%{b}==0')), 'text', page=True, prepare=yes),
        lambda: Case(f'are {n} and {b} coprime', gp(f'if(gcd({n},{b})==1,"Yes","No")'), 'text', page=True, prepare=yes),
        lambda: Case(f'is {n} composite', gp(f'if({n}>1&&!isprime({n}),"Yes","No")'), 'text', page=True, prepare=yes),
        lambda: Case(f'is {n} a palindrome', python(say(f'str({n})==str({n})[::-1]')), 'text', page=True, prepare=yes),
        lambda: Case(f'number of prime factors of {n}', gp(f'bigomega({n})'), page=True, exact=True) if n > 1 else None,
        lambda: Case(f'number of distinct prime factors of {n}', gp(f'omega({n})'), page=True, exact=True) if n > 1 else None,
        lambda: Case(f'largest prime factor of {n}', gp(f'vecmax(factor({n})[,1])'), page=True, exact=True) if n > 1 else None,
        lambda: Case(f'is {b} a quadratic residue mod 23', gp(f'if(kronecker({b},23)==1,"Yes","No")'), 'text', page=True, prepare=lambda v: 'Yes' if isinstance(v, list) and v else 'No' if v == [] else yes(v)),
        lambda: Case(f'is {b} a primitive root modulo 23', gp(f'if(znorder(Mod({b},23))==22,"Yes","No")'), 'text', page=True, prepare=lambda v: yes(found('Says')(v)))])()

@kind('sentences about many numbers', 2)
def _(r):
    n, a, b, k = r.choice([50, 100, 200, 1000]), r.randint(2, 9), r.randint(2, 9), r.randint(2, 4)
    count = lambda t, hi=n: python(f'sum(1 for i in range(1,{hi}+1) if {t})')  # noqa: E731
    return r.choice([
        lambda: Case(f'how many numbers from 1 to {n} are divisible by {a} or {b}', count(f'i%{a}==0 or i%{b}==0'), page=True, exact=True),
        lambda: Case(f'how many numbers from 1 to {n} are divisible by {a} and {b}', count(f'i%{a}==0 and i%{b}==0'), page=True, exact=True),
        lambda: Case(f'how many numbers from 1 to {n} are divisible by {a} but not by {b}', count(f'i%{a}==0 and i%{b}'), page=True, exact=True),
        lambda: Case(f'how many numbers from 1 to {n} are not divisible by {a}', count(f'i%{a}'), page=True, exact=True),
        lambda: Case(f'how many multiples of {a} between 1 and {n}', count(f'i%{a}==0'), page=True, exact=True),
        lambda: Case(f'how many primes below {n}', gp(f'primepi({n - 1})'), page=True, exact=True),
        lambda: Case(f'how many primes between {a} and {n}', gp(f'primepi({n})-primepi({a - 1})'), page=True, exact=True),
        lambda: Case(f'sum of the first {a + b} primes', gp(f'vecsum(primes({a + b}))'), page=True, exact=True),
        lambda: Case(f'sum of odd numbers from 1 to {n}', python(f'sum(range(1,{n}+1,2))'), page=True, exact=True),
        lambda: Case(f'sum of squares from 1 to {a + b}', python(f'sum(i*i for i in range({a + b}+1))'), page=True, exact=True),
        lambda: Case(f'how many squares are between {a} and {n}', count(f'int(i**.5+.5)**2==i and i>={a}'), page=True, exact=True),
        lambda: Case(f'how many {a}s are in the numbers from 1 to {n}', python(f'sum(str(i).count("{a}") for i in range(1,{n}+1))'), page=True, exact=True),
        lambda: Case(f'how many {k} digit numbers contain the digit {a}', python(f'sum(1 for i in range(10**{k - 1},10**{k}) if "{a}" in str(i))'), page=True, exact=True),
        lambda: Case(f'how many {k} digit numbers are divisible by {a}', python(f'sum(1 for i in range(10**{k - 1},10**{k}) if i%{a}==0)'), page=True, exact=True),
        lambda: Case(f'smallest number divisible by {a}, {b} and {k}', python(f'int(np.lcm.reduce([{a},{b},{k}]))'), page=True, exact=True),
        lambda: Case(f'what number is divisible by {a}, {b} and {k}', lambda v: python(f'{whole(v)}>0 and all({whole(v)}%d==0 for d in ({a},{b},{k}))') if not isinstance(v, list) else constant(False), 'holds', page=True),
        lambda: Case(f'common factors of {6 * a} and {6 * b}', gp(f'divisors(gcd({6 * a},{6 * b}))'), 'set', page=True),
        lambda: Case(f'sum of digits of {a}^{n}', gp(f'sumdigits({a}^{n})'), page=True, exact=True)])()

@kind('parts, boxes and groups', 2)
def _(r):
    n, k, m = r.randint(3, 9), r.randint(2, 4), r.randint(3, 6)
    I, N = '__import__("itertools")', 'nobody'
    identical, different = r.choice(['identical', 'identical', 'equal']), r.choice(['different', 'distinct'])
    thing, box_ = r.choice([('balls', 'boxes'), ('toys', 'bags'), ('coins', 'pockets')])
    both = lambda key: lambda v: next((e.args[1] for e in v if key in str(e.args[0])), v) if isinstance(v, list) else v  # noqa: E731
    return r.choice([
        lambda: Case(f'how many partitions of {n + 5} into {k} parts', gp(f'#partitions({n + 5},,[{k},{k}])'), page=True, exact=True),
        lambda: Case(f'how many partitions of {n + 5} into exactly {k} parts', gp(f'#partitions({n + 5},,[{k},{k}])'), page=True, exact=True),
        lambda: Case(f'how many partitions of {n + 5} into at most {k} parts', gp(f'#partitions({n + 5},,[0,{k}])'), page=True, exact=True),
        lambda: Case(f'how many partitions of {n + 5} into even parts', gp(f'#select(p->#select(t->t%2,Vec(p))==0,partitions({n + 5}))'), page=True, exact=True),
        lambda: Case(f'how many compositions of {n} into {k} parts', gp(f'binomial({n - 1},{k - 1})'), page=True, exact=True),
        lambda: Case(f'how many ways to put {n} {different} {thing} into {k} identical {box_}', gp(f'sum(i=0,{k},stirling({n},i,2))'), page=True, exact=True),
        lambda: Case(f'how many ways to put {n} {different} {thing} into {k} {different} {box_}', gp(f'{k}^{n}'), page=True, exact=True),
        lambda: Case(f'how many ways to put {n} {identical} {thing} into {k} {different} {box_}', gp(f'binomial({n + k - 1},{k - 1})'), page=True, exact=True),
        lambda: Case(f'how many ways to put {n} {identical} {thing} into {k} identical {box_}', gp(f'#partitions({n},,[0,{k}])'), page=True, exact=True),
        lambda: Case(f'how many ways to share {n} identical {thing} among {k} people so that everybody gets at least one', gp(f'binomial({n - 1},{k - 1})'), page=True, exact=True) if n >= k else None,
        lambda: Case(f'how many ways to give {n} different books to {k} children so that each gets at least one', gp(f'{k}!*stirling({n},{k},2)'), page=True, exact=True) if n >= k else None,
        lambda: Case(f'how many ways to split {k * m} people into {k} teams of {m}', gp(f'({k * m})!/({m}!^{k}*{k}!)'), page=True, exact=True),
        lambda: Case(f'how many ways can {k} boys and {m} girls sit in a row with all the girls together', gp(f'{m}!*{k + 1}!'), page=True, exact=True),
        lambda: Case(f'how many ways can {m} boys and {k} girls sit in a row if no two girls sit together', gp(f'{m}!*binomial({m + 1},{k})*{k}!'), page=True, exact=True),
        lambda: Case(f'how many ways can {m} boys and {m - 1} girls sit in a row with boys and girls alternating', gp(f'{m}!*{m - 1}!'), page=True, exact=True),
        lambda: Case(f'how many ways to choose a team of {k} from {m} men and {n} women with at least 1 woman', gp(f'binomial({m + n},{k})-binomial({m},{k})'), page=True, exact=True),
        lambda: Case(f'how many ways to choose a president and a secretary from {n + 2} people', gp(f'{n + 2}*{n + 1}'), page=True, exact=True),
        lambda: Case(f'how many ways can {n} people sit around a round table if 2 of them must sit together', gp(f'2*{n - 2}!'), page=True, exact=True),
        lambda: Case(f'how many ways to climb {n + 3} stairs taking 1 or 2 steps at a time', gp(f'fibonacci({n + 4})'), page=True, exact=True),
        lambda: Case(f'how many ways to climb {n + 3} stairs with 1, 2 or 3 steps', python(f'f=[1,1,2]\nwhile len(f)<={n + 3}: f.append(sum(f[-3:]))\nf[{n + 3}]'), page=True, exact=True),
        lambda: Case(f'how many ways to tile a {k} by {2 * m} board with dominoes', gp(f'(t=1; for(i=1,{k},for(j=1,{2 * m},t*=(4*cos(Pi*i/{k + 1})^2+4*cos(Pi*j/{2 * m + 1})^2)^(1/4))); round(t))'), page=True, exact=True),
        lambda: Case(f'how many paths from (0,0) to ({m},{m}) avoiding ({k - 1},{k})', gp(f'binomial({2 * m},{m})-binomial({2 * k - 1},{k})*binomial({2 * m - 2 * k + 1},{m - k})'), page=True, exact=True),
        lambda: Case(f'how many paths from (0,0) to ({m},{m}) through ({k - 1},{k})', gp(f'binomial({2 * k - 1},{k})*binomial({2 * m - 2 * k + 1},{m - k})'), page=True, exact=True),
        lambda: Case(f'how many games if {n} teams play each other twice', gp(f'{n * (n - 1)}'), page=True, exact=True),
        lambda: Case(f'how many diagonals does a polygon with {n + 1} sides have', gp(f'{(n + 1) * (n - 2) // 2}'), page=True, exact=True),
        lambda: Case(f'how many ways to colour the corners of a cube with {k} colours', gp(f'({k}^8+17*{k}^4+6*{k}^2)/24'), page=True, exact=True),
        lambda: Case(f'how many ways to colour the edges of a cube with {k} colours', gp(f'({k}^12+6*{k}^3+3*{k}^6+8*{k}^4+6*{k}^7)/24'), page=True, exact=True)])()

@kind('lists of arrangements', .7)
def _(r):
    n, k = r.randint(1, 5), r.randint(0, 3)
    s = [r.choice([1, 2, 3]) for _ in range(n)]
    L = '{' + ', '.join(map(str, s)) + '}'
    I = '__import__("itertools")'
    return r.choice([
        lambda: Case(f'Permutations[{L}]', python(f'[list(t) for t in set({I}.permutations({s}))]'), 'set'),
        lambda: Case(f'Subsets[Range[{n}], {{{k}}}]', python(f'[list(t) for t in {I}.combinations(range(1,{n + 1}),{k})]'), 'list'),
        lambda: Case(f'Tuples[Range[{min(n, 3)}], {k}]', python(f'[list(t) for t in {I}.product(range(1,{min(n, 3) + 1}),repeat={k})]'), 'list'),
        lambda: Case(f'IntegerPartitions[{n + 4}]', [gp(f'[Vecrev(p)|p<-partitions({n + 4})]'), gap(f'Partitions({n + 4})')], 'set'),
        lambda: Case(f'LinearRecurrence[{{{n}, {k - 1}}}, {{1, {k}}}, 12]', python(f'a=[1,{k}]\nwhile len(a)<12: a.append({n}*a[-1]+({k - 1})*a[-2])\na'), 'list')])()

# ---- lattices, quadratic fields, curves

@kind('normal forms of whole matrices')
def _(r):
    n, c = r.choice([(2, 2), (2, 3), (3, 3)])
    m = [[r.randint(-9, 9) for _ in range(c)] for _ in range(n)]
    if r.random() < .2:
        m[1] = [2 * e for e in m[0]]
    t, g = to(value(m), 'quod'), to(value(m), 'gp')
    gg = lambda v: to(v, 'gp')  # noqa: E731
    smith = lambda v: [value([list(x) for x in e]) for e in v]  # noqa: E731
    return r.choice([
        lambda: Case(f'SmithDecomposition[{t}]', lambda v: gp_says(f'(u={gg(v[0])}; d={gg(v[1])}; w={gg(v[2])}; s=matsnf({g}); e=vecsort(vector({min(n, c)},i,abs(d[i,i]))); f=vecsort(abs(s)); [u*{g}*w==d, abs(matdet(u))==1, abs(matdet(w))==1, e==f[#f-{min(n, c)}+1..#f]])'), 'holds'),
        lambda: Case(f'HermiteDecomposition[{t}]', lambda v: gp_says(f'(u={gg(v[0])}; h={gg(v[1])}; [u*{g}==h, abs(matdet(u))==1, sum(i=2,{n},sum(j=1,min(i-1,{c}),h[i,j]!=0))==0])'), 'holds'),
        lambda: Case(f'LatticeReduce[{t}]', lambda v: gp_says(f'(b={gg(v)}; [matsize(b)[1]==matrank({g}), mathnf(b~)==mathnf({g}~)])'), 'holds') if n == c else None])()

@kind('shortest vectors', .7)
def _(r):
    m = [[r.randint(-50, 50) for _ in range(2)] for _ in range(2)]
    if m[0][0] * m[1][1] == m[0][1] * m[1][0]:
        return None
    t = '{' + ', '.join('{' + ', '.join(map(str, u)) + '}' for u in m) + '}'
    return Case(f'shortest vector in the lattice {t}', [gp(f'(a={to(value(m), "gp")}; qfminim(a*a~,,,2)[2])'), python(f'min((i*{m[0][0]}+j*{m[1][0]})**2+(i*{m[0][1]}+j*{m[1][1]})**2 for i in range(-60,61) for j in range(-60,61) if i or j)')],
                page=True, prepare=lambda v: value(sum(e * e for e in plain(found('Shortest vector')(v)))))

@kind('quadratic fields', 1.5)
def _(r):
    d = r.choice([-1, -2, -3, -5, -6, -7, -10, -14, -15, -21, -23, -47, -163, 2, 3, 5, 7, 10, 13, 15, 79, 82, 94, 229, 61, 199, -65, -41])
    p = r.choice(PRIMES[:12])
    s = f'Sqrt[{d}]'
    a, b = r.randint(-12, 12), r.randint(-12, 12)
    c, e = r.randint(-12, 12), r.randint(1, 12)
    z = f'{a} + {b} I'
    same = lambda ask, g: lambda v: gp(f'(u=({to(v, "gp")})/({g}); norm(u)==1&&denominator(content([real(u),imag(u)]))==1)')  # noqa: E731
    return r.choice([
        lambda: Case(f'class number of Q(sqrt({d}))', [gp(f'quadclassunit(quaddisc({d})).no'), gp(f'bnfinit(x^2-({d})).no')], page=True, exact=True, prepare=lambda v: v if isinstance(v, Num) else found('Class number')(v)),
        lambda: Case(f'Abs[First[NumberFieldFundamentalUnits[{s}]]]', gp(f'(D=quaddisc({d}); u=quadunit(D); w=if(D%4,(1+sqrt(D))/2,sqrt(D)/2); abs(real(u)+imag(u)*w))'), exact=True) if d > 0 else None,
        lambda: Case(f'NumberFieldDiscriminant[{s}]', [gp(f'nfdisc(x^2-({d}))'), sympy(f'({d}) if ({d})%4==1 else 4*({d})')], exact=True),
        lambda: Case(f'does {p} split in Q(sqrt({d}))', gp(f'(k=kronecker(quaddisc({d}),{p}); if(k==1,"splits",if(k,"inert","ramified")))'), 'text', page=True, prepare=lambda v: {'splits': 'splits'}.get(found('Behaviour')(v), 'inert' if 'inert' in found('Behaviour')(v) or 'stays' in found('Behaviour')(v) else 'ramified' if 'ramif' in found('Behaviour')(v) else found('Behaviour')(v))),
        lambda: Case(f'GaussianGCD[{z}, {c} + {e} I]', lambda v: gp_says(f'(u=({to(v, "gp")}); g=gcd({a}+{b}*I,{c}+{e}*I); norm(u)==norm(g)&&denominator(content([real(g/u),imag(g/u)]))==1)'), 'holds') if a or b else None,
        lambda: Case(f'GaussianPrimeQ[{z}]', gp(f'(n=norm({a}+{b}*I); if({a * b}==0,isprime(abs({a + b}))&&abs({a + b})%4==3,isprime(n)))'), 'bool', page=True, prepare=lambda v: v if isinstance(v, bool) else found('Prime')(v)),
        lambda: Case(f'Length[ReducedForms[{-4 * abs(d)}]]', gp(f'(D={-4 * abs(d)}; sum(a=1,sqrtint(-D),sum(b=-a+1,a,if((b^2-D)%(4*a)==0,c=(b^2-D)/(4*a); c>=a&&gcd([a,b,c])==1&&(c>a||b>=0)))))'), exact=True)])()

@kind('elliptic curves', 1.5)
def _(r):
    a, b = r.choice([(-1, 1), (0, 7), (-1, 0), (0, 1), (-25, 0), (4, 0), (0, 4), (-43, 166), (-4, 4), (r.randint(-9, 9), r.randint(-9, 9))])
    if 4 * a ** 3 + 27 * b * b == 0:
        return None
    p = r.choice([5, 7, 11, 13, 17, 19, 23, 101, 97, 1009, 10007])
    E, c = f'ellinit([{a},{b}])', f'y^2 = x^3 + {a} x + {b}'.replace('+ -', '- ')
    C = f'EllipticCurve[{{{a}, {b}}}]'
    pts = [(x, y) for x in range(-8, 40) if x ** 3 + a * x + b >= 0 for y in [math.isqrt(x ** 3 + a * x + b)] if y * y == x ** 3 + a * x + b] 
    k = r.randint(-4, 6)
    P, O = (r.choice(pts) if pts else None), (r.choice(pts) if pts else None)
    point = lambda v: [] if v == 'O' else v  # noqa: E731
    at = lambda s: f'(w={s}; if(#w==2,w,[]))'  # noqa: E731
    return r.choice([
        lambda: Case(f'points on {c} modulo {p}', [gp(f'ellcard(ellinit([{a},{b}]*Mod(1,{p})))'), python(f'1+sum(1+(0 if (v:=(x**3+({a})*x+({b}))%{p})==0 else 1 if pow(v,({p}-1)//2,{p})==1 else -1) for x in range({p}))')], page=True, prepare=found('Points')) if (4 * a ** 3 + 27 * b * b) % p else None,
        lambda: Case(f'EllipticAdd[{C}, {{{P[0]}, {P[1]}}}, {{{O[0]}, {O[1]}}}]', gp(at(f'elladd({E},[{P[0]},{P[1]}],[{O[0]},{O[1]}])')), 'list', prepare=point) if P else None,
        lambda: Case(f'EllipticMultiple[{C}, {k}, {{{P[0]}, {P[1]}}}]', gp(at(f'ellmul({E},[{P[0]},{P[1]}],{k})')), 'list', prepare=point) if P else None,
        lambda: Case(f'torsion points of {c}', gp(f'elltors({E})[1]'), page=True, prepare=found('Number of points'))])()
