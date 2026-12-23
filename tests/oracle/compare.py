#!/usr/bin/env python3
"""Compare Quod with SymPy/mpmath on seeded random problems.

SymPy is only a test oracle here; nothing Quod ships depends on it.
usage: compare.py [--kernel] [seed] [problems per kind]
--kernel asks the new kernel instead of the engine that the program uses now.
"""
import concurrent.futures as cf, json, os, random, re, subprocess, sys
import mpmath as mp
import sympy as sy

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
QUOD = os.path.join(ROOT, 'target/release/quod')
ENGINE = ['--kernel'] if '--kernel' in sys.argv else []
ARGS = [a for a in sys.argv[1:] if a != '--kernel']
x, n, k = sy.symbols('x n k')
FUNCS = {'Sin': sy.sin, 'Cos': sy.cos, 'Tan': sy.tan, 'Sec': sy.sec, 'Csc': sy.csc, 'Cot': sy.cot, 'Log': sy.log, 'Sqrt': sy.sqrt,
         'ArcTan': sy.atan, 'ArcSin': sy.asin, 'ArcCos': sy.acos, 'ArcSinh': sy.asinh, 'ArcCosh': sy.acosh, 'ArcTanh': sy.atanh,
         'Sinh': sy.sinh, 'Cosh': sy.cosh, 'Tanh': sy.tanh, 'Abs': sy.Abs, 'Erf': sy.erf, 'Factorial': sy.factorial, 'O': lambda e: 0,
         'Pi': sy.pi, 'E': sy.E, 'I': sy.I, 'Infinity': sy.oo, 'x': x, 'n': n, 'k': k, 'Integer': sy.Integer, 'Rational': sy.Rational, 'Float': sy.Float}

def read(t):
    t = t.replace('[', '(').replace(']', ')').replace('^', '**').replace('{', '[').replace('}', ']')
    return sy.parse_expr(t, local_dict=dict(FUNCS), global_dict={'Integer': sy.Integer, 'Float': sy.Float, 'Rational': sy.Rational, 'Symbol': sy.Symbol})

def write(e):
    s = sy.mathematica_code(e)
    return s

def close(a, b, tol=1e-9):
    a, b = mp.mpmathify(a), mp.mpmathify(b)
    return abs(a - b) <= tol * (1 + abs(a) + abs(b))

def same(a, b, pts=(0.31, 0.77, 1.23, 2.19, -0.43, 3.7), need=2):
    """Do two expressions in x agree wherever both have finite values?"""
    f, g = (sy.lambdify(x, e, 'mpmath') for e in (a, b))
    hits = 0
    for p in pts:
        try:
            u, v = mp.mpmathify(f(mp.mpf(p))), mp.mpmathify(g(mp.mpf(p)))
        except (ZeroDivisionError, ValueError, OverflowError):
            continue
        if not (mp.isfinite(u) and mp.isfinite(v)):
            continue
        if not close(u, v):
            return False
        hits += 1
    return hits >= need

def poly(r, d, lo=-6, hi=6):
    c = [r.randint(lo, hi) for _ in range(d)] + [r.choice([1, 1, 2, 3, -1])]
    return sum(a * x**i for i, a in enumerate(c))

def expr(r, depth):
    if depth == 0:
        return r.choice([x, x, x, sy.Integer(r.randint(1, 5)), x + r.randint(1, 4), 2 * x])
    a = expr(r, depth - 1)
    return r.choice([lambda: a + expr(r, depth - 1), lambda: a * expr(r, depth - 1), lambda: sy.sin(a), lambda: sy.cos(a), lambda: sy.exp(a),
                     lambda: sy.log(a**2 + 1), lambda: a / (expr(r, depth - 1)**2 + 1), lambda: a**r.randint(2, 3), lambda: sy.sqrt(a**2 + 1), lambda: sy.atan(a)])()

