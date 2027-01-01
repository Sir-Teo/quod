#!/usr/bin/env python3
"""Does the frame bite? A Quod that lies has to be caught in every kind of comparison.

  teeth.py            all of it; ends with 1 if something is wrong
The first part puts invented answers of Quod against known truths: the right one has to agree and
each wrong one has to be found. The second part asks every judge that is installed something known,
something impossible, and something that never ends, and then whether it still works. The third
writes every function of names.py for every judge and compares its value with that of mpmath.
"""
import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from frame import *  # noqa: E402,F403
from frame.cases import settle  # noqa: E402
from frame.compare import KINDS  # noqa: E402
from frame.drivers import Failed, Missing, close_all, judge  # noqa: E402
from frame.names import CONSTANTS, FUNCTIONS, WRITE  # noqa: E402
from frame.quod import Answer  # noqa: E402

class Liar:
    """Stands in for Quod and says what it is told."""
    def __init__(self, text, grade='exact', reading='f[x]', **more):
        self.a = Answer(text, grade, reading, **more)

    def ask(self, *_):
        return self.a

def known(v, **more):
    return constant(read(v, 'quod') if isinstance(v, str) else v, **more)

PI = '3.14159265358979323846264338327950288419716939937510582'
# kind, options, the judge, right answers of Quod, wrong ones. A pair is a text and its grade.
TABLE = [
    ('number', {}, known('7/3'), ['7/3', 'Gamma[10/3]/Gamma[7/3]', ('2.333333333333', 'checked')], ['7/4', '-7/3', '2', ('2.3333333', 'checked'), '{7/3}', 'True', 'Infinity', '7/3 + I/10^30']),
    ('number', {}, known('Infinity'), ['Infinity'], ['-Infinity', '10^100', 'ComplexInfinity', 'Indeterminate']),
    ('number', {}, known('1.5e-20'.replace('e', '*^')), ['3*10^-20/2'], ['0', '1/10^20']),
    ('number', {}, known(PI, digits=50), [('3.14159265358979323846', 'certified'), 'Pi'], [('3.14159265358979323847', 'certified'), ('3.14159265358979323845', 'certified'), '355/113', ('3.1415927', 'checked')]),
    ('number', {}, known('1/2 + Sqrt[3]*I/2'), ['E^(I*Pi/3)'], ['E^(-I*Pi/3)', '1/2', 'Sqrt[3]*I/2']),
    ('number', {'exact': True}, known('1/2'), ['1/2'], [('0.5', 'checked')]),
    ('number', {'abs': 1e-12}, known(0), [('1.*^-16', 'checked')], [('1.*^-9', 'checked'), '1/1000']),
    ('number', {'reading': 'the mean'}, known(2), [], ['2']),
    ('digits', {'digits': 20}, known(PI, digits=50), [('3.1415926535897932385', 'certified'), ('3.1415926535897932385', 'checked')], ['3.1415926535897932384', '3.1415926535897932386', '3.14159265358979', '3.24']),
    ('list', {}, known('{1, 2, {3, 4}}'), ['{1, 2, {3, 4}}', '{1, Sqrt[4], {3, 4}}'], ['{2, 1, {3, 4}}', '{1, 2, {3, 5}}', '{1, 2, 3, 4}', '{1, 2}', '{1, 2, {3}}', '5']),
    ('set', {}, known('{1, 1, Sqrt[2]}'), ['{{x -> Sqrt[2]}, {x -> 1}, {x -> 1}}', '{1, Sqrt[2], 1}'], ['{1, Sqrt[2]}', '{1, Sqrt[2], Sqrt[2]}', '{1, 1, -Sqrt[2]}', '{1, 1, 1, Sqrt[2]}', '{}', '1']),
    ('set', {'multiplicity': False}, known('{1, 1, 2}'), ['{2, 1}'], ['{1}', '{1, 2, 3}', '{}']),
    ('set', {}, known('{{1, 2}, {2, 1}}'), ['{{y -> 1, x -> 2}, {x -> 1, y -> 2}}'], ['{{x -> 1, y -> 2}}', '{{x -> 1, y -> 2}, {x -> 2, y -> 2}}']),
    ('bool', {}, known(1), ['True'], ['False', '1', '{True}']),
    ('text', {}, known('"green tree"'), ['"green tree"', '"green  tree"'], ['"green"', '"Green tree"', '"tree green"']),
    ('function', {}, known('Sin[x]^2'), ['1 - Cos[x]^2', '(1 - Cos[2*x])/2'], ['Sin[x]^2 + 1/10^30', 'Sin[x]', 'Cos[x]^2', '-Sin[x]^2', '0', ('1.0001*Sin[x]^2', 'checked')]),
    ('function', {}, known('x^2 < 2'), ['-Sqrt[2] < x < Sqrt[2]'], ['x > Sqrt[2]', 'x < 1', 'True']),
    ('function', {'points': ['1/2', '1', '3/2']}, known('{1/4, 1, 9/4}'), ['x^2'], ['x^2 + 1', 'Abs[x]', '2*x^2', '1/(x - 1)']),
    ('function', {'vars': {'n': range(1, 30)}}, known('n*(n + 1)/2'), ['Binomial[n + 1, 2]'], ['n*(n - 1)/2', 'n^2/2']),
    ('function', {}, known('{x, x^2}'), ['{x, x*x}'], ['{x, x}', '{x}', '{x^2, x}']),
    ('upto-constant', {}, known('Log[x]'), ['Log[x] + 5', 'Log[3*x]', 'Log[-x]'], ['Log[x]/2', '-Log[x]', 'Log[x] + x/10^20', '7']),
    ('span', {}, known('{{1, 2, 0}, {0, 0, 1}}'), ['{{2, 4, 3}, {1, 2, -1}}', '{{0., 0., 2.}, {0.5, 1., 0.}}'], ['{{1, 2, 0}}', '{{1, 2, 0}, {0, 1, 1}}', '{{1, 2, 0}, {2, 4, 0}}', '{{1, 2}, {0, 1}}', '{}']),
    ('span', {}, known('{1, Sqrt[2]}'), ['{{Sqrt[2], 2}}', '{1/Sqrt[2], 1}'], ['{{Sqrt[2], -2}}', '{{2, 1}}', '{0, 0}']),
    ('directions', {}, known('{{1, 2}, {1, -Sqrt[2]}}'), ['{{Sqrt[2], -2}, {-2, -4}}', '{{0.5, 1.}, {1/Sqrt[2], -1}}'], ['{{1, 2}, {1, Sqrt[2]}}', '{{1, 2}, {1, 2}}', '{{1, 2}, {0, 0}}', '{{1, 2}}', '{1, 2}']),
    ('contains', {}, known(PI, digits=50), ['Interval[{3, 4}]', 'Interval[{314/100, 315/100}]', '{3, Infinity}'], ['Interval[{4, 5}]', 'Interval[{315/100, 316/100}]', 'Interval[{1, 2}, {4, 5}]']),
    ('holds', {}, lambda v: constant(v.re ** 2 == 9 if isinstance(v, Num) else False), ['3', '-3'], ['4', '{3}']),
    ('holds', {}, lambda v: constant(v.re ** 2 - 9), ['3', '-3'], ['4']),
    ('check', {'check': lambda q, j: q.re % j.re == 0}, known(7), ['14'], ['15']),
]

