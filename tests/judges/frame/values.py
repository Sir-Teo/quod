"""Values: what Quod or a judge answered, read into one form.

  Num            a number: exact, or a middle with an error bound; real or complex
  Sym, Call      a name, and a function of something: Call('Sin', (Sym('x'),))
  list           a list; a matrix is a list of rows
  bool, str      true or false, and a text

read(text, dialect) makes these from the text of a program, write(value, dialect) goes back.
Arithmetic with rational numbers is done on reading, exactly; everything else stays as it was.
"""
import re, sys
from fractions import Fraction as Q
from .names import READ, WRITE

sys.set_int_max_str_digits(0)

class Unreadable(Exception):
    """The answer cannot be read or evaluated, so nothing can be said about it."""

class Num:
    """re + im*I. `ere` and `eim` bound the error. `dec`: it was written as a decimal. `ulp`: one unit in its last digit."""
    __slots__ = ('re', 'im', 'ere', 'eim', 'dec', 'ulp')

    def __init__(self, re, im=0, ere=0, eim=0, dec=False, ulp=0):
        self.re, self.im, self.ere, self.eim, self.dec, self.ulp = Q(re), Q(im), Q(ere), Q(eim), dec, Q(ulp)

    def size(self):
        return max(abs(self.re), abs(self.im))

    def __eq__(self, o):
        return isinstance(o, Num) and all(getattr(self, k) == getattr(o, k) for k in self.__slots__)

    __hash__ = None

    def __repr__(self):
        return f'Num({show(self)})'

class Sym:
    def __init__(self, name):
        self.name = name

    def __eq__(self, o):
        return isinstance(o, Sym) and o.name == self.name

    __hash__ = None

    def __repr__(self):
        return self.name

class Call:
    def __init__(self, head, args):
        self.head, self.args = head, tuple(args)

    def __eq__(self, o):
        return isinstance(o, Call) and (o.head, o.args) == (self.head, self.args)

    __hash__ = None

    def __repr__(self):
        return f'{self.head}[{", ".join(map(repr, self.args))}]'

SPECIAL = {'Infinity', '-Infinity', 'ComplexInfinity', 'Indeterminate'}

def value(x):
    """A Python number, list or text as a value. A float is a decimal, and int and Fraction are exact."""
    if isinstance(x, (bool, str, Num, Sym, Call)):
        return x
    if isinstance(x, (int, Q)):
        return Num(x)
    if isinstance(x, float):
        return Num(Q(x), dec=True)
    if isinstance(x, complex):
        return Num(Q(x.real), Q(x.imag), dec=True)
    if isinstance(x, (list, tuple)):
        return [value(e) for e in x]
    raise TypeError(f'no value: {x!r}')

# ---- building, with exact arithmetic where it is possible

def add(a, b):
    if isinstance(a, Num) and isinstance(b, Num):
        return Num(a.re + b.re, a.im + b.im, a.ere + b.ere, a.eim + b.eim, a.dec or b.dec, max(a.ulp, b.ulp))
    return Call('Plus', (a, b))

def mul(a, b):
    if isinstance(a, Num) and isinstance(b, Num):
        def err(p, ep, q, eq):
            return abs(p) * eq + abs(q) * ep + ep * eq
        return Num(a.re * b.re - a.im * b.im, a.re * b.im + a.im * b.re,
                   err(a.re, a.ere, b.re, b.ere) + err(a.im, a.eim, b.im, b.eim), err(a.re, a.ere, b.im, b.eim) + err(a.im, a.eim, b.re, b.ere),
                   a.dec or b.dec, max(a.ulp * b.size(), b.ulp * a.size()))
    if isinstance(b, Sym) and isinstance(a, Num) and b.name in SPECIAL and a.im == 0 and a.re != 0:
        flip = {'Infinity': '-Infinity', '-Infinity': 'Infinity'}
        return Sym(flip.get(b.name, b.name)) if a.re < 0 else b
    return Call('Times', (a, b))

