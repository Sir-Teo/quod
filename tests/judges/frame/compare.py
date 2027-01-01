"""The kinds of comparison. Each says yes, no, or cannot say; nothing is loosened to get a yes.

Two numbers are equal if they differ by no more than both errors together (and `abs`, if the case
gives one). The error of a number is
    0                            for an exact one
    half a unit in the last digit  for a decimal that Quod calls certified, and for the kind `digits`
    rel * size                   for every other decimal of Quod; `rel` stands in the case, 1e-10 otherwise
    10^-digits * size            for a decimal of a judge; `digits` stands with the judge
"""
import random
from fractions import Fraction as Q
from .drivers import evaluate
from .values import SPECIAL, Call, Num, Sym, Unreadable, add, decimal, inverse, mul, neg, show

class Result:
    """ok: True, False, or None for "cannot be compared". coarse: equal, but Quod claims more digits than the judge can test."""
    def __init__(self, ok, why='', coarse=False):
        self.ok, self.why, self.coarse = ok, why, coarse

class Side:
    """A value with the relative error that its decimals have where they carry no other one."""
    def __init__(self, v, rel):
        self.v, self.rel = v, Q(rel)

def has_decimal(v):
    return v.dec if isinstance(v, Num) else any(map(has_decimal, v if isinstance(v, list) else v.args if isinstance(v, Call) else ()))

def with_error(v, rel):
    if isinstance(v, Num) and v.dec and not v.ere and not v.eim:
        return Num(v.re, v.im, rel * v.size(), rel * v.size(), True, v.ulp)
    return v

def leaf(v):
    return isinstance(v, (Num, bool, str)) or isinstance(v, Sym) and v.name in SPECIAL

def at(v, env_list, rel):
    """The values of a formula at some points, with their errors."""
    if leaf(v):
        return [with_error(v, rel)] * len(env_list)
    dec = has_decimal(v)
    out = []
    for w in evaluate(v, env_list):
        if isinstance(w, Num) and dec:
            w = Num(w.re, w.im, w.ere + rel * w.size(), w.eim + rel * w.size(), True)
        out.append(w)
    return out

def resolve(side, v=None):
    """Lists stay lists, and every formula in them becomes a number."""
    v = side.v if v is None else v
    if isinstance(v, list):
        return [resolve(side, e) for e in v]
    got = at(v, [{}], side.rel)[0]
    if got is None:
        raise Unreadable(f'no value for {show(v)[:80]}')
    return got

def equal(a, b, slack=0):
    """Are two resolved values equal? The first one is Quod's."""
    if isinstance(a, list) or isinstance(b, list):
        if not (isinstance(a, list) and isinstance(b, list)):
            return Result(False, f'a list against a single value: {show(a)[:80]} and {show(b)[:80]}')
        if len(a) != len(b):
            return Result(False, f'{len(a)} entries against {len(b)}')
        coarse = False
        for i, (x, y) in enumerate(zip(a, b)):
            r = equal(x, y, slack)
            if not r.ok:
                return Result(False, f'entry {i + 1}: {r.why}')
            coarse |= r.coarse
        return Result(True, '', coarse)
    if isinstance(a, Num) and isinstance(b, Num):
        re, im = abs(a.re - b.re), abs(a.im - b.im)
        if re <= a.ere + b.ere + slack and im <= a.eim + b.eim + slack:
            return Result(True, '', a.dec and bool(a.ere) and max(b.ere, b.eim) > max(a.ere, a.eim))
        return Result(False, f'{show(a)} against {show(b)}, apart by {decimal(max(re, im), 3)}')
    same = type(a) is type(b) and a == b
    return Result(same, '' if same else f'{show(a)} against {show(b)}')

# ---- the kinds

TINY = 'less than 10^-15'

def number(case, q, j):
    a, b = resolve(q), resolve(j)
    # A chance that no machine number holds: Quod says what it is below, and the judge says 0 or the tiny number itself
    if show(a).strip('"') == TINY and isinstance(b, Num):
        ok = 0 <= b.re and b.re + b.ere < 1e-15 and b.im == 0
        return Result(ok, '' if ok else f'{TINY} against {show(b)}')
    if isinstance(a, list) or isinstance(b, list):
        return Result(False, f'a list where one value was expected: {show(a)[:80]} and {show(b)[:80]}')
    return equal(a, b, case.abs)