def comparisons():
    bad, count = [], 0
    for kind, more, j, right, wrong in TABLE:
        for answers, want in ((right, 'agree'), (wrong, 'disagree')):
            for a in answers:
                a, grade = a if isinstance(a, tuple) else (a, 'exact')
                got = settle(Case('invented', j, kind, **more), Liar(a, grade))
                count += 1
                if got.verdict != want:
                    bad.append(f'{kind} {more}: {a} [{grade}] gives {got.verdict}, not {want}: {got.why}')
    bad += [f'the kind {k} has no wrong answer here' for k in KINDS if not any(row[0] == k and row[4] for row in TABLE)]
    return bad, count

def verdicts():
    """Everything besides right and wrong has a name of its own and is never counted as agreement."""
    gone = judge('gp', '')('1')
    gone.run = lambda: (_ for _ in ()).throw(Missing('gp'))
    fails = judge('gp', '')('1')
    fails.run = lambda: (_ for _ in ()).throw(Failed('no'))
    two = [known(2), known(3)]
    table = [
        ('agree', Case('q', [known(2), gone]), Liar('2')), ('skipped', Case('q', gone), Liar('2')), ('not-comparable', Case('q', fails), Liar('2')),
        ('agree', Case('q', [fails, known(2)]), Liar('2')), ('disagree', Case('q', [fails, known(2)]), Liar('3')),
        ('judges-disagree', Case('q', two), Liar('2')), ('judges-disagree', Case('q', two), Liar('5')), ('disagree', Case('q', [known(2), known(2)]), Liar('3')),
        ('quod-refused', Case('q', known(2)), Liar(None, words='too hard')), ('quod-refused', Case('q', known(2)), Liar('Foo[2]', 'none', 'Foo[2]')),
        ('quod-refused', Case('q', known(2), 'function'), Liar('1 + Integrate[f[x], x]', 'none', 'Integrate[1 + f[x], x]')),
        ('disagree', Case('q', known(2)), Liar(None, crash=True)), ('not-comparable', Case('q', known(2)), Liar('Mystery[2]', 'exact', 'g[2]')),
        ('not-comparable', Case('q', known('3.14', digits=3), 'digits'), Liar('3.1415926535', 'certified')), ('not-comparable', Case('q', known(2)), Liar('2 @@ 3')),
        ('not-comparable', Case('q', known('{{1, 2}, {3, 4}}'), 'span'), Liar('{{1, 0}, {0, 1}}')), ('not-comparable', Case('q', known('1/(x - x)'), 'function'), Liar('x')),
    ]
    return [f'{c.kind} "{q.a.text}": {r.verdict}, not {want} ({r.why})' for want, c, q in table if (r := settle(c, q)).verdict != want], len(table)

