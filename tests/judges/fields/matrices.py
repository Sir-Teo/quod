"""Matrices, numerics, curves through points, best choices, signals, control, and array programs as MATLAB users type them.

Every kind is a function with the sign @kind. It gets the seeded generator and yields one or more cases.
Kinds whose tag ends in "(no answer)" ask something that has none: there a refusal is right, and any value is a disagreement.
"""
from fractions import Fraction as Q
from functools import wraps
import math, re
from frame import *

KINDS = []
def kind(f):
    KINDS.append(f)
    return f

def cases(r, count):
    for f in KINDS:
        for _ in range(count):
            yield from f(r)

# ---- writing

def W(m):
    """For Quod."""
    return to(value(m), 'quod')
def P(m):
    """For Python, exact numbers as Fraction or int."""
    return repr(m) if not isinstance(m, list) else '[' + ', '.join(P(e) for e in m) + ']'
def F(m):
    """For NumPy, as machine numbers."""
    return f'np.array({P(m)}, float)'
def M(m):
    """A matrix in the brackets of MATLAB, Octave and PARI."""
    return '[' + '; '.join(', '.join(str(e) for e in row) for row in m) + ']'
def G(m):
    if m and isinstance(m[0], list):
        return f'Mat({to(value(m[0]), "gp")})' if len(m) == 1 else to(value(m), 'gp')
    return '[' + ', '.join(str(e) for e in m) + ']'
def S(m):
    """For SymPy, with exact fractions."""
    go = lambda e: '[' + ', '.join(map(go, e)) + ']' if isinstance(e, list) else f'Rational({Q(e).numerator}, {Q(e).denominator})'
    return f'Matrix({go(m)})' if m and isinstance(m[0], list) else go(m)
def FL(m):
    """For python-flint, over the fractions."""
    return f'flint.fmpq_mat({len(m)}, {len(m[0])}, [{", ".join(f"flint.fmpq({Q(e).numerator}, {Q(e).denominator})" for row in m for e in row)}])'
def whole(v):
    """Exact whole numbers of Quod as int."""
    if isinstance(v, list):
        return [whole(e) for e in v]
    if not isinstance(v, Num) or v.dec or v.re.denominator != 1:
        raise Unreadable('not a whole number')
    return int(v.re)
def dec(m):
    """The same numbers with a point, so that Quod works with machine numbers."""
    if isinstance(m, list):
        return '{' + ', '.join(dec(e) for e in m) + '}'
    s = repr(float(m))
    if 'e' in s:
        a, b = s.split('e')
        s = f'{a}*^{int(b)}'
    return s
def text(s):
    """A program for ArrayValue, as a text of Quod."""
    return 'ArrayValue["' + s.replace('\\', '\\\\').replace('"', '\\"') + '"]'
def key(name):
    """One entry of an answer that is a list of names with values, or of Findings."""
    def find(v):
        if isinstance(v, Call) and v.head == 'Rule' and v.args[0] == name:
            return v.args[1]
        for e in v if isinstance(v, list) else v.args if isinstance(v, Call) else ():
            got = find(e)
            if got is not None:
                return got
        return None
    def get(v):
        got = find(v)
        if got is None:
            raise Unreadable(f'no entry "{name}"')
        return got
    return get
def or_infinity(name):
    def get(v):
        try:
            return key(name)(v)
        except Unreadable:
            return Sym('Infinity')
    return get
def keys(*names):
    return lambda v: [key(n)(v) for n in names]

# ---- drawing

def mat(r, n, m=None, style=None):
    """A matrix of exact numbers; the awkward ones come as often as the plain ones."""
    m = m or n
    style = style or r.choice(['small', 'small', 'zeros', 'fractions', 'big', 'dependent', 'symmetric', 'triangular', 'tiny'])
    a = [[r.randint(-6, 6) for _ in range(m)] for _ in range(n)]
    if style == 'zeros':
        a = [[e if r.random() < .4 else 0 for e in row] for row in a]
    elif style == 'fractions':
        a = [[Q(e, r.randint(1, 7)) for e in row] for row in a]
    elif style == 'big':
        a = [[r.randint(-10 ** 9, 10 ** 9) for _ in row] for row in a]
    elif style == 'tiny':
        a = [[Q(e, 10 ** 6) for e in row] for row in a]
    elif style == 'dependent' and n > 1:
        i, j = r.sample(range(n), 2)
        a[i] = [r.choice([-2, 1, 3]) * e for e in a[j]] if r.random() < .5 or n < 3 else [sum(a[k][c] for k in range(n) if k != i) for c in range(m)]
    elif style == 'symmetric' and n == m:
        a = [[a[min(i, j)][max(i, j)] for j in range(n)] for i in range(n)]
    elif style == 'triangular':
        d = r.randint(-3, 3)
        a = [[0 if j < i else d if i == j and r.random() < .7 else a[i][j] for j in range(m)] for i in range(n)]
    return a
def det(a):
    a, n, d = [[Q(e) for e in row] for row in a], len(a), Q(1)
    for i in range(n):
        p = next((k for k in range(i, n) if a[k][i]), None)
        if p is None:
            return Q(0)
        if p != i:
            a[i], a[p], d = a[p], a[i], -d
        d *= a[i][i]
        for k in range(i + 1, n):
            f = a[k][i] / a[i][i]
            a[k] = [x - f * y for x, y in zip(a[k], a[i])]
    return d
def regular(r, n, **o):
    while not det(a := mat(r, n, **o)):
        pass
    return a
def mild(r, n):
    """A regular matrix whose inverse is well within machine numbers."""
    while abs(det(a := [[r.randint(-6, 6) for _ in range(n)] for _ in range(n)])) < 3:
        pass
    return a
def spd(r, n):
    b = regular(r, n, style='small')
    return [[sum(b[k][i] * b[k][j] for k in range(n)) + (i == j) for j in range(n)] for i in range(n)]
def times(a, b):
    return [[sum(x * y for x, y in zip(row, col)) for col in zip(*b)] for row in a]
def made(r, eig):
    """A matrix with these eigenvalues: P diag P^-1 with a P of determinant 1."""
    n = len(eig)
    low = [[1 if i == j else r.randint(-2, 2) if j < i else 0 for j in range(n)] for i in range(n)]
    inv = [[Q(i == j) for j in range(n)] for i in range(n)]
    for i in range(n):
        for k in range(i):
            inv[i] = [x - low[i][k] * y for x, y in zip(inv[i], inv[k])]
    return [[int(e) for e in row] for row in times(times(low, [[eig[i] if i == j else 0 for j in range(n)] for i in range(n)]), inv)]
def vec(r, n, k=6):
    return [r.randint(-k, k) for _ in range(n)]
def data(r, n=None):
    """Samples for a signal."""
    n = n or r.choice([1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 17])
    return r.choice([lambda: vec(r, n), lambda: [Q(e, 4) for e in vec(r, n, 30)], lambda: [3] * n, lambda: [int(i == 0) for i in range(n)], lambda: [r.choice([0, 0, 1, -1]) for _ in range(n)]])()

# All roots of a polynomial in PARI, each as often as it counts; `real` ones in the second. And the least value of p at some points.
ROOTS = ('allroots(p) = my(f = factor(p), o = List(), w); for(i = 1, #f~, if(poldegree(f[i,1]) > 0, w = polroots(f[i,1]); for(j = 1, #w, for(k = 1, f[i,2], listput(o, w[j]))))); Vec(o);')
LEAST = 'least(p, w) = vecmin(vector(#w, i, subst(p, x, w[i])));'
def gproots(p, **o):
    return gp(f'allroots({p})', setup=ROOTS, **o)
# Exact numbers of SymPy as numbers of mpmath.
NUMBERS = """num = lambda c: (lambda c: mp.mpc(str(re(c)), str(im(c))))(N(c, 70))
table = lambda m: mp.matrix([[num(c) for c in m.row(i)] for i in range(m.rows)])
"""

# ==== matrices, exact

@kind
def determinant(r):
    a = mat(r, r.choice([1, 2, 3, 3, 4, 5, 6]))
    yield Case(f'Det[{W(a)}]', [gp(f'matdet({G(a)})'), python(f'{FL(a)}.det()')], 'number', 'determinant', exact=True)

@kind
def determinant_words(r):
    a = mat(r, r.choice([2, 3, 4]), style=r.choice(['small', 'zeros', 'dependent']))
    w = r.choice([W(a), M(a), M(a).replace(', ', ' '), str(a)])
    yield Case(r.choice(['determinant of ', 'det of the matrix ', 'what is the determinant of ', 'det ']) + w, [gp(f'matdet({G(a)})'), python(f'{FL(a)}.det()')], 'number', 'determinant, words', page=True, exact=True)

@kind
def inverse(r):
    a = regular(r, r.choice([1, 2, 3, 3, 4, 5]))
    yield Case(f'Inverse[{W(a)}]', [gp(f'({G(a)})^-1'), python(f'{FL(a)}.inv()')], 'list', 'inverse', exact=True)

@kind
def inverse_words(r):
    a = regular(r, r.choice([2, 2, 3]), style='small')
    w = r.choice([W(a), M(a), M(a).replace(', ', ' '), str(a)])
    yield Case(r.choice(['inverse of ', 'inverse of the matrix ', 'invert ', 'what is the inverse of ']) + w, [gp(f'({G(a)})^-1'), python(f'{FL(a)}.inv()')], 'list', 'inverse, words', page=True, exact=True)

@kind
def inverse_singular(r):
    a = mat(r, r.choice([2, 3, 4]), style='dependent')
    if not det(a):
        yield Case(r.choice([f'Inverse[{W(a)}]', f'Inverse[{dec(a)}]']), constant('there is none'), 'text', 'inverse of a singular one (no answer)')

@kind
def rank(r):
    a = mat(r, r.randint(1, 5), r.randint(1, 5), style=r.choice(['dependent', 'zeros', 'small', 'fractions', 'big']))
    yield Case(f'MatrixRank[{W(a)}]', [gp(f'matrank({G(a)})'), python(f'{FL(a)}.rref()[1]')], 'number', 'rank', exact=True)

@kind
def rank_words(r):
    a = mat(r, r.randint(2, 3), r.randint(2, 4), style=r.choice(['dependent', 'zeros', 'small']))
    yield Case('rank of ' + r.choice([W(a), M(a), M(a).replace(', ', ' ')]), [gp(f'matrank({G(a)})'), python(f'{FL(a)}.rref()[1]')], 'number', 'rank, words', page=True, exact=True)

@kind
def rowreduce(r):
    a = mat(r, r.randint(1, 4), r.randint(1, 5), style=r.choice(['dependent', 'zeros', 'small', 'fractions', 'big']))
    yield Case(r.choice(['RowReduce[{}]', 'rref of {}']).format(W(a)), [python(f'{FL(a)}.rref()[0]'), sympy(f'{S(a)}.rref()[0]')], 'list', 'row reduced form', exact=True, page=True)

@kind
def nullspace(r):
    n = r.randint(2, 5)
    a = mat(r, r.randint(1, n - 1), n, style=r.choice(['dependent', 'zeros', 'small', 'fractions']))
    a[0][0] = a[0][0] or 1
    yield Case(r.choice(['NullSpace[{}]', 'null space of {}']).format(W(a)), [gp(f'Vec(matker({G(a)}))', post=lambda v: [[x for x in e[0]] if len(e) == 1 and isinstance(e[0], list) else [x[0] if isinstance(x, list) else x for x in e] for e in v]),
               sympy(f'[list(v) for v in {S(a)}.nullspace()]')], 'span', 'null space', page=True)

@kind
def power(r):
    a, n = regular(r, r.choice([1, 2, 3]), style=r.choice(['small', 'fractions', 'triangular'])), r.choice([-3, -2, -1, 0, 1, 2, 5, 20, 60])
    yield Case(f'MatrixPower[{W(a)}, {n}]', [gp(f'({G(a)})^({n})'), sympy(f'{S(a)}**({n})')], 'list', 'power', exact=True)

@kind
def product(r):
    a, k = mat(r, r.randint(1, 4), r.randint(1, 4)), r.randint(1, 4)
    b = mat(r, len(a[0]), k)
    yield Case(r.choice(['{}.{}', 'Dot[{}, {}]']).format(W(a), W(b)), [gp(f'({G(a)})*({G(b)})'), python(f'{FL(a)}*{FL(b)}')], 'list', 'product', exact=True)

@kind
def kronecker(r):
    a, b = mat(r, r.randint(1, 3), r.randint(1, 3), style='small'), mat(r, r.randint(1, 3), r.randint(1, 2), style='small')
    yield Case(f'KroneckerProduct[{W(a)}, {W(b)}]', [octave(f'kron({M(a)}, {M(b)})', matrix=True), python(f'np.kron(np.array({a}), np.array({b}))')], 'list', 'kronecker product')

@kind
def solve_exact(r):
    n = r.choice([1, 2, 3, 4, 5])
    a, b = regular(r, n), vec(r, n)
    yield Case(f'LinearSolve[{W(a)}, {W(b)}]', [gp(f'Vec(matsolve({G(a)}, {G(b)}~))', post=flat), python(f'{FL(a)}.solve({FL([[e] for e in b])})', post=flat)], 'list', 'linear system', exact=True)

def flat(v):
    return [e[0] if isinstance(e, list) and len(e) == 1 else e for e in (v[0] if len(v) == 1 and isinstance(v[0], list) and len(v[0]) > 1 else v)]

@kind
def solve_many(r):
    m, n = r.randint(1, 3), r.randint(2, 4)
    a = mat(r, m, n, style=r.choice(['small', 'dependent', 'zeros']))
    b = [row[0] for row in times(a, [[e] for e in vec(r, n)])]
    yield Case(f'LinearSolve[{W(a)}, {W(b)}]', lambda v, a=a, b=b: sympy(f'{S(a)}*Matrix({to(v, "sympy")}) == Matrix({S(b)})'), 'holds', 'linear system with many solutions')

@kind
def solve_none(r):
    a = mat(r, 3, style='dependent')
    b = vec(r, 3)
    if det(a) == 0:
        both = [row + [e] for row, e in zip(a, b)]
        if independent(both) > independent(a):
            yield Case(f'LinearSolve[{W(a)}, {W(b)}]', constant('there is none'), 'text', 'contradicting equations (no answer)')

def independent(a):
    a, k = [[Q(e) for e in row] for row in a], 0
    for c in range(len(a[0])):
        p = next((i for i in range(k, len(a)) if a[i][c]), None)
        if p is not None:
            a[k], a[p] = a[p], a[k]
            a = a[:k + 1] + [[x - row[c] / a[k][c] * y for x, y in zip(row, a[k])] for row in a[k + 1:]]
            k += 1
    return k

@kind
def solve_words(r):
    while not det(a := [[r.choice([1, 2, 3, -1, -2, 5]) for _ in range(2)] for _ in range(2)]):
        pass
    b = vec(r, 2, 9)
    line = lambda c, d: f'{c[0]}x {"+" if c[1] > 0 else "-"} {abs(c[1])}y = {d}'
    yield Case(f'solve {line(a[0], b[0])}, {line(a[1], b[1])}', [gp(f'Vec(matsolve({G(a)}, {G(b)}~))', post=lambda v: [flat(v)]), sympy(f'list({S(a)}.LUsolve(Matrix({S(b)})))', post=lambda v: [v])], 'set', 'two equations in words', page=True, exact=True)