def listed(case, q, j):
    return equal(resolve(q), resolve(j), case.abs)

def collected(case, q, j):
    """The same elements in any order, each as often (or, with multiplicity=False, at least once)."""
    a, b = resolve(q), resolve(j)
    if not (isinstance(a, list) and isinstance(b, list)):
        return Result(False, 'a list was expected on both sides')
    fits = [[equal(x, y, case.abs).ok for y in b] for x in a]
    coarse = any(equal(x, y, case.abs).coarse for i, x in enumerate(a) for k, y in enumerate(b) if fits[i][k])
    if not case.multiplicity:
        for x, row in zip(a, fits):
            if not any(row):
                return Result(False, f'{show(x)} is not among the judge\'s values')
        for k, y in enumerate(b):
            if not any(row[k] for row in fits):
                return Result(False, f'{show(y)} is missing')
        return Result(True, '', coarse)
    if len(a) != len(b):
        return Result(False, f'{len(a)} elements against {len(b)}')
    i = unpaired(fits)
    return Result(True, '', coarse) if i is None else Result(False, f'{show(a[i])} has no partner')

def unpaired(fits):
    """fits[i][k] says whether i and k may be partners. None if all find one, otherwise somebody who does not."""
    owner = {}
    def place(i, seen):
        for k, ok in enumerate(fits[i]):
            if ok and k not in seen:
                seen.add(k)
                if k not in owner or place(owner[k], seen):
                    owner[k] = i
                    return True
        return False
    return next((i for i in range(len(fits)) if not place(i, set())), None)

def truth(case, q, j):
    a, b = resolve(q), resolve(j)
    if isinstance(b, Num) and b.im == 0 and b.re in (0, 1):  # PARI and Octave say 1 and 0
        b = b.re == 1
    if not isinstance(a, bool) or not isinstance(b, bool):
        return Result(False, f'no truth: {show(a)} and {show(b)}')
    return equal(a, b)

def text(case, q, j):
    a, b = (s.v if isinstance(s.v, str) else show(s.v) for s in (q, j))
    return Result(a.split() == b.split(), f'"{a[:80]}" against "{b[:80]}"')

CONDITIONS = {'And', 'Or', 'Not', 'Equal', 'Unequal', 'Less', 'LessEqual', 'Greater', 'GreaterEqual'}

def points(case, many=False):
    """Where formulas are compared: the points of the case, or ten in the ranges of its variables (a hundred
    for conditions, which only say yes or no), always the same for a question."""
    names = list(case.vars)
    if case.points:
        return [p if isinstance(p, dict) else {names[0]: p} for p in case.points]
    r, out = random.Random('points ' + case.ask), []
    for _ in range(100 if many else 10):
        p = {}
        for name, span in case.vars.items():
            p[name] = Q(r.choice(span)) if isinstance(span, (range, list)) else Q(span[0]) + (Q(span[1]) - Q(span[0])) * Q(r.randint(1, 9972), 9973)
        out.append(p)
    return out

def both_at(case, q, j):
    where = points(case, any(isinstance(s.v, Call) and s.v.head in CONDITIONS for s in (q, j)))
    a = at(q.v, where, q.rel)
    if isinstance(j.v, list) and not isinstance(q.v, list):
        if not case.points or len(j.v) != len(where):
            raise Unreadable('the judge returned a list; values at points need `points` of the same length')
        b = [with_error(v, j.rel) for v in resolve(j)]
    else:
        b = at(j.v, where, j.rel)
    good = lambda v: isinstance(v, (Num, bool))  # noqa: E731
    pairs, lost = [], 0
    for p, x, y in zip(where, a, b):
        if good(y) and good(x):
            pairs.append((p, x, y))
        elif good(y) and isinstance(x, Sym):
            raise Gap(f'Quod has no finite value at {spot(p)}, the judge has {show(y)}')
        else:
            lost += 1
    if len(pairs) < min(3, len(where)):
        raise Unreadable(f'only {len(pairs)} of {len(where)} points have a value on both sides')
    return pairs

