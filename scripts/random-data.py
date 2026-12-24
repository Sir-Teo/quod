#!/usr/bin/env python3
"""Random calls of the data functions with the answers that plain Python lists, dicts, strings and `re` give.

    python3 scripts/random-data.py 5000 7 > $PWD/target/cases.tsv
    QUOD_CASES=$PWD/target/cases.tsv cargo test -p quod-kernel --test semantics

The first number says how many, the second where the random numbers start. The answers are computed here without Quod, and
written down in the format of crates/quod-kernel/tests/semantics.
"""
import itertools
import random
import re
import sys
from collections import Counter
from fractions import Fraction

R = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 1)


class Sym(str):
    """A name, as opposed to a text."""


def show(x):
    if isinstance(x, Sym):
        return str(x)
    if isinstance(x, bool):
        return str(x)
    if isinstance(x, str):
        return '"' + x.replace('\\', '\\\\').replace('"', '\\"').replace('\n', '\\n').replace('\t', '\\t') + '"'
    if isinstance(x, (list, tuple)):
        return '{' + ','.join(map(show, x)) + '}'
    if isinstance(x, dict):
        return '<|' + ','.join(show(k) + '->' + show(v) for k, v in x.items()) + '|>'
    if isinstance(x, Fraction):
        return str(x)
    return repr(x)


NO = Sym('REFUSED')
ABSENT = lambda k: Sym(f'Missing["KeyAbsent",{show(k)}]')


def ints(lo=0, hi=9, top=6):
    return [R.randint(-top, top) for _ in range(R.randint(lo, hi))]


def names(lo=0, hi=9):
    return [Sym(R.choice('abcde')) for _ in range(R.randint(lo, hi))]


def items(lo=0, hi=9):
    return R.choice([ints, names])(lo, hi)


def grid(m=None, n=None):
    m, n = m or R.randint(1, 5), n or R.randint(1, 5)
    return [[R.randint(-6, 6) for _ in range(n)] for _ in range(m)]


def text(lo=0, hi=12, of='aabbc1 2,é'):
    return ''.join(R.choice(of) for _ in range(R.randint(lo, hi)))


def table(hi=6):
    return {Sym(R.choice('abcdef')): R.randint(-5, 5) for _ in range(R.randint(0, hi))}


def uniq(l):
    return list(dict.fromkeys(l))


def at(l, k):
    """Position k as Quod counts it, or None."""
    return k - 1 if 1 <= k <= len(l) else len(l) + k if -len(l) <= k <= -1 else None


def span(l, a, b, d):
    """The positions from a to b in steps of d, or None if there are no such positions."""
    n = len(l)
    i, j = (k if k > 0 else n + 1 + k for k in (a, b))
    r = list(range(i, j + (1 if d > 0 else -1), d))
    if not r:
        # A run may be empty only if it ends right before it begins.
        return [] if i - j == (1 if d > 0 else -1) and 0 <= min(i, j) and max(i, j) <= n + 1 else None
    return [k - 1 for k in r] if 1 <= i <= n and 1 <= j <= n else None


CALLS = []


def call(f):
    CALLS.append(f)
    return f


def one(name, f, make=items):
    CALLS.append(lambda: (lambda l: (f'{name}[{show(l)}]', f(l)))(make()))