@kind
def leastsquares(r):
    m, n = r.randint(2, 6), r.randint(1, 3)
    a, b = mat(r, m, n, style=r.choice(['small', 'zeros', 'dependent', 'fractions'])), vec(r, m)
    full = independent(a) == n
    yield Case(f'LeastSquares[{W(a)}, {W(b)}]', [sympy(f'list({S(a)}.pinv()*Matrix({S(b)}))'), python(f'np.linalg.lstsq({F(a)}, {F(b)}, rcond=1e-12)[0]')], 'list', 'least squares' if full else 'least squares, rank too small', abs=1e-12)

@kind
def pseudoinverse(r):
    a = mat(r, r.randint(1, 4), r.randint(1, 3), style=r.choice(['small', 'zeros', 'dependent', 'fractions']))
    yield Case(f'PseudoInverse[{W(a)}]', [sympy(f'{S(a)}.pinv()'), octave(f'pinv({M(a)}, 1e-10)', matrix=True)], 'list', 'pseudoinverse', abs=1e-11, exact=True)

@kind
def charpoly(r):
    n = r.randint(1, 5)
    a = mat(r, n, style=r.choice(['small', 'zeros', 'dependent', 'fractions', 'triangular']))
    s = '' if n % 2 == 0 else '-'  # the determinant of m - x I, as the language has it
    yield Case(f'CharacteristicPolynomial[{W(a)}, x]', [gp(f'{s}subst(charpoly({G(a)}), x, x)'), sympy(f'({S(a)} - x*eye({n})).det(method="berkowitz").expand()')], 'function', 'characteristic polynomial', points=[str(Q(k, 3)) for k in (-7, -3, -1, 0, 1, 2, 5, 11)])

@kind
def eigen_exact(r):
    a = r.choice([lambda: made(r, vec(r, r.randint(2, 4))), lambda: made(r, [2, 2, r.randint(-3, 3)]), lambda: mat(r, 2, style='small'), lambda: mat(r, 3, style=r.choice(['symmetric', 'small', 'zeros', 'triangular'])), lambda: mat(r, r.choice([4, 5]), style='small'), lambda: mat(r, 2, style='big')])()
    size = max(1, max(abs(e) for row in a for e in row))
    yield Case(f'Eigenvalues[{W(a)}]', [gproots(f'charpoly({G(a)})'),
               python(f'np.linalg.eigvals({F(a)})', digits=6)], 'set', 'eigenvalues', abs=float(size) * 1e-10 if size > 100 else 1e-6)

@kind
def eigen_words(r):
    a = r.choice([lambda: made(r, vec(r, r.randint(2, 3))), lambda: mat(r, 2, style='small'), lambda: mat(r, 3, style='symmetric')])()
    yield Case('eigenvalues of ' + r.choice([W(a), M(a), M(a).replace(', ', ' ')]), [sympy(f'mp.polyroots([mp.mpf(int(c)) for c in {S(a)}.charpoly().all_coeffs()], maxsteps=2000, extraprec=2000)', digits=15), python(f'np.linalg.eigvals({F(a)})', digits=6)], 'set', 'eigenvalues, words', page=True, abs=1e-6, multiplicity=False)

@kind
def eigen_certain(r):
    """Many digits asked for."""
    a = mat(r, r.choice([2, 3, 4]), style='symmetric')
    yield Case(f'N[Eigenvalues[{W(a)}], 25]', gproots(f'charpoly({G(a)})', post=lambda v: [Num(e.re, 0, 0, 0, True) for e in v]), 'set', 'eigenvalues, 25 digits', rel=1e-24, abs=1e-24)

@kind
def eigenvectors(r):
    a = r.choice([lambda: made(r, vec(r, r.randint(2, 3))), lambda: made(r, [2, 2, r.randint(-3, 3)]), lambda: mat(r, 2, style='small'), lambda: mat(r, 3, style='triangular')])()
    n = len(a)
    yield Case(f'Eigensystem[{W(a)}]', lambda v, a=a, n=n: sympy(f"""
{NUMBERS}
m, v = table({S(a)}), table({to(v[1], 'sympy')})
w = [num(c) for c in {to(v[0], 'sympy')}]
rows = [v[i, :].T for i in range(v.rows)]
kept = [i for i, e in enumerate(rows) if mp.mnorm(e) > 0]
solved = all(mp.mnorm(m*rows[i] - w[i]*rows[i]) < mp.mpf(10)**-9*(1 + mp.mnorm(m))*mp.mnorm(rows[i]) for i in kept)
sizes = mp.svd_c(mp.matrix([[v[i, j]/mp.mnorm(rows[i]) for j in range(v.cols)] for i in kept]), compute_uv=False)
count = sum({n} - (Matrix({S(a)}) - r*eye({n})).rank() for r in roots(Matrix({S(a)}).charpoly().as_expr()))
bool(len(w) == v.rows == {n} and solved and min(sizes) > mp.mpf(10)**-12 and len(kept) == count)"""), 'holds', 'eigensystem', timeout=40)

@kind
def singular_exact(r):
    a = mat(r, r.randint(1, 3), r.randint(1, 3), style=r.choice(['small', 'zeros', 'dependent', 'symmetric']))
    if any(any(row) for row in a):
        keep = lambda v: [e for e in v if e.re > Q(1, 10 ** 7)]
        ask, page = r.choice([(f'SingularValueList[{W(a)}]', False), (f'SingularValueList[N[{W(a)}]]', False)])
        yield Case(ask, [python(f'np.linalg.svd({F(a)}, compute_uv=False)', post=keep), octave(f'svd({M(a)})\'', post=lambda v: keep(v if isinstance(v, list) else [v]))], 'list', 'singular values', abs=1e-12, page=page)

@kind
def condition(r):
    a = mild(r, r.choice([2, 2, 3]))
    yield Case(f'condition number of {W(a)}', [python(f'np.linalg.cond({F(a)})'), octave(f'cond({M(a)})')], 'number', 'condition number, words', page=True)

@kind
def cholesky(r):
    a = spd(r, r.choice([1, 2, 3, 4]))
    yield Case(r.choice([f'CholeskyDecomposition[{W(a)}]', f'CholeskyDecomposition[{dec(a)}]']), [octave(f'chol({M(a)})', matrix=True), python(f'scipy.linalg.cholesky({F(a)})')], 'list', 'cholesky', abs=1e-12)

@kind
def cholesky_none(r):
    a = mat(r, 3, style='symmetric')
    lead = [det([row[:k] for row in a[:k]]) for k in (1, 2, 3)]
    if min(lead) <= 0:
        yield Case(f'CholeskyDecomposition[{W(a)}]', constant('there is none'), 'text', 'cholesky of a matrix that is not positive definite (no answer)')
    yield Case(f'PositiveDefiniteMatrixQ[{W(a)}]', [constant(min(lead) > 0), python(f'bool(np.linalg.eigvalsh({F(a)}).min() > 1e-9)')], 'bool', 'positive definite')
    yield Case(f'is {W(a)} positive definite', constant('Yes' if min(lead) > 0 else 'No'), 'text', 'positive definite, words', page=True, prepare=lambda v: str(v)[:3].strip(' ,'))

@kind
def jordan(r):
    a = r.choice([lambda: made(r, vec(r, 3, 3)), lambda: mat(r, r.choice([2, 3, 4]), style='triangular'), lambda: times(times([[1, 0, 0], [2, 1, 0], [-1, 1, 1]], [[2, 1, 0], [0, 2, r.randint(0, 1)], [0, 0, r.choice([2, 3])]]), [[1, 0, 0], [-2, 1, 0], [3, -1, 1]])])()
    yield Case(f'JordanDecomposition[{W(a)}]', lambda v: sympy(f"""
m = {S(a)}
s, j = Matrix({to(v[0], 'sympy')}), Matrix({to(v[1], 'sympy')})
k = m.jordan_form()[1]
blocks = lambda q: sorted([(str(simplify(q[i, i])), int(i + 1 < q.rows and q[i, i + 1] == 1)) for i in range(q.rows)])
form = all(simplify(j[a, b]) == (j[a, b] if a == b else 0) or b == a + 1 and j[a, b] == 1 and j[a, a] == j[b, b] for a in range(j.rows) for b in range(j.cols))
bool(simplify(s*j - m*s) == zeros(*m.shape) and simplify(s.det()) != 0 and form and blocks(j) == blocks(k))"""), 'holds', 'jordan form', timeout=40)

@kind
def smith(r):
    a = mat(r, r.randint(1, 4), r.randint(1, 4), style=r.choice(['small', 'zeros', 'dependent']))
    yield Case(f'SmithDecomposition[{W(a)}]', lambda v, a=a: python(f"""
u, d, v = [flint.fmpz_mat([[int(c) for c in row] for row in e]) for e in {P(whole(v))}]
a = flint.fmpz_mat({a})
bool(u*a*v == d and abs(int(u.det())) == 1 and abs(int(v.det())) == 1 and d == a.snf())"""), 'holds', 'smith form')

@kind
def hermite(r):
    a = mat(r, r.randint(1, 4), r.randint(1, 4), style=r.choice(['small', 'zeros', 'dependent']))
    yield Case(f'HermiteDecomposition[{W(a)}]', lambda v, a=a: python(f"""
u, h = [flint.fmpz_mat([[int(c) for c in row] for row in e]) for e in {P(whole(v))}]
a = flint.fmpz_mat({a})
bool(u*a == h and abs(int(u.det())) == 1 and h == a.hnf())"""), 'holds', 'hermite form')

@kind
def modular(r):
    p, n = r.choice([2, 3, 5, 7, 11, 26, 12, 101]), r.choice([2, 3])
    a = mat(r, n, style='small')
    yield Case(f'Det[{W(a)}, Modulus -> {p}]', [gp(f'lift(matdet({G(a)})*Mod(1,{p}))'), python(f'int({FL(a)}.det().p) % {p}')], 'number', 'determinant modulo n', exact=True)
    if math.gcd(int(det(a)), p) == 1:
        yield Case(f'Inverse[{W(a)}, Modulus -> {p}]', [gp(f'lift((({G(a)})*Mod(1,{p}))^-1)'), sympy(f'{S(a)}.inv_mod({p})')], 'list', 'inverse modulo n', exact=True)
    else:
        yield Case(f'Inverse[{W(a)}, Modulus -> {p}]', constant('there is none'), 'text', 'inverse modulo n where there is none (no answer)')

@kind
def traces(r):
    n = r.randint(1, 5)
    a = mat(r, n)
    yield Case(r.choice([f'Tr[{W(a)}]', f'trace of {W(a)}']), [gp(f'trace({G(a)})'), constant(sum(a[i][i] for i in range(n)))], 'number', 'trace', page=True, exact=True)

@kind
def norms(r):
    a = mat(r, r.randint(2, 4), r.randint(2, 4), style=r.choice(['small', 'zeros', 'fractions']))
    for w, o, p in [('1', '1', '1'), ('Infinity', 'Inf', 'np.inf'), ('"Frobenius"', "'fro'", "'fro'")]:
        yield Case(f'Norm[{W(a)}, {w}]', [octave(f'norm({M(a)}, {o})'), python(f'np.linalg.norm({F(a)}, {p})')], 'number', 'norms of a matrix')
    yield Case(f'Norm[{dec(a)}]', [octave(f'norm({M(a)})'), python(f'np.linalg.norm({F(a)}, 2)')], 'number', 'norms of a matrix', abs=1e-13)
    v, p = vec(r, r.randint(1, 5)), r.choice([1, 2, 3, 4])
    yield Case(f'Norm[{W(v)}, {p}]', [octave(f'norm({M([v])}, {p})'), sympy(f'sum(abs(mp.mpf(c))**{p} for c in {v})**(mp.mpf(1)/{p})')], 'number', 'norms of a vector')

@kind
def orthogonalize(r):
    n = r.randint(2, 4)
    a = regular(r, n, style='small')[:r.randint(1, n)]
    a = [row for row in a]
    yield Case(f'Orthogonalize[{W(a)}]', [python(f'(lambda q, t: (q*np.sign(np.diag(t))).T)(*np.linalg.qr({F(a)}.T))'), sympy(f'[list(v) for v in GramSchmidt([Matrix(e) for e in {a}], True)]')], 'list', 'orthogonalize', abs=1e-12)

@kind
def special(r):
    n = r.randint(1, 8)
    yield Case(f'Det[HilbertMatrix[{n}]]', gp(f'matdet(mathilbert({n}))'), 'number', 'hilbert', exact=True)
    yield Case(f'Inverse[HilbertMatrix[{n}]]', [gp(f'mathilbert({n})^-1'), octave(f'invhilb({n})', matrix=True)], 'list', 'hilbert', exact=True)
    v = vec(r, r.randint(1, 5))
    yield Case(f'ToeplitzMatrix[{W(v)}]', [octave(f'toeplitz({M([v])})', matrix=True), python(f'scipy.linalg.toeplitz({v})')], 'list', 'toeplitz and hankel')
    yield Case(f'HankelMatrix[{W(v)}]', [octave(f'hankel({M([v])})', matrix=True), python(f'scipy.linalg.hankel({v})')], 'list', 'toeplitz and hankel')

# ==== matrices, machine numbers

@kind
def inverse_machine(r):
    a = mild(r, r.choice([2, 3, 4, 6]))
    k = r.choice([1, 1e-9, 1e12, 0.1])
    b = [[e * k for e in row] for row in a]
    yield Case(f'Inverse[{dec(b)}]', [python(f'np.linalg.inv({F(b)})'), octave(f'inv({M(b)})', matrix=True)], 'list', 'inverse, machine', abs=1e-12 / k)

@kind
def det_digits(r):
    a, d = mat(r, r.choice([2, 3, 4])), r.choice([20, 30, 50])
    yield Case(f'N[Det[{W(a)}], {d}]', gp(f'matdet({G(a)})*1.', digits=60), 'digits', 'determinant, digits', digits=d)
    yield Case(f'Det[N[{W(a)}, {d}]]', gp(f'matdet({G(a)})*1.', digits=60), 'digits', 'determinant of decimals')

@kind
def solve_digits(r):
    n = r.choice([2, 3, 6, 10])
    a = r.choice([f'HilbertMatrix[{n}]', None])
    g, b = f'mathilbert({n})', vec(r, n)
    if a is None:
        m = regular(r, n, style='small')
        a, g = W(m), G(m)
    yield Case(f'LinearSolve[N[{a}, 40], {W(b)}]', gp(f'Vec(matsolve({g}, {G(b)}~))*1.', post=flat), 'list', 'linear system, 40 digits', rel=1e-20, abs=1e-18)

@kind
def eigen_machine(r):
    a = r.choice([lambda: mat(r, r.choice([2, 3, 4, 6, 8]), style='small'), lambda: mat(r, r.choice([3, 5]), style='symmetric'), lambda: [[0, 1, 0], [0, 0, 1], [1, 0, 0]], lambda: made(r, [1, 2, 2, 5])])()
    yield Case(f'Eigenvalues[{dec(a)}]', [python(f'np.linalg.eigvals({F(a)})', digits=7), gproots(f'charpoly({G(a)})', digits=14)], 'set', 'eigenvalues, machine', abs=1e-6)

