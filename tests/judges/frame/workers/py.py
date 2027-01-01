"""One process that answers Python calls and evaluates formulas. It reads a line of JSON and writes one.

Started with two interpreters: the one with NumPy and SciPy, and the one with SymPy and mpmath.
"""
import io, json, re, sys
from fractions import Fraction

sys.set_int_max_str_digits(0)
out, sys.stdout = sys.stdout, io.StringIO()
space = {'Fraction': Fraction}
for name, as_ in (('numpy', 'np'), ('scipy', 'scipy'), ('networkx', 'nx'), ('pint', 'pint'), ('pandas', 'pd'), ('flint', 'flint'), ('sympy', 'sympy'), ('mpmath', 'mp')):
    try:
        space[as_] = __import__(name)
    except ImportError:
        pass
if 'mp' in space:
    mp = space['mp']
    space['mpf'], space['mpc'] = mp.mpf, mp.mpc
if 'sympy' in space:
    exec('from sympy import *\nx, y, z, t = symbols("x y z t")\nn, k = symbols("n k", integer=True)', space)
    space['mp'] = mp
if 'scipy' in space:
    import scipy.special, scipy.stats, scipy.integrate, scipy.linalg, scipy.optimize, scipy.signal, scipy.fft, scipy.interpolate  # noqa: E401
    def statsmodels():
        import statsmodels.api
        return statsmodels.api
    space['statsmodels'] = statsmodels

def pack(v):
    """A result as JSON: n exact, d decimal, b middle and radius, c complex, l list, s text, x formula, t truth, 0 nothing."""
    if v is None:
        return ['0']
    if isinstance(v, bool) or type(v).__name__ in ('bool_', 'BooleanTrue', 'BooleanFalse') or type(v).__module__ == 'numpy' and type(v).__name__ == 'bool':
        return ['t', bool(v)]
    if isinstance(v, (int, Fraction)):
        return ['n', str(v)]
    if isinstance(v, float):
        return ['x', 'nan' if v != v else ('oo' if v > 0 else '-oo')] if v != v or v in (float('inf'), float('-inf')) else ['d', repr(float(v))]
    if isinstance(v, complex):
        return ['c', pack(v.real), pack(v.imag)]
    if isinstance(v, str):
        return ['s', v]
    kind, home = type(v).__name__, type(v).__module__.split('.')[0]
    if home == 'numpy':
        if hasattr(v, 'tolist') and getattr(v, 'ndim', 0):
            return ['l', [pack(e) for e in v.tolist()]]
        return pack(v.item())
    if home == 'flint':
        if kind in ('fmpz', 'fmpq'):
            return ['n', str(v)]
        if kind == 'arb':
            if not v.is_finite():
                return ['0']
            m, r = (e.man_exp() for e in (v.mid(), v.rad()))
            return ['b'] + [str(Fraction(int(a)) * Fraction(2) ** int(b)) for a, b in (m, r)]
        if kind == 'acb':
            return ['c', pack(v.real), pack(v.imag)]
        if kind.endswith('_mat'):
            return ['l', [['l', [pack(v[i, j]) for j in range(v.ncols())]] for i in range(v.nrows())]]
        return ['x', str(v)]
    if home == 'mpmath':
        if kind == 'constant':
            v, kind = +v, 'mpf'
        if kind == 'mpf':
            if not mp.isfinite(v):
                return pack(float(v))
            return ['d', mp.nstr(v, mp.mp.dps, strip_zeros=False, min_fixed=0, max_fixed=0)]
        if kind == 'mpc':
            return ['c', pack(v.real), pack(v.imag)]
        if kind == 'matrix':
            return ['l', [['l', [pack(v[i, j]) for j in range(v.cols)]] for i in range(v.rows)]]
    if kind in ('Series', 'DataFrame', 'Index'):
        return pack(v.to_numpy())
    if isinstance(v, dict):
        return ['l', [['l', [pack(a), pack(b)]] for a, b in v.items()]]
    if isinstance(v, (list, tuple, set, frozenset)) or kind in ('FiniteSet', 'Tuple', 'generator', 'map', 'zip', 'dict_values', 'dict_keys'):
        return ['l', [pack(e) for e in v]]
    if hasattr(v, 'tolist') and home == 'sympy':
        return ['l', [pack(r) for r in v.tolist()]]
    if home == 'sympy':
        if getattr(v, 'is_Integer', False) or getattr(v, 'is_Rational', False):
            return ['n', str(v)]
        if getattr(v, 'is_Float', False):
            return ['d', str(v)]
        return ['x', str(v)]
    return ['s', str(v)]

def call(code):
    for lib in ('nx', 'flint', 'pint', 'pd', 'scipy'):
        if re.search(rf'\b{lib}\.', code) and lib not in space and 'np' in space:
            raise ImportError(f'No module named {lib}')
    *first, last = code.rstrip().split('\n')
    if first:
        try:
            tree = compile(last, 'judge', 'eval')
        except SyntaxError as e:
            raise SyntaxError(f'the last line must be an expression: {e}')
    else:
        tree = compile(last.strip(), 'judge', 'eval')
    here = dict(space)
    if 'mp' in here:
        mp.mp.dps = 100
    if 'flint' in here:
        here['flint'].ctx.prec = 256
    exec('\n'.join(first), here)
    return pack(eval(tree, here))