def problems(seed, count):
    r = random.Random(seed)
    for _ in range(count):
        e = expr(r, r.randint(1, 3))
        yield 'derivative', f'D[{write(e)}, x]', e
        e = expr(r, 2)
        yield 'simplify', f'Simplify[{write(e)}]', e
        num, den = poly(r, r.randint(0, 2)), sy.prod([poly(r, r.randint(1, 2)) for _ in range(r.randint(1, 2))])
        yield 'rational integral', f'Integrate[{write(num / den)}, x]', num / den
        m = r.randint(1, 3)
        e = r.choice([lambda: poly(r, m) * sy.exp(r.randint(1, 3) * x), lambda: poly(r, m) * sy.sin(r.randint(1, 3) * x), lambda: sy.sin(x)**r.randint(1, 4) * sy.cos(x)**r.randint(0, 4),
                      lambda: x**m * sy.log(x), lambda: 1 / (r.randint(3, 5) + r.randint(1, 2) * sy.cos(x)), lambda: x**m / sy.sqrt(x**2 + r.randint(1, 5)),
                      lambda: x * sy.atan(m * x), lambda: x**m * sy.sqrt(x + r.randint(1, 3)), lambda: sy.exp(x) / (1 + sy.exp(x)), lambda: x * sy.exp(-x**2)])()
        yield 'integral', f'Integrate[{write(e)}, x]', e
        yield 'definite integral', f'Integrate[{write(e)}, {{x, 1, 2}}]', e
        p = sy.expand(sy.prod([poly(r, r.randint(1, 3)) for _ in range(r.randint(1, 3))]))
        yield 'factor', f'Factor[{write(p)}]', p
        p = sy.expand(poly(r, r.randint(1, 4)))
        yield 'polynomial roots', f'Solve[{write(p)} == 0, x]', p
        a = r.randint(1, 4)
        e = r.choice([lambda: sy.sin(a * x) / (x * (1 + x)), lambda: (sy.exp(a * x) - 1 - a * x) / x**2, lambda: (sy.cos(x) - sy.cos(a * x)) / x**2, lambda: sy.log(1 + a * x) / sy.tan(x),
                      lambda: (sy.sqrt(1 + a * x) - 1) / x, lambda: (sy.tan(x) - x) / x**3, lambda: poly(r, 2) * sy.sin(x) / x])()
        yield 'limit at 0', f'Limit[{write(e)}, x -> 0]', e
        e = r.choice([lambda: poly(r, 3) / poly(r, r.randint(1, 4)), lambda: (1 + sy.Rational(a) / x)**x, lambda: sy.sqrt(x**2 + a * x) - x, lambda: x**a * sy.exp(-x), lambda: sy.log(x)**a / x])()
        yield 'limit at infinity', f'Limit[{write(e)}, x -> Infinity]', e
        e = r.choice([sy.exp(sy.sin(x)), sy.log(1 + x) * sy.cos(a * x), 1 / (1 - x - x**2), sy.tan(a * x), sy.sqrt(1 + x) * sy.exp(x), sy.atan(x) / (1 + a * x)])
        yield 'series', f'Series[{write(e)}, {{x, 0, 6}}]', e
        p = poly(r, r.randint(1, 4)).subs(x, k)
        yield 'finite sum', f'Sum[{write(p)}, {{k, 1, n}}]', p
        m = [[r.randint(-9, 9) for _ in range(4)] for _ in range(4)]
        yield 'determinant', f'Det[{str(m).replace("[", "{").replace("]", "}")}]', m
        v = r.randint(10**11, 10**15)
        yield 'factor integer', f'FactorInteger[{v}]', v
        v = r.choice([sy.sqrt(a + 1) + sy.exp(sy.Rational(1, a)), sy.sin(a) * sy.log(a + 2), sy.atan(sy.Rational(a, 7)) + sy.pi**a])
        yield 'digits', f'N[{write(v)}, 40]', v