@kind
def svd_machine(r):
    m, n = r.randint(1, 5), r.randint(1, 5)
    a = mat(r, m, n, style=r.choice(['small', 'zeros', 'dependent', 'fractions']))
    yield Case(f'SingularValueDecomposition[N[{W(a)}]]', lambda v, a=a: python(f"""
u, s, v = [np.array(e, float) for e in {to(v, 'python')}]
a = {F(a)}
w = np.linalg.svd(a, compute_uv=False)
bool(np.allclose(u@s@v.T, a, atol=1e-10) and np.allclose(u.T@u, np.eye(u.shape[1]), atol=1e-10) and np.allclose(v.T@v, np.eye(v.shape[1]), atol=1e-10) and np.allclose(np.diag(s)[:len(w)], w, atol=1e-7) and np.allclose(s, np.diag(np.diag(s)) if s.shape[0] == s.shape[1] else s, atol=1e-12) and s.shape == a.shape)"""), 'holds', 'singular value decomposition')

@kind
def qr(r):
    n = r.randint(1, 4)
    a = mat(r, r.randint(n, 5), n, style=r.choice(['small', 'small', 'dependent']))
    yield Case(r.choice(['QRDecomposition[{}]', 'QRDecomposition[N[{}]]']).format(W(a)), lambda v, a=a: sympy(f"""
{NUMBERS}
q, t, a = table({to(v[0], 'sympy')}), table({to(v[1], 'sympy')}), table({S(a)})
bool(mp.mnorm(q.T*t - a) < 1e-10 and mp.mnorm(q*q.T - mp.eye(q.rows)) < 1e-10 and all(abs(t[i, j]) < 1e-10 for i in range(t.rows) for j in range(t.cols) if j < i))"""), 'holds', 'QR')

@kind
def lu(r):
    a = regular(r, r.choice([2, 3, 4]), style=r.choice(['small', 'zeros', 'fractions']))
    yield Case(r.choice(['LUDecomposition[{}]', 'LUDecomposition[N[{}]]']).format(W(a)), lambda v, a=a: python(f"""
lu, p, c = {to(v, 'python')}
lu, a = np.array(lu, float), {F(a)}
bool(np.allclose((np.tril(lu, -1) + np.eye(len(a)))@np.triu(lu), a[[int(i) - 1 for i in p]], atol=1e-10))"""), 'holds', 'LU')

@kind
def factor_words(r):
    a = regular(r, r.choice([2, 3]), style='small')
    yield Case(f'adjugate of {W(a)}', sympy(f'{S(a)}.adjugate()'), 'list', 'adjugate, words', page=True, exact=True)
    yield Case(f'pseudoinverse of {W(a)}', python(f'{FL(a)}.inv()'), 'list', 'pseudoinverse, words', page=True)
    yield Case(f'singular values of {W(a)}', python(f'"%.5g" % np.linalg.svd({F(a)}, compute_uv=False)[0]'), 'text', 'largest singular value, words', page=True, prepare=lambda v: '%.5g' % float(v.re if isinstance(v, Num) else v.split('≈')[1]))
    n = r.choice([2, 3, 5])
    yield Case(f'{W(a)}^{n}', [gp(f'({G(a)})^{n}'), sympy(f'{S(a)}**{n}')], 'list', 'power, words', page=True, exact=True)
    yield Case(f'characteristic polynomial of {W(a)}', gp(f'subst(charpoly({G(a)}), x, x)'), 'function', 'characteristic polynomial, words', page=True, prepare=lambda v: subs(v, {'lambda': 'x'}))

@kind
def expm(r):
    a = r.choice([lambda: mat(r, r.choice([2, 3]), style='small'), lambda: [[0, r.randint(-3, 3)], [0, 0]], lambda: [[0, -2], [2, 0]], lambda: [[r.randint(-40, -10), 3], [1, r.randint(-5, 2)]], lambda: mat(r, 3, style='triangular'), lambda: [[Q(e, 50) for e in vec(r, 2)] for _ in range(2)]])()
    judges = [sympy(f'mp.expm(mp.matrix({P([[float(e) for e in row] for row in a])}), method="taylor")', digits=14), python(f'scipy.linalg.expm({F(a)})', digits=8)]
    yield Case(f'MatrixExp[{dec(a)}]', judges, 'list', 'matrix exponential, machine', rel=1e-9, abs=1e-9)
    if len(a) == 2:
        yield Case(f'MatrixExp[{W(a)}]', judges, 'list', 'matrix exponential, exact', abs=1e-11)

@kind
def logm(r):
    a = spd(r, r.choice([1, 2, 3]))
    yield Case(f'MatrixLog[{dec(a)}]', [python(f'scipy.linalg.logm({F(a)})'), octave(f'logm({M(a)})', matrix=True)], 'list', 'matrix logarithm', abs=1e-9)
    yield Case(f'MatrixFunction[Sqrt, {dec(a)}]', [python(f'scipy.linalg.sqrtm({F(a)})'), octave(f'sqrtm({M(a)})', matrix=True)], 'list', 'matrix root', abs=1e-9)

# ==== curves through points

def points(r, n, whole=True):
    xs = sorted(r.sample(range(-4, 12), n))
    return [[x, r.randint(-9, 20) if whole else Q(r.randint(-90, 200), 10)] for x in xs]
def pairs(p):
    return ', '.join(f'({x}, {y})' for x, y in p)
def cols(p):
    return [x for x, _ in p], [y for _, y in p]

@kind
def interpolating(r):
    p = points(r, r.randint(1, 6))
    x, y = cols(p)
    yield Case(f'InterpolatingPolynomial[{W(p)}, x]', [gp(f'polinterpolate({G(x)}, {G(y)})'), sympy(f'interpolate({p}, x)')], 'function', 'polynomial through points', exact=True)

@kind
def interpolation(r):
    p = points(r, r.randint(2, 6))
    at = Q(r.randint(int(p[0][0]) * 4, int(p[-1][0]) * 4), 4)
    x, y = cols(p)
    yield Case(f'Interpolation[{W(p)}, InterpolationOrder -> 1][{at}]', [python(f'np.interp({float(at)}, {x}, {y})'), octave(f'interp1({M([x])}, {M([y])}, {at})')], 'number', 'interpolation by lines', abs=1e-12)
    yield Case(r.choice([f'interpolate between {pairs(p)} at x = {at}', f'InterpolateAt[{W(p)}, {at}]']), [python(f'np.interp({float(at)}, {x}, {y})'), octave(f'interp1({M([x])}, {M([y])}, {at})')], 'number', 'interpolation by lines, words', page=True, abs=1e-12)
    if len(p) == 4:
        yield Case(f'Interpolation[{W(p)}][{at}]', gp(f'subst(polinterpolate({G(x)}, {G(y)}), x, {at})'), 'number', 'interpolation by a cubic', abs=1e-12)

@kind
def spline(r):
    p = points(r, r.randint(3, 7))
    at = Q(r.randint(p[0][0] * 4, p[-1][0] * 4), 4)
    x, y = cols(p)
    yield Case(r.choice([f'SplineAt[{W(p)}, {at}]', f'spline through {pairs(p)} at {float(at)}']), [python(f'float(scipy.interpolate.CubicSpline({x}, {y}, bc_type="natural")({float(at)}))'), R(f'splinefun(c({str(x)[1:-1]}), c({str(y)[1:-1]}), method="natural")({float(at)})')], 'number', 'natural spline', page=True, abs=1e-11)

@kind
def fit_line(r):
    p = points(r, r.randint(3, 8), r.random() < .6)
    x, y = cols(p)
    v = f'c({", ".join(str(float(e)) for e in x)})', f'c({", ".join(str(float(e)) for e in y)})'
    for w, d, name in [('line', 1, 'a line'), ('parabola', 2, 'a parabola')][:2 if len(p) > 3 else 1]:
        here = [str(Q(k, 2)) for k in (-3, 0, 1, 4, 9)]
        yield Case(f'Normal[CurveFit[{W(p)}, "{w}"]]', [python(f'np.polyval(np.polyfit({F(x)}, {F(y)}, {d}), {[float(Q(h)) for h in here]})', digits=9), sympy(f'(lambda A: [sum(c*Rational(h)**i for i, c in enumerate((A.T*A).inv()*A.T*Matrix({S(y)}))) for h in {here}])(Matrix([[Rational(e)**i for i in range({d + 1})] for e in {x}]))')], 'function', f'fit of {name}', points=here, abs=1e-10)
    if len(set(y)) > 1:
        yield Case(f'RSquared[{W(p)}, "line"]', [R(f'cor({v[0]}, {v[1]})^2'), python(f'np.corrcoef({F(x)}, {F(y)})[0,1]**2')], 'number', 'r squared', abs=1e-12)
        yield Case(f'SlopeInterval[{W(p)}]', [R(f'x <- {v[0]}; y <- {v[1]}\nconfint(lm(y ~ x))[2,]', digits=7), python(f'(lambda f, t: [f.slope - t*f.stderr, f.slope + t*f.stderr])(scipy.stats.linregress({F(x)}, {F(y)}), scipy.stats.t.ppf(.975, {len(p) - 2}))', digits=8)], 'list', 'interval of a slope', rel=1e-8, abs=1e-9)
    yield Case(f'Fit[{W(p)}, {{1, x}}, x]', [python(f'np.polyval(np.polyfit({F(x)}, {F(y)}, 1), [0, 1, 7])', digits=9), R(f'x <- {v[0]}; y <- {v[1]}\nas.numeric(coef(lm(y ~ x)) %*% rbind(1, c(0, 1, 7)))', digits=9)], 'function', 'Fit', points=['0', '1', '7'], abs=1e-10)
    yield Case(f'line of best fit {pairs(p)}', [python(f'np.polyfit({F(x)}, {F(y)}, 1)', digits=8), R(f'x <- {v[0]}; y <- {v[1]}\nas.numeric(rev(coef(lm(y ~ x))))', digits=8)], 'list', 'line of best fit, words', page=True, prepare=lambda v: [key('a')(key('Estimate')(v)), key('b')(key('Estimate')(v))], abs=1e-10)

@kind
def fit_curve(r):
    b, a = r.choice([.3, .7, -.4, 1.1]), r.choice([.5, 2, 40])
    p = [[k, round(a * math.exp(b * k) * r.uniform(.9, 1.1), 3)] for k in range(1, r.randint(5, 8))]
    x, y = cols(p)
    yield Case(f'FindFit[{dec(p)}, a Exp[b x], {{a, b}}, x]', python(f'scipy.optimize.least_squares(lambda c: c[0]*np.exp(c[1]*{F(x)}) - {F(y)}, [{a}, {b}], xtol=1e-15, ftol=1e-15, gtol=1e-15).x', digits=7), 'list', 'fit of an exponential', prepare=lambda v: [e.args[1] for e in v], rel=1e-7)
    for w, f, s in [('exponential', 'c[0]*np.exp(c[1]*x)', f'[{a}, {b}]'), ('power', 'c[0]*x**c[1]', f'[{y[0]}, {1 if b > 0 else -1}]')]:
        yield Case(f'CurveFit[{dec(p)}, "{w}"]', python(f'x = {F(x)}\ny = {F(y)}\nscipy.optimize.least_squares(lambda c: {f} - y, {s}, xtol=1e-15, ftol=1e-15, gtol=1e-15, x_scale="jac", max_nfev=5000).x', digits=6), 'list', f'fit of a curve', prepare=lambda v: [key('a')(key('Estimate')(v)), key('b')(key('Estimate')(v))], rel=1e-6, page=True)

@kind
def predict(r):
    p = points(r, r.randint(3, 6))
    x, y = cols(p)
    at = r.randint(-5, 20)
    yield Case(f'predict y at x = {at} from {pairs(p)}', [python(f'np.polyval(np.polyfit({F(x)}, {F(y)}, 1), {at})', digits=8), R(f'x <- c({str(x)[1:-1]}); y <- c({str(y)[1:-1]})\nas.numeric(predict(lm(y ~ x), data.frame(x = {at})))', digits=8)], 'number', 'prediction, words', page=True, rel=1e-4, abs=1e-4, prepare=lambda v: first_number(v))

def first_number(v):
    """The value of Around, of Findings with a predicted value, or the number itself."""
    if isinstance(v, Num):
        return v
    if isinstance(v, Call) and v.head == 'Around':
        return v.args[0]
    if isinstance(v, Call) and v.head == 'Findings':
        return first_number(key('y')(v.args[1]))
    raise Unreadable('no number')

# ==== best choices

def plan(r, whole=False):
    """A linear program with conditions <= or >= over x, y (and z)."""
    n = r.choice([2, 2, 3])
    names = 'xyz'[:n]
    c = [r.randint(1, 9) for _ in names]
    top = r.random() < .5
    rows = [([r.randint(0 if top else 1, 7) for _ in names], r.randint(3, 40)) for _ in range(r.randint(1, 4))]
    rows = [(a, b) for a, b in rows if any(a)]
    if top:
        rows.append(([1] * n, r.randint(5, 20)))
    return names, c, rows, top

def line(c, names):
    return ' + '.join(f'{k}*{v}' for k, v in zip(c, names) if k) or '0'

def plan_judges(names, c, rows, top, whole, free=False):
    low = '' if free else ', >= 0'
    sign = '<=' if top else '>='
    g = ''.join(f'var {v}{", integer" if whole else ""}{low};\n' for v in names) + f'{"maximize" if top else "minimize"} f: {line(c, names)};\n' + ''.join(f's.t. c{i}: {line(a, names)} {sign} {b};\n' for i, (a, b) in enumerate(rows)) + 'end;'
    s = ''.join(f'(declare-const {v} {"Int" if whole else "Real"}) ' for v in names) + ('' if free else ''.join(f'(assert (>= {v} 0)) ' for v in names))
    lisp = lambda a: '(+ 0 ' + ' '.join(f'(* {k} {v})' for k, v in zip(a, names)) + ')'
    s += ' '.join(f'(assert ({sign} {lisp(a)} {b}))' for a, b in rows) + f' ({"maximize" if top else "minimize"} {lisp(c)}) (check-sat) (get-value ({lisp(c)}))'
    return [glpsol(g), z3(s, post=lambda v: v[1][0])]

@kind
def linear(r):
    names, c, rows, top = plan(r)
    sign = '<=' if top else '>='
    conds = [f'{line(a, names)} {sign} {b}' for a, b in rows] + [f'{v} >= 0' for v in names]
    yield Case(f'{"Maximize" if top else "Minimize"}[{{{line(c, names)}, {", ".join(conds)}}}, {{{", ".join(names)}}}]', plan_judges(names, c, rows, top, False), 'number', 'linear program', prepare=lambda v: v[0], exact=True)
    yield Case(f'{"maximise" if top else "minimise"} {line(c, names).replace("*", "")} with {", ".join(conds).replace("*", "")}', plan_judges(names, c, rows, top, False), 'number', 'linear program, words', prepare=key('maximum' if top else 'minimum'), page=True, exact=True)

@kind
def integer(r):
    names, c, rows, top = plan(r)
    sign = '<=' if top else '>='
    conds = [f'{line(a, names)} {sign} {b}' for a, b in rows] + [f'{v} >= 0' for v in names]
    said = f'{"maximise" if top else "minimise"} {line(c, names).replace("*", "")} with {", ".join(conds).replace("*", "")}, {" and ".join([", ".join(names[:-1]), names[-1]])} whole numbers'
    yield Case(said, plan_judges(names, c, rows, top, True), 'number', 'integer program, words', prepare=key('maximum' if top else 'minimum'), page=True, exact=True)
    f = 'LargestUnder' if top else 'SmallestUnder'
    yield Case(f'{f}[{line(c, names)}, {{{", ".join(conds + [f"Element[{v}, Integers]" for v in names])}}}]', plan_judges(names, c, rows, top, True), 'number', 'integer program', prepare=key('maximum' if top else 'minimum'), exact=True)