# ---- evaluation of formulas

class Stop(Exception):
    pass

def functions():
    f = mp
    def log(*a):
        return f.log(a[0]) if len(a) == 1 else f.log(a[1]) / f.log(a[0])
    def bessel(g):
        return lambda n, z: g(n, z)
    def psi(*a):
        return f.psi(0, a[0]) if len(a) == 1 else f.psi(a[0], a[1])
    def digits(v):
        return f.mpf(v)
    return {
        'Sin': f.sin, 'Cos': f.cos, 'Tan': f.tan, 'Sec': f.sec, 'Csc': f.csc, 'Cot': f.cot, 'ArcSin': f.asin, 'ArcCos': f.acos,
        'ArcTan': lambda *a: f.atan(a[0]) if len(a) == 1 else f.atan2(a[1], a[0]), 'ArcSec': f.asec, 'ArcCsc': f.acsc, 'ArcCot': f.acot,
        'Sinh': f.sinh, 'Cosh': f.cosh, 'Tanh': f.tanh, 'Sech': f.sech, 'Csch': f.csch, 'Coth': f.coth, 'ArcSinh': f.asinh, 'ArcCosh': f.acosh,
        'ArcTanh': f.atanh, 'ArcSech': f.asech, 'ArcCsch': f.acsch, 'ArcCoth': f.acoth, 'Sinc': f.sinc, 'Exp': f.exp, 'Log': log, 'Sqrt': f.sqrt, 'Abs': abs, 'Sign': f.sign,
        'Log10': lambda z: f.log(z) / f.log(10), 'Log2': lambda z: f.log(z) / f.log(2), 'CubeRoot': lambda z: f.sign(z) * f.cbrt(abs(z)), 'Surd': lambda z, n: f.sign(z) * f.root(abs(z), int(n.real)) if n.real % 2 else f.root(z, int(n.real)),
        'Floor': f.floor, 'Ceiling': f.ceil, 'FractionalPart': lambda z: z - int(z), 'IntegerPart': lambda z: f.mpf(int(z)), 'Max': max, 'Min': min, 'Re': f.re, 'Im': f.im, 'Arg': f.arg, 'Conjugate': f.conj,
        'Mod': lambda a, b: a - b * f.floor(a / b), 'Factorial': f.factorial, 'Factorial2': f.fac2, 'Binomial': f.binomial, 'Pochhammer': f.rf,
        'Gamma': lambda *a: f.gamma(a[0]) if len(a) == 1 else f.gammainc(a[0], a[1]), 'LogGamma': f.loggamma, 'Beta': lambda *a: f.beta(*a) if len(a) == 2 else f.betainc(a[1], a[2], 0, a[0]),
        'Erf': f.erf, 'Erfc': f.erfc, 'Erfi': f.erfi, 'Zeta': f.zeta, 'DirichletEta': f.altzeta, 'PolyLog': f.polylog, 'PolyGamma': psi, 'Digamma': lambda z: f.psi(0, z), 'HarmonicNumber': lambda *a: f.harmonic(a[0]) if len(a) == 1 else f.nsum(lambda j: j ** -a[1], [1, a[0]]),
        'ProductLog': lambda *a: f.lambertw(a[0]) if len(a) == 1 else f.lambertw(a[1], int(a[0].real)), 'BesselJ': bessel(f.besselj), 'BesselY': bessel(f.bessely), 'BesselI': bessel(f.besseli), 'BesselK': bessel(f.besselk),
        'AiryAi': f.airyai, 'AiryBi': f.airybi, 'ExpIntegralEi': f.ei, 'ExpIntegralE': f.expint, 'SinIntegral': f.si, 'CosIntegral': f.ci, 'SinhIntegral': f.shi, 'CoshIntegral': f.chi, 'LogIntegral': f.li,
        'FresnelS': f.fresnels, 'FresnelC': f.fresnelc, 'EllipticK': f.ellipk, 'EllipticE': f.ellipe, 'EllipticF': f.ellipf, 'LegendreP': f.legendre, 'HermiteH': f.hermite, 'ChebyshevT': f.chebyt, 'ChebyshevU': f.chebyu,
        'LaguerreL': lambda *a: f.laguerre(a[0], 0, a[1]) if len(a) == 2 else f.laguerre(*a), 'Hypergeometric0F1': f.hyp0f1, 'Hypergeometric1F1': f.hyp1f1, 'Hypergeometric2F1': f.hyp2f1, 'Fibonacci': f.fib,
        'HeavisideTheta': lambda z: f.mpf(1 if z > 0 else 0), 'UnitStep': lambda z: f.mpf(1 if z >= 0 else 0), 'N': lambda z, *_: z, 'Identity': digits, 'O': lambda *a: f.mpf(0)}