# name, something known, its value, something without an answer, something that takes too long
JUDGES = [
    (gp, '[1/3,2;3,4+I]', '{{1/3, 2}, {3, 4 + I}}', '1/0', 'for(i=1,10^12,i)'),
    (maxima, 'matrix([1/3,2],[3,4+%i])', '{{1/3, 2}, {3, 4 + I}}', '1/0', 'block([i],for i:1 thru 10^9 do i,1)'),
    (gap, '[[1/3,2],[3,4+E(4)]]', '{{1/3, 2}, {3, 4 + I}}', '1/0', 'Number([1..10^9],i->i=1)'),
    (octave, '{[1/4,2;3,4+i], true}', '{{{1/4, 2}, {3, 4 + I}}, True}', 'inv("a", 3)', 'ones(1,10)(pause(60))'),
    (R, 'list(matrix(c(1,2,3,4),nrow=2), TRUE)', '{{{1, 3}, {2, 4}}, True}', 'stop("no")', 'Sys.sleep(60)'),
    (python, '[np.array([[0.25,2],[3,4]]), Fraction(1,3), np.bool_(True)]', '{{{1/4, 2}, {3, 4}}, 1/3, True}', '1/0', '__import__("time").sleep(60)'),
    (sympy, '[sqrt(2)*pi/3, Matrix([[1,2],[3,4]]), Rational(1,3), mp.pi]', '{Sqrt[2]*Pi/3, {{1, 2}, {3, 4}}, 1/3, Pi}', '1/0', '__import__("time").sleep(60)'),
    (z3, '(declare-const a Real)(assert (= (* 3 a) (- 1)))(check-sat)(get-value (a))', '{True, {-1/3}}', '(get-value (a))', None),
    (units, '10 km -> 2500 m', '4', '1 km -> kg', None),
    (glpsol, 'var x >= 0; maximize z: 3*x; s.t. c: 2*x <= 5; solve; end;', '15/2', 'nonsense', None),
]