@kind
def linear_min_list(r):
    n = r.choice([2, 3])
    a = [[r.randint(1, 6) for _ in range(n)] for _ in range(r.choice([1, 2, 3]))]
    b, c = [r.randint(1, 20) for _ in a], [r.randint(1, 9) for _ in range(n)]
    yield Case(f'LinearProgramming[{W(c)}, {W(a)}, {W(b)}]', lambda v: python(f"""
v = {to(v, 'python')}
best = scipy.optimize.linprog({c}, A_ub=-{F(a)}, b_ub=-{F(b)}).fun
bool(abs(sum(float(x)*y for x, y in zip(v, {c})) - best) < 1e-9 and all(float(x) >= -1e-12 for x in v) and all(sum(float(x)*y for x, y in zip(v, row)) >= k - 1e-9 for row, k in zip({a}, {b})))"""), 'holds', 'LinearProgramming')

@kind
def possible(r):
    rows = [([r.randint(-3, 3), r.randint(-3, 3)], r.choice(['<=', '>=', '<=', '>=', '==']), r.randint(-6, 6)) for _ in range(r.randint(2, 5))]
    rows = [e for e in rows if any(e[0])]
    conds = ', '.join(f'{a[0]}*x + {a[1]}*y {s} {b}' for a, s, b in rows)
    smt = '(declare-const x Real) (declare-const y Real) ' + ' '.join(f'(assert ({s.replace("==", "=")} (+ (* {a[0]} x) (* {a[1]} y)) {b}))' for a, s, b in rows) + ' (check-sat)'
    lp = python(f'scipy.optimize.linprog([0, 0], A_ub=np.array({[[k if s != ">=" else -k for k in a] for a, s, b in rows if s != "=="] or [[0, 0]]}), b_ub={[b if s != ">=" else -b for a, s, b in rows if s != "=="] or [0]}, A_eq={[a for a, s, b in rows if s == "=="] or None}, b_eq={[b for a, s, b in rows if s == "=="] or None}, bounds=(None, None)).status == 0')
    yield Case(f'ConditionsTogether[{{{conds}}}]', [z3(smt), lp], 'bool', 'can conditions hold together', prepare=lambda v: {'yes': True, 'no': False}[key('possible')(v)])
    yield Case(f'Reduce[{conds.replace(", ", " && ")}, {{x, y}}]', [z3(smt), lp], 'bool', 'can conditions hold together, Reduce', prepare=lambda v: v is not False and v != Sym('False'))

@kind
def no_best(r):
    k = r.randint(1, 9)
    ask = r.choice([f'maximise x + y with x - y <= {k}, x >= 0, y >= 0', f'minimise x with x <= {k}', f'maximise x + y with x >= {k}, y <= 2', f'minimise {k}x + y with x + y <= 2, x >= 3, y >= 0'])
    yield Case(ask, constant('there is none'), 'number', 'best value that is not there (no answer)', page=True, prepare=lambda v: first_best(v))

def first_best(v):
    for n in ('maximum', 'minimum'):
        try:
            return key(n)(v)
        except Unreadable:
            pass
    return v

@kind
def knapsack(r):
    n = r.randint(1, 9)
    w, v, c = [r.randint(1, 15) for _ in range(n)], [r.randint(1, 30) for _ in range(n)], r.randint(1, 40)
    best = max(sum(v[i] for i in range(n) if k >> i & 1) for k in range(2 ** n) if sum(w[i] for i in range(n) if k >> i & 1) <= c)
    model = ''.join(f'var x{i}, binary;\n' for i in range(n)) + 'maximize f: ' + ' + '.join(f'{v[i]}*x{i}' for i in range(n)) + ';\ns.t. c: ' + ' + '.join(f'{w[i]}*x{i}' for i in range(n)) + f' <= {c};\nend;'
    for page, ask in [(False, f'KnapsackByLists[{W(w)}, {W(v)}, {c}]'), (True, f'knapsack with weights {str(w)[1:-1]} and values {str(v)[1:-1]}, capacity {c}')]:
        yield Case(ask, [constant(best), glpsol(model)], 'number', 'knapsack' + ', words' * page, prepare=key('value'), page=page)

@kind
def assign(r):
    n = r.randint(2, 6)
    c = [[r.randint(0, 20) for _ in range(n)] for _ in range(n)]
    last = lambda v: v[-1].args[1]
    for most in (False, True):
        yield Case(f'AssignJobs[{W(c)}{", True" * most}]', python(f'(lambda c: int(c[scipy.optimize.linear_sum_assignment(c, maximize={most})].sum()))(np.array({c}))'), 'number', 'who does which job', prepare=last)

@kind
def bins(r):
    size = [r.randint(1, 10) for _ in range(r.randint(1, 8))]
    n = len(size)
    model = f'var y{{1..{n}}}, binary;\nvar x{{1..{n}, 1..{n}}}, binary;\nminimize f: sum{{j in 1..{n}}} y[j];\n' + ''.join(f's.t. a{i}: sum{{j in 1..{n}}} x[{i},j] = 1;\n' for i in range(1, n + 1)) + f's.t. b{{j in 1..{n}}}: ' + ' + '.join(f'{s}*x[{i},j]' for i, s in enumerate(size, 1)) + ' <= 10*y[j];\nend;'
    yield Case(f'BinsFor[{W(size)}, 10]', glpsol(model, timeout=30), 'number', 'boxes of one size', prepare=key('boxes'))
    groups = r.choice([2, 2, 3])
    def spread(i, sums):
        return max(sums) - min(sums) if i == n else min(spread(i + 1, sums[:k] + [sums[k] + size[i]] + sums[k + 1:]) for k in range(groups))
    if n >= groups and groups ** n < 7000:
        yield Case(f'FairShares[{W(size)}, {groups}]', constant(spread(0, [0] * groups)), 'number', 'fair groups', prepare=key('difference'))

@kind
def smallest(r):
    a, b, c = r.randint(-6, 6), r.randint(-9, 9), r.randint(-5, 5)
    p = f'x^4 + {a}*x^3 + {b}*x^2 + {c}*x'
    low = gp(f'least({p}, polrootsreal(({p})\'))', setup=LEAST)
    yield Case(f'Minimize[{p}, x]', low, 'number', 'smallest value of a polynomial', prepare=lambda v: v[0], exact=True)
    yield Case(f'NMinimize[{p}, x]', low, 'number', 'smallest value of a polynomial, numbers', prepare=lambda v: v[0], rel=1e-7, abs=1e-7)
    lo, hi = sorted(r.sample(range(-4, 5), 2))
    ends = gp(f'least({p}, concat([{lo}, {hi}], select(t -> t > {lo} && t < {hi}, Vec(polrootsreal(({p})\')))))', setup=LEAST)
    yield Case(f'Minimize[{{{p}, {lo} <= x <= {hi}}}, x]', ends, 'number', 'smallest value between ends', prepare=lambda v: v[0], exact=True)
    yield Case(f'minimum of {p.replace("*", "").replace("+ -", "- ")} on [{lo}, {hi}]', ends, 'number', 'smallest value between ends, words', page=True)

@kind
def nonlinear(r):
    a, b, k = r.randint(1, 4), r.randint(1, 5), r.randint(1, 6)
    f, cond, py, con = r.choice([
        (f'{a}*x^2 + {b}*y^2', f'x + y == {k}', f'{a}*x*x + {b}*y*y', f'x + y - {k}'),
        (f'Exp[x] + {a}*y^2', f'x + {b}*y == {k}', f'mp.exp(x) + {a}*y*y', f'x + {b}*y - {k}'),
        (f'x^4 + {a}*y^2 + x', f'x - y == {k}', f'x**4 + {a}*y*y + x', f'x - y - {k}')])
    yield Case(f'NMinimize[{{{f}, {cond}}}, {{x, y}}]', sympy(f"""
g = lambda x: (lambda y: {py})(mp.mpf({'(%d - x)/%d' % (k, b) if 'Exp' in f else f'{k} - x' if '+ y' in cond else f'x - {k}'}))
g(mp.findroot(lambda x: mp.diff(g, x), 0.3))""", digits=12), 'number', 'smallest value under a condition', prepare=lambda v: v[0], rel=1e-6, abs=1e-6)

@kind
def local_least(r):
    f, g = r.choice([(f'x^2 + {r.randint(1, 9)}*Sin[x]', None), (f'Exp[x] - {r.randint(2, 9)}*x', None), (f'x*Log[x] - {r.randint(1, 3)}*x', None), (f'Cosh[x - {r.randint(1, 3)}] + x/{r.randint(2, 5)}', None)])
    start = r.choice([1, 1.5, 2])
    yield Case(f'FindMinimum[{f}, {{x, {start}}}]', lambda v: sympy(f"""
f = lambda x: {to(f, 'sympy').replace('exp', 'mp.exp').replace('sin(', 'mp.sin(').replace('log', 'mp.log').replace('cosh', 'mp.cosh')}
v, at = mp.mpf({v[0].re.numerator})/{v[0].re.denominator}, mp.mpf({v[1][0].args[1].re.numerator})/{v[1][0].args[1].re.denominator}
e, ea = mp.mpf({float(v[0].ere)}) or abs(v)*mp.mpf(10)**-9 + mp.mpf(10)**-12, mp.mpf({float(v[1][0].args[1].ere)}) or mp.mpf(10)**-6
w = mp.findroot(lambda x: mp.diff(f, x), at)
bool(mp.diff(f, w, 2) > 0 and abs(w - at) <= ea and abs(f(w) - v) <= e)"""), 'holds', 'least value near a start, all certified digits')

# ==== numbers

@kind
def quadrature(r):
    a, b = r.randint(1, 5), r.randint(1, 4)
    f, lo, hi = r.choice([(f'Exp[-{a}*x^2]', 0, b), (f'Sin[{a}*x^2]', 0, b), (f'Cos[{a}*Sin[x]]', 0, 3), (f'Sqrt[1 + x^{b + 1}]', 0, a), (f'1/(1 + x^{b + 2})', 0, a), (f'Log[1 + {a}*x]/(1 + x)', 0, b), (f'Exp[Sin[{a}*x]]', -1, b)])
    yield Case(f'NIntegrate[{f}, {{x, {lo}, {hi}}}]', [gp(f'intnum(x={lo}, {hi}, {to(f, "gp")}, 2)', digits=35, timeout=40), sympy(f'mp.quad(lambda x: {mpf(f)}, mp.linspace({lo}, {hi}, 9))', digits=35)], 'number', 'NIntegrate')

def mpf(f):
    return re.sub(r'\b(exp|sin|cos|sqrt|log|cosh|tan)\(', r'mp.\1(', to(f, 'sympy'))

@kind
def roots(r):
    a, b = r.randint(1, 5), r.randint(2, 9)
    f, s = r.choice([(f'x + Log[x] - {b}', 2), (f'Cos[x] - {a}*x', 1), (f'x*Exp[x] - {b * 20}', 3), (f'Exp[x] - {b}*x^2 - {b}', 5), (f'x^3 - {b}*x - {a}', 4)])
    yield Case(f'FindRoot[{f} == 0, {{x, {s}}}]', lambda v: sympy(f"""
at = mp.mpf({v[0].args[1].re.numerator})/{v[0].args[1].re.denominator}
e = mp.mpf({float(v[0].args[1].ere)}) or mp.mpf(10)**-12
bool(abs(mp.findroot(lambda x: {mpf(f)}, at) - at) <= e)"""), 'holds', 'FindRoot')
    c = [r.randint(-9, 9) for _ in range(r.randint(2, 6))] + [r.choice([1, 2, 1000, -1])]
    p = ' + '.join(f'({k})' + ('' if not i else '*x' if i == 1 else f'*x^{i}') for i, k in enumerate(c))
    yield Case(f'NSolve[{p} + 0*x^0 == 0, x]', python(f'bool(0 in np.round(np.roots({c[::-1]}), 9))'), 'bool', 'NSolve with x^0', prepare=lambda v: any(e.size() < Q(1, 10 ** 9) for e in solutions(v)))
    yield Case(f'NSolve[{p} == 0, x]', [gproots(p), python(f'np.roots({c[::-1]})', digits=5)], 'set', 'NSolve of a polynomial', abs=1e-5, multiplicity=False)

@kind
def ode(r):
    a, b = r.randint(1, 3), r.randint(0, 2)
    f, g = r.choice([(f'-{a}*y[x] + Sin[x]', f'-{a}*y + mp.sin(x)'), (f'y[x]*(1 - y[x]/{a + 3})', f'y*(1 - y/{a + 3})'), (f'x - y[x]^2', 'x - y*y'), (f'Cos[{a}*x*y[x]]', f'mp.cos({a}*x*y)')])
    yield Case(f'NDSolveValue[{{y\'[x] == {f}, y[0] == {b}}}, y[2], {{x, 0, 2}}]', [python(f'float(scipy.integrate.solve_ivp(lambda x, y: {g.replace("mp.", "np.")}, [0, 2], [{b}.], method="DOP853", rtol=1e-12, atol=1e-13).y[0, -1])', digits=9), octave('judge_y(end)', setup=f'[judge_t, judge_y] = ode45(@(x, y) {g.replace("mp.", "")}, [0 2], {b}, odeset("RelTol", 1e-10, "AbsTol", 1e-11))', digits=7)], 'number', 'NDSolve', rel=1e-5, abs=1e-6)

# ==== signals

def size(d):
    return float(sum(abs(Q(e)) for e in d)) * 1e-11 + 1e-300

@kind
def fft(r):
    d = data(r)
    w = '{' + ', '.join(map(str, d)) + '}'
    yield Case(f'FFT[{w}]', [python(f'np.fft.fft({F(d)})'), octave(f'reshape(fft({M([d])}), 1, [])', post=aslist)], 'list', 'fft', abs=size(d), prepare=plain_complex)
    yield Case(f'InverseFFT[{w}]', [python(f'np.fft.ifft({F(d)})'), octave(f'ifft({M([d])})', post=aslist)], 'list', 'inverse fft', abs=size(d), prepare=plain_complex)
    if len(d) > 1:
        yield Case(f'Fourier[{w}]', python(f'np.fft.ifft({F(d)})*np.sqrt({len(d)})'), 'list', 'Fourier', abs=size(d))
        yield Case(f'Fourier[{w}, FourierParameters -> {{1, -1}}]', python(f'np.fft.fft({F(d)})'), 'list', 'Fourier', abs=size(d))
        yield Case('fft of ' + ', '.join(str(float(e)) if isinstance(e, Q) else str(e) for e in d), [python(f'np.fft.fft({F(d)})'), octave(f'fft({M([d])})', post=aslist)], 'list', 'fft, words', page=True, abs=size(d), prepare=plain_complex)

def plain_complex(v):
    """Complex[a, b], as FFT writes it, as a number."""
    if isinstance(v, list):
        return [plain_complex(e) for e in v]
    return Num(v.args[0].re, v.args[1].re, dec=True) if isinstance(v, Call) and v.head == 'Complex' else v

def aslist(v):
    return v if isinstance(v, list) else [v]

