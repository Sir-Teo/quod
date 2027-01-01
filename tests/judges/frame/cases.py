"""A case is one question with its judges. `settle` asks everybody and gives the verdict."""
from fractions import Fraction as Q
from .compare import KINDS, Result, Side, compare, has_decimal
from .drivers import Failed, Judge, Missing
from .values import SPECIAL, Call, Num, Sym, Unreadable, read, show, solutions

VERDICTS = ('agree', 'quod-refused', 'disagree', 'judges-disagree', 'not-comparable', 'skipped')

class Case:
    def __init__(self, ask, judges, kind='number', tag='', *, page=False, part='value', prepare=None, reading=None, exact=False, rel=1e-10, abs=0,
                 digits=None, vars=None, points=None, multiplicity=True, check=None, timeout=30):
        """ask: the question for Quod, one line.
        judges: one or several. A function in place of a judge gets Quod's value and returns a judge (for the kind `holds`).
        kind: number, list, set, bool, text, function, upto-constant, span, directions, digits, contains, holds, check.
        tag: a short name; the table has a line for each.
        page: ask the answer page instead of `--batch`. part: 'value', 'decimal', or the number of a line of the page.
        prepare: a function that brings Quod's value into the form of the judges. For `set`, {{x -> 1}, ..} becomes {1, ..} by itself.
        reading: what Quod must say it read, word for word.
        exact: a decimal is not accepted. rel, abs: see compare.py. digits: how many digits were asked for.
        vars: {'x': (low, high)} or {'n': range(1, 20)}, where formulas are compared; points: the points themselves.
        check: for the kind `check`, a function of both values that returns True, False or (False, 'why')."""
        if kind not in KINDS:
            raise ValueError(f'no kind {kind}')
        if kind == 'check' and not check:
            raise ValueError('the kind check needs check=')
        self.ask, self.judges, self.kind, self.tag = ask, judges if isinstance(judges, (list, tuple)) else [judges], kind, tag or kind
        self.page, self.part, self.prepare, self.reading, self.exact, self.timeout = page, part, prepare, reading, exact, timeout
        self.rel, self.abs, self.digits, self.multiplicity, self.check = Q(rel), Q(abs), digits, multiplicity, check
        self.vars, self.points, self.known = vars or {'x': (Q(1, 10), Q(3))}, points, {}

    def quod_side(self, answer):
        """Quod's answer as a value, or Unreadable."""
        t = answer.text if self.part == 'value' else answer.decimal if self.part == 'decimal' else answer.lines[self.part] if self.part < len(answer.lines) else None
        if t is None:
            raise Unreadable(f'the answer has no {self.part}')
        if self.kind == 'text':
            try:
                v = read(t)
            except Unreadable:
                v = t
        else:
            v = read(t, half=self.kind == 'digits' or answer.grade == 'certified' or self.part == 'decimal')
        if self.kind == 'set' and isinstance(v, list) and v and all(isinstance(s, list) and s and all(isinstance(r, Call) and r.head == 'Rule' for r in s) for s in v):
            v = solutions(v)
        return self.prepare(v) if self.prepare else v

    def judge_side(self, i, v):
        """What judge i says: (name, Side) or (name, the error). Asked once, unless the judge tests Quod's answer."""
        j = self.judges[i]
        if callable(j):
            try:
                j = j(v)
            except (Unreadable, TypeError, AttributeError, IndexError) as e:
                return 'judge', Unreadable(f'the question for the judge was not made: {e}')
        elif i in self.known:
            return self.known[i]
        try:
            got = Side(j.run(), Q(10) ** -j.digits)
            if j.digits <= 15 and too_small(got.v):
                raise Failed('below the range of machine numbers, where digits are lost')
        except (Missing, Failed, Unreadable) as e:
            got = e
        except Exception as e:  # a fault in `post`
            got = Unreadable(f'{type(e).__name__}: {e}')
        if j is self.judges[i]:
            self.known[i] = (j.name, got)
        return j.name, got

class Row:
    def __init__(self, case, answer, verdict, why='', judges='', coarse=False, skipped=(), value=None):
        self.case, self.answer, self.verdict, self.why, self.judges = case, answer, verdict, why, judges
        self.coarse, self.skipped, self.value = coarse, list(skipped), value

def too_small(v):
    return isinstance(v, Num) and v.dec and 0 < v.size() < Q(23, 10) * Q(10) ** -308

