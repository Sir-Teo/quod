"""Writes tests/depth/first/*.tsv: tasks of each field with truths worked out here and never taken from Quod.

    python scripts/depth/make.py            all fields, needs SymPy 1.14 and mpmath
    python scripts/depth/make.py algebra    one of them

A field is one file in the folder `first`. It calls topic(...) and then one of the functions below for each task; a truth that is
written as a text has an assert beside it, or says who found it. docs/DEPTH.md explains how a truth is written. The list
`first` is frozen: a new task belongs to a new list, and a truth is only changed where it was false, with the reason."""
import os
import sys

import mpmath as mp
import sympy as sp

sys.dont_write_bytecode = True
mp.mp.dps = 40
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, '..', '..', 'tests', 'depth', 'first')
lines, seen = [], set()


def topic(name):
    lines.append(f'## {name}')


def t(question, want, by='hand'):
    q = question.replace('\n', '\\n')
    assert q not in seen and '\t' not in q + want, q
    seen.add(q)
    lines.append(f'{q}\t{want}\t{by}')


def code(e):
    """In the notation of the language; numbers of mpmath with 16 digits."""
    if isinstance(e, (list, tuple)):
        return '{' + ', '.join(map(code, e)) + '}'
    if isinstance(e, str):
        return e
    if isinstance(e, (float, mp.mpf)):
        return mp.nstr(mp.mpf(e), 16, min_fixed=-30, max_fixed=30)
    if isinstance(e, mp.mpc):
        return f'{code(e.real)} + ({code(e.imag)}) I'
    return sp.mathematica_code(sp.sympify(e)).replace('\n', '')


def exact(q, e, by='sympy'):
    t(q, 'exact ' + code(e), by)


def value(q, e, by='sympy'):
    t(q, 'value ' + code(e), by)


def close(q, e, by='mpmath', tol=''):
    """Right to six digits, or to tol."""
    t(q, f'close({tol}) {code(e)}' if tol else 'close ' + code(e), by)


def roots(q, sols, by='sympy'):
    """sols: one dictionary per solution."""
    t(q, 'roots {' + ', '.join('{' + ', '.join(f'{k} -> {code(v)}' for k, v in s.items()) + '}' for s in sols) + '}', by)


def holds(q, cond, by='hand'):
    t(q, 'holds ' + cond, by)


def slope(q, f, x='x', by='sympy'):
    t(q, f'slope {{{code(f)}, {x}}}', by)


def says(q, text, by='hand'):
    t(q, 'says ' + text, by)


def best(q, v, by='hand', **at):
    """The least or largest value and where it is, on the page or as {v, {x -> 1}}."""
    says(q, f'{v} & ' + ' & '.join(f'{k} = {w}' for k, w in at.items()) + f' || {{{v}, {{' + ', '.join(f'{k} -> {w}' for k, w in at.items()) + '}}', by)


def drawn(q, *what):
    t(q, 'drawn ' + ' & '.join(what or ['picture']), 'hand')


def digits(q, e, n):
    """All of n digits, as the text of the number."""
    with mp.workdps(n + 15):
        x = mp.mpf(sp.N(e, n + 12)) if isinstance(e, sp.Basic) else e()
        t(q, 'digits ' + mp.nstr(x, n, strip_zeros=False, min_fixed=-60, max_fixed=60), 'mpmath')


def refuse(q, why):
    t(q, 'refuse', why)


if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    sys.modules['make'] = sys.modules['__main__']
    names = sys.argv[1:] or sorted(f[:-3] for f in os.listdir(os.path.join(HERE, 'first')) if f.endswith('.py'))
    for n in names:
        lines[:] = []
        exec(compile(open(os.path.join(HERE, 'first', n + '.py')).read(), n + '.py', 'exec'), {'__name__': n})
        with open(os.path.join(OUT, n + '.tsv'), 'w') as f:
            f.write(f'# Written by scripts/depth/first/{n}.py. Frozen: see docs/DEPTH.md.\n' + '\n'.join(lines) + '\n')
        print(n, sum(not l.startswith('#') for l in lines))