@kind
def cosine(r):
    d, t = data(r, r.randint(2, 9)), r.choice([1, 2, 3])
    n = len(d)
    w = W(d)
    half = f'np.array([{", ".join(str(float(e)) for e in d)}])'
    by = {1: f'scipy.fft.dct({half}, 1)/2*np.sqrt(2/{n - 1})', 2: f'scipy.fft.dct({half}, 2)/2/np.sqrt({n})', 3: f'scipy.fft.dct({half}, 3)/np.sqrt({n})'}
    yield Case(f'CosineTransform[{w}, {t}]', python(by[t]), 'list', 'cosine transform', abs=size(d))
    yield Case(f'CosineTransform[{w}, 2]', octave(f'real(({M([d])})*cos(pi*((1:{n})\'-0.5)*(0:{n - 1})/{n}))/sqrt({n})'), 'list', 'cosine transform', abs=size(d))
    yield Case(f'SineTransform[{w}, 2]', octave(f'({M([d])})*sin(pi*((1:{n})\'-0.5)*(1:{n})/{n})/sqrt({n})'), 'list', 'sine transform', abs=size(d))

@kind
def convolution(r):
    a, b = data(r, r.randint(1, 7)), data(r, r.randint(1, 5))
    yield Case(f'ConvolveLists[{{{W(a)}, {W(b)}}}]', [python(f'np.convolve({F(a)}, {F(b)})'), octave(f'conv({M([a])}, {M([b])})', post=aslist)], 'list', 'convolution', abs=1e-12)
    yield Case(f'convolution of {str([float(e) for e in a])[1:-1]} and {str([float(e) for e in b])[1:-1]}', [python(f'np.convolve({F(a)}, {F(b)})'), octave(f'conv({M([a])}, {M([b])})', post=aslist)], 'list', 'convolution, words', page=True, abs=1e-12)
    if len(a) >= len(b):
        yield Case(f'ListConvolve[{W(b)}, {W(a)}]', [python(f'np.convolve({F(a)}, {F(b)}, "valid")'), octave(f'conv({M([a])}, {M([b])})({len(b)}:{len(a)})', post=aslist)], 'list', 'ListConvolve', abs=1e-12)
        yield Case(f'ListCorrelate[{W(b)}, {W(a)}]', [python(f'np.correlate({F(a)}, {F(b)}, "valid")'), octave(f'conv({M([a])}, fliplr({M([b])}))({len(b)}:{len(a)})', post=aslist)], 'list', 'ListCorrelate', abs=1e-12)
        c = b + [0] * (len(a) - len(b))
        yield Case(f'CircularConvolution[{{{W(a)}, {W(c)}}}]', [octave(f'cconv({M([a])}, {M([c])}, {len(a)})', setup='pkg load signal', post=aslist), python(f'np.fft.ifft(np.fft.fft({F(a)})*np.fft.fft({F(c)})).real')], 'list', 'circular convolution', abs=1e-10)

@kind
def window(r):
    n, w = r.randint(2, 12), r.choice(['hann', 'hamming', 'blackman'])
    yield Case(f'WindowValues["{w}", {n}]', [python(f'scipy.signal.windows.{w}({n}, sym=True)'), octave(f'{w}({n})\'', setup='pkg load signal')], 'list', 'window', abs=1e-12)

def sections(v):
    """The parts of a filter as one fraction b, a."""
    parts = v.args[0][1]
    def mul(p, q):
        out = [Q(0)] * (len(p) + len(q) - 1)
        for i, x in enumerate(p):
            for j, y in enumerate(q):
                out[i + j] += x * y
        return out
    b, a = [Q(1)], [Q(1)]
    for s in parts:
        s = [e.re for e in s]
        b, a = mul(b, s[:3]), mul(a, s[3:])
    return [value([float(e) for e in p]) for p in (b, a)]

def same_filter(q, j):
    """Equal up to zeros at the end of both."""
    for p, w in zip(q, j):
        n = max(len(p), len(w))
        p, w = ([float(e.re) for e in s] + [0.] * (n - len(s)) for s in (p, w))
        top = max(map(abs, w))
        if any(abs(x - y) > 1e-8 * top for x, y in zip(p, w)):
            return False, f'{p} against {w}'
    return True

@kind
def design(r):
    rate, n = r.choice([8, 100, 1000, 44100]), r.randint(1, 5)
    shape, name = r.choice([('low pass', 'low'), ('high pass', 'high'), ('band pass', 'bandpass'), ('band stop', 'bandstop')])
    k = sorted(r.sample(range(1, 19), 2))
    e = [Q(rate * i, 40) for i in k] if 'band' in shape else [Q(rate * k[0], 40)]
    f = [float(2 * x / rate) for x in e]
    arg = f'[{", ".join(map(repr, f))}]' if len(f) > 1 else repr(f[0])
    octname = {'low': "'low'", 'high': "'high'", 'bandpass': "'bandpass'", 'bandstop': "'stop'"}[name]
    edges = W(e) if len(e) > 1 else str(e[0])
    yield Case(f'FilterDesign["{shape}", {edges}, {rate}, {n}, "butterworth"]', [python(f'[list(map(float, e)) for e in scipy.signal.butter({n}, {arg}, "{name}")]'), octave('{jb, ja}', setup=f'pkg load signal\n[jb, ja] = butter({n}, {arg}, {octname})')], 'check', 'butterworth filter', prepare=sections, check=same_filter)
    d = vec(r, 6)
    yield Case(f'FilterValues[{W(d)}, "{shape}", {edges}, {rate}, {n}]', python(f'scipy.signal.sosfilt(scipy.signal.butter({n}, {arg}, "{name}", output="sos"), {d})'), 'list', 'filtered values', rel=1e-9, abs=1e-9)
    at = Q(rate * r.randint(0, 20), 40)
    yield Case(f'FilterResponse[FilterDesign["{shape}", {edges}, {rate}, {n}], {at}][[2]]', python(f'(lambda w, h: abs(h[0]))(*scipy.signal.freqz_sos(scipy.signal.butter({n}, {arg}, "{name}", output="sos"), [{float(at)}], fs={rate}))'), 'number', 'what a filter lets through', prepare=key('height that is left'), rel=1e-9, abs=1e-9)

@kind
def recurrence(r):
    a = [r.choice([1, 2, -1])] + [Q(e, 4) for e in vec(r, r.randint(0, 2))]
    b, d = vec(r, r.randint(1, 3)), vec(r, r.randint(1, 8))
    yield Case(f'RecurrenceFilter[{{{W(a)}, {W(b)}}}, {W(d)}]', [python(f'scipy.signal.lfilter({b}, {F(a)}, {d})'), octave(f'filter({M([b])}, {M([a])}, {M([d])})', post=aslist)], 'list', 'recurrence filter', abs=1e-10)

@kind
def smoothing(r):
    d = vec(r, r.randint(5, 12), 20)
    n = r.randint(1, 5)
    yield Case(f'MovingAverage[{W(d)}, {n}]', [python(f'np.convolve({d}, np.ones({n})/{n}, "valid")'), R(f'as.numeric(na.omit(stats::filter(c({str(d)[1:-1]}), rep(1/{n}, {n}))))', post=aslist)], 'list', 'moving average', abs=1e-12)
    yield Case(f'MovingMedian[{W(d)}, {n}]', [python(f'[float(np.median({d}[i:i+{n}])) for i in range({len(d) - n + 1})]'), R(f'x <- c({str(d)[1:-1]})\nsapply(1:{len(d) - n + 1}, function(i) median(x[i:(i+{n - 1})]))', post=aslist)], 'list', 'moving median')
    yield Case(f'ExponentialMovingAverage[{W(d)}, 1/{n + 1}]', [python(f'pd.Series({d}).ewm(alpha=1/{n + 1}, adjust=False).mean()'), R(f'x <- c({str(d)[1:-1]})\nas.numeric(Reduce(function(a, b) a + (b - a)/{n + 1}, x, accumulate=TRUE))')], 'list', 'exponential average', abs=1e-12)
    if len(set(d)) > 1:
        k = r.randint(0, 4)
        yield Case(f'Autocorrelation[{W(d)}, {k}]', [R(f'acf(c({str(d)[1:-1]}), lag.max={k}, plot=FALSE)$acf[{k + 1}]'), python(f'(lambda e: (e[{k}:]*e[:len(e)-{k}]).sum()/(e*e).sum())(np.array({d}) - np.mean({d}))')], 'number', 'autocorrelation', abs=1e-11)
    e = [r.randint(0, 9) for _ in range(r.randint(3, 15))]
    yield Case(f'FindPeaks[{W(e)}, 0]', [python(f'[[int(i) + 1, {e}[i]] for i in scipy.signal.find_peaks({e}, height=0)[0]]')], 'list', 'peaks')

@kind
def spectrum(r):
    n, rate = r.choice([4, 5, 8]), r.choice([8, 100])
    d = vec(r, n)
    yield Case(f'Spectrum[{W(d)}, {rate}, "rectangular"]', python(f'(lambda a: [np.fft.rfftfreq({n}, 1/{rate}).tolist(), (a*np.array([1 if k == 0 or 2*k == {n} else 2 for k in range(len(a))])).tolist()])(abs(np.fft.rfft({F(d)}))/{n})'), 'list', 'spectrum', page=True, prepare=lambda v: [c[3] for c in v.args[0]], abs=1e-9, rel=1e-8)

# ==== control

def product_of(r, roots):
    """A polynomial with these roots, from the highest power."""
    p = [Q(1)]
    for w in roots:
        p = [x - w * y for x, y in zip(p + [0], [0] + p)]
    return [int(e) if e.denominator == 1 else e for e in p]
def poly(c, v='s'):
    n = len(c) - 1
    return ' + '.join(f'({k})' + ('' if i == n else f'*{v}' if i == n - 1 else f'*{v}^{n - i}') for i, k in enumerate(c))
def plant(r, stable=None):
    """Numbers from the highest power: (num, den)."""
    n = r.randint(1, 4)
    den = product_of(r, [-r.randint(0 if stable is None else 1, 5) for _ in range(n)]) if r.random() < .5 else [1] + [r.randint(-1 if stable is None else 1, 8) for _ in range(n)]
    num = [r.randint(1, 20)] if r.random() < .7 or n == 1 else [1, r.randint(-4 if stable is None else 1, 6)]
    return num, den
def formula(num, den):
    return f'({poly(num)})/({poly(den)})'
def asking(c):
    """As somebody writes it: s^3 + 2s^2 + 5."""
    n, out = len(c) - 1, ''
    for i, k in enumerate(c):
        if k:
            p = n - i
            out += (' - ' if k < 0 else ' + ' if out else '') + (str(abs(k)) if abs(k) != 1 or not p else '') + ('' if not p else 's' if p == 1 else f's^{p}')
    return out or '0'
def tf(num, den):
    return f'({asking(num)})/({asking(den)})'
def reals(c):
    return '[' + ', '.join(str(float(e)) for e in c) + ']'

@kind
def poles(r):
    num, den = plant(r)
    p = [gproots(poly(den, "x"), digits=15), octave(f'roots({reals(den)})', digits=4, post=aslist)]
    yield Case(f'SystemPoles[{formula(num, den)}]', p, 'set', 'poles', rel=1e-8, abs=1e-4)
    yield Case(f'poles of {tf(num, den)}', p, 'set', 'poles, words', page=True, rel=1e-8, abs=1e-4)
    rts = f'np.roots({reals(den)}).real'
    edge = 1e-4
    stable = [python(f'(lambda m: None if abs(m) < {edge} and not {den[-1]} == 0 else bool(m < -{edge}))(max({rts}))'), gp(f'if(vecmax(real(polroots({poly(den, "x")}))) < -1e-9, 1, 0)', post=lambda v: v.re == 1)]
    yield Case(f'is {tf(num, den)} stable', stable, 'bool', 'is a system stable, words', page=True, prepare=key('Stable'))
    close = [Q(0)] * (len(den) - len(num)) + list(num)
    loop = [x + y for x, y in zip(close, den)]
    yield Case(f'StableLoop[{formula(num, den)}]', [gp(f'if(vecmax(real(polroots({poly(loop, "x")}))) < -1e-9, 1, 0)', post=lambda v: v.re == 1), octave(f'max(real(roots({reals(loop)}))) < -1e-6')], 'bool', 'is a closed loop stable', page=True, prepare=key('Stable'))

@kind
def gains(r):
    n = r.choice([2, 3, 3, 4])
    num, den = [1] if r.random() < .7 else [1, r.randint(1, 5)], product_of(r, [-r.randint(0, 5) for _ in range(n)] if r.random() < .8 else [r.randint(1, 2)] + [-r.randint(1, 6) for _ in range(n - 1)])
    at = ['-7', '-1/2', '-1/50', '1/50', '1/3', '1', '9/2', '23', '81', '400', '5000', '1000003/7']
    q = f'(lambda K: max(np.roots(np.polyadd({reals(den)}, K*np.array({reals(num)}))).real))'
    yield Case(f'StableGains[K*({poly(num)})/({poly(den)})]', python(f'f = {q}\n[None if abs(f(k)) < 1e-9 else bool(f(k) < 0) for k in {[float(Q(a)) for a in at]}]'), 'check', 'gains for which a loop is stable', prepare=lambda v: [inside(v, Q(a)) for a in at], check=lambda q, j: (all(a is b for a, b in zip(q, j)), f'at {[a for a, x, y in zip(at, q, j) if x is not y]}'))

def inside(v, k):
    """Whether K = k fulfils Quod's condition."""
    from frame.drivers import evaluate
    if isinstance(v, str):
        v = read(v)
    if isinstance(v, bool):
        return v
    got = evaluate(v, [{'K': k}])[0]
    if not isinstance(got, bool):
        raise Unreadable(f'no truth: {got}')
    return got

@kind
def margins(r):
    num, den = plant(r, True)
    loop = [x + y for x, y in zip([0]*(len(den) - len(num)) + list(num), den)]
    # where |G| = 1, as the roots of |num|^2 - |den|^2, and the phase there
    s = f"""
w = symbols('w', positive=True)
n, d = Poly({poly(num).replace('^', '**').replace('s', '(I*w)')}, w), Poly({poly(den).replace('^', '**').replace('s', '(I*w)')}, w)
mag = Poly(expand(n.as_expr()*conjugate(n.as_expr()) - d.as_expr()*conjugate(d.as_expr())), w)
cross = [mp.re(c) for c in mp.polyroots([mp.mpf(int(c)) for c in mag.all_coeffs()], maxsteps=500, extraprec=500) if abs(mp.im(c)) < mp.mpf(10)**-20 and mp.re(c) > mp.mpf(10)**-12]
g = lambda u: mp.polyval({[int(e) for e in num]}, 1j*u)/mp.polyval({[int(e) for e in den]}, 1j*u)
m = [180 + mp.degrees(mp.arg(g(u))) for u in cross]
m = [e - 360 if e > 180 else e for e in m]
min(m, key=abs) if m else oo"""
    yield Case(f'LoopMargins[{formula(num, den)}]', [sympy(s, digits=20)] + [octave('jp', setup=f'pkg load control\n[jg, jp] = margin(tf({reals(num)}, {reals(den)}))', digits=6, post=turned)]*(max(mag(loop)) < -1e-6), 'number', 'phase margin', page=True, prepare=or_infinity('Phase margin in degrees'), rel=1e-5, abs=1e-5)
    yield Case(f'LoopMargins[{formula(num, den)}]', octave('jg', setup=f'pkg load control\n[jg, jp] = margin(tf({reals(num)}, {reals(den)}))', digits=6), 'number', 'gain margin', page=True, prepare=or_infinity('Gain margin'), rel=1e-5, abs=1e-5)

