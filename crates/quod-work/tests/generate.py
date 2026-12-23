"""Random worked solutions with truths from SymPy, run through the `work` example.
Development only.  Usage: python generate.py path/to/work [count] [seed]"""
from sympy import *
import json, random, re, subprocess, sys

x, y = symbols("x y", real=True)
work, count, seed = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 300, int(sys.argv[3]) if len(sys.argv) > 3 else 1
R = random.Random(seed)
nz = lambda k=9: R.choice([i for i in range(-k, k + 1) if i])


def show(e):
    s = str(e).replace("**", "^")
    s = re.sub(r"exp\(([^()]*)\)", r"e^(\1)", s).replace("log(", "ln(")
    return s if R.random() < 0.5 else re.sub(r"(\d)\*(?=[a-z(])", r"\1", s)


def sample(e):
    return [N(e.subs({x: p, y: q}), 30) for p, q in ((Rational(13, 11), Rational(7, 5)), (Rational(9, 4), Rational(3, 7)))]


def differ(p, q):
    return any(abs(v) > 1e-12 for v in sample(p - q))


def chain(lines, wrong):
    """lines: expressions all equal. One is replaced (with everything after it) by a wrong value."""
    out = [show(lines[0])] + ["= " + show(e) for e in lines[1:]]
    if not wrong:
        return out, None
    k = R.randrange(1, len(lines))
    bad = lines[k] + R.choice([1, -2, x, 3 * x])
    assert differ(bad, lines[k - 1])
    return out[:k] + ["= " + show(bad)], k + 1


def linear(wrong):
    a, b, c, d, e, f = nz(5), nz(5), nz(), nz(), nz(5), nz()
    if a * b == e:
        e += 1
    s = Rational(f - d - a * c, a * b - e)
    L = [f"{a}({b}x + {c}) + {d} = {e}x + {f}".replace("+ -", "- "), Eq(expand(a * (b * x + c) + d), e * x + f, evaluate=False), Eq((a * b - e) * x, f - d - a * c, evaluate=False), Eq(x, s, evaluate=False)]
    t = [L[0]] + [f"{show(q.lhs)} = {show(q.rhs)}" for q in L[1:]]
    if not wrong:
        return t, None
    k = R.randrange(1, 4)
    q = L[k]
    return t[:k] + [f"{show(q.lhs)} = {show(q.rhs + nz(4))}"], k + 1


def quadratic(wrong):
    p, q = nz(7), nz(7)
    k = R.choice([1, 1, 2, 3])
    f = expand(k * (x - p) * (x - q))
    rs = sorted({p, q})
    t = [f"{show(f)} = 0", f"{k if k > 1 else ''}(x {-p:+d})(x {-q:+d}) = 0", " or ".join(f"x = {r}" for r in rs)]
    if not wrong:
        return t, None
    if R.random() < 0.5:
        r = p + R.choice([1, 2, -1])
        while r in (p, q):
            r += 1
        return [t[0], f"(x {-r:+d})(x {-q:+d}) = 0"], 2
    if -p in (p, q) or -q in (p, q):
        return t[:2] + [f"x = {p + q + 50}"], 3
    return t[:2] + [" or ".join(f"x = {-r}" for r in rs)], 3


def expression(wrong):
    a, b, c, d = nz(5), nz(5), nz(5), nz(5)
    f = R.choice([(x + a) ** 2 - (x + b) * (x + c), (a * x + y) * (b * x - y) + c * x * y, (x + a) ** 3 - x**3, a * (x + b) ** 2 + c * (x + d)])
    return chain([f, Add(expand(f), 0), factor(f)], wrong)


def rational(wrong):
    a, b, c = nz(6), nz(6), nz(6)
    f = 1 / (x + a) + Rational(b) / (x + a + 7)
    return chain([f, together(f), factor(together(f))], wrong)


def pieces():
    a, b, n = nz(4), nz(4), R.randint(2, 5)
    return R.choice([x**n, sin(a * x), cos(a * x), exp(a * x), log(x), (a * x + b) ** n, sqrt(x), 1 / x, atan(x), exp(x**2)])


def derivative(wrong):
    f = R.choice([lambda p, q: p * q, lambda p, q: p + q, lambda p, q: p / (q**2 + 1)])(pieces(), pieces())
    g = diff(f, x)
    if wrong:
        h = g + R.choice([1, x, -2 * x, sin(x)])
        return [f"d/dx ({show(f)}) = {show(h)}"], 1
    return [f"d/dx ({show(f)}) = {show(R.choice([g, simplify(g), factor(g)]))}"], None