class Gap(Exception):
    pass

def spot(p):
    return ', '.join(f'{k} = {decimal(Q(v), 6)}' for k, v in p.items())

def function(case, q, j):
    """Equal as functions: the same value at every point. Conditions are compared the same way, by true and false."""
    if isinstance(q.v, list) and isinstance(j.v, list):
        if len(q.v) != len(j.v):
            return Result(False, f'{len(q.v)} entries against {len(j.v)}')
        for i, (x, y) in enumerate(zip(q.v, j.v)):
            r = function(case, Side(x, q.rel), Side(y, j.rel))
            if not r.ok:
                return Result(r.ok, f'entry {i + 1}: {r.why}')
        return Result(True)
    try:
        for p, x, y in both_at(case, q, j):
            r = equal(x, y, case.abs)
            if not r.ok:
                return Result(False, f'at {spot(p)}: {r.why}')
    except Gap as e:
        return Result(False, str(e))
    return Result(True)

def upto_constant(case, q, j):
    """Two antiderivatives: their difference is the same at every point. The range of the variable must hold no jump or pole."""
    try:
        pairs = both_at(case, q, j)
    except Gap as e:
        return Result(False, str(e))
    if len(pairs) < 3:
        raise Unreadable('three points are needed')
    if any(isinstance(v, bool) for _, x, y in pairs for v in (x, y)):
        return Result(False, 'a truth where a function was expected')
    gaps = [(p, add(x, neg(y))) for p, x, y in pairs]
    for p, g in gaps[1:]:
        r = equal(g, gaps[0][1], case.abs)
        if not r.ok:
            return Result(False, f'the difference is not constant, {spot(gaps[0][0])} and {spot(p)}: {r.why}')
    return Result(True)

def rank(rows):
    """Exact where every entry is exact, otherwise with machine numbers and the limit 1e-8 for rows of length 1."""
    if all(not e.ere and not e.eim and not e.dec for r in rows for e in r):
        zero, rows, minus = (lambda e: e.size() == 0), [list(r) for r in rows], (lambda a, f, b: add(a, neg(mul(f, b))))
        over, size = (lambda a, b: mul(a, inverse(b))), (lambda e: int(e.size() != 0))
    else:
        rows = [[complex(float(e.re), float(e.im)) for e in r] for r in rows]
        rows = [[e / (sum(abs(v) ** 2 for v in r) ** .5 or 1) for e in r] for r in rows]
        zero, minus, over, size = (lambda e: abs(e) < 1e-8), (lambda a, f, b: a - f * b), (lambda a, b: a / b), abs
    done = 0
    for c in range(len(rows[0]) if rows else 0):
        best = max(range(done, len(rows)), key=lambda i: size(rows[i][c]), default=None)
        if best is None or zero(rows[best][c]):
            continue
        rows[done], rows[best] = rows[best], rows[done]
        for i in range(done + 1, len(rows)):
            f = over(rows[i][c], rows[done][c])
            rows[i] = [minus(x, f, y) for x, y in zip(rows[i], rows[done])]
        done += 1
    return done

def vectors(q, j):
    """Both sides as lists of vectors of one length, or what is wrong with them."""
    a, b = ([v] if isinstance(v, list) and v and not isinstance(v[0], list) else v for v in (resolve(q), resolve(j)))
    for m in (a, b):
        if not isinstance(m, list) or not all(isinstance(r, list) and all(isinstance(e, Num) for e in r) for r in m):
            return None, None, 'vectors of numbers were expected'
    return a, b, 'vectors of different length' if len({len(r) for r in a + b}) > 1 else ''

def directions(case, q, j):
    """The same vectors in any order, each up to a factor: eigenvectors. Where an eigenvalue has a space of its own, use `span`."""
    a, b, why = vectors(q, j)
    if not why and len(a) != len(b):
        why = f'{len(a)} vectors against {len(b)}'
    if why:
        return Result(False, why)
    def parallel(x, y):
        k = max(range(len(y)), key=lambda i: y[i].size())
        return x[k].size() > max(x[k].ere, x[k].eim) and all(equal(mul(s, y[k]), mul(t, x[k]), case.abs).ok for s, t in zip(x, y))
    i = unpaired([[parallel(x, y) for y in b] for x in a])
    return Result(True) if i is None else Result(False, f'{show(a[i])} is no multiple of any vector of the judge')