def power(a, b):
    if isinstance(a, Num) and isinstance(b, Num) and b.im == 0 and b.re.denominator == 1 and not b.dec:
        n, simple = int(b.re), not a.dec
        bits = max(a.re.numerator.bit_length(), a.re.denominator.bit_length(), a.im.numerator.bit_length(), a.im.denominator.bit_length())
        if simple and abs(n) * bits < 400000 and (n >= 0 or a.size() != 0):
            if a.im == 0:
                return Num(a.re ** n)
            if abs(n) <= 64:
                out, base = Num(1), a if n >= 0 else inverse(a)
                for _ in range(abs(n)):
                    out = mul(out, base)
                return out
        if n == -1 and a.dec and a.im == 0 and abs(a.re) > a.ere:
            return Num(1 / a.re, 0, a.ere / (abs(a.re) * (abs(a.re) - a.ere)), 0, True, a.ulp / a.re ** 2)
        if n == 0 and simple and a.size() != 0:
            return Num(1)
    return Call('Power', (a, b))

def inverse(a):
    d = a.re ** 2 + a.im ** 2
    return Num(a.re / d, -a.im / d)

def neg(a):
    return mul(Num(-1), a)

# ---- reading

TOKEN = {
    False: re.compile(r'\s*(?:(?P<num>(?:\d+\.?\d*|\.\d+)(?:[eEbBdD][+-]?\d+)?)|(?P<str>"(?:[^"\\]|\\.)*"|\'[^\']*\')|(?P<name>%?[A-Za-z_$][\w$]*(?:\.[A-Za-z_]\w*)*)|(?P<op>\*\*|->|==|!=|<=|>=|<>|&&|\|\||[-+*/^()\[\]{},;<>=!~]))'),
    True: re.compile(r'\s*(?:(?P<num>(?:\d+\.?\d*|\.\d+)(?:\*\^[+-]?\d+)?)|(?P<str>"(?:[^"\\]|\\.)*")|(?P<name>[A-Za-z$\u0370-\u03ff][\w$]*)|(?P<op>->|==|!=|<=|>=|&&|\|\||[-+*/^()\[\]{},<>!\']))'),
}
RELATIONS = {'==': 'Equal', '!=': 'Unequal', '<>': 'Unequal', '<': 'Less', '<=': 'LessEqual', '>': 'Greater', '>=': 'GreaterEqual'}

def literal(text, half=False):
    m = re.fullmatch(r'(\d*)(\.?)(\d*)(?:(?:\*\^|[eEbBdD])([+-]?\d+))?', text)
    whole, point, part, exp = m.groups()
    shift = int(exp or 0) - len(part)
    if abs(shift) > 200000:
        raise Unreadable('a number of this size')
    v = Q(int((whole + part) or 0)) * Q(10) ** shift
    if not point and exp is None:
        return Num(v)
    return Num(v, 0, Q(10) ** shift / 2 if half else 0, 0, True, Q(10) ** shift)