def antiderivative(wrong):
    F = nz(4) * pieces() + nz(3) * pieces()
    f = diff(F, x)
    if f == 0:
        F, f = x**2, 2 * x
    if wrong:
        F = F + R.choice([x, 2 * x**2, sin(x)])
    return [f"∫ ({show(f)}) dx = {show(F)} + C"], 1 if wrong else None


def definite(wrong):
    f = nz(4) * x ** R.randint(1, 3) + nz(5) * x + nz(5)
    a = R.randint(-3, 2)
    b = a + R.randint(1, 4)
    F = integrate(f, x)
    v = integrate(f, (x, a, b)) + (R.choice([1, -1, Rational(1, 2)]) if wrong else 0)
    return [f"∫_({a})^({b}) ({show(f)}) dx = [{show(F)}]_({a})^({b}) = {v}"], 1 if wrong else None


def radical(wrong):
    r, c = R.randint(1, 8), R.randint(-3, 6)
    if r + c <= 0:
        c = 1 - r
    a = R.choice([1, 2, 3])
    b = (r + c) ** 2 - a * r
    q = expand((x + c) ** 2 - a * x - b)
    rs = solve(q, x)
    good = [s for s in rs if s + c >= 0]
    first = f"√({show(a * x + b)}) = {show(x + c)}"
    t = [first, f"{show(a * x + b)} = {show(expand((x + c) ** 2))}", f"0 = {show(q)}"]
    allr = " or ".join(f"x = {s}" for s in rs)
    if len(rs) == len(good):
        return (t + [allr], None) if not wrong else (t[:2] + [f"0 = {show(q + 1)}"], 3)
    if wrong:
        return t + [allr], 4
    return t + [allr, "Only " + " or ".join(f"x = {s}" for s in good) + " satisfies the original equation"], None


def inequality(wrong):
    a, b, c = nz(6), nz(9), nz(9)
    op = R.choice(["<", ">", "≤", "≥"])
    flip = {"<": ">", ">": "<", "≤": "≥", "≥": "≤"}
    v = Rational(c - b, a)
    right = flip[op] if a < 0 else op
    return [f"{show(a * x + b)} {op} {c}", f"{show(a * x)} {op} {c - b}", f"x {flip[right] if wrong else right} {v}"], 3 if wrong else None


def exponential(wrong):
    b, k = R.choice([2, 3, 5]), R.randint(2, 5)
    a, c = nz(3), nz(4)
    v = Rational(k - c, a)
    t = [f"{b}^({show(a * x + c)}) = {b**k}", f"{show(a * x + c)} = {k}", f"x = {v}"]
    return (t, None) if not wrong else (t[:2] + [f"x = {v + 1}"], 3)


kinds = [linear, quadratic, expression, rational, derivative, antiderivative, definite, radical, inequality, exponential]
cases = []
for i in range(count):
    wrong = R.random() < 0.5
    k = kinds[i % len(kinds)]
    try:
        t, at = k(wrong)
    except AssertionError:
        continue
    cases.append((k.__name__, t, at))
raw = subprocess.run([work, "--json"], input="\n%%\n".join("\n".join(t) for _, t, _ in cases), capture_output=True, text=True).stdout
reports = [json.loads(l) for l in raw.splitlines() if l.strip()]
assert len(reports) == len(cases)
red = hit = planted = unsure = judged = 0
for (k, t, at), r in zip(cases, reports):
    got = r["firstBreak"]
    planted += at is not None
    hit += at is not None and got == at
    st = [l["status"] for l in r["lines"]]
    judged += sum(s not in ("prose", "given") for s in st)
    unsure += sum(s in ("cannot-tell", "conditional") for s in st)
    if got is not None and (at is None or got < at):
        red += 1
        print("FALSE RED", k, t, got, [c["why"] for l in r["lines"] for c in l["checks"]])
    elif got != at:
        print("missed", k, t, at, st)
    elif at is None and any(s in ("cannot-tell", "conditional") for s in st):
        print("unsure", k, t, st)
print(f"{len(cases)} cases, {planted} planted; false red {red}; found on its line {hit}; unsure lines {unsure}/{judged}")