def span(case, q, j):
    """Lists of vectors that span the same space: a null space, one eigenspace. If they fill the whole space this says nothing."""
    a, b, why = vectors(q, j)
    if why:
        return Result(False, why)
    ranks = rank(a), rank(b), rank(a + b)
    if ranks[0] < len(a):
        return Result(False, f'{len(a)} vectors that are not independent')
    if a and ranks[0] == ranks[1] == len(a[0]):
        return Result(None, 'both fill the whole space, so this proves nothing; use `directions`')
    return Result(ranks[0] == ranks[1] == ranks[2], f'dimensions {ranks[0]} and {ranks[1]}, together {ranks[2]}')

def digits(case, q, j):
    """Every digit that stands there is right: rounded, so at most half a unit in the last place away."""
    a, b = resolve(q), resolve(j)
    def go(a, b):
        if isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
            return next((r for r in map(go, a, b) if not r.ok), Result(True))
        if not (isinstance(a, Num) and isinstance(b, Num)) or not a.dec:
            return equal(a, b)
        if case.digits and a.size():
            e = Q(10) ** (order(a.size()) + 1 - case.digits)
            if a.ulp > e:
                return Result(False, f'fewer digits than the {case.digits} that were asked for: {show(a)}')
        if max(b.ere, b.eim) * 10 > a.ulp:
            return Result(None, f'the judge is not precise enough for {show(a)}')
        slack = a.ulp / 10 ** 6  # the judge's own error at a tie
        return equal(a, b, slack)
    return go(a, b)

def order(v):
    e = len(str(v.numerator)) - len(str(v.denominator))
    return e if v >= Q(10) ** e else e - 1

def contains(case, q, j):
    """Quod gave an interval, Interval[{a, b}] or {a, b}, and the judge's value lies in it."""
    v = q.v
    parts = list(v.args) if isinstance(v, Call) and v.head == 'Interval' else [v]
    spans, b = [resolve(Side(p, 0)) for p in parts], resolve(j)
    if not isinstance(b, Num) or b.im or not all(isinstance(s, list) and len(s) == 2 and all(isinstance(e, (Num, Sym)) for e in s) for s in spans):
        return Result(None, 'an interval and a real number were expected')
    def below(x, y):
        if isinstance(x, Sym) or isinstance(y, Sym):
            return getattr(x, 'name', '') == '-Infinity' or getattr(y, 'name', '') == 'Infinity'
        return x.re <= y.re
    low, high = Num(b.re - b.ere), Num(b.re + b.ere)
    if any(below(s[0], low) and below(high, s[1]) for s in spans):
        return Result(True)
    if any(below(s[0], high) and below(low, s[1]) for s in spans):
        return Result(None, 'the value lies too close to an end to tell')
    return Result(False, f'{show(b)} lies outside {show(v)}')

def holds(case, q, j):
    """The judge itself tested Quod's answer, and returned true, or a remainder that is 0."""
    b = resolve(j)
    for v in b if isinstance(b, list) else [b]:
        r = Result(v) if isinstance(v, bool) else equal(v, Num(0), case.abs) if isinstance(v, Num) else Result(False)
        if not r.ok:
            return Result(False, f'the test by the judge gave {show(b)[:120]}')
    return Result(True) if b != [] else Result(None, 'the judge returned an empty list')

def check(case, q, j):
    r = case.check(q.v, j.v)
    return Result(*r) if isinstance(r, tuple) else Result(r, 'the check of the case failed')

KINDS = {'number': number, 'list': listed, 'set': collected, 'bool': truth, 'text': text, 'function': function, 'upto-constant': upto_constant,
         'span': span, 'directions': directions, 'digits': digits, 'contains': contains, 'holds': holds, 'check': check}

def compare(case, q, j):
    try:
        return KINDS[case.kind](case, q, j)
    except Unreadable as e:
        return Result(None, str(e))