@kind
def answers_of(r):
    num, den = plant(r, True)
    w = r.choice([1, 2, 10, Q(1, 2)])
    at = f'(subst({poly(num, "x")}, x, I*{w})/subst({poly(den, "x")}, x, I*{w}))'
    yield Case(f'SwingResponse[{formula(num, den)}, {w}]', gp(f'abs({at})'), 'number', 'gain at a frequency', page=True, prepare=key('Gain'), rel=1e-5)
    yield Case(f'DCGain[{formula(num, den)}]', [gp(f'({num[-1]})/({den[-1]})'), octave(f'dcgain(tf({reals(num)}, {reals(den)}))', setup='pkg load control')], 'number', 'dc gain')
    if num[-1]:
        yield Case(f'SystemBandwidth[{formula(num, den)}]', sympy(f"""
g = lambda u: abs(mp.polyval({[int(e) for e in num]}, 1j*u)/mp.polyval({[int(e) for e in den]}, 1j*u))
top = g(0)/mp.sqrt(2)
u = next(k for k in (mp.mpf(j)/400 for j in range(1, 40000)) if g(k) < top)
mp.findroot(lambda q: g(q) - top, (u - mp.mpf(1)/400, u), solver='bisect', tol=1e-40)""", digits=12), 'number', 'bandwidth', prepare=lambda v: v.args[0] if isinstance(v, Call) else v, rel=6e-6)

@kind
def responses(r):
    while True:
        num, den = plant(r, True)
        top = max(mag(den))
        if top < 1:
            break
    times_ = ['1/4', '1', '2', '7/2', '6']
    for name, extra in (('StepFormula', [0]), ('ImpulseFormula', [])):
        d = list(den) + extra
        n = f'[0]*({len(d)} - 1 - {len(num)}) + {[int(e) for e in num]}'
        # the exponential of the companion matrix, which needs no roots
        code = f"""
d = {[int(e) for e in d]}
n = {n}
k = len(d) - 1
A = mp.matrix(k, k)
for i in range(k - 1): A[i, i + 1] = 1
for i in range(k): A[k - 1, i] = -mp.mpf(d[k - i])/d[0]
B = mp.matrix(k, 1); B[k - 1] = mp.mpf(1)/d[0]
[sum(n[k - 1 - i]*c for i, c in enumerate(mp.expm(A*mp.mpf(Rational(h).p)/Rational(h).q)*B)) for h in {times_}]"""
        yield Case(f'{name}[{formula(num, den)}]', sympy(code, digits=20), 'function', name, points=times_, vars={'t': (Q(1, 10), Q(6))}, rel=1e-8, abs=1e-9)
    if len(den) == 3 and len(num) == 1 and den[1] ** 2 < 4 * den[2]:
        z = f'(mp.mpf({den[1]})/2/mp.sqrt({den[2]}))'
        yield Case(f'StepResponse[{formula(num, den)}]', sympy(f'[100*mp.exp(-mp.pi*{z}/mp.sqrt(1 - {z}**2)), mp.pi/mp.sqrt({den[2]} - mp.mpf({den[1]})**2/4)]'), 'list', 'overshoot and peak time', page=True, prepare=keys('Overshoot in %', 'Peak time in s'), rel=1e-4)
        yield Case(f'StepResponse[{formula(num, den)}]', [octave('[js.SettlingTime, js.RiseTime]', setup=f'pkg load control\nG = tf({reals(num)}, {reals(den)}); [jy, jt] = step(G, 60, 0.0005); jf = dcgain(G); js.SettlingTime = jt(find(abs(jy - jf) > 0.02*abs(jf), 1, "last")); js.RiseTime = jt(find(jy/jf >= 0.9, 1)) - jt(find(jy/jf >= 0.1, 1))', digits=2)], 'list', 'settling and rise time', page=True, prepare=keys('Settling time in s', 'Rise time in s'), rel=1e-4, abs=2e-3)

def turned(v):
    """Degrees between -180 and 180. Octave says 180 where the gain is never 1, and where several frequencies have it, it is only right for a stable loop."""
    if isinstance(v, Num) and abs(v.re - 180) < Q(1, 10 ** 6):
        return Sym('Infinity')
    if isinstance(v, Num) and v.re > 180:
        return Num(v.re - 360, dec=True)
    return v

def mag(den):
    """Upper bound of the real parts of the roots, by Laguerre steps in complex numbers."""
    c, w = [complex(e) for e in den], []
    while len(c) > 1:
        x = complex(.4, .9)
        for _ in range(200):
            p = d = 0
            for k in c:
                d = d * x + p
                p = p * x + k
            if abs(p) < 1e-13 or not d:
                break
            x -= p / d
        w.append(x.real)
        q = [c[0]]
        for k in c[1:-1]:
            q.append(q[-1] * x + k)
        c = q
    return w

@kind
def connections(r):
    (n1, d1), (n2, d2) = plant(r), plant(r)
    g, h = f'({poly(n1)})/({poly(d1)})', f'({poly(n2)})/({poly(d2)})'
    for name, f in [('SeriesConnection', f'({g})*({h})'), ('ParallelConnection', f'({g}) + ({h})')]:
        yield Case(f'TransferFunctionFormula[{name}[{g}, {h}]] /. s -> 7/3', gp(f'subst({f.replace("s", "x")}, x, 7/3)'), 'number', 'systems put together', exact=True)
    yield Case(f'TransferFunctionFormula[FeedbackConnection[{g}]] /. s -> 7/3', gp(f'(g -> g/(1 + g))(subst({g.replace("s", "x")}, x, 7/3))'), 'number', 'systems put together', exact=True)
    yield Case(f'TransferFunctionFormula[PositiveFeedback[{g}]] /. s -> 7/3', gp(f'(g -> g/(1 - g))(subst({g.replace("s", "x")}, x, 7/3))'), 'number', 'systems put together', exact=True)
    t = r.choice([Q(1, 10), 1, 2])
    yield Case(f'TransferFunctionFormula[SampledModel[{g}, Quantity[{t}, "s"]]] /. z -> 7/3', gp(f'subst({g.replace("s", "x")}, x, 2/({t})*(7/3 - 1)/(7/3 + 1))'), 'number', 'sampled by Tustin', exact=True)

@kind
def states(r):
    n = r.choice([1, 2, 3])
    a, b, c = mat(r, n, style=r.choice(['small', 'zeros'])), [[e] for e in vec(r, n, 3)], [vec(r, n, 3)]
    point = Q(37, 5)
    yield Case(f'TransferFunctionFormula[StateSpaceModel[{W(a)}, {W(b)}, {W(c)}]] /. s -> {point}', [gp(f'(({G(c)})*({point}*matid({n}) - {G(a)})^-1*({G(b)}))[1,1]'), octave(f'({M(c)})*(({point}*eye({n}) - {M(a)})\\{M(b)})')], 'number', 'states to transfer function', exact=True)
    yield Case(f'ControllablePair[{W(a)}, {W(b)}]', [octave(f'rank(ctrb({M(a)}, {M(b)})) == {n}', setup='pkg load control'), gp(f'matrank(matconcat(vector({n}, i, ({G(a)})^(i-1)*({G(b)})))) == {n}', post=lambda v: v.re == 1)], 'bool', 'controllable', page=True, prepare=key('Controllable'))
    want = [-r.randint(1, 9) for _ in range(n)]
    ctrb = [list(c) for c in zip(*[sum(times_power(a, b, k), []) for k in range(n)])]
    if det(ctrb):
        yield Case(f'StateFeedbackGains[StateSpaceModel[{W(a)}, {W(b)}, {W(c)}], {W(want)}]', [octave(f'acker({M(a)}, {M(b)}, {want})', setup='pkg load control', matrix=True, digits=7)], 'list', 'gains that place the poles', abs=1e-7)
    yield Case(f'StableMatrix[{W(a)}]', [python(f'(lambda m: None if abs(m) < 1e-4 else bool(m < 0))(max(np.linalg.eigvals({F(a)}).real))'), gp(f'if(vecmax(real(allroots(charpoly({G(a)})))) < -1e-9, 1, 0)', setup=ROOTS, post=lambda v: v.re == 1)], 'bool', 'is a matrix stable', page=True, prepare=key('Stable'))

def times_power(a, b, k):
    for _ in range(k):
        b = times(a, b)
    return b

@kind
def rules(r):
    z = Q(r.randint(1, 19), 20)
    yield Case(f'OvershootOf[{z}]', [sympy(f'mp.exp(-mp.pi*mp.mpf({z.numerator})/{z.denominator}/mp.sqrt(1 - (mp.mpf({z.numerator})/{z.denominator})**2))'), gp(f'exp(-Pi*{z}/sqrt(1 - ({z})^2))')], 'number', 'overshoot and damping', rel=6e-6, abs=5e-7)
    yield Case(f'DampingFor[{z}]', gp(f'(l -> -l/sqrt(Pi^2 + l^2))(log({z}))'), 'number', 'overshoot and damping', rel=6e-6, abs=5e-7)

@kind
def inverse_counted(r):
    """Matrices that hold 1, 2, 3, 4: a row of them is also a permutation."""
    w = r.sample([1, 2, 3, 4], 4)
    if w[0] * w[3] != w[1] * w[2]:
        a = [w[:2], w[2:]]
        yield Case(r.choice(['inverse of ', 'inverse of the matrix ', 'what is the inverse of ', 'inverse ']) + r.choice([W(a), M(a), M(a).replace(', ', ' '), str(a)]), [gp(f'({G(a)})^-1'), python(f'{FL(a)}.inv()')], 'list', 'inverse of a matrix with 1, 2, 3, 4, words', page=True, exact=True)

@kind
def sums_words(r):
    a, b = ([[r.randint(-5, 9) for _ in range(2)] for _ in range(2)] for _ in range(2))
    w = r.choice([W, M, lambda m: M(m).replace(', ', ' '), str])
    for ask, s in [(f'sum of {w(a)} and {w(b)}', '+'), (f'{w(a)} + {w(b)}', '+'), (f'{w(a)} - {w(b)}', '-'), (f'product of {w(a)} and {w(b)}', '*')]:
        yield Case(ask, [gp(f'({G(a)}){s}({G(b)})'), sympy(f'{S(a)}{s}{S(b)}')], 'list', 'sum and product of matrices, words', page=True, exact=True)
    yield Case(f'transpose of {w(a)}', sympy(f'{S(a)}.T'), 'list', 'transpose, words', page=True, exact=True)

@kind
def complex_matrix(r):
    n = r.choice([2, 2, 3])
    a = [[(r.randint(-4, 4), r.randint(-4, 4)) for _ in range(n)] for _ in range(n)]
    w, g, p = (o + sep.join(o2 + ', '.join(f'{x} + ({y})*{i}' for x, y in row) + c2 for row in a) + c for o, sep, o2, c2, c, i in [('{', ', ', '{', '}', '}', 'I'), ('[', '; ', '', '', ']', 'I'), ('Matrix([', ', ', '[', ']', '])', 'I')])
    yield Case(f'Det[{w}]', [gp(f'matdet({g})'), sympy(f'expand({p}.det())')], 'number', 'complex matrix', exact=True)
    yield Case(f'Inverse[{w}]', [gp(f'({g})^-1'), sympy(f'{p}.inv().applyfunc(lambda e: simplify(e))')], 'list', 'complex matrix', exact=True)
    yield Case(f'Eigenvalues[N[{w}]]', [gp(f'polroots(charpoly({g}))', digits=8), python(f'np.linalg.eigvals(np.array({[[complex(*e) for e in row] for row in a]}))', digits=7)], 'set', 'complex matrix, eigenvalues', abs=1e-6)

@kind
def letters(r):
    """Matrices with a letter in them, compared at ten values of it."""
    n = r.choice([2, 3])
    a = [[r.choice(['x', 'x + 1', '2*x', '1', '0', '3', '-1', 'x^2']) for _ in range(n)] for _ in range(n)]
    w, g, p = '{' + ', '.join('{' + ', '.join(row) + '}' for row in a) + '}', '[' + '; '.join(', '.join(row) for row in a) + ']', 'Matrix([' + ', '.join('[' + ', '.join(row).replace('^', '**') + ']' for row in a) + '])'
    yield Case(f'Det[{w}]', [gp(f'matdet({g})'), sympy(f'{p}.det()')], 'function', 'matrix with a letter')
    k = r.randint(-3, 3)
    b = made(r, r.choice([[k, k], [k, 1], [0, 0], [1, 2, 2]])) if r.random() < .6 else [[0, -k - 4], [1, 0]]
    at = ['1/2', '1', '2']
    yield Case(f'Flatten[MatrixExp[{W(b)} x]]', [sympy(f'mp.expm(mp.matrix({b})*mp.mpf({h}), method="taylor")', post=lambda v: [e for row in v for e in row], digits=14) for h in ['1/2']], 'list', 'matrix exponential with a letter', abs=1e-10, prepare=lambda v: [subs(e, {'x': '1/2'}) for e in v])

@kind
def machine_rank(r):
    a = mat(r, r.choice([2, 3, 4]), style=r.choice(['dependent', 'small', 'fractions', 'zeros']))
    yield Case(f'MatrixRank[{dec(a)}]', [python(f'np.linalg.matrix_rank({F(a)})'), gp(f'matrank({G(a)})')], 'number', 'rank, machine')
    b = mild(r, 3)
    yield Case(f'Det[{dec(b)}]', [python(f'np.linalg.det({F(b)})'), gp(f'matdet({G(b)})')], 'number', 'determinant, machine', rel=1e-9)
    c = vec(r, 3)
    yield Case(f'LinearSolve[{dec(b)}, {dec(c)}]', [python(f'np.linalg.solve({F(b)}, {F(c)})'), gp(f'Vec(matsolve({G(b)}, {G(c)}~))', post=flat)], 'list', 'linear system, machine', abs=1e-11)

@kind
def chebyshev(r):
    n, k, name = r.randint(1, 5), r.randint(1, 18), r.choice(['low', 'high'])
    f = k / 20
    yield Case(f'FilterDesign["{name} pass", {k}, 40, {n}, "chebyshev 1"]', [python(f'[list(map(float, e)) for e in scipy.signal.cheby1({n}, 1, {f}, "{name}")]'), octave('{jb, ja}', setup=f"pkg load signal\n[jb, ja] = cheby1({n}, 1, {f}, '{name}')")], 'check', 'chebyshev filter', prepare=sections, check=same_filter)
    yield Case(f'FilterDesign["{name} pass", {k}, 40, {n}, "chebyshev 2"]', [python(f'[list(map(float, e)) for e in scipy.signal.cheby2({n}, 40, {f}, "{name}")]'), octave('{jb, ja}', setup=f"pkg load signal\n[jb, ja] = cheby2({n}, 40, {f}, '{name}')")], 'check', 'chebyshev filter', prepare=sections, check=same_filter)