# ---------- lists ----------
one('Length', len)
one('Reverse', lambda l: l[::-1])
one('DeleteDuplicates', uniq)
one('Union', lambda l: sorted(set(l)))
one('Sort', sorted)
one('Tally', lambda l: [[k, n] for k, n in Counter(l).items()])
one('Counts', lambda l: dict(Counter(l)))
one('Split', lambda l: [list(g) for _, g in itertools.groupby(l)])
one('Gather', lambda l: [[x] * l.count(x) for x in uniq(l)])
one('First', lambda l: l[0] if l else NO)
one('Last', lambda l: l[-1] if l else NO)
one('Most', lambda l: l[:-1] if l else NO)
one('Rest', lambda l: l[1:] if l else NO)
one('Total', sum, ints)
one('Accumulate', lambda l: list(itertools.accumulate(l)), ints)
one('Differences', lambda l: [b - a for a, b in zip(l, l[1:])], ints)
one('Max', lambda l: max(l) if l else Sym('-Infinity'), ints)
one('Min', lambda l: min(l) if l else Sym('Infinity'), ints)
one('Mean', lambda l: Fraction(sum(l), len(l)) if l else NO, ints)
one('Median', lambda l: Fraction(sorted(l)[(len(l) - 1) // 2] + sorted(l)[len(l) // 2], 2) if l else NO, ints)
one('Ordering', lambda l: [k + 1 for k in sorted(range(len(l)), key=lambda k: l[k])])
one('Transpose', lambda m: [list(r) for r in zip(*m)], grid)
one('Flatten', lambda m: sum(m, []), grid)
one('PositionIndex', lambda l: {x: [k + 1 for k, y in enumerate(l) if x == y] for x in uniq(l)})
one('DuplicateFreeQ', lambda l: len(set(l)) == len(l))
one('Permutations', lambda l: [list(p) for p in uniq(itertools.permutations(l))], lambda: items(0, 4))
one('Subsets', lambda l: [list(c) for n in range(len(l) + 1) for c in itertools.combinations(l, n)], lambda: items(0, 5))
one('Commonest', lambda l: [k for k, n in Counter(l).items() if n == max(Counter(l).values())])
one('MinMax', lambda l: [min(l), max(l)], lambda: ints(1))
one('Tr', lambda m: sum(m[k][k] for k in range(min(len(m), len(m[0])))), grid)


@call
def part():
    l, k = items(1), R.randint(-10, 10)
    if k == 0:
        return f'{show(l)}[[0]]', Sym('List')
    return f'{show(l)}[[{k}]]', l[at(l, k)] if at(l, k) is not None else NO


@call
def part_span():
    l, a, b, d = items(), R.randint(-6, 6) or 1, R.randint(-6, 6) or 1, R.choice([1, 1, 1, 2, -1, 3])
    r = span(l, a, b, d)
    return f'{show(l)}[[{a};;{b}{"" if d == 1 else f";;{d}"}]]', NO if r is None else [l[k] for k in r]


@call
def part_many():
    m, k = grid(), R.randint(1, 5)
    return f'{show(m)}[[All,{k}]]', [r[k - 1] for r in m] if k <= len(m[0]) else NO


@call
def set_part():
    l, k, v = items(1), R.randint(-9, 9) or 1, R.choice([7, Fraction(1, 2), Sym('z'), [1, 2]])
    r = list(l)
    if at(l, k) is None:
        return f'l={show(l)}\tl[[{k}]]={show(v)}', NO
    r[at(l, k)] = v
    return f'l={show(l)}\tm=l\tl[[{k}]]={show(v)}\t{{l,m}}', [r, l]


@call
def set_loop():
    l, v = items(2), items(3, 9)
    r, steps = list(l), []
    for x in v:
        if R.random() < 0.4:
            r.append(x)
            steps.append(f'AppendTo[l,{show(x)}]')
        elif R.random() < 0.2:
            r.insert(0, x)
            steps.append(f'l=Prepend[l,{show(x)}]')
        else:
            k = R.randrange(len(r))
            r[k] = x
            steps.append(f'l[[{k + 1}]]={show(x)}')
    return f'l={show(l)}\t' + ';'.join(steps) + ';l', r


@call
def take_drop():
    l, n = items(), R.randint(-10, 10)
    if abs(n) > len(l):
        return f'{R.choice(["Take", "Drop"])}[{show(l)},{n}]', NO
    if R.random() < 0.5:
        return f'Take[{show(l)},{n}]', l[:n] if n >= 0 else l[n:]
    return f'Drop[{show(l)},{n}]', l[n:] if n >= 0 else l[:n]


@call
def insert_delete():
    l, k = items(1), R.randint(1, 9)
    if R.random() < 0.5:
        return f'Insert[{show(l)},z,{k}]', l[:k - 1] + [Sym('z')] + l[k - 1:] if k <= len(l) + 1 else NO
    return f'Delete[{show(l)},{k}]', l[:k - 1] + l[k:] if k <= len(l) else NO


@call
def join():
    v = [items(0, 4) for _ in range(R.randint(1, 4))]
    return f'Join[{",".join(map(show, v))}]', sum(v, [])


@call
def sets():
    a, b = items(), items()
    f, r = R.choice([('Union', set(a) | set(b)), ('Intersection', set(a) & set(b)), ('Complement', set(a) - set(b)), ('SymmetricDifference', set(a) ^ set(b))])
    # Numbers come before names in Quod.
    return f'{f}[{show(a)},{show(b)}]', sorted(r, key=lambda x: (isinstance(x, str), x))


@call
def subsets():
    a, b = names(), names(0, 3)
    f, r = R.choice([('SubsetQ', set(b) <= set(a)), ('ContainsAny', bool(set(a) & set(b))), ('ContainsNone', not set(a) & set(b)), ('ContainsOnly', set(a) <= set(b))])
    return f'{f}[{show(a)},{show(b)}]', r


@call
def partition():
    l, n, d = items(), R.randint(1, 4), R.randint(1, 4)
    if R.random() < 0.3:
        return f'Partition[{show(l)},UpTo[{n}]]', [l[k:k + n] for k in range(0, len(l), n)]
    return f'Partition[{show(l)},{n},{d}]', [l[k:k + n] for k in range(0, len(l) - n + 1, d)]


@call
def rotate():
    l, n = items(1), R.randint(-12, 12)
    k = n % len(l)
    return (f'RotateLeft[{show(l)},{n}]', l[k:] + l[:k]) if R.random() < 0.5 else (f'RotateRight[{show(l)},{n}]', l[-k:] + l[:-k] if k else l)


@call
def riffle():
    l = items(1)
    r = [y for x in l for y in (x, Sym('z'))][:-1]
    return f'Riffle[{show(l)},z]', r


@call
def pad():
    l, n = ints(), R.randint(0, 12)
    if R.random() < 0.5:
        return f'PadRight[{show(l)},{n}]', (l + [0] * n)[:n]
    return f'PadLeft[{show(l)},{n}]', ([0] * n + l)[len(l):]


@call
def sort_by():
    m = [[R.randint(0, 3), Sym(R.choice('abc'))] for _ in range(R.randint(0, 8))]
    f, k = R.choice([('First', 0), ('Last', 1)])
    return f'SortBy[{show(m)},{f}]', sorted(m, key=lambda r: (r[k], r))


@call
def sort_down():
    l = ints()
    return R.choice([f'Sort[{show(l)},Greater]', f'ReverseSort[{show(l)}]', f'Reverse[Sort[{show(l)}]]']), sorted(l, reverse=True)


@call
def largest():
    l = ints(1)
    n = R.randint(0, len(l))
    return R.choice([(f'TakeLargest[{show(l)},{n}]', sorted(l, reverse=True)[:n]), (f'TakeSmallest[{show(l)},{n}]', sorted(l)[:n])])


@call
def select():
    l = ints(0, 12)
    return R.choice([
        (f'Select[{show(l)},EvenQ]', [x for x in l if x % 2 == 0]),
        (f'Select[{show(l)},#>1&]', [x for x in l if x > 1]),
        (f'Select[{show(l)},#>1&,2]', [x for x in l if x > 1][:2]),
        (f'TakeWhile[{show(l)},#<3&]', list(itertools.takewhile(lambda x: x < 3, l))),
        (f'LengthWhile[{show(l)},#<3&]', len(list(itertools.takewhile(lambda x: x < 3, l)))),
        (f'AllTrue[{show(l)},#<5&]', all(x < 5 for x in l)),
        (f'AnyTrue[{show(l)},#>5&]', any(x > 5 for x in l)),
        (f'SelectFirst[{show(l)},#>3&,none]', next((x for x in l if x > 3), Sym('none'))),
        (f'GroupBy[{show(l)},EvenQ]', {b: [x for x in l if (x % 2 == 0) == b] for b in uniq([x % 2 == 0 for x in l])}),
        (f'GatherBy[{show(l)},Abs]', [[x for x in l if abs(x) == k] for k in uniq(map(abs, l))]),
        (f'SplitBy[{show(l)},EvenQ]', [list(g) for _, g in itertools.groupby(l, lambda x: x % 2 == 0)]),
        (f'CountsBy[{show(l)},Abs]', dict(Counter(map(abs, l)))),
        (f'MaximalBy[{show(l)},Abs]', [x for x in l if abs(x) == max(map(abs, l))]) if l else ('1', 1),
        (f'Position[{show(l)},1]', [[k + 1] for k, x in enumerate(l) if x == 1]),
        (f'Pick[{show(l)},{show([x % 3 for x in l])},1]', [x for x in l if x % 3 == 1]),
    ])


@call
def functional():
    l = ints(1)
    m = ints(len(l), len(l))
    return R.choice([
        (f'Map[#^2&,{show(l)}]', [x * x for x in l]),
        (f'MapThread[#1*#2&,{{{show(l)},{show(m)}}}]', [x * y for x, y in zip(l, m)]),
        (f'MapIndexed[#1*First[#2]&,{show(l)}]', [x * (k + 1) for k, x in enumerate(l)]),
        (f'Fold[2*#1+#2&,1,{show(l)}]', list(itertools.accumulate([1] + l, lambda s, x: 2 * s + x))[-1]),
        (f'FoldList[2*#1+#2&,1,{show(l)}]', list(itertools.accumulate([1] + l, lambda s, x: 2 * s + x))),
        (f'Apply[Plus,{show(l)}]', sum(l)),
        (f'{show(l)}.{show(m)}', sum(x * y for x, y in zip(l, m))),
        (f'Outer[Times,{show(l)},{show(m)}]', [[x * y for y in m] for x in l]),
        (f'Inner[Times,{show(l)},{show(m)},Plus]', sum(x * y for x, y in zip(l, m))),
        (f'NestList[#+{l[0]}&,0,4]', [l[0] * k for k in range(5)]),
        (f'Tuples[{show(l[:3])},2]', [list(p) for p in itertools.product(l[:3], repeat=2)]),
        (f'Range[{l[0]},{m[0]}]', list(range(l[0], m[0] + 1))),
        (f'BinCounts[{show(l)},{{-6,6,3}}]', [sum(1 for x in l if a <= x < a + 3) for a in range(-6, 6, 3)]),
        (f'Clip[{show(l)},{{-2,3}}]', [min(max(x, -2), 3) for x in l]),
    ])


# ---------- matrices ----------
def rref(m):
    m, p, r = [[Fraction(x) for x in row] for row in m], [], 0
    for c in range(len(m[0])):
        k = next((i for i in range(r, len(m)) if m[i][c]), None)
        if k is None:
            continue
        m[r], m[k] = m[k], m[r]
        m[r] = [x / m[r][c] for x in m[r]]
        for i in range(len(m)):
            if i != r:
                m[i] = [x - m[i][c] * y for x, y in zip(m[i], m[r])]
        p.append(c)
        r += 1
        if r == len(m):
            break
    return m, p


def det(m):
    return m[0][0] if len(m) == 1 else sum((-1) ** j * m[0][j] * det([r[:j] + r[j + 1:] for r in m[1:]]) for j in range(len(m)))


def mul(a, b):
    return [[sum(x * y for x, y in zip(r, c)) for c in zip(*b)] for r in a]


@call
def matrix():
    n, k = R.randint(1, 4), R.randint(1, 4)
    a, b, w = grid(n, n), grid(n, k), grid()
    if n > 1 and R.random() < 0.3:
        a[1] = [2 * x for x in a[0]]
    eye = [[int(i == j) for j in range(n)] for i in range(n)]
    regular = det(a) != 0
    solved = [r[n:] for r in rref([x + y for x, y in zip(a, b)])[0]]
    inverse = [r[n:] for r in rref([x + y for x, y in zip(a, eye)])[0]]
    return R.choice([
        (f'Det[{show(a)}]', det(a)),
        (f'{show(a)}.{show(b)}', mul(a, b)),
        (f'Inverse[{show(a)}]', inverse if regular else NO),
        (f'LinearSolve[{show(a)},{show(b)}]', solved) if regular else (f'Det[{show(a)}]', 0),
        (f'RowReduce[{show(w)}]', rref(w)[0]),
        (f'MatrixRank[{show(w)}]', len(rref(w)[1])),
        (f'MatrixPower[{show(a)},3]', mul(a, mul(a, a))),
        (f'Length[NullSpace[{show(w)}]]', len(w[0]) - len(rref(w)[1])),
        (f'Union[Flatten[{show(w)}.Transpose[Append[NullSpace[{show(w)}],0*{show(w[0])}]]]]', [0]),
        (f'KroneckerProduct[{show(a)},{show(b)}]', [[x * y for x in r for y in s] for r in a for s in b]),
    ])


# ---------- associations ----------
@call
def assoc():
    a, b, k, ks = table(), table(), Sym(R.choice('abcdef')), uniq(names(0, 4))
    both = {x: [t[x] for t in (a, b) if x in t] for x in {**a, **b}}
    return R.choice([
        (f'{show(a)}[{k}]', a.get(k, ABSENT(k))),
        (f'Lookup[{show(a)},{k},0]', a.get(k, 0)),
        (f'Lookup[{show(a)},{show(ks)},0]', [a.get(x, 0) for x in ks]),
        (f'KeyExistsQ[{show(a)},{k}]', k in a),
        (f'Keys[{show(a)}]', list(a)),
        (f'Values[{show(a)}]', list(a.values())),
        (f'KeyTake[{show(a)},{show(ks)}]', {x: a[x] for x in ks if x in a}),
        (f'KeyDrop[{show(a)},{show(ks)}]', {x: v for x, v in a.items() if x not in ks}),
        (f'Merge[{{{show(a)},{show(b)}}},Total]', {x: sum(v) for x, v in both.items()}),
        (f'Join[{show(a)},{show(b)}]', {**a, **b}),
        (f'KeySort[{show(a)}]', dict(sorted(a.items()))),
        (f'Sort[{show(a)}]', dict(sorted(a.items(), key=lambda p: p[1]))),
        (f'Map[#+1&,{show(a)}]', {x: v + 1 for x, v in a.items()}),
        (f'Select[{show(a)},#>0&]', {x: v for x, v in a.items() if v > 0}),
        (f'Total[{show(a)}]', sum(a.values())),
        (f'Normal[{show(a)}]', [Sym(f'{x}->{v}') for x, v in a.items()]),
        (f'KeyIntersection[{{{show(a)},{show(b)}}}]', [{x: v for x, v in t.items() if x in a and x in b} if t is a else {x: t[x] for x in a if x in b} for t in (a, b)]),
        (f'KeyComplement[{{{show(a)},{show(b)}}}]', {x: v for x, v in a.items() if x not in b}),
    ])


@call
def assoc_loop():
    a = table()
    r, steps = dict(a), []
    for _ in range(R.randint(1, 12)):
        k, v = Sym(R.choice('abcdef')), R.randint(-9, 9)
        if R.random() < 0.3:
            r.pop(k, None)
            steps.append(f'KeyDropFrom[t,{k}]')
        elif R.random() < 0.3:
            r[k] = v
            steps.append(f'AssociateTo[t,{k}->{v}]')
        else:
            r[k] = v
            steps.append(f't[{k}]={v}')
    return f't={show(a)}\tu=t\t' + ';'.join(steps) + ';{t,u}', [r, a]


# ---------- texts ----------
def digits(n, b):
    r = []
    while n:
        n, d = divmod(n, b)
        r.insert(0, d)
    return r or [0]


one('StringLength', len, text)
one('StringReverse', lambda s: s[::-1], text)
one('Characters', list, text)
one('ToCharacterCode', lambda s: [ord(c) for c in s], text)
one('ToUpperCase', str.upper, text)
one('StringTrim', str.strip, text)
one('StringSplit', str.split, text)


@call
def string():
    s, t, n, k = text(), text(0, 5), R.randint(-13, 13), R.randint(1, 13)
    fits, wide = abs(n) <= len(s), R.randint(0, 9)
    return R.choice([
        (f'{show(s)}<>{show(t)}', s + t),
        (f'StringTake[{show(s)},{n}]', (s[:n] if n >= 0 else s[n:]) if fits else NO),
        (f'StringDrop[{show(s)},{n}]', (s[n:] if n >= 0 else s[:n]) if fits else NO),
        (f'StringTake[{show(s)},{{{k}}}]', s[k - 1] if k <= len(s) else NO),
        (f'StringInsert[{show(s)},{show(t)},{k}]', s[:k - 1] + t + s[k - 1:] if k <= len(s) + 1 else NO),
        (f'StringPadLeft[{show(s)},{wide},"."]', s.rjust(wide, '.')[len(s.rjust(wide, '.')) - wide:]),
        (f'StringPadRight[{show(s)},{wide},"."]', s.ljust(wide, '.')[:wide]),
        (f'StringRepeat[{show(s)},{wide}]', s * wide),
        (f'StringPartition[{show(s)},{wide + 1}]', [s[i:i + wide + 1] for i in range(0, len(s) - wide, wide + 1)]),
        (f'StringRiffle[{show(list(s))},{show(t)}]', t.join(s)),
        (f'StringSplit[{show(s)},",",All]', s.split(',')),
    ])


@call
def numbers_as_text():
    n, b, w = R.choice([R.randint(0, 99), R.randint(0, 10 ** 40)]), R.choice([2, 3, 10, 16, 36, 1000]), R.randint(1, 9)
    d = digits(n, b)
    letters = '0123456789abcdefghijklmnopqrstuvwxyz'
    return R.choice([
        (f'IntegerDigits[{n},{b}]', d),
        (f'FromDigits[{show(d)},{b}]', n),
        (f'IntegerDigits[{n},{b},{w}]', ([0] * w + d)[-w:]),
        (f'IntegerLength[{n},{b}]', len(d) if n else 0),
        (f'IntegerString[{n},{b}]', ''.join(letters[x] for x in d)) if b <= 36 else (f'IntegerReverse[{n}]', int(str(n)[::-1])),
        (f'DigitCount[{n},{b},1]', d.count(1)),
    ])


def pattern(deep=2):
    """A regular expression that Python and Quod read alike, without back references."""
    r = R.random()
    if deep == 0 or r < 0.35:
        return R.choice(['a', 'b', 'c', '1', '.', '[ab]', '[^a]', r'\d', r'\w', r'\s', 'ab', ',', 'é'])
    if r < 0.6:
        return pattern(deep - 1) + pattern(deep - 1)
    if r < 0.75:
        return f'(?:{pattern(deep - 1)}|{pattern(deep - 1)})'
    return f'(?:{pattern(deep - 1)})' + R.choice(['*', '+', '?', '*?', '+?', '??', '{2}', '{1,2}', '{0,2}?'])


def found(p, s):
    """The matches from left to right. An empty one may stand right after another match in Python and not in Quod."""
    out, k = [], 0
    while k <= len(s):
        m = p.search(s, k)
        if not m:
            break
        out.append(m)
        k = m.end() if m.end() > m.start() else m.end() + 1
    return out


@call
def regular():
    s, src = text(0, 14), pattern(3)
    if R.random() < 0.2:
        src = R.choice(['^', r'\b', '']) + src + R.choice(['$', r'\b', ''])
    p, q = re.compile(src), f'RegularExpression[{show(src)}]'
    m = found(p, s)
    cut, k = [], 0
    for x in m:
        cut.append(s[k:x.start()])
        k = x.end()
    cut.append(s[k:])
    return R.choice([
        (f'StringCases[{show(s)},{q}]', [x.group() for x in m]),
        (f'StringMatchQ[{show(s)},{q}]', p.fullmatch(s) is not None),
        (f'StringContainsQ[{show(s)},{q}]', p.search(s) is not None),
        (f'StringCount[{show(s)},{q}]', len(m)),
        (f'StringReplace[{show(s)},{q}->"<>"]', '<>'.join(cut)),
        (f'StringPosition[{show(s)},{q},Overlaps->False]', [[x.start() + 1, x.end()] for x in m]),
        (f'StringSplit[{show(s)},{q},All]', cut),
        (f'StringStartsQ[{show(s)},{q}]', p.match(s) is not None),
    ])


@call
def groups():
    s = text(0, 14)
    a, b = pattern(1), pattern(1)
    src = f'({a})({b})'
    p, q = re.compile(src), f'RegularExpression[{show(src)}]'
    out, k = '', 0
    for m in found(p, s):
        out += s[k:m.start()] + f'[{m[2]}|{m[1]}]'
        k = m.end()
    return f'StringReplace[{show(s)},{q}->"[$2|$1]"]', out + s[k:]


@call
def expression():
    """Patterns written with ~~, against the regular expressions they stand for."""
    s = text(0, 14)
    all_ = [('"a"', 'a'), ('"b"', 'b'), ('_', '(?:.)'), ('__', '(?:.+)'), ('___', '(?:.*)'), ('DigitCharacter', '[0-9]'), ('LetterCharacter', '[abcé]'), ('Whitespace', r'\s+'),
            ('("a"|"b")', '[ab]'), ('DigitCharacter..', '[0-9]+'), ('Shortest[__]', '(?:.+?)'), ('("a"|"bc")..', '(?:a|bc)+'), ('Except["a"]', '[^a]'), ('""', '')]
    v = [R.choice(all_) for _ in range(R.randint(1, 4))]
    q, p = '~~'.join(x[0] for x in v), re.compile(''.join(x[1] for x in v), re.S)
    m = found(p, s)
    return R.choice([
        (f'StringCases[{show(s)},{q}]', [x.group() for x in m]),
        (f'StringMatchQ[{show(s)},{q}]', p.fullmatch(s) is not None),
        (f'StringPosition[{show(s)},{q},Overlaps->False]', [[x.start() + 1, x.end()] for x in m]),
    ])


def main():
    for n in range(int(sys.argv[1]) if len(sys.argv) > 1 else 1000):
        src, want = R.choice(CALLS)()
        print('\t'.join([f'random{n}', '', show(want), src]))


main()