def real(v):
    if isinstance(v, bool):
        raise Stop('a truth where a number was expected')
    if mp.im(v) != 0:
        raise Stop('an order between complex numbers')
    return mp.re(v)

def ev(e, env, F):
    k = e[0]
    if k == 'n':
        a, b = (mp.mpf(Fraction(v).numerator) / Fraction(v).denominator for v in e[1:3])
        return mp.mpc(a, b) if e[2] != '0' else a
    if k == 't':
        return e[1]
    if k == 's':
        name = e[1]
        if name in env:
            return env[name]
        for known, v in (('Pi', mp.pi), ('E', mp.e), ('EulerGamma', mp.euler), ('Catalan', mp.catalan), ('GoldenRatio', mp.phi), ('Degree', mp.degree), ('Glaisher', mp.glaisher), ('Khinchin', mp.khinchin), ('Infinity', mp.inf), ('-Infinity', -mp.inf)):
            if name == known:
                return +v
        if name in ('ComplexInfinity', 'Indeterminate'):
            return mp.nan
        raise Stop(f'the name {name} has no value')
    if k != 'c':
        raise Stop('a list or a text inside a formula')
    h, a = e[1], e[2]
    if h in ('And', 'Or'):
        for p in a:
            if bool(ev(p, env, F)) == (h == 'Or'):
                return h == 'Or'
        return h == 'And'
    if h in ('If', 'Piecewise'):
        if h == 'If':
            pairs, rest = [(a[1], a[0])], a[2] if len(a) > 2 else None
        elif a and a[0][0] == 'l' and a[0][1] and a[0][1][0][0] == 'l':
            pairs, rest = [p[1] for p in a[0][1]], a[1] if len(a) > 1 else ['n', '0', '0']
        else:
            pairs, rest = [p[1] for p in a], None
        for v, c in pairs:
            if ev(c, env, F) is True:
                return ev(v, env, F)
        if rest is None:
            raise Stop('no piece fits')
        return ev(rest, env, F)
    v = [ev(p, env, F) for p in a]
    if h == 'Not':
        return not v[0]
    if h == 'Boole':
        return mp.mpf(1 if v[0] is True else 0)
    if h in ('Equal', 'Unequal'):
        same = abs(v[0] - v[1]) <= mp.mpf(10) ** (-mp.mp.dps // 2) * (1 + abs(v[0]))
        return bool(same == (h == 'Equal'))
    if h in ('Less', 'LessEqual', 'Greater', 'GreaterEqual'):
        p, q = map(real, v)
        return bool({'Less': p < q, 'LessEqual': p <= q, 'Greater': p > q, 'GreaterEqual': p >= q}[h])
    if any(isinstance(p, bool) for p in v):
        raise Stop('a truth inside a formula')
    if h == 'Plus':
        return mp.fsum(v)
    if h == 'Times':
        return mp.fprod(v)
    if h == 'Power':
        return mp.power(v[0], v[1])
    if h not in F:
        raise Stop(f'the function {h} is not known to the evaluation')
    return F[h](*[mp.re(p) if mp.im(p) == 0 else p for p in v])

def evaluate(e, env):
    """The value with an error bound, found by working twice with different precision."""
    got = []
    for dps in (60, 90):
        mp.mp.dps = dps
        here = {k: ev(['n', v, '0'], {}, None) for k, v in env.items()}
        got.append(ev(e, here, functions()))
    a, b = got
    if isinstance(b, bool) or isinstance(a, bool):
        return ['t', b] if a is b else ['0']
    if not mp.isfinite(b):
        return ['x', 'nan' if mp.isnan(b) or mp.im(b) != 0 else 'oo' if mp.re(b) > 0 else '-oo']
    err = 10 * abs(a - b) + abs(b) * mp.mpf(10) ** -55
    def exact(v):
        v = mp.mpf(v)
        sign, man, ex, _ = v._mpf_
        return Fraction(-man if sign else man) * Fraction(2) ** ex
    return ['c', ['b', str(exact(mp.re(b))), str(exact(err))], ['b', str(exact(mp.im(b))), str(exact(err) if mp.im(b) != 0 or mp.im(a) != 0 else 0)]]

for line in sys.stdin:
    try:
        ask = json.loads(line)
        if ask['need'] not in space:
            reply = ['no', 'missing ' + ask['need']]
        elif 'code' in ask:
            reply = ['ok', call(ask['code'])]
        else:
            reply = ['ok', []]
            for env in ask['env']:
                try:
                    reply[1].append(evaluate(ask['eval'], env))
                except Stop as e:
                    reply = ['no', str(e)]
                    break
                except (ZeroDivisionError, ValueError, OverflowError, TypeError, mp.libmp.NoConvergence if hasattr(mp.libmp, 'NoConvergence') else ValueError) as e:
                    reply[1].append(['x', 'nan'] if isinstance(e, ZeroDivisionError) else ['0'])
    except Exception as e:
        reply = ['no', f'{type(e).__name__}: {e}'[:300]]
    sys.stdout.seek(0), sys.stdout.truncate()
    out.write(json.dumps(reply) + '\n')
    out.flush()