def judges():
    bad, count, missing = [], 0, []
    for make, code, want, nothing, slow in JUDGES:
        name = make.__name__
        try:
            make(code).run()
        except Missing:
            missing.append(name)
            continue
        except Exception as e:
            bad.append(f'{name}: {e}')
            continue
        def right():
            r = settle(Case('invented', make(code), 'list' if want[0] == '{' else 'number'), Liar(want))
            return [] if r.verdict == 'agree' else [f'{name}: {r.judges} ({r.why})']
        bad += right()
        for c, t in ((nothing, 20), (slow, 1)):
            if c:
                count += 1
                try:
                    bad.append(f'{name}: {c} gave {show(make(c, timeout=t).run())} instead of nothing')
                except Failed:
                    pass
                bad += right()
        count += 1
    return bad, count, missing

SPECIMENS = {'Factorial': '[5]', 'Binomial': '[7, 3]', 'GCD': '[84, 36]', 'LCM': '[4, 6]', 'Mod': '[17, 5]', 'Max': '[2, 3]', 'Min': '[2, 3]', 'Sign': '[-3]', 'Floor': '[7/2]', 'Ceiling': '[7/2]', 'ArcCosh': '[3/2]',
             'Re': '[2 + 3*I]', 'Im': '[2 + 3*I]', 'Arg': '[1 + 2*I]', 'Conjugate': '[1 + 2*I]', 'Abs': '[3 + 4*I]', 'PolyLog': '[2, 1/3]', 'PolyGamma': '[1, 5/2]', 'Zeta': '[3]', 'HarmonicNumber': '[4]', 'LegendreP': '[3, 2/5]',
             'Beta': '[3/2, 5/2]', 'BesselJ': '[1, 3/2]', 'BesselY': '[1, 3/2]', 'BesselI': '[1, 3/2]', 'BesselK': '[1, 3/2]', 'HermiteH': '[3, 2/5]', 'LaguerreL': '[3, 2/5]', 'ChebyshevT': '[3, 2/5]', 'ChebyshevU': '[3, 2/5]', 'LogIntegral': '[3]'}

def languages():
    bad, count = [], 0
    for first in (row.split()[0] for table in (FUNCTIONS, CONSTANTS) for row in table.strip().splitlines()):
        f = first + SPECIMENS.get(first, '[2/5]') if first in FUNCTIONS.split() else first
        for make, d, wrap in ((gp, 'gp', '{}'), (maxima, 'maxima', 'float({})'), (sympy, 'sympy', '{}'), (octave, 'octave', '{}'), (R, 'r', '{}'), (python, 'python', '{}')):
            if first == 'Infinity' or first not in WRITE[d]:
                continue
            r = settle(Case('invented', make(wrap.format(to(f, d)))), Liar({'GCD[84, 36]': '12', 'LCM[4, 6]': '12'}.get(f, f)))
            count += r.verdict != 'skipped'
            if r.verdict not in ('agree', 'skipped'):
                bad.append(f'{make.__name__}: {to(f, d)} for {f}: {r.verdict} {r.judges} {r.why}'[:300])
    return bad, count

def main():
    bad, n = comparisons()
    more, m = verdicts()
    worse, k, missing = judges()
    last, w = languages()
    worse += last
    close_all()
    for b in bad + more + worse:
        print('FAULT', b)
    print(f'{n} comparisons, {m} verdicts, {k} questions to judges, {w} functions written for them: {len(bad + more + worse)} faults')
    if missing:
        print('not installed: ' + ', '.join(missing))
    sys.exit(1 if bad + more + worse else 0)

if __name__ == '__main__':
    main()