class Reader:
    def __init__(self, text, dialect, half=False):
        self.half = half
        self.d, self.quod, self.toks, self.i = dialect, dialect == 'quod', [], 0
        if dialect == 'gp':
            text = re.sub(r'(?<=\d) E(?=[-+]?\d)', 'E', text)
        pos, rx, text = 0, TOKEN[self.quod], text.rstrip()
        while pos < len(text):
            m = rx.match(text, pos)
            if not m:
                raise Unreadable(f'sign "{text[pos:pos + 12].strip()}" is not read')
            self.toks.append((m.lastgroup, m.group(m.lastgroup)))
            pos = m.end()

    def peek(self, *ops):
        k, t = self.toks[self.i] if self.i < len(self.toks) else (None, None)
        return (k in ('op', 'name') and t in ops) if ops else (k, t)

    def take(self, *ops):
        if self.peek(*ops):
            self.i += 1
            return self.toks[self.i - 1][1]
        return None

    def need(self, op):
        if not self.take(op):
            raise Unreadable(f'"{op}" expected, "{self.peek()[1]}" found')

    def all(self):
        v = self.rule()
        if self.i < len(self.toks):
            raise Unreadable(f'"{self.peek()[1]}" is left over')
        return v

    def rule(self):
        a = self.either()
        if self.take('->') or (not self.quod and self.take('=')):
            return Call('Rule', (a, self.rule()))
        return a

    def chain(self, head, part, *ops):
        a = [part()]
        while self.take(*ops):
            a.append(part())
        return Call(head, a) if len(a) > 1 else a[0]

    def either(self):
        return self.chain('Or', self.both, '||', *(() if self.quod else ('or',)))

    def both(self):
        return self.chain('And', self.negated, '&&', *(() if self.quod else ('and',)))

    def negated(self):
        if self.take('!', *(() if self.quod else ('not',))):
            return Call('Not', (self.negated(),))
        a, parts = self.sum(), []
        while (op := self.take(*RELATIONS)):
            b = self.sum()
            parts.append(Call(RELATIONS[op], (a, b)))
            a = b
        return a if not parts else parts[0] if len(parts) == 1 else Call('And', parts)

    def sum(self):
        a = self.product()
        while (op := self.take('+', '-')):
            b = self.product()
            a = add(a, b if op == '+' else neg(b))
        return a

    def product(self):
        a = self.unary()
        while (op := self.take('*', '/')):
            b = self.unary()
            if op == '*':
                a = mul(a, b)
            elif isinstance(b, Num) and not b.dec and b.size() != 0:
                a = mul(a, inverse(b))
            else:
                a = mul(a, power(b, Num(-1)))
        return a

    def unary(self):
        if self.take('-'):
            return neg(self.unary())
        if self.take('+'):
            return self.unary()
        a = self.postfix()
        if self.take('^', '**'):
            return power(a, self.unary())
        return a

    def postfix(self):
        a = self.atom()
        while True:
            if self.peek('!'):
                self.i += 1
                a = Call('Factorial', (a,))
            elif not self.quod and self.take('~'):  # PARI writes a column as a row with this sign
                pass
            else:
                return a

    def items(self, end):
        out, rows = [], []
        while not self.take(end):
            out.append(self.rule())
            if self.take(';'):
                rows.append(out)
                out = []
            elif not self.peek(end):
                self.need(',')
        return rows + [out] if rows else out

    def atom(self):
        kind, t = self.peek()
        self.i += 1
        if kind == 'num':
            return literal(t, self.half)
        if kind == 'str':
            return re.sub(r'\\(.)', r'\1', t[1:-1])
        if kind == 'name':
            primes = ''
            while self.quod and self.peek("'"):  # y'[x]
                self.i += 1
                primes += "'"
            if self.take('[' if self.quod else '('):
                return self.call(t + primes, self.items(']' if self.quod else ')'))
            return self.name(t)
        if t == '(':
            a = self.items(')')
            return a[0] if len(a) == 1 else a
        if t in ('{', '['):
            return self.items('}' if t == '{' else ']')
        raise Unreadable('the answer ends too early' if t is None else f'"{t}" is out of place')

    def name(self, t):
        if t in ('True', 'true', 'TRUE'):
            return True
        if t in ('False', 'false', 'FALSE'):
            return False
        t = READ[self.d].get(t, t)
        if t == 'minf':
            return Sym('-Infinity')
        return Num(0, 1) if t == 'I' else Sym(t)

    def call(self, t, args):
        if self.d == 'gap' and t == 'E' and len(args) == 1:
            n = int(args[0].re)
            return Num(0, 1) if n == 4 else Call('Exp', (mul(Num(0, Q(2, n)), Sym('Pi')),))
        if t in ('Matrix', 'matrix', 'List', 'array', 'ImmutableDenseMatrix'):
            return args[0] if len(args) == 1 and t != 'matrix' else args
        if t in ('Rational',) and len(args) == 2:
            return mul(args[0], inverse(args[1]))
        if t == 'Integer' or t == 'Float':
            return args[0]
        if t in ('log10', 'log2'):
            return Call('Log', (Num(10 if t == 'log10' else 2), args[0]))
        if self.d == 'sympy' and t == 'log' and len(args) == 2:
            args = args[::-1]
        if self.d == 'sympy' and t in ('Eq', 'Ne', 'Or', 'And', 'Not'):
            return Call({'Eq': 'Equal', 'Ne': 'Unequal'}.get(t, t), args)
        return Call(READ[self.d].get(t, t), args)

def read(text, dialect='quod', half=False):
    """`half`: a decimal is meant to be right in every digit, so its error is half a unit in the last one."""
    return Reader(text, dialect, half).all()

# ---- writing