@kind
def critical(r):
    num, den = [r.randint(1, 9)], product_of(r, [-r.randint(0, 6) for _ in range(r.choice([3, 4]))])
    yield Case(f'CriticalGain[{formula(num, den)}]', lambda v: python(f'(lambda w: bool(max(w.real) < 1e-4 and min(abs(w - {float(key("rad/s")(v).re)}j)) < 1e-4))(np.roots(np.polyadd({reals(den)}, float({to(key("critical gain")(v), "python")})*np.array({reals(num)}))))'), 'holds', 'critical gain')
    n, d = plant(r)
    yield Case(f'TransferFunctionFormula[StateSpaceOf[{formula(n, d)}]] /. s -> 7/3', gp(f'subst({formula(n, d).replace("s", "x")}, x, 7/3)'), 'number', 'state space and back', exact=True)

@kind
def phase_words(r):
    num, den = [r.randint(1, 30)], product_of(r, [0] + [-r.randint(1, 9) for _ in range(r.choice([1, 2]))])
    yield Case(f'phase margin of {tf(num, den)}', octave('jp', setup=f'pkg load control\n[jg, jp] = margin(tf({reals(num)}, {reals(den)}))', digits=6) if max(mag([x + y for x, y in zip([0] * (len(den) - 1) + num, den)])) < -1e-6 else sympy(f"""
g = lambda u: {num[0]}/mp.polyval({[int(e) for e in den]}, 1j*u)
u = mp.findroot(lambda q: mp.log(abs(g(mp.exp(q)))), (-15, 15), solver='bisect', tol=1e-30)
mp.degrees(mp.arg(-g(mp.exp(u))))""", digits=12), 'number', 'phase margin, words', page=True, prepare=key('Phase margin in degrees'), rel=1e-5, abs=1e-5)

@kind
def weighted(r):
    p = points(r, r.randint(3, 6))
    w = [r.randint(1, 9) for _ in p]
    x, y = cols(p)
    yield Case(f'Normal[WeightedFit[{W(p)}, {W(w)}, "line"]]', [python(f'np.polyval(np.polyfit({F(x)}, {F(y)}, 1, w=np.sqrt({w})), [0, 1, 7])', digits=9), R(f'x <- c({str(x)[1:-1]}); y <- c({str(y)[1:-1]})\nas.numeric(coef(lm(y ~ x, weights=c({str(w)[1:-1]}))) %*% rbind(1, c(0, 1, 7)))', digits=9)], 'function', 'weighted line', points=['0', '1', '7'], abs=1e-10)
    if len(p) > 3:
        for name, line in [('RSquared', 'summary(m)$r.squared'), ('AdjustedRSquared', 'summary(m)$adj.r.squared')]:
            yield Case(f'LinearModelFit[{W(p)}, {{1, x, x^2}}, x]["{name}"]', R(f'x <- c({str(x)[1:-1]}); y <- c({str(y)[1:-1]})\nm <- lm(y ~ x + I(x^2))\n{line}', digits=8), 'number', 'how well a parabola fits', abs=1e-8)
    yield Case(f'RobustLine[{W(p)}][[2]]', python(f'[float(e) for e in scipy.stats.theilslopes({y}, {x})[:2]]'), 'list', 'robust line', prepare=keys('slope', 'intercept'), abs=1e-10)

@kind
def jobs(r):
    n = r.randint(2, 7)
    dur = [r.randint(1, 9) for _ in range(n)]
    before = [sorted(r.sample(range(i), r.randint(0, min(i, 2)))) for i in range(n)]
    names = 'abcdefg'
    rows = ', '.join(f'{{"{names[i]}", {dur[i]}, {{{", ".join(chr(34) + names[k] + chr(34) for k in before[i])}}}}}' for i in range(n))
    model = ''.join(f'var {names[i]}, >= 0;\n' for i in range(n)) + 'var end_, >= 0;\nminimize total: end_;\n' + ''.join(f's.t. e{i}: end_ >= {names[i]} + {dur[i]};\n' + ''.join(f's.t. p{i}_{k}: {names[i]} >= {names[k]} + {dur[k]};\n' for k in before[i]) for i in range(n)) + 'end;'
    yield Case(f'CriticalPath[{{{rows}}}]', glpsol(model), 'number', 'length of a project', prepare=key('takes'))

@kind
def sums(r):
    a = r.randint(1, 5)
    f = r.choice([f'1/(n^2 + {a})', f'1/n^{a + 1}', f'1/(n^3 + {a}*n)', f'(-1)^n/(n + {a})', f'n/2^n', f'1/n!'])
    yield Case(f'NSum[{f}, {{n, 1, Infinity}}]', gp(f'{"sumalt" if "(-1)" in f else "suminf" if "!" in f or "2^n" in f else "sumnum"}(n=1, {f})', digits=25), 'number', 'NSum', rel=1e-9)
    b = r.randint(1, 4)
    g, lo, hi, d = r.choice([(f'Exp[-{b}*x^2]', '0', 'Infinity', None), (f'1/(x^2 + {b})', '-Infinity', 'Infinity', None), (f'1/Sqrt[x]*Cos[{b}*x]', '0', '1', None), (f'Log[x]*x^{b}', '0', '1', None), (f'x^{b}*Exp[-x]', '0', 'Infinity', None)])
    inf = lambda e: e.replace('Infinity', 'mp.inf')
    yield Case(f'NIntegrate[{g}, {{x, {lo}, {hi}}}]', sympy(f'mp.quad(lambda x: {mpf(g)}, [{inf(lo)}, {"1, " if hi == "Infinity" else "mp.mpf(1)/2, "}{inf(hi)}])', digits=20), 'number', 'NIntegrate, endless or with a pole', rel=1e-9)

# ==== programs with arrays