def truth(kind, data, t):
    """True if right, False if wrong, None if the oracle can't tell."""
    if kind == 'derivative':
        return same(read(t), sy.diff(data, x))
    if kind == 'simplify':
        return same(read(t), data)
    if 'integral' in kind and kind != 'definite integral':
        return same(sy.diff(read(t), x), data)
    if kind == 'definite integral':
        try:
            q = mp.quad(sy.lambdify(x, data, 'mpmath'), [1, 1.5, 2])
        except ZeroDivisionError:
            return None
        return close(sy.N(read(t), 20), q, 1e-8)
    if kind == 'factor':
        e = read(t)
        parts = sum(m for _, m in sy.factor_list(data)[1])
        mine = sum((f.as_base_exp()[1] for f in sy.Mul.make_args(e) if f.has(x)), 0)
        return sy.expand(e - data) == 0 and mine == parts
    if kind == 'polynomial roots':
        mine = [complex(sy.N(read(s.split('->')[1].rstrip('}')), 20)) for s in re.findall(r'\{x -> [^{}]*\}', t)]
        want = {complex(z) for z in sy.Poly(data, x).nroots(n=20, maxsteps=200)}
        if any(min(abs(z - w) for w in want) > 1e-6 for z in mine):
            return False
        return all(min(abs(z - w) for z in mine) < 1e-4 for w in want)
    if kind.startswith('limit'):
        e = read(t)
        f = sy.lambdify(x, data, 'mpmath')
        if kind == 'limit at 0':
            if e.is_infinite:
                return None
            mp.mp.dps = 40
            u = (f(mp.mpf(10)**-12) + f(-mp.mpf(10)**-12)) / 2
            mp.mp.dps = 15
            return close(sy.N(e, 20), u, 1e-6)
        want = sy.limit(data, x, sy.oo)
        return sy.simplify(want - e) == 0 if want.is_finite else want == e
    if kind == 'series':
        want = sum(sy.series(data, x, 0, 7).removeO().coeff(x, j) * x**j for j in range(7))
        return sy.expand(read(t) - want) == 0
    if kind == 'finite sum':
        e = read(t)
        return all(e.subs(n, j) == sum(data.subs(k, i) for i in range(1, j + 1)) for j in (1, 2, 5, 9))
    if kind == 'determinant':
        return int(t) == sy.Matrix(data).det()
    if kind == 'factor integer':
        mine = {int(a): int(b) for a, b in re.findall(r'\{(\d+), (\d+)\}', t)}
        return mine == sy.factorint(data)
    if kind == 'digits':
        v = sy.N(data, 60)
        ulp = sy.Float(10, 60)**(sy.floor(sy.log(abs(v), 10)) - 39)  # one unit in the 40th digit
        return abs(sy.Float(t, 60) - v) <= ulp * sy.Float('0.5000001', 60)

def run(job):
    kind, q, data = job
    try:
        p = subprocess.run([QUOD, *ENGINE, '--json', q], capture_output=True, text=True, timeout=20)
        a = json.loads(p.stdout)
    except subprocess.TimeoutExpired:
        return kind, q, 'timeout', '', ''
    except json.JSONDecodeError:
        return kind, q, 'crash', '', p.stderr[:200]
    if not a['ok'] or not a['result']:
        return kind, q, 'no answer', '', a.get('error') or a.get('words')
    t = a['result']['text']
    try:
        ok = truth(kind, data, t)
    except Exception as e:
        return kind, q, 'oracle failed', a['grade'], f'{t}  ({type(e).__name__}: {e})'
    return kind, q, {True: 'right', False: 'WRONG', None: 'undecided'}[ok], a['grade'], t

def main():
    seed, count = (int(v) for v in (ARGS + ['1', '20'][len(ARGS):])[:2])
    jobs = list(problems(seed, count))
    table, bad = {}, []
    with cf.ProcessPoolExecutor(min(10, os.cpu_count() or 2)) as pool:
        for kind, q, out, grade, t in pool.map(run, jobs, chunksize=4):
            row = table.setdefault(kind, {})
            row[out] = row.get(out, 0) + 1
            if out == 'right':
                row[grade] = row.get(grade, 0) + 1
            else:
                bad.append((out, grade, q, t))
    cols = ['right', 'WRONG', 'no answer', 'undecided', 'oracle failed', 'timeout', 'crash', 'proved', 'exact', 'certified', 'checked', 'unverified']
    print(f'{"":20}' + ''.join(f'{c:>14}' for c in cols))
    for kind, row in table.items():
        print(f'{kind:20}' + ''.join(f'{row.get(c, "") or "":>14}' for c in cols))
    for b in sorted(bad)[:60]:
        print(*b, sep=' | ')
    # The promise that matters: nothing graded "proved" is ever wrong, and nothing crashes.
    fatal = [b for b in bad if b[0] in ('WRONG', 'crash')]
    print(f'{len(jobs)} problems, {sum(r.get("right", 0) for r in table.values())} right, {len(fatal)} wrong or crashed')
    sys.exit(1 if fatal else 0)

if __name__ == '__main__':
    main()