def decimal(v, digits=20):
    """A fraction as a short decimal text, for people to read."""
    if v == 0:
        return '0'
    sign, v = '-' if v < 0 else '', abs(v)
    e = len(str(v.numerator)) - len(str(v.denominator))
    if v < Q(10) ** e:
        e -= 1
    m = str(round(v / Q(10) ** (e - digits + 1)))
    if len(m) > digits:
        m, e = m[:digits], e + 1
    m = m.rstrip('0') or '0'
    if -5 <= e < digits:
        s = '0.' + '0' * (-e - 1) + m if e < 0 else m.ljust(e + 1, '0')[:e + 1] + ('.' + m[e + 1:] if len(m) > e + 1 else '')
        return sign + s
    return f'{sign}{m[0]}.{m[1:] or 0}e{e}'

def show(v):
    """A value for the report."""
    if isinstance(v, Num):
        if v.ere or v.eim or v.dec:
            err = f' (error at most {decimal(max(v.ere, v.eim), 2)})' if v.ere or v.eim else ''
            return decimal(v.re, 25) + (f' + {decimal(v.im, 25)}*I' if v.im else '') + err
        return write(v, 'quod') if v.im else str(v.re)
    if isinstance(v, list):
        return '{' + ', '.join(map(show, v)) + '}'
    if v is None:
        return 'no answer'
    try:
        return write(v, 'quod')
    except Unreadable:
        return repr(v)

OPERATORS = {'Equal': '==', 'Unequal': '!=', 'Less': '<', 'LessEqual': '<=', 'Greater': '>', 'GreaterEqual': '>='}

def write(v, d='quod'):
    """A value, or a text in Quod's language, in the language of a judge."""
    if d not in WRITE:
        raise ValueError(f'no language {d}')
    names = WRITE[d]
    if isinstance(v, (int, float, complex, Q, tuple)) and not isinstance(v, bool):
        v = value(v)
    if isinstance(v, bool):
        return {'gp': str(int(v)), 'r': str(v).upper(), 'octave': str(v).lower(), 'maxima': str(v).lower(), 'gap': str(v).lower()}.get(d, str(v))
    if isinstance(v, str):
        return '"' + v.replace('\\', '\\\\').replace('"', '\\"') + '"'
    if isinstance(v, Num):
        def real(q, dec):
            if dec and d == 'quod':
                return re.sub('e', '*^', decimal(q, 40))
            if dec:
                return f'({decimal(q, 40)})'
            if q.denominator == 1:
                return str(q.numerator) if q >= 0 else f'({q.numerator})'
            return f'Rational({q.numerator},{q.denominator})' if d == 'sympy' else f'({q.numerator}/{q.denominator})'
        if v.im == 0:
            return real(v.re, v.dec)
        unit = {'quod': 'I', 'gap': 'E(4)'}.get(d) or names['I']
        return f'({real(v.re, v.dec)}+{real(v.im, v.dec)}*{unit})'
    if isinstance(v, Sym):
        if v.name == '-Infinity':
            return f'(-{names.get("Infinity", "Infinity") if d != "quod" else "Infinity"})'
        if d == 'quod':
            return v.name
        if v.name in names:
            return names[v.name]
        if v.name[0].isupper() and (v.name in SPECIAL or v.name in WRITE['sympy'] or v.name in WRITE['maxima']):
            raise Unreadable(f'{d} has no {v.name}')
        return v.name
    if isinstance(v, list):
        parts = [write(e, d) for e in v]
        table = v and all(isinstance(r, list) and r and len(r) == len(v[0]) and not any(isinstance(e, list) for e in r) for r in v)
        if d == 'quod':
            return '{' + ', '.join(parts) + '}'
        if table:
            rows = [[write(e, d) for e in r] for r in v]
            if d in ('gp', 'octave'):
                return '[' + ';'.join(','.join(r) for r in rows) + ']'
            if d == 'r':
                return f'matrix(c({",".join(e for r in rows for e in r)}),nrow={len(rows)},byrow=TRUE)'
            if d == 'maxima':
                return 'matrix(' + ','.join('[' + ','.join(r) + ']' for r in rows) + ')'
            body = '[' + ','.join('[' + ','.join(r) + ']' for r in rows) + ']'
            return {'sympy': f'Matrix({body})', 'python': f'np.array({body})'}.get(d, body)
        if d == 'octave' and any(isinstance(e, list) for e in v):
            return '{' + ','.join(parts) + '}'
        if d == 'r':
            return ('list(' if any(isinstance(e, list) for e in v) else 'c(') + ','.join(parts) + ')'
        return '[' + ','.join(parts) + ']'
    h, a = v.head, v.args
    if h in ('Plus', 'Times') and a:
        return '(' + ('+' if h == 'Plus' else '*').join(write(e, d) for e in a) + ')'
    if h == 'Power' and len(a) == 2:
        if d not in ('quod', 'gap') and isinstance(a[0], Sym) and a[0].name == 'E':
            return write(Call('Exp', a[1:]), d)
        return f'({write(a[0], d)}{"**" if d in ("sympy", "python") else "^"}{write(a[1], d)})'
    if h in OPERATORS and len(a) == 2:
        op = {('maxima', 'Equal'): '=', ('maxima', 'Unequal'): '#', ('gap', 'Equal'): '=', ('gap', 'Unequal'): '<>'}.get((d, h), OPERATORS[h])
        if d == 'sympy' and h in ('Equal', 'Unequal'):
            return f'{"Eq" if h == "Equal" else "Ne"}({write(a[0], d)},{write(a[1], d)})'
        return f'({write(a[0], d)} {op} {write(a[1], d)})'
    if h in ('And', 'Or'):
        word = {'maxima': (' and ', ' or '), 'gap': (' and ', ' or '), 'sympy': (' & ', ' | '), 'python': (' and ', ' or ')}.get(d, ('&&', '||'))
        return '(' + word[h == 'Or'].join(write(e, d) for e in a) + ')'
    if h == 'Rule' and d == 'quod':
        return f'{write(a[0], d)} -> {write(a[1], d)}'
    args = [write(e, d) for e in a]
    if d == 'quod':
        return f'{h}[{", ".join(args)}]'
    if h == 'Log' and len(a) == 2:
        return f'({write(Call("Log", a[1:]), d)}/{write(Call("Log", a[:1]), d)})'
    if h not in names:
        if h[0].islower():
            return f'{h}({",".join(args)})'
        raise Unreadable(f'{d} has no {h}')
    if h == 'Gamma' and len(a) == 2:
        two = {'gp': 'incgam', 'maxima': 'gamma_incomplete', 'sympy': 'uppergamma'}.get(d)
        if not two:
            raise Unreadable(f'{d} has no Gamma of two arguments')
        return f'{two}({",".join(args)})'
    t = names[h]
    return '(' + t.format(*args) + ')' if '{' in t else f'{t}({",".join(args)})'