# One program a line. {A}, {B}: square matrices; {C}: without zeros; {R}: regular; {S}: symmetric; {v}: a column; {w}, {u}: rows of {n}; {k}, {m}, {n}: whole numbers.
# The answer is the last statement.
MATLAB = r'''
{A} * {B}
{A} .* {B}
{A} ./ {C}
{A}'
{A} \ {v}
{v}' / {R}
{R} ^ 3
{A} .^ 2
inv({R})
det({A})
rank({A})
trace({A})
sum({A})
sum({A}, 2)
prod({A})
cumsum({A})
cumprod({A}, 2)
mean({A})
median({A})
mode({w})
std({w})
var({A})
std({A}, 1)
var({A}, 0, 2)
max({A})
min({A}, [], 2)
max({A}, [], 1)
sort({w})
sort({A}, 'descend')
sort({A}, 2)
unique({w})
cov({A})
corrcoef({w}, {u})
diff({w})
diff({A})
diff({w}, 2)
fliplr({A})
flipud({A})
rot90({A})
circshift({w}, {k})
circshift({A}, 1)
kron({A}, [1 2])
reshape({A}, 1, [])
repmat({w}, 2, 1)
triu({A})
tril({A}, -1)
diag({A})
diag({A}, 1)
diag({w})
find({w} > 0)
any({A} > 3)
all({A} > -7, 2)
nnz({A})
numel({A})
size({A})
length({A})
{w}(end)
{w}(2:end)
{w}(end:-1:1)
{A}(:, 1)
{A}(2, :)
{A}(:)
{A}({A} > 0)
mod({w}, 3)
rem({w}, 3)
mod({w}, -3)
mod({w}, 0)
floor({w} / 2)
fix({w} / 2)
round({w} / 2)
sign({w})
abs({w})
polyfit(1:{n}, {w}, 1)
polyval({w}, {k})
polyder({w})
polyint({w})
conv({w}, {u})
filter([1 2], [2 1], {w})
trapz({w})
trapz(1:{n}, {w})
cumtrapz({w})
interp1(1:{n}, {w}, 1.5)
norm({w})
norm({A})
norm({A}, 1)
norm({A}, 'fro')
norm({w}, Inf)
cond({R})
pinv({A})
sort(real(eig({S})))
svd({A})
chol({S} * {S}' + eye({m}))
expm({A} / 5)
cross([1 2 3], [{k} 5 6])
dot({w}, {u})
linspace(0, {k}, 4)
logspace(0, 2, 3)
0:0.25:{k}
{k}:-2:0
5:1
zeros(2, 3)
zeros(0, 3)
sum(zeros(0, 3))
prod([])
max([])
mean([1 NaN 3])
max([1 NaN 3])
sum([1 Inf -Inf])
magic({m})
magic(4)
magic(6)
eye({m})
ones({m})
uint8(200) + 100
int8(-100) - 100
uint8(3.5)
int32(7) / int32(2)
uint8(5) - uint8(9)
idivide(int32(7), int32(2))
bitand(12, {k})
bitor(12, {k})
bitxor(12, {k})
bitshift(1, {k})
factorial({k})
nchoosek(9, {k})
primes(30)
isprime(abs({w}))
factor(360)
gcd(12, {k})
lcm(12, {k})
hypot(3, 4)
nthroot(-27, 3)
log2(8)
atan2(-1, -1)
sind(30)
cosd(60)
num2str(pi)
num2str(3)
num2str(0.1 + 0.2)
num2str([1 2 3])
mat2str({A})
strrep('hello', 'l', 'L')
upper('abc')
length('hello')
['ab' 'cd']
'abc' + 1
strcmp('a', 'a')
strtrim('  a b ')
fliplr('abc')
dec2bin({k})
bin2dec('1011')
dec2hex(255)
sprintf('%5.2f', pi)
sprintf('%d,', [1 2 3])
sprintf('%g', 1e10)
sprintf('%x', 255)
sprintf('%d', 1.5)
sprintf('%s', 'abc')
sprintf('%e', 12345.678)
strjoin({'a', 'b'}, '-')
strfind('abcabc', 'bc')
str2num('3+4')
isempty([])
accumarray([1; 2; 1], [10; 20; 30])
ismember(2, {w})
union({w}, {u})
intersect({w}, {u})
setdiff({w}, {u})
xor(true, false)
~{w}
1/0
0/0
-1/0
1 == 1 + eps
0.1 + 0.2 == 0.3
-2^2
2^-1
2^3^2
[1 -2]
[1 - 2]
{A}(end, end)
1:3 == [1 5 3]
!true
3 > 2 > 1
sub2ind([2 3], 2, 3)
roots([1 -3 2])
roots([1 -6 11 -6])
integral(@(x) x.^2, 0, 3)
fzero(@(x) x^2 - 2, [0 2])
arrayfun(@(x) x^2, [1 2 3])
cellfun(@numel, {'ab', 'c'})
cummax({w})
histcounts([1 2 2 3 5], 0:2:6)
range({w})
squeeze(ones(1, 1, 3))
ndims(zeros(2, 3, 4))
sum(ones(2, 3, 4), 3)
x = 3; x += 2; x
a = 0; for k = 1:5, a = a + k^2; end; a
k = 0; while 2^k < 1000, k = k + 1; end; k
x = [1 2 3]; x(5) = 9; x
x = 1:5; x(2) = []; x
x = []; x(end+1) = 4; x(end+1) = 5; x
s.a = 3; s.b = 4; s.a * s.b
if {k} > 3, y = 1; else, y = 2; end; y
f = @(a, b) a + 2*b; f(3, {k})
[m, i] = max({w}); i
[s, i] = sort({w}); i
[q, r] = deal(3, 4); r
switch {k}, case {1, 2}, y = 'low'; otherwise, y = 'high'; end; y
sortrows({A}, 2)
issorted({w})
mean({A}, 2)
mean({A}(:))
meshgrid(1:3, 1:2)
floor(-2.5)
round(-2.5)
round(2.5)
int32(2.5)
int32(-3.5)
double('A')
char(72, 105)
char([72 105])
realmax
intmax
intmin('int8')
class(1 == 1)
class(single(1) + 1)
class('a')
class(int8(1) + 1)
deconv([1 5 6], [1 2])
var(5)
std([])
median([])
rank(magic(4))
det(magic(3))
abs(null([1 2; 2 4]))
mean([])
regexprep('abc', 'b', 'X')
numel({A}(:, end))
any([])
all([])
nnz([])
isequal([1 2], [1 2])
tril(ones(3)) * 2
A = {A}; A(1, :) = []; A
A = {A}; A(:, end + 1) = 1; A
{A}(:, [1 1])
fix(-7 / 2)
quantile({w}, 0.5)
mad({w})
sum({A}(:) .^ 2)
cumsum([1 2; 3 4], 1)(end, :)
abs(int8(-128))
-int8(-128)
bitshift(16, -2)
sum('abc')
[1 2 3] * 2.5
{w}.^-1
max({w}, 2)
min(3, [1 5; 7 2])
sum({A} > 0)
(1:3)' * (1:3)
1e3
0x1F
str2double('1e3')
str2double('abc')
strsplit('a,b', ',')
log(-1)
sqrt(-4)
(-8)^(1/3)
interp1([1 2 3], [4 5 6], 5)
interp1([1 2 3], [4 5 7], 2.5, 'nearest')
mod(5.5, 2)
mod(-1, 3)
rem(5, 0)
triu(magic(4), 1)
prod([1 2; 3 4], 2)
dec2base(10, 3)
[1 -2] * [3; 4]
[{k} - 1]
[{k} -1]
a = {k}; [a' -a]
a = [1 2 3]; [a', a']
a = [1 2 3]'; a'
-{w}.^2
-3^2
2^3'
!{k} == 0
-[1 2]'
1:3 + 1
(1:3) + 1
1 - 1:3
[1:3]'
a = 5; a(1)
numel(0:0.1:1)
numel(0:0.1:0.3)
x = 0:0.1:1; x(4)
10:-3:0
numel(1:0)
size(1:0)
size(zeros(3, 0))
size('')
size([])
size({A}, 1)
[r, c] = size(zeros(2, 5)); c
numel([1 2; 3 4]')
int32(5) / 2
int32(7) / 2
int32(-7) / 2
5 / int8(2)
int32(10) * 0.25
uint8(250):uint8(255)
uint8(7) / uint8(2)
mod(int8(-7), int8(3))
rem(int8(-7), int8(3))
idivide(int32(-7), int32(2), 'fix')
idivide(int32(7), int32(2), 'ceil')
idivide(int32(7), int32(2), 'round')
idivide(int32(7), int32(2), 'floor')
double(intmax('int32')) + 1
intmax('int32') + 1
intmin('int32') - 1
uint8(-5)
uint8(NaN)
int8(127) + int8(1)
uint8(3) * 100
bitand(uint8(12), uint8(10))
5 + true
true + true
class(true + true)
class(int8(1) * 2.5)
class([int8(1) 2.5])
class(['a' 66])
class({1})
class(@sin)
class(1:3 > 2)
class(single(1) * 2)
['a' 66 'c']
'a' == 'a'
'abc' == 'abd'
'a' + 0
double('hello')
['abc'; 'def'](2, :)
'abc'(end:-1:1)
single(0.5) == 0.5
double(single(0.1))
eps(1)
eps(1000)
realmin
floor(0.1 * 3 / 0.1)
0.3 - 0.1 * 3
sum(0.1 * ones(1, 10)) == 1
{A}(1, :) = []
A = {A}; A(A > 2) = 0; sum(A(:))
A = {A}; A(:, 1) = 7; trace(A)
A = {A}; A(2, 2) = 100; max(A(:))
A = zeros(2); A(3, 3) = 5; sum(A(:)) + numel(A)
x = 1:5; x([1 3]) = []; x(2)
x = 1:5; x(x > 2) = -1; sum(x)
x = 5; x(3) = 1; numel(x)
x = [3 1 2]; [~, i] = sort(x); i(1)
x.a.b = 3; x.a.b + 1
s = struct('a', {k}); s.a * 2
numel(fieldnames(struct('a', 1, 'b', 2)))
isfield(struct('a', 1), 'b')
c = {1, 'two', [3 4]}; numel(c)
c = {1, 'two', [3 4]}; c{3}(2)
c = {1, 2}; c{end + 1} = 5; numel(c)
iscell({1})
ischar('a')
isnumeric(5)
isreal(5)
isempty('')
isempty(zeros(0, 3))
islogical(true)
isequal([1 2], [1 2], [1 2])
isequal('a', 'a')
isrow([1 2])
isvector(5)
isscalar([1])
isspace('a b')
isletter('a1')
find({w} > 1, 1)
find({A} > 2)'
[r, c] = find([0 1; 1 0]); c'
find([0 0])
sort([3 NaN 1])
sort([3 1 2], 'descend')
max([1 2; 3 0])
max([4 4 1])
[m, i] = max([4 4 1]); i + 0
min([])
max({A}(:))
max(3, {w})
max([NaN NaN])
min([NaN 2])
unique([3 1 1 2])
[u, i, j] = unique([3 1 1 2]); j + 0
[u, i] = unique([3 1 1 2]); i + 0
cumsum({w})
cumprod([1 2 3 4])
prod({w})
mean([1 2; 3 4])(2)
median([1 2; 3 4])
median([3 1 2 10])
mode([1 1 2 2])
mode([3 1 2])
var([1 2 3 4], 1)
std([1 2; 3 5])
var([1 2; 3 5], 1, 2)
std(5)
range([1 5 3])
cov([1 2 3; 1 5 2])
cov([1 2 3])
corrcoef([1 2 3], [1 5 2])(1, 2)
interp1([1 2 3], [4 5 7], 1.5)
interp1([1 2 3], [4 5 7], [1 2.5])
interp1([1 2 3], [4 5 7], 4, 'linear', 'extrap')
interp1([1 2 3], [4 5 7], 2.5, 'previous')
interp1([1 2 4 5], [4 5 7 1], 3.3, 'spline')
interp1([1 2 4 5], [4 5 7 1], 3.3, 'pchip')
polyfit([1 2 3 4], [1 4 9 16], 2)
polyval([1 2 3], [0 1; 2 3])
polyval([], 3)
roots([0 0 1 -1])
sort(roots([1 0 -1 0]))
roots([5])
polyder([5])
polyder([1 2 3], [1 1])
polyint([3 2 1], 4)
conv([1 2], [1; 3])
deconv([1 3 5], [1 1])
filter(1, [1 -0.5], [1 1 1])
filter([1 1], 1, {A})
trapz({A})
trapz([0 1 3], [1 2 3])
cumtrapz([0 1 3], [1 2 3])
diff([1 4; 9 16])
diff([1 4; 9 16], 1, 2)
diff(5)
norm([3 4])
norm([1 2; 3 4], 2)
norm([])
norm([1 2 3], 1)
norm([1 2 3], 3)
det([])
inv(4)
rank(0)
rank([1 2; 2 4.0000001])
trace(5)
[1 2; 3 4] / [5 6; 7 8]
[1 2; 3 4; 5 6] \ [1; 2; 3]
[1 2 3; 4 5 6] \ [1; 2]
[2 0; 0 4] \ [2; 4]
pinv([1 2; 2 4])
expm(zeros(2))
2 .^ [1 2; 3 4]
[1 2; 3 4] ^ -1
[1 2; 3 4] ^ 0
[2 1; 1 2] ^ 2
eye(2, 3)
ones(2, 3)(end)
repmat([1 2; 3 4], 1, 2)
repmat('ab', 1, 3)
kron(eye(2), [1 2])
circshift([1 2; 3 4; 5 6], 1)
circshift([1 2 3 4], -1)
circshift([1 2; 3 4], 1, 2)
rot90([1 2; 3 4], 2)
rot90([1 2; 3 4], -1)
reshape(1:6, 2, 3)
reshape(1:6, [], 2)
reshape(1:6, 3, 2)'
permute(reshape(1:6, 1, 2, 3), [3 2 1])
cat(1, [1 2], [3 4])
cat(3, 1, 2)(2)
horzcat([1 2], 3)
vertcat(1, 2)
blkdiag(1, [2 3])
triu([1 2; 3 4], 1)
tril([1 2 3; 4 5 6; 7 8 9], 1)
diag([1 2; 3 4])'
diag([1 2], 1)
magic(5)
hilb(3)
vander([1 2 3])
linspace(0, 1, 1)
linspace(5, 1, 3)
logspace(1, 3, 3)
meshgrid([1 2])
sub2ind([3 4], [1 2], [2 3])
[r, c] = ind2sub([3 4], 7); c * 10 + r
accumarray([1 1; 2 2; 1 1], [1 2 3])
histc([1 2 2 3 5], 1:5)
nchoosek(5, 2)
nchoosek([1 2 3], 2)
factorial([0 1 5])
primes(1)
primes(13)
isprime([0 1 2 9 11])
factor(97)
gcd([12 18], 6)
lcm(4, 6)
sign([-2 0 3])
fix([-2.7 2.7])
round([-0.5 0.5 1.5 2.5])
mod([5 -5], [3 3])
rem([5 -5], 3)
mod(5, -3)
mod(-0.5, 1)
mod(3, 3)
mod(5, 2.5)
hypot(3e200, 4e200)
log1p(1e-15)
expm1(1e-15)
atan2(0, -1)
asin(0.5)
nthroot(-8, 3)
sec(1)
acosh(2)
log10(1000)
log2(10)
sqrt(16)
abs(-3:3)
cosd(90)
sind(180)
tand(45)
deg2rad(180)
cross([1 0 0], [0 1 0])
dot([1 2; 3 4], [1 2; 3 4])
any([0 0; 0 1])
all([1 1; 0 1])
any([0 0; 0 1](:))
xor([1 0], [1 1])
1 && 0 || 1
1 | 0 & 0
~0 == 1
1:3 > 2
3 == 3 == 1
ismember([1 5], [5 6])
ismember('a', 'abc')
ismember('ab', {'ab', 'c'})
union([1 2], [2 3])
intersect([1 2 3], [3 1])
setdiff([5 4 3 3], 4)
setdiff([1 2], [1 2])
fliplr([1 2 3])
flipud([1; 2])
flip([1 2; 3 4])
flip([1 2; 3 4], 2)
issorted([1 1 2])
nnz([1 0 2])
cummin([3 1 2])
bitshift(8, -1)
bitxor(5, 1)
bin2dec('1010')
hex2dec('ff')
str2double('3.5')
str2num('[1 2 3]')
strcmp({'a', 'b'}, 'a')
strcmpi('AB', 'ab')
strncmp('abc', 'abd', 2)
strfind('aaa', 'aa')
length('')
numel(num2str(pi))
numel(strsplit('a,b,c', ','))
cellfun(@(c) numel(c), {'ab', 'c', ''})
cellfun('isempty', {1, []})
cellfun(@isempty, {1, [], 'a'})
arrayfun(@(i) sum(1:i), 1:4)
sum(cellfun(@(x) x, {1, 2, 3}))
feval(@plus, 1, 2)
feval('max', [1 7 3])
fzero(@cos, [1 2])
fzero(@(x) x^3 - 2, 1)
integral(@(x) exp(-x.^2), -Inf, Inf)
quad(@(x) x.^2, 0, 1)
trapz(0:0.5:1, (0:0.5:1).^2)
squeeze(sum(ones(2, 3, 4), 1))
size(sum(ones(2, 3, 4), 3))
size(permute(ones(2, 3, 4), [3 1 2]))
numel(ones(2, 3, 4))
size(ones(2, 3), 3)
size(rand(3, 4)')
s = 0; for i = [1 2; 3 4], s = s * 10 + i(1); end; s + 0
s = 0; for i = 10:-3:1, s = s + i; end; s + 0
s = 0; for i = [], s = 1; end; s + 0
s = 0; for i = 1:10, if mod(i, 2), continue, end, if i > 6, break, end, s = s + i; end; s + 0
k = 0; while true, k = k + 1; if k > 4, break, end, end; k + 0
x = 10; x -= 3; x *= 2; x + 0
x = 1; x(2, 2) = 4; x + 0
try, error('a'); x = 1; catch, x = 2; end; x + 0
f = @(x) x.^2 + {k}; f(1:3)
a = 2; f = @(x) a * x; a = 100; f(3)
f = @() 42; f()
g = @(f, x) f(f(x)); g(@(t) t * 2, 3)
nnz(primes(100))
sum(1 ./ (1:10))
prod(1:5)
mean(magic(4)(:))
[1 2 3](2)
{4, 5}{2}
1e-3 * 1e3
0.1 * 3
1/3
realmax * 2 > realmax
NaN == NaN
isnan([1 NaN])
isinf([1 -Inf])
nnz(isnan([NaN NaN 1]))
[] == []
[1 2 3] == 2
ones(2, 2) + [1 2]
[1; 2] + [10 20]
[1 2 3] .* [1; 2]
num2str(1.23456789)
num2str(1e10)
num2str(123456.789)
num2str(-0.5)
num2str(1e-5)
num2str(1.5e-10)
num2str(100)
num2str(1e5)
num2str(123456789)
num2str(1234567890123)
num2str(99999.5)
num2str([1.5 2.5])
num2str(true)
num2str(pi, 8)
num2str(pi, '%10.4f')
num2str(NaN)
num2str(-Inf)
num2str('abc')
size(num2str([1 2; 3 4]))
num2str(0)
num2str(1/3)
num2str(2/3)
num2str(1000.5)
num2str(0.00001234)
mat2str([1.5 2; 3 4])
mat2str(pi)
mat2str(pi, 4)
mat2str([true false])
mat2str([1; 2])
mat2str(5)
mat2str([])
int2str(2.7)
int2str([1.2 2.8])
sprintf('%d', 3)
sprintf('%i', -3)
sprintf('%5d|', 42)
sprintf('%-5d|', 42)
sprintf('%05d', 42)
sprintf('%+d', 42)
sprintf('%.3f', 2/3)
sprintf('%8.3f', 2/3)
sprintf('%g', 0.0001)
sprintf('%g', 0.00001)
sprintf('%g', 123456)
sprintf('%g', 1234567)
sprintf('%g', 1/3)
sprintf('%.10g', 1/3)
sprintf('%G', 1e-10)
sprintf('%E', 1.5)
sprintf('%o', 8)
sprintf('%X', 255)
sprintf('%c', 72, 105)
sprintf('%c', 'hi')
sprintf('%s', 65)
sprintf('%s and %s', 'a', 'b')
sprintf('%d %s;', 1, 'a', 2, 'b')
sprintf('%d%%', 50)
sprintf('%d', [])
sprintf('hello')
sprintf('%d\n', 1)
sprintf('%5s|', 'ab')
sprintf('%-5s|', 'ab')
sprintf('%.2s', 'abc')
sprintf('%*d', 5, 3)
sprintf('%d', int8(5))
sprintf('%f', 1)
sprintf('%d', true)
sprintf('%d', 1e10)
sprintf('%d', NaN)
sprintf('%f', Inf)
sprintf('%x', 3.5)
sprintf('%d, ', [1.5 2])
strrep('aaa', 'aa', 'b')
lower('ABC')
strtrim(sprintf(' a '))
strcat('a', 'b', 'c')
strcat('a ', 'b')
strcat({'a '}, 'b'){1}
strjoin({'a', 'b', 'c'})
strjoin(strsplit('a b c'), '-')
strsplit('a,,b', ','){2}
dec2bin(5, 8)
dec2bin(0)
dec2hex(10, 4)
dec2base(255, 16)
upper({'a', 'b'}){2}
blanks(3)
['x' blanks(2) 'y']
deblank('ab  ')
substr('hello', 2, 3)
char('a' + 1)
char({'a', 'bcd'})(1, :)
['abc'](2)
repmat('-', 1, 5)
toupper('a')
num2str(12345.678)
num2str(0.1 + 0.2, 17)
disp(5)
'''.strip().split('\n')

def grid(v):
    """One number, a row and a matrix all as rows; a text stays. An empty thing is []."""
    if isinstance(v, str) or not isinstance(v, list) and not isinstance(v, (Num, bool, Sym)):
        return v
    if not isinstance(v, list):
        return [[v]]
    if v and not any(isinstance(e, list) for e in v):
        return [v] if not any(isinstance(e, str) for e in v) else v
    return [] if not any(e != [] for e in v) else v

# Octave goes its own way here. In MATLAB a number that is not whole goes through %d and %x as %e.
BY_MATLAB = {"sprintf('%d', 1.5)": '1.500000e+00', "sprintf('%x', 3.5)": '3.500000e+00', "sprintf('%d, ', [1.5 2])": '1.500000e+00, 2, '}

def steps(code):
    """The statements of a program, cut at each ; that stands in no bracket and no text."""
    out, depth, quote, last = [''], 0, False, ' '
    for c in code:
        if c == "'" and (quote or not re.match(r"[\w)\]}'.]", last)):
            quote = not quote
        elif not quote:
            depth += (c in '([{') - (c in ')]}')
        if c == ';' and not depth and not quote:
            out.append('')
        else:
            out[-1] += c
        last = c
    return [e.strip() for e in out]

def words_come(code):
    """Whether the program ends in a text."""
    return code == 'y' or re.match(r"(num2str|mat2str|int2str|strrep|upper|lower|toupper|\['|strtrim|fliplr\('|dec2|sprintf|strjoin|strcat|strsplit\('a,,|deblank|blanks|func2str|substr|repmat\('|char|class|regexprep|disp|'abc'\(end)", code) is not None and ' == ' not in code

@kind
def programs(r):
    """Three of the list at a time, one after another, so that a long run asks each of them."""
    for _ in range(3):
        programs.at = (getattr(programs, 'at', None) or r.randrange(len(MATLAB))) + 1
        line, n, m = MATLAB[programs.at % len(MATLAB)], r.randint(3, 6), r.choice([2, 3, 4])
        plain = lambda a: M(a).replace(', ', ' ')
        fill = {'A': plain(mild(r, m) if '\\' in line else mat(r, m, style='small')), 'B': plain(mat(r, m, style='small')), 'C': plain([[r.randint(1, 6) for _ in range(m)] for _ in range(m)]), 'R': plain(mild(r, m)),
                'S': plain(mat(r, m, style='symmetric')), 'v': '[' + '; '.join(map(str, vec(r, m))) + ']', 'w': plain([vec(r, n)]), 'u': plain([vec(r, n)]), 'n': n, 'm': m, 'k': r.randint(1, 7)}
        code = re.sub(r'\{([ABCRSvwunmk])\}', lambda g: str(fill[g[1]]), line)
        *before, last = steps(code)
        name = re.fullmatch('[a-zA-Z]', last)
        ask = text(code)[:-1] + f', "{last}"]' if name else text(code)
        last = last if last[0] in '[{' and ' = ' in last else f'({last})'
        if words_come(steps(code)[-1]):
            yield Case(ask, constant(BY_MATLAB[code]) if code in BY_MATLAB else octave(last, setup='; '.join(before)), 'text', 'array programs, texts')
        else:
            yield Case(ask, octave(last, setup='; '.join(before), matrix=True, post=grid), 'list', 'array programs', prepare=grid, abs=1e-9)
