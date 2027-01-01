"""A small field that shows each way of asking. Copy it to begin a new one."""
from fractions import Fraction
from frame import *

def cases(r, count):
    """`r` is seeded; `count` is how many of each kind."""
    for _ in range(count):
        a, b, c = r.randint(1, 9), r.randint(2, 9), r.randint(-9, 9)

        # An exact number, by two judges that know nothing of each other.
        q = f'Sum[k^{b}, {{k, 1, {a * 10}}}]'
        yield Case(q, [gp(f'sum(k=1,{a * 10},k^{b})'), python(f'sum(k**{b} for k in range(1,{a * 10 + 1}))')], 'number', 'sum', exact=True)

        # Every digit that stands there. Write a formula once and let `to` put it into the judge's language.
        f = f'Sin[{a}/{b}] + Log[{b}]'
        yield Case(f'N[{f}, 30]', gp(to(f, 'gp')), 'digits', 'digits', digits=30)

        # A list in its order; `value` and `to` write numbers and matrices for everybody.
        m = [[r.randint(-5, 5) for _ in range(3)] for _ in range(3)]
        yield Case(f'Dot[{to(value(m), "quod")}, {{1, 2, {c}}}]', octave(f'{to(value(m), "octave")}*[1;2;{c}]'), 'list', 'matrix times vector')

        # Solutions in any order. The roots are known, for the equation was made of them.
        roots = [Fraction(r.randint(-9, 9), r.randint(1, 4)) for _ in range(3)]
        p = '*'.join(f'(x - ({w}))' for w in roots)
        yield Case(f'Solve[Expand[{p}] == 0, x]', [constant(roots), gp(f'polroots({p})', digits=8)], 'set', 'roots', multiplicity=False, abs=1e-9)

        # A formula: equal at ten points of the range, at 50 digits.
        g = f'x^{b}*Exp[-{a}*x]'
        yield Case(f'D[{g}, x]', maxima(f'diff({to(g, "maxima")},x)'), 'function', 'derivative', vars={'x': (0, 2)})

        # An antiderivative, by a judge that only integrates numbers: its values at the points.
        g, where = f'x^{a % 3 + 1}*Cos[{b}*x]', ['1/4', '1/2', '1', '3/2', '2']
        yield Case(f'Integrate[{g}, x]', gp(f'vector({len(where)},i,intnum(x=0,[{",".join(where)}][i],{to(g, "gp")}))'), 'upto-constant', 'integral', points=where)

        # The judge tests Quod's own answer.
        g = f'Integrate[x/(x^2 + {b}), x]'
        yield Case(g, lambda v, b=b: sympy(f'simplify(diff({to(v, "sympy")}, x) - x/(x**2 + {b})) == 0'), 'holds', 'integral, derived')

        # Words, on the answer page. Octave and R take the sample's deviation here, and so does Quod.
        data = [r.randint(1, 30) for _ in range(5)]
        words = ', '.join(map(str, data))
        yield Case(f'standard deviation of {words}', [R(f'sd(c({words}))'), octave(f'std([{words}])')], 'number', 'words', page=True, reading=f'the sample standard deviation of {words}')