def to(x, dialect):
    """`to('Sin[x]^2/3', 'gp')`: a text in Quod's language, or a value, written for a judge."""
    return write(read(x) if isinstance(x, str) else x, dialect)

# ---- small tools for fields

def subs(v, table):
    """Put values in place of names or calls: subs(v, {'C[1]': '3/7'})."""
    pairs = [(read(k), read(e) if isinstance(e, str) else value(e)) for k, e in table.items()]
    def go(e):
        for k, new in pairs:
            if type(e) is type(k) and e == k:
                return new
        if isinstance(e, list):
            return [go(a) for a in e]
        if isinstance(e, Call):
            args = [go(a) for a in e.args]
            if e.head in ('Plus', 'Times') and args:
                out = args[0]
                for a in args[1:]:
                    out = (add if e.head == 'Plus' else mul)(out, a)
                return out
            return power(*args) if e.head == 'Power' and len(args) == 2 else Call(e.head, args)
        return e
    return go(v)

def solutions(v):
    """{{x -> 1}, {x -> 2}} becomes {1, 2}; with several names each solution is a list, sorted by name."""
    def one(s):
        s = s if isinstance(s, list) else [s]
        if not s or not all(isinstance(r, Call) and r.head == 'Rule' for r in s):
            raise Unreadable('this is no list of solutions')
        s = sorted(s, key=lambda r: write(r.args[0], 'quod'))
        return s[0].args[1] if len(s) == 1 else [r.args[1] for r in s]
    if not isinstance(v, list):
        raise Unreadable('this is no list of solutions')
    return [one(s) for s in v]

def only(v):
    """The right side of the only solution: {{y[x] -> e}} becomes e."""
    s = solutions(v)
    if len(s) != 1:
        raise Unreadable(f'{len(s)} solutions where one was expected')
    return s[0]