def without_number(text):
    """A function or name left in the answer to N[..], or None. Rules, lists and the signs of arithmetic are no such thing."""
    def go(v):
        if isinstance(v, list):
            return next(filter(None, map(go, v)), None)
        if isinstance(v, Call) and v.head in ('Rule', 'Equal'):
            return go(v.args[1])
        if isinstance(v, Call):
            return None if v.head in ('Quantity', 'Interval', 'Around', 'Findings', 'Piecewise') else show(v)[:80]
        return v.name if isinstance(v, Sym) and v.name not in SPECIAL else None
    try:
        return go(read(text))
    except Unreadable:
        return None

def settle(case, quod):
    a = quod.ask(case.ask, case.page, case.timeout)
    if a.crash:
        return Row(case, a, 'disagree', 'Quod stopped: ' + a.words)
    if (why := a.refused()):
        return Row(case, a, 'quod-refused', why)
    if case.reading is not None and case.reading.split() != a.reading.split():
        return Row(case, a, 'disagree', f'read as "{a.reading}" instead of "{case.reading}"')
    if case.kind in ('number', 'digits', 'list', 'set') and case.ask.startswith('N[') and (left := without_number(a.text)):
        # the frame could work such a formula out by itself, and would count that as Quod's answer
        why = f'N gave no number: {left} is still there'
        return Row(case, a, 'disagree' if a.grade in ('proved', 'exact', 'certified') else 'quod-refused', f'{why}, graded {a.grade}')
    try:
        v = case.quod_side(a)
    except Unreadable as e:
        return Row(case, a, 'not-comparable', f'Quod\'s answer is not read: {e}')
    except Exception as e:  # a fault in `prepare`
        return Row(case, a, 'not-comparable', f'prepare: {type(e).__name__}: {e}')
    return weigh(case, a, v)

def weigh(case, a, v):
    """The verdict for a value of Quod."""
    if case.exact and has_decimal(v):
        return Row(case, a, 'disagree', 'a decimal where an exact value was asked for', value=v)
    said, skipped = [], []
    for i in range(len(case.judges)):
        name, got = case.judge_side(i, v)
        if isinstance(got, Missing):
            skipped.append(name)
        elif isinstance(got, Exception):
            said.append((name, None, Result(None, str(got))))
        else:
            try:
                said.append((name, got, compare(case, Side(v, case.rel), got)))
            except Missing:
                skipped.append(f'mpmath, for {name}')
    judges = ' ;; '.join(f'{n}: {show(s.v) if s else r.why}' for n, s, r in said)
    yes, no = ([t for t in said if t[2].ok is w] for w in (True, False))
    why = ' ;; '.join(f'{n}: {r.why}' for n, _, r in said if r.ok is not True)
    row = lambda verdict, coarse=False: Row(case, a, verdict, why, judges, coarse, skipped, v)  # noqa: E731
    if not said:
        return row('skipped')
    if yes and no:
        return row('judges-disagree')
    if yes:
        return row('agree', all(r.coarse for _, _, r in yes))
    if no:
        if case.kind not in ('holds', 'check', 'contains'):
            for i, (_, s, _) in enumerate(no):
                if any(compare(case, s, t[1]).ok is False for t in no[:i]):
                    return row('judges-disagree')
        return row('disagree')
    return row('not-comparable')

def mutants(v):
    """Wrong answers made from a right one: one number, truth or text changed a little, or one element lost."""
    if isinstance(v, bool):
        yield not v
    elif isinstance(v, Num):
        if v.dec:
            by = v.ulp * Q(3, 2) if v.ere else max(abs(v.re), abs(v.im)) / 10 ** 6 or Q(1, 10 ** 6)
        else:
            by = 1
        yield Num(v.re + by, v.im, v.ere, v.eim, v.dec, v.ulp)
    elif isinstance(v, str):
        yield v + 'x'
    elif isinstance(v, Sym) and v.name in ('Infinity', '-Infinity'):
        yield Sym('-Infinity' if v.name == 'Infinity' else 'Infinity')
    elif isinstance(v, list):
        if v:
            yield v[:-1]
        for i, e in enumerate(v):
            for m in mutants(e):
                yield v[:i] + [m] + v[i + 1:]
    elif isinstance(v, Call):
        for i, e in enumerate(v.args):
            for m in mutants(e):
                yield Call(v.head, v.args[:i] + (m,) + v.args[i + 1:])
